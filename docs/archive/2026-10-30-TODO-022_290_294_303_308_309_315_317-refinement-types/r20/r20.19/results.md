# R20.19 葉の検査の完成

2026-11-13。基準のコミット B_WORK は `462f804759308fe39c8fe523b872eeae0fd512ff`、ブランチは `m014/r20.19`。`<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしておらず、読むだけの `git log`・`git diff`・`git status` を使った。コミットと取り込みは取りまとめが行う。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/proof/builtin/mod.rs` | 本番の `check_raw` に `sameObservation` の参照付きの腕と `fieldAtom`・`measured` の候補の照合を足した。テストに `check_raw_matches_lean_registry` と、事実を渡して葉を検査する補助 `run_check_with_facts`、`alteredLeaves` の行を返す補助 `altered_builtin_rows` を足した。 |
| `r20/r20.19/results.md`（新規） | このファイル。 |

触ったファイルはこの 2 ファイルだけである。署名（signatures.md 第14.4節）の `check_raw` の引数と戻り値は変えていない。公開の追加は無く、非公開の補助 `any_pred_eq` を足した。テストのための本番の差し込み口は足していない。

## 実装の概要

- **`sameObservation` の参照付きの腕（Lean の `checkRaw` の `[i]` の腕）**: 参照が空なら `schema::candidates` の 16 候補と構造で比べる。参照が一つなら、`fact(i)` で先行する事実を写し、引数が `[t, u]` の二項で `term_eq t u`、事実と葉の述語が `pred_eq`、事実が `And`・`Or`・`Not` のいずれでもないことを順に確かめる。`fact(i)` が `None`（範囲外）なら空の述語にせず偽を返す。参照が二つ以上なら偽を返す。
- **`fieldAtom` の腕**: `field::field_candidates(sort, constructors, arguments)` の候補との構造の一致で照合する。
- **`measured` の腕**: 引数が `[a, b]` のときだけ `field::measured_candidates(a, b)` の候補と照合する。他の引数の形では候補を作らず偽になる（Lean の `measured, [a,b] => measuredCandidates a b`）。
- **一般の腕**: 上の 3 つの腕を除く補題は、参照を空に限り、`schema::candidates` の候補と構造で比べる（B08〜B12 の候補はここを通る）。
- **計上**: 参照された事実の写しは `fact` の入口が `clone_pred` で数える。`check_raw` 自身は `term_eq`・`pred_eq`・`field::*`・`schema::candidates` の数える関数だけを使う。テストの事実の入口 `run_check_with_facts` も `clone_pred` で写す。

## 完了条件の結果

各完全名の実行では `running 1 test` と `test <名前> ... ok` も出力された。次の表は `test result` の行を写したものである。

