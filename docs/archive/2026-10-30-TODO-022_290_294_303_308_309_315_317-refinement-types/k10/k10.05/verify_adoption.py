"""採否票をソース鍵で照合し、承認後の登録と C16 を確かめる。"""

import argparse
from collections import Counter
import csv
import hashlib
import json
from os.path import relpath
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
CHANGE = HERE.parents[1]
ROOT = next(parent for parent in CHANGE.parents if (parent / "scripts/check.sh").is_file())
CRATE = ROOT / "crates/benitoite"
EXCHANGE = CRATE / "tests/desugar_export"
R60 = CHANGE / "r60"
R70 = CHANGE / "r70"
sys.path[:0] = [str(ROOT / "scripts/check"), str(R60 / "r60.21")]
import formal_plan as fp
import verify_rejections as r60


def require(ok, message):
    if not ok:
        raise ValueError(message)


def records(path):
    return [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines()]


def link(path, line=None):
    return dict(fp._reference(ROOT, path), line=line)


def pair_index(rows, label):
    return fp._unique(rows, lambda row: (row["group"], row["name"]), label)


def status(value, code=None, location=None):
    return dict(status=value, code=code, location=location)


def judgment(rust, lean, comparison, reason=None):
    return dict(rust=rust, lean=lean, comparison=comparison, reason=reason)


def proposed_ok():
    return judgment(status("accepted"), status("accepted"), "matched")


def proposed_error(diagnostic):
    return judgment(status("rejected", diagnostic["code"], r60.primary(diagnostic)),
                    status("notRun"), "excluded", "rustDiagnostic")


def first_error(diagnostics):
    errors = [d for d in diagnostics if d["severity"] == "error"]
    require(errors, "独立資料にエラー診断がない")
    return errors[0]


def article(key, category, old, observed, proposed, evidence, reason, approval, source,
            loss=None, question_group=None):
    return dict(key=key, old=old, observed=observed, proposed=proposed, evidence=evidence,
                reason=reason, approval=approval, category=category, source=source, loss=loss,
                questionGroup=question_group)


def fixed_material(output):
    path = R60 / "r60.23/expected.json"
    fixed = r60.index(fp._read(path), r60.row_key)
    c16_path = R60 / "r60.21/c16-end.jsonl"
    c16 = records(c16_path)
    require(len(fixed) == 443 and len(c16) == 419, "443/419 の固定件数が違う")
    plan = dict(units=[dict(stage="surface-all", expected=list(fixed.values()))])
    # 本番の関門はそのまま呼ぶ。最初の失敗だけでは分からない行数を、同じ独立起草から別に列挙する。
    gate_error = None
    try:
        fp._require_independent_surface_expectations(plan)
    except ValueError as error:
        gate_error = str(error)
    draft = fp._draft_surface_expectations()
    require(not draft["unexplained"] and len(draft["drafts"]) == 442, "独立の起草案が 442 行でない")
    changed_refs, changes = [], []
    for item in draft["drafts"]:
        key = r60.row_key(item)
        expected = fixed[key]
        proposed = item["draft"]
        delta = {k: [expected[k], v] for k, v in proposed.items()
                 if k not in {"approval", "evidence"} and expected[k] != v}
        if delta:
            changes.append(dict(key=item["key"], fields=delta))
        refs = {ref["path"]: ref for ref in expected["evidence"]}
        for after in proposed["evidence"]:
            before = refs.get(after["path"])
            if before != after:
                changed_refs.append(dict(key=item["key"], before=before, after=after,
                                         judgmentUnchanged=not delta))
    require((gate_error is None) == (not changed_refs and not changes), "独立期待の判定が関門と一致しない")
    fp._write(output / "evidence-only.json", changed_refs)
    print(f"独立期待の関門: {gate_error or '成功'}。証拠の差 {len(changed_refs)}、判定の差 {len(changes)}。")
    routing = pair_index(fp._read(EXCHANGE / "routing-manifest.json"), "固定 routing")
    manifest = pair_index(fp._read(EXCHANGE / "exchange-manifest.json")["programs"], "固定交換")
    require(routing.keys() == manifest.keys() and len(routing) == 1832, "固定 manifest の鍵が違う")
    _fixed_c16(output, fixed, routing)
    return fixed, c16, routing, changes, gate_error


def _fixed_c16(output, fixed, routing):
    c16 = records(R60 / "r60.21/c16-end.jsonl")
    rows = []
    for item in c16:
        key = r60.row_key(item)
        expected = fixed[key]
        require(expected["rust"] == status("rejected", item["rustCode"], item["rustLocation"])
                and expected["comparison"] == item["comparison"] and expected["reason"] == item["c16Reason"],
                f"{key}: 固定 C16 と承認済みの期待が異なる")
        detail = routing[key[:2]]["excluded"] if key[:2] in routing else None
        rows.append(dict(key=item["key"], comparison=item["comparison"], reason=item["c16Reason"],
                         rust=dict(expected["rust"], detail=detail)))
    fp._write(output / "c16-fixed.json", rows)


def golden_prefix(directory, output, *, registered=False):
    # writer は golden を全部書いた後で random に移る。最初の random を読めた三文書だけを採る。
    catalog = ROOT / "formal/Benitoite/Exchange/standard/catalog.json"
    data = catalog.read_bytes()
    parsed = json.loads(data)
    identity = dict(revision=parsed["revision"], profile=parsed["profile"], digest=hashlib.sha256(data).hexdigest())
    decoder = json.JSONDecoder()
    keys = None
    target = output / "golden-prefix"
    target.mkdir(exist_ok=True)
    parts = ("corpus", "builtins", "stdlib", "coverage") if registered else ("corpus", "builtins", "stdlib")
    for part in parts:
        stem = f"named-programs-{part}"
        final = directory / f"{stem}.json"
        if final.is_file():
            document = fp._read(final)
            require(part == "coverage" or document["standardTable"] == identity, f"{part}: 標準カタログが違う")
            rows = [row for row in document["inputs"] if row["group"] == "golden"]
        else:
            sequence = (directory / f"{stem}.inputs.tmp").read_text(encoding="utf-8")
            rows, offset = [], 0
            while True:
                row, end = decoder.raw_decode(sequence, offset)
                if row["group"] == "random":
                    break
                require(row["group"] == "golden" and sequence[end] == ",", f"{part}: golden の終端が不正")
                rows.append(row)
                offset = end + 1
        names = [row["name"] for row in rows]
        count = 937 if registered else 927
        require(len(names) == len(set(names)) == count and (keys is None or names == keys),
                f"{part}: golden が {count} 件でないか、文書の鍵が違う")
        keys = names
        version = fp._DOCUMENT_VERSIONS[
            "coverage-program" if part == "coverage" else "corpus" if part == "corpus" else "table"]
        header = dict(version=version) if part == "coverage" else dict(version=version, standardTable=identity)
        fp._write(target / f"{stem}.json", dict(header, inputs=rows))
    return target


