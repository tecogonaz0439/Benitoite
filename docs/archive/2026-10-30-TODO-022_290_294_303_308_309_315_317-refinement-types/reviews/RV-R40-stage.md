# RV-R40-stage 段 R40 の段末のレビューの報告（Claude）

2026-11-20。レビューアは Claude Opus 5.5 のサブエージェント（文脈なし）。対象は作業木 `<repo>`（枝 `m014/r40.final`、HEAD `9c2c2e3a11482f98bb9a7766c5aaf3ef4f206d70`）である。依頼の中身は ChatGPT Pro 向けの依頼文 `RV-R40-stage-chatgpt-request.md` と同じであり、その「見てほしい点」の順に見た。リポジトリと git の状態は変えていない。「改造」は `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/` を指す。

処理系の振る舞いは、作業木のビルド済みの `target/debug/benitoite`（HEAD とコードは同じ）で `check` と `run` を走らせて確かめた。探りの入力は作業木の外に置き、本書に本文を写した。`cargo build`・`cargo test`・`lake` は走らせていない。Lean の受理と拒否は、定義と既存の `#guard` を読んで推した（各所見に明記する）。

## 判定

**条件付きで可**。P1（処理系が Lean の実入口より多く受理する）の候補を1件見つけた（重-1）。括弧で囲んだ頭の呼び出しで、値だけのリストのリテラルの引数の長さを、処理系が依存する後続の引数の義務に使う。原因は一つの関数の頭の判定であり、修正は局所で済む見込みである。重-1 を直し、Lean の実入口で拒否を確かめることを条件とする。

## 所見の数

| 重さ | 件数 |
|---|---|
| 重 | 1 |
| 中 | 0 |
| 軽 | 1 |
| 情報 | 4 |

## 重

### 重-1 括弧で囲んだ頭の呼び出しで、リストのリテラルの引数を値として扱い、Lean が断る形を受理する（P1 の候補）

- **ファイルと関数**: `crates/benitoite/src/typeck/calls.rs` の `direct_value_head`（776行付近）。これを使う二か所: 引数の型付けで候補を選ぶ箇所（637行付近、`argument_candidate` と `value_candidate` の選択）と、期待型の具体化に使う値の項を集める箇所（757行付近）。導入は R40.15（`706810b4b`、群 B）である。
- **問題**: `direct_value_head` は `value_root(&call.callee)` で頭の括弧を外してから束縛の種類を見る。このため `(List.at)(…)` のような括弧で囲んだ頭も「直接の頭」と判定され、リストのリテラルを値とする `argument_candidate` が選ばれる。一方、全値・混在の経路の `direct_value_terms` は `range_callee`（裸の `Expr::Name` だけ）を要求するので、この呼び出しは間接の呼び出しのスロットの経路に入る。その経路のスロットの関係と期待型の具体化に、リストのリテラルの値の項（`Term::ListValue`）が入り、`with_list_value_lengths` が長さの事実を足す。
  - Lean の `directCallee`（`S/Desugar.lean` 77行）は「裸の名前だけを直接の頭にする。括弧は値の形を保つ」と定め、`.paren` の頭は `none` である。`S/CheckInfer.lean` の `.call` の `| none =>`（528行。`CheckOpenInfer.lean` は535行）は間接の呼び出しで、引数を `inferExprsFuel .related` で期待型なしに推論し、`bindValue` → `bindingAt?`（`S/CheckValueBinding.lean` 128行）で関係を付ける。`bindingAt?` は `e.valueOf?` を使い、`valueOf?` はリストのリテラルを値にしない（`argValueOf?` だけが値にする）。リストのリテラルの推論の型は `.list t`（`E_List`、637行）で長さの篩を持たない。したがって後続の引数の `List.length(xs)` を読む義務は、スロットの長さを知らずに失敗する。
  - 設計書も間接の呼び出しを除いている。01-12「呼び出し」（423行）は「この計画は、パイプ・部分適用・間接呼び出しには適用しない」、431行は括弧で囲んだ名前を「そのほかの呼び出し」とし、02-05（714行）は「間接の呼び出しは、従来のスロットの経路を使う」と書く。
  - Lean の既存の `#guard`（`S/ValueCallEntryExamples.lean` 205〜211行）も、括弧の頭 `.call (.paren identityHead) …` を `E_Call` の既存の規則の例として扱っている。
- **再現（処理系で実行した）**: 次の入力を `check` した。

```text
-- q01: 受理（終了0）。Lean は断ると推す
function main() -> Unit
 bind y <- (List.at)(xs: [1, 2], i: 1)
 ()
end function
```

