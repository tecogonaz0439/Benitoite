# RV-R70.B のレビュー

- 日付: 2026-11-27
- 担当: Claude（Opus）
- 対象: 統合の枝 `m014/r70-int` の先頭 `ef628b8c1754626ad51669490ae696fb8077d9f6`（群 B の R70.06〜.11 と、途中で取り込んだ群 A の処置 R70.A-fix。単位のコミットは `b2dac253b`・`fa6487fe6`・`a39461db0`・`0ac1c56ef`・`e1cc07795`・`a9e2df5dc`、R70.A-fix の取り込みは `a9e5f7384`・`06967fd71`）
- 基準: `10bf0a424d0281be4f995f5403bfe9af05b44b63`（統合の枝で群 A を閉じた記録）
- 方法: `git diff 10bf0a424 ef628b8c1` の処理系・試験・生成物・利用者向けの文書・記録をすべて読み、変更の周辺（`modules/{load,package,find}.rs`、`cli/tools/package/mod.rs::validate`、`cli/tools/test_runner/{mod,docs,check_report}.rs`、`cli/tools/doc_examples/input.rs`、`tests/desugar_export.rs::discover`、`diag/codes.rs` の表のマクロ）を読んだ。`testdata/` は `find` と `grep` で、単体の黄金入力が設定や依存を読むかを調べた。cargo・lake・全比較は実行していない。以下の「実行しないと分からない」は、コードを辿った推定であり再現は未確認である。パスは `<repo>/crates/benitoite/` からの相対で書く。

## 所見

件数は重 0、中 1、軽 5、情報 4。

### 中

#### M1 英語のリファレンスに足した一文が、単体の指定の実際の結果と食い違う（読めば確定）

- 場所: `<repo>/docs/reference/benitoite.md` の 2140 行（R70.09 が足した段落）。
- 問題: 直前の例は、開始のスクリプトの先頭に `dependency Textkit` を書いている。この例を `benitoite run main.bnt` で単体として指定すると、`check_entry_header` が E0932（`dependencies require a project entry`）を出し、終了 2 で止まる。ところが足した一文は「Running `main.bnt` as a single file does not load dependencies.」であり、依存を読まずに実行が進むように読める。利用者と LLM はこの文から、単体の指定でも依存の宣言が無視されて動くと判断しうる。
- 根拠: `src/modules/package.rs::check_header_at` の `single_file_entry && matches!(item, HeaderItem::Dependency(_))` の分岐は E0932 を返す。`tests/cli_process/formal_check.rs` の追加の対照も、同じ形の `main.bnt` のファイル指定が E0932・終了 2 になることを確かめている。
- 再現の入力の案: リファレンスの二つの `files` と開始のスクリプトを置き、`benitoite run main.bnt` を実行する。終了 2 と E0932 を予想する。
- 修正案: 「Running `main.bnt` as a single file rejects its `dependency` block (`E0932`) and does not read `package.bnt`.」のように、拒否と設定を読まないことの両方を書く。同じ章の 104 行（ルートの `package.bnt` を常に読むと読める記述）と 2205 行（`add`・`update` の任意のファイル指定）も実装と食い違うので、情報 I4 とあわせて D10・.25 で直す。`tests/reference_examples.rs` は段落の文を検査しないので、文の修正で検査は壊れない。

### 軽

#### L1 E0933 の案内が、出す診断に載らない（読めば確定）

- 場所: `src/diag/codes.rs` の E0933 の行（R70.09）。
- 問題: S32a は「案内は `Declare the dependency … expected static error.`」と定める。実装はこの文を表の最後の欄（`explanation`。`explain` と `skill/references/diagnostics.md` だけが使う）に置き、案内の欄（`[...]`）は空である。このため、E0933 を受け取った文書例の報告にこの案内は出ない。同じ「案内は」の書き方をした S32 の E0932 は、案内を `[project: "specify the project directory"]` に置き、別に説明の文を持つ。二つの符号で「案内」の置き場所が異なる。
- 根拠: `diag_codes!` は `[$($key : $text)]` を `extras`、最後の文字列を `explanation` にする（`codes.rs` の 41〜74 行）。`modules/load.rs::read_config` の E0933 の構築は `.help(...)` を呼ばない。
- 再現の入力の案: `tests/test_command.rs::doc_inherits_only_settings_observed_by_the_project` の報告の `observedDiagnostics[0]` に `helps` が空であることを確かめる。
- 修正案: S32a の意図を取りまとめが確かめる。出す診断に案内を載せるなら、案内の鍵を一つ足して `read_config` で `.help(...)` を呼び、`gen_skill` で作り直す。説明の欄のままでよいなら、S32a を「説明は」と書き直す。

