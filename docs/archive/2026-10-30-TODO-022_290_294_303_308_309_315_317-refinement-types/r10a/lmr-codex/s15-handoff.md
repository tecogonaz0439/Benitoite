# 段15の証拠とRustへの申し送り

基準は `edda68cc5` である。この票は段15の成果であり、段16の本レビューと段17の受け入れを済ませた票ではない。R10a-Gの5単位の開始条件は段17の受け入れのままである。Rustの本体、IR、VM、交換器は変更していない。以下のLeanの完全名は `Benitoite.Release.Refinement` を根とし、省略せず[完全名の目録](s15-new-theorems.json)にも保存した。ファイルの位置は[位置の目録](s15-locations.json)で固定する。

## 受理・拒否と供給源

| 計画の区別 | 実在する証拠とその意味 |
|---|---|
| 同じ辞書・メソッドの二範囲 | `Benitoite.Release.Refinement.MethodRangeExamples.store_load_two_ranges`。同じ辞書変数とloadにTopとSecretsを渡す。両方のRangesFitと核の呼出しの導出を構成し、引数・結果型と本体のラムダの型注釈が異なる。`method_instTel/body_instR/body_typed` が同じ生の署名と本体の具体化を示す。`method_step` は同じ実装表から本体を引く実Stepの形である |
| 操作の引数・結果・入れ子とresume | `Benitoite.Release.Refinement.OperationRangeExamples.source_fetch_resume_same_range`。Listの中のRを引数と結果に保ち、具体化した節文脈で同じRの引数をresumeへ返す。`Surface.MethodOperationRangeExamples.OperationForms.resume_range_checked` はSecretsの値の成功と、同じpath種類のTopの値を返す拒否を計算する |
| 外Rと内S、二重の節 | `OperationRangeExamples.nested_code_keeps_two_binders` は外の具体化が二つの節の変数0と1を飛ばす等式。`Surface.CheckOperationRangeExamples.nested_open_checked/nested_closed_checked/nested_typed` と新しい `Surface.MethodOperationRangeExamples.Nested.nested_lists_checked` は外hostと内pathの二重の節を実際に受理する。`Nested.wrong_resume_rejected` は同じ入力のresumeの引数だけを外hostへ変えた拒否 |
| 値化・直接呼出し・部分適用・パイプ | `Surface.MethodOperationRangeExamples.method_forms_typed` は4入力、`OperationForms.operation_forms_typed` は操作の値化・部分適用・パイプの3入力について、実際のcheckerの成功と同じ入力の有限なHasTypeQをそろえる。`method_forms_desugar/OperationForms.operation_forms_desugar` は同じ非空の範囲列を脱糖後のmeth/opに保つ。値は一つの具体化を持ち、範囲多相の値を加えていない |
| 個数・種類の拒否 | `Surface.MethodOperationRangeExamples.wrong_range_count_rejected/wrong_range_kind_rejected` は有限なRangeArgumentsの証拠が作れないことと実際の頭のcheckerの失敗。`OperationRangeExamples.wrong_ranges_not_fit` は核のRangesFitの拒否。操作の頭の両拒否は既存の `Surface.CheckOperationRangeExamples.wrong_ranges_rejected` も維持する |
| 実装の頭と実装の不一致 | `Surface.MethodOperationRangeExamples.implementation_head_not_scoped/implementation_head_rejected` は自由なRを含む頭の形成の不成立と深さ0の独立した表層形成判定の失敗。`implementation_body_mismatch_rejected` は宣言のRで型付かない本体の拒否。実装が別に宣言する範囲パラメータの名前・個数・種類・順はこの入力にないので、LeanがソースのE0711を証明したとは扱わない |
| 同じ非空Pでの全前提と主定理 | 段12bの証人 `Benitoite.Release.Refinement.RangeProgramExamples.program` を再利用する。`nonempty_ranges/wellFormed/wellTyped/effectsOk/core/start/initial/method_step/guarantees` が同じP/B/paths/closureに対して全前提、実Step、保存、進行を構成する。単位型のこの最小証人だけで上の二範囲や入れ子の例を代用しない。逆に、新しい局所のStoreのStepだけを全前提付きの主定理の適用と数えない。共通監査はこの13対象を全て維持する |
| 外部署名の拒否 | 変更前の証拠は[段Oの記録](../lmr-claude/results.md)と同ディレクトリの `external-range-before-signature.lean`・`external-range-before-model.lean`・`external-range-before-axioms.txt` にある。現在は `Benitoite.Release.Refinement.ExternalRangeWitness.witness_call_rejected` がsignatureRangesを供給できないことを証明する。`fully_typed_counterexample_of_admissible` は現在は許容の証拠を前提にする条件付きの言明であり、新しい署名の下の無条件の反例とはしない |

## R10a-Gへの5行の契約

