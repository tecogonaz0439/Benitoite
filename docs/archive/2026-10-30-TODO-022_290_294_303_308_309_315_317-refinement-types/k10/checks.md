# K10 の検査の割り当て

## 局所・作業末・群末

`B_WORK` は直前の作業を取り込んだ完全 ID、最初は K10 の段の基準。複合の変更は `--dry-run` の選択理由とコマンドまで先に照合する。通常の work は担当の sandbox の外で取りまとめが行う。以下の割り当ては K10 で各関係状態に必要な実行の一覧であり、V10 の change/release を兼ねない。

| 時期 | コマンド・中身・件数 | 機械、見込み、記録 |
|---|---|---|
| K10-P.01、K10-L の起動前 | [小入力と対照](limits.md#lean-の事実構築と証明書検査)だけ。Rust の実入力と Lean の局所の証明書、実入口の終端を照合する。正式な定義・主定理は変更しない | 取りまとめ。既存の実行ファイルまたは局所の例を使う。試行後、Claude（Opus）が証拠と推奨を一度独立レビューし、その後に設計者が J-K10-9 を決める。試行とレビューの待ちは不明 |
| A の途中 | `cd formal && lake env lean -M 12288 <変更した例の相対パス>`。reader と本体上限の正負だけ。既定のビルドに数えない | mpgz690edgew、局所は不明。隣に Rust の全件や全比較を走らせない |
| A の L.04 | 版20の [実装メソッドの局所対照](#実装メソッドの比較入力) を先に確認。受理を実入口で、準備の拒否を終了・理由で読む。新しい仮定を要すれば停止 | 局所見込みは不明。群 A の最後は下の既定ビルド・公理監査と独立レビューを一度行う |
| A の完了 | `bash scripts/check.sh --level work --base B_WORK --only formal_build`。既定 `lake build`、`-M 12288`、sorry なし。A-L は `cd formal && lake env lean -M 12288 tests/refinement_type_audit.lean` と `awk -f scripts/check/formal_axioms.awk <採取したログ>`（後者はリポジトリ根）。対象の完全名と許容公理、T1〜T3、表層・交換の健全性と定義レビュー。Rust lib は対象外 | mpgz690edgew。既定ビルドは短い既存実績で数分、冷たい取り出しでは不明。A-L は既往 1〜5 分の案。O016/O027/O118 を適用する。最後の既定ビルドに正式 RSS を付け、機械・原単位・ビルドと計測器の終了を L.03 に保存する。取得不能は理由付きとし、補助値を正式値と混ぜない。本番のコメント・期待に作業 ID を残さない |
| B の .10/.11、.12 の追加境界 | .10 は既存の構文解析と整形の対照、derive と try の移行の局所確認、.11 は通常の検査と実行前確認の報告（`cli_process` の `limit_reports`）と E0475/E0481 の診断、.12 は [正負の登録と実入口](#実装メソッドの比較入力)。診断の編集と同じ変更で `cargo run -p benitoite --example gen_skill` で診断参照を更新 | 作業末は各取り込み状態に下の共通 work を一度。 .10 と .11 は同じ取り込み。 .12 と .04 で同じ実入口を再度走らせない |
| B の .01、.10/.11、.02/.03 の接続、.12/.04 の Rust 作業末 | `bash scripts/check.sh --level work --base B_WORK --test desugar_export --test coverage_export --test cli_process`。E0475 のゴールデンを変える .10/.11 の取り込み状態と、属性のゴールデンを変える .12 には `--test golden` も指定。共有の型検査の出力と writer を読む対象、実 CLI。既定 lib、統合三対象、clippy（examples）、fmt、規約、Skill 生成・仕様集計。 `formal-exchange` の有効化は別行の接続で検査。非 Rust 作業に lib を重ねない | mpgz690edgew、旧 R70 で約 13〜15 分。各作業の計画の実選択と件数を記録。群末に同状態の作業成功を引用できれば重ねない。交換の版を途中で混ぜないよう、.02/.03 の work は揃った状態で一度だけ行う |
| B の formal-check、応答器、stage | `cargo test -p benitoite --features formal-exchange --test cli_process formal_check::`、`cargo test -p benitoite --features formal-exchange --example answer_proof_queries`、`cargo clippy -p benitoite --features formal-exchange --all-targets -- -D warnings`。.04 の実 CLI は `benitoite formal-check <settings-entryのディレクトリ> --lean-bin <surfaceCheck>` と同一条件の single/batch の reader。新試験名に `formal_check_uses_selected_body_limits`（実入口を使う試行）を指定し、9k/17k/100k とメソッドの非対称を S10 に記録。stage で足す共有接続はこの行のみ、関係する最後の成功を全欄で引用する | mpgz690edgew。既定値の `disequality-10` は前段で本体 3 秒、比較用ビルドは別。非既定・メソッドと機能ごとの所要は局所から更新 |
| B の .13、先行確認と書き出し | 重 1 を直した版で [J-K10-9 の 24 入力](#j-k10-9-の再試行)を取り直す。固定した少数入力で、表層の `bind.ty` / `lastBind.ty` だけを変える正負対照、Lean の実入口と `desugarDiff`、網羅性の書き出しと二つの読者、独立の区間の writer / reader を確認する。修正後に `desugar_export` の旧期待を改めた試験と通常の `expr_types`、`cli_process` と実 Lean の 8 入力を確認する | 取りまとめ。作業末は B の共通 work（既定 lib・関係統合・clippy・fmt 等）をこの取り込み状態で一度。局所の待ちは短い対照から更新。製品を変えた取り込みは下の short |
| B の .14、数え上げと入力追加 | 固定の正負・欠落対照で数え上げを確認してから、ゴールデン・全比較入力・標準ライブラリ・依存を Rust の型検査と書き出しだけで走査する。母集団と修正前後の件数を照合する。追加する入力の実入口・診断は下の F-LOCAL と [入力一覧](#束縛型の局所対照と入力の登録) に従う | 取りまとめ。走査の待ちは不明で、少数から更新する。開発用 example または共有入力を変えた作業末は B の共通 work を一度行い、ゴールデン変更時に `--test golden` を指定する。製品を変えなければ short はない |
| B の取り込みごとの short | m4macmini で `python3 tools/bench/compare/run.py --tier short --state before=<段の開始版の完全ID> --state after=<取り込み後の完全ID>`。同じ環境・代表点・既定 5 標本。採取 15 分以内、ビルド別。差し戻し後に製品を変えて取り込む場合も行う。段の最後の製品状態に対する取り込み後の結果が段末を覆うなら重ねない | m4macmini。benchmark の手順で負荷・出力一致・判定不能・退行の疑いを保存。R70 B/C は各 127 秒。記録は `tools/bench/results/` と各群 |
| C の作業末 | 文書・資料・Python のみなら `bash scripts/check.sh --level work --base B_WORK --only python_syntax,policy_selftest`（台本を変えない単位は乾式で文書の選択だけ）。期待/共通ソースを更新した場合は既存読者の `--test golden --test desugar_export --test coverage_export --test verify` のうち、共有入力を読む実ターゲットを乾式とコードで確認し、必要な構成を全て指定する。予定の比較台本・文書・期待だけは short の対象外。製品の変更が必要なら別扱いに戻す | mpgz690edgew。単なる Python 変更のために Rust lib 全件を足さない。 `python_syntax` の対象集合の外にある改造内と `scripts/check/` の変更台本は `ast.parse` でも確認する。テスト入力の編集で Rust が自動選択される場合は計画で明示。正確な件数は版を固定して記録 |
| D の作業末 | 計画・証拠の文書だけなら `bash scripts/check.sh --level work --base B_WORK` の文書のみの選択。Python の採取台本を変える場合は C の Python の指定。F-CLOSE は下の独立の割り当て | mpgz690edgew。段末の最後の work で既存ビルド等に正式 RSS 採取を付ける。ビルドなしなら非採取。short は文書・台本のみなので対象外 |

Rust のテストで失敗したときに「後のバイナリも走った」とみなさない。順序は `--dry-run` と実ログで確認し、初回に止まった単位と未到達を記す。修正後は失敗した対象を再実行し、既定 lib と未到達の各統合名、残りの fmt/clippy/規約/生成物/集計のうち古くなったものを `--only` と `--test` で名指しする。Cargo の関連統合が例えば `coverage_export` で停止した場合は `desugar_export` や `cli_process` の実行有無をバイナリ別に確認し、未到達なら `--only tests_related --test <未到達名>` で拾う。成功・失敗・無視をバイナリ別に足して母集団と一致し、選択したテストの成功 0 件を不可とする。既知の sandbox の HTTP 6 件と network/ の失敗が消えたとは記録せず、別機の既定全件・golden で閉じる。計測は macOS の `/usr/bin/time -l`、Linux の `/usr/bin/time -v`、計測器の単位と終了を記録する。

### 作成時の関門

追加するテストごとに `test-audit` の四問に答えて単位の記録に置く。本体の上限は既存 writer または実 CLI のどちらかに主テストを置く。応答器では同じ証拠が違う鍵や予算で受理される固有の退行、集約では生報告の欠落を受け入れる固有の退行だけを追加する。既にある表形式の対照を優先し、試験専用の公開関数・フラグ・代用の checker を増やさない。実装修正が必要なときは修正前に意図した理由で失敗し、修正後に通ることを示す。機械的な負例は、成功資料のコピーで一要素だけを変え、未変更対照も成功することを先に確かめる。

## F-LOCAL

`check-formal.sh` に段選択の `--only` はない。 `scripts/check-formal.sh` 14 行目が `formal_plan.py` に委譲する。固定の段引数は `_stage_commands`（39 行目から）を正とする。取りまとめは C15 の `commandExits` と同じ argv・cwd・環境・入力を少数の資料で再現する。F-LOCAL で使う `P/B/ID` は少数用の計画・束・部分を指す。現行の実行器で作った固定 ID が確定するまで実行したと記録しない。

| 時期と担当 | 少数入力と実行 | 完了・時間とメモリ |
|---|---|---|
| B .03/.04、取りまとめ | `python3 -B scripts/check/formal_plan.py --self-test` と `python3 -B scripts/check/formal_proof_compare.py --self-test`。 `formal/tests/test_proof_recheck.py <surfaceCheck>` と正式比較用応答器、`surfaceCheck` / `surfaceCheckAll` の同じ設定で固定対照を通す | 三文書の SHA-256 と両方の上限、停止/欠落負例、証明書の拒否。少数試行は 10 分以内を目安。応答器 2 GiB、Lean 8 GiB、内包台本 10 GiB、監視を使うので別機 |
| B .13/.14、取りまとめ | `_stage_commands` と同じ入口で、`surfaceCheck` / `surfaceCheckAll` と `desugarDiff`、`coverageDiff` / `coverageProgramDiff`、関係する独立区間の読者を少数の固定資料に当てる。.13 は基の型・正しい関係・誤った関係の対照、.14 は .13 にない追加入力。既存の同じ実入口の証拠を参照し、全比較の部分は代用しない | 束縛での拒否と後続での拒否、他の読者の期待と件数、不明な差を別に保存。見込みは少数で更新。J-K10-4 の新規鍵・判定差は承認前に固定しない |
| C .05/.06、取りまとめ | `bash scripts/check-formal.sh run --plan P --input B --part ID --machine mpgz690edgew --output OUT` で小さい表層・名前付き部分を各一つ。 `python3 -B <改造>/r60/r60.21/verify_rejections.py --c16 <現行 C16 の全ての対象となる部分JSON又は行JSONL>` は .08 に全件、.05 は必要な範囲を作った独立対照。二つの `verify_expectations.py` の正確な対象は R60.23 と R70.26 の記録を正とする | 部分 C16 の鍵・理由・位置、S10 の局所行をレビュー。C16 の全入力を読んだと記録しない。過去の小試行 55〜87 秒、器は 8/2/10 GiB |
| C .07、取りまとめ | `cargo test --test desugar_export export_interval_identity -- --nocapture` 等の同じ target で `export_interval_manifest`、`export_interval_range`、`export_interval_vm` を別の出力へ。ここでは F-CLOSE の全入力でなく既存の小さい source/VM と個別の負例を使う。全 writer の実行が長ければ、`formal/tests/test_interval_exchange.py`、`check-manifest.py` の独立の小さい入力を先にする。固定の範囲段は同じ `run` の引数で部分を選択 | 4 writer の出力名と読者を固定し、負例を集約まで通す。全件 writer の実績は [段別表](changes.md)。10 分を超える範囲は当初の小試行と分け、追加は J-K10-6 |

各行の変更段の成功・負例・未実施と結果を Claude が全体の起動前にレビューする。台本変更は、変更段の実行から出力の再読まで F-LOCAL に含める。局所で合格した資料を現行全比較の部分の代わりにしない。

## 実装メソッドの比較入力

K10-L.04 の局所では版20の独立交換で、同名の別実装、属性付きと属性なし、準備と倍率 1/10 の実入口を確認する。元の正例を一箇所ずつ変え、`header.proofSteps` と `effectiveProofSteps` の不一致、属性付きメソッドの実効値欠落または null、型クラス宣言側だけの属性、上位クラス用の単位の属性、実装とメソッドの鍵の不整合をそれぞれ準備で拒む。 `surfaceCheck` / `surfaceCheckAll` の終了と理由を保存する。旧い読者と標準固定表の反例は L.01/L.03 の対照を使い、同じ検査を追加しない。

K10.12 が全比較の母集団へ加える候補は正 2・負 3 とする。以下は採否表の論理名であり、実際の `group,input,kind,name` と元ソース位置を .12 の結果へ置く。新しい鍵・判定欄は J-K10-4 の承認を得て既存の期待と結ぶ。

| 入力 | 境界と期待 |
|---|---|
| `method-proof-steps-owned` | 単体で同名のメソッドを持つ二つの実装を用意し、一つの本体だけを 9,000 にする。もう一つと呼出し側は既定。篩の義務を含む正例として両方の本体の選択と Lean 実入口の受理を得る |
| `method-proof-steps-project` | 入口と設定付きの依存に実装を分け、属性による引上げの正例を含める。双方を実際に使い、所属と属性の違いを S10 に保存する。CLI 指定の対照は .11 の通常の報告で、比較用の `formal-check` に引数を足さない |
| `trait-proof-steps` | `trait` のメソッドの宣言だけに有効な形式の属性を書く。Rust は E0802、主位置はその属性。実装への継承で受理してはならない |
| `method-proof-steps-duplicate` | 一つの実装メソッドに異なる二つの値を同時に書く。Rust は E0803、二つ目が主位置、最初が副位置 |
| `method-proof-steps-zero` | 実装メソッドに `@proofSteps(0)` を書く。Rust は E0201。既定値を補って検査しない |

正例は `desugar_export` で Header と実効値、S10 の独立照合、Lean の original と batch の終端を照合する。追加の負のソースはゴールデンで符号と位置を確認し、全比較側では既存の Rust 拒否の欄に証拠を結ぶだけとする。Lean の受理・拒否や未知の比較不能として捏造しない。属性の許されない位置その他の文字列の対照は .10 の構文検査へ置き、重複して全比較には足さない。 .04 で同じ入力を使うときは実入口の同じ証拠を引用する。

K10.05 は、上の追加 5 候補とは別に、R60.23 の 92 件から次の行を採否表に載せる。

| key | old | observed | proposed | evidence | reason | approval |
|---|---|---|---|---|---|---|
| `testdata/types/refinement-e0475-steps-exhausted-method.bnt` | `check`、終了 2、E0475、主位置は 8 行 12〜13 列（バイト 702〜703）、`no_attribute` あり・`raise_limit` なし | [.11 の実測](k10.11/results.md#診断と証拠の差) は終了 2、E0475、8 行 12〜13 列（バイト 702〜703）。`no_attribute` を削除、`raise_limit` を追加。[指紋の対照](k10.05/results.md#実装メソッドの-e0475) | Rust の拒否、終了・符号・主位置は維持。既存のゴールデンの注記を除き、上限を上げる修正案を追加する | [R60.23 の追加一覧](../r60/r60.23/new-goldens.tsv) 54 行、[ゴールデンの診断](../../../../crates/benitoite/testdata/types/refinement-e0475-steps-exhausted-method.diag.json)、.11 の新旧の診断・大きさ・SHA-256 | J-K10-2 により実装メソッドで属性を書ける。判定の欄は同じで、注記・修正案が変わる | 旧台帳にこの鍵はなく、J-K10-4 で新規登録を承認した。この行は J-R60-11 の証拠だけの再固定には含めない |

J-K10-4 は新しい比較の鍵と `status`・`code`・`location`・`comparison` の差を扱う。承認済みの行で判定が同じなら、J-R60-11 の案 A に従い証拠の大きさ・SHA-256 だけを取りまとめが再固定し、設計者に報告する。R60.23 の [承認済みの期待](../r60/r60.23/expected.json)や R60/R70 の旧記録は書き換えない。`no_attribute` を保つ .11 の新規ゴールデンは診断の局所対照であり、全比較の追加 5 候補に数えない。

## J-K10-9 の再試行

K10.04 で本体別の上限が届くことを確認した版で、K10.13 の最初に取り直す。束縛型の修正前に実行し、異なる上限の効果と関係が欠けた効果を分ける。Lean の事実構築と証明書検査の予算は変えない。既定ビルド全体や全比較の追加ではなく、この 24 入力だけの割り当てである。

1. `bind-slot`・`list`・`branch` × 単体ファイル・プロジェクト × 1・10・9,000・既定の 24 行を [元の計画と入力](k10-p.01/results.md#入力と上限) と照合する。元の入力と証拠には書かず、別に写したリスト 8 入力の補助関数だけを `return 1` に直す。旧新のバイト数・SHA-256 と差分を記録し、他の 16 入力のソースと設定が同じことを照合する。リストの旧 E0416 を本体上限による差に数えない。
2. `run.sh` と同じ実入口で `check --report=json` と `formal-check <入口> --lean-bin <surfaceCheck>` を実行する。比較倍率は 10。単体とプロジェクトの指定を保ち、元記録と別の出力に `cases.tsv`、両コマンドの終了・生報告・終端・実行した版と道具の指紋を残す。該当する `probe` を交換の本体の鍵と元位置で対応させ、設定から独立に求めた 1/10、10/100、9,000/90,000、100,000/1,000,000（製品／比較）を照合する。補助本体の継承を混同せず、照会がない本体は corpus の実効値も確認する。全体の `effectiveDefaultProofSteps` だけでは照合を済ませない。
3. [元の集約器](k10-p.01/summarize.py) の `summary.tsv` と同じ形で採取する。`shape,entry,budget` で入力行を結び、Rust と Lean の採否・診断・終端、問い合わせのラウンド・`path,index,candidate`、本体別の `productionLimit` / `comparisonLimit`、応答の `usedOperations`・状態、Lean の内部観測を並べる。旧集合との対応には本体とソース位置も使い、候補の追加・消失や対応不能を明記する。`rust.proofSteps` の手数も併記し、操作数の未出力や照会なしを 0 操作としない。
4. 上限の予定どおりの訂正、入力を直したリストの採否、既知の束縛型欠落を、同じ条件の差とは区別して報告する。リストで E0416 が消えた後の新しい終端は、採否が一致するとは仮定せず、Rust が受理して Lean が拒否・停止した場合は新たな差とする。事実側・必須の葉・束縛型の欠落を切り分け、採否・照会・操作数に説明のつかない差や期待した上限との不一致、停止・未完が出たら先へ進まず設計者に諮る。再現した事実の予算差は J-K10-9 に戻し、葉の予算や倍率は変更しない。案 A の局所対照で新しい問題が出れば案 B と比べ直す。

少数の入口の所要から 24 件の実時間の見込みを更新する。差と未確認の範囲や原報告の参照は `k10.13/results.md` に残す。K10-P.01 の観測とこの再試行を F-CLOSE の成功の引用に使わない。

## 束縛型の局所対照と入力の登録

K10.13 は、元ソースを変えずに、同じ正の交換の `bind.ty` / `lastBind.ty` だけを基の型に戻す対照と、右辺 0 の交換に正しくない `v = 1` を書く負例を作る。後者では後続に篩の要求のない入力を使い、`CheckNoRangeClauses.lean` の `B_Bind` と `CheckOpen.lean` の対応する節を通して束縛で拒否されることを確かめる。右辺 0 と真の関係 `v = 0` で後続の正の引数だけが拒否される対照と区別する。いずれも準備失敗や打切りで代用しない。小さい上限とリテラル以外の値、他の読者には [.13 の先行確認](units.md) を適用する。

K10.14 が揃える入力の形を次に示す。複数の形を一つの入力で独立に観測できる場合は鍵を重複させない。正例は通常の Rust と Lean の実入口で受理し、関係を必要とするものは関連する義務と書き出しを照合する。負例は捕まえる境界を一つに絞る。

| 形 | 固定する境界と期待 |
|---|---|
| 注釈なしの整数リテラル・変数の別名・負の数・真偽値・`shadow`（v01/v04/v05/v06/v07） | 旧い書き出しで欠ける 5 形を再利用し、修正後は両側で受理。括弧付きリテラルを加える。`shadow` は、右辺では旧名、後続では新しい名前を参照する対照も置く |
| 篩付き注釈・算術結果・リテラルを直接渡す（v02/v03/v08） | いずれも今の受理を保つ。注釈以外の関係を付けないもの、算術で既に関係を出すもの、束縛文自体がないものを区別する |
| 構成子とレコードの値・欄 | 値を束縛し、構成子の構築、レコードの欄の値と射影から篩付きの引数へ渡す。真の関係で受理し、局所の束縛と `finish_slot_values` の欄・引数の関係を取り違えない。条件を満たさない欄は負例とする |
| リストの値 | `one` を `return 1` に直した再試行の入力を使い、構文や E0416 で止まらず、要素の値と合流から引数の篩の義務へ届くことを確認する。関係を満たす受理例と、要素の条件を満たさない負例を残す |
| `lastBind` と入れ子の束縛 | ブロックの末尾を束縛にし、既存の結果型である Unit を保ったまま、`lastBind.ty` の保持と結果の検査を確認する。`if`・`match`・`block` 内にも束縛を置き、同名の別位置の関係を取り違えない |
| ラムダとハンドラ | ラムダ本体とハンドラの節の内部で関係を作り、その内部の義務で使う。外へ出ない関係を他の本体の前提にしない |
| 実装メソッドと依存 | 実際に使うメソッドと依存の本体で束縛を使う。入口側の同名の束縛と区別し、宣言の所有者と本体の上限も照合する |
| 戻り値・条件・算術を含む実引数 | 戻り値の篩、分岐条件で開いた事実、`need(n: y + 1)` の各義務へ届くことを確認する。右辺 0 の真の関係に正の整数を求める負例は、束縛自体ではなく後続の義務で拒否する |
| 関係を作らない注釈付き・パターン・`_` | 基の型の注釈 `bind y: Integer <- 1`、パターンの束縛、`_` に新しい関係を補わない。その関係だけがあれば通る形を拒否の対照にし、`_` は存在しない変数の参照で落とすのではなく、以前から見えている名前に対する義務で確かめる。葉が自力で証明できる対照の受理は保つ |

ソースの負例は Rust の診断符号・主位置をゴールデンで固定する。`formal-check` は Rust の拒否で Lean を起動しないため、Lean の拒否と一致することは同じ右辺・要求の独立交換を実入口で検査して示す。Rust の診断と Lean の拒否位置を区別し、独立交換の細工は局所の負例にだけ使う。関係がない対照の拒否や Lean の予期しない拒否を比較不能や新規の除外にしない。

K10.05 は .14 の結果から、新規鍵と判定欄（`status`・`code`・`location`・`comparison`）の変更を J-K10-4 で承認してから登録する。既存鍵を使う場合は、どの形を覆うかを採否表に残す。証拠だけの差は J-R60-11 に従う。新規の鍵数は .14 の入力を既存鍵に対応させた時点で確定し、上の形の数を件数にしない。実装メソッドの属性の正 2・負 3 の候補は別に維持する。

| K10.05 の採否候補 | 期待と根拠 | 登録 |
|---|---|---|
| `contravariant-paren-head-counterpart` | スロットを参照する引数型が逆変の位置にあり、前提にリストの値の長さを含む。Rust と Lean の実入口の両方で受理した。[手動確認の入力](../../../../crates/benitoite/tests/desugar_export/entry-acceptance/contravariant-paren-head-counterpart.bnt)、[別機での確認](k10.b-fix/results.md#別機での-0245-の局所確認) | J-K10-4 の承認を受け、K10.05 で `entry-acceptance/cases.json` に `matched` として登録 |

## 非 Top の関門と失敗の伝播

非 Top の関門は、比較の件数が正であるだけでなく、対象を具体化した入力で範囲を保持したと生の報告から確認する条件である。 `check_named.py::check_named`（548〜553、582〜585 行）は、`rangeComparison` の項目で生成された corpus から候補を除き、`non_top_ranges` で数えた `range_count > 0` を `desugarDiff` と `surfaceCheckAll` の報告と照合する。この数は固定期待ではない。固定期待との照合は `formal_interval.py::range_counts` の範囲入力の `nonTopRanges` と `nonTopRangesMinimum`（298〜305 行付近）にある。 `formal_interval.py::require_source_evidence` 138 行目からは、非 Bottom の情報がある本体、利用者の警告、独立入力の非 Top を元の資料から比較し、全体で非 Top の return と所定の負例を要求する。両方を残す。

| 段、出力と読者（行は基準版） | 通過、比較不能・停止・失敗の伝わり方 | F-LOCAL の負例と期待 |
|---|---|---|
| 書き出しと準備。 `desugar_export.rs::{export_desugar_corpus,check_golden_for_export}`、`exchange.rs::{definitions,definition}`、`coverage_export.rs`。 `formal_plan.py::_prepare_cli`（5028）・`_generate_bundle`（4918）・`_prepared_input_keys`（4738） | ソースの入口と三文書を対にし、生成物の鍵・版・件数・期待の証拠を照合。準備失敗を旧 bundle で置換しない | corpus と stdlib の入力鍵を一つずらす、E0912 証拠のバイトを一つ変える。prepare 終了 1、新しい有効な計画なし |
| desugarDiff / builtinCheck。 `formal/{DesugarDiff,BuiltinCheck}/Main.lean::run` → `program-{desugar,builtins}`、`_check_gate`（6147）、`_compare_shard`（5845） | 脱糖の型付き/別本体、組込みの材料、定義の件数・非収束・署名の差。処理の終了 0 だけでは足りず報告と入力鍵を照合 | alias-range-atom-order の原子を違う符号にする、builtin の同一入力を二重にする。部分終了 1、違う報告が matched に入らない |
| coverageDiff / coverageProgramDiff。 `formal/CoverageDiff/Main.lean::compare`、`CoverageProgramDiff/Main.lean::{compareMatch,compareBinding,run}` → coverage の `report.json` と `named-programs-coverage-report.json`、`_check_gate` | unmatched、燃料切れ、入力 0、別表の鍵順ずれを成功にしない。型付きの対象外は固定と照合して数える | 燃料切れ 1 にする、既存の match を別表から一つ消す。部分/再読終了 1、差を outOfScope で隠さない |
| surfaceCheck。 `SurfaceCheck/Main.lean::timedCheck/run` → `_proof_cycle`（3472）・`_strict_result_status`（3448）・ `_surface_rows`（4438） | 準備例外は Lean CLI 終了 2。完了した必須判定・型付けの拒否と定まらない判定を分ける。応答の basis/round/鍵/hash を読む。Rust が受理し Lean が完了して拒否した program は P1 違反 | 既存の At の出現（return 内）に未被覆の範囲を与える、正しい入力の最終応答を消す。前者は通常の拒否を保存、Rust 側だけ受理する対照なら P1 で部分終了 1。後者は unknown/未完で部分終了 1、P1 の決着とは記さない |
| surfaceCheckAll。 `SurfaceCheck/Batch.lean::{Target.check,checkInput,runV19}`（名前は基準版）、`_proof_assessment`（3414）、`_verify_proof_run`（4083）と `_terminal_statuses` | batch の出現/定義/実装と独立の original を結合。 `comparisonLimit` の打切りは `_valid_comparison_stop`（3672）の厳密な条件を通っても成功にならない。終端が無いと Lean 判定は unknown。承認済みの比較不能は一致に足さない | `usedOperations` が上限から離れた停止、隣の実装の上限、用いられなかった証明書の拒否、`proof.status` を未完にした対照。応答検査／部分終了 1。Rust の証明書内部誤りの対照は実 CLI 終了 3 |
| 独立の六入口・範囲・外部。 `_check_gate`、`check_named.py::{check_named,check_width,check_external_replay}`、`formal/tests/p1_scope.py::outside_inputs` | fixture の手書き期待、標準の固定、非 Top の正の件数と外部の照合。承認にない対象外と未知の対象の追記は禁止 | 非 Top が複数残る named 入力で、候補でない範囲を一箇所だけ同じ型の Top にする。両報告も同じだけ減れば通る可能性があり、部分終了 1 になるかは要確認。外部の一つを除外する別の対照と成功 0 件は失敗を要求 |
| 区間 identity / manifest / range / vm。 `interval.rs::export_interval_identity/export_interval_manifest/export_interval_range` と `interval/vm.rs::export_interval_vm` → `formal_plan.py::_interval_files`（6370）／`_run_interval`（6668）、`IntervalDiff.run` | `formal_interval.py::{collect,verify_inputs,require_source_evidence,counts,manifest,verify}` が入力と 10 profile-mode、独立期待、除外の理由、別本体と returned を読む。 `_verify_interval_data`（6231）が最終の生観測から再計算。 `phaseStops` と対象外の件数の区別、通常の Bottom と returned を保つ | 早期 return の後の番兵を報告に混ぜる、別本体の鍵にする、returned 一点を欠落/Top にする、VM の profile 一つを抜く、`data.scope` を主文の文字だけにする。出力の比較又は再読は全て非 0。いずれも旧の予算停止の受理例として数えない |
| 名前付き全関係定義。 `check_named.py::{check_programs,check_program_desugar,check_program_rejections}` → `_check_gate` と `_full_stages`（6584） | 全表層の依存と固定の件数、承認された除外を列挙。未到達・欠落で `named-final` を成功にしない。 `budget-whole-inner` は E0519 と Lean の理由・位置・解析状態が承認済みの拒否に一致 | 別の実装メソッドを一つ消す、元診断を別入力へ結合、承認のない打切りへ変える。named-final/部分終了 1。 `_approved_budget_timeout` の旧分岐を既決の期待にすり替えない |
| 集約と最終 manifest。 `_execute`（3004）、`_outcome_exit/_comparison_exit`（4397）、`_run_plan`（6431）、`_rows`（693）、`_merge`（874）、`_verify_cli/_root_manifests`（5606/5630） | 部分は最初の非 0、signal、時間超過の情報を保存。依存先は `_unreached_rows` で notReached。 .08 の合成は部分の行と証拠を再読し、期待との差・準備・不一致・未完を拒否。承認済みの除外・比較不能は別欄。P1 の失敗の試行を `attemptP1Violations` に残す | `part.json` の欠落・重複、manifest の SHA-256/件数の改変、子の終了を 0 へ変更、再利用を `--final` に混ぜる。 `merge` 又は `verify` の終了 1。試行の連鎖の別経路で `attemptP1Violations` が消えないことも見る |
| 資源・内部異常。 `_run_child/_wait_child`（3280/3307）、`_exit`（640）、`formal_check.rs::report` | タイムアウト、メモリ停止、監視失敗は別理由。CLI は Rust の通常拒否/内部誤り/交換の失敗を分ける。台本の終了 0 であっても生報告の判定を読む | 既存の自己検査の短い子で timeout、signal、監視不能。安全な少数入力で 10 GiB の上限を意図的に使い切らずに、自己検査の小さい模擬上限を使う。 `_exit` と依存処理で非 0・理由・未到達を確認 |

CLI の数値は境界ごとに読む。Rust の通常の静的拒否は 2、内部の誤りは 3。Lean の `surfaceCheck` は準備の例外が 2 で、証明交換の完了時にも JSON の `result.ok` を読む。 `formal-check` の終了 0 は `rust.status`・`lean.status` と `lean.detail.result.ok` でも照合する。未完を理由なしの「拒否」に変換する経路を新設せず、既存の表示の決定を保ったまま証拠で区別する。

## 全比較 F-CLOSE

[引用票](citation.md)の判定を起点に、全部分を無再利用で一回走らせる案。段の要約は plan が指す [k10/results.md](results.md#f-close-結果の集約)、部分と再読の明細は `k10.08/results.md` に置く。2026-11-29 の決定により [再利用候補の機械照合は実施しない](citation.md#機械による再利用候補の照合)。worker の前には、準備済みの束に対する上限の先行照合を行う。現行の順序と見込みは [K10.08 の起動案](k10.08/plan.md) を正とする。形は [R50.20q の起動手順](../r50/r50.20q/launch-acceptance.md)の複数機（版 2）を使う。ただし割り当ての入替と二回目を取り除く。既定位置に `formal-execution-plan.json` はない。引数なしの `check-formal.sh` を複数機の起動としない。

取りまとめは旧計画・生成器の現物を別機から回収し、SHA-256 と旧記録を照合する。旧生成器が無ければ、版 2 の旧計画と `_plan`・`_full_stages` の検査から現在の計画を作る。いずれも必要な計画・期待の差・入力の指紋・再現台本は改造内へ残し、大きい証拠をバイト数と SHA-256 で特定する。新しい計画は S04 の版、現在の構成と全件の母集団、J-K10-3/4 の決定、変わった範囲だけを受け取る。一部の成功に合わせて計画を縮めない。

現行の CLI での順序は次のとおりである。変数は指定した作業ディレクトリ内の固定の入力と出力を指す。

```sh
bash scripts/check-formal.sh prepare --plan "$DRAFT" --output "$PREP"
bash scripts/check-formal.sh pack-worker --plan "$P" --input "$B" --output "$PACK" --part "$ID"
bash scripts/check-formal.sh run-worker --plan "$P" --input "$B" --machine "$NODE" --jobs "$JOBS" --output "$RESULTS" --part "$ID"
bash scripts/check-formal.sh collect --plan "$P" --output "$STORE" --source "$M1" --source "$INTEL" --source "$MPG"
bash scripts/check-formal.sh run-worker --plan "$P" --input "$B" --machine mpgz690edgew --jobs 1 --output "$STORE" --part named-final-0000
bash scripts/check-formal.sh merge --plan "$P" --input "$B" --results "$STORE" --output "$MERGED" --final
bash scripts/check-formal.sh verify --plan "$P" --output "$MERGED" --final
```

`P` は prepare 後の `execution-plan.json`、`B` は prep の bundle。同じ束を三機へ写して各資料の SHA-256 を照合し、小試行の部分は通れば同じ一回の結果に入れる。 `pack-worker` と `run-worker` は割り当て全 ID に `--part` を繰り返す。必要なビルドと出力先は機械ごとに分ける。初回失敗時は再実行の根拠と試行の連鎖を `collect --attempt … --cause … --fix …` に記録し、別 ID や他機で上書きしない。 `formal_proof_compare.py --left OLD --right NEW --output REPORT` は前後差の確認にだけ使う。版・承認された受理差は比較の報告と採否票へ個別に対応させる。旧版と違うだけで現行の不一致とも合格とも判定しない。OS を違えて `--strict-raw` を走らせない。

| 実行の塊 | 旧の外側の時間とメモリの手掛かり | 今回の割り当てと見込み |
|---|---|---|
| 指定・ビルドと prepare | 四組目のビルド約 4 分、prepare 1,105 秒・6.43 GB の資料。ビルド RSS 未取得 | 準備は mpgz690edgew、又は同じ成果物を照合できる m1macmini。ビルドは三機、5〜15 分。prepare 15〜30 分・メモリの見込みは小試行で更新。 `-M 12288` を使い、メモリの厳しい二機では大きい Lean ビルドと他を重ねない |
| 表層 2 入口・名前付き・独立交換／coverage | 表層 56 部分、例の試行 55〜87 秒。 `surface-all-0025` 約 0.98 GB、各段の最大値は [段別表](changes.md)。mpgz690edgew の worker 全体は 4,123 秒 | m1macmini 1、intelmacmini 1、mpgz690edgew の並行群は 5、重い段の直列群は 1。上限 2/8/10 GiB と外側の 24 GiB を守り、小試行の RSS を確認して本番へ進む |
| 全入力の脱糖・組込み・網羅性 | program-desugar 355.4 秒／7.96 GB、program-builtins 373.1 秒／5.05 GB、coverage の段は段別表 | mpgz690edgew、各 4〜10 分を目安。脱糖は 8 GiB に近いので別の重い段を重ねない。上限を超えれば失敗として止め、入力を減らさず見込みを示して相談 |
| 区間 identity/manifest/range/vm と最終検査 | interval 336.9 秒／1.14 GB、interval-manifest 185.7 秒／6.24 GB。四 writer の時間は段別表 | mpgz690edgew、個別は旧値から各 3〜12 分の目安（短い writer は段別値で更新）。台本の上限 10 GiB。旧 Rust の追加採取は含めない |
| 全定義の named-final と合成 | named-final 一回目 634 秒、1.01 GB／10 GiB。三組目は 10 GiB で失敗、直後の局所 4.64〜6.34 GB。merge 1,758 秒、verify 847 秒、collect 29 秒 | mpgz690edgew、named-final 8〜18 分、collect/転送 3〜12 分、merge/verify 35〜55 分。named-final の見る範囲は 10 GiB。merge/verify の RSS は未取得のため空き RAM とディスクを別に確認。旧出力の置き場と合成だけで約 60 GB、部品の出力・ビルドは別 |
| 同じ関係状態での結合、レビューと受け入れ | 前後比較は 198 秒。[四組目の一回目](../r50/r50.20-acceptance/acceptance-results.md#一回目割り当て-1) は束の送付 14:45 から前後比較の終了 17:22 まで 2 時間37分 | 現在の P1/C16 と全期待を照合する。ソースの束の送付から計画の作成・ビルド・検証・前後照合まで、当初の外側 2 時間40分〜3 時間40分。今回の五並びの見込みは起動案に記す。送付前の対象確定・旧資料回収・計画案や束を用意する時間は別で不明。並行する時間は二重に足さず、実装メソッドと束縛の正負の入力を含む増分と上限照合の所要を小試行で確認して更新する。旧 Rust の追加採取は含めない。レビュー・設計者待ちは不明 |

K10.08 の `full` 計画は `productionProofMultiplier=1` を維持する。`formal_plan.py::_plan` が要求するこの欄に従い、`_surface_part` は `surface-all` の各比較対象プログラム（Rust 除外・外部型や外部関数による対象外を除く）を、同じ交換三文書と設定で `surfaceCheck` に一度渡す。比較の証明書表は渡さず、`_production_result` で `production.json` と終了を読み戻す。S10 はその結果を入力の鍵と条件で結ぶ。対象外の行・この実行を割り当てない局所行では倍率 1 の採否を記録しない。予定された終端が欠けた場合は検査の不合格であり、未割り当てとは区別する。倍率 1 の追加の再実行は行わない。

取りまとめが最終の parts、stage exit、元の資料のハッシュ、非 Top の数、全関係状態と証拠を同じ計画で結び付ける。J-K10-2 の正負 5 入力と、束縛の正負の登録を、承認済みの鍵と同じ状態の S10・C16 で追えるようにする。S10 では [独立照合](limits.md#rust-の独立照合)を全入力へ当て、本体の欠落・重複・所有者不明・値の不一致を各 0 件とする。 本番上限（倍率 1）と比較上限（倍率 10）の四分類を、初回と再検査後で別々に残す。基準版の `formal_plan.py::_proof_assessment`（3414 行から）は `aboveProductionLimit` の照会を重複なく数え、`_verify_proof_run`（4201 行付近）は申告された超過が製品上限を上回ると照合する。`_rows`（693 行から）は証明交換が完了し P1 の候補がなく、他の一致の条件も満たせば超過のある行を `matched` に数える。`_counts`（664 行から）は比較区分を集計する。J-K10-8 の決定はこの判定を保ち、S10 と .08 の結果で超過のある行を別掲する。超過の有無、採用の有無、倍率 1 での終端を分け、倍率 1 が未検査なら比較用の上限だけで受理できたとは断定しない。失った証明・拒否された証明書・任意の義務の停止は既存の判定と生の証拠を保つ。変更後の `results.json` の概要だけを承認の理由としない。 V10 が読む欄は [S11](signatures.md#比較の入口最終読者)。検査は一回の受け入れに向けて行い、変更で無効になった部分・失敗または未到達の部分だけを、もう一度の承認済み割り当てで閉じる。

### 旧 Rust の採取の見込み

旧 Rust の全件採取は F-CLOSE の割り当てに入れない。P1 の母集団は現行 Rust の全受理行であり、旧版の採否は前処理または解き手の変更による新受理を報告する場合にだけ使う。

J-K10-10 のため、候補の入力鍵と条件を列挙し、除外の理由と件数を残す。N1 は明示属性または非既定の継承値を持つ本体を依存も含めて抽出する。設定と属性が同じでも本体の到達範囲を確認できなければ候補から外さない。E-fix2 は前提由来の正規化後の線形の選言を対象とし、ソースに `or` がないだけでは除かない。`<>` や正規化で作る選言を含め、判定できない入力は候補に残す。各版で関係状態が一致する既存の採取を先に引く。

取りまとめは利用可能な実行ファイルで、軽い入力と遅い既知の入力を含む数十件以下を選び、版の起動、入力一件の検査、報告保存を分けて測る。試行全体は 10 分以内で打ち切る。ビルドや実行ファイルの配置が済んでいなければ、その待ちを別に見積もり、試行内に長いビルドを足さない。版・条件・入力群ごとに残り件数を数え、試行の中央値と遅い側の実測値を件数に掛け、起動・準備・転送・結合の時間を足す。打切りや代表入力不足で上端を出せなければ不明とする。既存結果で賄う数、追加の実行数、機械と待ち、残る未比較を示して設計者に諮る。同意前に旧版の追加本番を始めない。
