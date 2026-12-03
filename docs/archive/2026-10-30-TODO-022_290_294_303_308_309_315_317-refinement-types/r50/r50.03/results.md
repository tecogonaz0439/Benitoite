# R50.03 の結果

基準 B_WORK と HEAD はともに `47b7e0d914e72d52d18dc322db8f1ed99104e518`、ブランチは `m014/r50.03` である。少数入力の書き出しと、明示 `return` の入力に対する Lean の正負再生を確認した。型検査中の証明の観測と L.09 の確定版での再照合が残るため、単位の完了は保留である。

## 編集と少数入力

`crates/benitoite/tests/desugar_export.rs` に `export_connection_examples` を追加した。`crates/benitoite/tests/desugar_export/` に `connection-proof.bnt`、`connection-proof-rejected.bnt`、`connection-dependent.bnt`、`connection-return-u64.bnt` を追加した。return のソースは [.02 の試験材料](../r50.02/return-u64.bnt) と同文で、改造文書の移動に依存しないよう統合ターゲットと同じディレクトリに置いた。At と外部は既存の入力を参照する。本記録も新規である。

`CorpusStream` に `golden` の次の6件をこの順で渡した。受理した入力は5件、拒否した入力は1件であった。基準の交換で除外された行は理由も出力に残る。

| 入力名 | ソースと Rust の結果 | 基準の出力 |
|---|---|---|
| `connection-proof.bnt` | `0 < x` を持つ引数を `return x` で `0 <= x` の結果型へ流す。受理、診断0件 | `probe` 1定義。表層の `last.expr.returnE.inner` は `local(0)` |
| `connection-proof-rejected.bnt` | 引数の篩を除いた対照。E0474 1件、一次位置は2行10列から2行11列の `x` | `excluded=["Some(E0474)"]`、定義0件 |
| `connection-dependent.bnt` | 結果型が引数を参照する関数を局所へ束縛して呼ぶ。受理、診断0件 | `same` は版の内。`dependent` は `dependent function type`、区間でも `outsideDependentFunction` |
| `connection-return-u64.bnt` | `return 18446744073709551615u64 * 1u64`。受理、診断0件 | `returnMax` 1定義。区間は基準の v1 |
| `connection-at.bnt` | `desugar_export/at-entry/based.bnt` の `Scope.checkPathInAt`。受理、診断0件 | `sample` 1定義。核の添字は `fixed.based` の `root` と `exact=["a"]` |
| `connection-external` | `testdata/external/resource`。外部照合まで受理、誤り0件 | corpus は `external function`。区間は `.createMany` と `.main` に `externalType` |

出力先は `BENITOITE_DESUGAR_DIFF_DIR` で指定する。`connection-corpus.json` は6行、`connection-builtins.json`・`connection-stdlib.json`・`connection-coverage.json` は各4行である。`connection-interval/` には `interval-summary.json`・`interval-manifest.json`・`interval-manifest-corpus.json`・`interval-material.json`・`interval-observations.json` が出る。区間の summary と manifest は拒否を含む6行、残る3ファイルは型検査に成功した5行である。基準の版は corpus 17、表と coverage 8、区間 1 である。

`connection-corpus.json` は85,094バイト、SHA-256 は `8f006d9e04e780cb6eb6650efa693dd00b52a2d1433cbb96143ae70f73fb19f0`。`connection-interval/interval-summary.json` は4,210バイト、SHA-256 は `cae50fd78b8dfdca791b945f239527831ba231fd31a210350491b79ee6f51cb8` である。

## 前提・ゴールと鍵

[L.01 の固定葉](../r50-l.01/results.md) が対応入力として挙げた `probe` の末尾を `x` にすると、`pipeline::check_files` は E0416 を1件返し、成功プログラムを返さない。関数の本体は `generate.rs` が `FnBody` で `Unit` を求める。結果型への流れは `return_expr` の `ReasonKind::Return` で発生する。このため、Rust で受理する試行用の入力は `return x` とした。

明示 `return` の Rust の AST と名前解決を公開の結果から読んだ。`probe` は `BindingId(43)`、宣言は `NodeId(14)`、`return` は `NodeId(12)`、値の式 `x` は `NodeId(11)`、その参照先は `BindingId(574)` であった。これらはこの入力の来歴を示す。照会の識別には、義務を作った位置で値の式の `NodeId` を添える必要がある。`Reason` の `Span` から逆引きする案は、同じ位置から生じる複数の義務を区別できない。

