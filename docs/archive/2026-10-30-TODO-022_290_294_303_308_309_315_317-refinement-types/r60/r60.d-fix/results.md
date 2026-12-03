# R60.D-fix 群 D のレビューの処置

基準 B_WORK は `d674871cef8af0b02a5aedc00979f449d1d99d28`、作業ブランチは `m014/r60.d-fix` である。レビューと処置の文書は作業木になかったため、`git show 91cd94c42:<改造>/reviews/RV-R60.D{,-handling}.md` で読んだ。git の書き込み操作は行っていない。

## 所見ごとの処置

パスは `crates/benitoite/` からの相対パスである。

| 所見 | 変更 |
|---|---|
| 中-2・軽-3 | `src/syntax/ast.rs` の `AliasDecl::accepts_scope_group` を `src/resolve/scope.rs` の `type_scope` と `src/typeck/decls.rs` の `alias_type` から呼ぶ。型パラメータが一つ以上あり、すべて範囲パラメータで、値パラメータがない場合に群の経路を使う。`take_alias_argument` と `normalize_alias_argument` で、宣言順に path・host を一要素、endpoint を二要素、範囲変数を一要素として扱う。単一の閉じた範囲は、名前解決が従来と同じく注釈ノードに対応する範囲の表にも残す。型検査は字句の数でなく区切った範囲の数を数える |
| 中-3 | `tests/desugar_export/exchange.rs` の `interval_definitions` で、引数・結果・本体を書く前に定義の署名から範囲文脈を設定する。範囲変数を `rvar` として既存の `atom_order::sort` に渡す。宣言にない範囲を補ったり、原子を除いたりしない。`tests/desugar_export.rs` の `export_alias_range_review_shapes` で表層・コア・区間の材料の原子列を照合した |
| 軽-1 | `src/resolve/scope.rs` の `alias_scope_group` と `scope_error_expected`、`src/resolve/text.rs`、`src/diag/codes.rs` を変更した。余りの主文は `one scope argument per range parameter` を期待とし、最後の宣言を指す注記は残す。endpoint の変数の直後に余ったポートには、変数が端点全体を表すという注記を加えた。`skill/references/diagnostics.md` は生成し直した |
| 軽-2 | `testdata/types/alias-range-group-wrong-kind.*` で、endpoint の位置に path の変数を書いたときの E0520、変数の使用位置、宣言位置と種類の注記、修正案を固定した。種類の検査そのものは変更していない |
| 軽-4 | `testdata/fmt/range-parameters.{bnt,formatted}` に、複数範囲の一行と複数行の適用、単一 host・endpoint の適用を足した。フォーマッタ本体は変更していない |
| 軽-6 | 単一・複数の別名に IPv4 射影の endpoint を渡し、元のホスト文字列を指す W0405 一件で通常は受理し、`--deny-warnings` で同じ符号の一件を誤りに昇格することを確かめた。R60.09 からの申し送りはこれで確認済みである |
| 情報 3 | `new_syntax_forms_keep_the_ast` は、字句の列の一致だけでは見つからない AST の差（ドキュメントコメントの結び付きなど）を位置を除いて照合するため、残す |

範囲の代数、`map_ranges_ty`、エフェクトの検査、公開の型と関数名、交換形式の版は変えていない。中-1 の設計書の反映と軽-5 の short は取りまとめの受け持ちである。

## 受理と診断の差分

受理に変わるのは、範囲パラメータだけを一つ宣言した別名に、幅の合う閉じた host または endpoint を渡す形である。個別入力の `benitoite check --diagnostics=json <入力>` で基準と変更後の終了状態・診断符号・重大度の列を比較した。

| 適用 | 基準 | 変更後 |
|---|---|---|
| `H1["api.example.com"]` | 終了 2、E0520 | 終了 0、診断なし |
| `Ep["api.example.com", 443]`、`Ep["api.example.com", 80..81]` | 各終了 2、E0410 | 各終了 0、診断なし |
| `Ep["::ffff:192.0.2.1", 80]` | 終了 2、W0405、E0410 | 終了 0、W0405 一件 |
| `Dir[R, "/data/**"]`（`R: path`） | 終了 2、E0410 | 終了 2、余りの E0520。受理・拒否は不変 |