def current_writer(directory, output, fixed, c16, routing):
    paths = [directory / f"named-programs-{part}.json" for part in ("corpus", "builtins", "stdlib")]
    documents = [fp._read(path) for path in paths]
    indexes = [pair_index(doc["inputs"], part) for doc, part in zip(documents, paths)]
    scope = fp._scope(documents)
    cols = {}
    excluded = []
    for key, row in indexes[0].items():
        detail = row["excluded"]
        require(not detail or (key in indexes[1]) == (key in indexes[2]),
                f"{key}: 排除された行の補助文書が片側だけにある")
        if detail:
            entry = len(detail) == 1 and detail[0].startswith("entry: NoMainFile ")
            diag = row.get("rustDiagnostic")
            require(entry == (diag is None), f"{key}: 入口と診断の書き出しが一致しない")
            rust = status("rejected") if entry else dict(status="rejected", **diag)
            obs = judgment(rust, status("notRun"), "excluded", "noMainFile" if entry else "rustDiagnostic")
            excluded.append(dict(key=r60.key(key[1], key[0]), comparison=obs["comparison"],
                                 reason=obs["reason"], rust=dict(rust, detail=detail)))
        else:
            names = scope(indexes[1][key], indexes[2][key])
            obs = (judgment(status("accepted"), status("outOfScope"), "notComparable", "outOfScope") if names
                   else judgment(status("accepted"), None, None))
            obs["outsideNames"] = names
        obs["diagnosticSequence"] = detail
        cols[key] = obs

    writer_golden = {pair for pair in cols if pair[0] == "golden"}
    routing_golden = {pair for pair in routing if pair[0] == "golden"}
    missing = routing_golden - writer_golden
    require(not missing, f"writer にない routing の golden: {sorted(missing)}")
    require(len(routing_golden) == 832, f"routing の golden 件数が違う: {len(routing_golden)}")

    differences = []
    for key, expected in fixed.items():
        if key[1] != "budget-whole-inner":
            actual = cols[key[:2]]
            fields = ["rust", "lean", "comparison", "reason"]
            delta = {f: [expected[f], actual[f]] for f in fields if expected[f] != actual[f]}
            if delta:
                differences.append(dict(key=expected["key"], fields=delta))
    for pair, entry in routing.items():
        # 接頭部の照合では random を採らない。golden の欠落は上で拒否する。
        if (pair[0] == "golden" or pair in cols) and entry["excluded"] != cols[pair]["diagnosticSequence"]:
            key = r60.key(pair[1], pair[0])
            differences.append(dict(key=key,
                                    fields=dict(diagnosticSequence=[entry["excluded"], cols[pair]["diagnosticSequence"]])))
    wanted = {r60.row_key(row) for row in c16 if row["key"]["input"] != "budget-whole-inner"}
    fixed_scope = [row for row in excluded if r60.row_key(row) in wanted]
    fp._write(output / "c16-current-approved-surface.json", fixed_scope)
    fp._write(output / "c16-current-writer.json", excluded)
    if not differences:
        links = [row for row in c16 if r60.row_key(row) in wanted]
        count = r60.verify_c16_rows(fixed_scope, links, {}, exact=True)
        print(f"現行 writer 由来の局所 C16: {count} 行。予算段は含めない。")
    fp._write(output / "approved-differences.json", differences)
    return cols, differences, writer_golden - routing_golden


def source_for(input_):
    path = CRATE / input_
    return path / "main.bnt" if path.is_dir() else path


def source_position(path):
    return dict(path=path.relative_to(ROOT).as_posix(), start=0, end=path.stat().st_size)


RANGE_POS = {"path-endpoint", "two-endpoints", "mixed", "single", "effects"}
RANGE_NEG = {"too-few": (209, 240), "too-many": (209, 255), "wrong-kind": (237, 238),
             "endpoint-variable-port": (224, 244), "single-width": (246, 265)}
EXTRA = {"testdata/types/alias-mixed-missing-type.bnt": R60 / "r60.f1/results.md",
         "testdata/types/refinement-list-element.bnt": R60 / "r60.f2/results.md"}
METHOD = "testdata/types/refinement-e0475-steps-exhausted-method.bnt"
CONSTANT = "testdata/types/refinement-e0475-steps-exhausted-constant.bnt"
FRAGMENTS = ROOT / "scripts/check/fixtures/formal-fragment-rejections.json"


def roster_rows(fixed, routing, current):
    path = R60 / "r60.23/new-goldens.tsv"
    with path.open(newline="", encoding="utf-8") as file:
        listed = list(enumerate(csv.DictReader(file, delimiter="\t"), 2))
        roster = fp._unique(listed, lambda item: item[1]["input"], "R60.23 の 92 件")
    require(len(roster) == 92 and not roster.keys() & EXTRA.keys(), "92 と追加 2 の鍵が一致しない")
    modes = Counter((row["mode"], int(row["exit"])) for _, row in roster.values())
    require(modes == {("check", 2): 74, ("check", 0): 12, ("fmt", 0): 6}, "92 件のモードと終了が異なる")
    require(sum(row["diagnostic"] != "-" for _, row in roster.values()) == 79, "独立診断の期待が 79 件でない")
    captures_path = R60 / "r60.21/new-corpus.jsonl"
    captures = fp._unique(list(enumerate(records(captures_path), 1)), lambda item: item[1]["input"], "既定 CLI")
    require(roster.keys() == captures.keys() and Counter(row["exit"] for _, row in captures.values()) == {0: 16, 2: 76},
            "既定 CLI の鍵または 16/76 が異なる")
    ranges = {f"testdata/types/alias-range-group-{shape}.bnt": shape for shape in RANGE_POS | RANGE_NEG.keys()}
    require(ranges.keys() <= roster.keys() and len(ranges) == 10, "範囲群 10 は 92 件と重複する")
    deny = {(p.with_suffix("") if p.with_suffix("").is_dir() else p.with_suffix(".bnt")).relative_to(CRATE).as_posix()
            for p in (CRATE / "testdata").rglob("*.options") if "--deny-warnings" in p.read_text().split()}
    require(len(deny) == 9 and sum(("golden", input_) in routing for input_ in deny) == 5
            and deny - roster.keys() == {i for i in deny if ("golden", i) in routing},
            "deny オプション 9 件の 5＋4 が異なる")
    writer = CRATE / "tests/desugar_export.rs"
    text = writer.read_text()
    body = text.split("fn export_desugar_corpus() {", 1)[1].split("fn export_fmt_header_preserves_rejection", 1)[0]
    require("deny_warnings: false" in body and "options\")" not in body, "全件 writer が deny を読む可能性がある")
    fragments = [item for item in fp._read(FRAGMENTS) if item["input"].startswith("testdata/fmt/")]
    require(len(fragments) == 16 and all(
        fixed[r60.row_key(dict(key=r60.key(item["input"])))]["reason"] == "rustDiagnostic"
        for item in fragments), "整形の補助検査を独立に固定した前例が 16 件でない")

    rows = []
    for name in sorted(roster.keys() | EXTRA.keys()):
        key = r60.key(name)
        require(r60.row_key(dict(key=key)) not in fixed and ("golden", name) not in routing,
                f"{name}: 未登録の一覧に既存鍵がある")
        source = source_for(name)
        evidence = [link(source)]
        if name in roster:
            line, old = roster[name]
            capture_line, capture = captures[name]
            old = dict(old, goldenExit=int(old["exit"]), defaultCliExit=capture["exit"],
                       defaultCliCodes=[d["code"] for d in capture["diagnostics"]],
                       goldenDenyWarnings=name in deny, writerDenyWarnings=False)
            evidence += [link(path, line), link(captures_path, capture_line)]
            mode = old["mode"]
            diag = old["diagnostic"]
        else:
            old, mode = None, "check"
            evidence.append(link(EXTRA[name]))
            diag = name.removesuffix(".bnt") + ".diag.json"
        obs = current[("golden", name)]
        if name in ranges:
            shape = ranges[name]
            evidence.append(link(R60 / "r60.21/results.md", 56 if shape in {"path-endpoint", "two-endpoints", "mixed", "too-few", "too-many"} else 57))
            obs = dict(obs, rangeGroup="positive" if shape in RANGE_POS else "negative")
            if shape in RANGE_NEG:
                pos = obs["rust"]["location"]
                require(obs["rust"]["code"] == "E0520" and (pos["start"], pos["end"]) == RANGE_NEG[shape],
                        f"{name}: 範囲群の負例の符号または位置が異なる")
            else:
                require(obs["rust"]["status"] == "accepted", f"{name}: 範囲群の正例が拒否された")
        if diag != "-":
            evidence.append(link(CRATE / diag))
        if mode == "fmt":
            require(capture["exit"] == 2, f"{name}: 独立の補助検査は終了 2 でない")
            diagnostics = capture["diagnostics"]
            proposal = proposed_error(first_error(diagnostics))
            question_group = 5
            evidence.append(link(FRAGMENTS))
            reason = "整形の終了 0 と別に、既定 CLI の独立した診断を、既存の整形 16 件と同じ方法で固定する。"
            loss = "探索から外す案では補助の型検査の拒否を照合しない。どちらも選ばなければ未登録で停止する。"
        elif name in deny:
            counterpart = source_for(name.removesuffix("-denied.bnt") + ".bnt")
            require(counterpart.read_bytes() == source.read_bytes(), f"{name}: 通常版とバイトが違う")
            evidence.append(link(counterpart))
            proposal, question_group = proposed_ok(), 2
            reason = "探索の都合で要る登録。通常版と同じバイトを読み、比較では deny を無効にする。"
            loss = "通常版に対する検出は増えない。探索に残して登録しなければ全比較が止まる。"
        elif name in EXTRA or capture["exit"] == 2:
            diagnostics = records(CRATE / diag) if diag != "-" else capture["diagnostics"]
            first = first_error(diagnostics)
            proposal, question_group = proposed_error(first), 1
            covered = sum(row["rust"]["code"] == first["code"] for row in fixed.values())
            reason = (f"固定期待に同じ符号は {covered} 件。この鍵はなく、"
                      f"独立診断の {first['code']} と主位置をこの元ソースで固定する。")
            loss = f"この入力での拒否、符号 {first['code']}、または主位置の退行。"
        else:
            proposal, question_group = proposed_ok(), 2
            reason = "Rust が受理するこの入力を登録し、K10.06 で Lean の実入口と一括の終端を確かめる。"
            loss = "探索から外すと、この元ソースでの正式交換または Lean 実入口の退行を検出しない。"
        if proposal["rust"]["status"] == "rejected":
            require(obs["diagnosticSequence"] == [f"Some({item['code']})" for item in diagnostics
                                                   if item["severity"] == "error"],
                    f"{name}: 独立資料と writer のエラー符号の列が違う")
        if name in ranges:
            reason = f"閉じた範囲の {ranges[name]}。範囲群の一行と同一鍵。{reason}"
        if name == METHOD:
            evidence.append(link(CHANGE / "k10/k10.11/results.md", 34))
            obs = dict(obs, cliExit=2, primaryLine=8, primaryColumns=[12, 13],
                       removedNote="no_attribute", addedHelp="raise_limit")
            reason = "実装メソッド固有の手数切れ。主位置・符号・終了は同じ。注記と修正案だけが変わったが、承認済みの比較鍵は存在しない。"
            loss = "属性のない実装メソッドで、手数切れが成功または別の診断に変わる退行。"
        require(proposal["rust"] == obs["rust"], f"{name}: 独立資料と現行 writer の Rust 判定が異なる")
        require(not obs.get("outsideNames"), f"{name}: 新規候補に既存カタログの対象外の名前がある")
        p = source_position(source)
        if proposal["rust"]["location"] is not None:
            loc = proposal["rust"]["location"]
            if loc["source"].startswith("testdata/"):
                p = dict(path=(CRATE / loc["source"]).relative_to(ROOT).as_posix(),
                         start=loc["start"], end=loc["end"])
        rows.append(article(key, "新規", old, obs, proposal, evidence, reason, "J-K10-4", p, loss, question_group))
    return rows