Lean の `CheckInfer` と `CheckOpenInfer` は `returnE` の値を子0で `coerceExpr` に渡す。`E_Refine` の値経路は、`Γ.facts ++ Φ` を前提、`p.open t` をゴールにする。L.01 の手書きの葉と明示 `return` の試行で、Γ は `[x: Integer{v | 0 < v}]`、Φ は空、sort は `Integer` である。前提の順は `−9223372036854775808 ≤ x`、`x ≤ 9223372036854775807`、`0 < x`、ゴールは `0 ≤ x`。手書きの証明書は前提2とゴールの否定3を加えて `0 ≤ −2` を示す。

| 試行 | `path`・`index` | 実入口の結果 |
|---|---|---|
| L.01 の手書き `.last (.local 0)` | `[0,0,1,0]`・0 | L.01 の記録で受理。証明書の欠落と index だけを1にした対照は型付けで拒否 |
| Rust の `return x` の書き出し＋手書き証明書 | `[0,0,1,0,0]`・0 | 終了0、`{"ok":true}` |
| 同じ書き出しで欠落 | 証明書表は空 | 終了1、`path=[0,0,1]`、`type or certificate check failed` |
| 同じ書き出しに L.01 のパス | `[0,0,1,0]`・0 | 終了1、同じ型付けの拒否 |
| 同じ書き出しで index だけ変更 | `[0,0,1,0,0]`・1 | 終了1、同じ型付けの拒否 |

Rust の独立した照合では、上の手書きの前提・ゴール・sort を `TermVar::Local(BindingId(574))` で表した `LogicQuery` を `decide` と `decide_recorded` に渡した。両者の `ProofOutcome` は等しく `Proved` で、使用1,050、予約0、記録1,050操作であった。この問い合わせは [ReplayInput.lean](../r50-l.01/ReplayInput.lean) を写した。型検査が採用した問い合わせと操作列は未観測である。

## 入口と設定

`pipeline::check_files` は `memory_entry` で最初のファイルを入口にする。仮想ルートは `/root`、`EntrySpec.path` は仮想ルートにそのファイル名を加えたもの、`display_name` はファイル名である。`check_path` は `entry_spec` と `RealFs` を使う。外部の行はディレクトリを指定したため、`path` と `display_name` はその `main.bnt`、`root` はその親である。両入口で `require_main=false`、`deny_warnings=false` を試験が指定した。`check` は位置の移し替えの指定を `None`、標準本体を `StdlibBodies::All` とし、`check_with_source_origin` の大きなスタックを持つ段のスレッドで `check_stages_counted` を呼ぶ。

`finish_refine_obligations` は本体の所有者の `proof_steps` 表と継承値 `StepLimit::default_limit()` を `function_limit` に渡す。試行の `probe` には `@proofSteps` がなく、型検査の結果の関数表でも同関数の上限の指定がなかった。実装と同じ `function_limit` の呼出しは `100000`、`LimitSource::Default` を返した。上限は判定の設定として記録し、照会の同一性には使わない。

## C1〜C4 と J50-2

| 契約 | 群 A で判断する事項 |
|---|---|
| C1 | 基準の三入口は `CheckResult` だけを返す。比較専用の Cargo 機能で統合試験から観測するには、機能の宣言に加え、`check_with_source_origin` が使う段のスレッドから観測結果を返す実装が要る。標準本体の選択、内部失敗、利用者への診断は通常入口と共有する。`#[cfg(test)]` の lib 内の宣言は統合ターゲットから呼べない。R50.09 の編集範囲には `Cargo.toml` がないため、機能の配置は取りまとめに確認を要する |
| C2 | `check_leaves` と `value_route` で `decide_recorded` に渡す実 `LogicQuery`、上限、証明書、全操作が必要である。`finish_refine_obligations` は狭い前提、全節、制限超過時に前提を減らした経路を試す。`refine_ctx.rs` の `implied` も合流で `check_outcome` を呼ぶ。経路と再試行ごとに記録し、採用したものだけを残す。保存された `refine_obligations.ctx` は判定用と異なる場合がある。明示 `return` の試行では値の `NodeId` と `ReasonKind::Return` が必要である。全出現を既定の `RefineProofSite` で一意に識別できるかは未検証 |
| C3 | 現行の書き出しは `logicCertificates=[]`。手書きの1葉を既存の形式に入れ、パスと番号の独立した負例を実入口で確認した。L.09 確定版のパスと全出現の一意性は未検証 |
| C4 | `RefinedJson.lean` で手書きの線形反証を JSON にし、`surfaceCheck` で読んだ。手書きの `actions=[]` はこの対照の入力である。Rust が決めた証明書と実操作を全構成子にわたって書き出す実装は .07、接続は .09 の担当である |

