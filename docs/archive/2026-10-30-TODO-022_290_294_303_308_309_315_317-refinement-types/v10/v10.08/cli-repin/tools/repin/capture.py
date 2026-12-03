#!/usr/bin/env python3
"""V10.08 の固定票から実 CLI の生記録を採取する。期待との比較は行わない。"""
import argparse
import collections
import csv
import datetime
import hashlib
import html
import json
import os
from pathlib import Path
import platform
import re
import selectors
import signal
import socket
import subprocess
import sys
import threading
import time

CANDIDATE = "5beeec48237a76ea28af6f566c295c8745fdfbb5"
V10 = "docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/v10"
SECTION = re.compile(r"^### (O\d{3}|DET-[LR]\d{2})$")
UNSET = ["BENITOITE_DEV_PANIC", "BENITOITE_DEV_IO_MODE", "BENITOITE_DEV_PROOF_ATTEMPTS", "NO_COLOR"]
CONTINUE = {
    "O095/unchanged": "O095/add", "O095/update": "O095/unchanged",
    "O109/directory-update": "O109/directory", "O109/main-update": "O109/main",
    "O109/settings-no-main-update": "O109/settings-no-main",
    "O109/settings-with-main-update": "O109/settings-with-main",
    "O109/move": "O109/move-before", "O109/move-after": "O109/move",
}


def digest(data):
    return hashlib.sha256(data).hexdigest()


def write_json(path, obj):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, ensure_ascii=False, indent=2) + "\n")


def read_source(repo, document, source):
    base = document.parent if source.startswith("cli-inputs/") else repo
    p = (base / source).resolve()
    if not p.is_relative_to(repo):
        raise ValueError(f"原本のパスが作業木の外を指す: {source}")
    return p.read_bytes()


def verify_inputs(repo, document):
    ledger = document.parent / "cli-inputs/sha256.tsv"
    records = []
    with ledger.open(newline="") as f:
        for row in csv.DictReader(f, delimiter="\t"):
            data = read_source(repo, document, row["path"])
            actual = digest(data)
            ok = actual == row["sha256"] and len(data) == int(row["bytes"])
            records.append(dict(row, actual_sha256=actual, actual_bytes=len(data), ok=ok))
    return records


