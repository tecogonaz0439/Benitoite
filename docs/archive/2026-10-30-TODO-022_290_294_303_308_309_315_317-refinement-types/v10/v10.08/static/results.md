# V10.08 の文書・同梱物の静的照合

候補 C `5beeec48237a76ea28af6f566c295c8745fdfbb5` の Git blob を読んだ結果である。[入力の指紋](static-evidence.json)、[同梱 inventory](skill-inventory.json)、[翻訳の機械的な対応](translation-check.json)を保管する。候補を実行した結果は[配布の実測記録](../results.md)に分けた。

製品 manifest と二 lock のパス依存 benitoite は 0.0.14、crate は `publish=false`、license は `MIT OR Apache-2.0`、既定機能は `gc-mark-sweep` であった。Rust の固定版は 1.98.1、最低版は 1.98、edition は 2024 である。fuzz crate 自身の 0.0.0 を製品版とは扱わない。

CHANGELOG の 0.0.14、英語と日本語の導入文書・リファレンスはソースだけの配布を説明し、導入は `cargo install --locked --path crates/benitoite` に対応する。通常導入と、将来の実行ファイルの配布で用いる第三者許諾の一覧の埋込みを区別している。0.0.14 の CHANGELOG 節には性能の増減を書いていない。

移行の案内は、プロジェクト入口、ScopeError.At、Range の checked、NonEmptyList の別名化、Property.integer、W0405 を扱い、言語版と依存の内容ハッシュを更新する前にソースと契約を確かめる順序を示す。同じ実行ファイルから Skill を入れ直すこと、設定・依存が必要な入力はディレクトリで渡すことも対応している。

bundle.rs の論理名は全 74 件で、Skill 配下 72 ファイルと root の LICENSE-MIT・LICENSE-APACHE である。日本語版の同梱と Skill ファイルの一覧漏れは 0 件であった。原文と版置換後の bytes/SHA-256 を独立な静的期待として保存した。文法・診断・標準ライブラリの文書は生成物であり、この静的照合では生成器を実行していない。生成物と文書例の検査は [V10 の結果](../../results.md) の .04/.07 に結び付ける。

設計書の英語 47 章と README、計 48 ファイルに対応する日本語版は、訳元の blob SHA-1 と候補の英語 blob、見出しの数・水準・列の機械的な照合に一致した。これは訳文の意味の独立レビューを代替しない。

source-only の導入先 `~/.cargo/bin` と Uninstall の `rm ~/.local/bin/benitoite` が一致しない指摘が残る。0.0.13 の文書にも存在する既存の不整合であり、0.0.14 により生じた差ではない。文書を変更する場合は日英と受け入れの扱いを同じ判断に結ぶ。今回、既存の文書は変更していない。

依存と四ツールの勧告は [依存 release](../../../advisories/v10/release/report.json)、[四ツール](../../../advisories/v10/toolchain-release.md)、[設計者の判断](../../../security-advisories.md)を参照する。配布の成功を根拠に勧告の検出を解消済みとはしない。
