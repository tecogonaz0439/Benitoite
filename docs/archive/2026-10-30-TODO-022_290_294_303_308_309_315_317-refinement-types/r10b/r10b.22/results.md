# R10b.22 ラムダの中の開いた範囲の組み込みを推論した効果で検査する — 結果

## 1. 基準と変えたファイル

- 基準のコミット（B_WORK）: `89d51b0357e9087e66e12efe85a272f2ed6e618f`
  （`m014/r10b.22` の出発点。R10b.21 の取り込み後）。
- 変えたファイル（`git diff 89d51b0357e9087e66e12efe85a272f2ed6e618f --numstat -- crates/benitoite/src`）:

| ファイル | 増減 | 変更 |
|---|---:|---|
| `src/typeck/generate.rs` | +8 −2 | `lambda_result` で、`uses` を書いたラムダだけ開いた範囲の被覆をその場で比べ、`uses` を書かないラムダの保留を解く段の後まで残す（`declared`）。 |
| `src/typeck/context.rs` | +24 −0 | `Body::solve` の解いた後に `check_pending_lambda_opens` を呼ぶ。ラムダの潜在エフェクトを `finalize_effect` し、効果の行の変数が残らず、開いた範囲の各原子を覆うときだけ受理する。 |
| `src/typeck/tests/refinement.rs` | +160 −0 | 完了条件の 3 試験（受理の 3 行と効果の無い関数型への拒否の 1 行、範囲が漏れる拒否の 2 行、解けない効果の拒否と対照）。 |

`src/typeck/solve.rs` は変えていない。`lambda_effects` に記録済みの潜在エフェクトを、解いた後の
`solver.finalize_effect` で読むだけで足りた（第 9 節）。
署名（`signatures.md`）・公開の API・標準の組み込みの表は変えていない。新しいファイルは
本ファイルだけである。

## 2. 実装の概要

1. **生成の段（`generate.rs` の `lambda_result`）**: 開いた範囲の組み込みの呼び出しは、
   `scoped_calls::signature_at_call` が最も内側のラムダのノードと一緒に
   `Body::pending_lambda_opens` へ積む。`uses` を書いたラムダは、宣言の効果が決まった
   `lambda_result` で従来どおりその場で比べる。`uses` を書かないラムダの潜在エフェクトは
   本体から推論して解いた後に決まるので、保留を残して解く段へ送る
   （設計書 01-12「リスト、ラムダ、条件分岐、match」のラムダの潜在エフェクト。
   Lean の `E_Lam` は本体を潜在エフェクトで型付け、注釈の無い潜在エフェクトは推論で埋まる）。
   入れ子のラムダでは、保留は呼び出しの時点の最も内側のラムダに属するので、内側の
   ラムダの結果が外側の保留を処理しない（従来の `pending.lambda != e.id` の選別を保つ）。
2. **解く段の後（`context.rs` の `Body::solve`）**: `solver.solve` の直後に
   `check_pending_lambda_opens` を呼ぶ。各保留について `lambda_effects` の潜在エフェクトを
   `finalize_effect` し、(a) 効果の行の変数（`EffectSet.vars`）が残らず、(b)
   `scoped_calls::open_effects_covered` が呼び出し先の効果の各原子を覆う、の両方を満たす
   ときだけ受理する。満たさなければ既存の `text::scope_admission_diagnostic` で E0519 を
   出す。新しい診断の符号・文言は足していない。
3. **宣言を書いたラムダは変えない**: `uses` があるラムダは従来の位置（`lambda_result`）で
   同じ比較を続ける。既存の `lambda_open_effects_use_the_innermost_declared_effect` と
   `open_range_lambda_effect_reaches_function_type` の期待は変わらない。
4. **足していないもの**: 型・関係・閉じた型・義務・信頼条件・証明書の葉を足していない。
   値の項、`call_contexts`、義務の文脈、脱糖、IR、交換の書き出しも変えていない。
   Lean の内部生成用の葉 `valueBindingRefl`・`valueSlotTransfer` も足していない。
