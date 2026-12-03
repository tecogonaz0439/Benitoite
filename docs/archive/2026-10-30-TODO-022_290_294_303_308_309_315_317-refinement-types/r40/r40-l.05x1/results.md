# R40-L.05x1 の実装の結果

2026-11-19。下層の署名の行と応答の定理、取りまとめからの追加の確かめ（括弧で囲んだ引数）、既定 build、A-L を完了した。基準 B_WORK と作業末の HEAD はともに `f7b1c9bac539109ef85112e9ec6466df4a6fd91a` である。`<repo>` は依頼された作業木、`<main-repo>` は取りまとめのリポジトリを表す。`L/` は `<repo>/formal/Benitoite/Release/Refinement/`、`S/` は `L/Surface/` の略である。lake は全て推論サーバの包み（`<main-repo>/private/tools/lean/remote-lake.sh claude …`、以下 `<remote-lake>`）で走らせ、手元の `lake-locked.sh` と混ぜていない。

## 1. 変更と範囲

J-R40-2 の案 A に従い、Map.size・set・remove・keys・values の精密な署名と、署名に従う全入力の応答の定理を、新しい下層のモジュール `L/StandardMapSizeRelations.lean` に置いた。δ は通常の行（`StandardCollections.mapDelta`）のものを共有し、署名の結果の型だけを精密にした。

| 名前 | 署名の結果の型（Lean の定義。`API.signature sat api` の `ret`） | 表層の形（`.bnt` に書ける形） |
|---|---|---|
| Map.size | `.refined (.base .integer) (sizePredicate (.var 0) (.var 1))`。`sizePredicate r m = .eq r (M m)` | `Integer{r \| r = Map.size(m)}` |
| Map.set | `.refined (.map (.tvar 0) (.tvar 1)) (setPredicate (.var 0) (.var 3))`。`.or (.eq (M r) (M m)) (.eq (M r) (.add (M m) (.integer 1)))` | `Map[K, V]{r \| Map.size(r) = Map.size(m) or Map.size(r) = Map.size(m) + 1}` |
| Map.remove | `.refined (.map (.tvar 0) (.tvar 1)) (removePredicate (.var 0) (.var 2))`。`.or (.eq (M r) (M m)) (.eq (M r) (.add (M m) (.integer (-1))))` | `Map[K, V]{r \| Map.size(r) = Map.size(m) or Map.size(r) = Map.size(m) - 1}` |
| Map.keys | `.refined (.list (.tvar 0)) (projectionPredicate (.var 0) (.var 1))`。`.eq (L r) (M m)` | `List[K]{r \| List.length(r) = Map.size(m)}` |
| Map.values | `.refined (.list (.tvar 1)) (projectionPredicate (.var 0) (.var 1))` | `List[V]{r \| List.length(r) = Map.size(m)}` |

`M t` は `.measure .mapSize t`、`L t` は `.measure .listLength t` である。`.var 1` 以降は後ろの引数から数え、m は size・keys・values で `.var 1`、remove で `.var 2`、set で `.var 3` である。型引数（`[⟨TParam.keyC,.value⟩,TypeCtx.valueParam]`）・引数の名前と型（`MapAPI.names`・`MapAPI.inputs`）・効果・許容条件は通常の行の `MapAPI.signature` と同じであり、`signature_erases` が「結果の型を通常のものに戻すと通常の署名に一致する」ことを `rfl` で示す。

述語の形の選び方:

- `set` は units.md の R40.32 の行（「`set` は n か n+1 の二枝、`remove` は n か n−1」）と「起こりやすい弱め方: `Map.set` を常に n+1 にする等」に従い、常に一方の等号にせず二枝の論理和にした。δ の実際の大きさは `map_set_measure`・`map_remove_measure` の「同じ鍵があれば n（remove は n−1）、無ければ n+1（remove は n）」であり、二枝はその両方を含む。
- 表層で書ける形に限った。処理系の篩の写しは `or` を `Pred::Or`（左結合）に、`Map.size(m) - 1` を `Add(M(m), Integer(-1))` に写す（`crates/benitoite/src/typeck/refine_lower.rs` の `lower_sum` は減算の右辺を `negate` で反転し、整数のリテラルは値の側で符号を畳む）。このため remove の右辺は `.neg (.integer 1)` でなく `.add (M m) (.integer (-1))` にした。演算子の精密な行（`StandardOperatorPrecision.Entry.subtract`）の `.add a (.neg b)` とは形が違うが、こちらは型の篩の写しに合わせた。
- size は既存の `StandardListLengthResponse.predicate`（`.eq result (L xs)`）、keys・values は既存の `StandardCollectionPrecision.predicate _ false`（Map.toList の `.eq (L r) (M m)`）と同じ向きにした。

| ファイル | 内容 |
|---|---|
| `L/StandardMapSizeRelations.lean`（新規、616行） | 述語4・`API`（5構成子と `base`・`name`・`predicate`・`signature`・`tel`）・署名の別名5・`signature_erases`・具体化した依存列 `api_tel`・正常値の篩の評価4（`size_eval`・`set_eval`・`remove_eval`・`projection_eval`）・述語が偽になる例4・値の応答4（`size_value`・`set_value`・`remove_value`・`projection_value`）・全入力の応答5とまとめの `response`・表（`lookup`・`lookup_name`・`withSignatures`・`withSignatures_delta`・`withSignatures_sig`） |
| `S/ParenValueEntryExamples.lean`（新規、261行） | 取りまとめからの追加の確かめ（第4節）。実入口 `CheckAccept.checkProgramAccepted` の `#guard` 14件 |
| `<repo>/formal/Benitoite.lean`（2行追加） | 二つの新しいモジュールの `import`。前例 R40-L.03b1 と同じく、下流のファイルを作り直さずに既定 build へ入れる経路として根に置いた |
| [axioms.lean](axioms.lean)（新規） | 新しい38件と既存の主な定理11件の公理依存の監査 |
| 本書 | 実装・検査・監査と申し送りの記録 |

標準表の p276・p275・p274・p273・p278 の参照先（`source22`）と、行ごとの場合の5ファイル、実入口の表は変更していない。四条件の (1) 参照先の切り替え・(2) 実際の表の確認・(3) 合成表の応答への接続・(4) 実入口の受理と拒否は R40-L.05x2 の作業であり、この単位だけで Rust の R40.32 を起動しない。`S/` の規則のファイルと `StandardModelSignatures.lean` は触っていない。既存の通常の行（`StandardCollectionModel`・`StandardCollectionResponse`・`StandardMapSet`）は変更していない。依頼文の「触るファイル」の外のファイルの追随は無い。

### 応答の定理

```lean
theorem response {P B Ψ ts es rs ws r e} (api : API) (table : StandardKeyTyping.Table P B)
    (valid : P.VarianceValid) (cs : List ConName)
    (args : BuiltinArgs P B Ψ api.name (api.signature B.sat) ts es rs ws r e) :
    ∃ out, mapDelta cs api.name ts es rs ws = some out ∧
      Outcome.Typed P B Ψ out r ∧ AdequateResult ws out ∧ (∀ n, out ≠ .exit n)
```

前提は通常の行の `map_api_response` と同じ鍵の表 `table` と変性の妥当性 `valid` であり、`MapSetDeclarations` は要らない（toList・get だけが使う）。構成子の並び `cs` は任意にとる（`normalized_map_exists`・`map_set_measure`・`map_remove_measure` が `cs` について一般であるため）。合成表の `collectionDelta` の並びはその特別な場合である。五つの個別の定理（`size_response`・`set_response`・`remove_response`・`keys_response`・`values_response`）は、それぞれ名前を具体化した同じ形を持つ。入力は新しい署名に対する任意の `BuiltinArgs` 一つであり、大きさの上限や正常応答の仮定を足していない。

