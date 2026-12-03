# R50-L.12 F-CONN 前の Lean の監査

基準 B_WORK は群 E の受け入れ `1a3622656c225127beddd9af36214acb37271208`、ブランチは `m014/r50-l.12` である。群 C〜E の P1 の引き渡し、11 月 22〜24 日の設計者の決定、L.04〜L.11 の報告と移動した L.09、L.14c の軽 1〜4、群 E の軽-6を照合した。段末のレビューと処置の確認は群 F の取り込み後、F-CONN の前に行う。 [群 C〜E の結果](../results.md) [設計者の決定](../../README.md) [L.14c のレビュー](../../reviews/RV-R50-L.14c.md) [群 E の処置の確認](../../reviews/RV-R50.E-check.md)

## 変更先

| ファイル | 変更 |
|---|---|
| `formal/Benitoite/Exchange/ProofRecheck.lean`、`formal/SurfaceCheck/Batch.lean` | 証明書を含まない任意の停止について、使用数が照会の比較用上限に達したことを確かめる。`decodeAnswer` が上限超過を拒否するため、例外にできる使用数を上限との等号で検査する。 |
| `formal/Benitoite/Release/Refinement/Surface/RangeProjectionEntryExamples.lean`、同 `CheckedRangeEntryExamples.lean` | `indexValue` の結果の等号と CheckedIndex の局所束縛 `0 <= q` を証明書なしで受理する正例を追加した。元の負例・証明書付き正例もそれぞれ走る。 |
| `formal/Benitoite/Exchange/ProofSearchExamples.lean` | 閉じた範囲と開いた範囲で、`andFalse` の打切り、供給された証明書を再検査したときの打切り、枝の事実の要否を固定した。 |
| `formal/tests/CertificateScan.lean` | バッチの再検査で、比較用上限だけが違う応答を再利用しない対照を既存の比較段に加えた。未変換入口には任意の停止の使用数 1 と 0 の対照を固定した。 |
| `docs/design/07-quality/07-04-formal-semantics.md` | 収集、実入口、バッチの証明書の再検査と、任意の停止を記録する条件の対応を記した。 |
| `r50-l.14b/results.md`、`r50-l.14c/results.md` | 内部探索の打切りと応答器の上限停止を分けた。L.14c で正例を固定済みだった範囲を 5 件中 3 件とし、残る 2 件をこの単位に対応させた。 |
| [Axioms.lean](Axioms.lean) と本記録 | 定義・言明・仮定と、局所の検査を保存する。 |

## 定義・言明・仮定の対応

| 対象 | 読んで照合した境界 |
|---|---|
| 主定理と表層の開始 | `MainTheorems` の `config_preservation`、`config_steps_preservation`、`config_initial_typing` と、`MainConfigTheorems.program_guarantees` を照合した。同じ `P` と `B` について `WellFormed`、`WellTyped`、`EffectsOk` と状態付き応答の契約を使う。固定した `σ` の下で資源表の型付けを含む構成の進行・保存、エフェクトと対象の保証を得る。`SurfaceMain.main_typed_realized` は結合先の核で main の閉包の型付けを作り、`main_start` は開始条件を付ける。`SurfaceLibrary` の資源付きの系は、この開始と同じ表の構成の保証を組み合わせる。 |
| 全件表と完成表 | `prepareCanonical` は corpus 19 と table 10 の宣言を読み、同じ宣言列から組込み、構成子、型クラス、レコード、取得関数、実装、外部の表を作る。正規化した標準の署名と効果の所属・発行をカタログの全件で照合し、資源の署名と照会の結果型も検査する。`prepareCanonical_basis_exists` は同じ表の型付けの七射影の一致を与える。標準の到達した本体と実装は束の証明書と上限 40,960 を用い、比較の倍率を重ねない。 |
| 実入口の四定理 | `checkCanonical_linked_transfer` は結合・弱化・完成表との型付けの欄の一致の下で型付けを移す。`checkCanonical_complete_sound` と `checkCanonical_resource_sound` は受理した実際の核と完成表に適用し、後者は状態付きの応答契約の下で `ProgramGuarantees` を与える。`checkCanonical_simulation` は同じ完成表で先に承認した応答の契約、開始、閉包と資源表の条件を使い、篩の解決の前後の事象列を対応させる。`checkCanonical_response_exists` は受理した入力について応答契約と完成の証人を構成する。未証明として引き継がれた `originalTable` と内部行の無い完成表の同値、および `BodyFormation.formedBlock` の停止と従来の変換との一致は既存の 07-04 の範囲に従う。 |
| O088・O157 の外部 | `checkExternals` は検査器と同じ `P` の `ExternalWF` を返す。`ExternalSignature.WF` は名目 ID、型の所属と使用経路、引数の借用・結果の所有、資源を使う場合の State を検査する。`ExternalCallAdmissible` と `ExternalArgs` は具体化した依存列・範囲と値の型付けを渡す。`ExternalModels.ModelCase.composition` と `responses` は Model、ModelTargets、ModelHttp ごとに同じ拡張表を使う。宣言条件は順に `True`、`HasFile`、`HasHttp` である。外部三条件は生の応答の carrier と非 exit、応答の存在、対象の空列である。篩を受信後に再検査する `checked_typed` と `external_adequate` は同じ宣言と型付きの入力に適用する。実際の ABI／IO の評価はこの抽象関係の比較範囲外である。 |
| return | `BudgetAnalysis.analyzeExpr_returned`・`analyzeBody_returned` は同じ入力・キー・予算の `EvalPartial` の返却値を `Report.returned` へ結ぶ。親、独立入力、別本体の正常域と返却域の整数七幅を版 2 の読者で別の必須欄として読む。未対応・停止・腕の読み飛ばしの返却域は全値域であり、状態と理由が残る。比較可能な本体の欄欠落は読取拒否となる。 |
| O121 の未変換入口 | `CertificateScan.collectWith` は保留に依存する照会を記録する。C2 の鍵は path・index・候補、文脈は順序付き前提・目標・sort・上限である。C3 は版・基礎・回・ハッシュ・鍵集合・操作数・証明書を照合する。`ProofRecheck.checkTable` は固定証明書を保ち、候補ごとの表を未変換の `CheckAccept.checkProgramAccepted` へ渡す。`validateSelection` は仮置きを外して走査し、採用した証明書の文脈を再照合する。比較用上限は利用者の照会と再検査に適用し、`proofRecheck_sound` が得る `CheckedUnder` と必須判定の `Accepted` は元の準備に関する結論である。 |
| O121 のバッチ入口 | `originalAnswers` は未変換の照会文書を再計算し、応答を読み直す。`borrowAnswers` は同じ鍵と文脈の証明書だけを再利用し、別文脈には新しい照会を発行する。`Target.check` と `selectUses` は正規化した対象の定義・実装の型と必須判定を、候補ごとの証明書表で検査する。元のプログラムの型付けの証拠は未変換入口で得る。 |
| 生の報告からの失敗伝播 | 変更された前提・sort・上限・依存が記録と合わないと応答の読み直しを拒否する。未対応で照会を符号化できない場合や、供給済みの不正・停止の診断は `ProofQueries` の `integrityError` または比較理由へ伝わる。証明できない必須の義務は、再検査が通らず照会の進展もない場合に `no progress` で終わる。未使用の壊れた証明書も `rejectedCertificates` で一巡を失敗にする。両入口とも採否・理由と本体の判定を保持し、終了状態 0 だけから一巡の完了を判定しない。 |

