# R70.23 暗黙の run とシェバンの実行の形

作業枝は `m014/r70.23`、基準 B_WORK は `35b8818effbfe34478a6f5c7a04f183f404c57c6`（R70.22）である。着手時に HEAD・枝・差分なしを確認した。Git は読み取りにだけ使った。

基準版の実行入口は、すでにパスの種類から単体とプロジェクトを選んでいた。この選択を変えず、ファイルの直接指定・暗黙の run・OS によるシェバン実行を、同じ入力のディレクトリ指定と実 CLI で対照した。単体では設定と依存を読まず、隣に不正な設定があっても警告しない。プロジェクトの設定が有効なときは報告に設定由来の値が出て、不正なときは設定の値の位置で拒否する。

## 変更と署名の対応

表のパスは `crates/benitoite/` からの相対パスである。

| ファイル | 変更と対応 |
|---|---|
| `src/cli/mod.rs` | `--help` に、ファイル指定は省略形・シェバンも単体で設定・依存を使わず、必要ならプロジェクトのディレクトリを指定することを記した。D47・D52。S16 のオプション走査と実行入口は変更していない。 |
| `src/diag/codes.rs`、`skill/references/diagnostics.md` | S33。W0406 の修正案に、入口が root、作業ディレクトリが cwd を決めることを明記した。既存の「パターンに起点を書く」案内を保ち、root を上書きする引数は示さない。E0475 の参照文書用の説明では、パッケージ由来ならその設定を直すよう示し、設定を CLI で上書きする案を除いた。検査時の E0475 のひな型は変えていない。 |
| [`tests/cli_process.rs`](../../../../../crates/benitoite/tests/cli_process.rs) | S16・S25・S33 の実 CLI の対照を追加した。S25 の確認は明示時だけ標準エラー出力に版 1 を一行出す。D53・DET-R18 の起点と、非受理の引数を確認した。単体の依存は従来どおり S32 の E0932、主位置は `dependency` の語である。 |
| `tests/cli_process/scoped_diagnostics.rs`、`testdata/warnings/w0406-path-bases{,-denied}.{diag.json,text.stderr}` | W0406 の案内を JSON と文章の両方で確認する。通常の警告と `--deny-warnings` の拒否について、主位置・符号・分類・終了状態の期待は維持した。 |

S03〜S08・S20 の名前・型・公開範囲・構成子・欄は現物と照合し、変更していない。読み込み、上限の選択と実行への適用、確認の構造、VM とヒープには差分がない。D47〜D50 の入口と依存の規則も基準のままであり、この単位で受理・拒否、診断の符号、主位置、終了状態が変わる入力はない。

## テストの作成時の関門

| 試験 | 守る観測と想定する退行 | 既存の試験で届かない理由 |
|---|---|---|
| `implicit_run_and_shebang_remain_single_file` | 実 CLI で、隣に設定がない場合と有効・不正な設定がある場合を比較する。単体三形は不正な設定を読まず、ローカル import と相対ファイル読み取りが成功する。ディレクトリ指定は不正な設定を E0930 で断り、有効な設定では五上限を `entryPackage` と報告する。単体の依存を誤って読む、隣への警告を出す、cwd を入口の親に置き換える、root 上書きの引数を受け付ける退行を捕まえる。 | 旧 `cli_keeps_file_and_directory_entry_forms` はシェバン行を含むファイルを CLI に渡すが、OS から起動しない。既存のゴールデン `f18_implicit_shebang` はシェバンの字句と旧出力を保つが、OS 起動・設定・cwd の対照はない。 |
| `cli_process_contracts` のヘルプ | 実際の `--help` が、暗黙の run とシェバンも単体であることと、設定・依存が必要なときのディレクトリ指定を示す。CLI を使う人が旧案内から `run main.bnt` をプロジェクト指定と誤認する変更を捕まえる。 | 既存行は使い方の見出しとオプションを照合するが、入口を選ぶ説明までは照合しない。 |
| `path_base_warning_remains_when_run_observes_the_same_base` と W0406 のゴールデン | 明示するのはパターンの起点であり、対象に波括弧を書いたり CLI で root を上書きしたりしない。実 CLI は root と cwd が同じでも警告を出す。ゴールデンは通常と deny の出力を比較する。 | 既存の実 CLI の対照に案内の起点の説明を追加し、新しい試験には分けなかった。既存のゴールデンは、同じ出力境界の JSON と文章を引き続き検査する。 |

