# R70.14 の実装結果

基準 B_WORK は `e581feff6c32c8a1a3087461403dd4e6e5972729`（`m014/r70.14`）。開始時の作業木に差分はなく、Git の書き込み操作は行っていない。

欄の観測の関係を作る二箇所の予算を `typeck::limits::FIELD_RELATION_BUILD_STEPS: u64 = 100_000` に切り替えた。変更前と同じ手数で同じ項を作る。製品の既定値や本体の上限指定からは値を引かない。葉の判定と合流には R70.13 で決めた本体の所有者の予算を引き続き使う。

## 変更箇所と署名

以下のパスは `crates/benitoite/` からの相対パスである。

| ファイル | 変更と署名 |
|---|---|
| `src/typeck/limits.rs` | 既存の型・網羅性の上限とは別に、型検査内の固定定数を追加した（S08、S12） |
| `src/typeck/refine_check.rs`、`src/typeck/refine_ctx.rs` | `accessor_predicate` と `field_relation_pred` に固定定数を渡す。前処理からの `StepLimit::default_limit()` の参照をなくした。計上器の段、記録の有無、述語の材料、構築できなかったときの扱いは変更していない（S12） |
| `src/typeck/{consts,scope/local_tests,tests/refine_check}.rs` | 定数の値ごとの独立した上限、停止後も読める Scope のリテラル、射影と `match` の欄の関係を、それぞれの既存試験で対照した |
| `tests/cli_process/limit_reports.rs` | `fixed_budgets_do_not_accept_when_evidence_is_missing` で、二つの証明上限に対する固定上限の診断・主位置・終了と区間解析を観測する。既存の葉の報告試験に、係数表現外の主位置と、手数だけで結果が変わる入れ子の対照を追加した（S33） |
| `tests/desugar_export/{range_sources,interval}.rs` | Scope の停止時に宣言だけで非 Top の被覆を確かめられる対照と、区間の停止を Top として数える対照を追加した。書き出す入力と期待ファイルは変更していない（S33） |

S03〜S08・S20 の名前、型、公開範囲、構成子、欄は変更していない。S12 の `ProofCheckOptions`、`typecheck_with` と既存の公開入口の署名も同じである。Scope の固定上限、型の深さ・節数、定数の評価、網羅性、区間解析の本番コードと、診断の表は変更していない。

## test-audit の作成時の関門

| 持ち主の境界 | 守る観測と捕まえる退行 | 既存試験との差 |
|---|---|---|
| 型検査の射影と照合の出力 | 観測できる整数欄だけに射影の等号が付く。単一のレコードパターンでは関係を作り、葉が 1 step で E0475 になっても関係は残る。同じ引数を十分な予算で判定すれば受理する。選択肢が複数の腕では関係を作らず、欄の観測が必要なら E0474、リテラルで証明できるなら受理する | 既存の照合の表には、関係が必要な単一パターンと、同じ関係を保持したまま葉だけが停止する行がなかった。射影の表には観測できない欄がなかった |
| Scope の局所解析と必須の受理、範囲の書き出し | 由来を忘れる上限を越えても、リテラルの非 Top の範囲は選択・受理できる。宣言が非 Top の被覆を示す場合と、Top の流入を被覆できない場合を分ける | 従来の Scope の試験は保存した事実を、書き出し側は呼び出し元を Top に広げられることを見ていた。今回は非 Top を受理できる境界を加えた |
| 区間の書き出しと実 CLI | 停止した本体を情報のある区間に数えない。同じ除算は本体の解析が完了しても、予算で停止しても、0 除算なら実行時に R0101 で停止する | 書き出しでは停止後の値を既に照合していたが、集計で Top に分類するかと、実行時の検査の残存は別の観測である |
| 定数評価と実 CLI | 値の文字列・リストの上限は互いに独立である。共有予算に収まる宣言列は受理し、直後の式は E0435 で拒否する | 既存の局所試験は演算と書式付き補間の値を直接確かめる。実 CLI の対照は設定の上限によって別の予算を上書きしないことも確かめる |
| 網羅性と実 CLI | 同じ種類の不足パターンを、探索停止時には E0609、探索を完了できる場合には E0601 とする。束縛の停止では左辺の位置を保つ | 既存の探索試験は小さい入力で停止と不足の区別を、束縛試験は E0609 の位置を見ている。実入口の対照は実際の作業量と CLI の指定で、停止を網羅済みにする退行を検出する |
| 型の検査と実 CLI | 構文解析を通る幅のみ、深さのみの入力を、証明の上限を変えても同じ E0208・同じ主位置で拒否する。両方とも上限内の対照は受理する | 既存の展開制限の試験は CLI の証明上限を変えず、診断の符号と終了を照合していた |
| 葉の判定、診断、証明書 | 十個の `or` を含む不使用の引数と入れ子の結果型を持つ同じ問い合わせが 1 step で E0475、400,000 steps で証明済みになる。係数表現外は E0481 とし、既存の証明書試験は不正入力を手数超過と区別する | 既存の報告試験は係数表現外の分類を数えていたが符号・主位置は見ていなかった。不使用の選言を含む対照では、上限だけを変えて同じ位置の葉を観測する |

