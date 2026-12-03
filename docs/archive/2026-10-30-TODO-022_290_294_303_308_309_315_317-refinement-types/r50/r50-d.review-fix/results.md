# R50-D.review-fix の結果

群 D の作業版は `7888acacc`。演算子の受理の比較には `74e10ea68`、区間の観測の比較には群 C の `13e4be4ae` を使った。主な定理、実入口の四定理、01-12 の規則、表層の記法、交換文書の版と欄は同じである。 [群 D のレビュー](../../reviews/RV-R50.D.md)

## 中-1　精密な整数演算と Lean の受理

群 C は精密な加算を標準本体に限った。R50.15 では、証明済みの標準の署名から導ける加減算・符号反転の行を、利用者の本体でも選ぶ。これにより、`k - 1` の等式を前提とする引数の篩を検査でき、`argument-bare` と `argument-paren` を受理する。閉包の照合には元の行と導いた行の両方を使う。 [07-04](../../../../../docs/design/07-quality/07-04-formal-semantics.md) [R50.15](../r50.15/results.md)

現行から書き出した三文書を両版の実入口へ渡し、入力の組と名前、定義の鍵、受理と拒否を照合した。入力の区分は Rust の判定、標準カタログの範囲、Lean の準備・型検査の順で調べた。 [書き出しの分割](export-shard.py) [実入口の照合](compare-acceptance.py) [定義指定の照合](compare-functions.py)

| 入力 | 件数 | 結果 |
|---|---:|---|
| golden の通常入力 | 410 | `surfaceCheckAll` で準備拒否 24 件、検査に進んだ入力 386 件。全定義を受理した入力は 369 → 370。定義・実装の `matched` は 850 → 851、`mismatched` は 20 → 19。変化は `testdata/patterns/c11-spread-bind-run.bnt` の `fn:43` の拒否 → 受理だけだった |
| golden の Rust が除いた入力 | 418 | 両版の実入口が `excludedInputs=418` と報告した |
| golden の JSON パッケージ | 4 | 両版の全件入口を 1 入力ずつ実行した。8 実行とも 1,190 秒で打ち切り、終了 124、報告なし。定義指定の結果は下記 |
| 生成入力 | 1,000 | 全件の解決済み参照に対象外の `TaskGroup.open` があった。対象内の入力は 0 件 |
| 範囲の実ソース | 33 | 実入口で比較する 17 件・20 定義は両版とも受理。その他は Rust の拒否 8 件と対象外 8 件 |

JSON パッケージの 4 件は `surfaceCheck` の定義指定でも比較した。237 定義のうち、両版の受理 196 件、拒否から受理 8 件、両版の拒否 1 件、定義指定で取得関数を扱えず終了 2 になった行 24 件、打ち切り 8 件だった。完了した定義の受理から拒否への変化は 0 件だった。拒否から受理に変わった定義は各パッケージの `PureJson.Strings.readFrom` と `PureJson.Strings.escape` である。全件入口の実行は 20 分の上限に合わせて打ち切ったため、4 入力と下表の 8 定義の比較は未確定である。打ち切った実行は成功件数へ加えていない。

| 入力 | 定義指定でも時間切れになった鍵 |
|---|---|
| `testdata/packages/json-pure-depth-array` | `fn:584`、`fn:785` |
| `testdata/packages/json-pure-depth-object` | `fn:584`、`fn:785` |
| `testdata/packages/json-pure-same` | `fn:584`、`fn:785` |
| `testdata/packages/json-wasm-same` | `fn:45`、`fn:917` |

## 中-2　区間の正常域と返却域

比較の要約は本体と独立入力について、正常域の非 Top と、返却型に対応する七幅の返却域の非 Top を別々に数える。返却域を全値域にする規則が適用された行は未対応と停止に分ける。どちらも返却域の非 Top に入れない。通常の比較は、これらの行でも正常域・候補・消費・停止理由の照合を続ける。

範囲の実ソース 11 件では本体 65 件、独立入力 60 件を照合した。返却域の集計は次のとおりである。

