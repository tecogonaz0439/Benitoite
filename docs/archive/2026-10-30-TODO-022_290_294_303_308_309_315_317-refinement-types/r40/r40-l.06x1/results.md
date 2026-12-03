# R40-L.06x1 の実装の結果

2026-11-19。下層の署名の行と応答の定理、既定 build、A-L を完了した。基準 B_WORK と作業末の HEAD はともに `934fc31d3f90a5051304da1563c150da4bf9dfa4` である。`<repo>` は依頼された作業木、`<main-repo>` は取りまとめのリポジトリを表す。`L/` は `<repo>/formal/Benitoite/Release/Refinement/`、`S/` は `L/Surface/` の略である。lake は全て推論サーバの包み（`<main-repo>/private/tools/lean/remote-lake.sh claude …`、以下 `<remote-lake>`）で走らせ、手元の `lake-locked.sh` と混ぜていない。

## 1. 変更と範囲

J-R40-2 の案 A に従い、Set.size・add・remove・union・intersection・difference の精密な署名と、署名に従う全入力の応答の定理を、新しい下層のモジュール `L/StandardSetSizeRelations.lean` に置いた。δ は通常の行（`StandardCollections.setDelta`）のものを共有し、署名の結果の型だけを精密にした。構成は前例 R40-L.05x1 の `L/StandardMapSizeRelations.lean` と同じである。

| 名前 | 署名の結果の型（Lean の定義。`API.signature sat api` の `ret`） | 表層の形（`.bnt` に書ける形） |
|---|---|---|
| Set.size | `.refined (.base .integer) (sizePredicate (.var 0) (.var 1))`。`sizePredicate r s = .eq r (S s)` | `Integer{r \| r = Set.size(s)}` |
| Set.add | `.refined (.set (.tvar 0)) (addPredicate (.var 0) (.var 2))`。`.or (.eq (S r) (S s)) (.eq (S r) (.add (S s) (.integer 1)))` | `Set[T]{r \| Set.size(r) = Set.size(s) or Set.size(r) = Set.size(s) + 1}` |
| Set.remove | `.refined (.set (.tvar 0)) (removePredicate (.var 0) (.var 2))`。`.or (.eq (S r) (S s)) (.eq (S r) (.add (S s) (.integer (-1))))` | `Set[T]{r \| Set.size(r) = Set.size(s) or Set.size(r) = Set.size(s) - 1}` |
| Set.union | `.refined (.set (.tvar 0)) (unionPredicate (.var 0) (.var 2) (.var 1))`。`.and (.le (S a) (S r)) (.and (.le (S b) (S r)) (.le (S r) (.add (S a) (S b))))` | `Set[T]{r \| Set.size(a) <= Set.size(r) and Set.size(b) <= Set.size(r) and Set.size(r) <= Set.size(a) + Set.size(b)}` |
| Set.intersection | `.refined (.set (.tvar 0)) (intersectionPredicate (.var 0) (.var 2) (.var 1))`。`.and (.le (S r) (S a)) (.le (S r) (S b))` | `Set[T]{r \| Set.size(r) <= Set.size(a) and Set.size(r) <= Set.size(b)}` |
| Set.difference | `.refined (.set (.tvar 0)) (differencePredicate (.var 0) (.var 2))`。`.le (S r) (S a)` | `Set[T]{r \| Set.size(r) <= Set.size(a)}` |

`S t` は `.measure .setSize t` である。`.var 1` 以降は後ろの引数から数え、s は size で `.var 1`、add・remove で `.var 2`、集合演算は a が `.var 2`、b が `.var 1` である。引数の名前（`SetAPI.names` の `s`・`x`、`a`・`b`）は `<repo>/crates/benitoite/src/prelude/stdlib/Set.bnt` の6名の宣言と一致する。型引数（`[⟨TParam.keyC,.value⟩]`）・引数の型（`SetAPI.inputs`）・効果・許容条件は通常の行の `SetAPI.signature` と同じであり、`signature_erases` が「結果の型を通常のものに戻すと通常の署名に一致する」ことを `rfl` で示す。

述語の形の選び方:

- 契約は L40 の契約表（`l40/detail.md`）の S21〜S23 と units.md の R40.33 の行（「上下限だけ（union ≤ n+k 等）」）に従った。add・remove は S22 の「一致/不一致の二枝」であり、前例の Map.set・remove と同じく常に一方の等号にせず二枝の論理和にした。集合演算は縮約があるので等号を付けず、S23 の上限（union ≤ n+k、intersection ≤ min、difference ≤ n）を記した。
- **union の下限**: units-lean.md のこの単位の行が「使う既存の補題」に名指しした `StandardMapSet.set_union_reply_bounds` は、上限に加えて `max left.length right.length ≤ out.length` を示す。S23 の「上下限」と合わせて、union には下限（両入力の大きさ以上）も入れた。intersection・difference の下限（S23 の `0≤m`）は大きさの観測の非負から従うので入れていない。union の下限を外すかは R40-L.06x2 の前に取りまとめが決めてよい（外すなら `unionPredicate` から二つの連言を消すだけで、証明は上限の側だけが残る）。
- **表層で書ける形に限った**: `min(n,k)` は二つの不等号の連言で書いた。`Set.size(s) - 1` は前例と同じく `.add (S s) (.integer (-1))` にした（処理系の `lower_sum` は減算の右辺を反転し、整数のリテラルは値の側で符号を畳む）。
- **連言の結合の向き**: 処理系の篩の写し（`<repo>/crates/benitoite/src/typeck/refine_lower.rs` の `lower_logic`）は `and` の連なりを左から積む（`Pred::And(Pred::And(p,q),r)`）。Lean の型の正規化（`Ty.refineNorm` が `Pred.conjuncts` で平らにし `Pred.ofConjuncts` で右結合に詰め直す）の正規形は右結合なので、Lean の述語は右結合で書いた。依存列の具体化（`api_tel`）はこの正規化を通っても同じ形になる。二つの連言の intersection では両者の字面が一致する。三つの連言の union は、処理系の写しの字面と Lean の正規形が結合の向きだけ異なる（第6節）。

| ファイル | 内容 |
|---|---|
| `L/StandardSetSizeRelations.lean`（新規、733行） | 述語6・`API`（6構成子と `base`・`name`・`predicate`・`signature`・`tel`）・署名の別名6・`signature_erases`・具体化した依存列 `api_tel`・正常値の篩の評価6（`size_eval`・`add_eval`・`remove_eval`・`union_eval`・`intersection_eval`・`difference_eval`）・述語が偽になる例6・値の応答6（`size_value`〜`difference_value`）・全入力の応答6とまとめの `response`・表（`lookup`・`lookup_name`・`withSignatures`・`withSignatures_delta`・`withSignatures_sig`） |
| `<repo>/formal/Benitoite.lean`（1行追加） | 新しいモジュールの `import`。前例 R40-L.05x1・R40-L.03b1 と同じく、下流のファイルを作り直さずに既定 build へ入れる経路として根に置いた |
| [axioms.lean](axioms.lean)（新規） | 新しい45件と既存の主な定理11件の公理依存の監査 |
| 本書 | 実装・検査・監査と申し送りの記録 |

標準表の p291・p284・p290・p293・p289・p286 の参照先（`source22`）と、行ごとの場合の4ファイル、実入口の表は変更していない。四条件の (1) 参照先の切り替え・(2) 実際の表の確認・(3) 合成表の応答への接続・(4) 実入口の受理と拒否は R40-L.06x2 の作業であり、この単位だけで Rust の R40.33 を起動しない。`S/` の規則のファイルと `StandardModelSignatures.lean` は触っていない。既存の通常の行（`StandardCollectionModel`・`StandardCollectionResponse`・`StandardMapSet`）は変更していない。依頼文の「触るファイル」の外のファイルの追随は無い。

### 応答の定理

```lean
theorem response {P B Ψ ts es rs ws r e} (api : API) (table : StandardKeyTyping.Table P B)
    (valid : P.VarianceValid) (cs : List ConName)
    (args : BuiltinArgs P B Ψ api.name (api.signature B.sat) ts es rs ws r e) :
    ∃ out, setDelta cs api.name ts es rs ws = some out ∧
      Outcome.Typed P B Ψ out r ∧ AdequateResult ws out ∧ (∀ n, out ≠ .exit n)
```

