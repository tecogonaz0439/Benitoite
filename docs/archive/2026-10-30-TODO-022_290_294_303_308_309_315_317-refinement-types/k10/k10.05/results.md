# K10.05 の採否と承認前の検査

基準は `603dfec16241be2766f105c8b1f0b9907ade088b`（`m014/k10.05`）。レビュー処置の着手時は `1032ebae74df4e72a06107b3324148095755dac1` で、差分はなかった。[採否票](adoption.jsonl)は 176 行、[J-K10-4 の質問票](j-k10-4.md)は新規候補 107 行を五群に分けた。登録前は、現行の Rust で観測した既承認の判定に差がなく、共有証拠の指紋 53 行で独立期待の検査が止まっていた。設計者の 2026-11-29 の承認を受け、`9db1d297992dde902085de499a9b9dacb80f4bd9` から 107 件を登録した。登録後は独立期待の検査が終了 0。既承認の判定欄の差と未登録はどちらも 0 件だった。担当は手元で Lean をビルド・実行せず、Git への書き込みも行っていない。

## 承認後の登録

| 登録先 | 追加した行 | 登録後 |
|---|---:|---|
| [現行の表層期待](../../../../../scripts/check/fixtures/formal-surface-expectations.json) | 81 | R60.23 の 443 を基準にして新設した現行台帳は 524 行。新規は群 (1) の 72、群 (4) の 3、群 (5) の整形 6。受理は台帳の例外に足さない。[設計者の決定](../../../../../scripts/check/fixtures/formal-surface-approval.md) |
| [routing](../../../../../crates/benitoite/tests/desugar_export/routing-manifest.json) と [exchange](../../../../../crates/benitoite/tests/desugar_export/exchange-manifest.json) | 各 105 | 各 1,937 行（golden 937、生成 1,000）。105 件の Rust 拒否は 81、受理は 24。routing の受理は `excluded: []` |
| [入口の期待](../../../../../crates/benitoite/tests/desugar_export/entry-acceptance/cases.json) | 2 | 必須 15。既存の controls 2 件は不変。登録した 2 件は `accepted / matched` |
| [断片の診断](../../../../../scripts/check/fixtures/formal-fragment-rejections.json) | 6 | 32 行。そのうち整形専用は 22 件。独立 CLI の先頭診断を固定した。整形そのものの期待は変えない |

現行台帳は改造の外に置き、登録後の照合と別機の局所計画から読む。R60.23 の `expected.json` と R60/R70 の旧記録は変更していない。既存の manifest 二つ、入口の 13 行、断片の 26 行は全欄が元のままである。

### 試験入力の写し

入力と設定は次のとおり同じバイトで写した。元の対照は残した。表の `B` は [束縛の元入力](../k10.14/controls/)、`M` は [属性の元入力](../../../../../crates/benitoite/tests/fixtures/method-proof-steps/)、`L` は [長さの元入力](../k10.b-fix/controls/) を指す。写しの `G` は `crates/benitoite/testdata/types/`、`E` は `crates/benitoite/tests/desugar_export/entry-acceptance/` を指す。

