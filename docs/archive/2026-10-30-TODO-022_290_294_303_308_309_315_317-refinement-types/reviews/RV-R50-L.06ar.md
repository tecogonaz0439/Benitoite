# RV-R50-L.06ar R50-L.06ap のレビューの処置の確認

対象は作業木 `<repo>`（ブランチ `m014/r50-l.06ap`、HEAD `ce7f93bef39103b559dec0e226dcb0a6063171d5`）の、コミットしていない変更（`git diff HEAD` の 30 ファイルと、未追跡の `formal/Benitoite/Exchange/CompletedResponseExamples.lean`・`r50/r50-l.06ar/results.md`）である。二つのレビュー [RV-R50-L.06ap-a](RV-R50-L.06ap-a.md)・[RV-R50-L.06ap-b](RV-R50-L.06ap-b.md) の所見に対する処置を、一回だけ確かめた。手元では `lake`・`lean`・`cargo`・`python3 formal/tests/...`・`scripts/check*.sh` を走らせていない。別機の Lean も使っていない。所見は、読めば確定するもの（確定）と、記録や机上の推論によるもの（机上）を分けて書く。

## 判定

**条件付きで可**とする。重は 1 件、中は 3 件である。

- 重-1 は処置が持ち込んだ弱め方である。実ソースの範囲の比較で、処理系が受理して Lean が拒否する入力を、manifest で名指しせずに黙って許す。直す費用は小さい（20〜40 分の見込み）。
- 中-1 は、a 中-1 の証人の範囲が、空の利用者プログラムで内部行のない完成表に限られる点である。四定理が受理した実際のプログラムの完成表で空疎でないことは、まだ示していない。
- 中-2 は、時間の上限と心拍の引き上げが性能の退行の徴候である点、中-3 は、後の単位へ渡した拒否の受け手が、単位の表で義務になっていない点である。

条件は末尾の「受け入れの条件」に書く。

## 処置の各項目の判定

| 所見 | 判定 | 根拠 |
|---|---|---|
| b 重-1（固定例の `ret`） | 解けた | 四つの `corpus.json` の 25 箇所に `ret` を補った。補った欄を除くと HEAD と一致することを記録が示す。固定例の unittest 94 件を全件実行した。期待の変更は batch4 の `index` の変異の 1 件だけである（「情報」の 5） |
| b 中-1（P1 の正負例の恒久の検査） | 解けた | `test_named_exchange.py --entry-exports` を `scripts/check-formal.sh` の Rust の書き出しの直後に置いた。五つの入力の終了状態と結果を全体の等号で固定する。負例は新しい診断の文と位置 `[0,0,1]` で照合し、一般の `type or certificate check failed` では数えない |
| b 中-4（範囲付きのメソッドの頭） | 解けた | 基準で `ranged-method-valid` が `[0,0,1,0]` の `call signature is invalid` で拒否されることを再現した後に直した。`head`・`head_sound`・`head_result_support` の三か所を操作の頭と同じ `rangeImageTel`・`operationRangeTel_checked` に揃えた（確定）。正負例は上の恒久の検査に入る |
| b 中-3（manifest の準備の拒否 35 項目） | 一部 | 35 項目を今の実入口で照合し、受理 9 件の期待を改め、26 件の理由を書き直した。ただし分類の表を広げたことで、manifest にない入力の拒否も黙って許すようになった（重-1）。渡し先の義務にも欠けがある（中-3） |
| b 軽-1（取得関数の取り込みの範囲） | 解けた | `if standardNames then standardAccessors s.accessorKeys else pure []` とした（「情報」の 6） |
| b 軽-2（`accessorKeys` の JSON） | 解けた | 往復しない理由と写し直す箇所を欄の注釈に書いた |
| a 中-1（契約が空でない証人） | 一部 | 中-1 |
| a 中-4（資源の記録の観測） | 解けた（範囲の限界は 07-04 に記した） | `event` と `releaseStarted` は、試験が書いた定数ではなく、Rust の資源表の始点と終点の `closed` から作るようにした。`closeWriter` の `failure` の上書きをやめた。Lean は解放済みの Writer の `failure` だけを比較から外す。対象の文字列は試験が書く。この限界は 07-04「資源の記録の照合」に書いた |
| a 中-3・軽1〜4（07-04 と説明の文） | 解けた | 07-04 に資源の記録の照合の節、`checkCanonical_linked_transfer` の位置付け、`originalTable B B₀` と `B₀` の同値が未証明であること、被覆の移送が補題であること、`formedBlock` と `Block.toSurface` の一致が未証明であることを書いた。未証明の二点は docs/todo の TODO-361・TODO-362 に登録してある。`BodyFormation` の冒頭の断定も改めた。残りは軽-3 |

