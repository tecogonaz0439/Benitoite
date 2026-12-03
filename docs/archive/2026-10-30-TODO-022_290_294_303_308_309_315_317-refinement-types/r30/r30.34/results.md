# R30.34 の実装結果

2026-11-18。担当は Codex。基準 B_WORK と開始時の HEAD は `274a84834de180cd21b3b8ba06e90f1580a6268f`、ブランチは `m014/r30.34` である。作業場所は `<repo>`。開始時の差分は無かった。git の書き込み操作、ネットワークへの接続、依存と固定署名の変更は行っていない。

AGENTS.md、test-audit、japanese-tech-writing、rtk、目的と設計原則、detail.md 第5.0節、units.md の冒頭と units-de.md の R30.34、signatures.md 第8節、RV-R30.E の所見1〜7と本文の入力、R30.27a・.27b の記録、関連する実装と Lean の定義を読んだ。private/AGENTS.md はこの worktree に無い。当該節は units.md から units-de.md に分割されており、本文と依頼の写しに食い違いは無かった。

## 処置と完了条件

| 条件 | 結果 |
|---|---|
| 所見1の三形が VM と参照インタプリタで篩どおりに Ok・Error を返す | 済み。既存の二表へ逆順の値・関数値・依存先が呼び出し式の行を追加し、完全名で各一件成功。値4は Ok、6は Error。呼び出し式の行は入力と依存先が `4 → 5 → 6 → 5` の順に一度ずつ出力されることも確認した。 |
| 所見2の各形が終了3にならず、Lean の実入口の規則から期待を決める | 済み。same の名前付き・位置指定の List の結果、pick の String の結果、Pair.first の List の結果を受理・実行。値2を未知の長さ以下とする注釈は E0474、汎用の結果の関数値を整数として読む注釈は E0469。完全名で一件成功。 |
| 所見3〜7の文書と記録 | 済み。07-04、用語集、Scope の略称、再棚卸し34行・DET-R26行、R30.33・段の集約・R50/F-CONN の入力一覧へ反映した。後述の文書検査で元の番号・順・入口・試験の欄を維持し、旧い印0、追加・変更した相対リンクのファイルの欠落0を確認した。 |
| lib 全件の失敗0 | sandbox の既知の失敗6件を除き失敗0。最終の lib は2,074成功・6失敗・33 ignore、終了101。全件成功とは記録しない。HTTP の6件は取りまとめが sandbox の外で確認する。 |

検査と捕捉の生成は純粋であり、入力の式の評価は記述順に保つ。延期した検査どうしは宣言の位置で並べるため、前のパラメータを読む後の検査も束縛済みの値を得る。計画は引き続き篩の消去前に作り、未解決のスロットを Top・空・成功へ置き換えない。VM と参照側は同じ IR の計画を読む。

注釈に渡す外形は制約の解ではない。実引数との対応から型の頭を読み、篩を含む型と本来の引数の流れ・義務は通常の解決器へ残す。位置指定の呼び出しでは PendingCall が先に消費されるので、署名の結果と結果変数が指す外形の対応を別に残す。型引数が未解決の data を既定の型にして欄を観測させることはしない。

## 変えたファイル

