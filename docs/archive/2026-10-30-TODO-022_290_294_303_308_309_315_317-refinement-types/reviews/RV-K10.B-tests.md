# RV-K10.B-tests のレビュー

- 日付: 2026-11-28
- 担当: Claude（Opus）
- 対象: 統合の枝 `m014/k10-int` の `14f5f6dcf06dc342f792a73ce22fe2c17ef24fc9`（K10.14 を取り込んだ版）。群 B（K10.01・.10・.11・.02・.03（b・c）・.12・.04・.13・.14）のうち、試験・台本・証拠。具体的には `crates/benitoite/tests/` の変更（`desugar_export.rs`、`desugar_export/{proof_queries,method_proof_steps}.rs`、`check_named.py`・`check_at.py`・`routing-manifest.json`・`exchange-manifest.json`、`cli_process/{formal_check,limit_reports}.rs`、`golden.rs` と `tests/fixtures/`）、`examples/binding_relation_inventory.rs`、`scripts/check/{formal_plan,test_policy}.py`、`formal/tests/` の corpus 20 への更新、改造の `k10/k10.NN/` の台本・results.md・evidence、`effort-ledger.md`
- 基準: `eb72f703e485850f7349343a6f80359c2ae0e9bb`（群 A の処置を取り込んだ版）。差分は 2,595 ファイル
- 方法: 読むだけ（`git diff/log/show/grep` と台本・証拠の読み取り）。cargo・lake は走らせていない。リポジトリへの書き込みはしていない。台本の振る舞いは、一時の写し（スクラッチの `rv-k10b-2/`）で次の三つだけを確かめた。(1) `14f5f6dcf` の `git archive` で `formal_plan.py --self-test` と `test_policy.py` を実行した。後者は写しの中に作った使い捨ての git リポジトリで実行した。(2) K10.14 の `summarize.py` に合成の入力を与えた。(3) 証拠の gz と三文書の SHA-256 を照合した。「確かめた」は、読んで確かめたことと、この三つの実行の結果だけを指す。机上の推測は「要確認」と書いた。

## 確かめたこと

