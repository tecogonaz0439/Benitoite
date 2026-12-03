# R40 群 A の独立レビュー（Claude）

2026-11-19。依頼は [RV-R40.A-request.md](RV-R40.A-request.md)。担当は文脈を持たない Claude Opus 5.5 である。読むことと、作業木のバイナリによる型検査だけを行った。git の書き込み操作、ビルド、文書の変更はしていない（本書を除く）。

## 対象と確かめた方法

| 対象 | 枝 | 読んだコミット |
|---|---|---|
| 本流の群 A | `m014/r40.05a` | `5577ad96afb2328ecbf4b2d6dbfc19596c2689b3`（`bdd0c1ce8..` の first-parent: 3df6b0b13 R40.01a、db60fa377 R40.04、bfa2b4137 R40.11、e7512ae1d R40.06b/06c、de7a990fa R40.06d、4dca0de06 計画の取り込み、5577ad96a R40.05a） |
| 側の枝 | `m014/r40.02b` | `b045a923fc45e47aee648e1ee5a64912d55b0e43`（R40.02） |
| 側の枝 | `m014/r40.03` | `34105f06ec6d9652c34c756980504ac9a041e7f1`（R40.03 の本体は f9e5c5139） |
| 側の枝 | `m014/r40.17` | `5bd52dd286dd0be0410afc05e53bec49c100f141`（R40.17） |
| Lean の先行 | `m014/r40-lean` | 9b569cb5b R40-L.00、ff864d7e8 R40-L.03a、9594917bd R40-L.01a1、aafcdb968 R40-L.01a2 |

Lean の枝はレビューの途中で `4fd5848943ea1708e9015c53ebd13c295aaa7b4b`（R40-L.01b）へ進んだ。依頼の範囲は aafcdb968 までなので、R40-L.01b は読んでいない。

ファイルは `git show <枝>:<パス>`・`git diff`・`git log`・`git grep` で読んだ。作業木のファイルは直接読んでいない。

処理系の振る舞いは、`../Benitoite-r40/target/debug/benitoite`（07:14 のビルド）で、一時ディレクトリ `rv-r40a/` に書いた `.bnt` を `check` した。作業木の HEAD は `b063697be6361f691644005b8f50aedbd7a0c6c`（`m014/r40.18`。R40.17 を含み、R40.02・R40.05a・R40.06b〜.06d を含まない）で、作業木には R40.18 の未コミットの変更（`typeck/calls.rs`・`builtins/funcs/string.rs` など）がある。バイナリはこれらを含む可能性がある。私の試行（R10 の record の構築、`Refinement.check`、未解決の型変数を持つ篩の義務）は、この変更の範囲の外である。

| 入力 | 内容 | 結果 |
|---|---|---|
| t1 | R10 の欄の篩を持つ利用者の record `CI` を、R40-L.01a2 が R40.01b に渡した形（`return if … else if … else bind checked <- Refinement.check(value: CI(…)) match … end if`）で構築する | 終了0 |
| t2 | t1 と同じ record を、今の Range.bnt の形（if の式の最後の else で `Result.Ok(CI(…))`）で構築する | 終了0 |
| t3 | `wrap[T](xs: List[T]) -> List[T]{r \| List.length(r) = List.length(xs)}` を `identity(x: wrap(xs: []))` で呼ぶ | 終了3（`refine obligation has an unresolved type`） |
| t4 | 同じ `wrap(xs: [])` を `Option.map(o: Option.Some(…), …)` に渡す | 終了3（同上） |
| t5 | 同じ `wrap(xs: [])` を `count[T](xs: List[T])` に渡す | 終了3（同上） |
| t6 | `identity(x: List.tail(xs: []))`・`identity(x: List.head(xs: []))`（R40.02 の前の通常の `List.tail`・`List.head`） | 終了0 |

## 所見

重さは、重＝取り込みの前に直す、中、軽、情報。

### 1（中。再現したら重）R40.02 の後、`List.head`・`List.tail` の結果を総称の型変数へ渡すと終了3になる見込み

