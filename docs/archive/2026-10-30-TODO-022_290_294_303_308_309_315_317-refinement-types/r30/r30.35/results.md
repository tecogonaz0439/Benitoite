# R30.35 の実装結果

2026-11-18。担当は Codex。基準 B_WORK と開始時の HEAD は `2b40ff338b94c59aceb9430d21c36bd5284eaa12`、ブランチは `m014/r30.35` である。作業場所は `<repo>`。開始時の差分は無かった。git の書き込み操作、ネットワークへの接続、依存と固定署名の変更は行っていない。

AGENTS.md の実装とテストの規約、test-audit、japanese-tech-writing、rtk、00-01、detail.md 第5.0節、units.md の冒頭と units-de.md の R30.35、signatures.md 第8節と関係する型検査の表、RV-R30.E の N1〜N3、R30.27a・.27b・.34 の結果、指定されたソースと Lean の定義を確認した。private/AGENTS.md はこの worktree に無い。当該単位は units.md から units-de.md へ分かれている。依頼の写しと文書の当該節に内容の食い違いは無かった。

## 処置と Lean の根拠

Lean は実行していない。以下は定義を読んだ結果であり、依頼に記された読みと一致した。

- `Surface.Basic.fieldAt`・`recordFields` は記述順の引数を宣言の位置へ対応させる。`CheckInferCertificates.inferValsTel` は宣言順に `inferArg` と `CheckFormation.bindValueTel` を使い、後ろの引数の型へ値を代入する。名前付き引数の記述を逆順にしても、型付けの判断は同じになる。
- `CheckArguments.head` と `CheckFormation.signatureInstance` は、型引数を外の Γ で形成する。`CheckValueBinding.bindingAt?` は `e.valueOf?.bind Val.toTerm?` が得られる値だけを関係の型の根拠にする。`Expr.valueOf?` はリテラル・局所・引数の無い構成子などを受け、一般の呼び出しは受けない。
- `PublicNames.checkAdmits` は正規形で U が T に篩を加えた型となることを要求する。`RefinementCheck.accepts`・`run` は閉じた述語に従って Ok/Error を返し、偽や評価不能を成功にしない。
- N3 は `CheckFormation.declaredTerm` の `.var` と `Γ.Readable` に対応する。入れ子の型引数から List の外形を得た局所は `List.length` で観測できる。`BuiltinSchema.candidates` の `measureNonnegative` により値0は長さ以下である。一方、汎用の関数の結果には長さ2の契約が無いので、値2の注釈は拒否する。

値の式を先に型付けて、兄弟の値の項を宣言の位置にそろえた。型引数の具体化を含む引数の期待型には、その項を代入する。例えば n が5なら U は `Integer{x | x < 5}` となる。型引数の具体化を含まない通常の引数の義務は、従来の `ArgSlot` と全引数の文脈で検査する。引数の式の実行順は変えない。

型引数に囲む呼び出しの兄弟のスロットが残る形は、出力や義務の照会へ進む前に E0407 として拒否する。診断は「外の Γ で形成できる型引数を決められない」という推論の失敗として選んだ。述語が偽だと決まったわけではないため E0474 と区別する。依存先を先に局所へ束縛すれば、局所の名前は Lean の値であり、通常の捕捉で受理できる。

脱糖は、兄弟の引数を保存して検査を延期する処理を除き、消去前の閉じた目標型と外の局所から計画を作る。入れ子・パイプ・部分適用・関数値も、記述した式の位置で検査又は捕捉を作る。ArgSlot の欠落を既定値で補わない。

N3 は `annotation_bindings` が入れ子の実引数を取り出すたびに、記録済みの外形を読むようにした。制約の解決・型の流れ・篩の義務は省かず、実引数の長さを結果の契約に加えていない。

