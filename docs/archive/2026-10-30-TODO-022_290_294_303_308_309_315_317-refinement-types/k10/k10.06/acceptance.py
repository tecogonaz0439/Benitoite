"""元資料と Rust・Lean の証拠を一入力・一条件で結び、S10 を作る。"""

import argparse
from collections import Counter
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
ROOT = next(p for p in HERE.parents if (p / "scripts/check.sh").is_file())
sys.path.insert(0, str(ROOT / "scripts/check"))
import formal_plan as fp
from surface import read as observed_lean

DOCS = ("corpus", "builtins", "stdlib")


def check(ok, message):
    if not ok:
        raise ValueError(message)


def commit_id(value):
    return isinstance(value, str) and re.fullmatch(r"[0-9a-f]{40}", value) is not None


def association(row):
    return fp._row_key(row["key"]), row["condition"]


def artifact(root, ref):
    return root / fp._artifact(root, ref)


def exactly(rows, identify, expected, label):
    index = fp._unique(rows, identify, label)
    check(index.keys() == expected, f"{label}: 欠落 {sorted(expected - index.keys(), key=str)}、余分 {sorted(index.keys() - expected, key=str)}")
    return index


def observed_bodies(corpus):
    """照会の有無とは無関係に、交換に本体がある定義を読む。"""
    for row in corpus["definitions"]:
        scope = row["scope"]
        check(len(scope) == 1, "定義の範囲の形が異なる")
        if "inScope" in scope:
            surface = scope["inScope"]["surface"]
            upper = surface["implementation"] is not None and surface["method"] is None
            if upper:
                check(surface["effectiveProofSteps"] is None and surface["header"]["proofSteps"] is None,
                      "上位辞書に利用者本体の上限がある")
            elif surface["package"] != "standard":
                name, sep, key = row["name"].rpartition(" (")
                check(sep and re.fullmatch(r"fn:[0-9]+\)", key), "利用者本体の鍵が異なる")
                yield dict(definition=name, owner=surface["package"], value=surface["effectiveProofSteps"],
                           attribute=surface["header"]["proofSteps"])


def body_key(row):
    return row["owner"], row["definition"]


def body_limits(root, corpus, inventory_ref, condition):
    fixture = fp._read(artifact(root, condition["fixture"]))
    sources = fp._unique(fixture, lambda row: row["name"], "元資料の索引")
    declared = {fp._canonical(row["ref"]) for row in sources.values()}
    for row in sources.values():
        artifact(root, row["ref"])
    source = fp._read(artifact(root, inventory_ref))
    check(all(source[field] == condition[field] for field in ("key", "condition", "fixtureSha256")),
          "独立した本体目録が別の入力条件を指す")
    expected = fp._unique(source["bodies"], body_key, "元資料の本体")
    observed = exactly(list(observed_bodies(corpus)), body_key, expected.keys(), "交換の本体")
    result = []
    for key, body in observed.items():
        want = expected[key]
        check(fp._canonical(want["declaration"]) in declared, "宣言が元資料の索引にない")
        declaration = artifact(root, want["declaration"])
        start, end = want["location"]
        text = declaration.read_bytes()
        check(0 <= start < end <= len(text) and text[start:end].decode() == want["symbol"],
              f"{key}: 元の宣言位置が違う")
        value, origin = want["value"], want["source"]
        check(type(value) is int and 0 < value <= 2**64 - 1 and origin in {
            "function", "entryPackage", "dependencyPackage", "commandLine", "default"
        }, f"{key}: 独立した上限の値または出どころが不正")
        check((body["value"], body["attribute"]) == (value, value if origin == "function" else None),
              f"{key}: 交換と元資料の実効上限が違う")
        recorded = want["checkedLimit"]
        check(recorded == dict(value=value, source=origin), f"{key}: Rust の選択と元資料から求めた上限が違う")
        result.append(dict(definition=body["definition"], owner=body["owner"], value=body["value"], source=recorded["source"],
                           expectedOwner=want["owner"], expectedValue=value, expectedSource=origin,
                           declaration=want["declaration"], independentEvidence=inventory_ref, comparison="match"))
    return result