```text
-- q11: 受理（終了0）。依頼の要求する逆変の位置の探り。Lean は断ると推す
function need(xs: List[Integer], g: function(x: Integer{v | v < List.length(xs)}) -> Unit) -> Unit
 ()
end function
function h(x: Integer{v | v < 3}) -> Unit
 ()
end function
function main() -> Unit
 (need)(xs: [1, 2, 3], g: h)
end function
```

```text
-- q09: 受理（終了0）。Lean は断ると推す
function need(xs: List[Integer], k: Integer{v | v = List.length(xs)}) -> Unit
 ()
end function
function main() -> Unit
 (need)(xs: [1, 2, 3], k: 3)
end function
```

  対照（全て処理系で実行した）:

| 入力 | 処理系 | 読み |
|---|---|---|
| `List.at(xs: [1, 2], i: 1)`（裸の頭） | 受理 | Lean も受理（R40-L.07c、`argValueOf?`） |
| `(List.at)(xs: [1, 2], i: 2)` | E0474 | 長さ 2 の事実を使って断っている（q01 の受理が長さの事実による証拠） |
| `(((List.at)))(xs: ([1, 2]), i: 1)` | 受理 | q01 と同じ |
| `(need)(xs: [1, 2, 3], k: 2)` | E0474 | 同上 |
| `bind xs <- [1, 2]` の後に `(List.at)(xs: xs, i: 1)` | E0474 | 局所なら長さを使わない |
| `bind f <- List.at` の後に `f(xs: [1, 2], i: 1)` | E0474 | 局所の頭はリストを値にしない |
| `(need)(n: 2, x: 1)`（`need(n: Integer, x: Integer{v \| v < n})`） | 受理 | スカラーは Lean の `bindingAt?` も関係を付けるので一致すると推す |

- **Lean の実入口に渡す形（取りまとめが確かめる用）**: q01 は `main` の本体が `.call (.paren (.funName "List.at" [Integer] [] [])) [some "xs", some "i"] [0, 1] (.cons (.list Integer (.cons (.literal 1) (.cons (.literal 2) .nil))) (.cons (.literal 1) .nil))` の形（宣言表に `List.at` の標準の宣言を足す入力。`AndConditionEntryExamples` の準備に倣う）。読みでは、`.call` の `| none =>` の枝で `valTelInfo` が `i` の義務 `0 <= 1 and 1 < List.length(y)`（y はリストのスロット、型 `List[Integer]`）を作り、証明書の有無によらず断る。q09・q11 も同じ枝で、`k` の `3 = List.length(y)`、`g` の逆変の `{v | v < List.length(y)} ⊆ {v | v < 3}` が示せない。（Lean を読んで推した）
- **影響**: 括弧で頭を囲む書き方は利用者・LLM ともに稀であり、実行時の誤り（範囲外の `getFront`）には至らない（`run` で q01 は終了0。実際の長さは2なので正しい）。ただし受理の範囲が形式化を越えるので、P1 の違反である。
- **修正の案**:
  1. `direct_value_head` を、括弧を外さず `call.callee` が `Expr::Name` のときだけ真にする（`range_callee` と Lean の `directCallee` に揃える）。あるいは `direct_value_terms` の頭の条件と一つの関数にまとめ、二つの判定がずれないようにする。中間表現の脱糖（`ir/desugar/exprs.rs` の `Callee::keeps_values`）も裸の名前だけを直接の頭にしているので、三者が揃う。
  2. `refinement_domains.rs` の `value_arguments_instantiate_dependent_calls`（または R40.15 の表）に、q01・q09・q11 を `Reject(E0474)` の行として足す。逆変の位置の q11 を必ず含める。
  3. Lean の `ListLiteralEntryExamples` か `ValueCallEntryExamples` に、q01 の形の拒否の `#guard`（証明書の有無の両方）を足す。

## 軽

### 軽-1 値の引数の「直接の頭」の判定が三か所で別々に書かれている

- **ファイルと関数**: 型検査の `calls.rs` の `direct_value_terms`（`Fn`・`BuiltinFn`・`Op`・`Method`、裸の名前）と `direct_value_head`（同じ種類、括弧を外す）、中間表現の `ir/desugar/exprs.rs` の `Callee::keeps_values`（裸の名前の `Fn`・`BuiltinFn`・`Field`・`Op`・`Tester`・`Method`・篩の検査）。
- **問題**: 重-1 は、この三つの判定の一つだけが括弧を外していたことによる。`Field`・`Tester` の差は R40.41 の申し送り3で「型検査が狭い側の差」と記録済みであり、受理には影響しない。ただし同じ概念（Lean の `directCallee`）を三か所で別々に書くと、次の変更でも同じずれが起こりうる。
- **修正の案**: 型検査の二つを一つの関数にまとめ、`directCallee` を引くコメントと、中間表現との差（`Field`・`Tester`）を一か所に書く。

## 情報

