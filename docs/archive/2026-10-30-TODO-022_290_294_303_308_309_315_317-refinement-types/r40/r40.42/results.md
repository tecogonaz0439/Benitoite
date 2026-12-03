# R40.42: 括弧で囲んだ頭を値の引数の「直接の頭」にしない

2026-11-20。担当は Claude Opus 5.5。作業場所は `<repo>`（git worktree）、ブランチは `m014/r40.42`、基準 B_WORK は `4d191182bbc3a243dd25dc7cb7ec9028a0dae97f` である。開始時の HEAD は B_WORK と一致した。作業木に元からあった未追跡の `pending-notes.md` は触らず、コミットにも含めていない。

背景は `reviews/RV-R40-stage.md` の重-1（括弧の頭の呼び出しでリストのリテラルを値として扱い、Lean が断る形を受理する）と軽-1（直接の頭の判定が三か所に別々に書かれている）である。

## 実装

`crates/benitoite/src/typeck/calls.rs` を次のように変えた。

- 新しい補助 `bare_callee_binding(ctx, callee)` は、頭が裸の `Expr::Name` のときだけ名前の束縛を返す。括弧で囲んだ頭は返さない（Lean の `S/Desugar.lean` の `directCallee` が `.paren` に `none` を返すのに揃える）。`PendingCall` の `range_callee` もこの補助で作る（字面は以前の `if let Expr::Name` と同じ意味）。
- 新しい判定 `is_direct_value_callee(ctx, binding)` に、直接の頭の種類（`Fn`・`BuiltinFn`・`Op`・`Method`）を一か所で書いた。doc コメントに、Lean の `directCallee` との対応、括弧・局所・式の頭は間接の呼び出しでスロットの経路を使うこと（設計書 01-12「呼び出し」、02-05）、中間表現の `Callee::keeps_values` との差（`Field`・`Tester` は中間表現では値の引数を束縛しないが、型検査はスロットで検査する。型検査が狭い側の差）を書いた（軽-1）。
- `direct_value_head` は `is_direct_value_callee(ctx, bare_callee_binding(ctx, &call.callee))` だけになった。以前は `value_root(&call.callee)` で頭の括弧を外していた（重-1 の原因）。
- `direct_value_terms` の頭の条件も `is_direct_value_callee(ctx, call.range_callee)` に置き換え、前のコメントの種類の列挙を `is_direct_value_callee` への参照に改めた。

中間表現の判定（`ir/desugar/exprs.rs` の `Callee::keeps_values`）は変えていない。`value_root` は期待型の根を決める別の用途（617行付近）で残る。

### 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/calls.rs` | 上の実装 |
| `crates/benitoite/tests/refinement_domains.rs` | `value_arguments_instantiate_dependent_calls` から呼ぶ表 `parenthesized_heads_follow_lean_entry`（13行）を足した |
| `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40.42/results.md` | 本記録 |

## 試験の各行の結果

表 `parenthesized_heads_follow_lean_entry`（`value_arguments_instantiate_dependent_calls` の中で走る）。各行のコメントに Lean の対応を「R40-L.13g」と書いた（`#guard` の名前は取りまとめが足す）。期待は Lean の `directCallee`・`S/CheckInfer.lean` の `.call` の `| none =>`・`bindingAt?`・`Expr.valueOf?`（リストを値にしない）と `argValueOf?`（直接の頭だけリストを値にする）を、レビューの読みに沿って書いた。

| 行 | 入力の要点 | 期待 | 変更後 | 変更前（レビューの再現） |
|---|---|---|---|---|
| q01 | `bind y <- (List.at)(xs: [1, 2], i: 1)` | Reject(E0474) | 一致 | 受理 |
| 入れ子の括弧 | `(((List.at)))(xs: ([1, 2]), i: 1)` | Reject(E0474) | 一致 | 受理 |
| 対照 | `(List.at)(xs: [1, 2], i: 2)` | Reject(E0474) | 一致 | E0474 |
| 対照 | 裸の `List.at(xs: [1, 2], i: 1)` | Accept | 一致 | 受理 |
| 対照 | 裸の `List.at(xs: [1, 2], i: 2)` | Reject(E0474) | 一致 | （新しい行） |
| 対照 | `bind xs <- [1, 2]` の後に `(List.at)(xs: xs, i: 1)` | Reject(E0474) | 一致 | E0474 |
| 対照 | `bind f <- List.at` の後に `f(xs: [1, 2], i: 1)` | Reject(E0474) | 一致 | E0474 |
| q09 | `(need)(xs: [1, 2, 3], k: 3)`（`k: Integer{v \| v = List.length(xs)}`） | Reject(E0474) | 一致 | 受理 |
| 対照 | `(need)(xs: [1, 2, 3], k: 2)` | Reject(E0474) | 一致 | E0474 |
| 対照 | 裸の `need(xs: [1, 2, 3], k: 3)` | Accept | 一致 | （新しい行） |
| q11（逆変の位置） | `(need)(xs: [1, 2, 3], g: h)`（`g: function(x: Integer{v \| v < List.length(xs)}) -> Unit`、`h(x: Integer{v \| v < 3})`） | Reject(E0474) | 一致 | 受理 |
| 対照（スカラー） | `(need)(n: 2, x: 1)`（`x: Integer{v \| v < n}`） | Accept | 一致 | 受理 |
| 対照（スカラー） | `(need)(n: 2, x: 3)` | Reject(E0474) | 一致 | （新しい行） |

