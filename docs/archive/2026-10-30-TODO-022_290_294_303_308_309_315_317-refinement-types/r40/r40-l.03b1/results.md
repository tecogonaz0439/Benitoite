# R40-L.03b1 の実装の結果

2026-11-19。下層の署名の行と応答の定理、既定 build、A-L を完了した。基準 B_WORK と作業末の HEAD はともに `f947bfbb0294fb8be89d44f5e22f2b9692a2bb09` である。`<repo>` は依頼された作業木、`<main-repo>` は取りまとめのリポジトリを表す。`L/` は `<repo>/formal/Benitoite/Release/Refinement/` の略である。

## 1. 変更と範囲

J-R40-2 の案 A に従い、List.isEmpty・prepend・concatenate・reverse の精密な署名と、署名に従う全入力の応答の定理を、新しい下層のモジュール `L/StandardListLengthRelations.lean` に置いた。δ は通常の行（`StandardListResponse.table`）のものを共有し、署名の結果の型だけを精密にした。

| 名前 | 署名の結果の型（Lean の定義） | 単位の表の述語 |
|---|---|---|
| List.isEmpty | `.refined (.base .boolean) (isEmptyPredicate (.var 0) (.var 1))`。`isEmptyPredicate r xs = predicateIff (boolCond r true) (.eq (length xs) (.integer 0))` | `r ⇔ L(xs) = 0` |
| List.prepend | `.refined (.list (.tvar 0)) (prependPredicate (.var 0) (.var 2))`。`.eq (length r) (.add (length xs) (.integer 1))` | `L(r) = L(xs)+1` |
| List.concatenate | `.refined (.list (.tvar 0)) (concatenatePredicate (.var 0) (.var 2) (.var 1))`。`.eq (length r) (.add (length xs) (length ys))` | `L(r) = L(xs)+L(ys)` |
| List.reverse | `.refined (.list (.tvar 0)) (reversePredicate (.var 0) (.var 1))`。`.eq (length r) (length xs)` | `L(r) = L(xs)` |

`length t` は `.measure .listLength t` である。引数の名前・型・型引数（`[TypeCtx.valueParam]`）・効果・許容条件は通常の行の `StandardListResponse.API.signature` と同じであり、`signature_erases` が「結果の型を通常のものに戻すと通常の署名に一致する」ことを `rfl` で示す。isEmpty の同値の形は、既存の比較の精密な行（`StandardOperatorPrecision.Entry.predicate` の `.order`）と同じ `predicateIff (boolCond (.var 0) true) …` に揃えた。

| ファイル | 内容 |
|---|---|
| `L/StandardListLengthRelations.lean`（新規、497行） | 述語4・署名4・`API`（4構成子と `base`・`name`・`signature`）・具体化した依存列4（`*_tel`）・正常値の篩の評価4（`*_eval`）・述語が偽になる例5・値の応答4（`*_value`）・全入力の応答4（`*_response`）とまとめの `response`・表（`lookup`・`lookup_name`・`table`・`table_delta`・`table_response`） |
| `<repo>/formal/Benitoite.lean`（1行追加） | 新しいモジュールの `import`。単位の節に「触るファイル」の名指しが無いため、下流のファイル（`StandardModelSignatures.lean` 以降）を作り直さずに既定 build へ入れる経路として根に置いた。R40-L.03b2 で `StandardModelSignatures.lean` が取り込めば重複の `import` になるが害は無い |
| [axioms.lean](axioms.lean)（新規） | 新しい31件と既存の主な定理11件の公理依存の監査 |
| 本書 | 実装・検査・監査と申し送りの記録 |

標準表の p261・p263・p256・p265 の参照先（`source9`）と、行ごとの場合の5ファイル、実入口は変更していない。四条件の (1) 参照先の切り替え・(2) 実際の表の確認・(3) 合成表の応答への接続・(4) 実入口の受理と拒否は R40-L.03b2 の作業であり、この単位だけで Rust の R40.30 を起動しない。`Surface/` の規則のファイルと `StandardModelSignatures.lean` は触っていない。既存の通常の行の照合（`StandardCollectionModel`）と `StandardListResponse` は変更していない。

### 応答の定理

```lean
theorem response {P B Ψ ts es rs ws r e} (api : API)
    (args : BuiltinArgs P B Ψ api.name api.signature ts es rs ws r e) :
    ∃ out, api.base.delta api.name ts es rs ws = some out ∧
      Outcome.Typed P B Ψ out r ∧ AdequateResult ws out ∧ (∀ n, out ≠ .exit n)
```

