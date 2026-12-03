# R30.36 段末レビューの処置の結果

2026-11-18。実装担当 Codex。基準 B_WORK は `8f9f0e586b8bfdd8597d18b2301e666454eafa63`、ブランチは `m014/r30.36`。以下のコマンドは `<repo>` を作業ディレクトリとする。git の書き込み操作はしていない。`private/AGENTS.md` は作業木に無かった。

## 判定と実装

所見1の r26・r28・r23 は Lean の定義の読みで受理とした。`Surface.CheckInferCertificates.inferValsTel` は、宣言順に実引数を読み、`Surface.CheckFormation.bindValueTel` を残りの依存列へ適用する。後者は `Tel.rawBind (Tel.argumentsEnv v)` と有限の正規化である。したがって値3を渡した結果の関数型は、成功型が `Integer{x | x < 3}` となる。汎用の関数の型引数も外の Γ で形成できる。一般の呼び出しは `Expr.valueOf?`・`CheckValueBinding.bindingAt?` が値の項にしないので、直接の依存先が `three()` の場合は E0407 とした。述語が偽という判定ではなく、閉じた型引数を形成できない推論の失敗である。

束縛の右辺・return などの期待型位置で得る関数値の共変の結果について、実引数の値の項を宣言の位置へ対応させ、既存の `bind_parameter_terms` と `bind_ity_values` で結果型へ代入する。入れ子の関数自身の束縛は既存の持ち上げで保つ。一般の呼び出しなど値の項が無い位置はスロットのまま残す。型引数の形成の検査は、兄弟のスロットに加え、関数値を返す別の呼び出しから持ち越したスロットを E0407 とする。

推論位置での内側のスロットの制限、関数の引数の逆変と潜在失敗型の不変の検査は従来の第三相に残す。通常の判定関数など、関数値を返さない呼び出しの結果を閉じる規則は変えない。値の実行順・篩の層・義務を保ち、非値の型引数を基の型に落として受理しない。大きい局所は `#[inline(never)]` の補助の関数へ分けた。

所見2の01-12は `Surface.AtScopeLower.lowerExpr`・`lowerBlock`・`lowerClauses` を読んで写した。resume の引数を読むこと、式内のラムダ・Lazy・handle の保護本体を `.atBind` で辿ること、handle の操作節・失敗節と with の本体を `.normal` で辿ること、with の値は出現の様式を保つことを書いた。Lean の定義自体は変えていない。

所見2・3の処理系の狭さは denials の表へ追記し、受け持ちは docs/todo の TODO-345・TODO-346 と文字で書いた。Rust と Lean の実行で確かめた事実と、レビューでの定義の読みを区別した。所見4の07-04の対応表は、交換の書き出し・比較器の接続、37入力中36入力の比較結果、1入力の比較不能と全比較成功の未確認にそろえた。新しい全比較を実施したという記述ではない。

## 変えたファイル

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/src/typeck/calls.rs` | 関数値を返す期待型位置の呼び出しの結果へ、値の引数を代入する補助の関数と利用。 |
| `crates/benitoite/src/typeck/context.rs` | 型引数の形成で、関数値の結果から持ち越すスロットも拒否する。 |
| `crates/benitoite/tests/refinement_domains.rs` | 元の3入力を含む受理12行・拒否3行の回帰表。改造の保管後にも参照が切れないよう、試験には入力の本文を置いた。 |
| `docs/design/01-spec/01-12-core-calculus.md` | At の走査の記述を Lean の定義の写しにそろえる。 |
| `docs/design/02-impl/02-05-typechecker.md` | 結果の関数型への値の代入と型引数の形成、従来の第三相に残す位置を説明する読者の追随。 |
| `docs/design/07-quality/07-04-formal-semantics.md` | At の対応表の接続・比較の記録を同章の他の箇所にそろえる。 |
| `r30/r30.28/denials.md` | 所見2・3の狭さと受け持ちを追記する。 |
| `r30/r30.36/results.md` | 本記録（新規）。 |

署名、Lean、組込みの表、標準の `.bnt`、VM の呼び出し規約は変えていない。指定の外の読者の変更は無い。

## 回帰表の行

`generic_type_arguments_from_dependent_function_results` は型検査の公開の入口を既存の `run_rows` で使う。各行に Lean の定義名のコメントがある。

| 元の入力・行のラベル | 元のリテラル3 | 先に束縛した局所 n | 引数2個・宣言順 | 引数2個・逆順 | 非値 three() |
|---|---|---|---|---|---|
| r26 / result（Result の成功型） | 受理 | 受理 | 受理 | 受理 | E0407 |
| r28 / option（Option の要素型） | 受理 | 受理 | 受理 | 受理 | E0407 |
| r23 / check（Refinement.check の結果） | 受理 | 受理 | 受理 | 受理 | E0407 |

引数2個の行は `make(n: Integer, marker: Integer)` へ `n: 3, marker: 99` 又は `marker: 99, n: 3` を渡す。計15行で、受理12行・拒否3行である。

## 修正前の再現と途中の失敗

本番のコードの変更前に全ターゲットをビルドし、元の3入力を `target/debug/benitoite check <改造>/r30/r30.36/inputs/<入力>.bnt` で実行した。r23・r26・r28 は全て終了3であった。回帰表を先に加えて実行した完全名の試験も、同じ理由で失敗した。

```text
cargo build -p benitoite --all-targets
Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 42s
終了0、102.190秒