以下は `<repo>` からの相対パスである。「読者の追随」は依頼の補足の許可に基づく。

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/src/ir/desugar/refinement_check.rs` | 検査の入力と通常の引数を記述順に評価し、純粋な検査・検査関数の生成を全引数の評価後へ回す。宣言の位置で環境を対応させる。通常の引数の経路は元の小さな枠を保つ。 |
| `crates/benitoite/src/ir/desugar/exprs.rs` | 既存の call_plan と planned_arguments を兄弟モジュールから共用する。引数と戻り値、判定は保つ。 |
| `crates/benitoite/src/typeck/calls.rs` | 実引数と宣言パラメータの型の対応から、注釈の形成に使う結果の外形を読む。位置指定でその場で解決する呼び出しも記録する。通常の制約と篩の義務はそのまま生成する。 |
| `crates/benitoite/src/typeck/context.rs` | 保留中・その場で解決済みの呼び出しの結果の外形を注釈へ渡す。記録は箱に入れ、再帰する本体の枠の増加を抑える。型引数が不明な data の欄を既定の型で観測させない制限を保つ。 |
| `crates/benitoite/tests/refinement_domains.rs` | 既存の二表へ逆順引数、評価順、汎用関数の結果を読む受理と拒否の行を加える。 |
| `crates/benitoite/src/refinterp/tests.rs` | 既存の差分テストの表へ逆順引数の三形を加え、参照側と VM 二方式の結果・出力を比較する。 |
| `docs/design/07-quality/07-04-formal-semantics.md` | 所見3。At の交換と比較器の接続済みの範囲、比較不能と全比較の限界を記す。 |
| `docs/design/00-overview/00-04-glossary.md` | 所見7。既存の起点・起点付きの範囲・At を既存の行の形で定義する。 |
| `docs/design/03-interop/03-06-stdlib.md` | 所見7。Scope の初出で Scope.checkPathInAt の略称 At を定義する。 |
| `docs/design/02-impl/02-05-typechecker.md` | 読者の追随。評価済みの先行引数だけを前提にする古い記述を修正し、実装と合わせる。 |
| `docs/design/02-impl/02-06-ir-and-lowering.md` | 読者の追随。引数の宣言位置での対応と、入力の評価・検査の生成の順を記す。 |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.28/inventory.md` | 所見4。行ごとに受理の比較・脱糖の形の対応・A/B の実行時比較の証拠と残る範囲を区別する。 |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.28/denials.md` | 所見4。DET-R の番号と試験を維持し、同じ区別を記録する。 |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.33/results.md` | 所見5・6。同じ書き出しからの二つの写しの一致と独立の根拠を区別し、小予算の行名を明示する。 |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/results.md` | 所見6。静的受理の比較の範囲と budget-whole-inner の生成・拒否・600秒の打ち切りを集約する。 |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/plan.md` | 読者の追随。所見6の R50/F-CONN の入力一覧へ、同じ申し送りを写す。 |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.34/results.md` | 本記録（新規）。 |

## Lean の実入口の判定と表の行

本単位で Lean は実行していない。実入口 `CheckAccept.checkProgramAccepted` から `checkProgram`、推論・再検査・形成へ至る定義を読み、受理と拒否の期待を決めた。Lean のビルド・交換の全比較の成功を主張しない。

- `CheckInfer.inferExprFuel` の `.call` は具体化した署名を読み、`bindParams` で全引数を積み、`positions` を使う `recordFields` と `Tel` の具体化で宣言の位置を対応させる。`PublicNames.checkAdmits` と `RefinementCheck` の signature・run は、整数と `x < n` の目標の許容と Ok/Error の判定を与える。引数の記述順を宣言順に制限する規則は無い。
- `CheckOpen.checkBlockAt` の `.B_Bind` は `Γ.extend t` の下で続きの注釈を検査する。same・pick は型引数を List 又は String で具体化し、Pair.first も Pair の第一型引数として List を返すので、その局所の型で形成を検査する。
- `CheckFormation.declaredTy` の `.refined` は `declaredPred` へ進む。`declaredTerm` の `.var` は `Γ.Readable i` を要求する。`Context.lean` の `Ctx.Readable` は文脈にある Ordinary の型、`Term.Shape` の `.var` と `.measure` は局所の sort と measure の入力の sort を照合する。これらの List・String は観測できる。
- `BuiltinSchema.candidates` の `measureNonnegative` は `0 <= measure` を与える。そのため値0の注釈は受理する。same の返り値の契約には長さ2の等式が無く、未知の局所に対する `2 <= length` は証明できず拒否する。関数値は整数の sort を持たないので、汎用の結果でも整数として読ませない。

表の行ごとの Lean の定義名は試験のコメントにも記した。

| 試験の完全名又は末尾 | 行の一覧と期待 |
|---|---|
| `refinement_check_in_dependent_arguments` | 元の value・function、追加した reversed value・reversed function・reversed expression の計5行。各行で4は Ok、6は Error。reversed expression は `observed(4)`・`observed(5)`・`observed(6)`・`observed(5)` の出力を照合。VM の Direct/Request と強制GCで確認。 |
| `refinterp::tests::refinement_check_in_dependent_arguments_matches_vm` | value・function・reversed value・reversed function・reversed expression・bare and widened の計6行。参照側と VM の Direct/Request が独立の Finished(Ok) の期待を満たし、出力も一致。逆順の式の行の期待は `4\n5\n6\n5\n`。 |
| `refinement_annotations_read_inferred_locals` の受理 | 元の h0・set local・integer local・string local・width local・check local environment、追加した generic list result・positional generic list result・generic string result・pair first result の計10行。型検査と VM 二方式を通し、注釈後の a が0であることを確認。 |
| 同上の拒否 | generic result length unknown（値2）は E0474、generic noninteger local は E0469、integer outside bound と negative length は E0474、different sort は E0401、noninteger local は E0469。計6行。内部エラーではないことも既存の run_rows で確認。 |

## 修正前の再現

試験の行を追加した後、本番のソースをまだ変更していない状態で実行した。両方とも最初の追加行で所見どおりに失敗した。参照側の新しい行の基準版での個別実行は未実施であり、同じ脱糖の失敗とレビューの記録を根拠とする。

```text
cargo test -p benitoite --test refinement_domains -- --exact refinement_check_in_dependent_arguments
InternalError { stage: "desugar", message: "refinement check plan: UnboundVariable(ArgSlot { call: NodeId(50), index: 0 })" }
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 37 filtered out; finished in 0.45s
終了101

