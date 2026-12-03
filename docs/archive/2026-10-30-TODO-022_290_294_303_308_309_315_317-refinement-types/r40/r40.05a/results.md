# R40.05a の実装結果

2026-11-19。基準 B_WORK は `4dca0de06f9188ce7969aec84796d83f70898aed`、ブランチは `m014/r40.05a` である。git の書き込み操作は行っていない。コマンドの作業ディレクトリは `<repo>` である。取りまとめの続きの依頼を受け、初回の記録を以下の結果へ更新した。

## 結果と変更したファイル

**整数の生成器は完全署名で成立した。List と String は空リテラル `[]` の長さの義務だけが残り、長さ0の List を引数として受け取る補助の形は成立した。** 縮小器のアダプタ、区間の整数・長さの List・文字数の String へのアダプタの適用、Gen の共変と Shrinker の不変も確認した。

初回の「比較の枝だけでは整数生成器が成立しない」という結論は、文の分岐で書いた形には当てはまらなかった。取りまとめの指示に従い、条件の比較を一つずつにし、文の if と return を使い、ラムダの戻り値を明示した。Result の各腕でも return を明示し、Gen と Pair の取出しは構成子のパターンで行った。完全署名の引数・戻り値は変更していない。

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/tests/property_library.rs` | 新規試験 `refined_generator_shapes_typecheck` を21行の表へ更新した。試験用の精密な append・length・fromCharacters の宣言、三つの生成器と縮小器、空の初期値を分けた補助の形、条件分岐・契約・変性の対照を検査する。 |
| `r40/r40.05a/results.md` | 本記録。完了条件、後の単位への依存、Lean の実入口の読解、検査の証拠を更新した。 |

本番のコードの差分は0行、試験は基準版から474行追加・0行削除である。指定外のファイルと、基準版にある既存の試験・期待・除外は変更していない。初回に追加した試験の入力と期待の更新は、今回の依頼による書直しであり、同じ入力の誤りを成功と数え直したものではない。

[前の R40.06b](../r40.06b/results.md)・[R40.06c](../r40.06c/results.md)・[R40.06d](../r40.06d/results.md) の結果は初回の作業前に読んだ。`private/AGENTS.md` はこの worktree に存在しなかった。`units.md` の当該節には (a)〜(f) の記号はないため、続きの依頼の六項目を以下の表の対応で記録する。J-R40-7 は案 B、J-R40-18 と J-R40-5 は案 A を採る。

## 完了条件 (a)〜(f) と後の単位

全行は後掲の完全名の個別実行で確認した。受理の行はエラー0件、拒否の行は指定した診断の件数とコードを要求する。`RejectAt` の行では当該関数内の指定した式の一次位置も要求し、関係のない失敗で代用しない。試験全体の成功を、未実装の `[]` の義務の成功とは数えない。

| 項目 | 現在の結果と出力の行 | 残る条件・後の単位 |
|---|---|---|
| (a) 区間の整数 | `integer body: 0 error(s)`。第2.6節の完全署名で受理。単独の `scalar clamp: 0 error(s)` も受理。 | 追加の標準の精密な契約は不要。`low <= high` の文の枝で Gen を構築し、ラムダの Pair の戻り値を明示する。`low = high` と `high` が最大値の枝を分け、`high < 9223372036854775807` の枝だけで `high + 1` を評価する。乱数に篩は足さず、`low <= r` と `r <= high` の入れ子の枝だけで r を返し、それ以外は端点を返す。 |
| (b) 長さの List | `list body: 1 error(s)`。拒否は `bind empty: List[T]{xs \| List.length(xs) = 0} <- []` の `[]` にある E0474 の1件だけ。`list body with supplied empty seed: 0 error(s)`。 | 精密な append は R40.07、空リテラルの長さは J-R40-5 の R40.15（Lean の先行確認は R40-L.07）。今回の補助の形は正しい長さ0の入力を引数で受けるもので、篩のない `[]` を0と仮定しない。 |
| (c) 文字数の String | `string body: 1 error(s)`。依存先の List の上記 `[]` の1件だけで、String 本体に追加の診断はない。`string body with supplied empty seed: 0 error(s)`。 | (b) に加え、精密な fromCharacters は R40.37（R40-L.12a・.12b）。試験用の精密な宣言で、文字の List を String に変換する全体を確認した。最小本体の文字の生成は公開の `Property.constant('a')` である。 |
| (d) 篩付きの縮小器のアダプタ | `shrinker adapter: 0 error(s)`。`refineShrinker[A, B]` の完全署名と、整数区間・List の長さ・String の文字数を参照する三つの適用を受理。 | narrow は篩付きの結果を明示して Refinement.check を呼び、widen は篩を外す恒等の関数である。Done と Skip を保ち、候補の Ok だけを Yield、Error は Skip とする。生成器に引き直しの繰返しを追加していない。 |
| (e) Gen の共変 | `Gen covariance: 0 error(s)`。篩付きの生成器を旧の `Gen[Integer]` の引数へ渡して受理。 | Gen の共変を、値が篩を満たす根拠の代用にはしない。 |
| (f) Shrinker が共変でないこと・P3 の行12 | `Shrinker invariance: 1 error(s)` と `Shrinker dependent invariance: 1 error(s)`。どちらも E0401 の1件だけ。 | `candidates(value: T) -> ShrinkStep[T]` の T は引数と結果の両方にあり不変。前の引数 minimum のスロットを参照する篩を置く行も、通常の縮小器としては渡せない。 |

(b) の補助の形は `listOfLengthFromEmpty`、(c) は `stringOfLengthFromEmpty` という別の関数名であり、指定された完全署名の引数を増やしたものではない。通常の完全署名を持つ形の拒否も表に残す。累積は `acc: List[T]{a | List.length(a) = k}` を保ち、`k <= n` と `n <= k` の入れ子で終了を示し、精密な append で `k + 1` へ進む。

`List.length` の戻り値と測度の関係は独立に対照した。`precise length observation: 0 error(s)` は試験用の `Integer{r | r = List.length(xs)}` の宣言で受理し、`ordinary length observation: 1 error(s)` は現在の通常の List.length で E0474 となる。処理系の宣言の変更は R40.01b、Lean は取りまとめから R40-L.03a 済みとの連絡を受けている。ただしこの B_WORK のファイルでは、p262 は `source9 = StandardListResponse.table signatureBase` の通常の Integer の行を参照しており、その取り込みはこの worktree にまだ現れていない。試験用の宣言はその進捗の代用ではなく、契約を使う側の確認である。

今回の k を持つ再帰では、List.length の**呼出しの結果**を使わず、引数の篩と整数 k の比較を使う。このため精密な length は、この形の追加の起動条件ではない。長さの測度を篩に書くことと、List.length の呼出しの結果に測度との一致を持たせることを分ける。初回の記録で空 List の事実を R40.01b とした箇所は誤りであり、J-R40-5 の R40.15 が対応する。

精密な契約そのものにも対照を置いた。`precise append step: 0 error(s)` / `ordinary append step: 1 error(s)`、`precise character conversion: 0 error(s)` / `ordinary character conversion: 1 error(s)` であり、通常の宣言の拒否はともに E0474 である。将来の契約を宣言しただけで本体の検査を外すことはしていない。

## Lean の実入口での分岐と return の読解

ここで S は `formal/Benitoite/Release/Refinement/Surface/`、L はその親ディレクトリを指す。Lean の実行・ビルドはしていない。以下はファイルを読んだ判定であり、`#guard` の実行の証拠ではない。