## 所見

### 重-1 実ソースの範囲の比較が、manifest にない入力の準備の拒否を黙って成功に数える（確定。どの入力に当たるかは記録からの推論）

- 箇所: `formal/tests/test_range_sources.py` の `DIRECT_GAPS`・`NAME_COLLISION`・`preparation_gaps`、同ファイルの `main` の `gaps=preparation_gaps(p.stdout+p.stderr) if p.returncode==2 else None` から `successes.append(...)` まで。参照する側は `scripts/check/formal_interval.py` の `range_counts`。
- 問題: `preparation_gaps` は、`DIRECT_GAPS` に載る 9 鍵の文と `NAME_COLLISION` の文を、どの入力から来たかを見ずに分類済みとして返す。`check_named.py` はこの分類を manifest の入力ごとの `preparationRejected` と照合する。一方、`test_range_sources.py` の `main` は、実ソースの各ケースの期待（`expected.json` の `surface`）と照らさない。分類できた拒否を `preparationRejected` の結果として残すだけで、失敗にしない。最後の `require(not classified['mismatched'], ...)` は不一致だけを数える。そのうえ、このケースを `successes` に `allDefinitionsChecked: True` として載せる。`range_counts` は `status == 'passed'` と、`successes` が受理のケースの全件であることだけを確かめる。
- 根拠: `old-ip`（`range-sources/old-ip.bnt`、期待 `{"ok": true}`）は `S.checkHost` と `S.checkEndpoint` を呼ぶ。L.06al（`r50-l.06al/results.md` 442 行）と R50.08d（`r50.08d/results.md` 79 行）では、`test_range_sources.py` が `surface check mismatches: old-ip, request-errors` で終了 1 だった。L.06ar の記録（`r50-l.06ar/results.md` 271 行）は「一致 15、分類済みの準備拒否 1、不一致 1」で、不一致は `request-errors` だけである。17 件のうち以前に一致しなかったのは二件だけなので、分類済みの 1 件は `old-ip` だと推論する。`k3/scope` が同じ `checkHost` で `unknown standard function body key: Benitoite.Scope.checkHost` の拒否を受けていることとも合う。記録は、どの入力を分類したかも、以前は不一致だったことも書いていない。
- 影響: 今は `request-errors` が終了 1 を保つので、全体の検査は失敗のままである。しかし、`Http.clientRequest` の本体を接続して `request-errors` を直すと、`old-ip` は処理系が受理し Lean が拒否したまま、検査は終了 0 になる。最終の manifest の照合（`range_counts`）も、全定義を検査したとして通る。共通の条件の「比較不能を落とす」「期待を変えない」に反し、P1（処理系の受理 ⊆ Lean の受理）の不成立を隠す。`NAME_COLLISION` は鍵を持たないので、範囲の実ソースのどのケースが利用者の定義と標準の鍵の衝突で拒否されても、同じく黙って通る。`test_batch2_exchange.py` の `check_rust` も分類した拒否を印字するだけで期待と照らさない（`check-formal.sh` は `--rust-dir` を付けずに呼ぶので、今は既定の経路にない）。
- 修正案: 次の三つを同じ変更で行う。
  1. `DIRECT_GAPS`・`NAME_COLLISION` の分類は、入力ごとの manifest と照合する経路（`check_named.py` と `check_batch3.py`）だけで使う。例えば `preparation_gaps(text, direct=False)` とし、二つの照合器からだけ `direct=True` で呼ぶ。
  2. `test_range_sources.py` の `main` では、分類できた拒否も、`expected.json` のケースに固定した拒否の期待（新しい欄、例えば `preparationRejected: [...]`）と一致しなければ不一致にする。`old-ip` をそこに載せるかは、取りまとめの P1 の決定と同じ扱いで設計者に諮る。載せる場合は、受け手の単位を書く（中-3）。
  3. 準備で拒否したケースは `successes` に `allDefinitionsChecked: True` で載せない。`range_counts` は、`surfaceCheck.counts.preparationRejected` が固定の期待と一致することも確かめる。

  記録には `old-ip` の扱いが変わったことを書く。