| 元 | 写し | バイト | SHA-256 |
|---|---|---:|---|
| `B/constructor-record.bnt` | `G/binding-constructor-record.bnt` | 590 | `530763e326c1e13b7d39f141e714bae83b62e790467800a6d307de7a961ce08a` |
| `B/nested.bnt` | `G/binding-nested.bnt` | 292 | `0154ae57da170061e786194db790e73d662d8f109f68218c83a7d54e6318085d` |
| `B/lambda-handler.bnt` | `G/binding-lambda-handler.bnt` | 403 | `1678d470d303037c11defde6a400c8af3c015722c44ae2652745cd622cacedcb` |
| `B/method-project/dep/Lib.bnt` | `G/binding-method-project/dep/Lib.bnt` | 390 | `5acef1faced0aba198d035881fa8f5b77eda52c812261ef2ae5ec451ac3ccd1c` |
| `B/method-project/dep/package.bnt` | `G/binding-method-project/dep/package.bnt` | 81 | `f7f042ce05414e07ef54e0d0a8a1c22c5881887f637b94a1a405f084a34c534d` |
| `B/method-project/main.bnt` | `G/binding-method-project/main.bnt` | 451 | `a29dcba143d016dca480909eeb1ec991b9c357c368dcb6b72b4e09c6895ae9e3` |
| `B/method-project/package.bnt` | `G/binding-method-project/package.bnt` | 83 | `e4aa9c69dacc7c1dc55f6b5298948b475a8c0a1fedb54f9e02c272081e3d3d5b` |
| `B/return-argument.bnt` | `G/binding-return-argument.bnt` | 393 | `93791ada460e0f9ed03209cfcc718497da6048a5a1eeb2ed9cea7b23edc2af7a` |
| `M/method-proof-steps-owned.bnt` | `G/method-proof-steps-owned.bnt` | 549 | `28b81f166b21486b1032986bffbcc2837d0617f3fa22e47ccdf4fcd3e161ad3b` |
| `M/method-proof-steps-owned.mode` | `G/method-proof-steps-owned.mode` | 6 | `b78232388282c6420137ababfeb08b77a605007fe7650cfce4e36bb6afa013fb` |
| `M/method-proof-steps-owned.exit` | `G/method-proof-steps-owned.exit` | 2 | `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa` |
| `M/method-proof-steps-project/dep/Lib.bnt` | `G/method-proof-steps-project/dep/Lib.bnt` | 364 | `2cb782c8acd766ae8fb96d1b618b7d237c85208bdf95fa1d08b7cb357bdcd5b7` |
| `M/method-proof-steps-project/dep/package.bnt` | `G/method-proof-steps-project/dep/package.bnt` | 81 | `a4483304782134de28d8fcfbea7fda665ed39e54f6e6c4dc19374b050e990585` |
| `M/method-proof-steps-project/main.bnt` | `G/method-proof-steps-project/main.bnt` | 425 | `06a264ad1a099c5a48277221d898d9626920fec8a6d30205bd54103aa42076b7` |
| `M/method-proof-steps-project/package.bnt` | `G/method-proof-steps-project/package.bnt` | 83 | `e4aa9c69dacc7c1dc55f6b5298948b475a8c0a1fedb54f9e02c272081e3d3d5b` |
| `M/method-proof-steps-project.mode` | `G/method-proof-steps-project.mode` | 6 | `b78232388282c6420137ababfeb08b77a605007fe7650cfce4e36bb6afa013fb` |
| `M/method-proof-steps-project.exit` | `G/method-proof-steps-project.exit` | 2 | `9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa` |
| `M/trait-proof-steps.bnt` | `G/trait-proof-steps.bnt` | 239 | `5628028fea6277fad1f24dc754cd89d8525ca65b3e99157beb7c2ac940db2491` |
| `M/trait-proof-steps.mode` | `G/trait-proof-steps.mode` | 6 | `b78232388282c6420137ababfeb08b77a605007fe7650cfce4e36bb6afa013fb` |
| `M/trait-proof-steps.exit` | `G/trait-proof-steps.exit` | 2 | `53c234e5e8472b6ac51c1ae1cab3fe06fad053beb8ebfd8977b010655bfdd3c3` |
| `M/method-proof-steps-duplicate.bnt` | `G/method-proof-steps-duplicate.bnt` | 260 | `f5a44dd9acc3b7862f5302d2e2989aa6ead9d03ea660561314a4d4c0767faf75` |
| `M/method-proof-steps-duplicate.mode` | `G/method-proof-steps-duplicate.mode` | 6 | `b78232388282c6420137ababfeb08b77a605007fe7650cfce4e36bb6afa013fb` |
| `M/method-proof-steps-duplicate.exit` | `G/method-proof-steps-duplicate.exit` | 2 | `53c234e5e8472b6ac51c1ae1cab3fe06fad053beb8ebfd8977b010655bfdd3c3` |
| `M/method-proof-steps-zero.bnt` | `G/method-proof-steps-zero.bnt` | 236 | `dd62c94f387ffda629d4a0634ee844b3731ed354bd5634b836c19be31384f1b4` |
| `M/method-proof-steps-zero.mode` | `G/method-proof-steps-zero.mode` | 6 | `b78232388282c6420137ababfeb08b77a605007fe7650cfce4e36bb6afa013fb` |
| `M/method-proof-steps-zero.exit` | `G/method-proof-steps-zero.exit` | 2 | `53c234e5e8472b6ac51c1ae1cab3fe06fad053beb8ebfd8977b010655bfdd3c3` |
| `L/length-lower-bound.bnt` | `E/length-lower-bound.bnt` | 239 | `a5313fa40435390686a523f73a9e5243fa192791f2ed9a3079f03e59a885db61` |

属性の負例 3 件の `.diag.json` は、元の期待から `file` のパスだけを写し先へ置換した。符号・位置・修正案・終了は同じである。新規の束縛 5 件には `check` と終了 0 の sidecar を置いた。ゴールデンは CLI の受理・診断・終了を検査し、独立の表層比較はこれらのソースから実際に書き出した型と意味を Lean と比較する。属性・束縛の元の対照だけでは、全件 writer が読む配置と CLI の契約は検査できない。二つの長さの正例は、括弧付きの負例や応答器だけの試験では捕まえられない実入口の退行を検出する。いずれも既存の実行器と表に入力を加え、処理系には差し込み口を加えていない。

属性 5 件は写し元の `tests/fixtures/method-proof-steps/` を正とする。実入口と全比較で使う入力と期待を `method_proof_steps_golden_copies_match_fixtures` で照合する。テスト追加時の四問への答えは次のとおりである。

| 問い | 答え |
|---|---|
| 守る性質は何か | 属性 5 件のソース、プロジェクト設定、実行方式、終了の期待は両方で同じバイトとする。負例 3 件の診断は、位置・修正案の `file` を写し先へ置き換えた後のバイト列が同じでなければならない |
| どの退行を見つけるか | 片方の入力、設定、期待だけを変え、個別の試験は通るが別の条件を検査するようになる変更を検出する |
| 既存の試験では足りないか | 実入口の試験とゴールデンはそれぞれ自分の入力と期待を検査する。二つの配置の間でファイルを照合する試験はなかった |
| 処理系に差し込み口が要るか | 要らない。既存の書き出し試験でファイルを照合し、改造のディレクトリは読まない |

束縛 5 件は、試験が使う `testdata/types/` の登録済みの写しを正とする。元の `k10.14/controls/` は検査時に読まない。元の対照を今後直す場合は、登録済みの写しにも同じ修正を反映する。

