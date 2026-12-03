# R10a-G 段末レビュー（RV-R10a.G）の処置

2026-11-15。段 R10a-G の段末の独立レビュー [RV-R10a.G](../../reviews/RV-R10a.G.md)（条件付き可）の所見を処置した。

- 基準のコミット: `75855ae42860987bc4ae3be8a9b0cfcf20153874`（B_WORK）。
- 枝: `m014/r10a-g-fix`。
- git の操作（commit・checkout・branch・stash・reset）はしていない。
- 触ったファイル: 14（生成物 1 を含む。本書の新規を除く）。設計書は変えていない（段末の改訂に回す。第6節）。

## 1. 所見ごとの処置

### F-1（中）: 呼び出しの頭の式の中の値が Top に具体化されず、宣言の範囲変数のまま漏れる

レビューの修正案 1 を採った。値の位置の判断を「いま検査中の呼び出しの直接の頭の名前の式か」に改めた。

- `typeck/calls.rs`: 呼び出しの頭の式を型付ける間だけ、頭が `Expr::Name` のときはその名前の式のノードを、それ以外の式のときは `None` を新しい欄 `active_scope_head` に置く。呼び出しのノードを持つ既存の `active_scope_call` は、組み込みの Scope 規則の選択（`scoped_calls.calls` を呼び出しのノードで引く）が使うのでそのまま残した。
- `typeck/scoped_calls.rs` の `signature_at_call`: 値の位置の条件を `self.active_scope_head != Some(head)` に変えた。`head` は名前の式のノードである。これで、頭の式の中の入れ子の呼び出しの引数に置いたメソッド・操作も、括弧で囲んだ呼び出しの頭も、参照の位置として一つの閉じた列（Top）に具体化され、列が名前の式の鍵で `call_ranges` に残る。
- `typeck/decls.rs`: R10a.27m が足した括弧の頭の内部の断り（`range parameter method or operation reached type checking outside a direct call`）と、そのために足した `called_name`・`callees` を外した。関数の値の断り（`range parameter function value reached type checking`、R10a からの扱い）は残した。
- 退行テスト: `typeck::tests::refinement::range_parameter_value_inside_call_head_uses_one_closed_range`（4 行の表）と `ir::desugar::tests::value_inside_call_head_carries_its_top_range_column`（2 形）。前者は、レビューの反例 1 が E0519 と E0401 で断られ、反例 2・3 と括弧の頭が受理され、4 行とも名前の式の鍵の `call_ranges` が `[Top]` になることを確かめる。後者は、その列が脱糖の `Method.ranges`・`Op.ranges` へ Top として運ばれることを確かめる。

直した後の CLI の結果（レビューの 3 形と括弧の頭）:

| 形 | `check` | `run` | 診断 |
|---|---|---|---|
| 反例 1（範囲パラメータを持つ関数の中） | 終了 2 | 終了 2 | E0519（`File.Read` を `File.Read[rvar 0]` が覆わない）と E0401 |
| 反例 2（範囲パラメータを持たない関数の中） | 終了 0 | 終了 0 | なし |
| 反例 3（操作の値 `id(x: get)()`） | 終了 0 | 終了 0 | なし |
| 括弧の頭 `(Store.load)(…)` | 終了 0 | 終了 0 | なし |

反例 2・3 は受理され、脱糖の「受理した列が無い」の終了状態 3 も出なくなった。反例 3 では、値の参照に Top の列が付くので、脱糖が `Op.ranges` に列を運べる。

### F-2（軽）: E0711 の文字列の組み立てが処理の関数の中にある

レビューの修正案のとおり、型板を `typeck::text` へ移した。

- `typeck/text.rs` に `range_declaration(name, kind)`（`range R: path`）と `with_range_declarations(ranges, shown)`（`[range R: path] <関数型>`）を足した。
- `typeck/traits/impls.rs` の `range_declarations`・`with_ranges` は、並びを作る処理だけを残し、文字列の型板は `text` を呼ぶようにした。`kind_label` の import は不要になったので外した。

### F-3（軽）: 存在しない見出しの引用

`ir/desugar/dicts.rs` の `method` のコメントの引用を、02-05「型クラス」から、存在する 01-12「型クラス」に直した（`#### 型クラス`）。