### 中-1 応答契約の証人は、空の利用者プログラムで内部行のない完成表に限られる。実入口の完成表での存在は示していない（確定）

- 箇所: `formal/Benitoite/Exchange/CompletedResponseExamples.lean` の `contract`（362 行）、`fromCatalog`（749 行）、三つの `example`（760〜767 行）、`#eval checkCatalog`（776 行）。
- 示したこと（確定）: `contract` は、任意の `P`・`B` について、署名の形の条件 `CatalogShape P B` から `CompletedSimulationResponseContract P B (reply B.sig)` の全欄を証明する。三つの契約の全欄が、前提の偽によらずに埋まる。資源の 16 名、IO 47 名、δ 80 名の行を持つ表で、`ResourceState.Close` の `opened` 枝、Listener のポート、Exchange の要求を実際に返す。`fromCatalog` は、計算できる `verify doc` が成功すれば、その証拠から `Witness`（完成表・応答・契約の証明・仮定側の全名の署名の存在）を組み立てる。この組み立ては証明を運ぶ関数であり、`sorry` を含まない。
- 足りないこと:
  1. `Witness` の存在を述べる定理がない。三つの `example` は「`Witness` があれば契約が成り立つ」という射影にすぎない。`fromCatalog` はどこからも使われない。`verify` の成功を示すのは `#eval checkCatalog` だけである。これは既定のビルドで計算した成功（失敗すればビルドが止まる）であり、核の証明ではない。依頼文の「`#eval checkCatalog` は計算した `verify` の成功であり、核の証明ではない」は、そのとおりである。
  2. `fromCatalog` が作る完成表は、`P = StandardModel.program []`（利用者の定義・data・外部宣言なし）と内部行の空列（`completeStatic S []`・`dataTable []`）による。実入口の四定理の `P` は `linkProgram (StandardModel.program externals) opPrim program`、`B` は `checkCanonical_basis` の `basis.rows`・`basis.data` で作る。四定理の前提の契約が、受理した実際の入力の `P`・`B` で充足できることは示していない。a 中-1 の「仮定側の行を持つ完成表で、契約が空でない」は、標準の部分については解けた。四定理が空疎でないことは、まだ解けていない。
- 推す処置と費用の見込み（いずれも不確か）:
  - (a) `contract` と `CatalogShape` を公開する。`verify doc = .ok v → ∃ w : Witness, fromCatalog doc = .ok w` の形の定理を置く。15〜30 分である。ただし `verify` の成功は引き続き `#eval` に頼る。
  - (b) 埋め込んだカタログで `verify` の成功を核の証明にする。`Json.parse` は核で簡約できない（`partial` の定義を含む）ので、`decide`・`rfl` は使えない見込みである。`native_decide` は公理 `Lean.ofReduceBool` を足す。このプロジェクトは `native_decide` を使っていないので、使うなら設計者の判断が要る。仮定側の 143 行の署名を Lean の項として生成して照合する方法は 2〜4 時間の見込みである。
  - (c) 実入口の系として、`checkCanonical … = .ok entry` から、失敗を返す δ について `∃ reply, CompletedSimulationResponseContract P B reply` を導く（四定理の `P`・`B` そのもの）。`checkCanonical_resource_shapes` が資源の行の形を与える。残りの `ValueAssumptions P B`（利用者の data を含む `P`）と `plainResource`・δ の欄を受理から供給すればよい。2〜4 時間の見込みである。

  四定理の空疎でなさを言うには (c) が要る。(c) を後の単位（L.07a の前など）に置くなら、設計者の了承を得て docs/todo に登録する。あわせて記録の 184 行「例は `CompletedResponseContract`… をそれぞれ示す」に、証人の範囲（空の利用者プログラムと内部行なし）を書く。