J50-2 の直接方式では、Rust の型検査が採用した葉を C2 で保持し、書き手が `(definition, site, route, leaf)` を Lean の `(path, index)` へ写す。引数の位置には辞書と宣言順を含む値の列が要る。Rust の局所・スロットと Lean の値の番号を対応させ、前提の順や sort が変わる場合は同一の証明として流用できる根拠が要る。今回の明示 `return` はその方式で必要な子0と、パスのずれを型付けで拒否することを確認した例である。

二段方式では Lean の `CheckSubtyping.LogicQuery` が持つ `path, premises, goal` に、C3 の `index, sorts, candidate, limit` と入力の鍵を添える出力入口が要る。Rust 側はこれを `LogicQuery` と `StepLimit` に変換し、`decide_recorded` の結果を同じキーと `querySha256` で返す。台本は `proved/rejected/unknown`、入力・照会の一致、上限、再照会の終端を確認し、証明書を渡した実入口を再度実行する。こちらには Rust の構文位置から鍵への写像が要らない。Rust の採用経路との照合には引き続き C2 が要る。今回の1葉では直接方式を棄却する根拠は得られなかった。方式の確定には L.09 の全表と型検査の実観測が要る。

## 検査の実行

下表のシェルは `<repo>` を起点とし、Cargo は `CARGO_NET_OFFLINE=true` で実行した。`$scratch` は一時ディレクトリ、`$exports` は `<repo>/target/` 以下の専用出力である。Lean の局所再生では、別 worktree の既存の Lean ライブラリを `LEAN_PATH` から読んだ。`surfaceCheck` は既存のバイナリを一時ディレクトリへ写して使用した。SHA-256 は `86e28ad8d046b00431bc98cb853c81f019898735bb0312e61778556973ce3021`。L.09 の確定版との一致を示す実行ではない。

| 項目 | コマンド | 終了と出力 |
|---|---|---|
| 少数入力の書き出し | `BENITOITE_DESUGAR_DIFF_DIR="$exports" cargo test -p benitoite --test desugar_export export_connection_examples -- --exact --nocapture` | 終了0。`1 passed; 0 failed; 0 ignored; 0 measured; 72 filtered out`。試験1.09秒 |
| Rust の元入力、来歴、手書き問い合わせ | `rustc --edition 2024 -L dependency=target/debug/deps --extern benitoite=<rlib> "$scratch/probe.rs" -o "$scratch/probe"`、`"$scratch/probe"` | 終了0。`implicit tail: [Some(E0416)]`、`definition=BindingId(43) decl=NodeId(14) return=NodeId(12) value=NodeId(11) x=BindingId(574)`、`independent LogicQuery: Proved, plain=recorded; used=1050, reserved=0, actions=1050` |
| L.01 の線形証明の正負 | `lean -M 12288 --root="$unit" -o "$scratch/ReplayInput.olean" "$unit/ReplayInput.lean"`、`lean -M 12288 "$unit/ReplayGuard.lean"`、`lean -M 12288 "$unit/ReplayKernel.lean"`。`$unit` は `r50-l.01`、`LEAN_PATH` に `$scratch` を追加 | 全て終了0。`(true, false)`。`R50L01.replay_checked_pair` の公理は `[propext, Classical.choice, Quot.sound]` |
| 明示 `return` の実入口と負例 | `lean -M 12288 "$scratch/CertificateJson.lean"` で `Lean.toJson (R50L01.certificate (-2))` を出力。`connection-corpus.json` の `golden/connection-proof.bnt` の `logicCertificates` だけを表の4通りに変更し、各々 `"$scratch/surfaceCheck" "$corpus" "$exports/connection-builtins.json" "$exports/connection-stdlib.json" golden connection-proof.bnt "$report"` | 受理1件、型付けで拒否3件。全件の `definitions` は1。path と理由は上の表のとおり |
| 実型検査への観測の有無 | `lldb --batch -o 'settings set target.disable-aslr false' -o 'breakpoint set --name main' -o run -- target/debug/benitoite --version` | `error: process exited with status -1 (no such process)`。同じ sandbox で `/usr/bin/true` の起動にも失敗。C1/C2 の同一診断・受理の比較は未実施 |
| 全ターゲットのビルド | `cargo build -p benitoite --all-targets` | 終了0。`Finished dev profile [unoptimized + debuginfo] target(s) in 15.50s` |
| 全ターゲットの静的検査 | `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0。`Finished dev profile [unoptimized + debuginfo] target(s) in 6.61s` |
| 整形 | `cargo fmt --all -- --check` | 終了0、出力なし |
| lib 全件 | `cargo test -p benitoite --lib` | 終了101。`running 2159 tests`、`2120 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 194.72s`。失敗6件は sandbox の既知の失敗 |
| L.09 の確定版 | `git rev-parse m014/r50-l.09` | `a2a590ca133027a332ffe110e06a15e776617f68`（L.01）。確定記録が見つからず、同じ葉の再照合と fixture 確定は未実施 |
| work、sandbox 外の検査、別機、全比較 | 未実施 | 取りまとめの担当 |

lib の失敗は全て `runtime::io::http::tests` の `Operation not permitted (os error 1)` であった。

```text
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
```

追加試験の初回は L.01 に記載された末尾 `x` を使い、`connection-proof.bnt` の成功プログラムの有無で失敗した。`check_files` の局所試行で E0416 を確認した後、明示 `return` に対応する別のパスによる実入口の対照を置いた。Lean の guard の初回は `unknown module prefix 'ReplayInput'` で停止した。一時ディレクトリに `ReplayInput.olean` を作成し、`LEAN_PATH` を明示した再実行は終了0であった。

`git diff --check 47b7e0d914e72d52d18dc322db8f1ed99104e518` は終了0、出力なし。指定された次の差分走査は出力0行で、`git diff` は終了0、`grep` は終了1（該当なし）であった。

```sh
git diff 47b7e0d914e72d52d18dc322db8f1ed99104e518 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## test-audit の作成時の関門

