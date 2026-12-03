# V10.03 の版の照合

製品の版と、各 JSON 文書の形式を識別する版は別である。以下は 0.0.14 候補のソースを読んだ結果であり、実行した書き出しと読み戻しの記録ではない。

| 対象 | 0.0.14 候補の識別子 | 書き手・読み手と旧版の扱い |
|---|---|---|
| 処理系と package の言語の版 | `0.0.14` | [クレートの manifest](../../../../../crates/benitoite/Cargo.toml)の版が `CARGO_PKG_VERSION` になり、CLI の版表示と [header の検査](../../../../../crates/benitoite/src/modules/package.rs)が使う。0.0.13 は E0908、0.0.14 は受理、後の宣言は E0907 |
| CLI の版と対応形式 | `version` 1、`loaderEnvironment` 1、`skillList`・`skillDocument` 各 1 | [`--version=json` の一覧](../../../../../crates/benitoite/src/cli/mod.rs)と [Skill の報告](../../../../../crates/benitoite/src/cli/tools/skill/mod.rs)。ハーネスは処理系の版番号だけで対応形式を推定しない |
| 検査と診断 | `diagnostics` 1、`checkReport` 1、`testCheckReport` 通常 1・文書例 2 | [検査報告](../../../../../crates/benitoite/src/cli/check_report.rs)と [test の検査報告](../../../../../crates/benitoite/src/cli/tools/test_runner/check_report.rs)。既存の版を保つ。E0519 の構造化した情報は診断の `data.scope` に載せる |
| 効果の契約と上限 | `effectLimit` 1、`contracts.version` 1、計上方式 `proof-steps-v1` | [CLI の形式一覧](../../../../../crates/benitoite/src/cli/mod.rs)、[検査報告](../../../../../crates/benitoite/src/cli/check_report.rs)、[手数の計上](../../../../../crates/benitoite/src/proof/steps.rs)。旧報告の読者には起点付き範囲を `bounds` で `all` と示し、精密な契約は `contracts` に記す |
| 実行前の報告とテスト結果 | `runPreflight` 1、`testResults` 通常 1・文書例 2 | [実行前報告の書き手](../../../../../crates/benitoite/src/cli/preflight.rs)と [CLI の形式一覧](../../../../../crates/benitoite/src/cli/mod.rs)。`runPreflight` は独立の新設形式で、`formats` の既存一覧には追加していない |
| 形式比較の交換 | corpus 21、builtins・stdlib table 10、coverage 8、coverage-program 9 | [Rust の corpus 定数](../../../../../crates/benitoite/tests/desugar_export/exchange_version.rs)、[表と coverage-program の出力](../../../../../crates/benitoite/tests/desugar_export/named.rs)、[coverage の出力](../../../../../crates/benitoite/tests/coverage_export.rs)、[Lean の版の照合](../../../../../formal/Benitoite/Exchange/Refined.lean)。現行の読者が旧版を拒否しても製品の E0908 とは別である |
| 区間の交換 | interval corpus 3、内包する Surface 18、traversal 1 | [Rust の区間出力](../../../../../crates/benitoite/tests/desugar_export/interval.rs)と [Lean の区間読者](../../../../../formal/Benitoite/Interval/Exchange.lean)。内包する Surface 18 は上の corpus 21 とは別の欄 |
| derive の inventory と意味ハッシュ | inventory 5、意味ハッシュ 5、生成規則 `3.2.0-refinement` | [Rust の inventory 出力](../../../../../crates/benitoite/examples/derive_inventory/mod.rs)・[Python の読者とハッシュ](../../../../../tools/derive/derive.py)。0.0.13 の inventory と意味ハッシュはいずれも 4。旧記録を比較のために残し、本文を照合して新しい preview と確認済みハッシュで apply する。旧承認は引き継がない |
| derive の他の識別子 | 設定 1、manifest・receipt・記録 3、Property テンプレート 4、Property ライブラリ `2.0.0` | [derive の版表](../../../../../tools/derive/README.md)と [生成・適用](../../../../../tools/derive/derive.py)。記録の外側が 3 のままでも inventory と意味ハッシュが異なれば移行が要る |
| try-actions | inventory 2、manifest 2 | [inventory の出力](../../../../../crates/benitoite/examples/try_actions_inventory.rs)と [移行器の読者](../../../../../tools/try-actions-migrate/migrate.py)。今回の言語の版とは連動しない |
| package の内容ハッシュ | `sha256:` と小文字 16 進 64 桁。形式の版番号はない | [内容ハッシュの計算](../../../../../crates/benitoite/src/modules/hash.rs)は相対パスとファイルのバイト列を使う。計算法が同じでも依存の `package.bnt` の `language` を変えると値が変わる。derive の意味ハッシュではない |
