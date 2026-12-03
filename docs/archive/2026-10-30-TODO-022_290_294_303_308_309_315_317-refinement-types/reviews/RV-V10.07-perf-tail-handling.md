# RV-V10.07-perf-tail の処置

[レビュー報告](RV-V10.07-perf-tail.md)（判定は条件付き可）の中 1 件と軽 3 件を処置した。対象は `m014/v10-perf-tail` の `b35e2ee55402bfd426e2d8639ca3558f1e44fd93..e8e4e9d7c9be0dd16c96c1896786e41c9add8d1a`、処置のコミットは `acd56cc09`。設計者は 2026-12-01 に、隠した要素の上限 1023 個を承認した。

| 指摘 | 処置 |
|---|---|
| 中-1 | 修正案どおり、`runtime::list::tests::collection_keeps_hidden_elements_until_the_offset_is_dropped` を足した。長さ 1057 の列の位置 0・1022・1023・1024・1056 に別々に確保した文字列を置き、`slice(list, 1023, u32::MAX)`（`drop(1023)` 相当）だけを `Slot` に残して `Heap::collect` を呼ぶ。回収の前に得た 5 個の `ObjId` がすべて `Heap::object_ids` に残り、先頭が元の位置 1023 の文字列であることを確かめる。次に `tail` を一回行って同じ `Slot` を上書きして回収し、位置 0・1022・1023 の文字列だけが `object_ids` から消え、先頭と末尾が元の位置 1024・1056 の文字列であることを確かめる。隠した値を別の根で保持しない。既定・`heap-verify`・`gc-stress`・`heap-verify,gc-stress` の構成で走らせ、すべて成功した。 |
| 軽-1 | 03-06「Internal representation of List」の箇条を、空と全体を返す場合を除き、物理位置で「根の外なら末尾の葉を共有」「根の中かつ 1024 未満なら根ごと共有」「根の中かつ 1024 以上なら左の境界を写す」の順に書き直した。写しの頻度は、残る木が十分に長い間の連続した `List.tail` に限って述べ、旧版の頻度を「最初の葉を使い切るたび（葉が満ちていれば 32 回に一回）」とした。1023 は一つのリストが保持する隠した要素の個数の上限で、それらが指す値のバイト数の上限ではないことを書いた。連結は両辺が空でない場合にずれを落とすこと、長さは頭から読むことを書いた。不変条件の表は、構築時の `debug_assert!`（デバッグビルドだけ）と、頭を読むたびにすべてのビルドで行うずれの範囲の検査を別の行に分けた。英語版と日本語版を直し、日本語版の訳の元を `c98d478f8cec9a1b774fec25856a0805bd49138b` に更新した。記録 `v10/v10.07/perf-fix-tail.md` の方式の比較と直し方も同じ形に直し、レビューの反例（長さ 33 の `drop(32)`、長さ 1056 の `drop(1024)`、長さ 2100 の `drop(1025)`）を例として書いた。 |
| 軽-2 | テストの注釈と記録から、長さ 33 の列の連結で 32 要素と 1 要素の葉が交互に並ぶという説明を削り、「32 要素に満たない葉を含む緩和した木」とした。部分木を丸ごと飛ばす走査は、長さ 2100 の土台で `drop(1025)` の後に `drop(1023)` を重ねる既存の行が確実に通すことを、理由とともに書いた。テストは増やしていない。 |
| 軽-3 | 確保の上限の表明が旧版を落とすのは既定（10 万回）と gc-stress（5,000 回）の件数に限り、Miri の 200 回では旧版も収まることを、テストの注釈と記録に書いた。根拠はレビューの下限（10 万回で頭 99,999 個と枝 3,123 個以上、合計 103,122 個以上が上限 101,570 個を超える）にした。この表明は確保が段階的に増える退行の予算であり、ずれが 1023 まで共有されることを単独では保証しないことも書いた。測定表の 210,403 回は版の間の差であり、旧版の枝の絶対数ではないと記録を直した。Miri の件数と予算は変えていない。 |

採らなかった修正案はない。レビューの「実行で確かめる事項」にある長さ 32,801 の列の固定例は、レビュー自身が任意の追加としており、32,768 の境界は既存の `boundary_operations_match_vec_and_preserve_shared_inputs` が扱うので足していない。

## ヒープの検査の割り当て

07-03「Responsibilities and exceptions across the four levels」の例外の表のうち、確保・回収・ポインタの生存・根・書き込みの障壁の不変条件の変更には当たらない。頭の形（5 欄）、`runtime::heap` の内部の層、`unsafe`、回収と検証器の走査は変えておらず、回収は頭の全欄を辿るので隠した葉とその要素も生存する。変えたのはリストの値の不変条件（ずれの範囲）と、それによる隠した要素の保持の量である。このため `check-heap.sh`（nightly の Miri と到達可能性の比較）は必須でないと判断し、走らせていない。代わりに、足した回収の検査を含む列のテストを、既定・`heap-verify`・`gc-stress`・`heap-verify,gc-stress`（長いテストを含む）の構成で走らせた。

## 検査

mpgz690edgew、`acd56cc09`。

| コマンド | 終了 | 外側の時間 |
|---|---|---|
| `cargo fmt --all --check` | 0 | 8 秒 |
| `cargo test -p benitoite --lib runtime::list`（9 件、ignored 4 件） | 0 | 27 秒 |
| `cargo test -p benitoite --lib --features heap-verify runtime::list`（9 件、ignored 4 件） | 0 | 1 分 17 秒（ビルドを含む） |
| `cargo test -p benitoite --lib --features gc-stress runtime::list`（9 件、ignored 4 件） | 0 | 1 分 26 秒（ビルドを含む） |
| `cargo test -p benitoite --lib --features heap-verify,gc-stress runtime::list -- --include-ignored`（13 件） | 0 | 2 分 7 秒（ビルドを含む） |
| `scripts/check.sh --level work --base e8e4e9d7c9be0dd16c96c1896786e41c9add8d1a` | 0 | 19 分 21 秒（選ばれた単位は fmt・clippy・lib 全件・統合テスト全件・source_rules・skill_generated・spec_tally・heading_refs。lib 2,213 件成功・34 件 ignored、統合テスト 43 ターゲットすべて成功） |
