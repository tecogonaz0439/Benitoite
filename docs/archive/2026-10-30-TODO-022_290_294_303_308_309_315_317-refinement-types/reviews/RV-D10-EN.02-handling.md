# RV-D10-EN.02 の所見の処置

- 対象レビュー: [RV-D10-EN.02.md](RV-D10-EN.02.md)（重 0・中 3・軽 5・情報 1）
- 処置日: 2026-11-28（D10-EN.03）

| 所見 | 重要度 | 処置 | 反映先 |
|---|---|---|---|
| B01.md の再見積もりの量・回の番号・比べ方が修正案と合わない | 中 1 | 原文全体の容量を 4,436.2 KiB・残り容量を約 4,269 KiB に改め、回の番号と範囲を修正案 8.2（B02 は `01-01`・`01-02` の 140.4 KiB、`01-12` は B05〜B08 等）に揃えた。B01 実測単価（約 4.5 秒/KiB）を示し、修正案 9 と同じ定義（本担当の能動時間・レビュー除く: 7.8〜14.2 時間）で比較し、レビュー込みの値は別の参考行へ分けた | `d10/en/batches/B01.md` 第 6 節 |
| 用語集から「この設計書で定めた語」の区別が消えた | 中 2 | 元の用語集で原語の欄が「—」（または形式化の判断名注記）だった全 61 語に、英語版 1 列目・日本語版 2 列目とも `†` を付け、両版の「前提」および修正案第 0・6 節に「`†` を付けた語は本設計書で定めた語である」と明記した | `docs/design/00-overview/00-04-glossary.md`、`docs/ja/design/00-overview/00-04-glossary.md`、`d10/en/proposal.md` 第 0・6 節 |
| 「一般の語には添えない」を設計者の決定として書いていた | 中 3 | 2026-11-28 の設計者の追加決定（決定 6 の「全ての出現」は術語として使う箇所に限り、ふつうの日本語として使う箇所には添えない。境目の判断は担当が行いレビューで確かめる）を反映し、設計者の決定として明記した | `d10/en/proposal.md` 第 0・5 節、`docs/design/00-overview/00-04-glossary.md`、`docs/ja/design/00-overview/00-04-glossary.md` |
| 日本語版の用語集「前提」の例を `arm` から `case` に変えている・英語版 L247 の `arm` | 軽 1 | 日本語版・英語版とも用語集「前提」の例を元の `match` の `arm` に戻した。英語版 `branch` 定義文の `arm` は元の意味のまま残し、`branch` との食い違いとして `B01.md` 第 4 節に記録した | `docs/ja/design/00-overview/00-04-glossary.md`、`docs/design/00-overview/00-04-glossary.md`、`d10/en/batches/B01.md` 第 4 節、`d10/en/proposal.md` 第 1.3 節 |
| 英語版だけにある文が日本語版にない | 軽 2 | 英語版 `README.md` の「英語版が正」の段落を日本語版 `README.md` へ訳して追加し、用語集「前提」の 4・5 項目めも両版で内容を揃えた。英語版で原文から書き足した・書き換えた文を日本語版へ反映し一覧を回記録に残す手順を修正案 4.2・4.3・8.4 に追加した | `docs/ja/design/README.md`、`docs/design/00-overview/00-04-glossary.md`、`docs/ja/design/00-overview/00-04-glossary.md`、`d10/en/proposal.md` 第 0・4.2・4.3・8.4 節、`d10/en/batches/B01.md` |
| 先頭の注意書きの `<commit>` が仮置きのまま | 軽 3 | 訳元の表記を `git hash-object` で求める英語版ファイルの 40 桁 blob SHA-1（`訳の元: 英語版 docs/design/<章のファイル>（blob <40桁>）`）に改め、B01 の 5 ファイルと `01-10` の日本語版 6 ファイルを最新の英語版 blob SHA-1 で埋めた。修正案第 0・4.2・8.4 節の書式も更新した | `docs/ja/design/README.md`、`docs/ja/design/00-overview/00-01`〜`00-04`、`docs/ja/design/01-spec/01-10-resources.md`、`d10/en/proposal.md` 第 0・4.2・8.4 節、`d10/en/batches/B01.md` |
| 英語版の小さな追加と言い換え・日本語版 README の `let多相` | 軽 4 | 英語版 `00-04-glossary.md` の資源の不足を `Memory exhaustion for which the language implementation sets no limit need not follow this procedure.` に修正し、`call stack` から `(--max-call-stack)` を削除、英語版 `README.md` L7 から `and updated with each completed change` を削除した。日本語版 `README.md` L43 の `let多相（polymorphism）` を `let多相（let-polymorphism）` に直した | `docs/design/00-overview/00-04-glossary.md`、`docs/design/README.md`、`docs/ja/design/README.md` |
| 決定 5 を図・数式へ広げたことと ` ```text ` ブロックの分類規則 | 軽 5 | 2026-11-28 の設計者の追加決定（決定 5 を図のラベルと規則・数式・EBNF ブロック内の日本語へ広げ、非日本語のバイト一致と `01-12` 規則ブロックの変更一覧記録を求める）を修正案第 0・3.2 節に反映し、` ```text ` を Benitoite コード・EBNF・規則/数式・図の 4 種類へ機械分類する基準と検査方法を明記した | `d10/en/proposal.md` 第 0・3.2 節 |
| `00-03` の完了条件の表の文を訳したことで `spec_coverage` が失敗する | 情報 1 | 区分 B の一覧（修正案 7.2 の `spec_coverage.py`・`acceptance/INDEX.md` の行）に見出しのほかに条件の文の対応表が要ることを追記し、初回リリース版の完了条件 4 件の日英対応表 `d10/en/completion-conditions.tsv` を作成した | `d10/en/proposal.md` 第 7.2 節、`d10/en/completion-conditions.tsv`（新規） |
