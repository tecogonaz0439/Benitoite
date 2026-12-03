# R70 の検査の割り当て

## 作業末の既定 lib・統合・lint と群の short

B_WORK は前の単位の取り込みの完全 ID、B_STAGE は R70 を始める直前の取りまとめの版。実コマンドに先立ち、同じ指定の `--dry-run` で対象・自動分類・構成を照合する。各 Rust 単位について取りまとめが mpgz690edgew で一度、`scripts/check.sh --level work --base "$B_WORK"` に次表の各ターゲット名を `--test <名前>` で足す。既定 lib 全件、関連統合、clippy（lib/tests/examples）、fmt、source_rules、skill_generated、spec_tally が対象。既定 lib・fmt・clippy を担当側で別に全件繰り返さない。担当の局所検査は表の単位の試験名を `cargo test -p benitoite --lib <絞り込み>` 又は `cargo test -p benitoite --test <名> <絞り込み>` で実行する。新しいテストを追加する前に持ち主の境界と反例を確認し、コマンドで 0 件なら成功としない。

| 単位 | work の関連統合テスト（各名を --test で指定） | 読者、局所の補足 |
|---|---|---|
| .01 | cli_process, test_command | 共通解析の実 CLI。サイズの単体は cli の既存範囲試験 |
| .02 | golden, fmt_command, package_command, declarations, spec_examples, skill_docs | 先頭の構文・回復・整形・編集・E0912 の二つの golden と declarations の既存期待・生成診断。新診断は `cargo run -p benitoite --example gen_skill` で生成し、手で直さない。深い回復は下記 |
| .03 | package_command, cli_process, declarations | 設定と依存、メモリ、重複と位置 |
| .04 | cli_process, test_command, package_command, declarations, property_library, desugar_export | 共通 EntrySpec を直接使う読者すべて。examples は lint がコンパイル。外部と module は lib。本格切替は .06〜.11 |
| .05 | cli_process, test_command, desugar_export | R60 の報告読者と範囲の固定期待 |
| .06 | cli_process, golden, declarations, package_command, test_command, desugar_export, coverage_export | 入口を変えたため広く確認。移行に対応する失敗も記録し .07〜.11 のどれで直すか固定 |
| .07 | test_command, fmt_command, golden | 収集・整形・project 起動 |
| .08 | package_command, golden, cli_process, skill_docs | 編集後と実検査の独立した入口。E0927 の符号と案内を package_command で照合し、`gen_skill` で生成診断を更新 |
| .09 | test_command, spec_examples, reference_examples, skill_examples, skill_docs, stdlib_doc_examples | 元位置、共有の実行器、doc 用仮入力 |
| .10 | declarations, spec_examples, cli_process, package_command, golden | 実ファイル・メモリ・生成の入口。derive の自己検査は下記 |
| .11 | golden, desugar_export, coverage_export, verify, cli_process | 発見、比較、黄金入力の bytecode 読者、formal-check の実 CLI。既定で ignored の全書き出しは含まない |
| .12 | cli_process, test_command, fmt_command | 上限の引数の三経路と fmt での拒否 |
| .13 | declarations, refinement_domains, named_arguments, checked_args, golden, desugar_export | 型の所有者・呼び出しと比較入力。標準本体と名前の不変 |
| .14 | scoped_calls, refinement_domains, golden, desugar_export, coverage_export | 固定内部予算の停止。深い枠の検査は下記 |
| .15 | refinement_domains, cli_process, desugar_export | 問い合わせと選択の証拠。深い枠の検査は下記 |
| .16 | cli_process, desugar_export, golden | チェック報告、範囲の報告読者、診断 |
| .17 | test_command, cli_process, stdlib_doc_examples | 各 Target と版2、doc の検査 |
| .18 | cli_process, test_command, fmt_command | 起点と引数の対象を照合 |
| .19 | cli_process, test_command, scoped_calls, runtime_builtins, io_modes | 実行準備の根、固定した At と実 IO、旧 API の対照 |
| .20 | cli_process, test_command, golden | VM/外部/テスト実行の既存上限の強制 |
| .21 | cli_process, scoped_calls, golden | runtime と確認の同値、効果の名前照合 |
| .22 | test_command, cli_process, stdlib_doc_examples | test/doc の実行前確認、統計 |
| .23 | cli_process, golden, test_command | 旧実行の出力、不在、暗黙実行とシェバン |
| .27 | Python の work（`python_syntax` と `migrate_selftests` を dry-run で確認） | .23 の後。依存付き限定 6 本の project の実 CLI、通常・probe の引数の対照、`--quick` の出力照合。下記 |
| .24 | 文書・測定記録のみ。台本を作れば work の python_syntax とその自己検査 | 仕様例や Rust を変更しない。測定コマンドと raw 記録の出どころを保存 |
| .25 | 変更時のみ cli_process, test_command, golden, refinement_domains, desugar_export | 既定値と証明の条件、再固定の期待。維持なら文書のみ |
| .26 | 文書の work と診断の照合台本の明示の構文・自己検査。レビューの処置に Rust があれば該当の読者の集合 | S-C は下記の接続だけ。最後に Rust を変えた work（.25 又は .23。処置した場合はその最後）で RSS を採る |

