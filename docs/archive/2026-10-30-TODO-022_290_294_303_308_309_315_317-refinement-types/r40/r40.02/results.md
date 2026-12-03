# R40.02b の結果

## 続き2: 群 A の所見1、総称の引数へ精密な結果を渡す退行

取りまとめからの「続き2」に対応した。開始版は `b045a923fc45e47aee648e1ee5a64912d55b0e43`（`m014/r40.02b`）。開始時の `git diff --stat` は出力なしだった。従来の B_WORK `5577ad96afb2328ecbf4b2d6dbfc19596c2689b3` と区別し、今回の差分は開始版に対して記録する。`<repo>` は作業場所を指す。

提示された head・tail→identity の二行と、利用者の wrap を identity・Option.map・count へ渡す形を受理するように修正した。正の長さを満たさない二つの対照は E0474 で拒否した。最後の lib 全件は HTTP の sandbox の既知の6件だけが失敗し、交換の全件は従来どおり群 X の担当である `export_interval_manifest` だけが失敗した。

### 変更したファイルと範囲

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/typeck/context.rs` | 頂上だけの `type_independent_forget` を、具体化前の推論型を通常の変性で辿り、全ての末端が反射または forget だけで閉じることを確かめる `Body::type_independent_subtyping` に置き換えた |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 同じ場所に `precise_builtin_generic_refined_arguments_preserve_inference` を追加。4受理行（head・tail の2呼び出しを含む）と2拒否行を表にした |
| この `results.md` | 「続き2」の根拠・試験・検査結果を追加。下に続き1までの記録を保存した |

今回の Rust の差分は、本番46行追加・13行削除（差し引き33行増）、試験65行増である。既存の試験・stdout の期待は変えていない。標準ソース、組込みの表、Lean、交換の実装、公開 API は変更していない。git の書き込み操作も行っていない。

### 原因と修正

単一化の `flow_inner` は、篩付きの型を未束縛の型変数へ流すとき、篩を保って結ぶ。この動作は、総称の後続の引数の推論で篩を利用するために必要なので変更していない。一方、続き1の `type_independent_forget` は行き先に篩が無い形だけを認めていた。identity の T が篩付きの結果型そのものになり、zonk 後の from/to が篩まで同一になっても、型引数が未確定という理由で内部エラーにしていた。

最初に反射を認める修正を試すと、head・tail→identity と wrap→identity は成功したが、wrap→Option.map に内部エラーが1件残った。一時的に診断へ zonk 後の型を出して、次の構造を確認した。一時的な診断の変更は取り除いた。

```text
from = Option[List[?4]{r | length(r) = length(ArgSlot(wrapCall, 0))}]
to   = Option[List[?4]]
```

これは Option の共変の型引数の位置での forget である。そこで、個々の関数名や、結果型が頂上の篩かどうかを条件にする処理をやめ、未確定の型引数に依存せず証明できる包含の構造を確かめる形にした。

- 篩・型変数の同一性・範囲の添字まで同一の組は反射で閉じる。異なる未確定変数を、後で同じ Unit になることを理由に同一とはしない。
- 左にだけ頂上の篩があれば、その基と右を次に比べる。ここで行うのは左の篩の forget だけである。両側に異なる篩がある形や、右に篩を導入する形には、この規則を使わない。
- 同じ型構成子・同じ範囲の添字・同じ引数の個数なら、既存の `con_variances` が返す通常の変性に従って引数を比べる。共変は同じ向き、反変は逆向き、不変は篩まで含めた構造の等号だけを認める。data の変性の表の欠落や個数の不一致は、既存の不変の扱いを維持する。比較する列の長さも一致を確かめ、zip で位置を落とさない。
- 上記で閉じない組は既定化の対象にしない。値の項を使う義務は、従来の制限を保ち、反射の場合だけを対象にする。

この確認は Vec による明示の積み重ねで行う。補助関数は `#[inline(never)]` とし、再帰関数の枠や Body の欄を増やしていない。

未確定な型の具体化は、この確認が全て成功した後に、既存の出力と同じ `Solver::finalize` を使う。義務は捨てず、従来の文脈の構築、`RefineOutcome` の作成、部分型の分解と判定へ進める。未知の述語や判定の失敗を true に置き換えず、右の篩の義務を消さず、単一化で篩を基の型へ変更する処理も加えていない。

### Lean の受理との対応

期待は次の定義を読んで決め、処理系の出力から書いていない。

- `L/StandardModelSignatures.lean` の p260/p267 は `source0 = StandardHeadTail.builtins` の `headSignature`・`tailSignature` を使う。要素型のパラメータは値の型一つであり、述語は Option の構成子と List の長さだけを観測する。要素型自体を観測する述語ではない。
- `S/CheckArguments.lean` の `head`、`S/CheckFormation.lean` の `signatureInstance`・`instTel` は、型引数の形成と kind を検査し、`Tel.rawBind (typeEnvAt 0 ts es)` によって依存列を具体化する。今回の修正は、型引数の形成・スコープや、実入口 `S/CheckAccept.lean` の `checkProgramAccepted` / `acceptProgram` の条件を変えない。
- `L/Le.lean` の `Ty.LeQ.refl` は、篩を含む任意の型 a について a ≤ a を認める。`S/CheckInferCertificates.lean` の `leFuel` は、篩の腕へ進む前に `rawTyEq` で `.refl` を作る。`S/CheckSubtyping.lean` の `LeCertificate.check` もこれを検査する。identity の T に精密な型を保ったまま、同じ型へ渡す場合がこれに当たる。
- 同じファイルの `leFuel` は左だけが篩型なら `.forget` を使う。data の型引数は `argumentsFuel` が通常の変性に従って分ける。`L/Le.lean` の `Ty.LeQ.data`・`TypeArgsLe.covariant_cons`・`contravariant_cons`・`invariant_cons` に対応する。wrap→Option.map の内側の forget も、Option の共変の引数の包含から List の forget へ進む構造である。
- `Ty.LeQ.forget` と反射の各末端は、未確定な要素型のどの具体化についても成り立つ。例えば、空リストの残った要素型に出力と同じ Unit を選んでも、反射の型の同一性、forget の同じ基、List の長さの sort は変わらない。異なる型変数をこの選択で同一化して証明することは、事前の構造の確認が断る。具体化によって一般の篩の導入の義務を真にする処理ではない。

wrap の戻り値の長さの関係も、要素型には依らない。identity へはその型自体を型引数として渡せる。count は同じ基の List を要求するので forget が使える。Option.map の callback が List.length を呼ぶ場合も要素型を要求しない。一方、任意の列を受け取る callback に正の長さを要求することや、wrap の空の結果を正の長さの型へ渡すことは、反射と forget では証明できず E0474 となる。

これは Lean の実検査器が使う規則と具体化の定義の読み取りによる根拠であり、Lean のビルドや新しい `#guard` を実行したという意味ではない。行18の R40-L.11c (4) の実入口での確認は、従来の分担のままである。docs/todo の TODO-337 全体を完了したとはしない。

### 再現と表の試験

提示された入力をそのまま実 CLI でも確認した。

```benitoite
function identity[T](x: T) -> T
  return x
end function
function main() -> Unit
  bind a <- identity(x: List.tail(xs: []))
  bind b <- identity(x: List.head(xs: []))
end function
```

利用者の関数の行は、次の宣言を共通に使う。

```benitoite
function identity[T](x: T) -> T
  return x
end function
function wrap[T](xs: List[T]) -> List[T]{r | List.length(r) = List.length(xs)}
  return xs
end function
function count[T](xs: List[T]) -> Integer
  return List.length(xs: xs)
end function
function need(xs: List[Integer]{r | 0 < List.length(r)}) -> Unit
  ()
end function
```

