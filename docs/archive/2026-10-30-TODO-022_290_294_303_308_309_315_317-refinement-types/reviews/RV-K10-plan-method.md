# RV-K10-plan-method のレビュー

- 日付: 2026-11-28
- 担当: Claude（Opus）
- 対象: 枝 `m014/k10-plan` の `f7de6339a98c3952d3f3941c5ffc02a97ab4f03a` のうち、J-K10-2（実装メソッドの `@proofSteps`）の追加分。新設の `k10/method-proof-steps.md`、units.md の K10-L.04・K10.10〜.12、signatures.md の S03・S04・S07 の改訂と S12〜S14、checks.md「実装メソッドの比較入力」、obligations.md の H01・H37、detail.md の見込みの行を読んだ。
- 基準: `20ce12185f95501970ceedbed10a88182d1cf1fa`
- 方法: 読むだけ（`git diff/show/grep`、Rust・Lean のソースと testdata の読み取り）。cargo・lake・全比較は走らせていない。「確かめた」は読んで確かめたことだけを指す。

## 確かめたこと

- **Lean の側で値が同じ本体に届くこと。**
  - 実装メソッドの本体は `CheckDeclarations.methodsResult` から `CheckDeclarationBase.methodInput` を通る。`methodInput` は `proofSteps := q.methodSteps i m` だけを読む。
  - `prepareCheckedParts` が作る `MethodMaterial` は `names` と `body` だけを持ち、Header の `proofSteps` を運ばない。
  - `CertificateScan.comparisonDefinition` は `p.defs`（関数）にだけ掛かる。したがって、S14 のとおりメソッドの Header の値を `Def` に持ち込まず、`methodSteps` にだけ実効値を渡せば、倍率は `comparisonInput` の `methodSteps` に一度だけ掛かる。二重には掛からない。
  - Header を照合にだけ使い、検査の予算は鍵（実装名×メソッド名）で引いた実効値だけから取るので、照合しない値を信じる経路は設計の上では無い。鍵の取り違え・倍率の二重適用・不一致の通過は、K10-L.04 の完了条件に負例として入っている。
- **主定理・`MethSig`・核の規則を変えないという主張。** `MethSig` を作るのは型クラスの宣言の側（`Convert.lean` 1015 行付近の `classes` の変換）である。S14 はこの側と `ClassEntry.convert` の拒否を保つ。変えるのは `Input.validateMethodRanges` と `SurfaceDef.toSurface` の一律の拒否だけである。`validateMethodRanges` の条件 `(d.implementation.isSome || d.method.isSome) && d.header.proofSteps.isSome` は、上位クラス用の単位（実装があり、メソッドが無い）も断っている。S14 の「両鍵がある場合に限る」は、この単位の拒否を残す。核の規則と主定理の言明に触れる理由は、読んだ範囲では見つからなかった。証明の成立は L.03・L.04 の既定ビルドで確かめる事項である。
- **優先順。** `pipeline.rs::resolve_limits` は、入口では CLI 指定があればそれを使い、無ければ入口の設定、既定の順に選ぶ。`refine_query.rs::function_limit` は束縛の属性を継承値より優先する。S13 の表（入口: 属性 → CLI → 入口の設定 → 既定。依存: 属性 → 依存の設定 → CLI → 既定）はこれと D46・U09 に一致する。
- **符号の意味。** `diag/codes.rs` の E0801（未知の属性）、E0802（`` `@{name}` cannot be written on {what} ``）、E0803（重複。二つ目が主位置、最初が副位置）と、`@proofSteps` の引数の誤りの E0201（`items.rs` 722 行付近）は、S12 の表の使い方と一致する。
  - 今は `implement` の中と `trait` の中の `@` が構文の誤り（E0201）になる、という method-proof-steps.md の読取りは `traits.rs::push_impl_fn` と `ast.rs::ImplFn`（`id`・`doc`・`decl` だけ）に一致する。
  - testdata で字下げした属性を持つ `.bnt` は `syntax/d6c-extensible-constructor.bnt` だけであり、`trait`・`implement` の中の属性で今の E0201 を固定した golden は見つからなかった。
- **属性を読む他の読者。** `src` の中で `attrs` を読む箇所は、fmt（`formatter/roles/walk.rs`）、`package/effects.rs`（`@external` だけ）、`skill/generate.rs`（`Item::Impl` は `None`）、`resolve/{collect,walk}.rs`、`test_runner`、`typeck/{decls,effects}` である。`ImplFn` を作る・読む箇所は構文の層の外に無い。LSP のモジュールは無い。
- **件数。**
  - 17 単位（事前調査 1、Lean 4、その他 12）。
  - 群 A 145〜220 分、群 B 275〜410 分。合計 615〜965 分は各単位の分の和に一致する。
  - J-K10-2 の 4 単位 160〜230 分。
  - 申し送り 37（直す 1・照合 27・引用 3・渡す 6）。
- **規約。** 手元の絶対パス、`work/`・`private/` の参照、docs/todo へのリンクは無い。「実装メソッド」は設計書の 01-06・01-12・02-05・07-04 などで既に使っている語であり、造語ではない（用語集に行は無い）。

## 所見

件数は重 0、中 1、軽 3。

### 中

**中-1 旧の規則を固定している既存の golden と、その注記の分岐の唯一の対照が計画に挙がっていない**

