# RV-R30.E R30 の群 E（R30.27a〜.33 と R30.31 のスタックの直し）の独立レビュー

2026-11-18。Claude（独立レビュー担当）。対象は `git log --first-parent cac463e41..m014/r30.31`（HEAD `7be24bcb7`）のうち、群 D のレビューの処置 R30.27a（`a70f102f9`）・R30.27b（`16b5f2b8c`）、R30.28（`0cd7f3487`）、R30.29（`73f83962e`）、R30.30（`102ee5ec0`）とその後の設計書の直し（R30.32 の `a94f980ac`、Lean L1 の取り込み `d4bf35bba`・`e7b74fc72`・`48c85113a` の 07-04・01-12）、R30.32（`048677829`・`4c39966d3`・`a94f980ac` と Codex のレビュー `RV-R30.32.md`）、R30.33（`79d5a39bd`〜`74b643209`）、R30.31 の `src/syntax/parser/types.rs` の直し（`7be24bcb7`）である。計画（`r30/units-de.md` の群 D・E、`plan.md` の「計画の変更と取りまとめへの確認点」の 2026-11-18 の行）、各単位の results.md、差分の本番のコードと試験、変更した設計書、Lean の定義の一部（`Surface/CheckFormation.lean` の `declaredTerm`、`Surface/Desugar.lean` の `ArgPlan`・`sequenceArgs`）を読んだ。

git の書き込み、Lean のビルドと `lake`、cargo の全件の実行はしていない。CLI は作業ツリーの debug の実行ファイル（`src/` のどのファイルより新しいことを確かめた）をそのまま使い、確かめたい形だけを `target/debug/benitoite check|run` で走らせた。cargo は試験の完全名の照合のために `cargo test -p benitoite --lib -- --list` を一度だけ実行した。一時の入力は作業用の一時ディレクトリ（以下 `<tmp>`）に置いた。サブエージェントは使っていない。

以下、改造のディレクトリを「改造」、`crates/benitoite/src/` を `src/`、`crates/benitoite/tests/` を `tests/` と書く。

## 結論

**条件付き可**。処理系が Lean の実入口より多く受理する形（P1 の違反）は、確かめた範囲では見つからなかった。ただし所見1の形は Lean の判定を確かめておらず、Lean が断るなら P1 の違反になる。R30.33 の静的な受理の比較（37行。比較できた36行で P1 の差0、`legacy-relative` は Lean が広い既知の差、`budget-whole-inner` は比較不能）は、比較不能の行を一致と数えていない。R30.32 の届く範囲だけの検査に、脱糖・実行が要求する標準の定義の漏れは見つからなかった。R30.31 のスタックの直しは意味を変えない。R30.28 の表の試験の完全名76件は全て実在する。RV-R30.32 の所見1・2は処置済みである。

ただし、群 D のレビューの処置に中の所見が二つ残る。

1. 所見1（中）: R30.27a の直しは、依存する引数を依存先より前に書いた形（名前付き引数を宣言と逆の順に書く形。01-02 で認めた書き方）に届かない。`g(r: Refinement.check(value: 4), n: 5)` は `check` が終了0、`run` が脱糖の段の `UnboundVariable(ArgSlot)`（終了3）になる。関数値の形と、依存先が値でない式の形も同じである。
2. 所見2（中）: R30.27b の直しは、汎用の関数の結果を束縛した局所に届かない。`bind v <- same(r: [1, 2])` の後の `Integer{x | x <= List.length(v)}` の注釈が、check の段の内部の誤り（`refinement predicate has an unbound variable`、終了3）になる。標準の `Pair.first` の結果、`String.characterCount` の形も同じである。

可とする条件は次の四つである。

1. 所見1・所見2を段末のレビューの前に直し、最小の入力を退行の試験の行にする（所見1は修正案の (A) か (B)。(B) は書ける形を狭めるので設計者に諮る）。
2. 所見3の 07-04 の At の二箇所を、R30.33 の後の状態（接続済みで、全比較の成功は確かめていない）に直す。
3. 所見4の inventory.md・denials.md の「Lean L1 の後の照合で見直す」を、R30.33 で確かめた範囲と残る範囲に書き換える。
4. 所見6の `budget-whole-inner` の申し送りを、段の集約（`r30/results.md`）と R50 の入力の一覧に写す。

## 所見の一覧