.10 で derive の入口が変わるため、`cargo build -p benitoite --example derive_inventory` と `cargo build -p benitoite --bin benitoite`（同じバイナリが作成済みなら引用）の後 `python3 -B tools/derive/test_derive.py` を実行する。.11 で golden を変更したら `codegen_corpus` という名前を仮定せず、`testdata/` を読むターゲットを見直す。`verify` と `golden` を分けて結果を残す。共有生成物や共通の Rust 型の変更で読者が増えた場合は、対象を追加して理由と件数を記録する。

担当の sandbox の既知の失敗は `runtime::io::http::tests` 6 件と golden の `network/`（R60 の実績 10 件、起動時に実数を確認）。局所の golden では `BENITOITE_GOLDEN_FILTER=packages/ cargo test -p benitoite --test golden golden_suite` のように所有対象を名指しする。別機の work でこの除外を使わない。実行前に同一バイナリの `-- --list` と選んだ構成の enabled/ignored を保存し、cargo の起動順と `test result:` を照合する。golden は一つの libtest 件数ではなく実ケースの内訳も記録する。初回は特に R60 最後の 2,882 件（全統合を選んだ時の値）と当該ターゲットの増減を区別する。

`check.sh` は最初の失敗単位で、cargo は失敗したテストバイナリの後で止まる。失敗直後に dry-run の単位一覧から実行済み・失敗・未実行を並べる。残りの統合バイナリは `scripts/check.sh --level work --base "$B_WORK" --only tests_related --test <未実行> …` で名指しし、lib 又は lint が先に落ちた場合は当初の関連統合ターゲット全部を未実行とする。未実行の静的検査は同じ work の `--only <未実行の名称の列>`。失敗した単位の修正後に、実際の差分により古くなった検査だけ更新する。終了状態 3（分類不能）を通過にせず、明示選択の了承手順に従う。記録には passed/failed/ignored の件数と、残りが 0 であることを示す。

深い構文・型の変更（.02/.06/.13〜.15）は `cargo test -p benitoite --lib stages_fit_the_measured_stack_` の名前の列と件数を別機の全件 work で照合する。入力、スタックの上限、深さを緩めない。02-01 の枠を超えた場合は先に処置をレビューする。再帰の形・枠を変える処置の場合だけ `examples/stack_probe.rs` を用いた測り直しと関係する `release_stack` の割当を設計者へ示す。予定の変更は VM 再帰、確保、GC の根、保持、生存を変えないので、特殊構成の heap/stress と Miri/到達可能性の追加なし。

## 群の性能確認と段の接続

| 時期 | 担当・機械 | 検査・見込み（外側の時間） | 引き渡し |
|---|---|---|---|
| A の統合枝への取り込み・レビュー・処置後、B の起動前 | 取りまとめ・m4macmini | 版どうしの short、ビルドを使い回し 15 分以内（未作成の二版のビルドは別） | A の results と性能記録 |
| B の群レビュー・処置後、C の起動前 | 同上 | 同じ short、入口切替・設定の探索 | B |
| C の群レビュー・処置後、D の起動前 | 同上 | 同じ short、予算の伝達・計上の確保・深い入力 | C |
| D の群レビュー・処置後、E の測定前 | 同上 | 同じ short、起点・実行と既定出力。.27 の局所確認は別 | D |
| E の群レビュー・処置後、段末レビュー前（段末の関係状態の short を兼ねる） | 同上 | 同じ short。既定値不変かつ処理系の関係状態が D と完全一致なら D の観測を 07-03 の欄付きで引用し、コード変更時は実測 | E |
| 単位ごとの work（最大 24 回の Rust 枠。処置は別） | 取りまとめ・mpgz690edgew、必要時 intelmacmini | 既定 lib と関連統合・clippy 等。R60 の 5〜18 分/回を初回見込みに更新、文書だけは別 | 各単位 |
| S-C（段末） | 取りまとめ・mpgz690edgew | 下記九ターゲット、見込み不明。最後の work が同じ関係状態ですべて覆えば引用 | 段の results |
| U04 | 取りまとめ・m4macmini | 下記。一巡で再見積り。short と重ねない | .24/.25 |
| 独立レビュー・処置確認・段の受け入れ | Claude、段末は J-R70-9 の担当、設計者 | 各群と段。指摘の件数と処置は不明。自分の自己点検で代用しない | reviews と段の results |