#### L2 群 A の申し送り L2 の二点が、試験にも記録にもない（試験の不足は読めば確定、挙動は実行しないと分からない）

- 場所: `units.md` の R70.06 の行の「群 A のレビューからの申し送り」、`r70/r70.06/results.md`。
- 問題: 申し送りは、(a) 単体の指定の検査報告の上限の出どころが `default` か `commandLine` だけになること、(b) 隣の `package.bnt` がディレクトリでも単体の指定が成功すること、を確かめると定めた。(a) は lib の `entry_form_controls_config_and_dependency_loading` が `CheckResult.limits` の `Default` を確かめるが、実 CLI の `check --report=json` の `limits` の欄は照合していない。`cli_keeps_file_and_directory_entry_forms` は終了と標準エラーだけを見る。(b) を確かめる試験はない（`package.bnt` をディレクトリにする入力は、プロジェクトの `test_command` の `unreadable-config` だけである）。.06〜.11 の results.md は L2 に触れていない。
- 根拠: 単体の入口では `load_impl` が `read_config` を呼ばないので、(b) は成功すると読める。ただし `find::Finder` がローカルの import で根を列挙するときの扱いは実行で確かめていない。
- 再現の入力の案: 根に `package.bnt/`（空のディレクトリ）と `Local.bnt`、`main.bnt`（`import Local`）を置き、`benitoite check --report=json main.bnt` と `benitoite run main.bnt`。終了 0 と、報告の各上限の `source` が `default` であることを予想する。同じ根を `benitoite check .` にすると E0101 で終了 2。
- 修正案: `cli_keeps_file_and_directory_entry_forms` に、上の (a) の報告の照合と (b) の入力を加える。results.md に L2 の処置を一行残す。

#### L3 `package_command` の書き換えで、`main.bnt` がある根に `package.bnt` を明示する組が消えた（読めば確定）

- 場所: `tests/package_command.rs::add_update_project_targets_preserve_limits_and_reject_other_files`（旧 `config_destination_root_only_and_unhashed_dependencies`。R70.08）。
- 問題: 旧試験は `for entry in [false, true]` で、`main.bnt` の有無の両方について `package.bnt` を明示した `add` を確かめていた。`entry` が真の場合は絶対パスの `--path` も使い、`main.bnt` が変わらないことを確かめた。新しい表は `(".", true)`・`("main.bnt", true)`・`("package.bnt", false)` であり、「`main.bnt` があるときに `package.bnt` を明示する」組と、その組での絶対パスがなくなった。D51 は `package.bnt` の指定を編集の対象として受けると定め、`project()` は `is_config` のとき `main.bnt` を読み直すので、この組はほかの二つと別の分岐を通る。
- 根拠: `src/cli/tools/package/mod.rs::project` の `if is_directory || is_config` の分岐と、`validation_entry` が実の `main.bnt` を入口にする分岐は、`package.bnt` 指定で `main.bnt` がある場合だけに通る。
- 再現の入力の案: 表に `("package.bnt", true)` を加え、`add`・`update` の後に `package.bnt` が設定の写しで始まること、`main.bnt` が `MAIN` のままであることを確かめる。
- 修正案: 上の行を加える。絶対パスの `--path` は、旧試験と同じく `package.bnt` 指定の組でも一度使う。

#### L4 設定だけで拒否した `test` の JSON の集計が、成功と区別できない（読めば確定）