def observed_positive(report, source_suffix, *, batch_report=None, limits_report=None, entry_key=None):
    raw = fp._read(report)
    rust, lean, proof = raw["rust"]["status"], raw["lean"]["status"], raw["proof"]
    detail = raw["lean"]["detail"]
    suffix = "/" + source_suffix
    require(("/" + detail["input"]).endswith(suffix), f"{report.name}: 原報告の元ソースが違う")
    require((rust, lean, proof["multiplier"]) == ("accepted", "accepted", 10)
            and raw["lean"]["reason"] is None and detail["result"] == {"ok": True},
            f"{report.name}: 別機の実入口の採否または倍率が違う")
    exchange = detail["proofExchange"]
    stage = exchange["stage"]
    require(stage in {"collected", "rechecked"}, f"{report.name}: 証明交換の終端が違う")
    rejected = len(exchange["rejectedCertificates"]) if stage == "rechecked" else None
    stops = len(exchange["comparisonLimitExceeded"]) if stage == "rechecked" else None
    require(stage != "rechecked" or (rejected == stops == 0 and exchange["nextRound"] is None),
            f"{report.name}: 証明交換が完了していない")

    # 一括の原報告がない行に、一致・不一致の件数を補わない。
    batch = None
    if batch_report is not None:
        raw_batch = fp._read(batch_report)
        counts = raw_batch["counts"]
        require(raw_batch["inputKeys"] == [entry_key]
                and raw_batch["fullyCheckedInputs"] == 1 and raw_batch["preparationErrors"] == []
                and counts["matched"] > 0 and all(
                    count == 0 for category, count in counts.items() if category != "matched"),
                f"{batch_report.name}: 一括の鍵、判定または件数が違う")
        batch = dict(counts=counts, fullyCheckedInputs=raw_batch["fullyCheckedInputs"])
    if limits_report is not None:
        limits = fp._read(limits_report)
        original, batch_limits = limits["original"], limits["batch"]
        count = batch_limits["aboveProductionLimitCount"]
        require(count == len(batch_limits["aboveProductionLimit"])
                == original["aboveProductionLimitCount"] == len(original["aboveProductionLimit"])
                == len(exchange["aboveProductionLimit"]), f"{limits_report.name}: 単独と一括の上限超過数が違う")
        batch = dict(counts=None, aboveProductionLimitCount=count)
    return dict(rust=status(rust), lean=status(lean), proof=dict(multiplier=proof["multiplier"], stage=stage),
                rejectedCertificates=rejected, comparisonStops=stops, batch=batch)


