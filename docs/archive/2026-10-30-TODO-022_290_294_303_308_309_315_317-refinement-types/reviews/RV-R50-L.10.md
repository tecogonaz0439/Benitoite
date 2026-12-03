# RV-R50-L.10 の報告（R50-L.08 区間の交換の版 2 と R50-L.10 実入口の固定例）

レビューアは Claude Opus（サブエージェント）である。対象は `git diff ba7737448 b39827477` で、三つのコミットを含む。`c71be37a8` と `e8d57885c` が R50-L.08、`b39827477` が R50-L.10 である。読むのは `git show`・`git diff`・`git archive b39827477` の写しで行い、作業木には触れていない。

## 判定

**条件付きで可。** 重の所見はない。

Lean の変更そのものは、依頼の (1)〜(4) の要点を満たす。版 2 の読者は、正常値と返却値の欄を全 profile で必須にし、版 1 を拒否の対照として残している。L.10 の固定例は、受理・拒否・理由・位置を固定し、件数 0 や打ち切りを成功に数えない。定理の言明と公理にも変化はない。一方で、次の二点を条件とする。

1. **中-1（文書と実装の不一致）**: L.08 の版 2 に合わせて、01-12「区間解析の独立交換の読者」と 07-04 の対応する節を更新する。差分は設計書に触れていないので、両章は版 1 の読者と、返却値を比較しない規則を書いたまま残っている。
2. **中-2（固定の試験の欠け）**: L.08 で新しく加えた検査と比較の負例を、固定の試験に加える。対象は解析コンテキストのキーの所属、独立入力と別本体の返却値の不一致、型のない本体である。今は、コミットしていない局所の台本（`local.py`）で一度確かめただけである。

## 確かめた範囲と方法

- 差分の全体を読んだ（`Exchange.lean`・`ExchangeExamples.lean`・`IntervalDiff/Main.lean`・`test_interval_exchange.py`・`StandardRefinedEntryExamples.lean`）。あわせて units.md の R50-L.08・L.10・R50.15 の行、`r50-l.08/results.md`・`r50-l.10/results.md`、01-12 と 07-04 の該当節、`obligations.md` の混在ラムダの行、Rust の `exchange.rs` の停止箇所を読んだ。
- `git archive b39827477 formal` の写しを、別機の包みで増分ビルドした。`Benitoite.Exchange.StandardRefinedEntryExamples`・`Benitoite.Interval.ExchangeExamples`・`intervalDiff` の 2,285 ジョブが、終了 0 で通った（427 秒）。ログには L.10 の固定例の 9 行の At、真偽の枝・合流・混在ラムダ・`List.at` の出力が、results.md と同じ判定で出ている。
- 固定例は `#eval` の中の `require` で失敗を例外にしている。例外を投げる `#eval` が `error:` となりビルドを失敗させることを、最小のファイルで別機で確かめた（`rc=1`）。したがって、これらの固定例は既定のビルドの関門として働く。
- `#print axioms` を、`readExpected`・`analyzeCorpus`・`evalCorpus`・`CheckAccept.checkProgramAccepted_sound`・`ProofRecheck.checkTable` について別機で確かめた。いずれも `propext`・`Classical.choice`・`Quot.sound` の範囲である。
- 変更したファイルに `sorry`・`admit`・`native_decide` はない（`admitsR` は JSON の欄名である）。差分の `theorem`・`axiom` の行は 0 件である。
- 写しは使い終えた後に消した。

## (1) L.08 の版 2 の読取りと比較

