あなたは、プログラミング言語の型理論と定理証明に詳しいレビュー担当です。自作の関数型言語 Benitoite の型検査器（Rust）が、Lean 4 で形式化した型規則と同じ判定をしているかを確かめる、学術的なコードレビューをお願いします。対象は型規則と形式化の一致であり、攻撃や運用の話題は含みません。指摘は日本語で書いてください。

- リポジトリ: https://github.com/tecogonaz0439/Benitoite （公開）
- ブランチ: `review/r40-stage`（先頭のコミット `9c2c2e3a11482f98bb9a7766c5aaf3ef4f206d70`）
- 言語: Benitoite（Rust で実装する関数型スクリプト言語）。型規則の健全性（進行・保存・エフェクトの健全性・脱糖の型の保存）は Lean 4（`formal/`）で証明しており、型検査器はその規則に合わせて作ります。このレビューでは、段 R40（篩型の標準の本体と道具）の変更の後も、型検査器が形式化の実入口より多くのプログラムを受理していないかを見てほしいです。前の段 R30 の段末のレビューは受け入れ済みで、R40 はその後の変更です。

### 段 R40 で足した型の機能

1. **標準ライブラリの精密な署名と本体**: `List`・`Map`・`Set`・`Bytes`・`String`・`Range` の関数に、長さ・大きさ・区間の関係を篩に持つ結果型を与えました（例: `List.length` の結果、`List.append`・`map`・`filter`・`prepend`・`concatenate`・`reverse` の長さ、`Map`・`Set` の `toList`・`fromList`・`map`・`filter`・`remove` などの大きさ、`Bytes`・`String` の長さ）。`List.head`・`List.tail` の精密な型（構成子の判定と欄の観測を含み、表層で書けない型）だけは組み込みの関数の表が与え、表の型の篩を除いた基が標準のソースの宣言と一致することを照合します。`NonEmptyList` は非空の篩を持つ `List` の別名にしました。標準の本体の型付けは形式化の側で証明し、型検査器は標準の本体の篩の義務を作らず、本体で使わない篩は型注釈で忘れて書きます。
2. **`Range` の検査済みの値**: `CheckedInteger`・`CheckedLength`・`CheckedIndex` の三型は、欄の篩をレコード全体へ移した述語を篩に持つ型へ正規化します（形式化の `checkedIntegerType` などと一対一）。利用者のレコードは、欄に篩を持っても名前の型のままです。`Range` の九つの射影（`minimum`・`value` など）に精密な署名を与え、引数名を `checked` に揃えました。
3. **新しい安全な入口**: `List.at(xs, i: Integer{k | 0 <= k and k < List.length(xs)})` と、`Range.getFrom(checked: CheckedIndex[T], ys)`（`ys` の長さが検査した列の長さと等しいことを篩で要求する取り出し）。
4. **判定の関数の結果の篩（群 C）**: Float・Float32 の分類、`String.charactersIn`、`Scope.pathMatches`・`hostMatches`（文字列とパターンの一致の判定）の直接の呼び出しに、結果と対象の述語の一致 `(r = true and P) or (not (r = true) and not P)` を篩に持つ結果型を与えます。対象が局所の値かリテラルで、端点やパターンがリテラルの場合に限ります。`String.fromCharacters` の結果の文字数の関係も足しました。
5. **値の引数を束縛し直さない呼び出し（群 V）**: 直接の頭（名前付きの関数・組み込みの関数・操作・メソッド。辞書付きの頭と範囲引数を持つ頭を含む）の呼び出しで、値の式の引数（局所・リテラル・符号付きのリテラル・Unit・引数の無い構成子、それらを括弧で囲んだ式、値だけを並べたリストのリテラル）を新しいスロットへ束縛し直さず、元の値の項で依存列（後続の引数の型と結果型）を具体化します。値でない引数だけをソース順に一度ずつ束縛します。形式化の側では `Surface/Rules.lean` の `E_CallDirectValues`、`Surface/Desugar.lean` の `Expr.valueOf?`・`Expr.argValueOf?`・`Exprs.argPlan` を足し、型検査器（`typeck/calls.rs` の `direct_value_terms`）と中間表現への脱糖（`ir/desugar/exprs.rs`）を同じ形にしました。括弧で囲んだ値は、型検査器が以前から値として受理していたので、形式化の `Expr.valueOf?` に括弧を足して揃えました。
6. **篩の層の決定の変更**: 総称の呼び出しの型引数のうち、注釈や制約で決まらず、具体化した型の不変・負の位置に現れるもの（`Reference` の中身、`Map` の鍵、`Set` の要素、関数を返す関数の引数など）は、推論で得た頂上の篩を採らず基の型に決めます。正の位置だけに現れるものは篩を保ちます。例外として、パイプの右辺でその場で一度だけ適用する穴の部分適用（`… |> Result.mapError(r: _, f: …)`）の引数は正の位置と同じく篩を保ちます。全ての `raise` の失敗の型引数（効果の行の `Fail` の型引数）も基の型に決めます。ただし、宣言の効果か既にある `Fail` の型が篩を持ち、等しさの制約がその型を型引数に固定するときはその型を使います。どちらの場合も、値から型引数への部分型の義務は残します。
7. **期待の型がある `if`・`match` の枝**: `return` や注釈付きの束縛など期待型の分かる位置の `if`・`else if`・`match` では、篩を持つ期待型を各枝の末尾の式へ渡し、枝ごとにその枝の条件の事実を積んだ文脈で義務を作ります。呼び出しの引数の位置の `if` には期待型を渡しません（形式化の実入口との比較で、渡すと多く受理する形が二つ見つかったためです）。
8. **`and` の条件の事実**: `if`・`else if` の条件そのものが `and` のときは、左辺の真の事実を加えて右辺を検査し、真の枝へ両辺の事実を加えます。偽の枝と `if` の後の文には事実を残しません。
9. **リストのリテラルと括弧の値**: 長さの篩を持つ期待型の下で、リストのリテラルの要素の数を長さとする事実を加えます（形式化の補題 `listValueLength` と同じ事実）。
10. **型の決まらない値の E0407**: 篩の義務の文脈に型の決まらない束縛が残る場合（要素の型を決める材料の無い空のリストを篩付きの引数へ渡す場合など）は、処理系の不具合（終了状態 3）にせず E0407 で断ります。未確定の束縛を文脈から除いて残りを検査することはしません。
11. **交換の書き出しの篩型**: 処理系と形式化の交換の形式（JSON）へ、篩型の述語と項、標準の宣言・組み込みの表・利用者の宣言・式の型・型引数に現れる篩型を書き出すようにしました。書き出しは試験側（`crates/benitoite/tests/desugar_export/`）にあります。
12. **Codec・derive・Property の篩**: JSON の復号の後で篩を検査する形、derive の道具（`tools/derive/`）による篩付きの欄・レコード全体・別名の後処理と Property の生成器・縮小器の生成、標準の `Test.Property` の篩付きの生成器と縮小器を足しました。
13. **性能の対策（P1〜P3）**: (P1) 値の項を持つ篩の義務にも、自明な義務の近道（篩の無いスカラーへの、基が等しい義務）を広げました。(P2) 篩型の述語を `Arc` で共有し、型の写しで述語を複製しないようにしました。(P3) リストの値の頭に「最初の葉の中の先頭のずれ」を持たせ、`List.tail` を定数時間にしました。どれも篩の検査・受理と拒否・形式化の本体を変えない意図の変更です。

