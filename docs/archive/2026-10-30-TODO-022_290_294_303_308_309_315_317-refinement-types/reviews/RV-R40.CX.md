# RV-R40.CX 群 C・群 X の群のレビューと、群 B の処置の確認の報告

2026-11-20。レビューアは Claude（Opus 5.5 のサブエージェント）。リポジトリは変えていない。cargo も走らせていない。挙動の確かめには既存の実行ファイルの `check` を使った。使ったのは二つで、写しをスクラッチに置いた。

- 群 C の作業木 `Benitoite-r40b` の `target/debug/benitoite`（14:27 にビルド。HEAD `9be268c59`。`bc7e16855` 以降は `src/typeck` に差分が無いので、群 C と群 B の型検査器の変更をすべて含む）
- 群 X の作業木 `Benitoite-r40` の同じ実行ファイル（14:32 にビルド。HEAD `ea1cdbdc3`）

入力は各所見に写す。結果の「受理」は終了0、「拒否」は終了2と診断の番号を表す。

以下「改造」は `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/` を指す。`r40/` はその下である。Lean は `Benitoite-r40lean`（HEAD `fc7dbb39f`）を読んだ。R の二つの線の `formal/` は `0dd477516`（R40-L.18g）と同じ内容である（`git diff 0dd477516 09635f3fa -- formal` が空）。R40-L.08g（`fc7dbb39f`）はまだ R の線に入っていない。

## 所見の数

| 重さ | 件数 |
|---|---|
| 重 | 0 |
| 中 | 2 |
| 軽 | 6 |
| 情報 | 6 |

P1 の違反（Lean の実入口が断る形を処理系だけが受理する）は確定しなかった。ただし中-1 は、同じ入力の `#guard` が無いまま受理を広げた行の一覧である。

---

## 中

### 中-1 R40.14b・R40.15b で新しく受理する行のうち6行に、同じ入力の Lean の `#guard` が無い（読めば確定。Lean の判断は実行しないと分からない）

- **箇所**（いずれも `Benitoite-r40b` の HEAD）:
  - `crates/benitoite/tests/property_library.rs` 512〜536行の "if expression"・"else if expression"。R40.14b で `RejectAt(E0474)` を `Accept` へ変えた。
  - `crates/benitoite/tests/refinement_domains.rs` 5683行 "annotated binding and nested else if"、5689行 "call argument expects a refined match result"（R40.14b）。
  - 同 4481行 "nested left facts check right operand"、4493行 "conjunction in else if"（R40.15b）。
- **問題**: 6行はどれも受理の行である。根拠のコメントは Lean の規則名を挙げる（`CheckInfer .ite.exprAs`、`inferExprsExpectedFuel`、`CheckInfer .and`、`CheckInfer.condition`）。しかし同じ入力の `#guard` を名指していない。property_library の2行のコメントは `(2 if Option)` と `(i else if)` の #guard を「同じ経路」として引くが、二つとも形が違う。
  - `(2 if Option)` は条件 `b` から事実を得ない。証明書なしで受理する形でもある。
  - "if expression"（`return if x >= 0 then x else 0 end if` を `Integer{v | 0 <= v}` で返す）は、`x >= 0` の真の事実から `0 <= x` を導く必要がある。証明書の要る形であり、`%Integer.greaterOrEqual.refined`（p408）の行も通る。
  - `(i else if)` は and の条件と `List.at` の形であり、"else if expression" と違う。
- **根拠**: Lean の読みでは、6行とも受理すると見込める。
  - `CheckInfer.lean` 619行・629行の `.ite`・`.elseIf` の `exprAs` は、条件の事実を持つ文脈で各枝を期待型へ合わせる。
  - 1126行の `inferExprsExpectedFuel` は引数を `coerceExpr` で期待型へ合わせる。
  - R40-L.16 の 3.4節によれば、`.and` は、左辺の版の事実の下で右辺を推論し直す。
  - したがって P1 の違反とは読まない。ただし共通の指示4・8は、受理を広げる行を Lean の実入口の判断で確かめるよう定めている。前の群の中-4（空振りの P1 の確かめ）も同じ種類の所見だった。R40.14b の results.md 第3節は「新しい Lean の実入口を実行したわけではない」と明記している。
