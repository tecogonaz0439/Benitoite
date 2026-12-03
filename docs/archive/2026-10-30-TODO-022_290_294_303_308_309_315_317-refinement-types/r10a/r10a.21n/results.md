# R10a.21n の結果

2026-11-14。範囲の位置（`Scope.PathIn[…]`・`Http.RequestIn[…]` の実引数、範囲付きの組み込みのエフェクトの範囲）に範囲の変数を置いたとき、その変数の範囲パラメータの種類が位置の求める種類と一致することを型検査で確かめ、違えば既存の E0520 で断るようにした。関数・型の別名・型クラスのメソッド・`implement` のメソッド・利用者のエフェクトの操作の署名と、本体の `bind` の型の注釈の全てが同じ型の変換の経路を通るので、その一箇所で閉じた。組み込みの署名に固有の `RangeSignature::signature_valid` の制限は利用者の署名に掛けていない。

## 1. 基準と変えたファイル

- B_WORK: `0a6c7e289a38983c6f60363d978a21011e734f43`
- ブランチ: `m014/r10a.21n`
- 追跡しているファイルの変更: 2。この `results.md` は新規である。
- git の操作（commit・checkout・branch・stash・reset）はしていない。

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/typeck/decls.rs` | 範囲変数の種類と位置の求める種類を照らす `check_range_variable_kind` を足し、型の変換の `named` とエフェクトの変換の `declared_uses` から呼んだ。 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 完了条件の `range_variable_kind_must_match_scope_position` を表の形で足した。 |

## 2. 実装の内容

### 2.1 位置の求める種類

位置の求める種類は、新しい表を作らず、既にある標準の名前の種類の表から引く。型の位置は `BuiltinTypeId::value_kind`（`Scope.PathIn` は path、`Http.RequestIn` は endpoint）、エフェクトの位置は `BuiltinEffectId::scope_kind`（`File.Read`・`File.Write` は path、`Http.Connect` は endpoint）である。利用者のエフェクトの原子は `EffectName::User` で種類を持たないので、対象外とした。

### 2.2 型の位置（`named`）

範囲付きの組み込みの型を `Ty::Con` に写す枝で、範囲の添字を求めた後、`check_range_variable_kind` に名前（`Scope.PathIn` などの綴り）、求める種類、添字、範囲の実引数の位置、宣言の `Scope` を渡す。範囲の変数の番号 `i` について `Scope.ranges[i]` が求める種類と一致しなければ、既存の `range_kind_error` で E0520 を出し、型を `Unit` にして呼び出し元に誤りを伝える。`Scope.ranges` は宣言の範囲パラメータの種類を宣言の順に持つ（R10a.21m の表と同じ番号である）。この一枝は、関数の署名、型の別名の本体、型クラスのメソッド、`implement` のメソッド、操作の署名、本体の型の注釈の全てが通る。

`Scope.PathIn` の角括弧が型引数の位置に届いた形（`Scope.PathIn[R]`）と、範囲の角括弧として解決された形の両方で、添字の位置を診断の位置に使う。角括弧を書かない `Scope.PathIn`（Top）と閉じた範囲は、それぞれの解決の段が種類を扱うので、この検査では変数だけを見る。

### 2.3 エフェクトの位置（`declared_uses`）

範囲付きのエフェクトの範囲の添字を求めた後、エフェクトが組み込みで `scope_kind` を持つとき、同じ `check_range_variable_kind` を呼ぶ。名前は `File.Read` などの解決済みの綴り、位置は型引数の位置（`File.Read[R]`）か範囲の角括弧の要素、求める種類は `scope_kind` である。違えば E0520 を出す。エフェクトの原子は、誤りがあっても求めた実際の添字のまま組む（Top へ落として受理を広げない）。呼び出し元は診断の増加で宣言を誤りとして扱う。

### 2.4 組み込みに固有の制限を掛けないこと

`RangeSignature::signature_valid` は、引数の範囲変数を最上位の不透明な値型に限り、操作の戻り値に範囲変数を置けない。この制限を利用者の署名に掛けると、`List[Scope.PathIn[R]]` や `Option[Scope.PathIn[R]]` のような正しい形を断る。この単位では、種類の照合に当たる `RangeSignature::index_valid` の考え方だけを写し、`signature_valid` は呼んでいない。新しい表・新しい診断の符号・型板の変更もしていない。

## 3. 完了条件

各コマンドはリポジトリの根で実行した。完全名は `cargo test -p benitoite --lib -- --exact <完全名>` で実行し、出力の `test result:` の行を写した。

| 完了条件 | コマンド | 出力 |
|---|---|---|
| `typeck::tests::refinement::range_variable_kind_must_match_scope_position` | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::range_variable_kind_must_match_scope_position` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1684 filtered out; finished in 2.40s` |
| 既存の範囲パラメータのテストが通るまま | `cargo test -p benitoite --lib` | `test result: ok. 1654 passed; 0 failed; 31 ignored; 0 measured; 0 filtered out; finished in 101.37s` |
| 同上（統合） | `cargo test -p benitoite --test golden --test declarations --test scoped_calls --test scope_annotations` | declarations `33 passed; 0 failed; 1 ignored`、golden `2 passed; 0 failed`、scope_annotations `18 passed; 0 failed`、scoped_calls `34 passed; 0 failed` |

表の形のテストの行は次のとおりである。各行は、種類の合わないソースで E0520 が出ることと、種類の合う同じ形が誤りなく受理されることを確かめる。

| 行 | 種類の合わない形（E0520） | 種類の合う形（受理） |
|---|---|---|
| `function argument` | `function f[range R: endpoint](p: Scope.PathIn[R])` | `range R: path` |
| `function uses` | `function f[range R: endpoint]() -> Unit uses File.Read[R]` | `range R: path` |
| `http request position` | `function f[range R: path](p: Http.RequestIn[R])` | `range R: endpoint` |
| `http effect` | `function f[range R: path]() -> Unit uses Http.Connect[R]` | `range R: endpoint` |
| `trait method` | `trait Fetch[T]` のメソッド `fetch[range R: endpoint](target: T, path: Scope.PathIn[R])` | `range R: path` |
| `impl method` | 上の宣言と同じ種類の `implement` のメソッド | 宣言と実装とも `range R: path` |
| `effect operation` | `effect Source` の操作 `fetch[range R: endpoint](path: Scope.PathIn[R])` | `range R: path` |
| `alias body` | `type MyPath[range R: endpoint] = Scope.PathIn[R]` | `range R: path` |
| `body annotation` | `function f[range R: path, range E: endpoint](q: Scope.PathIn[R])` の `bind p: Scope.PathIn[E] <- q` | `range E` を使わず `bind p: Scope.PathIn[R] <- q` |

このテストが修正の前のコードで意図した理由で落ちることを確かめた。`HEAD` の `decls.rs` に一時的に戻して実行すると、`function argument: []`（E0520 が無い）で失敗した。修正を戻した後の実行で通ることを確かめている。

`RangeSignature::index_valid` を写した検査なので、`Index` の変数の番号が宣言の `Scope.ranges` の外にある形も、Top へ推し当てず、`found: scope` として E0520 で断る（分からない形は断る側に倒した）。

## 4. test-audit の作成時の関門

問いの文は `r10a/detail.md` の第 4.0 節のとおりに写す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。範囲の位置に置いた範囲変数の種類が、標準の名前が持つ求める種類と一致しなければ E0520 になり、一致すれば受理されること。関数の引数と `uses`、`Http.RequestIn` と `Http.Connect`、型クラスのメソッド、`implement` のメソッド、操作、型の別名の本体、本体の注釈の各経路を一つの表で守る。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。`named` か `declared_uses` の呼び出しを落とす、求める種類を path に固定して `Http` の行を落とす、変数だけを見る検査を閉じた範囲や Top に広げて受理を狭める、`Scope.ranges` を引かずに Top とみなす、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。R10a.21m までのテストは、範囲パラメータの表への記載（`trait_method_range_parameters_are_numbered_in_order`・`effect_operation_range_parameters_are_numbered_in_order`）と、宣言と実装の `kinds` の列の一致（E0711）、別名の範囲の実引数の種類（`alias_range_argument_kind_mismatch_is_rejected`）を見るだけで、範囲の位置そのものの種類を見ていない。`function_type_latent_effects_determine_ranges` は `range R: host` を `File.Read[R]` に置いた形を含むが、E0519 の有無と符号の付いた誤りだけを見るので、E0520 が無くても通る。範囲の位置の種類の未検査は R10a.21m の申し送り 3 に記録されていたが、テストは無かった。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要さない。クレート内の公開の入口 `check_files` と `TypeckOutput` だけを使い、診断の符号と位置を見る。

この表の形は、似た検査を経路ごとに複製せず、一つの関数の行として持つ。行はどれも独立した経路（宣言の種類と本体の注釈）を名指ししており、準備の処理は `check_files` を共有する。テストのために本番へ足した公開の範囲は無い。

## 5. 共通の指示の grep

`git diff 0a6c7e289a38983c6f60363d978a21011e734f43 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'` の出力は無い（該当する行が 0 行。終了状態 1）。テストの準備には `panic!` を使っているが、grep の対象の `.unwrap()`・`.expect(` と `as` の数値変換は足していない。