### 情報-1 混在の呼び出しのラムダの引数へ、引数のスロットを含む期待型が渡る（R40 の前から。R50 の比較の入力に）

- **ファイルと関数**: `generate.rs` の `expected_lambda_shape`（1699行）と、`calls.rs` の期待型の具体化（615行付近の `bind_parameter_terms`）。
- **内容**: R40.14c は、引数の位置の `match` に、期待型が `ArgSlot` を含むときは期待型を渡さないことにした（Lean の `.matchE` の結果型に引数のスロットを書けないため）。ラムダの引数の型にも同じ事情があるが、ラムダには期待型が渡る。次の入力は受理する（処理系で実行した）。

```text
function zeroE() -> Integer{v | v = 0}
 return 0
end function
function apply(n: Integer, g: function(x: Integer{v | v < n}) -> Unit) -> Unit
 ()
end function
function need(n: Integer, k: Integer{v | v < n}) -> Unit
 ()
end function
function main() -> Unit
 apply(n: zeroE(), g: lambda(x) need(n: 0, k: x) end lambda)
end function
```

  `x` の型は `Integer{v | v < ArgSlot(n)}` になる。Lean の `.lam` は引数の型を Γ で書くので、この型をそのままは書けない。Lean で `x: Integer{v | v < 0}` と書けば受理する見込みであり（`y = 0` の下で `{v | v < y} ⊆ {v | v < 0}`）、P1 の違反とは言えない。交換の書き出しがこの型をどう書くかは R50 の範囲である（`tests/desugar_export/refined.rs` は `$argSlot` の印を出す）。R50 の全比較の入力に、この形と、`zero()`（篩なし）に替えた拒否の対照を入れることを勧める。（読んで推した。処理系の受理と拒否は実行で確かめた）

### 情報-2 群 V の頭と値の扱いは、重-1 を除き Lean と一致すると読んだ

`direct_value_terms` と `refine_value.rs` の `value_candidate`・`argument_candidate`・`value_term`、中間表現の `direct_argument`・`argument_list_value`・`value_expression` を、Lean の `Expr.valueOf?`・`argValueOf?`・`Exprs.elementValues?`・`argPlan`・`directCallee` と照合した。括弧の値、符号付きリテラル（括弧を挟む負号を除く）、引数の無い構成子、値だけのリスト（入れ子・展開を除く）の範囲は三者で一致する。頭の種類（関数・組込み・操作・メソッド、辞書・範囲付きを含む）、名前付きの並べ替え、値でない引数のソース順の束縛も一致する。逆変の位置の探りとして、スロットを読む篩を関数型の引数に置いた次の形を、関数・メソッド・操作の三種の頭で走らせた（全て処理系で実行した）。

| 形（`apply(n: Integer, g: function(x: Integer{v \| v < n}) -> Unit)`、`h0: {v \| v < 0}`） | 処理系 |
|---|---|
| `apply(n: 0, g: h0)`、`apply(n: (0), g: (h0))`、名前の並べ替え `g:` を先 | 受理 |
| `apply(n: 1, g: h0)` | E0474 |
| `apply(n: zero(), g: h0)`（`zero` は篩なし） | E0474 |
| `apply(n: zeroE(), g: h0)`（`zeroE` は `{v \| v = 0}`） | 受理 |
| メソッド `Apply.apply(t: (), n: …, g: h0)`、操作 `fetch(n: …, g: h0)` の同じ4形 | 同じ判定 |
| `(apply)(n: 0, g: h0)`／`(apply)(n: zero(), g: h0)` | 受理／E0474 |

いずれも Lean の `E_CallDirectValues`・`E_CallDirect`・`E_Call` の読みと一致する。

### 情報-3 性能の対策 P1〜P3 は、読んだ範囲で受理・拒否・実行の結果を変えない

- **P1**（`context.rs` の `finish_refine_obligations` の近道と `trivial_context_closed`）: 近道の条件（行き先が篩の無い型引数の無い型で、出どころの基と等しい）では、`refine_check::value_route` が行き先の頂上が篩型のときだけ値の項を読むので、判定は常に `Accepted` である。値の項が局所を読むときは、読む局所の節が全て確定した型を持ち、鎖に一つだけある場合に限り文脈を省くので、E0407・E0474 を出す従来の経路を飛ばさない。`binding_entry_indices` の表は義務のループの中で値の文脈が増えない（`self.refine_obligations.iter()` の借用中に `push_value_context` を呼べない）ので古くならない。
- **P2**: 共有の述語（`SharedPred = Arc<Pred>`）を書き換える `make_mut`・`get_mut` は処理系に無い。
- **P3**（`runtime/list.rs`・`list/rrb.rs`）: 頭の先頭のずれ d は、`get`・`slice`（tail を含む）・`append`（d を保つ）・`concat`／`prepend`（`exact_parts` で d を落とす）・`cursor`（最初の葉で読み飛ばす）・`to_vec` の全てで扱われ、外部のモジュール（等しさ・表示・変換・ビルダー）は API だけを使う。`first_leaf_size` の厳密なノードの子の容量（`1 << shift`）も正しい。実行の確かめとして、長さ 100 のリストに tail を 31・32・33 回かけた値への添字・append・prepend・concatenate・reverse・take・drop・map・等しさ・contains、葉の境界をまたぐ連結と sort を `run` で走らせ、全て期待どおりの出力だった。