| 対象 | 非 Top | 解析結果の Top | 規則による全値域（未対応） | 規則による全値域（停止） | その他の返却型 |
|---|---:|---:|---:|---:|---:|
| 本体 | 19 | 18 | 13 | 0 | 15 |
| 独立入力 | 10 | 0 | 30 | 0 | 20 |

群 C の観測を本体は入力と定義、独立入力は入力・定義・開始位置で結んだ。群 C にある返却域の欄は `returnedInteger` である。範囲の 60 件の中で、欄だけを見ると Bottom → 全値域が 30 件あった。返却型が `Integer` の成分に限ると次の独立入力 4 件だった。いずれも未対応であり、同じ 11 ソースの正常域で非 Top から全値域に変わった行は 0 件だった。 [精度の比較台本](compare-precision.py)

| 入力 | 定義 | 開始番号 |
|---|---|---:|
| range | `.unrelatedCaller` | 9 |
| fake-range | `.fakeIdentity` | 3 |
| rangeFake | `.sample` | 3 |
| rangeUnrecognized | `.sample` | 3 |

同じ方法で全系統の観測を照合した。以下の返却域は、群 C にある欄に対応する `Integer` だけの件数である。変化は未対応に含まれ、腕の読み飛ばしにも同じ未対応の印を使う。群 C の停止で値が記録されていなかった本体 11 件と独立入力 11 件、標識付き範囲 VM で開始番号の対応が取れなかった独立入力 79 件、現行に加わった `interval:return-widths` は前後の値の変化へ算入しなかった。

| 系統 | 正常域の非 Top → Top（本体／独立） | 返却域の非 Top → Top（本体／独立） |
|---|---:|---:|
| `programs` | 0／0 | 7,454／71,307 |
| `identity` | 0／0 | 0／7 |
| `manifest/manifest-interval` | 0／0 | 16／166 |
| `range/interval` | 0／0 | 0／4 |
| `vm/original` | 0／0 | 0／0 |
| `vm/instrumented` | 0／0 | 9／52 |
| `vm/range/original` | 0／0 | 0／1 |
| `vm/range/instrumented` | 0／0 | 20／2 |
| `vm/shifts/original` | 0／0 | 0／0 |
| `vm/shifts/instrumented` | 0／0 | 12／48 |

## 中-3 と軽-5　ラムダの注釈と逆変の実ソース

結果型の両端が同じ整数の場合はその整数を写す。引数の型が `Integer` で元の式が値と整数リテラルの減算の場合は、定義された結果を表す式を写す。リストの篩が長さを定める場合は、既存の走査で `List.length` の引数に限られることを確認し、長さだけを置換する。三つともラムダの引数の篩を既存の欄に保ち、Lean の実入口が証明書を再検査する。 [固定の書き出し](../../../../../crates/benitoite/tests/desugar_export/at_entry.rs) [実入口の試験](../../../../../formal/tests/test_entry_acceptance.py) [個別の試行用の書き出し](export-variants.rs)

| 入力 | Rust の検査と書き出し | Lean の結果 |
|---|---|---|
| [両端が同じ整数](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/mixed-lambda-bounds.bnt) | 処置前は受理・書き出し終了 101。処置後は書き出し成功 | 応答 1 回、証明 1 件を使用して受理 |
| [定数でない整数の減算](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/mixed-lambda-nonconstant.bnt) | 処置前は受理・書き出し終了 101。処置後は書き出し成功 | 応答 1 回、証明 2 件を使用して受理 |
| [長さ付きの引数を返す関数](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/mixed-lambda-list-parameter.bnt) | 受理・書き出し成功 | 応答 1 回、証明 1 件を使用して受理 |
| [長さ付きのリストを作る関数](inputs/mixed-lambda-list-length.bnt) | 処置前は受理・書き出し終了 101。処置後は書き出し成功 | `makeList` が返すリストリテラルの篩を検査する位置 `[0,0,1]` で拒否。照会 6 行が未対応で、その後に進む照会がない。P1 候補を R50.17 へ渡す |
| [開いた範囲を持つ関数引数の転送](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/contravariant-open-range-forward.bnt) | 受理・書き出し成功 | 実入口で受理 |
| [開いた範囲を Top の関数へ渡す対照](inputs/contravariant-open-range.bnt) | `accept` の呼出しを E0519 で拒否（一次位置 357–393） | 元の書き出しは未実施。R50.16c で範囲の逆変の照会と突き合わせる |

