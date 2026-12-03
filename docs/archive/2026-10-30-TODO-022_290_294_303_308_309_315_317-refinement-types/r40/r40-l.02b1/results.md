# R40-L.02b1 の実装の結果

2026-11-19。基準 B_WORK は `e5be75529e66ceebddcd5f28cba40660d9e8578c` である。`<repo>` は指定された作業木、`<shared>` は指定された控え・ロック・記録の保存先、`<main-repo>` は取りまとめのリポジトリを表す。`L/` は `<repo>/formal/Benitoite/Release/Refinement/` である。担当は Claude（Opus 5.5 のサブエージェント）。

## 1. 開始時の状態と判断

開始時の公開の経路は次のとおりだった。公開名は `PublicNames.safeEntries` の最初に当たる行の `composed` の鍵、表に無ければ公開名そのものの鍵で合成表を引く（`Surface/CheckedRangeEntryExamples.lean` の `standardKey` と同じ読み方）。

| 公開名 | 開始時の鍵（本体） | 引数名 | 型 |
|---|---|---|---|
| `NonEmptyList.fromList` | `Internal.NonEmptyList.fromList`（b089） | `xs` | 成功の値は `nonemptyType` |
| `NonEmptyList.toList` | `Internal.NonEmptyList.toList`（b090） | `xs` | `nonemptyType` |
| `NonEmptyList.head` | `Internal.safeHead`（b085。まとめた行が先に当たる） | `xs` | `nonemptyType` |
| `NonEmptyList.tail` | `NonEmptyList.tail`（b032。R40-L.02a） | `value` | `nonemptyType` |
| `NonEmptyList.map` | `%NonEmptyList.map.refined`（b105） | `value`・`f` | `nonemptyType` |

公開名と同じ鍵の b029〜b031 は、通常側の名目の record の本体（record を返す fromList、record の欄を読む toList、欄 `first` の公開の取り出しの head）だった。公開名の表の行は型こそ `nonemptyType` だが、引数名が内部の `xs` であり、`std/NonEmptyList.bnt` の公開の引数名（signatures.md 第2.4節の `values`・`value`）と違う。R40-L.02a の申し送り（「fromList の結果を tail へ渡す形が今は型付かない」）は、公開名と同じ鍵で引くと b029 が record を返し、b032 が `nonemptyType` を受けることによる。

判断:

| 候補 | 判定 | 根拠 |
|---|---|---|
| 型の別名の宣言を `L/StandardOrdinaryCoreProgram.lean` に置く | 置かない | 核の `Program`（`L/Syntax.lean` の `structure Program`）は型の別名の欄を持たない。表層の `Surface.AliasDecl` の表（`aliases`）は検査器から読まれず（`Surface/` で `aliases` を読むのは `CheckTablesBase.lean` の等号だけ）、表層の入力の型は展開済みの核の型で書く（`CheckedRangeEntryExamples` も `checkedLengthType` を直接書く）。宣言を置いても検査の対象にならない。別名の読み方は、公開の依存列が `nonemptyType T` を読むことで表す |
| b029〜b031 を、公開の引数名を保つ精密な本体へ切り替え、公開名の表の4行（`safeHead`・`fromList`・`toList`・`head`）の `composed` を公開名の鍵にする | 採用 | R40-L.02a の b032 と同じ方式。本体は内部の安全な入口（`fromListRow`・`toListRow`・`headRow`）と同じで、型付けは内部の行の判断を使う（`TelBodyTy.param` は引数名を読まない。b105 の `nonempty_public_typed` の前例） |
| 名目の record（構成子と b033・b127・b128）を合成表から消す | 消さない | b127・b128（欄の自動の取り出し）は通常側の map の b033（鍵 `%NonEmptyList.map.ordinary`）が参照し、record の構成子は合成表の構成子の並び（`StandardModelDeclarations.lean` の `declarations` の注釈「既存の構成子の並びを保つ」）と通常側の証明（`data_arity` 等）が読む。三つの鍵が公開の経路に無いことを定理で示した（`record_rows_not_public`）。消すことは本単位の範囲を越える |

## 2. 変更したファイル