cargo test -p benitoite --test refinement_domains -- --exact generic_type_arguments_from_dependent_function_results
refine obligation query failed: IllSorted(UnboundVar(ArgSlot { call: NodeId(35), index: 0 }))
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 39 filtered out; finished in 0.09s
終了101、1.539秒

r23: exit=3、ArgSlot { call: NodeId(34), index: 0 }
r26: exit=3、ArgSlot { call: NodeId(35), index: 0 }
r28: exit=3、ArgSlot { call: NodeId(29), index: 0 }
```

最初の修正では、非値の試験の補助関数を import より前へ置いて E0219 になった。補助関数を末尾へ移し、所期の E0407 を検査する入力に直した。

最初の `cargo test -p benitoite --lib typeck::` は `569 passed; 3 failed; 2 ignored`（試験44.38秒、コマンド60.251秒）であった。失敗の完全名は次のとおりである。

```text
typeck::tests::refine_check::call_result_scans_latent_failure_types
typeck::tests::refine_check::inner_covariant_slot_is_rejected_at_inference_positions
typeck::tests::refine_check::tester_value_and_results_are_typed
```

結果の全ての関数型へ先に値を代入すると、前二件の既存の拒否条件を回避し、型引数の全スロットを形成の段で拒否すると、三件目の通常の判定関数の結果の閉じ方に先行してしまうためであった。既存の試験と期待は変えず、代入を期待型位置・共変の結果に限定し、形成の検査を兄弟のスロットと関数値を返す呼び出しのスロットに限定した。次の型検査全件は成功した。最初の fmt の check は整形差で終了1になり、`cargo fmt --all` で直して再検査した。

## 完了条件と局所の検査

各 cargo コマンドは `rtk proxy` 経由で実行した。Python から起動した各コマンドには1,200秒の上限を付けた。20分を超えたコマンドは無い。以下は実際の出力の行である。

| コマンド | 終了 | 所要（秒） | 出力の行 |
|---|---:|---:|---|
| `cargo test -p benitoite --test refinement_domains -- --exact generic_type_arguments_from_dependent_function_results` | 0 | 5.684 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 3.67s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 39 filtered out; finished in 1.14s`` |
| `cargo build -p benitoite --all-targets` | 0 | 14.735 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.66s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 36.446 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 36.34s`` |
| `cargo fmt --all -- --check` | 0 | 3.772 | ``出力無し`` |
| `cargo test -p benitoite --lib` | 101 | 101.074 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.15s``<br>``test result: FAILED. 2074 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 99.77s`` |
| `cargo test -p benitoite --test refinement_domains` | 0 | 4.739 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s``<br>``test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.63s`` |
| `cargo test --test spec_examples` | 0 | 5.097 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s``<br>``test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.72s`` |

途中の型検査の再実行とスタックの検査も、次のとおり成功した。

```text
cargo test -p benitoite --lib typeck::
Finished `test` profile [unoptimized + debuginfo] target(s) in 14.08s
test result: ok. 572 passed; 0 failed; 2 ignored; 0 measured; 1539 filtered out; finished in 44.56s
終了0、59.793秒

