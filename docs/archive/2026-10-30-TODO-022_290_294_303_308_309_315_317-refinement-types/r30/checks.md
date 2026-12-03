# R30 の検査の割り当て

2026-11-17。[detail.md](detail.md) の第7節を、再開3で detail.md が 100 KB を超えたため、このファイルへ分けた。節の番号は detail.md のまま（第7.1節〜第7.8節）とする。

## 7. 検査の割り当て（detail.md 第7節）

plan「検査の割り当て」の W-R・S-V・局所heap/stress・doc_default・check-heap.sh・release_stack・short の行を R30 へ具体化する。B_WORK は各単位の起動時に取りまとめが直前の取り込みの完全 ID（`git rev-parse` の出力）へ置き換える。

### 7.1 関係する統合試験の読者の棚卸し

| 統合試験 | 読む入力と理由 | 名指しする単位 |
|---|---|---|
| `scoped_calls` | 範囲パラメータ・開いた範囲の組込み・File と Http の範囲付きの IO・At（`tests/scoped_calls/` の5ファイル） | 全ての Rust の単位 |
| `scope_annotations` | 範囲の注釈の解決 | 全ての Rust の単位 |
| `runtime_builtins` | 組込みの本体（Scope・Http の要求の同一性・Process） | 全ての Rust の単位 |
| `io_modes` | File の実行の形 | .04・.05・.14・.18 以降 |
| `vm_handlers`・`vm_lazy`・`vm_reference_cells` | 節・Lazy・Reference を通る値 | .06 以降 |
| `refinement_domains` | 篩の領域の表。`Refinement.check` の実行 | 全ての Rust の単位 |
| `golden` | 診断と実行の期待（`testdata/` の全て。external・network を含む） | 全ての Rust の単位 |
| `declarations` | 宣言の型（PathBases・外部の宣言） | 全ての Rust の単位 |
| `named_arguments`・`checked_args` | 依存する引数（範囲の値の隠れた引数が辞書と並ぶ） | .06 以降 |
| `desugar_export`・`coverage_export` | 交換の書き出し（R30 の新しい形が届いたら版の外で止める） | 全ての Rust の単位 |
| `random_programs` | 生成したプログラムの型検査と実行 | 全ての Rust の単位 |
| `l32_http_client` | Http の実の送受信（取りまとめが sandbox の外で走らせる） | .19 と段の検査 |
| `stdlib_doc_examples`・`skill_docs`・`skill_examples` | 標準ソースの文書の例と生成 Skill | .05・.09・.13・.23・.30 |
| `spec_examples` | 01-spec の text の例 | .30（例を変えたときだけ） |

### 7.2 work のコマンド

各単位の作業末に、まず `scripts/check.sh --level work --base <B_WORK> --dry-run`（`--only` なし）で自動の選択を見る。07-03 のとおり、下の固定集合と比べ、自動の選択にあって固定集合に無い検査の単位があれば固定集合へ足し、理由を results.md に書く。その後に固定集合で一度実行する。

| 単位 | 固定集合 |
|---|---|
| Rust の単位（.01〜.29 の文書だけでない単位） | `scripts/check.sh --level work --base <B_WORK> --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally --test scoped_calls --test scope_annotations --test runtime_builtins --test refinement_domains --test golden --test declarations --test desugar_export --test coverage_export --test random_programs`（.04・.05・.14・.18 以降は `--test io_modes`、.06 以降は `--test vm_handlers --test vm_lazy --test vm_reference_cells --test named_arguments --test checked_args`、.05・.09・.13・.23 は `--test stdlib_doc_examples --test skill_docs --test skill_examples` を足す） |
| .06・.07・.10・.10a・.17・.23・.24・.26 | 一行目の `--only` に `release_stack` を足す。第7.3節の stack_probe を測る |
| .28（文書と試験だけ） | 自動の選択に従う。試験の追加は `lib_default` |
| .30（文書だけ） | W-D。自動の選択が文書だけなら実行しない旨を results.md に書く。text の例を変えたら `cargo test --test spec_examples` |
| .31（段の最後の work） | 一行目の全てと上の追加の全てと `release_stack`。取りまとめが最大常駐量の計測を付ける |

lib の全件（`lib_default`）は全ての Rust の単位の work に入れる。加えて units.md の冒頭のとおり、型・再帰の関数・実行の表現を変える単位では途中の検査にも lib の全件を入れる。sandbox で落ちる `runtime::io::http::tests` の6件と golden の `network/` の10入力は、担当の work で失敗として出る。担当は他の失敗と分けて results.md に書き、取りまとめが取り込みの前に sandbox の外で同じ work を一度走らせ、全件の成功を確かめる（担当の work の結果を成功の証拠に数えない）。

### 7.3 release_stack と stack_probe の引数

release_stack は `python3 -B scripts/check/run_ignored.py --kind release-stack --configuration release`（10 件）である。R30 は対象と件数を変えない。

.06・.07（コード生成の呼び出しの経路に範囲の値の配置を足す）、.10（型を辿る `check_plan::build` の再帰を足す）、.10a（値の走査）、.17（IR を辿る収集）、.23（脱糖に計画の作成を足す）、.24・.26（コード生成の組込みの鍵と計画、外部の照合）の work と .31 で、あわせて次を実行し、R10b の段の終わりの13形の値（[r10b/r10b.44/results.md](../r10b/r10b.44/results.md) の表）と同じか小さいことを確かめる。大きくなった形は、R10b.44 と同じく原因の関数の枠を調べて直すか、理由を書いて取りまとめへ返す。

