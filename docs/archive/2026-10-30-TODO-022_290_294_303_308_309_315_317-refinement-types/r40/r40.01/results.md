# R40.01 の読みの結果と停止の記録

**(a) Lean の公開の `Range.checkInteger` の結果は、篩の無い data である。** `.b016` の `tel` の結果は `Result[CheckedInteger, RangeError]` に相当し、その型引数 `CheckedInteger` は `.data` である。`.b020`・`.b025` の `CheckedLength`・`CheckedIndex` も篩を持たない。したがって、依頼の第一段の停止条件に該当する。`Range.bnt` と試験は変更せず、R40-L.01 が必要であると取りまとめへ返す。

**(b) signatures.md 第1.1節の三つの欄の依存の形は、ソースを読んだ限り、Lean の述語へ連言の入れ子・等号の向きまで同じ形で写る。** `Ty::refined` が連言を右入れ子に正規化し、`record_refinement` が欄の束縛を全体の値の射影へ置換するためである。新しい試験による確認は未実施であり、この読みを試験の成功として数えない。

2026-11-18。最初の読みと停止判定は20分以内に行った。作業場所を `<repo>`、`L/` を `formal/Benitoite/Release/Refinement/`、`S/` を `L/Surface/`、`src/` を `crates/benitoite/src/` と書く。

## 基準と変更の範囲

基準 B_WORK は `d35bf6fa687c54ff44946dbf01a3e24dcbbaa2c0`。開始時に `git log -1 --format='%H %s'` を実行した出力は次のとおりであった。

```text
d35bf6fa687c54ff44946dbf01a3e24dcbbaa2c0 R40.06a: record that Lean rejects the outer-variable nonempty use
```

開始時の `git diff --stat` の出力は空であった。`private/AGENTS.md` は存在しなかった。git の書き込み操作、Lean のビルド、形式化の全比較は行っていない。

変更したファイルはこの `results.md` のみである。`src/prelude/stdlib/Range.bnt`、`src/typeck/tests/refinement.rs`、Lean、生成の Skill は変更していない。本番のコードと試験の行数の増減はいずれも0行である。

## (a) 公開の検査関数から精密な射影まで

### 標準表が参照する結果の型

`rg -n 'b016|b020|b025' L/StandardModelDeclarations.lean` で元定義を確認した。該当する出力の行は次のとおりである（`L/` は上記の略記）。

```text
425:  | .b016 => (StandardOrdinaryCoreProgram.program.defs "Range.checkInteger" : Option Def).get (by rfl)
429:  | .b020 => (StandardOrdinaryCoreProgram.program.defs "Range.checkLength" : Option Def).get (by rfl)
434:  | .b025 => (StandardOrdinaryCoreProgram.program.defs "Range.checkIndex" : Option Def).get (by rfl)
```

`sed -n '1,155p' L/StandardOrdinaryCoreProgram.lean` と `sed -n '1,120p' L/StandardOrdinaryCoreBodies.lean` で、次の定義を読んだ。

```lean
-- StandardOrdinaryCoreProgram.lean
private def ci : Ty := Record.type .checkedInteger
private def cl : Ty := Record.type .checkedLength
private def cx : Ty := Record.type .checkedIndex
private def result (a : Ty) (err : String) : Ty := .data StandardSafe.names.result [a,.data err []]
private def rangeResult : Ty := result ci "Benitoite.Range.RangeError"
private def lengthResult : Ty := result cl "Benitoite.Range.LengthError"
private def indexResult : Ty := result cx "Benitoite.Range.IndexError"
-- API.result
 | .checkInteger => rangeResult | .checkLength => lengthResult | .checkIndex => indexResult
-- API.definition
def API.definition (a : API) : Def := ⟨a.context,a.neffs,a.names,a.inputs,a.result,a.effect,a.body, []⟩

-- StandardOrdinaryCoreBodies.lean
def Record.type (r : Record) : Ty := .data r.owner (if r.arity=0 then [] else [.tvar 0])
```

`L/Syntax.lean:466` の `signatureTel` は引数を `.param` として並べ、末尾に `.done r e` を置く。同470行の `Def.tel` はその関数を `d.ret` に適用する。したがって `.b016` の末尾の型は次の形になる。

```lean
.data StandardSafe.names.result
  [.data (Record.owner .checkedInteger) [], .data "Benitoite.Range.RangeError" []]
```