- **探り**（`Benitoite-r40b` の実行ファイルで受理）: 同じ規則で次も受理になる。どれも Lean の `#guard` は無い。
  - `bind ok <- 0 <= i` の後の `if ok and i < n then List.at(xs: xs, i: i)`
  - `need(k: if x >= 0 then x else 0 end if)`（`need(k: Integer{v | 0 <= v})`）
  - スロットを参照する篩 `need2(n: Integer, k: Integer{v | v < n})` へ `need2(n: m, k: if x < m then x else m - 1 end if)` を渡す形

  対照は期待どおり拒否（E0474）になった。
  - `if x < m + 5`（他は同じ）
  - `else 0` の枝
  - `n: 0` を渡す形
  - 枝の事実が無い `if b then x else 0`
  - `match x with case 0 -> 0 case k -> k`
- **修正の案**: Lean の単位を一つ置き、上の6行と探りの3形に、証明書の有無ごとの `#guard` と対照の拒否を付ける。探りの3形は次のとおりである。
  - 注釈の無い比較の束縛を and に置く形
  - 引数の位置の if
  - スロットを参照する篩の引数の位置の if

  `#guard` を置いたら、処理系の各行のコメントを `#guard` のラベルへ直す。property_library の2行は、受理へ変えた根拠を `#guard` で示すまで、取りまとめの受け入れ条件として残す。

### 中-2 R40.36 の引数名の変更が、利用者向けの英語のリファレンスの表に反映されていない（読めば確定）

- **箇所**:
  - `Benitoite-r40` の `docs/reference/benitoite.md` 2464〜2466行。表は `minimum(value: CheckedInteger)`・`maximum(value: CheckedInteger)`・`value(value: CheckedInteger)` のままである。
  - 同じ版の `docs/design/03-interop/03-06-stdlib.md` 246〜248行・271〜278行。
  - 改造の `r40/signatures.md` 91〜104行（固定署名）。
  - `docs/ja/reference/benitoite.md` 2323〜2325行。
- **問題**: CHANGELOG は10関数の引数名を `checked` へ変えたと書く。同じ版のリファレンスの表は、旧名を引数名として示す。表のとおり `Range.minimum(value: c)` と書くと E0451 になる（探りで確認）。`reference_examples` はコードの例だけを検査し、表を検査しないので、試験では捕まらない。results.md の「old named Range/R calls ... 0」は呼び出しの字面だけを数えている。署名の表は数えていない。
- **根拠**: 共通の指示7と AGENTS.md の文書の扱い。リファレンスは英語の版を正とする利用者の文書である。
- **修正の案**:
  - `docs/reference/benitoite.md` の表を `checked:` へ直す。
  - 03-06 は R40.28 の設計書の反映の対象として、その単位の節に名指しする。
  - signatures.md の固定署名を、設計者の決定に合わせて直す。
  - docs/ja はリリースのときの訳し直しの対象として記録する。
  - 再検査の正規表現に `\w+\(value: Checked` の形も加える。

---

## 軽

### 軽-1 2026-11-20 の判断のうち、まだ plan.md・judgments.md に無いものがある（読めば確定。前の群の軽-4 の残り）

plan.md の 561〜565行は、中-2・中-6・and の条件・区間の除外・Checked* の正規化・パイプの穴を記録した。次はまだ無い。

1. Range の10関数の引数名を `value` から `checked` へ変える設計者の決定（R40.36 の results.md の「続き1」は「設計者の決定」と書く）。
2. NonEmptyList.map の結果を Lean の契約にすること（R40.16）。
3. 欄の事実の接続を R40.12 へ送ること（R40.01b 第10節）。
4. R40.15c の取りまとめの判断「6入力をすべて E0407 で断り、使われない節を除く方針 (a) を採らない」（561行の(2)は「R40 で直す」までしか書かない）。

judgments.md の J-R40-23 の行（32行）にも、2026-11-20 の補い（その場で適用するパイプの穴を (d) の負の位置に数えない）が足されていない。