- 場所: `src/cli/tools/test_runner/{mod.rs::finish_with_project_rejection, report.rs::json_summary}`（R70.07）。
- 問題: 収集した入口のない根の `package.bnt` が不正なとき、終了は 2、文章の集計は `test result: FAILED. 0 passed; 0 failed` になる。JSON の集計は `{"passed":0,"failed":0,"filesNotRun":0,"interrupted":false}` のままで、成否を示す欄がないため、成功と同じ値になる。試験（`check_report_and_execution_select_the_same_entries_and_functions` の `config-only` の行）もこの値を期待している。基準版はこの入力を終了 0 で通していたので退行ではない。ただし、ハーネスが集計の行だけを読むと拒否を見落とす。
- 根拠: `json_summary` は `Summary` の四つの欄だけを書き、`write_summary(code)` の `code` を JSON の側では使わない。
- 再現の入力の案: 根に `limits\n  proof-steps "0"\nend limits\n` だけの `package.bnt` を置き、`benitoite test --diagnostics=json <dir>`。最後の行が上の JSON、終了 2 を予想する。
- 修正案: 06-04「結果の報告」で、設定だけの拒否を JSON の集計にどう表すか（`filesNotRun` に含めない理由、又は欄の追加）を D10・.25 で決める。決めるまで、results.md に「JSON の集計は終了状態と併せて読む」と申し送る。

#### L5 単体の E0932 の lib 試験が、診断の件数を固定していない（読めば確定）

- 場所: `src/pipeline.rs` のテスト `entry_form_controls_config_and_dependency_loading` の `start.bnt` の単体の対照（R70.06）。
- 問題: 単体の検査について `single.diagnostics[0]` が E0932 であることだけを確かめ、件数を見ない。同じ入力は `import Kit.Tool` を含むので、E0932 のほかに探索の診断が出るかどうかが固定されていない。.06 の results.md は、実 CLI の別の入力について「追加の探索診断はなく」と書くが、この lib の入力ではその主張を確かめていない。設定側の E0911 の対照は `let [language, dependency] = …` で件数を固定しており、扱いが揃っていない。
- 根拠: 該当の `let placement = &single.diagnostics[0];`。
- 再現の入力の案: 同じ試験で `single.diagnostics` の符号の列を表示する。
- 修正案: 期待する符号の列（E0932 だけか、E0932 と探索の診断か）を `assert_eq!` で固定し、どちらを期待するかの理由をコメントに書く。

### 情報

#### I1 文書例の仮入口の正規化が、仮のパスの深さを保たない

`src/cli/tools/doc_examples/input.rs` は仮入口のパスを `original.path.with_file_name("\0benitoite-doc")` に変え、根からの深さを保つようにした。一方 `canonicalize` は、実行のモジュールでない場合に `canonicalize(root).join("\0benitoite-doc")` を返し、根の直下を指したままである。`find::Finder` は入口の正規化を、入口自身の import の判定（`entry_path`）にだけ使うので、観測できる差は見つからなかった。コメントと実装を揃えるなら、`self.entry.path` の親を正規化して名前を足す形にする。

#### I2 `fmt/header.bnt` の書き出しの入口は、CLI が作らない形である

`tests/desugar_export.rs::check_golden_for_export` は、`requested` と `path` をファイルのまま `form` だけを `Project` にする。J-R70-11 の判断どおりで、キー・理由の列・主位置は基準と一致する（`export_fmt_header_preserves_rejection`、`r70/r70.11/entry-observations.jsonl`）。ただし根は `testdata/fmt` なので、後にそこへ `package.bnt` を置くと、この書き出しの行だけが変わる。K10 へは「この一入力は CLI のどの指定にも対応しない合成の形で検査する」と渡すとよい。`testdata/` で先頭に `dependency` を書いた単体の黄金入力はこの一件だけであり、設定を持つのは `.files` か `mode` 付きのディレクトリの中だけだったので、ほかの単体の黄金入力の書き出しは D47 で変わらない。

#### I3 K10 へ渡す差の表に、新しい符号と案内の変更を「影響なし」と明記するとよい