前提は通常の行の `set_api_response` と同じ鍵の表 `table` と変性の妥当性 `valid` である。構成子の並び `cs` は任意にとる（`normalized_map_exists`・`set_add_measure`・`set_remove_measure`・`set_algebra_measure`・`set_union_reply_bounds`・`set_algebra_reply` が `cs` について一般であるため）。合成表の `collectionDelta` の並びはその特別な場合である。六つの個別の定理（`size_response`・`add_response`・`remove_response`・`union_response`・`intersection_response`・`difference_response`）は、それぞれ名前を具体化した同じ形を持つ。入力は新しい署名に対する任意の `BuiltinArgs` 一つであり、大きさの上限や正常応答の仮定を足していない。

正常値の篩は、実際の δ が返す値の観測で述語が `some true` に評価されることから `StandardHeadTail.refine_value` で得る。入力の Set の観測の大きさは `normalized_set_measure`（要素の列が閉じていることは `StandardKeyTyping.key_closed_slots`）、add・remove の結果の大きさは `set_add_measure`・`set_remove_measure`、集合演算の結果の大きさは `set_algebra_measure`（観測の大きさが項目の数に等しい）、項目の数の上下限は union が `set_union_reply_bounds`、intersection・difference が `set_algebra_reply` である。三つの補題が返す出力の項目の列は、δ の値の単射（`Outcome.val.inj`・`Val.setV.inj`）で同じ長さに揃える（補助の `algebra_common`）。remove の n−1 の枝では、同じ要素があるときに項目の数が正であることを `List.length_pos_of_mem` で示し、自然数の引き算を `n + (-1)` に移す。値の型・閉じ方・適切さは通常の行と同じ補題（`set_add_reply`・`set_remove_reply`・`set_update_ground`・`set_update_ready`・`set_algebra_ground`・`set_algebra_ready`）から得る。size の δ（`countReply`）は表現外の大きさで停止を返し、その枝は停止のまま型付ける（正常値へ写す枝は無い）。

要素の型が Set のとき（`Set[Set[T]]`）、δ の `[.setV xs,.setV ys]` の枝は add・remove と集合演算で共有される。add・remove の側は既存の `set_add_measure`・`set_remove_measure`・`set_update_ground`・`set_update_ready` が `cases x` でこの枝も扱っているので、追加の場合分けは要らなかった。

`withSignatures base sat` は `base` の δ を保ち（`withSignatures_delta` は `rfl`）、六つの名前の署名だけを `lookup sat` に替えた表である。`withSignatures_sig` は `(withSignatures base sat).sig api.name = some (api.signature sat)` を示す。

## 2. 完了条件と検査

以下は全て `<repo>/formal/` で実行した。

```sh
LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks \
  <main-repo>/private/tools/lean/remote-lake.sh claude <引数>
```

| 検査 | コマンド（`<remote-lake>` の引数） | 結果 |
|---|---|---|
| 開始時の既定 build | `build`（`/usr/bin/time -l` で包む） | 済み。`Build completed successfully (2558 jobs).`、`[remote-lake] sync=1s run=1s rc=0`、外側1.29秒。依頼文では `.lake` がまだ無いとされたが、サーバの作業木ごとの `.lake` は前の単位（R40-L.05x2）の build のまま最新であり、作り直しは無かった |
| 単一ファイル（Set の行） | `env lean -M 12288 Benitoite/Release/Refinement/StandardSetSizeRelations.lean` | 済み。`[remote-lake] sync=1s run=2s rc=0`、出力なし（警告なし）。一回目で通った |
| 単一ファイルの確かめ | 同じ内容の写しの末尾に `#check @…response` と `#print axioms …response` を足した一時のファイル（作業木の外の scratchpad。`<remote-lake>` が送って実行） | 済み。`[remote-lake] sync=1s run=2s rc=0`。`response` の型が第1節の言明のとおり表示され、公理は `[propext, Classical.choice, Quot.sound]`。速く終わった検査が実際に定理を確かめたことの確認であり、作業木には入れていない |
| 既定 build（作業末） | `build`（`/usr/bin/time -l` で包む） | 済み。lake は終了0。`✔ [2557/2559] Built Benitoite.Release.Refinement.StandardSetSizeRelations (2.1s)`、`Build completed successfully (2559 jobs).`、`[remote-lake] sync=1s run=3s rc=0` |
| A-L | `env lean -M 12288 <repo>/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.06x1/axioms.lean`（絶対パスで渡した） | 済み。`[remote-lake] sync=0s run=1s rc=0`。56件とも許可された三公理の範囲（第3節） |