### 中-2 時間の上限と心拍の引き上げは試験の弱めではないが、性能の退行の徴候として扱っていない（確定と机上）

- 箇所: `formal/tests/test_width_exchange.py` の `timeout=5→60`、`formal/tests/test_range_rejections.py` の `invoke` の `timeout=30→90`、`CheckPredicateProgramExamples.floating_entry` の `maxHeartbeats 400000`。
- 判断: 打ち切りは例外として失敗になり、成功に数える経路はない。記録も打ち切った実行を件数から除いている。上限の引き上げそのものは試験を弱めない。心拍の上限は証明の手間の上限であり、定理の言明は変わらない（確定）。
- 退行の徴候: `test_range_rejections.py` の `run_rejections` は、L.06al（`r50-l.06al/results.md` 354・443 行）と R50.08d で、入口ごとに 30 秒の上限のまま成功していた。L.06ar では個別の入口がこの上限に達した。今回の `bodyFailure` は、本体の再検査が拒否した場合に `inferBlock`・`inferBlockExpected`・`checkBlockAt` をもう一度走らせる。この試験の負例はまさにこの経路を通るので、負例の所要が増えた見込みが高い（机上）。幅の試験は 4 件で 1,006 秒かかった。5 秒の上限は正規名の入口より前に決めた値であり、L.06al の時点でも別の理由で失敗していた。幅の試験の所要は今回の変更の結果ではない見込みである。`floating_entry` の心拍は 200,000 で足りなくなった。受理の例なので `bodyFailure` は通らない。メソッドの頭の判定を `rangeImageTel` に替えたことによる簡約の増加が候補である（机上）。
- 修正案: `test_range_rejections.py` は各入口の所要を `seconds` に残している。基準の実行器と今の実行器で、負例と正例の各一件の所要を比べて記録する。退行なら、原因（再推論か、カタログの準備か）を確かめ、直すか docs/todo の TODO-028 の子に回すかを設計者に尋ねる（AGENTS.md「性能の測定」）。`test_range_sources.py` の `run` と `surfaceCheck` の呼び出しは 60 秒の上限のままである。記録では単独の実行を中断している。`check-formal.sh` の通しの実行で、ここが打ち切りになるおそれも合わせて見積もる。

### 中-3 後の単位へ渡した拒否の受け手が、単位の表で完了の条件になっていない（確定）

- 箇所: `r50/r50-l.06ar/results.md` の 112〜118 行の表と 272 行、`r50/units.md` の R50.15a（70 行）・R50.15（71 行）・R50.08（59 行）。
- 問題: 標準の本体の鍵がない 4 鍵（`Option.map`・`Option.unwrapOr`・`Result.mapError`・`Scope.checkHost`）、標準の実装の 2 鍵（`Show[Boolean]`・`Show[String]`）、`request-errors` の `Http.clientRequest` を、「R50.15a・R50.15 の標準本体との接続」へ渡している。これらの本体は八束で実現済みである。足りないのは、実入口の準備（`validateFunctionBindings`・`validateImplBindings`）が束の本体を引かないことである。ところが `units.md` の R50.15a は「明示の篩検査の核への交換」、R50.15 は「P1 の真偽・混在と σ」であり、どちらの完了条件にもこの接続がない。L.06ak は「全束の和で…未受理0」を完了条件にした。束で実現した本体を実入口が使うことは、どの単位の完了条件にもない見込みである。また `Task.await`・`Task.withTimeout`・`Http.serve` は、カタログの決定で対象外とした操作である。これらを使うプログラムを処理系は受理する。P1 を満たすには、対象外の操作を使うプログラムを P1 の範囲から外す決定か、対象に入れる作業のどちらかが要る。R50.08（標準表）へ渡すだけでは、どちらになるかが決まらない。
- 記録との一致: `request-errors` は記録どおり、受理の期待を保ったまま `test_range_sources.py` を終了 1 にしている（期待を弱めていない）。ただし重-1 のとおり、同じ原因の `old-ip` は不一致から外れている。
- 修正案: 受け手の単位を一つ名指しし、その完了条件に次を加える。「実入口の準備が束の本体と実装を引く。manifest の 25 件の準備の診断と `request-errors`・`old-ip` が受理か固定の期待に変わる」。対象外の操作を使う 9 入力を P1 の範囲から外すかどうかは、独立した問いとして設計者に諮る。どちらも群 C の受け入れの記録の申し送りに書く。

