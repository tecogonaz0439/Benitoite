# RV-K10-plan のレビュー

- 日付: 2026-11-28
- 担当: Claude（Opus）
- 対象: 枝 `m014/k10-plan` の `e1040f5745a1c90c949c806458ba7aacf04a5011`（`k10/` の 10 ファイル: detail.md・units.md・signatures.md・checks.md・obligations.md・citation.md・changes.md・changed-files.tsv・k10-mentions.tsv・results.md）
- 基準: `081aec16fa1853d08e8ec08ac7ea86f7a19c33ac`
- 方法: 読むだけ（`git log/show/grep/diff/merge-base`、ソースと台本の grep と読み取り）。cargo・lake・`scripts/check-formal.sh`・`scripts/check.sh` は走らせていない。以下の「確かめた」はすべて `<repo>` のソースと文書を読んで確かめたことであり、実行の結果ではない。机上の反例で再現していないものは「要確認」と書いた。

## 確かめたこと（所見の前提）

- 重 1 の解消の設計（S04〜S07）は Lean の今の定義と食い違わない。`Surface/CheckInput.lean` の `Check.Input` は `functionSteps`・`methodSteps`・`fixedProofFunctions`・`fixedProofImplementations` を持つ。関数の本体は `CheckTables`・`CheckProgramSound` の `checkNamed` で `proofSteps := q.functionSteps n` を受け、`CheckDeclarations.definitionInput` が `d.proofSteps.getD q.proofSteps` で属性を優先する。メソッドは `CheckDeclarationBase.methodInput` が `q.methodSteps i m` を読む。今の `CertificateScan.withInheritedLimit` は固定の本体以外を一つの継承値で上書きし、`comparisonInput` は `functionSteps`・`methodSteps` と Header（`comparisonDefinition`）に倍率を掛ける。`Exchange/Convert.lean` の `SurfaceDef.toSurface` はメソッドの `proofSteps` を拒む（904 行）。detail.md「本体別の上限と Lean の先行」の記述はこれと一致する。
- `ProofRecheckSound.proofRecheck_sound` の結論は `CheckTables.CheckedUnder p.materials.program p.input ∧ CheckAccept.Accepted p.accept p.input p.materials.program` であり、上限は検査の予算としてだけ現れる。`inheritedPreparation`・`inheritedRecheck`・`inheritedStrict` も `withInheritedLimit` を定義として展開するだけである。したがって S07 で `withInheritedLimit` の中身を変えても、言明の形と健全性の向きは保てる見込みである。本体別の値を Lean に渡すと Lean の予算は今より小さくなる側に動き、Lean の受理が広がる穴は読んだ範囲には無い。
- 実入口の `SurfaceCheck/Batch.lean::Target.check` は `CertificateScan.comparisonInput` の後の入力（倍率を掛けた上限）で `checkDef`・`checkImpl` と `CheckAccept.acceptDef`・`acceptMethod` を呼ぶ。`SurfaceCheck/Main.lean` は `prepareWithProofSteps` を経て `timedCheck` か `runQueries` に入る。
- `tests/desugar_export/proof_queries.rs` の `Bundle::row` は、`productionLimit` を同じ corpus の Header と継承値から計算した `limit_for_body` と照合し、解き手は `comparisonLimit` で解く。
- checks.md「非 Top の関門と失敗の伝播」が引く `formal_plan.py` の関数と行番号（`_prepare_cli` 5028、`_check_gate` 6147、`_proof_cycle` 3472、`_valid_comparison_stop` 3672、`_rows` 693、`_merge` 874、`_verify_cli` 5606、`_run_child` 3280、`_exit` 640 など）は基準版と一致する。`_ComparisonFailure` は `ValueError` の子であり、`_comparison_exit` は行の検査の失敗を終了 1 に変える。
- `k10-mentions.tsv` の 549 行・152 ファイルは基準版の `git grep -n K10` と一致し、扱いの内訳 186＋180＋152＋31 も合う。obligations.md の 36 件（直す 1・照合 27・引用 3・渡す 5）、units.md の 12 単位と群ごとの所要（計 395〜635 分）の合計も合う。
- K10.06 の前後の版（`76b277caf`→`1a3e403a0` は R70.C-fix だけ、`bffd6c7cc`→`f9fa0bef6` は E-fix2 の二コミットだけで、いずれも祖先関係にある）は、指定どおりの差しか含まない。
- 文書に手元の絶対パス、`work/`・`private/` の参照、docs/todo へのリンクは無い（checks.md 17 行の一致は `network/` の部分文字列）。