| 試験の行 | main の本体の形 | Lean から決めた期待と最終の実測 |
|---|---|---|
| builtin identity | 提示の head・tail の2行 | 診断0件、CLI 終了0 |
| wrap identity | `bind a <- identity(x: wrap(xs: []))` | 診断0件、CLI 終了0 |
| wrap map | `bind a <- Option.map(o: Option.Some(wrap(xs: [])), f: lambda(value) return List.length(xs: value) end lambda)` | 診断0件、CLI 終了0 |
| wrap generic argument | `bind a <- count(xs: wrap(xs: []))` | 診断0件、CLI 終了0 |
| reject identity | `need(xs: identity(x: wrap(xs: [])))` | E0474 が1件、CLI 終了2 |
| reject map | `bind a <- Option.map(o: Option.Some(wrap(xs: [])), f: lambda(value) need(xs: value) end lambda)` | E0474 が1件、CLI 終了2 |

修正前の開始版で、新しい完全名を実行して失敗を確認した。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::precise_builtin_generic_refined_arguments_preserve_inference
builtin identity: "refine obligation has an unresolved type"（2件）
wrap identity: "refine obligation has an unresolved type"（1件）
wrap map: "refine obligation has an unresolved type"（2件）
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2126 filtered out; finished in 0.44s
```

開始版では、count の行は続き1の forget の修正により既に成功した。二つの拒否の行も期待どおりだった。反射だけを追加した途中の試行は、wrap map の内部エラー1件が残って失敗した。通常の変性に従って内側の forget も確かめる最終版で6行全てが成功した。

### 完全名と対象検査

存在は成功とは別に確認した。

```text
cargo test -p benitoite --lib -- --list
2127 tests, 0 benchmarks
cargo test -p benitoite --test desugar_export -- --list
60 tests, 0 benchmarks
```

以下の完全名13件を個別に実行した。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::precise_builtin_generic_refined_arguments_preserve_inference
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2126 filtered out; finished in 1.13s
```

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::precise_builtin_empty_tail_through_map_preserves_inference
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2126 filtered out; finished in 0.25s
```

```text
cargo test -p benitoite --lib -- --exact bytecode::codegen::tests::rewritten_eval_programs_keep_outputs
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2126 filtered out; finished in 4.85s
```

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::precise_builtin_schemes_match_lean
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2126 filtered out; finished in 0.07s
```

```text
cargo test -p benitoite --lib -- --exact builtins::table::tests::precise_scheme_bases_match_declarations
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2126 filtered out; finished in 0.06s
```

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::user_option_testers_in_refinements_remain_rejected
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2126 filtered out; finished in 0.14s
```

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::precise_builtin_non_value_argument_facts_match_lean
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2126 filtered out; finished in 0.14s
```

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::precise_builtin_inconsistent_declarations_are_internal_errors
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2126 filtered out; finished in 0.13s
```

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::precise_builtin_constructor_facts_are_used
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2126 filtered out; finished in 0.29s
```

```text
cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2126 filtered out; finished in 0.31s
```

```text
cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2126 filtered out; finished in 0.36s
```

```text
cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2126 filtered out; finished in 0.06s
```

```text
cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2126 filtered out; finished in 0.09s
```

```text
cargo test -p benitoite --lib -- typeck::tests::refinement builtins::table
test result: ok. 128 passed; 0 failed; 0 ignored; 0 measured; 1999 filtered out; finished in 6.31s
```

実 CLI の確認には、build 後の `target/debug/benitoite check <各入力を保存した一時ファイル>` を使った。上の6入力をそれぞれ実行し、受理行は全て出力なし、終了0、拒否行は全て E0474・終了2だった。

### 局所の検査と最後の lib 全件


```text
cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 27.92s
終了0
```

```text
cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.99s
終了0
```

```text
cargo fmt --all -- --check
（出力なし）
終了0
```

```text
cargo test -p benitoite --test desugar_export
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.16s
test result: FAILED. 58 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 14.70s
終了101
```

```text
cargo test -p benitoite --lib
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: FAILED. 2088 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 100.36s
終了101
```

lib の失敗は以下の sandbox の既知の6件だけである。前回の実行結果の試験も成功し、既存の期待を変えていない。

```text
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
```

交換は `export_interval_manifest` の失敗だけで、除外定義の実測17件に対する期待16件は変えていない。群 X への経路は従来と同じである。

```text
testdata/packages/json-wasm-same/main.bnt
  → dependency WasmJson（../libraries.files/wasm-json）
  → WasmJson.Codec
  → libraries.files/wasm-json/Nodes.bnt:38 の WasmJson.Nodes.flattenFrom
  → 39行の List.head(work)、42行の List.tail(work)
  → tests/desugar_export/exchange.rs:943 / 961 の依存する関数の型・篩型
  → interval/manifest.rs:333 / 332 の outsideDependentFunction / outsideRefinement
```

R40.35a〜.35c の担当と、群 X の後で取り込む条件は維持する。今回、交換や在庫の担当範囲へは進んでいない。

### test-audit の四つの問い

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 型検査の公開入口で、精密な結果を総称の引数や構成子・高階の引数へ渡しても内部エラーにせず、Lean が認める反射と forget の形を受理すること、異なる述語の義務は E0474 で断ることを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 未確定な要素型が残る反射を内部エラーにする変更、頂上の forget だけを扱って構成子の内側を扱わない変更、または一般の篩の義務まで既定化で成功にする変更で失敗する。開始版で実際の内部エラーによる失敗を確認した。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 続き1の試験は行き先に篩が無い頂上の forget と注釈付きの対照を扱う。今回の反射や構成子の型引数の内側の forget は通らず、その試験だけでは捕まえなかった。新しい一つの表で必要な受理・拒否を共通の宣言にまとめ、コード生成・CLI の新しい試験は増やしていない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。既存の本物の読み込み・名前解決・型検査の入口と、利用者が書くソースを使う。非公開の判定の単体試験や、テスト用のフラグは足していない。

新しい試験は最終版で約1秒、10秒未満だった。深い構造や長いリストは追加しておらず、長い試験や ignore へ変更していない。削除した試験は無い。

### 共通の指示10の grep と最終確認

開始版からの追加行に対する同じ grep は0行（grep の終了1）だった。従来の B_WORK から全体も再確認し、15行だった。

```sh
git diff 5577ad96afb2328ecbf4b2d6dbfc19596c2689b3 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

```diff
+        "List.tail" => true,
+        let names = StandardNames::from_resolved(&resolved).unwrap();
+            let binding = resolved.stdlib(name).unwrap();
+            let mut definition = resolved.bindings.get(binding).unwrap().clone();
+            let id = lookup_builtin(decl.name).unwrap();
+                    .unwrap();
+        assert!(builtin_precise_scheme(lookup_builtin("List.append").unwrap(), &names).is_none());
+    let option = resolved.stdlib("Benitoite.Option.Option").unwrap();
+    let some = resolved.stdlib("Benitoite.Option.Some").unwrap();
+    let none = resolved.stdlib("Benitoite.Option.None").unwrap();
+        let binding = resolved.stdlib(&format!("Benitoite.List.{name}")).unwrap();
+        let target = resolved.stdlib(name).unwrap();
+        let other = resolved.stdlib(other_name).unwrap();
+        let wrong = resolved.bindings.get(other).unwrap().kind;
+        let mut definition = resolved.bindings.get(target).unwrap().clone();
```

試験の外の `"List.tail" => true` は、従来どおり署名の行を選ぶ印であり、事実や義務の真偽を返すものではない。他の14行は試験内の unwrap である。続き2では該当行を増やしていない。新しい確認のループは、具体化前の型で既に証明できた反射・forget の部分問題を積み重ねから取り出すものであり、元の篩の義務を落とす処理ではない。unsupported な形は false とし、型が未確定なまま判定へ進めない。

`git diff --check` は出力なし、終了0。work は取りまとめが担当する。Lean のビルド、長い形式化の全比較、性能測定、git の書き込み操作は行っていない。RV-R40.A.md 自体はこの作業木に無いため、所見1の写しと再現入力に従って処置した。

続き2の実装と指定の局所の再検査は終了した。群 X の対応、在庫の対応、行18の R40-L.11c (4) の確認、取りまとめによる work と受け入れは、従来の分担と取り込みの条件を維持する。

---

以下は続き1までの記録であり、型が未確定な義務を扱う現在の範囲は、上の「続き2」の説明を正とする。

# R40.02b 再開: 空リストの tail と map の退行の修正

2026-11-19。取りまとめからの追加指示1〜3に対応した。B_WORK は引き続き `5577ad96afb2328ecbf4b2d6dbfc19596c2689b3`、作業場所は `<repo>` である。以下を現在の結果とし、その後に再開前の記録を保存する。

`bytecode::codegen::tests::rewritten_eval_programs_keep_outputs` の退行を型検査側で修正した。新しい最小例の試験と既存の期待出力を使う同試験は、ともに成功した。局所の build・clippy・fmt を再実行し、交換の全件は群 X の担当とされた `export_interval_manifest` だけが失敗した。最後の lib 全件では sandbox の既知の HTTP 6件だけが失敗した。交換の期待値や既存の実行結果の期待は変更していない。

## 再開で変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/context.rs` | 型引数が未確定でも、頂上の篩から構造で同じ基への forget と確定する義務は、出力と同じ具体化を使って通常の判定へ渡す。追加指示1の許可による変更 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 未注釈の最小例、注釈付きの対照、長さの義務を満たさない拒否例を、一つの退行試験の行にした |
| この `results.md` | 原因、Lean との対応、修正前後の出力、再検査、群 X への経路を追加 |