対照 45 件は、ソース名に `alias`、`scope` または `range` を含む `testdata/types/` の 31 件（上表と重複する `alias-range-group-single.bnt` を除く）と、別々に作った 14 件である。後者では単一 path の絶対形・起点付き・`{secrets}`・不正な形、単一 endpoint の変数・異なる種類・不足・余り、型パラメータまたは値パラメータと混ぜた別名それぞれの閉じた範囲と名前だけの適用、複数範囲での名前だけの適用と IPv4 射影を比較した。45 件すべてで終了状態と符号・重大度の列が一致した。新しい `single-width` では不足と余りの二件とも E0520 のままで、各範囲パラメータを指す注記が付くことを確かめた。

W0405 の入力は、`alias-range-group-single.bnt` の `Ep` と `alias-range-group-path-endpoint.bnt` の `Api` の閉じた endpoint をそれぞれ `"::ffff:192.0.2.1", 80` とした形である。実 CLI の局所入力では、`Ep` の `probe` の引数を `f: Ep["::ffff:192.0.2.1", 80]`、`Api` に相当する複数範囲の別名の引数を `f: Other["/data/**", "::ffff:192.0.2.1", 80]` とした。通常の `check --diagnostics=json` は双方で終了 0、W0405 は一件で、主な位置のバイト列は引用符込みの `"::ffff:192.0.2.1"` と一致した。`--deny-warnings` は双方で終了 2、W0405 一件で、重大度は `error`、昇格の注記付きであった。

### ゴールデンの差分と期待の証拠

範囲を `BENITOITE_GOLDEN_FILTER=alias-range-group` に絞って `BENITOITE_BLESS=1` で診断を作り直した。既存の差分は `too-many` の主文一件だけで、符号・件数・位置・注記は不変である。新規の診断は三ファイル、四件である。全件の位置・文・注記を入力と突き合わせた。整形の期待は 06-03 の字句の間の空白と字下げの規則から先に記述し、基準の CLI でも一致と `fmt --check` の終了 0 を確かめた。無関係なファイルの変更・削除は 0 件である。

以下のパスは `crates/benitoite/testdata/` からの相対パスである。`.mode` は新規五件とも `check` である。

| パス | 旧バイト数 | 旧 SHA-256 | 新バイト数 | 新 SHA-256 |
|---|---:|---|---:|---|
| `types/alias-range-group-endpoint-variable-port.diag.json` | — | — | 556 | `489317aa095353293e4f0a66e3f67785bb4a7b5f35eca2b6cb9c1a6ddbe84c75` |
| `types/alias-range-group-single-width.diag.json` | — | — | 1004 | `9e947f9b5a4ff783dd92b6303475593d3609becdc5f05501c3bc452132c017af` |
| `types/alias-range-group-too-many.diag.json` | 504 | `d954fa08583475464a01f9404167889a1f0d4a016d5b7f8227bd1c6ccd373603` | 497 | `329ea5dc088bae56ee0084783efa32117b54c7a92590477d2c4998e8757e50d0` |
| `types/alias-range-group-wrong-kind.diag.json` | — | — | 726 | `90640e19be5f471de47657eea436e4d1a1484d6b6f0b85929466b22e1aa9e55e` |
| `fmt/range-parameters.formatted` | 1287 | `1864ed9acec708df67655c0ff7ea0f686f9d4a4146d56719f62df9385d41b569` | 1705 | `c7bf4773b3c077a32915457b2203e8d0dbf0b927e58c6c7aaf9b1dd521811bec` |
| `types/alias-range-group-{effects,single}.exit`（各ファイル） | — | — | 2 | `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa` |
| `types/alias-range-group-{endpoint-variable-port,single-width,wrong-kind}.exit`（各ファイル） | — | — | 2 | `53c234e5e8472b6ac51c1ae1cab3fe06fad053beb8ebfd8977b010655bfdd3c3` |

## Lean の実入口と F-CLOSE