### 軽-1 `NAME_COLLISION` の文が衝突した鍵を含まない（確定）

- 箇所: `test_range_sources.py` の `NAME_COLLISION`、`exchange-manifest.json` の `testdata/test/opaque-wrapper-key.bnt` の `preparationRejected`。
- 問題: manifest は一般の文だけを固定する。衝突の相手が `structuralKeys (fn:43)` から別の鍵に変わっても検出できない。
- 修正案: Lean の準備の診断に衝突した鍵を含めて、manifest にその鍵まで固定する。または記録の探り（`definition keys: [structuralKeys (fn:43)]`）と同じ照合を恒久の検査に置く。

### 軽-2 manifest の全件の件数は、観測していない値である（確定）

- 箇所: `exchange-manifest.json` の `programReports.surfaceCounts`（`matched 51558`・`preparationFailure 23`・`mismatched 1`）と、`surfaceOutcomes` に加えた `width-arithmetic` の行。
- 問題: 全件の `surfaceCheckAll` は、読む段で `unknown builtin catalog key: Task.await` により止まる（記録 193 行）。上の件数は、入力ごとの観測（受理 9 件の検査の件数 24 と `width-arithmetic` の一致 1）から算術で作った値と読める。全件の比較では一度も観測していない。今の状態では、`check-formal.sh` の `check_named.py` の programs の段も失敗する（区間の版の差、`request-errors` と並ぶ三つ目の既知の失敗）。期待を出力から作ってはいないが、記録はそう書いていない。
- 修正案: 記録の申し送りに、件数が算術の期待であり全件の入口では未観測であること、`check_named.py` の programs の段が今は失敗することを書く。

### 軽-3 07-04 の書き足し（確定）

- `CompletedResponseExamples` の証人と、その範囲（空の利用者プログラムと内部行なしの完成表、`verify` は計算の照合）を、07-04 の他の具体の証人の段落と同じく「…の充足であり、…とは区別する」の形で書く。AGENTS.md「レビューの観点」の 2（実装との対応）のためである。
- 「資源の記録の照合」の `checkResourceTrace_sound` の段落に、結論の始点・終点の等式も解放済みの Writer の `failure` を除いた等式であることを一文で書く。今は次の段落の「照合から外す」からしか読み取れない。

## 判定してほしい点への回答

### 1. 処置の各項目

上の「処置の各項目の判定」の表のとおりである。

### 2. `bodyFailure`・`rangeCoverageFailure` は受理を増やさない（確定）

- `bodyResult` の `.ok ()` の枝は変わっていない。変えたのは `checkBlockAt` が偽の枝の `.error` の中身だけである。`bodyFailure` は、元の診断 `proofFailure` の種別が `.rejected` で、かつ `rangeCoverageFailure` が真のときに限り、理由の文を替えた `.rejected` の診断を返す。それ以外は元の診断を返す。種別は常に保たれる。`.unknown` が `.rejected` になることも、その逆もない。
- `bodyResult_unknown` の証明は、`split at hu` で二枝に分ける。置き換えた枝では `hu : (⟨path, _, .rejected⟩).kind = .unknown` が構成子の不一致で `cases hu` により閉じる。元の診断の枝は従来の `proofFailure_unknown` を使う。正しい。
- 理由の文で分岐する箇所は `StandardBodyBundles/Check.lean` 354 行（証明書待ちの判定に `type or certificate check failed` を要求する）と、例の `#guard` だけである。前者では、範囲の被覆の診断に替わった行は証明書待ちに数えられず、束の検査が失敗する。厳しくなる向きである。束の件数（528・22）は変わっていない。
- `rangeCoverageFailure` は、宣言に Top でない固定の原子があり、推論した効果の原子に同じ効果名の宣言の原子があってどれにも覆われず、推論した効果を上限にすると再検査が通る場合に真になる。型や証明書の失敗と取り違えにくい判定である。

