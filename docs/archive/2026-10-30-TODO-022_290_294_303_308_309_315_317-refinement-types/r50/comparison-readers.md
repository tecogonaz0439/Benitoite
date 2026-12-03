# 比較の読者で判定を落とす箇所の棚卸し

## 対象と抽出

基準は `99fb3ec19`。表層バッチ、区間、名前付きの比較、At の書き手と読者、これらを呼ぶ全比較の台本を対象にした。対象パスは下表の20ファイル。新しい比較の読者を追加する単位は、同じ走査にそのファイルを加える。

各欄は次の構文が候補となる行の数で、同じ欄に複数回現れる行は1と数える。Python の `get` だけは構文木の呼出しの開始行を使い、明示の既定値（第二の位置引数または `default`）のある呼出しを数える。他の欄は行ごとに正規表現を適用する。コメントや文字列を含む機械抽出であり、処置の件数は後の判定で決める。分岐を先に調べる `if` も分類の出口から読み返す。例えば `Batch.category` は語の出現だけで全ての腕を拾えないため、`outcomeJson` まで読んで下の判定を確認した。

| 対象ファイル | filter 系 | continue | getD | get の既定値 | unwrap_or 系 | ワイルドカードの腕 |
|---|---:|---:|---:|---:|---:|---:|
| `formal/SurfaceCheck/Main.lean` | 0 | 0 | 0 | 0 | 0 | 2 |
| `formal/SurfaceCheck/All.lean` | 0 | 0 | 0 | 0 | 0 | 0 |
| `formal/SurfaceCheck/Batch.lean` | 7 | 1 | 2 | 0 | 0 | 19 |
| `formal/SurfaceCheck/Walk.lean` | 0 | 0 | 0 | 0 | 0 | 2 |
| `formal/Benitoite/Interval/Exchange.lean` | 15 | 0 | 3 | 0 | 0 | 34 |
| `scripts/check-formal.sh` | 0 | 0 | 0 | 0 | 0 | 0 |
| `scripts/check/formal_interval.py` | 0 | 2 | 0 | 2 | 0 | 0 |
| `scripts/check/interval_artifacts.py` | 0 | 1 | 0 | 4 | 0 | 0 |
| `formal/tests/test_interval_exchange.py` | 0 | 0 | 0 | 2 | 0 | 0 |
| `crates/benitoite/tests/desugar_export/check_named.py` | 0 | 6 | 0 | 11 | 0 | 0 |
| `crates/benitoite/tests/desugar_export/check_at.py` | 0 | 0 | 0 | 3 | 0 | 0 |
| `crates/benitoite/tests/desugar_export/at_entry.rs` | 3 | 0 | 0 | 0 | 3 | 0 |
| `crates/benitoite/tests/desugar_export/exchange.rs` | 8 | 9 | 0 | 0 | 8 | 6 |
| `crates/benitoite/tests/desugar_export/builtins.rs` | 6 | 1 | 0 | 0 | 1 | 2 |
| `crates/benitoite/tests/desugar_export/interval.rs` | 1 | 4 | 0 | 0 | 2 | 2 |
| `crates/benitoite/tests/desugar_export/interval/manifest.rs` | 13 | 2 | 0 | 0 | 1 | 5 |
| `crates/benitoite/tests/desugar_export/interval/check-manifest.py` | 0 | 1 | 0 | 4 | 0 | 0 |
| `crates/benitoite/tests/desugar_export/interval/prepare-range.py` | 0 | 2 | 0 | 2 | 0 | 0 |
| `crates/benitoite/tests/desugar_export/interval/source.rs` | 3 | 0 | 0 | 0 | 1 | 3 |
| `crates/benitoite/tests/desugar_export/interval/vm.rs` | 2 | 4 | 0 | 0 | 0 | 1 |

## 判定と完了条件

- R50-L.11 は `Batch.run/category/record/outcomeJson` と `Main` の到達結果を照合する。分類が `outOfScope` 又は `lazyRestriction` でも、実際の型付け・必須判定・打切りの状態、符号、位置、理由を出す。実際に未変換の行には理由と `check=null` を明記する。R50.18 の合成器で、旧分類を変えずに新しい拒否・位置や理由の変化・欠落を入れた表が終了1になることを確かめる。
- R50.14 は `interval_artifacts.py::exclusions` の `manifest.get('excluded', [])` と `counts.get('excludedDefinitions', '0')`・`counts.get('excludedBodies', '0')` を処置する。 `formal_interval.py` と `interval/check-manifest.py::check_source` の同じ既定値も処置する。必要な空列・0は資料に明記し、欄を一つずつ消した対照を拒否する。 `b.get('kind') != 'whole'` は別本体の在庫の区別なので、必須の `kind` を読む。未知・欠落の kind は、全本体を示す腕の残りとして扱わない。
- R50.15 は既存 At の入力37行の `accepted` を必須にする。欄を省略した20行は、従来の受理期待に基づき明示する。
- R50.17/.18 は [詳細3.3](detail.md#33-除外と既知の差) と C14〜C17 を使う。除外・前提失敗・未到達を記録し、該当の比較に必要な資料と終了を省略しない。

各単位は対象ファイル・関数・行、候補数（0件を含む）、保持する理由か処置先、該当の負例の結果を記録する。例えばディレクトリだけを飛ばす処理は比較入力を落とした例とは区別し、番兵の有無と入力集合の照合を保つ。未分類0を群のレビューで確かめる。この下書きの候補数とリンクは [照合台本](verify-r50-review.py) で再読できる。