| # | 重さ | 場所 | 要旨 | 確度 |
|---|---|---|---|---|
| 1 | 中 | `src/ir/desugar/refinement_check.rs`（`call_arguments` の表）、`src/ir/desugar/exprs.rs` の `refinement_check_arguments` | 依存する引数を依存先より前に書く形で `Refinement.check` を使うと、`check` は終了0、`run` は脱糖の段の内部の誤り（終了3）。値・関数値・依存先が呼び出しの式の三形。R30.27a の試験は記述順が宣言順の形だけ | 実行で確認。Lean の判定は未確認（断るなら P1 の違反） |
| 2 | 中 | 型検査の篩の注釈の文脈（R30.27b の `typeck/context.rs`・`calls.rs` の `PendingCall::annotation_result`） | 汎用の関数（利用者の `same[T]`・`pick[T]`、標準の `Pair.first`）の結果を束縛した局所を篩の注釈で読むと、check の段の内部の誤り（終了3）。`0 <= measure` の成り立つ形でも同じ | 実行で確認。Lean の受理は `declaredTerm` の `.var` と measure の非負の読みによる |
| 3 | 軽 | `docs/design/07-quality/07-04-formal-semantics.md` の対応の表の「At の成功値の必須の受理」の行（577行）と「At の選択添字の局所の由来と受理」の後の段落（980行） | R30.33 の後も「規則と試験の対応の読解と Lean の実入口の正負の例で確かめた範囲」「Rust の交換器・専用の核の書き出しとの全比較は未接続」と書く。交換の接続と37行の受理の比較は済み、全比較の成功は確かめていない、が今の状態 | 読めば確定 |
| 4 | 軽 | `r30/r30.28/inventory.md`・`denials.md` の「Lean L1 の後の照合で見直す」の印（K03〜K05・K07〜K09・K11〜K14・B01〜B06・B09・B10・B14・T04、DET-R01・R08・R10・R11・R15・R17・R19・R20・R22・R23） | R30.33 の後も印がそのまま残る。どの行が何で確かめられ、何が残るかが表から読めない | 読めば確定 |
| 5 | 軽 | `tests/desugar_export/check_at.py` の `check_pair`、`tests/desugar_export/at_entry.rs` の `write_correspondence_export`、R30.33 results.md 続き7と取りまとめの締め | `at-core.json` は Rust の試験が同じ書き出しの JSON から作る写しで、比較器はその JSON に同じ写しを Python で当てて比べる。31か所の「対応」は同じ材料の二つの写しの一致であり、独立の証拠は `desugarDiff` の一致と定理 `AtDelta.core_agrees` である。記録がこの区別を書いていない | 読めば確定 |
| 6 | 軽 | `plan.md` の 2026-11-18 の決定の行、`r30/results.md`、R50 の行（`plan.md` の「結果とレビュー修正の管理」） | `budget-whole-inner` の比較不能と R50 の F-CONN への申し送りは決定の記録にしかない。段の集約と R50 の入力の一覧に無い。続き7の表の `budget-*` は既定37行の小さな予算の入力で、続き6の生成した入力と同じ名前 | 読めば確定 |
| 7 | 軽 | `docs/design/00-overview/00-04-glossary.md`、01-06・01-07・03-06・07-01 | 「At」（`Scope.checkPathInAt` の略称）と「起点」「起点付きの範囲」を章をまたいで術語として使うが、用語集に行が無い。03-06 の初出も略称を定義しない | 読めば確定 |
| 8 | 情報 | `src/typeck/reachable.rs`、`src/pipeline.rs` の `cli_entry_checks_reachable_standard_bodies_only` | 届く範囲の漏れは見つからない（下の「所見8」）。試験は標準の非公開の補助の名前（`mapFrom`・`filterFrom`）に結び付く | 読めば確定。一部は実行で確認 |
| 9 | 情報 | `src/syntax/parser/types.rs`（`7be24bcb7`） | 型引数と値引数の読み取りを別の枠へ移しただけで、呼ぶ関数・引数・順・誤りの伝え方は同じ。R30.31 の results.md はまだ無く、stack_probe の値は確かめていない | 読めば確定 |
| 10 | 情報 | 確かめて問題の無かった点 | 下の「所見10」の各項 | 読めば確定。一部は実行で確認 |

## 所見の詳細

### 所見1（中）: 依存先より前に書いた引数の `Refinement.check` が実行の前に内部の誤りになる

- 場所: `src/ir/desugar/exprs.rs` の呼び出しの脱糖は、引数を記述順に評価し（`refinement_check_arguments`）、評価済みの変数を `State.call_arguments` に `(呼び出しのノード, 宣言の位置)` で登録する。`src/ir/desugar/refinement_check.rs` は計画の `TermVar::ArgSlot { call, index }` をこの表で引く。依存先の引数が後に書かれていると、`Refinement.check` の引数を脱糖する時点で表に無く、`check_plan` が `UnboundVariable(ArgSlot ..)` を返す。
- 入力（`<tmp>/a1.bnt`）:

  ```benitoite
  import Benitoite.Unofficial.Refinement
  import Benitoite.Unofficial.IO.Console
  function g(n: Integer, r: Result[Integer{x | x < n}, Refinement.CheckError]) -> Boolean
    return match r with
      case Result.Ok(_) -> true
      case Result.Error(_) -> false
    end match
  end function
  function main() -> Unit uses Console.Write
    bind a <- g(r: Refinement.check(value: 4), n: 5)
    bind b <- g(r: Refinement.check(value: 6), n: 5)
    Console.writeLine("${a} ${b}")
  end function
  ```

- 実行:

  ```console
  $ target/debug/benitoite check <tmp>/a1.bnt; echo $?
  0
  $ target/debug/benitoite run <tmp>/a1.bnt; echo $?
  internal error: internal compiler error
     = note: the error occurred in the desugar stage
     = note: refinement check plan: UnboundVariable(ArgSlot { call: NodeId(36), index: 0 })
  3
  ```

  関数値の形（`<tmp>/a4.bnt`。`g(n: Integer, f: function(value: Integer) -> Result[Integer{x | x < n}, Refinement.CheckError])` を `g(f: Refinement.check, n: 5)` で呼ぶ）も `UnboundVariable(ArgSlot { call: NodeId(38), index: 0 })` で終了3、依存先が呼び出しの式の形（`<tmp>/a5.bnt`。`g(r: Refinement.check(value: 4), n: five())`）も同じだった。篩の義務だけの形（`<tmp>/a2.bnt` の `g(r: 4, n: 5)`、`r: Integer{x | x < n}`）は正しく実行し、`g(r: 6, n: 5)` は E0474 で断る。

- 規則との関係: 01-02「名前付き引数と関数型」は「指定順は宣言順と異なってよい」とし、01-08 は「明示引数の式をソース順に一度ずつ評価する」とする。型検査はこの形を通すので、「型検査を通ったプログラムは終了状態3で止まらない」を破る。R30.27a の results.md の所見1の処置（「囲む呼び出しの引数を記述順に一度ずつ評価し」）は、依存先が先に書かれていることを暗に前提にしている。02-05・02-06 の「評価済みの先行する呼び出し引数」の記述はこの前提を書いているが、型検査はそれを要求していない。
- Lean: 確かめていない。`Surface.Desugar` の `ArgPlan`・`sequenceArgs` は固定式を記述順に let にする。Lean が名前付き引数を宣言順に並べ替えた表層を型付けし、依存先の値の項（ここではリテラル 5）で `Tel.instantiate` するなら受理する。Lean が断るなら、処理系の `check` の受理は P1 の違反である。
- 試験: `tests/refinement_domains.rs` の `refinement_check_in_dependent_arguments` と `refinterp::tests::refinement_check_in_dependent_arguments_matches_vm` は、b4・b5 の記述順（`n` が先）の行だけを持つ。
- 修正案（どちらかを選ぶ）:
  - (A) `Refinement.check` は純粋なので、引数の値（`value` の式）を記述順に評価して変数に束縛し、検査（δ の適用）は全引数の評価の後、呼ぶ直前に行う。関数値の形も、ラムダの値を全引数の評価の後に作る（純粋な値の生成の順を変えても観測できない）。こうすれば依存先の値は必ず束縛済みになる。
  - (B) 型検査で、`Refinement.check`（値か関数値）の期待型が、記述順で後の引数の `ArgSlot` を含むなら断る。書ける形を狭めるので、Lean の判定を確かめてから設計者に諮る。
  - どちらでも、a1・a4・a5 を既存の二つの表の試験の行に足す（(A) は受理と Ok・Error の行、(B) は型検査の拒否の行）。