主定理・四定理・01-12・交換の署名と版は基準から差分 0。実入口と外部三モデルの定理は既定の `Benitoite.lean` の import に含まれる。 [07-04](../../../../design/07-quality/07-04-formal-semantics.md) [義務表](../obligations.md) [署名 C1〜C4・C17](../signatures.md)

## 局所検査

`L` は指定の `LAKE_LOCK_DIR=<r50-work>/locks <lean-tools>/lake-locked.sh codex-r50` を表す。`B` は `<repo>/formal/.lake/build/bin`、`T` はこの単位の一時領域である。Lean の一ファイルの検査には `-M 12288` を付けた。

| 完了条件 | コマンドと観測 |
|---|---|
| 標準の八束、固定証明書の正負 | `L env lean -M 12288 --run tests/StandardBundleCertificates.lean check <1〜8> <input> <builtins> <operators>`。全件終了 0。各束の `realized=accepted` は順に 64、72、68、75、54、70、76、71、すべて `deferred=0 agrees=true`。合計 550/550。第 3 束で別本体・ずれた位置の証明書を拒否した。同じ三文書で `list-contrast 3` と `refinement-contrast 4` も終了 0。`NonEmptyList.fromList: guarded empty-list arm rejected`、`Range.checkInteger: invalid record argument to Refinement.check rejected`。 |
| O088・O157 の外部の局所接続 | `B/coverageProgramDiff <deep-coverage> <deep-builtins> T/external-coverage.json`、`B/desugarDiff <deep-corpus> <deep-builtins> <deep-stdlib> T/external-desugar.json` は終了 0、網羅性は 1 件、脱糖は 1 プログラム・3 定義が一致。続けて同じ 3 文書を `B/surfaceCheck ... golden external-deep T/external-surface.json --write-queries T/external-queries --proof-multiplier 10 --proof-steps 100000`、共有の `answer_proof_queries`、同じ入口の `--read-answers` へ渡した。外部証明の照会 6、最終 `ok=true`、`rechecked`、`used=1 unused=5`、追照会なし。区間の採取済み資料は `B/intervalDiff analyze <deep-interval-corpus> T/external-interval.json` で両本体を `wholeBudgetSkipped` と報告した。これは書き出し用の全体上限 0 の資料で、`accepted=false`、終了 1、`emptyComparison` と `allTop` の対照である。外部を理由に比較から除いた件数は局所の範囲で 0。新しい全件の計数は未実施。 |
| return と独立交換 | `python3 -B formal/tests/test_interval_exchange.py`、終了 0。`observation inventory: 11 rejections`、CLI 起動 171、5 profile の定義数 8・9・41・7・108。正常域と返却域、各幅、親・独立入力・別本体の返却域を取り違えた負例を実読者が検出した。 |
| 任意の停止 | `python3 -B T/stops.py <repo> T/baseline baseline` および `python3 -B T/stops.py <repo> T/current-stops2`。現役の `optional-branch` 固定入力の照会 12 件はすべて比較用上限 1 と照合した。基準版は使用数 1 と 0 の両方で、両入口とも終了 0。修正後は使用数 1 の未変換・バッチとも終了 0、`rechecked`。使用数 0 の未変換は実入口の `ok=true` を保ち、終了 1、`stage=failed reason=comparisonStepsExhausted`。バッチは終了 2、`preparationFailed`、`original comparisonStepsExhausted in round 1`。未変換の報告では鍵・手数・理由を両方とも 12 行保持した。 |
| 保留・不一致・再検査 | `CARGO_TARGET_DIR=<r50-work>/cargo-target CARGO_INCREMENTAL=0 python3 -B formal/tests/test_proof_recheck.py B/surfaceCheck`。終了 0。`bad-premises`・`bad-sorts`・`bad-comparisonLimit` は各終了 1、`recorded queries differ from the recalculated query document`。不正な証明書は未使用でも終了 1、`rejectedCertificates`。必須の停止は終了 1、任意の使用数 1 では 12 停止を残して終了 0。C17 の `mixed` は未変換を受理し、バッチの 3 行が一致、同鍵・異文脈の採用は `used=1 unused=5 rejected=0`。読み戻しは候補件数を改変した報告を拒否した。初回は共有 `CARGO_TARGET_DIR` の指定を欠き、応答器が終了 2。指定後に同試験を通し直した。 |
| 台本への伝播の確認 | `python3 -B scripts/check/formal_plan.py --self-test`、終了 0。非空の照会の対照で `unsupported`・`bad-proof`・`budget`・`premises` は各 Rust 起動 1 回で失敗。`stage exits: 7, notReached, 9, 0; 4 keys retained`。比較の 40 負例はすべて拒否した。 |
| 未対応の実応答 | `python3 -B - <repo> T/required-unsupported`。既存の `return` 固定入力を発行し、必須の 6 照会に `unsupported`・`unsupported term` を返した。再検査は終了 1、`result.ok=false`、`stage=failed reason=no progress: no new or changed pending query`。同じ応答と理由を生の報告に 6 行残した。 |
| 生成された走査の写し | `python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check`、終了 0、出力なし。 |
| Rust 本体の指定差分 | `git diff 1a3622656c225127beddd9af36214acb37271208 -- crates/benitoite/src \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'`。grep 終了 1、該当 0 行。 |
| 再開後の既定ビルドと追加した固定例 | `L build`。終了 0、`Build completed successfully (2753 jobs).`、実行 3 秒。初回は `ProofSearchExamples.lean:153:19` の `unexpected token '=>'` で終了 1。偽の子のパターン式を括弧でくくり、`L env lean -M 12288 Benitoite/Exchange/ProofSearchExamples.lean` が終了 0 の後に再実行した。閉じた範囲と開いた範囲の `andFalse` の全固定例と `indexValue`・局所束縛の正負が既定ビルドで通過した。CheckedIndex の出力は `(i) 元の下限での受理: true`、`(i) 証明書なしの拒否: true`、`(i) 証明書付きの受理: true`。最終ビルドの `sorry` の診断は 0 行。 |
| 上限だけが違う応答の対照 | `L env lean -M 12288 tests/CertificateScan.lean`。終了 0、`C17 batch: same limits reused six answers; changed limits issued six new queries`。同じ上限 73 は回 0 に 6 件、そのうち採用 1 件。比較用上限だけを 146 にすると回 0 は 0 件、回 1 に同じ鍵・文脈の 6 件を要求した。同ファイルの未変換の任意停止の固定例は `C17 optional stop: use at the limit completed; use below the limit failed`。走査・証明の 2508 宣言の公理監査も終了 0。 |
| 照会の生成と未変換の純粋な検査 | `python3 -B formal/tests/test_certificate_scan.py`、終了 0。`C17 invalid argument forms rejected=4`、`all expected C2 and strict-entry outcomes reached`。閉じた範囲・開いた範囲の return の証明書付き受理と、鍵を動かした拒否を確認した。 |
| 正規名の準備と標準・利用者の上限 | `L env lean -M 12288 --run tests/StandardPreparation.lean` と `L env lean -M 12288 --run tests/ResourceQueryPreparation.lean`、各終了 0。`closure proof limits: standard=40960 user=409600`。同名で結合が異なる取得関数、利用者宣言との重複、証明書の重複、record の重複、資源照会の引数・結果型・署名の欠落を拒否した。 |
| A-L | `L env lean -M 12288 <r50-l.12>/Axioms.lean`。終了 0、`619 declarations audited, no unexpected axioms or sorryAx`。下に出力を示す。 |
| 作業末の work・sandbox 外・別構成または別機・全書き出し・全比較 | 未実施。取りまとめと R50.20 の割り当て。 |