- **経路表と固定入力の版の更新は機械的である。** `routing-manifest.json` の差分は 1,832 行の `"version": 19` → `20` だけで、判定欄（`status`・`code`・`location`・`comparison`）と鍵に変更はない。`formal/tests/` の差分も、版の数字、明示の `"effectiveProofSteps": null` の追加（129 行）、説明文の版の数字に限られる。`exchange-manifest.json` は `namedVersions.corpus` だけが変わった。新しい比較鍵と判定欄の登録はない。K10.12・K10.14 の新入力は `testdata` の外（`tests/fixtures/{method-proof-steps,binding-relations}`）に置かれ、`golden.rs` の `GOLDEN_ROOTS` から通常のゴールデンの入口だけを通る。J-K10-4 の承認前の登録に当たるものは見つからなかった。
- **`formal_plan.py` の変更は判定を緩めず、生成入力の `null` を拒むようになった。** `_corpus_body_limits` は生成 corpus の利用者本体で `effectiveProofSteps` の欠落・`null`・0・属性との不一致を拒否する。上位クラス用の単位では属性と実効値の両方が `null` であることを要求する。`_check_query_limits` は、照会の `path` の形の検査を新しく行い、関数本体の `productionLimit` を選択済みの値と照合する。以前は倍率の比だけを見ていた。緩んだのは、固定の標準本体の `production == comparison == 40960`（倍率 1）を受け入れる点だけで、これは S08 の設計どおりである。独立入力として扱う stem は `_INDEPENDENT_NAMED`（`named-types`・`named-static-calls`）の一覧から引き、準備・発行・再読・`check_named.py` が同じ一覧を使う。これで RV-K10.A の情報-1 のうち「生成入力の `null` が黙って継承に回る」穴は、束を作る側で閉じた。
- **`formal_plan.py --self-test` と `test_policy.py` は `14f5f6dcf` で通る。** K10.03・K10.03b では sandbox が `ps` を拒否し、いずれも完走していなかった（`timeout exit lost`）。レビュー担当の手元の写しでは、`formal_plan.py --self-test` が終了 0（22 秒）で、`corpus 20 and query limits: two kinds of bodies accepted; seven variants refused`、`exchange version: corpus 19 rejected, corpus 20 required`、時間切れと scope の停止の対照まで出力した。`test_policy.py` は 40 件全て成功（74 秒）。`test_policy.py` の変更は、版の数字と、照会の位置 `[0]` を現行の `[0,0,1,0]` に直し `body_limits` を渡すことだけで、11 ケースの期待は変わっていない。
- **K10.04 の S10 の行は、本体別の上限が実入口に届くことを示す。** `evidence/p1-acceptance.jsonl` の 6 行を読んだ。全行の `bodyLimits` は `comparison: "match"` で、`expectedValue` は手書きの `expected.json` から採っている。交換の値を自分自身の期待に使っていない。`settings-entry` では、照会の上限が 9,000/17,000/100,000 と、その 10 倍の比較用の値で照合されている。`settings-methods` は、入口の `Measure[Unit].measure`（17,000）と依存の `Measure[Boolean].measure`（12,000）という同名の実装メソッドと、照会のない `noQuery` を含む。正の 4 行は受理・`resultOk:true`・拒否の証明書 0 である。負の 2 行（比較上限での停止、証明書の拒否）は `notComparable` で、一致に数えていない。倍率 1 の `productionResultOk:false` は、J-K10-8 (a) と S10 のとおり受理を求めずに記録されている。誤った 100,000 の申告、所有者の入れ替え、`noQuery` の欠落の三つの変異は、`replay.py` の Rust 限定の照合で拒否された（Lean の負例とは区別して記録されている）。
- **K10.12 の正負の登録と実入口。** 正の二入力は original と batch の両方で受理され、証明書の拒否 0、比較上限の打ち切り 0 だった。製品の上限を超えた応答（6/6 件と 8/8 件）は別に記録されている。負の三入力は、ゴールデンの `.diag.json`（E0802 [17,34)、E0803 [102,120) と副位置 [82,99)、E0201 [94,95)）と、`formal_check_stops_at_rust_method_attribute_diagnostics` で確かめられている。後者は Lean を起動しないことと、stderr が `check` と一致することを確かめる。書き出しの属性欄を `null` にする変異で正例が失敗したことも記録されている。採否表の案は README の J-K10-4 の決定（2026-11-28）と一致する。
- **K10.13 の J-K10-9 の取り直し。** 24 行の本体の上限は、設定から独立に求めた期待と全て一致した。リストの上限 1・10 の 4 入力の停止は、`summarize.py::stage2_review` が `comparisonLimitExceeded == 2` を要求したうえで `comparison-stopped`（「一致に数えない」）として別に分けている。一致には数えていない。`bind-slot` の 9,000・既定の 4 入力は、第 2 段で受理になった（`rechecked`、停止 0、拒否 0）。この判定は `binding_proof.py::acceptance` の、`y = 1` を前提に証明され `used` となった葉を要求する照合に結ばれている。旧新の照会の対応は、宣言の記号と本体内の相対パスを鍵とし、関数の番号には頼っていない。既知の 8 入力は未編集のまま、formal-check（往復あり）で両側が受理した。往復なしの厳密検査で受理を求めて誤った形（`bind-slot` の `related`）は、往復付きに直されている。
- **K10.14 の受理の証拠は、同じ書き出しの指紋に結ばれている。** `lean-acceptance.json` の 3 行（`structuralKeys`・`list-at-bare` の `main`・`corpus-sample-with-refined-stdlib` の `second`）について、圧縮した原報告 9 個を展開した SHA-256 が全て台帳と一致した。`opaque-formal/` の三文書の SHA-256 も `exchangeSha256` と一致した。`summarize.py::acceptances` は、単独と一括の両入口、`complete`、停止 0、拒否 0、`matched`、`sourceArtifacts` の指紋の一致を全て要求する。鍵は、入力の SHA-256、宣言の元位置、三文書の指紋、本体名の組である。証拠がない本体は `awaitingLeanEntry` に残るので、案 A の区分（44 関係）は全て実入口の受理に結ばれている。読めない位置は `except` で落とさず `unconfirmed` に数える。
- **試験の作成時の関門。** K10.01・.02・.03・.10・.11・.13 は、修正前の失敗（終了 101 と意図した理由）を記録している。K10.12 は変異で失敗を示した。K10.14 の 5 件のゴールデンは、現在の振る舞いを固定する回帰入力として四問に答えている。応答器の新しい試験 2 件は、同じ証拠を違う鍵・予算・所有者・SHA-256・版で拒否する固有の退行だけを足している。試験専用の公開 API とフラグは見つからなかった。採取の目印（`$bindingInventory`）は、開発用の入口が `binding_inventory` を持つときだけ入り、三文書を組み立てる前に除かれる。
- **証拠の規約。** 群 B の改造の文書に、手元の絶対パス、`work/`・`private/` の参照、docs/todo へのリンクはない。別機の絶対パスは evidence の原報告（K10.12 に 4 件、K10.13 に 331 件、K10.14 に 2 件）にだけ残る。これは前例どおりである。大きな原本は `raw-manifest.txt` と `population-artifacts.json` に大きさと SHA-256 が残る。

