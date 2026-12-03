#!/usr/bin/env python3
"""限定読解の内訳と、既存V10条件の実測済み範囲を分ける。"""
import collections
import gzip
import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent


def category(row):
    path = row["path"]
    name = Path(path).name
    if "/real-source-" in path and "source-analysis-" in name:
        return "Lean source-analysis corpus" if name.endswith(".json.gz") else "比較報告・固定変異の判定"
    if name.endswith((".stdout", ".stderr", ".log")):
        return "stdout/stderr/log"
    if "/certificates" in path or name.startswith("response"):
        return "証明応答・証明書"
    if "/queries-" in path or name.startswith("quer"):
        return "照会・照会索引"
    if "answers" in name:
        return "応答索引"
    if any(x in name for x in ("interval-material", "interval-manifest", "interval-observations", "interval-summary")):
        return "Rust区間material・manifest・観測・要約"
    if name.endswith((".bnt", ".mode", ".diag.json")):
        return "fixtureソース・固定診断"
    if any(x in name for x in ("corpus", "builtins", "stdlib")):
        return "元/隔離済み交換corpus・表"
    if "coverage" in name:
        return "網羅性の入力・結果"
    if "proof-report" in name:
        return "独立証明の台帳"
    if "exchange-results" in name:
        return "独立caseの結果"
    if "report" in name or "summary" in name:
        return "比較報告・固定変異の判定"
    return "固定対照の生成入力・索引等"


def main():
    rows = [json.loads(line) for line in gzip.open(HERE / "attributions.jsonl.gz", "rt")]
    groups = []
    for coverage in sorted({x["coverage"] for x in rows if not x["semantic_complete"]}):
        selected = [x for x in rows if x["coverage"] == coverage]
        by_kind = collections.defaultdict(list)
        for row in selected:
            by_kind[category(row)].append(row)
        groups.append(dict(coverage=coverage, references=len(selected), file_kinds=[dict(kind=kind, references=len(items),
            examples=[dict(part=x["part"], path=x["path"], left=x["left"], right=x["right"]) for x in items[:2]]) for kind, items in sorted(by_kind.items())]))
    assert sum(x["references"] for x in groups) == 9237
    assert next(x for x in groups if x["coverage"] == "role_only")["references"] == 2979
    assert next(x for x in groups if x["coverage"] == "role_only; exact_input_owner_and_source_contract_inference")["references"] == 5708
    base = "../../../../v10.09/current-readback-b34f50226/"
    criteria = [
        ("六入口・独立交換・全関係", "確認済み", "六比較器、固定件数/実key、独立named62定義/52表層/coverage9、区間/VM、非表層69 stdout861行を現在側原読解で確認。旧新70比較の実argv/結果/子終了/集計は本記録でも一致。", base + "results.md#通常名前付き独立交換と既存の境界"),
        ("P1・倍率・終端", "確認済み", "現在側の全1951入力を固定対象外と区分し、production倍率1と比較/再検査の終端を結合。未到達・正式準備失敗・未承認不一致・P1違反・交換未完0。", base + "results.md#固定行製品倍率と証明交換"),
        ("上限・本体所有・独立S10", "確認済み", "5入力56照会、独立1951期待/1952結果、52014本体と所有/属性/継承値、照会なし49501本体も原読解済み。whole停止を受理へ変換していない。", base + "results.md#独立-s10c16-と-e0519"),
        ("C16・E0519位置", "確認済み", "固定期待524=拒否499+catalog外24+whole特別拒否1を実分類/keyで区別。拒否欄500は符号/主位置/理由、whole UTF8位置→fn:43/82481も原読解済み。", "c16-populations.json"),
        ("外部除外", "確認済み", "通常外部正例33、独立交換と別本体、旧の外部型/外部関数を理由とする除外各0を現在側で確認。catalog外24と分離。", base + "results.md#通常名前付き独立交換と既存の境界"),
        ("旧対新の差", "担当範囲の判定/母数/既知差を確認、詳細raw全leafの直接再読は限定", "本記録は70比較、build28→18、唯一のrow差E0519、全実input-owner、全共通Rust区間観測差を確認。表層/named/正式proofの入口差2と全体の残る計数は統合側の別担当。raw9237は判定条件未確認という件数ではない。", "results.md#正式二報の全欄と担当範囲"),
    ]
    output = dict(candidate="b34f502269fa717c98150c05cc792f2a10e42012", total_references=9897,
                  complete_changed_payload_or_fixed_source=660, limited_references=9237, limited_groups=groups,
                  v10_criteria=[dict(condition=a, current_candidate_status=b, evidence_scope=c, evidence=d) for a, b, c, d in criteria],
                  semantic_complete_is_new_acceptance_gate=False,
                  limitation="semantic_completeはこのraw詳細読解の記述的な欄であり、既存V10へ追加した合否条件ではない。現在側の必須条件の実測済み範囲と、旧新rawの各leafをもう一度独立に読んだ範囲を分ける。",
                  concrete_new_unapproved_verdict_counterexample_found=False,
                  unresolved_cause_examples=[dict(case="CheckedIndex", observation="同じ6照会/証明書に追加のwriteCertificate/node1とsearch/node1。最終1used/5unusedと上限/受理は不変。", unknown="その2操作を発した実装の単一分岐", evidence="checked-index-actions-reading.json"),
                    dict(case="range-selection-waits .main", observation="実区間操作-1、末尾whole127→126。値・幅・ピーク・停止・警告不変、.size自体の費用25不変。", unknown="1操作を省いたRust解析の単一分岐。範囲宣言対応との同時観測を因果へ昇格しない。", evidence="observation-differences-reading.json")],
                  potentially_release_relevant_unknown="特定の未承認判定差・P1違反・上限/所有の不一致候補はこの残余から検出していない。未読rawの全意味一致の主張を残余表から導かず、旧差の全体判定は統合レビューへ引き渡す。",
                  designer_acceptance=False)
    raw = (json.dumps(output, ensure_ascii=False, indent=2) + "\n").encode()
    (HERE / "residual-scope.json").write_bytes(raw)
    print(json.dumps(dict(bytes=len(raw), sha256=hashlib.sha256(raw).hexdigest(), limited=9237)))


if __name__ == "__main__":
    main()
