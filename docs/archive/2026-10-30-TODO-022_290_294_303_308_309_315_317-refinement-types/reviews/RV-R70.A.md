# RV-R70.A のレビュー

- 日付: 2026-11-27
- 担当: Claude（Opus）
- 対象: 枝 `m014/r70.05` の先頭 `2656c3362fc859ba7e0b97c26a189d1569bf000f`（R70.01〜.05 を順に重ねたもの。単位のコミットは `c8dc68db7`・`2c46dac09`・`4e67bd734`・`4a656ff9c`・`2656c3362`）
- 基準: `6bb207274fdf4302982bb3c5d21e5b4db018cc83`（R70 の開始版）
- 方法: `git diff 6bb207274 2656c3362` の処理系・試験・期待・記録をすべて読み、変更の周辺（`modules/find.rs`・`runtime/run.rs::run_input`・`cli/tools/package/mod.rs::{document,validate}`・`syntax/parser/{mod,decls}.rs`）を `git show` で読んだ。cargo・lake・全比較は実行していない。以下の「実行しないと分からない」は、コードを辿った推定であり再現は未確認である。パスは `<repo>/crates/benitoite/` からの相対で書く。

## 所見

件数は重 0、中 3、軽 5、情報 6。

### 中

#### M1 `package add/update` が、従来は構文の誤りで断っていた設定の誤りを通す（実行しないと分からない）

- 場所: `src/syntax/parser/header.rs::{field,check_field}`（R70.02）と、変更していない `src/cli/tools/package/mod.rs::{Context::document,validate}`。
- 問題: 基準版では、入口や `package.bnt` の `dependency` ブロックに `proof-steps "1"` を書くと構文段の E0201、入口の `limits` は E0201 になり、`package` の編集は `Context::document` の構文検査（`formatter::is_syntax_error`）で必ず断っていた。R70.02 以降はこれらを構文として受け入れ、E0931・E0930 は読み込みの段で出る。ところが `validate` は、編集する別名のブロックの中か `aliases` が空の場合だけを関係する誤りとし、ほかの位置の誤りを報告しない。このため、別の依存を `add`・`update` すると、置き場所違いや範囲外の上限を残したまま編集が成功すると読める。上限の区画を受け付けたことに伴って、既存のコマンドが誤りを断らなくなる変化である。
- 根拠: `package/mod.rs` の `document()` が拒否するのは構文の誤りだけである。`validate()` の `relevant` は `dependency_config || (is_document && (target_block || aliases.is_empty())) || E0911` であり、`HeaderItem::Limits` の誤りも、編集しない依存のブロックの誤りも `target_block` にならない。
- 再現の入力の案: (a) `main.bnt` に `dependency A\npath "a"\nproof-steps "1"\nend dependency\n` と main を置き、`benitoite package add B ./b`。(b) `package.bnt` に `limits\nproof-steps "0"\nend limits\n` と既存の依存 A を書き、`benitoite package update A`。(c) `main.bnt` の先頭に `limits\nend limits\n`。基準版はいずれも終了 2（E0201）、候補は終了 0 になると予想する。
- 修正案: R70.08 の「編集後の設定誤りは aliases 絞り込みの外に落とさない」の範囲に、E0930・E0931 と `limits` の E0901・E0902 を、編集の別名によらず関係する誤りとして扱うことを明記する。上の三つの入力を `tests/package_command.rs` の対照に加える。群 A を段末まで `san_benito` に入れない（J-R70-13）ので、群 A の中で直すことは必須ではない。ただし .08 の完了条件に含めることを取りまとめが確かめる。

#### M2 `path_env_is_fixed_once_from_entry` の入力を変えたため、`EntrySpec.root` を誤って使う退行を捕まえられなくなった（読めば確定）

