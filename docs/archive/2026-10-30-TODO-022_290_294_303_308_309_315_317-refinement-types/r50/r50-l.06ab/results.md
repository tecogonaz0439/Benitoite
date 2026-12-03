# R50-L.06ab の結果

ブランチは `m014/r50-l.06ab`、基準 B_WORK は `0e32b58e35b6c80bfae3e93a703c330bf4ebb858`（L.06z の取り込み）である。

## 変更ファイル

- [MainConfigStepSound.lean](../../../../../formal/Benitoite/Release/Refinement/MainConfigStepSound.lean)（新規）に、資源表を含む構成の実行関数 `configStep`、状態付きの選択関数とその条件、実行関数の健全性（計算から関係への向き）、同じ応答表から選ぶ関数を置いた。
- [Benitoite.lean](../../../../../formal/Benitoite.lean) の `MainStepSound` の次の行に、新しい章の import を一行加えた。
- 本記録を加えた。

単位の行の `Step`・`StepLeafSelection`・`MainStepSound` と、影響の一覧が本単位に割り当てた `ControlLeafSelection`・`ExternalLeafSelection` は変えていない。理由は「計画からのずれ」に書く。

## 加えた定義と定理

| 完全名 | 内容 |
|---|---|
| `StatefulOracle` | 状態付きの選択関数の組。明示 close と要求取得の応答、IO の応答、自動解放の応答の三つを、現在の資源表を受け取る関数として持つ |
| `ConfigStepSelection` | 構成の実行関数の選択の条件。三つの応答は、`ConfigStep` が読む同じ応答表 `reply` の関係に同じ始点の表で応答があるとき、その一つを選ぶ。外部呼出しと新しい場所の条件は `StepSelection` と同じである |
| `unreadOracle`・`unreadRelease` | 資源表によらない状態で従前の実行関数に渡す IO の応答と解放の結果。どちらも読まれないことを `configStep_ordinary` で示した |
| `liftStep`・`releaseConfig` | 状態の一段に変わらない資源表を添える関数と、自動解放の応答から一段を作る関数。後者は `.released` のときだけ事象を出し、失敗があれば停止の状態へ移る |
| `configPrim`・`configRun`・`configStep` | 構成の実行関数。組込みの適用は、純粋な区分を δ（正規鍵が資源関連でない場合に限る）、IO と終了を節か状態付きの IO の応答、明示 close と要求取得を状態付きの資源の応答（正規鍵の照合を含む）で進める。値か脱出を自動解放の枠へ返す場合と、失敗・終了の状態の解放の枠は状態付きの解放の応答で進める。ほかの状態は資源表を保って従前の実行関数を一段進める |
| `configStep_ordinary` | `State.ResourceIndependent` の状態では、`configStep` は従前の `step` の一段に資源表を添えたものに等しい。従前の `step` に渡す IO の応答と解放の結果は任意でよい |
| `ConfigStepSelection.legacy` | 構成の選択の条件から、従前の表から選ぶ IO と解放の関数を使った `StepSelection` を作る |
| `ConfigTyE.step_sound` | 主な定理。プログラムの整形式と型付け、同じ応答表の `StatefulCoreAssumptions`、選択の条件、`ConfigTyE` の下で、`configStep` が返す遷移は `ConfigStep` の遷移である |
| `ConfigStepSoundStatement`・`config_step_sound` | 同じ結論を `ConfigTy` の構成について述べた言明とその証明 |
| `Builtins.StatefulResponses.selectResource`・`selectIO`・`selectReleaseOutcome`・`select` | 同じ応答表の関係に応答があるときその一つを選ぶ関数と、その組 |
| `…selectResource_response`・`…selectIO_response`・`…selectReleaseOutcome_response` | 応答があれば、選んだ組がその関係の応答である |
| `Builtins.StatefulResponses.select_selection` | `reply.select`、`B.selectExternal`、`Store.selectFresh` は `ConfigStepSelection` を満たす |
| `config_step_sound_selected` | 同じ応答表から選ぶ実行関数への `config_step_sound` の適用 |
| `ConfigTyE.selected_primitive_step` | 型付きの構成の組込みの呼出しのうち、純粋・IO・終了・明示 close・要求取得の区分（IO と終了は処理する節がない場合）では、選択の条件を満たす実行関数が遷移を返し、それが `ConfigStep` の遷移である |