**修正の案**: plan.md に、日付・決定者・範囲を一行ずつ足す。J-R40-23 の回答の欄に補いを書き足す。

### 軽-2 前の群の中-4 の処置は Lean の側だけで、処理系の表に同じ入力の行が無い（読めば確定。挙動は実行で確かめた）

- **箇所**: `Benitoite-r40b` の `tests/refinement_domains.rs` 3812〜3821行。コメントで `DependentValueMergeEntryExamples.lengthApply` を引くだけである。
- **探り**: R40-L.18g 第7.1節の4入力を処理系で確かめ、Lean の判断と一致した。
  - (1) `apply(g: List.length, ys: ys)`: 受理
  - (1 利用者): 受理
  - (1 篩なし): E0474
  - (1 合わない): E0474
- **修正の案**: 4入力を、Lean の定義名とラベルを付けた行として同じ表に足す。E0454 の行は名前の検査として残す。

### 軽-3 篩の中の公開の射影の引数名を確かめないので、旧名の `value:` が篩の中では黙って通る（実行で確かめた。既存の性質）

- **探り**（`Benitoite-r40` の実行ファイル）:
  - 通常の呼び出しでは `Range.minimum(value: c)` は E0451 になる。
  - 篩の中の `Range.CheckedInteger{r | Range.minimum(value: r) <= Range.value(value: r)}` は受理になる。`Range.minimum(bogus: r)` も受理になる。
  - 同じく、篩の中の `List.length(bogus: v)` と `String.characterCount(bogus: v)` も受理になる。`String.charactersIn(bogus: v, …)` は E0469 で断る。
- **問題**: 書き出す述語は欄の観測なので、Lean の判断は変わらない。したがって P1 には当たらない。しかし R40.36 の名前の変更は、篩の中では強制されない。CHANGELOG の移行案内に従わなくても検査を通る。誤った名前の検出の漏れは R40.13 より前からある性質で、群 C・X が作ったものではない。
- **修正の案**: 篩の中の measure・射影の呼び出しで、名前付きの引数を宣言の引数名と照合する（E0451）か、docs/todo に項目を足す。少なくとも R40.36 の results.md に、篩の中では旧名が通ることを書く。

### 軽-4 ラムダの `return` では、R40.14b の期待型が if の枝へ渡らない（実行で確かめた）

- **探り**: 次の形は E0474 になる。同じ本体を関数の `return` に置く形（受理）と比べると、処理系が狭い。

  ```benitoite
  bind g <- lambda(y: Integer) -> Integer{v | 0 <= v}
    return if y >= 0 then y else 0 end if
  end lambda
  ```

- **根拠**: Lean の `.lam` は、結果型を期待型として本体を推論する（`CheckInfer.lean` 607行）。`return` も `coerceExpr` を通る。処理系では、ラムダの `ctx.ret` が `mark_expected_call` の時点で確定していないためと見られる（`expected_branch_destination` の `unresolved_type` の条件）。この点は読みによる推定で、確かめていない。
- **修正の案**: 処理系が狭い差として、R40.14b の results.md の申し送りに足す（docs/todo か J-R40-11 の一覧でもよい）。P1 には影響しない。

### 軽-5 新しい補助の関数が深い入れ子の再帰の経路に入ったが、スタックを測り直していない（読めば確定。必要な量は実行しないと分からない）

- **箇所**: `generate.rs` の次の箇所。
  - 1657行の `expected_branch_block`（R40.14b）は、`if_expr` から `ctx.block` を呼ぶ経路のたびに通る。
  - 1266行の `if_condition`（R40.15b）は、条件の中の入れ子の式のたびに通る。
  - 1510行の `mark_expected_call` と 1564行の `mark_expected_if` は `#[inline(never)]` を持たない。最適化したビルドでは、`return_expr`・`bind_stmt` の枠へ取り込まれうる。