### 3. `DIRECT_GAPS`・`NAME_COLLISION` と `classified_all`

- 入力ごとに絞られている経路: `check_named.py` の単独の入口（`check_programs` と smoke の `check_named`）は、`preparation_gaps` の結果を manifest の `preparationRejected` と等号で照合する。記録のない拒否も、記録した拒否が消えたことも失敗になる。全件の入口は、拒否した入力の集合を manifest と単独の入口の結果に一致させる。`check_batch3.py` は batch3 の manifest の組ごとの `preparationRejected` と照合する。`test_range_budget_sources.py` の分類は `formal_interval.py` の `EXPECTED_BUDGET_REJECTIONS` が原因の列まで固定する。`DIRECT_GAPS` の文で原因が変われば失敗になる。
- 絞られていない経路: `test_range_sources.py` の `main`（重-1）と `test_batch2_exchange.py` の `check_rust`（既定の経路にない）である。
- `NAME_COLLISION` が使われる照合: manifest の `opaque-wrapper-key`（`check_named.py` の programs の単独の入口）でだけ期待される。入力は特定されるが鍵は固定されない（軽-1）。
- `classified_all` の `expected_mismatches`: `check_named.py` の `check_programs` は、manifest の `programReports.surfaceOutcomes` の `mismatched` の行を渡す。出力から作っていない。`classified_all` は、件数の一致と、相互に含むことによる内容の一致を要求する。後で `outcomes == reports["surfaceOutcomes"]` も全体を等号で照合する。他の呼び出し（`test_batch2_exchange.py`・`test_range_rejections.py`・smoke の全件の入口）は既定の空の組を使うので、不一致 0 の要求は従来どおりである（確定）。

### 4. `CompletedResponseExamples.lean` の証人

中-1 のとおりである。`#eval checkCatalog` は計算した `verify` の成功である。`fromCatalog` の成功と `verify` の成功の関係は、関数の定義の形（do の連鎖）にはあるが、言明としては置かれていない。a 中-1 は標準の部分について一部解けた。実入口の四定理の空疎でなさには、実入口の系 (c) が要る。

### 5. 資源の記録の照合で外す欄と `Chain` の変化（確定）

- `Entry.observed` が書き換えるのは `.writer path true _`（解放済みの Writer）の `failure` だけである。開いた Writer、Reader、Exchange は変えない。`Row.observed` は行の `before`・`after` だけに写す。`key`・`kind`・`result`・`event`・`targets`・`releaseStarted` は従来どおり等号で比べる。
- `Chain.cons` の結論は、記録の行の始点と終点が模型の表の項目と**等しい**ことから、**解放済みの Writer の `failure` を除いて等しい**ことに弱まった。失ったのは、解放済みの Writer について、記録の `failure` と模型の `failure` が一致するという情報だけである。`RowResponse` は記録の行そのもの（`of_observed` で戻したもの）について成り立つ。模型の表は `candidate.after` のまま次の行へ渡るので、模型は解放後も先行失敗を保つ。Rust の記録は今 `null` を書くので、この欄にはもともと比べる値がない。変異 23 件の拒否は変わらず、開いた Writer の `failure` の欠落（`lost-writer-failure`）は今も拒否される。
- 07-04「資源の記録の照合」の「解放済みの Writer の `failure` は照合から外す」は、定義と一致する。定理の言明の側の弱まりは、軽-3 のとおり一文足すとよい。

### 6. 時間の上限と心拍

中-2 のとおりである。試験の弱めには当たらない。`test_range_rejections.py` の上限の超過は、今回の負の経路の再推論による退行の徴候と判断する。

### 7. 新しい恒久の検査