- 場所: `src/runtime/run.rs` のテスト `path_env_is_fixed_once_from_entry`（R70.04）。
- 問題: 基準版では `root: ".."` とし、`run_input` が返す Root が `base/scripts`（リンクを解決した実ファイルの親）であることを確かめていた。`root` と期待が異なるので、実装が `entry.root` を Root に使うと失敗する試験だった。候補は `root: "../scripts"`、`direct_entry` も `root: base.join("scripts")` にした。どちらも期待と同じ場所を指すので、この区別が消えた。`entry_spec("entry.bnt")` が実際に返す根は `.` であり、`../scripts` はどの入口の構築でも生じない値である。R70.19 は単体では実ファイルの親、project では指定の根を使う切り替えを入れるので、単体で `entry.root` を使う誤りを検出する試験が要る。
- 根拠: `run_input_with_home` は `entry.path` の正規化の親だけを使い、`entry.root` を読まない（`git show 2656c3362:crates/benitoite/src/runtime/run.rs` の 165〜215 行）。R70.04 の results.md は「実ファイルの親を根にした」と書くが、試験の検出力が下がることには触れていない。
- 再現の入力の案: `run_input_with_home` の Root を `scope_path(&std::fs::canonicalize(&entry.root)?)` に変えた一時コピーで、この試験を実行する。候補では成功し、基準版の入力では失敗すると予想する。
- 修正案: `root` を `entry_spec` と同じ `"."` にする（期待の `base/scripts` と異なる）。`direct_entry` は `..entry` で `root` を受け継ぎ、`requested` だけを変える。results.md にこの入力の理由を一文で残す。

#### M3 `directory_walk_formats_package_settings` から `fmt --check` の確認を外した理由が記録にない（実行しないと分からない）

- 場所: `tests/fmt_command.rs::directory_walk_formats_package_settings`（R70.02）。
- 問題: 基準版の二度目の手順は `fmt --check .` が終了 0 になることを確かめていた。候補ではこれを二度目の `fmt .` とバイト列の比較に置き換えた。冪等性は確かめているが、`limits` を含む `package.bnt` に対する `--check` の経路の検査が消えた。`--check` が新しい区画で失敗したため置き換えた可能性を、記録から否定できない。R70.02 の results.md は「二度目の実整形で同じバイト列になる」とだけ書き、`--check` を外したことに触れていない。
- 根拠: `git diff 6bb207274 2656c3362 -- crates/benitoite/tests/fmt_command.rs`。
- 再現の入力の案: 試験の作る `package.bnt`（`limits` を含む整形済みの内容）で `benitoite fmt --check .` を実行し、終了 0 かを見る。
- 修正案: 二度目の `fmt .` に加えて、元の `fmt --check .` の確認を戻す。失敗するなら整形器の不具合として処置する。

### 軽

#### L1 `run` の `CheckRequest` に WASM の CLI 指定を渡していない（読めば確定、表示への影響は後続）

- 場所: `src/cli/mod.rs::prepare_script`、`src/cli/tools/test_runner/mod.rs::prepare`（`CheckRequest::without_overrides`）。
- 問題: `prepare_script` が作る `LimitOverrides` は `max_call_stack` だけを持つ。`run --wasm-memory=128MiB .` の入口設定に `wasm-memory "64MiB"` があると、`CheckResult.limits.wasm_memory` は `64MiB`・`entryPackage` になる。実際の外部の実行は CLI の 128MiB を使う。実行の `test` も `without_overrides` で解決する。いまはこの値をどこにも表示しないので、誤った値は見えない。S14 の `memory_text`/`transfer_text` が未実装で、字面を持つ型がないことが原因である。
- 再現の入力の案: 上の入力で `pipeline::check_reachable_with_details` の結果の `limits` を見るテストを作る。
- 修正案: .20（S20）か .21 の起動依頼に、実行の経路では WASM の三つと `--max-call-stack` を一組の `LimitOverrides` として `CheckRequest` に渡し、同じ値を VM・外部・実行前の確認へ使うことを完了条件として書く。それまで `CheckResult.limits` を実行の経路で表示しない。

#### L2 単体の指定でも隣の設定を読む暫定の挙動と、その対照（.06 への申し送り、読めば確定）

- 場所: `src/modules/load.rs::load_with_limits` の入口の `read_config`、`src/cli/check_report.rs::value`。
- 問題: `form` を見る分岐がまだなく、`check --report=json main.bnt` も隣の `package.bnt` の `limits` を読んで `entryPackage` と報告する。D46 の「project として実行するときだけ効く」と異なる。また R70.03 で同名のディレクトリを不在と扱わなくしたので、単体の指定でも隣に `package.bnt/` のディレクトリがあると E0101 になる。基準版は成功していた。どちらも .06 の範囲であり、統合の枝だけにある暫定の挙動である。
- 修正案: .06 の試験に、単体の指定の報告の `limits` が `default`/`commandLine` だけになることと、隣の `package.bnt` がディレクトリでも単体の指定が成功することを加える。checks.md「設定と表示の反例の固定」の「隣に E0930 になる設定」の行と同じ表に置けばよい。