## 6. その他の局所の検査

| コマンド | 終了状態 | 主な出力 |
|---|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | `Finished \`dev\` profile [unoptimized + debuginfo] target(s)`（12.14 秒） |
| `cargo test -p benitoite --lib typeck::` | 0 | `test result: ok. 308 passed; 0 failed; 1 ignored`（61.60 秒） |
| `cargo test -p benitoite --lib typeck::tests::refinement::` | 0 | `test result: ok. 79 passed; 0 failed; 0 ignored`（3.92 秒） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 警告なし（6.15 秒） |
| `cargo fmt --all -- --check` | 0 | 差なし |

CLI でも、取りまとめが再現した二つの入力を確かめた。`function f[range R: endpoint](p: Scope.PathIn[R]) -> Unit` と、`import Benitoite.Unofficial.IO.File` の下の `function f[range R: endpoint]() -> Unit uses File.Read[R]` は、`main` を足した状態で `cargo run -q -p benitoite -- check <ファイル>` の終了状態が 2 になり、E0520（`Scope.PathIn` は expected path、`File.Read` は expected path、found endpoint）を出した。`range R: path` にした同じ形は終了状態 0 だった。

作業末の `scripts/check.sh --level work` は取りまとめが実行するので、この単位では実行していない。R10a は `runtime/heap`・`vm`・`builtins/iface.rs` を変えないので、07-03「四水準の責任と例外」の例外の行に当たらず、heap-verify・gc-stress・doc_default・check-heap は対象外である。Lean も変えていない。