short は `python3 tools/bench/compare/run.py --tier short --state before=<R70 の開始 B_STAGE の完全 ID> --state after=<統合枝の取り込み後の完全 ID> --name r70-<群>`。O122 の各記録に比較の前後の完全 ID・機械・負荷と判断を書き、`tools/bench/results/` と段の `results.md` に保存。同じ開始版で最終の関係状態を比較し、段末の処置で製品を変えた場合は該当の比較を更新する。10% 又は 2 ms の大きい方を調査の手掛かりとし、ばらつき以下の差は判定不能。測定を都合の良い入力だけへ選び直さない。15 分を超える見込みなら標本採取前に止め、benchmark の手順に従う。targets/full は R70 に先取りしない。

```sh
scripts/check.sh --level stage --base "$B_STAGE" --only tests_related \
  --test cli_process --test test_command --test fmt_command --test package_command \
  --test spec_examples --test reference_examples --test skill_examples --test skill_docs \
  --test stdlib_doc_examples
```

.27 の局所確認は性能 short とは別である。取りまとめが同じビルドで 6 本を project として `check --report=json` し、各 Target の entry、共通ソースと依存の sourceSets、終了 0 を記録する。通常経路と probe 経路は小入力を使った共通の入口選択の対照で確かめ、`python3 -B tools/bench/wasm_bench.py --quick --benitoite <最適化実行ファイル> --output <tmp>/r70-wasm-quick.json` の結果を旧の小入力と照合する。quick は動作確認のみ。10 MB の probe 本番をここに加えない。別機が必要なら mpgz690edgew とし、実行前に短い試行から所要を更新する。short のシナリオがこの台本を参照しないことは再棚卸しで確認済み。short の成否で wasm の移行の確認を代用しない。

これは R70 の S-C の唯一の予定実行であり、未実行の統合の補完と古くなった試験の再確認を除く。全件の lib/lint や change/release をこの水準に含めない。別機は必要な出力先を他の実行と分け、HEAD、差分、構成、道具の版、入力のハッシュを固定する。最終 work の最大常駐量は別機で `/usr/bin/time` の OS 別の原単位、本体と計測器の終了を記録し、他は未取得（計画上の非採取）。U04 のプロセス単位の RSS は測定の別欄であり、work の RSS と合算しない。引用は 07-03 の対象 HEAD/差分・入力/生成物/設定/交換器/manifest/道具/構成・件数・元記録・後の変更・関係状態が同一である根拠・確認者と日付を記す。

## 固定の内部予算

U08 は篩の判定に別の unknown を足さない決定であり、以下の別の判定・安全側の打切りを proof-steps の一変数に置き換える決定ではない。

| 境界の現行の実装 | 超過時の扱いと符号 | .14 と群 C のレビュー処置の対照 |
|---|---|---|
| Scope の `scoped_calls.rs::limits`、`ScopeLimits`、出現の番号と mandatory cover | 局所の事実を忘れて必要条件の照合を行う。`E0519` と `data` で `budgetExceeded` 又は番号付けの停止の理由。事実なしに証明できる場合との区別 | `export_range_sources` の effect-top-exceeded と非 Top の対照、`scope::local_tests::budget_forgetting_keeps_positions_and_literal_conditions` を使う |
| 区間 `typeck/interval` の本体/全体の操作数・保持数 | 区間を広げるか記録を完了しない。超過自体の一律の診断符号なし。報告 `intervalAnalysis` の stops/coverage、実行時の検査を残す | 同じ算術の低予算は安全を証明せず、既存の演算時の失敗が残ること。区間の固定書き出しと 02-05 の境界を参照 |
| 定数の評価 `consts.rs::EvalBudget` | 定数を必要とする所は E0435。定数と断定できない局所解析は未知のまま。補う既定値を作らない | 既存の単一値境界と式の境界の試験。上限直後を定数として使用させない |
| 網羅性 `typeck/limits.rs`、`patterns.rs`、`pattern_ext.rs` | E0609、網羅済とみなさない | `budget_stops_instead_of_returning_partial_coverage` と同じ不足パターンの対照、主位置は match/束縛 |
| 型の深さ・節数 `typeck/limits.rs::TypeBudget` | E0208。型チェックを成功として返さない。パーサの構文の深さとは別 | 幅だけ、深さだけを超す実入口。新しい設定を変えても E0208 と位置が不変 |
| 篩の前処理 `accessor_predicate`、`field_relation_pred` の固定の会計 | 事実を作れないことと葉の証明の停止は別。別の利用者向け unknown は作らない | 事実だけを必要とする候補と事実なしで証明できる対照。.14 で二箇所の `StepLimit::default_limit().value` を固定の `typeck::limits::FIELD_RELATION_BUILD_STEPS = 100_000` へ移す。既存の予算を分離するだけであり、新しい打切り・unknown・受理は足さないため U08 と両立する |
| 値の関係 `relation_type` を使う `finish_slot_values`、`finish_binding_values`、`join_list_type` の `related` | 同じ `FIELD_RELATION_BUILD_STEPS` を使う。構築できない関係は付けず、必須の義務と合流の含意の検査は残す。合流の含意の問い合わせには本体の上限を使う | 製品既定値を 1 にしても、通常の束縛・引数・リストの合流の関係を保つ。実 CLI では同じ引数の葉が 750 steps で E0475、100,000 steps で受理となる |
| 枝の事実 `resolve_pending_facts` の `closed_true` | 固定の `BRANCH_FACT_BUILD_LIMIT`（100,000 steps）で評価する。型から直接得られず、閉じて真とも確認できない原子があれば、事実の連言を前提に加えない | 製品既定値だけを 1 にしても、閉じた評価を必要とする連言の事実を枝に保つ |
| 篩の葉、証明書の検査 | E0475（手数）、E0481（固定幅表現外）、E0474（反例又は未証明）。不正証明書は検査の内部失敗。枝数/深さ/証明書量で別の unknown を足さない | 広深の条件と 10 個程度の不要な選言。同じ問い合わせ、対照の予算、失敗の位置。不正証明書の既存の kernel テストも参照 |