## 変えたファイル

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/src/typeck/calls.rs` | 値の式の型付けと値の項の対応、型引数を具体化する期待型への代入、N3 の入れ子の実引数の外形の取得。大きい局所を `#[inline(never)]` の補助へ分けた。 |
| `crates/benitoite/src/typeck/context.rs` | 型引数が兄弟のスロットを参照しないことを、推論の終了後に検査する。 |
| `crates/benitoite/src/ir/desugar/refinement_check.rs` | 閉じた目標型と外の局所からの計画の構築。兄弟の捕捉と検査の延期を削除。 |
| `crates/benitoite/src/ir/desugar/exprs.rs` | 引数を記述順に一度ずつ評価し、既存の対応表で配置する通常の経路へ統一。 |
| `crates/benitoite/src/ir/desugar.rs` | 読者の追随。使わなくなった呼び出し引数の保存欄と初期化を削除。 |
| `crates/benitoite/tests/refinement_domains.rs` | 既存の依存引数・局所の注釈の表を拡張。N2 の表を追加。非値の依存先を受理していた observed の行を、了承済みの拒否へ変更。 |
| `crates/benitoite/src/refinterp/tests.rs` | 依存引数の比較表へ N1 の両順と局所の捕捉・評価順の行を追加。observed の依存先はリテラルへ変更し、検査の入力の評価順を維持。非値の依存先の拒否は型検査の表で確認。 |
| `docs/design/02-impl/02-05-typechecker.md` | 型引数の形成と値の代入、非値の診断、入れ子の型引数から注釈へ渡す外形を記述。 |
| `docs/design/02-impl/02-06-ir-and-lowering.md` | 計画と隠れた局所の構築を、変更後の脱糖に合わせた。 |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.35/results.md` | 本記録（新規）。 |

## 表の行と期待

試験のコメントにも、行ごとの Lean の定義名を記した。

| 試験 | 行の一覧と期待 |
|---|---|
| `refinement_check_in_dependent_arguments` | 元の値・関数値の宣言順と逆順の4行。追加は入れ子の check・パイプ・部分適用・入れ子の関数値を両順にした8行と、先に束縛した局所を捕捉する1行。受理13行。値4は Ok、6は Error。独立した引数も含む出力は `5\n4\n9\n8\n6\n`。VM の Direct/Request と強制GCで確認。非値の依存先は追加4形の両順8行と直接の check の両順2行、計10行で E0407。 |
| `generic_type_arguments_in_dependent_arguments` | N2 の `same(r: 4)`・`Result.Ok(4)`・`Result.map(...)` を両順、依存先の5と非値の `same(r: 5)` の組合せで計12行。5の場合は前二形を受理（4行）、map は E0474（2行）。非値の依存先は全形で E0407（6行）。map の関数は x < 5 の契約を持たないため、値の依存先でも拒否する。 |
| `refinement_annotations_read_inferred_locals` | 元の受理10行に `wrap(xs: [[1, 2]])` と `head(xs: [[1, 2]], d: [])` の2行を追加。値0の注釈を型検査・VM 二方式で受理して実行。元の拒否6行に wrap の値2の注釈の E0474 を追加し、拒否7行。 |
| `refinterp::tests::refinement_check_in_dependent_arguments_matches_vm` | 元の6行のうち observed の依存先を5に変更し、入力の `4\n6\n` を照合。N1 の4形の両順8行、局所の捕捉と評価順1行を追加して計15行。参照インタプリタと VM の Direct/Request が独立に Finished(Ok) と期待出力を満たす。 |

## 修正前の再現と途中の失敗

本番のソースを変更する前に、`inputs/` の全9入力を `target/debug/benitoite run <入力>` で実行した。全て終了3であり、N1 は脱糖、N2・N3 は型検査の段で失敗した。

```text
v1・v2・v3・v5: exit=3
refinement check plan: UnboundVariable(ArgSlot { ... index: 0 })
x1・x3・x5: exit=3
refine obligation query failed: IllSorted(UnboundVar(ArgSlot { ... index: 0 }))
y3・y7: exit=3
refinement predicate has an unbound variable
```

途中の変更で実行した `cargo test -p benitoite --lib typeck::` は、通常の引数の義務まで値へ置換していたため、`named_argument_slots_keep_nested_function_depth`・`named_reordered_literal_call_is_decided`・`named_reordered_slot_obligation_stays_pending`・`nested_function_refers_to_outer_value_and_own_parameter`・`slots_of_different_calls_are_distinct` の5件が失敗した（567 passed; 5 failed; 2 ignored）。既存の試験と期待は変更せず、型引数の具体化を含む引数の期待型への代入に限定して修正した。次の実行は `572 passed; 0 failed; 2 ignored`（45.28秒）であった。

追加した非値の拒否の行は、形成の検査を加える前には「expected E0407」で失敗した。形成の検査の追加後に成功した。補助へ分けた際の `&&[u32] is not an iterator` はスライスの二重の参照を除いて修正した。clippy の最初の実行は新しい列挙型の `_ => false` で `wildcard_enum_match_arm` に失敗し、`matches!` に直した。これらの失敗を検査の成功とは数えていない。

## 完了条件と最終の検査

各コマンドは `<repo>` から `rtk proxy` 経由で実行した。個々の subprocess に1,200秒の上限を付けた。表のコマンドは cargo 以降の引数を示す。fmt の差は `cargo fmt --all` で整えた。

| コマンド | 終了 | 所要（秒） | 出力の行 |
|---|---:|---:|---|
| `cargo test -p benitoite --test refinement_domains -- --exact refinement_check_in_dependent_arguments` | 0 | 4.283 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.14s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 38 filtered out; finished in 3.13s`` |
| `cargo test -p benitoite --test refinement_domains -- --exact generic_type_arguments_in_dependent_arguments` | 0 | 0.725 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 38 filtered out; finished in 0.63s`` |
| `cargo test -p benitoite --test refinement_domains -- --exact refinement_annotations_read_inferred_locals` | 0 | 2.299 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 38 filtered out; finished in 2.21s`` |
| `cargo test -p benitoite --lib -- --exact refinterp::tests::refinement_check_in_dependent_arguments_matches_vm` | 0 | 4.313 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2112 filtered out; finished in 3.04s`` |
| `cargo build -p benitoite --all-targets` | 0 | 26.011 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 25.94s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 9.361 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 9.25s`` |
| `cargo fmt --all -- --check` | 0 | 3.745 | ``出力無し`` |

途中のスタック・IR・参照側の検査も実施した。

```text
cargo test -p benitoite --lib pipeline::tests::stages_fit_the_measured_stack_
test result: ok. 5 passed; 0 failed; 5 ignored; 0 measured; 2103 filtered out; finished in 1.34s
cargo test -p benitoite --lib ir::
test result: ok. 104 passed; 0 failed; 0 ignored; 0 measured; 2009 filtered out; finished in 3.09s
cargo test -p benitoite --lib refinterp::
test result: ok. 47 passed; 0 failed; 1 ignored; 0 measured; 2065 filtered out; finished in 4.89s
```

スタックの5件の ignored は、既存の長い試験である。新しく ignore を付けた試験は無い。

再現の入力は、各行について `target/debug/benitoite run docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.35/inputs/<入力>.bnt` を実行した。

| 入力 | 修正前 | 修正後 | 出力の行 |
|---|---:|---:|---|
| `v1` | 3 | 0 | `true` |
| `v2` | 3 | 0 | `true` |
| `v3` | 3 | 0 | `true` |
| `v5` | 3 | 0 | `true` |
| `x1` | 3 | 0 | 出力無し |
| `x3` | 3 | 2 | `error[E0474]: the refinement condition is not satisfied` |
| `x5` | 3 | 0 | 出力無し |
| `y3` | 3 | 0 | 出力無し |
| `y7` | 3 | 0 | 出力無し |

N1〜N3 の全入力で終了3は無い。N3 は両入力を受理した。x3 は型付けの契約に従う拒否であり、終了2である。

最後に、依頼された lib 全件と refinement_domains 全件を実行した。

| コマンド | 終了 | 所要（秒） | 出力の行 |
|---|---:|---:|---|
| `cargo test -p benitoite --lib` | 101 | 99.641 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: FAILED. 2074 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 99.53s`` |
| `cargo test -p benitoite --test refinement_domains` | 0 | 4.497 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.40s`` |

lib の6件は **sandbox の既知の失敗** である。全てソケットの操作が `Operation not permitted` で拒否された。失敗の完全名は次のとおりであり、それ以外の失敗は0件である。試験を除外せず、全件を実行した。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

| 完了条件 | 結果と確認の入口 |
|---|---|
| 値の依存先を両順で受理し、VM と参照側で篩どおりの Ok/Error を返す | 済み。`refinement_check_in_dependent_arguments` と `refinterp::tests::refinement_check_in_dependent_arguments_matches_vm` を完全名で各1件成功。表の13行・15行と出力を上に記録。 |
| 非値の依存先を利用者の診断で拒否する | 済み。前者の拒否10行と `generic_type_arguments_in_dependent_arguments` の非値6行は E0407。両順を確認。 |
| N1〜N3 の入力が終了3にならず、N3 を受理する | 済み。実 CLI の全9入力と `refinement_annotations_read_inferred_locals` の完全名の成功を記録。 |
| 既存の型検査・脱糖・参照側とスタックの契約を保つ | 済み。型検査572件、IR104件、参照側47件が成功。スタックは実行対象5件が成功し、lib 全件でも同じ試験を実行。 |
| lib 全件の失敗0 | sandbox の既知の失敗。2074件成功、指定済みの Http 6件だけが失敗、33件 ignored。既知の6件を除く失敗は0件。sandbox の外での全件成功は取りまとめが確認する。 |
| 指定の局所の build・clippy・fmt と最後の統合全件 | 済み。全ターゲットの build・clippy と fmt は終了0。最後の refinement_domains は39件成功、失敗0。 |



## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   兄弟の引数の値を代入した型引数を、名前付き引数の両順で同じように扱う契約、非値を利用者の診断で拒否する契約、篩どおりの Ok/Error、記述順の一度だけの評価、入れ子の型引数から局所の注釈を形成する振る舞いを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   型引数に ArgSlot を残す、非値から型を閉じたとみなす、篩を基の型へ落とす、検査を別の式の後へ延期する、入れ子の実引数型の変数を解かず観測する、といった退行で失敗する。N1〜N3 は修正前の実 CLI で全て再現した。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
   既存の依存引数の表は直接の check と裸の関数値、局所の注釈の表は頂上で決まる型引数までで、N1 の4形・N2・N3 を含まなかった。N1・N3 は既存の表を拡張し、N2 は check を使わない独立の型引数形成の表にした。参照側は VM と異なる実行器での計画・捕捉・評価順の危険を確かめる既存の比較表へ追加した。拒否は型検査の表に集めた。通常のスロットの契約の5試験は、型引数形成以外の義務を保つため、そのまま残した。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**
   要しない。実際の構文解析・名前解決・型検査・脱糖・VM と参照インタプリタの境界を使う。非公開のテスト専用の入口、公開範囲の拡大、テストダブルは加えていない。

テスト関数は削除していない。了承済みの受理の変更に合わせ、非値を依存先とする observed の受理行を拒否へ変更した。残りの既存の拒否行と期待は保った。新しい深い入れ子・長い列の試験は無い。追加・変更した表は既定構成で各4秒未満であり、10秒を超える試験として長い試験へ移す必要は無い。gc-stress 構成の追加実行は未実施。VM の表は既存の強制GCの設定で実行した。

本番のコードは 243行追加・192行削除（差し引き+51行）、試験は 288行追加・18行削除（差し引き+270行）である。

## 共通指示9の grep と差分の確認

```sh
git diff 2b40ff338b94c59aceb9430d21c36bd5284eaa12 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は0行、grep の終了は1（一致無し）であった。試験の外の行も0行であり、例外の理由を付す行は無い。`git diff --check` は終了0、出力無しであった。