正常値の篩は、実際の δ が返す値の観測で述語が `some true` に評価されることから `StandardHeadTail.refine_value` で得る。入力の Map の観測の大きさは `normalized_map_measure`（鍵の列が閉じていることは `StandardKeyTyping.key_closed_slots`）、set・remove の結果の大きさは `map_set_measure`・`map_remove_measure`、keys・values の結果の長さは正規化した項目の射影の長さである。remove の n−1 の枝では、同じ鍵があるときに項目の数が正であることを `List.length_pos_of_mem` で示し、自然数の引き算を `n + (-1)` に移す。値の型・閉じ方・適切さは通常の行と同じ補題（`map_set_reply`・`map_remove_reply`・`map_projections_reply`・`map_update_ground`・`map_update_ready`）から得る。size の δ（`countReply`）は表現外の大きさで停止を返し、その枝は停止のまま型付ける（正常値へ写す枝は無い）。

`withSignatures base sat` は `base` の δ を保ち（`withSignatures_delta` は `rfl`）、五つの名前の署名だけを `lookup sat` に替えた表である。`withSignatures_sig` は `(withSignatures base sat).sig api.name = some (api.signature sat)` を示す。

## 2. 完了条件と検査

以下は全て `<repo>/formal/` で実行した。

```sh
LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks \
  <main-repo>/private/tools/lean/remote-lake.sh claude <引数>
```

| 検査 | コマンド（`<remote-lake>` の引数） | 結果 |
|---|---|---|
| 開始時の既定 build | `build`（`/usr/bin/time -l` で包む） | 済み。`Build completed successfully (2554 jobs).`、`[remote-lake] sync=0s run=41s rc=0`、外側41.33秒。依頼文では `.lake` がまだ無いとされたが、包みはサーバの既存の build を写して増分で始めるので、全体の作り直しにはならなかった |
| 単一ファイル（Map の行） | `env lean -M 12288 Benitoite/Release/Refinement/StandardMapSizeRelations.lean` | 済み。最後の実行は `[remote-lake] sync=1s run=2s rc=0`、警告なし |
| 単一ファイル（括弧の確かめ） | `env lean -M 12288 Benitoite/Release/Refinement/Surface/ParenValueEntryExamples.lean` | 済み。最後の実行は `[remote-lake] sync=1s run=44s rc=0`。`#guard` 14件が全て `true`（第4節） |
| 既定 build | `build`（`/usr/bin/time -l` で包む） | 済み。lake は終了0。`✔ [2553/2556] Built Benitoite.Release.Refinement.StandardMapSizeRelations (1.0s)`、`ℹ [2554/2556] Built Benitoite.Release.Refinement.Surface.ParenValueEntryExamples (49s)`、`Build completed successfully (2556 jobs).`、`[remote-lake] sync=0s run=51s rc=0` |
| A-L | `env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.05x1/axioms.lean`（絶対パスで渡した） | 済み。`[remote-lake] sync=1s run=1s rc=0`。49件とも許可された三公理の範囲 |

単一ファイルの検査は、包みの記録で Map の行を6回、括弧の確かめを2回（ほかに作業木の外の探りを3回）実行した。Map の行で失敗した3回は、偽の例の具体的な Map の大きさの計算で `mapKeys.go`・`insertKey`・`Observation.keyCode?` を simp へ渡していなかったこと、size の測度の式で `Integer64Value.toInt` と区間の値の `toInt` を取り違えたこと、`set_eval`・`remove_eval` の枝を真偽値で取って命題の `if` と合わなかったこと（枝を `Decidable` な命題に直した）、set の三つ目の実引数の所属を `simp` が決められなかったことと keys・values で型引数の閉じた型の束縛を渡していなかったことだった。heartbeat の上限を上げて解決したものは無い（ファイルの `maxHeartbeats 4000000` は前例の `StandardListLengthRelations` と同じ値）。探りの3回は、論理の問い合わせを表示する一時のファイル（scratchpad に置き、作業木には入れていない）で、1回目は述語に `Repr` が無いことで失敗し、表示を cbv の簡約した項に替えた。

### 既定 build の時間と最大常駐量

作業末の既定 build は一度実行し、既定の全対象が成功した。