### 受理の原則

- **P1**: 型検査器が受理するプログラムは、形式化の実入口 `CheckAccept.checkProgramAccepted`（`Surface/CheckAccept.lean`。型付けの `checkProgram` と範囲の受理の `acceptProgram` の両方）が受理するプログラムに含まれる。比べる相手は核の型付けの規則でなく、この実入口です。
- **P3**: 型の推論で、検査の行き先の篩の層を、値の出どころの型へ入れない。
- **証明書付きでだけ形式化が受理する形**: 形式化の実入口は、線形の算術の含意などを、入力の `Check.Input.logicCertificates`（問い合わせの位置と番号を鍵とする証明書の表）の証明書が核の検査 `Certificate.check` を通るときに受理します。処理系は自分の解き手でこの含意を判定し、交換の書き出しにはまだ証明書を載せません（次の段 R50 の義務です）。R40 では、この形を処理系が受理してよいとし、記録で「証明書付きで形式化が受理する形」と区別しています。したがってこの形では、処理系の解き手が認めた含意が、`Certificate.check` が受け付ける証明書で示せる含意であることが、P1 の実質の条件になります。

型検査器が形式化より少なく受理する点は許し、次のとおり記録しています（改造の `r40/denials.md` と `r40/results.md` の第15.6節）。`denials.md` の1行目（if の式の枝で比較の事実を使わない形）は、項目 7 の期待型の枝で解消しました（第15.8節）。

