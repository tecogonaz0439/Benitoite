# R10a.15m の結果

2026-11-14。型クラスのメソッド・`implement` のメソッド・利用者のエフェクトの操作の範囲パラメータを、名前解決が受理するようにした。`implement` と `trait` の頭、data、record は拒否のままである。

## 1. 基準と変えたファイル

- B_WORK: `103c2a43e5700ead117595b04fdda1430cd7a27d`
- ブランチ: `m014/r10a.15m`
- 追跡しているファイルの変更: 6。この `results.md` は新規である。

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/resolve/walk.rs` | `type_parameters` の `allow_range` を、宣言の AST の走査ではなく呼び出し側が渡す値にした。`signature` を通る関数・型クラスのメソッド・実装のメソッド・エフェクトの操作を真、型の別名を真、data・record・型クラスの頭・実装の頭を偽にした。 |
| `crates/benitoite/src/diag/codes.rs` | E0345 の短い説明と長い説明を、範囲パラメータを宣言できる新しい集合に合わせた。 |
| `crates/benitoite/src/resolve/tests.rs` | 完了条件の受理のテスト 3 件と、実装の頭の拒否のテスト 1 件を足した。`range_parameter_is_rejected_on_data` から、受理に変わるメソッドの行と、新しいテストへ移す実装の頭の行を外した。 |
| `crates/benitoite/src/syntax/parser/effects.rs` | 操作の宣言の範囲パラメータを、`E0510` で捨てずに残すようにした（下の第 7 節 1）。 |
| `crates/benitoite/testdata/names/refinement-r5-range-parameter-on-data-rejected.diag.json` | E0345 のラベルの変更に合わせた。 |
| `crates/benitoite/skill/references/diagnostics.md` | `cargo run -p benitoite --example gen_skill` で作り直した。E0345 の 2 行だけが変わった。 |

## 2. 実装の内容

`type_parameters` の `allow_range` を、所有者のノードをトップレベルの宣言の並びから探して `Item::Fn` と `Item::Alias` に限る形から、呼び出し側が宣言の種類に応じて渡す形に変えた。値は次のとおりである。

| 呼び出し元 | 所有者 | `allow_range` |
|---|---|---|
| `signature`（トップレベルの関数） | `FnDecl.id` | 真 |
| `signature`（型クラスのメソッド） | `MethodSig.id` | 真 |
| `signature`（実装のメソッド） | `FnDecl.id` | 真 |
| `signature`（エフェクトの操作） | `OpSig.id` | 真 |
| `Item::Alias` | `AliasDecl.id` | 真 |
| `Item::Data` | `DataDecl.id` | 偽 |
| `Item::Record` | `RecordDecl.id` | 偽 |
| `Item::Trait`（頭） | `TraitDecl.id` | 偽 |
| `Item::Impl`（頭） | `ImplDecl.id` | 偽 |

`signature` の呼び出しは、トップレベルの関数・型クラスのメソッド・実装のメソッド・エフェクトの操作の 4 箇所だけである。したがって、`signature` を通る所有者はすべて範囲パラメータを宣言でき、頭の宣言と data・record は `type_parameters` を直接呼ぶ形で拒否のまま残る。範囲パラメータの束縛は従来どおり `BindingKind::RangeParam { owner, index }` を作り、範囲の位置からだけ引く。

## 3. 完了条件

各コマンドはリポジトリの根で実行した。完全名は `cargo test -p benitoite --lib -- --exact <完全名>` で実行し、出力の `test result:` の行を写した。

| 完了条件 | コマンド | 出力 |
|---|---|---|
| `range_parameter_resolves_in_trait_method` | `cargo test -p benitoite --lib -- --exact resolve::tests::range_parameter_resolves_in_trait_method` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1678 filtered out; finished in 0.03s` |
| `range_parameter_resolves_in_impl_method` | `cargo test -p benitoite --lib -- --exact resolve::tests::range_parameter_resolves_in_impl_method` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1678 filtered out; finished in 0.03s` |
| `range_parameter_resolves_in_effect_operation` | `cargo test -p benitoite --lib -- --exact resolve::tests::range_parameter_resolves_in_effect_operation` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1678 filtered out; finished in 0.02s` |
| `range_parameter_is_rejected_on_impl_head` | `cargo test -p benitoite --lib -- --exact resolve::tests::range_parameter_is_rejected_on_impl_head` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1678 filtered out; finished in 0.02s` |
| `range_parameter_is_rejected_on_data`（通るまま） | `cargo test -p benitoite --lib -- --exact resolve::tests::range_parameter_is_rejected_on_data` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1678 filtered out; finished in 0.04s` |