| 観点 | 判定と根拠 |
|---|---|
| 必須欄 | 満たす。`readExpected` は全 profile で `widths`・`nonIntegerOther`・`returnedInteger`・`returnedWidths` を必須にした。旧の「base・flow では幅の欄を禁じる」分岐を削除し、`readIndependentExpected` も同じ欄を必須とする。`readWidths` は六欄の過不足と端点の値域を検査する。`ExchangeExamples` は三欄の欠落、六幅の各欄の欠落、Integer8 の 128 を、本番の `readExpected` で拒否する |
| 誤った配属 | 満たす。`validateExpected` に定義名を渡し、`context` の `next` と `identities` が他の定義のキーを持つ期待を拒否する（`analysis context key outside definition`）。別本体の名前と独立入力のキーの所属は、既存の検査を維持している。固定の試験の欠けは中-2 を参照 |
| 正常・返却・失敗の区別 | 満たす。`approximationJson` は、正常値を `normalValue`、返却値を `Report.returned`（独立入力は `IndependentResult.returned`）から別の欄に書き、`differences` は両方を比較する。`mayFail` は比較から外したままで、片方向の性質を保つ。`mismatch-returned`（正常値は同じで返却値だけが異なる）は、終了 1 と `["returnedInteger"]` を固定の試験で確かめる |
| 版 1 の拒否の対照 | 満たす。`decodeCorpus` は版 2 以外を拒否する。Lean の `#guard` が版 1 を `unsupported interval corpus version` で拒否する。`test_interval_exchange.py` の `invalid-version` も、版 1 を同じ理由で終了 2 とする。報告の版も 2 である（`IntervalDiff/Main.lean` の例外の報告を含む） |
| 型のない本体 | 満たす。`reportedBodyTypes` が `none` の本体は `missing body type` の不一致を記録し、比較件数から外し、`matched` を偽にする。従来のように `flow: null` のまま正常に抜けることはない |
| 全値域と Rust の書き出し | 一致する。Lean は親に `Report.returned`、独立入力に `IndependentResult.returned` を使い、未対応と停止で全値域を書く。独立期待の `expected()` も、`coverage` が `complete` 以外のとき、返却域の既定を `top` にした。R50.13 で Rust も全値域を出すという設計者の決定と食い違わない。旧の Rust の Bottom や `[3,3]` は、この読者では不一致として残り、一致に数えない |

### 中-1 01-12 と 07-04 が版 1 の読者のまま残っている

- 場所: `docs/design/01-spec/01-12-core-calculus.md` の「区間解析の独立交換の読者」（2694 行〜）。`docs/design/07-quality/07-04-formal-semantics.md` の「区間解析の独立交換の読者」（975 行〜）と「区間解析を含む全比較への接続」（1033 行）。
- 問題: 両章は L.08 の変更を反映していない。食い違う記述は次のとおりである。
  - 01-12 の `Exchange.Expected` の表は `widths : Option Json`・`nonIntegerOther : Option Bool` のままで、`returnedInteger`・`returnedWidths` がない。
  - 01-12 は「width・range・domain では…必須」と書く。実装は全 profile で必須である。
  - 01-12 の `flow` の説明「returned は実報告が記録しないので未知とし、型表に型のない本体の flow は null とする」は、実装と逆である。実装は、親と保存列の合併を返却値の型で写し、型のない本体を不一致にする。
  - 07-04 は「`interval-corpus` 初版1」「`version: 1`」と書く。
  - 07-04 は「base・flow の既存の期待にはこれらを要求せず、旧比較を保つ」と書く。
  - 07-04 は「`return` の返す区間は交換・比較していない。Rust が記録する returnedInteger も比較の期待へ入れない」と書く。
  - 07-04 は「独立交換は `interval-corpus` 1」と書く。
- AGENTS.md の設計書の規約（設計書は処理系が今実装している内容を書く）とレビューの観点 2（実装との対応）に反する。
- 修正案: 次を両章に写す。
  - 版 2 のヘッダ、全 profile の必須欄（正常・返却の整数と六幅、`nonIntegerOther`）。
  - 返却域の比較と、読出しの出どころ（`Report.returned`・`IndependentResult.returned`）。
  - `flow` の返却域が同じ本体の保存列の合併であること、`returnType` の選び方（ラムダとその内側の節は最も内側のラムダの宣言型、lazy は正常の型）。
  - `missing body type` の扱い、報告の版 2。
  - 版 1 の拒否は、「交換の形式の版」の扱いに合わせて書く。
  - 07-03 にも区間の交換の版を書いた箇所があれば揃える。

