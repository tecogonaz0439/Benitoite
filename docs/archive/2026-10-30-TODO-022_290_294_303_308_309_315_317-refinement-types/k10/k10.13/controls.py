#!/usr/bin/env python3
"""基の交換を残し、束縛型一か所だけを変えた独立交換を実 reader に渡す。"""

import argparse
from copy import deepcopy
from pathlib import Path
import subprocess
import sys

from replay import (DOCS, HERE, LIMITS, OLD, REPO, acquire, bodies, check_rust, execute,
                    index_bodies, provenance, read, require, write)
from summarize import diagnostic_keys
from binding_proof import cycle

RULES = HERE / "controls/edits.json"


def subject(item, name):
    definition, = [d for d in item["definitions"] if d["name"].rsplit(" (", 1)[0] == name]
    key = definition["name"].rsplit(" (", 1)[1].removesuffix(")")
    return definition["scope"]["inScope"]["surface"], key


def field(obj, path):
    for key in path:
        obj = obj[key]
    return obj


def change(body, rule, *, reverse=False):
    path = rule["path"]
    owner, key = field(body, path[:-1]), path[-1]
    source, target = ("after", "before") if reverse else ("before", "after")
    require(owner[key] == rule[source], f"対照の変更元の欄が異なる: {path}: {owner[key]}")
    owner[key] = deepcopy(rule[target])


def writer_rule(rule):
    if rule["symbol"] != "constructor":
        return rule
    # Ty::refined の連言の正規化により、手書きの構成子の関係の末尾にある真を除く。
    after = deepcopy(rule["after"])
    predicate = after["refined"]["predicate"]["and"]
    tail = predicate["right"]["and"]
    require(tail["right"] == "truth", "手書きの構成子の関係の末尾が真でない")
    predicate["right"] = tail["left"]
    return dict(rule, after=after)


def copies(capture, dest, doc, golden=False):
    # desugarDiff が受け取る群名に揃える。Rust の元の文書、期待コア、上限は変えない。
    dest.mkdir()
    for name in DOCS:
        data = deepcopy(doc) if name == DOCS[0] else read(capture / name)
        if golden:
            item, = data["inputs"]
            item["group"] = "golden"
        write(dest / name, data)


def strict(lean, docdir, symbol, expected, suffix=None):
    doc = read(docdir / DOCS[0])
    item, = doc["inputs"]
    _, key = subject(item, symbol)
    positional = [d for d in item["definitions"] if "inScope" in d["scope"]]
    index, = [i for i, d in enumerate(positional) if d["name"].endswith(f" ({key})")]
    prefix = docdir / (suffix if suffix is not None else symbol)
    report = prefix.with_suffix(".report.json")
    args = [lean, *(docdir / name for name in DOCS), item["group"], item["name"], report, key]
    rc, termination = execute(args, prefix, prefix.with_suffix(".stdout"))
    require(termination == "exited" and rc in (0, 1), f"{prefix}: 準備拒否または停止 ({rc}, {termination})")
    raw = read(report)
    require(raw["definition"] == key and raw["group"] == item["group"] and raw["input"] == item["name"]
            and all(raw[k] is True for k in ("constructorsOk", "recordsOk", "implNamesOk")),
            f"{prefix}: 検査した本体または準備の結果が異なる")
    result = raw["result"]
    if expected == "accepted":
        require(rc == 0 and result["ok"] is True, f"{prefix}: 受理を期待: {result}")
    else:
        error = result["error"]
        path = error["path"]
        body_path = [0, index, 1]
        child = 0 if expected == "rhs-rejected" else 1
        # 厳密再検査が子の位置を報告しない形では、本体内で変更した一箇所と対照の結果で区別する。
        require(rc == 1 and result["ok"] is False and error.get("kind") != "unknown"
                and (path[:4] == [*body_path, child]
                     or (path == body_path and error["reason"] == "type or certificate check failed")),
                f"{prefix}: 本体内の拒否を期待: {result}")
    return dict(symbol=symbol, key=key, expected=expected, result=result,
                path=str(report.relative_to(docdir.parent.parent)), exit=rc)