def rust_verdict(root, ref, condition, head):
    evidence = fp._read(artifact(root, ref))
    check(evidence["head"] == head and all(evidence[field] == condition[field]
          for field in ("key", "condition", "fixtureSha256", "entry")),
          "Rust の証拠が別の版または入力条件を指す")
    report_path = artifact(root, evidence["report"])
    code = evidence["exit"]
    check(type(code) is int and code >= 0, "Rust の終了が不正")
    diag, location = None, None
    if code in (0, 2):
        report = fp._read(report_path)
        projection = evidence.get("projection")
        if projection is None:
            check(report["executed"] is False, "Rust の通常の検査報告ではない")
        else:
            check(projection == "r70.24-disequality-10-default", "保存済みの投影の種類が違う")
            [pair] = report
            report = pair["old"]
            check(report["exit"] == code and report["group"] == "r70.24" and report["name"] == "disequality-10"
                  and report["options"] == [] and report["cwd"] == "." and report["entry"] == condition["entry"]["requested"],
                  "保存済みの採否が別の入口または条件を指す")
        errors = [item for item in report["diagnostics"] if item["severity"] == "error"]
        if code == 0:
            check(report["status"] == "ok" and not errors, "Rust の受理と報告が違う")
        else:
            check(report["status"] == "checkError" and errors, "Rust の通常の拒否と報告が違う")
            first = errors[0]
            diag = first["code"]
            pos = first["primary"]
            if pos is not None:
                remap = evidence.get("sourceRemap", {})
                check(isinstance(remap, dict) and all(fp._string(k) and fp._string(v) for k, v in remap.items()),
                      "旧版の診断位置の対応表が不正")
                location = dict(source=remap.get(pos["file"], pos["file"]), start=pos["start"]["offset"], end=pos["end"]["offset"],
                                path=None, index=None)
    elif report_path.stat().st_size:
        fp._read(report_path)
    return dict(exit=code, status={0:"accepted", 2:"rejected"}.get(code, "failed"),
                code=diag, location=location, artifact=ref)


def lean_verdict(root, expected, proof, body):
    fp._fields(proof, "status resultOk productionResultOk proofStatus rejectedCertificates terminalArtifact limits",
               "S10 の Lean の観測")
    status = proof["status"]
    terminal = proof["terminalArtifact"]
    check(status in {"accepted", "rejected", "unknown", "preparationFailed", "outOfScope", "notRun"}
          and proof["proofStatus"] in {"complete", "incomplete", "notRun"}, "Lean の終端の状態が不正")
    if terminal is not None:
        report = fp._read(artifact(root, terminal))
        check((report["group"], report["input"], report["definition"]) == (*fp._input_key(expected["surfacePlan"]["surfaceKey"]), None),
              "実入口の終端の入力鍵が違う")
        result = report.get("result")
        check((None if result is None else result["ok"]) is proof["resultOk"], "実入口の終端と resultOk が違う")
    elif status in {"accepted", "rejected"} or proof["resultOk"] is not None:
        raise ValueError("実入口の終端が欠落")
    if status == "accepted":
        check(proof["resultOk"] is True and proof["proofStatus"] == "complete"
              and proof["rejectedCertificates"] == 0, "Lean の必須処理が終わっていない")
        check(all(row["comparison"] == "match" for row in body), "独立照合に未解決の本体がある")
    return proof


def classify(after, before, lean, old_reason):
    # 停止・失敗を通常の診断の変化から分ける。
    if after["exit"] == 3 or (before is not None and before["exit"] == 3):
        return "internal", "Rust が内部診断で停止した"
    if after["status"] not in {"accepted", "rejected"} or (before is not None and before["status"] not in {"accepted", "rejected"}):
        return "notComparable", "必須の Rust の検査の終端がない"
    if after["status"] == "accepted" and lean["status"] != "accepted":
        return "notComparable", f"現行 Rust の受理に対する Lean の終端が {lean['status']}"
    if before is None:
        check(fp._string(old_reason), "旧版の欠落には理由が要る")
        return "currentOnly", old_reason
    if before["status"] == "rejected" and after["status"] == "accepted":
        return "newAccepted", None
    if before["status"] == "accepted" and after["status"] == "rejected":
        return "newRejected", None
    if all(before[k] == after[k] for k in ("exit", "status", "code", "location")):
        return "unchanged", None
    return "entryRejected", "両版が拒否したが符号または位置が違う"