既定値を変更する .25 では、次の R40 の四件を新しい値の既定 lib の work で名指しして結果を記す。`typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics`、`ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names`、`resolve::tests::all_stdlib_sources_resolve`、`pipeline::tests::cli_entry_checks_reachable_standard_bodies_only`。最初の試験は全標準モジュールを読み、`StdlibBodies::All` で診断なしを確認する。通常 CLI で届く標準本体だけを比較して代用しない。旧値と異なることで標準本体が失敗したら、その値で .25 を閉じない。

## 実スクリプトで測る既定値 U04

取りまとめは起動時に、.24 までに提供できる実スクリプトの本数と受け取れる時期を設計者に確認する。試作 P2 の 564/85,628 は現在の計上での測定値ではなく、新定義の実用性の根拠に流用しない。.07〜.11・.13〜.23 の接続で実際に通したプログラムを入力目録の母集団にする。目的に最も近い一次資料は利用者が提供した実スクリプト、改造がなくても処理する用途の既存スクリプト、実際に使うハーネスの例の順。実スクリプトの提供が無ければ既存の用途のある repo 入力で採れる量を明記し、利用者の実務で十分とは結論しない。集め方は次のとおり。

| 層 | 収集元と採る条件 |
|---|---|
| 実スクリプト | 設計者が共有できる実スクリプト、`tools/derive/examples/{Bounded,People}.bnt` と実際の生成記録、`tools/bench/programs/` の listget/lines 等、言語リファレンスの実行例の Textkit/範囲・処理例。出どころと実用途を記す。篩がない入力も 0 件として母集団に残し「篩あり」の分母と分ける |
| 負の対照と境界 | `testdata/types/refinement-e0475-steps-exhausted*.bnt`、E0481、幅の例、measure の正負、`tools/bench/compare` の合流と区間の入力、R20 の不要選言の既存試験。経路条件の有無、Int8/16/32/64、UInt 系と Byte の上下限、Decimal・measure の事実、広い枝と深い入れ子、無関係な ≠ 10 個程度を含む。足りない形は同じ実スクリプトから条件だけ変えた対照を別層に置き、実スクリプトの受理率に混ぜない |
| 設定の効力の対照 | 同じソース・形の CLI 未指定、入口だけ/依存だけの設定、関数属性の組。実測の主比較は `--proof-steps=N` を変え、上書きが残る実入力はそのまま別集計。無指定 100k と明示 100k の判断差は 0、source 差は記録 |

目録に `id, path, inputSha256, mode, cwd, configPathsSha256, purpose, layer, width, pathFacts, measure, irrelevantDisjunctions, effectiveOwner` を書く。設定・依存が要るものは directory 指定、単体はファイル。重複バイトは目的・設定・入口形の差がある場合だけ別 ID。連絡先や実パスの秘密名を報告に載せない。根拠になる入力・出力・台本はこの改造内へ保存し、大きな生の記録は大きさと SHA-256 を残す。測定時に設定が変わったら全上下限の同じ比較集合と扱わない。