def desugar(lean_dir, folder, expected_count):
    report = folder / "desugar.report.json"
    rc = execute([lean_dir / "desugarDiff", *(folder / n for n in DOCS), report],
                 folder / "desugar", folder / "desugar.stdout")
    raw = read(report)
    g = raw["golden"]
    require(rc == (0, "exited") and raw["mismatches"] == []
            and g["programs"]["matched"] == 1 and g["definitions"]["matched"] == expected_count,
            f"{folder}: 脱糖の期待コアと件数が異なる")


def baseline_result(rust, source, dest, steps):
    dest.mkdir()
    entry = str(source.relative_to(REPO))
    (code, stop), (formal_code, formal_stop) = acquire(rust, None, entry, dest)
    r = read(dest / "rust.json")
    entry_limit, exp = bodies(source, steps)
    check_rust(r, entry_limit, exp)
    formal = read(dest / "report.json")
    require(stop == formal_stop == "exited", f"{source.name}: Rust の起動が完了しない")
    if source.stem == "late-reject":
        want = [("E0474", dict(line=7, column=11, offset=113), dict(line=7, column=12, offset=114))]
        require((code, formal_code, r["status"], r["complete"]) == (2, 2, "checkError", False)
                and diagnostic_keys(r, source) == want
                and formal["rust"]["status"] == "rejected" and formal["lean"]["status"] == "notRun"
                and all(not (dest / name).exists() for name in DOCS), "既存の Rust 負例の診断・位置・終了が異なる")
        return None
    require((code, formal_code, r["status"], r["complete"], r["diagnostics"]) == (0, 1, "ok", True, [])
            and formal["rust"]["status"] == "accepted" and formal["lean"]["status"] == "toolFailure"
            and "Rust の書き出しだけを採取した。" in formal["lean"]["reason"], "基の Rust 入力が受理されなかった")
    item, catalog, extras = index_bodies(dest, exp, entry)
    write(dest / "body-limits.json", list(catalog.values()) + extras)
    return item


def known_inputs(args, out):
    source = OLD / "evidence/bindvar"
    rows = (source / "status").read_text().splitlines()
    require(len(rows) == 9 and rows[-1] == "done", "既知の入力一覧の終端が異なる")
    observations = []
    for index, row in enumerate(rows[:-1], start=1):
        name, rust_before, formal_before = row.split()
        expected = "fc=1" if index in (1, 4, 5, 6, 7) else "fc=0"
        require(name.startswith(f"v{index:02d}-") and (rust_before, formal_before) == ("rust=0", expected),
                f"既知の入力の鍵または旧結果が異なる: {row}")
        case = out / name
        case.mkdir(parents=True)
        entry = str((source / f"{name}.bnt").relative_to(REPO))
        code, stop = execute([args.rust, "formal-check", entry, "--lean-bin", args.lean_dir / "surfaceCheck"],
                             case / "formal", case / "report.json")
        report = read(case / "report.json")
        raw = report["lean"]["detail"]
        require((code, stop, report["rust"]["status"], report["lean"]["status"]) ==
                (0, "exited", "accepted", "accepted") and raw["result"] == {"ok": True},
                f"{name}: 実入口で両側が受理しなかった")
        exchange = raw["proofExchange"]
        if exchange["stage"] == "collected":
            # 照会のない受理の報告は、再検査の欄を持たない。欄が無いことと、全観測が
            # 内部で済んだことを確かめ、欠けた欄を空の値と読み替えない。
            require(set(exchange) == {"basis", "observations", "reason", "round", "stage"}
                    and exchange["reason"] is None
                    and all(o["status"] == "internal" for o in exchange["observations"]),
                    f"{name}: 照会のない受理に再検査の欄または内部でない観測がある")
        else:
            require(exchange["stage"] == "rechecked" and exchange["nextRound"] is None
                    and exchange["comparisonLimitExceeded"] == exchange["rejectedCertificates"] == [],
                    f"{name}: 比較の停止または証明書の拒否")
        observations.append(dict(input=entry, before=formal_before, exit=code,
                                 rust="accepted", lean="accepted", stage=exchange["stage"]))
    write(out / "known-inputs.json", observations)