def supplements(fixed, routing, current):
    k14 = CHANGE / "k10/k10.14"
    k13 = CHANGE / "k10/k10.13"
    k12 = CHANGE / "k10/k10.12"
    bf = CHANGE / "k10/k10.b-fix"
    fixtures = CRATE / "tests/fixtures"
    entry = EXCHANGE / "entry-acceptance"
    cases = r60.index([*fp._read(entry / "cases.json"), *fp._read(entry / "controls.json")], r60.row_key)
    rows = []

    def add(name, source, reason, evidence, *, group="golden", proposal=None, observations=None,
            category="比較外", loss=None, question_group=None):
        key = r60.key(name, group)
        k = r60.row_key(dict(key=key))
        old = fixed[k] if k in fixed else cases[k] if k in cases else routing.get(k[:2])
        if category == "新規":
            require(old is None and proposal is not None and question_group is not None, f"{key}: 新規鍵の条件が違う")
        if category == "既存":
            require(old is not None, f"{key}: 既存鍵がない")
        position = source_position(source)
        if proposal is not None and proposal["rust"]["status"] == "rejected":
            location = observations["rust"]["location"]
            position.update(start=location["start"], end=location["end"])
        rows.append(article(key, category, old, observations, proposal,
                            [link(source), *(link(p) for p in evidence)], reason,
                            "J-K10-4" if category == "新規" else "判定変更なし" if category == "既存" else "局所",
                            position, loss, question_group))

    local_refs = [
        ("known-bindings", k13 / "results.md", "v01/v04/v05/v06/v07 の 5 本体・6 束縛。新規候補 nested が括弧・整数・shadow の一部を覆う。負の数と真偽は元の局所対照を維持。"),
        ("control-bindings", k14 / "evidence/fixed.json", "v02/v03/v08。篩付き注釈、算術の結果、直接渡す式の違いを調べる局所対照。"),
        ("later-rejection", k13 / "controls/late-reject.bnt", "偽の束縛型を右辺で拒む独立交換と、真の型を通して後続で E0474 となる元ソースを区別する。"),
    ]
    for name, source, why in local_refs:
        add(name, source, why, [k14 / "candidates.md"], group="local-binding",
            observations=dict(scope="既存の局所対照"))
    for form in ("file", "project"):
        for limit in ("1", "10", "9000", "default"):
            stopped = limit in {"1", "10"}
            source = k13 / f"inputs/list/{form}/{limit}/main.bnt"
            add(f"list/{form}/{limit}", source,
                ("低い比較上限での停止を残す。通常の拒否や一致に移さない。" if stopped else
                 "評価する要素と束縛は既存 opaque-wrapper-key の要素と list-at-bare のリテラルで部分的に覆う。"
                 "この篩付き要素そのものは既存の局所対照を維持し、上限違いを新規鍵に数えない。"),
                [k14 / "candidates.md", k14 / "results.md"], group="local-binding",
                observations=dict(leanTerminal="stopped" if stopped else "accepted"))
    for name, why in {
        "testdata/syntax/f02_bindings.bnt": "評価する構成子・通常の束縛のスロット。篩付き欄の義務とは別。",
        "testdata/warnings/width-arithmetic.bnt": "評価するリストの算術・幅の要素。非評価のリスト値とは別。",
        "testdata/test/opaque-wrapper-key.bnt": "structuralKeys の評価するスロットと、再構成せず受理したリスト値の 9 箇所・42 スロット。",
    }.items():
        add(name, source_for(name), why, [k14 / "evidence/slot-positions.json", k14 / "results.md"],
            category="既存", observations=dict(coveredShape=why))
    add("list-at-bare", entry / "list-at-bare.bnt", "リストリテラルを使う List.at。篩付きの要素を持つローカル変数とは同じでない。",
        [k14 / "results.md"], group="entry-acceptance", category="既存", observations=proposed_ok())

    for name, why in {
        "constructor-record": "構成子の引数とレコードの欄が同じ束縛を使い、射影と match の腕が個別の義務を持つ。既存 f02 はこの組を検査しない。",
        "nested": "括弧付きの値、shadow の右辺の旧名、末尾 lastBind と Unit の組。既存 f02 は篩を要する末尾や同名の枝を固定しない。",
        "lambda-handler": "ラムダとハンドラ節の別々の局所関係を必要とする。既存のラムダ対照はハンドラ節の束縛を検査しない。",
        "method-project": "入口と依存をまたぐ同名の束縛と本体別の実効値。属性の正例だけでは束縛型の所有者の取り違えを検出できない。",
        "return-argument": "篩付き戻り値、条件に由来する事実、算術を含む実引数、別名の束縛を一つずつ照合する。幅の算術だけでは戻り値を照合しない。",
    }.items():
        original = "method-project" if name == "method-project" else f"{name}.bnt"
        source = k14 / "controls" / original
        extra = [source / name for name in ("package.bnt", "dep/package.bnt", "dep/Lib.bnt")] if source.is_dir() else []
        candidate = f"testdata/types/binding-{original}"
        if source.is_dir():
            source /= "main.bnt"
        report = k14 / "evidence/remote-final/r14b/out" / f"{original}.formal.json"
        add(candidate, source, why, [report, k14 / "evidence/regression-rust.json", *extra],
            category="新規", proposal=proposed_ok(),
            observations=observed_positive(report, source.relative_to(CHANGE).as_posix()),
            loss=why.split("。")[0] + "を含む入力での交換・終端の退行。", question_group=3)
    for name in ("record", "list", "annotation", "pattern", "discard"):
        source = fixtures / f"binding-relations/{name}-negative.bnt"
        diag = source.with_suffix(".diag.json")
        add(f"{name}-negative", source, "元ソースの Rust 拒否と、往復付きの独立交換での Lean の拒否を分ける。"
            "全比較で Rust の拒否を登録しても、独立交換の義務を検査しない。",
            [diag, k14 / "evidence/remote-final/r14c/out/independent/results.json"],
            group="local-binding", observations=dict(proposed_error(first_error(records(diag))),
                                                      independentLean="rejected"))

    for name, reason in {
        "method-proof-steps-owned": "同名の別実装に属性を継承しない。通常関数の属性や依存付きの例で代用できない。",
        "method-proof-steps-project": "入口と依存で設定値と属性を選ぶ。単体の正例には依存側の読取りがない。",
        "trait-proof-steps": "宣言だけの属性を拒否する。実装本体の無効な属性に対する拒否とは別。",
        "method-proof-steps-duplicate": "二つ目を主位置、最初を副位置とする。値が不正な単一の属性ではこの差を検出しない。",
        "method-proof-steps-zero": "ゼロを既定値で置換しない。不許可位置・重複の例は値の境界を検査しない。",
    }.items():
        local = fixtures / "method-proof-steps"
        suffix = "" if name.endswith("-project") else ".bnt"
        src = local / (name + suffix)
        p = src / "main.bnt" if src.is_dir() else src
        target = "testdata/types/" + src.name
        if name.endswith(("-owned", "-project")):
            report = k12 / "evidence" / name.rsplit("-", 1)[1] / "formal-check.json"
            limits = report.with_name("limits.json")
            ev = [report, limits, k12 / "results.md"]
            if src.is_dir():
                ev += [src / "package.bnt", src / "dep/Lib.bnt", src / "dep/package.bnt"]
            proposal = proposed_ok()
            observed = observed_positive(report, p.relative_to(ROOT).as_posix(), limits_report=limits)
        else:
            diag = src.with_suffix(".diag.json")
            observed = proposed_error(first_error(records(diag)))
            proposal = json.loads(json.dumps(observed))
            proposal["rust"]["location"]["source"] = target
            ev = [diag, k12 / "results.md"]
        add(target, p, reason, ev, category="新規", proposal=proposal, observations=observed,
            loss=f"{name} の境界での採否、診断または本体別上限の退行。",
            question_group=3 if proposal["rust"]["status"] == "accepted" else 4)

    for name, original, reports, why in (
        ("contravariant-paren-head-counterpart", entry / "contravariant-paren-head-counterpart.bnt", "p1-0245-fixed",
         "x < n。登録済みの負例は counterpart の頭を括弧で包む。元の表層をそのまま受理する鍵はない。"),
        ("length-lower-bound", bf / "controls/length-lower-bound.bnt", "length-lower-bound",
         "n < x。0245 と逆向きで、証明書が選ぶ前提と否定した目標の順が異なる。"),
    ):
        report = bf / "evidence" / reports
        cli, batch = report / "cli.json", report / "batch-report-0.json"
        # 0245 の CLI 原報告は、現存する entry-acceptance の入力と同じバイトの当時の写しを使った。
        report_source = ("crates/benitoite/tests/fixtures/formal-check/" + original.name
                         if reports == "p1-0245-fixed" else original.relative_to(CHANGE).as_posix())
        add(name, original, why, [cli, batch, report / "raw-sha256.txt", bf / "results.md"],
            group="entry-acceptance", category="新規", proposal=proposed_ok(),
            observations=observed_positive(cli, report_source, batch_report=batch,
                                           entry_key=dict(group="entry-acceptance", input=name)),
            loss=f"{why.split('。')[0]} の向きの長さの前提を実入口で再生できなくなる退行。", question_group=3)
    constant = CRATE / CONSTANT
    cli = constant.with_suffix(".diag.json")
    cli_exit = constant.with_suffix(".exit")
    opts = constant.with_suffix(".options")
    require(opts.read_text().split() == ["--proof-steps=1"], "定数の CLI オプションが違う")
    forced = dict(mode="check --proof-steps=1", exit=int(cli_exit.read_text()),
                  rust=proposed_error(first_error(records(cli)))["rust"])
    require(forced["exit"] == 2 and forced["rust"] == status(
        "rejected", "E0475", dict(source=CONSTANT, start=134, end=135, path=None, index=None)),
        "定数の上限 1 の CLI 診断が違う")
    actual = current[("golden", CONSTANT)]
    require(actual["rust"] == status("accepted") and actual["diagnosticSequence"] == []
            and actual["outsideNames"] == [] and actual["lean"] is None and actual["comparison"] is None,
            "定数が writer の既定の上限で受理されないか、未実行の Lean 判定がある")
    add(CONSTANT, constant, "全件 writer は .options を読まず既定の上限で受理した。routing は excluded: [] を提案する。",
        [cli, cli_exit, opts, CHANGE / "k10/k10.11/results.md", HERE / "results.md"],
        category="新規", proposal=proposed_ok(), observations=dict(actual, forcedCli=forced),
        loss="未登録のままでは全比較が止まる。探索から外すなら定数の既定上限での比較を失う。", question_group=5)
    return rows