`api.base.delta` は通常の行の `StandardListResponse.API.delta`（isEmpty は `lengthDelta`、prepend は `insertDelta`、concatenate・reverse は `sequenceDelta`）である。四つの個別の定理（`isEmpty_response`・`prepend_response`・`concatenate_response`・`reverse_response`）は、それぞれ名前を具体化した同じ形を持つ。入力は新しい署名に対する任意の `BuiltinArgs` 一つであり、長さの上限や正常応答の仮定を足していない。

正常値の篩は、実際の δ が返す値（`.const (.boolean xs.isEmpty)`、`.list (x :: xs)`、`.list (xs ++ ys)`、`.list xs.reverse`）の観測で述語が `some true` に評価されることから `StandardHeadTail.refine_value` で得る（`*_eval`）。値の型は既存の `insert_reply`・`concatenate_reply`・`reverse_reply` から、閉じ方と適切さは結果の各要素が入力に由来することから得る。通常の4行の δ は停止を返さないので、停止を正常値へ写す枝は無い。

`table base` は `StandardListResponse.table base` の署名だけを `lookup`（四つの名前に精密な署名、それ以外は `none`）に替えたものである。`table_delta` は δ が通常の表と同じであることを `rfl` で示し、`table_response` は `(table base).sig api.name = some api.signature` と全入力の応答を合わせて示す。

## 2. 完了条件と検査

以下の `<locked-lake>` は、依頼で指定された共有ロックのラッパーである。全て `<repo>/formal/` で実行した。

```sh
LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks \
  <main-repo>/private/tools/lean/lake-locked.sh claude <引数>
```

| 検査 | コマンド（`<locked-lake>` の引数） | 結果 |
|---|---|---|
| 開始時の既定 build | `build`（`/usr/bin/time -l` で包む） | 済み。`Build completed successfully (2552 jobs).`、`[lake-locked] wait=5s run=0s rc=0`。依頼文では `.lake` が無いとされていたが、生成物は既にあり（前の単位 R40-L.02b2 の build による）、増分で終わった |
| 単一ファイル | `env lean -M 12288 Benitoite/Release/Refinement/StandardListLengthRelations.lean` | 済み。最後の実行は終了0、`[lake-locked] wait=5s run=2s rc=0`、警告なし |
| 既定 build | `build`（`/usr/bin/time -l` で包む） | 済み。lake は終了0。`✔ [2550/2552] Built Benitoite.Release.Refinement.StandardListLengthRelations (2.3s)`、`Build completed successfully (2552 jobs).`、`[lake-locked] wait=0s run=7s rc=0` |
| A-L | `env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.03b1/axioms.lean` | 済み。終了0、`[lake-locked] wait=0s run=0s rc=0`。42件とも許可された三公理の範囲 |

単一ファイルの検査は12回実行した（全て `run` は1〜2秒）。失敗した7回は、不要になった二つ目の `simp`（"No goals"）、isEmpty の評価に `Observation.compare` と `n + 1 ≠ 0` の不足、`simp` が `termBind_listValue` で `closed_list` より先に束縛を開いた型の不一致（前例と同じ `simpa only` に直した）、補助の tactic マクロの構文の誤り二回、concatenate の結果の型に残った `a.norm` だった。heartbeat の上限を上げて解決したものは無い（ファイルの `maxHeartbeats 4000000` は前例の `StandardListLengthResponse` と同じ値）。

### 既定 build の時間と最大常駐量

作業末の既定 build は一度実行し、既定の全対象が成功した。

```sh
/usr/bin/time -l env LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks \
  <main-repo>/private/tools/lean/lake-locked.sh claude build
```

終了の出力:

```text
✔ [2550/2552] Built Benitoite.Release.Refinement.StandardListLengthRelations (2.3s)
Build completed successfully (2552 jobs).
[lake-locked] wait=0s run=7s rc=0
        7.28 real         4.13 user         1.88 sys
          2576760832  maximum resident set size
```

外側の所要は7.28秒、ロックの待ちは0秒である。新しいモジュールは根からだけ取り込まれるので、作り直したのはこのモジュールと根だけである。最大常駐量は2,576,760,832バイト（2.400 GiB）で、`/usr/bin/time -l` の表示（macOS では単位はバイト）である。子プロセスについての最大値であり、同時に動いた全プロセスの合計ではない。`/usr/bin/time` 自体も終了0だった。