- 場所: units.md K10.11、checks.md「実装メソッドの比較入力」、method-proof-steps.md「上限の選択と報告の現状」。
- 問題: `testdata/types/refinement-e0475-steps-exhausted-method.{bnt,diag.json}` は `implement Sum[Unit]` の実装メソッドで E0475 を出す golden である。冒頭のコメントは「`@proofSteps` を書けない宣言（実装のメソッド）」と書く。期待は、注記 `no_attribute`（「`@proofSteps` can be written only on top-level functions, so this declaration cannot raise its own limit」）があり、`raise_limit` の修正案が無い形である。J-K10-2 の後は、この入力の注記と修正案が逆になる。符号と主位置は同じ E0475 のままである。
  - この golden は R60.23 の新しい golden の一覧（`r60/r60.23/new-goldens.tsv` 54 行）に入り、全比較の期待の照合（J-K10-4）の対象である。
  - `no_attribute` の分岐（`typeck/text.rs` 684 行）を固定する golden はこれ一つだけである（`git grep` で確かめた）。書き換えると、定数の本体のように属性を書けない宣言での注記の対照が無くなる。
  - 計画は E0475 の文言の変更を J-K10-4 に従うと書くが、この入力を名指ししていない。
- 修正案: K10.11 の完了条件に次の二つを加える。
  1. この golden を実装メソッドの正の修正案（`raise_limit` あり、属性を使った場合は副位置あり）の対照として書き直し、冒頭のコメントを直す。
  2. `no_attribute` の分岐を保つ別の入力（たとえば上限に達する定数の本体）を加え、注記の新しい文言を固定する。
  
  K10.05 の採否表には、この入力を「判定の欄は同じ、注記・修正案の差」として載せ、J-K10-4 と J-R60-11 のどちらで扱うかを書く。旧版の記録（`r60/r60.a-fix/results.md`、`r70/r70.24/controls.tsv` など）は書き換えない。

### 軽

**軽-1 `@proofSteps` 以外の属性を実装メソッド・型クラスの宣言に書いたときの扱いが一部しか書かれていない**

- 場所: signatures.md S12 の表（「実装メソッド上の `@test` 等の許されない有効な属性」）。
- 問題: トップレベルでは `@deprecated` がどの宣言にも書ける（`items.rs::check_decl_header` の `allowed`）。実装メソッドと型クラスのメソッドの宣言で `@deprecated`・`@external`・`@builtin`・未知の `@foo` を書いた場合の符号（E0802 か E0801 か、または今の E0201 のままか）が「等」に含まれていて、一つずつは決まっていない。`effect` の操作の宣言で `@` を書いた場合（今は構文の誤り）を変えないことも明記されていない。
- 修正案: S12 の表に、実装メソッドと型クラスの宣言のそれぞれで、属性名ごとの結果（受理は `@proofSteps` だけ、既知の他の属性は E0802、未知は E0801）を一行で書く。`effect` の操作は変えないと一文書く。K10.10 の構文の対照に、これらを一つずつ入れる。

**軽-2 報告の `proofSteps.functions[].symbol` で、同名の別実装のメソッドを区別する欄が決まっていない**

- 場所: signatures.md S13 の後の段落、limits.md「Rust の独立照合」。
- 問題: 実装メソッドの行も既存の `{symbol, location, limit, package?, alias?}` に載せる。`symbol` は「解決済み束縛の名前」とされる。同名のメソッドを持つ二つの実装（checks.md の `method-proof-steps-owned` がまさにこの形）では、名前だけでは実装を区別できず、区別は `location` に頼ることになる。S10 の独立照合と D10 の利用者向けの説明は、この欄を読む。
- 修正案: 実装メソッドの `symbol` の形（たとえば実装の対象を含む表示）を決めて S13 に書く。名前のままにするなら、行の鍵は `location` であり、読み手は `symbol` で一意に引かないことを S13 と D10 の申し送りに書く。

**軽-3 属性を読む読者の目録に、derive の生成と移行の道具が無い**

- 場所: method-proof-steps.md「構文と診断の現状」と「D10 への申し送り」。
- 問題: 目録は構文・整形・型検査・報告を挙げる。`tools/derive/derive.py` は管理領域に `implement … end implement` を生成する（949〜983 行付近）。利用者がその中のメソッドに属性を書いた場合、再生成で属性が消えるか、管理領域の照合で止まるかが書かれていない。`tools/try-actions-migrate/` と `tools/source-migrate/` はバイト位置で本体を書き換えるので、影響はないと推測するが確かめていない（要確認）。
- 修正案: 目録に二行を加える。一行は derive の管理領域の中の属性の扱い（照合で止まることを確かめる。消すなら負例を足す）、もう一行は移行の道具は属性を読まず、位置だけを保つことの確認である。K10.10 か K10.11 の結果にその確認を残す。

## 判定

P1 については、実装メソッドの明示値と実効値が鍵どおりに同じ本体へ届き、倍率が一度だけ掛かる設計であることを Lean の定義で確かめた。言語の規則の形と優先順は、既存の符号と R70 の実装に合う。中-1 は、既存の golden の意味が逆になることと、注記の分岐の対照が消えることへの手当てであり、単位の完了条件に一文を足せば閉じる。中-1 を直してから、詳細の了承を設計者に諮るのがよい。軽 3 件は同じ変更で直せる。