実入口は `S/CheckAccept.lean:16` の `checkProgramAccepted` である。`CheckTables.checkProgram` → `checkPreparedProgram` → `CheckDeclarations.checkDef` → `bodyResult` と進み、依存列の引数を束縛した文脈で `CheckInfer.inferBlockExpected` を呼ぶ。`bodyResult` は返された guide を `Check.checkBlockAt` で再検査し、推論が値を返しただけでは受理しない。型付けが成功した後も `acceptProgram` が全定義を検査する。この表の純粋な整数の例には範囲を要求する外部操作・At の記録・開いた範囲の選択がないので、追加の必須の範囲の判定は生じない。

### 比較の精密な行を実際に使う条件

`operatorRelations := true` は、**opPrim が返した行の署名**を読み、オペランドを related で束縛して結果の層を閉じる候補を選ぶ。通常の primitive 名を `.refined` 名へ変える機能ではない。

L の `StandardModelSignatures.lean` の p405・p406・p408 は、それぞれ `%Integer.less.refined`・`%Integer.lessOrEqual.refined`・`%Integer.greaterOrEqual.refined` である。provider は `StandardOperatorPrecision.table signatureBase`、signature は `StandardOperatorPrecision.Entry.signature` の対応する行である。同ファイルの p039・p041 は通常の `%Integer.greaterOrEqual`・`%Integer.lessOrEqual` であり、provider の `source19 = StandardOrderResponse.table signatureBase` とその signature は通常の Boolean を返す。精密な比較行の `Entry.predicate` は「結果が true と比較が成り立つことの同値」を持つ。