A-L の外側の所要は0.75秒、最大常駐量は1,883,389,952バイト（1.754 GiB）、ロックの待ちは0秒である。

## 3. 公理と言明の監査

B_WORK との差分は、新しいファイル `L/StandardListLengthRelations.lean` と、根 `formal/Benitoite.lean` の `import` 一行だけである（`git diff --stat` は `formal/Benitoite.lean | 1 +`、他の追跡中のファイルの差分は無い）。既存の定義・定理・主な言明（`Typing.lean`・`MainStatements.lean`・`MainTheorems.lean`・`MainEffects.lean`・`Adequate.lean`・`Admissible.lean` を含む）は変えていない。新しい公理・信頼条件、主な言明の前提・結論の変更、結論の弱化は無い。

```text
git diff --check: 出力なし
新しいファイルの sorry・axiom・admit・unsafe・native_decide・implemented_by・extern: 0件（grep の終了1）
共通指示10の Rust の追加行（crates/benitoite/src・examples）: 0件（Rust の差分自体が無い）
```

作業末の build の後に [axioms.lean](axioms.lean) を実行し、新しい31件（述語・署名・`signature_erases`・依存列・評価・値の応答・全入力の応答・`response`・`lookup`・`lookup_name`・`table`・`table_delta`・`table_response`）と既存の主な定理11件の計42件を監査した。監査ファイルの `#print axioms` の名前の列と出力の名前の列が同じ42件であること、出力中の全公理名が `propext`・`Classical.choice`・`Quot.sound` の集合に含まれることを Python で照合した。

```text
names match: True 42 42
axioms used: ['Classical.choice', 'Quot.sound', 'propext'] subset: True
```

出力のうち、新しい行の代表と主な定理は次のとおりである（全行は同じ形）。

```text
'Benitoite.Release.Refinement.StandardListLengthRelations.isEmptyPredicate' does not depend on any axioms
'Benitoite.Release.Refinement.StandardListLengthRelations.isEmptySignature' does not depend on any axioms
'Benitoite.Release.Refinement.StandardListLengthRelations.signature_erases' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardListLengthRelations.response' depends on axioms: [propext,
'Benitoite.Release.Refinement.StandardListLengthRelations.table_response' depends on axioms: [propext,
'Benitoite.Release.Refinement.preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.effect_soundness' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound' depends on axioms: [propext,
[lake-locked] wait=0s run=0s rc=0
```

## 4. 試験の作成時の関門

共通指示8に従い、test-audit の四つの問いを文のまま写し、今回の適用を記す。Rust の試験は追加・変更していない。任意の型付き入力に対する証明をこの単位の検査とし、実入口の受理・拒否の例は R40-L.03b2 に置く。小さな具体値の例は、述語が契約を越える組で偽になること（述語が空でないこと）を示す5件だけである。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 四つの組込みの正常値が、入力列の長さとの関係（isEmpty の真偽と長さ0の同値、前置きの増分1、連結の和、反転の等号）を満たす契約を、全入力の応答の証明で守る。述語が偽になる5例は、述語が自明に真でないことを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** δ が要素を落とす・重ねる、isEmpty の真偽を取り違える、署名の変数の番号（`.var 1`・`.var 2`）を誤って別の引数の長さを参照する、述語の和の項を取り違える場合に証明が成立しなくなる。述語を `Pred.truth` などに弱めると偽の例が成立しなくなる。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 通常の行の応答の定理（`StandardListResponse.response`）は基の型だけを保証し、`Relation` は署名の型へ現れない。今回は下層の精密な契約の証明を加え、四つの名前を一つの `API` とまとめの `response` で扱った。実入口の例は重ねていない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 不要である。追加した署名・定理・表は、R40-L.03b2 が既存の標準表へ接続するための定義である。通常の行の非公開の補助（要素の閉じ方と適切さ）は、`StandardListResponse` の公開範囲を広げずに新しいファイルへ写した。

## 5. 計画との対応と申し送り