```sh
/usr/bin/time -l env LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks \
  <main-repo>/private/tools/lean/remote-lake.sh claude build
```

終了の出力:

```text
✔ [2555/2556] Built Benitoite (961ms)
Build completed successfully (2556 jobs).
[remote-lake] host-wait=1s
[remote-lake] sync=0s run=51s rc=0 host=mpgz690edgew
       51.39 real         0.05 user         0.10 sys
```

外側の所要は51.39秒（送りを含む）、サーバの slot の待ちは1秒である。新しい二つのモジュールは根からだけ取り込まれるので、作り直したのはこの二つと根だけである。build はサーバで実行したので、最大常駐量は分からない（手元の `/usr/bin/time -l` の値は ssh の包みのもので、Lean の値ではない）。`/usr/bin/time` 自体も終了0だった。A-L もサーバで実行し、外側の所要は1.73秒である。

## 3. 公理と言明の監査

B_WORK との差分は、新しいファイル二つ（`L/StandardMapSizeRelations.lean`・`S/ParenValueEntryExamples.lean`）と、根 `formal/Benitoite.lean` の `import` 二行だけである（`git diff --stat` は `formal/Benitoite.lean | 2 ++`、他の追跡中のファイルの差分は無い）。既存の定義・定理・主な言明（`Typing.lean`・`MainStatements.lean`・`MainTheorems.lean`・`MainEffects.lean`・`Adequate.lean`・`Admissible.lean` を含む）と `S/` の規則のファイルは変えていない。新しい公理・信頼条件、主な言明の前提・結論の変更、結論の弱化は無い。

```text
git diff --check: 出力なし（終了0）
新しいファイルの sorry・admit・axiom・unsafe・native_decide・implemented_by・extern: 0件（grep の終了1）
共通指示10の Rust の追加行（crates/benitoite/src・examples）: 0件（Rust の差分自体が無い）
```

作業末の build の後に [axioms.lean](axioms.lean) を実行し、新しい38件（述語・`API` とその関数・署名の別名・`signature_erases`・依存列・評価・値の応答・全入力の応答・`response`・表）と既存の主な定理11件の計49件を監査した。監査ファイルの `#print axioms` の名前の列と出力の名前の列が同じ49件であること、出力中の全公理名が `propext`・`Classical.choice`・`Quot.sound` の集合に含まれることを Python で照合した。

```text
names match: True 49 49
axioms used: ['Classical.choice', 'Quot.sound', 'propext'] subset: True
errors: 0
```

出力のうち、新しい行の代表と主な定理は次のとおりである（全行は同じ形）。

```text
'Benitoite.Release.Refinement.StandardMapSizeRelations.sizePredicate' does not depend on any axioms
'Benitoite.Release.Refinement.StandardMapSizeRelations.signature_erases' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardMapSizeRelations.response' depends on axioms: [propext,
'Benitoite.Release.Refinement.StandardMapSizeRelations.withSignatures_sig' depends on axioms: [propext,
'Benitoite.Release.Refinement.preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.steps_preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound' depends on axioms: [propext,
[remote-lake] sync=1s run=1s rc=0 host=mpgz690edgew
```

`S/ParenValueEntryExamples.lean` の非公開の定義（`subtract_lookup`・`certifiedInput`・`accepted`・`rejected`）は監査ファイルから名前で引けないので、モジュールの末尾の `#print axioms` で確かめた。4件とも `[propext, Classical.choice, Quot.sound]` である（既定 build の出力の `info` の行）。

## 4. 括弧で囲んだ引数の確かめ（取りまとめからの追加）

