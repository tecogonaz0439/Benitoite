# R50-L.06z の結果

ブランチは `m014/r50-l.06z`、基準 B_WORK は `b7a7fc00115e7f147c9208b5b016833d0cb7c2ac`（L.06y の取り込み）である。

## 変更ファイル

- [MainConfigEffects.lean](../../../../../formal/Benitoite/Release/Refinement/MainConfigEffects.lean)（新規）に、資源表を含む構成のエフェクトの健全性、`Event.Covered` の証明、公開の観測の列に加える解放の事象の数え方を置いた。
- [Benitoite.lean](../../../../../formal/Benitoite.lean) の `MainEffects` の次の行に、新しい章の import を一行加えた。
- 本記録を加えた。

単位の行の [MainEffects.lean](../../../../../formal/Benitoite/Release/Refinement/MainEffects.lean) と、影響の一覧が本単位に割り当てた [BuiltinEffects.lean](../../../../../formal/Benitoite/Release/Refinement/BuiltinEffects.lean) は変えていない。理由は「計画からのずれ」に書く。

## 加えた定義と定理

| 完全名 | 内容 |
|---|---|
| `Event.not_covered_empty` | 空の効果は、IO・解放・起点の発行のどの事象も被覆しない |
| `StateTyE.event_covered` | 状態の遷移 `Step` の事象は、継続の末尾の効果が被覆する。IO は操作の名前の原子、解放は `State`、起点の発行は `Process.Environment` から得る |
| `ConfigTyE.event_covered` | 構成の遷移 `ConfigStep` の事象は、継続の末尾の効果が被覆する。明示 close の事象は、`resource_shape` が与える署名の潜在効果 `State` を、実引数の効果と継続の末尾へ移して得る |
| `ConfigTyE.no_event` | 空の末尾効果の構成には、事象を伴う遷移がない（上の二つの系） |
| `ConfigTyE.empty_step_silent`・`ConfigTyE.empty_steps_silent` | 空の末尾効果の構成の一段・有限列は、事象を出さず、資源表を変えない |
| `ConfigEffectSoundnessStatement`・`config_effect_soundness` | 再設計の新しい言明。空の効果で型付けした閉包を `Config.initial` から `ConfigSteps` で進めて到達した構成について、`(∀ ev c', ¬ ConfigStep … c (some ev) c') ∧ ¬ UnhandledOp c.state` |
| `config_effect_soundness_resources` | 同じ前提の実行では、事象の列が空で、到達した構成の資源表は `ResourceState.empty` のままである |
| `ConfigStep.close_call_event` | 明示 close の呼出しの一段は、値を返す場合も停止する場合も、解放済みの資源に対しても、その引数の解放の事象を一件出す |
| `ConfigStep.release_event_source` | 解放の事象は、明示 close の呼出しの一件か、自動解放で `.released` を返した応答の一件である |
| `ReleaseOutcome.event_eq_some`・`ReleaseOutcome.event_eq_none` | 自動解放の事象があるのは `.released` の応答に限る。`.alreadyClosed` と `.invalid` は数えない |
| `ResourceState.Close.of_closed` | 開閉の関係は、解放済みの行に対して `.alreadyClosed` を返し、表を保つ |
| `ResourceFunction.Response.close_of_closed` | 解放済みの資源に対する明示 close の応答は、解放の失敗を持たず、表を保つ |
| `Builtins.AutomaticRelease.of_closed` | 四資源の自動解放の契約は、解放済みの資源に対して `.alreadyClosed` を返し、表を保ち、事象を出さない |

非公開の補助は、被覆の補助（`covers_point`・`covers_single`・`release_covered`・`state_covered`）、望遠鏡の束縛が範囲を固定した名前の原子を保つ補題（`tel_bind_fixed`・`tel_param_bind_fixed`・`arguments_fixed`）、`signature_effect`、`close_state_end`、`io_covered` である。`signature_effect` と `state_covered` は、`HandlerGeneral` と `HandlerEffects` の非公開の同名・同内容の補題を写したものである。