## 7. 計画からのずれ

1. **断る段を型検査にした。** 名前解決は範囲パラメータの束縛に `owner` と `index` だけを持ち、種類を持たない。名前解決で断るには、束縛に種類を足すか、所有者の宣言を引き直す新しい処理を足す必要があり、単位の「触るファイル」の外になる。型検査は、宣言の `Scope.ranges`（種類を宣言の順に持つ）と、解決済みの標準の名前に付いた種類の表（`value_kind`・`scope_kind`）の両方を既に持つ最も早い段である。閉じた範囲の種類は今までどおり名前解決が確かめ、変数の種類だけを型検査で確かめる。
2. **本番の変更は `src/typeck/decls.rs` だけである。** 単位の「触るファイル」は `src/typeck/` を挙げている。型の位置とエフェクトの位置の両方が `decls.rs` の変換を通るので、新しいモジュールは要らなかった。
3. **完了条件の行に、`Http.RequestIn` と `Http.Connect` の 2 行を足した。** 求める種類が標準の名前ごとに決まること（path 固定でないこと）を、同じ仕組みの別の種類で確かめるためである。完了条件が挙げる行は全て入っている。
4. **`impl method` の行は、宣言のメソッドにも同じ種類の位置を置く。** `implement` のメソッドの署名は型クラスの宣言と一致しなければならないので、実装の引数だけを種類の合わない形にすると、宣言の側にも同じ位置が必要になる。この行は、その形で E0520 が出ることと、種類の合う宣言と実装が受理されることを確かめる。実装の署名が `collect_impl` から `signature` を経て `named` を通ることは、本番の経路の読みで確かめた。
5. **`signature_valid` は掛けていない。** 単位の指示のとおりである。全 lib の既存の `List[Scope.PathIn[R]]` の形（`ir::desugar` のテスト）が通ることで、入れ子の正しい位置を断っていないことを確かめた。
6. **E0520 の型板と説明の文は変えていない。** `name` に解決済みの綴り、`expectedScopeKind` に `kind_label`、`found` に変数の種類の `kind_label`（引けないときは `scope`）を埋め、既存の `range_kind_error` を使った。説明の文は「標準の名前が求める種類」を既に書いており、今回の変数の場合にも当てはまる。
7. **設計書は変えていない。** R10a-G の最後に取りまとめがまとめて改訂する分担だからである。改訂が要る箇所は第 8 節に挙げる。