非公開の補助は、組込みの適用の分岐の健全性 `ConfigTyE.prim_step_sound` だけである。

## 健全性の証明の分け方

| 状態 | 根拠 |
|---|---|
| `State.ResourceIndependent` の状態 | `configStep_ordinary` で従前の `step`（IO と解放には従前の表から選ぶ関数を渡す）に書き換え、従前の `StateTyE.step_sound` で `Step` を得て `E_Ordinary` に渡す。従前の信頼条件は `StatefulCoreAssumptions` が含む `CoreAssumptions` である |
| 純粋な区分 | 実行関数が正規鍵の不在を照合し、`E_Prim`・`E_Err` に渡す |
| IO と終了 | 節があれば `E_OpPrim`。なければ `io_exists` で応答の存在を得て選択の条件を適用し、`E_IO`・`E_IOErr`・`E_Exit` に渡す。区分と応答が合わない組は実行関数が none を返す |
| 明示 close | 実行関数が正規鍵から資源の種別を読み、引数を一つに限る。`resource_exists` と選択の条件から、選んだ応答が同じ関係に属することを得て `E_ResourceClose`・`E_ResourceCloseErr` に渡す |
| 要求取得 | 実行関数が正規鍵と、選んだ応答の解放の失敗がないことを照合する。`resource_valid` の `request_result` から終点の表が始点の表に等しいことを得て `E_ResourceRequest`・`E_ResourceRequestErr` に渡す |
| ストアと起点を扱う六区分 | 実行関数の分岐を従前の規則（`E_RefNew` など）に移し、`E_InternalPrim` に渡す |
| 解放の枠（値・脱出・失敗・終了） | 継続の型付けから `stateful_release_response_exists` で応答の存在を得て選択の条件を適用し、`E_Release`・`E_EscRel`・`E_ErrRel`・`E_ExitRel` に渡す |

旧の言明 `StepSoundStatement` を資源の区分を持つ表に当てはめる証明は書いていない。資源表によらない状態には、旧の言明の証明が使う定理 `StateTyE.step_sound` を、`StatefulCoreAssumptions` から得た `CoreAssumptions` で適用した。この適用は `ConfigStep.E_Ordinary` が従前の `Step` を包むのと同じ範囲であり、旧進行と違って `LegacyKinds` を要求しない。

## 完了条件と検査

Lean は作業木の `formal/` から、取りまとめの台本（作業木の `formal/` を別機へ送り、そこで `nice -n 10 lake <引数>` を走らせる）で実行した。下の表では台本の名前を `remote-lake`、担当の名前の引数を省いて書く。既定ビルドは `lakefile.toml` の `-M 12288` を使い、一つのファイルの検査にも `-M 12288` を付けた。`<tmp>` は担当の一時の置き場である。

| 完了条件 | 確かめた内容 |
|---|---|
| 状態付きの選択関数を同じ応答関係に結ぶ | `ConfigStepSelection` の三つの応答の条件は、`ConfigStep` の規則が読む同じ `reply` の三つの関係を、同じ始点の資源表で読む。`select_selection` で、同じ応答表から選ぶ関数がこの条件を満たすことを示した。`ConfigTyE.selected_primitive_step` で、状態付きの葉の区分では選んだ応答から実行関数が遷移を返すことを示した |
| `step_sound` の計算から関係への向き | `ConfigTyE.step_sound` と `config_step_sound`。構成のすべての状態の形について、実行関数が返す遷移が `ConfigStep` の遷移であることを示した |
| 既定ビルドが `sorry` なしで通る | 下表のとおり |
| 公理依存の監査（A-L） | 公開の15宣言。許可外の公理と `sorryAx` は各0件 |