## 所見

件数は重 0、中 4、軽 6、情報 2。

### 中

**中-1 比較用の上限だけで得た受理（`aboveProductionLimit`）の扱いが、文書の間で食い違い、実装する単位も判断の問いも無い**

- 場所: checks.md「全比較 F-CLOSE」の表の後の段落（「比較用だけで受理した入力、失った証明、拒否された証明書、任意の義務だけの停止を一括して一致とは扱わない」）、signatures.md S10 の「新受理の完了条件」、units.md K10.04・K10.08、detail.md「分岐する判断」。
- 問題: 重 1 の修正案は、`productionLimit` が Rust の選んだ値と一致することに加え、「製品上限を超えて得た応答の有無も記録する」ことを求めた。今の `formal_plan.py::_rows` は、`proof.status == "complete"` で P1 の候補でなければ、`aboveProductionLimit` が正の行も `matched` に数える（`_proof_assessment` は件数を数えるだけで、`_rows` はそれを判定に使わない）。checks.md は「一括して一致とは扱わない」と書くが、`_rows`・`_counts` を変える単位は無い（`formal_plan.py` の変更は S09 の版の表だけ）。S10 の新受理の完了条件にも `aboveProductionLimit` が入っていない。P1 の定義は「承認済みの比較条件で」であり、倍率 10 は承認済みの条件なので、今の `_rows` の扱いは P1 の定義には反しない。しかし、重 1 を閉じた後に「Rust は 9,000 で受理し、Lean は 90,000 まで使った応答でだけ受理した」行を一致に数えるのか、別の分類にして個別に報告するのかは、結論の読み方を変える判断である。
- 根拠: `scripts/check/formal_plan.py` の `_rows`（693 行から）、`_proof_assessment`（3414 行から）、`_verify_proof_run` の `aboveProductionLimit` の検査（4201 行付近）。重 1 の修正案（`reviews/RV-R70-stage-chatgpt.md`）。
- 修正案: J-K10 に独立の問いを一つ足す（例: J-K10-8「製品の上限を超えた応答でだけ受理した Rust 受理行の扱い」）。選択肢は (a) 今のまま一致に数え、件数と行を S10・`k10.08/results.md` に別に報告する、(b) 新しい分類として `_rows` で一致から外し、個別に承認する。(b) なら `formal_plan.py` の変更を受け持つ単位（.07 か .08 の前）と F-LOCAL の負例を置く。どちらでも checks.md の段落と S10 の完了条件を選んだ案に揃える。

**中-2 Rust が申告した本体別の上限を、Rust の実際の検査と独立に照合する経路が一つの対照しかない**

- 場所: signatures.md S01〜S03・S08・S10、units.md K10.02・K10.04・K10.06。
- 問題: 設計では、型検査が保存した値（S01/S02）を書き出し器が corpus の `effectiveProofSteps` に書き（S03/S04）、応答器の `body_limits` も Lean の S06 も同じ欄を読む。応答器の「独立計算」は同じ corpus の欄からの計算であり、書き出し器の誤りとは独立でない。Lean は `package.bnt` を読まないので、継承値の正しさを確かめる側は無い。書き出し器が誤った値（たとえば継承の 17,000 の代わりに既定の 100,000）を書くと、比較は一貫して通り、重 1 と同じ穴が「選択済み」の名で残る。これを捕まえるのは K10.04 の `settings-entry` の一対照だけである。加えて、書き出しの経路には設定表を持たない低水準の入口がある。`tests/desugar_export/at_entry.rs` 278 行は `typeck::typecheck` を、`interval.rs` 672 行は `typecheck_with_interval_observations` を呼び、RV-R70.C の I1 はこれらが `proof_limits: None` で全本体を既定の予算で検査すると記録した。S01 の値がこれらの経路の出力から取られると、設定付きの入力で既定値が「選択済み」として書かれる。
- 根拠: `proof_queries.rs` の `Bundle::row`・`limit_for_body`・`body_limits`。`desugar_export.rs` 1093 行の `pipeline::check`、`at_entry.rs` 278 行、`interval.rs` 672 行。`reviews/RV-R70.C.md` の I1。
- 修正案: (1) K10.02 の手順に、`TypeckOutput` を作る書き出しの全経路の目録（ファイル・関数・設定表の有無）を加え、`effectiveProofSteps` を書く経路は設定表を使う入口に限ること、低水準の入口から書くときは設定付きの入力を失敗にすることを完了条件にする。(2) K10.06・K10.08 で、全入力の利用者本体について、`effectiveProofSteps` を Rust の通常の報告から独立に組み立てた値（ソースの `@proofSteps` があればその値、無ければ報告の所有パッケージの選択値）と照合し、不一致を 0 件とする列を S10 に加える。報告の欄（`packages[].limit` など）が本体の所有者を引けるかは要確認であり、引けなければ書き出し器と別のコードで所有者を求める方法を詳細で決める。