- **ファイルと行**: `m014/r40.02b` の `crates/benitoite/src/typeck/context.rs` の `type_independent_forget`（3452行付近）と、その呼び出し（2924行付近）。`crates/benitoite/src/typeck/solve.rs` の 1793行の腕（`(ITy::Refined(x), y) if !matches!(y, ITy::Refined(_) | ITy::Var(_))`）と、その後の `_ =>` の腕。
- **問題点**: 直しは「篩の無い型構成子 `to` へ、同じ基の頂上の篩を忘れる」義務だけを既定化へ通す。単一化は篩付きの型を型変数へ流すとき、`_ =>` の腕で篩を含めたまま型変数に入れる。すると `identity(x: List.tail(xs: []))` の義務は、zonk の後の `to` が篩付き（`from` と同じ型）になり、`!to.has_refinement()` を満たさず、`refine obligation has an unresolved type` へ進む。今のバイナリ（R40.02 を含まない）で t6 は終了0であり、同じ仕組みの利用者の関数の形 t3〜t5 は終了3である（docs/todo の TODO-337 の種類）。R40.02 は、この終了3を標準の `List.head`・`List.tail` へ広げ、今は受理する t6 を終了3に変える見込みである。P1 は破らない（終了3は受理ではない）が、受理していた短いプログラムの退行である。t5 の形（`List[T]` の引数）は直しの条件に当たるので、t4・t5 に相当する形は R40.02 で通る見込みである。
- **修正案**: R40.02 のバイナリで `identity(x: List.tail(xs: []))` と `identity(x: List.head(xs: []))` を確かめ、`precise_builtin_empty_tail_through_map_preserves_inference` の表に行を足す。終了3なら、zonk の後の `from` と `to` が篩まで同一の義務を反射（Lean の `Ty.LeQ.refl`）として同じ既定化へ通すか、TODO-337 に標準の関数の再現の入力として加えて取りまとめが判断する。
- **確定の種類**: 実行で確かめる（R40.02 を含むバイナリが無い。t3〜t6 は今のバイナリで確かめた）。

### 2（中）R40.05a が見つけた交換の比較の名前の差が、群 X に申し送られていない

- **ファイルと行**: `r40/r40.05a/results.md` の「比較の精密な行を実際に使う条件」と「計画からのずれと申し送り」。`units-x.md` の R40.35c の手順（58行「比較の枝の事実で結果の篩を示す」）と、9行・46行の `is_operator_refinement` の例外。`tests/desugar_export/exchange.rs` の `operators`（2297行。`table::OPERATORS` の `%Integer.less` などの通常の名前を出す）、`formal/Benitoite/Exchange/Convert.lean` の `makeOpPrim`（481行。名前をそのまま選ぶ）、`S/CheckInfer.lean` の `.binary`（438行以降。`q.opPrim` が返した行の署名から関係を読む）。
- **問題点**: 交換は比較を通常の名前で出し、Lean の交換の層に精密な行（`%Integer.less.refined` など）への写しは無い。今の交換の版は篩を持たない（`exchange.rs` 907〜915行）ので、今は差が表に出ない。群 X（J-R40-15 の案 A）が篩を交換へ出すと、R40.35c が予定する「比較の枝の事実で結果の篩を示す」利用者の関数は、Lean の側で比較の事実が得られず断られる見込みである。R40.05a はこれを取りまとめへ回したが、units-x.md・units-lean.md（R40-L.11a〜.11c）には写っていない。
- **修正案**: 群 X の起動前に、(a) 交換の演算子の表で比較を精密な行の名前へ写し、その P1 を R40-L.11a〜.11c の局所確認に入れる、(b) 比較の関係は R50 に残し、R40.35c の入力から比較の枝の事実を使う形を外す（その理由を units-x.md に書く）、のどちらかを決めて units-x.md に書く。
- **確定の種類**: 仕組みは読めば確定。Lean の交換経由の拒否そのものは実行で確かめる（R40-L.11b・.11c の `#guard`）。

### 3（中）R40.05b の依存に、空リテラルの長さ（R40.15・R40-L.07）が無い

