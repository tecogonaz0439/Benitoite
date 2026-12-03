# R10b.34 範囲の残り

## 1. 基準と変えたファイル

- 基準（`B_WORK`）: `97d7c81fca5c4b95f44e6ecd8ca90d1fb30c2386`（R10b.33 の取り込みの後）。
- 変えたファイル（`crates/benitoite/src/` の下）:
  - `typeck/scoped_calls.rs`（(b) の、対象の引数の型が解けた後に範囲を選ぶ待ち）
  - `typeck/scoped_calls_tests.rs`（完了条件の三つの試験）
  - `typeck/tests/refine_check.rs`（完了条件の `different_path_bases_are_not_identified`）
- 差分: 3 ファイル、265 行追加・14 行削除（`git diff --stat 97d7c81fc -- crates/benitoite/src`）。
  内訳は `scoped_calls.rs` +52/−14、`scoped_calls_tests.rs` +167、`tests/refine_check.rs` +46。
- 新 `r10b/r10b.34/results.md`。
- 署名・公開の型・構成子・公開の関数・標準の組み込みの表は変えていない。

単位の「触るファイル」は `scoped_calls.rs`・`scoped_calls_tests.rs`・`results.md` だけを挙げるが、
完了条件の完全名 `typeck::tests::refine_check::different_path_bases_are_not_identified` は
`typeck/tests/refine_check.rs` の試験を指す。共通の指示の 8（型検査の新しい試験は
`typeck/tests/refine_check.rs`）と完了条件を満たすため、このファイルにも試験を一つ足した
（第 6 節のずれ 1）。

## 2. 実装の要約

### 2.1 (a) `uses File.Read`（`TOP`）と範囲変数の組（J-R10b-5）

この形の判定は変えていない。`uses File.Read`（`File.Read` の固定の `Top`）を宣言した
関数が、範囲パラメータ `R` を範囲に持つ開いた範囲の組み込み
（`File.readTextIn(path: p)`、`p: Scope.PathIn[R]`）へ値を渡すと、選ばれた範囲
`File.Read[R]` を宣言の `File.Read` が覆わないので E0519 になる。呼出し元が
`uses File.Read[R]` を宣言していれば受理する。この二行を
`top_caller_with_range_variable_follows_lean` に置いた。

Lean の `L/Atoms.lean` の `Atom.Covers` は `.name l (.fixed top)` と
`.name m (.rvar j)` を `False` とする。`S/ClauseCoverage.lean` の `AtomCovers` が
`(.fixed top)` に `.rvar i` を覆わせるのは、今閉じる節が束縛した範囲変数
（`i < n`）だけであり、この単位の形（宣言の範囲変数 `R`）には当たらない。よって
E0519 は Lean と同じ判定である。

**対応表の記録の直しの案（対応表そのものは .39 で直す）**

- `r10a/r10a.31/correspondence.md` の `types::signature::RangeSignature::admits_indices` の行:
  今の「Rust は外側が `TOP` で内側が範囲変数の組を保守的に断る（Lean より狭い）」を、
  「同値。Lean の `Atom.Covers` も `.name l (.fixed top)` と `.name m (.rvar j)` を偽とし、
  `ClauseCoverage.AtomCovers` の `Top` が範囲変数を覆う例外は、節が束縛した範囲変数
  （`i < n`）だけである」に直す。
- `r10a/r10a-e-fix/results.md` 第 10.6 節の末尾: 「`(Top, Var)` を偽にした変更は Lean より
  狭い」とあるが、`AdmitsCheck` は範囲引数の形成（`Surface.RangeArguments`・
  `RangeStandard.RangeCheck`）の条件であり、本体の効果の被覆は `Eff.Covers`／
  `Atom.Covers` で判定する。後者では `Top` は宣言の範囲変数を覆わないので、Rust の拒否は
  Lean と一致する。この一文を直す。
- 直す根拠は detail.md 第 8 節の J-R10b-5 と第 5.1 節の「Top と範囲変数の組」の行である。

### 2.2 (b) match の腕の束縛と呼び出しの結果（O074 の読み直し）

