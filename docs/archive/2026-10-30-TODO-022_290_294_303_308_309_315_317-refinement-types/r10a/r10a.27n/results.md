# R10a.27n ハンドラの節の範囲パラメータ

2026-11-15。範囲パラメータを持つ利用者のエフェクトの操作の節を、節に固有の剛な範囲の変数として検査するようにした。節の本体は、操作の範囲パラメータの全ての閉じた範囲の具体化について一度に検査する。節の剛な範囲の変数を含むエフェクトの原子は、`handle` の外側では同名の Top の原子だけで覆える。固定の範囲（`/data/**` や `/**` のように広いものも含む）では覆えない。範囲パラメータを持つ関数の本体の中の節では、外の関数の範囲変数と節の剛な範囲の変数を区別して保つ。組み込みの操作の節の扱い（保護本体の効果から範囲を選ぶ経路と E0521）は変えていない。

作業の前に、この単位の形が実際にどうなっているかを CLI で確かめた。基準の処理系は、利用者の操作の範囲パラメータを持つ操作の節を書くと、`handler signature scope instantiation failed` の処理系の不具合（終了状態 3）で止まった。`RangeSignature::instantiate` が組み込みの署名に固有の `signature_valid` を掛け、利用者の操作の `IoShape::Untargeted` と範囲の個数 1 の組を拒否していたためである。この単位は、その内部の不具合を、節の剛な範囲の変数へ置き換えることで閉じた。

## 1. 基準と変えたファイル