- **問題**: `expr`・`if_expr`・`match_expr` の局所は増えていない。しかし入れ子の一段ごとに、別の枠が一つ増える。`stages_fit_the_measured_stack_through_deep_branches`（16 MiB）は lib の全件で通っている。一方で、AGENTS.md「再帰の深さ」の「大きさは測って決め（`examples/stack_probe.rs`）」による測り直しの記録は無い。
- **修正の案**:
  - 群の締めで `stack_probe` の if・else-if・if-comparison の形を測り、最大の量を前回（約 13.3 MiB）と並べて results.md に記録する。
  - `mark_expected_call` に `#[inline(never)]` を付けるかを判断する。

### 軽-6 RV-R40.B の処置の記録が分散していて、一つの表に無い（読めば確定）

- **箇所**: `r40/r40-b-review/handling.md`。この表が扱うのは中-5 と軽-1・2・3・5 だけである。
- **問題**: 残りの所見の処置は別々の単位の記録にある。
  - 中-1: Lean の枝の取り込み `09635f3fa`。取り込んだ `formal/` は R40-L.18g の既定の build と同じ内容である。`desugar_export` の全件は R40.15b・R40.15c で通った。
  - 中-2: R40.14b
  - 中-3: plan.md 563行と obligations.md
  - 中-4: R40-L.18g（処理系の行は軽-2）
  - 中-6: R40.15c
  - 軽-4: 一部（本書の軽-1）
  - 軽-2 の Lean の行: R40-L.08g。まだ R の線に入っていない。

  上の「同じ内容である」は、取りまとめの記録としてどこにも書かれていない。
- **修正の案**: handling.md か群 B の締めの results.md に、全11所見の処置の先を一つの表にまとめる。R40-L.08g を取り込むときは、次の記述を `mapReturnLocalJson` の判断へ直す。
  - `refinement_domains.rs` 3716行の「Lean に同じ入力なし」
  - R40.08 の results.md の同じ記述

---

## 情報

### 情報-1 R40.15b の and の範囲は R40-L.16 第7節と一致する（実行で確かめた）

`Benitoite-r40b` の実行ファイルで、次の形を確かめた（`n` は `bind n <- List.length(xs: xs)`）。

| 形 | 結果 | R40-L.16 の判断との対応 |
|---|---|---|
| `0 <= i and i < List.length(xs: xs)` | E0474 | 値でない呼び出し。(i 呼び出し) と一致 |
| `i < List.length(xs: xs) and 0 <= i` | E0474 | 左辺が値でない呼び出しの形も同じ |
| `(0 <= i and i < n) or false` | E0474 | or は変えない |
| `not (not (0 <= i and i < n))` | E0474 | not は変えない |
| `(0 <= i or false) and i < n` | E0474 | or の左辺は事実を持たない |
| 条件の and の偽の枝の後の `else if true then List.at(…)` | E0474 | 偽の枝・else if へ漏らさない |
| `i < n and List.at(…) > 0` | E0474 | 右辺の義務に足りない事実 |
| `block … end block` の中の and | E0474 | 条件の式そのものでない |
| 葉を括弧で囲む `0 <= i and (i < n)` | 受理 | 葉の型の篩 |
| 三項の `0 <= i and 0 <= n and i < n` | 受理 | 入れ子の規則 |
| ラムダの中の同じ条件 | 受理 | 同じ規則 |

`false and i < n` は E0474 になる（処理系が狭い側）。

コードの読みでは次の三点を確かめた。

- `if_condition` は、通常の `binary` の and と同じく、左辺の事実の下で右辺を検査する。`finish_expr` は `expr` の後処理を写し、`mark_expected_argument_branch` は and・括弧の節点には効かない。
- 偽の枝は従来どおり、篩の無い and の型 `c` で事実を作らない。
- guard・束縛は通常の経路のままである。

### 情報-2 R40.14b は期待型の無い位置の合流を変えない（読めば確定、実行で確かめた）