## 8. 申し送り

1. **`.21m` の申し送り 3 を、宣言と本体の注釈の範囲で閉じた。** 範囲の位置に置いた範囲パラメータの種類の不一致は、関数・型の別名・型クラスのメソッド・`implement` のメソッド・操作の署名と、本体の `bind` の型の注釈で E0520 になる。`signature_valid` の組み込みに固有の制限（引数の範囲変数を最上位の不透明な値型に限る、操作の戻り値に範囲変数を置けない）は利用者の署名に掛けていない。
2. **`.27m` への申し送り。** 宣言の段で範囲変数の種類が位置と揃うことを確かめたので、呼び出しごとの具体化で変数を閉じた範囲にしても、位置の種類と合わない固定の範囲は作られない。`.27m` は `range_signatures` の `kinds` の列をそのまま使える。メソッドと操作の `RangeSignature` は `check_range_signatures` で `indices_valid` だけを見ており、`signature_valid` は掛けていない（掛けると正しい利用者の形を断る）。この扱いは変えない。
3. **`.27n` への申し送り。** ハンドラの節の範囲パラメータはまだ節の `Scope` に入っていない。節の本体の型の注釈に範囲変数を置く形は、`.27n` が節の剛な範囲の変数を `Scope.ranges` に置いた後に、この単位の `check_range_variable_kind` をそのまま使える。節の範囲パラメータの種類が位置と合うかは、`.27n` の完了条件に加えるのがよい。
4. **分からない形は断る側に倒した。** 範囲の変数の番号が `Scope.ranges` の外にある形は、Top とみなさず、`found: scope` の E0520 にする。この形は名前解決が正しければ作られないが、作られたときに受理を広げない。
5. **設計書の改訂。** R10a-G の最後に、次を実装に合わせる必要がある。
   - `02-05`「型とエフェクトの表現」「宣言の検査」: 範囲の位置（`Scope.PathIn`・`Http.RequestIn` の実引数、範囲付きの組み込みのエフェクトの範囲）に置いた範囲変数の種類が、標準の名前が持つ種類と一致しなければ E0520 になること。型の別名・メソッド・実装のメソッド・操作・本体の注釈も同じであること。
   - `02-04`「範囲引数の解決」: 閉じた範囲の種類は名前解決が確かめ、範囲変数の種類は型検査が確かめること。
   - `02-10` の E0520 の説明: 範囲の実引数が閉じたリテラルでない場合だけでなく、範囲変数の種類が位置と合わない場合にも使うこと。型板は変えていない。
   - `.21m` の第 8 節 1 が挙げた `02-05`「実装の検査」と「型とエフェクトの表現」、`02-10` の E0711 の説明の改訂は、この単位では変えていない。
6. **作業末の `scripts/check.sh --level work` は未実行である。** 取りまとめが、`--base 0a6c7e289a38983c6f60363d978a21011e734f43` と `--test golden --test declarations --test scoped_calls --test scope_annotations` で一度実行する。この単位のテストは lib の既定に入るので、`lib_default` で走る。

## 取りまとめの確かめと判断

- 再現の入力（R10a.21m の取りまとめの節）を、この単位の後の CLI で確かめた。`function f[range R: endpoint](p: Scope.PathIn[R]) -> Unit` は `E0520 invalid scope arguments for Scope.PathIn (expected path)`・終了状態 2、`function f[range R: endpoint]() -> Unit uses File.Read[R]` は `E0520 … File.Read (expected path)`・終了状態 2、種類を `path` にした形は終了状態 0 である。
- E0520 の説明の文は「閉じたリテラル」の実引数だけを書いている。範囲変数の種類の食い違いにも使うことを、R10a-G の最後の設計書と診断の説明の改訂で書き足す（第8節 5）。

## 作業末の検査（取りまとめ）

| 項目 | 内容 |
|---|---|
| 基準のコミット | `0a6c7e289`（R10a.21n の行を計画に足した点） |
| コマンド | `scripts/check.sh --level work --base 0a6c7e289a38983c6f60363d978a21011e734f43 --test golden --test declarations --test scoped_calls --test scope_annotations` |
| 終了状態 | 0（`selected checks passed`） |
| 件数 | lib 1654 件成功・31 件 ignored。統合テスト 4 本（33・2・18・34 件、ignored 1）は全て成功 |