def entry_observations(routing, fixed, current):
    path = R70 / "r70.11/entry-observations.jsonl"
    observed = records(path)
    by_input = fp._unique(observed, lambda row: row["input"], "R70 .11")
    header = "testdata/fmt/header.bnt"
    added = "testdata/packages/mapped-host-dependency"
    require(len(by_input) == 50 and sum(row["accepted"] for row in observed) == 25
            and {name for name, row in by_input.items() if row["oldForm"] != row["form"]} == {header}
            and by_input[added]["dependencyModules"][0][0] == "Hostkit.Hosts"
            and Counter(row["mode"] for row in observed) == {"check": 32, "run": 16, "fmt": 1, "test": 1}
            and [sum(bool(row[field]) for row in observed) for field in
                 ("config", "dependencyConfig", "dependencyModules")] == [15, 37, 27],
            "49＋1 の入口の条件が異なる")
    rows = []
    for line, obs in enumerate(observed, 1):
        name = obs["input"]
        key = r60.key(name)
        k = r60.row_key(dict(key=key))
        old = fixed[k] if k in fixed else routing.get(("golden", name))
        require((old is None) == (name == added), f"{name}: R70 の固定鍵の範囲が違う")
        why = ("fmt の終了 0 と、補助検査の E0908 [58,65)・後続 E0910 を分ける。"
               "単体にした場合の E0932 は別の入口。") if name == header else (
               "49 件への追加観測 1。元のディレクトリを指定し Hostkit の依存に到達する。"
               if name == added else "依存・元指定・root・ソースの記録を保持する。")
        current_writer = current[("golden", name)]
        require(obs["accepted"] == (current_writer["rust"]["status"] == "accepted"),
                f"{name}: R70 の入口の Rust 判定と writer が異なる")
        rows.append(article(key, "承認済み" if k in fixed else "既存", old,
                            dict(recorded=obs, currentWriter=current_writer), None, [link(path, line)],
                            why, "判定変更なし", source_position(CRATE / obs["source"]) if (CRATE / obs["source"]).is_file() else dict(path=obs["source"], start=None, end=None)))
    return rows


def merge_rows(left, right):
    table = r60.index(left, r60.row_key)
    for row in right:
        key = r60.row_key(row)
        if key in table:
            existing = table[key]
            existing["observed"] = dict(existing["observed"], entry=row["observed"])
            existing["evidence"].extend(row["evidence"])
            existing["reason"] += row["reason"]
        else:
            table[key] = row
    return list(table.values())


QUESTION_GROUPS = {
    1: ("探索で必ず現れるゴールデンの拒否", 72,
        "登録／探索から外す（新しい除外）", "全件登録",
        "期待の台帳＋両 manifest", "探索に残したままでは全比較が止まる。"),
    2: ("探索で必ず現れるゴールデンの正例", 16,
        "登録／探索から外す（新しい除外）", "全件登録し、K10.06 で Lean を確認",
        "両 manifest のみ（routing は `excluded: []`）", "探索に残したままでは全比較が止まる。"),
    3: ("別機で観測済みの正例", 9,
        "採る／今回は見送る。入力ごとの選択も可", "束縛 5・属性 2・長さ 2 を採る",
        "束縛・属性は `testdata/types/` に配置し両 manifest。長さの入口 2 件は `cases.json`",
        "既存の全比較は止まらない。見送った行は恒常的な比較に含まれない。"),
    4: ("実装メソッドの負例", 3,
        "採る／今回は見送る。入力ごとの選択も可", "負例 3 件を採る",
        "`testdata/types/` に配置し期待の台帳＋両 manifest",
        "既存の全比較は止まらない。見送った行は恒常的な拒否の比較に含まれない。"),
    5: ("整形専用の補助検査と定数", 7,
        "整形 6 と定数 1 をそれぞれ登録／それぞれ探索から外す（新しい除外）",
        "整形 6 は前例どおり拒否を登録、定数 1 は既定上限の受理を登録",
        "整形は `formal-fragment-rejections.json`＋期待の台帳＋両 manifest。定数は両 manifest のみ（routing は `excluded: []`）",
        "探索に残したままでは整形の未登録の拒否・定数の未登録の受理で全比較が止まる。"),
}


def group_questions(rows, new_writer_keys):
    questions = {number: [] for number in QUESTION_GROUPS}
    for row in rows:
        number = row["questionGroup"]
        proposed = row["category"] == "新規"
        require(proposed == (row["approval"] == "J-K10-4") == (number is not None),
                f"{row['key']}: 新規と承認の区分が異なる")
        if proposed:
            questions[number].append(row)
    counts = {number: len(group) for number, group in questions.items()}
    require(counts == {number: info[1] for number, info in QUESTION_GROUPS.items()}, f"質問票の群の件数が違う: {counts}")
    expected = {r60.row_key(row)[:2] for n in (1, 2, 5) for row in questions[n]}
    missing, extra = expected - new_writer_keys, new_writer_keys - expected
    require(not missing and not extra, f"writer と採否票の未登録 golden が違う。writer にない: {sorted(missing)}、採否票にない: {sorted(extra)}")
    print(f"writer の golden 927 件のうち routing に 832 件、差集合 95 件が採否票と一致。質問票の件数 {counts}。")
    return questions


def write_questions(questions, differences, path):
    lines = ["# J-K10-4 の質問票", "",
             "| 群 | 件数 | 選択肢 | 推す案 | 登録先 | 選ばない場合の結果 |",
             "|---|---:|---|---|---|---|"]
    for number, (title, count, choices, recommendation, destination, consequence) in QUESTION_GROUPS.items():
        lines.append(f"| ({number}) {title} | {count} | {choices} | {recommendation} | {destination} | {consequence} |")
    lines += [
        "", "群 (1)・(2)・(5) の計 95 件は現行の writer が探索で必ず読む。"
        "比較を止めずに進めるには、登録するか、新しい除外として探索から外す必要がある。"
        "群 (3)・(4) の計 12 件は現行の探索に含まれない。承認前のため登録も判定欄の変更も行っていない。",
        "", "両 manifest は `routing-manifest.json` と `exchange-manifest.json` を指す。"
        "鍵の `name` は全行 `null`。ソース位置は UTF-8 の半開バイト区間である。"
        "主位置の期待が `null` の行では、根拠となるソース全体の範囲を示す。"
        "Rust が拒否した行では Lean を起動しない（`notRun`）。",
    ]
    notes = {
        1: "独立したゴールデンの診断と writer の最初の符号・主位置・エラー符号の列が一致した。",
        2: "16 件の Lean の現行終端は未観測である。`accepted / matched` は提案であり、"
           "K10.06 で確認する。Lean が受理しなければ不一致として記録し、比較不能や除外へ移さない。"
           "`w0405-{dynamic,effect,type}-denied` と `w0406-path-bases-denied` の 4 件は通常版と同一バイトで、"
           "比較では deny を使わない。検出範囲を増やすためではなく、探索の都合で要る登録である。",
        3: "別機の単独の原報告では、9 件とも Rust と Lean が受理し、倍率 10 だった。"
           "長さの 2 件は一括の原報告でも各 `matched: 3`、`mismatched: 0`。"
           "属性の 2 件は一括の本体判定件数の原報告がないため、`limits.json` にある一括の製品上限超過の件数だけを読む。"
           "束縛の 5 件は単独の原報告のみで、一括の件数は補わない。",
        4: "既存のフィクスチャの符号と位置を使う。配置後の位置には新しいソースパスを使う。",
        5: "整形 6 件の拒否は整形の結果ではない。R60.21 の独立した既定 CLI の診断を使い、"
           "既存の整形 16 件と同じく断片の資料で補助の型検査を固定してから、`rustDiagnostic` として登録する。"
           "探索から外す案では、既存 16 件と扱いが異なる新しい除外になる。"
           "定数の writer は既定上限で受理した。上限 1 を指定する CLI の E0475 とは別であり、Lean は群 (2) と同じく未観測である。",
    }

    def label(item):
        ref = Path(item["path"])
        line = f" {item['line']} 行" if item["line"] else ""
        return f"[{ref.name}{line}]({relpath(ROOT / ref, HERE)})"

    for number, rows in questions.items():
        lines += ["", f"## ({number}) {QUESTION_GROUPS[number][0]}", "", notes[number], "",
                  "| 番号 | 鍵（group / input / kind）・元ソース位置 | 提案（Rust / Lean / comparison） | 根拠 | この入力を登録する理由 | 探索から外すか見送った場合に失う検出 |",
                  "|---:|---|---|---|---|---|"]
        for i, row in enumerate(rows, 1):
            g, n, k, _ = r60.row_key(row)
            src, p = row["source"], row["proposed"]
            rust, lean = p["rust"], p["lean"]
            loc = rust["location"]
            fields = f"{rust['status']}・{rust['code'] or 'null'}・"
            fields += "null" if loc is None else f"`{loc['source']}` [{loc['start']}, {loc['end']})"
            fields += f" / {lean['status']}・null・null / {p['comparison']}"
            if p["reason"]:
                fields += f" ({p['reason']})"
            evidence = "、".join(map(label, row["evidence"][1:]))
            lines.append(f"| {number}-{i} | `{g} / {n} / {k}`<br>`{src['path']}` [{src['start']}, {src['end']}) | {fields} | {evidence} | {row['reason']} | {row['loss']} |")

    lines += [
        "", "## 個別に確認する入力", "",
        "| 入力 | 群 | 個別の判断 |",
        "|---|---:|---|",
        "| `refinement-e0475-steps-exhausted-method` | 1 | 終了 2・E0475・主位置 [702, 703) は同じ。注記の削除と修正案の追加だけで、既存期待の置換ではなく未登録鍵を登録する。 |",
        "| `mapped-host-dependency` | 2 | R60 の目録と R70 の入口観測の同じ一件。ディレクトリ指定で `Hostkit.Hosts` を読む。単体指定と取り替えない。 |",
        "| `contravariant-paren-head-counterpart` | 3 | 元ソースは既に `entry-acceptance/` にあり、写しを作らず `cases.json` に受理を一行加える。この対応ソースだけは、頭を括弧で包む負例では捕まらない元の交換の P1 不一致（0245）を再現・修正済みであり、`length-paren-head-counterpart` と `mixed-lambda-plain-counterpart` に同じ独立した退行は観測されていない。 |",
        "| `length-lower-bound` | 3 | 逆向きの長さの前提を調べる。承認後に `../k10.b-fix/controls/length-lower-bound.bnt` を `crates/benitoite/tests/desugar_export/entry-acceptance/length-lower-bound.bnt` へ同じバイトで写し、SHA-256 を照合して `cases.json` に加える。 |",
        "| `binding-method-project` | 3 | 入口と依存で本体の実効値が異なる。入口・依存のソースと両方の `package.bnt` を同じ構成で写して指紋を照合し、プロジェクトの鍵を登録する。 |",
        "", "元資料への相対パス、バイト数、SHA-256 は [採否票](adoption.jsonl) の各行にある。",
    ]
    if differences:
        lines += ["", "## 承認済みの期待との食い違い", "",
                  "差の解消・原因の調査を先に行う。以下の観測への一括置換は推さない。", "",
                  "| 鍵 | 承認済み → 現行の観測 |", "|---|---|"]
        for row in differences:
            lines.append(f"| `{r60.row_key(row)}` | `{json.dumps(row['fields'], ensure_ascii=False)}` |")
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")

