# R10a.06 の結果

2026-11-10。推論の型 `ITy` に `ITy::Refined`・`IRefinedTy` を、制約 `Constraint` に `Refine`・`RefineObligation`・`ValueCtxId`・`ValueCtx`・`ValueCtxEntry` を足し、arms.md の `ITy` 49 行と `Constraint` 10 行の腕をそろえた。`Constraint::Refine` は作らず、解く処理では捨てずに保留の列へ残す。テストは足していない。

## 1. 基準と変えたファイル

- B_WORK: `ef8ce6f81861d81644b48d092ab7d5516e5b2d18`
- ブランチ: `m014/r10a.06`
- 変えたファイル: 10（ソース 9、この記録 1）。ソースはすべて arms.md 第2節・第3節のファイルであり、腕の外は変えていない。
- signatures.md の署名（名前・欄・導出・引数）は変えていない。`RefinedTy` を構造体の式で作る箇所はない（`Ty::refined` だけを通る）。テストは足していない。

| ファイル | arms.md の行 | 内容 |
|---|---|---|
| `crates/benitoite/src/typeck/infer.rs` | — | `ITy::Refined`・`IRefinedTy`・`Constraint::Refine`・`RefineObligation`・`ValueCtxId`・`ValueCtx`・`ValueCtxEntry`。`Constraint::Refine` は作らない |
| `crates/benitoite/src/typeck/context.rs` | `ITy` 49 | `substitute`（`Ty` → `ITy`）の篩型の仮置きを、基を写して述語を保つ `ITy::Refined` に置き換えた |
| `crates/benitoite/src/typeck/scoped_calls.rs` | `ITy` 1・2・3 | `scope_shape`・`candidate`・`resolve_handler_body` を基へ委ねる |
| `crates/benitoite/src/typeck/solve/effect_key.rs` | `ITy` 4（迷う） | 案 A（述語も鍵に含める）を採り、`Part::Refined` に述語の構造を入れた |
| `crates/benitoite/src/typeck/solve/provenance.rs` | `ITy` 5〜13 | `build_value` の二つの走査・`known_value_part` の二つの腕・`uses_marked`・`intrinsic_type`・`recovered_type`（篩を保って写す）・`has_recovery`・`provisional_dependency` |
| `crates/benitoite/src/typeck/traits/solve.rs` | `ITy` 16・18・19・20 | `resolve` の頭・`charge_type`・`finalize_normalized`（`Ty::refined` で作り直す）・`unresolved_argument` |
| `crates/benitoite/src/typeck/calls.rs` | `ITy` 21〜27 | `prepare`・`ready`・`generate` の二つ・`resolve_arguments`・`builder` の二つ |
| `crates/benitoite/src/typeck/solve.rs` | `ITy` 28〜45、`Constraint` 4〜10 | `fresh_head`、`zonk_checked`（`ZonkHead::Refined`・`ZonkStep::Args` を含む）、`invalid_contract`、`finalize_zonked`・`finalize_failure_type_normalized`（`Ty::refined`）、`unresolved_type`、`occurs`、`restrict_clauses`、`equal_with_outer` の `(Refined, Refined)`、`poison`、`diagnostic_type`、`bounds`、`contains_float`、`failure_mentions_row`、`has_error`、制約の 7 箇所 |
| `crates/benitoite/src/typeck/effects/special.rs` | `ITy` 47・48、`Constraint` 1〜3 | `try` の対象は基へ委ね（再帰で同じ処理）、戻り値の要素型は基で選ぶ。制約の 3 箇所は列挙に加えただけ（義務は冒頭の `ctx.add` で残る） |
| この記録 | — | `r10a/r10a.06/results.md`（新規） |

腕を足していない行は、`ITy` 14（`traits/mod.rs` の `check_rigid_bound` の構築）、15（同 `check_parameter_bound` の `if let`）、17（`traits/solve.rs` の `if let`）、46（`effects/handle.rs` の構築）、49（`Ty` の腕。上の `substitute` で置き換えた）である。15・17 は `if let` なので網羅の腕を要さない。

### 1.1 `Ty::refined` と値の番号

「篩を保って写す」の腕は、基を写して束縛名と述語をそのまま保つ。`finalize_zonked`・`finalize_failure_type_normalized`・`finalize_normalized`・`diagnostic_type` は確定した `Ty::refined` で作り直し、`recovered_type`・`substitute`・zonk は `ITy::Refined` を作り直す。どれも値の番号を移さない（`shift_values`・`bind_values` を使わない）。`FnTy` の中の番号は signatures.md 第2.1節の `Tel` の数え方のままであり、`Ty` と `ITy` の間で移さない。

## 2. arms.md に無かった `match`