5. **解けない行の変数の扱い**: `EffectSet.vars` は抽象の効果パラメータ（`[effect E]`）を
   指す行の変数である。この単位は「解けない変数が残るなら今と同じ E0519」に従い、これを
   覆われたとみなさない（第 9 節の 2 に Lean との差として記す）。

## 3. 完了条件の確かめ

すべて `<repo>` の根で、最終のソースに対して実行した。`cargo test -p benitoite --lib --
--exact <名前>` の出力の行を写す。

| # | 試験（完全名） | 出力の行 |
|---:|---|---|
| 1 | `typeck::tests::refinement::unannotated_lambda_open_range_uses_inferred_effect` | `test typeck::tests::refinement::unannotated_lambda_open_range_uses_inferred_effect ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1915 filtered out; finished in 0.34s` |
| 2 | `typeck::tests::refinement::unannotated_lambda_open_range_escaping_is_rejected` | `test typeck::tests::refinement::unannotated_lambda_open_range_escaping_is_rejected ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1915 filtered out; finished in 0.17s` |
| 3 | `typeck::tests::refinement::unresolved_lambda_effect_is_rejected` | `test typeck::tests::refinement::unresolved_lambda_effect_is_rejected ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1915 filtered out; finished in 0.17s` |
| 4 | `typeck::tests::refinement::open_range_lambda_effect_reaches_function_type`（既存） | `test typeck::tests::refinement::open_range_lambda_effect_reaches_function_type ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1915 filtered out; finished in 0.17s` |

### 3.1 表の形の試験の行（受理・拒否、Lean の定義名）

| 試験 | Lean の定義・規則 | 受理の行 | 拒否の行 |
|---|---|---|---|
| 1 | `S/Rules.lean` の `E_Lam`（本体を潜在エフェクトの下で型付け、注釈の無い潜在エフェクトは推論で埋める）、`E_Call` の `ValsTel`、`Atom.Covers` | (a) 結果位置の注釈 `function() -> Unit uses File.Read[R]` へ返す注釈の無いラムダ（`File.Read[R]` を推論）、(b) 同じラムダを `consume` の引数の `function() -> Unit uses File.Read[R]` へ渡す、(c) 呼ばないラムダを注釈の無い束縛へ捨てる（潜在エフェクトは値の型に残り、ラムダ式の効果は空） | (d) 同じラムダを効果の無い関数型 `function() -> Unit` の引数へ渡す（`Atom.Covers` は空の効果が `File.Read[R]` を覆わない。E0401） |
| 2 | `E_Lam` と `Atom.Covers`（Top は節の剛な範囲の変数を覆わない、固定の範囲どうしは覆わない） | 無し（この試験は拒否だけを持つ） | (a) 節が束縛した剛な範囲の変数を読む注釈の無いラムダを、`File.Read`（Top）を宣言した関数型の引数へ渡す、(b) `File.Read[R]` を読む注釈の無いラムダを、`File.Read["/tmp/**"]` を宣言した関数型の引数へ渡す（両方 E0519） |
| 3 | `E_Lam`（潜在エフェクトの集合を閉じて確かめられない形は受理しない） | 対照: 抽象の効果変数を担う呼び出し `k()` を除いた同じ形（潜在エフェクトは `File.Read[R]` だけ） | 抽象の効果変数 `E` を担う呼び出し `k()` を含む形（潜在エフェクトに `EffVar` が残る。E0519） |

## 4. test-audit の作成時の関門

1. **守る観察可能な振る舞い・不変条件・独立した契約**: (a) `uses` を書かないラムダの
   中の開いた範囲の組み込みは、解いた後のそのラムダの潜在エフェクトが覆うときだけ
   受理する（Lean の `E_Lam`。J-R10b-4 の案 A）、(b) 潜在エフェクトの行の変数が残る
   なら受理しない（解けない効果を覆われたとみなさない）、(c) 開いた範囲がラムダの
   契約の外へ漏れる形は受理しない、(d) `uses` を書いたラムダの既存の検査と診断を
   変えない。
