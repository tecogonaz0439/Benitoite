# R30.21 U1 の期待の照合（停止時点）

2026-11-18。基準は `a2771fb7a8096a9c75a417cba799eff6c71dcff9` である。
S1 で Lean の実入口が受ける形を処理系が断るため、停止条件 (2) に従って停止した。
これは全対象の照合を終えた表ではない。試験の期待は実装の出力へ合わせていない。

## 判定の入口

根拠とする入口は `Surface.CheckAccept.checkProgramAccepted` である。型付けの
`checkProgram` と、全本体の必須の判定 `acceptProgram` の両方の成功を要求する。
`CheckAccept.acceptDef` は固定範囲の引数にも `OpenScopeAccept.acceptBody` を用いる。

通常の関数引数の直接射影は `OpenScopeAccept.selections` → `contextsBlock` →
`selectExpr` → `sourceRange` で元の引数の型の範囲を選び、`acceptSelection` の
`covers` で同じ範囲の契約を受ける。標準署名は `ScopeSignatures.pathInValue` である。
固定範囲の引数でも記号側を使う点は、拡大についての既存の実入口の定理
`OpenScopeForwardExamples.closed_entry`・`closed_extension` とも一致する。

一方、節の中では `OpenScopeAccept.contextsExpr` が `.handleE` の内部へ元の
パラメータ型を渡さない。`ScopeLower.analyzeClauses` が使う `ScopeState.Run.enter`
も局所状態を空にする。従って、節引数の非 Top の射影・拡大について、閉じた側の
`ScopeAccept.acceptRange` が `unknownSource` を返す。L1・L2・L4 の元の受理案を
根拠として処理系の受理を広げることはしない。

今回の Lean の確認は定義と既存の定理の読解である。新しい Lean の入力を作って
`checkProgramAccepted` を実行した記録ではない。Lean のビルドは未実施である。

## 旧と新の期待、再現した結果

完全名は統合ターゲット内の Rust の完全名である。表の各行を試験の内部の行名か
入力で区別する。新規行の旧欄は、対応する既存入力の期待又は「行なし」を示す。

| 行 | ターゲット / 試験の完全名 | 旧の期待 | 新の期待 | 根拠の Lean の定義名 | 今回の結果 |
|---|---|---|---|---|---|
| S1 絶対形 `S1 absolute parameter` | `scoped_calls` / `file_io::u1_parameter_projection_follows_lean_entry` | E0519 unknownSource（既存 `scope_acceptance_rejects_unknown_uncovered_pipe_and_implicit_widening` の同等入力） | 受理 | `CheckAccept.checkProgramAccepted`、`OpenScopeAccept.selectExpr`・`sourceRange`・`acceptSelection` | **E0519 unknownSource、不一致** |
| S1 起点付き `S1 cwd parameter`、`{cwd}/data/**` | `scoped_calls` / `file_io::u1_parameter_projection_follows_lean_entry` | 行なし | 受理 | 同上、`OpenScopeAccept.covers` の自己被覆 | **E0519 unknownSource、不一致** |
| 局所注釈の拒否 `local annotation is not a parameter source` | `scoped_calls` / `file_io::u1_parameter_projection_follows_lean_entry` | 行なし | 拒否（E0519） | `OpenScopeAccept.contextsBlock` は bind の新しい変数を `none` とする、`ScopeAccept.acceptRange` | 期待どおり |
| S11 の対照 `S11 top cannot acquire a narrow annotation` | `scoped_calls` / `file_io::u1_parameter_projection_follows_lean_entry` | 行なし | 拒否（E0401） | `CheckAccept.checkProgramAccepted` の型付け、`Ty.LeQ.scoped`・`RangeIx.Covers` | 期待どおり |
| L1 非 Top、bind の射影 | `vm_handlers` / `at_value_through_handler_clause_is_same` | 拒否（R30.20 の処置後） | 拒否（Lean も拒否） | `OpenScopeAccept.contextsExpr`、`ScopeLower.analyzeClauses`、`ScopeState.Run.enter`、`ScopeAccept.acceptRange` | 未実施、既存の拒否行を維持 |
| L2 非 Top、同じ起点の範囲へ拡大 | `vm_handlers` / `at_value_through_handler_clause_is_same` | 拒否（R30.20 の処置後） | 拒否（Lean も拒否） | 同上 | 未実施、既存の拒否行を維持 |
| L4 非 Top、resume の引数の内側の射影 | `vm_handlers` / `at_value_through_handler_clause_is_same` | 拒否（R30.20 の処置後） | 拒否（Lean も拒否） | 同上 | 未実施、既存の拒否行を維持 |

