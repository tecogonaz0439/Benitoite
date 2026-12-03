# K10-L.05 欄の測度の簡約

基準は `m014/k10-l.05` の `3dfd403538ab588b5a61a49697d4a78ae34bc593` である。[設計](design.md)の第三案を、[2026-11-29 の設計者の決定](../../README.md)に従い `stringCharacters`・`stringBytes`・`bytesLength`・`mapSize`・`setSize`・`characterCode` に適用した。既存の `listLength` も同じ規則で扱う。手元では Lean を実行していない。ビルド、公理の依存、実入口の受理は「別機の検査の結果」に記す。

## 定義と健全性の補題

| 定義 | 変更 |
|---|---|
| [`CheckFormation.certificateProjectionCheck`](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckFormation.lean) | `BuiltinSchema.measures` のいずれかの入力 sort を持つ欄について、構成子・所有者・欄数と位置を照合する。`fieldCheck` で具体化した宣言型を照合し、選んだ項にも同じ sort を要求する。整数専用の `projectionCheck` とその補題は変更していない |
| [`IntegerProjection.projectInteger`](../../../../../formal/Benitoite/Release/Refinement/CertificateIntegerProjection.lean) | 整数比較の位置にある `measure m (field r (dataValue c xs))` で、構成子の一致、`r.result = m.input`、宣言の照合、指定位置の項がそろえば `measure m a` に置き換える。構文の欄が欠けていれば元の項を保つ。選んだ項とほかの欄の内部には入らない |
| [`ProofQueries.encodedQuery`](../../../../../formal/Benitoite/Exchange/ProofQueries.lean) | 同じ射影を使って前提または目標に簡約可能な測度があるかを確認し、前提順を保って両方に適用する。整数欄だけの照会で新たに簡約を始めることはない。sort が未確定の参照が残る場合の条件も保つ |

`integerAs_constructed_measure_at` は既存のリスト長の補題を一般化した。欄の参照の結果 sort と測度の入力 sort が一致すれば、任意の値置換 `ν` とモデル `η` で置換後の両辺の `integerAs` が等しい。カタログについての仮定は持たない。構文に項があっても `termBind? ν a = none` なら、欄側には String とコレクションの空の既定観測、Character では NUL が使われる。NUL は空の値ではないが `characterCode` は 0 であり、他の六測度と同じ結論になる。元の項に直接測度を適用する側は、欠けた像の代わりに整数 0 を読み、入力 sort の不適合により測度の全域解釈は 0 になる。像があるときは両辺が同じ像を読み、像の観測が得られない場合や、Bytes の要素または Map・Set の鍵の観測が測度の条件を満たさない場合も、測度の部分評価を成功に変えない。

`projectInteger_sound`・`IntegerProjection.predicate_sound`・`ProofQueries.encodedQuery_sound` の言明を変更していない。証明書の構成子、再検査の健全性、進行・保存・エフェクトの健全性の言明、`Builtins.*Assumptions` と宣言的な規則も変更していない。公理と `sorry` の追加はない。Rust の製品コード、書き出しと応答器、交換の版、比較の上限・倍率・鍵・期待は無変更である。簡約した照会の内容と指紋は変わりうるので、旧応答を新しい照会には再使用しない。

## 局所の例と手元の検査

[`RecordProjection.lean`](../../../../../formal/tests/RecordProjection.lean) は宣言照合と証明書の再生を境界とし、七測度で正例と負例を同じ表で確かめる。正例は目標と前提の両側の簡約、負例は宣言した型・参照の結果 sort・選んだ項の sort、構成子、所有者、位置外、欄数、`some none`、直接の構成値でない受け手である。別の有効な位置は、その位置の前提からだけ再生できる。置換像の欠落と像の観測の欠落、正常な空の値、NUL、文字数 1・UTF-8 バイト数 2 の文字列も区別する。

[`CertificateScan.lean`](../../../../../formal/tests/CertificateScan.lean) は別の境界で、リスト長の既存の未確定スロットの例を残し、sort がすべて分かっている照会でも七測度を送信前に簡約し、元の照会で再生できることを確かめる。実応答を渡す場合には、照会文書と指紋を照合し、七つの応答の操作列と証明書を `ProofAnswerData.decode` で再検査する。新しい非公開の補題も公理の監査対象とし、対象が見つからなければ監査を失敗させる。