def parse_document(document):
    rows = []
    section = None
    table = False
    sections = []
    physical = document.read_text().splitlines()
    logical = []
    index = 0
    while index < len(physical):
        lineno = index + 1
        line = physical[index]
        index += 1
        if line.startswith("| "):
            while not line.endswith("|") and index < len(physical):
                line += "\n" + physical[index]
                index += 1
        logical.append((lineno, line))
    for lineno, line in logical:
        match = SECTION.fullmatch(line)
        if line.startswith("#"):
            table = False
            if match:
                section = match[1]
                sections.append(section)
            elif line.startswith("## "):
                section = None
        if section and line.startswith("| ケース | 配置先"):
            table = True
            continue
        if not table or not line.startswith("|") or line.startswith("|---"):
            continue
        cells = [c.strip() for c in re.split(r"(?<!\\)\|", line)[1:-1]]
        if len(cells) not in (5, 6):
            raise ValueError(f"表の欄数が不明: {lineno}: {len(cells)}")
        label, placement, setting, argv_cell, expectation = cells[:5]
        case = re.sub(r" \(.*$", "", label)
        row = dict(id=f"{section}/{case}", section=section, case=case,
                   case_label=label, line=lineno, placement=placement,
                   setting=setting, expectation=expectation, raw=line)
        if len(cells) == 6:
            row["observation_instruction"] = cells[5]
        if argv_cell != "—":
            if not argv_cell.startswith("`[") or not argv_cell.endswith("]`"):
                raise ValueError(f"引数の表記が不明: {lineno}: {argv_cell}")
            row["argv"] = json.loads(argv_cell[1:-1])
            if not all(isinstance(a, str) or isinstance(a, dict) and set(a) == {"bytesHex"} for a in row["argv"]):
                raise ValueError(f"引数の型が不明: {lineno}")
            for arg in row["argv"]:
                if isinstance(arg, dict):
                    bytes.fromhex(arg["bytesHex"])
            copies = []
            if placement != "—":
                for part in placement.split("<br>"):
                    m = re.fullmatch(r"`([^`]+)` ← `([^`]+)`", part)
                    if not m:
                        raise ValueError(f"配置の表記が不明: {lineno}: {part}")
                    dst, src = m.groups()
                    if Path(dst).is_absolute() or ".." in Path(dst).parts:
                        raise ValueError(f"配置先が領域外を指す: {lineno}: {dst}")
                    copies.append(dict(destination=dst, source=src))
            m = re.fullmatch(r"`([^`]+)` / (.*)", setting)
            if not m:
                raise ValueError(f"cwd・環境の表記が不明: {lineno}: {setting}")
            cwd, env = m.groups()
            if Path(cwd).is_absolute() or ".." in Path(cwd).parts:
                raise ValueError(f"cwd が領域外を指す: {lineno}")
            env = html.unescape(env)
            allowed = {"標準", "BENITOITE_DEV_PROOF_ATTEMPTS=1", "HOME=<root>/home",
                       "HOME=<root>/data", "HOME 未設定", "main.bnt を 0755",
                       "main.bnt を 0444 にし所有者として実行",
                       "PATH=<bin> の親、スクリプトを 0755 にし <bin> を介さず argv の先頭を直接 exec"}
            if env not in allowed:
                raise ValueError(f"環境の指定が不明: {lineno}: {env}")
            row.update(kind="execute", copies=copies, cwd_relative=cwd, environment_instruction=env)
            if row["id"] in CONTINUE:
                row["continue_from"] = CONTINUE[row["id"]]
            elif "同じ領域" in expectation or "同じ一時領域" in expectation:
                raise ValueError(f"状態の継続が未設定: {row['id']}")
        elif re.match(r"^(O\d{3}|DET-[LR]\d{2})/", case):
            row.update(kind="alias", alias_of=case)
        elif re.fullmatch(r"O\d{3}|DET-[LR]\d{2}", case):
            row.update(kind="section_reference", reference=case)
        else:
            row["kind"] = "out_of_scope" if "CLI 対象外" in expectation else "additional_assertion" if "追加照合" in case else "evidence"
        rows.append(row)
    if len(sections) != 137 or len(set(sections)) != 137:
        raise ValueError(f"識別子数の不一致: {len(sections)} / {len(set(sections))}")
    by_id = {r["id"]: r for r in rows}
    if len(by_id) != len(rows):
        raise ValueError("ケース名が重複している")
    def resolve(row, visited=None):
        visited = set() if visited is None else visited
        if row["id"] in visited:
            raise ValueError(f"別名の循環: {row['id']}")
        if row["kind"] == "alias":
            if row["alias_of"] not in by_id:
                raise ValueError(f"別名の対象がない: {row['id']} -> {row['alias_of']}")
            return resolve(by_id[row["alias_of"]], visited | {row["id"]})
        return row["id"]
    for row in rows:
        if row["kind"] == "alias":
            row["canonical_id"] = resolve(row)
        if row["kind"] == "section_reference" and row["reference"] not in sections:
            raise ValueError(f"参照する節がない: {row['id']}")
    return rows, sections


def snapshot(root, target, output):
    result = {}
    for p in sorted(root.rglob("*")):
        rel = str(p.relative_to(root))
        st = p.lstat()
        record = dict(mode=oct(st.st_mode & 0o7777), mtime_ns=st.st_mtime_ns, uid=st.st_uid, gid=st.st_gid)
        if p.is_symlink():
            record.update(kind="symlink", target=os.readlink(p))
        elif p.is_file():
            data = p.read_bytes()
            dest = target / rel
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(data)
            record.update(kind="file", sha256=digest(data), bytes=len(data), content_file=str(dest.relative_to(output)))
        elif p.is_dir():
            record["kind"] = "directory"
        else:
            record["kind"] = "other"
        result[rel] = record
    return result