- Float の分類などの結果の一致の篩で、形式化の取り出しの列の行（`PredicateAccessorTargets`）を処理系が持たない。
- ラムダの `return` に置いた if の式の枝へ、結果の篩の期待型が渡らない。
- 精密な `List.isEmpty` の結果を、if の枝の事実に使えない。
- handle で受けた失敗の値の篩を使えない。
- リストのリテラルを、呼び出しの引数の位置の外では値として扱わない。
- 型の決まらない局所が篩の義務に関係しないときも、E0407 で断る。

### 最初に読むもの

改造の記録のディレクトリ `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/`（以下「改造」）の次の文書。

1. `改造/r40/results.md` の第15節（単位の一覧、群のレビューと処置、判断の一覧、段の検査、次の段へ送った義務）、`改造/r40/detail.md`（計画）、`改造/r40/judgments.md`（判断。特に J-R40-22・J-R40-23）、`改造/r40/signatures.md`、`改造/r40/obligations.md`（末尾の「R40 で R50 へ送った義務」）、`改造/r40/denials.md`、`改造/r40/r40.27/inventory-final.md`（標準の 176 名の棚卸し）、`改造/plan.md` の「計画の変更と取りまとめへの確認点」の 2026-11-19〜20 の行。
2. 群ごとのレビューと処置: `改造/reviews/RV-R40.A.md`・`RV-R40.B.md`・`RV-R40.CX.md`・`RV-R40.DF.md`（依頼は各 `-request.md`）、`改造/reviews/RV-R40.A-handling.md`、`改造/r40/r40-b-review/handling.md`、`改造/r40/r40-cx-review/handling.md`。群 V（R40.38〜.41）と性能の対策（R40.P12・R40.P3）には群ごとのレビューがありません。
3. 処理系の単位の記録: 群 V は `改造/r40/r40.38/`〜`r40.41/` の `results.md`、性能の対策は `改造/r40/r40.p12/results.md`・`r40.p3/results.md` と `改造/r40/perf-r40-findings.md`、その他は `改造/r40/r40.NN/results.md`。
4. 形式化の単位の記録 `改造/r40/r40-l.*/results.md`。特に、値の呼び出しの `r40-l.13a`〜`r40-l.13f`、リストのリテラルと括弧の `r40-l.07`〜`r40-l.07c`、期待型の枝と and の `r40-l.14g`・`r40-l.16`・`r40-l.16b`、交換の `r40-l.11a`〜`r40-l.11e`、三つの枝を合わせた `r40-l.merge`。
5. 設計書: `docs/design/02-impl/02-05-typechecker.md` の「篩の層の決定」「篩を含む型の合流」「呼び出しの同時代入」「呼び出しの結果型の閉じ方」「値の項と束縛の関係」「分岐と照合の事実」「宣言の検査」、`docs/design/03-interop/03-06-stdlib.md` の「List」「List の内部の表現」「Map と Set（初回リリース版）」「NonEmptyList」「Range」「String」「標準ライブラリのソースの書き方」、`docs/design/01-spec/01-12-core-calculus.md` の「呼び出し」「値の束縛の観測関係と値の項置換」「有限の案内と独立検査」「表層の契約と値の配置」、`docs/design/07-quality/07-04-formal-semantics.md` の「篩を含む形式化の範囲」「01-12 との対応」。
6. 型検査器: `crates/benitoite/src/typeck/` の `calls.rs`（`direct_value_terms` と群 C の結果型）、`generate.rs`（期待型の枝、and の事実、リストのリテラル、パイプの穴）、`context.rs`（義務の文脈、E0407、`finish_refine_obligations` の近道）、`decls.rs`（Checked* の正規化）、`solve.rs`・`solve/layers.rs`（篩の層の決定）、`refine_value.rs`・`refine_query.rs`・`refine_lower.rs`、`crates/benitoite/src/types/mod.rs`・`types/refine.rs`（共有の述語）、`crates/benitoite/src/builtins/table.rs`、`crates/benitoite/src/ir/desugar/exprs.rs`、`crates/benitoite/src/runtime/list.rs`・`runtime/list/rrb.rs`、標準のソース `crates/benitoite/src/prelude/stdlib/`。
7. 試験: `crates/benitoite/tests/refinement_domains.rs`、`tests/desugar_export/`（`refined.rs`・`exchange.rs`・`named.rs`）、`tests/declarations.rs`、`tests/property_library.rs`、`tests/runtime_builtins.rs`、`tests/l21_json.rs`、`crates/benitoite/src/typeck/tests/refinement.rs`・`refine_check.rs`、`crates/benitoite/src/prelude/tests.rs`。
8. 形式化: `formal/Benitoite/Release/Refinement/Surface/` の `CheckAccept.lean`、`CheckInfer.lean`・`CheckOpenInfer.lean`、`CheckInferCertificates.lean`（`argumentObligation`・`factIndex`）、`Desugar.lean`、`Rules.lean`、`MixedCallPlanProperties.lean`、`CheckValueSupport.lean`、実入口の例 `*EntryExamples.lean`（`ValueCallEntryExamples`・`ParenValueEntryExamples`・`ListLiteralEntryExamples`・`ExpectedBranchEntryExamples`・`AndConditionEntryExamples`・`CheckedRangeEntryExamples`・`RangeProjectionEntryExamples`・`SafeGetEntryExamples`・`NonEmptyPipeEntryExamples`・`FailurePreciseEntryExamples`・`PredicateBranchEntryExamples` など）。標準の本体と契約は `formal/Benitoite/Release/Refinement/` の `StandardSafeBodies.lean`・`StandardSafeContracts.lean`・`PublicNames.lean`・`Standard*Relations.lean`・`StandardModel*.lean`。交換は `formal/Benitoite/Exchange/` の `*EntryExamples.lean`。