### 中-2 L.08 の新しい検査と返却値の負例が、固定の試験にない

- 場所: `formal/tests/test_interval_exchange.py` と `formal/Benitoite/Interval/ExchangeExamples.lean`。
- 問題: L.08 の results.md の表のうち、次の負例は、コミットしていない一時の台本 `local.py`（13,098 バイト、SHA-256 だけを記録）で一度実行しただけである。
  - `different-independent-return`・`different-embedded-return`: 返却値だけが独立入力または別本体で異なる場合の不一致。
  - `wrong-embedded-key`: 新しい `analysis context key outside definition`。
  - `independent-early-return`・`lambda-early-return`: 独立入力のキー 5 の `[17,17]`、ラムダの Integer8 の `[11,11]`。
  - `missing-parent-*`・`missing-embedded-*`・`missing-independent-*`: 位置ごとの欄の欠落。

  固定の試験に移ったのは、親の `mismatch-returned`、版 1、読者の欄欠けと端点だけである。units.md の L.08 の行が求める「別本体誤配属を拒否」「同じ正常値・違う返りを不一致」は、親以外の位置では退行を捕まえる固定の試験がない。新しく加えた解析コンテキストのキーの検査にも、負例がない。

  AGENTS.md の `work/` の行は、結果の根拠になる台本を改造のディレクトリへ写すよう求める。ハッシュだけを残せるのは、大きな生の記録に限られる。
- 修正案:
  - 上の負例のうち、少なくとも次を `test_interval_exchange.py` の `exercise` へ加える。独立入力の返却値の不一致、別本体の返却値の不一致、文脈のキーを他の定義にした拒否、独立入力・別本体の各位置で `returnedWidths` の一欄を欠いた拒否。
  - ラムダの別本体の返却値の正例（Integer8 の一点）を固定期待に加える。
  - `local.py` は、改造の `r50-l.08/` へ写すか、上の移行で置き換えたと記録する。

## (2) L.10 の At・σ と未変換の実入口

| 観点 | 判定と根拠 |
|---|---|
| 受理・拒否・理由・位置の固定 | 満たす。`coverRejection` は `cover` の理由 `unknownSource` と、鍵 `⟨"fn:0", 7⟩`・`⟨"fn:0", 11⟩` を照合する。`typeRejection` は種類 `rejected`、パス、理由の文字列を照合する。受理は `Except.isOk` で確かめる。固定の root と開いた `rvar 0` の両方で、return の外と内の二位置を入れ替える対照がある。拡大は同じ起点で受理し、cwd への拡大と逆向きを同じ位置・理由で拒否する。ビルドのログの 9 行は results.md と一致した |
| `directCallee`・`valueOf?`・`argValueOf?` | 満たす。`List.at` の 6 形を固定した。直接の三形は、C2 の `seen` が 6 行で、ゴールがリスト値の長さを使う。間接の三形は、子 22 の位置でスロットを使う。受理と拒否はパスまで照合している |
| 開いた範囲の真偽の 24 照会 | 件数 0 や打ち切りを成功に数えない。`!report.incomplete && report.errors.isEmpty && report.rows.size == 24 && report.rows.all branchQuery` を要求する。`branchQuery` は未知の鍵を偽にし、sort・順序付きの前提・ゴール・省いた元番号を照合する。証明書なしの実入口の拒否（`[0,2,1]`）も固定した |
| 証明書の入れ替えの対照 | 成功に数えていない。局所の CLI では、入れ替えた応答で `stage=failed, reason=rejectedCertificates`、終了 1 となり、12 件が拒否、12 件が未決である。既定値での初回の試行（24 件とも `comparisonStepsExhausted`）は失敗として記録し、C17 の比較の指定で採り直している。合流では、他方の並びの証明書を Lean の固定例で拒否している。弱いのは、真偽の枝の入れ替えが形式の拒否（`malformed certificate or actions`）に留まる点である（軽-3） |
| 混在ラムダの Γ と逆変 | 満たす。C2 の 6 行の鍵・sort・ゴール・前提の先頭と末尾を固定した。閉じた版と開いた版の両方で、証明書なしの拒否、適合する証明書での受理、篩のない被呼出し側での拒否がある。呼出し側の番号をラムダ注釈へ置く `invalid function body scope`、引数を `Integer` にした場合にラムダ本体へ残る義務の位置も固定した |

