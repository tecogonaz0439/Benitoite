# RV-R50-L.15: Lean の受理の段の索引化のレビュー

- 対象: `m014/r50.20l`（`3dbc6b1816a05ecaed290b4421d64242b2cc282d`）。基は `8b138d45751e584331a7aeaef73ae1dc4b434fcf`
- 差分: 13 ファイル（+878/−2）。formal は `AcceptIndex.lean`（新規 241 行）、`CheckAcceptBase.lean`（+51、削除 0）、`Benitoite.lean`（import 1 行）。設計書は 07-04 の 2 行の置き換え
- 読み方: 差分と関係する定義（`ScopeAccept`・`OpenScopeAccept`・`AtScopeAccept`・`AtScopeLower`・`ScopeState`・`CheckAccept`・`SurfaceCheck/*`）を読んだ。別機 mpgz690edgew の作業木（HEAD は対象と同じで、未コミットの変更はない）で、読み取りのコマンドを二つ走らせた。一つは記録の `AcceptIndex-axioms.lean` を `lake env lean -M 12288` に渡すこと、もう一つは生成済みの C（`formal/.lake/build/ir/`）を grep することである。ファイルは変えていない

## 受け入れ

**条件付き可**。

一致の定理は、実行で使う関数の全体の無条件の等号である。新しい公理・`sorry` はなく、主言明・仮定も変わっていない。実入口の実行は索引の版を通る（生成した C で確かめた）。条件は次の二つである。

1. 中-1（07-04 の同じ段落の食い違い）を文書だけの修正で直す。
2. 接続を閉じる区切りの F-CONN の全比較（`check-formal.sh`）で、拒否の経路を含めて確かめる。results.md にこの前提を明記する（軽-4）。

## 指摘

### 中-1 07-04「道具と置き場所」の同じ段落で、新しい文と既存の文が食い違う

- 箇所: `docs/design/07-quality/07-04-formal-semantics.md` の「道具と置き場所」の「【決定】七つの実行ファイルは篩付きの判断を読む。」の段落（885 行）。関連して同章 575 行（`Surface.Desugar` の段落の末尾）と 1487 行（`ValueRenamingFixed` の行）
- 問題:
  - (a) 段落は「規範の検査器・受理・脱糖はそのまま実行でき（…、前述の `holeLam` の判定）、入口は実行用の複製を持たない」と書く。その直後に、新しい文が「実行では … `acceptDefIx`・`acceptFnIx` を、`@[csimp]` の等号 … で使う」と加えた。等号を証明済みとはいえ、`acceptFnIx`・`acceptDefIx` は実行用の別の定義なので、前の文の「複製を持たない」と字面で矛盾する。
  - (b) 同じ文が引く「前述の `holeLam` の判定」の先例が、実装にもう無い。575 行は「`@[csimp]` の等号 `holeLam_eq_decide` により、実行する脱糖は … `holeLamDecide` を使う」、1487 行は「実行する脱糖が使う判定（`holeLam_eq_decide`）」と書く。しかし対象のブランチの `formal/` には `holeLam_eq_decide`・`holeLamDecide` が無い。`holeLam` は `lambdaIndependent` による計算できる `if` で定義されている（`Surface/Desugar.lean` 401 行）。R50-L.03b で削除されたもので（同改造の `r50-l.03b/results.md`）、今の `formal/` にある `@[csimp]` は今回の 2 件だけである。(b) 自体は今回の差分が作った食い違いではない。ただ、今回の文はこの段落に置かれ、results.md も同じ先例を根拠に挙げている（軽-1）。
- 修正案:
  - (a) 「入口は実行用の複製を持たない」を、例えば「入口は、規範の定義との等号を証明していない実行用の複製を持たない」に改める。新しい文は「受理の段だけは、等号を証明した索引の版を `@[csimp]` で使う」と続ける。
  - (b) 575 行・1487 行・885 行の `holeLam` の記述を、今の実装（`holeLam` は判定 `lambdaIndependent` を直接計算する）に合わせて直す。この作業の範囲外とするなら、docs/todo に項目を足す。

### 軽-1 results.md が引く先例が、今の実装に無い

- 箇所: `r50/r50-l.15/results.md` の「索引の形と理由」の「07-04 の `holeLam_eq_decide` と同じ扱いである。」
- 問題: 上の (b) のとおり、`holeLam_eq_decide` は R50-L.03b で削除済みである。扱いの種類は同じである。すなわち、証明した `@f = @g` の等号を `@[csimp]` に登録してコンパイラだけが使い、定義と定理は変えない。この点で信頼の基盤に新しい前提は加わらない。ただ、「既存の扱いと同じ」という書き方は、今の `formal/` に先例があるように読める。
- 修正案: 「以前の `holeLam_eq_decide`（L70 の G で追加し、R50-L.03b で削除）と同じ種類の置き換えである。今の `formal/` の `@[csimp]` はこの 2 件だけである」と書く。