コンパイラが示した未掲載の `match` は 0 である。`cargo build -p benitoite --all-targets` は腕を足した後の全部の場合を網羅で受け付けた。clippy の `wildcard_enum_match_arm` は、この単位で新しく書いた腕の中の `_`（基の型を調べる内側の match）だけを指摘したので、すべての場合を並べた腕に直した。既存の `match` を新しく分類し直した箇所はない。

内側の match で、外側の腕が先に基へ委ねるために届かない次の 2 箇所は、網羅のために腕を置き、コメントで届かないことを書いた。

| ファイル:関数 | 振り分け | 理由 |
|---|---|---|
| `provenance.rs` の `known_value_part` の子を選ぶ内側の match | 基へ委ねる（外側の腕が先に処理する） | 外側の `ITy::Refined` の腕が基の子へ経路を渡すため届かない |
| `scoped_calls.rs` の `scope_shape` の内側の match | 基へ委ねる | 外側の `if let` が `Con` に限っているため届かない |

## 3. `Constraint::Refine` を残した箇所

`Constraint::Refine` はこの単位では作らない。解く処理で出会った場合は、解かず・捨てず、`Body::constraints`（`ctx.add` の保留の列）に残す。判定は後の単位がこの列を集めて行う。

| # | ファイル:関数（arms.md の行） | 残し方 |
|---:|---|---|
| 1 | `effects/special.rs` の `solve` の分類（`Constraint` 1） | 冒頭で `Try`・`Resource` 以外を `ctx.add` 済み。腕は `continue` で列挙に加えるだけ |
| 2 | `effects/special.rs` の `solve` の対象の取り出し（`Constraint` 2） | 同上。腕は `{}` |
| 3 | `effects/special.rs` の `solve` の最終の巡（`Constraint` 3） | 同上。腕は `{}` |
| 4 | `solve.rs` の `Solver::solve` の分類（`Constraint` 4） | `Constraint::Refine(o) => ctx.add(Constraint::Refine(o))` |
| 5 | `solve.rs` の `Solver::solve` の宣言・通常の列（`Constraint` 5） | 分類で保留の列へ回している。届いた場合も `ctx.add` で残す |
| 6 | `solve.rs` の `Solver::solve` の節の生成後（`Constraint` 6） | `ctx.add` で残す |
| 7 | `solve.rs` の `Solver::generated_constraints` の分類（`Constraint` 7） | `ctx.add` で残す |
| 8 | `solve.rs` の `Solver::generated_constraints` の解く列（`Constraint` 8） | 分類で保留の列へ回している。届いた場合も `ctx.add` で残す |
| 9 | `solve.rs` の `Solver::solve_pair`（`Constraint` 9） | 解かずに `ctx.add` で残す |
| 10 | `solve.rs` の `Solver::bounds`（`Constraint` 10） | 境界の制約ではないので、`ctx.add` で戻して `continue` する |

1〜3 は `effects::solve` の冒頭で `ctx.constraints` から取り出した制約を `ctx.add` で戻しているため、`Refine` はそこで既に残っている。腕は網羅のためだけにあり、義務を捨てる経路はない。

`match` の腕ではないが、`traits/solve.rs` の `solve_classes` も `std::mem::take(&mut ctx.constraints)` の後、`Class` でない制約を `ctx.constraints.push(c)` で戻す（`let ... else` の分岐）。`Constraint::Refine` はここでも捨てられない。ほかに `ctx.constraints` を取り出す箇所は `solve.rs` の二つと `effects/special.rs` の一つだけであり、いずれも上の表の腕で残す。

## 4. `substitute` の仮置きの置き換え

`crates/benitoite/src/typeck/context.rs` の `substitute`（`Ty` → `ITy`）の `Ty::Refined(_) => ITy::Error` を、基を `substitute` で写し、束縛名と述語をそのまま保つ `ITy::Refined` に置き換えた。型の置換は値の番号を変えないので、述語は写さない。

置き換えた後の `grep -n 'ITy::Error' crates/benitoite/src/typeck/context.rs` は 4 行であり、篩型の腕に当たる行は 0 である。

```text
493:            return ITy::Error;
497:            ITy::Error
627:            if !matches!(ty, ITy::Var(_) | ITy::Error) {
768:            return (ITy::Error, vec![], ITy::Error);
```

いずれも篩型の腕ではなく、既存の誤りの型の扱いである（493・497 は宣言のない型の既定、627 は未確定の型の判定、768 は本体の初期値）。

## 5. 途中の検査

すべてリポジトリの根で実行した。