cargo test -p benitoite --lib pipeline::tests::stages_fit_the_measured_stack_
Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 5 passed; 0 failed; 5 ignored; 0 measured; 2103 filtered out; finished in 1.40s
終了0、1.499秒
```

最後の lib 全件でも `stages_fit_the_measured_stack_*` の実行対象5件は全て成功した。5件の ignored は既存の長い試験であり、追加の ignore や試験の除外は無い。

元の入力の実 CLI は、各行に対して次の二つのコマンドを実行した（`<入力>` は下表の名前）。

```sh
target/debug/benitoite check docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.36/inputs/<入力>.bnt
target/debug/benitoite run docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.36/inputs/<入力>.bnt
```

| 入力 | 修正前の check | 修正後の check | 修正後の run | 修正後の出力 |
|---|---:|---:|---:|---|
| r23 | 3 | 0 | 0 | 出力無し |
| r26 | 3 | 0 | 0 | 出力無し |
| r28 | 3 | 0 | 0 | 出力無し |

lib の6件は **sandbox の既知の失敗** である。失敗は全てソケット操作の `Operation not permitted` であり、完全名は次のとおりである。既知の6件を除く失敗は0件である。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

| 完了条件 | 結果と根拠 |
|---|---|
| 所見1の r26・r28・r23 が終了3にならず、Lean の判定で期待を決めた表が成功する | 済み。上記の実 CLI は3入力とも check/run の終了0。完全名の表の試験は `test result: ok. 1 passed`。受理12行と E0407 の拒否3行で確認。 |
| 所見2の狭さと所見3の J-R30-8 の狭さを管理する | 済み。`denials.md` の「処理系が Lean より少なく受理する行」は既存1行と追加2行の計3行。TODO-345・TODO-346 を受け持ちに記し、docs/todo へのリンクは無い。同表の相対リンクのファイルの存在を Python で確認。 |
| 所見2の01-12を Lean の写しへ直す | 済み。`AtScopeLower.lowerExpr`・`lowerBlock`・`lowerClauses` と該当段落を照合。仕様の例の検査は `7 passed; 0 failed`。 |
| 所見4の07-04の対応表を章内でそろえる | 済み。対応表の1551行の「未接続」を直し、同章577行・980行の接続・37入力の比較・全比較成功の未確認と照合。 |
| lib の全件の失敗0 | sandbox の既知の失敗。2074件成功、指定の HTTP 6件だけが失敗、33件 ignored。既知の6件を除く失敗0。sandbox 外の成功の確認は取りまとめへ申し送る。 |
| 指定の局所の build・clippy・fmt と最後の統合全件 | 済み。全ターゲットの build/clippy と fmt は終了0。最後の refinement_domains は40件、spec_examples は7件成功。 |

## test-audit の作成時の関門

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

引数に依存する結果型の関数値を呼び、その結果から汎用の関数の型引数を決めるとき、値の依存先は受理し、非値は利用者の診断にする契約を守る。名前付き引数は記述順によらず宣言の位置で対応させる。内部の誤りを期待として許さない。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

結果の関数型へ外側の値を代入しない、引数の位置を記述順と混同する、非値から型を閉じたとみなす、又はスロットが残る型引数を義務の照会へ渡す退行で失敗する。元の3入力と表の試験は本番の修正前に同じ内部の誤りを再現した。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

既存の generic_type_arguments_in_dependent_arguments は兄弟の引数内の期待型を検査し、呼び出しで得た関数値をさらに呼んだ結果の型は通らない。今回はその別の出どころを型検査の公開の入口の一つの表にまとめた。準備と診断の確認は既存の run_rows を使い、層ごとの同じ試験は加えていない。推論位置・潜在失敗型・判定関数の既存の3試験は、それぞれの独立した契約を守るため残し、期待も変えていない。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

要しない。既存の公開の check の入口から、本物の構文解析・名前解決・型検査と診断を確かめる。本番の公開範囲・フラグ・テスト専用の注入点を足していない。

試験の削除は無い。本番のコードは52行追加・6行削除（差し引き+46行）、試験は88行追加・削除0である。新しい深い入れ子・長い列の試験は無い。回帰表の試験は1.14秒であり、10秒を超える長い試験へ移す必要は無い。gc-stress 構成の追加の実行は未実施。

## 共通指示9の grep と差分

```sh
git diff 8f9f0e586b8bfdd8597d18b2301e666454eafa63 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は0行、grep の終了は1（一致無し）であった。試験のモジュールの外の該当行も0行で、理由を付す例外は無い。`git diff --check` は終了0、出力無しであった。