## 件数と採否（承認前の記録）

四項の比較鍵で結び、比較に登録しない局所資料にも別の群名を付けた。固定の期待や書き出しの鍵の集合と採否票の件数を混ぜない。

| 入力の組 | 算入した行 | 承認済み | 既存 | 比較外・局所 | 新規案 |
|---|---:|---:|---:|---:|---:|
| R60 の 92 と追加 2、範囲群 10 の結合 | 94 | 0 | 0 | 0 | 94 |
| R70 の 49＋1（追加の `mapped-host-dependency` は上の 92 に含む） | 49 | 25 | 24 | 0 | 0 |
| 束縛の局所対照と登録候補 | 25 | 0 | 4 | 16 | 5 |
| 実装メソッドの属性と K10.B-fix の受理候補 | 7 | 0 | 0 | 0 | 7 |
| K10.11 の定数（writer の既定上限と CLI の上限 1 の対照） | 1 | 0 | 0 | 0 | 1 |
| 計 | 176 | 25 | 28 | 16 | 107 |

表の対象は全件 writer の探索・比較への登録と、その判断に直接使う束縛・属性・入口の対照である。F1b の五形は既存の区間・交換用 fixture の部分を CLI で分けて確かめたもので、個別の全件 writer の鍵ではない。named の固定 1 件も依存を含む別の書き出し段の入力であり、全件 writer の `golden` の鍵にはあたらない。両方の参照は「入口と修正前後の観測」に置き、件数に足さない。

writer の `golden` 927 件には routing の 832 件がすべて含まれ、差の 95 件は質問票の群 (1)・(2)・(5) の鍵と一致した。群 (3)・(4) の 12 件は現行の探索に含まれない。