2. **どんな現実的な退行があれば失敗するか**: (a) 保留の比較を丸ごと外す（試験 1 が
   通っても、試験 3 の拒否が受理へ移る）、(b) 行の変数が残っても覆われたとみなす
   （試験 3 の拒否が受理へ移る）、(c) 開いた範囲を期待の関数型の効果へ一律に
   見做す（試験 2 の拒否が受理へ移る）、(d) 保留を解く段の後に処理しない（試験 1 の
   受理が E0519 のままになる。基準の版で実際に E0519 になることは第 7.1 節で確かめた）。
3. **既存のテストがその失敗を捕まえない理由**: 既存の
   `lambda_open_effects_use_the_innermost_declared_effect` は `uses` を書いたラムダだけを
   見ており、`open_range_lambda_effect_reaches_function_type` は効果の無い関数型への
   流れを E0401 で見るだけで、注釈の無いラムダの保留が「解いた後の効果で覆われる」
   受理を確かめていない。基準の版では、注釈の無いラムダの保留は常に E0519 になって
   いたため、受理の退行を捕まえる試験が無かった。
4. **本番のコードが必要としない差し込み口**: 要さない。`check_pending_lambda_opens` は
   `Body` の非公開の関数で、既存の `pending_lambda_opens`・`lambda_effects`・
   `solver.finalize_effect`・`open_effects_covered` を読むだけである。公開の範囲・
   フラグ・テスト専用の経路・大域の状態を足していない。

## 5. 途中の検査と局所の検査

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib typeck::tests::refinement`（単位の途中の検査） | `test result: ok. 108 passed; 0 failed; 0 ignored; 0 measured; 1808 filtered out; finished in 5.13s` |
| `cargo test -p benitoite --test scoped_calls`（単位の途中の検査） | `test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.99s` |
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 19.16s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 10.09s`（警告 0） |
| `cargo fmt --all -- --check` | 差分なし（終了 0） |
| `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 68.38s` |
| `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.85s` |
| `cargo test -p benitoite --test desugar_export` | `test result: ok. 55 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.42s` |
| `cargo test -p benitoite --test coverage_export` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.18s` |
| `cargo test -p benitoite --lib`（参考。コメントを直す前の版で一度） | `test result: ok. 1884 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 91.71s` |

`golden`・`vm_handlers`・`desugar_export`・`coverage_export` は最終のソースで実行し、期待は書き換えていない。
診断が変わった形は無く、`desugar_export` と `coverage_export` が読む本番の書き出しの
経路へ、この単位の新しい型（R・閉じた結果型の値の項）を出していない。

## 6. 共通の指示の 9 の grep

`git diff 89d51b0357e9087e66e12efe85a272f2ed6e618f -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'`
の各行: 無し（0 行）。

## 7. 取り込み前の版との比較

基準の実行ファイルは、B_WORK のソース（変えた二つのファイルだけを `git show HEAD:` で
戻したもの）を debug ビルドして `/tmp` に控えた。この単位の実行ファイルは最終のソースの
debug ビルドである。比較は同じ入力・同じ機械で `check` を実行し、終了状態と
`error[E....]` の最初の符号を比べた。

### 7.1 受理・拒否が移る形