現在の交換の出力元も読んだ。`tests/desugar_export/exchange.rs::operators` は `table::OPERATORS` の通常名を出し、`formal/Benitoite/Exchange/Convert.lean::makeOpPrim` は渡された名前をそのまま選ぶ。`CanonicalNames.primitiveName` に通常の Integer の比較を精密名へ変える対応はない。従って、「精密な行が合成表にあるから、現在の交換入力でも同じ形を受理する」とは言えない。次の表では、この二つの入口の構成を明示して分ける。

| 入力の形 | 処理系の今回の結果 | 精密な比較行を opPrim に指定した S の実入口（読解） | 現在の交換が出す通常の比較行（読解） | 根拠 |
|---|---|---|---|---|
| `if low <= x and x <= high then return x` | `conjunction condition: 1 error(s)`、E0474 | 不受理 | 不受理 | `.and`（CheckInfer:490）は右辺の評価には左辺の真の事実を渡すが、結果の型は `.base .boolean`。その後の `branchFacts` に二つの比較の関係を渡さず、return の x の篩を示せない。 |
| `return if x >= 0 then x else 0 end if` | `if expression: 1 error(s)`、E0474 | 受理する形。処理系が少なく受理する差 | 不受理 | `.ite`（516）の真偽ごとの `branchFacts` と `exprAs` が各枝へ結果の篩を渡す。真の枝は x の非負、偽の枝は定数0から示せる。通常の比較行では Bool の層がない。 |
| 上と同じ正の枝に続く `else if x < 0 then 0 else 0` | `else if expression: 1 error(s)`、E0474 | 受理する形。処理系が少なく受理する差 | 不受理 | `.elseIf`（528）も真偽の枝を別の事実で検査し、`exprAs` は no 側の式へも期待型を渡す。 |
| `if x < 0 then return 0 end if` の後の `return x` | `negative fact after early return: 1 error(s)`、E0474 | 不受理 | 不受理 | `.ifOnly`（540）は真の枝だけを検査する。`.seq`（784）と期待型版の `.seq`（1132）は後続の文を元の Φ で検査し、否定を足さない。 |
| 入れ子の正の比較の文の中で `return x`、他では契約内の端点を返す | `scalar clamp: 0 error(s)` | 受理する形 | 通常行だけでは x の枝の事実を得られず、不受理 | `.ifOnly` の内側の returnE は真の枝の事実を読める。 |
| `if x >= 0 then return x end if` の後の `return 0` | `positive early return: 0 error(s)` | 受理する形 | 通常行だけでは x の枝の事実を得られず、不受理 | 後続へ否定を渡す必要がなく、正の枝の中だけで非負を示せばよい。 |

この判定は核の `HasType` の導出だけを根拠にしていない。`branchFacts`（195）は Bool の篩の層を内側から読み、真偽を代入した述語を `logicProof` で再検査する。精密な比較の真の枝には比較との同値の層があり、`CheckPropositional.candidate` の命題の分解から必要な非負を取り出せる。`.and` の結果にはその層がない。`returnE`（555）は Position に応じて `E_ReturnTail` / `E_ReturnOther` を選ぶが、どちらでもまず同じ R への coerceExpr を要求し、後続の文へ到達しないという事実を作らない。

if の式の枝については、`returnE` → `coerceExpr`（91）→ `.ite` / `.elseIf` の `exprAs` → `coerceBlock`（125）→ 各枝の `blockAs` / `E_Refine` までを読んだ。型の合流でいったん通常の Integer を選んでも、外側の期待する篩を枝へ戻す経路がある。coerceExpr の `exprAs` は型の一致だけで済まない場合に使われ、枝内の Φ で証明書を構築する。

候補の後戻りも確認した。`Certificates` の既定は `bindingMode := related`・`closeValues := true`・`operatorRelations := true`。`inferBlockExpectedCandidates`（1154）は `CheckOuterValues.preferClosing` を通じて、優先の候補、`closeValues := false`、`ordinary` を試す。外側の `inferBlockExpected`（1163）は `CheckValueBinding.preferChecked` で `operatorRelations := false` の候補にも戻る。`inferExprCandidates`・`inferBlockCandidates` にも同じ構造がある。各候補は `checkBlockAt` / `checkExprAt` の true を要求し、最後の bodyResult でも再検査する。