| コマンド | 終了と出力 |
|---|---|
| `remote-lake env lean -M 12288 Benitoite/Release/Refinement/MainConfigStepSound.lean` | 最終の実行は終了0、出力なし（誤り・警告・`sorry` の警告は0件）。`[remote-lake] sync=1s run=4s rc=0` |
| `remote-lake build` | 終了0。`✔ [2587/2589] Built Benitoite.Release.Refinement.MainConfigStepSound (4.2s)`、`✔ [2588/2589] Built Benitoite (1.7s)`、`Build completed successfully (2589 jobs).`、`[remote-lake] sync=1s run=7s rc=0`。記録の中の `declaration uses 'sorry'`・`sorryAx`・`✖`・`error` で始まる行は0件で、新しい章の警告も0件である。基準版の 2588 ジョブに新しい章の一つが加わった |
| `remote-lake env lean -M 12288 <tmp>/R50L06abChecks.lean` | 終了0。`"12 configuration step-function checks"` と下記の A-L の出力。`[remote-lake] sync=1s run=2s rc=0`。`rg -c '^example ' <tmp>/R50L06abChecks.lean` は `12`。誤りと警告は0件 |
| `git diff --check 0e32b58e35b6c80bfae3e93a703c330bf4ebb858` | 終了0、出力なし。新規の章は追跡前なので、行末の空白とタブを `grep` で別に調べ、各0件であった |

| 記録（台本の行を除く） | バイト数 | SHA-256 |
|---|---:|---|
| `build` | 381636 | `4d3163e9b66f2b84411385cdd4f50aba9a7ec94a50ce77c804dd722353f50c35` |
| 局所例と A-L | — | `4ace5b3a4349bc47f8f22afc732d2f6893139b81bd30325407623ae0c4bd5771` |

新しい章の単独の検査は、成功の前の6回が終了1であった。1回目は `releaseConfig` の括弧の数の誤りと、IO と終了の二区分で共有した証明の分岐で、区分と応答が合わない組が既に閉じた目標に証明を続けた誤りである。2〜6回目は同じ分岐の閉じ方の誤りで、5・6回目は状態の表示を加えた調査の実行である。合わない組の仮定が `none = some _` の形で残ることを確かめ、`simp` で矛盾を閉じる選択肢を先に置いて直した。局所例の初回は終了1であった。不要な `simp` の引数、`simp` が閉じた後の `rfl`、`oracle` の型の推論の失敗で、いずれも例の側の誤りである。定理の言明は変えていない。最初の版の確認中、要求取得の分岐が選んだ応答の解放の失敗を `_` で読み飛ばしていたので、`none` を照合する形に改めた。改めた後の版で上表の検査をやり直した。