O074 は、開いた範囲の呼び出しの範囲を引数の型から一度だけ選び、結果型や宣言した効果
（`uses`）から逆算しないことを求める。match の腕の束縛 `p`（`Option[Scope.PathIn[R]]` の
`Option.Some(p)`）の型も、呼び出しの結果（`pick(first: p, second: q)` の結果
`Scope.PathIn[R]`）の型も、引数の位置で `R` を持つ。したがって O074 の下では、この二つの
形は範囲を引数の型から決められる。ところが、型付けの時点では腕の束縛と内側の呼び出しの
結果の型がまだ未確定の型変数であり、`symbolic_ranges` がそれを読めずに E0519 にしていた。
これは範囲の規則ではなく、選ぶ順序の制限だった（`r10a/r10a.29a/results.md` 第 10.7 節の
B2 と同じ根）。変更の前に、この二つの形（`uses File.Read[R]`・`p: Option[PathIn[R]]` の
腕の束縛、`pick(...): PathIn[R]` の結果）を `benitoite check` で走らせ、どちらも E0519 で
止まることを確かめた。

`src/typeck/scoped_calls.rs` を次の形にした。

- `symbolic_ranges` の結果を `SymbolicRanges::{Ready, Deferred, Rejected}` にした。
  対象の引数の型がまだ型変数（`ITy::Var`。篩の芯が型変数）で、範囲を読めないときだけ
  `Deferred` を返す。型が決まっていて範囲の種類が合わないときは、今までどおり
  `Rejected`（E0519）である。
- `signature_at_call` は `Deferred` のとき、範囲を選ばずに宣言の型を返す。範囲の列は、
  既にある `scope_shape` の `PendingIo` が、引数の型の確定後に型から選び
  （`resolve_selected` の `candidate_index`）、`call_ranges` へ入れる。結果型や宣言した
  効果から範囲を決める経路は足していない。
- `Deferred` は `IoShape::Single`（対象が一つの組み込み）だけに限る。`Single` でない形は
  今までどおり E0519 にする。

これで受理する形と断る形は次のとおりである（`scoped_calls_tests.rs` の三つの試験で固定）。

| 形 | 範囲 | 結果 | 根拠 |
|---|---|---|---|
| `match` の腕の束縛 `p: Scope.PathIn[R]` を `File.readTextIn(path: p)` へ、`uses File.Read[R]` | `R`（`RangeIndex::var(0)`） | 受理 | 引数の型が範囲変数 `R` を持つ。Lean の `RangeArguments` は呼出し元の範囲変数 `.rvar i` を許す |
| 呼び出しの結果 `pick(...): Scope.PathIn[R]` を `File.readTextIn` へ、`uses File.Read[R]` | `R`（`var(0)`） | 受理 | 同上。結果型が範囲変数を持つ |
| 腕の束縛の型が `Scope.PathIn`（`Top`）、`uses File.Read[R]` | `Top` | E0519 | `Top` は `R` を覆わない。腕の型から `R` を推し当てない |
| 腕の束縛の型が `PathIn[R]`、`uses File.Read["/other/**"]` | `R` | E0519 | 固定の範囲は `R` を覆わない |
| 腕の束縛の型が `PathIn[R]`、`uses File.Read`（`Top`） | `R` | E0519 | J-R10b-5（2.1） |
| 呼び出しの結果が `Scope.PathIn`（`Top`）、`uses File.Read[R]` | `Top` | E0519 | 結果型の `Top` を、宣言した効果から `R` に読み替えない（O074） |
| 呼び出しの結果が `Scope.PathIn`（`Top`）、`uses File.Read`（`Top`） | `Top` | 受理 | `Top` は `Top` を覆う |

受理を広げる形について、Lean の `Atom.Covers`・`S/ClauseCoverage.lean` との一致を
確かめた。

- 受理するのは、選ばれた範囲が引数の型の範囲変数 `R` か、`Top` の効果に覆われる `Top`
  だけである。`Top` の効果が宣言の範囲変数 `R` を覆うことはない（J-R10b-5）。
- 開いた範囲の組み込みへ渡す値は、その型が `Scope.PathIn[R]` である。`PathIn` の値は
  `Scope.checkPathIn`（パターンの範囲）と `Scope.widenPathIn`（行き先が元を覆う場合だけ）の
  経路でしか作られないので、型の `R` の外の対象を指しうる値を受け取らない。腕の束縛は
  照合する値の型の範囲変数をそのまま持ち、呼び出しの結果は結果型の範囲変数を持つ。
  どちらも引数の型から読んだ範囲であり、`Reference` の中身・ラムダが捕えた値についても
  同じ型の規則を通る。
