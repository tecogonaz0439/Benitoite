# R40.31b 効果の型引数を基の型に決めるのを、宣言とつながる所だけに限る（処理系）

最新の状態: **未完了（設計の判断待ち）**。設計者の決定（宣言の効果と等しさで結ばれる型引数だけを基の型に決める）を書いたが、決定どおりに絞るだけでは既存の golden（`testdata/handlers/f1-typed-failure.bnt`）と R40.31 が受理していた形が E0514 に戻り、依頼の (ii) の handle の形も受理にならない。(ii) を受理にする追加（Fail の型の等しさの対のうち推論のセルどうしを同じ類にする）を入れた版では、(ii) の主な形が受理になる一方で、同じ golden が core IR の検査で処理系の不具合（`core IR check failed`）になる。どちらの版も取り込める状態ではない。作業木には後者の版（下の「版 B」）を残した。

## 基準と前提

- 担当: Claude Opus 5.5。
- B_WORK: `6ba262229adb6e532c4c00652c04ab3df137cb58`。開始時の HEAD と一致した。作業木は `Benitoite-r40b`、ブランチは `m014/r40.31b`。git の書き込み操作はしていない。
- 依頼の後に取りまとめから受けた補足: Lean の R40-L.31h は Lean の作業木のコミット `10a13fad8` の `formal/Benitoite/Release/Refinement/Surface/FailurePreciseEntryExamples.lean` の末尾の `#guard`。handle で受ける受理の行は `p` を関数の引数にし、欄に篩の無い `record Pos n: Integer end record` で書く。欄に篩を持つ record（pos_effect の形）の照合は R50 の範囲。
- 読んだもの: 依頼文、`units.md` の共通の指示、`r40.31/results.md` の続き1、レビュー `RV-R40.DF-report.md` の中-1、`layers.rs` の既定化と層の対の接続、`effects/handle.rs` の handle の Fail の型の作り方（714〜719行）、Lean の `CheckInfer.lean` の `.raise`（397行）と `.handleFail`（670行）、上の Lean の `#guard`。

## 分かったこと

### 1. レビューの推定「R40.31 の前は受理していた」は成り立たない

レビューの中-1 の入力（下の表の `caught`）を、R40.31 の前の `layers.rs`（`45f8e1bb5^`）に一時に差し替えて CLI の `check` で検査した（終わってから戻した）。結果は E0514（`incompatible failure types \`Integer\` and \`Integer{v | 0 < v}\``、handle の位置）と E0474 が二つだった。R40.31 の前も受理していない。

### 2. handle の失敗型は値の源を持たず、基の型に決まる

handle は Fail の型として新しい型の変数 `error_ty` を作り、本体の効果の上限に置く（`effects/handle.rs` 714〜719行）。本体の raise の E と `error_ty` は Fail の型の等しさの対（`PairKind::Equal`、`ReasonKind::FailureType`）で結ばれるが、層の相はこの対を使う側（`is_use`）として扱い、両側を同じ類にしない（`layers.rs` の `connect_pair`）。比べるのは層を決めた後の正規化した型の同一性である。`error_ty` には値の源が無いので層は基の型に決まる。そのため:

- E を既定化しない（篩を保つ）と、`error_ty`（基の型）と E（篩付き）が食い違って E0514 になる。R40.31 の前の挙動である。
- E を既定化すると（R40.31）、E0514 は出ないが節の `error` は篩を持たず、篩を使う所で E0474 になる。レビューの中-1 の挙動である。

決定どおりに既定化を絞るだけでは、handle の形は R40.31 の前の挙動（E0514）に戻り、(ii) は受理にならない。

### 3. 節の値を返す形は、E と別の理由でも断る

`caught`（節の `error` を篩付きの戻り値へ返す）と Lean と同じ形 `lean_a` は、下のどの版でも raise の呼び出しの位置に E0474 が残る。raise の結果の型引数 T（Lean の `.raise t error` の `t`）が値の源を持たず、handle の結果の合流を通して篩付きの行き先へ流れるためである。T は E と別の型引数であり、この単位の既定化の規則では決まらない。R40.31 の前も同じ位置に E0474 があった（1. の結果）。