```sh
git diff 0e32b58e35b6c80bfae3e93a703c330bf4ebb858 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

Rust の追加行の検査は終了1、該当0行であった。基準からの Rust のファイルの変更は0件である。

## 試験の作成時の関門

リポジトリの試験の追加・変更は0件である。局所例は一時のファイルに置き、再現の入力を本記録の末尾に載せる。

| 局所例 | 守る契約 | 検出する退行 | 既存の例が届かない理由 | 試験専用の差し込み口 |
|---|---|---|---|---|
| 開いた Reader と解放済みの Reader への明示 close | どちらも解放の事象を一件出し、選んだ応答の終点の表へ進む | 実行関数が解放済みの資源への明示 close を数えない。資源表を始点のまま残す | 従前の実行関数は専用二区分で none を返し、構成の実行関数はなかった | 不要。選択関数を固定した組で公開の `configStep` を評価した |
| 明示 close の応答が終了 | 実行関数は遷移を作らない | 終了の応答から規則にない遷移を作る | 同上 | 不要 |
| 正規鍵が close でない名前の close 区分の呼出し | 実行関数は遷移を作らない | 正規鍵を照合せず、資源の種別を取り違える | 同上 | 不要 |
| 明示 close の後の自動解放 | 解放済みの応答では事象を出さず、表を保つ | 解放済みの自動解放を観測に加える | L.06z の例は関係の側で確かめ、実行関数を扱わない | 不要 |
| 失敗の状態の自動解放の失敗 | 事象を一件出し、失敗を元の列の後ろに加える | 失敗の列の順序や事象の有無を取り違える | 同上 | 不要 |
| IO の区分の呼出しの値と終了 | 値の応答は IO の事象と終点の表へ進み、終了の応答は遷移を作らない | 区分と応答の組の照合を外す | 従前の例は資源表のない IO の応答を使う | 不要 |
| 要求取得 | 選んだ応答の値を返し、事象を出さない | 要求取得に事象を出す | 構成の実行関数の例がなかった | 不要 |
| let の一段 | 非空の資源表をそのまま渡す | 資源表によらない一段で表を空にする | 同上 | 不要 |
| 従前の実行関数の選び方 | 資源表によらない状態の一段は、従前の IO の応答と解放の結果の選び方によらない | 構成の実行関数が従前の表の応答を読む分岐へ流れる | `configStep_ordinary` の言明の系であり、既存の例はない | 不要 |
| 同じ応答表から選ぶ関数 | `ConfigStepSoundStatement` に渡せる | 選択の条件の欄が同じ応答表と食い違う | 同上 | 不要 |

## A-L の出力

`remote-lake env lean -M 12288 <tmp>/R50L06abChecks.lean` の出力である。公理依存なしが1件、残る14件が `[propext, Classical.choice, Quot.sound]` である。非公開の `ConfigTyE.prim_step_sound` は公開の `ConfigTyE.step_sound` が使うので、その公理依存に含まれる。

```text
"12 configuration step-function checks"
'Benitoite.Release.Refinement.configStep' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.configRun' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.configPrim' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.releaseConfig' does not depend on any axioms
'Benitoite.Release.Refinement.configStep_ordinary' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStepSelection.legacy' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE.step_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStepSoundStatement' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_step_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Builtins.StatefulResponses.selectResource_response' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Builtins.StatefulResponses.selectIO_response' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Builtins.StatefulResponses.selectReleaseOutcome_response' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Builtins.StatefulResponses.select_selection' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.config_step_sound_selected' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE.selected_primitive_step' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
```

## 計画からのずれ

単位の行は `Step`・`StepLeafSelection`・`MainStepSound` を編集先に挙げる。本単位は新しい定義と証明を、`MainStepSound` を import する新しい章 `MainConfigStepSound` に置いた。`formal/Benitoite/` の import を辿ると、`Step` に依存する章は760、`StepLeafSelection` には441、`MainStepSound` には131ある。どれを書き換えても既定ビルドの作り直しが広がる。新しい章に置けば、作り直しは新しい章と根の `Benitoite` だけになる。従前の `step`、`StepSelection`、`StateTyE.step_sound` と、`ControlLeafSelection`・`ExternalLeafSelection` の葉の補題は、資源表によらない状態の一段にそのまま使えるので変えていない。二つの葉の章は既定ビルドで従前どおり通った。

組込みの適用のうち、ストアと起点を扱う六区分の分岐は、従前の実行関数の分岐を構成の実行関数に写して持つ。従前の `stepRun` に委ねると、IO の応答を読む分岐との独立性を示すために引数の列を細かく場合分けする必要があり、写した分岐を従前の規則へ移すほうが短いためである。

## 申し送り

- L.06ac：新しい言明 `ConfigStepSoundStatement` と証明 `config_step_sound`、同じ応答表から選ぶ版 `config_step_sound_selected` を渡す。旧の公開言明 `StepSoundStatement` の撤去と公開の言明の切替、01-12「確かめる性質」と 07-04 の写しは L.06ac の割り当てである。撤去のときは、`ConfigTyE.step_sound` が資源表によらない状態に `StateTyE.step_sound`・`StepSelection`・従前の `step` と `Builtins.selectOracle`・`Builtins.selectRelease` を使うので、これらを内部の補題として残すか、同じ内容を移す必要がある。
- L.06ac：再設計の表は「`step_sound` は状態付き選択の成功を同じ `Step` に移す」と書く。本単位の言明は構成の関係 `ConfigStep` に移す形である。`ConfigStep` は資源表によらない一段を `E_Ordinary`、ストアと起点の組込みを `E_InternalPrim` で従前の `Step` から得るので、公開の言明に写すときは `ConfigStep` の名で書く。
- L.06ap：公理監査の対象の `step_sound` には、`ConfigTyE.step_sound` と `config_step_sound` を完全名で加える。
- 取りまとめ：作業末の work、sandbox の外の試験、全比較、独立レビューは未実施である。Rust のファイルを変えていないので、Rust の clippy と統合試験は未実施である。最大常駐量は採取の割り当てがなく未取得である。

## 局所例と A-L の再現

次のコードを `R50L06abChecks.lean` に保存し、上記の `remote-lake env lean -M 12288` に渡す。

<details>
<summary>R50L06abChecks.lean</summary>

```lean
import Benitoite.Release.Refinement.MainConfigStepSound