- 確度: 処理系の振る舞いは実行で確認した。Lean の判定は未確認。

### 所見2（中）: 汎用の関数の結果の局所を読む篩の注釈が check の段の内部の誤りになる

- 場所: R30.27b は、注釈の文脈を作るときに「未解決のパターンの型変数から記録済みの値の由来を辿って型を渡す」処理と、`PendingCall::annotation_result`（既知の署名の結果の外形を読む）を足した（`src/typeck/context.rs`・`src/typeck/calls.rs`）。結果の外形が型変数 `T` の汎用の関数では、注釈の時点で局所の型が決まらず、`src/typeck/refine_lower.rs` の束縛の無い変数の誤りに戻る。
- 入力（`<tmp>/b6.bnt`）:

  ```benitoite
  function same[T](r: T) -> T
    return r
  end function
  function main() -> Unit
    bind v <- same(r: [1, 2])
    bind a: Integer{x | x <= List.length(v)} <- 0
    ()
  end function
  ```

- 実行:

  ```console
  $ target/debug/benitoite run <tmp>/b6.bnt; echo $?
  internal error: internal compiler error
     = note: the error occurred in the check stage
     = note: refinement predicate has an unbound variable
  3
  ```

  `pick[T](a: T, b: T) -> T` の結果の String を `String.characterCount(s)` で読む形（`<tmp>/b7.bnt`）、標準の `Pair.first(p)` の結果の List を読む形（`<tmp>/b8.bnt`）も同じだった。`<- 2` にした形（`<tmp>/b2.bnt`）も終了3である。非汎用の `List.reverse`・`List.map` の結果（`<tmp>/b3.bnt`・`b4.bnt`）は終了3にならず E0474 で断り、注釈付きの局所（`<tmp>/b5.bnt`）も E0474 である。

- Lean: `CheckFormation.declaredTerm` の `.var` は `Γ.Readable i` だけを要求し、局所の型は推論した型（ここでは `List[Integer]`）である。R30.27b の results.md の h0・Set・String の行と同じく、`0 <= measure` は `BuiltinSchema.candidates` の `measureNonnegative` で示せるので、b6・b7・b8 は受理されると読める。処理系は狭い側で止まるので P1 には反しない。
- 計画との関係: units-de.md R30.27b の完了条件は「e2・h0 とその変種（関数値を直接渡す形、`List.length` 以外の局所を参照する形）が終了 3 にならない」である。局所の出どころが汎用の関数の結果である形は変種に当たる。R30 の開始版でも終了3かは確かめていない。
- 修正案: 注釈の文脈を作る前に、局所を束縛した呼び出しの型引数の解決を済ませるか、`annotation_result` が型変数の結果を返すときは、その呼び出しの推論の結果（制約の解）を読む。解けないときは内部の誤りにせず、E0469（局所の型が整数・コレクションとして観測できない）と同じ診断で断る。b6・b7・b8 を `refinement_annotations_read_inferred_locals` の表の受理の行に足す。
- 確度: 処理系の振る舞いは実行で確認した。Lean の受理は定義の読みによる（Lean は実行していない）。

### 所見3（軽）: 07-04 の At の二箇所が R30.33 の前の状態のまま

- 場所: `docs/design/07-quality/07-04-formal-semantics.md` の対応の表の「At の成功値の必須の受理」の行の右の欄（577行。取りまとめが `d4bf35bba` で直した行）と、「At の選択添字の局所の由来と受理」の後の段落（980行。`b7937f3fc` の Lean L1 D4 の行）。
- 内容: 577行は「両者の受理の一致は、規則と試験の対応の読解と Lean の実入口の正負の例で確かめた範囲であり、交換による全入力の比較ではない」、980行は「Rust の交換器・専用の核の書き出しとの全比較は未接続である。Rust の85受理入力・55拒否入力の対応の分類と、実入口で検査した代表例を…」と書く。R30.33 の後は、corpus 17 の交換が At・範囲変数・節の範囲の束縛を書き出し、`check_named.py` の最終の読者が At の対応の比較（`check_at.py`）を呼ぶ。37入力の書き出しを `surfaceCheck` に渡した受理の比較も済んでいる。「未接続」は今の実装と食い違う。
- 修正案: 577行を「Rust の書き出した At の37入力を Lean の実入口で比べ、比較できた36入力で Rust だけが受理する入力は無かった。全入力の全比較の成功は確かめていない」の趣旨に、980行を「交換の書き出しと比較器は接続済みであり、全比較の成功は確かめていない」の趣旨に直す。後の段（R50）の予定は書かない（設計書の規約）。
- 確度: 読めば確定。

### 所見4（軽）: 再棚卸しの表の「Lean L1 の後の照合で見直す」が R30.33 の後も残る