基準からの Rust の差分は、本番151行増、試験288行増（合計439行増）である。再開の本番の修正は16行追加・2行削除（差し引き14行増）、試験は21行増である。前回から変更した表と宣言の接続もそのまま含む。git の書き込み操作は行っていない。

## 原因と修正の範囲

原因は、通常の型推論の後でも残る要素型の推論変数を、篩の義務の入口が無条件に内部エラーにしていたことである。最小例で、義務を作った後の zonk 済みの型を一時的に診断へ出し、次の形を確認した。一時的な診断の変更は取り除いた。

```text
from = Option[List[?3]]{result | tailPredicate(result, ArgSlot(tailCall, 0))}
to   = Option[List[?3]]
reason = CallArg { index: 1 }
```

`?3` は from/to で同じ推論変数である。`List.tail` の結果を `Option.map` の第1引数 `o` へ渡す位置で、頂上の篩を基へ忘れるだけの義務だった。`Solver::finalize_zonked` は、出力へ型と型引数を写すときには、最後まで制約されなかった値の型変数を既存の規則で Unit としていた。一方、`finish_refine_obligations` はその具体化前の型に変数があるだけで、`refine obligation has an unresolved type` としていた。

修正は、一般の未確定型を受け入れるものではない。zonk 後に次の全てを満たす義務に限って、内部エラーの分岐を通らず、既存の `finalize` と通常の文脈の構築・義務の分解・判定へ進める。

- 値の項を使った篩の導入の義務ではない（`value` が None）。
- from は頂上に篩を持ち、その基が to と構造で同じである。
- to のどこにも篩が無い。
- to の外形は決定済みの型構成子である。外形そのものが推論変数、型構成子の適用、関数型などのときには使わない。

行き先の篩、型の内側の篩、異なる基どうしの包含を、Unit への具体化で真とする処理は加えていない。義務を `continue` で落とす処理、述語を True へ置き換える処理、判定結果を成功へ置き換える処理も加えていない。`RefineOutcome` の作成と通常の判定の経路を保つ。

## Lean の実入口と同じ受理になる根拠

核の型付けだけでなく、実入口が使う署名と具体化・部分型の検査を読んだ。

1. `L/StandardModelSignatures.lean` の p260/p267 の `Primitive.provider` は `source0 = StandardHeadTail.builtins`、`Primitive.signature` はその `headSignature` / `tailSignature` を読む。二つの署名は `TypeCtx.valueParam` を一つだけ持ち、head は `List[tvar 0] → Option[tvar 0]{…}`、tail は `List[tvar 0] → Option[List[tvar 0]]{…}`。許容条件も型引数が1件であることで、要素型を Integer 等に限定する制約は無い。
2. `S/CheckArguments.lean` の `head` の `.primName` の腕は、その署名について `CheckAdmissible.primitiveAdmissibleCheck` と `CheckFormation.signatureInstance` を通し、`CheckFormation.instTel` で依存列を具体化する。`primitiveAdmissibleCheck` は型引数の個数・スコープ・エフェクトの行などを確かめる。`signatureInstance` は型引数の形成と kind、具体化後の依存列の形成を確かめる。`instTel` は `Tel.rawBind (typeEnvAt 0 ts es)` による置換である。Lean の型引数は未解決の推論変数ではなく、この段階で選ばれた Ty の列である。
3. 最小例の未制約な要素型に、Rust の出力と同じ `.base .unit` を選ぶと、tail の具体化は `List[Unit] → Option[List[Unit]]{tailPredicate}` となる。Unit は値の kind を持つ閉じた通常の型であり、上記の1件の型引数として形成できる。注釈付きの対照では `.base .integer` を選ぶ。head/tail の述語が観測するのは Option の構成子、xs の List の長さ、tail の Some の List の欄の長さだけである。List の要素型を Unit に具体化しても、これらの sort と述語は変わらない。要素の値や要素型の sort を仮の整数などとして観測する処理は無い。
4. `S/CheckInferCertificates.lean` の `leFuel` は、`.refined x p` から篩の無い基 x への流れに `.trans (.forget x p) (.refl x)` を作る。`S/CheckSubtyping.lean` の `LeCertificate.check` は `.forget` を検査して認め、`L/Le.lean` の `Ty.LeQ.forget` に接続する。この規則は任意の x と p について成り立ち、要素型が何であるかにも、p が真と評価できるかにも依らない。今回の事前の構造の比較が、具体化より前にこの形を確定している。一般の篩の導入や、異なる要素型の包含の証明に既定化を使うものではない。
5. 実入口の `S/CheckAccept.lean` の `checkProgramAccepted` は型付けと `acceptProgram` をともに要求する。今回、依存列、型引数の形成・許容条件、呼び出しの検査、必須の範囲の判定には手を加えていない。未制約な要素型の具体化と上記の forget は、その型付けの検査の経路でも認める形であり、この修正によって Lean に無い契約や追加の受理規則を作っていない。

これは定義の読み取りに基づく対応の説明である。依頼で禁止された Lean のビルドや、同一入力による新しい `#guard` の実行を行ったという意味ではない。前回から残る行18の R40-L.11c (4) の実入口での確認は、取りまとめへの申し送りのままである。

## 退行試験と修正前後

追加した完全名は次のとおりである。

```text
typeck::tests::refinement::precise_builtin_empty_tail_through_map_preserves_inference
```

二つの受理行は、次のコードの setup と argument を変えたものである。

```benitoite
function main() -> Unit
  bind _ <- Option.map(o: List.tail(xs: []), f: lambda(value) return List.length(xs: value) end lambda)
  ()
end function
```

| 行 | setup | argument | 期待 |
|---|---|---|---|
| 要素型を推論 | 無し | `[]` | 診断0件 |
| 要素型を注釈 | `bind xs: List[Integer] <- []` | `xs` | 診断0件 |
| 拒否の行 | `need(xs: List[Integer]{v | 0 < List.length(v)})` を宣言し、map の callback で `need(xs: value)` を呼ぶ | `[]` | E0474 が1件。callback が受け取る任意の列に正の長さは保証されない |

修正前は同じ完全名で、最初の受理行が既知の内部エラーによって失敗した。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::precise_builtin_empty_tail_through_map_preserves_inference
inferred element:
"refine obligation has an unresolved type"
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2125 filtered out; finished in 0.09s
```

修正後の完全名の結果は次節に示す。build 後の実 CLI の `target/debug/benitoite check <上記の入力を保存したファイル>` も、未注釈・注釈付きの両方で出力なし、終了0だった。

## 完全名と対象検査の再確認

存在の確認を成功の確認とは別に行った。

```text
cargo test -p benitoite --lib -- --list
2126 tests, 0 benchmarks
cargo test -p benitoite --test desugar_export -- --list
60 tests, 0 benchmarks
```

以下の完全名12件は、上のリストで存在を確かめ、各コマンドを個別に実行した。

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::precise_builtin_empty_tail_through_map_preserves_inference
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2125 filtered out; finished in 1.10s
```