cargo test -p benitoite --test refinement_domains -- --exact refinement_annotations_read_inferred_locals
refinement predicate has an unbound variable
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 37 filtered out; finished in 1.01s
終了101
```

## 完全名での確認と局所の検査

以下は `<repo>` から実行した。実際の入口は `rtk proxy` を付けた shell 又は `rtk proxy python3` の subprocess であり、表は cargo 以降の引数を示す。subprocess の各コマンドに1,200秒の上限を付けた。最終のソースに対する完全名の3件は全て済みである。

| コマンド | 終了 | 所要（秒） | 出力の行 |
|---|---:|---:|---|
| `cargo test -p benitoite --test refinement_domains -- --exact refinement_check_in_dependent_arguments` | 0 | 5.494 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 3.69s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 37 filtered out; finished in 0.83s`` |
| `cargo test -p benitoite --test refinement_domains -- --exact refinement_annotations_read_inferred_locals` | 0 | 2.022 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 37 filtered out; finished in 1.89s`` |
| `cargo test -p benitoite --lib -- --exact refinterp::tests::refinement_check_in_dependent_arguments_matches_vm` | 0 | 1.379 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2112 filtered out; finished in 1.24s`` |
| `cargo test -p benitoite --lib pipeline::tests::stages_fit_the_measured_stack_` | 0 | 1.480 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s``<br>``test result: ok. 5 passed; 0 failed; 5 ignored; 0 measured; 2103 filtered out; finished in 1.34s`` |
| `cargo test -p benitoite --lib refinterp::` | 0 | 4.921 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 47 passed; 0 failed; 1 ignored; 0 measured; 2065 filtered out; finished in 4.79s`` |
| `cargo build -p benitoite --all-targets` | 0 | 21.232 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 21.12s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 10.028 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 9.93s`` |
| `cargo fmt --all -- --check` | 0 | 3.681 | ``出力なし`` |
| `cargo test -p benitoite --lib` | 101 | 108.062 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 7.09s``<br>``test result: FAILED. 2074 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 99.65s`` |
| `cargo test -p benitoite --test refinement_domains` | 0 | 9.237 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 5.37s``<br>``test result: ok. 38 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.84s`` |
| `cargo test -p benitoite --lib typeck::` | 0 | 未計測（test 自体の秒数は右欄） | ``test result: ok. 572 passed; 0 failed; 2 ignored; 0 measured; 1539 filtered out; finished in 45.46s`` |
| `cargo test -p benitoite --lib ir::` | 0 | 未計測（test 自体の秒数は右欄） | ``test result: ok. 104 passed; 0 failed; 0 ignored; 0 measured; 2009 filtered out; finished in 3.13s`` |

途中のスタック検査では、延期する引数の局所を通常の再帰の経路へ足した最初の形で stack overflow を検出した。通常の引数は従来の小さな枠を使い、延期する検査を `#[inline(never)]` の補助へ分けて修正した。最終の局所検査と lib 全件では `pipeline::tests::stages_fit_the_measured_stack_*` の通常5件が成功した。元からの長い5件の ignore は変更していない。

途中の clippy は列挙のワイルドカード・複合した戻り値の型・Box<Vec> の指摘で失敗した。列挙の扱いと非公開の補助型を整理し、Box は枠を小さく保つ理由を expect に記して、最終の clippy が終了0となった。fmt の最初の検査は tuple の折り返しに差があったため、指定どおり `cargo fmt --all` で直し、上表の再検査で終了0を確認した。

最後に lib 全件と refinement_domains 全件をそれぞれ一度実行した。**sandbox の既知の失敗** は次の6件だけである。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

