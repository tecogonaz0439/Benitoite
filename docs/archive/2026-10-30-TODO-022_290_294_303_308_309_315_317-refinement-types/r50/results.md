# R50 詳細化の結果

2026-11-20。開始版は `00791ee7dba488cbbb4e62226db243ab7a36b94a`、ブランチは `m014/r50-plan`。下書きは [詳細](detail.md)、[起動単位](units.md)、[完全署名](signatures.md)、[検査と分割](checks.md)、[義務と申し送り](obligations.md) に置いた。

## 試行と検査

| コマンド・範囲 | 終了 | 外側の時間 |
|---|---:|---:|
| `git rev-parse HEAD && git status --short --branch`（初回、道具の所在と説明も同時確認） | 0 | ツール呼出し約0.1秒 |
| 共通依頼文・計画・前段の記録・実装の読み取り（`cat`、`rtk proxy rg`、`sed`、`awk`） | 通読と照合を実施。探索で存在しないモジュール名を指定した箇所は実パスで再取得 | 集計未取得 |
| `rtk proxy /usr/bin/time -p python3 -B <tmp>/inspect-r50.py`（初回） | 1。At の JSON の最上位を object と仮定して終了。配列から同じ形式で数える処理を追加 | 0.04秒 |
| 同（修正後） | 0。義務の全欄、交換の Input、範囲の固定入力、2 manifest、区間の一時許可名を集計 | 0.03秒 |
| `rtk proxy /usr/bin/time -p python3 -B <改造>/r30/r30.33/generate-budget.py <tmp>/budget` | 0。入力3件と受理対照2件のソースを生成 | 0.04秒 |
| `rtk proxy /usr/bin/time -p python3 -B -`（`exchange-manifest.json` の準備拒否・単独失敗と `interval_artifacts.py` の理由表を集計） | 0。準備拒否 named 2・全体32、単独の失敗8、区間の理由5種を確認 | 0.02秒 |
| `rtk proxy /usr/bin/time -p scripts/check.sh --level stage --base 00791ee7dba488cbbb4e62226db243ab7a36b94a --only tests_related --test property_library --test declarations --test desugar_export --test coverage_export --dry-run` | 0。指定の4統合ターゲットが選ばれることを確認 | 0.28秒 |
| `rtk proxy /usr/bin/time -p python3 -B <tmp>/verify-r50-docs.py` | 0。6文書、58相対リンクと節、plan の40義務、L70 の18行、37起動単位と時間、18署名・形式、9判断を照合 | 0.03秒 |
| `rtk proxy rg -n '[ \t]+$' <改造>/r50`（末尾空白の有無） | 1。該当なし | ツール呼出しの内数 |
| `rtk git status --short --branch` | 0。作業の変更は R50 の下の文書のみ | ツール呼出し約0.1秒 |

生の試行ファイルは `<tmp>` に置いた。 `budget-whole-inner.bnt` は1,429,636 B、SHA-256 は `4ea8a129640336447a25a351a5dab4f5698e2a84bf7bacab11f6f3e994bda055`。同じ名前の受理対照は1,429,621 B、SHA-256 は `cf37ae757306f7cab02a7c54fafa5fff7027f6b4f161e5d500c063b5a62c7d63`。生成器と既存の説明は改造内にある。判定の時間・RSS はこの試行で測っていない。 [R30 の生成器](../r30/r30.33/generate-budget.py)

## 方式の確認の状態

| 方式 | 開始版で確認した根拠 | 群 A で残る実行と判定 |
|---|---|---|
| 証明書 | `decide_recorded/ActionLog` があり、`finish_refine_obligations` は観測用の文脈を切り詰める。Lean の四欄と鍵、実入口で再生することをソースで確認 | 同じ採用経路から得た代表の証拠の変換、実入口、前提順、誤った鍵の拒否。TODO-358 の残る重なりの再現は後の L.09 で確認 |
| 外部表 | `external/check.rs` の正準パスごとの成分と局所の WIT 資源の等号、照合済みの `WitPlan`、Lean の二構成子を確認 | 同じ資源への別宣言と別の資源の対照、`ExternalTypeSpec` の署名の受け入れ |
| return | Rust の値は六幅を内部に保持し、JSON は `returnedInteger` のみ。Lean の `ReportFlow.view` の返却成分は未知であり、旧の所属は全ての値を含む | `returnedWidths` と区間 v2 の reader、同じ予算の返却の近似を実際の例で確認 |
| 比較台本と manifest | 現行の段順・既存の分類と失敗の伝播、coverage と表層の reader、旧入力・版をソースと JSON で照合 | 二つの部分を合成し単機結果と照合。欠落・改変・0件の拒否と新形式の受け入れ |

実行したのは静的な照合、予算入力の生成、S-G の dry-run である。Lean のビルド、Rust のビルドとテスト、全比較、性能測定は未実施。区間 manifest の固定18入力・総除外30はソースで確認した。実行時に生成される30定義の理由別の全内訳は未取得であり、これを確定する作業は R50.02/.14 に割り当てた。F-LOCAL・F-CONN の見込みは暫定で、分割の実測ではない。

外部IDの JSON のタグと欄名は固定版 Lean 4.34.1 の `Lean.Elab.Deriving.FromToJson.mkToJsonBodyForInduct` を読んで確認した。現行の交換 reader を使った実行は群 A に割り当てた。

## RV-R50-plan の後の改訂と再点検

2026-11-20。レビュー取り込み直後の `3a0f62059d9c4b945869821929aa9d791cc9d663`（`m014/r50-plan`）を確認した。対象のソース、台本、manifest、試験と前段の実行記録を読み、[所見ごとの処置](../reviews/RV-R50-plan-handling.md) と R50 の詳細を改訂した。ここで得た件数は基準のファイルの静的な値である。今後の L.09 の衝突の再現と鍵の確定、混在のラムダの実入口、C19 の版と公開 API、F-LOCAL の実測は各単位の完了条件に置いた。

| 検査 | コマンド | 終了状態と結果 | 外側の時間 |
|---|---|---|---|
| 基準 | `git rev-parse HEAD`、`git branch --show-current` | 0。指定のレビュー版とブランチ | 0.1秒以内の読み取り |
| 基準の在庫 | `/usr/bin/time -p python3 -B <tmp>/inspect-r50.py` | 0。plan 170行、R50 の40・26・1行、旧 manifest の1,792入力、区間の名前、現行の入力18欄を再確認 | 0.03秒 |
| 鍵の出現、義務・時間・リンク | `/usr/bin/time -p python3 -B <tmp>/verify-r50-review.py <tmp>/r50-key-index.py` | 0。Markdown 8ファイル、相対リンク84（うち節あり36）、鍵の規則27と Lean のソース出現1,064、plan 40行・L70 19行、P1 13行・O124〜O144 21対、署名・形式19、判断13、Rust 28・Lean 15、合計2,075〜3,185分を確認 | 0.10秒 |
| 差分 | `/usr/bin/time -p git diff --check` と `git status --short` | 0。差分の空白と変更範囲を確認。新規文書の書式とリンクは上の静的検査に含めた | diff 0.04秒、status 0.1秒以内の読み取り |