- `mark_expected_call` が枝へ期待型を渡すのは、`return`・注釈付きの束縛・引数の三つの入口だけである。条件は `expected_branch_destination` の4つで、篩がある、未確定でない、Top 以外の範囲が無い、`skip_provenance` でない、のすべてを要する。注釈の無い `bind y <- if …` は E0474 のままである。
- match の腕の Flow は、腕のパターンと guard の事実の下で作る。これは Lean の `inferArmsFuel` の `coerceBlock … bodyFacts` と同じである。
- 逆変の探り（`take(n: m, g: if b then weak else strong end if)`。`g` の引数の篩が `n` を参照する）は E0474 になる。
- else if の鎖の最後が else の無い if のとき、E0401 が2件になる（診断の数だけの差）。

### 情報-3 R40.15c は既定の型を選ばず、受理を広げない（読めば確定、実行で確かめた）

旧の内部エラーの経路を、`UnresolvedContextType` で位置付きの E0407 にした。失敗を成功へ変える経路は無い。`.ok()` は従来の `Option` の意味を保つ。

探りの結果は次のとおりである。

- `NonEmptyList.head([])`・`Range.getFrom(checked: c, ys: [])`・`need[U](acc: [])` は E0407 になる。
- 結果を `Integer` で返す形は E0474 になる。

前の群の中-6 は処置済みである。results.md の冒頭の「TODO-337 は閉じられない」は初回の記録であり、「続き1」で改めている。冒頭の注記がこの関係を示している。R40.15c が見つけた random_programs の seed 27 の縮めた入力は、HEAD の二つの実行ファイルで受理になる（R40.15 の修正で解消）。

### 情報-4 R40.18・R40.19 の結果の篩の付け方は `PredicateCalls.identifyCore` と同じか狭い（読めば確定、実行で確かめた）

括弧を外す点、リテラルの端・絶対形のリテラルの pattern を要する点は Lean と同じである。探りの結果は次のとおりである。

| 形 | 結果 |
|---|---|
| `minimum: ('a')` | 受理 |
| 名前付きの引数の順を入れ替えた形 | 受理 |
| 端が局所 | E0474 |
| 対象が値でない呼び出し | E0474 |
| 範囲の外 `'{'` | E0474 |
| 相対形・`{secrets}`・`..` を含む pattern、補間の pattern | E0474 |

受理の側の詳細は次の二点である。

- 事実が狭い範囲の形（`'b'..'y'`、逆転した `'z'..'a'`）から `'a'..'z'` の要求を示す形は受理になる。Lean の `BuiltinSchema` の `charactersSubset`（`lo' ≤ lo ∧ hi ≤ hi'`）の含意で示せる形であり、Lean より広いとは読まない。
- 対象が値でないときは、処理系は事実を付けない（`None`）。Lean は付けたうえで J-R40-22 の境界で閉じる。結果は同じく断る側になる。

`/data/a/**` や `/data` の事実から `/data/**` の要求を示す形は E0474 になる（処理系が狭い）。逆変の探り（篩付きの `need` を篩の無い関数型へ束縛する形）は E0474 になる。

### 情報-5 R40.37 の行は R40-L.18g 第6節の8入力と一致する（読めば確定）

宣言の篩と `from_characters_signature_matches_lean` は Lean の `FromCharacters.signature` と一致する。逆変の位置の2行も表にある（スロット `cs` を参照する篩を関数の引数の位置に置く形）。

### 情報-6 R40.36 の試験の価値と名前の漏れ（読めば確定）

- **漏れ**: `crates`・`docs/reference`・`docs/design`・`tools`・`testdata` に、旧名の名前付きの呼び出しは残っていない（`git grep` で確認）。区間解析の `range_argument` の `"value"` は `checkInteger` の第3引数であり、正しい。`refine_lower.rs` の `PublicProjection` の `field: "value"` は欄の名前であり、引数名ではない。
- **試験の価値**: `export_checked_records_match_lean_types` は、Lean の独立した JSON（`CheckedDataEntryExamples`）と、実際の標準のソースから書き出した header・let・型引数・ConDecl を照合する。期待を処理系の出力から作っていない。名前の変更前に失敗し、変更後に通ったことも記録がある。価値は高い。
  - 拒否の2行は型検査の拒否を見るだけで、交換を通らない。`refinement_domains` と重なるが、userBeyond・okBeyond の対照として置いた理由は読める。
  - 局所の data の名前を文字列の置換で公開名へ写す補助は、`"data:N"` の引用符付きの完全一致なので、誤って置き換える心配は小さい。
  - `export_corpus_sample_with_refined_stdlib` の `refined` の節点が一つ以上ある、という条件は弱い。しかし `outside` が空であることの確かめと合わせれば、目的には足りる。