## (3) 定理・公理

- 差分に `theorem`・`axiom`・`sorry`・`admit`・`native_decide`・`implemented_by` の追加も削除もない。
- 主な定理と実入口の四定理（`checkProgramAccepted_sound` ほか）の言明は変わっていない。新しい公理と信頼条件もない。
- `#print axioms` は上記のとおりで、results.md の 34 宣言と 49 宣言の一覧とも整合する。

## (4) 混在ラムダの書き出しの停止の引き渡し

- 記録はある。`r50-l.10/results.md` の「P1 候補と引き渡し」は、次を記している。Rust の型検査は成功したが、`desugar_export` の交換の書き出しが `exchange.rs` の `a lambda or hole annotation refinement must not be dropped` で終了 101 になった。三文書は生成されていない。これを R50.15 へ P1 候補 `mixed-lambda-refined` として引き渡す。独立の固定例の受理を一致件数に加えないことも明記している。
- 篩を落として進むことを禁じる検査が作動したものであり、黙って弱めた形ではない。
- ただし、引き渡しは L.10 の results.md にしか書かれていない（軽-4）。

## 軽・情報

### 軽-1 返却値の Boolean・その他の成分を交換しない

`approximationJson` が書く返却値は、`returnedInteger` と `returnedWidths` だけである。`returned.boolean`・`returned.other`・`returned.nonIntegerOther` は比較されない。D65 の必須欄の範囲には合う。中-1 の文書の更新で「返却値の比較は整数七種に限る」と明記するか、必要なら後の版の欄として記録する。

### 軽-2 `flow` の返却型の選び方を確かめる試験がない

`reportedBodyTypes` は、ラムダとその内側の節に、最も内側のラムダの宣言型を選ぶ。lazy は正常の型を選ぶ。どちらも新しい論理である。この型は、比較しない `flow` 欄と非 Top の判定だけに効くため、誤っても固定の試験は失敗しない。中-1 の文書化とあわせて、`flow` を比較の対象にするか、観測専用であると明記する。

### 軽-3 真偽の枝の証明書の入れ替えが、形式の拒否に留まる

局所の CLI で入れ替えた 12 件は、すべて `malformed certificate or actions` で拒否された。操作列の不整合で落ちており、論理として誤った整形済みの証明書を拒否することは示していない。合流では、Lean の固定例が他方の並びの証明書を拒否している。真偽の枝でも、同じ形の Lean の固定例（整形式で、他方の真偽のゴールの証明書）を加えるとよい。あわせて、24 行が四つの鍵に 6 行ずつであることも照合するとよい。今の `branchQuery` は、各行の内容は照合するが、鍵ごとの件数は数えていない。

### 軽-4 P1 候補の記録を、群の P1 の表と R50.15 の入力に写す

`mixed-lambda-refined` の書き出しの停止は、`r50-l.10/results.md` にだけある。`r50/results.md` の「P1 の状態」の表か、R50.15 の起動時の依頼に、次の三点を一行で写す。停止の位置（`exchange.rs` の `lambda_annotation` の `Dropped`）、終了 101 を除外でなく失敗として数えること、Lean は独立の固定例だけを受理していること。あわせて、L.10 の小さな入力（`mixed-refined.bnt` 330 バイト、`mixed-plain.bnt` 317 バイト）を、改造の `r50-l.10/` へ写す。

### 情報-1 L.08 の版の対照と全値域の一致

Python の独立期待は、未対応と停止の返却域を `top` とし、完走を `bottom` とする既定に変わった。Lean の読出しと同じ規則である。R50.13 で Rust を全値域にそろえた後、この既定と実際の書き出しが一致することを、全比較で確かめる。