```text
cargo test -p benitoite --lib -- --exact bytecode::codegen::tests::rewritten_eval_programs_keep_outputs
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2125 filtered out; finished in 12.12s
```

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::precise_builtin_schemes_match_lean
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2125 filtered out; finished in 0.10s
```

```text
cargo test -p benitoite --lib -- --exact builtins::table::tests::precise_scheme_bases_match_declarations
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2125 filtered out; finished in 0.08s
```

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::user_option_testers_in_refinements_remain_rejected
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2125 filtered out; finished in 0.15s
```

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::precise_builtin_non_value_argument_facts_match_lean
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2125 filtered out; finished in 0.19s
```

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::precise_builtin_inconsistent_declarations_are_internal_errors
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2125 filtered out; finished in 0.14s
```

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::precise_builtin_constructor_facts_are_used
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2125 filtered out; finished in 0.47s
```

```text
cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2125 filtered out; finished in 0.36s
```

```text
cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2125 filtered out; finished in 0.45s
```

```text
cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2125 filtered out; finished in 0.08s
```

```text
cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2125 filtered out; finished in 0.16s
```

```text
cargo test -p benitoite --lib -- typeck::tests::refinement builtins::table
test result: ok. 127 passed; 0 failed; 0 ignored; 0 measured; 1999 filtered out; finished in 17.92s
```

既存の `rewritten_eval_programs_keep_outputs` は元の stdout をそのまま比較して成功しており、追加指示1(a)を確認した。

## 局所の検査の再実行


```text
cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 16.99s
終了0
```

```text
cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.49s
終了0
```

```text
cargo fmt --all -- --check
（出力なし）
終了0
```

```text
cargo test -p benitoite --test desugar_export
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.22s
test result: FAILED. 58 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 36.77s
終了101
```

```text
cargo test -p benitoite --lib
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.09s
test result: FAILED. 2087 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 171.39s
終了101
```

交換の失敗は `export_interval_manifest` だけで、前回と同じ期待16件に対する実測17件である。この単位では変更しない。lib の失敗は、次の sandbox の既知の6件だけである。前回失敗した `rewritten_eval_programs_keep_outputs` は全件の中でも成功した。

```text
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
```

## 群 X への具体的な申し送り

`export_interval_manifest` は `tests/desugar_export/interval.rs` で `testdata/packages/json-wasm-same` を入力にする。同入力の `main.bnt` は dependency WasmJson の path `../libraries.files/wasm-json` を宣言し、`WasmJson.Codec` を import する。依存の `crates/benitoite/testdata/packages/libraries.files/wasm-json/Nodes.bnt` の定義 `WasmJson.Nodes.flattenFrom` に、次の呼び出しがある。

- 39行: `List.head(work)` の結果を match する。
- 42行: `Option.unwrapOr(o: List.tail(work), fallback: [])` から rest を束縛する。

head/tail の精密な型がこの定義の式の型・呼び出しの型引数に現れ、`tests/desugar_export/exchange.rs` の `Surface::ty` で、943行の依存する関数の型と961行の篩型を版の外にする分岐へ届く。`interval/manifest.rs:332` が篩型を `outsideRefinement` に、333行が依存する関数の型を `outsideDependentFunction` に写す。修正後の再実行の summary でも、次の除外を確認した。

```json
{
  "definition": "WasmJson.Nodes.flattenFrom",
  "bodies": [
    "WasmJson.Nodes.flattenFrom",
    "WasmJson.Nodes.flattenFrom%body:70:0",
    "WasmJson.Nodes.flattenFrom%body:95:0"
  ],
  "reasons": ["outsideDependentFunction", "outsideRefinement"]
}
```

R40.35a〜.35c の対応後に、実際の標準ソースとこの依存入力で `cargo test -p benitoite --test desugar_export -- --exact export_interval_manifest`、続いて同ターゲットの全件を確認する経路である。期待件数を17へ変える対応は行っていない。この単位の取り込みが群 X の後である条件は維持する。

## 追加した退行試験の test-audit

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 空リストの要素型が未注釈でも、tail の結果を Option.map へ渡す有効なプログラムを内部エラーにせず検査する。注釈付きの対照も受理し、callback の未証明の長さの条件は E0474 で拒否する。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 要素型まで未確定であることを理由に忘却の義務を内部エラーにする変更、型引数の既定化で行き先の長さの義務まで捨てる変更で失敗する。修正前に実際の内部エラーで失敗を確認した。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存のコード生成の試験もこの退行を検出したが、複数の入力の実行結果の契約を守るものである。新しい一つの試験は、型検査の公開入口で、未注釈・注釈付き・篩の拒否の三行を対応させ、篩の検査を落として終了0にする誤修正も検出する。コード生成や実行の新しい試験は増やさず、既存の試験は元の期待のまま維持した。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。本物の読み込み・名前解決・型検査の入口を使い、診断の有無と E0474 を比較する。本番の公開 API やテスト用のフラグは増やしていない。

新しい一つの試験は短い入力だけで、単独の実行は数秒以内である。深い入れ子や長いリストは加えていない。既存のコード生成の試験を含め、新たに ignore にした試験は無い。

## grep と最終状態

共通の指示10の B_WORK からの grep を再実行し、該当は引き続き15行だった。全行を以下に写す。

```sh
git diff 5577ad96afb2328ecbf4b2d6dbfc19596c2689b3 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

```diff
+        "List.tail" => true,
+        let names = StandardNames::from_resolved(&resolved).unwrap();
+            let binding = resolved.stdlib(name).unwrap();
+            let mut definition = resolved.bindings.get(binding).unwrap().clone();
+            let id = lookup_builtin(decl.name).unwrap();
+                    .unwrap();
+        assert!(builtin_precise_scheme(lookup_builtin("List.append").unwrap(), &names).is_none());
+    let option = resolved.stdlib("Benitoite.Option.Option").unwrap();
+    let some = resolved.stdlib("Benitoite.Option.Some").unwrap();
+    let none = resolved.stdlib("Benitoite.Option.None").unwrap();
+        let binding = resolved.stdlib(&format!("Benitoite.List.{name}")).unwrap();
+        let target = resolved.stdlib(name).unwrap();
+        let other = resolved.stdlib(other_name).unwrap();
+        let wrong = resolved.bindings.get(other).unwrap().kind;
+        let mut definition = resolved.bindings.get(target).unwrap().clone();
```

試験の外は `"List.tail" => true` の署名を選ぶ1行だけで、事実・義務・判定を落とさない。他の14行は試験内の unwrap であり、準備の欠落を試験の失敗とする。今回の修正はこの grep に該当する行を増やしていない。忘却を認める事前条件については上の Lean の対応に根拠を記した。

`git diff --check` は出力なし、終了0。設計者が許可した追加の typeck の変更以外に範囲は広げていない。work は取りまとめの担当のままで、Lean のビルド・長い形式化の検査・性能測定・git の書き込み操作は行っていない。今回指示された退行の修正と再検査は終えた。群 X と在庫の対応の後に取り込む条件、行18の Lean の実入口での確認は、引き続き取りまとめへ渡す。

---

以下は再開前の実装・停止の記録である。未達2の記述は、上記の再開で解消した。

# R40.02b の初回実装の記録（再開前）

2026-11-19。B_WORK は `5577ad96afb2328ecbf4b2d6dbfc19596c2689b3`、ブランチは `m014/r40.02b`。作業場所は `<repo>`、`src/` は `crates/benitoite/src/`、`L/` は `formal/Benitoite/Release/Refinement/`、`S/` は `L/Surface/` を指す。