### 見てほしい点（優先の順）

| 対象 | 確かめてほしいこと |
|---|---|
| 群 V の P1 の一致 | 群ごとのレビューを経ていないので、重く見てほしいです。`direct_value_terms` が値と数える式と頭の種類が、形式化の `Expr.argValueOf?`・`directCallee`・`Exprs.argPlan` と一致するか。値と値でない引数が混ざる呼び出しで、値でない引数の束縛の数と順、結果型の閉じ方（`closeCallResult`）が形式化と同じか。括弧で囲んだ値と値だけのリストのリテラルを、型検査器・中間表現への脱糖・形式化の脱糖の三つが同じに扱うか。メソッド・名前付き引数の並べ替え・辞書・範囲引数を持つ頭で、形式化より多く受理する形が無いか |
| 期待型・and・層の決定・Checked*・リストの値の P1 の一致 | 期待型を枝へ渡す位置の条件（引数の位置の if を除く条件を含む）が形式化の `exprAs`・`coerceExpr` の届く範囲を越えないこと。and の事実を加える条件（括弧、入れ子、else if、外側の事実がある場合）。不変・負の位置の判定とパイプの穴の例外、`Fail` の型引数の既定が、形式化の明示の型による判断より多く受理する型を選ばないこと。Checked* の正規化が三型以外へ及ばないこと。リストのリテラルの長さの事実が `listValueLength` の前提（全ての要素が値）を満たす場合だけに加わること |
| 証明書の鍵の振り直し | R40-L.13f（実引数の義務を子の位置 3 へ移す）と R40-L.16b（偽の枝の事実の番号を真の枝の後へ移す）が、健全性の定理の前提と結論に影響しないこと。記録は「健全性の証明は証明書の表を任意の関数として扱うので、鍵の振り方に依存しない」と書いています。この読みが正しいか、位置の補題（`argumentObligation_ne_value`・`argumentObligation_injective`・`factIndex_injective` など）が重なりの無さを十分に示しているか |
| 証明書付きでだけ形式化が受理する形 | 処理系の解き手（`crates/benitoite/src/proof/`。R40 では変えていない）と、R40 で足した事実の材料（`typeck/refine_query.rs` の `listValueLength` など）が認める含意が、`Certificate.check` の受け付ける証明書で示せる範囲に収まるか。解き手が形式化の証明書の検査器より強い推論をしている形があれば、P1 の違反として挙げてほしいです |
| 性能の対策 P1〜P3 | 受理と拒否、診断、実行の結果を変えないこと。P1 は近道の条件（行き先が篩の無いスカラーで、出どころの基が等しい）と、近道でも E0407・E0474 を従来と同じに出す論証（`r40.p12/results.md` の第2節）。P2 は共有した述語を書き換える経路が無いこと。P3 は特に、先頭のずれを持つリストの頭の不変条件（下の列の長さが長さとずれの和、ずれが最初の葉の要素数より小さい）を全ての操作（添字・切り出し・連結・等しさ・変換など）が保つこと、最初の葉を使い切るときの切り替え、回収で隠した要素の扱い |
| 判定の取りこぼし | 型検査器が義務や事実を途中で捨てて受理する形（`unwrap_or`・`=> true`・`continue`・`filter_map` で捨てる形）が、R40 で足した経路に残っていないか |
| 標準の本体の篩を忘れる注釈 | 型検査器は標準の本体の篩の義務を作らないので、精密な署名の正しさは形式化の標準の本体の型付けに依ります。標準のソースの精密な署名（`inventory-final.md` の表）が、形式化で本体を型付けした契約の行と一致すること。篩を忘れる注釈が、呼び出し側から見える署名の篩まで落としていないこと |