静的検査の初稿では、plan の「受け持つ段・作業」を二欄と仮定し、除外の診断の前置形式と読者表の範囲行（8〜14）の数え方も誤っていた。各試行は終了1（各0.03秒）。三箇所を実ファイルに合わせて修正し、上表の再実行で確認した。鍵の索引の生成と照合の台本と出力は `<tmp>`。抽出条件と行の全数は [鍵の表](certificate-keys.md#2-ソース上の出現と照合) に記載した。

Rust の試験、Lean のビルド、全比較はこの改訂の検査に含めていない。F-CONN の値は旧入力への換算であり、新しい入力を含む全体とコールド build の所要は F-LOCAL の結果を使って更新する。

## RV-R50-plan-confirm の後の改訂と再点検

2026-11-20。処置の確認を取り込んだ `99fb3ec19e091af8179ac154fda2246506af4e80`、ブランチ `m014/r50-plan` を基準にした。[二回目の処置](../reviews/RV-R50-plan-handling.md#二回目) に、所見と判断、plan の枠との照合を記録した。鍵の根拠は [索引の生成台本](r50-key-index.py) と [照合台本](verify-r50-review.py)、比較の読者の抽出は [棚卸し](comparison-readers.md) にある。処理系・Lean・台本の本番ソースは読み取りだけで、ビルド・試験・全比較はこの改訂では実施していない。

| 検査 | コマンド | 終了状態と結果 | 外側の時間 |
|---|---|---|---|
| 索引の再生成 | `/usr/bin/time -p python3 -B <改造>/r50/r50-key-index.py` | 0。対象19ファイル、1,064出現。K06 に3出現、定理・証明は71出現 | 0.16秒 |
| 座標の比較 | `git show 5cfff0881:<改造>/r50/certificate-keys.md` を読み、`python3 -B -` で同ファイルの候補と照合 | 0。ファイル名と行・列の順序は1,064件とも一致 | 0.11秒 |
| O118 の基準の例 | `git grep -n -E '"obligation": "R10b' HEAD -- crates/benitoite/tests/desugar_export/{exchange-manifest.json,check_named.py}` | 0。二つのファイルに各1件の実在を確認 | 0.01秒 |
| 文書・所要・抽出の再照合 | `/usr/bin/time -p python3 -B <改造>/r50/verify-r50-review.py` | 0。Markdown 9本・相対リンク103件（節44件）、43単位・2,065〜3,170分、比較対象20ファイル、O118 の正35・負5、判断17件。入れ子のコメント・文字・文字列の空白化も確認 | 0.27秒 |
| 変更範囲 | `/usr/bin/time -p git diff --check` と `git status --short` | 0。変更は R50 の文書・照合台本と処置記録11ファイル | diff 0.04秒、status 0.1秒以内の読み取り |

照合台本の追加対照で文字のリテラルを表す文字列の記述を誤り、最初の試行が構文エラーで終了1（0.01秒）となった。記述を修正した後、上表の再照合が終了0となった。

## 群 A 方式の確認

群 A の基準は `b354944cabb3e7bf19d61332c685e5440a32e814`、レビュー対象は `0a2d3f468b1faeb63d3334edbcb5b872f1794cd0` である。2026-11-21 の [RV-R50.A](../reviews/RV-R50.A.md) は条件付きで可とした。

| 単位 | コミット | 結果 |
|---|---|---|
| R50.01 | `82376144d9a7f0898ee0bef1a9edff634a695763` | 旧台本の直接起動44件と、2部分の合成・再読・負例27件を確認した。 [R50.01 の結果](r50.01/results.md) |
| R50.02 | `42fc87508baaa1556ad3e0df2ab3150226fb0107` | 外部の資源同一性と返却近似の必須欄を少数入力で確認した。 [R50.02 の結果](r50.02/results.md) |
| R50.03 | `0a1a7fb50621b7d82b152622422fcf0add56779b` | 接続例を書き出し、Lean の実入口で証明書を再生した。Rust の採用問い合わせと観測の有無の比較は後へ移した。 [R50.03 の結果](r50.03/results.md) |
| R50-L.01 | `a2a590ca133027a332ffe110e06a15e776617f68` | 鍵の索引を作り、手書きの証明葉を実入口と独立カーネルで確認した。 [R50-L.01 の結果](r50-l.01/results.md) |
| R50-L.09 | `127115380c8345ca37ca41e093c5268fbca0c135` | 鍵の衝突を6入力で再現し、鍵の割り当てを改めた。正負例と索引の出現集合を確認した。 [R50-L.09 の結果](r50-l.09/results.md) |
| R50.03b | `38598548dace5b0f81a97e3a5f6de20f1f78cbde` | 確定した鍵で明示 return の葉を再照合した。正例1件を受理し、旧パス・欠落・番号違いの3件を拒否した。 [R50.03b の結果](r50.03b/results.md) |
| R50-L.02 | `9918b7a11555f8bba29441d3d7da511db17cf8f3` | 外部表・C19 の効果・return の必須欄を Lean の局所例で確認した。 [R50-L.02 の結果](r50-l.02/results.md) |
| R50.A-fix3 | — | 二つの処置を合わせた版で索引の照合記録を更新し、01-12 の規範と理由、Rust の参照コメント、C1 の計画を修正した。 [R50.A-fix3 の結果](r50.a-fix3/results.md) |

取りまとめは R50.03 の範囲を分け、Lean の鍵の再照合を R50.03b に割り当てた。Rust の採用問い合わせの観測と Lean との照合は R50.09a に、観測の有無で全診断と受理が等しいことの確認はプログラム全体の入口を作る R50.09 に移した。J50-2 の再判定は R50.09a の局所結果で行う。 [起動単位](units.md) [J50-2 の条件](detail.md#j50-2-の選択肢)

群 short A は計画から外した。群 A の基準からレビュー対象まで `crates/benitoite/src`、ワークスペースとクレートの `Cargo.toml`、`Cargo.lock` に差分が0件だったためである。R50.03b は処理系の作業木で Lean の `surfaceCheck` を一からビルドした。初回は20分の上限に達して停止し、同じ作業木で増分ビルドを完了した。 [R50.03b の再生記録](r50.03b/results.md#lean-の再生)

| 群 A の完了条件 | 状態 | 根拠と引き継ぎ |
|---|---|---|
| TODO-358 の処置 | 処置済み | R50-L.09 は衝突した6入力の正負例を確認した。R50-L.09a は鍵の非一致を推論に結び付け、R50.A-fix3 は 01-12 の規範と理由、Lean に対応する鍵、Rust の参照コメントを修正した |
| 全鍵の索引 | 局所照合済み | 二つの処置を合わせた版の 19 ファイル・1,086 出現（うち T は 106 件）と補足 200 出現を確認した。`verify-index.py` と `verify-r50-review.py` はともに終了 0 である。 [照合結果](r50.a-fix3/results.md#完了条件と局所検査) |
| C19 の形 | 満たした | R50-L.02 で例の形を確認した。計算による照合は R50-L.04a が担当する |
| 証明書の実問い合わせ | 後へ移した | C3 の鍵と C4 の手書きの証明書を R50.03b で照合した。Rust が採用した葉との照合は R50.09a、C1 の全診断と受理の同値は R50.09 の完了条件である |
| 外部の資源同一性 | 満たした | R50.02 で確認し、C10 の資源番号は `ExternalTypeSpec.resource: u32` とした |
| return の必須欄 | 満たした | R50.02 と R50-L.02 で局所の読者と例を確認した。本番の読者は R50-L.08 と R50.13 が担当する |
| 計画/部分報告と合成 | 満たした | R50.01 の例と R50.A-fix の環境照合を確認した。生報告からの再計算は R50.18、入力在庫との照合は R50.18a が担当する。 [R50.A-fix の検査](r50.a-fix/results.md) |
| 変更範囲と C1〜C19 の確定 | C1 の配置を確定、C2 は後続で試行 | 2026-11-21、取りまとめは設計者の J50-12 の答えに従い、`crates/benitoite/Cargo.toml` に既定で無効の `formal-exchange` を置くと決めた。R50.09 に manifest の編集と機能付きのビルド・Clippy・関連試験を割り当てた。C2 の既定の来歴は R50.09a で識別を試す。C3/C4 は固定した1葉で形式を確認済みであり、全構成子の書き出しは R50.07、実入口への接続は R50.09 が担当する。 [分岐する判断](signatures.md#分岐する判断) |
| J50 の必要な回答 | 満たした | 2026-11-21 に了承済みである。J50-2 を決め直す条件の判定は R50.09a へ移した |

### 作業末の検査と受け入れ

| 項目 | 対象の関係状態 | 結果・件数・根拠 |
|---|---|---|
| 作業末の work | 一回目 `0a2d3f468`（基準 `b354944ca`）。二回目 `97d88a012`（基準 `0a2d3f468`）。三回目 `db5e1e850`（基準 `97d88a012`）。どれも `scripts/check.sh --level work` の選ぶ単位を別機三台と手元に分けた（[一回目](work-A/summary.txt)・[二回目](work-A2/summary.txt)・[三回目](work-A3/summary.txt)） | 一回目は `policy_selftest` の `test_formal_remaining_batch3_profiles_and_failure_propagation` だけが `expected corpus17` で失敗した（`scripts/check/test_policy.py` の擬似の入力が corpus 16 のまま。基準 `b354944ca` でも同じく落ちる、R30 の L1 D4e から残った古さ）。R50.A-fix の続きで版を読み手から読む形に直し、取りまとめが全 32 件の成功を確かめた。ほかの単位（fmt・lint・lib・関係する統合試験・Lean の既定のビルド・source_rules・skill_generated・spec_tally・手元の random_programs）は終了 0。二回目（Lean の既定のビルド、spec_tally・spec_examples・policy_selftest）と三回目（fmt・lint・lib・source_rules・skill_generated・spec_tally・関係する統合試験・random_programs）は全て終了 0 |
| sandbox 外の確認 | 同じ三回の work | 別機と手元の work に、sandbox で落ちる `runtime::io::http::tests` と golden の `network/` を含む lib と統合試験が入り、全て終了 0 |
| RV-R50.A の処置の確認と群 A の受け入れ | `db5e1e850` | [RV-R50.A](../reviews/RV-R50.A.md)（条件付きで可、中 4・軽 4）を R50.A-fix・R50-L.09a で処置し、[RV-R50.A-confirm](../reviews/RV-R50.A-confirm.md)（条件付きで可、新しい中 2・軽 4）を R50.A-fix3 で処置した。R50.A-fix3 の後は確認を繰り返さず、取りまとめが `r50-l.01/verify-index.py`・`verify-r50-review.py`・`formal_plan.py --self-test` を走らせ直して終了 0 を確かめた。群 short A は処理系の `crates/benitoite/src` の差分がコメントだけなので走らせない（計画からのずれ）。C1 は設計者の J50-12 の答えの実装の形として取りまとめが決めた。群 A を受け入れた（2026-11-21、取りまとめ） |

## 群 B 型・宣言・脱糖

| 単位 | 担当 | 結果とコミット |
|---|---|---|
| R50-L.03 | Codex（Lean） | 交換の変換で整数のリテラルの値域を照合し、依存の関数・guard・別名の形成の例を足した（`b347a5c8a`） |
| R50-L.04 | Codex（Lean） | 交換の準備で、参照の閉包の外も含めて data の形成と変性を検査した（`984bcd686`） |
| R50-L.04a | Codex（Lean） | 交換の版を corpus 18・組込みと標準の宣言の表 9・coverage 8 にし、効果の所属と発行、範囲の具体化を先に置いた（`a4bc0851f`） |
| R50-L.03b | Codex（Lean） | 設計者の決定により、依存の穴の部分適用と、結果型が自分の引数を参照する明示のラムダを受理する規則を足した。corpus 18 の注釈を新しい読み方にそろえた（`8162a5c31`） |
| R50.04 | Codex | 篩と値の束縛の書き出し（`31d70c085`） |
| R50.05 | Codex | 一回目は止まり（`277747925`）、編集の範囲を広げて再開した。`TypeckOutput::alias_declarations` を足し、別名・record・tester を宣言順に書き出した（`813e55b7f`） |
| R50.06 | Codex | 一回目は止まり（`1e5ca831a`）、R50-L.03b の後に再開した。`dependentFn`・`dependentLam` を書き出し、`l40-collections::main` を比較へ戻した（`8fa3a994d`） |
| R50-L.Bfix・R50.Bfix | Codex | [RV-R50.B](../reviews/RV-R50.B.md) の処置（`cc4684574`・`9b3dababb`） |

### 取りまとめの判断と設計者の決定

- 設計者の決定（2026-11-21）: R50.06 が見つけた P1 の食い違い（処理系だけが受理する、依存の穴の部分適用と、結果型が自分の引数を参照する明示のラムダ）は、処理系で断らず、Lean を先に広げる（R50-L.03b）。
- 取りまとめの判断: R50.05 の編集の範囲に `crates/benitoite/src/typeck/{decls,mod}.rs` を足し、型検査の出力に別名の検査済みの宣言の欄を足した（既存の欄と同じ形で、判定は変えない）。
- 取りまとめの判断: corpus 18 のラムダの注釈と部分適用の穴の型の注釈を、新しい読み方（先行する束縛の下で読む）にそろえた。版 17 の読み手は変えない。旧の入力を見分ける印は足さない。
- 取りまとめの判断: RV-R50.B の中-1（構成子の部分適用の読み方）は、Lean を新しい読み方にそろえた（R50-L.Bfix）。中-2（潜在の効果だけが引数に依存する明示のラムダで終了 3）は群 B より前からの不具合で、docs/todo の TODO-360 に登録した。
- R50-L.03 と R50-L.04 は Lean の側で断る形を増やした。処理系の今の書き出しでは、どちらも Lean に断られる入力を出さない（取りまとめとレビューで確かめた）。

### P1 の状態（群 B の締め）

段末のレビューの観点 4 軽-7 により、F-CONN の 5 回目の後に表を置いた（[R50.20v](r50.20v/results.md#p1-の状態の表の結び直し)）。

| 区分 | 入力 | 状態 | 受け手 |
|---|---|---|---|
| 群 B で解いた | R50.06 が見つけた二つの形（依存の穴の部分適用、結果型が自分の引数を参照する明示のラムダ） | R50-L.03b で Lean を広げて解いた。F-CONN 5 では元の対象 `testdata/stdlib/l40-collections.bnt` の program と `fn:43` が matched、書き出しの試験 `export_dependent_lambda_annotations` が成功（[評価](r50.20/fconn5-evaluation.md#r5020-の行の本体)） | 済み |
| P1 ではない | RV-R50.B の中-2（潜在の効果だけが引数に依存する明示のラムダで終了 3） | 処理系の不具合（終了 3）で、P1 の差ではない | docs/todo の TODO-360 |

### 作業末の検査と受け入れ

| 項目 | 対象の関係状態 | 結果・件数・根拠 |
|---|---|---|
| 作業末の work | 一回目 `8fa3a994d`（基準 `561e7da2d`）。二回目 `9b3dababb`（基準 `8fa3a994d`）。どちらも別機三台と手元に分けた（[一回目](work-B/summary.txt)・[二回目](work-B2/summary.txt)） | 全て終了 0。Lean の既定のビルドは mpgz690edgew で 2,501 秒・2,287 秒かかり、見込みの 2 倍を超えた（表層の推論の中心を変えたため。分割の重みを直した） |
| 群 short B | 前 `561e7da2d`、後 `711251782`（[記録](../../../../tools/bench/results/2026-11-21-71125178-r50-groupB-vs-A/alerts.json)） | 92 件の全てが判定不能（差が計時のぶれ以下か標本の不足）で、退行の疑いは 0 件 |
| RV-R50.B の処置の確認と群 B の受け入れ | `711251782` | [RV-R50.B](../reviews/RV-R50.B.md)（条件付きで可、中 3・軽 5）を処置し、[RV-R50.B-confirm](../reviews/RV-R50.B-confirm.md) は処置は可。残りの軽い所見は R50.07 と R50-L.05 の依頼に足す。群 B を受け入れた（2026-11-21、取りまとめ） |

## 群 C 完成表と実入口、照会・応答・再検査の一巡、束

群 C は、群 B の受け入れ `29802d4a8` から始めた。R50-L.06（全件表と完成表、実入口の新しい保証）の前半の単位は [R50-L.06 の受け入れ](r50-l.06/acceptance.md) にまとめた。下の表は R50-L.06 の受け入れの後の単位である。

| 単位 | 担当 | 結果とコミット |
|---|---|---|
| R50-L.06ar | Codex（Lean・Rust） | L.06ap の二つのレビューの処置。固定例の `ret`、範囲付きの呼び出しの恒久の検査、契約の証人、資源の記録の観測（`ad4f04c35`）。R50-L.06 の受け入れ（`0f67e3ba9`） |
| R50-L.06as | Codex（Lean） | 束で受理した標準の本体と実装を実入口の準備へ。標準の取得関数の二重登録をまとめる（`4ea985146`） |
| R50-L.06at | Claude（Lean） | 等しさの比較を順序の符号から外し、入口の起動を 8〜15 秒から 0.28〜0.40 秒に（`a5e97d020`） |
| R50-L.07a | Codex（Lean） | 実入口から照会（C2）を書き出す `--write-queries`（`c3561b0cb`） |
| R50-L.07b | Codex（Lean） | Rust の応答（C3）を読んで実入口で再検査する（`13079e804`） |
| R50.09 | Codex | Lean の照会に答える Rust の受け口 `answer_proof_queries`（`1ad9ad60f`） |
| R50-L.07c | Codex（Lean） | 設計者の決定により、全域モデルで構成値の欄の解釈を引数の解釈に揃え、整数の位置の射影を簡約する（01-12 の変更。`14d07a722`） |
| R50-L.07 | Codex（Lean） | 再検査の受理から型付けへの接続、受理した任意の入力での応答契約の存在 `checkCanonical_response_exists`（`d672b6f56`） |
| R50.09b | Codex | レコードの射影を含むゴールを Rust でも Lean と同じ簡約で解く（`73fd45f41`） |
| R50.11 | Codex | 外部型を区間の型付き材料に残し、外部理由による除外を 0 件に（`9c8d4cd01`） |
| R50.09c | Codex | 案 A のためだけの観測の差し込み口と専用試験を戻す（`cef282c8e`） |
| R50-C.close-a | Codex | 束の全照会に証明書がある 6 定義を受理、残り 16 定義の調査と見積もり（`52996d30e`） |
| R50-C.close-b | Codex | 残り 16 定義を受理し、束 1〜8 を実現 550・受理 550 にして実入口へ接続（`e71e52969`） |
| R50-C.close-c | Codex | `k4`・`g3`・`opaque-wrapper-key` を一巡で受理（`6db168c60`） |
| R50-C.review-fix | Codex | 群 C のレビューの処置（[結果](r50-c.review-fix/results.md)） |

### 取りまとめの判断と設計者の決定

設計者の決定は改造の README の 2026-11-22・23 の項にある（受け入れの条件、篩の模倣、信頼条件、起動の性能、応答契約の存在の系、束の本体の接続、P1 の範囲外、レコードの射影と論理のモデル、型付きの呼び出しに限った補題、束の残りを群 C で直すこと、`match` などの注釈、上限を上げた探索の証明書、射影の簡約の範囲、標準の本体の固定証明書と上限、`json-pure` の引き渡し、範囲外の集合）。取りまとめの主な判断は次のとおりである。

- R50-L.06as: 標準の取得関数の衝突は利用者の名前との衝突ではなく二重登録と判断し、同じ束縛だけをまとめた（違う束縛と利用者の名乗りは拒否のまま）。
- R50-L.07: 正規名の準備に資源の照会の結果型の検査を足すことを認めた（壊れたカタログを拒否するだけで、正しいカタログでの判定は変えない）。
- R50.09b・R50-C.close-b: 書き出しの注釈の条件を、関数の宣言の結果の型に改めた（取りまとめが付けた「本番が下ろした型に限る」は設計者の決定より狭かった）。
- R50-C.close-b: 精密な加算を標準の本体の定義に限った。束の受理を実入口へ接続する作業（カタログの作り直し、固定証明書、演算子の表と上限）を同じ単位で行った。
- R50-C.review-fix: 受け手の無い引き渡しに、R50.13・R50.17・R50.18a の完了条件を足した。

### P1 の状態（群 C の締め）

| 区分 | 入力 | 状態 | 受け手 |
|---|---|---|---|
| 群 C で受理にした | manifest の 11 件（`process_run`・`list_functions`・`l40-collections`・`generated-record-property` など）、`old-ip`・`request-errors`、`k4`・`g3`・`opaque-wrapper-key`（一巡で）、`request-in`・`ranged-valid`・範囲付きのメソッド、レコードの射影の固定入力 | 受理 | 済み |
| 範囲外 | カタログの対象外の操作を使う入力。golden 24 件・生成 1,000 件（入力ごとの対象外の名前を照合報告に記録） | 受理・拒否と別に数える | R50.17・R50.21・F-CONN |
| 残る P1 の差 | `json-pure` の 3 件、`width-arithmetic` の fn:43、`f04_list_spread`、`json-wasm-same`、golden の全件入口の不一致 20 件（17 入力） | 拒否または未確定 | R50.17 |
| 照合の台本の差 | `check_batch3.py`・`check_named.py` が証明書を渡さないので `k4`・`g3`・`opaque-wrapper-key` が失敗のまま | 一巡では受理 | R50.17 |
| 交換の版 | 区間の表層の版（Lean 18・処理系 17） | 区間の実読者で終了 2 | R50.13 |
| manifest の過不足 | manifest に無い golden の 40 入力 | 範囲の照合だけ | R50.18a |

### 作業末の検査と受け入れ

| 項目 | 対象の関係状態 | 結果・件数・根拠 |
|---|---|---|
| 各単位の作業末の work | 各単位の results.md の「作業末の work」の節 | 全て終了 0。lib の HTTP の試験は sandbox の外で実行した |
| 群 C の処置の後の work | `2278c60a0` を基準に、処置の後の作業木 | 終了 0、245 秒。fmt・lint_default・lib_default（`2138 passed; 0 failed; 34 ignored`）・tests_related（`desugar_export` 87、`refinement_domains` 80）・source_rules・skill_generated・spec_tally・spec_examples（7）・policy_selftest・formal_build。生のログ 214,092 バイト、SHA-256 `1d337ca7f6ff74b8d2e00c7f7743e5fb93b7836365c12a43adf507a594db88f8` |
| 束 1〜8 | R50-C.close-b の後 | 実現 550・受理 550・受理待ち 0（[R50-C.close-b](r50-c.close-b/results.md)） |
| 群 short C | 前 `29802d4a8`、後 `6db168c60`（[記録](../../../../tools/bench/results/2026-11-23-6db168c6-r50-groupC-vs-B/alerts.json)） | 93 件の全てが判定不能（差が計時のぶれ以下）で、退行の疑いは 0 件。見落とさない 4 点（`runtime-list-short`・`interval-range-256`・`classes-300`・`higher-0-300`）の差は +1.2%・−0.7%・−0.9%・+2.3% |
| 群 C のレビュー | `2278c60a0` | [RV-R50.C-a](../reviews/RV-R50.C-a.md)（Lean と設計書）は可。[RV-R50.C-b](../reviews/RV-R50.C-b.md)（Rust と試験と記録）は条件付きで可で、処置の確認の残りの条件（受け手の表）は上の表と [R50-L.06 の受け入れ](r50-l.06/acceptance.md) の追記で閉じた。群 C を受け入れた（2026-11-23、取りまとめ） |

`check-formal.sh` の通しの実行は、区間の版の差（R50.13）、`json-pure` の 3 件と golden の残りの P1 の差（R50.17）、manifest の過不足（R50.18a）で今は失敗する。全比較は受け手の単位の後に行う。

## 群 D return・区間・範囲

群 D は、群 C の受け入れ `13e4be4ae` から始めた。

| 単位 | 担当 | 結果とコミット |
|---|---|---|
| R50.12 | Codex | 区間の identity の 30 名と VM の 32 名を、依存する関数型を保って比較へ戻した（`2a8961ece`） |
| R50-L.08a | Codex（Lean） | 予算付きの区間解析が明示の `return` の値を正常値と別に保持する（`66e2a821d`） |
| R50-L.08b | Codex（Lean） | 返却値の所属を証明した。返却域を確定できないとき（未対応・停止・腕の読み飛ばし）は全値域を読む（`ba7737448`。RV-R50-L.08a の処置を含む） |
| R50-L.08 | Codex（Lean） | 区間の交換の版 2 の読み取りと比較（`e8d57885c`） |
| R50.13 | Codex | 返却域の書き出しと、区間の書き出しの表層の版 18 への切り替え。返却域を確定できないとき Rust も全値域を出す（設計者の決定。`bddc985d2`） |
| R50.14 | Codex | 区間の観測の全ての行に `kind` を必須にし、所有の台帳を照合した（`4cfe8df06`） |
| R50-L.10 | Codex（Lean） | At と σ、未変換の表層の実入口（`b39827477`） |
| R50-D.lfix | Codex | RV-R50-L.10（L.08 と L.10）の処置（`457442775`） |
| R50.15a | Codex | 明示の篩の検査を型実引数とともにコアへ書き出す（`74e10ea68`） |
| R50.15 | Codex | P1 の固定 13 鍵と At の 37 行。減算の関係・混在ラムダ・演算子の写しの三つの P1 の差を解いた（`ce4414891`） |
| R50-D.review-fix | Codex | 群 D のレビューの処置（`506d906c5`） |

### 取りまとめの判断と設計者の決定

設計者の決定は改造の README の 2026-11-24 の項にある（区間解析が未対応のときの返却の域、返却域の照合の力と TODO-363）。取りまとめの主な判断は次のとおりである。

- R50-L.08b: 返却域を確定できないときは全値域を読む（R50-L.08a の停止の扱いと揃える）。
- R50.14: 区間の観測の全ての行に `kind`（`whole`・`definition`・`separate`）を必須にし、交換の版は 2 のままとした（[signatures.md](signatures.md) の C12）。
- R50.15 と群 D のレビューの中-1: 群 C の「精密な加算は標準の本体に限る」を、証明済みの署名から導ける写しに限って利用者のプログラムにも広げた（P1 の差を解くため）。golden の通常 410 件で Lean の受理の減少は 0 件だった。
- 編集範囲の追加（R50.12・R50.13・R50.14・R50.15・R50-L.08）は、各単位の results.md に書いた。

### P1 の状態（群 D の締め）

| 区分 | 入力 | 状態 | 受け手 |
|---|---|---|---|
| 群 D で解いた | 区間の表層の版の差（Lean 18・処理系 17）、P1 の固定 13 鍵の不一致 3 件（減算の関係・混在ラムダ・演算子の写し）、混在ラムダの変種 3 件 | 解消 | 済み |
| 残る P1 の差 | 長さ付きのリストを作る関数（混在ラムダの変種）、群 C から渡した `json-pure` の 3 件・`width-arithmetic`・`f04_list_spread`・`json-wasm-same`・golden の不一致 | 拒否または未確定 | R50.17 |
| 逆変の対照 | 開いた範囲を Top の関数へ渡す対照（Rust は E0519） | 未照合 | R50.16c |
| 照合の力 | 返却域の非 Top から全値域になった件数（`programs` の本体 7,454・独立入力 71,307） | 言語仕様と受理・拒否・警告には影響しない | docs/todo の TODO-363 |

### 作業末の検査と受け入れ

| 項目 | 対象の関係状態 | 結果・件数・根拠 |
|---|---|---|
| 各単位の作業末の work | 各単位の results.md の「作業末の work」の節 | 全て終了 0 |
| 群 D の処置の後の work | `7888acacc` を基準に処置の後 | 終了 0、319 秒。lib `2139 passed; 0 failed; 34 ignored`、統合試験 4 ターゲット失敗 0、policy_selftest・formal_build。SHA-256 `286b52d6d325c7e786284d7eb229603a030ee69d0c9ca7f1174ce2360fa0a325` |
| 区間の全比較 | 処置の後 | 10 系統で本体 101,043 件と負例 20 種を照合し、manifest の再検証まで通過（[R50-D.review-fix](r50-d.review-fix/results.md)） |
| 群 short D | 前 `13e4be4ae`、後 `ce4414891`（[記録](../../../../tools/bench/results/2026-11-24-ce441489-r50-groupD-vs-C/alerts.json)） | 94 件の全てが判定不能で、退行の疑いは 0 件。見落とさない 4 点の差は +1.1%・−0.6%・−2.0%・+3.2% |
| 群 D のレビュー | `7888acacc` | [RV-R50.D](../reviews/RV-R50.D.md) は条件付きで可（中 6・軽 5）。処置の確認は可。残りの軽-6 と P1 の表の更新は上の表と units.md で閉じた。群 D を受け入れた（2026-11-24、取りまとめ） |

## 群 E 全入力と局所の比較

群 E は、群 D の受け入れ `8cfa96f43` から始めた。計画の単位に加え、R50.17 の一巡で見つかった差を設計者の決定（改造の README の 2026-11-24 の項）に従って直す単位を足した。

| 単位 | 担当 | 結果とコミット |
|---|---|---|
| R50.16a・R50.16・R50.16b・R50.16c | Codex | O012・O079・O124〜O144 の必須の鍵を独立の期待で固定した（各 14 鍵。`01fe19dc4`・`cbbd5b254`・`5a5037f8f`・`a630f442b`） |
| R50-L.11 | Codex（Lean） | 分割される読み手と実入口、`--proof-steps`、C17 の報告（`52e2c284c`、レビューの処置 `8bf79a712`） |
| R50.17 | Codex | 段を実行する台本を公開の `prepare`・`run`・`merge`・`verify` へ移した。版 9 への追随と標準の準備の期待の修正（`258ce7569`・`f19971a81`・`c0616f223`） |
| R50.17a | Codex | 応答器がリストのリテラルと `Bytes.fromList` の長さを証明する（`f4e1e9bce`） |
| R50-L.13 | Codex（Lean） | `with` の資源名の写し、証明書の候補別の再生、プログラムの網羅性の交換の版 9（`f11dcdf77`） |
| R50.17e | Codex | 末尾の `match` の結果の型と `shadow` の束縛の型の書き出し（`3fff7a97b`） |
| R50-L.13b | Codex（Lean） | 照会の収集での固定の証明書の候補別の適用と、枝の事実を仮定しない再検査（`267009851`・`5450ce6b0`・`8c0dc365c`） |
| R50.17p | Codex | 大きな入力の所要の調査（命題の探索の場合分け。`5804d65a6`） |
| R50-L.14・.14b・.14c | Codex（Lean） | 探索の上限と矛盾の索引、目標の連言を分ける手順、なくてもよい事実の打切りと比較用上限の超過の数え方（`abcf1b1bd`・`564c806da`・`f7764b336`） |
| R50.18a・R50.18 | Codex | 二つの manifest の是正と結合・読み戻し（`54f3c03f8`・`466eef9b2`） |
| R50-E.flocal | Codex | F-LOCAL の二つの試行束（`551db9c4f`） |
| R50-E.fix | Codex | 群 E のレビューの処置（`1b05daafe`） |

候補は `m014/r50-e-int` で三つの系列を合わせた（`cd861d3c3`・`a2f31c51f`）。衝突は README・units.md・`formal/tests/CertificateScan.lean` で、両側を残した。

### 取りまとめの判断と設計者の決定

設計者の決定は改造の README の 2026-11-24 の項にある（R50.17 で残った P1 の差、大きな入力の所要、開いた範囲の網羅性の比較、Lean の命題の探索の上限、目標の連言を分ける手順、なくてもよい事実の打切り、比較用上限の超過の数え方、段末のレビューの時期、束縛の型の注釈の位置）。取りまとめの主な判断は次のとおりである。

- R50.17 の P1 の原因の表のうち、書き出しの側に原因がある `f04_list_spread`・`f02_bindings` は R50.17e に、固定の証明書の候補別の扱いは R50-L.13b に回した（いずれも 2026-11-24 の決定の範囲）。
- C17 の件数（再利用・追加の照会）は報告の欄を足さずに数える（R50-L.11 のレビューの処置）。
- `opaque-wrapper-key` は合わせた版で外部の照会が 0 件・再検査 1.89 秒になったので、一入力の上限の例外は設けない（RV-R50.E の中-3）。

### P1 の状態（群 E の締め）

| 区分 | 入力 | 状態 | 受け手 |
|---|---|---|---|
| 群 E で解いた | 群 C・D・L.11・R50.16b・.16c から R50.17 へ渡した入力（json-pure の 3 件と json-wasm-same、k4・g3・opaque-wrapper-key、width-arithmetic、f04_list_spread、f02_bindings、golden の不一致 20 行、長さ付きのリスト、list-literal-length・bytes-element-boundaries、検査済みの添字の 2 件、at-open-io、generated-record-property） | 合わせた版で、引き渡しの 31 入力と旧バッチの 81 入力（重複を除き 109 入力）を通し直し、比較の完了 67・処理系の拒否 42・不一致と打切り 0（[R50-E.fix](r50-e.fix/results.md)） | 済み |
| 全件での確認 | 束縛の型の注釈（2026-11-24 の決定）による新しい拒否が 0 件であること、`check_programs` の全件、段ごとの上限 | 未実施 | R50.20（F-CONN） |
| 範囲外 | 生成入力 1,000 件（`TaskGroup.open` を参照） | カタログの対象外として数える | 済み |
| 前の群から閉じた行（F-CONN 5） | 群 C の範囲外の golden 24 件 | F-CONN 5 で `notComparable/outOfScope` の 24 行が承認済みの期待と全欄一致（[評価](r50.20/fconn5-evaluation.md#r5020-の行の本体)）。生成入力は段末の処置で範囲内に戻った | 済み |
| 前の群から閉じた行（F-CONN 5） | 群 C の manifest の過不足（golden の 40 入力） | [R50.18a](r50.18a/results.md#完了条件と局所検査) の `added=40` で固定の入力表に足した。F-CONN 5 の `named-final` で `final input routing: 1832 inputs, identifiers, exclusions, scopes and coverage agree` | 済み |
| 前の群から閉じた行（F-CONN 5） | 群 D の逆変の対照（開いた範囲を Top の関数へ渡す形） | [R50.16c](r50.16c/results.md#枝逆変の-c2c3) で Lean の `open-range-top-callback` の拒否を確かめた。F-CONN 5 の `entry-acceptance` で `contravariant-value-bad`・`contravariant-paren-head` を拒否、`contravariant-value`・`contravariant-open-range-forward` を受理（終了 0）。Rust の E0519 は `coverage_export::refinement_comparison_source_diagnostics` の成功で照合した | 済み |

### 作業末の検査と受け入れ

| 項目 | 対象の関係状態 | 結果・件数・根拠 |
|---|---|---|
| 各単位の作業末の work | 各単位の results.md の「作業末の work」の節 | 全て終了 0（R50-L.13 は初回の lint の失敗を直して再実行） |
| 合わせの Lean の既定のビルド | `a2f31c51f` | 終了 0、1,875 秒、`sorry` 0。`formal/tests/CertificateScan.lean` は終了 0 |
| 候補の work | 基準 `9b837871f` | 終了 0、31 秒（spec_tally・spec_examples 7 passed・formal_build）。SHA-256 `9b0eb07295d2a615e7bfab22e14d90dc3e5f103697a777882b22123825e4b7d6` |
| S-G | `scripts/check.sh --level stage --base 8cfa96f43 --only tests_related --test property_library --test declarations --test desugar_export --test coverage_export` | 終了 0、68 秒。`property_library` 21・`declarations` 37・`desugar_export` 95・`coverage_export` 5 が成功、失敗 0。SHA-256 `4ce8a729d6ae040d357fe80c73737ede8538eea98463946ed339fd3614ad23a0` |
| F-LOCAL | `551db9c4f` | 束 1 は 521 秒、束 2 は 55 秒。比較の不一致 0、標準の束 550/550（[R50-E.flocal](r50-e.flocal/results.md)） |
| 群 short E | 前 `8cfa96f43`、後 `551db9c4f`（[記録](../../../../tools/bench/results/2026-11-24-551db9c4-r50-groupE-vs-D/alerts.json)） | 94 点のうち 91 点が判定不能、3 点が達成で、退行の疑いは 0 件。見落とさない 4 点の差は −0.5%（higher-0-300）・+3.8%（classes-300）・+2.2%（interval-range-256）・+0.7%（runtime-list-short） |
| 処置の後の work | 基準 `427c85414` | 終了 0、231 秒。lib `2140 passed; 0 failed; 34 ignored`、`desugar_export` 95 passed。SHA-256 `88cff699ecd8d4e706dd5ee71aca54cb0b5d4372c328473be9e62c9de29a1642`。`coverage_export` は別に 5 passed（1 ignored） |
| 群 E のレビュー | `551db9c4f` | [RV-R50.E](../reviews/RV-R50.E.md) は条件付きで可（中 7・軽 6）。manifest の変更行を承認した。[処置の確認](../reviews/RV-R50.E-check.md)は可。残りの軽は R50-L.12・R50.20 の行に引き渡した。群 E を受け入れた（2026-11-24、取りまとめ） |

## 段末のレビュー（F-CONN の前）

設計者の決定（2026-11-24）で、段末のレビューを F-CONN の前に行った。群 F の単位（R50.21・R50.19・R50-L.12）を合わせた版の `review/r50-stage`（`7cd3942b3`。R50.20a の `71b2b0b21` はこの版の祖先でなく、レビューの範囲に入っていなかった。2026-11-26 に取りまとめが `git merge-base` で確かめて訂正した）を公開し、ChatGPT Pro へ依頼したが、セキュリティの判定で受け付けられなかった。設計者の指示で、Claude（Opus のサブエージェント）が四つの観点に分けて行った。

| 観点 | 判定 | 主な所見 | 処置の確認 |
|---|---|---|---|
| 1 一巡の健全性、固定の証明書と標準の束 | [条件付きで可](../reviews/RV-R50-stage-1.md)（中 1） | 比較用の倍率が Lean の内部の探索にも掛かる | [可](../reviews/RV-R50-stage-1-check.md) |
| 2 Lean の探索とモデル | [条件付きで可](../reviews/RV-R50-stage-2.md)（軽 3） | 01-12・07-04 への写し、連言の分割の後退 | [可](../reviews/RV-R50-stage-2-check.md) |
| 3 書き出しの注釈と型検査器 | [条件付きで可](../reviews/RV-R50-stage-3.md)（中 1） | `with` を挟む本体の結果型の注釈と番号のずらし | [可](../reviews/RV-R50-stage-3-check.md) |
| 4 P1 の範囲と比較の台本 | [条件付きで可](../reviews/RV-R50-stage-4.md)（重 1・中 3） | 生成入力 1,000 件が範囲外で比較の 97.9% が外れる、非一致の行の期待、600 秒の打切りの経路、`formal-check` の試験の入口 | [可](../reviews/RV-R50-stage-4-check.md) |

いずれの観点も、受理を誤って増やす経路と P1 の違反の例を見つけなかった。設計者の決定（2026-11-25）は、生成器に範囲内の P1 用の形を作ること、F-CONN で倍率 1 の実入口を並べて受理の差を数えることである。処置は [Rust と台本](r50-s.fix/results-rust.md)（`2d821d543`）と [Lean と設計書](r50-s.fix/results-lean.md)（`e4ad91c05`）で、合わせた版 `9aa805c89` の work は終了 0（793 秒、spec_examples 7 passed・formal_build）、SHA-256 `433126263f00f90fb943b0228aabe462f5fe63e5735a25ef8e0c37c001c83c0a`。残りは R50.20 の行に引き渡した。

## 群 F 全接続・処置

群 F は、群 E の受け入れ `1a3622656` から始めた。計画の単位（R50.21・R50.19・R50.20、R50-L.12）に加え、F-CONN の失敗と設計者の決定（改造の README の 2026-11-24〜26 の項）に従って直す単位を足した。2026-11-25 の設計者の決定（作業の担当）は、11-27 の朝までの実装・処置・レビューを Claude（Opus のサブエージェント）が行うとした。単位の記録の多くは担当を書いていないので、次の表には担当の欄を置かない。

| 単位 | 結果とコミット |
|---|---|
| R50.21 | 既定で無効の機能 `formal-exchange` に、一つのプログラムの Rust と Lean の判定を並べる `benitoite formal-check` を加え、macOS と Linux で配布の形を検査した。[RV-R50.21](../reviews/RV-R50.21.md) は条件付きで可、[処置の確認](../reviews/RV-R50.21-check.md)は可（`29993a89b`、処置 `bf40e8e67`・`40475883e`） |
| R50.19 | R60・R70・K10 へ渡す入口と読者の在庫。O107・O112 を再集計し、[入口表](r50.19/entry-inventory.json)を置いた（`bfdb57fb4`） |
| R50-L.12 | F-CONN 前の Lean の監査（定義・言明・仮定の対応と、照会から受理までの失敗の伝わり方）。[RV-R50-L.12](../reviews/RV-R50-L.12.md) は条件付きで可、[処置の確認](../reviews/RV-R50-L.12-check.md)は可（`9f41a1592`） |
| R50-S.fix | 段末のレビュー（F-CONN の前）の処置。上の節に書いた（`2d821d543`・`9aa805c89`） |
| R50.20a | F-CONN の実行前の準備。起動ごとの時間の上限と書き出しの構成を計画に固定し、C17 の読み戻しと、処理系が拒否した入力の C16 を加えた（`71b2b0b21`） |
| R50.20b | 独立の資料が足りなかった整形用の断片の拒否 26 件の期待を固定し、期待 442 行を起草し、四機への割り振りを決めた（`6b7562d38`。起草の確認 `7e9d3b21f`、独立レビュー [RV-R50.20b-expect](../reviews/RV-R50.20b-expect.md)） |
| R50.20c | 起草した期待 442 行の承認の反映（`c52cbfae9`） |
| R50.20d | 166 部分の計画、全件の書き出し、三つの別機への配布の束（`4954e1786`） |
| R50.20e | F-CONN の 2 部分の失敗。record を欄の型に持つ取得関数の結果型に Lean の `accessorRet` と同じ関係を書き出し、末尾の `match` の置き換えを全ての腕が抜けるときだけ数える（`dcb3b9d5b`。[RV-R50.20e](../reviews/RV-R50.20e.md) は条件付きで可、`6b656c9c8`） |
| R50.20g | `c52cbfae9` の版の F-CONN の m1macmini の 4 部分の失敗。試験の入力の版を直し、Lean の読み手が `rustDiagnostic` を受けるようにした。残る原因（全件の三文書に残る P1 の対象外の入力）は R50.20h に回した（`0102e3c6a`。[RV-R50.20g](../reviews/RV-R50.20g.md) は可、`1fa10733f`） |
| R50.20f | 鍵が一致した入力と段の結果を前回の F-CONN から写す仕組み。[RV-R50.20f-docs](../reviews/RV-R50.20f-docs.md)・[RV-R50.20f-safety](../reviews/RV-R50.20f-safety.md)・[RV-R50.20f-fix](../reviews/RV-R50.20f-fix.md) はいずれも条件付きで可 |
| R50.20h | 全プログラムの三段から承認済みの P1 の対象外の 24 入力を除き、対象外として数える（案 A。[RV-R50.20h](../reviews/RV-R50.20h.md)）。R50.20f と合わせて取り込んだ（`1e6da3db2`、レビューの記録 `f8d1e5718`・`0462910c9`） |
| R50.20i | `=`・`<>` の `eq[T]`・`ne[T]` の T を篩とともに写す（案 4。`3cc8e4a19`、[RV-R50.20i](../reviews/RV-R50.20i.md)、`dd7c15a2e`） |
| R50-L.15 | Lean の受理の段を番号の表で引く版と一致の定理を置き、`@[csimp]` の等号で実行を置き換えた。受理の定義と健全性の定理は変えていない。作業のブランチは `m014/r50.20l`（`2ef6eae90`。[RV-R50-L.15](../reviews/RV-R50-L.15.md) は条件付きで可、`00afbf01e`） |
| R50.20n | 型検査の三つの線形探索を表の参照に置き換えた。判定を変えない性能の変更である（`da1cf010f`。[RV-R50.20n](../reviews/RV-R50.20n.md) は可、`cff690272`） |
| R50.20o | F-CONN の 3 回目（計画の版 `cff690272`）の `named-final` の失敗。表層の部分を `named-final` へ集めるときに、証明の回の参照を全て移す（`b7dffe7fa`） |
| R50-L.16 | Lean の Scope の拒否の理由（最後の Run の超過を優先して `budgetExceeded`、範囲が既知で絶対範囲でない契約が覆わないときは `notCovered`）と、報告の欄 `scopeRuns`（`cd0fe31ed`。[RV-R50-L.16](../reviews/RV-R50-L.16.md) は可、`c73272204`） |
| R50.22 | Rust の Scope の必須の判定の予算を、旧の由来の解析と At の成功値の解析の二つに分けた。レビューの処置で、At の走査を Lean の `AtScopeLower.lowerExpr` に合わせた（`6b90fc279`・`59f0b4556`。[RV-R50.22](../reviews/RV-R50.22.md)、`0dfa578dc`） |
| R50.22b | 注釈のない At の結果の予算の超過を E0519 で報告し、節の引数の射影の理由を `unknownSource` にし、範囲パラメータを持つ文脈での Top の値の射影を受理する（B2）（`d8da43510`。[RV-R50.22b](../reviews/RV-R50.22b.md)、`d8b94dd9d`） |
| R50.20p | `budget-whole-inner` の想定どおりの拒否の期待の行。承認済みの期待は 443 行になった（`176b5472a`、機械の名前の記録の修正 `51d57833c`） |
| R50.20t | 結果どうしの比較（`compare-results --strict-raw`）で、時刻・置き場のパス・最大常駐量を比べない（`99cef40b3`）。正規化の範囲は、段末のレビューの中-1 で R50.20w が改めた |
| R50.20s | 比較の道具の段別の補助（probe）のビルドを今の公開の API に合わせた（`0514e1829`、取り込みの後の検査の記録 `c551b418b`） |
| R50.20r | 篩付きの結果の別名をリストの要素に置く形の E0474・E0475 の誤った拒否を直した（案 B2。`c6341c636`、取り込みの後の検査の記録 `c1f523d7f`） |
| R50.20v | F-CONN の 5 回目の評価の残り（2026-11-26 の決定）の処置。CheckedIndex に固有の再生の固定入力、`surfaceCounts` の固定、固定期待と書き出しの作業 ID の除去、`NoMainFile` の相対パス、結果型を書かないラムダの番号のずらし（`528b76932`、取り込みの後の検査の記録 `3b62ac7e6`） |
| R50.20w | 段末のレビュー（ChatGPT Pro）の処置。下の節に書いた（`984a1135e`） |
| R50.20（取りまとめ） | F-CONN の 5 回目の評価（[fconn5-evaluation.md](r50.20/fconn5-evaluation.md)、`eb6e315d6`）と 6 回目の記録（[fconn6-results.md](r50.20/fconn6-results.md)、`1e303095b`） |

R50.20j（J50-10 の比較不能の期待の行）は、Lean の受理の段の索引化を選んだ 2026-11-25 の決定により取り込まない。R50.20q（全比較の担当の機械の固定を外す）と R50.20u（比較の道具の JSON の入れ子の上限と応答器のメモリ）は比較の道具の改造であり、R50 と並行の側で進め、R50 の完了条件にしない（2026-11-26 の決定）。R50.20k（`budget-whole-inner` の Lean の所要の調査）と R50.20m（`random_differential` の遅れの調査）は単独の記録を持たず、結果は R50-L.15・R50.20n の記録が引く。このほか、統合試験 `random_differential` の時間の予算を 60 秒から 180 秒へ上げた（2026-11-26 の決定、`522e7ee41`）。

### 取りまとめの判断と設計者の決定

設計者の決定は改造の README の 2026-11-24〜26 の項にある（段末のレビューの時期と担当、束縛の型の注釈の位置、生成入力の P1 の範囲、比較用の倍率と本番の上限、F-CONN の実行の了承 J50-16、作業の担当、F-CONN の結果の再利用とその数え方、全プログラムの三段の P1 対象外、等値の型引数の篩、`budget-whole-inner` の期待の行と Lean の受理の段の索引化、Scope の必須の判定の予算の形と拒否の理由、注釈のない At の結果の予算の超過の診断、節の引数の射影の拒否の理由、範囲パラメータを持つ文脈での Top の値の射影、全比較の担当の機械の固定、結果の比較の正規化、short 16.5 の E0475、F-CONN の 5 回目の評価の残り、比較の道具の JSON の入れ子の上限と応答器のメモリ、`random_differential` の時間の予算、比較の道具の改造の置き場所）。取りまとめの主な判断は次のとおりである。

- J50-10 の比較不能の行の承認（2026-11-25）は、同日の索引化の決定で使わなくなった。R50-L.15・R50-L.16 の後、`budget-whole-inner` は F-CONN の 4 回目で両側が `budgetExceeded` で拒否し、想定どおりの拒否の行（R50.20p）を承認済みの期待に足した。
- R50.20v で、承認済みの期待の範囲外の 24 行の根拠の参照（manifest の大きさと SHA-256）が変わった。判定と承認の内容は変わらないので、設計者の再承認は要らないと判断した（[承認の節](r50.20c/approval.md#manifest-の更新に伴う根拠の参照の更新r5020v)）。
- 作業末の work は、`random_differential` の 60 秒の予算の超過（反例 0）で何度も止まった。止まった後の単位は名指しして通した（R50.20e・R50.20h・R50.20i・R50.20r・R50.22・R50.22b・R50.20v の記録）。予算を 180 秒にした後の取り込みの後の work は、この試験で止まらなかった。
- F-CONN の 6 回目の手元の一回目で、取りまとめが実行中に同じ作業木へ記録をコミットした（`3b62ac7e6`）ため、39 部分が起動の前の照合で断られた。断られた部分は判定を出していない。作業木を計画の HEAD に戻して走らせ直し、終了 0 を得た。以後、F-CONN の実行中は担当の作業木にコミットしない（[6 回目の記録](r50.20/fconn6-results.md#実行)）。
- 群 F のレビュー（units.md の「RV-R50.F で処置を確認」）は、前半の段末のレビュー（観点 1〜4、上の節）と、群 F の後半の変更を範囲にした段末のレビュー（ChatGPT Pro、下の節）で兼ねた。単位ごとのレビューは上の表に引いた。

### P1 の状態（群 F の締め）

| 区分 | 入力 | 状態 | 受け手 |
|---|---|---|---|
| 群 F で解いた（処理系が多く受理する向き） | R50.22 のレビューアが作った入力（式の内側の `with` の中に Ok の腕 8,192 個。処理系は受理、Lean は拒否） | At の走査を Lean に合わせ、両側が拒否する（[R50.22](r50.22/results.md)） | 済み |
| 群 F で解いた（処理系が多く受理する向き） | 結果型を書かないラムダの返却の位置の `with`（段末のレビューの観点 3 の処置の確認が残した机上の反例） | Lean の拒否を再現し、書き出しの番号をずらして直した（[R50.20v](r50.20v/results.md#ラムダの返却の位置の-with)）。F-CONN の 6 回目の `result-annotations-0000` は終了 0 | 済み |
| 群 F で防いだ形 | 等値の型実引数を芯にする書き出し（集合の要素・マップのキー・不変の型引数の位置で、処理系の受理が Lean を超える。探りで再現） | 案 4 で T を篩とともに写し、この退行を捕まえる書き出しの試験を足した（[R50.20i](r50.20i/results.md)）。全件にこの形の入力は無い | 済み |
| F-CONN の失敗（書き出しと読み手） | record を欄の型に持つ取得関数の結果型、末尾の `match` の置き換えの数、`structuralEquality`、`rustDiagnostic` の読み手、試験の入力の版、全プログラムの三段の対象外、`named-final` の証明の回の参照 | R50.20e・R50.20g・R50.20h・R50.20i・R50.20o で直した | 済み |
| 処理系だけが狭い差（受理を広げた） | 範囲パラメータを持つ文脈での Top の値の射影（R50.22b の B2）、篩付きの結果の別名をリストの要素に置く形（R50.20r） | 広げた形の入力を Lean の実入口に渡して確かめた（各単位の記録）。F-CONN の 6 回目で不一致 0 | 済み |
| 理由だけの差 | `budget-whole-inner`（Rust は E0519 `budgetExceeded`、Lean は打切りまたは `unknownSource`）、節の引数の射影（Rust は `notCovered`、Lean は `unknownSource`）、注釈のない At の結果の E0401 | R50-L.15・R50-L.16・R50.22・R50.22b で揃えた。`budget-whole-inner` は承認済みの `expectedRejection`（R50.20p） | 済み |
| 全件での確認（F-CONN の 6 回目） | 処理系が受理した 53,252 行 | Lean の実入口が全て受理した（matched 53,252、mismatched 0、knownNarrower 0）。群 E から渡した、束縛の型の注釈による新しい拒否 0・`check_programs` の全件・段ごとの上限は、F-CONN の 5 回目で満たした（[評価](r50.20/fconn5-evaluation.md#完了条件と引き渡しの照合)）。6 回目の件数は 5 回目と同じ | 済み |
| P1 ではない | 予算を二つに分けた後に受理が狭くなる形（ChatGPT Pro の軽-2、`budget-narrowing.bnt`） | 処理系が以前の版より狭くなる向きであり、二つの予算は今のまま保つ（[R50.20w](r50.20w/results.md#軽-2-予算の分割で受理が狭くなる反例)） | 記録 |
| 保留（設計者が「一旦スルー」とした） | 篩の注釈つきの束縛が 72 個以上連なる入力（Rust は受理し、Lean の照会は比較用の上限 100 万手で止まる。R50.20u の検討で見つけた P1 の違反の候補） | 記録だけを残す（2026-11-26 の決定、比較の道具の改造の置き場所と応答器のメモリ） | 比較の道具の並行の側（R50.20u） |
| 数えない | ChatGPT Pro のレビューアが作った `budget-expanded.bnt`（Lean は `surfaceCheck round 0 exceeded 60 seconds` で停止） | 入力はレビューアの環境にあり、このリポジトリに無い。P1 の反例にも一致の証拠にも数えない（[処置の記録](../reviews/RV-R50-close-chatgpt-handling.md#情報の点)） | 記録 |
| 範囲外 | 承認済みの P1 の対象外の 24 入力（Task 系 23、`Http.serve` 1） | 入力ごとの段と全プログラムの三段で同じ判定で除き、`notComparable` として数える | 済み |

### 作業末の検査と受け入れ

| 項目 | 対象の関係状態 | 結果・件数・根拠 |
|---|---|---|
| 各単位の作業末の work | 各単位の results.md の「作業末」「検査」の節 | 全て終了 0。`random_differential` の 60 秒の予算の超過（反例 0）で止まった単位は、残りの単位を名指しして終了 0。R50.22 の残りの単位の formal_build は、PATH に `lake` が無く一度起動できず、PATH を直して終了 0 |
| 取り込みの後の work（R50.20s） | `0514e1829`、基準 `51d57833c`、intelmacmini | 終了 0、242 秒（python_syntax・migrate_selftests・policy_selftest）。一回目は `CARGO_TARGET_DIR` を作業木の外に置いた起動の誤りで終了 1 |
| 取り込みの後の work（R50.20r） | `c6341c636`、基準 `51d57833c`、m1macmini | 終了 0、1,104 秒。全統合ターゲットを含む 10 単位。`random_differential` は予算 180 秒の下で通った |
| 取り込みの後の work（R50.20v） | `528b76932`、基準 `c1f523d7f`、m1macmini | 終了 0、3,824 秒。新しい作業木での Lean の全体のビルド（formal_build）を含む 9 単位 |
| 取り込みの後の work（R50.20w） | `984a1135e`、基準 `1e303095b`、m4macmini | 終了 0、43 秒。選ばれたのは policy_selftest だけ |
| F-CONN の 5 回目 | 計画の HEAD `51d57833c` | 166 部分が全て終了 0、不一致 0。完了条件による評価は [fconn5-evaluation.md](r50.20/fconn5-evaluation.md)、残りは R50.20v で処置した |
| F-CONN の 6 回目 | 計画の HEAD `31ba23f48` | 下の節 |
| 再利用あり・なしの結果の比較 | F-CONN の 5 回目の二つの合成 | R50.20w の正規化で `compare-results --strict-raw` 終了 0（166 部分、53,695 行、差 0、生の資料の差 0） |
| 群 short F | 前 `00afbf01e`、後 `b74e0dc69`（R50.20n、[記録](../../../../tools/bench/results/2026-11-25-b74e0dc6-r50-20n-vs-base/results.md)） | 91 の判定が全て判定不能で、退行の疑いは 0 件。節 16.5 は基準の版の E0475 で除いた。群 F の締めでは別の short を走らせていない |
| 群 F のレビュー | — | 段末のレビューで兼ねた（下の節） |

## 段末のレビュー（段の締め）

群 F の後半の変更を対象に、段末のレビューを ChatGPT Pro に頼んだ（[依頼文](../reviews/RV-R50-close-chatgpt-request.md)）。対象は枝 `review/r50-close` の `528b76932`（R50.20v を取り込んだ統合の版）で、範囲は前半の段末のレビューの処置の確認より後の変更（R50.20a〜R50.20v、R50-L.15・R50-L.16、R50.22・R50.22b）である。R50.20q・R50.20u（並行の側）と、取り込まない R50.20j は範囲の外とした。回答（[RV-R50-close-chatgpt.md](../reviews/RV-R50-close-chatgpt.md)、2026-11-26）は条件付きで可（中 1・軽 1）で、読んだ経路と実行した入力の範囲で新しい P1・P3 の違反を見つけなかった。設計者は、重大な指摘がないので ChatGPT Pro の再レビューは不要とした。

### 処置と処置の確認

処置は R50.20w（基準 `145dd983f`）で行った（[処置の記録](../reviews/RV-R50-close-chatgpt-handling.md)、[R50.20w](r50.20w/results.md)）。

| 所見 | 処置 | 処置の確認（Claude、`17f133cf0`） |
|---|---|---|
| 中-1 比較の正規化が `/` を含む全ての文字列を置き場のパスとして書き換え、照会・証明書の意味のある文字列の違いを隠す | 正規化を、パスとして扱う欄と、比べる合成から辿る実際の置き場に限った。回答の二つの最小資料が生の資料の差になる自己検査を足した。F-CONN の 5 回目の再利用あり・なしを mpgz690edgew で比べ直し、終了 0（差 0、生の資料の差 0） | 重・中なし。軽-1（比べない資料かを参照の名前だけで決める）・軽-2・軽-3・情報-4・情報-5 を同じ作業木で直した |
| 軽-2 予算の分割が受理を狭めないという R50.22 の説明に反例がある | 反例を生成器で作り直し、三つの版で確かめた（`c73272204` は受理、`6b90fc279` は E0401、`528b76932` は E0519 `budgetExceeded`）。[R50.22 の記録](r50.22/results.md)の主張を二つの場合に分けて書き直し、拡大の行の理由を最終の被覆の検査との組合せに改めた | 軽-7（「本体」の語）を直し、情報-6・情報-8 を申し送りに書いた |

依頼文の表は、誤った注釈の番号による Lean の拒否を「処理系が狭い向き」と書いたが、これは P1 の違反の向きの誤記だった。依頼文は送った版の記録なので直していない。判定の条件 1・2 は上の処置で満たし、条件 3（後半の変更を含む最終状態を F-CONN の 6 回目で確かめる）は次の小節で確かめた。

### F-CONN の 6 回目

計画の HEAD は `31ba23f48`（R50.20r・R50.20s・R50.20t・R50.20v と `random_differential` の予算の変更を含む統合の版）である。計画は 167 部分（5 回目より名前付きの段 `named-input-checked-index-replay` の 1 部分が多い）、表層の 53,694 行で、準備は m4macmini で 963 秒だった。再利用の計画で写せたものは 0 件だった（比較の起動の SHA-256 と追跡ファイルの指紋が R50.20t・R50.20v で変わったため）。このため全部を走らせ、写した入力と段は 0 である。部分は m4macmini・m1macmini・intelmacmini・mpgz690edgew で走らせ、全て終了 0 になった（手元の一回目の断りは上の判断のとおり）。集約・合成・再読は mpgz690edgew で行い、`merge` は終了 0（1,640 秒）、`verify` は終了 0（858 秒）だった（[記録](r50.20/fconn6-results.md)）。

| 欄 | 値 |
|---|---|
| accepted・matched | 53,252・53,252 |
| mismatched・knownNarrower | 0・0 |
| expectedRejection | 1（`budget-whole-inner`、承認済みの期待） |
| notComparable・excluded | 24・418 |
| notReached・preparationFailed | 0・0 |
| P1 の候補 | 0（合成の全部分の行の `proof` と行の `p1Candidate` の印を数えた。2026-11-26、取りまとめが mpgz690edgew の合成の出力で集計） |
| 倍率 1 と 10 の受理（初回） | acceptedAtBoth 1,389・comparisonOnly 0・productionOnly 0・acceptedAtNeither 1 |
| 倍率 1 と 10 の受理（再検査の後） | acceptedAtBoth 1,389・comparisonOnly 1・productionOnly 0・acceptedAtNeither 0 |

件数と倍率の差は 5 回目と同じである。`failed`・`notReached`・`judgment.reused` は空だった。条件 3 の項目として、R50.20v のラムダの番号（`result-annotations-0000` 終了 0）、名前付きの CheckedIndex の再生（照会 6 件、両入口で同じ証明書 1 件を採り、前提をずらした証明書を両入口が拒否）、固定の件数（golden 1,084・生成 50,778 の matched）、O118 の残りの三種（束の中の一致 0 件）、`NoMainFile` の除外の相対パス、範囲・区間の段の終了 0 を確かめた。

計画の HEAD から統合の先頭 `984a1135e` までの差は、R50.20w の `scripts/check/formal_plan.py`（結果どうしの比較 `compare-results` の正規化とその自己検査、写す判断から除く関数の一覧、報告の文言）と文書だけである。F-CONN の 6 回目が使った合成と再読の経路は変わっていない（差分で確かめた）。写す判断の定義が変わったので、次の F-CONN では写しがやり直しになる見込みである（R50.20w の軽-3 の処置）。

### 段の受け入れ

群 F の単位は R50.20j を除いて取り込み、各単位の作業末の work と取り込みの後の work は終了 0 で終わった。段末のレビューは前半（観点 1〜4）と後半（ChatGPT Pro）のどちらも条件付きで可であり、処置と処置の確認を終えた。F-CONN の 6 回目は再利用なしで全部を走らせ、処理系が受理した 53,252 行を Lean の実入口が全て受理し、不一致は 0 だった。P1 の違反の候補として残るのは、設計者が「一旦スルー」とした、篩の注釈つきの束縛が 72 個以上連なる入力だけであり、比較の道具の並行の側（R50.20u）で扱う。R60・R70・K10 へ渡す入口と読者は R50.19 の入口表にある。以上を根拠に、群 F と段 R50 を受け入れた（2026-11-26、取りまとめ）。設計書の旧記述の照合と反映は、次の項目として D10 に渡す。

### D10 へ渡す項目

[F-CONN の 5 回目の評価の「D10 へ渡す項目」](r50.20/fconn5-evaluation.md#d10-へ渡す項目)の 9 行（1〜9）を 6 回目の値で改め、その後の単位が設計書に書いた節と、それに関わる記録の照合の 6 行（10〜15）を足した。義務は [義務表](obligations.md) の L70 #36・O118・O157 である。

| # | 項目 | 設計書の箇所 | 照合値と出どころ |
|---|---|---|---|
| 1 | L70 #36 目的と範囲 | 07-04「目的と範囲」 | 篩付きの核と表層の規範の判断に対し、F-CONN の 6 回目で全件の比較を閉じた範囲（下の各行）を「対応の済んだ範囲」と照合する |
| 2 | L70 #36 交換の形式の版 | 07-04「交換の形式の版」 | 計画の `exchangeVersions` は corpus 19・table 10・coverage 8・coverage-program 9・proofQueries 1・proofResponses 1（R50.20v は変えていない）。範囲の独立入力の「版 8」の記述、`rustDiagnostic` の欄の形と承認済みの期待 443 行、`正規名の型検査器は … 602 鍵` の数と書き出しの `standard registry: 542 entries, 349 function declarations, 66 operations, 128 internal entries` を突き合わせる |
| 3 | L70 #36 区間解析を含む全比較への接続 | 07-04「区間解析を含む全比較への接続」 | 「Surface の版を 18」とする記述と corpus 19 の関係。全比較の出力を三つの出力先に分ける記述を、部分ごとの計画・`run`・`merge`・`verify` と試行の置き場の今の形に合わせる。最終の関係状態で写さずに全部をやり直す決定は、F-CONN の 6 回目（写したもの 0、`judgment.reused` が空）で満たした |
| 4 | L70 #36 篩の接続 | 02-05「篩の義務から判定への接続」 | F-CONN の 6 回目で、処理系の受理 53,252 行を Lean の実入口が全て受理した。倍率 1 と 10 の差は 5 回目と同じ 1 入力（5 回目の評価では外部の証明書を使った `width-arithmetic.bnt`）。照会の再検査で採った証明書は 5 回目で 2 件 |
| 5 | L70 #36 コア IR の検査器 | 02-06「コア IR の検査器」 | 脱糖の全件の比較（`program-desugar`・`program-builtins`・`program-coverage` の終了 0。5 回目の `coverageProgramDiff` は 1,808 入力・一致 22,518・不一致 0）。R50.20i が 02-06「コア IR」に書いた等値の型引数の決定もあわせて照合する |
| 6 | O157 外部の除外の段落 | 07-04 の外部呼出しの除外の記述、01-12 の写し | 除外の理由は `rustDiagnostic`・`noMainFile` だけで（6 回目の excluded 418）、`externalType`・外部関数の除外は 0 件。外部の書き出し（`external-*`・`deep-*`）は `named-final` が照合した |
| 7 | O118 の文書 | 設計書と改造の文書 | 5 回目の評価の「O118 の走査」の分類と、6 回目の束で三種（`K10.2b担当`・`pending-X02b`・`r50-dependent`）の一致が 0 件であること。承認済みの期待の `approval`・`evidence` の欄は、判定に使わないレビューの記録への参照として対象の外とした（2026-11-26 の決定の (6)） |
| 8 | 段末のレビューの観点 3 軽-2 | 07-04 の注釈の段落 | 算術の注釈とほかの束縛で、文脈の外の層を扱う違いを書く。結果型を書かないラムダの推論した結果型の番号のずらしは、R50.20v が 07-04「篩を含む形式化の範囲」に書いた（6 回目の `result-annotations-0000` 終了 0） |
| 9 | 段末のレビューの観点 1 情報-3 | 11 月 24 日の説明の「採らなかった経路」 | C17 と実装の規則（照会の全観測が任意の四種なら停止の例外を適用）に合わせる |
| 10 | Scope の必須の判定の二つの予算 | 01-06「範囲付きの不透明標準型」の必須の判定の局所解析の【決定】、02-05 の `DEFAULT_SCOPE_LIMITS` の【決定】（R50.22 が書いた） | R50.20w の反例（以前の一つの予算の版は受理し、分割の後の版は E0519 `budgetExceeded`）と、R50.22 の記録の「分割で受理が狭くなる形」に照らして、二つの予算の段落の理由を確かめる |
| 11 | Scope の拒否の理由の対応 | 01-12「Scope の必須の判定の受理と拒否の理由」「At の成功値の局所解析と受理」（R50-L.16）、02-10 の純粋な必須の判定の【決定】（R50.22・R50.22b）、07-04「交換の形式の版」の `scopeRuns`（R50-L.16） | 6 回目の `budget-whole-inner` の `expectedRejection`（両側 E0519 `budgetExceeded`）と at-entry の段の終了 0。[RV-R50-L.16](../reviews/RV-R50-L.16.md) の情報-6（01-12 の表の `unknownSource` の「予算を超えずに」が、内側だけ超過して回復した場合を含むかが表だけでは読みにくい） |
| 12 | 受理を広げた二つの変更 | 02-05「Scope の必須判定の入力」の `typeck::scoped_calls` の【決定】（R50.22b の保留と B2）、02-05「行き先から選ぶ型引数と要素型」（R50.20r） | 6 回目で不一致 0。[R50.20r](r50.20r/results.md) の申し送り（元の文脈へ戻した要素では、スロットに別名との関係が付かず、Lean より前提が一つ少ない状態になりうる。受理を狭める側にだけ働く） |
| 13 | Lean の受理の段の索引 | 07-04「道具と置き場所」（R50-L.15 が、入口は規範の定義との等号を証明していない実行用の複製を持たない、と改めた） | `@[csimp]` の等号 `acceptFn_eq_ix`・`acceptDef_eq_ix`。6 回目は索引の版を含む計画の HEAD で全部を走らせた |
| 14 | 結果の再利用と結果どうしの比較 | 07-03「結果の保存と引用」（R50.20f）、07-04「道具と置き場所」の `p1_scope.py` の参照（R50.20h） | 07-03 は比べないものを、ログ・子の起動の記録・経過時間の欄などと書き、資料の参照はパスだけを比べると書く。R50.20t と R50.20w の正規化（最大常駐量の欄、置き場のパスはパスとして扱う欄と実際の置き場に限る、比べない資料を指す参照を別に数える）と照合する |
| 15 | 名前付きの固定入力と書き出しのパス | 07-04「篩を含む形式化の範囲」の `checked-index-replay`、「交換の形式の版」の `NoMainFile` の相対パス（R50.20v） | 6 回目の `named-input-checked-index-replay-0000` 終了 0、`NoMainFile` の除外の文字列がリポジトリの根からの相対パス |