| 形 | 取り込み前 | この単位 | Lean の読み |
|---|---|---|---|
| 注釈の無いラムダを `consume` の `function() -> Unit uses File.Read[R]` へ渡す（第 3 節の試験 1 (b)） | exit=2、E0519 | exit=0 | 受理（`E_Lam` の潜在エフェクトが `File.Read[R]`） |
| 注釈の無いラムダを結果の関数型 `uses File.Read[R]` へ返す（試験 1 (a)） | exit=2、E0519 | exit=0 | 受理（同上） |
| 呼ばない注釈の無いラムダを束縛へ捨てる（試験 1 (c)） | exit=2、E0519 | exit=0 | 受理（ラムダ式の効果は空、潜在エフェクトは値の型） |
| 抽象の効果変数を担う呼び出しを除いた対照（試験 3 の受理） | exit=2、E0519 | exit=0 | 受理（同上） |
| 節の中の注釈の無いラムダが節の剛な範囲を読み、節の中で呼ぶ形 | exit=2、E0519 | exit=0 | 受理（潜在エフェクト `File.Read[R_clause]` が呼び出し先を覆い、節の外では Top に広がる） |
| 効果の無い関数型へ渡す形（既存の `open_range_lambda_effect_reaches_function_type`） | exit=2、E0401 と E0519 | exit=2、E0401 | 拒否（E_Lam の潜在エフェクトが期待の効果を覆わない。E0519 は保留の重複だった） |
| 外側の関数が効果を宣言しない形 | exit=2、E0519 と E0501 | exit=2、E0501 | 拒否（本体の効果の被覆） |
| 節の剛な範囲を Top の契約へ渡す形（試験 2 (a)） | exit=2、E0519 が 2 件 | exit=2、E0519 が 1 件 | 拒否（`Atom.Covers` は Top が範囲変数を覆わない） |
| `File.Read[R]` を `File.Read["/tmp/**"]` の契約へ渡す形（試験 2 (b)） | exit=2、E0519 が 2 件 | exit=2、E0519 が 1 件 | 拒否（固定の範囲どうしで覆わない） |
| 抽象の効果変数を担う呼び出しを含む形（試験 3 の拒否） | exit=2、E0519 | exit=2、E0519 | 拒否（行の変数が残る。第 9 節の 2） |

誤った受理は見つかっていない。表のとおり、拒否の形はこの単位の後も拒否である
（E0519 の件数が減るのは、保留の重複した報告が消えるためである）。

`crates/benitoite/testdata/` の 958 件の `.bnt` と、`r10b/sweep/cases/` の 83 件の `.bnt` を
両版の実行ファイルで `check` し、終了状態と `error[E....]` の最初の 3 符号（台本は 2 符号）を
比べた。**外れは 0 件**（`testdata` 958 件・`sweep` 83 件とも、両版で同じ）。したがって
`r10b/sweep/expected.tsv` の「今の期待」を直す必要は無い。

### 7.2 申し送り (a): 前提の増加（時間とメモリ）

同じ機械・同じ構成（default の debug ビルド、`benitoite check`）で、`/usr/bin/time -l` の
`real` と `maximum resident set size` を 3 回ずつ測った。入力は、`main` だけのファイル、
20 引数の呼び出し（`need(a0: 1, …, a19: 1)`。各引数が `Integer{v | 0 < v}` の篩を持ち、
20 個の義務になる）、50 段の入れ子の呼び出し（`f(x: f(x: … f(x: 1) …))`。各 `f` の引数と
結果が `Integer{v | 0 < v}`）である。両版とも 3 つの入力を受理する（exit=0）。

| 形 | 取り込み前 | この単位 | 差 |
|---|---|---|---|
| `main` だけ | 0.08 s / 33.2–33.3 MiB | 0.10 s / 32.6–33.0 MiB | 時間の差は起動の揺れの範囲、メモリ ±0.7 MiB |
| 20 引数の呼び出し | 0.07 s / 34.0–34.4 MiB | 0.07 s / 33.8–34.2 MiB | 時間 ±0.01 s、メモリ ±0.6 MiB |
| 50 段の入れ子の呼び出し | 0.07 s / 34.7–34.9 MiB | 0.07 s / 34.4–34.5 MiB | 時間 ±0.01 s、メモリ ±0.5 MiB |

時間はプロセスの起動と標準ライブラリの型検査（約 70〜100 ms）が大半で、20 引数と 50 段の
差は 0〜3 ms、版の差はその範囲内である。この単位は引数の数・入れ子の深さに比例する作業を
足しておらず、`call_contexts` と義務の文脈の作り方も変えていない。保留の列は、ラムダの
中の開いた範囲の呼び出しの数に線形で、解く段の後に一度だけ空にする。20 引数・50 段の入力は
両版とも E0475 を出さない。

