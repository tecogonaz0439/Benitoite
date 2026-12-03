# R40-L.13g 括弧で囲んだ頭の呼び出しのリストのリテラルを、Lean の実入口が断ることを確かめる（Lean）

2026-11-20。担当は Claude Opus 5.5（サブエージェント）。基準 B_WORK は `4d191182bbc3a243dd25dc7cb7ec9028a0dae97f`、作業枝は `m014/r40-l.13g`、作業木は `<repo>` である。段末のレビュー RV-R40-stage の重-1 が「読んで推した」Lean の拒否を、実入口 `CheckAccept.checkProgramAccepted` の実行で確かめた。定理・定義・既存の規則・既存の `#guard` は変えていない。例を足しただけである。

## 結論

- q01・q09・q11 の三つの形は、どれも証明書の有無によらず実入口が断る。処理系が受理するこれらの形は、Lean の実入口の受理の範囲の外にある（P1 の違反を Lean の側で確かめた）。依頼の 2 の停止の条件（Lean が受理する）には当たらない。
- 断る位置は三つとも推論の後の義務の再検査（理由 `type or certificate check failed`、種類 `rejected`）であり、推論そのものは成功している。閉じない問い合わせの目標は、括弧の頭の呼び出しが束縛したリストのスロット（長さの事実を持たない `List[Integer]`）の `List.length` を読む。前提にスロットの長さの事実が無いので、目標は前提から導けない（例えばスロットを空のリストにすると前提は成り立ち目標は偽になる）。したがって、核の検査（`Certificate.check`）を通る証明書は存在しない。
- 対照の裸の頭は、三つとも証明書を載せると受理する。スカラーの値の `(need)(n: 2, x: 1)` は、括弧の頭でも証明書を載せると受理する（`bindingAt?` がスカラーの値に関係を付ける）。リストのリテラルとスカラーの差が、`valueOf?` と `argValueOf?` の差から来ることを実行で確かめた。

## 1. 足した例

ファイルは `formal/Benitoite/Release/Refinement/Surface/ListLiteralEntryExamples.lean` である。`ValueCallEntryExamples` ではなくこちらを選んだ理由: 裸の頭の対照を受理させるには、補題 `listValueLength` の葉と線形の結合を探す証明書の探索（`queryCertificate`）が要り、このファイルに既にある。`ValueCallEntryExamples` は証明書を渡さない入力だけを持つ。

足したもの（ファイルの末尾の節「括弧で囲んだ頭の呼び出しのリストのリテラル（段末のレビュー RV-R40-stage の重-1）」）:

- `import Benitoite.Release.Refinement.PublicNames`（`List.at` の宣言の行を引くため）。
- `standardKey`・`standardDecl`: `SafeGetEntryExamples` と同じ形で、公開名 `List.at` を合成側 `Internal.safeGet` の標準の行へ写す。
- `stdInput`: 既存の `input` の宣言表に、利用者の定義に無い名前の標準の宣言を足した入力。既存の `input` は変えていない。
- `stdQueries`・`stdCertifiedInput`: 既存の `certifiedInput` と同じ方式（同じ位置の全ての問い合わせで核の検査を通る証明書だけを渡し、無ければ none）を `stdInput` の上で作る。
- `stdEntry`・`stdAccepted`・`stdRejected`（種類 `rejected` の型付けの誤り）・`stdOutcome`（受理、または拒否の位置と理由）・`unclosedQueries`（証明書が見つからない問い合わせの位置・前提・目標）と、表示の命令 `#list_literal_result`。
- 入力の定義 `atLiteralDef`・`needLengthDef`・`needLengthCallDef`・`needFnDef`・`hDef`・`needFnCallDef`・`needScalarDef`・`needScalarCallDef` と、まとめの `q01`・`q09`・`q11`・`scalar`。

入力の対応（処理系の入力はレビューの本文のとおり。利用者の関数の名前は既存の例に合わせて `main` を `use` にした）:

| 名前 | 形 | Lean の本体 |
|---|---|---|
| q01 | `bind y <- (List.at)(xs: [1, 2], i: 1)`、`()` | `.call (.paren (.funName "List.at" [int] [])) [some "xs", some "i"] [0, 1] [[1, 2], 1]`。束縛の型は `Integer`（`safeGet` の結果） |
| q09 | `need(xs: List[Integer], k: Integer{v \| v = List.length(xs)})`、`(need)(xs: [1, 2, 3], k: 3)` | `.call (.paren (.funName "need" [] [])) …` |
| q11 | `need(xs: List[Integer], g: function(x: Integer{v \| v < List.length(xs)}) -> Unit)`、`h(x: Integer{v \| v < 3})`、`(need)(xs: [1, 2, 3], g: h)` | 関数型の引数の篩 `.lt (.var 0) (len (.var 1))`（`.var 1` は xs。逆変の位置） |
| スカラー | `need(n: Integer, x: Integer{v \| v < n})`、`(need)(n: 2, x: 1)` | 篩 `.lt (.var 0) (.var 1)` |

各形の裸の頭（`.paren` を外した同じ呼び出し）を対照に置いた。

## 2. 各行の判断

全て `#guard` が通った（2回目の build。[build-02.log](build-02.log)）。行番号は足した後のファイルの行である。

| 行 | `#guard` | 入力 | 証明書 | 判断 |
|---|---|---|---|---|
| 551 | `(standardDecl "List.at").isSome` | 宣言表に `List.at` の行がある | — | 真 |
| 556 | `stdAccepted true (q01 atHead)` | 裸の頭 `List.at(xs: [1, 2], i: 1)` | あり | 受理 |
| 557 | `stdAccepted false (q01 atHead)` | 同上 | なし | 受理 |
| 558 | `stdRejected true (q01 atHead two)` | 裸の頭 `List.at(xs: [1, 2], i: 2)` | あり | 拒否 |
| 560 | `stdRejected false (q01 (.paren atHead))` | **q01** | なし | **拒否** |
| 561 | `stdRejected true (q01 (.paren atHead))` | **q01** | あり | **拒否** |
| 567 | `stdAccepted true (q09 needHead)` | 裸の頭 `need(xs: [1, 2, 3], k: 3)` | あり | 受理 |
| 569 | `stdRejected false (q09 (.paren needHead))` | **q09** | なし | **拒否** |
| 570 | `stdRejected true (q09 (.paren needHead))` | **q09** | あり | **拒否** |
| 577 | `stdAccepted true (q11 needHead)` | 裸の頭 `need(xs: [1, 2, 3], g: h)` | あり | 受理 |
| 579 | `stdRejected false (q11 (.paren needHead))` | **q11**（逆変の位置） | なし | **拒否** |
| 580 | `stdRejected true (q11 (.paren needHead))` | **q11**（逆変の位置） | あり | **拒否** |
| 587 | `stdAccepted false (scalar needHead)` | 裸の頭 `need(n: 2, x: 1)` | なし | 受理 |
| 588 | `stdAccepted true (scalar (.paren needHead))` | 括弧の頭 `(need)(n: 2, x: 1)` | あり | 受理 |

表示の命令（`#list_literal_result`）の出力（[build-02.log](build-02.log) の写し）:

| 入力 | 証明書 | 拒否の位置と理由 |
|---|---|---|
| q01 | なし・あり | `[0, 0, 1]`、`type or certificate check failed` |
| q09 | なし・あり | `[0, 1, 1]`、`type or certificate check failed` |
| q11 | なし・あり | `[0, 2, 1]`、`type or certificate check failed` |
| スカラー（括弧の頭） | なし | `[0, 1, 1]`、`type or certificate check failed` |

閉じない問い合わせ（`unclosedQueries`。`.var 0` が義務の値、`.var 1`・`.var 2` が括弧の頭の呼び出しが束縛したスロット）:

- q01（位置 `[0, 0, 1, 0, 2, 1]`。2番目の実引数 `i` の義務）: 前提は `var0` の整数の範囲と `var0 = 1`、目標は `0 <= var0 and var0 < List.length(var1)`。
- q09（位置 `[0, 1, 1, 0, 2, 1]`。`k` の義務）: 前提は `var0` の範囲と `var0 = 3`、目標は `var0 = List.length(var1)`。
- q11（位置 `[0, 2, 1, 0, 2, 3, 0]`。`g` の実引数の義務の、関数型の引数の定義域。逆変の位置）: 前提は `var0 < List.length(var2)` と `var0` の範囲、目標は `var0 < 3`。

