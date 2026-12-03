# 候補 C2 の配布文書・互換表・同梱物の照合

候補 `402196448c447c2a952fa4c4cf8ba919f45cec18`、木 `d60020d86ba5ed277fd3aa3ef9fcb061fd2255a2` の Git オブジェクトを 2026 年 12 月 2 日に読んだ。候補 C の静的照合に使った 19 ファイルを両候補で読み直すと、17 ファイルの全バイトが一致し、英語と日本語の言語リファレンスに差があった。互換表の実装、移行案内の文言、CLI、日英の設定の章、README の 6 ファイルも C2 から読んだ。[各入力の Git blob・バイト数・SHA-256](input-identity.json)・[採取に用いた台本](read_sources.py)

| 照合した対象 | 読み取った内容 |
|---|---|
| 製品版・配布形態 | crate とワークスペース・fuzz の両 lock が指す製品版は `0.0.14`。crate の公開設定は `publish = false`、許諾は `MIT OR Apache-2.0`、既定機能は `gc-mark-sweep`。README、CHANGELOG、日英の導入手順はソースからの導入を案内し、`cargo install --locked --path crates/benitoite` と同じ実行ファイルからの Skill の導入を示す。 |
| 互換性と移行 | `modules/package.rs` は 0.0.14 の互換表から `modules/text.rs` の診断・移行文を引く。プロジェクトのディレクトリ指定、`ScopeError.At`、`Range` の引数名 `checked`、`NonEmptyList` の型クラス実装と不変位置、`Property.integer` の部分適用、`W0405` の扱いが CHANGELOG とリファレンスの移行節に対応する。ソースと依存の見直し、`language` の更新、`package update`、内容ハッシュとエフェクト記録の確認の順を日英で読んだ。 |
| C2 で変わったリファレンス | 英語版で変わった 3 行は入口側の設定を指し、`package` ブロックを持たない場合は版宣言を省けることを明記している。日本語版で変わった 22 行には、モジュール探索のルートディレクトリ、入口側・依存側の設定、ファイルシステムの `/` を表すパターンに関する表記がある。0.0.14 の移行節では `package update` を起動するディレクトリを示す。O102 の文脈ごとの判断、訳元 48 文書と 945 見出しの対応は[文書の照合](../c2-evidence/o102.md)にある。 |
| 同梱物・許諾 | C2 の `bundle.rs` の論理名を数え、`include_str!` の指す元ファイルの全バイトを読んだ。Skill 配下の 72 ファイルと `LICENSE-MIT`・`LICENSE-APACHE` の計 74 件で、欠落・重複は 0 件。`SKILL.md` の版置換前後を含め、74 件の名前・出どころ・長さ・SHA-256 が候補 C の静的 inventory と全件一致した。 |

日英の導入文書ではソースからの既定の導入先を `~/.cargo/bin` とし、削除例には `~/.local/bin/benitoite` を指定している。`v0.0.13` と C2 の Git オブジェクトから削除例のコマンドを取り出すと、日英とも各版の間で全バイトが一致した。この既知の指摘を V10.10 の受け入れへ引き継ぐ。各版の節とコマンドの指紋は [uninstall 欄](input-identity.json)にある。

同梱 Skill の本文、生成の一致、言語リファレンスについて、作業末の `skill_generated`・`reference_examples` は C2 の別機で成功した。`reference_examples` が実行した対象は英語版 `docs/reference/benitoite.md` の例である。日本語版では、本節と O102 の文書照合で用語・見出し・参照を読んだ。[改造の検査記録](../../results.md)