表と型検査への接続は実装したが、単位全体は未完了であり、この状態では取り込まない。指定の完全名10件と局所の build・clippy・fmt は成功した。一方、既存の交換試験1件と lib の既存試験1件が失敗した。受理の規則、既存の試験の期待、交換の書き出しをこの単位の判断で変更せず、再現と原因の位置を記録して止めた。lib の HTTP 6件は、これらと区別して「sandbox の既知の失敗」とする。

## 基準と変更したファイル

開始時のコマンドと出力は次のとおりである。

```text
git log -1 --format='%H %D'
5577ad96afb2328ecbf4b2d6dbfc19596c2689b3 HEAD -> m014/r40.02b, m014/r40.05a
git diff --stat
（出力なし）
```

`private/AGENTS.md` は無かった。git の書き込み操作、Lean の変更とビルド、長い形式化の検査は行っていない。設計者の判断 J-R40-1〜11 に関わる規則の変更も行っていない。

| ファイル | 変更と理由 |
|---|---|
| `src/builtins/table.rs` | 指定された `StandardNames` と `from_resolved`、`builtin_precise_scheme` を追加。表は head・tail の二行に限る。実際の .bnt 宣言との照合の試験を追加した |
| `src/typeck/decls.rs` | 標準の組込みの宣言の scheme を作る一経路に照合を接続。不一致と標準名の欠落を内部エラーにする。補助関数は `#[inline(never)]` とした |
| `src/typeck/tests/refinement.rs` | Lean の署名の構造、利用者の判定の拒否（逆変の位置を含む）、行18、構成子の枝で使う事実と過剰な主張の拒否、宣言の不整合の試験を追加した |
| `r40/r40.02/results.md` | 本記録。既存の前回停止記録を末尾に保存した |

触るファイルの外の修正は無い。本番のコードは137行増、試験は267行増（計404行増、削除0行）。既存の試験の削除・期待値の変更・ignore の追加は無い。`.bnt`、生成の Skill、文書の例と件数表は変更していないため、`gen_skill` と `stdlib_doc_examples` は実行していない。

依頼の写しと units.md の共通の指示・R40.02、signatures.md 第3.2節に実装方針の食い違いは無かった。ただし、依頼で新規とされた結果のパスには前回停止の記録があったため、その記録を残して今回の記録を先頭へ加えた。detail.md 第7.2節の到達候補の表には、後述の依存ライブラリ経由の経路が含まれていなかった。

## scheme の作成経路

```sh
git grep -n 'builtin_scheme\|decl_types' -- crates/benitoite/src/typeck
```

開始時の出力は81行。`builtin_scheme` の直接の呼び出しは無く、`.bnt` の `Item::Fn`（`BindingKind::BuiltinFn` を含む）から scheme を作るのは次の一か所だった。

```text
crates/benitoite/src/typeck/decls.rs:3458:                    let s = d.signature_with_file(
crates/benitoite/src/typeck/decls.rs:3464:                    d.out.decl_types.insert(binding, s);
```

後者は指定の grep の出力、前者は前後の読み取りで確認した行である。構成子・判定・record の欄・const・effect 操作・trait の署名を入れる箇所、範囲署名の後処理、既存の型の読み取り、試験用の挿入とは分けて数えた。本番の組込みの関数宣言から作る経路は1件である。

`signature_with_file` の後、`decl_types.insert` の前で `precise_builtin_signature` を呼ぶ。解決済みの種類が `BuiltinFn` で head または tail のときに限り、標準名を必須として表を引く。表の scheme の引数と結果の篩を外し、scheme 全体をソースの宣言と構造で比べる。エフェクト・型パラメータ・名前などの違いも不一致となる。不一致時は無効な宣言として印を付け、内部エラーを出す。通常の scheme を返しても診断を伴うため、成功として黙って受理する経路にはならない。

## P1 の読み取りと行18

`StandardModelSignatures.lean` の `Primitive.provider` の p260・p267 は `source0`、`Primitive.signature` の同じ二行は `source0.sig` の `List.head`・`List.tail` を読む。`source0 = StandardHeadTail.builtins` であり、`StandardHeadTailBodies.lean` の `builtins.sig` は `headSignature`・`tailSignature` を返す。`StandardHeadTailContracts.lean` の次の定義を期待として読んだ。

```text
someField = ⟨"Option", "Option.Some", 0, .list⟩
headPredicate(result, xs) = ¬constructorIs(result, None) ∨ length(xs) = 0
tailPredicate(result, xs) = headPredicate(result, xs) ∧
  (¬constructorIs(result, Some) ∨ length(field(someField, result)) = length(xs) + (-1))
```

Rust の結果の束縛は `Bound(0)`、引数 xs は `Bound(1)`。Option の型と構成子は `ResolveOutput::stdlib` の束縛を使う。表層で利用者に新しい判定や射影の綴りは開けていない。

行18の処理系側は `precise_builtin_non_value_argument_facts_match_lean` で確認した。値でない引数の実際の入力は次のとおりで、局所の変数を挟む行との差を表に示す。

```benitoite
function identity(xs: List[Integer]) -> List[Integer]{v | List.length(v) = List.length(xs)}
  return xs
end function
function empty(xs: List[Integer]{v | List.length(v) = 0}) -> Unit
  ()
end function
function f(xs: List[Integer]) -> Unit
  bind o <- List.head(xs: identity(xs: xs))
  match o with
    case Option.None -> empty(xs: xs)
    case Option.Some(_) -> ()
  end match
end function
```

| 行 | setup | argument | 期待と実測 |
|---|---|---|---|
| 値でない引数 | 無し | `identity(xs: xs)` | E0474 が1件で拒否 |
| 局所の変数を挟む | `bind ys <- identity(xs: xs)` | `ys` | 診断0件で受理 |

期待は `S/CheckInfer.lean` の `closeCallResult`・`dropBound`・`outerType` と、`S/CheckOuterValues.lean` の `Slot.retainable`・`slots` から作った。値の項の無いスロットを読む層は残らず、局所の List の項なら長さの関係へ置き換えられる。処理系だけが受理する反例は、この二行では出なかった。

ただし、同じ入力を使う R40-L.11c (4) の `#guard` の実行と実入口 `checkProgramAccepted` との照合は未実施である。この単位では Lean の新しい例やビルドを行わず、上記の Rust の入力を Lean 担当へ渡す。行18の完了を Lean の実入口で実測済みとはしない。

## 完了条件の存在と成功を分けた確認

存在の確認は次のコマンドで行った。以下の10完全名は全て lib のリストに `: test` として現れた。

```text
cargo test -p benitoite --lib -- --list
2125 tests, 0 benchmarks
cargo test -p benitoite --test desugar_export -- --list
60 tests, 0 benchmarks
```

成功の確認は各完全名を別々に実行した。以下は実行したコマンドと、その実行の出力の行である。

```text
typeck::tests::refinement::precise_builtin_schemes_match_lean: test
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::precise_builtin_schemes_match_lean
test typeck::tests::refinement::precise_builtin_schemes_match_lean ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2124 filtered out; finished in 0.07s
```

```text
builtins::table::tests::precise_scheme_bases_match_declarations: test
cargo test -p benitoite --lib -- --exact builtins::table::tests::precise_scheme_bases_match_declarations
test builtins::table::tests::precise_scheme_bases_match_declarations ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2124 filtered out; finished in 0.06s
```

```text
typeck::tests::refinement::user_option_testers_in_refinements_remain_rejected: test
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::user_option_testers_in_refinements_remain_rejected
test typeck::tests::refinement::user_option_testers_in_refinements_remain_rejected ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2124 filtered out; finished in 0.13s
```

```text
typeck::tests::refinement::precise_builtin_non_value_argument_facts_match_lean: test
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::precise_builtin_non_value_argument_facts_match_lean
test typeck::tests::refinement::precise_builtin_non_value_argument_facts_match_lean ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2124 filtered out; finished in 0.14s
```

