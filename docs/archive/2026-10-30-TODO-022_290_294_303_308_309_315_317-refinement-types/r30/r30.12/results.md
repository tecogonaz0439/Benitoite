# R30.12 の結果

2026-11-17。指定の実装、四つの完全名の確認、呼び出し元の監査、局所の検査を終えた。lib 全件は sandbox の既知の HTTP 失敗6件だけが残り、それ以外の失敗は0件である。sandbox で「lib の全件の失敗0」を満たしたとは報告しない。取りまとめが sandbox の外で実行する work と受け入れは未実施である。

## 基準と変更したファイル

- B_WORK と HEAD: `49c7138d165228674279e7217fa77e7bb2283825`。
- ブランチ: `m014/r30.12`。作業開始時に差分はなかった。
- `private/AGENTS.md` は存在しなかった。依頼文の写しと detail.md 第5.0節・units.md の冒頭と R30.12 に食い違いは見つからなかった。
- git の書き込み操作、ネットワークの利用、サブエージェントの起動は行っていない。

`src/` は `<repo>/crates/benitoite/src/` を指す。

| ファイル | 変更と理由 |
|---|---|
| `src/builtins/funcs/scope.rs` | `widen_path_in` の入口の Absolute 限定を外した。範囲の個数、二つの `fits_kind(Path)`、`destination.covers(source)`、不透明値の形と文字列の検査を保つ。指定の実行の試験を同ファイルの `mod tests` に追加した。 |
| `src/typeck/scoped_calls_tests.rs` | 同じ解決先を持つ異なる起点の区別と、複数原子の和を推論しない試験を追加した。部分型は公開の `refine_check::decompose`、効果の包含は本物の型検査の入口で確かめる。 |
| `src/typeck/effects/tests.rs` | 節の境界で、Top・剛な範囲変数・固定の起点付き範囲を区別する試験を追加した。 |
| [callers.md](callers.md) | grep の全56行と境界の三箇所を、R10b の分類と照合した記録。 |
| `r30/r30.12/results.md` | 本書。検査と申し送りの記録。 |

静的な被覆は R30.03 ですでに `RangeExpr::covers` へ接続されていたため、`types/mod.rs` と静的な呼び出し元の本体は変更しなかった。起点付きの添字と secrets を Top・絶対形へ変換する処理、σ を読む処理、署名の変更、誤りの構成子の追加はない。読者の追随の追加許可を使ったファイルはない。後の単位の本番の呼び出し元を待つ新しい型・関数はないため、新たに `#[cfg(test)]` で仮置きした本番項目もない。

本番のコードは0行追加・4行削除、試験は306行追加・0行削除である（試験のモジュール宣言・import・コメントを含む）。既存の試験は削除・無視・期待変更をしていない。新しい深い入れ子・長いリストの試験はなく、追加した各完全名の実行は1秒未満だったため、長い試験にしない。gc-stress の大きさの調整と追加実行は対象外である。再帰の関数の局所や欄は変更していない。

## 完了条件の完全名での確認

以下の実行は実際には `rtk proxy` 経由で行った。時間はプロセスの起動から終了までの外側の実測である。

```sh
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::different_bases_are_not_identified_even_when_equal
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2057 filtered out; finished in 0.71s
```

終了状態 0、外側 7.908 秒。

```sh
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::split_cover_is_not_inferred
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2057 filtered out; finished in 0.44s
```

終了状態 0、外側 0.565 秒。

```sh
cargo test -p benitoite --lib -- --exact typeck::effects::tests::based_clause_range_follows_boundary_rule
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2057 filtered out; finished in 0.50s
```

終了状態 0、外側 0.615 秒。