取りまとめの記述によれば、処理系は括弧で囲んだ引数を値として扱い、`need(n: Integer, x: Integer{v | v < n}) -> Unit` に `need(n: (k), x: k - 1)` を受理する（処理系の側は本単位で実行していない）。Lean の規則は変えずに、実入口 `CheckAccept.checkProgramAccepted` の判定を `#guard` で確かめた。プログラムは `need` と `main(k: Integer) -> Unit`（本体 `return need(n: …, x: …)`）の二つの定義であり、組込みは合成表（`builtinSource := .standard (StandardModel.program [])`）、減算は精密な行 `%Integer.subtract.refined`（p448、`StandardOperatorPrecision.Entry.subtract`。結果の篩は `r = k + neg(1)`）である。証明書は前例 `ListLengthRelationEntryExamples` と同じ探索で作り、核（`Certificate.check`）が再検査したものだけを渡す。

| 入力 | 判定 | `#guard` |
|---|---|---|
| (a) `need(n: k, x: k - 1)`（受理の対照） | 受理 | `accepted`。`x` の義務の目標が `x < n`、前提に `n = k` がある、証明書がある |
| (b) `need(n: (k), x: k - 1)`（確かめる入力） | 拒否（種類 `rejected`、打ち切りの `unknown` ではない） | `rejected`。理由の文 `"type or certificate check failed"`、経路 `[0, 1, 1]`（`main` の本体）、`x` の義務の目標が `x < n`、前提に `n = k` が無い、証明書が無い |
| (c) `need(n: (k), x: k)`（拒否の対照） | 拒否（`rejected`） | `rejected`。前提に `n = k` が無い、証明書が無い |
| (d) `need(n: k, x: k)`（追加の対照） | 拒否（`rejected`） | `rejected`。(a) の受理が篩の検査を経ていることを示す |

既定 build の出力の行（抜粋）:

```text
info: …/ParenValueEntryExamples.lean:235:7: (a) need(n: k, x: k - 1) の受理: true
info: …/ParenValueEntryExamples.lean:242:7: (b) need(n: (k), x: k - 1) の判定（拒否）: true
info: …/ParenValueEntryExamples.lean:243:7: (b) の理由: true
info: …/ParenValueEntryExamples.lean:246:7: (b) x の義務の前提に n = k が無い: true
info: …/ParenValueEntryExamples.lean:247:7: (b) x の義務に証明書が無い: true
info: …/ParenValueEntryExamples.lean:249:7: (c) need(n: (k), x: k) の拒否: true
info: …/ParenValueEntryExamples.lean:253:7: (d) need(n: k, x: k) の拒否: true
```

### 判定の理由（どの規則・どの義務か）

1. **規則**: (a)〜(c) の実引数は全てが値ではない（`k - 1` は二項演算、`(k)` は `.paren`）ので、`CheckInfer` の呼び出しは全値の分岐（`callValues?` が成功するときの `E_CallDirectValues`）でなく、実引数を一つずつ束縛する `E_CallDirect` の経路を通る（`S/CheckInfer.lean` の `.call` の節）。この経路は実引数を `.related` の束縛の様式で推論し、`bindValue` が `CheckValueBinding.bindingAt?` の成功したときだけ、束縛した変数に元の値との関係（整数では `v = u`）を付ける。(d) は両方の実引数が値なので `E_CallDirectValues` を通ると読める（(d) は判定だけを `#guard` にし、規則は確かめていない）。
2. **値として読むか**: `bindingAt?` は元の式を `Expr.valueOf?` で値へ読み、`valueOf?` は局所の名前・リテラル・符号付きリテラル・Unit・引数の無い構成子だけを値とし、`.paren e` には `none` を返す（`S/Desugar.lean` の `Expr.valueOf?`）。このため (a) の `k` には `n = k` が付き、(b)・(c) の `(k)` には付かない。`.paren` の推論（`E_Paren`）は内側の型をそのまま返し、`coerceExpr` の `bindingAs?` も同じ `valueOf?` を使うので、別の経路で関係が付くことも無い。
3. **落ちる義務**: 経路 `[0, 1, 1, 0, 2, 1]` の論理の問い合わせは、後続の引数 `x` の篩 `Integer{v | v < n}` を `n` の束縛で具体化した義務 `x < n` である（局所の番号は 0 が `x` の実引数、1 が `n` の実引数、2 が `k`）。(a) の前提は `x = k + neg(1)`（p448 の結果の篩）・`n = k`・三つの変数の Integer の範囲の事実であり、証明書が見つかる。(b) の前提には `n = k` が無く、`n` については Integer の範囲（`-2^63 ≤ n ≤ 2^63-1`）だけが残るので、`x < n` は導けず証明書が無い。証明書が無い（`certifiedInput` はその位置に none を渡す）ので本体の再検査が失敗し、実入口は `main` の本体の位置で `rejected` の誤り（`"type or certificate check failed"`）を返す。(c) も同じ義務で `n = k` が無いので断る（`x = k` の前提はある）。
4. **意味**: Lean の実入口は、括弧で囲んだ先行の実引数を、後続の引数の篩が参照する値として扱わない。取りまとめの記述のとおり処理系が (b) を受理するなら、処理系の受理は Lean の実入口の受理の範囲を越えている（共通の指示4 の P1）。Lean の規則は変えていないので、処理系の側で括弧を値として読むことをやめるか、Lean の `Expr.valueOf?`（または `bindingAt?`）に `.paren` を足して両方を揃えるかは、取りまとめと設計者の判断である。後者は `S/` の規則のファイルを変えるので、本単位では行っていない。