本体の操作上限を使う `bodyBudget` では、`.many0` の独立入力 248 が本体の操作上限で停止し、同じ理由が親へ伝わる。Rust の保存列にある同じ入力を Lean の報告と照合し、候補ゼロと七幅の返却域の全値域を固定した。 [固定試験](../../../../../formal/tests/interval_source_compare.py)

## 中-4・中-6 と軽-1〜3　試験と記述

| 項目 | 処置 |
|---|---|
| R50.13 の三つの台本 | 単位へ保存した。 [範囲の返却域](../r50.13/check-range-returns.py) [停止した返却域](../r50.13/check-stopped-returns.py) [差の調査](../r50.13/diagnose-range.py) |
| R50.14 の二つの台本 | 単位へ保存し、入力と出力の所在を引数にした。 [局所の照合](../r50.14/local.py) [別本体と返却域](../r50.14/return-owned.py) |
| R50.15 の再検査 | 恒久の試験に置いた。13 鍵は両側受理 5 件、期待どおりの拒否 8 件。補助 2 鍵も期待に一致した。照会の減算前提を変えて索引とハッシュを更新した対照は、Lean が再計算した照会との差で拒否した。At の構造は 37 入力・31 箇所、実行の補助対照は 1 入力・1 箇所で一致した。 [検査の入口](../../../../../scripts/check-formal.sh) |
| R50.15a の `plain` | 恒久の試験に置いた。脱糖の生の比較は終了 1、5 件の一致と `plain` の既知の差 1 件。二つの型引数が `Integer` の `Refinement.check` の呼出しと、`Result.Ok` を返す恒等ラムダの形を照合する。Lean の例は消去の条件と両方の `Ok(4)` を確かめる。構造差を揃える判断は R50.17 が受け持つ。 [文書の保存先](../r50.15a/results.md) |
| `returned_body_mark` | 言明の `EnvRel` の前提と、証明が `Runs` から値の対応を得ることを 07-04 に記した |
| 観測と除外の読者 | `intervalDiff validate-source` を実ソースの比較から呼び、索引を辿って書き出し元の JSON を読む。観測の三種、除外の二理由、必要な負例を文書に反映した。 [区間の交換](../../../../../crates/benitoite/tests/desugar_export/interval/README.md) |

## 中-5　区間の全比較

基準と現行で同じ Cargo 領域を使うため、各版の試験実行器を個別に保存した。切り替え時に旧ライブラリを参照した初回の書き出しは終了 101 となり、集計には用いていない。現行ライブラリを再生成して書き出しを実行した。

短い試行では、範囲の 11 入力の書き出しは約 5 秒、独立期待と区間を照合する試験は約 10 秒であった。生成入力 100 件を含む試行は約 38 秒であった。これをもとに 10 系統の比較を 12 分以内と見積もり、収集・比較・manifest の生成・再読込みを別コマンドにした。書き出しを golden と生成 100 件ずつに分け、区間の三文書は一入力ずつ保持する。全定義の manifest は索引を辿って分割前と同じ入力順で照合する。 [全件の入力索引](index-shards.py)

収集は 175 秒、10 系統の比較は 334 秒で終了 0。型検査成功 1,474 件と失敗 419 件、比較した本体 101,043 件、利用者の警告 271 件を記録した。旧版で除外されていた依存関数型を含む `programs` にも実データを通した。理由付き除外は `programs` と manifest で各 4 元定義・5 本体であり、同じ入力を両系統で調べた。解析の深さ除外・段の深さ停止は 0 件だった。範囲の予算を照合する 2 入力では、標準表の `Scope.ScopeError.At` の準備を両方通過した。manifest の拒否期待をこの実測に合わせ、2 入力とも照合するようにした。