REGISTRATION_BASE = "9db1d297992dde902085de499a9b9dacb80f4bd9"
LEDGER = ROOT / "scripts/check/fixtures/formal-surface-expectations.json"
APPROVAL = ROOT / "scripts/check/fixtures/formal-surface-approval.md"
CASES = EXCHANGE / "entry-acceptance/cases.json"
ROUTING = EXCHANGE / "routing-manifest.json"
ROSTER = EXCHANGE / "exchange-manifest.json"


def registration_rows():
    rows = r60.index(records(HERE / "adoption.jsonl"), r60.row_key)
    approved = {key: row for key, row in rows.items() if row["approval"] == "J-K10-4"}
    require(Counter(row["questionGroup"] for row in approved.values()) ==
            {1: 72, 2: 16, 3: 9, 4: 3, 5: 7}, "承認した 5 群の件数が違う")
    return approved


def baseline_json(path):
    return json.loads(r60.git_file(REGISTRATION_BASE, path.relative_to(ROOT)))


def fragment_rows(approved):
    captured = fp._unique(records(R60 / "r60.21/new-corpus.jsonl"), lambda row: row["input"], "既定 CLI")
    reasons = {
        "proof-steps": "通常の check は main を要する。この断片に main がなく、E0414 は一次位置を持たない。",
        "range-parameters": "最初の Scope の参照に対する E0332。既定の check は整形と異なり、名前を解決する。",
        "record-field-dependency": "通常の check は main を要する。この断片に main がなく、E0414 は一次位置を持たない。",
        "refinement-multi-line": "通常の check は main を要する。この断片に main がなく、E0414 は一次位置を持たない。",
        "refinement-single-line": "最初に解決できない Show の参照。この位置の E0301 が後続の E0303 に先行する。",
        "value-parameters": "最初に篩を満たさない値の引数。この位置の E0474 が後続の診断に先行する。",
    }
    rows = []
    for name, reason in reasons.items():
        path = f"testdata/fmt/{name}.bnt"
        wanted = approved[("golden", path, "program", None)]["proposed"]
        rc = captured[path]
        diag = first_error(rc["diagnostics"])
        require(rc["exit"] == 2 and wanted == proposed_error(diag), f"{path}: 独立の補助検査が承認と違う")
        rows.append(dict(input=path, code=diag["code"], location=r60.primary(diag), reason=reason))
    return rows


def registered_ledger(approved):
    previous = r60.index(fp._read(R60 / "r60.23/expected.json"), r60.row_key)
    require(len(previous) == 443, "以前の台帳が 443 行でない")
    pinned = r60.index(fp._read(HERE / "evidence-only.json"), r60.row_key)
    draft = fp._draft_surface_expectations()
    require(not draft["unexplained"] and len(draft["drafts"]) == 523, "独立期待の未説明が残るか件数が違う")
    independent = r60.index([item["draft"] for item in draft["drafts"]], r60.row_key)
    require(len(pinned) == 53 and set(pinned) <= previous.keys(), "再固定の鍵が 53 行でない")
    require(previous.keys() - independent.keys() == {("golden", "budget-whole-inner", "program", None)},
            "独立の起草から未承認の既存行が消えた")
    rows = []
    changed = Counter()
    for key, old in previous.items():
        if key in independent:
            for field in ("key", "rust", "lean", "batch", "reason", "comparison"):
                require(old[field] == independent[key][field], f"{key}: {field} の既承認判定が変わったため再固定しない")
        refs = [fp._reference(ROOT, ROOT / ref["path"]) for ref in old["evidence"]]
        if refs != old["evidence"]:
            require(key in pinned and pinned[key]["judgmentUnchanged"], f"{key}: 対象外の証拠の変更")
            change = pinned[key]
            require(change["before"] in old["evidence"], f"{key}: 再固定の旧指紋が違う")
            for before, after in zip(old["evidence"], refs):
                if before != after:
                    require(before == change["before"] or before["path"] == FRAGMENTS.relative_to(ROOT).as_posix(),
                            f"{key}: 再固定の対象外のファイル")
                    changed[after["path"]] += 1
        else:
            require(key not in pinned, f"{key}: 再固定の対象に差がない")
        rows.append(dict(old, evidence=refs))
    require(changed == {ROUTING.relative_to(ROOT).as_posix(): 29, ROSTER.relative_to(ROOT).as_posix(): 24,
                        FRAGMENTS.relative_to(ROOT).as_posix(): 26}, f"再固定の参照数が違う: {changed}")
    reject = {key: row for key, row in approved.items() if row["proposed"]["rust"]["status"] == "rejected"}
    require(independent.keys() - previous.keys() == reject.keys() and len(reject) == 81,
            "独立に起草した新規拒否が承認の 81 件と違う")
    for key in sorted(reject):
        draft_row = independent[key]
        proposal = reject[key]["proposed"]
        require(all(draft_row[field] == value for field, value in proposal.items()),
                f"{key}: 追加の判定が承認と違う")
        rows.append(dict(draft_row, approval=dict(date="2026-11-29", reviewer="設計者",
                                                  decision=APPROVAL.relative_to(ROOT).as_posix())))
    return rows, changed