デバッグ専用でない `BENITOITE_DEV_PROOF_ATTEMPTS` を使い、同じ最適化したビルド・同じマシン・同じ構成・同じソース順で `BENITOITE_DEV_PROOF_ATTEMPTS=1 <実行ファイル> check --report=json --proof-steps=<N> <入口>`。main を持つものだけで主比較を行う。test/doc の実用途入力は .17 の検査入口で取れる集計を別掲し、測れない場合は「未測定」。実行は行わない。N は 25,000/50,000/100,000/200,000/400,000。主表は同じ設定の全入力で、各候補の終了 0/2/3・計上版・source、各条件の合計・一照会の最大・p50/p90/p95/p99・上限を使い切った件数と元ファイル/バイト範囲、結果の分類 5 種、入力の節・制約・証明書節、条件なしの件数、外側時間と RSS を残す。上限ヒット後に別試行で受理した件数と、最終 E0475 の件数を分ける。RSS は本体/計測器の終了・ホスト・原単位を記録し、補助測定を正式値にしない。

最初の接続で得た 8〜12 本を 100,000 で一巡する。目安は既存ビルドで 10 分以内（未実測）。以後の見込みは一巡当たりの各層の時間の合計から外挿し、初回ビルドと遅い 400k 点は別枠。不確かな静かな時間を含めず、仮枠は 20〜45 分（未校正、母集団の確定後に改める）。設計者に範囲・見込み・見込めない点を示し了承を得てから本測定。長い入力は入力単位で記録し、20 分を超えるコマンドを放置しない。外側時間と計測の処置を除いた所要時間（能動時間）は .24 の枠に含める。設計者へは候補値ごとに「100k から受理を失う実スクリプト数／得る数」「停止位置と実用上の対処」「時間・RSS と上限付近の本数」「対象外と欠測」を一つの表にし、値が下がるなら実際に移行が要る例を示す。

## K10 へ渡す比較への影響

R70 は `scripts/check-formal.sh` を実行しない。全入力の合成と最終関係状態は K10 の F-CLOSE。同一条件での機械比較と短い書き出しを行えば、R70 の外側の変更を確認しながら、1時間15分〜3時間20分の全比較を重複させずに済む。K10 では未完・影響段を必ず実行し、既定値と交換器の指紋が一致しない段は引用しない。m1macmini・intelmacmini・mpgz690edgew の配分と残りの見込みは K10 の再見積りで決める。m4macmini は R70 の性能測定に使う。