### 既知で見なくてよいもの

- 前の段（R30 以前）の篩型の検査と、形式化の前の段の証明（受け入れ済み）。
- 型検査器と形式化の全比較の台本と、交換の書き出しへの証明書の追加（次の段 R50 で行う）。交換の比較の対象外とした定義の一覧（`Range` の射影を使う区間の比較の定義と、依存する関数の型を持つ利用者の定義。R50 で戻す）。
- 型検査器が形式化より少なく受理する既知の点（上の一覧と `denials.md`）。篩の中の測度と射影の呼び出しで名前付きの引数の名前を照合しない点（書き出す述語は変わらないので形式化の判断に影響しない）、形式化の表層の推論で証明書の鍵が重なりうる箇所が残る点、篩付きの欄を持つ利用者のレコードの値の篩を形式化の実入口と照合する点も、改造の記録の項目として登録済みです。新しい点の指摘は歓迎します。
- 性能の数値そのもの（`tools/bench/results/`）、診断の文言と型の表示、文章の好み。`docs/archive/` の過去の記録。

### 指摘の書き方

指摘ごとに、ファイルと行（または関数名）、問題、実行して確かめたか読んで推した結果か、修正の案を書き、重・中・軽・情報の区分を付けてください。P1 の違反を挙げるときは、型検査器が受理し形式化の実入口が断る入力の例を添えてください。