ここに `InternalContracts.checkedIntegerType` は現れない。`.b020`・`.b025` もそれぞれ `.data (Record.owner .checkedLength) [.tvar 0]`、`.data (Record.owner .checkedIndex) [.tvar 0]` を結果の型引数にする。

さらに `L/StandardModelDeclarations.lean:680` 付近の `Body.tel` は、合成表へ名前を写した後も `body.definition.tel = body.original.tel` であることを示す。`program`（同712行）は `Body.definition` の表を読む。名前を写す段で上記の通常の結果型が精密な結果型へ変わることはない。

### Result.Ok の腕と公開名の対応

`L/StandardOrdinaryCoreBodies.lean` の `Record.fields` は三つの Checked* について、基の整数・リスト・型変数だけを持つ。Result の構成子は `Result.Ok` の欄を `.tvar 0` と宣言するため、上記の結果のパターンに束縛した `c` の型も篩の無い data になる。`L/StandardSafeFieldGap.lean` の `ciDecl` も整数三欄であり、そこで使う `inputType := checkedIntegerType names` とは別に定義されている。構成子の欄から篩を取り戻す構造ではない。

`sed -n '1,160p' L/PublicNames.lean` で `safeEntries` 全19行を読んだ。`Range.checkInteger`・`Range.checkLength`・`Range.checkIndex` の行は無い。一方、`Range.minimum` は `%Range.minimum.refined` へ対応する。`L/StandardSafeContracts.lean:57` の `checkedIntegerProjection n 0` の引数は `checkedIntegerType n` であり、最小値と値と最大値の大小関係を要求する。

実入口は `S/CheckAccept.lean:16` の `checkProgramAccepted` である。先に `checkProgram` を実行し、成功した場合だけ `acceptProgram` を実行する。`S/CheckTables.lean:21` の `checkProgram` は準備した表で本体を検査する。`S/CheckInfer.lean:674` の `inferArmsFuel` は、`CheckPatterns.altsTy` の欄の型、照合・除外の事実、欄と照合対象の関係を腕へ渡す。`Result.Ok` という構成子の判定と欄の等号は、CheckedInteger の端点の大小関係を与えない。同91行の `coerceExpr` は、篩を導入するときにその値の項について論理の証明書を要求する。

したがって、別の仮定や明示的な篩の検査の無い `match Range.checkInteger(..) with case Result.Ok(c) -> Range.minimum(c)` は、`Range.minimum` を精密側に対応させた場合、その引数の篩を上記の通常の結果型から証明できない。型付けの検査が成功しなければ `acceptProgram` によって受理へ変わることもない。これは定義を読んだ判定であり、この入力を Lean の実入口で実行した結果ではない。

P1 を保つには R40-L.01 を先に行う必要がある。処理系だけで Checked* を篩付きにする変更は行わない。`StandardModelSignatures.lean` の `precisionProvider` も読んだが、コレクション等の組込みの署名の表であり、上記三つの通常の本体の結果を変更する定義ではない。

## (b) R10 の欄の依存と三つの述語

`src/typeck/decls.rs:1278` は `refine_lower::predicate` の結果を `Ty::refined` に渡す。`src/typeck/refine_lower.rs:431` 付近の `lower_logic` は連言を左から組むが、`src/types/mod.rs:864` の `Ty::refined` は葉を左から集め、`src/types/refine.rs:2403` の `and_of_conjuncts` で右入れ子へ正規化する。`lower_comparison` は整数の `=` を `Pred::Eq(left, right)` とし、等号の左右を交換しない。

その後、`src/typeck/decls.rs:540` の `record_refinement` が、欄自身をその欄の射影へ、前の欄を対応する位置の射影へ写す。`collect_field_preds` が集める篩は今回の各宣言では一つだけであり、末尾の `Pred::True` は `Pred::and` で除かれる。`Pred::bind` による値の置換は連言の形を保つ。

次の表で `fN` は record 全体の値の位置 N の欄、`L` はリストの長さの measure を表す。`and` は右辺に示す括弧の形の `Pred::And` である。

| 宣言案 | 写った全体の述語（ソースからの判定） | Lean の対応 |
|---|---|---|
| CheckedInteger の `value` の篩 | `(f0 <= f2) and (f2 <= f1)` | `InternalContracts.checkedIntegerType` |
| CheckedLength の `values` の篩 | `(f2 = L(f3)) and ((f0 <= f2) and (f2 <= f1))` | `InternalContracts.checkedLengthType` |
| CheckedIndex の `index` の篩 | `(0 <= f1) and (f1 < L(f0))` | `InternalContracts.checkedIndexType` |