単一ファイルの検査は、包みの記録で Set の行を1回（ほかに確かめの写しを1回）実行し、失敗は無かった。heartbeat の上限は前例 `StandardMapSizeRelations` と同じ `maxHeartbeats 4000000` のままであり、上げて解決したものは無い。作業末の build の出力の `warning` の行は、全て既存のファイル（`OperationRangeExamples.lean`・`S/MethodOperationRangeExamples.lean` などの未使用の simp 引数）の再表示であり、新しいモジュールの行は警告なしの `✔` である。

### 既定 build の時間と最大常駐量

作業末の既定 build は一度実行し、既定の全対象が成功した。

```sh
/usr/bin/time -l env LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks \
  <main-repo>/private/tools/lean/remote-lake.sh claude build
```

終了の出力:

```text
✔ [2557/2559] Built Benitoite.Release.Refinement.StandardSetSizeRelations (2.1s)
Build completed successfully (2559 jobs).
[remote-lake] host-wait=0s
[remote-lake] sync=1s run=3s rc=0 host=mpgz690edgew
        4.11 real         0.05 user         0.10 sys
```

外側の所要は4.11秒（送りを含む）、サーバの slot の待ちは0秒である。新しいモジュールは根からだけ取り込まれるので、作り直したのはこのモジュールと根だけである。build はサーバで実行したので、最大常駐量は分からない（手元の `/usr/bin/time -l` の値は ssh の包みのもので、Lean の値ではない）。`/usr/bin/time` 自体も終了0だった。A-L もサーバで実行し、外側の所要は1.56秒、終了0である。

## 3. 公理と言明の監査

B_WORK との差分は、新しいファイル一つ（`L/StandardSetSizeRelations.lean`）と、根 `formal/Benitoite.lean` の `import` 一行だけである（`git diff --stat` は `formal/Benitoite.lean | 1 +`、他の追跡中のファイルの差分は無い）。既存の定義・定理・主な言明（`Typing.lean`・`MainStatements.lean`・`MainTheorems.lean`・`MainEffects.lean`・`Adequate.lean`・`Admissible.lean` を含む）と `S/` の規則のファイルは変えていない。新しい公理・信頼条件、主な言明の前提・結論の変更、結論の弱化は無い。

```text
git diff --check: 出力なし（終了0）
新しいファイルの sorry・admit・axiom・unsafe・native_decide・implemented_by・extern: 0件（grep の終了1）
共通指示10の Rust の追加行（crates/benitoite/src・examples）: 0件（Rust の差分自体が無い。git diff の行数 0）
```

作業末の build の後に [axioms.lean](axioms.lean) を実行し、新しい45件（述語・`size`・`API` とその関数・署名の別名・`signature_erases`・依存列・評価・値の応答・全入力の応答・`response`・表）と既存の主な定理11件の計56件を監査した。監査ファイルの `#print axioms` の名前の列と出力の名前の列が同じ56件であること、出力中の全公理名が `propext`・`Classical.choice`・`Quot.sound` の集合に含まれることを Python で照合した。

```text
names match: True 56 56
axioms used: ['Classical.choice', 'Quot.sound', 'propext'] subset: True
errors: 0
```

出力のうち、新しい行の代表と主な定理は次のとおりである（全行は同じ形）。

```text
'Benitoite.Release.Refinement.StandardSetSizeRelations.sizePredicate' does not depend on any axioms
'Benitoite.Release.Refinement.StandardSetSizeRelations.signature_erases' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardSetSizeRelations.api_tel' depends on axioms: [propext,
'Benitoite.Release.Refinement.StandardSetSizeRelations.response' depends on axioms: [propext,
'Benitoite.Release.Refinement.StandardSetSizeRelations.withSignatures_sig' depends on axioms: [propext,
'Benitoite.Release.Refinement.preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.steps_preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound' depends on axioms: [propext,
[remote-lake] sync=0s run=1s rc=0 host=mpgz690edgew
```

非公開の補助（`algebra_common`・`algebra_ground`・`closed_set`・`bind_elements`・`key_code`・`set_exists`・`shape`・`closed_type`・評価の補助）は監査ファイルから名前で引けないが、それらを使う公開の定理（`*_value`・`*_response`・`response`）の公理依存に含まれるので、上の照合で範囲に入っている。

