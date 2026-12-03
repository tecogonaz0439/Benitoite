# R50.10 外部宣言と呼出しの交換

基準 B_WORK は `bf89682802d155c9b4d429ba8155fc9860c168a4`、作業ブランチは `m014/r50.10` である。作業ディレクトリを `<repo>` と記す。Git は読み取りのみ行った。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/external/{check,mod}.rs` | Wasmtime の資源型の等号で、同じコンポーネント内の WIT 資源に代表番号を割り当て、`ExternalTypeSpec.resource` に記録する。 |
| `crates/benitoite/tests/desugar_export/external.rs`（新規） | 照合済みの外部宣言、コンポーネントの番号、外部の使用経路を corpus 19 に書く。WIT の変換計画と具体化した型の欄を照合して、位置・経路・借用と所有を求める。 |
| `crates/benitoite/tests/desugar_export/exchange.rs` | 外部の型、表層の名前、核の参照と専用 call を C8〜C10 の形に写す。Rust が生成した外部ラッパーは元の引数をそのまま渡すことを照合し、外部署名の行に対応させる。 |
| `crates/benitoite/tests/desugar_export.rs` | 通常の corpus 書き出しから外部の一括除外を外し、版 19 の書き出しを確認する試験を加える。 |
| 本記録（新規） | 局所の完了条件と検査結果を記録する。 |

## 完了条件

| 項目 | 実行した検査と結果 |
|---|---|
| C8・C10 の名目 ID、成分、資源 | `cargo test -p benitoite --test desugar_export exports_external_declarations_and_calls`。外部型 4 件と関数 3 件を確認した。同じ WIT 資源を指す二つの型宣言は別の名目 ID と同じ成分・資源番号を持つ。同じ成分が公開する別の WIT 資源は資源番号が異なる。同じバイト列を別のパスから読んだ成分には別の番号が付く。 |
| C8・C9 の型・名前・専用 call（O087） | 同試験で型別名が元の外部型 ID を指すこと、外部関数の直接呼出しが表層の `externalName` と核の `externalCall` に同じ関数 ID を持つことを確認した。ソースで関数値として使えるのは Rust が生成する外部ラッパーである。その参照を `externalRef` に写す。生の `ValKind::External` が値の位置に現れた場合は異常とする。 |
| 借用・所有・State と篩（O088 の本単位分） | 同試験で引数位置 0 の借用、`Option.Some` の欄 0 にある結果の所有、両者の State を確認した。資源を使わない関数は空効果で、結果型には整数の篩を保持した。既存の `file_uses_external_declarations_check_the_effective_contract` と lib の `external::check::tests::result_check_plan_keeps_nested_layers` で、ファイルの `uses` を合併した契約と実行時の結果検査計画を確認した。 |
| 旧一括除外の実数 | `cargo test -p benitoite --test desugar_export replay_r5010_old_external_rows -- --exact --nocapture`。`external replay: success=30 rejected=0 abnormal=0`。外部宣言 119 行、比較用の定義 124 件を得た。 |

旧入力の局所試行では `routing-manifest.json` の `excluded == ["external function"]` の 30 行を取り、元のパスと `.mode` で `pipeline::check_path` を呼んだ。検査が成功した行は通常の `export` と `CorpusStream::push/finish` へ渡した。診断コードを持つ通常の Rust の拒否、入口・内部エラー・書き出しの異常は別に数えた。30 件すべてで `excluded=[]`、外部表が非空、定義の `outOfScope` は 0 件だった。四文書の版は corpus 19、builtins/stdlib 10、coverage 8 で、入力の鍵、順序、30 件の数が一致した。試行の補助コードは局所実行の間だけ統合試験に置いた。

初回の試行では、標準の `Pair`・`Triple` の同名の構成子を型の束縛として扱い、照合が 4 入力で失敗した。処理系の照合と同じように構成子から型の束縛を取得し、同じ 30 入力で再実行した。

### Lean の局所確認

ビルド済みの `formal/.lake/build/bin/surfaceCheck` に、追加試験が書いた corpus と二つの表を渡した。コマンドの形は `surfaceCheck <corpus> <builtins> <stdlib> golden external <report>` である。負例は同じ corpus の一欄だけを変更した。

| 入力 | 終了と出力 |
|---|---|
| 元の書き出し | 終了 0、`"result":{"ok":true}`、`"definitions":2` |
| `get` の引数型を未知 ID に差し替え | 終了 2、`unknown external type ID: 4294967295` |
| `get` の借用行を同じ WIT 資源の別の名目 ID に差し替え | 終了 2、`external resource uses mismatch` |
| `make` の結果の所有を借用に差し替え | 終了 2、`external resource uses mismatch` |
| `get` の署名から State を除去 | 終了 2、`external signature effect mismatch` |

## test-audit の作成時の関門

| 試験 | 観察する契約 | 捕まえる退行 | 既存試験で届かない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `exports_external_declarations_and_calls`（追加） | 実コンポーネントを照合した宣言の区別、借用と所有・State・篩、表層と核での関数 ID を corpus 19 で保つ。 | 同一資源の二つの宣言を一つの型にする、同一バイト列の別成分をまとめる、名目型や構成子の経路を落とす、専用 call を通常の app にする。 | 宣言の検査と VM の試験は、交換された表・参照・型を読まない。Lean の既存対照は外部表の行を直接組み立てる。 | 不要。実際の `pipeline::check_path` と `CorpusStream` を使う。 |
| `export_connection_examples`（期待を更新） | 既存の短い接続用の束に `connection-external` とその外部宣言 7 件が入る。 | 束の書き出しで外部入力または宣言行を一括除外する。 | 追加試験は小さな別入力で外部表を調べる。既存の接続用の束ではこの行の所属と件数を独立に確認する。 | 不要。既存の試験入口を使う。 |
| 旧 30 入力の局所試行 | 旧台帳の入力を一つずつ型検査し、既存の通常経路で外部表と定義を出せる。 | ABI の形の一部で書き手が停止する、旧入力の一部が書き出しに回らない。 | 固定入力の短い試験は、既存の WIT の全入力を再走査しない。 | 不要。通常の型検査と書き出しに元入力を渡す。 |

追加試験の初期形を基準の書き手で走らせると、Rust の検査が成功した後に `excluded` が `["external function"]` となり失敗した。変更後の試験は、同じ契約に加えて同一成分の別資源と結果の篩も確認した。

## 局所検査

Rust は `<repo>` で `CARGO_NET_OFFLINE=true` として実行した。

| コマンド | 終了と出力 |
|---|---|
| `cargo test -p benitoite --test desugar_export exports_external_declarations_and_calls -- --exact` | 終了 0、`1 passed; 0 failed`。 |
| `cargo test -p benitoite --test declarations file_uses_external_declarations_check_the_effective_contract -- --exact` | 終了 0、`1 passed; 0 failed`。 |
| `cargo test -p benitoite --no-fail-fast --test desugar_export --test declarations --test verify --test scope_annotations` | 終了 0。順に `84 passed; 0 failed; 2 ignored`、`37 passed; 0 failed; 1 ignored`、`3 passed; 0 failed; 0 ignored`、`20 passed; 0 failed; 0 ignored`。 |
| `cargo test -p benitoite --test desugar_export` | 生の外部 IR を値として書き出す場合に異常とする修正と、Clippy の指摘の修正後にそれぞれ再検査した。各回とも終了 0、`84 passed; 0 failed; 2 ignored`。 |
| `cargo test -p benitoite --lib exchange_tests` | 初回と Clippy の指摘の修正後はともに終了 0、`13 passed; 0 failed; 1 ignored; 2155 filtered out`。 |
| `cargo test -p benitoite --lib` | 終了 101、`2129 passed; 6 failed; 34 ignored; 0 measured; 0 filtered out`。失敗 6 件はすべて sandbox の既知の失敗。 |
| `cargo build -p benitoite --all-targets` | 終了 0、``Finished `dev` profile [unoptimized + debuginfo] target(s) in 32.97s``。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 再実行で終了 0、``Finished `dev` profile [unoptimized + debuginfo] target(s) in 19.64s``。 |
| `cargo fmt --all -- --check` | 終了 0、整形差分なし。 |

初回の Clippy は列挙型のワイルドカード 2 箇所を指摘した。構成子の判定を `if let` で書き、核の値は構成子を列挙した。ビルドと整形検査はこの修正の前に各一度行った。修正後は `cargo fmt --all`、Clippy、交換の lib 試験、編集した統合ターゲットの全件を実行した。

`runtime::io::http::tests` の下記 6 件はソケットの準備で `Operation not permitted`（OS error 1）となった。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

## Rust 本体の差分検査

```sh
git diff bf89682802d155c9b4d429ba8155fc9860c168a4 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