```text
typeck::tests::refinement::precise_builtin_inconsistent_declarations_are_internal_errors: test
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::precise_builtin_inconsistent_declarations_are_internal_errors
test typeck::tests::refinement::precise_builtin_inconsistent_declarations_are_internal_errors ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2124 filtered out; finished in 0.14s
```

```text
typeck::tests::refinement::precise_builtin_constructor_facts_are_used: test
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::precise_builtin_constructor_facts_are_used
test typeck::tests::refinement::precise_builtin_constructor_facts_are_used ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2124 filtered out; finished in 0.28s
```

```text
typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics: test
cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics
test typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2124 filtered out; finished in 0.30s
```

```text
ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names: test
cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names
test ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2124 filtered out; finished in 0.35s
```

```text
resolve::tests::all_stdlib_sources_resolve: test
cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve
test resolve::tests::all_stdlib_sources_resolve ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2124 filtered out; finished in 0.06s
```

```text
pipeline::tests::cli_entry_checks_reachable_standard_bodies_only: test
cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only
test pipeline::tests::cli_entry_checks_reachable_standard_bodies_only ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2124 filtered out; finished in 0.09s
```

構造の試験は二行の scheme 全体を独立した Lean の期待と比べる。基の照合の試験は本物の `.bnt` を読み、解決済みの二つの束縛だけを通常の Fn にして、表の採用前の scheme を型検査の公開入口で得る。表の返した型同士の比較にはしない。全表で精密な行が二件だけであること、append と不正な番号には行が無いことも確かめる。

途中の指定の検査は、追加後の最終版で次の結果だった。

```text
cargo test -p benitoite --lib -- typeck::tests::refinement builtins::table
test result: ok. 126 passed; 0 failed; 0 ignored; 0 measured; 1999 filtered out; finished in 5.32s
```

最初の試行では、`resolve_files` の第3要素を診断と取り違え、`IdGen` に `is_empty` が無いという Rust のコンパイルエラーを修正した。対象の試験は追加の前後で段階的に実行し、途中の124件、最終の126件が成功した。全件確認は、下の lib を一度だけ実行した。

## 未達1: 既存の交換の書き出し

共通の指示14に従い、標準の表に精密な型を置いた実際の作業木で全件を実行した。

```text
cargo test -p benitoite --test desugar_export
test export_interval_manifest ... FAILED
test result: FAILED. 58 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 14.54s
```

`export_interval_manifest: test` は上記の統合ターゲットのリストに存在する。単独でも実行した。

```text
cargo test -p benitoite --test desugar_export -- --exact export_interval_manifest
assertion `left == right` failed
  left: 17
 right: 16
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 59 filtered out; finished in 20.62s
```

失敗箇所は `tests/desugar_export/interval.rs:119`。`excludedDefinitions` の合計の固定値が16、実測が17になった。生成した summary の `testdata/packages/json-wasm-same` に、次の除外が含まれる。

```json
{
  "bodies": [
    "WasmJson.Nodes.flattenFrom",
    "WasmJson.Nodes.flattenFrom%body:70:0",
    "WasmJson.Nodes.flattenFrom%body:95:0"
  ],
  "definition": "WasmJson.Nodes.flattenFrom",
  "reasons": ["outsideDependentFunction", "outsideRefinement"]
}
```

この入力は `testdata/packages/libraries.files/wasm-json/Nodes.bnt:38` の `flattenFrom` に届く。同関数は39行で `List.head(work)`、42行で `Option.unwrapOr(o: List.tail(work), fallback: [])` を呼ぶ。交換側の `exchange.rs:943`・961 が依存する関数の型と篩型を版の外として返し、`interval/manifest.rs:332`・333 が上記の理由へ写す。

件数を17へ変えれば試験の除外を増やすことになるため、追随の件数修正としては扱わなかった。detail.md 第7.2節では head・tail の通常入力候補を0としていたが、この依存ライブラリ経由の入力が当たる。R40.35a〜.35c の実際の標準を使う検査に、この完全名と経路を加える必要がある。この試験の期待と交換の実装は変更していない。

## 局所の検査と最後の lib 全件

```text
cargo build -p benitoite --all-targets
Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.74s
cargo clippy -p benitoite --all-targets -- -D warnings
Finished `dev` profile [unoptimized + debuginfo] target(s) in 12.60s
cargo fmt --all -- --check
（出力なし、終了0）
```

clippy の最初の試行は、追加した試験の `BindingKind` が Copy であるのに `.clone()` したことを `clone_on_copy` で断った。不要な clone を外した後、build・clippy・fmt を再確認し、上記の成功を得た。該当の完全名の試験も再実行し、1件の成功を確認した。途中で `cargo fmt --all` も実行した。

局所の検査の最後に lib 全件を一度実行した。

```text
cargo test -p benitoite --lib
running 2125 tests
test result: FAILED. 2085 passed; 7 failed; 33 ignored; 0 measured; 0 filtered out; finished in 100.04s
```

失敗7件のうち、sandbox の既知の失敗は次の6件である。いずれもソケット操作の `Operation not permitted` である。

```text
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
```

これらとは別に、次の1件が失敗した。

```text
bytecode::codegen::tests::rewritten_eval_programs_keep_outputs
refine obligation has an unresolved type
```

## 未達2: 型が未確定の空リストを tail と map へ渡す既存入力

上記の lib の失敗は完全名でも再現した。

```text
cargo test -p benitoite --lib -- --exact bytecode::codegen::tests::rewritten_eval_programs_keep_outputs
test bytecode::codegen::tests::rewritten_eval_programs_keep_outputs ... FAILED
"the error occurred in the check stage"
"refine obligation has an unresolved type"
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2124 filtered out; finished in 1.69s
```

この試験は `testdata/eval/f15_*.bnt` の実行結果を比較し、`f15_list_functions.bnt` が head・tail を使う。さらに、build 後の実 CLI で次の最小入力を `target/debug/benitoite check <入力>.bnt` として確認した。

```benitoite
function main() -> Unit
  bind _ <- Option.map(o: List.tail(xs: []), f: lambda(value) return List.length(xs: value) end lambda)
  ()
end function
```

```text
終了3
internal error: internal compiler error
   = note: benitoite 0.0.13
   = note: the error occurred in the check stage
   = note: refine obligation has an unresolved type
```

`bind _ <- List.head(xs: [])` 単体と `bind _ <- List.tail(xs: [])` 単体は終了0だった。また、次のように空リストの要素型を先に決める形は終了0だった。

```benitoite
function main() -> Unit
  bind xs: List[Integer] <- []
  bind _ <- Option.map(o: List.tail(xs: xs), f: lambda(value) return List.length(xs: value) end lambda)
  ()
end function
```

型注釈を式へ直接書く試行と、`List.tail[Integer]` と書く試行は E0201 となり、この言語の有効な対照入力にはならなかった。上記の bind の型注釈で対照を確認した。

報告箇所は `src/typeck/context.rs:2921`〜2927 の、篩の義務の from/to に未確定の型がある場合の内部エラーである。ここで未確定の型を黙って既定型へ落とす、義務を省く、表の篩を外す、といった修正は行っていない。`context.rs` 等の義務の確定の処理を直すには、許可された一ファイルの外で型検査の受理・診断を変える必要があるため、単位の範囲外として返す。既存の f15 入力を型注釈付きへ変えて試験を通すこともしなかった。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 署名の構造の試験は Lean の head/tail の独立した契約と型検査の出力の一致を守る。表の基の試験は実際の `.bnt` と表の一致を守る。利用者の拒否と行18、構成子の枝の試験は型検査の診断・受理を守る。不整合の試験は通常の型への黙った後戻りを防ぐ内部エラーの契約を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** head/tail の取り違え、結果と引数の添字の逆転、Some の欄の所有者・位置・sort の誤り、長さの増減の誤り、表を型検査が使わない変更、標準名の欠落や基の不一致を黙って無視する変更、利用者への isNone の拡張、値でない引数の事実の持ち出しで失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の tester の試験は利用者が宣言する data の判定を扱い、表の精密な署名と実際の標準の束縛の対応は扱わない。既存の依存する結果型の試験は、head/tail の構成子の含意と Some の欄を使わない。構造・基の一致・型検査での使用をそれぞれの出力の境界で分け、各試験内の head/tail・受理/拒否・欠落する名前を表の行にした。今回の新しい契約の試験であり、不具合を修正した退行試験としては数えない。全 lib で見つけた既存の失敗を、新しい成功の試験で置き換えてはいない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。計画で指定された公開の表と既存の名前解決・型検査の入口を使う。基の照合と不整合の試験では、既存の公開された解決結果を境界の入力として用い、本番用のフラグや注入の関数は足していない。