namespace Benitoite.Release.Refinement
noncomputable section

private def call (b : PrimName) (arg : Val) : Closure :=
  Closure.pure (.app (.prim b [] [] []) [arg])

private def reader : Val := .const (.opaque "File.Reader" 17)
private def readerOpen : ResourceEntry := ⟨.opaque "File.Reader" 17, .open, .reader⟩
private def readerClosed : ResourceEntry := { readerOpen with status := .closed }
private def before : ResourceState := ResourceState.empty.set 17 readerOpen
private def after : ResourceState := before.set 17 readerClosed
private def ok : Val := .con "Result.Ok" [.base .unit, .opaque "IOError" (.fixed .top)] [.const .unit]

/-- 資源の応答・IO・自動解放を固定した選択関数。 -/
private def fixedOracle (resource : Outcome × Option ErrKind × ResourceState)
    (io : Outcome × List Scope.Domain.Target × ResourceState) (release : ReleaseOutcome × ResourceState) :
    StatefulOracle where
  resource _ _ _ _ _ _ := resource
  io _ _ _ _ _ := io
  release _ _ := release

private theorem closeLookup :
    ResourceOperation.lookup "File.closeReader" = some (.call (.close .reader)) := rfl
private theorem requestLookup :
    ResourceOperation.lookup "Network.Http.requestOf" = some (.call .request) := rfl
private theorem readLookup :
    ResourceOperation.lookup "File.readLine" = some (.io .readReader) := rfl

-- 1回目の明示 close: 選んだ応答の終点の表へ進み、解放の事象を一件出す。
example {P B σ x fresh k μ sg io rel} (sig : B.sig "File.closeReader" = some sg)
    (kind : sg.kind = .resourceClose) :
    configStep P B σ (fixedOracle (.val ok, none, after) io rel) x fresh
        (.run (call "File.closeReader" reader) k μ, before) =
      some (some (.release reader none), (.run (Closure.pure (.ret ok)) k μ, after)) := by
  show configRun P B σ _ x fresh _ (Comp.app (.prim "File.closeReader" [] [] []) [reader]) k μ before = _
  simp only [configRun, configPrim, closedRanges, sig, kind, closeLookup, fixedOracle]
  rfl