L1・L2・L4 の拒否は `runtime-cases` の当初の受理の提案と異なる。依頼の補足が
指定したとおりである。Top へ明示に拡大してから渡す既存の受理行は変更していない。

S1 の絶対形と `{cwd}` 形は型検査で止まり、脱糖と独立 IR 検査へ進まなかった。
同じ表の拒否の対照は期待した符号で拒否された。既存の拒否表は変更していないため、
停止時点では S1 の新しい受理の期待と旧い拒否の期待が併存する。取り込み可能な
完了状態ではない。

## 未完了の範囲

S2〜S12（上記 S11 の対照を除く）、I1〜I7、L3・L5、R1〜R7、及び U1 の7位置・
5具体化行の全対応の照合は未完了である。I1 の `"data/a"` 版は未追加である。
停止条件 (2) を解消する方針が決まるまで、これらの期待の更新を進めていない。
S1 の `{cwd}` 版は追加したが失敗しており、完了条件を満たしたとはしない。


## 続き（2026-11-18、取りまとめの訂正後）

上の「停止時点」の記録は前のセッションの判断として残す。現在の判断は本節である。
S1 の `return` の二行を受理とした前の判断を訂正する。新の期待＝拒否（Lean も拒否）
であり、処理系との受理の不一致ではない。

`tests/desugar_export/exchange.rs` の `a::Expr::Return` は `.returnE` を作る。
`OpenScopeAccept.contextsExpr` が文脈を保って下りる式は `.block` と `.paren` だけであり、
`returnE`・分岐・ラムダ・一般の引数の内側では空の文脈になる。`selectExpr` の
`(locals[i]?).join` が `none` となるため、関数引数の型から範囲を選べない。
`ScopeAccept.acceptOccurrence` → `acceptCall` が使う `ScopeState.argIndex` は、
同じ成功値の局所の事実がない引数を Top とし、非 Top の契約を `unknownSource` で断る。
起点付きの契約は `acceptOccurrence` の `absoluteRanges` の失敗でも拒否する。

本番の必須の規則は、`ScopeState.Rules.lookup` と `ScopeSound.productionRules` にある
checkPathIn・checkRequestIn・pathInValue・requestInValue・widenPathIn・widenRequestIn の
六つである。File の操作と Http.sendIn は規則を持たないので、型付けが成功すれば、
`return` や引数の中でもこの必須の判定から追加の拒否を受けない。依頼の補足がいう
`ScopeRules.productionRules` の実際の定義場所は `Surface/ScopeSound.lean`、完全名は
`Benitoite.Release.Refinement.Surface.ScopeSound.productionRules` である。

S5 の文の位置の直接呼び出しは TODO-341 で扱う。この単位では試験にしない。
Lean が受理し処理系が拒否することは取りまとめの判断であり、拒否を期待として固定しない。

もう一つの区別は `.opaque` と `.scoped` である。標準署名の `ScopeSignatures.pathIn`・
`requestIn` とソースの交換は `.opaque` を用いる。`CheckInferCertificates.leFuel` は
異なる添字の opaque について構造の等号を要求する。`Ty.LeQ.scoped` の共変をこの表現に
適用できないため、S3・I2・L2 の暗黙拡大・R2 の暗黙拡大・R5 の暗黙拡大は型付けで拒否する。
明示 API の `widenPathIn`・`widenRequestIn` はこれと別の契約である。

