# V10.03 のレビューの処置

2026-11-30。[RV-V10.03](RV-V10.03.md) の 10 件を処置した。重-1・中-1〜中-3 の根拠は [旧版と候補の実 CLI の再現](../v10/v10.03/review-repro.md) である。

表の「移行案内」は [CHANGELOG](../../../../CHANGELOG.md#incompatible-changes-and-migration)、[E0908 の文言](../../../../crates/benitoite/src/modules/text.rs)、06-09 の互換表（[英語版](../../../design/06-tooling/06-09-packages.md#settings-file-checking)、[日本語版](../../../ja/design/06-tooling/06-09-packages.md)）、利用者向けリファレンス（[英語版](../../../reference/benitoite.md#migrating-to-0014)、[日本語版](../../../ja/reference/benitoite.md#0014-への移行)）を指す。

| 指摘 | 処置と理由 | 変更箇所 |
|---|---|---|
| 重-1 | 採用。引数名が `value` の関数型を要求する箇所では、型注釈付きのラムダまたは同名の引数を持つ補助の関数を渡す。直渡しは E0454、レビュー案の注釈なしのラムダは E0474 で拒否されたため、注釈なしの案は採らない | 移行案内の `Range` の記述 |
| 中-1 | 採用。`Reference` と `Set` に無注釈で入れた後に `NonEmptyList.head` に渡すと E0474 になり、束縛の型を注釈した形は受理された。非空の型を保つ書き方を案内する | 移行案内の `NonEmptyList` の記述 |
| 中-2 | 採用。境界の一方を固定すると、パイプで直ちに適用する形も E0478 になった。候補が受理した、引数に型注釈を付けたラムダを案内する | 移行案内の `Property.integer` の記述 |
| 中-3 | 採用。通常の検査は受理するが `--deny-warnings` では W0405 で不合格になる。0.0.10・0.0.12 と同じ扱いで E0908 にも含め、W0405 が示す IPv4 の形への書き換えを案内する。書き換え後の実行は .08 に残す | 移行案内の W0405 の記述 |
| 中-4 | 採用。lock の同期と inventory 試験の修正で古くなった 2 行、および今回の文書変更で古くなった 3 行を更新し、716 行すべてを再照合した | [sha256.tsv](../v10/cli-inputs/sha256.tsv) の 2・661・714・716・717 行と [results.md](../v10/v10.03/results.md#追記-レビューの処置) |
| 軽-1 | 採用。旧版の宣言と依存が隣の `package.bnt` にしかない場合、ファイル指定は設定を読まないため E0908 が出ず、依存の取り込みは E0318 になる。`package.bnt` のあるディレクトリで `benitoite run .` を使うよう案内する | [CHANGELOG](../../../../CHANGELOG.md#incompatible-changes-and-migration) の非互換表の先頭行 |
| 軽-2 | 採用。0.0.14 の案内は CHANGELOG の該当節を示し、宣言の更新と `benitoite package update` での依存ハッシュの再計算も促す | 06-09 の両言語版の表の直後と、日本語版の訳の元の blob SHA-1 |
| 軽-3 | 採用。二 lock の同期で変わった行と計画のコマンド、inventory 試験の古いハッシュの原因と修正を記録した。同期コマンド自体の実行ログはなく、同期済みのコミットを検査した機械と区別した | [results.md の lock と検査の追記](../v10/v10.03/results.md#追記-lock-の同期と作業末の検査) |
| 軽-4 | .04 に申し送る。同梱 Skill は .04 の対象であるため、今回は手書きの文書も生成物も変更しない | [results.md のレビューの追記](../v10/v10.03/results.md#追記-レビューの処置) |
| 軽-5 | 採用。変更された既存の入力と診断期待の件数、診断符号の変化 0 件を記録した。この比較は旧版の全ゴールデンの実行を意味しない。ゴールデンが覆わなかった形は実 CLI の再現を根拠とし、最終候補の .08 の対照へ引き継ぐ | [results.md の互換の分類](../v10/v10.03/results.md#互換の分類) |

E0908 の注記、版順、診断の位置、修正案に編集を付けない契約は変えていない。既存の [package.rs](../../../../crates/benitoite/src/modules/package.rs) と [modules/tests.rs](../../../../crates/benitoite/src/modules/tests.rs) の独立した期待値、および [CLI のゴールデン](../../../../crates/benitoite/testdata/packages/older-language.diag.json) の修正案の文字列だけを更新した。O120 は同じゴールデンを参照するので、期待の根拠は変えない。形式比較の期待台帳は変更せず、変わった証拠のバイト数と SHA-256 を .06 の準備へ引き継ぐ。

手元ではビルドもテストも行わなかった。別機では既定の lib テスト、E0908 の CLI ゴールデン、Clippy と整形を作業末の関係する検査として再実行する。.08 では O120 の案内と、重-1・中-1〜中-3 の移行の対照を最終候補で確認する。