| 試験・入力 | 守る契約 | 捕まえる退行 | 既存の試験が捕まえない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `export_connection_examples` の証明の正負 | 検査済みの `return x` を表層の `returnE` として渡し、拒否の対照は符号・元位置と除外理由を保持する | `return` の値の子を欠く、同じ元入力の拒否に別の診断を割り当てる、拒否を型付き定義として出す | 既存の型検査試験は F-LOCAL 用の入力名・表層の子・除外行を持つ書き出しを検査しない | 不要。`check_files` と既存の corpus の書き手を使う |
| 同試験の依存・return・At・外部 | 依存・区間・範囲・外部の入力を同じ局所束に載せ、名前・順序・件数・現行の外部除外を保つ | 検査の段で入力が欠ける、短い束と本番 corpus の入口が分かれる、外部の除外を成功に数える | 既存の独立した範囲・区間・全 corpus の試験は、この束で読者に渡す入力の同一性を保証しない | 不要。`check_files`、`check_path`、既存の `CorpusStream` を使う |
| 明示 `return` の手書き証明書の正負 | 同じ生成済み入力と証明書で値の子だけが正しい鍵を読み、旧パス・index 違い・欠落を型付けで拒否する | `returnE` の子を付け忘れる、index を無視する | L.01 の正負は `.last (.local 0)` へ直接証明書を付ける。明示 `return` の子を通らない | 不要。`surfaceCheck` が読む既存の `logicCertificates` を使う |

## 申し送り

単位の編集範囲は統合ターゲットと少数 fixture・記録であり、C2 の判定箇所は .09a、C1 の入口は .09 に割り当てられている。群 A を閉じるために必要な実観測を .09a/.09 より前に得るには、取りまとめが試作の編集範囲または依存の順を指定する必要がある。

| 残項目 | 前提・確認内容 | 所要の見込み |
|---|---|---|
| 実型検査の観測と局所検査 | 明示 `return` を照合対象にする判断と、観測を実装する範囲の指定が必要。同じ正負入力で観測なしとありの全診断・受理を比較し、実際の前提・ゴール・sort・採用経路・操作列を手書きの葉と照合する | 未定 |
| L.09 確定後の再生と fixture 確定 | 同じ葉のパス・番号と前提を再照合する。鍵が移った場合は同一入力・同一証明書で旧鍵の拒否と新鍵の受理を調べる | 確定版の待ちは未定。既存バイナリでの4対照は数秒 |
| 取りまとめの検査・独立レビュー・群 A の受け入れ | work の指定に従い既定 lib、統合試験、静的検査を実行し、L.09 の確定鍵と C1/C2 の実測を RV-R50.A に渡す | 未定 |