`r70/r70.11/results.md` の「K10 へ渡す差」は F1〜F3・F6・F7・F9 を挙げ、F4・F5・F8 は群 B の範囲外である。群 B で加えた E0933（文書例の準備だけで出る）と E0927 の案内の変更（`package` の CLI だけで出る）は、交換・拒否の対応表・`rustDiagnostic` のどれにも現れないと読める。F7 の行に「E0933・E0927 は比較の入力に現れない」と一文あると、K10 の照合で探し直さずに済む。また `examples/try_actions_inventory.rs` の `direct` の経路はファイルを `check_path` で単体として検査するので、依存のあるプロジェクトのファイルでは型付きの結果を得られなくなる。`r70/inventory.md` の `examples/` の行が D47 に従うとしているとおりであり、移行の案内は D10 に属する。

#### I4 設計書と利用者向けの文書の食い違い（D10・.25 への申し送り）

次の記述は、群 B の後の実装と食い違う。

| 場所 | 食い違い |
|---|---|
| `docs/design/06-tooling/06-01-cli.md` 107 行 | 根の直下の `package.bnt` を常に読むと書く。ファイルの指定では読まない（D47） |
| 同 230 行 | `add`・`update` でファイルを指定すれば、そのファイルを入口にすると書く。`main.bnt` 以外のファイルは E0927（D51） |
| `docs/design/06-tooling/06-09-packages.md` 41 行 | 入口の解析の直後に根の項目を読むと書く。プロジェクトの入口だけである |
| 06-04「テストの実行」・06-09「`test` と `fmt` の扱い」 | 入口のない根の `package.bnt` も検査し、拒否なら終了 2 にすることが書かれていない（R70.07） |
| 06-04「docの例」 | 元の入口が観測した設定の写しを使うこと、観測しなかった設定を E0933 で断ることが書かれていない（R70.09） |
| `docs/reference/benitoite.md` 104 行・2205 行 | 中 M1 の項を参照 |

## 観点ごとの確認

1. 受理と拒否の変化: 単体の入口は根の設定と依存を読まず（`load.rs` の `project_entry` の分岐）、単体の `dependency` は E0932 を語の位置に出す。プロジェクトの指定は、CLI の `run`・`check`・`formal-check`（`entry_spec` を通す）、`test` の収集（各入口と、入口のない根の `check_empty_project`）、`package` の編集後の検証（`validation_entry` が常に `Project`）、文書例（元の形を継ぐ）のどれでも設定を読み、不正な設定・読めない設定を報告する。収集した入口がない根の設定も検査するようになり、基準版で終了 0 だった `config-only` は終了 2 になる。これは D48 の「不正/読めない設定を無視しない」による変化である。任意ファイルへの `package add/update` は E0927、文書例が観測しなかった設定は E0933。これら以外に、受理・拒否・符号・主位置・終了の変化は見つからなかった。黄金の run の補助検査は、拒否を期待しない入力でプログラムを失うと失敗するように強めた。
2. 試験の期待の書き換え: 入口をディレクトリへ移した試験（`cli_process` の 3 件、`package_command` の 6 呼出し、`named::export_extensible_package`）は、依存のソース名・ハッシュ・別名ごとの会計・`Dep.Inspect.inspect` の所有者を新たに照合し、移す前より確かめる範囲が広い。`declarations` と `external::tests` は主位置のファイルとバイト範囲を厳密にし、`spec_examples` は E0932 を読み込みの失敗に数え、依存のソースの到達を確かめる。緩めた形は見つからなかったが、L3 の組の欠落と L5 の件数の未固定がある。
3. 黙って弱める形: 新しい `unwrap_or`・`=> true`・`continue`・`filter_map` はない。設定の写しにない設定は、実ファイルを読み直さずに E0933 にする。写しを取れない場合は、元の入口に誤りがあれば例を準備せず、誤りがなければ内部の誤りにする（`prepare.rs`）。区間の在庫は未知の `command` を `panic!` で止める（試験専用のモジュール）。`collect_bnt_files` は根の設定名をディレクトリでも記録し、読めない設定を E0101 にする。
4. 全比較の入力: 書き出しの `discover` が返す単体の黄金入力で、設定や先頭の依存を読むのは `fmt/header.bnt` だけであることを `testdata/` で確かめた（I2）。旧候補 49 と追加 1 の観測は 50 行で、`form` 以外の欄は新旧で一致すると記録され、`fmt/header.bnt` の理由の列と主位置は J-R70-11 どおり保たれた。At・独立網羅性・固定の依存付き書き出しの出力のハッシュは新旧で一致すると記録されている。除外の増加は見つからなかった。K10 の表への追記は I3。
5. 署名と決定: S09 の型は変えていない。S10 の `check_files_in_project` と `check_with_limits`、S11 の `CheckRequest`・`CheckOptions` は署名どおりで、J-R70-10 の「別の関数、`CheckOptions` は変えない」に合う。S35 の `ConfigSnapshot`・`LoadOutput.config_snapshot`・`CheckDetails.config_snapshot`・`CheckRequest.capture_config`・`VirtualInput::with_configs` は名前・型・公開範囲が一致する。E0933 は E0932 の直後に置かれ、主文・ラベル・文は S32a と一致するが、案内の置き場所は L1。E0927 の案内は S33 の文と一致する。
6. 利用者向けの文書: 足した一文は実装と食い違う（M1）。段落の文なので `tests/reference_examples.rs` の検査は壊していない。共有の実行器は、`package.bnt` を持つ例と先頭に `dependency` を持つ例だけをディレクトリで起動する。設計書との食い違いは I4。
7. 規約: 本番のコードに `unwrap`・`expect`・添字の追加はない（`panic!` と `expect` は試験のコードだけ）。`#[allow]` の追加、大域の状態の追加はない。英語の文は `diag::codes` に置き、本番のコードの文字列は内部の誤りの説明（`doc config snapshot missing`、`missing parent for package edit target`）と仮のファイル名だけである。コメントは日本語で、作業の ID や保管した実装プランの節を引いていない。
8. 記録: R70.06 が挙げた移行待ちは 11 行・13 件で、R70.11 の表の .08 の 4 件、.09 の 2 件、.10 の 6 件、.11 の 1 件の合計 13 件と一致し、残りは 0 件である。.08 の「`check main.bnt` の 6 呼出しを `check .` へ」は差分の 6 か所と一致する。E0933 の追加、E0927 の案内、診断の期待（`*.diag.json`）の変更 0 件の記述も差分と一致する。申し送り L2 の処置は記録にない（L2）。