観測する境界は実プロセスの標準出力・標準エラー出力・終了状態である。シェバンは実行権限を付けたファイルを Rust の `Command` で直接起動し、`PATH` には Cargo が作った実行ファイルのディレクトリを設定した。シェルや処理系の代用品を挟まず、本番にテスト専用の入口や引数を加えていない。macOS arm64 ではシェバンの成功・E0932 の両方を実行できた。Unix 以外では OS 起動の二行だけがコンパイル対象外であり、同じ試験の明示・暗黙の CLI の対照は残る。

本番を変える前に、新規試験の実行形の契約は基準版で成立し、ヘルプに関する既存二試験の追加条件は、旧文言に必要な説明がないために失敗した。実行形の試験については、絶対パスの単体だけをプロジェクトと誤分類する変更を一時的に入れた。相対パスの明示・暗黙の対照を通過した後、OS が渡した絶対パスを受けたシェバンが隣の設定を読み、E0930・終了 2 になって失敗した。誤分類は戻し、最終版で成功を再確認した。

試験の削除・無効化はない。旧 `cli_keeps_file_and_directory_entry_forms` の不正値の設定に対する run の二行は新試験へ引き継ぎ、旧試験には非実行の check と、設定がディレクトリの場合の run の対照を残した。本番 Rust は 6 行追加・3 行削除、試験 Rust は 247 行追加・8 行削除である。

## 省略と不変条件

- 本番の変更は文言だけである。変更行に `unwrap_or`、`=> true`、`continue`、`filter_map`、`unwrap`、`expect`、添字、数値の `as` はない。試験の `unwrap` と添字は、ファイル・プロセス・UTF-8・JSON・必須欄の不成立を試験の失敗にするために使い、値を補わない。
- 単体で隣や祖先の設定が報告に現れないのは、設定を読んで失敗を捨てるからではない。設定を読む入口に入らないことと、依存宣言を E0932 で拒否することを別に照合した。ディレクトリ指定で設定が不在ならプロジェクトのまま既定値を選ぶ。設定が存在して値が不正なら E0930 で拒否し、読取り不能の場合は既存の E0101 を保つ。
- 確認の無指定では S25 の確認行を出さない。この場合も実行出力の一致と標準エラー出力が空であることを照合した。確認の明示時は、標準エラー出力全体を単一の JSON として読み、隣の設定への警告が混じれば失敗とした。
- `--root` と `--project-root` は入口より前の CLI オプションの位置で、符号を持たない二行の使用法の誤り・終了 2 とした。run のパスより後はスクリプトの引数という S16 の既存規則を変えていない。

## 診断の期待の照合

期待ファイルは W0406 の案内への一文追加だけが差分である。基準から読み出したバイト列と比較し、新しい三箇所からその一文だけを除くと元と一致することを全四ファイルで確かめた。三つの主位置は順に `[324,337)`、`[417,432)`、`[522,530)`。通常は `warning`、deny は `error` に分類される。期待の一括更新は行っていない。