どの対照にも本番の差し込み口を追加していない。型検査・局所解析・書き出し・実 CLI には既存の入口を使う。既存の試験は削除していない。本番の Rust は 13 行追加・6 行削除、試験専用の Rust は 245 行追加・32 行削除である。

### 変更前の失敗

製品既定値と固定値が同じ状態では、値の出どころを切り替えても出力に差が出ない。そこで、前処理が旧接続の作業木で `proof/query.rs` の製品既定値だけを一時的に 1 として再ビルドした。射影の試験では整数の欄の等号が `None` になり、照合の試験では `@proofSteps(100000)` を指定した単一パターンでも欄の証拠を失い、E0474 となった。固定値への接続後は同じ一時的な製品既定値の下で両方の試験が通った。製品既定値は 100,000 に戻し、最終差分に含めていない。その他の予算の対照は振る舞いを変更しないことの検査なので、旧接続でも成立すべきものである。

## 失敗を隠さない分岐

| 箇所 | 分類と確認 |
|---|---|
| 射影と照合の既存の `.0.ok()` | `field_relation` が構築した述語だけを候補に加える。構築できなかったときはその述語を付けない。`true` や証明済みの結果で置き換えず、葉の検査は残す。既存の `Phase::Normalize` と `NoRecord` を保った |
| 射影の既存の `None` と照合の既存の `continue` | 未対応の sort・観測経路や構築できなかった個別の欄の関係を省く。値の型や必須の義務は省かない。関係を欠いた値には E0474、手数が足りない葉には E0475 が残る。証明書の検査経路は変更していない |
| 他の固定予算 | Scope は由来がなく Top になっても非 Top の必須契約を E0519 で拒否する。区間停止は解析範囲と件数に表れ、実行時の検査が残る。定数評価・網羅性・型検査を成功で補わず、E0435・E0609・E0208 を保持する |

今回の差分に `unwrap_or`、`=> true`、`continue`、`filter_map`、`.ok()` の追加はない。試験の `unwrap` は観測が欠けた場合に試験を失敗させる。本体で新しい打ち切りや `unknown` を加えていない。

## 検査

Cargo は既定の機能で `CARGO_NET_OFFLINE=true` を使った。時間は外側の実時間、最大常駐量は計画上の非採取である。

| コマンド | 終了と出力の要約 | 実時間 |
|---|---|---:|
| `git rev-parse HEAD`、`git status --short --branch` | ともに 0。指定の基準とブランチに一致。開始時に差分なし | 各 1 秒未満 |
| `cargo build -p benitoite --lib`（基準） | 0。依存と lib を構築 | 69.02 秒 |
| `cargo test -p benitoite --lib field_`（旧接続、既定値 100,000） | 0。試験の初稿で補助関数に渡す型を修正した後、35 件成功 | 53.45 秒 |
| `cargo test -p benitoite --lib field_ -- --nocapture`（旧接続、既定値を一時的に 1 に変更） | 101。射影の等号の消失と単一パターンの E0474 を再現。既定値を使うほかの試験もこの設定では一部失敗した | 18.60 秒 |
| `cargo test -p benitoite --lib typeck::tests::refine_check:: -- --skip __unused_filter__`（固定値への接続後、同じ一時設定、絞り込みの指定過多） | 101。既定値を使う無関係の試験まで実行した。この実行は合格の根拠に使わず、次行で対象を限定した | 20.12 秒 |
| `cargo test -p benitoite --lib -- accessor_result_has_field_relation field_links_stop_at_alternatives_and_list_patterns budget_forgetting_keeps_positions_and_literal_conditions`（固定値への接続後、同じ一時設定） | 0。両方の欄の境界と Scope のリテラル対照が成功（3 件） | 0.61 秒 |
| `cargo test -p benitoite --test cli_process fixed_budgets_do_not_accept_when_evidence_is_missing`（実 CLI の試験の初稿） | 101。E0519 の主位置に呼び出し全体を誤って期待した。元の主位置である callee 名に合わせ、型の展開・除算の対照も CLI の出力を確認して具体化した | 29.01 秒 |
| `cargo test -p benitoite --test cli_process -- fixed_budgets_do_not_accept_when_evidence_is_missing proof_steps_report_function_limits_and_leaf_outcomes` | 0。固定予算と葉の対照 2 件成功 | 9.27 秒 |
| `cargo test -p benitoite --lib -- "${L[@]}"`（下記） | 0。変更した試験と各境界の既存試験 24 件成功 | 14.20 秒 |
| `cargo test -p benitoite --lib -- field_links_stop_at_alternatives_and_list_patterns rejects_malformed_certificates steps_exhausted_is_not_malformed` | 0。lint 修正後の欄の試験と既存の証明書の試験 3 件成功 | 19.49 秒 |
| `cargo build -p benitoite --all-targets` | 初回 101。範囲の書き出し試験の検査オプションを対照と共有するよう修正。最終 0 | 初回 32.39 秒、最終 9.64 秒 |
| `cargo run -p benitoite --example gen_skill` の後に `git status --short --branch --untracked-files=all` | ともに 0。生成した診断・文法・標準ライブラリ文書と埋め込み一覧の差は 0 件。診断表と既存の `.diag.json` の差も 0 件 | 0.47 秒、1 秒未満 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 初回 101。試験の冗長なクロージャを関数名に替えた。最終 0 | 初回 38.48 秒、最終 34.20 秒 |
| `cargo fmt --all -- --check` | 0。最終差分で整形の差なし | 4.50 秒 |