| 単位 | Leanの契約と証拠 | 現在のRustで確認した位置、残る作業 |
|---|---|---|
| R10a.15m | `MethSig.rkinds/OpDecl.rkinds` と、メソッド・操作の非空の受理。Q1〜Q3の上表 | `crates/benitoite/src/resolve/walk.rs` の `TypeParamKind::Range` はallow_rangeがfalseならE0345。`resolve/tests.rs:range_parameter_is_rejected_on_data` のmethod行は今は拒否。メソッドと操作を受理するよう所有者を拡張し、data/record/implement/traitの頭・外部・ラムダ等には広げない。E0473は再導入しない。変更時にtest-auditの作成時の関門を通す |
| R10a.21m | `Benitoite.Release.Refinement.ImplDecl.WellTyped.method_body_ranges/method_body_instR`、`MethSig.Scoped/ImplDecl.Scoped`。実装本体は全適格具体化、実装の頭・辞書・上位辞書は深さ0。上表の形成拒否 | `typeck/traits/impls.rs` のsame_paramsとvalidは型・効果パラメータ、引数・結果、効果の包含を検査するが、メソッド自身の範囲パラメータの独立した照合はまだない。ソースの個数・種類・順と位置による名前の対応、E0711はこの単位で追加する |
| R10a.27m | `HasTypeCQ.C_MethR/HasTypeVQ.V_OpR`、空列の旧規則、`Surface.MethodRangeCheck.sound`、開いた頭の全具体化。上表の値化・部分適用・パイプとU-2 | 呼出しごとの新しい範囲変数と実引数列の決定、期待型や後続制約がなければTopを選ぶ。`typeck/traits/solve.rs:resolve_normalized` は対象型の範囲の等しさを検査する。辞書の選択をメソッド自身の具体化と混ぜない。U-5のパイプの本番の扱いを確認する |
| R10a.27n | `HasTypeClausesQ.consRanges`、`OpDecl.sigR/OpSig.context`、`Surface.OpenSurface.HasClausesQ.consRanges`、`Surface.OpenSurface.clause_ranges_desugar`。上表の二重の節と同じRのresume | 外の範囲変数と節の新しい剛な変数を区別し、外への漏れを拒否する。内側のFile.Read[R]を全具体化で使う節の外側はTopで覆う。組み込みが選ぶSと利用者の全具体化を区別する。型検査器の内部表現をLeanの番号に合わせる要求ではない。U-9の引き継いだ節も確認する |
| R10a.29m | `Comp.meth/Val.op` の実引数列、`Clause.mk.nranges`、`Comp.instR_clause_outer_inner`、`Surface.RangeSyntaxLemmas`、上表の脱糖と二束縛の等式 | 現在の `core_ir`・lower・VM・交換の全readerへ列と束縛数を通す。範囲→型行→値の順を保つ。内側を先頭に置く列の順はIR・交換器の契約としてR50と照合する。未具体化の列の実行時の扱いはR30と共同で閉じる |

R10a.31の最終対応表には、この5行と[完全名・位置の目録](s15-locations.json)、実装後に実在するRustのテストの位置・実行結果を追加する。本票の将来の検査を実行済みとしない。

## U-2とTODOへの登録依頼

Leanでは、外のRを含む対象型の局所辞書をすでに持っていれば、`Benitoite.Release.Refinement.Surface.MethodOperationRangeExamples.outer_dictionary_typed/outer_dictionary_checked` が導出と実際のchecker成功を構成する。`OpenSurface.DictEv.HasType.impl` は実装自身の対象型を深さ0で要求し、`local` は渡された辞書を使う。この成功は、Rの全具体化で同じ実装を自動探索して構築できることを意味しない。

Rustの現行ソースでは `typeck/traits/solve.rs` の `resolve_normalized` が `ix != target_ix` ならMissingを返す。実装表はクラスと型構成子で引くが、その後に範囲の等しさも要求する。[開いた入力](s15-u2-auto.bnt)と[Topに閉じた入力](s15-u2-closed.bnt)を、既存の0.0.13のCLIで局所確認した。前者はE0705・終了2、後者は終了0だった。[台本](s15-u2-rust.py)・[メタデータ](s15-u2-rust.json)・[拒否出力](s15-u2-auto.log)・[成功出力](s15-u2-closed.log)を保存した。CLIのビルド元コミットは未同定であるため、現在のRustについての根拠は同worktreeのソースの分岐であり、実行は補助の観測とする。該当Rust3ファイルとCargo.lockはCLIの配置された作業木ともハッシュが一致した。新しいRustのビルドや全比較の成功とは数えない。

取りまとめへ登録を依頼する項目は「外の範囲変数を含む対象型の辞書の供給」である。論点は、明示された辞書を受け取るLeanの入力と、Rustの自動探索の入力をR10a.21m/27mとR50で対応させることである。現行の探索を広げる設計変更は本段では行わない。実装の頭に範囲パラメータを追加したり、Topの実装をすべてのRに使ったりする決定を本票から導かない。このworktreeにはdocs/todoがないため、登録と番号の付与は取りまとめが行う。

## R30・R50と未接続の検査

R30は、メソッド本体の `(body.instR rs).substTy (ss ++ ts) es`、節の `(c.body.instR rs).substTy ts []` と、捕捉する値と保存継続の範囲閉性を実VMへ接続する。Leanの抽象遷移とRustのVMの一般対応を証明したとは扱わない。

R50/F-CONNは、メソッドと操作の範囲列・節の束縛数・宣言の種類列を交換の必須欄にし、空と非空の書き戻し・旧版の拒否・独立入力とRust本番出力を照合する。交換の版の具体値は両端の担当が同じ変更で決める。本段では旧の空列・束縛0の交換境界を変えていない。

R50/F-REGは七入口（desugarDiff、builtinCheck、coverageDiff、coverageProgramDiff、surfaceCheck、surfaceCheckAll、intervalDiff）について、J1の型・行実引数とJ2の外部署名の範囲検査がRustの出力を新たに拒否しないことを確かめる。開いた入口は呼出し元の深さ、閉じた入口は具体化後の深さ0を使う。E0811/E0301とtypes_nilを照合する。`scripts/check-formal.sh` の全比較は本段では実行していない。最後の関係状態の全比較と受け入れはK10/F-CLOSEと改造全体の担当である。

`desugar_typed` の前提は整形式で型付きの表層とValueAssumptionsであり、結論は核の形成・型付け・EffectsOkである。`surface_effect_soundness` はCoreAssumptions・空効果のmain・Readyを加え、到達先での事象と未処理の操作の不在を示す。任意の効果を持つmainの停止をどちらからも導かない。
