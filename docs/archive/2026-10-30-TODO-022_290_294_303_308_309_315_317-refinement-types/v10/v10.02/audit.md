# V10.02 テストの監査

開始版 B0 は `80e8127a4f7edff946529153b2002666cc35edc1`、監査した版は `m014/v10` の `99bb5b169d271f5b3772cb847e90616f69befb55` である。[主計画](../../plan.md)の B0 を Git の履歴に照合した。B0 は HEAD の祖先であり、第一親の最初の差分は計画を加えた `9506fb623` である。V10 の作業末の基準 B_WORK や正式比較の候補 C に置き換えていない。 調査中に HEAD が `4ecf30e97681169d32bcb8f0939e0b1c35167ff8` に進んだ。差分は [候補 CLI のレビュー記録](../../reviews/RV-V10.02-cli.md)だけであり、この棚卸しの入力、処理系、候補 CLI の固定票に差はない。

[07-03「Test design principles」](../../../../design/07-quality/07-03-compiler-testing.md#test-design-principles)の境界で分類した。棚卸しは B0 と HEAD の差分であり、その間に追加されて取り込み前に消えた試験の履歴までは数えない。検査の実行、製品・試験・候補 CLI の変更、Git の書き込みは行っていない。本番コードとテストの増減はともに 0 行である。

| 棚卸しの対象 | 件数と数え方 |
|---|---|
| [Rust のテスト](#audit-rust) | 差分が属性または本体にかかる現行 1,382 関数（同じパスと名前では新規または移動先 1,104、変更 278）、旧版の位置だけに残る 3 関数。計 185 ファイル。共有コード・関数外の差分 149 ファイルは別掲 |
| [ゴールデン](#audit-goldens) | 832 ケース。通常の `testdata` 822、局所二ルート 10。入力・期待等の変更 1,727 ファイルをケースに対応させた。区間の参照表や別の準備に使う 17 ファイルは別掲 |
| [交換・形式化](#audit-formal) | Lean の例を含む変更ファイル 386（`Examples` 系 196、別名 190）。交換・形式比較の読者、台帳、固定入力など 304 ファイル。後者はテストの件数ではない |

数え方は `git diff --no-renames --numstat B0 HEAD` と `git diff --no-renames --unified=0 B0 HEAD` の変更範囲を用い、現行の行数は改行数（`wc -l` と同じ）とした。Rust は `#[test]` から関数の閉じ括弧までを一件とする。表のケースやマクロが生成する件数、補助関数だけの差分で挙動が変わりうる呼び出し元はその数字に足さない。Lean では例を含むファイルの数を出し、取り込みやコメントだけの変更を新しい例として数えない。ゴールデンの件数は差分のケースだけであり、[F-FINAL](../checks.md#f-final-の準備実行合成)の全比較の母集団 1,938 入力（うちゴールデン 938）とは別である。

## どの境界に残すか

| 検査 | 主となる境界と残す理由 |
|---|---|
| 言語の受理、型・効果・上限 | 合流や変性は型検査の公開入口で見る。CLI では本文・UTF-8 主副位置・終了・公開報告・実行を開始しないことを見て、型検査の成否だけを重ねない。DSL のソースが後段でも読まれる場合、ゴールデンの検査だけが重なると分かってもファイルを消さない |
| 文書の例 | [共有実行器](../../../../../crates/benitoite/tests/doc_examples/mod.rs)の `needs_project` は `package.bnt` または入口の `dependency` を見て、`execute_now` がファイルとディレクトリを選ぶ。仕様の `spec_and_appendix_examples_are_readable` は構文・名前束縛を確認し、`numeric_spec_examples_behave_as_written`、reference と Skill の各読者は期待の出力等まで確認する。[標準ソースの doc](../../../../../crates/benitoite/tests/stdlib_doc_examples.rs)は別に実 CLI の `test --doc` に入り、本番の [抽出](../../../../../crates/benitoite/src/cli/tools/doc_examples/mod.rs)と [準備](../../../../../crates/benitoite/src/cli/tools/test_runner/docs/prepare.rs)・[実行](../../../../../crates/benitoite/src/cli/tools/test_runner/docs/execute.rs)を使う。同じ抽出規則でも文書の集合と入口が違う。入力と期待のずれを防ぐ `local_interval_warning_example_matches_the_golden_input` も、警告つき本文を通常の例の検査は読まないため残す |
| コード生成・交換・検証 | [golden_suite](../../../../../crates/benitoite/tests/golden.rs)の CLI に加え、[verify](../../../../../crates/benitoite/tests/verify.rs) は該当する `testdata` をコンパイルして命令と単一箇所の変異を検証する。[desugar_export](../../../../../crates/benitoite/tests/desugar_export.rs)、[coverage_export](../../../../../crates/benitoite/tests/coverage_export.rs) と六入口は同じ入力の別の境界である。At の実行入力を Rust の VM と交換が共有していても、VM の値と交換の添字には別の失敗がある |
| 交換の読者と期待台帳 | `exchange-manifest.json` は入力の組と版、`routing-manifest.json` は入力と比較先・除外理由の対応を固定する。`formal-fragment-rejections.json` は手書きの拒否、`formal-surface-expectations.json` は承認済みの判定・証拠の台帳であり、[formal_plan.py](../../../../../scripts/check/formal_plan.py) が結び付ける。 `test_named_exchange.py::test_whole_corpus_readers_keep_rust_rejections` は Rust で拒否した入力を読者が消さずに渡すことを確かめる。観測した結果を同じ実行の期待に使わない。corpus 21 の定数と本体の実効上限、証明書の受理・拒否と打ち切り、独立入力や VM に接続する ignored の書き出しも残す。採用する版と件数は [.09 の固定](../checks.md#最後に照合する内容)で確かめる |
| Lean の例 | Lean の規則を使って受理・拒否、境界の型・判定を確かめる。例の言明が成り立つこと、交換の読者が同じ判定を返すこと、CLI が同じ診断と終了を返すことは別の主張である。上限を理由に「拒否した」とみなさない。軽-2 は下記で扱う |

共有実行器と各入口の差分を次に示す。ファイル先頭のコメントだけが変わった入口も、共有の実行器が変われば検査対象となる。

| ファイル | 主となる名前 | 現行の行数 |
|---|---|---:|
| `tests/doc_examples/mod.rs` | `needs_project`、`check_example`、`check_documents`（文書から入口と期待を選ぶ共有コード） | 258 |
| `tests/spec_examples.rs` | `spec_and_appendix_examples_are_readable`、`numeric_spec_examples_behave_as_written`（前者は `check_local_bindings` が依存まで読めたことを確認） | 883 |
| `tests/reference_examples.rs` | `code_examples_in_the_language_reference_behave_as_written`（英語リファレンスの例） | 35 |
| `tests/skill_examples.rs` | `code_examples_in_hand_written_documents_behave_as_written`（同梱の手書き文書の例） | 135 |
| `tests/stdlib_doc_examples.rs` | `standard_doc_examples_behave_as_written`（標準ソースの公開境界・例の実行） | 236 |

## 統合候補 1 件

### 実装メソッドの局所ゴールデンと全比較用ゴールデン

- **名前・場所と実際の失敗**。 `golden_suite` の [GOLDEN_ROOTS](../../../../../crates/benitoite/tests/golden.rs) にある `tests/fixtures/method-proof-steps` の 5 ケースと、`testdata/types` の同じ 5 ケースである。単体と依存付き project の受理、型クラスの宣言への属性 E0802、二重属性 E0803、ゼロ E0201 の拒否を、版の異なる入力ではなく同じ処理系の同じ CLI で検査する。 `method_proof_steps_golden_copies_match_fixtures`（[method_proof_steps.rs](../../../../../crates/benitoite/tests/desugar_export/method_proof_steps.rs) 13–63 行、51 行）は 18 ファイルの一致と 3 診断のファイル名だけを置換した一致を確かめる。片方の写しがずれる失敗を捕まえるが、独立した受理条件を検査してはいない。
- **非テストの呼び出し元**。ゴールデンの入口が使う `cli::parse_args`・`cli::execute` と通常の読み込み・型検査は製品の [cli_main](../../../../../crates/benitoite/src/lib.rs) からも使う。複製の照合関数とルートの配列は統合テスト内にあり、非テストの呼び出し元はない。局所入力は [formal-check の統合テスト](../../../../../crates/benitoite/tests/cli_process/formal_check.rs)と [上限の書き出し](../../../../../crates/benitoite/tests/desugar_export/method_proof_steps.rs) が参照する。形式比較の鍵は `testdata/types` 側で固定されている。
- **残る強い試験**。通常ルートの 5 ケースを CLI の診断と終了の持ち主とする。 `formal_check_stops_at_rust_method_attribute_diagnostics` は終了 2・通常の `check` と同じ stderr・Lean を起動しないことを確かめる。 `method_proof_steps_exchange_preserves_the_{owning,dependency}_body` は上限の値・出どころ・所属、`method_proof_steps_export_retains_the_rust_rejection` は先頭の Rust 診断を保持し Lean 向けの本体を作らないことを確かめる。後者を CLI と重複とみなさない。
- **履歴と一緒に外せる箇所**。局所の対照は `d63056eda` で用意し、採否承認後に `c16190ea7` が全比較側へ写し、`b21894763` が同一性の試験を加えた。承認が済むまでは局所だけで試す役割があった。今は局所ルートの登録 1 行を外し、同じ CLI の実行だけを統合できる。証拠と読者が元のパスを使う間は 21 ファイルと同一性の試験を残す。本番コードやテスト用の本番 API は削れない。同一性の試験自体の削除は、根拠の実体と現行入力を一つにできる別の変更まで保留する。[登録の記録](../../k10/k10.05/results.md) [承認の鍵](../../k10/k10.05/j-k10-4.md)
- **危険と検査**。 `tests/fixtures/binding-relations` の 5 負例には局所だけの入力があるので、このルートは残す。下記の 2 フィルタで、変更後の対象が通常ルートのメソッド 4 件と trait 1 件に分かれることを確かめる。変更前はフィルタをパス全体に当てるため、`method-proof-steps` が局所ルートの trait 1 件にも一致する。期待する件数は [別機の検査](checks-to-run.md#ゴールデンの対象)に記す。エラー位置・本文を保ち、局所の `cli_process` と `desugar_export` を既定の work に含める。 `testdata` 側の入力を変えない案なので、比較の鍵、入力の指紋、承認参照が不変であることを差分で確認する。入力まで整理する案に切り替えるなら、コード生成・`verify`・`coverage_export`・六入口・固定台帳を再照合し、既存の .09 の採取へ割り当てる。

```sh
BENITOITE_GOLDEN_FILTER=method-proof-steps cargo test --locked -p benitoite --test golden golden_suite -- --nocapture
BENITOITE_GOLDEN_FILTER=trait-proof-steps cargo test --locked -p benitoite --test golden golden_suite -- --nocapture
```

## 義務ごとの主となる検査

ここで引く候補 CLI は固定票を読んだ結果であり、候補での実測を意味しない。各 DET 行の入出力・根拠は [固定票](../cli-expectations.md)の同名の行を照合し、O 行から参照した入力は再実行しない。

| 義務 | 既存テスト | 候補 CLI | 形式比較と残る範囲 |
|---|---|---|---|
| O114 | `refinement-o069-*` は F3・共変の受理と、名前、不変位置、Fail 型・効果縮小の拒否を区別。 `function_positions_follow_f3` は型検査の構造と証明の葉の対照。 `o140_higher_order_contracts` は正負の変性、`generic_type_arguments_from_dependent_function_results` は名前付き引数順の既存正例。旧段と現版の比較は [R60.05](../../r60/r60.05/results.md) | [O114](../cli-expectations.md#o114) の改名、等価な制約・引数順、枝順の三つは拒否理由を維持。受理拡大は O140、型が確定する `try/mapError` と注釈の対照は DET-L23 で参照 | 受理した入力は型と表層の受理、拒否は先頭診断と除外理由を保つ。 `ValueBindingAcceptanceExamples`・`ValueCallEntryExamples` と [named reader の契約拒否](../../../../../formal/tests/test_named_exchange.py)を引く。変換後も受理する依存 callback の組合せは追加候補 A1 |
| O167 | `o167_inference_restrictions_and_their_contrasts` と `o144_logic_measure_and_target_membership`、比較連鎖・区間略記のゴールデン、明示検査の評価回数、Property の生成・縮小を主とする | [O167](../cli-expectations.md#o167)・DET-L01〜L31。L09 は E0474 と実行開始なし、L22 は構文の拒否。L25 の明示検査と L26 の生成・縮小は実行。L28 は未確認 | Lean の sort・WF・導出・表層を [R10b.37 の細則別の記録](../../r10b/r10b.37/results.md)に対応させる。入出力の型や証明済み検査の消去は .09 の構造・意味の照合で確認し、CLI が成功しただけで消去済みとしない。L24 は名前の拒否を固定済み。効果との組合せは A2 |
| O168 | `scoped_calls`、`declarations::external_cannot_return_path_bases_or_path_in`、`cli_process` の非 UTF-8・設定・警告・起点、外部値のゴールデンが主 | [O168](../cli-expectations.md#o168)・DET-R01〜R26。受理、静的拒否、実行時の明示 Error、通常警告と昇格を別に見る。入口・設定は O162〜166 等と共有 | 被覆・所属・起点は Scope/At の入口比較。不透明な外部値は [ExternalLeafSelection](../../../../../formal/Benitoite/Release/Refinement/ExternalLeafSelection.lean) の負の言明と、正規外部応答・外部署名・交換準備の正負を照合する。CLI の構文・引数・警告と終了状態は Lean の比較で代替しない。交換の読者が内部構成子のパターンを外部値に適用しないことは A3 |

### 追加候補 3 件と作成時の関門

| 候補と持ち主 | 1 観測可能な契約 | 2 現実的な退行 | 3 既存の検査では足りない理由 | 4 差し込み口 |
|---|---|---|---|---|
| A1 O114、[refinement_domains.rs](../../../../../crates/benitoite/tests/refinement_domains.rs) の `o140_higher_order_contracts` に正の対照を一組 | 引数 `a` に依存する後続引数 `b` を持つ callback を渡す。期待側を `v > a`、実装側を `a < v` とし、具象値が条件を満たす場合に `b: 2, a: 1` と宣言順の呼び出しをともに受理する。値・評価順の等価性までは主張しない | 名前付き引数の記述順を依存関係の順として扱う、または同じ述語を記法の向きで異なる契約にする変更が、妥当な callback を拒否する | 固定の `equivalent-constraints` は後続引数の条件が異なり E0474 で拒否する。拒否の対照は、妥当な組合せまで拒絶する退行を捕まえない。既存の順序正例は関数の戻り値への外側の束縛の代入等であり、この callback の期待型との照合を同時には要求しない。追加前に同じ行がないことを再確認する | `run_rows` から既存の型検査入口に渡す。候補 CLI に同じ行を足さない |
| A2 O167 / DET-L24、Rust の型検査表に不可能な枝の効果を一組 | 同じ数の比較とその否定で到達しない枝に、型の整った `Console.writeLine` を置く。宣言に必要な効果がない入力を効果の診断で断り、宣言を足した対照ではその診断を出さない。別の構文・名前・網羅性の診断で代用しない | 区間または分岐の事実による枝の省略を効果検査にも流用して、必要な効果の宣言がない入力を通す変更 | DET-L24 の `unreachable-name` は E0301 を見る。名前検査は効果検査と別であり、名前が解決済みの枝を検査から落とす誤りは捕まえない。網羅性の到達不能を確かめる例も効果の契約は要求しない | `o138_branch_and_short_circuit_facts` と同じ入口に追加。効果診断の符号と位置は仕様・既存の診断分類から先に決め、別機で確かめる。CLI の同じ実行は追加しない |
| A3 O168 / DET-R15、`FormatExamples.lean` の `ExternalEntryCheck` の実読者に負の対照一組 | 有効な外部宣言・関数・型 ID を持つ正例を読めることを前提に、本体だけを内部 data の構成子によるパターン照合に変え、外部型の値への適用を型検査で拒否する。未知 ID、JSON の形の誤り、対象外、unknown はこの拒否の代用にしない | 交換から型検査へ渡す途中で不透明な型を内部 data として扱ったり、実入口がパターンの型検査を省いたりして、仕様上の拒否を失う | CLI の `pattern` は Rust が E0401 で止まり、読者には渡らない。Lean の負の言明は規則を守るが実読者は呼ばない。既存の [FormatExamples](../../../../../formal/Benitoite/Exchange/FormatExamples.lean) の不正 ID や外部 ABI の負例は準備・別位置の契約である。同じ有効な側表を用いて本体の位置だけを変える実例がすでにあれば追加せず参照する | 既存の `prepare` と `CheckAccept.checkProgramAccepted`、既存の独立入力の表だけを使う。Lean の規則・定理・読者の API を追加しない |

いずれも提案である。退行の修正と同時に採る場合、意図した誤判定を修正前に観測する。既存の契約を固定するだけの例では、検査が別の理由で通らないよう、正負の対照で判定箇所まで確かめる。上の候補に未観測の符号・位置を固定値として書き込んでいない。

### O118 コメントと期待の参照

作業 ID は検索の起点に使い、製品のコメント・期待の意味は現行の規則または内容を示す名前へ結び付ける。[D10 の取り込み記録](../../d10/en/batches/merge.md)で見出し参照の移行結果を確認した。例えば型検査は 02-05「Branch and matching facts」、証明歩数は 01-12「Refinement coefficients and primitive-operation accounting」、拒否や版付きの照合は 07-04「Connecting to full comparison including interval analysis」「Exchange format versions」を使う。 `refinement-o069-*` のような既存の入力名は形式比較の鍵や参照先にもなる。説明に作業 ID を使わず意味を併記し、文字列置換で鍵を改名しない。置換するコメント・期待が見つかったときだけ、別変更で直す。

二台帳の現在の行数は手書き拒否 32、表層の独立期待 524 である。作業単位、O、DET の表記を手がかりに構造を読んだところ、表層台帳で該当した 442 個は `approval.reviewer` の来歴であった。この検索では判定理由の欄に該当を見つけていない。来歴は残し、見出し照合や文字検索だけで O118 全体を閉じない。

診断位置が動く変更では [D10 区分 B の手順](../../d10/en/batches/B-category.md#k10-の取り込み時に台帳の位置を揃える)で、変更前後の入力の完全 ID と台帳の版を指定し、`relocate_fixture_offsets.py` の別出力から主副位置の指す UTF-8 バイト列を照合する。上書き前後の鍵・Rust/Lean 判定・符号・理由・承認を比較し、指す範囲と該当証拠のバイト数・SHA-256 の差だけを更新する。独立起草の `unexplained` を空にし、承認済みの別行も保つ。候補の観測から期待を書き直さない。 .06 で読者、.08 で実 CLI、.09 で C16 と E0519 の主位置と交換の `cover.key.surfacePreorder` の結合を確認する。見出しを変える場合の局所検査は `python3 -B scripts/check/check_headings.py --include-lean` とする。

## Lean の拒否例（軽-2）

[レビュー](../../reviews/RV-K10-fix2-lean.md#軽-2-分岐の事实のない戻り値の拒否の確かめが打ち切りでも通る)が指摘したのは [BodyProofStepsExamples.lean](../../../../../formal/Benitoite/Exchange/BodyProofStepsExamples.lean) の `checkBindingUserRelation` 658–674 行である。分岐事実なしの戻り値と括弧つきの同じ戻り値を、`blockFixture` の上限 100,000 で `strict`（`CheckAccept.checkProgramAccepted`）に渡す。入力に合う応答を集めた後も、今の assertion は `.rejected` と `.unknown` のどちらでも成功する。 `proofFailure` が照合する `fn:0` の位置と理由を含めて二例の実際の終端を採り、正の対照は、分岐事実ありで同じ戻り値を受理する既存の例を用いる。

別機の隔離した作業ディレクトリで、元のファイルは変えずに観測用の写しだけを作る。候補と同じ既存のビルド成果物が前提である。独立に `lake build` を済ませてあるかを確認し、ない場合は準備のビルドとして計時する。下は Linux の GNU `time` を使う例である。`-M` は監査版の `formal/lakefile.toml` の 12,288 MiB を示す。別機の固定済み設定が異なるなら、既定ビルドと単独ファイルの両方でその機械の実効値を揃える。時間計測のログをパイプで受けず、終了を本体の終了として記録する。

```sh
audit_out=$(mktemp -d)
lean_mem=12288
probe=formal/V1002BodyProofStepsProbe.lean
test ! -e "$probe" || exit 1
python3 -B - "$probe" <<'PY'
from pathlib import Path
import sys

src = Path("formal/Benitoite/Exchange/BodyProofStepsExamples.lean")
text = src.read_text(encoding="utf-8")
needle = '    let verdict := strict p answers\n    require s!"分岐の事実のない戻り値'
assert text.count(needle) == 1
probe = '    IO.println s!"no-branch return{suffix}, path={reprStr path}: {reprStr verdict}"\n'
Path(sys.argv[1]).write_text(text.replace(
    needle, needle.replace('\n', '\n' + probe, 1)), encoding="utf-8")
PY
(cd formal && /usr/bin/time -v -o "$audit_out/body.time" \
  lake env lean -M "$lean_mem" V1002BodyProofStepsProbe.lean) >"$audit_out/body.log" 2>&1
body_exit=$?
printf '%s\n' "$body_exit" >"$audit_out/body.exit"
rm "$probe"
```

両例が同じ位置の意図した `.rejected` なら、元の期待を拒否だけに絞る。片方でも `.unknown` なら、ログから停止した対象を特定する。100,000 を保って狭い正負の入力で拒否を観測できる案を示し、理由とともに取りまとめに諮る。拒否できない例を単に削除せず、Lean の規則・定理・上限は変えない。

変更後は既定ターゲットのビルドを作業末に一度だけ、次いで公理監査を一度行う。 `formal_build` は .09 の全比較ではない。GNU `time -v` の最大常駐量は KiB で記録し、複数プロセスの同時使用量の合計とはしない。macOS で測る場合は採用した計測器とその原単位を残す。ビルド・監査・awk の終了を別に記録し、成功ログで `sorry` がなく、監査が `propext`・`Classical.choice`・`Quot.sound` 以外を許していないことを確かめる。

```sh
bash scripts/check.sh --level work --base "$B_WORK" --only formal_build --dry-run
/usr/bin/time -v -o "$audit_out/build.time" \
  bash scripts/check.sh --level work --base "$B_WORK" --only formal_build >"$audit_out/build.log" 2>&1
printf '%s\n' "$?" >"$audit_out/build.exit"
(cd formal && BENITOITE_TYPE_AUDIT_AXIOMS_ONLY=1 /usr/bin/time -v -o "$audit_out/axioms.time" \
  lake env lean -M "$lean_mem" tests/refinement_type_audit.lean) >"$audit_out/axioms.log" 2>&1
printf '%s\n' "$?" >"$audit_out/axioms.exit"
awk -f scripts/check/formal_axioms.awk "$audit_out/axioms.log"
printf '%s\n' "$?" >"$audit_out/axioms-filter.exit"
```

## 組込み向けの Cargo 構成と DET-L28

[マニフェスト](../../../../../crates/benitoite/Cargo.toml)に、標準モジュールや外部部品を省く利用者向けの機能はない。既定は `gc-mark-sweep` だけであり、これを指定しない構成は [heap/mod.rs](../../../../../crates/benitoite/src/runtime/heap/mod.rs) でコンパイルエラーになる。既定機能を外した上で `gc-mark-sweep` を戻す場合も、言語のモジュールは減らない。

| マニフェストの機能 | 範囲 |
|---|---|
| `gc-mark-sweep`、`gc-stress`、`heap-verify`、`heap-per-object`、`alloc-stats` | 回収の実装・強制、ヒープ検証・割当て、割当て計測。モジュールを選ばない |
| `formal-exchange` | `serde_json/arbitrary_precision` と形式比較の入口・必須機能付き example。モジュールを選ばない |
| `bundled-licenses` | ライセンスの埋め込み。モジュールを選ばない |

依存の方向は次のとおりである。 `pipeline` は [prelude::STDLIB](../../../../../crates/benitoite/src/prelude/mod.rs) をモジュール読み込みへ渡す。表には Hash、Network.Http、String、Scope などが同じ配列にあり、機能で除く条件がない。型検査の [refine_lower.rs](../../../../../crates/benitoite/src/typeck/refine_lower.rs) の `measure_of` は解決済みの標準の束縛を `measure_name` の許可表に照合する。任意の関数が測度とならないことは検査できるが、モジュールを構成から外す検査ではない。

- **外部 WASM**。 `pipeline` の静的検査は [external::check](../../../../../crates/benitoite/src/external/check.rs) に進み、ここが Wasmtime を直接使う。VM の [状態と dispatch](../../../../../crates/benitoite/src/vm/dispatch.rs) は `ExternalRuntime` と `external::call` に依存し、[外部の実行](../../../../../crates/benitoite/src/external/runtime.rs) が Wasmtime を使う。 `wasmtime`・`wasm-encoder`・`wasmparser` はクレートの常時依存である。型検査の `typeck/external.rs` が使う型の展開と、WASM の実行は別の責務であるが、現状で片方の依存を Cargo の機能で外すことはできない。
- **ネットワークと暗号**。 [組込みの宣言表](../../../../../crates/benitoite/src/builtins/funcs/mod.rs) は Hash と HTTP の本体を登録する。HTTP のクライアントは [http_client](../../../../../crates/benitoite/src/builtins/funcs/http_client.rs) で ureq・Rustls を、サーバ側の [runtime/io/http](../../../../../crates/benitoite/src/runtime/io/http.rs) はソケット側の mio 等を使う。 [hash](../../../../../crates/benitoite/src/builtins/funcs/hash.rs) が使う SHA-256 は [modules/hash](../../../../../crates/benitoite/src/modules/hash.rs) のハッシュや外部部品にも依存元がある。Hash の公開モジュールだけを省いても、クレートの sha2 依存を除いたことにはならない。これらは `optional` の依存ではない。

別機でマニフェストの解釈と実際の通常依存を照合するときは、次の読み取りを行う。候補と同じ lock と Rust/Cargo で、既定と `gc-mark-sweep` だけを明示した構成の Wasmtime・通信・sha2 の親辺を比べる。依存がキャッシュにない場合は未確認とし、結果を推測しない。

```sh
cargo metadata --offline --locked --format-version 1 --no-deps
cargo tree --offline --locked -p benitoite -e normal
cargo tree --offline --locked -p benitoite -e normal --no-default-features --features gc-mark-sweep
```

DET-L28 / O081 は [固定票](../cli-expectations.md#det-l28)どおり**未確認**である。現版に除外構成がないため入力・引数・期待符号を固定せず、.08 の実行数・成功数にも入れない。許可表の外の関数を E0469 で断る試験は別の対照である。将来、測度を持つ標準モジュールを実際に除外できる構成ができた場合は、同じモジュールの普通の呼び出しと型内の測度（例として `String.byteLength`）を別の入力にする。含む構成で受理、除く構成で `check --report=json` が静的に失敗し、対象の import・関数・測度の位置とその符号を仕様・実装から固定する。別の入口失敗や実行時の欠落を拒否の証拠にしない。32 ビットの実行照合は扱わない。

## 別機で必要になる検査と所要

以下は提案の採否を決めた後の割り当てである。作業末は変更した境界を含む集合を一回だけ実行する。A1/A2 の局所確認は `cargo test --locked -p benitoite --test refinement_domains o140_higher_order_contracts` と `cargo test --locked -p benitoite --test refinement_domains o138_branch_and_short_circuit_facts` のうち採用した方に絞る。A3 の途中の確認は `(cd formal && lake env lean -M "$lean_mem" Benitoite/Exchange/FormatExamples.lean)` とし、上と同じ方法で終了と最大常駐量を記録する。A1/A2 の作業末には、同じ引数の dry-run の後、`scripts/check.sh --level work --base "$B_WORK" --test refinement_domains` に、統合候補なら `--test golden --test cli_process --test desugar_export` を加える。既定 lib 全件、選んだ統合テスト、既定 clippy、fmt、規約・Skill・仕様印を確認する。追加した統合テストは `scripts/check.sh --level work --base "$B_WORK" --only stress_local --test refinement_domains` で強制回収とヒープ検証の構成も一回確認する。別の局所 Rust テストを追加するときだけ lib を `cargo test --locked -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify,gc-stress <フィルタ>` で絞る。Lean だけを変えた場合に Rust の全 lib を足さない。

| 残る手順 | 検査・受け入れ | 見込み |
|---|---|---|
| 局所の対照 | 統合の前後の対象と期待、採った追加候補の正負、Lean の上限 100,000 の終端、Cargo の依存方向 | キャッシュ付きの旧局所については [K10.12](../../k10/k10.12/results.md) にゴールデン本体 0.28 秒の実績。別機でのビルド待ち、Lean の単独例の今回の時間は不明 |
| .02 の作業末 | 採った変更の既定 Rust 検査と追加分の強制回収、既定の Lean ビルドと三公理の監査 | 冷えたビルドは不明。[V10 の検査表](../checks.md#四水準の割り当て)の別機での D10 部分実績は Rust 893 秒、Lean・方針 2,806 秒 |
| 候補への反映・受け入れ | 影響する固定期待だけ独立レビューし、既存の .07 回帰、.08 実 CLI、.09 正式比較と独立再読、.10 受け入れを引用する。統合だけで入力が不変なら新しい全比較を追加しない | .07 の外側は計画の仮置き 1〜2 時間。.08/.09 は既存計画に従う。レビュー・受け入れの待ちは不明 |


<a id="audit-rust"></a>

## 付録 A　Rust の差分

ファイルの節に持ち主の境界とファイル全体の差分を示す。関数の行数は属性の開始から閉じ括弧までで、空行を含む。同じパスと名前の旧関数がない行は「追加・移動先」とした。ignored の試験も数えた。「観測の索引」は関数名と本体の診断符号・観測対象を引くためのもので、全アサーションを言い換えたものではない。

### src/builtins/funcs/file/resource_tests.rs

[crates/benitoite/src/builtins/funcs/file/resource_tests.rs](../../../../../crates/benitoite/src/builtins/funcs/file/resource_tests.rs)。ランタイム・VM・標準／外部操作。1470 行（+265/−6）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `resource_trace_file_reader` | 1214–1330 | 117 | 追加・移動先 | 報告・交換出力／reader |
| `resource_trace_file_writer` | 1364–1470 | 107 | 追加・移動先 | 報告・交換出力／ioError |

### src/builtins/funcs/float.rs

[crates/benitoite/src/builtins/funcs/float.rs](../../../../../crates/benitoite/src/builtins/funcs/float.rs)。ランタイム・VM・標準／外部操作。217 行（+110/−3）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `classification_follows_ieee_class` | 180–216 | 37 | 追加・移動先 | 関数名と本体を参照 |

### src/builtins/funcs/float32.rs

[crates/benitoite/src/builtins/funcs/float32.rs](../../../../../crates/benitoite/src/builtins/funcs/float32.rs)。ランタイム・VM・標準／外部操作。231 行（+99/−2）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `classification_follows_ieee_class` | 194–230 | 37 | 追加・移動先 | 関数名と本体を参照 |

### src/builtins/funcs/json.rs

[crates/benitoite/src/builtins/funcs/json.rs](../../../../../crates/benitoite/src/builtins/funcs/json.rs)。ランタイム・VM・標準／外部操作。861 行（+3/−3）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `special_number_key_remains_an_object` | 658–683 | 26 | 変更 | 報告・交換出力 |

### src/builtins/funcs/list.rs

[crates/benitoite/src/builtins/funcs/list.rs](../../../../../crates/benitoite/src/builtins/funcs/list.rs)。ランタイム・VM・標準／外部操作。356 行（+72/−1）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `front_getters_match_lean_reply` | 307–355 | 49 | 追加・移動先 | 効果・範囲 |

### src/builtins/funcs/map.rs

[crates/benitoite/src/builtins/funcs/map.rs](../../../../../crates/benitoite/src/builtins/funcs/map.rs)。ランタイム・VM・標準／外部操作。556 行（+108/−6）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `replace_values_keeps_keys_and_order` | 107–169 | 63 | 追加・移動先 | 型・署名 |

### src/builtins/funcs/process/tests.rs

[crates/benitoite/src/builtins/funcs/process/tests.rs](../../../../../crates/benitoite/src/builtins/funcs/process/tests.rs)。ランタイム・VM・標準／外部操作。336 行（+136/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `environment_variable_validates_names_and_preserves_values` | 94–155 | 62 | 変更 | 型・署名 |
| `directories_use_run_input_and_reject_invalid_utf8` | 159–230 | 72 | 変更 | 型・署名 |
| `path_bases_returns_the_fixed_env` | 233–336 | 104 | 追加・移動先 | 型・署名 |

### src/builtins/funcs/refinement.rs

[crates/benitoite/src/builtins/funcs/refinement.rs](../../../../../crates/benitoite/src/builtins/funcs/refinement.rs)。ランタイム・VM・標準／外部操作。199 行（+199/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `result_matches_delta_and_unevaluable_is_error` | 104–144 | 41 | 追加・移動先 | 関数名と本体を参照 |
| `inconsistent_plan_or_environment_stops` | 146–198 | 53 | 追加・移動先 | 関数名と本体を参照 |

### src/builtins/funcs/samples.rs

[crates/benitoite/src/builtins/funcs/samples.rs](../../../../../crates/benitoite/src/builtins/funcs/samples.rs)。ランタイム・VM・標準／外部操作。598 行（+48/−8）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `declarations_and_wrappers_reject_argument_mismatches` | 358–420 | 63 | 変更 | 型・署名／Sample.absolute, Sample.repeat, Sample.readText |
| `read_text_body_and_wrapper_complete_files_and_failures` | 422–482 | 61 | 変更 | 型・署名 |
| `synchronous_worker_rejects_lending_before_running_the_job` | 517–548 | 32 | 変更 | 型・署名／判定・証明・上限 |
| `worker_completion_receives_call_site_and_arguments` | 566–597 | 32 | 変更 | 型・署名 |

### src/builtins/funcs/scope.rs

[crates/benitoite/src/builtins/funcs/scope.rs](../../../../../crates/benitoite/src/builtins/funcs/scope.rs)。ランタイム・VM・標準／外部操作。381 行（+207/−3）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `path_and_host_matches_follow_lean_run` | 230–278 | 49 | 追加・移動先 | 関数名と本体を参照 |
| `widen_path_in_accepts_same_base_and_top` | 282–380 | 99 | 追加・移動先 | 判定・証明・上限／same base, different base, narrow destination |

### src/builtins/funcs/scope/at.rs

[crates/benitoite/src/builtins/funcs/scope/at.rs](../../../../../crates/benitoite/src/builtins/funcs/scope/at.rs)。ランタイム・VM・標準／外部操作。1128 行（+1128/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `check_at_follows_lean_order` | 542–813 | 272 | 追加・移動先 | pattern_before_target, a/../b, target_before_resolution |
| `public_tree_follows_lean_detail_public_tree` | 815–1127 | 313 | 追加・移動先 | 型・署名 |

### src/builtins/funcs/string.rs

[crates/benitoite/src/builtins/funcs/string.rs](../../../../../crates/benitoite/src/builtins/funcs/string.rs)。ランタイム・VM・標準／外部操作。625 行（+48/−5）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `characters_in_follows_lean_run` | 418–448 | 31 | 追加・移動先 | 関数名と本体を参照 |

### src/builtins/table.rs

[crates/benitoite/src/builtins/table.rs](../../../../../crates/benitoite/src/builtins/table.rs)。ランタイム・VM・標準／外部操作。2013 行（+516/−29）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `precise_scheme_bases_match_declarations` | 1307–1350 | 44 | 追加・移動先 | 受理・診断／main.bnt |
| `scope_error_tags_match_declaration_order` | 1353–1483 | 131 | 追加・移動先 | 受理・診断／scope-tags.bnt, Scope.ScopeError.InvalidPattern, Scope.ScopeError.InvalidTarget |
| `range_positioned_builtins_are_inventoried` | 1530–1569 | 40 | 追加・移動先 | 型・署名／Benitoite.IO.File.readTextIn, Benitoite.IO.File.readBytesIn, Benitoite.IO.File.writeTextIn |
| `range_positioned_builtins_have_no_type_arguments` | 1571–1580 | 10 | 追加・移動先 | 関数名と本体を参照 |
| `table_names_parts_capabilities_and_schemes_are_consistent` | 1582–1696 | 115 | 変更 | 型・署名／効果・範囲／value, align, alternate |

### src/bytecode/asm.rs

[crates/benitoite/src/bytecode/asm.rs](../../../../../crates/benitoite/src/bytecode/asm.rs)。中間表現・コード生成・検証。629 行（+17/−2）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `assembly_resolves_tables_labels_and_liveness_for_every_prototype` | 452–578 | 127 | 変更 | 関数名と本体を参照 |

### src/bytecode/codegen/tests.rs

[crates/benitoite/src/bytecode/codegen/tests.rs](../../../../../crates/benitoite/src/bytecode/codegen/tests.rs)。中間表現・コード生成・検証。1590 行（+202/−9）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `corpus_prototype_entries_use_only_parameters` | 55–190 | 136 | 変更 | 型・署名／核・命令／報告・交換出力／all stdlib |
| `nested_prototype_limits_are_reported_once_per_definition` | 1039–1116 | 78 | 変更 | 型・署名 |
| `builtin_references_keep_each_accepted_range_and_verify_its_shape` | 1368–1414 | 47 | 変更 | 型・署名／核・命令 |
| `open_topfn_range_from_body_reaches_codegen` | 1417–1431 | 15 | 追加・移動先 | 型・署名 |
| `open_method_and_operation_ranges_reach_codegen` | 1434–1461 | 28 | 追加・移動先 | 型・署名／効果・範囲 |
| `open_range_from_body_reaches_codegen` | 1464–1479 | 16 | 追加・移動先 | 関数名と本体を参照 |
| `narrowed_unreachable_branches_stop` | 1485–1561 | 77 | 追加・移動先 | 型・署名 |
| `io_builtin_without_operation_is_listed` | 1564–1590 | 27 | 追加・移動先 | 核・命令 |

### src/bytecode/liveness.rs

[crates/benitoite/src/bytecode/liveness.rs](../../../../../crates/benitoite/src/bytecode/liveness.rs)。中間表現・コード生成・検証。1573 行（+49/−6）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `hidden_values_are_read_by_builtin_calls` | 715–740 | 26 | 追加・移動先 | 核・命令 |
| `all_opcodes_obey_register_operand_contracts` | 847–999 | 153 | 変更 | 核・命令 |
| `waiting_arguments_survive_until_the_next_instruction` | 1196–1267 | 72 | 変更 | 核・命令 |
| `random_prototypes_agree_with_path_and_register_state_exploration` | 1416–1572 | 157 | 変更 | 核・命令 |

### src/bytecode/verify.rs

[crates/benitoite/src/bytecode/verify.rs](../../../../../crates/benitoite/src/bytecode/verify.rs)。中間表現・コード生成・検証。1228 行（+89/−6）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `range_value_index_is_checked` | 675–701 | 27 | 追加・移動先 | 効果・範囲 |

### src/cli/check_report.rs

[crates/benitoite/src/cli/check_report.rs](../../../../../crates/benitoite/src/cli/check_report.rs)。CLI・診断・終了。864 行（+558/−34）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `proof_steps_names_each_measure_and_uses_its_total_and_maximum` | 824–863 | 40 | 追加・移動先 | 関数名と本体を参照 |

### src/cli/mod.rs

[crates/benitoite/src/cli/mod.rs](../../../../../crates/benitoite/src/cli/mod.rs)。CLI・診断・終了。3484 行（+1545/−134）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `run_preflight_matches_checked_limits_and_fixed_bases` | 1510–1736 | 227 | 追加・移動先 | E0512, R0302, W0406／効果・範囲／出力・終了／判定・証明・上限／報告・交換出力／main.bnt, package.bnt, --diagnostics=json |
| `run_preflight_option_scope_and_passthrough` | 1740–1777 | 38 | 追加・移動先 | 判定・証明・上限／報告・交換出力／--preflight, check, --report=json |
| `wasm_options_accept_units_and_reject_invalid_ranges` | 1781–1880 | 100 | 変更 | --wasm-stats, a.bnt, --wasm-memory=0 |
| `limits_and_bases_reach_run_test_and_doc` | 1898–2129 | 232 | 追加・移動先 | R0901, R0904, R0905／報告・交換出力／main.bnt, max-call-stack, maxCallStack |
| `test_preflight_distinguishes_request_root_and_doc_location` | 2133–2400 | 268 | 追加・移動先 | E0512, R0302／効果・範囲／判定・証明・上限／報告・交換出力／project/nested/First.bnt, explicit/nested/Later.bnt, project/package.bnt |
| `wasm_limits_and_stats_reach_run_and_test` | 2405–2662 | 258 | 変更 | R0904, R0905／出力・終了／報告・交換出力／post-return, utf16 |
| `parse_commands_sizes_options_and_passthrough` | 2664–2739 | 76 | 変更 | 効果・範囲／a.bnt, --allow-effects, State |
| `proof_steps_option_has_same_grammar_in_run_check_test` | 2741–2811 | 71 | 追加・移動先 | 判定・証明・上限／invalid value `` for `--proof-steps`, option `--proof-steps` may only be specified once, invalid value `0` for `--proof-steps` |
| `registrations_distinguish_unset_empty_and_patterns` | 2813–2995 | 183 | 追加・移動先 | 型・署名／--work=/not-created/work, --tmp=~, --secrets=/not-created/data |
| `usage_errors_have_two_lines_and_exit_two` | 2997–3058 | 62 | 変更 | 判定・証明・上限／--max-call-stack=1MiB, --max-call-stack=2MiB, a.bnt |
| `licenses_in_development_build_say_list_is_not_bundled` | 3062–3076 | 15 | 変更 | 関数名と本体を参照 |
| `registered_run_input_preserves_entry_root_and_script_directory` | 3080–3182 | 103 | 追加・移動先 | R0302／main.bnt, bad.bnt |
| `prelude_source_errors_are_internal_and_user_errors_are_check_failures` | 3355–3427 | 73 | 変更 | E0301／受理・診断／判定・証明・上限 |

### src/cli/tools/args/tests.rs

[crates/benitoite/src/cli/tools/args/tests.rs](../../../../../crates/benitoite/src/cli/tools/args/tests.rs)。CLI・診断・終了。195 行（+12/−3）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `path_arguments_accept_check_and_reject_usage_errors` | 50–133 | 84 | 変更 | 効果・範囲／判定・証明・上限／報告・交換出力／--wasm-memory=64MiB, --wasm-fuel=1, --wasm-transfer=256MiB |

### src/cli/tools/formatter/tests.rs

[crates/benitoite/src/cli/tools/formatter/tests.rs](../../../../../crates/benitoite/src/cli/tools/formatter/tests.rs)。フォーマッタ。722 行（+133/−9）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `refined_types_keep_the_brackets_and_the_binder` | 95–103 | 9 | 追加・移動先 | 型・署名／refined named type, list element and function type |
| `implementation_method_proof_steps_follow_the_method_indent` | 105–132 | 28 | 追加・移動先 | 判定・証明・上限 |
| `new_syntax_forms_keep_the_ast` | 168–212 | 45 | 追加・移動先 | 判定・証明・上限／refinement-single-line, refinement-multi-line, value-parameters |
| `normalizes_blank_lines` | 307–370 | 64 | 変更 | extensible keeps empty parentheses, between declarations, imports and constants keep at most one |
| `moves_multiline_strings_with_their_opening_line` | 400–473 | 74 | 変更 | 関数名と本体を参照 |

### src/cli/tools/formatter/verify/tests.rs

[crates/benitoite/src/cli/tools/formatter/verify/tests.rs](../../../../../crates/benitoite/src/cli/tools/formatter/verify/tests.rs)。フォーマッタ。215 行（+2/−2）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `rejects_changed_lambda_boundaries` | 80–104 | 25 | 変更 | 関数名と本体を参照 |

### src/cli/tools/skill/generate.rs

[crates/benitoite/src/cli/tools/skill/generate.rs](../../../../../crates/benitoite/src/cli/tools/skill/generate.rs)。CLI・診断・終了。657 行（+14/−11）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `grammar_heading_without_block_is_an_error` | 640–645 | 6 | 変更 | 関数名と本体を参照 |
| `comments_and_lines_left_empty_are_removed` | 647–656 | 10 | 変更 | 関数名と本体を参照 |

### src/cli/tools/test_runner/report/tests.rs

[crates/benitoite/src/cli/tools/test_runner/report/tests.rs](../../../../../crates/benitoite/src/cli/tools/test_runner/report/tests.rs)。CLI・診断・終了。291 行（+4/−4）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `assert_details_put_release_notes_before_the_tail_note` | 53–108 | 56 | 変更 | 出力・終了 |

### src/diag/mod.rs

[crates/benitoite/src/diag/mod.rs](../../../../../crates/benitoite/src/diag/mod.rs)。CLI・診断・終了。431 行（+142/−10）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `scope_diagnostic_template_keys_are_in_the_tables` | 328–397 | 70 | 追加・移動先 | E0519, W0405, W0406／判定・証明・上限／pattern, bases, outside |
| `scope_late_note_keys_are_in_the_table` | 401–430 | 30 | 追加・移動先 | E0519 |

### src/diag/render/help_tests.rs

[crates/benitoite/src/diag/render/help_tests.rs](../../../../../crates/benitoite/src/diag/render/help_tests.rs)。CLI・診断・終了。762 行（+13/−2）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `syntax_repairs_remove_the_original_code_when_reparsed` | 152–284 | 133 | 変更 | E0106, E0113, E0121, E0124, E0201, E0202, E0206, E0207, E0210, E0211 ほか／型・署名 |
| `qualified_keyword_repairs_rename_the_module_and_member` | 699–762 | 64 | 変更 | E0216／受理・診断／Int.mod(a: 5, b: 2), Integer.floorModulo(a: 5, b: 2), renamed |

### src/diag/render/tests.rs

[crates/benitoite/src/diag/render/tests.rs](../../../../../crates/benitoite/src/diag/render/tests.rs)。CLI・診断・終了。748 行（+5/−1）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `positionless_runtime_error_text_shows_only_its_note` | 178–204 | 27 | 変更 | R0201 |
| `internal_reports_have_no_code_and_put_backtrace_last_in_json` | 518–543 | 26 | 変更 | 関数名と本体を参照 |

### src/external/check.rs

[crates/benitoite/src/external/check.rs](../../../../../crates/benitoite/src/external/check.rs)。ランタイム・VM・標準／外部操作。1040 行（+205/−5）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `result_check_plan_keeps_nested_layers` | 908–1009 | 102 | 追加・移動先 | 型・署名／outer, v: Integer, Integer{x \| 0 < x} |
| `data_field_only_refinement_reaches_spec` | 1011–1039 | 29 | 追加・移動先 | 関数名と本体を参照 |

### src/external/runtime.rs

[crates/benitoite/src/external/runtime.rs](../../../../../crates/benitoite/src/external/runtime.rs)。ランタイム・VM・標準／外部操作。2675 行（+85/−36）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `failures_and_fresh_instances` | 1455–1584 | 130 | 変更 | memory, stack |

### src/external/tests.rs

[crates/benitoite/src/external/tests.rs](../../../../../crates/benitoite/src/external/tests.rs)。ランタイム・VM・標準／外部操作。3079 行（+437/−51）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `component_and_signature_errors` | 43–187 | 145 | 変更 | E0815, E1004, E1006, E1007, E1009／受理・診断／a: Integer, b: Integer, Integer, bnt:test/api@1.2.0#add |
| `dynamic_flags_transfer_budgets_count_selected_names_in_both_directions` | 712–790 | 79 | 変更 | 受理・診断／型・署名／核・命令 |
| `paths_are_exact_and_stay_under_their_root` | 1520–1577 | 58 | 変更 | E1001, E1002, E1003／受理・診断／{path}: {:?} |
| `directories_lost_after_loading_are_component_read_errors` | 1580–1690 | 111 | 変更 | E1001／受理・診断／型・署名／main.bnt, deps/lib/package.bnt |
| `one_component_read_serves_multiple_declarations` | 1692–1752 | 61 | 変更 | 受理・診断 |
| `module_roots_and_package_wasm_boundaries` | 1754–1865 | 112 | 変更 | E1003／受理・診断／Lib/Nested.bnt, package.bnt, {path}: {:?} |
| `named_external_calls_keep_positions_independent_of_wit_names` | 2410–2479 | 70 | 変更 | E0451／型・署名／出力・終了 |
| `refinement_is_checked_on_every_route` | 2754–2913 | 160 | 追加・移動先 | 受理・診断／型・署名／核・命令／a: Integer, b: Integer, c: Integer, d: Integer, a: -2, b: 1, c: 0, d: 0 |
| `result_checks_stop_on_unevaluable_predicates_and_invalid_plans` | 2932–3040 | 109 | 追加・移動先 | 受理・診断／型・署名／判定・証明・上限／accepted, unevaluable, hidden |
| `unit_result_refinements_are_checked_without_wit_payload` | 3042–3079 | 38 | 追加・移動先 | 関数名と本体を参照 |

### src/ir/check.rs

[crates/benitoite/src/ir/check.rs](../../../../../crates/benitoite/src/ir/check.rs)。中間表現・コード生成・検証。5306 行（+840/−53）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `clause_range_variables_outside_their_binding_count_are_rejected` | 3093–3119 | 27 | 追加・移動先 | 効果・範囲／main.bnt |
| `clause_range_atom_in_computation_effect_outside_the_clause_is_rejected` | 3123–3163 | 41 | 追加・移動先 | 型・署名／効果・範囲／main.bnt |
| `operation_application_uses_its_declaration` | 3200–3225 | 26 | 変更 | 効果・範囲／判定・証明・上限 |
| `scoped_clause_signature_uses_protected_body_and_rejects_wrong_index` | 3229–3306 | 78 | 変更 | 型・署名／効果・範囲 |
| `continuations_are_hidden_by_lambda_and_lazy_but_visible_in_nested_handlers` | 3353–3417 | 65 | 変更 | 型・署名／効果・範囲 |
| `higher_kinded_dictionaries_substitute_constructor_heads` | 3922–4047 | 126 | 変更 | 型・署名／効果・範囲 |
| `environment_handler_keeps_issuer_effect` | 4501–4561 | 61 | 追加・移動先 | 型・署名／効果・範囲／main.bnt |
| `deep_ir_is_checked_without_changing_the_thread_stack` | 4607–4633 | 27 | 変更 | 関数名と本体を参照 |
| `implementation_dictionary_type_arguments_satisfy_builtin_constraints` | 4864–4956 | 93 | 変更 | 関数名と本体を参照 |
| `unused_type_argument_with_a_clause_index_outside_its_clause_is_rejected` | 5002–5061 | 60 | 追加・移動先 | 型・署名 |
| `user_operation_clause_without_its_declared_ranges_is_rejected` | 5066–5096 | 31 | 追加・移動先 | 型・署名／効果・範囲 |
| `clause_range_variable_with_the_wrong_declared_kind_is_rejected` | 5129–5183 | 55 | 追加・移動先 | 型・署名／効果・範囲／main.bnt |

### src/ir/decision.rs

[crates/benitoite/src/ir/decision.rs](../../../../../crates/benitoite/src/ir/decision.rs)。中間表現・コード生成・検証。4527 行（+408/−89）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `non_match_nodes_metadata_methods_constants_and_nested_bodies_are_preserved` | 3880–4165 | 286 | 変更 | 型・署名／効果・範囲 |
| `final_output_reservation_falls_back_to_rows` | 4341–4384 | 44 | 変更 | 関数名と本体を参照 |
| `narrowed_matches_allow_empty_branches` | 4416–4493 | 78 | 追加・移動先 | 関数名と本体を参照 |

### src/ir/desugar/die_tests.rs

[crates/benitoite/src/ir/desugar/die_tests.rs](../../../../../crates/benitoite/src/ir/desugar/die_tests.rs)。中間表現・コード生成・検証。518 行（+20/−1）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `die_failure_core_has_one_message_then_one_cause_and_canonical_exit` | 63–272 | 210 | 変更 | 型・署名／効果・範囲 |
| `die_evaluation_uses_only_the_failure_branch_in_source_order` | 276–518 | 243 | 変更 | 型・署名／報告・交換出力／Result.Error(Bad), (explain()), Option.None |

### src/ir/desugar/tests.rs

[crates/benitoite/src/ir/desugar/tests.rs](../../../../../crates/benitoite/src/ir/desugar/tests.rs)。中間表現・コード生成・検証。2894 行（+1388/−3）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `issuer_is_not_a_core_operation` | 21–58 | 38 | 追加・移動先 | 型・署名／効果・範囲／main.bnt, arguments, scriptDirectory |
| `direct_calls_keep_value_arguments_and_bind_the_others_in_source_order` | 920–1050 | 131 | 追加・移動先 | 型・署名／効果・範囲／核・命令／otherValues, notValues, two(let0, let1) |
| `tester_lowers_to_constructor_test` | 1995–2035 | 41 | 追加・移動先 | 核・命令／missing tester {name}: {:?} |
| `open_range_reference_passes_core_check` | 2040–2046 | 7 | 追加・移動先 | 核・命令 |
| `core_rejects_range_counterexamples` | 2098–2145 | 48 | 追加・移動先 | 型・署名／核・命令 |
| `range_arguments_are_checked_without_a_range_signature` | 2174–2191 | 18 | 追加・移動先 | 型・署名／核・命令 |
| `refinement_erasure_covers_effects_projection_functions_and_adt_fields` | 2195–2207 | 13 | 追加・移動先 | 受理・診断／核・命令 |
| `call_type_arguments_keep_refinements_until_lowering` | 2212–2249 | 38 | 追加・移動先 | 受理・診断／型・署名／核・命令 |
| `equality_type_arguments_keep_refinements_until_lowering` | 2256–2313 | 58 | 追加・移動先 | 受理・診断／型・署名／核・命令 |
| `core_rejects_range_variables_outside_and_wrong_length` | 2317–2349 | 33 | 追加・移動先 | 型・署名／核・命令 |
| `tester_result_binding_erases_refinements` | 2352–2358 | 7 | 追加・移動先 | 核・命令 |
| `refined_parameter_definition_passes_core_check` | 2361–2367 | 7 | 追加・移動先 | 核・命令 |
| `nested_user_range_signature_passes_core_check` | 2370–2376 | 7 | 追加・移動先 | 核・命令 |
| `generic_application_preserves_caller_range` | 2380–2386 | 7 | 追加・移動先 | 核・命令 |
| `range_and_type_arguments_preserve_caller_range` | 2390–2396 | 7 | 追加・移動先 | 核・命令 |
| `handler_continuation_erases_refined_operation_result` | 2399–2405 | 7 | 追加・移動先 | 効果・範囲／核・命令 |
| `nested_user_range_call_passes_core_check` | 2409–2415 | 7 | 追加・移動先 | 核・命令 |
| `closed_and_open_arguments_keep_the_caller_range` | 2419–2425 | 7 | 追加・移動先 | 核・命令 |
| `method_call_carries_range_arguments` | 2429–2476 | 48 | 追加・移動先 | 型・署名／核・命令 |
| `value_inside_call_head_carries_its_top_range_column` | 2481–2569 | 89 | 追加・移動先 | 型・署名／効果・範囲／核・命令 |
| `clause_binds_operation_range_parameters` | 2573–2633 | 61 | 追加・移動先 | 型・署名／効果・範囲／核・命令 |
| `clause_range_effect_is_widened_to_top_on_the_handle` | 2637–2693 | 57 | 追加・移動先 | 型・署名／効果・範囲／核・命令 |
| `refine_check_plan_keeps_layers` | 2721–2789 | 69 | 追加・移動先 | E0401／型・署名／核・命令／widened input, type Pos = Integer{x \| 0 < x}, Integer{x \| x < 10} |
| `refine_check_passes_environment_values` | 2791–2824 | 34 | 追加・移動先 | 型・署名／核・命令 |
| `refine_check_polymorphic_environment_is_unobserved` | 2826–2859 | 34 | 追加・移動先 | E0469／型・署名／核・命令／main.bnt |
| `refine_check_environment_carries_types` | 2861–2894 | 34 | 追加・移動先 | 型・署名／核・命令／main.bnt |

### src/ir/required.rs

[crates/benitoite/src/ir/required.rs](../../../../../crates/benitoite/src/ir/required.rs)。中間表現・コード生成・検証。894 行（+894/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `required_bases_for_all_entries_match_single_entries` | 692–729 | 38 | 追加・移動先 | 関数名と本体を参照 |
| `required_bases_follow_lean_required` | 731–893 | 163 | 追加・移動先 | 効果・範囲／called contract only, nested parameter, operation effect |

### src/modules/hash.rs

[crates/benitoite/src/modules/hash.rs](../../../../../crates/benitoite/src/modules/hash.rs)。字句・構文・名前解決・モジュール読込み。586 行（+8/−2）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `loading_reports_hash_errors_without_reading_package_modules` | 412–463 | 52 | 変更 | E0920／受理・診断 |
| `malformed_hashes_do_not_trigger_hash_calculation` | 467–502 | 36 | 変更 | E0906／受理・診断／main.bnt |
| `editor_lock_links_do_not_block_imports_or_hashes` | 507–545 | 39 | 変更 | 受理・診断 |

### src/modules/package.rs

[crates/benitoite/src/modules/package.rs](../../../../../crates/benitoite/src/modules/package.rs)。字句・構文・名前解決・モジュール読込み。679 行（+73/−6）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `version_check_reports_all_applicable_changes_in_version_order` | 470–678 | 209 | 変更 | E0457, E0458, E0459, E0462, E0601, E0907, E0908, R0906／型・署名／効果・範囲／核・命令 |

### src/modules/settings.rs

[crates/benitoite/src/modules/settings.rs](../../../../../crates/benitoite/src/modules/settings.rs)。字句・構文・名前解決・モジュール読込み。367 行（+367/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `limit_values_distinguish_syntax_from_range` | 345–366 | 22 | 追加・移動先 | fuel: 18446744073709551616, stack: 18014398509481984KiB |

### src/modules/tests.rs

[crates/benitoite/src/modules/tests.rs](../../../../../crates/benitoite/src/modules/tests.rs)。字句・構文・名前解決・モジュール読込み。1657 行（+423/−63）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `doc_inherits_settings_observed_before_files_change` | 25–113 | 89 | 追加・移動先 | 受理・診断 |
| `language_versions_check_the_release_boundary_in_each_header_location` | 141–256 | 116 | 変更 | E0457, E0458, E0459, E0462, E0601, E0907, E0908, R0906／受理・診断／型・署名／効果・範囲／核・命令／main.bnt |
| `dependency_without_path_reports_only_the_missing_field` | 259–267 | 9 | 変更 | E0904 |
| `fifo_order_identity_comments_and_display_names` | 438–500 | 63 | 変更 | 受理・診断／Benitoite.IO.Console, Benitoite.IO.Clock, Lib.Common |
| `missing_and_case_only_names_do_not_depend_on_fs_case_sensitivity` | 502–530 | 29 | 変更 | E0318／受理・診断 |
| `user_similar_names_and_wrong_entry_kinds` | 532–565 | 34 | 変更 | E0318／受理・診断／main.bnt |
| `symbolic_links_enforce_root_and_entry_but_keep_named_module_identity` | 567–601 | 35 | 変更 | E0319, E0320／受理・診断／main.bnt |
| `stdlib_last_segment_candidates_precede_distance_and_require_uniqueness` | 658–701 | 44 | 変更 | E0321／受理・診断 |
| `dependency_chain_of_2000_modules_uses_no_rust_recursion` | 739–754 | 16 | 変更 | E0322／受理・診断 |
| `unreadable_entry_continues_prelude_without_reserving_an_id` | 756–770 | 15 | 変更 | E0101／受理・診断 |
| `size_limits_reject_sources_without_breaking_ids_or_import_order` | 772–806 | 35 | 変更 | E0101／受理・診断 |
| `syntax_and_lexical_errors_precede_import_errors_and_cycles` | 808–845 | 38 | 変更 | E0102, E0318, E0322／受理・診断／A.bnt |
| `entry_spec_retains_requested_form_and_root` | 847–867 | 21 | 追加・移動先 | 関数名と本体を参照 |
| `real_fs_matches_memory_for_files_imports_and_missing_modules` | 869–917 | 49 | 変更 | E0318／受理・診断 |
| `io_failures_keep_each_import_and_continue_loading_readable_modules` | 951–1002 | 52 | 変更 | E0101, E0318／受理・診断／main.bnt |
| `exact_size_boundaries_and_embedded_sources_count_toward_total` | 1004–1039 | 36 | 変更 | E0101／受理・診断 |
| `settings_sources_count_toward_source_limits` | 1042–1069 | 28 | 変更 | E0101／受理・診断 |
| `root_settings_do_not_come_from_parent_directories` | 1071–1093 | 23 | 変更 | 受理・診断 |
| `config_is_a_module_between_entry_and_prelude_and_uses_exact_name` | 1096–1116 | 21 | 変更 | 受理・診断 |
| `config_cannot_be_a_starting_file` | 1118–1132 | 15 | 変更 | E0913／受理・診断 |
| `project_limits_reject_every_invalid_entry_and_dependency_value` | 1135–1228 | 94 | 追加・移動先 | E0201, E0902, E0930, E0931／受理・診断／limits |
| `unreadable_package_settings_are_not_treated_as_missing` | 1231–1259 | 29 | 追加・移動先 | E0101, E0916／dep/package.bnt |
| `invalid_dependency_limit_does_not_mask_a_hash_mismatch` | 1262–1284 | 23 | 追加・移動先 | E0919, E0930／受理・診断／dep/package.bnt |
| `dependency_configs_precede_prelude_and_imported_modules` | 1288–1392 | 105 | 変更 | 受理・診断／判定・証明・上限／package.bnt, /library/package.bnt, /second/package.bnt |
| `package_imports_keep_their_canonical_root_and_reject_the_entry` | 1396–1435 | 40 | 変更 | E0319, E0320／受理・診断／deps/library/package.bnt |
| `root_link_to_the_dependency_imports_the_package` | 1439–1464 | 26 | 変更 | 受理・診断／main.bnt, /library/package.bnt |
| `overlapping_dependency_roots_are_rejected_before_imports` | 1469–1504 | 36 | 変更 | E0922／受理・診断／/libs/package.bnt, /libs/Nested/package.bnt |
| `dependency_import_edits_only_use_valid_module_names` | 1509–1541 | 33 | 変更 | E0921／受理・診断／main.bnt, /library/package.bnt |
| `duplicate_dependency_locations_do_not_also_report_root_overlap` | 1546–1592 | 47 | 変更 | E0911／受理・診断／dependency, language, deps/lib/package.bnt |

### src/pipeline.rs

[crates/benitoite/src/pipeline.rs](../../../../../crates/benitoite/src/pipeline.rs)。処理系の複数の段をつなぐ入口。2500 行（+1417/−59）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `check_with_limits_validates_public_size_overrides` | 852–934 | 83 | 追加・移動先 | E0930／受理・診断／型・署名／判定・証明・上限／wasm-transfer, 64MiB |
| `entry_form_controls_config_and_dependency_loading` | 938–1112 | 175 | 追加・移動先 | E0318, E0911, E0930, E0932／受理・診断／main.bnt, package.bnt, deps/kit/package.bnt |
| `resolved_limits_preserve_source_when_values_are_equal` | 1117–1233 | 117 | 追加・移動先 | 受理・診断／判定・証明・上限／package.bnt |
| `proof_budget_is_owned_by_the_body_not_the_referenced_definition` | 1238–1430 | 193 | 追加・移動先 | E0475／受理・診断／型・署名／判定・証明・上限／package.bnt, the entry package, the command line |
| `selected_body_proof_steps_follow_core_bindings_without_queries` | 1434–1574 | 141 | 追加・移動先 | 受理・診断／型・署名／判定・証明・上限／核・命令／  function check(x: Unit), package.bnt |
| `cli_entry_checks_reachable_standard_bodies_only` | 1719–1825 | 107 | 追加・移動先 | 型・署名／判定・証明・上限 |
| `deep_expressions_check_at_the_parser_depth_limit` | 2216–2265 | 50 | 変更 | lambda, match-body, match-scrutinee |
| `deep_patterns_check_at_the_parser_depth_limit`（ignored） | 2266–2301 | 36 | 変更 | 関数名と本体を参照 |
| `long_list_patterns_and_boolean_matrix_check_near_the_depth_limit` | 2302–2354 | 53 | 変更 | 受理・診断／long.bnt, {ty}: {:?} |

### src/pipeline/interval_inventory.rs

[crates/benitoite/src/pipeline/interval_inventory.rs](../../../../../crates/benitoite/src/pipeline/interval_inventory.rs)。処理系の複数の段をつなぐ入口。164 行（+25/−8）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `interval_inventory_matches_pipeline` | 93–98 | 6 | 変更 | 関数名と本体を参照 |

### src/pipeline/proof_steps.rs

[crates/benitoite/src/pipeline/proof_steps.rs](../../../../../crates/benitoite/src/pipeline/proof_steps.rs)。処理系の複数の段をつなぐ入口。852 行（+852/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `leaf_records_follow_the_verdict_and_carry_the_limit_their_meter_used` | 456–525 | 70 | 追加・移動先 | 型・署名／判定・証明・上限／main.bnt |
| `proof_steps_keep_only_the_successful_retry` | 541–574 | 34 | 追加・移動先 | 型・署名／判定・証明・上限／報告・交換出力／the discarded attempt must not contribute: {:?}, main.bnt |
| `condition_work_adds_full_retry_without_changing_selected_route` | 608–784 | 177 | 追加・移動先 | 受理・診断／型・署名／判定・証明・上限 |
| `proof_steps_retain_only_the_selected_route_even_when_stopped` | 789–851 | 63 | 追加・移動先 | E0475, E0481／型・署名／判定・証明・上限／報告・交換出力／main.bnt |

### src/prelude/tests.rs

[crates/benitoite/src/prelude/tests.rs](../../../../../crates/benitoite/src/prelude/tests.rs)。ランタイム・VM・標準／外部操作。2216 行（+2216/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `composed_names_cover_standard_registrations` | 2125–2216 | 92 | 追加・移動先 | 受理・診断／{}.{} |

### src/proof/arith/mod.rs

[crates/benitoite/src/proof/arith/mod.rs](../../../../../crates/benitoite/src/proof/arith/mod.rs)。型検査・証明・効果。1589 行（+1589/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `interval_conflict_is_closed` | 398–412 | 15 | 追加・移動先 | 関数名と本体を参照 |
| `interval_path_writes_only_used_facts` | 419–444 | 26 | 追加・移動先 | 関数名と本体を参照 |
| `interval_without_conflict_is_not_closed` | 452–472 | 21 | 追加・移動先 | 関数名と本体を参照 |
| `negative_cycle_is_closed` | 480–512 | 33 | 追加・移動先 | 関数名と本体を参照 |
| `negative_cycle_with_single_variable_edges_is_closed` | 521–545 | 25 | 追加・移動先 | 関数名と本体を参照 |
| `non_negative_cycle_is_not_closed` | 553–583 | 31 | 追加・移動先 | 関数名と本体を参照 |
| `fourier_motzkin_closes_linear_contradiction` | 595–619 | 25 | 追加・移動先 | 関数名と本体を参照 |
| `fourier_motzkin_reports_rational_feasibility` | 633–667 | 35 | 追加・移動先 | 関数名と本体を参照 |
| `odd_equation_is_closed_by_rounding` | 677–725 | 49 | 追加・移動先 | 関数名と本体を参照 |
| `negative_bound_rounds_down` | 737–775 | 39 | 追加・移動先 | 関数名と本体を参照 |
| `value_dependent_bounds_are_closed` | 783–828 | 46 | 追加・移動先 | 関数名と本体を参照 |
| `three_variable_sum_needs_elimination` | 837–866 | 30 | 追加・移動先 | 関数名と本体を参照 |
| `fourier_motzkin_writes_only_used_pairs` | 876–912 | 37 | 追加・移動先 | 関数名と本体を参照 |
| `large_coefficients_stop_as_representation` | 944–973 | 30 | 追加・移動先 | 関数名と本体を参照 |
| `same_query_with_small_limit_stops_as_steps` | 982–1040 | 59 | 追加・移動先 | 関数名と本体を参照 |
| `branch_and_bound_closes_integer_gap` | 1223–1252 | 30 | 追加・移動先 | 左右の枝の導出が証明書に無い: {} |
| `integer_model_is_returned` | 1260–1294 | 35 | 追加・移動先 | 関数名と本体を参照 |
| `unify_stops_before_writing_a_duplicate` | 1300–1348 | 49 | 追加・移動先 | 関数名と本体を参照 |
| `back_substitute_stops_before_writing_a_key` | 1355–1398 | 44 | 追加・移動先 | 関数名と本体を参照 |
| `each_split_branch_is_counted` | 1407–1471 | 65 | 追加・移動先 | 全体 {} が左右の枝の和 {} より小さい, 分枝の節と取り消しの仕事が数えられていない: 全体 {}、左 {}、右 {} |
| `unbounded_branching_stops_by_steps_only` | 1480–1530 | 51 | 追加・移動先 | 関数名と本体を参照 |
| `deep_branching_stops_by_steps_without_recursion`（ignored） | 1545–1588 | 44 | 追加・移動先 | 分枝が {} 段より浅い: {} |

### src/proof/builtin/mod.rs

[crates/benitoite/src/proof/builtin/mod.rs](../../../../../crates/benitoite/src/proof/builtin/mod.rs)。型検査・証明・効果。2169 行（+2169/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `candidates_b01_to_b07_match_lean_registry` | 825–932 | 108 | 追加・移動先 | 判定・証明・上限／measureNonnegative（samples の 3 行目）, booleanApart（samples の 4 行目）, compareComplement（samples の 5 行目） |
| `closed_and_length_leaves_ignore_unused_arguments_like_lean` | 934–996 | 63 | 追加・移動先 | 関数名と本体を参照 |
| `altered_leaves_are_rejected` | 1091–1105 | 15 | 追加・移動先 | 関数名と本体を参照 |
| `check_raw_matches_lean_registry` | 1107–1379 | 273 | 追加・移動先 | 判定・証明・上限／closed, lengthNonnegative, measureNonnegative（samples の 3 行目） |
| `candidates_stop_at_the_limit_before_building` | 1381–1394 | 14 | 追加・移動先 | 関数名と本体を参照 |
| `candidates_b08_to_b12_match_lean_registry` | 1395–1472 | 78 | 追加・移動先 | 判定・証明・上限／sameObservation（samples の 8 行目）, scalarOrder（samples の 9 行目）, characterCodeRange（samples の 10 行目） |
| `data_observation_atom_matches_lean` | 1474–1522 | 49 | 追加・移動先 | 関数名と本体を参照 |
| `candidates_include_field_atom_and_measured` | 1527–1596 | 70 | 追加・移動先 | 関数名と本体を参照 |
| `leaf_check_counts_in_the_given_phase` | 1600–1614 | 15 | 追加・移動先 | 関数名と本体を参照 |
| `field_relation_matches_lean_order` | 1773–1918 | 146 | 追加・移動先 | integer, character, float64 |
| `field_atom_float_and_data_are_accepted` | 1920–2055 | 136 | 追加・移動先 | 関数名と本体を参照 |
| `measured_requires_same_closed_observation` | 2057–2113 | 57 | 追加・移動先 | 同じ部分的な Map, 違う部分的な Map |
| `field_relation_stops_before_building` | 2115–2168 | 54 | 追加・移動先 | 関数名と本体を参照 |

### src/proof/certificate.rs

[crates/benitoite/src/proof/certificate.rs](../../../../../crates/benitoite/src/proof/certificate.rs)。型検査・証明・効果。1374 行（+1374/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `tree_rules_reject_malformed_arrays` | 811–1100 | 290 | 追加・移動先 | {name}: from_parts の受理・拒否（{lean}）, {name}: push の受理・拒否（{lean}） |
| `constructor_counts_match_lean` | 1203–1326 | 124 | 追加・移動先 | CertificateNode, RefutationNode, LinearStep |
| `long_chain_drops_without_recursion`（ignored） | 1333–1373 | 41 | 追加・移動先 | 使用数 {} が節の数 {} より少ない |

### src/proof/closed.rs

[crates/benitoite/src/proof/closed.rs](../../../../../crates/benitoite/src/proof/closed.rs)。型検査・証明・効果。3826 行（+3826/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `observations_match_lean_examples` | 2359–2407 | 49 | 追加・移動先 | 関数名と本体を参照 |
| `float_comparison_reads_bits` | 2411–2547 | 137 | 追加・移動先 | f64_eq_same_bits, f64_eq_zero_signs, f64_lt_zero_signs |
| `constructor_is_compares_text_like_lean` | 2552–2598 | 47 | 追加・移動先 | empty_empty, declared_empty, declared_declared |
| `kleene_and_or_match_lean` | 2603–2654 | 52 | 追加・移動先 | 判定・証明・上限 |
| `float_classes_match_lean` | 2659–2825 | 167 | 追加・移動先 | f64_finite, f64_finite_nan, f64_nan |
| `closed_true_requires_some_true` | 2830–2911 | 82 | 追加・移動先 | string_eq_true, string_eq_false, open_or_true |
| `member_string_values_parse_like_lean` | 2916–3023 | 108 | 追加・移動先 | path_member, path_not_member, path_tree_member |
| `closed_walk_counts_slots_one_at_a_time` | 3029–3119 | 91 | 追加・移動先 | None だけの長い列の使用数は位置の数以上（{} 個の位置で {} 操作） |
| `evaluation_failure_is_not_true` | 3123–3245 | 123 | 追加・移動先 | 関数名と本体を参照 |
| `measures_match_lean` | 3249–3332 | 84 | 追加・移動先 | 関数名と本体を参照 |
| `field_projection_and_key_rows_match_lean` | 3338–3714 | 377 | 追加・移動先 | row {}（Lean: {}） |
| `evaluation_counts_work_before_work` | 3718–3825 | 108 | 追加・移動先 | 関数名と本体を参照 |

### src/proof/coefficient.rs

[crates/benitoite/src/proof/coefficient.rs](../../../../../crates/benitoite/src/proof/coefficient.rs)。型検査・証明・効果。498 行（+498/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `binary_matches_lean_coefficient_model` | 166–425 | 260 | 追加・移動先 | {}（Lean: {}）: 結果, {}: 数えた演算 |
| `store_reports_representation_not_steps` | 442–497 | 56 | 追加・移動先 | 関数名と本体を参照 |

### src/proof/decide.rs

[crates/benitoite/src/proof/decide.rs](../../../../../crates/benitoite/src/proof/decide.rs)。型検査・証明・効果。1555 行（+1555/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `empty_list_length_proves_additive_identity` | 349–404 | 56 | 追加・移動先 | 判定・証明・上限 |
| `checker_runs_after_search_with_same_meter` | 412–462 | 51 | 追加・移動先 | 判定・証明・上限 |
| `steps_exhausted_in_checker_is_unknown` | 504–558 | 55 | 追加・移動先 | 関数名と本体を参照 |
| `measures_separate_input_generated_and_final` | 566–594 | 29 | 追加・移動先 | 判定・証明・上限 |
| `closed_goal_uses_closed_leaf` | 601–664 | 64 | 追加・移動先 | 判定・証明・上限 |
| `checker_refusal_is_rejected_not_unknown` | 671–683 | 13 | 追加・移動先 | 関数名と本体を参照 |
| `internal_stop_is_rejected_not_unknown` | 690–713 | 24 | 追加・移動先 | 関数名と本体を参照 |
| `ill_sorted_query_is_an_error` | 721–780 | 60 | 追加・移動先 | 関数名と本体を参照 |
| `accounted_rows_match_lean` | 788–832 | 45 | 追加・移動先 | 判定・証明・上限／十分な上限で証明できなかった: {:?} |
| `outcome_table` | 1358–1461 | 104 | 追加・移動先 | 奇数 2*x = 1 は Proved, 負の床は Proved, 全枝の閉鎖は Proved |
| `representation_and_steps_are_distinct` | 1472–1554 | 83 | 追加・移動先 | 報告・交換出力 |

### src/proof/kernel/branch.rs

[crates/benitoite/src/proof/kernel/branch.rs](../../../../../crates/benitoite/src/proof/kernel/branch.rs)。型検査・証明・効果。420 行（+420/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `enter_and_leave_restore_state` | 265–319 | 55 | 追加・移動先 | 関数名と本体を参照 |
| `journal_entries_are_reserved_and_released` | 323–419 | 97 | 追加・移動先 | 関数名と本体を参照 |

### src/proof/kernel/eq.rs

[crates/benitoite/src/proof/kernel/eq.rs](../../../../../crates/benitoite/src/proof/kernel/eq.rs)。型検査・証明・効果。1320 行（+1320/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `eq_proof_matches_lean_examples` | 525–1092 | 568 | 追加・移動先 | 判定・証明・上限／{}: {} |
| `integer_equality_cannot_rewrite_set_snapshot` | 1097–1133 | 37 | 追加・移動先 | 関数名と本体を参照 |
| `integer_equality_cannot_rewrite_list_element` | 1137–1176 | 40 | 追加・移動先 | 関数名と本体を参照 |
| `rewrite_position_counts_each_position` | 1179–1319 | 141 | 追加・移動先 | 判定・証明・上限／float_class, characters_in, member |

### src/proof/kernel/mod.rs

[crates/benitoite/src/proof/kernel/mod.rs](../../../../../crates/benitoite/src/proof/kernel/mod.rs)。型検査・証明・効果。2788 行（+2788/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `entries_match_lean_replay_rows` | 298–870 | 573 | 追加・移動先 | {}（Lean: {}） |
| `public_entry_flattens_premises` | 878–959 | 82 | 追加・移動先 | 関数名と本体を参照 |
| `steps_exhausted_is_not_malformed` | 967–1037 | 71 | 追加・移動先 | 関数名と本体を参照 |
| `substitute_hyp_cost_grows_with_premises_and_hypotheses` | 1088–1103 | 16 | 追加・移動先 | 使用数 {} が前提 {} と Hyp {} の和の 8 倍を超える |
| `substitute_hyp_stop_is_not_rejection` | 1110–1124 | 15 | 追加・移動先 | 関数名と本体を参照 |
| `rejects_malformed_certificates` | 1135–2787 | 1653 | 追加・移動先 | checker-cases 行 {} {}（Lean: {}） |

### src/proof/kernel/refute.rs

[crates/benitoite/src/proof/kernel/refute.rs](../../../../../crates/benitoite/src/proof/kernel/refute.rs)。型検査・証明・効果。1470 行（+1470/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `rules_match_lean_examples` | 708–1281 | 574 | 追加・移動先 | {}: {} |
| `extra_facts_cost_does_not_grow_with_branches` | 1322–1350 | 29 | 追加・移動先 | 関数名と本体を参照 |
| `deep_certificate_is_checked_without_recursion`（ignored） | 1414–1469 | 56 | 追加・移動先 | 使用数 {} が節の数 {} より少ない |

### src/proof/keys.rs

[crates/benitoite/src/proof/keys.rs](../../../../../crates/benitoite/src/proof/keys.rs)。型検査・証明・効果。1539 行（+1539/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `conjuncts_match_lean` | 836–954 | 119 | 追加・移動先 | 関数名と本体を参照 |
| `linear_keys_keep_duplicates_in_lean_order` | 964–1116 | 153 | 追加・移動先 | 型・署名 |
| `key_index_is_first_structural_match` | 1120–1153 | 34 | 追加・移動先 | 関数名と本体を参照 |
| `hash_collision_is_not_identity` | 1162–1194 | 33 | 追加・移動先 | 関数名と本体を参照 |
| `certificate_keys_match_lean_concatenation_order` | 1220–1418 | 199 | 追加・移動先 | {}: 鍵の数（Lean の ++ の順）, {}: 位置 {}（{}）, {}: 最初の一致（{}） |
| `long_conjunction_is_walked_without_recursion`（ignored） | 1448–1538 | 91 | 追加・移動先 | 関数名と本体を参照 |

### src/proof/linear_step.rs

[crates/benitoite/src/proof/linear_step.rs](../../../../../crates/benitoite/src/proof/linear_step.rs)。型検査・証明・効果。608 行（+608/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `combine_and_round_match_lean` | 317–547 | 231 | 追加・移動先 | 関数名と本体を参照 |
| `combine_counts_work_before_combining` | 555–607 | 53 | 追加・移動先 | 関数名と本体を参照 |

### src/proof/nnf.rs

[crates/benitoite/src/proof/nnf.rs](../../../../../crates/benitoite/src/proof/nnf.rs)。型検査・証明・効果。2816 行（+2816/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `push_truncate_counts_nodes_and_elements` | 793–845 | 53 | 追加・移動先 | 関数名と本体を参照 |
| `linearize_matches_lean_examples` | 854–1011 | 158 | 追加・移動先 | constant, LinearizationExamples の `linearize [.integer 7, .var 0] (.integer 7)`, expression |
| `linearize_covers_all_twenty_term_forms` | 1017–1105 | 89 | 追加・移動先 | scale, decimal, map_value |
| `linearize_reports_representation` | 1112–1206 | 95 | 追加・移動先 | neg_min_bound, scale_max_bound, add_max_bound |
| `linearize_walks_deep_add_without_recursion` | 1209–1228 | 20 | 追加・移動先 | 関数名と本体を参照 |
| `normalize_matches_lean_examples` | 1536–1766 | 231 | 追加・移動先 | 効果・範囲／判定・証明・上限／not_and_de_morgan, LogicNormalizationExamples.lean の 62〜64 行目の example, bounds |
| `normalize_covers_twenty_eight_cases` | 1780–2012 | 233 | 追加・移動先 | truth, falsity, compare |
| `deep_negation_is_normalized_without_recursion`（ignored） | 2028–2098 | 71 | 追加・移動先 | 関数名と本体を参照 |
| `to_pred_matches_lean_encoding` | 2130–2313 | 184 | 追加・移動先 | {}（Lean: {}） |
| `normalize_then_to_pred_matches_lean_shape` | 2321–2385 | 65 | 追加・移動先 | eq_positive, le_negative, not_member |
| `normalize_preserves_closed_evaluation` | 2395–2662 | 268 | 追加・移動先 | truth, truth_negated, falsity |
| `to_pred_counts_work_before_building` | 2670–2748 | 79 | 追加・移動先 | 関数名と本体を参照 |
| `wide_linear_fact_is_encoded_without_recursion`（ignored） | 2768–2815 | 48 | 追加・移動先 | 使用数 {} が鍵の数 {} より少ない |

### src/proof/outcome.rs

[crates/benitoite/src/proof/outcome.rs](../../../../../crates/benitoite/src/proof/outcome.rs)。型検査・証明・効果。491 行（+491/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `unknown_reasons_are_exactly_two` | 294–321 | 28 | 追加・移動先 | 関数名と本体を参照 |
| `only_proved_is_proved` | 324–356 | 33 | 追加・移動先 | 判定・証明・上限 |
| `report_has_no_certificate_indices` | 363–385 | 23 | 追加・移動先 | 判定・証明・上限／報告・交換出力 |
| `report_carries_four_step_items` | 390–428 | 39 | 追加・移動先 | 判定・証明・上限／報告・交換出力 |
| `every_reason_has_text` | 436–466 | 31 | 追加・移動先 | 判定・証明・上限 |
| `report_borrows_without_copying` | 469–490 | 22 | 追加・移動先 | 報告・交換出力 |

### src/proof/query.rs

[crates/benitoite/src/proof/query.rs](../../../../../crates/benitoite/src/proof/query.rs)。型検査・証明・効果。434 行（+434/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `var_sorts_answer_all_three_variable_forms` | 293–351 | 59 | 追加・移動先 | 関数名と本体を参照 |
| `function_limit_overrides_inherited` | 355–433 | 79 | 追加・移動先 | 判定・証明・上限 |

### src/proof/realize.rs

[crates/benitoite/src/proof/realize.rs](../../../../../crates/benitoite/src/proof/realize.rs)。型検査・証明・効果。1387 行（+1387/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `candidate_satisfies_branch_linear_facts` | 838–912 | 75 | 追加・移動先 | 事実 {position} を満たさない: {total} > {} |
| `model_overflow_is_a_representation_stop` | 918–926 | 9 | 追加・移動先 | 関数名と本体を参照 |
| `realized_integer_model_is_refuted` | 932–962 | 31 | 追加・移動先 | 関数名と本体を参照 |
| `negative_length_candidate_is_unproved` | 965–1000 | 36 | 追加・移動先 | 関数名と本体を参照 |
| `non_empty_list_is_not_realized` | 1003–1029 | 27 | 追加・移動先 | 関数名と本体を参照 |
| `string_lengths_are_realized_within_utf8_bounds` | 1035–1109 | 75 | 追加・移動先 | 関数名と本体を参照 |
| `one_string_length_is_completed_with_ascii` | 1116–1139 | 24 | 追加・移動先 | 関数名と本体を参照 |
| `completed_string_failing_recheck_is_unproved` | 1146–1182 | 37 | 追加・移動先 | 関数名と本体を参照 |
| `completed_string_respects_steps` | 1189–1211 | 23 | 追加・移動先 | 関数名と本体を参照 |
| `premise_false_under_realization_is_unproved` | 1216–1256 | 41 | 追加・移動先 | 関数名と本体を参照 |
| `unsupported_key_and_unconstrained_atom_are_unproved` | 1259–1298 | 40 | 追加・移動先 | 関数名と本体を参照 |
| `map_set_and_character_measures_follow_the_table` | 1301–1386 | 86 | 追加・移動先 | 関数名と本体を参照 |

### src/proof/search/mod.rs

[crates/benitoite/src/proof/search/mod.rs](../../../../../crates/benitoite/src/proof/search/mod.rs)。型検査・証明・効果。3213 行（+3213/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `constant_contradiction_is_closed` | 1382–1402 | 21 | 追加・移動先 | 関数名と本体を参照 |
| `false_todo_closes_the_branch` | 1411–1420 | 10 | 追加・移動先 | 関数名と本体を参照 |
| `disjunction_opens_both_branches` | 1428–1441 | 14 | 追加・移動先 | 関数名と本体を参照 |
| `unrelated_disequalities_are_not_expanded` | 1451–1482 | 32 | 追加・移動先 | 定数の矛盾が後, 定数の矛盾が前, 線形算術の矛盾が後 |
| `necessary_disequality_is_expanded` | 1485–1497 | 13 | 追加・移動先 | 関数名と本体を参照 |
| `unrelated_disequalities_with_atom_contradiction_are_not_expanded` | 1505–1528 | 24 | 追加・移動先 | 矛盾が選言の前 |
| `needed_disjunction_is_still_expanded` | 1536–1558 | 23 | 追加・移動先 | 試行の取り消した事実も累計に残る: {} |
| `failed_trial_is_counted` | 1567–1610 | 44 | 追加・移動先 | 関数名と本体を参照 |
| `discarded_disjunction_then_falsity_closes` | 1618–1631 | 14 | 追加・移動先 | 関数名と本体を参照 |
| `discarded_disjunction_closes_at_the_appended_fact` | 1638–1657 | 20 | 追加・移動先 | 関数名と本体を参照 |
| `disjunction_right_branch_does_not_see_the_left_facts` | 1665–1674 | 10 | 追加・移動先 | 関数名と本体を参照 |
| `arithmetic_contradiction_is_closed` | 1682–1695 | 14 | 追加・移動先 | 関数名と本体を参照 |
| `arithmetic_inside_cases_is_closed` | 1711–1772 | 62 | 追加・移動先 | 場合分けの両方の枝, Character の否定と符号位置, Character の等号の推移 |
| `cases_left_restores_arithmetic_marker` | 1782–1799 | 18 | 追加・移動先 | 関数名と本体を参照 |
| `interval_close_does_not_ignore_later_leaf_keys` | 1807–1818 | 12 | 追加・移動先 | 関数名と本体を参照 |
| `long_premise_list_is_searched_without_recursion`（ignored） | 1837–1882 | 46 | 追加・移動先 | 入力の節の数 {} が前提の数 {} より少ない, 使用数 {} が入力の節の数 {} より少ない, 事実へ足した数 {} が前提の数 {} より少ない |
| `atom_contradiction_closes` | 1988–2011 | 24 | 追加・移動先 | 関数名と本体を参照 |
| `length_fact_is_added` | 2018–2067 | 50 | 追加・移動先 | 関数名と本体を参照 |
| `length_contradiction_is_closed` | 2075–2093 | 19 | 追加・移動先 | 関数名と本体を参照 |
| `character_order_moves_to_codes` | 2100–2154 | 55 | 追加・移動先 | 関数名と本体を参照 |
| `character_order_contradiction_is_closed` | 2163–2202 | 40 | 追加・移動先 | 関数名と本体を参照 |
| `float_nan_is_not_less` | 2209–2235 | 27 | 追加・移動先 | 関数名と本体を参照 |
| `applied_leaf_scan_is_counted` | 2243–2291 | 49 | 追加・移動先 | 関数名と本体を参照 |
| `string_equality_is_symmetric` | 2297–2317 | 21 | 追加・移動先 | 関数名と本体を参照 |
| `implication_leaves_require_their_antecedents` | 2325–2360 | 36 | 追加・移動先 | Character: 結果は閉じた・使用数 {}（上限 {}）、Float64: 結果 {:?}・使用数 {}（上限 {}） |
| `disjunction_branches_close_by_different_rules` | 2368–2388 | 21 | 追加・移動先 | 関数名と本体を参照 |
| `open_branch_discards_intermediate_reservations` | 2395–2412 | 18 | 追加・移動先 | 関数名と本体を参照 |
| `characters_subset_and_float_partition_close` | 2423–2525 | 103 | 追加・移動先 | charactersSubset 結論, charactersSubset 否定の後件, floatCompareClass 分類の分割 |
| `closed_false_literals_close_before_other_leaves` | 2534–2583 | 50 | 追加・移動先 | 閉じて真の負の literal, 閉じた述語の速い閉鎖, {name}: 使用数 {}（上限 {}） |
| `equality_does_not_expand_open_branches` | 2593–2634 | 42 | 追加・移動先 | {name}: 使用数 {} が {bound} 以上 |
| `character_equality_with_another_key_stays_open_within_default_budget` | 2644–2676 | 33 | 追加・移動先 | 既定の上限の内の使用数 {} が {} 以上, 上限を外した使用数 {} が既定の上限 {} 以上 |
| `equality_orientation_closes_through_symmetry` | 2685–2724 | 40 | 追加・移動先 | {name} {shape}: 使用数 {}（上限 {}） |
| `equality_chain_closes_within_budget` | 2733–2753 | 21 | 追加・移動先 | 鎖 k = 3 の使用数 {} が 48,760 以上 |
| `rollback_stops_before_removing_a_key` | 2760–2769 | 10 | 追加・移動先 | 関数名と本体を参照 |
| `search_key_order_differs_from_tree_order` | 2780–2861 | 82 | 追加・移動先 | 判定・証明・上限 |
| `split_key_is_rebuilt_in_tree_order` | 2870–2971 | 102 | 追加・移動先 | 判定・証明・上限 |
| `negated_reflexive_equality_closes` | 2981–3022 | 42 | 追加・移動先 | {name}: 使用数 {}（上限 {}）, 種 2948: 使用数 {}（上限 {}） |
| `negative_float_classes_do_not_repeat_partitions` | 3030–3061 | 32 | 追加・移動先 | 否定の分類と比較, 二つの否定の分類と比較, {name}: 使用数 {}（上限 {}） |
| `decided_literals_do_not_seed_other_lemmas` | 3070–3117 | 48 | 追加・移動先 | 種 2226, 種 11966, {name}: 使用数 {}（上限 {}） |
| `decided_literals_can_seed_transitivity` | 3125–3168 | 44 | 追加・移動先 | Decimal, Float64, {name}: 使用数 {}（上限 {}） |
| `disjunction_trials_do_not_rescan_atom_pairs` | 3178–3212 | 35 | 追加・移動先 | 使用数 {} が 1,000,000 以上 |

### src/proof/steps.rs

[crates/benitoite/src/proof/steps.rs](../../../../../crates/benitoite/src/proof/steps.rs)。型検査・証明・効果。1010 行（+1010/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `work_create_destroy_match_lean_step_action` | 464–720 | 257 | 追加・移動先 | {}: 予約数, {}: 残り, {}: 使用数＋予約数が上限以下 |
| `work_many_keeps_the_stopped_prefix` | 740–872 | 133 | 追加・移動先 | {}: Lean の予約数, {}: 予約数, {}: 予約の集合 |
| `finish_destroys_pending_in_lean_order` | 875–962 | 88 | 追加・移動先 | 関数名と本体を参照 |
| `recorded_actions_replay_to_the_same_state` | 966–1009 | 44 | 追加・移動先 | 関数名と本体を参照 |

### src/proof/term.rs

[crates/benitoite/src/proof/term.rs](../../../../../crates/benitoite/src/proof/term.rs)。型検査・証明・効果。3310 行（+3310/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `counted_ops_match_uncounted` | 2038–2852 | 815 | 追加・移動先 | 効果・範囲／different_bytes, equal_list, different_list_none |
| `counted_ops_stop_before_work` | 3064–3142 | 79 | 追加・移動先 | 関数名と本体を参照 |
| `deep_terms_are_walked_without_recursion`（ignored） | 3183–3309 | 127 | 追加・移動先 | 中身の無い位置の長い列の使用数（{} 個の位置で {} 操作） |

### src/proof/wide.rs

[crates/benitoite/src/proof/wide.rs](../../../../../crates/benitoite/src/proof/wide.rs)。型検査・証明・効果。1205 行（+1205/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `matches_i128_where_it_fits` | 523–658 | 136 | 追加・移動先 | {}: 負号, {}: 和, {}: 差 |
| `u64_max_square_needs_more_than_128_bits` | 666–686 | 21 | 追加・移動先 | 関数名と本体を参照 |
| `decimal_alignment_of_96_bit_coefficients` | 694–725 | 32 | 追加・移動先 | 関数名と本体を参照 |
| `stops_before_the_operation_when_steps_run_out` | 1094–1204 | 111 | 追加・移動先 | 関数名と本体を参照 |

### src/refinterp/convert.rs

[crates/benitoite/src/refinterp/convert.rs](../../../../../crates/benitoite/src/refinterp/convert.rs)。参照インタプリタと VM の差分。1938 行（+421/−13）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `shared_arguments_reuse_heap_objects` | 1104–1136 | 33 | 変更 | 型・署名 |
| `shared_results_reuse_reference_objects` | 1138–1171 | 34 | 変更 | 型・署名 |
| `shared_deep_values_keep_children_and_small_observations` | 1175–1215 | 41 | 変更 | 型・署名 |
| `shared_storage_keeps_value_kinds_and_constructor_tags_distinct` | 1217–1258 | 42 | 変更 | 型・署名 |
| `reference_generations_are_rejected_after_an_epoch` | 1275–1297 | 23 | 変更 | 型・署名 |
| `round_trips_preserve_values_and_heap_kinds` | 1311–1423 | 113 | 変更 | 型・署名 |
| `unsupported_and_malformed_values_are_internal_errors` | 1467–1507 | 41 | 変更 | 型・署名 |
| `builtin_calls_collect_only_when_the_budget_is_reached` | 1580–1621 | 42 | 変更 | 型・署名 |
| `samples_match_direct_bodies_and_preserve_stops` | 1623–1714 | 92 | 変更 | 型・署名 |
| `read_text_worker_finishes_synchronously_and_preserves_io_errors` | 1739–1820 | 82 | 変更 | 型・署名 |
| `exit_spawn_and_other_waits_remain_distinct` | 1863–1890 | 28 | 変更 | 型・署名 |
| `opaque_values_remain_rooted_across_builtin_calls` | 1906–1937 | 32 | 変更 | 型・署名 |

### src/refinterp/exit_report_tests.rs

[crates/benitoite/src/refinterp/exit_report_tests.rs](../../../../../crates/benitoite/src/refinterp/exit_report_tests.rs)。参照インタプリタと VM の差分。486 行（+37/−1）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `exit_report_is_owned_only_by_the_default_call` | 59–181 | 123 | 変更 | E0401／型・署名／報告・交換出力／handled, resumed, reentered |
| `competing_exit_reports_belong_only_to_the_selected_request` | 214–295 | 82 | 変更 | 型・署名 |
| `cancelled_exit_report_does_not_leak_into_a_later_exit` | 299–379 | 81 | 変更 | 型・署名／報告・交換出力／Process.Exit, Clock.Time, State |
| `source_die_handlers_observe_one_operand_and_discard_the_report` | 384–486 | 103 | 変更 | 型・署名／報告・交換出力／handle fail(count) with case Process.exit(code) -> Process.exit(7) end handle |

### src/refinterp/resources.rs

[crates/benitoite/src/refinterp/resources.rs](../../../../../crates/benitoite/src/refinterp/resources.rs)。参照インタプリタと VM の差分。197 行（+16/−2）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `reference_and_fixed_services_do_not_expose_vm_runtime_views` | 168–196 | 29 | 変更 | 型・署名 |

### src/refinterp/tests.rs

[crates/benitoite/src/refinterp/tests.rs](../../../../../crates/benitoite/src/refinterp/tests.rs)。参照インタプリタと VM の差分。2454 行（+1712/−1）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `range_bindings_are_checked_at_execution` | 764–834 | 71 | 追加・移動先 | 型・署名／核・命令／unbound parameter, unbound reference range variable, unbound clause |
| `closed_range_call_still_runs_in_the_reference_interpreter` | 837–845 | 9 | 追加・移動先 | 核・命令 |
| `open_ranges_match_vm` | 1278–1288 | 11 | 追加・移動先 | 関数名と本体を参照 |
| `range_parameter_execution_matches_vm` | 1291–1388 | 98 | 追加・移動先 | 効果・範囲／value, bind result <- apply(path: path), nested |
| `at_static_index_matches_vm` | 1394–1406 | 13 | 追加・移動先 | 関数名と本体を参照 |
| `refinement_check_matches_vm` | 1410–1698 | 289 | 追加・移動先 | 型・署名／判定・証明・上限／scalar, type Pos = Integer{x \| 0 < x}, list length |
| `refinement_check_expected_matches_diagnostic_display` | 1705–1923 | 219 | 追加・移動先 | E0401／受理・診断／型・署名／判定・証明・上限／list measure, List[Integer], List[Integer]{xs \| 0 < List.length(xs)} |
| `refinement_check_invalid_ir_and_unevaluable_predicate` | 1926–2122 | 197 | 追加・移動先 | 型・署名／判定・証明・上限／核・命令／accepted, false, unevaluable |
| `refinement_check_deep_and_long_values_match_vm` | 2125–2165 | 41 | 追加・移動先 | 関数名と本体を参照 |
| `external_refinement_matches_vm` | 2167–2262 | 96 | 追加・移動先 | 受理・診断／型・署名／判定・証明・上限／核・命令／accepted, outer, data-field |
| `refinement_check_in_dependent_arguments_matches_vm` | 2265–2454 | 190 | 追加・移動先 | 型・署名／value, function, reversed value |

### src/refinterp/value.rs

[crates/benitoite/src/refinterp/value.rs](../../../../../crates/benitoite/src/refinterp/value.rs)。参照インタプリタと VM の差分。433 行（+21/−3）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `equality_obeys_scalar_and_structural_rules` | 318–408 | 91 | 変更 | 関数名と本体を参照 |
| `shared_closure_captures_release_deep_values_iteratively` | 412–432 | 21 | 変更 | 関数名と本体を参照 |

### src/resolve/tests.rs

[crates/benitoite/src/resolve/tests.rs](../../../../../crates/benitoite/src/resolve/tests.rs)。字句・構文・名前解決・モジュール読込み。3660 行（+1368/−14）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `stdlib_source_and_table_contracts` | 384–718 | 335 | 変更 | 型・署名／効果・範囲／IO.File.closeWriter, Network.Http.requestOf, Network.Http.closeListener |
| `hidden_standard_library_name_has_no_make_public_help` | 905–917 | 13 | 変更 | E0330／main.bnt |
| `member_assists_respect_module_identity` | 2069–2087 | 19 | 変更 | E0303／main.bnt |
| `refinement_binder_rejects_same_parameter_name` | 2360–2376 | 17 | 追加・移動先 | E0341／受理・診断／判定・証明・上限 |
| `later_parameter_reference_is_rejected` | 2378–2396 | 19 | 追加・移動先 | E0342／受理・診断／判定・証明・上限 |
| `result_type_sees_all_parameters` | 2398–2424 | 27 | 追加・移動先 | 型・署名 |
| `refinement_in_annotation_sees_local_bindings` | 2426–2529 | 104 | 追加・移動先 | E0301, E0341／受理・診断 |
| `refinement_in_constant_and_constructor_field_is_resolved` | 2531–2651 | 121 | 追加・移動先 | E0301／受理・診断／型・署名／constructor field is not refined: {:?}, previous binder, first |
| `value_argument_application_is_resolved_in_context` | 2653–2751 | 99 | 追加・移動先 | E0342／受理・診断／型・署名／効果・範囲 |
| `alias_value_parameter_is_visible_in_body` | 2753–2813 | 61 | 追加・移動先 | E0341, E0346／受理・診断／型・署名／later, earlier, lambda |
| `record_field_refers_to_earlier_field` | 2815–2834 | 20 | 追加・移動先 | 型・署名 |
| `record_field_cannot_refer_to_later_field` | 2836–2853 | 18 | 追加・移動先 | E0343／受理・診断 |
| `refinement_binder_rejects_same_field_name` | 2855–2865 | 11 | 追加・移動先 | E0344／受理・診断 |
| `range_parameter_resolves_in_scoped_type_and_effect` | 2867–2940 | 74 | 追加・移動先 | 型・署名／効果・範囲 |
| `range_parameter_mixes_with_closed_atom` | 2942–3049 | 108 | 追加・移動先 | E0520／受理・診断／型・署名／効果・範囲 |
| `range_parameter_passes_to_alias` | 3051–3091 | 41 | 追加・移動先 | 型・署名 |
| `range_parameter_resolves_in_trait_method` | 3093–3139 | 47 | 追加・移動先 | 型・署名／効果・範囲 |
| `range_parameter_resolves_in_impl_method` | 3141–3188 | 48 | 追加・移動先 | 型・署名／効果・範囲 |
| `range_parameter_resolves_in_effect_operation` | 3190–3226 | 37 | 追加・移動先 | 型・署名／効果・範囲 |
| `range_parameter_is_rejected_on_data` | 3228–3248 | 21 | 追加・移動先 | E0345／受理・診断／record |
| `range_parameter_is_rejected_on_impl_head` | 3250–3260 | 11 | 追加・移動先 | E0345／受理・診断 |
| `generated_tester_is_visible_with_data` | 3262–3339 | 78 | 追加・移動先 | 型・署名／Circle |
| `tester_name_collision_is_an_error` | 3341–3387 | 47 | 追加・移動先 | E0306／受理・診断／型・署名 |
| `lambda_in_refinement_keeps_outer_parameter_scope` | 3389–3401 | 13 | 追加・移動先 | E0342／受理・診断 |
| `range_parameter_mixes_with_several_closed_atoms` | 3403–3471 | 69 | 追加・移動先 | 効果・範囲 |
| `alias_closed_range_argument_is_accepted` | 3473–3493 | 21 | 追加・移動先 | 受理・診断／型・署名 |
| `relative_effect_argument_is_rooted` | 3496–3536 | 41 | 追加・移動先 | E0520／受理・診断／型・署名／効果・範囲／判定・証明・上限 |
| `based_range_on_host_kind_is_rejected` | 3538–3558 | 21 | 追加・移動先 | E0520／受理・診断／{cwd}/x, {work}/out/**, {secrets} |
| `invalid_relative_argument_is_rejected` | 3560–3596 | 37 | 追加・移動先 | E0520／受理・診断／a/../b, a/./b, data/ |
| `nested_function_type_parameters_are_visible` | 3598–3660 | 63 | 追加・移動先 | E0341, E0342／受理・診断／型・署名 |

### src/runtime/heap/core/tests.rs

[crates/benitoite/src/runtime/heap/core/tests.rs](../../../../../crates/benitoite/src/runtime/heap/core/tests.rs)。ランタイム・VM・標準／外部操作。637 行（+2/−2）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `identity_and_immediates` | 188–237 | 50 | 変更 | 関数名と本体を参照 |

### src/runtime/heap/ctx.rs

[crates/benitoite/src/runtime/heap/ctx.rs](../../../../../crates/benitoite/src/runtime/heap/ctx.rs)。ランタイム・VM・標準／外部操作。1816 行（+14/−14）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `cell_writes_update_value_and_version_and_reject_other_kinds` | 1196–1226 | 31 | 変更 | 関数名と本体を参照 |

### src/runtime/heap/verification_tests.rs

[crates/benitoite/src/runtime/heap/verification_tests.rs](../../../../../crates/benitoite/src/runtime/heap/verification_tests.rs)。ランタイム・VM・標準／外部操作。341 行（+6/−6）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `random_reachability_matches_model_and_preserves_contents` | 126–317 | 192 | 変更 | 関数名と本体を参照 |
| `omitted_root_is_detected_without_reading_freed_memory` | 321–341 | 21 | 変更 | 関数名と本体を参照 |

### src/runtime/io/http/tests.rs

[crates/benitoite/src/runtime/io/http/tests.rs](../../../../../crates/benitoite/src/runtime/io/http/tests.rs)。ランタイム・VM・標準／外部操作。1584 行（+162/−18）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `shortage_retries_use_vm_timers_and_one_warning_in_both_modes` | 1104–1149 | 46 | 変更 | 受理・診断／型・署名／出力・終了／判定・証明・上限／核・命令 |
| `exchange_respond_twice_and_releasing_checks_precede_socket_access` | 1170–1332 | 163 | 変更 | 報告・交換出力／exchange |
| `closing_listener_wakes_parked_accept_without_waiting_for_retry_deadline` | 1429–1458 | 30 | 変更 | 受理・診断／型・署名／核・命令 |

### src/runtime/list.rs

[crates/benitoite/src/runtime/list.rs](../../../../../crates/benitoite/src/runtime/list.rs)。ランタイム・VM・標準／外部操作。1147 行（+192/−32）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `repeated_tails_share_nodes_and_match_vec` | 880–964 | 85 | 追加・移動先 | 関数名と本体を参照 |

### src/runtime/refine_check/tests.rs

[crates/benitoite/src/runtime/refine_check/tests.rs](../../../../../crates/benitoite/src/runtime/refine_check/tests.rs)。ランタイム・VM・標準／外部操作。1155 行（+1155/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `value_term_follows_lean_to_term` | 79–319 | 241 | 追加・移動先 | integer, integer8, integer16 |
| `environment_changes_the_result` | 321–358 | 38 | 追加・移動先 | 関数名と本体を参照 |
| `unobserved_slots_keep_counts` | 360–387 | 28 | 追加・移動先 | 関数名と本体を参照 |
| `counted_keys_match_lean_size` | 389–648 | 260 | 追加・移動先 | integer, data_integer, decimal_scale |
| `none_sort_layer_follows_closed_true` | 650–731 | 82 | 追加・移動先 | 型・署名／判定・証明・上限 |
| `environment_data_collection_is_converted` | 733–812 | 80 | 追加・移動先 | 関数名と本体を参照 |
| `recursive_values_follow_lean` | 814–1041 | 228 | 追加・移動先 | nest_accept, nest_nested_param_reject, record_tree |
| `outer_only_ignores_inner_layers` | 1043–1069 | 27 | 追加・移動先 | 関数名と本体を参照 |
| `unevaluable_predicate_is_false` | 1071–1117 | 47 | 追加・移動先 | missing_variable, wrong_sort, missing_field |
| `deep_list_does_not_grow_the_stack` | 1119–1155 | 37 | 追加・移動先 | 関数名と本体を参照 |

### src/runtime/report.rs

[crates/benitoite/src/runtime/report.rs](../../../../../crates/benitoite/src/runtime/report.rs)。ランタイム・VM・標準／外部操作。1744 行（+114/−17）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `external_refinement_report` | 754–840 | 87 | 追加・移動先 | R0602／受理・診断／型・署名／出力・終了／核・命令／報告・交換出力／main.bnt, x.wasm |

### src/runtime/run.rs

[crates/benitoite/src/runtime/run.rs](../../../../../crates/benitoite/src/runtime/run.rs)。ランタイム・VM・標準／外部操作。1993 行（+932/−36）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `path_env_is_fixed_once_from_entry` | 917–1055 | 139 | 追加・移動先 | 型・署名／出力・終了／valid, unset, missing-directory |
| `missing_home_leaves_home_unbound` | 1057–1132 | 76 | 追加・移動先 | 型・署名／missing-directory, dangling-link, valid |
| `program_without_home_runs_without_home` | 1134–1160 | 27 | 追加・移動先 | 型・署名／出力・終了 |
| `path_env_leaves_work_tmp_secrets_unbound` | 1162–1179 | 18 | 追加・移動先 | 型・署名 |
| `unbound_required_base_stops_before_main` | 1249–1370 | 122 | 追加・移動先 | R0302／型・署名／出力・終了／secrets |
| `missing_home_rejects_only_home_contracts` | 1372–1394 | 23 | 追加・移動先 | 関数名と本体を参照 |
| `unset_home_child_process_follows_required_bases` | 1396–1457 | 62 | 追加・移動先 | 型・署名／出力・終了／--exact, runtime::run::tests::unset_home_child_process_follows_required_bases |
| `root_cwd_are_always_ready` | 1459–1484 | 26 | 追加・移動先 | 型・署名 |

### src/runtime/run/tests/registered_bases.rs

[crates/benitoite/src/runtime/run/tests/registered_bases.rs](../../../../../crates/benitoite/src/runtime/run/tests/registered_bases.rs)。ランタイム・VM・標準／外部操作。281 行（+281/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `registered_run_input_preserves_entry_root_and_script_directory_snapshot` | 30–208 | 179 | 追加・移動先 | 関数名と本体を参照 |
| `registered_run_input_rejects_unresolvable_registrations` | 210–281 | 72 | 追加・移動先 | 関数名と本体を参照 |

### src/runtime/run/tests/test_entry.rs

[crates/benitoite/src/runtime/run/tests/test_entry.rs](../../../../../crates/benitoite/src/runtime/run/tests/test_entry.rs)。ランタイム・VM・標準／外部操作。340 行（+9/−9）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `test_functions_end_as_the_runner_table_requires` | 26–86 | 61 | 変更 | 出力・終了／resultError |

### src/runtime/sched/parts/tests.rs

[crates/benitoite/src/runtime/sched/parts/tests.rs](../../../../../crates/benitoite/src/runtime/sched/parts/tests.rs)。ランタイム・VM・標準／外部操作。397 行（+10/−1）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `dropping_runtime_does_not_wait_and_late_return_drops_resource` | 315–397 | 83 | 変更 | 型・署名 |

### src/syntax/lexer/tests.rs

[crates/benitoite/src/syntax/lexer/tests.rs](../../../../../crates/benitoite/src/syntax/lexer/tests.rs)。字句・構文・名前解決・モジュール読込み。1456 行（+2/−2）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `integer_literals` | 196–230 | 35 | 変更 | 受理・診断 |
| `disallowed_characters` | 672–749 | 78 | 変更 | E0103, E0104／受理・診断 |

### src/syntax/parser/effects.rs

[crates/benitoite/src/syntax/parser/effects.rs](../../../../../crates/benitoite/src/syntax/parser/effects.rs)。字句・構文・名前解決・モジュール読込み。1307 行（+25/−19）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `log_example_and_operation_restrictions` | 653–726 | 74 | 変更 | E0510／受理・診断／型・署名／効果・範囲／write(m: String) -> Unit uses Console.Write |
| `lazy_escape_and_try_operand_extent` | 1110–1173 | 64 | 変更 | E0218, E0235／受理・診断／効果・範囲／lazy f(return 1, _) end lazy, lazy_body, lazy f(try g(), _) end lazy |
| `extension_sequence_and_nesting_limits_use_default_thread_stack` | 1174–1240 | 67 | 変更 | E0208／受理・診断／with bindings, with {} do () end with |

### src/syntax/parser/header.rs

[crates/benitoite/src/syntax/parser/header.rs](../../../../../crates/benitoite/src/syntax/parser/header.rs)。字句・構文・名前解決・モジュール読込み。982 行（+339/−44）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `missing_header_end_preserves_the_next_item` | 618–650 | 33 | 変更 | E0214 |
| `limits_header_reports_exact_key_and_value_spans` | 684–807 | 124 | 追加・移動先 | E0201, E0902／受理・診断 |
| `limits_header_does_not_change_function_names_or_swallow_later_items` | 809–829 | 21 | 追加・移動先 | E0214 |
| `misplaced_headers_are_discarded_and_do_not_hide_the_next_declaration` | 831–857 | 27 | 変更 | E0252／受理・診断／import Benitoite.String |

### src/syntax/parser/items.rs

[crates/benitoite/src/syntax/parser/items.rs](../../../../../crates/benitoite/src/syntax/parser/items.rs)。字句・構文・名前解決・モジュール読込み。1999 行（+344/−36）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `record_field_refinement_is_parsed` | 1632–1667 | 36 | 追加・移動先 | 受理・診断／型・署名 |
| `standard_library_sources_parse_as_prelude` | 1810–1822 | 13 | 変更 | 受理・診断／効果・範囲 |
| `proof_steps_takes_one_positive_decimal_integer` | 1824–1916 | 93 | 追加・移動先 | E0201, E0802／受理・診断／型・署名／判定・証明・上限／{source}: {:?}, 0xffu8, 0b1010u16 |
| `external_header_rules_and_body_recovery` | 1931–1998 | 68 | 変更 | E0233, E0802, E0809, E0810, E0811, E0813, E0814／受理・診断／型・署名／効果・範囲／{source}: {:?} |

### src/syntax/parser/mod.rs

[crates/benitoite/src/syntax/parser/mod.rs](../../../../../crates/benitoite/src/syntax/parser/mod.rs)。字句・構文・名前解決・モジュール読込み。3276 行（+366/−36）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `lambda_result_refinement_on_next_line_parses` | 1498–1562 | 65 | 追加・移動先 | E0201／受理・診断／{source}: {:?}, lambda() -> Integer{v \| v < n} return n |
| `nodes_cover_their_tokens_and_have_distinct_ids_across_files` | 2253–2323 | 71 | 変更 | 受理・診断／型・署名／効果・範囲／{source}: {:?} |
| `brace_after_expression_keeps_line_breaks` | 2470–2501 | 32 | 追加・移動先 | E0201, E0212／受理・診断／{source}: {:?} |

### src/syntax/parser/patterns_ext.rs

[crates/benitoite/src/syntax/parser/patterns_ext.rs](../../../../../crates/benitoite/src/syntax/parser/patterns_ext.rs)。字句・構文・名前解決・モジュール読込み。652 行（+4/−4）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `guard_context_requires_parenthesized_if_and_restores_escape` | 453–504 | 52 | 変更 | E0201, E0218, E0241／受理・診断／{src}: {:?} |

### src/syntax/parser/traits.rs

[crates/benitoite/src/syntax/parser/traits.rs](../../../../../crates/benitoite/src/syntax/parser/traits.rs)。字句・構文・名前解決・モジュール読込み。699 行（+212/−7）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `trait_parameters_supertraits_and_method_signatures` | 279–332 | 54 | 変更 | 受理・診断／型・署名／Monoid[T: Semigroup], Traversable[F[_]: Functor & M.Foldable] |
| `implementation_method_proof_steps_keep_the_attribute_and_doc` | 368–393 | 26 | 追加・移動先 | 受理・診断／判定・証明・上限 |
| `method_attribute_diagnostics` | 395–446 | 52 | 追加・移動先 | E0801, E0802, E0807／受理・診断／型・署名／implement C[Integer], end implement, an implementation method |
| `method_proof_steps_errors_preserve_value_and_body_rules` | 458–561 | 104 | 追加・移動先 | E0201, E0214, E0802, E0803／受理・診断／効果・範囲／判定・証明・上限／implement C[Integer], end implement, {src}: {:?} |

### src/syntax/parser/types.rs

[crates/benitoite/src/syntax/parser/types.rs](../../../../../crates/benitoite/src/syntax/parser/types.rs)。字句・構文・名前解決・モジュール読込み。2144 行（+1293/−82）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `refinement_after_named_type_is_parsed` | 1156–1215 | 60 | 追加・移動先 | 型・署名 |
| `refinement_inside_list_and_function_types_is_parsed` | 1217–1268 | 52 | 追加・移動先 | 型・署名 |
| `multiline_refinement_is_parsed` | 1270–1321 | 52 | 追加・移動先 | 受理・診断／型・署名／{with_next}: {:?} |
| `brace_after_bind_annotation_keeps_e0212_hint` | 1323–1356 | 34 | 追加・移動先 | E0212／受理・診断 |
| `refinement_without_binder_is_a_syntax_error` | 1358–1390 | 33 | 追加・移動先 | E0201／受理・診断／型・署名／Integer{0 < x}, expected a lowercase name, found an integer literal, {source}: {:?} |
| `alias_value_parameters_follow_type_parameters` | 1468–1527 | 60 | 追加・移動先 | E0201／受理・診断／型・署名／判定・証明・上限／expected one value parameter: {source}: {:?}, {source}: {:?} |
| `value_arguments_use_call_rules` | 1529–1666 | 138 | 追加・移動先 | E0204, E0449, E0450／受理・診断／型・署名 |
| `range_parameter_mixes_with_closed_atom_in_brackets` | 1668–1744 | 77 | 追加・移動先 | 型・署名／効果・範囲／{source}: {:?} |
| `range_parameter_declares_its_kind` | 1746–1806 | 61 | 追加・移動先 | E0201／受理・診断／型・署名／expected one range parameter: {source}: {:?}, {source}: {:?} |
| `missing_range_keyword_gets_a_fix` | 1808–1863 | 56 | 追加・移動先 | E0222／受理・診断／型・署名／{source}: {:?}, {fixed}: {:?} |
| `missing_range_keyword_on_a_type_declaration_points_to_range_declarations` | 1865–1903 | 39 | 追加・移動先 | E0345, E0425／受理・診断／型・署名／効果・範囲／{source}: {:?}, declare `range R: path` on a function or type alias that uses this type |
| `invalid_effect_group_stays_one_effect` | 1905–1932 | 28 | 追加・移動先 | 効果・範囲 |
| `prepared_named_function_type_formats_from_each_label` | 2026–2066 | 41 | 変更 | 受理・診断／型・署名 |

### src/typeck/check_plan_view.rs

[crates/benitoite/src/typeck/check_plan_view.rs](../../../../../crates/benitoite/src/typeck/check_plan_view.rs)。型検査・証明・効果。338 行（+338/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `data_field_refinement_reaches_plan_from_source` | 126–150 | 25 | 追加・移動先 | 関数名と本体を参照 |
| `record_top_field_refinement_follows_lean_condecl` | 152–189 | 38 | 追加・移動先 | 型・署名 |
| `environment_shapes_follow_variable_types` | 191–241 | 51 | 追加・移動先 | 型・署名 |
| `function_type_parameter_is_unobserved` | 243–293 | 51 | 追加・移動先 | E0469／main.bnt |
| `rigid_and_applied_types_are_unobserved` | 295–337 | 43 | 追加・移動先 | 型・署名／効果・範囲／rigid, applied |

### src/typeck/consts.rs

[crates/benitoite/src/typeck/consts.rs](../../../../../crates/benitoite/src/typeck/consts.rs)。型検査・証明・効果。1958 行（+64/−30）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `single_value_limits_allow_the_boundary_and_reject_the_next_size` | 1776–1820 | 45 | 変更 | 型・署名 |
| `duplicate_key_warning_stops_at_the_second_key_when_budget_is_exhausted` | 1844–1872 | 29 | 変更 | W0403／型・署名 |
| `spread_list_checks_the_length_after_expansion` | 1874–1902 | 29 | 変更 | 型・署名 |
| `interpolation_counts_the_output_once` | 1936–1957 | 22 | 変更 | 型・署名 |

### src/typeck/decls.rs

[crates/benitoite/src/typeck/decls.rs](../../../../../crates/benitoite/src/typeck/decls.rs)。型検査・証明・効果。4237 行（+2937/−274）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `every_builtin_type_has_an_explicit_sort_class` | 4221–4236 | 16 | 追加・移動先 | 型・署名 |

### src/typeck/effects/tests.rs

[crates/benitoite/src/typeck/effects/tests.rs](../../../../../crates/benitoite/src/typeck/effects/tests.rs)。型検査・証明・効果。1892 行（+429/−12）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `lazy_resources_and_taskgroup_placement` | 434–501 | 68 | 変更 | E0402, E0443, E0501, E0503, E0505／型・署名／the lazy type is missing: {:#?} |
| `same_effect_with_distinct_ranges_is_accepted` | 647–723 | 77 | 追加・移動先 | E0419, E0520／効果・範囲／distinct paths, distinct bases, secrets and path |
| `distinct_range_atoms_are_covered_one_by_one` | 725–775 | 51 | 追加・移動先 | E0519／R alone, File.Read[R], bind _ <- File.readTextIn(path: a) |
| `based_clause_range_follows_boundary_rule` | 1634–1692 | 59 | 追加・移動先 | E0519／受理・診断／判定・証明・上限／based cannot cover rigid clause, same base stays fixed, different base stays different |
| `clause_range_covered_by_top_only_at_boundary` | 1697–1724 | 28 | 追加・移動先 | E0519／closed context, open context |
| `lambda_top_effect_in_clause_body_is_rejected` | 1730–1749 | 20 | 追加・移動先 | E0519 |
| `lambda_clause_effect_in_clause_body_is_accepted` | 1756–1775 | 20 | 追加・移動先 | E0520 |
| `outer_function_range_is_not_covered_by_top` | 1779–1792 | 14 | 追加・移動先 | E0519 |
| `inner_boundary_does_not_cover_outer_clause_range` | 1798–1808 | 11 | 追加・移動先 | E0519／効果・範囲 |
| `own_clause_range_in_top_lambda_is_accepted` | 1813–1818 | 6 | 追加・移動先 | 効果・範囲 |
| `nested_clause_reads_outer_clause_range_without_lambda` | 1823–1828 | 6 | 追加・移動先 | 効果・範囲 |
| `clause_range_does_not_escape_to_result` | 1833–1848 | 16 | 追加・移動先 | E0401／効果・範囲 |
| `environment_handler_does_not_remove_path_bases_effect` | 1851–1854 | 4 | 追加・移動先 | 関数名と本体を参照 |
| `issuer_keeps_label_even_without_path_bases_call` | 1856–1861 | 6 | 追加・移動先 | 関数名と本体を参照 |

### src/typeck/interval/tests.rs

[crates/benitoite/src/typeck/interval/tests.rs](../../../../../crates/benitoite/src/typeck/interval/tests.rs)。型検査・証明・効果。1250 行（+99/−2）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `refined_values_follow_lean_type_adapter` | 659–746 | 88 | 追加・移動先 | E0474／型・署名／判定・証明・上限 |

### src/typeck/interval/tests/call_budget.rs

[crates/benitoite/src/typeck/interval/tests/call_budget.rs](../../../../../crates/benitoite/src/typeck/interval/tests/call_budget.rs)。型検査・証明・効果。69 行（+69/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `direct_call_budget_respects_primitive_range_arguments` | 8–69 | 62 | 追加・移動先 | 型・署名 |

### src/typeck/interval/tests/range_calls.rs

[crates/benitoite/src/typeck/interval/tests/range_calls.rs](../../../../../crates/benitoite/src/typeck/interval/tests/range_calls.rs)。型検査・証明・効果。773 行（+2/−2）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `range_projection_matches_lean_bounds_and_following_arithmetic` | 506–580 | 75 | 変更 | 効果・範囲／-9223372036854775808, 9223372036854775807 |
| `range_projection_does_not_warn_on_error_reversed_or_out_of_range` | 756–773 | 18 | 変更 | 効果・範囲 |

### src/typeck/pattern_ext.rs

[crates/benitoite/src/typeck/pattern_ext.rs](../../../../../crates/benitoite/src/typeck/pattern_ext.rs)。型検査・証明・効果。1613 行（+56/−13）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `extensible_source_patterns_keep_package_and_nested_context` | 731–1059 | 329 | 変更 | E0401, E0412, E0601, E0602, E0607, E0608／型・署名／known, Types.Kind, alias |

### src/typeck/scope/accept_tests.rs

[crates/benitoite/src/typeck/scope/accept_tests.rs](../../../../../crates/benitoite/src/typeck/scope/accept_tests.rs)。型検査・証明・効果。445 行（+148/−9）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `at_known_invalid_pattern_is_reported` | 78–96 | 19 | 追加・移動先 | E0459／判定・証明・上限／invalid based pattern |
| `at_known_invalid_target_is_reported` | 98–116 | 19 | 追加・移動先 | E0460／判定・証明・上限／invalid home target |
| `at_absolute_outside_is_reported` | 118–145 | 28 | 追加・移動先 | E0462／component boundary, exact excludes child |
| `at_based_pattern_is_not_reported_as_outside` | 147–181 | 35 | 追加・移動先 | E0462／absolute outside |
| `selected_range_and_acceptance_distinguish_known_unknown_missing_and_unselected` | 183–241 | 59 | 変更 | 判定・証明・上限 |
| `final_run_budget_keeps_literals_and_the_completed_preorder` | 243–276 | 34 | 変更 | 関数名と本体を参照 |
| `pipe_right_requires_top_even_when_the_left_is_a_pattern_literal` | 278–292 | 15 | 変更 | 関数名と本体を参照 |
| `numbering_limit_requires_top_for_every_rule_including_literal_checks` | 391–445 | 55 | 変更 | 関数名と本体を参照 |

### src/typeck/scope/local_tests.rs

[crates/benitoite/src/typeck/scope/local_tests.rs](../../../../../crates/benitoite/src/typeck/scope/local_tests.rs)。型検査・証明・効果。1012 行（+182/−8）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `saved_result_ok_and_error_match_independent_scope_lower_records` | 107–166 | 60 | 変更 | 型・署名 |
| `checks_read_only_literals_and_direct_const_chains_with_typed_integers` | 240–347 | 108 | 変更 | E0459, E0461／効果・範囲 |
| `budget_forgetting_keeps_positions_and_literal_conditions` | 614–690 | 77 | 変更 | 型・署名 |
| `legacy_and_at_runs_keep_separate_budgets` | 850–917 | 68 | 追加・移動先 | 判定・証明・上限 |
| `at_run_counts_ok_arms_inside_an_expression_with` | 923–965 | 43 | 追加・移動先 | 関数名と本体を参照 |
| `at_run_costs_follow_the_lean_traversal_of_expression_forms` | 971–1012 | 42 | 追加・移動先 | walk-ctor-arg, walk-partial, walk-call-arg |

### src/typeck/scope/tests.rs

[crates/benitoite/src/typeck/scope/tests.rs](../../../../../crates/benitoite/src/typeck/scope/tests.rs)。型検査・証明・効果。646 行（+21/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `check_path_at_is_registered` | 628–646 | 19 | 追加・移動先 | 関数名と本体を参照 |

### src/typeck/scope/warnings.rs

[crates/benitoite/src/typeck/scope/warnings.rs](../../../../../crates/benitoite/src/typeck/scope/warnings.rs)。型検査・証明・効果。200 行（+200/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `lean_examples_separate_base_difference_from_outside_all_envs` | 132–167 | 36 | 追加・移動先 | data/**, data/in.txt |
| `warning_needs_two_known_bases_and_separates_outside_all_envs` | 172–199 | 28 | 追加・移動先 | 関数名と本体を参照 |

### src/typeck/scope/warnings_mapped_tests.rs

[crates/benitoite/src/typeck/scope/warnings_mapped_tests.rs](../../../../../crates/benitoite/src/typeck/scope/warnings_mapped_tests.rs)。型検査・証明・効果。267 行（+267/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `lean_text_examples_match_the_mapped_only_judgement` | 33–57 | 25 | 追加・移動先 | ::ffff:192.0.2.1, ::ffff:192.0.2.1/128, ::ffff:192.0.2.0/120 |
| `lean_numeric_examples_and_constructor_invariants` | 62–108 | 47 | 追加・移動先 | 関数名と本体を参照 |
| `warnings_point_at_each_original_specification` | 145–177 | 33 | 追加・移動先 | 関数名と本体を参照 |
| `constant_patterns_show_their_declarations` | 180–208 | 29 | 追加・移動先 | W0405 |
| `one_warning_for_each_original_element` | 212–253 | 42 | 追加・移動先 | W0405 |
| `broader_names_ipv4_and_unknown_patterns_are_not_reported` | 256–267 | 12 | 追加・移動先 | 関数名と本体を参照 |

### src/typeck/scoped_calls_tests.rs

[crates/benitoite/src/typeck/scoped_calls_tests.rs](../../../../../crates/benitoite/src/typeck/scoped_calls_tests.rs)。型検査・証明・効果。2752 行（+2335/−1）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `different_bases_are_not_identified_even_when_equal` | 63–150 | 88 | 追加・移動先 | E0519／受理・診断／型・署名／効果・範囲／判定・証明・上限／equal resolution, different bases, {root}/data/a, absolute destination |
| `split_cover_is_not_inferred` | 154–192 | 39 | 追加・移動先 | E0519／受理・診断／判定・証明・上限／split ports, whole in second atom |
| `based_index_reaches_typed_effect` | 196–278 | 83 | 追加・移動先 | E0520／受理・診断／型・署名／効果・範囲／data/**, {cwd}/out/**, based-index.bnt |
| `single_target_io_uses_argument_or_expected_input_and_defaults_to_top` | 391–460 | 70 | 変更 | 型・署名／効果・範囲 |
| `top_caller_with_range_variable_follows_lean` | 701–738 | 38 | 追加・移動先 | 受理・診断／判定・証明・上限／top does not cover the caller's range variable, the caller's range variable covers itself |
| `match_binding_to_open_builtin_follows_o074` | 744–788 | 45 | 追加・移動先 | a Top scrutinee does not give the caller's range, a fixed caller scope does not cover the arm binding's range variable, Top uses does not cover the arm binding's range variable |
| `call_result_to_open_builtin_follows_o074` | 793–853 | 61 | 追加・移動先 | 関数名と本体を参照 |
| `at_literal_pattern_selects_based_index` | 874–922 | 49 | 追加・移動先 | E0459／型・署名／data/**, {cwd}/data/** |
| `at_dynamic_pattern_uses_expected_index` | 924–1014 | 91 | 追加・移動先 | E0401／型・署名／return annotation, pattern, binding annotation |
| `at_dynamic_pattern_without_expectation_is_top` | 1016–1031 | 16 | 追加・移動先 | checkPathInAt |
| `legacy_dynamic_pattern_rule_is_unchanged` | 1033–1049 | 17 | 追加・移動先 | E0519／checkPathIn |
| `legacy_check_path_in_rejects_based_bound` | 1053–1120 | 68 | 追加・移動先 | E0520／受理・診断／判定・証明・上限 |
| `legacy_check_path_rejects_relative_literal` | 1122–1169 | 48 | 追加・移動先 | E0459, E0460／relative pattern, data/**, /data/a |
| `legacy_check_stays_pure` | 1171–1222 | 52 | 追加・移動先 | 効果・範囲 |
| `at_requires_path_bases_argument` | 1224–1251 | 28 | 追加・移動先 | 受理・診断／型・署名／判定・証明・上限 |
| `at_value_projected_inside_expression` | 1253–1552 | 300 | 追加・移動先 | E0519／受理・診断／型・署名／判定・証明・上限／constructor argument, Result.Ok(Scope.pathInValue(path: value)), match inside constructor |
| `at_projection_and_widening_preserve_provenance_and_base` | 1554–1663 | 110 | 追加・移動先 | E0519／判定・証明・上限／literal projection, dynamic projection, pattern |
| `at_range_variable_index_projection_and_widening` | 1665–1810 | 146 | 追加・移動先 | E0519／受理・診断／効果・範囲／判定・証明・上限／projection, same variable widening, top widening |
| `legacy_check_path_in_range_variable_index` | 1812–1847 | 36 | 追加・移動先 | E0519／受理・診断／判定・証明・上限 |
| `range_parameter_from_expected_result_type` | 1850–2143 | 294 | 追加・移動先 | E0401, E0474, E0519／受理・診断／型・署名／効果・範囲／判定・証明・上限／annotation, return, return checkUnder(bases: bases, path: path) |
| `top_required_conflicts_are_reported_as_scope_rejections` | 2150–2253 | 104 | 追加・移動先 | E0519／型・署名／判定・証明・上限／budget, budgetExceeded, the scope selected for this call is Top (all targets) |
| `deferred_scope_rejections_fall_back_without_hiding_user_errors` | 2259–2321 | 63 | 追加・移動先 | E0401, E0519／string-sum |
| `clause_argument_projection_is_reported_as_unknown_source` | 2327–2373 | 47 | 追加・移動先 | E0519／型・署名／the annotated scope is `[R]`, the scope selected for this call is Top (all targets), this call is in `sample` |
| `scope_data_matches_the_start_version_fields` | 2381–2752 | 372 | 追加・移動先 | E0519／型・署名／効果・範囲／判定・証明・上限／報告・交換出力／requiredUpperBound: {}, knownUpperBound: {}, clause-argument |

### src/typeck/tests.rs

[crates/benitoite/src/typeck/tests.rs](../../../../../crates/benitoite/src/typeck/tests.rs)。型検査・証明・効果。2536 行（+416/−7）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `path_bases_cannot_be_forged` | 29–32 | 4 | 追加・移動先 | 関数名と本体を参照 |
| `at_detail_is_constructible_but_not_checkable` | 34–37 | 4 | 追加・移動先 | 関数名と本体を参照 |
| `selected_body_proof_steps_at_the_low_level_entry` | 45–80 | 36 | 追加・移動先 | 判定・証明・上限／main.bnt |
| `selected_body_proof_steps_survive_handler_reinference` | 84–134 | 51 | 追加・移動先 | 効果・範囲／判定・証明・上限 |
| `unreachable_statements_are_reported_once_per_block_in_effect_children` | 1066–1092 | 27 | 変更 | E0439／効果・範囲 |
| `unreachable_statements_are_reported_once_per_block` | 1093–1111 | 19 | 変更 | E0439 |
| `new_forms_stop_type_checking_with_a_diagnostic` | 2239–2448 | 210 | 追加・移動先 | E0474, E0479／受理・診断／型・署名／refined bind annotation, E0474, call argument with refinement |
| `path_bases_has_no_equality_key_or_show` | 2451–2470 | 20 | 追加・移動先 | E0406, E0422, E0423, E0705 |
| `path_bases_has_no_constructor` | 2472–2479 | 8 | 追加・移動先 | E0304 |
| `at_failure_is_exhaustive` | 2482–2511 | 30 | 追加・移動先 | E0303, E0601／受理・診断／missing StaticIndex, no OutsideScope |
| `refinement_check_result_comes_from_expected_type` | 2513–2516 | 4 | 追加・移動先 | 関数名と本体を参照 |
| `refinement_check_needs_annotation_when_ambiguous` | 2518–2521 | 4 | 追加・移動先 | 関数名と本体を参照 |
| `refinement_check_through_try_and_map_error` | 2523–2526 | 4 | 追加・移動先 | 関数名と本体を参照 |
| `refinement_check_rejects_unrelated_target` | 2528–2531 | 4 | 追加・移動先 | 関数名と本体を参照 |
| `refinement_check_widens_refined_input` | 2533–2536 | 4 | 追加・移動先 | 関数名と本体を参照 |

### src/typeck/tests/diagnostics_batch4.rs

[crates/benitoite/src/typeck/tests/diagnostics_batch4.rs](../../../../../crates/benitoite/src/typeck/tests/diagnostics_batch4.rs)。型検査・証明・効果。298 行（+15/−2）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `same_named_types_use_one_qualification_table` | 199–298 | 100 | 変更 | E0401, E0514／型・署名／効果・範囲／List[B.Box], List[A.Box], expected `List[B.Box]`, found `List[A.Box]` |

### src/typeck/tests/refine_check.rs

[crates/benitoite/src/typeck/tests/refine_check.rs](../../../../../crates/benitoite/src/typeck/tests/refine_check.rs)。型検査・証明・効果。14427 行（+14427/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `decompose_follows_lean_le_rules` | 104–231 | 128 | 追加・移動先 | introduce, refine, map value |
| `function_positions_follow_f3` | 233–479 | 247 | 追加・移動先 | 型・署名／効果・範囲／argument: F I U ≤ F R U, argument: F R U ≤ F I U, result: F U R ≤ F U I |
| `function_position_notes_follow_f3` | 492–824 | 333 | 追加・移動先 | E0474／型・署名／効果・範囲／in type argument {index} of `{}`, which is checked in the {} direction, required by type argument {index} of `{}`, which must be equal, argument reversed |
| `two_parameter_result_leaf_uses_inner_binder` | 826–879 | 54 | 追加・移動先 | 関数名と本体を参照 |
| `data_type_arguments_follow_variance` | 881–1047 | 167 | 追加・移動先 | 型・署名／判定・証明・上限／covariant, covariant reverse, contravariant |
| `builtin_variances_match_d14` | 1049–1151 | 103 | 追加・移動先 | 型・署名／missing row for {} |
| `site_query_shifts_across_nested_function_type` | 1153–1217 | 65 | 追加・移動先 | 型・署名／効果・範囲 |
| `annotation_with_matching_refinement_is_accepted` | 1263–1279 | 17 | 追加・移動先 | 判定・証明・上限 |
| `literal_satisfying_refinement_is_accepted` | 1281–1294 | 14 | 追加・移動先 | 判定・証明・上限 |
| `literal_violating_refinement_is_e0474` | 1296–1319 | 24 | 追加・移動先 | E0474 |
| `value_route_needs_base_fit` | 1321–1346 | 26 | 追加・移動先 | E0474 |
| `unbound_local_query_is_a_query_failure` | 1348–1369 | 22 | 追加・移動先 | 関数名と本体を参照 |
| `steps_exhausted_is_e0475` | 1371–1390 | 20 | 追加・移動先 | E0475／判定・証明・上限 |
| `only_proved_accepts` | 1392–1430 | 39 | 追加・移動先 | 判定・証明・上限／proved, refuted, unproved |
| `results_align_with_obligations` | 1432–1474 | 43 | 追加・移動先 | E0474／判定・証明・上限 |
| `named_reordered_slot_obligation_stays_pending` | 1476–1540 | 65 | 追加・移動先 | E0474 |
| `named_reordered_dependent_call_is_decided` | 1542–1580 | 39 | 追加・移動先 | E0474／判定・証明・上限 |
| `named_argument_slots_keep_nested_function_depth` | 1582–1628 | 47 | 追加・移動先 | 関数名と本体を参照 |
| `nested_function_parameter_is_not_mapped_to_outer_slot` | 1677–1751 | 75 | 追加・移動先 | E0474／{}: {outcome:#?}, {}: {:#?}, {}: {diagnostics:#?} |
| `nested_function_result_is_not_mapped_to_last_slot` | 1753–1797 | 45 | 追加・移動先 | 型・署名／効果・範囲 |
| `nested_function_refers_to_outer_value_and_own_parameter` | 1799–1839 | 41 | 追加・移動先 | 関数名と本体を参照 |
| `source_only_parameter_refinement_is_rejected` | 1845–1869 | 25 | 追加・移動先 | E0474 |
| `list_forget_is_accepted` | 1871–1884 | 14 | 追加・移動先 | 判定・証明・上限 |
| `reference_is_invariant` | 1886–1912 | 27 | 追加・移動先 | E0401, E0474 |
| `nested_list_refinement_is_decided` | 1914–1948 | 35 | 追加・移動先 | E0474／判定・証明・上限 |
| `function_argument_contravariance_is_decided` | 1950–1992 | 43 | 追加・移動先 | E0474／判定・証明・上限 |
| `data_covariance_is_decided` | 1994–2033 | 40 | 追加・移動先 | E0474／判定・証明・上限 |
| `no_pending_for_decomposition` | 2035–2067 | 33 | 追加・移動先 | 関数名と本体を参照 |
| `route_combinations_prefer_internal_failures` | 2069–2146 | 78 | 追加・移動先 | 型・署名／判定・証明・上限／type not-proved is primary, query failure is not hidden by not-proved, type not-proved wins over value mismatch |
| `dependent_binder_does_not_escape_through_type_variable` | 2148–2173 | 26 | 追加・移動先 | E0401, E0474 |
| `dependent_binder_escape_to_depth_zero_is_rejected` | 2175–2195 | 21 | 追加・移動先 | E0474 |
| `annotated_binding_flows_to_weaker_return` | 2197–2223 | 27 | 追加・移動先 | E0401, E0474／型・署名／判定・証明・上限 |
| `mismatch_is_not_reported_after_type_error` | 2225–2264 | 40 | 追加・移動先 | E0401, E0474／受理・診断 |
| `refined_constant_is_decided` | 2266–2366 | 101 | 追加・移動先 | E0474／型・署名／判定・証明・上限／E_Const/E_Refine: 値の項 1 について 0 < 1 を閉じた評価で証明する, E_Const/E_Refine: 値の項 0 は 0 < 0 を満たさないので classify は proved にしない |
| `literal_argument_satisfies_refined_parameter` | 2540–2581 | 42 | 追加・移動先 | E0474／判定・証明・上限 |
| `named_reordered_literal_call_is_decided` | 2583–2625 | 43 | 追加・移動先 | E0474／判定・証明・上限 |
| `list_literal_elements_satisfy_refined_element` | 2627–2677 | 51 | 追加・移動先 | E0474／判定・証明・上限 |
| `record_field_literals_are_related` | 2679–2726 | 48 | 追加・移動先 | E0474／判定・証明・上限 |
| `slots_of_different_calls_are_distinct` | 2728–2787 | 60 | 追加・移動先 | E0474 |
| `slot_type_and_obligation_share_relation` | 2789–2843 | 55 | 追加・移動先 | E0474 |
| `float_argument_relation_follows_lean` | 2845–2927 | 83 | 追加・移動先 | E0474, E0475／判定・証明・上限 |
| `owner_constructor_order_is_preserved` | 2929–2960 | 32 | 追加・移動先 | 関数名と本体を参照 |
| `dependent_local_arguments_are_related` | 2962–3011 | 50 | 追加・移動先 | E0474／判定・証明・上限 |
| `pipe_left_operand_is_related` | 3013–3045 | 33 | 追加・移動先 | E0474／判定・証明・上限 |
| `list_spread_is_not_specialized` | 3047–3070 | 24 | 追加・移動先 | E0474／判定・証明・上限 |
| `list_non_value_elements_are_checked_against_destination` | 3072–3101 | 30 | 追加・移動先 | E0474／判定・証明・上限 |
| `long_positive_literal_list_is_accepted` | 3103–3131 | 29 | 追加・移動先 | E0474, E0475／判定・証明・上限 |
| `list_and_call_args_do_not_remain_in_later_contexts` | 3133–3152 | 20 | 追加・移動先 | 判定・証明・上限 |
| `record_fields_do_not_grow_later_contexts` | 3154–3180 | 27 | 追加・移動先 | 判定・証明・上限 |
| `relation_type_is_not_shown_in_diagnostics` | 3182–3203 | 22 | 追加・移動先 | E0401／型・署名 |
| `unannotated_let_literal_is_related` | 3313–3371 | 59 | 追加・移動先 | E0474／型・署名 |
| `unannotated_let_alias_keeps_relation` | 3373–3427 | 55 | 追加・移動先 | E0474／型・署名 |
| `let_relation_excluded_sites` | 3429–3486 | 58 | 追加・移動先 | E0474／型・署名／annotation, non-value, pattern |
| `let_relation_shadow` | 3488–3563 | 76 | 追加・移動先 | E0474 |
| `many_bindings_do_not_exhaust_the_proof_steps` | 3565–3588 | 24 | 追加・移動先 | 判定・証明・上限 |
| `let_relation_float` | 3590–3671 | 82 | 追加・移動先 | E0475／判定・証明・上限 |
| `range_binding_relation_applies_only_to_its_value` | 3861–3884 | 24 | 追加・移動先 | E0474 |
| `range_binding_relation_keeps_slot_argument_checks` | 3886–3911 | 26 | 追加・移動先 | E0474 |
| `closing_result_types_keeps_binding_relations_separate` | 3913–3935 | 23 | 追加・移動先 | E0474 |
| `handler_clause_binding_relation_applies_only_to_its_value` | 3937–3962 | 26 | 追加・移動先 | E0474／効果・範囲 |
| `dependent_result_checked_under_call_context` | 3964–4009 | 46 | 追加・移動先 | E0474／判定・証明・上限 |
| `escaping_dependent_result_follows_j_r10b_1a` | 4011–4065 | 55 | 追加・移動先 | E0474／型・署名／判定・証明・上限 |
| `dependent_result_closes_on_every_call_route` | 4095–4217 | 123 | 追加・移動先 | E0474／型・署名／判定・証明・上限 |
| `dependent_result_reordering_and_non_value_arguments` | 4219–4249 | 31 | 追加・移動先 | E0474／型・署名／判定・証明・上限 |
| `dependent_result_names_the_nested_call_context` | 4251–4285 | 35 | 追加・移動先 | E0474／型・署名／判定・証明・上限 |
| `dependent_result_nested_positions_drop_the_slot` | 4287–4329 | 43 | 追加・移動先 | E0474／型・署名 |
| `close_call_result_drops_slots_inside_function_types` | 4331–4377 | 47 | 追加・移動先 | 型・署名／効果・範囲 |
| `outer_value_images_are_not_reapplied` | 4384–4415 | 32 | 追加・移動先 | 型・署名 |
| `named_call_result_flows_to_annotation` | 4442–4483 | 42 | 追加・移動先 | E0401, E0474／判定・証明・上限 |
| `named_dependent_result_flows_to_annotation` | 4485–4526 | 42 | 追加・移動先 | E0474／判定・証明・上限 |
| `named_dependent_result_slot_order` | 4528–4632 | 105 | 追加・移動先 | E0474 |
| `named_call_result_group_a_annotation` | 4634–4685 | 52 | 追加・移動先 | E0401, E0474／判定・証明・上限 |
| `named_call_result_proof_steps_do_not_grow_with_arity` | 4687–4720 | 34 | 追加・移動先 | E0475／型・署名 |
| `positional_call_result_flows_to_annotation` | 4722–4767 | 46 | 追加・移動先 | E0401, E0474／判定・証明・上限 |
| `positional_dependent_result_is_kept` | 4769–4809 | 41 | 追加・移動先 | E0474／判定・証明・上限 |
| `function_value_call_is_decided` | 4828–4916 | 89 | 追加・移動先 | E0401, E0474／型・署名 |
| `pipe_inserts_left_at_position_zero` | 4918–5002 | 85 | 追加・移動先 | E0474 |
| `method_call_arguments_are_decided` | 5004–5065 | 62 | 追加・移動先 | E0474 |
| `operator_results_carry_precise_relations` | 5067–5117 | 51 | 追加・移動先 | 型・署名 |
| `partial_application_dependent_result` | 5122–5201 | 80 | 追加・移動先 | E0474／型・署名／判定・証明・上限 |
| `partial_application_fixed_argument_is_checked` | 5206–5306 | 101 | 追加・移動先 | E0474／型・署名／判定・証明・上限 |
| `join_of_equal_refinements_keeps_refinement` | 5327–5342 | 16 | 追加・移動先 | 関数名と本体を参照 |
| `join_of_comparable_refinements_takes_weaker` | 5344–5363 | 20 | 追加・移動先 | 関数名と本体を参照 |
| `join_implication_uses_the_body_proof_budget` | 5367–5417 | 51 | 追加・移動先 | 受理・診断／型・署名 |
| `join_of_incomparable_refinements_forgets` | 5419–5438 | 20 | 追加・移動先 | 関数名と本体を参照 |
| `annotated_join_checks_each_source` | 5440–5483 | 44 | 追加・移動先 | E0474 |
| `join_does_not_make_first_branch_the_target` | 5485–5518 | 34 | 追加・移動先 | E0474 |
| `handler_join_uses_same_rule` | 5520–5547 | 28 | 追加・移動先 | E0474／効果・範囲 |
| `join_of_completed_value_bindings` | 5549–5569 | 21 | 追加・移動先 | 関数名と本体を参照 |
| `join_obligations_do_not_grow_with_arity_or_nesting` | 5571–5620 | 50 | 追加・移動先 | E0475／型・署名 |
| `join_of_ranges_and_refinements_widens_ranges_to_top` | 5677–5723 | 47 | 追加・移動先 | 型・署名 |
| `join_of_ranges_and_refinements_does_not_accept_wrong_annotations` | 5725–5758 | 34 | 追加・移動先 | E0401, E0474 |
| `lambda_parameter_gets_expected_refinement` | 5765–5824 | 60 | 追加・移動先 | E0474／判定・証明・上限 |
| `lambda_result_obligation_is_not_refl` | 5831–5911 | 81 | 追加・移動先 | E0474／判定・証明・上限 |
| `function_value_flow_uses_f3` | 5919–6012 | 94 | 追加・移動先 | E0474／判定・証明・上限 |
| `partial_hole_refinement_reading_fixed_argument_is_checked` | 6020–6074 | 55 | 追加・移動先 | E0474, E0476／判定・証明・上限 |
| `partial_fixed_refinement_reading_hole_is_not_internal` | 6076–6111 | 36 | 追加・移動先 | E0474, E0477／判定・証明・上限 |
| `contravariant_slot_in_closed_result_is_not_dropped` | 6113–6166 | 54 | 追加・移動先 | E0474／判定・証明・上限 |
| `bound_dependent_result_flows_to_expected_type` | 6168–6235 | 68 | 追加・移動先 | E0474／判定・証明・上限 |
| `generic_constructor_with_dependent_call_under_expected_type` | 6237–6273 | 37 | 追加・移動先 | E0474／判定・証明・上限 |
| `block_local_in_closed_result_is_not_internal` | 6275–6325 | 51 | 追加・移動先 | E0474 |
| `match_join_uses_the_context_before_the_arms` | 6327–6358 | 32 | 追加・移動先 | 型・署名 |
| `pipe_call_result_cannot_move_a_contravariant_slot` | 6365–6452 | 88 | 追加・移動先 | E0474／判定・証明・上限 |
| `inner_covariant_slot_is_rejected_at_inference_positions` | 6454–6524 | 71 | 追加・移動先 | E0474 |
| `unresolved_type_argument_does_not_become_internal` | 6526–6595 | 70 | 追加・移動先 | E0474／判定・証明・上限 |
| `partial_application_drops_a_top_result_layer_reading_a_fixed_argument` | 6597–6655 | 59 | 追加・移動先 | E0474／判定・証明・上限 |
| `bound_call_result_type_is_closed_at_expected_positions` | 6657–6716 | 60 | 追加・移動先 | E0474／判定・証明・上限 |
| `record_update_base_flow_keeps_obligation` | 6786–6903 | 118 | 追加・移動先 | E0474／型・署名／判定・証明・上限 |
| `record_update_keeps_the_base_type_arguments` | 6908–7051 | 144 | 追加・移動先 | E0401, E0474／型・署名／判定・証明・上限／{:#?} |
| `try_expected_types_follow_o068` | 7059–7365 | 307 | 追加・移動先 | E0407, E0440, E0441, E0442, E0474／型・署名／判定・証明・上限／result_bare_refined_success, result_or_return_refined_success, result_map_error_refined_success |
| `refined_record_construction_is_decided` | 7472–7575 | 104 | 追加・移動先 | E0474／型・署名／判定・証明・上限／construction_literals, construction_literals_rejected, construction_refined_local |
| `refined_record_update_rechecks_whole` | 7577–7682 | 106 | 追加・移動先 | E0474／判定・証明・上限／update_all_fields, update_preserved_field_rejected, update_refined_base_rejected |
| `record_constructor_value_checks_field_refinements` | 7690–7805 | 116 | 追加・移動先 | E0454, E0474, E0480／判定・証明・上限／constructor_value_call, constructor_value_plain_arguments, constructor_value_function_position |
| `constructor_field_refinement_is_decided` | 7849–8077 | 229 | 追加・移動先 | E0401, E0474／型・署名／判定・証明・上限／field_literal, field_literal_rejected, field_refined_local |
| `constructor_field_cannot_refer_to_other_fields` | 8079–8126 | 48 | 追加・移動先 | E0301, E0474 |
| `implement_target_refinement_follows_j_r10b_7` | 8128–8210 | 83 | 追加・移動先 | E0479／型・署名／class probe node={node:?} type_args={args:?} dicts={:?} |
| `tester_value_and_results_are_typed` | 8220–8311 | 92 | 追加・移動先 | E0401／bind xs: List[Boolean] <- [Shape.isCircle(c), Shape.isSquare(c)], bind n: Integer <- Shape.isCircle(c), bind xs: List[Integer] <- [Shape.isCircle(c)] |
| `accessor_result_has_field_relation` | 8316–8410 | 95 | 追加・移動先 | E0474／型・署名／判定・証明・上限 |
| `accessor_of_record_field_relates_the_record_constructor` | 8418–8501 | 84 | 追加・移動先 | 型・署名 |
| `record_field_inner_refinement_cannot_read_earlier_fields` | 8509–8574 | 66 | 追加・移動先 | E0480／判定・証明・上限／function_argument,   g: function(x: Integer{v \| n < v}) -> Unit, top_layer |
| `whole_record_obligation_splits_conjuncts` | 8576–8671 | 96 | 追加・移動先 | E0474, E0475 |
| `alias_chain_into_generic_constructor_is_not_exhausted` | 8673–8716 | 44 | 追加・移動先 | E0474／判定・証明・上限 |
| `lambda_against_dependent_parameter_is_not_internal` | 8718–8808 | 91 | 追加・移動先 | E0474／型・署名 |
| `generic_tester_on_unresolved_constructor_is_not_internal` | 8810–8834 | 25 | 追加・移動先 | E0474／判定・証明・上限 |
| `refined_record_binding_matches_with_p_refined` | 8836–8870 | 35 | 追加・移動先 | E0401／判定・証明・上限 |
| `record_field_references_are_not_shown_in_diagnostics` | 8872–8922 | 51 | 追加・移動先 | E0401, E0454／型・署名 |
| `branch_facts_follow_lean` | 9003–9061 | 59 | 追加・移動先 | E0474 |
| `short_circuit_facts` | 9063–9111 | 49 | 追加・移動先 | E0474 |
| `preprocessing_facts_survive_a_small_proof_budget` | 9113–9172 | 60 | 追加・移動先 | 型・署名／判定・証明・上限 |
| `if_return_adds_no_fact_to_rest` | 9174–9200 | 27 | 追加・移動先 | E0474 |
| `return_uses_branch_facts` | 9202–9259 | 58 | 追加・移動先 | E0474／判定・証明・上限 |
| `bool_layers_follow_lean` | 9261–9277 | 17 | 追加・移動先 | 関数名と本体を参照 |
| `predicate_function_fact_follows_lean` | 9279–9309 | 31 | 追加・移動先 | E0474 |
| `comparison_condition_gives_branch_fact` | 9316–9362 | 47 | 追加・移動先 | E0474／判定・証明・上限 |
| `arithmetic_result_relation_follows_lean` | 9364–9406 | 43 | 追加・移動先 | E0474, W0402／型・署名／判定・証明・上限 |
| `float_comparison_follows_lean` | 9408–9449 | 42 | 追加・移動先 | E0474／判定・証明・上限 |
| `list_element_join_follows_lean` | 9455–9500 | 46 | 追加・移動先 | E0474／型・署名／判定・証明・上限／distinct relations, flow to base list, inferred mixed list |
| `match_arm_facts_follow_lean` | 9715–9947 | 233 | 追加・移動先 | E0474／判定・証明・上限 |
| `field_relations_follow_lean` | 9949–10295 | 347 | 追加・移動先 | E0474／型・署名／RList, List[Integer], vlist |
| `field_links_preserve_nested_generic_binders` | 10297–10401 | 105 | 追加・移動先 | E0474／型・署名／all fields, head has no positivity, 0 < List.length(Inner.tail(Outer.first(v))) and 0 < Outer.second(v) |
| `field_links_stop_at_alternatives_and_list_patterns` | 10403–10486 | 84 | 追加・移動先 | E0474, E0475／判定・証明・上限／single record pattern, Boxed(values: _, tag: n), single record pattern, insufficient leaf budget |
| `field_links_require_an_observable_scrutinee` | 10488–10512 | 25 | 追加・移動先 | E0474 |
| `field_links_remain_in_the_successful_arm` | 10514–10603 | 90 | 追加・移動先 | E0474／guard and body, Guarded(left: scopedFirst, right: 0),  if guardPositive(n: scopedFirst, b: b) |
| `handler_clause_parameters_enter_context` | 10605–10667 | 63 | 追加・移動先 | E0474／型・署名／効果・範囲／判定・証明・上限 |
| `list_rest_pattern_enters_context` | 10669–10730 | 62 | 追加・移動先 | E0474／型・署名／判定・証明・上限 |
| `match_declared_type_agrees_with_c_match` | 10732–10824 | 93 | 追加・移動先 | 型・署名 |
| `coverage_reads_four_refinement_shapes` | 10862–10983 | 122 | 追加・移動先 | E0601, E0602／型・署名／empty binding, empty type arm, month covers 1 to 12 |
| `impossible_arm_is_still_checked` | 10985–11042 | 58 | 追加・移動先 | E0301, E0401, E0501, E0601, E0602／型・署名／効果・範囲／empty type arm with a type error, empty type arm with an effect error, empty type arm with a name error |
| `different_path_bases_are_not_identified` | 11047–11088 | 42 | 追加・移動先 | E0519／受理・診断 |
| `handler_clause_dependent_parameters_are_closed` | 11113–11172 | 60 | 追加・移動先 | E0474／効果・範囲／判定・証明・上限 |
| `unrelated_branch_facts_do_not_exhaust_obligations` | 11174–11209 | 36 | 追加・移動先 | 関数名と本体を参照 |
| `arm_exclusions_do_not_grow_quadratically` | 11211–11233 | 23 | 追加・移動先 | 関数名と本体を参照 |
| `range_variables_are_shown_by_name` | 11235–11263 | 29 | 追加・移動先 | E0501 |
| `contradictory_arm_facts_preserve_acceptance` | 11265–11276 | 12 | 追加・移動先 | 関数名と本体を参照 |
| `operator_result_bindings_flow_to_base_types` | 11278–11385 | 108 | 追加・移動先 | E0474／add return, literal return, annotated bind |
| `equal_sites_are_classified` | 11389–11604 | 216 | 追加・移動先 | 型・署名／効果・範囲／generate.rs, apply_dependent, literal |
| `three_phase_invariants_hold` | 11607–11711 | 105 | 追加・移動先 | 型・署名／literal pattern keeps source layer, pattern source, list identity |
| `layers_follow_sources_after_cores` | 11715–12056 | 342 | 追加・移動先 | E0416, E0514／型・署名／効果・範囲／parameter refinement through 100 bindings, try success refinement through 100 bindings, refined failure in function value |
| `class_constraints_read_operator_layers` | 12061–12074 | 14 | 追加・移動先 | E0705 |
| `class_dictionary_budget_reads_operator_layers`（ignored） | 12079–12097 | 19 | 追加・移動先 | E0715 |
| `operator_relations_follow_solved_cores` | 12100–12425 | 326 | 追加・移動先 | E0401, E0474／型・署名／効果・範囲／if branch proves call argument, guard after matching an integer, if fact through a local binding |
| `class_variable_drops_layer_without_instance` | 12428–12504 | 77 | 追加・移動先 | E0474, E0705／show-known, show-delayed, show-annotated |
| `operator_layers_follow_consumers` | 12508–12551 | 44 | 追加・移動先 | E0474／no consumer, fixed return consumes the relation, fixed return rejects a different relation |
| `destination_rule_follows_lean` | 12554–12756 | 203 | 追加・移動先 | E0401, E0474／受理・診断／型・署名／empty list return, empty list argument, empty list inside Some |
| `wrapped_arguments_keep_nested_contract_obligations` | 12768–12845 | 78 | 追加・移動先 | 関数名と本体を参照 |
| `partial_holes_preserve_nested_binders` | 12847–12953 | 107 | 追加・移動先 | reordered nested second parameter, direct nested second parameter, reordered correct callback |
| `dependent_record_fields_always_check_the_core` | 12955–13053 | 99 | 追加・移動先 | f3 wrong core, f3 valid dependent field, f3 invalid dependent field |
| `binary_operands_check_common_type_with_variance` | 13055–13178 | 124 | 追加・移動先 | E0401, E0474／型・署名／Reference mismatch, Reference equal, Map value covariance |
| `try_die_checks_actual_error_against_show_dictionary` | 13180–13353 | 174 | 追加・移動先 | 型・署名／unannotated copy Set[Pos], unannotated copy Pos, unannotated copy List[Pos] |
| `try_return_does_not_strengthen_earlier_bindings` | 13355–13474 | 120 | 追加・移動先 | 型・署名／direct generic invalid input |
| `try_layers_check_final_boundaries` | 13476–13674 | 199 | 追加・移動先 | E0401, E0441, E0442／受理・診断／型・署名／annotated, bind copied: Result[Unit, Integer]{v \| flag = true} <- r, copied |
| `late_call_results_close_with_argument_values` | 13676–13730 | 55 | 追加・移動先 | E0474／受理・診断／型・署名 |
| `call_result_scans_latent_failure_types` | 13732–13779 | 48 | 追加・移動先 | E0474／受理・診断／dependent failure on a nonvalue, function main(), closed failure |
| `late_partial_holes_bind_result_dependencies` | 13781–13834 | 54 | 追加・移動先 | E0474／受理・診断／型・署名 |
| `late_partial_holes_preserve_telescope_checks` | 13836–14091 | 256 | 追加・移動先 | E0474, E0476, E0477, E0478／受理・診断／型・署名／multiple, x: Integer, y: Integer, Integer{v \| v = y} |
| `refine_rejection_positions_cover_every_reason_kind` | 14093–14243 | 151 | 追加・移動先 | E0401, E0474／型・署名／効果・範囲／required by argument `amount` of `positive`, required by the result of `mk`, required by field `width` of `Window` |
| `refine_counterexample_and_candidate_display` | 14245–14377 | 133 | 追加・移動先 | E0474／型・署名／効果・範囲／the known facts do not imply the condition; no counterexample was confirmed ({}) |
| `refine_note_keys_are_in_the_tables` | 14383–14427 | 45 | 追加・移動先 | E0401, E0474／`{marker}` is called with a non-literal key: {} |

### src/typeck/tests/refine_query.rs

[crates/benitoite/src/typeck/tests/refine_query.rs](../../../../../crates/benitoite/src/typeck/tests/refine_query.rs)。型検査・証明・効果。855 行（+855/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `carrier_facts_match_lean` | 50–116 | 67 | 追加・移動先 | 関数名と本体を参照 |
| `assume_appends_carrier_facts_and_refinement_leaves` | 118–146 | 29 | 追加・移動先 | 関数名と本体を参照 |
| `annotation_obligation_becomes_query` | 210–263 | 54 | 追加・移動先 | 関数名と本体を参照 |
| `carrier_facts_bound_integer8` | 265–294 | 30 | 追加・移動先 | 関数名と本体を参照 |
| `argument_slot_context_is_sorted` | 296–336 | 41 | 追加・移動先 | 関数名と本体を参照 |
| `function_typed_local_in_snapshot_slot_is_ill_sorted` | 338–374 | 37 | 追加・移動先 | 関数名と本体を参照 |
| `structured_target_needs_decomposition` | 376–435 | 60 | 追加・移動先 | 関数名と本体を参照 |
| `unrefined_target_is_not_a_query` | 437–451 | 15 | 追加・移動先 | 関数名と本体を参照 |
| `open_context_is_rejected` | 453–473 | 21 | 追加・移動先 | 関数名と本体を参照 |
| `typeck_outcome_becomes_query` | 475–528 | 54 | 追加・移動先 | E0474 |
| `value_query_opens_goal_with_value` | 530–581 | 52 | 追加・移動先 | 関数名と本体を参照 |
| `value_query_is_none_without_value_or_refinement` | 583–605 | 23 | 追加・移動先 | 関数名と本体を参照 |
| `site_query_without_binders_matches_leaf_query` | 607–754 | 148 | 追加・移動先 | annotation, annotation-refine, carrier-wide |
| `site_query_binders_follow_lean_extend` | 756–855 | 100 | 追加・移動先 | 関数名と本体を参照 |

### src/typeck/tests/refinement.rs

[crates/benitoite/src/typeck/tests/refinement.rs](../../../../../crates/benitoite/src/typeck/tests/refinement.rs)。型検査・証明・効果。8949 行（+8949/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `private_replace_values_is_not_callable` | 459–485 | 27 | 追加・移動先 | E0330／受理・診断／型・署名 |
| `replace_values_signature_matches_lean` | 488–548 | 61 | 追加・移動先 | 型・署名／効果・範囲／replaceValues |
| `linear_terms_are_lowered` | 552–646 | 95 | 追加・移動先 | 9223372036854775807, -9223372036854775808, 18446744073709551615u64 |
| `constant_outside_width_is_rejected` | 649–700 | 52 | 追加・移動先 | E0405, E0408, E0446, E0447 |
| `div_in_refinement_is_rejected_with_reason` | 702–740 | 39 | 追加・移動先 | E0469／{source_term}: {} |
| `nested_measure_is_rejected` | 742–767 | 26 | 追加・移動先 | E0470／List.length(v + 1) |
| `measure_is_found_among_several_standard_names` | 771–803 | 33 | 追加・移動先 | 関数名と本体を参照 |
| `projection_route_is_not_a_nested_measure` | 805–837 | 33 | 追加・移動先 | 関数名と本体を参照 |
| `comparison_and_logic_are_lowered` | 865–1077 | 213 | 追加・移動先 | 関数名と本体を参照 |
| `float_class_names_map_one_to_one` | 1087–1152 | 66 | 追加・移動先 | Float, isPositiveInfinity |
| `path_matches_literal_absolute_pattern_maps_to_member` | 1155–1223 | 69 | 追加・移動先 | E0469／pathMatches(pattern: p, path: p) |
| `implicit_width_conversion_is_rejected` | 1226–1423 | 198 | 追加・移動先 | E0401, E0406／型・署名／a: Integer8, b: Integer, Integer8, v < b |
| `relative_path_pattern_in_refinement_is_rejected` | 1425–1486 | 62 | 追加・移動先 | E0469 |
| `dependent_parameter_index_inside_nested_refinement` | 1489–1534 | 46 | 追加・移動先 | 型・署名 |
| `dependent_parameter_index_outside_refinement` | 1536–1562 | 27 | 追加・移動先 | 型・署名 |
| `result_type_index_counts_all_parameters` | 1564–1610 | 47 | 追加・移動先 | 関数名と本体を参照 |
| `range_parameters_are_numbered_in_order` | 1613–1670 | 58 | 追加・移動先 | 型・署名／効果・範囲 |
| `proof_steps_only_on_top_level_functions` | 1673–1712 | 40 | 追加・移動先 | E0802／判定・証明・上限 |
| `range_function_value_is_instantiated_at_use` | 1716–1798 | 83 | 追加・移動先 | 型・署名／効果・範囲 |
| `range_function_value_without_range_is_rejected` | 1803–1846 | 44 | 追加・移動先 | E0519／local binding, function argument, record field |
| `effect_only_range_call_is_rejected_without_internal_error` | 1849–1865 | 17 | 追加・移動先 | E0519 |
| `clause_range_does_not_escape_through_function_value` | 1869–1925 | 57 | 追加・移動先 | E0519／効果・範囲／判定・証明・上限／local binding |
| `alias_value_argument_is_substituted` | 1952–1978 | 27 | 追加・移動先 | 型・署名 |
| `refined_alias_expands_like_lean_window_example` | 1980–1995 | 16 | 追加・移動先 | 型・署名 |
| `range_parameter_alias_expands_like_lean_path_alias` | 1998–2021 | 24 | 追加・移動先 | 型・署名 |
| `alias_range_argument_kind_mismatch_is_rejected` | 2023–2033 | 11 | 追加・移動先 | E0520 |
| `nested_function_type_index_counts_its_own_parameters` | 2036–2060 | 25 | 追加・移動先 | 型・署名 |
| `alias_type_argument_capturing_a_local_value_is_rejected` | 2063–2116 | 54 | 追加・移動先 | E0471／型・署名／判定・証明・上限 |
| `alias_value_parameter_type_without_sort_is_rejected` | 2118–2129 | 12 | 追加・移動先 | E0472／型・署名 |
| `record_refinement_matches_lean_field_env` | 2131–2174 | 44 | 追加・移動先 | 関数名と本体を参照 |
| `range_checked_records_match_lean_predicates` | 2176–2354 | 179 | 追加・移動先 | E0474／CheckedInteger, CheckedLength, CheckedIndex |
| `ctor_fields_keep_only_base_types` | 2356–2393 | 38 | 追加・移動先 | 型・署名 |
| `tester_scheme_has_lean_tester_pred` | 2395–2485 | 91 | 追加・移動先 | 型・署名 |
| `record_declared_after_function_is_visible_in_signature` | 2487–2546 | 60 | 追加・移動先 | 型・署名 |
| `record_with_refinement_construction_is_decided_by_obligations` | 2552–2612 | 61 | 追加・移動先 | E0474／判定・証明・上限 |
| `dependent_refinement_equality_keeps_value_binding_identity` | 2615–2681 | 67 | 追加・移動先 | E0474 |
| `mixed_range_group_in_uses_is_not_widened` | 2684–2729 | 46 | 追加・移動先 | 効果・範囲 |
| `annotation_with_refinement_adds_one_refine_obligation` | 2767–2806 | 40 | 追加・移動先 | 関数名と本体を参照 |
| `flow_to_unrefined_type_keeps_no_outcome` | 2809–2841 | 33 | 追加・移動先 | 関数名と本体を参照 |
| `value_context_lists_bindings_in_scope` | 2843–2874 | 32 | 追加・移動先 | 関数名と本体を参照 |
| `alias_type_argument_projection_head_is_not_captured` | 2877–2894 | 18 | 追加・移動先 | E0471／型・署名／判定・証明・上限 |
| `dependent_argument_expected_type_uses_arg_slots` | 2897–2948 | 52 | 追加・移動先 | 関数名と本体を参照 |
| `call_argument_with_refinement_adds_obligation` | 2950–2967 | 18 | 追加・移動先 | E0474 |
| `user_range_parameter_is_instantiated_per_call` | 2970–2998 | 29 | 追加・移動先 | 関数名と本体を参照 |
| `open_call_range_keeps_caller_range_variable` | 2999–3014 | 16 | 追加・移動先 | 関数名と本体を参照 |
| `named_arguments_instantiate_ranges_by_declaration_position` | 3017–3049 | 33 | 追加・移動先 | the reversed call ranges must not appear: {:?} |
| `open_range_builtin_call_is_admitted_for_all_instantiations` | 3052–3067 | 16 | 追加・移動先 | 関数名と本体を参照 |
| `open_range_builtin_call_failing_some_instantiation_is_rejected` | 3068–3084 | 17 | 追加・移動先 | E0519 |
| `top_range_argument_is_not_narrowed_to_caller_range` | 3086–3124 | 39 | 追加・移動先 | E0519／判定・証明・上限 |
| `equal_refined_types_compare_after_norm` | 3127–3170 | 44 | 追加・移動先 | 関数名と本体を参照 |
| `dependent_refinements_compare_after_normalization` | 3173–3244 | 72 | 追加・移動先 | 関数名と本体を参照 |
| `refine_outcomes_contain_no_type_variables` | 3284–3308 | 25 | 追加・移動先 | E0474 |
| `undecided_obligation_is_rejected_with_a_diagnostic` | 3310–3357 | 48 | 追加・移動先 | E0474／named reorder, nested refinement |
| `user_range_call_effects_must_be_declared_by_caller` | 3360–3374 | 15 | 追加・移動先 | E0501 |
| `named_argument_order_missing_effect_is_rejected` | 3376–3392 | 17 | 追加・移動先 | E0501 |
| `user_range_partial_application_is_rejected` | 3395–3405 | 11 | 追加・移動先 | E0519 |
| `dependent_function_argument_does_not_capture_outer_value` | 3407–3432 | 26 | 追加・移動先 | E0474 |
| `open_range_lambda_effect_reaches_function_type` | 3435–3460 | 26 | 追加・移動先 | E0401／closed |
| `refine_obligation_context_records_evaluated_args` | 3462–3489 | 28 | 追加・移動先 | E0474 |
| `body_annotation_uses_local_value_ids` | 3492–3535 | 44 | 追加・移動先 | E0474 |
| `refine_obligations_record_reasons_and_contexts` | 3538–3600 | 63 | 追加・移動先 | E0474／return, positional call, named call |
| `named_argument_obligations_see_all_arguments` | 3602–3645 | 44 | 追加・移動先 | 関数名と本体を参照 |
| `refine_obligation_context_excludes_closed_and_later_bindings` | 3647–3679 | 33 | 追加・移動先 | E0474 |
| `body_annotation_matches_signature_representation` | 3682–3700 | 19 | 追加・移動先 | E0401 |
| `body_parameter_types_refer_to_local_parameters` | 3703–3735 | 33 | 追加・移動先 | E0474 |
| `body_result_type_refers_to_local_parameters` | 3738–3762 | 25 | 追加・移動先 | E0474 |
| `lambda_parameter_types_refer_to_local_parameters` | 3766–3814 | 49 | 追加・移動先 | E0474 |
| `caller_range_function_value_call_is_accepted` | 3817–3831 | 15 | 追加・移動先 | 関数名と本体を参照 |
| `bound_range_value_call_is_resolved_after_zonk` | 3834–3846 | 13 | 追加・移動先 | 関数名と本体を参照 |
| `refine_obligation_context_excludes_match_arm_bindings` | 3848–3873 | 26 | 追加・移動先 | E0474 |
| `bound_range_value_reaches_open_builtin_call` | 3875–3883 | 9 | 追加・移動先 | 関数名と本体を参照 |
| `bound_range_value_with_uncovered_effect_is_rejected` | 3885–3895 | 11 | 追加・移動先 | E0519 |
| `user_range_partial_and_pipe_are_accepted_when_ranges_are_determined` | 3897–3922 | 26 | 追加・移動先 | E0501／効果・範囲／判定・証明・上限 |
| `record_projection_refinements_resolve_in_declaration_order` | 3925–3948 | 24 | 追加・移動先 | E0431／型・署名／判定・証明・上限 |
| `partial_application_keeps_the_callers_range_in_type_arguments` | 3951–3970 | 20 | 追加・移動先 | 判定・証明・上限 |
| `function_type_latent_effects_determine_ranges` | 3973–4000 | 28 | 追加・移動先 | E0519／判定・証明・上限 |
| `lambda_open_effects_use_the_innermost_declared_effect` | 4003–4022 | 20 | 追加・移動先 | 判定・証明・上限 |
| `unannotated_lambda_open_range_uses_inferred_effect` | 4027–4087 | 61 | 追加・移動先 | E0401／型・署名／効果・範囲／判定・証明・上限／returned with the declared effect, higher-order argument, discarded local |
| `unannotated_lambda_open_range_escaping_is_rejected` | 4092–4129 | 38 | 追加・移動先 | E0519／効果・範囲／clause range into a Top contract, narrower expected effect |
| `unresolved_lambda_effect_is_rejected` | 4135–4179 | 45 | 追加・移動先 | E0519／効果・範囲／判定・証明・上限 |
| `arithmetic_pipe_and_resume_make_refine_obligations` | 4181–4207 | 27 | 追加・移動先 | E0474／効果・範囲 |
| `entry_functions_reject_range_parameters` | 4209–4223 | 15 | 追加・移動先 | E0415, E0806 |
| `refinement_predicates_reject_missing_sort_and_wrong_nominal_receiver` | 4226–4260 | 35 | 追加・移動先 | E0406, E0469／判定・証明・上限 |
| `external_result_refinement_is_accepted` | 4262–4294 | 33 | 追加・移動先 | E0474／Integer |
| `operator_results_follow_lean_precision` | 4317–4394 | 78 | 追加・移動先 | 型・署名／unary integer, binary integer, x + x |
| `operator_results_flow_into_unrefined_returns` | 4397–4446 | 50 | 追加・移動先 | 型・署名／integer addition, x + 1, boolean and |
| `sweep_counterexamples_use_lean_decisions` | 4452–4600 | 149 | 追加・移動先 | E0401, E0474／型・署名／効果・範囲／unary in list, binary subtraction, float negation |
| `external_argument_refinements_are_checked_by_caller` | 4602–4612 | 11 | 追加・移動先 | E0474 |
| `trait_method_range_parameters_are_numbered_in_order` | 4615–4666 | 52 | 追加・移動先 | 型・署名／効果・範囲 |
| `impl_method_range_parameter_count_mismatch_is_e0711` | 4669–4694 | 26 | 追加・移動先 | E0711／受理・診断／fewer, added |
| `impl_method_range_parameter_kind_mismatch_is_e0711` | 4697–4718 | 22 | 追加・移動先 | E0711／受理・診断／order |
| `impl_method_effect_with_range_variable_is_subset_of_declaration` | 4721–4742 | 22 | 追加・移動先 | E0711／受理・診断／判定・証明・上限 |
| `effect_operation_range_parameters_are_numbered_in_order` | 4745–4785 | 41 | 追加・移動先 | 型・署名／効果・範囲 |
| `range_variable_kind_must_match_scope_position` | 4790–4856 | 67 | 追加・移動先 | E0520／型・署名／効果・範囲／function argument, function uses, http request position |
| `trait_method_range_parameter_is_instantiated_per_call` | 4911–4943 | 33 | 追加・移動先 | 関数名と本体を参照 |
| `effect_operation_range_parameter_is_instantiated_per_call` | 4946–4978 | 33 | 追加・移動先 | 効果・範囲 |
| `range_parameter_method_as_value_is_instantiated_at_reference` | 4981–5015 | 35 | 追加・移動先 | 型・署名／効果・範囲 |
| `range_parameter_operation_as_value_is_instantiated_at_reference` | 5018–5043 | 26 | 追加・移動先 | 型・署名／効果・範囲 |
| `range_parameter_value_inside_call_head_uses_one_closed_range` | 5048–5115 | 68 | 追加・移動先 | E0401, E0519／効果・範囲／判定・証明・上限／caller range, top caller, operation value |
| `clause_range_parameter_is_rigid_in_clause_body` | 5118–5166 | 49 | 追加・移動先 | E0401／効果・範囲／判定・証明・上限／top parameter, fixed annotation |
| `clause_range_effect_is_covered_only_by_top` | 5169–5197 | 29 | 追加・移動先 | E0519／効果・範囲 |
| `clause_inside_range_function_keeps_both_contexts` | 5200–5258 | 59 | 追加・移動先 | E0519／効果・範囲／判定・証明・上限／outer only, top only, mixed ranges |
| `clause_resume_type_uses_operation_range_parameter` | 5261–5281 | 21 | 追加・移動先 | E0401／効果・範囲 |
| `clause_range_variable_does_not_leak_into_handler_type` | 5285–5301 | 17 | 追加・移動先 | E0401／効果・範囲 |
| `clause_range_variable_does_not_escape_the_clause` | 5304–5376 | 73 | 追加・移動先 | E0401, E0514／型・署名／効果・範囲／lambda return, failure type, outer type variable |
| `clause_range_variable_does_not_escape_through_the_effect_variable` | 5426–5483 | 58 | 追加・移動先 | E0401, E0514／型・署名／効果・範囲／failure type containing a function's potential effect |
| `clause_range_effect_is_widened_to_top_outside_the_clause` | 5486–5519 | 34 | 追加・移動先 | 型・署名／効果・範囲／the lambda has no function type: {:?} |
| `clause_local_function_values_are_accepted_through_containers` | 5524–5578 | 55 | 追加・移動先 | 受理・診断／型・署名／効果・範囲／list forEach and fold, record field, data field and match |
| `obligation_value_term_follows_lean_value_of` | 5718–5828 | 111 | 追加・移動先 | 関数名と本体を参照 |
| `argument_obligation_value_follows_direct_value_call` | 5831–5865 | 35 | 追加・移動先 | localArgument |
| `value_term_at_return_and_block_tail` | 5880–5920 | 41 | 追加・移動先 | 効果・範囲 |
| `refine_outcomes_contain_no_unbound_slots` | 5921–5952 | 32 | 追加・移動先 | 型・署名 |
| `precise_builtin_schemes_match_lean` | 6148–6212 | 65 | 追加・移動先 | 型・署名／効果・範囲 |
| `list_append_signature_matches_lean` | 6216–6246 | 31 | 追加・移動先 | 型・署名／効果・範囲 |
| `list_length_relation_signatures_match_lean` | 6247–6326 | 80 | 追加・移動先 | 型・署名／効果・範囲／isEmpty, prepend, concatenate |
| `list_map_filter_signatures_match_lean` | 6327–6332 | 6 | 追加・移動先 | 関数名と本体を参照 |
| `refined_result_calls_keep_argument_position_diagnostics` | 6452–6530 | 79 | 追加・移動先 | E0401／効果・範囲／List.map return, List.map annotation, dependent user result |
| `user_option_testers_in_refinements_remain_rejected` | 6531–6548 | 18 | 追加・移動先 | E0469／型・署名／function f(o: Option[Integer]{v \| Option.isNone(v)}) -> Unit |
| `precise_builtin_non_value_argument_facts_match_lean` | 6549–6588 | 40 | 追加・移動先 | E0474／判定・証明・上限 |
| `precise_builtin_inconsistent_declarations_are_internal_errors` | 6589–6632 | 44 | 追加・移動先 | Benitoite.Option.Option, Benitoite.Option.Some, Benitoite.Option.None |
| `precise_builtin_constructor_facts_are_used` | 6633–6682 | 50 | 追加・移動先 | E0474／判定・証明・上限／remaining(xs: xs, ys: ys), List.length(v) = 0 |
| `precise_builtin_empty_tail_through_map_preserves_inference` | 6683–6702 | 20 | 追加・移動先 | E0474／型・署名 |
| `precise_builtin_generic_refined_arguments_preserve_inference` | 6703–6766 | 64 | 追加・移動先 | E0474／builtin identity, wrap map, wrap generic argument |
| `float_classification_results_follow_lean_rows` | 6767–6899 | 133 | 追加・移動先 | E0401／型・署名／判定・証明・上限／main.bnt |
| `map_set_list_conversions_match_lean` | 6901–6973 | 73 | 追加・移動先 | 型・署名／fromList, toList |
| `inferred_type_arguments_follow_result_variance` | 6975–7680 | 706 | 追加・移動先 | E0401, E0474, E0514／受理・診断／型・署名／効果・範囲／判定・証明・上限／actual-set-reference-inline, actual-set-reference-local, actual-set-reference-annotation |
| `list_length_signature_and_local_return_certificate` | 7682–7720 | 39 | 追加・移動先 | 型・署名／判定・証明・上限 |
| `range_projection_signatures_match_lean` | 7723–7731 | 9 | 追加・移動先 | 関数名と本体を参照 |
| `checked_names_denote_lean_refined_types` | 7837–7952 | 116 | 追加・移動先 | 型・署名／value |
| `front_getter_signature_matches_lean` | 7954–7974 | 21 | 追加・移動先 | 型・署名／効果・範囲 |
| `private_front_getter_is_not_callable` | 7976–8003 | 28 | 追加・移動先 | E0330／受理・診断／型・署名 |
| `map_set_higher_signatures_match_lean` | 8005–8010 | 6 | 追加・移動先 | 関数名と本体を参照 |
| `replace_values_rejects_filtered_values` | 8127–8171 | 45 | 追加・移動先 | E0474／受理・診断／型・署名 |
| `public_projections_follow_lean_rows` | 8173–8255 | 83 | 追加・移動先 | 型・署名／lengthMinimum, CheckedLength, minimum |
| `collision_names_point_to_refined_definitions` | 8259–8463 | 205 | 追加・移動先 | 型・署名／効果・範囲／main.bnt, let(List.append(v3,{}),{recurse}(v0,v1,v8,v9)), Benitoite.{module_name}.{} |
| `bytes_string_length_signatures_match_lean` | 8654–8722 | 69 | 追加・移動先 | 型・署名／効果・範囲／String.byteLength, String.characterCount, Bytes.length |
| `from_characters_signature_matches_lean` | 8725–8755 | 31 | 追加・移動先 | 型・署名／効果・範囲 |
| `map_size_relation_signatures_match_lean` | 8758–8848 | 91 | 追加・移動先 | 型・署名／効果・範囲／remove, values |
| `set_size_relation_signatures_match_lean` | 8851–8949 | 99 | 追加・移動先 | 型・署名／効果・範囲／remove, union, intersection |

### src/typeck/tests/trust_boundary.rs

[crates/benitoite/src/typeck/tests/trust_boundary.rs](../../../../../crates/benitoite/src/typeck/tests/trust_boundary.rs)。型検査・証明・効果。269 行（+269/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `refined_record_decode_postprocess_checks` | 214–269 | 56 | 追加・移動先 | 型・署名 |

### src/typeck/tests/variance.rs

[crates/benitoite/src/typeck/tests/variance.rs](../../../../../crates/benitoite/src/typeck/tests/variance.rs)。型検査・証明・効果。514 行（+514/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `collects_fields_requirements_and_opaque` | 106–212 | 107 | 追加・移動先 | {}: requirements, {}: public boundary |
| `infers_lean_variances` | 301–367 | 67 | 追加・移動先 | 型・署名／判定・証明・上限 |
| `requirements_force_invariance` | 369–398 | 30 | 追加・移動先 | 型・署名 |
| `opaque_invariance_propagates` | 400–433 | 34 | 追加・移動先 | 型・署名 |
| `inferred_variances_verify` | 435–492 | 58 | 追加・移動先 | 型・署名 |
| `d14_standard_data_are_covariant` | 494–514 | 21 | 追加・移動先 | 関数名と本体を参照 |

### src/types/builtin.rs

[crates/benitoite/src/types/builtin.rs](../../../../../crates/benitoite/src/types/builtin.rs)。型検査・証明・効果。1015 行（+349/−30）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `fixed_absolute_round_trips` | 894–922 | 29 | 追加・移動先 | 関数名と本体を参照 |
| `fixed_expr_covers_follows_range_expr` | 924–1014 | 91 | 追加・移動先 | same_base_tree_leaf, same_base_leaf_tree, based_absolute |

### src/types/check_plan.rs

[crates/benitoite/src/types/check_plan.rs](../../../../../crates/benitoite/src/types/check_plan.rs)。型検査・証明・効果。1284 行（+1284/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `plan_keeps_alias_type_argument_and_field_layers` | 893–931 | 39 | 追加・移動先 | 型・署名 |
| `recursive_data_plan_is_finite` | 933–988 | 56 | 追加・移動先 | direct, mutual, polymorphic |
| `environment_slots_follow_binders` | 990–1060 | 71 | 追加・移動先 | 関数名と本体を参照 |
| `unbound_variable_is_an_error` | 1062–1087 | 26 | 追加・移動先 | 関数名と本体を参照 |
| `observing_unobserved_is_an_error` | 1089–1186 | 98 | 追加・移動先 | 関数名と本体を参照 |
| `counted_keys_follow_unobserved` | 1188–1283 | 96 | 追加・移動先 | 型・署名／set parameter, map parameter, set boxed |

### src/types/mod.rs

[crates/benitoite/src/types/mod.rs](../../../../../crates/benitoite/src/types/mod.rs)。型検査・証明・効果。3236 行（+1809/−51）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `width_type_display_preserves_legacy_names` | 2415–2458 | 44 | 変更 | 型・署名／効果・範囲 |
| `indexed_type_identity_display_and_signature_instantiation` | 2648–2729 | 82 | 変更 | 型・署名／効果・範囲 |
| `range_variables_show_declared_names_and_distinguish_clauses` | 2734–2797 | 64 | 追加・移動先 | 型・署名／効果・範囲／Scope.PathIn[R of Log.read], Scope.PathIn[Q of Log.read], Scope.PathIn[Q of Log.write] |
| `refinement_predicates_show_written_forms` | 2803–2953 | 151 | 追加・移動先 | 効果・範囲／Circle, Integer{v \| Shape.isCircle(v)}, Integer{v \| v < limit} |
| `function_contracts_affect_structure_hash_and_display` | 3032–3068 | 37 | 変更 | 型・署名／効果・範囲 |
| `erase_refinements_removes_nested_refinements` | 3170–3227 | 58 | 追加・移動先 | 型・署名／効果・範囲 |

### src/types/refine.rs

[crates/benitoite/src/types/refine.rs](../../../../../crates/benitoite/src/types/refine.rs)。型検査・証明・効果。5077 行（+5077/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `binder_names_do_not_affect_equality` | 3144–3157 | 14 | 追加・移動先 | 関数名と本体を参照 |
| `handwritten_traits_agree_with_structural_order` | 3161–3262 | 102 | 追加・移動先 | 関数名と本体を参照 |
| `term_impls_match_derived` | 3353–3447 | 95 | 追加・移動先 | 関数名と本体を参照 |
| `integer_constants_cover_all_widths` | 3451–3458 | 8 | 追加・移動先 | 関数名と本体を参照 |
| `shift_then_bind_matches_lean_predbind_examples` | 3462–3765 | 304 | 追加・移動先 | 関数名と本体を参照 |
| `conjunction_drops_true` | 3768–3777 | 10 | 追加・移動先 | 関数名と本体を参照 |
| `check_sorts_rejects_measure_on_integer` | 3780–3809 | 30 | 追加・移動先 | 効果・範囲 |
| `check_sorts_requires_variables_inside_values` | 3814–3878 | 65 | 追加・移動先 | 効果・範囲 |
| `check_sorts_follows_lean_comparison_allowed` | 3902–3976 | 75 | 追加・移動先 | 効果・範囲 |
| `long_conjunction_is_walked_without_recursion` | 4065–4135 | 71 | 追加・移動先 | 型・署名／効果・範囲 |
| `deep_term_is_cloned_compared_hashed_and_dropped_without_recursion`（ignored） | 4191–4278 | 88 | 追加・移動先 | 効果・範囲 |
| `deep_negation_binds_and_sorts_without_recursion`（ignored） | 4282–4326 | 45 | 追加・移動先 | 効果・範囲 |
| `arg_slot_sort_defaults_to_none` | 4329–4344 | 16 | 追加・移動先 | 効果・範囲 |
| `arg_slot_sort_is_read_from_context` | 4373–4399 | 27 | 追加・移動先 | 関数名と本体を参照 |
| `refined_drops_true_predicate` | 4414–4430 | 17 | 追加・移動先 | 型・署名 |
| `refined_flattens_nested_refinements` | 4434–4486 | 53 | 追加・移動先 | 型・署名 |
| `fn_without_bound_references_is_not_dependent` | 4591–4621 | 31 | 追加・移動先 | 型・署名／効果・範囲 |
| `bind_values_shifts_under_refinement_binder` | 4624–4768 | 145 | 追加・移動先 | 型・署名 |
| `substitution_flattens_nested_refinements` | 4772–4798 | 27 | 追加・移動先 | 型・署名 |
| `failure_types_keep_order_and_display` | 4814–4887 | 74 | 追加・移動先 | 型・署名／効果・範囲 |
| `con_name_identity_is_text` | 4891–4933 | 43 | 追加・移動先 | 関数名と本体を参照 |
| `con_name_order_keeps_binding_order` | 4937–4959 | 23 | 追加・移動先 | 関数名と本体を参照 |
| `constructor_fields_use_con_name` | 4963–5000 | 38 | 追加・移動先 | 関数名と本体を参照 |
| `constructor_is_and_data_value_keep_lean_shape` | 5004–5076 | 73 | 追加・移動先 | 効果・範囲 |

### src/types/scope/expr/tests.rs

[crates/benitoite/src/types/scope/expr/tests.rs](../../../../../crates/benitoite/src/types/scope/expr/tests.rs)。型検査・証明・効果。680 行（+680/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `home_may_be_unbound` | 35–114 | 80 | 追加・移動先 | 型・署名／{root}/notes, {cwd}/notes, /sandbox/project/notes |
| `covers_follows_lean_range_expr_covers` | 116–176 | 61 | 追加・移動先 | secrets_secrets |
| `covers_never_crosses_bases` | 178–191 | 14 | 追加・移動先 | 関数名と本体を参照 |
| `covers_is_reflexive_and_transitive` | 193–222 | 30 | 追加・移動先 | 関数名と本体を参照 |
| `resolve_follows_lean` | 224–366 | 143 | 追加・移動先 | absolute, root_tree, cwd_exact |
| `snapshot_member_without_env_accepts_only_absolute` | 368–413 | 46 | 追加・移動先 | absolute_path, absolute_host, based |
| `snapshot_member_with_env_follows_lean` | 415–535 | 121 | 追加・移動先 | based_member, /sandbox/project/data/a, unresolved_stem |
| `path_env_rejects_invalid_words` | 537–601 | 65 | 追加・移動先 | 関数名と本体を参照 |
| `expression_kinds_and_bases_follow_lean` | 603–655 | 53 | 追加・移動先 | 判定・証明・上限 |
| `suffix_keeps_bases_and_quotes_language_literals` | 657–680 | 24 | 追加・移動先 | 関数名と本体を参照 |

### src/types/scope/text/tests.rs

[crates/benitoite/src/types/scope/text/tests.rs](../../../../../crates/benitoite/src/types/scope/text/tests.rs)。型検査・証明・効果。469 行（+469/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `pattern_text_follows_lean_parse_path_pattern_text` | 22–121 | 100 | 追加・移動先 | /data/**, **.EXAMPLE.com |
| `target_text_follows_lean_parse_target_input` | 123–259 | 137 | 追加・移動先 | {name}/a, {secrets}, EXAMPLE.com |
| `absolute_pattern_text_agrees_with_legacy_parse` | 261–298 | 38 | 追加・移動先 | /data/a, /data/**, /資料/a |
| `endpoint_has_no_text_form` | 300–314 | 15 | 追加・移動先 | example.com:443, https://example.com/, **.example.com |
| `secrets_suffix_is_rejected` | 316–328 | 13 | 追加・移動先 | {secrets}/x, {secrets}/**, {secrets}/ |
| `host_pattern_text_follows_lean` | 330–469 | 140 | 追加・移動先 | 2001:db8::/32, 2001:db8::1/128 |

### src/types/signature.rs

[crates/benitoite/src/types/signature.rs](../../../../../crates/benitoite/src/types/signature.rs)。型検査・証明・効果。687 行（+169/−20）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `range_signature_admission_and_closed_instantiation` | 448–505 | 58 | 変更 | 型・署名 |
| `atom_ranges_remain_structural_and_substitution_is_independent` | 628–686 | 59 | 変更 | 型・署名／効果・範囲 |

### src/types/variance.rs

[crates/benitoite/src/types/variance.rs](../../../../../crates/benitoite/src/types/variance.rs)。型検査・証明・効果。138 行（+138/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `polarity_and_variance_follow_lean` | 69–137 | 69 | 追加・移動先 | 判定・証明・上限 |

### src/vm/builder_tests.rs

[crates/benitoite/src/vm/builder_tests.rs](../../../../../crates/benitoite/src/vm/builder_tests.rs)。ランタイム・VM・標準／外部操作。455 行（+25/−5）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `dedicated_builders_survive_handle_resume_drop_and_nested_bodies` | 104–378 | 275 | 変更 | 型・署名／効果・範囲／核・命令／String, List[Integer], Bytes |
| `cancelling_waiting_task_discards_builder_slots_and_stack_cost` | 382–455 | 74 | 変更 | 効果・範囲／核・命令 |

### src/vm/dispatch.rs

[crates/benitoite/src/vm/dispatch.rs](../../../../../crates/benitoite/src/vm/dispatch.rs)。ランタイム・VM・標準／外部操作。2337 行（+126/−39）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `width_constants_preserve_fields_through_vm_io` | 2092–2163 | 72 | 変更 | 型・署名 |
| `builtin_exit_finishes_the_stop_procedure_with_its_status` | 2187–2242 | 56 | 変更 | 型・署名 |

### src/vm/dispatch/cell/tests.rs

[crates/benitoite/src/vm/dispatch/cell/tests.rs](../../../../../crates/benitoite/src/vm/dispatch/cell/tests.rs)。ランタイム・VM・標準／外部操作。397 行（+15/−4）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `division_by_zero_in_update_stops_without_writing_cell` | 338–397 | 60 | 変更 | 受理・診断／型・署名／核・命令／stopped-cell.bnt |

### src/vm/dispatch/collections.rs

[crates/benitoite/src/vm/dispatch/collections.rs](../../../../../crates/benitoite/src/vm/dispatch/collections.rs)。ランタイム・VM・標準／外部操作。153 行（+10/−1）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `loadk_builds_nested_sorted_collections_and_caches_them_across_collection` | 40–152 | 113 | 変更 | 型・署名 |

### src/vm/dispatch/lazy/tests.rs

[crates/benitoite/src/vm/dispatch/lazy/tests.rs](../../../../../crates/benitoite/src/vm/dispatch/lazy/tests.rs)。ランタイム・VM・標準／外部操作。512 行（+16/−7）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `stopping_a_lazy_body_restores_before_and_preserves_its_captures` | 227–306 | 80 | 変更 | 関数名と本体を参照 |
| `update_unwind_obeys_every_cause_and_rejects_non_evaluating_states` | 310–397 | 88 | 変更 | 関数名と本体を参照 |

### src/vm/dispatch/numeric.rs

[crates/benitoite/src/vm/dispatch/numeric.rs](../../../../../crates/benitoite/src/vm/dispatch/numeric.rs)。ランタイム・VM・標準／外部操作。456 行（+21/−3）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `decimal_constant_is_cached_across_collection_and_invalid_descriptions_stop` | 361–455 | 95 | 変更 | 型・署名 |

### src/vm/dispatch/tasks/tests.rs

[crates/benitoite/src/vm/dispatch/tasks/tests.rs](../../../../../crates/benitoite/src/vm/dispatch/tasks/tests.rs)。ランタイム・VM・標準／外部操作。1483 行（+15/−5）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `cleanup_terminates_when_a_traversal_error_does_not_advance` | 634–681 | 48 | 変更 | 核・命令 |

### src/vm/exit_report_tests.rs

[crates/benitoite/src/vm/exit_report_tests.rs](../../../../../crates/benitoite/src/vm/exit_report_tests.rs)。ランタイム・VM・標準／外部操作。287 行（+10/−1）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `exit_report_runtime_result_distinguishes_an_ordinary_exit` | 69–131 | 63 | 変更 | 型・署名／出力・終了 |

### src/vm/state.rs

[crates/benitoite/src/vm/state.rs](../../../../../crates/benitoite/src/vm/state.rs)。ランタイム・VM・標準／外部操作。589 行（+29/−20）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `u3_runtime_views_reborrow_the_vm_runtime_and_resources` | 533–588 | 56 | 変更 | 型・署名 |

### src/vm/tests.rs

[crates/benitoite/src/vm/tests.rs](../../../../../crates/benitoite/src/vm/tests.rs)。ランタイム・VM・標準／外部操作。2402 行（+493/−9）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `heap_constants_keep_identity_when_only_the_cache_roots_them` | 421–530 | 110 | 変更 | 判定・証明・上限 |
| `io_modes_write_the_same_output_and_finish_reports_sink_failure` | 855–923 | 69 | 変更 | 型・署名／出力・終了 |
| `invalid_operands_and_unknown_instructions_stop_and_disassembly_lists_all` | 1028–1101 | 74 | 変更 | 核・命令 |
| `suspended_callers_release_old_arguments_and_results_before_collection` | 1566–1701 | 136 | 変更 | 型・署名 |
| `hidden_range_values_reject_invalid_table_indices` | 2094–2167 | 74 | 追加・移動先 | 型・署名／効果・範囲／negative index, past table end, past u32 |
| `hidden_ranges_reach_builtin_in_order` | 2169–2268 | 100 | 追加・移動先 | E0519／受理・診断／効果・範囲／same call site, two parameters, same effect with two parameters |
| `hidden_ranges_survive_io_wait` | 2270–2286 | 17 | 追加・移動先 | 関数名と本体を参照 |
| `clause_ranges_reach_builtin_in_order` | 2295–2317 | 23 | 追加・移動先 | 効果・範囲 |
| `method_ranges_reach_builtin_in_order` | 2319–2341 | 23 | 追加・移動先 | 関数名と本体を参照 |
| `closure_ranges_survive_reverse_calls` | 2343–2374 | 32 | 追加・移動先 | 効果・範囲 |
| `ranges_survive_resume` | 2376–2402 | 27 | 追加・移動先 | 効果・範囲／function main() |

### src/vm/verification_tests.rs

[crates/benitoite/src/vm/verification_tests.rs](../../../../../crates/benitoite/src/vm/verification_tests.rs)。ランタイム・VM・標準／外部操作。516 行（+2/−2）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `workload_results_and_output_agree_with_and_without_stress` | 220–283 | 64 | 変更 | 関数名と本体を参照 |

### tests/cli_process.rs

[crates/benitoite/tests/cli_process.rs](../../../../../crates/benitoite/tests/cli_process.rs)。CLI・診断・終了。4179 行（+740/−21）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `cli_keeps_file_and_directory_entry_forms` | 71–142 | 72 | 追加・移動先 | E0101, E0930／出力・終了／報告・交換出力／project/main.bnt, project/package.bnt |
| `implicit_run_and_shebang_remain_single_file` | 147–360 | 214 | 追加・移動先 | E0930, E0932／出力・終了／判定・証明・上限／報告・交換出力／projectRoot, scripts/dep/package.bnt |
| `main_check_reports_sources_without_execution` | 1162–1200 | 39 | 変更 | absent |
| `check_report_panics_preserve_failure_and_single_output` | 1450–1524 | 75 | 変更 | 出力・終了／報告・交換出力／in the check stage, the panic occurred in the compiler thread, BENITOITE_DEV_PANIC=check |
| `preflight_write_failure_does_not_execute_target` | 1568–1633 | 66 | 追加・移動先 | 出力・終了 |
| `unsupported_commands_hide_secret_option_values` | 1636–1658 | 23 | 追加・移動先 | 出力・終了 |
| `missing_option_values_do_not_expose_secret_registrations` | 1662–1721 | 60 | 追加・移動先 | 効果・範囲／出力・終了／報告・交換出力／--allow-effects, --preflight, --work |
| `test_check_report_preserves_config_and_entry_diagnostic_order` | 1724–1769 | 46 | 追加・移動先 | E0318, E0930／出力・終了／報告・交換出力 |
| `check_usage_reports_respect_option_scope_and_argument_order` | 1774–2119 | 346 | 変更 | 型・署名／効果・範囲／出力・終了／判定・証明・上限／報告・交換出力／--work, /example/work, check |
| `cli_process_contracts` | 2121–2503 | 383 | 変更 | E0101／効果・範囲／出力・終了／判定・証明・上限／報告・交換出力／hello.bnt, unexpected argument `--help`, unexpected argument `--version=json` |
| `mapped_host_warning_is_reported_once_and_denied_only_on_request` | 4063–4120 | 58 | 追加・移動先 | W0405／出力・終了／判定・証明・上限／報告・交換出力 |

### tests/cli_process/formal_check.rs

[crates/benitoite/tests/cli_process/formal_check.rs](../../../../../crates/benitoite/tests/cli_process/formal_check.rs)。CLI・診断・終了。435 行（+435/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `formal_check_exports_related_binding_types` | 41–124 | 84 | 追加・移動先 | 判定・証明・上限／報告・交換出力／v02-annotated, v03-arith, v04-alias |
| `formal_check_exports_selected_body_limits` | 128–241 | 114 | 追加・移動先 | 出力・終了／判定・証明・上限／報告・交換出力 |
| `formal_check_stops_at_rust_method_attribute_diagnostics` | 245–276 | 32 | 追加・移動先 | 出力・終了／判定・証明・上限／報告・交換出力／record-launch, trait-proof-steps.bnt, method-proof-steps-duplicate.bnt |
| `formal_check_reports_scope_host_and_reader_failures` | 279–435 | 157 | 追加・移動先 | E0932／出力・終了／判定・証明・上限／報告・交換出力／simple.bnt, outside.bnt, record-launch |

### tests/cli_process/limit_reports.rs

[crates/benitoite/tests/cli_process/limit_reports.rs](../../../../../crates/benitoite/tests/cli_process/limit_reports.rs)。CLI・診断・終了。1624 行（+1624/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `unrelated_disequalities_fit_default_proof_steps` | 47–70 | 24 | 追加・移動先 | 判定・証明・上限／報告・交換出力 |
| `limits_headers_are_rejected_outside_their_config_block` | 73–233 | 161 | 追加・移動先 | E0901, E0931／効果・範囲／出力・終了／報告・交換出力／package.bnt, allow-effects, E0901 |
| `command_line_limit_does_not_mask_invalid_project_settings` | 236–305 | 70 | 追加・移動先 | E0930, E0931／出力・終了／判定・証明・上限／報告・交換出力／package.bnt, E0930, dep/package.bnt |
| `project_proof_budget_is_applied_and_command_line_can_raise_it` | 357–420 | 64 | 追加・移動先 | E0475／判定・証明・上限／報告・交換出力 |
| `proof_budget_exhausts_the_query_without_losing_the_argument_relation` | 424–457 | 34 | 追加・移動先 | E0475／判定・証明・上限 |
| `fixed_budgets_do_not_accept_when_evidence_is_missing` | 461–582 | 122 | 追加・移動先 | E0208, E0435, E0519, E0601, E0609, R0101／型・署名／出力・終了／報告・交換出力／pattern: path, path: path |
| `proof_steps_report_function_limits_and_leaf_outcomes` | 588–876 | 289 | 追加・移動先 | E0474, E0475, E0481／型・署名／判定・証明・上限／報告・交換出力／annotated.bnt, steps.bnt, checkError |
| `proof_steps_report_attempts_only_when_requested` | 881–981 | 101 | 追加・移動先 | 型・署名／出力・終了／判定・証明・上限／報告・交換出力 |
| `proof_steps_reports_null_only_before_typechecking` | 985–1047 | 63 | 追加・移動先 | E0201, E0301／判定・証明・上限／name.bnt, checkError, E0301 |
| `limits_report_command_line_values_and_defaults` | 1051–1110 | 60 | 追加・移動先 | package.bnt |
| `dependency_packages_report_their_conditions_and_function_limits` | 1117–1201 | 85 | 追加・移動先 | 判定・証明・上限／deps/first, main.bnt, First |
| `implementation_method_limit_exhaustion_points_to_the_integer` | 1258–1281 | 24 | 追加・移動先 | E0475／判定・証明・上限／報告・交換出力 |
| `method_proof_steps_accept_at_the_limit_and_stop_one_step_over` | 1285–1308 | 24 | 追加・移動先 | 判定・証明・上限 |
| `implementation_method_limits_reach_queries_and_cli_reports` | 1407–1624 | 218 | 追加・移動先 | 出力・終了／判定・証明・上限／報告・交換出力／fixed |

### tests/cli_process/scoped_diagnostics.rs

[crates/benitoite/tests/cli_process/scoped_diagnostics.rs](../../../../../crates/benitoite/tests/cli_process/scoped_diagnostics.rs)。CLI・診断・終了。1008 行（+287/−47）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `scoped_diagnostic_fields_and_effect_repairs_reach_cli` | 52–336 | 285 | 変更 | E0401, E0407, E0513, E0519, E0520／型・署名／効果・範囲／報告・交換出力／effect-arguments, E0513, effect `Ask` takes no type or scope arguments |
| `scoped_diagnostic_json_preserves_range_shapes` | 340–416 | 77 | 追加・移動先 | E0519／型・署名／based, {cwd}/data/a, {root}/data/** |
| `scoped_diagnostic_json_distinguishes_all_from_missing_ranges` | 420–450 | 31 | 追加・移動先 | E0519 |
| `scoped_diagnostic_json_names_the_implement_method` | 454–471 | 18 | 追加・移動先 | E0519 |
| `scoped_diagnostic_json_separates_clause_variable_and_operation_names` | 475–496 | 22 | 追加・移動先 | E0519／function sample(first: Scope.PathIn,, function sample[range R: path](first: Scope.PathIn[R], |
| `scoped_projection_and_widening_guidance_repairs_are_accepted` | 721–938 | 218 | 変更 | E0401, E0519／効果・範囲／Scope.PathIn, String, Scope.ScopeError |
| `path_base_warning_remains_when_run_observes_the_same_base` | 944–1008 | 65 | 追加・移動先 | W0406／出力・終了／報告・交換出力／main.bnt |

### tests/cli_process/scoped_reports.rs

[crates/benitoite/tests/cli_process/scoped_reports.rs](../../../../../crates/benitoite/tests/cli_process/scoped_reports.rs)。CLI・診断・終了。892 行（+613/−7）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `declared_bounds_preserve_normal_forms_in_all_report_readers` | 55–268 | 214 | 変更 | 効果・範囲／報告・交換出力／ uses File.Read, redundant, v6-cidr |
| `based_and_secret_contracts_match_allowed_effects_by_name` | 390–457 | 68 | 追加・移動先 | E0512／効果・範囲／出力・終了／報告・交換出力 |
| `dependency_based_contracts_report_from_the_entry_root` | 463–528 | 66 | 追加・移動先 | E0512／効果・範囲／出力・終了／報告・交換出力／package.bnt, deps/kit/package.bnt, deps/kit/Helper.bnt |
| `entry_contracts_report_declared_atoms_with_origins_and_check_observations` | 553–818 | 266 | 追加・移動先 | 型・署名／効果・範囲／出力・終了／報告・交換出力／Clock.Time, Console.Read, Console.Write |
| `unregistered_path_bases_do_not_depend_on_check_observation` | 824–892 | 69 | 追加・移動先 | 効果・範囲／出力・終了／報告・交換出力／main.bnt |

### tests/cli_process/test_reports.rs

[crates/benitoite/tests/cli_process/test_reports.rs](../../../../../crates/benitoite/tests/cli_process/test_reports.rs)。CLI・診断・終了。386 行（+386/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `test_check_limits_are_per_target` | 42–260 | 219 | 追加・移動先 | E0101, E0475／出力・終了／判定・証明・上限／報告・交換出力／low/package.bnt, high/package.bnt, checkError |
| `test_check_reports_carry_contracts_and_limits_only_in_version_one` | 266–386 | 121 | 追加・移動先 | 効果・範囲／判定・証明・上限／reads |

### tests/coverage_export.rs

[crates/benitoite/tests/coverage_export.rs](../../../../../crates/benitoite/tests/coverage_export.rs)。交換の書き手・読者。1450 行（+244/−16）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `export_named_coverage` | 801–847 | 47 | 変更 | 受理・診断／型・署名／報告・交換出力 |
| `export_coverage`（ignored） | 931–1030 | 100 | 変更 | 報告・交換出力 |
| `export_batch4_integer` | 1034–1179 | 146 | 変更 | E0601／受理・診断／効果・範囲／判定・証明・上限／報告・交換出力／ case -9223372036854775808..9223372036854775807 -> (), split |
| `refinement_comparison_source_diagnostics` | 1187–1267 | 81 | 追加・移動先 | 受理・診断／判定・証明・上限／{name}: expected {expected:?}, got {:#?} |
| `refinement_comparison_constant_values` | 1270–1356 | 87 | 追加・移動先 | 受理・診断／型・署名／{input}: {:?} |
| `scalar_source_arms_preserve_selection` | 1359–1450 | 92 | 変更 | 受理・診断／型・署名／出力・終了／核・命令／scalar-arms.bnt |

### tests/declarations.rs

[crates/benitoite/tests/declarations.rs](../../../../../crates/benitoite/tests/declarations.rs)。交換の書き手・読者。3582 行（+1064/−30）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `complete_standard_declarations_agree_with_type_checking` | 462–657 | 196 | 追加・移動先 | 受理・診断／型・署名／効果・範囲／判定・証明・上限／modules, schemes, variance |
| `external_cannot_return_path_bases_or_path_in` | 663–730 | 68 | 追加・移動先 | E1010／受理・診断／main.bnt, {result_type}: {:?} |
| `checked_lists_hide_representation_and_bind_indices_to_their_list` | 734–842 | 109 | 変更 | E0303, E0304, E0340, E0402／受理・診断／Range, CheckedLength |
| `inventory_writes_refined_signatures` | 1093–1144 | 52 | 追加・移動先 | 型・署名／効果・範囲／報告・交換出力 |
| `inventory_reads_refined_fields_and_aliases` | 1149–1320 | 172 | 追加・移動先 | 受理・診断／型・署名／報告・交換出力／module, public, package |
| `inventory_json_preserves_resolved_types_order_spans_and_input_hashes` | 1322–1448 | 127 | 変更 | 型・署名／報告・交換出力／package.bnt, deps/toolkit/package.bnt, deps/toolkit/Helpers.bnt |
| `inventory_preserves_ranges_and_standard_signature_relationships` | 1626–1722 | 97 | 変更 | 型・署名／効果・範囲／報告・交換出力／People.bnt, Benitoite.Scope, checkPathIn |
| `file_uses_loading_merges_functions_and_rejects_config_declarations` | 1873–1936 | 64 | 変更 | E0912／受理・診断／main.bnt, Helper.bnt |

### tests/desugar_export.rs

[crates/benitoite/tests/desugar_export.rs](../../../../../crates/benitoite/tests/desugar_export.rs)。交換の書き手・読者。4735 行（+3548/−220）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `exported_selected_proof_steps_by_body` | 58–181 | 124 | 追加・移動先 | 受理・診断／判定・証明・上限／核・命令 |
| `exported_selected_proof_steps_by_body_rejects_config_free_typecheck` | 184–239 | 56 | 追加・移動先 | 受理・診断／型・署名／判定・証明・上限／核・命令 |
| `export_refinement_predicates_match_lean_json` | 242–245 | 4 | 追加・移動先 | 関数名と本体を参照 |
| `export_refinement_variables_follow_lean_closing` | 248–251 | 4 | 追加・移動先 | 関数名と本体を参照 |
| `export_refinement_mapping_failure_stops` | 253–256 | 4 | 追加・移動先 | 関数名と本体を参照 |
| `export_refinement_unwritable_constructor_stops` | 258–261 | 4 | 追加・移動先 | 関数名と本体を参照 |
| `export_connection_examples` | 278–398 | 121 | 追加・移動先 | E0474／受理・診断／型・署名／判定・証明・上限／報告・交換出力／connection-proof.bnt, connection-proof-rejected.bnt, connection-dependent.bnt |
| `exports_external_declarations_and_calls` | 402–545 | 144 | 追加・移動先 | 受理・診断／型・署名／報告・交換出力 |
| `exports_deep_external_paths` | 549–697 | 149 | 追加・移動先 | E0401, E1008／受理・診断／型・署名／報告・交換出力／transfer(x: Batch[Alias]), probe(x: Batch[Cell]) |
| `export_width_smoke` | 702–836 | 135 | 変更 | 受理・診断／報告・交換出力／signed, unsigned, {name}: {:?} |
| `export_known_scope_failures_as_excluded` | 973–1069 | 97 | 変更 | E0459, E0460, E0461, E0462／old-pattern, S.CheckedPath, S.ScopeError |
| `exports_refinement_check_core_exchange` | 1232–1254 | 23 | 追加・移動先 | 受理・診断／報告・交換出力／golden |
| `export_function_proof_steps_golden` | 1294–1341 | 48 | 追加・移動先 | 型・署名／判定・証明・上限／報告・交換出力 |
| `entry_failures_use_repository_relative_directories` | 1346–1379 | 34 | 追加・移動先 | 報告・交換出力／entry: {:?} |
| `export_desugar_corpus`（ignored） | 1389–1452 | 64 | 変更 | 効果・範囲／報告・交換出力／entry: {:?}, golden, desugar annotations [positions, different from R]: {:?} |
| `export_fmt_header_preserves_rejection` | 1455–1476 | 22 | 追加・移動先 | E0908, E0910 |
| `export_desugar_corpus_p1_sample`（ignored） | 1509–1520 | 12 | 追加・移動先 | 報告・交換出力 |
| `export_rejection_diagnostics_match_check` | 1523–1597 | 75 | 追加・移動先 | E0108, E0401, E0922／型・署名／出力・終了／判定・証明・上限／報告・交換出力／testdata/lexical/unterminated_string.bnt, E0108 |
| `export_independent_program_exchange` | 1601–1618 | 18 | 変更 | 受理・診断／報告・交換出力／independent-program |
| `export_rejects_constref_in_value_position` | 1623–1672 | 50 | 変更 | 受理・診断／核・命令／constant-position.bnt |
| `export_preserves_decimal_mantissas_as_exact_json_integers` | 1677–1715 | 39 | 変更 | 受理・診断／decimal-mantissas.bnt, decimal |
| `export_preserves_float64_bits_and_numeric_strings` | 1719–1749 | 31 | 変更 | 受理・診断／報告・交換出力／float64-bits.bnt, float64 |
| `export_accepts_generated_guard_local_handler` | 1754–1785 | 32 | 変更 | 受理・診断／guard-scope.bnt, random |
| `export_accepts_generated_placeholder_escapes` | 1790–1823 | 34 | 変更 | 受理・診断／placeholder-escapes.bnt, random |
| `export_named_types_smoke` | 1827–1865 | 39 | 変更 | 受理・診断／型・署名／報告・交換出力／named-types.bnt, named-types |
| `export_named_declarations_smoke` | 1870–1946 | 77 | 変更 | 受理・診断／型・署名／核・命令／報告・交換出力／named-declarations.bnt |
| `export_batch2_op` | 1950–1988 | 39 | 変更 | 受理・診断／{name}: {:?} |
| `export_batch2_character` | 1991–2041 | 51 | 変更 | 受理・診断／型・署名／character-domain, golden |
| `export_batch2_failure` | 2124–2269 | 146 | 変更 | E0515／受理・診断／型・署名／効果・範囲／判定・証明・上限／failure-polymorphic, failure-handlers, failure-values |
| `export_scope_tables_smoke` | 2272–2275 | 4 | 変更 | 関数名と本体を参照 |
| `export_refined_constant_with_matching_core_type` | 2292–2331 | 40 | 追加・移動先 | 型・署名／核・命令／refined-constant.bnt |
| `constant_proof_steps_follow_the_declaration_through_export` | 2333–2538 | 206 | 追加・移動先 | E0475／受理・診断／型・署名／判定・証明・上限／核・命令／function value(), value |
| `export_accepts_refined_type_in_user_positions` | 2541–2610 | 70 | 追加・移動先 | E0474／受理・診断／型・署名／判定・証明・上限／核・命令／summary-beyond, return ys |
| `export_refined_call_results_follow_lean_closing` | 2704–2816 | 113 | 追加・移動先 | E0474／受理・診断／型・署名／localJson, nonvalueJson, escapingJson |
| `export_refined_comparisons_match_lean_json` | 2831–2971 | 141 | 追加・移動先 | E0474／受理・診断／型・署名／効果・範囲／判定・証明・上限／核・命令／報告・交換出力／Integer8, Integer16, Integer32 |
| `export_refined_types_in_destructured_positions` | 2974–3082 | 109 | 追加・移動先 | 型・署名／核・命令／dictionary, lambda, interpolation |
| `export_refined_positions_are_covered` | 3098–3475 | 378 | 追加・移動先 | E0474／受理・診断／型・署名／判定・証明・上限／核・命令／報告・交換出力／first, List.head(xs: xs), mapped |
| `export_dependent_function_type` | 3478–3514 | 37 | 追加・移動先 | 型・署名／効果・範囲 |
| `export_unannotated_binding_keeps_relation_out_of_expression_types` | 3518–3606 | 89 | 追加・移動先 | 受理・診断／型・署名／unannotated-binding.bnt, {node:?}: {:?}, unannotated-binding |
| `equality_selection_type_matches_core_type_argument` | 3627–3691 | 65 | 追加・移動先 | 型・署名／opaque-wrapper-equality, refined-equality-positions |
| `export_records_generated_tester_once` | 3694–3728 | 35 | 追加・移動先 | 型・署名／tester |
| `export_preserves_range_parameter_context` | 3732–3818 | 87 | 追加・移動先 | 受理・診断／型・署名／核・命令／range-parameter.bnt |
| `export_refined_record_fields_and_accessor_results` | 3821–3888 | 68 | 追加・移動先 | record |
| `export_alias_declarations_preserve_value_and_type_binders` | 3891–3977 | 87 | 追加・移動先 | E0471／受理・診断／型・署名／captured-alias-argument.bnt |
| `export_alias_range_groups` | 3981–4085 | 105 | 追加・移動先 | E0520／受理・診断／型・署名／報告・交換出力／path-endpoint, two-endpoints, mixed |
| `export_alias_range_review_shapes` | 4089–4225 | 137 | 追加・移動先 | 受理・診断／型・署名／効果・範囲／判定・証明・上限／報告・交換出力／names, mixedRows, alias-range-group-effects.bnt |
| `export_class_inference_core_arguments` | 4229–4270 | 42 | 追加・移動先 | 受理・診断／型・署名／核・命令／class-inference.bnt |
| `export_operator_reference_core_arguments` | 4273–4392 | 120 | 追加・移動先 | 受理・診断／型・署名／核・命令／reference-known, reference-delayed, {name}: {:?} |
| `export_checked_records_match_lean_types` | 4395–4510 | 116 | 追加・移動先 | E0474／受理・診断／型・署名／判定・証明・上限／lengthMinimum, lengthMaximum, checkedLength |
| `export_corpus_sample_with_refined_stdlib` | 4604–4700 | 97 | 追加・移動先 | 受理・診断／型・署名／報告・交換出力／stdlib/l40-collections.bnt, map-sample.bnt, eval/list_hof_order.bnt |
| `export_pipe_left_operand_closes_call_result` | 4704–4735 | 32 | 追加・移動先 | 受理・診断／pipe-left.bnt |

### tests/desugar_export/alias_ranges.rs

[crates/benitoite/tests/desugar_export/alias_ranges.rs](../../../../../crates/benitoite/tests/desugar_export/alias_ranges.rs)。交換の書き手・読者。263 行（+263/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `export_alias_range_atom_order` | 127–151 | 25 | 追加・移動先 | alias-range-atom-order, Network.Http.Connect |
| `export_alias_range_single_atom` | 155–168 | 14 | 追加・移動先 | alias-range-single-atom |
| `export_alias_range_effect_set` | 172–220 | 49 | 追加・移動先 | E0711／受理・診断／型・署名／効果・範囲／判定・証明・上限 |
| `export_alias_range_type_argument` | 224–236 | 13 | 追加・移動先 | 型・署名 |
| `reject_alias_range_callback_with_different_range` | 240–263 | 24 | 追加・移動先 | E0519／受理・診断／{requested}: {:?} |

### tests/desugar_export/at_entry.rs

[crates/benitoite/tests/desugar_export/at_entry.rs](../../../../../crates/benitoite/tests/desugar_export/at_entry.rs)。交換の書き手・読者。547 行（+547/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `at_entry_requires_explicit_acceptance` | 10–20 | 11 | 追加・移動先 | 判定・証明・上限 |
| `exports_at_entry_comparison` | 24–183 | 160 | 追加・移動先 | E0519／受理・診断／効果・範囲／判定・証明・上限／核・命令／報告・交換出力／{name} counterpart: {:?}, {name}: {} |
| `exports_at_runtime_correspondence` | 327–373 | 47 | 追加・移動先 | 受理・診断／判定・証明・上限／核・命令／報告・交換出力／runtime-ab, golden |
| `exports_entry_acceptance` | 402–547 | 146 | 追加・移動先 | 受理・診断／効果・範囲／判定・証明・上限／報告・交換出力／original, {name}: {:?}, mixed-lambda-bounds |

### tests/desugar_export/batch5.rs

[crates/benitoite/tests/desugar_export/batch5.rs](../../../../../crates/benitoite/tests/desugar_export/batch5.rs)。交換の書き手・読者。124 行（+4/−4）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `export_batch5_formats` | 7–103 | 97 | 変更 | 受理・診断／型・署名／効果・範囲／Integer, Integer8, Integer16 |

### tests/desugar_export/builtins.rs

[crates/benitoite/tests/desugar_export/builtins.rs](../../../../../crates/benitoite/tests/desugar_export/builtins.rs)。交換の書き手・読者。1736 行（+1412/−213）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `complete_standard_registry_agrees_with_checked_declarations` | 681–933 | 253 | 追加・移動先 | 型・署名／効果・範囲／source for {:?} |

### tests/desugar_export/catalog.rs

[crates/benitoite/tests/desugar_export/catalog.rs](../../../../../crates/benitoite/tests/desugar_export/catalog.rs)。交換の書き手・読者。752 行（+752/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `standard_opaque_application_keeps_type_arguments_in_corpus` | 631–696 | 66 | 追加・移動先 | 受理・診断／型・署名／効果・範囲／核・命令／opaque-application.bnt |

### tests/desugar_export/certificates.rs

[crates/benitoite/tests/desugar_export/certificates.rs](../../../../../crates/benitoite/tests/desugar_export/certificates.rs)。交換の書き手・読者。296 行（+296/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `export_logic_certificate_encodings` | 117–295 | 179 | 追加・移動先 | 判定・証明・上限／closed, linear, branch-equality |

### tests/desugar_export/exchange.rs

[crates/benitoite/tests/desugar_export/exchange.rs](../../../../../crates/benitoite/tests/desugar_export/exchange.rs)。交換の書き手・読者。8915 行（+6898/−1114）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `exchange_fields_follow_the_document_kind` | 319–373 | 55 | 追加・移動先 | 判定・証明・上限／報告・交換出力／header.proofSteps, header.rangeParams, header.tparamKinds |
| `exchange_match_arms_preserve_value_bindings` | 568–617 | 50 | 追加・移動先 | 核・命令 |
| `exchange_match_rejects_invalid_alternative_bindings` | 619–647 | 29 | 追加・移動先 | 核・命令 |
| `exchange_rejects_unmappable_lambda_annotation` | 649–711 | 63 | 追加・移動先 | 受理・診断／型・署名／核・命令／lambda-annotation.bnt |
| `export_refinement_check_core_call` | 845–935 | 91 | 追加・移動先 | 受理・診断／型・署名／判定・証明・上限／核・命令／refinement-check-core.bnt |
| `export_standard_body_selection` | 7180–7225 | 46 | 追加・移動先 | 核・命令 |
| `standard_body_trust_partition` | 7228–7281 | 54 | 追加・移動先 | 型・署名 |
| `standard_reference_writer_uses_checked_ids_and_catalog_bodies` | 7326–7509 | 184 | 追加・移動先 | 型・署名／効果・範囲／核・命令／Trait.Monoid.String.super.Semigroup, Example.pathBases, Console.readLine |
| `export_standard_bodies`（ignored） | 7512–7681 | 170 | 追加・移動先 | 型・署名／核・命令／報告・交換出力／Benitoite.Range.CheckedInteger, Benitoite.Range.CheckedLength, Benitoite.Range.CheckedIndex |

### tests/desugar_export/interval.rs

[crates/benitoite/tests/desugar_export/interval.rs](../../../../../crates/benitoite/tests/desugar_export/interval.rs)。交換の書き手・読者。1061 行（+344/−42）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `export_interval_range` | 291–363 | 73 | 変更 | 受理・診断／報告・交換出力／range-existing, fake-range, {name}: {:?} |

### tests/desugar_export/lib.rs

[crates/benitoite/tests/desugar_export/lib.rs](../../../../../crates/benitoite/tests/desugar_export/lib.rs)。交換の書き手・読者。311 行（+28/−38）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `refinement_exchange_contracts_match_lean` | 19–25 | 7 | 追加・移動先 | 関数名と本体を参照 |
| `typed_try_exchange_matches_independent_corpus_ten` | 43–259 | 217 | 変更 | 型・署名／効果・範囲／報告・交換出力／[E: Trait.Show], Result[Integer, E],  or die |

### tests/desugar_export/method_proof_steps.rs

[crates/benitoite/tests/desugar_export/method_proof_steps.rs](../../../../../crates/benitoite/tests/desugar_export/method_proof_steps.rs)。交換の書き手・読者。266 行（+266/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `method_proof_steps_golden_copies_match_fixtures` | 13–63 | 51 | 追加・移動先 | 型・署名／method-proof-steps-owned.bnt, method-proof-steps-owned.mode, method-proof-steps-owned.exit |
| `method_proof_steps_exchange_preserves_the_owning_body` | 65–75 | 11 | 追加・移動先 | method-proof-steps-owned.bnt |
| `method_proof_steps_exchange_preserves_the_dependency_body` | 77–95 | 19 | 追加・移動先 | method-proof-steps-project |
| `method_proof_steps_export_retains_the_rust_rejection` | 229–266 | 38 | 追加・移動先 | 報告・交換出力／trait-proof-steps, method-proof-steps-duplicate, method-proof-steps-zero |

### tests/desugar_export/named.rs

[crates/benitoite/tests/desugar_export/named.rs](../../../../../crates/benitoite/tests/desugar_export/named.rs)。交換の書き手・読者。2292 行（+1537/−108）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `export_named_calls_smoke` | 145–228 | 84 | 変更 | 受理・診断／型・署名／核・命令／報告・交換出力／named-calls |
| `export_named_static_calls_smoke` | 237–363 | 127 | 変更 | 型・署名／報告・交換出力／partial (fn:1), pipe (fn:2), mixed (fn:3) |
| `standard_library_calls_require_named_arguments` | 366–405 | 40 | 変更 | E0449／受理・診断／型・署名／核・命令／positional-map.bnt |
| `export_refined_stdlib_header_and_builtin` | 410–611 | 202 | 追加・移動先 | 型・署名／判定・証明・上限／核・命令／HalfToEven, HalfAwayFromZero, TowardZero |
| `exports_match_coverage_with_handler_range_before_enclosing_range` | 760–818 | 59 | 追加・移動先 | 効果・範囲／報告・交換出力／golden, handler-range-match |
| `export_corpus_sample_with_refined_stdlib_body_refs` | 821–908 | 88 | 追加・移動先 | 報告・交換出力／golden |
| `export_generated_record_property` | 914–966 | 53 | 変更 | 受理・診断／報告・交換出力／golden, generated-record-property, Benitoite.Test.Property.check |
| `export_general_named_programs` | 968–1054 | 87 | 変更 | 受理・診断／核・命令／報告・交換出力／named_order, named_escape, named_tail |
| `export_checked_positional_constructor_holes` | 1056–1086 | 31 | 変更 | 型・署名／核・命令／報告・交換出力／named-positional-holes |
| `export_named_annotation_without_named_calls` | 1090–1106 | 17 | 変更 | 核・命令／報告・交換出力／named-annotation-only |
| `export_extensible_package` | 1110–1211 | 102 | 変更 | 受理・診断／型・署名／報告・交換出力／golden, extensible-package |
| `export_extensible_source` | 1215–1283 | 69 | 変更 | 受理・診断／golden, extensible-source, Detail |
| `export_hole_argument_plans` | 1287–1347 | 61 | 変更 | 型・署名／核・命令／報告・交換出力／sample, golden, t2-holes.bnt |
| `export_dependent_lambda_annotations` | 1350–1597 | 248 | 追加・移動先 | 型・署名／効果・範囲／報告・交換出力／golden, dependent-lambda-annotations, twoHoles |
| `export_checked_index_replay` | 1619–1634 | 16 | 追加・移動先 | 報告・交換出力／golden, checked-index-replay |
| `export_effect_issuers_and_range` | 1875–2174 | 300 | 追加・移動先 | E0201, E0510, E0519／受理・診断／型・署名／効果・範囲／判定・証明・上限／核・命令／報告・交換出力／environment-complete, environment-unused-issuer, ordinary-complete |
| `export_ranged_method` | 2177–2257 | 81 | 追加・移動先 | E0519／受理・診断／効果・範囲／判定・証明・上限／報告・交換出力／golden, ranged-method-valid, methods |

### tests/desugar_export/proof_queries.rs

[crates/benitoite/tests/desugar_export/proof_queries.rs](../../../../../crates/benitoite/tests/desugar_export/proof_queries.rs)。交換の書き手・読者。2696 行（+2696/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `corpus_nesting_limit_reaches_proof_solver` | 1665–1682 | 18 | 追加・移動先 | 判定・証明・上限 |
| `several_rows_are_written_in_query_order` | 1684–1692 | 9 | 追加・移動先 | 関数名と本体を参照 |
| `selected_body_limits_and_response_keys_follow_the_bound_corpus` | 1694–1790 | 97 | 追加・移動先 | 判定・証明・上限／報告・交換出力 |
| `constant_initializers_use_the_nearest_explicit_limit_at_each_query` | 1792–1876 | 85 | 追加・移動先 | 型・署名／判定・証明・上限／報告・交換出力 |
| `constants_after_partial_application_holes_use_declaration_limits` | 1878–1933 | 56 | 追加・移動先 | 型・署名／報告・交換出力 |
| `catalog_body_keeps_its_fixed_limit_in_a_multiplied_exchange` | 1935–1993 | 59 | 追加・移動先 | 報告・交換出力／stdlib:Benitoite.Trait.Trait.Show[Boolean], Trait.Show.Integer |
| `too_many_actions_stop_before_the_response_is_written` | 2055–2076 | 22 | 追加・移動先 | 関数名と本体を参照 |
| `later_attempts_shift_their_reservation_numbers` | 2078–2102 | 25 | 追加・移動先 | 関数名と本体を参照 |
| `sliced_rows_are_lifted_or_solved_again` | 2104–2155 | 52 | 追加・移動先 | 判定・証明・上限 |
| `verification_over_its_budget_falls_back` | 2157–2205 | 49 | 追加・移動先 | 型・署名／判定・証明・上限 |
| `sliced_certificate_lifts_to_the_full_premises` | 2207–2261 | 55 | 追加・移動先 | 型・署名／判定・証明・上限 |
| `nesting_limit_is_derived_from_the_measured_shapes` | 2263–2268 | 6 | 追加・移動先 | 関数名と本体を参照 |
| `streamed_responses_match_the_json_value_serialization` | 2270–2312 | 43 | 追加・移動先 | 判定・証明・上限／報告・交換出力 |
| `record_field_projection_exchange` | 2315–2404 | 90 | 追加・移動先 | 判定・証明・上限 |
| `collection_literal_length_exchange` | 2406–2666 | 261 | 追加・移動先 | 判定・証明・上限／報告・交換出力／bytes, constant on the left, non-strict inequalities |
| `accounting_rejects_missing_work_and_reservation_overflow` | 2668–2695 | 28 | 追加・移動先 | 関数名と本体を参照 |

### tests/desugar_export/proof_query_slice.rs

[crates/benitoite/tests/desugar_export/proof_query_slice.rs](../../../../../crates/benitoite/tests/desugar_export/proof_query_slice.rs)。交換の書き手・読者。572 行（+572/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `no_kept_premise_lifts_to_discarding_every_premise` | 468–476 | 9 | 追加・移動先 | 関数名と本体を参照 |
| `first_and_last_premises_are_discarded` | 478–487 | 10 | 追加・移動先 | 関数名と本体を参照 |
| `split_keys_and_coefficients_move_to_the_full_key_table` | 489–553 | 65 | 追加・移動先 | 関数名と本体を参照 |
| `lemma_leaves_are_not_lifted` | 555–571 | 17 | 追加・移動先 | 関数名と本体を参照 |

### tests/desugar_export/range_budget.rs

[crates/benitoite/tests/desugar_export/range_budget.rs](../../../../../crates/benitoite/tests/desugar_export/range_budget.rs)。交換の書き手・読者。210 行（+28/−23）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `export_range_budget_sources` | 52–210 | 159 | 変更 | 受理・診断／型・署名／効果・範囲／判定・証明・上限／核・命令／報告・交換出力／range-budget.bnt, {name}: {:?} |

### tests/desugar_export/range_sources.rs

[crates/benitoite/tests/desugar_export/range_sources.rs](../../../../../crates/benitoite/tests/desugar_export/range_sources.rs)。交換の書き手・読者。176 行（+55/−31）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `export_range_sources` | 6–176 | 171 | 変更 | E0519／受理・診断／型・署名／効果・範囲／判定・証明・上限／報告・交換出力／{name}: {:?} |

### tests/desugar_export/result_annotations.rs

[crates/benitoite/tests/desugar_export/result_annotations.rs](../../../../../crates/benitoite/tests/desugar_export/result_annotations.rs)。交換の書き手・読者。340 行（+340/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `exported_match_result_annotations_follow_return_positions` | 9–116 | 108 | 追加・移動先 | 型・署名／match-result-annotations, armReturn, scrutineeMatch |
| `tail_match_count_follows_lean_replacements` | 123–155 | 33 | 追加・移動先 | float_and_list_wild |
| `exported_shadow_binding_type_keeps_inferred_relation` | 158–183 | 26 | 追加・移動先 | f02_bindings |
| `export_annotation_rejection_sources`（ignored） | 187–340 | 154 | 追加・移動先 | 受理・診断／報告・交換出力／match-result, tail-match-result, shadow-binding |

### tests/desugar_export/scope.rs

[crates/benitoite/tests/desugar_export/scope.rs](../../../../../crates/benitoite/tests/desugar_export/scope.rs)。交換の書き手・読者。214 行（+83/−49）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `rejects_range_index_equal_to_signature_bound` | 111–119 | 9 | 変更 | 関数名と本体を参照 |

### tests/desugar_export/scope_tables.rs

[crates/benitoite/tests/desugar_export/scope_tables.rs](../../../../../crates/benitoite/tests/desugar_export/scope_tables.rs)。交換の書き手・読者。924 行（+84/−114）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `exports_closed_candidate_atoms_from_signatures_and_calls` | 27–67 | 41 | 変更 | 型・署名 |
| `exports_used_path_checks_with_range_variables_only_in_signatures` | 71–141 | 71 | 変更 | 受理・診断／型・署名／核・命令／報告・交換出力／path-in-export.bnt |
| `exports_request_content_as_the_same_record_type_in_declarations_and_signatures` | 146–238 | 93 | 変更 | 受理・診断／型・署名／核・命令／報告・交換出力／request-in-export.bnt |
| `records_range_variables_outside_signatures_and_rejects_invalid_signature_indices` | 522–584 | 63 | 追加・移動先 | 受理・診断／型・署名／効果・範囲／判定・証明・上限／scope-boundary.bnt, wrong-kind |
| `exports_closed_type_and_atom_indices_without_losing_ip_precision` | 586–661 | 76 | 変更 | 受理・診断／型・署名／効果・範囲／closed-indices.bnt |
| `exports_all_unused_operations_from_complete_stdlib` | 663–740 | 78 | 変更 | 受理・診断／unused-operations.bnt, Benitoite.IO.File.readBytes, Benitoite.IO.File.writeBytes |
| `exports_effect_atoms_in_lean_code_order` | 798–923 | 126 | 変更 | 受理・診断／型・署名／効果・範囲／atom-order.bnt, 0.0.0.1, 0.0.0.2 |
| `rejects_range_variables_outside_signatures_and_invalid_signature_indices` | 575–629 | 55 | 旧版のみ | 受理・診断／型・署名／効果・範囲／判定・証明・上限／scope-boundary.bnt, wrong-kind |

### tests/external_signals.rs

[crates/benitoite/tests/external_signals.rs](../../../../../crates/benitoite/tests/external_signals.rs)。CLI・診断・終了。236 行（+2/−1）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `wasmtime_process_probe` | 54–138 | 85 | 変更 | 出力・終了 |

### tests/fmt_command.rs

[crates/benitoite/tests/fmt_command.rs](../../../../../crates/benitoite/tests/fmt_command.rs)。フォーマッタ。788 行（+60/−19）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `usage_errors_have_two_lines_and_exit_two` | 308–341 | 34 | 変更 | 出力・終了／判定・証明・上限／option `--deny-warnings` is not accepted by `fmt`, option `--proof-steps` is not accepted by `fmt`, option `--secrets` is not accepted by `fmt` |
| `directory_walk_formats_package_settings` | 536–577 | 42 | 変更 | E0201／出力・終了 |

### tests/interrupt_process.rs

[crates/benitoite/tests/interrupt_process.rs](../../../../../crates/benitoite/tests/interrupt_process.rs)。CLI・診断・終了。644 行（+9/−9）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `sigint_interrupts_stdin_and_preserves_output_after_the_ready_line` | 319–335 | 17 | 変更 | 関数名と本体を参照 |
| `sigint_interrupts_tail_recursive_computation` | 357–380 | 24 | 変更 | 関数名と本体を参照 |

### tests/l10_console_clock_process.rs

[crates/benitoite/tests/l10_console_clock_process.rs](../../../../../crates/benitoite/tests/l10_console_clock_process.rs)。ランタイム・VM・標準／外部操作。258 行（+15/−1）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `command_defaults_record_update_and_instant_accessor` | 17–97 | 81 | 変更 | 受理・診断／型・署名／出力・終了／核・命令／l10.bnt |

### tests/l21_json.rs

[crates/benitoite/tests/l21_json.rs](../../../../../crates/benitoite/tests/l21_json.rs)。ランタイム・VM・標準／外部操作。551 行（+278/−1）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `refined_record_decode_checks_in_order` | 292–400 | 109 | 追加・移動先 | 型・署名／valid, Result.Ok(Span(low: 0, high: 3)), whole |
| `refined_decode_rejects_first_failing_field` | 404–494 | 91 | 追加・移動先 | 判定・証明・上限／count below minimum, all fields invalid, count, Integer{n \| 3 <= n and n <= 12} |
| `refinement_check_does_not_refine_source_before_match` | 497–551 | 55 | 追加・移動先 | E0474／受理・診断／型・署名／source before match, need(value: x), checked value |

### tests/l32_http_client.rs

[crates/benitoite/tests/l32_http_client.rs](../../../../../crates/benitoite/tests/l32_http_client.rs)。ランタイム・VM・標準／外部操作。1040 行（+95/−2）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `send_in_uses_retained_endpoint` | 248–322 | 75 | 追加・移動先 | 受理・診断／型・署名／核・命令／retained-endpoint.bnt |

### tests/named_arguments.rs

[crates/benitoite/tests/named_arguments.rs](../../../../../crates/benitoite/tests/named_arguments.rs)。型検査・証明・効果。1868 行（+15/−4）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `final_higher_order_contracts_preserve_parameter_order` | 1124–1196 | 73 | 変更 | E0454／受理・診断／型・署名／出力・終了／核・命令／final-callback-order.bnt, {params}: {:?} |
| `list_and_bytes_builders_keep_types_and_boundaries` | 1494–1745 | 252 | 変更 | E0401, E0451, E0463, E0464, E0465, E0466, E0501／受理・診断／型・署名／効果・範囲／核・命令／ListBuilder, ListBuilder[Integer], values |

### tests/network_faults.rs

[crates/benitoite/tests/network_faults.rs](../../../../../crates/benitoite/tests/network_faults.rs)。ランタイム・VM・標準／外部操作。334 行（+33/−4）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `an_unmatched_host_reaches_the_loopback_server` | 254–334 | 81 | 変更 | 受理・診断／型・署名／出力・終了／核・命令／unmatched.bnt |

### tests/open_062.rs

[crates/benitoite/tests/open_062.rs](../../../../../crates/benitoite/tests/open_062.rs)。ランタイム・VM・標準／外部操作。1115 行（+34/−20）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `open_062_r13_ready_line_arrives_while_another_task_computes` | 946–994 | 49 | 変更 | ready line before another task computes: {} |

### tests/package_command.rs

[crates/benitoite/tests/package_command.rs](../../../../../crates/benitoite/tests/package_command.rs)。CLI・診断・終了。960 行（+271/−20）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `add_and_update_record_hashes_effect_deltas_and_unchanged_state` | 108–147 | 40 | 変更 | E0919／効果・範囲／出力・終了 |
| `add_update_project_targets_preserve_limits_and_reject_other_files` | 151–219 | 69 | 追加・移動先 | E0927, E0930／効果・範囲／出力・終了／deps/words/Value.bnt |
| `update_requires_an_alias_to_record_a_previously_unhashed_dependency` | 222–236 | 15 | 追加・移動先 | 出力・終了 |
| `update_without_targets_checks_limits_without_listing_the_project` | 239–264 | 26 | 追加・移動先 | E0930／出力・終了 |
| `move_preserves_check_results_and_rolls_back_when_entry_is_read_only` | 267–321 | 55 | 変更 | E0126／出力・終了 |
| `move_rejects_invalid_limits_before_writing` | 324–357 | 34 | 追加・移動先 | E0902, E0930／出力・終了／報告・交換出力／E0902 |
| `rejected_commands_do_not_write_files_and_support_json_diagnostics` | 360–434 | 75 | 変更 | E0201, E0911, E0916, E0917, E0922, E0923, E0924, E0925, E0926／出力・終了／報告・交換出力／E0923, E0916, E0917 |
| `package_edits_validate_project_limits_outside_the_target_alias` | 437–531 | 95 | 追加・移動先 | E0901, E0902, E0930, E0931／出力・終了／報告・交換出力／deps/fresh, deps/words |
| `usage_errors_and_terminal_controls_do_not_change_other_files` | 644–691 | 48 | 変更 | E0927／出力・終了／判定・証明・上限／Local.bnt |
| `move_appends_to_comment_only_config_without_reformatting_comments` | 695–721 | 27 | 変更 | // no final newline   |
| `update_repairs_malformed_effects_and_reports_unknown_previous_contract` | 725–736 | 12 | 変更 | E0929／効果・範囲／出力・終了 |
| `config_destination_root_only_and_unhashed_dependencies` | 149–183 | 35 | 旧版のみ | 出力・終了 |

### tests/property_library.rs

[crates/benitoite/tests/property_library.rs](../../../../../crates/benitoite/tests/property_library.rs)。ランタイム・VM・標準／外部操作。1607 行（+829/−4）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `refined_roundtrip_holds_for_generated_values` | 123–184 | 62 | 追加・移動先 | 関数名と本体を参照 |
| `refined_generator_shapes_typecheck` | 258–662 | 405 | 追加・移動先 | E0401, E0474／受理・診断／型・署名／public function listOfLength[T](element:, scalar clamp, list body with supplied empty seed |
| `bounded_generators_meet_their_refinements` | 665–743 | 79 | 追加・移動先 | 効果・範囲 |
| `refine_shrinker_skips_failing_candidates` | 746–810 | 65 | 追加・移動先 | 判定・証明・上限 |
| `bounded_shrinkers_keep_refinements` | 813–872 | 60 | 追加・移動先 | 効果・範囲／判定・証明・上限 |
| `handwritten_whole_condition_generator_rechecks` | 875–931 | 57 | 追加・移動先 | 型・署名 |

### tests/random_programs.rs

[crates/benitoite/tests/random_programs.rs](../../../../../crates/benitoite/tests/random_programs.rs)。参照インタプリタと VM の差分。452 行（+24/−6）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `random_differential` | 164–236 | 73 | 変更 | progress: {completed}/{count}, counterexamples: {failures}, elapsed: {:?} |

### tests/refinement_domains.rs

[crates/benitoite/tests/refinement_domains.rs](../../../../../crates/benitoite/tests/refinement_domains.rs)。型検査・証明・効果。6974 行（+6974/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `o124_integer_widths_and_signs` | 81–116 | 36 | 追加・移動先 | E0447, E0474／受理・診断／integer widths and signs, integer8 positive literal, integer8 negative is not positive |
| `o125_byte_value_range` | 119–162 | 44 | 追加・移動先 | E0446, E0474／受理・診断／効果・範囲／byte bounds, byte upper endpoint, byte lower endpoint |
| `o126_character_value_range` | 166–191 | 26 | 追加・移動先 | E0474／受理・診断／効果・範囲／character bounds and comparison, character comparison holds, character comparison fails |
| `o127_string_character_range` | 196–223 | 28 | 追加・移動先 | E0474／受理・診断／string character ranges, characters inside the range, characters outside the range |
| `o128_float_and_float32` | 227–260 | 34 | 追加・移動先 | E0474／受理・診断／float membership classification and comparison, float literals satisfy their ranges, false branch does not exclude NaN |
| `o129_decimal_range_and_comparison` | 264–290 | 27 | 追加・移動先 | E0474／受理・診断／decimal representation and comparison, decimal scales normalize, decimal equality differs |
| `o130_string_lengths` | 294–320 | 27 | 追加・移動先 | E0474／受理・診断／string character and byte lengths, byte length and character count differ, two byte character is not three bytes |
| `o131_list_length` | 324–369 | 46 | 追加・移動先 | E0474／受理・診断／list length, same length flows, different lengths do not flow |
| `o132_bytes_length` | 373–409 | 37 | 追加・移動先 | E0474／受理・診断／bytes length, same bytes length flows, different bytes lengths do not flow |
| `o133_map_size_and_variance` | 413–471 | 59 | 追加・移動先 | E0401／受理・診断／map size and variance, map size flows, map value position is covariant |
| `o134_set_size_and_invariance` | 474–507 | 34 | 追加・移動先 | E0401／受理・診断／set size and variance, set size flows, set element position is invariant |
| `o135_record_fields_and_whole_condition` | 511–554 | 44 | 追加・移動先 | E0474／受理・診断／record fields and whole condition, field and whole refinement hold, field refinement fails |
| `record_field_projection_typecheck` | 556–641 | 86 | 追加・移動先 | E0474, E0475, E0519／受理・診断／判定・証明・上限／function probe, @proofSteps(1) function probe, record projection |
| `o136_dependent_endpoints_and_linear_relations` | 645–706 | 62 | 追加・移動先 | E0474／受理・診断／効果・範囲／value-dependent bounds and linear relations, dependent argument endpoint flows, dependent result endpoint flows |
| `o137_arithmetic_contracts` | 710–758 | 49 | 追加・移動先 | E0474／受理・診断／arithmetic result contracts, addition and negation carry their relations, subtraction does not prove the addition relation |
| `o138_branch_and_short_circuit_facts` | 762–819 | 58 | 追加・移動先 | E0474／受理・診断／facts from branches and short circuit, true branch carries the comparison, short circuit right operand sees the left fact |
| `o139_named_function_and_lambda_contracts` | 823–861 | 39 | 追加・移動先 | E0474／受理・診断／named function and lambda contracts, annotated lambda keeps its contract, lambda result must satisfy the expected result |
| `o140_higher_order_contracts` | 865–983 | 119 | 追加・移動先 | E0474／受理・診断／higher-order function contracts, callback result is covariant, callback argument is contravariant |
| `o141_permission_uses_and_target_membership` | 987–1022 | 36 | 追加・移動先 | E0519／受理・診断／authority and target membership, the caller's range variable covers itself, top does not cover the caller's range variable |
| `o142_nonempty_list_is_usable` | 1027–1212 | 186 | 追加・移動先 | E0474／受理・診断／型・署名／nonempty list operations, fromList success feeds head and tail, tail can be empty |
| `o143_same_length_index_is_usable` | 1217–1267 | 51 | 追加・移動先 | E0474／受理・診断／same-length safe indexing, same length refinements flow, checked index projection is safe |
| `o144_logic_measure_and_target_membership` | 1273–1329 | 57 | 追加・移動先 | E0401, E0470／受理・診断／logic measures and target membership, linear logic and builtin measures, target membership is kept |
| `o167_inference_restrictions_and_their_contrasts` | 1333–1699 | 367 | 追加・移動先 | E0202, E0342, E0401, E0454, E0469, E0470, E0474, E0475／受理・診断／型・署名／判定・証明・上限／inference restrictions and permitted contrasts, division in a refinement is rejected, linear arithmetic is accepted |
| `refinement_check_runs` | 1789–1809 | 21 | 追加・移動先 | 型・署名／判定・証明・上限／type Pos = Integer{x \| 0 < x} |
| `refinement_check_on_list_length` | 1810–1822 | 13 | 追加・移動先 | 型・署名／type NonEmpty = List[Integer]{xs \| 0 < List.length(xs)} |
| `refinement_check_on_record_refinement` | 1823–1839 | 17 | 追加・移動先 | 型・署名 |
| `refinement_check_value_evaluated_once` | 1840–1855 | 16 | 追加・移動先 | 関数名と本体を参照 |
| `refinement_check_uses_runtime_environment` | 1856–1870 | 15 | 追加・移動先 | 関数名と本体を参照 |
| `refinement_check_captured_environment` | 1871–1889 | 19 | 追加・移動先 | 関数名と本体を参照 |
| `refinement_check_none_sort_target` | 1890–1940 | 51 | 追加・移動先 | 型・署名 |
| `refinement_check_polymorphic_set_and_map_environment` | 1941–1962 | 22 | 追加・移動先 | 関数名と本体を参照 |
| `refinement_check_polymorphic_function_value` | 1963–2012 | 50 | 追加・移動先 | 型・署名 |
| `refinement_check_polymorphic_environment_two_data_types` | 2013–2048 | 36 | 追加・移動先 | 関数名と本体を参照 |
| `refinement_check_environment_with_data_collection` | 2049–2074 | 26 | 追加・移動先 | 関数名と本体を参照 |
| `refinement_check_on_recursive_data` | 2075–2113 | 39 | 追加・移動先 | 型・署名 |
| `refinement_check_in_dependent_arguments` | 2115–2261 | 147 | 追加・移動先 | E0407／受理・診断／型・署名／nested check, same(r: Refinement.check(value: observed(value: VALUE))), pipe check |
| `refinement_check_bare_and_widened_targets` | 2262–2285 | 24 | 追加・移動先 | 型・署名 |
| `dependent_function_result_local_obligations` | 2288–2337 | 50 | 追加・移動先 | E0474／受理・診断／function value, nested generic, dependent function result |
| `refinement_annotations_read_inferred_locals` | 2339–2461 | 123 | 追加・移動先 | E0401, E0469, E0474／受理・診断／型・署名／判定・証明・上限／set local, integer local, string local |
| `generic_type_arguments_in_dependent_arguments` | 2463–2516 | 54 | 追加・移動先 | E0407, E0474／受理・診断／generic dependent arguments |
| `generic_type_arguments_from_dependent_function_results` | 2518–2603 | 86 | 追加・移動先 | E0407／受理・診断／result, option, check |
| `value_arguments_instantiate_dependent_calls` | 2606–2700 | 95 | 追加・移動先 | E0401, E0474／受理・診断／direct value arguments, literal result retains its value, local result retains its caller binding |
| `float_classification_branches_follow_lean_rows` | 3339–3417 | 79 | 追加・移動先 | E0474／受理・診断／判定・証明・上限／finite true branch, Float, isFinite |
| `map_set_list_conversion_contracts` | 3419–3490 | 72 | 追加・移動先 | E0474／受理・診断／型・署名／Map/Set conversions, map toList length equals size, map fromList size need not equal length |
| `map_set_from_list_type_argument_inference` | 3492–3531 | 40 | 追加・移動先 | E0474／受理・診断／型・署名／Map/Set type argument inference, map fromList does not strengthen value elements, map fromList flows to an ordinary map parameter |
| `list_head_tail_append_precise_results` | 3536–3688 | 153 | 追加・移動先 | E0474／受理・診断／List head/tail/append, head None branch knows the list is empty, tail Some field is one shorter |
| `list_append_closing_rows_follow_lean_entry` | 3692–3802 | 111 | 追加・移動先 | E0474／受理・診断／判定・証明・上限／List append closing, append then replace the reference, append with a non-value argument loses the length relation |
| `list_map_filter_precise_results` | 3807–3910 | 104 | 追加・移動先 | E0474／受理・診断／判定・証明・上限／List map filter, map result has the length of xs, map result is not one longer than xs |
| `list_length_relations_follow_lean_entry` | 3911–4052 | 142 | 追加・移動先 | E0474／受理・診断／List length relations, prepend result is nonempty, bound prepend result is nonempty |
| `list_length_precise_result_positions` | 4053–4153 | 101 | 追加・移動先 | E0454, E0474／受理・診断／型・署名／List.length positions, length result equals the measure of its value argument, length result is not one larger |
| `range_integer_boundaries_and_error_show_are_preserved` | 4156–4175 | 20 | 追加・移動先 | 関数名と本体を参照 |
| `list_map_filter_bodies_check_as_user_definitions` | 4210–4274 | 65 | 追加・移動先 | E0474, E0475／受理・診断／効果・範囲／rest: ys, acc: List.append(xs: acc, x: y)), rest: ys, acc: acc), rest: ys, acc: List.append(xs: acc, x: x)) |
| `range_checked_projection_facts_follow_lean_entry` | 4277–4356 | 80 | 追加・移動先 | E0401, E0474／受理・診断／Range projections, the checked value passes the refined projection parameter, a Result cannot be used without matching success |
| `map_set_higher_precise_results` | 4359–4454 | 96 | 追加・移動先 | E0474／受理・診断／判定・証明・上限／Map Set higher, (a 上限), (b 対照) |
| `map_set_higher_bodies_check_as_user_definitions` | 4457–4496 | 40 | 追加・移動先 | E0474／受理・診断／効果・範囲／Map.filter / b109, Map[K, V], Map.fromList(selected) |
| `range_checked_type_positions_follow_lean_entry` | 4499–4567 | 69 | 追加・移動先 | E0401／受理・診断／型・署名／Checked positions, standard header, user header |
| `range_get_matches_the_retained_list_index` | 4570–4589 | 20 | 追加・移動先 | 関数名と本体を参照 |
| `range_public_projection_annotations_follow_lean_entry` | 4592–4657 | 66 | 追加・移動先 | E0474／受理・診断／public projections |
| `range_public_projection_parameters_follow_lean_entry` | 4659–4704 | 46 | 追加・移動先 | E0469, E0474／受理・診断／value, other, projection parameters |
| `range_checked_annotations_follow_lean_entry` | 4706–4753 | 48 | 追加・移動先 | E0474／受理・診断／direct, bound, other |
| `list_at_calls_follow_lean_entry` | 4757–4914 | 158 | 追加・移動先 | E0474／受理・診断／nested bound, conjunction, bound conjunction |
| `and_condition_boundaries_follow_lean_entry` | 4915–4964 | 50 | 追加・移動先 | E0474／受理・診断／or true branch, 0 <= i or i < n, nonneg(k: i) |
| `range_get_from_calls_follow_lean_entry` | 4965–5002 | 38 | 追加・移動先 | E0474／受理・診断／mapped local, , f: function(value: Integer) -> Integer, mapped direct |
| `list_literal_lengths_follow_lean_entry` | 5003–5053 | 51 | 追加・移動先 | E0474／受理・診断／computed element, [1, block 2 end block], computed element overclaim |
| `list_literal_arguments_follow_lean_entry` | 5054–5122 | 69 | 追加・移動先 | E0474／受理・診断／different source length, [1, 2], local elements wrong length |
| `parenthesized_values_follow_lean_entry` | 5123–5149 | 27 | 追加・移動先 | E0474／受理・診断 |
| `range_get_from_projection_rows_follow_lean_entry` | 5151–5205 | 55 | 追加・移動先 | E0474／受理・診断／direct projection, bound projection, bound empty |
| `safe_list_access_returns_the_selected_element` | 5208–5237 | 30 | 追加・移動先 | 関数名と本体を参照 |
| `ordinary_list_literals_join_precise_elements_and_spreads` | 5240–5292 | 53 | 追加・移動先 | E0474／受理・診断／ordinary elements without a spread, bind v6: List[Integer] <- [List.length([-6, 19, -27]), (makeIdentity())(-24)], seed 27 minimized |
| `aliased_precise_results_as_list_elements` | 5302–5429 | 128 | 追加・移動先 | E0475／受理・診断／append of a literal, length of a literal, without the alias |
| `expected_branch_merges_keep_nonempty_type_arguments` | 5431–5518 | 88 | 追加・移動先 | E0474／受理・診断／match Result, Result, match Option |
| `expected_branch_merges_preserve_checking_boundaries` | 5519–5584 | 66 | 追加・移動先 | E0474／受理・診断／判定・証明・上限／expected branch boundaries, annotated binding and nested else if, call argument expects a refined match result |
| `expected_branch_rows_follow_lean_entry` | 5590–5785 | 196 | 追加・移動先 | E0474／受理・診断／A else if, A control false branch, if condition without nonnegative facts |
| `bytes_string_length_relations_follow_lean_entry` | 5786–5921 | 136 | 追加・移動先 | E0474／受理・診断／Bytes and String length relations, character count follows its measure, character count does not determine byte length |
| `failure_precise_results_follow_lean_entry` | 5922–6002 | 81 | 追加・移動先 | E0514／受理・診断／型・署名／効果・範囲／判定・証明・上限／Failure precise results, translated defaults the failure type to Integer, returning the precise count does not raise it |
| `characters_in_branches_follow_lean_rows` | 6004–6129 | 126 | 追加・移動先 | E0474／受理・診断／charactersIn branches, true branch argument, false branch argument |
| `scope_matches_branches_follow_lean_rows` | 6131–6297 | 167 | 追加・移動先 | E0474／受理・診断／Scope matches branches, path true, path false |
| `from_characters_conversion_follows_lean_rows` | 6300–6399 | 100 | 追加・移動先 | E0474／受理・診断／String.fromCharacters, literalMake characterCount, literalMake byteLength |
| `unresolved_refinement_types_require_annotations` | 6403–6608 | 206 | 追加・移動先 | E0407, E0474／受理・診断／型・署名／range-empty, head-empty, need-empty |
| `map_size_relations_match_lean_entry` | 6611–6772 | 162 | 追加・移動先 | E0474／受理・診断／効果・範囲／Map size relations, a control, b control |
| `set_size_relations_match_lean_entry` | 6775–6974 | 200 | 追加・移動先 | E0474／受理・診断／効果・範囲／Set size relations, a control, b bounds |

### tests/runtime_builtins.rs

[crates/benitoite/tests/runtime_builtins.rs](../../../../../crates/benitoite/tests/runtime_builtins.rs)。ランタイム・VM・標準／外部操作。3168 行（+659/−14）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `format_all_fourteen_heads_have_fixed_contracts_and_execute` | 69–172 | 104 | 変更 | 型・署名／効果・範囲／Integer, -9223372036854775808, UnsignedInteger16 |
| `refined_values_erase_runtime_operation_types_and_preserve_results` | 863–1124 | 262 | 追加・移動先 | E0405／受理・診断／型・署名／出力・終了／判定・証明・上限／核・命令／Map equality, Map.fromList([Pair(2, 20), Pair(1, 10)]), Map.fromList([Pair(1, 10), Pair(2, 20)]) |
| `list_map_filter_callbacks_run_once_in_order` | 1249–1386 | 138 | 追加・移動先 | 出力・終了／核・命令 |
| `mixed_value_and_nonvalue_arguments_evaluate_in_source_order_once` | 1394–1430 | 37 | 追加・移動先 | 出力・終了／核・命令 |
| `request_in_survives_widen_and_projection` | 2376–2465 | 90 | 追加・移動先 | 型・署名／判定・証明・上限 |
| `scope_path_in_checks_static_membership_and_widen_preserves_the_object` | 2470–2516 | 47 | 変更 | 型・署名／判定・証明・上限 |
| `file_in_operations_use_the_retained_path_and_preserve_values_and_errors` | 2590–2719 | 130 | 変更 | 受理・診断／型・署名／出力・終了／核・命令／$TREE, file-in.bnt |
| `process_path_bases_runs_without_handler_search` | 3022–3054 | 33 | 追加・移動先 | 核・命令 |
| `scope_at_show_preserves_quotes_bounds_and_secrets_summary` | 3057–3089 | 33 | 追加・移動先 | 核・命令 |
| `map_set_map_filter_callbacks_keep_key_order` | 3093–3168 | 76 | 追加・移動先 | 出力・終了／核・命令／Map.map, Map.filter, Set.map |
| `http_request_in_projection_and_widen_return_the_original_objects` | 1910–1980 | 71 | 旧版のみ | 型・署名／判定・証明・上限 |

### tests/scope_annotations.rs

[crates/benitoite/tests/scope_annotations.rs](../../../../../crates/benitoite/tests/scope_annotations.rs)。型検査・証明・効果。1318 行（+111/−11）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `relative_scope_annotation_is_accepted` | 62–97 | 36 | 追加・移動先 | E0401／型・署名／効果・範囲／判定・証明・上限 |
| `scope_shorthand_preserves_atoms_and_source_elements` | 102–172 | 71 | 変更 | 受理・診断／型・署名／効果・範囲 |
| `runtime_bases_and_secret_lists_are_not_scope_arguments` | 245–278 | 34 | 追加・移動先 | E0201, E0520／受理・診断／効果・範囲／E0520 |
| `invalid_scopes_are_rejected_by_the_argument_contract` | 280–372 | 93 | 変更 | E0513, E0520／受理・診断／効果・範囲／判定・証明・上限／E0520, File.Write[pattern] |
| `effect_coverage_uses_one_same_named_atom` | 726–917 | 192 | 変更 | E0501, E0519／受理・診断／型・署名／効果・範囲／File.Read, no one surrounding atom of the same name covers the incoming scope |

### tests/scoped_calls.rs

[crates/benitoite/tests/scoped_calls.rs](../../../../../crates/benitoite/tests/scoped_calls.rs)。型検査・証明・効果。906 行（+253/−19）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `scope_acceptance_rejects_unknown_uncovered_pipe_and_implicit_widening` | 174–253 | 80 | 変更 | E0519／受理・診断／unknownSource |
| `numbering_and_local_budget_diagnostics_explain_different_losses` | 257–322 | 66 | 変更 | E0519／受理・診断 |
| `reversed_request_literals_are_rejected_before_scope_acceptance` | 324–376 | 53 | 変更 | E0461, E0519／受理・診断／minimum, maximum |
| `numbering_budget_applies_to_a_rule_after_the_expanding_constant` | 378–404 | 27 | 変更 | E0519／受理・診断 |
| `acceptance_checks_definitions_before_implementation_methods` | 449–482 | 34 | 変更 | E0519／受理・診断 |
| `an_unrelated_handler_does_not_finalize_a_prior_scope_check_before_its_later_use` | 601–678 | 78 | 変更 | 受理・診断／型・署名／効果・範囲／核・命令／use after handler, use in unused clause, use in called clause |
| `range_parameter_io_runs_with_caller_instantiation` | 706–709 | 4 | 追加・移動先 | 関数名と本体を参照 |
| `range_parameter_function_value_runs` | 711–725 | 15 | 追加・移動先 | value, bind result <- apply(path: path) |
| `nested_range_parameter_call_passes_through` | 727–738 | 12 | 追加・移動先 | nested, bind result <- nested(path: path) |
| `method_range_parameter_runs` | 740–756 | 17 | 追加・移動先 | method, bind result <- Store.load(target: 1, path: path) |
| `lambda_captures_range_value` | 758–771 | 14 | 追加・移動先 | lambda |
| `legacy_api_never_returns_at` | 775–858 | 84 | 追加・移動先 | 受理・診断／型・署名／出力・終了／核・命令／legacy-at.bnt |
| `legacy_relative_dynamic_input_is_invalid_target` | 864–906 | 43 | 追加・移動先 | verified |

### tests/scoped_calls/at.rs

[crates/benitoite/tests/scoped_calls/at.rs](../../../../../crates/benitoite/tests/scoped_calls/at.rs)。型検査・証明・効果。400 行（+400/−0）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `range_value_survives_gc_in_closure` | 8–42 | 35 | 追加・移動先 | /project/logs/b\|/project/data/a\|static-index\|static-index |
| `at_resolves_pattern_from_root_and_target_from_cwd` | 151–155 | 5 | 追加・移動先 | 関数名と本体を参照 |
| `at_expression_projection_returns_resolved_absolute_path` | 157–189 | 33 | 追加・移動先 | 関数名と本体を参照 |
| `at_pipe_projection_returns_resolved_absolute_path` | 191–200 | 10 | 追加・移動先 | 関数名と本体を参照 |
| `at_home_target_uses_fixed_home` | 202–206 | 5 | 追加・移動先 | 関数名と本体を参照 |
| `at_projection_returns_resolved_absolute_path` | 208–214 | 7 | 追加・移動先 | 関数名と本体を参照 |
| `at_unbound_work_is_error` | 216–225 | 10 | 追加・移動先 | R0302 |
| `at_unbound_home_is_error` | 227–240 | 14 | 追加・移動先 | 関数名と本体を参照 |
| `at_secrets_unbound_and_bound` | 242–261 | 20 | 追加・移動先 | R0302 |
| `at_static_index_failure` | 263–281 | 19 | 追加・移動先 | 関数名と本体を参照 |
| `at_value_widens_within_same_base_and_to_top` | 283–297 | 15 | 追加・移動先 | 関数名と本体を参照 |
| `at_static_index_follows_caller_instantiation` | 303–307 | 5 | 追加・移動先 | 関数名と本体を参照 |
| `at_static_index_follows_each_range_parameter` | 309–312 | 4 | 追加・移動先 | 関数名と本体を参照 |
| `at_static_index_in_reversed_closures` | 314–317 | 4 | 追加・移動先 | 関数名と本体を参照 |
| `at_range_parameter_projection_runs_in_both_vm_modes` | 319–345 | 27 | 追加・移動先 | 関数名と本体を参照 |
| `at_open_range_widening_matches_reference` | 349–395 | 47 | 追加・移動先 | 受理・診断／出力・終了／核・命令 |

### tests/scoped_calls/closure.rs

[crates/benitoite/tests/scoped_calls/closure.rs](../../../../../crates/benitoite/tests/scoped_calls/closure.rs)。型検査・証明・効果。303 行（+18/−4）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `scope_exhaustion_changes_rejection_reason_without_changing_range_warnings` | 26–63 | 38 | 変更 | E0519, W0401／受理・診断／{:?}: {:?} |
| `stage_closure_input_keeps_ranges_through_methods_constants_and_forgetting` | 126–246 | 121 | 変更 | 受理・診断／型・署名／核・命令／S.widenPathIn |
| `range_budget_stop_does_not_erase_a_required_scope_selection` | 248–287 | 40 | 変更 | 受理・診断／型・署名 |

### tests/scoped_calls/file_io.rs

[crates/benitoite/tests/scoped_calls/file_io.rs](../../../../../crates/benitoite/tests/scoped_calls/file_io.rs)。型検査・証明・効果。1013 行（+656/−3）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `u1_parameter_projection_follows_lean_entry` | 44–114 | 71 | 追加・移動先 | E0401, E0519／受理・診断／核・命令／absolute path parameter, return Scope.pathInValue(path: path), cwd-relative path parameter |
| `u1_expression_positions_follow_lean_entry` | 116–218 | 103 | 追加・移動先 | E0401, E0519／受理・診断／判定・証明・上限／nested keep result, String, return Scope.pathInValue(path: keep(path: path)) |
| `u1_io_indices_follow_input_before_widening` | 220–320 | 101 | 追加・移動先 | E0401, E0519／受理・診断／型・署名／効果・範囲／判定・証明・上限／inferred absolute range, return File.readTextIn(path: path), inferred range based at data/a |
| `u1_stored_io_inputs_keep_their_contract` | 322–377 | 56 | 追加・移動先 | E0519／型・署名／判定・証明・上限／callback, Reference |
| `u1_incomparable_function_inputs_are_rejected` | 379–397 | 19 | 追加・移動先 | E0401 |
| `file_single_target_signatures_follow_inputs_and_expected_function_inputs` | 399–521 | 123 | 変更 | E0339, E0401／型・署名／効果・範囲／判定・証明・上限／writeTextIn, , text: String, appendTextIn |
| `file_io_constraints_choose_check_indices_and_top_cannot_be_narrowed_afterward` | 523–582 | 60 | 変更 | E0519／受理・診断／型・署名／判定・証明・上限 |
| `file_handler_clause_projection_and_widen_require_local_facts_for_non_top` | 584–638 | 55 | 変更 | E0519／受理・診断／判定・証明・上限 |
| `u1_path_clause_implicit_widening_is_rejected` | 640–656 | 17 | 追加・移動先 | E0401 |
| `at_value_reads_and_writes_same_target` | 849–947 | 99 | 追加・移動先 | 効果・範囲／出力・終了／readBytesIn, Bytes.toHex(value), 63776420746172676574 |
| `based_effect_covers_at_value` | 949–983 | 35 | 追加・移動先 | E0519／受理・診断／判定・証明・上限 |
| `legacy_file_relative_meaning_is_unchanged` | 985–1013 | 29 | 追加・移動先 | 出力・終了 |

### tests/scoped_calls/http_io.rs

[crates/benitoite/tests/scoped_calls/http_io.rs](../../../../../crates/benitoite/tests/scoped_calls/http_io.rs)。型検査・証明・効果。508 行（+215/−2）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `http_single_target_signature_follows_input_and_expected_function_input` | 51–149 | 99 | 変更 | E0339, E0401／型・署名／効果・範囲／判定・証明・上限 |
| `http_handler_clause_projection_and_widen_require_local_facts_for_non_top` | 202–248 | 47 | 変更 | E0519／判定・証明・上限 |
| `u1_request_implicit_widening_is_rejected` | 250–280 | 31 | 追加・移動先 | E0401 |
| `request_in_without_request_is_rejected` | 339–373 | 35 | 追加・移動先 | E0401／判定・証明・上限 |
| `http_handler_clause_sees_same_request` | 379–508 | 130 | 追加・移動先 | E0519／受理・診断／型・署名／出力・終了／判定・証明・上限／核・命令／bind original <- Http.requestInValue(request: captured) |

### tests/scoped_calls/resolution.rs

[crates/benitoite/tests/scoped_calls/resolution.rs](../../../../../crates/benitoite/tests/scoped_calls/resolution.rs)。型検査・証明・効果。339 行（+4/−1）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `trait_methods_user_operations_and_module_names_do_not_gain_standard_rules` | 89–167 | 79 | 変更 | E0519／受理・診断／型・署名／効果・範囲／判定・証明・上限／核・命令 |

### tests/skill_docs.rs

[crates/benitoite/tests/skill_docs.rs](../../../../../crates/benitoite/tests/skill_docs.rs)。文書例・同梱文書。282 行（+2/−2）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `grammar_has_no_japanese_notes_and_keeps_every_rule` | 76–104 | 29 | 変更 | 関数名と本体を参照 |

### tests/spec_examples.rs

[crates/benitoite/tests/spec_examples.rs](../../../../../crates/benitoite/tests/spec_examples.rs)。文書例・同梱文書。883 行（+35/−19）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `broken_syntax_example_is_counted_as_unreadable` | 718–745 | 28 | 変更 | 関数名と本体を参照 |
| `local_binding_violations_are_counted_and_fragment_shadow_is_allowed` | 747–806 | 60 | 変更 | E0334, E0335, E0338 |

### tests/stdlib_doc_examples.rs

[crates/benitoite/tests/stdlib_doc_examples.rs](../../../../../crates/benitoite/tests/stdlib_doc_examples.rs)。文書例・同梱文書。236 行（+2/−1）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `standard_doc_examples_behave_as_written` | 74–236 | 163 | 変更 | 受理・診断／効果・範囲／出力・終了／報告・交換出力／benitoite-stdlib-doc-{}-{stamp}, {name}: {:?} |

### tests/test_command.rs

[crates/benitoite/tests/test_command.rs](../../../../../crates/benitoite/tests/test_command.rs)。CLI・診断・終了。3742 行（+486/−24）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `a_directory_is_expanded_in_path_order_with_itself_as_the_root` | 374–442 | 69 | 変更 | 出力・終了／suite/Lib/Text.bnt, suite/b/second.bnt, suite/a.bnt |
| `task_origins_end_at_the_test_function` | 1161–1237 | 77 | 変更 | 出力・終了／tasks.bnt, main.bnt |
| `check_report_and_execution_select_the_same_entries_and_functions` | 1453–1743 | 291 | 変更 | E0101, E0930／効果・範囲／出力・終了／報告・交換出力／suite/package.bnt, suite/none.bnt, suite/deps/tests.bnt |
| `check_report_usage_errors_scan_options_in_both_orders` | 2291–2421 | 131 | 変更 | 効果・範囲／出力・終了／判定・証明・上限／報告・交換出力／option `--secrets` is not accepted with `test --check`, option `--tmp` is not accepted with `test --check`, invalid value `0` for `--proof-steps` |
| `check_report_keeps_completed_and_unstarted_targets_on_interrupt` | 2423–2497 | 75 | 変更 | 出力・終了／判定・証明・上限／報告・交換出力 |
| `doc_check_uses_the_same_proof_override_as_its_entry` | 2715–2793 | 79 | 追加・移動先 | E0475／出力・終了／判定・証明・上限／報告・交換出力／suite/package.bnt,  test |
| `doc_modes_share_discovery_and_version_two_reports` | 2795–2915 | 121 | 変更 | E0401／効果・範囲／出力・終了／報告・交換出力／ test,  error, --doc |
| `doc_prepares_all_entries_and_limits_before_any_execution` | 2917–2989 | 73 | 変更 | E0512／効果・範囲／出力・終了／報告・交換出力／First.bnt, --doc, --allow-effects=File.Write |
| `doc_check_report_preserves_entry_then_example_diagnostics` | 3153–3194 | 42 | 追加・移動先 | E0301, E0401／出力・終了／報告・交換出力／ check |
| `doc_inherits_explicit_entry_headers_without_recursing_into_imported_docs` | 3212–3225 | 14 | 追加・移動先 | 出力・終了／ test |
| `doc_inherits_only_settings_observed_by_the_project` | 3227–3257 | 31 | 追加・移動先 | E0933／出力・終了／報告・交換出力／Docs.bnt |
| `doc_inherits_original_configuration_diagnostics_but_single_file_reads_no_settings` | 3259–3297 | 39 | 追加・移動先 | E0318, E0930／出力・終了／報告・交換出力／Docs.bnt,  error |
| `doc_inherits_headers_and_directory_root_without_recursing_into_imported_docs` | 3300–3390 | 91 | 変更 | E0320, E0475／出力・終了／判定・証明・上限／報告・交換出力／package.bnt, function requirePositive, public function requirePositive |

### tests/verify.rs

[crates/benitoite/tests/verify.rs](../../../../../crates/benitoite/tests/verify.rs)。中間表現・コード生成・検証。460 行（+14/−5）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `reference_sets_depend_on_successful_size_checked_combination` | 210–348 | 139 | 変更 | 受理・診断／型・署名／核・命令／ListBuilder, Integer, append(builder: b, value: value) |
| `dedicated_builder_metadata_and_handle_inputs_reject_invalid_uses` | 352–460 | 109 | 変更 | 受理・診断／型・署名／効果・範囲／判定・証明・上限／核・命令／builder-verify.bnt |

### tests/vm_handlers.rs

[crates/benitoite/tests/vm_handlers.rs](../../../../../crates/benitoite/tests/vm_handlers.rs)。ランタイム・VM・標準／外部操作。693 行（+277/−5）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `scripts_connect_real_codegen_to_handlers_and_runtime` | 25–298 | 274 | 変更 | R0101, R0501／受理・診断／型・署名／効果・範囲／出力・終了／核・命令／constrained operation dictionaries, constrained operation value, multiple operation classes |
| `typed_failure_retains_error_across_nested_writer_release` | 302–404 | 103 | 変更 | 受理・診断／型・署名／出力・終了／核・命令／release.bnt |
| `file_uses_failure_contract_connects_to_vm_handlers` | 407–459 | 53 | 変更 | 受理・診断／型・署名／出力・終了／核・命令 |
| `clause_range_parameter_reaches_open_io` | 464–479 | 16 | 追加・移動先 | 効果・範囲／clause |
| `at_static_index_across_resume` | 485–488 | 4 | 追加・移動先 | 関数名と本体を参照 |
| `at_static_index_in_method` | 490–493 | 4 | 追加・移動先 | 関数名と本体を参照 |
| `at_value_through_handler_clause_is_same` | 498–693 | 196 | 追加・移動先 | E0401, E0519／受理・診断／型・署名／出力・終了／判定・証明・上限／核・命令／bind projection after explicit Top widening, widen to Top, Top cannot acquire a narrow index |

### tests/vm_handlers/local_builders.rs

[crates/benitoite/tests/vm_handlers/local_builders.rs](../../../../../crates/benitoite/tests/vm_handlers/local_builders.rs)。ランタイム・VM・標準／外部操作。114 行（+15/−1）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `local_builders_connect_source_to_vm_and_reference` | 11–114 | 104 | 変更 | 受理・診断／型・署名／効果・範囲／出力・終了／核・命令／local-builders.bnt, {name}: {:?} |

### tests/vm_lazy.rs

[crates/benitoite/tests/vm_lazy.rs](../../../../../crates/benitoite/tests/vm_lazy.rs)。ランタイム・VM・標準／外部操作。159 行（+48/−3）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `path_bases_in_lazy_is_same_env` | 18–45 | 28 | 追加・移動先 | 関数名と本体を参照 |
| `scripts_execute_nested_captured_and_repeated_lazy_bodies` | 49–159 | 111 | 変更 | 受理・診断／型・署名／出力・終了／核・命令／repeated, nested, closure capture |

### tests/vm_reference_cells.rs

[crates/benitoite/tests/vm_reference_cells.rs](../../../../../crates/benitoite/tests/vm_reference_cells.rs)。ランタイム・VM・標準／外部操作。426 行（+88/−6）。

| テスト名（契約の識別） | 範囲 | 行数 | 差分 | 観測の索引 |
| --- | --- | --- | --- | --- |
| `path_in_in_reference_is_same_path` | 17–70 | 54 | 追加・移動先 | benitoite-retained-reference-{}, , File.Read |
| `retried_update_trace_keeps_the_update_call_site` | 74–161 | 88 | 変更 | R0101／受理・診断／型・署名／出力・終了／核・命令／報告・交換出力／retry.bnt |
| `scripts_update_values_return_unit_and_release_frames_and_cycles` | 166–426 | 261 | 変更 | 受理・診断／型・署名／効果・範囲／出力・終了／核・命令／string builder snapshots and evaluation order, list builder snapshots shared references and nested argument evaluation, bytes builder fragments and argument effects |

### 共有コード・本文外に差分がある Rust ファイル

末尾の数はファイルにある `#[test]` の個数であり、変更関数の件数には足さない。

| ファイル | 境界 | 行数 | 差分 | テスト数 |
| --- | --- | --- | --- | --- |
| [crates/benitoite/examples/answer_proof_queries.rs](../../../../../crates/benitoite/examples/answer_proof_queries.rs) | 交換・調査用の入口 | 56 | +56/−0 | 0 |
| [crates/benitoite/examples/bench_run.rs](../../../../../crates/benitoite/examples/bench_run.rs) | 処理系の複数の段をつなぐ入口 | 229 | +3/−2 | 0 |
| [crates/benitoite/examples/binding_relation_inventory.rs](../../../../../crates/benitoite/examples/binding_relation_inventory.rs) | 交換・調査用の入口 | 597 | +597/−0 | 0 |
| [crates/benitoite/examples/bytecode_stats.rs](../../../../../crates/benitoite/examples/bytecode_stats.rs) | 処理系の複数の段をつなぐ入口 | 132 | +3/−3 | 0 |
| [crates/benitoite/examples/derive_inventory.rs](../../../../../crates/benitoite/examples/derive_inventory.rs) | 交換・調査用の入口 | 57 | +1/−1 | 0 |
| [crates/benitoite/examples/derive_inventory/config.rs](../../../../../crates/benitoite/examples/derive_inventory/config.rs) | 交換・調査用の入口 | 167 | +1/−1 | 0 |
| [crates/benitoite/examples/derive_inventory/mod.rs](../../../../../crates/benitoite/examples/derive_inventory/mod.rs) | 交換・調査用の入口 | 789 | +238/−15 | 0 |
| [crates/benitoite/examples/derive_inventory/ranges.rs](../../../../../crates/benitoite/examples/derive_inventory/ranges.rs) | 交換・調査用の入口 | 164 | +2/−2 | 0 |
| [crates/benitoite/examples/derive_inventory/schema.rs](../../../../../crates/benitoite/examples/derive_inventory/schema.rs) | 交換・調査用の入口 | 672 | +322/−4 | 0 |
| [crates/benitoite/examples/derive_inventory/text.rs](../../../../../crates/benitoite/examples/derive_inventory/text.rs) | 交換・調査用の入口 | 70 | +1/−1 | 0 |
| [crates/benitoite/examples/disasm.rs](../../../../../crates/benitoite/examples/disasm.rs) | 処理系の複数の段をつなぐ入口 | 118 | +1/−1 | 0 |
| [crates/benitoite/examples/gen_skill.rs](../../../../../crates/benitoite/examples/gen_skill.rs) | 処理系の複数の段をつなぐ入口 | 53 | +1/−1 | 0 |
| [crates/benitoite/examples/skill_support/paths.rs](../../../../../crates/benitoite/examples/skill_support/paths.rs) | 処理系の複数の段をつなぐ入口 | 40 | +1/−1 | 0 |
| [crates/benitoite/examples/stack_probe.rs](../../../../../crates/benitoite/examples/stack_probe.rs) | 処理系の複数の段をつなぐ入口 | 284 | +131/−7 | 0 |
| [crates/benitoite/examples/stack_probe/support.rs](../../../../../crates/benitoite/examples/stack_probe/support.rs) | 処理系の複数の段をつなぐ入口 | 312 | +80/−6 | 0 |
| [crates/benitoite/examples/try_actions_inventory.rs](../../../../../crates/benitoite/examples/try_actions_inventory.rs) | 交換・調査用の入口 | 419 | +12/−0 | 0 |
| [crates/benitoite/examples/verify_bench.rs](../../../../../crates/benitoite/examples/verify_bench.rs) | 処理系の複数の段をつなぐ入口 | 70 | +3/−2 | 0 |
| [crates/benitoite/examples/wasm_cost.rs](../../../../../crates/benitoite/examples/wasm_cost.rs) | 処理系の複数の段をつなぐ入口 | 269 | +1/−1 | 0 |
| [crates/benitoite/examples/wit_transfer_cost.rs](../../../../../crates/benitoite/examples/wit_transfer_cost.rs) | 処理系の複数の段をつなぐ入口 | 531 | +5/−2 | 0 |
| [crates/benitoite/src/base/decimal.rs](../../../../../crates/benitoite/src/base/decimal.rs) | 処理系の複数の段をつなぐ入口 | 559 | +5/−5 | 2 |
| [crates/benitoite/src/base/file_read.rs](../../../../../crates/benitoite/src/base/file_read.rs) | 処理系の複数の段をつなぐ入口 | 62 | +2/−2 | 1 |
| [crates/benitoite/src/base/prim.rs](../../../../../crates/benitoite/src/base/prim.rs) | 処理系の複数の段をつなぐ入口 | 244 | +3/−3 | 2 |
| [crates/benitoite/src/base/source.rs](../../../../../crates/benitoite/src/base/source.rs) | 処理系の複数の段をつなぐ入口 | 338 | +3/−3 | 4 |
| [crates/benitoite/src/builtins/funcs/assert.rs](../../../../../crates/benitoite/src/builtins/funcs/assert.rs) | ランタイム・VM・標準／外部操作 | 67 | +5/−5 | 1 |
| [crates/benitoite/src/builtins/funcs/byte.rs](../../../../../crates/benitoite/src/builtins/funcs/byte.rs) | ランタイム・VM・標準／外部操作 | 177 | +1/−1 | 1 |
| [crates/benitoite/src/builtins/funcs/bytes.rs](../../../../../crates/benitoite/src/builtins/funcs/bytes.rs) | ランタイム・VM・標準／外部操作 | 867 | +19/−19 | 5 |
| [crates/benitoite/src/builtins/funcs/character.rs](../../../../../crates/benitoite/src/builtins/funcs/character.rs) | ランタイム・VM・標準／外部操作 | 235 | +2/−2 | 2 |
| [crates/benitoite/src/builtins/funcs/console/tests.rs](../../../../../crates/benitoite/src/builtins/funcs/console/tests.rs) | ランタイム・VM・標準／外部操作 | 439 | +1/−1 | 7 |
| [crates/benitoite/src/builtins/funcs/csv.rs](../../../../../crates/benitoite/src/builtins/funcs/csv.rs) | ランタイム・VM・標準／外部操作 | 707 | +2/−2 | 6 |
| [crates/benitoite/src/builtins/funcs/decimal.rs](../../../../../crates/benitoite/src/builtins/funcs/decimal.rs) | ランタイム・VM・標準／外部操作 | 370 | +2/−2 | 4 |
| [crates/benitoite/src/builtins/funcs/file/path_tests.rs](../../../../../crates/benitoite/src/builtins/funcs/file/path_tests.rs) | ランタイム・VM・標準／外部操作 | 865 | +1/−1 | 11 |
| [crates/benitoite/src/builtins/funcs/file/tests.rs](../../../../../crates/benitoite/src/builtins/funcs/file/tests.rs) | ランタイム・VM・標準／外部操作 | 481 | +1/−1 | 6 |
| [crates/benitoite/src/builtins/funcs/fixed_io.rs](../../../../../crates/benitoite/src/builtins/funcs/fixed_io.rs) | ランタイム・VM・標準／外部操作 | 175 | +13/−1 | 1 |
| [crates/benitoite/src/builtins/funcs/http_client/tests.rs](../../../../../crates/benitoite/src/builtins/funcs/http_client/tests.rs) | ランタイム・VM・標準／外部操作 | 245 | +2/−2 | 7 |
| [crates/benitoite/src/builtins/funcs/http_server/tests.rs](../../../../../crates/benitoite/src/builtins/funcs/http_server/tests.rs) | ランタイム・VM・標準／外部操作 | 469 | +4/−4 | 7 |
| [crates/benitoite/src/builtins/funcs/http_util.rs](../../../../../crates/benitoite/src/builtins/funcs/http_util.rs) | ランタイム・VM・標準／外部操作 | 84 | +2/−2 | 1 |
| [crates/benitoite/src/builtins/funcs/integer.rs](../../../../../crates/benitoite/src/builtins/funcs/integer.rs) | ランタイム・VM・標準／外部操作 | 257 | +3/−3 | 1 |
| [crates/benitoite/src/builtins/funcs/io_error/tests.rs](../../../../../crates/benitoite/src/builtins/funcs/io_error/tests.rs) | ランタイム・VM・標準／外部操作 | 23 | +1/−1 | 1 |
| [crates/benitoite/src/builtins/funcs/lazy/tests.rs](../../../../../crates/benitoite/src/builtins/funcs/lazy/tests.rs) | ランタイム・VM・標準／外部操作 | 14 | +1/−1 | 1 |
| [crates/benitoite/src/builtins/funcs/mod.rs](../../../../../crates/benitoite/src/builtins/funcs/mod.rs) | ランタイム・VM・標準／外部操作 | 1372 | +15/−2 | 15 |
| [crates/benitoite/src/builtins/funcs/network_error.rs](../../../../../crates/benitoite/src/builtins/funcs/network_error.rs) | ランタイム・VM・標準／外部操作 | 58 | +1/−1 | 1 |
| [crates/benitoite/src/builtins/funcs/operators.rs](../../../../../crates/benitoite/src/builtins/funcs/operators.rs) | ランタイム・VM・標準／外部操作 | 649 | +3/−3 | 2 |
| [crates/benitoite/src/builtins/funcs/operators/float32.rs](../../../../../crates/benitoite/src/builtins/funcs/operators/float32.rs) | ランタイム・VM・標準／外部操作 | 136 | +1/−1 | 1 |
| [crates/benitoite/src/builtins/funcs/path.rs](../../../../../crates/benitoite/src/builtins/funcs/path.rs) | ランタイム・VM・標準／外部操作 | 477 | +2/−2 | 7 |
| [crates/benitoite/src/builtins/funcs/process/external_tests.rs](../../../../../crates/benitoite/src/builtins/funcs/process/external_tests.rs) | ランタイム・VM・標準／外部操作 | 387 | +9/−0 | 7 |
| [crates/benitoite/src/builtins/funcs/reference.rs](../../../../../crates/benitoite/src/builtins/funcs/reference.rs) | ランタイム・VM・標準／外部操作 | 162 | +2/−2 | 2 |
| [crates/benitoite/src/builtins/funcs/regex/tests.rs](../../../../../crates/benitoite/src/builtins/funcs/regex/tests.rs) | ランタイム・VM・標準／外部操作 | 501 | +1/−1 | 12 |
| [crates/benitoite/src/builtins/funcs/set.rs](../../../../../crates/benitoite/src/builtins/funcs/set.rs) | ランタイム・VM・標準／外部操作 | 386 | +3/−3 | 4 |
| [crates/benitoite/src/builtins/funcs/task.rs](../../../../../crates/benitoite/src/builtins/funcs/task.rs) | ランタイム・VM・標準／外部操作 | 112 | +2/−2 | 1 |
| [crates/benitoite/src/builtins/funcs/time/tests.rs](../../../../../crates/benitoite/src/builtins/funcs/time/tests.rs) | ランタイム・VM・標準／外部操作 | 399 | +1/−1 | 7 |
| [crates/benitoite/src/builtins/funcs/width_bits.rs](../../../../../crates/benitoite/src/builtins/funcs/width_bits.rs) | ランタイム・VM・標準／外部操作 | 249 | +1/−1 | 1 |
| [crates/benitoite/src/builtins/iface.rs](../../../../../crates/benitoite/src/builtins/iface.rs) | ランタイム・VM・標準／外部操作 | 1328 | +116/−27 | 1 |
| [crates/benitoite/src/bytecode/codegen/tables.rs](../../../../../crates/benitoite/src/bytecode/codegen/tables.rs) | 中間表現・コード生成・検証 | 580 | +93/−11 | 1 |
| [crates/benitoite/src/cli/tools/formatter/print/tests.rs](../../../../../crates/benitoite/src/cli/tools/formatter/print/tests.rs) | フォーマッタ | 512 | +8/−8 | 3 |
| [crates/benitoite/src/cli/tools/formatter/roles/tests.rs](../../../../../crates/benitoite/src/cli/tools/formatter/roles/tests.rs) | フォーマッタ | 263 | +4/−4 | 4 |
| [crates/benitoite/src/cli/tools/skill/tests.rs](../../../../../crates/benitoite/src/cli/tools/skill/tests.rs) | CLI・診断・終了 | 613 | +3/−2 | 18 |
| [crates/benitoite/src/cli/tools/test_runner/tests.rs](../../../../../crates/benitoite/src/cli/tools/test_runner/tests.rs) | CLI・診断・終了 | 61 | +1/−1 | 1 |
| [crates/benitoite/src/diag/render/acceptance_tests.rs](../../../../../crates/benitoite/src/diag/render/acceptance_tests.rs) | CLI・診断・終了 | 621 | +1/−1 | 11 |
| [crates/benitoite/src/external/adapter/limit_tests.rs](../../../../../crates/benitoite/src/external/adapter/limit_tests.rs) | ランタイム・VM・標準／外部操作 | 518 | +1/−0 | 6 |
| [crates/benitoite/src/external/adapter/mod.rs](../../../../../crates/benitoite/src/external/adapter/mod.rs) | ランタイム・VM・標準／外部操作 | 456 | +1/−1 | 5 |
| [crates/benitoite/src/external/adapter/report_tests.rs](../../../../../crates/benitoite/src/external/adapter/report_tests.rs) | ランタイム・VM・標準／外部操作 | 345 | +1/−0 | 3 |
| [crates/benitoite/src/external/adapter/sharing_tests.rs](../../../../../crates/benitoite/src/external/adapter/sharing_tests.rs) | ランタイム・VM・標準／外部操作 | 309 | +1/−0 | 4 |
| [crates/benitoite/src/external/adapter/variant_tests.rs](../../../../../crates/benitoite/src/external/adapter/variant_tests.rs) | ランタイム・VM・標準／外部操作 | 471 | +1/−1 | 6 |
| [crates/benitoite/src/external/convert.rs](../../../../../crates/benitoite/src/external/convert.rs) | ランタイム・VM・標準／外部操作 | 963 | +2/−1 | 1 |
| [crates/benitoite/src/external/runtime/adapter_tests.rs](../../../../../crates/benitoite/src/external/runtime/adapter_tests.rs) | ランタイム・VM・標準／外部操作 | 516 | +1/−0 | 7 |
| [crates/benitoite/src/external/runtime/session_tests.rs](../../../../../crates/benitoite/src/external/runtime/session_tests.rs) | ランタイム・VM・標準／外部操作 | 124 | +1/−1 | 2 |
| [crates/benitoite/src/ir/decision/block_tests.rs](../../../../../crates/benitoite/src/ir/decision/block_tests.rs) | 中間表現・コード生成・検証 | 130 | +12/−1 | 2 |
| [crates/benitoite/src/runtime/assert/tests.rs](../../../../../crates/benitoite/src/runtime/assert/tests.rs) | ランタイム・VM・標準／外部操作 | 1205 | +21/−10 | 14 |
| [crates/benitoite/src/runtime/equal.rs](../../../../../crates/benitoite/src/runtime/equal.rs) | ランタイム・VM・標準／外部操作 | 811 | +8/−8 | 8 |
| [crates/benitoite/src/runtime/heap/builders_tests.rs](../../../../../crates/benitoite/src/runtime/heap/builders_tests.rs) | ランタイム・VM・標準／外部操作 | 404 | +1/−1 | 5 |
| [crates/benitoite/src/runtime/heap/core.rs](../../../../../crates/benitoite/src/runtime/heap/core.rs) | ランタイム・VM・標準／外部操作 | 1236 | +16/−16 | 2 |
| [crates/benitoite/src/runtime/heap/core/mark_sweep.rs](../../../../../crates/benitoite/src/runtime/heap/core/mark_sweep.rs) | ランタイム・VM・標準／外部操作 | 786 | +3/−3 | 7 |
| [crates/benitoite/src/runtime/io/event.rs](../../../../../crates/benitoite/src/runtime/io/event.rs) | ランタイム・VM・標準／外部操作 | 449 | +15/−15 | 5 |
| [crates/benitoite/src/runtime/io/mod.rs](../../../../../crates/benitoite/src/runtime/io/mod.rs) | ランタイム・VM・標準／外部操作 | 258 | +8/−6 | 1 |
| [crates/benitoite/src/runtime/io/ops/tests.rs](../../../../../crates/benitoite/src/runtime/io/ops/tests.rs) | ランタイム・VM・標準／外部操作 | 155 | +1/−1 | 2 |
| [crates/benitoite/src/runtime/io/output/testing.rs](../../../../../crates/benitoite/src/runtime/io/output/testing.rs) | ランタイム・VM・標準／外部操作 | 259 | +2/−2 | 6 |
| [crates/benitoite/src/runtime/io/resources/tests.rs](../../../../../crates/benitoite/src/runtime/io/resources/tests.rs) | ランタイム・VM・標準／外部操作 | 439 | +3/−3 | 9 |
| [crates/benitoite/src/runtime/map/tests.rs](../../../../../crates/benitoite/src/runtime/map/tests.rs) | ランタイム・VM・標準／外部操作 | 776 | +4/−4 | 7 |
| [crates/benitoite/src/runtime/run/tests/interrupt.rs](../../../../../crates/benitoite/src/runtime/run/tests/interrupt.rs) | ランタイム・VM・標準／外部操作 | 201 | +2/−2 | 5 |
| [crates/benitoite/src/runtime/sched/mod.rs](../../../../../crates/benitoite/src/runtime/sched/mod.rs) | ランタイム・VM・標準／外部操作 | 342 | +4/−4 | 4 |
| [crates/benitoite/src/runtime/sched/testing.rs](../../../../../crates/benitoite/src/runtime/sched/testing.rs) | ランタイム・VM・標準／外部操作 | 421 | +3/−3 | 2 |
| [crates/benitoite/src/syntax/newline.rs](../../../../../crates/benitoite/src/syntax/newline.rs) | 字句・構文・名前解決・モジュール読込み | 600 | +61/−6 | 6 |
| [crates/benitoite/src/syntax/parser/exprs.rs](../../../../../crates/benitoite/src/syntax/parser/exprs.rs) | 字句・構文・名前解決・モジュール読込み | 1791 | +49/−42 | 4 |
| [crates/benitoite/src/syntax/parser/interp.rs](../../../../../crates/benitoite/src/syntax/parser/interp.rs) | 字句・構文・名前解決・モジュール読込み | 641 | +3/−3 | 7 |
| [crates/benitoite/src/syntax/parser/records.rs](../../../../../crates/benitoite/src/syntax/parser/records.rs) | 字句・構文・名前解決・モジュール読込み | 585 | +11/−11 | 7 |
| [crates/benitoite/src/syntax/parser/spread.rs](../../../../../crates/benitoite/src/syntax/parser/spread.rs) | 字句・構文・名前解決・モジュール読込み | 156 | +3/−3 | 1 |
| [crates/benitoite/src/typeck/interval/flow/range/tables_tests.rs](../../../../../crates/benitoite/src/typeck/interval/flow/range/tables_tests.rs) | 型検査・証明・効果 | 278 | +1/−1 | 3 |
| [crates/benitoite/src/typeck/interval/identity/tests.rs](../../../../../crates/benitoite/src/typeck/interval/identity/tests.rs) | 型検査・証明・効果 | 684 | +13/−4 | 9 |
| [crates/benitoite/src/typeck/interval/tests/budget_reference.rs](../../../../../crates/benitoite/src/typeck/interval/tests/budget_reference.rs) | 型検査・証明・効果 | 1249 | +1/−1 | 4 |
| [crates/benitoite/src/typeck/patterns.rs](../../../../../crates/benitoite/src/typeck/patterns.rs) | 型検査・証明・効果 | 2566 | +344/−20 | 15 |
| [crates/benitoite/src/typeck/scope/numbering_budget_tests.rs](../../../../../crates/benitoite/src/typeck/scope/numbering_budget_tests.rs) | 型検査・証明・効果 | 53 | +1/−1 | 1 |
| [crates/benitoite/src/typeck/tests/interpolation_formats.rs](../../../../../crates/benitoite/src/typeck/tests/interpolation_formats.rs) | 型検査・証明・効果 | 167 | +1/−1 | 2 |
| [crates/benitoite/src/typeck/traits/tests.rs](../../../../../crates/benitoite/src/typeck/traits/tests.rs) | 型検査・証明・効果 | 967 | +1/−1 | 20 |
| [crates/benitoite/src/types/scope/tests.rs](../../../../../crates/benitoite/src/types/scope/tests.rs) | 型検査・証明・効果 | 662 | +2/−2 | 15 |
| [crates/benitoite/src/vm/dispatch/handlers/tests.rs](../../../../../crates/benitoite/src/vm/dispatch/handlers/tests.rs) | ランタイム・VM・標準／外部操作 | 1378 | +11/−2 | 18 |
| [crates/benitoite/src/vm/dispatch/resource/tests.rs](../../../../../crates/benitoite/src/vm/dispatch/resource/tests.rs) | ランタイム・VM・標準／外部操作 | 802 | +12/−3 | 8 |
| [crates/benitoite/src/vm/dispatch/tasks/io/output_tests.rs](../../../../../crates/benitoite/src/vm/dispatch/tasks/io/output_tests.rs) | ランタイム・VM・標準／外部操作 | 803 | +11/−2 | 8 |
| [crates/benitoite/src/vm/dispatch/tasks/io/tests.rs](../../../../../crates/benitoite/src/vm/dispatch/tasks/io/tests.rs) | ランタイム・VM・標準／外部操作 | 1527 | +3/−3 | 17 |
| [crates/benitoite/src/vm/dispatch/tasks/tests/cancellation.rs](../../../../../crates/benitoite/src/vm/dispatch/tasks/tests/cancellation.rs) | ランタイム・VM・標準／外部操作 | 1721 | +3/−3 | 19 |
| [crates/benitoite/src/vm/dispatch/tasks/tests/interrupt.rs](../../../../../crates/benitoite/src/vm/dispatch/tasks/tests/interrupt.rs) | ランタイム・VM・標準／外部操作 | 474 | +2/−2 | 4 |
| [crates/benitoite/src/vm/dispatch/traits/tests.rs](../../../../../crates/benitoite/src/vm/dispatch/traits/tests.rs) | ランタイム・VM・標準／外部操作 | 533 | +10/−1 | 6 |
| [crates/benitoite/src/vm/dispatch/unwinding/tests.rs](../../../../../crates/benitoite/src/vm/dispatch/unwinding/tests.rs) | ランタイム・VM・標準／外部操作 | 340 | +1/−1 | 4 |
| [crates/benitoite/src/vm/miri_tests.rs](../../../../../crates/benitoite/src/vm/miri_tests.rs) | ランタイム・VM・標準／外部操作 | 410 | +11/−2 | 7 |
| [crates/benitoite/tests/build_info.rs](../../../../../crates/benitoite/tests/build_info.rs) | CLI・診断・終了 | 939 | +1/−1 | 5 |
| [crates/benitoite/tests/call_allocations.rs](../../../../../crates/benitoite/tests/call_allocations.rs) | ランタイム・VM・標準／外部操作 | 260 | +13/−3 | 3 |
| [crates/benitoite/tests/checked_args.rs](../../../../../crates/benitoite/tests/checked_args.rs) | 型検査・証明・効果 | 835 | +1/−1 | 11 |
| [crates/benitoite/tests/declarations/interval_widths.rs](../../../../../crates/benitoite/tests/declarations/interval_widths.rs) | 交換の書き手・読者 | 453 | +1/−1 | 4 |
| [crates/benitoite/tests/desugar_export/atom_order.rs](../../../../../crates/benitoite/tests/desugar_export/atom_order.rs) | 交換の書き手・読者 | 288 | +160/−76 | 0 |
| [crates/benitoite/tests/desugar_export/batch3.rs](../../../../../crates/benitoite/tests/desugar_export/batch3.rs) | 交換の書き手・読者 | 217 | +12/−3 | 8 |
| [crates/benitoite/tests/desugar_export/builders.rs](../../../../../crates/benitoite/tests/desugar_export/builders.rs) | 交換の書き手・読者 | 13 | +5/−5 | 0 |
| [crates/benitoite/tests/desugar_export/catalog_identity.rs](../../../../../crates/benitoite/tests/desugar_export/catalog_identity.rs) | 交換の書き手・読者 | 26 | +26/−0 | 0 |
| [crates/benitoite/tests/desugar_export/certificate_json.rs](../../../../../crates/benitoite/tests/desugar_export/certificate_json.rs) | 交換の書き手・読者 | 388 | +388/−0 | 0 |
| [crates/benitoite/tests/desugar_export/exchange_version.rs](../../../../../crates/benitoite/tests/desugar_export/exchange_version.rs) | 交換の書き手・読者 | 2 | +2/−0 | 0 |
| [crates/benitoite/tests/desugar_export/external.rs](../../../../../crates/benitoite/tests/desugar_export/external.rs) | 交換の書き手・読者 | 509 | +509/−0 | 0 |
| [crates/benitoite/tests/desugar_export/interval/manifest.rs](../../../../../crates/benitoite/tests/desugar_export/interval/manifest.rs) | 交換の書き手・読者 | 573 | +155/−31 | 0 |
| [crates/benitoite/tests/desugar_export/interval/source.rs](../../../../../crates/benitoite/tests/desugar_export/interval/source.rs) | 交換の書き手・読者 | 564 | +53/−11 | 0 |
| [crates/benitoite/tests/desugar_export/interval/vm.rs](../../../../../crates/benitoite/tests/desugar_export/interval/vm.rs) | 交換の書き手・読者 | 251 | +34/−7 | 1 |
| [crates/benitoite/tests/desugar_export/named_calls.rs](../../../../../crates/benitoite/tests/desugar_export/named_calls.rs) | 交換の書き手・読者 | 231 | +146/−83 | 0 |
| [crates/benitoite/tests/desugar_export/program.rs](../../../../../crates/benitoite/tests/desugar_export/program.rs) | 交換の書き手・読者 | 111 | +111/−0 | 0 |
| [crates/benitoite/tests/desugar_export/proof_query_constants.rs](../../../../../crates/benitoite/tests/desugar_export/proof_query_constants.rs) | 交換の書き手・読者 | 350 | +350/−0 | 0 |
| [crates/benitoite/tests/desugar_export/proof_query_corpus.rs](../../../../../crates/benitoite/tests/desugar_export/proof_query_corpus.rs) | 交換の書き手・読者 | 191 | +191/−0 | 0 |
| [crates/benitoite/tests/desugar_export/proof_query_lengths.rs](../../../../../crates/benitoite/tests/desugar_export/proof_query_lengths.rs) | 交換の書き手・読者 | 349 | +349/−0 | 0 |
| [crates/benitoite/tests/desugar_export/proof_query_scope.rs](../../../../../crates/benitoite/tests/desugar_export/proof_query_scope.rs) | 交換の書き手・読者 | 266 | +266/−0 | 0 |
| [crates/benitoite/tests/desugar_export/proof_query_syntax.rs](../../../../../crates/benitoite/tests/desugar_export/proof_query_syntax.rs) | 交換の書き手・読者 | 735 | +735/−0 | 0 |
| [crates/benitoite/tests/desugar_export/refined.rs](../../../../../crates/benitoite/tests/desugar_export/refined.rs) | 交換の書き手・読者 | 1770 | +1770/−0 | 0 |
| [crates/benitoite/tests/doc_examples/mod.rs](../../../../../crates/benitoite/tests/doc_examples/mod.rs) | 文書例・同梱文書 | 258 | +45/−8 | 0 |
| [crates/benitoite/tests/golden.rs](../../../../../crates/benitoite/tests/golden.rs) | CLI・診断・終了 | 964 | +47/−20 | 2 |
| [crates/benitoite/tests/golden/differential.rs](../../../../../crates/benitoite/tests/golden/differential.rs) | CLI・診断・終了 | 340 | +7/−4 | 0 |
| [crates/benitoite/tests/golden/formatting.rs](../../../../../crates/benitoite/tests/golden/formatting.rs) | CLI・診断・終了 | 405 | +6/−5 | 0 |
| [crates/benitoite/tests/http_descriptor_exhaustion.rs](../../../../../crates/benitoite/tests/http_descriptor_exhaustion.rs) | ランタイム・VM・標準／外部操作 | 237 | +2/−2 | 1 |
| [crates/benitoite/tests/http_exchange_release.rs](../../../../../crates/benitoite/tests/http_exchange_release.rs) | ランタイム・VM・標準／外部操作 | 302 | +1/−1 | 3 |
| [crates/benitoite/tests/io_modes.rs](../../../../../crates/benitoite/tests/io_modes.rs) | ランタイム・VM・標準／外部操作 | 857 | +17/−3 | 13 |
| [crates/benitoite/tests/l13_external_commands.rs](../../../../../crates/benitoite/tests/l13_external_commands.rs) | ランタイム・VM・標準／外部操作 | 528 | +17/−3 | 7 |
| [crates/benitoite/tests/l23_csv.rs](../../../../../crates/benitoite/tests/l23_csv.rs) | ランタイム・VM・標準／外部操作 | 102 | +15/−1 | 1 |
| [crates/benitoite/tests/l24_time.rs](../../../../../crates/benitoite/tests/l24_time.rs) | ランタイム・VM・標準／外部操作 | 112 | +15/−1 | 1 |
| [crates/benitoite/tests/l30_http_server.rs](../../../../../crates/benitoite/tests/l30_http_server.rs) | ランタイム・VM・標準／外部操作 | 670 | +16/−2 | 12 |
| [crates/benitoite/tests/l31_http_serve_and_helpers.rs](../../../../../crates/benitoite/tests/l31_http_serve_and_helpers.rs) | ランタイム・VM・標準／外部操作 | 545 | +16/−2 | 6 |
| [crates/benitoite/tests/open_062_http.rs](../../../../../crates/benitoite/tests/open_062_http.rs) | ランタイム・VM・標準／外部操作 | 493 | +25/−11 | 4 |
| [crates/benitoite/tests/operation_dictionaries/mod.rs](../../../../../crates/benitoite/tests/operation_dictionaries/mod.rs) | 型検査・証明・効果 | 66 | +1/−1 | 0 |
| [crates/benitoite/tests/random_programs/generator.rs](../../../../../crates/benitoite/tests/random_programs/generator.rs) | 参照インタプリタと VM の差分 | 1645 | +18/−16 | 0 |
| [crates/benitoite/tests/random_programs/shrink.rs](../../../../../crates/benitoite/tests/random_programs/shrink.rs) | 参照インタプリタと VM の差分 | 198 | +1/−1 | 0 |
| [crates/benitoite/tests/reference_examples.rs](../../../../../crates/benitoite/tests/reference_examples.rs) | 文書例・同梱文書 | 35 | +1/−1 | 1 |
| [crates/benitoite/tests/scoped_calls/at_instantiation.rs](../../../../../crates/benitoite/tests/scoped_calls/at_instantiation.rs) | 型検査・証明・効果 | 136 | +136/−0 | 0 |
| [crates/benitoite/tests/scoped_calls/at_instantiation_vm.rs](../../../../../crates/benitoite/tests/scoped_calls/at_instantiation_vm.rs) | 型検査・証明・効果 | 78 | +78/−0 | 0 |
| [crates/benitoite/tests/scoped_calls/range_runtime.rs](../../../../../crates/benitoite/tests/scoped_calls/range_runtime.rs) | 型検査・証明・効果 | 83 | +83/−0 | 0 |
| [crates/benitoite/tests/scoped_calls/retained_support.rs](../../../../../crates/benitoite/tests/scoped_calls/retained_support.rs) | 型検査・証明・効果 | 101 | +101/−0 | 0 |
| [crates/benitoite/tests/skill_examples.rs](../../../../../crates/benitoite/tests/skill_examples.rs) | 文書例・同梱文書 | 135 | +1/−1 | 4 |
| [crates/benitoite/tests/typed_failure/mod.rs](../../../../../crates/benitoite/tests/typed_failure/mod.rs) | 型検査・証明・効果 | 140 | +1/−1 | 0 |
| [crates/benitoite/tests/vm_handlers/blocks.rs](../../../../../crates/benitoite/tests/vm_handlers/blocks.rs) | ランタイム・VM・標準／外部操作 | 203 | +16/−2 | 1 |

<a id="audit-goldens"></a>

## 付録 B　ゴールデン

各行は一ケース。ディレクトリ型は補助入力を含む。行数は現版の全構成ファイル（バイナリを除く）の行数、差分は変更ファイルの行数。変更ファイルはケース名を省いて表示する。契約欄は先頭の仕様印と期待の診断符号を併記する。診断本体、主副位置、終了状態、標準出力と標準エラー、整形結果の詳細は付随ファイルを正とする。持ち主は全行でゴールデンの CLI 境界であり、`testdata` の一部は追加で比較・検証の入力となる。

### acceptance（16 件）

CLI の基本受け入れと診断。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/acceptance/adt_list_sum.bnt](../../../../../crates/benitoite/testdata/acceptance/adt_list_sum.bnt) | `run`／終了 0／01-05 Type declarations、01-05 Exhaustiveness checking | 23 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/acceptance/count_lines_missing.bnt](../../../../../crates/benitoite/testdata/acceptance/count_lines_missing.bnt) | `run`／終了 1／01-07 Program entry point、01-07 Built-in functions that perform IO | 17 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/acceptance/count_lines_ok.bnt](../../../../../crates/benitoite/testdata/acceptance/count_lines_ok.bnt) | `run`／終了 0／01-07 Program entry point、01-07 Built-in functions that perform IO | 20 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/acceptance/deep_tail_recursion.bnt](../../../../../crates/benitoite/testdata/acceptance/deep_tail_recursion.bnt) | `run`／終了 0／01-08 Tail calls | 14 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/acceptance/effect_violation.bnt](../../../../../crates/benitoite/testdata/acceptance/effect_violation.bnt) | `check`／終了 2／E0501／01-07 Distinguishing effect types from permission control | 17 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/acceptance/fmt_comments.bnt](../../../../../crates/benitoite/testdata/acceptance/fmt_comments.bnt) | `fmt`／終了 0／01-01 Comments、01-02 Documentation comments (first release)／整形結果 | 42 | `.bnt` +4/−4、`.formatted` +4/−4 |
| [crates/benitoite/testdata/acceptance/fmt_comments_check.bnt](../../../../../crates/benitoite/testdata/acceptance/fmt_comments_check.bnt) | `check`／終了 0／01-01 Comments、01-02 Documentation comments (first release) | 21 | `.bnt` +4/−4 |
| [crates/benitoite/testdata/acceptance/hello.bnt](../../../../../crates/benitoite/testdata/acceptance/hello.bnt) | `run`／終了 0／01-07 Program entry point | 9 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/acceptance/json_summary.bnt](../../../../../crates/benitoite/testdata/acceptance/json_summary.bnt) | `run`／終了 0／01-07 Program entry point、01-07 Built-in functions that perform IO | 53 | `.bnt` +3/−3 |
| [crates/benitoite/testdata/acceptance/nonexhaustive.bnt](../../../../../crates/benitoite/testdata/acceptance/nonexhaustive.bnt) | `check`／終了 2／E0601／01-05 Exhaustiveness checking | 18 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/acceptance/process_run.bnt](../../../../../crates/benitoite/testdata/acceptance/process_run.bnt) | `run`／終了 0／01-07 Program entry point、01-07 Built-in functions that perform IO | 24 | `.bnt` +3/−3 |
| [crates/benitoite/testdata/acceptance/process_shell.bnt](../../../../../crates/benitoite/testdata/acceptance/process_shell.bnt) | `run`／終了 0／01-07 Program entry point、01-07 Built-in functions that perform IO | 24 | `.bnt` +3/−3 |
| [crates/benitoite/testdata/acceptance/syntax_error.bnt](../../../../../crates/benitoite/testdata/acceptance/syntax_error.bnt) | `check`／終了 2／E0201／01-02 Blocks and statements | 16 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/acceptance/test_replaces_effects.bnt](../../../../../crates/benitoite/testdata/acceptance/test_replaces_effects.bnt) | `test`／終了 0／01-07 User-defined effects and handlers (first release)、01-06 Typing effect declarations and handlers (first release) | 62 | `.bnt` +4/−4、`.stdout` +3/−3 |
| [crates/benitoite/testdata/acceptance/type_error_check.bnt](../../../../../crates/benitoite/testdata/acceptance/type_error_check.bnt) | `check`／終了 2／E0401／01-06 Type inference and type annotations | 19 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/acceptance/type_error_run.bnt](../../../../../crates/benitoite/testdata/acceptance/type_error_run.bnt) | `run`／終了 2／E0401／01-06 Type inference and type annotations | 19 | `.bnt` +1/−1、`.diag.json` +1/−1 |

### binding-relations（5 件）

束縛と代入に対する篩の拒否。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/tests/fixtures/binding-relations/annotation-negative.bnt](../../../../../crates/benitoite/tests/fixtures/binding-relations/annotation-negative.bnt) | `check`／終了 2／E0474 | 11 | `.bnt` +8/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/tests/fixtures/binding-relations/discard-negative.bnt](../../../../../crates/benitoite/tests/fixtures/binding-relations/discard-negative.bnt) | `check`／終了 2／E0474 | 15 | `.bnt` +12/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/tests/fixtures/binding-relations/list-negative.bnt](../../../../../crates/benitoite/tests/fixtures/binding-relations/list-negative.bnt) | `check`／終了 2／E0474 | 15 | `.bnt` +12/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/tests/fixtures/binding-relations/pattern-negative.bnt](../../../../../crates/benitoite/tests/fixtures/binding-relations/pattern-negative.bnt) | `check`／終了 2／E0474 | 15 | `.bnt` +12/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/tests/fixtures/binding-relations/record-negative.bnt](../../../../../crates/benitoite/tests/fixtures/binding-relations/record-negative.bnt) | `check`／終了 2／E0474 | 11 | `.bnt` +8/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |

### builders（2 件）

ビルダーの制約と動作。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/builders/list-bytes.bnt](../../../../../crates/benitoite/testdata/builders/list-bytes.bnt) | `run`／終了 0／01-06 Function-local builders | 26 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/builders/string.bnt](../../../../../crates/benitoite/testdata/builders/string.bnt) | `run`／終了 0／01-06 Function-local builders | 18 | `.bnt` +1/−1 |

### concurrency（12 件）

タスクの実行・停止と結果。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/concurrency/c12-all-results.bnt](../../../../../crates/benitoite/testdata/concurrency/c12-all-results.bnt) | `run`／終了 0／01-11 Tasks、01-11 Functions that start tasks | 22 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/concurrency/c12-allok-results.bnt](../../../../../crates/benitoite/testdata/concurrency/c12-allok-results.bnt) | `run`／終了 0／01-11 Functions that start tasks、01-11 Failure and shutdown | 31 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/concurrency/c12-cancelled-await.bnt](../../../../../crates/benitoite/testdata/concurrency/c12-cancelled-await.bnt) | `run`／終了 1／R1002／01-11 Cancellation、01-11 Tasks and handlers、01-10 Release timing and order | 35 | `.bnt` +3/−3、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/concurrency/c12-cancelled-reader.bnt](../../../../../crates/benitoite/testdata/concurrency/c12-cancelled-reader.bnt) | `run`／終了 1／R0402／01-11 Cancellation、01-10 Release timing and order、01-10 Use of released resources | 43 | `.bnt` +3/−3、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/concurrency/c12-deadlock.bnt](../../../../../crates/benitoite/testdata/concurrency/c12-deadlock.bnt) | `run`／終了 1／R1001／01-11 Failure and shutdown | 25 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/concurrency/c12-group-join-await.bnt](../../../../../crates/benitoite/testdata/concurrency/c12-group-join-await.bnt) | `run`／終了 0／01-11 Task groups、01-11 Task switching、01-11 Examples | 40 | `.bnt` +3/−3 |
| [crates/benitoite/testdata/concurrency/c12-group-released.bnt](../../../../../crates/benitoite/testdata/concurrency/c12-group-released.bnt) | `run`／終了 1／R0402／01-11 Task groups、01-10 Use of released resources | 21 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/concurrency/c12-inherited-handler.bnt](../../../../../crates/benitoite/testdata/concurrency/c12-inherited-handler.bnt) | `run`／終了 0／01-11 Tasks and handlers | 25 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/concurrency/c12-race-and-timeout.bnt](../../../../../crates/benitoite/testdata/concurrency/c12-race-and-timeout.bnt) | `run`／終了 0／01-11 Functions that start tasks、01-11 Cancellation | 28 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/concurrency/inherited_operation_task_location.bnt](../../../../../crates/benitoite/testdata/concurrency/inherited_operation_task_location.bnt) | `run`／終了 1／R0502／01-11 Tasks and handlers | 27 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/concurrency/r41-inherited-non-tail.bnt](../../../../../crates/benitoite/testdata/concurrency/r41-inherited-non-tail.bnt) | `run`／終了 1／R0502／01-11 Tasks and handlers | 19 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/concurrency/r41-task-error.bnt](../../../../../crates/benitoite/testdata/concurrency/r41-task-error.bnt) | `run`／終了 1／R0101／01-11 Failure and shutdown | 12 | `.bnt` +1/−1、`.diag.json` +1/−1 |

### effects（37 件）

効果の宣言・推論・拒否。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/effects/c11-handler-incomplete.bnt](../../../../../crates/benitoite/testdata/effects/c11-handler-incomplete.bnt) | `check`／終了 2／E0501／01-06 Typing effect declarations and handlers (first release) | 16 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/effects/c11-handler-pure.bnt](../../../../../crates/benitoite/testdata/effects/c11-handler-pure.bnt) | `check`／終了 0／01-06 Typing effect declarations and handlers (first release)、01-02 Effect declarations and handlers (first release)、01-07 User-defined effects and handlers (first release) | 18 | `.bnt` +3/−3 |
| [crates/benitoite/testdata/effects/c11-high-impact.bnt](../../../../../crates/benitoite/testdata/effects/c11-high-impact.bnt) | `check`／終了 0／01-07 High-impact operations (first release) | 14 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/effects/c11-high-impact-missing.bnt](../../../../../crates/benitoite/testdata/effects/c11-high-impact-missing.bnt) | `check`／終了 2／E0501／01-07 High-impact operations (first release) | 16 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/effects/c11-lazy-effect.bnt](../../../../../crates/benitoite/testdata/effects/c11-lazy-effect.bnt) | `check`／終了 2／E0503／01-06 Types of explicit laziness (first release) | 20 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/effects/c11-lazy-pure.bnt](../../../../../crates/benitoite/testdata/effects/c11-lazy-pure.bnt) | `check`／終了 0／01-02 Explicit laziness (first release)、01-06 Types of explicit laziness (first release) | 10 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/effects/c11-lazy-return.bnt](../../../../../crates/benitoite/testdata/effects/c11-lazy-return.bnt) | `check`／終了 2／E0218／01-02 Explicit laziness (first release) | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/effects/c11-nonoperation.bnt](../../../../../crates/benitoite/testdata/effects/c11-nonoperation.bnt) | `check`／終了 2／E0507／01-06 Typing effect declarations and handlers (first release)、01-07 Mutable cells (first release) | 13 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/effects/c11-reference-equality.bnt](../../../../../crates/benitoite/testdata/effects/c11-reference-equality.bnt) | `check`／終了 2／E0406／01-06 Mutable state (first release) | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/effects/c11-resume-outside.bnt](../../../../../crates/benitoite/testdata/effects/c11-resume-outside.bnt) | `check`／終了 2／E0509／01-02 Effect declarations and handlers (first release) | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/effects/c11-resume-type.bnt](../../../../../crates/benitoite/testdata/effects/c11-resume-type.bnt) | `check`／終了 2／E0401／01-06 Typing effect declarations and handlers (first release) | 15 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/effects/c11-state-no-cascade.bnt](../../../../../crates/benitoite/testdata/effects/c11-state-no-cascade.bnt) | `check`／終了 2／E0501／01-06 Mutable state (first release)、01-07 Mutable cells (first release) | 13 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/effects/c11-taskgroup-outside-with.bnt](../../../../../crates/benitoite/testdata/effects/c11-taskgroup-outside-with.bnt) | `check`／終了 2／E0505／01-11 Task groups | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/effects/c11-try-not-result.bnt](../../../../../crates/benitoite/testdata/effects/c11-try-not-result.bnt) | `check`／終了 2／E0440／01-09 `try` syntax for returning `Result.Error` and `Option.None` to the caller | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/effects/c11-unhandled-main.bnt](../../../../../crates/benitoite/testdata/effects/c11-unhandled-main.bnt) | `check`／終了 2／E0506／01-07 User-defined effects and handlers (first release) | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/effects/c11-with-not-resource.bnt](../../../../../crates/benitoite/testdata/effects/c11-with-not-resource.bnt) | `check`／終了 2／E0443／01-02 Resource scopes (first release) | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/effects/choose_example.bnt](../../../../../crates/benitoite/testdata/effects/choose_example.bnt) | `run`／終了 0／W0501／01-06 Instantiating effect variables | 15 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/effects/choose_io_violation.bnt](../../../../../crates/benitoite/testdata/effects/choose_io_violation.bnt) | `check`／終了 2／E0501／01-06 Instantiating effect variables | 14 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/effects/effect_var_rigid.bnt](../../../../../crates/benitoite/testdata/effects/effect_var_rigid.bnt) | `check`／終了 2／E0401／01-06 Function types and effects | 12 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/effects/f04_resources.bnt](../../../../../crates/benitoite/testdata/effects/f04_resources.bnt) | `check`／終了 0／01-10 `with` syntax | 17 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/effects/f2-lazy-failure.bnt](../../../../../crates/benitoite/testdata/effects/f2-lazy-failure.bnt) | `check`／終了 2／E0503／01-09 Typed failures and Result conversion | 13 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/effects/f2-unconstrained-rest.bnt](../../../../../crates/benitoite/testdata/effects/f2-unconstrained-rest.bnt) | `check`／終了 2／E0515／01-06 Typed failures and row conditions | 13 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/effects/first-release-cells.bnt](../../../../../crates/benitoite/testdata/effects/first-release-cells.bnt) | `check`／終了 0／01-07 Mutable cells (first release) | 14 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/effects/first-release-try.bnt](../../../../../crates/benitoite/testdata/effects/first-release-try.bnt) | `check`／終了 0／01-09 `try` syntax for returning `Result.Error` and `Option.None` to the caller | 21 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/effects/first-release-with.bnt](../../../../../crates/benitoite/testdata/effects/first-release-with.bnt) | `check`／終了 0／01-10 `with` syntax | 14 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/effects/lambda_effect_inferred.bnt](../../../../../crates/benitoite/testdata/effects/lambda_effect_inferred.bnt) | `run`／終了 0／01-06 Expression effects、01-06 Function types and effects、01-07 Timing and order of IO | 18 | `.bnt` +3/−3 |
| [crates/benitoite/testdata/effects/lambda_uses_violation.bnt](../../../../../crates/benitoite/testdata/effects/lambda_uses_violation.bnt) | `check`／終了 2／E0502／01-06 Expression effects | 16 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/effects/list_element_order.bnt](../../../../../crates/benitoite/testdata/effects/list_element_order.bnt) | `run`／終了 0／01-06 Effect subsumption | 17 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/effects/map_with_io.bnt](../../../../../crates/benitoite/testdata/effects/map_with_io.bnt) | `run`／終了 0／01-06 Instantiating effect variables、01-06 Types of standard library functions、01-07 Built-in effects | 19 | `.bnt` +3/−3 |
| [crates/benitoite/testdata/effects/map_with_io_pure_violation.bnt](../../../../../crates/benitoite/testdata/effects/map_with_io_pure_violation.bnt) | `check`／終了 2／E0501／01-06 Instantiating effect variables | 16 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/effects/outermost_only.bnt](../../../../../crates/benitoite/testdata/effects/outermost_only.bnt) | `check`／終了 2／E0401, W0501／01-06 Effect subsumption | 14 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/effects/p1-duplicate-failure.bnt](../../../../../crates/benitoite/testdata/effects/p1-duplicate-failure.bnt) | `check`／終了 2／E0419／01-07 Typed failures | 11 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/effects/pure_calls_io.bnt](../../../../../crates/benitoite/testdata/effects/pure_calls_io.bnt) | `check`／終了 2／E0501／01-06 Expression effects、01-07 Built-in functions that perform IO、01-07 Distinguishing effect types from permission control、01-07 Built-in effects | 17 | `.bnt` +4/−4、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/effects/r41-task-state-required.bnt](../../../../../crates/benitoite/testdata/effects/r41-task-state-required.bnt) | `check`／終了 2／E0501／01-11 Functions that start tasks | 20 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/effects/range-effect-arguments.bnt](../../../../../crates/benitoite/testdata/effects/range-effect-arguments.bnt) | `check`／終了 2／E0513／01-06 Scoped opaque standard types | 23 | `.bnt` +18/−0、`.diag.json` +3/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/effects/run_all_subsumption.bnt](../../../../../crates/benitoite/testdata/effects/run_all_subsumption.bnt) | `run`／終了 0／01-06 Effect subsumption | 16 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/effects/widen_result.bnt](../../../../../crates/benitoite/testdata/effects/widen_result.bnt) | `run`／終了 0／01-12 Typing rules、01-12 Computations | 20 | `.bnt` +2/−2 |

### eval（68 件）

値と評価・出力。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/eval/adt_recursive.bnt](../../../../../crates/benitoite/testdata/eval/adt_recursive.bnt) | `run`／終了 0／01-08 Function calls | 25 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/c12-constant-values.bnt](../../../../../crates/benitoite/testdata/eval/c12-constant-values.bnt) | `run`／終了 0／01-08 Constant values (first release) | 25 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/c12-lazy-deferred.bnt](../../../../../crates/benitoite/testdata/eval/c12-lazy-deferred.bnt) | `run`／終了 0／W0401／01-08 Explicit laziness (first release)、01-06 Types of explicit laziness (first release) | 23 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/eval/c12-lazy-force-error.bnt](../../../../../crates/benitoite/testdata/eval/c12-lazy-force-error.bnt) | `run`／終了 1／R0101, W0401／01-08 Explicit laziness (first release) | 15 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/eval/c12-reference-alias-update.bnt](../../../../../crates/benitoite/testdata/eval/c12-reference-alias-update.bnt) | `run`／終了 0／01-07 Mutable cells (first release)、01-06 Mutable state (first release) | 20 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/eval/call_stack_limit.bnt](../../../../../crates/benitoite/testdata/eval/call_stack_limit.bnt) | `run`／終了 1／R0901／01-08 Resource exhaustion | 19 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/eval/closure_capture.bnt](../../../../../crates/benitoite/testdata/eval/closure_capture.bnt) | `run`／終了 0／01-08 Function calls | 11 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/d6c-extensible.bnt](../../../../../crates/benitoite/testdata/eval/d6c-extensible.bnt) | `check`／終了 0／01-05 Extensible types | 24 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/div_by_zero_tail.bnt](../../../../../crates/benitoite/testdata/eval/div_by_zero_tail.bnt) | `run`／終了 1／R0101／01-08 Stopping on runtime errors | 16 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/eval/div_by_zero_trace.bnt](../../../../../crates/benitoite/testdata/eval/div_by_zero_trace.bnt) | `run`／終了 1／R0101／01-08 Stopping on runtime errors | 16 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/eval/f15_adt_recursive.bnt](../../../../../crates/benitoite/testdata/eval/f15_adt_recursive.bnt) | `run`／終了 0／01-05 Type declarations、01-05 Value construction、01-05 Patterns、01-08 Function calls | 22 | `.bnt` +4/−4 |
| [crates/benitoite/testdata/eval/f15_closure_capture.bnt](../../../../../crates/benitoite/testdata/eval/f15_closure_capture.bnt) | `run`／終了 0／01-02 Lambdas、01-03 Scope of local bindings、01-08 Function calls | 12 | `.bnt` +3/−3 |
| [crates/benitoite/testdata/eval/f15_constructor_reuse.bnt](../../../../../crates/benitoite/testdata/eval/f15_constructor_reuse.bnt) | `run`／終了 0／01-08 Strict evaluation | 40 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/f15_copied_guard_and_list_patterns.bnt](../../../../../crates/benitoite/testdata/eval/f15_copied_guard_and_list_patterns.bnt) | `run`／終了 0／01-02 Pattern matching | 40 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/f15_float_to_string.bnt](../../../../../crates/benitoite/testdata/eval/f15_float_to_string.bnt) | `run`／終了 0／01-04 Float、01-04 Type conversions | 27 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/f15_if_match_unselected.bnt](../../../../../crates/benitoite/testdata/eval/f15_if_match_unselected.bnt) | `run`／終了 0／01-08 Strict evaluation、01-08 Evaluation order、01-02 Conditionals、01-02 Pattern matching | 24 | `.bnt` +4/−4 |
| [crates/benitoite/testdata/eval/f15_lambda_delays.bnt](../../../../../crates/benitoite/testdata/eval/f15_lambda_delays.bnt) | `run`／終了 0／01-08 Strict evaluation、01-08 Evaluation order、01-08 Function calls、01-02 Lambdas | 16 | `.bnt` +4/−4 |
| [crates/benitoite/testdata/eval/f15_list_functions.bnt](../../../../../crates/benitoite/testdata/eval/f15_list_functions.bnt) | `run`／終了 0／01-05 Types defined by the prelude | 54 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/f15_nested_capture_and_long_list.bnt](../../../../../crates/benitoite/testdata/eval/f15_nested_capture_and_long_list.bnt) | `run`／終了 0／01-08 Function calls、01-08 Strict evaluation、01-02 Lambdas | 54 | `.bnt` +3/−3 |
| [crates/benitoite/testdata/eval/f15_order_call_args.bnt](../../../../../crates/benitoite/testdata/eval/f15_order_call_args.bnt) | `run`／終了 0／01-08 Evaluation order、01-08 Function calls、01-08 Strict evaluation | 17 | `.bnt` +3/−3 |
| [crates/benitoite/testdata/eval/f15_short_circuit.bnt](../../../../../crates/benitoite/testdata/eval/f15_short_circuit.bnt) | `run`／終了 0／01-04 Boolean、01-08 Strict evaluation、01-08 Evaluation order | 19 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/eval/f15_tail_lambda_and_value.bnt](../../../../../crates/benitoite/testdata/eval/f15_tail_lambda_and_value.bnt) | `run`／終了 0／01-08 Tail calls、01-08 Function calls、01-02 Lambdas | 29 | `.bnt` +3/−3 |
| [crates/benitoite/testdata/eval/float_round_floor.bnt](../../../../../crates/benitoite/testdata/eval/float_round_floor.bnt) | `run`／終了 0／01-04 Float、01-04 Type conversions | 39 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/float_to_string.bnt](../../../../../crates/benitoite/testdata/eval/float_to_string.bnt) | `run`／終了 0／01-04 Type conversions | 29 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/formatted_interpolation_order.bnt](../../../../../crates/benitoite/testdata/eval/formatted_interpolation_order.bnt) | `run`／終了 0／01-08 Evaluation order、01-12 String interpolation | 26 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/eval/hole_effect_order.bnt](../../../../../crates/benitoite/testdata/eval/hole_effect_order.bnt) | `run`／終了 0／01-02 Placeholders for partial application、01-08 Evaluation order | 52 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/eval/if_match_unselected.bnt](../../../../../crates/benitoite/testdata/eval/if_match_unselected.bnt) | `run`／終了 0／01-08 Evaluation order | 23 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/int_overflow_abs.bnt](../../../../../crates/benitoite/testdata/eval/int_overflow_abs.bnt) | `run`／終了 1／R0102, W0402／01-08 Stopping on runtime errors | 10 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/eval/int_overflow_add.bnt](../../../../../crates/benitoite/testdata/eval/int_overflow_add.bnt) | `run`／終了 1／R0102, W0402／01-04 Integer、01-08 Stopping on runtime errors | 11 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/eval/int_overflow_div.bnt](../../../../../crates/benitoite/testdata/eval/int_overflow_div.bnt) | `run`／終了 1／R0102, W0402／01-04 Integer、01-08 Stopping on runtime errors | 11 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/eval/int_overflow_floor_div.bnt](../../../../../crates/benitoite/testdata/eval/int_overflow_floor_div.bnt) | `run`／終了 1／R0102, W0402／01-08 Stopping on runtime errors | 10 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/eval/int_overflow_mul.bnt](../../../../../crates/benitoite/testdata/eval/int_overflow_mul.bnt) | `run`／終了 1／R0102, W0402／01-04 Integer、01-08 Stopping on runtime errors | 11 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/eval/int_overflow_neg.bnt](../../../../../crates/benitoite/testdata/eval/int_overflow_neg.bnt) | `run`／終了 1／R0102, W0402／01-04 Integer、01-08 Stopping on runtime errors | 11 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/eval/int_overflow_sub.bnt](../../../../../crates/benitoite/testdata/eval/int_overflow_sub.bnt) | `run`／終了 1／R0102, W0402／01-04 Integer、01-08 Stopping on runtime errors | 11 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/eval/k1-opaque/main.bnt](../../../../../crates/benitoite/testdata/eval/k1-opaque/main.bnt) | `run`／終了 0／01-03 Visibility (first release)、01-06 Equality types | 64 | `/Model.bnt` +1/−1、`/main.bnt` +2/−2 |
| [crates/benitoite/testdata/eval/lambda_delays.bnt](../../../../../crates/benitoite/testdata/eval/lambda_delays.bnt) | `run`／終了 0／01-08 Strict evaluation、01-07 Timing and order of IO | 15 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/eval/list_functions.bnt](../../../../../crates/benitoite/testdata/eval/list_functions.bnt) | `run`／終了 0／01-08 Strict evaluation | 56 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/list_hof_long.bnt](../../../../../crates/benitoite/testdata/eval/list_hof_long.bnt) | `run`／終了 0／01-08 Strict evaluation | 19 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/eval/list_hof_order.bnt](../../../../../crates/benitoite/testdata/eval/list_hof_order.bnt) | `run`／終了 0／01-08 Evaluation order | 64 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/list_sort.bnt](../../../../../crates/benitoite/testdata/eval/list_sort.bnt) | `run`／終了 0／01-08 Strict evaluation、01-04 Float | 16 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/named_contracts.bnt](../../../../../crates/benitoite/testdata/eval/named_contracts.bnt) | `run`／終了 0／01-06 Type inference and type annotations | 42 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/named_escape.bnt](../../../../../crates/benitoite/testdata/eval/named_escape.bnt) | `run`／終了 0／01-08 Evaluation order | 30 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/named_failure.bnt](../../../../../crates/benitoite/testdata/eval/named_failure.bnt) | `run`／終了 1／R0101／01-08 Evaluation order、01-08 Stopping on runtime errors | 23 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/eval/named_methods.bnt](../../../../../crates/benitoite/testdata/eval/named_methods.bnt) | `run`／終了 0／01-08 Evaluation order | 49 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/named_operations.bnt](../../../../../crates/benitoite/testdata/eval/named_operations.bnt) | `run`／終了 0／01-08 Evaluation order | 33 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/named_order.bnt](../../../../../crates/benitoite/testdata/eval/named_order.bnt) | `run`／終了 0／01-08 Evaluation order | 27 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/named_partials.bnt](../../../../../crates/benitoite/testdata/eval/named_partials.bnt) | `run`／終了 0／01-02 Placeholders for partial application、01-08 Evaluation order | 90 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/eval/named_record_values.bnt](../../../../../crates/benitoite/testdata/eval/named_record_values.bnt) | `run`／終了 0／01-02 Placeholders for partial application | 20 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/named_tail.bnt](../../../../../crates/benitoite/testdata/eval/named_tail.bnt) | `run`／終了 0／01-08 Tail calls | 11 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/option_result_functions.bnt](../../../../../crates/benitoite/testdata/eval/option_result_functions.bnt) | `run`／終了 0／01-05 Types defined by the prelude | 71 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/order_binary_list_ctor.bnt](../../../../../crates/benitoite/testdata/eval/order_binary_list_ctor.bnt) | `run`／終了 0／01-08 Evaluation order | 31 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/order_call_args.bnt](../../../../../crates/benitoite/testdata/eval/order_call_args.bnt) | `run`／終了 0／01-08 Evaluation order | 18 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/order_pipe.bnt](../../../../../crates/benitoite/testdata/eval/order_pipe.bnt) | `run`／終了 0／01-08 Evaluation order | 23 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/parse_functions.bnt](../../../../../crates/benitoite/testdata/eval/parse_functions.bnt) | `run`／終了 0／01-04 Type conversions | 43 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/placeholder_delays.bnt](../../../../../crates/benitoite/testdata/eval/placeholder_delays.bnt) | `run`／終了 0／01-08 Evaluation order | 25 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/r41-main-tail-error.bnt](../../../../../crates/benitoite/testdata/eval/r41-main-tail-error.bnt) | `run`／終了 1／R0101／01-08 Tail calls | 12 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/eval/range-selection-waits.bnt](../../../../../crates/benitoite/testdata/eval/range-selection-waits.bnt) | `run`／終了 0 | 14 | `.bnt` +11/−0、`.exit` +1/−0、`.mode` +1/−0、`.stdout` +1/−0 |
| [crates/benitoite/testdata/eval/short_circuit.bnt](../../../../../crates/benitoite/testdata/eval/short_circuit.bnt) | `run`／終了 0／01-04 Boolean、01-08 Evaluation order | 21 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/string_compare.bnt](../../../../../crates/benitoite/testdata/eval/string_compare.bnt) | `run`／終了 0／01-04 String、01-04 List of types | 20 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/string_positions.bnt](../../../../../crates/benitoite/testdata/eval/string_positions.bnt) | `run`／終了 0／01-04 String、01-04 List of types | 47 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/tail_and_or.bnt](../../../../../crates/benitoite/testdata/eval/tail_and_or.bnt) | `run`／終了 0／01-04 Boolean、01-08 Tail calls | 14 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/tail_lambda_and_value.bnt](../../../../../crates/benitoite/testdata/eval/tail_lambda_and_value.bnt) | `run`／終了 0／01-08 Tail calls、01-12 Tail-call guarantee | 37 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/eval/tail_mutual.bnt](../../../../../crates/benitoite/testdata/eval/tail_mutual.bnt) | `run`／終了 0／01-08 Tail calls | 17 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/tail_self.bnt](../../../../../crates/benitoite/testdata/eval/tail_self.bnt) | `run`／終了 0／01-08 Tail calls | 13 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/eval/tester-outside-refinement.bnt](../../../../../crates/benitoite/testdata/eval/tester-outside-refinement.bnt) | `run`／終了 0 | 36 | `.bnt` +30/−0、`.exit` +1/−0、`.mode` +1/−0、`.stdout` +4/−0 |
| [crates/benitoite/testdata/eval/trace_truncated.bnt](../../../../../crates/benitoite/testdata/eval/trace_truncated.bnt) | `run`／終了 1／R0101, W0401／01-08 Stopping on runtime errors | 20 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/eval/value_too_large.bnt](../../../../../crates/benitoite/testdata/eval/value_too_large.bnt) | `run`／終了 1／R0902／01-08 Resource exhaustion、01-04 String | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/eval/width-display-numbers.bnt](../../../../../crates/benitoite/testdata/eval/width-display-numbers.bnt) | `run`／終了 0／01-06 Operator typing | 121 | `.bnt` +1/−1 |

### external（34 件）

外部の宣言・呼出し・結果。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/external/adapter-lifetime/main.bnt](../../../../../crates/benitoite/testdata/external/adapter-lifetime/main.bnt) | `run`／終了 0／01-02 External function declarations | 88 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/adapter-route/main.bnt](../../../../../crates/benitoite/testdata/external/adapter-route/main.bnt) | `run`／終了 0／01-02 External function declarations | 52 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/aliased-result/main.bnt](../../../../../crates/benitoite/testdata/external/aliased-result/main.bnt) | `run`／終了 1／R0905／01-08 Resource exhaustion | 23 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/argument-type/main.bnt](../../../../../crates/benitoite/testdata/external/argument-type/main.bnt) | `check`／終了 2／E1008／01-02 Attributes (first release) | 28 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/bad-character/main.bnt](../../../../../crates/benitoite/testdata/external/bad-character/main.bnt) | `run`／終了 1／R0601／01-08 Stopping on runtime errors | 15 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/bad-option/main.bnt](../../../../../crates/benitoite/testdata/external/bad-option/main.bnt) | `run`／終了 1／R0601／01-08 Stopping on runtime errors | 16 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/bad-pointer/main.bnt](../../../../../crates/benitoite/testdata/external/bad-pointer/main.bnt) | `run`／終了 1／R0601／01-08 Stopping on runtime errors | 15 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/bad-utf8/main.bnt](../../../../../crates/benitoite/testdata/external/bad-utf8/main.bnt) | `run`／終了 1／R0601／01-08 Stopping on runtime errors | 15 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/diagnostics/main.bnt](../../../../../crates/benitoite/testdata/external/diagnostics/main.bnt) | `check`／終了 2／E1002, E1004, E1007／01-02 Attributes (first release)、01-02 External function declarations | 55 | `.diag.json` +3/−3、`/main.bnt` +2/−2 |
| [crates/benitoite/testdata/external/imports/main.bnt](../../../../../crates/benitoite/testdata/external/imports/main.bnt) | `check`／終了 2／E1005／01-02 Attributes (first release) | 21 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/interface/main.bnt](../../../../../crates/benitoite/testdata/external/interface/main.bnt) | `run`／終了 0／01-02 External function declarations | 29 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/interface-diagnostics/main.bnt](../../../../../crates/benitoite/testdata/external/interface-diagnostics/main.bnt) | `check`／終了 2／E1006, E1007, E1008, E1009／01-02 External function declarations | 94 | `.diag.json` +6/−6、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/large-table/main.bnt](../../../../../crates/benitoite/testdata/external/large-table/main.bnt) | `run`／終了 1／R0906／01-08 Resource exhaustion | 15 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/memory/main.bnt](../../../../../crates/benitoite/testdata/external/memory/main.bnt) | `run`／終了 1／R0905／01-08 Stopping on runtime errors、01-08 Resource exhaustion | 29 | `.diag.json` +1/−1、`/main.bnt` +2/−2 |
| [crates/benitoite/testdata/external/missing/main.bnt](../../../../../crates/benitoite/testdata/external/missing/main.bnt) | `check`／終了 2／E1001／01-02 Attributes (first release) | 18 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/record-mismatch/main.bnt](../../../../../crates/benitoite/testdata/external/record-mismatch/main.bnt) | `check`／終了 2／E1008, E1009／01-02 External function declarations | 74 | `.diag.json` +4/−4、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/records/main.bnt](../../../../../crates/benitoite/testdata/external/records/main.bnt) | `run`／終了 0／01-02 External function declarations | 135 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/refinement-field-failure/main.bnt](../../../../../crates/benitoite/testdata/external/refinement-field-failure/main.bnt) | `run`／終了 1／R0602／01-02 External function declarations | 95 | `.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0、`.text.stderr` +10/−0、`/main.bnt` +21/−0、`/x.wasm` バイナリ、`/x.wat` +61/−0 |
| [crates/benitoite/testdata/external/refinement-ok/main.bnt](../../../../../crates/benitoite/testdata/external/refinement-ok/main.bnt) | `run`／終了 0／01-02 External function declarations | 17 | `.exit` +1/−0、`.mode` +1/−0、`.stdout` +1/−0、`/main.bnt` +7/−0、`/x.wasm` バイナリ、`/x.wat` +7/−0 |
| [crates/benitoite/testdata/external/refinement-outer-failure/main.bnt](../../../../../crates/benitoite/testdata/external/refinement-outer-failure/main.bnt) | `run`／終了 1／R0602／01-02 External function declarations | 27 | `.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0、`.text.stderr` +10/−0、`/main.bnt` +7/−0、`/x.wasm` バイナリ、`/x.wat` +7/−0 |
| [crates/benitoite/testdata/external/resource/main.bnt](../../../../../crates/benitoite/testdata/external/resource/main.bnt) | `run`／終了 0／01-07 Effects of external functions | 454 | `/Lib/Cell.bnt` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/resource-effect/main.bnt](../../../../../crates/benitoite/testdata/external/resource-effect/main.bnt) | `check`／終了 2／E0816／01-07 Effects of external functions | 351 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/root/main.bnt](../../../../../crates/benitoite/testdata/external/root/main.bnt) | `run`／終了 0／01-02 Attributes (first release)、01-02 External function declarations | 32 | `/main.bnt` +2/−2 |
| [crates/benitoite/testdata/external/roundtrip/main.bnt](../../../../../crates/benitoite/testdata/external/roundtrip/main.bnt) | `run`／終了 0／01-02 External function declarations | 100 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/self-package/main.bnt](../../../../../crates/benitoite/testdata/external/self-package/main.bnt) | `check`／終了 0／01-03 Dependency declarations and `package.bnt` | 23 | `/Calc.bnt` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/self-package-outside/main.bnt](../../../../../crates/benitoite/testdata/external/self-package-outside/main.bnt) | `check`／終了 2／E1003／01-03 Dependency declarations and `package.bnt` | 42 | `.diag.json` +2/−2、`/Calc.bnt` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/trap/main.bnt](../../../../../crates/benitoite/testdata/external/trap/main.bnt) | `run`／終了 1／R0601／01-08 Stopping on runtime errors、01-08 Resource exhaustion | 26 | `.diag.json` +1/−1、`/main.bnt` +2/−2 |
| [crates/benitoite/testdata/external/unsupported-inner/main.bnt](../../../../../crates/benitoite/testdata/external/unsupported-inner/main.bnt) | `check`／終了 2／E1008, E1009／01-02 External function declarations | 46 | `.diag.json` +2/−2、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/wit-docs-declarations/main.bnt](../../../../../crates/benitoite/testdata/external/wit-docs-declarations/main.bnt) | `run`／終了 0／01-02 External function declarations | 419 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/wit-docs-values/main.bnt](../../../../../crates/benitoite/testdata/external/wit-docs-values/main.bnt) | `run`／終了 0／01-02 External function declarations | 269 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/wit-generic-recursive.bnt](../../../../../crates/benitoite/testdata/external/wit-generic-recursive.bnt) | `check`／終了 2／E1010／01-02 External function declarations | 12 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/external/wit-generic-values/main.bnt](../../../../../crates/benitoite/testdata/external/wit-generic-values/main.bnt) | `run`／終了 0／01-02 External function declarations | 66 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/wit-tuple-values/main.bnt](../../../../../crates/benitoite/testdata/external/wit-tuple-values/main.bnt) | `run`／終了 0／01-02 External function declarations | 78 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/external/wit-variant-fields/main.bnt](../../../../../crates/benitoite/testdata/external/wit-variant-fields/main.bnt) | `run`／終了 0／01-02 External function declarations | 61 | `/main.bnt` +1/−1 |

### fmt（17 件）

整形の正規形。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/fmt/blank_lines.bnt](../../../../../crates/benitoite/testdata/fmt/blank_lines.bnt) | `fmt`／終了 0／整形結果 | 64 | `.bnt` +1/−1、`.formatted` +1/−1 |
| [crates/benitoite/testdata/fmt/comments.bnt](../../../../../crates/benitoite/testdata/fmt/comments.bnt) | `fmt`／終了 0／01-01 Comments／整形結果 | 42 | `.bnt` +2/−2、`.formatted` +2/−2 |
| [crates/benitoite/testdata/fmt/example.bnt](../../../../../crates/benitoite/testdata/fmt/example.bnt) | `fmt`／終了 0／整形結果 | 49 | `.bnt` +1/−1、`.formatted` +1/−1 |
| [crates/benitoite/testdata/fmt/header.bnt](../../../../../crates/benitoite/testdata/fmt/header.bnt) | `fmt`／終了 0／01-02 File header／整形結果 | 32 | `.bnt` +1/−1、`.formatted` +1/−1 |
| [crates/benitoite/testdata/fmt/indent.bnt](../../../../../crates/benitoite/testdata/fmt/indent.bnt) | `fmt`／終了 0／01-02 Blocks and statements／整形結果 | 62 | `.bnt` +2/−2、`.formatted` +2/−2 |
| [crates/benitoite/testdata/fmt/line_ends.bnt](../../../../../crates/benitoite/testdata/fmt/line_ends.bnt) | `fmt`／終了 0／整形結果 | 17 | `.bnt` +1/−1、`.formatted` +1/−1 |
| [crates/benitoite/testdata/fmt/multiline_string.bnt](../../../../../crates/benitoite/testdata/fmt/multiline_string.bnt) | `fmt`／終了 0／01-01 Multiline strings and raw strings (first release)／整形結果 | 36 | `.bnt` +2/−2、`.formatted` +2/−2 |
| [crates/benitoite/testdata/fmt/package-visibility.bnt](../../../../../crates/benitoite/testdata/fmt/package-visibility.bnt) | `fmt`／終了 0／01-03 Visibility (first release)／整形結果 | 10 | `.bnt` +1/−1、`.formatted` +1/−1 |
| [crates/benitoite/testdata/fmt/package-visibility-newline.bnt](../../../../../crates/benitoite/testdata/fmt/package-visibility-newline.bnt) | `fmt`／終了 0／01-01 Line breaks as separators、01-03 Visibility (first release)／整形結果 | 14 | `.bnt` +2/−2、`.formatted` +2/−2 |
| [crates/benitoite/testdata/fmt/proof-steps.bnt](../../../../../crates/benitoite/testdata/fmt/proof-steps.bnt) | `fmt`／終了 0／整形結果 | 52 | `.bnt` +23/−0、`.exit` +1/−0、`.formatted` +27/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/fmt/range-parameters.bnt](../../../../../crates/benitoite/testdata/fmt/range-parameters.bnt) | `fmt`／終了 0／整形結果 | 101 | `.bnt` +43/−0、`.exit` +1/−0、`.formatted` +56/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/fmt/record-field-dependency.bnt](../../../../../crates/benitoite/testdata/fmt/record-field-dependency.bnt) | `fmt`／終了 0／整形結果 | 30 | `.bnt` +13/−0、`.exit` +1/−0、`.formatted` +15/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/fmt/refinement-multi-line.bnt](../../../../../crates/benitoite/testdata/fmt/refinement-multi-line.bnt) | `fmt`／終了 0／整形結果 | 74 | `.bnt` +34/−0、`.exit` +1/−0、`.formatted` +38/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/fmt/refinement-single-line.bnt](../../../../../crates/benitoite/testdata/fmt/refinement-single-line.bnt) | `fmt`／終了 0／整形結果 | 49 | `.bnt` +20/−0、`.exit` +1/−0、`.formatted` +27/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/fmt/spaces.bnt](../../../../../crates/benitoite/testdata/fmt/spaces.bnt) | `fmt`／終了 0／01-01 Operators and delimiters／整形結果 | 54 | `.bnt` +2/−2、`.formatted` +2/−2 |
| [crates/benitoite/testdata/fmt/try-actions.bnt](../../../../../crates/benitoite/testdata/fmt/try-actions.bnt) | `fmt`／終了 0／01-02 Returning `Result.Error` and `Option.None` to the caller (first release)／整形結果 | 42 | `.bnt` +2/−2、`.formatted` +2/−2 |
| [crates/benitoite/testdata/fmt/value-parameters.bnt](../../../../../crates/benitoite/testdata/fmt/value-parameters.bnt) | `fmt`／終了 0／整形結果 | 39 | `.bnt` +17/−0、`.exit` +1/−0、`.formatted` +20/−0、`.mode` +1/−0 |

### handlers（49 件）

ハンドラ・継続の契約。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/handlers/c12-builtin-port.bnt](../../../../../crates/benitoite/testdata/handlers/c12-builtin-port.bnt) | `run`／終了 0／01-07 User-defined effects and handlers (first release)、01-06 Typing effect declarations and handlers (first release) | 26 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/handlers/c12-discard-reader.bnt](../../../../../crates/benitoite/testdata/handlers/c12-discard-reader.bnt) | `run`／終了 1／R0402／01-07 User-defined effects and handlers (first release)、01-06 Typing effect declarations and handlers (first release)、01-10 Release timing and order、01-10 Use of released resources | 37 | `.bnt` +4/−4、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/c12-nested-forward.bnt](../../../../../crates/benitoite/testdata/handlers/c12-nested-forward.bnt) | `run`／終了 0／01-07 User-defined effects and handlers (first release)、01-06 Typing effect declarations and handlers (first release) | 27 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/handlers/c12-non-tail-resume.bnt](../../../../../crates/benitoite/testdata/handlers/c12-non-tail-resume.bnt) | `run`／終了 0／01-07 User-defined effects and handlers (first release)、01-06 Typing effect declarations and handlers (first release) | 26 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/handlers/c12-resume-twice.bnt](../../../../../crates/benitoite/testdata/handlers/c12-resume-twice.bnt) | `run`／終了 1／R0501／01-07 User-defined effects and handlers (first release)、01-06 Typing effect declarations and handlers (first release) | 24 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/c12-tail-deep.bnt](../../../../../crates/benitoite/testdata/handlers/c12-tail-deep.bnt) | `run`／終了 0／01-07 User-defined effects and handlers (first release)、01-06 Typing effect declarations and handlers (first release) | 20 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/handlers/clause-range-failure-escape.bnt](../../../../../crates/benitoite/testdata/handlers/clause-range-failure-escape.bnt) | `check`／終了 2／E0514／01-06 Typing effect declarations and handlers (first release) | 23 | `.bnt` +20/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/handlers/clause-type-failure-escape.bnt](../../../../../crates/benitoite/testdata/handlers/clause-type-failure-escape.bnt) | `check`／終了 2／E0514／01-06 Typing effect declarations and handlers (first release) | 23 | `.bnt` +20/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/handlers/f04_log.bnt](../../../../../crates/benitoite/testdata/handlers/f04_log.bnt) | `check`／終了 0／01-02 Effect declarations and handlers (first release) | 28 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/handlers/f1-ambiguous.bnt](../../../../../crates/benitoite/testdata/handlers/f1-ambiguous.bnt) | `check`／終了 2／E0517／01-07 Typed failures | 12 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/f1-arguments-extra.bnt](../../../../../crates/benitoite/testdata/handlers/f1-arguments-extra.bnt) | `check`／終了 2／E0513／01-07 Typed failures | 9 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/f1-arguments-missing.bnt](../../../../../crates/benitoite/testdata/handlers/f1-arguments-missing.bnt) | `check`／終了 2／E0513／01-07 Typed failures | 9 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/f1-arguments-ordinary.bnt](../../../../../crates/benitoite/testdata/handlers/f1-arguments-ordinary.bnt) | `check`／終了 2／E0513／01-07 Typed failures | 12 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/f1-join-annotation.bnt](../../../../../crates/benitoite/testdata/handlers/f1-join-annotation.bnt) | `check`／終了 2／E0514／01-07 Typed failures | 9 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/f1-join-effects.bnt](../../../../../crates/benitoite/testdata/handlers/f1-join-effects.bnt) | `check`／終了 2／E0514／01-07 Typed failures | 11 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/f1-join-else-if.bnt](../../../../../crates/benitoite/testdata/handlers/f1-join-else-if.bnt) | `check`／終了 2／E0514／01-07 Typed failures | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/f1-join-expected-type.bnt](../../../../../crates/benitoite/testdata/handlers/f1-join-expected-type.bnt) | `check`／終了 2／E0514／01-07 Typed failures | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/f1-join-function-value.bnt](../../../../../crates/benitoite/testdata/handlers/f1-join-function-value.bnt) | `check`／終了 2／E0514, E0515／01-07 Typed failures | 16 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/handlers/f1-join-if.bnt](../../../../../crates/benitoite/testdata/handlers/f1-join-if.bnt) | `check`／終了 2／E0514／01-07 Typed failures | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/f1-join-partial.bnt](../../../../../crates/benitoite/testdata/handlers/f1-join-partial.bnt) | `check`／終了 2／E0514／01-07 Typed failures | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/f1-join-pipe.bnt](../../../../../crates/benitoite/testdata/handlers/f1-join-pipe.bnt) | `check`／終了 2／E0514／01-07 Typed failures | 12 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/f1-join-result-type.bnt](../../../../../crates/benitoite/testdata/handlers/f1-join-result-type.bnt) | `check`／終了 2／E0514／01-07 Typed failures | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/f1-mixed.bnt](../../../../../crates/benitoite/testdata/handlers/f1-mixed.bnt) | `check`／終了 2／E0518／01-07 Typed failures | 16 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/f1-nofail-builtin-value.bnt](../../../../../crates/benitoite/testdata/handlers/f1-nofail-builtin-value.bnt) | `check`／終了 2／E0515／01-07 Typed failures | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/f1-nofail-call.bnt](../../../../../crates/benitoite/testdata/handlers/f1-nofail-call.bnt) | `check`／終了 2／E0515／01-07 Typed failures | 15 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/f1-nofail-dictionary-value.bnt](../../../../../crates/benitoite/testdata/handlers/f1-nofail-dictionary-value.bnt) | `check`／終了 2／E0514, E0515／01-07 Typed failures | 19 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/handlers/f1-nofail-expected-accept.bnt](../../../../../crates/benitoite/testdata/handlers/f1-nofail-expected-accept.bnt) | `check`／終了 2／E0515／01-07 Typed failures | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/f1-nofail-instantiation.bnt](../../../../../crates/benitoite/testdata/handlers/f1-nofail-instantiation.bnt) | `check`／終了 2／E0514, E0515／01-07 Typed failures | 20 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/handlers/f1-nofail-method-value.bnt](../../../../../crates/benitoite/testdata/handlers/f1-nofail-method-value.bnt) | `check`／終了 2／E0514, E0515／01-07 Typed failures | 24 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/handlers/f1-nofail-signature.bnt](../../../../../crates/benitoite/testdata/handlers/f1-nofail-signature.bnt) | `check`／終了 2／E0515／01-07 Typed failures | 12 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/f1-resume.bnt](../../../../../crates/benitoite/testdata/handlers/f1-resume.bnt) | `check`／終了 2／E0516／01-07 Typed failures | 12 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/f1-typed-failure.bnt](../../../../../crates/benitoite/testdata/handlers/f1-typed-failure.bnt) | `run`／終了 0／01-07 Typed failures、01-06 Typed failures and row conditions | 65 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/handlers/f2-result-conversion.bnt](../../../../../crates/benitoite/testdata/handlers/f2-result-conversion.bnt) | `run`／終了 0／01-09 Typed failures and Result conversion | 22 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/handlers/first-release-log.bnt](../../../../../crates/benitoite/testdata/handlers/first-release-log.bnt) | `check`／終了 0／01-07 User-defined effects and handlers (first release) | 24 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/handlers/first-release-parse-all.bnt](../../../../../crates/benitoite/testdata/handlers/first-release-parse-all.bnt) | `check`／終了 0／01-06 Typing effect declarations and handlers (first release) | 24 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/handlers/first-release-port.bnt](../../../../../crates/benitoite/testdata/handlers/first-release-port.bnt) | `check`／終了 0／01-07 User-defined effects and handlers (first release) | 23 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/handlers/secf1-captured-local.bnt](../../../../../crates/benitoite/testdata/handlers/secf1-captured-local.bnt) | `check`／終了 2／E0401／01-06 Typing effect declarations and handlers (first release)、01-12 Handlers | 20 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/secf1-clause-local.bnt](../../../../../crates/benitoite/testdata/handlers/secf1-clause-local.bnt) | `run`／終了 0／01-06 Typing effect declarations and handlers (first release)、01-12 Handlers | 52 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/handlers/secf1-closure.bnt](../../../../../crates/benitoite/testdata/handlers/secf1-closure.bnt) | `check`／終了 2／E0401／01-06 Typing effect declarations and handlers (first release)、01-12 Handlers | 18 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/secf1-deferred-alias.bnt](../../../../../crates/benitoite/testdata/handlers/secf1-deferred-alias.bnt) | `check`／終了 2／E0401／01-06 Typing effect declarations and handlers (first release)、01-12 Handlers | 22 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/secf1-early-return.bnt](../../../../../crates/benitoite/testdata/handlers/secf1-early-return.bnt) | `check`／終了 2／E0401／01-06 Typing effect declarations and handlers (first release)、01-12 Handlers | 21 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/secf1-effect-confusion.bnt](../../../../../crates/benitoite/testdata/handlers/secf1-effect-confusion.bnt) | `check`／終了 2／E0401／01-06 Typing effect declarations and handlers (first release)、01-12 Handlers | 30 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/secf1-nested-escape.bnt](../../../../../crates/benitoite/testdata/handlers/secf1-nested-escape.bnt) | `check`／終了 2／E0401／01-06 Typing effect declarations and handlers (first release)、01-12 Handlers | 26 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/secf1-outer-type-param.bnt](../../../../../crates/benitoite/testdata/handlers/secf1-outer-type-param.bnt) | `check`／終了 2／E0401／01-06 Typing effect declarations and handlers (first release) | 31 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/secf1-result.bnt](../../../../../crates/benitoite/testdata/handlers/secf1-result.bnt) | `check`／終了 2／E0401／01-06 Typing effect declarations and handlers (first release)、01-12 Handlers | 18 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/secf1-value-confusion.bnt](../../../../../crates/benitoite/testdata/handlers/secf1-value-confusion.bnt) | `check`／終了 2／E0401／01-06 Typing effect declarations and handlers (first release)、01-12 Handlers | 26 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/handlers/todo178-placeholder-resume-error.bnt](../../../../../crates/benitoite/testdata/handlers/todo178-placeholder-resume-error.bnt) | `check`／終了 2／E0509／01-02 Placeholders for partial application | 28 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/handlers/todo190-guard-local-handler.bnt](../../../../../crates/benitoite/testdata/handlers/todo190-guard-local-handler.bnt) | `run`／終了 0／01-06 Typing effect declarations and handlers (first release) | 28 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/handlers/todo190-guard-resume.bnt](../../../../../crates/benitoite/testdata/handlers/todo190-guard-resume.bnt) | `check`／終了 2／E0509／01-06 Typing effect declarations and handlers (first release) | 17 | `.bnt` +1/−1、`.diag.json` +1/−1 |

### io（26 件）

外部操作・結果。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/io/c12-close-reader-twice.bnt](../../../../../crates/benitoite/testdata/io/c12-close-reader-twice.bnt) | `run`／終了 0／01-10 Release failure、01-10 Resource types | 32 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/io/c12-process-exit-flush.bnt](../../../../../crates/benitoite/testdata/io/c12-process-exit-flush.bnt) | `run`／終了 7／01-07 High-impact operations (first release)、01-10 Release timing and order | 21 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/io/c12-reader-lines.bnt](../../../../../crates/benitoite/testdata/io/c12-reader-lines.bnt) | `run`／終了 0／01-10 Resource types、01-10 `with` syntax | 28 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/io/c12-stdin-invalid-utf8.bnt](../../../../../crates/benitoite/testdata/io/c12-stdin-invalid-utf8.bnt) | `run`／終了 0／01-07 Strings received from outside、01-07 IO failures | 15 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/io/c12-stdin-lines.bnt](../../../../../crates/benitoite/testdata/io/c12-stdin-lines.bnt) | `run`／終了 0／01-07 IO failures、01-07 Strings received from outside | 25 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/io/c12-stdin-remaining.bnt](../../../../../crates/benitoite/testdata/io/c12-stdin-remaining.bnt) | `run`／終了 0／01-07 Timing and order of IO | 24 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/io/c12-with-reader-release.bnt](../../../../../crates/benitoite/testdata/io/c12-with-reader-release.bnt) | `run`／終了 1／R0402／01-10 Resource types、01-10 `with` syntax、01-10 Release timing and order、01-10 Use of released resources | 32 | `.bnt` +4/−4、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/io/c12-with-return-release.bnt](../../../../../crates/benitoite/testdata/io/c12-with-return-release.bnt) | `run`／終了 1／R0402／01-10 Release timing and order、01-10 `with` syntax、01-10 Use of released resources | 35 | `.bnt` +3/−3、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/io/c12-with-try-release.bnt](../../../../../crates/benitoite/testdata/io/c12-with-try-release.bnt) | `run`／終了 1／R0402／01-10 Release timing and order、01-10 `with` syntax、01-10 Use of released resources | 36 | `.bnt` +3/−3、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/io/c12-write-append.bnt](../../../../../crates/benitoite/testdata/io/c12-write-append.bnt) | `run`／終了 0／01-07 High-impact operations (first release)、01-07 Timing and order of IO | 18 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/io/l40-clock-handled.bnt](../../../../../crates/benitoite/testdata/io/l40-clock-handled.bnt) | `run`／終了 0／01-07 User-defined effects and handlers (first release) | 28 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/io/l40-console-bytes.bnt](../../../../../crates/benitoite/testdata/io/l40-console-bytes.bnt) | `run`／終了 0 | 19 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/io/l40-console-lines.bnt](../../../../../crates/benitoite/testdata/io/l40-console-lines.bnt) | `run`／終了 0／01-07 Strings received from outside | 23 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/io/l40-file-paths.bnt](../../../../../crates/benitoite/testdata/io/l40-file-paths.bnt) | `run`／終了 0／01-07 IO failures | 59 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/io/l40-file-resources.bnt](../../../../../crates/benitoite/testdata/io/l40-file-resources.bnt) | `run`／終了 0／01-10 Release timing and order | 52 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/io/l40-random-handled.bnt](../../../../../crates/benitoite/testdata/io/l40-random-handled.bnt) | `run`／終了 0／01-07 User-defined effects and handlers (first release) | 32 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/io/main_err.bnt](../../../../../crates/benitoite/testdata/io/main_err.bnt) | `run`／終了 1／01-07 Program entry point | 11 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/io/main_ok.bnt](../../../../../crates/benitoite/testdata/io/main_ok.bnt) | `run`／終了 0／01-07 Program entry point | 10 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/io/main_unit.bnt](../../../../../crates/benitoite/testdata/io/main_unit.bnt) | `run`／終了 0／01-07 Program entry point、01-04 Unit、01-08 Program execution | 12 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/io/print_println_eprintln.bnt](../../../../../crates/benitoite/testdata/io/print_println_eprintln.bnt) | `run`／終了 0／01-07 Timing and order of IO、01-07 Built-in effects、01-07 Built-in functions that perform IO | 14 | `.bnt` +3/−3 |
| [crates/benitoite/testdata/io/process_args.bnt](../../../../../crates/benitoite/testdata/io/process_args.bnt) | `run`／終了 0／01-07 Program entry point、01-07 Built-in functions that perform IO | 14 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/io/read_text_bom_kept.bnt](../../../../../crates/benitoite/testdata/io/read_text_bom_kept.bnt) | `run`／終了 0／01-07 Built-in functions that perform IO、01-04 String | 14 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/io/read_text_invalid_utf8.bnt](../../../../../crates/benitoite/testdata/io/read_text_invalid_utf8.bnt) | `run`／終了 0／01-07 Strings received from outside、01-07 Built-in functions that perform IO、01-04 String | 15 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/io/read_text_missing.bnt](../../../../../crates/benitoite/testdata/io/read_text_missing.bnt) | `run`／終了 0／01-07 IO failures、01-07 Built-in functions that perform IO | 14 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/io/read_text_ok.bnt](../../../../../crates/benitoite/testdata/io/read_text_ok.bnt) | `run`／終了 0／01-07 IO failures、01-07 Built-in functions that perform IO | 16 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/io/runtime_error_flushes.bnt](../../../../../crates/benitoite/testdata/io/runtime_error_flushes.bnt) | `run`／終了 1／R0101, W0401／01-07 Timing and order of IO、01-08 Stopping on runtime errors | 14 | `.bnt` +2/−2、`.diag.json` +2/−2 |

### lexical（34 件）

字句・診断。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/lexical/bad_escape.bnt](../../../../../crates/benitoite/testdata/lexical/bad_escape.bnt) | `check`／終了 2／E0110／01-01 String literals、01-01 Character literals | 14 | `.bnt` +2/−2、`.diag.json` +4/−4 |
| [crates/benitoite/testdata/lexical/bidi_in_comment.bnt](../../../../../crates/benitoite/testdata/lexical/bidi_in_comment.bnt) | `check`／終了 2／E0104／01-01 Source files and character set、01-01 Comments | 8 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/lexical/bidi_in_string.bnt](../../../../../crates/benitoite/testdata/lexical/bidi_in_string.bnt) | `check`／終了 2／E0104／01-01 Source files and character set、01-01 String literals | 17 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/lexical/bom_at_start.bnt](../../../../../crates/benitoite/testdata/lexical/bom_at_start.bnt) | `check`／終了 2／E0107 | 10 | `.bnt` +1/−1、`.diag.json` +1/−1、`.text.stderr` +3/−3 |
| [crates/benitoite/testdata/lexical/bom_in_middle.bnt](../../../../../crates/benitoite/testdata/lexical/bom_in_middle.bnt) | `check`／終了 2／E0104／01-01 Source files and character set、01-01 Comments | 8 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/lexical/c11-decimal-exponent.bnt](../../../../../crates/benitoite/testdata/lexical/c11-decimal-exponent.bnt) | `check`／終了 2／E0124／01-01 Decimal literals (first release) | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/lexical/c11-decimal-suffix.bnt](../../../../../crates/benitoite/testdata/lexical/c11-decimal-suffix.bnt) | `check`／終了 2／E0124／01-01 Decimal literals (first release) | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/lexical/c11-multiline-indent.bnt](../../../../../crates/benitoite/testdata/lexical/c11-multiline-indent.bnt) | `check`／終了 2／E0122／01-01 Multiline strings and raw strings (first release) | 9 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/lexical/c11-multiline-open.bnt](../../../../../crates/benitoite/testdata/lexical/c11-multiline-open.bnt) | `check`／終了 2／E0121／01-01 Multiline strings and raw strings (first release) | 20 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/lexical/c11-shebang-position.bnt](../../../../../crates/benitoite/testdata/lexical/c11-shebang-position.bnt) | `check`／終了 2／E0105, E0211／01-01 Shebang lines (first release) | 9 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/lexical/c11-strings.bnt](../../../../../crates/benitoite/testdata/lexical/c11-strings.bnt) | `run`／終了 0／01-01 Multiline strings and raw strings (first release)、01-02 String interpolation (first release) | 30 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/lexical/comment_kept_out.bnt](../../../../../crates/benitoite/testdata/lexical/comment_kept_out.bnt) | `run`／終了 0／01-01 Comments、01-01 String literals | 10 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/lexical/control_in_literal.bnt](../../../../../crates/benitoite/testdata/lexical/control_in_literal.bnt) | `check`／終了 2／E0114／01-01 String literals | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/lexical/crlf_ok.bnt](../../../../../crates/benitoite/testdata/lexical/crlf_ok.bnt) | `run`／終了 0／01-01 Line breaks、01-01 Line breaks as separators | 10 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/lexical/empty_char.bnt](../../../../../crates/benitoite/testdata/lexical/empty_char.bnt) | `check`／終了 2／E0112／01-01 Character literals | 7 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/lexical/float_malformed.bnt](../../../../../crates/benitoite/testdata/lexical/float_malformed.bnt) | `check`／終了 2／E0116／01-01 Floating-point literals、01-01 Characters immediately following numeric literals | 18 | `.bnt` +2/−2、`.diag.json` +6/−6 |
| [crates/benitoite/testdata/lexical/fullwidth_space.bnt](../../../../../crates/benitoite/testdata/lexical/fullwidth_space.bnt) | `check`／終了 2／E0103／01-01 Source files and character set、01-01 Whitespace | 16 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/lexical/int_literals_ok.bnt](../../../../../crates/benitoite/testdata/lexical/int_literals_ok.bnt) | `run`／終了 0／01-01 Integer literals | 20 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/lexical/int_malformed.bnt](../../../../../crates/benitoite/testdata/lexical/int_malformed.bnt) | `check`／終了 2／E0115／01-01 Token kinds、01-01 Integer literals、01-01 Characters immediately following numeric literals | 21 | `.bnt` +3/−3、`.diag.json` +7/−7 |
| [crates/benitoite/testdata/lexical/interpolation_reserved.bnt](../../../../../crates/benitoite/testdata/lexical/interpolation_reserved.bnt) | `check`／終了 0／01-01 String literals | 9 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/lexical/invalid_utf8.bnt](../../../../../crates/benitoite/testdata/lexical/invalid_utf8.bnt) | `check`／終了 2／E0102／01-01 Source files and character set | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/lexical/lone_cr.bnt](../../../../../crates/benitoite/testdata/lexical/lone_cr.bnt) | `check`／終了 2／E0107／01-01 Line breaks | 6 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/lexical/multi_char.bnt](../../../../../crates/benitoite/testdata/lexical/multi_char.bnt) | `check`／終了 2／E0113／01-01 Character literals | 7 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/lexical/nbsp_outside.bnt](../../../../../crates/benitoite/testdata/lexical/nbsp_outside.bnt) | `check`／終了 2／E0103／01-01 Source files and character set | 6 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/lexical/permissions_is_ident.bnt](../../../../../crates/benitoite/testdata/lexical/permissions_is_ident.bnt) | `run`／終了 0／01-01 Keywords、01-01 Identifiers | 13 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/lexical/refinement-bar-outside.bnt](../../../../../crates/benitoite/testdata/lexical/refinement-bar-outside.bnt) | `check`／終了 2／E0105／01-01 Operators and delimiters | 8 | `.bnt` +5/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/lexical/reserved_loop.bnt](../../../../../crates/benitoite/testdata/lexical/reserved_loop.bnt) | `check`／終了 2／E0216／01-01 Keywords | 11 | `.bnt` +1/−1、`.diag.json` +3/−3 |
| [crates/benitoite/testdata/lexical/reserved_other.bnt](../../../../../crates/benitoite/testdata/lexical/reserved_other.bnt) | `check`／終了 2／E0216／01-01 Keywords | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/lexical/reserved_return.bnt](../../../../../crates/benitoite/testdata/lexical/reserved_return.bnt) | `check`／終了 2／E0216／01-01 Keywords | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/lexical/semicolon.bnt](../../../../../crates/benitoite/testdata/lexical/semicolon.bnt) | `check`／終了 2／E0106／01-01 Operators and delimiters、01-01 Line breaks as separators | 9 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/lexical/todo194-control-escape.bnt](../../../../../crates/benitoite/testdata/lexical/todo194-control-escape.bnt) | `check`／終了 2／E0114／01-01 String literals | 16 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/lexical/unknown_symbol.bnt](../../../../../crates/benitoite/testdata/lexical/unknown_symbol.bnt) | `check`／終了 2／E0105, E0211／01-01 Operators and delimiters | 11 | `.bnt` +1/−1、`.diag.json` +3/−3 |
| [crates/benitoite/testdata/lexical/unterminated_char.bnt](../../../../../crates/benitoite/testdata/lexical/unterminated_char.bnt) | `check`／終了 2／E0109／01-01 Character literals | 7 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/lexical/unterminated_string.bnt](../../../../../crates/benitoite/testdata/lexical/unterminated_string.bnt) | `check`／終了 2／E0105, E0108／01-01 String literals | 9 | `.bnt` +1/−1、`.diag.json` +2/−2 |

### method-proof-steps（5 件）

実装メソッドの証明上限・禁止位置。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/tests/fixtures/method-proof-steps/method-proof-steps-duplicate.bnt](../../../../../crates/benitoite/tests/fixtures/method-proof-steps/method-proof-steps-duplicate.bnt) | `check`／終了 2／E0803 | 16 | `.bnt` +13/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/tests/fixtures/method-proof-steps/method-proof-steps-owned.bnt](../../../../../crates/benitoite/tests/fixtures/method-proof-steps/method-proof-steps-owned.bnt) | `check`／終了 0 | 21 | `.bnt` +19/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/tests/fixtures/method-proof-steps/method-proof-steps-project/main.bnt](../../../../../crates/benitoite/tests/fixtures/method-proof-steps/method-proof-steps-project/main.bnt) | `check`／終了 0 | 45 | `.exit` +1/−0、`.mode` +1/−0、`/dep/Lib.bnt` +13/−0、`/dep/package.bnt` +6/−0、`/main.bnt` +18/−0、`/package.bnt` +6/−0 |
| [crates/benitoite/tests/fixtures/method-proof-steps/method-proof-steps-zero.bnt](../../../../../crates/benitoite/tests/fixtures/method-proof-steps/method-proof-steps-zero.bnt) | `check`／終了 2／E0201 | 15 | `.bnt` +12/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/tests/fixtures/method-proof-steps/trait-proof-steps.bnt](../../../../../crates/benitoite/tests/fixtures/method-proof-steps/trait-proof-steps.bnt) | `check`／終了 2／E0802 | 15 | `.bnt` +12/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |

### modules（19 件）

モジュールの読込み・探索。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/modules/c11-collision/main.bnt](../../../../../crates/benitoite/testdata/modules/c11-collision/main.bnt) | `check`／終了 2／E0323／01-03 Modules and imports (first release) | 9 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/modules/c11-cycle/main.bnt](../../../../../crates/benitoite/testdata/modules/c11-cycle/main.bnt) | `check`／終了 2／E0322／01-03 Cyclic imports (first release) | 10 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/modules/c11-declaration-collision/main.bnt](../../../../../crates/benitoite/testdata/modules/c11-declaration-collision/main.bnt) | `check`／終了 2／E0305／01-03 Modules and imports (first release) | 11 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/modules/c11-directory-public/main.bnt](../../../../../crates/benitoite/testdata/modules/c11-directory-public/main.bnt) | `run`／終了 0／01-03 Modules and imports (first release)、01-03 Visibility (first release)、01-03 Starting module (first release)、01-02 Records (first release)、01-05 Records (first release)、01-01 Shebang lines (first release) | 32 | `/main.bnt` +6/−6 |
| [crates/benitoite/testdata/modules/c11-duplicate/main.bnt](../../../../../crates/benitoite/testdata/modules/c11-duplicate/main.bnt) | `check`／終了 2／E0324／01-03 Modules and imports (first release) | 9 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/modules/c11-missing/main.bnt](../../../../../crates/benitoite/testdata/modules/c11-missing/main.bnt) | `check`／終了 2／E0318／01-03 Modules and imports (first release) | 16 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/modules/c11-no-main](../../../../../crates/benitoite/testdata/modules/c11-no-main) | `run`／終了 2 | 5 | `/Other.bnt` +1/−1 |
| [crates/benitoite/testdata/modules/c11-not-reexported/main.bnt](../../../../../crates/benitoite/testdata/modules/c11-not-reexported/main.bnt) | `check`／終了 2／E0303／01-03 Modules and imports (first release) | 11 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/modules/c11-orphan/main.bnt](../../../../../crates/benitoite/testdata/modules/c11-orphan/main.bnt) | `check`／終了 2／E0701／01-06 Type classes (first release) | 18 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/modules/c11-private/main.bnt](../../../../../crates/benitoite/testdata/modules/c11-private/main.bnt) | `check`／終了 2／E0330／01-03 Visibility (first release) | 10 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/modules/c11-public-contract.bnt](../../../../../crates/benitoite/testdata/modules/c11-public-contract.bnt) | `check`／終了 2／E0329／01-03 Visibility (first release) | 13 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/modules/effect_alias_references.bnt](../../../../../crates/benitoite/testdata/modules/effect_alias_references.bnt) | `check`／終了 2／E0339／01-03 Modules and imports (first release) | 24 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/modules/f05_imports/main.bnt](../../../../../crates/benitoite/testdata/modules/f05_imports/main.bnt) | `check`／終了 0／01-03 Modules and imports (first release)、01-03 Standard library namespace and prelude (first release) | 22 | `/Lib/Geometry/Shape.bnt` +2/−2、`/Lib/Text.bnt` +2/−2、`/main.bnt` +2/−2 |
| [crates/benitoite/testdata/modules/f18_implicit_shebang.bnt](../../../../../crates/benitoite/testdata/modules/f18_implicit_shebang.bnt) | `run`／終了 0／01-01 Shebang lines (first release) | 9 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/modules/f20-similar-import.bnt](../../../../../crates/benitoite/testdata/modules/f20-similar-import.bnt) | `check`／終了 2／E0321／01-03 Modules and imports (first release) | 10 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/modules/f20-standard-import.bnt](../../../../../crates/benitoite/testdata/modules/f20-standard-import.bnt) | `check`／終了 2／E0321／01-03 Modules and imports (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/modules/f20-unofficial-import.bnt](../../../../../crates/benitoite/testdata/modules/f20-unofficial-import.bnt) | `check`／終了 2／E0321／01-03 Modules and imports (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/modules/import_last_segment.bnt](../../../../../crates/benitoite/testdata/modules/import_last_segment.bnt) | `check`／終了 2／E0321／01-03 Modules and imports (first release) | 20 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/modules/todo177-effect-module-alias.bnt](../../../../../crates/benitoite/testdata/modules/todo177-effect-module-alias.bnt) | `check`／終了 2／E0339／01-03 Modules and imports (first release) | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |

### names（51 件）

名前解決・束縛。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/names/alias_member.bnt](../../../../../crates/benitoite/testdata/names/alias_member.bnt) | `check`／終了 2／E0303／01-03 Resolution of qualified names | 19 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/aliased_string_length.bnt](../../../../../crates/benitoite/testdata/names/aliased_string_length.bnt) | `check`／終了 2／E0303／01-03 Resolution of qualified names | 18 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/available_members.bnt](../../../../../crates/benitoite/testdata/names/available_members.bnt) | `check`／終了 2／E0303／01-03 Resolution of qualified names | 16 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/c11-bind-visible.bnt](../../../../../crates/benitoite/testdata/names/c11-bind-visible.bnt) | `check`／終了 2／E0334／01-03 Shadowing | 25 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/c11-lambda-hides.bnt](../../../../../crates/benitoite/testdata/names/c11-lambda-hides.bnt) | `check`／終了 2／E0338／01-03 Shadowing | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/c11-legacy-io.bnt](../../../../../crates/benitoite/testdata/names/c11-legacy-io.bnt) | `check`／終了 2／E0333／01-07 Built-in effects | 6 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/c11-missing-import.bnt](../../../../../crates/benitoite/testdata/names/c11-missing-import.bnt) | `check`／終了 2／E0332／01-03 Standard library namespace and prelude (first release) | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/c11-mixed-pattern.bnt](../../../../../crates/benitoite/testdata/names/c11-mixed-pattern.bnt) | `check`／終了 2／E0336／01-03 Shadowing | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/c11-shadow-empty.bnt](../../../../../crates/benitoite/testdata/names/c11-shadow-empty.bnt) | `check`／終了 2／E0337／01-03 Shadowing | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/c11-shadow-new.bnt](../../../../../crates/benitoite/testdata/names/c11-shadow-new.bnt) | `check`／終了 2／E0335／01-03 Shadowing | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/decl_order.bnt](../../../../../crates/benitoite/testdata/names/decl_order.bnt) | `run`／終了 0／01-03 Top-level namespace、01-03 Scope of type parameters and effect variables | 29 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/names/duplicate_ctor.bnt](../../../../../crates/benitoite/testdata/names/duplicate_ctor.bnt) | `check`／終了 2／E0309／01-03 Top-level namespace | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/duplicate_fn.bnt](../../../../../crates/benitoite/testdata/names/duplicate_fn.bnt) | `check`／終了 2／E0306／01-03 Top-level namespace | 13 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/duplicate_param.bnt](../../../../../crates/benitoite/testdata/names/duplicate_param.bnt) | `check`／終了 2／E0310／01-03 Scope of local bindings | 13 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/names/duplicate_pattern_var.bnt](../../../../../crates/benitoite/testdata/names/duplicate_pattern_var.bnt) | `check`／終了 2／E0311／01-03 Scope of local bindings | 13 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/duplicate_type.bnt](../../../../../crates/benitoite/testdata/names/duplicate_type.bnt) | `check`／終了 2／E0305／01-03 Top-level namespace | 22 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/duplicate_type_param.bnt](../../../../../crates/benitoite/testdata/names/duplicate_type_param.bnt) | `check`／終了 2／E0312／01-03 Scope of type parameters and effect variables | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/effect_as_type.bnt](../../../../../crates/benitoite/testdata/names/effect_as_type.bnt) | `check`／終了 2／E0314／01-03 Scope of type parameters and effect variables、01-03 Resolution of unqualified names | 14 | `.bnt` +2/−2、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/names/f06_normalize.bnt](../../../../../crates/benitoite/testdata/names/f06_normalize.bnt) | `check`／終了 0／01-03 Shadowing | 13 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/names/f06_pattern_alternatives.bnt](../../../../../crates/benitoite/testdata/names/f06_pattern_alternatives.bnt) | `check`／終了 0／01-05 Pattern extensions (first release) | 13 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/names/f06_prelude_shadow.bnt](../../../../../crates/benitoite/testdata/names/f06_prelude_shadow.bnt) | `check`／終了 0／01-03 Standard library namespace and prelude (first release) | 16 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/names/f06_public_import/main.bnt](../../../../../crates/benitoite/testdata/names/f06_public_import/main.bnt) | `check`／終了 0／01-03 Visibility (first release)、01-03 Modules and imports (first release) | 13 | `/Lib/Text.bnt` +1/−1、`/main.bnt` +2/−2 |
| [crates/benitoite/testdata/names/f06_shadow_scope.bnt](../../../../../crates/benitoite/testdata/names/f06_shadow_scope.bnt) | `check`／終了 0／01-03 Shadowing、01-03 Scope of local bindings | 12 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/names/helper_name_clash.bnt](../../../../../crates/benitoite/testdata/names/helper_name_clash.bnt) | `run`／終了 0／01-03 Resolution of unqualified names、01-03 Top-level namespace | 16 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/names/k1-opaque/main.bnt](../../../../../crates/benitoite/testdata/names/k1-opaque/main.bnt) | `check`／終了 2／E0340／01-03 Visibility (first release) | 12 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/names/option_unwrap.bnt](../../../../../crates/benitoite/testdata/names/option_unwrap.bnt) | `check`／終了 2／E0303／01-03 Resolution of qualified names | 10 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/names/prelude_only_hidden.bnt](../../../../../crates/benitoite/testdata/names/prelude_only_hidden.bnt) | `check`／終了 2／E0330／01-03 Resolution of qualified names | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/prelude_shadowed_member.bnt](../../../../../crates/benitoite/testdata/names/prelude_shadowed_member.bnt) | `check`／終了 2／E0303／01-03 Standard library namespace and prelude (first release) | 29 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/qualified_missing_import.bnt](../../../../../crates/benitoite/testdata/names/qualified_missing_import.bnt) | `check`／終了 2／E0303／01-03 Resolution of qualified names | 22 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/qualified_some.bnt](../../../../../crates/benitoite/testdata/names/qualified_some.bnt) | `check`／終了 2／E0331／01-03 Resolution of unqualified names | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/record-construction.bnt](../../../../../crates/benitoite/testdata/names/record-construction.bnt) | `check`／終了 2／E0303, E0304／01-05 Records (first release) | 30 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/names/refinement-alias-value-parameter-dependency-rejected.bnt](../../../../../crates/benitoite/testdata/names/refinement-alias-value-parameter-dependency-rejected.bnt) | `check`／終了 2／E0346 | 8 | `.bnt` +5/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/names/refinement-annotation-invisible-name.bnt](../../../../../crates/benitoite/testdata/names/refinement-annotation-invisible-name.bnt) | `check`／終了 2／E0301 | 11 | `.bnt` +8/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/names/refinement-det-l06-later-parameter.bnt](../../../../../crates/benitoite/testdata/names/refinement-det-l06-later-parameter.bnt) | `check`／終了 2／E0342 | 10 | `.bnt` +7/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/names/refinement-r1-binder-reuses-parameter.bnt](../../../../../crates/benitoite/testdata/names/refinement-r1-binder-reuses-parameter.bnt) | `check`／終了 2／E0341 | 10 | `.bnt` +7/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/names/refinement-r10-later-field-rejected.bnt](../../../../../crates/benitoite/testdata/names/refinement-r10-later-field-rejected.bnt) | `check`／終了 2／E0343 | 11 | `.bnt` +8/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/names/refinement-r5-range-parameter-on-data-rejected.bnt](../../../../../crates/benitoite/testdata/names/refinement-r5-range-parameter-on-data-rejected.bnt) | `check`／終了 2／E0345 | 10 | `.bnt` +7/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/names/refinement-r9a-tester-name-collision.bnt](../../../../../crates/benitoite/testdata/names/refinement-r9a-tester-name-collision.bnt) | `check`／終了 2／E0306 | 15 | `.bnt` +12/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/names/renamed_member.bnt](../../../../../crates/benitoite/testdata/names/renamed_member.bnt) | `check`／終了 2／E0303／01-03 Resolution of qualified names | 19 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/renamed_module.bnt](../../../../../crates/benitoite/testdata/names/renamed_module.bnt) | `check`／終了 2／E0302／01-03 Resolution of qualified names | 19 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/shadowing.bnt](../../../../../crates/benitoite/testdata/names/shadowing.bnt) | `run`／終了 0／01-03 Shadowing、01-03 Scope of local bindings | 18 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/names/string_length.bnt](../../../../../crates/benitoite/testdata/names/string_length.bnt) | `check`／終了 2／E0303／01-03 Resolution of qualified names | 12 | `.bnt` +1/−1、`.diag.json` +3/−3 |
| [crates/benitoite/testdata/names/type_named_prelude.bnt](../../../../../crates/benitoite/testdata/names/type_named_prelude.bnt) | `check`／終了 0／01-03 Top-level namespace | 19 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/names/type_named_some.bnt](../../../../../crates/benitoite/testdata/names/type_named_some.bnt) | `check`／終了 0／01-03 Top-level namespace | 11 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/names/type_param_toplevel.bnt](../../../../../crates/benitoite/testdata/names/type_param_toplevel.bnt) | `check`／終了 2／E0313／01-03 Scope of type parameters and effect variables | 14 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/names/unknown_member.bnt](../../../../../crates/benitoite/testdata/names/unknown_member.bnt) | `check`／終了 2／E0303／01-03 Resolution of qualified names | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/unknown_module.bnt](../../../../../crates/benitoite/testdata/names/unknown_module.bnt) | `check`／終了 2／E0302／01-03 Resolution of qualified names | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/unknown_name.bnt](../../../../../crates/benitoite/testdata/names/unknown_name.bnt) | `check`／終了 2／E0301／01-03 Kinds of names、01-03 Resolution of unqualified names | 21 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/names/uses_not_effect_first.bnt](../../../../../crates/benitoite/testdata/names/uses_not_effect_first.bnt) | `check`／終了 2／E0315／01-03 Resolution of unqualified names | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/uses_not_effect_later.bnt](../../../../../crates/benitoite/testdata/names/uses_not_effect_later.bnt) | `check`／終了 2／E0316／01-03 Resolution of unqualified names | 9 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/names/wrong_kind.bnt](../../../../../crates/benitoite/testdata/names/wrong_kind.bnt) | `check`／終了 2／E0304, E0331／01-03 Top-level namespace、01-03 Resolution of unqualified names | 15 | `.bnt` +2/−2、`.diag.json` +2/−2 |

### network（10 件）

通信の結果や境界。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/network/address-in-use.bnt](../../../../../crates/benitoite/testdata/network/address-in-use.bnt) | `run`／終了 0／01-09 Kinds of network failures (first release) | 26 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/network/redirect.bnt](../../../../../crates/benitoite/testdata/network/redirect.bnt) | `run`／終了 0／01-11 Task groups、01-11 Task switching | 31 | `.bnt` +3/−3 |
| [crates/benitoite/testdata/network/respond-twice.bnt](../../../../../crates/benitoite/testdata/network/respond-twice.bnt) | `run`／終了 1／R0801／01-08 Stopping on runtime errors、01-11 Failure and shutdown | 22 | `.bnt` +3/−3、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/network/routes-and-post.bnt](../../../../../crates/benitoite/testdata/network/routes-and-post.bnt) | `run`／終了 0／01-11 Task groups、01-11 Task switching | 79 | `.bnt` +3/−3 |
| [crates/benitoite/testdata/network/status-above-range.bnt](../../../../../crates/benitoite/testdata/network/status-above-range.bnt) | `run`／終了 1／R0701／01-08 Stopping on runtime errors、01-11 Failure and shutdown | 21 | `.bnt` +3/−3、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/network/status-below-range.bnt](../../../../../crates/benitoite/testdata/network/status-below-range.bnt) | `run`／終了 1／R0701／01-08 Stopping on runtime errors、01-11 Failure and shutdown | 21 | `.bnt` +3/−3、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/network/status-informational.bnt](../../../../../crates/benitoite/testdata/network/status-informational.bnt) | `run`／終了 1／R0701／01-08 Stopping on runtime errors、01-11 Failure and shutdown | 21 | `.bnt` +3/−3、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/network/todo194-json-parse-server.bnt](../../../../../crates/benitoite/testdata/network/todo194-json-parse-server.bnt) | `run`／終了 0／01-11 Task groups | 61 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/network/todo198-cancelled-accept-reregisters.bnt](../../../../../crates/benitoite/testdata/network/todo198-cancelled-accept-reregisters.bnt) | `run`／終了 0／01-11 Cancellation | 40 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/network/unanswered-exchange.bnt](../../../../../crates/benitoite/testdata/network/unanswered-exchange.bnt) | `run`／終了 0／01-10 Release timing and order | 22 | `.bnt` +2/−2 |

### packages（44 件）

パッケージ・依存・入口。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/packages/alias-only/main.bnt](../../../../../crates/benitoite/testdata/packages/alias-only/main.bnt) | `check`／終了 2／E0318／01-03 Importing dependency packages | 28 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/config-declaration/main.bnt](../../../../../crates/benitoite/testdata/packages/config-declaration/main.bnt) | `check`／終了 2／E0912／01-02 File header、01-03 Dependency declarations and `package.bnt` | 13 | `.diag.json` +1/−1、`/main.bnt` +2/−2 |
| [crates/benitoite/testdata/packages/config-textkit/main.bnt](../../../../../crates/benitoite/testdata/packages/config-textkit/main.bnt) | `run`／終了 0／01-03 Importing dependency packages | 29 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/copied-textkit/main.bnt](../../../../../crates/benitoite/testdata/packages/copied-textkit/main.bnt) | `run`／終了 0／01-03 Importing dependency packages | 29 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/d8-extensible-run/main.bnt](../../../../../crates/benitoite/testdata/packages/d8-extensible-run/main.bnt) | `run`／終了 0／01-05 Extensible types | 86 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/dependency-collision/main.bnt](../../../../../crates/benitoite/testdata/packages/dependency-collision/main.bnt) | `check`／終了 2／E0918／01-03 Importing dependency packages | 42 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/dependency-config-declaration/main.bnt](../../../../../crates/benitoite/testdata/packages/dependency-config-declaration/main.bnt) | `check`／終了 2／E0912／01-03 Importing dependency packages | 17 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/dependency-missing/main.bnt](../../../../../crates/benitoite/testdata/packages/dependency-missing/main.bnt) | `check`／終了 2／E0916／01-03 Importing dependency packages | 11 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/dependency-no-block/main.bnt](../../../../../crates/benitoite/testdata/packages/dependency-no-block/main.bnt) | `check`／終了 2／E0917／01-03 Importing dependency packages | 11 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/dependency-no-config/main.bnt](../../../../../crates/benitoite/testdata/packages/dependency-no-config/main.bnt) | `check`／終了 2／E0917／01-03 Importing dependency packages | 24 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/dependency-root-import/main.bnt](../../../../../crates/benitoite/testdata/packages/dependency-root-import/main.bnt) | `check`／終了 2／E0921／01-03 Importing dependency packages | 31 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/dependency-root-overlap/main.bnt](../../../../../crates/benitoite/testdata/packages/dependency-root-overlap/main.bnt) | `check`／終了 2／E0922／01-03 Importing dependency packages | 23 | `.diag.json` +2/−2、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/dependency-settings/main.bnt](../../../../../crates/benitoite/testdata/packages/dependency-settings/main.bnt) | `check`／終了 2／E0907, E0914, E0915／01-03 Importing dependency packages | 29 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/distinct-modules/main.bnt](../../../../../crates/benitoite/testdata/packages/distinct-modules/main.bnt) | `run`／終了 0／01-03 Importing dependency packages | 35 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/fuzzy-run/main.bnt](../../../../../crates/benitoite/testdata/packages/fuzzy-run/main.bnt) | `run`／終了 0／01-02 External function declarations | 22 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/hash-match/main.bnt](../../../../../crates/benitoite/testdata/packages/hash-match/main.bnt) | `run`／終了 0／01-03 Dependency declarations and `package.bnt` | 21 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/hash-mismatch/main.bnt](../../../../../crates/benitoite/testdata/packages/hash-mismatch/main.bnt) | `check`／終了 2／E0919／01-03 Dependency declarations and `package.bnt` | 12 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/header/main.bnt](../../../../../crates/benitoite/testdata/packages/header/main.bnt) | `check`／終了 0／01-02 File header、01-03 Dependency declarations and `package.bnt` | 15 | `/main.bnt` +2/−2 |
| [crates/benitoite/testdata/packages/header-overlap/main.bnt](../../../../../crates/benitoite/testdata/packages/header-overlap/main.bnt) | `check`／終了 2／E0911／01-02 File header、01-03 Dependency declarations and `package.bnt` | 21 | `.diag.json` +2/−2、`/main.bnt` +2/−2 |
| [crates/benitoite/testdata/packages/imported-header/main.bnt](../../../../../crates/benitoite/testdata/packages/imported-header/main.bnt) | `check`／終了 2／E0909, E0910／01-02 File header、01-03 Dependency declarations and `package.bnt` | 21 | `/main.bnt` +2/−2 |
| [crates/benitoite/testdata/packages/json-wasm-same/main.bnt](../../../../../crates/benitoite/testdata/packages/json-wasm-same/main.bnt) | `run`／終了 0／01-02 External function declarations | 312 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/local-textkit/main.bnt](../../../../../crates/benitoite/testdata/packages/local-textkit/main.bnt) | `run`／終了 0／01-03 Importing dependency packages | 36 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/mapped-host-dependency/main.bnt](../../../../../crates/benitoite/testdata/packages/mapped-host-dependency/main.bnt) | `check`／終了 0／W0405／01-07 Closed scope arguments | 45 | `.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0、`.text.stderr` +10/−0、`/deps/hostkit/Hosts.bnt` +20/−0、`/deps/hostkit/package.bnt` +3/−0、`/main.bnt` +9/−0 |
| [crates/benitoite/testdata/packages/newer-config/main.bnt](../../../../../crates/benitoite/testdata/packages/newer-config/main.bnt) | `check`／終了 2／E0907／01-03 Dependency declarations and `package.bnt` | 8 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/newer-language/main.bnt](../../../../../crates/benitoite/testdata/packages/newer-language/main.bnt) | `check`／終了 2／E0907／01-02 File header、01-03 Dependency declarations and `package.bnt` | 9 | `.diag.json` +1/−1、`/main.bnt` +2/−2 |
| [crates/benitoite/testdata/packages/older-language/main.bnt](../../../../../crates/benitoite/testdata/packages/older-language/main.bnt) | `check`／終了 2／E0908／01-03 Dependency declarations and `package.bnt` | 8 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/outside-textkit/main.bnt](../../../../../crates/benitoite/testdata/packages/outside-textkit/main.bnt) | `run`／終了 0／01-03 Importing dependency packages | 12 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/package-as-root/main.bnt](../../../../../crates/benitoite/testdata/packages/package-as-root/main.bnt) | `check`／終了 0／01-02 File header、01-03 Dependency declarations and `package.bnt` | 11 | `/main.bnt` +2/−2 |
| [crates/benitoite/testdata/packages/package-dependencies/main.bnt](../../../../../crates/benitoite/testdata/packages/package-dependencies/main.bnt) | `check`／終了 2／E0915／01-02 File header、01-03 Dependency declarations and `package.bnt` | 18 | `/main.bnt` +2/−2 |
| [crates/benitoite/testdata/packages/package-error/main.bnt](../../../../../crates/benitoite/testdata/packages/package-error/main.bnt) | `check`／終了 2／E0301／01-03 Importing dependency packages | 17 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/package-header/main.bnt](../../../../../crates/benitoite/testdata/packages/package-header/main.bnt) | `check`／終了 2／E0909／01-03 Importing dependency packages | 29 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/package-in-entry/main.bnt](../../../../../crates/benitoite/testdata/packages/package-in-entry/main.bnt) | `check`／終了 2／E0910／01-02 File header、01-03 Dependency declarations and `package.bnt` | 10 | `.diag.json` +1/−1、`/main.bnt` +2/−2 |
| [crates/benitoite/testdata/packages/package-isolation/main.bnt](../../../../../crates/benitoite/testdata/packages/package-isolation/main.bnt) | `check`／終了 2／E0318／01-03 Importing dependency packages | 25 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/package-language-required/main.bnt](../../../../../crates/benitoite/testdata/packages/package-language-required/main.bnt) | `check`／終了 2／E0914／01-02 File header、01-03 Dependency declarations and `package.bnt` | 10 | `/main.bnt` +2/−2 |
| [crates/benitoite/testdata/packages/package-private-name/main.bnt](../../../../../crates/benitoite/testdata/packages/package-private-name/main.bnt) | `check`／終了 2／E0330／01-03 Visibility (first release) | 17 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/package-visibility-hidden/main.bnt](../../../../../crates/benitoite/testdata/packages/package-visibility-hidden/main.bnt) | `check`／終了 2／E0330／01-03 Visibility (first release) | 18 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/package-visibility-root/main.bnt](../../../../../crates/benitoite/testdata/packages/package-visibility-root/main.bnt) | `run`／終了 0／01-03 Visibility (first release) | 40 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/package-visibility-run/main.bnt](../../../../../crates/benitoite/testdata/packages/package-visibility-run/main.bnt) | `run`／終了 0／01-03 Visibility (first release) | 24 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/package-warning/main.bnt](../../../../../crates/benitoite/testdata/packages/package-warning/main.bnt) | `check`／終了 0／01-03 Importing dependency packages | 17 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/root-config/main.bnt](../../../../../crates/benitoite/testdata/packages/root-config/main.bnt) | `check`／終了 0／01-02 File header、01-03 Dependency declarations and `package.bnt` | 15 | `/main.bnt` +2/−2 |
| [crates/benitoite/testdata/packages/root-fallback/main.bnt](../../../../../crates/benitoite/testdata/packages/root-fallback/main.bnt) | `run`／終了 0／01-03 Importing dependency packages | 22 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/todo-handler/main.bnt](../../../../../crates/benitoite/testdata/packages/todo-handler/main.bnt) | `test`／終了 0／01-03 Importing dependency packages | 81 | `.stdout` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/wasm-hash-same/main.bnt](../../../../../crates/benitoite/testdata/packages/wasm-hash-same/main.bnt) | `run`／終了 0／01-02 External function declarations | 33 | `/main.bnt` +1/−1 |
| [crates/benitoite/testdata/packages/wasm-regex-same/main.bnt](../../../../../crates/benitoite/testdata/packages/wasm-regex-same/main.bnt) | `run`／終了 0／01-02 External function declarations | 66 | `/main.bnt` +1/−1 |

### patterns（31 件）

パターン・網羅性と到達性。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/patterns/c11-alternative-variables.bnt](../../../../../crates/benitoite/testdata/patterns/c11-alternative-variables.bnt) | `check`／終了 2／E0604／01-05 Pattern extensions (first release) | 13 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/patterns/c11-constant-name.bnt](../../../../../crates/benitoite/testdata/patterns/c11-constant-name.bnt) | `check`／終了 2／E0603／01-05 Patterns | 13 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/patterns/c11-empty-range.bnt](../../../../../crates/benitoite/testdata/patterns/c11-empty-range.bnt) | `check`／終了 2／E0605／01-05 Pattern extensions (first release) | 13 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/patterns/c11-guard-effect.bnt](../../../../../crates/benitoite/testdata/patterns/c11-guard-effect.bnt) | `check`／終了 2／E0504／01-05 Pattern extensions (first release) | 18 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/patterns/c11-refutable-bind.bnt](../../../../../crates/benitoite/testdata/patterns/c11-refutable-bind.bnt) | `check`／終了 2／E0607／01-05 Irrefutable patterns (first release) | 19 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/patterns/c11-spread-bind-run.bnt](../../../../../crates/benitoite/testdata/patterns/c11-spread-bind-run.bnt) | `run`／終了 0／01-05 Pattern extensions (first release)、01-05 Irrefutable patterns (first release)、01-02 Tuples and `bind`/`shadow` patterns (first release)、01-02 List spreading (first release) | 23 | `.bnt` +4/−4 |
| [crates/benitoite/testdata/patterns/d7-stdlib-extensible.bnt](../../../../../crates/benitoite/testdata/patterns/d7-stdlib-extensible.bnt) | `check`／終了 2／E0601, E0607／01-05 Extensible types | 136 | `.bnt` +1/−1、`.diag.json` +6/−6 |
| [crates/benitoite/testdata/patterns/exhaustive_bool_unit.bnt](../../../../../crates/benitoite/testdata/patterns/exhaustive_bool_unit.bnt) | `run`／終了 0／01-05 Exhaustiveness checking、01-04 Boolean、01-04 Unit | 18 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/patterns/f04_commands.bnt](../../../../../crates/benitoite/testdata/patterns/f04_commands.bnt) | `check`／終了 0／01-05 Pattern extensions (first release) | 29 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/patterns/f04_scores.bnt](../../../../../crates/benitoite/testdata/patterns/f04_scores.bnt) | `check`／終了 0／01-05 Pattern extensions (first release) | 16 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/patterns/f10_guarded.bnt](../../../../../crates/benitoite/testdata/patterns/f10_guarded.bnt) | `check`／終了 0／01-05 Unreachable branch checking | 12 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/patterns/f10_irrefutable.bnt](../../../../../crates/benitoite/testdata/patterns/f10_irrefutable.bnt) | `check`／終了 0／01-05 Irrefutable patterns (first release) | 16 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/patterns/f10_list_exhaustive.bnt](../../../../../crates/benitoite/testdata/patterns/f10_list_exhaustive.bnt) | `check`／終了 0／01-05 Exhaustiveness checking | 9 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/patterns/f20-alternative-empty.bnt](../../../../../crates/benitoite/testdata/patterns/f20-alternative-empty.bnt) | `check`／終了 2／E0604／01-05 Pattern extensions (first release) | 20 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/patterns/float_and_list_wild.bnt](../../../../../crates/benitoite/testdata/patterns/float_and_list_wild.bnt) | `run`／終了 0／01-05 Exhaustiveness checking | 23 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/patterns/match_on_error_type.bnt](../../../../../crates/benitoite/testdata/patterns/match_on_error_type.bnt) | `check`／終了 2／E0401, E0601／01-05 Exhaustiveness checking、01-06 Type inference and type annotations | 13 | `.bnt` +2/−2、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/patterns/nested_patterns_run.bnt](../../../../../crates/benitoite/testdata/patterns/nested_patterns_run.bnt) | `run`／終了 0／01-05 Patterns、01-05 Semantics of `match` | 25 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/patterns/nonexhaustive_adt.bnt](../../../../../crates/benitoite/testdata/patterns/nonexhaustive_adt.bnt) | `check`／終了 2／E0601／01-05 Exhaustiveness checking | 18 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/patterns/nonexhaustive_literals.bnt](../../../../../crates/benitoite/testdata/patterns/nonexhaustive_literals.bnt) | `check`／終了 2／E0601／01-05 Exhaustiveness checking | 30 | `.bnt` +1/−1、`.diag.json` +3/−3 |
| [crates/benitoite/testdata/patterns/nonexhaustive_option.bnt](../../../../../crates/benitoite/testdata/patterns/nonexhaustive_option.bnt) | `check`／終了 2／E0601／01-05 Exhaustiveness checking、01-05 Types defined by the prelude | 15 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/patterns/p1-character-domain.bnt](../../../../../crates/benitoite/testdata/patterns/p1-character-domain.bnt) | `run`／終了 0／01-05 Exhaustiveness checking | 119 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/patterns/p1-character-missing.bnt](../../../../../crates/benitoite/testdata/patterns/p1-character-missing.bnt) | `check`／終了 2／E0601／01-05 Exhaustiveness checking | 12 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/patterns/pattern_arity.bnt](../../../../../crates/benitoite/testdata/patterns/pattern_arity.bnt) | `check`／終了 2／E0412／01-05 Patterns | 17 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/patterns/refined_initial_domain_run.bnt](../../../../../crates/benitoite/testdata/patterns/refined_initial_domain_run.bnt) | `run`／終了 0／01-05 Exhaustiveness checking | 55 | `.bnt` +50/−0、`.exit` +1/−0、`.mode` +1/−0、`.stdout` +3/−0 |
| [crates/benitoite/testdata/patterns/t1-integer-domain.bnt](../../../../../crates/benitoite/testdata/patterns/t1-integer-domain.bnt) | `run`／終了 0／01-05 Exhaustiveness checking | 43 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/patterns/todo178-guarded-alternative-duplicate.bnt](../../../../../crates/benitoite/testdata/patterns/todo178-guarded-alternative-duplicate.bnt) | `check`／終了 2／E0608／01-05 Unreachable branch checking | 15 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/patterns/todo195-coverage-budget.bnt](../../../../../crates/benitoite/testdata/patterns/todo195-coverage-budget.bnt) | `check`／終了 2／E0609／01-05 Exhaustiveness checking | 257 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/patterns/todo195-decision-tree-budget.bnt](../../../../../crates/benitoite/testdata/patterns/todo195-decision-tree-budget.bnt) | `run`／終了 0／01-05 Patterns | 50 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/patterns/uninhabited_not_unreachable.bnt](../../../../../crates/benitoite/testdata/patterns/uninhabited_not_unreachable.bnt) | `run`／終了 0／01-05 Unreachable branch checking | 19 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/patterns/unreachable_after_wild.bnt](../../../../../crates/benitoite/testdata/patterns/unreachable_after_wild.bnt) | `check`／終了 2／E0602／01-05 Unreachable branch checking | 11 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/patterns/unreachable_covering_many.bnt](../../../../../crates/benitoite/testdata/patterns/unreachable_covering_many.bnt) | `check`／終了 2／E0602／01-05 Unreachable branch checking | 16 | `.bnt` +1/−1、`.diag.json` +1/−1 |

### runner（6 件）

テスト用 CLI の結果。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/runner/check-error.bnt](../../../../../crates/benitoite/testdata/runner/check-error.bnt) | `check`／終了 2／E0401／01-06 Type inference and type annotations | 21 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/runner/check-ok.bnt](../../../../../crates/benitoite/testdata/runner/check-ok.bnt) | `check`／終了 0／01-02 Programs and declarations | 6 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/runner/modules_basic/main.bnt](../../../../../crates/benitoite/testdata/runner/modules_basic/main.bnt) | `run`／終了 0／W0301／01-03 Modules and imports (first release) | 15 | `.diag.json` +1/−1、`/main.bnt` +1/−1 |
| [crates/benitoite/testdata/runner/run-args-files.bnt](../../../../../crates/benitoite/testdata/runner/run-args-files.bnt) | `run`／終了 0／01-07 Built-in functions that perform IO | 20 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/runner/run-error.bnt](../../../../../crates/benitoite/testdata/runner/run-error.bnt) | `run`／終了 1／01-09 Representing failures | 11 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/runner/run-stopped.bnt](../../../../../crates/benitoite/testdata/runner/run-stopped.bnt) | `run`／終了 1／R0101, W0401／01-08 Stopping on runtime errors | 10 | `.bnt` +1/−1、`.diag.json` +2/−2 |

### stdlib（8 件）

標準ライブラリの値・診断。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/stdlib/bytes_l03_contracts.bnt](../../../../../crates/benitoite/testdata/stdlib/bytes_l03_contracts.bnt) | `run`／終了 0／01-06 Equality types、01-06 Key types (first release) | 30 | `.bnt` +3/−3 |
| [crates/benitoite/testdata/stdlib/bytes_l03_no_show.bnt](../../../../../crates/benitoite/testdata/stdlib/bytes_l03_no_show.bnt) | `check`／終了 2／E0705／01-06 Standard type classes (first release) | 10 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/stdlib/l40-collections.bnt](../../../../../crates/benitoite/testdata/stdlib/l40-collections.bnt) | `run`／終了 0／01-06 Standard type classes (first release) | 69 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/stdlib/l40-csv-invalid-delimiter.bnt](../../../../../crates/benitoite/testdata/stdlib/l40-csv-invalid-delimiter.bnt) | `run`／終了 1／R0701／01-08 Stopping on runtime errors | 12 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/stdlib/l40-import-bytes.bnt](../../../../../crates/benitoite/testdata/stdlib/l40-import-bytes.bnt) | `check`／終了 2／E0321／01-03 Standard library namespace and prelude (first release) | 11 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/stdlib/l40-import-json.bnt](../../../../../crates/benitoite/testdata/stdlib/l40-import-json.bnt) | `check`／終了 2／E0321／01-03 Standard library namespace and prelude (first release) | 11 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/stdlib/l40-path-invalid-extension.bnt](../../../../../crates/benitoite/testdata/stdlib/l40-path-invalid-extension.bnt) | `run`／終了 1／R0701／01-08 Stopping on runtime errors | 12 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/stdlib/l40-time-invalid-offset.bnt](../../../../../crates/benitoite/testdata/stdlib/l40-time-invalid-offset.bnt) | `run`／終了 1／R0701／01-08 Stopping on runtime errors | 12 | `.bnt` +1/−1、`.diag.json` +1/−1 |

### syntax（118 件）

構文の受理・診断。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/syntax/brace_next_line.bnt](../../../../../crates/benitoite/testdata/syntax/brace_next_line.bnt) | `check`／終了 2／E0212／01-02 Blocks and statements | 9 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/syntax/c11-alias-bar.bnt](../../../../../crates/benitoite/testdata/syntax/c11-alias-bar.bnt) | `check`／終了 2／E0237／01-02 Type aliases (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-alias-elm.bnt](../../../../../crates/benitoite/testdata/syntax/c11-alias-elm.bnt) | `check`／終了 2／E0248／01-02 Type aliases (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-alias-kotlin.bnt](../../../../../crates/benitoite/testdata/syntax/c11-alias-kotlin.bnt) | `check`／終了 2／E0248／01-02 Type aliases (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-alternatives-bar.bnt](../../../../../crates/benitoite/testdata/syntax/c11-alternatives-bar.bnt) | `check`／終了 2／E0236／01-02 Pattern extensions (first release) | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-attribute-fsharp.bnt](../../../../../crates/benitoite/testdata/syntax/c11-attribute-fsharp.bnt) | `check`／終了 2／E0247／01-02 Attributes (first release) | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-attribute-interpolation.bnt](../../../../../crates/benitoite/testdata/syntax/c11-attribute-interpolation.bnt) | `check`／終了 2／E0220／01-02 Attributes (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-attribute-repeat.bnt](../../../../../crates/benitoite/testdata/syntax/c11-attribute-repeat.bnt) | `check`／終了 2／E0803／01-02 Attributes (first release) | 11 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-attribute-rust.bnt](../../../../../crates/benitoite/testdata/syntax/c11-attribute-rust.bnt) | `check`／終了 2／E0247／01-02 Attributes (first release) | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-attribute-unknown.bnt](../../../../../crates/benitoite/testdata/syntax/c11-attribute-unknown.bnt) | `check`／終了 2／E0801／01-02 Attributes (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-attribute-upper.bnt](../../../../../crates/benitoite/testdata/syntax/c11-attribute-upper.bnt) | `check`／終了 2／E0247／01-02 Attributes (first release) | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-braces.bnt](../../../../../crates/benitoite/testdata/syntax/c11-braces.bnt) | `check`／終了 2／E0212／01-02 Blocks and statements | 7 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/syntax/c11-break.bnt](../../../../../crates/benitoite/testdata/syntax/c11-break.bnt) | `check`／終了 2／E0240／01-02 Pattern matching | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-builtin-supertrait.bnt](../../../../../crates/benitoite/testdata/syntax/c11-builtin-supertrait.bnt) | `check`／終了 2／E0223／01-02 Type classes (first release) | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-case-of.bnt](../../../../../crates/benitoite/testdata/syntax/c11-case-of.bnt) | `check`／終了 2／E0231／01-02 Pattern matching | 9 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-constraint-ordered.bnt](../../../../../crates/benitoite/testdata/syntax/c11-constraint-ordered.bnt) | `check`／終了 2／E0222／01-02 Type classes (first release) | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-data-type.bnt](../../../../../crates/benitoite/testdata/syntax/c11-data-type.bnt) | `check`／終了 2／E0233／01-02 Type aliases (first release) | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-default.bnt](../../../../../crates/benitoite/testdata/syntax/c11-default.bnt) | `check`／終了 2／E0239／01-02 Pattern matching | 9 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-deprecated-empty.bnt](../../../../../crates/benitoite/testdata/syntax/c11-deprecated-empty.bnt) | `check`／終了 2／E0804／01-02 Attributes (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-docs-attribute.bnt](../../../../../crates/benitoite/testdata/syntax/c11-docs-attribute.bnt) | `check`／終了 2／E0249／01-02 Documentation comments (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-docs-foreign.bnt](../../../../../crates/benitoite/testdata/syntax/c11-docs-foreign.bnt) | `check`／終了 2／E0249／01-02 Documentation comments (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-docs-haskell.bnt](../../../../../crates/benitoite/testdata/syntax/c11-docs-haskell.bnt) | `check`／終了 2／E0249／01-02 Documentation comments (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-docs-module-position.bnt](../../../../../crates/benitoite/testdata/syntax/c11-docs-module-position.bnt) | `check`／終了 2／E0229／01-02 Documentation comments (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-docs-ocaml.bnt](../../../../../crates/benitoite/testdata/syntax/c11-docs-ocaml.bnt) | `check`／終了 2／E0249／01-02 Documentation comments (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-docs-unattached.bnt](../../../../../crates/benitoite/testdata/syntax/c11-docs-unattached.bnt) | `check`／終了 2／E0228／01-02 Documentation comments (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-end-kind.bnt](../../../../../crates/benitoite/testdata/syntax/c11-end-kind.bnt) | `check`／終了 2／E0213／01-02 Blocks and statements | 6 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-fat-arrow.bnt](../../../../../crates/benitoite/testdata/syntax/c11-fat-arrow.bnt) | `check`／終了 2／E0211／01-02 Pattern matching | 9 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-guard-when.bnt](../../../../../crates/benitoite/testdata/syntax/c11-guard-when.bnt) | `check`／終了 2／E0241／01-02 Pattern extensions (first release) | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-guard-where.bnt](../../../../../crates/benitoite/testdata/syntax/c11-guard-where.bnt) | `check`／終了 2／E0241／01-02 Pattern extensions (first release) | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-implement-no-trait.bnt](../../../../../crates/benitoite/testdata/syntax/c11-implement-no-trait.bnt) | `check`／終了 2／E0245／01-02 Type classes (first release) | 12 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-import-from.bnt](../../../../../crates/benitoite/testdata/syntax/c11-import-from.bnt) | `check`／終了 2／E0244／01-02 Modules and imports (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-import-path.bnt](../../../../../crates/benitoite/testdata/syntax/c11-import-path.bnt) | `check`／終了 2／E0244／01-02 Modules and imports (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-lambda-colon.bnt](../../../../../crates/benitoite/testdata/syntax/c11-lambda-colon.bnt) | `check`／終了 2／E0243／01-02 Lambdas | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-let.bnt](../../../../../crates/benitoite/testdata/syntax/c11-let.bnt) | `check`／終了 2／E0230／01-02 Blocks and statements | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-match-newline.bnt](../../../../../crates/benitoite/testdata/syntax/c11-match-newline.bnt) | `check`／終了 2／E0215／01-02 Pattern matching | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-missing-case.bnt](../../../../../crates/benitoite/testdata/syntax/c11-missing-case.bnt) | `check`／終了 2／E0238／01-02 Pattern matching | 9 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-range-dots.bnt](../../../../../crates/benitoite/testdata/syntax/c11-range-dots.bnt) | `check`／終了 2／E0242／01-02 Pattern extensions (first release) | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-range-exclusive.bnt](../../../../../crates/benitoite/testdata/syntax/c11-range-exclusive.bnt) | `check`／終了 2／E0242／01-02 Pattern extensions (first release) | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-range-inclusive.bnt](../../../../../crates/benitoite/testdata/syntax/c11-range-inclusive.bnt) | `check`／終了 2／E0242／01-02 Pattern extensions (first release) | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-record-pattern-empty.bnt](../../../../../crates/benitoite/testdata/syntax/c11-record-pattern-empty.bnt) | `check`／終了 2／E0225／01-02 Records (first release) | 14 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-record-update-empty.bnt](../../../../../crates/benitoite/testdata/syntax/c11-record-update-empty.bnt) | `check`／終了 2／E0224／01-02 Records (first release) | 14 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-return-colon.bnt](../../../../../crates/benitoite/testdata/syntax/c11-return-colon.bnt) | `check`／終了 2／E0234／01-02 Programs and declarations | 18 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-spread-js.bnt](../../../../../crates/benitoite/testdata/syntax/c11-spread-js.bnt) | `check`／終了 2／E0227／01-02 List spreading (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-spread-python.bnt](../../../../../crates/benitoite/testdata/syntax/c11-spread-python.bnt) | `check`／終了 2／E0227／01-02 List spreading (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-spread-two.bnt](../../../../../crates/benitoite/testdata/syntax/c11-spread-two.bnt) | `check`／終了 2／E0226／01-02 List spreading (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-switch.bnt](../../../../../crates/benitoite/testdata/syntax/c11-switch.bnt) | `check`／終了 2／E0239／01-02 Pattern matching | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-trait-public.bnt](../../../../../crates/benitoite/testdata/syntax/c11-trait-public.bnt) | `check`／終了 2／E0221／01-02 Type classes (first release) | 13 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-try-catch.bnt](../../../../../crates/benitoite/testdata/syntax/c11-try-catch.bnt) | `check`／終了 2／E0235／01-02 Returning `Result.Error` and `Option.None` to the caller (first release) | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-tuple-pair.bnt](../../../../../crates/benitoite/testdata/syntax/c11-tuple-pair.bnt) | `check`／終了 2／E0217／01-02 Tuples and `bind`/`shadow` patterns (first release) | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-tuple-record.bnt](../../../../../crates/benitoite/testdata/syntax/c11-tuple-record.bnt) | `check`／終了 2／E0217／01-02 Tuples and `bind`/`shadow` patterns (first release) | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-tuple-triple.bnt](../../../../../crates/benitoite/testdata/syntax/c11-tuple-triple.bnt) | `check`／終了 2／E0217／01-02 Tuples and `bind`/`shadow` patterns (first release) | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-when-arm.bnt](../../../../../crates/benitoite/testdata/syntax/c11-when-arm.bnt) | `check`／終了 2／E0232／01-02 Pattern matching | 9 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/c11-with-handler.bnt](../../../../../crates/benitoite/testdata/syntax/c11-with-handler.bnt) | `check`／終了 2／E0246／01-02 Effect declarations and handlers (first release) | 9 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/call-type-arguments.bnt](../../../../../crates/benitoite/testdata/syntax/call-type-arguments.bnt) | `check`／終了 2／E0201／01-02 Blocks and statements | 19 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/chained_comparison.bnt](../../../../../crates/benitoite/testdata/syntax/chained_comparison.bnt) | `check`／終了 2／E0202／01-02 Operator precedence and associativity | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/ctor_decl_parens.bnt](../../../../../crates/benitoite/testdata/syntax/ctor_decl_parens.bnt) | `check`／終了 2／E0206／01-02 Grammar | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/dot_after_value.bnt](../../../../../crates/benitoite/testdata/syntax/dot_after_value.bnt) | `check`／終了 2／E0203／01-02 Dot notation | 13 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/else_if_chain.bnt](../../../../../crates/benitoite/testdata/syntax/else_if_chain.bnt) | `run`／終了 0／01-02 Conditionals | 18 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/syntax/example_shapes.bnt](../../../../../crates/benitoite/testdata/syntax/example_shapes.bnt) | `run`／終了 0／01-02 Example、01-02 Pattern matching、01-02 Pipes | 30 | `.bnt` +3/−3 |
| [crates/benitoite/testdata/syntax/f02_bindings.bnt](../../../../../crates/benitoite/testdata/syntax/f02_bindings.bnt) | `check`／終了 0／01-02 Blocks and statements | 12 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/syntax/f02_block_expression.bnt](../../../../../crates/benitoite/testdata/syntax/f02_block_expression.bnt) | `run`／終了 0／01-02 Block expressions | 48 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/syntax/f02_blocks.bnt](../../../../../crates/benitoite/testdata/syntax/f02_blocks.bnt) | `check`／終了 0／01-02 Blocks and statements、01-02 Conditionals、01-02 Lambdas、01-02 Pattern matching | 16 | `.bnt` +4/−4 |
| [crates/benitoite/testdata/syntax/f02_data.bnt](../../../../../crates/benitoite/testdata/syntax/f02_data.bnt) | `check`／終了 0／01-02 Programs and declarations、01-02 Pattern matching | 20 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/syntax/f02_operators.bnt](../../../../../crates/benitoite/testdata/syntax/f02_operators.bnt) | `check`／終了 0／01-02 Operator precedence and associativity、01-01 Line breaks as separators | 13 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/syntax/f02_pipe.bnt](../../../../../crates/benitoite/testdata/syntax/f02_pipe.bnt) | `check`／終了 0／01-02 Pipes、01-02 Placeholders for partial application | 14 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/syntax/f03_constants_aliases.bnt](../../../../../crates/benitoite/testdata/syntax/f03_constants_aliases.bnt) | `check`／終了 0／01-02 Constants (first release)、01-02 Type aliases (first release) | 31 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/syntax/f03_docs_attributes.bnt](../../../../../crates/benitoite/testdata/syntax/f03_docs_attributes.bnt) | `check`／終了 0／01-02 Documentation comments (first release)、01-02 Attributes (first release) | 29 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/syntax/f03_import_console.bnt](../../../../../crates/benitoite/testdata/syntax/f03_import_console.bnt) | `check`／終了 0／01-02 Modules and imports (first release) | 8 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/syntax/f03_records.bnt](../../../../../crates/benitoite/testdata/syntax/f03_records.bnt) | `check`／終了 0／01-02 Records (first release) | 25 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/syntax/f04_interpolation.bnt](../../../../../crates/benitoite/testdata/syntax/f04_interpolation.bnt) | `check`／終了 0／01-02 String interpolation (first release) | 11 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/syntax/f04_lazy.bnt](../../../../../crates/benitoite/testdata/syntax/f04_lazy.bnt) | `check`／終了 0／01-02 Explicit laziness (first release) | 10 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/syntax/f04_list_spread.bnt](../../../../../crates/benitoite/testdata/syntax/f04_list_spread.bnt) | `check`／終了 0／01-02 List spreading (first release) | 16 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/syntax/f04_try.bnt](../../../../../crates/benitoite/testdata/syntax/f04_try.bnt) | `check`／終了 0／01-02 Returning `Result.Error` and `Option.None` to the caller (first release) | 12 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/syntax/f20-fn-call.bnt](../../../../../crates/benitoite/testdata/syntax/f20-fn-call.bnt) | `check`／終了 0／01-03 Resolution of unqualified names | 10 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/syntax/f20-fn-declaration.bnt](../../../../../crates/benitoite/testdata/syntax/f20-fn-declaration.bnt) | `check`／終了 2／E0251／01-02 Programs and declarations | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/f20-fn-declaration-recovery.bnt](../../../../../crates/benitoite/testdata/syntax/f20-fn-declaration-recovery.bnt) | `check`／終了 2／E0234, E0251／01-02 Programs and declarations、01-02 Lambdas | 13 | `.bnt` +2/−2、`.diag.json` +3/−3 |
| [crates/benitoite/testdata/syntax/f20-fn-lambda.bnt](../../../../../crates/benitoite/testdata/syntax/f20-fn-lambda.bnt) | `check`／終了 2／E0251／01-02 Lambdas | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/lambda_underscore_param.bnt](../../../../../crates/benitoite/testdata/syntax/lambda_underscore_param.bnt) | `check`／終了 2／E0210／01-02 Lambdas | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/newline_continuation.bnt](../../../../../crates/benitoite/testdata/syntax/newline_continuation.bnt) | `run`／終了 0／01-02 Grammar、01-01 Line breaks as separators | 23 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/syntax/newline_minus.bnt](../../../../../crates/benitoite/testdata/syntax/newline_minus.bnt) | `run`／終了 0／01-02 Blocks and statements、01-01 Line breaks as separators | 15 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/syntax/pipe_rules.bnt](../../../../../crates/benitoite/testdata/syntax/pipe_rules.bnt) | `run`／終了 0／01-02 Pipes | 33 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/syntax/placeholder_misplaced.bnt](../../../../../crates/benitoite/testdata/syntax/placeholder_misplaced.bnt) | `check`／終了 2／E0204／01-02 Placeholders for partial application | 7 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/syntax/placeholder_rules.bnt](../../../../../crates/benitoite/testdata/syntax/placeholder_rules.bnt) | `run`／終了 0／01-02 Placeholders for partial application | 33 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/syntax/precedence.bnt](../../../../../crates/benitoite/testdata/syntax/precedence.bnt) | `run`／終了 0／01-02 Operator precedence and associativity | 26 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/syntax/qualified_fn_decl.bnt](../../../../../crates/benitoite/testdata/syntax/qualified_fn_decl.bnt) | `check`／終了 2／E0207／01-02 Programs and declarations | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/range-parameter-impl-head-missing-keyword.bnt](../../../../../crates/benitoite/testdata/syntax/range-parameter-impl-head-missing-keyword.bnt) | `check`／終了 2／E0222 | 16 | `.bnt` +13/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/recovery_many.bnt](../../../../../crates/benitoite/testdata/syntax/recovery_many.bnt) | `check`／終了 2／E0201／01-02 Grammar | 17 | `.bnt` +1/−1、`.diag.json` +3/−3 |
| [crates/benitoite/testdata/syntax/refinement-diag-brace-after-c-condition.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-diag-brace-after-c-condition.bnt) | `check`／終了 2／E0212／01-02 Conditionals | 14 | `.bnt` +10/−0、`.diag.json` +2/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-diag-brace-after-call.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-diag-brace-after-call.bnt) | `check`／終了 2／E0201, E0212／01-02 Blocks and statements | 15 | `.bnt` +10/−0、`.diag.json` +3/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-diag-brace-after-constructor.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-diag-brace-after-constructor.bnt) | `check`／終了 2／E0211, E0212／01-02 Conditionals | 15 | `.bnt` +10/−0、`.diag.json` +3/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-diag-brace-block-after-result-type.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-diag-brace-block-after-result-type.bnt) | `check`／終了 2／E0201／01-02 Blocks and statements | 5 | `.bnt` +2/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-diag-brace-record-literal.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-diag-brace-record-literal.bnt) | `check`／終了 2／E0201, E0212／01-02 Records (first release) | 16 | `.bnt` +11/−0、`.diag.json` +3/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-diag-lambda-value-args-end-lambda.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-diag-lambda-value-args-end-lambda.bnt) | `check`／終了 2／E0201, E0213／01-02 Lambdas | 13 | `.bnt` +9/−0、`.diag.json` +2/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-diag-lambda-value-args-short-body.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-diag-lambda-value-args-short-body.bnt) | `check`／終了 2／E0201／01-02 Lambdas | 10 | `.bnt` +7/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-diag-missing-binder.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-diag-missing-binder.bnt) | `check`／終了 2／E0201／01-02 Grammar | 7 | `.bnt` +3/−0、`.diag.json` +2/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-syntax-det-l14-range-keyword-on-data-rejected.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l14-range-keyword-on-data-rejected.bnt) | `check`／終了 2／E0425 | 10 | `.bnt` +7/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-syntax-det-l14-range-keyword-rejected.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l14-range-keyword-rejected.bnt) | `check`／終了 2／E0222 | 10 | `.bnt` +7/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-syntax-det-l22-comparison-chain-rejected.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l22-comparison-chain-rejected.bnt) | `check`／終了 2／E0202／01-02 Grammar | 5 | `.bnt` +2/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-syntax-det-l22-interval-shorthand-rejected.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l22-interval-shorthand-rejected.bnt) | `check`／終了 2／E0201／01-02 Grammar | 5 | `.bnt` +2/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-syntax-r6-proof-steps-rejected-values.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-r6-proof-steps-rejected-values.bnt) | `check`／終了 2／E0201／01-02 Attributes (first release) | 32 | `.bnt` +25/−0、`.diag.json` +5/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-syntax-r6-proof-steps-too-large-rejected.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-r6-proof-steps-too-large-rejected.bnt) | `check`／終了 2／E0201／01-02 Attributes (first release) | 14 | `.bnt` +10/−0、`.diag.json` +2/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-syntax-r7-proof-steps-rejected-non-function.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-r7-proof-steps-rejected-non-function.bnt) | `check`／終了 2／E0802／01-02 Attributes (first release) | 18 | `.bnt` +13/−0、`.diag.json` +3/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-syntax-s1-brace-accepted.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s1-brace-accepted.bnt) | `fmt-check`／終了 0／01-02 Grammar | 4 | `.bnt` +2/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-syntax-s10-proof-steps-accepted.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s10-proof-steps-accepted.bnt) | `fmt-check`／終了 0／01-02 Attributes (first release) | 32 | `.bnt` +30/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-syntax-s2-binder-accepted.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s2-binder-accepted.bnt) | `fmt-check`／終了 0／01-02 Grammar | 4 | `.bnt` +2/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-syntax-s3-predicate-accepted.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s3-predicate-accepted.bnt) | `fmt-check`／終了 0／01-02 Grammar | 6 | `.bnt` +4/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-syntax-s4-deciders-accepted.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s4-deciders-accepted.bnt) | `fmt-check`／終了 0／01-02 Grammar | 6 | `.bnt` +4/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-syntax-s5-record-refinement-accepted.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s5-record-refinement-accepted.bnt) | `fmt-check`／終了 0／01-02 Grammar | 9 | `.bnt` +7/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-syntax-s6-value-parameters-accepted.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s6-value-parameters-accepted.bnt) | `fmt-check`／終了 0／01-02 Grammar | 7 | `.bnt` +5/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-syntax-s7-value-arguments-accepted.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s7-value-arguments-accepted.bnt) | `fmt-check`／終了 0／01-02 Grammar | 8 | `.bnt` +6/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-syntax-s8-range-parameter-accepted.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s8-range-parameter-accepted.bnt) | `fmt-check`／終了 0／01-02 Grammar | 6 | `.bnt` +4/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/refinement-syntax-s9-range-uses-accepted.bnt](../../../../../crates/benitoite/testdata/syntax/refinement-syntax-s9-range-uses-accepted.bnt) | `fmt-check`／終了 0／01-02 Grammar | 6 | `.bnt` +4/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/syntax/short-lambda.bnt](../../../../../crates/benitoite/testdata/syntax/short-lambda.bnt) | `run`／終了 0／01-02 Lambdas | 23 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/syntax/too_deep.bnt](../../../../../crates/benitoite/testdata/syntax/too_deep.bnt) | `check`／終了 2／E0208／01-02 Grammar | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/trailing_commas.bnt](../../../../../crates/benitoite/testdata/syntax/trailing_commas.bnt) | `run`／終了 0／01-02 Grammar、01-02 Programs and declarations | 21 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/syntax/unexpected_token.bnt](../../../../../crates/benitoite/testdata/syntax/unexpected_token.bnt) | `check`／終了 2／E0201／01-02 Grammar、01-02 Blocks and statements | 16 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/syntax/uses_longest_match.bnt](../../../../../crates/benitoite/testdata/syntax/uses_longest_match.bnt) | `run`／終了 0／01-02 Grammar | 16 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/syntax/uses_then_bracket.bnt](../../../../../crates/benitoite/testdata/syntax/uses_then_bracket.bnt) | `check`／終了 2／E0209／01-02 Grammar | 9 | `.bnt` +1/−1、`.diag.json` +1/−1 |

### test（19 件）

言語のテストの結果・終了。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/test/assert_equal.bnt](../../../../../crates/benitoite/testdata/test/assert_equal.bnt) | `test`／終了 1／01-02 Attributes (first release) | 22 | `.bnt` +2/−2、`.stdout` +2/−2 |
| [crates/benitoite/testdata/test/assert_fail.bnt](../../../../../crates/benitoite/testdata/test/assert_fail.bnt) | `test`／終了 1／01-02 Attributes (first release) | 17 | `.bnt` +2/−2、`.stdout` +1/−1 |
| [crates/benitoite/testdata/test/assert_is_true.bnt](../../../../../crates/benitoite/testdata/test/assert_is_true.bnt) | `test`／終了 1／01-02 Attributes (first release) | 12 | `.bnt` +2/−2、`.stdout` +1/−1 |
| [crates/benitoite/testdata/test/assert_not_equal.bnt](../../../../../crates/benitoite/testdata/test/assert_not_equal.bnt) | `test`／終了 1／01-02 Attributes (first release) | 11 | `.bnt` +2/−2、`.stdout` +1/−1 |
| [crates/benitoite/testdata/test/captured_output.bnt](../../../../../crates/benitoite/testdata/test/captured_output.bnt) | `test`／終了 1／01-07 Built-in functions that perform IO | 56 | `.bnt` +2/−2、`.stdout` +3/−3 |
| [crates/benitoite/testdata/test/check_error](../../../../../crates/benitoite/testdata/test/check_error) | `test`／終了 2／E0401 | 16 | `.diag.json` +1/−1、`/a_broken.bnt` +2/−2 |
| [crates/benitoite/testdata/test/deny_warnings.bnt](../../../../../crates/benitoite/testdata/test/deny_warnings.bnt) | `test`／終了 2／W0401／01-02 Attributes (first release) | 13 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/test/directory](../../../../../crates/benitoite/testdata/test/directory) | `test`／終了 0 | 27 | `.stdout` +1/−1、`/a.bnt` +2/−2 |
| [crates/benitoite/testdata/test/exit.bnt](../../../../../crates/benitoite/testdata/test/exit.bnt) | `test`／終了 1／01-07 Built-in functions that perform IO | 18 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/test/handler_replacement.bnt](../../../../../crates/benitoite/testdata/test/handler_replacement.bnt) | `test`／終了 0／01-07 User-defined effects and handlers (first release) | 24 | `.bnt` +2/−2、`.stdout` +1/−1 |
| [crates/benitoite/testdata/test/no_tests.bnt](../../../../../crates/benitoite/testdata/test/no_tests.bnt) | `test`／終了 0／01-02 Programs and declarations | 9 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/test/opaque-wrapper-equality.bnt](../../../../../crates/benitoite/testdata/test/opaque-wrapper-equality.bnt) | `test`／終了 1／01-06 Equality types | 49 | `.bnt` +1/−1、`.stdout` +4/−4 |
| [crates/benitoite/testdata/test/opaque-wrapper-key.bnt](../../../../../crates/benitoite/testdata/test/opaque-wrapper-key.bnt) | `test`／終了 0／01-06 Key types (first release) | 47 | `.bnt` +1/−1、`.stdout` +1/−1 |
| [crates/benitoite/testdata/test/passing.bnt](../../../../../crates/benitoite/testdata/test/passing.bnt) | `test`／終了 0／01-02 Attributes (first release) | 28 | `.bnt` +2/−2、`.stdout` +3/−3 |
| [crates/benitoite/testdata/test/result_error.bnt](../../../../../crates/benitoite/testdata/test/result_error.bnt) | `test`／終了 1／01-02 Attributes (first release) | 23 | `.bnt` +2/−2、`.stdout` +2/−2 |
| [crates/benitoite/testdata/test/runtime_error.bnt](../../../../../crates/benitoite/testdata/test/runtime_error.bnt) | `test`／終了 1／01-08 Stopping on runtime errors | 30 | `.bnt` +2/−2、`.stdout` +3/−3 |
| [crates/benitoite/testdata/test/task_assert.bnt](../../../../../crates/benitoite/testdata/test/task_assert.bnt) | `test`／終了 1／01-02 Attributes (first release) | 17 | `.bnt` +2/−2、`.stdout` +1/−1 |
| [crates/benitoite/testdata/test/user_assert_handler.bnt](../../../../../crates/benitoite/testdata/test/user_assert_handler.bnt) | `test`／終了 0／01-07 User-defined effects and handlers (first release) | 23 | `.bnt` +2/−2、`.stdout` +1/−1 |
| [crates/benitoite/testdata/test/values.bnt](../../../../../crates/benitoite/testdata/test/values.bnt) | `test`／終了 1／01-02 Attributes (first release) | 132 | `.bnt` +2/−2、`.stdout` +7/−7 |

### traits（32 件）

型クラスの受理・拒否。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/traits/c11-builtin-constraint.bnt](../../../../../crates/benitoite/testdata/traits/c11-builtin-constraint.bnt) | `check`／終了 2／E0406／01-06 Type classes (first release)、01-06 Built-in constraints (first release) | 11 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/traits/c11-builtin-propagation.bnt](../../../../../crates/benitoite/testdata/traits/c11-builtin-propagation.bnt) | `check`／終了 2／E0424／01-06 Type classes (first release)、01-06 Built-in constraints (first release) | 12 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/traits/c11-constraint-missing.bnt](../../../../../crates/benitoite/testdata/traits/c11-constraint-missing.bnt) | `check`／終了 2／E0706／01-06 Type classes (first release) | 25 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/traits/c11-dictionary-run.bnt](../../../../../crates/benitoite/testdata/traits/c11-dictionary-run.bnt) | `run`／終了 0／01-06 Type classes (first release)、01-02 Type classes (first release)、01-06 Built-in constraints (first release) | 24 | `.bnt` +3/−3 |
| [crates/benitoite/testdata/traits/c11-hk-arity.bnt](../../../../../crates/benitoite/testdata/traits/c11-hk-arity.bnt) | `check`／終了 2／E0427／01-06 Type classes (first release)、01-06 Higher-kinded types (first release) | 14 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/traits/c11-key-float.bnt](../../../../../crates/benitoite/testdata/traits/c11-key-float.bnt) | `check`／終了 2／E0423／01-06 Type classes (first release)、01-06 Built-in constraints (first release) | 12 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/traits/c11-key-strength.bnt](../../../../../crates/benitoite/testdata/traits/c11-key-strength.bnt) | `check`／終了 2／E0424／01-06 Type classes (first release)、01-06 Built-in constraints (first release) | 10 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/traits/c11-method-missing.bnt](../../../../../crates/benitoite/testdata/traits/c11-method-missing.bnt) | `check`／終了 2／E0707／01-06 Type classes (first release) | 12 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/traits/c11-method-no-cascade.bnt](../../../../../crates/benitoite/testdata/traits/c11-method-no-cascade.bnt) | `check`／終了 2／E0711／01-06 Type classes (first release) | 17 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/traits/c11-method-no-parameter.bnt](../../../../../crates/benitoite/testdata/traits/c11-method-no-parameter.bnt) | `check`／終了 2／E0709／01-06 Type classes (first release) | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/traits/c11-method-typo.bnt](../../../../../crates/benitoite/testdata/traits/c11-method-typo.bnt) | `check`／終了 2／E0707, E0708／01-06 Type classes (first release) | 14 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/traits/c11-no-instance.bnt](../../../../../crates/benitoite/testdata/traits/c11-no-instance.bnt) | `check`／終了 2／E0705／01-06 Type classes (first release) | 13 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/traits/c11-overlap.bnt](../../../../../crates/benitoite/testdata/traits/c11-overlap.bnt) | `check`／終了 2／E0702／01-06 Type classes (first release) | 16 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/traits/c11-standard-run.bnt](../../../../../crates/benitoite/testdata/traits/c11-standard-run.bnt) | `run`／終了 0／01-06 Standard type classes (first release)、01-06 Higher-kinded types (first release) | 17 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/traits/c11-supertrait-cycle.bnt](../../../../../crates/benitoite/testdata/traits/c11-supertrait-cycle.bnt) | `check`／終了 2／E0703／01-06 Type classes (first release) | 13 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/traits/c11-supertrait-missing.bnt](../../../../../crates/benitoite/testdata/traits/c11-supertrait-missing.bnt) | `check`／終了 2／E0704／01-06 Type classes (first release) | 19 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/traits/combine-all.bnt](../../../../../crates/benitoite/testdata/traits/combine-all.bnt) | `check`／終了 0／01-06 Standard type classes (first release) | 12 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/traits/f04_standard_trait.bnt](../../../../../crates/benitoite/testdata/traits/f04_standard_trait.bnt) | `check`／終了 0／01-02 Type classes (first release) | 19 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/traits/f04_supertraits.bnt](../../../../../crates/benitoite/testdata/traits/f04_supertraits.bnt) | `check`／終了 0／01-02 Type classes (first release) | 32 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/traits/functor.bnt](../../../../../crates/benitoite/testdata/traits/functor.bnt) | `check`／終了 0／01-06 Higher-kinded types (first release) | 28 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/traits/monad2-minimal.bnt](../../../../../crates/benitoite/testdata/traits/monad2-minimal.bnt) | `run`／終了 0／01-06 Higher-kinded types (first release) | 33 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/traits/monad2-result.bnt](../../../../../crates/benitoite/testdata/traits/monad2-result.bnt) | `run`／終了 0／01-06 Standard type classes (first release) | 128 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/traits/monad2-user.bnt](../../../../../crates/benitoite/testdata/traits/monad2-user.bnt) | `run`／終了 0／01-06 Higher-kinded types (first release) | 107 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/traits/show.bnt](../../../../../crates/benitoite/testdata/traits/show.bnt) | `check`／終了 0／01-06 Type classes (first release) | 30 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/traits/single.bnt](../../../../../crates/benitoite/testdata/traits/single.bnt) | `check`／終了 0／01-06 Built-in constraints (first release) | 9 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/traits/standard-traits.bnt](../../../../../crates/benitoite/testdata/traits/standard-traits.bnt) | `check`／終了 0／01-06 Standard type classes (first release) | 18 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/traits/todo178-alias-impl-target.bnt](../../../../../crates/benitoite/testdata/traits/todo178-alias-impl-target.bnt) | `check`／終了 2／E0410／01-06 Type aliases (first release)、01-06 Type classes (first release) | 28 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/traits/todo178-e0711-parameter-names.bnt](../../../../../crates/benitoite/testdata/traits/todo178-e0711-parameter-names.bnt) | `check`／終了 2／E0711／01-06 Type classes (first release) | 18 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/traits/todo178-impl-target-cascade.bnt](../../../../../crates/benitoite/testdata/traits/todo178-impl-target-cascade.bnt) | `check`／終了 2／E0712／01-06 Type classes (first release) | 20 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/traits/todo178-impl-target-independent.bnt](../../../../../crates/benitoite/testdata/traits/todo178-impl-target-independent.bnt) | `check`／終了 2／E0705, E0712／01-06 Type classes (first release) | 24 | `.bnt` +1/−1、`.diag.json` +3/−3 |
| [crates/benitoite/testdata/traits/todo178-orphan-standard.bnt](../../../../../crates/benitoite/testdata/traits/todo178-orphan-standard.bnt) | `check`／終了 2／E0701／01-06 Type classes (first release) | 13 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/traits/todo195-dictionary-budget.bnt](../../../../../crates/benitoite/testdata/traits/todo195-dictionary-budget.bnt) | `check`／終了 2／E0715／01-06 Type classes (first release) | 26 | `.bnt` +1/−1、`.diag.json` +1/−1 |

### types（172 件）

型・篩の受理・拒否。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/types/alias-mixed-missing-type.bnt](../../../../../crates/benitoite/testdata/types/alias-mixed-missing-type.bnt) | `check`／終了 2／E0410 | 14 | `.bnt` +11/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/alias-range-group-effects.bnt](../../../../../crates/benitoite/testdata/types/alias-range-group-effects.bnt) | `check`／終了 0 | 29 | `.bnt` +27/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/alias-range-group-endpoint-variable-port.bnt](../../../../../crates/benitoite/testdata/types/alias-range-group-endpoint-variable-port.bnt) | `check`／終了 2／E0520 | 13 | `.bnt` +10/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/alias-range-group-mixed.bnt](../../../../../crates/benitoite/testdata/types/alias-range-group-mixed.bnt) | `check`／終了 0 | 12 | `.bnt` +10/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/alias-range-group-path-endpoint.bnt](../../../../../crates/benitoite/testdata/types/alias-range-group-path-endpoint.bnt) | `check`／終了 0 | 12 | `.bnt` +10/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/alias-range-group-single.bnt](../../../../../crates/benitoite/testdata/types/alias-range-group-single.bnt) | `check`／終了 0 | 23 | `.bnt` +21/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/alias-range-group-single-width.bnt](../../../../../crates/benitoite/testdata/types/alias-range-group-single-width.bnt) | `check`／終了 2／E0520 | 19 | `.bnt` +15/−0、`.diag.json` +2/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/alias-range-group-too-few.bnt](../../../../../crates/benitoite/testdata/types/alias-range-group-too-few.bnt) | `check`／終了 2／E0520 | 13 | `.bnt` +10/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/alias-range-group-too-many.bnt](../../../../../crates/benitoite/testdata/types/alias-range-group-too-many.bnt) | `check`／終了 2／E0520 | 13 | `.bnt` +10/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/alias-range-group-two-endpoints.bnt](../../../../../crates/benitoite/testdata/types/alias-range-group-two-endpoints.bnt) | `check`／終了 0 | 11 | `.bnt` +9/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/alias-range-group-wrong-kind.bnt](../../../../../crates/benitoite/testdata/types/alias-range-group-wrong-kind.bnt) | `check`／終了 2／E0520 | 13 | `.bnt` +10/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/arity.bnt](../../../../../crates/benitoite/testdata/types/arity.bnt) | `check`／終了 2／E0402, E0453／01-05 Value construction | 18 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/types/arity-single.bnt](../../../../../crates/benitoite/testdata/types/arity-single.bnt) | `check`／終了 2／E0402／01-06 Function types and effects | 12 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/binding-constructor-record.bnt](../../../../../crates/benitoite/testdata/types/binding-constructor-record.bnt) | `check`／終了 0 | 38 | `.bnt` +36/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/binding-lambda-handler.bnt](../../../../../crates/benitoite/testdata/types/binding-lambda-handler.bnt) | `check`／終了 0 | 28 | `.bnt` +26/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/binding-method-project/main.bnt](../../../../../crates/benitoite/testdata/types/binding-method-project/main.bnt) | `check`／終了 0 | 49 | `.exit` +1/−0、`.mode` +1/−0、`/dep/Lib.bnt` +15/−0、`/dep/package.bnt` +6/−0、`/main.bnt` +20/−0、`/package.bnt` +6/−0 |
| [crates/benitoite/testdata/types/binding-nested.bnt](../../../../../crates/benitoite/testdata/types/binding-nested.bnt) | `check`／終了 0 | 21 | `.bnt` +19/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/binding-return-argument.bnt](../../../../../crates/benitoite/testdata/types/binding-return-argument.bnt) | `check`／終了 0 | 27 | `.bnt` +25/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/c11-alias-cycle.bnt](../../../../../crates/benitoite/testdata/types/c11-alias-cycle.bnt) | `check`／終了 2／E0431／01-06 Type aliases (first release) | 9 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/c11-alias-not-module.bnt](../../../../../crates/benitoite/testdata/types/c11-alias-not-module.bnt) | `check`／終了 2／E0304／01-02 Type aliases (first release) | 11 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/c11-alias-unused.bnt](../../../../../crates/benitoite/testdata/types/c11-alias-unused.bnt) | `check`／終了 2／E0432／01-06 Type aliases (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/c11-byte-arithmetic.bnt](../../../../../crates/benitoite/testdata/types/c11-byte-arithmetic.bnt) | `check`／終了 2／E0405／01-04 Byte (first release) | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/c11-byte-no-conversion.bnt](../../../../../crates/benitoite/testdata/types/c11-byte-no-conversion.bnt) | `check`／終了 2／E0401／01-04 Byte (first release) | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/c11-collection-constants.bnt](../../../../../crates/benitoite/testdata/types/c11-collection-constants.bnt) | `run`／終了 0／01-02 Constants (first release)、01-06 Constant types (first release)、01-06 Key types (first release) | 19 | `.bnt` +3/−3 |
| [crates/benitoite/testdata/types/c11-constant-call.bnt](../../../../../crates/benitoite/testdata/types/c11-constant-call.bnt) | `check`／終了 2／E0403／01-02 Constants (first release) | 11 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/c11-constant-cycle.bnt](../../../../../crates/benitoite/testdata/types/c11-constant-cycle.bnt) | `check`／終了 2／E0437／01-06 Constant types (first release) | 9 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/c11-constant-duplicate.bnt](../../../../../crates/benitoite/testdata/types/c11-constant-duplicate.bnt) | `check`／終了 2／E0436／01-06 Constant types (first release) | 12 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/types/c11-constant-fails.bnt](../../../../../crates/benitoite/testdata/types/c11-constant-fails.bnt) | `check`／終了 2／E0435／01-06 Constant types (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/c11-constant-runtime.bnt](../../../../../crates/benitoite/testdata/types/c11-constant-runtime.bnt) | `check`／終了 2／E0433／01-02 Constants (first release) | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/c11-decimal-div.bnt](../../../../../crates/benitoite/testdata/types/c11-decimal-div.bnt) | `check`／終了 2／E0401／01-04 Decimal (first release) | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/c11-decimal-range.bnt](../../../../../crates/benitoite/testdata/types/c11-decimal-range.bnt) | `check`／終了 2／E0421／01-04 Decimal (first release) | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/c11-decimal-scale.bnt](../../../../../crates/benitoite/testdata/types/c11-decimal-scale.bnt) | `check`／終了 2／E0420／01-04 Decimal (first release) | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/c11-numbers.bnt](../../../../../crates/benitoite/testdata/types/c11-numbers.bnt) | `run`／終了 0／01-01 Decimal literals (first release)、01-04 Decimal (first release)、01-04 Byte (first release)、01-04 Bitwise operations (first release) | 26 | `.bnt` +4/−4 |
| [crates/benitoite/testdata/types/c11-record-duplicate.bnt](../../../../../crates/benitoite/testdata/types/c11-record-duplicate.bnt) | `check`／終了 2／E0430／01-05 Records (first release) | 14 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/c11-record-missing.bnt](../../../../../crates/benitoite/testdata/types/c11-record-missing.bnt) | `check`／終了 2／E0428／01-05 Records (first release) | 14 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/c11-record-update-type.bnt](../../../../../crates/benitoite/testdata/types/c11-record-update-type.bnt) | `check`／終了 2／E0401／01-05 Records (first release) | 27 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/condition_not_bool.bnt](../../../../../crates/benitoite/testdata/types/condition_not_bool.bnt) | `check`／終了 2／E0401／01-06 Types of expressions and statements、01-04 Boolean | 9 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/discarded_value.bnt](../../../../../crates/benitoite/testdata/types/discarded_value.bnt) | `check`／終了 2／E0416／01-06 Types of expressions and statements | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/duplicate_in_uses.bnt](../../../../../crates/benitoite/testdata/types/duplicate_in_uses.bnt) | `check`／終了 2／E0419／01-06 Function types and effects | 13 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/effect_var_unused.bnt](../../../../../crates/benitoite/testdata/types/effect_var_unused.bnt) | `check`／終了 2／E0418／01-06 Function types and effects | 11 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/equality_adt_ok.bnt](../../../../../crates/benitoite/testdata/types/equality_adt_ok.bnt) | `run`／終了 0／01-06 Equality types、01-05 Types defined by the prelude、01-04 List of types | 24 | `.bnt` +3/−3 |
| [crates/benitoite/testdata/types/equality_function.bnt](../../../../../crates/benitoite/testdata/types/equality_function.bnt) | `check`／終了 2／E0406／01-06 Equality types | 12 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/equality_ioerror.bnt](../../../../../crates/benitoite/testdata/types/equality_ioerror.bnt) | `check`／終了 2／E0406／01-06 Equality types、01-07 IO failures、01-05 Types defined by the prelude | 12 | `.bnt` +3/−3、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/equality_summary.bnt](../../../../../crates/benitoite/testdata/types/equality_summary.bnt) | `check`／終了 2／E0406／01-06 Equality types、01-06 Types | 17 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/equality_summary_int_ok.bnt](../../../../../crates/benitoite/testdata/types/equality_summary_int_ok.bnt) | `run`／終了 0／01-06 Equality types、01-06 Types | 20 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/types/errors_across_functions.bnt](../../../../../crates/benitoite/testdata/types/errors_across_functions.bnt) | `check`／終了 2／E0401／01-06 Type inference and type annotations | 16 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/types/f20-interpolation-no-import.bnt](../../../../../crates/benitoite/testdata/types/f20-interpolation-no-import.bnt) | `check`／終了 2／E0422／01-06 Operator typing | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/f20-interpolation-no-show.bnt](../../../../../crates/benitoite/testdata/types/f20-interpolation-no-show.bnt) | `check`／終了 2／E0422／01-06 Operator typing | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/f20-interpolation-show.bnt](../../../../../crates/benitoite/testdata/types/f20-interpolation-show.bnt) | `check`／終了 2／E0422／01-06 Operator typing | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/f20-interpolation-show-alias.bnt](../../../../../crates/benitoite/testdata/types/f20-interpolation-show-alias.bnt) | `check`／終了 2／E0422／01-06 Operator typing | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/f20-record-unknown-field.bnt](../../../../../crates/benitoite/testdata/types/f20-record-unknown-field.bnt) | `check`／終了 2／E0429／01-05 Records (first release) | 14 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/final-expression-reassign.bnt](../../../../../crates/benitoite/testdata/types/final-expression-reassign.bnt) | `check`／終了 2／E0416／01-02 Blocks and statements | 26 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/final-expression-return.bnt](../../../../../crates/benitoite/testdata/types/final-expression-return.bnt) | `check`／終了 2／E0416／01-02 Blocks and statements | 22 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/first-release-aliases.bnt](../../../../../crates/benitoite/testdata/types/first-release-aliases.bnt) | `check`／終了 0／01-06 Type aliases (first release) | 14 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/types/first-release-constants.bnt](../../../../../crates/benitoite/testdata/types/first-release-constants.bnt) | `check`／終了 0／01-02 Constants (first release) | 20 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/types/first-release-decimal.bnt](../../../../../crates/benitoite/testdata/types/first-release-decimal.bnt) | `check`／終了 0／01-04 Decimal (first release) | 11 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/types/first-release-records.bnt](../../../../../crates/benitoite/testdata/types/first-release-records.bnt) | `check`／終了 0／01-05 Records (first release) | 23 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/types/float_literal_help.bnt](../../../../../crates/benitoite/testdata/types/float_literal_help.bnt) | `check`／終了 2／E0401／01-06 Operator typing、01-04 Float | 13 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/function-proof-steps-accepted.bnt](../../../../../crates/benitoite/testdata/types/function-proof-steps-accepted.bnt) | `check`／終了 0 | 12 | `.bnt` +10/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/generic_functions.bnt](../../../../../crates/benitoite/testdata/types/generic_functions.bnt) | `run`／終了 0／01-06 Polymorphism、01-05 Types defined by the prelude、01-06 Types of standard library functions | 20 | `.bnt` +3/−3 |
| [crates/benitoite/testdata/types/if_without_else_not_unit.bnt](../../../../../crates/benitoite/testdata/types/if_without_else_not_unit.bnt) | `check`／終了 2／E0401／01-06 Types of expressions and statements | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/independent_errors.bnt](../../../../../crates/benitoite/testdata/types/independent_errors.bnt) | `check`／終了 2／E0401／01-06 Type inference and type annotations | 12 | `.bnt` +1/−1、`.diag.json` +3/−3 |
| [crates/benitoite/testdata/types/infinite_type.bnt](../../../../../crates/benitoite/testdata/types/infinite_type.bnt) | `check`／終了 2／E0404／01-06 Type inference and type annotations | 9 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/int_literal_range.bnt](../../../../../crates/benitoite/testdata/types/int_literal_range.bnt) | `check`／終了 2／E0408／01-04 Integer、01-05 Patterns | 19 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/types/k2-constant-regex.bnt](../../../../../crates/benitoite/testdata/types/k2-constant-regex.bnt) | `check`／終了 2／E0457, E0458／01-06 Constant types (first release) | 13 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/types/main_result_ok.bnt](../../../../../crates/benitoite/testdata/types/main_result_ok.bnt) | `run`／終了 0／01-07 Program entry point | 6 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/types/main_signature_effect.bnt](../../../../../crates/benitoite/testdata/types/main_signature_effect.bnt) | `check`／終了 2／E0415／01-07 Program entry point | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/main_signature_int.bnt](../../../../../crates/benitoite/testdata/types/main_signature_int.bnt) | `check`／終了 2／E0415／01-07 Program entry point | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/main_signature_params.bnt](../../../../../crates/benitoite/testdata/types/main_signature_params.bnt) | `check`／終了 2／E0415／01-07 Program entry point | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/main_signature_result.bnt](../../../../../crates/benitoite/testdata/types/main_signature_result.bnt) | `check`／終了 2／E0415／01-07 Program entry point | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/main_signature_type_params.bnt](../../../../../crates/benitoite/testdata/types/main_signature_type_params.bnt) | `check`／終了 2／E0415／01-07 Program entry point | 7 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/method-proof-steps-duplicate.bnt](../../../../../crates/benitoite/testdata/types/method-proof-steps-duplicate.bnt) | `check`／終了 2／E0803 | 16 | `.bnt` +13/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/method-proof-steps-owned.bnt](../../../../../crates/benitoite/testdata/types/method-proof-steps-owned.bnt) | `check`／終了 0 | 21 | `.bnt` +19/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/method-proof-steps-project/main.bnt](../../../../../crates/benitoite/testdata/types/method-proof-steps-project/main.bnt) | `check`／終了 0 | 45 | `.exit` +1/−0、`.mode` +1/−0、`/dep/Lib.bnt` +13/−0、`/dep/package.bnt` +6/−0、`/main.bnt` +18/−0、`/package.bnt` +6/−0 |
| [crates/benitoite/testdata/types/method-proof-steps-zero.bnt](../../../../../crates/benitoite/testdata/types/method-proof-steps-zero.bnt) | `check`／終了 2／E0201 | 15 | `.bnt` +12/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/mismatch_call_arg.bnt](../../../../../crates/benitoite/testdata/types/mismatch_call_arg.bnt) | `check`／終了 2／E0401／01-06 Type inference and type annotations | 12 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/mismatch_call_arg_undetermined.bnt](../../../../../crates/benitoite/testdata/types/mismatch_call_arg_undetermined.bnt) | `check`／終了 2／E0401／01-06 Type inference and type annotations | 12 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/mismatch_if_branches.bnt](../../../../../crates/benitoite/testdata/types/mismatch_if_branches.bnt) | `check`／終了 2／E0401／01-06 Types of expressions and statements、01-06 Types | 9 | `.bnt` +2/−2、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/mismatch_let_annotation.bnt](../../../../../crates/benitoite/testdata/types/mismatch_let_annotation.bnt) | `check`／終了 2／E0401／01-06 Type inference and type annotations | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/missing_main.bnt](../../../../../crates/benitoite/testdata/types/missing_main.bnt) | `check`／終了 2／E0414／01-07 Program entry point | 7 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/types/named-required-pipe.bnt](../../../../../crates/benitoite/testdata/types/named-required-pipe.bnt) | `check`／終了 2／E0449／01-02 Pipes、01-02 Named arguments and function types | 14 | `.bnt` +2/−2 |
| [crates/benitoite/testdata/types/no_cascade.bnt](../../../../../crates/benitoite/testdata/types/no_cascade.bnt) | `check`／終了 2／E0401／01-06 Type inference and type annotations | 18 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/no_let_polymorphism.bnt](../../../../../crates/benitoite/testdata/types/no_let_polymorphism.bnt) | `check`／終了 2／E0401／01-06 Polymorphism | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/not_a_function.bnt](../../../../../crates/benitoite/testdata/types/not_a_function.bnt) | `check`／終了 2／E0403／01-06 Type inference and type annotations | 9 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/nullary_ctor_parens.bnt](../../../../../crates/benitoite/testdata/types/nullary_ctor_parens.bnt) | `check`／終了 2／E0413／01-05 Value construction、01-05 Patterns、01-05 Types defined by the prelude | 25 | `.bnt` +3/−3、`.diag.json` +3/−3 |
| [crates/benitoite/testdata/types/operator_on_type_param.bnt](../../../../../crates/benitoite/testdata/types/operator_on_type_param.bnt) | `check`／終了 2／E0405／01-06 Operator typing | 11 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/operator_result_bindings_run.bnt](../../../../../crates/benitoite/testdata/types/operator_result_bindings_run.bnt) | `run`／終了 0／01-12 Surface checking and acceptance with refinements | 112 | `.bnt` +96/−0、`.exit` +1/−0、`.mode` +1/−0、`.stdout` +14/−0 |
| [crates/benitoite/testdata/types/operator_set.bnt](../../../../../crates/benitoite/testdata/types/operator_set.bnt) | `check`／終了 2／E0405／01-06 Operator typing、01-04 Character | 13 | `.bnt` +1/−1、`.diag.json` +3/−3 |
| [crates/benitoite/testdata/types/operator_type_determined.bnt](../../../../../crates/benitoite/testdata/types/operator_type_determined.bnt) | `run`／終了 0／01-06 Operator typing | 12 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/types/prelude_shadowed_type.bnt](../../../../../crates/benitoite/testdata/types/prelude_shadowed_type.bnt) | `check`／終了 2／E0401／01-03 Standard library namespace and prelude (first release) | 23 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/range-parameter-arguments.bnt](../../../../../crates/benitoite/testdata/types/range-parameter-arguments.bnt) | `check`／終了 2／E0520／01-06 Scoped opaque standard types | 17 | `.bnt` +12/−0、`.diag.json` +3/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/range-parameter-kind.bnt](../../../../../crates/benitoite/testdata/types/range-parameter-kind.bnt) | `check`／終了 2／E0520／01-06 Scoped opaque standard types | 22 | `.bnt` +17/−0、`.diag.json` +3/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/range-undetermined.bnt](../../../../../crates/benitoite/testdata/types/range-undetermined.bnt) | `check`／終了 2／E0519／01-06 Scoped opaque standard types | 32 | `.bnt` +27/−0、`.diag.json` +3/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refine-context-undetermined.bnt](../../../../../crates/benitoite/testdata/types/refine-context-undetermined.bnt) | `check`／終了 2／E0407 | 16 | `.bnt` +13/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-alias-type-argument-capture.bnt](../../../../../crates/benitoite/testdata/types/refinement-alias-type-argument-capture.bnt) | `check`／終了 2／E0471／01-06 Type aliases (first release) | 11 | `.bnt` +8/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-alias-value-args-missing.bnt](../../../../../crates/benitoite/testdata/types/refinement-alias-value-args-missing.bnt) | `check`／終了 2／E0402, E0416／01-06 Type aliases (first release) | 16 | `.bnt` +11/−0、`.diag.json` +3/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-div-product-accepted.bnt](../../../../../crates/benitoite/testdata/types/refinement-div-product-accepted.bnt) | `check`／終了 0 | 6 | `.bnt` +4/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-div-product-rejected.bnt](../../../../../crates/benitoite/testdata/types/refinement-div-product-rejected.bnt) | `check`／終了 2／E0469 | 13 | `.bnt` +9/−0、`.diag.json` +2/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-e0474-absent-local.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0474-absent-local.bnt) | `check`／終了 2／E0474 | 17 | `.bnt` +13/−0、`.diag.json` +2/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-e0474-argument.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0474-argument.bnt) | `check`／終了 2／E0474 | 12 | `.bnt` +9/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-e0474-const.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0474-const.bnt) | `check`／終了 2／E0474 | 7 | `.bnt` +4/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-e0474-constructor-argument.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0474-constructor-argument.bnt) | `check`／終了 2／E0474 | 12 | `.bnt` +9/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-e0474-counterexample-show.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0474-counterexample-show.bnt) | `check`／終了 2／E0474 | 35 | `.bnt` +26/−0、`.diag.json` +7/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-e0474-field.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0474-field.bnt) | `check`／終了 2／E0474 | 12 | `.bnt` +9/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-e0474-known-facts-limit.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0474-known-facts-limit.bnt) | `check`／終了 2／E0474 | 9 | `.bnt` +6/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-e0474-literal-display.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0474-literal-display.bnt) | `check`／終了 2／E0474 | 37 | `.bnt` +29/−0、`.diag.json` +6/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-e0474-record-unproved.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0474-record-unproved.bnt) | `check`／終了 2／E0474 | 14 | `.bnt` +11/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-e0474-slot-contravariant.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0474-slot-contravariant.bnt) | `check`／終了 2／E0474 | 13 | `.bnt` +9/−0、`.diag.json` +2/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-e0474-slot-inner.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0474-slot-inner.bnt) | `check`／終了 2／E0474 | 10 | `.bnt` +7/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-e0474-unproved-atom.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0474-unproved-atom.bnt) | `check`／終了 2／E0474 | 10 | `.bnt` +7/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-e0474-unproved-goal.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0474-unproved-goal.bnt) | `check`／終了 2／E0474 | 10 | `.bnt` +7/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-e0474-unproved-nonempty.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0474-unproved-nonempty.bnt) | `check`／終了 2／E0474 | 10 | `.bnt` +7/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-e0474-unproved-premise.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0474-unproved-premise.bnt) | `check`／終了 2／E0474 | 10 | `.bnt` +7/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-e0474-unproved-string.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0474-unproved-string.bnt) | `check`／終了 2／E0474 | 9 | `.bnt` +6/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-e0475-steps-exhausted.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0475-steps-exhausted.bnt) | `check`／終了 2／E0475 | 16 | `.bnt` +12/−0、`.diag.json` +2/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-e0475-steps-exhausted-constant.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0475-steps-exhausted-constant.bnt) | `check`／終了 2／E0475 | 10 | `.bnt` +6/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0、`.options` +1/−0 |
| [crates/benitoite/testdata/types/refinement-e0475-steps-exhausted-method.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0475-steps-exhausted-method.bnt) | `check`／終了 2／E0475 | 16 | `.bnt` +13/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-e0481-coefficient-representation.bnt](../../../../../crates/benitoite/testdata/types/refinement-e0481-coefficient-representation.bnt) | `check`／終了 2／E0481 | 16 | `.bnt` +12/−0、`.diag.json` +2/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-implementation-target.bnt](../../../../../crates/benitoite/testdata/types/refinement-implementation-target.bnt) | `check`／終了 2／E0479／01-06 Type classes (first release) | 15 | `.bnt` +12/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-list-element.bnt](../../../../../crates/benitoite/testdata/types/refinement-list-element.bnt) | `check`／終了 2／E0474／01-06 Explicit runtime refinement checking | 12 | `.bnt` +9/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-nested-measure-accepted.bnt](../../../../../crates/benitoite/testdata/types/refinement-nested-measure-accepted.bnt) | `check`／終了 0 | 6 | `.bnt` +4/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-nested-measure-rejected.bnt](../../../../../crates/benitoite/testdata/types/refinement-nested-measure-rejected.bnt) | `check`／終了 2／E0470 | 9 | `.bnt` +6/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-o069-accepted.bnt](../../../../../crates/benitoite/testdata/types/refinement-o069-accepted.bnt) | `check`／終了 0 | 36 | `.bnt` +34/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-o069-data-contravariant.bnt](../../../../../crates/benitoite/testdata/types/refinement-o069-data-contravariant.bnt) | `check`／終了 2／E0474 | 15 | `.bnt` +12/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-o069-data-invariant.bnt](../../../../../crates/benitoite/testdata/types/refinement-o069-data-invariant.bnt) | `check`／終了 2／E0401 | 15 | `.bnt` +12/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-o069-dependent.bnt](../../../../../crates/benitoite/testdata/types/refinement-o069-dependent.bnt) | `check`／終了 2／E0474 | 12 | `.bnt` +9/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-o069-dependent-three.bnt](../../../../../crates/benitoite/testdata/types/refinement-o069-dependent-three.bnt) | `check`／終了 2／E0474 | 14 | `.bnt` +11/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-o069-fail-shrink.bnt](../../../../../crates/benitoite/testdata/types/refinement-o069-fail-shrink.bnt) | `check`／終了 2／E0501 | 16 | `.bnt` +13/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-o069-fail-type.bnt](../../../../../crates/benitoite/testdata/types/refinement-o069-fail-type.bnt) | `check`／終了 2／E0401 | 16 | `.bnt` +13/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-o069-list-parameter.bnt](../../../../../crates/benitoite/testdata/types/refinement-o069-list-parameter.bnt) | `check`／終了 2／E0474 | 10 | `.bnt` +7/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-o069-map-key.bnt](../../../../../crates/benitoite/testdata/types/refinement-o069-map-key.bnt) | `check`／終了 2／E0401 | 10 | `.bnt` +7/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-o069-names.bnt](../../../../../crates/benitoite/testdata/types/refinement-o069-names.bnt) | `check`／終了 2／E0454 | 12 | `.bnt` +9/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-o069-option-in-result.bnt](../../../../../crates/benitoite/testdata/types/refinement-o069-option-in-result.bnt) | `check`／終了 2／E0474 | 12 | `.bnt` +9/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-o069-parameter.bnt](../../../../../crates/benitoite/testdata/types/refinement-o069-parameter.bnt) | `check`／終了 2／E0474 | 12 | `.bnt` +9/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-o069-parameter-of-parameter.bnt](../../../../../crates/benitoite/testdata/types/refinement-o069-parameter-of-parameter.bnt) | `check`／終了 2／E0474 | 12 | `.bnt` +9/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-o069-reference.bnt](../../../../../crates/benitoite/testdata/types/refinement-o069-reference.bnt) | `check`／終了 2／E0401 | 11 | `.bnt` +8/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-o069-result.bnt](../../../../../crates/benitoite/testdata/types/refinement-o069-result.bnt) | `check`／終了 2／E0474 | 13 | `.bnt` +10/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-o069-resume.bnt](../../../../../crates/benitoite/testdata/types/refinement-o069-resume.bnt) | `check`／終了 2／E0474 | 12 | `.bnt` +9/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-o069-set.bnt](../../../../../crates/benitoite/testdata/types/refinement-o069-set.bnt) | `check`／終了 2／E0401 | 10 | `.bnt` +7/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-o069-standard-signature.bnt](../../../../../crates/benitoite/testdata/types/refinement-o069-standard-signature.bnt) | `check`／終了 2／E0474 | 10 | `.bnt` +7/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-partial-placeholder.bnt](../../../../../crates/benitoite/testdata/types/refinement-partial-placeholder.bnt) | `check`／終了 2／E0476／01-02 Placeholders for partial application | 11 | `.bnt` +8/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-pending-obligation.bnt](../../../../../crates/benitoite/testdata/types/refinement-pending-obligation.bnt) | `check`／終了 2／E0474 | 10 | `.bnt` +7/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-unknown-function-accepted.bnt](../../../../../crates/benitoite/testdata/types/refinement-unknown-function-accepted.bnt) | `check`／終了 0 | 6 | `.bnt` +4/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-unknown-function-rejected.bnt](../../../../../crates/benitoite/testdata/types/refinement-unknown-function-rejected.bnt) | `check`／終了 2／E0469 | 9 | `.bnt` +6/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-width-implicit-accepted.bnt](../../../../../crates/benitoite/testdata/types/refinement-width-implicit-accepted.bnt) | `check`／終了 0 | 6 | `.bnt` +4/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/refinement-width-implicit-rejected.bnt](../../../../../crates/benitoite/testdata/types/refinement-width-implicit-rejected.bnt) | `check`／終了 2／E0401 | 9 | `.bnt` +6/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/rem_operands.bnt](../../../../../crates/benitoite/testdata/types/rem_operands.bnt) | `check`／終了 2／E0401／01-06 Operator typing | 8 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/returned-binding-mismatch.bnt](../../../../../crates/benitoite/testdata/types/returned-binding-mismatch.bnt) | `check`／終了 2／E0401／01-06 Function types and effects | 24 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/scope-effect-at-help.bnt](../../../../../crates/benitoite/testdata/types/scope-effect-at-help.bnt) | `check`／終了 2／E0519／01-07 Closed scope arguments | 26 | `.bnt` +22/−0、`.diag.json` +2/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/scope-legacy-at-help.bnt](../../../../../crates/benitoite/testdata/types/scope-legacy-at-help.bnt) | `check`／終了 2／E0459, E0460, E0462／01-07 Closed scope arguments | 21 | `.bnt` +13/−0、`.diag.json` +6/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/scope-legacy-at-index.bnt](../../../../../crates/benitoite/testdata/types/scope-legacy-at-index.bnt) | `check`／終了 2／E0520／01-07 Closed scope arguments | 16 | `.bnt` +12/−0、`.diag.json` +2/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/scope-rule-undetermined.bnt](../../../../../crates/benitoite/testdata/types/scope-rule-undetermined.bnt) | `check`／終了 2／E0519／01-07 Closed scope arguments | 12 | `.bnt` +9/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/scope-widen-undetermined.bnt](../../../../../crates/benitoite/testdata/types/scope-widen-undetermined.bnt) | `check`／終了 2／E0519／01-07 Closed scope arguments | 13 | `.bnt` +10/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/string_plus_int.bnt](../../../../../crates/benitoite/testdata/types/string_plus_int.bnt) | `check`／終了 2／E0401／01-06 Operator typing、01-04 String、01-04 Type conversions | 17 | `.bnt` +2/−2、`.diag.json` +3/−3 |
| [crates/benitoite/testdata/types/todo178-alias-after.bnt](../../../../../crates/benitoite/testdata/types/todo178-alias-after.bnt) | `check`／終了 2／E0410／01-06 Type aliases (first release) | 14 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/todo178-alias-annotation.bnt](../../../../../crates/benitoite/testdata/types/todo178-alias-annotation.bnt) | `check`／終了 2／E0410／01-06 Type aliases (first release) | 14 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/todo178-alias-before.bnt](../../../../../crates/benitoite/testdata/types/todo178-alias-before.bnt) | `check`／終了 2／E0410／01-06 Type aliases (first release) | 14 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/todo178-alias-independent.bnt](../../../../../crates/benitoite/testdata/types/todo178-alias-independent.bnt) | `check`／終了 2／E0401, E0410／01-06 Type aliases (first release) | 15 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/types/todo178-const-budget.bnt](../../../../../crates/benitoite/testdata/types/todo178-const-budget.bnt) | `check`／終了 2／E0435, W0402／01-06 Constant types (first release) | 31 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/types/todo178-e0439-handle-body.bnt](../../../../../crates/benitoite/testdata/types/todo178-e0439-handle-body.bnt) | `check`／終了 2／E0439／01-06 Terminating statements | 18 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/todo178-e0439-handle-clause.bnt](../../../../../crates/benitoite/testdata/types/todo178-e0439-handle-clause.bnt) | `check`／終了 2／E0439／01-06 Terminating statements | 17 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/todo178-e0439-once.bnt](../../../../../crates/benitoite/testdata/types/todo178-e0439-once.bnt) | `check`／終了 2／E0439／01-06 Terminating statements | 11 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/todo178-e0439-try-match.bnt](../../../../../crates/benitoite/testdata/types/todo178-e0439-try-match.bnt) | `check`／終了 2／E0439／01-06 Terminating statements | 16 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/todo178-placeholder-return-error.bnt](../../../../../crates/benitoite/testdata/types/todo178-placeholder-return-error.bnt) | `check`／終了 2／E0401／01-02 Placeholders for partial application | 14 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/types/todo178-placeholder-return-run.bnt](../../../../../crates/benitoite/testdata/types/todo178-placeholder-return-run.bnt) | `run`／終了 0／01-02 Placeholders for partial application | 23 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/types/todo178-placeholder-try-error.bnt](../../../../../crates/benitoite/testdata/types/todo178-placeholder-try-error.bnt) | `check`／終了 2／E0441／01-02 Placeholders for partial application | 15 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/types/todo178-placeholder-try-run.bnt](../../../../../crates/benitoite/testdata/types/todo178-placeholder-try-run.bnt) | `run`／終了 0／01-02 Placeholders for partial application | 21 | `.bnt` +1/−1 |
| [crates/benitoite/testdata/types/too_many_effect_vars.bnt](../../../../../crates/benitoite/testdata/types/too_many_effect_vars.bnt) | `check`／終了 2／E0417／01-06 Function types and effects | 11 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/trait-proof-steps.bnt](../../../../../crates/benitoite/testdata/types/trait-proof-steps.bnt) | `check`／終了 2／E0802 | 15 | `.bnt` +12/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/types/type_arg_count.bnt](../../../../../crates/benitoite/testdata/types/type_arg_count.bnt) | `check`／終了 2／E0410, E0426／01-05 Type declarations | 16 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/types/type_no_ctors.bnt](../../../../../crates/benitoite/testdata/types/type_no_ctors.bnt) | `check`／終了 2／E0411／01-05 Type declarations | 10 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/types/undetermined.bnt](../../../../../crates/benitoite/testdata/types/undetermined.bnt) | `check`／終了 2／E0407／01-06 Operator typing | 12 | `.bnt` +1/−1、`.diag.json` +1/−1 |

### warnings（17 件）

警告の符号と位置。

| ケース | 契約・期待 | 行数 | 変更ファイルの差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/warnings/c11-arithmetic.bnt](../../../../../crates/benitoite/testdata/warnings/c11-arithmetic.bnt) | `check`／終了 0／W0401, W0402／01-06 Operator typing | 9 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/warnings/c11-check-allowed.bnt](../../../../../crates/benitoite/testdata/warnings/c11-check-allowed.bnt) | `check`／終了 0／W0301／01-02 Attributes (first release) | 24 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/warnings/c11-check-denied.bnt](../../../../../crates/benitoite/testdata/warnings/c11-check-denied.bnt) | `check`／終了 2／W0301／01-02 Attributes (first release) | 26 | `.bnt` +1/−1、`.diag.json` +1/−1 |
| [crates/benitoite/testdata/warnings/c11-duplicate-keys.bnt](../../../../../crates/benitoite/testdata/warnings/c11-duplicate-keys.bnt) | `check`／終了 0／W0403／01-06 Key types (first release) | 11 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/warnings/c11-mixed-count.bnt](../../../../../crates/benitoite/testdata/warnings/c11-mixed-count.bnt) | `check`／終了 2／E0401, W0301／01-02 Attributes (first release) | 35 | `.bnt` +1/−1、`.diag.json` +2/−2 |
| [crates/benitoite/testdata/warnings/w0405-dynamic.bnt](../../../../../crates/benitoite/testdata/warnings/w0405-dynamic.bnt) | `check`／終了 0／W0405／01-07 Closed scope arguments | 30 | `.bnt` +12/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0、`.text.stderr` +15/−0 |
| [crates/benitoite/testdata/warnings/w0405-dynamic-denied.bnt](../../../../../crates/benitoite/testdata/warnings/w0405-dynamic-denied.bnt) | `check`／終了 2／W0405／01-07 Closed scope arguments | 32 | `.bnt` +12/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0、`.options` +1/−0、`.text.stderr` +16/−0 |
| [crates/benitoite/testdata/warnings/w0405-effect.bnt](../../../../../crates/benitoite/testdata/warnings/w0405-effect.bnt) | `check`／終了 0／W0405／01-07 Closed scope arguments | 21 | `.bnt` +8/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0、`.text.stderr` +10/−0 |
| [crates/benitoite/testdata/warnings/w0405-effect-denied.bnt](../../../../../crates/benitoite/testdata/warnings/w0405-effect-denied.bnt) | `check`／終了 2／W0405／01-07 Closed scope arguments | 23 | `.bnt` +8/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0、`.options` +1/−0、`.text.stderr` +11/−0 |
| [crates/benitoite/testdata/warnings/w0405-type.bnt](../../../../../crates/benitoite/testdata/warnings/w0405-type.bnt) | `check`／終了 0／W0405／01-07 Closed scope arguments | 21 | `.bnt` +8/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0、`.text.stderr` +10/−0 |
| [crates/benitoite/testdata/warnings/w0405-type-denied.bnt](../../../../../crates/benitoite/testdata/warnings/w0405-type-denied.bnt) | `check`／終了 2／W0405／01-07 Closed scope arguments | 23 | `.bnt` +8/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0、`.options` +1/−0、`.text.stderr` +11/−0 |
| [crates/benitoite/testdata/warnings/w0406-bad-pattern.bnt](../../../../../crates/benitoite/testdata/warnings/w0406-bad-pattern.bnt) | `check`／終了 2／E0459／01-07 Closed scope arguments | 11 | `.bnt` +8/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/warnings/w0406-bad-target.bnt](../../../../../crates/benitoite/testdata/warnings/w0406-bad-target.bnt) | `check`／終了 2／E0460／01-07 Closed scope arguments | 11 | `.bnt` +8/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/warnings/w0406-not-shown.bnt](../../../../../crates/benitoite/testdata/warnings/w0406-not-shown.bnt) | `check`／終了 0／01-07 Closed scope arguments | 19 | `.bnt` +17/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/warnings/w0406-outside.bnt](../../../../../crates/benitoite/testdata/warnings/w0406-outside.bnt) | `check`／終了 2／E0462／01-07 Closed scope arguments | 11 | `.bnt` +8/−0、`.diag.json` +1/−0、`.exit` +1/−0、`.mode` +1/−0 |
| [crates/benitoite/testdata/warnings/w0406-path-bases.bnt](../../../../../crates/benitoite/testdata/warnings/w0406-path-bases.bnt) | `check`／終了 0／W0406／01-07 Closed scope arguments | 52 | `.bnt` +11/−0、`.diag.json` +3/−0、`.exit` +1/−0、`.mode` +1/−0、`.text.stderr` +36/−0 |
| [crates/benitoite/testdata/warnings/w0406-path-bases-denied.bnt](../../../../../crates/benitoite/testdata/warnings/w0406-path-bases-denied.bnt) | `check`／終了 2／W0406／01-07 Closed scope arguments | 56 | `.bnt` +11/−0、`.diag.json` +3/−0、`.exit` +1/−0、`.mode` +1/−0、`.options` +1/−0、`.text.stderr` +39/−0 |

### ケースとは別に数えた入力・説明

.mode のあるケースに直接対応しない入力を挙げる。区間の参照表は CLI ゴールデンではない。標準ライブラリ代替の WASM ソースも単独のゴールデンには数えない。

| ファイル | 境界 | 行数 | 差分 |
| --- | --- | --- | --- |
| [crates/benitoite/testdata/acceptance/INDEX.md](../../../../../crates/benitoite/testdata/acceptance/INDEX.md) | ゴールデンの入力の説明 | 26 | +6/−6 |
| [crates/benitoite/testdata/external/README.md](../../../../../crates/benitoite/testdata/external/README.md) | ゴールデンの入力の説明 | 80 | +8/−0 |
| [crates/benitoite/testdata/interval-budget/README.md](../../../../../crates/benitoite/testdata/interval-budget/README.md) | 区間の予算・独立期待 | 43 | +1/−1 |
| [crates/benitoite/testdata/interval-budget/body.tsv](../../../../../crates/benitoite/testdata/interval-budget/body.tsv) | 区間の予算・独立期待 | 19283 | +1/−1 |
| [crates/benitoite/testdata/interval-budget/budget-reference.lean](../../../../../crates/benitoite/testdata/interval-budget/budget-reference.lean) | 区間の予算・独立期待 | 413 | +2/−2 |
| [crates/benitoite/testdata/interval-budget/regenerate-reference.py](../../../../../crates/benitoite/testdata/interval-budget/regenerate-reference.py) | 区間の予算・独立期待 | 132 | +2/−2 |
| [crates/benitoite/testdata/interval-budget/summary-reference.lean](../../../../../crates/benitoite/testdata/interval-budget/summary-reference.lean) | 区間の予算・独立期待 | 173 | +1/−1 |
| [crates/benitoite/testdata/interval-budget/summary.tsv](../../../../../crates/benitoite/testdata/interval-budget/summary.tsv) | 区間の予算・独立期待 | 6305 | +1/−1 |
| [crates/benitoite/testdata/interval-budget/whole.tsv](../../../../../crates/benitoite/testdata/interval-budget/whole.tsv) | 区間の予算・独立期待 | 6305 | +1/−1 |
| [crates/benitoite/testdata/packages/libraries.files/wasm-hash/Digest.bnt](../../../../../crates/benitoite/testdata/packages/libraries.files/wasm-hash/Digest.bnt) | パッケージ・WASM の準備 | 13 | +1/−1 |
| [crates/benitoite/testdata/packages/libraries.files/wasm-hash/rust/src/lib.rs](../../../../../crates/benitoite/testdata/packages/libraries.files/wasm-hash/rust/src/lib.rs) | パッケージ・WASM の準備 | 19 | +1/−1 |
| [crates/benitoite/testdata/packages/libraries.files/wasm-json/Codec.bnt](../../../../../crates/benitoite/testdata/packages/libraries.files/wasm-json/Codec.bnt) | パッケージ・WASM の準備 | 51 | +1/−1 |
| [crates/benitoite/testdata/packages/libraries.files/wasm-json/Nodes.bnt](../../../../../crates/benitoite/testdata/packages/libraries.files/wasm-json/Nodes.bnt) | パッケージ・WASM の準備 | 110 | +1/−1 |
| [crates/benitoite/testdata/packages/libraries.files/wasm-json/rust/src/lib.rs](../../../../../crates/benitoite/testdata/packages/libraries.files/wasm-json/rust/src/lib.rs) | パッケージ・WASM の準備 | 671 | +1/−1 |
| [crates/benitoite/testdata/packages/libraries.files/wasm-regex/Pattern.bnt](../../../../../crates/benitoite/testdata/packages/libraries.files/wasm-regex/Pattern.bnt) | パッケージ・WASM の準備 | 68 | +1/−1 |
| [crates/benitoite/testdata/packages/libraries.files/wasm-regex/Raw.bnt](../../../../../crates/benitoite/testdata/packages/libraries.files/wasm-regex/Raw.bnt) | パッケージ・WASM の準備 | 48 | +1/−1 |
| [crates/benitoite/testdata/packages/libraries.files/wasm-regex/rust/src/lib.rs](../../../../../crates/benitoite/testdata/packages/libraries.files/wasm-regex/rust/src/lib.rs) | パッケージ・WASM の準備 | 140 | +1/−1 |

<a id="audit-formal"></a>

## 付録 C　交換、台帳、形式化の例

この付録ではファイルを数える。Lean の例は例・表明の行番号と宣言名を併記する。Examples 系では同じファイル内の対照も引けるよう現在の例を示す。端末に出る判定と証明の言明は同じ契約ではない。Examples 系以外に例の形を持つファイルも挙げたが、そのファイルの差分が例の変更とは限らない。Rust の交換の関数は付録 A にあり、ここに重ねて数えない。

### Rust 側の交換・統合用の入力と Python の読者（147 ファイル）

| ファイル | 契約・入口または例 | 行数 | 差分 |
| --- | --- | --- | --- |
| [crates/benitoite/tests/desugar_export/at-entry/absolute.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/absolute.bnt) | 入力プログラムと対応する期待 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/alias-counterpart.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/alias-counterpart.bnt) | 入力プログラムと対応する期待 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/alias.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/alias.bnt) | 入力プログラムと対応する期待 | 9 | +9/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/based-projection.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/based-projection.bnt) | 入力プログラムと対応する期待 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/based-widen.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/based-widen.bnt) | 入力プログラムと対応する期待 | 13 | +13/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/based.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/based.bnt) | 入力プログラムと対応する期待 | 5 | +5/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/budget-at-limit.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/budget-at-limit.bnt) | 上限・打ち切り・計数 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/budget-past-limit.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/budget-past-limit.bnt) | 上限・打ち切り・計数 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/budget-whole-inner.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/budget-whole-inner.bnt) | 上限・打ち切り・計数 | 17 | +17/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/captured-counterpart.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/captured-counterpart.bnt) | 入力プログラムと対応する期待 | 14 | +14/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/captured.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/captured.bnt) | 入力プログラムと対応する期待 | 14 | +14/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/cases.json](../../../../../crates/benitoite/tests/desugar_export/at-entry/cases.json) | ファイル名が指す比較入力・期待／読者 | 452 | +452/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/clause-argument-counterpart.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/clause-argument-counterpart.bnt) | 入力プログラムと対応する期待 | 23 | +23/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/clause-argument.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/clause-argument.bnt) | 入力プログラムと対応する期待 | 23 | +23/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/clause-top.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/clause-top.bnt) | 入力プログラムと対応する期待 | 13 | +13/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/clause-variable.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/clause-variable.bnt) | 入力プログラムと対応する期待 | 23 | +23/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/ctor-lambda-in-with.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/ctor-lambda-in-with.bnt) | 入力プログラムと対応する期待 | 19 | +19/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/different-base-counterpart.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/different-base-counterpart.bnt) | 入力プログラムと対応する期待 | 9 | +9/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/different-base.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/different-base.bnt) | 入力プログラムと対応する期待 | 9 | +9/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/expression-binary.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/expression-binary.bnt) | 入力プログラムと対応する期待 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/expression-constructor.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/expression-constructor.bnt) | 入力プログラムと対応する期待 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/expression-interpolation.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/expression-interpolation.bnt) | 入力プログラムと対応する期待 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/expression-lambda.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/expression-lambda.bnt) | 入力プログラムと対応する期待 | 16 | +16/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/expression-list.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/expression-list.bnt) | 入力プログラムと対応する期待 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/expression-match.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/expression-match.bnt) | 入力プログラムと対応する期待 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/expression-pipe.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/expression-pipe.bnt) | 入力プログラムと対応する期待 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/expression-record.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/expression-record.bnt) | 入力プログラムと対応する期待 | 11 | +11/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/expression-try.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/expression-try.bnt) | 入力プログラムと対応する期待 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/legacy-dynamic.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/legacy-dynamic.bnt) | 入力プログラムと対応する期待 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/legacy-expression.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/legacy-expression.bnt) | 入力プログラムと対応する期待 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/legacy-known-based-counterpart.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/legacy-known-based-counterpart.bnt) | 入力プログラムと対応する期待 | 10 | +10/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/legacy-known-based.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/legacy-known-based.bnt) | 入力プログラムと対応する期待 | 10 | +10/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/legacy-relative-counterpart.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/legacy-relative-counterpart.bnt) | 入力プログラムと対応する期待 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/legacy-relative.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/legacy-relative.bnt) | 入力プログラムと対応する期待 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/legacy-request.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/legacy-request.bnt) | 入力プログラムと対応する期待 | 13 | +13/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/legacy-widen-counterpart.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/legacy-widen-counterpart.bnt) | 入力プログラムと対応する期待 | 13 | +13/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/legacy-widen.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/legacy-widen.bnt) | 入力プログラムと対応する期待 | 13 | +13/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/range-fixed-counterpart.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/range-fixed-counterpart.bnt) | 入力プログラムと対応する期待 | 9 | +9/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/range-fixed.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/range-fixed.bnt) | 入力プログラムと対応する期待 | 9 | +9/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/range-header.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/range-header.bnt) | 入力プログラムと対応する期待 | 7 | +7/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/range-minimal.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/range-minimal.bnt) | 入力プログラムと対応する期待 | 4 | +4/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/range-other-counterpart.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/range-other-counterpart.bnt) | 入力プログラムと対応する期待 | 9 | +9/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/range-other.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/range-other.bnt) | 入力プログラムと対応する期待 | 9 | +9/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/range-param-top-widen.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/range-param-top-widen.bnt) | 入力プログラムと対応する期待 | 5 | +5/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/range-param-top.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/range-param-top.bnt) | 入力プログラムと対応する期待 | 4 | +4/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/range-param-var.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/range-param-var.bnt) | 入力プログラムと対応する期待 | 4 | +4/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/range-variable.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/range-variable.bnt) | 入力プログラムと対応する期待 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/range-widen.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/range-widen.bnt) | 入力プログラムと対応する期待 | 12 | +12/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/reverse-widen-counterpart.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/reverse-widen-counterpart.bnt) | 入力プログラムと対応する期待 | 9 | +9/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/reverse-widen.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/reverse-widen.bnt) | 入力プログラムと対応する期待 | 9 | +9/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/secrets.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/secrets.bnt) | 入力プログラムと対応する期待 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/success-mismatch-counterpart.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/success-mismatch-counterpart.bnt) | 入力プログラムと対応する期待 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/success-mismatch.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/success-mismatch.bnt) | 入力プログラムと対応する期待 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/unknown-counterpart.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/unknown-counterpart.bnt) | 入力プログラムと対応する期待 | 4 | +4/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/unknown.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/unknown.bnt) | 入力プログラムと対応する期待 | 4 | +4/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/walk-call-arg.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/walk-call-arg.bnt) | 入力プログラムと対応する期待 | 22 | +22/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/walk-ctor-arg.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/walk-ctor-arg.bnt) | 入力プログラムと対応する期待 | 19 | +19/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/walk-partial.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/walk-partial.bnt) | 入力プログラムと対応する期待 | 22 | +22/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/walk-resume.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/walk-resume.bnt) | 入力プログラムと対応する期待 | 21 | +21/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/with-at-value.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/with-at-value.bnt) | 入力プログラムと対応する期待 | 20 | +20/−0 |
| [crates/benitoite/tests/desugar_export/at-entry/with-in-list.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/with-in-list.bnt) | 入力プログラムと対応する期待 | 27 | +27/−0 |
| [crates/benitoite/tests/desugar_export/batch3/manifest.json](../../../../../crates/benitoite/tests/desugar_export/batch3/manifest.json) | ファイル名が指す比較入力・期待／読者 | 15 | +3/−2 |
| [crates/benitoite/tests/desugar_export/check_at.py](../../../../../crates/benitoite/tests/desugar_export/check_at.py) | ファイル名が指す比較入力・期待／読者 | 381 | +381/−0 |
| [crates/benitoite/tests/desugar_export/check_batch3.py](../../../../../crates/benitoite/tests/desugar_export/check_batch3.py) | ファイル名が指す比較入力・期待／読者 | 270 | +118/−31 |
| [crates/benitoite/tests/desugar_export/check_failure.py](../../../../../crates/benitoite/tests/desugar_export/check_failure.py) | ファイル名が指す比較入力・期待／読者 | 72 | +7/−2 |
| [crates/benitoite/tests/desugar_export/check_named.py](../../../../../crates/benitoite/tests/desugar_export/check_named.py) | 宣言名・引数名・交換の鍵 | 1253 | +861/−211 |
| [crates/benitoite/tests/desugar_export/connection-dependent.bnt](../../../../../crates/benitoite/tests/desugar_export/connection-dependent.bnt) | 入力プログラムと対応する期待 | 8 | +8/−0 |
| [crates/benitoite/tests/desugar_export/connection-proof-rejected.bnt](../../../../../crates/benitoite/tests/desugar_export/connection-proof-rejected.bnt) | 証明・上限・判定 | 3 | +3/−0 |
| [crates/benitoite/tests/desugar_export/connection-proof.bnt](../../../../../crates/benitoite/tests/desugar_export/connection-proof.bnt) | 証明・上限・判定 | 3 | +3/−0 |
| [crates/benitoite/tests/desugar_export/connection-return-u64.bnt](../../../../../crates/benitoite/tests/desugar_export/connection-return-u64.bnt) | 入力プログラムと対応する期待 | 3 | +3/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/argument-bare.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/argument-bare.bnt) | 入力プログラムと対応する期待 | 5 | +6/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/argument-paren-bad.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/argument-paren-bad.bnt) | 入力プログラムと対応する期待 | 5 | +6/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/argument-paren.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/argument-paren.bnt) | 入力プログラムと対応する期待 | 5 | +6/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/cases.json](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/cases.json) | ファイル名が指す比較入力・期待／読者 | 337 | +337/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/contravariant-open-range-forward.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/contravariant-open-range-forward.bnt) | 入力プログラムと対応する期待 | 7 | +7/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/contravariant-paren-head-counterpart.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/contravariant-paren-head-counterpart.bnt) | 入力プログラムと対応する期待 | 8 | +9/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/contravariant-paren-head.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/contravariant-paren-head.bnt) | 入力プログラムと対応する期待 | 8 | +9/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/contravariant-value-bad.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/contravariant-value-bad.bnt) | 入力プログラムと対応する期待 | 2 | +3/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/contravariant-value.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/contravariant-value.bnt) | 入力プログラムと対応する期待 | 2 | +3/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/controls.json](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/controls.json) | ファイル名が指す比較入力・期待／読者 | 46 | +46/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/length-lower-bound.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/length-lower-bound.bnt) | 入力プログラムと対応する期待 | 9 | +9/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/length-paren-head-counterpart.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/length-paren-head-counterpart.bnt) | 入力プログラムと対応する期待 | 5 | +6/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/length-paren-head.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/length-paren-head.bnt) | 入力プログラムと対応する期待 | 5 | +6/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/list-at-bare.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/list-at-bare.bnt) | 入力プログラムと対応する期待 | 3 | +4/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/list-at-indirect.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/list-at-indirect.bnt) | 入力プログラムと対応する期待 | 4 | +5/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/list-at-nested.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/list-at-nested.bnt) | 入力プログラムと対応する期待 | 3 | +4/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/list-at-outside.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/list-at-outside.bnt) | 入力プログラムと対応する期待 | 3 | +4/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/list-at-paren-head.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/list-at-paren-head.bnt) | 入力プログラムと対応する期待 | 3 | +4/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/mixed-lambda-bounds.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/mixed-lambda-bounds.bnt) | 入力プログラムと対応する期待 | 12 | +12/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/mixed-lambda-list-parameter.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/mixed-lambda-list-parameter.bnt) | 入力プログラムと対応する期待 | 12 | +12/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/mixed-lambda-nonconstant.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/mixed-lambda-nonconstant.bnt) | 入力プログラムと対応する期待 | 9 | +9/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/mixed-lambda-plain-counterpart.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/mixed-lambda-plain-counterpart.bnt) | 入力プログラムと対応する期待 | 12 | +12/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/mixed-lambda-plain.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/mixed-lambda-plain.bnt) | 入力プログラムと対応する期待 | 12 | +12/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/mixed-lambda-refined.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/mixed-lambda-refined.bnt) | 入力プログラムと対応する期待 | 12 | +12/−0 |
| [crates/benitoite/tests/desugar_export/entry-acceptance/range-f2.bnt](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/range-f2.bnt) | 入力プログラムと対応する期待 | 10 | +10/−0 |
| [crates/benitoite/tests/desugar_export/exchange-manifest.json](../../../../../crates/benitoite/tests/desugar_export/exchange-manifest.json) | 各比較群の入力と交換の版・経路 | 28577 | +2648/−1327 |
| [crates/benitoite/tests/desugar_export/external-deep.bnt](../../../../../crates/benitoite/tests/desugar_export/external-deep.bnt) | 入力プログラムと対応する期待 | 32 | +32/−0 |
| [crates/benitoite/tests/desugar_export/external-deep.wat](../../../../../crates/benitoite/tests/desugar_export/external-deep.wat) | ファイル名が指す比較入力・期待／読者 | 28 | +28/−0 |
| [crates/benitoite/tests/desugar_export/fixtures/alias-range-atom-order.bnt](../../../../../crates/benitoite/tests/desugar_export/fixtures/alias-range-atom-order.bnt) | 入力プログラムと対応する期待 | 20 | +20/−0 |
| [crates/benitoite/tests/desugar_export/fixtures/alias-range-effect-set.bnt](../../../../../crates/benitoite/tests/desugar_export/fixtures/alias-range-effect-set.bnt) | 効果と契約 | 37 | +37/−0 |
| [crates/benitoite/tests/desugar_export/fixtures/alias-range-single-atom.bnt](../../../../../crates/benitoite/tests/desugar_export/fixtures/alias-range-single-atom.bnt) | 入力プログラムと対応する期待 | 19 | +19/−0 |
| [crates/benitoite/tests/desugar_export/fixtures/alias-range-type-argument.bnt](../../../../../crates/benitoite/tests/desugar_export/fixtures/alias-range-type-argument.bnt) | 入力プログラムと対応する期待 | 20 | +20/−0 |
| [crates/benitoite/tests/desugar_export/interval/README.md](../../../../../crates/benitoite/tests/desugar_export/interval/README.md) | 区間と警告位置 | 117 | +11/−11 |
| [crates/benitoite/tests/desugar_export/interval/check-manifest.py](../../../../../crates/benitoite/tests/desugar_export/interval/check-manifest.py) | 区間と警告位置 | 145 | +62/−83 |
| [crates/benitoite/tests/desugar_export/interval/prepare-range.py](../../../../../crates/benitoite/tests/desugar_export/interval/prepare-range.py) | 区間と警告位置 | 97 | +5/−3 |
| [crates/benitoite/tests/desugar_export/interval/range-expectations.json](../../../../../crates/benitoite/tests/desugar_export/interval/range-expectations.json) | 区間の型・警告・実行の比較 | 446 | +1/−1 |
| [crates/benitoite/tests/desugar_export/interval/range.bnt](../../../../../crates/benitoite/tests/desugar_export/interval/range.bnt) | 区間と警告位置 | 268 | +30/−30 |
| [crates/benitoite/tests/desugar_export/interval/rangeAllArms.bnt](../../../../../crates/benitoite/tests/desugar_export/interval/rangeAllArms.bnt) | 区間と警告位置 | 7 | +1/−1 |
| [crates/benitoite/tests/desugar_export/interval/rangeDynamic.bnt](../../../../../crates/benitoite/tests/desugar_export/interval/rangeDynamic.bnt) | 区間と警告位置 | 6 | +1/−1 |
| [crates/benitoite/tests/desugar_export/interval/rangeIncrement.bnt](../../../../../crates/benitoite/tests/desugar_export/interval/rangeIncrement.bnt) | 区間と警告位置 | 6 | +1/−1 |
| [crates/benitoite/tests/desugar_export/interval/rangeSaved.bnt](../../../../../crates/benitoite/tests/desugar_export/interval/rangeSaved.bnt) | 区間と警告位置 | 7 | +1/−1 |
| [crates/benitoite/tests/desugar_export/interval/rangeValue.bnt](../../../../../crates/benitoite/tests/desugar_export/interval/rangeValue.bnt) | 区間と警告位置 | 3 | +1/−1 |
| [crates/benitoite/tests/desugar_export/interval/vm-range.bnt](../../../../../crates/benitoite/tests/desugar_export/interval/vm-range.bnt) | 区間と警告位置 | 33 | +2/−2 |
| [crates/benitoite/tests/desugar_export/match-result-annotations.bnt](../../../../../crates/benitoite/tests/desugar_export/match-result-annotations.bnt) | 入力プログラムと対応する期待 | 227 | +227/−0 |
| [crates/benitoite/tests/desugar_export/range-budget/expected.json](../../../../../crates/benitoite/tests/desugar_export/range-budget/expected.json) | 上限・打ち切り・計数 | 193 | +1/−1 |
| [crates/benitoite/tests/desugar_export/range-sources/contract-counterparts/expected.json](../../../../../crates/benitoite/tests/desugar_export/range-sources/contract-counterparts/expected.json) | ファイル名が指す比較入力・期待／読者 | 44 | +1/−1 |
| [crates/benitoite/tests/desugar_export/range-sources/expected.json](../../../../../crates/benitoite/tests/desugar_export/range-sources/expected.json) | ファイル名が指す比較入力・期待／読者 | 622 | +11/−4 |
| [crates/benitoite/tests/desugar_export/refined-constant.bnt](../../../../../crates/benitoite/tests/desugar_export/refined-constant.bnt) | 入力プログラムと対応する期待 | 10 | +10/−0 |
| [crates/benitoite/tests/desugar_export/refined-positions.bnt](../../../../../crates/benitoite/tests/desugar_export/refined-positions.bnt) | 入力プログラムと対応する期待 | 53 | +53/−0 |
| [crates/benitoite/tests/desugar_export/refinement-cases.json](../../../../../crates/benitoite/tests/desugar_export/refinement-cases.json) | ファイル名が指す比較入力・期待／読者 | 3015 | +3015/−0 |
| [crates/benitoite/tests/desugar_export/routing-manifest.json](../../../../../crates/benitoite/tests/desugar_export/routing-manifest.json) | 入力から比較対象と対象外の理由への対応 | 24964 | +3884/−2120 |
| [crates/benitoite/tests/desugar_export/scope-tables-expected.json](../../../../../crates/benitoite/tests/desugar_export/scope-tables-expected.json) | 範囲の表と正規形、静的被覆の結果 | 1284 | +229/−15 |
| [crates/benitoite/tests/fixtures/constant-proof-steps/dependency/dep/Values.bnt](../../../../../crates/benitoite/tests/fixtures/constant-proof-steps/dependency/dep/Values.bnt) | 証明・上限・判定 | 2 | +2/−0 |
| [crates/benitoite/tests/fixtures/constant-proof-steps/dependency/dep/package.bnt](../../../../../crates/benitoite/tests/fixtures/constant-proof-steps/dependency/dep/package.bnt) | 証明・上限・判定 | 3 | +3/−0 |
| [crates/benitoite/tests/fixtures/constant-proof-steps/dependency/main.bnt](../../../../../crates/benitoite/tests/fixtures/constant-proof-steps/dependency/main.bnt) | 証明・上限・判定 | 10 | +10/−0 |
| [crates/benitoite/tests/fixtures/constant-proof-steps/dependency/package.bnt](../../../../../crates/benitoite/tests/fixtures/constant-proof-steps/dependency/package.bnt) | 証明・上限・判定 | 6 | +6/−0 |
| [crates/benitoite/tests/fixtures/constant-proof-steps/partial-application.bnt](../../../../../crates/benitoite/tests/fixtures/constant-proof-steps/partial-application.bnt) | 証明・上限・判定 | 28 | +28/−0 |
| [crates/benitoite/tests/fixtures/constant-proof-steps/single.bnt](../../../../../crates/benitoite/tests/fixtures/constant-proof-steps/single.bnt) | 証明・上限・判定 | 12 | +12/−0 |
| [crates/benitoite/tests/fixtures/formal-check/README.md](../../../../../crates/benitoite/tests/fixtures/formal-check/README.md) | ファイル名が指す比較入力・期待／読者 | 8 | +8/−0 |
| [crates/benitoite/tests/fixtures/formal-check/bindvar/v01-literal.bnt](../../../../../crates/benitoite/tests/fixtures/formal-check/bindvar/v01-literal.bnt) | 入力プログラムと対応する期待 | 20 | +20/−0 |
| [crates/benitoite/tests/fixtures/formal-check/bindvar/v02-annotated.bnt](../../../../../crates/benitoite/tests/fixtures/formal-check/bindvar/v02-annotated.bnt) | 入力プログラムと対応する期待 | 20 | +20/−0 |
| [crates/benitoite/tests/fixtures/formal-check/bindvar/v03-arith.bnt](../../../../../crates/benitoite/tests/fixtures/formal-check/bindvar/v03-arith.bnt) | 入力プログラムと対応する期待 | 20 | +20/−0 |
| [crates/benitoite/tests/fixtures/formal-check/bindvar/v04-alias.bnt](../../../../../crates/benitoite/tests/fixtures/formal-check/bindvar/v04-alias.bnt) | 入力プログラムと対応する期待 | 21 | +21/−0 |
| [crates/benitoite/tests/fixtures/formal-check/bindvar/v05-negative.bnt](../../../../../crates/benitoite/tests/fixtures/formal-check/bindvar/v05-negative.bnt) | 入力プログラムと対応する期待 | 20 | +20/−0 |
| [crates/benitoite/tests/fixtures/formal-check/bindvar/v06-boolean.bnt](../../../../../crates/benitoite/tests/fixtures/formal-check/bindvar/v06-boolean.bnt) | 入力プログラムと対応する期待 | 20 | +20/−0 |
| [crates/benitoite/tests/fixtures/formal-check/bindvar/v07-shadow.bnt](../../../../../crates/benitoite/tests/fixtures/formal-check/bindvar/v07-shadow.bnt) | 入力プログラムと対応する期待 | 21 | +21/−0 |
| [crates/benitoite/tests/fixtures/formal-check/bindvar/v08-direct.bnt](../../../../../crates/benitoite/tests/fixtures/formal-check/bindvar/v08-direct.bnt) | 入力プログラムと対応する期待 | 19 | +19/−0 |
| [crates/benitoite/tests/fixtures/formal-check/expected.json](../../../../../crates/benitoite/tests/fixtures/formal-check/expected.json) | ファイル名が指す比較入力・期待／読者 | 29 | +29/−0 |
| [crates/benitoite/tests/fixtures/formal-check/list-length-premise.json](../../../../../crates/benitoite/tests/fixtures/formal-check/list-length-premise.json) | ファイル名が指す比較入力・期待／読者 | 137 | +137/−0 |
| [crates/benitoite/tests/fixtures/formal-check/settings-entry/deps/dep/Limits.bnt](../../../../../crates/benitoite/tests/fixtures/formal-check/settings-entry/deps/dep/Limits.bnt) | 入力プログラムと対応する期待 | 3 | +3/−0 |
| [crates/benitoite/tests/fixtures/formal-check/settings-entry/deps/dep/package.bnt](../../../../../crates/benitoite/tests/fixtures/formal-check/settings-entry/deps/dep/package.bnt) | 入力プログラムと対応する期待 | 3 | +3/−0 |
| [crates/benitoite/tests/fixtures/formal-check/settings-entry/main.bnt](../../../../../crates/benitoite/tests/fixtures/formal-check/settings-entry/main.bnt) | 入力プログラムと対応する期待 | 17 | +17/−0 |
| [crates/benitoite/tests/fixtures/formal-check/settings-entry/package.bnt](../../../../../crates/benitoite/tests/fixtures/formal-check/settings-entry/package.bnt) | 入力プログラムと対応する期待 | 6 | +6/−0 |
| [crates/benitoite/tests/fixtures/formal-check/settings-methods/deps/dep/Limits.bnt](../../../../../crates/benitoite/tests/fixtures/formal-check/settings-methods/deps/dep/Limits.bnt) | 実装メソッドの本体と署名 | 18 | +18/−0 |
| [crates/benitoite/tests/fixtures/formal-check/settings-methods/deps/dep/package.bnt](../../../../../crates/benitoite/tests/fixtures/formal-check/settings-methods/deps/dep/package.bnt) | 実装メソッドの本体と署名 | 6 | +6/−0 |
| [crates/benitoite/tests/fixtures/formal-check/settings-methods/main.bnt](../../../../../crates/benitoite/tests/fixtures/formal-check/settings-methods/main.bnt) | 実装メソッドの本体と署名 | 39 | +39/−0 |
| [crates/benitoite/tests/fixtures/formal-check/settings-methods/package.bnt](../../../../../crates/benitoite/tests/fixtures/formal-check/settings-methods/package.bnt) | 実装メソッドの本体と署名 | 6 | +6/−0 |

### 比較の起動・判定・承認の読者（12 ファイル）

| ファイル | 契約・入口または例 | 行数 | 差分 |
| --- | --- | --- | --- |
| [scripts/check-formal-worker.sh](../../../../../scripts/check-formal-worker.sh) | 分担した形式比較の実行と出力 | 44 | +44/−0 |
| [scripts/check-formal.sh](../../../../../scripts/check-formal.sh) | 全比較の選択・実行・結果の合成 | 14 | +3/−244 |
| [scripts/check/at_mutations.py](../../../../../scripts/check/at_mutations.py) | ファイル名が指す比較入力・期待／読者 | 85 | +85/−0 |
| [scripts/check/fixtures/formal-fragment-rejections.json](../../../../../scripts/check/fixtures/formal-fragment-rejections.json) | 自動取得しない拒否の主位置・理由・承認の入力 | 314 | +314/−0 |
| [scripts/check/fixtures/formal-surface-approval.md](../../../../../scripts/check/fixtures/formal-surface-approval.md) | 表層の独立期待の承認 | 5 | +5/−0 |
| [scripts/check/fixtures/formal-surface-expectations.json](../../../../../scripts/check/fixtures/formal-surface-expectations.json) | 全表層の鍵・Rust/Lean 判定・位置・理由・承認と証拠の指紋 | 526 | +526/−0 |
| [scripts/check/formal_axioms.awk](../../../../../scripts/check/formal_axioms.awk) | 三公理の許可一覧と監査報告 | 62 | +62/−0 |
| [scripts/check/formal_interval.py](../../../../../scripts/check/formal_interval.py) | 区間と警告位置 | 540 | +210/−42 |
| [scripts/check/formal_plan.py](../../../../../scripts/check/formal_plan.py) | 計画・配分・採否と比較結果の照合 | 9144 | +9144/−0 |
| [scripts/check/formal_proof_compare.py](../../../../../scripts/check/formal_proof_compare.py) | 証明・上限・判定 | 425 | +425/−0 |
| [scripts/check/generate-budget.py](../../../../../scripts/check/generate-budget.py) | 上限・打ち切り・計数 | 66 | +66/−0 |
| [scripts/check/interval_artifacts.py](../../../../../scripts/check/interval_artifacts.py) | 区間と警告位置 | 689 | +564/−17 |

### Lean の交換・比較の入口、読者と入力（54 ファイル）

| ファイル | 契約・入口または例 | 行数 | 差分 |
| --- | --- | --- | --- |
| [formal/Benitoite/Exchange/BodyFormation.lean](../../../../../formal/Benitoite/Exchange/BodyFormation.lean) | 交換の版・構造・判定 | 615 | +615/−0 |
| [formal/Benitoite/Exchange/BuiltinAgreement.lean](../../../../../formal/Benitoite/Exchange/BuiltinAgreement.lean) | 交換の版・構造・判定 | 285 | +285/−0 |
| [formal/Benitoite/Exchange/Builtins.lean](../../../../../formal/Benitoite/Exchange/Builtins.lean) | 交換の版・構造・判定 | 686 | +483/−102 |
| [formal/Benitoite/Exchange/CanonicalNames.lean](../../../../../formal/Benitoite/Exchange/CanonicalNames.lean) | `686 example` | 693 | +693/−0 |
| [formal/Benitoite/Exchange/CheckInput.lean](../../../../../formal/Benitoite/Exchange/CheckInput.lean) | `1538 #guard`、`4731 #guard match`、`4735 #guard match`、`4755 #guard match`、`4763 #guard match`、`4779 #guard match`、`4796 #guard match`、`4800 #guard match`、`4815 #guard match`、`4845 #guard match`、`4852 #guard rejectsBinding`、`4854 #guard rejectsBinding`、`4856 #guard rejectsBinding`、`4858 #guard rejectsBinding`、`4861 #guard`、`4870 #guard match`、`4875 #guard match`、`4897 #guard match`、`4901 #guard match`、`4912 #guard`、`4915 #guard`、`4934 #guard`、`4946 #guard`、`4985 #guard`、`4997 #guard rejectsImplBinding`、`4998 #guard rejectsImplBinding`、`5001 #guard rejectsImplBinding`、`5004 #guard rejectsImplBinding`、`5007 #guard rejectsImplBinding`、`5010 #guard`、`5057 #guard match`、`5061 #guard rejectsImplBinding`、`5077 #guard match`、`5106 #guard`、`5107 #guard`、`5108 #guard rejectsExternal`、`5109 #guard rejectsExternal`、`5110 #guard rejectsExternal` | 5114 | +5002/−124 |
| [formal/Benitoite/Exchange/CheckInputSimulation.lean](../../../../../formal/Benitoite/Exchange/CheckInputSimulation.lean) | 交換の版・構造・判定 | 463 | +463/−0 |
| [formal/Benitoite/Exchange/CheckSupport.lean](../../../../../formal/Benitoite/Exchange/CheckSupport.lean) | 交換の版・構造・判定 | 290 | +290/−0 |
| [formal/Benitoite/Exchange/CompletedResponse.lean](../../../../../formal/Benitoite/Exchange/CompletedResponse.lean) | `824 #eval checkCatalog` | 826 | +826/−0 |
| [formal/Benitoite/Exchange/CompletionAgreement.lean](../../../../../formal/Benitoite/Exchange/CompletionAgreement.lean) | 交換の版・構造・判定 | 1625 | +1625/−0 |
| [formal/Benitoite/Exchange/ConstantProofSteps.lean](../../../../../formal/Benitoite/Exchange/ConstantProofSteps.lean) | 交換の版・構造・判定 | 159 | +159/−0 |
| [formal/Benitoite/Exchange/Convert.lean](../../../../../formal/Benitoite/Exchange/Convert.lean) | 交換の版・構造・判定 | 1216 | +377/−192 |
| [formal/Benitoite/Exchange/FormationTypes.lean](../../../../../formal/Benitoite/Exchange/FormationTypes.lean) | 交換の版・構造・判定 | 136 | +136/−0 |
| [formal/Benitoite/Exchange/Observe.lean](../../../../../formal/Benitoite/Exchange/Observe.lean) | 交換の版・構造・判定 | 304 | +48/−35 |
| [formal/Benitoite/Exchange/OpenRangeAdmission.lean](../../../../../formal/Benitoite/Exchange/OpenRangeAdmission.lean) | 交換の版・構造・判定 | 80 | +80/−0 |
| [formal/Benitoite/Exchange/ProofAnswerData.lean](../../../../../formal/Benitoite/Exchange/ProofAnswerData.lean) | 交換の版・構造・判定 | 240 | +240/−0 |
| [formal/Benitoite/Exchange/ProofQueries.lean](../../../../../formal/Benitoite/Exchange/ProofQueries.lean) | 交換の版・構造・判定 | 269 | +269/−0 |
| [formal/Benitoite/Exchange/ProofRecheck.lean](../../../../../formal/Benitoite/Exchange/ProofRecheck.lean) | 交換の版・構造・判定 | 353 | +353/−0 |
| [formal/Benitoite/Exchange/ProofRecheckSound.lean](../../../../../formal/Benitoite/Exchange/ProofRecheckSound.lean) | 交換の版・構造・判定 | 271 | +271/−0 |
| [formal/Benitoite/Exchange/Range.lean](../../../../../formal/Benitoite/Exchange/Range.lean) | 交換の版・構造・判定 | 447 | +30/−89 |
| [formal/Benitoite/Exchange/Refined.lean](../../../../../formal/Benitoite/Exchange/Refined.lean) | `52 example`、`63 #guard match`、`66 #guard match`、`71 example` | 76 | +76/−0 |
| [formal/Benitoite/Exchange/RefinedJson.lean](../../../../../formal/Benitoite/Exchange/RefinedJson.lean) | 交換の版・構造・判定 | 146 | +146/−0 |
| [formal/Benitoite/Exchange/ResourceTraceCheck.lean](../../../../../formal/Benitoite/Exchange/ResourceTraceCheck.lean) | 交換の版・構造・判定 | 563 | +563/−0 |
| [formal/Benitoite/Exchange/StandardBodyBundles/Bundle1.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Bundle1.lean) | 交換の版・構造・判定 | 2 | +2/−0 |
| [formal/Benitoite/Exchange/StandardBodyBundles/Bundle2.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Bundle2.lean) | 交換の版・構造・判定 | 2 | +2/−0 |
| [formal/Benitoite/Exchange/StandardBodyBundles/Bundle3.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Bundle3.lean) | 交換の版・構造・判定 | 2 | +2/−0 |
| [formal/Benitoite/Exchange/StandardBodyBundles/Bundle4.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Bundle4.lean) | 交換の版・構造・判定 | 2 | +2/−0 |
| [formal/Benitoite/Exchange/StandardBodyBundles/Bundle5.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Bundle5.lean) | 交換の版・構造・判定 | 2 | +2/−0 |
| [formal/Benitoite/Exchange/StandardBodyBundles/Bundle6.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Bundle6.lean) | 交換の版・構造・判定 | 2 | +2/−0 |
| [formal/Benitoite/Exchange/StandardBodyBundles/Bundle7.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Bundle7.lean) | 交換の版・構造・判定 | 2 | +2/−0 |
| [formal/Benitoite/Exchange/StandardBodyBundles/Bundle8.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Bundle8.lean) | 交換の版・構造・判定 | 2 | +2/−0 |
| [formal/Benitoite/Exchange/StandardBodyBundles/CatalogKeys.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/CatalogKeys.lean) | 交換の版・構造・判定 | 83 | +83/−0 |
| [formal/Benitoite/Exchange/StandardBodyBundles/Check.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Check.lean) | 交換の版・構造・判定 | 435 | +435/−0 |
| [formal/Benitoite/Exchange/StandardBodyBundles/CoreLinks.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/CoreLinks.lean) | `119 #guard`、`120 #guard coreLinks.all` | 123 | +123/−0 |
| [formal/Benitoite/Exchange/StandardBodyBundles/Inventory.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Inventory.lean) | `129 #guard`、`130 #guard bundle.count`、`134 #guard core.all`、`138 #guard rows.all`、`140 #guard deferred.all`、`259 #guard`、`260 #guard bundle.count`、`264 #guard core.length`、`265 #guard core.all`、`269 #guard rows.all`、`271 #guard deferred.all`、`386 #guard`、`387 #guard bundle.count`、`391 #guard core.length`、`392 #guard core.all`、`396 #guard rows.all`、`398 #guard deferred.all`、`526 #guard`、`527 #guard bundle.count`、`531 #guard core.all`、`535 #guard rows.all`、`537 #guard deferred.all`、`538 #guard deferred.all`、`630 #guard`、`631 #guard bundle.count`、`635 #guard core.all`、`639 #guard rows.all`、`641 #guard deferred.all`、`745 #guard`、`746 #guard bundle.count`、`750 #guard core.all`、`754 #guard rows.all`、`756 #guard deferred.all`、`867 #guard`、`868 #guard bundle.count`、`870 #guard core.isEmpty`、`871 #guard deferred`、`977 #guard`、`978 #guard bundle.count`、`980 #guard core.length`、`981 #guard core.all`、`985 #guard rows.all`、`986 #guard deferred` | 997 | +997/−0 |
| [formal/Benitoite/Exchange/StandardCatalog.lean](../../../../../formal/Benitoite/Exchange/StandardCatalog.lean) | 交換の版・構造・判定 | 278 | +278/−0 |
| [formal/Benitoite/Exchange/StandardDigest.lean](../../../../../formal/Benitoite/Exchange/StandardDigest.lean) | 交換の版・構造・判定 | 4 | +4/−0 |
| [formal/Benitoite/Exchange/StandardModel.lean](../../../../../formal/Benitoite/Exchange/StandardModel.lean) | 交換の版・構造・判定 | 223 | +223/−0 |
| [formal/Benitoite/Exchange/StandardProofs.lean](../../../../../formal/Benitoite/Exchange/StandardProofs.lean) | 交換の版・構造・判定 | 85 | +85/−0 |
| [formal/Benitoite/Exchange/StandardSource.lean](../../../../../formal/Benitoite/Exchange/StandardSource.lean) | 交換の版・構造・判定 | 20 | +20/−0 |
| [formal/Benitoite/Exchange/Syntax.lean](../../../../../formal/Benitoite/Exchange/Syntax.lean) | 交換の版・構造・判定 | 959 | +162/−57 |
| [formal/Benitoite/Exchange/Version.lean](../../../../../formal/Benitoite/Exchange/Version.lean) | 交換の版・構造・判定 | 621 | +467/−200 |
| [formal/Benitoite/Exchange/standard/Keys.lean](../../../../../formal/Benitoite/Exchange/standard/Keys.lean) | 交換の版・構造・判定 | 21 | +21/−0 |
| [formal/Benitoite/Exchange/standard/bundle-certificates.json](../../../../../formal/Benitoite/Exchange/standard/bundle-certificates.json) | 証明書の照会・再検査 | 1 | +1/−0 |
| [formal/Benitoite/Exchange/standard/catalog.json](../../../../../formal/Benitoite/Exchange/standard/catalog.json) | 交換の版・構造・判定 | 1 | +1/−0 |
| [formal/Benitoite/Exchange/standard/generate.py](../../../../../formal/Benitoite/Exchange/standard/generate.py) | 交換の版・構造・判定 | 191 | +191/−0 |
| [formal/BuiltinCheck/Main.lean](../../../../../formal/BuiltinCheck/Main.lean) | ファイル名が指す比較入力・期待／読者 | 196 | +28/−34 |
| [formal/CoverageDiff/Main.lean](../../../../../formal/CoverageDiff/Main.lean) | 網羅性・到達不能と反例 | 350 | +32/−21 |
| [formal/CoverageProgramDiff/Main.lean](../../../../../formal/CoverageProgramDiff/Main.lean) | 網羅性・到達不能と反例 | 186 | +16/−8 |
| [formal/DesugarDiff/Main.lean](../../../../../formal/DesugarDiff/Main.lean) | ファイル名が指す比較入力・期待／読者 | 481 | +44/−13 |
| [formal/IntervalDiff/Main.lean](../../../../../formal/IntervalDiff/Main.lean) | 区間と警告位置 | 56 | +11/−3 |
| [formal/SurfaceCheck/Batch.lean](../../../../../formal/SurfaceCheck/Batch.lean) | ファイル名が指す比較入力・期待／読者 | 972 | +880/−142 |
| [formal/SurfaceCheck/Main.lean](../../../../../formal/SurfaceCheck/Main.lean) | ファイル名が指す比較入力・期待／読者 | 311 | +262/−59 |
| [formal/SurfaceCheck/Validation.lean](../../../../../formal/SurfaceCheck/Validation.lean) | `22 #guard category`、`23 #guard category`、`24 #guard category`、`30 #guard category`、`31 #guard category`、`32 #guard category`、`38 #guard changes`、`39 #guard changes`、`40 #guard changes`、`41 #guard changes`、`42 #guard changes`、`43 #guard changes`、`44 #guard changes`、`46 #guard match`、`69 #guard match` | 73 | +43/−25 |
| [formal/SurfaceCheck/Walk.lean](../../../../../formal/SurfaceCheck/Walk.lean) | `134 example` | 146 | +10/−7 |

### Lean の例（196 ファイル）

| ファイル | 契約・入口または例 | 行数 | 差分 |
| --- | --- | --- | --- |
| `formal/Benitoite/Core/Examples.lean` | ファイル名が指す比較入力・期待／読者 | — | +0/−119 |
| [formal/Benitoite/Exchange/BodyProofStepsExamples.lean](../../../../../formal/Benitoite/Exchange/BodyProofStepsExamples.lean) | `306 #eval do`、`731 #eval do` | 739 | +739/−0 |
| [formal/Benitoite/Exchange/BuilderExamples.lean](../../../../../formal/Benitoite/Exchange/BuilderExamples.lean) | `27 example`、`40 #guard parsedSource.toOption`、`45 #guard match`、`55 #guard`、`56 #guard`、`57 #guard`、`58 #guard V19.tableVersion`、`61 #guard`、`62 #guard`、`63 #guard` | 65 | +33/−20 |
| [formal/Benitoite/Exchange/CallResultClosingExamples.lean](../../../../../formal/Benitoite/Exchange/CallResultClosingExamples.lean) | `35 #guard row`、`36 #guard row`、`37 #guard row`、`39 #guard row`、`40 #guard row`、`42 #guard row`、`44 #guard row`、`45 #guard row`、`47 #guard row`、`49 #guard row`、`50 #guard row`、`51 #guard row`、`53 #guard row`、`54 #guard row`、`55 #guard row`、`57 #guard row`、`58 #guard row`、`59 #guard row`、`63 #guard match`、`72 #guard`、`73 #guard`、`75 #guard`、`80 #guard`、`81 #guard`、`83 #guard CheckCompare.rawTyEq`、`86 #guard`、`89 #guard retainableLayer`、`107 #guard inferred`、`109 #guard inferred`、`113 #guard inferred`、`117 #guard inferred`、`123 aliasUseSiteScope`、`128 aliasArgumentCannotCapture`、`133 aliasSelfRefinementScope` | 138 | +138/−0 |
| [formal/Benitoite/Exchange/CanonicalNamesExamples.lean](../../../../../formal/Benitoite/Exchange/CanonicalNamesExamples.lean) | `28 internalSomeField_renamed`、`31 tail_predicate_renamed`、`36 string_value_kept`、`63 #guard tailNames.json`、`66 #guard tailNames.json`、`71 #guard` | 73 | +73/−0 |
| [formal/Benitoite/Exchange/CheckedDataEntryExamples.lean](../../../../../formal/Benitoite/Exchange/CheckedDataEntryExamples.lean) | `537 #guard`、`546 #guard`、`557 #guard`、`568 #guard`、`579 #guard match`、`592 #guard match`、`615 #guard ordinaryConstructor`、`654 #guard match`、`659 #guard match`、`663 #guard`、`688 #guard rejected`、`690 #guard rejected`、`692 #guard rejected`、`694 #guard rejected`、`719 #guard match`、`730 #guard misplacedArgumentCertificate`、`731 #guard misplacedArgumentCertificate`、`734 #guard match` | 742 | +742/−0 |
| [formal/Benitoite/Exchange/CompletedResponseExamples.lean](../../../../../formal/Benitoite/Exchange/CompletedResponseExamples.lean) | `7 example`、`10 example`、`13 example`、`61 acceptedAccessorCompletion`、`123 #eval show` | 127 | +127/−0 |
| [formal/Benitoite/Exchange/CorpusProofStepsExamples.lean](../../../../../formal/Benitoite/Exchange/CorpusProofStepsExamples.lean) | `78 #eval cases.map`、`80 #guard cases.all`、`97 #guard`、`98 #guard`、`99 #guard match`、`102 #guard match` | 106 | +106/−0 |
| [formal/Benitoite/Exchange/FormatExamples.lean](../../../../../formal/Benitoite/Exchange/FormatExamples.lean) | `21 #guard roundtrip`、`22 #guard roundtrip`、`54 own_table_wf`、`64 borrow_table_not_wf`、`96 #guard`、`97 #guard`、`98 #guard`、`100 #guard`、`176 #guard`、`177 #guard`、`178 #guard match`、`181 #guard match`、`186 #guard`、`189 #guard`、`192 #guard match`、`235 environment_facts`、`269 #guard`、`270 #guard match`、`273 #guard match`、`405 #guard`、`408 #guard match`、`415 #guard preparationError`、`417 #guard preparationError`、`419 #guard preparationError`、`421 #guard preparationError`、`422 #guard preparationError`、`424 #guard`、`438 #guard builtinError`、`440 #guard builtinError`、`442 #guard builtinError`、`444 #guard builtinError`、`446 #guard builtinError`、`448 #guard builtinError`、`450 #guard builtinError`、`463 #guard pointDecl.validateShape.isOk`、`464 #guard shapeError`、`465 #guard shapeError`、`466 #guard shapeError`、`467 #guard builtinError`、`537 #guard checked`、`538 #guard checked`、`547 #guard typingRejected`、`548 #guard typingRejected`、`559 #guard rejectsUses`、`560 #guard rejectsUses`、`561 #guard rejectsUses`、`562 #guard rejectsUses`、`563 #guard rejectsUses`、`564 #guard preparationError`、`565 #guard preparationError`、`566 #guard preparationError`、`567 #guard preparationError`、`569 #guard preparationError`、`570 #guard preparationError`、`571 #guard preparationError`、`573 #guard preparationError`、`574 #guard preparationError`、`576 #guard preparationError`、`577 #guard preparationError`、`579 #guard preparationError` | 582 | +564/−2 |
| [formal/Benitoite/Exchange/IntegerExamples.lean](../../../../../formal/Benitoite/Exchange/IntegerExamples.lean) | `20 example`、`22 example`、`24 example`、`35 #guard`、`37 #guard`、`39 #guard`、`41 #guard`、`43 #guard`、`55 example`、`58 example`、`62 #guard`、`64 #guard`、`68 #guard` | 70 | +13/−4 |
| [formal/Benitoite/Exchange/ObserveExamples.lean](../../../../../formal/Benitoite/Exchange/ObserveExamples.lean) | `21 #guard`、`22 #guard`、`23 #guard`、`24 #guard`、`26 #guard`、`29 #guard`、`31 #guard`、`33 #guard`、`47 #guard observationAllowed`、`48 #guard`、`49 #guard observationAllowed`、`50 #guard`、`51 #guard observationAllowed`、`53 #guard`、`54 #guard observationAllowed`、`55 #guard`、`56 #guard`、`65 #guard`、`66 #guard`、`67 #guard`、`70 #guard`、`71 #guard`、`72 #guard`、`73 #guard`、`74 #guard`、`75 #guard`、`76 #guard`、`77 #guard`、`87 #guard`、`88 #guard`、`89 #guard`、`90 #guard`、`91 #guard`、`94 #guard`、`96 #guard`、`100 #guard`、`102 #guard`、`128 #guard acceptCheck`、`129 #guard acceptCheck`、`130 #guard`、`132 #guard`、`133 #guard`、`134 #guard acceptCheck`、`136 #guard acceptCheck`、`159 #guard basedReason`、`160 #guard basedReason`、`161 #guard basedReason`、`162 #guard basedReason`、`166 example`、`172 example` | 178 | +87/−18 |
| [formal/Benitoite/Exchange/ProofSearchExamples.lean](../../../../../formal/Benitoite/Exchange/ProofSearchExamples.lean) | `39 #guard`、`41 #guard`、`51 #guard match`、`54 #guard`、`62 #guard match`、`65 #guard`、`67 #guard toJson`、`68 #guard`、`86 #guard`、`94 #guard`、`137 #guard`、`182 #guard`、`192 #guard match`、`212 #guard match`、`215 #guard`、`216 #guard`、`218 #guard match` | 227 | +227/−0 |
| [formal/Benitoite/Exchange/RangeAdmissionExamples.lean](../../../../../formal/Benitoite/Exchange/RangeAdmissionExamples.lean) | `37 #guard`、`46 #guard`、`53 #guard accepted`、`64 #guard accepted`、`79 #guard acceptedOpen`、`85 #guard acceptedOpen` | 91 | +91/−0 |
| [formal/Benitoite/Exchange/RangeExamples.lean](../../../../../formal/Benitoite/Exchange/RangeExamples.lean) | `17 #guard`、`19 #guard`、`23 #guard`、`25 #guard`、`26 #guard`、`31 #guard match`、`33 #guard match`、`35 #guard`、`36 #guard`、`50 #guard`、`51 #guard`、`52 #guard versionError`、`55 #guard`、`56 #guard`、`57 #guard`、`58 #guard`、`61 #guard`、`62 #guard`、`64 #guard`、`65 #guard`、`67 #guard versionError`、`69 #guard versionError`、`71 #guard`、`72 #guard`、`74 #guard`、`78 #guard`、`79 #guard`、`80 #guard`、`81 #guard`、`90 #guard`、`91 #guard`、`92 #guard`、`96 #guard`、`100 #guard match`、`106 #guard match`、`108 #guard`、`109 #guard match`、`116 #guard AdmitsEntry.admitsRDec`、`117 #guard`、`118 #guard AdmitsEntry.admitsRDec`、`119 #guard`、`121 #guard`、`123 #guard match`、`126 #guard instAtoms`、`127 #guard instAtoms`、`130 #guard match`、`133 #guard match`、`136 #guard match`、`139 #guard match`、`142 #guard`、`144 #guard`、`146 #guard`、`147 #guard`、`148 #guard`、`158 #guard match`、`161 #guard match`、`164 #guard match`、`167 #guard`、`168 #guard`、`169 #guard` | 171 | +124/−72 |
| [formal/Benitoite/Exchange/RefinedExamples.lean](../../../../../formal/Benitoite/Exchange/RefinedExamples.lean) | `127 #guard predicateJsonExamples.all`、`130 #guard termJsonExamples.all`、`145 #guard invalidPredicateJsonExamples.all`、`154 #guard match`、`157 #guard match`、`161 #guard match`、`168 #guard`、`169 #guard`、`172 #guard match`、`176 #guard match`、`184 #guard header.typeContext.isOk`、`185 #guard`、`186 #guard`、`190 #guard`、`203 #guard`、`205 #guard`、`207 #guard`、`209 #guard`、`211 #guard`、`214 #guard`、`215 #guard`、`217 #guard`、`222 #guard method.toSurface.isOk`、`223 #guard`、`224 #guard`、`227 #guard`、`228 #guard`、`229 #guard`、`231 #guard match`、`234 #guard match` | 238 | +238/−0 |
| [formal/Benitoite/Exchange/StandardRefinedEntryExamples.lean](../../../../../formal/Benitoite/Exchange/StandardRefinedEntryExamples.lean) | `364 #guard match`、`370 #guard match`、`379 #guard match`、`382 #guard match`、`387 #guard match`、`393 #guard match`、`418 #guard claimRejected`、`419 #guard claimRejected`、`422 #guard match`、`429 #guard match`、`688 #eval do`、`712 #eval do`、`785 #eval do` | 814 | +814/−0 |
| [formal/Benitoite/Exchange/UserRefinedEntryExamples.lean](../../../../../formal/Benitoite/Exchange/UserRefinedEntryExamples.lean) | `154 #guard`、`167 #guard`、`177 #guard`、`186 #guard`、`197 #guard rejected`、`198 #guard rejected`、`199 #guard rejected`、`200 #guard rejected`、`202 #guard accepted`、`204 #guard rejected`、`205 #guard accepted`、`206 #guard rejected`、`207 #guard rejected`、`208 #guard rejected`、`209 #guard rejected`、`212 #guard CanonicalNames.primitiveName`、`213 #guard match`、`227 #guard operatorType`、`228 #guard operatorType`、`249 #guard`、`250 #guard fallbackCandidate`、`254 #guard rejected`、`258 #guard rejected`、`260 #guard accepted`、`265 #guard accepted`、`266 #guard accepted`、`269 #guard rejected`、`270 #guard rejected`、`272 #guard match`、`285 #guard match`、`298 #guard rejected`、`299 #guard accepted`、`300 #guard accepted`、`301 #guard rejected`、`302 #guard accepted`、`305 #guard rejected`、`306 #guard accepted`、`309 #guard match`、`419 #guard dependentEntries.toOption`、`505 #guard acceptedEntry`、`506 #guard acceptedEntry`、`508 #guard acceptedEntry`、`510 #guard acceptedEntry`、`511 #guard acceptedEntry`、`512 #guard acceptedEntry`、`513 #guard acceptedEntry`、`514 #guard rejectedEntry`、`515 #guard rejectedEntry`、`516 #guard rejectedEntry`、`517 #guard acceptedEntry`、`541 #guard`、`546 #guard`、`551 #guard`、`556 #guard match`、`595 #guard nicknameAccessor.toOption`、`602 #guard acceptedEntry`、`603 #guard rejectedEntry`、`605 #guard match`、`633 #guard acceptedEntry`、`634 #guard`、`635 #guard rejectedEntry`、`636 #guard rejectedEntry`、`637 #guard rejectedEntry`、`639 #guard rejectedEntry`、`646 #guard acceptedEntry`、`647 #guard`、`648 #guard match`、`651 #guard match`、`663 #guard widthRow`、`669 #guard` | 673 | +673/−0 |
| [formal/Benitoite/Interval/BudgetAnalysisExamples.lean](../../../../../formal/Benitoite/Interval/BudgetAnalysisExamples.lean) | `27 #guard`、`39 #guard`、`53 #guard`、`70 #guard`、`77 #guard`、`91 #guard`、`103 #guard`、`112 #guard`、`124 #guard`、`136 #guard`、`154 #guard`、`162 #guard`、`177 #guard`、`192 example`、`220 #guard`、`261 #guard`、`293 evalMatchReturn`、`305 example`、`311 #guard` | 320 | +46/−1 |
| [formal/Benitoite/Interval/BudgetChildrenExamples.lean](../../../../../formal/Benitoite/Interval/BudgetChildrenExamples.lean) | `29 #guard`、`55 #guard`、`63 #guard`、`75 #guard`、`82 #guard`、`97 #guard`、`113 #guard`、`129 #guard`、`138 #guard` | 147 | +1/−1 |
| [formal/Benitoite/Interval/BudgetExamples.lean](../../../../../formal/Benitoite/Interval/BudgetExamples.lean) | `12 example`、`21 example`、`35 example`、`49 example`、`63 example`、`76 example` | 84 | +1/−1 |
| [formal/Benitoite/Interval/BudgetIndependentExamples.lean](../../../../../formal/Benitoite/Interval/BudgetIndependentExamples.lean) | `41 #guard`、`58 #guard`、`71 #guard`、`87 #guard`、`103 #guard` | 119 | +18/−1 |
| [formal/Benitoite/Interval/BudgetScanExamples.lean](../../../../../formal/Benitoite/Interval/BudgetScanExamples.lean) | `27 #guard`、`41 #guard`、`56 #guard`、`67 #guard`、`79 #guard`、`90 #guard`、`96 #guard`、`103 #guard`、`118 #guard`、`128 #guard` | 143 | +1/−1 |
| [formal/Benitoite/Interval/DomainExamples.lean](../../../../../formal/Benitoite/Interval/DomainExamples.lean) | `89 #guard widths.all`、`100 #guard widths.all`、`113 #guard`、`130 #guard identityEnvs.all`、`135 #guard`、`143 #guard`、`152 #guard`、`160 #guard`、`167 #guard`、`184 #guard`、`188 #guard standardCallHead`、`192 #guard`、`199 #guard`、`218 example` | 231 | +1/−1 |
| [formal/Benitoite/Interval/Examples.lean](../../../../../formal/Benitoite/Interval/Examples.lean) | `65 #guard`、`89 #guard`、`103 #guard`、`110 #guard`、`119 #guard`、`136 example`、`146 example`、`156 example`、`179 #guard`、`207 #guard`、`249 #guard`、`274 #guard`、`294 #guard`、`370 #guard`、`388 #guard`、`402 #guard`、`426 #guard`、`448 example`、`467 #guard`、`509 example`、`531 example`、`549 #guard`、`563 #guard`、`583 #guard`、`608 #guard`、`635 #guard`、`686 #guard`、`718 #guard`、`740 #guard`、`762 #guard`、`790 #guard`、`809 example`、`858 check_normal`、`878 projection_run`、`892 selected_ok`、`897 example`、`923 example`、`952 match_other_run`、`967 example`、`989 example`、`999 #guard invalidRangeValues.all`、`1001 #guard`、`1008 example`、`1036 example`、`1047 example`、`1062 #guard`、`1070 #guard`、`1085 #guard`、`1105 #guard`、`1116 #guard`、`1127 #guard`、`1140 #guard`、`1203 #guard`、`1220 #guard`、`1296 #guard`、`1339 #guard`、`1362 #guard`、`1390 #guard`、`1404 #guard`、`1422 #guard` | 1448 | +1/−1 |
| [formal/Benitoite/Interval/ExchangeExamples.lean](../../../../../formal/Benitoite/Interval/ExchangeExamples.lean) | `29 #guard`、`31 #guard`、`35 #guard sourceRejected`、`38 #guard sourceRejected`、`54 #guard`、`55 #guard`、`57 #guard`、`61 #guard`、`66 #guard sourceRejected`、`69 #guard sourceRejected`、`153 #guard match`、`159 #guard corpusRejected`、`160 #guard corpusRejected`、`161 #guard corpusRejected`、`163 #guard corpusRejected`、`164 #guard corpusRejected`、`166 #guard rejected`、`169 #guard match`、`186 #guard`、`196 #guard`、`198 #guard`、`200 #guard`、`204 #guard`、`205 #guard`、`206 #guard`、`208 #guard`、`211 #guard`、`215 #guard`、`219 #guard`、`244 #guard`、`257 #guard`、`259 #guard`、`268 #guard rejected`、`269 #guard rejected`、`270 #guard rejected`、`271 #guard rejected`、`290 #guard`、`298 #guard`、`311 #guard negation.any`、`335 #guard constantSample.any`、`336 #guard constantSample.any`、`338 #guard constantSample.any`、`341 #guard constantSample.any`、`346 #guard`、`359 #guard`、`360 #guard`、`361 #guard`、`366 #guard match`、`373 #guard`、`374 #guard`、`375 #guard`、`381 #guard modulesExample`、`382 #guard`、`383 #guard`、`384 #guard`、`385 #guard`、`399 #guard`、`400 #guard`、`401 #guard`、`402 #guard`、`426 #guard`、`441 #guard`、`448 #guard`、`459 #guard match`、`501 #guard`、`510 #guard`、`516 #guard match` | 521 | +220/−8 |
| [formal/Benitoite/Interval/FixedDomainExamples.lean](../../../../../formal/Benitoite/Interval/FixedDomainExamples.lean) | `19 #guard`、`27 #guard`、`32 #guard`、`38 example`、`41 #guard`、`47 example`、`75 #guard`、`86 #guard` | 91 | +1/−1 |
| [formal/Benitoite/Interval/FlowExamples.lean](../../../../../formal/Benitoite/Interval/FlowExamples.lean) | `36 #guard`、`54 #guard`、`75 #guard`、`90 #guard`、`108 #guard`、`131 #guard`、`185 example`、`215 example` | 226 | +1/−1 |
| [formal/Benitoite/Interval/IdentityExamples.lean](../../../../../formal/Benitoite/Interval/IdentityExamples.lean) | `24 example`、`35 example`、`54 example`、`62 example`、`85 example`、`96 example`、`99 example`、`113 example`、`124 #guard`、`144 #guard` | 160 | +1/−1 |
| [formal/Benitoite/Interval/SyntacticReachExamples.lean](../../../../../formal/Benitoite/Interval/SyntacticReachExamples.lean) | `27 example`、`38 example`、`48 example`、`67 example`、`75 example`、`86 #guard targets`、`90 #guard`、`105 #guard` | 116 | +1/−1 |
| `formal/Benitoite/Release/BuilderExamples.lean` | ファイル名が指す比較入力・期待／読者 | — | +0/−135 |
| `formal/Benitoite/Release/CoverExamples.lean` | 網羅性・到達不能と反例 | — | +0/−279 |
| `formal/Benitoite/Release/CoverageIntegerExamples.lean` | 網羅性・到達不能と反例 | — | +0/−94 |
| [formal/Benitoite/Release/Examples.lean](../../../../../formal/Benitoite/Release/Examples.lean) | `189 example`、`194 example`、`198 example`、`202 example`、`205 example`、`211 example`、`216 example`、`222 example`、`228 example`、`232 example`、`235 example`、`240 example`、`244 example`、`248 example`、`262 example`、`265 example`、`276 example`、`279 example`、`285 example`、`291 example`、`297 example`、`305 example`、`312 example`、`323 wildAltsTy`、`330 example`、`356 example`、`385 example` | 395 | +1/−1 |
| `formal/Benitoite/Release/FailureExamples.lean` | ファイル名が指す比較入力・期待／読者 | — | +0/−180 |
| `formal/Benitoite/Release/HandlerTargetExamples.lean` | ファイル名が指す比較入力・期待／読者 | — | +0/−394 |
| `formal/Benitoite/Release/RangeIxExamples.lean` | ファイル名が指す比較入力・期待／読者 | — | +0/−67 |
| [formal/Benitoite/Release/Refinement/ApplicationFormationExamples.lean](../../../../../formal/Benitoite/Release/Refinement/ApplicationFormationExamples.lean) | `6 tvar_source`、`24 source`、`32 no_telescope`、`42 common_application_false`、`53 context_not_wf`、`59 formed_contrast`、`82 context_not_regular`、`88 common_formed`、`106 example`、`117 example` | 130 | +130/−0 |
| [formal/Benitoite/Release/Refinement/AtDeltaExamples.lean](../../../../../formal/Benitoite/Release/Refinement/AtDeltaExamples.lean) | `13 example`、`14 example`、`16 production_lookup`、`19 production_delta`、`25 #guard match`、`30 #guard match` | 37 | +37/−0 |
| [formal/Benitoite/Release/Refinement/BuiltinLogicExamples.lean](../../../../../formal/Benitoite/Release/Refinement/BuiltinLogicExamples.lean) | `34 comparisons_30`、`37 comparison_boundaries_48`、`40 classes_12`、`64 registered_samples`、`83 altered_leaves_rejected`、`92 registry_100`、`96 example`、`102 example`、`105 example`、`110 example`、`118 example`、`120 example`、`123 example`、`131 example`、`134 example`、`140 example` | 144 | +144/−0 |
| [formal/Benitoite/Release/Refinement/BytesLengthEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/BytesLengthEntryExamples.lean) | `184 byteLength_lookup`、`187 characterCount_lookup`、`190 bytesLength_lookup`、`193 fromList_lookup`、`196 toList_lookup`、`200 byteLength_not_predicate`、`202 characterCount_not_predicate`、`205 bytesLength_not_predicate`、`207 fromList_not_predicate`、`209 toList_not_predicate`、`229 #guard bytes_entry`、`232 #guard bytes_entry`、`235 #guard bytes_entry`、`238 #guard bytes_entry`、`241 #guard bytes_entry`、`247 #guard bytes_entry`、`251 #guard bytes_entry`、`256 #guard bytes_entry`、`259 #guard bytes_entry`、`264 #guard bytes_entry`、`267 #guard bytes_entry`、`270 #guard bytes_entry`、`273 #guard bytes_entry`、`276 #guard bytes_entry`、`281 #guard bytes_entry`、`284 #guard bytes_entry` | 287 | +287/−0 |
| [formal/Benitoite/Release/Refinement/CarrierFactsExamples.lean](../../../../../formal/Benitoite/Release/Refinement/CarrierFactsExamples.lean) | `13 width_upper`、`23 explicit_width_upper_unprovable`、`30 width_128_unprovable`、`41 example`、`48 integer8_upper_sub`、`60 upper_annotation`、`69 typed_integer8_upper`、`79 valid`、`87 closed_integer8_upper`、`93 closed_integer8_meaning`、`97 closed_integer8_carrier`、`102 raw_1000_not_meaning`、`113 no_typed_1000`、`119 captured_decimal` | 126 | +126/−0 |
| [formal/Benitoite/Release/Refinement/CertificateKernelExamples.lean](../../../../../formal/Benitoite/Release/Refinement/CertificateKernelExamples.lean) | `13 twice_checked`、`15 twice_entails`、`18 twice_entails_at`、`28 example`、`32 example`、`35 example`、`39 example`、`41 example`、`43 example`、`45 example`、`46 example`、`50 example`、`56 bad_twice_rejected`、`63 negative_length_checked`、`65 example`、`72 example`、`73 example`、`74 example`、`83 example`、`84 example`、`87 example`、`94 example`、`102 valid`、`110 typed_twice`、`126 example`、`129 example`、`131 example`、`136 implication_elim`、`142 float_clause`、`154 float_between`、`187 example`、`194 #guard` | 202 | +202/−0 |
| [formal/Benitoite/Release/Refinement/CheckErasureExamples.lean](../../../../../formal/Benitoite/Release/Refinement/CheckErasureExamples.lean) | `10 standard_agreement`、`21 integer_witnesses`、`49 undecided_witness`、`71 integer_observations` | 91 | +91/−0 |
| [formal/Benitoite/Release/Refinement/CoverageExamples.lean](../../../../../formal/Benitoite/Release/Refinement/CoverageExamples.lean) | `22 complete`、`30 boolean_inputs`、`33 boolean_accept_reject`、`37 boolean_exhaustive`、`41 empty_accept`、`44 month_input`、`52 month_accept_reject`、`57 month_coverage`、`60 nonempty_input`、`67 nonempty_accept_reject`、`72 nonempty_coverage`、`75 length_input`、`82 length_accept_reject`、`87 length_coverage`、`91 typed_nonempty_reader`、`112 data_complete`、`119 data_input`、`125 data_accept_future`、`133 extension`、`147 future_input`、`151 future_coverage`、`155 stopped_keeps`、`161 kept_alternative_reader`、`169 closed_match_report`、`178 closed_match_reader`、`185 closed_unreachable_lookup`、`192 closed_list_binding`、`196 closed_query_reader`、`201 closed_matrix_reader`、`208 finite_query_reader`、`217 closed_overlap_report`、`231 month_match_accept_reject`、`240 month_alternative_report`、`248 month_match_reader`、`255 nonempty_match_report`、`266 length_match_report` | 277 | +277/−0 |
| [formal/Benitoite/Release/Refinement/CoverageIntegerExamples.lean](../../../../../formal/Benitoite/Release/Refinement/CoverageIntegerExamples.lean) | `39 integer_holes`、`51 integer_unreachable`、`65 integer_missing_points`、`74 integer_correlation`、`81 integer_list_elements`、`86 integer_fuel`、`101 choice_intervals`、`115 integer_wild_never_runtime`、`126 integer_full_selected` | 142 | +142/−0 |
| [formal/Benitoite/Release/Refinement/EffectSoundnessExamples.lean](../../../../../formal/Benitoite/Release/Refinement/EffectSoundnessExamples.lean) | `27 valid`、`30 wellFormed`、`38 wellTyped`、`44 effectsOk`、`48 core`、`55 sig`、`57 empty_sub`、`62 handled_environment_rejected`、`72 typed_environment`、`98 startCondition`、`110 reach`、`116 issue`、`125 empty_typing_rejected`、`133 environment_witness`、`148 handler_bypass_witness`、`166 unit_noLamNames_witness` | 188 | +188/−0 |
| [formal/Benitoite/Release/Refinement/EqCertificateExamples.lean](../../../../../formal/Benitoite/Release/Refinement/EqCertificateExamples.lean) | `11 example`、`15 example`、`21 example`、`27 example`、`33 example`、`37 example`、`43 example`、`51 example`、`59 valid`、`83 example`、`86 example`、`100 example`、`110 example`、`119 example`、`125 example`、`130 declaredField`、`132 box_admissible`、`134 field_admissible`、`137 example`、`145 example`、`155 example`、`162 example`、`173 example`、`183 undeclared`、`188 example`、`202 example`、`207 example`、`209 example`、`216 hyp_admissible`、`222 facts_admissible`、`228 hyp_checked`、`233 example`、`237 substitution_checked`、`247 example`、`255 example`、`265 example`、`278 example`、`284 example` | 289 | +289/−0 |
| [formal/Benitoite/Release/Refinement/ExternalModelExamples.lean](../../../../../formal/Benitoite/Release/Refinement/ExternalModelExamples.lean) | `48 nested_rangesScoped`、`55 shape_rangesScoped`、`63 box_lookup`、`79 box_arity`、`86 filtered_properties`、`97 nested_properties`、`157 shape_properties`、`216 program_externalWF`、`233 arguments`、`249 nested_carrier`、`298 shape_carrier`、`316 nested_normal`、`327 nested_ground`、`342 nested_check`、`358 shape_ground`、`364 shape_check`、`372 raw_response`、`386 receive_pair`、`414 positive_receive_pair`、`487 example`、`509 handle_annotation`、`516 handle_signature_wf`、`542 handle_program_externalWF`、`551 handle_arguments`、`588 handle_raw_response`、`610 handle_receive_pair`、`631 program_hasHttp`、`654 handle_program_hasHttp` | 658 | +658/−0 |
| [formal/Benitoite/Release/Refinement/FailureExamples.lean](../../../../../formal/Benitoite/Release/Refinement/FailureExamples.lean) | `29 fromResult_ok`、`35 fromResult_error`、`41 toResult_return`、`47 toResult_raise` | 56 | +56/−0 |
| [formal/Benitoite/Release/Refinement/FailureTypingExamples.lean](../../../../../formal/Benitoite/Release/Refinement/FailureTypingExamples.lean) | `28 result_annotation_at`、`32 kinds`、`41 result_values_typed`、`62 toResult_typed`、`104 resultCtors_complete`、`118 resultProgram_arity`、`129 fromResult_typed`、`172 fromResult_runtime` | 180 | +180/−0 |
| [formal/Benitoite/Release/Refinement/FieldObservationExamples.lean](../../../../../formal/Benitoite/Release/Refinement/FieldObservationExamples.lean) | `20 innerArity`、`30 valid`、`53 outerData`、`55 receiverData`、`57 selectedDeclared`、`63 field_chain_admissible`、`69 field_leaf_checked`、`84 example`、`87 example`、`91 field_chain_stable`、`104 open_field_stable`、`120 example` | 127 | +127/−0 |
| [formal/Benitoite/Release/Refinement/HandlerStoreExamples.lean](../../../../../formal/Benitoite/Release/Refinement/HandlerStoreExamples.lean) | `53 model_sig_cases`、`62 model_external`、`67 model_wellFormed`、`96 model_wellTyped`、`102 model_core`、`182 result_annotation`、`183 value_typed`、`185 result_normal`、`186 empty_sub`、`190 sub_refl`、`192 saved_typed`、`206 loc_wf`、`209 loc_sorted`、`210 loc_declared`、`211 used_ok`、`214 saved_ok`、`218 store_closed`、`222 store_ranges_closed`、`228 value_ranges`、`230 return_state`、`242 escape_state`、`253 drop_cont`、`258 effects_ok`、`278 drops_concrete`、`301 empty_store_closed`、`302 no_frames_closed`、`303 resource_typed`、`306 state_annotation`、`309 release_cont`、`312 escape_release_cont`、`315 release_closed`、`317 escape_release_closed`、`323 resource_existence_and_effect`、`329 resume_used_concrete`、`343 exceptional_state`、`352 exceptional_drops`、`369 exceptional_pops`、`387 release_returns`、`402 use_concrete`、`418 continuation_contracts`、`428 unit_annotation`、`429 builder_initial`、`445 builder_allocate_example`、`457 simple_kind`、`469 builder_allocations`、`481 string_builder_copy`、`506 repeated_units`、`514 list_builder_overflow`、`555 concrete_release_selection`、`565 concrete_fresh_operation`、`582 concrete_release_frames`、`593 builder_steps_keep_ordinary`、`616 builder_cell_capture`、`632 builder_cell_resume_drop`、`653 builder_steps_ordinary_compose`、`662 resume_used_start`、`677 first_failure_witness`、`689 stateful_close_then_release` | 713 | +713/−0 |
| [formal/Benitoite/Release/Refinement/IntervalConnectionExamples.lean](../../../../../formal/Benitoite/Release/Refinement/IntervalConnectionExamples.lean) | `17 unitRel`、`18 atom`、`23 binding_and_return`、`54 integer_values`、`76 integerRel`、`79 integer_arm`、`97 width_arm`、`125 result_arm`、`148 result_tag_contrast`、`177 guards`、`212 sample_selection`、`219 sample_relation`、`226 fallback_eval`、`238 independent_arm_guards`、`265 independent_arm_skip`、`291 tracked_failure_contrast`、`302 failed_eval`、`304 failed_run`、`309 failure_propagation`、`319 skipped_arm`、`330 arm_code_and_environment`、`342 inserted_scrutinee`、`354 result_constructors`、`360 unit_escape`、`378 concrete_interval_control`、`388 view_observation_model`、`406 concrete_view_observation` | 418 | +418/−0 |
| [formal/Benitoite/Release/Refinement/LambdaApplicationExamples.lean](../../../../../formal/Benitoite/Release/Refinement/LambdaApplicationExamples.lean) | `17 ann`、`21 raw_typed`、`26 capture`、`35 body`、`43 closure`、`54 view`、`56 state`、`72 stateTy`、`86 captured_and_direct`、`94 example`、`99 example`、`107 nested_typed`、`133 initial_typed`、`156 two_steps`、`162 delta_return_path`、`177 example`、`182 example`、`185 example`、`191 example` | 199 | +199/−0 |
| [formal/Benitoite/Release/Refinement/LegacyEmbeddingExamples.lean](../../../../../formal/Benitoite/Release/Refinement/LegacyEmbeddingExamples.lean) | `11 empty_context`、`16 unit_regular`、`23 unit_input`、`27 unit_from_induction`、`31 unit_from_value_rule`、`35 list_from_value_rule`、`51 operation_from_value_rule`、`86 local_let`、`92 unit_alts`、`99 local_arm`、`106 nonempty_local_bound`、`113 child_context`、`124 bindings_from_child`、`128 at_shape`、`134 at_legacy_inhabits`、`138 var_patterns`、`145 at_pattern_typed`、`152 at_type_argument_rejected`、`160 nested_at_correspondence`、`166 match_node_coverage` | 247 | +247/−0 |
| [formal/Benitoite/Release/Refinement/LegacyFullEmbeddingExamples.lean](../../../../../formal/Benitoite/Release/Refinement/LegacyFullEmbeddingExamples.lean) | `12 unit_type`、`16 context`、`27 rows`、`38 ret_input`、`52 values_input`、`63 each_input`、`75 arms_input`、`83 clauses_input`、`90 failure_input`、`110 seven_empty_entries`、`127 match_with_truth`、`132 if_true_embedded`、`157 unit_operation_clause_embedded`、`233 empty_store`、`237 empty_cont_regular`、`244 empty_sub`、`246 run_input`、`255 run_inputs_used`、`262 byte_rejected`、`270 old_byte_accepted` | 275 | +275/−0 |
| [formal/Benitoite/Release/Refinement/LegacyImplementationEmbeddingExamples.lean](../../../../../formal/Benitoite/Release/Refinement/LegacyImplementationEmbeddingExamples.lean) | `24 only_class`、`33 only_impl`、`42 only_method`、`49 tables`、`65 kinds_valid`、`73 unit_type`、`76 signature_input`、`85 method_type`、`88 method_input`、`121 dictionary_type`、`125 super_input`、`142 inputs`、`207 old_base`、`214 old_child`、`228 old_typed`、`235 old_formed`、`265 implementation_parents` | 279 | +279/−0 |
| [formal/Benitoite/Release/Refinement/LegacyPatternExamples.lean](../../../../../formal/Benitoite/Release/Refinement/LegacyPatternExamples.lean) | `34 lookup_map`、`43 embedded_cons`、`49 embedded_public`、`52 old_lookup`、`65 old_embedded`、`69 tables`、`102 kinds_wf`、`110 old_list_coverage`、`123 list_input`、`128 list_coverage`、`132 checkedAt_in_list`、`137 nested_pattern`、`142 nested_alts`、`154 at_detail_binding`、`158 at_old_correspondence`、`164 at_wrong_name`、`168 at_wrong_arity`、`174 old_range_exhaustive`、`184 new_range_not_exhaustive`、`192 range_wf_rejected`、`195 range_input_rejected` | 203 | +203/−0 |
| [formal/Benitoite/Release/Refinement/LegacyProgramEmbeddingExamples.lean](../../../../../formal/Benitoite/Release/Refinement/LegacyProgramEmbeddingExamples.lean) | `15 lookup`、`16 only_function`、`21 kinds_valid`、`26 tables`、`42 unit_type`、`45 function_type`、`53 body_input`、`80 inputs`、`98 old_typed`、`104 old_scoped`、`115 function_embedded`、`118 program_embedded`、`121 program_well_formed` | 125 | +125/−0 |
| [formal/Benitoite/Release/Refinement/LegacyStateEmbeddingExamples.lean](../../../../../formal/Benitoite/Release/Refinement/LegacyStateEmbeddingExamples.lean) | `16 empty_context`、`21 unit_type`、`24 function_type`、`32 rows`、`37 ret_input`、`49 lambda_input`、`59 match_input`、`98 sub_empty`、`100 oldGuard`、`105 guard_input`、`120 no_closed_lambda`、`124 no_embedded_guard`、`139 old_guard_embedding_impossible`、`148 empty_store`、`152 state_input`、`168 old_state_embedding_impossible`、`178 old_match_step`、`182 guard_embedding_accepted`、`187 state_embedding_accepted`、`191 held_lambda_typed`、`195 held_lambda_covered`、`201 state_typed_of_valid`、`207 empty_store_embedded`、`211 run_embedded`、`216 error_and_exit_embedded`、`229 function_type_at`、`232 list_type`、`234 list_input`、`252 list_match_input`、`335 list_state_input`、`349 list_lambda_state` | 357 | +357/−0 |
| [formal/Benitoite/Release/Refinement/LinearizationExamples.lean](../../../../../formal/Benitoite/Release/Refinement/LinearizationExamples.lean) | `8 example`、`12 example`、`13 example`、`17 example`、`18 example`、`23 example`、`31 example`、`35 example`、`41 example`、`53 example`、`59 example`、`66 example`、`77 example`、`86 example`、`100 example`、`108 example`、`114 example`、`117 example` | 124 | +124/−0 |
| [formal/Benitoite/Release/Refinement/LogicKernelExamples.lean](../../../../../formal/Benitoite/Release/Refinement/LogicKernelExamples.lean) | `13 integer8_facts`、`20 decimal_facts`、`26 integer8_outside`、`31 integer8_carrier`、`37 scaled_snapshot`、`43 scaled_snapshot_comp`、`50 opposite_snapshot`、`55 closed_leaf`、`59 encoded_snapshot`、`64 negative_floor`、`67 odd_equality_rejected`、`74 split_both`、`77 split_second_needed`、`79 combination`、`82 round_image`、`86 split_image`、`89 snapshot_rewrite_rejected`、`93 snapshot_integer_equality_insufficient`、`101 integer_position`、`115 captured_integer8`、`133 captured_snapshot`、`145 declared_field`、`149 captured_field`、`156 captured_measure`、`163 list_length_image`、`168 measure_length`、`173 measure_length_stable`、`179 normal_and_stop` | 186 | +186/−0 |
| [formal/Benitoite/Release/Refinement/LogicNormalizationExamples.lean](../../../../../formal/Benitoite/Release/Refinement/LogicNormalizationExamples.lean) | `42 cases28_checked`、`47 example`、`63 example`、`67 example`、`77 example`、`93 example`、`99 example`、`104 example`、`110 affine_normalizes`、`120 example`、`133 example` | 137 | +137/−0 |
| [formal/Benitoite/Release/Refinement/MatchStateExamples.lean](../../../../../formal/Benitoite/Release/Refinement/MatchStateExamples.lean) | `17 unit_annotation`、`19 empty_sub`、`24 ret_unit`、`28 pair_alts`、`35 wild_alts`、`41 boolean_typed`、`47 boolean_annotation`、`50 root_typed`、`54 plain_code`、`62 guard_code`、`71 initial`、`81 two_bindings`、`91 guard_prepared`、`102 guard_execution`、`112 example`、`116 example`、`120 handler_returned`、`130 guard_propagation`、`142 example`、`148 unknown_guard_typed`、`158 reject_guard_unknown_elimination`、`171 reject_false_fact_to_tail`、`198 example`、`202 example` | 207 | +207/−0 |
| [formal/Benitoite/Release/Refinement/MethodRangeExamples.lean](../../../../../formal/Benitoite/Release/Refinement/MethodRangeExamples.lean) | `36 empty_atoms`、`40 method_instTel`、`45 instantiated_tel`、`50 path_annotation`、`53 signature`、`73 call_typed`、`88 body_instR`、`93 body_typed`、`108 method_step`、`119 store_load_two_ranges` | 136 | +136/−0 |
| [formal/Benitoite/Release/Refinement/ModelTargetsExamples.lean](../../../../../formal/Benitoite/Release/Refinement/ModelTargetsExamples.lean) | `10 annotation`、`15 instantiated`、`23 call_arguments`、`45 call_typed`、`53 issue`、`66 issue_to_at`、`81 issued_current`、`90 required_base`、`103 example`、`112 issued_at`、`127 example`、`142 example`、`151 example`、`161 example` | 177 | +177/−0 |
| [formal/Benitoite/Release/Refinement/NormalReplyExamples.lean](../../../../../formal/Benitoite/Release/Refinement/NormalReplyExamples.lean) | `80 model_sig_cases`、`93 external_declaration`、`109 external_lookup`、`114 external_result`、`124 model_external`、`131 cons_cases`、`140 result_not_public`、`143 model_public`、`157 result_arity`、`167 scope_arity`、`170 cons_scoped`、`186 shape_declared`、`192 model_wellFormed`、`217 model_wellTyped`、`237 io_lookup`、`250 unit_result`、`267 model_core`、`384 unit_annotation`、`390 unit_tel`、`401 call_typed`、`434 source_state`、`452 pure_reply`、`460 io_reply`、`469 external_reply`、`497 at_admissible`、`507 example`、`520 at_reply`、`542 model_legacyKinds`、`547 concrete_normal_replies`、`561 concrete_stateful_scalar_replies`、`575 concrete_step_selections` | 606 | +606/−0 |
| [formal/Benitoite/Release/Refinement/ObservationContractsExamples.lean](../../../../../formal/Benitoite/Release/Refinement/ObservationContractsExamples.lean) | `17 measure_observations`、`24 measures_machine_exact`、`31 example`、`35 example`、`46 seven_integer_normal`、`63 example`、`67 example`、`71 example`、`75 example`、`78 example`、`87 example`、`90 example`、`93 example`、`105 example`、`117 example`、`121 example`、`126 example`、`137 example`、`145 example`、`151 example`、`159 example` | 166 | +166/−0 |
| [formal/Benitoite/Release/Refinement/OperationRangeExamples.lean](../../../../../formal/Benitoite/Release/Refinement/OperationRangeExamples.lean) | `22 empty_atoms`、`27 source_signature`、`37 source_fetch_resume_same_range`、`49 nested_clause_keeps_outer_range`、`66 nested_code_keeps_two_binders`、`76 wrong_ranges_not_fit`、`102 external_wf`、`106 wellFormed`、`144 wellTyped`、`150 effectsOk`、`174 core`、`186 result_annotation`、`189 tel_eq`、`209 instantiated_eq`、`216 signature_instance`、`231 call_typed`、`251 fit_singleton`、`261 source_typed`、`296 prepared`、`303 start`、`311 closure_typed`、`315 initial`、`326 handle_step`、`330 operation_step`、`337 captured_view`、`342 resume_step`、`347 guarantees` | 368 | +368/−0 |
| [formal/Benitoite/Release/Refinement/OperationStateExamples.lean](../../../../../formal/Benitoite/Release/Refinement/OperationStateExamples.lean) | `26 empty_sub`、`31 row_annotation`、`34 argument_typed`、`38 call_signature`、`57 source_code`、`98 initial`、`110 row_initial`、`123 row_handle_operation_resume`、`138 noFail_cutoff_accept`、`149 noFail_cutoff_reject`、`157 unit_annotation`、`159 left_sub`、`163 failure_state`、`194 primitive_pathBases`、`310 model_sig_cases`、`319 model_external`、`324 model_wellFormed`、`352 model_wellTyped`、`358 model_core`、`435 row_concrete_model` | 443 | +443/−0 |
| [formal/Benitoite/Release/Refinement/PatternBindingExamples.lean](../../../../../formal/Benitoite/Release/Refinement/PatternBindingExamples.lean) | `8 head_rest_bindings_typed`、`20 head_rest_close_typed`、`36 head_rest_two`、`46 month_variable_coverage` | 59 | +59/−0 |
| [formal/Benitoite/Release/Refinement/PreparedLeafExamples.lean](../../../../../formal/Benitoite/Release/Refinement/PreparedLeafExamples.lean) | `21 length_checked`、`23 length_positive`、`34 nonempty_from_length`、`48 unrelated_length_rejected`、`67 valid`、`74 unit_list_nonempty`、`94 open_refinement`、`106 open_refinement_bind`、`112 open_refinement_meaning`、`126 apart_checked`、`137 apart_entails`、`140 false_side`、`147 example`、`151 example`、`156 false_guard_rejects_true`、`164 example`、`170 example`、`176 example`、`182 arguments_only_rejected`、`195 example` | 213 | +213/−0 |
| [formal/Benitoite/Release/Refinement/PreparedSortExamples.lean](../../../../../formal/Benitoite/Release/Refinement/PreparedSortExamples.lean) | `21 observations_16`、`34 typed_observation`、`43 example`、`49 example`、`63 example`、`68 example`、`71 example`、`75 top_keys`、`79 example`、`89 example` | 110 | +110/−0 |
| [formal/Benitoite/Release/Refinement/ProofContractExamples.lean](../../../../../formal/Benitoite/Release/Refinement/ProofContractExamples.lean) | `10 coefficient_endpoints`、`19 coefficient_operations`、`31 example`、`33 example`、`36 example`、`41 u64_temporary`、`51 example`、`57 decimal_exact`、`64 example`、`74 reservations`、`84 exhausted_valid`、`86 example`、`88 example`、`90 example`、`91 example`、`94 example`、`96 example`、`98 example`、`101 example`、`104 byte_comparison`、`110 example`、`112 example`、`116 example`、`117 example`、`120 coefficient_merge`、`125 example`、`127 example`、`129 example`、`135 example`、`137 example`、`141 stops`、`147 example`、`149 example`、`150 example`、`154 example`、`161 accounting_prefixes`、`171 counted_stops`、`179 example`、`183 example`、`188 example` | 191 | +191/−0 |
| [formal/Benitoite/Release/Refinement/ProofReplayExamples.lean](../../../../../formal/Benitoite/Release/Refinement/ProofReplayExamples.lean) | `44 rows_checked` | 46 | +46/−0 |
| [formal/Benitoite/Release/Refinement/RangeFunctionExamples.lean](../../../../../formal/Benitoite/Release/Refinement/RangeFunctionExamples.lean) | `35 reader_signature`、`37 read_atoms`、`44 primitive_instTel`、`51 reader_instTel`、`56 instantiated_read`、`65 result_annotation`、`70 read_admissible`、`88 read_signature`、`110 read_range`、`122 closed_read_body`、`149 reader_body`、`167 reader_admissible`、`175 reader_reference`、`187 reader_open_reference`、`210 reader_annotation`、`220 reader_kinded`、`228 reader_wellTyped`、`239 reader_root_call`、`273 map_empty_ranges`、`304 sample_mem`、`307 target_body`、`323 target_admissible`、`337 target_instTel`、`343 target_reference`、`372 target_call_top`、`394 target_host_reference`、`409 target_wellTyped` | 426 | +426/−0 |
| [formal/Benitoite/Release/Refinement/RangeProgramExamples.lean](../../../../../formal/Benitoite/Release/Refinement/RangeProgramExamples.lean) | `33 nonempty_ranges`、`37 external_wf`、`39 unit_annotation`、`41 empty_atoms`、`46 range_done`、`52 wellFormed`、`127 wellTyped`、`164 effectsOk`、`188 core`、`198 source_typed`、`238 prepared`、`245 start`、`251 closure_typed`、`254 initial`、`258 method_step`、`264 guarantees` | 276 | +276/−0 |
| [formal/Benitoite/Release/Refinement/RefinementCheckExchangeExamples.lean](../../../../../formal/Benitoite/Release/Refinement/RefinementCheckExchangeExamples.lean) | `16 closed_ok`、`22 closed_error`、`28 standard_closed_error`、`35 close_primitive`、`40 close_value`、`43 captured_ok`、`49 smaller_capture_error`、`59 bare_site`、`70 bare_erased`、`74 positive_site`、`85 positive_erased`、`89 failed_retained`、`100 bare_lambda_result` | 104 | +104/−0 |
| [formal/Benitoite/Release/Refinement/RefutationExamples.lean](../../../../../formal/Benitoite/Release/Refinement/RefutationExamples.lean) | `13 example`、`25 example`、`39 example`、`40 example`、`43 example`、`54 example`、`61 example`、`71 example`、`77 example`、`82 combine_refutes_at`、`87 odd_refutes_at`、`102 consumed_refutes_at`、`114 normalized_refutes_at`、`122 example`、`128 example`、`136 example`、`150 example`、`157 example` | 162 | +162/−0 |
| [formal/Benitoite/Release/Refinement/SafeCheckErasureExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SafeCheckErasureExamples.lean) | `10 Agreement.complete`、`26 successfulSite`、`41 checkedBody_erased`、`45 lambda_retained`、`48 variable_retained`、`59 initial_relation`、`64 program_observations`、`71 program_infinite`、`77 example`、`82 example`、`92 example`、`104 example` | 116 | +116/−0 |
| [formal/Benitoite/Release/Refinement/SafeCheckPreservationExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SafeCheckPreservationExamples.lean) | `10 example`、`26 example` | 55 | +55/−0 |
| [formal/Benitoite/Release/Refinement/ScopedIOExamples.lean](../../../../../formal/Benitoite/Release/Refinement/ScopedIOExamples.lean) | `16 instantiated`、`30 result_annotation`、`34 arguments`、`86 example`、`120 example`、`134 example`、`138 example`、`149 example`、`170 example`、`175 example`、`193 example`、`204 example` | 214 | +214/−0 |
| [formal/Benitoite/Release/Refinement/ScopedTargetExamples.lean](../../../../../formal/Benitoite/Release/Refinement/ScopedTargetExamples.lean) | `12 single_io`、`47 request_io`、`85 selected_io`、`106 selected_request`、`128 example`、`150 example`、`162 example`、`178 example`、`198 example`、`212 example`、`230 example`、`248 widened_input`、`258 example`、`266 incomparable`、`274 example`、`279 example`、`295 equal_resolution_distinct_base`、`303 example`、`312 no_collective_cover`、`324 split_endpoint`、`351 example`、`362 secrets_members`、`377 example`、`385 example`、`391 absolute_projection`、`399 example` | 407 | +407/−0 |
| [formal/Benitoite/Release/Refinement/StandardCollectionExamples.lean](../../../../../formal/Benitoite/Release/Refinement/StandardCollectionExamples.lean) | `56 cons_mem`、`62 pair_arity`、`70 valid`、`89 typed`、`97 example`、`98 example`、`99 example`、`100 example`、`102 collection_declarations`、`117 map_reply`、`129 set_reply`、`143 map_update_measures`、`163 set_update_measures`、`180 from_list_bound`、`187 example`、`195 example`、`203 example`、`211 example`、`223 example`、`229 example`、`247 example`、`248 example`、`251 example`、`255 example`、`258 example`、`262 example`、`266 example`、`270 example`、`274 example`、`278 example`、`281 example`、`282 example`、`283 example`、`284 example`、`286 example`、`291 example`、`294 example`、`297 example`、`299 example`、`301 example` | 305 | +305/−0 |
| [formal/Benitoite/Release/Refinement/StandardFactExamples.lean](../../../../../formal/Benitoite/Release/Refinement/StandardFactExamples.lean) | `22 length_le`、`32 length_without_positive_rejected`、`49 example`、`50 example`、`58 false_annotation`、`64 return_with_not`、`74 false_fact_typing`、`81 false_constant`、`91 false_if_typing`、`96 false_body_rejected`、`108 false_if_closed`、`113 false_if_selected`、`121 example`、`124 example`、`126 example`、`136 guard_annotation`、`143 guard_return`、`150 guard_typing`、`161 guard_body_typing`、`180 wild_alts`、`187 guard_arms_typing`、`201 guard_match_typing`、`208 guard_match_closed`、`213 guard_selected`、`221 example`、`223 example`、`229 example`、`236 unreachable_right_rejected`、`244 example`、`247 example`、`251 boolean_capture`、`258 example`、`271 integer_comparison_branch`、`284 example`、`294 example`、`305 guard_true_body_closed`、`313 example`、`324 example`、`333 constant_reply`、`339 arithmetic_reply_contract`、`354 decimal_reply_contract`、`365 example`、`370 example`、`396 example`、`398 example`、`400 example`、`402 example`、`404 example`、`406 example`、`408 example`、`410 example`、`412 example`、`414 example`、`416 example`、`418 example`、`420 example`、`422 example`、`424 example`、`426 example`、`428 example`、`430 example`、`432 example`、`434 example`、`436 example`、`438 example`、`440 example`、`442 example`、`455 optionArity`、`465 example`、`467 example`、`469 example`、`471 example`、`473 example`、`475 example`、`477 example`、`479 example`、`481 example`、`483 example`、`485 example`、`487 example`、`489 example`、`491 example`、`493 example`、`495 example`、`497 example`、`499 example`、`501 example`、`503 example`、`505 example`、`507 example`、`509 example`、`511 example`、`517 example`、`524 example`、`528 example` | 533 | +533/−0 |
| [formal/Benitoite/Release/Refinement/StandardModelApplicationExamples.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelApplicationExamples.lean) | `18 noAssumptions_completion`、`55 user_fresh`、`59 user_includes`、`91 user_typed`、`102 user_scoped`、`113 user_additions`、`142 noAssumptions_responses`、`203 user_guarantees`、`212 example`、`219 example`、`227 example`、`262 example`、`267 example`、`272 example`、`278 example`、`284 example`、`291 example` | 294 | +294/−0 |
| [formal/Benitoite/Release/Refinement/StandardSignatureExamples.lean](../../../../../formal/Benitoite/Release/Refinement/StandardSignatureExamples.lean) | `7 example`、`11 example`、`15 example`、`19 example`、`23 example`、`27 example`、`31 example`、`35 example`、`39 example`、`43 example`、`47 example`、`51 example`、`55 example`、`59 example`、`63 example`、`67 example`、`71 example`、`75 example`、`79 example`、`83 example`、`87 example`、`91 example`、`95 example`、`99 example`、`103 example`、`107 example`、`111 example`、`115 example`、`119 example`、`123 example`、`127 example`、`131 example`、`135 example`、`139 example`、`143 example`、`147 example`、`151 example`、`155 example`、`159 example`、`163 example`、`167 example`、`171 example`、`175 example`、`179 example`、`183 example`、`187 example`、`191 example`、`195 example`、`199 example`、`203 example`、`207 example`、`211 example`、`215 example`、`219 example`、`223 example`、`227 example`、`231 example`、`235 example`、`239 example`、`243 example`、`247 example`、`251 example`、`255 example`、`259 example`、`263 example`、`267 example`、`271 example`、`275 example`、`279 example`、`283 example`、`287 example`、`291 example`、`295 example`、`299 example`、`303 example`、`307 example`、`311 example`、`315 example`、`319 example`、`323 example`、`327 example`、`331 example`、`335 example`、`339 example`、`343 example`、`347 example`、`351 example`、`355 example`、`359 example`、`363 example`、`367 example`、`371 example`、`375 example`、`379 example`、`383 example`、`387 example`、`391 example`、`395 example`、`399 example`、`403 example`、`407 example`、`411 example`、`415 example`、`419 example`、`423 example`、`427 example`、`431 example`、`435 example`、`439 example`、`443 example`、`447 example`、`451 example`、`455 example`、`459 example`、`463 example`、`467 example`、`471 example`、`475 example`、`479 example`、`483 example`、`487 example`、`491 example`、`495 example`、`499 example`、`503 example`、`507 example`、`511 example`、`515 example`、`519 example`、`523 example`、`527 example`、`531 example`、`535 example`、`539 example`、`543 example`、`547 example`、`551 example`、`555 example`、`559 example`、`563 example`、`567 example`、`571 example`、`575 example` | 578 | +578/−0 |
| [formal/Benitoite/Release/Refinement/StringFromCharactersEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/StringFromCharactersEntryExamples.lean) | `126 fromCharacters_lookup`、`132 fromCharacters_not_predicate`、`152 #guard from_characters_entry`、`158 #guard from_characters_entry`、`162 #guard from_characters_entry`、`168 #guard from_characters_entry`、`172 #guard from_characters_entry` | 178 | +178/−0 |
| [formal/Benitoite/Release/Refinement/Surface/AndConditionEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/AndConditionEntryExamples.lean) | `26 le_lookup`、`29 lt_lookup`、`391 #guard and_cond`、`394 #guard and_cond`、`395 #guard and_cond`、`396 #guard and_cond`、`397 #guard and_cond`、`398 #guard and_cond`、`399 #guard and_cond`、`400 #guard and_cond`、`402 #guard and_cond`、`403 #guard and_cond`、`405 #guard and_cond`、`406 #guard and_cond`、`407 #guard and_cond`、`411 #guard and_cond`、`412 #guard and_cond`、`415 #guard and_cond`、`416 #guard and_cond`、`417 #guard and_cond`、`420 #guard and_cond`、`421 #guard and_cond`、`422 #guard and_cond`、`425 #guard and_cond`、`427 #guard and_cond`、`437 #guard and_cond`、`438 #guard and_cond`、`439 #guard and_cond`、`440 #guard and_cond`、`441 #guard and_cond`、`442 #guard and_cond`、`444 #guard and_cond`、`445 #guard and_cond` | 468 | +468/−0 |
| [formal/Benitoite/Release/Refinement/Surface/AtScopeEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/AtScopeEntryExamples.lean) | `14 at_lookup`、`16 value_lookup`、`18 widen_lookup`、`27 expressionCovers_spec`、`31 expressionCovers_decide`、`40 indexCovers_eval`、`108 #guard at_entry`、`109 #guard at_entry`、`111 #guard at_entry`、`112 #guard at_entry`、`115 #guard at_entry`、`118 #guard at_entry`、`120 #guard at_entry`、`123 #guard at_entry`、`126 #guard at_entry`、`130 #guard at_entry`、`132 #guard at_entry`、`143 #guard at_entry`、`144 #guard at_entry`、`145 #guard at_entry`、`150 #guard at_entry`、`152 #guard at_entry`、`157 #guard at_entry`、`177 #guard at_entry`、`178 #guard at_entry`、`179 #guard at_entry`、`180 #guard at_entry`、`183 handle_resource`、`201 #guard at_entry`、`202 #guard at_entry` | 206 | +206/−0 |
| [formal/Benitoite/Release/Refinement/Surface/AtScopeExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/AtScopeExamples.lean) | `8 #guard let`、`17 #guard`、`27 #guard`、`36 #guard OpenScopeAccept.close`、`38 example`、`41 example`、`48 example`、`57 #guard match`、`62 #guard match`、`68 #guard match`、`72 #guard match`、`76 #guard match` | 81 | +81/−0 |
| [formal/Benitoite/Release/Refinement/Surface/AtScopeLowerExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/AtScopeLowerExamples.lean) | `47 #guard observed`、`49 #guard observed`、`53 #guard observed`、`59 #guard observed`、`61 #guard observed`、`64 #guard observed`、`69 #guard observed`、`72 #guard observed`、`76 #guard observed`、`80 #guard observed`、`83 #guard observed`、`87 #guard observed`、`92 #guard let`、`101 #guard let`、`105 #guard let`、`111 #guard let`、`116 #guard let`、`128 #guard observed`、`134 #guard let` | 142 | +142/−0 |
| [formal/Benitoite/Release/Refinement/Surface/BuilderExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/BuilderExamples.lean) | `17 dedicated_lowering` | 26 | +26/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckClauseExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckClauseExamples.lean) | `59 user_and_ordinary_clauses_checked`、`67 issuing_clause_rejected` | 78 | +78/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckDataHintExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckDataHintExamples.lean) | `29 nested_fields`、`35 erased_arguments`、`41 constructor_source`、`45 input_sound`、`67 nested_fields_declared` | 75 | +75/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckDeclarationExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckDeclarationExamples.lean) | `51 effect_support`、`54 input_sound`、`80 dictionaries_accept_reject`、`88 dictionaries_typed`、`96 definition_support`、`100 implementation_support`、`113 implementation_names`、`137 definition_accept_reject`、`144 implementation_accept_reject`、`151 definitions_typed`、`159 definition_budget`、`171 definition_budget_stops`、`180 entrypoints_accept`、`186 entrypoints_typed`、`203 finite_materials_checked`、`210 finite_method_names`、`216 material_input_sound`、`259 material_definitions_support`、`267 material_implementations_support`、`290 material_typed`、`294 material_typed_contracts`、`301 material_empty`、`305 material_empty_contracts`、`311 material_actual_names` | 319 | +319/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckExamples.lean) | `97 input_sound`、`144 names_complete`、`162 accept_names_complete`、`174 body_support`、`185 empty_hints_support`、`188 node_support`、`193 definition_support`、`196 implementation_support`、`205 implementation_names_complete`、`217 definitions_support`、`225 implementations_support`、`233 implementations_names_complete`、`241 declarations_extend`、`246 required_programs_checked`、`251 required_rule_value`、`255 required_programs_typed`、`267 required_entry_checked`、`275 required_entry_accepted`、`283 required_entry_ranges`、`292 required_entry_rejected`、`309 materials_program`、`315 materials_declarations`、`319 materials_input`、`327 materials_input_sound`、`333 materials_definitions_support`、`337 materials_implementations_support`、`343 required_materials_entry_checked`、`352 required_materials_entry_accepted`、`364 auxiliary_types`、`374 auxiliary_each`、`384 auxiliary_fixed`、`395 auxiliary_arms`、`407 auxiliary_empty_clauses` | 415 | +415/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckInferExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInferExamples.lean) | `88 unit_and_let`、`95 branches_accept_reject`、`103 calls_accept_reject`、`113 handler_accept_reject`、`125 resume_argument_effect`、`148 proofInput_sound`、`175 refinement_accept_reject`、`185 explicit_certificate_nonvalue_true`、`199 proof_steps_accept_reject`、`219 refined_result_contract`、`226 refined_result_typed`、`245 nested_proof_errors`、`275 function_join_proof_errors`、`292 example`、`329 user_program_checked`、`370 program_accept_reject`、`382 example`、`408 example`、`418 example`、`442 pureTyped`、`457 pureStartCondition`、`471 pure_handler_execution` | 498 | +498/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckMethodRangeExamples.lean) | `43 implementation_checked`、`46 input_sound`、`70 implementation_support`、`79 implementation_names`、`91 implementation_typed`、`102 closed_name_checked`、`107 wrong_ranges_rejected`、`126 open_caller_checked`、`130 call_forms_checked`、`145 program_checked` | 151 | +151/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckOpenAcceptanceExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenAcceptanceExamples.lean) | `7 signature_support`、`16 input_sound`、`46 forward_support`、`67 closed_function_and_annotation`、`78 function_forward_wellTyped` | 84 | +84/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckOpenExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenExamples.lean) | `20 function_forward`、`25 primitive_forward`、`32 alias_expands`、`48 alias_annotation` | 54 | +54/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckOpenStandardExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOpenStandardExamples.lean) | `18 endpoint_forward` | 21 | +21/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOperationRangeExamples.lean) | `63 nested_open_checked`、`67 nested_closed_checked`、`70 input_sound`、`105 caller_support`、`112 nested_typed`、`119 closed_clause_entry_checked`、`136 shifted_effect_checked`、`141 missing_shifted_atom_rejected`、`149 operation_forms_checked`、`160 wrong_ranges_rejected`、`173 program_checked`、`219 top_checked`、`225 fixed_rejected`、`238 outer_rejected`、`243 outer_same_checked`、`254 result_escape_rejected` | 262 | +262/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckPatternExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckPatternExamples.lean) | `15 input_sound`、`21 refined_accept_reject`、`26 refined_input`、`31 refined_variable`、`38 source_variable`、`43 pattern_list`、`54 alternatives_accept_reject`、`59 alternatives_typed`、`69 field_path`、`71 field_path_computed`、`74 field_links`、`76 facts`、`79 observed_integer`、`83 valid_source`、`87 checked_pattern_input` | 94 | +94/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckPredicateExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckPredicateExamples.lean) | `34 signature_support`、`42 input_sound`、`86 parsed_path`、`89 parsed_host`、`108 path_condition`、`112 host_condition`、`116 characters_condition`、`120 floating_condition`、`153 public_delta`、`167 selected_call`、`189 path_branches`、`195 host_branches`、`201 characters_branches`、`207 float_branches`、`213 float32_branches`、`219 float32_infinite_branches`、`235 open_string_branches`、`245 open_float_branches`、`251 path_wellTyped` | 268 | +268/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckPredicateFallbackExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckPredicateFallbackExamples.lean) | `37 dynamic_path_boolean`、`43 dynamic_host_boolean`、`54 dynamic_characters_boolean` | 61 | +61/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckPredicateProgramExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckPredicateProgramExamples.lean) | `32 input_sound`、`62 prepared_input_sound`、`69 path_entry`、`76 host_entry`、`82 characters_entry`、`89 floating_entry`、`104 path_prepared`、`110 path_definitions`、`119 path_names`、`132 path_support`、`152 path_typed`、`167 path_wellFormed`、`200 path_property1` | 220 | +220/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckPredicateProjectionExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckPredicateProjectionExamples.lean) | `64 parsed_text`、`68 parsed_number`、`73 stripped_text`、`76 stripped_number`、`79 stripped_literal`、`86 text_condition`、`90 number_condition`、`94 text_resolved`、`98 number_resolved`、`102 text_candidate`、`106 number_candidate`、`117 wrong_receiver_chain`、`122 text_desugar`、`133 text_source_checked`、`156 signature_support`、`167 signature_scoped`、`188 text_valid`、`193 number_valid`、`199 rows_valid`、`219 nested_response`、`227 text_signature`、`230 number_signature`、`234 input_sound`、`287 text_branches`、`292 nested_float_branches`、`299 open_number_source_checked`、`318 open_type_arguments`、`326 wrong_child_type`、`333 getter_supported`、`338 text_source_support`、`341 text_condition_support`、`349 text_context_support`、`356 text_condition_success`、`362 text_condition_typed`、`370 text_source_derivation`、`379 open_input_sound`、`394 open_number_support`、`407 open_number_condition_typed`、`426 open_number_source_derivation`、`460 source_input_sound`、`488 source_program_defs`、`490 resolve_text_identity`、`497 source_parsed_text`、`512 source_names_inventory`、`516 source_prepared`、`524 source_definitions`、`533 source_prepared_final`、`547 source_entry`、`554 source_names`、`567 source_typed` | 603 | +603/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckedRangeEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckedRangeEntryExamples.lean) | `18 comparison_lookup`、`323 model_stage_eq`、`356 #guard checked_range`、`358 #guard checked_range`、`361 #guard checked_range`、`362 #guard checked_range`、`364 #guard checked_range`、`365 #guard checked_range`、`367 #guard checked_range`、`369 #guard checked_range`、`370 #guard checked_range`、`372 #guard checked_range`、`374 #guard checked_range`、`376 #guard checked_range`、`418 #guard checked_range`、`420 #guard checked_range`、`422 #guard`、`424 #guard`、`620 #guard checked_range`、`622 #guard checked_range`、`626 #guard checked_range`、`628 #guard checked_range`、`632 #guard checked_range`、`634 #guard checked_range`、`637 #guard checked_range`、`640 #guard checked_range`、`642 #guard checked_range`、`645 #guard checked_range`、`648 #guard checked_range`、`650 #guard checked_range`、`653 #guard checked_range`、`655 #guard checked_range`、`657 #guard checked_range` | 668 | +668/−0 |
| [formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ClauseRangeExamples.lean) | `37 empty_atoms`、`43 clause_context`、`53 body_typed`、`63 clauses_typed`、`109 inner_outer_distinct`、`112 clauses_desugar`、`124 closed_clause_context`、`133 closed_body_typed`、`140 closed_clauses_typed`、`179 closed_clauses_desugar`、`184 closed_body_with_return`、`190 closed_clauses_with_return`、`233 handled_body_open`、`246 handled_body_range`、`252 handled_body_desugar` | 259 | +259/−0 |
| [formal/Benitoite/Release/Refinement/Surface/DependentValueMergeEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/DependentValueMergeEntryExamples.lean) | `315 #guard dependent_merge`、`316 #guard dependent_merge`、`317 #guard dependent_merge`、`319 #guard dependent_merge`、`321 #guard dependent_merge`、`326 #guard dependent_merge`、`327 #guard dependent_merge`、`328 #guard dependent_merge`、`329 #guard dependent_merge`、`330 #guard dependent_merge`、`331 #guard dependent_merge`、`332 #guard dependent_merge`、`333 #guard dependent_merge`、`334 #guard dependent_merge`、`335 #guard dependent_merge`、`336 #guard dependent_merge` | 344 | +344/−0 |
| [formal/Benitoite/Release/Refinement/Surface/Examples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Examples.lean) | `35 mainDef_tel`、`37 mainTel_annotation`、`41 mainProgram_wellFormed`、`68 example`、`79 mainProgram_wellTyped`、`98 mainProgram_desugar_typed`、`111 false_notTrue`、`125 true_not_notTrue`、`132 negDecimal_singleton`、`149 negIntegers_singleton`、`167 negFloat32_singleton`、`180 scrutObs_some`、`191 notTrueArms_typed`、`250 excluded_middle`、`258 boolean_shiftV`、`266 guardArms_typed`、`322 example` | 328 | +328/−0 |
| [formal/Benitoite/Release/Refinement/Surface/ExpectedBranchEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ExpectedBranchEntryExamples.lean) | `24 le_lookup`、`27 lt_lookup`、`30 ge_lookup`、`33 add_lookup`、`36 sub_lookup`、`530 #guard expected_branch`、`531 #guard expected_branch`、`532 #guard expected_branch`、`533 #guard expected_branch`、`534 #guard expected_branch`、`535 #guard expected_branch`、`536 #guard expected_branch`、`537 #guard expected_branch`、`538 #guard expected_branch`、`543 #guard expected_branch`、`544 #guard expected_branch`、`545 #guard expected_branch`、`546 #guard expected_branch`、`547 #guard expected_branch`、`548 #guard expected_branch`、`553 #guard expected_branch`、`554 #guard expected_branch`、`555 #guard expected_branch`、`556 #guard expected_branch`、`557 #guard expected_branch`、`558 #guard expected_branch`、`559 #guard expected_branch`、`560 #guard expected_branch`、`562 #guard expected_branch`、`563 #guard expected_branch`、`564 #guard expected_branch`、`565 #guard expected_branch`、`569 #guard expected_branch`、`571 #guard expected_branch`、`572 #guard expected_branch`、`573 #guard expected_branch`、`574 #guard expected_branch`、`581 #guard expected_branch`、`582 #guard expected_branch`、`583 #guard expected_branch`、`584 #guard expected_branch`、`588 #guard expected_branch`、`589 #guard expected_branch`、`590 #guard expected_branch`、`591 #guard expected_branch`、`599 #guard expected_branch`、`602 #guard expected_branch`、`606 #guard expected_branch`、`608 #guard expected_branch`、`609 #guard expected_branch`、`610 #guard expected_branch`、`611 #guard expected_branch`、`612 #guard expected_branch`、`667 #guard expected_branch`、`669 #guard expected_branch`、`670 #guard expected_branch`、`672 #guard expected_branch`、`674 #guard expected_branch`、`676 #guard expected_branch`、`727 #guard expected_branch`、`729 #guard expected_branch`、`731 #guard expected_branch`、`733 #guard expected_branch`、`735 #guard expected_branch`、`737 #guard expected_branch`、`739 #guard expected_branch`、`741 #guard expected_branch`、`787 #guard expected_branch`、`789 #guard expected_branch`、`791 #guard expected_branch`、`793 #guard expected_branch`、`795 #guard expected_branch` | 805 | +805/−0 |
| [formal/Benitoite/Release/Refinement/Surface/FailureExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/FailureExamples.lean) | `46 raised_checked`、`50 caught_checked`、`56 failure_rejected`、`110 reraise_kept`、`116 ordinary_clauses_rejected`、`123 two_rows`、`131 fixed_row`、`136 latent_failures`、`147 higher_order`、`153 join_latent`、`188 body_noFail`、`194 rigid_leak_rejected`、`200 ordinary_effect_kept`、`213 unconstrained_errors` | 222 | +222/−0 |
| [formal/Benitoite/Release/Refinement/Surface/FailurePreciseEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/FailurePreciseEntryExamples.lean) | `211 characterCount_lookup`、`214 characterCount_not_predicate`、`236 #guard failure_entry`、`237 #guard failure_entry`、`241 #guard failure_entry`、`243 #guard failure_entry`、`245 #guard failure_entry`、`248 #guard failure_entry`、`250 #guard failure_entry`、`255 #guard failure_entry`、`258 #guard failure_entry`、`266 #guard failure_entry`、`268 #guard failure_entry`、`270 #guard failure_entry`、`271 #guard failure_entry`、`272 #guard failure_entry`、`276 #guard failure_entry`、`279 #guard failure_entry`、`281 #guard failure_entry`、`283 #guard failure_entry`、`284 #guard failure_entry`、`287 #guard failure_entry`、`363 #guard failure_entry`、`365 #guard failure_entry`、`367 #guard failure_entry`、`371 #guard failure_entry`、`373 #guard failure_entry`、`375 #guard failure_entry`、`378 #guard failure_entry`、`380 #guard failure_entry`、`384 #guard failure_entry`、`386 #guard failure_entry`、`388 #guard failure_entry`、`389 #guard failure_entry`、`391 #guard failure_entry`、`393 #guard failure_entry`、`394 #guard failure_entry`、`399 #guard failure_entry`、`401 #guard failure_entry`、`403 #guard failure_entry`、`405 #guard failure_entry`、`407 #guard failure_entry`、`409 #guard failure_entry` | 417 | +417/−0 |
| [formal/Benitoite/Release/Refinement/Surface/FieldAccessorEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/FieldAccessorEntryExamples.lean) | `83 integer_accessor_checked`、`86 string_accessor_checked`、`89 float_accessor_checked`、`92 decimal_accessor_checked`、`95 data_accessor_checked`、`114 unproved_contract_rejected`、`123 unproved_argument_rejected` | 127 | +127/−0 |
| [formal/Benitoite/Release/Refinement/Surface/FieldCheckerExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/FieldCheckerExamples.lean) | `208 decimal_program_checked`、`211 float64_program_checked`、`214 float32_program_checked`、`217 string_program_checked`、`220 map_program_checked`、`223 set_program_checked`、`226 bytes_program_checked`、`228 input_sound`、`267 definitions_support`、`279 checked_typed`、`286 field_programs_typed`、`329 measured_map_program_checked`、`332 measured_set_program_checked`、`335 measured_bytes_program_checked`、`338 measured_programs_typed`、`358 string_member_program_rejected`、`381 decimal_representation_program_rejected`、`399 measured_leaves_rejected` | 410 | +410/−0 |
| [formal/Benitoite/Release/Refinement/Surface/FieldProjectionExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/FieldProjectionExamples.lean) | `17 project`、`41 integer_transfer`、`53 implication_elim`、`59 scalar_transfer`、`76 float_transfer`、`92 integer_projection`、`100 character_projection`、`115 float64_projection`、`123 float32_projection`、`131 decimal_projection`、`146 boolean_projection`、`161 string_projection`、`176 unit_projection`、`191 measurement_transfer`、`204 stringBytes_projection`、`214 stringCharacters_projection`、`224 listLength_projection`、`234 bytesLength_projection`、`244 mapSize_projection`、`254 setSize_projection`、`264 characterCode_projection`、`274 data_projection`、`293 material_inventory`、`299 data_inventory_lookup`、`306 character_result_rejects_integer`、`311 measurement_sort_mismatch`、`315 unit_result_rejects_constructor`、`321 partial_map_measure`、`333 target_result`、`339 decimal_order_projection`、`350 float64_order_projection`、`360 float32_order_projection`、`371 character_order_projection`、`382 charactersIn_projection`、`393 decimal_representation_not_preserved`、`399 string_member_not_preserved`、`405 unlisted_constructor_not_preserved`、`412 data_field_content_not_preserved` | 422 | +422/−0 |
| [formal/Benitoite/Release/Refinement/Surface/LetBindingExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/LetBindingExamples.lean) | `43 positive_let`、`44 positive_let_open`、`49 unused_certificate_preserved`、`74 letBinding_checked` | 76 | +76/−0 |
| [formal/Benitoite/Release/Refinement/Surface/LetBindingProgramExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/LetBindingProgramExamples.lean) | `57 completed_program_accepted` | 60 | +60/−0 |
| [formal/Benitoite/Release/Refinement/Surface/ListLengthRelationEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ListLengthRelationEntryExamples.lean) | `24 isEmpty_lookup`、`26 prepend_lookup`、`28 concatenate_lookup`、`30 reverse_lookup`、`279 #guard list_relation_entry`、`281 #guard list_relation_entry`、`284 #guard list_relation_entry`、`287 #guard list_relation_entry`、`288 #guard list_relation_entry`、`290 #guard list_relation_entry`、`291 #guard list_relation_entry`、`294 #guard list_relation_entry`、`295 #guard list_relation_entry`、`299 #guard list_relation_entry`、`301 #guard list_relation_entry`、`302 #guard list_relation_entry`、`304 #guard list_relation_entry`、`306 #guard list_relation_entry`、`308 #guard list_relation_entry`、`310 #guard list_relation_entry` | 319 | +319/−0 |
| [formal/Benitoite/Release/Refinement/Surface/ListLiteralEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ListLiteralEntryExamples.lean) | `33 append_lookup`、`35 tail_lookup`、`279 #guard list_literal_entry`、`284 #guard list_literal_entry`、`286 #guard list_literal_entry`、`291 #guard list_literal_entry`、`294 #guard list_literal_entry`、`299 #guard list_literal_entry`、`301 #guard list_literal_entry`、`303 #guard list_literal_entry`、`304 #guard list_literal_entry`、`306 #guard list_literal_entry`、`307 #guard list_literal_entry`、`309 #guard list_literal_entry`、`310 #guard list_literal_entry`、`313 #guard list_literal_entry`、`314 #guard list_literal_entry`、`330 #guard list_literal_entry`、`334 #guard list_literal_entry`、`336 #guard list_literal_entry`、`337 #guard list_literal_entry`、`342 #guard list_literal_entry`、`344 #guard list_literal_entry`、`347 #guard list_literal_entry`、`350 #guard list_literal_entry`、`351 #guard list_literal_entry`、`352 #guard list_literal_entry`、`355 #guard list_literal_entry`、`359 #guard list_literal_entry`、`362 #guard list_literal_entry`、`371 #guard list_literal_entry`、`372 #guard list_literal_entry`、`373 #guard list_literal_entry`、`380 #guard list_literal_entry`、`382 #guard list_literal_entry`、`383 #guard list_literal_entry`、`392 #guard list_literal_entry`、`394 #guard list_literal_entry`、`395 #guard list_literal_entry`、`397 #guard list_literal_entry`、`404 #guard list_literal_entry`、`406 #guard list_literal_entry`、`408 #guard list_literal_entry`、`411 #guard list_literal_entry`、`413 #guard list_literal_entry`、`551 #guard list_literal_entry`、`556 #guard list_literal_entry`、`557 #guard list_literal_entry`、`558 #guard list_literal_entry`、`560 #guard list_literal_entry`、`561 #guard list_literal_entry`、`567 #guard list_literal_entry`、`569 #guard list_literal_entry`、`570 #guard list_literal_entry`、`577 #guard list_literal_entry`、`579 #guard list_literal_entry`、`580 #guard list_literal_entry`、`587 #guard list_literal_entry`、`588 #guard list_literal_entry` | 602 | +602/−0 |
| [formal/Benitoite/Release/Refinement/Surface/LogExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/LogExamples.lean) | `74 emit_checked`、`79 handled_checked`、`84 partial_retains_log`、`97 console_pure_rejected`、`117 enabled_checked`、`122 forwarded_checked`、`136 program_checked` | 145 | +145/−0 |
| [formal/Benitoite/Release/Refinement/Surface/MapSetHigherEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/MapSetHigherEntryExamples.lean) | `37 public_defs`、`45 map_map_defs`、`48 map_filter_defs`、`51 set_map_defs`、`54 set_filter_defs`、`303 #guard map_set_higher`、`304 #guard map_set_higher`、`305 #guard map_set_higher`、`306 #guard map_set_higher`、`311 #guard map_set_higher`、`312 #guard map_set_higher`、`316 #guard map_set_higher`、`317 #guard map_set_higher`、`320 #guard map_set_higher`、`321 #guard map_set_higher`、`324 #guard map_set_higher`、`325 #guard map_set_higher`、`329 #guard map_set_higher`、`330 #guard map_set_higher`、`332 #guard map_set_higher` | 347 | +347/−0 |
| [formal/Benitoite/Release/Refinement/Surface/MapSizeRelationEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/MapSizeRelationEntryExamples.lean) | `25 size_lookup`、`27 set_lookup`、`29 remove_lookup`、`31 keys_lookup`、`33 values_lookup`、`298 #guard map_relation_entry`、`299 #guard map_relation_entry`、`301 #guard map_relation_entry`、`302 #guard map_relation_entry`、`305 #guard map_relation_entry`、`306 #guard map_relation_entry`、`309 #guard map_relation_entry`、`310 #guard map_relation_entry`、`313 #guard map_relation_entry`、`315 #guard map_relation_entry`、`318 #guard map_relation_entry`、`319 #guard map_relation_entry`、`321 #guard map_relation_entry`、`325 #guard map_relation_entry`、`326 #guard map_relation_entry`、`328 #guard map_relation_entry`、`330 #guard map_relation_entry`、`331 #guard map_relation_entry`、`333 #guard map_relation_entry` | 342 | +342/−0 |
| [formal/Benitoite/Release/Refinement/Surface/MethodBodyRangeExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/MethodBodyRangeExamples.lean) | `26 body_typed`、`33 implementation_typed`、`62 body_desugar`、`69 implementation_desugar` | 76 | +76/−0 |
| [formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/MethodOperationRangeExamples.lean) | `12 method_input_sound`、`45 method_context_support`、`53 method_checked_typed`、`60 method_forms_typed`、`77 wrong_range_count_rejected`、`86 wrong_range_kind_rejected`、`98 implementation_head_not_scoped`、`105 implementation_head_rejected`、`109 implementation_body_mismatch_rejected`、`115 method_forms_desugar`、`133 operation_input_sound`、`179 source_support`、`182 operation_checked_typed`、`193 operation_forms_typed`、`212 operation_forms_desugar`、`222 resume_range_checked`、`249 nested_lists_checked`、`256 wrong_resume_rejected`、`263 outer_dictionary_typed`、`269 outer_dictionary_checked` | 275 | +275/−0 |
| [formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/MethodRangeExamples.lean) | `45 empty_atoms`、`50 inst_tel`、`55 instantiate_tel`、`60 unit_annotation`、`63 tel_annotation`、`68 done_annotation`、`73 fn_annotation`、`79 head_typed`、`104 one_argument`、`115 value_typed`、`130 call_typed`、`147 pipe_typed` | 158 | +158/−0 |
| [formal/Benitoite/Release/Refinement/Surface/Monad2Examples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Monad2Examples.lean) | `169 cons_ok`、`173 cons_err`、`177 cons_cases`、`188 data_arity`、`192 arity`、`202 foldFn_value`、`216 row_eq`、`218 map_tel`、`227 pure_tel`、`237 apply_tel`、`247 flatMap_tel`、`256 eff_empty_sub`、`260 tvar_annotation`、`263 fun_annotation`、`269 data_annotation`、`281 local_typed`、`286 tvars_kinded`、`296 ok_typed`、`310 err_typed`、`324 call_typed`、`360 ctors_complete`、`364 cases_exhaustive`、`369 var0_data`、`374 test_wf`、`383 no_links_facts`、`387 obs_cases`、`390 path_facts_wf`、`406 cases_typed`、`472 data_shiftV`、`476 fun_shiftV`、`490 fun_norm`、`495 done_bind_tvar`、`500 done_bind_data`、`507 map_body`、`530 pure_body`、`538 flatMap_body`、`560 apply_body`、`596 subst_row`、`606 generic_instantiated`、`614 tapp_annotation`、`634 functor_dict`、`641 generic_annotation`、`647 map_head`、`691 fnTy_annotation`、`696 generic_def_tel`、`704 generic_body`、`735 impl_lookup`、`741 ctor_kind`、`745 super_dict`、`755 functor_typed`、`768 applicative_typed`、`793 monad_typed`、`810 impl_cases`、`823 generic_lookup`、`829 generic_kind`、`835 generic_annotation'`、`842 generic_names`、`845 generic_typed`、`848 program_wellTyped`、`875 class_cases`、`887 sig_scoped`、`901 body_scoped_simp`、`909 impl_head_scoped`、`920 functor_scoped`、`934 applicative_scoped`、`955 monad_scoped`、`972 program_wellFormed`、`1024 value_assumptions`、`1031 desugared_typed` | 1037 | +1037/−0 |
| [formal/Benitoite/Release/Refinement/Surface/NoRangeScopedExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/NoRangeScopedExamples.lean) | `12 example`、`16 example`、`20 example`、`24 example`、`28 example`、`32 example`、`36 example`、`40 example`、`44 example`、`48 example`、`52 example`、`56 example`、`60 example`、`64 example`、`68 example`、`72 example`、`76 example`、`80 example`、`84 example` | 87 | +87/−0 |
| [formal/Benitoite/Release/Refinement/Surface/NonEmptyListEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/NonEmptyListEntryExamples.lean) | `22 append_lookup`、`267 #guard nonempty_entry`、`269 #guard nonempty_entry`、`271 #guard nonempty_entry`、`273 #guard nonempty_entry`、`275 #guard nonempty_entry`、`277 #guard nonempty_entry`、`279 #guard nonempty_entry`、`281 #guard nonempty_entry`、`284 #guard nonempty_entry`、`286 #guard nonempty_entry`、`288 #guard nonempty_entry`、`291 #guard nonempty_entry` | 299 | +299/−0 |
| [formal/Benitoite/Release/Refinement/Surface/NonEmptyPipeEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/NonEmptyPipeEntryExamples.lean) | `252 #guard nonempty_pipe`、`254 #guard nonempty_pipe`、`256 #guard nonempty_pipe`、`259 #guard nonempty_pipe`、`261 #guard nonempty_pipe`、`263 #guard nonempty_pipe`、`264 #guard nonempty_pipe`、`267 #guard nonempty_pipe`、`268 #guard nonempty_pipe`、`274 #guard nonempty_pipe`、`275 #guard nonempty_pipe` | 282 | +282/−0 |
| [formal/Benitoite/Release/Refinement/Surface/OpenMethodRangeExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenMethodRangeExamples.lean) | `42 empty_atoms`、`47 open_tel`、`52 instantiated_tel`、`60 signature_check`、`95 rows_check`、`104 method_head`、`127 caller_inputs_open`、`139 result_annotation`、`146 method_value` | 164 | +164/−0 |
| [formal/Benitoite/Release/Refinement/Surface/OpenScopeExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenScopeExamples.lean) | `64 path_lookup`、`72 standard_registered_sources`、`78 source_entry_forward`、`84 provenance_only_unknown`、`102 different_source_rejected`、`117 different_entry_rejected`、`126 names_complete`、`140 forward_ranges`、`149 pair_fits`、`168 different_variables_counterexamples`、`180 missing_contract_rejected` | 184 | +184/−0 |
| [formal/Benitoite/Release/Refinement/Surface/OpenScopeForwardExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OpenScopeForwardExamples.lean) | `75 widen_lookup`、`77 write_lookup`、`83 open_entry`、`88 range_decision_sound`、`101 closed_entry`、`108 closed_extension`、`131 closed_conservative`、`154 example`、`166 different_source`、`173 different_entry` | 180 | +180/−0 |
| [formal/Benitoite/Release/Refinement/Surface/OperationRangeExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OperationRangeExamples.lean) | `33 source_atoms`、`53 open_tel`、`59 instantiated_tel`、`65 signature_check`、`82 range_arguments`、`90 operation_head`、`109 operation_value`、`115 wrong_kind`、`121 wrong_count`、`126 operation_has_range` | 129 | +129/−0 |
| [formal/Benitoite/Release/Refinement/Surface/OperatorGuideExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OperatorGuideExamples.lean) | `14 add_lookup`、`16 neg_lookup`、`31 input_sound`、`101 guides_supported`、`109 positives`、`122 arity_rejections`、`134 compatibility_rejections`、`140 sort_rejections`、`174 compatibility_boundary`、`185 result_is_distinct`、`189 sort_boundary`、`198 formation_boundary` | 208 | +208/−0 |
| [formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OperatorInferenceExamples.lean) | `17 add_lookup`、`19 sub_lookup`、`21 neg_lookup`、`48 input_sound`、`86 inferred_types`、`101 open_operators`、`117 programs`、`154 generated_boundary`、`163 nonvalues`、`170 Integer_greater_old`、`173 Integer_greater_precise`、`176 Float_greater_old`、`179 Float_greater_precise`、`182 Float_lessOrEqual_old`、`185 Float_lessOrEqual_precise`、`188 Float32_greater_old`、`191 Float32_greater_precise`、`194 Float32_lessOrEqual_old`、`197 Float32_lessOrEqual_precise`、`201 Integer_add_old`、`203 Integer_subtract_old`、`205 Integer_negate_old`、`231 operatorInput_sound`、`296 float_false_branches`、`398 integer_true_branch`、`459 integer_false_branch`、`467 integer_arithmetic`、`497 budget_boundaries`、`509 budget_compatibility`、`547 wrong_sort_boundary`、`559 Float32_greater_delta_old`、`564 Float32_greater_delta_precise`、`568 Float32_lessOrEqual_delta_old`、`573 Float32_lessOrEqual_delta_precise`、`577 Float_greater_delta_old`、`582 Float_greater_delta_precise`、`586 Float_lessOrEqual_delta_old`、`591 Float_lessOrEqual_delta_precise`、`595 Integer_add_delta_old`、`596 Integer_add_delta_precise`、`600 Integer_negate_delta_old`、`601 Integer_negate_delta_precise`、`622 float_actual_replies`、`627 integer_actual_stop`、`638 old_and_precise_programs` | 651 | +651/−0 |
| [formal/Benitoite/Release/Refinement/Surface/OperatorPrecisionExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OperatorPrecisionExamples.lean) | `18 integer_lookup`、`21 float_lookup`、`44 input_sound`、`79 inferred_types`、`90 open_calls`、`104 programs`、`108 replies`、`124 nan_boundary` | 129 | +129/−0 |
| [formal/Benitoite/Release/Refinement/Surface/OuterValueExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/OuterValueExamples.lean) | `64 literal_result`、`70 caller_local`、`77 named_result`、`82 non_value_drops`、`87 pipe_result`、`92 external_table_independent`、`97 nan_result`、`105 dynamic_result`、`115 piped_call_result`、`136 program_accepted`、`142 effect_widening`、`147 named_original_local`、`154 low_budget_fallback` | 157 | +157/−0 |
| [formal/Benitoite/Release/Refinement/Surface/ParenValueEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ParenValueEntryExamples.lean) | `27 subtract_lookup`、`230 #guard paren_entry`、`232 #guard paren_entry`、`234 #guard paren_entry`、`236 #guard paren_entry`、`239 #guard paren_entry`、`240 #guard paren_entry`、`242 #guard paren_entry`、`243 #guard paren_entry`、`245 #guard paren_entry`、`247 #guard paren_entry`、`248 #guard paren_entry`、`249 #guard paren_entry`、`251 #guard paren_entry`、`252 #guard paren_entry` | 260 | +260/−0 |
| [formal/Benitoite/Release/Refinement/Surface/PredicateBranchEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateBranchEntryExamples.lean) | `32 characters_lookup`、`35 path_lookup`、`37 host_lookup`、`39 fromCharacters_lookup`、`44 characters_api`、`46 path_api`、`48 host_api`、`50 fromCharacters_api`、`54 parsed_data`、`58 parsed_relative`、`61 parsed_host`、`399 #guard predicate_branch`、`400 #guard predicate_branch`、`401 #guard predicate_branch`、`402 #guard predicate_branch`、`403 #guard predicate_branch`、`404 #guard predicate_branch`、`405 #guard predicate_branch`、`406 #guard predicate_branch`、`407 #guard predicate_branch`、`408 #guard predicate_branch`、`412 #guard predicate_branch`、`413 #guard predicate_branch`、`414 #guard predicate_branch`、`415 #guard predicate_branch`、`416 #guard predicate_branch`、`417 #guard predicate_branch`、`418 #guard predicate_branch`、`419 #guard predicate_branch`、`420 #guard predicate_branch`、`421 #guard predicate_branch`、`422 #guard predicate_branch`、`423 #guard predicate_branch`、`424 #guard predicate_branch`、`425 #guard predicate_branch`、`438 #guard predicate_branch`、`439 #guard predicate_branch`、`440 #guard predicate_branch`、`442 #guard predicate_branch`、`443 #guard predicate_branch`、`444 #guard predicate_branch`、`445 #guard predicate_branch`、`446 #guard predicate_branch`、`447 #guard predicate_branch`、`448 #guard predicate_branch`、`449 #guard predicate_branch`、`450 #guard predicate_branch`、`451 #guard predicate_branch` | 461 | +461/−0 |
| [formal/Benitoite/Release/Refinement/Surface/PredicateMainExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateMainExamples.lean) | `30 main_fresh`、`33 includes`、`68 prepared`、`76 input_sound`、`108 resolved_main`、`113 checker_succeeds`、`129 entry_succeeds`、`135 resolved_defs`、`141 names_complete`、`158 support`、`177 wellFormed`、`206 source_wellFormed`、`228 typed`、`237 core_wellFormed`、`251 rows_valid`、`263 ready`、`272 main_guarantees`、`303 main_observations` | 342 | +342/−0 |
| [formal/Benitoite/Release/Refinement/Surface/PredicateProjectionTableExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateProjectionTableExamples.lean) | `10 valid`、`15 signature_lookup`、`20 external_formed`、`26 conditions` | 32 | +32/−0 |
| [formal/Benitoite/Release/Refinement/Surface/PredicateRowCollectionExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateRowCollectionExamples.lean) | `17 selected`、`20 contains`、`24 contains_block`、`29 valid`、`44 prepared_expr`、`51 prepared_block` | 57 | +57/−0 |
| [formal/Benitoite/Release/Refinement/Surface/PredicateRowsTableExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateRowsTableExamples.lean) | `13 composed_fresh`、`21 valid`、`37 signature_lookup`、`41 conditions` | 46 | +46/−0 |
| [formal/Benitoite/Release/Refinement/Surface/RangeAdmissibilityExample.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/RangeAdmissibilityExample.lean) | `47 atoms`、`52 norm_argument`、`55 argument_rename`、`59 argument_subst`、`63 values`、`91 open_admits`、`95 instantiated_argument`、`100 instantiated_admits_rejected`、`115 argument_annotation`、`121 argument_sourceScoped`、`126 admissible`、`143 argument_not_rangesScoped0`、`149 signature_instance_rejected`、`156 instantiated_value_rejected`、`165 instantiated_source_rejected`、`180 instantiated_body_rejected`、`187 realizes`、`194 code_sourceScoped`、`200 witness_call_rejected` | 213 | +213/−0 |
| [formal/Benitoite/Release/Refinement/Surface/RangeClauseExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/RangeClauseExamples.lean) | `12 ClauseAllowed.user`、`17 HasClausesQ.issue_rejected`、`26 OpenSurface.HasClausesQ.issue_rejected`、`51 user_clause_accepted`、`65 standard_issue_clause_rejected`、`76 open_user_clause_accepted`、`91 open_standard_issue_clause_rejected`、`112 nested_argument_not_normal`、`118 nested_signature_wf`、`122 nested_clause_no_ranges`、`142 nested_clause_open` | 165 | +165/−0 |
| [formal/Benitoite/Release/Refinement/Surface/RangeFunctionExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/RangeFunctionExamples.lean) | `49 inspectDecl_tel`、`51 inspectSig_tel`、`54 inspectSig_scoped`、`66 inspect_range`、`70 inspect_annotation`、`79 inspect_kinded`、`101 instance_val`、`105 empty_atoms`、`110 inspect_instTel`、`119 inspect_primitiveAdmissible`、`137 inspect_signatureInstance`、`159 inspect_admissible`、`166 same_range_argument`、`173 inspect_openTel`、`179 inspect_empty_instantiated`、`186 inspect_openSignature`、`192 inspect_head`、`209 forward_head`、`229 source_call`、`291 inspect_source_body`、`297 forward_source_body`、`303 inspect_source_scoped`、`307 forward_source_scoped`、`312 standard_no_host_range`、`332 endpoint_tel`、`334 endpoint_lookup`、`338 endpoint_primitive_scoped`、`350 endpoint_range`、`372 endpoint_open_instantiated`、`383 endpoint_signature`、`421 endpoint_primitiveAdmissible`、`441 endpoint_head`、`475 endpoint_standard_source_body`、`509 inspect_def_wellTyped`、`519 forward_def_wellTyped`、`528 path_forward_def_wellTyped`、`532 host_primitive_def_wellTyped`、`536 endpoint_primitive_def_wellTyped`、`541 endpoint_standard_def_wellTyped` | 560 | +560/−0 |
| [formal/Benitoite/Release/Refinement/Surface/RangeLeafExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/RangeLeafExamples.lean) | `16 length_lookup`、`19 length_scoped`、`32 length_primitive`、`38 length_signature`、`66 list_length_reference` | 80 | +80/−0 |
| [formal/Benitoite/Release/Refinement/Surface/RangeProjectionEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/RangeProjectionEntryExamples.lean) | `25 comparison_lookup`、`76 rows_refs`、`77 rows_measures`、`79 rows_names`、`83 rows_composed`、`102 example`、`103 example`、`104 example`、`105 example`、`106 example`、`107 example`、`108 example`、`109 example`、`110 example`、`113 example`、`114 example`、`116 example`、`119 example`、`121 example`、`125 example`、`127 example`、`198 projectionTermOf_rows`、`201 example`、`202 example`、`203 example`、`205 projectionFields_names`、`235 agreement_checked`、`241 agreement`、`469 #guard range_projection`、`470 #guard range_projection`、`471 #guard range_projection`、`472 #guard range_projection`、`474 #guard range_projection`、`475 #guard range_projection`、`476 #guard range_projection`、`477 #guard range_projection`、`479 #guard range_projection`、`480 #guard range_projection`、`481 #guard range_projection`、`482 #guard range_projection`、`484 #guard range_projection`、`485 #guard range_projection`、`486 #guard range_projection`、`487 #guard range_projection`、`489 #guard range_projection`、`490 #guard range_projection`、`491 #guard range_projection`、`492 #guard range_projection`、`495 #guard range_projection`、`496 #guard range_projection`、`497 #guard range_projection`、`498 #guard range_projection`、`499 #guard range_projection`、`500 #guard range_projection`、`501 #guard range_projection`、`503 #guard range_projection`、`504 #guard range_projection`、`505 #guard range_projection`、`508 #guard range_projection`、`509 #guard range_projection`、`510 #guard range_projection`、`511 #guard range_projection`、`512 #guard range_projection`、`513 #guard range_projection`、`514 #guard range_projection`、`516 #guard range_projection`、`517 #guard range_projection`、`518 #guard range_projection`、`519 #guard range_projection`、`521 #guard range_projection`、`522 #guard range_projection`、`530 #guard range_projection`、`531 #guard range_projection`、`532 #guard range_projection`、`533 #guard range_projection`、`536 #guard range_projection`、`538 #guard range_projection`、`540 #guard range_projection`、`544 #guard range_projection`、`545 #guard range_projection`、`546 #guard range_projection`、`551 #guard range_projection`、`553 #guard range_projection` | 573 | +573/−0 |
| [formal/Benitoite/Release/Refinement/Surface/RangeSignatureExample.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/RangeSignatureExample.lean) | `33 admits_and_sat`、`37 values`、`59 argument_normal`、`63 mapped_atoms`、`69 mapped_empty`、`74 result_annotation`、`80 signature_tel`、`85 instantiated_tel`、`93 admissible`、`109 signature_instance`、`130 surface_typed`、`140 body_typed`、`144 code_sourceScoped`、`149 telescope_sourceScoped`、`162 signature_not_scoped`、`169 closed_argument`、`175 argument_changes`、`185 instantiated_value_rejected`、`207 instantiated_body_rejected`、`224 admissibility_premises_insufficient` | 240 | +240/−0 |
| [formal/Benitoite/Release/Refinement/Surface/SafeGetEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/SafeGetEntryExamples.lean) | `24 le_lookup`、`27 lt_lookup`、`434 #guard safe_get`、`435 #guard safe_get`、`446 #guard safe_get`、`447 #guard safe_get`、`448 #guard safe_get`、`450 #guard safe_get`、`453 #guard safe_get`、`454 #guard safe_get`、`456 #guard safe_get`、`457 #guard safe_get`、`458 #guard safe_get`、`459 #guard safe_get`、`461 #guard safe_get`、`465 #guard safe_get`、`466 #guard safe_get`、`468 #guard safe_get`、`469 #guard safe_get`、`472 #guard safe_get`、`474 #guard safe_get`、`483 #guard safe_get`、`484 #guard safe_get`、`485 #guard safe_get`、`487 #guard safe_get`、`491 #guard safe_get`、`492 #guard safe_get`、`494 #guard safe_get`、`496 #guard safe_get`、`517 #guard safe_get`、`520 #guard safe_get`、`521 #guard safe_get`、`522 #guard safe_get` | 536 | +536/−0 |
| [formal/Benitoite/Release/Refinement/Surface/ScopeConnectionExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ScopeConnectionExamples.lean) | `75 run_ok`、`92 table_sound`、`108 accepted`、`111 check_rhs`、`115 check_connection`、`126 project_reach`、`132 project_required`、`139 project_connection`、`147 project_typed`、`155 project_typed_of_typed`、`165 project_typed_of_typed_extend`、`177 check_core`、`208 program_check_connection`、`232 request_accepted`、`238 request_connection` | 256 | +256/−0 |
| [formal/Benitoite/Release/Refinement/Surface/ScopeFactExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ScopeFactExamples.lean) | `21 entryScope_numbered`、`25 body_records_numbered`、`30 inverted_ports_unknown`、`37 known_request_bound`、`48 widen_data` | 59 | +59/−0 |
| [formal/Benitoite/Release/Refinement/Surface/ScopeRequestExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ScopeRequestExamples.lean) | `20 request_connection_ok` | 43 | +43/−0 |
| [formal/Benitoite/Release/Refinement/Surface/SetSizeRelationEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/SetSizeRelationEntryExamples.lean) | `26 size_lookup`、`28 add_lookup`、`30 remove_lookup`、`32 union_lookup`、`34 intersection_lookup`、`36 difference_lookup`、`307 #guard set_relation_entry`、`308 #guard set_relation_entry`、`311 #guard set_relation_entry`、`312 #guard set_relation_entry`、`315 #guard set_relation_entry`、`317 #guard set_relation_entry`、`320 #guard set_relation_entry`、`321 #guard set_relation_entry`、`323 #guard set_relation_entry`、`326 #guard set_relation_entry`、`327 #guard set_relation_entry`、`329 #guard set_relation_entry`、`332 #guard set_relation_entry`、`334 #guard set_relation_entry`、`336 #guard set_relation_entry`、`338 #guard set_relation_entry`、`341 #guard set_relation_entry`、`344 #guard set_relation_entry`、`347 #guard set_relation_entry`、`349 #guard set_relation_entry`、`352 #guard set_relation_entry`、`354 #guard set_relation_entry`、`356 #guard set_relation_entry`、`358 #guard set_relation_entry` | 367 | +367/−0 |
| [formal/Benitoite/Release/Refinement/Surface/ValueBindingAcceptanceExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ValueBindingAcceptanceExamples.lean) | `46 dependent_named`、`65 dependent_program` | 66 | +66/−0 |
| [formal/Benitoite/Release/Refinement/Surface/ValueBindingExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ValueBindingExamples.lean) | `16 example`、`21 example`、`23 example`、`25 example`、`29 example`、`31 example`、`34 example`、`38 example`、`43 example`、`45 example`、`47 example`、`49 example`、`57 example`、`61 example`、`93 checked_integer`、`94 checked_float64`、`95 checked_float32`、`96 example`、`97 example`、`98 example`、`99 example`、`100 example`、`101 example`、`102 example`、`103 example`、`104 example`、`105 example`、`106 example`、`107 checked_data`、`110 reject_claimed_integer`、`111 reject_claimed_float64`、`114 example`、`118 example`、`123 example`、`124 example`、`126 example`、`128 example`、`131 example`、`136 example`、`139 example`、`140 example`、`143 example`、`151 #eval show` | 160 | +160/−0 |
| [formal/Benitoite/Release/Refinement/Surface/ValueBindingInferExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ValueBindingInferExamples.lean) | `66 positive_call`、`71 public_entry`、`76 named_arguments`、`81 elements_and_fields`、`88 open_positive_call`、`91 open_arguments_elements_fields`、`98 non_value`、`103 low_budget_legacy`、`108 pipe_argument`、`120 sequence_order`、`128 ordinary_sequence`、`132 function_local`、`137 nan32_element`、`143 budget_unknown`、`165 owner_constructor_order`、`180 nonempty_certificate_legacy` | 184 | +184/−0 |
| [formal/Benitoite/Release/Refinement/Surface/ValueCallEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ValueCallEntryExamples.lean) | `49 #guard accepted`、`50 #guard`、`51 #guard`、`63 #guard accepted`、`64 #guard accepted`、`65 #guard`、`66 #guard`、`79 #guard accepted`、`80 #guard accepted`、`81 #guard`、`82 #guard`、`96 #guard accepted`、`97 #guard`、`98 #guard accepted`、`99 #guard`、`115 #guard accepted`、`116 #guard`、`133 #guard acceptedOperation`、`134 #guard`、`143 #guard accepted`、`144 #guard`、`145 #guard`、`156 #guard accepted`、`157 #guard`、`158 #guard accepted`、`159 #guard`、`169 #guard accepted`、`170 #guard`、`186 #guard accepted`、`187 #guard`、`188 #guard accepted`、`189 #guard`、`201 #guard accepted`、`202 #guard`、`211 #guard accepted`、`212 #guard accepted`、`214 #guard accepted`、`215 #guard`、`218 #guard` | 224 | +224/−0 |
| [formal/Benitoite/Release/Refinement/SurfaceCheckedMainExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceCheckedMainExamples.lean) | `42 main_fresh`、`46 includes`、`72 ready`、`81 wellFormed`、`112 main_lookup`、`115 only_main`、`121 constructor_member`、`126 fields_support`、`130 declaration_cases`、`143 input_sound`、`173 declarations_extend`、`183 standard_lookup`、`187 linked_main_lookup`、`190 declaration_support`、`196 definition_support`、`210 signatures_agree`、`219 wrong_signature_rejected`、`231 realizes`、`244 names_complete`、`257 definitions_support`、`265 accept_names_complete`、`277 standardInstantiation`、`291 standardHead`、`302 bindResult`、`309 bindValue`、`316 bindMaximum`、`326 arguments_inferred`、`350 arguments_synthesized`、`369 call_inferred`、`398 body_inferred`、`437 expected_guide`、`440 values_recheck`、`451 call_recheck`、`462 block_recheck`、`467 guide_support`、`475 body_result`、`489 definition_check`、`503 checker_succeeds`、`518 acceptance_succeeds`、`522 entry_succeeds`、`526 main_guarantees`、`539 main_config_guarantees` | 555 | +555/−0 |
| [formal/Benitoite/Release/Refinement/SurfaceConfigTargetExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceConfigTargetExamples.lean) | `32 stateful`、`37 lift_io`、`42 config_facts`、`49 passwd_not_allowed`、`62 config_main_observed`、`83 config_narrow_rejected`、`109 config_no_write_event_passwd`、`124 config_readCall_no_passwd`、`145 config_readCall_observed`、`152 config_readCall_allowed` | 164 | +164/−0 |
| [formal/Benitoite/Release/Refinement/SurfaceMainExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceMainExamples.lean) | `20 main_fresh`、`24 includes`、`50 ready`、`58 source_types`、`71 wellFormed`、`101 checked`、`120 guarantees`、`127 example`、`134 main_guarantees`、`143 example`、`147 example`、`157 example`、`169 prepare_source`、`199 example`、`225 example` | 231 | +231/−0 |
| [formal/Benitoite/Release/Refinement/SurfaceTargetClauseExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceTargetClauseExamples.lean) | `70 wrong_of_clauses`、`83 etc_not_clauseIxOk`、`96 etc_instantiated`、`111 etcRead_typed`、`168 opSig_text`、`171 opSig_etcText`、`174 opSig_etcBytes`、`180 rows_read`、`189 wrong_rule_admits`、`240 reach_etc`、`246 etc_step`、`254 etcBound_not_allows_data`、`263 wrong_rule_unsound`、`272 handleEtc_start`、`288 handleEtc_rejected`、`321 logs_instantiated`、`336 logsRead_typed`、`388 opSig_topText`、`392 opSig_topBytes`、`398 handleLogs_typed`、`431 handleLogsClosure_typed`、`439 handleLogs_start`、`455 handleLogs_never_observes_data`、`475 handleLogs_reach_allowed` | 510 | +510/−0 |
| [formal/Benitoite/Release/Refinement/SurfaceTargetCoverExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceTargetCoverExamples.lean) | `93 exact_covered`、`98 mainEff_covers`、`109 narrow_not_sub`、`119 check_instantiated`、`129 read_instantiated`、`142 table_check`、`143 table_read`、`145 result_arity`、`148 error_arity`、`151 checkTy_annotation`、`156 readResult_annotation`、`160 pathTy_annotation`、`163 check_ranges`、`172 read_ranges`、`181 check_admissible`、`197 read_admissible`、`212 check_instance`、`232 read_instance`、`252 check_head`、`262 read_head`、`274 empty_sub`、`281 mainEff_annotation`、`288 check_typed`、`313 read_typed_in`、`337 read_typed`、`350 cons_ok`、`357 var0_data`、`362 armCtx_obs`、`366 ok_test_wf`、`372 not_ok_test_wf`、`376 no_links_facts`、`380 okAlt_ty`、`396 wildAlt_ty`、`406 arms_typed`、`436 arms_exhaustive`、`443 body_typed`、`452 gDef_tel`、`453 hDef_tel`、`455 g_lookup`、`457 g_instantiated`、`461 narrow_annotation`、`467 g_head`、`502 callG_typed`、`522 mainDef_tel`、`524 defTable_cases`、`535 param_annotation`、`542 wellFormed`、`582 wellTyped`、`615 hasFile`、`618 hasMain`、`624 ready`、`640 check_delta`、`656 main_reach`、`670 program_target_sound`、`679 main_reach_allowed`、`692 passwd_not_allowed`、`701 main_never_passwd` | 709 | +709/−0 |
| [formal/Benitoite/Release/Refinement/SurfaceTargetObservedExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceTargetObservedExamples.lean) | `46 readSig_tel`、`49 mainDef_tel`、`51 main_annotation`、`55 result_arity`、`58 ret_annotation`、`64 done_annotation`、`71 wellFormed`、`92 read_instR`、`97 read_instantiated`、`101 read_admissible`、`116 read_instance`、`131 read_head`、`139 empty_sub`、`143 read_typed`、`172 wellTyped`、`193 hasFile`、`196 hasMain`、`199 ready`、`213 reach`、`227 data_obs`、`230 passwd_obs`、`235 main_observed`、`263 passwd_not_allowed`、`273 wrong_rule_unsound`、`292 narrow_rejected` | 313 | +313/−0 |
| [formal/Benitoite/Release/Refinement/SurfaceTargetReachExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceTargetReachExamples.lean) | `39 table_print`、`41 printSig_tel`、`43 mainDef_tel`、`45 main_annotation`、`50 wellFormed`、`70 print_instR`、`73 print_instantiated`、`77 print_admissible`、`91 print_instance`、`106 print_head`、`114 empty_sub`、`118 print_typed`、`144 wellTyped`、`165 hasFile`、`168 hasMain`、`174 ready`、`187 reach`、`194 print_step`、`203 main_reach` | 214 | +214/−0 |
| [formal/Benitoite/Release/Refinement/SurfaceTargetStepExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceTargetStepExamples.lean) | `35 passwd_read_allowed`、`44 passwd_write_not_allowed`、`52 program_facts`、`59 sig_write`、`60 sig_read`、`64 no_write_event_passwd`、`89 instantiated`、`103 result_annotation`、`107 arguments`、`160 readComp_typed`、`167 readClosure_typed`、`176 readClosure_start`、`189 readCall_no_passwd`、`209 readCall_observed`、`217 readCall_allowed` | 229 | +229/−0 |
| [formal/Benitoite/Release/Refinement/SurfaceTargetWriteExamples.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceTargetWriteExamples.lean) | `100 exact_covered`、`105 mainEff_covers`、`116 narrow_not_sub`、`127 check_instantiated`、`137 write_instantiated`、`150 table_check`、`151 table_write`、`153 result_arity`、`156 error_arity`、`159 checkTy_annotation`、`164 writeResult_annotation`、`168 pathTy_annotation`、`171 check_ranges`、`180 write_ranges`、`189 check_admissible`、`205 write_admissible`、`220 check_instance`、`240 write_instance`、`261 check_head`、`271 write_head`、`283 empty_sub`、`290 mainEff_annotation`、`297 check_typed`、`322 write_typed_in`、`352 write_typed`、`365 cons_ok`、`372 var0_data`、`377 armCtx_obs`、`381 ok_test_wf`、`387 not_ok_test_wf`、`391 no_links_facts`、`395 okAlt_ty`、`414 cons_err`、`418 err_test_wf`、`424 not_err_test_wf`、`428 errAlt_ty`、`446 nodup_map_inj`、`458 result_mem`、`463 result_ctor`、`480 ctors_complete`、`489 arms_exhaustive`、`498 gDef_tel`、`499 hDef_tel`、`501 g_lookup`、`503 g_instantiated`、`507 narrow_annotation`、`513 g_head`、`548 callG_typed`、`568 fDef_tel`、`570 f_lookup`、`572 f_instantiated`、`577 main_annotation`、`580 f_head`、`615 callF_typed`、`635 arms_typed`、`669 body_typed`、`676 mainDef_tel`、`678 defTable_cases`、`691 param_annotation`、`697 write_body_scoped`、`703 wellFormed`、`749 wellTyped`、`789 hasFile`、`792 hasMain`、`798 ready`、`814 check_delta`、`830 main_reach`、`846 program_target_sound`、`855 main_reach_allowed`、`868 passwd_not_allowed`、`877 main_never_passwd` | 885 | +885/−0 |
| [formal/Benitoite/Release/Refinement/TypeSubstGateExamples.lean](../../../../../formal/Benitoite/Release/Refinement/TypeSubstGateExamples.lean) | `7 singleton_kinded`、`16 single_input`、`51 gate_op_bytes`、`78 op_rejects_constructor`、`84 gate_fun_list`、`125 gate_meth_tvar`、`222 gate_annotation_escape`、`247 gate_annotation_lam`、`283 tapp_rejects_wrong_arity`、`289 gate_list_constructor`、`308 fail_body_typed`、`319 gate_fail_body`、`363 fun_rejects_value`、`369 gate_fail_clause`、`387 nested_empty_accepted`、`394 nested_op_accepted`、`417 body_param_no_context`、`426 body_param_input`、`440 arms_child_input`、`453 clauses_child_input` | 471 | +471/−0 |
| [formal/Benitoite/Release/Refinement/TypedMeaningExamples.lean](../../../../../formal/Benitoite/Release/Refinement/TypedMeaningExamples.lean) | `7 month_typed`、`19 typed_entries`、`28 month_entries`、`36 empty_entries`、`42 nonempty_entries`、`57 unknown_eval`、`60 unknown_typed`、`68 unknown_entries`、`79 thirteen_rejected`、`86 reject_top`、`90 reject_list`、`104 selfUnknown_eval`、`106 selfUnknown_typed`、`126 selfUnknown_entries`、`134 unknown_not_excluded`、`144 close_depType`、`147 dependent_capture_entries`、`158 cap_month`、`165 nonempty_capture_coverage` | 181 | +181/−0 |
| `formal/Benitoite/Release/SubstExamples.lean` | ファイル名が指す比較入力・期待／読者 | — | +0/−43 |
| `formal/Benitoite/Release/TargetReachExamples.lean` | ファイル名が指す比較入力・期待／読者 | — | +0/−247 |
| `formal/Benitoite/Release/TargetStepExamples.lean` | ファイル名が指す比較入力・期待／読者 | — | +0/−163 |
| [formal/Benitoite/Scope/CompatExamples.lean](../../../../../formal/Benitoite/Scope/CompatExamples.lean) | `24 example`、`26 example`、`47 wide_canonical`、`50 top_canonical`、`53 wide_covers_top`、`59 top_covers_wide`、`66 semCovers_not_eq`、`75 no_eq_of_semCovers`、`85 #guard`、`87 #guard` | 89 | +4/−9 |
| [formal/Benitoite/Scope/InferenceExamples.lean](../../../../../formal/Benitoite/Scope/InferenceExamples.lean) | `92 patternBound_sound`、`128 checkRun_some`、`139 checkRule_sound`、`168 checkRule_index_agrees`、`196 patternRule_sound`、`228 valueRule_sound`、`295 absArgs_models`、`313 step_sound`、`353 steps_sound`、`367 requiredIndex_sound`、`385 checked_hasTypeV`、`400 requiredIndex_range_independent`、`406 localState_same_scope`、`411 checkRun_known_redundant`、`425 checkRun_ok_mem`、`438 checkPathDelta_known_redundant`、`485 toyTable_sound`、`508 #guard`、`511 #guard`、`513 #guard`、`515 #guard`、`516 #guard`、`519 #guard`、`522 minimal_sound`、`527 minimal_checked`、`537 #guard`、`539 #guard`、`543 #guard`、`546 #guard`、`549 #guard`、`552 #guard`、`554 #guard ScopeState.requiredIndex`、`556 #guard` | 558 | +12/−12 |
| [formal/Benitoite/Scope/RepresentationExamplesI.lean](../../../../../formal/Benitoite/Scope/RepresentationExamplesI.lean) | `38 within_sound`、`42 within_refl`、`45 within_trans`、`63 digit_lt`、`70 charsCode_injective`、`94 tri_lt`、`103 tri_eq_div`、`113 pair_injective`、`125 wordsCode_injective`、`139 ScopeRange.code_injective`、`171 toRelease_ofRelease`、`176 ofRelease_injective`、`180 toRelease_eq_some`、`206 code_injective`、`242 liftAtoms_ofRelease`、`251 liftAtoms_injective`、`256 liftAtoms_nonTop`、`260 liftAtoms_single`、`307 pathIn_ne_of_ne`、`313 holds_widen`、`332 readTextIn_op`、`335 readTextIn_same_range`、`340 readTextIn_target_allowed`、`348 example`、`349 example`、`350 example`、`351 example`、`352 example`、`354 #guard allows`、`355 #guard allows`、`356 #guard`、`357 #guard`、`358 #guard`、`359 #guard`、`360 #guard Atom.toRelease`、`361 #guard Atom.toRelease`、`362 #guard liftAtoms`、`363 #guard` | 365 | +3/−3 |
| [formal/Benitoite/Scope/SignatureExamples.lean](../../../../../formal/Benitoite/Scope/SignatureExamples.lean) | `98 HasTypeVs.getElem?`、`109 HasTypeV.widen`、`149 Entry.inst_names`、`150 Entry.inst_opEff`、`151 Entry.inst_kind`、`152 Entry.inst_shape`、`153 Entry.inst_neffs`、`154 Entry.inst_params_length`、`195 Table.isResourceTy_eq_top`、`224 shapeOk_old`、`244 shapeOk_single`、`261 single_inst_top_eff`、`268 single_inst_same_range`、`313 target_sound`、`362 io_response_typed`、`381 fieldNew_iff_old`、`396 fieldNew_extend`、`424 clause_arg_typed`、`538 #guard shapeOk`、`539 #guard shapeOk`、`540 #guard shapeOk`、`541 #guard shapeOk`、`542 #guard shapeOk`、`543 #guard shapeOk`、`544 #guard shapeOk`、`545 #guard shapeOk`、`546 #guard shapeOk`、`549 #guard`、`550 #guard`、`551 #guard`、`552 #guard`、`553 #guard`、`559 #guard`、`560 #guard`、`561 #guard`、`562 #guard`、`563 #guard`、`565 #guard`、`567 #guard clauseIndex`、`568 #guard clauseIndex`、`569 #guard clauseIndex`、`570 #guard clauseIndex`、`572 #guard exampleTable.isResourceTy`、`573 #guard`、`577 writeTextIn_shapeOk`、`579 writeTextIn_inst_nonTop`、`584 writeTextIn_inst_top_eq_old`、`587 writeTextIn_key_independent`、`591 dataA_mem`、`593 dataA_sub_dataTree`、`604 widen_example`、`609 isResourceTy_indexed`、`616 writeTextIn_not_endpoint`、`634 checkPathIn_delta_typed`、`664 widenPathIn_delta_typed` | 675 | +18/−18 |
| [formal/Benitoite/Scope/SwitchExamples.lean](../../../../../formal/Benitoite/Scope/SwitchExamples.lean) | `40 mem_path_kind`、`46 dataTree_wf`、`51 exampleTable_valKind_pathIn`、`54 pathIn_typed_iff`、`69 writeTextIn_eff`、`72 writeTextIn_admissible`、`78 write_obs_of_shape`、`91 checkPathDelta_ok`、`104 check_then_write`、`125 #guard checkPathDelta`、`126 #guard checkPathDelta`、`128 check_then_write_example`、`139 minimal_then_write`、`153 valA_narrow`、`156 widen_admissible`、`160 widen_same_value`、`163 widen_typed`、`171 widen_not_admissible`、`180 widen_then_write_same_target`、`207 #guard outerLog`、`208 #guard clauseIndex`、`211 captured_arg_typed`、`215 logsTree_wf`、`218 log_clause_obs`、`233 outerLog_excludes_data`、`245 forward_clause`、`279 #guard outerSave`、`281 #guard clauseIndex`、`283 outerSave_no_user`、`293 saveOp_not_builtin`、`298 reportsTree_wf`、`302 save_clause`、`318 save_example`、`343 #guard saveOp.NoRVar`、`344 #guard`、`345 #guard`、`348 inst_of_noRVar`、`356 saveOp_params_inst`、`361 rvar_uninhabited`、`367 printLine_inst`、`371 print_obs_nil`、`388 nonTopI_not_lifted`、`402 nonTopI_union_empty`、`407 oldTop_union_empty_I`、`433 nonTopIx_not_lifted`、`449 nonTopIx_union_empty`、`454 oldTop_union_empty_Ix`、`460 #guard`、`461 #guard`、`484 tyA_iff`、`502 tyA_canonical`、`508 tyA_widen` | 515 | +20/−21 |
| `formal/Benitoite/Surface/BuilderExamples.lean` | ファイル名が指す比較入力・期待／読者 | — | +0/−319 |
| `formal/Benitoite/Surface/CheckAcceptExamples.lean` | ファイル名が指す比較入力・期待／読者 | — | +0/−165 |
| `formal/Benitoite/Surface/CheckExamples.lean` | ファイル名が指す比較入力・期待／読者 | — | +0/−1059 |
| `formal/Benitoite/Surface/CheckToolsExamples.lean` | ファイル名が指す比較入力・期待／読者 | — | +0/−396 |
| `formal/Benitoite/Surface/ClauseIxExamples.lean` | ファイル名が指す比較入力・期待／読者 | — | +0/−146 |
| `formal/Benitoite/Surface/CoverExamples.lean` | 網羅性・到達不能と反例 | — | +0/−562 |
| `formal/Benitoite/Surface/Examples.lean` | ファイル名が指す比較入力・期待／読者 | — | +0/−656 |
| `formal/Benitoite/Surface/FailureExamples.lean` | ファイル名が指す比較入力・期待／読者 | — | +0/−147 |
| `formal/Benitoite/Surface/FiniteExamples.lean` | ファイル名が指す比較入力・期待／読者 | — | +0/−57 |
| `formal/Benitoite/Surface/LogExamples.lean` | ファイル名が指す比較入力・期待／読者 | — | +0/−141 |
| `formal/Benitoite/Surface/Monad2Examples.lean` | ファイル名が指す比較入力・期待／読者 | — | +0/−485 |
| `formal/Benitoite/Surface/NoFailCheckExamples.lean` | ファイル名が指す比較入力・期待／読者 | — | +0/−54 |
| `formal/Benitoite/Surface/ScopeAcceptExamples.lean` | 範囲・起点・上限 | — | +0/−230 |
| `formal/Benitoite/Surface/ScopeLowerExamples.lean` | 範囲・起点・上限 | — | +0/−296 |
| `formal/Benitoite/Surface/ScopeSoundExamples.lean` | 範囲・起点・上限 | — | +0/−266 |
| `formal/Benitoite/Surface/ScopeStateExamples.lean` | 範囲・起点・上限 | — | +0/−209 |

### 別名ファイル中の Lean の例（190 ファイル）

| ファイル | 契約・入口または例 | 行数 | 差分 |
| --- | --- | --- | --- |
| [formal/Benitoite/Checked/Access.lean](../../../../../formal/Benitoite/Checked/Access.lean) | `54 example` | 58 | +1/−1 |
| [formal/Benitoite/Checked/Range.lean](../../../../../formal/Benitoite/Checked/Range.lean) | `101 example` | 105 | +1/−1 |
| [formal/Benitoite/Checked/Scope.lean](../../../../../formal/Benitoite/Checked/Scope.lean) | `720 #guard decide`、`729 #guard`、`736 #guard decide`、`749 #guard hostIs`、`751 #guard pathIs`、`757 #guard endpointIs`、`758 #guard endpointIs`、`761 #guard endpointIs`、`763 #guard endpointIs`、`765 #guard endpointIs`、`768 #guard endpointIs`、`769 #guard endpointIs`、`771 #guard endpointIs`、`772 #guard endpointIs`、`774 #guard endpointIs`、`785 #guard hostIs`、`786 #guard hostIs`、`788 #guard hostIs`、`790 #guard hostIs`、`793 #guard hostIs`、`794 #guard hostIs`、`795 #guard host32.normalize`、`797 #guard hostIs`、`799 #guard hostIs`、`800 #guard hostIs`、`802 #guard endpointIs`、`803 #guard endpointIs`、`806 #guard decide`、`807 #guard` | 810 | +6/−6 |
| [formal/Benitoite/Interval/Analyze.lean](../../../../../formal/Benitoite/Interval/Analyze.lean) | `205 example`、`219 example`、`237 example`、`267 example`、`294 example`、`308 example`、`320 example`、`331 example` | 340 | +2/−2 |
| [formal/Benitoite/Interval/Arithmetic.lean](../../../../../formal/Benitoite/Interval/Arithmetic.lean) | `744 example`、`761 example`、`786 example`、`800 example`、`818 example`、`833 example`、`851 example`、`864 example`、`880 example`、`902 example`、`920 example`、`934 example`、`948 example`、`958 example`、`977 example`、`986 example`、`996 example`、`1005 example`、`1028 example` | 1045 | +4/−4 |
| [formal/Benitoite/Interval/BudgetAnalyze.lean](../../../../../formal/Benitoite/Interval/BudgetAnalyze.lean) | `485 #guard`、`507 #guard`、`518 #guard`、`531 #guard`、`540 #guard`、`551 #guard`、`563 #guard`、`577 #guard`、`597 #guard` | 615 | +189/−7 |
| [formal/Benitoite/Interval/Domain.lean](../../../../../formal/Benitoite/Interval/Domain.lean) | `14 example`、`30 example`、`33 example`、`36 example`、`40 example`、`45 example` | 49 | +4/−224 |
| [formal/Benitoite/Interval/Environment.lean](../../../../../formal/Benitoite/Interval/Environment.lean) | `713 example` | 720 | +1/−1 |
| [formal/Benitoite/Interval/Eval.lean](../../../../../formal/Benitoite/Interval/Eval.lean) | `2413 example`、`2434 example`、`2447 example`、`2459 example`、`2473 example`、`2508 example`、`2548 example`、`2567 example`、`2584 example`、`2608 example`、`2632 example`、`2640 example` | 2666 | +1/−1 |
| [formal/Benitoite/Interval/EvalClosed.lean](../../../../../formal/Benitoite/Interval/EvalClosed.lean) | `1012 #guard`、`1025 #guard`、`1037 #guard` | 1046 | +1/−1 |
| [formal/Benitoite/Interval/Flow.lean](../../../../../formal/Benitoite/Interval/Flow.lean) | `1375 example`、`1386 example`、`1397 example`、`1411 example`、`1426 example`、`1440 example`、`1458 example`、`1477 example`、`1486 example`、`1497 example`、`1506 example`、`1514 example`、`1529 example`、`1541 example`、`1552 example`、`1577 example`、`1592 example`、`1606 example`、`1626 example`、`1641 example` | 1654 | +6/−6 |
| [formal/Benitoite/Interval/Identity.lean](../../../../../formal/Benitoite/Interval/Identity.lean) | `366 example` | 387 | +1/−1 |
| [formal/Benitoite/Interval/Range.lean](../../../../../formal/Benitoite/Interval/Range.lean) | `212 example`、`226 example`、`1512 example`、`1550 example`、`1582 example`、`1613 example`、`1625 example`、`1692 example` | 1700 | +2/−2 |
| [formal/Benitoite/Interval/Sound.lean](../../../../../formal/Benitoite/Interval/Sound.lean) | `4060 #guard`、`4090 #guard`、`4103 #guard`、`4112 example`、`4127 #guard`、`4148 #guard` | 4169 | +91/−23 |
| [formal/Benitoite/Interval/SurfaceSyntax.lean](../../../../../formal/Benitoite/Interval/SurfaceSyntax.lean) | `416 example` | 446 | +446/−0 |
| [formal/Benitoite/Release/BuiltinTable.lean](../../../../../formal/Benitoite/Release/BuiltinTable.lean) | `192 example`、`195 example`、`197 example`、`200 example`、`203 example`、`209 example`、`218 example`、`224 example`、`226 example`、`228 example`、`234 example`、`238 example`、`242 example`、`245 example`、`249 example`、`255 example`、`260 example` | 268 | +3/−3 |
| [formal/Benitoite/Release/Coverage.lean](../../../../../formal/Benitoite/Release/Coverage.lean) | `1935 example`、`1986 example`、`2006 example`、`2017 example`、`2024 example`、`2030 example`、`2037 example`、`2042 example`、`2047 example`、`2050 example`、`2056 example`、`2079 example`、`2086 example`、`2106 example`、`2111 example`、`2114 example`、`2119 example`、`2124 example`、`2129 example`、`2133 example`、`2136 example`、`2151 example`、`2162 example`、`2168 example`、`2176 example`、`2181 example`、`2186 example`、`2191 example`、`2195 example`、`2204 example`、`2208 example`、`2218 example`、`2224 example`、`2229 example`、`2234 example`、`2241 example`、`2246 example`、`2258 example`、`2263 example`、`2268 example`、`2276 example`、`2281 example`、`2285 example`、`2293 example`、`2295 example` | 2300 | +4/−4 |
| [formal/Benitoite/Release/EffectCover.lean](../../../../../formal/Benitoite/Release/EffectCover.lean) | `402 #guard`、`403 #guard`、`404 #guard`、`405 #guard`、`406 #guard`、`407 #guard`、`408 #guard`、`409 #guard`、`410 #guard`、`411 #guard` | 415 | +12/−12 |
| [formal/Benitoite/Release/Model.lean](../../../../../formal/Benitoite/Release/Model.lean) | `251 example`、`256 example`、`261 example`、`268 example`、`282 example`、`287 example`、`295 example`、`326 example`、`332 example`、`343 example` | 349 | +4/−108 |
| [formal/Benitoite/Release/Order/Range.lean](../../../../../formal/Benitoite/Release/Order/Range.lean) | `365 #guard rangeCompare`、`366 #guard rangeCompare`、`367 #guard rangeCompare`、`368 #guard rangeCompare`、`369 #guard ixCompare`、`370 #guard ixCompare`、`371 #guard ixCompare`、`373 #guard rangeCompare`、`375 #guard rangeCompare` | 378 | +1/−1 |
| [formal/Benitoite/Release/RangeInst.lean](../../../../../formal/Benitoite/Release/RangeInst.lean) | `1072 example`、`1074 example`、`1080 example`、`1083 example`、`1106 example`、`1120 example`、`1124 example`、`1131 example`、`1140 example` | 1158 | +13/−15 |
| [formal/Benitoite/Release/RangeWF.lean](../../../../../formal/Benitoite/Release/RangeWF.lean) | `426 example`、`429 example`、`432 example`、`436 example`、`443 example` | 452 | +9/−9 |
| [formal/Benitoite/Release/Refinement/ApplicationInputs.lean](../../../../../formal/Benitoite/Release/Refinement/ApplicationInputs.lean) | `10 example`、`34 example`、`83 example` | 94 | +94/−0 |
| [formal/Benitoite/Release/Refinement/AtErrorReaders.lean](../../../../../formal/Benitoite/Release/Refinement/AtErrorReaders.lean) | `60 example`、`80 example`、`97 example` | 103 | +103/−0 |
| [formal/Benitoite/Release/Refinement/AtPatternText.lean](../../../../../formal/Benitoite/Release/Refinement/AtPatternText.lean) | `49 example`、`56 example`、`66 example`、`72 example` | 75 | +75/−0 |
| [formal/Benitoite/Release/Refinement/AtPrepare.lean](../../../../../formal/Benitoite/Release/Refinement/AtPrepare.lean) | `502 example`、`532 example`、`539 example`、`546 example` | 555 | +555/−0 |
| [formal/Benitoite/Release/Refinement/AtTargets.lean](../../../../../formal/Benitoite/Release/Refinement/AtTargets.lean) | `74 example`、`98 example`、`102 example`、`112 example`、`122 example`、`127 example`、`139 example`、`147 example`、`155 example` | 167 | +167/−0 |
| [formal/Benitoite/Release/Refinement/BooleanResult.lean](../../../../../formal/Benitoite/Release/Refinement/BooleanResult.lean) | `42 example`、`47 example`、`52 example` | 63 | +63/−0 |
| [formal/Benitoite/Release/Refinement/CanonicalCells.lean](../../../../../formal/Benitoite/Release/Refinement/CanonicalCells.lean) | `82 example`、`91 example`、`100 example`、`109 example`、`117 example`、`130 example` | 145 | +145/−0 |
| [formal/Benitoite/Release/Refinement/CanonicalValues.lean](../../../../../formal/Benitoite/Release/Refinement/CanonicalValues.lean) | `127 example`、`134 example`、`142 example`、`155 example`、`231 example`、`239 example`、`245 example`、`397 example`、`480 example`、`512 example`、`520 example`、`528 example`、`534 example`、`545 example`、`554 example`、`560 example`、`568 example`、`584 example` | 612 | +612/−0 |
| [formal/Benitoite/Release/Refinement/CollectionInversion.lean](../../../../../formal/Benitoite/Release/Refinement/CollectionInversion.lean) | `147 example`、`155 example`、`163 example` | 169 | +169/−0 |
| [formal/Benitoite/Release/Refinement/ComputationInversion.lean](../../../../../formal/Benitoite/Release/Refinement/ComputationInversion.lean) | `157 example`、`164 example` | 172 | +172/−0 |
| [formal/Benitoite/Release/Refinement/CoverageRuntime.lean](../../../../../formal/Benitoite/Release/Refinement/CoverageRuntime.lean) | `288 example` | 305 | +305/−0 |
| [formal/Benitoite/Release/Refinement/CoverageShow.lean](../../../../../formal/Benitoite/Release/Refinement/CoverageShow.lean) | `97 example`、`99 example`、`101 example`、`103 example`、`104 example`、`106 example`、`107 example`、`109 example`、`118 example`、`134 example`、`155 example`、`166 example` | 173 | +173/−0 |
| [formal/Benitoite/Release/Refinement/CurrentSignatureRows.lean](../../../../../formal/Benitoite/Release/Refinement/CurrentSignatureRows.lean) | `79 example`、`81 example`、`83 example`、`85 example`、`87 example` | 91 | +91/−0 |
| [formal/Benitoite/Release/Refinement/EffectTargets.lean](../../../../../formal/Benitoite/Release/Refinement/EffectTargets.lean) | `136 example`、`141 example`、`144 example`、`149 example`、`152 example`、`156 example`、`161 example`、`174 example`、`183 example`、`190 example`、`194 example`、`206 example`、`222 example`、`305 example`、`314 example`、`363 example` | 369 | +369/−0 |
| [formal/Benitoite/Release/Refinement/EmbeddedLocalRefs.lean](../../../../../formal/Benitoite/Release/Refinement/EmbeddedLocalRefs.lean) | `89 example` | 100 | +100/−0 |
| [formal/Benitoite/Release/Refinement/ExternalLeafSelection.lean](../../../../../formal/Benitoite/Release/Refinement/ExternalLeafSelection.lean) | `306 example`、`323 example`、`398 example`、`410 example`、`422 example`、`439 example`、`455 example`、`473 example` | 485 | +485/−0 |
| [formal/Benitoite/Release/Refinement/ExternalModelComposition.lean](../../../../../formal/Benitoite/Release/Refinement/ExternalModelComposition.lean) | `86 example`、`98 example`、`107 example`、`113 example` | 125 | +125/−0 |
| [formal/Benitoite/Release/Refinement/ExternalModelResponse.lean](../../../../../formal/Benitoite/Release/Refinement/ExternalModelResponse.lean) | `39 example` | 48 | +48/−0 |
| [formal/Benitoite/Release/Refinement/ExternalModelTransport.lean](../../../../../formal/Benitoite/Release/Refinement/ExternalModelTransport.lean) | `194 example` | 203 | +203/−0 |
| [formal/Benitoite/Release/Refinement/ExternalModels.lean](../../../../../formal/Benitoite/Release/Refinement/ExternalModels.lean) | `114 example`、`126 example` | 138 | +138/−0 |
| [formal/Benitoite/Release/Refinement/ExternalNominal.lean](../../../../../formal/Benitoite/Release/Refinement/ExternalNominal.lean) | `101 example`、`106 example`、`114 example`、`119 example`、`124 example`、`128 example`、`132 example`、`250 example`、`262 example`、`323 example`、`326 example`、`333 example`、`337 example`、`344 example` | 348 | +348/−0 |
| [formal/Benitoite/Release/Refinement/ExternalSignatureLeaves.lean](../../../../../formal/Benitoite/Release/Refinement/ExternalSignatureLeaves.lean) | `178 example`、`192 example`、`201 example`、`240 example`、`255 example`、`261 example`、`275 example`、`288 example`、`293 example`、`299 example`、`305 example`、`313 example`、`447 example`、`467 example`、`472 example`、`478 example`、`485 example`、`489 example`、`500 example` | 511 | +511/−0 |
| [formal/Benitoite/Release/Refinement/ExternalSurfaceLeaves.lean](../../../../../formal/Benitoite/Release/Refinement/ExternalSurfaceLeaves.lean) | `28 example` | 242 | +242/−0 |
| [formal/Benitoite/Release/Refinement/FirstFailure.lean](../../../../../formal/Benitoite/Release/Refinement/FirstFailure.lean) | `81 example`、`234 example`、`235 example` | 238 | +238/−0 |
| [formal/Benitoite/Release/Refinement/FunctionNameMap.lean](../../../../../formal/Benitoite/Release/Refinement/FunctionNameMap.lean) | `33 example` | 104 | +104/−0 |
| [formal/Benitoite/Release/Refinement/HostRangeParams.lean](../../../../../formal/Benitoite/Release/Refinement/HostRangeParams.lean) | `138 example`、`148 example`、`167 example`、`187 example` | 196 | +196/−0 |
| [formal/Benitoite/Release/Refinement/IntervalControlLeaves.lean](../../../../../formal/Benitoite/Release/Refinement/IntervalControlLeaves.lean) | `104 example`、`110 example`、`116 example`、`122 example`、`126 example`、`130 example`、`134 example`、`165 example`、`195 example` | 201 | +201/−0 |
| [formal/Benitoite/Release/Refinement/IntervalFailure.lean](../../../../../formal/Benitoite/Release/Refinement/IntervalFailure.lean) | `267 #guard`、`275 #guard`、`1110 example`、`1115 example`、`1124 #guard` | 1131 | +1131/−0 |
| [formal/Benitoite/Release/Refinement/IntervalFlowLeaves.lean](../../../../../formal/Benitoite/Release/Refinement/IntervalFlowLeaves.lean) | `263 example`、`276 example`、`291 example`、`306 example`、`321 example`、`337 example`、`355 example`、`373 example`、`391 example`、`409 example`、`427 example`、`445 example`、`464 example`、`483 example`、`497 example`、`511 example`、`529 example`、`550 example`、`572 example`、`593 example`、`609 example`、`623 example`、`641 example`、`662 example`、`684 example`、`705 example`、`721 example`、`735 example`、`753 example`、`774 example`、`796 example`、`817 example`、`865 example`、`866 example`、`882 example`、`1058 example`、`1059 example`、`1060 example`、`1061 example`、`1062 example`、`1064 example`、`1065 example`、`1066 example` | 1068 | +1068/−0 |
| [formal/Benitoite/Release/Refinement/IntervalReport.lean](../../../../../formal/Benitoite/Release/Refinement/IntervalReport.lean) | `140 example`、`157 example`、`166 example` | 203 | +203/−0 |
| [formal/Benitoite/Release/Refinement/LeafInputs.lean](../../../../../formal/Benitoite/Release/Refinement/LeafInputs.lean) | `51 example`、`82 example`、`115 example`、`144 example`、`174 example`、`205 example`、`236 example`、`374 example`、`381 example`、`394 example`、`416 example`、`457 example`、`494 example`、`501 example`、`508 example`、`537 example`、`562 example`、`569 example`、`577 example`、`585 example`、`618 example`、`632 example`、`640 example`、`648 example`、`655 example`、`663 example`、`672 example`、`680 example`、`689 example`、`699 example`、`706 example`、`713 example`、`722 example`、`731 example`、`740 example`、`748 example`、`756 example`、`764 example`、`772 example`、`781 example`、`789 example`、`800 example`、`810 example`、`818 example`、`827 example`、`835 example`、`843 example`、`852 example`、`861 example`、`870 example`、`880 example`、`888 example`、`896 example`、`905 example`、`913 example`、`922 example`、`930 example`、`937 example`、`944 example`、`951 example`、`958 example`、`966 example`、`974 example`、`981 example`、`988 example`、`995 example`、`1002 example`、`1010 example`、`1018 example`、`1031 example`、`1039 example`、`1048 example`、`1058 example`、`1067 example`、`1077 example`、`1085 example`、`1094 example`、`1102 example` | 1111 | +1111/−0 |
| [formal/Benitoite/Release/Refinement/LegacyControlEmbedding.lean](../../../../../formal/Benitoite/Release/Refinement/LegacyControlEmbedding.lean) | `55 example` | 132 | +132/−0 |
| [formal/Benitoite/Release/Refinement/MainConfigTheorems.lean](../../../../../formal/Benitoite/Release/Refinement/MainConfigTheorems.lean) | `334 example`、`342 example`、`354 example` | 359 | +359/−0 |
| [formal/Benitoite/Release/Refinement/MainStatements.lean](../../../../../formal/Benitoite/Release/Refinement/MainStatements.lean) | `98 example`、`99 example`、`102 example`、`103 example` | 107 | +107/−0 |
| [formal/Benitoite/Release/Refinement/MainTheorems.lean](../../../../../formal/Benitoite/Release/Refinement/MainTheorems.lean) | `138 example`、`179 example`、`204 example` | 239 | +239/−0 |
| [formal/Benitoite/Release/Refinement/MappedHostPatterns.lean](../../../../../formal/Benitoite/Release/Refinement/MappedHostPatterns.lean) | `272 example`、`275 example`、`282 example`、`291 example`、`307 example`、`318 example`、`330 example` | 335 | +335/−0 |
| [formal/Benitoite/Release/Refinement/MembershipInferenceBoundary.lean](../../../../../formal/Benitoite/Release/Refinement/MembershipInferenceBoundary.lean) | `49 example`、`53 example` | 61 | +61/−0 |
| [formal/Benitoite/Release/Refinement/MembershipTargets.lean](../../../../../formal/Benitoite/Release/Refinement/MembershipTargets.lean) | `67 example`、`85 example`、`92 example`、`141 example`、`192 example`、`278 example` | 314 | +314/−0 |
| [formal/Benitoite/Release/Refinement/MembershipWiden.lean](../../../../../formal/Benitoite/Release/Refinement/MembershipWiden.lean) | `108 example`、`122 example`、`135 example` | 155 | +155/−0 |
| [formal/Benitoite/Release/Refinement/Model.lean](../../../../../formal/Benitoite/Release/Refinement/Model.lean) | `273 example`、`280 example` | 286 | +286/−0 |
| [formal/Benitoite/Release/Refinement/ModelConstraints.lean](../../../../../formal/Benitoite/Release/Refinement/ModelConstraints.lean) | `48 example`、`90 example`、`297 example`、`302 example`、`310 example`、`323 example`、`331 example`、`338 example` | 350 | +350/−0 |
| [formal/Benitoite/Release/Refinement/ModelHttpApplications.lean](../../../../../formal/Benitoite/Release/Refinement/ModelHttpApplications.lean) | `156 example`、`203 example`、`217 example`、`230 example`、`239 example`、`280 example` | 307 | +307/−0 |
| [formal/Benitoite/Release/Refinement/ModelHttpConditions.lean](../../../../../formal/Benitoite/Release/Refinement/ModelHttpConditions.lean) | `149 example`、`197 example`、`369 example`、`376 example` | 382 | +382/−0 |
| [formal/Benitoite/Release/Refinement/ModelTargets.lean](../../../../../formal/Benitoite/Release/Refinement/ModelTargets.lean) | `220 example`、`268 example`、`487 example`、`494 example`、`506 example`、`513 example` | 519 | +519/−0 |
| [formal/Benitoite/Release/Refinement/ModelTargetsApplications.lean](../../../../../formal/Benitoite/Release/Refinement/ModelTargetsApplications.lean) | `86 example`、`208 example`、`230 example`、`241 example`、`251 example`、`263 example`、`272 example`、`281 example` | 292 | +292/−0 |
| [formal/Benitoite/Release/Refinement/PathBaseDifference.lean](../../../../../formal/Benitoite/Release/Refinement/PathBaseDifference.lean) | `309 example`、`327 example` | 345 | +345/−0 |
| [formal/Benitoite/Release/Refinement/PathBasesTargets.lean](../../../../../formal/Benitoite/Release/Refinement/PathBasesTargets.lean) | `41 example`、`52 example` | 61 | +61/−0 |
| [formal/Benitoite/Release/Refinement/PredicateResponse.lean](../../../../../formal/Benitoite/Release/Refinement/PredicateResponse.lean) | `111 example`、`118 example`、`168 example`、`175 example`、`182 example` | 188 | +188/−0 |
| [formal/Benitoite/Release/Refinement/PreparationTargets.lean](../../../../../formal/Benitoite/Release/Refinement/PreparationTargets.lean) | `100 example`、`108 example`、`113 example`、`119 example` | 126 | +126/−0 |
| [formal/Benitoite/Release/Refinement/ProgramExtension.lean](../../../../../formal/Benitoite/Release/Refinement/ProgramExtension.lean) | `127 example`、`157 example` | 189 | +189/−0 |
| [formal/Benitoite/Release/Refinement/ProgramExtensionTransport.lean](../../../../../formal/Benitoite/Release/Refinement/ProgramExtensionTransport.lean) | `1343 example` | 1374 | +1374/−0 |
| [formal/Benitoite/Release/Refinement/PublicNames.lean](../../../../../formal/Benitoite/Release/Refinement/PublicNames.lean) | `265 example`、`317 example`、`320 example`、`322 example`、`371 example`、`374 example`、`376 example`、`383 example`、`384 example`、`401 example`、`405 example`、`408 example`、`411 example`、`416 example` | 418 | +418/−0 |
| [formal/Benitoite/Release/Refinement/RequestDelta.lean](../../../../../formal/Benitoite/Release/Refinement/RequestDelta.lean) | `272 example`、`283 example`、`313 example`、`331 example`、`362 example`、`400 example`、`407 example`、`422 example`、`429 example`、`435 example`、`457 example`、`480 example`、`485 example`、`492 example` | 521 | +521/−0 |
| [formal/Benitoite/Release/Refinement/RequestValueDelta.lean](../../../../../formal/Benitoite/Release/Refinement/RequestValueDelta.lean) | `141 example`、`153 example` | 163 | +163/−0 |
| [formal/Benitoite/Release/Refinement/ResourceReleaseLeaves.lean](../../../../../formal/Benitoite/Release/Refinement/ResourceReleaseLeaves.lean) | `81 example`、`98 example`、`223 example`、`397 example`、`426 example`、`434 example` | 445 | +445/−0 |
| [formal/Benitoite/Release/Refinement/ResourceReleaseModel.lean](../../../../../formal/Benitoite/Release/Refinement/ResourceReleaseModel.lean) | `55 example`、`71 example` | 75 | +75/−0 |
| [formal/Benitoite/Release/Refinement/ScopeConstraintInstances.lean](../../../../../formal/Benitoite/Release/Refinement/ScopeConstraintInstances.lean) | `72 example`、`78 example`、`95 example`、`96 example` | 100 | +100/−0 |
| [formal/Benitoite/Release/Refinement/ScopeCoverage.lean](../../../../../formal/Benitoite/Release/Refinement/ScopeCoverage.lean) | `25 example`、`29 example`、`33 example`、`37 example`、`84 example`、`87 example`、`91 example`、`95 example`、`98 example`、`108 example`、`112 example`、`117 example`、`124 example`、`131 example`、`136 example`、`139 example`、`154 example`、`159 example`、`165 example`、`170 example` | 174 | +174/−0 |
| [formal/Benitoite/Release/Refinement/ScopeDeclarations.lean](../../../../../formal/Benitoite/Release/Refinement/ScopeDeclarations.lean) | `105 example`、`121 example`、`290 example` | 292 | +292/−0 |
| [formal/Benitoite/Release/Refinement/ScopeDelta.lean](../../../../../formal/Benitoite/Release/Refinement/ScopeDelta.lean) | `320 example`、`355 example`、`362 example`、`376 example`、`389 example`、`399 example`、`418 example`、`421 example` | 433 | +433/−0 |
| [formal/Benitoite/Release/Refinement/ScopeLegacyContracts.lean](../../../../../formal/Benitoite/Release/Refinement/ScopeLegacyContracts.lean) | `41 example`、`45 example`、`52 example`、`58 example`、`64 example`、`69 example`、`72 example`、`75 example` | 82 | +82/−0 |
| [formal/Benitoite/Release/Refinement/ScopeModels.lean](../../../../../formal/Benitoite/Release/Refinement/ScopeModels.lean) | `120 example`、`126 example` | 142 | +142/−0 |
| [formal/Benitoite/Release/Refinement/ScopePublicTyping.lean](../../../../../formal/Benitoite/Release/Refinement/ScopePublicTyping.lean) | `406 example`、`411 example`、`424 example`、`450 example` | 458 | +458/−0 |
| [formal/Benitoite/Release/Refinement/ScopeResponse.lean](../../../../../formal/Benitoite/Release/Refinement/ScopeResponse.lean) | `82 example`、`109 example`、`127 example`、`141 example`、`148 example`、`154 example` | 158 | +158/−0 |
| [formal/Benitoite/Release/Refinement/ScopeSignatureFormation.lean](../../../../../formal/Benitoite/Release/Refinement/ScopeSignatureFormation.lean) | `57 example` | 60 | +60/−0 |
| [formal/Benitoite/Release/Refinement/ScopeSignatures.lean](../../../../../formal/Benitoite/Release/Refinement/ScopeSignatures.lean) | `125 example`、`126 example`、`185 example`、`189 example`、`190 example`、`196 example`、`202 example`、`246 example` | 258 | +258/−0 |
| [formal/Benitoite/Release/Refinement/ScopeValueDelta.lean](../../../../../formal/Benitoite/Release/Refinement/ScopeValueDelta.lean) | `62 example`、`167 example` | 173 | +173/−0 |
| [formal/Benitoite/Release/Refinement/ScopedCallContracts.lean](../../../../../formal/Benitoite/Release/Refinement/ScopedCallContracts.lean) | `65 example`、`79 example`、`97 example`、`108 example`、`117 example`、`127 example`、`136 example`、`148 example` | 161 | +161/−0 |
| [formal/Benitoite/Release/Refinement/ScopedTargetInputs.lean](../../../../../formal/Benitoite/Release/Refinement/ScopedTargetInputs.lean) | `232 example`、`245 example`、`261 example`、`274 example`、`290 example`、`304 example`、`321 example` | 338 | +338/−0 |
| [formal/Benitoite/Release/Refinement/ShapeTargets.lean](../../../../../formal/Benitoite/Release/Refinement/ShapeTargets.lean) | `183 example`、`192 example`、`205 example`、`337 example` | 357 | +357/−0 |
| [formal/Benitoite/Release/Refinement/StandardActualListBodies.lean](../../../../../formal/Benitoite/Release/Refinement/StandardActualListBodies.lean) | `477 example`、`478 example`、`479 example`、`480 example` | 483 | +483/−0 |
| [formal/Benitoite/Release/Refinement/StandardAliasBodies.lean](../../../../../formal/Benitoite/Release/Refinement/StandardAliasBodies.lean) | `430 example`、`432 example` | 435 | +435/−0 |
| [formal/Benitoite/Release/Refinement/StandardArithmeticResponse.lean](../../../../../formal/Benitoite/Release/Refinement/StandardArithmeticResponse.lean) | `279 example`、`283 example`、`290 example`、`294 example`、`298 example`、`302 example`、`306 example`、`310 example`、`314 example`、`318 example`、`322 example`、`326 example`、`330 example`、`334 example`、`338 example`、`342 example`、`346 example`、`350 example`、`354 example`、`358 example`、`362 example`、`366 example`、`370 example`、`374 example`、`378 example`、`382 example`、`386 example` | 389 | +389/−0 |
| [formal/Benitoite/Release/Refinement/StandardBodies.lean](../../../../../formal/Benitoite/Release/Refinement/StandardBodies.lean) | `42 example`、`48 example` | 64 | +64/−0 |
| [formal/Benitoite/Release/Refinement/StandardByteCharacter.lean](../../../../../formal/Benitoite/Release/Refinement/StandardByteCharacter.lean) | `216 example`、`218 example`、`221 example`、`222 example`、`223 example`、`224 example`、`225 example`、`227 example`、`229 example`、`235 example`、`237 example`、`254 example`、`270 example`、`324 example`、`326 example`、`328 example` | 332 | +332/−0 |
| [formal/Benitoite/Release/Refinement/StandardByteStringResponse.lean](../../../../../formal/Benitoite/Release/Refinement/StandardByteStringResponse.lean) | `67 example`、`72 example` | 75 | +75/−0 |
| [formal/Benitoite/Release/Refinement/StandardBytesOrdinaryResponse.lean](../../../../../formal/Benitoite/Release/Refinement/StandardBytesOrdinaryResponse.lean) | `251 example`、`255 example`、`256 example`、`257 example` | 260 | +260/−0 |
| [formal/Benitoite/Release/Refinement/StandardBytesPreciseResponse.lean](../../../../../formal/Benitoite/Release/Refinement/StandardBytesPreciseResponse.lean) | `335 example`、`339 example`、`344 example`、`348 example`、`353 example`、`359 example` | 362 | +362/−0 |
| [formal/Benitoite/Release/Refinement/StandardBytesResponse.lean](../../../../../formal/Benitoite/Release/Refinement/StandardBytesResponse.lean) | `222 example`、`309 example` | 313 | +313/−0 |
| [formal/Benitoite/Release/Refinement/StandardCharacterResponse.lean](../../../../../formal/Benitoite/Release/Refinement/StandardCharacterResponse.lean) | `119 example`、`121 example`、`122 example` | 124 | +124/−0 |
| [formal/Benitoite/Release/Refinement/StandardCollections.lean](../../../../../formal/Benitoite/Release/Refinement/StandardCollections.lean) | `130 example`、`135 example`、`147 example`、`153 example`、`256 example`、`260 example`、`264 example`、`269 example`、`279 example`、`290 example`、`293 example`、`296 example`、`299 example` | 303 | +303/−0 |
| [formal/Benitoite/Release/Refinement/StandardContracts.lean](../../../../../formal/Benitoite/Release/Refinement/StandardContracts.lean) | `87 example` | 96 | +96/−0 |
| [formal/Benitoite/Release/Refinement/StandardConversionResponse.lean](../../../../../formal/Benitoite/Release/Refinement/StandardConversionResponse.lean) | `140 example`、`203 example`、`207 example` | 211 | +211/−0 |
| [formal/Benitoite/Release/Refinement/StandardDecimal.lean](../../../../../formal/Benitoite/Release/Refinement/StandardDecimal.lean) | `180 example`、`184 example`、`185 example`、`187 example`、`189 example`、`196 example`、`202 example`、`208 example`、`213 example`、`216 example`、`218 example`、`222 example`、`279 example`、`281 example`、`285 example`、`287 example`、`309 example`、`312 example`、`380 example` | 456 | +456/−0 |
| [formal/Benitoite/Release/Refinement/StandardDecimalResponse.lean](../../../../../formal/Benitoite/Release/Refinement/StandardDecimalResponse.lean) | `242 example`、`299 example`、`419 example`、`421 example`、`423 example`、`489 example`、`491 example`、`493 example` | 496 | +496/−0 |
| [formal/Benitoite/Release/Refinement/StandardDecodeBodies.lean](../../../../../formal/Benitoite/Release/Refinement/StandardDecodeBodies.lean) | `424 example`、`426 example`、`455 example`、`460 example`、`466 example`、`470 example`、`474 example`、`478 example`、`545 example`、`553 example`、`561 example`、`569 example`、`577 example` | 782 | +782/−0 |
| [formal/Benitoite/Release/Refinement/StandardDecodeComparison.lean](../../../../../formal/Benitoite/Release/Refinement/StandardDecodeComparison.lean) | `163 example`、`236 example`、`242 example` | 252 | +252/−0 |
| [formal/Benitoite/Release/Refinement/StandardEqualityResponse.lean](../../../../../formal/Benitoite/Release/Refinement/StandardEqualityResponse.lean) | `323 example` | 330 | +330/−0 |
| [formal/Benitoite/Release/Refinement/StandardFloat.lean](../../../../../formal/Benitoite/Release/Refinement/StandardFloat.lean) | `70 example`、`74 example`、`81 example`、`88 example`、`94 example`、`97 example`、`157 example`、`161 example`、`168 example`、`175 example`、`181 example`、`184 example`、`189 example` | 196 | +196/−0 |
| [formal/Benitoite/Release/Refinement/StandardFloatMathResponse.lean](../../../../../formal/Benitoite/Release/Refinement/StandardFloatMathResponse.lean) | `162 example`、`164 example`、`165 example` | 167 | +167/−0 |
| [formal/Benitoite/Release/Refinement/StandardHigherPositions.lean](../../../../../formal/Benitoite/Release/Refinement/StandardHigherPositions.lean) | `453 example`、`458 example`、`505 example`、`516 example`、`527 example`、`538 example`、`548 example`、`558 example`、`594 example`、`597 example`、`599 example`、`603 example`、`610 example`、`617 example`、`620 example` | 633 | +633/−0 |
| [formal/Benitoite/Release/Refinement/StandardInteger.lean](../../../../../formal/Benitoite/Release/Refinement/StandardInteger.lean) | `223 example`、`227 example`、`232 example`、`235 example`、`239 example`、`244 example`、`490 example`、`497 example`、`502 example`、`506 example`、`513 example`、`532 example`、`536 example`、`541 example`、`545 example`、`549 example`、`553 example`、`555 example`、`557 example`、`560 example`、`563 example`、`576 example`、`613 example`、`618 example`、`642 example`、`659 example`、`738 example`、`741 example`、`744 example`、`747 example`、`750 example`、`753 example`、`756 example`、`759 example`、`761 example`、`763 example`、`765 example`、`767 example`、`769 example` | 1046 | +1046/−0 |
| [formal/Benitoite/Release/Refinement/StandardIntegerAPI.lean](../../../../../formal/Benitoite/Release/Refinement/StandardIntegerAPI.lean) | `253 example`、`286 example`、`359 example`、`408 example`、`454 example`、`494 example`、`618 example` | 623 | +623/−0 |
| [formal/Benitoite/Release/Refinement/StandardIntegerFailure.lean](../../../../../formal/Benitoite/Release/Refinement/StandardIntegerFailure.lean) | `336 example`、`345 example`、`369 example`、`376 example`、`379 example`、`389 example`、`396 example`、`405 example`、`410 example`、`426 example`、`432 example`、`438 example`、`446 example`、`453 example` | 467 | +467/−0 |
| [formal/Benitoite/Release/Refinement/StandardIntegerResponse.lean](../../../../../formal/Benitoite/Release/Refinement/StandardIntegerResponse.lean) | `135 example` | 144 | +144/−0 |
| [formal/Benitoite/Release/Refinement/StandardIntegerTextResponse.lean](../../../../../formal/Benitoite/Release/Refinement/StandardIntegerTextResponse.lean) | `149 example`、`151 example`、`152 example`、`153 example`、`154 example` | 156 | +156/−0 |
| [formal/Benitoite/Release/Refinement/StandardKeySound.lean](../../../../../formal/Benitoite/Release/Refinement/StandardKeySound.lean) | `296 example`、`304 example`、`309 example`、`315 example`、`320 example` | 327 | +327/−0 |
| [formal/Benitoite/Release/Refinement/StandardKeyTyping.lean](../../../../../formal/Benitoite/Release/Refinement/StandardKeyTyping.lean) | `77 example`、`130 example` | 150 | +150/−0 |
| [formal/Benitoite/Release/Refinement/StandardListBodies.lean](../../../../../formal/Benitoite/Release/Refinement/StandardListBodies.lean) | `560 example`、`641 example`、`642 example`、`643 example`、`644 example`、`668 example`、`674 example`、`689 example`、`722 example`、`726 example`、`727 example`、`732 example`、`776 example`、`783 example`、`791 example`、`797 example`、`911 example`、`914 example`、`919 example`、`921 example`、`937 example`、`944 example`、`950 example` | 961 | +961/−0 |
| [formal/Benitoite/Release/Refinement/StandardListGetPrecisionGap.lean](../../../../../formal/Benitoite/Release/Refinement/StandardListGetPrecisionGap.lean) | `202 example`、`204 example`、`205 example`、`206 example` | 209 | +209/−0 |
| [formal/Benitoite/Release/Refinement/StandardListLengthRelations.lean](../../../../../formal/Benitoite/Release/Refinement/StandardListLengthRelations.lean) | `156 example`、`158 example`、`160 example`、`162 example`、`164 example` | 497 | +497/−0 |
| [formal/Benitoite/Release/Refinement/StandardListRemainingResponse.lean](../../../../../formal/Benitoite/Release/Refinement/StandardListRemainingResponse.lean) | `546 example`、`550 example`、`554 example`、`558 example`、`562 example`、`565 example`、`566 example` | 568 | +568/−0 |
| [formal/Benitoite/Release/Refinement/StandardListResponse.lean](../../../../../formal/Benitoite/Release/Refinement/StandardListResponse.lean) | `222 example`、`297 example` | 302 | +302/−0 |
| [formal/Benitoite/Release/Refinement/StandardMapHigherPrecisionGap.lean](../../../../../formal/Benitoite/Release/Refinement/StandardMapHigherPrecisionGap.lean) | `64 example` | 68 | +68/−0 |
| [formal/Benitoite/Release/Refinement/StandardMapRefinementGap.lean](../../../../../formal/Benitoite/Release/Refinement/StandardMapRefinementGap.lean) | `70 example`、`71 example`、`72 example`、`73 example`、`74 example` | 76 | +76/−0 |
| [formal/Benitoite/Release/Refinement/StandardMapSizeRelations.lean](../../../../../formal/Benitoite/Release/Refinement/StandardMapSizeRelations.lean) | `177 example`、`178 example`、`179 example`、`180 example` | 616 | +616/−0 |
| [formal/Benitoite/Release/Refinement/StandardModelApplication.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelApplication.lean) | `113 example`、`164 example`、`170 example`、`177 example` | 183 | +183/−0 |
| [formal/Benitoite/Release/Refinement/StandardModelCheckInputs.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelCheckInputs.lean) | `94 example` | 155 | +155/−0 |
| [formal/Benitoite/Release/Refinement/StandardModelCollectionRows.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelCollectionRows.lean) | `363 example` | 368 | +368/−0 |
| [formal/Benitoite/Release/Refinement/StandardModelCompletion.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelCompletion.lean) | `300 #guard`、`306 #guard`、`463 example`、`637 example`、`699 example`、`719 example` | 724 | +724/−0 |
| [formal/Benitoite/Release/Refinement/StandardModelComposedRows.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelComposedRows.lean) | `618 example`、`627 example` | 633 | +633/−0 |
| [formal/Benitoite/Release/Refinement/StandardModelConditionInputs.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelConditionInputs.lean) | `187 example`、`203 example`、`216 example`、`226 example` | 244 | +244/−0 |
| [formal/Benitoite/Release/Refinement/StandardModelCore.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelCore.lean) | `119 example` | 125 | +125/−0 |
| [formal/Benitoite/Release/Refinement/StandardModelDeclarations.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelDeclarations.lean) | `805 example`、`832 example` | 836 | +836/−0 |
| [formal/Benitoite/Release/Refinement/StandardModelGeneral.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelGeneral.lean) | `309 example` | 447 | +447/−0 |
| [formal/Benitoite/Release/Refinement/StandardModelNumericRows.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelNumericRows.lean) | `338 example` | 343 | +343/−0 |
| [formal/Benitoite/Release/Refinement/StandardModelOperatorRows.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelOperatorRows.lean) | `269 example` | 273 | +273/−0 |
| [formal/Benitoite/Release/Refinement/StandardModelPredicateInputs.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelPredicateInputs.lean) | `98 example` | 169 | +169/−0 |
| [formal/Benitoite/Release/Refinement/StandardModelProgram.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelProgram.lean) | `235 example` | 239 | +239/−0 |
| [formal/Benitoite/Release/Refinement/StandardModelPureInputs.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelPureInputs.lean) | `711 example` | 729 | +729/−0 |
| [formal/Benitoite/Release/Refinement/StandardModelPureRows.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelPureRows.lean) | `128 example` | 136 | +136/−0 |
| [formal/Benitoite/Release/Refinement/StandardModelResponse.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelResponse.lean) | `81 example`、`96 example`、`117 example`、`121 example`、`126 example`、`130 example`、`135 example`、`154 example`、`164 example`、`171 example`、`179 example`、`199 example`、`205 example`、`214 example`、`222 example`、`229 example`、`250 example`、`256 example`、`265 example`、`274 example`、`282 example`、`289 example`、`298 example`、`305 example`、`318 example`、`323 example` | 332 | +332/−0 |
| [formal/Benitoite/Release/Refinement/StandardModelWellFormed.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelWellFormed.lean) | `482 example` | 490 | +490/−0 |
| [formal/Benitoite/Release/Refinement/StandardNumericRemainingResponse.lean](../../../../../formal/Benitoite/Release/Refinement/StandardNumericRemainingResponse.lean) | `358 example`、`376 example`、`379 example`、`380 example`、`381 example`、`382 example`、`383 example`、`384 example`、`385 example`、`386 example`、`387 example`、`388 example` | 391 | +391/−0 |
| [formal/Benitoite/Release/Refinement/StandardOrderResponse.lean](../../../../../formal/Benitoite/Release/Refinement/StandardOrderResponse.lean) | `348 example`、`355 example`、`359 example`、`363 example`、`367 example`、`371 example`、`375 example`、`379 example`、`383 example`、`387 example`、`391 example`、`395 example`、`399 example`、`403 example`、`407 example`、`411 example`、`415 example`、`419 example`、`423 example`、`427 example`、`431 example`、`435 example`、`439 example`、`443 example`、`447 example`、`451 example`、`455 example`、`459 example`、`463 example`、`467 example`、`471 example`、`475 example`、`479 example`、`483 example`、`487 example`、`491 example`、`495 example`、`499 example`、`503 example`、`507 example`、`511 example`、`515 example`、`519 example`、`523 example`、`527 example`、`531 example`、`535 example`、`539 example`、`543 example` | 546 | +546/−0 |
| [formal/Benitoite/Release/Refinement/StandardOrdinaryCoreBodies.lean](../../../../../formal/Benitoite/Release/Refinement/StandardOrdinaryCoreBodies.lean) | `447 example`、`448 example` | 451 | +451/−0 |
| [formal/Benitoite/Release/Refinement/StandardOrdinaryCoreProgram.lean](../../../../../formal/Benitoite/Release/Refinement/StandardOrdinaryCoreProgram.lean) | `1418 example`、`1419 example`、`1420 example`、`1421 example` | 1424 | +1424/−0 |
| [formal/Benitoite/Release/Refinement/StandardOrdinaryListBodies.lean](../../../../../formal/Benitoite/Release/Refinement/StandardOrdinaryListBodies.lean) | `519 example`、`520 example` | 523 | +523/−0 |
| [formal/Benitoite/Release/Refinement/StandardOrdinarySignatureChecks.lean](../../../../../formal/Benitoite/Release/Refinement/StandardOrdinarySignatureChecks.lean) | `13 example`、`17 example`、`21 example`、`25 example`、`29 example`、`33 example`、`37 example`、`41 example`、`45 example`、`49 example`、`53 example`、`57 example`、`61 example`、`65 example`、`69 example`、`73 example`、`77 example`、`81 example`、`85 example`、`89 example`、`93 example`、`97 example`、`101 example`、`105 example`、`109 example`、`113 example`、`117 example`、`121 example`、`125 example`、`129 example`、`133 example`、`137 example`、`141 example`、`145 example`、`149 example`、`153 example`、`157 example`、`161 example`、`165 example`、`169 example`、`173 example`、`177 example`、`181 example`、`185 example`、`189 example`、`193 example`、`197 example`、`201 example`、`205 example`、`209 example`、`213 example`、`217 example`、`221 example`、`225 example`、`229 example`、`233 example`、`237 example`、`241 example`、`245 example`、`249 example`、`253 example`、`257 example`、`261 example`、`265 example`、`269 example`、`273 example`、`277 example`、`281 example`、`285 example`、`289 example`、`293 example`、`297 example`、`301 example`、`305 example`、`309 example`、`313 example`、`317 example`、`321 example`、`325 example`、`329 example`、`333 example`、`337 example`、`341 example`、`345 example`、`349 example`、`353 example`、`357 example`、`361 example`、`365 example`、`369 example`、`373 example`、`377 example`、`381 example` | 386 | +386/−0 |
| [formal/Benitoite/Release/Refinement/StandardPureResults.lean](../../../../../formal/Benitoite/Release/Refinement/StandardPureResults.lean) | `25 example`、`66 example` | 210 | +210/−0 |
| [formal/Benitoite/Release/Refinement/StandardRecordFields.lean](../../../../../formal/Benitoite/Release/Refinement/StandardRecordFields.lean) | `246 example`、`256 example` | 273 | +273/−0 |
| [formal/Benitoite/Release/Refinement/StandardSafeAccess.lean](../../../../../formal/Benitoite/Release/Refinement/StandardSafeAccess.lean) | `169 example`、`175 example`、`200 example`、`207 example` | 213 | +213/−0 |
| [formal/Benitoite/Release/Refinement/StandardSafeAnnotations.lean](../../../../../formal/Benitoite/Release/Refinement/StandardSafeAnnotations.lean) | `320 example`、`324 example`、`325 example`、`326 example`、`327 example`、`328 example` | 331 | +331/−0 |
| [formal/Benitoite/Release/Refinement/StandardSafeBodies.lean](../../../../../formal/Benitoite/Release/Refinement/StandardSafeBodies.lean) | `471 example`、`475 example`、`492 example`、`540 example`、`1174 example`、`1175 example`、`1176 example` | 1852 | +1852/−0 |
| [formal/Benitoite/Release/Refinement/StandardSafeFieldGap.lean](../../../../../formal/Benitoite/Release/Refinement/StandardSafeFieldGap.lean) | `113 example`、`114 example`、`116 example`、`117 example`、`118 example`、`119 example`、`122 example` | 123 | +123/−0 |
| [formal/Benitoite/Release/Refinement/StandardSafeSlice.lean](../../../../../formal/Benitoite/Release/Refinement/StandardSafeSlice.lean) | `342 example`、`347 example`、`366 example`、`369 example`、`370 example`、`371 example` | 376 | +376/−0 |
| [formal/Benitoite/Release/Refinement/StandardScalarResponse.lean](../../../../../formal/Benitoite/Release/Refinement/StandardScalarResponse.lean) | `271 example`、`371 example`、`373 example`、`375 example`、`377 example`、`498 example`、`566 example` | 570 | +570/−0 |
| [formal/Benitoite/Release/Refinement/StandardSetSizeRelations.lean](../../../../../formal/Benitoite/Release/Refinement/StandardSetSizeRelations.lean) | `234 example`、`235 example`、`236 example`、`237 example`、`238 example`、`239 example` | 733 | +733/−0 |
| [formal/Benitoite/Release/Refinement/StandardStringOrdinaryResponse.lean](../../../../../formal/Benitoite/Release/Refinement/StandardStringOrdinaryResponse.lean) | `342 example`、`346 example`、`347 example`、`348 example` | 467 | +467/−0 |
| [formal/Benitoite/Release/Refinement/StandardVariance.lean](../../../../../formal/Benitoite/Release/Refinement/StandardVariance.lean) | `317 example`、`324 example`、`337 example`、`352 example`、`360 example`、`369 example` | 382 | +382/−0 |
| [formal/Benitoite/Release/Refinement/Step.lean](../../../../../formal/Benitoite/Release/Refinement/Step.lean) | `348 example` | 356 | +356/−0 |
| [formal/Benitoite/Release/Refinement/StringMembership.lean](../../../../../formal/Benitoite/Release/Refinement/StringMembership.lean) | `20 example`、`26 example` | 40 | +40/−0 |
| [formal/Benitoite/Release/Refinement/Surface/Aliases.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Aliases.lean) | `433 example`、`438 example`、`439 example`、`440 example` | 442 | +442/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckArguments.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckArguments.lean) | `1189 example` | 1195 | +1195/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckPreparation.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckPreparation.lean) | `326 example`、`333 example` | 340 | +340/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckSubtyping.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckSubtyping.lean) | `372 example`、`381 example`、`386 example`、`392 example` | 402 | +402/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckSupport.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckSupport.lean) | `237 example` | 240 | +240/−0 |
| [formal/Benitoite/Release/Refinement/Surface/CheckVariance.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckVariance.lean) | `303 example`、`307 example`、`311 example`、`316 example`、`320 example` | 326 | +326/−0 |
| [formal/Benitoite/Release/Refinement/Surface/PredicateSimulationObservations.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationObservations.lean) | `93 example` | 103 | +103/−0 |
| [formal/Benitoite/Release/Refinement/Surface/PredicateSimulationTerminal.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationTerminal.lean) | `126 example` | 139 | +139/−0 |
| [formal/Benitoite/Release/Refinement/Surface/Predicates.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Predicates.lean) | `94 example`、`95 example`、`96 example`、`97 example`、`100 example`、`101 example`、`103 example`、`104 example`、`107 example`、`110 example`、`112 example`、`124 example`、`127 example` | 131 | +131/−0 |
| [formal/Benitoite/Release/Refinement/Surface/RangeAliases.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/RangeAliases.lean) | `131 example` | 137 | +137/−0 |
| [formal/Benitoite/Release/Refinement/Surface/RangeStandard.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/RangeStandard.lean) | `195 example`、`199 example` | 225 | +225/−0 |
| [formal/Benitoite/Release/Refinement/Surface/Rules.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Rules.lean) | `1199 example`、`1200 example`、`1201 example`、`1203 example`、`1204 example`、`1205 example`、`1206 example`、`1207 example` | 1209 | +1209/−0 |
| [formal/Benitoite/Release/Refinement/Surface/ScopeAccept.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ScopeAccept.lean) | `691 example`、`696 example`、`700 example`、`705 example`、`710 example`、`714 example`、`723 example`、`727 example`、`731 example`、`746 example`、`750 example` | 755 | +755/−0 |
| [formal/Benitoite/Release/Refinement/Surface/Typing.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Typing.lean) | `70 example` | 74 | +74/−0 |
| [formal/Benitoite/Release/Refinement/SurfaceLibrary.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceLibrary.lean) | `149 example` | 361 | +361/−0 |
| [formal/Benitoite/Release/Refinement/SurfaceStandardSupport.lean](../../../../../formal/Benitoite/Release/Refinement/SurfaceStandardSupport.lean) | `1188 #guard list_length_entry`、`1192 #guard list_length_entry`、`1211 #guard list_length_entry`、`1215 #guard list_length_entry` | 1221 | +1221/−0 |
| [formal/Benitoite/Release/Refinement/TargetModelConditions.lean](../../../../../formal/Benitoite/Release/Refinement/TargetModelConditions.lean) | `56 example` | 63 | +63/−0 |
| [formal/Benitoite/Release/Refinement/TargetTable.lean](../../../../../formal/Benitoite/Release/Refinement/TargetTable.lean) | `33 example` | 37 | +37/−0 |
| [formal/Benitoite/Release/Refinement/TelApplication.lean](../../../../../formal/Benitoite/Release/Refinement/TelApplication.lean) | `160 example`、`173 example`、`180 example`、`202 example`、`229 example` | 237 | +237/−0 |
| [formal/Benitoite/Release/Refinement/ValueInversion.lean](../../../../../formal/Benitoite/Release/Refinement/ValueInversion.lean) | `128 example`、`137 example`、`325 example`、`332 example`、`339 example`、`346 example`、`427 example`、`435 example`、`479 example`、`503 example`、`511 example`、`522 example` | 531 | +531/−0 |
| [formal/Benitoite/Release/TargetTable.lean](../../../../../formal/Benitoite/Release/TargetTable.lean) | `229 example`、`231 example`、`233 example`、`237 example`、`239 example`、`247 example` | 253 | +11/−30 |
| [formal/Benitoite/Scope/Cover.lean](../../../../../formal/Benitoite/Scope/Cover.lean) | `274 #guard`、`275 #guard`、`276 #guard`、`277 #guard`、`278 #guard`、`279 #guard`、`281 #guard`、`282 #guard`、`284 #guard`、`285 #guard`、`286 #guard`、`287 #guard`、`288 #guard`、`289 #guard`、`290 #guard`、`291 #guard`、`293 #guard`、`294 #guard`、`295 #guard`、`297 #guard` | 299 | +3/−3 |
| [formal/Benitoite/Scope/Domain.lean](../../../../../formal/Benitoite/Scope/Domain.lean) | `761 #guard decide`、`762 #guard`、`763 #guard`、`764 #guard decide`、`766 #guard lan24.hi`、`767 #guard`、`768 #guard`、`770 #guard decide`、`772 #guard`、`773 #guard`、`774 #guard decide`、`775 #guard`、`777 #guard`、`778 #guard`、`779 #guard`、`780 #guard decide`、`782 #guard`、`783 #guard`、`785 #guard decide`、`786 #guard`、`787 #guard decide`、`788 #guard`、`790 #guard decide`、`791 #guard`、`793 #guard decide`、`794 #guard`、`795 #guard`、`797 #guard`、`798 #guard decide`、`799 #guard decide`、`800 #guard`、`802 #guard decide`、`803 #guard`、`804 #guard`、`805 #guard decide`、`806 #guard` | 808 | +12/−12 |
| [formal/Benitoite/Scope/IPCover.lean](../../../../../formal/Benitoite/Scope/IPCover.lean) | `507 #guard`、`508 #guard mappedV4.groups`、`509 #guard IPAddr.ofGroups`、`510 #guard IPAddr.ofGroups`、`511 #guard`、`513 #guard mappedV4.family`、`515 #guard decide`、`516 #guard`、`518 #guard lan16.covers`、`519 #guard lan24.covers`、`520 #guard`、`522 #guard`、`523 #guard lanHost.covers`、`525 #guard`、`526 #guard`、`527 #guard`、`528 #guard`、`529 #guard`、`531 #guard`、`532 #guard`、`534 #guard`、`535 #guard` | 537 | +13/−14 |
| [formal/Benitoite/Scope/RangeCover.lean](../../../../../formal/Benitoite/Scope/RangeCover.lean) | `651 #guard`、`652 #guard`、`653 #guard`、`655 #guard`、`656 #guard`、`658 #guard`、`659 #guard`、`660 #guard`、`661 #guard`、`663 #guard`、`664 #guard`、`666 #guard Range.top.covers`、`667 #guard`、`668 #guard`、`669 #guard`、`671 #guard`、`672 #guard`、`673 #guard`、`674 #guard`、`676 #guard`、`677 #guard`、`678 #guard`、`679 #guard`、`680 #guard`、`681 #guard`、`683 #guard`、`684 #guard` | 686 | +14/−14 |
| [formal/Benitoite/Scope/Signature.lean](../../../../../formal/Benitoite/Scope/Signature.lean) | `167 #guard`、`168 #guard decide`、`169 #guard`、`170 #guard` | 172 | +17/−17 |

### 形式比較の検査・固定入力（91 ファイル）

| ファイル | 契約・入口または例 | 行数 | 差分 |
| --- | --- | --- | --- |
| [formal/tests/CertificateScan.lean](../../../../../formal/tests/CertificateScan.lean) | `75 #eval show`、`136 #eval show`、`159 #eval show`、`185 #eval show`、`265 #eval show`、`308 #eval show`、`349 #eval show`、`402 #eval show`、`448 #eval IO.FS.withTempDir`、`496 #eval show` | 520 | +520/−0 |
| [formal/tests/CheckFixedProofCollection.lean](../../../../../formal/tests/CheckFixedProofCollection.lean) | 証明・上限・判定 | 56 | +56/−0 |
| [formal/tests/RecordProjection.lean](../../../../../formal/tests/RecordProjection.lean) | `109 #guard replay`、`110 #guard`、`111 #guard`、`112 #guard`、`113 #guard`、`114 #guard`、`115 #guard`、`117 #guard`、`118 #guard`、`119 #guard`、`120 #guard`、`123 #guard predEq`、`155 #guard measureTypes.all`、`158 #eval show`、`179 #guard measureTypes.all`、`188 #guard observesMeasure`、`195 #guard`、`197 #guard` | 214 | +214/−0 |
| [formal/tests/ResourceQueryPreparation.lean](../../../../../formal/tests/ResourceQueryPreparation.lean) | ファイル名が指す比較入力・期待／読者 | 68 | +68/−0 |
| [formal/tests/StandardBundleCertificates.lean](../../../../../formal/tests/StandardBundleCertificates.lean) | 証明書の照会・再検査 | 204 | +204/−0 |
| [formal/tests/StandardPreparation.lean](../../../../../formal/tests/StandardPreparation.lean) | ファイル名が指す比較入力・期待／読者 | 85 | +85/−0 |
| [formal/tests/batch2-exchange/README.md](../../../../../formal/tests/batch2-exchange/README.md) | 交換の版・構造・判定 | 21 | +3/−3 |
| [formal/tests/batch2-exchange/builtins.json](../../../../../formal/tests/batch2-exchange/builtins.json) | 交換の版・構造・判定 | 112 | +41/−164 |
| [formal/tests/batch2-exchange/corpus.json](../../../../../formal/tests/batch2-exchange/corpus.json) | 交換の版・構造・判定 | 1714 | +343/−143 |
| [formal/tests/batch2-exchange/coverage-program.json](../../../../../formal/tests/batch2-exchange/coverage-program.json) | 網羅性・到達不能と反例 | 95 | +19/−5 |
| [formal/tests/batch2-exchange/coverage.json](../../../../../formal/tests/batch2-exchange/coverage.json) | 網羅性・到達不能と反例 | 125 | +1/−1 |
| [formal/tests/batch2-exchange/stdlib.json](../../../../../formal/tests/batch2-exchange/stdlib.json) | 交換の版・構造・判定 | 17 | +9/−29 |
| [formal/tests/batch3-exchange/README.md](../../../../../formal/tests/batch3-exchange/README.md) | 交換の版・構造・判定 | 12 | +5/−38 |
| [formal/tests/batch3-exchange/builtins.json](../../../../../formal/tests/batch3-exchange/builtins.json) | 交換の版・構造・判定 | 153 | +138/−764 |
| [formal/tests/batch3-exchange/corpus.json](../../../../../formal/tests/batch3-exchange/corpus.json) | 交換の版・構造・判定 | 3878 | +3605/−12066 |
| [formal/tests/batch3-exchange/coverage-program.json](../../../../../formal/tests/batch3-exchange/coverage-program.json) | 網羅性・到達不能と反例 | 95 | +87/−73 |
| [formal/tests/batch3-exchange/coverage.json](../../../../../formal/tests/batch3-exchange/coverage.json) | 網羅性・到達不能と反例 | 125 | +119/−119 |
| [formal/tests/batch3-exchange/manifest.json](../../../../../formal/tests/batch3-exchange/manifest.json) | 交換の版・構造・判定 | 18 | +7/−7 |
| [formal/tests/batch3-exchange/stdlib.json](../../../../../formal/tests/batch3-exchange/stdlib.json) | 交換の版・構造・判定 | 17 | +13/−96 |
| [formal/tests/batch4-exchange/README.md](../../../../../formal/tests/batch4-exchange/README.md) | 交換の版・構造・判定 | 64 | +15/−15 |
| [formal/tests/batch4-exchange/builtins.json](../../../../../formal/tests/batch4-exchange/builtins.json) | 交換の版・構造・判定 | 229 | +194/−1161 |
| [formal/tests/batch4-exchange/corpus.json](../../../../../formal/tests/batch4-exchange/corpus.json) | 交換の版・構造・判定 | 11469 | +11052/−9936 |
| [formal/tests/batch4-exchange/coverage-program.json](../../../../../formal/tests/batch4-exchange/coverage-program.json) | 網羅性・到達不能と反例 | 133 | +123/−102 |
| [formal/tests/batch4-exchange/coverage.json](../../../../../formal/tests/batch4-exchange/coverage.json) | 網羅性・到達不能と反例 | 247 | +236/−236 |
| [formal/tests/batch4-exchange/manifest.json](../../../../../formal/tests/batch4-exchange/manifest.json) | 交換の版・構造・判定 | 19 | +7/−7 |
| [formal/tests/batch4-exchange/stdlib.json](../../../../../formal/tests/batch4-exchange/stdlib.json) | 交換の版・構造・判定 | 17 | +13/−96 |
| [formal/tests/batch5-exchange/README.md](../../../../../formal/tests/batch5-exchange/README.md) | 交換の版・構造・判定 | 9 | +3/−3 |
| [formal/tests/batch5-exchange/builtins.json](../../../../../formal/tests/batch5-exchange/builtins.json) | 交換の版・構造・判定 | 100 | +97/−1030 |
| [formal/tests/batch5-exchange/corpus.json](../../../../../formal/tests/batch5-exchange/corpus.json) | 交換の版・構造・判定 | 6902 | +6766/−6289 |
| [formal/tests/batch5-exchange/coverage-program.json](../../../../../formal/tests/batch5-exchange/coverage-program.json) | 網羅性・到達不能と反例 | 37 | +33/−26 |
| [formal/tests/batch5-exchange/coverage.json](../../../../../formal/tests/batch5-exchange/coverage.json) | 網羅性・到達不能と反例 | 52 | +48/−48 |
| [formal/tests/batch5-exchange/stdlib.json](../../../../../formal/tests/batch5-exchange/stdlib.json) | 交換の版・構造・判定 | 17 | +15/−9 |
| [formal/tests/certificate_scan_inputs.py](../../../../../formal/tests/certificate_scan_inputs.py) | 証明書の照会・再検査 | 189 | +189/−0 |
| [formal/tests/extensible-exchange/README.md](../../../../../formal/tests/extensible-exchange/README.md) | 交換の版・構造・判定 | 15 | +4/−5 |
| [formal/tests/extensible-exchange/builtins.json](../../../../../formal/tests/extensible-exchange/builtins.json) | 交換の版・構造・判定 | 115 | +33/−65 |
| [formal/tests/extensible-exchange/corpus.json](../../../../../formal/tests/extensible-exchange/corpus.json) | 交換の版・構造・判定 | 1279 | +180/−33 |
| [formal/tests/extensible-exchange/coverage-program.json](../../../../../formal/tests/extensible-exchange/coverage-program.json) | 網羅性・到達不能と反例 | 149 | +30/−5 |
| [formal/tests/extensible-exchange/coverage.json](../../../../../formal/tests/extensible-exchange/coverage.json) | 網羅性・到達不能と反例 | 322 | +1/−1 |
| [formal/tests/extensible-exchange/stdlib.json](../../../../../formal/tests/extensible-exchange/stdlib.json) | 交換の版・構造・判定 | 17 | +8/−2 |
| [formal/tests/interval-source-validation/baseline.json](../../../../../formal/tests/interval-source-validation/baseline.json) | 区間と警告位置 | 43 | +43/−0 |
| [formal/tests/interval-source-validation/interval-manifest.json](../../../../../formal/tests/interval-source-validation/interval-manifest.json) | 区間と警告位置 | 7 | +7/−0 |
| [formal/tests/interval-source-validation/interval-material.json](../../../../../formal/tests/interval-source-validation/interval-material.json) | 区間と警告位置 | 7 | +7/−0 |
| [formal/tests/interval-source-validation/interval-observations.json](../../../../../formal/tests/interval-source-validation/interval-observations.json) | 区間と警告位置 | 5 | +5/−0 |
| [formal/tests/interval_range_vm.py](../../../../../formal/tests/interval_range_vm.py) | 区間と警告位置 | 245 | +8/−3 |
| [formal/tests/interval_shift_vm.py](../../../../../formal/tests/interval_shift_vm.py) | 区間と警告位置 | 171 | +2/−2 |
| [formal/tests/interval_source_compare.py](../../../../../formal/tests/interval_source_compare.py) | 区間と警告位置 | 621 | +226/−96 |
| [formal/tests/interval_vm_compare.py](../../../../../formal/tests/interval_vm_compare.py) | 区間と警告位置 | 328 | +5/−6 |
| [formal/tests/named-exchange/README.md](../../../../../formal/tests/named-exchange/README.md) | 交換の版・構造・判定 | 72 | +17/−13 |
| [formal/tests/named-exchange/builtins.json](../../../../../formal/tests/named-exchange/builtins.json) | 交換の版・構造・判定 | 126 | +49/−172 |
| [formal/tests/named-exchange/corpus.json](../../../../../formal/tests/named-exchange/corpus.json) | 交換の版・構造・判定 | 3301 | +632/−273 |
| [formal/tests/named-exchange/coverage-program.json](../../../../../formal/tests/named-exchange/coverage-program.json) | 網羅性・到達不能と反例 | 92 | +19/−5 |
| [formal/tests/named-exchange/coverage.json](../../../../../formal/tests/named-exchange/coverage.json) | 網羅性・到達不能と反例 | 82 | +1/−1 |
| [formal/tests/named-exchange/stdlib.json](../../../../../formal/tests/named-exchange/stdlib.json) | 交換の版・構造・判定 | 33 | +16/−25 |
| [formal/tests/p1_scope.py](../../../../../formal/tests/p1_scope.py) | 範囲・起点・上限 | 276 | +276/−0 |
| [formal/tests/pack_standard_bundle_certificates.py](../../../../../formal/tests/pack_standard_bundle_certificates.py) | 証明書の照会・再検査 | 76 | +76/−0 |
| [formal/tests/range-exchange/standard-scope-declarations.json](../../../../../formal/tests/range-exchange/standard-scope-declarations.json) | 範囲・起点・上限 | 1113 | +1113/−0 |
| [formal/tests/refinement_type_audit.lean](../../../../../formal/tests/refinement_type_audit.lean) | ファイル名が指す比較入力・期待／読者 | 238 | +238/−0 |
| [formal/tests/resource_trace.lean](../../../../../formal/tests/resource_trace.lean) | ファイル名が指す比較入力・期待／読者 | 28 | +28/−0 |
| [formal/tests/resource_trace_v1/file-reader.json](../../../../../formal/tests/resource_trace_v1/file-reader.json) | ファイル名が指す比較入力・期待／読者 | 0 | +1/−0 |
| [formal/tests/resource_trace_v1/file-writer.json](../../../../../formal/tests/resource_trace_v1/file-writer.json) | ファイル名が指す比較入力・期待／読者 | 0 | +1/−0 |
| [formal/tests/resource_trace_v1/http-exchange.json](../../../../../formal/tests/resource_trace_v1/http-exchange.json) | 交換の版・構造・判定 | 0 | +1/−0 |
| [formal/tests/standard_bundle_retry.py](../../../../../formal/tests/standard_bundle_retry.py) | ファイル名が指す比較入力・期待／読者 | 147 | +147/−0 |
| [formal/tests/test_batch2_exchange.py](../../../../../formal/tests/test_batch2_exchange.py) | `test_six_entries`、`test_required_fields_and_old_versions`、`test_dictionary_and_nofail_rejections`、`test_checker_rejects_wrong_error_and_dictionary`、`test_clause_metadata_and_scope`、`test_failure_normalization_keeps_distinct_types`、`test_missing_rust_output_is_not_success`、`test_rust_output_rejects_old_and_mismatched_versions` | 224 | +37/−9 |
| [formal/tests/test_batch3_exchange.py](../../../../../formal/tests/test_batch3_exchange.py) | `test_six_entries`、`test_legacy_builder_fields_are_rejected`、`test_old_versions_are_rejected`、`test_monad2_wrong_super_and_error_type`、`test_missing_or_empty_rust_output_is_not_success`、`test_rust_manifest_rejects_partial_exports` | 169 | +28/−121 |
| [formal/tests/test_batch4_exchange.py](../../../../../formal/tests/test_batch4_exchange.py) | `test_six_entries`、`test_required_builder_fields`、`test_core_builder_fields_are_required_and_unambiguous`、`test_unknown_fields_are_not_discarded`、`test_builder_semantic_rejections`、`test_capture_boundaries`、`test_shared_numbering`、`test_constants_reject_builders`、`test_expected_core_integer_is_bounded`、`test_version_boundaries_and_pairs`、`test_new_corpus_rejects_all_legacy_reference_fields`、`test_integer_readers_and_aliases`、`test_block_preserves_capture_and_return_boundaries`、`test_comparison_keeps_lets_order_and_local_references`、`test_log_effects_cannot_be_hidden` | 316 | +43/−67 |
| [formal/tests/test_batch5_exchange.py](../../../../../formal/tests/test_batch5_exchange.py) | `test_six_entries`、`test_invalid_specs_and_types`、`test_required_fields`、`test_counts_and_direct_head`、`test_formatted_head_identity_and_membership`、`test_format_builtin_references`、`test_old_versions_are_rejected`、`test_catalog_identity_and_required_fields` | 305 | +85/−69 |
| [formal/tests/test_certificate_scan.py](../../../../../formal/tests/test_certificate_scan.py) | 証明書の照会・再検査 | 270 | +270/−0 |
| [formal/tests/test_entry_acceptance.py](../../../../../formal/tests/test_entry_acceptance.py) | ファイル名が指す比較入力・期待／読者 | 159 | +159/−0 |
| [formal/tests/test_extensible_exchange.py](../../../../../formal/tests/test_extensible_exchange.py) | `test_six_entries_share_author_external_and_record_views`、`test_old_versions_are_rejected`、`test_required_new_fields_are_not_defaulted`、`test_invalid_views_are_rejected_instead_of_becoming_closed`、`test_external_match_and_bind_use_their_own_view`、`test_future_display_preserves_type_and_record`、`test_nested_future_values_keep_their_type_display`、`test_metadata_disagreement_and_empty_new_table_are_rejected`、`test_record_flag_must_agree_with_constructor_fields`、`test_record_flags_in_both_documents_must_agree_with_constructor_fields`、`test_program_coverage_uses_view_for_match_and_binding`、`test_synthetic_superclass_unit_is_not_a_function_body`、`test_body_and_constant_packages_are_required`、`test_package_rule_rejects_missing_or_spurious_view_types`、`test_result_and_option_cannot_be_opened`、`test_desugar_rejects_missing_data_metadata_in_both_documents`、`test_duplicate_function_and_method_views_are_rejected`、`test_old_sidecars_are_rejected`、`test_builtin_identity_is_unique_and_standard`、`test_builtin_constructor_shape_is_checked`、`test_constants_cannot_hide_source_matches_or_bindings`、`test_version_pairs_must_agree` | 445 | +78/−81 |
| [formal/tests/test_interval_exchange.py](../../../../../formal/tests/test_interval_exchange.py) | 区間と警告位置 | 1259 | +254/−18 |
| [formal/tests/test_interval_source_validation.py](../../../../../formal/tests/test_interval_source_validation.py) | 区間と警告位置 | 137 | +137/−0 |
| [formal/tests/test_named_exchange.py](../../../../../formal/tests/test_named_exchange.py) | `test_six_entries_accept_independent_input`、`test_whole_corpus_readers_keep_rust_rejections`、`test_selected_definition`、`test_effect_order_and_membership`、`test_implementation_and_method_dictionaries`、`test_old_versions_are_rejected`、`test_required_names_are_not_filled`、`test_stdlib_contract_and_sidecar_identity_are_required`、`test_checker_rejects_false_contracts`、`test_batch_retains_method_names`、`test_implementation_dictionary_names_preserve_the_user_contract`、`test_comparison_preserves_names_and_source_positions`、`test_builtin_operation_contract_matches_the_table`、`test_coverage_rejects_malformed_contract_instead_of_excluding_it` | 510 | +226/−84 |
| [formal/tests/test_named_final.py](../../../../../formal/tests/test_named_final.py) | `test_scoped_documents`、`test_streaming_memory`、`test_prepared_scope_and_routing`、`test_published_proof`、`test_syntax_before_index_errors`、`test_encoding_and_json_diagnostics`、`test_p1_encoding_does_not_change_named_text_input`、`test_indexed_file_and_row_must_still_match` | 431 | +431/−0 |
| [formal/tests/test_proof_recheck.py](../../../../../formal/tests/test_proof_recheck.py) | 証明・上限・判定 | 599 | +599/−0 |
| [formal/tests/test_range_budget_sources.py](../../../../../formal/tests/test_range_budget_sources.py) | 上限・打ち切り・計数 | 151 | +35/−17 |
| [formal/tests/test_range_exchange.py](../../../../../formal/tests/test_range_exchange.py) | `test_fixture_is_not_all_top`、`test_six_entries`、`test_program_coverage_reads_open_range_at_match`、`test_groups_are_non_top_at_both_entries`、`test_surface_check_reasons`、`test_cover_only_effect_bound`、`test_all_top_input_reports_no_ranges`、`test_input_validation`、`test_current_surface_keeps_independent_analysis_and_evaluation`、`test_surface_version_boundaries` | 553 | +130/−171 |
| [formal/tests/test_range_rejections.py](../../../../../formal/tests/test_range_rejections.py) | ファイル名が指す比較入力・期待／読者 | 406 | +109/−88 |
| [formal/tests/test_range_sources.py](../../../../../formal/tests/test_range_sources.py) | ファイル名が指す比較入力・期待／読者 | 340 | +152/−16 |
| [formal/tests/test_record_projection.py](../../../../../formal/tests/test_record_projection.py) | ファイル名が指す比較入力・期待／読者 | 206 | +206/−0 |
| [formal/tests/test_resource_trace.py](../../../../../formal/tests/test_resource_trace.py) | ファイル名が指す比較入力・期待／読者 | 118 | +118/−0 |
| [formal/tests/test_result_annotations.py](../../../../../formal/tests/test_result_annotations.py) | ファイル名が指す比較入力・期待／読者 | 115 | +115/−0 |
| [formal/tests/test_try_exchange.py](../../../../../formal/tests/test_try_exchange.py) | `test_six_entries_accept_new_try_information`、`test_missing_try_fields_are_not_defaulted`、`test_old_versions_are_rejected`、`test_current_input_and_old_version_refusal`、`test_old_document_shape_is_refused_by_version`、`test_try_cannot_silently_drop_other_action_fields`、`test_checker_checks_exchanged_die_contracts`、`test_comparison_preserves_dictionary_references_and_message_lambdas`、`test_remaining_entries_report_independent_mismatches` | 247 | +105/−44 |
| [formal/tests/test_width_exchange.py](../../../../../formal/tests/test_width_exchange.py) | `test_literals_negation_operators_and_interpolation`、`test_invalid_width_and_unsigned_values`、`test_unsigned_zero_negation_is_rejected`、`test_numeric_constant_patterns_are_rejected` | 199 | +80/−50 |
| [formal/tests/try-exchange/README.md](../../../../../formal/tests/try-exchange/README.md) | 交換の版・構造・判定 | 21 | +4/−5 |
| [formal/tests/try-exchange/builtins.json](../../../../../formal/tests/try-exchange/builtins.json) | 交換の版・構造・判定 | 26 | +13/−159 |
| [formal/tests/try-exchange/corpus.json](../../../../../formal/tests/try-exchange/corpus.json) | 交換の版・構造・判定 | 3802 | +301/−70 |
| [formal/tests/try-exchange/corpus20.json](../../../../../formal/tests/try-exchange/corpus20.json) | 交換の版・構造・判定 | 3818 | +3818/−0 |
| [formal/tests/try-exchange/coverage-program.json](../../../../../formal/tests/try-exchange/coverage-program.json) | 網羅性・到達不能と反例 | 81 | +17/−3 |
| [formal/tests/try-exchange/coverage.json](../../../../../formal/tests/try-exchange/coverage.json) | 網羅性・到達不能と反例 | 213 | +1/−1 |
| [formal/tests/try-exchange/stdlib.json](../../../../../formal/tests/try-exchange/stdlib.json) | 交換の版・構造・判定 | 40 | +27/−16 |
| [formal/tests/width-exchange.json](../../../../../formal/tests/width-exchange.json) | 交換の版・構造・判定 | 458 | +444/−45 |

## 取りまとめに判断を求める点

1. 実装メソッドの 5 ケースを通常のゴールデンだけで実行し、局所の二重実行を外すか。局所の原本、写しの一致、実 CLI の短絡、交換の上限と位置は残す。
2. A1（依存 callback の受理）と A2（不可能な枝の効果）を既存の Rust の表に追加するか。A3（外部型の不透明性）を既存の Lean の読者の例に置くか。既存の同じ行が見つかれば追加せず、同じ候補 CLI を増設しない。O118 は作業 ID の一括置換を行わず、既存の鍵・承認を維持したまま、見つけた問題に限って処置する案でよいか。
3. 軽-2 の実測を採り、意図した拒否を確認した場合は期待を拒否に絞るか。打ち切りが出た場合は、上限を据え置いた対照案と原因を先に判断する。
4. DET-L28 / O081 は現行の除外構成がないため未確認として .08・.10 に渡し、成功へ数えない扱いでよいか。架空の機能名・診断・入力は固定しない。

## 取りまとめの判断を受けた Rust の処置

変更前は `7589076f60dfe82bd51dbf2eabdc486d444302e0` である。写しを全比較へ登録した後も残っていた局所ゴールデンの二重実行は、`GOLDEN_ROOTS` の `tests/fixtures/method-proof-steps` 一行を外して解消した。通常ルートの 5 件、`binding-relations` の局所ルートと入力、原本と写しを照合する試験、原本を直接読む `cli_process` と `desugar_export` は残した。本番コードの変更は 0 行である。

変更前との差分では、局所の 21 ファイルと通常ルートの対応する 21 ファイル、二つの manifest、二つの期待台帳、承認文書、原本を読む二つのテストに変更がない。42 ファイルは変更前の Git の内容とバイト単位で一致した。両 manifest では `golden` の `testdata/types/` にある `method-proof-steps-{duplicate,owned,project,zero}` と `trait-proof-steps.bnt` の 5 鍵を確認した。拒否 3 件の表層台帳の鍵、承認先 `formal-surface-approval.md`、証拠参照も差分がなく、証拠欄の SHA-256 は実ファイルと一致した。[採否の記録](../../k10/k10.05/results.md)と[承認の鍵](../../k10/k10.05/j-k10-4.md)も変えていない。

### 追加時の四つの問い

| 追加した行 | 1 観測可能な契約 | 2 捕まえる退行 | 3 既存の検査との差 | 4 専用の差し込み口 |
|---|---|---|---|---|
| A1 `o140_higher_order_contracts` の受理 1 行 | 期待型の `v > a` と渡す関数の `a < v` が等価で、後続引数が先行引数に依存するとき、`a: 1, b: 2` と `b: 2, a: 1` の両方を受理する。 | 記述順で引数の依存を処理して、逆順だけを拒否する。または比較の向きの正規化が崩れ、高階関数へ渡すところで拒否する。 | 既存の O140 は関数の変性を、名前付き引数の既存例は並べ替えや外側の値の代入を確かめる。等価な述語を持つ依存 callback の型の照合と、二通りの引数順の組合せはなかった。 | 既存の `run_rows` と `pipeline::check_files` を使う。本番 API は変えない。 |
| A2 `o138_branch_and_short_circuit_facts` の拒否・受理 2 行 | `x > 0` の枝の中の `not (x > 0)` に置いた呼び出しでも、`Console.Write` を要求する。宣言なしでは呼び出し全体を主位置とする E0501 一件になり、同じ本体に宣言を足すと受理する。 | 条件から到達しないと分かった `if` の枝を効果検査から除くと、宣言のない入力が通る。逆に宣言の照合を誤ると、宣言のある入力も拒否する。 | DET-L24 は名前の診断を確かめる。既存の `impossible_arm_is_still_checked` と `coverage-unreachable-effect` は `match` の網羅性と効果の対照であり、矛盾する二つの条件で分岐事実を作る `if` は通らない。 | 同じ表で診断の件数と主位置を追加確認する。本番 API は変えない。 |

O118 の作業 ID は置換していない。変更した Rust の行に改名が必要な比較鍵や承認参照はなかった。A3 と Lean の軽-2 は Lean の担当へ、DET-L28 は未確認のまま .08・.10 へ引き継ぐ。

差分、ファイルの指紋、参照を静的に照合した。Rust のビルド・テストは実行していない。ゴールデンの変更前後の確認、A1・A2 の局所実行と gc-stress、作業末の検査は [別機の検査](checks-to-run.md)に記す。