| ファイル | 変更 | 計画との関係 |
|---|---|---|
| `L/StandardSafeBodies.lean` | `publicFromListTel`・`publicToListTel`・`publicHeadTel`・`publicNonempty_contracts`（内部の契約と入力・結果・効果が一致、`rfl`）・`publicFromListRow`・`publicToListRow`・`publicHeadRow`・`publicHead_annotation`・`publicToList_annotation`（非公開）・`publicToList_row_typed`・`publicHead_row_typed` を追加 | 計画外（下記） |
| `L/StandardModelSafeBodies.lean` | `publicFromList_annotation`（非公開）・`publicFromList_row_typed` を追加 | 計画外（下記） |
| `L/StandardModelDeclarations.lean` | b029・b030・b031 の元定義を `StandardSafe.publicFromListRow`・`publicToListRow`・`publicHeadRow` の定義へ切り替えた。鍵・名前・行番号・`refined = false` は保つ | 計画の本体の行 |
| `L/StandardModelProgram.lean` | `case b029`〜`b031` を `of_row rfl` で新しい行の型付けへ接続した | 計画の本体の行 |
| `L/StandardModelWellFormed.lean` | `publicNonempty_scoped` を追加し、`case b029`〜`b031` を接続した | 計画の本体の行 |
| `L/PublicNames.lean` | `safeEntries` の4行の `composed` を公開名の鍵へ（`safeHead` と `NonEmptyList.head` は `NonEmptyList.head`、`fromList`・`toList` は同名）。`composed_lookup` の4つの場合を b029〜b031 へ付け替えた。冒頭の文書コメントを更新し、節「NonEmptyList の公開名と別名」に `publicKey`・`nonempty_public_keys`・`record_rows_not_public`・`nonempty_lookup`・`nonempty_public_tels` を追加 | 依頼の補足の16行が挙げるファイル |
| [axioms.lean](axioms.lean) | 実際の lookup の依存列・公開名の表の行の `example` と、公理依存の監査（44名） | A-L |
| 本書 | 記録 | |

計画外のファイルは `L/StandardSafeBodies.lean` と `L/StandardModelSafeBodies.lean` の二つである（依頼の補足の「参照先の切り替えに伴う証明の付け替え」に当たる追随）。内部の行の型付けの補助（`head_annotation`・`toList_annotation`・`fromList_body` 等）がこれらのファイルの非公開の定理なので、同じファイルに新しい定理を足した。注釈（`Ty.Annotation`）は引数名に依る（B1 の誤り）ので、内部の行の注釈と同じ手順で公開の依存列について証明し直した。種類（`HasKind`）と本体（`TelBodyTy`）は内部の行の証明をそのまま使った。既存の定義・定理は変えていない。

`L/StandardOrdinaryCoreProgram.lean` は触っていない（第1節）。`Surface/` の規則のファイルと String の行は触っていない。Rust と標準のソースの差分は無い（`git diff --name-only B_WORK -- crates` は 0 行）。

## 3. 完了条件

| 条件 | 状態 | 根拠 |
|---|---|---|
| (1) 参照先の切り替え（本体の行 b029〜b031 と公開名の対応） | 済み | b029〜b031 の元定義、`safeEntries` の4行の `composed`。B2・B3 終了0 |
| (2) 実際の表の確認 | 済み | `PublicNames.nonempty_lookup`（三つの公開名の lookup が新しい行の定義、`rfl`）、`nonempty_public_tels`（五つの公開名の本体の依存列・引数名・`nonemptyType` を読む位置、`rfl`）、`nonempty_public_keys`（五つの公開名の鍵が b029〜b032・b105、`decide`）、`record_rows_not_public`（b033・b127・b128 の鍵はどの行の鍵でも公開名でもない、`decide`）、axioms.lean の三つの `example`。B2・B3・A-L で検査 |
| (3) 応答・全本体の証明への接続、既定 build | 済み | `StandardModel.body_typed_of` と `body_scoped` の `case b029`〜`b031`。B3 `Build completed successfully (2550 jobs).` |
| 既存の定理を `composed` の変更後も成り立つ形に保つ（弱めない） | 済み | `composed_lookup` は言明を変えず、場合の付け替えだけ。`safeEntries_origins`・`safeEntries_public_names`・`unified_same_tel`・`collision_refined`・`composed_all`・`tail_lookup`・`tailEntries_lookup` は言明・証明を変えずに通る |
| (4) 実入口の局所確認 | 未実施。本単位の対象外 | R40-L.02b2 に残す |

### 検査のコマンドと出力

lake は全て `env LAKE_LOCK_DIR=<shared>/locks <main-repo>/private/tools/lean/lake-locked.sh claude …` で、`formal/` から走らせた。build は `/usr/bin/time -l` で包んだ。

