# R30.21 の結果（停止条件 (2)、未完了）

2026-11-18。基準 B_WORK と開始時の HEAD はともに
`a2771fb7a8096a9c75a417cba799eff6c71dcff9`、ブランチは `m014/r30.21` である。
コマンドは `<repo>` で実行した。`rtk proxy` は出力を加工しない経由指定である。
git の書き込み操作は行っていない。`private/AGENTS.md` は存在しなかった。

## 停止の理由と再現

S1 の通常の関数引数の直接射影で、Lean の実入口の定義が受理する形を処理系が
`E0519 unknownSource` で断った。依頼の停止条件 (2) に従って、残りの試験の更新と
本番の修正を止めた。sandbox による失敗ではない。期待を拒否に合わせる処置も
行っていない。

絶対形の再現入力は次であり、起点付きの行では添字だけを `{cwd}/data/**` に替える。

```text
import Benitoite.Unofficial.IO.File
import Benitoite.Unofficial.Scope
function sample(path: Scope.PathIn["/data/**"]) -> String
 return Scope.pathInValue(path: path)
end function
```

`CheckAccept.checkProgramAccepted` → `acceptProgram` → `acceptDef` →
`OpenScopeAccept.acceptBody` が Lean の実入口の経路である。元の関数引数は
`contextsBlock` の初期の `params.reverse.map some` にあり、`selectExpr` と
`sourceRange` が固定範囲を選び、`acceptSelection` が自己被覆を確認する。
`ScopeSignatures.pathInValue` の入力と結果の型、及び `ScopeSignatures.admitsR` の
範囲一個の条件も満たす。`OpenScopeForwardExamples.closed_entry`・`closed_extension`
は、固定範囲の元の引数にも記号側を適用する既存の実入口の定理である。
今回はこれらの定義と定理を読んで期待を決めた。新しい Lean の再現入力の実行と
Lean のビルドは未実施であり、Lean を実行して成功したという記録ではない。

処理系側では `src/typeck/scoped_calls.rs` の `resolve_selected` が、局所解析の
`ScopeRequired::Unknown` を元の関数引数でも使い、既に狭い型に決まった値を
最終の必須判定で拒否する。`src/typeck/scope/accept.rs` の `arg_index` は同じ成功値の
局所由来を持たない引数を未知とし、`accept_call` が非 Top の契約を断る。
この接続を変更する必要があるが、本単位では本番コードの変更が禁止されている。

## 変更したファイル

| ファイル（リポジトリの根から） | 内容と理由 |
|---|---|
| `crates/benitoite/tests/scoped_calls/file_io.rs` | `file_io::u1_parameter_projection_follows_lean_entry` を追加した。S1 の絶対形・`{cwd}` 形の受理と、局所注釈の射影・Top の狭い注釈への代入の拒否を同じ表に置く。全行に Lean の定義名を添えた。既存の試験・行は削除も変更もしていない。61 行追加、削除なし。 |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.21/expectations.md` | 停止までに確かめた旧と新の期待、試験の完全名、Lean の根拠と未完了の範囲を記録した。 |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.21/results.md` | この結果の記録。 |

本番コードは 0 行変更、試験は +61 / -0 行である。署名も変えていない。
読者の追随の許可による追加のファイル変更は無い。

## 完了条件の確認

| 条件 | 結果 | コマンドと出力の行 |
|---|---|---|
| `expectations.md` の全行に試験の完全名がある | 停止時点の表には全行に完全名を記載した。ただし対象の全行の照合は未完了である | 表の内容は [expectations.md](expectations.md)。S1 以外の更新・全対応の検査は未実施 |
| S1 の `{cwd}` 版を足す | 追加済みだが失敗。受理の完了条件は未達 | 下記の完全名の実行で S1 の二行が E0519 |
| I1 の `"data/a"` 版を足す | 未追加・未実施（停止） | 該当コマンドなし |
| `--test scoped_calls` の失敗0 | **未達**。追加した一件が失敗 | 最終実行: `test result: FAILED. 61 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.27s` |

完全名ごとの実行（終了 101）:

```text
$ rtk proxy cargo test -p benitoite --test scoped_calls -- --exact file_io::u1_parameter_projection_follows_lean_entry
running 1 test
test file_io::u1_parameter_projection_follows_lean_entry ... FAILED
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 61 filtered out; finished in 0.29s
```

表の行の一覧は次のとおりである。失敗する二行を最後にまとめて報告するため、
表の四行とも検査へ到達する。拒否二行の結果が合わなければ同じ失敗一覧へ加える。

| 行名 | Lean から決めた期待 | 処理系の結果 |
|---|---|---|
| `S1 absolute parameter` | 受理 | E0519 unknownSource |
| `S1 cwd parameter` | 受理 | E0519 unknownSource |
| `local annotation is not a parameter source` | E0519 の拒否 | 期待どおり |
| `S11 top cannot acquire a narrow annotation` | E0401 の拒否 | 期待どおり |

失敗の出力に含まれた診断の notes は次のとおりである。

```text
S1 absolute parameter:
reason: unknownSource
requiredUpperBound: ["/data/**"]
knownUpperBound: Top (all targets)
source: no local provenance for the same successful checked value at this call

S1 cwd parameter:
reason: unknownSource
requiredUpperBound: ["{cwd}/data/**"]
knownUpperBound: Top (all targets)
source: no local provenance for the same successful checked value at this call
```

受理の二行は脱糖・独立 IR 検査へ未到達である。失敗した試験を成功済みとは扱わない。

## 局所の検査