新しい試験は全て単独で1秒未満だった。深い構造と長いリストを追加しておらず、10秒を超える新しい試験は無い。gc-stress のサイズ変更や ignore の追加は不要で、gc-stress の別構成は実行していない。

## 共通の指示10の grep

実行したコマンドは次のとおりである（B_WORK を具体化）。該当は15行だった。

```sh
git diff 5577ad96afb2328ecbf4b2d6dbfc19596c2689b3 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

```diff
+        "List.tail" => true,
+        let names = StandardNames::from_resolved(&resolved).unwrap();
+            let binding = resolved.stdlib(name).unwrap();
+            let mut definition = resolved.bindings.get(binding).unwrap().clone();
+            let id = lookup_builtin(decl.name).unwrap();
+                    .unwrap();
+        assert!(builtin_precise_scheme(lookup_builtin("List.append").unwrap(), &names).is_none());
+    let option = resolved.stdlib("Benitoite.Option.Option").unwrap();
+    let some = resolved.stdlib("Benitoite.Option.Some").unwrap();
+    let none = resolved.stdlib("Benitoite.Option.None").unwrap();
+        let binding = resolved.stdlib(&format!("Benitoite.List.{name}")).unwrap();
+        let target = resolved.stdlib(name).unwrap();
+        let other = resolved.stdlib(other_name).unwrap();
+        let wrong = resolved.bindings.get(other).unwrap().kind;
+        let mut definition = resolved.bindings.get(target).unwrap().clone();
```

試験の外は `"List.tail" => true` の1行だけである。これは二行のうちどちらの署名を組むかを選ぶ印であり、評価の成功、事実、義務の真偽ではない。事実も義務も落とさず、tail の述語を作る分岐を選ぶ。他の14行は試験のモジュール内の unwrap であり、準備の欠落を試験の失敗にする。新しい `unwrap_or`・`filter_map`・`continue` や数値の `as` は無い。

## 計画からのずれと申し送り

- **未達**: 交換全件の `export_interval_manifest`。依存ライブラリから到達する `WasmJson.Nodes.flattenFrom` が新たに版の外になった。R40.35a〜.35c の実装と、この実際の入力での再実行が必要である。依存として名指しされている R40.06b の在庫の対応も、取り込みの条件のままである。
- **未達**: lib 全件の `bytecode::codegen::tests::rewritten_eval_programs_keep_outputs`。上記の型が未確定の空リストと tail/map の最小例を、義務の確定の担当へ渡す。この単位の担当範囲では受理・診断を変えず、修正していない。
- **未実施**: 行18と同じ入力を使う R40-L.11c (4) の `#guard` と、復号から Lean の実入口までの受理・拒否の実行確認。Rust の二行は成功したが、この条件まで済みとはしない。
- **分担どおり未実施**: checks.md 第2節の work は取りまとめが実行する。Lean のビルド、長い形式化の全比較、release/change/stage、性能測定、push は実行していない。
- **既知の失敗**: HTTP の6件だけを sandbox の既知の失敗として扱う。golden の network の10入力は今回実行していない。
- **最終確認**: `git diff --check` は出力なし、終了0。署名とフィールドの追加は signatures.md 第3.2節どおりである。標準の宣言・利用者の規則・既存の試験の期待を変える追加対応には進んでいない。

この単位の受け入れは、上記の未達と未実施を解消し、取りまとめが work と完全名を再確認するまで保留とする。見込みを超える検査や20分を超えるコマンドは無かった。

---

以下は、同じパスに存在した前回の停止記録である。基準と状態は今回と異なる。

# R40.02 の読みの結果と停止の記録

Some の欄の射影に使う既存の綴りが無いため、units.md の「標準のソースの中にも綴りが無ければ止める」に従い、本体と試験を変更せずに停止した。`BindingKind::Field` の生成は record の欄だけにあり、data の `Option.Some` の欄には無い。新しい綴りの決定や名前解決の拡張は、この単位の範囲では行わない。

2026-11-18。作業場所を `<repo>`、`src/` を `crates/benitoite/src/`、`L/` を `formal/Benitoite/Release/Refinement/`、`S/` を `L/Surface/` と書く。

## 基準と変更の範囲

B_WORK は `535e821d290f53099f9d789b2cdd556d4f535e34`。開始時の `git log -1 --format='%H %s'` の出力は次のとおりであった。

```text
535e821d290f53099f9d789b2cdd556d4f535e34 R40.01: record that Lean's checkInteger result carries no refinement
```

開始時の `git diff --stat` は出力なしであった。`private/AGENTS.md` は存在しなかった。git の書き込み操作は行っていない。

変更したファイルはこの `results.md` だけである。本番のコードと試験の行数の増減は、ともに0行である。標準のソース、生成の Skill、Lean は変更していない。Lean のビルド、長い検査、形式化の全比較は行っていない。

依頼文の写しと units.md の共通の指示・R40.02 の節、signatures.md 第3.2節の間に、この停止判定を変える食い違いは無かった。問題は、計画が前提にした data の欄の射影が現状の名前解決に無いことである。

## TermNames の実装の件数

`git grep -n 'impl.*TermNames' -- crates/benitoite/src/typeck` は2行（終了0）であった。

```text
crates/benitoite/src/typeck/decls.rs:174:impl super::refine_lower::TermNames for TermContext<'_> {
crates/benitoite/src/typeck/tests/refinement.rs:169:impl TermNames for TestNames {
```

本番用の `TermContext` と試験用の `TestNames` の2実装である。停止条件を先に確認したため、`in_standard_source` と `STANDARD_TESTERS` は追加していない。

## Some の欄の射影が無い根拠

`git grep -n 'BindingKind::Field' -- crates/benitoite/src/resolve` の出力は9行（終了0）であった。

```text
crates/benitoite/src/resolve/checks.rs:229:        | BindingKind::Field { .. }
crates/benitoite/src/resolve/collect.rs:603:                        BindingKind::Field { record: id, index },
crates/benitoite/src/resolve/lookup.rs:116:                    | BindingKind::Field { .. }
crates/benitoite/src/resolve/lookup.rs:150:        | BindingKind::Field { .. }
crates/benitoite/src/resolve/lookup.rs:192:        | BindingKind::Field { .. }
crates/benitoite/src/resolve/lookup.rs:478:            BindingKind::Field { record, .. } => record,
crates/benitoite/src/resolve/lookup.rs:1047:                let BindingKind::Field { index, .. } = self.out.bindings.get(*id)?.kind else {
crates/benitoite/src/resolve/tests.rs:2706:    assert!(matches!(binding.kind, BindingKind::Field { index: 0, .. }));
crates/benitoite/src/resolve/tests.rs:2820:    assert!(matches!(binding.kind, BindingKind::Field { index: 0, .. }));
```

`sed -n '490,640p' src/resolve/collect.rs` で生成する側を読んだ。`Item::Data` の分岐は構成子を `BindingKind::Ctor { data, tag }` として登録し、利用者の data に限って `BindingKind::Tester { constructor }` を生成する。構成子の欄の射影は登録しない。603行の `BindingKind::Field` の生成は、直後の `Item::Record` の分岐にある。