#### L3 未接続の欄を読む代わりの分解の束縛（読めば確定）

- 場所: `src/pipeline.rs::check_stages_counted` の `proof_attempts: _proof_attempts` と `ProofLimits { entry: _entry, dependencies: _dependencies, dependency_owners: _dependency_owners }`。
- 問題: 使わない欄を分解で束縛し、`dead_code` を避けている。R70.01 の停止の記録は「仮の呼び出し」を避けると書いており、分解の束縛はそれと同じ働きをする。`#[allow]` ではないので規約違反ではない。ただし .13 で接続し忘れても lint は警告しない。
- 修正案: .13・.15 の起動依頼に「この分解を取り除き、所有者の検索と記録の要求を接続する」と書く。R70.05 の results.md の「省略と不変条件」の行に、lint を避ける目的もあることを一言加える。

#### L4 E0931 の修正案の有無を確かめる試験がない（読めば確定）

- 場所: `src/modules/package.rs::check_misplaced_limit_fields` の `help("limits")`。試験は `tests/cli_process/limit_reports.rs::limits_headers_are_rejected_outside_their_config_block`。
- 問題: S31 の「移す案内はその場に書ける場合だけ」を実装した分岐だが、上の試験は `helps` を照合していない。`command_line_limit_does_not_mask_invalid_project_settings` が `helps == []` を見るのは、`parse_config_limits` の経路（依存の `limits` の入口限定鍵）だけである。案内を常に付ける退行も、常に外す退行も通る。
- 再現の入力の案: (a) 入口の `package.bnt` の `dependency` ブロックの `proof-steps "1"`（案内あり）。(b) 依存の `package.bnt` の `package` ブロックの `wasm-memory "1MiB"`（案内なし）。(c) 依存の `package` ブロックの `proof-steps "1"`（案内あり）。(d) `main.bnt` の `dependency` ブロックの `proof-steps "1"`（案内なし）。
- 修正案: 既存の表の各行に期待する `helps` の欄を足し、(c)・(d) の二行を加える。

#### L5 設計書 06-01 と実装の差（反映の時期の確認、読めば確定）

- 場所: `docs/design/06-tooling/06-01-cli.md` の 320・393・430 行付近。
- 問題: 06-01 は `test --check` の `limits` を「既定値を示す」とし、報告の `limits` を「使い方の誤りを除き」常に置くと書く。実装は、読み込みを終えなかった入口と読み込みが失敗した `check` の報告で `null`、設定があれば `entryPackage` を出す。S21・S22 と検査の期待（`test_reports.rs`・`test_command.rs`）は新しい挙動に合わせてあり、設計書だけが古い。ディレクトリ指定の `root` の綴りも、`dir/` を指定すると基準版の `dir` から `dir/` に変わる（S09 の決定どおり）。
- 修正案: 段末の設計書の反映（D10）で 06-01 の三箇所と `root` の綴りを書き改める。反映を受け持つ単位を取りまとめが units.md に明記する。

### 情報

#### I1 受理・拒否・診断の変化の一覧（`limits` の受け付けと拒否以外）

コードを辿って確かめた変化を挙げる。いずれも S01・S28〜S33・R70.03 の完了条件に沿う意図した変化だが、差分の一覧として残す。

| 入力 | 基準版 | 候補 |
|---|---|---|
| `dependency`・`package` ブロックの既知の上限の鍵（例: `proof-steps "1"`） | 構文段の E0201（`-` の位置） | 読み込みの段の E0931（鍵の位置）。設定の役割で書ける鍵なら修正案付き |
| 入口・import 先の先頭の `limits` | E0201 | E0931（開きの語） |
| 宣言の後の単独の `limits` の行 | 宣言として読めず E0201 | E0252（遅いヘッダ）。ブロックは捨てる |
| 未閉じの `dependency`/`package` の後の単独の `limits` の行 | 欄として読み E0201 | 次のヘッダとして区切り、閉じ忘れの診断 |
| `package.bnt` という名前のディレクトリ（入口側／依存側） | 不在として無視／E0917 | E0101／E0916 |
| `fmt` で上の各入力を整形 | 構文の誤りで終了 2 | 整形して終了 0（`fmt` は設定を評価しない） |
| `check --report=json` の読み込み失敗、`test --check` の読み込み前に止まった入口 | `limits` に既定値 | `limits` は null |