- **ファイルと行**: `units.md` の R40.05b の「依存」。`r40/r40.05a/results.md` の (b)・(c) の行。
- **問題点**: R40.05a は、長さの List と文字数の String の本体が `bind empty: List[T]{xs | List.length(xs) = 0} <- []` の E0474 の1件だけで止まり、空リテラルの長さは J-R40-5 の R40.15（Lean は R40-L.07）が受け持つと記録した。R40.05b は「R40.05a で型検査が通った形を公開の関数として置く」が、依存は R40.05a・.07・.06b・.35a〜.35c・.37 だけで、R40.15・R40-L.07 が無い。signatures.md 第2.6節の完全署名は空の初期値の引数を持たないので、補助の形（`listOfLengthFromEmpty`）では代わりにならない。
- **修正案**: R40.05b の依存に R40.15 と R40-L.07 を足し、startable.py で第7.3節を作り直す。
- **確定の種類**: 読めば確定。

### 4（中）R40-L.01a2 の結論が R40.01b の計画と R40-L.00 の判断の記録に写っていない

- **ファイルと行**: `units.md` の R40.01b の「起こりやすい弱め方」と「触るファイル」。`r40/r40-l.00/results.md` の「取りまとめの判断（2026-11-19）: `checkIndex` の本体」の最後の段落。`r40/r40-l.01a2/results.md` の第2節・第4節。
- **問題点**: R40-L.00 の取りまとめの判断は、`Refinement.check` で包む案を「採らない」と書いた。R40-L.01a2 は、案1（比較の事実から record を直接構築）が Lean で導けない（`inferFieldLinks`・`valueOf?`・`ValueSlot.retainableAt` の読み）ため、続きの指示で案2（構築した record を `Refinement.check` へ渡し、`Error` の腕は比較の失敗と同じ誤りを返す）を採った。結論は正しく、`Error` を成功にする枝は無いので弱める形ではない。しかし、(a) R40-L.00 の判断の記録に取り消しが無い、(b) R40.01b の「起こりやすい弱め方」が「`Refinement.check` で包んで失敗を `Ok` にする」だけを書き、正しい包み方を許す文が無く、実装担当がこの形を禁止と読むおそれがある、(c) R40.01b の触るファイルは「三つの record の宣言と三つの検査関数の本体だけ」で、Range.bnt に要る `import Benitoite.Unofficial.Refinement` が入らない。
- **補足（実行で確かめた点）**: R40.05a は if の式の枝の事実を処理系が使わないと記録したが、それは枝の値を結果の篩へ流す形である。R40-L.01a2 の形（if の式の枝の中で R10 の record を構築して `Refinement.check` に渡す）と今の Range.bnt の形は、R10 の欄の篩を持つ利用者の record で終了0だった（t1・t2）。`checkLength`・`checkIndex` の形は精密な `List.length` が要るので、R40.01b の作業木で確かめる。
- **修正案**: 群 A を閉じるときに、R40-L.00 の判断の記録へ案2への変更とその理由を一文で足し、R40.01b の節を「本体は R40-L.01a2 の形（`Refinement.check` を通し、`Error` の腕は同じ範囲外の誤り）」と書き、弱め方の行を「`Error` の腕で `Ok` を返す」に絞り、触るファイルに import の一行を足す。
- **確定の種類**: 文書の食い違いは読めば確定。checkInteger の形の受理は実行で確かめた（t1）。

### 5（中）作業末の検査と台帳の記録が欠けている

- **ファイルと行**: `r40/r40.04/results.md` の末尾（「`r40/r40.11/results.md` の『取りまとめの work』」を指す）。`r40/r40.11/results.md`（その節が無い）。`r40/r40.06b/results.md` 290・306行、`r40/r40.06c/results.md` 252行。改造の `effort-ledger.md`。
- **問題点**: 取りまとめの work の記録は R40.01a と R40.04 にだけある。R40.04 の残り（`random_programs` より後の統合テストと三つの単位）は R40.11 の記録の節を指すが、その節は無い。R40.11・.06b・.06c・.06d・.05a・R40.02・R40.17 には work の記録が無い。R40.06b・.06c が取りまとめへ頼んだ「試験用の写し（R40.03 の4ファイル）を除いた状態の declarations 全件」の再実行も記録が無い（なお、取り込んだ試験に `replaceValues` を参照する行は無いことを `git grep` で確かめた）。台帳には R40 の行が一つも無い（計画・単位・レビューのどれも）。
- **修正案**: 取り込みの前に、各単位の results.md に「取りまとめの work」の節（基準、コマンド、終了、外側の時間、名指しした残り）を足し、写しを除いた declarations 全件の結果を R40.06b か R40.06c に書き、台帳へ R40 の行を足す。
- **確定の種類**: 読めば確定。