### 4. 篩を保つと、節の局所を参照する篩が handle の外へ出る

版 B では golden の `f1-typed-failure.bnt` の `reraised`（内側の節で `Failure.raise(error: String.characterCount(error))`、外側の handle で受ける）が、型検査を通った後の core IR の検査で次の誤りになる（終了状態は golden の不一致）。

```text
testdata/handlers/f1-typed-failure.bnt: core IR check failed: [CoreTypeError { def: "main", ... message: "expected structural effects within EffectSet { failures: [Refined(RefinedTy { base: Con(Builtin(BuiltinTypeId(0)), [], RangeIndex(None)), binder: BinderName(\"r\"), pred: Eq(Var(Bound(0)), Measure(StringCharacters, Var(Local(BindingId(1493))))) })], ... found EffectSet { failures: [Con(Builtin(BuiltinTypeId(0)), [], RangeIndex(None))], ... }" }, CoreTypeError { ... message: "refinement type reached the core checker" }, ...]
```

内側の raise の E は精密な結果 `Integer{r | r = String.characterCount(error)}` を保ち、その述語は内側の節の局所 `error` を参照する。外側の handle の失敗型がこの篩を受けるので、篩が局所の範囲の外へ出る。R40.31 の続き1 の案 B（篩が節の局所を参照する場合）で挙げた危険が実際に起きた形である。層の決定には範囲の外の層を落とす仕組み（`layer_in_scope`）があるが、対象は演算子の層だけで、handle の失敗型は範囲を登録していない。

版 A（絞るだけ）では同じ入力が `check` の時点で E0514（`incompatible failure types \`Integer\` and \`Integer\``、40行20列）になる。

### 5. 既存の失敗（B_WORK でも落ちる）

`cargo test -p benitoite --test desugar_export -- --exact export_corpus_sample_with_refined_stdlib` は、`layers.rs` を B_WORK の版に戻しても `invalid refinement mapping: MappingError("unknown refinement call")`（`tests/desugar_export/exchange.rs` 1145行）で落ちる。この単位の変更と関係しない。B_WORK の版の golden は `test result: ok. 2 passed; 0 failed; ... finished in 116.79s` だった。

## 比べた三つの版

| 版 | `layers.rs` の内容 |
|---|---|
| B_WORK | R40.31 の規則。呼び出す関数の効果の行の Fail の型に現れる未固定の型引数を全て基の型へ既定化する（宣言の Fail が篩を固定する場合を除く） |
| 版 A | 決定どおりに絞るだけ。効果の行だけに現れる型引数は、Fail の型の等しさの対で書いた型の篩の無い位置（宣言の効果）と結ばれるときだけ既定化する |
| 版 B（作業木に残した版） | 版 A に加え、Fail の型の等しさの対のうち両側が推論のセルである位置を同じ類にする（handle の失敗型が raise の E と同じ層を読む）。書いた型の層は類へ移さない |

探りの入力（`function main() -> Unit` を末尾に付けて `benitoite check` で検査した。「受理」は診断0件）:

