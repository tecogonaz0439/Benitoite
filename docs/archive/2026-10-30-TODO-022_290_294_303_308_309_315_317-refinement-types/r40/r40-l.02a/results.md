# R40-L.02a の実装の結果

2026-11-19。基準 B_WORK は `c6cb61db26f9788c94f85223799e5c1867a3af54` である。`<repo>` は指定された作業木、`<shared>` は指定された控え・ロックの保存先、`<main-repo>` は取りまとめのリポジトリを表す。`L/` は `<repo>/formal/Benitoite/Release/Refinement/` である。担当は Claude（Opus 5.5 のサブエージェント）。

## 1. 開始時の状態と本体の方式

開始時、公開名 `NonEmptyList.tail` の合成表の行 b032 は、通常側の旧 getter（名目の record `NonEmptyList` の欄 `rest` を返す。`StandardOrdinaryCoreProgram.program.defs "NonEmptyList.tail"`）を指していた。`PublicNames.safeEntries` の `safeTail`・`NonEmptyList.tail` の二行は `composed = none` であった（`composed_missing`）。

精密な本体の方式は次の理由で決めた。

| 候補 | 判定 | 根拠 |
|---|---|---|
| `L/StandardSafeSlice.lean` の `tailBody`（`%List.slice` の精密な署名 `sliceSignature` を読む） | 使わない | `sliceSignature` はこのファイルの局所の表にしかない。合成表で `%List.slice` は仮定側の名前（`StandardModel.deltaNames`）であり、仮定側の表の署名は任意なので、標準の本体の型付け（`BodyEnv`）はそれに依れない。合成表へ行を足すのは組込みの行の追加であり、この単位の範囲を越える |
| 列のパターン `[x, ...rest]` で照合して `rest` を返す | 使えない | 腕の事実は `pathFacts`（非空の試験）と構成子の欄の結び（`fieldFacts`、`.con` のパターンだけ）であり、`rest` と元の列の長さを結ぶ事実を足さない |
| 合成表の `List.tail`（p267。`StandardHeadTail.tailSignature`）を呼び、`Option` で分ける | 採用 | p267 は精密な署名を持つ。`None` なら入力が空、`Some` なら欄の長さが入力の長さから1を引いた値（`tailPredicate`）。精密な `mapFrom`（b101）と同じ読み方で型付く |

採用した本体（`L/StandardSafeBodies.lean` の `publicTailBody`）:

```lean
.letIn (.app (.prim "List.tail" [a] [] []) [.var 0])
  (.match (.var 0)
    [.mk [⟨.con "Option.None" [],[]⟩] none (.ret (.list [])),
     .mk [⟨.con "Option.Some" [.var],[0]⟩] none (.ret (.var 0))])
```

`None` の腕は型の上で届かない。腕の中で、`List.tail` の契約の `None` 側（入力が空）と、引数の非空の篩（`0 < L(value)`）が矛盾し、線形の反駁の証明書（`tail_none_checked`、`decide` で検査）で結論を導く。値 `[]` は届かない腕の構文上の値であり、篩や長さの検査を外して受理を広げるものではない（共通の指示3 の「失敗を真として返す」「既定値に落とす」には当たらない。届かないことは型付けの証明そのものが示す）。`Some` の腕は欄の結び（`tailLinks`）と `List.tail` の契約の `Some` 側を置換の証明書（`tail_some_checked`）でつなぐ。

依存列は公開の引数名 `value` を保つ `publicTailTel` とした（`std` の `public function tail[T](value: NonEmptyList[T])` と、b105 の `nonemptyPublicTel` の前例に合わせた）。名前の欄を除き `InternalContracts.safeTail` と同じ入力・結果・効果を持つことを `publicTailTel_contract`（`rfl`）で示した。

## 2. 変更したファイル