名指しの交換の入力は `crates/benitoite/testdata/types/alias-range-group-single.bnt`（単一 host・endpoint・path・範囲変数の四形）と `crates/benitoite/testdata/types/alias-range-group-effects.bnt` である。後者には、直接記述した効果、名前だけの別名の適用、変数と閉じた endpoint が混在する別名の適用、範囲変数の原子二つと閉じた endpoint の原子が混在する適用、原子が一つだけの直接記述と別名による二つの対照を置いた。書き出しで双方の `excluded: []` を確認した。単一 host は本体でそのパラメータを使わないため、別名宣言の `rangeParams: ["host"]` と展開後の引数型を照合した。残る三形は表層・コアの範囲添字を、効果の六形は表層・コア・区間の材料の原子列を照合した。

`<repo>` で次を実行すると、`target/r60.d-fix/alias-range-review/` に書き出す。環境変数で出力先を固定する場合は、一試験だけを選ぶ。

```sh
BENITOITE_DESUGAR_DIFF_DIR=target/r60.d-fix/alias-range-review \
  cargo test -p benitoite --test desugar_export export_alias_range_review_shapes -- --exact
```

| 書き出し（出力先からの相対パス） | バイト数 | SHA-256 |
|---|---:|---|
| `alias-range-review-corpus.json` | 23883 | `9f5124be0fa9bd9cda0949aa984e14399236efc77d8d1579da10ada8d12ab54d` |
| `alias-range-review-builtins.json` | 5762 | `0239bdc5461fdc142fe6113cb4b0c1fcd562df9df26eef0e0fba1c53620e30b3` |
| `alias-range-review-stdlib.json` | 58595 | `1eb1000ea0d38d7396611d2b76cd3ef2ab27171876e930c16a2c593f9cd598aa` |
| `alias-range-review-coverage.json` | 193 | `4a862c5d528c1e262a66bb418b1b8a87a5a092913363c281facd9124988f148c` |
| `alias-range-review-interval/interval-material.json` | 18713 | `b96f02b4eb662e32e32e336bfd635a589987b8021a3384fa0d25a89db03cf008` |

Lean の実入口は未実施である。取りまとめは次で定義全体を実入口へ渡す。チェッカーは範囲の群を構文から分け直すのではなく、Rust が展開した型と効果の原子を検査する。二入力を既定と `--proof-steps 100000` で検査し、四回すべてで終了 0 と `result.ok == true` を確かめる。一件でも受理されなければ取り込まない。

```sh
cd formal
lake build surfaceCheck || exit
out=../target/r60.d-fix/alias-range-review
for suffix in single effects; do
  for steps in default 100000; do
    set --
    if [ "$steps" != default ]; then set -- --proof-steps "$steps"; fi
    report="$out/surface-$suffix-$steps.json"
    .lake/build/bin/surfaceCheck "$out/alias-range-review-corpus.json" \
      "$out/alias-range-review-builtins.json" "$out/alias-range-review-stdlib.json" \
      golden "alias-range-group-$suffix.bnt" "$report" "$@" || exit
    jq -e '.result.ok == true and .unknownBuiltins == []' "$report" || exit
  done
done
```

F-CLOSE の入力に次の五件を追加候補として渡す。全件書き出しの `group` は `golden`、`name` と拒否の `rustDiagnostic.location.source` は `testdata/types/alias-range-group-<形>.bnt` である（上の局所書き出しは末尾名で指定する）。`rustDiagnostic` には先頭の誤り一件が入る。

| 形 | 渡す期待 |
|---|---|
| `single`・`effects` | 受理を局所の Rust 書き出しで確認済み。表層比較に加え、`effects` は区間の材料に、変数を含む原子列を持つ定義を含む |
| `wrong-kind` | E0520、範囲変数の位置 `237..238`。宣言位置は `209..210` |
| `endpoint-variable-port` | E0520、群の位置 `224..244` |
| `single-width` | E0520、最初の群の位置 `246..265`。二件目の E0520 は `313..353` |

`exchange-manifest.json`・`routing-manifest.json`・承認済みの期待への登録と F-CLOSE の比較は未実施であり、.21・.23 と K10 に引き継ぐ。既存の `too-many` の診断の証拠の再固定には上のハッシュを使う。区間の材料では範囲変数を持つ既存入力も定義の範囲文脈で書き出すため、除外の内訳は全件の書き出しで照合する。局所の `range-selection-waits.bnt` では、宣言済みの変数を持つ `.size` が除外から比較対象に移り、`.main` の `outsideRangeVariable` は残った。