### 軽-2 07-04 のモジュールの表に `Surface.AcceptIndex` が無い

- 箇所: 07-04「01-12 との対応」のモジュールの表の行「`Surface.CheckAcceptBase・Surface.CheckAcceptedRanges・Surface.CheckAccept`」（1503 行）
- 問題: 新しいモジュールは本文の 2 箇所（885 行・1676 行）に現れるが、モジュールの表の行に無い。
- 修正案: この行に `Surface.AcceptIndex` を加え、役割に「受理の段の実行に使う番号の表（`Std.HashMap`）と、リストの版との一致の定理」を一句足す。

### 軽-3 「時間の欄を除いた報告の全体が一致した」根拠が、置かれた行と台本に無い

- 箇所: results.md の「R50.20k の入力」の表の後の「判定は `result` の一致に加え、時間の欄 … を除いた報告の全体が前の報告と一致した（whole-3072 を除く 9 件）」と、「全体の入力」の「時間の欄を除いた報告の全体も前と一致した」
- 問題: [`measure.py`](measure.py) が記録するのは `sameResult`（`result` の欄の一致）だけである。`measure-rows.jsonl` にも、報告の全体を比べた結果は無い。全体の入力の行では、前の値の `exit` と `corpusSha256` が空（`null`）である。表の「前の終了 1」と「同じ corpus」は、行からは読み取れない。`compare.py` は全体の比較をするが、R50.20k の入力と全体の入力には使っていない。
- 修正案: 比べた方法（使ったコマンドまたは一行の台本）と、両側の報告から時間の欄を除いたものの SHA-256 を results.md に加える。全体の入力の前の終了状態と corpus の SHA-256 の出どころ（R50.20k の記録の名前）も書く。

### 軽-4 新旧の判定の比較が、拒否の経路をほとんど含まない

- 箇所: results.md の「ほかの入力での判定の一致」と「ビルドと検査」の、走らせなかった試験の段落
- 問題: 等号は証明済みなので、比較は補助の証拠である。それでも、範囲に次の偏りがある。
  - `compare-at-entry.jsonl` の `surfaceCheck` の 37 件は、すべて `{"ok": true}`（受理）である。`compare-surface-all-0014.jsonl` の `surfaceCheck` の 8 件も、すべて受理である。
  - 新旧で直接比べた拒否（`cover`）は、全体の入力の 1 件（`unknownSource`）だけである。型付けの誤りの経路や、`fn:` で関数を選ぶ経路（`timedCheck` の `acceptDef` を直接呼ぶ分岐）を新旧で比べた行は、記録から読み取れない。
  - 拒否を期待値と照らす `test_range_rejections.py`・`test_entry_acceptance.py`・`test_range_sources.py` は走らせていない。
  - results.md は「F-CONN の該当の段は取りまとめの全比較の担当である」と書くが、受け入れの前提としては弱い。
- 修正案: 申し送りに次の前提を一項として加える。「Rust と Lean の接続を閉じる区切りで、`check-formal.sh` 全体（F-CONN の全件。at-entry・range-rejections・entry-acceptance・range-sources・whole-budget を含む）を新しい実行ファイルで通し、拒否の鍵と理由の一致を確かめるまで、この置き換えの経験的な確認は受理の経路に限られる」。

### 情報-1 `Hashable Interval.OperationKey` の実例が、型の定義の外に大域で置かれている

- 箇所: `AcceptIndex.lean` 20 行
- 内容: `OperationKey` は `deriving DecidableEq, Repr` だけを持つので、`BEq` は `instBEqOfDecidableEq` で `LawfulBEq` が成り立つ。Lean の `LawfulHashable` の既定の実例はここから従い、一致の定理もこの組で証明が通っている。ほかに `Hashable OperationKey` の実例は無い（`git grep` で確かめた）。ただ、この実例は `AcceptIndex` の名前空間にあっても大域に効き、`Benitoite` を import する全体から見える。正しさには影響しない。表を作る側と引く側は同じ定義の中で実例を解決するからである。
- 案: 将来 `Interval/Identity.lean` で `deriving Hashable` を足すと実例が二つになる。そのときはこの実例を消す、という注記を docstring に足してもよい。

### 情報-2 受理の段の外に残る伸び