以下の根拠は `CheckAccept.checkProgramAccepted` の型付けと必須の判定を読んで決めた。
Lean の生成物がこの worktree に無いため、今回 Lean をビルド又は実行したという記録ではない。
受理のソースは、処理系の型検査の後に脱糖と独立 IR 検査も通す。

### S1〜S12 の対応

完全名は `--test` のターゲット内の完全名であり、省略しない。旧欄の「行なし」は、
B_WORK の同じ表にその入力が無かったことを表す。計画が受理を提案した行で Lean が拒否する
場合は、新欄に明記する。表の全行は試験内の行名又は入力によって区別する。

| 行・入力 | ターゲット | 試験の完全名 | 旧の期待 | 新の期待 | Lean の根拠 |
|---|---|---|---|---|---|
| S1 `S1 absolute parameter` | scoped_calls | `file_io::u1_parameter_projection_follows_lean_entry` | E0519、前の記録は受理と誤読 | 拒否（Lean も拒否）、E0519 unknownSource | `OpenScopeAccept.contextsExpr`・`selectExpr`、`ScopeAccept.acceptCall`、`ScopeSound.productionRules` |
| S1 `S1 cwd parameter` | scoped_calls | `file_io::u1_parameter_projection_follows_lean_entry` | 行なし、前の記録は受理と誤読 | 拒否（Lean も拒否）、E0519 unknownSource | `OpenScopeAccept.contextsExpr`・`selectExpr`、`ScopeAccept.acceptOccurrence`・`acceptCall`、`ScopeSound.productionRules` |
| S1 既存の直接 return | scoped_calls | `scope_acceptance_rejects_unknown_uncovered_pipe_and_implicit_widening` | E0519 unknownSource | 拒否（Lean も拒否）、E0519 unknownSource | `OpenScopeAccept.contextsExpr`・`selectExpr`、`ScopeAccept.acceptCall`、`ScopeSound.productionRules` |
| 局所注釈の対照 | scoped_calls | `file_io::u1_parameter_projection_follows_lean_entry` | 行なし | E0519 unknownSource | `OpenScopeAccept.contextsBlock`・`contextsExpr`、`ScopeAccept.acceptRange` |
| S11 局所注釈の対照 | scoped_calls | `file_io::u1_parameter_projection_follows_lean_entry` | 行なし | E0401 | `CheckInferCertificates.leFuel`、`CheckSubtyping.LeCertificate.check` |
| S2 `S2 nested keep result` | scoped_calls | `file_io::u1_expression_positions_follow_lean_entry` | 行なし、計画は受理 | 拒否（Lean も拒否）、E0519 unknownSource | `OpenScopeAccept.contextsExpr`・`selectExpr`、`ScopeAccept.acceptCall` |
| S3 `S3 covariant return` | scoped_calls | `file_io::u1_expression_positions_follow_lean_entry` | 行なし、計画は受理 | 拒否（Lean も拒否）、E0401 | `ScopeSignatures.pathIn`、`CheckInferCertificates.leFuel`、`CheckSubtyping.LeCertificate.check` |
| S4 `S4 narrowing return` | scoped_calls | `file_io::u1_expression_positions_follow_lean_entry` | 行なし、計画は拒否 | E0401 | `ScopeSignatures.pathIn`、`CheckInferCertificates.leFuel` |
| S6 `S6 list element` | scoped_calls | `file_io::u1_expression_positions_follow_lean_entry` | 行なし、計画は受理 | 拒否（Lean も拒否）、E0519 unknownSource | `OpenScopeAccept.contextsExpr`・`selectExpr`、`ScopeAccept.acceptCall` |
| S7 `S7 pipe` | scoped_calls | `file_io::u1_expression_positions_follow_lean_entry` | 行なし、計画は受理 | 拒否（Lean も拒否）、E0519 unknownSource | `OpenScopeAccept.contextsExpr`、`ScopeAccept.acceptOccurrence`、`E_PipeCallDirect` |
| S8 `S8 interpolation` | scoped_calls | `file_io::u1_expression_positions_follow_lean_entry` | 行なし、計画は受理 | 拒否（Lean も拒否）、E0519 unknownSource | `OpenScopeAccept.contextsExpr`・`selectExpr`、`ScopeAccept.acceptCall` |
| S9 `S9 public Top result` | scoped_calls | `file_io::u1_expression_positions_follow_lean_entry` | 行なし、計画は拒否 | E0401 | `E_CallDirect`、`ScopeSignatures.pathIn`、`CheckInferCertificates.leFuel` |
| S10 `S10 string is not PathIn` | scoped_calls | `file_io::u1_expression_positions_follow_lean_entry` | 行なし、計画は拒否 | E0401 | `CheckInferCertificates.leFuel` の基の型の不一致 |
| S11 `S11 Top return` | scoped_calls | `file_io::u1_expression_positions_follow_lean_entry` | 行なし、計画は拒否 | E0401 | `ScopeSignatures.pathIn`、`CheckInferCertificates.leFuel` |
| S12 動的条件が許しても静的範囲の外 | runtime_builtins | `scope_path_in_checks_static_membership_and_widen_preserves_the_object` | Result.Error、同一性を維持 | 同じ | `ScopeDelta.run`、`ScopeDelta.widenRun`、`ScopeSignatures.admitsR` |

