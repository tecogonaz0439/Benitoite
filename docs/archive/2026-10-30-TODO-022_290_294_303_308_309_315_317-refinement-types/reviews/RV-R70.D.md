# RV-R70.D のレビュー

- 日付: 2026-11-28
- 担当: Claude（Opus）
- 対象: 群 D（R70.18〜R70.23 と R70.27）を取り込んだ統合の枝の先頭 `620127a0c91e34c79b0c8d179ec1f33bbc48a8f5`
- 基準: 群 C を閉じた統合の枝の記録 `7964c14415db3fe6783c41bb8db4808e351c56ab`
- 方法: `git diff 7964c1441 620127a0c` と単位のコミット 7 件、各単位の results.md を読んだ。ビルド・試験・lake・全比較は実行していない。以下の「読めば確定」はソースと試験の本文から確定する所見、「実行で確認」は実行しないと確定しない所見である。

## 所見

### 重

#### H1 `--work`・`--tmp` に、まだ存在しないディレクトリを登録できる（読めば確定）

- 場所: `<repo>/crates/benitoite/src/runtime/run.rs` の `resolve_run_bases_with_home` の `directory` と `canonicalize_registration`。`<repo>/crates/benitoite/src/runtime/run/tests/registered_bases.rs` の `registered_run_input_preserves_entry_root_and_script_directory_snapshot`（`future` の節）。
- 問題: `canonicalize_registration(path, directory = true)` は、`symlink_metadata` が `NotFound` を返すあいだ親へ上り、存在する最長の親がディレクトリであれば、欠けた要素を足した値を受理する。このため `--work=/存在するディレクトリ/未作成/入れ子` が成功する。試験も `work: …/future/nested`、`tmp: …/future` を受理し、作られないことを確かめている。r70.19 の実 CLI の 3 コマンドの 3 件目も「リンクの下の未作成のディレクトリの受理」を確かめている。
- 根拠: S17 は「work/tmp は exact の既存ディレクトリのみ」と書く。未作成の幹を既存の親から正規化して登録する案（J-R70-5 で確認）は、同じ段落で「秘密の範囲は…」に続く文であり、secrets の幹についての規則である。D54 も「`work`・`tmp` は起動側が明示する既存 directory」とし、「基準自身のリンクは実行前に一度解決し固定する」と定める。未作成の基準は、固定の時点で自身のリンクを解決できない。実行中か実行前に誰かがその場所をリンクとして作ると、σ の語は変わらないまま、OS の入出力はリンク先へ進む。D54 が固定を約束する対象（基準自身のリンク）がこの形では固定されない。
- 再現の入力の案: `mkdir w; benitoite run --work=$PWD/w/absent main.bnt`（`main.bnt` は `File.Read["{work}/**"]` を宣言する）。今の実装は終了 0 で実行する。続けて `--preflight=json` で `pathBases.work.path` が `…/w/absent` と表示されることを見る。
- 修正案: `directory = true` のときは、欠けた要素があれば `NotFound` 相当の登録の誤り（終了 2）とする。存在しても実体がディレクトリでなければ今どおり拒否する。`registered_bases.rs` の `future` の節は、work/tmp を拒否する行と、secrets の未作成の幹を受理する行に分ける。work/tmp でも未作成を許すのが設計者の意図であれば、S17・D54 と 02-09 を改め、未作成の基準のリンクを固定できないことを保証の範囲（07-01）に書く判断が要る。どちらにするかを設計者に問う。

### 中

#### M1 実行前の確認の有無で、`--wasm-stats` と対象の記録が変わる。R0302 で実行しなかった対象を適用済みとして数える（読めば確定）