- 内容: results.md のとおり、残りの所要の大半は `checkProgram` である（数が 2 倍で時間が 2.4〜2.9 倍）。依頼の範囲外とした判断は妥当である。受理の段の中の局所解析にも、`ScopeLower.analyzeBlock` の記録の `++` と、`AtScopeLower.lowerExpr` の `Identity.surfaceSize` の再計算が残る。ただし入れ子の深さに比例する形で、段ごとの計測（single-1024 は 104 ms、single-2048 は 208 ms）でも二乗の伸びは見えない。

## 問題なしを確かめた点

### 1. 一致の定理の正しさと十分さ

- `acceptFn_eq_ix : @acceptFn = @acceptFnIx` と `acceptDef_eq_ix : @acceptDef = @acceptDefIx` は、関数の全体の等号であり、仮定を持たない。`@[csimp]` の求める形を満たす。差分の追加行に、`noncomputable`・`partial`・`opaque`・`implemented_by`・`@[extern]`・`unsafe`・`native_decide`・`ofReduceBool`・`sorry`・`axiom` は無い（`CheckAccept.lean` の `noncomputable section` は以前からのものであり、生成した C に `checkProgramAccepted` があるので、計算できる定義のままである）。
- 部品の等号も、すべて無条件である。`primResolve_eq_ix` は `funext` による関数の等号である。`dispatchedIx_eq`・`acceptRecords_eq_ix`・`legacyTable_eq_ix`・`statesIndex_getD`・`acceptOccurrence_local`・`acceptBody_eq_ix`・`openAcceptBody_eq_ix` も同様である。
- 作り方と意味の対応は次のとおりである。いずれも、定理が任意の列について等号を示す。
  - `firstIndex` は右から挿入するので、同じ番号は左（先）の値が残る。`find?` と `lookup` と一致する（`firstIndex_get?`・`firstIndex_lookup`）。
  - `statesIndex` は右から前置するので、番号ごとの列の順は `statesAt` の `filter` の順と同じである。
  - `dispatchIndex` は番号ごとに全記録の `isSome` の論理積を取り、記録のない番号は表に入れない。引く側は無い番号を `false` とする。これは `dispatched` の `!isEmpty && all` と一致する。
- 境界の場合も等号に含まれる。
  - 重複した番号: `firstIndex` は先を残し、`statesIndex` と `dispatchIndex` は全件を使う。
  - 空の本体: 表が空になり、解決は `none`、振り分けは `false`、状態は `[]` で、`factFree` の分岐に入る。
  - 記録のない番号: `getD … []` を使う。
  - 番号の無い出現は構成上なく、`occurrences` は全出現に番号を付ける。
- `acceptOccurrence_congr` は、`acceptOccurrence` が記録を `acceptCall` の `statesAt records k` だけで読むことを示す。このため、短い `localRecords` に替えても値が変わらない。
- `openAcceptBodyIx` は、閉じた由来の判定と残りの照合とで旧の解析（`analyzeBody`）を共有する。元の定義は同じ解析を二度走らせていた。共有しても等号の証明（`acceptBody_eq_ix` と `simp only`）で値が保たれる。
- `Std.HashMap` の補題（`getElem?_insert`・`getD_insert`）は `EquivBEq`・`LawfulHashable` を要する。上の情報-1 の実例の組でそれが満たされ、証明が通っている。ハッシュ値（`mixHash` と `String`・`Nat` の hash）は不透明な外部の実装であるが、正しさの証明はハッシュの値に依存しない。

### 2. 実入口まで届くこと

`checkProgramAccepted` から辿ると、`acceptProgram` → `acceptDef`／`acceptMethod` → `acceptFn` に至る。別機の生成済みの C で、次のことを確かめた。

- `CheckAcceptBase.c` の `acceptMethod` は `acceptFnIx` を呼び、`acceptProgram` の内側のラムダは `acceptDefIx` を呼ぶ。
- `SurfaceCheck/Main.c` は、`checkProgramAccepted` と `acceptDefIx` を呼ぶ。後者は `fn:` で関数を選ぶ `timedCheck` の分岐である。
- `SurfaceCheck/Batch.c` は `acceptDefIx` と `acceptMethod` を呼ぶ。
- `CertificateScan.observe` と `ProofRecheck.checkTable` は、`checkProgramAccepted` を経由する。
- リストの版の `CheckAccept_acceptDef(`・`acceptFn(`・`acceptAt(`・`tableFor(`・`primResolve(` を呼ぶ C は、`CheckAcceptBase.c`（リストの版の定義そのもの）だけである。`AtScopeAccept_dispatched`・`recordsAt`・`acceptRecords` を呼ぶのは `AtScopeAccept.c` だけ、`ScopeAccept_statesAt` を呼ぶのは `ScopeAccept.c` だけである（`acceptCall` が短い `localRecords` に対して呼ぶ）。
- `acceptFnIx`・`acceptDefIx` の C は、`resolveMap` を一度作って `resolveLookup` の閉包に捕え、記録・振り分けの表・旧の解析も一度ずつ作る。
- `firstIndex`・`statesIndex`・`dispatchIndex` の `foldr` は `List.foldrTR` に置き換わっており、長い列で処理系のスタックを積まない。

