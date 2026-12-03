# V10.02 Lean の拒否例（軽-2）と A3 の結果

[audit.md](audit.md) の「Lean の拒否例（軽-2）」と「追加候補 3 件と作成時の関門」の A3 を、Lean の担当が別機で実行した記録である。

## 版と機械

| 項目 | 値 |
|---|---|
| 版 | `e40bf2345dbc14f1b0af6fea004ae85b745cae6d`（`m014/v10`）に、下の二ファイルの未コミットの変更を加えた状態 |
| 機械 | mpgz690edgew（x86_64 Linux）。`<remote>` は同機の作業の根。作業木は `<remote>/v10-lean`（detached）、出力は `<remote>/v10-lean-out` |
| Lean | 4.34.1（`formal/lean-toolchain` の `leanprover/lean4:v4.34.1`） |
| メモリ | 各台本を `systemd-run --user --scope -p MemoryMax=24G -p MemorySwapMax=0` で起動。`lake build` は `lakefile.toml` の `moreLeanArgs` の `-M 12288`、単一ファイルの `lake env lean` にも `-M 12288` を渡した |
| 計測器 | GNU `/usr/bin/time -v`。最大常駐量は KiB（同じ計測器の `Maximum resident set size (kbytes)`）。秒は台本が書いた開始・終了の時刻の差 |
| 変えた源の SHA-256 | `FormatExamples.lean` 886f64f1ea66d13c38747edae1eca14b7a3f9c9b47cd78d56856f2ee2650fab1、`BodyProofStepsExamples.lean` 99aeb8ae993f774782dfe9bd6dd45038564d664b4eece9375b1a16bfbdc5414a（手元と別機で一致） |

`formal/.lake` は前の版のビルドを写し、準備のビルドで最新であることを確かめた。

## 実行と終了

| 実行 | コマンド | 終了 | 秒 | 最大常駐量（KiB） |
|---|---|---|---|---|
| 準備のビルド（変更前） | `cd formal && lake build` | 0 | 1（壁時計 0.45） | 174,168 |
| 軽-2 の観測（変更前） | audit.md の手順で観測用の写し `formal/V1002BodyProofStepsProbe.lean` を作り、`lake env lean -M 12288` で検査。写しは検査後に消した | 0 | 57 | 2,949,352 |
| A3 の単一ファイル（途中） | `cd formal && lake env lean -M 12288 Benitoite/Exchange/FormatExamples.lean` | 0 | 3 | 2,804,340 |
| A3 の終端の印字（途中） | 同ファイルの写しに二例の判定を印字する `#eval` を足し、`lake env lean -M 12288` で検査。写しは消した | 0 | 3（壁時計 3.15） | 2,798,992 |
| A3 の単一ファイル（理由の照合を加えた後） | 上と同じ | 0 | 3 | 2,802,396 |
| 既定ターゲットのビルド（作業末） | `cd formal && lake build` | 0 | 58 | 4,039,768 |
| 公理の監査（作業末） | `cd formal && BENITOITE_TYPE_AUDIT_AXIOMS_ONLY=1 lake env lean -M 12288 tests/refinement_type_audit.lean` | 0 | 31 | 6,718,612 |
| 監査の絞り込み（作業末） | `awk -f scripts/check/formal_axioms.awk <監査のログ>` | 0 | — | — |

作業末のビルドは 2,759 件の仕事で成功し、作り直したのは `Benitoite.Exchange.FormatExamples`（3.4 秒）、`Benitoite.Exchange.BodyProofStepsExamples`（57 秒）、`Benitoite`（0.9 秒）だけであった。ビルド・監査・単一ファイルのログに `sorry` は 0 件である。警告の件数は変更前の準備のビルドと同じ 693 件で、変えた二ファイルの警告は既存の `BodyProofStepsExamples.lean` 554 行（局所変数 `truth` の名前）だけである。監査は `Benitoite axiom scan: 208683 constants; axioms: [propext, Classical.choice, Quot.sound]` を出し、awk は拒否を報告しなかった。

## 軽-2 の観測と処置

`checkBindingUserRelation` の分岐の事実のない戻り値の二例は、上限 100,000 で、検査を通る応答を全て渡しても `CheckAccept.checkProgramAccepted` が次の終端を返した。