- 場所: `<repo>/crates/benitoite/src/cli/tools/test_runner/mod.rs::execute_test`、`<repo>/crates/benitoite/src/cli/tools/test_runner/docs/execute.rs::execute_example`（doc の main）、`<repo>/crates/benitoite/src/cli/mod.rs::execute_script`。
- 問題: test と doc は、`write_preflight` が R0302 の `RunEnd` を返した後でも `execution_options` を呼び、`WasmStatistics.targets` にその対象の上限を積む。run は `--preflight` を付けると R0302 を確認の前に返し、`statistics.execution` を呼ばない。`--preflight` を付けないと `statistics.execution` を呼んでから `run_entry` で R0302 になる。その結果、同じ入力でも `--preflight` の有無と run/test の別で、`--wasm-stats` の `limits`・`overrides`・`targetLimits` が変わる。test では、起点が足りず VM を起動しなかった対象の値が `targetLimits` に入り、他の対象と値が違えばトップレベルが null になる。run の確認ありの経路は `dev_alloc_stats` の行も出さない。
- 根拠: S20「値は実際に適用した値」、units.md の R70.20「読んだ値を適用済みにしない」、J-R70-6「表示して自動続行」（確認の有無で実行の結果の報告を変えない）。`run_preflight_matches_checked_limits_and_fixed_bases` は R0302 の行で確認の有無の出力の一致を比べるが、`--wasm-stats` を付けていないので、この差を捕まえない。
- 再現の入力の案: `test --wasm-stats --wasm-memory=…` で、P は `{work}` を要する試験（`--work` 未登録で R0302）、Q は通常の試験とし、P と Q の package.bnt の `wasm-memory` を変える。`--preflight=json` の有無で標準エラー出力の統計の行を比べる。run では `--wasm-stats --secrets=…` で R0302 になる入口を、確認の有無で比べる。
- 修正案: `check_run_bases` を通った後、実際に VM へ渡す直前だけで `statistics.execution` を呼ぶ。そのために、確認なしの経路でも `check_run_bases` を CLI 側で先に呼ぶか、`execution_options` の呼び出しを準備の結果の分岐の `None` の側へ移す。run の確認ありの R0302 の早い戻りも、確認なしと同じ後処理（統計・開発用の行）を通す。試験は R0302 の行に `--wasm-stats` を加え、確認の有無で出力全体が一致することを確かめる。

#### M2 起点の登録・実行前の確認・project の root の変更が、設計書と `--help` にない。D10 への申し送りにも載っていない（読めば確定）

- 場所: `<repo>/docs/design/02-impl/02-09-runtime.md`「パスの起点の固定と実行の準備」、06-01「オプション」、`<repo>/crates/benitoite/src/cli/mod.rs::text::USAGE`、`<repo>/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r70/r70.23/results.md`「D10・V10 への申し送り」。
- 問題: 02-09 は今も「root は入口ファイルを canonicalize した親」「work・tmp・secrets は `run_input` では未指定」と書く。群 D は project の root を指定したディレクトリの正規化に変え、`run_input_registered`・`RunBases`・`check_run_bases` を加えた。06-01 と `--help` には `--work`・`--tmp`・`--secrets` がない（`--preflight` は help にある）。r70.23 の申し送りの表は実行形と W0406 の照合だけを渡し、設計書の該当の節と help の欠けを渡していない。
- 根拠: AGENTS.md「改造の進め方」4、plan.md の D10「実装済み design」。群 D の範囲外の作業だが、渡し先がないと D10 で漏れる。
- 再現の入力の案: `benitoite --help` に `--work` が現れないこと。`git grep -n "work・tmp・secrets は" docs/design`。
- 修正案: 処置の文書で、D10 の入力に「02-09 の root（単体と project）と登録・固定・確認の順」「06-01 の `--work`・`--tmp`・`--secrets`・`--preflight` と非実行での拒否」「`runPreflight` 版 1 の形」「`--wasm-stats` の `targetLimits`」を加える。`--help` に三つの登録の行を加えるのは小さいので、処置の単位で加えて `cli_process_contracts` の help の照合に行を足してもよい。

### 軽

#### L1 起点の登録の誤りを報告する時点が run と test で違う（読めば確定）