- 事実の作り方（.29 の枝の事実・.31 の腕の事実）は変えていない。範囲の選択と、腕の
  束縛の型を通す順序だけを変えた。

### 2.3 (c) O165: 異なる起点の対象を同一視しない

`different_path_bases_are_not_identified`（`typeck/tests/refine_check.rs`）を足した。

- 受理の行: `Scope.checkPathIn(pattern: "/data/a", path: "/data/a")` の結果を
  `Scope.PathIn["/data/a"]` の引数へ渡す。同じ起点（パターン `/data/a`）なので受理する。
- 拒否の行: 同じ文字列の `path: "/data/a"` を、別の起点
  `Scope.checkPathIn(pattern: "/data/**", path: "/data/a")` で検査した結果を、
  `Scope.PathIn["/data/a"]` の引数へ渡す。実体（検査したパスの文字列）は同じでも、
  静的な起点が違うので E0519 で断る。内部の診断は出さない。

Lean の `ScopedTargetExamples.equal_resolution_distinct_base` は `.based a p`
（`a : PathBase` は `root` か `cwd`）の起点を比べる定理であり、処理系の `Range`
（`types/scope.rs`）は `.based` の欄を持たない。R10b の表層で静的な起点になるのは
`Scope.checkPathIn` に渡したパターンなので、この単位ではその起点の同一視を固定した。
`.based` の起点（同じ実体に解決する別の `root`・`cwd`）とその実行時の所属は R30・R50 の
対象であり、この単位では直さない（第 6 節の申し送り 2）。

## 3. 完了条件の確かめ

各完全名について、リポジトリの根で `cargo test -p benitoite --lib -- --exact <名前>` を
実行した。次の表はその出力の `test result:` の行を写したものである。

