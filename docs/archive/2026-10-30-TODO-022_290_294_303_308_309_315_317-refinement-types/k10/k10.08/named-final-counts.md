# K10.08 の named-final が照合する固定件数

`golden.matched` の 1,084 → 1,156 は、J-K10-4 で承認された **Rust 受理 24 入力から加わる表層バッチの 72 行**で説明できる。群 1 の 72 件は別の鍵集合である。すべて Rust 拒否のプログラム行で、Lean の表層バッチに 1 行も入らない。承認前後の追跡資料と、K10.05 で保存した Rust の golden 書き出しを照合して、この区別を鍵で確認した。

調査対象の HEAD は `800d3fc98ff4281f09cbd74f922647b1fb2b737a`。本番の `store-nf` と `prep/bundle` は手元にない。1,156、50,778 および他分類 0 は取りまとめから受け取った観測値であり、本番の個々の Lean 行は未再読である。以下で「現行の期待」とする値は、観測値を使わずに承認済みの目録から算出した。

2026-11-29 に設計者が固定値の更新を決めた。[変更と本番集計の照合](#変更と本番集計の照合)に処置を記録する。調査本文の固定値は失敗時点の状態を示す。

## 鍵の照合

K10.05 の登録直前 `9db1d297992dde902085de499a9b9dacb80f4bd9` と調査対象の二つの manifest を `(group, name)` で突き合わせた。両方とも旧 1,832 入力をすべて保持し、既存行の変更は 0。両方の追加集合は、採否票で `approval == "J-K10-4"` かつ `group == "golden"` の行を `(group,input)` に射影した 105 鍵と一致した。`entry-acceptance` の 2 鍵はこの差集合にない。これは [draft.py](draft.py) 92–111 行が計画作成時に照合する入力差と同じである。[採否票](../k10.05/adoption.jsonl)・[質問票](../k10.05/j-k10-4.md)・[登録結果](../k10.05/results.md#承認後の登録)・[設計者の決定](../../../../../scripts/check/fixtures/formal-surface-approval.md)

現行台帳の `excluded/rustDiagnostic`、Rust `rejected`、Lean `notRun` の行のうち、新規の 81 鍵は群 1・4・5 の拒否と一致する。とくに、追加された目録行のうち採否票で群 1 とされ、Rust の書き出しでも `excluded` が空でない行から `(golden,input,program,null)` を作ると、質問票の群 1 の全 72 鍵と一致する。群 1 のどの `(group,input)` も下表の追加バッチ鍵の先頭 2 欄に現れない。`formal_plan.py` 4043–4049、4396–4404、4546–4566 行が拒否入力をそのように扱う。3 件の `noMainFile` は旧来の拒否であり、新規 81 件には含まれない。[現行の期待台帳](../../../../../scripts/check/fixtures/formal-surface-expectations.json)

| 承認群 | 全プログラムに加わる入力（受理／拒否） | 定義・実装から得る追加バッチ鍵 | 承認上の区別 |
|---|---:|---:|---|
| 1 | 0／72 | 0 | writer が必ず拾う拒否。K10.11 の既存のメソッド E0475 もここにあり、K10.12 の負 3 とは別 |
| 2 | 16／0 | 定義 44 | writer が必ず拾う正例。除外の台帳には入れない |
| 3 | 7／0 | 定義 21＋実装 6＝27 | 束縛 5 が 19 行、K10.12 の属性正 2 が 3＋5＝8 行。長さの正 2 は独立した `entry-acceptance` だけ |
| 4 | 0／3 | 0 | K10.12 の属性負 3（E0802・E0803・E0201）。Rust 拒否のみ |
| 5 | 1／6 | 定義 1 | 整形 6 は補助型検査の拒否。定数 1 は既定上限の writer で受理し、上限 1 の CLI で E0475 になる対照とは別 |
| 計 | 24／81 | 定義 66＋実装 6＝72 | 105 入力。独立した入口の 2 鍵を合わせて承認は 107 |

群・所属の根拠は [質問票 3–11、15–92、94–115、117–131、133–141、143–155 行](../k10.05/j-k10-4.md) と [K10.12 の候補 102–118 行](../k10.12/results.md)。K10.05 の [局所 C16 と表層正例の照合](../k10.05/results.md#mpgz690edgew-での確認の結果2026-11-29) でも、499 拒否に加えた群 3 の正 7 は、プログラム 7＋バッチ 27＝34 行である。

追加バッチの各鍵は、Rust の書き出しの非 getter・非メソッドの `inScope` 定義から `(group,input,definition,fn:…)`、`impls` から `(group,input,implementation,impl:…)` を作り、P1 対象外と Rust 拒否を除いて得た。これは [draft.py](draft.py) 195–237 行と [formal_plan.py](../../../../../scripts/check/formal_plan.py) 4874–4913 行の鍵の規則である。登録後の golden 937 入力について、目録と四文書の鍵・除外・P1 対象外・定義分類・網羅性の件数を照合した。旧入力側の現行バッチ鍵は 1,084、追加側の 72 鍵とは互いに素だった。旧本番の計画の本体鍵とは直接比較していない。

| 鍵集合 | 件数 | SHA-256 |
|---|---:|---|
| 群 1 の拒否プログラム鍵（採否票と Rust 書き出しが一致） | 72 | `27c7876323cc7ec19eeafaf505d3c154b1de88453f911e269de71688e49958e8` |
| 群 2 の追加バッチ鍵 | 44 | `dc92a58360be6e47ca430d7b8223c37a8ab27cbc39a9cf43c79cbdb0c31ef9fc` |
| 群 3 の追加バッチ鍵 | 27 | `b7782ef593279ecbfc1c889644659f6569c1493a50cdf4b20c5049062db0d3e6` |
| 群 5 の追加バッチ鍵 | 1 | `e36d78e7aff708b22de4fbe029383f5ce29750dbd5f9c38ef1857bd0f39fcc6b` |
| 追加バッチ鍵の和集合 | 72 | `c566ed58b9074d1c4520e38b9e040ea28ac8befa856f2b986b7cddc4f1c88f74` |
| 旧入力に属する現行のバッチ鍵 | 1,084 | `155b85d60f1f0a56c77edaef2d6e17c589337f54aea444bba123912723a0d0de` |
| 現行 golden バッチ鍵の全体 | 1,156 | `5b0aa137bcd206b10703a41b38876c2ac835fa932924c3972b9fa528d19d91e3` |

指紋は四項組を辞書順に並べ、UTF-8 の JSON 配列（区切り `,` と `:` に空白なし、末尾 LF、`ensure_ascii=False`）にしたバイト列から求めた。読み返した Rust 資料は [K10.05 の登録後に採取した golden の四文書](../k10.05/results.md#登録後の局所検査) であり、本番の束ではない。いずれもファイル名は `named-programs-<欄>.json`。

| 欄 | バイト | SHA-256 |
|---|---:|---|
| corpus | 8,399,877 | `fba5053a5b5e6690a1458cfe156b6e00e88f20e806042b2fed337b6f5bf642d8` |
| builtins | 906,257 | `36f009b3a557ebf3e4821dceb024e639b16bad94dac1fde220d2c19908a9559e` |
| stdlib | 9,916,774 | `bffa401d55e239f3d17e4b88659375803390c2b8c11e7dd0c279be5d27f58889` |
| coverage | 258,981 | `e4ea7a8f669a9917ee838d9f74eb45220f360a1d0f18d11d9fb95a4e85c298a0` |

## 固定するものと照合の入口

以下では [formal_plan.py](../../../../../scripts/check/formal_plan.py) を F、[check_named.py](../../../../../crates/benitoite/tests/desugar_export/check_named.py) を N、[exchange-manifest.json](../../../../../crates/benitoite/tests/desugar_export/exchange-manifest.json) を M と略す。行番号は調査対象の HEAD のもの。F 158、6631–6637 行の `_named` は N の `main(batch2_root=…)` を呼ぶ。F 6208–6213、6332–6367、6400–6404、6683–6685 行は先行段の報告と全 `surface-all` 部分を集める。区間の三つの失敗部分を named-final の母集団に入れる規則はない。

| 固定する件数・集合または条件 | 計算・照合 | K10 の承認による変更 |
|---|---|---|
| 段の依存、全 `surface-all`、成功の印 2 件と `surface-preparation-rejections.json` の存在 | F 6200–6213、6270–6272、6332–6367、6683–6685。前段の成功と過不足を照合し、出力には `match all six entries` と `agree with the fixed counts` を求める。K10.08 の 56 表層部分は [draft.py](draft.py) 147–156、170–192 行で維持。F 197 行の既定の段上限 1,800 秒は母集団の件数ではない | 部分 ID と依存は不変。105 鍵を既存部分に追加。報告に書く「準備拒否の総数」は N 232–235、1245–1249 行で集計され、ここでは存在だけを検査 |
| 全入力の鍵・順序・拒否・定義分類・網羅性の行、生成の鍵全体 | N 309–387、820–875。現行 [routing-manifest.json](../../../../../crates/benitoite/tests/desugar_export/routing-manifest.json) と M の `programs`。golden は `testdata` の探索集合、random は `random-0.bnt` から `random-999.bnt` まで。両側表と網羅性の順序は corpus に一致、独立 corpus と全件 corpus は互いに素。拒否の補助欄は空、`NoMainFile` の場所は対応する相対パス | 群 1–5 の 105 鍵を両目録に登録済み。生成の鍵、既存 1,832 行は不変 |
| 通常交換の版とカタログの同一性 | M 118–122 の corpus 20、table 10、program coverage 9。独立の coverage は 8。N 825–841、1223–1227。カタログの版・profile・SHA-256 および P1 の参照は [p1_scope.py](../../../../../formal/tests/p1_scope.py) 109–169、204–228 行 | J-K10-1 の本体別上限で通常 corpus は 19→20 に変更済み（[draft.py](draft.py) 138–143 行）。J-K10-4 は版と標準表を変更しない |
| P1 対象外の入力と参照名、照合対象の入力と拒否入力 | M の `p1OutsideByGroup={}` と各行の `p1Outside`。N 827–832、877–886、912–925。表層は受理した元入力と P1 対象外の互いに素な和集合が Rust 受理全体。元入力の単独検査は `{"ok":true}`。Rust 拒否の鍵には Lean を起動しない（F 4396–4404）。三段の P1 絞り込みと表層の対象外の鍵・名前も同じ | 対象外は旧と同じ 24 golden 鍵、生成・新規・名前付き独立は追加 0。Rust 拒否 +81、比較対象 +24 は登録済みの入力から決まる |
| 全プログラムの脱糖の群・入力・定義・分類、組込みの鍵、プログラム網羅性の入力・件数 | N 736–783、890–907。脱糖は `programs` と `definitions` の matched／mismatched／outside／excluded を M の行から再集計し、報告に P1 で取り除いた側を足して比較。不一致の配列は空。組込みの入力順は Rust 受理かつ P1 対象内のものに厳密一致、errors は空、summaryMismatchCount・nonconvergedCount は 0。プログラム網羅性は P1 除外後の入力数（Rust 拒否の空行も含む）と matches＋bindings の総数が一致、mismatched・outOfScope・fuelExhausted は 0。F 6233–6253 の先行段でも検査 | 目録から追随するので、集計定数の変更は不要。次表の差を得る |
| 全表層バッチの非標準行 | N 796–817、863–867、924–933。単独 `program` 行、getter、標準本体を数えない。実装はメソッドごとでなく実装を一行とし、`unconverted` を `outOfScope` に合算。行から求める群別の和はバッチの合計と一致し、全体行数は目録の対象行の合計と一致。M 27932–27951 の固定値は golden `matched=1084`、random `matched=50778`、両群の `tailMatchNormalized/outOfScope/lazyRestriction/mismatched/preparationFailure` は各 0 | golden matched の定数だけが未反映。1,084＋44＋27＋1＝1,156。random と他の分類は据え置く |
| 別枠の標準本体の鍵、件数、末尾の照合 | N 145–223、931–932。カタログと `CatalogKeys.lean` の一意な対応、遅延の束 8、保持する実装 13 鍵（String の Semigroup/Monoid と Show 11）を検査。各入力の標準参照の閉包から core の対応先と accessor を除いた鍵集合を再計算。重複なし、`checked=tailNotCompared=集合の大きさ`、mismatched 0、準備エラーなし、`tailMatchAgrees=True` | 新しい受理入力は標準参照を持ち得るので件数は追随する。固定の総数はない。本番の数と鍵は付属台本で採る。K10.05 はカタログや除外規則を変えていない |
| 局所の batch2 3 群 `op/failure/character`、先行 batch3 の `k3/k4/m1/t3` | N 1177–1199。[test_batch2_exchange.py](../../../../../formal/tests/test_batch2_exchange.py) 164–213 行は 5 文書の版 20/10/10/8/9、golden・非空、六入口の受理または既定の準備拒否分類を検査。適用される比較で不一致・fuel 枯渇・範囲外・遅延制限・末尾正規化は 0、脱糖の差と組込みエラーは空。M 5–19、28553–28557 の failure 定義 `{failure-polymorphic:4,failure-handlers:4,failure-values:5,failure-nofail:1}` と character `{character-domain:4}` を実 corpus から照合。[check_failure.py](../../../../../crates/benitoite/tests/desugar_export/check_failure.py) 12–57 行は Fail の型・NoFail の効果 2 個と拒否理由・位置 `call signature is invalid/[0,0,1,0,0]`、不整合署名の終了 2 も固定。batch3 は各報告の非空と `surface_checks>0`、先行段は F 6273–6278 の六入口の成功集合を照合 | J-K10-4 の全プログラム登録とは別。J-K10-1 の版・batch3 の既定上限の期待は反映済み（`6120841f4`）。at-entry と at-runtime は依存の成功を引き、ここでは再実行しない。分散版の named-final は [check_batch3.py](../../../../../crates/benitoite/tests/desugar_export/check_batch3.py) 自体を再実行しない |
| 独立の幅付き `width-smoke` の入力順、定義・表層・脱糖・組込み・網羅性 | N 632–663、M 28523–28543。順に `width-signed.bnt:12, width-unsigned.bnt:13, width-float.bnt:5`。除外なし、単独受理、脱糖と表層は matched 30・その他 0、組込み 3 入力・エラー空。網羅性は空比較を終了 1、matched/mismatched/outOfScope/fuelExhausted は 0。版 20/10。表層の期待 30 は入力から合計し、M の `width.surfaceCounts` は読まない | 別の固定入力。J-K10-4 の 105 鍵・入口 2 鍵も K10.12 の試料も含めない |
| 名前付き独立の stem 集合と受理 | N 1211–1222、F 6262–6269、6640–6650、M 21–117。分散版では次の 10 stem の先行段の受理を読む。定義数（順に 1,5,5,3,1,2,1,2,40,2）、定義分類・表層・網羅性・範囲・外部証明の固定値は各先行段で照合（下記） | J-K10-4 の独立入口 2 は `entry-acceptance` であり、この stem 集合に加えない |
| 独立の網羅性の鍵・件数・報告 | N 390–403、1223–1244。M 27847–27930 の三つの `boundaryNames` を文字列の集合として照合し、重複不可。通常の名前付きは境界 10／生成 0／seedXor 0、全件は境界 20／`random/0..9999`／seedXor 57793、view 版は境界 28／`future/random/0..9999`／同 seedXor。版はすべて 8。matched はそれぞれ 10、10,020、10,028、mismatched・fuelExhausted は 0（M 123、28518–28522、28558–28562）。独立 `named-corpus` は再実行し、全件・view は先行報告を読む | プログラムに付く網羅性とは別。境界名・seed・生成範囲を変える承認なし。writer は [coverage_export.rs](../../../../../crates/benitoite/tests/coverage_export.rs) 846、947–953、1006–1020 行 |
| 全プログラムおよび名前付きの変異の鍵、拒否理由・経路 | N 959–978、981–1063、1074–1104。一般の穴・パイプ 6、一般のメソッド・辞書・操作 3、独立の名前付き呼出し 6。穴順と引数順の 2 変異は脱糖差 1（一般の穴順は該当する群・入力および定義・プログラム各 1 も照合）。残る 13 は `MUTATION_REJECTIONS` の全 13 鍵に対応し、終了 1 と理由・経路の完全一致、準備拒否に移らないことを検査 | 変異元と期待を K10.05 は変更していない。K10.12 の属性負 3 は Rust 拒否であり、これらの変異に足さない。実際の再実行は今回の停止箇所の後 |
| 外部拡張型の集合、漏れを作った場合の拒否 | N 1107–1154。`IOErrorKind, NetworkErrorKind, ParseError, ParseError, ConversionError` の順序と record フラグ（偽・偽・真・真・真）、依存パッケージ `package:Dep`、外部型の表と view の順序・重複なし。五入口で漏れを終了 2、`coverage view/package mismatch` として拒否 | 別の固定入力。J-K10-4 では変更なし。今回の停止箇所の後 |

10 stem は `named-types, named-declarations, named-calls, named-static-calls, named-positional-holes, named-annotation-only, independent-program, extensible-package, generated-record-property, checked-index-replay`。各鍵は `(golden,stem)` で、P1 の先行報告は `accepted:1`。N 550–628 行と M 21–117 行では、表層の既定の比較数は各定義数、`generated-record-property` は定義 40（inScope 33、accessor 7）から表層 30。プログラム網羅性 `(matches,bindings)` は順に `null,null,(1,0),(0,0),(0,0),(0,0),(1,0),(1,0),(5,0),(1,0)`。N 266–285 行の範囲付き宣言は非 Top 17 と `project` の `bind.ty` に `path.tree=["data"]`。N 459–548 行と M 111–115 行の外部再生は `Benitoite.Range.CheckedIndex` の照会 6・使用 1。単独の original 1 回、応答のある回 1、義務 1、優先度 0–5、全回答が proved、単独の拒否証明書 0、バッチの採用は回 0。前提番号をずらす／範囲内で回す二つの対照はそれぞれ、単独で終了 1・拒否証明書 6、バッチで終了 2・matched 0・preparationFailure 1 を求める。これらは先行 `_named-input` の期待であり、分散版の named-final がその場で全 10 件を再実行するわけではない。

M 27953 行からの `historicalProgramReports` は旧記録であり、この入口では読まない。`namedExcluded` と `width.surfaceCounts` もこの入口の照合には使わない。表層の例外台帳 524 行、C16、`budget-whole-inner` の期待拒否 1、局所入口 15 件（対照 2 は別）は K10.05 の承認で管理するが、`programReports.surfaceCounts` の母数ではない。[K10.05 登録結果](../k10.05/results.md#承認後の登録)

## 母集団から再計算した件数

旧は登録直前の目録、現行は承認済みの目録を使った。P1 対象外と Rust 拒否を区別し、残りについてだけ `surfaceChecks` と `scopes.outOfScope` を積算した。脱糖は `definitions` をそのまま数え、P1 対象外の定義を別に積算した。網羅性は `coverage.matches` と `coverage.bindings` を別々に足した。目録の追加 105 と台帳の追加 81 は [draft.py](draft.py) 92–143、195–237 行、[計画](plan.md) 5–9、55–64 行、[準備での監査](results.md) 127 行の記録とも一致する。

| 項目 | 旧 → 現行の期待 | 現行の固定値との差 |
|---|---|---|
| 全入力（golden／random） | 832／1,000 → 937／1,000 | 0。目録は 1,832→1,937 に更新済み |
| Rust 拒否（golden／random） | 418／0 → 499／0（現行 golden は診断 496＋入口の `noMainFile` 3） | 0。現行台帳の全 524 は 499＋P1 対象外 24＋別の予算拒否 1 |
| P1 対象外入力／定義 | golden 24／42、random 0／0 → 同じ | 0。除外鍵と参照名も既存行から変わらない |
| 単独表層／組込みを比較する入力（golden／random） | 390／1,000 → 414／1,000（全 1,390→1,414） | 0。入力鍵から再計算 |
| 脱糖プログラム（matched, outside, excluded, mismatched） | golden (390,24,418,0) → (414,24,499,0)。random (1,000,0,0,0) 不変 | 0。P1 で外した 24 を戻した数。Lean の生報告はその 24 を含まない |
| 脱糖定義（matched, outside, excluded, mismatched） | golden (1,191,42,0,0) → (1,270,42,0,0)。random (72,778,0,0,0) 不変 | 0。P1 で外した 42 を戻した数。全定義 74,011→74,090 |
| プログラム網羅性の入力（P1 除外後、Rust 拒否の空行を含む） | golden 808→913、random 1,000 不変。全 1,808→1,913 | 0。鍵数から再計算 |
| プログラム網羅性の比較（P1 除外後） | golden matches 235→239、bindings 48 不変。random 16,235＋6,000 不変。matched/cases 22,518→22,522、他分類 0 | 0。現行の行から再計算。N 939 行の表示は P1 除外前の合計で、22,531→22,535 |
| 表層の利用者側の実装（比較対象） | golden 17→23、random 10,000 不変 | 0。定義数ではなく実装行で数える |
| 表層バッチの matched（golden／random） | 1,084／50,778 → 1,156／50,778、合計 51,862→51,934 | **golden ＋72 のみ**。取りまとめの観測もこの列と一致 |
| 表層バッチの他の 5 分類（両群） | 各 0 → 各 0 | 0。新規の対象外・未変換・遅延制限・準備失敗・不一致・末尾正規化を承認していない |
| 独立の網羅性と幅付き、batch2、名前付き独立入力 | 上表の固定件数・集合のまま | 0（承認に基づく期待差）。停止箇所より後の再実行結果は未確認 |
| 標準本体の別枠 | 受理入力の標準参照から毎回計算 | 固定値なし。本番の値は未確認 |

表層部分の `part.json` で数える `matched` には単独の受理プログラム行も入る。この母集団なら 51,934＋1,414＝53,348 を期待する。これは以前の 53,252 に対して +96（バッチ +72、入力 +24）であり、named-final の 51,934 と同じ数ではない。予算の承認済み拒否は別部分である。

登録前後の M は `programs` 以外の全欄が同じだった。このうち、承認された追加によって変わるのに古い値のままの集計は `programReports.surfaceCounts.golden.matched` だけである。今回の失敗位置から、N 933 行より前の脱糖・組込み・プログラム網羅性と標準本体の検査はその実行で通過したと分かる。933 行より後の変異・名前付き独立の再確認・独立の網羅性については、固定値を変更する根拠がないことと、本番で実際に通ることを区別する。

## 本番の保存済み報告の再読

[読み取り専用の集計台本](named-final/count.py) を mpgz690edgew の作業木に置き、リポジトリ根から次のように実行する。作業木は調査対象と同じ manifest・台本を持つ版を使う。入力は通常の K10.08 の束であり、区間だけを走り直した束で代用しない。

```sh
R=~/src/benitoite-m014/k10.08/target/fconn-k10.08
A=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10.08/named-final
python3 -B "$A/count.py" --store "$R/store-nf" --bundle "$R/prep/bundle"
```

台本は既定で束の隣の `execution-plan.json` を使い、`store-nf/<部分 ID>/part.json` の成功・計画の指紋と、読んだ各報告の指紋を確かめる。全表層部分の `surface-report.json` から参照されたバッチ報告を一入力ずつ読む。観測した本体鍵を計画の `rowKeys` および `part.json` のバッチ分類と照合し、承認群別と現行 golden 全体の件数・SHA-256、固定値との差、標準本体の別枠、保存済みの脱糖・組込み・網羅性の報告の照合結果を標準出力に出す。旧固定値との説明済みの差だけでは失敗にしない。台本は Lean・Rust・git を起動せず、元資料も結果も書き換えない。停止後の変異や実入口を再実行するものではなく、named-final の成功を代用しない。手元では受理・Rust 拒否・P1 対象外を各 1 件含む合成資料で、群ごとの集計と報告の指紋改変の拒否を確認した。本番資料での所要時間と結果は未確認である。

## 修正案（調査時点）

現行 M の `programReports.surfaceCounts.golden.matched` だけを **1,084 → 1,156** とする。根拠は、旧 1,084 と J-K10-4 で承認された 24 入力のバッチ鍵 44＋27＋1 の互いに素な和である。同じ変更に旧値・追加した鍵の指紋・承認への参照を残す。修正に進む前に、付属台本で本番の `newBatchKeys`、`goldenBatchKeys`、他分類を確認する。期待にない鍵や分類差を見つけたら、件数を寄せずに元報告とともに J-K10-4 の判断に戻す。

[J-K10-4 の「旧固定件数の書き換えで不一致を消さない」](../detail.md) は、実績に合わせて旧母集団の期待を変更することを禁じている。この案では旧目録・旧計画・R60/R70 の旧期待と `historicalProgramReports` を残し、現行の目録へ既に承認済みの追加だけを集計値に反映する。比較の分類や除外、個別の承認・診断・証拠を変更しない。群別の固定値の照合も、個別行の照合も維持する。実測を新たな期待の出どころにしない。

本調査では追跡ファイル、git の状態、処理系、固定値を変更していない。lake、ネットワーク、SSH は使用していない。

## 変更と本番集計の照合

2026-11-29 の設計者の決定に従い、作業開始版 `1142d7218f70d7aeed5d2ab95e10ffb25873833e` の [交換 manifest](../../../../../crates/benitoite/tests/desugar_export/exchange-manifest.json) で、`programReports.surfaceCounts.golden.matched` の 1,084 を 1,156 に変更した。追加は [J-K10-4 で承認した受理入力](../k10.05/j-k10-4.md)による 24 入力・72 バッチ鍵である。[設計者の承認記録](../../../../../scripts/check/fixtures/formal-surface-approval.md)を根拠とする。既存の `surfaceCountsRule` は母数の数え方を記す欄なので、変更の履歴はここに置く。manifest の構造と、他の固定値・期待・鍵は変えていない。

[本番の読み直し](named-final/evidence/count.json)の `newBatchKeys` は 72 鍵、SHA-256 は `c566ed58b9074d1c4520e38b9e040ea28ac8befa856f2b986b7cddc4f1c88f74` であり、調査で独立に求めた和集合と一致した。旧入力側 1,084 鍵と現行全体 1,156 鍵の指紋も一致した。保存済みの 56 部分の集計では、群 1・4 の追加バッチは各 0、群 2・3・5 は順に 44・27・1 で、全行が matched だった。生成 50,778 と両群の他分類は旧期待と一致した。現行目録からの再計算と本番観測は更新後の固定値に一致する。

`git grep` で件数と `surfaceCounts` の参照を探した。比較器は manifest を直接読む。[formal_plan.py](../../../../../scripts/check/formal_plan.py) の群別件数の自己検査は合成した対照（golden 2・random 1 matched、random 1 out of scope）を使い、named-final の成功の照合は件数を含まないログの印を使う。いずれにも現行値の写しはない。[R50 の検査文書](../../r50/checks.md)と [R50.20v の表](../../r50/r50.20v/results.md)、当時の決定・結果にある 1,084 は旧母集団の値なので残す。この調査の比較表と `count.json` の `fixed` も失敗時の証拠であり、更新しない。

### 全比較の計画に残る証拠の差

[現行の期待台帳](../../../../../scripts/check/fixtures/formal-surface-expectations.json)の P1 対象外 24 行は、交換 manifest 全体を証拠として参照する。ファイルの大きさは 590,459 バイトのままだが、SHA-256 は `54bee26f5bae462da9553e887ac30f024f1e69c5ad889e0d12631da864874be8` から `778b3d9f5ba63ae8943053268c8d5746fca498e9a893fc792fdd1afe9db2f52c` に変わった。再計算した 524 行を台帳と照合した結果、判定・承認・鍵に差はなく、差はこの 24 参照の指紋だけである。台帳の指紋は今回変更していない。

現行ファイルで [draft.py](draft.py) の `expected_changes()` を呼ぶと「承認済みの登録と現行期待が異なる」、独立期待の照合は `approved surface expectation lacks its independent material` で止まることを確認した。[K10.05 の登録時の検査](../k10.05/verify_adoption.py)も、当時の登録以外の変更を拒むため「交換 manifest の入力外の欄が変わった」となる。記録の改変や照合の緩和はしない。次の全比較の計画を作るには、取りまとめが [J-R60-11 の案 A](../../r60/detail.md#j-r60-11-ゴールデンの文言の変更で変わる比較の期待の証拠をどう再固定するか)に従って現行の証拠だけを再固定し、実行計画と引用の扱いを確定する。旧計画のまま更新した作業木を使うと作業木と計画の一致検査を通らない。