### 探りの記録

義務の特定には、各入力の本体が生む論理の問い合わせ（経路・前提・目標・証明書の有無）を表示する一時のファイル（作業木の外の scratchpad。`<remote-lake>` が送って実行）を使った。表示した (b) の義務の問い合わせは次のとおりである（cbv の簡約した項。改行を詰めた）。

```text
([0, 1, 1, 0, 2, 1],
 [Pred.le (Term.integer (-9223372036854775808)) (Term.var 0), Pred.le (Term.var 0) (Term.integer 9223372036854775807),
  Pred.eq (Term.var 0) ((Term.var 2).add (Term.integer (Int.ofNat 1)).neg),
  Pred.le (Term.integer (-9223372036854775808)) (Term.var 1), Pred.le (Term.var 1) (Term.integer 9223372036854775807),
  Pred.le (Term.integer (-9223372036854775808)) (Term.var 2), Pred.le (Term.var 2) (Term.integer 9223372036854775807)],
 Pred.lt (Term.var 0) (Term.var 1), false)
```

(a) の同じ位置の問い合わせは、上の前提に `Pred.eq (Term.var 1) (Term.var 2)` を加えたもので、証明書の有無は `true` だった。この観察を `S/ParenValueEntryExamples.lean` の `goalIsLt`・`relatesN`・`certified` の `#guard` として残した。

## 5. 試験の作成時の関門

共通指示8に従い、test-audit の四つの問いを文のまま写し、今回の適用を記す。Rust の試験は追加・変更していない。任意の型付き入力に対する証明をこの単位の検査とし、Map の5名の実入口の受理・拒否の例は R40-L.05x2 に置く。小さな具体値の例は、述語が契約を越える組で偽になること（述語が空でないこと）を示す4件と、括弧の確かめの14件である。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 五つの組込みの正常値が、入力の Map の大きさとの関係（size の等号、set の n か n+1、remove の n か n−1、keys・values の長さの等号）を満たす契約を、全入力の応答の証明で守る。述語が偽になる4例は、述語が自明に真でないことを守る。括弧の確かめは、実入口が `(k)` を後続の篩の参照する値として扱わないこと（その理由が `x < n` の義務の前提に `n = k` が無いこと）を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** δ が項目を落とす・重ねる、set・remove の枝を取り違える（同じ鍵で大きさを変える）、署名の変数の番号（`.var 1`・`.var 2`・`.var 3`）を誤って別の引数を参照する、keys と values の型引数を取り違える場合に証明が成立しなくなる。述語を `Pred.truth` などに弱めると偽の例が成立しなくなる。括弧の確かめは、Lean の `valueOf?` が `.paren` を値として読むように変わる（または関係の付け方が変わる）と (b) の `rejected`・`relatesN` の否定・`certified` の否定の `#guard` が失敗し、値の束縛の関係が無くなると (a) の受理が失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 通常の行の応答の定理（`map_api_response`）は基の型だけを保証し、大きさの関係は署名の型へ現れない。今回は下層の精密な契約の証明を加え、五つの名前を一つの `API` とまとめの `response` で扱った。括弧の扱いを実入口で確かめる既存の例は無かった（`ValueCallEntryExamples` の `.paren` は呼び出しの頭の括弧であり、実引数の括弧ではない）。証明書の探索は前例の `ListLengthRelationEntryExamples` の写しであり、非公開の補助なので共有できず、長さの非負の葉は使わないので外した。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 不要である。追加した署名・定理・表は、R40-L.05x2 が既存の標準表へ接続するための定義である。通常の行の非公開の補助（要素の閉じ方と適切さ、鍵の符号の存在）は、`StandardCollectionResponse` の公開範囲を広げずに新しいファイルへ写した。括弧の確かめは実入口 `checkProgramAccepted` を直接呼び、問い合わせの表示も同じ入力の `CheckInfer.inferBlockExpected` と `CheckDiagnostics.guideQueries` だけを使う。