変更前の `calls.rs`（B_WORK の版）に一時的に戻して同じ試験を走らせ、最初の新しい行で落ちることを確かめた（その後に変更後の版へ戻した）。

```text
parenthesized heads/parenthesized List.at does not read the literal length: expected E0474
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 78 filtered out; finished in 4.91s
```

## 受理から拒否に変わった既存の行

無い。既存の試験・golden・探りは、下の検査で全て変更なしに成功した。

## 検査

| コマンド | 終了状態 | 外側の時間 | 出力の行 |
|---|---|---|---|
| `cargo build -p benitoite` | 0 | 45 秒 | `Finished \`dev\` profile` |
| `cargo test -p benitoite --test refinement_domains --test desugar_export --test golden --test property_library` | 0 | 2 分 22 秒 | desugar_export `ok. 71 passed; 0 failed; 1 ignored`、golden `ok. 2 passed; 0 failed; 0 ignored`、property_library `ok. 21 passed; 0 failed; 2 ignored`、refinement_domains `ok. 79 passed; 0 failed; 0 ignored` |
| `cargo test -p benitoite --lib` | 0 | 2 分 47 秒 | `test result: ok. 2126 passed; 0 failed; 33 ignored` |
| `cargo clippy -p benitoite --all-targets` | 0 | 21 秒 | 警告・誤り 0 件 |
| `cargo clippy -p benitoite --lib --tests --examples --no-default-features --features gc-mark-sweep`（check.sh の lint_default と同じ指定） | 0 | 21 秒 | 警告・誤り 0 件 |
| `cargo fmt --all -- --check` | 1 → `cargo fmt --all` の後に 0 | 4 秒 | 試験のファイルの一行の折り返しだけを直した |

golden は担当の環境で `network/` を含めて成功した（sandbox の既知の失敗は出なかった）。長い検査は走らせていない。work の検査は取りまとめが行う。

完全名の存在と成功（fmt の後に実行）:

```text
$ cargo test -p benitoite --test refinement_domains -- --list | grep value_arguments_instantiate_dependent_calls
value_arguments_instantiate_dependent_calls: test
$ cargo test -p benitoite --test refinement_domains -- --exact value_arguments_instantiate_dependent_calls
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 78 filtered out; finished in 5.70s
```

## test-audit の作成時の関門

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
   - 括弧で囲んだ頭・局所の頭の呼び出しは間接の呼び出しであり、リストのリテラルの長さを後続の引数の義務（等号・添字の範囲・逆変の位置の関数の引数の篩）に使わないこと（P1: 処理系の受理が Lean の `checkProgramAccepted` の範囲に収まる）。裸の頭とスカラーの値の受理は保つこと。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。
   - 直接の頭の判定が再び括弧を外す、または候補の選択と全値・混在の経路の判定がずれて、間接の呼び出しにリストの値の項が入る退行（RV-R40-stage の重-1 そのもの。変更前の版で落ちることを確かめた）。逆に、修正が広すぎて裸の頭のリストの長さやスカラーの値の関係まで落とす退行（対照の受理の行が捕まえる）。
3. 既存のテストがその失敗を捕まえないのはなぜか。
   - 既存の値の引数の表（`value_arguments_instantiate_dependent_calls`・`value_call_heads_follow_lean_entry`）と `list_literal_arguments_follow_lean_entry` は全て裸の頭の呼び出しであり、括弧の頭の行が無かった。新しい試験を作らず、既存の表の関数から呼ぶ表として行を足した。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。
   - 要しない。公開の入口（`pipeline::check`）だけを使う。

## 共通の指示 10 の grep

`git diff 4d191182bbc3a243dd25dc7cb7ec9028a0dae97f -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'` は 0 行（grep の終了状態 1）である。

## 申し送り

1. Lean の対応の `#guard` の名前（R40-L.13g）は、取りまとめが行のコメントへ足す。期待は Lean のビルドで確かめていない（並行の単位 R40-L.13g が確かめる）。
2. 中間表現の `Callee::keeps_values` は `Benitoite.Failure.raise` を束縛する頭（`Callee::Bound`）として扱うが、型検査の `is_direct_value_callee` は raise の束縛の種類（`BuiltinFn` なら直接の頭）を区別しない。raise の引数に依存する篩が無ければ受理に影響しないと推すが、この単位では確かめていない（依頼の範囲外。差の記録だけを残す）。