## 外部照会が 0 件になった変更

同じ corpus・builtins・stdlib を固定し、利用者の継承上限 100,000、比較倍率 10 で未変換入口を起動した。現行と、現行から命題探索の実装だけを取り替えた二つの対照を比べた。第一の対照は L.14 前の探索と呼出し順、第二の対照は L.14 の手数上限と矛盾の索引を保ったうえで L.14b の目標分割を外したものとした。L.14c を含む入出力、型検査、走査、選択の部品は、両対照で同じ現行のオブジェクトを使った。

`L env python3 -B T/ablate.py T` では、`lean -M 12288 --root=<対照の領域> --setup=<現行の setup> -c <出力 C> <CheckPropositional.lean の対照>` を使った。現行の Lake の C コンパイルとリンクの引数を使い、`surfaceCheck.rsp` の該当オブジェクト一つだけを差し替えた。最初は `--setup` を省いたためパッケージ名を含むシンボルが一致せずリンクに失敗した。再実行で現行の setup を指定し、両方の対照を作成した。実行は `python3 -B T/historical.py T/<出力先> <対照名>=<surfaceCheck>` と追加 2 入力の同じ台本で、指定した各一入力に `--write-queries <出力先> --proof-multiplier 10 --proof-steps 100000` を使った。

| 固定入力 | L.14 前の探索 | L.14 の探索、目標分割なし | 現行の照会 | 現行の内部証明の観測 |
|---|---:|---:|---:|---:|
| `k4/range` | 48 | 48 | 0 | 60 |
| `g3/checked-lists` | 108 | 108 | 0 | 216 |
| `opaque-wrapper-key` | 108 | 108 | 0 | 156 |
| `testdata/stdlib/range.bnt` | 96 | 96 | 0 | 96 |
| `opaque-wrapper-equality` | 48 | 48 | 0 | 72 |

