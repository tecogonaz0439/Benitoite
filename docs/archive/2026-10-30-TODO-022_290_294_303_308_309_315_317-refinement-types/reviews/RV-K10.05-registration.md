# RV-K10.05-registration: J-K10-4 の承認に従う登録（c16190ea7）のレビュー

レビュー担当: Claude（Opus 5.5）。基準 `9db1d297992dde902085de499a9b9dacb80f4bd9`（承認前の採否表と質問票）、対象 `c16190ea7d24b16273f3dff390de29f2c4d0a26c`。git の読み取りと短い Python で確かめた。cargo・lake・`check-formal.sh` は走らせていない。

## 判定

取り込んでよい。件数は重 0・中 0・軽 4・情報 3 である。登録した集合は採否表の 107 件と過不足なく一致した。既存の行の判定は一行も変わっていない。再固定した 53 行で変わったのは証拠の欄だけだった。軽の 4 件は記録と保守性の問題であり、取り込みの前でも後でも直せる。cargo・lake は走らせていないので、Rust の実行と別機の Lean の結果は確かめていない。

## 読んで確かめたこと（推測ではない）

### 1. 承認の範囲

- **採否表 176 行の内訳。**
  - 承認 J-K10-4 は 107 行で、群 1=72、群 2=16、群 3=9（golden 7・entry-acceptance 2）、群 4=3、群 5=7（拒否 6・受理 1）。
  - 残りは承認済み 25、既存 28、比較外 16 である。承認済みと既存を足した 53 が再固定の対象と一致する。
- **期待の台帳（新設、524 行）。**
  - 先頭の 443 行は、R60.23 の `expected.json` と鍵も順序も同じである。
  - 追加の 81 行の鍵の集合は、群 1・4・5 で Rust が拒否する行の集合（72＋3＋6）と一致した。
  - 81 行の `comparison`・`rust`・`lean`・`reason` は採否表の `proposed` と全件一致した。`batch` は null、承認は設計者・2026-11-29 である。
  - 81 行の符号と主位置を各 `.diag.json` の最初の error と照合し、差は 0 件だった。
  - 受理の行は台帳に入っていない。
- **routing と exchange の manifest。**
  - 1,832 行から 1,937 行になった。旧行は全欄が元のまま、順序も保たれている。
  - 追加 105 行の名前の集合は、golden の承認行と一致した。内訳は群 1 が 72、群 2 が 16、群 3 が 7、群 4 が 3、群 5 が 7 である。
  - 拒否は 81 行で、routing の `excluded` の先頭は承認した符号と一致する。群 1・5 は採否表の `diagnosticSequence` とも一致した。
  - 受理の 24 行は routing が `excluded: []`、exchange は `excluded` の欄なしで、既存の慣習どおりである。
  - 二つの manifest の `excluded`・`scopes`・`coverage` は互いに一致する。exchange の `programs` 以外の欄は変わっていない。
- **`cases.json`。** 既存の 13 行は不変で、2 行を `accepted/matched` で足した。必須 15 行の内訳は matched 7・expectedRejection 8、controls 2 行は不変である。
- **`formal-fragment-rejections.json`。** 既存の 26 行は不変で、6 行を足して 32 行になった（整形専用は 22）。符号と位置は採否表の群 5 の提案と一致した。
- **削除行。** diff の `-` の行は、`at_entry.rs`・`check_at.py`・`test_entry_acceptance.py` の件数の固定値 13 の 3 か所だけだった。

### 2. 53 行の再固定

- 443 行の旧と新で差がある欄は `evidence` だけで、差のある行はちょうど 53 行（rustDiagnostic 26・outOfScope 24・noMainFile 3）だった。判定と承認の欄の差は 0 件である。証拠のパスの集合は変わっていない。
- 更新した参照は 79 で、説明と一致する。
  - routing が 29（`8c764bec`→`bdfd5abd`、432,818 バイト）。
  - exchange が 24（`df475707`→`54bee26f`、590,459 バイト）。
  - 断片のファイルが 26（`6890e0a6`→`b466a251`、10,243 バイト）。
