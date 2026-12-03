"""拒否の対応表と、独立した診断資料から C16 への結び付けを照合する。"""
import argparse
from collections import Counter
import csv
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys


HERE = Path(__file__).resolve().parent
CRATE = Path("crates/benitoite")
REPO = next(root for root in HERE.parents if (root / CRATE / "Cargo.toml").is_file())
FIXTURES = CRATE / "tests/desugar_export"
ROUTING = FIXTURES / "routing-manifest.json"
MAPPING = HERE / "rejection-reasons.json"
VERSIONS = {
    "start": ("3c0d927c651fc4a6e2bd5dffdaab73eeed68234c", HERE.parent.parent / "r50/r50.20c/expected.json"),
    "end": ("203b2ee7645c6f5a5209bbd1d0059ff616c0f5c1", HERE.parent / "r60.23/expected.json"),
}
NEW_GOLDENS = HERE.parent / "r60.23/new-goldens.tsv"
SCOPE_REASONS = {"notCovered", "atomicCoverOnly", "unknownSource", "budgetExceeded", "undeterminedRange"}
PROOF_REASONS = {
    ("E0474", "refuted"), ("E0474", "unproved"),
    ("E0475", "stepsExceeded"), ("E0475", "representation"), ("E0481", "representation"),
}
SHARED_SCOPE = {"notCovered", "unknownSource", "budgetExceeded"}
EFFECT_SCOPE = {"notCovered", "atomicCoverOnly", "unknownSource"}
OTHER_REASONS = {(c, "hiddenLayerConflict") for c in ("E0401", "E0474")} | {
    (c, "denyWarnings") for c in ("W0405", "W0406")
}
KNOWN_NARROWER = ("golden", "request-widen-rejected", "program", None)


def require(ok, message):
    if not ok:
        raise ValueError(message)


def read(path):
    return json.loads(path.read_bytes())


def json_lines(data):
    return [json.loads(line) for line in data.splitlines()]


def key(input_, group="golden"):
    return dict(group=group, input=input_, kind="program", name=None)


def row_key(row):
    k = row["key"]
    return k["group"], k["input"], k["kind"], k["name"]


def index(rows, by):
    result = {}
    for row in rows:
        k = by(row)
        require(k not in result, f"鍵の重複: {k}")
        result[k] = row
    return result


def git_file(commit, path):
    return subprocess.check_output(
        ["git", "cat-file", "blob", f"{commit}:{path.as_posix()}"], cwd=REPO,
    )


def primary(diagnostic):
    label = diagnostic["primary"]
    if label is None:
        return None
    source, start, end = label["file"], label["start"]["offset"], label["end"]["offset"]
    path = PurePosixPath(source)
    require(not path.is_absolute() and ".." not in path.parts and 0 <= start <= end,
            f"一次位置が不正: {label}")
    return dict(source=source, start=start, end=end, path=None, index=None)


def evidence_ref(path, data, kind, *, line=None, commit=None):
    return dict(path=path.as_posix(), sha256=hashlib.sha256(data).hexdigest(),
                bytes=len(data), kind=kind, line=line, commit=commit)


def outcome_from_diagnostics(records):
    return [row for row in records if row["severity"] == "error"]


def expected_refs(expected):
    return [x for x in expected["evidence"] if x["path"].endswith(".diag.json")]


def approved_snapshot(side, commit, source):
    # 保存した診断と拒否の表は当時の版で照合する。証拠の再固定後も当時の記録は書き換えない
    # （設計書 07-03「結果の保存と引用」）。
    snapshot = json.loads(git_file(commit, source.relative_to(REPO)))
    current = read(source)

    def without_fingerprints(rows):
        return [
            dict(row, evidence=[{k: v for k, v in ref.items() if k not in ("bytes", "sha256")}
                                for ref in row["evidence"]])
            for row in rows
        ]

    require(without_fingerprints(snapshot) == without_fingerprints(current),
            f"{side}: 再固定に証拠のバイト数と SHA-256 以外の差がある")
    for old, new in zip(snapshot, current):
        for saved, ref in zip(old["evidence"], new["evidence"]):
            if saved != ref:
                path = Path(ref["path"])
                actual = evidence_ref(path, (REPO / path).read_bytes(), "goldenDiagnostic")
                require(all(actual[field] == ref[field] for field in ("bytes", "sha256")),
                        f"{side} {row_key(new)}: 再固定した証拠と実ファイルが不一致")
    return snapshot