`L/StandardSafeContracts.lean:32`〜の三つの定義と比較した。CheckedLength の等号は `length = List.length(xs)` の順のままである。CheckedIndex の `element` とリストの要素との関係はどちらの述語にも追加しない。三つとも欄の順・sort・measure・比較の向きが対応する。新しい試験で `record_refinements` を照合する実行は、停止条件に従い行っていない。

## 完了条件と局所の検査

以下はすべて未実施である。(a) が篩の無い data の場合は「Range.bnt と試験を変えずにそこで止めて報告する」という、取りまとめの補足を優先した。成功の出力の行は無い。

| 対象 | コマンド | 状態 |
|---|---|---|
| 三つの述語の一致と逆転した端点の E0474 | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::range_checked_records_match_lean_predicates` | 未実施。試験を追加していない |
| 全ての標準の本体の型検査 | `cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | 未実施 |
| 全ての標準のソースの脱糖と順序・名前 | `cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | 未実施 |
| 全ての標準のソースの名前解決 | `cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve` | 未実施 |
| CLI 入口の到達する標準本体の選択 | `cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | 未実施 |
| Range の文書の例 | `cargo test -p benitoite --test stdlib_doc_examples` | 未実施 |
| 途中の関係する試験 | `cargo test -p benitoite --lib -- typeck::tests::refinement` | 未実施 |
| 全ターゲットのビルド | `cargo build -p benitoite --all-targets` | 未実施 |
| 全ターゲットの clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | 未実施 |
| Rust の書式 | `cargo fmt --all -- --check` | 未実施 |
| 最後の lib 全件 | `cargo test -p benitoite --lib` | 未実施。実行件数は未取得 |
| 生成の Skill | `cargo run -p benitoite --example gen_skill` | 未実施。標準のソースの変更無し |
| checks.md 第2節の work | 取りまとめが担当するため、この作業では実行しない | 未実施 |

`runtime::io::http::tests` の6件と golden の `network/` の10入力は、依頼に記された sandbox の既知の失敗である。今回は実行していないので、実際に失敗した件数としては数えない。他の検査の失敗も観測していない。

## test-audit の作成時の関門

試験は追加・変更・削除していない。四つの問いをスキルの文のまま示し、再開時の試験の目的を記録する。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   再開時に予定する試験は、標準の三つの宣言が Lean と同じ全体の篩を作る契約と、端点を逆にした構築を E0474 で拒否する振る舞いを守る。今回は未作成である。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   欄の番号・比較の向き・長さの等号の左右・連言の入れ子がずれる変更、または構築の義務を落とす変更で失敗することを予定する。今回その失敗の実行確認はしていない。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   既存の `record_refinement_matches_lean_field_env` は二欄の Span の依存を確かめる。標準の三つの宣言とそれぞれの Lean の契約との一致は対象にしていない。再開時は型検査の境界で三行と拒否の行を一つの試験にまとめる。今回は重複する試験を加えていない。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   既存の `check_files` と型検査の出力を使う形を予定し、新しい差し込み口は不要である。今回は本番のコードと試験の補助を変更していない。

## 共通の指示10の grep

実行したコマンドは次のとおりである。生の diff を取得するため `rtk proxy` を使った。

```sh
rtk proxy git diff d35bf6fa687c54ff44946dbf01a3e24dcbbaa2c0 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力は0行、終了値は1（grep の一致無し）であった。`git diff --numstat` でも対象の差分は0行であった。今回追加した行によって事実や義務を落とす変更は無い。

## 計画からのずれと申し送り

依頼の写しと units.md の R40.01 の節に、作業の内容の食い違いは見つからなかった。第一段で条件不成立となったため、実装と全完了条件の検査には進んでいない。これは取りまとめの補足が定める停止分岐であり、R40.01 の実装完了とは報告しない。

取りまとめには、R40-L.01 を先に置き、R40.12 をその取り込みの後にする判断を申し送る。R40.01 の宣言と試験の変更も、Lean の結果型を直した後に再開する。J-R40-3 には、三つの宣言案はソースを読んだ限り対応するが、実際の型検査の出力との一致は未検証であることを返す。署名の欄や関数の引数・結果の変更案は追加していない。

`checkInteger`・`checkLength`・`checkIndex` の本体が新しい構築の義務を満たすかは未検証である。特に `checkLength` の長さの等号は既知の再確認点として残る。本体の変更や `match` による書き直し案は、実際に失敗を確かめる段階へ進んでいないため、この作業では決めていない。
