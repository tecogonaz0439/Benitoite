# V10.09 直列群の clippy の修正

2026-11-30 の設計者の決定により、部分だけで締める範囲に `proof-rust-clippy-0000` を加える。候補 C の直列群ではこの部分だけが終了 101 で失敗した。`proof-rust-test-0000` は初回に成功しており、その結果を採る。C3 で両コマンドを直接実行し、clippy は差し替えの根拠、応答器のテストは参考とする。どちらも C3 の実行を C の成功した部分としては記録しない。[取りまとめのコマンドと採用条件](../f-final/partial/README.md)

## 修正した箇所

`43ebee895` が追加した定数の上限の二つのテストで、`unwrap()` 10 箇所と `unwrap_err()` 2 箇所を、失敗時の理由を添えた `expect` と `expect_err` に置き換えた。入力、呼び出し引数、期待する判定、`allow` は変更していない。元のファイルの `#[cfg(test)] mod tests` より前はバイト単位で一致し、モジュール内は 12 箇所の置き換えと折り返しだけである。新しい Rust の試験は足していない。この退行を検出するのは既存の `--all-targets` の clippy である。[テストを含むソース](../../../../../crates/benitoite/tests/desugar_export/proof_queries.rs)

応答器の example は `test = true` であり、同ファイルを `#[path]` で読む。そのため clippy が example のテストを検査する。交換付き CLI も同ファイルを読むが、lib がその CLI を組み込む条件は `all(feature = "formal-exchange", not(test))` であり、変更したモジュールは入らない。通常の CLI はその機能を有効にしない。[Cargo の対象](../../../../../crates/benitoite/Cargo.toml)・[応答器の入口](../../../../../crates/benitoite/examples/answer_proof_queries.rs)・[交換付き CLI の入口](../../../../../crates/benitoite/src/lib.rs)・[CLI の読み込み元](../../../../../crates/benitoite/src/cli/formal_check/cycle.rs)

`examples/` と `tests/desugar_export/` にある同じ呼び出しを検索し、読み込む対象と lint の適用範囲を確認した。残る呼び出しは `desugar_export` の統合テスト、または lib の `exchange_tests` など、すでにその lint を許可しているテスト入口から読まれる。交換器を共有する `binding_relation_inventory` の example は `test = true` を指定しておらず、通常のビルドで入るコードに同じ呼び出しは見つからなかった。修正した 12 箇所以外は変更していない。clippy の全対象での実行確認は取りまとめ機に残る。[統合テストの入口](../../../../../crates/benitoite/tests/desugar_export.rs)・[lib のテスト入口](../../../../../crates/benitoite/tests/desugar_export/lib.rs)

## writer と実行ファイルの同一性

準備の `desugar-export` と `desugar-export-programs` は `--test desugar_export` で書き出す。このテストは `exchange.rs` と `program.rs` から書き出しを行い、`proof_queries.rs` をモジュールとして読み込まない。一方、`formal-exchange` でビルドする通常の lib には CLI 経由の読み込みがある。その経路でも変更箇所は `cfg(test)` の中にあり、書き出しの関数、入力、交換形式は差分に含まれない。この読み取りを根拠に C の束を保持する。writer のテスト実行ファイルや出力を C3 で再採取し、バイト列を比較したわけではない。[書き出しの実装](../../../../../crates/benitoite/tests/desugar_export/program.rs)・[準備の起動を定める実行器](../../../../../scripts/check/formal_plan.py)

台本は計画の各段の Cargo 引数から、応答器のビルド、clippy、応答器のテスト、交換 CLI のビルド、`formal-check-test` を列挙する。実行ファイルを使うだけの部分はこれらと分け、準備の writer 等は束の `export-logs/exits.json` で照合する。

通常ビルドでは Git のコミット ID と由来が CLI に埋め込まれる。応答器と交換 CLI は、計画の指紋を mpgz690edgew の初回のビルドの指紋に照合する。後から作った C の通常ビルドの応答器が初回と違えば、初回を再現できなかった記録として両方を残す。交換 CLI は C の通常ビルドと初回の一致も要求する。通常のリリース CLI は計画にないため、起動時の `cli.tree.json` があれば C の通常ビルドをその指紋に照合する。[ビルド時の埋め込み](../../../../../crates/benitoite/build.rs)

C と C3 の同一性を確かめる追加のビルドでは、同じ物理パス・Cargo 出力先・環境を使い、両方に `BENITOITE_BUILD_COMMIT` として C の完全な ID を与える。ここでのみ、応答器、交換 CLI、通常のリリース CLI の大きさと SHA-256 の完全一致を要求する。通常と埋め込み指定の値、各段の終了と経過秒、作業木の状態を採取して区別する。C3 の通常ビルドを C の通常ビルドと同一とは扱わない。[レビューの処置](../../reviews/RV-V10.09-partial-handling.md)・[採取の順序](../f-final/partial/README.md)

手元で確認したのは、ソースの差分と Python の自己検査である。実機での採取、三実行ファイルの同一性、C3 の clippy とテストの成功は未確認である。