S9 は公開の Top の結果の狭めだけを確認するため、入力も Top にした。狭い入力をそのまま
Top の hide へ渡す原案は、その引数でも opaque の不変性によって拒否される。hide は同じ
ソースの公開関数であり、別モジュールの読み込みそのものを新しく試験する行ではない。

### I1〜I7 と既存の check の具体化

| 行・入力 | ターゲット | 試験の完全名 | 旧の期待 | 新の期待 | Lean の根拠 |
|---|---|---|---|---|---|
| I1 `I1 absolute` | scoped_calls | `file_io::u1_io_indices_follow_input_before_widening` | 行なし | 受理、IO は `/data/a`、許容効果は `/data/**` | `ScopeSignatures.readTextIn`・`io_op`、`E_CallDirect`、`Eff.Covers` |
| I1 `I1 based data/a` | scoped_calls | `file_io::u1_io_indices_follow_input_before_widening` | 行なし | 受理、IO は `{root}/data/a`、許容効果は `{root}/data/**` | `ScopeSignatures.readTextIn`、`parsePathPatternText`、`RangeExpr.Covers` |
| I2 `I2 stored wide` | scoped_calls | `file_io::u1_io_indices_follow_input_before_widening` | 行なし、計画は受理 | 拒否（Lean も拒否）、保存位置で E0401 | `ScopeSignatures.pathIn`、`CheckInferCertificates.leFuel` |
| I3 `I3 Top input` | scoped_calls | `file_io::u1_io_indices_follow_input_before_widening` | 行なし、計画は拒否 | E0519、Top の効果を狭い宣言で覆えない | `Eff.Covers`・`Atom.Covers` |
| I4 `I4 annotated function value` | scoped_calls | `file_io::u1_io_indices_follow_input_before_widening` | 行なし | 受理、`/data/a` で一度具体化 | `E_Prim`、`SignatureInstance`、`ScopeSignatures.readTextIn` |
| I5 `I5 inferred function value` | scoped_calls | `file_io::u1_io_indices_follow_input_before_widening` | 行なし | 受理、後の入力から `/data/a` | `E_Prim`・`E_Call`、`SignatureInstance` |
| I6 六操作の無制約の関数値 | scoped_calls | `file_io::file_single_target_signatures_follow_inputs_and_expected_function_inputs` | 受理、Top | 同じ | `E_Prim`、`ScopeSignatures.ioIn`、`SignatureInstance` |
| I7 同じ結果・名前・効果、異なる入力添字の二関数の if | scoped_calls | `file_io::u1_incomparable_function_inputs_are_rejected` | 行なし、原案は具体形未固定 | E0401、両側の入力契約を一つにできない | `CheckInfer.joinType`・`inferLe`、`CheckSubtyping.LeCertificate.checkAs` |
| File check の注釈あり・なし・Top 間接利用、誤った再拡大 | scoped_calls | `file_io::file_io_constraints_choose_check_indices_and_top_cannot_be_narrowed_afterward` | 受理三行、間接利用後の狭い拡大は E0519 notCovered | 同じ | `ScopeState.checkRule`・`projectRule`、`ScopeAccept.acceptRange` |
| Http check の注釈あり・なし・Top 間接利用、誤った再拡大 | scoped_calls | `http_io::http_io_constraints_choose_check_index_and_top_cannot_be_narrowed_afterward` | 受理三行、間接利用後の狭い拡大は E0519 notCovered | 同じ | `ScopeState.checkRule`・`projectRule`、`ScopeAccept.acceptRange` |
| 起点を変えた許容効果の拒否 | scoped_calls | `file_io::based_effect_covers_at_value` | 同一起点は受理、異起点は E0519 notCovered | 同じ | `RangeExpr.Covers` |