| ファイル | 変更 | 計画との関係 |
|---|---|---|
| `L/StandardSafeBodies.lean` | `publicTailTel`・`publicTailTel_contract`・`publicTailBody`・`publicTailRow`（鍵 `NonEmptyList.tail`）を追加 | 計画の「本体」 |
| `L/StandardModelListBodies.lean` | `StandardModelPreciseList` に二つの証明書と含意の補題、`public_tail_body`・`public_tail_typed` を追加。`StandardModel` に `nonempty_tail_typed_of`（`BodyEnv` から b032 の型付け）を追加 | 計画外（下記） |
| `L/StandardModelDeclarations.lean` | b032 の元定義を `StandardSafe.publicTailRow.definition` へ切り替えた。鍵・名前・行番号・`refined = false` は保つ | 計画の本体の行（b032） |
| `L/StandardModelProgram.lean` | `case b032` を `nonempty_tail_typed_of` へ接続した | 計画の本体の行（b032） |
| `L/StandardModelWellFormed.lean` | `publicTail_scoped` を追加し、`case b032` を接続した | 計画の本体の行（b032） |
| `L/PublicNames.lean` | 二行の `composed` を `some "NonEmptyList.tail"` にした。`composed_lookup` に b032 の二つの場合を足した。`composed_missing` を `composed_all` に置き換え、`tail_lookup`・`tailEntries_lookup` を追加。冒頭と `SafeEntry` の文書コメントを更新 | 計画の `composed` の欄 |
| [axioms.lean](axioms.lean) | 実際の lookup の依存列の `example … := rfl` と公理依存の監査 | A-L |
| 本書 | 記録 | |

計画外のファイルは `L/StandardModelListBodies.lean` の一つである。精密な本体の型付けは合成表の `List.tail` の署名（`StandardModelPreciseList.Inputs`）に依り、`StandardSafeBodies.lean` は `StandardHeadTailContracts.lean`（`tailSignature` の定義）に import されるので、そこでは型付けを書けない。b105（`NonEmptyList.map` の精密な本体）の型付けが同じファイルの同じ名前空間にあり、`List.tail` の参照・`Option` の腕・欄の結び・変数の篩の読み出しの補題がそこで非公開になっているので、それを使う新しい定理として足した。既存の定義・定理は変えていない。依頼の「`L/StandardSafeBodies.lean`（本体と型付け）」のうち、型付けの置き場所だけが計画と違う。

`Surface/` の規則のファイルと String の行は触っていない。Rust と標準のソースの差分は無い（`git diff --name-only B_WORK -- crates` は 0 行）。

## 3. 完了条件

| 条件 | 状態 | 根拠 |
|---|---|---|
| (1) 参照先の切り替え（本体の行 b032 と公開名の対応） | 済み | b032 の元定義、`PublicNames.safeEntries` の二行の `composed`。C1・B2 終了0 |
| (2) 実際の表の確認 | 済み | `PublicNames.tail_lookup`（`(program externals).defs "NonEmptyList.tail" = StandardSafe.publicTailRow.definition := rfl`）、`tailEntries_lookup`、axioms.lean の三つの `example`（依存列の `rfl`、`safeTail` との一致、`composed` の二行の `decide`）。B2 と A-L で検査 |
| (3) 応答・全本体の証明への接続、既定 build | 済み | `StandardModel.body_typed_of` の `case b032`、`body_scoped` の `case b032`。B2 `Build completed successfully (2550 jobs).` |
| 既存の定理を `composed` の変更後も成り立つ形に直す（弱めない） | 済み | `composed_lookup` は19行全てで lookup を示す（以前は17行）。`composed_missing`（二行が鍵を持たない）は成り立たなくなったので、`composed_all`（鍵を持たない行は無く、`tail` の二行は b032 の鍵を持つ）に置き換えた。`safeEntries_origins`・`safeEntries_public_names`・`unified_same_tel`・`collision_refined`・`safeEntries_rows` は言明を変えずに通る |
| (4) 実入口の局所確認 | 未実施。本単位の対象外 | R40-L.02b2 に残す |

### 検査のコマンドと出力

lake は全て `env LAKE_LOCK_DIR=<shared>/locks <main-repo>/private/tools/lean/lake-locked.sh claude …` で、`formal/` から走らせた。

