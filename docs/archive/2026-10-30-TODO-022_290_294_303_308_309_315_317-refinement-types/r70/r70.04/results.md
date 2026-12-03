# R70.04 の結果

作業枝は `m014/r70.04`、B_WORK は `4e67bd7346c6b87752cd59f51007bb63d39144fd`。開始時に枝と基準が一致し、差分がないことを確認した。git への書き込みは行っていない。

S09 の `EntrySpec` に、読むパスと表示名に加え、元の指定 `requested` とその形 `form` を保持する。ディレクトリを指定した場合は、そのパスを `root` にも保持する。同じ `main.bnt` を直接指定した場合は `SingleFile` である。読み込みの設定や依存を `form` で選ぶ処理はまだ追加していない。

## 変更と署名

| ファイル（`crates/benitoite/` から） | 構築箇所 | 元の指定と根の扱い |
|---|---:|---|
| `src/modules/mod.rs` | — | S09 どおり公開の `EntryForm::{SingleFile, Project}` と `EntrySpec::{requested, form}` を追加した。パスは `PathBuf` で保持する。両型の `Clone`・`Debug`・`PartialEq`・`Eq` と `EntryForm` の `Copy` を定義した |
| `src/pipeline.rs` | 2 | `entry_spec` の署名を維持した。ディレクトリ指定の `requested` と `root` は指定の綴りのまま、`path` は `main.bnt` を補ったパスである。ファイル指定では `requested` と `path` は同じで、根は従来どおり親である。既存のメモリ API は最初の名前を `requested`、仮想の `/root` を根とし、単体として記録する |
| `src/cli/tools/test_runner/mod.rs` | 1 | ディレクトリから収集したファイルごとに、収集元の指定を `requested` と根に保持する。ファイルの直接指定は従来どおり `entry_spec` に渡す |
| `src/cli/tools/doc_examples/input.rs` | 1 | 仮入力では読むパスと表示名だけを差し替え、元の `requested`・`form`・根を保持する |
| `src/cli/tools/package/mod.rs` | 1 | 編集対象の指定と、従来どおり正規化した根を分ける。ディレクトリ・`package.bnt`・`main.bnt` は編集時に `Project` とする。設定だけの編集でも、仮の読み込み先を元の指定にはしない。任意ファイルの分類と編集時の拒否条件は別に扱い、拒否条件は変更していない |
| `examples/derive_inventory/mod.rs` | 1 | `--root` の綴りを `requested` とし、根は従来どおり正規化する。各ターゲットのソースを読む仮入口は `Project` とする |
| `src/modules/{memfs,tests,hash}.rs` | 9 | テストのメモリ入力は、入口設定・依存・ハッシュを検査する場合だけ明示的に `Project` とする。独立した入力、実ファイルと表示名の対照、`package.bnt` の直接指定は単体のままとする |
| `src/external/tests.rs` | 3 | 依存の宣言を読むケースは `Project` とする。パスの完全一致・根との比較・同じコンポーネントの共有を直接検査するケースは単体とする |
| `src/runtime/run.rs` | 9 | 実行時の起点を確かめる既存の単体入力に元パスを加えた。リンクの指定とリンク先の直接指定を区別し、実ファイルの親を根にした。実行時の起点を決めるコードは変更していない |
| `tests/{declarations,property_library}.rs`、`tests/desugar_export/at_entry.rs` | 3 | 宣言収集・標準の契約・固定入力を読む補助に単体の形を加えた。固定入力では比較の出力先でなく、元の入力名を使う |
| 計 | 30 | [直接構築の移行表](../inventory.md#直接構築-30-箇所の移行表)と照合した |

S03〜S07 と S20 の既存の名前、型、公開範囲、構成子、欄は変更していない。S08 は .05 と .13 の割り当てどおり未実装である。メモリの公開 project API、診断コード表、ゴールデンの期待も変更していない。

## テストの作成時の関門

- 守る観測は、公開の `pipeline::entry_spec` が同じ読み込み先に対しても、指定の形と元のパスを区別し、ディレクトリ指定の根をその綴りのまま返すことである。`entry_spec_retains_requested_form_and_root` は実ディレクトリとその `main.bnt` を指定する。末尾が `.` のディレクトリも同じ試験で照合する。
- ディレクトリ指定を `main.bnt` で上書きする、直接指定した `main.bnt` を `Project` とみなす、根から末尾の `.` を取り除く、のいずれでも失敗する。基準版には新しい欄がなかったため、実装前は同じ試験で `path` と `root` の一致を確認したうえで、二つの結果全体を区別できるかを確かめた。両方が等しいという理由で失敗した。実装後は `form`・`requested`・`root` の期待を個別に照合した。
- 既存の CLI・読み込みの試験は、補った入口や診断を確かめるが、同じ読み込み先の二つの指定が別の値として保持されることは確かめていない。
- 一時ディレクトリの既存の補助を使い、公開の入口を呼ぶ。本番に試験用の差し込み口を置いていない。既存テストの期待や件数を減らしていない。Rust の本番は 62 行追加・22 行削除、テストは 181 行追加・47 行削除である。

## 省略と不変条件

| 差分で確かめた箇所 | 入力の分類と扱い |
|---|---|
| `entry_spec` の `filter` と `unwrap_or(Path::new("."))` | 従来の親の扱いを単体の分岐に移した。空の親パスまたは親なしを `.` で表す。ファイルや設定を読めなかった結果を置き換える処理ではない。不在のファイルは読み込みで E0101、`main.bnt` のないディレクトリは従来の `EntryError::NoMainFile` で報告する |
| `memory_entry` と `modules::memfs` の `first().map_or(...)` | 最初の要素が存在しないときだけ従来の仮名 `main.bnt` を使う。ソースを追加する処理ではないため、空入力では読み込みが E0101 を返す |
| `package::project` の省略引数・親・仮入口 | 引数の省略時は作業ディレクトリを元の指定とする。既存の `target.parent().unwrap_or(...)` は親パスの補いであり、正規化や読み込みに失敗すれば従来の診断を返す。仮入口は設定だけを編集できる場合の読み込み先で、元の対象は別に保持する |
| `select_test_entries` の既存の `strip_prefix(...).unwrap_or(...)` | 収集後の表示名を作る処理を変えていない。収集元を `requested`・`root` として保持するので、この表示処理で指定元を捨てない |
| `derive_inventory` の根の正規化 | 正規化前の `--root` を保持する。正規化失敗は従来どおり `?` で返す。入力の読めない状態を仮の根で補わない |

新たな `=> true`・`continue`・`filter_map` はない。新たな `unwrap` は一時ファイルの準備と、試験で必要な入口を得られなければ失敗させる場合に限る。設定と依存の読み込みやハッシュ照合を `form` で変える分岐はない。

## 検査

Cargo は既定の機能を使い、依存はローカルのキャッシュから取得した（`CARGO_NET_OFFLINE=true`）。各コマンドの上限は 20 分で、上限に達したものはない。最大常駐量は未取得（計画上の非採取）。

| コマンド | 終了・結果 | 外側の時間 |
|---|---|---:|
| `git rev-parse HEAD`、`git branch --show-current`、`git status --short` | 0。基準と枝は指定どおりで、開始時の差分なし | 各 1 秒未満 |
| `cargo test -p benitoite --lib entry_spec_retains_requested_form_and_root`（実装前） | 101。1 件失敗。両方の `EntrySpec` が等しく、元の指定を区別できなかった | 99.59 秒 |
| `cargo test -p benitoite --lib entry_spec_retains_requested_form_and_root`（実装後） | 0。1 件成功。末尾の `.` を含む指定でも、形・元のパス・根を照合した | 37.98 秒 |
| `cargo test -p benitoite --lib modules::` | 0。45 件成功。読み込み、ハッシュ、設定の診断と位置を含む | 2.19 秒 |
| `cargo test -p benitoite --lib external::tests::` | 0。34 件成功。単体と依存のコンポーネントの読み込みを含む | 7.48 秒 |
| `cargo test -p benitoite --lib runtime::run::tests::` | 0。26 件成功。リンク先の親と実行時の起点を含む | 1.16 秒 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットをビルドした | 59.40 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。examples と統合テストを含む全読者を検査した | 40.80 秒 |
| `cargo fmt --all -- --check` | 0。書式の差分なし | 4.37 秒 |
| `cargo run -p benitoite --example gen_skill`、続けて `git status --short --branch --untracked-files=all` | 0。診断・文法・標準ライブラリの参照文書と埋め込みのコードを再生成した。生成物の差分なし | 0.67 秒、0.41 秒 |
| `target/debug/benitoite check --report=json <指定>`（一時ディレクトリでの比較） | 比較全体が終了 0。次段落の 4 対で読み込み結果が一致した | 3.84 秒 |
| `cargo test -p benitoite --test cli_process --test test_command --test golden --test spec_examples --test skill_docs --test package_command --test declarations --test property_library --test desugar_export -- --list` | 0。下表の成功・失敗・既存 ignored の合計と、列挙された件数がターゲットごとに一致した | 13.53 秒 |
| `cargo test -p benitoite --test cli_process --test test_command --test golden --test spec_examples --test skill_docs --test package_command --test declarations --test property_library --test desugar_export --no-fail-fast` | 101。ゴールデンの通信 10 ケースのみ不一致。対象 9 個はすべて実行した | 171.81 秒 |
| `BENITOITE_GOLDEN_FILTER=packages/ cargo test -p benitoite --test golden golden_suite -- --nocapture` | 0。50 ケース成功。差分比較 17 件・検査時のコア IR 7 件が一致し、49 件で整形の性質を検査した | 23.68 秒 |
| `git diff --check`、`git status --short --branch --untracked-files=all` | 0。空白の誤りなし。差分は表に挙げた Rust の 14 ファイルと本記録のみ | 各 1 秒未満 |

初回の `cargo fmt --all` では `test_runner` の型の取り込みを構造体の欄に誤って置いたため、構文エラーになった。取り込みを直してから整形をやり直し、上記の検査を実行した。

実 CLI の比較では、一時ディレクトリの `project/main.bnt` から `Dep.Value` を import し、入口の `package.bnt` に `dependency Dep`（`path "dep"`）と `limits` の `proof-steps` を置いた。依存の設定に `language "0.0.13"` と `package Library` を置き、`dep/Value.bnt` に公開関数を置いた。`project` と `project/.` を指定した場合を、それぞれ `main.bnt` の直接指定と比較した。値が `"1"` のときは両入口とも終了 0 で、入口と依存の設定および依存の本体がソース表に入った。値が `"0"` のときは両入口とも終了 2、E0930 の主位置は入口の設定の 5 行 13 列であった。元の指定と根の綴りを示す欄を除き、各対で報告全体が一致した。

| 統合ターゲット | 成功 | 失敗 | 既存の ignored |
|---|---:|---:|---:|
| `cli_process` | 63 | 0 | 0 |
| `declarations` | 37 | 0 | 1 |
| `desugar_export` | 107 | 0 | 4 |
| `golden` | 1 | 1 | 0 |
| `package_command` | 16 | 0 | 0 |
| `property_library` | 21 | 0 | 2 |
| `skill_docs` | 8 | 0 | 0 |
| `spec_examples` | 7 | 0 | 0 |
| `test_command` | 52 | 0 | 0 |

ゴールデンの対象は 940 ケースで、下記の 10 ケース以外に不一致はなかった。参照インタプリタとの比較は 296 件、検査時のコア IR の比較は 83 件が一致した。整形の性質は 755 件を検査した。統合実行の出力は 38,412 バイト、SHA-256 は `4ed520f089241775b8a5d445fea50177c4bfdd3a9e16264b7b2a9aca28dd8ef2` である。

通信の不一致は `testdata/network/` の `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt`。Direct・Request とも `Operation not permitted (os error 1)` で失敗し、[基準前の既知の失敗](../r70.02/results.md)と入力名が一致した。期待値と実行対象は変更していない。`runtime::io::http::tests` の[既知の 6 件](../../r60/r60.f1/results.md)は局所の対象外であり、実行していない。


## 計画との差と申し送り

- 実装範囲にずれはない。指定の統合テストに[検査表](../checks.md#作業末の既定-lib統合lint-と群の-short)の .04 にある `package_command`・`declarations`・`property_library`・`desugar_export` を加えた。`--no-fail-fast` は通信の制約でゴールデンが失敗しても残りのターゲットを実行するために指定した。既定の lib 全件と作業末の `work` は取りまとめが別機で実行する。
- .05 が受け取る上限の入力は従来どおり `LoadOutput.limits` であり、読み込み失敗を設定なしと扱わない。上限の選択と適用の証拠はまだない。.06 は `EntryForm` と根を使い、単体と project で設定・依存の読み込みを分ける。現時点の両入口の比較は、その切り替え前の対照である。
- ディレクトリ収集・編集・文書例の元の指定は保存したが、読み込みや実行時の起点への接続は後続単位の割り当てどおりである。明示のメモリ project の公開入口はこの単位では追加していない。診断コード表、`.diag.json`、Skill の生成物に差分はない。

## 取りまとめの作業末の検査

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 作業末の work（mpgz690edgew、`4a656ff9c`） | `bash scripts/check.sh --level work --base 4e67bd7346c6b87752cd59f51007bb63d39144fd` | 0（fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally。試験は計 2,891 件成功、失敗 0） | 866 秒 |