U04 では製品の既定値を 100,000 steps に据え置いたため、F4 で比較に使う既定値は変わらない。`formal_check.rs` の直接の読者である `production_steps` と比較出力の `proof.steps` の二箇所も同値である。固定の前処理は製品の既定値の読者ではない。[R70.17 の申し送り](r70.17/results.md#群-d-と段末への申し送り)、[U04 の決定](r70.25/results.md#u04-の決定)

| 変更 | 触れる F-CONN の部分 | 見込み、確認と F-CLOSE への引き渡し |
|---|---|---|
| F1 — EntrySpec/loader と CLI の単体・project（.04/.06〜.11） | `desugar_export::discover`、`formal_check.rs`、表層・desugar のコーパス入口と元ソースリスト | [旧候補 49＋追加 1 の観測](r70.11/entry-observations.jsonl)ではディレクトリ 49 の元指定と、設定・到達依存・判定を保持した。`fmt/header.bnt` は補助検査の形だけ `Project`（J-R70-11）。CLI の整形、元指定・root・比較キーは従来どおり。新しい入口の宣言を一律移動しない |
| F2 — 依存設定と固定の package 入力（.03/.08/.10/.11） | `named.rs::export_extensible_package` と外部・依存・標準環境、package の hash | 旧ファイル指定の固定入力 1 は directory。`Dep.Inspect.inspect` の所有者 `package:Dep`、元の四ソース・四出力・パッケージハッシュの一致を引用する。外部宣言の所有 root は別の局所試験。原本/独立期待を替えた場合は理由を別記。[R70.11 の照合](r70.11/results.md#49-件と追加-1-件の読み込み) |
| F3 — メモリと区間/網羅性の入口（.06/.10/.11） | `pipeline/interval_inventory.rs`、`desugar_export/at_entry.rs`・`interval.rs`、`coverage_export.rs` のソース選択、独立区間交換 | At の受理と予算の観測は同じ元名・仮想 root を使う。独立網羅性は元のディレクトリを渡し、入口を束縛名でなく種別で選ぶ。区間の [実入力四件](r70.11/interval-inputs.json)では project 二件を保持し、`mapped-host-dependency` の単体 check と `todo-handler` の単体 test は D47 に従って読み込みで拒否する。不明な command は除外でなく失敗。設定付きの区間入力は、設定表を渡す `check_*` の経路を使い、低水準の入口で既定値に落とさない。[群 C の I1](../reviews/RV-R70.C-handling.md) |
| F4 — 篩の上限選択・会計（.12〜.16/.25） | Rust の書き出し、証明再照会、surface-all・named-final 等の既定予算と保存された証明 | 比較経路だけの別上限と製品既定を区別。100k で同じ予算比較、変更時は無指定も別に。証明書・診断符号・停止位置・新規受理の目録。新規受理は Lean の最終応答を要する。CLI でしか生じない差は、同じ所有者・有効値・標準本体の到達条件を writer に渡す。既定に落ちる writer や全標準検査の代用では証拠としない |
| F4 の未完項目 — 段末レビューの重 1 | Rust が選んだ本体別の上限と `formal-check` の交換 | F4 を閉じる前に、定義と所有パッケージを対応付け、関数属性と所有者別の継承値を Lean の比較に渡す。入口・依存の属性のない関数と、実装メソッドにも、所有者の継承値を渡す。実装メソッドのヘッダには明示の属性を置けない。この制約の下で継承値を渡すために交換形式の変更が必要なら、交換の仕様の再審査に戻る。現行は通常関数ヘッダの `proofSteps` が `null` で、継承値も製品の既定値に固定する。受け入れ試験には [settings-entry](r70.24/sources/settings-entry/) の無指定時の入口 `fixed`（属性 9,000）、入口 `inherits`（入口設定 17,000）、依存 `Dep.inherits`（既定 100,000）を使う。各問い合わせの `productionLimit` を Rust の選択値と照合し、倍率 10 の `comparisonLimit` は別に照合する。製品上限を超えて得た応答の有無、終端の `result.ok`、証明書の拒否件数を残す。交換形式と Lean 側の変更は [07-04「01-12 との対応」](../../../design/07-quality/07-04-formal-semantics.md#01-12-との対応)に従い Lean を先に改める。R70 では記録のみ。[段末の処置](../reviews/RV-R70-stage-chatgpt-handling.md) |
| F4 の補足 — 群 C のレビュー処置 | 値・スロット・リスト合流・枝の事実の構築、採らなかった試行の証明書の拒否 | 旧版で CLI・設定・関数属性が事実の構築にも及んだ入力は、固定の前処理と葉の停止を分けて比較する。比較入力とゴールデンにある `@proofSteps(n)` の本体は処置前後を同じ CLI・設定で比べる。100,000 未満で事実を得て新たに受理する向きと、100,000 超で事実を失い新たに拒否する向きを分け、符号・主位置も残す。新受理は P1 の目録に入れ、Lean の最終応答を確認する。実際の差は未確定。採らなかった試行の証明書の拒否による終了 3 は処理系の不具合の検出であり、受理差には数えない。回復中の新しい義務番号は同じ出力内でのみ照合する。[群 C の N1・L2・L3](../reviews/RV-R70.C-handling.md) |
| F4 の補足 — R70.E-fix2 の新規受理 | 前提の線形の選言を捨てた後、一つの鍵の上端と下端が矛盾する問い合わせ。`<>` に限らず比較の `or` も含む | K10 の全入力（surface-all・named-final 等を含む）で、実効上限と到達条件をそろえて変更前後の Rust の判定を比較する。新たに受理された全件を P1 の目録に入れ、Lean の最終応答と照合する。既定値で確認済みの `disequality-10` は Rust・Lean とも受理したが、その確認を他の入力や上限の証拠に代えない。[局所の比較](r70.e-fix2/results.md#p1-の実-cli-比較)、[Lean の実入口での再検査](r70.e-fix2/results.md#lean-の実入口での再検査) |
| F4 の補足 — 段末レビューで挙げた非既定の境界 | `Bounded.bnt` と `disequality-10` | `Bounded.bnt` では一問い合わせの最大が 20,621 から 20,622 に増えた。旧版と最終版の Rust に両値を同条件で与えて判定を比較する。この境界で受理が狭まるかは未確認である。途中版の `disequality-10` は 25,000 で拒否、50,000・200,000・400,000 では受理された。最終版の非既定点は各点を別行に採り、新たに受理した場合は同じ上限で Lean の終端を確認する。既定 100,000 の Lean の結果は流用しない。[最終版の手数差](r70.e-fix2/e0481-premise-only-changed.tsv)、[段末レビューの検証範囲](../reviews/RV-R70-stage-chatgpt.md#検証の範囲) |
| F5 — 検査報告と起点（.05/.16〜.22） | `tests/desugar_export/range-sources/report-expected.json` の読者と `scopes` 側の元出どころ | 既存版の欄・観測/固定・W0406 を区別。期待の差と、チェック時に σ が型付けへ戻らないこと。R60 で追加した効果符号の処置も同じ根で再照合 |
| F6 — `.diag.json` とソースの編集（該当全単位） | 承認済みの期待の証拠（大きさ/SHA-256）、`_require_independent_surface_expectations` | R60.23 の証拠のうち E0912 の 2 件は主文だけが変わった。群 E の処置で主位置・符号・終了を保ち、K10 に渡す前に証拠の指紋だけを R60.23 で再固定した。取りまとめが確認し、J-R60-11 に従って設計者に報告する。W0406 の通常・deny は JSON とテキストの計 4 件が .23 と群 D の I2 で二度変わった（案内のみ）。`.exit` の変更は 0 件。承認済みの判定は作り直さない。[R70.26 の照合](r70.26/results.md#診断期待の照合) |
| F7 — E093x/CLI の終了と許可した受理差（.02/.06/.08/.09/.11/.23/.25） | C16、承認済み `rustDiagnostic`、`rust.status/location`、拒否の対応表 | `fmt/header.bnt` は E0908 の `[58, 65)` と後続の E0910 を保持し、誤って単体とした場合の E0932 を混ぜない。E0930（設定の値位置）・E0931（鍵の位置）・D47 の E0932（`dependency` の語）の終了 2 は、比較に加える入力と V10 で扱う外側の CLI 入力を分ける。E0933（文書例の準備）と E0927 の案内（package CLI）は、交換・拒否の対応表・`rustDiagnostic` の比較外であり V10 の CLI で扱う。既存の理由と C16 の主位置の null は元の診断位置とは別に扱う。[R70.11 の引き渡し](r70.11/results.md#k10-へ渡す差) |
| F8 — 実行の入口の固定 σ と強制上限（.19〜.22・群 D の処置） | VM/区間・外部実行の入力、既定 run の観測。形式化の σ の規則と交換のタグは不変 | 同じ指定で前後を比較し、観測と固定を区別する。R0302 の対象は確認・WASM の適用済み上限から除外し、起動側の登録不正はソース検査前の使用法の拒否として区別する。設定を要求する実行例の該当観測だけ更新する。[群 D の M1・L1](../reviews/RV-R70.D-handling.md) |
| F9 — 最終の Rust バイナリの指紋（全 Rust 単位） | `formal_plan.py` の準備・再利用の指紋、C16 と manifest | 既存の成功版の SHA で使い回せると仮定しない。K10 で相違する道具/入力ごとに再実行又は引用の根拠を固定。R70 は Lean/交換の版/全比較台本を変更しない |

`try_actions_inventory` の `direct` はファイルを単体で検査するため、依存を要するファイルから型付きの結果を得られない。比較の入力ではなく、D47 に伴う利用上の違いとして D10 に渡す。WASM ベンチマークの依存付き 6 本の入口移行も比較入力ではない。[R70.11](r70.11/results.md#k10-へ渡す差)、[R70.27](r70.27/results.md)

### 診断の期待の照合

ゴールデンの診断文や `.diag.json` を変える作業は、各 results.md に `比較キー | パス | 操作(A/M/D) | 旧 bytes | 旧 SHA-256 | 新 bytes | 新 SHA-256 | 判定・符号・位置・終了の新旧 | 承認元` を一行ずつ書く。無い側は null、サイズ 0 と混同しない。取りまとめは .26 で `r60/r60.23/verify_expectations.py` の照合規則を R70 の基準と R60 の固定期待に適用する台本（`r70/r70.26/verify_expectations.py`）を走らせる。既存台本を R60 の引数のまま走らせて R70 を照合したとは言わない。入力は B_STAGE/B_WORK の完全 ID、旧期待のファイルとその SHA、各結果の表、現物の差分。A/M/D の実ファイル全件と表を突き合わせ、欠落・余分・指紋不一致・曖昧な承認を終了 1。表の順や改行だけは原本と独立の判定の比較から分ける。新規・削除・判定の変化がある行は設計者の承認を経た独立期待以外で補わない。機械で組み直した期待を、その根拠である独立期待の代わりにしない。

台本の担当は .26 の Codex、証拠の別実行・承認照合は取りまとめ。現在の `check.sh` の `docs/*` は文書の分類で終了し、`python_syntax` は `tools/…` の指定群だけを読む。`scripts/check.sh --level work --base "$B_WORK" --dry-run` で新しいプロジェクト文書内の台本が分類停止を起こさないことを確認する。文書として選択なしであることと、Python の検査を通ったことを区別する。台本自身は `ast.parse` と自己検査（欠落、余分、不同 SHA、未承認差）を明示して実行する。`scripts/check/test_policy.py` の Python の対象と保管道具の除外の対照を読んで、分類の見込みと結果を .26 に記す。分類方針を変えない限り台本を自動分類へ足したり `test_policy.py` を編集したりしない。

### 不変の実 CLI 比較

開始版と候補の同じ構成のバイナリを固定し、各入口の `(inputSha, mode, requested, form, root, configSha[], reached[], choice, stdout/実行結果の期待)` を先に用意する。取りまとめが既存の golden の sidecar の選び方で全入力の比較可能な対を作り、run は副作用の無い又は模擬先の同じ既存ケースだけで試す。他のケースは既存の golden の環境と検査を引用する。篩を含むものは 100,000 同値比較と、新値が選ばれた場合の既定比較を分ける。開始版には proof-steps の CLI がないため開始版は無指定の既定を使い、候補側にだけ旧値を渡す。依存と関数の優先をその比較で失わないよう、旧の設定に新しい鍵を入れたまま同値比較としない。

比較に使う投影は `(status, exit, [(severity, code, displayedSourceKey, byteStart, byteEnd)], executed, expected stdout/outcome)`。CLI 使用法の符号なし、ソース不能の主位置なし、内部（終了 3）を区別する。元の指定の prefix 差を除く場合は同じ元バイトと規則を先に固定する。数が減らないことではなく入力キーごと、診断順まで一致することを確認する。予定差は `input/command/old/new/selectedConfig/approval` で列挙し、差の件数と全体の件数を一致させる。比較の中で symbol が同じ依存の入替、返す式の中の Scope、R60 の別名展開の順序/重複、不足型引数、入れ子の help を対照に含める。Rust 側の試行が交換を作れない場合は「未確認」でなく P1 の確認を遮る失敗として K10 の影響段に渡す。K10 では `verify_rejections.py --c16 …` の元診断照合と、Lean の実入口の終端応答を用い、中断・一時的な unknown は受理にも正当な拒否にも数えない。

## 設定と表示の反例の固定

作業開始時に下表を元に仮プロジェクトを一組置く。実装側の serializer から期待を作らない。枠内の単独の行は、`limits` と `end limits` で囲み、複数鍵は別行にする。二行目の行頭に空白を置かない例では主位置の開始列は 1、鍵の相対位置は表のとおり。各ケースを独立に走らせ、先に別の誤りが入力を断っているだけならテストを通したとはしない。

| 例 | 観測の対照 |
|---|---|
| `proof-steps 50` / `proof-steps` / 補間文字列 | E0201、終了2。数値なら字句 `50`、欠落なら値を期待した改行又は終端、補間なら構文の予期しない字句。CLI に正値を与えても同じ |
| `proof-steps "0"` / `proof-steps "18446744073709551616"` | E0930、終了2。主位置は引用符を含む値全体。CLI に正値を与えても同じ。終了3ではない |
| `wasm-memory "1048575"` / `wasm-transfer "4294967297"` / `max-call-stack "1"` / `wasm-fuel "0"` | E0930、該当キーの値の位置。境界の `"1MiB"` と `"4GiB"` は対照 |
| `allow-effects ""` / `proof-step "100"` / `proof-steps "1"` の二行 | E0901 は鍵全体、重複 E0902 は二行目の鍵と一行目の鍵。どちらも fallback なし |
| 依存設定に valid な `max-call-stack` など 4 鍵、入口 `dependency` の中に `proof-steps` | E0931。主位置は鍵、設定のファイルが診断の source。依存設定の正しい proof 鍵は許可 |
| 隣に E0930 になる設定を置き、`check ./main.bnt` と `check .` | 前者は設定源の記録なし、終了0、後者は設定ファイルの値位置で終了2。先頭に有効な dependency を置く別対照は、前者が E0932、後者が設定・依存へ到達 |
| 入口 40k、CLI 50k、依存 A が 60k、依存 B が未設定、関数 70k | 入口50k、A60k、B50k、関数70k。4行の source を別々に照合。A/B は同じパッケージ表示名でも別名で区別。CLI を消した対照で入口40k・A60k・B100k。同じ値を重ねた対照でも出どころは維持 |
| 依存を参照する入口の問い合わせ、一つの `return` 内の Scope、入れ子篩 | 参照先の予算でなく入口の予算。新規受理は K10 の Lean 最終応答まで。比較のタグと原子の順序・重複除去は R60 と同一。不足型引数で終了3を出さない。入れ子の診断に値全体への help を出さない |
| 実行前レポートと通常出力 | subprocess の stderr を確認し、stdout の実行の標識の前にパイプで stderr の一行を観測できる手順で順を確認する。実行なしのエラーは標識を作らない。複数独立したストリームの回収後の配列順で実時間を推測しない |
