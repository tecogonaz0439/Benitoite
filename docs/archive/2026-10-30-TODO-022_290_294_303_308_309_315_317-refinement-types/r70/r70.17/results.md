# R70.17 の結果

基準 B_WORK は `b9cf874efae821338dfae4a609b94e563f6eccdc`、作業枝は `m014/r70.17` である。開始時に作業木の差分はなかった。[起動単位](../units.md#群-c--証明の予算と検査報告)、[署名](../signatures.md)の S11・S20〜S24、[設計者の決定](../detail.md#5-設計者の判断)の J-R70-13・J-R70-15 に従った。git の書き込みは行っていない。

## 変更と署名の対応

| ファイル（`crates/benitoite/` 以下） | 変更 |
|---|---|
| `src/cli/check_report.rs`、`src/cli/tools/test_runner/check_report.rs` | S21・S22、J-R70-15。選択した各 Target に `entryForm`・`rootSource` を組で置く。二欄は `EntrySpec.form` から共通の対応で決める。同じパスが明示指定と収集で選ばれても、`requestIndex`・`entry`・`root` は元の指定と解決結果のままとする。使用法の誤りには選択済み Target を作らない。 |
| `src/cli/tools/test_runner/docs.rs`、`src/cli/tools/test_runner/docs/prepare.rs` | S11・S35。元の入口と文書例で検証済みの `TestCheck` を共有する。各例の検査要求に同じ `LimitOverrides` の参照を一度だけ渡し、run の例だけ `require_main` を立てる。設定は従来どおり、元の入口で観測した写しを使う。 |
| `tests/cli_process.rs` | 成功・検査の失敗・内部エラーの既存の JSON 全体比較に新しい二欄を加えた。使用法の誤りの期待は変えていない。 |
| `tests/cli_process/{test_reports,limit_reports}.rs` | 混在する要求を一度に実 CLI へ渡し、版 1 の Target ごとの上限・診断・順序を確認する。既存の run/check の対照と同じ証明の入力を使う。 |
| `tests/test_command.rs` | 版 2 の任意欄と従来の欄の省略を確認する。元の入口と例で CLI による証明上限の上書きが一致することを、受理・拒否と元位置で確かめる。 |

S03〜S08・S20 の既存の名前、型、公開範囲、構成子、欄に不一致はなく、変更していない。S11 の型と共通の検査入口はそのまま使った。`test_runner/mod.rs` の `TestCheck` と版 1 の `CheckResult.limits` の受け渡しは基準版で接続済みなので、選択を追加しなかった。S23 の四上限と S24 の証明集計は既存の直列化を使う。報告の版番号、既存の欄の型、診断コード表、共有の診断期待は変更していない。S20 の実行への適用は群 D の担当である。

## test-audit の作成時の関門

| 持ち主と試験 | 守る観測と失敗する退行 | 既存の試験で届かなかった理由 |
|---|---|---|
| 実 CLI の `test_check_limits_are_per_target` | 低い上限の project は E0475 でも解決済みの四上限を保持し、読めない設定の project は E0101 と両方の上限欄の null を返す。後続には独立した project の値または既定値を返す。同じファイルが収集と明示で異なる指定番号・入口の形・根の由来・根になる。四上限の指定と統計は明示すれば拒否する。一つの値を全 Target で再利用する、拒否済みの既知値を捨てる、読めない設定を不在にする、失敗後の処理を打ち切る、形をパスから推定する変更で失敗する。 | 従来の実 CLI の報告試験は単体の入力だけで、設定の選択が入口間で混ざるかを見ていなかった。収集の試験は元パスと根と関数を見ていたが、報告の形の二欄と Target ごとの上限を合わせて照合していなかった。 |
| 実 CLI の既存の main 報告の全体比較 | 既存の受理・診断・状態・終了を保ちながら、選択済みの入口の形を成功・拒否・内部エラーでも報告する。 | 使い方の誤りには Target がなく、また test の Target の試験は main の報告をすべては通らない。既存の全体比較に二欄を足し、試験を増やしていない。 |
| CLI 境界の `doc_check_uses_the_same_proof_override_as_its_entry` | 設定が 1 の project では元の入口と例の両方が拒否される。CLI の 3000 を渡せば両方通り、同じファイルの単体指定は隣接設定を使わない。例の E0475 の主位置は元コメントに対応し、形の二欄は Target にだけある。旧三欄は省略される。元の入口だけに CLI を渡す、元の設定の写しを使わない、版 2 に上限欄を漏らす変更で失敗する。 | 元位置・設定の写しを検査する既存の文書例は関数属性と依存を使っており、元の入口と例で CLI 上限が食い違っても検出しなかった。 |

一時ディレクトリ、実ファイル、既存の CLI 入口と出力捕捉を使った。試験専用の公開 API、フラグ、差し込み口は加えていない。試験の削除・無効化はない。

## 省略と失敗の扱い

| 箇所 | 分類と扱い |
|---|---|
| 報告の二欄 | `EntryForm` の二つの構成子を全列挙する。設定が不正・未読でも、選択済みの入口の形と根は既知である。未選択の使用法の誤りは既存の `usageError` と終了 2 のままで、二欄を置く Target はない。 |
| 版 1 の `limits.as_ref().map_or(Value::Null, limits_value)`（既存） | `Some` は読み込み成功時に選択した値で、後段の拒否でも保持する。設定の不在が確認できたときは処理系が正規に既定値を選択する。読み込みの失敗や未着手を `None` で区別し、null と診断または中止の状態を残す。旧 `for_test_check` は基準版ですでに廃止されている。 |
| 版 2 の三欄 | `contracts`・`proofSteps`・`limits` は版 2 の契約として省略する。例が拒否されたときは既存の診断、完了状態と元位置を保つ。 |
| 文書例の `check.request(false)` | `false` は設定の写しを再採取しない指定であり、CLI の値は省かない。元の設定の読み込みに失敗したときは既存の元診断を使う。未観測の依存設定が必要な例は E0933 とし、写しの欠落を空設定へ置き換えない。 |

変更した本番の行に `unwrap`・`unwrap_or`・`expect`・添字・数値の `as`・`=> true`・`continue`・`filter_map` はない。版 2 のソース ID の収集、Target が未着手のときの状態、文書例の先頭設定を写す範囲の既存処理は変更していない。試験内の `unwrap`・添字は、期待した報告の欠落を失敗として検出するために使う。

## 局所の検査

Cargo のビルドと試験は既定の機能で、依存の取得を避けるため `--offline` を付けた。時間は外側の実時間である。最大常駐量は未取得（計画上の非採取）。

| コマンド | 終了と出力の要約 | 実時間 |
|---|---|---:|
| `git rev-parse HEAD`、`git branch --show-current`、`git status --short` | 0。基準と枝名は指定どおり、開始時の差分はなし | 各 1 秒未満 |
| `cargo test -p benitoite --test cli_process --test test_command --no-fail-fast -- test_check_limits_are_per_target`（本体の変更前） | 101。読み込みと上限は期待どおりだが、収集した Target の `entryForm` が欠け、期待の `project` と一致しなかった。 | 69.51 秒 |
| `cargo test -p benitoite --test test_command doc_check_uses_the_same_proof_override_as_its_entry`（本体の変更前） | 101。CLI の 3000 で元の入口は通ったが、例は設定の 1 で E0475 となり、終了 0 の期待に対して 2 だった。 | 0.23 秒 |
| `cargo test -p benitoite --test cli_process --test test_command --no-fail-fast -- test_check_limits_are_per_target doc_check_uses_the_same_proof_override_as_its_entry`（実装後） | 0。二つの退行試験が成功した。 | 10.37 秒 |
| `cargo run -p benitoite --example gen_skill`、続けて `git --no-optional-locks status --short --branch --untracked-files=all` | 0。診断・文法・標準ライブラリの生成文書と同梱一覧に差分なし。 | 0.78 秒、0.38 秒 |
| `cargo test -p benitoite --lib -- proof_steps resolved_limits_preserve_source_when_values_are_equal` | 0。上限の出どころ、CLI の変換、証明集計の関係試験 11 件成功。 | 46.29 秒 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットのビルド成功。期待の更新後も確認した。 | 32.99 秒、0.14 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。警告なし。期待の更新後も確認した。 | 38.08 秒、0.58 秒 |
| `cargo fmt --all -- --check` | 0。整形差なし。期待の更新後も確認した。 | 4.31 秒、9.80 秒 |
| `cargo test -p benitoite "${T[@]}" -- --list` | 0。12 ターゲット、登録 323 件。 | 9.56 秒 |
| `cargo test -p benitoite "${T[@]}" --no-fail-fast` | 101。12 ターゲットを実行し、308 件成功・9 件失敗・既存の ignored が 6 件。失敗には期待の更新前の main 報告 7 件と通信制約の 2 件が含まれる。 | 167.40 秒 |
| `cargo test -p benitoite --test cli_process`（報告の期待の更新後） | 0。更新した既存試験を含む 68 件すべて成功。 | 21.65 秒 |
| `git --no-optional-locks diff --check` | 0。空白の誤りなし。 | 1 秒未満 |

`gen_skill` が書き出した `skill/references/diagnostics.md` は前後とも 139,788 バイト、SHA-256 は `185bb25404f80d5bd52ebeba094a5bb3d6f3b3d21983b3c4f7b976034976face` であった。診断の表の変更は R70.16 であり、この単位には新旧の共有診断期待の差分がない。

### 統合試験の内訳

統合試験は次の 12 ターゲットを一度列挙し、`--no-fail-fast` で実行した。検査表の .17 にある `stdlib_doc_examples` を、依頼の 11 ターゲットに追加した。初回の `cli_process` では、成功・拒否の主報告と内部エラーを全体比較する既存試験 7 件が、新しい二欄だけを期待に含めていなかったため失敗した。全体比較を残し、選択した形に応じた二欄だけを期待に加えて `cli_process` を再試験した。他の試験に対する入力・期待の変更はない。

```sh
T=(--test cli_process --test test_command --test package_command
   --test reference_examples --test skill_examples --test declarations
   --test desugar_export --test coverage_export --test golden --test spec_examples
   --test skill_docs --test stdlib_doc_examples)
```

| ターゲット | 成功 | 失敗 | 既存の ignored |
|---|---:|---:|---:|
| `cli_process`（再試験） | 68 | 0 | 0 |
| `coverage_export` | 5 | 0 | 1 |
| `declarations` | 37 | 0 | 1 |
| `desugar_export` | 108 | 0 | 4 |
| `golden` | 1 | 1 | 0 |
| `package_command` | 20 | 0 | 0 |
| `reference_examples` | 1 | 0 | 0 |
| `skill_docs` | 8 | 0 | 0 |
| `skill_examples` | 3 | 1 | 0 |
| `spec_examples` | 7 | 0 | 0 |
| `stdlib_doc_examples` | 1 | 0 | 0 |
| `test_command` | 56 | 0 | 0 |
| 合計 | 315 | 2 | 6 |

再試験後に残った失敗は [R70.16](../r70.16/results.md#検査) と同じ通信入力である。いずれもソケット操作が `Operation not permitted (os error 1)` で拒否された。試験の実行条件は変更していない。初回の統合検査の出力は 222,500 バイト、SHA-256 は `19bfc72eff5f0d61903979415c8828ffa769d679539c09a782b5ce495c7dd727` である。

- `golden::golden_suite` は 940 ケースを実行した。失敗は `testdata/network/` の `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt` の 10 入力（Direct・Request の両方）だけである。参照インタプリタとの比較 296 件と check のコア IR 比較 83 件は一致した。
- `skill_examples::code_examples_in_hand_written_documents_behave_as_written` は全 63 例のうち、`skill/references/idioms.md:505` の `Http.listen` の例だけが失敗した。
- `runtime::io::http::tests` の既知の 6 件は lib の絞り込み外であり、実行していない。

### 基準版との実 CLI の比較

変更前後の実行ファイルを同じ一時入力で起動し、終了状態・空の標準エラー・報告全体を比較した（Python 3、1.45 秒、終了 0）。各呼び出しには `--report=json` を指定した。入力は `tests/cli_process/limit_reports.rs` の `SHIFT` を `low/main.bnt`・`low/nested/Copy.bnt`・`unreadable/main.bnt`・`absent/main.bnt` に配置し、`low/nested/Doc.bnt` には check の文書例と元の本文の両方に同じ `SHIFT` を置いた。`low/package.bnt` の設定は `proof-steps "1"`・`wasm-fuel "7"` とし、`unreadable/package.bnt` はディレクトリ、`absent` には設定を作らず、`syntax.bnt` には `function broken(` を置いた。

| 呼び出し（`--report=json` は省略） | 前後の終了 |
|---|---:|
| `check low`、`check low/nested/Copy.bnt`、`check missing`、`check syntax.bnt`、`check --bad low` | 2、0、2、2、2 |
| `test --check low unreadable low/nested/Copy.bnt absent syntax.bnt` | 2 |
| `test --check --wasm-fuel=7 low` | 2 |
| `test --doc --check low low/nested/Doc.bnt unreadable absent` | 2 |
| `test --doc --check --proof-steps=1 low` | 2 |

実行の比較には `subprocess.run` で取り込んだ終了状態と入出力を使い、JSON をデコードした後、変更後の各 Target からだけ `entryForm` と `rootSource` を取り除いた。上書きなし等の 8 件は残りの全欄が一致した。初回（2.41 秒、終了 1）は、最後の同値の明示上書きで例の E0475 の注記が入口設定由来から CLI 由来へ変わることを全欄比較で検出した。次の比較では、その差が通常診断と例の診断の各一箇所に限られ、符号・主位置・ほかの欄と終了は同じであることを確認した。

## 群 C でつないだもの

| 単位 | 接続と境界 |
|---|---|
| [.12](../r70.12/results.md) | run・check・test の `--proof-steps` を同じ変換で検証し、CLI の指定を `CheckRequest.limits` へ渡した。 |
| [.13](../r70.13/results.md) | 本体の所属から証明予算を選び、篩の義務と合流に同じ値を渡した。入口は CLI・入口設定・既定の順、依存は依存自身の設定・CLI・既定の順である。標準本体は製品既定値を使う。関数属性は当該本体だけに重ね、呼出し先の所属を呼出し元の予算に使わない。 |
| [.14](../r70.14/results.md) | 欄の関係を構築する前処理の予算を `FIELD_RELATION_BUILD_STEPS` に分けた。葉の証明上限を変えても、この値や既存の Scope・区間等の上限は変わらない。 |
| [.15](../r70.15/results.md) | 採用した葉と、採らなかった経路や再試行も含む全問い合わせの手数を別々に記録した。計測時だけ問い合わせ内訳を保持し、選択結果や一回ごとの予算は変えない。 |
| [.16](../r70.16/results.md) | `check` の `proofSteps` には採用した葉の会計と全問い合わせの `work` を別欄で示す。依存の設定 ID を同じ別名で示し、型検査前は null とする。計測時だけ内訳を出す。 |
| .17 | 版 1 の各 Target の上限は元の入口の検査結果だけから得る。run・check・test で入口ごとの証明上限が一致することを確かめた。文書例にも同じ CLI 指定を渡し、版 2 の旧欄の省略を保った。 |

本作業は O107・O112 の元指定と根の区別、O145〜O147 の証明上限の CLI 伝達、O152・O153 の非実行報告のうち、この単位の test と doc の対照を受け持つ。四上限の実行時の強制、実行前確認、候補版の検査を済ませた証拠にはならない。

## 群 D と段末への申し送り

| 残る作業 | 担当と見込み |
|---|---|
| 群 C の取り込み、既定 lib 全件・関連統合・lint 等の work、独立レビューと処置、性能 short | 取りまとめ（work の計画上の参考は 5〜18 分、ビルド済みの short は 15 分以内）、Claude（レビューと処置は不明）。 |
| 実行する run・test だけで起点の登録を受け付け、実行側で一組の値を固定し、準備失敗時は VM を起動しない | 群 D の .18・.19。見込みは [起動単位](../units.md#群-d--固定する起点と実行前の確認)の各行。 |
| run・test・doc の VM/外部実行へ、明示 CLI の四上限と解決済みの実行四上限を接続し、実行で強制されたことを確かめる | 群 D の .20。非実行の `limits` は選択値であって、現時点で適用を示さない。 |
| 実行に使う上限と固定した起点から、明示指定時だけ実行前確認を出す。test/doc の混在する上限を一つの統計にせず、同値の場合だけ旧欄を保つ | 群 D の .21・.22。準備と許可の照合を通った対象の値を使う。既存の overrides は CLI 明示の真偽を表す。 |
| 暗黙実行・シェバン・旧入出力の対照、依存付き Wasm 測定の project 化 | 群 D の .23・.27。 |
| 06-01 の既定値と書かれた箇所を、入口ごとの選択、解決前の null、`entryForm`・`rootSource`、版 2 の省略に合わせる。段末の実行・報告・文書と候補版を照合する | D10・V10 と取りまとめ、設計者（見込み不明）。J-R70-13 に従い、群は開発用の統合枝までとし、段末に実行適用まで確かめてから `san_benito` へ入れる。 |
| K10 の F4 で `proof-steps` の設定を持つ入力を書き出す場合は `check_*` の経路を使う | K10（見込み不明）。`tests/desugar_export/interval*.rs` の現在の低水準の入口は設定表を受け取らず、依存を含む全本体が継承する値を製品既定値とする。関数属性による上書きは残る。現在の入力には設定がないが、設定を追加した対照の証拠にはならない。 |
| 製品既定値を変更するときは、その直接の読者と固定の前処理を再照合する | R70.25 と K10（見込みは起動単位を参照）。`pipeline.rs` の入口の選択と標準本体、`typeck/context.rs` の低水準の入口、`pipeline/proof_steps.rs` の集計初期値、`cli/formal_check.rs` の `production_steps` と比較出力の `proof.steps` が直接の読者である。形式検査の二箇所は既定値の変更とともに比較に使う値も変わる。固定した値・スロット・枝の前処理は既定値に追随させない。 |

実装範囲の変更はない。局所の統合試験には検査表の `stdlib_doc_examples` を加え、失敗しても残りを実行する指定を使った。Rust の変更は本番で 34 行追加・17 行削除、試験で 314 行追加・4 行削除である。20 分に達したコマンドはない。既定 lib 全件、作業末の work、独立レビュー、性能 short はこの手元の検査に含めていない。