### 7.3 申し送り (b): 誤りの回復の途中

この単位は型・関係・閉じた型・義務を新しく作らない。変えたのは、生成の時点で行っていた
保留の比較を解く段の後へ移したことと、`uses` を書かないラムダの保留をそこまで残したことだけ
である。型が未確定の流れ・形の合わない流れでも、生成の段の型と制約は基準の版と同じで、
比較の位置だけが後になる。`testdata` の 958 件で終了状態と最初の 3 符号が両版で一致し
（外れ 0）、基準の版に無い E0401 は 1 件も出ていない。誤りの回復を含む lib の全件も
第 5 節のとおり通る。E0519 の件数が減る形（第 7.1 節の該当 4 行）は、いずれも別の誤りで拒否される
か、受理へ移すのが Lean の規則に合う形である。

### 7.4 申し送り (c): 診断の表示

新しい検査は既存の `text::scope_admission_diagnostic` を使う。表示は、呼び出した組み込みの
名前と、そのソースの位置だけで、利用者が書いた `uses` の範囲の名前を出す。例（試験 3 の
拒否の形）:

```text
error[E0519]: effect `readTextIn` is not covered by one surrounding atom (notCovered)
  --> <tmp>/case.bnt:5:15
  |
5 |     bind _ <- File.readTextIn(path: p)
  |               ^^^^^^^^^^^^^^^ `readTextIn` is not covered by `the annotated scope contract (requiredUpperBound)`
```

内部の関係の型（R）・`ArgSlot` の番号・閉じた結果型を出す新しい経路は無い。範囲の変数の
表示 `File.Read[rvar 0]` は、既存の効果の被覆の診断が使う表示であり、この単位が新しく
作ったものではない（`types` の表示の改善は触るファイルの外なので申し送る）。

## 8. 逆変・不変の位置の探り

群 C のレビューの申し送りに従い、ラムダの引数（逆変）と効果の範囲の不変の位置を含む
形を、両版の実行ファイルで試した。結果は両版で同じである。

| 形 | 結果（両版） | 読み |
|---|---|---|
| 引数 `Integer{v \| 0 < v}` のラムダを `function(x: Integer) -> Unit` の位置へ（v1） | 拒否 E0474 | 逆変。Lean の `TelLe.param` は期待の引数の型がラムダの引数の型を覆うことを求める。`Integer` は `Integer{v \| 0 < v}` を覆わない |
| 引数 `Integer` のラムダを `function(x: Integer{v \| 0 < v}) -> Unit` の位置へ（v2） | 受理 | 同上。`Integer{v \| 0 < v}` は `Integer` を覆う |
| `uses File.Read["/b/**"]` のラムダを `uses File.Read["/a/**"]` の関数型へ（v3） | 拒否 E0519 | 効果の範囲の不変の位置。どちらの向きも覆わない |
| `uses File.Read[R]` のラムダを `uses File.Read`（Top）の関数型へ（v4） | 拒否 E0519 | `Atom.Covers` は Top が範囲の変数を覆わない（J-R10b-5 と同じ） |
| `uses File.Read["/a/**"]` のラムダを `uses File.Read`（Top）の関数型へ（v5） | 受理 | 狭い効果を広い期待へ渡す向き。`Atom.Covers` は Top が固定の範囲を覆う |
| `uses File.Read`（Top）のラムダを `uses File.Read["/a/**"]` の関数型へ（v6） | 拒否 E0519 | 広い効果を狭い期待へ渡す向き。覆わない |
| 入れ子の関数型の効果（引数の位置）を `File.Read` から `File.Read["/a/**"]` へ（v7） | 拒否 E0401 | 逆変の位置の入れ子の効果も覆わない |

## 9. 計画からのずれと申し送り

1. **`src/typeck/solve.rs` を変えていない**: 触るファイルには挙げられていたが、
   `lambda_effects` の潜在エフェクトを `Solver::finalize_effect` で読み、既存の
   `open_effects_covered` で比べるだけで足りた。解く段の中に新しい制約・関係・
   診断の腕を足していない。