#### I2 E0912 の期待の照合

`git diff --stat 6bb207274 2656c3362 -- '*.diag.json'` で変わったのは 2 件だけである。新旧の大きさと SHA-256 を `git show` で計算し、R70.02 の表と一致することを確かめた（363/`b51bd2a8…fd663`→373/`996caa7b…f4f78`、387/`ed4566af…19b716`→397/`434f5e21…2108c`）。差は `message` だけで、主位置・ラベル・終了 2 は変わらない。

#### I3 S08 の置き場所

`ProofLimits` と `resolve_limits` は `pipeline.rs` の `pub(crate)` にある。S08 はモジュールを指定しておらず、取りまとめの改め（R70.05 の行）にも合う。`proof_limit_for_module` は .13 の担当で、まだ置いていない。

#### I4 E0932 の定義

E0932 は診断の表にだけあり、まだ出していない（.06 の担当）。R70.02 の申し送りと一致する。

#### I5 依存の値と実行の上限

`resolve_limits` の実行の四上限は `loaded.entry` と CLI だけから作り、`loaded.dependencies` を読まない。依存の値が実行の上限に混ざらないことを、コードと `resolved_limits_preserve_source_when_values_are_equal` の両方で確かめた。

#### I6 `limit_key_ahead` の `.ok()?`

位置の変換と UTF-8 の検証に失敗すると鍵として結合しない。この場合は構文診断（E0201）に進み、値を補わない。ASCII の識別子の字句では失敗しない。

## 観点ごとの確認の要約

1. 受理と拒否の変化: 構文（`header_ahead`・`parse_header`・`parse_limits`・`field`・`check_field`・`string`）、読み込み（`read_config` の不在の判定、`header_valid`、ハッシュの照合の条件、所有者の内部診断）、報告（check と test --check の `limits`）を読んだ。意図しない変化は M1（package 編集）だけである。意図した変化は I1 に挙げた。構文の誤りがある設定は値を検証せず、ハッシュの照合は従来のヘッダ検査の結果で行う。E0919 と E0930 が同時に出る形を試験が確かめている。
2. 黙って弱める形: 変更したすべての `unwrap_or`・`ok()`・`filter_map`・`continue`・`=> None` を読んだ。CLI の `setting.unwrap_or("")` は誤りの文言に値を埋めるだけである。`parse_size` の `.ok()?` は旧来の `Option` の互換である。`Limits => None` と doc の `continue` は、パッケージ名・依存の抽出と仮入口への写しから除くだけで、診断は元の入口に残る。既定値に落とす箇所は、解決で未指定の鍵に既定を当てる `resolve_size`・`proof_limit` だけであり、読み込みに誤りがあれば解決を呼ばない。`LoadedLimits` の `Default` は誤りのある読み込みでだけ空のまま残り、選択に渡らない。暫定の弱めは M1・L2。
3. 決定と署名との一致: U09（依存は自身の値→CLI→既定、入口限定の鍵は E0931）、D46（allow-effects は E0901、四上限は入口だけ）、J-R70-1（`proof-steps` の隣接の連結、lexer・予約語は不変）、J-R70-2（非文字列・補間・欠落は E0201、形式・範囲は E0930、置き場所は E0931、未知・重複は E0901・E0902）が実装と一致する。S02〜S09・S11 の名前・型・公開範囲・派生の性質を照合した。S03・S04 の `parse_steps`・S06 は .03、S08 の `resolve_limits` は .05 にあり、取りまとめの改めと一致する。E0912 の主文、E0930・E0931・E0932 の主文とラベルは S30〜S33 の文字列と一致する。
4. 未接続の扱い: 型検査は従来の既定の証明上限を使い、報告の `proofSteps.limit` は `default` のままである。設定の `proof-steps "1"` を置いても `default` であることを `limits_report_command_line_values_and_defaults` が確かめている。報告の `limits` は選択した値と出どころであり、適用済みとは書いていない。依存の値は実行の上限に入らない（I5）。実行の経路の選択の誤りは L1。
5. 試験: 新しい試験は、設定の値の境界（u64::MAX・`00018446744073709551615`・`0001KiB`・`1048576`・`4GiB`、および 0・桁あふれ・`1048575`・`4294967297`・積のあふれ）、E0901・E0902・E0930・E0931・E0201 の主位置と補助位置、同名パッケージの所有者、ハッシュの誤りとの併存、読めない設定を覆う。CLI の値は燃料の 0・1・u64::MAX・その次、サイズの 1MiB・4GiB と外側を覆う。どの単位も変更前に失敗させた記録がある。本番の差し込み口は加えていない。不足は M2・M3・L4。
6. ゴールデンの証拠: I2 のとおり一致し、ほかの `.diag.json` の変更はない。生成された `skill/references/diagnostics.md` の差分は診断の表の変更と対応する。
7. 規約: 本番の新しいコードに `unwrap`・`expect`・添字・数値の `as`・`#[allow]` はない。英語の文は `diag::codes` と `modules::text`・`parser::text` にある。内部診断の説明文は規約の例外の範囲である。コメントは日本語で、引いた設計書の 19 の節がすべて存在する。作業の ID を引くコメントはない。`static NO_OVERRIDES` は不変であり、大域の可変状態ではない。気になる点は L3。
8. 記録: 各 results.md の変えたファイル・署名・申し送りは差分と一致する。本番と試験の行数は .03・.05 で一致を確かめ、.01・.02・.04 は数え方（同じファイルの中のテストの扱い）の範囲で整合する。E0912 の表は I2 で一致した。記録にない変更は M2 の入力の意味と M3 の `--check` の削除である。