## 計画からのずれと申し送り

- 受理の変更は設計者が了承した兄弟の引数に依存する型引数の形成に限る。固定署名、Lean、標準の組込みの表、VM の呼び出しの枠は変えていない。追加で触った読者は上のファイルの表に理由を記した。
- Lean の実行、交換の全比較、`scripts/check-formal.sh`、`scripts/check.sh --level work` は未実施。work は依頼の補足に従い取りまとめが行う。
- 改造全体の受け入れ、sandbox の外での既知の Http 6件の再実行、R10b の反例の台本の final 列、コミットと取り込みは取りまとめへ申し送る。
- 20分を超えたコマンドは無い。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。work は別機で走らせた: `scripts/check.sh --level work --base 7d5a68559ad3d244b8a26371e7e8ce116ac85c4c`（自動の選択、統合テストの全て）、外側 599 秒、終了 1。失敗は `random_programs::random_differential` の 60 秒の予算の超過一件だけで、反例は 0 件（300 本、71.8 秒）だった。stack_probe の 13 の形は全て基準の内（`refinement-decomposition` 一段 1,776、`call` 一段 6,250、`list-type` 一段 1,149）。群 E のレビューの二回目の処置の確認（`reviews/RV-R30.E.md` の末尾）は可だった。

補記（2026-11-18、取りまとめ）: 上の work は tests_related の失敗で止まっていた。`random_programs` より後の統合テストと、source_rules・skill_generated・spec_tally は走っていない。R30.36 の版でこれらを名指しして走らせ、全て成功した（`r30/r30.36/results.md` の「取りまとめの確かめと work」）。