- `named.rs` の `export_ranged_method` は、Rust の正例の誤り 0 と、負例の E0519 と `uncoveredAtom: File.Write["/data/**"]` の注を固定する。Lean 用の負例は、正例の `probe` の宣言の効果の原子を表層と核の両方で `/data/**` から `/other/**` に置き換える。置き換える前の値を `assert_eq!` で確かめ、原子がちょうど一つであることも `let ... else panic!` で確かめる。
- `test_named_exchange.py --entry-exports` は、五つの入力を固定の組で持つ。各入力の終了状態と結果を全体の等号で照合する。負例は理由の文と位置 `[0,0,1]` まで固定する。三文書が欠ければ入口が失敗する。件数 0 を成功に数える道はない（確定）。`test_range_exchange.py` と `test_range_rejections.py` の負例も、新しい理由と位置 `[0,1,1]` で固定した。単独と全件の両入口で照合している。
- `check_named.py` の変更（ログからの分類、`expected_mismatches`）は 3 のとおりである。

### 8. `request-errors` の扱い

記録と一致している。`test_range_sources.py` は `request-errors` の受理の期待を保ち、終了 1 のままである。ただし受け手の単位の義務が欠けている（中-3）。同じ原因の `old-ip` は分類によって不一致から外れている（重-1）。

## 情報

1. `CheckArguments.head` のメソッドの頭は、操作の頭と同じ `rangesFit rs ms.rkinds && rangeImageTel q.atoms rs ms.tel` になった。`head_sound` は `operationRangeTel_checked` の等式を `instTel_eq` と `signatureInstance_sound` に使い、同じ `.methRanges` を適用する。規則は弱めていない。
2. 07-04 の「閉じた操作とメソッドの頭では…」の改めは Lean と一致する。
3. `checkCanonical_simulation` と `BodyFormation` の説明は、未証明の点を「未証明」と書いた。記録は、実入口の四定理と `head_sound`・`head_result_support`・`checkDef_unknown` の言明が基準と同じであることを確かめている。公理の監査は `sorryAx` 0 である。
4. `Event::explicit_close(is_closed)` は、明示 close の後の資源表が解放済みなら `release` とする。Lean の `RowResponse.close` は明示 close の `event` を常に `release` と要求するので、閉じなかった誤りは拒否で表れる。解放の開始は、始点と終点の `closed` の変化から作る。どちらも Rust の資源表の観測から採った値である。
5. `test_batch4_exchange.py` の `index` の変異は、期待を型検査の理由での終了 1 から、本体の有効範囲の検査での終了 2（`invalid function body scope`、報告なし）に改めた。拒否は保ち、検査の段が前に移っただけである。弱めではない。
6. `standardNames = false` の準備では `accessorKeys` を黙って無視する。その経路で取得関数を呼ぶ本体は頭で引けずに拒否されるので、受理は増えない。
7. 区間の独立の固定例は表層の版を 18 にした。Rust の区間の書き出しは 17 のままで、全比較は今も成立しない（L.06ap の申し送り 4、R50.13・R50.16b）。

## 受け入れの条件

1. 重-1: `DIRECT_GAPS`・`NAME_COLLISION` の分類を、入力ごとの manifest と照合する経路に限る。`test_range_sources.py` の `main` では、準備の拒否を固定の期待と照合し、準備で拒否したケースを全定義の検査済みに数えない。`old-ip` の扱いを記録に書き、期待に載せるなら設計者の了承を得る。群 C の受け入れの前に直す。
2. 中-1: 実入口の系 (c) を置くか、置く単位を決めて設計者の了承を得て docs/todo に登録する。記録と 07-04 に証人の範囲を書く（軽-3 と合わせる）。
3. 中-2: `test_range_rejections.py` の負例と正例の入口の所要を、基準と今で比べて記録する。退行なら原因と対処を設計者に諮る。
4. 中-3: 束の本体を実入口へ接続する受け手の単位と完了条件を `units.md` に書く。対象外の操作を使う入力を P1 の範囲から外すかを設計者に諮る。どちらも群 C の受け入れの記録の申し送りに書く。
5. 軽-1〜3 は、群 C の締めまでに直すか、申し送りに書く。