どの起動も終了 0。分割のない両対照では `stage=collected`、`result.ok=false`、現行では `stage=collected`、`result.ok=true` だった。最初の 3 入力の 264 照会はすべて `obligation=required`、目標の先頭は連言であった。現行の観測で同じ JSON の照会を探すと 264 件とも `internal` であり、2 対照間の観測も一致した。この 3 入力で外部照会を不要にした処置は L.14b の目標の連言の分割である。L.14 の上限と矛盾の索引だけでは件数は変わらない。 [群 C の一巡](../r50-c.close-c/results.md) [群 E の採取](../r50-e.fix/results.md#単位の分岐での観測との差)

## test-audit の作成時の関門

| 対照 | 守る振る舞い | 検出する退行 | 既存の対照では届かなかった範囲 | 差し込み口 |
|---|---|---|---|---|
| 任意停止の使用数 | 発行時の比較用上限まで使った任意の `stopped` だけを一巡の失敗から除き、件数・理由を保持する。 | 任意という分類と使用数の存在だけで上限未満の停止を完了にする。基準の両実入口で再現した。 | 従来の固定例は比較用上限 1 に対し使用数 1 だけを供給した。 | 既存の発行・応答索引・再検査の入口と Lean の `ProofRecheck.run` を使った。 |
| `indexValue` と CheckedIndex 局所束縛 | 元の等号と下限が証明書なしで受理される。 | 連言の一部の既知の前提を使う証明を、射影の結果または局所束縛で失う。 | 従来の正例は証明書を供給していたか、別の取得関数を対象にしていた。 | 既存の `plainEntry` と `localAccepted` を使った。 |
| `andFalse` | 供給のない打切りでは事実なしで検査を続ける。事実が必要なら打切りの上限では拒否され、供給済み証明書の打切りは同じ位置に残る。 | 偽の子の打切りを保留の仮置きを外した後も採る、供給済み証明書の打切りを取り落とす、枝の事実を根拠なしに許す。 | `branchFact` の固定例は `andFalse` の選択を通らない。 | 既存の本体検査と収集を使い、右辺の部分型は固定の証明書で成立させた。 |
| 比較用上限だけが違う応答 | 同じ上限でバッチの回 0 に再利用し、比較用上限のみ異なると回 1 に同じ鍵の新しい照会を発行する。 | バッチが鍵だけで証明書を借りる、または前提が合えば比較用上限の差を無視する。 | 既存の表層の改変例は記録文書の読取りを、バッチの候補例は前提の異なる照会を対象とする。 | 二入口の共通 CLI 指定を展開した後に既存の `checkExchange` を呼び、本番の署名と CLI の引数を保った。 |

試験の削除・期待の緩和は 0 件。製品の Lean 定義の変更は二つの `optionalStop` に限る。

## A-L と関係状態

ビルド・A-L と局所判定の対象は、基準 B_WORK にこの Lean の差分を加えた同じ作業木である。`git diff --binary <B_WORK> -- formal` の SHA-256 は `056e861be482022d95e968d3ed627630db653431cc5a88b416d9bf78ec0770a9`。`git diff --exit-code` で 01-12、主定理と表層の開始、四定理のファイル、`Benitoite.lean`、証明書の鍵と交換の署名に差分がないことを確認した。基準から追加した公理は 0。標準の公理依存は `propext`・`Classical.choice`・`Quot.sound` の範囲にあり、`sorryAx` は 0 件である。

```text
'Benitoite.Release.Refinement.config_preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_steps_preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_initial_typing' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.program_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.main_typed_realized' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.main_start' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.surface_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.linked_main' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_transfer' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_complete_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_resource_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_simulation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_response_exists' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_wellFormed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_basis_exists' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.proofRecheck_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.proofRecheck_completed_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.proofRecheck_response_exists' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Builtins.ExternalAssumptions.checked_typed' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Builtins.ExternalAssumptions.external_adequate' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ExternalModels.ModelCase.composition' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ExternalModels.responses' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ExternalModels.shape_inputs' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ExternalModels.handle_inputs' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Model.scopeConditions' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ModelHttp.scopeConditions' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ModelTargets.scopeConditions' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.analyzeExpr_returned' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.BudgetAnalysis.analyzeBody_returned' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.ReportFlow.analyzeExpr_returned_member' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofAnswerData.decode' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofRecheck.checkTable' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofRecheck.run' depends on axioms: [propext, Classical.choice, Quot.sound]
'SurfaceCheck.Batch.run' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.checkExternals' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.ProofRecheck.0.Benitoite.Exchange.ProofRecheck.optionalStop' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.optionalStop' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.originalAnswers' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.borrowAnswers' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.checkExchange' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.ProofSearchExamples.0.Benitoite.Release.Refinement.Surface.ProofSearchExamples.andFalseDef' does not depend on any axioms
'_private.Benitoite.Exchange.ProofSearchExamples.0.Benitoite.Release.Refinement.Surface.ProofSearchExamples.consumeProof' does not depend on any axioms
'_private.Benitoite.Exchange.ProofSearchExamples.0.Benitoite.Release.Refinement.Surface.ProofSearchExamples.andSubtypeProof' does not depend on any axioms
'_private.Benitoite.Exchange.ProofSearchExamples.0.Benitoite.Release.Refinement.Surface.ProofSearchExamples.andFalseProof' does not depend on any axioms
'_private.Benitoite.Exchange.ProofSearchExamples.0.Benitoite.Release.Refinement.Surface.ProofSearchExamples.andProofs' does not depend on any axioms
'_private.Benitoite.Exchange.ProofSearchExamples.0.Benitoite.Release.Refinement.Surface.ProofSearchExamples.andFalseCheck' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.ProofSearchExamples.0.Benitoite.Release.Refinement.Surface.ProofSearchExamples.andFalseScan' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
619 declarations audited, no unexpected axioms or sorryAx
'_private.tests.CertificateScan.0.limitProbe' does not depend on any axioms
'_private.tests.CertificateScan.0.probePrepared' depends on axioms: [propext, Classical.choice, Quot.sound]
```

### 採取資料の照合値

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| 既定ビルド | 391,417 | `38c15b031547f07d04c59911bd1616a0e6e56555bc6d55ab7b3f1e71e126fb59` |
| A-L | 6,068 | `5fb89571934cc0dc7fc5f35d61608773d69047575a7d2b02b3f4b535a335861b` |
| Lean の C2・C17 | 4,951 | `5aeeedbb0e86e48358daede28e8ab423ab09200bc93d7fdad1a532d17f88d86b` |
| 標準の束と二つの負例 | 693 | `6411a6e5b088cb1f5a02b6367bf336b167bb9c1854c54f1ea6fb961f5876b2ed` |
| C3 と C17 の実入口 | 7,332 | `5d3b0c8a2f80c4e75049a4d8dc761cd7f2089af24d5d214b1751a978e020c78c` |
| 任意の停止の差 | 517 | `0704b7deff3a735ca6713d17adb44f09ec0572ed92cc3f2c73a53336355a901f` |
| 外部の再検査 | 22,903 | `bddcac82c10984b811b9ed3bcc84a7079183ab0b2f97c3a6ee591e66edcedf29` |
| 区間の固定例 | 1,001 | `61552965a78e186090dfa03e2f3db9b0ea351a96e5899538993f5642456f51dc` |
| 比較台本の自己検査 | 5,466 | `85e4a3ddfae4162c8b928511cad4927b1badd41a924e7ba6d01f8acb700cec24` |
| L.14 前の対照 | 1,264 | `9cf7defdbd39f6d413ab16f591e368add4f92a4c42bb93464e1057cd41605eba` |
| L.14 の対照 | 1,273 | `e998571d174de3b72c50644058ae2c0454e47190f34f74075e83ed0ad4a19041` |
| 追加二入力の対照 | 1,380 | `c7047bff8032ccfa14f2790c442cafdb65b44ed9f54aaeae2da8306d9d4111be` |
| 同じ入力での旧読者と現行の観測 | 1,498 | `9a22c7f115b91c166fd4e182e3be5cf02c3b0c09ed104e4ae001a9d568ac93ef` |

大きい生の出力と対照の一時領域は、証拠を上表に写して削除した。

## 申し送り

局所の入力から、新しい P1 候補は観測しなかった。R50.20 には、O121 の六入口・全入力の再検査、O157 の外部両理由 0 と個別の比較の照合、および束縛の型注釈に伴う新しい拒否 0 の確認が残る。R60・R70・K10 へは、同じ関係状態で確定した採否・前提・理由・比較不能の台帳を渡す。

`scripts/check/formal_plan.py::_verify_proof_run` の読み戻しは、発行時の役割と使用数が存在し上限を超えていないことを照合する。上限に達したことの等号は、今回確認した Lean の二入口が検査する。下回る実応答は両入口で失敗となり、同台本は失敗理由のある一巡を拒否する。保存済みの成功報告を読む側で等号まで独立に確かめる場合は、この台本の読み戻しが取りまとめ側の範囲となる。

| 残る手順 | 担当と見込み |
|---|---|
| 既定 Lean ビルド・公理と作業末の work の取り込み候補での照合、群 F のレビューと処置 | 取りまとめ。候補のキャッシュに依存し不明。 |
| 段末レビュー、処置の確認と受け入れ | 取りまとめと設計者。所要は不明。 |
| F-CONN の全再検査・六入口・独立区間、VM・外部と結果の受け入れ | R50.20・取りまとめ。群 E の局所試行と別機配分から改訂する。全体は未確定。 |

[検査の割り当て](../checks.md#4-長い実行の見込みと受け入れ)

## 作業末の work（取りまとめ）

基準は `1a3622656c225127beddd9af36214acb37271208`（群 E の受け入れ）。`CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 1a3622656c225127beddd9af36214acb37271208` は `formal_build` を選び、終了 0（この単位のビルドの後で増分なし）、`selected checks passed`。ログ 420 バイト、SHA-256 `1a39d588561ec31a6d596e6849f2b6b9dff29c78d3dfc46b8756ad03a3ac6701`。台本の読み戻しで使用数と比較用上限の等号を独立に照合する件は、R50.20 へ渡す。

## レビューの処置

対象は前回の実装 `9842f9d97f08c461e5e94c418a33c5c6dd3c01f1` に対する中 1 件と軽 3 件である。改造の開始基準は `1a3622656c225127beddd9af36214acb37271208`。 [独立レビュー](../../reviews/RV-R50-L.12.md)

### 停止時の使用数と文書

Lean の `StepAccounting.stepAction`（60–70 行）と Rust の `StepMeter::work`（`proof/steps.rs` 168–179 行）は、基本操作に 1 手を要求する。Lean の `create` の枝（64–67 行）と Rust の `StepMeter::create`（204–226 行）は、要素の生成と後始末の予約に合わせて 2 手を要求する。したがって、使用数と予約数の和が上限の 1 手前でも、次の生成が拒否される。`with_meter`（146–162 行）は `rollback_all`（280–299 行）を行ってから使用数を取得する。`destroy_reserved`（246–261 行）は予約を 1 減らし使用数を 1 増やすため、停止時に残った予約をすべて処理すると、最終の使用数は停止時の和に等しい。

Rust の応答器は、長さの探索だけで手数不足となった場合は後始末後の `spent.used` を返し、それ以外の探索で手数不足となった場合は `spent.used + outcome.usage.used` を返す（`tests/desugar_export/proof_queries.rs` 505–574 行）。以上から中-1 の指摘を採り、両入口の `optionalStop` で `limit ≤ used + 1 ∧ used ≤ limit` を検査するようにした。上限を超えた応答は `decodeAnswer` が `certified = .error "comparisonStepsExhausted"` として読み、例外から除かれる。

軽-1 は、07-04 を「照会・応答・再検査」「比較用上限による打ち切り」と書き、枝に追加する事実、篩付き `and` の右辺の部分型と偽の子、結果型の合流の候補をその箇所に列挙して処置した。計上の規則は 01-12 の既存の節を参照する。用語集への追加はない。 [07-04](../../../../design/07-quality/07-04-formal-semantics.md) [01-12 の計上規則](../../../../design/01-spec/01-12-core-calculus.md#篩の係数と基本操作の計上)

### 固定例と検査

| 項目 | コマンドと出力 |
|---|---|
| 修正前の再現 | 上限 3 の固定例を先に置いて `L env lean -M 12288 tests/CertificateScan.lean`。旧ビルドで終了 1、`unexpected optional stop disposition with 2 operations`。 |
| 既定ビルド | `L build`、終了 0、23 秒、`Build completed successfully (2753 jobs).`。`sorry` の診断 0。 |
| 未変換入口の固定例 | 再ビルド後に `L env lean -M 12288 tests/CertificateScan.lean`、終了 0。`C17 optional stop at limit 3: use 3 and 2 completed; use 1, 0 and 4 failed`。報告の失敗理由を照合し、実入口の受理が残ることも確かめた。 |
| バッチの実入口 | `python3 -B T/batch-limits.py <repo> T/batch-limits`、終了 0。既存の `optional-branch` の宣言の上限を 3 に置き、初回の照会 12 件の比較用上限を照合した。使用数 3 と 2 は終了 0、`rechecked`。1、0、4 は終了 2、`inputOutcomes` の `preparationFailed` に `original comparisonStepsExhausted`。 |
| `andFalse` の未供給の打ち切り | `L env lean -M 12288 Benitoite/Exchange/ProofSearchExamples.lean`、終了 0。閉じた範囲と開いた範囲の固定例で、保留した事実を仮置きする走査を追加した。鍵 `[0,0,1,0,0,2]`・番号 0 に `andFalse` の保留が 1 件あり、その照会の前提と目標を証明書なしで自動探索すると上限 1 で `unknown (some stepsExhausted)` になる。仮置きしない場合の受理と、供給済みの証明書を打ち切る場合の観測も確かめた。既定ビルドでも同じ固定例を実行した。 |
| 標準の 8 束 | `L env lean -M 12288 --run tests/StandardBundleCertificates.lean check <1〜8> <input> <builtins> <operators>`。各終了 0、計 209 秒。各束の受理は 64、72、68、75、54、70、76、71、全 550/550、`deferred=0 agrees=true`。第 3 束は別本体と位置違いの固定証明書を拒否した。 |
| 公理 | `L env lean -M 12288 <r50-l.12>/Axioms.lean`、終了 0。`619 declarations audited, no unexpected axioms or sorryAx`。今回変更した 3 定義の出力は下記のとおりである。 |
| 走査の写しと差分 | `python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check`、`git diff --check`。生成された走査、Rust 本体、01-12、主な定理と実入口の四定理の言明、交換の署名に差分はない。指定の Rust の差分検索は該当 0 行。 |

```text
'_private.Benitoite.Exchange.ProofRecheck.0.Benitoite.Exchange.ProofRecheck.optionalStop' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.optionalStop' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.ProofSearchExamples.0.Benitoite.Release.Refinement.Surface.ProofSearchExamples.andFalseScan' depends on axioms: [propext, Classical.choice, Quot.sound]
```

| test-audit の対照 | 守る振る舞い | 検出する退行 | 従来の対照の範囲 | 差し込み口 |
|---|---|---|---|---|
| 停止の使用数 3・2・1・0・4 | 上限 3 で使用数 3 と 2 の停止だけを例外にする。 | 正当な上限の 1 手前での停止を拒否する。使用数が少なすぎる応答や上限を超えた応答を許す。 | 旧例は上限 1 の 0 を拒否し、上限の 1 手前で正当に停止する場合との区別ができなかった。 | 既存の未変換の再検査とバッチの実入口で照合した。 |
| 未供給の `andFalse` | 上限 1 で実際に打ち切られた偽の子の候補を、証明書なしで仮置きしない走査が採用しない。 | 打ち切らない別の候補しか通っていないのに、打ち切りを確認した扱いにする。供給された証明書の打ち切りを落とす。 | 旧例は未供給時に観測が空であることを見ており、未供給の探索の停止理由を直接見ていなかった。 | 既存の収集と自動探索の入口を使った。 |

### 照会と証明書の再生が残る入力

採取済みの一入力ずつの交換文書を、今回ビルドした両入口と共有の Rust 応答器に渡した。`python3 -B T/roundtrip.py <repo> <交換の三文書のディレクトリ> T/<試行名>` は `formal_plan._surface_exchange` と `read_surface_exchange` を呼ぶ。Wasm 版は同じコマンドを `L env` で実行した。比較用の倍率は 10、利用者の継承上限は 100,000、子起動の上限は 60 秒である。

| 実入力 | 照会 | 証明／反例／未対応／手数不足 | バッチ一致／回 0 の再利用 |
|---|---:|---:|---:|
| `json-pure-depth-array` | 76 | 30／22／24／0 | 51／30 |
| `json-pure-depth-object` | 76 | 30／22／24／0 | 51／30 |
| `json-pure-same` | 76 | 30／22／24／0 | 51／30 |
| `json-wasm-same` | 80 | 30／22／24／4 | 60／30 |
| `external-deep` | 6 | 6／0／0／0 | 2／6 |
| `list-literal-length` | 6 | 6／0／0／0 | 1／6 |
| `bytes-element-boundaries` | 6 | 6／0／0／0 | 1／6 |
| `same-length-other-list` | 6 | 6／0／0／0 | 1／6 |
| `width-arithmetic` | 11 | 4／7／0／0 | 2／4 |

採取は各入力とも終了 0、子起動は各 4 回とも終了 0、追加照会と不一致は 0。Wasm 版の再検査は `rechecked`。手数不足の 4 行はすべて `branchFact` で、使用数と比較用上限は 1,000,000、理由は `comparisonStepsExhausted` だった。4 行とも未変換入口の履歴と `comparisonLimitExceeded` に残った。今回の JSON 4 入力は R50.17 の採取済み文書である。群 E の候補版を書き出した別の文書では、純粋版 3 件は各 81 照会、Wasm 版は 85 照会、再利用は各 31 件だった。今回の JSON 4 件では、各 30 件の証明書を検査しバッチで再利用した。採用が確定した `used` は 0 件で、採否の帰属は `undetermined` だった。 [群 E の入力ごとの結果](../r50-e.fix/results.md#入力ごとの結果)

`k4`・`g3`・`opaque-wrapper-key` では、前節に記した 264 照会が内部証明に移り、その照会の外部証明書を実入力で再生する範囲は失われた。`same-length-checked-projection` でも群 E の外部照会は 0 件だった。Range と CheckedIndex に固有の照会の復帰は未確認である。

一方、一般のレコード射影は `python3 -B formal/tests/test_record_projection.py B/surfaceCheck <cargo-target>/debug/examples/answer_proof_queries` の固定入力で残る。終了 0。`record-rust-recheck: exit=0 … stage=rechecked` で 6 候補の証明書のうち 1 件を採用し、前提の欄が欠ける対照は `missing-field-recheck: exit=1 … reason=rejectedCertificates` となった。今回の実入力のうち、リストの長さは `listValueLength`、Bytes の長さは `symm` と `substitute` を含む証明書を各 6 件再生した。`same-length-other-list`・`width-arithmetic`・`external-deep` は、線形の結合を含む反証をそれぞれ 6・4・6 件再生した。これら 5 入力は、両入口で各 1 件の採用も確かめた。

### R50.20 への引き渡し

| 項目 | 引き渡しの内容 | 所要の見込み |
|---|---|---|
| 保存済み報告の読み戻し | `scripts/check/formal_plan.py::_verify_proof_run` に、使用数が `limit − 1` 以上かつ `limit` 以下である条件を反映する。現行の読み戻しは観測の分類、使用数の有無、上限以下を照合する。 | 不明 |
| 全比較の採否 | F-CONN の採用版で、未変換入口とバッチ入口の双方に非空の照会を持つ実入力があることを確認する。今回のバッチは回 0 の再利用を確認し、追加発行は 0 件だった。群 E の比較用の固定例で追加発行を照合する。 | F-CONN の所要に含む。 |
| 証明書の再生 | 一般のレコード射影、リストと Bytes の長さ、線形反証の固定対照が全比較で走ることを確かめる。Range と CheckedIndex に固有の外部証明書の再生が必要なら、内部証明だけでは成立せず既存の応答器で証明できる入力を固定する。 | 不明 |

このブランチの `scripts/` の差分は 0。

### 再検査した版と採取資料

`git diff --binary 9842f9d97 -- formal` の SHA-256 は `13959eb0d6c8c5094880e51dd72138dbfd9fec30df290edbeb62a1d2db23629b`。両実行ファイルは 2026-11-24 の同じ既定ビルドで作った。作業末の work、sandbox 外、別機、全件の書き出し、F-CONN は未実施。取りまとめの割り当てである。

| 実行ファイルとビルドの時刻 | バイト数 | SHA-256 |
|---|---:|---|
| `surfaceCheck`、20:40:32 JST | 160,524,288 | `babe91dbe83993e84fa2ea3e9855647333c256e4c1aa547720154212098f5c2a` |
| `surfaceCheckAll`、20:40:35 JST | 160,626,784 | `bf17396933a3da5a122e5ca17060f8b8be11e33f8774386c066a608d2f424290` |
| 共有の `answer_proof_queries` | 7,541,464 | `a644d692976e49c8f330730b2fd966cb01118c8a73ee8a4fe2564b1053497f02` |

| 採取資料 | バイト数 | SHA-256 |
|---|---:|---|
| 修正前の固定例の記録 | 4,973 | `c8b334f41e4d6b812079133c881e7e4099bfa1c71140b6d2f32a8fba7cc7d5f3` |
| 既定のビルド | 391,963 | `3609a8166d94e18f75dc5a110ace3a3e7b698695668a3fcebc67023954dfd7e2` |
| C2・C17 の固定例 | 4,952 | `afa0929c3ada33cbb39061810edcff31f3a6025e62079d1a7a06c8c29eee90ea` |
| A-L | 6,068 | `5fb89571934cc0dc7fc5f35d61608773d69047575a7d2b02b3f4b535a335861b` |
| 標準 8 束 | 565 | `aa1f668af7badf88fc03d87a7eec649c9a23c12a4d0e0353ab6f0d61f2bc8e81` |
| バッチの境界 | 495 | `8a361a90fb3ebff19e25d82b352bf82e132531758a5ce702d7e5520f691ff550` |
| レコード射影 | 909 | `bc95fe10948410ade8669c74bee645bc6847fbabb20a5a17c8514a3aa32280dd` |
| Wasm 版の比較と読み戻し | 980 | `09c1572d54e2962572331e8b95c181b14e7d0fae247005bc43e99e971bde4057` |
| 純粋版の比較（配列） | 922 | `3aca0a8a64dbc361cc5edfb1ad261752ba78e09d4961b78faf0d0178dd81ab54` |
| 純粋版の比較（物体） | 925 | `01f2777eb9644b32a48b60a1dc353532273975608c39cbfb7250b1e13fe56fd7` |
| 純粋版の比較（同値） | 901 | `310f151231b3144d7c23021a132bd4ad5aca9d14fb8c45f62f0ffd38f60009f9` |
| 外部入力の比較 | 760 | `a11410ab0471e7d6ff6ca439d2e0ed6254b660e894539a2f08ef7cd7890b8554` |
| リストリテラルの長さの比較 | 778 | `1b7606338d6941c24d5e653cb76040dfa82cddcc01cca54feb7d37fe7e64e774` |
| Bytes の長さの比較 | 793 | `14df2935ce1e0cbee2416b52ebd8a7068530d1474ffad721b5909a5368578c43` |
| 同じ長さの別リストの比較 | 788 | `cc8e40d713ed024429f25052c43b668630ff049fd43f08ffcff136e66677a3a3` |
| 整数の幅の比較 | 871 | `b7f957eab69b45a242dbaab8a4852127daab2e3f31699b803656c40efc1c5d93` |
| Wasm 版の照会 | 254,451 | `147dcd52b2ef575b4ed00ee805635bc5d925616f8c3f62b7d50c7e1e4458e307` |
| Wasm 版の応答 | 12,255,370 | `b9b7dec2589d48fc9ebdac8af85ccc291b185da198d56e1e296feb8e59e45182` |
| Wasm 版の再検査報告 | 27,026,565 | `eacbde60ff5323d172be5e63a612f6afd77d9cccb28a6b3022a76c499fd4b352` |

再検査の一時資料は照合値を残して削除した。

## レビューの処置の後の work（取りまとめ）

基準は `9842f9d97f08c461e5e94c418a33c5c6dd3c01f1`。`CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 9842f9d97f08c461e5e94c418a33c5c6dd3c01f1` は終了 0、外側の時間 1 秒、`selected checks passed`。ログ 419 バイト、SHA-256 `148fc21f6687d783542a277c041cbfc7d6776df0b570a497d44f62b0fde8710e`。