-- 解放済みの Reader への明示 close も、事象を一件出し、選んだ応答の表（ここでは同じ表）を保つ。
example {P B σ x fresh k μ sg io rel} (sig : B.sig "File.closeReader" = some sg)
    (kind : sg.kind = .resourceClose) :
    configStep P B σ (fixedOracle (.val ok, none, after) io rel) x fresh
        (.run (call "File.closeReader" reader) k μ, after) =
      some (some (.release reader none), (.run (Closure.pure (.ret ok)) k μ, after)) := by
  show configRun P B σ _ x fresh _ (Comp.app (.prim "File.closeReader" [] [] []) [reader]) k μ after = _
  simp only [configRun, configPrim, closedRanges, sig, kind, closeLookup, fixedOracle]
  rfl

-- 明示 close の応答が終了を返す場合、実行関数は遷移を作らない。
example {P B σ x fresh k μ sg io rel} (sig : B.sig "File.closeReader" = some sg)
    (kind : sg.kind = .resourceClose) :
    configStep P B σ (fixedOracle (.exit 3, none, after) io rel) x fresh
        (.run (call "File.closeReader" reader) k μ, before) = none := by
  show configRun P B σ _ x fresh _ (Comp.app (.prim "File.closeReader" [] [] []) [reader]) k μ before = _
  simp only [configRun, configPrim, closedRanges, sig, kind, closeLookup, fixedOracle]

-- 正規鍵が close でない名前を close の区分で呼んでも、実行関数は遷移を作らない。
example {P B σ x fresh k μ sg io rel} (sig : B.sig "File.readLine" = some sg)
    (kind : sg.kind = .resourceClose) :
    configStep P B σ (fixedOracle (.val ok, none, after) io rel) x fresh
        (.run (call "File.readLine" reader) k μ, before) = none := by
  show configRun P B σ _ x fresh _ (Comp.app (.prim "File.readLine" [] [] []) [reader]) k μ before = _
  simp only [configRun, configPrim, closedRanges, sig, kind, readLookup]

-- 明示 close の後の自動解放: 選んだ応答が解放済みなら、事象を出さず表を保って値を返す。
example {P B σ x fresh k μ res io} (w : Val) :
    configStep P B σ (fixedOracle res io (.alreadyClosed, after)) x fresh
        (.run (Closure.pure (.ret w)) (.release reader :: k) μ, after) =
      some (none, (.run (Closure.pure (.ret (closeVal Capture.empty w))) k μ, after)) := rfl

-- 解放を始めた自動解放は事象を一件出し、失敗があれば失敗の列に加えて停止を続ける。
example {P B σ x fresh k μ res io} (rs : List ErrKind) :
    configStep P B σ (fixedOracle res io (.released (some "flush"), after)) x fresh
        (.error rs (.release reader :: k) μ, before) =
      some (some (.release reader (some "flush")), (.error (rs ++ ["flush"]) k μ, after)) := rfl

-- IO の区分の呼出し: 処理する節がなければ、選んだ IO の応答と終点の表へ進み、IO の事象を出す。
example {P B σ x fresh μ sg res rel} (sig : B.sig "File.readLine" = some sg) (kind : sg.kind = .io) :
    configStep P B σ (fixedOracle res (.val ok, [], after) rel) x fresh
        (.run (call "File.readLine" reader) [] μ, before) =
      some (some (.io "File.readLine" [reader] (.val ok) []), (.run (Closure.pure (.ret ok)) [] μ, after)) := by
  show configRun P B σ _ x fresh _ (Comp.app (.prim "File.readLine" [] [] []) [reader]) [] μ before = _
  simp only [configRun, configPrim, closedRanges, sig, kind, fixedOracle, splitHandler]

