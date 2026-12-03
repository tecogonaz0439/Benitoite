# R70.19 実行の起点の登録と固定

基準 B_WORK は `f38fca63382e658b3c3d8ed5efc389d302e406b3`、作業枝は `m014/r70.19`。着手時に追跡差分・未追跡ファイルはなかった。git は読み取りにだけ使った。

## 変更と署名

| ファイル（`crates/benitoite/` から） | 変更 |
|---|---|
| `src/runtime/run.rs` | S18 の `RunInputError` と `run_input_registered`、S34 の `RunBases`、`resolve_run_bases`、`run_input_at` を追加した。従来の `run_input` は未登録として同じ経路を通す。S19 の `check_run_bases` に入口の準備の検査を移し、main と test の既存の原型と `entry_bases` を参照する。 |
| `src/cli/mod.rs`、`src/cli/registration.rs` | run は解析済みの登録を `run_input_registered` に渡す。明示した登録が無効なら、登録名と失敗の理由を使い方の誤りとして報告して終了 2 とする。登録値は表示しない。共通の実行入力が作れない場合は従来の内部エラーの経路を保つ。 |
| `src/runtime/run/tests/registered_bases.rs`（新規）、`src/runtime/run.rs` と `src/cli/mod.rs` のテスト | run の終了状態と At の出力、起点を固定した実行入力から実ファイルを読む対照、明示した登録の解決の拒否を加えた。HOME を除いた子プロセスの既存のテストには、明示の `~` が登録の誤りになる場合を加えた。 |

S18・S34 では HOME を起動ごとに一度取得し、cwd・home・work・tmp・secrets を各入口で再解決しない。リンクを解決したスクリプトの親を `script_directory` とし、単体の root もこの親にする。project の root は、入口を選んだディレクトリを正規化したパスである。既存の `RunInput.working_directory` には与えられたパスを残し、`PathEnv` の cwd とは区別する。S34 で正規化済みの project root が渡された場合は、呼び出し側がその入口を選んだ根であることを保証する。単体に project root を渡すと入力の誤りとする。

登録の字句は `PathRegistrations` を変更せずに残し、実行で使うパスは解決して `RunInput.path_env` に入れる。未作成の幹は、最長の既存の親までリンクを解決でき、その実体がディレクトリである場合に限り、検証済みの接尾辞を付ける。秘密の範囲は完全一致と木を区別し、解決後に幹と種類が同じものを一つにする。未登録、明示空、非空の区別は既存の `PathEnv::new` で保持できるため、その署名や表現は変えていない。

S19 では、必要な起点が未登録の場合に R0302 と終了 1、入口の表が欠ける場合に内部エラーと終了 3 を返す。どちらの場合も、乱数、IO 実行器、VM を起動しない。非実行の check の報告は従来と同じ読み口で起点を観測し、実行時に固定した値としては表示しない。後続の実行前の確認には、実行入力の `path_env` と同じ値を使える。

S03〜S08・S20 の名前・型・公開範囲・構成子・欄は開始版と照合し、変更していない。D47〜D50 の入口の選択・設定および依存の読取り・E0932 は変更していない。診断の表・既存の診断期待・VM・ヒープ・値の保持は変更していない。

## テストの作成時の関門