def join(root, conditions, observations):
    planned = fp._unique(conditions, association, "S10 の採取計画")
    actual = exactly(observations, association, planned.keys(), "S10 の証拠")
    rows = []
    for key, spec in planned.items():
        obs = actual[key]
        for field in ("fixtureSha256", "entry", "afterHead", "beforeHead"):
            check(spec[field] == obs[field], f"{key}: 別条件の証拠 ({field})")
        check(fp._sha(spec["fixtureSha256"]) and commit_id(spec["afterHead"]), f"{key}: 完全 ID または SHA-256 が不正")
        check(fp.digest(artifact(root, spec["fixture"])) == spec["fixtureSha256"], f"{key}: 元資料の指紋が違う")
        after = rust_verdict(root, obs["after"], spec, spec["afterHead"])
        before = None if obs["before"] is None else rust_verdict(root, obs["before"], spec, spec["beforeHead"])
        check(before is None or commit_id(spec["beforeHead"]), "旧版の完全 ID がない")
        body = []
        if after["status"] == "accepted":
            exchange = obs["exchange"]
            corpus = fp._read(artifact(root, exchange))
            [item] = corpus["inputs"]
            check((item["group"], item["name"]) == key[0][:2] and not item["excluded"],
                  f"{key}: 交換の元入力が違う")
            body = body_limits(root, item, obs["independent"], spec)
        else:
            check(obs["independent"] is None and obs["exchange"] is None, "未受理に本体の観測がある")
        lean = lean_verdict(root, spec, observed_lean(root, spec, obs), body)
        classification, reason = classify(after, before, lean, spec["oldReason"])
        material = spec.get("surfacePlan")
        if (material is not None and material["production"] and obs["surface"] is not None
                and lean["status"] != "outOfScope" and lean["productionResultOk"] is None):
            note = "割り当てた倍率 1 の終端がない"
            reason = note if reason is None else f"{reason}。{note}"
        if any(row["priority"] is None for row in lean["limits"]):
            missing = "一括が借用したラウンド 0 の終端応答には、その入口で発行した照会がない"
            reason = missing if reason is None else f"{reason}。{missing}"
        rows.append(dict(key=spec["key"], condition=spec["condition"], fixtureSha256=spec["fixtureSha256"],
                         entry=spec["entry"], bodyLimits=body, beforeHead=spec["beforeHead"],
                         afterHead=spec["afterHead"], before=before, after=after, lean=lean,
                         classification=classification, reason=reason))
    return rows


def summarize(rows):
    groups = Counter(row["classification"] for row in rows)
    compared = sum(groups[k] for k in ("unchanged", "newAccepted", "newRejected", "entryRejected"))
    p1 = [row for row in rows if row["after"]["status"] == "accepted"]
    unresolved = [row for row in p1 if row["lean"]["status"] != "accepted"]
    check(len(rows) == compared + sum(groups[k] for k in ("currentOnly", "internal", "notComparable")),
          "比較対象と未確認が全行と一致しない")
    return dict(rows=len(rows), compared=compared, classifications=dict(groups), p1=len(p1),
                p1Violations=[dict(key=row["key"], condition=row["condition"])
                              for row in unresolved if row["lean"]["status"] == "rejected"],
                p1Unresolved=[dict(key=row["key"], condition=row["condition"], lean=row["lean"]["status"])
                              for row in unresolved])


def read_s10(args):
    rows = join(args.root, fp._read(args.conditions), fp._read(args.observations))
    summary = summarize(rows)
    output = args.root if getattr(args, "output", None) is None else args.output.resolve()
    if output != args.root:
        output.mkdir()
    with (output / "p1-acceptance.jsonl").open("x", encoding="utf-8") as stream:
        for row in rows:
            stream.write(fp._canonical(row) + "\n")
    fp._write(output / "s10-summary.json", summary)
    return bool(summary["p1Unresolved"] or any(
        row["classification"] in {"internal", "notComparable"} for row in rows))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("root", "conditions", "observations"):
        parser.add_argument(arg, type=Path)
    parser.add_argument("--output", type=Path, help="既存の S10 を上書きせず、再結合の結果を別に保存する")
    sys.exit(read_s10(parser.parse_args()))


if __name__ == "__main__":
    main()