- 台帳の全 1,117 証拠（1,003 ファイル）の大きさと SHA-256 を、`git show c16190ea7:<path>` から計算した値と照合した。不一致・欠落は 0 件だった。
- R60.23 の `expected.json`、R60/R70 の旧記録、`adoption.jsonl`、`evidence-only.json` は変わっていない。

### 3. 写した入力とゴールデン

- 写しの 28 ファイルを元とバイト単位で比べ、全件が同じだった。
  - 束縛 5 件（project の 4 ファイルを含む）。
  - 属性の正 2・負 3 の `.bnt`・`.mode`・`.exit` と project の 4 ファイル。
  - `length-lower-bound.bnt`。
- 負例 3 件の `.diag.json` の差は `file` のパス（`tests/fixtures/method-proof-steps/`→`testdata/types/`）だけだった。
- 新しい sidecar は、束縛 5 件と属性の正 2 件が `check`・終了 0、負 3 件が終了 2 である。
- results.md の写しの表の SHA-256 は実ファイルと一致した。ゴールデンは 10 件（束縛 5・`method-proof-steps` 4・`trait-proof-steps` 1）である。
- `crates/`・`scripts/`・`formal/tests/` から改造のディレクトリを指すのは、`check.sh` と `test_policy.py` の既存の 6 か所（構文検査の対象の名指し）と、新しい台帳の中のパスの文字列だけだった。試験が改造のディレクトリを読む箇所はない。台帳の文字列は軽 1 で扱う。

### 4. 台本と試験の変更

- `at_entry.rs`・`check_at.py`・`test_entry_acceptance.py` の変更は、件数を 13 から 15 にしただけである。
- `verify_adoption.py` に、期待を緩める形や `except`・`continue` で落とす形はない。主な検査は次のとおりである。
  - 承認の群の件数、manifest の旧行の全欄の同一性、追加の鍵が承認と等しいこと。
  - `cases.json` と断片のファイルが旧に追加を足したものと等しいこと。台帳全体が再生成と等しいこと。
  - 再固定が `judgmentUnchanged` の 53 鍵に限られ、参照数が 29・24・26 であること。
  - 局所 C16 が 499 行であること。
- 別機の手順の試験名（`export_desugar_corpus` と `scope_tables::at_entry::exports_entry_acceptance` など）は実在する。

### 5. 記録

- results.md の件数（81・105・1,937・937・15・32・22・499・506・533）は成果と一致する。
- K10.06 への申し送り（群 2 の 16 件と定数 1 件を Lean が拒否すれば P1 の不一致として直し、除外や比較不能に移さない）は決定と一致する。`formal-surface-approval.md` の「正例 17 件」「受理 26 件」とも整合する。
- 改造の文書の追加行に、手元の絶対パス・`work/`・`private/`・docs/todo へのリンクはない。results.md の相対リンクは全部生きている。

## 所見

### 軽 1：新しい台帳が改造のディレクトリのパスに依存している

- **場所。** `scripts/check/fixtures/formal-surface-expectations.json`。
- **問題。** 改造の外に置いた現行の台帳が、改造のディレクトリのパスを含む。
  - 443 行の `approval.decision` が `docs/2026-10-30-…/r50/r50.20c/approval.md` を指す。
  - 7 か所の `evidence` が r50.18a と r50.20p のファイルを指す。
- **根拠（読めば確定）。** `verify_adoption.py` の `verify_registered` は `ROOT / row["approval"]["decision"]` の指紋を取る。`prepare_registration_plan` は decision と evidence の実ファイルを束に写す。基準の版では、改造の外のファイルが改造の中を指していたのは `check.sh` と `test_policy.py` の台本の名指しだけだった。改造を `docs/archive/` へ `git mv` すると、台帳のパスと指紋の照合が壊れる。
- **修正案。** 保管の手順で台帳のパスを書き換えて再固定することを、K10.07 か改造の締めの申し送りに書く。改造に依存しない場所へ承認の記録を写す方法もある。

### 軽 2：results.md の「検査と停止の理由」に承認前と承認後の記述が混ざっている

- **場所。** `k10/k10.05/results.md` の「検査と停止の理由」の表（142〜145 行あたり）。
- **問題。** 見出しに「承認前」の印がない。
  - 「`_require_independent_surface_expectations` | 現行で終了 1」などの承認前の結果がそのまま残る。
  - 同じ表に、承認後の行「R60.23・R70.26 の過去の照合台本 … 新規 81 が加わったため」が加わった。この行は「登録後の局所検査」の表と重複している。