| 持ち主の境界 | 守る観測と捕まえる退行 | 既存のテストで届かない理由 |
|---|---|---|
| `cli::tests::registered_run_input_preserves_entry_root_and_script_directory` | 明示した work が At に届き、絶対対象を出力して終了 0 となる。未登録なら出力せず R0302 と終了 1、work・tmp・secrets のリンク解決失敗は使い方の誤りと終了 2 になる。非 UTF-8 の引数と秘密の登録失敗は値を出さない。登録を無視する、明示の値を未登録とする、違うオプションを指す退行を捕まえる。 | 解析だけのテストは実行入力を見ず、手で構成した `PathEnv` を使う At のテストは CLI から値を渡し忘れても通る。 |
| `registered_run_input_preserves_entry_root_and_script_directory_snapshot` | 同じリンク付きの入口を project と単体にしたときの root、物理スクリプトの親と cwd、既存・未作成の work/tmp、HOME からの登録、秘密の範囲の重複と明示空を照合する。リンク付け替え後も二番目の実行入力を同じ共通の起点で構成し、At を通って元の実ファイルを読み、付け替え先の内容とは区別する。 | 既存の入力のテストは work/tmp/secrets を固定せず、At の実 IO のテストは OS の登録先を解決していない。 |
| `registered_run_input_rejects_unresolvable_registrations` | 壊れたリンクとその下、ディレクトリでない幹とその下、検索権限がない親からの登録を拒否する。Linux では UTF-8 でない実体を指すリンクも、変換の失敗として拒否する。壊れたリンクや権限エラーを未作成として受理する退行を捕まえる。 | 字句のテストと HOME 未束縛のテストは、明示した登録先のファイル種別やリンク先を調べない。 |
| `unset_home_child_process_follows_required_bases` の追加行 | HOME が未設定でも不要なスクリプトは実行できる対照に、明示の `~` の登録は失敗する場合を加えた。cwd 等を HOME の代わりに使う退行を捕まえる。 | 既存行は未登録の HOME に対する R0302 と正常終了だけを照合していた。 |

公開の入力・実行・CLI の既存の境界を使い、ソース、OS のファイルとリンク、コンパイル、VM、IO を置き換えていない。試験専用の公開範囲の拡大や分岐はない。試験の削除と無効化は行っていない。本番の Rust は 258 行追加・45 行削除、試験の Rust は 356 行追加・削除なし。権限を無視できる利用者で実行した場合は、OS が返すエラーが `NotFound` であることと、未作成として登録できることを対照とする。

処理系を変更する前に、CLI の新規テストの受理例が R0302 と終了 1 で失敗することを確認した。構文の誤りではなく、解析した work を実行へ渡していないことによる失敗だった。型と処理を追加した後で、同じ試験の拒否例と公開の実行入力の照合を加えた。

## 省略と不変条件

- 変更した本番コードに新規の `unwrap_or`、`=> true`、`continue`、`filter_map`、`unwrap`、`expect`、添字、数値の `as` はない。既存の IO 実行器の部品の `unwrap_or_else` は変えていない。
- HOME の未設定、非 UTF-8、正規化失敗、正規の語への変換失敗は、従来の規則どおり未束縛に分類する。必要な契約なら R0302、明示の `~` に必要なら登録エラーで終了 2 とする。cwd やシステムの一時ディレクトリでは補わない。
- 登録の解決で `symlink_metadata` が `NotFound` を返した場合だけ、一つ上の親を調べる。リンクが存在してその実体を解決できない場合は、`canonicalize` の誤りを保持する。`PermissionDenied` 等も親探索に切り替えず、登録エラーとする。検証済みの接尾辞を付け直すため、候補に含まれた要素を落とさない。固定した絶対形は語を表し、実行中に下位のリンクや実体が変わらないという保証は加えていない。
- work と tmp を解決した後で使わない `PathKind` は、完全一致であることを検査済みである。秘密の重複は同じ解決済みの幹と種類だけを除く。明示空と未登録を取り違えない。登録を一つでも解決できない場合は解決途中の値を使わない。
- 旧 API の経路から登録の誤りが返るなら、空登録でその誤りが出たという不変条件違反を `io::Error` で返す。CLI の使用法の診断にはオプション名と理由だけを渡し、登録値を載せない。

## 局所の検査

Cargo・Rust 1.98.1、macOS arm64、既定の機能、`CARGO_NET_OFFLINE=true` で検査した。時間はコマンドの外側の実時間であり、最大常駐量は未取得（計画上の非採取）。