`src/typeck/decls.rs:181` の `TermContext::field` も `BindingKind::Field { record, index }` だけを受け、同195行で `constructor: record` とする。`src/typeck/refine_lower.rs:164` 付近の `lower_call` も、その束縛を持つ呼び出しだけを `Term::Field` へ写す。record の射影の経路をそのまま使って Some の欄へ到達することはできない。

`cat src/prelude/stdlib/Option.bnt` では、data の宣言と値を取り出す関数は次の形であった。

```benitoite
public data Option[T]
  Some(T)
  None
end data

public function unwrapOr[T](o: Option[T], fallback: T) -> T
  return match o with
    case Option.Some(x) -> x
    case Option.None -> fallback
  end match
end function
```

`map`・`andThen`・`okOr` も `case Option.Some(x)` で欄を取り出す。`unwrapOr` は None のときに別の値を返す関数であり、Some の欄の射影として置き換える根拠にはならない。

補助として `src/prelude/` の全 `.bnt` を Python で走査した。次の文字列はいずれも0件であった。不存在の判断はこの候補の検索だけでなく、上記の束縛の生成と射影の受け口の読解による。

```text
Option.Some. : 0 件
Some.value : 0 件
Some.field : 0 件
Option.value : 0 件
Option.get : 0 件
field0 : 0 件
```

したがって、この単位で採用できる既存の綴りは確定できない。綴りを新設すると `src/resolve/` など指定外の変更を要するため、実装は進めなかった。

## Lean と P1 の確認

`cat L/StandardHeadTailContracts.lean` で、次の定義を確認した。ファイル名は `StandardHeadTailContracts.lean`、定義の名前空間は `StandardHeadTail` である。

```lean
def someField : FieldRef := ⟨"Option","Option.Some",0,.list⟩
def headPredicate (result xs : Term) : Pred :=
  .or (.not (.constructorIs result "Option.None")) (.eq (length xs) (.integer 0))
def tailPredicate (result xs : Term) : Pred := .and (headPredicate result xs)
  (.or (.not (.constructorIs result "Option.Some"))
    (.eq (length (.field someField result)) (.add (length xs) (.integer (-1)))))
```

`headSignature` の戻り値は `.refined (.data "Option" [.tvar 0]) (headPredicate (.var 0) (.var 1))` である。Lean の `someField` は所有する data・構成子・位置・sort を持つ内部の表現であり、Rust の表層で呼び出す射影の綴りを定めていない。

`L/` で実行する次の検索は、出力0行・終了1であった。

```sh
grep -rn '"Option.isNone"' Surface/
```

`S/CheckAccept.lean:16` の実入口 `checkProgramAccepted` は `checkProgram` の成功後にだけ `acceptProgram` を実行する。`Option.isNone` の表層の写しを利用者へ開く変更は行っていない。受理の範囲を広げる変更も行っていない。この記録は定義の読解と検索の結果であり、新しい入力を Lean で実行した結果ではない。

## 完了条件と検査

停止条件に従ったため、新規試験 `typeck::tests::refinement::standard_testers_map_only_in_standard_sources` は追加していない。次の3項目はいずれも未実施・未達であり、既存試験の成功で代用しない。

| 完了条件 | コマンド | 状態 |
|---|---|---|
| (a) 模擬の `ModuleKind::Stdlib` の `Option.isNone(o)` が `Pred::ConstructorIs` へ写る | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::standard_testers_map_only_in_standard_sources` | 未実施・試験未追加 |
| (b) 利用者の同じ字面が E0469 になる | 同上 | 未実施・試験未追加 |
| (c) 利用者の引数の篩に置いた `not Option.isNone(o)` が E0469 になる | 同上 | 未実施・試験未追加 |

既存の試験と局所の検査は実行した。以下のコマンドは `rtk proxy` 経由で実行し、出力をそのまま確認した。Cargo の各コマンドには実行器で1,200秒の上限を設け、到達したものは無い。標準ソースの4件は変更前の状態の確認であり、新規の写しの成功を示すものではない。

| 対象 | コマンド | 出力の行と結果 |
|---|---|---|
| 既存の refinement 試験 | `cargo test -p benitoite --lib -- typeck::tests::refinement` | `test result: ok. 113 passed; 0 failed; 0 ignored; 0 measured; 2000 filtered out; finished in 5.51s`（終了0） |
| 標準の全本体の型検査 | `cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2112 filtered out; finished in 0.29s`（終了0） |
| 標準の全ソースの脱糖・順序・名前 | `cargo test -p benitoite --lib -- --exact ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2112 filtered out; finished in 0.35s`（終了0） |
| 標準の全ソースの名前解決 | `cargo test -p benitoite --lib -- --exact resolve::tests::all_stdlib_sources_resolve` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2112 filtered out; finished in 0.06s`（終了0） |
| CLI 入口の到達する標準の本体の検査 | `cargo test -p benitoite --lib -- --exact pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2112 filtered out; finished in 0.09s`（終了0） |
| 全ターゲットのビルド | `cargo build -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 20.07s``（終了0） |
| 全ターゲットの clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.57s``（終了0） |
| 整形 | `cargo fmt --all -- --check` | 出力なし・終了0。整形の修正は不要であった |

最後に `cargo test -p benitoite --lib` を一度実行した。終了101、外側の実行時間114.18秒であった。

```text
running 2113 tests
test result: FAILED. 2074 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 114.06s
```

失敗した完全名は次の6件であり、すべて **sandbox の既知の失敗** である。それ以外の失敗は0件であった。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

原因の出力は、最初の4件が前者、最後の2件が後者であった。

```text
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

前の単位の記録 `../r40.06a/results.md` の2,074件成功・既知の失敗6件・ignored 33件と件数は同じである。前の単位の処理系本体も変更されていないため、今回の成功件数の減少は無い。lib 全件の結果を全件成功とは扱わない。

共通の work 検査は取りまとめが行うため未実施である。統合試験、release_stack、stack_probe、gc-stress、Lean のビルドは実行していない。新しい深い入れ子・長いリストの試験は無い。

## test-audit の作成時の関門

試験を追加・変更する前の読みで停止した。予定された試験について四つの問いに答える。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   標準の署名内だけで判定を篩へ写し、利用者では同じ字面を逆変の位置も含めて E0469 で拒否する境界を守る。今回は射影の綴りを確定できず、試験は追加していない。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   判定の関数の所属するモジュールだけを見て利用者の述語も受理する変更、標準側でも写さない変更、写せない述語を `Pred::True` にする変更を捕まえる予定であった。停止条件のため、その退行を実行する新規試験は無い。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   既存の射影の試験は record の欄を、構成子判定の経路は生成された `BindingKind::Tester` を扱う。標準の `Option.isNone` は手書きの通常の関数であり、予定する標準専用の写しは現在存在しない。この新しい境界を一つの受理・拒否の表で検査する計画であったが、未追加である。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   試験専用の公開範囲や本番用フラグは追加しない。計画された `in_standard_source` は本番で標準と利用者を区別するための口である。ただし、今回その口も追加していない。再開後は実際の `ModuleKind` の入力から型検査の境界を確認する必要がある。

削除・弱化した試験は0件。本番のコードの簡素化も行っていない。

## 作業末の grep

指定のコマンドを実行した。

```sh
git diff 535e821d290f53099f9d789b2cdd556d4f535e34 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、grep の終了状態1であった。本番のコードにも試験にも追加した行はなく、事実や義務を落とす変更は無い。

## 計画からのずれと申し送り

Some の欄の既存の射影の綴りが無いという、単位の節の停止条件に従った。R40.02 の通常の完了条件は未達である。判定だけを先に写す部分実装は行っていない。

再開するには、Some の欄を標準の署名内から参照する方法を取りまとめで確定する必要がある。新しい射影を設けるなら、綴り・利用できる位置・所有する data と構成子の照合、および名前解決を含む変更可能なファイルの範囲を計画へ明記する必要がある。判定の写しと欄の射影を別の単位へ分ける場合も、先に単位の範囲を改める必要がある。利用者側の受理の規則は変更していない。