## テスト追加時の四つの問い

1. CLI の正負の golden は受理・拒否と診断の位置・内容を守る。fmt の golden は整形結果の空白・改行・字下げを守る。交換の試験は、区間・表層・コアに渡す原子列と展開済みの範囲添字の契約を守る。
2. 単一 host の拒否、endpoint の字句数の過大計上、余りの見落とし、群の変数の種類の取り違え、整形の字下げの変化、区間での範囲文脈の欠落や原子の消失で失敗する。基準の CLI で単一 host・endpoint の失敗と幅の注記の欠落を確認した。基準の交換試験では `order effect atoms: "missing atom field rvar"` で失敗した。
3. 既存の群の golden は複数範囲の区切りの受理と個数の拒否を守るが、単一 host・endpoint と群の種類違いを扱っていなかった。種類違いの診断は基準から正しく、新しい golden はその保持を検査する。既存の整形の性質は字下げの期待を固定しない。CLI の受理だけでは、区間の材料の欠落や、展開済みの型・効果の添字の取り違えは分からない。既存の `export_alias_range_groups` は原子の並びを持たない。
4. 本番用の公開範囲を拡張する差し込み口、フラグ、テストダブルは設けていない。実 CLI、既存のゴールデン実行器と `CorpusStream` を使った。

## 実装と検査の差分

`resolve::tests::alias_closed_range_argument_is_accepted` は、初回に単一 path の閉じた範囲が名前解決の表から消えたことを検出した。名前解決で妥当と確かめた単一の閉じた範囲を表にも残すことで、既存のテストを変更せずに通した。

`desugar_export` の初回の全件では、宣言の範囲文脈を渡す変更により、区間から宣言済みの範囲変数を除く旧期待二件が失敗した。`export_preserves_range_parameter_context` は区間でも宣言内の変数を `rvar: 0` として残すことを確認する。`tests/desugar_export/interval.rs` の `export_interval_manifest` は、`range-selection-waits.bnt` の `.size` と `.main` の列挙を保ち、`.main` だけが従来の理由と本体の名前で除外されることを確認する。二回目は大きな区間の材料全件を試験から読み直して JSON の再帰上限に達したため、列挙と除外は既に読む区間の要約で照合し、添字は `export_preserves_range_parameter_context` で確かめた。生成した判定関数の除外や、範囲パラメータがない定義の書き出しが変わらないことの確認は残した。

既存の試験の削除はない。本番の Rust は追加 73 行・削除 45 行、交換の試験と道具の Rust は追加 167 行・削除 12 行、ゴールデンの入力と期待は追加 124 行・削除 1 行である。