| コマンド | 終了状態 | 主な出力 |
|---|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 46.87s`` |
| `cargo test -p benitoite --lib typeck::`（B_WORK の写し） | 0 | `test result: ok. 227 passed; 0 failed; 1 ignored; 0 measured; 1199 filtered out; finished in 39.73s` |
| `cargo test -p benitoite --lib typeck::`（変更後） | 0 | `test result: ok. 227 passed; 0 failed; 1 ignored; 0 measured; 1199 filtered out; finished in 41.25s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 警告なし（``Finished `dev` profile ... in 7.70s``） |
| `cargo fmt --all -- --check` | 0 | 差分なし（先に `cargo fmt --all` を一度実行した） |
| `git diff ef8ce6f81861d81644b48d092ab7d5516e5b2d18 -- crates/benitoite \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` | 1 | 0 行（一致なし） |

`typeck::` の件数は前後とも 227 件成功・0 件失敗・1 件 ignored であり、変わっていない。

### 5.1 B_WORK の件数の取り方（計画からのずれ）

依頼は「作業の前に B_WORK で一度実行する」であるが、実装を始めた後に実行した。作業ディレクトリの `HEAD` が B_WORK と同じ `ef8ce6f8…` であることを確かめ、`git archive HEAD` で作った一時の写し（B_WORK と同一のソース）で `cargo test -p benitoite --lib typeck::` を実行し、その行を上の表に写した。worktree を checkout する操作はしていない。テストは変えていないので、変更後の件数と一致する。

## 6. 計画からのずれと申し送り

### 6.1 ずれ

1. **B_WORK の件数を実装の後に取った。** 5.1 のとおり。ソースは `git archive HEAD` の B_WORK の写しであり、件数は同じである。
2. **`bounds` の篩型の腕は、基の型で制約を積み直す。** 境界の検査は基の型で決まるため、`Constraint::OneOf`・`Equality`・`Key` の `ty` を基にした制約を保留の列へ積み直した。篩の述語は値の義務が扱う。
3. **`calls.rs` の内側の match に `ITy::Refined(_)` の腕を置いた。** 基がさらに篩型になることは `Ty::refined` の正規形では起きない。届いた場合は署名を返さない（`None`・`Err`・`true` の既存の扱い）。
4. **`known_value_part` の子を選ぶ内側の match と `zonk_checked` の組み立ての欠落した経路は、届かない防御の腕を持つ。** 前者は `Vec::new()`、後者は `ITy::Error` を返す。panic はしない。どちらも実際には通らない（前者は外側の腕が先に基へ委ね、後者は子が必ず一つ組み立てられる）。
5. **テストは足していない。** 完了条件は既存のテストが変わらないことであり、新しい振る舞いを受け付ける入口がまだ無いため、test-audit の作成時の関門は使っていない。

### 6.2 申し送り

- R10a.28 へ: 保留の列に残した `Constraint::Refine` を集め、`RefineObligation` の `from`・`to`・値の文脈の型を確定して判定すること。`equal_with_outer` の `(Refined, Refined)` は基を単一化して述語を構造の等号で比べるだけであり、正規形の一致の仕上げは R10a.28 が行う。
- R10a.28 へ: `ITy::Refined` は `Ty::refined` と同じ正規形（基が篩型にならない）を前提にしている。Equal の判定でもこの前提を崩さないこと。
- 後の単位へ: `ValueCtx`・`ValueCtxEntry` は型だけを置いた。置き場（推論の状態の表）と `Fact` の生成はまだ無い。
- R10b へ: `EffectConstraintKey` は述語の構造を鍵に含める（案 A）。束縛名は含めない。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base ef8ce6f81861d81644b48d092ab7d5516e5b2d18 --test golden --test desugar_export --test coverage_export`（dry-run で選択を確かめた後、macOS の `/usr/bin/time -l` を付けて一度） |
| 選んだ単位 | fmt・lint_default・lib_default・tests_related（golden・desugar_export・coverage_export）・source_rules・skill_generated・spec_tally |
| 終了状態 | 0（selected checks passed）。lib 1,405 件成功・22 件 ignored。統合テストは 3・49・2 件成功 |
| 外側の時間・最大常駐量 | 184.06 秒・2,526,969,856 バイト |
| ヒープの検査 | 対象外。`typeck/` だけを変え、07-03「四水準の責任と例外」の例外の行に当たらない |

取りまとめの点検: 単一化（`Solver::equal_with_outer`）は、篩型どうしで基を単一化して述語を構造の一致で比べ、片方だけが篩型なら既存の不一致（E0401）に落とす。黙って等しいとする経路は無い。群 A のレビューへの申し送り: `IRefinedTy` は欄が公開で正規化されないまま作れるので、入れ子の篩や連言の向きが違うだけの型を等しくないと判定しうる（厳しい側の誤り）。正規化の位置は Equal・Flow の規則を作る群 E（R10a.18〜.20）で決める。