受理の 3 件は、範囲パラメータの束縛が `owner` と `index` を持ち、引数の型（メソッドでは `uses` も）の範囲の位置の参照がその束縛を指すことを確かめる。拒否の 2 件は、E0345 が 1 件だけ出て、主な位置が `R` であることを確かめる。

## 4. その他の局所の検査

| コマンド | 終了状態 | 主な出力 |
|---|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | `Finished \`dev\` profile [unoptimized + debuginfo] target(s)`（1 分 39 秒） |
| `cargo test -p benitoite --lib resolve::` | 0 | `test result: ok. 66 passed; 0 failed; 0 ignored; 0 measured; 1613 filtered out`（1.49 秒） |
| `cargo test -p benitoite --lib syntax::parser::effects::` | 0 | `test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 1668 filtered out`（0.05 秒） |
| `cargo test -p benitoite --test golden` | 0 | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`（65.79 秒） |
| `cargo test -p benitoite --test scoped_calls --test scope_annotations` | 0 | `scope_annotations` 18 passed、`scoped_calls` 34 passed。失敗 0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 警告なし（5.04 秒） |
| `cargo fmt --all -- --check` | 0 | 差なし |

作業末の `scripts/check.sh --level work` は取りまとめが実行するので、この単位では実行していない。ヒープ・gc-stress・doc_default・check-heap は、名前解決・構文解析の展開・テストだけを変え、07-03「四水準の責任と例外」の例外の行に当たらないので対象外とした。

## 5. test-audit の作成時の関門

問いの文は `r10a/detail.md` の第 4.0 節のとおりに写す。

### 5.1 `resolve::tests::range_parameter_resolves_in_trait_method`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。型クラスのメソッドの宣言が範囲パラメータを宣言でき、その引数の型と `uses` の範囲の位置の名前が、メソッド自身の `RangeParam` の束縛へ解けること。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。`signature` の `allow_range` を偽にする、型クラスのメソッドの所有者をメソッドのノードではなく型クラスのノードにする、範囲パラメータの束縛の番号をメソッドの署名の外へ漏らす、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。`range_parameter_is_rejected_on_data` がメソッドの範囲パラメータを拒否として確かめていただけで、受理と参照先を確かめるテストが無かった。トップレベルの関数の受理（`range_parameter_resolves_in_scoped_type_and_effect`）はメソッドの所有者を見ない。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要さない。クレート内の公開の入口 `resolve` と本物の読み込み・構文解析だけを使う。

### 5.2 `resolve::tests::range_parameter_resolves_in_impl_method`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。`implement` のメソッドの定義が範囲パラメータを宣言でき、その引数の型と `uses` の範囲の位置の名前が、実装のメソッド自身の `RangeParam` の束縛へ解けること。
2. どんな現実的な退行があれば、そのテストは失敗するのか。実装のメソッドの署名を型クラスのメソッドの所有者へ解く、実装の頭の拒否をメソッドの署名まで広げる、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。実装のメソッドの型パラメータの所有者を確かめるテスト（`type_and_effect_parameter_numbers_have_separate_indices_and_owners`）は型とエフェクトのパラメータだけを見ており、範囲パラメータを見ていなかった。
4. 本番のコードが必要としない差し込み口を要するか。要さない。5.1 と同じ入口だけを使う。

### 5.3 `resolve::tests::range_parameter_resolves_in_effect_operation`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。利用者のエフェクトの操作の宣言が範囲パラメータを宣言でき、その引数の型の範囲の位置の名前が、操作自身の `RangeParam` の束縛へ解けること。構文解析器が操作の範囲パラメータを捨てないこと。
2. どんな現実的な退行があれば、そのテストは失敗するのか。構文解析器が操作の範囲パラメータを `E0510` で捨てる、`signature` の `allow_range` を偽にする、操作の所有者をエフェクトのノードにする、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。操作の型パラメータを確かめるテストは、型構成子・エフェクト変数・`uses` の拒否だけを見ており、範囲パラメータの受理を見ていなかった。名前解決のテストも操作の範囲パラメータを見ていなかった。
4. 本番のコードが必要としない差し込み口を要するか。要さない。5.1 と同じ入口だけを使う。

### 5.4 `resolve::tests::range_parameter_is_rejected_on_impl_head`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。`implement` の頭の範囲パラメータが E0345 で拒否され、主な位置が宣言した名前になること。
2. どんな現実的な退行があれば、そのテストは失敗するのか。`allow_range` を実装の頭で真にする、頭の拒否を外してメソッドと同じ所有者の扱いにする、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。`range_parameter_is_rejected_on_data` が実装の頭の行を持っていたが、その行をメソッドの受理の追加に合わせて移す必要があった。移した先で、実装の頭だけを独立に確かめる。
4. 本番のコードが必要としない差し込み口を要するか。要さない。5.1 と同じ入口だけを使う。

### 5.5 `resolve::tests::range_parameter_is_rejected_on_data`（行を変えたテスト）

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。data と record の頭の範囲パラメータが E0345 で拒否され、主な位置が宣言した名前になること。
2. どんな現実的な退行があれば、そのテストは失敗するのか。`allow_range` を data・record で真にする、E0345 の位置を変える、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。data の拒否は CLI のゴールデン（`refinement-r5-range-parameter-on-data-rejected`）でも見ているが、record の拒否と、名前解決の出力の位置を単体で見るテストはここだけである。
4. 本番のコードが必要としない差し込み口を要するか。要さない。5.1 と同じ入口だけを使う。

## 6. 共通の指示の grep

`git diff 103c2a43e5700ead117595b04fdda1430cd7a27d -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'` の出力は次の 6 行である。