## 完了条件と検査

Lean は作業木の `formal/` から、取りまとめの台本（作業木の `formal/` を別機へ送り、そこで `nice -n 10 lake <引数>` を走らせる）で実行した。下の表では台本の名前を `remote-lake`、担当の名前の引数を省いて書く。既定ビルドは `lakefile.toml` の `-M 12288` を使い、一つのファイルの検査にも `-M 12288` を付けた。`<tmp>` は担当の一時の置き場である。

| 完了条件 | 確かめた内容 |
|---|---|
| 空効果の無事象 | `config_effect_soundness` の第一の連言。事象の被覆（`ConfigTyE.event_covered`）と、空の効果が被覆しないこと（`Event.not_covered_empty`）から得た。旧の言明 `EffectSoundnessStatement` を資源の区分を持つ表に当てはめる証明は書いていない。`E_Ordinary`・`E_InternalPrim` が持つ旧の `Step` には、同じ前提から得る旧の信頼条件で `StateTyE.event_covered` を適用した。空効果の実行が資源表を変えないことは `config_effect_soundness_resources` で示した |
| 未処理操作の排除 | `config_effect_soundness` の第二の連言。到達した構成の型付けを L.06y の `ConfigTyE.steps_preserved` で得て、その状態の成分に既存の `StateTyE.no_unhandledOp` を適用した |
| 明示 close の計数 | `ConfigStep.close_call_event` で、明示 close の呼出しから出るどの一段も、解放の事象を一件出すことを示した。局所例で、同じ Reader を二度閉じる二段の事象が二件で、表の行が閉じるのは1回目だけであること（`ResourceFunction.Response.close_of_closed`）を確かめた |
| 自動解放の計数 | `ConfigStep.release_event_source` と `ReleaseOutcome.event_eq_some` で、自動解放の事象は `.released` の応答だけから出ることを示した。`Builtins.AutomaticRelease.of_closed` で、明示 close の後の自動解放は `.alreadyClosed` を返し、事象を出さず、表を変えないことを示した |
| 既定ビルドが `sorry` なしで通る | 下表のとおり |
| 公理依存の監査（A-L） | 公開の16宣言。許可外の公理と `sorryAx` は各0件 |

| コマンド | 終了と出力 |
|---|---|
| `remote-lake env lean -M 12288 Benitoite/Release/Refinement/MainConfigEffects.lean` | 最終の実行は終了0、出力なし（誤り・警告・`sorry` の警告は0件）。`[remote-lake] sync=1s run=1s rc=0` |
| `remote-lake build Benitoite.Release.Refinement.MainConfigEffects` | 終了0。`✔ [834/834] Built Benitoite.Release.Refinement.MainConfigEffects (1.3s)`、`Build completed successfully (834 jobs).`、`[remote-lake] sync=1s run=2s rc=0` |
| `remote-lake env lean -M 12288 <tmp>/R50L06zChecks.lean` | 終了0。`"7 configuration effect and observation checks"` と下記の A-L の出力。`[remote-lake] sync=1s run=1s rc=0`。`rg -c '^example ' <tmp>/R50L06zChecks.lean` は `7` |
| `remote-lake build` | 終了0。`✔ [2587/2588] Built Benitoite (4.3s)`、`Build completed successfully (2588 jobs).`、`[remote-lake] sync=1s run=5s rc=0`。記録の中の `declaration uses 'sorry'` と `sorryAx` は0件、`error` で始まる行と `✖` は0件。基準版の 2587 ジョブに新しい章の一つが加わった |
| `git diff --check b7a7fc00115e7f147c9208b5b016833d0cb7c2ac` | 終了0、出力なし |

| 既定ビルドの記録 | バイト数 | SHA-256 |
|---|---:|---|
| `build` | 382533 | `67da5bdfde79167eb319de8a34b49ffbe79e960d5c3a683025893c69f30d1c94` |
| 局所例と A-L | — | `d8aac30e37ad6ee21ccf5e5aebe25cc21ffc81609960740ac515de7435529bb7` |