```
cargo run --release -p benitoite --example stack_probe -- measure <形> max all
```

`<形>` は call・binary-right・binary-left・pipe・unary・parentheses・list-type・function-type・refined-type・refinement-predicate・refinement-decomposition・named-refinement-arguments・mutual-data-variance の13形。lib の `pipeline::tests::stages_fit_the_measured_stack_` で始まる試験は lib の全件に含まれる。R30 は stack_probe に形を足さない（深い入れ子の実行時の値は明示の積み重ねで辿るので、Rust のスタックを値の深さだけ使わない。.10 の `deep_list_does_not_grow_the_stack` で確かめる）。

`tests/call_allocations.rs`（普通の呼び出しと戻りで確保がないこと）は、.06・.07 で呼び出しの並びに範囲の値を足すので、その二単位の work に `--test call_allocations` を足す。範囲パラメータを持たない呼び出しで確保が増えないことを確かめる。

### 7.4 gc-stress・長い試験・反例の台本

- gc-stress の構成で大きさを下げる試験は、.10 の長いリストの試験と .20 の GC を通る試験である。加えた試験を同構成で一度走らせ、一件が数十秒以内であることを results.md に書く。
- 長い試験（`#[ignore = "long: ..."]`）を R30 は足さない計画である。10 秒を超える試験を足すときは、その単位で長い試験にするかを判断する。
- 反例の台本: 各単位の取り込みの後に、取りまとめが R10b の台本（`r10b/sweep/`）の `final` の列で外れ0を確かめる。R30 は受理を広げるので、台本の行の期待が変わる単位（.11・.13・.23・.26）は、同じ単位で `expected.tsv` の該当行を直し、直した行と Lean の根拠を results.md に書く（期待は Lean の規則で読んで決め、実装の出力に合わせない）。
- 各群の終わりに、取りまとめが `benitoite check` を `crates/benitoite/testdata/` と `r10b/sweep/cases/` の全件に走らせ、終了状態 3 の件数が増えていないことと、開いた範囲の終了状態 3 の形（R10a.31 の二行）が0になったことを確かめる。

### 7.5 性能 short

R30 は呼び出しの並び（範囲の値の隠れた引数）・組込みの範囲の列の要素の型・`RunInput`・コード生成の組込みの鍵を変えるので、範囲を使わないプログラムも通る共通の経路に触れる。比べる状態は R30 の開始（`46f3ff1ea`）と取り込みの後とする。

| 時期 | コマンド | 期待 |
|---|---|---|
| 群 A〜D の各取り込みの後（4回） | `python3 tools/bench/compare/run.py --tier short --state before=46f3ff1ea --state after=<取り込み後の ID>` | 退行の疑い 0 件。疑いがあれば、その群のうちに原因を調べ、直すか docs/todo に回すかを設計者に尋ねる（AGENTS.md「性能の測定」） |
| 段の終わり | 同じ before で一回、`--state before=B0` で一回 | 退行の疑い 0 件 |

一回の採取は plan の short の行のとおり 15 分以内を目安とし、二版のビルドは別に数える。群 A の .06・.07 の後に疑いが出た場合は、範囲パラメータを持たない関数の呼び出しで命令列が変わっていないかを先に確かめる。

### 7.6 段の検査

S-V（R30 の接続）を R30 の段の終わりに走らせる。plan の S-V の行の指定に、R30 の読者の棚卸し（第7.1節）で足したものを加える。

```
scripts/check.sh --level stage --base <B_STAGE> --only tests_related,heap_local,stress_local --test scoped_calls --test runtime_builtins --test io_modes --test l32_http_client --test vm_handlers --test refinement_domains
```

B_STAGE は R30 の開始（`46f3ff1ea104039c1a1cb777f94b91e864ab0f91`）。`l32_http_client` を含むので取りまとめが sandbox の外で走らせる。最後の work（.31）で同じ構成が済んでいれば、07-03 の引用の全欄を満たして引用する。結果は `r30/results.md`。

### 7.7 群のレビューの割り当て

| 群 | 本レビュー | 処置の確認 | 手順 |
|---|---|---|---|
| A〜E | 案: Claude Opus 5.5 のサブエージェント（R10b の群と同じ） | 案: 同じ | 群の取り込みの後に取りまとめが起動する。依頼文に第5.0節の原則と黙って弱める形の一覧、群の完了条件、反例の台本の結果、第5.2節の判定を写す |
| 段末 | 設計者が決める（J-R30-6） | — | — |

群と段末のレビューの担当は設計者が段ごとに決める（依頼の指定）。上の「案」は決定ではない。

### 7.8 Http の実の送受信と sandbox の外でしか走らない試験

| 試験 | 担当の環境 | 取りまとめ |
|---|---|---|
| `runtime::io::http::tests` の6件（lib） | ソケットの操作を断るので落ちる（既知） | 各取り込みの前の sandbox の外の work で成功を確かめる |
| golden の `network/` の10入力 | 同上 | 同上 |
| `--test l32_http_client`（.19 で足す `send_in_uses_retained_endpoint` を含む） | 実行しない（名前と期待だけ書く） | .19 の取り込みの前と段の検査 S-V で走らせる |