| 完了条件 | 出力の行 |
|---|---|
| `typeck::scoped_calls_tests::top_caller_with_range_variable_follows_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.06s` |
| `typeck::scoped_calls_tests::match_binding_to_open_builtin_follows_o074` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.12s` |
| `typeck::scoped_calls_tests::call_result_to_open_builtin_follows_o074` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.09s` |
| `typeck::tests::refine_check::different_path_bases_are_not_identified` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1957 filtered out; finished in 0.16s` |

### 3.1 表の形の試験の行

`top_caller_with_range_variable_follows_lean`（Lean の `Atom.Covers` の行）:

| 行 | 形 | 期待 | Lean の定義 |
|---|---|---|---|
| top does not cover the caller's range variable | `uses File.Read`・`p: PathIn[R]`・`File.readText(path: p)` | E0519（内部の診断なし） | `Atom.Covers` の `.name l (.fixed top)` と `.name m (.rvar j)` |
| the caller's range variable covers itself | `uses File.Read[R]`・同じ呼び出し | 受理・`call_ranges` が `var(0)` | `Atom.Covers` の `.name l (.rvar i)` と `.name l (.rvar i)` |

`match_binding_to_open_builtin_follows_o074`:

| 行 | 形 | 期待 |
|---|---|---|
| 受理 | `values: Option[PathIn[R]]`・`case Option.Some(path) -> File.readText(path: path)`・`uses File.Read[R]` | 受理・`call_ranges` が `var(0)` |
| Top の対象 | `values: Option[PathIn]`・同じ腕・`uses File.Read[R]` | E0519 |
| 覆わない固定の範囲 | `values: Option[PathIn[R]]`・`uses File.Read["/other/**"]` | E0519 |
| Top の効果 | `values: Option[PathIn[R]]`・`uses File.Read` | E0519 |

`call_result_to_open_builtin_follows_o074`:

| 行 | 形 | 期待 |
|---|---|---|
| 範囲変数の結果 | `pick(...): PathIn[R]` を `File.readText` へ・`uses File.Read[R]` | 受理・`call_ranges` が `var(0)` |
| Top の結果 | `make(...): PathIn` を `File.readText` へ・`uses File.Read[R]` | E0519 |
| Top の効果 | `make(...): PathIn` を `File.readText` へ・`uses File.Read` | 受理・`call_ranges` が `Top` |

`different_path_bases_are_not_identified`:

| 行 | 形 | 期待 |
|---|---|---|
| 同じ起点 | `checkPathIn(pattern: "/data/a", path: "/data/a")` の結果を `PathIn["/data/a"]` へ | 受理 |
| 異なる起点 | `checkPathIn(pattern: "/data/**", path: "/data/a")` の結果を `PathIn["/data/a"]` へ | E0519 ただ一つ（内部の診断なし） |

## 4. test-audit の作成時の関門

四つの問い（`.claude/skills/test-audit/SKILL.md` の文のまま）:

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。
3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

- `top_caller_with_range_variable_follows_lean`
  1. 守る契約: Lean の `Atom.Covers` では固定の `Top` が宣言の範囲変数を覆わないこと
     （J-R10b-5）。`uses File.Read`（`Top`）の関数が `R` を選ぶ開いた組み込みの呼び出しを
     E0519 で断り、`uses File.Read[R]` では受理すること。診断は利用者の誤り（E0519）で
     あり、処理系の不具合ではないこと。
  2. 現実的な退行: `Top` が範囲変数を覆う（`RangeIndex::covers` の `(Top, Var)` を真に
     する）と拒否の行が受理になる。同じ範囲変数の組まで断る、又は内部の診断に戻すと受理の
     行・診断の行が落ちる。
  3. 既存のテストが捕まえない理由: `open_range_builtin_call_is_admitted_for_all_instantiations`
     は範囲変数を宣言した呼出し元の受理だけを見る。`r10a` の対応表の `(Top, Var)` の行は
     記録だけで、呼び出しの効果の被覆として確かめる試験が無かった。
  4. 差し込み口: 要さない。既存の `fixture`（本物の解決・生成・solver と、試験の宣言表だけに
     置く `Single` 署名）と公開の診断だけを使う。

- `match_binding_to_open_builtin_follows_o074`
  1. 守る契約: 開いた範囲の組み込みの範囲は、対象の引数の型から一度だけ選び（O074）、
     結果型や宣言した効果から逆算しないこと。match の腕の束縛の型が `R` を持てば受理し、
     `Top` の対象・覆わない固定の範囲・`Top` の効果では E0519 になること。
  2. 現実的な退行: 選ぶ順序を元に戻す（腕の束縛の型が解ける前に断る）と受理の行が落ちる。
     腕の型からではなく宣言した効果から範囲を推し当てると、`Top` の対象・`Top` の効果の
     行が受理になる。腕の束縛の範囲を `Top` に落とすと受理の行が落ちる。
  3. 既存のテストが捕まえない理由: `r10a.29a` はこの形を E0519 の残りとして記録したが、
     試験を置いていなかった。R10b.19 の試験は `bind`・パイプ・効果だけの範囲を見ており、
     match の腕の束縛を通らない。
  4. 差し込み口: 要さない。`fixture` と公開の診断だけを使う。

- `call_result_to_open_builtin_follows_o074`
  1. 守る契約: 呼び出しの結果を開いた範囲の組み込みの引数にするとき、範囲は結果型から
     読むこと。範囲変数 `R` の結果は `R` を保ち、`Top` の結果は `uses File.Read[R]` から
     `R` に読み替えず E0519 になり、`Top` の効果では `Top` として受理すること（O074）。
  2. 現実的な退行: 結果型の範囲変数を落とす・`Top` にする、宣言した効果から `Top` の結果を
     `R` に読み替える、`Top` が `Top` を覆わない、のいずれか。
  3. 既存のテストが捕まえない理由: RV-R10a.F の I-5 と `r10a.31` の対応表は、呼び出しの
     結果を直接渡す形を記録したが試験が無かった。R10b.19 の試験は値の位置と効果だけの
     範囲を見ており、結果を引数にする形を通らない。
  4. 差し込み口: 要さない。`fixture` と公開の診断だけを使う。

- `different_path_bases_are_not_identified`
  1. 守る契約: 範囲の静的な被覆は起点で比べ、実体が同じでも起点が違えば同一視しないこと
     （O165。Lean の `equal_resolution_distinct_base`）。`Scope.checkPathIn` の結果の範囲は
     検査したパターン（起点）であり、同じ `path` の文字列でも別のパターンなら狭い契約へ
     渡せないこと。
  2. 現実的な退行: `checkPathIn` の結果の範囲を実際の `path` の文字列から作る、又は下流の
     期待型へ単一化すると拒否の行が受理になる。同じ起点の行を断ると受理の行が落ちる。
  3. 既存のテストが捕まえない理由: `types::scope` の試験は `PathPattern::covers` を
     パターンどうしで見る。同じ文字列を二つの起点で検査した結果の型を、狭い契約への
     流れとして確かめる試験は無かった。Lean の定理は `.based`（`root`・`cwd`）の起点を
     比べるが、処理系の `Range` に `.based` はまだ無い（第 2.3 節・第 6 節）。
  4. 差し込み口: 要さない。`check_files` の型検査の出力（診断）だけを使う。

## 5. 共通の指示の 9 の grep

`git diff 97d7c81fca5c4b95f44e6ecd8ca90d1fb30c2386 -- crates/benitoite/src | grep -E
'^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'` の
出力は 0 行（`grep` の終了状態 1）である。試験のモジュールの外にも、この形の追加は無い。

## 6. 計画からのずれと申し送り

1. `typeck/tests/refine_check.rs` を触った。単位の「触るファイル」に無いが、完了条件の
   完全名がこのモジュールを指すため、共通の指示の 8 に従って試験を一つ置いた。本番の
   コードは含まない。
2. O165 の Lean の証拠 `ScopedTargetExamples.equal_resolution_distinct_base` は
   `.based`（`PathBase` の `root`・`cwd`）の定理であり、処理系の `Range` は `.based` を
   持たない。この単位では、表層で静的な起点になる `Scope.checkPathIn` のパターンで
   同じ実体（同じ `path` 文字列）を同一視しないことを固定した。`.based` の起点の比較と
   実行時の所属は R30・R50 に送る（この単位では直さない）。
3. (b) は、受理を広げる変更である。広げたのは、対象の引数の型が解けた後に引数の型から
   範囲を選ぶ経路だけで、結果型や宣言した効果からの逆算は足していない。Lean の
   `Atom.Covers`・`ClauseCoverage.lean`・`RangeArguments` を読んで確かめた（第 2.2 節）。
   `Top` の効果と宣言の範囲変数の組は E0519 のままである（2.1）。
4. `Deferred` の呼び出しは、`signature_at_call` のその場の効果の被覆の検査
   （`open_effects_covered_at`）と `PendingLambdaOpen` の積みを飛ばす。効果の被覆は、
   `scope_shape` の `PendingIo` が作る `EffSub` の制約と、本体・ラムダの効果の最終の
   検査で行う。この単位の後に `benitoite check` で次の形を確かめた:
   - 注釈の無いラムダが match の腕の束縛を開いた組み込みへ渡す形は、外側の `uses` が
     `File.Read["/a/**"]` なら E0519、`File.Read[R]` なら受理する。
   - `uses File.Read[R]` のラムダに `File.Read[R]` の注釈を書いた形は受理する。
   - `uses File.Read`（`Top`）の関数の中の match の腕の束縛は E0519 のままである。
5. (b) の受理は `call_ranges` を `resolve_selected` の `PendingIo` が入れる。脱糖と IR の
   読み手は同じ表を読む。`desugar_export`・`golden`・`scope_annotations` を走らせ、
   書き出しとゴールデンの診断が変わらないことを確かめた（第 7 節）。
6. E0519 の文言（「覆われない」）は変えていない。範囲が決まらないことを述べる文言の
   見直しは R60 のままである。
7. `call_allocations` の確保は、篩を書かないプログラムについて変えていない。`Deferred` は
   対象の引数の型が型変数のときだけ通り、そのときは今まで E0519 で止まっていたので、
   篩を書かないプログラムの確保を増やさない（第 7 節の確保の行）。
8. 解く段の順序（`pending_join`・`decide_joins`）と、.29 の枝の事実・.31 の腕の事実の
   作り方は変えていない。範囲の選択を `PendingIo` の解決へ待たせるだけで、解く段の
   反復の順序には触れていない。`r10b.25`〜`r10b.33` の `probes/` を
   `readTextIn|readBytesIn|writeTextIn|appendTextIn|writeBytesIn|appendBytesIn|sendIn|checkPathIn|widenPathIn|\[range ` で
   検索した結果は 0 件で、それらの探りはこの単位が変えた経路を通らない（結果は変わらない）。
9. 局所の検査と完了条件は第 7 節のとおり通った。取り込み前の比較（性能の入力・`run` の
   契約・反例の台本）は取りまとめが行う。

## 7. 局所の検査

| コマンド | 出力 |
|---|---|
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 6.25s`（終了 0） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 6.57s`（終了 0） |
| `cargo fmt --all -- --check` | 差なし（終了 0。`scoped_calls_tests.rs` の空行を `cargo fmt --all` で直した後に再実行） |
| `cargo test -p benitoite --lib typeck::scoped_calls_tests` | `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 1951 filtered out; finished in 0.24s` |
| `cargo test -p benitoite --test scoped_calls` | `test result: ok. 34 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.08s` |
| `cargo test -p benitoite --lib`（回帰） | `test result: ok. 1926 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 89.83s` |
| `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 60.58s` |
| `cargo test -p benitoite --test desugar_export` | `test result: ok. 55 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.79s` |
| `cargo test -p benitoite --test scope_annotations` | `test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.92s` |
| `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.34s` |
| `cargo test -p benitoite --test call_allocations` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.59s` |

`call_allocations` の確保（`--nocapture` を付けて同じ 3 件を実行）:

```text
20000 constants: 8.525163875s, 507869526 allocated bytes
5000 constants, 1000 diagnostics: 1.313902542s, 267838779 allocated bytes
```

繰り返しの診断の試験の 267,838,779 バイトは R10b.32・.33 の記録と同じ値であり、上限
268,435,456 バイトまでの余裕は 596,677 バイトで変わらない。この単位の変更は、篩を書かない
プログラムの確保を増やしていない。


## 取りまとめの確かめ（2026-11-16）

- 取り込む版は、一回目の結果（`307266071`）である。差し戻しは無い。「触るファイル」の外の `refine_check.rs` への試験の追加は、完了条件の完全名がそのモジュールを指すためであり、受け入れる。
- 受理を広げる単位なので、取りまとめは取り込み前の版（.33 の取り込みの後）と探りを比べた。
  - 自前の探り 11 本（[probes/](probes/) の `c-s*`）を、実際の範囲付きの組み込み `File.readTextIn` で比べた。この単位の試験は、`File.readText` に仮の `Single` の署名を置く fixture で確かめているので、実際の組み込みでの受理は取りまとめの探りで確かめた。
    - 受理へ移った: 腕の束縛（`c-s01`）、総称の恒等関数を通した値（`c-s08`）、`Reference` の中身（`c-s09`）、ラムダの引数（`c-s05`）。どれも対象の型が `Scope.PathIn[R]` で、宣言した効果が `File.Read[R]` である。
    - E0519 のまま（期待どおり）: 宣言した範囲が別の固定の範囲（`c-s02`・`c-s06`）、`Top` の値（`c-s03`・`c-s07`・`c-s11`）、型変数のまま解けない値（`c-s04`）、別の範囲変数（`c-s10`）。
  - 群 C・D のレビューの探り、.24〜.33・.28a・.28c の探り、計 1,277 本を比べた。終了状態は全て同じだった。R10a の探り 89 本も、最初の診断の符号は同じだった。
  - 反例の台本は `misses=0` である。
- 性能は、debug の実行ファイルで各 3 回の最小を .33 の取り込みの後と比べ、同じだった（http64 0.162→0.162、http256 0.287→0.287、classes300 0.274→0.274、range256 0.295→0.294 秒）。
- この単位は群 E の最後なので、work に release_stack を加えた。`scripts/check.sh --level work --base 97d7c81fca5c4b95f44e6ecd8ca90d1fb30c2386 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally,release_stack` に 11 の `--test`（`call_allocations` を含む）を付けて実行し、終了 0（外側の時間 401 秒、lib 1,926 件、release_stack 10 件）だった。