## 所見

件数は重 0、中 4、軽 6、情報 5。

### 中

**中-1 K10.14 の数え上げが、葉のない受理の義務で使った関係を数えない**

- 場所: `k10/k10.14/summarize.py` 90 行（`final[number] = (row, None, [])`）と 296 行（`if attempt is None: continue`）。
- 問題: `relation_events` は、受理されて葉が 0 件の義務に試行を結ばない。そのため `relate` は、その義務の文脈（`attempt["context"]`）も `from` も読まずに次へ進む。型が構文として一致して受理された義務（`from` が関係付きの型）で使われた関係は、数えられない。その本体は「使った関係なし」（`no-used-relation-bodies`）に入る。units.md の「関係が採用した判定の入力になったことを数える」に反し、「読めない本体・結べない関係を『関係なし』の 0 件にしない」という完了条件の趣旨にも外れる。K10.14 の結果自身も、このような義務の例を記録している。リストの対象で「義務 1・2 は `ListElement`、義務 3 は `needOnes` の `CallArg`。この 3 件の `refine_leaves` は空」であり、先頭の義務は `from = to = Integer{v | v = 1}` だった。
- 再現: 合成の入力で確かめた。束縛 3 に `Refined(Integer, v = 1)` を作り、義務 0 の文脈にその束縛を置き、`result` を `accepted:true, leaves:0` とする。この入力を `summarize.py` に渡すと、`{"bodies":1,"checked":1,"no-used-relation-bodies":1,"unconfirmed-relations":0}` となり、本体の `relations` は空だった。実際の Rust がこの形の義務で関係を使っているか（たとえば `bind y <- 1` の後の `need(n: y)` で `need` の引数が `Integer{v | v = 1}` の場合に、葉が 0 件で受理されるか）は要確認である。
- 影響: 修正後の「欠落・未確認 0」は、葉を持つ義務に限った主張になっている。束縛の関係は S15 で交換に載るようになったので、修正後の束縛の欠落は起きにくい。危険が残るのは、スロットの関係（`finish_slot_values`）を葉なしで使う本体である。最終の P1 は F-CLOSE の全比較で捕まるが、K10.14 の完了の証拠としては足りない。
- 修正案: (1) 試行の `from` を結果に結び、受理されて葉が 0 件の義務でも、`from`（と文脈）が作成済みの関係の型と一致すれば使用として数える。結べないものは `unconfirmed` にする。(2) 固定対照に、旧版 `4e3d2af6c` で欠落として拾われるべき葉なしの束縛の形を一件足し、修正前に拾い、修正後に消えることを示す。(3) 母集団の原資料（`population-artifacts.json` の指紋のもの）が残っていれば集計だけをやり直す。無ければ走査をやり直す（既往は並行で約 6 分、直列で約 18 分）。K10.05 で束縛の行を確定する前に行う。

**中-2 統合試験が改造のディレクトリの資料を読む**