```sh
cargo test -p benitoite --lib -- --exact builtins::funcs::scope::tests::widen_path_in_accepts_same_base_and_top
```

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2057 filtered out; finished in 0.00s
```

終了状態 0、外側 0.129 秒。

### 表の行の一覧

`different_bases_are_not_identified_even_when_equal` は、root と cwd をどちらも `/` にした `PathEnv` で `/data/a` の解決結果が等しいことを準備として確かめた後、静的な比較を行う。各行を値の部分型の分解と関数引数の潜在効果の包含の二つの境界で確かめる。拒否は前者が分解の不成立、後者が E0519 であり、内部診断は認めない。

| 行 | 元 | 先 | 期待 |
|---|---|---|---|
| same root | `{root}/data/a` | `{root}/data/**` | 受理 |
| equal resolution, different bases | `{root}/data/a` | `{cwd}/data/**` | 拒否 |
| absolute destination | `{root}/data/a` | `/data/**` | 拒否 |
| absolute source | `/data/a` | `{root}/data/**` | 拒否 |
| based to top | `{root}/data/a` | Top | 受理 |
| secrets itself | `{secrets}` | `{secrets}` | 受理 |
| secrets to top | `{secrets}` | Top | 受理 |
| secrets to based | `{secrets}` | `{root}/**` | 拒否 |

`split_cover_is_not_inferred` は、`Http.Connect["api.example.com", 0..9]` を潜在効果に持つ関数引数を呼び出す。

| 行 | 周囲の原子 | 期待 |
|---|---|---|
| split ports | `0..4` と `5..9` | E0519（atomicCoverOnly） |
| whole in second atom | `0..4` と `0..9` | 受理 |
| top | 添字のない `Http.Connect` | 受理 |

`based_clause_range_follows_boundary_rule` は、範囲を束縛する操作 `fetch` の節の中で、利用者の範囲付き関数 `read` を呼ぶ。`p` の型は固定の `{root}/data/a`、`path` は節の剛な範囲変数を持つ。

| 行 | 宣言した効果 | 渡す値 | 期待 |
|---|---|---|---|
| top covers closing clause | `File.Read` | `path` | 受理 |
| based cannot cover rigid clause | `File.Read["{root}/data/**"]` | `path` | E0519 |
| same base stays fixed | `File.Read["{root}/data/**"]` | `p` | 受理 |
| different base stays different | `File.Read["{cwd}/data/**"]` | `p` | E0519 |
| top covers fixed based | `File.Read` | `p` | 受理 |
| absolute cannot cover based | `File.Read["/data/**"]` | `p` | E0519 |

`widen_path_in_accepts_same_base_and_top` は Rust の値で `widen_path_in` を呼ぶ。受理した行はヒープの `same_object` で同じ不透明値が返ることを確かめ、拒否した行は `Stop::Internal` を要求する。

| 行 | 元 | 先 | 期待 |
|---|---|---|---|
| same base | `{root}/data/a` | `{root}/data/**` | 同じ値 |
| top | `{root}/data/a` | Top | 同じ値 |
| different base | `{root}/data/a` | `{cwd}/data/**` | Stop::Internal |
| narrow destination | `{root}/data/a` | `{root}/data/b` | Stop::Internal |
| absolute destination | `{root}/data/a` | `/data/**` | Stop::Internal |
| secrets itself | `{secrets}` | `{secrets}` | 同じ値 |
| secrets to top | `{secrets}` | Top | 同じ値 |
| secrets to based | `{secrets}` | `{root}/**` | Stop::Internal |
| wrong source kind | Host | Top | Stop::Internal |
| wrong destination kind | `{root}/data/a` | Host | Stop::Internal |
| missing range | 一範囲だけの列 | — | Stop::Internal |

同じ試験で、Unit、欄0個の RECORD、整数の欄を持つ RECORD も、Top から Top への範囲を与えて `Stop::Internal` になることを確かめる。既存の不透明値の検査を省かないための三入力である。

### 呼び出し元の行数

```sh
git grep -n '\.covers(\|open_effects_covered' -- crates/benitoite/src
rg -n '\.covers\(|open_effects_covered' crates/benitoite/src
```

行数だけを比較する次のコマンドも実行した。

```sh
git grep -n '\.covers(\|open_effects_covered' -- crates/benitoite/src | wc -l
rg -c '^\| C[0-9]+ \|' docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.12/callers.md
```

どちらも出力は `56`、終了状態0である。

いずれも56行。`callers.md` の `C01`〜`C56` と、パス・行番号を一つずつ照合した確認の出力は次のとおりである。相対リンクの確認も同じ読み取り専用の Python 検査で実行した。

```text
grep=56, callers.md=56, correspondence=56, broken_links=0
```

## 局所の検査

```sh
cargo build -p benitoite --all-targets
```

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 46.84s
```

終了状態 0、外側 47.049 秒。

```sh
cargo clippy -p benitoite --all-targets -- -D warnings
```

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.82s
```

終了状態 0、外側 7.951 秒。

```sh
cargo fmt --all -- --check
```

```text
出力なし（rtk の hook の案内を除く）。
```

終了状態 0、外側 4.214 秒。

```sh
cargo test -p benitoite --lib
```

```text
test result: FAILED. 2019 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 102.97s
```

終了状態 101、外側 103.108 秒。sandbox の既知の失敗6件。その他の失敗0件。

```sh
cargo test -p benitoite --lib typeck::scoped_calls_tests
```

```text
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 2048 filtered out; finished in 0.80s
```

終了状態 0、外側 0.955 秒。

```sh
cargo test -p benitoite --lib typeck::effects
```

```text
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 2018 filtered out; finished in 3.48s
```

終了状態 0、外側 3.588 秒。

```sh
cargo test -p benitoite --lib builtins::funcs::scope
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 2056 filtered out; finished in 0.05s
```

終了状態 0、外側 0.178 秒。

fmt は最初の `cargo fmt --all -- --check` で追加した試験の書式差分を検出した。`cargo fmt --all` で整えた後、上記の確認が成功した。clippy と fmt の後、最後の局所検査として四つの完全名、lib 全件、指定の三つの局所集合を実行した。`git diff --check` も終了0である。

### lib 全件の既知の失敗とスタックの検査

最終の全件で失敗した完全名は次の6件だけであり、いずれも `Operation not permitted`（os error 1／PermissionDenied）だった。試験を除外していない。

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

深い再帰の既定のスタック検査の出力は次のとおりである。既存の長い試験の無視属性は変えていない。

```text
test pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences ... ignored, long: wide expressions require repeated type and liveness traversal
test pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks ... ignored, long: nested Lazy types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_records ... ignored, long: nested record types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_through_nested_lists ... ignored, long: nested list types and pattern coverage are expensive
test pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns ... ignored, long: nested pattern coverage is expensive
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
```

途中の lib 全件でも、同じ6件以外の失敗はなかった。出力は次のとおりである。

```text
test result: FAILED. 2019 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 117.65s
```

## test-audit の作成時の関門

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   指定の四つの試験は、異なる起点を同一視しない値の部分型と効果の包含、原子の和を推論しない拒否、節を閉じるときだけ適用する Top と剛な範囲変数の比較、および組込みの範囲の検査と不透明値の同一性を守る。表の各行に Lean の対応する定義名を書いた。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   Based を絶対形へ落とす、σ の同じ解決先を根拠に異なる起点を覆う、複数の原子を結合して受理する、固定の範囲で節の剛な範囲を覆う、境界の例外を普通の比較へ広げる、拡大の種類・被覆・値の形の検査を省く、または返す不透明値を作り直す退行で失敗する。組込みの試験は、本体の修正前に実行し、`Internal("Scope requires absolute static ranges")` で実際に失敗した。修正後は同じ試験が成功した。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   既存の RangeExpr・RangeIndex の試験は、型検査の部分型の分解・効果の列・節の本体の流れと、組込みの Absolute 限定に届かない。既存の節の試験は絶対形か範囲変数だけである。範囲の構造、効果の列、剛な節の境界、実行時の値は異なる契約なので、指定の持ち主の境界に置いた。各境界の似た入力は一つの表にまとめ、節の準備は既存の `CLAUSE_BOUNDARY_HEADER` と `boundary_clause_body` を使った。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。型検査の既存の入口と公開の分解関数、および既存の `CallCtx::with_ranges` とヒープの公開の API を使った。本番の型検査器や処理系の段をテストダブルに置き換えていない。

## 共通の指示9の grep

実行したコマンド（`rtk proxy` 経由の差分でも同じ出力）:

```sh
git diff 49c7138d165228674279e7217fa77e7bb2283825 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力の全行:

```diff
+        let based = |base, pattern| RangeExpr::Based(base, PathPattern::parse(pattern).unwrap());
+        let host = RangeExpr::Absolute(Range::Host(HostPattern::parse("api.example.com").unwrap()));
+                    RangeExpr::Absolute(Range::Path(PathPattern::parse("/data/**").unwrap())),
+            let text = ctx.alloc_str("/data/a", "test").unwrap();
+                .unwrap();
+                    assert!(ctx.same_object(result.unwrap(), path), "{name}");
+                    .unwrap(),
+                    .unwrap(),
+        Path::parse("/").unwrap(),
+        Path::parse("/").unwrap(),
+    .unwrap();
+    let exact = PathPattern::parse("/data/a").unwrap();
+        let parse = |text| crate::types::scope::text::parse_pattern_text(Kind::Path, text).unwrap();
```

該当13行、grep の終了状態0。全て `#[cfg(test)] mod tests` または型検査の試験モジュール内の行である。本番のコードの該当行は0。新しい数値の `as` 変換、`expect` はない。

## 試行の結果と計画からのずれ

本番の実装の範囲と固定署名の変更はない。最初の試験の試行では、狙った比較へ届かない入力を置いたため、次の失敗が出た。既存の試験の期待を変えず、新しい試験の入力を計画の「狙った検査へ届く形」に直した。

- `different_bases_are_not_identified_even_when_equal` の最初の試作は、起点付き PathIn をそのまま広い PathIn の戻り型へ返した。等号制約が先に E0401 を報告し、部分型の分解へ届かなかった。最終の試験は公開の `refine_check::decompose` で部分型を直接確かめ、型検査の入口では関数引数の潜在効果を比べる。これに伴う受理規則の変更はしていない。
- 節の試作で閉じた起点付きの `File.readTextIn` を使うと、旧絶対形の範囲解析の読者で `non-absolute range reached absolute scope analysis` という既存の明示の内部誤りになった。最終の節の試験は、利用者の範囲付き関数 `read` を呼び、本物の宣言の具体化・制約生成・解く段で比較する。ソースからの旧 API の拡大と At の接続を前倒ししていない。
- split の試作では、通常の効果不足の E0501 を想定していた。しかし同名の二つの閉じた原子で一つを覆えない場合は、既存の solver の `atomicCoverOnly` の分岐が E0519 を定める。既存のコードと診断の本文を確認し、拒否の要件を E0519 に具体化した。受理へ変えたり拒否の行を減らしたりしていない。

実装を直す前の組込みの試験の出力は次のとおりである。

```text
test builtins::funcs::scope::tests::widen_path_in_accepts_same_base_and_top ... FAILED
called `Result::unwrap()` on an `Err` value: Internal("Scope requires absolute static ranges")
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2054 filtered out; finished in 0.01s
```

指定の局所集合は途中にも実行した。最初の試作の失敗は上記のとおりであり、入力を直した後の出力は次のとおりである。

```sh
cargo test -p benitoite --lib typeck::scoped_calls_tests
```

```text
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 2048 filtered out; finished in 0.84s
```

```sh
cargo test -p benitoite --lib typeck::effects
```

```text
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 2018 filtered out; finished in 3.56s
```

```sh
cargo test -p benitoite --lib builtins::funcs::scope
```

```text
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 2056 filtered out; finished in 0.05s
```

一つのコマンドが20分を超える事象はなかった。最後の各コマンドには20分の停止上限を設定した。見込み60〜90分の上端の2倍を超える作業は発生していない。

## 取りまとめへの申し送り

- この担当では `scripts/check.sh --level work` は未実施。依頼の補足に従い、取りまとめが実行する。
- sandbox の外で lib 全件の HTTP 6件を確かめる必要がある。「全件の失敗0」はこの担当の環境では未達である。
- ソースからの At と起点付きの拡大の実行は R30.14 の範囲である。旧絶対形の範囲解析へ届く閉じた起点付きの値は、現在も上記の明示の内部誤りで止まる。起点付き・secrets を Top へ落として受理していない。
- 新しい本番の未使用項目、後で外す `#[cfg(test)]`、追加した誤りの構成子、変更した固定署名はない。
- R10b の反例の台本の final 列、取り込み前の完全名の再実行・grep の再集計、群のレビューと受け入れは、依頼どおり取りまとめの担当であり未実施である。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。`widen_path_in` は Absolute の限定を外しただけで、範囲の種類と `destination.covers(source)`（起点の違う範囲は覆わない）の検査を保つ。sandbox の外で、統合テストの全てを含む自動の選択の work（`scripts/check.sh --level work --base 49c7138d165228674279e7217fa77e7bb2283825`）を走らせ、終了 0、外側 599 秒だった。