前四件は `Failure { kind: 7, reason: "Operation not permitted (os error 1)" }`、後二件は `Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }` である。ソケット操作を許さない sandbox の既知の失敗として区別し、新しい失敗と混ぜていない。これ以外の失敗は0件である。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   名前付き引数の記述順にかかわらず、依存する篩の検査が実際の引数を使い、4を Ok、6を Error にすることと、入力の評価順・回数を守る。汎用の呼び出し結果を読む注釈は、実際の型の sort で形成を検査する。証明できない条件と異なる sort は診断で断る。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   宣言位置と記述位置の混同、未束縛の ArgSlot、入力を評価し直す又は評価順を変える退行、汎用の結果の型引数を読めない退行、その場で解決した Pair.first の由来の欠落、篩の義務を捨てる修正を捕まえる。二つの主となる統合試験が、基準の本番ソースで所見の内部エラーにより失敗することを確認した。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   従来の引数の表は宣言順に書く行だけであり、注釈の表は外形の既知の局所と非汎用の結果だけだった。既存の表へ行を足し、run_refinement・run_rows・run_range_comparison の準備を共有した。参照側の比較は依頼の完了条件でもあり、参照側独自の値の表現と捕捉による環境の受け渡しを確認するために必要である。別の型検査の表を重ねてはいない。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。既存の公開の pipeline から型検査・脱糖・VM・参照実行を通す。call_plan と planned_arguments の公開範囲は本番の兄弟モジュールで共用するためだけに広げた。annotation_result と記録は本番の注釈が使うもので、試験だけのラッパー・注入引数・フラグは追加していない。

試験関数の新設・削除と ignore の追加は0件で、既存の表の行を拡充した。拒否行を減らしていない。新しい深い入れ子・長いリストは無く、変更した各試験は単独で10秒未満なので長い試験へ分けない。統合の run_refinement は既存どおり強制GCを使う。gc-stress の構成を別に起動した検査は未実施である。本番のコードは +299/-27行、試験は +110/-4行（git diff --numstat、本記録を除く）。

## 文書・表の確認と共通の指示9の grep

文書の表は Python3 で基準版の同じファイルを `git show 274a84834de180cd21b3b8ba06e90f1580a6268f:<path>` から読み、`^\| (K\d+|B\d+|T\d+|DET-R\d+) \|` の番号と順、行の最後の証拠欄より前の欄を比較した。同じスクリプトで追加・変更した Markdown の相対リンクのファイルを確かめた。終了0、出力は次のとおりである。

```text
inventory K 14 元の番号と順を維持
inventory B 14 元の番号と順を維持
inventory T 6 元の番号と順を維持
inventory 入口・契約・試験の欄を維持、旧い印は0
denials DET-R 26 元の番号と順を維持
denials 入口・契約・試験の欄を維持、旧い印は0
追加・変更した相対リンクのファイルの欠落 0
```

```sh
git diff 274a84834de180cd21b3b8ba06e90f1580a6268f -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力なし、grep の終了1、該当0行。試験のモジュールの外で理由の必要な追加行も0行である。`git diff --check` は出力なし・終了0。

## 計画との差と申し送り

- 署名、標準表、Lean、At・範囲の値の規則、VM の枠は変更していない。読者の追随として exprs.rs の共有の補助、注釈の外形の記録、02-05・02-06、R50/F-CONN の plan の入力一覧を修正した。各理由は変更ファイルの表に記した。
- 所見1の依存先が呼び出しの式の行は、純粋な five() に加えて評価順を観測できる observed() の形で確認した。同じ呼び出し式の経路を通り、効果の順と回数も検査する。
- R30.33 の全体予算の `budget-whole-inner` は、生成台本・Rust の `E0519` / `whole operations limit`・Lean の600秒の打ち切りを R30 の集約と R50/F-CONN の一覧へ写した。この単位で長時間の比較を再実行していない。小予算の同名の行を一致の代用にしていない。
- `scripts/check.sh --level work` は依頼の補足どおり取りまとめの担当であり未実施。`scripts/check-formal.sh` の全体、Lean のビルド、長い ignored の試験も未実施。一つのコマンドが20分を超えたものは無い。
- 取りまとめは sandbox の外で HTTP の6件を確認し、work・段末レビュー・受け入れを行う。設計書の文章と用語以外に利用者の書ける形を変える新しい規則は加えていない。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。work は別機で走らせた: `scripts/check.sh --level work --base d11e680c58caeeb4b187d348544e76f46511d98c`（自動の選択、統合テストの全て）、外側 598 秒、終了 1。失敗は `random_programs::random_differential` の 60 秒の予算の超過一件だけで、反例は 0 件（300 本、71.7 秒）だった。stack_probe の 13 の形を測り直した（開発機）: `refinement-decomposition` が R10b の最後の値の 1,753,088 バイトから 1,835,008 バイト（一段 1,743 から 1,809。刻み 2.5 つ、約 4.7%）で、基準（刻み三つ）の内なので記録だけにした。ほかの形は R10b の最後の値と同じか小さい（`call` 一段 6,283、`list-type` 一段 1,182）。群 E のレビューの処置の確認（`reviews/RV-R30.E.md` の末尾）は条件付き可で、同じ種類の形 N1〜N3 が残った。N2・N3 は R30 の開始の版（`46f3ff1ea`）でも終了 3 であることを取りまとめが確かめた。直す範囲は設計者に問い合わせている。