| コマンド | 終了・結果 | 実時間 |
|---|---|---:|
| `cargo test -p benitoite --lib registered_run_input_preserves_entry_root_and_script_directory`（本番コード変更前） | 101。1 件失敗。登録した work が実行へ渡らず、R0302 と終了 1 になった。 | 103.92 秒 |
| `cargo test -p benitoite --lib registered_run_input`（変更後の初回） | 101。2 件成功、1 件失敗。非 UTF-8 の名前でのディレクトリ作成がこの作業領域で `Operation not permitted (os error 1)` となった。 | 75.45 秒 |
| `cargo test -p benitoite --lib registered_run_input`（再実行） | 0。3 件成功。非 UTF-8 の引数の実行拒否をこの環境で確認し、UTF-8 でない実体を指すリンクの変換を Linux で検査する行に分離した。 | 46.67 秒 |
| `cargo test -p benitoite --lib runtime::run::tests` | 0。28 件成功。上の 3 件のうち実行入力の 2 件を含む。HOME を除いた子プロセス、旧 API、main と test の実行前の停止を確認した。 | 1.21 秒 |
| `cargo fmt --all`、`cargo fmt --all -- --check` | 0。Rust を整形し、最終の整形差分がないことを確認した。 | 確認 4.54 秒 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットをビルドした。 | 29.85 秒 |
| `cargo run -p benitoite --example gen_skill`、次いで `git --no-optional-locks status --short --branch --untracked-files=all` | ともに 0。68 ファイルを書き出した。診断の参照文書・同梱の生成物に差はない。 | 生成 27.10 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings`（初回） | 101。S19 の `Result<(), RunEnd>` の `Err` 側が 216 バイト以上で、`clippy::result_large_err` が出た。テストのパーミッションの表記とエラー種別の分岐について出た二つの lint は修正した。 | 79.25 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings`（テスト修正後） | 101。残る所見は S19 の `clippy::result_large_err` 一つ。署名も lint の水準も変更していない。 | 43.31 秒 |
| ビルド済みの `benitoite` で下記の 3 コマンドを実行 | 0、2、0。HOME の未設定、明示の `~` の拒否、リンクの下の未作成のディレクトリの受理を照合した。 | 計 0.20 秒 |
| `git --no-optional-locks diff --check`、`git --no-optional-locks status --short --branch --untracked-files=all` | ともに 0。空白の誤りはなく、Rust 4 ファイルと本記録にだけ差がある。 | 1 秒未満 |

非 UTF-8 の実体名の作成だけを Linux の行に分けた。リンク切れ、権限の拒否、未作成の幹、および非 UTF-8 の引数と HOME の検査は macOS で実行した。Linux 固有の行は未実行である。20 分の上限に達したコマンドはない。

実 CLI の対照では、一時ディレクトリに `main.bnt` を置いた。内容は `function main() -> Unit`、`()`、`end function` の三行である。同じディレクトリに実ディレクトリ `home` と、それを指すシンボリックリンク `home-link` を置いた。最初の二行は HOME を除いた環境、最後の一行は HOME に `home-link` の絶対パスを指定した環境で実行した。

```sh
benitoite run main.bnt
benitoite run '--work=~' main.bnt
benitoite run '--work=~/not-created' main.bnt
```

標準出力は 3 件とも空であった。終了 2 の場合だけ、標準エラー出力に ``error: cannot resolve path for `--work`: HOME could not be resolved`` と既存のヘルプ案内が出た。登録の解決によって `home/not-created` は作られなかった。

統合試験は起動依頼の対象に、[検査表](../checks.md)の .19 が指定する `scoped_calls`、`runtime_builtins`、`io_modes` を加えた。通信を必要とする失敗で後続のターゲットが止まらないよう `--no-fail-fast` を指定した。