精密な比較行を選ぶ if の式の受理候補は、この再検査を通る枝別の証明書を構成できるため、通常の候補が失敗しても受理の候補を捨てない。一方、`.and` の通常の Boolean と `.seq` の元の Φ という構造はどの後戻り候補でも変わらないので、後戻りを挙げただけでは論理積と早い return 後の否定の不受理を受理に変えられない。また、通常の比較行を選んだ入口には、後戻りで精密名へ切り替える経路はない。

この単位は処理系の受理規則と交換の出力を変更していない。精密行を実際に指定した S の入口に対する if の式の差は、処理系が少なく受理する差であり、P1 の受理の上限を広げる変更ではない。現在の交換の演算子表との接続は別の確認事項として取りまとめへ申し送る。

## 完全名の存在と最終の検査の証拠

存在の確認と成功の確認を分け、続きの作業の最終の入力で以下を実行した。

```text
cargo test -p benitoite --test property_library -- --list
refined_generator_shapes_typecheck: test
18 tests, 0 benchmarks
exit: 0
```

```text
cargo test -p benitoite --lib -- --list
2119 tests, 0 benchmarks
exit: 0
```

```text
cargo test -p benitoite --test property_library -- --exact refined_generator_shapes_typecheck --nocapture
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s

running 1 test
scalar clamp: 0 error(s)
integer body: 0 error(s)
list body: 1 error(s)
string body: 1 error(s)
list body with supplied empty seed: 0 error(s)
string body with supplied empty seed: 0 error(s)
precise length observation: 0 error(s)
ordinary length observation: 1 error(s)
conjunction condition: 1 error(s)
if expression: 1 error(s)
else if expression: 1 error(s)
positive early return: 0 error(s)
negative fact after early return: 1 error(s)
precise append step: 0 error(s)
ordinary append step: 1 error(s)
precise character conversion: 0 error(s)
ordinary character conversion: 1 error(s)
shrinker adapter: 0 error(s)
Gen covariance: 0 error(s)
Shrinker invariance: 1 error(s)
Shrinker dependent invariance: 1 error(s)
test refined_generator_shapes_typecheck ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 17 filtered out; finished in 3.85s
exit: 0
```

個別実行は3.85秒であり、10秒を超える新規の長い試験ではない。深い値や長いリストを実行時に作る試験ではないため、gc-stress 用の大きさの切替えは追加していない。

```text
cargo test -p benitoite --test property_library -- --nocapture
running 18 tests
test refined_generator_shapes_typecheck ... ok
test result: ok. 16 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 8.38s
exit: 0
```

2件の除外は既存の長い試験である。続きの最初の書直しでは、整数のラムダに E0474 が1件残り、全件が15件成功・1件失敗・2件除外となった。ラムダの戻り値を明示すると整数が通り、構成子のパターンと各腕の return で List と String の診断を `[]` の1件へ絞れた。最終の表はこの書直し後の入力である。

Cargo の検査は `rtk proxy` 経由で出力を加工せず、各コマンドに1200秒の上限を指定した。上限に達したものはない。書直し後に `cargo fmt --all` を実行してから以下の最終検査を行った。

```text
cargo build -p benitoite --all-targets
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.10s
exit: 0
```

```text
cargo clippy -p benitoite --all-targets -- -D warnings
Checking benitoite v0.0.13 (<repo>/crates/benitoite)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.49s
exit: 0
```

```text
cargo fmt --all -- --check

exit: 0
```

続きの作業でも、局所の検査の最後に lib 全件を一度実行した。成功2,080件・sandbox の既知の失敗6件・既存の除外33件である。初回の実行と R40.06d の結果から件数は変わっていない。終了101を全件の成功とは数えていない。

```text
cargo test -p benitoite --lib
running 2119 tests
test result: FAILED. 2080 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 117.29s
exit: 101
```

**sandbox の既知の失敗**は次の6件だけであり、その他の失敗はない。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

前の4件は `Failure { kind: 7, reason: "Operation not permitted (os error 1)" }`、後の2件は `Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }` によるソケット操作の拒否である。所要時間は117.29秒であった。初回の最後の lib 全件（2,080件成功・同じ既知の6件失敗・33件除外、100.18秒）とは別の、今回の最終入力の記録である。