| 入力 | 形 | B_WORK | 版 A | 版 B |
|---|---|---|---|---|
| `caught` | レビューの中-1。`p: Integer{v \| 0 < v}` を raise し、節の `error` を篩付きの戻り値へ返す | E0474（3:17・4:34） | E0514・E0474・E0474 | E0474（3:17。上の 3.） |
| `f3` | 節の `error` を `need(n: Integer{v \| 0 < v})` へ渡す | E0474（7:42） | E0514・E0474 | 受理 |
| `lean_a` | Lean の `handledParam` と同じ形（欄に篩の無い `Pos`、`p` は引数、節の `error` を返す） | E0474・E0474 | E0514・E0474・E0474 | E0474（6:17。上の 3.） |
| `lean_a_need` | `lean_a` の節の `error` を `need(q: Pos{z \| 0 < Pos.n(z)})` へ渡す | E0474（10:42） | E0514・E0474 | 受理 |
| `lean_c` | Lean の `escapingParam posTy` と同じ形（`uses Failure.Fail[Pos]` で raise を外へ出す） | 受理 | 受理 | 受理 |
| `lean_lit` | `bind p: Pos{…} <- Pos(n: 1)` の字面の形（Lean も拒否） | E0474 ×3 | E0474・E0514・E0474・E0474 | E0474 ×2 |
| `strong` | 節の `error` を `need(n: Integer{v \| 1 < v})` へ渡す（拒否が正しい） | E0474 | E0514・E0474 | E0474 |
| `unused` | handle で受けて値を使わない形・精密な結果を raise して受ける形・注釈付きの lambda を toResult へ渡す形 | 受理 | E0514 ×2 | 受理 |
| `toresult` | 注釈の無い lambda の中の raise を toResult で受ける | 受理 | E0514 | 受理 |
| `twosrc` | 篩の違う二つの raise を一つの handle で受ける（二つ目の関数は拒否が正しい） | E0474（二つ目） | E0514 ×4・E0474 | E0474（二つ目） |
| `rethrow` | 節の `error` を篩付きの引数へ渡してから宣言の Fail[Integer] へ再送する | E0474 | E0514・E0474 | 受理 |
| `pos_effect` | 既存の行（宣言の Fail[Pos] の中で篩付きの局所の値を raise） | 受理 | 受理 | 受理 |
| golden `f1-typed-failure.bnt` | 既存の golden | 受理（golden 全件 ok） | E0514（40:20） | `check` は受理、core IR の検査で処理系の不具合（上の 4.） |

版 A は B_WORK が受理していた `unused`・`toresult`・golden を E0514 に戻す。版 B は (ii) の引数へ渡す形を受理にし、拒否の形（`strong`・`twosrc` の二つ目・`lean_lit`）は拒否のままだが、golden を処理系の不具合にする。

## 判断が要る点（取りまとめへ）

1. 設計者の決定の前提（「R40.31 の前は受理していた」）は 1. のとおり成り立たない。handle で受けて篩を使う形は、どの版でも既定化の規則だけでは受理にならない。
2. 篩を保つ（版 A・B）と、精密な結果のように局所を参照する篩が handle の外へ出る（4.）。設計の候補:
   - (a) 版 B に、handle の失敗型の範囲を登録し（`effects/handle.rs` の `error_ty` に `layer_scope` を足す）、範囲の外の層は演算子の層に限らず基の型に落とす。`effects/handle.rs` は触るファイルの外で、`layer_in_scope` の対象を広げる設計の変更である。
   - (b) R40.31 の規則（B_WORK）に戻し、handle で受けて篩を使う形の狭まりを docs/todo に登録する（レビューの中-1 の修正の案 (2) の後者）。
   - (c) 版 B の同値化を、篩が局所を参照しない場合に限る（R40.31 の続き1 の案 B に近い）。
3. 節の `error` を返す形（`caught`・`lean_a`）は、raise の結果の型引数 T の選び方の問題で、どの候補でも残る（3.）。Lean の (a) と同じ入力の受理の行は、この単位では書けない。