-- IO の区分の呼出しで応答が終了なら、実行関数は遷移を作らない（終了は exit の区分だけが返す）。
example {P B σ x fresh μ sg res rel} (sig : B.sig "File.readLine" = some sg) (kind : sg.kind = .io) :
    configStep P B σ (fixedOracle res (.exit 1, [], after) rel) x fresh
        (.run (call "File.readLine" reader) [] μ, before) = none := by
  show configRun P B σ _ x fresh _ (Comp.app (.prim "File.readLine" [] [] []) [reader]) [] μ before = _
  simp only [configRun, configPrim, closedRanges, sig, kind, fixedOracle, splitHandler]

-- 要求取得: 選んだ応答の値を返し、事象を出さない。
example {P B σ x fresh k μ sg io rel} (sig : B.sig "Network.Http.requestOf" = some sg)
    (kind : sg.kind = .resourceRequest) (req : Val) :
    configStep P B σ (fixedOracle (.val req, none, before) io rel) x fresh
        (.run (call "Network.Http.requestOf" reader) k μ, before) =
      some (none, (.run (Closure.pure (.ret req)) k μ, before)) := by
  show configRun P B σ _ x fresh _ (Comp.app (.prim "Network.Http.requestOf" [] [] []) [reader]) k μ before = _
  simp only [configRun, configPrim, closedRanges, sig, kind, requestLookup, fixedOracle]

-- 資源表によらない let の一段は、非空の表をそのまま渡す。
example {P B σ oracle x fresh μ} (m n : Comp) :
    configStep P B σ oracle x fresh (.run (Closure.pure (.letIn m n)) [] μ, before) =
      some (none, (.run (Closure.mk Capture.empty m) [.letF (Closure.mk Capture.empty n)] μ, before)) := rfl

-- 資源表によらない状態では、従前の実行関数に渡す IO の応答と解放の結果の選び方によらず、同じ一段を返す。
example {P B σ x fresh s R} (oracle : StatefulOracle) (h : s.ResourceIndependent) (o₁ o₂ : Oracle)
    (r₁ r₂ : Val → Option ErrKind) :
    (step P B σ o₁ x r₁ fresh s).map (liftStep R) = (step P B σ o₂ x r₂ fresh s).map (liftStep R) := by
  rw [← configStep_ordinary (oracle := oracle) h o₁ r₁, configStep_ordinary h o₂ r₂]

-- 同じ応答表から選ぶ関数は、構成の選択の条件を満たし、健全性の定理に渡せる。
example (P : Program) (B : Builtins) (σ : PathEnv) (reply : Builtins.StatefulResponses) :
    ConfigStepSoundStatement P B σ reply reply.select B.selectExternal Store.selectFresh :=
  config_step_sound P B σ reply _ _ _

#eval "12 configuration step-function checks"

end
end Benitoite.Release.Refinement

#print axioms Benitoite.Release.Refinement.configStep
#print axioms Benitoite.Release.Refinement.configRun
#print axioms Benitoite.Release.Refinement.configPrim
#print axioms Benitoite.Release.Refinement.releaseConfig
#print axioms Benitoite.Release.Refinement.configStep_ordinary
#print axioms Benitoite.Release.Refinement.ConfigStepSelection.legacy
#print axioms Benitoite.Release.Refinement.ConfigTyE.step_sound
#print axioms Benitoite.Release.Refinement.ConfigStepSoundStatement
#print axioms Benitoite.Release.Refinement.config_step_sound
#print axioms Benitoite.Release.Refinement.Builtins.StatefulResponses.selectResource_response
#print axioms Benitoite.Release.Refinement.Builtins.StatefulResponses.selectIO_response
#print axioms Benitoite.Release.Refinement.Builtins.StatefulResponses.selectReleaseOutcome_response
#print axioms Benitoite.Release.Refinement.Builtins.StatefulResponses.select_selection
#print axioms Benitoite.Release.Refinement.config_step_sound_selected
#print axioms Benitoite.Release.Refinement.ConfigTyE.selected_primitive_step
```

</details>