### 6（軽）if の式の差を「処理系が Lean より少なく受理する」行として登録していない

- **ファイルと行**: `r40/r40.05a/results.md` の表（`if expression`・`else if expression`）。`r40/obligations.md` 58行（「R40 の変更の範囲に無い」）。`r30/r30.28/denials.md` の「処理系が Lean より少なく受理する行」。
- **問題点**: `return if x >= 0 then x else 0 end if` を処理系は E0474 で断り、精密な比較の行を選ぶ Lean の入口は受理する（R40.05a の読み）。P1 は破らないが、LLM が書きやすい形であり、計画の R40.05a の手順1もこの形で書かれていた。登録先が無く、obligations.md 58行は R40 に該当行が無いと書いたままである。論理積の条件と早い return の後の否定は Lean も断るので、差ではない。
- **修正案**: R40 の否定の制限の表か docs/todo の項目に、if の式（else if を含む）の差を、精密な比較の行を選ぶ入口という条件つきで登録する。obligations.md 58行を直す。R40.05b の依頼文に「文の if と return で書く」を写す。
- **確定の種類**: 文書の欠けは読めば確定。Lean の受理は実行で確かめる（R40.05a も読みだけ）。

### 7（軽）derive.py は `recordPredicate`・`aliasType` を読まず、拒否が間接的である

- **ファイルと行**: `tools/derive/derive.py` の `reject_refined_target`（223行）と在庫の検証（743行以降の `types[r['type']]['kind'] == 'record'`）。`r40/r40.06c/results.md` 47行。
- **問題点**: 生成前の拒否は欄の型（と到達する record の欄）の `refined` だけを見る。record 全体の述語は欄の篩から作られるので今は欄で断られ、別名の対象は記述子の `kind: "alias"` が検証で断られる（R40.06c の記録のとおり）。黙って生成する経路は見当たらないが、どちらも別の規則の副作用による拒否で、別名の対象の拒否を確かめる Python の試験の行が無い。欄に篩の無い record に全体の述語が付く宣言の形が将来できると、`recordPredicate` を無視して生成する。
- **修正案**: `reject_refined_target` で `recordPredicate` と別名の対象を `derive.unsupported_refinement` で明示に断り、test_derive.py に別名の対象（基の欄に篩の無い `type W = SpanRaw{s | …}`）の行を足す。R40.20 の読者へ申し送る。
- **確定の種類**: 読めば確定（拒否の振る舞いは実行で確かめる）。

### 8（軽）R40-L.03a は「Lean が新しく断る」向きを確かめていない

- **ファイルと行**: `r40/r40-l.03a/results.md` 第2〜3節。`L/StandardModelCoreBodies.lean` の `length_typed`。
- **問題点**: p262 を精密にすると Lean は広くなるので、処理系が通常の `List.length` のままでも P1 は保たれる、という向きは正しい。一方、精密にした行が完全一致を要する位置で Lean を狭める可能性は記録に無い。B1 で `StandardModelCoreBodies` の通常署名との一致が失敗し、篩を忘れる証明を足した経緯は、完全一致を読む箇所があることを示す。`#guard` は直接の呼び出しと callback の引数だけである。
- **修正案**: `List.length` を関数の値として渡す形（`List.map(f: List.length)` 相当）の受理の `#guard` を R40-L.01c か R40-L.11c の局所確認に足すか、R50 の全比較の対象に名指しして記録する。
- **確定の種類**: 実行で確かめる。

### 9（情報）P1 の照合で確かめたこと