```sh
git diff d674871cef8af0b02a5aedc00979f449d1d99d28 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

上の検索は出力なし（grep 終了 1）。`git diff --check` は終了 0。

## 局所検査

`cargo` はオフラインで実行した。表の時間は外側の実測である。失敗からの修正で古くなった局所検査は再実行した。

| コマンド | 終了・時間 | 出力 |
|---|---|---|
| `cargo test -p benitoite --lib resolve::tests` | 0、3.09 秒 | `69 passed; 0 failed; 0 ignored; 2138 filtered out` |
| `cargo test -p benitoite --lib alias` | 0、5.64 秒 | `30 passed; 0 failed; 0 ignored; 2177 filtered out` |
| `cargo test -p benitoite --lib cli::tools::formatter::tests::new_syntax_forms_keep_the_ast` | 0、0.11 秒 | `1 passed; 0 failed; 0 ignored; 2206 filtered out` |
| `cargo test -p benitoite --test golden -- --nocapture` | 101、86.38 秒 | `golden: 938 cases`、差分比較 296 件一致、`check mode core IR: 83 matched`、`formatter properties: 753 checked, 115 excluded`、`1 passed; 1 failed`（下記） |
| `cargo test -p benitoite --test scope_annotations` | 0、7.95 秒 | `20 passed; 0 failed; 0 ignored` |
| `cargo test -p benitoite --test desugar_export` | 0、58.36 秒 | `102 passed; 0 failed; 4 ignored`。`export_interval_manifest`、`export_preserves_range_parameter_context`、`export_alias_range_review_shapes` は成功 |
| `cargo test -p benitoite --test fmt_command` | 0、1.65 秒 | `23 passed; 0 failed; 0 ignored` |
| `cargo test -p benitoite --test cli_process` | 0、20.89 秒 | `57 passed; 0 failed; 0 ignored` |
| `cargo test -p benitoite --lib` | 101、129.83 秒 | `2167 passed; 6 failed; 34 ignored`（下記） |
| `cargo build -p benitoite --all-targets` | 0、24.82 秒 | ``Finished `dev` profile``。その後に変更した区間の試験は `--test desugar_export` で再ビルドした |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0、41.91 秒 | ``Finished `dev` profile``、警告なし |
| `cargo clippy -p benitoite --test desugar_export -- -D warnings` | 0、1.22 秒 | 最後に変更した区間の試験とその道具を再確認。警告なし |
| `cargo fmt --all -- --check` | 0、9.78 秒 | 整形の差分なし |
| `cargo run -p benitoite --example gen_skill` | 0、0.73 秒 | `wrote …/skill/references/diagnostics.md`。E0520 の注記と説明以外の生成物は不変 |
| `BENITOITE_BLESS=1 BENITOITE_GOLDEN_FILTER=alias-range-group cargo test -p benitoite --test golden golden_suite -- --exact --nocapture` | 0、5.22 秒 | `golden: 10 cases`、`check mode core IR: 5 matched`、`formatter properties: 10 checked, 0 excluded` |
| `BENITOITE_DESUGAR_DIFF_DIR=target/r60.d-fix/alias-range-review cargo test -p benitoite --test desugar_export export_alias_range_review_shapes -- --exact` | 0、3.47 秒 | `test export_alias_range_review_shapes ... ok`。修正後の再確認（出力先 `target/r60.d-fix/alias-range-review-verified`、3.89 秒）も終了 0 で全出力がバイト単位で一致 |
| `python3 target/r60.d-fix/probes/compare.py`（局所の比較用の台本） | 0 | `45 controls match in exit status and code/severity sequence`。変更版の再ビルド後も同じ出力 |

golden の不一致は sandbox の既知の失敗だけであった。`network/` の `address-in-use`、`redirect`、`respond-twice`、`routes-and-post`、`status-above-range`、`status-below-range`、`status-informational`、`todo194-json-parse-server`、`todo198-cancelled-accept-reregisters`、`unanswered-exchange` の十件が Direct・Request とも `Operation not permitted (os error 1)` になった。lib も sandbox の既知の失敗だけで、`runtime::io::http::tests` の六件がソケットの準備または接続で `Operation not permitted` になった。どちらも試験や期待は変えていない。

## 計画からのずれと申し送り

取りまとめの指定に従い、単位の work と形式化の実入口はここでは実行していない。中-2 の受理の広がりと幅の不一致の診断は設計者の答えの範囲であり、取り込みの条件は `surfaceCheck` による同じ二入力の受理である。最大常駐量は未取得（計画上の非採取）。

| 残りの手順 | 見込み | 担当・受け入れ |
|---|---|---|
| Lean の `surfaceCheck` で書き出した二入力を既定・`--proof-steps 100000` で検査 | 書き出しの再実行と Lean のビルドの時間は不明 | 取りまとめ。実入口の実行は未実施。一件でも不受理なら取り込まない |
| `scripts/check.sh --level work --base <B_WORK> --test golden --test scope_annotations --test desugar_export --test fmt_command --test cli_process` で既定 lib 全件・関係する統合・clippy・fmt・コード規約・生成物・仕様の集計を確認 | 参考として R60.18 の work は 430 秒。今回の別機の時間は不明 | 取りまとめ。作業末の work は未実施 |
| 処置と検査結果のレビュー、取り込み | 不明 | 取りまとめ。R60.09 の W0405 の申し送りの閉じを群 D の集約に反映する |
| 群 D の short | 標本採取は 15 分以内、二版のビルドは不明 | 取りまとめ。取り込み後に実施 |
| 設計書の反映、F-CLOSE の入力登録・比較 | 不明 | .22 は 02-04 の範囲の数え方、01-06 の別名の型引数の個数、E0520 の注記を扱う。.21・.23・K10 は上の入力と期待を扱う。全比較は未実施 |