| 比較キー | パス | 操作 | 旧 bytes | 旧 SHA-256 | 新 bytes | 新 SHA-256 | 判定・符号・位置・終了の新旧 | 承認元 |
|---|---|---|---:|---|---:|---|---|---|
| `golden / testdata/warnings/w0406-path-bases / program / null` | `crates/benitoite/testdata/warnings/w0406-path-bases.diag.json` | M | 2765 | `fd7319a9257e6e3956b8e523582e75a50940b1a41ffff46a9c70fd45223e48ab` | 2960 | `4e331ebab5968c5e38b999555ed0a4314614fbaa28922ef2ba289f669b60bb75` | 旧新とも受理・W0406 3 件・上記三位置・終了 0 | [R70.23](../units.md#群-d--固定する起点と実行前の確認)・[S33](../signatures.md#診断)・D53/DET-R18 |
| `golden / testdata/warnings/w0406-path-bases / program / null` | `crates/benitoite/testdata/warnings/w0406-path-bases.text.stderr` | M | 2617 | `7915c8c5e617faf55684e3e7397424b7414f21c8bcc4982f74a91bbf69a65fa0` | 2812 | `5ce2ff8dc7b9b1f457ccb1fbc64281ab5fb33029d193c4d74943007dbc419fb7` | 旧新とも受理・W0406 3 件・上記三位置・終了 0 | 同上 |
| `golden / testdata/warnings/w0406-path-bases-denied / program / null` | `crates/benitoite/testdata/warnings/w0406-path-bases-denied.diag.json` | M | 2961 | `edf559b5c68a9ec5b03946e31aad2357959fcf09950700a62b21ca52399fb3a0` | 3156 | `f4e301728f38a7fbffd4229cacdce216c2ea8c332fbf76dca674d5fb84682da9` | 旧新とも拒否・W0406 3 件・上記三位置・終了 2 | 同上 |
| `golden / testdata/warnings/w0406-path-bases-denied / program / null` | `crates/benitoite/testdata/warnings/w0406-path-bases-denied.text.stderr` | M | 2885 | `4729f079bdf1a26a8a2b2d24214c3bb95a8995a853523917dcefb0b82549c210` | 3080 | `50495396491f2f5f00e76af1b1a60a067fd5e94ac9054e3791f5cd7dd797ecc6` | 旧新とも拒否・W0406 3 件・上記三位置・終了 2 | 同上 |

## 局所の検査

macOS arm64、Rust・Cargo 1.98.1、既定の機能で実行した。Cargo は `CARGO_NET_OFFLINE=true` とした。時間は各コマンドの実時間である。最大常駐量は未取得（計画上の非採取）。

| コマンド | 終了と結果 | 時間 |
|---|---|---:|
| `git rev-parse HEAD`、`git status --short --branch`（着手時） | 各 0。指定の基準と枝に一致し、差分なし。 | 各 1 秒未満 |
| `cargo build -p benitoite --bin benitoite`（基準） | 0。実行ファイルをビルドした。 | Cargo 表示 66 秒 |
| `cargo test -p benitoite --test cli_process implicit_run_and_shebang_remain_single_file -- --exact`（基準、試験初稿） | 0。実行形の既存契約に差がないことを確認した。 | 45.86 秒 |
| `cargo test -p benitoite --test cli_process cli_process_contracts -- --exact`（基準） | 101。旧 `--help` に単体とプロジェクトの区別がなく、追加した条件で 1 件失敗した。 | 1.21 秒 |
| `cargo test -p benitoite --test cli_process path_base_warning_remains_when_run_observes_the_same_base`（基準） | 101。旧 W0406 の案内に二つの起点の説明がなく、追加した条件で 1 件失敗した。 | 1.15 秒 |
| 新規試験のコマンド（絶対パスの入口を誤分類する一時変更） | 101。シェバンが隣の設定を読み、E0930・終了 2 になって 1 件失敗した。一時変更は復元済み。 | 8.73 秒 |
| 新規試験のコマンド（最終 Rust 差分） | 0。OS からのシェバン実行を含め 1 件成功。 | 5.78 秒 |
| `cargo fmt --all`、`cargo run -p benitoite --example gen_skill`、続けて `git --no-optional-locks status --short --branch --untracked-files=all` | 各 0。整形後に同梱物を再生成した。生成物の差は `skill/references/diagnostics.md` の二文言だけである。 | 4.11 秒、9.50 秒、1 秒未満 |
| `cargo test -p benitoite --lib cli::` | 0。99 件成功。起点・上限の選択済み値と実行、既存の引数規則、確認形式を含む。 | 48.92 秒 |
| `BENITOITE_GOLDEN_FILTER=modules/f18_implicit_shebang cargo test -p benitoite --test golden golden_suite` | 0。既存のシェバン付き入力の出力と状態を変更せずに成功。 | 2.10 秒 |
| `BENITOITE_GOLDEN_FILTER=warnings/w0406-path-bases cargo test -p benitoite --test golden golden_suite` | 0。通常・deny の JSON と文章の期待が一致。 | 0.43 秒 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットをビルドした。 | 29.57 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。全ターゲットで警告なし。 | 38.16 秒 |
| `cargo fmt --all -- --check` | 0。整形差分なし。 | 4.39 秒 |
| 下記の 11 統合ターゲットを `-- --list` で列挙 | 0。325 件を列挙した。 | 7.46 秒 |
| 実 CLI の有効な設定の対照（次節の `check --report=json .` と run の二形） | 各 0。WASM fuel の値は同じ 7 で、単体の明示指定は `commandLine`、プロジェクトでは `entryPackage`。別 cwd の実行出力は `work`。 | 計 2.29 秒 |
| 実 CLI の W0406（次節の `run --diagnostics=json .` と deny） | 順に 0 と 2。同じ物理ディレクトリでも `warning` と `error` が出て、通常時だけ実行出力がある。 | 計 0.10 秒 |
| `scripts/check.sh --level work --base <B_WORK> --test cli_process --test golden --test test_command --dry-run` | 0。既定 lib 全件、指定統合、lint、整形、ソース規約、Skill 生成、仕様カバレッジを選択した。本体は実行していない。 | 0.74 秒 |
| `git diff --check`、`git --no-optional-locks status --short --branch --untracked-files=all` | 各 0。変更は表の 9 ファイルと本記録。 | 各 1 秒未満 |

統合テストは通信を使う試験が失敗しても残りを実行できるよう、`--no-fail-fast` を付けた。通信を使う試験の入力・期待・ignored は変更していない。

```sh
cargo test -p benitoite --test cli_process --test test_command --test package_command \
  --test reference_examples --test skill_examples --test declarations --test desugar_export \
  --test coverage_export --test golden --test spec_examples --test skill_docs --no-fail-fast
```

終了 101、実時間 166.96 秒。通常の 319 件をすべて実行し、317 件成功、2 件失敗した。既存の ignored は 6 件。ログは 40,004 バイト、SHA-256 は `09ec50e748c1f50ab4aa39ab00c0adcf480b8ecb017d7e1d1ae44fb6ac614b90`。

| 統合ターゲット | 成功 | 失敗 | 既存の ignored |
|---|---:|---:|---:|
| `cli_process` | 71 | 0 | 0 |
| `coverage_export` | 5 | 0 | 1 |
| `declarations` | 37 | 0 | 1 |
| `desugar_export` | 108 | 0 | 4 |
| `golden` | 1 | 1 | 0 |
| `package_command` | 20 | 0 | 0 |
| `reference_examples` | 1 | 0 | 0 |
| `skill_docs` | 8 | 0 | 0 |
| `skill_examples` | 3 | 1 | 0 |
| `spec_examples` | 7 | 0 | 0 |
| `test_command` | 56 | 0 | 0 |
| 計 | 317 | 2 | 6 |

失敗は [R70.22](../r70.22/results.md#局所の検査) と同じで、いずれも sandbox の通信制約による `Operation not permitted (os error 1)` だった。

- `golden::golden_suite` は 940 ケースを実行した。参照インタプリタとの差分比較は 296 件、検査時のコア IR の比較は 83 件が一致した。不一致は Direct・Request とも `testdata/network/` の 10 本に限られた。`address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt`。
- `skill_examples::code_examples_in_hand_written_documents_behave_as_written` は 63 例のうち `skill/references/idioms.md:505` の `Http.listen` を使う例だけが失敗した。

シェバンに sandbox による未実行部分はない。一コマンドの 20 分制限に達したものはない。

## D10・V10 への申し送り

候補の `benitoite` が `PATH` の先頭側で見つかるようにしてから照合する。入力は [`implicit_run_and_shebang_remain_single_file`](../../../../../crates/benitoite/tests/cli_process.rs) の `SHEBANG`・`BODY`・`CONFIG` と、同じ試験の依存の対照を使う。`scripts/` と `work/` を同じ親に置き、両方に内容の異なる `input.txt` を置く。表のコマンドは、別記のない限り `work/` から実行する。

| 準備 | コマンド | 観測 |
|---|---|---|
| 親に不正な設定、`scripts/package.bnt` は不在 | `benitoite run --preflight=json ../scripts` | 終了 0、標準出力は `work`。確認は root が `scripts/`、出どころは `projectRoot`、cwd は `work/`。五上限は `default`。祖先の設定を読まない。 |
| `scripts/package.bnt` に有効な設定 | `benitoite run --preflight=json .`（`scripts/` から）、`benitoite run --preflight=json ../scripts` | 両方とも root は `scripts/`、五上限は `entryPackage`。標準出力は順に `entry`、`work`。run の固定値は、実行しない `benitoite check --report=json .`（`scripts/` から）の観測値と区別する。 |
| 同じ有効な設定 | `benitoite run --preflight=json ../scripts/main.bnt`、`benitoite --preflight=json ../scripts/main.bnt` | 終了 0、標準出力は `work`。root の出どころは `entryParent`、五上限は設定なしプロジェクトと同じ `default`。 |
| 同じ有効な設定、単体の上限だけを指定 | `benitoite --preflight=json --wasm-fuel=7 ../scripts/main.bnt` | 終了 0、`wasmFuel` は値 7・`commandLine`。同値の設定を選んだのではない。 |
| 隣の設定を不正値に替える | `benitoite run ../scripts/main.bnt`、`benitoite ../scripts/main.bnt`、`chmod +x ../scripts/main.bnt` の後に `../scripts/main.bnt` | いずれも終了 0、標準出力は `work`、標準エラー出力は空。シェバンの一行は `#!/usr/bin/env benitoite`。 |
| 同じ不正な設定 | `benitoite run --diagnostics=json ../scripts` | 標準出力なし、E0930・終了 2。主位置は `scripts/package.bnt` の `"0"`。 |
| 有効な設定に戻し、入口に依存宣言を加える | `benitoite run --diagnostics=json ../scripts/main.bnt`、`benitoite --diagnostics=json ../scripts/main.bnt`、シェバンの `../scripts/main.bnt` | いずれも標準出力なし、E0932・終了 2。主位置は 2 行目の `dependency`（バイト範囲 `[25,35)`）。案内はディレクトリ指定。 |
| 同じ依存宣言、`import Dep.Helper` を加える | `benitoite run ../scripts` または `benitoite run .`（`scripts/` から） | プロジェクトとして依存を読める。設定や依存を必要とする旧 `run main.bnt` の移行先は、このディレクトリ指定である。 |
| 単体のパスの前に指定する | `benitoite run --root=. ../scripts/main.bnt`、`benitoite --project-root=. ../scripts/main.bnt` | オプション位置ではどちらも未知の指定、二行・終了 2。 |
| [W0406 の実 CLI 試験](../../../../../crates/benitoite/tests/cli_process/scoped_diagnostics.rs)の相対パターンと相対対象 | `benitoite run --diagnostics=json .`、`benitoite run --diagnostics=json --deny-warnings .`（入口のディレクトリから） | root と cwd が同じ場所でも W0406。通常は実行、deny は終了 2。対象が cwd からの相対パスならパターンに `{cwd}/data/**` と書く。 |
| 入力なし | `benitoite --help` | 終了 0。ファイルとディレクトリの差、依存・設定が必要な場合の `benitoite run .` が読める。 |

依存不要の Skill の脚本は単体で示せる。Skill の設置先を指す root と利用者の作業場所を混同せず、作業場所から相対対象を扱う例ではパターン側で cwd を明示する。シェバンにオプションを足す方式を前提にせず、特定のシェルや環境の挙動を一般化しない。D10 は利用者向けの文書と移行の記載、V10 は候補バイナリでの再照合を受け持つ。

## 計画との差と残る工程

実装範囲に差はない。新規試験は OS と実 CLI を境界にするため統合テストに置き、lib は関連する CLI の 99 件だけを実行した。O082・O083・O104・O110・O162〜O164、および O168 の R01/R17/R18/R25 のうち、この単位の実行形・起点・案内の局所証拠は上の対照である。選択済みの上限が VM と外部実行に到達する検査は、先行の単位が受け持つ。利用者向けの文書と候補の照合は、この結果で済ませない。

| 残る工程 | 担当 | 見込み |
|---|---|---|
| 依存付き WASM 測定 6 本を一時プロジェクトに組み、通常起動と probe が同じディレクトリを入口にすることと、既存の測定入力・結果を保つことを照合する。ファイルの直接指定に戻さない。 | R70.27 | 計画の能動時間 45〜60 分 |
| 既定 lib 全件と関連統合、lint、整形、ソース規約、生成物と仕様カバレッジを別機の work で確認する。通信を使うゴールデンと Skill の例は通信できる環境で照合する。 | 取りまとめ | work は前単位の参考値で 5〜18 分。通信の例の別照合は不明 |
| 群 D の独立レビュー・処置と short を統合枝で行い、R70 段末に受け入れる。J-R70-13 のとおり `san_benito` への取り込みは段末だけ。 | 取りまとめ・レビュー担当・設計者 | short は二版のビルド済みなら 15 分以内。ほかは不明 |
| 利用者向けの記載、候補での実 CLI 再照合と受け入れを行う。 | D10・V10・設計者 | 不明 |