既存の [`test_record_projection.py`](../../../../../formal/tests/test_record_projection.py) には、簡約後の文書を既存の `answer_proof_queries` に渡す固定例を加えた。射影を実装した Lean 側から期待値を作らず、七測度の照会を固定して、版・照会の指紋・応答の鍵・証明書・操作列を照合する。応答器だけの例は Lean の宣言照合を検査しない。既存の整数欄の例は消していない。製品へ試験用の差し込み口を足さず、新しい台本やファイル種別も追加していない。これらが `test-audit` の作成時の関門で、別機で基準版の射影の正例が失敗することも確認する。

| 手元の検査 | 結果 |
|---|---|
| `CARGO_INCREMENTAL=0`、`CARGO_TARGET_DIR=<tmp>/target` で `cargo build --locked -p benitoite --features formal-exchange --example answer_proof_queries` | 終了 0。約 25 秒 |
| `python3 -B formal/tests/test_record_projection.py --measure-fixture <出力> <answer_proof_queries>` | 終了 0。七行とも `proved`、使用数は各 554、操作列の長さと一致。Lean の元の目標での再生は未実施 |
| `scripts/check.sh --level work --base 3dfd40353 --only spec_tally,spec_examples` | 終了 0。仕様の集計の自己検査が成功し、言語仕様の例のテスト 7 件が成功した。既定の Lean ビルドは別機へ割り当てた |
| 差分と別機手順の静的な照合 | `git diff --check`、相対リンクと見出しの照合、シェルと Python の構文の検査が成功。work の dry-run で仕様の集計・例と Lean の既定ビルドが選択された |

Lean の本番定義は 31 行追加・23 行削除、Lean と Python の検査例は 175 行追加・10 行削除である。削除した既存の検査例はない。

## 日本語の写しから英語版へ移す箇所

この枝では `docs/design/` の日本語版だけを変更した。`docs/ja/design/` は作っていない。英語版への移し替えでは、次の段落を対象とする。

