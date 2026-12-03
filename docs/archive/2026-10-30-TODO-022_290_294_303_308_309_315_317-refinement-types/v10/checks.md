# V10 の検査と候補の照合（下書き）

規範は [07-03「Implementation conventions and static checks」](../../../design/07-quality/07-03-compiler-testing.md#implementation-conventions-and-static-checks) である。以下は起動後の指示であり、実行済みの結果ではない。コマンドはリポジトリの根から実行する。B0 は [detail.md](detail.md) の改造の開始版、B_WORK は当該作業の直前の取り込み、B_STAGE は V10 の開始版、C は検査する清浄な移動前の候補の完全 ID を表す。.10 の受け入れまでは改造を `docs/` 直下に置き、.05 の移動後に行う確認は [保管への移動後の確認](#保管への移動後の確認) に限る。

## 四水準の割り当て

各回の最初に同じ引数の `--dry-run` を行い、選択と分類不能を保存する。表の `--only` に列挙した検査は同じ水準の分担であり、旧指定の `--full` と取り替えない。純粋な文書・移設・台本だけの作業へ Rust の全 lib を追加しない。途中では再現や該当テストだけ、作業末では選んだ集合を一度実行する。

| 水準と単位 | 構成・対象と実行の回数 | 機械・所要の仮置き |
|---|---|---|
| work .01 | 性能の記録だけの差分は分類で検査なし。測定は下の別枠 | 取りまとめ |
| work .02 | `scripts/check.sh --level work --base B_WORK`。追加した Rust のテストは .02 の手順で gc-stress も一回。Rust を変えた場合は既定 lib 全件、選んだ統合ターゲット、既定 clippy、fmt、規約・Skill・仕様印を各一回。候補の対象は `golden`・`desugar_export`・`coverage_export`・`cli_process`・`package_command` から変更入力の読者を選び、ほかの共有読者もあれば `--test` で足す。Lean の例を直したら `formal_build` を一回、単一例は途中の検査に限る | mpgz690edgew を第一候補。D10 の 893 秒と 2,806 秒を別の参考値とし、対象と冷暖で更新 |
| work .03 | 版・互換・lock を変えた作業。既定 lib 全件、fmt、既定 clippy と関係する `package_command`・`cli_process`・`build_info`・`skill_docs`、版表・文書例・生成物を各一回。二 lock を読んだ静的照合と許諾・勧告を、必要なら別機と手元の `--only` に分割 | Rust は別機。手元では必要な `licenses,advisories` のみ。時間は `--dry-run` の選択後 |
| work .04 | 仕様の text 例を変えれば `spec_examples` を一回、英語 reference の例は `reference_examples`、Skill は `skill_docs` と生成物、見出しは `heading_refs`（Lean 込み）、仕様印は `spec_tally`。共有実行器を変えれば `--test skill_examples --test stdlib_doc_examples` と三種の例の読者を選ぶ。自動で不足する検査は同じ work の名指しに含める | 別機、ビルドの待ちは不明 |
| work .06 | 移動前の検査台本の変更に `--only python_syntax,policy_selftest` を一回。V10 専用の台本が構文の収集対象外ならその構文を別に検査し、候補の台本の模擬再読と失敗の対照を一回行う | 別機。短い試行で更新、既存 work と同じ検査を重ねない |
| stage .06→.07 | 既定では独立の stage を追加しない。版・設定・生成物の接続は .07 の全ターゲットと .08 の実 CLI で直後に確認し、.06 の小試行は正式な全比較の準備にする。この割り当てを省略理由として残す。先に確認が要る共有境界をレビューが指定した場合だけ、`--level stage --base B_STAGE --only tests_related` に `--test package_command --test cli_process --test skill_docs` のうち該当名を渡して一回。直前 work と一致すれば引用 | 別機、実行する場合は試行で更新 |
| change .07 | `scripts/check.sh --level change --base B0` の選択全体を一度だけ満たす。Rust は既定・heap-verify の全ターゲット（examples 込み）、既定 doctest、heap-verify+gc-stress の lib/統合、二構成の clippy、fmt、規約、生成 Skill と仕様件数。ほかに文書例と見出し、Python・移行器・Skill 評価器の自己検査、方針、許諾、二 lock の勧告。LLM を起動する Skill 評価は含めない。全ターゲットに含む個別例は重ねない | ビルドと試験は別機。前版 3,994 秒は m4macmini の全体、D10 の 893 秒（Rust 等）と 2,806 秒（Lean・方針）は mpgz690edgew の部分実行。どちらも今回の別機全体の実測ではない。1〜2 時間を仮置きし別機の試行から更新。手元の二 lock は別枠 |
| change .07 の長い対象と Lean ビルド | `long_only` は heap-verify と heap-verify+gc-stress の ignored を構成ごとに一回。形式化の書き出しは除き、成功 0 件を拒む。`heap_checks` は候補 C で Miri と到達可能性の比較の両方を実行し、D10 の省略を引き継がない。`formal_build` は `sorry` なしの既定 Lean ビルドであり、.09 の全比較ではない。確定した選択どおり一回実行する | long_only 約 15 分＋ビルドは change の内数。Miri は 2026-11-29 の設計者の決定どおり mpgz690edgew。Miri の約 10 分＋ビルドは参考値で、今回の実時間は Lean とともに試行で更新 |
| release .08 | `scripts/check.sh --level release --base B0` の二単位を C で分担。別機の `--only release_stack` は `pipeline::tests::stages_fit_the_measured_stack_` を最適化ビルドで選び、成功ちょうど 10 件。手元の `--only advisories` と四ツールの再照合を別途記録。候補の版・同梱物・生成物・案内・実 CLI・配布の手動確認を含める。change の全回帰を繰り返さない | 別機の最適化 5 分＋ビルド、手元の二 lock は 1〜3 分目安＋DB 取得。手動は不明 |
| 四水準の外 .01/.09 | short、必要な targets、H06 の最適化版 120 回の採取、移動前の `check-formal.sh` 全比較。32 ビットは試さない | ビルド・試験を手元で行わない |
| work .05（受け入れ後の移動） | `--level work --base B_WORK --only python_syntax,policy_selftest,heading_refs` を移動後に一回。相対リンクとアンカー、台帳全行と証拠の指紋、承認参照は別に [移動後の確認](#保管への移動後の確認) を行う | ビルドと全比較は行わない。所要は不明 |

change は、以下の確定した全名を手元分と別機分に分けて同じ C で実行する。別機に `cargo-deny` がないため、手元は `--level change --base B0 --only licenses,advisories`、別機は残る 18 名を同水準の `--only` に渡す。手元へ渡す manifest、二 lock、設定の指紋を別機側と合わせる。change と release の勧告の表示は水準ごとに一回であり、同じ水準で二重に実行しない。

下書き時の B0 に対する change の `--dry-run` は終了 3 であった。分類不能は `scripts/check-heap.sh` と `scripts/release/licenses.sh` の二つ。[設計者の答え 5](detail.md#設計者の答え)に従い、選択された 20 名を次の分担で名指しする。候補 C の `--dry-run` で既知の二ファイルと選択が一致すれば、名指しの `--dry-run` を確認の上で実行する。`heap_checks` を含む。

```text
別機: fmt,lint_default,lint_heap,test_default_all,test_heap_all,test_stress,doc_default,source_rules,skill_generated,spec_tally,heading_refs,python_syntax,migrate_selftests,skill_eval_selftest,policy_selftest,long_only,heap_checks,formal_build
手元: licenses,advisories
```

release の `--only release_stack` も `--dry-run` で選択を確認した。いずれもビルドや検査を実行した結果ではない。

候補 C で分類不能のファイルや選択された名前に未承認の差が出た場合、または基準不明で終了 3 になった場合は、差と根拠を示して取りまとめから設計者に諮る。既知の分類停止の原因（D10 のコメント差分）と、改造全体に対し実行するヒープ検査の範囲は別々に記録する。終了 2 は指定の誤り、終了 1 は不合格として原因を分ける。最後に行う work の RSS は、主計画どおり本実行に計測を添えて採取し、計時専用のビルドを足さない。

short は別機の単独使用時に `python3 tools/bench/compare/run.py --tier short --state before=B0 --state after=<取り込み後の完全ID>`。両版の機種・構成・負荷をそろえ、出力の一致、採取できない点、退行の疑い、時間を記録する。K10 局所の短い比較を B0 比に代えない。同じ after が段末の対象を覆えば重ねず、必要な targets は対象 JSON と短い試行・所要を示して了承後に実行する。機械を替えた short と以前の m4macmini の時間は直接比較しない。

### 最適化版の採取（H06）

.01 で取りまとめが行う。E-fix2 の [作業末の修正](../r70/r70.e-fix2/results.md#作業末の検査で落ちたゴールデン)までを含む V10 開始時点の清浄な版を完全 ID で固定する。mpgz690edgew で short・他の測定・ビルド・長い検査と同時に走らせず、既定機能の最適化ビルドと採取を別に計時する。`R70_24` は改造内の `r70/r70.24` のリポジトリ相対パス、`H06_OUT` は新規の出力先を指す。

```sh
cargo build --release --locked -p benitoite
python3 -B "$R70_24/collect.py" --bin target/release/benitoite --out "$H06_OUT" \
  --layer real --layer boundary --layer settings \
  --steps 25000 50000 100000 200000 400000
```

[採取器](../r70/r70.24/collect.py)が [inputs.tsv](../r70/r70.24/inputs.tsv) と [controls.tsv](../r70/r70.24/controls.tsv) から選ぶ実スクリプト 7 本、境界 15 本、設定 2 本を各点につき一標本ずつ採る。採取器が入力ごとの単体・project の入口を選び、`BENITOITE_DEV_PROOF_ATTEMPTS=1` で手数を採る。計 120 回（各点 24 回）を manifest と子の終了で数え、設定層は出どころも照合する。CLI 未指定の補足採取と main のない文書例はこの 120 回に加えない。採取失敗、未実行、CLI が拒否した標本を区別し、欠測は成功に数えない。

版・target・機能・実行ファイルの SHA-256、入力の指紋、機械、コマンド、採取器の manifest と summary を `v10/performance/h06/` に残す。`v10/results.md` から引き、100,000 の点を基準に、受理・拒否、停止位置、手数、子の時間と最大常駐量（計測器と原単位）、採取全体の時間を示す。旧最適化版と修正後の非最適化版の時間とは直接比較しない。既定 100,000 は再議決しない。

## F-FINAL の準備・実行・合成

[主計画の F-FINAL](../plan.md#検査の割り当て)のとおり、最終の関係状態では [07-03 の最終状態の規定](../../../design/07-quality/07-03-compiler-testing.md#recording-and-citing-results) と [K10.09 の引き継ぎ](../reviews/RV-K10.09-handling.md#引き渡し) を適用する。F-REG、F-CONN、F-CLOSE とは別の、V10 で予定する唯一の最後の全比較であり、前の部分を一件も再利用しない。移動前の候補 C で .06 の準備から .09 の合成と独立再読まで行う。[問い 4](detail.md#設計者の答え) の了承は .06 の短い試行の後に改めて得る。.10 の受け入れ後に .05 で移し、F-FINAL を走らせ直さない。C の通常 CLI と交換用構成の CLI を区別し、両方を C から作る。

| 順 | 実施することと進む条件 |
|---|---|
| 1. 候補と入力 | C・木の ID・Git 状態、Rust/Cargo/Lean/elan/OS/機械、機能、入出力の指紋を固定する。母集団は golden 938＋生成 1,000＝1,938 入力。承認済みの `function-proof-steps-accepted` を含め、鍵の集合と版を照合。暫定 `golden.matched` 1,158 は表層のバッチ行の数であり、入力数ではない。K10.08 の古い 937/1,937/1,156 や corpus 20 を V10 の期待に使わない。候補の交換と台帳を読み、固定値に予想外の差があれば承認・鍵を示して止める |
| 2. 実行器と再読の対照 | [K10.08 の起動案](../k10/k10.08/plan.md)と [実行台本](../k10/k10.08/run.sh) を出発点に、[formal/README の入口](../../../../formal/README.md)と照合して候補用の台本を固定する。母集団・版・割り当て・旧資料の指紋を K10 のリテラルから独立に確認する。`readback.summarize` は `_input_key` へ `group,input` の射影を明示し、四欄の行キー自体は別に保つ。合成を入力にした小規模の正例と、欠落・重複・改変・再利用を拒む例を実際に再読する。`--dry-run` の表示だけをこの成功に数えない |
| 3. 外部と上限の先行確認 | `outOfScope` の交換の実要素と表層の詳細・除外理由を、入口と入力・定義の鍵へ結び、外部型と外部関数の旧除外を数える。行の `reason` の区分名だけを文字検索しない。二理由を各一件入れた検査用の負例で失敗することを確認。名の付いた元定義、別本体、手書き交換で外部の正の観測を揃える。独立 S10 は [K10.08 の採取と照合](../k10/k10.08/s10/README.md)を候補の版に合わせる。生成の通常本体の先行照合と独立した全関数/実装メソッドを分け、定数は交換 21 の実効上限の局所対照で別に確認する |
| 4. 準備と配布 | 三機の build（既定 Lean、必要な Rust・応答器）から、新規の writer 全件、draft、`prepare`、上限の先行照合、`pack-worker` の順。台本一式、実行計画、入力・期待・上限先行照合・部分配分の SHA-256 と判断者を起動票へ固定し、配布先でバイト数と指紋を再確認。K10.08 の 127 比較部分と 10 ビルド ID は配分の目安であり、C の計画から全部分を列挙し直す |
| 5. 小試行と本番 | m1macmini・intelmacmini・mpgz690edgew 各一部分を各 1 並びで試し、経過・RSS・空き・実効上限を更新。比較の構成と C が同じなら小試行の本番部分を一度だけ採用する。担当は三機の全配分、再利用なし、所要、見張りと再開条件を示し了承を得る。mini は各 1 並び、mpgz690edgew は並行 5 と後続の重い直列群を分ける案。mpgz690edgew の外側は `MemoryMax=64G`・`MemorySwapMax=0`、子の既存上限は変更せず、Lean の `-M` は候補の設定に従う。他の重い処理を同機に重ねない |
| 6. 集めて合成 | 受信後に部分・結果の指紋を読み、`before-collect` → `collect` → 集約先で `run-worker --part named-final-0000` → `merge --final` → `verify --final` → 三 manifest を順に実行する。CLI の必須引数は旧台本の close と現行の `--help` に従い、下記の変数に展開する。計画の各非ビルド ID は一つ、必要な各 (機械, ビルド ID) も一つ。終了非 0 の採用部分、未到達・余分・重複、再利用 manifest、`judgment.reused` の非空を拒否する |
| 7. 最終結果の読み戻し | 合成の終了 0 を確認の上、修正済みの `summarize`、C16、解析上限の位置、外部理由、非 Top、P1、独立 S10 の順に原報告まで再読する。manifest は脱糖・網羅性・区間の三つで、同じ計画の SHA-256、全ファイル、件数、参照を対応させる。その後に旧結果の指紋を照合し、`compare-results` と `formal_proof_compare.py` で前後差を説明する。旧資料欠落は前後差の未確認として扱い、新規の入力を旧結果で補わない |

準備機・各 worker・集約先での主要コマンドを示す。`P` は計画、`B` は束、`STORE` は受領済みの部分を集める場所、`MERGED` は新規の合成先である。`DRAFT` は下書き、`PREP` は準備先、`PACK` は配布束、`ID` は割り当てた部分、`NODE`・`JOBS`・`RESULTS` は各機の名称・並列度・出力先。複数の部分 ID は `--part` を反復して指定し、小試行で採用する部分を本番の指定から外す。

```sh
bash scripts/check-formal.sh prepare --plan "$DRAFT" --output "$PREP"
bash scripts/check-formal.sh pack-worker --plan "$P" --input "$B" --output "$PACK" --part "$ID"
bash scripts/check-formal.sh run-worker --plan "$P" --input "$B" --machine "$NODE" --jobs "$JOBS" --output "$RESULTS" --part "$ID"
bash scripts/check-formal.sh collect --plan "$P" --output "$STORE" \
  --source "$M1_RESULTS" --source "$INTEL_RESULTS" --source "$MPG_RESULTS"
bash scripts/check-formal.sh run-worker --plan "$P" --input "$B" \
  --machine mpgz690edgew --jobs 1 --output "$STORE" --part named-final-0000
bash scripts/check-formal.sh merge --plan "$P" --input "$B" \
  --results "$STORE" --output "$MERGED" --final
bash scripts/check-formal.sh verify --plan "$P" --output "$MERGED" --final
```

### 最後に照合する内容

| 対象 | 合格の条件 |
|---|---|
| 六入口と全関係定義 | `desugarDiff`、`builtinCheck`、`coverageDiff`、`coverageProgramDiff`、`surfaceCheck`、`surfaceCheckAll` の全入口と手書きの独立交換、区間の identity/manifest/range/vm、独立評価関係と実 VM、全関係定義の件数と鍵を確認。通常・名前付き・独立交換の非 Top を入力と期待へ結び、脱糖と表層を合算しない |
| P1 と倍率 | 候補 Rust が受理した全入力を起点に、固定済みの対象外と対象内を鍵で区別。旧 Rust の未採取・不一致を理由に取り除かない。倍率 1 の実入口の終端と、比較倍率・再検査での終端を分ける。未到達、準備失敗、未承認の不一致、P1 違反、想定外の unknown、交換未完は各 0。承認済みの拒否や解析上限の入力を成功や準備失敗に変換しない |
| 製品の上限超過と S10 | 製品の上限を超える見込みは旧 4 入力＋ `function-proof-steps-accepted` 1 入力。件数だけでなく入力の鍵・候補・上限・操作数・終端・倍率を記録する。旧 48 照会を固定値にしない。独立の元資料で、全利用者関数・実装メソッドの本体、所有者、属性、継承の出どころ、照会なしも含む比較を行い、欠落・重複・所有者不明・値の差・Lean 未完がないことを示す |
| C16 と E0519 の位置 | 全表層と `budget-whole-inner` の承認済み符号・主位置・理由を一対一、未結合 0。E0519 の解析上限では既存段の `budgetExceeded` と `scopeRuns` の照合に加え、Rust の UTF-8 バイト範囲から交換上の位置を引き、Lean の `cover.key.surfacePreorder` と一致することを実報告で確認する。期待を候補の観測結果から作り直さない |
| 外部除外と差の説明 | 外部型・外部関数を理由とする旧除外が各 0。固定標準カタログによる P1 対象外とは分離し、対象外の具体の理由と件数を保存。旧と比較した版差、確認できた退行、K10/D10 で承認した例外を分け、負例を拒んだ結果も残す |

### 所要、資源、失敗

[K10.08 の実測](../k10/k10.08/results.md)は writer 753 秒、prepare 1,101 秒、三機の worker が 3,037・3,115・3,530 秒、重い直列群が 977 秒だった。並行群は 24 GiB で終了 143、64 GiB では最大約 31 GB だったが見張りの競合も生じた。小試行一件の RSS を並列数倍して全体と見積もらない。K10.08 は合成未完なので、35〜55 分の合成・検証の所要は [起動案の旧実測](../k10/k10.08/plan.md#外側の時間とメモリ)から仮置きする。

| 区切り | 外側の見込み |
|---|---|
| 候補から束の用意と三機の短い試行 | 温まった場合、writer と prepare が約 30〜40 分、配布・試行は数分から。冷えたビルドは別で、K10.08 の二機で約 47〜48 分 |
| 本番・重い直列群・転送・named-final | worker は三機の最大を取り、60〜80 分を仮置き。重い直列 15〜25 分、転送と集約は 3〜12 分、named-final は 8〜18 分 |
| 見張りの競合を確認した部分の走り直し | 5 並びでは再発しうる。K10.08 の 5 部分は 1,531 秒（約 25 分半）だったので、25〜30 分を通常の約 3 時間に別に見込む |
| 合成・検証・読み戻し・S10 | 合成・検証と manifest 35〜55 分、独立採取と再読は別。暖機済み全体を約 3 時間の目安（当面約 2.5〜4 時間）とし、旧起動案の既知小計 3 時間05分〜3 時間40分も併記して小試行後に更新。冷えた場合、前後差、レビューと了承は別 |

合成と置き場だけで旧約 60 GB を要したため、受信・部分、束、ビルド、旧資料を別に数えて空きを確認する。実効 `memory.max`、swap 上限、`memory.peak` と Lean の機械別の `-M`、本体終了、最大常駐量と原単位・計測器をログと `v10/formal-results.md` に残す。外側 scope で部分別の常駐量が未取得なら null のまま残し、0 と書かない。ログの終了・生存・最後の成功を追い、完了印だけを待たない。

失敗は採用しない。承認した同一候補・同一計画で見張りの競合を確認した場合に限り、失敗出力を退避し、当該部分を一回走らせ直す案を起動時に承認しておく。`collect --attempt ID=DIRECTORY --cause … --fix …` に初回と採用結果を結び、P1 の履歴は残す。再発、資源不足、別の失敗、判定不一致は原因と影響を報告する。候補や計画の関係状態を直した場合は、旧計画の成功を新しい最終結果へ貼り合わせない。終了非 0 の部分が一つでもあれば合成の成功と記録しない。

## 候補の実 CLI・同梱物・配布

候補用の最適化ビルドを `cargo build --release --locked -p benitoite` で別機に作り、実行ファイルの SHA-256 と feature・target・producer を記録する。以後はその実行ファイルのパスを明示し、PATH 上の旧版やテスト専用の CLI を使わない。期待は .02 の起動前の固定と独立レビューで確定した [入力と期待](#候補-cli-の入力と期待) を使う。.08 の候補出力から期待を作らない。同じ入力・観測が複数の義務を満たす場合は一度だけ実行し、表から参照する。入力やディレクトリ配置、コマンド、値と根拠、終了、stdout/stderr または JSON の欄・診断主位置を残す。

O124〜144 の主となる試験入力と期待は `crates/benitoite/tests/refinement_domains.rs` の同番号の表から取り出せる。CLI 用の入口がない検査専用例は、検査箇所を変えずに入口を添えるか、`test --check --report=json` で確認する。補助モジュールがある例は元の相対配置も写す。別の入力に差し替える場合は境界と期待が同じである根拠を記す。例えば O124 の符号付き最小値と域外は `-128s8` と `-(128s8)`、O125 は `0u8`・`255u8`・`256u8` と比較・ビット操作の例で区別する。Byte にない算術を成功としない。O167 の構文の対照は `testdata/syntax/refinement-syntax-det-l22-*`、O161 の理由の対照は `testdata/types/refinement-e0481-coefficient-representation.bnt` と `refinement-e0475-steps-exhausted.bnt` を用いる。

| 対象 | 入力・実入口と確認 |
|---|---|
| 版・互換（O120/O154） | `--version` と `--version=json` の 0.0.14・target・コミット/dirty と出どころ・形式の版を確認。旧版から直接移行する package、0.0.13、0.0.14、未来版の同じ最小 project を `check` または `package` の該当入口へ渡し、E0908 の版順/案内、現行の成功、E0907 の拒否、依存の意味ハッシュの更新を確認。診断 JSON の版と package の言語版は別 |
| 篩・旧受理（O070/O114/O124〜144） | [義務表](detail.md#義務の対応)の一行ずつに、下の O 番号別の表の入力を使う。整数全幅・Byte/Character、文字範囲・数値比較・全コレクション、record、値依存、算術と分岐、高階、IO、非空と添字、論理の正負を準備。成功例は `check --report=json`、値や Stop が契約の場合は `run` で値/終了も確認。拒否例は同じ入口で符号と位置を固定し、名前・枝順と制約の移し替えの対照は旧期待と比較 |
| 上限と報告（O115/O145〜153/O158/O161） | [R70 の設定と報告の対照](../r70/checks.md)、[設定の入力](../r70/r70.24/sources/settings-entry/)を再使用。check/run/test で未指定・正値・0・非整数・範囲外を比較。入口/依存が異なる proof-steps、CLI の有無、関数属性の有無、入口側の他の上限 4 種、依存の入口限定鍵と両側の allow-effects 不正を別行にする。通常と JSON、集約・test/doc、`run --preflight=json` で使用数/値/出どころ/版、宣言効果と契約詳細、σ の観測と固定を確認。H18 の未解決 `limits: null`、版 1 の `runPreflight`・`executed: false`・固定予算と出どころも下の O152/O153/O158 の行で確認。E0475、E0481、E0474 を別入力と対照にし、不正証明書は交換で別判定 |
| 入口とパス（O094/O101/O104/O155/O156/O162〜166） | 同じ main に不正または上限付きの隣接 `package.bnt` を置く。ファイル指定・省略 run・シェバン、`run .` と check/test/fmt の該当入口を比較。局所 import 成功、依存拒否、隣接警告なし、project だけで設定が有効、祖先設定を探索しない、root 上書き引数を認めないことを確認。実体が同じ root/cwd でも被覆は不成立。旧絶対 API と At、`~` と成功の絶対射影、σ による上限と実行時制御の違いを照合 |
| 否定と外部境界（O157/O167/O168、H14/H34） | [決定表](../decisions.md)の DET-L 31 行、DET-R 26 行を、拒否・明示 Error・通常警告・昇格・受理対照へ一行ずつ結ぶ。外部型・外部関数の borrow/own/State と偽造・未束縛・相対登録、W0405/W0406 の通常・昇格・JSON、E0519 を照合。E0930/31/32 は設定値・鍵・`dependency` の主位置と C16 の採否、E0933 の例準備・E0927 の案内・inventory は形式比較の外で実入口を確認。比較連鎖・区間略記や未対応の式を unknown の成功に数えない |
| Skill と文書例 | 候補の `skill list` と一覧にある文書の `skill show --format=json <論理名>`、空の一時プロジェクトでの `skill install --project --agent codex` を実行し、版の埋め込み、producer、文法/診断/標準署名/inspection、`bundle.rs` と実際のファイル一覧を照合。日本語版が同梱されないこと、解説の設定・依存の例が実際に適切な入口で動くことを確認。生成物の一致、英語正本と日本語の訳元、インストール説明は .04/.07 の結果を参照 |
| ソース配布 | [05-01](../../../design/05-platform/05-01-distribution.md) と [導入文書](../../../reference/install.md) の source-only の手順で、清浄な候補から `cargo install --locked --path crates/benitoite --root <一時の導入先>` を別機で試し、導入した CLI が同じ版・機能と Skill を示すことを確認。MIT/Apache のソース、対象の許諾、配布がソースだけであることを区別。タグ後に別依頼で作る tar.gz/zip は木とファイル件数、先頭ディレクトリ、同梱・非同梱、バイト数と SHA-256 を照合する。実行ファイルの公開や crates.io への登録はしない |

## 候補 CLI の入力と期待

この表を .02 の起動前の固定と独立レビューの原本とする。以下の `tests/` と `testdata/` は `crates/benitoite/` を起点とする。指定の Rust テストからソース、補助ファイル、引数と期待を取り出し、製品の版を参照する箇所は候補の `0.0.14` とする。一時ディレクトリの絶対パスは照合時に `<root>` などに置換する。ファイル操作はその一時ディレクトリ内、通信は既存のループバックの対照に限る。

表の `check` は特記がなければ `check --report=json` を指す。受理は終了 0・`status: "ok"`・`complete: true`、拒否は終了 2・`status: "checkError"` と指定の先頭診断を期待する。この報告は標準出力の JSON で、標準エラーは空である。値を観測する `run` は特記がなければ終了 0。警告、実行時停止、明示の `Result.Error` は別々に扱う。型は入力の型注釈やその型を要求する消費側で観測し、報告にない推論型の表示を求めない。効果は `main.effects.expanded` と `main.contracts`、上限は `limits` または `proofSteps` の当該欄で確かめる。純粋な成功例では `expanded: []`、上限指定なしで型検査に着手した例では `proofSteps.limit` の値 100,000・出どころ `default` を共通の対照とする。診断の主位置は既存の `.diag.json` または表で指定する字句から、.02 で候補の実行前に固定する。

### 主計画の候補 CLI 12 項目との対応

[主計画の表](../plan.md#設計書公開文書互換性への反映)と同じ順である。複数項目にまたがる入力は一回の実行を参照する。

| # | 主計画の項目 | この文書の行 |
|---|---|---|
| 1 | 整数各幅・Byte・Character・String の文字範囲・Float/Float32・Decimal | [型と契約](#型と契約) O124〜O129 |
| 2 | 長さ・大きさ・record | 同 O130〜O135 |
| 3 | 値依存・算術・分岐・関数・高階関数 | 同 O136〜O140 |
| 4 | 権限用途・非空・添字・案 I | 同 O141〜O144、[否定の制限](#否定の制限) |
| 5 | 三コマンドと関数上書き | [上限と報告](#上限と報告) O145・O146 |
| 6 | 設定の鍵・優先順・依存 | 同 O147〜O151 |
| 7 | 上限の報告・互換登録 | 同 O152〜O154・O158 |
| 8 | 単体と project・σ・依存の説明 | [入口と外部境界](#入口と外部境界) O082〜O115、O155・O156 |
| 9 | 追加決定の境界 | [上限と報告](#上限と報告) O161、[入口と外部境界](#入口と外部境界) O162〜O166 |
| 10 | DET-L の制限 | [否定の制限](#否定の制限) O167、[型と契約](#型と契約) O144 |
| 11 | DET-R の制限 | [否定の制限](#否定の制限) O168、[入口と外部境界](#入口と外部境界) O162〜O166 |
| 12 | 外部型・外部呼出し・診断 | [入口と外部境界](#入口と外部境界) O086〜O099、O117・O157 |

### 型と契約

入力の原本は `tests/refinement_domains.rs` の関数別の表である。下に挙げたラベルを含め各関数の行を固定する。V10.02 の監査で Rust にだけ加えた A1・A2 は候補 CLI で繰り返さない。それ以外の原本については、原本の `Expect::Accept` と `Expect::Reject` を上記の CLI の終了と診断に対応させる。main がない原本は、既存の検査の入口を用いるか、検査箇所を変えず Unit の main を添える。手数は原本に数値の期待がなければ上限内で終了することを確かめ、候補の観測値を固定期待にしない。

| 義務 | 入力の関数と、固定する判定の例 | 型・値・効果の追加の対照 |
|---|---|---|
| O070 | [固定票の O070](cli-expectations.md#o070)。F3・組込みの変性・data の推論・U1・範囲パラメータの受理と、名前・不変位置・範囲等の維持する拒否を対照する。 | O114・O140、DET-L11、O131・O142・O113、O141・O144・DET-L14 を共用し、data の受理は `data-contravariant-inference`。局所段階の差を 0.0.13 の観測と区別する。 |
| O124 | `o124_integer_widths_and_signs`。`integer8 positive literal` は受理。`integer8 negative is not positive` E0474、`integer8 literal is outside the width` E0447 は拒否。 | 各幅の最小・最大、域外、暗黙変換。境界は 01-04 の値域表。例は -128s8 と 128s8、暗黙変換は types/refinement-width-implicit-{accepted,rejected}.bnt。 |
| O125 | `o125_byte_value_range`。`byte upper endpoint`、`byte lower endpoint` は受理。`byte literal differs` E0474、`byte literal is outside the range` E0446 は拒否。 | 0u8 と 255u8 の型と比較・ビット操作。256u8 は拒否、Byte の算術は成功としない。 |
| O126 | `o126_character_value_range`。`character comparison holds` は受理。`character comparison fails` E0474 は拒否。 | 所属の成功と域外は同じ比較で 'b' と 'a' を交換。 |
| O127 | `o127_string_character_range`。`characters inside the range` は受理。`characters outside the range` E0474 は拒否。 | String.charactersIn の "abc" と "Abc"。任意の正規表現・前方一致は採用した組込み述語に含めない。 |
| O128 | `o128_float_and_float32`。`float literals satisfy their ranges` は受理。`false branch does not exclude NaN` E0474 は拒否。 | Float/Float32 の字面と特殊値の分類を分け、NaN を排除しない分岐を受理しない。一般算術を実数の線形関係として使わない。 |
| O129 | `o129_decimal_range_and_comparison`。`decimal scales normalize` は受理。`decimal equality differs` E0474 は拒否。 | 同じ十進値の別 scale と異なる値を区別。03-06 の Decimal の丸めと正常結果に従い、丸め前の等式は保証しない。 |
| O130 | `o130_string_lengths`。`byte length and character count differ` は受理。`two byte character is not three bytes` E0474 は拒否。 | 同じ二バイトの文字に対して文字数 1 とバイト長 2。3 バイトを要求する対照は拒否。 |
| O131 | `o131_list_length`。`same length flows`、`list expression has the exact length` は受理。`different lengths do not flow` E0474 は拒否。 | list_map_filter_precise_results、list_head_tail_append_precise_results と reverse。filter の長さ上限と同長を分ける。 |
| O132 | `o132_bytes_length`。`same bytes length flows` は受理。`different bytes lengths do not flow` E0474 は拒否。 | 同じ長さの Bytes の受渡しと、異なる長さの拒否。 |
| O133 | `o133_map_size_and_variance`。`map size flows`、`map value position is covariant` は受理。`map key position is invariant` E0401、`refined map key cannot widen` E0401 は拒否。 | 値の共変は受理、鍵を広げる例は拒否。 |
| O134 | `o134_set_size_and_invariance`。`set size flows` は受理。`set element position is invariant` E0401 は拒否。 | 大きさの所属の成功と要素の不変位置の拒否。 |
| O135 | `o135_record_fields_and_whole_condition`。`field and whole refinement hold` は受理。`field refinement fails` E0474、`whole record refinement fails` E0474 は拒否。 | Codec の decode は 03-08 の署名に従い、両条件を満たす JSON と、欄だけ・全体だけを破る JSON を対照とする。後者は明示 Error。 |
| O136 | `o136_dependent_endpoints_and_linear_relations`。`dependent argument endpoint flows`、`dependent result endpoint flows` は受理。`dependent argument endpoint fails` E0474、`dependent result endpoint is too strong` E0474 は拒否。 | 実引数から決まる結果を狭い消費側に渡す。引数と結果の負例を別にする。 |
| O137 | `o137_arithmetic_contracts`。`addition and negation carry their relations`、`a width overflow keeps the normal result contract` は受理。`subtraction does not prove the addition relation` E0474 は拒否。 | 幅があふれる式も静的には受理し得る。評価する対照は正常値を返さず Stop。出力と終了は対応する幅の golden の実行期待を使う。 |
| O138 | `o138_branch_and_short_circuit_facts`。`true branch carries the comparison`、`short circuit right operand sees the left fact` は受理。`false branch does not prove positivity` E0474 は拒否。 | if・短絡に加え guard・match の対照。unknown だけで腕を除かない。構造の検査は残る。 |
| O139 | `o139_named_function_and_lambda_contracts`。`annotated lambda keeps its contract` は受理。`lambda result must satisfy the expected result` E0474 は拒否。 | 名前付き関数の対照は O136。注釈ラムダの引数・結果はそれぞれ型を要求する消費側で検査。 |
| O140 | `o140_higher_order_contracts`。`callback result is covariant`、`callback argument is contravariant` は受理。`callback result cannot drop the refinement` E0474、`callback argument cannot be narrowed` E0474 は拒否。 | 引数の反変、結果の共変、List 内の関数、名前・個数・Fail/潜在効果・try/mapError は O113/O114 と共用。 |
| O141 | `o141_permission_uses_and_target_membership`。`the caller's range variable covers itself` は受理。`top does not cover the caller's range variable` E0519 は拒否。 | 補助の外部ファイルも原本どおり置く。IO の拡大前の添字は O096/O113、許可名との区別は O115 と共用。 |
| O142 | `o142_nonempty_list_is_usable`。`fromList success feeds head and tail`、`append result feeds head` は受理。`tail can be empty` E0474、`append does not make its input nonempty` E0474 は拒否。 | `NonEmptyList.head` の結果は T。空になりうる tail を非空とする主張は拒否。旧 `List.head` の Option を変更しない。run の代わりに r70.24/sources/nonempty-list-test.bnt の既存の assert を test で実行する対照を置く。 |
| O143 | `o143_same_length_index_is_usable`。`same length refinements flow`、`checked index projection is safe` は受理。`different length refinements do not flow` E0474 は拒否。 | 同じ長さの別リストに保持添字を使う。range_get_matches_the_retained_list_index の値の対照も使う。 |
| O144 | `o144_logic_measure_and_target_membership`。`linear logic and builtin measures`、`target membership is kept` は受理。`nested measures are excluded` E0470、`a broader target does not narrow` E0401 は拒否。 | 線形論理・測度・所属を通し、利用者測度、入れ子、一般 UF・SMT・量化は O167 で分ける。 |

### 上限と報告

設定の比較では一時プロジェクトの `package.bnt` の各鍵を `limits` と `end limits` の間に一行ずつ書く。入口と依存の配置は [R70 の対照](../r70/checks.md#設定と表示の反例の固定)と [settings-entry](../r70/r70.24/sources/settings-entry/) を用いる。案内・出どころの期待は [06-01](../../../design/06-tooling/06-01-cli.md) と H18 を正とする。

| 義務 | 入力・入口 | 期待する値・診断・終了 |
|---|---|---|
| O145 | `r70.24/sources/checked-lists-test.bnt` のテストと、同じ検査を呼ぶ Unit の main を置き、`check`・`run --preflight=json`・`test --check --report=json` に未指定、`--proof-steps=25000`、0、非整数、最大値の次をそれぞれ渡す | 正の値は受理し指定値を `commandLine`、未指定は 100,000 を `default`。不正な引数は使用法の終了 2 で、型検査・実行を始めない。run の実行前一行は stderr、非実行 test の報告は stdout。元のテストの assert は実行する `test` でも通す |
| O146 | `tests/cli_process/limit_reports.rs::proof_steps_report_function_limits_and_leaf_outcomes` の SHIFT と `@proofSteps(200000)` を付けた SHIFT。未指定、入口 17,000、CLI 50,000 の対照 | 付けたときだけ `shift` の出どころが `function`、値 200,000。属性なしの本体とそれ以外の本体は入口・CLI・既定の順に従う。SHIFT の純粋な型契約は変えず、受理と診断なしを確認 |
| O147 | settings-entry を `check`。入口 17,000、独自設定のある依存とない依存を同じ入力で用いる | 両方の `package.bnt` の proof-steps を許す。入口 `entryPackage`、明示した依存 `dependencyPackage`、未設定の依存は O151 の期待 |
| O148 | `limits_headers_are_rejected_outside_their_config_block` の入口／依存を使い、4 鍵 `max-call-stack "2MiB"`、`wasm-memory "4MiB"`、`wasm-fuel "7"`、`wasm-transfer "3MiB"` を一つずつ移す | 入口なら受理し `entryPackage`。依存なら終了 2・E0931、依存設定の該当鍵が主位置。範囲外の値は入口でも E0930、引用符を含む値が主位置 |
| O149 | 同じ対照で `allow-effects ""` を入口と依存の各 `limits` に入れる。別に O115 の宣言付き入力へ CLI の許可名を指定 | いずれの設定でも E0901・終了 2、鍵全体が主位置。CLI は名前 ID の集合で照合し、範囲を許可名に混ぜない |
| O150 | R70 の設定の反例の入口 40,000、CLI 50,000、関数属性 70,000 を一つずつ外し、最後にすべて外す | 入口の同じ関数の実効値は `function` 70,000 → `commandLine` 50,000 → `entryPackage` 40,000 → `default` 100,000。他の属性なし関数には属性を伝播しない |
| O151 | 同じ入口で依存 A に 60,000、依存 B に鍵なし。CLI 50,000 の有無を交差。入口は 40,000 のまま。別行で O148 の 4 鍵を依存に指定 | 依存の設定あり＋CLI あり／なしはどちらも 60,000・`dependencyPackage`。設定なし＋CLI ありは 50,000・`commandLine`、なしは 100,000・`default`。入口の 40,000 を伝播させない。入口限定鍵は E0931 |
| O152 | `proof_steps_report_function_limits_and_leaf_outcomes` の plain、annotated、steps、representation と E0474 の二例。O145 の実行前確認、test/doc 報告にも対応させる | `counting: "proof-steps-v1"`、使用数・上限・出どころを保つ。plain は証明済み 1、steps の例は steps 超過 2、representation の例は表現外 2。版 1 の通常 test は Target だけ、版 2 の doc は当該欄を省く。人向けには内部証明書番号を出さない |
| O153 | `limits_report_command_line_values_and_defaults`、O148 の入口設定、存在しない入口、設定を解決した後で型エラーになる入口。`check`・実行前確認・test で対照 | 既定は 1GiB、64MiB、10,000,000,000、256MiB。解決後は `value`・`source` と、サイズは `bytes`、fuel はバイト欄なし。非実行 check に WASM の CLI 指定を渡さず、実行側で CLI を対照。解決前は版 1 の `limits: null` で補完なし、解決後は拒否でも選択値を保持。実行前 stderr 一行は `kind: "runPreflight"`・`schemaVersion: 1`・`executed: false` で、先に出て応答待ちせず実行する |
| O154 | .03 の登録差と、O145 の未指定・明示 100,000 を対照 | 今回決めた 100,000 を下げていない。出どころは既定と明示で別。旧公開版に同じ CLI 欄があったとはみなさず、引き下げの BREAKING_CHANGES を足さない |
| O158 | `unrelated_disequalities_fit_default_proof_steps` および `fixed_budgets_do_not_accept_when_evidence_is_missing`。後者を 1 と 400,000 で比較 | 無関係な 10 選言を持つ証明は既定で受理し、使用は 0 より大きく上限内。固定予算の範囲解析・定数・網羅性・型の深さ等の拒否は proof-steps を増やしても変わらない。例は E0519 の `data.scope.reason: "budgetExceeded"`。U08 が禁じる証明器独自の unknown、固定予算、不正証明書の拒否を別々に扱う |
| O161 | `testdata/types/refinement-e0481-coefficient-representation.bnt` と `refinement-e0475-steps-exhausted.bnt` を `check`。両報告の条件詳細が必要なら `BENITOITE_DEV_PROOF_ATTEMPTS=1` の対照を別行に置く | 終了 2。前者は steps が残る問い合わせで E0481 と表現外の集計、後者は E0475 と steps 超過の集計。診断の主位置は各 `.diag.json`、E0474 の未証明とも区別 |

### 入口と外部境界

「入口の対照」は `tests/cli_process.rs::cli_keeps_file_and_directory_entry_forms` と `implicit_run_and_shebang_remain_single_file`、「起点差の対照」は `tests/cli_process/scoped_diagnostics.rs::path_base_warning_remains_when_run_observes_the_same_base` を指す。これらに含まれるファイル配置、cwd、引数、元の期待を保持する。主計画の範囲にある文書・形式化・所要の義務は表に残し、実 CLI の一例からその義務全体を閉じない。

| 義務 | 入力・入口 | 期待する観測、または CLI 以外の証拠 |
|---|---|---|
| O082 | 入口の対照で `scripts/input.txt` は `entry`、実行 cwd の `input.txt` は `work`。別 cwd から `run --preflight=json ../scripts`。起点差の対照も使う | 終了 0、出力は `work\n`。固定 root は scripts、cwd は実行場所。At の無指定パターンは root から、相対対象は cwd から。cwd を替えると O110 の結果になり、旧 File の相対読取りが entry に変わらない |
| O083 | O082 と同じソースを `check` と実行前確認付き `run` に渡し、cwd を替える | check は実行なしで観測した起点、run は選択済みの起点と実行結果を示す。先に一行出して応答なしで実行する。静的な同一性・情報フローや実際の入出力先の隔離を保証しない（O156） |
| O084 | O167 の篩、O165 の起点差、O088 の外部実行を別の入力とする | 差の原因を混ぜない。TODO-250 の今回の例外と主定理・交換のレビュー記録は .09 の証拠。CLI の三入力から例外の恒久化を導かない |
| O085 | `implicit_run_and_shebang_remain_single_file` と O103。起点の観測とプロセスの `PATH` を区別 | `cwd` は実行 cwd、root は入口、`Process.scriptDirectory()` は各スクリプトの親。PATH の探索先を型のパス変数や起点にしない |
| O086 | O087/O088 の正例に加え、.09 の通常・名前付き・独立交換の外部表を読む | 正例が外部を理由に準備拒否されない。外部型・外部関数の旧除外各 0 は .09 の元定義・別本体・手書き交換で確認し、CLI の成功だけから推定しない |
| O087 | `tests/desugar_export/external-deep.bnt` と同梱部品、および O088 の resource を検査。main がなければ Unit の入口で包む | 外部型を含む入れ子の契約を通す。未知・重複・不正型引数の拒否、別名同 ID・別宣言別 ID、opaque や Top にしないことは独立交換の同じ入力・負例で確かめる |
| O088 | `testdata/external/resource/main.bnt` を部品・Lib とともに `check`、`run`。負例は `testdata/external/resource-effect` の入力と診断 | resource は受理、宣言効果は State と Console.Write（State を IO に置き換えない）、実行の全出力は `resource.stdout` と同じ。負例は同名の `.diag.json` の拒否。borrow/own の型位置・外部応答の仮定は .09 の交換、Model 等は定義・定理の記録 |
| O089 | CLI の入力なし | 相乗り所要を能動時間と待ちに分け、実行結果の代わりに時間表と実績台帳を使う |
| O090 | CLI の入力なし | return と共有範囲の見込みを再加算しない。時間表を根拠とし、return の実観測は O091 |
| O091 | O136/O137 の `return` を持つ入力に加え、`testdata/external/refinement-ok/main.bnt` を対応部品とともに `run`。外部側が条件を破る `refinement-outer-failure` と `refinement-field-failure` を対照 | 成功は `refinement-ok.stdout`、失敗はそれぞれの実行段の診断と終了をゴールデンの指定から固定。早期 return 後の番兵、別本体、returned 所属と正常 Bottom の区別は .09 の独立期待で照合 |
| O092 | `tests/scoped_calls/at.rs::at_secrets_unbound_and_bound` を実 CLI 用に取り出し、`run --preflight=json` に未指定、`--secrets=`、非空の明示一覧、空と非空の混在を渡す。単独 `{secrets}` と接尾辞も対照 | 成功時の報告は出どころと件数を示し個々の値を表示しない。混在は使用法の終了 2。接尾辞や単一対象の自動選択を認めず、未束縛は必要に応じ明示 Error または R0302。静的な所属で許可名を足さない |
| O093 | `Scope.checkPathInAt` を動的文字列で実行する O097 の入力を用い、[R30 のパターンと対象の対照](../r30/units.md)の正負を一要素ずつ替える | `.` と先頭 `./`、root 自身は受理できる形。途中の `.`、`..`、空要素、末尾の余分な `/`、一般 glob は拒否または明示 Error。パターンと対象どちらの失敗かを区別し、旧 File の読取りは O082 のとおり |
| O094 | O097 の At と `tests/scoped_calls.rs::legacy_relative_dynamic_input_is_invalid_target`。HOME を一時の別ディレクトリに置き `~/x` の解決済み絶対値と元入力を比べる | At の成功射影は固定 HOME に基づく絶対形。対象の文字列をそのまま返さない。旧 File/Scope の絶対対照と旧 Scope の相対形の扱いは O166 の期待、旧 File の相対読取りは O082 |
| O095 | 入口で読む依存モジュールの File.Read 範囲を root 相対で宣言し、R70 の設定の対照と `tests/package_command.rs::add_and_update_record_hashes_effect_deltas_and_unchanged_state` を利用。入口の `check` と `package add`、`package update` | 依存の宣言であっても root は入口のプロジェクト。依存の配置に置き換えない。check の契約は範囲を保ち、設定の `effects "File.Read"` と許可は名前のみ。設定とハッシュの差は package の原本の期待 |
| O096 | `tests/scoped_calls/file_io.rs`・`http_io.rs` の保持値の六操作と送信の対照に At の生成元と `Process.pathBases()` を置く。ファイルと HTTP のテスト先は既存の一時ファイル・ループバック。起点あり／なしと偽造は O168 | 保持した同じ絶対対象で読取り・書込み・追記の結果と HTTP の応答が原本どおり。check は拡大前の添字、run は固定した起点を観測。必要な起点無しは R0302 で preflight・実動作なし、任意の値で代用しない |
| O097 | `testdata/warnings/w0406-bad-pattern.bnt`、`w0406-bad-target.bnt` と `tests/scoped_calls/at.rs` の射影・未束縛の例。At の失敗を match、旧 API と対照 | At の失敗は `ScopeError.At`。元入力、解決できた値、失敗種別・起点、複数原子の場合の列を型付きで読める。表示は 03-06 の制限どおり。旧 API は旧構成子を返す |
| O098 | 起点差の対照、`w0406-not-shown.bnt`、`w0406-bad-pattern.bnt`。通常と `--deny-warnings` を対照 | 該当する既知の単一組は W0406、通常は受理、昇格時は終了 2。Top/secrets/未知を機械的に W0406 にしない。起点を実行時に等しいと観測しても警告を消さず、E0462 へ変えない |
| O099 | `tests/cli_process.rs::mapped_host_warning_is_reported_once_and_denied_only_on_request` と `testdata/warnings/w0405-*.bnt` を対応する診断で照合 | W0405 が元指定の主位置に一件。通常は終了 0・warning、昇格は終了 2・error。stdout の単一 JSON と stderr の診断 JSON Lines で同符号・位置。部分的な包含や抑制対象を足さず、宣言を Bottom にしない |
| O100 | `testdata/packages/header-overlap` の二重宣言、宣言を片側ずつ除く対照、それぞれの `check .` と `check main.bnt` | project の先頭宣言を許す。二重は終了 2・E0911、入口と設定の二つの位置。単体での `dependency` は E0932、重複とは別 |
| O101 | `tests/test_command.rs::doc_inherits_explicit_entry_headers_without_recursing_into_imported_docs` と `doc_inherits_only_settings_observed_by_the_project`。共有 `tests/doc_examples/mod.rs` を読む三種の文書例から、依存例だけ project 指定 | 前者の `test --doc` は終了 0・成功 1、依存の関数は 7 を返すが依存側の失敗する文書例は走らない。後者の `test --doc --check --report=json` は終了 2・二例の E0933、準備エラーを期待どおりの静的エラーに数えない |
| O102 | O085/O110 の出どころ字面と .04 の 19 文書・131 箇所以上の棚卸し | 06-09 の見出し・リンク・生成器・コメントを照合し、GC の根の語を置換していない。見出し検査と棚卸しは CLI 出力の代わりにしない |
| O103 | `tests/test_command.rs::prepared_sources_are_reused_and_the_next_file_is_prepared_after_execution` の `Process.scriptDirectory()` の assert だけを、入口と別の親を持つ二ファイルに写し `test` と `test --check --report=json` | 各テストで scriptDirectory は各ファイルの親、報告の root は共通の指定元。型は String、実行せずに値を読んだふりをしない |
| O104 | 入口の対照の `benitoite ../scripts/main.bnt`・`run ../scripts/main.bnt`・実行可能にしたシェバンの三つと、同じファイルの project 指定 | 三つとも単体で終了 0・`work\n`、隣の不正設定の警告なし。project は不正設定なら E0930。設定・依存の案内は project、上限だけは CLI の対照 |
| O105 | CLI の入力なし | 英語／訳・inspection・診断生成・互換の配分は .04 と所要表で照合し、O101/O155 の実行を重ねない |
| O106 | O100 の二重の `dependency` と、`language` だけを二重にする二組。設定側依存にだけ別の識別できる入力を置く | 重複は E0911。dependency の重複では入口の依存だけを辿り、language だけの重複では設定の依存も辿る。二つを合併しない。診断と loaded sources の順を原本に合わせる |
| O107 | O162 のファイルと directory を check/run/test/doc に共用し、.02 の棚卸しで `EntrySpec` 直接・経由の読者を記録 | CLI の `entryForm`・`rootSource`・依存到達が入口の形と一致。公開 API、棚卸し器、外部等の読者は棚卸しの証拠であり、この CLI 一例の結果に含めない |
| O108 | `tests/test_command.rs::directory_walk_skips_settings_and_nested_package_roots` と `tests/fmt_command.rs::directory_walk_formats_package_settings`。main を持たない同じ配置で `run .`・`check .` | main を要する二コマンドは終了 2、test/fmt は main の不在だけでは拒否しない。下位 package を test の通常収集に混ぜず、不正な根設定を無視しない |
| O109 | `tests/package_command.rs::add_update_project_targets_preserve_limits_and_reject_other_files` と `move_preserves_check_results_and_rolls_back_when_entry_is_read_only` | directory・main・package.bnt は終了 0、該当の編集だけ。main なしの設定を仮入口にできる。他の単体は E0927、案内と未編集を確認。move 前後と巻戻しは原本の期待 |
| O110 | 起点差の対照の `run --diagnostics=json .`、別 cwd の `run --diagnostics=json ..`、パターンだけを `{cwd}/data/**` に変更した対照 | 前二つは終了 0、W0406 が一件。同じ起点なら真の絶対射影、別なら `outside\n`。最後は警告なし・別 cwd の絶対射影。案内はパターンの起点を示し、root 上書きを勧めない |
| O111 | O104/O101 の組合せ | 採択済みの Q09c/Q10(A)/Q21 の対応をレビューし、旧「回答待ち」を保留理由にしない。CLI 観測は重ねない |
| O112 | O101/O162 と .02 の設定 52・限定 CLI 9・メモリ入力 2・`check_path` 1 の再棚卸し | 元の指定、読んだ設定、依存到達、上限と出どころの一致を記録。実行済みの数と、読み取りだけの数を分ける |
| O113 | `tests/scoped_calls.rs` と `tests/scoped_calls/at_instantiation.rs`・`at_instantiation_vm.rs`、`testdata/types/refinement-o069-*` の対照から Type/範囲の同じ契約を引数・戻り・節・入れ子・パイプ・補間・List・間接・穴に置く | 承認済みの位置は宣言範囲を保ったまま受理し、未知の注釈・誤拡大は原本の先頭診断で拒否。拡大前の IO 添字と Top への拡大後の型を混同しない |
| O114 | `testdata/types/refinement-o069-{accepted,names,map-key,fail-type,dependent}.bnt`、`tests/refinement_domains.rs::o140_higher_order_contracts`、[R60 の F3 の対照](../r60/r60.05/results.md) | 受理拡大と名前・不変・E・Fail の拒否を別に照合し、`.diag.json` の符号と主位置を固定。名前の位置・制約・枝順を等価に変えた入力も同じ契約と理由を示す。`try/mapError` は期待型が決まる場合だけ通す |
| O115 | `tests/cli_process.rs::scoped_contracts_reach_reports_and_name_limits` と O082/O152/O153。JSON、通常表示、集約、test/doc、許可する名前の有無を対照 | 宣言効果と詳細の範囲、選択した上限・steps・σ の出どころを別項目として照合。check は観測、run は固定。名前が許可されなければ実行しない。型の部分型適合で許可名が増えない |
| O117 | `testdata/types/{range-undetermined,scope-effect-at-help}.bnt` と [R60 の人向けと機械向けの期待](../r60/signatures.md)。`check` と通常の `check` の両出力 | 終了 2・E0519、元の字句の主位置と引用付きの文。人向けに surface preorder 等や内部名の先頭の点を出さず、JSON の `data.scope` と元の理由を保つ。解析上限の位置は .09 の別入力 |
| O120 | 最小 project の `language "0.0.13"`、`"0.0.14"`、`"99.0.0"`、さらに 0.0.13 より古い版。候補の `--version=json` と Skill の三章も照合 | 順に E0908/終了 2、成功、E0907/終了 2。古い版の変更案内は版順に並べる。E0908 に `ScopeError.At` の腕を足す案内があり、旧 API の動作変更を案内していないことを確認する。`NonEmptyList` の表示の差は旧ソースの移行と分ける。U05 の交換・報告・ハッシュ・inventory と言語版を別欄にする |
| O155 | 英語 reference §21 と訳の依存を使う例、O101/O162 の project と単体 | `run .` は設定・依存を読み既存例の出力、`run main.bnt` に移すと設定を読まず、単体の dependency は E0932。文書例の期待と実 CLI を一致させる |
| O156 | O082/O083/O115 の報告と 00-01・AGENTS・07-01 の照合 | 宣言範囲の静的上限は σ に依存する。情報フロー制御・実行時の隔離がない旨を残す。CLI が成功したことを隔離の証拠にしない |
| O157 | O086〜O088 の候補と .09 の外部除外 | R50 の二除外 0 を参考に候補で取り直し、07-04 と 01-12 の現在の対応を確認する。外部を比較対象から落とした成功は不可 |
| O162 | 入口の対照。隣に `wasm-fuel "0"`、同じ親に Local、別対照で先頭に dependency を置く | ファイルは Local に到達し終了 0・警告なし、directory は E0930。dependency を持つ対照は単体で終了 2・E0932（`dependency` が主位置）、project では依存へ到達。fmt の対照は `--check` で変更を求める場合と準備エラーを分ける |
| O163 | O104 の同じ main に R70 の上限付き設定。ファイル、directory、CLI の 3 通り | 設定付き project は proof 4,321、stack 2MiB、memory 4MiB、fuel 7、transfer 3MiB を `entryPackage`。単体は設定値なし。CLI を選んだ欄は `commandLine`、WASM の CLI 対照は実行時だけ |
| O164 | 入口の対照で祖先だけに `language "99.0.0"` または不正な fuel、入口に設定を置かない。別対照で `--root` と `--project-root` | 祖先の設定を読まず、入口 root と元の形を保つ。二引数とも使用法の終了 2、設定由来の診断ではない |
| O165 | `src/typeck/scoped_calls_tests.rs::different_bases_are_not_identified_even_when_equal` が組み立てる入力に Unit の main を足し、同じ root/cwd の一時プロジェクトへ置く。引数の潜在効果は File.Read の `{root}/data/a`、呼出し側は `{cwd}/data/**`。後者を `{root}/data/**` に替えた対照 | 異なる起点では静的被覆が成立せず終了 2・E0519、同じ起点の対照は受理。主位置は `action()` の呼出しに対応させる。実体の一致を証拠に使わない |
| O166 | `tests/scoped_calls.rs::legacy_api_never_returns_at` と `legacy_relative_dynamic_input_is_invalid_target`、O097 の At | 旧絶対形の成功、静的相対 pattern E0459・target E0460、動的相対形は旧明示 Error。旧 API の純粋効果を保つ。At は同じ相対対象を必要な起点とともに渡す例で成功する |

### 否定の制限

O167 と O168 は以下の全行を .02 の固定票へ展開する。O 番号への参照は、その行の入力と入口の再使用を意味する。例が当該境界で拒否されたことを確かめ、先に別の誤りが起きただけの結果を採らない。既存の入力にない対照の符号・位置は、ここでは未固定とし、対応する仕様・承認・既存の診断の定義を根拠に、起動前に独立レビューを受ける。

| 義務内の行 | 入力と期待 |
|---|---|
| O167 / DET-L01 | O144 と `o167_inference_restrictions_and_their_contrasts` の線形式は受理、述語の除算は E0469 |
| DET-L02 | 同表の Reference のセル・関数値は E0469、整数の観測・data 判定は受理。IO/資源を観測する述語を別の負例にする |
| DET-L03 | O124 の異幅と同幅の対照。暗黙変換は拒否 |
| DET-L04 | O128 の Float と Float32、NaN を排除しない枝は E0474 |
| DET-L05 | O129 の Decimal。丸め前の等式を必要とする負例と正常値の対照 |
| DET-L06 | `testdata/names/refinement-det-l06-later-parameter.bnt` と同表の前の引数・結果の受理。後ろの引数は E0342 |
| DET-L07 | 同表の利用者関数は測度として E0469、組込み測度は受理 |
| DET-L08 | O091 の再帰関数の契約を検査し、止まる有限入力で結果を見る。停止性や合計呼出し回数を CLI の成功理由としない |
| DET-L09 | 同表の証明不能 E0474 と証明可能な受理。証明不能の入力は run でも実行の標識を出さない |
| DET-L10 | 同表の異なる篩の合流は狭い消費側で E0474、同じ篩の合流は受理 |
| DET-L11 | O133/O140/O114 の共変と、承認していない型引数の拡大の対照 |
| DET-L12 | `testdata/types/refinement-o069-*` の Reference・Map 鍵・Set・Fail 等、同じ型の対照と別。不変位置は拒否 |
| DET-L13 | 同表の引数名不一致は E0454。同名は受理し、個数が違う対照は拒否 |
| DET-L14 | `testdata/syntax/refinement-syntax-det-l14-*` と種類を指定した範囲。動的集合を型に直接埋める例は不受理 |
| DET-L15 | O144/O165。長さ・連結だけを根拠に正規パス・URL・CIDR の範囲を狭めない |
| DET-L16 | 同表の E0475 と同じ上限で証明できる対照。unknown を反例・成功・Top への置換にしない |
| DET-L17 | O152/O161。使用数と二種類の理由を分ける |
| DET-L18 | 同表の利用者述語パラメータは E0469、閉じた組込み測度は受理。量化を含む対照は文法または型内の境界で拒否 |
| DET-L19 | O142 の別名と `testdata/types/refinement-alias-*`。基底と正規化した条件の同一性を使い、一般の論理同値を別名等号にしない |
| DET-L20 | O142 の篩付き別名を読出しクラスで使う対照と、03-06 が委譲しないクラスの負例。全クラス継承としない |
| DET-L21 | `tests/refinement_domains.rs::range_integer_boundaries_and_error_show_are_preserved` の有効・既知不良を実行。不良は旧 Result.Error |
| DET-L22 | `testdata/syntax/refinement-syntax-det-l22-{comparison-chain,interval-shorthand}-rejected.bnt` の診断と、同表の and に分けた受理 |
| DET-L23 | O114 の `try/mapError`、パイプで決まる形と、注釈を外し対象が確定しない形。未確定の既定を作らない |
| DET-L24 | O138 の枝の対照に未知名または不整合な効果を一つ入れ、静的に不可能な腕でも拒否 |
| DET-L25 | 証明済みと動的な `check` の実行結果を `refinement_check_runs`・`refinement_check_value_evaluated_once` で照合。検査消去の箇所は .09 の脱糖を根拠とする |
| DET-L26 | `tests/property_library.rs::bounded_generators_meet_their_refinements` と `refine_shrinker_skips_failing_candidates` の実行対照。生成・縮小後の篩を保ち、生成不能を 0 件成功にしない |
| DET-L27 | `testdata/types/refinement-o069-{dependent,result}.bnt` と局所名を結果へ漏らす負例。公開型に未束縛の局所依存名を残さない |
| DET-L28 | .02 の O081 の実在する構成で除外されたモジュールの関数・測度を指定した例。除外構成がなければその前提の未確認を記録し成功扱いしない |
| DET-L29 | O166 の旧 API と `range_integer_boundaries_and_error_show_are_preserved`。旧引数の動的対照を維持 |
| DET-L30 | O099、通常は W0405 のまま、昇格時だけ不合格 |
| DET-L31 | O144 と同表の入れ子 E0470、不変欄の連鎖は受理 |
| O168 / DET-R01 | O164 の祖先だけの設定。入口を root に選び祖先を読まない |
| DET-R02 | O093 の pattern `a/../b`、明示 Error または静的な同規則の拒否。正規化して成功しない |
| DET-R03 | pattern `a/./b`・`a//b`・`a/` と `.`・`./a` の対照 |
| DET-R04 | `a/**/b` と `a/*` は拒否、末尾の `a/**` は通す |
| DET-R05 | `~user/x` は拒否、固定 HOME の `~/x` は O094 の対照 |
| DET-R06 | 任意の変数や `{base}/a` を起点として展開しない。指定済みの `{cwd}` は O110 |
| DET-R07 | R30 の NUL・逆斜線を含む文字列と、Unix の非 UTF-8 の CLI 引数。後者は `tests/cli_process.rs::invalid_utf8_argument_stops_before_main` のバイト列を使い実行へ進まない。ソース文字列と同一の扱いとはしない |
| DET-R08 | O165 の異なる起点と同じ起点。観測値の一致で静的被覆は変わらない |
| DET-R09 | R30 の `split_cover_is_not_inferred` が組み立てる入力。Http.Connect の潜在効果 0..9 を 0..4 と 5..9 の二原子で覆う宣言は E0519、後の一原子を 0..9 とする対照は受理。通信は行わない |
| DET-R10 | O092、`{secrets}` 単独と接尾辞、単一対象へ自動選択しないこと |
| DET-R11 | O096 と O097、必要な起点がなければ R0302 または動的な明示 Error。cwd/temp に置き換えない |
| DET-R12 | [R30 の偽造の対照](../r30/units.md)の PathBases を record/JSON/外部型から作る三例と `Process.pathBases()`。三例は拒否 |
| DET-R13 | O166 の旧絶対 API と At。相対形の拒否・明示 Error を分ける |
| DET-R14 | O092/O165。実行時に求めた一覧を型・効果の範囲として直接指定する負例と承認済みの起点指定 |
| DET-R15 | O087/O088 の外部型を内部構成・パターン・JSON で偽造する負例。正規の外部応答は受理し、交換の拒否は .09 |
| DET-R16 | O099 の W0405、通常 0・昇格 2 |
| DET-R17 | O082/O110 の cwd を変えた対照。同じ文字列でも対象解決の cwd を替える |
| DET-R18 | O164 の上書き引数の使用法拒否 |
| DET-R19 | O092 の空と非空の混在、終了 2 |
| DET-R20 | O094/O097 の成功射影は解決済み絶対形 |
| DET-R21 | `--work`・`--tmp`・`--secrets` で裸の相対形と自己参照を各々拒否。絶対形と解決できる `~` を対照とし、違反時はソース検査前に終了 2 |
| DET-R22 | O097 の At の構成子と旧 API の対照 |
| DET-R23 | O093 の対象に `a/../b`・`a/./b`・`a//b`・`a/`。明示 Error を返し、正規化して成功しない |
| DET-R24 | O162 の単体設定不読取・dependency の E0932 |
| DET-R25 | O104/O162 の単体で警告なし、元の入口で root 固定 |
| DET-R26 | O100/O106 の先頭宣言と重複の E0911 |

## 勧告の再照合

`Cargo.toml` と `fuzz/Cargo.toml` を共通の `deny.toml`、`--locked`、候補の二 lock で別々に照合する。手元の `cargo-deny` の実版、DB の取得日時・識別子、対象の構成、lock の前後の SHA-256、各原終了と表示単位の終了を保存する。実行器の一時出力から、二 lock 別・水準別の生の標準出力／標準エラー、終了と要約を改造内 `advisories/v10/change/`・`advisories/v10/release/` に回収する。四ツールの一次資料の参照と照合結果も `advisories/v10/` に保存し、`security-advisories.md` から相対リンクで引く。端末の絶対パスは規約に従い置換し、指紋が置換前の実入力の値ならそう記す。D10 のルートの結果は fuzz で同じ結果が出た証拠ではない。

Rust と Cargo は `rust-toolchain.toml` と候補の `rustc -Vv`・`cargo -V`、Lean は `formal/lean-toolchain` と Lean 担当の引き渡し・`lean --version`、elan は同引き渡しと `elan --version` を対応させる。候補の各機で実版を記録し、security-advisories の四ツール別の公式勧告・リリース・個別の修正を照合する。cargo-deny や Lean ビルドの成功では代えない。

二 lock と四ツールをそれぞれ照合済み・検出あり・取得不能/未確認に分ける。勧告は ID、版範囲、修正版、依存経路、機能/API、根拠、判断と日付を [勧告記録](../security-advisories.md)へ追記し、候補の結果から参照する。既知 12 件と新規・未確認を報告して次の改造へ渡す方針は変えない。入力・実行器の誤りは勧告検出や取得不能と混同しない。

## 保管への移動後の確認

.10 で受け入れた版の木と、.05 の移動・参照修正後の木を比較する。許す差分は移動、参照・証拠の指紋の更新とその確認記録に限る。比較用の入力、Rust・Lean、固定した比較台本、交換・除外の定義、道具と構成を、パスの対応を付けてファイルまたは固定値で比較する。現行の参照解決を直す場合は、指す対象が同じで比較処理に差がないことを差分から示す。いずれかが変わった場合、移動で許す差ではない。移動を確定せず、移動前の木で関係する検査と受け入れをやり直す。

| 確認 | 手順と合格条件 |
|---|---|
| 相対リンクと見出し | 改造内と改造を指す外側の文書について、移動前に棚卸ししたリンクと変更・追加したリンクを送出元から解決し、ファイル・アンカーを移動先で確認する。設計書から保管文書を引かない。`heading_refs` は 07-03 の定めどおり、`crates/`・`formal/`（Lean を含む）・`scripts/`・`tools/`・`fuzz/` の見出し参照と仕様印を英語版設計書に当てる。保管文書の Markdown リンクの検査には代えない |
| 選択・構文とフォールバック | `scripts/check.sh --level work --base "$B_WORK" --only python_syntax,policy_selftest,heading_refs` を同じ引数の `--dry-run` に続けて一回実行する。B_WORK は `git mv` の前の、受け入れ記録を含む完全 ID。07-03 では保管した Python を一般に収集しないが、現行の `check_python_tools` は採否の台本と S10 の Python を名指しし、`docs/archive/` 側も読む。旧パスに実体がなく、新パスの `k10/k10.05/verify_adoption.py` と `k10/k10.06/*.py` を実際に一度ずつ構文解析した対象一覧を記録する。必要なら `check_python_tools` の呼び出しをシェルのトレースで記録する。`policy_selftest` は四つのシェルの構文、選択と終了の扱い、`test_adoption_syntax_after_archive_move` の模擬の正負例を確かめる。模擬例の成功は実木での読み込みの代わりにならない |
| 台帳の全行比較 | 移動前の受け入れ版から `scripts/check/fixtures/formal-surface-expectations.json` を読み、移動後の同じファイルと四欄の鍵 `(group, input, kind, name)` で一対一に結ぶ。行の欠落・追加・重複と順序の差を拒む。対応する各行で `comparison`・`rust`・`lean`（診断符号・主位置を含む）・`batch`・`reason`、および承認の日付・確認者を完全一致で確認する。`approval.decision` と `evidence[].path` に許す差は旧パスから新パスへの対応だけで、承認先の文書・決定と各証拠の内容が同じであることを確かめる。証拠の順と集合を保ち、バイト数・SHA-256 の差は承認済みの参照修正で説明できるものに限る。変更欄を除いた件数比較だけで済ませず、新パスを旧パスへ戻し、説明済みの指紋欄だけ旧値に戻したときに全行が一致することを示す |
| 移動後の台帳の読み込み | Python で `scripts/check/formal_plan.py` の `_read` と `_row_key`・`_unique` で全行を読み、`_artifact` で全証拠の実ファイル・大きさ・SHA-256 を照合する。承認文書は `_file` と `_reference` で解決する。全証拠と承認の `path` を鍵とする一覧を作り、同じパスの指紋に異なる指定があれば拒む。その一覧と各行を `_expected` に渡す。`_require_independent_surface_expectations` に全行を `surface-all` の `expected` として渡し、独立起草（現行 523 行、未説明 0）との一致も確かめる。独立起草にない別承認の行も全行比較と `_expected` から外さない。K10.05 当時の writer と manifest に依存する `verify_adoption.py --registered` や `prepare_registration_plan` をこの検査の入口にせず、`prepare`、worker、合成・再検証も行わない |

取りまとめは `v10/archive-checks.md` に、受け入れ版・木・実行計画の ID、最終記録への相対リンク、新旧の台帳の指紋、全行比較の件数と差分、承認参照・証拠の変更の件数と新旧の指紋、相対リンクと検査の結果・コマンド・終了・所要を記す。比較は移動として許した差だけで不一致 0 を要する。記録を移動のコミットに含め、それ以後は保管文書を読み取り専用とする。移動前の C や全比較の manifest を移動後の版の値に置き換えたり、移動後の軽い確認を全比較の成功と記したりしない。

## 結果の固定と引用

取りまとめは `v10/results.md` を起点とし、検査の基準と C・木の完全 ID、未コミット・未追跡の状態、ビルドと機能、ツール・入力・生成物の SHA-256、操作・終了・件数・機械・経過・最大常駐量、失敗と採用の理由を残す。実 CLI、勧告、全比較の合成と manifest、義務表と独立レビューを同じ候補に結ぶ。根拠の相対リンクを保管後にも検査する。

`work`、`stage`、ヒープ検査の過去の結果を引用する場合は、対象・入力と設定・生成物・道具・構成・件数・元結果・後続の全関係変更・一致の根拠・判断者・日付を 07-03 の欄どおり残す。F-FINAL の過去の成功部分のコピーには適用しない。受け入れ前に文書または記録を足して候補が替わった場合も、新しい完全 ID に対し、関係する入力・台本・期待・版・構成の同一性を証明し、コミット埋め込みの表示を更新して照合する。受け入れ後の保管のための移動は上節の範囲に限り、実行時の候補と結果の結び付けを変えない。関係状態が変われば古い結果を使わない。履歴集約を別に指示された場合は集約前後の木の一致を確認し、コミットに依存する `--version=json` と Skill の producer を集約後の候補から取り直す。

取りまとめは成功した検査名だけでなく除外・未確認とその理由を示し、独立レビューの処置後に設計者が候補を受け入れる。受け入れの後で改造文書を保管先へ移す。タグ・配布用アーカイブ・push の指示とは区別する。