## 処置の確認（`5bb136f60`）

- 日付: 2026-11-28
- 担当: Claude（Opus）
- 対象: 統合の枝の先頭 `5bb136f607e3f9ce209494d6b632bdba12e0a4d9`（`m014/r70.b-fix` の `a5f8f0038`・`30e7e6391` を取り込んだもの）
- 基準: `ef628b8c1754626ad51669490ae696fb8077d9f6`（このレビューの対象）
- 方法: `git diff ef628b8c1 5bb136f60` の処理系・試験・生成物・リファレンス・記録と、処置の記録 `reviews/RV-R70.B-handling.md`・`r70/r70.b-fix/results.md` を読んだ。移した lib の試験は `git show 5bb136f60:` で周辺の入力と期待を読んだ。cargo・lake・全比較は実行していない。試験が通ったことは results.md の記録による。

### 所見ごとの確認

| 所見 | 結果 | 根拠 |
|---|---|---|
| M1 | 解消 | `docs/reference/benitoite.md` の 3 か所を直した。104 行の段落は、設定を読むのはディレクトリの指定だけであり、ファイルの指定では `package.bnt` を読まず `dependency` を E0932・終了 2 で断ると書く。2142 行の Textkit の例の後の文と、2207 行の `add`・`update` の対象（`main.bnt`・既存の `package.bnt` だけを受け、ほかの既存ファイルは E0927）も、`load.rs` の `project_entry` の分岐と `package/mod.rs::project` に一致する。存在しないほかの名前のファイルは `metadata` で E0101 になるが、文は「An existing file」と書いているので食い違わない。段落の文だけの変更なので、`reference_examples` の検査は影響を受けない（記録では 1 件成功）。 |
| L1 | 解消 | E0933 の S32a の案内の文を、案内の欄 `declare_dependency` に移した。`read_config` の E0933 の構築で `.help("declare_dependency")` を呼ぶ。説明の欄には新しい一文を置いた。`gen_skill` の生成物（`skill/references/diagnostics.md`）は表と一致する。`doc_inherits_only_settings_observed_by_the_project` は、二つの例の `helps` を文面と件数まで照合する。 |
| L2 | 解消 | `cli_keeps_file_and_directory_entry_forms` は、隣の `package.bnt` を空のディレクトリに替えて単体の `check --report=json` と `run` が成功することを確かめる。報告の `limits` は欄が 4 つで、`targets[0].limits` と一致すること、出どころが無指定ではすべて `default`、`--max-call-stack` を付けたときはその欄だけ `commandLine` であることも照合する。同じ根をディレクトリで指定すると E0101・終了 2 になることも確かめる。祖先の `language "99.0.0"` の設定を残したままなので、祖先を読まないことの対照も保たれている。 |
| L3 | 解消 | 表に `("package.bnt", true, true)` を加えた。絶対パスの `--path` を `main.bnt` の指定と `package.bnt` の指定（`main.bnt` あり）の二つで使う。`add` の直後にも `main.bnt` が変わらないことを照合する。 |
| L4 | 申し送りを確認 | `units.md` の R70.25 の行に、06-04「結果の報告」で JSON の集計の表し方を決めること、それまでは終了状態 2 と併せて読むことを足した。 |
| L5 | 解消 | 単体の対照を `let [placement, missing] = …` で 2 件に固定した。E0932 の位置と、E0318 の主位置が `start.bnt` の `Kit.Tool` であることを照合する。単体の依存の宣言を断った後もローカルの探索が続くという理由がコメントにある。 |
| I1・I2 | 変更なし | 処置の表のとおり。どちらも情報であり、変更を求めていない。 |
| I3 | 申し送りを確認 | `r70/r70.11/results.md` の「K10 へ渡す差」の F6・F7 の行に、E0933 とその案内、E0927 の案内の変更が比較の入力に現れないことを足した。`try_actions_inventory` の `direct` は「比較外」の行に置いた。 |
| I4 | 申し送りを確認 | R70.25 の行に、06-01 の根の設定の読取りと `package add/update` の対象、06-09「設定ファイルの検査」のプロジェクトに限ること、06-04・06-09 の入口のない根の設定の検査と終了 2、06-04「docの例」の設定の写しと E0933 を挙げた。I4 の表の項目と一致する。 |