```
+        .expect("the range parameter is not declared");
+    let uses = method.uses.as_ref().expect("expected uses");
+    let args = effect.args.as_ref().expect("expected range args");
+        .expect("the range parameter is not declared");
+    let uses = f.uses.as_ref().expect("expected uses");
+    let args = effect.args.as_ref().expect("expected range args");
```

6 行はすべて `crates/benitoite/src/resolve/tests.rs` の `#[cfg(test)]` のテストのモジュールの中にあり、テストの準備と失敗の報告に使う。本番のコードには無い。`as` の変換の行は無い。

## 7. 計画からのずれ

1. **`crates/benitoite/src/syntax/parser/effects.rs` を変えた。** 単位の行の「触るファイル」には無い。しかし、操作の宣言の範囲パラメータは、この単位の完了条件を満たすには構文解析器を通す必要があった。今の構文解析器は、操作の型パラメータの並びから `TypeParamKind::Range` を `E0510`（invalid effect operation declaration）で捨てていた（R10a.08 で置いた断り）。そのため、`range_parameter_resolves_in_effect_operation` は名前解決まで届かない。捨てるのをやめたのは `Range` の腕だけで、エフェクト変数・型構成子・`uses` の拒否（`E0510`）は変えていない。範囲パラメータの構文そのものは既にあり、新しく書ける形を足したのではなく、2026-11-09 の決定に合わせて受理の集合を直した。
2. **E0345 の説明を変えた結果、ゴールデンの `.diag.json` と生成物の `diagnostics.md` を変えた。** 新しい符号は足していない。E0345 の短い説明は診断のラベルの文字列でもあるので、`testdata/names/refinement-r5-range-parameter-on-data-rejected.diag.json` のラベルを同じ文に直した。`diagnostics.md` は `gen_skill` で作り直し、E0345 の 2 行だけが変わった。
3. **`range_parameter_is_rejected_on_data` の行を変えた。** メソッドの行は受理に変わるので外し、実装の頭の行は `range_parameter_is_rejected_on_impl_head` へ移した。data と record の行は残した。
4. **`trait` の頭は E0345 ではなく構文解析の E0201 で拒否される。** `trait C[range R: path]` を書くと、構文解析器が型パラメータを期待して `expected a type parameter, found \`range\``（E0201）にする。受理されないので漏れは無いが、設計の「`trait` の頭では E0473（今の E0345）」という前提とは診断が違う。テストは完了条件の `range_parameter_is_rejected_on_impl_head` にだけ置き、`trait` の頭の行は足していない。
5. **設計書は変えていない。** 単位の「触るファイル」に設計書が無く、R10a-G の各単位が実装に合わせて設計書を改める分担だからである。改訂が要る箇所は第 8 節に挙げる。

## 8. 申し送り