def writer_registration_rows(directory):
    docs = {role: fp._read(directory / f"named-programs-{role}.json")
            for role in ("corpus", "builtins", "stdlib", "coverage")}
    manifest = fp._read(ROSTER)
    require([d["version"] for d in docs.values()] == [manifest["namedVersions"][key]
            for key in ("corpus", "table", "table", "coverage")], "writer の交換版が manifest と違う")
    indexes = {role: pair_index(doc["inputs"], role) for role, doc in docs.items()}
    corpus = indexes["corpus"]
    require(all(list(index) == list(corpus) for index in indexes.values()), "writer の文書の鍵または順序が違う")
    scope = fp._scope([docs[role] for role in ("corpus", "builtins", "stdlib")])
    result = {}
    for pair, row in corpus.items():
        if pair[0] == "golden":
            # 集計の定義は check_named.py の routing_entries と check_programs に従う。
            b, s, c = (indexes[role][pair] for role in ("builtins", "stdlib", "coverage"))
            scopes, scope_reasons = Counter(), Counter()
            surfaces = []
            for definition in row["definitions"]:
                [(kind, value)] = definition["scope"].items()
                scopes[kind] += 1
                scope_reasons[kind if kind in ("inScope", "accessor")
                              else f"{kind}:{json.dumps(value, sort_keys=True)}"] += 1
                if kind == "inScope":
                    surfaces.append(value["surface"])
            impls = {surface["implementation"] for surface in surfaces if surface["implementation"] is not None}
            excluded = row["excluded"]
            cov = {name: len(c[name]) for name in ("matches", "bindings")}
            if excluded:
                require(not (scopes or any(cov.values()) or s["standardRefs"] or s["functions"] or s["impls"]
                             or b["primitives"] or b["effects"] or b["dataDecls"]),
                        f"{pair}: 拒否の補助資料が空でない")
                cov = None
            routing = dict(group=pair[0], name=pair[1], version=docs["corpus"]["version"],
                           excluded=excluded, scopes=dict(scope_reasons), coverage=cov)
            exchange = dict(group=pair[0], name=pair[1], excluded=excluded, definitions=len(row["definitions"]),
                            scopes=dict(scopes), coverage=cov, implementations=len(impls),
                            surfaceChecks=len(impls) + sum(x["implementation"] is None for x in surfaces))
            result[pair] = dict(routing=routing, exchange=exchange, outside=scope(b, s),
                                diagnostic=row.get("rustDiagnostic"))
    return result


def c16_links(rows, *, budget):
    return [dict(key=row["key"], comparison=row["comparison"], c16Reason=row["reason"],
                 rustCode=row["rust"]["code"], rustLocation=row["rust"]["location"])
            for row in rows if row["rust"]["status"] == "rejected"
            and (budget or row["reason"] != "budgetExceeded")]


def verify_registered(directory, output):
    approved = registration_rows()
    old_routing = pair_index(baseline_json(ROUTING), "旧 routing")
    old_manifest = baseline_json(ROSTER)
    new_manifest = fp._read(ROSTER)
    old_exchange = pair_index(old_manifest["programs"], "旧交換")
    routing = pair_index(fp._read(ROUTING), "現行 routing")
    exchange = pair_index(new_manifest["programs"], "現行交換")
    golden = {key[:2] for key in approved if key[0] == "golden"}
    for old, new in ((old_routing, routing), (old_exchange, exchange)):
        require(new.keys() - old.keys() == golden and next((key for key in old if old[key] != new.get(key)), None) is None,
                "manifest の既存行または追加の鍵が承認と違う")
    require(dict(old_manifest, programs=new_manifest["programs"]) == new_manifest, "交換 manifest の入力外の欄が変わった")
    expected_cases = baseline_json(CASES)
    for key, row in approved.items():
        if key[0] == "entry-acceptance":
            p = row["proposed"]
            expected_cases.append(dict(key=row["key"], rust=p["rust"], lean=dict(status=p["lean"]["status"]),
                                       comparison=p["comparison"]))
            file = CASES.parent / (key[1] + ".bnt")
            require(file.read_bytes() == (ROOT / row["source"]["path"]).read_bytes(), f"{key}: 入口の写しが違う")
        if row["questionGroup"] in (3, 4) and key[0] == "golden":
            target = CRATE / key[1]
            source = ROOT / row["source"]["path"]
            files = [(source, target)] if target.is_file() else [
                (item, target / item.relative_to(source.parent)) for item in sorted(source.parent.rglob("*"))
                if item.is_file()]
            require(files and all(a.read_bytes() == b.read_bytes() for a, b in files), f"{key}: 試験入力の写しが違う")
    require(r60.index(fp._read(CASES), r60.row_key) == r60.index(expected_cases, r60.row_key), "入口の既存行か追加が違う")
    require(fp._read(FRAGMENTS) == [*baseline_json(FRAGMENTS), *fragment_rows(approved)], "断片の既存行か追加が違う")
    rows, changed = registered_ledger(approved)
    fixed = r60.index(fp._read(LEDGER), r60.row_key)
    require(list(fixed.values()) == rows, "現行の期待に承認外の変更がある")
    fp._require_independent_surface_expectations(dict(units=[dict(stage="surface-all", expected=rows)]))
    inv = {ref["path"]: ref for row in rows for ref in row["evidence"]}
    for row in rows:
        file = ROOT / row["approval"]["decision"]
        inv[file.relative_to(ROOT).as_posix()] = fp._reference(ROOT, file)
        fp._expected(row, inv)
    _fixed_c16(output, r60.index(fp._read(R60 / "r60.23/expected.json"), r60.row_key), old_routing)
    actual = writer_registration_rows(directory)
    wanted = {pair for pair in routing if pair[0] == "golden"}
    require(actual.keys() == wanted, f"未登録の golden: {sorted(actual.keys() - wanted)}、writer にない golden: {sorted(wanted - actual.keys())}")
    c16 = []
    for pair, obs in actual.items():
        key = (*pair, "program", None)
        wanted_route, wanted_exchange = routing[pair], exchange[pair]
        have_exchange = dict(obs["exchange"])
        if "excluded" not in wanted_exchange and have_exchange["excluded"] == []:
            del have_exchange["excluded"]
        expected_fields = {field: wanted_exchange[field] for field in have_exchange}
        require(obs["routing"] == wanted_route and have_exchange == expected_fields
                and sorted(obs["outside"]) == sorted(wanted_exchange.get("p1Outside", [])),
                f"{key}: writer と manifest の定義・範囲・網羅性・除外に差がある")
        if key in approved:
            proposal = approved[key]["proposed"]
            require(not obs["outside"], f"{key}: 登録後に P1 の対象から外れた")
            require((proposal["rust"]["status"] == "rejected") == bool(wanted_route["excluded"]),
                    f"{key}: 実際の Rust の採否が承認と違う")
        if wanted_route["excluded"]:
            expected = fixed[key]
            diagnostic = dict(code=None, location=None) if obs["diagnostic"] is None else obs["diagnostic"]
            c16.append(dict(key=expected["key"], comparison="excluded", reason=expected["reason"],
                            rust=dict(status="rejected", **diagnostic, detail=wanted_route["excluded"])))
    count = r60.verify_c16_rows(c16, c16_links(rows, budget=False), {}, exact=True)
    require(count == 499, f"現行局所 C16 が 499 行でない: {count}")
    fp._write(output / "c16-current-writer.json", c16)
    print(f"登録 107 件、承認外の差 0。manifest は各 1937 行（golden 937）。期待 524 行（追加 81）。"
          f"再固定 53 行・参照 {sum(changed.values())}。局所 C16 {count} 行、未登録 0。")