```sh
cargo test -p benitoite --test cli_process --test test_command --test package_command \
  --test reference_examples --test skill_examples --test declarations --test desugar_export \
  --test coverage_export --test golden --test spec_examples --test skill_docs \
  --test scoped_calls --test runtime_builtins --test io_modes --no-fail-fast
```

終了 101、外側 211.89 秒。通常実行の 433 件をすべて実行し、430 件成功した。失敗した 3 件は通信制約によるものであり、実行されなかった通常対象はない。既存の ignored は 6 件。出力は 49,229 バイト、SHA-256 は `ced091e57d1526a0fb4de65925f5f664c856271b3c109af7af92660f671b57ce`。

| 統合試験 | 成功 | 失敗 | 既存の ignored |
|---|---:|---:|---:|
| `cli_process` | 68 | 0 | 0 |
| `coverage_export` | 5 | 0 | 1 |
| `declarations` | 37 | 0 | 1 |
| `desugar_export` | 108 | 0 | 4 |
| `golden` | 1 | 1 | 0 |
| `io_modes` | 12 | 1 | 0 |
| `package_command` | 20 | 0 | 0 |
| `reference_examples` | 1 | 0 | 0 |
| `runtime_builtins` | 35 | 0 | 0 |
| `scoped_calls` | 69 | 0 | 0 |
| `skill_docs` | 8 | 0 | 0 |
| `skill_examples` | 3 | 1 | 0 |
| `spec_examples` | 7 | 0 | 0 |
| `test_command` | 56 | 0 | 0 |
| 合計 | 430 | 3 | 6 |