| 記号 | コマンド（lake の引数） | 最終の出力 |
|---|---|---|
| B1 | `build`（`/usr/bin/time -l` で包む） | `error: build failed`、`[lake-locked] wait=653s run=675s rc=1` |
| T1 | `env lean -M 12288 <scratch>/CertTry.lean`（証明書の候補の探索） | 候補の番号 `[392, 410, 489, 507]`、置換の証明書 `true`。`#eval` の一つが Repr の不足で終了1（探索の結果は得た） |
| C1 | `env lean -M 12288 -o .lake/build/lib/lean/Benitoite/Release/Refinement/StandardModelListBodies.olean Benitoite/Release/Refinement/StandardModelListBodies.lean` | 1回目 `rc=1`（`StandardSafe.C` の未展開の二件）、2回目 `[lake-locked] wait=5s run=30s rc=0` |
| B2 | `build`（`/usr/bin/time -l` で包む） | `Build completed successfully (2550 jobs).`、`[lake-locked] wait=0s run=843s rc=0` |
| A-L | `env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.02a/axioms.lean` | `[lake-locked] wait=883s run=1s rc=0` |

B1 の誤りは `StandardModelListBodies` だけの三件だった。(i) `None` の腕の証明書を推測で書いたので `decide` が偽と判定した。T1 で候補を機械的に探し、consume 5回・`combine [(0,1),(1,1)]`・`closeLinear 2` に直した。(ii) `public_tail_body` の文脈を `params true` と書き、`StandardSafe.C` と構文で一致しなかった。言明を `StandardSafe.C` に直した。(iii) `nonempty_tail_typed_of` で `precise_inputs` の暗黙の引数 `P`・`B` が決まらなかった。明示した。言明・証明書の検査器・前提は変えていない。B1 は依頼の補足の「最初の全体の build」であり、ロックの共有のため基準の状態でなく、編集を始めた後の状態から始まった（ロック待ちの間に編集した）。

## 4. build の計測

| 項目 | B1 | B2（最終） |
|---|---:|---:|
| lake の終了 | 1 | 0 |
| time の外側の所要（秒） | 1,328.18 | 842.97 |
| ロック待ち（秒） | 653 | 0 |
| ロック内の所要（秒） | 675 | 843 |
| 最大常駐量（バイト） | 3,786,506,240 | 7,130,415,104 |
| time 自身の終了 | 1（lake の終了を返す） | 0 |

最大常駐量は `/usr/bin/time -l` の `maximum resident set size` である。B2 の後に Lean のソースを変えていない。

## 5. 公理・言明・弱化の監査

A-L の34名の結果（全文は axioms.lean の対象の順）:

```text
26 depends on axioms: subset of [propext, Classical.choice, Quot.sound]
 8 does not depend on any axioms
names: 34/34; errors: none
```

新しい定義と定理の抜粋:

```text
'Benitoite.Release.Refinement.StandardSafe.publicTailTel' does not depend on any axioms
'Benitoite.Release.Refinement.StandardModelPreciseList.public_tail_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.nonempty_tail_typed_of' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.publicTail_scoped' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.PublicNames.composed_all' does not depend on any axioms
'Benitoite.Release.Refinement.PublicNames.tail_lookup' depends on axioms: [propext]
'Benitoite.Release.Refinement.PublicNames.tailEntries_lookup' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.program_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
```

機械的な照合（B_WORK との比較）:

```text
main statement files (Typing, MainStatements, MainTheorems, MainEffects, Adequate, Admissible, Logic, BuiltinSchema, BuiltinLogic, CertificateKernel): not in the diff
existing named theorem statements in changed files: 194 unchanged, 0 changed
removed: PublicNames.composed_missing (replaced by composed_all)
added Lean source: no sorry, axiom, unsafe, admit
changed formal files: 6 (181 insertions, 10 deletions)
Rust source/examples diff: empty
git diff --check B_WORK: exit 0
```

公理・信頼条件・主な言明・既存の定理の結論を変えていない。`composed_missing` は「二行が鍵を持たない」という今の表の事実の記録であり、b032 を接続した後は偽になる。置き換えの `composed_all` は、鍵を持たない行が無いことと、`tail` の二行の鍵を両方述べる（情報を減らさない）。過去の単位の記録 `l70/u/required-names.json` と `l70/u/results.md` がこの名前を挙げているが、検査の台本（`scripts/`・`formal/`・`tools/`）はこれを読まない（`git grep required-names` で該当なし）。保管された記録なので書き換えていない。