- 場所: `<repo>/crates/benitoite/src/cli/mod.rs::execute_script`（型検査とコンパイルの後に `run_input_registered`）、`<repo>/crates/benitoite/src/cli/tools/test_runner/mod.rs::Runner::new`（入口の検査の前に `resolve_run_bases`）。
- 問題: 同じ `--work=/不在` でも、run は型の誤りがあれば E 系の終了 2 を先に出し、検査を通った後に登録の誤りの終了 2 を出す。test は検査の前に登録の誤りの終了 2 を出す。どちらも VM を起動しないので安全上の問題はないが、利用者と LLM が読む最初の誤りの順が違う。
- 根拠: S18 は順を定めていない。J-R70-5・D54 は「起動側が明示する」値の誤りを実行の準備で扱う。
- 修正案: どちらかに揃えるか、06-01 に順を書く（D10）。揃えるなら、run でも検査の前に `resolve_run_bases` を一度呼び、入口の root だけを後で加えるのが S34 の分け方に合う。

#### L2 wasm の測定記録の `command` が、削除済みの一時パスだけを指す（読めば確定）

- 場所: `<repo>/tools/bench/wasm_bench.py::prepare_entries`・`suite.script`・`probe`。
- 問題: 依存付きの 6 本の記録の `command` は `target/benitoite-wasm-…/json-c` を指し、起動の後に消える。元の台本（`tools/bench/wasm/json-c.bnt`）と依存先の解決結果は記録に残らない。測定 ID・引数・cwd は保たれており、計時と結果の一致には影響しない。
- 根拠: J-R70-12「元のスクリプト名を測定名に残し」、units.md の R70.27「測定 ID・引数・cwd・依存先・結果は保つ」。依存先は記録から確かめられない。
- 修正案: 行に `source`（元の台本のリポジトリ相対パス）と `dependency`（解決した依存先のリポジトリ相対パス）を加える。既存の結果のファイルは変えない。

### 情報

#### I1 群 A の L1 は閉じた

run は `WasmOptions::overrides` で `--max-call-stack` と WASM の三つを一組の `LimitOverrides` にして `CheckRequest` へ渡す。実行前の確認・VM（`execution_vm_config`）・外部の実行（`WasmStatistics::execution`）は同じ `checked.limits` を使う。test と doc は `Runner::new` で同じ組を作り、各 Target は自身の `checked.limits` を使う。`limits_and_bases_reach_run_test_and_doc` は四上限それぞれを package の低い値で R0901・R0905・R0904・R0905 にし、CLI の高い値で成功させる。混合の `targetLimits` と同一上限の旧形も確かめている。

#### I2 W0406 の案内の追加文は `{home}` の場合に触れない

追加の「The entry sets `{root}`, and the working directory sets `{cwd}`」は、`{home}` と `{cwd}` の組（ゴールデンの 3 件目）でも同じ文を出す。誤りではないが、D10 で案内の例を書くときに `{home}` の出どころ（起動側の HOME）を補うか検討してよい。

#### I3 W0406 のゴールデン 4 件の新旧の大きさと SHA-256 は記録と一致する

`git show` で基準と対象の 4 ファイルを計算し、`r70/r70.23/results.md` の表の 8 値（2765/2960、2617/2812、2961/3156、2885/3080 と各 SHA-256）と一致した。差分は help の文だけであり、符号・重大度・主位置・補助位置・注記・終了状態は変わっていない。

## 観点ごとの確認の要約

