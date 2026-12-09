# Benitoite

> この文書は、[英語版](README.md)（`README.md`）の日本語の訳である。訳の元: 英語版 `README.md`（blob `d2cb616f07dd76c289f8cf1aced2220357441f35`）。英語版を正とし、食い違うときは英語版に従う。

Benitoite は、日常の作業を自動化するための、静的に型付けされた関数型のスクリプト言語である。スクリプトの拡張子は `.bnt` であり、`benitoite` コマンドで実行する。何かを実行する前に、`benitoite` はスクリプトの型と、スクリプトが宣言するエフェクト（ファイルの書き込みやコマンドの起動など）を検査する。検査が保証するのは、スクリプトがこれらの規則に従っていることだけである。スクリプトが意図どおりに動くこと、外部の操作が成功すること、スクリプトが終わることは保証しない。

## はじめに

ソースからビルドするには、Rust と C コンパイラが必要である。リポジトリの根で次を実行する。

```sh
cargo install --locked --path crates/benitoite-cli
benitoite skill install
```

対応するシステム、更新、アンインストールについては、[Benitoite のインストール](docs/reference/install.md)を参照する。

## 文書

- [Benitoite 言語リファレンス](docs/reference/benitoite.md): 言語、コマンドライン、標準ライブラリ
- [Benitoite のインストール](docs/reference/install.md)
- [セキュリティの方針](SECURITY-ja.md)
- [変更と移行](CHANGELOG-ja.md)
- [言語リファレンスの日本語訳](docs/ja/reference/benitoite.md)
- [導入の手順の日本語訳](docs/ja/reference/install.md)
- [設計書](docs/design/README.md)（[日本語訳](docs/ja/design/README.md)）
- [開発用の derive の道具](tools/derive/README.md)

## 関連するプロジェクト

[BenitoiteHarness](https://github.com/tecogonaz0439/BenitoiteHarness) は、制限したモードでエージェントに Benitoite のスクリプトの作成・検査・実行と、プロジェクト内のファイルの読み取りだけを許す、試作のコーディングエージェントのハーネスである。

## 状態

現在の版は `0.0.15` である（[変更と移行](CHANGELOG-ja.md#0015-yamagoe)）。ソースコードだけのリリースであり、実行ファイルは提供しない。実行ファイルは `0.1.0` から提供する。

## ライセンス

利用者の選択により、[Apache License, Version 2.0](LICENSE-APACHE) または [MIT License](LICENSE-MIT) のいずれか（`MIT OR Apache-2.0`）の下でライセンスする。

Copyright (c) 2026 tecogonaz and Benitoite contributors