| 記号 | コマンド（lake の引数） | 最終の出力 |
|---|---|---|
| B1 | `build` | `error: build failed`、`[lake-locked] wait=1371s run=10s rc=1` |
| C1 | `env lean -M 12288 -o .lake/build/lib/lean/Benitoite/Release/Refinement/StandardSafeBodies.olean Benitoite/Release/Refinement/StandardSafeBodies.lean` | `[lake-locked] wait=26s run=9s rc=0` |
| B2 | `build Benitoite.Release.Refinement.PublicNames Benitoite.Release.Refinement.StandardModelProgram Benitoite.Release.Refinement.StandardModelWellFormed` | `Build completed successfully (819 jobs).`、`[lake-locked] wait=677s run=477s rc=0` |
| B3 | `build`（作業末の既定の build） | `Build completed successfully (2550 jobs).`、`[lake-locked] wait=160s run=537s rc=0` |
| A-L1 | `env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.02b1/axioms.lean` | `axioms.lean:31:67: error: Tactic \`decide\` failed`、`rc=1` |
| A-L2 | 同上（例を直した後） | `[lake-locked] wait=588s run=5s rc=0` |

B1 は依頼の補足の「最初の全体の build」であり、ロック待ちの間に編集を進めたので、編集の途中の状態（第1版の控え）から始まった。誤りは `StandardSafeBodies.lean` の二件（1249行・1261行の `Application type mismatch`）で、内部の行の注釈 `ann` を公開の行へ渡したことによる。注釈の整形式は引数名に依るので、公開の依存列について注釈を証明し直した（`publicHead_annotation`・`publicToList_annotation`・`publicFromList_annotation`）。種類の `kinds` はそのまま通った。A-L1 の誤りは、axioms.lean の例で公開名を `String.startsWith` で絞ったため `decide` が評価できなかったことによる。公開名の一覧への所属で絞る形に直した（例の期待は変えていない）。検査器・言明・前提は変えていない。

## 4. build の計測

| 項目 | B1 | B2 | B3（最終） |
|---|---:|---:|---:|
| lake の終了 | 1 | 0 | 0 |
| time の外側の所要（秒） | 1,381.18 | 1,154.18 | 697.78 |
| ロック待ち（秒） | 1,371 | 677 | 160 |
| ロック内の所要（秒） | 10 | 477 | 537 |
| 最大常駐量（バイト） | 1,986,953,216 | 4,118,331,392 | 7,199,145,984 |

最大常駐量は `/usr/bin/time -l` の `maximum resident set size` である。B3 の後に Lean のソースを変えていない（A-L2 の後に axioms.lean も変えていない）。

## 5. 公理・言明・弱化の監査

A-L2 の44名の結果（全文は axioms.lean の対象の順）:

```text
30 depends on axioms: subset of [propext, Classical.choice, Quot.sound]
14 does not depend on any axioms
names: 44/44; disallowed axioms: none; errors: none
```

新しい定義と定理:

```text
publicFromListTel, publicToListTel, publicHeadTel, publicNonempty_contracts,
publicFromListRow, publicToListRow, publicHeadRow                 - does not depend on any axioms
publicToList_row_typed, publicHead_row_typed,
Composed.publicFromList_row_typed, StandardModel.publicNonempty_scoped - [propext, Classical.choice, Quot.sound]
PublicNames.publicKey, nonempty_public_keys, record_rows_not_public - does not depend on any axioms
PublicNames.nonempty_lookup, nonempty_public_tels                   - [propext]
```

機械的な照合（B_WORK との比較）:

```text
main statement files (Typing, MainStatements, MainTheorems, MainEffects, Adequate, Admissible, Logic, BuiltinSchema, BuiltinLogic, CertificateKernel): not in the diff
existing named theorem statements in changed files: 215 unchanged, 0 changed, 0 removed
added theorems: 12 (nonempty_public_keys, record_rows_not_public, nonempty_lookup, nonempty_public_tels,
  publicFromList_annotation, publicFromList_row_typed, publicNonempty_scoped, publicNonempty_contracts,
  publicHead_annotation, publicToList_annotation, publicToList_row_typed, publicHead_row_typed)
added Lean source: no sorry, axiom, unsafe, admit
changed formal files: 6 (208 insertions, 19 deletions)
Rust source/examples diff: empty
git diff --check B_WORK: exit 0
```

公理・信頼条件・主な言明・既存の定理の結論を変えていない。共通の指示3 の形には当たらない: 篩・検査・義務を外していない（新しい行の型付けは内部の行と同じ型付けの判断を通り、注釈は改めて証明した）。受理の範囲の変化は第7節に書く。

共通の指示10 のコマンドは、Rust の差分が無いので出力0行である。

## 6. テストの作成時の関門