## test-audit の四つの問い

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

完全署名から篩付きの生成器と縮小器を組み立てる型付け、未実装の空リテラルの事実の拒否、精密な契約の利用、Gen の共変と Shrinker の不変を守る。分岐の三つの形は、既存の実入口が使える事実と、処理系が少なく受理する形を区別する。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

乱数の結果に根拠のない篩を付ける、空 List の義務を消す、精密な append・length・fromCharacters の利用側で依存する篩を失う、Shrinker を共変として受ける変更で表の対照が失敗する。正の枝の事実を使う形まで拒否する退行も捕まえる。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

既存の property_library は篩のない公開関数を実行し、この完全署名を使わない。変性の単体試験は宣言の推論を守るが、この API で篩付きの値を渡す境界は通らない。一つの表の準備を共有し、精密な宣言と通常の宣言だけを変える対照を置いた。空の初期値は正しい篩の引数を持つ別名の補助へ分け、元の完全署名の拒否を残した。拒否の一次位置と件数も要求し、別の失敗で代用しない。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

要しない。既存の公開の load_program・resolve・typecheck と ModuleFs を使い、本番の API・フラグ・型検査の中身を増やしていない。試験用の精密な宣言は今回明示された予定の契約の入力であり、型検査を差し替えるものではない。長さ0の引数を受ける補助にも、その引数の篩を正しく要求する。

## P1 と作業末の grep

Property・Random の行は `StandardModelSignatures.lean`・`StandardModelDeclarations.lean`・`PublicNames.lean` になく、Property の本体は通常の型検査で扱う。乱数の精密な契約を仮定していない。型検査は既存の公開の `StdlibBodies::All` の入口を使う。

append は `StandardHeadTail.appendSignature` と、p255 の provider `source0 = StandardHeadTail.builtins`・signature の参照先まで確認した。fromCharacters の p309 はこの worktree では通常の `source5` の行なので、試験用の精密な宣言を現在の実入口が精密になった証拠には数えない。Refinement.check の p392 は checkProvider・RefinementCheck.signature を読み、narrow の結果だけに篩を要求する。Shrinker は StandardVariance.constructors・metadata と CheckVariance.ty / TypeArgsLe の不変の条件を読んで期待を決めた。

```sh
git diff 4dca0de06f9188ce7969aec84796d83f70898aed -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行・grep の終了値1である。対象の本番のディレクトリの差分自体が0バイトであり、試験外の該当行は0である。事実や義務を落とす本番の処理は追加していない。試験の `.filter` は、Internal を別に拒否した後で全エラーを抽出するためだけであり、義務を捨てる処理ではない。縮小器の Error を Skip へ変えるのは契約どおりであり、Yield する値は narrow の Ok の値だけである。

`git diff --check` は出力なし・終了値0であった。

## 計画からのずれと申し送り

(a)・(d)・(e)・(f) は上記の書直した形で成立した。(b)・(c) は現在の `[]` の義務だけが未成立である。長さ0の入力を受ける補助の形を、実際の空リテラルを作れた証拠には数えない。R40.07・R40.15 の後に通常の List の入口を、さらに R40.37 の後に String の入口を、実際の標準のソースで確認する必要がある。length の呼出しから測度との等号を得る形を採るなら、R40.01b の宣言の取り込みも必要になる。

比較の三つの形を、すべて「Lean は受理する差」とまとめない。論理積の条件と早い return 後の否定は、読んだ S の実入口でも事実が足りない。if の式（else if を含む）については、精密な比較行を実際に指定した入口で枝別の受理の経路があり、現在の処理系が少なく受理する。現在の交換の通常の演算子表との接続は、取りまとめが確認・判断する事項として残す。この単位では処理系・Lean・交換の出力を直していない。

最小本体では、Integer の最大値の枝は上端の定数を返し、String の文字の生成器は定数の文字を返す。本番の分布や文字の網羅を実装したものではない。標準のソースと signatures.md は変更していない。

取りまとめの補足に従い `scripts/check.sh --level work` は担当では未実施である。Lean のビルド、Lean の #guard の実行、`scripts/check-formal.sh`、既存の長い検査、golden の network の10入力も未実施である。実際の標準のソースを変えていないため、gen_skill、標準の本体の個別4件、標準の宣言を変える単位の desugar_export 全件は対象外である。レビュー・取り込み・受け入れは取りまとめが行う。