該当 0 行（`grep` 終了 1）。`git diff --check bf89682802d155c9b4d429ba8155fc9860c168a4` は終了 0、出力なし。

## 編集の範囲の追加

該当なし。Lean の読者と台本に編集はない。

## 計画との差と申し送り

本単位では corpus 19 の外部表と呼出しを接続した。区間の独立交換に残る `externalType` と、深い使用経路・篩付き外部呼出しの実入口での再検査は R50.11 に渡す。明示の `Refinement.check` の核交換は R50.15a が担当する。

| 残る手順 | 検査・受け入れ | 見込み |
|---|---|---|
| R50.11 | 区間・coverage の外部型、L.05 の形成負例、篩付き呼出しの証明書付き再検査 | 55〜85 分（計画） |
| 取りまとめ | 作業末の work、sandbox 外・別機の試験、全比較、群の独立レビューと処置の確認は未実施。 | 不明 |

## 取りまとめの作業末の work（2026-11-22）

基準 `bf89682802d155c9b4d429ba8155fc9860c168a4`、HEAD `90622aac3fe93bf4fa7064c3334b19de56134926`。コマンドは `scripts/check.sh --level work --base bf89682802d155c9b4d429ba8155fc9860c168a4 --test desugar_export --test declarations --test verify --test scope_annotations`。選ばれた単位は fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally。終了 0、外側 405 秒。lib は 2,135 件成功・34 件 ignored。統合は 37・84・20・3 件成功（ignored は 1・2・0・0 件）。計画からのずれはない。
