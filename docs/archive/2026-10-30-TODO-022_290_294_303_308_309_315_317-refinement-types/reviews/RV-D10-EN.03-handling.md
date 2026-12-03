# RV-D10-EN.03 の所見の処置

- 対象レビュー: [RV-D10-EN.03.md](RV-D10-EN.03.md)（重 0・中 0・軽 3・情報 2）
- 処置日: 2026-11-28（D10-EN.04）

| 所見 | 重要度 | 処置 | 反映先 |
|---|---|---|---|
| `01-02` L1115 で初回リリース版の構文の範囲が一文にまとまり、後から加えた構文まで含まれるように読める | 軽 1 | 元の日本語のとおり二文に分けた（`The first-release syntax consists solely of "Grammar" and the sections of this chapter carrying (first release). The syntax of "File header" and "External function declarations" and numeric literal suffixes were added afterward.`） | `docs/design/01-spec/01-02-syntax.md` L1115 |
| `01-02` L838 に原文に無い `(and optional uses)` を補っている | 軽 2 | 括弧を外して原文どおり `ending at its return type.` に戻し、食い違いとして `B02.md` 第 4 節 #4 に記録を残した | `docs/design/01-spec/01-02-syntax.md` L838、`d10/en/batches/B02.md` 第 4 節 |
| `B02.md` 6.3 の区分の容量の和が全体（4,436.2 KiB）と合わず、`01-10` の容量が 12.1 KiB となっている | 軽 3 | `01-10` を 12,985 B（12.7 KiB）に直し、通常 10 回の和を修正案 8.2 に合わせて 1,990.6 KiB とし、全区分の和が 4,436.2 KiB と一致するように見込みを再計算した（能動 6.5〜12.6 時間・中心 9.5 時間、参考レビュー込み 9.8〜22.6 時間） | `d10/en/batches/B02.md` 第 6.3 節 |
| 軽 1・軽 2 に伴う英語版 `01-02-syntax.md` の blob SHA-1 更新 | 付随 | 英語版修正後に `git hash-object` で blob SHA-1 を求め直し、日本語版 `docs/ja/design/01-spec/01-02-syntax.md` の先頭注意書きと `B02.md` 第 2 節の表を更新した | `docs/ja/design/01-spec/01-02-syntax.md` L3、`d10/en/batches/B02.md` 第 2 節 |