### lib の試験 2 件の移し

| 試験 | 確認 |
|---|---|
| `typeck::pattern_ext::tests::extensible_source_patterns_keep_package_and_nested_context` | `external` の対照だけを `check_files_in_project` に替えた。入力（`package.bnt` の `dependency Dep` と `dep/package.bnt`）、期待の符号の列（`consumer`）、その後の反例・主位置・補助位置・案内の照合は変えていない。`external` でない対照は単体のままである。 |
| `typeck::tests::diagnostics_batch4::same_named_types_use_one_qualification_table` | 本文の先頭に依存を二つ書いた最後の対照だけをプロジェクトに替えた。件数 1 と主ラベルの文（`` expected `Words.Slug.Box`, found `Tk.Slug.Box` ``）を保ち、符号 E0401、主位置のファイル `main.bnt`、`L.make()` の全バイト範囲を新たに照合する。依存の名前 `Tk`・`Words` は期待の文に残る。 |

試験用の `typeck::test_support::check_files` は、読み込みの後に `resolve_files` でもう一度読み込んでいた。今は、一度の読み込みの結果と ID の生成器を `resolve` にそのまま渡す。前段に誤りがあれば後段へ進まない点は同じである。`memfs` と `test_support` はどちらも `#[cfg(test)]` のモジュールなので、`load_project_files` の公開範囲の変更は本番のコードに及ばない。期待を緩めた箇所は見つからなかった。

### 新しい所見

新しい所見はない。

- 情報: リファレンスの 2142 行は単体の指定の結果を E0932 だけで説明している。`r70.b-fix/results.md` の実 CLI の照合では、同じ例で E0932 のほかに `import Textkit.Slug` の E0318 も出る。文は誤りではないが、二つ目の診断も出ることを D10 で一言足すかを検討するとよい。
