# R50-L.06an の再開結果

基準 B_WORK は `1d2876daeed73a4d0b19918bd5c441f5a7870095`、ブランチは `m014/r50-l.06an` である。基準の変更には R50-L.06ac の構成版の主定理と規範の写しが入っている。R50-L.06an の実装の差分と結果の記録は基準にない。変更は本記録である。

## 実装を止めた理由

義務18は、実入口と完成表の `Builtins.TypingFieldsEq` を操作所属の列まで要求する。再設計は実入口に処理系の全件カタログの所属を使い、完成表は合成側と仮定側を併合するよう定めている。基準では、処理系に登録のない旧模型の `print` と `exit` がこの併合で残る。[義務18](../obligations.md)・[再設計の完成表への射影](../r50-l.06/redesign.md#完成表への射影)・[旧鍵と処理系登録の採取](../r50.08/results.md)

| 効果 | corpus 19 のカタログの所属 | 合成側の所属 |
|---|---|---|
| `Console.Write` | `Console.write`、`Console.writeLine`、`Console.writeError`、`Console.writeErrorLine` | `print` |
| `Process.Exit` | `Process.exit` | `exit` |

`StandardModel.effects` は `Primitive.all` の署名から所属を集める。 `StandardModel.completeBase` は合成側に所属があれば仮定側を末尾に加えるので、仮定側の署名を選んでも `print` と `exit` を取り除けない。 `StandardModel.complete_agree` の欄 `effects` も、合成側の所属が完成表で保存されることを要求する。このため、カタログに載っている操作だけを読む検査器と、現在の完成表とでは、少なくとも七射影の `effects` が一致しない。[カタログ](../../../../../formal/Benitoite/Exchange/standard/catalog.json)・[合成側の所属](../../../../../formal/Benitoite/Release/Refinement/StandardModelResponse.lean#L18)・[完成表](../../../../../formal/Benitoite/Release/Refinement/StandardModelCompletion.lean#L353)

旧鍵を実入口の所属にも足すと、カタログの全操作の節が揃っていても旧鍵の節が欠ける。準備の `checkedClosure` は所属を照合し、ハンドラの規則 `handled` は所属を読んで効果の差し引きを決める。以前の対照でも、同じ Console の節に対して表の `print` の有無が空効果の受理を変えた。合成側を指定する `L.composed` の変更だけでは、`T.base.effects` の所属が残るうえ、`NameLists.WF.composedAll` が旧鍵を含むすべての合成済み署名を要求する。どの合成表を実入口と主定理の基準にするかの判断を要するため、実装を保留した。[準備](../../../../../formal/Benitoite/Exchange/CheckInput.lean#L570)・[効果の差し引き](../../../../../formal/Benitoite/Release/Refinement/HandlerContracts.lean#L112)・[既存の対照](../r50-l.06/results.md)

署名の定義域にも対応が要る。現行カタログの `List.getFront` と `Map.replaceValues` は、正規名のままでは完成表の合成側にも仮定側にもない。現在の `checkRegistration` は、この二行を全件の照合まで進めると `unknown builtin` で断る。 `%List.getFront` と `%Map.replaceValues` は合成側にある。 `List.getFront` と `%List.getFront` は処理系では別の登録である。別々の鍵を保持しつつ同じ本体を使う対応を明示する必要がある。[照合](../../../../../formal/Benitoite/Exchange/CompletionAgreement.lean#L23)・[合成側の鍵](../../../../../formal/Benitoite/Release/Refinement/StandardModelSignatures.lean)・[仮定側の鍵](../../../../../formal/Benitoite/Release/Refinement/StandardModelNameLists.lean)・[登録の採取](../r50.08/results.md)

## 完了条件

| 条件 | 結果 |
|---|---|
| 受理した同じ `P` と全件の静的な表 | 未完了。 `prepareCanonical_data`・`prepareCanonical_wellFormed`・`checkCanonical_realizes`・`checkCanonical_support` は基準にある。組込み表は入力別のままであり、既存の完成表との七射影の等式は所属の差で成り立たない |
| `checkCanonical_complete_sound`・`checkCanonical_resource_sound` | 未実装。 `CompletionAgreement.static_premises` が要求する七射影の等式を、全件表の準備から供給する段階で止まった。 `CarrierTable` と `AdmitsSound` の置き換えも未実施 |
| `SurfaceLibrary` の系と 07-04 | 未実施。基準の `StandardModel.included_guarantees` は構成版であり、`SurfaceLibrary` の系は旧の束を返す |
| 篩の模倣の実入口 | 未実装。L.06v2 の `Setting.replyForward` と `Setting.replyBackward` は、`active_resource_free` で明示 close と `requestOf` の四規則を排除する。資源関連16名を持つ全件表への適用には四規則の両向きの対応が要る |
| 標準本体の束と R50-L.07 の署名 | 未実施。基準の既定 import にある束は `StandardBodyBundles.Bundle1` である。R50-L.07 へ確定した二定理の署名は渡せない |

## 検査

以下の `L` は `<repo>/formal` から共有ロックを指定して `lake-locked.sh codex-r50` を呼ぶことを表す。既定ビルドのメモリ上限は `lakefile.toml` の `-M 12288` である。

| 検査 | 結果 |
|---|---|
| `L build` | 共有ロック待ちが20分に達したため、起動した待機プロセスを終了した。外側の終了コード124、ログ0行。Lean は起動せず、`formal/.lake` は作成されなかった |
| `L env lean -M 12288 <tmp>/ProbeFullCatalog.lean` | 未実施。基準の既定ビルドが開始できなかった |
| A-L の `#print axioms` と `sorry` の検査 | 未実施。Lean の宣言の追加は0件である |
| カタログと Lean の宣言の照合 | カタログは組込み590鍵、Lean の合成側は459鍵。上記の二つの効果の所属と二つの署名鍵の差を確認した |
| `cargo run --locked -q -p benitoite -- check <tmp>/catalog-handlers.bnt` | 終了0、出力なし。両効果に宣言された操作の節をすべて書くと、`uses` なしで受理された |
| 同じコマンドで `missing-console-clause.bnt` | 終了2、``error[E0501]: this function performs `Console.Write` but does not declare it``（6行5列） |
| 同じコマンドで `unhandled-process-exit.bnt` | 終了2、``error[E0501]: this function performs `Process.Exit` but does not declare it``（17行10列） |
| `git diff --check 1d2876daeed73a4d0b19918bd5c441f5a7870095` | 終了0、出力なし。未追跡の本記録は `git diff --no-index --check /dev/null <本記録>` で警告0行。相対リンク13件の行き先も確認した |

Rust の追加行の検査は該当0行であった。

```sh
git diff 1d2876daeed73a4d0b19918bd5c441f5a7870095 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

Rust の clippy と統合テスト、work、全比較、独立レビュー、最大常駐量の採取は未実施である。

### Rust の対照入力

Cargo は共有の `CARGO_TARGET_DIR` と `CARGO_NET_OFFLINE=true` を指定して実行した。正例 `catalog-handlers.bnt` の入力は次のとおりである。

```bnt
import Benitoite.Unofficial.IO.Console
import Benitoite.Unofficial.IO.Process

function console() -> Unit
  return handle
    Console.writeLine("held")
  with
    case Console.write(_) -> resume(())
    case Console.writeLine(_) -> resume(())
    case Console.writeError(_) -> resume(())
    case Console.writeErrorLine(_) -> resume(())
  end handle
end function

function main() -> Unit
  console()
  return handle
    Process.exit(7)
  with
    case Process.exit(_) -> ()
  end handle
end function
```

Console の負例は `case Console.writeErrorLine` の行を削った入力である。Process の負例は `main` の `return handle` から `end handle` までを `return Process.exit(7)` に置き換えた入力である。

## 一時検査の作成時の関門

| 問い | Lean の所属の照合 | Rust のハンドラの対照 |
|---|---|---|
| 守る契約 | 操作所属の全域の等式を証明する前に、カタログと完成表が同じ所属を与えるかを確かめる | 宣言された全操作の節が揃うと効果を差し引ける |
| 捕まえる差 | 完成表に残る旧模型専用の操作をカタログ由来の操作として誤って数える | 不足した節のある入力を空効果で受理するか、全節のある入力に効果を残す |
| 既存の検査との違い | 再設計以前の対照は入力別の交換表を変えて受理の差を示した。今回の対照は埋め込みカタログそのものを読む | 完成表で余分な所属が見つかった二つのラベルについて、処理系の受理と拒否を比較の基準にする |
| 差し込み口 | 不要。公開のカタログ読者、`StandardModel.effects` と `StandardModel.complete_agree` を使う | 不要。公開の `check` を呼ぶ |

## 申し送り

カタログの操作所属を維持するなら、実入口の完成表を支える合成表から旧模型専用の二行を外し、合成済みの行・効果の全件性と `RowEnv` の供給をその領域で証明する必要がある。旧模型の定理をどの表で維持するかを合わせて決める。全件の効果一覧を同じ順序で比較し、`State` の `some []` と発行の行も照合する。

篩の模倣では `NamedCompletedResponseContract` の `io_names` を既存の拡張側に置く案を保留中の作業案とする。主定理の応答契約にこの欄を移すと、篩の模倣を使わない呼出しにも前提が加わる。構成版の実入口へ接続するには、元の表の `PureResourceFree`、`completion_stateful_core`、始点の `ResourceWF` に加え、明示 close と要求取得の四規則の対応が要る。

| 残る手順 | 見込み |
|---|---|
| 実入口で用いる合成表の範囲を決め、旧模型専用の二行とカタログの鍵に対する方針を確定する | 不明 |
| 同じ全件表で静的前提を証明し、構成版の二定理と篩の模倣を接続する | 不明。合成表の範囲と既存の行の証明への影響が確定してから見積もる |
| 共有ロック経由の既定ビルド、同じ標準表での正負例、公理と `sorry` の検査を実施する | 不明。今回の待機中にビルド時間は計測できなかった |
| 取りまとめの独立レビューと受け入れを経て R50-L.07 へ署名を渡す | 不明 |

## 続き

基準 B_WORK は `8d7460809e2e57ba94d1b81c9fd19b0459282fd7`、ブランチは `m014/r50-l.06an` である。上の節は前回の結果を記録している。

### 操作の所属と表層の系

実入口向けの合成表の台帳から `print` と `exit` を外した。完成表は `Console.Write` の四操作と `Process.Exit` の一操作を仮定側の署名から集める。両ラベルの範囲の種類は合成表の `none` を使う。旧模型の `Release.Refinement.ModelTargets.builtins` は元の所属を持つ。旧模型の例はこの表を使い、`nonresource_guarantees` の言明は従前のままである。[完成表](../../../../../formal/Benitoite/Release/Refinement/StandardModelCompletion.lean)・[旧模型](../../../../../formal/Benitoite/Release/Refinement/ModelTargets.lean)

`Exchange.CompletionAgreement.checkEffect` は、ハンドラが読む操作と発行の所属を埋め込んだカタログの行と照合する。`Exchange.CheckInput` の対照では、不完全な所属を準備が拒否することと、全件の所属があっても節を一つしか書かない場合に空効果の宣言を拒否することを、全節を揃えた受理と比べる。七射影の全域の等式には所属の列順も必要である。`File.Read`、`File.Write`、`Process.Environment`、`Http.Connect` では、カタログの列順と合成側を先に並べる完成表の列順が異なる。全件表を作る際には検査器と完成表が同じ列を引くようにする必要がある。[照合](../../../../../formal/Benitoite/Exchange/CompletionAgreement.lean)・[対照](../../../../../formal/Benitoite/Exchange/CheckInput.lean)・[カタログ](../../../../../formal/Benitoite/Exchange/standard/catalog.json)

`SurfaceLibrary.surface_guarantees`、`MainGuarantees`、`linked_main`、`checkProgramAccepted_guarantees`、`checkProgramAccepted_main` を構成の系へ切り替えた。`CompletedResponseContract` と IO・状態・資源の名前の一覧の等式を前提に、同じ結合したプログラムの保証を求める。旧例が適用する系は `legacy_` の名前の下に残した。01-12 と 07-04 はこの対応を記す。[表層の系](../../../../../formal/Benitoite/Release/Refinement/SurfaceLibrary.lean)・[01-12](../../../../design/01-spec/01-12-core-calculus.md)・[07-04](../../../../design/07-quality/07-04-formal-semantics.md)

### 全件表と篩の模倣

カタログの590鍵に対して合成側は457鍵である。前回に挙げた `List.getFront` と `Map.replaceValues` の二鍵は、引き続き通常・資源・対象外のどの区分にもない。合成側には、採取にない精密演算子の内部名18鍵と `%Map.replaceValues` もある。全件の一致には、これらの内部名の定義域とカタログの正規鍵との扱いを定める必要がある。

`Refinement.check` の合成署名の型引数の許容は、二番目の型が一番目の型に篩を付けた正規形であることを要求する。一番目を `Integer`、二番目を `Integer{v | v = v}` とすると許容される。順を逆にすると拒否される。両方とも型引数の骨格は `[Integer, Integer]` である。この行を持つ表には `PredicateProjection.Table.CarrierTable` を適用できない。交換表の `admitsB` に基づく判定と `AdmitsSound` の証明をそのまま使うこともできない。値の改名と置換の四条件は `Primitive.admits_rename_with`・`Primitive.admits_values_with` などの行別の根拠から得られる。これとは別に、検査器には篩の正規形を比較する判定とその健全性の証明が要る。[合成署名](../../../../../formal/Benitoite/Release/Refinement/RefinementCheck.lean)・[許容](../../../../../formal/Benitoite/Release/Refinement/PublicNames.lean)・[骨格の条件](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateProjectionValues.lean)・[行別の根拠](../../../../../formal/Benitoite/Release/Refinement/StandardModelSubstitution.lean)

同じ事象列を求める篩の模倣の言明は、閉包を IO に渡す場合に全件表へ広げられない。抽出された `Random.shuffle` は任意の要素型のリストを受け取る。次の入力は処理系の `check` が受理する。

```bnt
import Benitoite.Unofficial.IO.Random
function main() -> Unit uses Random.Generate
  bind callbacks <- [lambda(x: Float) -> Boolean
    return Float.isFinite(x: x)
  end lambda]
  bind _ <- Random.shuffle(xs: callbacks)
  return ()
end function
```

篩の解決は閉包の本体の `Float.isFinite` を内部の述語行への呼出しに変える。核の `closeVal` は閉包の本体を保持する。`ConfigStep.E_IO` と `E_IOErr` は、IO の事象に閉包を含む引数列全体を記録する。両実行で応答を同じに選んでも、引数が異なるため事象は等しくならない。さらに、単一要素の shuffle の正常応答は引数の閉包を含み得るため、`NamedCompletedResponseContract.io_names` の「組込み名を含まない」は処理系のこの応答を覆わない。この欄は `CompletedResponseContract` へ移していない。構成版を全件表に適用するには、閉包を含む事象と応答を既存の値の対応で扱える言明を定める必要がある。前回に確認した明示 close と要求取得の四規則の対応も要る。[篩の名前解決](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateCalls.lean)・[閉包](../../../../../formal/Benitoite/Release/Refinement/Capture.lean)・[構成の規則](../../../../../formal/Benitoite/Release/Refinement/Semantics.lean)・[構成版の観測と応答の条件](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationConfigReplies.lean)

### 完了条件と検査

| 条件 | 結果 |
|---|---|
| 完成表の Console と Process の操作所属 | 合成側の旧二行を外し、仮定側のカタログ行から所属を集める形にした |
| 同じ全件表での実入口の正例と負例 | 全件表への実入口の切り替えは未完了。交換の Console の局所対照、同じ完成表上での両ラベルの差し引き、旧模型の所属は検査に成功した |
| `checkCanonical_complete_sound` と `checkCanonical_resource_sound` | 未実装。全件表の形成、`AdmitsSound` と値の四条件の供給、`base.B.TypingFieldsEq (staticBuiltins S [] T)` の導出が残る。二定理の署名は L.07 へ渡せない |
| 表層の系と設計書 | 構成の束へ切り替えた。同じ表層の受理を構成版と旧版に適用する例を置いた。応答と名前の一覧の等式を交換の実入口から供給する接続は未実装 |
| 篩の模倣の実入口 | 未実装。閉包の本体を記録する事象でも同じ列を要求する言明は、上の入力に適用できない |

| 検査 | 結果 |
|---|---|
| 初回の `L build` | ロック取得後の実行が20分に達したため終了124。最終の完了行は `[2139/2627] Built Benitoite.Release.Refinement.StandardModelProgram:c.o`。停止まで `error:` と `sorry` の警告は0件 |
| 変更箇所と旧模型の例を指定した増分 `L build` | 終了0。待機910秒、実行308秒。`Build completed successfully (1179 jobs).`。交換の Console の三条件、既存の `FormatExamples`、構成版および旧版の表層の例、旧模型の `SurfaceTargetReachExamples` を検査した。 `sorry` の警告は0件 |
| 既定の `L build` の再実行 | 終了0。待機2047秒、実行772秒。`Build completed successfully (2627 jobs).`。標準本体の束1を含む。 `sorry` の警告は0件 |
| `L env lean -M 12288 <tmp>/CheckR50L06an.lean` | 終了0、実行22秒。公理監査は19件。合成署名の許容、同じ完成表での差し引き、旧模型の所属、閉包を含む IO 事象の差を確認した |
| `L env lean -M 12288 <tmp>/ProbeShuffleObservation.lean` | 終了0。収集した内部鍵は `["%Predicate.0"]`、解決後の閉包が参照する鍵は `some "%Predicate.0"`。応答の値にかかわらず二つの事象が異なることを証明した |
| `CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=<共有領域> cargo run --locked -q -p benitoite -- check <tmp>/catalog-handlers.bnt` | 終了0、出力なし。Console の四節と Process の一節を揃えた |
| 同じコマンドで `missing-console-clause.bnt` | 終了2、`E0501`。6行5列で `Console.Write` が残った |
| 同じコマンドで `unhandled-process-exit.bnt` | 終了2、`E0501`。17行10列で `Process.Exit` が残った |
| 同じコマンドで `shuffle-predicate.bnt` | 終了0、出力なし |
| `git diff --check 8d7460809e2e57ba94d1b81c9fd19b0459282fd7` | 終了0、出力なし。続きの相対リンク16件と、01-12 の `text` コード例26件が基準と一致することも確認した |

増分ビルドの対象は次のとおりである。

```sh
L build Benitoite.Exchange.CheckInput Benitoite.Exchange.FormatExamples \
  Benitoite.Release.Refinement.SurfaceCheckedMainExamples \
  Benitoite.Release.Refinement.Surface.PredicateMainExamples \
  Benitoite.Release.Refinement.Surface.PredicateProgramObservations \
  Benitoite.Release.Refinement.SurfaceTargetReachExamples \
  Benitoite.Release.Refinement.Surface.PredicateSimulationConfigReplies
```

Rust の追加行の検査は該当0行である。

```sh
git diff 8d7460809e2e57ba94d1b81c9fd19b0459282fd7 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### 続きの A-L

完成表の対照には、カタログに記録された Console の四操作と Process の一操作の署名を仮定側に置いた。両ラベルの所属の列を確認した上で、同じ完成表の `handled` で Console の四節、Console の三節、Process の一節を調べた。差し引きの判定は順に `true`、`false`、`true` であった。旧模型の所属は `["print"]` と `["exit"]` であった。

篩の対照の初回は `closeVal` に対する実行時評価が非計算的な定義のため失敗した。再試行では名前解決後の閉包を一度に簡約できなかった。最後は名前解決が内部行を選ぶ等式と、閉包形成後に参照する名前の等式を別々に証明した。最終の公理出力は次のとおりである。

```text
'Benitoite.Exchange.CompletionAgreement.checkEffect' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_realized' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.nameLists_wf' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.surface_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.MainGuarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.linked_main' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.checkProgramAccepted_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.checkProgramAccepted_main' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.legacy_surface_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateProgramSemantics.observations_preserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckedMainExamples.main_config_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckedMainExamples.main_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.nonresource_guarantees' depends on axioms: [propext, Classical.choice, Quot.sound]
'CompletedHandlerProbe.completed_members_and_handlers' depends on axioms: [propext, Classical.choice, Quot.sound]
'CompletedHandlerProbe.legacy_members' depends on axioms: [propext, Classical.choice, Quot.sound]
'CheckAdmissionProbe.not_carrier' depends on axioms: [propext, Classical.choice, Quot.sound]
'CheckAdmissionProbe.complete_not_carrier' depends on axioms: [propext, Classical.choice, Quot.sound]
'ShuffleProbe.different_payloads' depends on axioms: [propext, Classical.choice, Quot.sound]
'ShuffleProbe.different_io_events' depends on axioms: [propext, Classical.choice, Quot.sound]
```

### 続きの対照の作成時の関門

| 問い | 操作所属とハンドラ | 篩を含む閉包と IO | 型引数の許容 |
|---|---|---|---|
| 守る契約 | 操作を全件処理したラベルを差し引く | 事象が記録する引数を、実際の脱糖と閉包の形成に従って比べる | 合成署名の型引数の許容と検査器の判定を一致させる |
| 捕まえる差 | 旧模型の操作の混入、所属の欠落、節の不足 | 元の閉包と解決後の閉包で、同じ IO 引数を得るという仮定 | 同じ骨格の二列で許容が異なる行を、骨格だけで判定する |
| 既存の検査との違い | 所属の不足・節の不足・全件処理の三条件を区別し、完成表でも両ラベルを確かめる | 単純な値を引数に取る固定の IO 行から、閉包を含むリストを取るカタログの行に広げる | 同じ型引数の骨格を持つ正負の対照である |
| 差し込み口 | 不要。準備、完成表、`handled` を使う | 不要。処理系の `check` と Lean の名前解決・脱糖・閉包の形成を使う | 不要。合成署名と `CarrierTable` を使う |

表層の構成の対照 `CheckedMainExamples.main_config_guarantees` は、標準関数を呼ぶ main の受理を、同じ完成表の構成の保証へ結ぶ契約を確かめる。旧例にある受理の証拠を再利用し、応答契約から構成の開始・効果・対象の結論までつながることを確かめる。公開の `checkProgramAccepted_main` を使うため、差し込み口は不要である。

### 編集の範囲の追加

- `StandardModel{Signatures,PrimitiveLookup,Completion,Core,CoreRows,IOInputs,IORows,Scoped}` と `RangeStandard{PureRows,IORows}` は旧二行を合成表から外し、台帳を読む場合分けと件数を整えた。
- `SurfaceStandardSupport`、`Surface/PredicateStandardSupport{,4}`、`Surface/PredicateSimulation{FixedProviders,ResponseInputs}` では同じ台帳の支持と応答の証明から旧二行の分岐を外した。
- `SurfaceLibrary`、`SurfaceMainExamples`、`SurfaceCheckedMainExamples`、`Surface/PredicateMainExamples`、`Surface/PredicateProgramObservations` は構成の系の追加と、旧例が使う系の参照の更新を含む。表層の構成の系を交換の実入口につなぐ際は `SurfaceLibrary` の応答と名前の一覧の前提を供給する。
- 07-04 と対応する 01-12 には系と合成表の件数を反映した。処理系のファイルは変更していない。

### 続きの申し送り

初回のビルドを止めた際、共有ロックに終了した自分のラッパーの記録が残った。ラッパーの古い記録の検出条件は `pipefail` の下で `kill -0` の失敗を返し、sandbox では `ps` の照会も拒否された。記録の PID が存在せず、所有者のファイルが初回の記録と一致することを確かめ、そのロックを解放した。増分ビルドも指定のラッパーを通す。

基準の既定 import に入っている標準本体の束は `StandardBodyBundles.Bundle1` である。束2以降の受け入れは取り込み後に行う。Rust の clippy と統合テスト、work、全比較、独立レビューは未実施である。Rust ソースの差分は0件である。

| 残る手順 | 見込み |
|---|---|
| 全件表の正規鍵と内部鍵、篩付きの許容の決定手続き、七射影の全域の一致を実入口の準備に結ぶ | 不明 |
| 受理と静的な前提から二定理を同じ `P`・`B` に適用し、L.07 へ署名を渡す | 不明 |
| 全件表での篩の模倣が要求する事象と応答の言明を決め、資源の四規則を両方向に結ぶ | 不明 |
| 残りの標準本体の束を含めた全件検査と取りまとめの独立レビュー・受け入れ | 不明 |

## 続き（二回目）

基準 B_WORK は `16c069abc2ae79a15cc8104dd5b715ced56fc906`、ブランチは `m014/r50-l.06an` である。事象列の対応、応答の名前の条件、`Refinement.check` の型引数の判定を実装した。標準本体の束1を含む既定ビルドを確認した。

### 事象の対応と従来の保証

`PredicateSimulation.EventsRel` は二つの列を先頭から一件ずつ対応させる。`ConfigTrace.ReplyForward.related` と `ReplyProgress.related` は、従来の同じ事象列を返す段から新しい対応を得る。`InvariantRel.config_related_observations` は、この対応を応答段に両方向で与えたとき、終端観測付きの有限実行を両方向に移す。[事象の対応](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationEvents.lean)・[構成の模倣](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationConfig.lean)

| 従来の保証 | 新しい言明の該当箇所 |
|---|---|
| 事象の件数と順序が同じ | `EventsRel.nil` と `EventsRel.cons` は、空列と一件ずつの対応を与える |
| IO の呼出し名が同じ | `EventRel.io` は両辺で同じ名前を取る |
| IO の一階の引数が同じ | `Values.eq_of_closureFree` を適用する。対応する閉包では本体と捕捉値の対応を使う |
| IO の一階の正常応答が同じ | `OutcomeRel.eq_of_closureFree` を適用する。正常応答の閉包にも本体と捕捉値の対応を使う |
| IO の失敗理由が同じ | `OutcomeRel.error` は両辺で同じ理由を取る |
| IO の終了コードが同じ | `OutcomeRel.exit` は両辺で同じコードを取る |
| IO の対象が同じ | `EventRel.io` は両辺で同じ対象列を取る。`EventsRel.targets` は実行全体の対象列の等号を与える |
| 解放と起点の発行が同じ | `EventRel.release` と `EventRel.pathBases` は両辺で同じ事象を取る |
| 閉包を含まない実行では、事象列全体が同じ | `EventsRel.eq_of_closureFree` と `eq_of_closureFree_right` を適用する。値の入れ子も検査する |
| 終端の正常値、失敗理由の列、終了コードと付随する失敗理由の列が同じ観測になる | `InvariantRel.config_related_observations` は両方向の応答段の対応から同じ `TerminalObservation` を得る。正常値の観測には従来の値の対応を使う |
| 終端の資源表が同じ | 同じ有限実行の定理が、両側で同じ資源表を返す |
| 全事象の効果の被覆を保つ | `EventsRel.covered` は両表で事象ごとの被覆が一致するとき、全事象の被覆を両方向に移す |
| 非停止と、有限の先頭部分からの非停止を両方向に保つ | `ConfigTrace.related_divergence` と `related_diverging_prefixes` を適用する。応答段の対応先に少なくとも一段を要する |

`NamedCompletedResponseContract.io_names` は、引数に含まれない組込み名を正常応答でも避ける欄にした。引数の閉包をそのまま返す応答を扱える。`of_namesFree` は従来の `valueNames v = []` からこの欄を導く。欄は `NamedCompletedResponseContract` に置き、`CompletedResponseContract` の欄は従前どおりである。01-12 と 07-04 に、構成の言明とその前提を反映した。[応答の名前の条件](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationConfigReplies.lean)・[01-12](../../../../design/01-spec/01-12-core-calculus.md#篩を含むコア計算の形式化)・[07-04](../../../../design/07-quality/07-04-formal-semantics.md#篩を含む形式化の範囲)

### 実入口への適用を止めた理由

`NamedCompletedResponseContract` を満たす任意の応答に対し、`Random.shuffle` に限って検査に用いた関係へ差し替える。元の応答が取り得た対象列と資源表は引き継ぎ、結果を失敗に置き換える。`before` は `Float.isFinite` を含む閉包のリスト、`after` は解決後の `%Predicate.0` を含む閉包のリストである。両リストは `Values` で対応する。[Lean の検査入力](#lean-の検査入力)

`contract_preserved` は、差し替えが応答の存在・適格性・対象列・資源表・名前の不在を保つことを示す。以前の `valueNames v = []` も `old_names_preserved` で保存した。一方、二つの引数を受けた失敗の理由はそれぞれ `"before"` と `"after"` である。`contract_allows_unmatched_reply` は、型の付く呼出しと整形式な資源表で一方の応答が存在し、他方に対応する応答事象が存在しないことを示す。この反例は Lean の応答契約に対するものである。同じ入力を正常に返す事象の対応は `shuffle_echo_events_related`、処理系によるプログラムの受理は下の `check` で確認した。

同じ完成表と同じ応答を両側に渡しても、各呼出しについての契約から両方向の応答段の対応は導けない。失敗理由の等号を保って実入口に接続するには、既存の信頼条件から独立した両側の性質が要る。仮定を強めずに接続するには、実際の応答の意味論からその性質を証明する必要がある。全件表での明示 close と要求取得の四規則の対応も残る。[完成表の応答契約](../../../../../formal/Benitoite/Release/Refinement/StandardModelCompletion.lean)・[呼出しごとの契約](../../../../../formal/Benitoite/Release/Refinement/BuiltinResponse.lean)

### 完了条件

| 条件 | 結果 |
|---|---|
| `Refinement.check` の許容の有限判定 | `refinementAdmits` を実装した。目標型の連言から基の型に追加された末尾を取り出し、付け直した型と目標型の正規形を比較する。有限支持の下で `PublicNames.checkAdmits` と同値であることを証明した。正規名の検査には交換署名の制約とともに適用した |
| カタログ全件から検査器の表を形成 | 未完了。`checkCanonical` は入力ごとの表を使う。`List.getFront` と `%List.getFront` は別々の鍵を保持する必要があり、`Map.replaceValues` と `%Map.replaceValues` はカタログと合成側の間で対応を付ける必要がある。採取外の精密演算子の内部鍵18件の定義域も残る |
| 静的な七射影の一致を準備の成功から供給 | 未実施。`sig` に合成側の `Primitive.signatureWith T.sat` と仮定側の `S.sig` を使い、行ごとの許容・値の改名と置換を接続する必要がある。`sat`、`admitsR`、`isResource`、`valKind`、`valContent`、`effects` を含む全域等式は未証明 |
| `checkCanonical_complete_sound` と `checkCanonical_resource_sound` を同じ `P`・`B` に適用 | 未実施。準備から七射影を供給する接続が残る。L.07 へ渡す二定理の署名は未確定 |
| 表層の構成版と篩の模倣の実入口 | 表層の構成版は基準から既定ビルドで確認した。対応する事象列を使う構成の模倣を証明した。表層に渡す応答と名前の一覧の等式、両方向の応答段の対応を実入口から供給する接続は未実施 |

### 検査

`L` は前節と同じ共有ロックを通す。作業開始前の `df -h /` の空きは51 GiBで、ロックの待機時間は20分の実行制限から除外した。

| 検査 | 結果 |
|---|---|
| `L build Benitoite.Release.Refinement.Surface.PredicateSimulationConfigReplies Benitoite.Exchange.CheckInput` | 終了0。 `Build completed successfully (1147 jobs).` |
| `L build` | 終了0。 `Build completed successfully (2628 jobs).`。待機15秒、実行4秒。`sorry` の警告0件。リンカーは `-L/usr/local/lib` が存在しないと警告した |
| `L env lean -M 12288 <tmp>/SecondChecks.lean` | 終了0。事象の正例と応答契約の負例を証明した。許容の正例3件と負例2件を `#guard` で検査した |
| `CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=<共有領域> cargo run --locked -q -p benitoite -- check <tmp>/shuffle-predicate.bnt` | 終了0、出力なし。前節に載せた閉包付きのプログラムを使用した |
| `git diff --check 16c069abc2ae79a15cc8104dd5b715ced56fc906` | 終了0、出力なし。今回の相対リンク8件と節へのリンクを確認し、01-12 の `text` コード例26件は基準と一致した |
| Rust ソース、取りまとめの検査 | Rust の変更は0件。clippy・統合テスト、work、全比較、独立レビューは未実施 |

許容の正例は `Integer` に篩を追加する組、篩の末尾に連言を追加する組、同じ篩の組である。負例は篩を外す組と既存の連言を末尾へ移す組である。

```sh
git diff 16c069abc2ae79a15cc8104dd5b715ced56fc906 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

Rust の追加行の検査は該当0行であった。

#### A-L

`#print axioms` の出力を一項目一行に整えた。許可された三公理以外は0件で、`sorryAx` は0件である。

```text
'SecondResponseBoundary.contract_preserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'SecondResponseBoundary.old_names_preserved' depends on axioms: [propext, Quot.sound]
'SecondResponseBoundary.contract_allows_unmatched_reply' depends on axioms: [propext, Classical.choice, Quot.sound]
'SecondResponseBoundary.arguments_related' depends on axioms: [propext, Classical.choice, Quot.sound]
'SecondResponseBoundary.shuffle_echo_events_related' depends on axioms: [propext, Classical.choice, Quot.sound]
'SecondResponseBoundary.no_matching_response' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.EventRel.eq_of_closureFree' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.EventsRel.eq_of_closureFree' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.EventsRel.targets' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.EventsRel.covered' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.ReplyForward.related' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.ReplyProgress.related' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.related_observation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.related_divergence' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.related_diverging_prefixes' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.InvariantRel.config_related_observations' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.NamedCompletedResponseContract.of_namesFree' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.completeResponses_namesPreserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.refinementAdmits_spec' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_realized' depends on axioms: [propext, Classical.choice, Quot.sound]
```

#### 対照の作成時の関門

| 問い | 事象と応答 | 許容の判定 |
|---|---|---|
| 守る契約 | 閉包の引数と正常応答は対応し、失敗理由は等しい | 合成署名の篩付きの許容を有限支持の下で判定する |
| 捕まえる差 | 閉包を含む事象に等号を戻す変更と、呼出しごとの応答契約から失敗理由の等号を導く試み | 篩の削除や既存の連言の移動を許す変更 |
| 既存の検査との違い | 旧の事象の不等号の例と同じ閉包を使い、引数と同じ閉包を返す正常応答は対応することと、旧契約が異なる失敗理由を許すことを確かめる | 同じ骨格の組について、既存の篩を含む連言の正負も検査する |
| 差し込み口 | 不要。名前解決・脱糖・閉包形成、応答の契約と事象の関係を使う | 不要。`CompletionAgreement.refinementAdmits` を呼ぶ |

### 編集の範囲の追加と申し送り

- `Exchange/{CheckInput,CompletionAgreement}` に篩付きの許容の判定と、正規名での検査への適用を加えた。
- `Surface/PredicateSimulation{Events,Config,ConfigReplies}` に事象と構成の有限・非停止の対応を加え、仮定側の応答の名前の欄を変更した。既存の構成の同じ事象列を使う定理の言明は維持した。
- 01-12 と 07-04 は事象の対応、終端観測、両方向の応答段の前提を追記した。

| 残り | 見込み |
|---|---|
| 全件表の正規鍵と内部鍵の対応、合成署名と仮定側の署名の形成、七射影の全域等式 | 不明。鍵の対応と許容・置換の行別の証明を先に検査する |
| 同じ `P`・`B` への二定理の接続、表層の系への供給、L.07 への受け渡し | 不明。全域等式に依存する |
| 実際の応答の両側の性質、資源の四規則、篩の模倣の実入口への接続 | 不明。上の反例を許さない根拠を実際の応答の意味論から証明する必要がある |
| 束2以降の取り込み後の既定ビルド・局所例・A-L、取りまとめの独立レビューと受け入れ | 不明 |

#### Lean の検査入力

このブロックを `<tmp>/SecondChecks.lean` として保存し、上の `L env lean` で検査する。

<details>
<summary>SecondChecks.lean</summary>

```lean
import Benitoite.Exchange.CheckInput
import Benitoite.Release.Refinement.Surface.PredicateSimulationEvents
import Benitoite.Release.Refinement.Surface.PredicateSimulationSourceCode
import Benitoite.Release.Refinement.Surface.PredicateSimulationConfigReplies

open Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface
open Benitoite.Release.Refinement.Surface.PredicateSimulation

namespace SecondResponseBoundary
noncomputable section
set_option maxRecDepth 4096
set_option maxHeartbeats 2500000
set_option linter.unnecessarySimpa false

def source : Surface.Program := { defs := fun _ => none, cons := fun _ => none }

def body : Block := .last (.call (.primName "Float.isFinite" [] [] []) [some "x"] [0] (.cons (.local 0) .nil))

def rows := PredicateRowCollection.collectAvoid source (Identity.preorderBlock body) []

def resolvedBody := PredicateProjectionCalls.resolveBlock rows source body

def closureList (code : Block) : Val :=
  .list [.closure (Capture.empty.closeTel (lambdaShape ["x"] [.base .float]))
    (.mk Capture.empty (desugarBlock (fun _ _ => none) .tail code))]

def before := [closureList body]
def after := [closureList resolvedBody]

private theorem lowered : resolvedBody = .last
    (.partialCall (.primName "%Predicate.0" [] [] []) [] (.expr none 0 (.local 0) .nil)
      ((.floating .binary64 .finite : PredicateRows.Entry).result (.var 1)) Eff.empty) := by cbv

theorem arguments_related : Values source rows before after := by
  refine .cons (.list (.cons (.closure (.mk (.refl _) ?_)) .nil)) .nil
  apply source_block (p := source) (rows := rows) (fun _ _ => none) .tail body
  change SafeBlock resolvedBody
  rw [lowered]
  simp [SafeBlock, SafeExpr, SafeHoles]

theorem shuffle_echo_events_related :
    EventRel source rows (.io "Random.shuffle" before (.val (closureList body)) [])
      (.io "Random.shuffle" after (.val (closureList resolvedBody)) []) := by
  refine .io arguments_related (.value ?_)
  have relation : Values source rows [closureList body] [closureList resolvedBody] := arguments_related
  cases relation with
  | cons head _ => exact head

def errorFor (ws : List Val) : Benitoite.Release.ErrKind :=
  if (PredicateGeneratedNames.valuesNames ws).contains "%Predicate.0" then "after" else "before"

private theorem errors_differ : errorFor before ≠ errorFor after := by
  have left : errorFor before = "before" := by with_unfolding_all rfl
  have right : errorFor after = "after" := by
    unfold after
    rw [lowered]
    with_unfolding_all rfl
  rw [left, right]
  decide

def ioWithErrors (reply : Builtins.StatefulResponses) : Builtins.StatefulResponses :=
  { reply with
    ioResponse := fun b ts es ws R out obs R' =>
      if b = "Random.shuffle" then out = .err (errorFor ws) ∧ ∃ old, reply.ioResponse b ts es ws R old obs R'
      else reply.ioResponse b ts es ws R out obs R' }

/-- 差し替えた応答は、引数が避ける名前の不在を含めて契約を満たす。 -/
theorem contract_preserved {P B reply} (h : NamedCompletedResponseContract P B reply) :
    NamedCompletedResponseContract P B (ioWithErrors reply) := by
  let C := h.toCompletedResponseContract.toStatefulResponseContract
  refine ⟨⟨{ C with io_exists := ?_, io_valid := ?_ },
    h.delta_typed, h.delta_ranges⟩, ?_⟩
  · intro Ψ b sg ts es rs ws a eff R hb hs hk args wf
    obtain ⟨old, obs, R', response⟩ := C.io_exists Ψ b sg ts es rs ws a eff R hb hs hk args wf
    by_cases name : b = "Random.shuffle"
    · subst b
      exact ⟨.err (errorFor ws), obs, R', by
        simpa only [ioWithErrors, ↓reduceIte, true_and] using
          (show ∃ answer, reply.ioResponse "Random.shuffle" ts es ws R answer obs R' from ⟨old, response⟩)⟩
    · exact ⟨old, obs, R', by simpa [ioWithErrors, name] using response⟩
  · intro Ψ b sg ts es rs ws a eff R out obs R' hb hs args wf response
    by_cases name : b = "Random.shuffle"
    · subst b
      obtain ⟨rfl, old, given⟩ : out = .err (errorFor ws) ∧
          ∃ old, reply.ioResponse "Random.shuffle" ts es ws R old obs R' := by
        simpa [ioWithErrors] using response
      obtain ⟨kind, _, _, _, targets, afterWF, same⟩ :=
        C.io_valid Ψ "Random.shuffle" sg ts es rs ws a eff R old obs R' hb hs args wf given
      refine ⟨?_, trivial, (fun _ _ _ => trivial), (by intro v _ h; cases h), targets, afterWF, same⟩
      rcases kind with kind | kind
      · exact .inl ⟨kind.1, by intro n h; cases h⟩
      · exact .inr ⟨kind.1, by intro v h; cases h⟩
    · exact C.io_valid Ψ b sg ts es rs ws a eff R out obs R' hb hs args wf
        (by simpa [ioWithErrors, name] using response)
  · intro keys b ts es ws R v obs R' name argsAvoid response
    by_cases shuffle : b = "Random.shuffle"
    · have different : Outcome.val v ≠ .err (errorFor ws) := by intro h; cases h
      exact (different (by simpa [ioWithErrors, shuffle] using response)).elim
    · exact h.io_names keys b ts es ws R v obs R' name argsAvoid (by simpa [ioWithErrors, shuffle] using response)

theorem old_names_preserved {reply : Builtins.StatefulResponses}
    (names : ∀ b ts es ws R v obs R', (b ∈ StandardModel.ioNames ∨ b ∈ StandardModel.stateNames) →
      reply.ioResponse b ts es ws R (.val v) obs R' → PredicateGeneratedNames.valueNames v = []) :
    ∀ b ts es ws R v obs R', (b ∈ StandardModel.ioNames ∨ b ∈ StandardModel.stateNames) →
      (ioWithErrors reply).ioResponse b ts es ws R (.val v) obs R' → PredicateGeneratedNames.valueNames v = [] := by
  intro b ts es ws R v obs R' member response
  by_cases shuffle : b = "Random.shuffle"
  · have impossible : Outcome.val v = .err (errorFor ws) ∧
        ∃ old, reply.ioResponse b ts es ws R old obs R' := by
      simpa [ioWithErrors, shuffle] using response
    cases impossible.1
  · exact names b ts es ws R v obs R' member (by simpa [ioWithErrors, shuffle] using response)

/-- 同じ応答関係を両側で使っても、二つの事象は対応しない。 -/
theorem no_matching_response {reply ts es R out obs R'} {out' obs' R''}
    (left : (ioWithErrors reply).ioResponse "Random.shuffle" ts es before R out obs R')
    (right : (ioWithErrors reply).ioResponse "Random.shuffle" ts es after R out' obs' R'') :
    ¬ EventRel source rows (.io "Random.shuffle" before out obs) (.io "Random.shuffle" after out' obs') := by
  have hl : out = .err (errorFor before) ∧ ∃ old, reply.ioResponse "Random.shuffle" ts es before R old obs R' := by
    simpa only [ioWithErrors, ↓reduceIte] using left
  have hr : out' = .err (errorFor after) ∧ ∃ old, reply.ioResponse "Random.shuffle" ts es after R old obs' R'' := by
    simpa only [ioWithErrors, ↓reduceIte] using right
  rw [hl.1, hr.1]
  intro related
  cases related with
  | io _ result =>
    exact errors_differ (Outcome.err.inj (result.eq_of_closureFree rfl))

/-- 型の付く呼出しに応答は存在し、対応先の応答はどれも異なる理由で失敗する。 -/
theorem contract_allows_unmatched_reply {P B reply Ψ signature ts es rs a eff R}
    (h : NamedCompletedResponseContract P B reply)
    (signatureFound : B.sig "Random.shuffle" = some signature) (kind : signature.kind = .io)
    (typed : BuiltinArgs P B Ψ "Random.shuffle" signature ts es rs before a eff)
    (wf : ResourceWF P B R) :
    ∃ out obs R', (ioWithErrors reply).ioResponse "Random.shuffle" ts es before R out obs R' ∧
      ¬ ∃ out' obs' R'', (ioWithErrors reply).ioResponse "Random.shuffle" ts es after R out' obs' R'' ∧
        EventRel source rows (.io "Random.shuffle" before out obs) (.io "Random.shuffle" after out' obs') := by
  have contract := (contract_preserved h).toCompletedResponseContract.toStatefulResponseContract
  obtain ⟨out, obs, R', response⟩ :=
    contract.io_exists Ψ "Random.shuffle" signature ts es rs before a eff R
      (Or.inl (by decide)) signatureFound (Or.inl kind) typed wf
  refine ⟨out, obs, R', response, ?_⟩
  rintro ⟨_, _, _, matched, related⟩
  exact no_matching_response response matched related

#print axioms contract_preserved
#print axioms old_names_preserved
#print axioms contract_allows_unmatched_reply
#print axioms arguments_related
#print axioms shuffle_echo_events_related
#print axioms no_matching_response

#print axioms EventRel.eq_of_closureFree
#print axioms EventsRel.eq_of_closureFree
#print axioms EventsRel.targets
#print axioms EventsRel.covered
#print axioms ConfigTrace.ReplyForward.related
#print axioms ConfigTrace.ReplyProgress.related
#print axioms ConfigTrace.related_observation
#print axioms ConfigTrace.related_divergence
#print axioms ConfigTrace.related_diverging_prefixes
#print axioms InvariantRel.config_related_observations
#print axioms NamedCompletedResponseContract.of_namesFree
#print axioms completeResponses_namesPreserved

end
end SecondResponseBoundary


open Benitoite.Release.Refinement

namespace SecondAdmission

def integer : Ty := .base .integer
def positive : Pred := .lt (.integer 0) (.var 0)
def bounded : Pred := .le (.var 0) (.integer 8)
def refined : Ty := .refined integer positive
def extra : Ty := .refined integer (.and positive bounded)
def reordered : Ty := .refined integer (.and bounded positive)

#guard Benitoite.Exchange.CompletionAgreement.refinementAdmits [] [integer, refined]
#guard Benitoite.Exchange.CompletionAgreement.refinementAdmits [] [refined, extra]
#guard Benitoite.Exchange.CompletionAgreement.refinementAdmits [] [refined, refined]
#guard !Benitoite.Exchange.CompletionAgreement.refinementAdmits [] [refined, integer]
#guard !Benitoite.Exchange.CompletionAgreement.refinementAdmits [] [refined, reordered]

#print axioms Benitoite.Exchange.CompletionAgreement.refinementAdmits_spec
#print axioms Benitoite.Exchange.CheckInput.prepareCanonical_support
#print axioms Benitoite.Exchange.CheckInput.checkCanonical_linked_realized

end SecondAdmission
```

</details>

## 続き（三回目）

基準 B_WORK は `5e7cd2a2f4ea9342d12b2c4a0ec4446e72933f55`、ブランチは `m014/r50-l.06an` である。

### IO の応答条件

篩の模倣用の完成表の応答契約 `CompletedSimulationResponseContract` に `io_resolution` を加えた。対象は、完成表の仮定側にあり、署名が IO または終了の区分である名前である。呼出し名・型引数・効果引数・始点の資源表を固定する。引数が `Values` で対応するとき、一方で許された応答ごとに、他方でも同じ対象列と対応する結果を持つ応答を求める。正常値は `OutcomeRel` の値の対応を使い、失敗理由と終了コードには等号を使う。両方向を要求する。終点の資源表の等号は構成の対応が扱う。

この欄は篩の解決前後を比べるときに使う。通常の型・効果・対象・資源の健全性は一回の呼出しについて述べるので、`StatefulResponseContract` と `CompletedResponseContract` の各欄をそのまま使う。`completeResponses_ioRespectsResolution` は、仮定側のこの欄と合成側の既存の応答の証明から、同じ完成表の状態付き IO の応答の対応を導く。旧模型の `ModelTargets.builtins.legacyResponses` では `legacyTargets_ioRespectsResolution` が同じ対応を証明する。01-12 と 07-04「形式化で仮定するもの」に条件を反映した。[Lean の応答契約](../../../../../formal/Benitoite/Release/Refinement/Surface/PredicateSimulationConfigReplies.lean)・[01-12](../../../../design/01-spec/01-12-core-calculus.md#篩を含むコア計算の形式化)・[07-04](../../../../design/07-quality/07-04-formal-semantics.md#形式化で仮定するもの)

前回の `Random.shuffle` の応答は、対応する引数で異なる失敗理由を返す。`former_counterexample_rejected` は、型の付く呼出しと整形式の始点の資源表について、従来の存在条件で元の応答を取り出し、新しい条件を適用して矛盾を得る。閉包を含む引数をそのまま返す正例は、前回の `shuffle_echo_events_related` を再検査した。

### 検査器の表

正規名の準備は、入力別の参照範囲にかかわらず、埋め込んだカタログから対象内の全583行と効果の所属を形成し、整数演算の精密な内部18行も加える。対象外7行は新しい交換の対象外分類に従う。参照と署名の照合には入力別の交換表を使う。型の変換不能・未対応の型クラス制約・鍵の重複を断り、全件を既存の登録の分類に照らす。[検査器の形成](../../../../../formal/Benitoite/Exchange/CheckInput.lean)・[カタログ](../../../../../formal/Benitoite/Exchange/standard/catalog.json)

| 鍵 | 処置 |
|---|---|
| `List.getFront` と `%List.getFront` | 合成表に別の二行を持つ。どちらも既存の `StandardSafe.frontDelta` の取得を行う。全応答の型付け・範囲閉性・篩の模倣の証明に接続した |
| `Map.replaceValues` | 既存の名前変換表に `%Map.replaceValues` への明示の対応を加え、既存の合成行を使う |
| 採取にない精密演算子の内部鍵18件 | `StandardOperatorPrecision.entries` の加算・減算・符号反転の行を選び、同じ署名と型引数の個数の判定を検査器で使う |

### 実入口の模倣に残る前提

`Random.shuffleWith` は仮定側の純粋な δ の行である。処理系の `check` は、生成器と、篩の判定を本体に含む閉包のリストを渡すプログラムを受理した。結果の型・範囲の契約はそれぞれの純粋な呼出しについて定めている。閉包の本体に `%Predicate.0` があるかで `"before"` と `"after"` を返す δ にこの行だけを置き換えても、新しい IO 条件を含む契約を保つ。`completed_delta_contract_preserved` は、完成表の仮定側の δ を置き換えた場合にも契約が成り立つことを示す。二つの引数は `Values` で対応し、`shuffleWith_outputs_disagree` は δ の結果の不一致を示す。`shuffleWith_failure_steps` は、どちらの呼出しも空の継続から事象を出さずに失敗し、終端の観測が異なることを示す。

実入口の定理が終端の失敗理由の等号を導くには、この純粋な行の対応も必要である。既存の信頼条件で接続するには、仮定側の δ の具体の意味論から対応を示す必要がある。今回承認された IO の応答の条件からはこの対応を導けない。

### 完了条件

| 条件 | 結果 |
|---|---|
| IO の新条件、前回の反例、旧模型 | 完了。完成表の IO への持ち上げ、負例と旧模型の証明を検査した |
| 全件表と鍵の対応 | カタログの対象内583行と Lean の内部18行で検査器を形成し、二組の鍵を接続した |
| 七射影の全域の一致 | 未実施。合成行の署名を `Primitive.signatureWith T.sat` に替え、`Refinement.check` の許容は有限支持のある場合の証明を `AdmitsSound` に結ぶ必要がある。`File.Read` の所属は、検査器と完成表で操作は同じであるが、列の順が異なる。下の対照に記録した。他の欄も含め、全域の等号の証明が残る |
| 同じ `P` と `B` への `checkCanonical_complete_sound` と `checkCanonical_resource_sound` | 未実施。静的な前提を準備から導く証明が残る。L.07 に渡す署名は未確定 |
| 篩の模倣の実入口の構成版 | 未完了。完成表の IO 応答の対応を証明した。純粋な応答の対応と資源の四規則を両方向に結ぶ証明が残る |

### 編集の範囲の追加

- `Exchange/{Builtins,CanonicalNames,CheckInput,CompletionAgreement,StandardCatalog}` は、範囲引数の規則の共用、`Map.replaceValues` の名前の変換、カタログ全件と内部行からの検査器の形成を扱う。署名がない参照の診断を保つため、署名を取得してから登録の区分を検査する。
- `StandardSafeAccess`、`StandardModel{Signatures,PrimitiveLookup,IORows,IOInputs,Scoped}`、`RangeStandardPureRows`、`SurfaceStandardSupport`、`Surface/PredicateStandardSupport` は、`List.getFront` の行を追加し、既存の応答の型付け・範囲閉性・形成と支持を再利用する。
- `Surface/PredicateSimulation{ConfigReplies,FixedProviders,ListArguments}` は、IO の応答契約と `List.getFront` の純粋な取得の模倣を扱う。01-12 と 07-04 にその範囲を記載した。

### 検査

`L` は前節と同じ共有ロックを通す。作業開始時の `df -h /` の空きは51 GiBである。

| 検査 | 結果 |
|---|---|
| `L build Benitoite.Exchange.CheckInput Benitoite.Exchange.StandardCatalog` | 終了0、`Build completed successfully (1074 jobs).` |
| 最終の `L build` | 終了0、`Build completed successfully (2628 jobs).`。待機5秒、実行8秒、`sorry` の警告0件。先行のビルドは待機0秒、実行816秒で成功した。既定 import の標準本体は束1である |
| `L env lean -M 12288 <tmp>/ThirdAllLatest.lean` | 終了0、待機0秒、実行11秒。583行が変換でき、登録外と既存行の署名の欄の不一致は0件。実入口で601鍵を引けること、交換表で使う操作の行を外すと拒否されることを確かめた。下に出力を示す |
| `python3 -I formal/tests/test_try_exchange.py` | 終了0、`Ran 9 tests in 66.752s`、`OK`。旧鍵 `exit` の本来の拒否理由を両入口で確認した |
| `CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=<共有領域> cargo run --locked -q -p benitoite -- check <tmp>/shuffle-with-predicate.bnt` | 終了0、出力なし |
| `git diff --check 5e7cd2a2f4ea9342d12b2c4a0ec4446e72933f55` | 終了0、出力なし。01-12 の `text` コード例26件は基準と一致 |
| Rust ソース、取りまとめの検査 | Rust の変更は0件。clippy・Rust 統合テスト、work、全比較、独立レビューは未実施 |

初回の交換試験では旧鍵 `exit` を使った二つの負例で、終了2とともに `unknown builtin: exit` が出た。`checkRegistration` の検査順を直し、登録のない鍵を処理する際にも署名がない場合は `missing builtin signature: exit` を返すようにした。

```text
catalog coverage: (583, 583, [], [])
accepted: 601 catalog and internal keys; composed and assumed lookups agree on presence
missing selected primitive: builtin operation membership mismatch: Process.Exit
precision alias in checker: true
File.Read checker: some ["File.readText", "File.readTextIn", "File.openReader", "File.readLine", "File.readBytes", "File.readBytesIn",
 "File.readLines", "File.exists", "File.info", "File.listDirectory", "File.walk", "File.canonicalize", "File.readChunk"]
File.Read completion: some ["File.readBytesIn", "File.readText", "File.readTextIn", "File.readBytes", "File.readLines", "File.exists",
 "File.info", "File.listDirectory", "File.walk", "File.canonicalize", "File.openReader", "File.readLine",
 "File.readChunk"]
```

```sh
git diff 5e7cd2a2f4ea9342d12b2c4a0ec4446e72933f55 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

Rust の追加行の検査は該当0行であった。

#### A-L

`#print axioms` の出力を一項目一行に整えた。許可された三公理以外と `sorryAx` は0件である。

```text
'ThirdResponseBoundary.legacy_program_model' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.legacy_program_targets' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.CompletedSimulationResponseContract' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.former_counterexample_rejected' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.delta_contract_preserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.completed_delta_contract_preserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.shuffleWith_is_assumed' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.shuffleWith_outputs_disagree' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.shuffleWith_failure_steps' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.shuffle_echo_events_related' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.IOResponsesCorrespond' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ReplyRespectsResolution' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.legacyTargets_ioRespectsResolution' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.completeResponses_ioRespectsResolution' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdFullEntry.front_keys_distinct' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdFullEntry.distinct_front_keys_same_reply' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdFullEntry.map_key_uses_explicit_provider' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardSafe.namedFrontBuiltins' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardSafe.front_response_at' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.PureRow.namedFront' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.Primitive.provider_delta_rangesClosed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.standardRangeRules' depends on axioms: [propext]
'Benitoite.Exchange.CheckInput.checkCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_realized' depends on axioms: [propext, Classical.choice, Quot.sound]
```

#### 対照の作成時の関門

| 問い | 応答と篩の模倣 | 全件表 |
|---|---|---|
| 守る契約 | IO は閉包の本体の違いに応じて失敗の理由を変えない。純粋な δ に今回の条件が及ぶかを確かめる | カタログと合成表の全鍵を検査器で引け、入力別の参照に必要な署名がなければ断る |
| 捕まえる差 | 閉包の引数に依存した異なる失敗の受理、または旧模型に不要な仮定が増える変更 | 別の登録を同じ鍵にまとめる変更、未使用の標準行の欠落、カタログの行を補うだけで不足した交換の表を受理する変更 |
| 既存の検査との違い | 前回の IO の反例に新しい条件を適用し、純粋な呼出しを切り分けた。旧模型の具体の応答で正例も確かめる | 従来の交換試験が使う1件をそのまま用い、同じ入口で全601鍵の存在を調べる。入力の操作の行を外した負例を加える |
| 差し込み口 | 不要。既存の名前解決・脱糖・構成の規則と完成表の応答の契約を用いる | 不要。既存の新版読者と `checkCanonical` を用いる |

### 申し送り

| 残り | 見込み |
|---|---|
| 合成済みの署名に対する判定の健全性、七射影の全域の等号、準備の成功との接続 | 不明 |
| 同じ `P`・`B` に対する二定理と表層の保証、L.07 への署名の受け渡し | 不明。七射影の接続に依存する |
| 仮定側の純粋な応答の対応と資源の四規則、実入口の篩の模倣 | 不明。現在の δ の契約を満たす反例を受けて、両側の対応の根拠が要る |
| 束2以降の取り込み後の局所・A-L、取りまとめの独立レビュー・受け入れ | 不明 |

#### 三回目の検査入力

次の入力を `<tmp>/ThirdAllLatest.lean` として保存し、上の `L env lean` に渡す。版19・表10の試料は既存の `formal/tests/try-exchange` から読む。[交換の試料](../../../../../formal/tests/try-exchange/README.md)

<details>
<summary>ThirdAllLatest.lean</summary>

```lean
import Benitoite.Exchange.CheckInput
import Benitoite.Exchange.StandardCatalog
import Benitoite.Release.Refinement.Surface.PredicateSimulationEvents
import Benitoite.Release.Refinement.Surface.PredicateSimulationSourceCode
import Benitoite.Release.Refinement.Surface.PredicateSimulationConfigReplies

open Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface
open Benitoite.Release.Refinement.Surface.PredicateSimulation

namespace ThirdResponseBoundary
noncomputable section
set_option maxRecDepth 4096
set_option maxHeartbeats 2500000
set_option linter.unnecessarySimpa false

def source : Surface.Program := { defs := fun _ => none, cons := fun _ => none }

def body : Block := .last (.call (.primName "Float.isFinite" [] [] []) [some "x"] [0] (.cons (.local 0) .nil))

def rows := PredicateRowCollection.collectAvoid source (Identity.preorderBlock body) []

def resolvedBody := PredicateProjectionCalls.resolveBlock rows source body

def closureList (code : Block) : Val :=
  .list [.closure (Capture.empty.closeTel (lambdaShape ["x"] [.base .float]))
    (.mk Capture.empty (desugarBlock (fun _ _ => none) .tail code))]

def before := [closureList body]
def after := [closureList resolvedBody]

private theorem lowered : resolvedBody = .last
    (.partialCall (.primName "%Predicate.0" [] [] []) [] (.expr none 0 (.local 0) .nil)
      ((.floating .binary64 .finite : PredicateRows.Entry).result (.var 1)) Eff.empty) := by cbv

theorem arguments_related : Values source rows before after := by
  refine .cons (.list (.cons (.closure (.mk (.refl _) ?_)) .nil)) .nil
  apply source_block (p := source) (rows := rows) (fun _ _ => none) .tail body
  change SafeBlock resolvedBody
  rw [lowered]
  simp [SafeBlock, SafeExpr, SafeHoles]

theorem shuffle_echo_events_related :
    EventRel source rows (.io "Random.shuffle" before (.val (closureList body)) [])
      (.io "Random.shuffle" after (.val (closureList resolvedBody)) []) := by
  refine .io arguments_related (.value ?_)
  have relation : Values source rows [closureList body] [closureList resolvedBody] := arguments_related
  cases relation with
  | cons head _ => exact head

def errorFor (ws : List Val) : Benitoite.Release.ErrKind :=
  if (PredicateGeneratedNames.valuesNames ws).contains "%Predicate.0" then "after" else "before"

private theorem errors_differ : errorFor before ≠ errorFor after := by
  have left : errorFor before = "before" := by with_unfolding_all rfl
  have right : errorFor after = "after" := by
    unfold after
    rw [lowered]
    with_unfolding_all rfl
  rw [left, right]
  decide

def ioWithErrors (reply : Builtins.StatefulResponses) : Builtins.StatefulResponses :=
  { reply with
    ioResponse := fun b ts es ws R out obs R' =>
      if b = "Random.shuffle" then out = .err (errorFor ws) ∧ ∃ old, reply.ioResponse b ts es ws R old obs R'
      else reply.ioResponse b ts es ws R out obs R' }

theorem no_matching_response {reply ts es R out obs R'} {out' obs' R''}
    (left : (ioWithErrors reply).ioResponse "Random.shuffle" ts es before R out obs R')
    (right : (ioWithErrors reply).ioResponse "Random.shuffle" ts es after R out' obs' R'') :
    ¬ EventRel source rows (.io "Random.shuffle" before out obs) (.io "Random.shuffle" after out' obs') := by
  have hl : out = .err (errorFor before) ∧ ∃ old, reply.ioResponse "Random.shuffle" ts es before R old obs R' := by
    simpa only [ioWithErrors, ↓reduceIte] using left
  have hr : out' = .err (errorFor after) ∧ ∃ old, reply.ioResponse "Random.shuffle" ts es after R old obs' R'' := by
    simpa only [ioWithErrors, ↓reduceIte] using right
  rw [hl.1, hr.1]
  intro related
  cases related with
  | io _ result =>
    exact errors_differ (Outcome.err.inj (result.eq_of_closureFree rfl))

theorem former_counterexample_rejected {P B reply Ψ sg ts es rs a eff R}
    (contract : CompletedResponseContract P B reply)
    (signature : B.sig "Random.shuffle" = some sg) (kind : sg.kind = .io)
    (typed : BuiltinArgs P B Ψ "Random.shuffle" sg ts es rs before a eff)
    (wf : ResourceWF P B R) :
    ¬ CompletedSimulationResponseContract P B (ioWithErrors reply) := by
  intro assumed
  have name : "Random.shuffle" ∈ StandardModel.ioNames ∨ "Random.shuffle" ∈ StandardModel.stateNames :=
    Or.inl (by decide)
  obtain ⟨old, obs, R', raw⟩ := contract.io_exists Ψ "Random.shuffle" sg ts es rs before a eff R
    name signature (Or.inl kind) typed wf
  have left : (ioWithErrors reply).ioResponse "Random.shuffle" ts es before R (.err (errorFor before)) obs R' := by
    simp only [ioWithErrors, ↓reduceIte, true_and]
    exact ⟨old, raw⟩
  obtain ⟨out, R'', results, right⟩ := (assumed.io_resolution (R := R) ⟨name, sg, signature, Or.inl kind⟩ arguments_related).1 left
  exact no_matching_response left right (.io arguments_related results)

def shuffleWithName : Benitoite.Release.PrimName := "Random.shuffleWith"

def deltaWithErrors (B : Builtins) : Builtins :=
  { B with delta := fun b ts es rs ws =>
      if b = shuffleWithName then some (.err (errorFor ws)) else B.delta b ts es rs ws }

private theorem deltaFields (B : Builtins) : B.TypingFieldsEq (deltaWithErrors B) :=
  ⟨rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩

/-- 純粋な応答を変更しても、新しい IO の条件を含む応答契約を保つ。 -/
theorem delta_contract_preserved {P B reply} (h : CompletedSimulationResponseContract P B reply) :
    CompletedSimulationResponseContract P (deltaWithErrors B) reply := by
  refine ⟨⟨⟨h.toStatefulResponseContract.of_fields (deltaFields B) rfl, ?_, ?_⟩, h.io_names⟩, h.io_resolution⟩
  · intro Ψ b sg ts es rs ws a eff member sig kind args
    by_cases name : b = shuffleWithName
    · refine ⟨.err (errorFor ws), by simp [deltaWithErrors, name], ?_, trivial, fun _ _ _ => trivial⟩
      intro n eq
      cases eq
    · obtain ⟨out, answer, noExit, wt, adequate⟩ :=
        h.delta_typed Ψ b sg ts es rs ws a eff member sig kind (args.of_fields (deltaFields B).symm)
      exact ⟨out, by simpa [deltaWithErrors, name] using answer, noExit,
        wt.of_fields (deltaFields B), adequate⟩
  · intro Ψ b sg ts es rs ws a eff out member sig kind args answer
    by_cases name : b = shuffleWithName
    · have eq : Outcome.err (errorFor ws) = out := by simpa [deltaWithErrors, name] using answer
      subst out
      intro v _ eq
      cases eq
    · exact h.delta_ranges Ψ b sg ts es rs ws a eff out member sig kind (args.of_fields (deltaFields B).symm)
        (by simpa [deltaWithErrors, name] using answer)

def assumedWithErrors (A : StandardModel.AssumedTable) : StandardModel.AssumedTable :=
  { A with delta := fun b ts es rs ws =>
      if b = shuffleWithName then some (.err (errorFor ws)) else A.delta b ts es rs ws }

theorem completed_delta_replacement {L : StandardModel.NameLists} {P : Benitoite.Release.Refinement.Program}
    (T : StandardModel.DataTable P) (A : StandardModel.AssumedTable)
    (assumed : shuffleWithName ∉ L.composed) :
    (StandardModel.complete L T (assumedWithErrors A)).delta =
      (deltaWithErrors (StandardModel.complete L T A)).delta := by
  funext b ts es rs ws
  change (if b ∈ L.composed then T.base.delta b else (assumedWithErrors A).delta b) ts es rs ws =
    if b = shuffleWithName then some (.err (errorFor ws))
    else (if b ∈ L.composed then T.base.delta b else A.delta b) ts es rs ws
  by_cases named : b = shuffleWithName
  · subst b
    simp [assumedWithErrors, assumed]
  · by_cases composed : b ∈ L.composed <;> simp [assumedWithErrors, composed, named]

theorem completed_delta_contract_preserved {L : StandardModel.NameLists} {P : Benitoite.Release.Refinement.Program}
    (T : StandardModel.DataTable P) (A : StandardModel.AssumedTable)
    (assumed : shuffleWithName ∉ L.composed) {reply : Builtins.StatefulResponses}
    (h : CompletedSimulationResponseContract P (StandardModel.complete L T A) reply) :
    CompletedSimulationResponseContract P (StandardModel.complete L T (assumedWithErrors A)) reply := by
  have fields : (deltaWithErrors (StandardModel.complete L T A)).TypingFieldsEq
      (StandardModel.complete L T (assumedWithErrors A)) :=
    ⟨rfl, rfl, rfl, rfl, rfl, rfl, rfl⟩
  have replaced := delta_contract_preserved h
  exact ⟨⟨replaced.toCompletedResponseContract.of_fields fields
    (fun b _ => congrFun (completed_delta_replacement T A assumed).symm b) rfl, h.io_names⟩, h.io_resolution⟩

theorem shuffleWith_is_assumed :
    shuffleWithName ∈ StandardModel.deltaNames ∧ shuffleWithName ∉ StandardModel.nameLists.composed ∧
      StandardModel.primitive shuffleWithName = none := by
  decide

/-- 第一引数には同じ生成器を置き、第二引数を篩の解決前後で対応させる。 -/
theorem shuffleWith_outputs_disagree (B : Builtins) (generator : Val)
    (noName : (PredicateGeneratedNames.valueNames generator).contains "%Predicate.0" = false)
    (ts : List Ty) (es : List Eff) (rs : List RangeExpr) :
    Values source rows (generator :: before) (generator :: after) ∧
      ¬ OptionalOutcomeRel source rows
        ((deltaWithErrors B).delta shuffleWithName ts es rs (generator :: before))
        ((deltaWithErrors B).delta shuffleWithName ts es rs (generator :: after)) := by
  refine ⟨.cons (.refl _) arguments_related, ?_⟩
  have left : errorFor (generator :: before) = errorFor before := by
    unfold errorFor
    simp only [PredicateGeneratedNames.valuesNames, List.contains_append, noName, Bool.false_or]
  have right : errorFor (generator :: after) = errorFor after := by
    unfold errorFor
    simp only [PredicateGeneratedNames.valuesNames, List.contains_append, noName, Bool.false_or]
  rw [show (deltaWithErrors B).delta shuffleWithName ts es rs (generator :: before) =
    some (.err (errorFor before)) by simpa [deltaWithErrors] using left,
      show (deltaWithErrors B).delta shuffleWithName ts es rs (generator :: after) =
    some (.err (errorFor after)) by simpa [deltaWithErrors] using right]
  intro related
  cases related with
  | some relation => exact errors_differ (Outcome.err.inj (relation.eq_of_closureFree rfl))

theorem shuffleWith_failure_steps {P B σ reply} {sg : PrimSig} {q r : Closure}
    {ts : List Ty} {es : List Eff} {rs : List RangeExpr} {μ : Store} {R : ResourceState}
    {generator : Val}
    (noName : (PredicateGeneratedNames.valueNames generator).contains "%Predicate.0" = false)
    (sig : B.sig shuffleWithName = some sg) (kind : sg.kind = .pure)
    (left : q.view = .app (.prim shuffleWithName ts es (rs.map RangeIx.fixed)) (generator :: before))
    (right : r.view = .app (.prim shuffleWithName ts es (rs.map RangeIx.fixed)) (generator :: after)) :
    let first := State.error [errorFor (generator :: before)] [] μ
    let second := State.error [errorFor (generator :: after)] [] μ
    ConfigStep P (deltaWithErrors B) σ reply (.run q [] μ, R) none (first, R) ∧
      ConfigStep P (deltaWithErrors B) σ reply (.run r [] μ, R) none (second, R) ∧
      terminal source rows first ≠ terminal source rows second := by
  refine ⟨.E_Err left sig kind (by decide) (by simp [deltaWithErrors]),
    .E_Err right sig kind (by decide) (by simp [deltaWithErrors]), ?_⟩
  intro same
  have eq : errorFor (generator :: before) = errorFor (generator :: after) := by
    simpa [terminal, SafeCheckErasure.terminal, observeTerminal] using same
  apply (shuffleWith_outputs_disagree B generator noName ts es rs).2
  simp only [deltaWithErrors, ↓reduceIte, eq]
  exact OptionalOutcomeRel.refl _

theorem legacy_program_model (P : Benitoite.Release.Refinement.Program) :
    ReplyRespectsResolution (fun _ => True) (ExternalModels.model P).legacyResponses := by
  intro source rows b ts es xs ys R _ related
  exact ⟨fun h => h.1.elim, fun h => h.1.elim⟩

theorem legacy_program_targets (P : Benitoite.Release.Refinement.Program) :
    ReplyRespectsResolution (fun _ => True) (ExternalModels.targets P).legacyResponses :=
  legacyTargets_ioRespectsResolution

#print axioms legacy_program_model
#print axioms legacy_program_targets
#print axioms CompletedSimulationResponseContract
#print axioms former_counterexample_rejected
#print axioms delta_contract_preserved
#print axioms completed_delta_contract_preserved
#print axioms shuffleWith_is_assumed
#print axioms shuffleWith_outputs_disagree
#print axioms shuffleWith_failure_steps
#print axioms shuffle_echo_events_related
#print axioms IOResponsesCorrespond
#print axioms ReplyRespectsResolution
#print axioms legacyTargets_ioRespectsResolution
#print axioms completeResponses_ioRespectsResolution

end
end ThirdResponseBoundary

open Lean Benitoite.Exchange
namespace ThirdCatalogAudit

private def input : Input :=
  { group := "closure", name := "probe", excluded := [], dataTypes := [], constants := [],
    ops := [], effects := [], primOps := [], classes := [], impls := [], scopeAcceptance := Json.null,
    issuerEffects := [], handlerObservations := [], definitions := [] }

private def read : Except String BuiltinInput := do
  let catalog ← Json.parse V19.standardCatalogText
  let outside ← catalog.getObjValAs? (List String) "outside"
  let ps ← catalog.getObjValAs? (List BuiltinEntry) "primitives"
  let b : BuiltinInput := {
    group := input.group, name := input.name, prims := ps.filter fun p => !outside.contains p.name,
    effects := ← catalog.getObjValAs? (List EffectEntry) "effects", resources := [],
    dataDecls := ← catalog.getObjValAs? (List DataEntry) "data",
    summaries := [], statePure := ← catalog.getObjValAs? (List String) "statePure",
    supplementalData := [], supplementalPrims := [], effKinds := ← catalog.getObjValAs? (List KindEntry) "effKinds",
    valKinds := ← catalog.getObjValAs? (List KindEntry) "valKinds",
    admitsR := ← catalog.getObjValAs? (List AdmitsEntry) "admitsR",
    valContents := ← catalog.getObjValAs? (List ContentEntry) "valContents" }
  let names ← CanonicalNames.ofInputs input (toJson b)
  fromJson? (names.json (toJson b))

private def summarize : Except String (Nat × Nat × List String × List String) := do
  let b ← read
  let sidecar : CheckInput.StdlibInput := { group := input.group, name := input.name, functions := [], impls := [] }
  let atoms := (CheckInput.atomsFor input b sidecar []).filterMap Atom.toRelease
  let materials ← CheckSupport.formedMaterials atoms b
  let B := builtinsOf b [] (materials.map Subtype.val)
  let sig := fun n => (B.sig n).map BuiltinAgreement.normKeys
  let names := b.prims.map (·.name)
  let unknown := names.filter fun n => (CompletionAgreement.checkRegistration B n).isOk == false
  let disagree := (BuiltinAgreement.composedNames names).filter fun n =>
    !(BuiltinAgreement.standardCheck atoms sig [n])
  return (names.length, materials.length, unknown, disagree)

#eval show IO Unit from do
  let report ← IO.ofExcept summarize
  unless report == (583, 583, [], []) do
    throw (IO.userError s!"unexpected catalog mismatch: {repr report}")
  IO.println s!"catalog coverage: {repr report}"
end ThirdCatalogAudit

open Lean Benitoite.Exchange
open Benitoite.Release.Refinement
namespace ThirdFullEntry
set_option maxRecDepth 4096

private def readJson (name : String) : IO Json := do
  IO.ofExcept (Json.parse (← IO.FS.readFile ("tests/try-exchange/" ++ name)))

private def check : IO Unit := do
  let doc ← V19.loadStandardDocument
  let raw ← readJson "corpus19.json"
  let builtins ← readJson "builtins.json"
  let stdlib ← readJson "stdlib.json"
  let (accepted, rejected, internalPresent, checkedRead, completedRead) ← IO.ofExcept do
    let (_, [(input, row, refs)]) ← doc.readInputs raw builtins stdlib
      | throw "expected one golden input"
    let normalized ← CheckInput.normalizeV19 doc.catalog input refs
    let (input, b, s) ← doc.materialize row refs normalized
    let entry ← (CheckInput.checkCanonical input b s doc.operators).mapError (fun e => "positive input: " ++ e)
    unless entry.val.builtinNames.length = 601 do
      throw s!"wrong number of catalog and internal primitives: {entry.val.builtinNames.length}"
    for name in ["List.getFront", "%List.getFront", "%Map.replaceValues", "Random.shuffle", "%Integer.add.refined"] do
      unless (entry.val.input.B.sig name).isSome do throw s!"missing full-table signature: {name}"
    for row in StandardModel.Primitive.all do
      unless (entry.val.input.B.sig row.name).isSome do throw s!"missing composed signature: {row.name}"
    for name in StandardModel.nameLists.assumed do
      unless (entry.val.input.B.sig name).isSome do throw s!"missing assumed signature: {name}"
    unless !(b.prims.any (·.name == "Random.shuffle")) do throw "the positive fixture already uses Random.shuffle"
    unless entry.val.input.B.effects "Console.Write" ==
        some ["Console.write", "Console.writeLine", "Console.writeError", "Console.writeErrorLine"] do
      throw "Console.Write does not have exactly the operations in the catalog"
    let incomplete := {b with prims := b.prims.filter (·.name != "Process.exit")}
    match CheckInput.checkCanonical input incomplete s doc.operators with
    | .ok _ => throw "accepted missing selected Process.exit"
    | .error e =>
      unless e == "builtin operation membership mismatch: Process.Exit" do throw e
      let table := entry.val.input.B
      let assumed := CompletionAgreement.registerAssumed table StandardModel.reviewA
      let ops := StandardModel.assumedOps StandardModel.nameLists assumed "File.Read"
      let completeRead := (StandardModel.effects "File.Read").map (· ++ ops)
      pure (entry.val.builtinNames.length, e, (table.sig "%Integer.add.refined").isSome,
        table.effects "File.Read", completeRead)
  IO.println s!"accepted: {accepted} catalog and internal keys; composed and assumed lookups agree on presence"
  IO.println s!"missing selected primitive: {rejected}"
  IO.println s!"precision alias in checker: {internalPresent}"
  IO.println s!"File.Read checker: {repr checkedRead}"
  IO.println s!"File.Read completion: {repr completedRead}"

#eval check

theorem front_keys_distinct :
    StandardModel.primitive "List.getFront" = some .p460 ∧
      StandardModel.primitive "%List.getFront" = some .p377 ∧
      StandardModel.Primitive.p460 ≠ .p377 :=
  ⟨rfl, rfl, by intro same; cases same⟩

theorem distinct_front_keys_same_reply (ts : List Benitoite.Release.Refinement.Ty)
    (es : List Benitoite.Release.Refinement.Eff) (rs : List RangeExpr)
    (xs : List Benitoite.Release.Refinement.Val) :
    StandardModel.delta "List.getFront" ts es rs xs =
      StandardModel.delta "%List.getFront" ts es rs xs := rfl

theorem map_key_uses_explicit_provider :
    CanonicalNames.primitiveName "Map.replaceValues" = "%Map.replaceValues" ∧
      StandardModel.primitive (CanonicalNames.primitiveName "Map.replaceValues") = some .p076 :=
  ⟨rfl, rfl⟩

#print axioms front_keys_distinct
#print axioms distinct_front_keys_same_reply
#print axioms map_key_uses_explicit_provider
#print axioms StandardSafe.namedFrontBuiltins
#print axioms StandardSafe.front_response_at
#print axioms StandardModel.PureRow.namedFront
#print axioms StandardModel.Primitive.provider_delta_rangesClosed
#print axioms standardRangeRules
#print axioms CheckInput.checkCanonical
#print axioms CheckInput.checkCanonical_support
#print axioms CheckInput.checkCanonical_linked_realized

end ThirdFullEntry
```

</details>

処理系の対照 `shuffle-with-predicate.bnt` には次の入力を使った。

```text
import Benitoite.Unofficial.IO.Random

function main() -> Unit
  bind callbacks <- [lambda(x: Float) -> Boolean
    return Float.isFinite(x: x)
  end lambda]
  bind generator <- Random.fromSeed(seed: 0)
  bind _ <- Random.shuffleWith(generator: generator, xs: callbacks)
  return ()
end function
```


## 続き（四回目）

基準は `5920628c088ca0d552b2de969a2638bc826ec0ad` である。カタログは corpus 19・table 10 の埋め込み版を使った。

### 検査器の表と応答の契約

効果の所属列は、合成側の登録順、仮定側の δ・IO・資源の登録順の順にそろえた。カタログの一行は操作と起点の発行を合わせて並べ替え、完成表が返した列と等号で照らす。 `CompletionAgreement.effectOrder` は重複を残す。ハンドラの差し引き `handled` は、所属列が空でないこと、全操作に節があること、起点の発行がないことを読む。列の位置によってこれらの判定は変わらない。

正規名の準備は、合成側の署名を `Primitive.signatureWith` で、仮定側の署名をカタログから形成する。合成側の `Refinement.check` の許容は、型引数が持つ有限支持の上で、篩を含む正規形を比較する。 `List.sort` は順序を持つ型を確かめ、他の合成行はデータの宣言列の要約による制約を読む。値の改名・置換は、合成行・仮定側の行・生成行それぞれの許容の保存から示す。

純粋な応答の対応は `CompletedSimulationResponseContract.delta_resolution` に置いた。親の `CompletedResponseContract` は型・対象・資源の健全性が使う。呼出し名・型引数・効果引数・範囲引数を固定し、仮定側の名前のうち純粋な署名の応答を `OptionalOutcomeRel` で比較する。応答の存在と型の条件は親の契約を使う。合成側の純粋な応答の対応は、同じ完成表の行の実装と対応先の引数の型付けから示す。

受理から得る `CheckInput.checkCanonical_basis` は、同じ核のプログラムの宣言列、仮定側の静的な欄、生成行の表と新鮮さ、七射影の全域の等号を持つ。 `checkCanonical_additions` が七射影を使って追加宣言の義務を移し、`checkCanonical_static_sound` が同じ完成表で核の整形式・型付け・効果の整合性と受理を示す。応答を与える場合は、準備が形成した仮定側の静的な欄を使う。

仮定側と生成行を含む全署名の形成を、準備後の宣言表の上で検査する。生成した投影の行の適格性は、この署名の形成と解決前の構成子・取り出しの宣言から導く。カタログの仮定側の行は、実行区分、操作の所属、潜在効果と範囲、型パラメータの制約を照合する。

`assumeFromCatalog` は同じ静的な欄に δ と状態付きの応答を与える。生成行の δ は Lean の行の実装を読む。旧規則で使う IO の関係は、空の資源表から許される状態付き応答を読む。旧規則の解放は `ResourceRelease.response` が供給する。構成の関係は `completeResponses` で、許される各始点の資源表について仮定側の状態付き応答を読む。`catalogCompletion` が静的な証拠と `CompletedResponseContract` から完成表の条件を作る。

二定理の `P` は、受理した表層を脱糖し、標準の核の本体と結合したプログラムである。 `B` は同じ宣言列・生成行・カタログの静的な欄と、与えた δ・状態付きの応答で完成させる。 `checkCanonical_complete_sound` は核の三検査、Core、対象一致、必須判定の受理を返す。 `checkCanonical_resource_sound` は同じ `P`・`B` の構成の保証を返す。

### 篩の構成模倣の実入口への接続

`checkCanonical_predicate_lookup` が返す入力源は `.resolved (.checkedCustom base ranges) rows` である。構成模倣の `Setting.active` と応答段の `active_signature_cases` は、この入力源を対象にしていない。全件表に対しては、仮定側の行を含む応答段の対応を証明する必要がある。

純粋な応答を正常に返す段では、元の応答に生成名が含まれないことが `InvariantRel` の保存に必要である。`delta_resolution` は、たとえば両側で同じ `%Predicate.0` を含む値を返す場合にも成り立つ。元の表にこの署名が無く、解決後の表にこの行があるとき、返された値の呼出しを元の表では進められない。旧来の `NamedCompletedResponseContract.io_names` は IO の正常値に対する条件である。今回認められた純粋な応答の条件から、生成名の不在は導けない。

実入口の構成模倣の接続は未実施。現在の仮定のまま使うには、仮定側の純粋な応答について生成名が結果に現れないことを実装の意味論から得るか、解決前の実行に用いる表の定義を改める判断が要る。型と資源の二定理にはこの模倣の前提を取らない。

### 検査

| 対象 | コマンドと結果 |
|---|---|
| 処理系での全節の差し引き | `CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=<共有領域> cargo run --locked -q -p benitoite -- check <tmp>/catalog-handlers.bnt`。終了0、出力なし。Console の四節と Process の一節を揃えた（前の「続き」の入力） |
| 閉包を渡す純粋な応答 | `CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=<共有領域> cargo run --locked -q -p benitoite -- check <tmp>/shuffle-with-predicate.bnt`。終了0、出力なし。「続き（三回目）」の入力を使った |
| Rust の差分 | `git diff 5920628c088ca0d552b2de969a2638bc826ec0ad -- crates/benitoite/src \| grep -E '^[+].*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'`。該当行0 |
| 局所ビルド | `L build Benitoite.Exchange.CheckInput Benitoite.Release.Refinement.Surface.PredicateSimulationConfigReplies`。終了0、`Build completed successfully (1147 jobs).`。実行37秒 |
| 既定ビルドと既存の例 | `L build`。終了0、`Build completed successfully (2635 jobs).`、`wait=0s run=811s rc=0`。`sorry` を使う宣言0。旧模型の例もこのビルドに含む |
| 実入口と応答の対照、A-L | `L env lean -M 12288 <tmp>/Fourth.lean`。`wait=0s run=22s rc=0`。全件表601鍵、`File.Read` の列、許容の正負、純粋な応答の反例と生成名の対照、同じ `P`・`B` への二定理の適用を検査した。`#print axioms` は69件、許可範囲外と `sorryAx` は0件 |
| 生成名を含む応答の型の対照 | `L env lean -M 12288 <tmp>/FourthResult.lean`。`wait=0s run=22s rc=0`。`%List.getBack` の依存列を具体化し、生成行の関数値を返す応答が契約を満たすことを調べた |
| 六入口の交換試験（一括） | `/usr/bin/time -p python3 -I formal/tests/test_try_exchange.py`。5件成功。`test_old_versions_are_rejected` の途中で20分の上限に達したため中断。終了130、`real 1206.82` |
| 六入口の受理と二つの負例（個別） | `TMPDIR=<tmp> /usr/bin/time -p python3 -I formal/tests/test_try_exchange.py -v TryExchangeTests.test_six_entries_accept_new_try_information TryExchangeTests.test_remaining_entries_report_independent_mismatches TryExchangeTests.test_try_cannot_silently_drop_other_action_fields`。終了0、`Ran 3 tests in 181.324s`、`OK` |
| 旧版の拒否（個別） | `TMPDIR=<tmp> /usr/bin/time -p python3 -I formal/tests/test_try_exchange.py -v TryExchangeTests.test_old_versions_are_rejected`。終了0、`Ran 1 test in 487.575s`、`OK`。一括で完了した5件と合わせ、9件全てが通った |
| 仕様書の例 | 基準と作業木の 01-12 の `text` コードブロックを比較し、26件が一致した |

`L` は `LAKE_LOCK_DIR=<ロックの包み> <lake-locked> codex-r50` を表す。既定ビルドの上限は `lakefile.toml` の `-M 12288` である。準備を一つの Lean 定義にまとめた試行では `(kernel) excessive memory consumption detected` が出た。表の形成・判定・証拠を別の定義に切り出して収まった。

```text
catalog coverage: (583, 583, [], [])
accepted: 601 catalog and internal keys; composed and assumed lookups agree on presence
missing selected primitive: builtin operation membership mismatch: Process.Exit
precision alias in checker: true
File.Read checker: some ["File.readBytesIn", "File.readText", "File.readTextIn", "File.readBytes", "File.readLines", "File.exists",
 "File.info", "File.listDirectory", "File.walk", "File.canonicalize", "File.openReader", "File.readLine",
 "File.readChunk"]
File.Read completion: some ["File.readBytesIn", "File.readText", "File.readTextIn", "File.readBytes", "File.readLines", "File.exists",
 "File.info", "File.listDirectory", "File.walk", "File.canonicalize", "File.openReader", "File.readLine",
 "File.readChunk"]
Unformed assumed signatures: []
```

正例は `List.sort` に Integer を、`Refinement.check` に Integer から偽の篩付き Integer への型引数を渡した。負例は `List.sort` に Boolean を渡す場合と、`Refinement.check` で篩を外す場合、基の型を Boolean に替える場合である。

`Random.shuffleWith` の対照は「続き（三回目）」の `before`・`after` と `errorFor` を使い、同じ生成器を第一引数、各閉包のリストを第二引数に置く。完成表の仮定側の δ のうち、この名前の応答だけを `some (.err (errorFor ws))` に差し替える。`completed_delta_contract_preserved` は、差替えが型の契約と IO の二条件を満たすことを示す。`completed_shuffleWith_delta_contract_rejected` は、対応する二つの引数への応答の結果を `delta_resolution` に渡し、`"before"` と `"after"` の不等号から契約を否定する。`shuffleWith_failure_steps` はこの違いが二つの `ConfigStep.E_Err` の終端に現れることを示す。

生成名の対照では、`related_outcomes_can_introduce_a_generated_key` が対応する二応答について `OptionalOutcomeAvoid` が失敗する証人を与える。`injected_primitive_is_typed` は、浮動小数点数の篩の生成行の署名を持つ表で `%Predicate.0` が型付きの関数値になることを示す。`injected_key_has_a_step_only_on_one_side` は、一方だけがその署名と応答を持つときの遷移の差を示す。`getBack_returns_injected_type` は、カタログの `%List.getBack` と同じ依存列 `(xs: List[T], index: Integer) → T` をこの関数値の型で具体化し、型付きの呼出しの戻り型を求める。`checked_getBack_can_emit_resolved_primitive` は、表が `%List.getBack` と生成行の二つの署名を持つ場合、両側で同じ `%Predicate.0` を返す δ に差し替えても `CompletedSimulationResponseContract` を満たすことを示す。ここで検査したのは応答の契約と一段の性質である。全前提を具体の受理入力で満たす反例の検査は未実施である。

<details>
<summary>完成表の反例と生成名の遷移の対照で使った補題</summary>

`ThirdResponseBoundary` の補題である。前回の `before`・`after`・`errorFor` を再使用する。`assumedWithErrors` と `deltaWithErrors` は上述のように同じ名前の δ を差し替える。`completed_delta_replacement` は、この名前が合成側にないことから、完成表の δ が後者と一致することを示す。`shuffleWith_outputs_disagree` は `arguments_related` と `errors_differ` を同じ生成器を持つ引数列に拡張する。

```lean
theorem completed_shuffleWith_delta_contract_rejected
    {L : StandardModel.NameLists} {P : Benitoite.Release.Refinement.Program}
    (T : StandardModel.DataTable P) (A : StandardModel.AssumedTable) (generator : Val)
    (noName : (PredicateGeneratedNames.valueNames generator).contains "%Predicate.0" = false)
    (assumed : shuffleWithName ∉ L.composed)
    {sg : PrimSig} (sig : (StandardModel.complete L T A).sig shuffleWithName = some sg)
    (kind : sg.kind = .pure) {reply : Builtins.StatefulResponses} :
    ¬ CompletedSimulationResponseContract P (StandardModel.complete L T (assumedWithErrors A)) reply := by
  intro contract
  have same := completed_delta_replacement T A assumed
  obtain ⟨related, disagree⟩ := shuffleWith_outputs_disagree (StandardModel.complete L T A) generator noName [] [] []
  apply disagree
  have corresponding := contract.delta_resolution (ts := []) (es := []) (rs := [])
    shuffleWith_is_assumed.1 sig kind related
  rw [same] at corresponding
  exact corresponding

/-- 生成名の呼出しは、同じ計算でも署名のない表では進まない。 -/
theorem missing_primitive_cannot_step {P B σ reply q k μ R b ts es rs xs}
    (view : q.view = .app (.prim b ts es rs) xs) (missing : B.sig b = none) :
    ∀ ev after, ¬ ConfigStep P B σ reply (.run q k μ, R) ev after := by
  intro ev after step
  cases step <;> simp_all [State.ResourceIndependent]

theorem injected_key_has_a_step_only_on_one_side {P B D σ reply q μ R xs s v}
    (view : q.view = .app (.prim "%Predicate.0" [] [] []) xs)
    (missing : B.sig "%Predicate.0" = none)
    (sig : D.sig "%Predicate.0" = some s) (kind : s.kind = .pure)
    (response : D.delta "%Predicate.0" [] [] [] xs = some (.val v)) :
    (∀ ev after, ¬ ConfigStep P B σ reply (.run q [] μ, R) ev after) ∧
      ConfigStep P D σ reply (.run q [] μ, R) none (.run (Closure.pure (.ret v)) [] μ, R) := by
  exact ⟨missing_primitive_cannot_step view missing,
    .E_Prim (ts := []) (es := []) (rs := []) (ws := xs) view sig kind (by decide) response⟩
```

</details>

### A-L の出力

<details>
<summary>公理を確かめた名前と結果（69件と追加の対照2件）</summary>

```text
'ThirdResponseBoundary.shuffleWith_delta_contract_rejected' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.completed_shuffleWith_delta_contract_rejected' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.complete_deltaRespectsResolution' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.related_outcomes_can_introduce_a_generated_key' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.missing_primitive_cannot_step' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.injected_key_has_a_step_only_on_one_side' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.injected_primitive_is_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.injected_name_can_preserve_completed_contract' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.injected_name_occurs' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.getBack_returns_injected_type' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.checked_getBack_can_emit_resolved_primitive' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.legacy_program_model' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.legacy_program_targets' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.CompletedSimulationResponseContract' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.former_counterexample_rejected' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.delta_contract_preserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.completed_delta_contract_preserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.shuffleWith_is_assumed' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.shuffleWith_outputs_disagree' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.shuffleWith_failure_steps' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.shuffle_echo_events_related' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.IOResponsesCorrespond' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ReplyRespectsResolution' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.legacyTargets_ioRespectsResolution' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.completeResponses_ioRespectsResolution' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdFullEntry.front_keys_distinct' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdFullEntry.distinct_front_keys_same_reply' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdFullEntry.map_key_uses_explicit_provider' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardSafe.namedFrontBuiltins' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardSafe.front_response_at' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.PureRow.namedFront' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.Primitive.provider_delta_rangesClosed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.standardRangeRules' depends on axioms: [propext]
'Benitoite.Exchange.CheckInput.checkCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_realized' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_basis' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_additions' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_static_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.composedAdmits_spec' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.standardRangeAdmits_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.catalogBuiltins_fields' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdFullEntry.same_program_and_completed_table' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_complete_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_resource_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.catalogCompletion' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.assumeFromCatalog' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.effectOrder' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.completeEffect' does not depend on any axioms
'Benitoite.Release.Refinement.Surface.PredicateSimulation.DeltaRespectsResolution' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.collected_valid_of_formation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.CanonicalBasis' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.standardRangeAdmits' depends on axioms: [propext]
'Benitoite.Exchange.CompletionAgreement.checkIOShape' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.AssumedRowShape' depends on axioms: [propext]
'Benitoite.Exchange.CompletionAgreement.AssumedRowShape.of_fields' depends on axioms: [propext, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.checkAssumedRowShape' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.catalogAdmits_form' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.composedAdmits' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.catalogAssumed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.StaticAssumed.Catalog' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.catalogAssumed_catalog' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.catalogBuiltins' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.catalogBuiltins_effectKinds' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.CatalogFormation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.classifyResource' does not depend on any axioms
'Benitoite.Release.Refinement.StandardModel.sort_admits' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckArguments.normTypeArguments_support' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateAccessorTargets.Resolved.accessor_conditions_of' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateProjection.Table.row_admits_length' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.parsed_valid_of_scoped' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>

### test-audit の作成時の関門

| 問い | 答え |
|---|---|
| 保つ振る舞い | 正規名の実入口がカタログの全資源名を資源として引く。入力の識別子は正規名に写り、資源としては登録されない。 `File.Read` の所属列と閉包を渡す純粋な応答の契約も対照した |
| 失敗する退行 | 入力が参照する資源だけを使うと、`File.Reader` を持つ入力では `File.Writer` が抜ける。カタログ順をそのまま使うと `File.Read` の先頭が違う。旧契約の下では `Random.shuffleWith` の失敗理由の差を受け入れる |
| 既存の検査で届かない理由 | 既存の資源例は識別子41と42を正規化することを検査し、未参照の資源を登録しない表を期待していた。同じ例で全件表の期待に更新した。Rust の `check` は Lean の応答契約を読まないため、反例は Lean で検査した |
| 差し込み口の有無 | 実入口と既存の応答契約を使った。試験専用の引数やフラグは加えていない |

### 編集の範囲の追加

| `formal/Benitoite/Release/Refinement/` 以下のファイル | 理由 |
|---|---|
| `StandardModelCompletion.lean`、`StandardModelSubstitution.lean` | 完成表の所属列の計算を照合でも使う。順序を持つ型の `List.sort` の許容を照合の証明に使う |
| `Surface/CheckArguments.lean`、`Surface/CheckInput.lean`、`Surface/CheckMaterials.lean`、`Surface/CheckOpenArguments.lean`、`Surface/CheckPreparation.lean` | 型引数が持つ有限支持を、閉じた呼出し・開いた呼出し・内部行の追加に沿って移す |
| `Surface/PredicateAccessorTargets.lean`、`Surface/PredicateProjectionValues.lean`、`Surface/PredicateSimulationProjectionValidity.lean` | 実入口が得る宣言と署名の形成から投影の行の適格性を示し、生成行の許容を移す |
| `Surface/PredicateSimulationConfigReplies.lean` | 篩の解決の前後で、仮定側と合成側の純粋な応答の対応を示す |
| `Surface/{CheckExamples,CheckOpenAcceptanceExamples,CheckPredicateExamples,CheckPredicateProgramExamples,CheckPredicateProjectionExamples,OperatorGuideExamples,OperatorInferenceExamples,OperatorPrecisionExamples,PredicateMainExamples}.lean`、`SurfaceCheckedMainExamples.lean` | 既存の例が使う許容の証明へ、型引数の支持の前提を渡す。例の期待は従前のままである |

R50-L.07 の編集先と重なる `Exchange/CompletionAgreement.lean` では、`catalogCompletion`、`assumeFromCatalog`、`staticBuiltins` の形成と照合を使う。同じ核と完成表で二定理を使う箇所では、`Exchange.CheckInput.checkCanonical_basis` の宣言列・内部行と、`checkCanonical_complete_sound`・`checkCanonical_resource_sound` に同じ δ と `reply` を渡す。

標準本体は、基準の既定 import に含まれる束で確かめた。作業末の `work`、全比較、sandbox 外の検査、独立レビューは未実施で、取りまとめの割り当てである。ビルド前の空き容量は 30 GB 以上を確認した。

## 続き（五回目）

基準は `89dde5b5515f2a327f2318c91eb4301744fa87f5` である。

### 応答の契約と実入口

`CompletedSimulationResponseContract.delta_names` は、仮定側の純粋な組込みが正常値を返したとき、実引数のどこにもない組込み名がその値にもないことを要求する。対象の名前の一覧は `StandardModel.deltaNames` である。値に含まれる名前は、IO の `io_names` と同じ定義で調べる。`DeltaNamesPreserved.avoid` は、この条件を `OptionalOutcomeAvoid` の形で読む。型と資源の二定理は親の `CompletedResponseContract` を使う。

`complete_pure_response` は、合成行では `fixed_pure_response`、生成行では `row_delta` と `row_noMint` を使い、仮定側では `delta_resolution` と `delta_names` を使う。`catalog_pure_response` は、生成行を実際の表の lookup から供給する。`Model.builtins` の δ は応答を返さない。`ModelTargets.builtins` と `ModelHttp.builtins` の δ は `ScopeResponse.delta` を読み、既存の `scope_response_noMint` から名前の不在を得る。

`checkCanonical_basis` が保持する `CanonicalBasis.source` に、実入口が用いた `.resolved (.checkedCustom base ranges) rows` の等式と、元の表の七射影の一致を加えた。生成した鍵の署名は元の表にない。`checkCanonical_pure_response` は、生成行のない呼出しについて、解決前の完成表と解決後の完成表で純粋な応答を対応させ、元の正常値における名前の不在を保つ。`checkCanonical_io_responses` は、同じ完成表に `completion_stateful_core` を適用し、完成した応答表に対する `ReplyNamesPreserved` と `ReplyRespectsResolution` を返す。この二つの補題は `checkCanonical` の成功を受け、既存の `CheckPreparation.enabled` を前提に取らない。

01-12 と 07-04 に、両方の正常応答で引数にない名前の不在を保つことを書いた。

### 構成模倣で残る資源表の一致

`ConfigTrace.RelatedReplyForward` の結論は、同じ事象の対応だけでなく、終点で両側の資源表が等しいことも要求する。`IOResponsesCorrespond` が比較するのは結果と対象列である。`Builtins.StatefulResponseContract.io_valid` から非資源 IO が表を保つことを導くには、その呼出しの `BuiltinArgs` が要る。`fixed_tables_of_typed_inputs` は、両側がこの条件を満たす場合に終点の資源表が一致することを確かめる。現在の `InvariantRel` の型付けは解決後の状態に対するものである。

投影の対照では、解決前の取り出しに自由な型変数を型引数として置き、解決後の生成行には閉じた型引数を渡した。`FifthGround.args_rel` はこの二つの閉包を渡す引数列が現行の `Values` で対応することを示す。`raw_not_argument` は、解決前の引数列が閉じていないため `BuiltinArgs` を持てないことを示す。解決後の引数列は閉じている（`ready_ground`）。

`FifthGround.skewed_contract` は、`Random.shuffle` の実行区分と対象の形をカタログの `.io`・`.untargeted` としたとき、この二つの引数列に同じ失敗理由と空の対象列を返し、解決前の引数列に限って資源表を変える応答が、名前の不在を含む `CompletedSimulationResponseContract` を満たすことを示す。`skewed_no_config_reply_forward` は、この二状態が `InvariantRel` を満たすと仮定すると、解決後のどの有限実行でも解決前の一段の終点の資源表に到達できないことを示す。`related_shuffle_states` と `raw_state_avoids_names` で、この二状態の構文上の対応と解決前の生成名の不在も確かめた。`skewed_no_config_reply_forward_at_typed_right` に残る型の前提は解決後の `StateTyE` である。この前提を実入口から到達する具体の状態で満たす検査は未実施である。

実入口から篩の構成模倣への接続は未完了。現在の応答契約と `InvariantRel` を使う証明では、応答を読む解決前の状態にも型付きの引数があることを到達可能性から示すか、解決前の実行と比較する応答の資源表について保証の範囲を定める必要がある。後者は構成模倣の言明に関わるため、この変更に含めていない。

### 検査

`L` は `LAKE_LOCK_DIR=<ロックの包み> <lake-locked> codex-r50` を表す。既定ビルドの上限は `lakefile.toml` の `-M 12288` である。

| 対象 | コマンドと結果 |
|---|---|
| 既定ビルドと旧模型の例 | `L build`。`Build completed successfully (2705 jobs).`、`wait=0s run=156s rc=0`。`sorry` を使う宣言0件 |
| 実入口と前回の反例 | `L env lean -M 12288 <tmp>/Fifth.lean`。`wait=0s run=16s rc=0`。同じ完成表での二定理の適用、全件601鍵、`File.Read` の順、`%List.getBack` の反例の排除と実引数にある名前を返す例、旧模型三つを確認した |
| 資源表の対照 | `L env lean -M 12288 <tmp>/FifthGround.lean`。`wait=0s run=1s rc=0`。新しい契約の下で、対応する引数列で終点の資源表だけが異なる応答を検査した |
| A-L | 上の二つの `env lean` の `#print axioms` を集計。67件と10件。`propext`・`Classical.choice`・`Quot.sound` の範囲。`sorryAx` と許可範囲外は0件 |
| 六入口の受理 | `TMPDIR=<tmp> /usr/bin/time -p python3 -I formal/tests/test_try_exchange.py -v TryExchangeTests.test_six_entries_accept_new_try_information`。`Ran 1 test in 35.114s`、`OK`、終了0 |
| Rust の差分 | `git diff 89dde5b5515f2a327f2318c91eb4301744fa87f5 -- crates/benitoite/src \| grep -E '^[+].*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'`。該当行0 |

### 検査に使った証明と公理の出力

<details>
<summary>前回の δ の差し替えを新しい契約で拒否する証明</summary>

`injectGeneratedResult` は「続き（四回目）」の差し替えを使う。

```lean
theorem completed_getBack_name_contract_rejected {P B reply} :
    ¬ CompletedSimulationResponseContract P (injectGeneratedResult B injectedType) reply := by
  intro contract
  have member : "%List.getBack" ∈ StandardModel.deltaNames := by decide
  have args : ValuesAvoid ["%Predicate.0"] [] := ValuesAvoid.nil _
  have ret : (injectGeneratedResult B injectedType).delta "%List.getBack" [injectedType] [] [] [] =
      some (.val injectedPrimitive) := by simp [injectGeneratedResult]
  have avoid := contract.delta_names ["%Predicate.0"] "%List.getBack" [injectedType] [] [] []
    injectedPrimitive member args ret
  exact avoid "%Predicate.0" (by simp [injectedPrimitive, PredicateGeneratedNames.valueNames]) (by simp)
```

</details>

<details>
<summary>対応する引数列と終点の資源表の対照（FifthGround.lean）</summary>

```lean
import Benitoite.Release.Refinement.Surface.PredicateSimulationConfigReplies
import Benitoite.Release.Refinement.Surface.PredicateSimulationEvents

open Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface
open Benitoite.Release.Refinement.Surface.PredicateSimulation

namespace FifthGround
noncomputable section

def box : ConDecl := ⟨"Demo.Box", 1, [.base .float]⟩

def source : Surface.Program :=
  { defs := fun _ => none
    cons := fun c => if c = "Demo.Box.Box" then some box else none
    accessors := fun f => if f = "Demo.Box.number" then some ("Demo.Box.Box", 0) else none }

def getter : PredicateAccessorTargets.Step :=
  ⟨"Demo.Box.number", "Demo.Box.Box", box, 0, [.tvar 0], .float64⟩

def entry : PredicateRows.Entry := .floating .binary64 .finite

def projection : PredicateProjection.Projection := ⟨1, "Demo.Box", [getter.reference], entry⟩

def rows : PredicateProjection.Table.Rows := [("%Predicate.0", .projected projection)]

def types : List Ty := [.base .float]

def root : Val := .var 0

def get : Comp := .app (.fnRef getter.function getter.types [] []) [root]

def rawBody : Comp := sourceCall (.floating .binary64 .finite) [0] [get]

def readyBody : Comp := .app (.prim "%Predicate.0" types [] []) [root]

def runtime : Tel := .param "x" (.data "Demo.Box" types) (.done (.base .unit) Eff.empty)

def callback (code : Comp) : Val := .closure runtime (.mk Capture.empty code)

def rawArgs := [Val.list [callback rawBody]]

def readyArgs := [Val.list [callback readyBody]]

theorem raw_body_rel : Code source rows rawBody readyBody := by
  have getCode : GetterCode source get root [getter] :=
    .direct (step := getter) (field := .base .float) rfl rfl rfl rfl rfl rfl
  have compiled : ProjectionArguments source root [getter] [get] [.var 0] := .target getCode .nil
  have scalar : ScalarInputs (.floating .binary64 .finite) projection.entry
      (recordFields 1 [0] [.var 0] (.const .unit)) (.var 0) := .floating _ _ _
  exact .projected (key := "%Predicate.0") (projection := projection) (positions := [0])
    (computations := [get]) (symbolic := [.var 0]) (root := root) (steps := [getter])
    (types := types) (target := root) rfl rfl compiled scalar rfl rfl (.var _) (.var _)

theorem args_rel : Values source rows rawArgs readyArgs :=
  .cons (.list (.cons (.closure (.mk (.mk .nil) raw_body_rel)) .nil)) .nil

theorem raw_not_ground : ¬ (Val.list [callback rawBody]).Ground := by
  intro h
  have closed : Comp.ClosedAt 0 1 (get.rename (· + 0)) := h.1.2.2.1
  have rename : (fun n : Nat => n + 0) = id := rfl
  rw [rename, Comp.rename_identity] at closed
  have bad := closed.1.1 (.tvar 0) (by simp [getter])
  exact (by simpa [Ty.WF] using bad)

theorem ready_ground : (Val.list [callback readyBody]).Ground := by
  simp [Val.Ground, Val.ClosedAt, Val.ClosedList, callback, readyBody, types, root, runtime,
    Capture.empty, Capture.values, Closure.ClosedAt, Capture.Closed, captureSlotsClosed,
    Comp.ClosedAt, Ty.WF, Ty.WFList, Tel.WF, Eff.WF, Eff.Canonical, Eff.norm,
    Benitoite.Release.Order.sortUnique, Eff.empty, telBinders]

theorem raw_not_argument {P B Ψ b sg ts es rs a e} : ¬ BuiltinArgs P B Ψ b sg ts es rs rawArgs a e := by
  intro typed
  exact raw_not_ground (typed.ground _ List.mem_cons_self)

def nextResource (ws : List Val) (R : ResourceState) : ResourceState := by
  classical
  exact if ws = rawArgs then R.set 0 ⟨.opaque "File.Reader" 0, .open, .reader⟩ else R

def skewed (reply : Builtins.StatefulResponses) : Builtins.StatefulResponses :=
  {reply with ioResponse := fun b ts es ws R out obs after =>
    if b = "Random.shuffle" then out = .err "stopped" ∧ obs = [] ∧ after = nextResource ws R
    else reply.ioResponse b ts es ws R out obs after}

theorem skewed_contract {P B reply} (old : CompletedSimulationResponseContract P B reply)
    (profile : ∀ sg, B.sig "Random.shuffle" = some sg →
      sg.kind = .io ∧ ∀ ws, sg.shapeAt ws = .untargeted) :
    CompletedSimulationResponseContract P B (skewed reply) := by
  refine ⟨⟨⟨⟨old.resource_exists, old.resource_valid, ?_, ?_, old.release_exists, old.release_valid⟩,
    old.delta_typed, old.delta_ranges⟩, ?_⟩, ?_, old.delta_resolution, old.delta_names⟩
  · intro Ψ b sg ts es rs ws a e R mem found kind typed wf
    by_cases name : b = "Random.shuffle"
    · exact ⟨.err "stopped", [], nextResource ws R, by simp [skewed, name]⟩
    · obtain ⟨out, targets, after, resp⟩ := old.io_exists Ψ b sg ts es rs ws a e R mem found kind typed wf
      exact ⟨out, targets, after, by simpa [skewed, name] using resp⟩
  · intro Ψ b sg ts es rs ws a e R out obs R' mem found typed wf actual
    by_cases name : b = "Random.shuffle"
    · subst b
      have notRaw : ws ≠ rawArgs := fun same => raw_not_argument (same ▸ typed)
      have resp : out = .err "stopped" ∧ obs = [] ∧ R' = R := by
        simpa [skewed, nextResource, notRaw] using actual
      obtain ⟨rfl, rfl, rfl⟩ := resp
      have properties := profile sg found
      refine ⟨.inl ⟨properties.1, by intro n diff; cases diff⟩,
        trivial, fun _ _ _ => trivial, ?_, ?_, wf, ?_⟩
      · intro v closed eq; cases eq
      · rw [properties.2]; rfl
      · rfl
    · exact old.io_valid Ψ b sg ts es rs ws a e R out obs R' mem found typed wf
        (by simpa [skewed, name] using actual)
  · intro keys b ts es ws R v obs R' mem avoid actual
    by_cases name : b = "Random.shuffle"
    · simp [skewed, name] at actual
    · exact old.io_names keys b ts es ws R v obs R' mem avoid (by simpa [skewed, name] using actual)
  · intro prog projections b ts es xs ys R mem related
    by_cases name : b = "Random.shuffle"
    · simp only [skewed, name, ite_true]
      constructor <;> intro out obs after resp
      · exact ⟨out, nextResource ys R, .refl _, resp.1, resp.2.1, rfl⟩
      · exact ⟨out, nextResource xs R, .refl _, resp.1, resp.2.1, rfl⟩
    · simpa only [skewed, ite_eq_right name] using old.io_resolution (ts := ts) (es := es) (R := R) mem related

private theorem ready_is_not_raw : readyArgs ≠ rawArgs := by
  intro same
  exact raw_not_ground ((List.cons.inj same).1 ▸ ready_ground)

private theorem raw_resource_changed : nextResource rawArgs ResourceState.empty ≠ ResourceState.empty := by
  intro same
  have point := congrFun same 0
  simp [nextResource, ResourceState.set, ResourceState.empty] at point

theorem skewed_completed_io {P B reply} (old : CompletedSimulationResponseContract P B reply)
    (profile : ∀ sg, B.sig "Random.shuffle" = some sg → sg.kind = .io ∧ ∀ ws, sg.shapeAt ws = .untargeted)
    (ts : List Ty) :
    CompletedSimulationResponseContract P B (skewed reply) ∧
    (skewed reply).ioResponse "Random.shuffle" ts [] rawArgs ResourceState.empty (.err "stopped") []
      (nextResource rawArgs ResourceState.empty) ∧
    ¬ ∃ out obs, (skewed reply).ioResponse "Random.shuffle" ts [] readyArgs ResourceState.empty
      out obs (nextResource rawArgs ResourceState.empty) := by
  refine ⟨skewed_contract old profile, by simp [skewed], ?_⟩
  intro h
  obtain ⟨_, _, _, _, same⟩ := h
  apply raw_resource_changed
  simpa [nextResource, ready_is_not_raw] using same

private theorem skewed_ready_step {P B σ reply μ sg ts} {q : Closure}
    (sig : B.sig "Random.shuffle" = some sg) (kind : sg.kind = .io)
    (view : q.view = .app (.prim "Random.shuffle" ts [] []) readyArgs)
    {label last} (step : ConfigStep P B σ (skewed reply) (.run q [] μ, ResourceState.empty) label last) :
    last = (.error ["stopped"] [] μ, ResourceState.empty) := by
  cases step <;> simp_all [State.ResourceIndependent, PrimKind.Internal, skewed, nextResource, ready_is_not_raw]
  cases ‹SplitAt _ [] _ _ _ _›
  simp_all

private theorem terminal_error_no_step {P B σ reply μ label next R} :
    ¬ ConfigStep P B σ reply (.error ["stopped"] [] μ, R) label next := by
  intro step
  cases step with
  | E_Ordinary _ step => cases step

theorem skewed_ready_trace {P B σ reply μ sg ts} {q : Closure}
    (sig : B.sig "Random.shuffle" = some sg) (kind : sg.kind = .io)
    (view : q.view = .app (.prim "Random.shuffle" ts [] []) readyArgs)
    {events last} (steps : ConfigSteps P B σ (skewed reply) (.run q [] μ, ResourceState.empty) events last) :
    last.resources = ResourceState.empty := by
  cases steps with
  | nil => rfl
  | cons step rest =>
    rw [skewed_ready_step sig kind view step] at rest
    cases rest with
    | nil => rfl
    | cons step _ => exact (terminal_error_no_step step).elim

/-- この対応する二状態を不変条件に含めると、応答段で終点の資源表を一致させられない。 -/
theorem skewed_no_config_reply_forward {P Q B D σ effect reply μ sg ts} {q r : Closure}
    (sigLeft : B.sig "Random.shuffle" = some sg) (sigRight : D.sig "Random.shuffle" = some sg)
    (kind : sg.kind = .io)
    (left : q.view = .app (.prim "Random.shuffle" ts [] []) rawArgs)
    (right : r.view = .app (.prim "Random.shuffle" ts [] []) readyArgs)
    (related : InvariantRel source rows Q D σ effect (.run q [] μ) (.run r [] μ)) :
    ¬ ConfigTrace.RelatedReplyForward (EventsRel source rows) P B Q D σ (skewed reply) (skewed reply)
      (InvariantRel source rows Q D σ effect) (ResourceWF Q D) := by
  intro forward
  have reads : State.ReadsReply B (.run q [] μ) := by
    simp [State.ReadsReply, left, sigLeft, kind, NoHandler]
  have own : ConfigStep P B σ (skewed reply) (.run q [] μ, ResourceState.empty)
      (some (.io "Random.shuffle" rawArgs (.err "stopped") []))
      (.error ["stopped"] [] μ, nextResource rawArgs ResourceState.empty) :=
    .E_IOErr (ts := ts) (es := []) (rs := []) (ws := rawArgs) left sigLeft (.inl kind)
      (by simp [NoHandler]) (by simp [skewed])
  obtain ⟨_, _, _, steps, _, eq, _⟩ := forward related (ResourceWF.empty Q D) reads own
  exact raw_resource_changed (eq.trans (skewed_ready_trace sigRight kind right steps))

def shuffleCall (ts : List Ty) (ws : List Val) : Closure :=
  .mk Capture.empty (.app (.prim "Random.shuffle" ts [] []) ws)

theorem related_shuffle_states (ts : List Ty) :
    StateRel source rows (.run (shuffleCall ts rawArgs) [] Store.empty)
      (.run (shuffleCall ts readyArgs) [] Store.empty) :=
  .run (.mk (.mk .nil) (.app (.primitive _ _ _ _) args_rel)) .nil (StoreRel.empty _ _)

theorem raw_state_avoids_names (ts : List Ty) :
    NoGeneratedKeys rows (.run (shuffleCall ts rawArgs) [] Store.empty) := by
  refine ⟨?_, by simp [ContAvoid], StoreAvoid.empty _⟩
  change NamesAvoid ["%Predicate.0"] (PredicateGeneratedNames.closureNames (shuffleCall ts rawArgs))
  have names : PredicateGeneratedNames.closureNames (shuffleCall ts rawArgs) =
      ["Random.shuffle", "Float.isFinite"] := by with_unfolding_all rfl
  rw [names]
  simp [NamesAvoid]

theorem skewed_no_config_reply_forward_at_typed_right {P Q B D σ effect reply sg}
    (ts : List Ty) (sigLeft : B.sig "Random.shuffle" = some sg) (sigRight : D.sig "Random.shuffle" = some sg)
    (kind : sg.kind = .io)
    (typed : StateTyE Q D σ effect (.run (shuffleCall ts readyArgs) [] Store.empty)) :
    ¬ ConfigTrace.RelatedReplyForward (EventsRel source rows) P B Q D σ (skewed reply) (skewed reply)
      (InvariantRel source rows Q D σ effect) (ResourceWF Q D) := by
  apply skewed_no_config_reply_forward (ts := ts.map Capture.empty.closeTy) sigLeft sigRight kind ?_ ?_
    ⟨related_shuffle_states ts, raw_state_avoids_names ts, typed⟩ <;> rfl

#print axioms skewed_no_config_reply_forward_at_typed_right
#print axioms related_shuffle_states
#print axioms raw_state_avoids_names
#print axioms skewed_no_config_reply_forward
#print axioms skewed_contract
#print axioms skewed_completed_io

#print axioms args_rel
#print axioms raw_not_ground
#print axioms ready_ground
#print axioms raw_not_argument

end
end FifthGround
```

</details>

<details>
<summary>新しい補題と主な定理の公理の出力</summary>

```text
'ThirdResponseBoundary.configuration_cannot_match_final_table' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.legacyHttp_deltaNamesPreserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.fixed_tables_of_typed_inputs' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.completed_getBack_name_contract_rejected' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.echo_names' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.legacyModel_deltaNamesPreserved' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.legacyTargets_deltaNamesPreserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'ThirdResponseBoundary.related_io_does_not_identify_tables' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_complete_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_resource_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.CanonicalBasis.source' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_pure_response' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_io_responses' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.catalog_pure_response' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CompletionAgreement.catalog_without_row' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.DeltaNamesPreserved' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.complete_pure_response' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.CompletedSimulationResponseContract.delta_names' depends on axioms: [propext, Classical.choice, Quot.sound]
'FifthGround.skewed_no_config_reply_forward_at_typed_right' depends on axioms: [propext, Classical.choice, Quot.sound]
'FifthGround.related_shuffle_states' depends on axioms: [propext, Classical.choice, Quot.sound]
'FifthGround.raw_state_avoids_names' depends on axioms: [propext, Classical.choice, Quot.sound]
'FifthGround.skewed_no_config_reply_forward' depends on axioms: [propext, Classical.choice, Quot.sound]
'FifthGround.skewed_contract' depends on axioms: [propext, Classical.choice, Quot.sound]
'FifthGround.skewed_completed_io' depends on axioms: [propext, Classical.choice, Quot.sound]
'FifthGround.args_rel' depends on axioms: [propext, Classical.choice, Quot.sound]
'FifthGround.raw_not_ground' depends on axioms: [propext, Classical.choice, Quot.sound]
'FifthGround.ready_ground' depends on axioms: [propext, Classical.choice, Quot.sound]
'FifthGround.raw_not_argument' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>

### test-audit の作成時の関門

| 問い | 答え |
|---|---|
| 保つ振る舞い | 実引数にない生成名を正常な応答に出す δ を拒み、実引数にある名前は返せる |
| 失敗する退行 | `%List.getBack` が実引数にない `%Predicate.0` を返しても、結果の対応だけで契約を満たしたとする変更 |
| 既存の検査で届かない理由 | 既存の Rust の試験は Lean の信頼条件を検査しない。前回は結果の対応と型・適格性を保つ差し替えを確認したため、その同じ応答を新しい欄に当てた |
| 差し込み口の有無 | Lean の応答契約に対照の関係を与えた。処理系にも実入口にも試験専用の欄は追加していない |

### 編集の範囲の追加

`formal/Benitoite/Release/Refinement/Surface/PredicateSimulationConfigReplies.lean` に応答の契約と、固定した合成行・生成行の証明との接続を置いた。`Exchange/CompletionAgreement.lean` にはカタログで完成した二表の応答の対応、`Exchange/CheckInput.lean` には実入口からの適用を置いた。R50-L.07 が使う `checkCanonical_complete_sound` と `checkCanonical_resource_sound` の言明は従前のままである。作業末の `work`、全比較、sandbox 外の検査、独立レビューは未実施で、取りまとめの割り当てである。


## 続き（六回目）

基準は `c5730f1eaa502a11851d59f2f4f5f1cce0b38805`。

### 両側の保存と、実入口で成立しない前提

`ConfigTrace.TypedLift` に、状態の対応、資源表の等号、両側の `ConfigTyE` を置いた。`ConfigTyE` は状態の型付けと `ResourceWF` の組である。`TypedLift.step_preserved` は、元の一段に `ConfigTyE.step_preserved`、解決後の有限列に `ConfigTyE.steps_preserved` を当て、対応する終点に両側の条件を与える。

`IOResponsesCorrespond.nonresource` は、既存の応答の対応、双方の `BuiltinArgs` と始点の `ResourceWF` を使う。非資源 IO について双方の `io_valid` が終点の資源表を始点と等しくするため、もとの応答に対応する応答を同じ資源表の終点で選べる。前回の `Random.shuffle` の対照に `TypedLift` を当てると、元の構成の型付けから `StateTyE.builtin_args` が元の引数列の `BuiltinArgs` を与え、前回の `raw_not_argument` と矛盾する（`FifthGround.counter_excluded_under_typed_lift`）。応答の契約への仮定の追加はない。

実入口の受理からこの不変条件を作るには、保存を当てるために元の核 `P₀` の `P₀.WellTyped B₀` が要る。`B₀` は正規鍵のカタログから内部行を足さずに作った完成表である。`CanonicalBasis.source` は `.resolved (.checkedCustom base ranges) rows` の元の表と静的な欄の一致を与える。受理が与える核の型付けは、内部行を使って解決した定義に対するものである。

`Float.isFinite(0.0)` を本体とし、結果型を `{ b : Boolean | b = true }` とする定義を `checkCanonical` に与えた。実入口は `%Predicate.0` を使う本体を受理する。元の本体をカタログの表でそのまま検査すると、結果型の箇所で拒否する。宣言的な型付けでも、元の `Float.isFinite` の公開署名が与える結果型は `Boolean` である。本体が宣言した篩で型付けできるなら、`Boolean` から `b = true` への含意が必要になる。`b = false` でこの含意が成り立たないことを `Entails.sound` を使って示した。内部行を持たない完成表の公開署名を使うすべての場合に、元の定義を含む核は `WellTyped` を満たせない。

この受理例があるため、現在の元の核と完成表のままでは、受理から両側の保存を始めるという手順を完了できない。空の資源表は双方で `ResourceWF.empty` を満たす。残るのは元の本体の型付けである。既存の受理範囲に対して証明を続けるには、元の公開呼出しにも篩の証拠を与える型付けか、模倣で比較する元の核の定め方を決める必要がある。実入口への構成模倣の接続は未完了である。

### R50-L.07 への署名

両定理の完全名は `Benitoite.Exchange.CheckInput.checkCanonical_complete_sound` と `Benitoite.Exchange.CheckInput.checkCanonical_resource_sound`。両方に同じ `accepted : checkCanonical input b s operators = .ok entry`、`delta`、`reply : Builtins.StatefulResponses` を渡す。資源の定理には `σ : PathEnv` も渡す。

```lean
let p := entry.val
let basis := checkCanonical_basis accepted
let L := (CompletionAgreement.completeStatic basis.assumed basis.rows).1
let P := linkProgram (StandardModel.program p.materials.program.externals) p.input.opPrim p.materials.program
let A := CompletionAgreement.assumeFromCatalog basis.assumed basis.rows delta reply
let B := StandardModel.complete L basis.data A
```

| 定理 | 上記の同じ `P` と `B` に対する言明 |
|---|---|
| `checkCanonical_complete_sound` | `CompletedResponseContract P B reply → P.WellFormed ∧ P.WellTyped B ∧ P.EffectsOk B ∧ B.CoreAssumptions P ∧ B.TargetAgreement P ∧ CheckAccept.Accepted p.accept p.input p.materials.program` |
| `checkCanonical_resource_sound` | `CompletedResponseContract P B reply → ProgramGuarantees P B σ (StandardModel.completeResponses L basis.data A reply)` |

`same_program_and_completed_table` で、同じ `CompletedResponseContract` を使う一つの証明にこの二定理を適用した。構成模倣の `TypedLift` は両定理の前提に入らない。07-04 に、表層の系が使う構成の `ProgramGuarantees`、旧模型が使う `LegacyProgramGuarantees`、両側の保存補題の前提を記した。

### 編集の範囲の追加

| ファイル | 変更 |
|---|---|
| `formal/Benitoite/Release/Refinement/Surface/PredicateSimulationConfig.lean` | 両側の構成の型付けと資源表の整形式を含む関係と、その保存 |
| `formal/Benitoite/Release/Refinement/Surface/PredicateSimulationConfigReplies.lean` | 型付き引数に対する非資源 IO の終点の資源表の一致 |
| `docs/design/07-quality/07-04-formal-semantics.md` | 表層の系が使う保証と、構成模倣の補題の適用範囲 |

### test-audit の作成時の関門

| 問い | 答え |
|---|---|
| 保つ振る舞い | `Float.isFinite(0.0)` の内部行から結果の篩を得る入力を受理する。型付きの非資源 IO は資源表を保つ |
| 失敗する退行 | 解決後の受理から元の公開行にも同じ結果型を与えられると扱う変更、または解決前の引数が型付けできない対照を両側の型付きの構成に含める変更 |
| 既存の検査で届かない理由 | 前回の対照は解決後だけを型付けした。既存の実入口の正例は、受理と内部行の型付けを確かめる |
| 差し込み口の有無 | 一時の Lean ファイルで実入口と型付けの規則を使った。試験専用の入口は追加していない |


### 局所の検査と A-L

`<lock-env>` は `LAKE_LOCK_DIR` に指定の共有ロックの配置を渡す。`<scratch>` はこの単位用の一時ディレクトリを指す。`build` の `-M 12288` は `formal/lakefile.toml` の `moreLeanArgs` から渡した。

| 対象 | 実行と結果 |
|---|---|
| 両側の保存と型付き非資源 IO | `<lock-env> <lake-locked> codex-r50 build Benitoite.Release.Refinement.Surface.PredicateSimulationConfigReplies`。`Build completed successfully (1119 jobs).`、終了 0 |
| 受理と元の型付けの対照、L.07 の二定理の同時適用、A-L | `<lock-env> <lake-locked> codex-r50 env lean -M 12288 <scratch>/EntryAndAxioms.lean`。終了 0、実行 10 秒。出力は下記 |
| 前回の対照を両側の型付けで排除 | `<lock-env> <lake-locked> codex-r50 env lean -M 12288 <scratch>/TypedCounter.lean`。終了 0、実行 1 秒。`FifthGround.counter_excluded_under_typed_lift` の公理は下記 |
| Lean の既定 build と `sorry` | `<lock-env> <lake-locked> codex-r50 build`。`Build completed successfully (2705 jobs).`、終了 0、実行 156 秒、ロック待ち 0 秒。`sorry` を使った宣言の警告と `sorryAx` は 0 件。指定されたライブラリ検索ディレクトリが存在しないという既存のリンカ警告あり |
| corpus 19 の六入口 | `TMPDIR=<scratch> python3 -I formal/tests/test_try_exchange.py -v TryExchangeTests.test_six_entries_accept_new_try_information`。`Ran 1 test in 31.597s`、`OK`。六入口に対する既存の件数・不一致の期待を全て満たした |
| 差分の空白と Rust の追加行 | `git diff --check c5730f1eaa502a11851d59f2f4f5f1cce0b38805` は出力なし。`git diff c5730f1eaa502a11851d59f2f4f5f1cce0b38805 -- crates/benitoite/src` は空で、指定の `unwrap`・`expect`・整数キャストの抽出は 0 行 |

作業末の `work`、全比較、sandbox 外の試験、独立レビューは未実施。Rust のファイルと 01-12 の例のコードは変更していない。

```text
original body calls Float.isFinite(0) and requires the result true
{ path := [0, 0, 1],
  reason := "type or certificate check failed",
  kind := Benitoite.Release.Refinement.Surface.Check.ErrorKind.rejected }
checkCanonical accepted with %Predicate.0
```

<details>
<summary>A-L の公理の出力</summary>

```text
'SixthOriginal.actual_original_table_not_well_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'SixthOriginal.original_completed_program_not_well_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'SixthOriginal.original_program_not_well_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'SixthOriginal.public_finite_has_no_result_type' depends on axioms: [propext, Classical.choice, Quot.sound]
'SixthOriginal.original_definition_not_well_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'SixthOriginal.old_completed_signature' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.TypedLift' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.TypedLift.step_preserved' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.IOResponsesCorrespond.nonresource' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_complete_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_resource_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'SixthHandoff.same_program_and_completed_table' depends on axioms: [propext, Classical.choice, Quot.sound]
'FifthGround.counter_excluded_under_typed_lift' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>

<details>
<summary>受理、元の型付けの対照、二定理の同時適用の再現</summary>

`EntryAndAxioms.lean` の内容。

```lean
import Benitoite.Exchange.CheckInput
import Benitoite.Release.Refinement.LogicSound
import Benitoite.Release.Refinement.ReferenceCalls

namespace SixthOriginal
open Benitoite.Release.Refinement
open Benitoite.Release.Refinement.Surface
noncomputable section

def predicate : Pred := .compare .boolean .eq (.var 0) (.boolean true)
def result : Ty := .refined (.base .boolean) predicate
def publicAPI : PredicateResponse.API := .floating .binary64 .finite
def inputValue : Val := .const (.float64 0)
def rawCode : Comp := .app (.prim "Float.isFinite" [] [] []) [inputValue]

private theorem bool_cannot_imply_result {P : Benitoite.Release.Refinement.Program} :
    ¬ Ty.LeQ P [] [] (.base .boolean) result := by
  intro narrowed
  have present : predicate ∈ result.assume := by
    simp [result, predicate, Ty.assume, Ty.core, Ty.carrierFacts, Ty.refinementPredicates, Pred.conjuncts]
  have entail : Entails [] predicate := by
    simpa [Ty.assume, Ty.core, Ty.carrierFacts, Ty.refinementPredicates, Ctx.facts] using narrowed.assume predicate present
  have semantic := entail.sound (fun _ => some (.boolean false)) (by intro q absent; cases absent)
  have impossible : predicate.interpret (fun _ => some (.boolean false)) = false := by decide
  rw [impossible] at semantic
  cases semantic

theorem public_finite_has_no_result_type {P : Benitoite.Release.Refinement.Program} {B Ψ R effect locals}
    (sig : B.sig "Float.isFinite" = some publicAPI.signature) :
    ¬ HasTypeCQ P B Ψ Benitoite.Release.Qempty [] [] [] R rawCode result effect locals := by
  intro typed
  have ground : ∀ w ∈ [inputValue], w.Ground := by
    intro w member
    rw [List.mem_singleton.mp member]
    trivial
  obtain ⟨_, _, args, le, _⟩ := typed.primitive_call (ts := []) (es := []) (rs := []) ground rfl sig
  have applied := args.arguments
  change HasTypeTelArgsQ P B Ψ Benitoite.Release.Qempty [] [] [] [inputValue]
    (instantiatedTel (Tel.instR [] publicAPI.signature.tel) [] []) _ _ at applied
  rw [PredicateResponse.instantiated] at applied
  change HasTypeTelArgsQ P B Ψ Benitoite.Release.Qempty [] [] [] [inputValue]
    (.param "x" (.base .float) (.done (.base .boolean) Eff.empty)) _ _ at applied
  cases applied with
  | param _ _ tail =>
    have opened : Tel.bind (Tel.argumentsEnv inputValue) (.done (.base .boolean) Eff.empty) =
        .done (.base .boolean) Eff.empty := by
      simp [Tel.bind, Tel.rawBind, Ty.rawBind, Tel.norm, Ty.norm, Eff.rawBind, Eff.empty, Eff.norm,
        rowFails, Tel.argumentsEnv, valEnv, substAtoms_nil, instAtoms_nil]
    rw [opened] at tail
    cases tail
    exact bool_cannot_imply_result le

def originalDef : Benitoite.Release.Refinement.Def :=
  { tparams := [], neffs := 0, names := [], params := [], ret := result, eff := Eff.empty, body := rawCode }

private theorem original_q : QTel originalDef.tel = Benitoite.Release.Qempty := by
  funext i
  simp [originalDef, Def.tel, signatureTel, QTel, QTy, QTys, QEff, Benitoite.Release.Qempty, result, Eff.empty]

theorem original_definition_not_well_typed {P : Benitoite.Release.Refinement.Program} {B : Builtins}
    (sig : B.sig "Float.isFinite" = some publicAPI.signature) : ¬ originalDef.WellTyped P B := by
  intro typed
  have shape := typed.2.2.2.instR (by simp [RangesFit] : RangesFit [] [])
  simp only [Comp.instR_nil] at shape
  change TelBodyTy P B StoreTy.empty (QTel originalDef.tel) [] [] [] (.done result Eff.empty) rawCode at shape
  rw [original_q] at shape
  cases shape with
  | done call => exact public_finite_has_no_result_type sig call

theorem old_completed_signature {P : Benitoite.Release.Refinement.Program} (T : StandardModel.DataTable P) (A : StandardModel.AssumedTable) :
    (StandardModel.complete StandardModel.nameLists T A).sig "Float.isFinite" = some publicAPI.signature := by
  have composed : "Float.isFinite" ∈ StandardModel.nameLists.composed := by decide
  change (if "Float.isFinite" ∈ StandardModel.nameLists.composed then T.base.sig "Float.isFinite"
    else if "Float.isFinite" ∈ StandardModel.nameLists.assumed then A.sig "Float.isFinite" else none) = _
  rw [ite_eq_left composed]
  rfl

theorem original_program_not_well_typed {P : Benitoite.Release.Refinement.Program} {B : Builtins}
    (found : P.defs "fn:0" = some originalDef) (sig : B.sig "Float.isFinite" = some publicAPI.signature) :
    ¬ P.WellTyped B :=
  fun typed => original_definition_not_well_typed sig (typed.defs _ _ found)

theorem original_completed_program_not_well_typed {P : Benitoite.Release.Refinement.Program}
    (T : StandardModel.DataTable P) (A : StandardModel.AssumedTable)
    (found : P.defs "fn:0" = some originalDef) :
    ¬ P.WellTyped (StandardModel.complete StandardModel.nameLists T A) :=
  original_program_not_well_typed found (old_completed_signature T A)

theorem actual_original_table_not_well_typed {P Q : Benitoite.Release.Refinement.Program}
    (S : Benitoite.Exchange.CompletionAgreement.StaticAssumed) (T : StandardModel.DataTable Q)
    (A : StandardModel.AssumedTable) (found : P.defs "fn:0" = some originalDef) :
    ¬ P.WellTyped (StandardModel.complete (Benitoite.Exchange.CompletionAgreement.completeStatic S []).1 T A) := by
  apply original_program_not_well_typed found
  change (StandardModel.complete StandardModel.nameLists T A).sig "Float.isFinite" = some publicAPI.signature
  exact old_completed_signature T A

#print axioms actual_original_table_not_well_typed
#print axioms original_completed_program_not_well_typed
#print axioms original_program_not_well_typed
#print axioms public_finite_has_no_result_type
#print axioms original_definition_not_well_typed
#print axioms old_completed_signature

end
end SixthOriginal

namespace SixthHandoff
open Benitoite.Exchange
open Benitoite.Release.Refinement
open Benitoite.Release.Refinement.Surface.PredicateSimulation
#print axioms ConfigTrace.TypedLift
#print axioms ConfigTrace.TypedLift.step_preserved
#print axioms IOResponsesCorrespond.nonresource
#print axioms Benitoite.Exchange.CheckInput.checkCanonical_complete_sound
#print axioms Benitoite.Exchange.CheckInput.checkCanonical_resource_sound
#check Benitoite.Exchange.CheckInput.checkCanonical_complete_sound
#check Benitoite.Exchange.CheckInput.checkCanonical_resource_sound

open Benitoite.Release.Refinement.Surface in
theorem same_program_and_completed_table {input b s operators entry}
    (accepted : CheckInput.checkCanonical input b s operators = .ok entry)
    (delta : Benitoite.Release.PrimName → List Benitoite.Release.Refinement.Ty →
      List Benitoite.Release.Refinement.Eff → List RangeExpr → List Benitoite.Release.Refinement.Val → Option Outcome)
    (reply : Builtins.StatefulResponses) (σ : PathEnv) :
    let p := entry.val
    let basis := CheckInput.checkCanonical_basis accepted
    let L := (CompletionAgreement.completeStatic basis.assumed basis.rows).1
    let P := linkProgram (StandardModel.program p.materials.program.externals) p.input.opPrim p.materials.program
    let A := CompletionAgreement.assumeFromCatalog basis.assumed basis.rows delta reply
    let B := StandardModel.complete L basis.data A
    CompletedResponseContract P B reply →
      (P.WellTyped B ∧ B.CoreAssumptions P ∧ B.TargetAgreement P) ∧
      ProgramGuarantees P B σ (StandardModel.completeResponses L basis.data A reply) := by
  intro p basis L P A B responses
  obtain ⟨_, typed, _, core, target, _⟩ := CheckInput.checkCanonical_complete_sound accepted delta reply responses
  exact ⟨⟨typed, core, target⟩, CheckInput.checkCanonical_resource_sound accepted delta reply σ responses⟩

#print axioms same_program_and_completed_table
#print axioms CheckInput.checkCanonical_complete_sound
#print axioms CheckInput.checkCanonical_resource_sound
end SixthHandoff

open Lean (Json)
namespace SixthEntry
open Benitoite.Exchange
open Benitoite.Release.Refinement (Pred)

def exactTrue : Pred := .compare .boolean .eq (.var 0) (.boolean true)

def call (arg : Expr) : Expr := .call (.primName "Float.isFinite" [] [] []) [some "x"] [0] [arg]

def input (params : List (String × Ty)) (ret : Ty) (body : Block) : Input :=
  let header : Header := {
    tparams := [], neffs := 0, effParams := [], names := params.map Prod.fst,
    params := params.map Prod.snd, ret, eff := [] }
  let surface : SurfaceDef := {
    package := "root", coverageView := [], header, body, dictParams := [],
    implementation := none, method := none, supers := [] }
  let core : CoreDef := { header, body := .ret (.const .unit), lambdaEffects := [], supers := [] }
  { group := "closure", name := "probe", excluded := [], dataTypes := [], constants := [],
    ops := [], effects := [], primOps := [], classes := [], impls := [],
    scopeAcceptance := Json.null, issuerEffects := [], handlerObservations := [],
    definitions := [⟨"probe (fn:0)", Json.mkObj [], .inScope surface core⟩] }

def finiteSig : BuiltinEntry :=
  {
    name := "Float.isFinite", names := ["x"], params := [.base "Float"], ret := .base "Boolean",
    kind := "pure", opEff := none, eff := [], tparams := [], neffs := 0, effParams := [],
    classConstraints := [], unconvertibleTypes := [], rkinds := [], shape := .untargeted }

def builtins : BuiltinInput :=
  { group := "closure", name := "probe", prims := [finiteSig], effects := [], resources := [], dataDecls := [], summaries := [],
    statePure := [], supplementalData := [], supplementalPrims := [], effKinds := [], valKinds := [],
    admitsR := [], valContents := [] }

def std : CheckInput.StdlibInput := { group := "closure", name := "probe", functions := [], impls := [] }

def constantInput := input [] (.refined (.base "Boolean") exactTrue) (.last (call (.literal (.float 0))))

def mainInput : Input :=
  let body := Block.discard (.call (.funName "fn:0" [] [] []) [] [] []) (.last (.literal .unit))
  let main := input [] (.base "Unit") body
  let definitions := main.definitions.map fun item => { item with name := "main (fn:1)" }
  { constantInput with definitions := constantInput.definitions ++ definitions }

def checkConstant : IO Unit := do
  let original ← IO.ofExcept (CheckInput.prepareParts mainInput builtins std [])
  let resolved ← IO.ofExcept (CheckInput.checkCanonical mainInput builtins std [])
  let .resolved builtinSource _ := resolved.val.input.builtinSource | throw (IO.userError "expected resolved input")
  let q := { original.materials.input original.base with builtinSource }
  let p := original.materials.program
  let P := Benitoite.Release.Refinement.Surface.linkProgram
    (Benitoite.Release.Refinement.StandardModel.program []) q.opPrim p
  let some originalDefinition := P.defs "fn:0" | throw (IO.userError "missing original definition")
  match originalDefinition.tparams, originalDefinition.neffs, originalDefinition.names, originalDefinition.params,
      originalDefinition.rkinds, originalDefinition.ret, originalDefinition.body with
  | [], 0, [], [], [], .refined (.base .boolean) (.compare .boolean .eq (.var 0) (.boolean true)),
      .app (.prim "Float.isFinite" [] [] []) [.const (.float64 0)] =>
    IO.println "original body calls Float.isFinite(0) and requires the result true"
  | _, _, _, _, _, _, _ => throw (IO.userError "original definition differs")
  match Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted q original.accept p with
  | .ok () => throw (IO.userError "original definition was accepted without resolution")
  | .error (.typing error) => IO.println (reprStr error)
  | .error message => throw (IO.userError s!"unexpected rejection: {reprStr message}")
  let p := resolved.val.materials.program
  let some d := p.defs "fn:0" | throw (IO.userError "missing prepared definition")
  match Benitoite.Release.Refinement.Surface.desugarBlock resolved.val.input.opPrim .tail d.body with
  | .app (.prim "%Predicate.0" [] [] []) [.const (.float64 0)] =>
    IO.println "checkCanonical accepted with %Predicate.0"
  | _ => throw (IO.userError "wrong prepared body")

#eval checkConstant

end SixthEntry
```

</details>

<details>
<summary>前回の対照が両側の型付けと矛盾することの再現</summary>

前回の `FifthGround` の再現コードで `noncomputable section` を閉じる `end` の前に次を加え、`TypedCounter.lean` として検査する。

```lean
theorem counter_excluded_under_typed_lift {P Q B D σ e f sg} (ts : List Ty)
    (initial : ConfigTrace.TypedLift (StateRel source rows) P B Q D σ e f
      (.run (shuffleCall ts rawArgs) [] Store.empty, ResourceState.empty)
      (.run (shuffleCall ts readyArgs) [] Store.empty, ResourceState.empty))
    (hP : P.WellFormed) (hPB : P.WellTyped B) (hB : B.CoreAssumptions P)
    (hsig : B.sig "Random.shuffle" = some sg) : False := by
  have view : (shuffleCall ts rawArgs).view =
      .app (.prim "Random.shuffle" (ts.map Capture.empty.closeTy) [] []) rawArgs := rfl
  obtain ⟨_, _, _, arg⟩ := StateTyE.builtin_args (rs := []) hP hPB hB initial.2.2.1.1 view hsig
  exact raw_not_argument arg

#print axioms counter_excluded_under_typed_lift
```

</details>

## 続き（七回目）

基準は `958b55033ad335a167dcc56c09865362a139765a`。担当は Claude（取りまとめの取り決めで Codex から替えた）。Lean と処理系の検査は別機で走らせた。`formal/`、01-12、07-04、処理系のファイルは変更していない。変更は本節だけである。

### 篩を消した型付けで閉じない理由

既存の `CheckErasure`・`SafeCheckErasure`・`SafeCheckConfig` は、成功した `Refinement.check` の呼出しを項から消す変換と、その前後の模倣である。型と署名から篩を消した型付けは形式化にない。この三つの消去の結果は、解決の前の側の不変条件には使えない。

型付けを新しく定義する前に、解決の前の側の型付けが応答段で何に使われるかを調べた。IO の応答の終点の資源表を決める契約の欄は `Builtins.StatefulResponseContract.io_valid` だけである。その前提は、契約の表と核の下の `BuiltinArgs`、つまり篩付きの型付けである。`CompletedSimulationResponseContract.io_resolution` は、解決で対応する引数の応答について、結果と対象列を対応させる。終点の資源表は対応させない。このため、解決の前の側の引数が篩付きの型付けを満たさない呼出しでは、契約は終点の資源表を制約しない。解決の前の側に篩を消した型付けを足しても、篩付きの `BuiltinArgs` は得られない。したがって、`io_valid` を当てる前提は増えない。

次の入力を、処理系の `check` は受理し、`run` は終了0で実行した。閉包の本体は公開の `Float32.isFinite` を呼ぶ。公開の署名の結果型は `Boolean` である。宣言した結果型 `Boolean{b | b = true}` は、篩の解決が選ぶ内部行が与える。宣言を `b = false` に変えた入力は `E0474` で拒否された。

```bnt
import Benitoite.Unofficial.IO.Random

function main() -> Unit uses Random.Generate
  bind callbacks <- [lambda() -> Boolean{b | b = true}
    return Float32.isFinite(n: 0.0f32)
  end lambda]
  bind _ <- Random.shuffle(xs: callbacks)
  return ()
end function
```

解決の前の引数は、閉包の本体が `Float32.isFinite(0)` のままのリストである。篩を消した型付けでは `List[() -> Boolean]` の値として型が付く。篩付きの型 `List[() -> Boolean{b | b = true}]` の引数としては型が付かない。解決の後の引数は `%Predicate.0` を呼ぶ閉包のリストで、内部行の署名から篩付きの結果型を得る。

### 形式の対照

`SeventhGap.lean`（下に全文）で次を証明した。`sorry` は0件、公理は許された三つだけである。

| 宣言 | 内容 |
|---|---|
| `skewed_contract` | `CompletedSimulationResponseContract Q D reply` を満たす任意の応答を、`Random.shuffle` だけ差し替える。差し替えた応答は、`Q`・`D` で `BuiltinArgs` を満たす引数では資源表を保ち、満たさない引数では資源表を変え、どちらも同じ失敗を返す。この応答も同じ契約を満たす。`profile` には、`Random.shuffle` の署名が IO の区分で対象のない形であることを取る |
| `skewed_no_reply_forward` | 元の状態が解決前の引数で `Random.shuffle` を呼び、対応先の状態が解決後の引数で呼ぶとする。前提は、解決前の引数が `BuiltinArgs` を満たさないことと、解決後の引数が満たすことだけである。このとき、この二状態を含むどの状態の関係 `Rel` についても `ConfigTrace.RelatedReplyForward` は成り立たない。元の一段の終点の資源表に、対応先のどの有限実行も到達しないためである |
| `no_reply_forward_at_typed_right` | `InvariantRel` に、解決の前の側の任意の不変条件 `LeftInv`（篩を消した型付けを含む）を連言で足す。対応先の状態が `StateTyE` を満たし、元の状態が `LeftInv` を満たすとき、同じく応答段の対応は成り立たない |
| `args_rel`、`related_shuffle_states`、`raw_state_avoids_names` | 二つの引数列は実際の名前解決・脱糖で `Values` の対応を持つ。二状態は `StateRel` を満たし、元の状態は生成名を含まない |
| `raw_not_argument_wf`、`raw_not_argument_of_fields` | 整形式のストアの型付け `Ψ.WF` の下では、解決前の引数は `Random.shuffle[() -> Boolean{b \| b = true}]` の `BuiltinArgs` を満たさない。前提は、表の `ValueAssumptions` と、`Float32.isFinite` と `Random.shuffle` の署名の名前・引数・結果・範囲の種類の欄である。閉包の型付けを `inv_list`・`inv_closure` で取り出し、本体の結果型が `Boolean` より狭くならないことを `Entails.sound` で示した |
| `call_types` | 呼出しの型引数 `[() -> Boolean{b \| b = true}]` は、応答に渡すときに正規形になる |

`SeventhTable.lean` で、実入口 `checkCanonical` が版19の試料に対して作る表の欄を読んだ。`Random.shuffle` は IO の区分、範囲の種類は空、対象のない形、引数名は `xs`、引数と結果は `List[t0]` である。`Float32.isFinite` は純粋な区分、範囲の種類は空、引数名は `n`、引数は `Float32`、結果は `Boolean` である。二つの署名の欄は `raw_not_argument_of_fields` の前提と一致する。

対照に残る前提は二つある。一つ目に、`skewed_no_reply_forward` は全てのストアの型付けについて解決前の引数の型の不在を取る。整形式でないストアの型付けでの不在は証明していない。`HasTypeCQ.weaken_conditions` が整形式を要求するためである。`io_valid` は任意のストアの型付けについて述べるので、反例を完全にするにはこの場合も要る。二つ目に、対応先の状態の `StateTyE` は前提に取った。実入口からこの状態に到達することは Lean では示していない。処理系がこの入力を受理して実行することは上で確かめた。

### 止めた理由と代わりの案

前回の対照（解決前の取り出しに自由な型変数を置く引数）は、整形式の閉包の型付けを要求すれば排除できる。今回の入力は、受理したプログラムの実行で現れる引数であり、篩を消した型付けを満たす。現在の契約の下では、解決の前の側にどの不変条件を足しても、応答段の終点の資源表の一致を導けない。主な定理の言明と処理系の判定は変えずに接続するには、新しい仮定が要る。依頼の条件に従い、ここで止めた。

| 案 | 内容 | 理由と影響 |
|---|---|---|
| A（推す） | `io_resolution` に終点の資源表を加える。解決で対応する引数を受けた IO の応答は、対応する結果、同じ対象列、同じ終点の資源表を持つ | 設計者が決めた「IO と仮定側の純粋な応答は閉包の本体を読まない」の、資源表についての部分である。解決の前の側の型付けを使わずに IO の段の資源表が一致する。応答の存在は `io_resolution` の逆向きから得る。`IOResponsesCorrespond.nonresource` は不要になる |
| B | 非資源の IO は、引数の型付けによらず資源表を保つ欄を契約に置く。または `completeResponses` の仮定側にも `withNonResourceIO` と同じ形を課す | 資源表は処理系の実行時の表であり、資源の操作でない IO は表に触れない、という性質である。後者は主な定理が使う応答の定義を変える。資源の IO 操作（11名）には、引数が閉包を含まないことを解決後の型付けから示す補題が別に要る |
| C | 篩を消した型と署名の下の型付けを定義し、`io_valid` に当たる条件を篩を消した表について仮定する | 新しい型付けの体系、篩付きの型付けからの写し、実行による保存の証明が要る。三案のうち作業量が最も大きい。仮定は案 A・B より強い |

どの案でも、次の二つは残る。

- 明示 close と要求取得の四規則の対応。引数は資源値と要求で閉包を含まない見込みである。解決後の型付けから引数の等号を得れば、両側は同じ応答を読む（未確認）。
- 状態の模倣 `Trace.Forward` と `Setting.replyForward` は、`Setting.active`（`CheckPreparation.enabled` の入力源）を前提にする。実入口の入力源は `.resolved (.checkedCustom base ranges) rows` で、この前提を満たさない（「続き（四回目）」）。完成表の下で同じ模倣を証明し直す必要がある。

### 完了条件

| 条件 | 結果 |
|---|---|
| 解決の前の側の不変条件を篩を消した型付けに替える | 未完了。既存の三つの消去は使えないことを確かめた。篩を消した型付けを足しても応答段の資源表を一致させられないことを、受理する入力の引数で示した |
| 応答の対応を両側の型付けの組から得る | 現在の契約では得られない。新しい仮定が要る（上の案 A〜C） |
| 篩の構成模倣の実入口への接続 | 未完了。設計者の判断を待つ |
| `checkCanonical_complete_sound`・`checkCanonical_resource_sound` と R50-L.07 への署名 | 変更なし（「続き（六回目）」のとおり） |

### 検査

`R` は `<remote-lake> claude-r50` を作業木の `formal/` で呼ぶことを表す。`X` は `<remote-run> claude-r50` を作業木で呼ぶことを表す。`<tmp>` はこの単位の一時ディレクトリである。

| 対象 | 実行と結果 |
|---|---|
| 既定のビルド | `R build`。`Build completed successfully (2705 jobs).`、終了0、実行2400秒（別機の写しの作り直しを含む）。`sorry` の警告と `error` の行は0件 |
| 対照の証明と A-L | `R env lean -M 12288 <tmp>/SeventhGap.lean`。終了0、実行3〜4秒。`sorry` 0件。公理は下記 |
| 実入口の表の欄 | `R env lean -M 12288 <tmp>/SeventhTable.lean`。終了0、実行13秒。出力は下記 |
| 処理系の受理と実行 | `X` で既存の `target/debug/benitoite` を使い、`check` と `run` に上の入力を渡した。`check` 終了0、`run` 終了0。`b = false` に変えた入力は `check` 終了2、``error[E0474]: the refinement condition is not satisfied``（5行12列） |
| 処理系の対照の予備 | 引数に依る篩（`lambda(x: Float{v \| not Float.isNaN(v)}) -> Boolean{b \| b = false}` で `Float.isNaN(x: x)`）は、両方の宣言で `E0474` により拒否された。今回の対照には使っていない |
| Rust の差分 | `git diff 1d2876daeed73a4d0b19918bd5c441f5a7870095 -- crates/benitoite/src` は空。`unwrap`・`expect`・整数キャストの追加行の抽出は0行 |

作業末の work、全比較、独立レビューは未実施（取りまとめが行う）。

```text
Random.shuffle: kind io true, rkinds empty true, untargeted true, tparams 1, neffs 0, names [xs], params [List[t0]] true, ret List[t0] true
Float32.isFinite: kind pure true, rkinds empty true, tparams 0, neffs 0, names [n], params [Float32] true, ret Boolean true
```

```text
'SeventhGap.finite_tel_of_fields' depends on axioms: [propext, Classical.choice, Quot.sound]
'SeventhGap.shuffle_shape_of_fields' depends on axioms: [propext, Classical.choice, Quot.sound]
'SeventhGap.raw_not_argument_of_fields' depends on axioms: [propext, Classical.choice, Quot.sound]
'SeventhGap.call_types' depends on axioms: [propext, Classical.choice, Quot.sound]
'SeventhGap.raw_not_argument_wf' depends on axioms: [propext, Classical.choice, Quot.sound]
'SeventhGap.skewed_contract' depends on axioms: [propext, Classical.choice, Quot.sound]
'SeventhGap.skewed_no_reply_forward' depends on axioms: [propext, Classical.choice, Quot.sound]
'SeventhGap.no_reply_forward_at_typed_right' depends on axioms: [propext, Classical.choice, Quot.sound]
'SeventhGap.args_rel' depends on axioms: [propext, Classical.choice, Quot.sound]
```

### test-audit の作成時の関門

| 問い | 答え |
|---|---|
| 守る契約 | 篩の構成模倣の応答段は、両側の終点の資源表を一致させる。その根拠を、契約の欄と両側の型付けのどれから得るかを確かめる |
| 捕まえる差 | 解決の前の側に篩を消した型付けを足せば応答段の資源表が一致する、という見込み。受理される入力の引数と、契約を満たす応答で反例を作った |
| 既存の検査との違い | 前回の対照は、到達しない引数（自由な型変数）を使い、両側の型付けで排除された。今回の引数は処理系が受理して実行するプログラムに現れ、篩を消した型付けを満たす |
| 差し込み口 | 不要。名前解決・脱糖・構成の規則・応答の契約と、公開の `checkCanonical` を使う一時の Lean ファイルである。試験専用の入口は加えていない |

### 申し送り

- 設計者に、案 A〜C のどれを採るか（または別の案）を諮る。推す案は A である。
- 案を決めた後も、四規則の対応と、`Setting.active` に代わる完成表の下の状態の模倣が残る。後者は `PredicateSimulationForward`・`PredicateSimulationBackward` の全規則に及ぶので、所要は案の決定後に見積もる。
- 対照の残る前提（整形式でないストアの型付けでの型の不在、対応先の状態への到達）は、案 A を採るなら不要になる。

<details>
<summary>SeventhGap.lean</summary>

```lean
import Benitoite.Exchange.CheckInput
import Benitoite.Release.Refinement.Surface.PredicateSimulationEvents
import Benitoite.Release.Refinement.Surface.PredicateSimulationSourceCode
import Benitoite.Release.Refinement.Surface.PredicateSimulationConfigReplies

open Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface
open Benitoite.Release.Refinement.Surface.PredicateSimulation

/-! 解決の前の側にどの不変条件を足しても、現在の応答の契約の下では応答段の資源表を一致させられない対照。
処理系が受理する `Random.shuffle(xs: [lambda() -> Boolean{b | b = true} return Float32.isFinite(n: 0.0f32)])` の
解決前後の引数を使う。 -/
namespace SeventhGap
noncomputable section
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

def source : Surface.Program := { defs := fun _ => none, cons := fun _ => none }

def body : Block :=
  .last (.call (.primName "Float32.isFinite" [] [] []) [some "n"] [0] (.cons (.literal (.float32 0)) .nil))

def rows := PredicateRowCollection.collectAvoid source (Identity.preorderBlock body) []

def resolvedBody := PredicateProjectionCalls.resolveBlock rows source body

def runtime : Tel := Capture.empty.closeTel (lambdaShape [] [])

def thunk (code : Block) : Val :=
  .closure runtime (.mk Capture.empty (desugarBlock (fun _ _ => none) .tail code))

def rawArgs : List Val := [.list [thunk body]]
def readyArgs : List Val := [.list [thunk resolvedBody]]

/-! ## 契約の表で型の付く引数だけに資源表の保存を課す応答 -/

/-- 応答の契約の表 `D` と核 `Q` で、`Random.shuffle` の引数が `BuiltinArgs` を満たす。 -/
def Typed (Q : Benitoite.Release.Refinement.Program) (D : Builtins) (ts : List Ty) (es : List Eff) (ws : List Val) : Prop :=
  ∃ Ψ sg rs a e, D.sig "Random.shuffle" = some sg ∧ BuiltinArgs Q D Ψ "Random.shuffle" sg ts es rs ws a e

def opened (R : ResourceState) : ResourceState := R.set 0 ⟨.opaque "File.Reader" 0, .open, .reader⟩

/-- 型の付く引数では資源表を保ち、型の付かない引数では資源表を変える。 -/
def nextResource (Q : Benitoite.Release.Refinement.Program) (D : Builtins) (ts : List Ty) (es : List Eff) (ws : List Val)
    (R : ResourceState) : ResourceState := by
  classical
  exact if Typed Q D ts es ws then R else opened R

def skewed (Q : Benitoite.Release.Refinement.Program) (D : Builtins) (reply : Builtins.StatefulResponses) : Builtins.StatefulResponses :=
  {reply with ioResponse := fun b ts es ws R out obs after =>
    if b = "Random.shuffle" then out = .err "stopped" ∧ obs = [] ∧ after = nextResource Q D ts es ws R
    else reply.ioResponse b ts es ws R out obs after}

/-- 篩の模倣に使う応答の契約は、型の付かない引数に対する資源表の更新を制約しない。 -/
theorem skewed_contract {Q D reply} (old : CompletedSimulationResponseContract Q D reply)
    (profile : ∀ sg, D.sig "Random.shuffle" = some sg →
      sg.kind = .io ∧ ∀ ws, sg.shapeAt ws = .untargeted) :
    CompletedSimulationResponseContract Q D (skewed Q D reply) := by
  refine ⟨⟨⟨⟨old.resource_exists, old.resource_valid, ?_, ?_, old.release_exists, old.release_valid⟩,
    old.delta_typed, old.delta_ranges⟩, ?_⟩, ?_, old.delta_resolution, old.delta_names⟩
  · intro Ψ b sg ts es rs ws a e R mem found kind typed wf
    by_cases name : b = "Random.shuffle"
    · exact ⟨.err "stopped", [], nextResource Q D ts es ws R, by simp [skewed, name]⟩
    · obtain ⟨out, targets, after, resp⟩ := old.io_exists Ψ b sg ts es rs ws a e R mem found kind typed wf
      exact ⟨out, targets, after, by simpa [skewed, name] using resp⟩
  · intro Ψ b sg ts es rs ws a e R out obs R' mem found typed wf actual
    by_cases name : b = "Random.shuffle"
    · subst b
      have typedArgs : Typed Q D ts es ws := ⟨Ψ, sg, rs, a, e, found, typed⟩
      have resp : out = .err "stopped" ∧ obs = [] ∧ R' = R := by
        simpa [skewed, nextResource, typedArgs] using actual
      obtain ⟨rfl, rfl, rfl⟩ := resp
      have properties := profile sg found
      refine ⟨.inl ⟨properties.1, by intro n diff; cases diff⟩,
        trivial, fun _ _ _ => trivial, ?_, ?_, wf, ?_⟩
      · intro v closed eq; cases eq
      · rw [properties.2]; rfl
      · rfl
    · exact old.io_valid Ψ b sg ts es rs ws a e R out obs R' mem found typed wf
        (by simpa [skewed, name] using actual)
  · intro keys b ts es ws R v obs R' mem avoid actual
    by_cases name : b = "Random.shuffle"
    · simp [skewed, name] at actual
    · exact old.io_names keys b ts es ws R v obs R' mem avoid (by simpa [skewed, name] using actual)
  · intro prog projections b ts es xs ys R mem related
    by_cases name : b = "Random.shuffle"
    · simp only [skewed, name, ite_true]
      constructor <;> intro out obs after resp
      · exact ⟨out, nextResource Q D ts es ys R, .refl _, resp.1, resp.2.1, rfl⟩
      · exact ⟨out, nextResource Q D ts es xs R, .refl _, resp.1, resp.2.1, rfl⟩
    · simpa only [skewed, ite_eq_right name] using old.io_resolution (ts := ts) (es := es) (R := R) mem related

private theorem opened_changed : opened ResourceState.empty ≠ ResourceState.empty := by
  intro same
  have point := congrFun same 0
  simp [opened, ResourceState.set, ResourceState.empty] at point

private theorem skewed_typed_step {P Q B D σ reply μ sg ts ws} {q : Closure}
    (sig : B.sig "Random.shuffle" = some sg) (kind : sg.kind = .io)
    (view : q.view = .app (.prim "Random.shuffle" ts [] []) ws)
    (typed : Typed Q D (Ty.normTys ts) [] ws)
    {label last} (step : ConfigStep P B σ (skewed Q D reply) (.run q [] μ, ResourceState.empty) label last) :
    last = (.error ["stopped"] [] μ, ResourceState.empty) := by
  cases step <;> simp_all [State.ResourceIndependent, PrimKind.Internal, skewed, nextResource, Ty.normTys_eq_map]
  cases ‹SplitAt _ [] _ _ _ _›
  simp_all

private theorem terminal_error_no_step {P B σ reply μ label next R} :
    ¬ ConfigStep P B σ reply (.error ["stopped"] [] μ, R) label next := by
  intro step
  cases step with
  | E_Ordinary _ step => cases step

/-- 型の付く引数の呼出しからの構成の有限列は、資源表を変えない。 -/
theorem skewed_typed_trace {P Q B D σ reply μ sg ts ws} {q : Closure}
    (sig : B.sig "Random.shuffle" = some sg) (kind : sg.kind = .io)
    (view : q.view = .app (.prim "Random.shuffle" ts [] []) ws)
    (typed : Typed Q D (Ty.normTys ts) [] ws)
    {events last} (steps : ConfigSteps P B σ (skewed Q D reply) (.run q [] μ, ResourceState.empty) events last) :
    last.resources = ResourceState.empty := by
  cases steps with
  | nil => rfl
  | cons step rest =>
    rw [skewed_typed_step sig kind view typed step] at rest
    cases rest with
    | nil => rfl
    | cons step _ => exact (terminal_error_no_step step).elim

/-- 元の状態と対応先の状態を含むどの関係でも、応答段の対応は成り立たない。
`Rel` には、解決の前の側の任意の不変条件（篩を消した型付けなど）を含めてよい。使う前提は、
元の引数が契約の表で `BuiltinArgs` を満たさないことと、対応先の引数が満たすことだけである。 -/
theorem skewed_no_reply_forward {eventLists : List Event → List Event → Prop}
    {P Q B D σ reply μ sg ts} {q r : Closure} (Rel : State → State → Prop)
    (sigLeft : B.sig "Random.shuffle" = some sg) (sigRight : D.sig "Random.shuffle" = some sg)
    (kind : sg.kind = .io)
    (left : q.view = .app (.prim "Random.shuffle" ts [] []) rawArgs)
    (right : r.view = .app (.prim "Random.shuffle" ts [] []) readyArgs)
    (untyped : ¬ Typed Q D (Ty.normTys ts) [] rawArgs)
    (typedReady : Typed Q D (Ty.normTys ts) [] readyArgs)
    (related : Rel (.run q [] μ) (.run r [] μ)) :
    ¬ ConfigTrace.RelatedReplyForward eventLists P B Q D σ (skewed Q D reply) (skewed Q D reply)
      Rel (ResourceWF Q D) := by
  intro forward
  have reads : State.ReadsReply B (.run q [] μ) := by
    simp [State.ReadsReply, left, sigLeft, kind, NoHandler]
  have own : ConfigStep P B σ (skewed Q D reply) (.run q [] μ, ResourceState.empty)
      (some (.io "Random.shuffle" rawArgs (.err "stopped") []))
      (.error ["stopped"] [] μ, opened ResourceState.empty) :=
    .E_IOErr (ts := ts) (es := []) (rs := []) (ws := rawArgs) left sigLeft (.inl kind)
      (by simp [NoHandler]) (by
        simp only [skewed]
        rw [if_pos trivial]
        refine ⟨trivial, trivial, ?_⟩
        simp only [nextResource, List.map_nil]
        rw [if_neg (show ¬ Typed Q D (Ty.normTys ts) (List.map Eff.norm []) rawArgs from untyped)])
  obtain ⟨_, _, _, steps, _, eq, _⟩ := forward related (ResourceWF.empty Q D) reads own
  exact opened_changed (eq.trans (skewed_typed_trace sigRight kind right typedReady steps))

/-! ## 実際の篩の解決で対応する二状態 -/

def shuffleCall (ts : List Ty) (ws : List Val) : Closure :=
  .mk Capture.empty (.app (.prim "Random.shuffle" ts [] []) ws)

private theorem lowered : resolvedBody = .last
    (.partialCall (.primName "%Predicate.0" [] [] []) [] (.expr none 0 (.literal (.float32 0)) .nil)
      ((.floating .binary32 .finite : PredicateRows.Entry).result (.float32 0)) Eff.empty) := by cbv

theorem args_rel : Values source rows rawArgs readyArgs := by
  refine .cons (.list (.cons (.closure (.mk (.refl _) ?_)) .nil)) .nil
  apply source_block (p := source) (rows := rows) (fun _ _ => none) .tail body
  change SafeBlock resolvedBody
  rw [lowered]
  simp [SafeBlock, SafeExpr, SafeHoles]

theorem related_shuffle_states (ts : List Ty) :
    StateRel source rows (.run (shuffleCall ts rawArgs) [] Store.empty)
      (.run (shuffleCall ts readyArgs) [] Store.empty) :=
  .run (.mk (.mk .nil) (.app (.primitive _ _ _ _) args_rel)) .nil (StoreRel.empty _ _)

theorem raw_state_avoids_names (ts : List Ty) :
    NoGeneratedKeys rows (.run (shuffleCall ts rawArgs) [] Store.empty) := by
  refine ⟨?_, by simp [ContAvoid], StoreAvoid.empty _⟩
  change NamesAvoid (rows.map Prod.fst) (PredicateGeneratedNames.closureNames (shuffleCall ts rawArgs))
  have names : PredicateGeneratedNames.closureNames (shuffleCall ts rawArgs) =
      ["Random.shuffle", "Float32.isFinite"] := by with_unfolding_all rfl
  rw [names]
  intro name member present
  obtain ⟨⟨key, row⟩, mem, rfl⟩ := List.mem_map.mp present
  have pre := PredicateRowCollection.collectAvoid_prefix mem
  simp only [List.mem_cons, List.not_mem_nil, or_false] at member
  have shuffleName : "Random.shuffle".startsWith "%Predicate." = false := by cbv
  have finiteName : "Float32.isFinite".startsWith "%Predicate." = false := by cbv
  rcases member with same | same
  · change key = _ at same; subst same; rw [shuffleName] at pre; cases pre
  · change key = _ at same; subst same; rw [finiteName] at pre; cases pre

/-- 対応先の状態が型付きなら、解決前の側に何を足しても、篩の模倣の不変条件は応答段の対応を持たない。 -/
theorem no_reply_forward_at_typed_right {P Q B D σ effect reply sg}
    (ts : List Ty) (LeftInv : State → Prop)
    (leftInv : LeftInv (.run (shuffleCall ts rawArgs) [] Store.empty))
    (sigLeft : B.sig "Random.shuffle" = some sg) (sigRight : D.sig "Random.shuffle" = some sg)
    (kind : sg.kind = .io)
    (hQ : Q.WellFormed) (hQD : Q.WellTyped D) (hD : D.CoreAssumptions Q)
    (untyped : ¬ Typed Q D (Ty.normTys (ts.map Capture.empty.closeTy)) [] rawArgs)
    (typed : StateTyE Q D σ effect (.run (shuffleCall ts readyArgs) [] Store.empty)) :
    ¬ ConfigTrace.RelatedReplyForward (EventsRel source rows) P B Q D σ (skewed Q D reply) (skewed Q D reply)
      (fun s t => InvariantRel source rows Q D σ effect s t ∧ LeftInv s) (ResourceWF Q D) := by
  have view : (shuffleCall ts readyArgs).view =
      .app (.prim "Random.shuffle" (ts.map Capture.empty.closeTy) [] []) readyArgs := rfl
  obtain ⟨Ψ, a, e, args⟩ := StateTyE.builtin_args (rs := []) hQ hQD hD typed view sigRight
  have typedReady : Typed Q D (Ty.normTys (ts.map Capture.empty.closeTy)) [] readyArgs :=
    ⟨Ψ, sg, [], a, e, sigRight, by simpa using args⟩
  exact skewed_no_reply_forward (ts := ts.map Capture.empty.closeTy) _ sigLeft sigRight kind rfl rfl untyped typedReady
    ⟨⟨related_shuffle_states ts, raw_state_avoids_names ts, typed⟩, leftInv⟩

/-! ## 解決前の引数は契約の表の型付けを満たさない（整形式のストアの型付けの場合） -/

def truePred : Pred := .compare .boolean .eq (.var 0) (.boolean true)
def resultTy : Ty := .refined (.base .boolean) truePred
def thunkTy : Ty := .dependentFn (.done resultTy Eff.empty)
def rawCode : Comp := .app (.prim "Float32.isFinite" [] [] []) [.const (.float32 0)]

theorem raw_lowered : desugarBlock (fun _ _ => none) .tail body = rawCode := by
  rfl

private theorem bool_cannot_imply_result {P : Benitoite.Release.Refinement.Program} :
    ¬ Ty.LeQ P [] [] (.base .boolean) resultTy := by
  intro narrowed
  have present : truePred ∈ resultTy.assume := by
    simp [resultTy, truePred, Ty.assume, Ty.core, Ty.carrierFacts, Ty.refinementPredicates, Pred.conjuncts]
  have entail : Entails [] truePred := by
    simpa [Ty.assume, Ty.core, Ty.carrierFacts, Ty.refinementPredicates, Ctx.facts] using
      narrowed.assume truePred present
  have semantic := entail.sound (fun _ => some (.boolean false)) (by intro q absent; cases absent)
  have impossible : truePred.interpret (fun _ => some (.boolean false)) = false := by decide
  rw [impossible] at semantic
  cases semantic

/-- 公開の `Float32.isFinite` の署名の下では、`Float32.isFinite(0)` の結果型は `Boolean` より狭くならない。 -/
theorem raw_code_boolean {P B Ψ R a e L s ε} (sig : B.sig "Float32.isFinite" = some s)
    (tel : instantiatedTel (Tel.instR [] s.tel) [] [] =
      .param "n" (.base .float32) (.done (.base .boolean) ε))
    (typed : HasTypeCQ P B Ψ Benitoite.Release.Qempty [] [] [] R rawCode a e L) : Ty.LeQ P [] [] (.base .boolean) a := by
  have ground : ∀ w ∈ [Val.const (.float32 0)], w.Ground := by
    intro w member
    rw [List.mem_singleton.mp member]
    trivial
  obtain ⟨r, _, args, le, _⟩ := typed.primitive_call (ts := []) (es := []) (rs := []) ground rfl sig
  have applied := args.arguments
  change HasTypeTelArgsQ P B Ψ Benitoite.Release.Qempty [] [] [] [Val.const (.float32 0)]
    (instantiatedTel (Tel.instR [] s.tel) [] []) _ _ at applied
  rw [tel] at applied
  cases applied with
  | param _ _ tail =>
    rw [Tel.bind_done] at tail
    have boolean : (Ty.base .boolean).bind (Tel.argumentsEnv (.const (.float32 0))) = .base .boolean := by
      simp [Ty.bind, Ty.rawBind, Ty.norm]
    rw [boolean] at tail
    cases tail
    exact le

private theorem closed_pred_fixed {p : Pred} (h : Pred.WF 0 p) (σ : ObservationEnv) : predBind σ p = p :=
  (Pred.bind_congr (Pred.varsIn_mono h (fun i hi => absurd hi (Nat.not_lt_zero i)))).trans (predBind_id p)

/-- 整形式のストアの型付けでは、解決前の引数は `List[() -> Boolean{b | b = true}]` の引数にならない。 -/
theorem raw_not_argument_wf {Q D Ψ sg rs a e s n rest ε}
    (values : Builtins.ValueAssumptions Q D) (store : Ψ.WF)
    (finite : D.sig "Float32.isFinite" = some s)
    (tel : instantiatedTel (Tel.instR [] s.tel) [] [] =
      .param "n" (.base .float32) (.done (.base .boolean) ε))
    (noRanges : sg.rkinds = [])
    (shape : instantiatedTel (Tel.instR [] sg.tel) [thunkTy.norm] [] = .param n (.list thunkTy.norm) rest) :
    ¬ BuiltinArgs Q D Ψ "Random.shuffle" sg [thunkTy.norm] [] rs rawArgs a e := by
  intro args
  have rsNil : rs = [] := by
    have length := args.ranges.1
    rw [noRanges] at length
    exact List.eq_nil_of_length_eq_zero length
  subst rsNil
  have applied := args.arguments
  rw [shape] at applied
  cases applied with
  | param _ listTyped _ =>
    obtain ⟨element, each, core, coreEq, elementLe⟩ := listTyped.inv_list rfl
    have coreIs : core = thunkTy.norm := by
      simpa [Ty.listCore] using coreEq.symm
    subst coreIs
    cases each with
    | cons closureTyped _ =>
      obtain ⟨t, u, _, runtimeShape, closure, fnCore, closureLe⟩ := closureTyped.inv_closure rfl
      obtain ⟨w, wCore, uw⟩ := elementLe.fnCore fnCore
      have wEq : w = Tel.norm (.done resultTy Eff.empty) := by
        simpa [thunkTy, Ty.norm, Ty.fnCore_foldFn] using wCore.symm
      subst wEq
      have tw := closureLe.trans uw
      cases closure with
      | @mk _ _ _ Γ Φ t0 capOk bodyTy ann closedAnn =>
        cases capOk with
        | mk _ len _ _ facts _ _ entailed =>
          have gammaNil : Γ = [] := by
            have len0 : Γ.length = 0 := len.symm.trans rfl
            exact List.eq_nil_of_length_eq_zero len0
          subst gammaNil
          cases t0 with
          | param x p rest =>
            have inputs := runtimeShape.inputs
            simp [runtime, lambdaShape, Ty.toTel, Capture.closeTel, Tel.bind, Tel.rawBind, Tel.norm,
              Tel.SameInputs] at inputs
          | done r0 f0 =>
            rw [Capture.closeTel, Tel.bind_done] at tw
            obtain ⟨b, f, normEq, resultLe, _⟩ := tw.done_outputs
            have bEq : b = resultTy.norm := by
              exact (by simpa [Tel.norm] using normEq.symm : b = resultTy.norm ∧ f = Eff.empty.norm).1
            subst bEq
            have r0wf : Ty.WF 0 0 0 r0 := by
              have h := ann.wf
              simp only [Ty.WF, Tel.WF] at h
              exact h.1
            have closed : r0.bind (valEnv Capture.empty.env) = r0.norm :=
              Ty.subst_values_of_wf_zero r0wf Capture.empty.env
            rw [closed] at resultLe
            have toResult : Ty.LeQ Q [] [] r0 resultTy :=
              .trans (.convert (Ty.norm_idem r0).symm) (.trans resultLe (.convert (Ty.norm_idem _)))
            cases bodyTy with
            | done bodyTyped =>
              rw [raw_lowered] at bodyTyped
              have strengthened := bodyTyped.weaken_conditions (Ξ := []) values store.hide (by
                intro p member
                have holds := entailed p (List.mem_append_right _ member)
                rw [closed_pred_fixed (facts p member).1] at holds
                have e : Entails [] p := by simpa using holds
                rw [show hideConts ([] : Ctx) = [] from rfl, show Ctx.facts ([] : Ctx) = [] from rfl]
                simpa using e)
              exact bool_cannot_imply_result ((raw_code_boolean finite tel strengthened).trans toResult)

/-! ## 実入口の表の欄からの形 -/

theorem finite_tel_of_fields {s : PrimSig} (names : s.names = ["n"]) (params : s.params = [.base .float32])
    (ret : s.ret = .base .boolean) :
    ∃ ε, instantiatedTel (Tel.instR [] s.tel) [] [] =
      .param "n" (.base .float32) (.done (.base .boolean) ε) := by
  simp [PrimSig.tel, names, params, ret, signatureTel, instantiatedTel,
    Tel.instR,Tel.substRAt,Tel.mapRanges,
    Tel.bind,Tel.rawBind,Ty.rawBind,rawBindTys,Eff.rawBind,Tel.norm,Ty.norm,Ty.normTys,
    Eff.norm,Eff.empty,typeEnvAt,SubstEnv.up,substAtoms_nil,instAtoms_nil,rowFails,
    Ty.toTel,Ty.shiftV,Eff.shiftV,shiftVTys]

theorem shuffle_shape_of_fields {s : PrimSig} (names : s.names = ["xs"]) (params : s.params = [.list (.tvar 0)])
    (ret : s.ret = .list (.tvar 0)) :
    ∃ rest, instantiatedTel (Tel.instR [] s.tel) [thunkTy.norm] [] = .param "xs" (.list thunkTy.norm) rest := by
  simp [PrimSig.tel, names, params, ret, signatureTel, instantiatedTel,
    Tel.instR,Tel.substRAt,Tel.mapRanges,
    Tel.bind,Tel.rawBind,Ty.rawBind,Tel.norm,Ty.norm,
    typeEnvAt,SubstEnv.up,Ty.norm_idem]

#print axioms finite_tel_of_fields
#print axioms shuffle_shape_of_fields

/-- 実入口の表の欄が採取の値なら、整形式のストアの型付けで解決前の引数は型付かない。 -/
theorem raw_not_argument_of_fields {Q D Ψ sg rs a e s}
    (values : Builtins.ValueAssumptions Q D) (store : Ψ.WF)
    (finite : D.sig "Float32.isFinite" = some s)
    (finiteNames : s.names = ["n"]) (finiteParams : s.params = [.base .float32])
    (finiteRet : s.ret = .base .boolean)
    (shuffleNames : sg.names = ["xs"]) (shuffleParams : sg.params = [.list (.tvar 0)])
    (shuffleRet : sg.ret = .list (.tvar 0)) (noRanges : sg.rkinds = []) :
    ¬ BuiltinArgs Q D Ψ "Random.shuffle" sg [thunkTy.norm] [] rs rawArgs a e := by
  obtain ⟨ε, tel⟩ := finite_tel_of_fields finiteNames finiteParams finiteRet
  obtain ⟨rest, shape⟩ := shuffle_shape_of_fields shuffleNames shuffleParams shuffleRet
  exact raw_not_argument_wf values store finite tel noRanges shape

/-- 実際の呼出しの型引数 `[thunkTy]` は、応答に渡すときに `[thunkTy.norm]` になる。 -/
theorem call_types : Ty.normTys ([thunkTy].map Capture.empty.closeTy) = [thunkTy.norm] := by
  have wf : Ty.WF 0 0 0 thunkTy := by
    simp [thunkTy, resultTy, truePred, Ty.WF, Tel.WF, Eff.WF, Pred.WF, Eff.empty, Pred.VarsIn, Term.VarsIn,
      Ty.NotContCore, Ty.core, Ty.WFList, Eff.Canonical, Eff.norm, Benitoite.Release.Order.sortUnique]
  simp [Capture.closeTy, Ty.subst_values_of_wf_zero wf, Ty.normTys_eq_map, Ty.norm_idem]

#print axioms raw_not_argument_of_fields
#print axioms call_types

#print axioms raw_not_argument_wf

#print axioms skewed_contract
#print axioms skewed_no_reply_forward
#print axioms no_reply_forward_at_typed_right
#print axioms args_rel

end
end SeventhGap
```

</details>

<details>
<summary>SeventhTable.lean</summary>

版19・表10の試料は既存の `formal/tests/try-exchange` から読む。

```lean
import Benitoite.Exchange.CheckInput
import Benitoite.Exchange.StandardCatalog

open Lean Benitoite.Exchange
open Benitoite.Release.Refinement
namespace SeventhTable
set_option maxRecDepth 4096

private def readJson (name : String) : IO Json := do
  IO.ofExcept (Json.parse (← IO.FS.readFile ("tests/try-exchange/" ++ name)))

private def check : IO Unit := do
  let doc ← V19.loadStandardDocument
  let raw ← readJson "corpus19.json"
  let builtins ← readJson "builtins.json"
  let stdlib ← readJson "stdlib.json"
  let B ← IO.ofExcept do
    let (_, [(input, row, refs)]) ← doc.readInputs raw builtins stdlib
      | throw "expected one golden input"
    let normalized ← CheckInput.normalizeV19 doc.catalog input refs
    let (input, b, s) ← doc.materialize row refs normalized
    let entry ← (CheckInput.checkCanonical input b s doc.operators).mapError (fun e => "positive input: " ++ e)
    pure entry.val.input.B
  let some shuffle := B.sig "Random.shuffle" | throw (IO.userError "missing Random.shuffle")
  IO.println s!"Random.shuffle: kind io {decide (shuffle.kind = Benitoite.Release.Refinement.PrimKind.io)}, rkinds empty {decide (shuffle.rkinds = [])}, untargeted {decide (shuffle.shape = .untargeted)}, tparams {shuffle.tparams.length}, neffs {shuffle.neffs}, names {shuffle.names}, params [List[t0]] {match shuffle.params with | [.list (.tvar 0)] => true | _ => false}, ret List[t0] {match shuffle.ret with | .list (.tvar 0) => true | _ => false}"
  let some finite := B.sig "Float32.isFinite" | throw (IO.userError "missing Float32.isFinite")
  IO.println s!"Float32.isFinite: kind pure {decide (finite.kind = Benitoite.Release.Refinement.PrimKind.pure)}, rkinds empty {decide (finite.rkinds = [])}, tparams {finite.tparams.length}, neffs {finite.neffs}, names {finite.names}, params [Float32] {match finite.params with | [.base .float32] => true | _ => false}, ret Boolean {match finite.ret with | .base .boolean => true | _ => false}"

#eval check
end SeventhTable
```

</details>

## 続き（八回目）

基準は `66dc812e1`（七回目の記録を取りまとめがコミットした版）。担当は Claude。設計者は 2026-11-22 に案 A を採った。`io_resolution` の対応する応答に「同じ終点の資源表」を加え、それより強い仮定は置かない。この節は途中経過であり、最初の一群を通した時点の記録である。

### 案 A の反映

`IOResponsesCorrespond` を、対応する結果と同じ対象列に加えて同じ終点の資源表を要求する形に改めた。`CompletedSimulationResponseContract.io_resolution` はこの対応を使う。両側の型付きの引数から非資源 IO の資源表を一致させていた `IOResponsesCorrespond.nonresource` は、条件に含まれたので削除した。

| 確かめたこと | 根拠 |
|---|---|
| 旧の三モデルが新しい条件を満たす | `legacyModel_ioRespectsResolution`（IO の応答なし）、`legacyTargets_ioRespectsResolution`、`legacyHttp_ioRespectsResolution`（どちらも応答の対応と `R' = R`） |
| 完成表の合成側が満たす | `completeResponses_ioRespectsResolution` は変更なしで通った。合成側の非資源 IO は `withNonResourceIO` で資源表を保つ |
| 前回の反例が満たさない | 一時の対照 `EighthGap.skewed_fails_resolution` と `skewed_contract_rejected`。差し替えた応答は、型の付かない元の引数で資源表を変え、型の付く対応先の引数では保つので、新しい `io_resolution` に反する |

### 状態の模倣の一般化（`Setting.active` に代わる条件）

`Setting.active` を使う箇所を調べた。旧規則の一段の模倣では、次の三種類の段だけが有効な表を読む。

| 段 | 有効な表から読むもの | 置き換え |
|---|---|---|
| 純粋な組込み（`E_Prim`・`E_Err`） | 応答の対応と名前の不在（`active_pure_response`） | `CoreSetting.pure`（`PureCorrespondence`）。完成表では `checkCanonical_pure_response` が供給する |
| `Reference.update` | 参照の組込み名が生成名でないこと | `CoreSetting.references` |
| IO と解放（`E_IO`・`E_IOErr`・`E_Exit`・解放の四規則） | 有効な表の IO と解放の応答 | 構成の模倣では応答を読む段として別に扱うので、旧規則の模倣から外す |

`CoreSetting` は `Setting` から `active` を除き、`pure` と `references` を加えた条件である。`Forward`・`Backward` の各段の補題は、`Mode`（有効な表か、IO と解放の事象を出さない段か）を受ける形にした。全ての規則の証明は旧の証明をそのまま使い、IO と解放の段だけが `Mode` から有効な表を取り出す。`CoreSetting.ordinaryStrictForward` と `ordinaryStrictBackward` は、IO と解放の事象を出さない段の模倣を、有効な表なしに与える。旧の `Setting.forward`・`Setting.backward` は `Setting.toCore` を通して同じ証明を使い、言明は変えていない。

構成の模倣の側では、`ConfigTrace.finite_related_ordinary` などが、応答を読まない段だけの模倣で足りることを使う。応答を読む段は `CoreSetting.relatedReplyProgress` と `relatedReplyBackward` が扱う。IO の段は新しい `io_resolution` から、対応する事象と同じ終点の資源表を得る。解放の段は旧の証明（解放する資源値の一致）を使う。`CoreSetting.config_related_observations` と `config_related_divergence` がこれらを結ぶ。

### 明示 close と要求取得の四規則

四規則の段は、前提 `ResourceCallsAgree` で受けた。内容は、対応先の引数が型付きのとき、(a) 元の引数と対応先の引数が等しいこと、(b) 元の引数が避ける組込み名を結果も避けることである。この前提を完成表で供給する証明は、まだない。

(a) には、資源関数の引数の型が資源の値（不透明な型）であることが要る。版19のカタログでは、五つの名前（`File.closeReader`・`File.closeWriter`・`Network.Http.closeListener`・`Network.Http.closeExchange`・`Network.Http.requestOf`）はどれも仮定側の行で、引数は不透明な型一つである（一時の `ResourceTable.lean` で確かめた）。しかし仮定側の行の検査 `AssumedRowShape` は引数の型を検査しないので、Lean ではこの事実を使えない。(b) について、close の失敗の値と、要求取得が返す資源表の中の要求の値は、応答の契約が名前を制約しない。資源表の整形式 `ResourceWF` は要求の値を `Benitoite.Network.Http.Request` に型付けるので、この data が関数の値を含まないことを示せば名前の不在が従う見込みである。

### 四規則で止めた理由

前提 `ResourceCallsAgree` を完成表で示すには、次の二つが要る。どちらも応答の契約の欄からは得られない。

1. 資源関数の引数の形。引数が不透明な型一つなら、対応先の型付けから両側の引数が等しい（`held_input_equal`）。仮定側の行の検査 `AssumedRowShape` に引数の形（名前一つ、不透明な型一つ）と close の結果の形（`Result[Unit, 不透明な型]`、その型は範囲の種類を持たない）を加えれば、受理から得られる。版19のカタログの五行はこの形を満たす（`ResourceTable2.lean`。close の結果は `Result[Unit, IOError]` または `Result[Unit, NetworkError]`、要求取得の結果は `Benitoite.Network.Http.Request`）。この追加は Lean の実入口 `checkCanonical` の受理を狭める（処理系の判定は変えない）。
2. 結果の名前の不在。close の失敗の値は、上の結果の形と応答の契約の型付けから不透明な定数になる。要求取得の値は資源表の行の中の要求であり、`ResourceWF` がそれを `Benitoite.Network.Http.Request` に型付ける。この record の欄（`String`・`String`・`List[Pair[String, String]]` 二つ・`Bytes`）の値が組込み名を含まないことを、結合したプログラムの宣言表から示す補題が要る。この data の名前の構成子が標準の宣言の一つだけであることも要る。

1 は Lean の実入口の受理条件を変えるので、採るかを設計者に諮る。代わりの案は、四規則の応答に `io_resolution` と同じ形の対応と名前の不在を信頼条件として置くことである。こちらは仮定を足すことになる。

### 実入口からの `CoreSetting`（未着手）

実入口への接続では、元の表を `B₀`（内部行のない完成表）、構成元を `.custom B₀` とし、次を受理から示す。

| 必要な事実 | 供給する補題・未了 |
|---|---|
| 内部行を重ねた表が完成表に等しい（`Check.predicateOverlay B₀ rows = B`） | 未証明。`complete` の各欄の比較（`sig`・`delta`・`effects` は行の名前を除いて一致し、行の名前では行の署名と δ になる） |
| 元のプログラムと解決後のプログラムの対応 `ProgramRel` | `resolved_program_rel`。解決後の材料のプログラムが `CheckPreparation.resolveProgram rows` に等しいことの補題が未了 |
| 元の結合したプログラムの生成名の不在 | `collected_linked_avoid` を、検査器の名前を足した避ける名前の一覧へ広げる補題が未了 |
| 解決後の核の型付け・効果・信頼条件・`Includes`・内部行の妥当性 | `checkCanonical_complete_sound`、`checkCanonical_additions`、`CanonicalBasis.valid` |
| `PureCorrespondence` | `checkCanonical_pure_response` と上の表の等式 |
| 状態付きの信頼条件・名前の不在・`io_resolution` | `checkCanonical_io_responses` |
| 始点の対応 | `main_start_avoid` と、`checkCanonical_resource_sound` の始点の型付け |

### 検査

`R` は `<remote-lake> claude-r50` を作業木の `formal/` で呼ぶことを表す。`<tmp>` はこの単位の一時ディレクトリである。

| 対象 | 結果 |
|---|---|
| 既定のビルド | `R build`。`Build completed successfully (2705 jobs).`、終了0、実行189秒。`sorry` の警告と `error` の行は0件 |
| 変更した段の局所ビルド | `R build Benitoite.Release.Refinement.Surface.PredicateSimulationConfigReplies`。終了0、`Build completed successfully (1119 jobs).` |
| 前回の反例と新しい条件 | `R env lean -M 12288 <tmp>/EighthGap.lean`。終了0、`sorry` 0件。下に全文 |
| 資源関数の署名の形 | `R env lean -M 12288 <tmp>/ResourceTable2.lean`。終了0。版19の試料の実入口の表で五行の区分・引数・結果を読んだ |
| A-L | `R env lean -M 12288 <tmp>/EighthAxioms.lean`。新しい宣言と既存の主な定理の21件が `[propext, Classical.choice, Quot.sound]`、`sorryAx` 0件 |
| 処理系 | Rust の変更なし。処理系の試験は走らせていない |

<details>
<summary>A-L の出力</summary>

```text
'Benitoite.Release.Refinement.Surface.PredicateSimulation.legacyModel_ioRespectsResolution' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.legacyTargets_ioRespectsResolution' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.legacyHttp_ioRespectsResolution' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.completeResponses_ioRespectsResolution' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.PureCorrespondence.of_active' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.Setting.toCore' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.CoreSetting.ordinaryStrictForward' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.CoreSetting.ordinaryStrictBackward' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.Setting.forward' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.Setting.backward' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.finite_related_ordinary' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.related_observation_ordinary' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.related_divergence_ordinary' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.ConfigTrace.related_diverging_prefixes_ordinary' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.CoreSetting.relatedReplyProgress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.CoreSetting.relatedReplyBackward' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.CoreSetting.config_related_observations' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.PredicateSimulation.CoreSetting.config_related_divergence' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_io_responses' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_complete_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_resource_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
```

</details>

### test-audit の作成時の関門

| 問い | 答え |
|---|---|
| 守る契約 | 対応する引数の IO 応答は同じ対象列と同じ終点の資源表を持つ。旧の三モデルと完成表の合成側はこれを満たす |
| 捕まえる差 | 型の付かない元の引数でだけ資源表を変える応答（七回目の反例）を、新しい契約が受け入れる変更 |
| 既存の検査との違い | 七回目は旧の契約がこの応答を許すことを示した。今回は同じ応答が新しい契約に反することを示す |
| 差し込み口 | 不要。公開の `CompletedSimulationResponseContract` と `ReplyRespectsResolution` を使う一時の Lean ファイルである |

### 編集の範囲の追加

| ファイル | 変更 |
|---|---|
| `formal/Benitoite/Release/Refinement/Surface/PredicateSimulationConfigReplies.lean` | `IOResponsesCorrespond` に終点の資源表を加えた。旧の二モデルの対応、`ResourceCallsAgree`、`CoreSetting` の応答段と構成の結果 |
| `formal/Benitoite/Release/Refinement/Surface/PredicateSimulationForward.lean`・`PredicateSimulationBackward.lean` | `CoreSetting`・`Mode`・`Setting.toCore`。各段の補題を `CoreSetting` と `Mode` で書き直した。旧の `Setting.forward`・`backward` の言明は同じ |
| `formal/Benitoite/Release/Refinement/Surface/PredicateSimulationResponseSteps.lean` | `PureCorrespondence` と、純粋な応答の段の補題の前提の置き換え |
| `formal/Benitoite/Release/Refinement/Surface/PredicateSimulationTraces.lean` | `NoReplyLabel` と `Trace.OrdinaryStrictForward` |
| `formal/Benitoite/Release/Refinement/Surface/PredicateSimulationConfig.lean` | 応答を読まない段だけの模倣を使う構成の補題（`*_ordinary`） |
| `docs/design/01-spec/01-12-core-calculus.md`・`docs/design/07-quality/07-04-formal-semantics.md` | 新しい `io_resolution`、旧模型の対応、`CoreSetting` の範囲 |

### 申し送り

- 四規則の前提の供給の方法（仮定側の行の検査に資源関数の署名の形を加えるか、信頼条件を足すか）を設計者に諮る。
- 実入口からの `CoreSetting` は未着手である。所要は 2〜4時間と見込む。上の表の等式と三つの補題が要る。
- 実入口の定理（受理から構成の観測と停止の対応を与える定理）は、上の二つの後に置く。

<details>
<summary>EighthGap.lean</summary>

```lean
import Benitoite.Exchange.CheckInput
import Benitoite.Release.Refinement.Surface.PredicateSimulationEvents
import Benitoite.Release.Refinement.Surface.PredicateSimulationSourceCode
import Benitoite.Release.Refinement.Surface.PredicateSimulationConfigReplies

open Benitoite.Release.Refinement Benitoite.Release.Refinement.Surface
open Benitoite.Release.Refinement.Surface.PredicateSimulation

/-! 解決の前の側にどの不変条件を足しても、現在の応答の契約の下では応答段の資源表を一致させられない対照。
処理系が受理する `Random.shuffle(xs: [lambda() -> Boolean{b | b = true} return Float32.isFinite(n: 0.0f32)])` の
解決前後の引数を使う。 -/
namespace EighthGap
noncomputable section
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

def source : Surface.Program := { defs := fun _ => none, cons := fun _ => none }

def body : Block :=
  .last (.call (.primName "Float32.isFinite" [] [] []) [some "n"] [0] (.cons (.literal (.float32 0)) .nil))

def rows := PredicateRowCollection.collectAvoid source (Identity.preorderBlock body) []

def resolvedBody := PredicateProjectionCalls.resolveBlock rows source body

def runtime : Tel := Capture.empty.closeTel (lambdaShape [] [])

def thunk (code : Block) : Val :=
  .closure runtime (.mk Capture.empty (desugarBlock (fun _ _ => none) .tail code))

def rawArgs : List Val := [.list [thunk body]]
def readyArgs : List Val := [.list [thunk resolvedBody]]

/-! ## 契約の表で型の付く引数だけに資源表の保存を課す応答 -/

/-- 応答の契約の表 `D` と核 `Q` で、`Random.shuffle` の引数が `BuiltinArgs` を満たす。 -/
def Typed (Q : Benitoite.Release.Refinement.Program) (D : Builtins) (ts : List Ty) (es : List Eff) (ws : List Val) : Prop :=
  ∃ Ψ sg rs a e, D.sig "Random.shuffle" = some sg ∧ BuiltinArgs Q D Ψ "Random.shuffle" sg ts es rs ws a e

def opened (R : ResourceState) : ResourceState := R.set 0 ⟨.opaque "File.Reader" 0, .open, .reader⟩

/-- 型の付く引数では資源表を保ち、型の付かない引数では資源表を変える。 -/
def nextResource (Q : Benitoite.Release.Refinement.Program) (D : Builtins) (ts : List Ty) (es : List Eff) (ws : List Val)
    (R : ResourceState) : ResourceState := by
  classical
  exact if Typed Q D ts es ws then R else opened R

def skewed (Q : Benitoite.Release.Refinement.Program) (D : Builtins) (reply : Builtins.StatefulResponses) : Builtins.StatefulResponses :=
  {reply with ioResponse := fun b ts es ws R out obs after =>
    if b = "Random.shuffle" then out = .err "stopped" ∧ obs = [] ∧ after = nextResource Q D ts es ws R
    else reply.ioResponse b ts es ws R out obs after}

private theorem opened_changed : opened ResourceState.empty ≠ ResourceState.empty := by
  intro same
  have point := congrFun same 0
  simp [opened, ResourceState.set, ResourceState.empty] at point

private theorem skewed_typed_step {P Q B D σ reply μ sg ts ws} {q : Closure}
    (sig : B.sig "Random.shuffle" = some sg) (kind : sg.kind = .io)
    (view : q.view = .app (.prim "Random.shuffle" ts [] []) ws)
    (typed : Typed Q D (Ty.normTys ts) [] ws)
    {label last} (step : ConfigStep P B σ (skewed Q D reply) (.run q [] μ, ResourceState.empty) label last) :
    last = (.error ["stopped"] [] μ, ResourceState.empty) := by
  cases step <;> simp_all [State.ResourceIndependent, PrimKind.Internal, skewed, nextResource, Ty.normTys_eq_map]
  cases ‹SplitAt _ [] _ _ _ _›
  simp_all

private theorem terminal_error_no_step {P B σ reply μ label next R} :
    ¬ ConfigStep P B σ reply (.error ["stopped"] [] μ, R) label next := by
  intro step
  cases step with
  | E_Ordinary _ step => cases step

/-- 型の付く引数の呼出しからの構成の有限列は、資源表を変えない。 -/
theorem skewed_typed_trace {P Q B D σ reply μ sg ts ws} {q : Closure}
    (sig : B.sig "Random.shuffle" = some sg) (kind : sg.kind = .io)
    (view : q.view = .app (.prim "Random.shuffle" ts [] []) ws)
    (typed : Typed Q D (Ty.normTys ts) [] ws)
    {events last} (steps : ConfigSteps P B σ (skewed Q D reply) (.run q [] μ, ResourceState.empty) events last) :
    last.resources = ResourceState.empty := by
  cases steps with
  | nil => rfl
  | cons step rest =>
    rw [skewed_typed_step sig kind view typed step] at rest
    cases rest with
    | nil => rfl
    | cons step _ => exact (terminal_error_no_step step).elim

/-- 元の状態と対応先の状態を含むどの関係でも、応答段の対応は成り立たない。
`Rel` には、解決の前の側の任意の不変条件（篩を消した型付けなど）を含めてよい。使う前提は、
元の引数が契約の表で `BuiltinArgs` を満たさないことと、対応先の引数が満たすことだけである。 -/
theorem skewed_no_reply_forward {eventLists : List Event → List Event → Prop}
    {P Q B D σ reply μ sg ts} {q r : Closure} (Rel : State → State → Prop)
    (sigLeft : B.sig "Random.shuffle" = some sg) (sigRight : D.sig "Random.shuffle" = some sg)
    (kind : sg.kind = .io)
    (left : q.view = .app (.prim "Random.shuffle" ts [] []) rawArgs)
    (right : r.view = .app (.prim "Random.shuffle" ts [] []) readyArgs)
    (untyped : ¬ Typed Q D (Ty.normTys ts) [] rawArgs)
    (typedReady : Typed Q D (Ty.normTys ts) [] readyArgs)
    (related : Rel (.run q [] μ) (.run r [] μ)) :
    ¬ ConfigTrace.RelatedReplyForward eventLists P B Q D σ (skewed Q D reply) (skewed Q D reply)
      Rel (ResourceWF Q D) := by
  intro forward
  have reads : State.ReadsReply B (.run q [] μ) := by
    simp [State.ReadsReply, left, sigLeft, kind, NoHandler]
  have own : ConfigStep P B σ (skewed Q D reply) (.run q [] μ, ResourceState.empty)
      (some (.io "Random.shuffle" rawArgs (.err "stopped") []))
      (.error ["stopped"] [] μ, opened ResourceState.empty) :=
    .E_IOErr (ts := ts) (es := []) (rs := []) (ws := rawArgs) left sigLeft (.inl kind)
      (by simp [NoHandler]) (by
        simp only [skewed]
        rw [if_pos trivial]
        refine ⟨trivial, trivial, ?_⟩
        simp only [nextResource, List.map_nil]
        rw [if_neg (show ¬ Typed Q D (Ty.normTys ts) (List.map Eff.norm []) rawArgs from untyped)])
  obtain ⟨_, _, _, steps, _, eq, _⟩ := forward related (ResourceWF.empty Q D) reads own
  exact opened_changed (eq.trans (skewed_typed_trace sigRight kind right typedReady steps))

/-! ## 実際の篩の解決で対応する二状態 -/

def shuffleCall (ts : List Ty) (ws : List Val) : Closure :=
  .mk Capture.empty (.app (.prim "Random.shuffle" ts [] []) ws)

private theorem lowered : resolvedBody = .last
    (.partialCall (.primName "%Predicate.0" [] [] []) [] (.expr none 0 (.literal (.float32 0)) .nil)
      ((.floating .binary32 .finite : PredicateRows.Entry).result (.float32 0)) Eff.empty) := by cbv

theorem args_rel : Values source rows rawArgs readyArgs := by
  refine .cons (.list (.cons (.closure (.mk (.refl _) ?_)) .nil)) .nil
  apply source_block (p := source) (rows := rows) (fun _ _ => none) .tail body
  change SafeBlock resolvedBody
  rw [lowered]
  simp [SafeBlock, SafeExpr, SafeHoles]

theorem related_shuffle_states (ts : List Ty) :
    StateRel source rows (.run (shuffleCall ts rawArgs) [] Store.empty)
      (.run (shuffleCall ts readyArgs) [] Store.empty) :=
  .run (.mk (.mk .nil) (.app (.primitive _ _ _ _) args_rel)) .nil (StoreRel.empty _ _)

theorem raw_state_avoids_names (ts : List Ty) :
    NoGeneratedKeys rows (.run (shuffleCall ts rawArgs) [] Store.empty) := by
  refine ⟨?_, by simp [ContAvoid], StoreAvoid.empty _⟩
  change NamesAvoid (rows.map Prod.fst) (PredicateGeneratedNames.closureNames (shuffleCall ts rawArgs))
  have names : PredicateGeneratedNames.closureNames (shuffleCall ts rawArgs) =
      ["Random.shuffle", "Float32.isFinite"] := by with_unfolding_all rfl
  rw [names]
  intro name member present
  obtain ⟨⟨key, row⟩, mem, rfl⟩ := List.mem_map.mp present
  have pre := PredicateRowCollection.collectAvoid_prefix mem
  simp only [List.mem_cons, List.not_mem_nil, or_false] at member
  have shuffleName : "Random.shuffle".startsWith "%Predicate." = false := by cbv
  have finiteName : "Float32.isFinite".startsWith "%Predicate." = false := by cbv
  rcases member with same | same
  · change key = _ at same; subst same; rw [shuffleName] at pre; cases pre
  · change key = _ at same; subst same; rw [finiteName] at pre; cases pre

/-- 前回の差し替えた応答は、終点の資源表を含めた `io_resolution` を満たさない。 -/
theorem skewed_fails_resolution {Q D reply ts}
    (untyped : ¬ Typed Q D ts [] rawArgs) (typedReady : Typed Q D ts [] readyArgs) :
    ¬ ReplyRespectsResolution (· = "Random.shuffle") (skewed Q D reply) := by
  intro h
  have left : (skewed Q D reply).ioResponse "Random.shuffle" ts [] rawArgs ResourceState.empty
      (.err "stopped") [] (opened ResourceState.empty) := by
    simp only [skewed]
    rw [if_pos trivial]
    refine ⟨trivial, trivial, ?_⟩
    simp only [nextResource]
    rw [if_neg untyped]
  obtain ⟨out', _, right⟩ := (h (source := source) (rows := rows) rfl args_rel).1 left
  have same : opened ResourceState.empty = ResourceState.empty := by
    have r := right
    simp only [skewed] at r
    rw [if_pos trivial] at r
    have e := r.2.2
    simp only [nextResource] at e
    rw [if_pos typedReady] at e
    exact e
  exact opened_changed same

/-- 同じ前提の下で、差し替えた応答は篩の模倣の応答の契約を満たさない。 -/
theorem skewed_contract_rejected {Q D reply ts sg}
    (untyped : ¬ Typed Q D ts [] rawArgs) (typedReady : Typed Q D ts [] readyArgs)
    (found : D.sig "Random.shuffle" = some sg) (kind : sg.kind = .io) :
    ¬ CompletedSimulationResponseContract Q D (skewed Q D reply) := by
  intro contract
  apply skewed_fails_resolution (reply := reply) untyped typedReady
  intro source rows b ts' es xs ys R name related
  subst name
  exact contract.io_resolution ⟨.inl (by decide), sg, found, .inl kind⟩ related

/-- 対応先の状態が型付きなら、解決前の側に何を足しても、篩の模倣の不変条件は応答段の対応を持たない。 -/
theorem no_reply_forward_at_typed_right {P Q B D σ effect reply sg}
    (ts : List Ty) (LeftInv : State → Prop)
    (leftInv : LeftInv (.run (shuffleCall ts rawArgs) [] Store.empty))
    (sigLeft : B.sig "Random.shuffle" = some sg) (sigRight : D.sig "Random.shuffle" = some sg)
    (kind : sg.kind = .io)
    (hQ : Q.WellFormed) (hQD : Q.WellTyped D) (hD : D.CoreAssumptions Q)
    (untyped : ¬ Typed Q D (Ty.normTys (ts.map Capture.empty.closeTy)) [] rawArgs)
    (typed : StateTyE Q D σ effect (.run (shuffleCall ts readyArgs) [] Store.empty)) :
    ¬ ConfigTrace.RelatedReplyForward (EventsRel source rows) P B Q D σ (skewed Q D reply) (skewed Q D reply)
      (fun s t => InvariantRel source rows Q D σ effect s t ∧ LeftInv s) (ResourceWF Q D) := by
  have view : (shuffleCall ts readyArgs).view =
      .app (.prim "Random.shuffle" (ts.map Capture.empty.closeTy) [] []) readyArgs := rfl
  obtain ⟨Ψ, a, e, args⟩ := StateTyE.builtin_args (rs := []) hQ hQD hD typed view sigRight
  have typedReady : Typed Q D (Ty.normTys (ts.map Capture.empty.closeTy)) [] readyArgs :=
    ⟨Ψ, sg, [], a, e, sigRight, by simpa using args⟩
  exact skewed_no_reply_forward (ts := ts.map Capture.empty.closeTy) _ sigLeft sigRight kind rfl rfl untyped typedReady
    ⟨⟨related_shuffle_states ts, raw_state_avoids_names ts, typed⟩, leftInv⟩

/-! ## 解決前の引数は契約の表の型付けを満たさない（整形式のストアの型付けの場合） -/

def truePred : Pred := .compare .boolean .eq (.var 0) (.boolean true)
def resultTy : Ty := .refined (.base .boolean) truePred
def thunkTy : Ty := .dependentFn (.done resultTy Eff.empty)
def rawCode : Comp := .app (.prim "Float32.isFinite" [] [] []) [.const (.float32 0)]

theorem raw_lowered : desugarBlock (fun _ _ => none) .tail body = rawCode := by
  rfl

private theorem bool_cannot_imply_result {P : Benitoite.Release.Refinement.Program} :
    ¬ Ty.LeQ P [] [] (.base .boolean) resultTy := by
  intro narrowed
  have present : truePred ∈ resultTy.assume := by
    simp [resultTy, truePred, Ty.assume, Ty.core, Ty.carrierFacts, Ty.refinementPredicates, Pred.conjuncts]
  have entail : Entails [] truePred := by
    simpa [Ty.assume, Ty.core, Ty.carrierFacts, Ty.refinementPredicates, Ctx.facts] using
      narrowed.assume truePred present
  have semantic := entail.sound (fun _ => some (.boolean false)) (by intro q absent; cases absent)
  have impossible : truePred.interpret (fun _ => some (.boolean false)) = false := by decide
  rw [impossible] at semantic
  cases semantic

/-- 公開の `Float32.isFinite` の署名の下では、`Float32.isFinite(0)` の結果型は `Boolean` より狭くならない。 -/
theorem raw_code_boolean {P B Ψ R a e L s ε} (sig : B.sig "Float32.isFinite" = some s)
    (tel : instantiatedTel (Tel.instR [] s.tel) [] [] =
      .param "n" (.base .float32) (.done (.base .boolean) ε))
    (typed : HasTypeCQ P B Ψ Benitoite.Release.Qempty [] [] [] R rawCode a e L) : Ty.LeQ P [] [] (.base .boolean) a := by
  have ground : ∀ w ∈ [Val.const (.float32 0)], w.Ground := by
    intro w member
    rw [List.mem_singleton.mp member]
    trivial
  obtain ⟨r, _, args, le, _⟩ := typed.primitive_call (ts := []) (es := []) (rs := []) ground rfl sig
  have applied := args.arguments
  change HasTypeTelArgsQ P B Ψ Benitoite.Release.Qempty [] [] [] [Val.const (.float32 0)]
    (instantiatedTel (Tel.instR [] s.tel) [] []) _ _ at applied
  rw [tel] at applied
  cases applied with
  | param _ _ tail =>
    rw [Tel.bind_done] at tail
    have boolean : (Ty.base .boolean).bind (Tel.argumentsEnv (.const (.float32 0))) = .base .boolean := by
      simp [Ty.bind, Ty.rawBind, Ty.norm]
    rw [boolean] at tail
    cases tail
    exact le

private theorem closed_pred_fixed {p : Pred} (h : Pred.WF 0 p) (σ : ObservationEnv) : predBind σ p = p :=
  (Pred.bind_congr (Pred.varsIn_mono h (fun i hi => absurd hi (Nat.not_lt_zero i)))).trans (predBind_id p)

/-- 整形式のストアの型付けでは、解決前の引数は `List[() -> Boolean{b | b = true}]` の引数にならない。 -/
theorem raw_not_argument_wf {Q D Ψ sg rs a e s n rest ε}
    (values : Builtins.ValueAssumptions Q D) (store : Ψ.WF)
    (finite : D.sig "Float32.isFinite" = some s)
    (tel : instantiatedTel (Tel.instR [] s.tel) [] [] =
      .param "n" (.base .float32) (.done (.base .boolean) ε))
    (noRanges : sg.rkinds = [])
    (shape : instantiatedTel (Tel.instR [] sg.tel) [thunkTy.norm] [] = .param n (.list thunkTy.norm) rest) :
    ¬ BuiltinArgs Q D Ψ "Random.shuffle" sg [thunkTy.norm] [] rs rawArgs a e := by
  intro args
  have rsNil : rs = [] := by
    have length := args.ranges.1
    rw [noRanges] at length
    exact List.eq_nil_of_length_eq_zero length
  subst rsNil
  have applied := args.arguments
  rw [shape] at applied
  cases applied with
  | param _ listTyped _ =>
    obtain ⟨element, each, core, coreEq, elementLe⟩ := listTyped.inv_list rfl
    have coreIs : core = thunkTy.norm := by
      simpa [Ty.listCore] using coreEq.symm
    subst coreIs
    cases each with
    | cons closureTyped _ =>
      obtain ⟨t, u, _, runtimeShape, closure, fnCore, closureLe⟩ := closureTyped.inv_closure rfl
      obtain ⟨w, wCore, uw⟩ := elementLe.fnCore fnCore
      have wEq : w = Tel.norm (.done resultTy Eff.empty) := by
        simpa [thunkTy, Ty.norm, Ty.fnCore_foldFn] using wCore.symm
      subst wEq
      have tw := closureLe.trans uw
      cases closure with
      | @mk _ _ _ Γ Φ t0 capOk bodyTy ann closedAnn =>
        cases capOk with
        | mk _ len _ _ facts _ _ entailed =>
          have gammaNil : Γ = [] := by
            have len0 : Γ.length = 0 := len.symm.trans rfl
            exact List.eq_nil_of_length_eq_zero len0
          subst gammaNil
          cases t0 with
          | param x p rest =>
            have inputs := runtimeShape.inputs
            simp [runtime, lambdaShape, Ty.toTel, Capture.closeTel, Tel.bind, Tel.rawBind, Tel.norm,
              Tel.SameInputs] at inputs
          | done r0 f0 =>
            rw [Capture.closeTel, Tel.bind_done] at tw
            obtain ⟨b, f, normEq, resultLe, _⟩ := tw.done_outputs
            have bEq : b = resultTy.norm := by
              exact (by simpa [Tel.norm] using normEq.symm : b = resultTy.norm ∧ f = Eff.empty.norm).1
            subst bEq
            have r0wf : Ty.WF 0 0 0 r0 := by
              have h := ann.wf
              simp only [Ty.WF, Tel.WF] at h
              exact h.1
            have closed : r0.bind (valEnv Capture.empty.env) = r0.norm :=
              Ty.subst_values_of_wf_zero r0wf Capture.empty.env
            rw [closed] at resultLe
            have toResult : Ty.LeQ Q [] [] r0 resultTy :=
              .trans (.convert (Ty.norm_idem r0).symm) (.trans resultLe (.convert (Ty.norm_idem _)))
            cases bodyTy with
            | done bodyTyped =>
              rw [raw_lowered] at bodyTyped
              have strengthened := bodyTyped.weaken_conditions (Ξ := []) values store.hide (by
                intro p member
                have holds := entailed p (List.mem_append_right _ member)
                rw [closed_pred_fixed (facts p member).1] at holds
                have e : Entails [] p := by simpa using holds
                rw [show hideConts ([] : Ctx) = [] from rfl, show Ctx.facts ([] : Ctx) = [] from rfl]
                simpa using e)
              exact bool_cannot_imply_result ((raw_code_boolean finite tel strengthened).trans toResult)

/-! ## 実入口の表の欄からの形 -/

theorem finite_tel_of_fields {s : PrimSig} (names : s.names = ["n"]) (params : s.params = [.base .float32])
    (ret : s.ret = .base .boolean) :
    ∃ ε, instantiatedTel (Tel.instR [] s.tel) [] [] =
      .param "n" (.base .float32) (.done (.base .boolean) ε) := by
  simp [PrimSig.tel, names, params, ret, signatureTel, instantiatedTel,
    Tel.instR,Tel.substRAt,Tel.mapRanges,
    Tel.bind,Tel.rawBind,Ty.rawBind,rawBindTys,Eff.rawBind,Tel.norm,Ty.norm,Ty.normTys,
    Eff.norm,Eff.empty,typeEnvAt,SubstEnv.up,substAtoms_nil,instAtoms_nil,rowFails,
    Ty.toTel,Ty.shiftV,Eff.shiftV,shiftVTys]

theorem shuffle_shape_of_fields {s : PrimSig} (names : s.names = ["xs"]) (params : s.params = [.list (.tvar 0)])
    (ret : s.ret = .list (.tvar 0)) :
    ∃ rest, instantiatedTel (Tel.instR [] s.tel) [thunkTy.norm] [] = .param "xs" (.list thunkTy.norm) rest := by
  simp [PrimSig.tel, names, params, ret, signatureTel, instantiatedTel,
    Tel.instR,Tel.substRAt,Tel.mapRanges,
    Tel.bind,Tel.rawBind,Ty.rawBind,Tel.norm,Ty.norm,
    typeEnvAt,SubstEnv.up,Ty.norm_idem]

#print axioms finite_tel_of_fields
#print axioms shuffle_shape_of_fields

/-- 実入口の表の欄が採取の値なら、整形式のストアの型付けで解決前の引数は型付かない。 -/
theorem raw_not_argument_of_fields {Q D Ψ sg rs a e s}
    (values : Builtins.ValueAssumptions Q D) (store : Ψ.WF)
    (finite : D.sig "Float32.isFinite" = some s)
    (finiteNames : s.names = ["n"]) (finiteParams : s.params = [.base .float32])
    (finiteRet : s.ret = .base .boolean)
    (shuffleNames : sg.names = ["xs"]) (shuffleParams : sg.params = [.list (.tvar 0)])
    (shuffleRet : sg.ret = .list (.tvar 0)) (noRanges : sg.rkinds = []) :
    ¬ BuiltinArgs Q D Ψ "Random.shuffle" sg [thunkTy.norm] [] rs rawArgs a e := by
  obtain ⟨ε, tel⟩ := finite_tel_of_fields finiteNames finiteParams finiteRet
  obtain ⟨rest, shape⟩ := shuffle_shape_of_fields shuffleNames shuffleParams shuffleRet
  exact raw_not_argument_wf values store finite tel noRanges shape

/-- 実際の呼出しの型引数 `[thunkTy]` は、応答に渡すときに `[thunkTy.norm]` になる。 -/
theorem call_types : Ty.normTys ([thunkTy].map Capture.empty.closeTy) = [thunkTy.norm] := by
  have wf : Ty.WF 0 0 0 thunkTy := by
    simp [thunkTy, resultTy, truePred, Ty.WF, Tel.WF, Eff.WF, Pred.WF, Eff.empty, Pred.VarsIn, Term.VarsIn,
      Ty.NotContCore, Ty.core, Ty.WFList, Eff.Canonical, Eff.norm, Benitoite.Release.Order.sortUnique]
  simp [Capture.closeTy, Ty.subst_values_of_wf_zero wf, Ty.normTys_eq_map, Ty.norm_idem]

#print axioms raw_not_argument_of_fields
#print axioms call_types

#print axioms raw_not_argument_wf

#print axioms skewed_fails_resolution
#print axioms skewed_contract_rejected
#print axioms skewed_no_reply_forward
#print axioms no_reply_forward_at_typed_right
#print axioms args_rel

end
end EighthGap
```

</details>

<details>
<summary>ResourceTable2.lean</summary>

```lean
import Benitoite.Exchange.CheckInput
import Benitoite.Exchange.StandardCatalog

open Lean Benitoite.Exchange
open Benitoite.Release.Refinement
namespace SeventhTable
set_option maxRecDepth 4096

private def readJson (name : String) : IO Json := do
  IO.ofExcept (Json.parse (← IO.FS.readFile ("tests/try-exchange/" ++ name)))

private def check : IO Unit := do
  let doc ← V19.loadStandardDocument
  let raw ← readJson "corpus19.json"
  let builtins ← readJson "builtins.json"
  let stdlib ← readJson "stdlib.json"
  let B ← IO.ofExcept do
    let (_, [(input, row, refs)]) ← doc.readInputs raw builtins stdlib
      | throw "expected one golden input"
    let normalized ← CheckInput.normalizeV19 doc.catalog input refs
    let (input, b, s) ← doc.materialize row refs normalized
    let entry ← (CheckInput.checkCanonical input b s doc.operators).mapError (fun e => "positive input: " ++ e)
    pure entry.val.input.B
  for name in ["File.closeReader", "File.closeWriter", "Network.Http.closeListener", "Network.Http.closeExchange", "Network.Http.requestOf"] do
    match B.sig name with
    | none => IO.println s!"{name}: none"
    | some s =>
      let ps := match s.params with
        | [.opaque o _] => s!"[opaque {o}]"
        | [.scoped o _ _] => s!"[scoped {o}]"
        | [.data d _] => s!"[data {d}]"
        | ps => s!"other ({ps.length})"
      let rt := match s.ret with
        | .data d [.base .unit, .opaque o _] => s!"data {d}[Unit, opaque {o}]"
        | .data d [.base .unit, .data e _] => s!"data {d}[Unit, data {e}]"
        | .data d [a, b] => s!"data {d}[?, ?]"
        | .data d _ => s!"data {d}"
        | .opaque o _ => s!"opaque {o}"
        | _ => "other"
      IO.println s!"{name}: ret {rt} names {s.names}"
      IO.println s!"{name}: closeKind {decide (s.kind = Benitoite.Release.Refinement.PrimKind.resourceClose)} requestKind {decide (s.kind = Benitoite.Release.Refinement.PrimKind.resourceRequest)} composed {decide (name ∈ Benitoite.Release.Refinement.StandardModel.nameLists.composed)} params {ps}"
#eval check
end SeventhTable
```

</details>

## 続き（九回目）

基準は `8c02d758d`（八回目の変更を取りまとめがコミットした版）。担当は Claude。設計者は 2026-11-22 に、四規則の前提を、仮定側の行の検査に資源関数の署名の形を加えて受理から得る案に決めた。この節は途中経過である。

### 仮定側の行の検査に加えた形

`CompletionAgreement.ResourceSignatureShape` を定め、`AssumedRowShape` の欄 `resourceSignature` にした。明示 close と要求取得の区分の行について、次を検査する（`checkResourceSignature`）。

| 欄 | 条件 |
|---|---|
| `argument` | 引数の名前が一つで、引数の型が不透明な型一つである |
| `closeResult` | close の結果が `Result[Unit, e]` であり、`e` は範囲の種類を持たない不透明な型である |

`checkAssumedRowShape` はこの検査を区分が close か要求取得の行にだけ行い、形が違えば理由を付けて断る。`AssumedRowShape.of_fields` は範囲の種類の欄の等号でこの欄を移す。

受理が狭まるのは、処理系が書き出さない形の交換の入力に限ることを、次で確かめた。

- 実入口の検査器は、入力の参照範囲によらず、埋め込んだ版19のカタログの対象内の全583行から仮定側の行を作る。版19の試料（`corpus19.json`）で `checkCanonical` は受理し、資源関数の五行の形は表のとおりである（`ResourceTable2.lean`）。
- 処理系が書き出した六入口の試料は、今回の検査を足した後も受理された（`test_six_entries_accept_new_try_information`）。

| 名前 | 区分 | 引数 | 結果 |
|---|---|---|---|
| `File.closeReader` | close | `File.Reader` | `Result[Unit, IOError]` |
| `File.closeWriter` | close | `File.Writer` | `Result[Unit, IOError]` |
| `Network.Http.closeListener` | close | `Http.Listener` | `Result[Unit, NetworkError]` |
| `Network.Http.closeExchange` | close | `Http.Exchange` | `Result[Unit, NetworkError]` |
| `Network.Http.requestOf` | 要求取得 | `Http.Exchange` | `Benitoite.Network.Http.Request` |

### 資源関数の結果の形

`BuiltinResponse.lean` に、資源関数の応答の契約から結果の形を取り出す補題を加えた。

- `ResourceFunction.Response.close_outcome`: close の結果は `Result.Ok(())`、値を一つ持つ `Result.Error`、実行時エラーのどれかである。
- `ResourceFunction.Response.request_outcome`: 要求取得の正常な結果は、資源表の Exchange の行が保持する要求である。

### 残り

| 残り | 内容 |
|---|---|
| `ResourceCallsAgree` の導出 | 引数の形から両側の引数の一致（`held_input_equal`）、close の失敗値の名前の不在（`Result.Error` の構成子の宣言と不透明な定数）、要求の値の名前の不在（`Benitoite.Network.Http.Request` の record と `Pair` の構成子が標準の宣言だけであること。`StandardModel.Includes` の `consClosed` から得る） |
| 実入口からの `CoreSetting` | `predicateOverlay B₀ rows = B`、`resolveProgram rows`、`collected_linked_avoid` の広げ、始点の対応 |
| 実入口の定理と監査 | 受理から構成の観測と停止の対応を与える定理、01-12 と 07-04、既定ビルドと公理の監査 |

### 検査

| 対象 | 結果 |
|---|---|
| 既定のビルド | `remote-lake.sh claude-r50 build`。`Build completed successfully (2705 jobs).`、終了0、実行2611秒（`CompletionAgreement` の変更で依存する段を作り直した）。`sorry` の警告と `error` の行は0件。新しい4件の宣言と `checkCanonical_complete_sound` の公理は `propext`・`Classical.choice`・`Quot.sound` の範囲で、`sorryAx` は0件 |
| 実入口の表 | `remote-lake.sh claude-r50 env lean -M 12288 <tmp>/ResourceTable2.lean`。終了0。版19の試料で `checkCanonical` が受理し、五行の形を表のとおりに読んだ |
| 六入口の受理 | `remote-run.sh claude-r50` で `python3 -I formal/tests/test_try_exchange.py -v TryExchangeTests.test_six_entries_accept_new_try_information`。`Ran 1 test in 29.483s`、`OK` |

### 編集の範囲の追加

| ファイル | 変更 |
|---|---|
| `formal/Benitoite/Exchange/CompletionAgreement.lean` | `ResourceSignatureShape`、`checkResourceSignature`、`AssumedRowShape.resourceSignature` |
| `formal/Benitoite/Release/Refinement/BuiltinResponse.lean` | `close_outcome`・`request_outcome` |
| `docs/design/07-quality/07-04-formal-semantics.md` | 実入口の検査器の資源関数の形の検査 |

## 続き（十回目）

基準は `fbadfad31`（九回目の変更を取りまとめがコミットした版）。担当は Claude。この節は途中経過であり、区切るたびに書き足す。

### `ResourceCallsAgree` の導出

`Surface/PredicateSimulationResourceCalls.lean` に、仮定を足さずに `ResourceCallsAgree` を導く `ResourceCallsAgree.of_shapes` を置いた。前提は、状態付きの信頼条件 `StatefulCoreAssumptions`、標準の宣言の含有 `StandardModel.Includes`、資源関数の行の署名の形 `ResourceFunctionShape` の三つである。

| 結論の部分 | 根拠 |
|---|---|
| 両側の引数が等しい | 署名の引数が不透明な型一つなので、対応先の引数は一つで、型の芯が不透明な型である（`resource_args`）。`held_input_equal` で元の引数も同じ値になる |
| close の `Result.Ok(())` | 名前を持たない |
| close の `Result.Error(v)` | 結果の注釈の芯は `Result[Unit, 不透明な型]` である。`Result.Error` の宣言は標準の `[tvar 1]` であり、型引数の比較はどの変性でも保持の型を保つ（`typeArgsLe_holds`）。保持の型の値は定数か検査済みの値である（`held_value_avoid`）。valKind の条件は使わない |
| 要求取得の結果 | 資源表の Exchange の行の要求であり、`ResourceWF` が `Benitoite.Network.Http.Request` に型付ける。`Includes` の `consClosed` により、利用者のプログラムはこの data 型と `Pair` に構成子を足せない。欄は文字列・`List[Pair[String, String]]`・バイト列である（`request_value_avoid`） |

`Exchange/CheckInputSimulation.lean` の `checkCanonical_resource_shapes` は、実入口の完成表の資源関数の行が仮定側のカタログの行であり、九回目に足した `AssumedRowShape.resourceSignature` の形を持つことを示す。合成側は `Primitive.legacyKind`、内部行は純粋の区分である。`checkCanonical_resource_calls` は、受理と `CompletedSimulationResponseContract` から、同じ完成表と応答で任意の元のプログラムと行の `ResourceCallsAgree` を与える。

### 実入口からの `CoreSetting` で見つけた差

八回目の表は `predicateOverlay B₀ rows = B` を要るとした。`B₀` を内部行のない完成表 `complete L₀ T A₀` にすると、この等式は成り立たない見込みである。`StandardModel.complete` は `ExternalModel.builtins P base` であり、外部応答 `externalResponse` は `ExternalArgs P base` と `Outcome.Carrier P base` を通して、表 `base` の署名で値を型付ける。行を重ねる `predicateOverlay` は署名と純粋な応答だけを差し替え、外部応答は元の表のものを保つ。したがって両辺の外部応答は、内部行の名前を含む値の型付けで異なり得る。

そこで元の表を、完成表 `B` の署名と純粋な応答だけを `B₀` のものにした表 `{B with sig := B₀.sig, delta := B₀.delta}` とする。この表に行を重ねると、署名と純粋な応答が `B` に一致し、残りの欄は `B` のままなので、構造の等号で `B` に等しい。元のプログラムは生成名を含まないので、この表と `B₀` の差（外部応答の型付けが内部行の署名を読むこと）は元の実行に現れない。ただし、その同値は示していない。

### 実入口からの `CoreSetting` と実入口の定理

`Exchange/CheckInput.lean` に `checkCanonical_source` を足した。受理した入力と本体は、述語の解決の前の材料の入力 `q` と本体 `source` を、一つの収集表 `basis.rows` で解決したものである。収集表は `collectAvoid source (sources q source) (forbidden q source ++ extra)` に等しい（`extra` は検査器の表の名前）。`basis.rows` は `Classical.choice` で選んだ値なので、入力の `builtinSource` の `.resolved` の単射性で準備の収集表に等しいことを示した。本体の等式 `resolveMaterials_program` は、材料の定義と実装のメソッドの検索を一つずつ移す。

`Exchange/CheckInputSimulation.lean` の補題は次のとおりである。

| 補題 | 内容 |
|---|---|
| `checkCanonical_overlay` | 元の表 `originalTable B B₀`（`B` の署名と純粋な応答を内部行のない完成表 `B₀` のものにした表）に内部行を重ねると `B` に等しい |
| `checkCanonical_original_sig` | 元の表の署名は `B` の署名の制限である。元の表の `PureResourceFree` に使う |
| `collected_linked_avoid_extra` | `collected_linked_avoid` の避ける名前の一覧を `forbidden ++ extra` に広げた形 |
| `checkCanonical_checkedUnder` | 受理した本体は受理した入力の下で型付けられ、整形式である（`checkCanonical_additions` の証明の一部を公開の形にした） |
| `checkCanonical_coreSetting` | 受理と `CompletedSimulationResponseContract` から、元の表を `.custom` の構成元とする `CoreSetting` を得る。`PureCorrespondence` は `checkCanonical_pure_response` と `catalog_without_row`、参照の組込み名は生成名の接頭辞から得る |
| `checkCanonical_simulation` | 実入口の定理。受理、応答契約、main の宣言 `HasMain ε`、開始条件 `σ.Ready` から、空の資源表と main の開始で、元の表での解決の前の実行と `B` での解決後の実行が、対応する事象列の有限観測（終端の観測と資源表が等しい）と非停止の選択の両方向で対応する |

始点の対応は、`linked_main` と `checkCanonical_resource_sound` の始点の型付け、`main_start_avoid`、同じ main の閉包の値の対応である。元の表の `RowLookup` は、合成側の名前で署名と純粋な応答が `B₀` と一致する `ComposedAgree` から `RowEnv.ofAgree` で作る。

### 完了条件

| 条件 | 結果 |
|---|---|
| `ResourceCallsAgree` の導出 | 完了。`ResourceCallsAgree.of_shapes` と実入口の `checkCanonical_resource_calls`。仮定を足していない |
| 実入口からの `CoreSetting` | 完了。`checkCanonical_coreSetting`。八回目の表の `predicateOverlay B₀ rows = B` は、外部応答の差のため元の表を `originalTable B B₀` に替えて示した |
| 実入口の定理 | 完了。`checkCanonical_simulation`。主な定理の言明は変えていない |
| 01-12・07-04 | 07-04「篩を含む形式化の範囲」の `CoreSetting` の段落の後に導出と実入口の定理の二段落、01-12 の対応する段落の後に一段落を足した。01-12 の ` ```text ` のブロックは変えていない |
| 既定ビルドと公理の監査 | 下の検査のとおり |

### 検査（十回目）

`R` は `<remote-lake> claude-r50` を作業木の `formal/` で呼ぶことを表す。

| 対象 | 結果 |
|---|---|
| 変更した段の局所ビルド | `R build Benitoite.Release.Refinement.Surface.PredicateSimulationResourceCalls`（1120 jobs）、`R build Benitoite.Exchange.CheckInput`（1150 jobs、実行181秒）、`R build Benitoite.Exchange.CheckInputSimulation`（1163 jobs）。いずれも終了0 |
| 既定のビルド | `R build`。`Build completed successfully (2707 jobs).`、終了0。`sorry` の警告と `error` の行は0件 |
| A-L | `R env lean -M 12288 <tmp>/TenthAxioms.lean`。新しい宣言18件と `checkCanonical_complete_sound`・`checkCanonical_resource_sound`・`CoreSetting.config_related_observations`・`config_related_divergence` の計22件が `[propext, Classical.choice, Quot.sound]`、`sorryAx` 0件 |
| 処理系 | Rust の変更なし。処理系と formal/tests の Python の試験は走らせていない（CheckInput の変更は定理の追加だけで、実行する関数を変えていない） |
| 文書 | `git diff --check` 終了0 |

### 申し送り（十回目）

- 元の表 `originalTable B B₀` と内部行のない完成表 `B₀` の差は外部応答だけである。元の本体は生成名を含まないので、元の実行では両者の外部応答の差は現れない見込みだが、その同値は示していない。実入口の定理の元の実行を `B₀` で述べる必要があれば、外部応答の型付けが内部行の署名を読まないことを示す補題が要る。
- `ResourceSignatureShape` の欄 `closeResult` の `valKind e = none` は、名前の不在の証明では使わなかった（保持の型の値は定数か検査済みの値であり、どちらも組込み名を含まない）。検査は残してある。
- 処理系の試験、work、全比較、独立レビューは取りまとめに委ねる。