## 変えたファイル（作業木に残した版 B）

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/solve/layers.rs` | `non_positive_result_arguments` の戻り値を、戻り値の側（`results`）と効果の行の側（`failures`）に分けた非公開の型 `DefaultCandidates` にした。`mark_default_arguments` は `failures` だけの型引数を、`cells_linked_to_declared_failure`（新しい補助の関数）が集めた「Fail の型の等しさの対で書いた型の篩の無い位置と結ばれるセルの類」に入るときだけ既定化する。`connect_pair` に Fail の型の等しさの対の分岐を足し、`equate_failure_cells`（新しい補助の関数）で両側がセルの位置だけを同じ類にする（版 B の追加） |
| `crates/benitoite/src/typeck/tests/refinement.rs` | J-R40-23 の表 `inferred_type_arguments_follow_result_variance` に7行を足し、既存の行「failure effect defaults its inferred type argument」のコメントを決定に合わせた（下の表） |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | `r10b.26/probes/pos_effect.bnt` の行のコメントを決定に合わせた（期待と入力は変えていない） |
| 本書（新規） | |

`refinement_domains.rs` は変えていない。

### J-R40-23 の表に足した行（版 B で全て通る）

| 行の名前 | 宣言と結ばれるか | 期待 | Lean のコメント |
|---|---|---|---|
| failure effect linked to the declared effect defaults a refined value | 結ばれる（`uses Failure.Fail[Integer]`） | 受理、E は篩なし | R40-L.31h |
| failure caught by handle passes its refinement to an argument | 結ばれない | 受理、E は篩付き | R40-L.31h |
| failure caught by handle keeps a refined record type argument | 結ばれない | 受理、E は篩付き | `accepts (handledParam positiveTy)` と同じ record と引数の形（節の値は引数へ渡す。3. のため） |
| failure escaping to the declared effect defaults a refined record | 結ばれる（`uses Failure.Fail[Pos]`） | 受理、E は篩なし | `accepts (escapingParam posTy)` と同じ入力 |
| failure caught by handle without using the value | 結ばれない | 受理、E は篩付き | R40-L.31h |
| failure caught by handle does not strengthen the refinement | 結ばれない | 拒否（E0474） | R40-L.31h |
| failure caught by handle does not strengthen a record refinement | 結ばれない | 拒否（E0474） | R40-L.31h |

Lean の `rejects (handledParam posTy)`・`rejects (escapingParam positiveTy)` は失敗の型を明示する形で、処理系には E を明示する構文が無いので書けない。Lean の `accepts (handledParam positiveTy)` と同じ入力（`lean_a`）は 3. のため処理系が拒否する（Lean より狭い）。

## P1（Lean より広く受理しないこと）

Lean は raise の失敗の型と handle の失敗の型を明示し（`.raise t error`、`.handleFail error t body clause`）、失敗型の推論をしない。Fail の型は `CheckCompare.failSub` の `normTyEq` で比べる。処理系は E と handle の失敗型を推論で一つの型に決めるだけで、値から E への部分型の義務（Flow の対）と、層を決めた後の Fail の型の同一性の検査（`layers.rs` の `FailureType` の分岐）は残す。版 A・B で受理になる形は、処理系の決めた型を Lean の明示の型として書けば Lean も受理する形である（例: `f3` は E と handle の失敗型を `Integer{v | 0 < v}` と書いた Lean の入力）。版 A は既定化を減らすだけで受理を広げない。版 B の同値化は推論の層を共有させるだけで、書いた型の層を類へ移さないので、宣言の Fail の型を推論の E へ持ち込まない（「the declared effect does not refine an inferred failure type」は E0514 のまま）。ただし版 B は 4. の範囲の外への持ち出しを型検査で止めないので、取り込めない。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 推論で決める Fail の型引数を、宣言の効果の篩の無い Fail の型と等しさで結ばれるときだけ基の型に決め、結ばれない（handle で受ける）ときは篩を保って節の局所が使えること、値の義務と Fail の型の同一性の検査が残ること。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 宣言とつながらない E まで既定化する（R40.31 の規則。「passes its refinement」「keeps a refined record」の行が E0474 で失敗する。B_WORK で `f3`・`lean_a_need` が E0474 であることを上の表で確かめた）、宣言とつながる E を既定化しない（「linked … defaults」「escaping …」の行が篩付きの E で失敗する）、handle の失敗型が E の層を読まない（版 A。受理の行が E0514 で失敗する）、篩の義務を落とす（拒否の2行が受理になる）。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 型引数の選び方の持ち主は J-R40-23 の表であり、新しい試験を作らずに行を足した。既存の行は宣言とつながる形と明示の型引数の形だけで、handle で受ける形が無かった。受理の5行に拒否の2行を対にした。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。型検査の公開の出力（`type_args` と診断）を読む。

深い入れ子・長いリストの試験は足していない。

## 完全名の存在と成功（版 B）

存在は `cargo test -p benitoite --lib -- --list` の `typeck::tests::refinement::inferred_type_arguments_follow_result_variance: test` と `typeck::tests::refine_check::layers_follow_sources_after_cores: test`（lib の全件に含まれる）。

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::inferred_type_arguments_follow_result_variance` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2157 filtered out; finished in 4.29s` |

## 検査の結果（版 B、最終のコード）

| コマンド | 終了 | 出力の行 |
|---|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 44.50s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 37.92s` |
| `cargo fmt --all -- --check` | 0 | 出力なし |
| `cargo test -p benitoite --lib` | 0 | `test result: ok. 2125 passed; 0 failed; 33 ignored; 0 measured; 0 filtered out; finished in 121.10s` |
| `cargo test -p benitoite --test refinement_domains` | 0 | `test result: ok. 78 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.87s` |
| `cargo test -p benitoite --test property_library` | 0 | `test result: ok. 21 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 8.62s` |
| `cargo test -p benitoite --test desugar_export` | 101 | `test result: FAILED. 69 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 17.73s`。失敗は `export_corpus_sample_with_refined_stdlib` だけで、B_WORK の `layers.rs` でも同じく落ちる（上の 5.）。`export_batch2_failure`（R40.31 の `translated`）は通った |
| `cargo test -p benitoite --test golden` | 101 | `test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 71.17s`。`golden_suite` の失敗は `testdata/handlers/f1-typed-failure.bnt: core IR check failed`（上の 4.）。この単位の変更による失敗である。network の10入力は差の比較から除かれる既知の扱いで、http の失敗は出なかった |