| コマンド | 結果と出力 |
|---|---|
| `rtk proxy cargo test -p benitoite --test scoped_calls`（変更前、途中の検査） | 終了 0。`test result: ok. 61 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.73s` |
| `rtk proxy cargo build -p benitoite --all-targets` | 終了 0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.79s`` |
| `rtk proxy cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.89s`` |
| `rtk proxy cargo fmt --all -- --check` | 初回は新しい試験の整形差分で終了 1。`rtk proxy cargo fmt --all` の後の再確認は終了 0、cargo 本体の出力なし |
| `rtk proxy cargo test -p benitoite --lib`（最後の全件） | 終了 101。`test result: FAILED. 2048 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 101.47s`。失敗六件は下記の sandbox の既知の失敗のみ |
| `rtk proxy cargo test -p benitoite --test scoped_calls`（最後の全件） | 終了 101。`test result: FAILED. 61 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.27s`。失敗は追加した上記一件のみ |
| `rtk git diff --check` | 終了 0、出力なし |

lib 全件は計 2087 件である。`pipeline::tests::stages_fit_the_measured_stack_*` を
含め、下記六件以外の失敗は無かった。sandbox の既知の失敗の完全名と、出力に
含まれた原因は次のとおりである。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting

Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

golden の `network/` と実 HTTP 通信の試験は今回実行していない。他の統合ターゲットは
変更していないため、最後の統合試験は `scoped_calls` のみである。20 分を超えた
コマンドは無い。

大きな入力・深い再帰・長いリストの試験は追加していない。新しい試験は 0.29 秒で
あり、10 秒を超える長い試験にする必要は無い。gc-stress と heap-verify の実行は
未実施である。`check.sh --level work` は依頼の補足に従い取りまとめへ委ねた。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   通常の型検査入口で、元の関数引数の型から射影の範囲を選ぶ契約を守る。
   局所注釈だけの射影と Top から狭い型への代入の拒否も同じ表に置く。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   元の引数を局所由来の無い値と同じにして断る実装、起点付きの添字を落とす実装、
   逆に局所の注釈だけを所属の証拠として受ける実装で失敗する。今回、前二行の
   受理を断る現状を実際に再現した。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
   既存の `scope_acceptance_rejects_unknown_uncovered_pipe_and_implicit_widening` は
   同等の S1 入力を旧い拒否の期待で守るため、Lean の受理との差を捕まえない。
   本来は同じ入口の旧表を更新する作業だが、拒否行を減らさずに停止の根拠を
   残すため、既存の `check` を共有する一つの表として再現を置いた。停止の処置後は
   旧表と新表の S1 の期待を整理する必要があり、現状を完了した試験構成とはしない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**
   要しない。既存の `pipeline::check_text` と `pipeline::desugar_checked`、
   独立 IR 検査を用い、本番の差し込み口と公開範囲は変えていない。

試験は削除していない。本番の簡素化も無い。未知の注釈・誤った拡大を含む既存の
拒否行をすべて維持した。期待値を処理系から作らず、Lean の入口の定義を根拠にした。

## 共通の指示の 9 の grep

```text
$ git diff a2771fb7a8096a9c75a417cba799eff6c71dcff9 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
（出力なし。grep の終了状態 1）
```

`src/` は変更していないため、試験のモジュールの外の該当行も無い。

## 計画との差と申し送り

依頼の写しと `detail.md` 第5.0節・`units.md` の冒頭と R30.21 の節に、実質的な
食い違いは無かった。依頼の補足が変更した検査の分担を優先した。

S1 の受理を試験の期待の更新だけで満たすことはできなかった。本番の受理の接続の
担当を割り当て、Lean が区別する元の関数引数・新しい局所束縛・節の引数を、
処理系でも区別する方針が必要である。未知の注釈を一律に信用する変更では、同じ表の
拒否の契約が壊れる。

L1・L2・L4 は新の期待を「拒否（Lean も拒否）」とした。根拠は
`OpenScopeAccept.contextsExpr`、`ScopeLower.analyzeClauses`、`ScopeState.Run.enter`、
`ScopeAccept.acceptRange` である。Top へ明示に拡大して渡す既存の受理形は変更していない。
節についての当初の受理案と Lean の食い違いは、S1 の処理系側の不一致とは別である。

S1 の処置後に、I1 の `"data/a"` 版の追加、残りの対象の期待表、完全名ごとの確認、
失敗0の `scoped_calls` 全件と取りまとめの work 検査が必要である。今回の差分は
再現と停止記録であり、取り込み可能な完成版ではない。


## 続き（2026-11-18、取りまとめの訂正後）

本節より前は前のセッションの停止記録であり、受理の判断と未完了の記載も履歴として残す。
現在の結果は本節である。基準 B_WORK は変わらず
`a2771fb7a8096a9c75a417cba799eff6c71dcff9`、作業場所は `<repo>`、ブランチは
`m014/r30.21` である。git の書き込み操作はしていない。`private/AGENTS.md` は無かった。
`test-audit`・`japanese-tech-writing`・`rtk` の SKILL.md と、指定の共通指示・単位・
runtime-cases・R10b.37 の対応表・l50/k/connections を読んだ。本単位には署名変更がない。

### S1 の判断の訂正と計画との差

前の記録の「S1 の return を Lean が受理する」という判断は誤りである。
`tests/desugar_export/exchange.rs` の Return の腕が書き出す式は `.returnE` であり、
`OpenScopeAccept.contextsExpr` はその内側へ引数型の文脈を渡さない。`selectExpr` の
局所の型の取得に失敗するため、引数型による選択はない。`ScopeAccept.acceptOccurrence` →
`acceptCall` が使う `ScopeState.argIndex` は、由来のない入力を Top とし、非 Top の契約を
`unknownSource` で断る。起点付きの場合は `acceptOccurrence` の `absoluteRanges` でも
閉じた絶対範囲にできずに断る。従って、新の期待＝拒否（Lean も拒否）であり、
停止条件 (2) の不一致はなかった。絶対形・`{cwd}` 形とも E0519 と unknownSource を確かめた。

文の位置の `bind s <- Scope.pathInValue(path: path)` は別であり、元の引数型が
`selectExpr` に届く。この形は取りまとめが TODO-341 で扱い、この単位では試験にしない。
拒否を試験の期待として固定していない。S5 についても同じ扱いを expectations.md に書いた。

File の操作と Http.sendIn は、六つの必須の規則を登録する本番の表の対象外である。
`ScopeAccept.acceptCall` の `ruleAt = none` で追加の必須の判定を要求されないため、
return・分岐・ラムダ・引数内の IO は、それぞれ入力の型と効果の契約によって判断する。
補足にある `productionRules` の実際の定義場所は `Surface/ScopeSound.lean`、完全名は
`Benitoite.Release.Refinement.Surface.ScopeSound.productionRules` である。
`Surface/ScopeRules.lean` にあるのは `ScopeState.Rules.lookup` であり、コメントと対応表には
実際の定義名を書いた。依頼の共通指示・units.md の写しには、この点以外の実質的な
食い違いは見つからなかった。作業末の work を取りまとめが行う補足を優先した。

runtime-cases の受理の提案のうち、S2・S6・S7・S8 の非 Top の射影も、式の内側で
選択を得られないので Lean が拒否する。S3・I2・L2 の暗黙拡大・R2 の暗黙拡大・
R5 の暗黙拡大では、標準署名と交換の PathIn/RequestIn が `.opaque` であることを区別した。
`ScopeSignatures.pathIn`・`requestIn`、`CheckInferCertificates.leFuel`、
`CheckSubtyping.LeCertificate.check` は、異なる添字の opaque の暗黙変換を受けない。
`Ty.LeQ.scoped` の共変をそのまま適用することはできない。これらも新の期待＝拒否
（Lean も拒否）とし、受理を広げる本番の変更はしていない。

L1・L2・L4 の非 Top の節の射影・明示 API の拡大は、指定どおり E0519 のまま保った。
`OpenScopeAccept.contextsExpr` は `.handleE` の内側へ型の文脈を渡さず、
`ScopeLower.analyzeClauses` と `ScopeState.Run.enter` は空の局所の事実から始める。
Top の節を用いる受理の対照と保持値の実行は維持した。

今回の Lean の照合は実入口の定義の読解である。Lean の生成物はこの worktree に無く、
Lean のビルドと実行は未実施である。定理を実行して成功したと報告するものではない。
R6・R7 の Host・redirect・proxy の実送信の契約は Lean の IO 応答だけで保証されないので、
既存の実通信の試験へ対応させ、sandbox 外の担当として残した。

### 変えたファイル

| ファイル（リポジトリの根から） | 内容と理由 |
|---|---|
| `crates/benitoite/tests/scoped_calls/file_io.rs` | 前のセッションの S1 の表を訂正し、unknownSource も検査する。S2〜S11 の式位置・不透明型の拒否、I1 の絶対形・起点付き形、I2〜I5、同じ結果型の I7、callback・ADT・List・Reference・Lazy の IO の受理と拒否の対照、L2 の暗黙拡大の拒否を追加した。既存の五行の節の表には Lean の根拠を付け、拒否の行も期待も維持した。 |
| `crates/benitoite/tests/scoped_calls/http_io.rs` | 節の五行の unknownSource/Top の期待に Lean の根拠を付けた。R2・R5 の暗黙拡大の拒否、R3 の URL を変更した生の要求の拒否を追加した。保持値の既存試験では R4 の二種類の再検査と captured の不変性を観測し、既存の受理二行と拒否一行を維持した。 |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.21/expectations.md` | 前の記録の後に「続き」を追加し、S・I・L・R、U1 の7位置、D09 の5具体化行を完全名と Lean の根拠へ対応させた。 |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.21/results.md` | 前の記録の後にこの「続き」を追加した。 |

本番のコードと署名は変更していない。触るファイルの指定を越えた試験の変更も無い。
`vm_handlers`・`runtime_builtins` の既存試験は読み取りと個別の実行だけを行った。
B_WORK からの差分は本番 0 行、試験 +456 / -1 行である。削除した一行は保持値の
Boolean の条件を再検査の結果も含む形に延長したものであり、試験又は拒否の行の削除ではない。
試験件数は B_WORK の scoped_calls の 61 件から 68 件へ増えた。前のセッションの
S1 の一件を含めた七件の追加であり、この続きで新しく加えたのは六件である。

### 完了条件と行の一覧

| 完了条件 | 結果 | コマンド又は出力の行 |
|---|---|---|
| expectations.md の全行に試験の完全名がある | 済み。「続き」の55行を検査し、全行に完全名がある。前の記録の七行にも完全名がある | Python で Markdown のターゲット欄・完全名欄と個別実行の記録を照合: `続きの期待表: 55 行、完全名の記載なし 0 行、個別の成功記録なし（実通信を除く） 0 行` |
| I1 の `"data/a"` 版と S1 の `{cwd}` 版を足す | 済み。I1 は入力添字 `{root}/data/a` と宣言上限 `{root}/data/**` を分離し、S1 は Lean に従う拒否を確かめた | 下の `file_io::u1_io_indices_follow_input_before_widening` と `file_io::u1_parameter_projection_follows_lean_entry` は各 `test result: ok. 1 passed` |
| scoped_calls の失敗0 | 済み | 最後の全件のコマンドと出力は後の表に記録 |

追加又は変更した表の行は次のとおりである。全ての入力と Lean の定義名は試験の
コメントと expectations.md にあり、受理の行は独立 IR 検査も通る。

| 試験の完全名 | 行の一覧 |
|---|---|
| `file_io::u1_parameter_projection_follows_lean_entry` | S1 absolute parameter、S1 cwd parameter、local annotation is not a parameter source、S11 top cannot acquire a narrow annotation（四行、全て拒否） |
| `file_io::u1_expression_positions_follow_lean_entry` | S2 nested keep result、S3 covariant return、S4 narrowing return、S6 list element、S7 pipe、S8 interpolation、S9 public Top result、S10 string is not PathIn、S11 Top return（九行、全て拒否） |
| `file_io::u1_io_indices_follow_input_before_widening` | I1 absolute、I1 based data/a、I2 stored wide、I3 Top input、I4 annotated function value、I5 inferred function value（六行、受理四・拒否二） |
| `file_io::u1_stored_io_inputs_keep_their_contract` | callback、ADT、List、Reference、Lazy。各位置について同じ `/data/a` の受理と、許容効果だけを `/other/a` に替えた拒否（十行、受理五・拒否五） |
| `file_io::u1_incomparable_function_inputs_are_rejected` | 同じラベル path・Result[String, IOError]・File.Read を持ち、入力だけが /left/a と /right/a である二関数の合流の拒否（一行） |
| `file_io::u1_path_clause_implicit_widening_is_rejected` | L2 の節の保存位置の暗黙拡大の拒否（一行） |
| `file_io::file_handler_clause_projection_and_widen_require_local_facts_for_non_top` | 非 Top の射影・明示拡大の unknownSource、Top の射影・明示拡大の受理、Top から狭い明示拡大の unknownSource（既存五行を維持） |
| `http_io::http_handler_clause_projection_and_widen_require_local_facts_for_non_top` | 非 Top の射影・明示拡大の unknownSource、Top の射影・明示拡大の受理、Top から狭い明示拡大の unknownSource（既存五行を維持） |
| `http_io::u1_request_implicit_widening_is_rejected` | R2 の節の保存位置、R5 の関数の返却位置における暗黙拡大の拒否（二行） |
| `http_io::request_in_without_request_is_rejected` | 既存の RequestIn・CheckedEndpoint・PathIn・ClientRequest の四行を維持し、射影して URL を変えた ClientRequest を sendIn へ直接渡す拒否を一行追加 |
| `http_io::http_handler_clause_sees_same_request` | Top の直接射影・Top の拡大後の射影の受理二行、非 Top への拡大の拒否一行を維持。受理行に R4 の元の範囲で Error・新しい範囲で Ok と、元の captured の全欄の不変性の観測を追加 |

I2 は一次位置が初期化の `path` である E0401 を要求し、失敗した初期化の後に生じる
IO の診断の数は固定していない。S9 は同じソースの公開関数 hide に Top を渡して、
公開結果を狭める位置だけを検査した。別モジュールの読み込みの新規試験ではない。
I7 は runtime-cases が未固定としていた入力を、同じ結果型・ラベル・効果を持つ二関数に
具体化した。関数型の入力契約の不一致の E0401 を求め、結果型の不一致で代用していない。

### 完全名ごとの個別実行

次の全22件は、各々独立したコマンドで実行し、成功一件を確認した。コマンドは
`<repo>` で実行し、各々20分の上限を付けた。`rtk proxy python3` から subprocess で
下記の cargo のコマンドを変更せずに実行し、stdout と stderr を一緒に記録した。

```text
$ cargo test -p benitoite --test scoped_calls -- --exact file_io::u1_parameter_projection_follows_lean_entry
running 1 test
test file_io::u1_parameter_projection_follows_lean_entry ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.29s
```

```text
$ cargo test -p benitoite --test scoped_calls -- --exact file_io::u1_expression_positions_follow_lean_entry
running 1 test
test file_io::u1_expression_positions_follow_lean_entry ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.82s
```

```text
$ cargo test -p benitoite --test scoped_calls -- --exact file_io::u1_io_indices_follow_input_before_widening
running 1 test
test file_io::u1_io_indices_follow_input_before_widening ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.42s
```

```text
$ cargo test -p benitoite --test scoped_calls -- --exact file_io::u1_stored_io_inputs_keep_their_contract
running 1 test
test file_io::u1_stored_io_inputs_keep_their_contract ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.68s
```

```text
$ cargo test -p benitoite --test scoped_calls -- --exact file_io::u1_incomparable_function_inputs_are_rejected
running 1 test
test file_io::u1_incomparable_function_inputs_are_rejected ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.07s
```

```text
$ cargo test -p benitoite --test scoped_calls -- --exact file_io::u1_path_clause_implicit_widening_is_rejected
running 1 test
test file_io::u1_path_clause_implicit_widening_is_rejected ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.07s
```

```text
$ cargo test -p benitoite --test scoped_calls -- --exact file_io::file_single_target_signatures_follow_inputs_and_expected_function_inputs
running 1 test
test file_io::file_single_target_signatures_follow_inputs_and_expected_function_inputs ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 1.70s
```

```text
$ cargo test -p benitoite --test scoped_calls -- --exact file_io::file_io_constraints_choose_check_indices_and_top_cannot_be_narrowed_afterward
running 1 test
test file_io::file_io_constraints_choose_check_indices_and_top_cannot_be_narrowed_afterward ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.35s
```

```text
$ cargo test -p benitoite --test scoped_calls -- --exact file_io::file_handler_clause_projection_and_widen_require_local_facts_for_non_top
running 1 test
test file_io::file_handler_clause_projection_and_widen_require_local_facts_for_non_top ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.53s
```

```text
$ cargo test -p benitoite --test scoped_calls -- --exact file_io::based_effect_covers_at_value
running 1 test
test file_io::based_effect_covers_at_value ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.27s
```

```text
$ cargo test -p benitoite --test scoped_calls -- --exact file_io::at_value_reads_and_writes_same_target
running 1 test
test file_io::at_value_reads_and_writes_same_target ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.65s
```

```text
$ cargo test -p benitoite --test scoped_calls -- --exact http_io::http_handler_clause_projection_and_widen_require_local_facts_for_non_top
running 1 test
test http_io::http_handler_clause_projection_and_widen_require_local_facts_for_non_top ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.62s
```

```text
$ cargo test -p benitoite --test scoped_calls -- --exact http_io::u1_request_implicit_widening_is_rejected
running 1 test
test http_io::u1_request_implicit_widening_is_rejected ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.23s
```

```text
$ cargo test -p benitoite --test scoped_calls -- --exact http_io::request_in_without_request_is_rejected
running 1 test
test http_io::request_in_without_request_is_rejected ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.59s
```

```text
$ cargo test -p benitoite --test scoped_calls -- --exact http_io::http_handler_clause_sees_same_request
running 1 test
test http_io::http_handler_clause_sees_same_request ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.55s
```

```text
$ cargo test -p benitoite --test scoped_calls -- --exact http_io::http_io_constraints_choose_check_index_and_top_cannot_be_narrowed_afterward
running 1 test
test http_io::http_io_constraints_choose_check_index_and_top_cannot_be_narrowed_afterward ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.52s
```

```text
$ cargo test -p benitoite --test scoped_calls -- --exact scope_acceptance_rejects_unknown_uncovered_pipe_and_implicit_widening
running 1 test
test scope_acceptance_rejects_unknown_uncovered_pipe_and_implicit_widening ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.44s
```

```text
$ cargo test -p benitoite --test scoped_calls -- --exact accepted_calls_keep_non_top_ranges_and_widen_uses_the_return_annotation
running 1 test
test accepted_calls_keep_non_top_ranges_and_widen_uses_the_return_annotation ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.22s
```

```text
$ cargo test -p benitoite --test runtime_builtins -- --exact scope_path_in_checks_static_membership_and_widen_preserves_the_object
running 1 test
test scope_path_in_checks_static_membership_and_widen_preserves_the_object ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 30 filtered out; finished in 0.00s
```

```text
$ cargo test -p benitoite --test runtime_builtins -- --exact request_in_survives_widen_and_projection
running 1 test
test request_in_survives_widen_and_projection ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 30 filtered out; finished in 0.00s
```

```text
$ cargo test -p benitoite --test runtime_builtins -- --exact scoped_widen_calls_round_trip_through_both_evaluators
running 1 test
test scoped_widen_calls_round_trip_through_both_evaluators ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 30 filtered out; finished in 0.56s
```

```text
$ cargo test -p benitoite --test vm_handlers -- --exact at_value_through_handler_clause_is_same
running 1 test
test at_value_through_handler_clause_is_same ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 8 filtered out; finished in 0.71s
```

### 最後の局所検査

検査は build・clippy・fmt の後、lib 全件、最後に変更した統合ターゲット scoped_calls の
全件を一度ずつ実行した。今回触った統合ターゲットは scoped_calls だけである。
他のターゲットの既存試験の個別実行は前節のとおりである。

| コマンド | 終了状態 | 出力の行 |
|---|---|---|
| `cargo build -p benitoite --all-targets` | 0 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.09s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.53s` |
| `cargo fmt --all -- --check` | 0 | 出力なし |
| `cargo test -p benitoite --lib` | 101 | `test result: FAILED. 2048 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 100.35s` |
| `cargo test -p benitoite --test scoped_calls` | 0 | `test result: ok. 68 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.17s` |

lib は合計2,087件であり、失敗は sandbox の既知の失敗の六件だけだった。
HTTP の試験以外の lib の失敗は0である。六件の完全名は次のとおりである。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

失敗の出力に含まれた原因は次のとおりである。

```text
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

sandbox 外での R6・R7 の三件（l32_http_client の完全名は expectations.md に記載）と
network の golden は未実施である。これらを今回の成功件数に含めていない。
`check.sh --level work` は依頼の補足どおり取りまとめに委ねた。
一つのコマンドが20分を超えることはなかった。

途中の scoped_calls 全件では、追加した試験の作成中に失敗を検出した。結果は
`62 passed; 2 failed`、`63 passed; 1 failed`、`67 passed; 1 failed`、整形前の最終で
`68 passed; 0 failed` であった。初めの二件は S3・I2 の opaque と scoped の取り違えと
I3 に必須の判定の理由を課した誤りであり、実装に合わせずに Lean の標準署名と実入口を
読み直して訂正した。次の一件は新しい List の試験の `.._` という構文の誤りで、
既存の正しい rest の構文 `..` に直した。いずれも本番の変更はなく、最後の二つの表の
期待は前に記した Lean の定義を根拠とする。作成途中の失敗を成功済みとは数えていない。

整形は `cargo fmt --all` を一度実行し、その後の `cargo fmt --all -- --check` が終了0だった。
足した最大の試験の個別実行は0.82秒、変更した HTTP の保持値の試験は0.55秒であり、
10秒を超える新しい試験はない。大きな入力・深い入れ子・長いリストは足していない。
従って長い試験への分類と gc-stress の入力サイズの引き下げの対象はない。
features による gc-stress・heap-verify の全件は未実施である。既存の保持値の試験は
HeapConfig.stress = true の両 VM で実行した。

### test-audit の作成時の関門（続きの回答）

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   型検査の公開入口で、文の位置と return 等の式の内側を区別する実際の Lean の受理、
   範囲付きの opaque の不変性、IO の入力型からの添字選択、節と格納値の契約を守る。
   R4 の実行では、変更した要求を再検査しても元の captured が変わらないことを守る。
   受理の行は脱糖と独立 IR 検査も通し、保持要求は両 VM と強制 GC の境界で観測する。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   returnE や一般の引数の内側へ引数型の信用を広げる、未知の局所注釈を信用する、
   opaque の添字を暗黙に広げる、許容効果から IO の入力添字を逆算する、
   相対形を絶対形へ置き換える、callback・格納値から型の範囲を落とす、
   生の ClientRequest を RequestIn と同一視する、再検査で古い要求を変更する実装で
   失敗する。元からの未知の注釈と誤った拡大の拒否も残した。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
   既存の S1 の拒否は絶対形だけで、起点付きの契約を守らない。既存の IO の署名の表は
   入力と許容効果が同じ範囲なので、I1 の狭い入力が広い許容効果に引きずられる退行を
   捕まえない。格納位置の表は各位置で同じ IO の入力を保ち、同じ表に誤った許容効果の
   拒否を置いた。R4 は既存の保持要求の試験へ再検査の観測を加え、R3 は既存の
   不透明型の区別の試験へ行を足した。raw の same_object と VM の保持値の既存試験を
   新しく複製せず、対応表で再利用した。既存の check と accepted の準備を共用した。
   前のセッションの S1 の絶対形は既存の拒否表と重なるが、前の入力を残す依頼に従って
   起点付き・局所注釈・誤った狭めとの表の一行として維持した。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**
   要しない。既存の pipeline の検査・脱糖・コンパイル・実行、独立 IR の検査、
   公開の型検査の結果と診断を用い、本番の型・API・差し込み口は変えていない。
   試験の値を生成するために処理系の中の段をテストダブルで置き換えていない。

試験は削除していない。ignore の追加も拒否行の削減もない。本番の簡素化はない。
U1 の Core の共変の定理をソースの opaque の受理へ広げないため、実入口を根拠にする
拒否を維持した。受理行を追加した IO と格納位置の表には拒否の行も置いた。

### 共通の指示の9の grep（続き）

```text
$ git diff a2771fb7a8096a9c75a417cba799eff6c71dcff9 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
（出力なし。grep の終了状態1）
```

`src/` を変えていないため、試験のモジュールの外の該当行もない。
`git diff --check` は終了0、出力なしだった。expectations.md の55行の照合では、
完全名の記載なし0行、実通信以外で個別の成功記録なし0行だった。改造の文書には
手元の絶対パスを書いていない。

### 取りまとめへの申し送り

本単位の三つの完了条件は満たした。新しい規則・署名・本番のコードの変更はない。
前の停止の根拠は訂正済みであり、取り込み可能な試験と記録になった。

- S5 の文の位置の直接射影は TODO-341 の担当に委ねる。この単位の拒否として固定しない。
- S1・S2・S6〜S8、非 Top の L1・L2・L4・R1・R2、S3・I2 などの暗黙拡大は、
  runtime-cases の当初の受理の提案と Lean の実入口の判定が異なる。expectations.md の
  「続き」に個別の完全名と定義名を記録した。元の提案を理由に処理系の受理を広げない。
- R6・R7 の実通信三件と network の golden、lib の既知の HTTP の六件は sandbox 外で
  取りまとめが確認する。今回の未実施と既知の失敗を成功件数に含めない。
- 作業末の work は補足どおり取りまとめが実行する。本担当は指定の局所検査を終えた。
- Lean の生成物がないため実入口の新しい Lean の再現入力の実行は未実施であり、
  今回の対応は定義の読解を根拠としている。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。本番のコードは変わっていない。前のセッションの S1 の受理の読みは、`return` が `returnE` として書き出され `OpenScopeAccept.contextsExpr` の選択の外になることを欠いていたので、続きで拒否（Lean も拒否）へ訂正した。文の位置の直接の呼び出しで Lean が受理し処理系が断る差は docs/todo の TODO-341 に登録した。sandbox の外で `scripts/check.sh --level work --base a2771fb7a8096a9c75a417cba799eff6c71dcff9 --test scoped_calls --test l32_http_client`（lib の全件・二つの統合テスト・clippy・fmt ほか）を走らせ、終了 0、外側 153 秒だった。lib は 2,054 件成功（sandbox で落ちた HTTP の6件を含む）、`l32_http_client` は 15 件成功（R6・R7 の実通信の三件 `send_in_matches_effective_endpoint_and_explicit_host`・`send_in_returns_redirects_without_connecting_to_location`・`send_in_ignores_proxy_environment` を含む）、`scoped_calls` は 68 件成功だった。