- 場所: `crates/benitoite/tests/cli_process/formal_check.rs` 12〜16 行の `comparison_cases()`（`docs/2026-10-30-…-refinement-types/k10/k10.04` の `expected.json` と `settings-methods/`、R70 の `settings-entry`）と 51 行（`k10-p.01/evidence/bindvar`）。
- 問題: 基準版の `crates/` には改造の文書への参照が一つもなかった。群 B で初めて入った。改造を終えると、このディレクトリは `git mv` で `docs/archive/` へ移る（AGENTS.md「改造の進め方」6）。そのとき `formal_check_exports_selected_body_limits` と `formal_check_exports_related_binding_types` は失敗する。保管庫は読み取り専用で現在の作業の根拠にしないので、パスを付け替えて済ませることもできない。もう一つの問題として、`scripts/check.sh` は `docs/*` を文書だけに分類する（346 行）。このため、これらの入力や `expected.json` を編集しても `cli_process` は選ばれない。読めば確定する。
- 修正案: 入力（`settings-entry`、`settings-methods`、`bindvar` の 8 入力）と `expected.json` を `crates/benitoite/tests/fixtures/` の下へ写し、試験はそこを読む。改造の文書からはその場所へ相対リンクで引く。K10.05 で K10.12 の fixture を配置するときに同じ変更で行い、check.sh の分類が `tests_related` を選ぶことを `--dry-run` で確かめる。

**中-3 K10.03 が別機に申し送った F-LOCAL と、群 B の前半の作業末の記録が改造にない**

- 場所: `k10/k10.03/results.md`「計画との差と申し送り」の表（六入口の独立交換、幅・At・範囲、`test_proof_recheck.py`・`test_record_projection.py`・`test_certificate_scan.py`、名前付きの局所段と自己検査、`.02` とそろえた作業末）。`checks.md` の F-LOCAL の「B .03/.04」の行。
- 問題: 改造の中を `test_named_exchange`・`test_proof_recheck`・`test_certificate_scan`・`_named-input`・`test_range_rejections` で探すと、該当は K10.03 の申し送りと群 A の目録だけで、実行の記録はない。corpus 20 に移した `formal/tests/` の独立 fixture 7 群（明示の `null` を含む）を Lean の六入口に通した証拠も、改造の中にない。K10.01、K10.10/.11、K10.02/.03（b・c）の各取り込み状態の作業末の work も、K10.12 の「2,943 件」「2,947 件成功（取りまとめの報告）」という一文だけで、コマンド・基準・終了・時間が残っていない。K10.04 以降の work は記録されている。自己検査の完走は、上の「確かめたこと」のとおりレビュー担当の手元で補えた。しかし Lean を要する残りの項目は補えていない。
- 修正案: 実行済みなら、取りまとめが当時のコマンド・版・終了・時間と原報告の指紋を `k10.03/results.md` に追記する。未実行なら、`14f5f6dcf` で F-LOCAL の「B .03/.04」の行（六入口の独立交換と `test_proof_recheck.py <surfaceCheck>`）を一度走らせて記録する。前半の work は、実行の記録があれば写す。無ければ、K10.04 の work（`9aeb672da` が基準で、全統合ターゲットを含む）が後の状態を覆っていることを理由付きで書く。F-CLOSE の起動前の条件にする。

**中-4 篩型の定数を Lean の実入口で確かめるという設計者の決定が未実行である**

- 場所: `k10/k10.03b/results.md`「mpgz690edgew への申し送り」。README の 2026-11-28「篩型の定数の書き出し」の決定は、「Lean の実入口が篩型の定数を検査できるかを formal-check で確かめ、Lean が断るなら原因を示して改めて諮る」としている。
- 問題: `refined-constant.bnt` と `refinement-e0475-steps-exhausted-constant.bnt` の `formal-check` を実行した記録は、改造の中にも `san_benito` 側にもない（`grep` の該当は K10.03b と K10.11 の記述だけ）。書き出しは直されたので、Rust が受理するこの定数は F-CLOSE の P1 の母集団に入る。Lean が断れば P1 の違反になる。
- 修正案: 申し送りの二行のコマンドを、`14f5f6dcf` の比較機能付きの CLI と現行の `surfaceCheck` で走らせる。`rust.status`・`lean.status`・`result.ok` と原報告の指紋を `k10.03b/results.md` に追記する。所要は数秒と見込む。群 C の採否表を作る前に行う。

### 軽

**軽-1 K10.14 の作業末で `advisories` が走っていないのに「全て成功」と記している**