### F-4（軽）: 節の範囲変数の逃げ出しの E0401 に説明の注記が無い

レビューの修正案のとおり、範囲変数の逃げ出しにも型パラメータと同じ形の注記を足した。R60 に回さず、この処置で閉じた。

- `typeck/solve.rs`: `Escape` を `(NodeId, u32)` から `Escape::Type`・`Escape::Range` の列挙に変え、`restrict_clauses` の範囲の添字と関数型の潜在効果の腕で、逃げた節と範囲の番号を `Escape::Range` として残す。診断では E0401 の注記を `escaped`（型パラメータ）と `escaped_range`（範囲パラメータ）に分ける。
- `typeck/context.rs`・`typeck/effects/handle.rs`: 節が束縛した範囲パラメータの名前を `clause_range_params` に持つ。宣言の束縛の `RangeParam { owner, index }` を、操作の宣言のノードと番号で引く。クラス制約の補助の検査の本体にも同じ表を渡す（`typeck/traits/solve.rs` の `ClauseBounds`）。
- `diag/codes.rs` と `typeck/text.rs` の関係: 注記の型板は `diag::codes` の E0401 に `escaped_range` として置いた。範囲パラメータの名前は `clause_range_params` から引く。
- 診断の例（直した後）: 注記 `R is a range parameter of the operation fetch; a value of this type cannot leave the clause`。節の位置の副ラベル（`the clause of fetch`）も付く。
- テスト: 既存の `typeck::tests::refinement::clause_range_variable_does_not_escape_the_clause` の E0401 の行に、注記の文字列の確かめを足した。E0514 に移る失敗の型の行は、型パラメータの場合と同じく注記を付けない（符号の変換の経路が注記を持たない）。

### F-5（軽）: 値の位置の範囲は期待型を見ずに常に Top

処置しない。取りまとめの判断（設計者の不在中の委任）のとおり、値の位置で期待型から範囲を決める経路は後の作業である。理由を記録する。

- 受理を狭める側であり、健全性には関わらない。期待型を見ないことは R10a.27m の第7節 4 と `s15-handoff.md` の契約の未充足として既に記録されている。
- 直すには、Lean の `C_Meth` が呼び出しごとに新しい範囲変数を作り、期待型と後続制約で決める形を、型検査の制約生成と単一化に足す必要がある。F-1 の値の位置の判断（直接の頭か）とは独立で、この処置の範囲を超える。
- R10a.31 の対応表の R10a.27m の行に「値の位置は Top（期待型から決めない）」を残し、段末の設計書の 01-06 の改訂で「値の位置は Top」と書く。

### 情報の所見（I-1〜I-6）

- I-1・I-3・I-4: 処置で確認した。I-4 の括弧の頭は F-1 の修正案 1 で受理側になった（上記）。
- I-2: Lean の段18（開いた表層の被覆）は Lean の担当の作業であり、この処置では変えない。R10a.31 の対応表に「段18の受け入れ後に照合」と書く申し送りは残る。
- I-5: 開いた列の既存の制限（節の中の注釈の無いラムダ、範囲の呼び出しの結果の受け渡し）は、この段が作ったものではなく、処置の対象外である。R30・R60 の検討の候補として残す。
- I-6: 設計書の段末の改訂（01-02・01-06・01-07・02-04・02-05・02-06・01-12、用語集の「範囲変数」）は未着手のままである。改造を閉じる前の取りまとめの作業に残す。F-1 の後の値の位置の規則と F-5 の判断も改訂の対象に加える。

## 2. 足した行

`git diff --numstat`（基準 `75855ae` から）:

| ファイル | 追加 | 削除 | 内容 |
|---|---|---|---|
| `crates/benitoite/skill/references/diagnostics.md` | 1 | 0 | `gen_skill` の生成物（E0401 の `escaped_range` の行）。 |
| `crates/benitoite/src/diag/codes.rs` | 1 | 0 | E0401 の `escaped_range` の型板。 |
| `crates/benitoite/src/ir/desugar/dicts.rs` | 1 | 1 | 引用を 01-12「型クラス」に直した（F-3）。 |
| `crates/benitoite/src/ir/desugar/tests.rs` | 92 | 0 | 値の位置の列が IR へ運ばれることの退行テスト（F-1）。 |
| `crates/benitoite/src/typeck/calls.rs` | 9 | 0 | `active_scope_head` の設定と復元（F-1）。 |
| `crates/benitoite/src/typeck/context.rs` | 9 | 0 | `active_scope_head` と `clause_range_params` の欄と初期化（F-1・F-4）。 |
| `crates/benitoite/src/typeck/decls.rs` | 6 | 57 | 括弧の頭の内部の断りと `called_name` を外した（F-1）。 |
| `crates/benitoite/src/typeck/effects/handle.rs` | 51 | 1 | 節の範囲パラメータの名前の収集（F-4）。 |
| `crates/benitoite/src/typeck/scoped_calls.rs` | 3 | 1 | 値の位置の判断（F-1）。 |
| `crates/benitoite/src/typeck/solve.rs` | 56 | 20 | `Escape` の種類と範囲の逃げ出しの注記（F-4）。 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 86 | 6 | F-1 の表のテストと、F-4 の注記の確かめ。 |
| `crates/benitoite/src/typeck/text.rs` | 14 | 0 | E0711 の型板（F-2）。 |
| `crates/benitoite/src/typeck/traits/impls.rs` | 6 | 9 | E0711 の型板を `text` へ移した（F-2）。 |
| `crates/benitoite/src/typeck/traits/solve.rs` | 8 | 2 | クラス制約の本体へ範囲パラメータの名前を渡す（F-4）。 |

## 3. 直す前の確かめ

### 3.1 CLI による再現

処置の前に、基準の処理系の CLI（`target/debug/benitoite`）でレビューの 3 形と括弧の頭を再現した。

| 形 | `check` | `run` | 出力 |
|---|---|---|---|
| 反例 1 | 終了 0 | 終了 3 | `the error occurred in the desugar stage` / `missing accepted call ranges for NodeId(53)` |
| 反例 2 | 終了 2 | 終了 2 | E0519 `knownUpperBound: File.Read[rvar 0]` と E0401 `expected Scope.PathIn, found Scope.PathIn[rvar 0]` |
| 反例 3 | 終了 0 | 終了 3 | `missing accepted call ranges for NodeId(51)` |
| 括弧の頭 | 終了 3 | 終了 3 | `range parameter method or operation reached type checking outside a direct call` |

### 3.2 直す前の版で退行テストが失敗すること

- F-1: `scoped_calls.rs` の値の判断を一時的に `self.active_scope_call.is_none()` に戻して `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::range_parameter_value_inside_call_head_uses_one_closed_range` を実行した。`caller range` の行で E0519 が無く（診断 `[]`）失敗した。直した後に通る。
- F-4: `solve.rs` の `escaped_range` の注記を一時的に外して `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::clause_range_variable_does_not_escape_the_clause` を実行した。注記が `the returned value must match the declared return type` だけになり、失敗した。戻すと通る。
- 脱糖の退行テストは、直す前の CLI の反例 3 と同じ `missing accepted call ranges` の経路を、型検査の後の脱糖の境界で捕まえる。直す前は受理されても列が無く、`desugar_files` の検査で失敗する。

## 4. コマンドと出力

すべて `<repo>` の根で実行した。20 分を超えたコマンドは無い（最も長いものは下の統合テストで、外側の時間が 4 分 4 秒）。

完了条件と退行テスト:

```text
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::range_parameter_value_inside_call_head_uses_one_closed_range
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1703 filtered out; finished in 0.33s
cargo test -p benitoite --lib -- --exact ir::desugar::tests::value_inside_call_head_carries_its_top_range_column
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1703 filtered out; finished in 0.18s
cargo test -p benitoite --lib -- --exact typeck::tests::refinement::clause_range_variable_does_not_escape_the_clause
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1703 filtered out; finished in 0.25s
```

lib 全件:

```text
cargo test -p benitoite --lib
  test result: ok. 1673 passed; 0 failed; 31 ignored; 0 measured; 0 filtered out; finished in 96.89s
```

R10a.27n の処置の後の 1671 件から、この処置の 2 件（F-1 の表のテストと脱糖のテスト）が増えた。F-4 は既存の表のテストの確かめを狭めたので、件数は増えていない。

指定の統合テスト:

```text
cargo test -p benitoite --test golden --test declarations --test scoped_calls --test scope_annotations --test desugar_export --test coverage_export --test verify
  coverage_export: 3 passed; 0 failed; 1 ignored
  declarations: 33 passed; 0 failed; 1 ignored
  desugar_export: 53 passed; 0 failed; 1 ignored
  golden: 2 passed; 0 failed
  scope_annotations: 18 passed; 0 failed
  scoped_calls: 34 passed; 0 failed
  verify: 3 passed; 0 failed
  （外側の時間 4 分 4 秒。テストの実行時間の合計は約 3 分 45 秒）
```

ビルド・静的検査・生成物:

```text
cargo build -p benitoite --all-targets                  終了 0（8.35 秒。変更したクレートの再ビルド。依存を含む最初の全体のビルドは 1 分 01 秒）
cargo clippy -p benitoite --all-targets -- -D warnings  終了 0、警告なし（10.93 秒）
cargo fmt --all -- --check                              差なし（終了 0）
cargo run -p benitoite --example gen_skill              終了 0。crates/benitoite/skill/references/diagnostics.md に E0401 の `escaped_range` の行が入った
```

禁止した書き方の混入:

```text
git diff 75855ae42860987bc4ae3be8a9b0cfcf20153874 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は無い（一致 0 件、終了状態 1）。テストの準備は `unwrap_or_else`・`panic!` で書き、本番のコードでは `u32::try_from` と `let ... else` を使った。

## 5. test-audit の作成時の関門

問いの文は `r10a/detail.md` の第 4.0 節のとおりに写す。

### 5.1 `typeck::tests::refinement::range_parameter_value_inside_call_head_uses_one_closed_range`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。呼び出しの直接の頭でないメソッド・操作の名前（頭の式の中の入れ子の呼び出しの引数、および括弧で囲んだ呼び出しの頭）が値の位置として扱われ、範囲を一つの閉じた Top の列に具体化し、その列を名前の式の鍵で `call_ranges` に残すこと。呼出し元の範囲変数の型と効果が値に混ざらないこと。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。値の判断を「いま呼び出しの中か」に戻す（直す前の状態。`caller range` の行が受理され、E0519・E0401 が消え、`call_ranges` も空になる）、列を呼び出しのノードの鍵で残す（名前の式の鍵で引けない）、括弧の頭を内部の断りに戻す（受理の行に Internal が付く）、Top ではなく宣言の範囲変数のまま返す（受理の行が E0401 で落ちる）、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。`range_parameter_method_as_value_is_instantiated_at_reference`・`range_parameter_operation_as_value_is_instantiated_at_reference` は、値を呼び出しの頭の外（`apply(f: Store.load, …)`）に置くので `active_scope_call` の経路を通らない。`trait_method_range_parameter_is_instantiated_per_call`・`effect_operation_range_parameter_is_instantiated_per_call` は直接の頭だけを見る。頭の式の中と括弧の頭を見るテストが無かった。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要さない。クレート内の公開の入口 `check_files` と `TypeckOutput.call_ranges`、AST を辿る既存のテスト補助だけを使う。

### 5.2 `ir::desugar::tests::value_inside_call_head_carries_its_top_range_column`

1. 守る契約: 上記の二つの値の形（括弧の頭のメソッド、入れ子の呼び出しの引数の操作）の Top の列が、脱糖の `Method.ranges`・`Op.ranges` に運ばれ、脱糖が「受理した列が無い」で止まらないこと。
2. 現実的な退行: 型検査が名前の式の鍵で列を残さない（直す前の状態。脱糖が失敗する）、脱糖が呼び出しのノードの鍵だけを読む、列を `var(0)` にする、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。`method_call_carries_range_arguments` は直接のメソッド呼び出しだけを見る。値の位置の列を IR で見るテストは無く、型検査の表のテスト（5.1）は脱糖の読み手を通さない。実際に直す前は、型検査が受理した反例 3 が脱糖で終了状態 3 になった。
4. 差し込み口: なし。公開の `desugar_files`（`compile`）と IR の構成子だけを使う。

### 5.3 F-4 の注記（既存の `clause_range_variable_does_not_escape_the_clause` の変更）

1. 守る契約: 節の剛な範囲の変数が節の外へ逃げたときの E0401 が、その範囲パラメータの名前と操作の名前を示す注記を伴うこと。型パラメータの剛な型の逃げ出しと同じ形にする。
2. 現実的な退行: 範囲の腕で `escaped` を立てない（直す前の状態。注記が消える）、注記の型板を消す、範囲の番号を型パラメータの名前の表で引く（別の名前か `_` になる）、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。このテストは符号（E0401・E0514）だけを見ており、注記の文面を見ていなかった。`clause_range_effect_is_widened_to_top_outside_the_clause` は効果の丸めを見て、値の逃げ出しの注記を見ない。
4. 差し込み口: なし。`check_files` の診断の `notes` だけを使う。

## 6. 計画からのずれと申し送り

1. **F-1 は `active_scope_call` を頭の名前の式に置き換えず、`active_scope_head` を足した。** `active_scope_call` は組み込みの Scope 規則の選択が `scoped_calls.calls` を呼び出しのノードで引くのに使っている。呼び出しのノードと頭の名前の式のノードは別のものなので、一つの欄にまとめると規則の選択の鍵が壊れる。値の位置の判断そのものは、レビューの修正案 1 の「この名前が、いま検査中の呼び出しの直接の頭である」と同じである（`signature_at_call` の `active_scope_head != Some(head)`）。
2. **脱糖の退行テストを一つ足した。** レビューの修正案 3 は型検査の表のテストだけを挙げるが、直す前に観察した失敗の二つ（反例 3 と括弧の頭）は脱糖の段で起きていた。型検査の表の鍵が脱糖の読み手と一致することを、脱糖の持ち主の境界でも確かめる。
3. **F-4 は `Escape` の列挙と `clause_range_params` を足した。** 範囲の逃げ出しは `ITy::Con` の添字と関数型の潜在効果の原子に現れ、型パラメータの `ITy::Rigid` と同じ `(節, 番号)` の組では種類を区別できない。注記は E0401 だけに付ける（型パラメータの場合と同じ。E0514 に移る失敗の型の経路は注記を持たない）。クラス制約の補助の検査の本体にも名前の表を渡す。
4. **F-5 は処置しない。** 第 1 節の F-5 の理由のとおり。R10a.31 の対応表と 01-06 の段末の改訂に残す。
5. **設計書は変えていない。** レビューの I-6 の段末の改訂（01-02・01-06・01-07・02-04・02-05・02-06・01-12、用語集の「範囲変数」）は、改造を閉じる前の取りまとめの作業である。この処置で足した規則（値の位置の判断、括弧の頭の受理、範囲の逃げ出しの注記）も、その改訂に入れる。02-10 は診断の表の生成物（`skill/references/diagnostics.md`）だけを更新した。
6. **R10a.27m の記録の内部の断りは歴史として残す。** `range parameter method or operation reached type checking outside a direct call` は `r10a/r10a.27m/results.md` とレビューに記録として残っているが、コードからは消えた。R10a.31 の対応表には、R10a.27m の「一部」のうち値の位置の判断と括弧の頭をこの処置で閉じ、F-5 を残すと書く。
7. **`scripts/check.sh --level work`・heap・release_stack は実行していない。** この処置は型検査・脱糖・IR の検査とそのテスト、診断の型板に限られ、`runtime/heap`・`vm`・`builtins/iface.rs` を変えない。Lean も変えない。作業末の work の水準は取りまとめが実行する。
8. **範囲パラメータの名前が引けないときの注記は `_` になる。** 節の範囲パラメータの名前は、操作の宣言のノードに属する `RangeParam` の束縛から引く。表を持たない本体（将来の別の経路）では名前の代わりに `_` を出し、操作の名前と節の位置は保つ。

## 作業末の検査（取りまとめ）

| 項目 | 内容 |
|---|---|
| 基準のコミット | `75855ae42`（段末のレビューの記録を置いた点） |
| コマンド | `scripts/check.sh --level work --base 75855ae42860987bc4ae3be8a9b0cfcf20153874 --test golden --test declarations --test scoped_calls --test scope_annotations --test desugar_export --test coverage_export --test verify` |
| 終了状態 | 0（`selected checks passed`） |
| 件数 | lib 1673 件成功・31 件 ignored。統合テスト 7 本は全て成功 |
| 外側の時間 | 367 秒 |
| DeepSeek の所要 | 2,247 秒、出力 81,283 トークン（キャッシュの読み 33,867,008） |