## 処置の確認（`f8f532e5a`）

- 日付: 2026-11-27
- 担当: Claude（Opus）
- 対象: 枝 `m014/r70.a-fix` の `f8f532e5a23b09af214cc513a4ec21124923abc7`
- 基準: `4a378e016eab5b3ef700f0c679a978455aaf56e4`
- 方法: `git diff 4a378e016 f8f532e5a` の全体、[処置の記録](RV-R70.A-handling.md)、`r70/r70.a-fix/results.md` を読んだ。`cli/tools/package/mod.rs` は `validate` の呼び出し元（`add`・`update`・`move_header`）と `formatter::is_syntax_error` まで辿った。cargo は実行していない。

### 所見ごとの確認

| 所見 | 結果 | 確かめた内容 |
|---|---|---|
| M1 | `add`・`update` は閉じた。`move` は残る（N1） | `validate` の `project_limit_error` は、`Entry`・`Config` のモジュールの E0930・E0931 と、`limits` ブロックの中の E0901・E0902 を、別名や文書によらず関係する誤りにする。別名の外の位置（入口の別の依存ブロック、入口の `limits`、編集先の外の設定の値）は拒否に戻る。別名なしで更新対象がない場合は、新しい `validate(project, &[], …)` が拒否する。試験の各行は `existing` にハッシュがないので、`update` の別名なしの行がこの経路を通る。範囲外の値は E0930 で拒否する。正しい設定の受理は狭まっていない。追加の条件は上の四つの符号に限り、正しい設定はこれらを出さない。`documents` が空の呼び出しは新しい一箇所だけで、既存の呼び出しの判定は変わらない。依存パッケージ自身の設定の誤りの扱い（対象の別名だけ）は、基準版でも構文段で同じ絞り込みを受けていたので戻すべき拒否はない |
| M2 | 適切 | `root` を `.` にし、`direct_entry` も受け継ぐ。子プロセスの作業ディレクトリは `base/cwd` なので、`.` は `base/cwd`、期待の Root は `base/scripts` となって異なる。`entry.root` を Root に使う退行は失敗する。記録には一時変更での失敗も残っている |
| M3 | 適切 | `fmt --check .` の終了 0 と、ファイルが変わらないことの確認を戻した。二度目の実整形の確認も残した。修正前でも `--check` が通ったことが記録にあり、隠れた不具合はなかった |
| L4 | 適切 | 五行で `helps` を照合する。入口の設定の `dependency` の `proof-steps`、入口の設定の `package` の `wasm-memory`、依存の `package` の `proof-steps` は案内あり。依存の `package` の `wasm-memory` と `main.bnt` の `dependency` の `proof-steps` は案内なし。常に付ける退行も、常に外す退行も失敗する |
| L1 | 適切 | .20 に一組の `LimitOverrides` を渡すこと、.21 に同じ値を実行前の確認に使うことと、それまでは表示しないことを書いた |
| L2 | 適切 | .06 の行に、単体の指定の出どころと、隣の設定がディレクトリの場合を書いた |
| L3 | 適切 | `ProofLimits` の分解は .13、`_proof_attempts` は .15 の行にある。どちらも接続する単位と一致する |
| L5 | 受け入れる（軽い注意あり） | .25 の行に D10 の反映として書いた。.25 は既定値の変更を受け持つ単位なので、段末の取りまとめが設計書の反映の一覧に 06-01 の三箇所を載せることを確かめるとよい |
| I1〜I6 | 変更なし | 記録の扱いと一致する |