1. 安全と権限: 登録の字句は `PathPattern`/`Path::parse` で `..`・`.`・空要素・末尾のスラッシュ・逆斜線を、`registration.rs` で `?[]{}` を拒否する。`~user/x`・`$HOME/x`・`${X}/x` は展開せずに拒否し、試験もある。壊れたリンク・リンク切れの下・ファイルの下・検索権限のない親は登録の誤りになり、cwd や一時ディレクトリで補わない。非 UTF-8 の引数と HOME は拒否または未束縛にする。秘密の値は、使い方の誤り・解決の誤り・確認（件数だけ）・check の余分な引数の表示に出ない。必要な起点が未登録なら `check_run_bases` が VM の前に R0302 を返す（run は確認の前にも）。allow-effects は run では検査の段で、test/doc では全対象の準備の後にまとめて照合し、確認と実行はその後である。work/tmp の未作成の受理が H1。
2. 上限の一致: 群 A の L1 は閉じた（I1）。明示の低い値は正規化されず VM と外部へ届く。依存の値は実行の上限に入らない（`resolve_limits` は群 A のまま）。test の Target ごとの上限は保たれ、`--wasm-stats` は J-R70-14 の形である。R0302 の対象を統計に積む点が M1。
3. 実行の形: ファイル指定・暗黙の run・シェバンは単体のまま隣の設定を読まず、警告もしない。ディレクトリ指定は設定と依存を読み、不正な設定は E0930 になる。単体で依存を書くと E0932 で案内はディレクトリ指定。`--root`・`--project-root` は未知の指定として終了 2。
4. 実行前の確認: `--preflight` を付けたときだけ標準エラー出力に出る。既定の出力は変わらない。書き込みの失敗は終了 1 で、run も test/doc も実行しない（`preflight_write_failure_does_not_execute_target`）。`executed:false` は報告の時点の値として固定である。E0512・R0302・W0406 の deny では出さず、出力は確認なしと一致する。check・test --check・fmt は `--preflight` を断る。
5. 受理と拒否: 意図した変化（登録・確認の受理、非実行での拒否、`--max-call-stack` の字面の保持）のほかに、検査の受理・拒否・符号・主位置・終了状態の変化は見つからなかった。E0475 の説明と W0406 の案内の変更は文だけである。ゴールデンの表は一致した（I3）。
6. VM・heap・値の保持: `src/vm`・`src/runtime/heap` の変更はない。`runtime/run.rs` は実行の入力の作成と準備の検査だけを変えた。ヒープの検査は要らない。
7. wasm のベンチマーク: 一時のプロジェクトは計時の前に一度作り、同じ起動で使い回し、`TemporaryDirectory` の終わりで消す（計時の外）。`target/` の下なので追跡されない。想定外の先頭項目と依存の有無の食い違いは準備で失敗し、測定の失敗の扱い（`accept`）は変えていない。記録の出どころが L2。
8. 規約と記録: 本番コードに新しい `unwrap`・`expect`・添字・`as`・lint の例外はない。`unwrap_or` 等で誤りを落とす箇所も見つからなかった（HOME の未束縛は S18 の指定どおり）。S19 の `Box` は承認の記録と一致する。記録の主張は差分と一致する。ただし r70.19 の記録は work/tmp の未作成の受理を S17 と照合していない（H1）。D10 への申し送りの欠けが M2。R70.25・K10 へ渡すべき新しい事項は見つからなかった。

## 処置の確認（`88876839c`）

2026-11-28、Claude（Opus）。基準はレビューの記録のコミット `c95a0b8f3af78cb9961ae84ede3302db4a3ccbae`、対象は統合の枝の先頭 `88876839c93c5b615d2f70be2ded436871a0eeb4`（処置のコミットは `eb87d2fba`）。`git diff c95a0b8f3 88876839c`、`reviews/RV-R70.D-handling.md`、`r70/r70.d-fix/results.md` を読んだ。ビルドと試験は実行していない。H1 は設計者の 2026-11-28 の決定（work・tmp は既存のディレクトリだけ、secrets の未作成の幹は既存の親から正規化できれば許す）に照らして確かめた。