`test-audit` の四つの問いを、その文のまま記す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   実際の合成表で、NonEmptyList の五つの公開名が、公開の引数名（`values`・`value`）を保ち篩付きの List の別名の展開（`nonemptyType`）を読む精密な本体へ写り、名目の record を読む三つの本体（b033・b127・b128）が公開名から引かれないという契約である（`nonempty_public_keys`・`record_rows_not_public`・`nonempty_lookup`・`nonempty_public_tels`、axioms.lean の `example`、`body_typed_of`・`body_scoped` の `case b029`〜`b031`）。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   b029〜b031 を通常側の record の本体へ戻す、公開名の表の `composed` を内部の鍵（`xs` の行）へ戻す、公開の依存列の引数名や型を `nonemptyType` 以外へ変える、公開名の表の鍵を b033・b127・b128 へ向ける、のどれでも `rfl` か `decide` か本体の型付けが失敗する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   既存の `composed_lookup` は鍵の lookup の成功だけを述べ、引数名と型を述べない。`body_typed_of` は record の本体を正しく型付けるだけでも通る。公開の経路の鍵・引数名・型を、`PublicNames` の節一つにまとめた。実入口の受理・拒否の例は足さず、R40-L.02b2 に残す。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。検査するのは実際の合成表と公開名の表であり、試験用の表や切り替えを加えていない。`publicKey` は `CheckedRangeEntryExamples.standardKey` と同じ読み方を定理に名指すための定義である。

## 7. 計画との差と申し送り

- 型付けの置き場所が計画と違う（第2節）。`L/StandardSafeBodies.lean` と `L/StandardModelSafeBodies.lean` を計画外に触った。`L/StandardOrdinaryCoreProgram.lean` に別名の宣言は置かなかった（第1節）。
- 受理の範囲の変化（P1）: 公開名 `fromList`・`toList`・`head` を引く経路の引数名が、内部の `xs` から公開の `values`・`value` に変わった。`std/NonEmptyList.bnt` の公開の引数名と一致する向きである。公開名と同じ鍵で b029 を引くと、record ではなく `Result[nonemptyType T, EmptyListError]` を返すので、`fromList` の `Ok` の値を `head`・`tail`・`toList` へ渡す形は、Lean の合成表の上で型が合う。Lean の受理が狭まるのは、引数名 `xs` で呼ぶ形と、b029〜b031 の record の値を公開名で受け渡す形である。処理系の公開の引数名は `values`・`value` であり、record から別名への移行は R40.14 が R40-L.02b2 の後に行う。
- 名目の record の構成子 `Benitoite.NonEmptyList.NonEmptyList` は合成表の構成子の表に残る。b033・b127・b128 も内部の鍵で残る（第1節）。表層の入力が構成子の名前を直接書けば Lean は record を作れるが、これは Lean の受理が処理系より広い向き（P1 に反しない）である。R40.14 で処理系から record が消えた後に合成表から消すかは、取りまとめの判断に残す。
- 内部の安全な入口の行 b085（`Internal.safeHead`）・b089〜b091 は合成表に残り、公開名の表からは引かれなくなった。`InternalContracts.all` の19行と `unified_same_tel` は変えていない。
- R40-L.02b2 の実入口の局所確認は、公開名を `publicKey` と同じ読み方で引き、引数名 `values`・`value` で呼ぶ形にする。R40.14 の (a)〜(f) の入力の写しは R40-L.02b2 で書く。
- 作業末の検査は補足に従い、既定の `lake build`（B3）と A-L だけとした。`scripts/check.sh` と全比較 `scripts/check-formal.sh` は走らせていない。Rust と標準のソースを変えていないので、Cargo の完全名の確認、`gen_skill`、標準の文書の例は対象外である。
- 作業開始時と作業末のディスクの空きは 49〜65 GiB で、運用の目安（30 GB）を上回る。
- git の書き込み操作は行っていない。

## 8. 控えと記録

控えは `<shared>/checkpoints/R40-L.02b1-01.patch`〜`R40-L.02b1-04.patch`（`git diff B_WORK -- formal`）である。第1版は最初の編集の後、第2版は C1 を通した後、第3版は B3 の前、第4版は全ての検査の後で、第2版〜第4版は一致する。

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| B1 のログ | 178,260 | `4557844df2fefa20c458a3151e680aa8a5bf3a4b5c6ab8b9349db82140a13fa6` |
| B2 のログ | 183,213 | `5e2ef0655423736aacd8be455645d66b16b1e1084cca263722879e0dc2e90de2` |
| B3 のログ | 306,720 | `5ec97205daf5e7cd2fd381aab92fe7f7183ab0de53eddd8321441c7a6e027995` |
| A-L2 の出力 | 4,608 | `62e5c4cda67378c2b24efa4e1c8246456d5ae5e952dd73e15020529e278c1eac` |
| 控え 第1版 | 20,466 | `30d2f75fed4ee821c203e8974e3df89a0d3130720abdd53d8fcd47cd48981b9b` |
| 控え 第2版〜第4版 | 27,423 | `56e192f955f83c0555af04994b618fce443be1aecbccc253d831bb368b7d5ca9` |