- 場所: `r30/r30.28/inventory.md`（基準 `851987f53`）の K03〜K05・K07〜K09・K11〜K14・B01〜B06・B09・B10・B14・T04 と、`denials.md` の DET-R01・R08・R10・R11・R15・R17・R19・R20・R22・R23。冒頭の段落も「この表をもって P1 の既知の差を閉じない」とする。
- 内容: R30.33 は (1) 静的な受理の37行の比較（At の射影・拡大の正負、起点付き・secrets・範囲変数、式内、節、未知、予算、旧規則と Http）、(2) `AtDelta.core_agrees` に基づく At の31か所と A/B の1か所の脱糖の対応、(3) `core-runtime.lean` による A/B の δ と専用核の九欄の一致、を確かめた。一方で `budget-whole-inner`、全比較、実行時の At の九欄の全入力の比較は残る。印のままでは、たとえば K03（At の解析・解決・所属の順）は (3) の A/B の1入力だけ、K08・B01〜B06（File の六操作）は R30.33 で比べていない、といった違いが読めない。
- 修正案: 印の行ごとに「R30.33 の受理の比較の行名／脱糖の対応／実行時の A/B のどれで確かめたか」と「残る範囲（全比較、`budget-whole-inner`）」を書く。冒頭の段落も、群 C の受理差（非 Top の射影・拡大）が Lean L1 と R30.33 で閉じたことを書き、P1 の既知の差として残るものを `legacy-relative`（Lean が広い）と比較不能の行に限る。
- 確度: 読めば確定。

### 所見5（軽）: At の対応の比較は同じ書き出しの二つの写しの一致である

- 場所: `tests/desugar_export/at_entry.rs` の `write_correspondence_export` は、交換の corpus の JSON から `dedicated_at` で専用核の表示を作り `at-core.json` に書く。`tests/desugar_export/check_at.py` の `check_directory` は、同じ corpus の JSON（`original`）に Python の `dedicated` を当てて `at-core.json` と比べる。Lean の `desugarDiff` が一致と報告した定義では `expected = original` なので、二度目の `check_pair` も同じ比較である。
- 内容: この比較が確かめるのは、Rust と Python の二つの写しが一致することと、公開の At の呼び出しが三入力・範囲一つ・型引数と効果引数なしの形であることである。Lean の専用核を Lean が作って比べるものではない。「Lean の At の核と処理系が対応する」ことの独立の証拠は、`desugarDiff` の定義の一致と、その形に定理 `AtDelta.core_agrees` を当てられることである。比較の結果は正しいが、results.md 続き7と取りまとめの締めの「`AtDelta.core_agrees` に基づく比較器の対応は、31 か所の At と動的な A/B の 1 か所で成功した」は、独立の比較が31か所で一致したと読まれうる。
- 修正案: results.md の取りまとめの締めに、比較の中身（`desugarDiff` の一致＋形の検査、写しは同じ書き出しから作る）を一文で書く。必要なら、`check_at.py` の `dedicated` の入力を Lean の `desugarDiff` の報告の `expectedDefinition`（Lean が作った核）に常に取り、Rust の写しと比べる形にすると、一致した定義でも Lean の側の材料を使える。
- 確度: 読めば確定。

### 所見6（軽）: `budget-whole-inner` の申し送りの置き場所

- 場所: `plan.md` の「計画の変更と取りまとめへの確認点」の 2026-11-18 の行（R50 の F-CONN の入力に含める）。`r30/results.md`（段の集約）と、`plan.md` の「結果とレビュー修正の管理」の R50/F-CONN の行、検査の割り当ての F-CONN の行には無い。
- 内容: 比較不能の扱い自体は正しい。`compare.py` は時間切れを `classification: "timeout"`・`matches: false`・終了124で保存し、報告の欠落と終了0/1以外を `unavailable`、予算を差し替えた行を `budget-unconnected` にして、いずれも一致に数えない。全体の終了も全行の一致でだけ0になる。続き6の最終の表と取りまとめの締めも、比較できた36行と比較不能の1行を分けている。ただし、R50 の担当が読む一覧に入力が載っていないと、F-CONN で落ちうる。また、続き7の対応の表の `budget-at-limit`・`budget-past-limit`・`budget-whole-inner` は既定の37行の小さな予算の入力で、続き6の生成した既定予算の入力と同じ名前である（続き7の本文は区別を書いている）。
- 修正案: R50/F-CONN の行（又は R50 の単位の入力の表）と `r30/results.md` に、`budget-whole-inner` の生成の台本（`r30/r30.33/generate-budget.py`）、Rust の拒否（`E0519`、`whole operations limit`）、Lean の実入口の600秒の打ち切りを写す。続き7の表の行名に「（小予算）」を添える。
- 確度: 読めば確定。

### 所見7（軽）: 「At」と「起点」が用語集に無い

- 場所: `docs/design/00-overview/00-04-glossary.md`。01-06（「At の Result を一度保存し」）、01-07（「起点付きの範囲」）、02-05・02-08、03-06（「起点付きの範囲も検査する At」）、07-01（「At は、渡された `PathBases` が保持する σ で」）。
- 内容: R30.30 は用語集に「範囲の式」「パス変数」「入口のルートディレクトリ」「PathBases」を足したが、章をまたいで使う「At」（`Scope.checkPathInAt` とその検査の略称）と「起点」（path base。`PathBase` の root・cwd・home・work・tmp）、「起点付きの範囲」が無い。03-06 の初出も「At」が何の略かを書かない（表の `checkPathInAt` の行で推測できるだけ）。用語集の「パス変数」の定義は「起点の記号」と書き、「起点」自体を定めていない。
- 修正案: 用語集に「起点、起点付きの範囲」（原語 path base、based range。`PathBase` の五つと定める章 01-07）と「At」（`Scope.checkPathInAt` の略。定める章 03-06）の行を足し、03-06 の初出で「`checkPathInAt`（以下 At）」と書く。
- 確度: 読めば確定。

### 所見8（情報）: R30.32 の届く範囲だけの検査