| 節 | 書き換えた文・追加した文 |
|---|---|
| [01-12「閉じた述語の評価と捕捉」](../../../../../docs/design/01-spec/01-12-core-calculus.md#閉じた述語の評価と捕捉)の線形化の直前 | 「整数の比較を線形化する前に」で始まる段落からリスト長だけの記述を分け、「測度が構成値の欄を直接読むときは」で始まる七測度の適用条件と、「構文にある欄の項の置換像が欠けると」で始まる部分観測と全域解釈の区別を記した。`characterCode` に対応する語は「文字コード」である |
| 同節の内部の証明書 | `andGoal` の段落から欄の説明を分け、「内部の `withProjection` は」で始まる段落に、元の形と簡約した形での再検査、前提と目標での意味の保存、交換の七構成子の維持を記した |
| [07-04「証明する性質」](../../../../../docs/design/07-quality/07-04-formal-semantics.md#証明する性質) | 「前提または目標で構成値の欄の測度を簡約できるとき」で始まる段落を、照会の収集と再検査の説明の直後に追加した。簡約できる測度と sort 未確定の参照のどちらもなければ、整数欄の許可だけでは送信の形を変えず、いずれかがあれば許可された整数欄も同時に簡約することを追記した |
| [07-04「01-12 との対応」](../../../../../docs/design/07-quality/07-04-formal-semantics.md#01-12-との対応) | 「整数比較にある構成値の欄の簡約は」で始まる段落を追加し、Lean の正となる定義、補題の保証、Rust の通常検査との境界を指定した |

## 別機の検査

mpgz690edgew で実装を取り込んだリポジトリの根から実行する。`T` は別機の一時ディレクトリ、`B` は基準コミットを取り出した別の根、`O` は未作成の結果先である。すべての Lean の単独ファイルの検査に `-M 12288` を指定する。既定のビルドも `lakefile.toml` の同じ制限を使う。

```sh
set -eu
T='<別機の一時ディレクトリ>'
B='<基準版を取り出したリポジトリの根>'
O="$T/k10-l05-verify"
A=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10.06
S="$(pwd -P)"
BASE=3dfd403538ab588b5a61a49697d4a78ae34bc593
test "$(git -C "$B" rev-parse HEAD)" = "$BASE"
mkdir "$O"
export CARGO_TARGET_DIR="$T/target" CARGO_INCREMENTAL=0 RUST_MIN_STACK=67108864

# 基準のビルドで、変更後の正例だけが既存の射影で失敗することを確認する。
(cd "$B/formal" && lake build) >"$O/baseline-lake.log" 2>&1
red=0
(cd "$B/formal" && lake env lean -M 12288 --root="$S/formal" \
  "$S/formal/tests/RecordProjection.lean") >"$O/baseline-record-projection.log" 2>&1 || red=$?
printf '%s\n' "$red" >"$O/baseline-record-projection.exit"
test "$red" -eq 1
(cd "$B/formal" && BENITOITE_TYPE_AUDIT_OUTPUT="$O/before-types.jsonl" \
  lake env lean -M 12288 tests/refinement_type_audit.lean) >"$O/before-axioms.log" 2>&1
(cd "$B/formal" && lake env lean -M 12288 tests/CertificateScan.lean) \
  >"$O/before-certificate-scan.log" 2>&1

(cd formal && lake build Benitoite.Release.Refinement.CertificateIntegerProjection \
  Benitoite.Release.Refinement.Surface.CheckFormation Benitoite.Exchange.ProofQueries) \
  >"$O/targeted-lake.log" 2>&1
# この work の選択が既定の lake build を実行し、sorry の診断がないことを確かめる。
bash scripts/check.sh --level work --base "$BASE" --only formal_build >"$O/default-lake.log" 2>&1
(cd formal && lake build surfaceCheck surfaceCheckAll) >"$O/entries-lake.log" 2>&1

CARGO_TARGET_DIR="$CARGO_TARGET_DIR/formal-exchange" \
  cargo build --locked -p benitoite --features formal-exchange --example answer_proof_queries
solver="$CARGO_TARGET_DIR/formal-exchange/debug/examples/answer_proof_queries"
python3 -B formal/tests/test_record_projection.py --measure-fixture "$O/measure-fixture" "$solver" \
  >"$O/measure-fixture.log" 2>&1
(cd formal && lake env lean -M 12288 tests/RecordProjection.lean) >"$O/record-projection.log" 2>&1
(cd formal && BENITOITE_MEASURE_FIXTURE="$O/measure-fixture" \
  lake env lean -M 12288 tests/CertificateScan.lean) >"$O/certificate-scan.log" 2>&1
(cd formal && BENITOITE_TYPE_AUDIT_OUTPUT="$O/after-types.jsonl" \
  lake env lean -M 12288 tests/refinement_type_audit.lean) >"$O/after-axioms.log" 2>&1
for audit in before-axioms after-axioms before-certificate-scan certificate-scan; do
  awk -f scripts/check/formal_axioms.awk "$O/$audit.log"
done
```

基準版の失敗は `RecordProjection.lean` の `measuredProjectionChecks` を読む正例を含む `#guard` の偽であり、入出力や名前解決のエラーではないことをログで確認する。実装後は全 `#guard` が成功し、`CertificateScan` で七測度の送信と、Rust から戻した七つの証明書の元の目標での再生が成功することを確認する。両版の型の書き出しの `name` を鍵に、主な定理の型、主な言明の本体、信頼条件の構成子を照合する。両版の公理ログも宣言名ごとに公理の集合を比べ、既存の監査対象で依存の増減がないことを確認する。新しい局所補題には未許容の公理がなく、プロジェクトの公理と `sorryAx` がないことを確認する。このレビューに合格してから、同じ取り出しで実入口に進む。

```sh
cargo build --locked -p benitoite --features formal-exchange --bin benitoite \
  --example binding_relation_inventory

capture_rc=0
python3 -B "$A/capture.py" --head "$(git rev-parse HEAD)" \
  --rust "$CARGO_TARGET_DIR/debug/benitoite" \
  --inventory "$CARGO_TARGET_DIR/debug/examples/binding_relation_inventory" \
  --output "$O/k1006-f-local" --run >"$O/capture.log" 2>&1 || capture_rc=$?
printf '%s\n' "$capture_rc" >"$O/capture.exit"

capture="$O/k1006-f-local"
join_rc=0
python3 -B "$A/acceptance.py" "$capture" "$capture/conditions.json" "$capture/observations.json" \
  --output "$O/s10-rejoined" >"$O/acceptance.log" 2>&1 || join_rc=$?
printf '%s\n' "$join_rc" >"$O/acceptance.exit"
test "$capture_rc" -eq 0
test "$join_rc" -eq 0
cmp "$capture/s10-summary.json" "$O/s10-rejoined/s10-summary.json"
cmp "$capture/p1-acceptance.jsonl" "$O/s10-rejoined/p1-acceptance.jsonl"

python3 -B - "$O/s10-rejoined" <<'PY'
import json
import sys
from pathlib import Path

root = Path(sys.argv[1])
summary = json.loads((root / "s10-summary.json").read_bytes())
assert (summary["rows"], summary["p1"]) == (26, 25), summary
assert summary["p1Violations"] == summary["p1Unresolved"] == [], summary
assert not any(summary["classifications"].get(k, 0) for k in ("internal", "notComparable")), summary
rows = [json.loads(line) for line in (root / "p1-acceptance.jsonl").read_bytes().splitlines()]
bounded = {r["condition"]: r for r in rows if r["condition"] in {"bounded-20621", "bounded-20622"}}
assert len(bounded) == 2
for value in (20621, 20622):
    row = bounded[f"bounded-{value}"]
    assert row["after"]["status"] == "accepted", row
    lean = row["lean"]
    assert lean["status"] == "accepted" and lean["resultOk"] is True, lean
    assert lean["proofStatus"] == "complete" and lean["rejectedCertificates"] == 0, lean
    limits = [b for b in row["bodyLimits"] if b["definition"] == "decodeSample"]
    assert len(limits) == 1 and (limits[0]["value"], limits[0]["source"]) == (value, "entryPackage"), limits
print("S10: 26 rows, 25 Rust acceptances, zero unresolved P1 rows; both Bounded conditions accepted")
PY
```

| 工程 | 合格に必要な観測 | 所要の目安 |
|---|---|---|
| Lean の対象ビルド・既定ビルド・局所例 | 全ビルド終了 0 で `sorry` なし。基準版で狙った正例が失敗し、実装後は局所例と七つの Rust 応答の再検査が成功 | ビルドは既往 1〜5 分／回、局所例の実時間は不明 |
| 主な言明と公理のレビュー | 型・言明・信頼条件の変更 0、既存の対象で公理依存の差分 0、追加の公理と `sorryAx` なし | 20〜40 分の見込み |
| 017・018 の実入口 | 本体の上限が 20,621・20,622、比較の上限が 206,210・206,220。単独の `decodeSample` の照会が欄を経由せず元の項の文字数を読み、必要な応答が元の目標で再生される。単独で `result.ok=true`、一括の必須処理完了、`mismatched` と `preparationFailure` が 0、証明書の拒否 0。比較停止を一致とせず、倍率 1 の観測は別欄に残す | 採取・照合の能動 20〜35 分、別機の実時間は不明 |
| S10 の再結合と受け入れ | 終了 0、26 行・Rust 受理 25、P1 不一致・未確認 0。旧 Rust の証拠がない `currentOnly` は旧版との一致に数えない。原報告の指紋と二つの再結合結果が一致する | 再結合の実時間は不明。全比較の代わりにしない |

## 迷った点と止める条件

裸の整数欄の簡約を送信の新しい条件に含めると、測度のない既存の照会まで変えてしまう。そこで、送信の条件の検出では整数欄を除き、実際の簡約では再検査と同じ許可を使った。測度の置き換えは一回の射影で選んだ項をさらに簡約しない。欄の参照の sort と `Measure.input` は射影で照合し、宣言型と項の照合は既存の形成の検査に残した。

証明書が番号を詰めた照会でのみ通る、誤った宣言や位置の欄を簡約する、または主な言明・信頼条件・宣言的な規則・公理の依存を変えなければ直らない場合は、採否や上限を変えず設計者に返す。Bounded で目標が簡約された後にも停止が残る場合は、同じ欄の射影の欠落と探索量による停止を分けて記録し、S10 を合格にしない。

## 別機の検査の結果（mpgz690edgew、2026-11-29）

取りまとめが `19f2fd3d7436bf41590136f74f7791e3699b4546` を取り出し、基準 `3dfd403538ab588b5a61a49697d4a78ae34bc593` を別の根に取り出して、上の手順を一つの台本で続けて走らせた（`timeout` は使わない）。基準の根の Lean のビルドは、`formal/` が変わっていない既存のビルドを写して使った。各段の最大常駐量を `/usr/bin/time -v` で記録した（[状態の記録](evidence/status)）。

| 段 | 終了 | 所要 | 最大常駐量 |
|---|---:|---:|---:|
| 基準の `lake build` | 0 | 2 秒 | 0.15 GB |
| 基準での新しい正例（`RecordProjection.lean`） | 1（想定どおり） | 5 秒 | 1.8 GB |
| 基準の公理の監査と型の書き出し・証明書の検査 | 0・0 | 62 秒・3 秒 | 4.5 GB・2.7 GB |
| 対象を指定した `lake build` | 0 | 1,553 秒 | 5.7 GB |
| 既定の `lake build`（`check.sh --only formal_build`） | 0 | 1,199 秒 | 9.3 GB |
| `surfaceCheck`・`surfaceCheckAll` | 0 | 1 秒未満 | 0.2 GB |
| 応答器のビルドと固定照会 7 件 | 0・0 | 31 秒・1 秒未満 | 4.6 GB |
| `RecordProjection.lean`・`CertificateScan.lean` | 0・0 | 1 秒・3 秒 | 1.8 GB・2.7 GB |
| 変更後の公理の監査と型の書き出し | 0 | 60 秒 | 4.5 GB |
| `capture.py --run`（K10.06 の 26 行） | 0 | 156 秒 | 1.1 GB |
| `acceptance.py`（S10 の再結合）と二つの `cmp` | 0・0・0 | 8 秒 | 0.8 GB |

- **主な言明と公理:** 両版とも `scripts/check/formal_axioms.awk` を終了 0 で通った（この台本は誤りを標準エラーに出すだけで、標準出力は空である）。公理の監査のログから宣言ごとの `depends on axioms`／`does not depend on any axioms` の行を取り出して並べた一覧は、両版とも 114 行で、内容が一致した（SHA-256 `77fec42d089c3f5102c3c93d3f82f235865a7e4b0284a4237ec395f13e429d8f`。[基準](evidence/before-axioms.deps)、[変更後](evidence/after-axioms.deps)）。型の書き出し（基準 125,302 件、変更後 125,295 件）で型が変わった 229 件は、全て自動生成の等式（`match_N`・`.eq_N`・`_sparseCasesOn` など）であり、自動生成でない宣言の型の変化は 0 件だった。新しく増えた主な宣言は `IntegerProjection.integerAs_constructed_measure_at` で、置き換えた `integerAs_constructed_list_length_at` を一般化したものである。証明書の検査の出力は「2538 declarations audited, no unexpected axioms or sorryAx」だった。
- **`Bounded` の 2 行:** K10.06 の局所の採取は終了 0。S10 は 26 行・Rust の受理 25、P1 の違反・未確認とも 0 件になった（[要約](evidence/s10-rejoined/s10-summary.json)）。`bounded-20621`・`bounded-20622` は、Rust・Lean とも受理、`resultOk = true`、必須の処理 `complete`、証明書の拒否 0、`decodeSample` の本体の上限は 20,621・20,622（入口の設定）だった。どちらも、倍率 1 の製品の上限での Lean の結果は受理に届かず（`productionResultOk = false`）、照会 837 件のうち 70 件が製品の上限を超えた。これは J-K10-8 の決定どおり、倍率 10 の比較では一致に数え、製品の上限の超過を別に示すものである（[2 行の要点](evidence/s10-rejoined/bounded-rows.json)。全行の表の SHA-256 は [p1-acceptance.sha256](evidence/s10-rejoined/p1-acceptance.sha256)）。
- **作業末:** 既定の `lake build` は `check.sh --level work --base 3dfd40353… --only formal_build` で行った。Rust の lib 全件などの作業末の検査は、K10.06 と合わせて取り込みの前に走らせる。

- **`Bounded` の照会の形と一括（[RV-K10-L.05](../../reviews/RV-K10-L.05.md) の M1 の処置）:** 017・018 の単独の第 1 回の照会（`program/queries-0/queries.json`、各 36 行）のうち、`decodeSample`（本体の接頭辞 `[0,3,1]`、`index` 0）の 6 候補の目標に、欄の参照（`field`）は残っていない。目標は `stringCharacters(v0)` を直接読む形に簡約されていた（K10.06 の採取では `stringCharacters(Sample(v2,v1,v0).label)` が残っていた）。一括の報告（`batch/report-0.json`）は、両方とも入力の結果が `checked`、`mismatched` 0、`preparationFailure` 0 だった。[照会の目標・指紋と一括の結果](evidence/bounded-queries.json)

合格に必要な観測（上の表）は全て満たした。Rust の lib 全件などの作業末の検査はこの単位（Lean・Python・文書の変更）には割り当てず、K10.06 を締める取り込みの前の作業末の検査で行う。

## RV-K10-L.05 の軽 L2〜L6 の処置

基準は `ee74cb4deb03d907ca245844fbaac417bf23cd78` である。[レビュー](../../reviews/RV-K10-L.05.md)の M1 と L1 は上の別機の結果に記録済みである。今回の差分は Lean の検査例と文書だけであり、本番の定義・補題の本体と言明は変更していない。

| 所見 | 処置 |
|---|---|
| L2 | `CertificateScan.lean` に、宣言で許可された整数欄のみを含み、すべての sort が分かっている照会を加えた。`report` が送信する目標が欄を残すことを確かめる |
| L3 | `RecordProjection.lean` に、宣言で許可された List の欄に `stringCharacters` を当てる負例を加えた。欄の許可が通ることを先に確かめ、`IntegerProjection.predicate` の側が項を簡約しないことを検査する |
| L4 | 冒頭から設計者の決定へリンクし、設計の本文は保ったまま対象を六測度へ広げたことを一文追記した。リンク先の決定はこの枝になかったため、`san_benito` の `300a167227b054cdec36931266d1f5b61603a339` から該当する一項目をそのまま写した |
| L5 | 01-12 の追加段落の用語を、同じ節の表の「文字コード」に揃えた |
| L6 | 07-04 に、照会を簡約して送る条件と、条件を満たすと許可済みの整数欄も同時に簡約することを明記し、英語版へ移す箇所の表を更新した |

L2 の持ち主は照会の送信、L3 の持ち主は整数比較の射影である。L2 の既存の照会例には、測度も sort の欠落もない状態で許可が通る欄がない。L3 の既存の sort の負例では欄の許可が先に失敗する。今回の例はその二つを分けて確かめ、試験用の入口を本番のコードに足さない。

### 別機での局所検査と退行の対照

mpgz690edgew で、対象の Lean モジュールをビルド済みのリポジトリの根から実行する。`O` には別機の未作成の出力先を絶対パスで指定する。通常の検査では二つの局所ファイルをそのまま実行する。退行の対照は、レビュー時の基準から計算に必要な定義を一時ファイルへ写して別の名前空間に置き、各条件を一つずつ外す。新しい例はその計算を呼ぶ箇所だけを差し替える。L3 は計算する定義だけを写すため、条件を外したことで証明の前提が変わっても、補題を改変せずに例の失敗を確かめられる。

```sh
set -eu
O='<別機の未作成の出力先>'
mkdir "$O"
(cd formal && lake env lean -M 12288 tests/RecordProjection.lean) >"$O/record.log" 2>&1
(cd formal && lake env lean -M 12288 tests/CertificateScan.lean) >"$O/scan.log" 2>&1

python3 -B - "$O" <<'PY'
from pathlib import Path
import subprocess
import sys

out = Path(sys.argv[1])
base = "ee74cb4deb03d907ca245844fbaac417bf23cd78"

def source(name):
    return subprocess.check_output(["git", "show", f"{base}:formal/{name}"], text=True)

def replace(text, old, new):
    assert text.count(old) == 1, old
    return text.replace(old, new, 1)

def section(text, first, last):
    start = text.index(first)
    return text[start:text.index(last, start + len(first))]

def example(text, message):
    assert text.count(message) == 1, message
    start = text.rindex("#eval show IO Unit from do", 0, text.index(message))
    return text[start:text.index("\n\n", text.index(message))]

scan = Path("formal/tests/CertificateScan.lean").read_text(encoding="utf-8")
queries = source("Benitoite/Exchange/ProofQueries.lean")
queries = replace(queries, "!(r.result == .integer) && q.projection t", "q.projection t")
assert queries.count("Benitoite.Exchange.ProofQueries") == 2
queries = queries.replace("Benitoite.Exchange.ProofQueries", "Benitoite.Exchange.QueriesWithoutIntegerGuard")
l2 = example(scan, "an integer field alone changed the encoded goal")
(out / "WithoutIntegerGuard.lean").write_text(
    "import SurfaceCheck.Main\n" + queries + "\n"
    "open Lean hiding Term\n"
    "open Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface\n"
    "open CertificateScan Benitoite.Exchange.QueriesWithoutIntegerGuard\n\n"
    + section(scan, "private def body ", "#eval show IO Unit from do")
    + l2 + "\n", encoding="utf-8")

record = Path("formal/tests/RecordProjection.lean").read_text(encoding="utf-8")
projection = source("Benitoite/Release/Refinement/CertificateIntegerProjection.lean")
definitions = section(projection, "mutual\n  private def projectInteger ", "mutual\n  private theorem")
definitions += section(projection, "def predicate ", "theorem predicate_sound")
definitions = replace(definitions, " ∧ r.result = m.input", "")
l3 = example(record, "a string measure simplified an approved list field")
l3 = replace(l3, "IntegerProjection.predicate", "ProjectionWithoutMeasureSort.predicate")
(out / "WithoutMeasureSort.lean").write_text(
    "import Benitoite.Release.Refinement.ProofContract\n"
    "import Benitoite.Release.Refinement.Surface.CheckFormation\n\n"
    "open Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface.CheckFormation\n\n"
    "namespace ProjectionWithoutMeasureSort\n" + definitions
    + "end ProjectionWithoutMeasureSort\n\n"
    + section(record, "private def declaration ", "#guard replay")
    + l3 + "\n", encoding="utf-8")
PY

check_failure() {
  name="$1"
  expected="$2"
  rc=0
  (cd formal && lake env lean -M 12288 --root="$O" "$O/$name.lean") \
    >"$O/$name.log" 2>&1 || rc=$?
  test "$rc" -eq 1
  test "$(grep -c 'error:' "$O/$name.log")" -eq 1
  grep -F "$expected" "$O/$name.log"
}
check_failure WithoutIntegerGuard 'an integer field alone changed the encoded goal'
check_failure WithoutMeasureSort 'a string measure simplified an approved list field'
```

| 検査 | 合格に必要な観測 | 所要の目安 |
|---|---|---|
| 通常の局所検査 | 両ファイルが終了 0。宣言による整数欄と List 欄の許可が通る | 前回は各 1 秒・3 秒。今回の実測は未取得 |
| 条件を外した二つの対照 | L2 は送信した目標の形、L3 は List の欄を誤って簡約したことを理由に、それぞれ終了 1。型検査・名前解決・欄の許可の失敗は合格にしない | 不明 |

手元では `git diff --check`、相対リンク、コマンドの構文、一時ファイルの生成を確認した。`scripts/check.sh --level work --base ee74cb4d --only spec_tally,spec_examples` は終了 0 で、仕様の集計の自己検査と言語仕様の例 7 件が通った。`lake` は起動していない。通常の局所検査と退行の対照の実行は別機に残る。

#### 別機での結果（mpgz690edgew、2026-11-29）

取りまとめが `062f54ca25c3d108472fbc0037fd3d19ecd8713a` を取り出し、上の手順を走らせた（`formal/` の本番の定義は変わっていないので、既存のビルドを使った）。`RecordProjection.lean`・`CertificateScan.lean` はいずれも誤り 0 で通った。条件を外した二つの対照は、それぞれ誤り 1 件で終了し、誤りの文はちょうど狙いの `an integer field alone changed the encoded goal`（L2）と `a string measure simplified an approved list field`（L3）だった。合格に必要な観測を満たした。
