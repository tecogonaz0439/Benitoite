# R50.A-fix3 の結果

基準 B_WORK は `317a2d9f857607428c9a5e20c1f937110bdeb657`（`m014/r50.Afix3`）である。[RV-R50.A-confirm](../../reviews/RV-R50.A-confirm.md) の新-中1・新-中2・中-1 の残り・新-軽1〜4・情報-3 を対象とした。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| [01-12-core-calculus.md](../../../../design/01-spec/01-12-core-calculus.md#有限の案内と独立検査) | 鍵の独立性と独立検査の規範、三つの理由を戻し、両方の推論に対応する鍵と補題を記載した |
| [context.rs](../../../../../crates/benitoite/src/typeck/context.rs)・[refine_check.rs](../../../../../crates/benitoite/src/typeck/tests/refine_check.rs) | コメントの `boolHints` を `branchProofs`・`factsHints` に直した |
| [key-notes.md](../r50-l.01/key-notes.md#注記の照合)・[verify-r50-review.py](../verify-r50-review.py) | ソース欄の SHA-256 19 件と固定件数を更新した |
| [certificate-keys.md](../certificate-keys.md#2-ソース上の出現と照合)・[群 A の結果](../results.md#群-a-方式の確認) | 取り込み後の索引の件数と照合結果を記録した |
| [signatures.md](../signatures.md#分岐する判断)・[units.md](../units.md#3-rust-と台本28単位) | J50-12 の答えに従った取りまとめの C1 の決定と、R50.09 の manifest 編集・機能付き検査を記録した |
| [本記録](results.md) | 根拠、局所検査、申し送りを記録した |

## 固定件数と照合記録の根拠

処置前の `60fbc6154` の抽出台本と対象の Lean 19 ファイルを `git show` で読み、同じ対象集合と抽出式で現行版と比較した。固定期待は以下の変更に基づく。件数の単位は索引が抽出するソース上の出現である。

- R50-L.09（`127115380`）の鍵の衝突処置で 1,064 件から 1,150 件になった。`CheckInfer` が 419 → 456、`CheckOpenInfer` が 426 → 464、`CheckInferCertificates` が 92 → 103 で、計 86 件増えた。
- R50-L.09a（`d6ff92ce4`）の `CheckInfer` は 456 → 420（−36 件）。結果、伸張、実引数列、record、合流、枝候補の位置・問い合わせを局所記法に移した差し引きが T 以外で −47 件、`recordProof_ne_coercion`・`joinCertificates_ne` などを加えた分が T で +11 件である。
- 同処置の `CheckOpenInfer` は 464 → 428（−36 件）。開いた推論でも同じ局所記法への変更で T 以外が −47 件、対応する補題で T が +11 件である。
- 同処置の `CheckInferCertificates` は 103 → 111（+8 件）。`inferElems` の要素の値と型の位置を局所記法に移して T 以外が −2 件、`fuel_binary_queries`・`inferLe_binary_queries` の追加などと、既存の非一致補題の局所記法への変更を合わせて T が差し引き +10 件である。
- 他のファイルの件数は同じである。総数は 1,150 − 36 − 36 + 8 = 1,086、T は 74 + 11 + 11 + 10 = 106、K06 は 3 件である。索引には別に 200 件の委譲・位置計算の補足がある。

R50.A-fix（`34d858f23`）は来歴の識別に `(definition, site, route, leaf)` を使う文を C2 に置き、直後に「分岐する判断」を加えた。C2 の Rust の宣言を旧版と比較し、構成子・欄・経路の列挙と、実引数の宣言順および経路内の葉を数える規則が同じであることを確認した。TSV の来歴は各規則の `Argument`・`BranchFact`・`Body` などや `Value`・`Type` の経路を指し、識別の組と矛盾しない。組が実際の外部照会を一意に識別するかは R50.09a の試行に残る。

Lean 19 ファイルと両 TSV は R50-L.09a とバイト単位で一致した。R50-L.09a の C2 を使ってマスク済みの Lean 本文との旧 SHA-256 が全 19 件一致することを先に確認した。現行の C2 本文を連結してソース欄だけを再計算した。注記欄の SHA-256、TSV、抽出式、照合手順は同じである。

## 完了条件と局所検査

コマンドは `<repo>` で実行した。`<改造>` は本改造のディレクトリを指す。Cargo には `CARGO_NET_OFFLINE=true` を指定した。

| 完了条件・所見 | 確認方法 | 結果 |
|---|---|---|
| 新-中1、注記と索引 | `python3 -B <改造>/r50/r50-l.01/verify-index.py` | 終了 0。`現行 19 ファイル・1086 出現、欠落0、過剰0、重複0`、`補足の呼出し・位置計算 200 出現、全12欄一致`。自己検査の悪例 12 件を拒否した |
| 新-中1、計画と固定件数 | `python3 -B <改造>/r50/verify-r50-review.py` | 終了 0。`Lean source occurrences=1086, T=106, K06=3`、`C=19, J50=17, K=27` |
| 計画と部分結果の自己検査 | `python3 -B scripts/check/formal_plan.py --self-test` | 終了 0。`legacy commands: 44 direct invocations in order (argv, cwd, output directory)`、`merge and verify: 2 parts; 3 matched, 1 notComparable`、`negative cases: 34 refused` |
| 新-中2・中-1 の残り・新-軽1・2、仕様と Lean の位置 | `rg -n` と基準からの `git diff` で「有限の案内と独立検査」、`CheckInfer.lean`・`CheckOpenInfer.lean`・`CheckInferCertificates.lean` の鍵の定義・呼出しと補題を照合 | 鍵の独立性と信頼条件の規範、三つの理由、w ≤ 1 のときの番号を確認した。条件の型から `Boolean` への `(p,0)`、右辺の比較 `(p/3,0)`、偽の枝の証明 `(p/2,0)` は、`CheckInfer.lean` の 329・697・702 行と `CheckOpenInfer.lean` の 336・704・709 行にそれぞれ対応する。左辺の条件の版の p/27 と右辺の再推論の p/26 は、それぞれ 681・684 行と 688・691 行に対応する。合流・record・二つの実引数列・枝の上限は `joinCertificates_ne`・`recordProof_ne_coercion`・`callArgumentLists_ne`・`branchFacts_length`・`condition_length` の言明と照合した |
| 新-軽3・情報-3、C1 | `git diff <B_WORK> -- <改造>/r50/{signatures,units,results}.md` | 2026-11-21 の取りまとめの決定、R50.09 の `Cargo.toml`、機能付きのビルド・Clippy・観測と篩の統合試験を確認した |
| 新-軽4、Rust の参照コメント | `git diff <B_WORK> -- crates/benitoite/src` | 2 ファイルのコメントのみ。`branchProofs` が候補を照合し、`factsHints` が案内に証明書を載せることを両方の Lean の推論で確認した |
| 既定構成の全ターゲットのビルド | `cargo build -p benitoite --all-targets` | 終了 0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 19.43s`` |
| 既定構成の全ターゲットの Clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.66s`` |
| 整形 | `cargo fmt --all -- --check` | 終了 0。出力なし |
| 既定構成の lib 全件 | `cargo test -p benitoite --lib` | 終了 101。`running 2159 tests`、`2120 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out`。失敗は下記の sandbox の既知の失敗 6 件である |
| 仕様の例 | `cargo test --test spec_examples` | 未実施。基準と比較し、01-12 の `text` ブロック全 26 件が一致することを確認した |

基準版での初回実行では `verify-index.py` が `CheckAccept: 照合対象の Lean 又は C2 の本文が変わった`、`verify-r50-review.py` が 1,150 件の固定期待でそれぞれ終了 1 となった。

lib 全件で sandbox の既知の失敗となった `runtime::io::http::tests` の 6 件は、いずれも `Operation not permitted`（OS error 1）を返した。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

試験の追加は0件であり、test-audit の作成時の関門は該当しない。Rust の追加行の抽出には次を実行した。出力は0行で、`grep` は該当なしの終了 1 である。

```sh
git diff 317a2d9f857607428c9a5e20c1f937110bdeb657 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## 計画との差と申し送り

`refine_check.rs` の指摘されたコメントの実際の位置は、レビューが示す `src/typeck/tests/refine_check.rs` である。そこでコメントを直した。C1 の機能付き検査のうち、篩の統合試験は R50.09 の work で指定済みの `refinement_domains` を割り当てた。

作業末の work、sandbox 外の試験、別環境での実行、Lean の再ビルドと全比較は未実施である。取りまとめが作業末の検査と群 A の受け入れを担当する。R50.09a で C2 の識別の組と J50-2 を確認し、R50.09 で C1 の Cargo 機能を実装して機能付きの検査を行う。R50.09 の manifest 変更時は work が依存の勧告照合を選ぶ。