共通指示10 のコマンドは、Rust の差分が無いので出力0行である。

## 6. テストの作成時の関門

`test-audit` の四つの問いを、その文のまま記す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   実際の合成表の `program.defs "NonEmptyList.tail"` が、`safeTail` と同じ型（非空の列を受け、長さが入力より1小さい列を返す）の精密な本体を返し、その本体が合成表の組込みの表で型付くという契約である（`tail_lookup`・`tailEntries_lookup`・axioms.lean の `example`、`body_typed_of` の `case b032`）。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   b032 を通常側の getter へ戻す、`composed` を `none` へ戻す、`List.tail` の署名から `Some` の欄の長さを外す、依存列の結果の篩を弱める、のどれでも `rfl` か `decide` か本体の型付けが失敗する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   既存の `body_typed_of` は通常側の getter を正しく型付けるだけでも通り、`composed_missing` はむしろ未接続を固定していた。公開の表と精密な本体の接続という別の義務を、`PublicNames` の lookup の定理一つにまとめた。実入口の受理・拒否の例は足さず、R40-L.02b2 に残す。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。検査するのは実際の合成表であり、試験用の表や切り替えを加えていない。

## 7. 計画との差と申し送り

- 型付けの置き場所が計画と違う（第2節）。`L/StandardModelListBodies.lean` を計画外に触った。
- 公開の `NonEmptyList.tail` の引数の型は、名目の record から別名の展開 `List[T]{xs | 0 < L(xs)}`（`nonempty (.tvar 0)`）に変わった。`NonEmptyList.fromList`（b029）・`head`（b031）・`toList`（b030）・`map`（b033）はまだ通常側（record）を指すので、Lean の合成表では `fromList` の結果を `tail` へそのまま渡す形が今は型付かない。これは R40-L.02b1（型の名前 `NonEmptyList` を宣言表の別名にし、b029〜b033・b127・b128 をそろえる）が解く。R40-L.02b1 を取り込む前に本単位だけで実入口の受理を確かめない。
- Rust の側（R40.14）の `NonEmptyList.tail` の本体は、Lean の本体と同じく `List.tail` の結果を分ける形にするか、取りまとめが判断する。Lean の本体は `List.tail` の精密な署名（p267）に依る。
- `StandardSafeSlice.lean` の `%List.slice` による旧 tail の本体は残した（どこからも合成表へ接続されていない）。
- 作業末の検査は補足に従い、既定の `lake build`（B2）と A-L だけとした。`scripts/check.sh` と全比較 `scripts/check-formal.sh` は走らせていない。Rust と標準のソースを変えていないので、Cargo の完全名の確認、`gen_skill`、標準の文書の例は対象外である。
- 作業開始時のディスクの空きは 20 GiB、作業末は 19 GiB で、運用の目安（30 GB）を下回る。片付けは取りまとめの判断に残した。
- git の書き込み操作は行っていない。

## 8. 控えと記録

控えは `<shared>/checkpoints/R40-L.02a-01.patch`〜`R40-L.02a-03.patch`（`git diff B_WORK -- formal`）である。第1版は最初の編集の後、第2版は C1 を通した後、第3版は全ての検査の後で、第2版と第3版は一致する。

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| B1 のログ | 233,498 | `d543d2bbfe69443a6c55378ced0f3f039ab3195594e9b95803ef089c8e85bbd6` |
| B2 のログ | 305,885 | `57ae94afbc4f5ef05c3087ac598a6577877c9a146ab78a578caa5b9208a9301f` |
| A-L の出力 | 3,619 | `c352590b271b3255be5166a19741077fc763013a2332d46499ae5e6008f9a4d3` |
| 控え 第1版 | 19,061 | `44fcf7920003916da715e673ae175d71117e5ad8804f5f439e34a9987534c332` |
| 控え 第2版 | 19,107 | `9d6020926b4fe02c4b7ca3809988282ce5149589cad9d3ff0c2d202ea9884c10` |
| 控え 第3版 | 19,107 | `9d6020926b4fe02c4b7ca3809988282ce5149589cad9d3ff0c2d202ea9884c10` |