### 新しい所見

#### N1（中、実行しないと分からない）`package move` が上限の値の誤りと重複を通す

- 場所: `src/cli/tools/package/mod.rs::move_header`。
- 問題: `move` は `validate` を呼ばない。合成した設定には `check_header(&config.module, ModuleKind::Config)` だけを適用する。この検査は `limits` の未知の鍵（E0901）と置き場所（E0931）を見るが、値の検証（`parse_config_limits` の E0930）は行わない。重複の E0902 は構文解析が出すものの、`Context::document` は `is_syntax_error`（E01・E02 だけ）で絞るので通る。基準版の `6bb207274` では入口の `limits` が E0201 になり、`move` は必ず断っていた。M1 と同じく、構文として受け付けたことで既存のコマンドが誤りを断らなくなる変化である。
- 再現の入力の案: (a) `main.bnt` の先頭に `limits\nproof-steps "0"\nend limits\n`、設定なし。(b) `limits\nproof-steps "1"\nproof-steps "2"\nend limits\n`。(c) `package.bnt` に `language "…"\nlimits\nend limits\n` があり、`main.bnt` にも `limits\nend limits\n`。それぞれ `benitoite package move main.bnt` を実行すると、終了 0 で不正な `package.bnt` を書くと予想する。基準版はいずれも終了 2 である。
- 修正案: `move_header` の `check_header` の後で、合成した設定に `settings::parse_config_limits(&config.module, ConfigRole::Entry)` を適用する。あわせて、合成後の構文解析の E0902 も報告する。上の三つを `tests/package_command.rs` に加える。群 A の処置で直すか、.08（`move` を名指ししている）の完了条件へ移すかを取りまとめが決める。

#### N2（軽、実行しないと分からない）更新対象がない `update` が、主位置のない誤りでも失敗するようになった

- 場所: `validate` の `relevant` の `diagnostic.primary.as_ref().is_none_or(…)`。新しい `update` の `blocks.is_empty()` の経路から呼ぶ。
- 問題: 基準版の `update` は、更新対象がなければ読み込みをせずに `NO_UPDATES` を返していた。修正後は全体を読み込み、主位置のない誤り（主位置のない E0101 や内部の診断）は `is_none_or` で常に関係する誤りになる。上限と無関係な読み込みの誤りで、何もしない `update` が終了 2 になりうる。処置の記録の「既存の個々の依存まで検査対象に加えない」という意図より広い。
- 修正案: 意図どおりの挙動かを決め、どちらかを results.md に書く。上限の誤りに限るなら、`documents.is_empty()` の場合は主位置のない診断も `project_limit_error` だけで判定する。

#### N3（軽、読めば確定）正しい設定の対照が試験に入っていない

- 場所: `tests/package_command.rs::package_edits_reject_project_limit_errors_outside_the_target_alias`。
- 問題: 記録の表の「対照（有効な値）」（`limits\nproof-steps "1"\nend limits\n` と既存の依存）は手で実行しただけで、試験の行にない。`project_limit_error` を広げて正しい `limits` まで拒否する退行を捕まえられない。
- 修正案: 同じ試験に、三つのコマンドが終了 0 になり、`limits` の区画をそのまま保つ対照を一行足す。

### 結論

M2・M3・L1〜L5 の処置は適切である。M1 は `add`・`update` について閉じた。同じ原因の `move` の経路（N1）が残る。N1 の扱いを決めれば群 A の処置を閉じてよい。N2・N3 は軽く、.08 で扱ってもよい。