def prepare_registration_plan(directory, named, budget, output):
    """承認後の C16 と別機で観測済みの正例を、四つの固定部分に割り当てる。"""
    import re
    import shutil
    import subprocess

    approved = registration_rows()
    ledger = fp._read(LEDGER)
    fixed = r60.index(ledger, r60.row_key)
    require(registered_ledger(approved)[0] == ledger, "承認外の期待がある")
    fp._require_independent_surface_expectations(dict(units=[dict(stage="surface-all", expected=ledger)]))
    root = fp._fresh_output(output / "local-plan")
    bundle = root / "bundle"
    bundle.mkdir()
    named_stage = "named-accessor-range"
    entry_stage = "entry-acceptance"
    for prefix in (*fp._gate_inputs(named_stage), *fp._gate_inputs(entry_stage)):
        source = named / prefix
        target = bundle / prefix
        if source.is_dir():
            shutil.copytree(source, target)
        else:
            shutil.copyfile(source, target)

    fp._budget_source_inventory(budget / "source")
    fp._whole_budget_observed(budget / "at-entry")
    target = bundle / "whole-budget"
    target.mkdir()
    shutil.copytree(budget / "source", target / "source")
    destination = target / "at-entry"
    destination.mkdir()
    shutil.copyfile(budget / "at-entry/rust-observed.json", destination / "rust-observed.json")
    shutil.copytree(budget / "at-entry/budget-whole-inner", destination / "budget-whole-inner")

    expected_surface = {r60.row_key(row) for row in c16_links(ledger, budget=False)}
    positive = {key for key, row in approved.items() if key[0] == "golden" and row["questionGroup"] == 3}
    wanted = {key[:2] for key in expected_surface | positive}
    files = [directory / f"named-programs-{role}.json" for role in ("corpus", "builtins", "stdlib")]
    config = dict(cargoFeatures=[], leanArgs=["-M", "12288"], exchangeVersions=fp._DOCUMENT_VERSIONS,
                  proofSteps=dict(value=100000, source="製品の既定"), seed=0,
                  timeoutSeconds=fp._TIMEOUTS, memoryLimits=fp._MEMORY_LIMITS,
                  proofExchange=dict(maxRounds=2, proofMultiplier=10, source="比較の既定"),
                  exportTestOptLevel=fp._EXPORT_TEST_OPT_LEVEL, productionProofMultiplier=1)
    docs, indexes = fp._exchange_inputs(files, config)
    require(wanted <= indexes[0].keys() and len(wanted) == 506, "表層の 499 拒否と 7 正例が揃わない")
    selected = [pair for pair in indexes[0] if pair in wanted]
    for path, doc, index in zip(files, docs, indexes):
        fp._write(bundle / path.name, dict(doc, inputs=[index[key] for key in selected]))
    annotations = {"tailMatch": [0, 0]}
    for key in selected:
        row = indexes[0][key]
        for definition in row["definitions"]:
            for kind, counts in definition["annotations"].items():
                total = annotations.setdefault(kind, [0, 0])
                for j, value in enumerate(counts):
                    total[j] += value
    cp = bundle / files[0].name
    fp._write(cp, dict(fp._read(cp), annotations=annotations))
    _, subset = fp._exchange_inputs([bundle / path.name for path in files], config)

    def unit(stage, keys, row_keys, expected):
        return dict(id=stage + "-0000", stage=stage, first=0, last=len(keys), dependsOn=[],
                    keys=keys, rowKeys=row_keys, expected=expected)

    keys = [dict(group=g, input=n) for g, n in selected]
    row_keys = []
    for pair, key in zip(selected, keys):
        row_keys.append(dict(key, kind="program", name=None))
        item = subset[0][pair]
        for definition in item["definitions"]:
            [kind] = definition["scope"]
            if kind == "inScope" and definition["scope"][kind]["surface"]["implementation"] is None:
                function = re.search(r" \(fn:(0|[1-9][0-9]*)\)$", definition["name"])
                require(function is not None, f"{pair}: 関数の鍵がない")
                row_keys.append(dict(key, kind="definition", name=f"fn:{function[1]}"))
            elif kind == "outOfScope":
                row_keys.append(dict(key, kind="unconverted", name=definition["name"]))
        row_keys.extend(dict(key, kind="implementation", name=item["name"]) for item in item["impls"])
    surface = unit("surface-all", keys, row_keys, [fixed[key] for key in sorted(expected_surface)])
    fp._prepared_surface_keys(surface, subset, fp._scope(docs), full=True)
    budget_row = fixed[("golden", "budget-whole-inner", "program", None)]
    units = [surface, *(unit(stage, [fp._gate_key(stage)], [], []) for stage in (named_stage, entry_stage)),
             unit("budget-whole-inner", [dict(group="golden", input="budget-whole-inner")], [budget_row["key"]], [budget_row])]
    for row in [*surface["expected"], budget_row]:
        for name in {row["approval"]["decision"], *(ref["path"] for ref in row["evidence"])}:
            path = bundle / name
            if not path.exists():
                path.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(fp._file(ROOT, name), path)
    executable_names = set().union(*(fp._unit_tools(item["stage"]) for item in units)) | {"lean"}
    lean_version = subprocess.check_output(["lean", "--version"], cwd=ROOT / "formal", text=True).strip()
    # バージョンは Lean の表示、他の道具はファイル名と直接の指紋で固定する。
    tools = [dict(name=name, version=lean_version if name == "lean" else fp._tool_file(name).name,
                  sha256=fp.digest(fp._tool_file(name))) for name in sorted(executable_names)]
    toolchain = ROOT / "formal/lean-toolchain"
    tools.append(dict(name="lean-toolchain", version=toolchain.read_text().strip(), sha256=fp.digest(toolchain)))
    def git(*args):
        return subprocess.check_output(["git", *args], cwd=ROOT)

    plan = dict(version=1, profile="full", base=REGISTRATION_BASE, head=git("rev-parse", "HEAD").decode().strip(),
                source=dict(changedPaths=[p.decode() for p in git("diff", "--name-only", "-z", "HEAD").split(b"\0") if p],
                            diffSha256=hashlib.sha256(git("diff", "--binary", "HEAD")).hexdigest(), untracked=[]),
                config=config, tools=tools,
                artifacts=[fp._reference(bundle, p) for p in sorted(bundle.rglob("*")) if p.is_file()],
                units=units)
    # 予算段が profile=full を要求するためその構成を使用する。部分は K10.05 の局所確認に限る。
    fp._plan(plan, bundle)
    fp._write(root / "execution-plan.json", plan)
    print("局所計画: surface-all-0000（拒否 499・正例 7）、named-accessor-range-0000、"
          "entry-acceptance-0000、budget-whole-inner-0000。")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    writer = parser.add_mutually_exclusive_group()
    writer.add_argument("--writer", type=Path, help="現行の Rust writer の文書（登録後は四文書）のディレクトリ")
    writer.add_argument("--golden-prefix", type=Path, help="writer の途中のファイルから golden の完結部分を読む")
    parser.add_argument("--registered", action="store_true", help="承認後の登録と現行 C16 を照合する")
    parser.add_argument("--c16", nargs="+", type=Path, help="承認後の別機の表層・予算の C16 部分")
    parser.add_argument("--local-plan", nargs=2, type=Path, metavar=("NAMED", "BUDGET"),
                        help="別機で実行する局所計画を登録後の writer から作る")
    args = parser.parse_args()
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    if args.c16 is not None:
        require(args.registered and args.writer is None and args.golden_prefix is None and args.local_plan is None,
                "--c16 は --registered とだけ使う")
        approved = registration_rows()
        ledger, _ = registered_ledger(approved)
        require(fp._read(LEDGER) == ledger, "現行の期待に承認外の変更がある")
        r60.verify_c16(args.c16, c16_links(ledger, budget=True), {}, exact=True)
        return
    require(args.local_plan is None or args.registered, "局所計画には --registered が必要")
    if args.registered:
        directory = golden_prefix(args.golden_prefix.resolve(), output, registered=True) if args.golden_prefix else args.writer
        require(directory is not None, "--registered では writer が必要")
        verify_registered(directory.resolve(), output)
        if args.local_plan is not None:
            prepare_registration_plan(directory.resolve(), *(path.resolve() for path in args.local_plan), output)
        return
    fixed, c16, routing, changes, gate_error = fixed_material(output)
    print("承認済み 443 行。独立起草 442 行、別承認 1 行。固定 C16 419 行。")
    writer_directory = args.writer
    if args.golden_prefix is not None:
        writer_directory = golden_prefix(args.golden_prefix.resolve(), output)
    if writer_directory is not None:
        current, differences, new_writer_keys = current_writer(writer_directory.resolve(), output, fixed, c16, routing)
        differences = [*changes, *differences]
        rows = merge_rows(roster_rows(fixed, routing, current), [*supplements(fixed, routing, current),
                                                                 *entry_observations(routing, fixed, current)])
        questions = group_questions(rows, new_writer_keys)
        with (output / "adoption.jsonl").open("w", encoding="utf-8") as file:
            for row in rows:
                file.write(json.dumps(row, ensure_ascii=False, separators=(",", ":")) + "\n")
        write_questions(questions, differences, output / "j-k10-4.md")
        print(f"採否表 {len(rows)} 行 {dict(Counter(row['category'] for row in rows))}。"
              f" 承認済みの判定との差 {len(differences)} 件。")
        require(not differences, "承認済みの判定と異なる行がある。approved-differences.json を参照する。")
    require(gate_error is None, "独立期待の関門は証拠の差で停止。evidence-only.json を参照する。")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, KeyError) as error:
        sys.exit(str(error))