| # | 完了条件の完全名 | 実行したコマンド | 出力の行 | 終了 |
|---|---|---|---|---:|
| 1 | `proof::builtin::tests::check_raw_matches_lean_registry` | `cargo test -p benitoite --lib -- --exact proof::builtin::tests::check_raw_matches_lean_registry` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1632 filtered out; finished in 0.00s` | 0 |

### 完了条件の表の行の一覧

- **`builtin100`（Lean の `ProofReplayExamples.lean` の 1 行）**: `registry.flatten` の 100 葉を、事実を空にして `check_raw` に通す。`registry` の 12 行は Lean の `samples` の順で、行の長さは `[1,1,7,2,22,1,1,16,30,1,6,12]`、合計 100。内訳は、`closed`（元の葉 1、`truth`）と `lengthNonnegative`（元の葉 1、`0 ≤ listLength([])`）の 2 枚を samples の葉のまま読み、残る 10 補題は `schema::candidates` の全候補を参照なしの葉にして読む。行ごとに候補の数が Lean の `registry` の長さと等しいことも確かめる。
- **`alteredBuiltin`（同 1 行）**: `alteredLeaves` の 6 行を、行ごとの事実 Φ とともに `check_raw` に通し、全行が偽になることを確かめる。1 行目 charactersSubset の端点の逆、2 行目 constructorApart の同名、3・4 行目 scalarOrder の誤り、5 行目 sameObservation の参照二つ、6 行目 sameObservation の参照先が連言。
- **`sameObservation` の参照付きの腕（追加の 8 行）**: 先行する原子を写す（真）、参照の範囲外は空の述語にしない（偽）、引数の二項が構造で等しくない（偽）、参照先が葉の述語と等しくない（偽）、引数が二項でない（偽）、参照先が選言（偽）、参照先が否定（偽）、参照先が順序の原子（真）。
- **`fieldAtom`（追加）**: data の欄の関係で構成子 `["A", "B"]`、引数 `[a, b, "B"]` の `fieldCandidates` の 2 候補を参照なしの葉にして受理することを確かめる。
- **`measured`（追加）**: 閉じた同じ整数 `3, 3` の 7 候補を受理し、同じ述語で引数が開いた項 `[var 0, var 0]` の葉は受理しないことを確かめる。

## test-audit（作成時の関門の四つの問い）

問いは SKILL.md の文のまま写す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

### `check_raw_matches_lean_registry`

1. Lean の `PreparedLeaf.checkRaw` と同じ受理・拒否を、raw の葉の入口で守る。すなわち、`registry.flatten` の 100 葉の受理、`alteredLeaves` の 6 葉の拒否、`sameObservation` の参照付きの腕（一つの参照・原子の事実・引数の二項の等号・述語の等号・範囲外を空の述語にしないこと）、`fieldAtom` と `measured` の候補の照合である。
2. `sameObservation` の参照付きの腕を落とす、範囲外の参照を空の述語として受理する、`term_eq` か `pred_eq` の比較を飛ばす、`And`・`Or`・`Not` の事実を受理する、`fieldAtom`・`measured` を `schema::candidates` の空の列のまま照合する、`measured` で開いた項を受理する、といった退行で失敗する。参照付きの腕を一時的に `Ok(false)` に戻した写しで、`sameObservation の参照付きの腕: 先行する原子を写す` の行が `left: false right: true` で失敗することを確かめ、写しを元に戻した（戻したファイルの SHA-256 は `c55c010bb5572dfe320c6a3889f9ce0d1cf252199112d696be4dbe964fe966f4` で、変更前と一致する）。
3. `candidates_b01_to_b07_match_lean_registry` と `candidates_b08_to_b12_match_lean_registry` は候補の生成と参照の空の形だけを確かめ、`closed_and_length_leaves_ignore_unused_arguments_like_lean` は閉じた葉と長さの葉だけを確かめる。`altered_leaves_are_rejected` は拒否の 6 行だけで、参照付きの受理の形を持たない。`field_atom_float_and_data_are_accepted` と `measured_requires_same_closed_observation` は `field::*` を直接呼び、`check_raw` の振り分けを通さない。持ち主の境界は `proof::builtin::check_raw` である。
4. 要しない。事実の入口は署名に元からある `FactReader` の引数であり、テストの補助 `run_check_with_facts` は本番の型をそのまま使う。公開の範囲、フラグ、本番のラッパーは足していない。

### 既存テストの変更

`altered_leaves_are_rejected`（R20.16 の完了条件）は、6 行目が事実 Φ[0] を読むようになったため、行ごとの事実を `altered_builtin_rows` から渡す形にした。行の内容と期待（6 行すべて偽）は変えていない。行の準備は `altered_builtin_rows` にまとめ、`check_raw_matches_lean_registry` と共有する。

## 局所の検査

| 検査 | 実行したコマンド | 出力・終了 |
|---|---|---|
| 途中の検査 | `cargo test -p benitoite --lib proof::builtin` | `running 11 tests`、`test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 1622 filtered out; finished in 0.04s`、終了 0 |
| ビルド | `cargo build -p benitoite --all-targets` | `Finished dev profile [unoptimized + debuginfo] target(s) in 17.37s`、終了 0 |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | 一度、内側の `match` の `_` の腕が `wildcard_enum_match_arm` に当たった。全構成子を並べた後の実行は `Finished dev profile [unoptimized + debuginfo] target(s) in 14.66s`、終了 0 |
| 整形 | `cargo fmt --all -- --check` | `cargo fmt --all` の後の実行は出力なし、終了 0 |

20 分を超えたコマンドは無い。この単位の完了条件に「長いテスト」の指定は無い。`scripts/check.sh --level work` は取りまとめが行うので、この単位では実行していない。群 C の完了条件（detail.md 第4.2節）も群の取りまとめの担当であり、この単位では実行していない。

## 共通の指示の 9 の grep

`git diff 462f804759308fe39c8fe523b872eeae0fd512ff -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'` の出力は 17 行である。全行を写す。