- **設計書の改訂。** 範囲パラメータを書ける宣言の集合が変わったので、`01-02`（宣言の構文）、`01-06`（型クラスのメソッドと実装の照合）、`01-07`（範囲パラメータを書ける宣言）、`01-12`（核の `MethSig.rkinds`・`OpDecl.rkinds` に対応する写し）、`02-04`（宣言の検査と範囲引数の解決）、`02-05`（メソッドと操作の署名の扱い）、用語集の「範囲変数」の行（今は「利用者は宣言できず」と書く）を、R10a-G の各単位で実装に合わせて改める必要がある。E0345 の説明はこの単位で直した。
- **R10a.21m への申し送り。** 名前解決の受理の集合は、型クラスのメソッド・実装のメソッド・エフェクトの操作を含む。`range_signatures` にこの三つを載せ、実装のメソッドの範囲パラメータの個数・種類・順の照合（E0711）を足すのは .21m である。操作の宣言は `uses` を持たないので、範囲パラメータを `uses` に置く形は構文解析器の段で既に作れない。
- **型検査の今の振る舞い。** この単位の後、`cargo run -p benitoite -- check`（またはビルドした CLI の `check`）は、メソッドの範囲パラメータの宣言、実装のメソッドの宣言、操作の宣言と操作の呼び出しを、終了状態 0 で受理する。型検査の `Decls::parameters` は既に `TypeParamKind::Range` を `scope.ranges` に積むので、署名の範囲の位置は範囲の変数として形成される。ただし、実装の照合（.21m）・呼び出しごとの具体化（.27m）・節の剛な範囲の変数（.27n）・IR（.29m）はまだ無い。この単位では型検査を変えていない。受理の意味を .21m 以降で確かめる必要がある。
- **操作の宣言の範囲パラメータを捨てていた断りは、この単位で外した。** 設計の第 5.1 節は「操作の宣言は `signature` を経て `type_parameters` に入り、今は E0473 になる」と書くが、実際はその手前の構文解析器が E0510 で捨てていた。計画の前提と実装が食い違っていたので、次回の計画の改訂で直すのがよい。
- **作業末の `scripts/check.sh --level work` は未実行である。** 取りまとめが、`--base 103c2a43e5700ead117595b04fdda1430cd7a27d --test golden --test scoped_calls --test scope_annotations`（および関係する統合テスト）で一度実行する。
- **この単位の結果は本ファイルにだけ置いた。** `r10a.15`・`r10a.16`・`r10a.16a` の `results.md` は書き換えていない。

## 取りまとめの確かめと判断

- 差分の確かめ: `allow_range` を真にして `type_parameters` を呼ぶのは、`signature` を経る四つの腕（トップレベルの関数・型クラスのメソッド・実装のメソッド・エフェクトの操作）と型の別名だけである。data・record・型クラスの頭・実装の頭は偽のままで、外部の型（`Item::ExternalType`）は型パラメータを持たない。構文解析器の変更は `TypeParamKind::Range` の腕だけで、エフェクト変数・型構成子・`uses` の E0510 は残る。E0510 を期待する既存のテストとゴールデンは無かった。
- 計画のずれ 1 の判断: 計画の第5.1節は、操作の範囲パラメータが構文解析器で E0510 になることを見落としていた。2026-11-09 の決定（Q1〜Q4）は操作に範囲パラメータを書けるとしたので、構文解析器を直したのは決定の範囲に収まると判断した。
- 取り込みの判断（設計者の不在中の委任により推す案で決めた）: この単位の後、型検査はメソッドと操作の範囲パラメータを、照合・呼び出しごとの具体化・節の剛な範囲の変数が無いまま受理する（第8節）。この中間の状態を san_benito に入れないよう、R10a-G の 5 単位は統合の枝 `m014/r10a-g` に積み、5 単位が揃い段のレビューを終えてから san_benito へ取り込む。

## 作業末の検査（取りまとめ）

| 項目 | 内容 |
|---|---|
| 基準のコミット | `103c2a43e`（LMR の受け入れの記録の取り込み） |
| コマンド | `scripts/check.sh --level work --base 103c2a43e5700ead117595b04fdda1430cd7a27d --test golden --test scoped_calls --test scope_annotations` |
| 選ばれた単位 | fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally |
| 終了状態 | 0（`selected checks passed`） |
| 件数 | lib 1648 件成功・31 件 ignored。統合テスト 3 本（2・18・34 件）は全て成功 |
| 外側の時間 | 184 秒 |