def local_controls(args, out):
    rules = read(RULES)
    rust, lean_dir = args.rust, args.lean_dir
    observations, ledger, errors, proof_results = [], [], [], []
    if args.stage2:
        donor = baseline_result(rust, OLD / "evidence/bindvar/v01-literal.bnt",
                                out / "late-continuation", LIMITS["default"][0])
        donor_probe, _ = subject(donor, "probe")
        _, need_key = subject(donor, "need")
        continuation = field(donor_probe["body"], rules["late"]["path"])
        require(continuation == rules["late"]["after"], "後続の呼出しが先行確認と異なる")

    def check(folder, symbol, expected, prefix=None):
        if lean_dir is not None:
            try:
                observations.append(strict(lean_dir / "surfaceCheck", folder, symbol, expected, prefix))
            except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as error:
                errors.append(str(error))
                observations.append(dict(symbol=symbol, expected=expected, issue=str(error)))

    for name in ("budget-1", "budget-10", "budget-9000", "budget-default", "zero", "forms"):
        case = out / name
        case.mkdir()
        capture = case / "original"
        group = "budget" if name.startswith("budget-") else name
        steps = LIMITS[name.removeprefix("budget-")][0] if group == "budget" else LIMITS["default"][0]
        item = baseline_result(rust, HERE / "controls" / (name + ".bnt"), capture, steps)
        doc = read(capture / DOCS[0])
        if name == "forms":
            for rule in rules["unchanged"]:
                body, _ = subject(item, rule["symbol"])
                require(field(body["body"], rule["path"]) == rule["value"], f"変更しない束縛型: {rule['symbol']}")
                check(capture, rule["symbol"], "accepted")
        compared = []
        for rule in rules[group]:
            symbol, variant, expected = (rule[k] for k in ("symbol", "variant", "verdict"))
            modified = deepcopy(doc)
            surface, key = subject(modified["inputs"][0], symbol)
            require(surface["effectiveProofSteps"] == steps, f"{symbol}: 本体の上限")
            if symbol == "opened":
                require(surface["header"]["rangeParams"] == ["path"], "開いた文脈に入らない")
            else:
                require(surface["header"]["rangeParams"] == [], "閉じた文脈に入らない")
            if args.stage2 and expected == "rhs-rejected":
                # 受理した 0 の原本のうち、右辺を検査する型だけを偽の関係へ差し替える。
                true, = [r for r in rules["zero"] if r["symbol"] == symbol and r["variant"] == "true"]
                change(surface["body"], dict(rule, before=true["after"]))
            else:
                change(surface["body"], writer_rule(rule) if args.stage2 else rule, reverse=args.stage2)
            if args.stage2 and expected != "rhs-rejected":
                variant = "base"
            folder = case / (symbol + "-" + variant)
            copies(capture, folder, modified)
            ledger.append(dict(case=name, key=key, **rule))
            if args.stage2:
                original, _ = subject(item, symbol)
                ledger[-1]["writer"] = field(original["body"], rule["path"])
            if symbol not in compared:
                check(capture, symbol, "accepted")
                compared.append(symbol)
            check(folder, symbol, "accepted" if args.stage2 and expected != "rhs-rejected" else expected)
            if group == "budget" and name == "budget-default" and symbol in ("probe", "last"):
                base_diff = case / (symbol + "-desugar-base")
                edit_diff = case / (symbol + "-desugar-related")
                copies(capture, base_diff, modified if args.stage2 else doc, golden=True)
                copies(capture, edit_diff, doc if args.stage2 else modified, golden=True)
                if lean_dir is not None:
                    for diff in (base_diff, edit_diff):
                        try:
                            desugar(lean_dir, diff, len(item["definitions"]))
                        except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as error:
                            errors.append(str(error))
            if (group == "zero" and rule["variant"] == "true"
                    and (symbol == "probe" or args.stage2)):
                # Rust が拒否するため、この入力の通常 corpus はない。基の 0 と同じ束縛型を
                # 保ち、続きだけを late-reject.bnt と同じ呼出しにする。表層検査専用である。
                late = case / ("late" if symbol == "probe" else "late-opened")
                late_doc = deepcopy(doc) if args.stage2 else modified
                late_surface, _ = subject(late_doc["inputs"][0], symbol)
                require(field(late_surface["body"], rule["path"]) == rule["after"], "後続の対照に真の関係がない")
                late_rule = rules["late"]
                if args.stage2:
                    _, local_need = subject(late_doc["inputs"][0], "need")
                    require(local_need == need_key, "後続の参照先が異なる")
                    late_rule = dict(late_rule, after=continuation)
                change(late_surface["body"], late_rule)
                copies(capture, late, late_doc)
                check(late, symbol, "later-rejected")
    # 通常の Rust が拒否したソースには交換を要求しない。
    negative = out / "late-reject"
    negative.mkdir()
    baseline_result(rust, HERE / "controls/late-reject.bnt", negative / "original", LIMITS["default"][0])
    for entry in ("file", "project"):
        for name in ("9000", "default"):
            capture = args.retry_output / "bind-slot" / entry / name
            doc = read(capture / DOCS[0])
            body_expected = LIMITS[name][0]
            raw, _ = subject(doc["inputs"][0], "probe")
            require(raw["effectiveProofSteps"] == body_expected, "後続の葉がある対照の上限が異なる")
            rule, = [r for r in rules["budget"] if r["symbol"] == "probe"]
            path = out / f"bind-slot-{entry}-{name}"
            path.mkdir()
            base, changed = path / "base", path / "related"
            modified = deepcopy(doc)
            surface, key = subject(modified["inputs"][0], "probe")
            change(surface["body"], rule, reverse=args.stage2)
            copies(capture, base, modified if args.stage2 else doc)
            copies(capture, changed, doc if args.stage2 else modified)
            entry_record = dict(case=path.name, key=key, **rule)
            if args.stage2:
                entry_record["writer"] = field(raw["body"], rule["path"])
                entry_record["matchesPriorManualType"] = entry_record["writer"] == rule["after"]
            ledger.append(entry_record)
            check(base, "probe", "later-rejected")
            # 往復なしの厳密検査には後続の葉の証明書がない。受理は別の比較実行で判定する。
            check(changed, "probe", "later-rejected")
            if lean_dir is not None:
                definitions = [d for d in doc["inputs"][0]["definitions"] if "inScope" in d["scope"]]
                index, = [i for i, d in enumerate(definitions) if d["name"].endswith(f" ({key})")]
                for folder in (base, changed):
                    related = folder == changed
                    record = dict(case=path.name, variant=folder.name,
                                  expected="rechecked" if related else "terminal-rejected")
                    try:
                        record.update(cycle(lean_dir / "surfaceCheck", args.solver, folder,
                                            [0, index, 1], body_expected, related=related))
                    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as error:
                        errors.append(f"{path.name}/{folder.name}/proof: {error}")
                        record["issue"] = str(error)
                    proof_results.append(record)
    write(out / "bind-slot-proof-results.json", proof_results)
    write(out / "type-ledger.json", ledger)
    write(out / "surface-results.json", observations)
    write(out / "issues.json", errors)
    require(not errors, f"{len(errors)} 件の先行確認に問題がある。issues.json を確認する")
    if args.stage2 and lean_dir is not None:
        known_inputs(args, out)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rust", type=Path, required=True)
    parser.add_argument("--lean-dir", type=Path)
    parser.add_argument("--solver", type=Path, help="formal-exchange の answer_proof_queries")
    parser.add_argument("--head", required=True)
    parser.add_argument("--retry-output", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--stage2", action="store_true", help="修正後の書き出しを原本とする")
    args = parser.parse_args()
    if (args.lean_dir is None) != (args.solver is None):
        parser.error("--lean-dir と --solver は同時に指定する")
    args.rust = args.rust.resolve(strict=True)
    out = args.output.resolve()
    args.lean_dir = None if args.lean_dir is None else args.lean_dir.resolve(strict=True)
    out.mkdir(parents=True)
    execs = {"benitoite": args.rust}
    if args.lean_dir is not None:
        args.solver = args.solver.resolve(strict=True)
        execs.update({name: args.lean_dir / name for name in ("surfaceCheck", "desugarDiff")})
        execs["answer_proof_queries"] = args.solver
    provenance(out, args.head, execs)
    local_controls(args, out)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as error:
        sys.exit(f"先行確認を完了できない: {error}")