**中-3 Lean の前処理と証明書の再検査も本体の上限を使うので、上限を下げると P1 の違反に見える拒否が予見できる**

- 場所: units.md K10-L.02 の「手順と条件」、detail.md「分岐する判断」。
- 問題: Lean では `CertificateDraftCheck.lean` の `factsEntailed`・`proofDraft`・`subtypeDraftAs`・`Closed.valsTel` と、`CheckSupport.lean` の `factsEntailed`（`c.check limit premise p`）が `q.proofSteps` を使う。Rust は R70.14 と R70.C-fix で、値・スロット・枝の事実の構築を固定の予算 `FIELD_RELATION_BUILD_STEPS = 100_000`（`typeck/limits.rs` 17 行）へ移した。今は Lean も既定の 100,000（比較では 1,000,000）で検査しているので差が見えない。S06 で属性 9,000 の関数に 9,000（比較では 90,000）を渡すと、Rust は固定の 100,000 で作った事実で受理し、Lean は同じ事実の検査を本体の予算で行って止まる組み合わせがありうる。K10-L.02 は「P1 が崩れる場合は局所の反例を示して止める」とだけ書き、事前の棚卸しも、崩れたときの選択肢も無い。Lean の前処理を固定の予算に移すのは Lean の規則の変更であり、07-04 の Lean 先行と定義・言明・仮定のレビューを要する。
- 根拠: 上の Lean の各定義、`crates/benitoite/src/typeck/limits.rs`、`reviews/RV-R70.C.md` の M1 と N1、`reviews/RV-R70.C-handling.md` の M1 の処置。証明書の検査の手数が Rust の解き手の手数以下かは読んだ範囲では分からない（要確認）。
- 修正案: K10-L.02 の手順の最初に、Lean の `proofSteps`・`limit` の全使用箇所を、Rust の「葉の判定（本体の予算）」と「事実の構築（固定の予算）」に対応づける表を作ることを加える。表で固定の予算に当たる箇所が本体の予算を読むなら、`settings-entry` の 9,000 の関数で受理と拒否を局所に確かめる。そのうえで、J-K10 に独立の問いを足す（例: 「Lean の事実の構築・証明書の検査の予算を、Rust と同じ固定の予算に揃えるか」）。揃える案は Lean の受理を Rust に近づけるが Lean の規則の変更になり、揃えない案は新しい不一致を個別の判断へ回すことになる。どちらも書ける形は変えない。

**中-4 K10.06 の旧 Rust の全件採取が既定の割り当てに入っており、見込みが無い**