## 4. 試験の作成時の関門

共通指示8に従い、test-audit の四つの問いを文のまま写し、今回の適用を記す。Rust の試験は追加・変更していない。任意の型付き入力に対する証明をこの単位の検査とし、Set の6名の実入口の受理・拒否の例は R40-L.06x2 に置く。小さな具体値の例は、述語が契約を越える組で偽になること（述語が空でないこと）を示す6件である。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 六つの組込みの正常値が、入力の Set の大きさとの関係（size の等号、add の n か n+1、remove の n か n−1、union の max(n,k) 以上 n+k 以下、intersection の n 以下かつ k 以下、difference の n 以下）を満たす契約を、全入力の応答の証明で守る。述語が偽になる6例は、述語が自明に真でないことを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** δ が項目を落とす・重ねる、add・remove の枝を取り違える（同じ要素で大きさを変える）、集合演算の名前を取り違える（例えば union が共通部分を返す）、署名の変数の番号（`.var 1`・`.var 2`）を誤って a と b を入れ替える・別の引数を参照する場合に証明が成立しなくなる。述語を `Pred.truth` などに弱めると偽の例が成立しなくなる。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 通常の行の応答の定理（`set_api_response`）は基の型だけを保証し、大きさの関係は署名の型へ現れない。今回は下層の精密な契約の証明を加え、六つの名前を一つの `API` とまとめの `response` で扱った。集合演算の三つの値の応答は共通の補助（`algebra_common`・`algebra_ground`）を共有する。通常の行の非公開の補助（鍵の符号の存在）は、`StandardCollectionResponse` の公開範囲を広げずに新しいファイルへ写した（前例の Map の行と同じ）。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 不要である。追加した署名・定理・表は、R40-L.06x2 が既存の標準表へ接続するための定義である。

## 5. 計画との対応

- 依頼文の写しと `units-lean.md` の R40-L.03b〜.06 の節、units.md の群 F の R40.33 の行、判断表の J-R40-2 案 A は一致した。単位の節に「触るファイル」の名指しが無いため、前例（R40-L.05x1・R40-L.03b1）に倣って新しい下層のモジュールを置き、根から取り込んだ。
- 作業末の検査は取りまとめの補足に従い、既定の `lake build` と A-L とした。共通指示の `check.sh --level work`、Rust の試験、全比較は実行していない。標準のソースを変更していないため `gen_skill` は対象外である。git の書き込み操作はしていない。作業末の `git status --short` は `M formal/Benitoite.lean` と未追跡の2件（新しいモジュールと本ディレクトリ）だけである。
- 控えを `R40-L.06x1-01.patch`（最終）として指定の checkpoint に置いた。新しいファイルは未追跡なので、控えは `git diff <B_WORK> -- formal` に `git diff --no-index /dev/null <新しいファイル>` を足して作った。控えの後に formal の変更は無い。最終のファイルの SHA-256 は `L/StandardSetSizeRelations.lean` が `006cd1f266a0590b5b9c1b975deab78e7e0c0e9e5b839f97585c5c6c17d4d5a9` である。改造の記録は控えの一時ファイルに依存しない。
- 所要: 包みの記録で、開始時の build（21:05）から A-L（21:13）まで約8分だった（読みを含めた作業全体は約20分）。見込み（45〜75分）の範囲に収まった。

## 6. R40-L.06x2 への申し送り