| 系統 | 型検査成功／失敗 | 比較した本体 | 正常域の非 Top（本体／独立） | 返却域の非 Top（本体／独立） | 規則による全値域（本体／独立） | 負例 |
|---|---:|---:|---:|---:|---:|---:|
| `programs` | 1,415／418 | 100,036 | 79,014／102,370 | 5,055／106,002 | 71,235／252,388 | 19 |
| `identity` | 25／0 | 215 | 212／9 | 89／6 | 17／40 | 9 |
| `manifest/manifest-interval` | 17／1 | 341 | 263／3,032 | 19／232 | 266／1,501 | 19 |
| `range/interval` | 11／0 | 65 | 65／7 | 19／10 | 13／30 | 9 |
| `vm/original` | 1／0 | 39 | 39／0 | 15／0 | 0／0 | 8 |
| `vm/instrumented` | 1／0 | 39 | 39／0 | 0／0 | 37／146 | 8 |
| `vm/range/original` | 1／0 | 46 | 46／0 | 21／1 | 7／25 | 8 |
| `vm/range/instrumented` | 1／0 | 46 | 46／0 | 1／0 | 45／113 | 8 |
| `vm/shifts/original` | 1／0 | 108 | 108／0 | 46／0 | 16／0 | 8 |
| `vm/shifts/instrumented` | 1／0 | 108 | 108／0 | 0／0 | 108／216 | 8 |

負例は全系統で付けた七欄（正常整数・返却整数・返却幅・消費・文脈・次位置・候補）、個別の三種（独立入力・利用者の警告・発見の停止位置）、二除外理由の各四欄、未知の二理由の計 20 種を照合した。VM は算術 39 件、範囲 37 件、シフト 46 件で評価と比較した。シフトの独立期待だけを使う 62 件は別に数えた。 全 10 系統の元定義の列挙と独立 profile の件数を照合した manifest は 183 秒で生成した。再読込みでは 9,753 成果物の大きさとハッシュ、全入力と比較要約を 68 秒で再照合し、終了 0 だった。

## 作業末の検査

| 検査 | 結果 |
|---|---|
| 既定の Lean ビルド | 指定のロックと `-M 12288` で終了 0、2,752 ジョブ。 `sorry` の使用の警告は 0 件 |
| 公理の照合 | 追加した例の定理 11 件と、観測読者の入口 2 定義を `#print axioms` で照合。許容された `propext`・`Classical.choice`・`Quot.sound` の範囲内 |
| 証明書走査の生成器 | `generate_certificate_scan.py --check` は終了 0 |
| Rust の整形と Clippy | work の `fmt`・`lint_default` は終了 0 |
| Rust の lib | 2,133 件通過、6 件失敗、34 件 ignored。失敗は sandbox でソケット操作が拒否された既知の HTTP の 6 件（`Operation not permitted`）。完了しなかった後続の work の項目は別の呼出しで検査した |
| Rust の関連統合試験 | `desugar_export` 91 件（ignored 3 件）、`refinement_domains` 80 件、`scoped_calls` 69 件、`scope_annotations` 20 件。いずれも失敗 0 件 |
| 開発用の検査 | work のソース規則、同梱スキルの生成、仕様との対応、Python の構文は終了 0 |
| 比較の入口の自己検査 | 変更した入口の起動・失敗伝播、出力先の分離、入力ハッシュと索引、負例と返却域の件数の 5 試験が通過 |
| 名前付き交換の固定試験 | 13 件が通過。追加の `plain` は形を照合した既知の構造差 1 件 |
| P1 と At の再検査 | 必須 13 鍵、補助 2 鍵、変種 4 件、At の 37 入力と補助 1 入力を最終の書き出しで再検査。全試験が終了 0 |
| 保存した試行台本 | R50.13 と R50.14 の 5 台本を現行の出力で再実行。全件が終了 0 |


固定試験は、Rust が受理した元ソースの交換と、Lean が未変換の入力を検査する境界に置いた。ラムダの注釈の欠落、減算の前提の改変、`plain` の差の拡大、停止した独立入力の消失がそれぞれ試験で検出される。Rust の同じ型検査だけではいずれも交換後の判定を検出できない。処理系本体の API はこれらの試験に使う既存のものを使った。