- **根拠（読めば確定）。** 「件数と採否」の見出しには「（承認前の記録）」を付けたが、こちらには付けていない。
- **修正案。** 見出しを「検査と停止の理由（承認前の記録）」とし、重複して足した行を承認前の表から外す。

### 軽 3：作業末の work の水準の実行が記録にも割り当てにもない

- **場所。** results.md の「登録後の局所検査」と「mpgz690edgew での確認」。
- **問題。**
  - 書いてあるのは、直接実行した試験と clippy・fmt、work の dry-run に停止がなかったことだけである。
  - `scripts/check.sh --level work --base 9db1d297992dde902085de499a9b9dacb80f4bd9` の実行も、dry-run が選んだ単位も記録していない。
  - 別機の手順にも work の実行がない。
  - 方針の自己検査の 41 件成功は、登録前の版についての結果である。
- **根拠（読めば確定）。** AGENTS.md の「テストの運用」は、作業末に work を一度実行することを求めている。この版は `verify_adoption.py`・`at_entry.rs`・`check_at.py`・`test_entry_acceptance.py` を変えている。
- **修正案。** dry-run が選んだ単位を results.md に書く。Lean を含む単位は別機の手順に加えるか、実行しない理由を記す。

### 軽 4：属性の負例 3 件と正例 2 件が、二か所に同じ内容で置かれている

- **場所。** `crates/benitoite/testdata/types/method-proof-steps-*` と `trait-proof-steps.*`、および元の `crates/benitoite/tests/fixtures/method-proof-steps/`。
- **問題。** 元の fixture は `cli_process/formal_check.rs`・`limit_reports.rs`・`desugar_export/method_proof_steps.rs` が読み続けている。今後片方だけを直すと、両者が黙ってずれる。
- **根拠（読めば確定）。** 同じバイトであることを確かめているのは、改造の中の `verify_adoption.py` だけである。この台本は自動の検査から実行されない。
- **修正案。** どちらかを正とし、試験から同じバイトであることを確かめる。その方針を test-audit の観点で記録してもよい。今回の取り込みを止める理由ではない。

### 情報 1：再固定の後の指紋は登録後の状態であり、承認前に報告した範囲より広い

- 承認前に報告した 53 行の差は、版 19→20 だけを含む指紋（`b1a3ae59`・`47a12438`）だった。今回の再固定は、105 行を足した後の manifest と 6 行を足した断片の指紋を使う。
- そのため、断片の参照 26 は承認前の `evidence-only.json` に現れない。対象の行は同じ 53 行で、results.md は三列の表で説明している。
- J-R60-11 の案 A の報告では、この点を設計者に添えるとよい。
- 照合の台本（`registered_ledger`）は、断片の参照について旧の指紋を固定していない。照合しているのは参照数の 26 だけである。

### 情報 2：局所計画の `untracked=[]` を実行時に照合しない

- `prepare_registration_plan` は `source.untracked=[]` を固定値で書く。
- `formal_plan.py` の `_worktree_source` が未追跡のファイルを照合するのは分散の計画のときだけである。単独の機械の局所計画では照合しない。
- 出力先の `target/` は `.gitignore` で除かれているので、今回の手順では問題にならない。

### 情報 3：results.md の「Git への書き込みは行っていない」の主語

- 冒頭の段落の文は、担当が書き込みをしなかったという意味と読める。しかし対象はコミット c16190ea7 そのものである。
- 主語を「担当は」と明示するとよい。

## 確かめていないこと

- cargo・lake・`check-formal.sh` の実行。`golden_suite`、`desugar_export` の 114 件の成功、Lean の部分の結果は results.md の報告をそのまま読んだだけである。
- exchange の manifest の `definitions`・`surfaceChecks` などの値が writer の出力と一致すること。台本の照合に委ねた。
- 別機の手順で、`--output "$O/$part"` の下に `part.json` ができる場所が、最後の `--c16` の引数と合うこと。取りまとめの実行の結果で確かめる。