- 場所: units.md K10.06 の手順、checks.md「全比較 F-CLOSE」の表の最後の二行、detail.md J-K10-6。
- 問題: K10.06 は、四つの過去の版（`76b277caf`・`1a3e403a0`・`bffd6c7cc`・`f9fa0bef6`）と現行で、全比較の入力の Rust の check を採ることを手順に置く（四組目の一回目は `e8e88b8d6` の版で走ったので、その採否は再利用できない）。J-K10-6 は「全入力の旧 Rust の採否採取は .06/.08 の一部として計画する」を推し、「もう一周の全比較相当に及ぶ場合」だけを諮るとする。所要は checks.md でも「不明」である。plan.md の F-CLOSE の行にこの採取は無いので、計画に無い長い実行を既定で足していることになる。一方、F-CLOSE の P1 の関門（`_rows` の `_is_p1_violation`）は、現行の Rust が受理した全行に Lean の受理を求める。前後の採取は P1 を閉じるためではなく、新受理を名指しして報告するためのものである。そのため、母集団を絞れる余地がある。
- 根拠: units.md K10.06、checks.md 79・81 行目付近、plan.md 424 行の F-CLOSE の行、`formal_plan.py::_rows`。重 1 の修正案の条件 2 は「M1 と E-fix2 の新規受理ごとに」としている。
- 修正案: J-K10-6 を、母集団と見込みを示す問いに改める。たとえば (a) N1 は `@proofSteps` を持つ入力だけ、E-fix2 は線形の選言を前提に持つ入力だけを過去の版で採る、(b) 全入力を採る。小さい試行（数十入力）で一版あたりの時間を測って見込みを示してから決め、K10.06 の手順を決めた範囲に合わせる。

### 軽

**軽-1 非 Top の関門の説明が、`check_named.py` の実装と合わない**

- 場所: checks.md「非 Top の関門と失敗の伝播」の冒頭段落と「独立の六入口・範囲・外部」の行。
- 問題: 冒頭は「`check_named` は Lean 二入口の `nonTopRanges` が固定の `range_count > 0` と一致することを求める」と書く。実装（548〜553 行、582〜585 行）の `range_count` は、`rangeComparison` を持つ項目について、生成した corpus から候補を除いて数えた値であり、固定の期待値ではない。書き出し器が非 Top の一つを Top に替えると、corpus と Lean の報告の件数がともに一つ減り、全部が Top にならない限りこの検査は通る。`formal_plan.py` の表層の要約（4383 行付近）も `nonTopRanges` を足し合わせるだけである。固定の件数と照合するのは `formal_interval.py` の範囲の入力（298〜305 行の `nonTopRanges`・`nonTopRangesMinimum`）である。したがって「既存の非 Top の一つを同じ型の Top に」の負例が、六入口の経路で「固定数・対象に差、部分終了 1」になるかは要確認である。
- 修正案: 冒頭の「固定の」を実装どおりに直す。K10.07 の完了条件に、この負例が検出されなかった場合の扱い（関門を固定の件数と照合する形に強める台本の変更として F-LOCAL を通し、changes の段を明記する）を書く。

**軽-2 F-CLOSE の見込みの下端が、前回の実績を下回る**

- 場所: detail.md「見込みと枠」の表、checks.md「全比較 F-CLOSE」の最後の行、J-K10-5。
- 問題: 見込みは「2 時間15分〜3 時間40分」である。四組目の一回目は、束の送付（14:45）から前後比較の終わり（17:22）まで 2 時間37分だった（`r50/r50.20-acceptance/acceptance-results.md` の時刻表）。今回は入力（R60 の 92＋2、閉じた範囲の 10 など）と本体別の上限の照合が増え、計画の作り直しも入るので、前回より短くなる根拠が無い。上端の 3 時間40分は、前回の二回目の途中までを含む実績と比べても余裕がある。
- 修正案: 下端を前回の実績以上（たとえば 2 時間40分）にし、小試行の後に更新すると書く。計画の作成・束の送付の前の準備の所要を含めるかどうかも明記する。

**軽-3 索引と分類を作った台本が改造の中に残っていない**

- 場所: results.md「試行と検査」の `<tmp>/mentions.py`・`changes.py`・`stages.py`・`validate.py`。
- 問題: `k10-mentions.tsv` の扱いの分類、`changed-files.tsv` と changes.md の分類の表は、これらの台本の出力である。台本は一時の置き場にあり、分類の規則を後から再現できない。AGENTS.md「ディレクトリ構成」の `work/` の行は、結果の根拠になる台本を改造のディレクトリへ写すことを求めている。
- 修正案: 四つの台本を `k10/` の下へ写し、results.md の表から相対リンクで引く。写さないなら、分類の規則を文書に書く。

**軽-4 索引の「分担の参照」（H36）に、具体の申し送りが混ざっている**