def approved_links(side, observed_codes, observed_reasons):
    commit, source = VERSIONS[side]
    expected = index(approved_snapshot(side, commit, source), row_key)
    routing = {(r["group"], r["name"]): r["excluded"] for r in json.loads(git_file(commit, ROUTING))}
    raw_path = HERE / f"cli-{side}.jsonl"
    raw_bytes = raw_path.read_bytes()
    raw = index(enumerate(json_lines(raw_bytes), 1), lambda pair: row_key(pair[1]))
    used = set()
    covered = set()
    rows = []
    for k, fixed in expected.items():
        if fixed["rust"]["code"] is not None:
            covered.add(fixed["rust"]["code"])
        if fixed["rust"]["status"] != "rejected":
            continue
        reason = fixed["reason"]
        sidecars = expected_refs(fixed)
        require(len(sidecars) <= 1, f"{k}: 診断の参照が一意でない")
        if sidecars:
            (original,) = sidecars
            path = Path(original["path"])
            data = git_file(commit, path)
            evidence = evidence_ref(path, data, "goldenDiagnostic", commit=commit)
            require(all(evidence[f] == original[f] for f in ("path", "sha256", "bytes")),
                    f"{side} {k}: 承認済みの証拠と不一致")
            records = json_lines(data)
        else:
            require(k in raw, f"{side} {k}: 元の診断 JSON が無い")
            line, capture = raw[k]
            used.add(k)
            # この表と一緒に移せるよう、採取した資料は表と同じディレクトリからの相対パスで引く。
            evidence = evidence_ref(raw_path.relative_to(HERE), raw_bytes,
                                    "cliEntryReport" if reason == "noMainFile" else "cliDiagnostic",
                                    line=line)
            if reason == "noMainFile":
                report = capture["report"]
                require(capture["exit"] == 2 and report["status"] == "usageError"
                        and [x["path"] for x in report["requestedTargets"]] == [k[1]],
                        f"{side} {k}: 元の入口報告と不一致")
                records = report["diagnostics"]
            else:
                require(capture["exit"] == 2, f"{side} {k}: 元の CLI の終了が 2 でない")
                records = capture["diagnostics"]
        errors = outcome_from_diagnostics(records)
        require(errors, f"{side} {k}: 元の診断 JSON に誤りが無い")
        first = errors[0]
        code, location = first["code"], primary(first)
        if reason == "noMainFile":
            require(len(errors) == 1 and "has no `main.bnt`" in first["message"]
                    and code is None and location is None
                    and routing[k[:2]] == [f'entry: NoMainFile {{ dir: "{CRATE / k[1]}" }}'],
                    f"{side} {k}: NoMainFile の入口と証拠が不一致")
        elif reason == "budgetExceeded":
            require(code == "E0519" and location is not None
                    and location["source"] == "budget-whole-inner.bnt",
                    f"{side} {k}: 全体の予算の診断と一次位置が必要")
            if side == "end":
                scope = first["data"]["scope"]
                require(scope["reason"] == reason and any(
                    b["scope"] == "whole" and b["resource"] == "operations" for b in scope["budget"]
                ), f"{side} {k}: 同じ予算の項目に whole / operations がない")
            else:
                require(any("whole operations limit" in note for note in first["notes"]),
                        f"{side} {k}: 旧形式に全体の演算の上限がない")
        else:
            require(reason == "rustDiagnostic"
                    and [f"Some({x['code']})" for x in errors] ==
                    [x.split(":", 1)[0] for x in routing[k[:2]]],
                    f"{side} {k}: 元の診断列と corpus の固定期待が不一致")
        require(code == fixed["rust"]["code"]
                and (fixed["rust"]["location"] is None or location == fixed["rust"]["location"])
                and (reason == "budgetExceeded" or location == fixed["rust"]["location"]),
                f"{side} {k}: 元の符号または一次位置と C16 が不一致")
        collect(records, observed_codes, observed_reasons)
        rows.append(dict(key=fixed["key"], comparison=fixed["comparison"], c16Reason=reason,
                         rustCode=fixed["rust"]["code"], rustLocation=fixed["rust"]["location"],
                         diagnosticCode=code, diagnosticLocation=location, evidence=evidence))
    require(raw.keys() == used, f"{side}: 未使用の CLI の証拠 {raw.keys() - used}")
    exclusions = {(*p, "program", None) for p, values in routing.items() if values}
    require(exclusions == {row_key(x) for x in rows if x["comparison"] == "excluded"},
            f"{side}: corpus の除外と C16 の鍵の集合が不一致")
    return rows, covered