新しい章の単独の検査の初回は終了1であった。範囲の列 `rs` の型が推論できず `rs.map` を解決できなかった箇所に `List RangeExpr` の注釈を加え、複数行にわたる `cases … with` の選択肢の続きの行を `|` で始めるように直した。2回目は存在量化の束縛の書き方の構文の誤りで終了1であり、`∃ rs : List RangeExpr, …` に分けて直した。局所例の初回と2回目は、例の側の暗黙の引数の型（`B`・`sg`）と `close_call_event` の型・行・範囲の引数を明示して直した。いずれも例と注釈の誤りであり、定理の言明は変えていない。

これより前の二回（`env lean` の単独の検査と `env lean --version`）は、取りまとめの台本の改行の不具合で、別機の Lean が起動しないまま終了2で止まった。不具合の間に枠を一つに絞って送った一回は枠の待ちから進まず、台本の修正の連絡を受けて止めた。いずれも Lean の誤りではない。修正後の台本で同じ検査をやり直した。

```sh
git diff b7a7fc00115e7f147c9208b5b016833d0cb7c2ac -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

Rust の追加行の検査は終了1、該当0行であった。基準からの Rust のファイルの変更は0件である。

## 試験の作成時の関門

リポジトリの試験の追加・変更は0件である。局所例は一時のファイルに置き、再現の入力を本記録の末尾に載せる。

| 局所例 | 守る契約 | 検出する退行 | 既存の例が届かない理由 | 試験専用の差し込み口 |
|---|---|---|---|---|
| 同じ Reader の二度の明示 close | 1回目は開いた行を閉じて一件、2回目は解放済みの行に一件を出し表を保つ | 解放済みの資源への明示 close を数えない。2回目で表を再び書き換える | L.06w の例は開いた Writer の close と未発行の Exchange の close を一段ずつ確かめ、同じ資源の二度目を扱わない | 不要。公開の `ConfigStep` と応答の契約の形を使った |
| 二度目の close の事象の帰属 | 事象が明示 close の呼出しに帰属し、`close_call_event` と `release_event_source` が同じ段に適用できる | 明示 close の事象を自動解放の分と取り違える | 既存の例は事象の値を直接書き、帰属の定理を持たなかった | 不要 |
| 明示 close の後の自動解放 | 四資源の契約は解放済みの行に `.alreadyClosed` を返し、事象を出さず、表を保つ | 解放済みの自動解放を観測に加える。表を書き換える | L.06y の例は自動解放の応答そのものを前提に置き、契約からは導かない | 不要。`Builtins.AutomaticRelease` を前提にした |
| 自動解放の三つの応答 | `.released` だけが一件で、`.alreadyClosed`・`.invalid` は0件 | 不適合の資源の解放を観測に加える | 既存の例は `.invalid` の事象を確かめない | 不要 |
| 空の効果と三種の事象 | 空の効果は解放・IO・起点の発行の事象を被覆しない | 明示 close の事象を空効果の実行で許す | 旧の言明の例は旧の `Step` で確かめ、`Event.Covered` を使わない | 不要 |
| `State` と解放の事象 | `State` の単一効果は解放の事象を被覆する | 解放の事象の被覆の条件を強めすぎる | 同上 | 不要 |

## A-L の出力

`remote-lake env lean -M 12288 <tmp>/R50L06zChecks.lean` の出力である。公理依存なしが1件、`[propext]` のみが4件、残る11件が `[propext, Classical.choice, Quot.sound]` である。

```text
'Benitoite.Release.Refinement.Event.not_covered_empty' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StateTyE.event_covered' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ReleaseOutcome.event_eq_some' depends on axioms: [propext]
'Benitoite.Release.Refinement.ReleaseOutcome.event_eq_none' depends on axioms: [propext]
'Benitoite.Release.Refinement.ConfigTyE.event_covered' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE.no_event' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE.empty_step_silent' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigTyE.empty_steps_silent' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigEffectSoundnessStatement' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_effect_soundness' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.config_effect_soundness_resources' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.close_call_event' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.ConfigStep.release_event_source' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ResourceState.Close.of_closed' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceFunction.Response.close_of_closed' depends on axioms: [propext]
'Benitoite.Release.Refinement.Builtins.AutomaticRelease.of_closed' depends on axioms: [propext]
```

## 計画からのずれ

単位の行は `MainEffects` を編集先に挙げる。本単位は新しい言明と証明を、`MainEffects` を import する新しい章 `MainConfigEffects` に置いた。`MainEffects` を書き換えると、それに依存する123の章（表層の模擬の章の群を含む）が既定ビルドで作り直しになる。新しい章に置けば、作り直しは根の `Benitoite` と新しい章だけになる。旧の言明 `EffectSoundnessStatement` と `effect_soundness` は `MainEffects` にそのまま残した。旧の言明の撤去は L.06ac の割り当てであり、そのときに新しい言明を `MainStatements` へ移すかを決められる。

影響の一覧が本単位に割り当てた `BuiltinEffects` は、宣言の効果が IO と起点の発行の事象を被覆することを、区分 `.io`・`.exit`・`.pathBases` を前提に述べる。資源の専用区分を加えた後も言明と証明はそのまま成り立ち、既定ビルドで従前どおり通った。明示 close の被覆の補題は、状態付きの信頼条件を読むため新しい章に置いた。`BuiltinEffects` に置くと、依存する531の章が作り直しになる。

`ConfigEffectSoundnessStatement` は再設計の新しい言明の表の形のままである。資源表が変わらないことは、別の定理 `config_effect_soundness_resources` に分けた。

## 申し送り

- L.06aa・L.06ab：事象の被覆の `ConfigTyE.event_covered` は、IO の事象について操作の名前の原子の存在だけを与える。対象の許可（`Eff.Allows`）は対象健全性の単位が扱う。
- L.06ac：新しい言明 `ConfigEffectSoundnessStatement` と証明 `config_effect_soundness` を渡す。旧の言明の撤去、公開の言明の切替、01-12「実行の規則」「確かめる性質」と 07-04 の写しは L.06ac の割り当てである。公開の観測の規範の文（明示 close は一件、自動解放は実際に解放を始めたときだけ一件）の写しには、`ConfigStep.close_call_event`・`ConfigStep.release_event_source`・`Builtins.AutomaticRelease.of_closed` を引ける。
- L.06ao：`Builtins.AutomaticRelease.of_closed` は、解放の枠の値の不透明型の名前が表の行の種別の名前と一致することを前提に取る。型付きの構成から、`.const (.opaque n id)` の型付けの名前 `o` が `n` と一致することを導く反転の補題は形式化にない。`resource-trace-v1` の比較で、旧モデルの解放（四資源に属さない名前の解放）を明示 close の後の自動解放と取り違えないことを、記録の正規鍵と資源の種別で確かめる必要がある。
- 取りまとめ：作業末の work、sandbox の外の試験、全比較、独立レビューは未実施である。Rust のファイルを変えていないので、Rust の clippy と統合試験は未実施である。最大常駐量は採取の割り当てがなく未取得である。

## 局所例と A-L の再現

次のコードを `R50L06zChecks.lean` に保存し、上記の `remote-lake env lean -M 12288` に渡す。

<details>
<summary>R50L06zChecks.lean</summary>

```lean
import Benitoite.Release.Refinement.MainConfigEffects