- 場所: `k10-mentions.tsv` の扱い「比較・作業の分担の参照」の 152 行。
- 問題: 例として、`reviews/RV-R60.A-handling.md` 11 行（軽-1 の隠れた層の符号を K10 へ渡す）、`r60/r60.03`・`.05`・`.06`・`.09`・`.11a`・`.12` の results の新しい golden と証拠の申し送り、`r70/r70.14/results.md` 124 行、`r70/r70.c-fix/results.md` 20・32 行、`reviews/RV-R60.D.md` 44・123 行が H36（結論を弱めない・D10/V10 への引き渡し）に対応づけられている。内容はそれぞれ H27・H19・H02・H03・H25 などで覆われているので漏れではないが、索引を照合の根拠に使うと対応が誤る。`reviews/RV-R70.C-handling.md` 13 行の I2（形式検査の比較の 2 箇所の既定値の変化）も H02・H03・H10・H11 にまとめて対応づけられ、H11 の出どころに I2 の名前が無い。
- 修正案: 上の行の対応を実際に覆う H の番号へ直す。H11 の出どころに RV-R70.C の I2 を加える。

**軽-5 「全作業」と「全L」の受け持ちの義務を数えない理由が書かれていない**

- 場所: obligations.md「義務の対応」の冒頭段落。
- 問題: 受け持ちが「全作業」の O123（担当・資源・証拠の回収、`-M` と RSS、本体の終了）は K10 を含む。R70 の計画のレビュー（`reviews/RV-R70-plan.md` の中-1）は、O123 を数えない場合はその理由を一文書くよう求め、R70 はそうした。K10 の下書きは O123 に触れていない。また、K10 は Lean の単位（K10-L.01〜.03）を持つが、受け持ちが「全L」の O016（本番の主定理の公理の依存）・O027（最大常駐量の記録）・O118（作業 ID をコメントに残さない）を K10-L に当てるかどうかも書いていない。
- 修正案: O123 を数えない理由を一文書く。「全L」の三行は、K10-L が L 段に当たらないことを書くか、K10-L の A-L と記録の条件に写す。

**軽-6 F-CLOSE の結果の置き場が plan と違う**

- 場所: plan.md の検査の割り当ての F-CLOSE の行と「結果とレビュー修正の管理」の K10/F-CLOSE の行（どちらも `k10/results.md`）、obligations.md の O086・O091・O121 の行（`k10.08/results.md`）。
- 問題: 下書きは `k10/results.md` を下書きの記録に使い、F-CLOSE の結果を `k10.08/results.md` に置く。plan の参照から F-CLOSE の結果へ辿れない。
- 修正案: 段の集約 `k10/results.md` に F-CLOSE の要約と `k10.08/results.md` への参照を置くと detail.md か checks.md に一文書く。

### 情報

**情報-1 引用票の「引用可 0」は `reuse-plan` で機械的に確かめられる**

`formal_plan.py` には `reuse-plan --plan --input --previous-plan --previous-results --output` がある（8588 行）。citation.md は「`reuse-plan` を実行して 0 件と確認したわけではない」と正直に書いている。旧の計画と結果が別機に残っているので、新しい計画を作った後に取りまとめが `reuse-plan` を一度走らせれば、J-K10-5 の根拠を文書の判定から実際の照合に替えられる。所要が短いなら、K10.08 の前の手順に入れるとよい。

**情報-2 J-K10-7 の段末の担当**

J-K10-7 は段末のレビューを R50〜R70 と同様に ChatGPT Pro とする案を推す。要所のレビューの担当には設計者の既定の指示があるので、問いは担当を一から決めるものではなく、合成の前半を Lean を読める独立の担当に分けるかどうかの確認として示すと短くなる。

## 判定

重はない。重 1 の解消の筋（Header の外で本体別の実効値を渡し、Lean の `functionSteps`・`methodSteps` に設定し、`withInheritedLimit` で上書きしない）は、Lean の実入口の定義と健全性の定理の形に合う。ただし中-1（比較用の上限だけで得た受理の扱い）と中-3（Lean の前処理の予算）は設計者が決めるべき分岐であり、J-K10 に独立の問いとして無い。中-2 は重 1 と同じ穴を残しうる箇所、中-4 は計画に無い長い実行である。中の 4 件を詳細に反映してから設計者に諮るのがよい。軽は同じ変更で直せる。