- 起点（`DESUGAR_ROOTS`）: 脱糖・コード生成・実行が名前で引く標準を `stdlib("…")`・`"Benitoite.…"` で全て探した。本体を持つ関数を引くのは `Failure.raise`・`List.concatenate` と `Refinement.check`（宣言だけの組込み）であり、ほかは構成子（`std_ctor`）、組込み（`table_builtin`・`named_builtin`・`lookup_builtin`、`runtime/assert.rs` の Assert）、型の名前、型検査の内部の照合、`SourceLocation.here`（型検査の前の展開）である。`Trait.Show.show` は型クラスのメソッドの束縛で、実装は辞書から辿る。02-05 の列挙と `DESUGAR_ROOTS` は一致する。
- 辞書: 式の辞書、`try … or die` の Show、届いた実装と利用者の実装の上位の辞書、`DictExpr::Impl.args`（制約の辞書）を辿る。RV-R30.32 の表のとおりである。
- 実行の確認: CLI（`StdlibBodies::Reachable`）で、`Refinement.check` の List の目標と `CheckError` の Show（`Trait.Show.show` と `try … or die` の原因の表示）を通る入力（`<tmp>/p1.bnt`、出力 `Refinement.CheckError(List[Integer]{xs | 0 < List.length(xs)})` と終了1の明示の失敗）、関数値の `Refinement.check` を `List.map` に渡し `List.filter`・`Map.fromList`・`List.sort` と List の Show を使う入力（`<tmp>/p2.bnt`、出力 `2` と `2 [1, 2, 3]`、終了0）を実行し、`missing …` の内部の誤りは出なかった。golden の実行器は `cli::execute` を通るので、golden の全件が CLI の届く範囲の経路を通る（取りまとめの work で成功）。一方、`tests/refinement_domains.rs` の `run_refinement` は `pipeline::check_text`（全検査）を使うので、`Refinement.check` を CLI の経路で通す試験は無い。上の二入力の形を golden に一つ置くと、この経路も既定の試験で守れる。
- 試験の結び付き（test-audit）: `pipeline::tests::cli_entry_checks_reachable_standard_bodies_only` は List の非公開の補助 `mapFrom`・`filterFrom` の名前で「届いた／飛ばした」を確かめる。標準の List の実装を組み替えると壊れるが、観測している契約（呼ばない本体を飛ばし、飛ばしてもコード生成まで通る）は正しい。公開の関数（`map` と `filter`）だけで確かめる形に寄せると、実装の詳細への結び付きが減る。
- RV-R30.32 の処置: 所見1（設計書）は 02-01・02-05・02-06 に反映され、参照のコメントも「検査の単位と手順」に直った。所見2（試験だけのラッパー）は `check_text_reachable` を消し、試験を `pipeline` の試験のモジュールで本番の `check_reachable` を通す形に移した。コメントも実行の比較を約束しなくなった。所見3（再走査）は必須の修正にしない判断のままで、本書も同じ評価である。

### 所見9（情報）: R30.31 のスタックの直し

- `parse_named` の型引数の `comma_list` の呼び出しを `#[inline(never)]` の `read_type_arguments` へ、値引数の `parse_args` と `check_value_args` を `#[cold]`・`#[inline(never)]` の `read_value_arguments` へ移しただけである。呼ぶ関数・引数・順序・`?` による誤りの伝え方、`read_value_args && p.at(LParen)` の条件、`finish_named` へ渡す値は同じなので、構文解析の結果と診断は変わらない。`#[cold]` は最適化の手掛かりで意味に関わらない。AGENTS.md「再帰の深さ」の書き方（大きな分岐の中身を `#[inline(never)]` の補助へ分ける）に合う。
- 確かめていないこと: R30.31 の results.md は未作成で、stack_probe の list-type の値と、R10b の最後の値からの差（測りの刻み三つ以内か）は確かめていない。`pipeline` の `stages_fit_the_measured_stack_` の list-type の試験は既存の `assert_stages_fit_measured_stack(&["list-type", "function-type"])` が受け持つ。

### 所見10（情報）: 確かめて問題の無かった点

- 群 D のレビューの処置（R30.27a）: 所見1の b4・b5（記述順が宣言順の形）、所見2の (a) 篩の無い目標と (b) 篩付きの入力の受理、芯の違う目標と内側の篩を作る目標の拒否、所見3の E0407 の重なりの解消、所見4の偽造の表の U の行（String→PathIn、狭い PathIn、String→PathBases の拒否、既存の PathBases の受理）は、試験の表と results.md のとおりである。02-05 の診断の表から E0821 の行は消え、02-10 に欠番と書き、`diag/codes.rs` も欠番のコメントを残す。
- R30.27b: e2・関数値・汎用の関数を重ねた形・h0・Set・String・整数・幅付き整数の局所の受理と、上限を超える・負の長さ・sort の違い・整数でない局所の拒否の行がある。`bind limit <- 5` の局所を読む注釈を受理に変えた根拠（`declaredTerm` の `.var` は `Γ.Readable` だけ）は Lean の定義の読みと一致する。整数でない局所（関数値）の E0469 は sort の検査で断る形で、P1 に反しない。
- R30.28: inventory.md・denials.md の試験の完全名76件について、関数の定義の実在と、lib の名前（`cargo test --lib -- --list` の2,113件）・統合のターゲットのファイル（`#[path]` と `include!` を含む）との対応を全て確かめた。欠けは無い。行数は 2.1節14・2.2節14・2.3節6で計34である。
- R30.29 とその後: R30.29 の後の変更（`16b5f2b8c..HEAD` の `src/`）に、`as` の数値の変換の追加は0行、中核（`types`・`proof`）から実行時・外部への参照は0行だった。追加の `unwrap` は全て試験のモジュールの中である。
- R30.30 と後の直しの設計書: 01-06 の At の添字の選択・PathBases・`Refinement.check` の許容と推論、01-07 の起点・相対形・secrets の表と被覆、03-06 の At の検査の順・AtDetail の九欄と公開の保存型（`prelude/stdlib/Scope.bnt` の宣言の順と一致）、03-07 の File の六操作と `Process.pathBases`、03-10 の外部の結果の全入れ子の検査、07-01 の保証の範囲、02-05 の標準の本体の検査の範囲（起点の列挙・全検査の入口）、02-08・02-09 の範囲の値・`Refinement.check`・外部の結果・σ の固定と R0302 は、実装と一致する。後の予定の文、【未決】【要検証】、docs/todo へのリンクは無い（docs/todo は「docs/todo の TODO-341」の文字の参照だけ）。変更した15章と 01-12 の相対リンクと見出しの参照は、数式の表記の誤検出を除いて全て解決した。
- R30.33 の比較の数え方: `compare.py` と `check_at.py` は、準備の失敗・報告の欠落・定義の件数の欠落・`excluded`・`outOfScope`・裸の At の頭・空の行集合を一致に数えない。拒否の行は受理の対照を書き出して元の表層へ戻すが、戻しの誤りは Rust が断る行にしか及ばないので、P1 の差（Rust が受理し Lean が断る）を隠さない。
- 計画の決定との関係: 全比較（`scripts/check-formal.sh`）は R30.33 で行わず R50 の F-CONN に任せる、`budget-whole-inner` は比較不能として記録する、`Http.Response` は Lean を処理系の record に合わせる、の三つの決定に反する変更は無い。

