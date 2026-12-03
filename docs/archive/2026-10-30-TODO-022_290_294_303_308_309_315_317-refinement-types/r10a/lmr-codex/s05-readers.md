# 段05の開始目録

開始版: `6045b73a3`。作成時刻: 2026-11-13T12:03:18.480039+09:00。構成子追加前に固定した。

検索式は `HasTypeClausesQ|motive_1[0-4]|case_cons|clauses_cons`、対象は `formal/Benitoite/Release/Refinement/**/*.lean` である。広い検索は41ファイル143行、判断名の直接参照は40ファイル139行である。字句件数は意味上の読者・帰納の腕の件数ではない。[参照行](s05-reader-hits.tsv)を保存した。相互判断を含む全 `cases/induction/motive/rec` の広い候補行は、節の帰納に無関係な構文の帰納も含み、200 KBを超えるため指定された外部の控えへ置いた。大きさは 2013024 bytes、SHA-256 は `afd6dfb64052a0dd952c57d6da5b9bf0f227730558fb6aee55de8eb54f78c755` である。

`Typing` 自身を除くimport下流は808モジュールである。変更後は全件未検査として扱う。既定8入口の閉包外は0件。[下流の一覧](s05-imports.json)は直接読者と区別する。

| 直接参照ファイル | 行数 |
|---|---:|
| `AnnotationNormalizeTyping.lean` | 7 |
| `BuiltinTypingTransport.lean` | 3 |
| `CaptureRegularity.lean` | 2 |
| `ComputationInputs.lean` | 2 |
| `ContextNormTransport.lean` | 4 |
| `ContextTransport.lean` | 6 |
| `HandlerContinuation.lean` | 1 |
| `HandlerGeneral.lean` | 4 |
| `HandlerOperation.lean` | 2 |
| `LegacyClauseEmbedding.lean` | 1 |
| `LegacyEmbedding.lean` | 5 |
| `LegacyFullEmbeddingExamples.lean` | 4 |
| `LegacyRegularity.lean` | 3 |
| `LegacyStateTyping.lean` | 1 |
| `LegacyTyping.lean` | 1 |
| `LocalInvariant.lean` | 1 |
| `LocalResolveLemmas.lean` | 4 |
| `LocalTyping.lean` | 12 |
| `MainProgress.lean` | 1 |
| `Narrowing.lean` | 5 |
| `ProgramExtensionTransport.lean` | 2 |
| `RangeTyping.lean` | 4 |
| `ReadLocalRefs.lean` | 5 |
| `ReferenceStore.lean` | 2 |
| `SafeCheckPreservation.lean` | 2 |
| `SafeCheckTyping.lean` | 2 |
| `StartLamNames.lean` | 2 |
| `StateTyping.lean` | 1 |
| `SubstCongruence.lean` | 4 |
| `SubstTyping.lean` | 8 |
| `Surface/OpenSurfaceHandlers.lean` | 3 |
| `Surface/Property1.lean` | 1 |
| `SurfaceTargetClauseExamples.lean` | 3 |
| `TypeShiftTyping.lean` | 5 |
| `TypeSubstCallSites.lean` | 4 |
| `TypeSubstContracts.lean` | 4 |
| `TypeSubstTyping.lean` | 6 |
| `TypeSubstTypingMotives.lean` | 1 |
| `Typing.lean` | 6 |
| `TypingShift.lean` | 5 |

## 移送の供給源と検査順序

1. `HandlerContracts` の `OpDecl.sigR`、`Typing.consRanges`、範囲節の具体化の入口。
2. 文脈・Q・ストア・組み込み・プログラム・局所の移送: 同じ宣言と全具体化の子の導出を使う。
3. 値の移しと型の移し: 具体化した署名のWFと既存の節用文脈補題、構文の交換を使う。
4. 正規化: 段02の相互移送と具体化・正規化の交換。値代入: 段03の全像の閉性と `instR_closed`、`Comp.subst_instR'`。型代入: 段04の交換と既存の節の文脈補題。
5. 元の本体の局所解決: `RangesFit.top` と `Comp.resolveLocals_eq_of_instR`。保存の旧反転は暫定形成の `opRanges` の矛盾で閉じてよい。形成を持たない読者は空の節の旧系と一般形を区別する。
6. 全既定build、共通公理・言明監査、写しと結果の照合。

既存の `cons` と `ClauseSig` の意味は保つ。主な言明・信頼条件の追加は予定しない。Rustへの接続と暫定拒否の撤去は後段のままである。

既定入口はlakeのターゲット名をそのままモジュール名とせず、`lakefile.toml` の8つのroot（`Benitoite` と7実行入口）へ対応させて数えた。最初の計算は実行ターゲット名を使って10件を閉包外と数えたため、構成子追加前に修正した。

## 補助レビューによる追加の読者

初期の検索は `HasTypeClausesQ` の名を対象としたため、略記 `HasTypeClauses` を使う `EffectSoundnessExamples.lean:84` の1行を直接の40ファイルの表に含めていなかった。初期の目録を改変せず、この1ファイルを追加して最終の全既定buildで確認する。初期の判断名の直接参照40ファイルと合わせ、最終の確認対象は41ファイルである。この例は開始時にも既定入口の閉包内にある。