- 依頼文の写しと `units-lean.md` の R40-L.03b〜.06 の節、判断表の J-R40-2 案 A は一致した。単位の節に「触るファイル」の名指しが無いため、前例（R40-L.03a の「`L/StandardListResponse.lean`（又は新しい下層のモジュール）」）に倣って新しい下層のモジュールを置いた。
- 作業末の検査は取りまとめの補足に従い、既定の `lake build` と A-L とした。共通指示の `check.sh --level work`、Rust の試験、全比較は実行していない。標準のソースを変更していないため `gen_skill` は対象外である。
- git の書き込み操作について: 控えを作るときに誤って `git add -N formal/Benitoite/Release/Refinement/StandardListLengthRelations.lean`（索引へ追加の予定を記す操作）を一度実行し、直後に `git restore --staged` で索引を元に戻した。HEAD・ブランチ・作業木の他の内容は変えておらず、作業末の `git status --short` は `M formal/Benitoite.lean` と未追跡の2件（新しいモジュールと本ディレクトリ）だけである。
- 控えを `R40-L.03b〜.06-01.patch`（値の応答まで）と `R40-L.03b〜.06-02.patch`（最終）として指定の checkpoint に置いた。新しいファイルは未追跡なので、控えは `git diff <B_WORK> -- formal` に `git diff --no-index /dev/null <新しいファイル>` を足して作った。最終のファイルの SHA-256 は `80ced3e93fe7239b45ab9b3e7eadfeb332f61b250c42b98f880d468e6c705241` である。改造の記録は控えの一時ファイルに依存しない。
- 所要: lake の実行の記録で、開始時の build（17:18）から A-L（17:27）まで約9分だった。見込み（30〜60分）の範囲に収まった。

### R40-L.03b2 への申し送り

- 参照先の切り替え: `Primitive.provider` の p261・p263・p256・p265 を `StandardListLengthRelations.table signatureBase` に、`Primitive.signature` をそれぞれ `isEmptySignature`・`prependSignature`・`concatenateSignature`・`reverseSignature`（又は `API.signature .isEmpty` など）に替える。`StandardModelSignatures.lean` に `import Benitoite.Release.Refinement.StandardListLengthRelations` を足す（根の `import` はそのままでよい）。
- 行ごとの場合（`StandardModelCollectionRows.lean`）: 今の `PureRow.list .p261 .isEmpty rfl rfl rfl` などは通常の署名を要求する。R40-L.03a の `PureRow.listLength` と同じ形で、`PureRow.of_response row hname hsig (delta := api.base.delta)` に `hdelta` として既存の非公開の `list_delta api.base` を、応答として `StandardListLengthRelations.response api args` を渡せる。provider の δ は `table_delta` により通常の表と同じなので、`hprovider : row.provider.delta = (StandardListResponse.table signatureBase).delta` は `rfl` で示せる見込みである。
- 他の4ファイル（`StandardModelCollectionInputs.lean` の `PureRow.Satisfiable`、`StandardModelScoped.lean` の形成・kind・sort・範囲、`SurfaceStandardSupport.lean` の有限支持、`StandardModelResponse.lean` の実表の確認）は R40-L.03a の p262 の追随と同じ形になる見込みである。R40-L.03a では `StandardModelCoreBodies.lean`・`Surface/RangeLeafExamples.lean`・`Surface/PredicateSimulationFixedProviders.lean` にも結論を保つ追随が要った。今回の4名を参照する本体・例（例えば `concatenate` を使う標準の本体や、述語の写しのシミュレーションの固定 provider の枝）が通常の署名との完全一致を使っていれば、同じ種類の追随が要る。`git grep -n '"List.concatenate"\|"List.reverse"\|"List.prepend"\|"List.isEmpty"\|\.p256\|\.p261\|\.p263\|\.p265' formal/` で事前に数えるとよい。
- 実入口の局所確認: Rust の R40.30 の `refinement_domains` の行と同じ入力にする。isEmpty の結果の篩は `predicateIff (boolCond (.var 0) true) (.eq (L xs) (.integer 0))` の形なので、Rust 側の写しがこの形（比較の精密な行と同じ同値の展開）で出ることを確かめる必要がある。逆変の位置の対照例（スロットを参照する篩を callback の引数に置く形）は R40-L.03a の `consumerMaterial` に倣える。
- isEmpty の述語の等号の向きは `L(xs) = 0`（左が長さ）、prepend・concatenate・reverse は左が結果の長さである。Rust の署名の表の試験は、この向きと Lean の定義名（`StandardListLengthRelations.isEmptySignature` など）で書く。