`golden::golden_suite` は 940 ケースを実行した。Direct・Request とも `Operation not permitted (os error 1)` により不一致だったのは、下記の `testdata/network/` の 10 入力だけである。参照インタプリタとの比較 296 件と check のコア IR 比較 83 件は一致し、整形の性質は 755 件を検査した。失敗した入力は [R70.18 の記録](../r70.18/results.md#局所の検査) と一致する。

- `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`
- `status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`
- `todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt`

`io_modes::concurrent_send_in_operations_keep_each_endpoint_and_result` は、実行入力を作る前の `TcpListener::bind` が同じエラーになった。[R30.04 の記録](../../r30/r30.04/results.md) と一致する。`skill_examples::code_examples_in_hand_written_documents_behave_as_written` は 63 例中 62 例が成功し、`skill/references/idioms.md:505` の `Http.listen` だけが同じエラーになった。これらのテスト、入力、期待、無効化の指定は変更していない。

## S19 の承認と再検査

当初の S19 の `Result<(), RunEnd>` は `Err` 側が 216 バイト以上あり、全ターゲットの Clippy で `result_large_err` が出た。AGENTS.md の表にない lint の例外を追加せず、署名の判断を待つために実装を止めた。

2026-11-28 に取りまとめが `Result<(), Box<RunEnd>>` への変更を承認した。[S19](../signatures.md#cli-と起点) の署名と `check_run_bases` を変更し、`run_entry` では `Box` から取り出した既存の `RunEnd` を返す形にした。確保は失敗時だけであり、診断の内容・主位置・表示・終了状態は変えていない。本番コードに lint の例外を追加せず、試験と期待値も変更していない。

再検査の環境と統合試験の指定は [局所の検査](#局所の検査)と同じである。

| コマンド | 終了・結果 | 実時間 |
|---|---|---:|
| `cargo test -p benitoite --lib registered_run_input` | 0。3 件成功。登録の有無に応じた診断と終了状態、固定した At の対象を再確認した。 | 33.60 秒 |
| `cargo test -p benitoite --lib runtime::run::tests` | 0。28 件成功。main と test の実行前の停止、入口の表の欠落による内部エラーを再確認した。 | 1.53 秒 |
| `cargo run -p benitoite --example gen_skill`、次いで `git --no-optional-locks status --short --branch --untracked-files=all` | ともに 0。68 ファイルを書き出し、生成物に差がないことを確認した。 | 生成 15.24 秒 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットのビルド成功。 | 17.81 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。全ターゲットを警告なしで検査し、`result_large_err` は解消した。 | 24.42 秒 |
| `cargo fmt --all -- --check` | 0。整形差分なし。 | 5.23 秒 |
| 上記と同じ実 CLI の 3 コマンド | 0、2、0。標準出力はすべて空で、無効な登録だけを標準エラー出力へ報告した。未作成のディレクトリは作られなかった。 | 計 1.39 秒 |
| [上記と同じ統合試験 14 ターゲット](#局所の検査)（`--no-fail-fast`） | 101。通常の 433 件をすべて実行し、430 件成功。通信制約による既知の 3 件だけ失敗し、既存の ignored は 6 件。 | 268.27 秒 |
| `git --no-optional-locks diff --check`、`git --no-optional-locks status --short --branch --untracked-files=all` | ともに 0。署名の文書を含む 6 ファイルだけに差があり、空白の誤りはない。 | 1 秒未満 |

統合試験で失敗したのは `golden::golden_suite`、`io_modes::concurrent_send_in_operations_keep_each_endpoint_and_result`、`skill_examples::code_examples_in_hand_written_documents_behave_as_written` である。ゴールデンの不一致は前回と同じ 10 入力に限られた。出力は 49,236 バイト、SHA-256 は `cb35df5b071d44e0c7827e80b5f55bd46fa71562794097382b8b4601961ca12c`。20 分の上限に達したコマンドはない。

## 計画との差と申し送り

O085・O092・O096・O168 のうち、project と単体の root、cwd と物理スクリプトの親の区別、秘密の三状態、HOME なしでの明示の拒否、登録を使う At と実 IO の対象の一致を局所で照合した。義務全体の閉鎖とはしない。J-R70-13 のとおり、test/doc への登録の適用と実行前の報告はこの単位の完了として扱わない。

## 群 D のレビュー後の訂正（2026-11-28）

設計者の H1 の決定に従い、`--work` と `--tmp` は既存のディレクトリだけを受け付けるように直した。欠けた要素があれば登録の誤りとして終了 2 で断る。上の実 CLI の三件目で受理した `--work=~/not-created` も、修正後は終了 2 となる。J-R70-5 の問いの文は未作成の扱いを work・tmp にも広げていたが、S17 と D54 では既存のディレクトリに限る。未作成のディレクトリでは起点自身のリンクを解決できず、登録後にその場所にリンクを作ると、固定した語が変わらなくても OS の入出力先が変わるためである。

`--secrets` では、既存の親まで解決できれば未作成の幹を引き続き受け付ける。権限不足や壊れたリンクは未作成と区別し、診断に秘密の指定値を出さない。修正後の対照と検査は [R70.D-fix の結果](../r70.d-fix/results.md) に記す。

| 残る工程 | 担当 | 見込み |
|---|---|---|
| 既定の lib 全件、関係する統合試験と lint・整形の作業末の work。通信試験 3 件と、非 UTF-8 の実体名を扱う Linux 固有の行の確認 | 取りまとめ、別機 | work は前の単位の参考値で 5〜18 分。Linux 固有の行の待ち時間は不明 |
| test の複数入口で `resolve_run_bases` の結果を共有し、指定元ごとの project root を固定する。doc は元の実ファイルの入力を継承する。四つの実行上限を適用する | R70.20 の担当 | 計画の能動時間 45〜60 分 |
| S19 と同じ起点の照合を実行前の表示に使い、S26/S27 には `RunInput.path_env` の解決済みの値を渡す。字句と固定した値を交換せず、秘密は名と件数だけを表示する | R70.21〜.22 の担当 | 計画の能動時間 90〜120 分 |
| 群 D の独立レビューと処置、short の測定、段末と V10 の実 CLI の照合・受け入れ | レビュー担当・取りまとめ・設計者 | 再ビルド不要の short は 15 分以内の見込み。他は不明 |