namespace Benitoite.Release.Refinement
noncomputable section

private def replies (base : Builtins.StatefulResponses) : Builtins.StatefulResponses :=
  { base with resourceResponse := fun b _ _ _ ws R out err R' =>
      ∃ fn, ResourceOperation.lookup b = some (.call fn) ∧ fn.Response ws R out err R' }

private def call (b : PrimName) (arg : Val) : Closure :=
  Closure.pure (.app (.prim b [] [] []) [arg])

private def reader : Val := .const (.opaque "File.Reader" 17)
private def readerOpen : ResourceEntry := ⟨.opaque "File.Reader" 17, .open, .reader⟩
private def readerClosed : ResourceEntry := { readerOpen with status := .closed }
private def before : ResourceState := ResourceState.empty.set 17 readerOpen
private def after : ResourceState := before.set 17 readerClosed
private def ok : Val := .con "Result.Ok" [.base .unit, .opaque "IOError" (.fixed .top)] [.const .unit]

-- 1回目の明示 close: 開いた Reader を閉じ、解放の事象を一件出す。
private theorem first_close {P B σ k μ sg base}
    (sig : B.sig "File.closeReader" = some sg) (kind : sg.kind = .resourceClose) :
    ConfigStep P B σ (replies base) (.run (call "File.closeReader" reader) k μ, before)
      (some (.release reader none)) (.run (Closure.pure (.ret ok)) k μ, after) := by
  refine .E_ResourceClose (rs := []) rfl sig kind rfl ⟨.close .reader, rfl, ?_⟩
  exact ⟨reader, .released none, rfl,
    .opened (id := 17) (entry := readerOpen) ⟨rfl, rfl, rfl⟩ rfl rfl, rfl, Or.inl ⟨_, rfl⟩⟩

-- 2回目の明示 close: 解放済みの Reader に対しても解放の事象を一件出し、表を変えない。
private theorem second_close {P B σ k μ sg base}
    (sig : B.sig "File.closeReader" = some sg) (kind : sg.kind = .resourceClose) :
    ConfigStep P B σ (replies base) (.run (call "File.closeReader" reader) k μ, after)
      (some (.release reader none)) (.run (Closure.pure (.ret ok)) k μ, after) := by
  refine .E_ResourceClose (rs := []) rfl sig kind rfl ⟨.close .reader, rfl, ?_⟩
  exact ⟨reader, .alreadyClosed, rfl,
    .closed (id := 17) (entry := readerClosed) ⟨rfl, rfl, rfl⟩ rfl, rfl, Or.inl ⟨_, rfl⟩⟩

-- 明示 close を二度呼ぶと観測は二件で、表の行が閉じるのは1回目だけである。
example {P : Program} {B : Builtins} {σ : PathEnv} {k : Cont} {μ : Store} {sg : PrimSig}
    {base : Builtins.StatefulResponses}
    (sig : B.sig "File.closeReader" = some sg) (kind : sg.kind = .resourceClose) :
    (some (Event.release reader none)).toList ++ (some (Event.release reader none)).toList =
        [.release reader none, .release reader none] ∧
      before 17 = some readerOpen ∧ after 17 = some readerClosed ∧
      (∀ out err R', (ResourceFunction.close .reader).Response [reader] after out err R' →
        err = none ∧ R' = after) := by
  have _ := first_close (P := P) (σ := σ) (k := k) (μ := μ) (base := base) sig kind
  have _ := second_close (P := P) (σ := σ) (k := k) (μ := μ) (base := base) sig kind
  refine ⟨rfl, rfl, rfl, fun out err R' h => ?_⟩
  exact h.close_of_closed (id := 17) (entry := readerClosed) ⟨rfl, rfl, rfl⟩ rfl

-- 二つの段の事象は、どちらも明示 close の呼出しに帰属する。
example {P : Program} {B : Builtins} {σ : PathEnv} {k : Cont} {μ : Store} {sg : PrimSig}
    {base : Builtins.StatefulResponses}
    (sig : B.sig "File.closeReader" = some sg) (kind : sg.kind = .resourceClose) :
    (∃ err, (some (Event.release reader none) : Option Event) = some (.release reader err)) ∧
      ((∃ q k' μ' b ts es, ∃ rs : List RangeExpr, ∃ sg kind,
        Config.state (State.run (call "File.closeReader" reader) k μ, after) = .run q k' μ' ∧
        q.view = .app (.prim b ts es (rs.map RangeIx.fixed)) [reader] ∧ B.sig b = some sg ∧
        sg.kind = .resourceClose ∧ ResourceOperation.lookup b = some (.call (.close kind))) ∨
       (replies base).releaseResponse reader after (.released none) after) := by
  have step := second_close (P := P) (σ := σ) (k := k) (μ := μ) (base := base) sig kind
  exact ⟨step.close_call_event (ts := []) (es := []) (rs := []) rfl rfl sig kind, step.release_event_source rfl⟩

-- 明示 close の後の自動解放は、解放済みを返し、事象を出さず、表を変えない。
example {B : Builtins} {out : ReleaseOutcome} {R' : ResourceState}
    (h : B.AutomaticRelease "File.Reader" reader after out R') :
    out = .alreadyClosed ∧ R' = after ∧ out.event reader = none :=
  Builtins.AutomaticRelease.of_closed (kind := .reader) h (id := 17) (entry := readerClosed)
    ⟨rfl, rfl, rfl⟩ rfl

-- 解放を始めた自動解放だけが一件を出し、解放済み・不適合は数えない。
example (r : ErrKind) :
    (ReleaseOutcome.released none).event reader = some (.release reader none) ∧
      ReleaseOutcome.alreadyClosed.event reader = none ∧ (ReleaseOutcome.invalid r).event reader = none :=
  ⟨rfl, ReleaseOutcome.event_eq_none.mpr (fun _ h => by cases h),
    ReleaseOutcome.event_eq_none.mpr (fun _ h => by cases h)⟩

-- 空の効果は、明示 close・自動解放の事象（State）も IO・起点の発行の事象も被覆しない。
example (B : Builtins) (σ : PathEnv) (o : Outcome) :
    ¬ (Event.release reader none).Covered B [] [] Eff.empty ∧
      ¬ (Event.io "File.readLine" [reader] o []).Covered B [] [] Eff.empty ∧
      ¬ (Event.pathBases "Process.pathBases" σ).Covered B [] [] Eff.empty :=
  ⟨Event.not_covered_empty _, Event.not_covered_empty _, Event.not_covered_empty _⟩

-- State を含む末尾効果は、明示 close の解放の事象を被覆する。
example (B : Builtins) :
    (Event.release reader none).Covered B [] [] (Eff.single stateEff) :=
  Eff.Covers.refl [] [] _

#eval "7 configuration effect and observation checks"

end
end Benitoite.Release.Refinement

#print axioms Benitoite.Release.Refinement.Event.not_covered_empty
#print axioms Benitoite.Release.Refinement.StateTyE.event_covered
#print axioms Benitoite.Release.Refinement.ReleaseOutcome.event_eq_some
#print axioms Benitoite.Release.Refinement.ReleaseOutcome.event_eq_none
#print axioms Benitoite.Release.Refinement.ConfigTyE.event_covered
#print axioms Benitoite.Release.Refinement.ConfigTyE.no_event
#print axioms Benitoite.Release.Refinement.ConfigTyE.empty_step_silent
#print axioms Benitoite.Release.Refinement.ConfigTyE.empty_steps_silent
#print axioms Benitoite.Release.Refinement.ConfigEffectSoundnessStatement
#print axioms Benitoite.Release.Refinement.config_effect_soundness
#print axioms Benitoite.Release.Refinement.config_effect_soundness_resources
#print axioms Benitoite.Release.Refinement.ConfigStep.close_call_event
#print axioms Benitoite.Release.Refinement.ConfigStep.release_event_source
#print axioms Benitoite.Release.Refinement.ResourceState.Close.of_closed
#print axioms Benitoite.Release.Refinement.ResourceFunction.Response.close_of_closed
#print axioms Benitoite.Release.Refinement.Builtins.AutomaticRelease.of_closed
```

</details>