def collect(records, observed_codes, observed_reasons):
    for record in records:
        code = record["code"]
        if code is not None:
            observed_codes.add(code)
        scope = record.get("data", {}).get("scope")
        if scope is not None:
            observed_reasons.add((code, scope["reason"]))
            if scope["reason"] == "undeterminedRange":
                require(scope["role"] == "admission", "undeterminedRange が admission 以外にある")


def new_inventory(observed_codes, observed_reasons):
    with NEW_GOLDENS.open() as src:
        roster = index(csv.DictReader(src, delimiter="\t"), lambda row: row["input"])
    path = HERE / "new-corpus.jsonl"
    rows = index(json_lines(path.read_bytes()), lambda row: row["input"])
    require(rows.keys() == roster.keys(), "新しい golden と Rust の観測の鍵の集合が不一致")
    for name, golden in roster.items():
        observation = rows[name]
        require(observation["exit"] in {0, 2}, f"{name}: Rust が正常な採否を返さなかった")
        collect(observation["diagnostics"], observed_codes, observed_reasons)
        errors = outcome_from_diagnostics(observation["diagnostics"])
        require(bool(errors) == (observation["exit"] == 2), f"{name}: 終了状態と誤り診断が不一致")
        if golden["diagnostic"] != "-":
            collect(json_lines((REPO / CRATE / golden["diagnostic"]).read_bytes()),
                    observed_codes, observed_reasons)
        options = (REPO / CRATE / name).with_suffix(".options")
        deny = options.exists() and "--deny-warnings" in options.read_text().split()
        require(deny == observation["goldenDenyWarnings"], f"{name}: golden の指定と観測が不一致")
        if deny:
            require(observation["exit"] == 0 and observation["diagnostics"]
                    and all(d["severity"] == "warning" for d in observation["diagnostics"]),
                    f"{name}: corpus の既定設定と deny 用の golden の区別がない")
    return rows


def check_mapping(required_codes, required_reasons):
    rows = read(MAPPING)
    mappings = index(rows, lambda row: (row["rustCode"], row["rustReason"], row.get("rustRole"),
                                        row_key({"key": row["key"]}) if "key" in row else None))
    codes = {r["rustCode"] for r in rows}
    reasons = {(r["rustCode"], r["rustReason"]) for r in rows}
    require(required_codes <= codes, f"対応表に符号が無い: {sorted(required_codes - codes)}")
    require(required_reasons <= reasons, f"対応表に理由が無い: {sorted(required_reasons - reasons)}")
    for code in required_codes:
        require((code, None, None, None) in mappings, f"{code}: 理由が記録されない行の対応が無い")
    for (code, reason, role, k), row in mappings.items():
        lean, relation = row["leanReason"], row["relation"]
        require(re.fullmatch(r"[EW][0-9]{4}", code), f"不正な Rust の符号: {code}")
        if code == "E0519" and reason in SHARED_SCOPE and role == "required" and k is None:
            require(relation == "same" and lean == reason, f"{reason}: 受理の段の理由と不一致")
        elif k == KNOWN_NARROWER:
            require((code, reason, role, lean, relation) ==
                    ("E0519", "unknownSource", "widen", None, "rustNarrower"),
                    "射影範囲の拡大の既知差が不正")
        else:
            require(relation == "noLeanCounterpart" and lean is None,
                    f"{code}/{reason}/{role}: 対応の無い理由を一致にした")
    for reason in SHARED_SCOPE:
        require(("E0519", reason, "required", None) in mappings,
                f"{reason}: Lean の受理の段の対応が無い")
    for reason in EFFECT_SCOPE:
        require(("E0519", reason, "effect", None) in mappings,
                f"{reason}: 効果の被覆の行が無い")
    require(("E0519", "atomicCoverOnly", "required", None) in mappings,
            "必須の判定で生じない atomicCoverOnly の対応が無い")
    require(("E0519", "undeterminedRange", "admission", None) in mappings,
            "範囲の引数が決まらない場合の対応が無い")
    require(("E0519", "unknownSource", "widen", KNOWN_NARROWER) in mappings,
            "射影範囲の拡大の既知差が無い")
    return rows


