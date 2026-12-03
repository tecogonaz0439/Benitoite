# RV-D10-EN.01 の処置の確認

- 日付: 2026-11-28
- 担当: Claude（Opus）
- 対象: 枝 `m014/d10-en` の `370bfecfd09c70d9217306a142096c97c5bbffab`（D10-EN.01b。処置の記録 [RV-D10-EN.01-handling.md](RV-D10-EN.01-handling.md)、`d10/en/proposal.md`・`d10/en/trial.md`、両版の `01-10-resources.md`）
- 基準: `1c3cb273d`（前回のレビューを記録したコミット）
- 方法: 読むだけ（`git show/diff/grep`、ソースと文書の読み取り、行番号の照合の小さな台本）。cargo・lake・`scripts/check.sh` は走らせていない。確認は一度だけとした。

## 確かめたこと

- 重1: 修正案 8.1 で取り込みの三案が独立した選択肢になった（選択点 1）。8.4 の各回の検査に `spec_coverage.py` の実行（案 1 では既訳章の未移行の印だけが失敗していることを記録し、それ以外の誤りがないことを確かめる）と、他の章から入るアンカーの機械抽出（02-09 L204 を含む）が加わった。trial.md も 25 件の失敗を既知として記録している。処置は閉じた。
- 中1: 区分 A の 43 行の裏付けを、ファイルと行で照合した。照合した 36 か所はすべて記載どおりだった（`ValueShape`・`entry_root`・`RangeIndex`（table.rs:945 は使用箇所で、定義は `types/builtin.rs:626`）・`covers`/`rangeExprCovers`・`ValueContext`/`ValueCtx`・`value_term`・`substValueTerms`・`ArgSlot`・`join_type`・`NodeId`・`core_ir`/`lower_ir`・`CompiledProgram`・`RunState`・`TokenKind::Error`・`ExecMode`・`Eff.Allows`・`IoServices`・E0602 の `unreachable branch`・CHANGELOG L462・benitoite-minimal.md L3・benitoite.md L20（`Scoped effects`）・L104・L141・用語集 L159・L334・L337・diagnostics.md L1731）。区分の件数は 43 + 8 + 10 = 61 で、用語集の「—」の語の数と合う。指摘した四語（`minimal implementation`・`lower IR`・`unreachable branch`・パス変数の扱い）は直った。
- パス変数 → `path base symbol`: 用語集 L159 は「起点」の原語を `path base` とし、L161 はパス変数を「固定した起点の記号」と定める。`path base symbol` は、この定義を語どおりに英語へ写した句である。新しい概念名を作ったものではなく、すでにある `path base`（Rust の `PathBase`・`PathBases`、`Process.pathBases`）と衝突しない。妥当と判断する。
- 必ず抜ける文 → `terminating statement`: 出典は Go の言語仕様の節「Terminating statements」（`https://go.dev/ref/spec#Terminating_statements`）であり、節名と URL は正しい。Go の定義は `return` のほか `goto`・`panic` の呼び出し・無限の `for` などを含む。修正案が書くとおり、Benitoite では `return` に限ることを定義の文で明記すれば足りる。
- 中2〜中6・軽1〜軽5・情報1〜3: 処置の記録の各行に対応する修正が、修正案・試行の章・trial.md に入っていることを確かめた。
- 試行の英語版の直し: L9 の `needs to be closed`（「必要がある」）、L29 の `can be listed`（「並べられる」）、L48 の `can fail`（「失敗しうる」）、L49 の `can be used`（「使える」）、L60 の `can hold`（「持ちうる」）、L92 の `can also be bound`（「束縛することもできる」）は、修正案 1.1 の対応表と元の日本語に合う。L90（「これを検査で見つける仕組み（線形型など）は、初回リリース版にはない」→ `no checking mechanism ... to detect this`）と L92（`explicitly`・`automatically` を削った）は、原文どおりになった。【方針】の 12 か所は `[Provisional]` に改められ、【決定】との並びは前回と同じである。
- 規約: 五つのファイルと処置の記録には、手元の絶対パス、`work/`・`private/` への参照、docs/todo へのリンクがない（docs/todo は文字で書いているだけである）。造語は、区分 C で要確認と明示した語のほかには見当たらない。

## 所見の件数

重 0、中 1、軽 4。

## 中

### 中1: 日本語版の先頭の注記の「翻訳元」が事実と合わない

- 場所: `docs/ja/design/01-spec/01-10-resources.md` L3、proposal.md 4.2 の二つの雛形、trial.md「レビュー処置での更新」。
- 問題: 注記は「翻訳元は Benitoite 0.0.13 時点（基準 `892867ded`）の英語版である」と書くが、`892867ded` の時点では英語版の設計書は存在しない。実際には、`892867ded` の日本語の章を英語版（`97decec07`、直しは `370bfecfd`）へ訳し、日本語版は同じ日本語の章に注記を足して作った。また、`892867ded` の Cargo の版は `0.0.13` だが、このコミットは 0.0.14 の改造の途中にある。既存の `docs/ja/reference/` の「0.0.13 の英語版」（公開した版）と同じ意味には読めない。
- 修正案: 「翻訳元は英語版（`<英語版のコミット>`）である。英語版は基準 `892867ded` の日本語の章から訳した」のように、版の番号ではなくコミットで書く。雛形は「英語版のコミット」を欄として残し、作った回のコミットを入れる。案 B（写しと差分編集）で作る日本語版は、英語版から訳したものではない。この作り方を注記にどう表すか（「英語版と対応する」とするか、「訳」と呼び続けるか）は、設計者の選択点 7 の説明に一行加える。