どの前提にもスロットの長さを縛る事実が無いので、目標は前提から導けない（q01・q09 はスロットを空のリスト、q11 はスロットの長さを 10・`var0` を 5 とする反例がある）。核の検査は健全なので、これらの義務を閉じる証明書は存在しない。`stdCertifiedInput` の探索が証明書を見つけないことは、この意味でも尽きている。

### 1回目の build で期待を直した行

557行（裸の頭 q01 の証明書なし）は、最初は「拒否」と書いた。1回目の build で `#guard` が偽になった（[build-01.log](build-01.log) の 556 行目の `Expression false did not evaluate to true`。1回目の行番号は1つずれる）。読み直すと、全値の呼び出し（`E_CallDirectValues`）の義務は `0 <= 1 and 1 < List.length(listValue [1, 2])` であり、要素が定数なのでスロットを含まない閉じた述語になる。既定の候補（`CheckInferCertificates.logicProof` の `goal.closedTrue`）がこれを閉じるので、証明書なしでも受理する。既存の `literalArgumentDef` の証明書なしの拒否は、前提に引数 `xs` の変数が入る形であり、この行とは違う。期待を「受理」に直し、注釈にこの理由を書いた。三つの形（q01・q09・q11）の期待は変えていない。

1回目の build は、ほかに、`stdCertifiedInput` の構造の更新の書き方（`{ stdInput defs with … }` の構文の誤り）と、関数型の効果の `.empty` の名前の解決（`EffR.empty`）の誤りで失敗した。前者を `let q := stdInput defs` の後の `{ q with … }` に、後者を `Eff.empty` に直した。これらに依る `#guard` は 1回目では `sorry` を含んで心拍の上限で止まったが、q01・q09 の証明書なしの拒否と閉じない問い合わせの表示は 1回目でも2回目と同じだった。

## 3. どの関数で断るかの読み

1. `CheckInfer.inferExprFuel` の `.call f _ positions args` は `directCallee f` で分ける（`Surface/CheckInfer.lean` 506 行）。`directCallee`（`Surface/Desugar.lean` 77 行）は `.funName` などの裸の頭だけを `some` にし、`.paren` は `| _ => none` である。三つの形は `| none =>` の枝（528 行、規則 `E_Call`）に入る。
2. この枝は頭を `.other` で推論して `fnTel` で依存列を取り出し、引数を `inferExprsFuel .related`（531 行）で期待の型なしに推論する。リストのリテラルは `E_List` で長さの篩の無い `List[Integer]` を得る。`.related` の値の関係は `bindingAt?`（`Surface/CheckValueBinding.lean` 128 行）が付けるが、`bindingAt?` は `e.valueOf?` を使い、`Expr.valueOf?`（`Surface/Desugar.lean` 98 行）はリストのリテラルを値にしない（`argValueOf?` だけがリストの値を返す）。スロットには長さの事実が付かない。
3. `valTelInfo`（533 行）が束縛したスロット（`boundVars`）で依存列を具体化し、後続の引数の義務を `List.length(スロット)` で作る。推論は成功し、実入口の義務の再検査（`Check.proofFailure`。理由 `type or certificate check failed`）が閉じない義務で断る。
4. スカラーの対照: `(need)(n: 2, x: 1)` も同じ `| none =>` の枝に入るが、`2`・`1` は `valueOf?` の値なので、`bindingAt?` がスロットと値の等号を付ける。義務 `var_x < var_n` は二つの等号から線形の結合で閉じ、証明書を載せると受理する（証明書なしでは既定の候補が線形の含意を閉じず、位置 `[0, 1, 1]` で断る）。
5. 裸の頭の対照: q01・q09 の裸の頭は全値の呼び出し（`callValues?` が `argValueOf?` でリストの値を返す。506〜518 行の `E_CallDirectValues`）、q11 の裸の頭は値の `xs` と値でない `g`（`.funName "h"` は `valueOf?` の値でない）の混在の呼び出し（`E_CallDirect`）で、どちらも元のリストの値 `listValue [1, 2, 3]` で依存列を具体化する。q09・q11 の義務は補題 `listValueLength` の葉で閉じる。

レビューの読み（RV-R40-stage の重-1 の「Lean の実入口に渡す形」）と一致した。

## 4. 実行したコマンドと結果

lake は全て別機の包み `private/tools/lean/remote-lake.sh claude-l13g …` で、`<repo>/formal` から走らせた。時間は手元の `/usr/bin/time -p` の外側の時間である。