def c16_rows(path):
    if path.suffix == ".jsonl":
        return json_lines(path.read_bytes())
    doc = read(path)
    return doc["rows"] if isinstance(doc, dict) else doc


def verify_c16(paths, links, new_rows, *, exact=False, legacy_null=False):
    count = verify_c16_rows((row for path in paths for row in c16_rows(path)), links, new_rows,
                            exact=exact, legacy_null=legacy_null)
    print(f"C16 実測: 拒否 {count} 行、未結合 0 行")


def verify_c16_rows(rows, links, new_rows, *, exact=False, legacy_null=False):
    # 同じ鍵の受理行が拒否を上書きしても見落とさないよう、抽出前に全行の鍵を検査する
    # （設計書 07-04「道具と置き場所」）。
    actual = {k: row for k, row in index(rows, row_key).items()
              if row["rust"]["status"] == "rejected"}
    expected = index(links, row_key)
    required = set(expected)
    if not exact:
        for name, row in new_rows.items():
            if row["exit"] == 2:
                first = outcome_from_diagnostics(row["diagnostics"])[0]
                expected[row_key({"key": key(name)})] = dict(
                    comparison="excluded", c16Reason="rustDiagnostic",
                    rustCode=first["code"], rustLocation=primary(first),
                    diagnosticCode=first["code"], diagnosticLocation=primary(first))
    missing = required - actual.keys()
    extra = actual.keys() - expected.keys()
    require(not missing and not extra,
            f"C16 の未結合: 期待にのみ {len(missing)} 行 {sorted(missing, key=repr)}, "
            f"実測にのみ {len(extra)} 行 {sorted(extra, key=repr)}")
    for k, row in actual.items():
        link = expected[k]
        require((row["comparison"], row["reason"]) == (link["comparison"], link["c16Reason"]),
                f"{k}: C16 の分類または理由が異なる")
        rust = row["rust"]
        if row["reason"] == "noMainFile":
            # 符号・位置では入口を区別できないため、書き出しのリポジトリ相対の経路も照合する
            # （設計書 07-04「道具と置き場所」）。
            require(rust.get("detail") == [f'entry: NoMainFile {{ dir: "{(CRATE / k[1]).as_posix()}" }}'],
                    f"{k}: C16 の NoMainFile の入口が異なる")
        if legacy_null and rust["code"] is None and rust["location"] is None and link["rustCode"] is not None:
            # 旧書き出しは符号を detail にだけ持つ（設計書 07-04「道具と置き場所」）。
            detail = rust.get("detail")
            require(row["reason"] == "rustDiagnostic" and isinstance(detail, list) and detail
                    and detail[0].split(":", 1)[0] == f"Some({link['diagnosticCode']})",
                    f"{k}: null の判定に対応する元の診断が無い")
        else:
            require((rust["code"], rust["location"]) == (link["rustCode"], link["rustLocation"]),
                    f"{k}: C16 の符号または一次位置が異なる")
    return len(actual)


def self_test_c16(links, new_rows):
    # 固定の採取記録にある拒否を C16 の形に写す。入口の detail は別資料の書き出しから取る。
    # これは実測の C16 ではなく、結び付けを読む台本の検査である（設計書 07-04「道具と置き場所」）。
    commit, _ = VERSIONS["end"]
    routing = {(r["group"], r["name"]): r["excluded"]
               for r in json.loads(git_file(commit, ROUTING))}
    rows = []
    for link in links:
        group, input_, _, _ = row_key(link)
        rows.append(dict(key=link["key"], comparison=link["comparison"], reason=link["c16Reason"],
                         rust=dict(status="rejected", code=link["rustCode"],
                                   location=link["rustLocation"], detail=routing.get((group, input_)))))
    count = verify_c16_rows(rows, links, new_rows)
    print(f"自己検査の正例: 拒否 {count} 行、未結合 0 行")

    def rejects(label, rows, expected_error):
        try:
            verify_c16_rows(rows, links, new_rows)
        except ValueError as error:
            require(expected_error in str(error), f"{label}: 別の理由で拒否した: {error}")
        else:
            raise ValueError(f"{label}: 拒否しなかった")
        print(f"自己検査: {label}を拒否")

    by_key = index(rows, row_key)
    a, b = (by_key[row_key({"key": key(name)})] for name in
            ("testdata/modules/c11-no-main", "testdata/test/check_error"))
    swapped = {row_key(a): b["rust"]["detail"], row_key(b): a["rust"]["detail"]}
    rejects("入口の入れ替え",
            [dict(row, rust=dict(row["rust"], detail=swapped[row_key(row)]))
             if row_key(row) in swapped else row for row in rows],
            "C16 の NoMainFile の入口が異なる")
    rejects("同じ鍵の受理行の追加", [*rows, dict(a, rust=dict(a["rust"], status="accepted"))],
            "鍵の重複")