- 場所: `k10/k10.14/evidence/remote-final/work-summary.txt` と `r14b/status`（`work 1 524`）、`k10/k10.14/results.md` 366〜370 行。
- 問題: 計画は `Cargo.toml` の変更（example の登録）を理由に `licenses` と `advisories` を選んだ。別機では `licenses` が `cargo-deny` の不在で失敗し、`check.sh` はそこで止まった。手元で補ったのは `--only licenses` だけで、`advisories` は一度も走っていない。AGENTS.md は、work で依存の manifest が変わったときに `advisories` を自動で選ぶとしている。
- 修正案: 同じ版で `scripts/check.sh --level work --base 2a659ff5e8f74ad8a2e1f0a8baa5271e6fd42719 --only advisories` を実行し、生の出力と対象別の結果を evidence に置く。results.md の「全て成功」を、走った段と補った段の列挙に直す。

**軽-2 ソルバの手数 2,828 を試験と比較入力に直書きしている**

- 場所: `cli_process/limit_reports.rs` の `method_proof_steps_accept_at_the_limit_and_stop_one_step_over`（1289〜1308 行。2,828 と 2,827 の 5 条件）と、`tests/fixtures/method-proof-steps/method-proof-steps-project/dep/package.bnt` の `proof-steps "2827"`。
- 問題: 2,828 は `x + 1` の葉を今の判定の手続きで解く手数である。手数の計上や探索の順を変えるだけで試験は壊れる。依存の対照は、手数が減れば「上限で止まる」の期待が外れ、手数が増えれば正の比較入力の依存の `probe` が拒否になりうる（要確認）。同じファイルの 325〜326 行は「値そのものは判定の手続きの探索の順に依るので、同じ入力の行どうしの一致で確かめる」としており、この方針とも食い違う。
- 修正案: 試験の中で、まず十分大きい上限で `used = N` を観測し、N と N−1 の二条件で受理と停止を確かめる。比較入力の依存の上限は、属性による引上げが要る十分小さい値（たとえば 1,000）に変え、境界そのものは試験の側だけで扱う。

**軽-3 K10.13 の集約器が `rejectedCertificates` の欠落を 0 と同じに扱う**

- 場所: `k10/k10.13/summarize.py` 167 行（`row["rejectedCertificates"] in (0, MISSING)`）と 175 行（`comparisonLimitExceeded`）。
- 問題: 照会のない受理（`collected`）や Rust の拒否で欄が無いのは正しい。しかし、`rechecked` の報告から欄が消えても通ってしまう。第 1 段との一致の照合が `proofExchange.stage` を含むので実害は小さいが、「欠けた欄を空と読み替える」形である。
- 修正案: `MISSING` を許すのを、`proofExchange.stage` が `collected` の行と Rust が拒否した行に限る。

**軽-4 K10.14 の新しい正例 5 入力は単独の入口だけで確かめている**

- 場所: `k10/k10.14/results.md`「別機の受理と作業末の検査」の採否票 7〜11 の行（`formal-check` の original だけ）。
- 問題: `checks.md` の F-LOCAL の「B .13/.14」の行は、「.13 にない追加入力」に `surfaceCheckAll` と `desugarDiff`・`coverageDiff`/`coverageProgramDiff` を当てるとしている。`list-at-bare` と `corpus-sample` は `_surface` で一括の入口も通したが、新しい 5 入力は単独の入口だけである。
- 修正案: K10.05 で登録する前に、5 入力を `formal_plan.py _surface` と K10.13 の `readers.py` と同じ読者に一度ずつ通して記録する。登録後の F-CLOSE で代えるなら、その旨を `checks.md` の割り当てに書く。

**軽-5 証拠の README の見出しへのリンクが切れている**

- 場所: `k10/k10.14/evidence/opaque-formal/README.md` 3 行の `../../results.md#別機でテスト本体を確かめるコマンド`。
- 問題: 見出しは「別機でテスト本体を確かめたコマンド」（results.md 53 行）である。
- 修正案: アンカーを `#別機でテスト本体を確かめたコマンド` に直す。

**軽-6 時間とトークンの記録が群 B の前半を覆っていない**

- 場所: `effort-ledger.md` 1366〜1379 行。
- 問題: 群 B の行は K10.04・.13・.14 だけである。K10.01、K10.10、K10.11、K10.02（再開を含む）、K10.03、K10.03b・.03c、K10.12（.12b・.12c と別機の二回の再生を含む）と、取りまとめの各作業末が無い。K10.12 の外側の時間（455・819・376 秒）は results.md にあるが、台帳には無い。
- 修正案: 抜けを指摘するにとどめる（取りまとめが分かる範囲で追記する）。

### 情報