class Loopback:
    """HTTP 応答を preflight の受信まで保留し、元と別の口を記録する。"""
    def __init__(self, response, preflight, folder):
        self.response = response
        self.preflight = preflight
        self.folder = folder
        self.stop = threading.Event()
        self.connections = []
        self.errors = []
        self.response_sent = False
        self.sockets = []
        self.threads = []
        for name in ("retained", "decoy"):
            s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
            s.bind(("127.0.0.1", 0))
            s.listen(8)
            s.settimeout(.1)
            self.sockets.append(s)
            t = threading.Thread(target=self.serve, args=(name, s), daemon=True)
            t.start()
            self.threads.append(t)

    def serve(self, name, listener):
        while not self.stop.is_set():
            try:
                conn, peer = listener.accept()
            except socket.timeout:
                continue
            except OSError:
                break
            stamp = time.monotonic_ns()
            data = b""
            with conn:
                conn.settimeout(10)
                try:
                    while b"\r\n\r\n" not in data:
                        chunk = conn.recv(65536)
                        if not chunk:
                            break
                        data += chunk
                    if b"\r\n\r\n" in data:
                        header, body = data.split(b"\r\n\r\n", 1)
                        length = re.search(rb"(?im)^content-length:\s*(\d+)\s*$", header)
                        wanted = int(length[1]) if length else 0
                        while len(body) < wanted:
                            chunk = conn.recv(65536)
                            if not chunk:
                                break
                            data += chunk
                            body += chunk
                    if name == "retained" and not self.response_sent:
                        if not self.preflight.wait(10):
                            self.errors.append("preflight を受信できず HTTP 応答を送らなかった")
                        else:
                            conn.sendall(self.response)
                            self.response_sent = True
                except (OSError, ValueError) as e:
                    self.errors.append(f"{name}: {type(e).__name__}: {e}")
            n = sum(c["listener"] == name for c in self.connections)
            path = self.folder / f"http-{name}-{n:03}.request.bin"
            path.write_bytes(data)
            self.connections.append(dict(listener=name, peer=list(peer), received_monotonic_ns=stamp,
                                         file=path.name, bytes=len(data), sha256=digest(data)))

    def finish(self):
        self.stop.set()
        for t in self.threads:
            t.join(11)
        for s in self.sockets:
            s.close()
        return dict(connections=self.connections, retained_connections=sum(c["listener"] == "retained" for c in self.connections),
                    decoy_connections=sum(c["listener"] == "decoy" for c in self.connections), errors=self.errors,
                    response_sha256=digest(self.response), response_gated_on_preflight=True,
                    response_sent=self.response_sent)