## 軽

### 軽1: 英語版 L84 の理由の文が倒置で読みにくい

- 場所: `docs/design/01-spec/01-10-resources.md` L84 の `Rationale:`。
- 問題: `Only when ... is discarded by cancellation is a failure that no other caller has received yet discarded, so that ...` は、倒置の主語が長く、二つ目の `discarded` が文の中で浮く。
- 修正案: `Rationale: A failure that no other caller has received yet is discarded only when the continuation of the caller that first requested release is discarded by cancellation, so that a failure awaited by an uncancelled caller is not lost.`

### 軽2: 07-04 の推す 4 分割の B20 が、自ら定めた上限を超える

- 場所: proposal.md 8.3。
- 問題: 基準版で測ると、B18 は 142.8 KiB、B19 は 177.4 KiB、B20（L793–L1529）は 277.1 KiB、B21 は 160.2 KiB である。B20 は 8.1・8.2 の目安の上限（275 KiB）を超え、他の回より約 100 KiB 大きい。
- 修正案: 「01-12 との対応」の開始（L1094）の前後で B19 と B20 の境目を動かすなどして、四回をそれぞれ 200 KiB 前後に揃える。

### 軽3: 案 B の見込みの値の導き方が書かれていない

- 場所: proposal.md 9.2 の案 B の段落。
- 問題: 変動時間 10.4〜18.6 時間を 2〜3 割縮め、固定 1.9〜3.8 時間と B23 の 0.8〜1.5 時間を足すと、約 10.0〜20.2 時間になる。本文の「約 10.5〜19.5 時間（中心 約 15 時間）」は、この範囲の内側だが、どう計算したかが分からない。
- 修正案: 計算式を一行添えるか、値を 10.0〜20.2 時間に改める。

### 軽4: 区分 C の注記と区分 A の出典の細部

- 場所: proposal.md 1.3。
- 問題: 区分 C の 5（合成ノード・由来位置）は「`src/base`・`src/syntax` に `Synthetic`・`Origin` の型名がない」とするが、`crates/benitoite/src/typeck/interval/identity.rs` L23・L30 に `Origin` と `enum Synthetic`（「AST に式として存在しない部分の由来」）がある。用語集の合成ノード（02-02）より狭い用途だが、無いと読める書き方は不正確である。区分 A のエフェクトの包含は、挙げた文献の語が subeffecting であり、推す案の `effect subsumption` そのものではない。
- 修正案: 5 の注記を「`typeck/interval/identity.rs` に区間解析用の `Synthetic`・`Origin` があるが、02-02 の合成ノードより狭い」と改める。エフェクトの包含は、代替案として `subeffecting` を併記する（区分 C へ移す必要はない）。

## 12 点についての見解

1. 取り込みを案 1 にすること: 同意する。補足が二つある。一つ目は、8.4 の検査に B02 以降で壊れる Rust のテスト（`spec_examples`・`skill_docs`・`parser` の単体テスト・`generate.rs`）の既知の一覧も記録することである。二つ目は、全章の英訳を終えるまで枝を `san_benito` に取り込めないことが 0.0.14 の公開の時期に効く点である。この二つを選択点 1 の説明に足すとよい。
2. 小文字の `must`・`may`、能力は `can`: 同意する。
3. `[Decision]`・`[Provisional]`・`Rationale:`: 同意する。
4. Sentence case、`(first release)` を残す、「前提」を `Background` にする: 同意する。
5. コードのブロックをバイトで保つ案 A: 同意する。
6. 両表記を案 1（細則つき）、作り方を案 B: 同意する。案 B で作る場合の注記の書き方は、中1 と合わせて決める。
7. 同じ改造の中で同期する案 1: 同意する。訳の元はコミットで記録する（中1）。
8. 英語版 3 列・日本語版 4 列、`built-in function` に揃える: 同意する。
9. 10 語: 9 語は推す案に同意する。6 の呼び出しの情報だけは、代替案の `call stack` を推す。この量の上限を与える CLI の指定が `--max-call-stack`、誤りが `CallStackTooDeep` であり、利用者に見える名前と揃うからである。「レジスタを含む」ことは定義の文で示せる。`call state` には、裏付けになる識別子も文献も見当たらない。
10. 食い違いは記録を集めて後で直す案 1: 同意する。
11. 改造の過去の記録は置換せず、`headings.tsv` で読み替える案 1: 同意する。
12. 07-04 の 4 分割と、`parts/` の一時ファイルに書いて最後に結合する案 1: 同意する。ただし境目を直し、B20 を上限の内に収める（軽2）。

## 判定

重はなく、12 点の判断の材料は揃っている。設計者に諮ってよい。中1（日本語版の注記の「翻訳元」）は事実の誤りなので、諮る前か、諮るのと並行して直す。軽1〜軽4 は、次の起動（B01）の前に直せば足りる。