### 3. 主言明・公理・仮定

- 既存の定義・定理は一行も変わっていない。formal の差分は追加だけで、削除は 0 行である。主定理と受理の健全性の定理の文は差分の外にある。
- 別機で `AcceptIndex-axioms.lean` を走らせた（外側 0.93 秒、最大常駐 4,005,160 KiB）。35 件すべてが `[propext, Classical.choice, Quot.sound]` で、results.md の記録と一致した。前の 22 件は新しい定義に依存しないので、前後で同じになるのは当然である。
- `@[csimp]` の等号は証明済みであり、Lean の核の信頼の基盤に何も足さない。実行ファイルは以前から Lean のコンパイラとランタイムを信頼しており、置き換えはその範囲に収まる。この点で 07-04 の信頼の一覧（815 行・823 行）に足すべき前提は無い。
- 新しい依存も無い。`Std.HashMap` は Lean のツールチェーンに同梱された `Std` のもので、`lake-manifest` は変わっていない。

### 4. 計測と比較の記録

- results.md の「R50.20k の入力」の表の外側の時間・検査の時間・最大常駐・判定は、`measure-rows.jsonl` の 11 行と合う（`checkNanos` は 1 要素の列の値）。前の corpus の SHA-256 は、全体の入力を除く 9 行で一致する。
- 全体の入力の後の値も行と合う。終了 1、38.94 秒、32.14 秒、600,372 KiB、`cover` は `fn:43`・82481・`unknownSource` である。
- `compare-at-entry.jsonl` は 74 行すべてが `same: true` で、終了状態は両側とも 0 である。`compare-surface-all-0014.jsonl` は 12 行すべてが `same: true` である。
- `compare.py` は終了状態・時間の欄を除いた報告・書き出したファイルの SHA-256 を比べており、表の「一致」の定義と合う。

### 5. 文書と公開の可否

- 07-04 の 2 箇所（885 行・1676 行）の書き足しは、実装の名前と一致する。名前は `Surface.AcceptIndex`、`CheckAccept.acceptDefIx`・`acceptFnIx`、`acceptDef_eq_ix`・`acceptFn_eq_ix`、リストの版の `find?`・`filter`・`lookup` である。食い違いは中-1 の段落の整合だけである。
- 01-12 を直さない判断は正しい。01-12 の規則と `CheckAccept.tableFor`・`AtScopeAccept.dispatched` などの定義は変わっていないからである。実行の置き換えは処理系の段の事柄であり、規則の写しの対象ではない（07-04「01-12 との対応」の、規則を変えるときだけ写しを直す決まり）。
- 差分の追加行に、ローカルの絶対パス・`private/`・`work/`・`reference/`・docs/todo へのリンクは無い。改造のディレクトリ名の `TODO-` は規約の命名である。results.md は置き場を `<repo>`・`<out>`・`<fconn>` などの記号で書き、ホスト名だけを実名で書く。results.md のリンクは同じディレクトリのファイルと `../signatures.md` で、どれも存在する。
- `compare.py` は置き場を `OLD_BIN`・`NEW_BIN` で、`measure.py` は `NEW_SURFACE`・`R50_20K`・`FULL_CORPUS`・`FULL_PACK`・`FULL_PREV` で受け取り、絶対パスを含まない（`/usr/bin/time` は道具の名前である）。`pytests.sh` は `git rev-parse --show-toplevel` と `$HOME/.elan/bin` と `OUT` で動き、絶対パスを含まない。

## 処置（取りまとめ、2026-11-25）

作業者が `18abbabbb98fb9cef6d646a7d636d5a3c2c96b88` で、中-1（07-04 の文言と、削除済みの `holeLam_eq_decide` を引く記述）と軽-1〜軽-4 を処置した。指摘ごとの処置は [R50-L.15 の記録](../r50/r50-l.15/results.md)の「レビューの処置（RV-R50-L.15）」にある。軽-4 では拒否の経路の比較を足し、新旧の判定がすべて一致した。走らせていなかった三本の試験も終了 0 だった。情報-1（`Hashable` の実例の注記）は、Lean のビルドを作り直すのを避けて見送った。取りまとめが差分を読み、処置が修正案に合うことを確かめて取り込んだ。受け入れの前提（F-CONN の全件で拒否の鍵と理由の一致を確かめる）は、次の F-CONN で満たす。