### 情報-4 その他、読んで問題を見つけなかった点

- 期待型の枝: `mark_expected_argument_branch` は引数の位置で `match` だけに期待型を渡し、`ArgSlot` を含む期待型を除く。レコード・構成子・`Option.Some` の引数、ブロック、パイプの左辺の `if` には期待型が渡らず E0474 になる（実行で確かめた）。引数の位置の `match` の腕の末尾の `if` は受理し、`.matchE` の結果型の下の `exprAs` と一致すると読んだ。
- Checked* の正規化は標準の三つの束縛の番号で照合する（`decls.rs` の `checked_records`）。三型は `@opaque` で、利用者の構築と更新は E0340 になる。依存する欄を持つ利用者のレコードの更新 `R(..r, xs: e)` は、他の欄の篩を検査し直して E0474 で断る（実行で確かめた）。
- `List.at` の安全な入口を、部分適用（E0477・E0476）、パイプ（E0474）、関数値（E0449）、篩を忘れる注釈の局所（E0474）で迂回できなかった（実行で確かめた）。
- 証明書の鍵: 健全性の定理は、読まれた証明書を全て `Certificate.check` にかけるので、鍵の振り方は受理の可否（P1 の側）にだけ効き、健全性の前提と結論に効かない、という記録の読みは正しい。`factIndex` は偽の枝の始まりを `outer + max width 1` だけずらし、`factIndex_true_ne_false` の前提（真の枝の事実の数 < outer + width）は `branchFacts_length`・`trueFacts_length` で与えている。`argumentObligation` は子の位置 3 で、`argumentObligation_ne_value`・`_injective`・`_ne_child` が値の位置・別の引数・他の子との重なりの無さを示している。（Lean を読んで推した）
- 判定の取りこぼし: R40 で足した型検査の差分を `unwrap_or`・`=> true`・`continue`・`filter_map` で探した。`continue` は E0407 の診断を出した後だけ、`.ok()` は前提を絞る計算の失敗を全前提へ戻すだけで、義務や事実を捨てて受理する形は無かった。

## 見た範囲と見なかった範囲

見た範囲: 依頼文の「最初に読むもの」のうち、`r40/results.md` 第15節、群 V（R40.38〜.41）と P12・P3 の results.md、R40.14c・R40-L.14g の results.md。型検査の `calls.rs`（`direct_value_terms`・`direct_value_head`・群 C の述語の結果型）、`refine_value.rs`、`generate.rs`（期待型の枝、`and` の事実、リストのリテラルの値）、`context.rs`（P1 の近道）、`refine_query.rs`（`listValueLength`）、`refine_lower.rs`（公開の射影）、`solve/layers.rs`（層の既定化とパイプの穴）、`decls.rs`（Checked*）、中間表現の `ir/desugar/exprs.rs` の呼び出しの部分、`runtime/list.rs`・`list/rrb.rs` の P3 の差分、交換の書き出しの `exchange.rs` の括弧・呼び出し・match・ラムダの部分。Lean は `S/Desugar.lean`（値と頭）、`S/CheckInfer.lean` の `.call`・`.list`・`.conCall`・`.and`、`S/CheckValueBinding.lean` の `bindingAt?`、`S/CheckInferCertificates.lean` の鍵の補題、`S/ValueCallEntryExamples.lean` の一部。標準のソースは `List.bnt`・`Range.bnt` と、Map・Set・Bytes・String・NonEmptyList の精密な署名の行。

見なかった範囲: 群 D（Codec・derive・Property）の生成物と道具、交換の書き出しの篩型の網羅（R40.34〜.36）、`inventory-final.md` の 176 名と Lean の契約の行の一行ずつの照合、層の決定（`solve/layers.rs`）の判定の全体と `Fail` の既定化の詳細（RV-R40.DF 中-1 で扱い済み）、解き手（`proof/`）と `Certificate.check` の推論の強さの全面の比較（R40 で足した `listValueLength` と真偽の葉だけを見た）、Lean の定理の証明そのもの、群 C の述語の結果型の Lean の行との字面の一致。

## 所要

約1時間40分（読む・探りの実行・報告の作成を含む）。