| 所見 | 判定 | 確認した内容 |
|---|---|---|
| H1 | 解消 | `canonicalize_registration` の `NotFound` の枝を `!directory` の場合に限った。work・tmp は、末尾でも途中でも要素が欠ければ `NotFound` のまま登録の誤りとなり、親へ上らない。存在してもディレクトリでなければ拒否し、リンク切れは `canonicalize` が失敗する。これらは処置の前と変わらない。run（今は `execute_script` の冒頭）、test、doc（`Runner::new`）はどれも同じ `resolve_run_bases` を通るので、全経路で同じ規則になる。CLI の登録は絶対形か `~` だけであり、相対の親は字句の段で断られる。`~/…` は正規化した HOME に足してから同じ規則で解決する。`registered_bases.rs` は、リンクの親の下の二要素の欠けを work で、一要素の欠けを tmp で、それぞれ拒否することを確かめる。同じ二つのパスを secrets に登録すると、正規化して受理する。権限のない親の対照は secrets へ移した。work・tmp ではすべての I/O の誤りを拒否するので、この移動で弱まる経路はない。誤りの理由は `io::Error` の文（パスを含まない）とオプション名だけで、秘密の値は出ない。CLI の試験は、リンク切れの secrets について識別用の語が出ないことを確かめる。R70.19 の記録の訂正も決定と一致する |
| M1 | 解消 | 三つの経路を直した。run は `check_run_bases` を確認の有無によらず先に呼び、`Ok` の枝だけで `statistics.execution` を呼ぶ。R0302 も確認なしと同じ `write_run_reports` と確保統計の行を通る。test は `write_preflight` の先頭で `check_run_bases` を呼び、`execution_options` を準備が `None` の枝へ移した。doc の main も同様である。試験は、run の R0302 で確認の有無による出力全体の一致と統計（calls 0・CLI の fuel・`targetLimits` なし）を確かめる。test/doc の R0302 でも、確認の有無で統計の行が一致することを確かめる |
| M2 | 解消（申し送り） | `--help` に `--work`・`--tmp`・`--secrets` の行を加え、`--preflight` とともに「(run, executing test)」と書いた。`cli_process_contracts` が四行を照合する。設計書 02-09・06-01 への反映は、units.md の R70.25 の行に日付付きで申し送った。内容は、単体と project の root、登録・固定・照合の順、四つのオプションと非実行での拒否、work・tmp は既存に限ること、secrets の未作成の幹の条件、`runPreflight` 版 1、R0302 の対象の扱い、`targetLimits`、W0406 の `{home}` である。漏れはない |
| L1 | 解消 | run も test と同じく、入口を選んだ後、ソースの検査の前に `resolve_run_bases` を一度呼ぶ。入口の root は検査の後に `run_input_at` で加える（S34 の分け方）。`check` は登録を受け付けず、`args` が `None` なので解決しない。型の誤りを含むソースに不正な secrets を重ねると、run と test のどちらも登録の誤りを先に出し、E 系の診断は出さない。試験もこれを確かめる |
| L2 | 解消 | `run_script` が各行に `source`（元の台本）と `dependency`（解決した依存先。なければ null）をリポジトリ相対で加える。通常の起動と `--probe` の両方がこれを通る。`command`・引数・cwd・計時区間は変えていない。README にも記した |
| I2 | 解消 | W0406 の `explicit` の案内に「HOME, when available, sets `{home}`.」を加えた。語単位の差分は、ゴールデン 4 件と生成した Skill の文書のこの文だけで、符号・重大度・位置・注記は変わらない。新旧の大きさと SHA-256 を `git show` で計算した。2960→3074、2812→2926、3156→3270、3080→3194 の各値と各 SHA-256 は、`r70.d-fix/results.md` の表と一致する |
| I1・I3 | 変更なし | 処置の記録どおり |

### 新しい所見

新しい誤りは見つからなかった。以下は情報である。

- N1（情報）: run の cwd の正規化と HOME の読み取りが、ソースの検査の前に移った（L1 の処置による）。このため、cwd を解決できないときの内部の誤り（終了 3）も、検査の診断より前に出る。登録の誤りを先に出す方針の副作用であり、test と同じ順なので、問題とはしない。D10 で 06-01 に順を書くときは、cwd の失敗も含めて書く。
- N2（情報）: doc の main の例は、確認を指定しなくても、`compiled.tests` がちょうど一つであることを求めるようになった。欠けは内部の誤りになり、文言は「doc main preflight target missing」のままである。全 lib と `test_command` が通ったという記録から、既存の doc の main で外れる入力はないと読める。ただし、文言の「preflight」は確認を指定しない経路では実態と合わない。直すなら「doc main target missing」とする。