**情報-1 `formal_plan.py` はメソッド本体の製品の上限を選択済みの値と照合しない**

- 場所: `scripts/check/formal_plan.py` 3024 行からの `_check_query_limits`。
- 内容: `path[0] == 0` の関数本体は選択済みの値と照合するが、`path[0] == 1` の実装メソッドは倍率の比だけを見る。照合の主は応答器（`proof_queries.rs::body_limits` と `BodyLimit`）で、K10.04・K10.12 の再生も独立の期待と照合しているので、穴にはなっていない。束の側で関数とメソッドを揃えたい場合は、`_corpus_body_limits` が実装ごとのメソッドの値も返せばよい。急がない。

**情報-2 K10.14 の集約は、記録された文脈を使用として広めに数える**

- 場所: `k10/k10.14/summarize.py` の `relate`。`attempt["context"]` の各項を、作成された関係の型と一致すれば `Binding`/`Arg` の使用に数える。
- 内容: units.md は「文脈に関係があるだけの例を確定件数に入れない」としている。この数え方は確定件数を多めに出す方向であり、欠落を隠す方向ではない。中-1 を直すときに、件数の定義の注記を results.md に足すとよい。

**情報-3 往復なしの厳密検査で受理を求める対照は、まだ残る**

- 場所: `k10/k10.13/controls.py` の 56 観測と、`k10/k10.14/independent.py` の注釈・`_`・パターン・リストの 4 組の正例。
- 内容: どれも別機で受理されており、偽の合格の方向には働かない。ただし Lean の内部探索や交換の形が変わると、証明書の往復が要るようになって偽の失敗が出うる。レコード欄の組で起きたことと同じである。その場合は、K10.13 の `binding_proof.py` か K10.14 の `with_proof` に移す。

**情報-4 K10.05 での fixture の配置には、四か所の参照の付け替えが伴う**

- 内容: `tests/fixtures/method-proof-steps` と `tests/fixtures/binding-relations` を `testdata` へ移すときは、`golden.rs` の `GOLDEN_ROOTS`、`limit_reports.rs` の `include_str!`、`method_proof_steps.rs` の `root`、`formal_check.rs` の `root` を同じ変更で直す。同じ入力の二重の収集を避けるため、`tests/fixtures` の側は消す。中-2 の入力の移動も同じ変更に入れるとよい。K10.11 の `testdata/types/refinement-e0475-steps-exhausted-constant.bnt` は `testdata` の中にあり、全件の writer の走査には入るが固定経路表には無い。採否は K10.05 の扱いである。

**情報-5 K10.13 の short は `san_benito` に記録され、93 点が全て判定不能だった**

- 内容: `tools/bench/results/2026-11-28-f7784b5a-k10-13-vs-start/` は `san_benito` の `fda9f37a9` にあり、統合の枝には入っていない。比較の範囲は K10 の開始版から K10.13 までで、製品を変えた .01・.10・.11・.02・.13 を覆う。台帳の記録は「退行の疑い 0」である。判定不能だけで終わった扱いが benchmark の手順に合うかは、試験・台本の範囲の外なので判断しない。

## 判定

群 C へ進めてよい。ただし、束縛の行の確定（K10.05 のうち K10.14 の結果を使う部分）は中-1 を直した後に行う。試験・台本に、停止を一致に数える、期待を Rust の出力から作る、比較器の許容を広げる、といった黙って弱める形は見つからなかった。経路表と固定入力の版の更新は機械的で、新しい比較鍵や判定欄の未承認の登録もない。K10.04 の S10、K10.12 の実入口、K10.13 の 24 入力、K10.14 の受理の証拠は、それぞれ独立の期待と同じ書き出しの指紋に結ばれている。

先に直すものは次のとおりである。

1. 中-1（葉のない受理の義務を数える）。K10.05 で束縛の行を確定する前に行う。
2. 中-4（篩型の定数の formal-check）。数秒で終わるので、群 C の採否表の前に行う。
3. 中-2（試験が読む資料を `tests/fixtures` へ移す）。K10.05 の fixture の配置と同じ変更で行う。
4. 中-3（K10.03 の F-LOCAL と前半の work の記録）。F-CLOSE の起動前に行う。

軽-1 は記録の追記で済む。軽-2〜軽-6 は K10.05 か群 C の小さな変更で直す。