def verify_ledger(links):
    rows = json_lines((HERE / "r50-l12-ledger.jsonl").read_bytes())
    index(rows, lambda row: (row["section"], row_key(row)))
    for row in rows:
        require((HERE / row["source"].split("#", 1)[0]).is_file(),
                f"{row_key(row)}: 台帳の根拠が無い")
    for side, rejected in links.items():
        commit, source = VERSIONS[side]
        expected = set(index(read(source), row_key))
        routing = {(r["group"], r["name"], "program", None)
                   for r in json.loads(git_file(commit, ROUTING))}
        rejections = set(index(rejected, row_key))
        for row in rows:
            k = row_key(row)
            status = ("rustRejected" if k in rejections else "nonRejectionExpected" if k in expected
                      else "corpus" if k in routing else "localOnly")
            require(row["c16"][side] == status, f"{side} {k}: 旧台帳の結び付けが不一致")
    print(f"旧台帳: {len(rows)} 行、入力の鍵 {len({row_key(row) for row in rows})} 件")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="結び付けの表を独立した記録から作り直す")
    parser.add_argument("--c16", nargs="+", type=Path, help="最終の C16 を覆う部分 JSON または行の JSONL")
    parser.add_argument("--version", choices=VERSIONS, default="end")
    parser.add_argument("--legacy-null", action="store_true", help="旧形式の detail にだけある符号を照合する")
    parser.add_argument("--self-test", action="store_true", help="固定資料から正例と取り違えの対照を検査する")
    args = parser.parse_args()
    codes, reasons, links, approved = set(), set(), {}, set()
    for side in VERSIONS:
        rows, covered = approved_links(side, codes, reasons)
        links[side] = rows
        approved.update(covered)
        path = HERE / f"c16-{side}.jsonl"
        written = "".join(json.dumps(row, ensure_ascii=False, separators=(",", ":")) + "\n" for row in rows)
        if args.write:
            path.write_text(written)
        require(path.read_text() == written, f"{side}: 保存した結び付けの表が元の証拠と不一致")
        print(f"{side}: 承認済みの期待 {len(read(VERSIONS[side][1]))} 行、符号 {len(covered)} 種、"
              f"拒否の結び付け {len(rows)} 行、資料 {dict(Counter(x['evidence']['kind'] for x in rows))}、未結合 0 行")
    new_rows = new_inventory(codes, reasons)
    mapping = check_mapping(codes | approved | {"E0201", "E0212", "E0213", "E0216", "E0481", "W0405", "W0406"},
                            reasons | PROOF_REASONS | OTHER_REASONS
                            | {("E0519", name) for name in SCOPE_REASONS})
    verify_ledger(links)
    print(f"対応表: {len(mapping)} 行、{len({x['rustCode'] for x in mapping})} 符号、"
          f"{dict(Counter(x['relation'] for x in mapping))}、欠落 0")
    print(f"新しい golden: {len(new_rows)} 件、既定の CLI の拒否 "
          f"{sum(x['exit'] == 2 for x in new_rows.values())} 件、未承認")
    if args.c16:
        verify_c16(args.c16, links[args.version], new_rows, exact=args.version == "start",
                   legacy_null=args.legacy_null)
    if args.self_test:
        self_test_c16(links["end"], new_rows)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, KeyError, subprocess.CalledProcessError) as error:
        print(error, file=sys.stderr)
        sys.exit(1)