## 6. 計画との対応と申し送り

- 依頼文の写しと `units-lean.md` の R40-L.03b〜.06 の節、units.md の群 F の R40.32 の行、判断表の J-R40-2 案 A は一致した。units.md の R40.09 の P1「`Map.keys`・`values`・`size` に篩を足さない」は R40.09（toList・fromList）の単位の範囲を述べたものであり、群 F の前段のこの単位とは食い違わない。単位の節に「触るファイル」の名指しが無いため、前例（R40-L.03b1）に倣って新しい下層のモジュールを置き、根から取り込んだ。
- 作業末の検査は取りまとめの補足に従い、既定の `lake build` と A-L とした。共通指示の `check.sh --level work`、Rust の試験、全比較は実行していない。標準のソースを変更していないため `gen_skill` は対象外である。git の書き込み操作はしていない。作業末の `git status --short` は `M formal/Benitoite.lean` と未追跡の3件（新しい二つのモジュールと本ディレクトリ）だけである。
- 控えを `R40-L.05x1-01.patch`（述語・署名・評価まで）、`-02.patch`（Map の行の全体）、`-03.patch`（括弧の確かめを含む）、`-04.patch`（最終）として指定の checkpoint に置いた。新しいファイルは未追跡なので、控えは `git diff <B_WORK> -- formal` に `git diff --no-index /dev/null <新しいファイル>` を足して作った。最終のファイルの SHA-256 は `L/StandardMapSizeRelations.lean` が `f55619c1432ab9f7932b006c5b8f8bdd91b002e777a87ef7feae31da860e4cb2`、`S/ParenValueEntryExamples.lean` が `74f1c02286a3b8153fc83f1fc3b85a696ea3e80534fe5d137751d70b15168efb` である。改造の記録は控えの一時ファイルに依存しない。
- 所要: 包みの記録で、開始時の build（18:46）から A-L（19:05）まで約19分だった。見込み（45〜75分）の範囲に収まった。

### R40-L.05x2 への申し送り