## 一時資料

個別の資料はバイト数と SHA-256 を記す。「一覧」は各資料の名前・バイト数・SHA-256 をタブ区切りで並べた記録のバイト数と SHA-256 である。

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| 基準の `surfaceCheck` | 160,427,984 | `34ba2adeeeadb20a323903293fae85161024807903f1cc57d802b87836351c59` |
| 基準の `surfaceCheckAll` | 157,879,808 | `592725c89c2a67f928cd217a613cc09e398496eb58f01065f243a2521cacd9c7` |
| golden の通常入力の実入口の記録一覧 | 470 | `ee1b127e49c9abc6c6d92f31fec3b86615a4f71286aaecae136661a3dd41b4c2` |
| JSON パッケージの定義指定の記録一覧 | 352 | `8d958a2095e8d1d8bcbb47c99a77f66b8f8726884799a0f188f67b448aa62c6f` |
| JSON パッケージの全件入口の記録一覧 | 748 | `660cf8ebc48c81f28b1869135c9a4364a6928d30a3628ab2e23ef13f5ea8f689` |
| 生成 1,000 件の対象範囲の記録 | 97 | `2a3bb7df4f9f381507b669c0dbb4048f2f18f74f96fcdbde22c482b0c1b739d8` |
| 範囲の実ソースの両版の記録一覧 | 192 | `6fe29cfb8c75430ee7cd00d84cf29f6f798bf7521e2cd139027278d0a4a3fe6a` |
| 群 C と現行の精度の照合結果一覧 | 2,207 | `fa45545830c051d4cbc21cbd9c2135549591ae7f3c4eac90bf4aee07271f055a` |
| 区間の比較の要約 | 24,829 | `91b2515924b060fde0274fb42d54c7077f6b7578a0aa6697d121b735122d4007` |
| 区間の全成果物の manifest | 1,680,665 | `51fb22f44262fed55bb626185b16fe55f9f0c4b1eef16fc641022e467d748745` |
| P1 の最終結果 | 879 | `0e2c7670b0437958b386eaa88cdb74dc2beb39d256fb85c08954044b5c41d9c0` |
| At の照合の報告 | 33,708 | `9f08029c313041d02bd486a2d367af3fc0ee744787a281a1e5481735fd22844d` |
| Rust の lib | 201,132 | `dbfb9d7d77c16a2bd6a8f2b4314176280c624c29da2adee36740c268841b212a` |
| Rust の関連統合試験 | 23,723 | `ef7b61aa7926e6c43a1d8137571043db9f13d13513297bc611002fa07152b239` |
| Lean のビルドと公理照合の記録一覧 | 176 | `5dffcb5b0c3c3c1672ccd828823531493ec643c2ba39da87597be2aad403ea51` |

## 作業末の work（取りまとめ）

基準は `7888acacc38aad9ef39df42d1e48ab991528eb5d`（群 D の short の記録）。手元の sandbox の外で実行した（lib の HTTP の試験を含めるため）。先に同じ指定の `--dry-run` で選択を確かめた。`CARGO_INCREMENTAL=0` を付けた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 7888acacc38aad9ef39df42d1e48ab991528eb5d --test desugar_export --test refinement_domains --test scoped_calls --test scope_annotations` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally、policy_selftest、formal_build |
| 終了状態と時間 | 終了 0、外側の時間 319 秒、`selected checks passed` |
| lib | `2139 passed; 0 failed; 34 ignored` |
| 統合試験 | 4 ターゲットで `91 passed; 3 ignored`、`80 passed`、`20 passed`、`69 passed`（失敗 0） |
| 記録 | 生のログ 220,866 バイト、SHA-256 `286b52d6d325c7e786284d7eb229603a030ee69d0c9ca7f1174ce2360fa0a325` |

設計者の決定（2026-11-24）: 返却域の照合の力の低下（中-2 の件数）は今のままとし、改善は docs/todo の TODO-363 に回した。