| 例 | 終端 |
|---|---|
| 分岐の事実のない戻り値 | `.error (.typing { path := [0, 0, 1], reason := "type or certificate check failed", kind := .rejected })` |
| 同じ戻り値を括弧で包んだもの | 同上（`path := [0, 0, 1]`、同じ理由、`.rejected`） |

`[0, 0, 1]` は `(BodyKey.definition "fn:0").path p.input` と一致した。二例とも打ち切り（`.unknown`）でないので、期待を `proofFailure .rejected path verdict` だけに絞った。正の対照は、同じ戻り値を分岐の事実の下で受理する既存の三例（「分岐の事実に頼る戻り値」とその括弧・if 式の形）であり、同じ実行で受理を印字した。

## A3 で足した例

`FormatExamples.lean` の `ExternalEntryCheck` に一組を足した。

- 共有の準備を一般化した。`input` に本体と核の省略可能な引数（既定は従来の外部呼び出し）を足し、`checked` の本体を `accepted (i : Input)` に移した。`typingRejected` は `Input` と省略可能な理由を受け取り、既存の二例は同じ入力をそのまま渡す形に書き換えた。
- 新しい入力 `matchHandle` は、既存の有効な側表 `rows nestedHeader nestedUses` と見出し `x : 外部型 0 → Integer` を共有し、本体だけを `match x` にする。
- 正例: 腕がワイルドカードだけの入力を `accepted` で受理する（準備の各条件と実入口の受理）。
- 負例: 腕を `Box.Empty` と `Box.Full(_, _)`（内部 data の構成子を尽くす）に変えた入力が、準備を通った後に型検査の `.rejected` で、理由 `"pattern alternatives disagree"` として断られることを確かめる。観測した位置は最初の腕の `[0, 0, 1, 0, 1]` である。理由は `CheckInfer.inferArmsFuel` が最初の選択肢のパターンを照合対象の型に型付けできない場合に返すものである。位置は例に固定していない。

未知 ID・JSON の形の誤り・対象外・unknown はこの拒否の代用にしていない（準備の失敗は `typingRejected` が偽を返し、unknown は kind で除く）。Lean の規則・定理・読者の API は足していない。

## 作成時の関門の答え（A3）

1. **契約**: 交換で読んだ外部型の値は不透明であり、実入口（`prepare` と `CheckAccept.checkProgramAccepted`）は内部 data の構成子のパターンをその値に適用する本体を型検査で拒否する。同じ入力でワイルドカードの腕は受理する。
2. **退行**: 交換から型検査へ渡す途中で外部型を内部 data として扱う変更、または実入口がパターンの型付けを省く変更があれば、負例が受理されて失敗する。外部型の扱いが壊れて照合自体を拒むようになれば、正例が失敗する。
3. **既存の検査で足りない理由**: 既存の `ExternalEntryCheck` の負例は、未知の関数 ID（99）と、宣言と異なる型 ID の引数の型付けであり、どちらもパターンを使わない。準備の負例は側表の形成の誤りを見る。ExternalLeafSelection の負の言明は規則を守るが実読者を呼ばない。CLI の同じ形は Rust が E0401 で止め、読者に渡らない。同じ側表で本体の位置だけを変える実例は `formal/` に見つからなかった。似た準備は新しい補助を作らず、既存の `input`・`checked`・`typingRejected` を一般化して共有した。
4. **差し込み口**: 本番のコードの公開範囲・フラグ・ラッパーは要らない。変えたのは同じファイルの `private` の例の補助だけである。

## 停止の条件

いずれにも当たらなかった。言明・公理・核と表層の型付け規則・上限 100,000 は変えていない。軽-2 の二例は打ち切りでなく拒否であり、A3 の負例は今の Lean で拒否される。

## 別機に残したもの

作業木 `<remote>/v10-lean` は変更した二ファイルを未コミットのまま保つ。出力 `<remote>/v10-lean-out` に各実行のログ・終了・`time -v` の記録・開始と終了の時刻、版（`head.txt`）、差分の一覧（`status.txt`）、源の SHA-256（`sources.sha256`）を置いた。起動した台本は `<remote>/v10-lean-step1.sh`（準備のビルドと軽-2 の観測）、`<remote>/v10-lean-step2.sh`（A3 の単一ファイルと終端の印字）、`<remote>/v10-lean-step3.sh`（作業末）である。どれも消していない。