- **参照先の切り替え**: `Primitive.provider` の p291・p284・p290・p293・p289・p286 を `StandardSetSizeRelations.withSignatures collectionProvider signatureBase.sat`（δ は `collectionProvider` のまま。`withSignatures_delta` は `rfl`）に、`Primitive.signature` をそれぞれ `StandardSetSizeRelations.sizeSignature signatureBase.sat`・`addSignature`・`removeSignature`・`unionSignature`・`intersectionSignature`・`differenceSignature`（又は `API.signature signatureBase.sat .size` など）に替える。p288（Set.fromList）・p292（Set.toList）は既に `source1` の精密な行（`StandardCollectionPrecision.signature`）であり、p285（contains）・p287（empty）は通常のままなので触らない。`StandardModelSignatures.lean` に `import Benitoite.Release.Refinement.StandardSetSizeRelations` を足す（根の `import` はそのままでよい）。
- **行ごとの場合**: `git grep -l "case pNNN =>" formal/` を6名で数え直すと、いずれも `StandardModelCollectionInputs.lean`・`StandardModelCollectionRows.lean`・`StandardModelScoped.lean`・`SurfaceStandardSupport.lean` の4ファイルである（依頼文の冒頭の表の5ファイルのうち `StandardModelSignatures.lean` は参照先）。R40-L.05x2 の Map の5名と同じ種類の追随（`PureRow.set` に代わる `PureRow.setSize` を `PureRow.of_keys` と `StandardSetSizeRelations.response api env.keys env.valid cs args` で作る、`PureRow.Satisfiable` の Set の版、`scoped_set` の Set の版、`group6` の各 case を `repeat' constructor` の形にする、`StandardModelResponse.lean` の実表の確認）になる見込みである。`response` は `MapSetDeclarations` を要らない。
- **Map と違う形**: union の上限 `S(r) <= S(a) + S(b)` は二つの大きさの和（`.add (S a) (S b)`）であり、Map の行の `.add (M m) (.integer c)` と違って整数のリテラルを含まない。intersection・union は `.and`、全て `.le` を使う。有限支持（`SurfaceStandardSupport.lean` の `atoms`）と実入口の論理（証明書の探索の線形の不等式）でこの形が扱えるかを最初に確かめるとよい。
- **追随の候補の数え直し**: `git grep -c '"Set.size"\|"Set.add"\|"Set.remove"\|"Set.union"\|"Set.intersection"\|"Set.difference"\|\.p284\b\|\.p286\b\|\.p289\b\|\.p290\b\|\.p291\b\|\.p293\b\|SetAPI.size\|SetAPI.add\|SetAPI.union' -- formal/` は、新しいファイルを除いて次の12ファイルに当たった: `StandardCollectionExamples.lean`（13）、`StandardCollectionResponse.lean`（6）、`StandardMapSet.lean`（40）、`StandardModelCollectionInputs.lean`（6）、`StandardModelCollectionRows.lean`（7）、`StandardModelGeneral.lean`（10）、`StandardModelPrimitiveLookup.lean`（6）、`StandardModelSignatures.lean`（19）、`StandardSignatureExamples.lean`（6）、`S/PredicateSimulationSetProviders.lean`（15）、`S/PredicateStandardSupport3.lean`（6）、`SurfaceStandardSupport.lean`（7）。R40-L.05x2 では Map の対応するファイルのうち `StandardModelGeneral.lean` だけに追随が要り、`StandardModelPrimitiveLookup.lean`・`StandardSignatureExamples.lean`・`S/PredicateSimulation*Providers.lean`・`S/PredicateStandardSupport3.lean` は変えずに通った（r40-l.05x2/results.md）。
- **連言の結合の向き（union）**: 処理系の写しは `a and b and c` を `And(And(a,b),c)` に、Lean の正規形は `and a (and b c)` にする（第1節）。実入口の局所確認の入力を Rust の R40.33 の `refinement_domains` の行と同じにするとき、署名の比較や交換の書き出しが `Pred.conjNorm` を通すかを確かめる。通さない比較があるなら、Lean の述語の字面を左結合に替えるか（`api_tel` の正規化と合わなくなる）、処理系の側の写しを正規化するかを取りまとめが決める。union の下限を外す判断（第1節）をするなら、連言は二つ以下になりこの差も消える。
- **実入口の局所確認の例**: 受理の例には、`Set.add(s, x)` の結果の大きさを `n ≤ S(r) ≤ n + 1` として使う形、`Set.union(a, b)` の結果を `Set.size(a) <= ` の篩を持つ引数へ渡す形、`Set.intersection(a, b)` の結果を `Set.size(r) <= Set.size(b)` として使う形を、拒否の例には `Set.add` の結果を常に `n + 1` と主張する形、`Set.union` の結果を `Set.size(a) + Set.size(b)` に等しいと主張する形、`Set.difference` の結果を `Set.size(b)` 以下と主張する形（S23 にない上限）を入れるとよい。逆変の位置の対照例（スロットを参照する篩を callback の引数に置く形）は `ListLengthRelationEntryExamples` の `consumerDef` と R40-L.05x2 の `MapSizeRelationEntryExamples` に倣える。R40-L.05x1 の括弧の確かめ（第4節）のとおり、実引数に括弧を付けない形にしておく。