- 92 件の元のゴールデンは `check` の終了 2 が 74、終了 0 が 12、`fmt` の終了 0 が 6。診断 JSON は 79、なしは 13。別採取の既定 CLI の 76 拒否・16 受理は整形を実行した件数ではない。追加 2 は R60.F1 の `alias-mixed-missing-type`（E0410、[142, 171)）と R60.F2 の `refinement-list-element`。次の版の定数用の入力をこの 2 件へ足さない。[目録](../../r60/r60.23/new-goldens.tsv) [F1](../../r60/r60.f1/results.md) [F2](../../r60/r60.f2/results.md)
- 範囲群の 10 はすべて 92 件の中にある。閉じた範囲の正 5 は Rust が受理し、負 5 は E0520 と元の主位置が一致した。`single-width` の二つ目の位置 [313, 353) は独立診断に残り、C16 の最初の誤りとは別である。区間の `range-selection-waits` の `.size` と `.main` の扱いは既存鍵の段の確認に残し、この 10 に重ねない。[R60.21 の範囲表](../../r60/r60.21/results.md#k10-へ渡す-f-close-の影響段)
- `--deny-warnings` は固定目録 5、新規 4 の計 9。書き出しは `deny_warnings: false` で、指定を使う入力は 0。新規の W0405 三形と W0406 一形は既定では受理した。明示的な昇格を Rust の診断による除外へ移さない。[R60.21 の影響表](../../r60/r60.21/results.md#k10-へ渡す-f-close-の影響段)
- 整形の 6 件は、既存の整形 16 件と同じ方法で、R60.21 の独立した既定 CLI の診断を `formal-fragment-rejections.json` に固定し、`rustDiagnostic` として登録する案を推す。現行 writer の先頭の符号は E0414 三件、E0332・E0301・E0474 各一件。独立診断と主位置・エラー符号の列が一致した。これは `fmt` の終了 0 とは別の検査である。探索から外すなら新しい除外になり、どちらもしなければ全比較は未登録の拒否で止まる。`fmt/header.bnt` の既存期待は変えない。
- 定数の 1 件は、手元で採取済みの現行 writer の三文書で既定上限の受理を確認した。追加の Rust CLI でも、既定は終了 0、`--proof-steps=1` は終了 2・E0475・[134, 135) と確認した。routing の `excluded: []` と交換 manifest に加える案を推す。どちらの manifest にも載せず探索に残すと、全比較は未登録の受理で止まる。Lean の終端は未観測である。
- 新規案 107 のうち、Rust 受理は 26、Rust 診断による拒否は 81。群別では、探索される拒否 72・正例 16、別機の正例 9、実装メソッドの負 3、整形 6 と定数 1。受理 26 のうち、別機の正例 9 以外の 17 は Lean の終端を未確認である。K10.06 で不一致が出た場合は、比較不能や除外へ移さない。拒否の Lean は `notRun` であり、Lean の拒否として数えない。

### 束縛と長さの候補

束縛の新規鍵は 5 件。構成子とレコード、入れ子と末尾束縛、ラムダとハンドラ、入口と依存の実装、戻り値と実引数を区別する。既存の `f02_bindings` は評価する構成子、`width-arithmetic` は評価するリストの幅と算術、`opaque-wrapper-key` はその構成と `structuralKeys` の 42 スロット、`list-at-bare` はリテラルを使う `List.at` を覆う。リストの既定の局所対照がさらに調べる篩付き要素と、低い上限の 4 停止は、この四鍵の結果には数えない。K10.14 の負 5 は、Rust の拒否と独立交換による Lean の拒否を分けたまま維持する。レコード欄も旧い往復なしの失敗で打ち切らず、往復付きの後続確認を引用した。[候補と固定位置](../k10.14/candidates.md) [別機の後続確認](../k10.14/results.md#取りまとめの実行mpgz690edgew2026-11-28)

属性の正 2・負 3 は別の 5 鍵である。単体と依存の別機の終端は倍率 10 の結果を参照し、倍率 1 の終端拒否は別に残す。登録を承認した行だけ既存のフィクスチャから `testdata/types/` へ検査入力を配置する。依存付きはディレクトリを入口とし、設定・依存本体も保持する。束縛の正 5 のうちプロジェクトにも同じ配置方法を用いる。[属性の別機の結果](../k10.12/results.md#別機の二回目の再生取りまとめmpgz690edgew)

`contravariant-paren-head-counterpart` は既に負例の対応ソースとして読まれるが、その枝が調べるのは頭を括弧で包んだ交換である。元ソースそのものの受理を固定する一行を加える案とする。`length-lower-bound` は前提の向きが逆で、同じ正の行では代用できない。承認後に後者のソースをテスト側の `tests/desugar_export/entry-acceptance/length-lower-bound.bnt` に同じバイトで配置し、両方を `cases.json` の独立した `matched` 行に加える。登録件数を固定する既存読者も同じ変更で照合し、テストは改造のディレクトリを読まない。[0245](../k10.b-fix/results.md#別機での-0245-の局所確認の結果mpgz690edgew2026-11-29) [逆向きの別機の結果](../k10.b-fix/results.md#別機での-n--x-の局所対照の結果mpgz690edgew2026-11-29)

## 実装メソッドの E0475

`refinement-e0475-steps-exhausted-method.bnt` は 92 件の 1 件で、K10.12 の負 3 とは別である。K10.11 の旧新とも `check` の終了 2、E0475、8 行 12〜13 列（[702, 703)）。旧診断の `no_attribute` がなくなり、`raise_limit` が加わった。現行 writer の Rust 拒否・符号・位置も同じである。承認前には旧新とも未登録だった。J-K10-4 に従い、旧 `comparison` の変更ではなく、新規の `excluded/rustDiagnostic` 行として登録した。[K10.11 の元表](../k10.11/results.md#診断と証拠の差)

| 証拠 | 旧 バイト / SHA-256 | 新 バイト / SHA-256 |
|---|---|---|
| `.bnt` | 775 / `add4c3d36c50fc24985b157e81bac15c1e30a261634a0d115df8d12ff85a2e0f` | 775 / `7db47283cea813cded0e9c773f08404b097d75fff18bec6e022052215c838469` |
| `.diag.json` | 827 / `16f37b6e3acc11fbbcfa953c2a9df61b7e2603392156fd1f667b7861d9c323e4` | 783 / `7a06bb52398af5b83481f3deae4f7b85d340442be5bdeafd74a9a67489deaf37` |
| `.exit` | 2 / `53c234e5e8472b6ac51c1ae1cab3fe06fad053beb8ebfd8977b010655bfdd3c3` | 同じ |
| `.mode` | 6 / `b78232388282c6420137ababfeb08b77a605007fe7650cfce4e36bb6afa013fb` | 同じ |

## 入口と修正前後の観測

R70 の 49＋1 は check 32・run 16・fmt 1・test 1。元指定の形以外の各欄は保存済みの採取に従う。入口設定あり 15、依存設定あり 37、依存モジュールあり 27。補助検査は受理 25、拒否 25 で、現行 writer の採否と一致する。追加 1 は `mapped-host-dependency` のディレクトリ指定で、`Hostkit.Hosts` に到達する。これとは別の named の固定 1 は `Dep.Inspect.inspect`、`package:Dep` とパッケージのハッシュを保持した過去の観測である。今回の 50 や C16 の新規行に加えない。[入口の原報告](../../r70/r70.11/entry-observations.jsonl) [固定 1 の報告](../../r70/r70.11/results.md#49-件と追加-1-件の読み込み)

| 対照 | 位置と扱い |
|---|---|
| `fmt/header.bnt` | 整形は終了 0。既存の補助検査だけ `Project`。E0908 [58, 65)、後続 E0910。誤った単体指定で出る E0932 [66, 76) で既存期待を置換しない |
| E0930 | 設定値の位置、終了 2。元の設定を読む入口の観測として保持 |
| E0931 | 不許可の鍵の位置、終了 2。値の E0930 と区別 |
| E0932 | D47 の単体指定の依存の語、終了 2。ディレクトリや固定 named の受理に対する変更ではない |
| E0933 | 文書例の仮入口の準備。例内の期待した診断にも比較の拒否にも数えない |
| E0927 | `package` 編集の対象でないファイルへの案内。交換の拒否ではない |

[R70.26 の F1〜F9](../../r70/r70.26/results.md#比較への影響と-c16) と [群 C の処置](../../reviews/RV-R70.C-handling.md) に従い、属性・実効値による前処理と葉の予算の差、および R70.E-fix2 の新受理は .06 の照合に残す。段末レビューの上限の不足を埋めた局所の属性対照で全入力の P1 を代用しない。[段末の処置](../../reviews/RV-R70-stage-chatgpt-handling.md)

R60.F1b の修正前は通常の終了 0 が 1、終了 2 が 1、内部エラーの終了 3 が 3。現行の Rust CLI で元の fixture から同じ形を五つに分けて確認した。終了 3 の解消を通常の受理差 2 件と合算しない。F1b の素材は固定の区間・交換対照として残し、新しい C16 の除外にはしない。[R60.F1 の処置](../../r60/r60.f1/results.md#レビューの処置) [段末レビュー](../../reviews/RV-R60-stage-chatgpt.md)

| 形 | 旧終了 | 現行終了 | 現行の符号・位置 |
|---|---:|---:|---|
| `innerA` に A | 2 | 0 | 診断なし |
| `innerA` に B | 0 | 2 | E0519、[290, 291)、7 行 8〜9 列の `g` |
| `innerB` に B | 3 | 0 | 診断なし |
| `innerB` に A | 3 | 2 | E0519、[290, 291)、7 行 8〜9 列の `g` |
| `typeOnly` | 3 | 0 | 診断なし |

## レビューの処置

[RV-K10.05-table](../../reviews/RV-K10.05-table.md) の所見を次のように処置した。

| 所見 | 処置 |
|---|---|
| 重 1 | 整形 6 件と定数 1 件を群 (5) に移した。補助の拒否は過去の CLI 診断と照合し、定数は writer の受理を確認した。独立資料の追加と manifest への登録はいずれも承認後とした |
| 中 1・中 2 | 質問票を五群に分け、採否の選択肢・登録先・見送りの結果を冒頭に示した。通常版と同じバイトの deny 4 件は、独自の検出を増やさない探索上の登録とした |
| 中 3 | routing の golden の欠落と、writer の未登録 95 件と採否票の集合差を拒否するようにした。別機の正例 9 件は実入口報告の Rust・Lean の状態と倍率を読んだ。長さ 2 件の一括報告は本体の判定件数、属性 2 件の `limits.json` は一括の製品上限超過数を読んだ。一括の判定件数を得られない行は補っていない |
| 中 4・軽 2 | work/change の分類と対照を更新し、構文検査と方針の自己検査を選ぶようにした。構文検査は改造の現行パスと `docs/archive/` 移動後の同じパスを扱い、どちらもなければ失敗する。dry-run に検査範囲を表示する。成果物の JSON/JSONL は通常の文書分類を使う |
| 軽 1・軽 3 | `binding-method-project` に両方の `package.bnt` とその指紋を加え、束縛の「失う検出」の重複表現を直した |
| 軽 4・軽 5 | 手元の再現に期待する件数とファイルを明記した。別機のコマンドは承認後に実際の部分 ID と C16 ファイルを名指しする |
| 軽 6・軽 7 | 0245 の対応ソースだけを登録に推す理由を質問票に加えた。F1b の五形と named の固定 1 件を採否表の行数に含めない理由を表の注記に示した |
| 情報 4 件 | 相対リンク・文書のパス、E0475 の主位置と証拠、`single-width` の二つ目の位置を維持した。53 行の指紋差の出どころと範囲を J-R60-11 の報告に追記した |

## 検査と停止の理由（承認前の記録）

| 検査 | 終了と観測 |
|---|---|
| R60.21 `verify_rejections.py --self-test` と `--c16` | 0。R60 の固定診断と入口から組み立てた C16 の 419 行を全結合。旧位置 null 14 を維持。`--legacy-null` は使っていない |
| 現行 Rust writer の局所 C16 | 418 行の符号・主位置・比較区分・理由が一致。ゴールデンの接頭部 927 件は三文書にすべてあり、うち writer の Rust 拒否は 496（固定 418 と未登録 78）。Lean の実行や生成 1,000 件の完走には数えない |
| 独立した全体予算の Rust CLI | `generate-budget.py` で元の 1,429,636 バイトを再生成し、`test --check --diagnostics=json`。終了 2・E0519、CLI 位置 [1429447, 1429464)、`budgetExceeded`、同じ項目が `whole` と `operations`。R60.21 の CLI 診断を同じ JSON 形式で直列化した旧新は同一（1,667 バイト、SHA-256 `bc766036dfc6f452aa402196e2f7eee53c174e8817e6c452750ccec183b868be`）。C16 の位置は従来 null。Lean 終端と比較区分の現在の同一性は未確認 |
| `_require_independent_surface_expectations` | 現行で終了 1。最初は `testdata/fmt/blank_lines.bnt`。独立起草 442 と別承認 1 のうち、判定の差 0。証拠の指紋は全 53 行を別表に列挙 |
| R60.23/R70.26 の両 `verify_expectations.py` | 各単位の対象に合わせて `2e61503bdddf4950b108c11deb16a391d9b7cce3` の写しで実行し、ともに 0。R60 は 443（起草 442＋別承認 1）、追加 2 を含む 94。R70 は固定の証拠 841 ファイル、診断期待 6 ファイル・表 10 行 |
| 同じ台本を現在の作業木で実行 | R60 は独立の判定 442 が一致した後、K10.11 の定数診断が R60 の一覧になく終了 1。R70 は自己検査 8 が成功した後、K10 の診断・採取の `.exit` など 415 ファイルを旧一覧の範囲外として拒否。歴史範囲と現行検査の成功を区別した |
| 集合照合の負例 | 一時コピーの writer から routing の既存 1 件を取り除くと、writer の欠落として終了 1。採否表にない golden を足すと、未登録集合の差として終了 1。どちらも採否表を生成しない |
| 採否票の台本・分類 | 現行 writer の保存済みの完結した golden 接頭部で集合差と提案を再照合した。work の dry-run は `python_syntax` と `policy_selftest` を選び、分類停止なし。採否票の生成後、証拠の関門の失敗を終了 1 として返す。Rust に編集はない |
| `--only python_syntax,policy_selftest` | 構文は成功。一時 Git リポジトリの作成とコミットはできた。自己検査は 41 件中 40 件成功、1 件失敗。既存の `test_formal_plan_self_test` が、プロセス監視を使う打切りの対照で `timeout exit lost`（子の終了 2）。`ps` を使えない環境での既知の停止と同じで、全体の合格には数えない。追加・更新した移動と分類の 3 件を名指しした再実行はすべて成功 |

現行 writer は Rust だけを隔離した写しで構築した。初回は既定のスレッドスタックで異常終了したため、`RUST_MIN_STACK=67108864` でやり直した。三文書で最初の生成入力に達したことを確認してから、直前までのゴールデンを採った。必要なゴールデンの採取後、生成側は中断した（終了 130）。完成した全 corpus や Lean の C16 として扱わない。固定 419 と現在の 418＋予算の Rust CLI の確認範囲を合わせても、現在の予算の Lean 側を確認したことにはならない。

### J-R60-11 の案 A による再固定

[証拠の別表](evidence-only.json) に 53 行すべての鍵と旧新の指紋を置く。変更の出どころは K10.03 の `1a7f633582a72a3daee4d246ae43f24364449d3a`。版 19→20 の差は routing の `version` 1,832 行と exchange の `namedVersions.corpus` 1 行だけである。鍵の集合と判定欄は同じで、参照の差は `rustDiagnostic` 26、`noMainFile` 3、`outOfScope` 24。J-K10-4 の質問票には入れなかった。登録による manifest の追加分も反映し、既承認の 53 行すべてで判定・承認が同じことを確認した後、現行台帳で指紋だけを再固定した。routing を参照する 29 行のうち 26 行は断片ファイルも参照しているため、53 行で更新した参照は計 79。下表の再固定後の指紋は登録後の状態であり、承認前の `evidence-only.json` が報告した manifest の版差に加え、断片ファイルへの参照 26 件も含む。R60.23 の旧記録は保存した。

| 証拠・既承認の参照数 | R60 のバイト / SHA-256 | 版変更直後のバイト / SHA-256 | 登録後のバイト / SHA-256 | 判定の同一性 |
|---|---|---|---|---|
| `routing-manifest.json`、29 行 | 409,371 / `8c764bec482b95d400ee558a159e3e0122e0ee1a8c2b8957ff50a6ccd9043af6` | 409,371 / `b1a3ae597ababbefbb68f8384d15854ea4d35a5dae7217c7bd4e014bdf171766` | 432,818 / `bdfd5abd63bb6f4363e392f0e2c52d1e6ca9928b11719b7c391139fe393b6e7a` | Rust の符号・主位置・C16 の比較と理由が同じ。CLI の終了欄は manifest にはない。 |
| `exchange-manifest.json`、24 行 | 559,147 / `df4757072d5c2101b26d533aafebff281b12fd8c3186c6b72c3b1f0a32495f60` | 559,147 / `47a1243856a7c8996bf861b61f6e41d3c6ed4e9cb2a1be184945246c64c68461` | 590,459 / `54bee26f5bae462da9553e887ac30f024f1e69c5ad889e0d12631da864874be8` | Rust 受理、符号と位置 null、比較区分と対象外の理由が同じ。 |
| `formal-fragment-rejections.json`、26 行 | 8,455 / `6890e0a6f76702adf476849a047a2c45c237569ae759f596f064e503d6438360` | 版変更の対象外 | 10,243 / `b466a2511884bed6debf84754ac99d3706def35fa3e636fa7ef350513b826c70` | 新しい断片 6 行を加えた。既存 26 行の符号・位置・比較区分は同じ。 |

E0912 の 2 行は R70 側で再固定済みで、現行との差はない。E0475 の実装メソッドは判定不変でも承認済みの行がないため、この 53 には入らない。全体予算の CLI 観測は、実入口の証拠 3 件を差し替えるための材料にしない。[R70 の再固定](../../r70/r70.26/results.md#e0912-の証拠の再固定)

## 登録後の局所検査

作業末の work は取りまとめが別機で実行した。[mpgz690edgew での確認の結果](#mpgz690edgew-での確認の結果2026-11-29)を参照。

`A` はこのディレクトリ、`D` は改造のディレクトリ、`T` は `<tmp>`、`W` は現行 Rust writer の出力先である。手元では writer が最初の生成入力に達した後に止め、完結した golden 937 件を四文書から採った。生成 1,000 件や Lean の完走には数えない。固定 C16 419 行と局所 C16 499 行は別に出す。

```sh
python3 -B "$A/verify_adoption.py" "$T/k1005-registered" --registered --golden-prefix "$W"
python3 -B "$D/r60/r60.21/verify_rejections.py" --c16 "$T/k1005-registered/c16-fixed.json"
```

| 検査 | 結果 |
|---|---|
| 承認後の照合 | 0。登録 107、承認外の差 0、現行 writer の未登録 0、局所 C16 499（旧表層 418＋追加 81）。固定 C16 は 419 行、未結合 0 |
| R60.23・R70.26 の過去の照合台本 | 各台本の証拠の確定版 `2e61503bdddf4950b108c11deb16a391d9b7cce3` の隔離した写しでともに終了 0。現行にそのまま当てると R60 は旧の起草集合に新規 81 が加わったため、R70 は段以降の資料を旧一覧に含めていないため、それぞれ終了 1。旧資料を変更して通さず、現行は登録後の照合で確認した |
| `_require_independent_surface_expectations` | 終了 0。独立起草 523 行と別承認の全体予算 1 行を区別した。既存の判定を変えず、53 行を再固定 |
| `golden_suite` | `binding-` 5 件、`method-proof-steps` 4 件、`trait-proof-steps` 1 件。三実行とも終了 0 |
| Rust の書き出しと CLI | 登録後の `desugar_export` は成功 114、失敗 0、無視 4。`formal-exchange` の `cli_process formal_check::` は成功 4、失敗 0。入口の必須 15 と controls 2 は Rust の書き出しを Python の入口でも読み戻した |
| Rust だけでの予算の採取と局所計画の構造 | `exports_at_entry_comparison` は既定の生成入力で成功 1。局所計画は実際の Rust の出力から作り、道具の指紋と Lean の版表示だけを検査用の値に置き換えて形式・キー・依存資料を照合した。表層 506 入力・533 行、うち承認済み Rust 拒否 499。Lean は起動していない |
| 静的検査 | 既定と `formal-exchange` の clippy および fmt は終了 0。work の dry-run は `== stop:` なし。Lean を選ぶ候補は手元で実行しない |
| 方針の自己検査 | 取りまとめが登録前のレビュー処置を `--only python_syntax,policy_selftest` で検査し、41 件成功、終了 0、71 秒と報告した |

初回の `desugar_export` は、共有の Cargo 出力先から再利用した隔離ビルドが `tools/derive/examples/People.bnt` を見つけられず、113 成功・1 失敗だった。必要な元資料を隔離した写しにも置くと全件が成功し、登録後にリポジトリ本体からやり直した結果も上表のとおりである。

登録レビューの軽 4 の処置後は、属性の写しの照合を含む `method_proof_steps` の 4 件と、`desugar_export` 全体の 115 件（失敗 0、無視 4）が成功した。既定と `formal-exchange` の clippy、fmt、`8b85a183d99399892b3089f7e099a9e497c4f605` を基準とする work の dry-run も終了 0 で、分類停止はなかった。

## mpgz690edgew での確認

以下は登録を含む取り込み版を取り出した mpgz690edgew のリポジトリ根で実行する。版 1 の単独機用の局所計画なので `--machine` は渡さない。全体予算の部分が要求する既定構成を使い、表層の入力を Rust の拒否 499 件と別機観測済みの正例 7 件に限定する。F-CLOSE の全件成功には代えない。

```sh
set -eu
D=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types
A="$D/k10/k10.05"
mkdir -p target
O=$(mktemp -d "$PWD/target/k1005-registered.XXXXXX")
export CARGO_INCREMENTAL=0 RUST_MIN_STACK=67108864 CARGO_TARGET_DIR="$O/cargo"
(cd formal && lake build)

CARGO_TARGET_DIR="$CARGO_TARGET_DIR/formal-exchange" \
  cargo build --locked -p benitoite --features formal-exchange --example answer_proof_queries
CARGO_PROFILE_TEST_OPT_LEVEL=1 BENITOITE_DESUGAR_DIFF_DIR="$O/writer" \
  cargo test --locked -p benitoite --test desugar_export export_desugar_corpus -- --exact --ignored --nocapture
for name in scope_tables::exports_request_content_as_the_same_record_type_in_declarations_and_signatures \
  named::export_effect_issuers_and_range named::export_ranged_method \
  scope_tables::at_entry::exports_entry_acceptance
do
  BENITOITE_DESUGAR_DIFF_DIR="$O/named" \
    cargo test --locked -p benitoite --test desugar_export "$name" -- --exact --nocapture
done
python3 -B scripts/check/generate-budget.py "$O/budget/source"
BENITOITE_AT_ENTRY_SOURCES="$O/budget/source" BENITOITE_DESUGAR_DIFF_DIR="$O/budget" \
  cargo test --locked -p benitoite --test desugar_export exports_at_entry_comparison -- --nocapture

python3 -B "$A/verify_adoption.py" "$O" --registered --writer "$O/writer" --local-plan "$O/named" "$O/budget"
P="$O/local-plan/execution-plan.json"
B="$O/local-plan/bundle"
for part in surface-all-0000 named-accessor-range-0000 entry-acceptance-0000 budget-whole-inner-0000
do
  bash scripts/check-formal.sh run --plan "$P" --input "$B" --part "$part" --output "$O/$part"
done
python3 -B "$D/r60/r60.21/verify_rejections.py" --c16 "$O/c16-fixed.json"
python3 -B "$A/verify_adoption.py" "$O" --registered --c16 \
  "$O/surface-all-0000/part.json" "$O/budget-whole-inner-0000/part.json"
```

| 確認 | 合格に必要な観測 | 見込み |
|---|---|---|
| Rust の採取と計画 | manifest 1,937 件ずつ、golden 937、未登録 0。局所 C16 499。予定した四つの部分 ID を出す | ビルド・最適化した writer の現行は不明 |
| `surface-all-0000` | 終了 0。Rust 拒否 499、正例のプログラム 7 が Lean の単独・一括で受理、定義と実装を含む全 533 行が期待どおり。準備失敗・比較上限の停止・証明書の拒否・未到達・P1 不一致は 0 | 不明 |
| `named-accessor-range-0000` と `entry-acceptance-0000` | 各終了 0。範囲の既存対照 5 件、入口の必須 15 件は `matched` 7・`expectedRejection` 8、controls 2 件は各 1、既存の追加 4 件はすべて受理。長さの両方向の `matched` を含む | 不明 |
| `budget-whole-inner-0000` と C16 | 部分は終了 0。子は指定の拒否で終了 1、両側 E0519、位置 null・`budgetExceeded/expectedRejection`。C16 の二つの照合はいずれも終了 0、固定 419 と現行 500（499＋予算 1）、未結合 0 | 予算の現行は不明 |
| 結果の確認と受け入れ | Rust の拒否を Lean の拒否に、停止を一致に数えない。終了と C16 の部分の指紋を記録する | 不明 |

## K10.06・K10.07 への申し送り

K10.06 は群 (2) の正例 16 件と、群 (5) の定数 1 件について、登録に使った元の入口と既定の上限を維持して Lean の終端を確認する。Lean が拒否したら Rust 受理に対する P1 の不一致として原因を直し、除外や比較不能に移さない。準備失敗・停止・未完は受理にも通常の拒否にも数えない。

K10.07 には、閉じた範囲群の正 5・負 5 と、固定 419 に新しい拒否 81 行を結ぶ C16 の照合を渡す。負例は符号と主位置を保持する。`single-width` の二番目の位置は独立診断に残し、C16 の先頭位置と取り違えない。全体予算は `whole/operations` と E0519 を照合し、元 CLI の主位置と C16 の null を区別する。

## mpgz690edgew での確認の結果（2026-11-29）

取りまとめが `c16190ea7d24b16273f3dff390de29f2c4d0a26c` を取り出し、上の手順を一つの台本で続けて走らせた（`timeout` は使わない）。出力先はリポジトリの中の `target/` に置いた（一度目の実行では取りまとめが出力先をリポジトリの外にしたため、書き出しの試験が `output must stay inside this repository` で断った。出力先を直して最初から走らせ直した）。Cargo の target は K10.B-fix の別機の作業末と同じものを使い回した。最後に作業末の work を足した。

| 実行 | 終了 | 観測 | 所要 |
|---|---|---|---:|
| `lake build`・応答器のビルド | 0 | 既存のビルドで足りた | 1 秒 |
| 最適化した writer（`export_desugar_corpus`） | 0 | — | 601 秒 |
| 名前付き 4 試験・予算の入力の生成と書き出し | 0 | — | 52 秒＋91 秒 |
| `verify_adoption.py --registered --writer … --local-plan …` | 0 | 登録 107 件、承認外の差 0。manifest は各 1,937 行（golden 937）。期待 524 行（追加 81）。再固定 53 行・参照 79。局所 C16 499 行、未登録 0。局所計画の部分は `surface-all-0000`（拒否 499・正例 7）、`named-accessor-range-0000`、`entry-acceptance-0000`、`budget-whole-inner-0000` | 74 秒 |
| `check-formal.sh run --part surface-all-0000` | 0 | 鍵 506、行 533。`matched` 34・`mismatched` 0・`excluded` 499・`notReached` 0・`preparationFailed` 0・`notComparable` 0 | 27 秒 |
| `check-formal.sh run --part named-accessor-range-0000` | 0 | 範囲の対照 5 件が期待どおり（正 3 は `ok`、負 2 は「declared effect range does not cover the inferred range」で拒否） | 4 秒 |
| `check-formal.sh run --part entry-acceptance-0000` | 0 | 入口の必須 15 件は `matched` 7・`expectedRejection` 8、controls 2 件、追加 4 件は全て受理。`length-lower-bound` は第 1 回で 6 候補とも証明済みで再検査は `ok` | 23 秒 |
| `check-formal.sh run --part budget-whole-inner-0000` | 0 | 1 行が `expectedRejection` | 42 秒 |
| `verify_rejections.py --c16 c16-fixed.json` | 0 | 対応表 246 行・228 符号、固定 C16 419 行、未結合 0 | 4 秒 |
| `verify_adoption.py --registered --c16 <表層と予算の part.json>` | 0 | 現行 C16 500 行（499＋予算 1）、未結合 0 | 1 秒未満 |
| `scripts/check.sh --level work --base 603dfec16241be2766f105c8b1f0b9907ade088b` | 0 | 58 ファイルの差分から、書式、既定の clippy、既定の lib（成功 2,206、失敗 0、無視 34）、全統合ターゲット、`formal_build`、`python_syntax`、`policy_selftest`、規約、Skill 生成、仕様集計を選び、全て成功 | 917 秒 |

合格に必要な観測（上の表の「合格に必要な観測」）は全て満たした。これは登録した入力の局所の確認であり、F-CLOSE の全件の成功に代えない。作業末の検査の全出力（264,403 B、SHA-256 `23170309c7832750b027b58a5327fd3c6c930f824633ef62aef6d0ef00f27ad1`）は写していない。