- R40.02: `builtin_precise_scheme` の head・tail の型は Lean の `headSignature`・`tailSignature`（`headPredicate`・`tailPredicate`・`someField`）と述語・変数の番号・型引数・効果まで同じ。p260・p267 の `Primitive.provider` は `source0 = StandardHeadTail.builtins`。`precise_builtin_signature` は基が宣言と食い違えば内部の不具合にし、通常の型へ黙って戻さない。`type_independent_forget` は値の項を持たない頂上の forget だけを通し、Lean の `leFuel` の `.forget`（任意の型と述語で成り立つ）に対応するので、受理を広げない（所見1は狭める側の問題）。
- R40.17: `predicate_callee` は、公開名の直接の呼び出し（パイプの挿入・部分適用を除く）で、対象が局所・リテラル・符号付きリテラル・Unit・引数の無い構成子のときだけ一致の篩を付ける。Lean の `PredicateRowCollection.candidate`・`targetRow` の scalar の条件（`stripParens`・`valueOf?`・`toTerm?`）と同じで、大域の定数（`BindingKind::Const`）は値にしない。`isNaN` を除き、p177 の `Float32.isInfinite` を含めるのも `PredicateCalls.apiOfName` と同じ。Lean の取り出しの列の行（`PredicateAccessorTargets`）は処理系に無く、処理系が狭い。
- R40.03: `Map.replaceValues` の篩は `StandardMapReplaceValues.signature` と同じ形（名前の `%` の差は R50 への申し送りのとおり）。

### 10（情報）黙って弱める形の点検

derive の在庫（`schema.rs`）は篩型・述語・項を出し、写せない項・本体専用の変数（`Local`・`ArgSlot`）は `INVALID_SCHEMA` で断る。欄は `record_field_types` から読み、構成子と AST の欄数を照合する。R40.06d の `type_graph.py` は `and`・`true` 以外の述語、整数でない比較、`List.length(self)` 以外の項を `_MinimumError` で断り、例外を受けた record の費用を未確定のまま残して property の対象を拒否する。下限を 0 へ落とす経路は無かった。R40.06b の (c) の2行は R40.06c の読み出し元の変更で通ったと記録されている。`unwrap_or`・`=> true`・`continue`・`filter_map` で事実を落とす本番の追加行は見当たらなかった。

### 11（情報）試験の期待の出どころ

R40.01a は Lean の `checkedIntegerType`・`checkedLengthType`・`checkedIndexType` から、R40.02 は `headPredicate`・`tailPredicate` から、R40.17 は `Entry.result`・`FloatTest.predicate`・`ieeeClass` から期待を組み、各行に Lean の定義名を添えている。R40.11 も行ごとに Lean の規則名を添える。R40.06b・.06c は在庫の JSON を独立の読者で元の型へ戻して比べ、出力の写しを期待にしていない。R40.05a は Lean の読みに基づく期待で、Lean の実行の証拠ではないことを記録に明記している。

## A1〜A8 の判定（取りまとめが detail.md 第7節へ写す材料）

| 行 | 判定 | 根拠と申し送り |
|---|---|---|
| A1 | 確かめた形（宣言）。本体は案2 | R40.01a で `record_refinements` が Lean の述語と一致。本体は R40-L.01a2 の `Refinement.check` の形（所見4）。R40.01b・R40-L.01b・.01c が残る |
| A1b | 確かめた形 | 案 (i)。R40-L.03a で p262 を精密にした（四条件）。処理系の `List.length` の精密化は R40.01b |
| A2 | 確かめた形 | R40.02（表の型、Lean と同じ）。所見1を取り込みの前に確かめる |
| A3 | 確かめた形 | R40.04 |
| A4 | 確かめた形 | R40.03（取り込みは計画のとおり） |
| A5 | 確かめた形 | R40.05a の `Result.Error("empty interval")`（J-R40-7 案 B） |
| A6 | 一部確かめた形 | 整数・縮小器・変性は成立。List と String は空リテラルの長さで止まる（所見3）。文の if と return で書く（所見6） |
| A7 | 確かめた形 | R40.06b・.06c（在庫の篩型・欄・全体・別名）。所見7 |
| A8 | 止めた形（済み） | R40.06a。J-R40-12 は案 B で docs/todo へ |

signatures.md と detail.md 第7節は、どの枝でも計画の版のままである。群 A の完了条件（A 行の判定と signatures.md の未確定の欄の更新）は、取りまとめの作業として残っている。

## 総合の判定

**条件付き可**。P1 の違反は見つからなかった。取り込みの前の条件は、所見1を R40.02 のバイナリで確かめて処置すること（再現すれば直すか TODO-337 へ登録）、所見5の記録を足すこと。群 X と R40.05b・R40.01b の起動の前の条件は、所見2・3・4の計画の修正である。