I2 は保存の右辺 `path` を一次位置とする E0401 を要求する。保存に失敗した後の IO の
二次的な E0519 の数は契約に含めない。I3 の拒否は型付けの効果の被覆によるものであり、
六つの必須の規則の `CoverFailure` の分類をそのまま課さない。
I7 は結果型やラベルが違う二操作の合流ではない。両側は `Result[String, IOError]`、
ラベル `path`、効果 `File.Read` を共有し、入力の `/left/a` と `/right/a` だけが異なる。

### L1〜L5、R1〜R7 と保持値

| 行・入力 | ターゲット | 試験の完全名 | 旧の期待 | 新の期待 | Lean の根拠 |
|---|---|---|---|---|---|
| L1 非 Top の bind 射影 | scoped_calls | `file_io::file_handler_clause_projection_and_widen_require_local_facts_for_non_top` | E0519 unknownSource | 拒否（Lean も拒否）、同じ | `OpenScopeAccept.contextsExpr`、`ScopeLower.analyzeClauses`、`ScopeState.Run.enter`、`ScopeAccept.acceptRange` |
| L1・L2・L4 非 Top と Top の実行の対照 | vm_handlers | `at_value_through_handler_clause_is_same` | 非 Top は E0519、Top は受理して同じ絶対パス | 非 Top は拒否（Lean も拒否）、Top は同じ | `OpenScopeAccept.contextsExpr`、`ScopeLower.analyzeClauses`、`ScopeState.Run.enter`、`ScopeAccept.acceptRange_top`、`ScopeDelta.valueDelta` |
| L2 非 Top の明示 API の拡大 | scoped_calls | `file_io::file_handler_clause_projection_and_widen_require_local_facts_for_non_top` | E0519 unknownSource | 拒否（Lean も拒否）、同じ | `ScopeLower.analyzeClauses`、`ScopeState.Run.enter`、`ScopeAccept.acceptRange` |
| L2 原案の暗黙拡大 | scoped_calls | `file_io::u1_path_clause_implicit_widening_is_rejected` | 行なし、計画は受理 | 拒否（Lean も拒否）、E0401 | `ScopeSignatures.pathIn`、`CheckInferCertificates.leFuel` |
| L3 Top から非 Top の導入 | scoped_calls | `file_io::file_handler_clause_projection_and_widen_require_local_facts_for_non_top` | E0519 unknownSource | 同じ | `ScopeAccept.acceptRange` |
| L4 resume 引数内の非 Top の射影 | vm_handlers | `at_value_through_handler_clause_is_same` | E0519 unknownSource | 拒否（Lean も拒否）、同じ | `OpenScopeAccept.contextsExpr`、`ScopeLower.analyzeClauses`、`ScopeState.Run.enter`、`ScopeAccept.acceptRange` |
| L5 resume の誤った戻り値 | vm_handlers | `at_value_through_handler_clause_is_same` | E0401 | 同じ | `HasTypeCQ.C_Resume` |
| R1 非 Top の節の射影 | scoped_calls | `http_io::http_handler_clause_projection_and_widen_require_local_facts_for_non_top` | E0519 unknownSource | 拒否（Lean も拒否）、同じ | `OpenScopeAccept.contextsExpr`、`ScopeLower.analyzeClauses`、`ScopeState.Run.enter`、`ScopeAccept.acceptRange` |
| R2 明示 API の非 Top の拡大 | scoped_calls | `http_io::http_handler_clause_projection_and_widen_require_local_facts_for_non_top` | E0519 unknownSource | 拒否（Lean も拒否）、同じ | `ScopeLower.analyzeClauses`、`ScopeState.Run.enter`、`ScopeAccept.acceptRange` |
| R2 原案の暗黙拡大、R5 の暗黙拡大 | scoped_calls | `http_io::u1_request_implicit_widening_is_rejected` | 行なし、計画は受理 | 拒否（Lean も拒否）、E0401 | `ScopeSignatures.requestIn`、`CheckInferCertificates.leFuel` |
| R3 射影して URL を変更した ClientRequest を sendIn へ直接渡す | scoped_calls | `http_io::request_in_without_request_is_rejected` | 生の要求・別の opaque の拒否あり、更新後の行なし | 既存拒否を維持、更新後も E0401 | `ScopeSignatures.requestInValue`・`sendIn`、`RequestDelta.valueDelta` |
| R4 変更した要求を元の範囲と新しい範囲で再検査 | scoped_calls | `http_io::http_handler_clause_sees_same_request` | 同じ保持要求と変更後の要求の区別、再検査の観測なし | 元の範囲では Error、新しい範囲では Ok、captured の全欄は同じ | `RequestDelta.run`・`run_endpoint`・`valueDelta` |
| R5 明示拡大の保持 wrapper・全要求欄の同一性 | runtime_builtins | `request_in_survives_widen_and_projection` | same_object で保持 | 同じ | `RequestDelta.valueDelta`・`retained_request`、`ScopeDelta.widenRun` |
| R5 節の Top の射影・拡大・誤った狭め | scoped_calls | `http_io::http_handler_clause_sees_same_request` | 受理二行、拒否一行、両 VM と強制 GC で全欄を維持 | 同じ、R4 の再検査を追加 | `ScopeAccept.acceptRange_top`・`acceptRange`、`RequestDelta.valueDelta` |
| R6 Host と URL の食い違い | l32_http_client | `send_in_matches_effective_endpoint_and_explicit_host` | InvalidInput | 同じ。今回未実施、取りまとめの sandbox 外の担当 | `ScopeSignatures.sendIn`・`io_op`、実送信の契約は `http_client::validate_host` |
| R7 3xx の別宛先へ追従しない | l32_http_client | `send_in_returns_redirects_without_connecting_to_location` | 別 endpoint へ接続しない | 同じ。今回未実施、取りまとめの sandbox 外の担当 | `ScopeSignatures.sendIn`・`io_op`、実送信の契約は `http_client::make_agent` |
| R7 自動 proxy を使わない | l32_http_client | `send_in_ignores_proxy_environment` | proxy へ接続しない | 同じ。今回未実施、取りまとめの sandbox 外の担当 | `ScopeSignatures.sendIn`・`io_op`、実送信の契約は `http_client::make_agent` |