```sh
L=(accessor_result_has_field_relation
   field_links_stop_at_alternatives_and_list_patterns field_relations_follow_lean
   budget_forgetting_keeps_positions_and_literal_conditions
   arithmetic_candidates_survive_later_budget_stops
   single_value_limits_allow_the_boundary_and_reject_the_next_size
   formatted_interpolation_uses_display_width_and_checks_limits
   budget_stops_instead_of_returning_partial_coverage
   match_budget_keeps_independent_type_errors binding_
   proof_budget_is_owned_by_the_body_not_the_referenced_definition)
```

統合検査は次を 1 回実行した。通信の失敗で後続のターゲットを止めないよう `--no-fail-fast` を指定し、作業票の `scoped_calls` と `refinement_domains` も含めた。終了は 101、実時間は 226.16 秒であった。

```sh
cargo test -p benitoite --no-fail-fast \
  --test cli_process --test test_command --test package_command \
  --test reference_examples --test skill_examples --test declarations \
  --test desugar_export --test coverage_export --test golden \
  --test spec_examples --test skill_docs --test scoped_calls --test refinement_domains
```

| ターゲット | 成功 | 失敗 | 既存の ignored |
|---|---:|---:|---:|
| `cli_process` | 66 | 0 | 0 |
| `coverage_export` | 5 | 0 | 1 |
| `declarations` | 37 | 0 | 1 |
| `desugar_export` | 108 | 0 | 4 |
| `golden` | 1 | 1 | 0 |
| `package_command` | 20 | 0 | 0 |
| `reference_examples` | 1 | 0 | 0 |
| `refinement_domains` | 81 | 0 | 0 |
| `scoped_calls` | 69 | 0 | 0 |
| `skill_docs` | 8 | 0 | 0 |
| `skill_examples` | 3 | 1 | 0 |
| `spec_examples` | 7 | 0 | 0 |
| `test_command` | 55 | 0 | 0 |
| 合計 | 461 | 2 | 6 |

失敗した試験は [R70.13 の局所検査](../r70.13/results.md#検査)と同じ二件である。両方ともソケット操作が `Operation not permitted (os error 1)` となった。入力・期待値・実行条件を変えていない。

- `golden::golden_suite` は全 940 ケースを実行した。失敗は `testdata/network/` の `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt` の 10 入力（Direct・Request の両方）に限られた。参照インタプリタとの比較 296 件と check のコア IR 比較 83 件は一致した。
- `skill_examples::code_examples_in_hand_written_documents_behave_as_written` は 63 例のうち `skill/references/idioms.md:505` の `Http.listen` を使う例だけが失敗した。

統合検査の出力は 49,164 バイト、SHA-256 は `d02878f1999bcbf8629fb875665687776f56b7f1e70f9b9e460753aa168ac698`。個々のコマンドは 20 分の上限に達しなかった。最後に `git --no-optional-locks diff --check` と `git --no-optional-locks status --short --branch --untracked-files=all` がともに終了 0（各 1 秒未満）で、差分は上記の 9 ファイルとこの記録だけである。

## 計画との差と申し送り

実装範囲と署名に計画との差はない。診断表を変えなかったため、再生成による差もない。O154 の既定値の測定と決定は R70.24〜.25 の担当であり、本単位では測定の前提となる分離だけを終えた。

| 残りの範囲 | 担当と確認 | 見込み |
|---|---|---|
| R70.15 | 条件の試行の会計を接続する。本単位の欄の構築は葉の問い合わせではなく、`NoRecord` のままである。採用した葉の結果と、採用しなかった試行を別に確認する | 計画の能動時間 50〜60 分 |
| 群 C の検査・測定・レビュー | 取りまとめが別機の work で既定 lib 全件、深い入れ子で枠を確かめる試験、通信を要する既知の失敗を確認する。群の short と独立レビューも取りまとめが行う | この局所検査からは不明 |
| R70.24〜.25 と受け入れ | 製品既定値の測定・判断では `DEFAULT_PROOF_STEPS` と固定の欄の構築予算を別に扱う。新旧の受理・拒否の比較と候補の証拠を取りまとめが K10・V10 へ渡す | 実測と受け入れの所要は不明 |