- **CHANGELOG**: `Unreleased` の節を新しく作った。群 C の新しい公開の関数（R40.17〜.19）と NonEmptyList の別名化（J-R40-4）の行は、まだどの線にも無い。R40.28 か段の締めで書くことを、その単位に名指ししておくとよい。

---

## 観点ごとのまとめ

1. **新しく受理する行と Lean の `#guard`**:
   - 群 C（R40.18・.19・.37）の受理の行は、R40-L.18g の `#guard` と一致する。
   - R40.15b の主な行は R40-L.16 の `#guard` と一致する。and の範囲（条件の位置だけで、偽の枝・or・not・guard・束縛は変えない。値でない呼び出しの比較は事実を渡さない）も、探りで一致した（情報-1）。
   - R40.14b の主な9行は R40-L.18g 第7.2節と一致する。期待型の無い位置の合流は変わらない（情報-2）。
   - R40.15c は受理を広げない（情報-3）。
   - Lean に同じ入力の無い受理の行が6行と、探りの3形が残る（中-1）。
2. **型検査器の変更の論証**:
   - R40.14b・R40.15b・R40.15c・R40.18・R40.19 の変更は、どれも妥当と読んだ。
   - 再帰の関数に局所は足していない。ただし入れ子の経路に新しい枠が入り、測り直しは未実施である（軽-5）。
   - ラムダの return は狭い（軽-4）。
3. **R40.36 の引数名の変更の漏れ**:
   - 呼び出し・文書の例・CHANGELOG に漏れは無い。
   - リファレンスの表・設計書・固定署名・訳は旧名のままである（中-2）。
   - 篩の中では旧名が通る（軽-3）。
   - Checked* の交換の照合の試験の価値は高い（情報-6）。
4. **既存の試験の期待の変更**:
   - property_library の "conjunction condition" は、R40-L.16 の `(iv)` の `#guard` を名指せる。
   - R40.18 で受理へ変えた O127 の行（旧の `Narrow`）は、R40-L.18g の `#guard` を名指せる。
   - property_library の if・else if の2行が名指せるのは Lean の規則（`CheckInfer.lean` 619・629行）だけで、同じ入力の `#guard` は名指せない（中-1）。
5. **群 B の所見の処置**:
   - 中-1・中-2・中-3・中-5・中-6、軽-1・軽-3・軽-5 は処置済みである。
   - 中-4 は Lean の側だけ（軽-2）。
   - 軽-2 は R40-L.08g が Lean の行を置いたが、まだ取り込まれていない（軽-6）。
   - 軽-4 は一部が残る（軽-1）。
   - 処置の記録は分散している（軽-6）。
6. **試験の価値**:
   - 新しい表はどれも、受理の行に対照の拒否の行を持つ。
   - 逆変の位置の探りは R40.15b（v）・R40.14b（callback）・R40.37・R40.18 にある。
   - 中-1 の6行は、根拠が規則の読みだけである。

## 総評

**条件付き可**。P1 の違反は確定しなかった。群 C の新しい判定の関数、and の条件の事実、期待型の枝への伝達、未確定の型の E0407、Checked* の交換の照合は、いずれも Lean の実入口の判断と一致するか、それより狭い。条件は次の二つである。

- 中-1: R40.14b・R40.15b の6行（と探りの3形）の、同じ入力の Lean の `#guard`。少なくとも property_library の受理へ変えた2行は、受け入れの前に `#guard` で確かめる。
- 中-2: リファレンスの Range の表を `checked:` へ直す。設計書・固定署名・訳の直しの割り当ても記録する。

軽の所見は、群を閉じる前の記録の直しと、`stack_probe` の測り直しで足りる。