R6・R7 の OS の通信・proxy・Host 検査は Lean の IO 応答のモデルだけから実装の結果を
導けない。Lean が要求する保持 endpoint と実引数の契約を示したうえで、既存の本当の
外部境界の試験を対応させる。ネットワークを使えない本担当の成功件数には含めない。

### U1 の7位置と D09 の5具体化行

以下の表の旧の期待は、明記した新規行を除き B_WORK と同じである。
`l50/k/connections.md` の Core の全称の定理は、表層の `.opaque` を `.scoped` に
変える規則を与えない。位置の保持と暗黙の共変を区別して対応させた。

| 位置・具体化行 | ターゲット | 試験の完全名 | 旧と新の期待 | Lean の根拠 |
|---|---|---|---|---|
| 直接、直接の具体化 | scoped_calls | `file_io::u1_io_indices_follow_input_before_widening` | 新規、I1 で入力の添字を維持 | `ScopedTargetExamples.single_io`、`ScopeSignatures.io_op` |
| 明示拡大、明示拡大の具体化 | scoped_calls | `accepted_calls_keep_non_top_ranges_and_widen_uses_the_return_annotation` | 同じ、保持値の由来から元の範囲と明示の行き先を選ぶ | `ScopedTargetExamples.widened_input`、`ScopeSignatures.admitsR` |
| 明示拡大後の両評価器の実行 | runtime_builtins | `scoped_widen_calls_round_trip_through_both_evaluators` | 同じ、同じ保持対象を返す | `ScopeDelta.widenRun`、`RequestDelta.valueDelta` |
| 関数値、関数値の具体化 | scoped_calls | `file_io::u1_io_indices_follow_input_before_widening` | 新規、I4・I5 の入力で一度だけ具体化 | `ScopedCallContracts.single_inputs`、`SignatureInstance` |
| callback | scoped_calls | `file_io::u1_stored_io_inputs_keep_their_contract` | 新規、受理と別対象の許容効果の拒否 | `TelClosure.apply`、`ScopedCallContracts.single_inputs` |
| ADT/List 格納 | scoped_calls | `file_io::u1_stored_io_inputs_keep_their_contract` | 新規、両位置で受理と別対象の許容効果の拒否 | `HasTypeVsQ.get`、`HasTypeEachQ.member`、`HasTypeVQ.con_field`・`list_element_facts` |
| Reference/Lazy | scoped_calls | `file_io::u1_stored_io_inputs_keep_their_contract` | 新規、両位置で受理と別対象の許容効果の拒否 | `StoreOk.ref_cell`・`lazy_cell`、`HasTypeVQ.reference_cell_inputs` |
| 節/resume | vm_handlers | `at_value_through_handler_clause_is_same` | 同じ、Top の受理と非 Top・誤った resume の拒否 | `HasTypeVsQ.widen_covers`、`HasTypeCQ.inv_resumeL`、`ScopeAccept.acceptRange` |
| 無制約 Top の具体化 | scoped_calls | `file_io::file_single_target_signatures_follow_inputs_and_expected_function_inputs` | 同じ、六操作とも無制約は Top | `ScopedTargetExamples.widened_input`、`SignatureInstance` |
| 比較不能な具体化 | scoped_calls | `file_io::u1_incomparable_function_inputs_are_rejected` | 新規、同じ結果型の関数でも異なる入力添字は E0401 | `ScopedTargetExamples.incomparable`、`CheckInfer.joinType` |
| 起点の異なる比較不能 | scoped_calls | `file_io::based_effect_covers_at_value` | 同じ、異なる起点を効果の被覆で同一視しない | `ScopedTargetExamples.equal_resolution_distinct_base`、`RangeExpr.Covers` |
| 実 IO の保持対象 | scoped_calls | `file_io::at_value_reads_and_writes_same_target` | 同じ、六操作・両 VM・IO 側 cwd の変化でも保持対象を使う | `ScopedIOResponse.ioResponse`、`ScopedTargetInputs.io_steps` |