## 処置の確認（Opus、2026-11-18）

対象は単位 R30.34 の `134c362c0..6793400c7`（`274a84834` の単位の追加と `6793400c7` の処置）と記録 `r30/r30.34/results.md` である。本番の差分（`src/ir/desugar/refinement_check.rs`・`exprs.rs`、`src/typeck/calls.rs`・`context.rs`）、試験の差分、設計書と改造の記録の差分を読んだ。CLI は作業ツリーの debug の実行ファイル（`6793400c7` の後にビルドされ、`src/` のどのファイルより新しい）で、前回の再現の入力と新しい変種だけを `check`・`run` で走らせた。cargo・Lean・git の書き込みは使っていない。

### 結論

**条件付き可**。所見3〜7の処置は可である。所見1・2の処置は、本書が示した最小の入力（a1・a4・a5、b2・b6・b7・b8）を全て直し、試験の表の行もある。ただし、どちらも同じ種類の形が残る（下の N1・N3）。また、`Refinement.check` を使わない逆順の名前付き引数で、型検査の義務の照会が内部の誤りになる形を見つけた（N2。R30.34 の差分の外）。

可とする条件は次の二つである。

1. N1・N3 を段末のレビューの前に直す。N1 で一部の形を断る案を選ぶなら、書ける形を狭めるので設計者に諮る。どちらも本書の入力を既存の表の行に足す。
2. N2 を R30 で直すか docs/todo に登録するかを設計者に諮る。登録するなら最小の入力（x1・x5）を写す。

### 処置ごとの判定

| 所見 | 処置 | 判定 | 根拠 |
|---|---|---|---|
| 1 | 依存する引数を宣言の位置で対応付け、`Refinement.check` の入力は記述順に評価し、検査と捕捉の生成を全引数の評価の後へ回す。逆順の値・関数値・依存先が呼び出しの式の三行を、VM 二方式と参照インタプリタの表に追加 | 一部可（N1 が残る） | a1・a4・a5 は終了0。評価の順と回数も試験が観測する（`observed` の `4 → 5 → 6 → 5`）。延期の判定（`check_argument_name`）が、引数そのものが `Refinement.check(...)`（穴なし）か `Refinement.check` の名前の形だけを認めるため、入れ子・パイプ・部分適用は従来の経路に落ちる |
| 2 | 実引数と宣言のパラメータの型の対応から、注釈に渡す結果の外形を読む。位置指定でその場で解決する呼び出しも記録 | 一部可（N3 が残る） | b6・b7・b8 は終了0、b2（値2）は E0474。`same(r: same(r: [1, 2]))`・`same(r: Set.fromList(..))`・`Option.unwrapOr` の結果も受理して実行した。型変数がパラメータの型の入れ子の位置にだけ現れる汎用の関数は、まだ内部の誤り |
| 3 | 07-04 の577行・980行を、37入力の受理の比較（比較できた36入力で Rust だけが受理する入力は無い、1入力は比較不能）と、交換と比較器の接続済み・全比較は未確認に直した | 可 | 後の段の予定を書かず、今の状態だけを書く。所見5の区別（同じ書き出しの二つの写し、独立の根拠は `desugarDiff` と `AtDelta.core_agrees`）も入った |
| 4 | inventory.md・denials.md の印を、行ごとの証拠（受理の比較・脱糖の対応・A/B の実行）と残る範囲に書き換えた | 可 | 旧い印は0件。K03 は A/B の一入力だけ、K08・B01 は R30.33 で比べていない、と区別して書く。番号・順・入口・試験の欄は保たれている |
| 5 | R30.33 の続き7と取りまとめの締めに、比較の中身と独立の根拠を書いた | 可 | — |
| 6 | `r30/results.md` と `plan.md` の R50/F-CONN の行に `budget-whole-inner` の生成の台本・Rust の拒否・600秒の打ち切りを写し、続き7の表の行名に「（小予算）」を付けた | 可 | — |
| 7 | 用語集に「起点」「起点付きの範囲」「At」の行を足し、03-06 の初出で「`Scope.checkPathInAt`（以下 At）」と書いた | 可 | — |

### 新しい所見

| # | 重さ | 場所 | 要旨 | 確度 |
|---|---|---|---|---|
| N1 | 中 | `src/ir/desugar/refinement_check.rs` の `check_argument_name`・`refinement_check_arguments_deferred` | 逆順の名前付き引数で、`Refinement.check` が引数の直下に無い形はまだ `check` が終了0、`run` が脱糖の段の `UnboundVariable(ArgSlot)`（終了3）。四形とも、記述順が宣言順なら終了0で正しく実行する | 実行で確認 |
| N2 | 中 | 型検査の篩の義務の照会（R30.34 の差分の外） | `Refinement.check` を使わなくても、依存する引数を依存先より前に書き、その式が値でない（構成子・汎用の関数・`Result.map`）と、check の段の内部の誤り `refine obligation query failed: IllSorted(UnboundVar(ArgSlot ..))`（終了3）。記述順が宣言順なら終了0か E0474 | 実行で確認。R30 の開始版でも同じかは未確認 |
| N3 | 中 | `src/typeck/calls.rs` の `annotation_result` の外形の読み取り | 型変数がパラメータの型の入れ子の位置にだけ現れる汎用の関数（`wrap[T](xs: List[T]) -> T`）の結果を篩の注釈で読むと、check の段の `refinement predicate has an unbound variable`（終了3） | 実行で確認。Lean の受理は所見2と同じ読み |
| N4 | 情報 | 同上 | 汎用の関数値の呼び出し結果の整数の局所（`bind f <- same(r: lambda ..)`、`bind v <- f(value: 3)`）を読む注釈は E0469 で断る。Lean は形成を通して `0 <= v` を示せず断ると読めるので、どちらも拒否で P1 に反しない。診断の種類だけが違う | 実行で確認 |