## 計画からのずれと申し送り

- 指示の写しと文書の内容の食い違いは見つからなかった。R30.35・.36 の本文は units.md が分割先として示す `units-de.md` にあった。読む Lean の `CheckInferCertificates.lean` は `Surface/` にあり、`bindValueTel` の本体はその形成の定義の `Surface/CheckFormationData.lean` にあるため、そこまで辿って確認した。
- 変更は指定されたファイルと新規の results.md に限る。利用者の書ける形に関する変更は、指示で名指しされた関数値の依存する結果と型引数の形成の処置に限る。初回の広すぎた変更は既存の試験で見つけて直し、試験を弱めていない。
- `scripts/check.sh --level work` は依頼の補足に従い取りまとめが実行する。Lean の実入口の実行、交換の全比較、長い `scripts/check-formal.sh`、gc-stress 全件は未実施。01-12は定義を読んだ写しで、定義や証明は変更していない。
- sandbox 外での HTTP 6件の確認、改造全体の受け入れ、R10b の反例の台本の final 列、コミットと取り込みは取りまとめへ申し送る。
- 所見2・3の受理の拡張は、この単位では実装していない。TODO-345・TODO-346 の受け持ちを記録した。07-04の全比較の未確認も、そのまま明示した。
- 20分を超えたコマンドは無い。60〜120分の見込みの上端の2倍を超えていない。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。work は別機で走らせた: `scripts/check.sh --level work --base 8f9f0e586b8bfdd8597d18b2301e666454eafa63`（版 `b4e00c73a`、自動の選択、統合テストの全て）、外側 579 秒、終了 1。fmt・lint_default・lib_default（2,080 件成功、失敗 0、無視 33）は成功した。N2 の HTTP の 6 件は sandbox の外では成功している。tests_related は `random_programs::random_differential` の 60 秒の予算の超過で失敗した。反例は 0 件（300 本、71.7 秒）だった。

check.sh は最初に失敗した単位で止まる。また cargo は失敗した試験のバイナリより後のバイナリを走らせない。このため、上の実行では `random_programs` より後の統合テスト 14 本と、単位 source_rules・skill_generated・spec_tally が走っていない。R30.35 と R30.31 の直しの work の記録も同じ止まり方をしていた。残りを名指しして別機で走らせた: `scripts/check.sh --level work --base 8f9f0e586b8bfdd8597d18b2301e666454eafa63 --only tests_related,source_rules,skill_generated,spec_tally` に `--test` で reference_examples・refinement_domains・runtime_builtins・scope_annotations・scoped_calls・skill_docs・skill_examples・spec_examples・stdlib_doc_examples・test_command・verify・vm_handlers・vm_lazy・vm_reference_cells を指定した。版は `86cc2457f` で、`b4e00c73a` からの差は文書だけである。外側 200 秒、終了 0、250 件成功、失敗 0。二つの実行を合わせると、R30.36 の版で work の全ての単位が通っており、失敗は random_differential の予算の超過だけである。R30.36 は R30.35 と R30.31 を含むので、両者の記録の欠けもこの実行で埋まる。

stack_probe（`cargo run --release -p benitoite --example stack_probe -- measure <形> max all`、13 の形、手元、112 秒）は、R30.35 の後と同じ値だった（`call` 一段 6,250、`list-type` 一段 1,149、`refinement-decomposition` 一段 1,776。ほかの形も r30.31 の表と同じ）。全て基準の内である。

段末レビューの処置の確認（`reviews/RV-R30-stage-claude.md` の末尾）は可だった。新しい所見 N1（軽）は `r30/r30.28/denials.md` の DET-R09 と docs/todo の TODO-347 に回した。N2（情報）は上の lib_default の実行で確かめた。
