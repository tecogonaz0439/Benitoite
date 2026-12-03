"""C1 配布・勧告の共通読取りと記録。製品を起動する処理は各入口に限定する。"""
import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import time

HERE = Path(__file__).resolve().parent
C = "5beeec48237a76ea28af6f566c295c8745fdfbb5"


def require(value, reason):
    if not value:
        raise ValueError(reason)


def fp(data):
    return {"sha256": hashlib.sha256(data).hexdigest(), "bytes": len(data)}


def write(path, value):
    with path.open("x") as stream:
        stream.write(json.dumps(value, ensure_ascii=False, indent=2) + "\n")


def stamp():
    return datetime.datetime.now(datetime.timezone.utc).isoformat()


def git(repo, *args):
    return subprocess.check_output(["git", "--no-optional-locks", "-C", str(repo), *args])


def gate(repo, candidate, tree):
    require(re.fullmatch("[0-9a-f]{40}", candidate) and candidate != C, "Cと異なるC1の完全ID")
    require(re.fullmatch("[0-9a-f]{40}", tree), "C1の完全な木ID")
    require(git(repo, "rev-parse", "HEAD").decode().strip() == candidate, "C1のHEAD")
    require(git(repo, "rev-parse", "HEAD^{tree}").decode().strip() == tree, "C1の木")
    require(git(repo, "status", "--porcelain=v1", "--untracked-files=all") == b"", "候補のindex/追跡木/未追跡の清浄性")
    return {"candidate": candidate, "tree": tree, "clean": True}


def snapshot(repo, candidate, name):
    path = repo / name
    require(not path.is_symlink() and path.resolve().is_relative_to(repo), "候補内の通常ファイル: " + name)
    data = path.read_bytes()
    require(data == git(repo, "show", candidate + ":" + name), "候補の追跡blobと不一致: " + name)
    return data


def fresh_out(repo, out):
    out = out.absolute()
    require(not out.is_symlink() and not out.exists(), "未使用の出力先")
    require(out.resolve() != repo and repo not in out.resolve().parents, "候補repo外の出力")
    out.mkdir(parents=True, exist_ok=False)
    return out.resolve()


def environment(target_dir=None):
    env = dict(os.environ)
    for key in ("BENITOITE_BUILD_COMMIT", "BENITOITE_BUILD_DIRTY", "CARGO_BUILD_TARGET", "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "PYTHONOPTIMIZE", "RUSTUP_TOOLCHAIN", "ELAN_TOOLCHAIN"):
        env.pop(key, None)
    env.update(GIT_OPTIONAL_LOCKS="0", CARGO_INCREMENTAL="0")
    if target_dir is not None:
        env["CARGO_TARGET_DIR"] = str(target_dir)
    return env


class Recorder:
    def __init__(self, out, repo):
        self.out, self.repo, self.commands = out, repo, []

    def call(self, label, argv, cwd, timeout, env=None):
        folder = self.out / "commands" / ("%03d" % (len(self.commands) + 1))
        folder.mkdir(parents=True)
        row = {"label": label, "argv": list(map(str, argv)), "cwd": str(cwd), "started": stamp()}
        start = time.monotonic()
        stdout, stderr = b"", b""
        try:
            result = subprocess.run(row["argv"], cwd=cwd, env=env, capture_output=True, timeout=timeout)
            row.update(returncode=result.returncode, timedOut=False)
            stdout, stderr = result.stdout, result.stderr
        except subprocess.TimeoutExpired as exc:
            stdout, stderr = exc.stdout or b"", exc.stderr or b""
            row.update(returncode=None, timedOut=True)
        except OSError as exc:
            row.update(returncode=None, timedOut=False, error=str(exc))
        row.update(finished=stamp(), elapsedSeconds=time.monotonic() - start)
        for name, data in [("stdout", stdout), ("stderr", stderr)]:
            (folder / (name + ".raw")).write_bytes(data)
            text = data.decode("utf-8", "replace")
            for original, replacement in sorted([(str(self.repo), "<repo>"), (str(self.out), "<out>"), (str(Path.home()), "<home>")], key=lambda x: -len(x[0])):
                text = text.replace(original, replacement)
            (folder / (name + ".redacted.txt")).write_text(text)
            row[name] = dict(path=str((folder / (name + ".raw")).relative_to(self.out)), **fp(data))
        write(folder / "command.json", row)
        self.commands.append(row)
        return row, stdout, stderr


def inputs(repo, candidate):
    names = ["Cargo.toml", "crates/benitoite/Cargo.toml", "Cargo.lock", "fuzz/Cargo.toml", "fuzz/Cargo.lock", "deny.toml", "rust-toolchain.toml", "formal/lean-toolchain", "scripts/check.sh", "scripts/check/advisories.py", "scripts/release/about.toml", "scripts/release/about.hbs"]
    return [dict(path=name, **fp(snapshot(repo, candidate, name))) for name in names]


def versions(recorder, repo, env, timeout=60):
    # Proxy commands may install a missing pinned toolchain. Observe installed
    # lists first, and leave missing tools unverified instead of downloading.
    lists = {}
    for tool, argv in [("rust", ["rustup", "toolchain", "list"]), ("lean", ["elan", "toolchain", "list"])]:
        row, stdout, _ = recorder.call("installed/" + tool, argv, repo, timeout, env)
        lists[tool] = stdout.decode("utf-8", "replace") if row["returncode"] == 0 else ""
    channel = re.search(r'^channel\s*=\s*"([^"]+)"', (repo / "rust-toolchain.toml").read_text(), re.M).group(1)
    lean_channel = (repo / "formal/lean-toolchain").read_text().strip()
    available = {"rust": any(line.split()[0] == channel or line.split()[0].startswith(channel + "-") for line in lists["rust"].splitlines() if line.split()), "lean": any(line.split()[0] == lean_channel for line in lists["lean"].splitlines() if line.split())}
    results = []
    for label, argv, cwd in [("rust", ["rustc", "--version", "--verbose"], repo), ("cargo", ["cargo", "--version", "--verbose"], repo), ("lean", ["lean", "--version"], repo / "formal"), ("elan", ["elan", "--version"], repo)]:
        if label != "elan" and not available["rust" if label in ("rust", "cargo") else "lean"]:
            results.append({"tool": label, "state": "unverified", "text": "", "command": None, "reason": "固定ツールチェーンが導入済み一覧にない。自動導入しない。"})
            continue
        row, stdout, _ = recorder.call("tool/" + label, argv, cwd, timeout, env)
        results.append({"tool": label, "state": "observed" if row["returncode"] == 0 else "unverified", "text": stdout.decode("utf-8", "replace").strip(), "command": len(recorder.commands)})
    return results
