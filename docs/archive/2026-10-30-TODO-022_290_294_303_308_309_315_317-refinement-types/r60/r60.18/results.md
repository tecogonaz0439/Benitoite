# R60.18 複数の範囲パラメータを持つ別名の実引数

基準 B_WORK は `40dc61b58ddac1d7bde190c99d88db55022148bf`、作業ブランチは `m014/r60.18` である。[単位の定義](../units.md) と [J-R60-5 の案 A](../detail.md#j-r60-5-複数の範囲パラメータを持つ別名へ閉じた範囲の群を渡す形を受理するか書ける形) に従い、取りまとめの補足で指定された局所検査を行った。git の書き込み操作は行っていない。

## 実装と変更ファイル

| ファイル（`crates/benitoite/` からの相対パス） | 変更 |
|---|---|
| `src/resolve/scope.rs` | 別名が宣言した順に、path と host は一要素、endpoint はホストとポートの二要素、範囲変数はどの種類でも一要素として区切る。閉じた範囲の構文を検査し、名前は範囲パラメータの束縛へ解く。不足と余りは E0520 にし、該当する宣言を注記する |
| `src/typeck/decls.rs` | 同じ区切りを使い、閉じた範囲または呼出し側の範囲変数として別名本体に同時置換する。変数の種類と区間の消費を検査する。型引数の数に数える単位は字句ではなく、解決済みの範囲の実引数である |
| `src/diag/codes.rs`、`skill/references/diagnostics.md` | E0520 に注記二つと説明を追加し、生成 Skill を再生成した |
| `testdata/types/alias-range-group-*` | ゴールデンの入力・方式・終了状態を五組追加した。拒否二組に診断の期待も追加した |
| `tests/desugar_export.rs` | 既存の別名書き出しと同じ `export` を使い、五入力の表層・コアの添字または拒否の符号を照合する試験を追加した |

構文解析、公開署名、交換形式、比較の台本の引数は変えていない。範囲パラメータ以外の型引数や値引数も必要とする別名の適用は、この単位では広げない。構文解析が範囲の群を読む経路は、型引数や値引数を同時に渡せないためである。一つの範囲パラメータを持つ別名と、名前だけの実引数を持つ別名は従来の経路を使う。

## 完了条件と基準との差

下表の入力はいずれも `crates/benitoite/testdata/types/alias-range-group-<形>.bnt` である。基準の `cargo build -p benitoite --bin benitoite` は終了 0（ビルド 1 分 7 秒）。その CLI の `check` は五つとも終了 2、E0520 一件であった。

| 形 | 適用の例 | 変更後の観測 |
|---|---|---|
| `path-endpoint` | `Api["/data/**", "api.example.com", 443]` | 終了 0。表層とコアで、パスの木と端点の範囲が別の添字に入る |
| `two-endpoints` | `Relay["source.example.com", 80..81, "target.example.com", 443]` | 終了 0。二つの端点でホストとポートを取り違えない |
| `mixed` | `Api[R, "/data/**"]`（`R` は endpoint） | 終了 0。最初の一要素は endpoint の変数であり、次のパスを消費しない |
| `too-few` | `Api["/data/**", "api.example.com"]` | 終了 2。E0520 一件で `E: endpoint` の必要な要素を注記する |
| `too-many` | `Api["/data/**", "api.example.com", 443, "/extra"]` | 終了 2。E0520 一件で `E: endpoint` の後に余りがあると注記する |

基準と変更後の CLI で対照例も検査した。単一 path と名前だけの複数範囲は終了 0、単一 endpoint は E0410、単一 host と型引数・値引数も必要な別名の群は E0520 のままであり、六例の標準出力・標準エラーはバイト単位で一致した。IPv4 射影の単一 endpoint は W0405 と E0410 の順のままで、入出力は同じである。複数範囲の群では、host 文字列と endpoint の組を受理し、IPv4 射影を持つ閉じた endpoint を含む場合は W0405 一件で受理する。異なる種類の範囲変数を混ぜた対照例では E0520 一件のままで、変更後は型検査が種類の不一致を報告する。これらは局所の `target/debug/benitoite check <入力>` で確かめた。

### ゴールデン診断の差分

`BENITOITE_BLESS=1 BENITOITE_GOLDEN_FILTER=alias-range-group cargo test -p benitoite --test golden -- --nocapture` は終了 0 であった。`golden: 5 cases`、`check mode core IR: 3 matched`、`formatter properties: 5 checked, 0 excluded` と出た。作り直した診断を全件読み、注記の変更は拒否二形だけで、入力の角括弧全体の位置と符号は基準の CLI と同じであることを確かめた。既存のゴールデンの変更・削除は 0 件である。以下の二件は .23 に渡す。

| パス（`crates/benitoite/testdata/types/` からの相対パス） | 旧バイト数・SHA-256 | 新バイト数 | 新 SHA-256 |
|---|---|---:|---|
| `alias-range-group-too-few.diag.json` | なし（新規） | 526 | `27b61407bf3dd990b61f09e2cbeedfade5e0ca5651db98fdc329ac1f57923012` |
| `alias-range-group-too-many.diag.json` | なし（新規） | 504 | `d954fa08583475464a01f9404167889a1f0d4a016d5b7f8227bd1c6ccd373603` |

## Lean の実入口と F-CLOSE への申し送り

交換の書き出しには、上のゴールデン入力五件をそのまま使う。`<repo>` で次を実行する。出力先を固定する環境変数は、この試験だけを選ぶときに指定する。

```sh
BENITOITE_DESUGAR_DIFF_DIR=target/r60.18/alias-range-groups-final \
  cargo test -p benitoite --test desugar_export export_alias_range_groups -- --exact
```

出力先は `target/r60.18/alias-range-groups-final/` である。Rust では `test export_alias_range_groups ... ok` と出た。正の三件は交換の対象外になった定義がなく、`probe` の表層とコアの二つの範囲添字を入力から定めた期待と照合した。

| 書き出し | バイト数 | SHA-256 |
|---|---:|---|
| `alias-range-groups-corpus.json` | 19503 | `bcc9a79473b738051258a487205d7f3c851f42b26b0f11380b432e95fbed5cbb` |
| `alias-range-groups-builtins.json` | 5878 | `44eacd2501d778f0f5441bf186e0d3e9dc3355376852c3b2525c6a705ab89bc9` |
| `alias-range-groups-stdlib.json` | 80806 | `f0ddff3df87b34a40e49f607df9030b1809ccf046d0193b3b47bb5001bec137b` |
| `alias-range-groups-coverage.json` | 460 | `d10854747f1ac1052307025da75f442d1dcd743c2947506364aa196b080f6529` |

Lean の実入口による受理の確認は未実施である。取りまとめは次のとおり、正の三件を一入力ずつ既存の `surfaceCheck` に渡す。実入口が一件でも受理しなければこの単位を取り込まない。

```sh
cd formal
out=../target/r60.18/alias-range-groups-final
for suffix in path-endpoint two-endpoints mixed; do
  lake exe surfaceCheck "$out/alias-range-groups-corpus.json" \
    "$out/alias-range-groups-builtins.json" "$out/alias-range-groups-stdlib.json" \
    golden "alias-range-group-$suffix.bnt" "$out/surface-$suffix.json" || exit
done
```

F-CLOSE の表層比較に五入力を追加候補として渡す。正の三件は `excluded: []` の受理入力である。負の二件は `rustDiagnostic.code: E0520`、開始オフセット 209、終了オフセットは `too-few` が 240、`too-many` が 255 である。負の二件の期待には上の診断の証拠を使う。交換の `group` は `golden`、`name` と診断位置の `source` はファイルの末尾名である。`exchange-manifest.json`・`routing-manifest.json`・承認済みの期待への登録と F-CLOSE の比較は未実施であり、.21・.23 と K10 へ引き継ぐ。

## テスト追加時の四つの問い

1. ゴールデンは実 CLI の受理・拒否、E0520 の符号と注記、整形後の意味の保持を守る。交換の試験は、表層とコアに書き出す各範囲の位置と内容、および拒否入力の `rustDiagnostic` を守る。
2. 字句数をそのまま型引数の数に使う、endpoint の範囲変数が隣の要素を消費する、同じ種類の端点を入れ替える、余りを捨てる、不足を別の診断で断る、という退行で失敗する。
3. 既存例は一つの閉じた path または名前だけを渡すか、別名宣言を書き出す。複数の範囲の区切りは検査していない。受理と注記は CLI のゴールデンでのみ固定し、交換の試験ではゴールデン出力に含まれない添字と拒否の交換欄を照合する。基準の CLI では正の三件が E0520 になった。
4. 公開範囲を拡張する差し込み口やテストダブルは使っていない。実 CLI と既存の `CorpusStream` を使う。

## 局所検査

| コマンド | 終了・外側の時間 | 出力または確認した内容 |
|---|---|---|
| `cargo test -p benitoite --lib resolve::tests` | 0（テスト 1.76 秒） | `69 passed; 0 failed; 0 ignored; 2133 filtered out` |
| `cargo test -p benitoite --test golden -- --nocapture` | 101、89.48 秒 | `golden: 933 cases`、差分比較 296 件一致、`check mode core IR: 81 matched`、整形の性質 748 件。`1 passed; 1 failed`（次段落） |
| `cargo test -p benitoite --test scope_annotations` | 0、5.23 秒 | `20 passed; 0 failed; 0 ignored` |
| `cargo test -p benitoite --test desugar_export` | 0、70.34 秒（再確認） | `101 passed; 0 failed; 4 ignored`、`test export_alias_range_groups ... ok` |
| `cargo test -p benitoite --lib` | 101、113.15 秒 | `2162 passed; 6 failed; 34 ignored`（次段落） |
| `cargo build -p benitoite --all-targets` | 0、29.62 秒 | ``Finished `dev` profile``、全ターゲットをビルドした |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0、21.09 秒（再確認） | ``Finished `dev` profile``、警告なし |
| `cargo fmt --all -- --check` | 0、4.30 秒（再確認） | 整形の差分なし |
| `cargo run -p benitoite --example gen_skill` | 0 | `wrote …/skill/references/diagnostics.md`。E0520 の説明と二つの注記以外に生成物の差分がないことを確認した |

golden の失敗は sandbox の既知の失敗である。`network/` の `address-in-use`、`redirect`、`respond-twice`、`routes-and-post`、`status-above-range`、`status-below-range`、`status-informational`、`todo194-json-parse-server`、`todo198-cancelled-accept-reregisters`、`unanswered-exchange` の十ケースで、Direct と Request の両方式とも `Operation not permitted (os error 1)` になった。ほかのケースの不一致はなかった。lib の失敗は sandbox の既知の失敗である。`runtime::io::http::tests` の六件で、待受けまたはソケット接続の準備が `Operation not permitted` になった。両検査ともテストや既存の期待を変更していない。

`desugar_export` の初回は `99 passed; 2 failed; 4 ignored`（終了 101、テスト 89.95 秒）であった。新規の試験が交換前の `opaque` を参照していたため、V19 の `opaqueApp` を参照するよう直した。出力先を固定する環境変数を全件に指定したため `exports_deep_external_paths` の入力もほかの試験と同じディレクトリに置かれ、意図しない `x.wasm` と `y.wasm` の組を照合して E1012 と E1006 を出した。環境変数を外した全件と、固定出力先を使った新規一件の両方が通った。

clippy の初回は終了 101（37.32 秒）で、`clone_on_ref_ptr` が `Arc` の複製を指摘した。等価な `Arc::clone` に直し、clippy と fmt を再確認した。新規の golden 五件と書き出し試験も再実行し、どちらも終了 0 で、書き出しの SHA-256 は上表と一致した。

最大常駐量は未取得である。この単位に割り当てられた検査と上限の確認に必要な終了状態・件数・経過時間だけを採った。

## 計画との違いと取り込み条件

- O170 の R60.18 の条件として、正負五形の CLI と整形の性質、正の三形のコア IR を局所検査で確認した。Lean の実入口、作業末の `scripts/check.sh --level work --base 40dc61b58ddac1d7bde190c99d88db55022148bf --test golden --test scope_annotations --test desugar_export` は未実施であり、取りまとめが行う。
- 取りまとめの補足に従い、Lean の実入口を最初に実行する代わりに、入力と交換の書き出しを用意した。実入口が正の三件すべてを受理することが取り込み条件である。
- `git diff 40dc61b58ddac1d7bde190c99d88db55022148bf -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'` は出力なし（grep 終了 1）。
- 本番の Rust は追加 213 行・削除 32 行、交換の試験は 108 行、ゴールデンは 61 行を追加した。既存の試験の削除・弱化はない。


## 取りまとめの検査（別機）

2026-11-27 に mpgz690edgew で行った。作業木は `~/src/benitoite-m014/r618`（`r60int` からの clone に、手元の `m014/r60.18` の bundle を取り込み、HEAD `a6224b9f2b0c8bcefd7e137e6ffa72b717eadb56` を取り出した。bundle の前提 `71a6fec24183f41fa9c1667b340251ab49698f15` は `git bundle verify` で確かめた）である。`target/` は `r617` から、`formal/.lake/` は `r60int` から写した。`formal/` は `71a6fec24` から HEAD まで変わっていない。重いコマンドは `systemd-run --user --scope -q -p MemoryMax=24G -p MemorySwapMax=0` の下で、`CARGO_BUILD_JOBS=4` として走らせた。

### Lean の実入口

前節の手順どおりに交換の書き出しを作り直し、`formal/.lake/build/bin/surfaceCheck`（全比較の名指しの入力と同じ実入口。SHA-256 `4c656b656a94877d6fa9c8a8bd79bf7b8b81540757ba47c6e2c98c73ef0d9879`）に、正の三形を一入力ずつ掛けた。証明の歩数は既定（実効 4096）と、全比較と同じ `--proof-steps 100000` の二通りで走らせた。

| 段 | コマンド | 終了・外側の時間 | 結果 |
|---|---|---|---|
| 書き出し | `BENITOITE_DESUGAR_DIFF_DIR=target/r60.18/alias-range-groups-final cargo test -p benitoite --test desugar_export export_alias_range_groups -- --exact` | 0、53 秒 | `test export_alias_range_groups ... ok`。四つの書き出しのバイト数と SHA-256 は前節の表と一致した |
| 実入口のビルド | `cd formal && lake build surfaceCheck` | 0、1 秒 | `Build completed successfully (2338 jobs)`（写した `.lake` のまま、作り直しなし） |
| `path-endpoint` | `surfaceCheck <corpus> <builtins> <stdlib> golden alias-range-group-path-endpoint.bnt <報告> [--proof-steps 100000]` | 0、0.67 秒・0.66 秒 | 両方とも `"result": {"ok": true}`、`definitions: 2`、`unknownBuiltins: []`、局所解析の停止なし |
| `two-endpoints` | 同上（入力 `alias-range-group-two-endpoints.bnt`） | 0、0.70 秒・0.72 秒 | 両方とも `"result": {"ok": true}`、同上 |
| `mixed` | 同上（入力 `alias-range-group-mixed.bnt`） | 0、0.69 秒・0.70 秒 | 両方とも `"result": {"ok": true}`、同上 |

`<corpus>` などは `target/r60.18/alias-range-groups-final/alias-range-groups-{corpus,builtins,stdlib}.json` である。Lean の実入口は正の三形をすべて受理した。

負の二形は、同じビルドの `target/debug/benitoite check crates/benitoite/testdata/types/alias-range-group-<形>.bnt` で、`too-few`・`too-many` とも終了 2、E0520 一件であった。正の三形は同じ CLI で終了 0 であった。

### 作業末の検査

| コマンド | 終了・外側の時間 | 出力 |
|---|---|---|
| `bash scripts/check.sh --level work --base 40dc61b58ddac1d7bde190c99d88db55022148bf --test golden --test scope_annotations --test desugar_export --dry-run` | 0 | 23 ファイルの変更から fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally を選んだ。`== stop:` はなかった |
| 同じ指定（`--dry-run` なし） | 0、430 秒 | `selected checks passed`。lib は `2169 passed; 0 failed; 34 ignored`、`desugar_export` は `101 passed; 0 failed; 4 ignored`、`golden` は `2 passed; 0 failed`、`scope_annotations` は `20 passed; 0 failed` |

Codex の sandbox で通信の制限のために失敗したゴールデンの `network/` の十ケースと、`runtime::io::http::tests` の六件は、ここでは通った（`golden_suite` が成功し、`runtime::io::http::tests` は 18 件すべて ok）。生の記録は別機の `~/src/benitoite-m014/r618-lean.log`（14566 バイト、SHA-256 `516faa023a26d9b1bd03b340ae42a49ec6583a9ee9ed03e4e68db96187c786c2`）と `r618-work.log`（214495 バイト、SHA-256 `d47c7020333a5829fe6ed5b3157508403e15f00e83a690868a7982f2052aa93e`）である。