`pos_effect` の行（`layers_follow_sources_after_cores`）は lib の全件に含まれて通った。版 A の lib の全件は走らせていない（探りと golden の入力と交換試験の一件だけで比べた）。

## 共通指示10の grep

```sh
git diff 6ba262229adb6e532c4c00652c04ab3df137cb58 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

```rust
+                continue;
+                continue;
```

どちらも `layers.rs` の `cells_linked_to_declared_failure` の中で、試験のモジュールの外である。一つ目は Fail の型の等しさの対でない対を飛ばす。二つ目は両側の原子の数が違う対を飛ばす。どちらも事実を落とす側であり、飛ばした対のセルは「宣言と結ばれる」に入らず既定化されない（篩を保つ）だけで、値の義務と Fail の型の同一性の検査（`layers.rs` の `FailureType` の分岐は全ての対を検査する）は残る。義務は落とさない。`equate_failure_cells` も原子の数が違えば類をつながず抜けるが、grep の条件には当たらず、同じく検査は残る。`git diff --check` は終了0だった。追加した関数は再帰の関数でなく、`#[inline(never)]` を付けた。

## 申し送り

- 取りまとめの判断（上の「判断が要る点」）を待つ。版 A に戻すときは `connect_pair` の Fail の型の分岐と `equate_failure_cells` を消す。B_WORK に戻すときは `layers.rs` と試験の二つのファイルを B_WORK に戻す。
- 足した行のうち handle で受ける受理の4行（篩付きの E を照合する）は、B_WORK と版 A では落ちる。判断が (b) なら消す。
- 取りまとめの作業用の `scratchpad/p/` に、この単位の探りの入力を一時に書いた。そこに前からあった同じ名前のファイル（`f3.bnt` など。レビューの探りの可能性がある）を上書きしたかもしれない。この単位の入力は `scratchpad/r40.31b/` に写した。
- 設計書 02-05「篩の層の決定」は変えていない（判断の後に書く）。
- `scripts/check.sh --level work`、Lean のビルド、長い検査は走らせていない。
