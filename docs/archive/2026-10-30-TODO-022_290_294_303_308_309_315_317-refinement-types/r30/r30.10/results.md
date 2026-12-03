# R30.10 調査結果と停止理由

2026-11-17。実装は未着手であり、完了条件は満たしていない。固定署名の変更が必要と判断したため、units.md 冒頭の止める条件 (1) と detail.md 第5.0節の共通指示2に従って停止した。

## 基準と変更したファイル

- B_WORK: `5026ccbac406ceb6b71834f17a9e375a820adc2d`。
- 作業の開始時に `git log -1 --format='%H %s'` が返した行: `5026ccbac406ceb6b71834f17a9e375a820adc2d R30.09: record the work run`。
- 開始時の `git diff --stat` は出力なし。
- 変更したファイルは本書だけである。`crates/benitoite/src/` の変更、試験の追加・変更、git の書き込み操作は行っていない。
- `private/AGENTS.md` は存在しなかった。読み取りを試みた結果は `cat: private/AGENTS.md: No such file or directory` であった。

## 固定署名で表せない宣言の不整合

[signatures.md 第8.2節](../signatures.md#82-計画の構築srctypescheck_planrsr3010)では、宣言の取得が次の署名で固定されている。

```rust
fn adt(&self, binding: crate::base::BindingId) -> Option<&crate::types::AdtDef>;
```

一方、同節の `build` の誤りは `PlanError` だけであり、その構成子は次の三つである。

```rust
UnboundVariable(crate::types::refine::TermVar),
Size,
ObservesUnobserved,
```

`Size` の定義は「番号が u16・u32 に収まらない」である。宣言の欠落はこの条件に当たらず、自由変数の未束縛でも、`Unobserved` の観測でもない。

具体的には、次の入力を処理する分岐の戻り値を固定署名の意味のままでは表せない。この例は表の不整合を示すものであり、通常のソースでこの状態を再現したという主張ではない。

```text
ty = Ty::refined(
    Ty::Con(TyCon::Adt(BindingId(0)), [], RangeIndex::TOP),
    BinderName("v"),
    Pred::True,
)
decls = TypeckOutput::default() に対する DeclaredTypes の実装
outer_only = false
env = EnvBinding::Locals([])
```

根に篩があるため検査不要の `None` にはできず、内側の ADT を登録するための `decls.adt(BindingId(0))` は `None` になる。`Opaque` にするか空の構成子の列で埋めれば、元の型の構造を失う。panic で止めることも AGENTS.md の「失敗を panic で表さない」に反する。

AGENTS.md の同節は「表を引いて結果がない」場合を明示の内部の誤りにするよう定めている。今回の読者の追随の許可も「読めない形は明示の誤り（PlanError・InternalError）にする」と定める。ただし、`build` の戻り値は `InternalError` を直接返せない。したがって `PlanError` に宣言の欠落を表す構成子（案: `MissingDeclaration(BindingId)`）、または不正な型や宣言を表す内部の誤りの構成子が必要と判断した。これは固定署名の変更なので、本担当では加えていない。

実行時の反例の調査を理由に言語の規則を変える提案ではない。公開された読み口の `Option` の失敗と、固定された戻り値の誤りの種類との対応がないという署名上の問題である。`Size` への読み替えも行っていない。

## 読み取りで確認した対応

- `src/typeck/decls.rs` の `check_data` は、頂上の篩を除いた欄型を `CtorDef.fields` に入れ、異なる宣言型を構成子の束縛を鍵に `record_field_types` に保存している。計画の構築が `CtorDef.fields` だけを読んではならない理由を確認した。
- record は `field_base` を `CtorDef.fields` に保存し、欄の頂上の篩を `record_refinements` にまとめる。Lean の `Surface/Basic.lean` の `fieldBase`・`RecordDecl.conDecl` と対応する。
- Lean の `RefinementCheck.accepts` は外側の篩だけを検査する。`externalCheck`・`externalCheckFields` は、構成子の宣言の `cd.args` を型引数で具体化して欄を辿る。
- `Declared.lean` の `Term.HasData.widen` は `DataObservationLe` を前提とする。その定義は `ObservationType.lean` にあり、`observationTypes` を経た型引数を `TypeArgsLe` で比較する。`Ty.observationType` は `.tvar` をそのまま残し、`.tapp` は頭の番号を残す。`Le.lean` の `TypeArgsLe` は共変で順向きの `Ty.LeQ`、反変で逆向きの `Ty.LeQ`、不変で正規形の等号を要求する。`Ty.LeQ` に型変数を具体型へ置き換える規則はなく、`forget`・`introduce`・`refine` が篩を付け外してもその基の型の頭は変わらない。したがって型変数の引数を sort を持つ具体型へ読み替える経路は、読んだ定義にはない。この確認は定義の読み取りであり、新しい Lean の証明やビルドは行っていない。
- 探り `p09-nested-data.bnt` は `More(T, Nest[List[T]])` を宣言する。この型を具体化ごとに展開せず、宣言の行で有限に保存する必要がある。

## 完了条件と検査

実装停止のため、以下はすべて未実施である。成功を示す `test result: ok. 1 passed` の出力はない。試験をまだ作っていないため、完全名を渡して成功0件となる実行も行っていない。

各行の実行コマンドは `cargo test -p benitoite --lib -- --exact <完全名>` である。

| 完全名 | 結果・出力 |
|---|---|
| `typeck::check_plan_view::tests::data_field_refinement_reaches_plan_from_source` | 未実施・出力なし |
| `typeck::check_plan_view::tests::record_top_field_refinement_follows_lean_condecl` | 未実施・出力なし |
| `types::check_plan::tests::plan_keeps_alias_type_argument_and_field_layers` | 未実施・出力なし |
| `typeck::check_plan_view::tests::environment_shapes_follow_variable_types` | 未実施・出力なし |
| `types::check_plan::tests::recursive_data_plan_is_finite` | 未実施・出力なし |
| `types::check_plan::tests::environment_slots_follow_binders` | 未実施・出力なし |
| `types::check_plan::tests::unbound_variable_is_an_error` | 未実施・出力なし |
| `typeck::check_plan_view::tests::function_type_parameter_is_unobserved` | 未実施・出力なし |
| `types::check_plan::tests::observing_unobserved_is_an_error` | 未実施・出力なし |
| `typeck::check_plan_view::tests::rigid_and_applied_types_are_unobserved` | 未実施・出力なし |
| `types::check_plan::tests::counted_keys_follow_unobserved` | 未実施・出力なし |

| 局所の検査のコマンド | 結果・出力 |
|---|---|
| `cargo test -p benitoite --lib types::check_plan` | 未実施・出力なし |
| `cargo test -p benitoite --lib` | 未実施・件数なし |
| `cargo build -p benitoite --all-targets` | 未実施・出力なし |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 未実施・出力なし |
| `cargo fmt --all -- --check` | 未実施・出力なし |

lib の `runtime::io::http::tests` の6件は依頼文で sandbox の既知の失敗とされているが、本担当は lib 全件を走らせていないため、今回の実行結果には数えない。work は取りまとめが行うという補足に従い未実施である。20分を超えたコマンドはない。

## test-audit の作成時の関門

試験の追加・変更は行っていない。再開時の試験の設計の前提として、四つの問いをそのまま写し、現在の答えを示す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   未作成である。予定の試験は、消去前の型からの層の保持、Lean の宣言展開との一致、宣言の有限性、環境の写す形と変数の対応、`Unobserved` の観測の拒否という、構築関数と型検査の出力の契約を守る。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   未作成である。篩を消した欄型だけを読む、record の頂上の篩を裸の型へ加える、再帰型を具体化ごとに展開する、型パラメータを読める値として扱う、環境の変数の番号を誤る、という誤実装を捕まえる必要がある。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   `check_plan` と `check_plan_view` はまだ存在せず、計画の構築を境界にした既存の試験はない。ソースを通す試験には、型検査で別の表に保存した篩を読み戻すときの危険がある。単に型検査が篩を保存したことを確かめるだけでは、この読み口の取り違えを捕まえられない。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   試験は未作成であり、差し込み口は追加していない。予定では固定された `build` と `DeclaredTypes` を境界とする。後続単位まで `#[cfg(test)]` を付けるという補足に従う。

## 共通指示9の grep

実行したコマンド:

```sh
git diff 5026ccbac406ceb6b71834f17a9e375a820adc2d -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力なし、grep の終了状態は1（該当なし）。ソースの差分自体がないため、試験の外の該当行も0件である。

## 計画からのずれと申し送り

- 固定署名の誤りの種類の不足を理由に、構築と試験の実装へ進まず停止した。再開には宣言の欠落を返す方法について固定署名側の判断が必要である。署名の変更・読み替えは行っていない。
- 依頼文の補足が指定した `KeyView::Counted` の条件は、signatures.md 第8.0節・第8.1節・第8.2節および units.md 手順 (3b) の記載と異なる。補足を優先し、`Unobserved` を含む場合だけとする。`Opaque` は Lean の `Val.toTerm?` と同じく項の slot を `None` にし、大きさを評価不能に保つ必要があるため、`Counted` にしない。実装は未着手であり、この修正もまだコードにはない。
- 読者の追随で触ったファイルはない。`#[cfg(test)]` を付けた項目もまだない。
- 本番のコードと試験の行数の増減はいずれも0行である。削除した試験、候補にして残した試験はない。


# 続き: R30.10 の実装と検査

2026-11-17。前の節は停止時の記録として残す。この節は `MissingDeclaration` の追加後の作業を記録する。時刻は日本時間である。

## 基準と変更したファイル

- B_WORK: `e8c478f031f8a9b9f18b97c7b0a20f7fbd71b61a`。
- 開始時の `git log -1 --oneline`: `e8c478f03 R30: add PlanError::MissingDeclaration to the fixed signatures after the R30.10 stop`。
- 開始時の `git status --short` は出力なし。`private/AGENTS.md` はこの worktree には無かった。
- 作業位置は `<repo>`。git の書き込み操作、ネットワークの利用、依存の取得は行っていない。

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/src/types/check_plan.rs`（新規） | 固定された計画の型、`DeclaredTypes`、環境の型、`build`、誤りの型を置いた。消去前の層と有限の宣言の行を保持し、述語の変数と欄の観測を検査する。指定の6試験を同じファイルの `mod tests` に置いた |
| `crates/benitoite/src/types/mod.rs` | `#[cfg(test)] pub mod check_plan;` を追加した |
| `crates/benitoite/src/typeck/check_plan_view.rs`（新規） | `TypeckOutput` に `DeclaredTypes` を実装した。data は `record_field_types` にある宣言型を読み、record は `CtorDef.fields` を読む。通常のソースを型検査する指定の5試験を置いた |
| `crates/benitoite/src/typeck/mod.rs` | `#[cfg(test)] mod check_plan_view;` を追加した |
| `r30/r30.10/results.md` | 前回の記録を残して、この「続き」を追加した |

読者の追随の許可によって、上の表以外のファイルを変える必要は無かった。型検査の規則、標準の署名、Lean の定義、signatures.md の既存の型の欄・引数・戻り値は変えていない。

## 構築の対応と補足の反映

`build` は型を辿って節点を作り、ADT の束縛ごとに宣言の行を先に登録する。欄の構築は待ち行列で一度だけ行い、具体化は `Data.args` に残す。直接再帰・相互再帰・多相再帰でも、具体化ごとに宣言を展開しない。環境の値を写す形は `EnvLocal.ty` または外部の引数の型から作る。宣言の欄の `Ty::Param` は `Param`、宣言の外の `Ty::Param`・`Ty::Rigid`・`Ty::App` は `Unobserved` になる。

篩の self はその述語だけを束縛し、基の型の中へ入らない。これは `Ty.shift_values` と Lean の `Ty.rawBind` の refined の場合、および既存の `dependent_parameter_index_outside_refinement` の番号の対応と一致する。したがって、計画の各層の self は `Bound(0)` である。同じ局所の変数は同じ `Local`、外部の結果の同じ引数は同じ `Bound` で保持し、一つの `EnvSlot` にまとめる。外部の結果の `Bound(1)` は最後の引数であり、複数引数の最初の引数も逆順の番号から解決する。型の入れ子と宣言の構築の大きな分岐は `#[inline(never)]` の補助へ分けた。既存の型検査の再帰の枠や `TypeckOutput` の欄は増やしていない。

data の欄は Lean の `E_ConCall`・`externalCheckFields` と同じく宣言した欄型を読む。record は `RecordDecl.conDecl` の `fieldBase` と同じく欄の頂上の篩を除いた型を読む。裸の record に `record_refinements` の全体の述語を追加しない。内側の List の要素の篩と、篩付きの別名の外側の層は保持する。`outer_only` の場合は外側の層の下の型と宣言を写す形として保持し、内側の述語を計画の層にしない。

取りまとめの補足を優先し、`KeyView::Counted` は **Unobserved を含み、Opaque を含まない** 鍵・要素にだけ付ける。Opaque が混在する鍵も Full のままである。Opaque の slot を代わりの項で埋めると、Lean の `Val.toTerm?` では項にできず、`keyCode?` を作れない鍵の大きさを評価できてしまうためである。signatures.md 第8.0〜8.2節と units.md の「Unobserved か Opaque」は、この補足と食い違う。文書の元の文章はこの単位では変えず、指定された読み替えをコードに反映した。

### 手順 (3c): TypeArgsLe の確認

Lean の定義を読み、次の順で確認した。新しい Lean の証明や `lake build` は行っていない。

1. `Declared.lean` の `Term.HasData.widen` は `DataObservationLe P d as bs` を前提にする。
2. `ObservationType.lean` の `DataObservationLe` は、引数を `observationTypes` に通してから `TypeArgsLe` で比較する。`Ty.observationType` は `.tvar` をそのまま残し、`.tapp` の頭の番号も残す。
3. `Le.lean` の `TypeArgsLe` は共変では順向きの `Ty.LeQ`、反変では逆向きの `Ty.LeQ`、不変では正規形の等号を要求する。
4. `Ty.LeQ` に型変数を具体型へ置き換える構成子は無い。`forget`・`introduce`・`refine` が篩を付け外しても、基の型の頭は変わらない。`convert` の正規化も型変数を具体型にはしない。

以上の定義には、型変数の引数を sort を持つ具体型へ読み替える経路は無い。`FieldRef.Declared` が要求する `(a.subst ts []).HasSort ref.result` と、処理系の `TermContext::field` の `sort_of_ty(&substituted)?` が、型変数そのものの欄の観測を断る対応を確認した。

### 追加した PlanError の構成子

再開の補足が許可した、型検査後には起きない不整合の側の追加だけである。

| 構成子 | 返す場合 |
|---|---|
| `InvalidType` | ADT の束縛・型引数の個数、構成子のタグの順、組み込みの型番号・型引数の個数が不正である場合、または分類の無い基本型・コレクションの場合 |
| `InvalidParameter(u32)` | 宣言の型パラメータの番号が範囲外、具体化の参照が範囲外、または述語が具体化の無い Param そのものを読む場合 |
| `InvalidField(FieldRef)` | 欄の所有者・構成子・位置・sort と、受け手および宣言の欄型が一致しない場合 |
| `InvalidReference` | 構築中の節点・宣言の番号や、項の走査の作業結果の数が不整合の場合 |

`MissingDeclaration(BindingId)` は取りまとめが固定署名に追加済みの構成子をそのまま実装した。`UnboundVariable`・`ObservesUnobserved`・`Size` の意味は変えていない。不整合を None・Opaque・panic に変えない。

## test-audit の作成時の関門（続き）

四つの問いはスキルの文のままである。今回は計画の構築という新しい境界の契約を検査する。既存の試験の削除・期待の変更・ignore の追加は無い。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   `build` が返す計画の層、宣言の行、環境の形と番号、および不正な観測の明示の誤りという独立した契約を守る。ソースを通す5試験は、型検査が別の表へ残した宣言型を実際に読み戻す境界を守る。実行への接続はこの単位の範囲に含めない。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   data の欄の篩を落とす、record の頂上の篩を裸の型へ戻す、型引数を具体化ごとに展開して再帰を止められなくする、環境の変数を Scalar で代用する、外側の篩の self を基の型の文脈へ数える、Unobserved の欄を読めるものとする、Opaque の鍵を Counted にする、といった誤実装を捕まえる。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   既存の型検査の試験は、宣言型の保存までを確かめており、新しい `DeclaredTypes` と `build` の取り違えを捕まえない。計画の試験は `build` の戻り値を主な境界に置いた。ソースを通す試験には宣言の読み口固有の危険があるため、型検査の実物を接続した。再帰の三形、変数の未束縛、Rigid・App、鍵の分類はそれぞれ同じ試験内の表にした。Lean の定義名を各行のコメントに置き、受理の行とともに拒否または分類を誤らない対照の行を置いた。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。固定された `build`・`DeclaredTypes`・`EnvBinding` と既存の `test_support::check_files` を使った。ADT の表をテストダブルで置き換えていない。手作りの述語は、表層が断る Unobserved の欄の観測や、不正な FieldRef を `build` が明示の誤りにすることを確かめる行に使った。後続の呼び出し元が入るまで `#[cfg(test)]` に置くことは、今回の依頼の明示の指定による。

再帰の試験は大きな値や深い型を用意する試験ではなく、再帰する宣言を参照で保持する契約の試験である。新しい試験は完全名を指定した各実行で0.2秒以内に終わり、10秒を超える試験・gc-stress で大きさを下げる必要がある試験は追加していない。gc-stress の構成はこの単位では未実施である。既存の試験の削除・見直しは依頼の範囲に含めておらず、削除候補も挙げていない。

## 完了条件の入力の行

| 試験の末尾の名前 | 行と確かめる内容 |
|---|---|
| `data_field_refinement_reaches_plan_from_source` | ソースの Box の宣言した欄の篩を全入れ子の計画へ残す／外側だけの計画では欄の篩を入れない |
| `record_top_field_refinement_follows_lean_condecl` | 裸の Span の start・stop の頂上の篩と全体の篩を戻さない／items の内側の篩を残す／ValidSpan の外側の層を残す／outer_only は1層／頂上の篩しか無い裸の Flat は None |
| `plan_keeps_alias_type_argument_and_field_layers` | Pos の別名を経た List の要素の層／data の欄の List[Pos] の層／外側だけなら None／篩の無い同形は None |
| `environment_shapes_follow_variable_types` | Locals の List[Shape]／ExternalParams の List[Box] がそれぞれ宣言の行を参照する／変数の欠落は誤り |
| `recursive_data_plan_is_finite` | 直接再帰 Tree は1宣言／相互再帰 Left・Right は2宣言／多相再帰 Nest[T] は1宣言／欠落した ADT は MissingDeclaration |
| `environment_slots_follow_binders` | Local の n は Hidden(0)／内外の2層でも1 slot／外部の n は ExternalArgument(0)／複数引数の逆順の Bound を解決／Locals に Bound が残れば誤り |
| `unbound_variable_is_an_error` | 無い Local／範囲外の Bound／残った ArgSlot は全て UnboundVariable |
| `function_type_parameter_is_unobserved` | 通常の多相関数の List[T] は List(Unobserved)／Box[T] は Data.args に Unobserved、宣言の欄は Param(0)／表層で型パラメータの欄を整数として読むと E0469 |
| `observing_unobserved_is_an_error` | Field で Unobserved そのものを読むと誤り／List(Unobserved) の長さは可／根の Unobserved そのものの観測は誤り／sort 無しで self を読まない層は可／不正な欄の位置・sort は InvalidField |
| `rigid_and_applied_types_are_unobserved` | 操作の節の List[Rigid]／関数の List[App] の要素は Unobserved／同じ目標型でも環境の欠落は誤り |
| `counted_keys_follow_unobserved` | Set[Param]・Map[Param, Integer]・Set[Box[Param]] は Counted／Set[Integer]・Set[Opaque]・Set[Box[Opaque]]・Set[Pair[Param, Opaque]]・Map[Integer, Param] は Full／大きさの述語でも未束縛は誤り |

## 初回の失敗と修正

- 最初の `cargo test -p benitoite --lib types::check_plan` は、使わない試験用の `positive` に対する警告でコンパイルが失敗した。使わない補助を削除した。その後の同じ試験群は6件成功した。
- 完全名の初回の実行は9件成功、`function_type_parameter_is_unobserved` と `rigid_and_applied_types_are_unobserved` の2件失敗だった。試験ソースの `List.head[...](...)` に E0201・E0212・E0105 が出て、計画の構築に届いていなかった。既存の構文に合わせ、`bind _: Option[目標型] <- List.head(xs: [])` という型注釈からの推論へ直した。期待する計画と拒否の行は変えていない。
- clippy の初回は、網羅性のない match、入れ子の if、不要な寿命の指定を指摘した。allow を足さずに直した。次の実行で残った試験内の2つの match も明示の構成子に直した。
- Opaque と Unobserved が混在する鍵の行を追加したときは、準備の `opaque` の値を二度使った E0382 が出た。準備の値の clone を追加して直した。

## 計画からのずれと申し送り

- `Refinement.check` のソースからの呼び出しは R30.23 で追加する機能であり、この時点では存在しない。前の単位まででコンパイルできるという units.md 冒頭の条件に従い、多相関数・操作の節の試験では実在する `List.head` の結果を `Option[目標型]` と注釈し、通常の型検査で得た `TypeckOutput.type_args` の目標型から構築した。仮の組み込みや試験用の署名は足していない。R30.23 では実際の `Refinement.check` の読み口と実行への接続を確認する。
- `types::check_plan` のモジュール全体（計画の型・`build`・`DeclaredTypes`・環境と誤りの型、および非公開の補助）は `types/mod.rs` の `#[cfg(test)]` で、`check_plan_view` のモジュール全体（`TypeckOutput` への実装）は `typeck/mod.rs` の `#[cfg(test)]` で囲んだ。計画の型を実行で使い始める R30.10a で前者を外し、宣言の読み口を本番で使い始める R30.23（遅くとも R30.26）で後者を外す。`#[allow(dead_code)]` は追加していない。
- 宣言の欄の `Param` は具体化せずに残している。R30.10a の値の観測では、`Data.args` の文脈で Param を解決する。Map・Set の欄の鍵が Param を含む場合も、解決後の Unobserved・Opaque を見て、Opaque の slot を代わりの鍵で埋めないことを確認する必要がある。
- `Counted` と処理系の Key の等しさ、Lean の `keyCode?` との照合は R30.10a の先頭の条件である。この単位では未実施であり、実行への接続も行っていない。
- 作業末の `scripts/check.sh --level work`、`release_stack`、stack_probe、および受け入れは取りまとめが行うという補足に従い、本担当では未実施である。


## 完了条件の完全名ごとの最終の実行

以下のコマンドはすべて `<repo>` で実行した。生の出力を保持するため `rtk proxy` を介した。表記はその先で実行した cargo のコマンドである。最終の局所検査は、build・clippy・fmt、次の11コマンド、lib 全件、`types::check_plan` の順で実行した。

```sh
cargo test -p benitoite --lib -- --exact typeck::check_plan_view::tests::data_field_refinement_reaches_plan_from_source
```

```text
test typeck::check_plan_view::tests::data_field_refinement_reaches_plan_from_source ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2037 filtered out; finished in 0.07s
```

```sh
cargo test -p benitoite --lib -- --exact typeck::check_plan_view::tests::record_top_field_refinement_follows_lean_condecl
```

```text
test typeck::check_plan_view::tests::record_top_field_refinement_follows_lean_condecl ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2037 filtered out; finished in 0.06s
```

```sh
cargo test -p benitoite --lib -- --exact types::check_plan::tests::plan_keeps_alias_type_argument_and_field_layers
```

```text
test types::check_plan::tests::plan_keeps_alias_type_argument_and_field_layers ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2037 filtered out; finished in 0.07s
```

```sh
cargo test -p benitoite --lib -- --exact typeck::check_plan_view::tests::environment_shapes_follow_variable_types
```

```text
test typeck::check_plan_view::tests::environment_shapes_follow_variable_types ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2037 filtered out; finished in 0.07s
```

```sh
cargo test -p benitoite --lib -- --exact types::check_plan::tests::recursive_data_plan_is_finite
```

```text
test types::check_plan::tests::recursive_data_plan_is_finite ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2037 filtered out; finished in 0.19s
```

```sh
cargo test -p benitoite --lib -- --exact types::check_plan::tests::environment_slots_follow_binders
```

```text
test types::check_plan::tests::environment_slots_follow_binders ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2037 filtered out; finished in 0.00s
```

```sh
cargo test -p benitoite --lib -- --exact types::check_plan::tests::unbound_variable_is_an_error
```

```text
test types::check_plan::tests::unbound_variable_is_an_error ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2037 filtered out; finished in 0.00s
```

```sh
cargo test -p benitoite --lib -- --exact typeck::check_plan_view::tests::function_type_parameter_is_unobserved
```

```text
test typeck::check_plan_view::tests::function_type_parameter_is_unobserved ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2037 filtered out; finished in 0.13s
```

```sh
cargo test -p benitoite --lib -- --exact types::check_plan::tests::observing_unobserved_is_an_error
```

```text
test types::check_plan::tests::observing_unobserved_is_an_error ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2037 filtered out; finished in 0.06s
```

```sh
cargo test -p benitoite --lib -- --exact typeck::check_plan_view::tests::rigid_and_applied_types_are_unobserved
```

```text
test typeck::check_plan_view::tests::rigid_and_applied_types_are_unobserved ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2037 filtered out; finished in 0.13s
```

```sh
cargo test -p benitoite --lib -- --exact types::check_plan::tests::counted_keys_follow_unobserved
```

```text
test types::check_plan::tests::counted_keys_follow_unobserved ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2037 filtered out; finished in 0.06s
```

11件すべて終了状態0、成功1件である。フィルタに一致せず成功0件だったものは無い。

## 局所の検査の最終の結果

| コマンド | 終了状態・出力の行 | 実行全体の時間 |
|---|---|---|
| `cargo build -p benitoite --all-targets` | 終了0。<br>`Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s` | 0.14秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0。<br>`Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.45s` | 4.54秒 |
| `cargo fmt --all -- --check` | 終了0。<br>`出力なし` | 3.43秒 |
| `cargo test -p benitoite --lib` | sandbox の既知の失敗、終了101。<br>`Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s`<br>`test result: FAILED. 1999 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 93.99s` | 94.09秒 |
| `cargo test -p benitoite --lib types::check_plan` | 終了0。<br>`Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s`<br>`test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 2032 filtered out; finished in 0.21s` | 0.32秒 |

lib は計2038件のうち1999件成功、33件 ignored、6件失敗である。失敗の6件は次のとおりであり、すべてソケットの操作が許可されない sandbox の既知の失敗である。これを除く失敗は0件だった。成功したこととしては記録しない。失敗箇所の出力は、前の4件が `Failure { kind: 7, reason: "Operation not permitted (os error 1)" }`、後の2件が `Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }` だった。取りまとめ側の制約の無い環境での確認が必要である。

```text
    runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
    runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
    runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
    runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
    runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
    runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

lib 全件には既存の `pipeline::tests::stages_fit_the_measured_stack_*` も含まれる。既定で実行した5件は成功し、既存の long の5件は ignored だった。以下にその10行を写す。これは別に release_stack や stack_probe を実行したという記録ではない。

```text
test pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences ... ignored, long: wide expressions require repeated type and liveness traversal
test pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks ... ignored, long: nested Lazy types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_records ... ignored, long: nested record types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_through_nested_lists ... ignored, long: nested list types and pattern coverage are expensive
test pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns ... ignored, long: nested pattern coverage is expensive
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
```

20分を超えたコマンドは無い。ネットワークの勧告の再照合、形式化のビルド、実行時への接続の試験はこの単位では未実施である。

## 共通指示9の最終の grep と新規ファイルの補足

指定どおり実行したコマンド:

```sh
git diff e8c478f031f8a9b9f18b97c7b0a20f7fbd71b61a -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

標準出力なし、grep の終了状態1（該当なし）。ただし、git の書き込み操作をしていないため、新しい2ファイルは未追跡であり、この git diff だけには含まれない。各新規ファイルも次の形の読み取り専用の diff で調べた。

```sh
git diff --no-index -- /dev/null crates/benitoite/src/types/check_plan.rs
git diff --no-index -- /dev/null crates/benitoite/src/typeck/check_plan_view.rs
```

同じ正規表現に該当した追加行をすべて以下に写す。`types/check_plan.rs` は30行、`typeck/check_plan_view.rs` は17行であり、47行とも各ファイルの `#[cfg(test)] mod tests` の中である。試験の外の該当行は0行、数値の as の変換も0行である。

```diff
crates/benitoite/src/types/check_plan.rs
+            .unwrap()
+            .unwrap();
+        let p = plan(&scheme.params[0], &out, false, &env).unwrap().unwrap();
+        let CheckNode::List(element) = p.node(p.root).unwrap() else {
+        let CheckNode::Refined { inner, layer } = p.node(*element).unwrap() else {
+        assert_eq!(p.node(*inner).unwrap(), &CheckNode::Scalar(Sort::Integer));
+            .unwrap()
+            .unwrap();
+        let CheckNode::List(element) = p.node(field).unwrap() else {
+            p.node(*element).unwrap(),
+        assert_eq!(plan(&scheme.params[0], &out, true, &env).unwrap(), None);
+        assert_eq!(plan(&scheme.params[1], &out, false, &env).unwrap(), None);
+            .unwrap()
+            .unwrap();
+            .unwrap()
+            .unwrap();
+            p.node(p.env[0].shape).unwrap(),
+            .unwrap()
+            .unwrap();
+        .unwrap()
+        .unwrap();
+            p.node(p.env[0].shape).unwrap(),
+                .unwrap()
+        .unwrap()
+        .unwrap();
+            p.node(p.root).unwrap(),
+                .unwrap()
+                .unwrap();
+            let CheckNode::Refined { inner, .. } = p.node(p.root).unwrap() else {
+            let keys = match p.node(*inner).unwrap() {
crates/benitoite/src/typeck/check_plan_view.rs
+        &p.nodes[usize::try_from(id.0).unwrap()]
+        check_plan::build(ty, out, outer, "expected".into(), env).unwrap()
+            .unwrap()
+        assert_eq!(p.decls[usize::try_from(decl.0).unwrap()].adt, binding);
+        let adt = out.adts.get(binding).unwrap();
+        let p = build(&ty, &out, false, &EnvBinding::Locals(&[])).unwrap();
+            .unwrap();
+        let p = build(&scheme.params[0], &out, false, &env).unwrap();
+        let p = build(&scheme.params[1], &out, false, &env).unwrap();
+        let p = build(&scheme.params[1], &out, true, &env).unwrap();
+        .unwrap();
+        .unwrap();
+        let p = build(goal(&out), &out, true, &EnvBinding::Locals(&locals)).unwrap();
+            .unwrap();
+            .unwrap();
+                p.decls[usize::try_from(decl.0).unwrap()].ctors[0].fields[0]
+            let p = build(goal(&out), &out, true, &EnvBinding::Locals(&locals)).unwrap();
```

本番のコードと試験の行数の増減（モジュールの属性・宣言の6行を本番の側へ数え、空行とコメントも含む）は、本番 +841行・-0行、試験 +758行・-0行である。後続への接続までモジュールを cfg(test) に置くという依頼の指定に従い、本番の側の定義も現時点では通常のビルドに含まれない。`#[allow(dead_code)]`、unsafe、todo! の追加は無い。

## 取りまとめの確かめ・work・stack_probe

取りまとめ（Claude）が差分を読んだ。計画の型と宣言の読み口はどちらも `#[cfg(test)]` のモジュールで置いてあり、最適化したビルドの本番のコードは R30.09 と同じである。`KeyView::Counted` は `Unobserved` を含み `Opaque` を含まない鍵だけに付く（処置の確認の新1）。sandbox の外で次を走らせた（基準 `5026ccbac406ceb6b71834f17a9e375a820adc2d`）。

| 検査 | 結果 |
|---|---|
| work（自動の選択。統合テストの全て） | 終了 0、外側 569 秒 |
| 最適化したビルドでの深い再帰のテスト（`--only release_stack`） | 終了 0、10 件成功、外側 143 秒 |

stack_probe の 13 形は、`list-type` が R30.07 の後の 1,523,712 から 1,540,096 バイト（一段あたり 1,510 から 1,543 バイト）に増えたほかは R30.07 の後と同じだった。三回測って同じ値だった。この単位は本番のコードを変えていないので、増えは stack_probe を測らなかった R30.08・.09 のどちらかで入ったものである。R30.07 の `refinement-decomposition` の増え（一段あたり 33 バイト）と同じ程度であり、群 A のレビューと段の最後（R30.31）の測り直しで、R10b の最後の値からの差としてまとめて見る。