- **参照先の切り替え**: `Primitive.provider` の p276・p275・p274・p273・p278 を `StandardMapSizeRelations.withSignatures collectionProvider signatureBase.sat`（δ は `collectionProvider` のまま。`withSignatures_delta` は `rfl`）に、`Primitive.signature` をそれぞれ `StandardMapSizeRelations.sizeSignature signatureBase.sat`・`setSignature`・`removeSignature`・`keysSignature`・`valuesSignature`（又は `API.signature signatureBase.sat .size` など）に替える。p277（Map.toList）は既に `source1` の精密な行であり触らない。`StandardModelSignatures.lean` に `import Benitoite.Release.Refinement.StandardMapSizeRelations` を足す（根の `import` はそのままでよい）。
- **行ごとの場合（`StandardModelCollectionRows.lean`）**: 今の `PureRow.map .p27x .size rfl rfl rfl` などは `hsig : row.signatureWith B.sat = MapAPI.signature B.sat api` を要求する。`PureRow.map` と同じ形の `PureRow.mapSize`（仮の名前）を `PureRow.of_keys row (fun Ψ ts es rs ws a e args => …)` で作り、`StandardMapSizeRelations.response api env.keys env.valid cs args` を渡せる。δ の側は `hprovider : (fun cs => row.deltaWith cs) = collectionDelta` のままで、`cases api <;> simpa [collectionDelta, StandardMapSizeRelations.API.name, StandardMapSizeRelations.API.base, StandardCollections.MapAPI.name] using h` で閉じる見込みである。`response` は `MapSetDeclarations`（`env.mapSet`）を要らない。
- **他の4ファイル**: `StandardModelCollectionInputs.lean` の `PureRow.Satisfiable.map`、`StandardModelScoped.lean` の `scoped_map`、`SurfaceStandardSupport.lean` の `support273`・`support275`・`support076`・`group6`（結果の型の篩に `.measure .mapSize`・`.measure .listLength`・`.or`・`.add`・整数のリテラル `-1` が新しく現れるので、有限支持の原子の集合 `StandardSupport.atoms` に入っているかを確かめる）、`StandardModelResponse.lean` の実表の確認が、R40-L.03b2 の List の4名と同じ種類の追随になる見込みである。
- **追随の候補の数え直し**: `git grep -c '"Map.size"\|"Map.set"\|"Map.remove"\|"Map.keys"\|"Map.values"\|\.p273\b\|\.p274\b\|\.p275\b\|\.p276\b\|\.p278\b\|MapAPI.size\|MapAPI.set\b\|\.keys rfl\|\.values rfl' -- formal/` は、新しい二つのファイルを除いて次の13ファイルに当たった: `HandlerStoreExamples.lean`（3）、`StandardCollectionExamples.lean`（9）、`StandardCollectionResponse.lean`（2）、`StandardMapSet.lean`（17）、`StandardModelCollectionInputs.lean`（5）、`StandardModelCollectionRows.lean`（6）、`StandardModelGeneral.lean`（9）、`StandardModelPrimitiveLookup.lean`（5）、`StandardModelSignatures.lean`（16）、`StandardSignatureExamples.lean`（5）、`S/PredicateSimulationMapProviders.lean`（13）、`S/PredicateStandardSupport3.lean`（5）、`SurfaceStandardSupport.lean`（8）。このうち `StandardModelGeneral.lean`・`StandardModelPrimitiveLookup.lean`・`StandardSignatureExamples.lean`・`S/PredicateSimulationMapProviders.lean`・`S/PredicateStandardSupport3.lean` が通常の署名との完全一致を使っていれば、結論を保つ追随が要る（`S/` のファイルは規則のファイルかを読んで判断する）。
- **実入口の局所確認**: Rust の R40.32 の `refinement_domains` の行と同じ入力にする。set・remove の結果の篩は二枝の論理和なので、Rust の写しが `Pred::Or` の左結合で同じ二枝の順（等号の枝が先）を出すこと、remove の右辺が `Add(M(m), Integer(-1))` になることを確かめる。受理の例には、`Map.keys(m)` の長さを `Map.size(m)` として使う形、`Map.set` の結果の大きさを `n ≤ M(r) ≤ n + 1` として使う形、拒否の例には `Map.set` の結果を常に `n + 1` と主張する形（units.md の「起こりやすい弱め方」）を入れるとよい。逆変の位置の対照例（スロットを参照する篩を callback の引数に置く形）は `ListLengthRelationEntryExamples` の `consumerDef` に倣える。論理和の前提からの含意には、証明書の探索が `.or` の枝ごとに分ける（`proofSearch` の `.or` の場合）ことが要る。
- **括弧の扱い（第4節）**: 処理系が `need(n: (k), x: k - 1)` を受理するなら P1 の範囲を越えるので、R40-L.05x2 と群 F の前に取りまとめが扱いを決める必要がある。Map の5名の確認の入力では、実引数に括弧を付けない形にしておくと、この差に影響されない。