| 回 | コマンド | 終了状態 | 時間 | 記録 |
|---|---|---|---|---|
| 1 | `remote-lake.sh claude-l13g build Benitoite.Release.Refinement.Surface.ListLiteralEntryExamples` | 1（上の「1回目の build で期待を直した行」の誤り） | 1288.93 秒（このモジュール 1287 秒。`sorry` を含む `#guard` が心拍の上限まで回った） | [build-01.log](build-01.log) |
| 2 | 同上（直した後） | 0、`Build completed successfully (1037 jobs)`。このモジュール 108 秒 | 109.87 秒 | [build-02.log](build-02.log) |
| 3 | `remote-lake.sh claude-l13g build`（既定のビルド） | 0、`Build completed successfully (2580 jobs)`。error の行 0 件、`declaration uses 'sorry'` 0 件 | 2.12 秒（増分） | [build-03.log](build-03.log) |

2回目の出力の `#print axioms` は、足した `stdCertifiedInput`・`stdAccepted`・`stdRejected` を含め、全て `[propext, Classical.choice, Quot.sound]` である。一つのコマンドが30分を超えたことは無い（最長は1回目の 1288.93 秒）。

記録の写しでは、別機の作業木のパスを `<server-wt>`、ホスト名を `<host>` に置き換え、依存の再生の警告を省いた。1回目の記録では、`sorry` を含む項の長い表示を各 20 行で切った。

## 5. 試験の作成時の関門（test-audit）

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
   - 括弧で囲んだ頭の呼び出しは間接の呼び出しであり、値だけのリストのリテラルの引数の長さを後続の引数の義務に使わない、という実入口 `checkProgramAccepted` の受理の範囲（設計書 01-12「呼び出し」の、全値の計画を間接の呼び出しに適用しない規則）。処理系の受理がこの範囲に収まるかの対照（P1）の Lean の側の正である。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。
   - `directCallee` が `.paren` を外して直接の頭にする変更、`bindingAt?` が `argValueOf?` を使ってリストのリテラルを値にする変更、間接の呼び出しの引数を期待の型付きで推論してリテラルの長さの篩を付ける変更。どれも q01・q09・q11 の拒否の行を受理に変える。逆に、裸の頭の全値・混在の呼び出しや、スカラーの値の関係を壊す変更は対照の受理の行で捕まる。
3. 既存のテストがその失敗を捕まえないのはなぜか。
   - `ValueCallEntryExamples` の括弧の頭の行（`legacy (.call (.paren identityHead) …)`）は篩の無い `Unit` の引数だけで、リストのリテラルも依存する篩も持たない。`ListLiteralEntryExamples` の既存の引数の位置のリテラルの行は全て裸の頭である。新しい行は、リテラルの証明書の探索を持つ既存の表（このファイル）に足し、準備は既存の `input`・`queryCertificate`・`bodyQueries` を使い回した。
4. 本番のコードが必要としない差し込み口を要するか。
   - 要しない。Lean の定義・規則は変えず、例のファイルの非公開の補助だけを足した。

拒否の行（q01・q09・q11 の各2行、裸の頭の `i: 2`）と受理の行（裸の頭の対照、スカラー）を同じ表に置いた。

## 6. 申し送り

1. 処理系の直し（レビューの修正の案 1・2）の判断は変わらない。`direct_value_head` を裸の名前だけにし、処理系の試験に q01・q09・q11 を `Reject(E0474)` の行として足すと、Lean の実入口と揃う。
2. スカラーの `(need)(n: 2, x: 1)` は、Lean の実入口も証明書付きで受理する。処理系の受理（証明書の書き出しなし）は、証明書付きで Lean が受理する他の形と同じく R50 の証明書の書き出しで閉じる扱いになる。処理系の直しでこの形を断らないこと（断ると Lean より狭くなるだけで P1 には反しないが、`bindingAt?` と揃わない）。
3. 処理系の対照の `(((List.at)))(xs: ([1, 2]), i: 1)`（入れ子の括弧）は Lean の例に入れていない。`directCallee` は外側の `.paren` で `none` を返すので、q01 と同じ枝に入る（読んで推した）。
4. 全比較（`check-formal.sh`）と作業末の work の検査は走らせていない（作業末の work は取りまとめが行う）。