#### N1（中）: 引数の直下に無い `Refinement.check` の逆順の形

共通の宣言は所見1の `g` と、関数値を受ける `h(n: Integer, f: function(value: Integer) -> Result[Integer{x | x < n}, Refinement.CheckError]) -> Boolean`（`f(value: 4)` の Ok/Error を返す）、`same[T](r: T) -> T` である（`<tmp>/v1.bnt` ほか）。

| 入力 | 逆順（`n` が後） | 記述順が宣言順（`n` が先） |
|---|---|---|
| v1 `g(r: same(r: Refinement.check(value: 4)), n: 5)` | check 0、run 3（`UnboundVariable(ArgSlot ..)`） | run 0、出力 `true` |
| v2 `g(r: 4 \|> Refinement.check, n: 5)` | check 0、run 3（同上） | run 0、`true` |
| v3 `h(f: Refinement.check(value: _), n: 5)` | check 0、run 3（同上） | run 0、`true` |
| v5 `h(f: same(r: Refinement.check), n: 5)` | check 0、run 3（同上） | run 0、`true` |

- 原因: `check_argument_name` は、括弧を外した引数が `Refinement.check` の名前か、穴の無い `Refinement.check(...)` の呼び出しのときだけ延期の経路を選ぶ。パイプ・穴のある部分適用・ほかの呼び出しの中の `Refinement.check` は通常の `eval` に落ち、依存先がまだ評価されていない。02-06 の「通常の呼び出し・関数値・部分適用・パイプのいずれも同じ計画を…渡す」「引数の式と検査の入力は記述順に一度ずつ評価し、純粋な検査と検査関数の捕捉は全引数の評価後に作る」は、この四形では成り立たない。
- 修正案（どちらかを選ぶ）: (A) パイプと穴のある部分適用は直接の形と同じく延期の対象にする（どちらも純粋な検査か検査関数の生成になる）。ほかの呼び出しの中の形（v1・v5）は延期できないので、(B) 型検査で、`Refinement.check` の期待型が記述順で後の引数の `ArgSlot` を読み、その出現が延期できる形でなければ断る。(B) は書ける形を狭めるので設計者に諮る。いずれも v1〜v5 を `refinement_check_in_dependent_arguments` と参照インタプリタの表の行に足す（(B) の行は型検査の拒否の表へ）。

#### N2（中）: 逆順の名前付き引数で型検査の義務の照会が内部の誤りになる

共通の宣言（`<tmp>/x1.bnt` ほか）:

```benitoite
function k(n: Integer, r: Integer{x | x < n}) -> Integer
  return r
end function
function m(n: Integer, r: Result[Integer{x | x < n}, String]) -> Integer
  return match r with
    case Result.Ok(v) -> v
    case Result.Error(_) -> 0
  end match
end function
function same[T](r: T) -> T
  return r
end function
```

| `main` の `bind a <- …` | 結果 |
|---|---|
| x1 `k(r: same(r: 4), n: 5)` | check の段の内部の誤り `IllSorted(UnboundVar(ArgSlot { .., index: 0 }))`、終了3 |
| x2 `k(n: 5, r: same(r: 4))` | 終了0 |
| x5 `m(r: Result.Ok(4), n: 5)` | 終了3（同上） |
| x3 `m(r: Result.map(r: ok4(), f: ..), n: 5)` | 終了3（同上） |
| x4 `m(n: 5, r: Result.map(r: ok4(), f: ..))` | E0474、終了2 |

リテラルを直接渡す `k(r: 4, n: 5)`（所見1の a2）は正しく実行する。依存する引数の式の結果型に `ArgSlot` が残ったまま、依存先の値の関係が義務の文脈に入る前に照会を作っていると読める。R30.34 の差分の外で、RV-R30.D 所見5（R30.27b）と同じ種類の内部の誤りである。docs/todo に同じ項目は見当たらない。修正案: 照会を作る前に、宣言の位置で全引数の値の関係を文脈に積む（Lean の `CheckInfer.inferExprFuel` の `.call` が `bindParams` で全引数を積むのと同じ）。直すなら x1・x3・x5 を `refinement_domains` の表に、直さないなら docs/todo に x1・x5 を登録する。

#### N3（中）: 入れ子の位置の型変数の汎用の関数

入力（`<tmp>/y7.bnt`）:

```benitoite
function wrap[T](xs: List[T]) -> T
  return match xs with
    case [x] -> x
    case _ -> wrap(xs: xs)
  end match
end function
function main() -> Unit
  bind v <- wrap(xs: [[1, 2]])
  bind a: Integer{x | x <= List.length(v)} <- 0
  ()
end function
```

```console
$ target/debug/benitoite run <tmp>/y7.bnt; echo $?
internal error: internal compiler error
   = note: the error occurred in the check stage
   = note: refinement predicate has an unbound variable
3
```

`head[T](xs: List[T], d: T) -> T` を `head(xs: [[1, 2]], d: [])` で呼ぶ形（`<tmp>/y3.bnt`）も同じだった。標準の `Option.unwrapOr(o: .., fallback: [])` は `fallback: T` が頭を与えるので終了0である。処置は「実引数との対応から型の頭を読む」ので、`T` が `List[T]` の内側にだけ現れると頭が決まらない。修正案: 外形の読み取りで実引数の型とパラメータの型を構造で照合し、入れ子の位置の型変数も束縛する。読めないときは内部の誤りにせず、所見2の修正案のとおり E0469 で断る。y7・y3 を `refinement_annotations_read_inferred_locals` の受理の行に足す。