2. **抽象の効果パラメータを含む潜在エフェクトの拒否（Lean より狭い可能性）**: 外側の
   宣言が `[effect E]` を持ち、`uses` を書かないラムダの本体が `E` を担う呼び出しを
   含む形（試験 3 の拒否）は、開いた範囲の原子 `File.Read[R]` 自体はラムダの潜在
   エフェクトに含まれるが、行の変数 `EffVar(E)` が残るため E0519 で断る。単位の
   「解けない変数が残るなら今と同じ E0519」に従った結果である。Lean の `E_Lam` は
   潜在エフェクトを `E ∪ File.Read[R]` として型付けられるので、Lean は受理しうる。
   処理系が Lean より狭い点として `.39` の一覧へ送る。解除条件は、宣言の効果パラメータ
   を行の変数ではなく宣言の名前として解決し、閉じた集合として比べられるようにすること。
3. **「範囲が外へ漏れる形」の拒否の担い手**: 試験 2 の 2 行は、注釈の無いラムダの
   潜在エフェクトが期待の関数型の効果に固定される形で、E0519 を出しているのは既存の
   効果の被覆（`solve_effects` の比較）である。注釈の無いラムダの潜在エフェクトの
   変数は、本体の呼び出しの原子を自身の状態へ積むので、解けた効果については
   `open_effects_covered` が偽になる形は今のところ見つかっていない。この単位の
   新しい検査が実際に拒否するのは、行の変数が残る形（試験 3）である。試験 2 の行は、
   この単位が漏れる形の受理へ広がらないことを守る。取りまとめの探りで別の担い手の
   形が見つかったら、この記録を直してほしい。
4. **節の中のラムダの受理**: 節が束縛した剛な範囲の変数を読む注釈の無いラムダを
   節の中で呼ぶ形は、この単位で受理へ移る（第 7.1 節）。Lean の `E_Lam` の潜在
   エフェクト `File.Read[R_clause]` が呼び出し先を覆い、節の外へは Top に広がるので、
   受理が Lean の範囲に収まる。既存の `clause_range_effect_is_widened_to_top_outside_the_clause`
   は変わらず通る。
5. **基準の実行ファイルの作り方**: `git archive` は使わず、B_WORK の二つのファイルを
   `git show HEAD:` で作業ディレクトリへ戻して debug ビルドし、`/tmp` に控えてから
   最終のソースへ戻して再ビルドした（git の参照・作業ツリーの履歴は変えていない）。
   取りまとめが `git archive 89d51b0357…` で作る基準とは、同じソースである。
6. **完了条件の試験の受理の行**: 3 つの受理の行（返す・引数へ渡す・捨てる）は、
   基準の版でいずれも E0519 になることを確かめてから加えた。拒否の試験 3 は、
   `exposed.vars.is_empty()` の条件を外すと受理へ移る（弱め方を捕まえる）ことも
   確かめた。試験 2 の行は基準の版でも拒否であり、受理へ広がらないことの退行を守る。

## 取りまとめの確かめ（2026-11-15）

- 第9節のずれを読み、どれも受け入れる。
  - `solve.rs` を変えずに済ませたのは、触るファイルを狭めた側の選択である。
  - 宣言の効果パラメータを含む潜在効果を E0519 で断るのは、Lean より狭い側である。取りまとめの申し送りに書いて、.39 の一覧へ回した。
- 受理を広げる変更である。担当は第8節で、逆変（ラムダの引数）と不変（効果の範囲）の位置を含む探りを 7 形、取り込み前と後の版で試した。逆向きの形はどれも断ることを確かめている。取りまとめはその表を読み、群 C のレビューで決めた位置ごとの規則と合うことを確かめた。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work
  - コマンド: `scripts/check.sh --level work --base 89d51b0357e9087e66e12efe85a272f2ed6e618f --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と、Rust の単位の 10 の `--test`
  - 結果: 終了 0、約 6 分、lib 1,884 件（ignored 32）
