# 段08/09の形成・実行時コードの担当の記録

基準は `349a13fc4` である。担当範囲の変更は次の3ファイルである。

- `ProgramWellFormed.lean`: `OpDecl.Scoped` の署名を `SignatureScopedR P od.rkinds` へ改め、空種類の系2件を追加。
- `LegacyProgramTyping.lean`: 旧埋め込みの空種類から `SignatureScopedR` を構成。既存公開署名は不変。
- `RuntimeRangeClosure.lean`（新規）: `ClosedAt` の範囲写像の相互保存5件・具体化の系2件、`Adequate` の範囲写像の相互保存5件・具体化の系2件、私用の構文補助5件を追加。保持閉包・保持要求・snapshotは写像が固定するため元の条件を保つ。

`ProgramExtensionTransport` と `Surface/Transport` は前段までの範囲形成の移送をそのまま使える。定義と完全な旧・新の言明は [形成と実行時補助の言明](s0809-formation-statements.md) に置く。主な定理の字面・信頼条件の追加・結論の弱化は無い。

対象buildは [実行一覧](s0809-formation-runs.jsonl) に全て記録した。成功は `ProgramWellFormed` の219 jobs（0.201秒、`s0809-101.patch`）と `RuntimeRangeClosure` の225 jobs（2.946秒、`s0809-102.patch`）である。新規ファイルも同じ控えへ含めた。`LegacyProgramTyping` はtarget03の内部で成功したが、同時に選んだ別モジュールの失敗があるためtarget03全体を成功とは数えない。

広い対象buildは親担当の編集中の `TypeSubstCallSites`・`HandlerGeneral` の診断、および別buildによる `HandlerCalls.olean` の一時不在で失敗した。target07では `Surface.Theorems` まで形成の読者が成功した。最終の全既定build・公理監査・言明監査は親担当が候補をそろえて実行する。本記録は段全体の完了を主張しない。

8実行の外側時間の積算は131.317秒、最長は53.477秒、能動時間と並行build待ちの厳密な分離と最大常駐量は未取得である。開始の最初のbuildは13:40:51頃、最後の対象検査は13:47:05 JSTであった。途中のLean診断は再試行を含め32件である。担当の最終 `RuntimeRangeClosure` と `ProgramWellFormed` の対象buildの誤りは0件である。

## 範囲上限の独立した入力の追加

親担当からの追加依頼に従い、`RuntimeRangeClosure` に `RangesScoped` の一般の範囲写像の相互保存5件と、値・計算の具体化の系2件、私用の構文補助12件を追加した。閉性とは別の範囲上限の入力をそのまま遷移後へ保存する。全追加言明は同じ言明記録にある。

追加分を含む `RuntimeRangeClosure` はtarget10で対象build成功（225 jobs、1.052秒、誤り0件）。新規ファイル込みの控えは `s0809-103.patch` である。追加分の初回target09は補助のsimp名の誤り2診断で失敗し、修正後のtarget10で解消した。追加依頼の能動時間と待ち時間の分離は未計測であり、最終の時刻は13:50:13 JSTである。