def capture_process(command, cwd, env, folder, timeout, preflight):
    start = time.monotonic_ns()
    proc = subprocess.Popen(command, cwd=cwd, env=env, stdin=subprocess.DEVNULL,
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=True)
    streams = {"stdout": bytearray(), "stderr": bytearray()}
    events = []
    selector = selectors.DefaultSelector()
    for name in streams:
        pipe = getattr(proc, name)
        os.set_blocking(pipe.fileno(), False)
        selector.register(pipe, selectors.EVENT_READ, name)
    stderr_line = bytearray()
    timed_out = False
    while selector.get_map():
        if time.monotonic_ns() - start > timeout * 1e9 and not timed_out:
            timed_out = True
            try:
                os.killpg(proc.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
        for key, _ in selector.select(.05):
            chunk = os.read(key.fileobj.fileno(), 65536)
            if not chunk:
                selector.unregister(key.fileobj)
                key.fileobj.close()
                continue
            name = key.data
            stamp = time.monotonic_ns()
            offset = len(streams[name])
            streams[name].extend(chunk)
            event = dict(stream=name, offset=offset, bytes=len(chunk), monotonic_ns=stamp)
            if name == "stderr":
                stderr_line.extend(chunk)
                while b"\n" in stderr_line:
                    line, _, tail = stderr_line.partition(b"\n")
                    stderr_line[:] = tail
                    try:
                        obj = json.loads(line)
                    except (ValueError, UnicodeError):
                        continue
                    if isinstance(obj, dict) and obj.get("kind") == "runPreflight":
                        code = proc.poll()
                        event["preflight"] = dict(child_alive=code is None, child_poll=code,
                                                  stdin="EOF", response_input_sent=False)
                        preflight.set()
            events.append(event)
    exit_code = proc.wait()
    selector.close()
    result = dict(exit_code=exit_code, timed_out=timed_out, pid=proc.pid,
                  started_monotonic_ns=start, finished_monotonic_ns=time.monotonic_ns(),
                  stdin="EOF", response_input_sent=False, stream_events=events)
    for name, data in streams.items():
        path = folder / f"{name}.bin"
        path.write_bytes(data)
        result[name] = data.decode("utf-8", "replace")
        result[name + "_file"] = str(path)
        result[name + "_sha256"] = digest(data)
        result[name + "_bytes"] = len(data)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--binary", type=Path)
    parser.add_argument("--binary-sha256")
    parser.add_argument("--ledger", type=Path, help="明示した再固定案の台帳を共通の厳格検証で照合する")
    parser.add_argument("--candidate", default=CANDIDATE)
    parser.add_argument("--configuration", default="default features / debug")
    parser.add_argument("--operator", default="Codex")
    parser.add_argument("--timeout", type=float, default=60)
    parser.add_argument("--plan-only", action="store_true", help="入力照合と台帳作成だけを行い、候補を起動しない")
    args = parser.parse_args()
    repo = args.repo.resolve()
    output = args.output.resolve()
    document = repo / V10 / "cli-expectations.md"
    if output.exists() and any(output.iterdir()):
        raise ValueError(f"出力先は空である必要がある: {output}")
    output.mkdir(parents=True, exist_ok=True)
    actual_head = subprocess.check_output(["git", "-C", str(repo), "rev-parse", "HEAD"], text=True).strip()
    if actual_head != args.candidate:
        raise ValueError(f"候補の HEAD が不一致: {actual_head} != {args.candidate}")
    dirty = subprocess.check_output(["git", "-C", str(repo), "status", "--porcelain", "--untracked-files=no"], text=True)
    if dirty:
        raise ValueError("候補の追跡対象に未コミットの変更がある")
    rows, sections = parse_document(document)
    write_json(output / "rows.json", rows)
    original_ledger = document.parent / "cli-inputs/sha256.tsv"
    effective_ledger = args.ledger.resolve() if args.ledger else original_ledger
    inputs = verify_inputs(repo, document)
    repin_verification = None
    repin_origin = None
    if args.ledger:
        from validation import parse_ledger, verify_candidate_inputs
        write_json(output / "original-input-verification.json", inputs)
        repin_verification, repin_origin, _ = verify_candidate_inputs(repo, document, effective_ledger)
        original_by_path = {row["path"]: row for row in inputs}
        actual_by_path = {row["path"]: row for row in repin_verification["input_verification"]}
        effective_rows = parse_ledger(effective_ledger.read_bytes())
        inputs = [dict(row, bytes=str(row["bytes"]),
                       actual_sha256=actual_by_path[row["path"]]["sha256"],
                       actual_bytes=actual_by_path[row["path"]]["bytes"], ok=True,
                       original_sha256=original_by_path[row["path"]]["sha256"],
                       original_bytes=original_by_path[row["path"]]["bytes"],
                       ledger_changed=row["sha256"] != original_by_path[row["path"]]["sha256"])
                  for row in effective_rows]
        write_json(output / "repin-verification.json", repin_verification)
        write_json(output / "repin-origin.json", repin_origin)
    write_json(output / "input-verification.json", inputs)
    failures = [r["path"] for r in inputs if not r["ok"]]
    if failures:
        raise ValueError("入力台帳との不一致: " + ", ".join(failures))
    ledger_paths = {r["path"] for r in inputs}
    for row in rows:
        for copy in row.get("copies", []):
            if copy["source"] not in ledger_paths:
                raise ValueError(f"台帳にない原本: {row['id']}: {copy['source']}")
    write_json(output / "rows.json", rows)
    write_json(output / "input-verification.json", inputs)
    manifest = dict(schema_version=1, candidate=args.candidate, input_head=actual_head, repository=str(repo),
                    collected_at=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                    operator=args.operator, configuration=args.configuration,
                    platform=platform.platform(), python=sys.version,
                    document=str(document), document_sha256=digest(document.read_bytes()),
                    ledger_mode="explicit-repin" if args.ledger else "original",
                    input_ledger=str(effective_ledger),
                    input_ledger_sha256=digest(effective_ledger.read_bytes()),
                    original_input_ledger_sha256=digest(original_ledger.read_bytes()),
                    effective_input_ledger_sha256=digest(effective_ledger.read_bytes()),
                    designer_decision_recorded=False,
                    script_sha256=digest(Path(__file__).read_bytes()),
                    section_count=len(sections), row_count=len(rows),
                    counts=dict(collections.Counter(r["kind"] for r in rows)),
                    inputs_verified=len(inputs), timeout_seconds=args.timeout,
                    plan_only=args.plan_only, complete=False)
    if repin_verification:
        package = effective_ledger.parent
        generation = package / "generation.json"
        manifest.update(candidate_tree=repin_verification["candidate_tree"],
                        proposal_status=repin_verification["proposal_status"],
                        origin_sha256=repin_verification["origin_sha256"],
                        original_ledger_blob=repin_origin["original_ledger"]["blob"],
                        source_document_blob=repin_origin["source_document"]["blob"],
                        repin_validation_sha256=digest((Path(__file__).parent / "validation.py").read_bytes()),
                        replacements_sha256=digest((package / "replacements.json").read_bytes()),
                        diagnostic_expectations_sha256=digest((package / "diagnostic-expectations.json").read_bytes()),
                        generation_self_record_sha256=digest(generation.read_bytes()) if generation.exists() else None,
                        generation_self_record_role="producer_self_record_only",
                        repin_verification_file="repin-verification.json")
    write_json(output / "manifest.json", manifest)
    if args.plan_only:
        print(json.dumps(manifest, ensure_ascii=False))
        return
    if os.name != "posix":
        raise ValueError("非 UTF-8 引数とシェバンの採取には Unix が必要である")
    if not args.binary or not args.binary_sha256:
        raise ValueError("採取には --binary と --binary-sha256 が必要である")
    data = args.binary.resolve().read_bytes()
    if digest(data) != args.binary_sha256:
        raise ValueError("指定した実行ファイルの SHA-256 が一致しない")
    binary = output / "bin/benitoite"
    binary.parent.mkdir()
    binary.write_bytes(data)
    binary.chmod(0o755)
    manifest.update(binary=str(binary), binary_origin=str(args.binary.resolve()), binary_sha256=digest(data))
    write_json(output / "manifest.json", manifest)
    roots = {}
    executed = {}
    with (output / "observations.jsonl").open("w") as log:
        for row in rows:
            if row["kind"] != "execute":
                continue
            folder = output / "cases" / row["section"] / row["case"]
            folder.mkdir(parents=True)
            root = folder / "root"
            previous = row.get("continue_from")
            if previous:
                root = roots[previous]
                if executed[previous].get("exit_code") != 0:
                    record = dict(id=row["id"], status="blocked", reason=f"先行操作が終了 0 でない: {previous}")
                    executed[row["id"]] = record
                    roots[row["id"]] = root
                    log.write(json.dumps(record, ensure_ascii=False) + "\n")
                    log.flush()
                    continue
            root.mkdir(parents=True, exist_ok=True)
            root = root.resolve()
            roots[row["id"]] = root
            substitutions = {"<root>": str(root)}
            preflight = threading.Event()
            http = None
            if row["id"] == "O096/http-retained":
                response = read_source(repo, document, "cli-inputs/O096/http-retained/response.http")
                http = Loopback(response, preflight, folder)
                substitutions.update({"<port>": str(http.sockets[0].getsockname()[1]),
                                      "<decoy-port>": str(http.sockets[1].getsockname()[1])})
            actual_inputs = []
            for copy in row["copies"]:
                source_data = read_source(repo, document, copy["source"])
                actual_data = source_data
                applied = {}
                for old, new in substitutions.items():
                    if old.encode() in actual_data:
                        actual_data = actual_data.replace(old.encode(), new.encode())
                        applied[old] = new
                target = root / copy["destination"]
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(actual_data)
                target.chmod(0o644)
                actual_inputs.append(dict(copy, source_sha256=digest(source_data), sha256=digest(actual_data),
                                          bytes=len(actual_data), substitutions=applied))
            env = {"HOME": str(root / "home"), "LC_ALL": "C", "TZ": "UTC"}
            instruction = row["environment_instruction"]
            if instruction == "HOME 未設定":
                env.pop("HOME")
            elif instruction.startswith("HOME="):
                env["HOME"] = instruction[5:].replace("<root>", str(root))
            elif instruction == "BENITOITE_DEV_PROOF_ATTEMPTS=1":
                env["BENITOITE_DEV_PROOF_ATTEMPTS"] = "1"
            (root / "home").mkdir(exist_ok=True)
            if "HOME" in env:
                Path(env["HOME"]).mkdir(exist_ok=True)
            cwd = root / row["cwd_relative"]
            cwd.mkdir(parents=True, exist_ok=True)
            argv = []
            for arg in row["argv"]:
                if isinstance(arg, dict):
                    argv.append(bytes.fromhex(arg["bytesHex"]))
                else:
                    for old, new in substitutions.items():
                        arg = arg.replace(old, new)
                    argv.append(os.fsencode(arg))
            if instruction.startswith("PATH="):
                env["PATH"] = str(binary.parent)
                (cwd / os.fsdecode(argv[0])).chmod(0o755)
                command = argv
            else:
                command = [os.fsencode(binary)] + argv
            if instruction.startswith("main.bnt を"):
                (root / "main.bnt").chmod(0o444 if "0444" in instruction else 0o755)
            before = snapshot(root, folder / "before", output)
            base = dict(id=row["id"], section=row["section"], case=row["case"], case_label=row["case_label"],
                        line=row["line"], root=str(root), cwd=str(cwd), environment=env,
                        unset_environment=[k for k in UNSET if k not in env],
                        argv=row["argv"], actual_argv_hex=[x.hex() for x in command],
                        substitutions=substitutions, input_files=actual_inputs, before_files=before,
                        continue_from=previous, binary_sha256=digest(binary.read_bytes()))
            print(f"{row['id']} ({row['line']})", flush=True)
            try:
                if base["binary_sha256"] != manifest["binary_sha256"]:
                    raise ValueError("固定バイナリが採取中に変わった")
                if "0444" in instruction and (os.geteuid() == 0 or (root / "main.bnt").stat().st_uid != os.geteuid()):
                    raise ValueError("0444 の対照を通常の所有者として実行できない")
                observation = capture_process(command, cwd, env, folder, args.timeout, preflight)
                for name in ("stdout_file", "stderr_file"):
                    observation[name] = str(Path(observation[name]).relative_to(output))
                base.update(status="captured", **observation)
            except Exception as e:
                base.update(status="capture_error", error=f"{type(e).__name__}: {e}")
            finally:
                if http:
                    base["http"] = http.finish()
                    for connection in base["http"]["connections"]:
                        connection["file"] = str((folder / connection["file"]).relative_to(output))
                    if base["http"]["errors"]:
                        base.update(status="capture_error", error="HTTP 採取条件を満たさなかった")
                base["after_files"] = snapshot(root, folder / "after", output)
            write_json(folder / "result.json", base)
            log.write(json.dumps(base, ensure_ascii=False) + "\n")
            log.flush()
            executed[row["id"]] = base
    manifest.update(complete=True, observations=len(executed),
                    observation_statuses=dict(collections.Counter(r["status"] for r in executed.values())),
                    finished_at=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                    binary_final_sha256=digest(binary.read_bytes()))
    write_json(output / "manifest.json", manifest)
    if manifest["binary_final_sha256"] != manifest["binary_sha256"] or any(r["status"] != "captured" or r.get("timed_out") for r in executed.values()):
        sys.exit(1)


if __name__ == "__main__":
    main()