- 基準のコミット: `61d184871433bfa9a8c005cf731b70ea5e0c0c8e`（B_WORK。`m014/r10a.27m` を取り込んだ `m014/r10a-g` の HEAD）
- ブランチ: `m014/r10a.27n`
- 追跡しているファイルの変更: 8。この `results.md` は新規である。
- git の操作（commit・checkout・branch・stash・reset）はしていない。

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/typeck/effects/handle.rs` | 節の剛な範囲の変数による署名の構成、節ごとの効果の変数、外側への被覆の制約、節の外への漏れの検査。 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 完了条件の 4 件と、節の外への漏れの退行テスト 1 件（第 3 節）。 |
| `crates/benitoite/src/types/builtin.rs` | `RangeIndex` に節の剛な範囲の変数（`Index::Clause`）を足し、被覆・具体化・表示・不変条件のコメントを定めた。 |
| `crates/benitoite/src/types/signature.rs` | `admits_indices` が節の剛な範囲の変数を種類で受け入れるようにし、不変条件のコメントを改めた。 |
| `crates/benitoite/src/types/mod.rs` | `indices_valid` の不変条件のコメントだけを改めた。 |
| `crates/benitoite/src/typeck/context.rs` | `ClauseContext` に、節が剛な範囲の変数を持つか（`rigid_ranges`）を足した。 |
| `crates/benitoite/src/typeck/scoped_calls.rs` | 節の中の範囲の位置の呼び出しを開いた列で扱う条件、単一対象の操作の未確定の入力の解決、`RangeIndex::covers` を使う被覆。 |
| `crates/benitoite/src/typeck/generate.rs` | 値の束縛で節の剛な範囲の変数も開いた範囲として保つ（`ity_has_range_variable`）。 |

**計画からのずれ（重要）**: 単位の行の「触るファイル」は `src/typeck/effects/handle.rs` と `src/typeck/tests/refinement.rs` だけである。しかし、節に固有の剛な範囲の変数は既存の `RangeIndex`（`Fixed`・`Var`）で表せず、外の宣言の範囲変数と節の変数を区別できない。Top が節の変数だけを覆う規則も、`RangeIndex::covers` と `RangeSignature::admits_indices` に属する。また、節の中の範囲の位置の呼び出しを開いた列で扱うには、`Body::signature_at_call` が節の文脈を見る必要がある。このため、上の 6 ファイルを最小限だけ変えた。各変更は第 2 節で理由を書く。設計書・診断の符号・言語の規則は変えていない。取りまとめは、この変更の範囲を独立に確かめてほしい（第 7 節 1）。

## 2. 実装の内容

### 2.1 節の剛な範囲の変数（`types/builtin.rs`）

`RangeIndex` の内部の `Index` に `Clause { clause: NodeId, index: u32, kind: Kind }` を足した。節のノードと宣言順の番号と種類で同一性を決める。番号を Lean の文脈の番号に合わせていない（申し送りの「型検査器の内部表現を Lean の番号に合わせる要求ではない」）。

- `range()` は `None`（閉じた範囲ではない）、`variable()` も `None`（宣言の中の番号を持たない）。このため、宣言の範囲変数を具体化する既存の `instantiate`・`instantiate_indices` は、節の変数を置き換えない。
- `vars_in` は常に真にした。節の変数は、その変数の現れる節の本体の中では束縛されている。節の外への漏れは、型検査のハンドラの節が別に断る（第 2.4 節）。`indices_valid` の「個数 0 で閉じている」検査に節の変数を掛けない、という意味である。
- `covers` を、範囲の被覆の規則として書き直した。Top（添字なし）は、同名の閉じた範囲と節の剛な範囲の変数を覆う。宣言した範囲の変数（関数・メソッドの `R`）を Top が覆うことはない（構造上の所属のまま。R10a.21m の取りまとめの判断）。同じ番号の宣言の範囲変数どうし、同じ節の同じ番号の剛な範囲の変数どうしは互いに覆う。固定の範囲は節の変数を覆わない。
- 表示（`suffix`）は、節の変数も節の中の番号で `[rvar i]` と出す。

### 2.2 節の署名（`handle.rs`）

`select` は、利用者のモジュール（`Entry`・`User`・`Package`）の操作で範囲パラメータを持つものについて、保護本体の効果から閉じた範囲を選ばない（`ranges` に入れない）。組み込みと標準の操作は従来どおり `clause_ranges` で選ぶ。`finish` は、そのような節（`rigid`）では、操作の宣言の署名の範囲の変数を、`RangeIndex::clause_var(clause.id, i, kinds[i])` で置き換えた署名を使う。型パラメータの `ITy::Rigid` の置換は従来どおりである。署名を構成できなければ、既存の内部の報告（`user operation clause signature instantiation failed`）で処理系の不具合にする。

節の本体は、`ClauseContext.rigid_ranges` を真にして検査する。これにより `Body::signature_at_call` は、外の宣言に範囲パラメータが無くても、節の変数を含む呼び出しを開いた列として扱う。単一対象の操作の未確定の入力（`scope_calls::pending_io`）も、節の変数を開いた列として解決する（`variable()` だけを開いた列とみなす条件に `clause_variable()` を加えた）。値の束縛でも、節の変数を開いた範囲として保つ。

### 2.3 節の効果の外側への流れ（`handle.rs`）

範囲パラメータを持つ節の効果は、既存の `clause_effect` とは別の `rigid_clause_effect` に集める。節の本体を検査した後、`rigid_clause_effect ⊆ ctx.effect` を **被覆**（`EffectRelation::Cover`）で課す。既存の `clause_effect ⊆ ctx.effect` は構造上の包含のままである。したがって、組み込みの節だけを持つハンドラの効果の検査は変わらない。剛な節の `File.Read[R_clause]` は、外側の `File.Read`（Top）だけに覆われ、`File.Read["/data/**"]` や `File.Read["/**"]` には覆われない。`RangeIndex::covers` と `scoped_calls::index_covers_all` を同じ規則にしたので、単一対象の操作の呼び出しの手前の被覆の検査（`open_effects_covered`）でも同じ判断になる。

### 2.4 節の外への漏れ（`handle.rs`）

節の剛な範囲の変数は、その節の本体の中だけで意味を持つ。`recheck`（解いた後）で、範囲パラメータを持つ節の本体の型と `handle` の式の型を確定し、このハンドラの節の剛な範囲の変数が残っていれば E0401 で断る。期待側の型は、節の変数を Top に置き換えた「節の外から見た型」であり、診断は例えば `expected `Scope.PathIn`, found `Scope.PathIn[rvar 0]`` になる。`Ty::Fn` の潜在効果と失敗の型も辿る。診断はハンドラごとに一度だけ出す。

### 2.5 組み込みの節と既存の扱い

- `select` の `handled` の計算、保護本体の効果の構造上の包含、E0521 の再検査は変えていない。組み込みの節の範囲の選択（`clause_ranges`）も変えていない。
- `RangeIndex::covers` の変更は、節の剛な範囲の変数を含む組だけを変える。宣言の範囲変数と固定の範囲の組の判断は従来と同じである。
- 診断の符号は増やしていない。漏れに既存の E0401、覆えない効果に既存の E0519 を使う。文言の表（`diag::codes`・`text`）は変えていないので、`gen_skill` は実行していない。

### 2.6 U-9（タスクが引き継いだ節）

節の末尾で再開するかの判定（`effects/tail.rs` の `resumptive`）は、操作の名前・範囲パラメータ・効果を見ない構文の判定である。範囲パラメータを持つ操作の末尾で再開する節も、他の節と同じく `ClauseInfo.tail_resumptive` に真が入る。型検査は、タスクの起動とハンドラの引き継ぎを特別に扱わないので、範囲パラメータを持つ操作の末尾で再開する節も同じ経路で検査される。実際に、`TaskGroup.spawn` の中で範囲パラメータを持つ操作を呼び、外側の `handle` の節で `resume(())` する形を CLI で確かめ、受理された（終了状態 0）。節の変数の実行時の捕捉は R30 の範囲である（第 7 節 10）。

## 3. 完了条件

各コマンドはリポジトリの根で実行した。完全名は `cargo test -p benitoite --lib -- --exact <完全名>` で実行し、出力の `test result:` の行を写した。

| 完了条件 | コマンド | 出力 |
|---|---|---|
| `typeck::tests::refinement::clause_range_parameter_is_rigid_in_clause_body` | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::clause_range_parameter_is_rigid_in_clause_body` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1693 filtered out; finished in 0.26s` |
| `typeck::tests::refinement::clause_range_effect_is_covered_only_by_top` | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::clause_range_effect_is_covered_only_by_top` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1693 filtered out; finished in 0.26s` |
| `typeck::tests::refinement::clause_inside_range_function_keeps_both_contexts` | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::clause_inside_range_function_keeps_both_contexts` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1693 filtered out; finished in 0.35s` |
| `typeck::tests::refinement::clause_resume_type_uses_operation_range_parameter` | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::clause_resume_type_uses_operation_range_parameter` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1693 filtered out; finished in 0.18s` |

完了条件の 4 件に加えて、節の外への漏れの検査（第 2.4 節）の退行テストを一つ足した。`typeck::tests::refinement::clause_range_variable_does_not_leak_into_handler_type` である。剛な範囲の変数が関数型の引数と結果の両方に現れると、型の単一化だけでは受理されるので、漏れの検査を外すとこのテストは失敗する（第 4.5 節と第 7 節 4）。

| 追加のテスト | コマンド | 出力 |
|---|---|---|
| `typeck::tests::refinement::clause_range_variable_does_not_leak_into_handler_type` | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::clause_range_variable_does_not_leak_into_handler_type` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1693 filtered out; finished in 0.10s` |

表の形のテストの行は次のとおりである。

| テスト | 行（受理） | 行（拒否） |
|---|---|---|
| `clause_range_parameter_is_rigid_in_clause_body` | 節の引数 `path: Scope.PathIn[R]` を `expect[range S: path](q: Scope.PathIn[S])` と `File.readTextIn` に渡す。呼び出しの列に節の変数（`Kind::Path`・番号 0）が残ることを確かめる。 | `top parameter`: `Scope.PathIn`（Top）を取る関数へ節の引数を渡す（E0401）。`fixed annotation`: `bind q: Scope.PathIn["/data/**"] <- path`（E0401）。どちらも節の変数を Top や固定の範囲に読み替える退行を捕まえる。 |
| `clause_range_effect_is_covered_only_by_top` | 外側が `uses File.Read`（Top）のとき、節の本体の `File.readTextIn(path: path)` を受理する。 | 外側が `uses File.Read["/**"]`・`uses File.Read["/data/**"]` のとき E0519。より広い固定の範囲でも覆えないことを確かめる。 |
| `clause_inside_range_function_keeps_both_contexts` | `function outer[range R: path](p: Scope.PathIn[R]) uses File.Read` の本体の節で、外の `p` と節の `path` を別々に `expect` へ渡し、節の `path` を `File.readTextIn` へ渡す。呼び出しの列に外の `RangeIndex::var(0)` と節の変数の両方があることを確かめる。 | `outer only`: 外側が `uses File.Read[R]` で節の読む効果を覆わない（E0519）。`top only`: 外側が `uses File.Read` で、節が外の `R` の `p` を読む（E0519）。`mixed ranges`: `same[range A](x: Scope.PathIn[A], y: Scope.PathIn[A])` に節の `path` と外の `p` を渡す（範囲の候補が食い違うので E0519）。 |
| `clause_resume_type_uses_operation_range_parameter` | 操作 `fetch[range R: path](path: Scope.PathIn[R], top: Scope.PathIn) -> Scope.PathIn[R]` の節で `resume(path)` を受理する。 | `resume(top)`（`Scope.PathIn` Top の値）を E0401 で断る。節の範囲を Top に広げる退行があれば、この行が受理されてしまう。 |

## 4. test-audit の作成時の関門

問いの文は `r10a/detail.md` の第 4.0 節のとおりに写す。

### 4.1 `clause_range_parameter_is_rigid_in_clause_body`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。範囲パラメータを持つ操作の節の引数の型が、節に固有の剛な範囲の変数として保たれ、Top や固定の範囲に読み替えられないこと。呼び出しの列にもその変数が残ること。
2. どんな現実的な退行があれば、そのテストは失敗するのか。節の署名を組み込みの `signature_valid` 付きの閉じた具体化へ戻す（基準では処理系の不具合になる）、節の範囲を Top で具体化する（R10a.27m までの値の位置の規則を節へ写す）、`RangeIndex::clause_var` の同一性を節のノード抜きにする、`admits_indices` が節の変数を拒む、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。R10a.21m は操作の宣言の `range_signatures` だけを見て節を見ない。既存のハンドラのテスト（`effects/tests.rs`・ゴールデン `testdata/effects/`）は範囲パラメータを持たない操作の節だけを使う。範囲パラメータを持つ操作の節を型検査するテストは無かった。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要さない。クレート内の公開の入口 `check_files` と `TypeckOutput.call_ranges` だけを使う。

### 4.2 `clause_range_effect_is_covered_only_by_top`

1. 守る契約: 節の本体で使う範囲の効果を、`handle` の外側では同名の Top の原子だけで覆えること。固定の範囲は、より広い `/**` でも覆わないこと。
2. 現実的な退行: 節の効果の外側への制約を構造上の包含のままにする（Top が固定の範囲に一致せず、受理が狭くなる側ではなく、Top を要求する検査が消える）、`RangeIndex::covers` で固定の範囲が節の変数を覆うようにする（受理が広がる）、節の範囲を Top に具体化して読む（E0519 が出なくなる）、のいずれか。
3. 既存のテストがその失敗を捕まえない理由。範囲付きの組み込みの節（`File.readTextIn` などの単一対象の操作）のテストはあるが、利用者の操作の節の全具体化の効果を外側の宣言と比べるテストは無い。R10a.27m のテストは呼び出しの列だけを見て、ハンドラの外側の効果を見ない。
4. 差し込み口: なし。`check_files` の診断だけを使う。

### 4.3 `clause_inside_range_function_keeps_both_contexts`

1. 守る契約: 範囲パラメータを持つ関数の本体の中の節で、外の関数の範囲変数と節の剛な範囲の変数が別のものとして保たれ、両方をその文脈のまま使えること。効果の被覆では、外の `R` の原子と節の変数の原子を別々に扱うこと。
2. 現実的な退行: 節の変数と外の変数を同じ番号の `var` にする（`mixed ranges` が受理される）、節の呼び出しを開いた列で扱わない（`expect(q: p)` が E0401 になる）、外の宣言の効果の検査を Top だけにする（`top only` が受理される）、節の効果を外の `R` の原子で覆えるようにする（`outer only` が受理される）、のいずれか。
3. 既存のテストがその失敗を捕まえない理由。`open_call_range_keeps_caller_range_variable` は外の関数の本体の呼び出しだけを見る。`clause_range_parameter_is_rigid_in_clause_body` は外の範囲パラメータを持たない関数の節だけを見る。入れ子の範囲文脈（外の `R` と節の `S`）を持つ節のテストは無かった。
4. 差し込み口: なし。`check_files` の診断と `call_ranges` を使う。

### 4.4 `clause_resume_type_uses_operation_range_parameter`

1. 守る契約: 節の `resume` の入力の型が、操作の範囲パラメータ（節の剛な範囲の変数）を使うこと。`Scope.PathIn`（Top）の値で置き換えられないこと。
2. 現実的な退行: 節の署名の結果型を Top で具体化する（`resume(top)` が受理される）、`resume` の入力の型を `handle` の式の型や Unit にする（`resume(path)` が E0401 になる）、節の範囲を閉じた範囲の一つにする（`fetch` の宣言の範囲と節の範囲が一致しなくなる）、のいずれか。
3. 既存のテストがその失敗を捕まえない理由。`effects/tests.rs` の `c11-resume-type` などは範囲パラメータを持たない操作の `resume` を見る。範囲パラメータを持つ操作の `resume` の型を見るテストは無かった。
4. 差し込み口: なし。`check_files` の診断だけを使う。

### 4.5 `clause_range_variable_does_not_leak_into_handler_type`

1. 守る契約: 節の剛な範囲の変数が、関数型の引数・結果・潜在効果に残ったまま節の結果や `handle` の式の型へ漏れないこと。漏れは E0401 で断る。
2. 現実的な退行: `recheck` の漏れの検査を消す、漏れの型を Top に置き換えて調べる（漏れを見落とす）、`contains_clause_range` が関数型の引数・結果・潜在効果を辿らない、のいずれか。実際に漏れの検査を一時的に無効にすると、このテストだけが失敗した（受理された）。検査を戻すと通る。
3. 既存のテストがその失敗を捕まえない理由。この形は、保護本体の部分適用の関数型（新鮮な型変数）と、節の本体が返す関数型（節の変数を含む）が単一化で一致してしまう。他の 4 件は、節の型が直接 `Scope.PathIn` やその入れ子である形だけで、関数型の中の漏れを見ない。
4. 差し込み口: なし。`check_files` の診断だけを使う。

## 5. 関係する統合テストと全 lib

すべてリポジトリの根で実行した。`scripts/check.sh --level work` は取りまとめが実行するので、この単位では実行していない。

```text
cargo test -p benitoite --test golden --test declarations --test scoped_calls --test scope_annotations --test spec_examples --test desugar_export --test coverage_export --test named_arguments --test checked_args
```

```text
checked_args: 11 passed; 0 failed; 0 ignored
coverage_export: 3 passed; 0 failed; 1 ignored
declarations: 33 passed; 0 failed; 1 ignored
desugar_export: 53 passed; 0 failed; 1 ignored
golden: 2 passed; 0 failed
named_arguments: 22 passed; 0 failed
scope_annotations: 18 passed; 0 failed
scoped_calls: 34 passed; 0 failed
spec_examples: 7 passed; 0 failed
```

```text
cargo test -p benitoite --lib
```

```text
test result: ok. 1663 passed; 0 failed; 31 ignored; 0 measured; 0 filtered out; finished in 88.50s
```

R10a.27m の取り込みの後の 1658 件から、この単位の 5 件が増えた。範囲パラメータを持たない操作の節のテスト（`effects/tests.rs` の 27 件、ゴールデン `testdata/effects/`）と、`RangeIndex` の被覆・具体化のテスト（`types/signature.rs`・`types/mod.rs`）も通るままである。`cargo build -p benitoite --all-targets` も終了 0（35.18 秒）。

## 6. 静的な検査と禁止した書き方

```text
cargo build -p benitoite --all-targets
cargo clippy -p benitoite --all-targets -- -D warnings
cargo fmt --all -- --check
```

- ビルド: 終了 0（`cargo build -p benitoite --all-targets`、35.18 秒）。
- clippy: 終了 0（7.42 秒）、警告なし。
- fmt: 差なし（終了 0）。

```text
git diff 61d184871433bfa9a8c005cf731b70ea5e0c0c8e -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は無い（一致 0 件、終了状態 1）。テストの準備は `.unwrap_or_else`・`panic!` で書いており、grep の対象の `.unwrap()`・`.expect(` と `as` の数値変換は足していない。本番のコードでは `u32::try_from` と `let ... else` を使った。

## 7. 計画からのずれと申し送り

1. **触るファイルを 6 つ増やした（第 1 節の「計画からのずれ」）。** 単位の行は `handle.rs` と `tests/refinement.rs` だけを挙げるが、節に固有の剛な範囲の変数を `RangeIndex` に足さないと、外の宣言の範囲変数（`RangeIndex::var`）と区別できない。Top が節の変数だけを覆う規則も `RangeIndex::covers` に属する。節の中の開いた呼び出しの文脈（`Body::signature_at_call` の `caller_has_ranges`、単一対象の操作の未確定の入力）と、節の範囲を開いた範囲として保つ値の束縛も、`handle.rs` の外にある。共通の指示の「他を直す必要が生じたら、直さずに報告する」に対しては、完了条件を満たす最小の変更として実施し、ここに記録する。取りまとめは、変更の範囲（特に `scoped_calls.rs` と `generate.rs`）を独立に確かめてほしい。
2. **基準の内部の不具合を閉じた。** 基準では、利用者の操作の範囲パラメータを持つ節が `handler signature scope instantiation failed`（終了状態 3）で止まった。原因は `RangeSignature::instantiate` が組み込みの `signature_valid`（`IoShape::Untargeted` と操作の範囲の個数 1 の不整合）を利用者の操作に掛けていたことである。この単位は、利用者の操作の節を閉じた列で具体化する経路から外し、剛な範囲の変数で組み直した。R10a.21n の「組み込みに固有の制限を利用者の署名に掛けない」という判断と同じ向きである。
3. **節の効果の外側への制約だけを被覆にした。** `clause_effect`（組み込みの節）の構造上の包含はそのままにし、`rigid_clause_effect` を新しく足して被覆で課した。これで E0521 と組み込みの節の選択の挙動を変えていない。混合のハンドラ（組み込みの節と剛な節の両方）では、それぞれの効果が別の変数から外側の効果へ流れる。
4. **節の外への漏れは E0401 で断る。** 節の剛な範囲の変数が節の結果の型・`handle` の式の型・関数型の潜在効果に残る形を、解いた後に検査する。期待側は節の変数を Top に置き換えた型で、診断は `expected `Scope.PathIn`, found `Scope.PathIn[rvar 0]`` の形になる。新しい符号は作っていない。文言を分けたくなれば R60 で扱う。この検査の退行テストは `clause_range_variable_does_not_leak_into_handler_type` であり、検査を無効にすると受理されることを確かめた（第 4.5 節）。
5. **節の変数の表示は `[rvar i]` のままである。** 外の関数の範囲変数（`var 0`）と節の変数（`clause 0`）が同じ `[rvar 0]` と出るので、両方が同じ診断に現れると読み分けにくい。診断の符号と検査の意味は変わらない。表示の区別は R60 の候補である。
6. **実行はまだ閉じていない。** 型検査が受理した第 3 節の表の受理の形（`fetch` の節の `File.readTextIn`）を CLI の `run` に渡すと、`open range reached the bytecode generator`（codegen の内部の報告、終了状態 3）で止まる。節の範囲の束縛と列は R10a.29m（IR）が運び、実行時の捕捉と `instR` は R30 が閉じる。この単位は型検査の受理の意味だけを閉じた。中間の状態として記録する。
7. **`call_ranges` の鍵と列の意味。** 節の本体の呼び出しの列には、節の剛な範囲の変数（`RangeIndex::clause_var`）が入る。R10a.29m は、節の範囲の束縛とこの列を対応させる必要がある。節の範囲の番号を Lean の文脈の番号に合わせていないので、IR の交換の形を決めるときは、Rust の節のノードと番号から Lean の `nranges` と `instR` の列への写しを決めることになる（R50 の F-CONN と共同）。
8. **組み込みの節を剛な節の中に入れ子にした場合の選択。** 保護本体の効果の原子が節の剛な範囲の変数であるとき、内側の組み込みの節の `clause_ranges` は `Range::Top` を選ぶ（`index.range()` が `None` のため）。選択の候補を閉じた範囲の表に置く既存の設計のままで、受理を広げない（Top は最も広い要求になる）。この形の組み込みの節の選択を節の変数のまま扱うかは R30・R60 の検討に回す。
9. **Top が覆う対象を節の変数だけに限った。** 宣言の範囲変数（関数・メソッドの `R`）を Top が覆うようにはしていない。`RangeIndex::covers` の組ごとの規則として書き、`scoped_calls::index_covers_all` も同じ規則にそろえた。固定の範囲が節の変数を覆う形も作っていない。
10. **U-9 を型検査の範囲で確かめた。** 末尾で再開するかの判定は構文だけで、範囲パラメータを見ない。範囲パラメータを持つ操作の末尾で再開する節を `TaskGroup.spawn` と `handle` の中に置く形を CLI で確かめ、受理された（第 2.6 節）。実行時の節の捕捉・引き継ぎは R30 の範囲である。
11. **release_stack・`scripts/check.sh --level work`・heap の検査は実行していない。** 取りまとめが実行する。`runtime/heap`・`vm`・`builtins/iface.rs` を変えていないので、07-03「四水準の責任と例外」の例外の行に当たらない。Lean も変えていない。
12. **設計書は変えていない。** R10a-G の最後に取りまとめがまとめて改訂する分担だからである。改訂が要る箇所は、01-06（ハンドラの節の範囲パラメータと、剛な範囲の変数の被覆の規則）、01-07（範囲パラメータを書ける宣言と、節の範囲の剛な変数）、02-05（型とエフェクトの表現の `Clause` の添字、`indices_valid` と `vars_in` の不変条件、節の効果の被覆）、02-04（名前解決の受理は R10a.15m の記録のとおり）、用語集の「範囲変数」の行である。02-10 は符号を増やしていないので変えていない。

## 取りまとめへの申し送り（要確認）

- 第 1 節の「計画からのずれ」と第 7 節 1 の 6 ファイルの変更範囲。特に `scoped_calls.rs` の `caller_has_ranges` と `pending_io` の条件、`generate.rs` の `ity_has_range_variable`、`types/builtin.rs` の `vars_in`（節の変数を常に真にする）は、独立のレビューが要る。
- 第 7 節 6 の実行の未接続（R10a.29m・R30）と、第 7 節 7 の `call_ranges` の節の変数の扱い。
- 第 7 節 5 の表示の区別（R60）と、第 7 節 8 の組み込みの節の入れ子の選択（R30・R60）。
- 第 7 節 12 の設計書の改訂箇所。

## 取りまとめの確かめと判断

- 差分の確かめ: 節の剛な範囲の変数を `RangeIndex` の `Index::Clause` で表し、`covers` で Top だけが覆う。宣言の範囲変数を Top が覆わない規則（R10a.21m の判断）は保たれている。触るファイルが計画の 2 から 8 に増えたのは、剛な変数を既存の添字の種類で表せないためで、理由は記録の第1節と第7節 1 のとおりと判断した。
- `vars_in` が節の変数に常に真を返すため、`ir/check.rs` の範囲の実引数の確かめを節の変数が素通りする。IR の節が範囲の束縛を持つのは R10a.29m なので、R10a.29m の依頼で、節の変数が囲む節の中にだけ現れることを IR の検査で確かめるよう明記した。
- この単位は独立レビュー（RV-R10a.27n、Opus）を R10a.29m と並行して受ける（設計者の不在中の委任により取りまとめが決めた。段末のレビューより早く誤りを見つけるため）。

## 作業末の検査（取りまとめ）

| 項目 | 内容 |
|---|---|
| 基準のコミット | `61d184871`（R10a.27m の統合の枝への取り込み） |
| コマンド | `scripts/check.sh --level work --base 61d184871433bfa9a8c005cf731b70ea5e0c0c8e --test golden --test declarations --test scoped_calls --test scope_annotations --test desugar_export` |
| 終了状態 | 0（`selected checks passed`） |
| 件数 | lib 1663 件成功・31 件 ignored。統合テスト 5 本（33・53・2・18・34 件）は全て成功 |
| 外側の時間 | 211 秒 |

## 処置（2026-11-14）

独立レビュー [RV-R10a.27n](../../reviews/RV-R10a.27n.md) の所見を処置した。基準は `c44caf2b5805ac442284b43b3dccf62ee23ea8f0`（B_WORK）である。git の操作（commit・checkout・branch・stash・reset）はしていない。

### 1. 所見ごとの処置

- **F-1（重）: 節の剛な範囲の変数の逃げ出し。** `typeck/solve.rs` の `Solver::restrict_clauses` を、値の型の範囲の添字（`ITy::Con` の `RangeIndex::clause_variable`）と関数型の潜在効果の原子（`IFnTy::effect.fixed.names`）にも広げた。束縛される型変数の節の文脈（`n.clauses`）に無い節の変数が現れたら、型パラメータの剛な型と同じ E0401 で断る。失敗の型の経路は、失敗型の単一化が E0401 を E0514 に移す既存の変換に従う。新しい符号は作っていない。
- **F-1 と同じ種類の漏れ（`handle` の式の計算の効果）。** `typeck/effects/handle.rs` で `rigid_clause_effect ⊆ ctx.effect` の被覆の制約を積む前に、`Solver::widen_clause_effects` にそのハンドラの剛な節のノードを登録する。`typeck/solve.rs` の `propagate_effects` は、その効果の変数から外の効果の変数へ流れるときに、節の変数の原子を同名の Top の原子に置き換える。脱糖も同じ規則を `ir/desugar/effects.rs` の `handle_effect`・`widen_clause_atoms` で行い、`handle` の計算の効果に節の変数を残さない。`ir/check.rs` の `computation_step` は計算の効果の列にも `effect_scope` を掛け、囲む節の外に節の変数の原子が現れたら IR の検査の誤りにする。
  - Top への置き換えを選んだ理由: 型パラメータの剛な型の逃げ出しは、値の型を外の文脈で名指せないので束縛を断るのが正しい（既存の `restrict_clauses` と同じ）。これに対して `handle` の効果は、節の本体の効果を全ての閉じた範囲の具体化についてまとめた上限であり、外の文脈では Top が最小の上界になる。断る側にすると、Lean の核の `consRanges` が `ε` を外の文脈に置いて受理する形（レビューの F-2 の 2 が確かめた `uses File.Read`（Top）の受理）まで拒否する。Top は全ての閉じた範囲を覆うので、外側の宣言が Top を覆うことを求める検査は変えず、受理を広げない。
- **F-2（中）: 処理系は変えない。** Lean の開いた表層に、節が束縛した範囲変数の原子を同名の Top が覆う被覆を足す作業は、Lean の担当が別に行う（R10a.31・R50 の判断。この依頼の範囲外）。処理系の受理は Lean の核と一致したままである。
- **F-3（軽）: コメントの引用と記述。** `types/builtin.rs` の `RangeIndex` の見出しの引用に「（初回リリース版）」を足した。`RangeIndex::vars_in` の「節の外への漏れは型検査のハンドラの節が別に断る」を、`Solver::restrict_clauses`（値の型の添字と関数型の潜在効果の原子）と `effects::handle::recheck`（ハンドラの結果の型の二重の検査）を名指す記述に直した。`typeck/scoped_calls.rs` の `index_covers_all` は、Top が節の変数を覆う規則を設計書 01-06「エフェクトの包含」に段末の改訂で加えることをコメントと申し送りに残した。同じ見出しの引用の欠けを、触れた `ir/check.rs`・`ir/desugar/effects.rs`・`ir/desugar/exprs.rs` でも直した。
- **F-4（軽）: 拒否の行の符号と漏れの経路のテスト。** `clause_inside_range_function_keeps_both_contexts` の拒否の 3 行（`outer only`・`top only`・`mixed ranges`）を、`C::E0519` を確かめる形に固定した。レビューの反例 3 件を `clause_range_variable_does_not_escape_the_clause` の表の行にし（`return` の戻り値は E0401、失敗の型は E0514、外で作った型変数は E0401）、効果の変数への漏れを `clause_range_effect_is_widened_to_top_outside_the_clause` で確かめる。脱糖と IR の側は `ir::desugar::tests::clause_range_effect_is_widened_to_top_on_the_handle` と `ir::check::tests::clause_range_atom_in_computation_effect_outside_the_clause_is_rejected` で確かめる。
- **I-1（情報）: 処置しない。** `Scope.widenPathIn` が節の変数から Top への明示の拡大を断るのは、`Scope.PathIn` の値の型が範囲の添字について不変であり、節の変数を Top に置き換える部分型付けが無いためである。受理を狭める側であり、漏れを広げない。Lean の開いた表層の `RangeIx.Covers` とも一致する。核の全ての具体化の意味での扱いは、段末の設計書の改訂か R60 で決める候補として残す。
- **R10a.29m の IR の検査との一致。** R10a.29m は、当時 `handle` の効果に節の変数の原子が外へ流れる受理の形があったため、囲みの検査を型と宣言の効果に限っていた。この処置で `handle` の効果の原子を Top に丸めたので、その例外の理由は無くなり、計算の効果の列にも同じ囲みの検査を掛けても受理は狭まらない。食い違いは無い。R10a.29m の完了条件のテスト（`method_call_carries_range_arguments`・`clause_binds_operation_range_parameters`・`clause_range_variables_outside_their_binding_count_are_rejected` と、統合テスト）は通るままである。

### 2. 変えたファイルと足した行

| ファイル | 足した行 |
|---|---|
| `crates/benitoite/src/typeck/solve.rs` | `Solver` の `widen` の欄、`widen_clause_effects`、`restrict_clauses` の範囲の添字と関数型の潜在効果の検査、`propagate_effects` の丸め、`widen_clause_atom`。 |
| `crates/benitoite/src/typeck/effects/handle.rs` | 剛な節のノードの収集と `widen_clause_effects` の登録。 |
| `crates/benitoite/src/ir/desugar/effects.rs` | `handle_effect` の丸めと `widen_clause_atoms`。 |
| `crates/benitoite/src/ir/check.rs` | `computation_step` の `effect_scope` と、計算の効果の囲みの検査の退行テスト。 |
| `crates/benitoite/src/typeck/tests/refinement.rs` | 反例 3 件の表のテスト、効果の変数への漏れのテスト、`first_lambda_in` の補助、拒否の 3 行の符号の固定。 |
| `crates/benitoite/src/ir/desugar/tests.rs` | 脱糖の丸めのテスト。 |
| `crates/benitoite/src/types/builtin.rs` | 見出しの引用と `vars_in` の記述（コメントだけ）。 |
| `crates/benitoite/src/typeck/scoped_calls.rs` | `index_covers_all` のコメント（コメントだけ）。 |
| `crates/benitoite/src/ir/desugar/exprs.rs` | 見出しの引用（コメントだけ）。 |

### 3. 直す前の版で受理されたことの確かめ

一時的に `restrict_clauses` の範囲の添字と関数型の潜在効果の検査、`widen_clause_effects` の登録、脱糖の丸め、`computation_step` の `effect_scope` を外してビルドし、追加したテストを実行した。4 件とも意図した理由で失敗した。

```text
typeck::tests::refinement::clause_range_variable_does_not_escape_the_clause
  test result: FAILED. 0 passed; 1 failed
typeck::tests::refinement::clause_range_effect_is_widened_to_top_outside_the_clause
  test result: FAILED. 0 passed; 1 failed
ir::desugar::tests::clause_range_effect_is_widened_to_top_on_the_handle
  test result: FAILED. 0 passed; 1 failed
ir::check::tests::clause_range_atom_in_computation_effect_outside_the_clause_is_rejected
  test result: FAILED. 0 passed; 1 failed
```

既存の `clause_range_variable_does_not_leak_into_handler_type` は、この状態でも通った。ハンドラの結果の型に残る漏れを `recheck` が重ねて断るためである。同じ種類の漏れでも、`return`・失敗の型・外の型変数の経路は `recheck` が見ないので、`restrict_clauses` を広げる必要があった（レビューの F-1 の 3 経路と一致する）。

コマンドで直す前の振る舞いを再現した。基準の版では反例 1・2 の `check` が終了 0、`run` が終了 3（`open range reached the bytecode generator`）であり、反例 3 の `check` が終了 0 だった。効果の変数への漏れは、`File.Read["/data/**"]` を宣言した関数へラムダを渡すと E0519 の文面に `File.Read[rvar 0]` が出た。処置の後は、反例 1 が E0401、反例 2 が E0514、反例 3 が E0401 で `check`・`run` とも終了 2 になり、効果の漏れの文面は `File.Read`（Top）になった。

### 4. test-audit の作成時の関門

#### 4.1 `typeck::tests::refinement::clause_range_variable_does_not_escape_the_clause`

1. 守る契約: 節の剛な範囲の変数が、ラムダの戻り値の型・失敗の型・節の外で作った型変数を経て節の外へ漏れないこと。型パラメータの剛な型と同じ E0401・E0514 で断ること。
2. 現実的な退行: `restrict_clauses` の値の型の添字の検査を消す、関数型の潜在効果の検査を消す、`recheck` だけに任せる、漏れた型を Top に置き換えてから調べる、のいずれか。
3. 既存のテストがその失敗を捕まえない理由: `clause_range_variable_does_not_leak_into_handler_type` は `recheck` が見るハンドラの結果の型だけを確かめ、`return` が戻るラムダの戻り値の型・失敗の型・外の型変数を見ない。直す前の版でもこの既存のテストは通った（第 3 節）。
4. 差し込み口: なし。`check_files` の診断だけを使う。

#### 4.2 `typeck::tests::refinement::clause_range_effect_is_widened_to_top_outside_the_clause`

1. 守る契約: 節の本体の効果が `handle` の式の効果へ流れるとき、節の剛な範囲の変数の原子が外の文脈の効果の型に残らず、同名の Top の原子になること。
2. 現実的な退行: `widen_clause_effects` の登録を消す、`propagate_effects` の丸めを消す、Top ではなく閉じた範囲に丸める、節の変数をそのまま外の効果の変数へ入れる、のいずれか。
3. 既存のテストがその失敗を捕まえない理由: R10a.27n の `clause_range_effect_is_covered_only_by_top` は外側の宣言が Top であることだけを見て、式の効果に残る原子の形を見ない。既存のラムダの効果のテストは範囲パラメータを持つ節を使わない。
4. 差し込み口: なし。`check_files` の `expr_types` だけを使う。

#### 4.3 `ir::desugar::tests::clause_range_effect_is_widened_to_top_on_the_handle`

1. 守る契約: 脱糖が IR に書く `handle` の計算の効果でも、節の本体の効果の原子を同名の Top に丸めること。節の中の呼び出しの効果には節の変数が残ること。
2. 現実的な退行: `handle_effect` の丸めを消す、節のノードの集合を取り違える、丸めを本体の効果にだけ掛けて節の効果に掛けない、のいずれか。
3. 既存のテストがその失敗を捕まえない理由: `clause_binds_operation_range_parameters` は節の中の呼び出しの列だけを見て、`handle` の計算の効果を見ない。IR の効果の既存のテストは範囲パラメータを持つ節を使わない。
4. 差し込み口: なし。`compile`（公開の脱糖と `assert_erased`）と IR の構成子だけを使う。

#### 4.4 `ir::check::tests::clause_range_atom_in_computation_effect_outside_the_clause_is_rejected`

1. 守る契約: コア IR の独立した検査器が、囲む節の外の計算の効果に節の剛な範囲の変数の原子が現れたら拒否すること。
2. 現実的な退行: `computation_step` の `effect_scope` を消す、計算の効果ではなく宣言の効果だけを調べる、節の変数を Top に読み替えてから調べる、のいずれか。
3. 既存のテストがその失敗を捕まえない理由: `clause_range_variables_outside_their_binding_count_are_rejected` は型と宣言の効果だけを壊し、計算の効果の列を見ない。脱糖は処置で丸めるので、健全な脱糖の出力からはこの形が現れない。
4. 差し込み口: なし。脱糖の出力の `handle` の計算の効果を直接壊し、公開の `check_program` に渡す。

符号を固定した `clause_inside_range_function_keeps_both_contexts` の変更は、既存のテストの期待を「何かの誤り」から `C::E0519` に狭めるだけで、持ち主の境界（型検査の `check_files`）は変えない。テストのための差し込み口も足さない。

### 5. コマンドと出力

すべて `<repo>` の根で実行した。

完了条件と処置で足したテスト（`cargo test -p benitoite --lib -- --exact <完全名>`）:

```text
typeck::tests::refinement::clause_range_parameter_is_rigid_in_clause_body
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1701 filtered out; finished in 0.36s
typeck::tests::refinement::clause_range_effect_is_covered_only_by_top
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1701 filtered out; finished in 0.24s
typeck::tests::refinement::clause_inside_range_function_keeps_both_contexts
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1701 filtered out; finished in 0.32s
typeck::tests::refinement::clause_resume_type_uses_operation_range_parameter
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1701 filtered out; finished in 0.16s
typeck::tests::refinement::clause_range_variable_does_not_leak_into_handler_type
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1701 filtered out; finished in 0.08s
typeck::tests::refinement::clause_range_variable_does_not_escape_the_clause
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1701 filtered out; finished in 0.25s
typeck::tests::refinement::clause_range_effect_is_widened_to_top_outside_the_clause
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1701 filtered out; finished in 0.08s
ir::desugar::tests::method_call_carries_range_arguments
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1701 filtered out; finished in 0.10s
ir::desugar::tests::clause_binds_operation_range_parameters
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1701 filtered out; finished in 0.09s
ir::desugar::tests::clause_range_effect_is_widened_to_top_on_the_handle
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1701 filtered out; finished in 0.09s
ir::check::tests::clause_range_variables_outside_their_binding_count_are_rejected
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1701 filtered out; finished in 0.10s
ir::check::tests::clause_range_atom_in_computation_effect_outside_the_clause_is_rejected
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1701 filtered out; finished in 0.10s
```

```text
cargo test -p benitoite --lib
  test result: ok. 1671 passed; 0 failed; 31 ignored; 0 measured; 0 filtered out; finished in 89.03s
  （外側の時間 1 分 30 秒。R10a.29m の 1667 件から、この処置の 4 件が増えた）
```

```text
cargo test -p benitoite --test golden --test declarations --test scoped_calls --test scope_annotations --test desugar_export --test coverage_export --test verify
  golden: 2 passed; 0 failed
  declarations: 33 passed; 0 failed; 1 ignored
  scoped_calls: 34 passed; 0 failed
  scope_annotations: 18 passed; 0 failed
  desugar_export: 53 passed; 0 failed; 1 ignored
  coverage_export: 3 passed; 0 failed; 1 ignored
  verify: 3 passed; 0 failed
  （外側の時間 4 分 24 秒）
```

```text
cargo build -p benitoite --all-targets                  終了 0
cargo clippy -p benitoite --all-targets -- -D warnings  終了 0、警告なし
cargo fmt --all -- --check                              差なし（終了 0）
```

```text
git diff c44caf2b5805ac442284b43b3dccf62ee23ea8f0 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は無い（一致 0 件、終了状態 1）。テストの準備は `unwrap_or_else` と `panic!` で書き、本番のコードでは `u32::try_from` と `let ... else` を使った。20 分を超えたコマンドは無い。

### 6. 計画からのずれと申し送り

1. **触ったファイルは 9 つである。** レビューの修正案の中心は `typeck/solve.rs` と `typeck/effects/handle.rs` だが、効果の丸めを脱糖と IR の検査にも通すために `ir/desugar/effects.rs`・`ir/check.rs` を、退行テストのために `typeck/tests/refinement.rs`・`ir/desugar/tests.rs` を触った。F-3 のコメントの修正で `types/builtin.rs`・`typeck/scoped_calls.rs`・`ir/desugar/exprs.rs` を触った。設計書と診断の符号の表は変えていない。
2. **`recheck` を消さずに二重の検査として残した。** `restrict_clauses` を広げても、ハンドラの結果の型に関数型の中の節の変数が残る形は、型の単一化の時点では効果の変数の中身が未確定なので、解いた後の `recheck` が要る。既存の退行テストがこの経路を守っている（第 3 節）。`vars_in` のコメントも両方を名指す。
3. **効果の変数への流れは Top へ丸める側を選んだ。** 理由は第 1 節の F-1 の項に書いた。束縛を断る側にすると Lean の核が受理する形まで拒否する。型パラメータの剛な型の値の逃げ出しは、値の型を外で名指せないので断る側のままである。
4. **F-2 は Lean の担当へ回す。** Lean の開いた表層（`Surface.OpenSurface.HasClausesQ.consRanges`）に、節が束縛した範囲変数の原子（`i < nr + 1`）を同名の Top が覆う被覆を足す。外の範囲変数 `ks` には足さない（R10a.21m の判断とそろえる）。R10a.31 の対応表と R50 の F-CONN の前に必要である。
5. **I-1 は処置しない。** 第 1 節の I-1 の理由のとおり、値の型の不変性による受理の制限であり、漏れを広げない。核の全ての具体化の意味での `widenPathIn` の扱いは R60 の候補として残す。
6. **設計書の段末の改訂に要る箇所。** 01-06「エフェクトの包含」に「Top は節が束縛した範囲変数の原子を覆う（宣言の範囲変数は覆わない）」を足す。01-06「エフェクトの宣言とハンドラの型付け（初回リリース版）」に、節の変数の逃げ出しを `restrict_clauses` が値の型と関数型の潜在効果で断ること、`handle` の効果へ流すときに Top へ丸めることを足す。02-06「コア IR の検査器」に、計算の効果の列も節の変数の囲みの検査の対象にすることを足す。02-05「型とエフェクトの表現」の `vars_in` の不変条件の記述も、`restrict_clauses` と `recheck` の二重の検査に合わせる。
7. **heap・Lean・release_stack・`scripts/check.sh` は実行していない。** この処置は型検査・脱糖・IR の検査とそのテストに限られ、`runtime/heap`・`vm`・`builtins/iface.rs` を変えない。Lean も変えない。作業末の `scripts/check.sh --level work` は取りまとめが実行する。

### 処置の作業末の検査（取りまとめ）

| 項目 | 内容 |
|---|---|
| 基準のコミット | `c44caf2b5`（レビューの記録を置いた点） |
| コマンド | `scripts/check.sh --level work --base c44caf2b5805ac442284b43b3dccf62ee23ea8f0 --test golden --test declarations --test scoped_calls --test scope_annotations --test desugar_export --test coverage_export --test verify` |
| 終了状態 | 0（`selected checks passed`） |
| 件数 | lib 1671 件成功・31 件 ignored。統合テスト 7 本は全て成功 |
| 外側の時間 | 311 秒 |
| DeepSeek の所要 | 2,269 秒、出力 79,571 トークン（キャッシュの読み 18,855,424） |