```text
+        result.unwrap()
+            let registry = run_candidates(&lemma, &arguments).unwrap();
+                let accepted = leaf(candidate, lemma.clone(), arguments.clone(), Vec::new());
+                vec![fact_atom.clone()],
+                    fact_atom.clone(),
+                    fact_atom.clone(),
+                vec![fact_atom.clone()],
+                    fact_atom.clone(),
+                    fact_atom.clone(),
+                vec![fact_atom.clone()],
+                    fact_atom.clone(),
+        let field_rows = run_field_candidates(&sort, &constructors, &arguments).unwrap();
+                    sort: sort.clone(),
+                    constructors: constructors.clone(),
+                arguments.clone(),
+        let measured_rows = run_measured_candidates(&int(3), &int(3)).unwrap();
+                candidate.clone(),
```

17 行はすべて `crates/benitoite/src/proof/builtin/mod.rs` の `#[cfg(test)] mod tests` の中である。テストのモジュールの外の行は無い。

## 計画からのずれと申し送り

- **完了条件のテストの範囲**: 完了条件が名指ししたのは `builtin100` と `alteredBuiltin` の全行である。`check_raw` の残りを埋めるという単位の目的に合わせ、同じテストに `sameObservation` の参照付きの 8 行、`fieldAtom` の 2 候補、`measured` の 7 候補（閉じた受理と開いた拒否）を足した。名前と完了条件の行は変えていない。
- **`schema::candidates` との関係**: `schema::candidates` は Lean の `candidates` の `fieldAtom`・`measured` の腕を持たず、`FieldAtom`・`Measured` に空の列を返す（.16 の設計）。この単位の触るファイルは `builtin/mod.rs` だけなので、`check_raw` が `FieldAtom`・`Measured` のときだけ `field::field_candidates`・`field::measured_candidates` へ振り分ける形にした。Lean の `BuiltinSchema.candidates` の一つの入口に揃えるかは、後の単位（群 H の計上の照合表など）で決める。
- **事実の入口の約束**: `check_raw` が `fact(i)` を呼ぶのは `sameObservation` で参照が一つのときだけである。呼び出し側（群 D の検査器）は、範囲外の番号に `Ok(None)` を返すこと。`None` を空の述語として扱うと Lean と食い違う。
- **既存テストの変更**: `altered_leaves_are_rejected` の 6 行目は、これまで事実を読まない前提で `run_check`（読んだら panic）を使っていた。参照付きの腕を実装したので、行ごとの事実を渡す `run_check_with_facts` に変えた。期待は変えていない。
- **署名・計上**: signatures.md 第14.4節の `check_raw` の引数・戻り値は変えていない。参照された事実の写しは `clone_pred` で数え、比較は `term_eq`・`pred_eq` で数える。計上器を受け取らない関数の中で可変長の仕事をしていない。
- **文書との食い違い**: units.md の当該の節、signatures.md 第14.4節、Lean の `BuiltinLogic.lean` の `PreparedLeaf.checkRaw`・`BuiltinSchema.lean` の `candidates` は、この実装の範囲で一致している。写しと文書の食い違いは見つからなかった。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 421 秒。
- 点検: `check_raw` は Lean の `PreparedLeaf.checkRaw` と同じ腕になった。参照付きの `sameObservation` は、範囲外の参照で偽、引数が二つで `term_eq`、事実と葉の `pred_eq`、事実が `And`・`Or`・`Not` でないこと。`fieldAtom`・`measured` を含む一般の腕は参照が空のときだけ候補と照合する。
- 完了条件を取りまとめが実行し直し、`test result: ok. 1 passed`。`proof::` は `60 passed; 0 failed; 5 ignored`。
- work: `scripts/check.sh --level work --base 462f804759308fe39c8fe523b872eeae0fd512ff --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 104.43 秒。lib は `1604 passed; 0 failed; 29 ignored`。