### 確かめて問題の無かった点

- 所見1の処置は、延期した検査を宣言の位置の順に並べるので、後の検査が前の検査の結果を読む場合も束縛済みになる。入力の式の評価は記述順のままで、評価し直さない。延期の経路は `#[inline(never)]` の補助に分かれ、通常の引数の経路の枠を増やさない（results.md の stack の記録と `stages_fit_the_measured_stack_` の5件の成功）。
- 所見2の処置は、注釈に渡す外形を読むだけで、通常の制約と篩の義務の生成は変えない。b2（値2）は E0474 で断り、篩の義務を捨てていない。
- 本番の差分に、試験の外の `unwrap`・`expect`・`as` の数値の変換の追加は無い（results.md の grep と差分の読み）。試験の追加は既存の表の行であり、拒否の行を減らしていない。

## 二回目の処置の確認（Opus、2026-11-18）

対象は単位 R30.35 の `7d5a68559..m014/r30.35`（`2b40ff338` の単位の追加と `8042e7ec3` の処置）、記録 `r30/r30.35/results.md`、単位の節（`r30/units-de.md` の R30.35 の「Lean の判定（読み）」）である。本番の差分（`src/typeck/calls.rs`・`context.rs`、`src/ir/desugar/refinement_check.rs`・`exprs.rs`・`desugar.rs`）と、02-05・02-06 の差分を読んだ。Lean の値の式の判定は `Surface/Desugar.lean` の `Expr.valueOf?` を読んで照合した（Lean は実行していない）。CLI は作業ツリーの debug の実行ファイル（`src/` のどのファイルより新しい）をそのまま使い、cargo・git の書き込みは使っていない。新しい入力は `<tmp>/r2/` に置いた。

### 結論

**可**。N1〜N3 の再現の入力（`r30/r30.35/inputs/`）は全て終了3にならず、期待は単位の節の Lean の判定と一致する。依存先が値でない形は、確かめた全ての形（直接の呼び出し・パイプ・部分適用・関数値・汎用の関数の入れ子、宣言の順と逆順の両方、`Refinement.check` を使わない汎用の型引数）で E0407 になり、型引数を基の型に落として受理する経路は見つからなかった。値の式の判定は Lean の `Expr.valueOf?` と同じ集合である。評価の順と回数は記述の順のままである。

### 判定の表

| # | 確かめたこと | 判定 | 根拠 |
|---|---|---|---|
| 1 | N1〜N3 の再現の入力が終了3にならず、期待が Lean の判定と一致する | 可 | v1・v2・v3・v5 は受理して `true`、x1・x5 は受理して実行、x3 は E0474（`Result.map` の関数が `x < 5` の契約を持たない）、y3・y7 は受理して実行。単位の節の読み（依存先が値なら値を代入した閉じた型で受理する。N3 は `declaredTerm` の `.var` で受理する）と、results.md の表の期待のとおりである |
| 2a | 依存先が値でない形で、基の型に落とした受理が残っていない（P1） | 可 | 依存先を `observed(5)` にした `Refinement.check` の直接・パイプ・部分適用・名前の関数値・`same` で包んだ関数値・`same` の中の呼び出し（両順、10形）は全て E0407。`Refinement.check` を使わない `k(r: same(r: 4), n: big())`（両順）・`m(r: Result.Ok(4), n: big())` も E0407。依存先が `2 + 3`・定数 `limit` の形も E0407 |
| 2b | 値の式の判定が Lean と同じ | 可 | 処理系の `argument_value_types` は、リテラル・Unit・負号付きのリテラルと `refine_value::value_candidate`（この本体の局所の名前、引数の無い構成子）だけを値とする。Lean の `Expr.valueOf?`（局所・リテラル・符号付きリテラル・Unit・`nullCon`）と同じ集合で、定数・二項演算・呼び出しは値でない。実行でも `n: (5)`・`n: -5` は受理して篩どおり（`-6` で `true`、`-4` で `false`）、`n: 2 + 3`・`n: limit` は E0407 |
| 2c | 逆順の名前付き引数・入れ子・パイプ・部分適用・関数値で同じ規則 | 可 | 上の各形で、依存先が値なら両順とも受理して篩どおり、値でなければ両順とも E0407。局所に束縛した依存先（`bind n <- observed(5)` の後の `g(r: Refinement.check(value: 4), n: n)`・`value: 6`・`h(f: same(r: Refinement.check), n: n)`）は値として受理し、`true false true` を返した |
| 3 | 評価の順と回数が記述の順のまま | 可 | `g3(b: observed(9), r: Refinement.check(value: observed(4)), a: observed(1), n: 5)` は `9 4 1`、`r: same(r: observed(7) \|> Refinement.check)` の形は `9 7 1` を一度ずつ出力した。脱糖の延期の経路（R30.34 の `refinement_check_arguments_deferred` と `call_arguments` の表）は削除され、検査と捕捉は式の位置で作る。02-05・02-06 も同じ記述に直っている |

### 新しい所見

| # | 重さ | 場所 | 要旨 | 確度 |
|---|---|---|---|---|
| N5 | 情報 | 型検査の通常の引数の義務（R30.35 の差分の外） | 型引数の具体化を含まない形 `k(r: 4, n: big())`（`big() -> Integer{x \| x > 10}`）は受理する（`observed(4)` を渡す形は E0474）。依存先が値でなくても、依存先の型の篩から義務を示す経路である。Lean の `bindParams` が全引数を型とともに文脈へ積む読みと合い、R30.35 が変えた経路でもないので所見にしない。単位の節の「兄弟の引数の事実は値の引数だけから得る」は型引数の形成についての読みとして書くと誤読されにくい | 実行で確認。Lean は読みによる |
| N6 | 情報 | 診断の数 | `h(f: same(r: Refinement.check), n: observed(5))` と `g(n: observed(5), r: same(r: Refinement.check(value: 4)))` は E0407 を二件出す（`same` と `Refinement.check` の二つの型引数）。原因は同じなので一件にまとめてもよい | 実行で確認 |
