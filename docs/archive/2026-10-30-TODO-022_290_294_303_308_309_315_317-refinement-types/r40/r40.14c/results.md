# R40.14c 引数の位置の if・match に期待の型を渡さない（処理系）

2026-11-20。担当は Claude Opus 5.5（サブエージェント）。作業木は `../Benitoite-r40`（枝 `m014/r40.all`）、B_WORK と開始時の HEAD は `76cb149172a6ce61ebc04f438bfd8f648c585dc6` である。git の書き込み操作は行っていない。

## 1. 変更したファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/generate.rs` | `mark_expected_argument_branch` が期待の型を渡す相手を match に限り、if・else if を外した。match でも、期待の型が引数のスロット（`ArgSlot`）を読むときは渡さない |
| `crates/benitoite/tests/refinement_domains.rs` | 新しい表の試験 `expected_branch_rows_follow_lean_entry`（23行）。既存の4行（"nested left facts check right operand"・"conjunction in else if"・"annotated binding and nested else if"・"call argument expects a refined match result"）のコメントに Lean の定義名と `#guard` を書いた |
| 本書 | 新規 |

標準のソース、Lean、property_library、解き手は変えていない。

## 2. 原因と修正

R40.14b の `generate::expr` は、式ごとに `mark_expected_argument_branch` を呼ぶ。呼び出しの引数の型付けの間は、`calls.rs` が引数の根の式の期待の型を `scoped_calls.expected_value_type` に置く。根が if・match なら `mark_expected_call` で期待の型を各枝の末尾と if・match のノードへ記録し、`expected_branch_block`・`expected_branch_result` が枝を期待の型で検査していた。引数の位置の if に期待の型が入る経路はこの一つだけである（`expected_value_type` を読むのは、他に `calls::range_call_info` とラムダの `expected_lambda_shape`、`scoped_calls` の関数の値の範囲であり、どれも if を扱わない）。

Lean の直接の呼び出し（`S/CheckInfer.lean` の `.call`）は、値でない引数を期待の型なしで推論して束縛するので、if の型は枝の合流になる。if・else if（`.ite`・`.elseIf`）は構文に結果型を持たない。そこで if を外し、引数の位置の if は R40.14b より前と同じく合流の型で引数の型と比べる（c06・c07 は E0474）。括弧に包んだ if も、`value_root` が括弧を外した根を記録し、内側の if で同じ関数が if を外すので渡らない。

match は、`.matchE` が結果型を構文に持ち、各腕をその型で検査する（`CheckInfer.lean` 637行の `.matchE b source arms`、腕は `b.shiftV 1 0` で検査）。R40-L.14g の (B 引数) は、照合の結果型を期待の型そのものにした入力で受理する。この対応が成り立つのは、期待の型が呼び出しの外の文脈で書ける型であるときに限る。`calls::bind_parameter_terms` は、前の引数が値の候補の項を持てばその項へ、持たなければ `ArgSlot` へ写す。`ArgSlot` は Lean の `.matchE` の結果型に書けないので、期待の型が `ArgSlot` を含むときは match にも渡さない（`context::arg_slot_calls_in_ty` が空のときだけ渡す）。受理を狭める側の条件であり、義務や事実は落とさない。

match の腕の末尾の if は、`mark_expected_call` が引き続き期待の型を渡す。Lean の `.matchE` の腕は結果型 `b` の下の `exprAs` で検査され、腕の末尾の if も `E_If` の `exprAs` で検査されるので、一致する。return・注釈付きの束縛の経路（`mark_expected_call` の直接の呼び出し、generate.rs の `return` と `bind`）は変えていない。

## 3. 各行と Lean の対応

出どころは `formal/Benitoite/Release/Refinement/Surface/ExpectedBranchEntryExamples.lean`（R40-L.14g。この作業木）と、取りまとめの補足による R40-L.16b（Lean の作業木 `../Benitoite-r40lean` のコミット `a13d3a0fa`、同じファイルの548〜555行の `#guard`）である。Lean のビルドは実行せず、定義と `#guard` を読んだ。

### 3.1 処理系の6行

| 試験の行 | Lean の定義・`#guard` | Lean | 処理系の期待 | 置き場所 |
|---|---|---|---|---|
| A if | `ifExprDef`・「(A if) 拒否（証明書なし）」「(A if) 受理（証明書あり）」 | 証明書付きで受理 | 受理 | 新しい表（property_library の "if expression" も受理のまま） |
| A else if | `elseIfExprDef`・「(A else if) …」 | 証明書付きで受理 | 受理 | 新しい表（property_library の "else if expression" も同じ） |
| annotated binding and nested else if | `annotatedElseIfDef ne`・「(B 束縛) 受理（証明書なし）」「(B 束縛) 受理（証明書あり）」 | 受理 | 受理 | `expected_branch_merges_preserve_checking_boundaries` |
| call argument expects a refined match result | `argumentMatchDef ne`・「(B 引数) 受理（証明書なし）」「(B 引数) 受理（証明書あり）」 | 受理 | 受理 | 同上 |
| nested left facts check right operand | `leftFactsDef`・「(C 左の事実) 拒否（証明書なし）」「(C 左の事実) 受理（証明書あり）」 | 証明書付きで受理 | 受理 | `list_at_calls_follow_lean_entry` |
| conjunction in else if | `andInElseIfDef`・R40-L.16b の後は「(C else if) 拒否（証明書なし）」「(C else if) 受理（証明書あり）」 | R40-L.16b の後、証明書付きで受理 | 受理 | 同上。コメントは「Lean は R40-L.16b の後、証明書付きで受理（処理系の交換の書き出しは証明書を載せない＝R50）」 |

"call argument expects a refined match result" の旧コメントは `inferExprsExpectedFuel` を根拠に挙げていたが、R40-L.14g 第5.2節のとおり同関数は文字列の埋め込みだけが使う。根拠を `.matchE` の結果型に直した。

### 3.2 探りと対照（新しい表 `expected_branch_rows_follow_lean_entry`）

| 試験の行 | Lean の定義・`#guard` | Lean | 処理系の期待 |
|---|---|---|---|
| A control false branch | `ifExprDef` の対照 `ifExprElseDef`・「(A 対照 偽の枝) 拒否」 | 拒否 | E0474 |
| c03 condition without facts | `ifNoFactDef`・「(A 対照 事実なし) c03 の拒否」 | 拒否 | E0474 |
| c02 match without facts | `matchNoFactDef`・「(A 対照 match) c02 の拒否」 | 拒否 | E0474 |
| B binding control plain list | `annotatedElseIfDef ints`・「(B 束縛 対照) xs: List[Integer] の拒否」 | 拒否 | E0474 |
| B argument control plain list | `argumentMatchDef ints`・「(B 引数 対照) xs: List[Integer] の拒否」 | 拒否 | E0474 |
| C control right operand first | `rightFirstDef`・「(C 対照 右だけ) …の拒否」 | 拒否 | E0474 |
| C control else if false branch | `andInElseIfFalseDef`・「(C 対照 else if の偽の枝) 拒否」 | 拒否 | E0474 |
| C else if without outer facts | `andInElseIfPlainDef`・「(C else if 事実なし) …受理（証明書あり）」 | 証明書付きで受理 | 受理 |
| C nested and in then branch | `andInThenDef`・R40-L.16b の後は「(C 入れ子) 拒否（証明書なし）」「(C 入れ子) 受理（証明書あり）」 | R40-L.16b の後、証明書付きで受理 | 受理（コメントは上と同じ形） |
| b16 unannotated comparison in and | `okAndDef`・「(D) 拒否（証明書なし）」「(D) 受理（証明書あり）」 | 証明書付きで受理 | 受理 |
| b16 control false branch | `okAndElseDef`・「(D 対照 偽の枝) 拒否」 | 拒否 | E0474 |
| b16 control plain Boolean | `okPlainDef`・「(D 対照 篩なし) bind ok: Boolean の拒否」 | 拒否 | E0474 |
| **c06 if at an argument** | `needNonnegDef`・`argIfDef`・「(E) c06 の拒否」 | 拒否（証明書の有無によらない） | **E0474**（R40.14b では受理。本単位で修正） |
| c06 control false branch | `argIfElseDef`・「(E 対照 偽の枝) 拒否」 | 拒否 | E0474 |
| c05 annotated binding before the argument | `argBoundDef`・「(E 束縛) 拒否（証明書なし）」「(E 束縛) 受理（証明書あり）」 | 証明書付きで受理 | 受理（注釈付きの束縛に置いてから渡す対照） |
| **c07 slot refinement if at an argument** | `need2Def`・`slotOkDef`・「(F) c07 の拒否」 | 拒否（証明書の有無によらない） | **E0474**（R40.14b では受理。本単位で修正） |
| c08 weaker condition | `slotWeakDef`・「(F 対照 条件が弱い) c08 の拒否」 | 拒否 | E0474 |
| c09 else zero | `slotZeroDef`・「(F 対照 else 0) c09 の拒否」 | 拒否 | E0474 |
| c11 wrong slot | `slotWrongNDef`・「(F 対照 n: 0) c11 の拒否」 | 拒否 | E0474 |
| c15 lambda return if | `lambdaDef id`・「(G 末尾) 拒否（証明書なし）」「(G 末尾) 受理（証明書あり）」（`.returnE` の形も「(G returnE) 受理（証明書あり）」） | 証明書付きで受理 | E0474（処理系が Lean より狭い。P1 の違反ではない。今の処理系の判断を固定し、コメントに明記した） |
| c15 control false branch | `lambdaElseDef`・「(G 対照 偽の枝) 拒否」 | 拒否 | E0474 |

新しい表は A if・A else if と上の21行の計23行で、受理の行（6行）と同じ表に拒否の行（17行）を置いた。修正前の generate.rs（`git show HEAD:…` を一時に置いて実行し、直後に戻した）では、この表が `expected branch Lean rows/c06 if at an argument: expected E0474` で失敗することを確かめた（表は最初の失敗で止まるので、c07 の修正前の失敗はこの方法では確かめていない。R40-L.14g 第4.4節の処理系の列は c07 を受理と記録している）。

### 3.3 Lean の行に無い探り（試験に入れていない）

`ArgSlot` の条件の影響を、CLI の `check` で次の入力に確かめた（試験には入れていない。Lean の `#guard` が無く、期待を Lean から書けないため）。

| 入力 | 結果（本単位の版） |
|---|---|
| `need2(n: m, k: match x < m with case true -> x case false -> m - 1 end match)` | 受理 |
| `need(k: match x >= 0 with case true -> x case false -> 0 end match)` | 受理 |
| `need2(n: m + 1, k: match x < m + 1 with case true -> x case false -> m end match)` | E0474（`ArgSlot` の条件を外しても E0474） |
| `need2(n: g(), k: match b with case true -> 0 case false -> 0 end match)`（`g() -> Integer{v \| 0 < v}`） | 受理（腕がリテラルなので、合流の義務の展開で通る） |
| 同じ形で一つの腕が `m` | E0474 |

`ArgSlot` の条件を外した版でも、上の入力の判断は変わらなかった。この条件は、Lean の `.matchE` の結果型に書けない期待の型を match へ渡さないための保守的な条件であり、受理を狭める側にだけ働く。前の2行（Boolean の比較で照合する match を引数に置く形）は R40.14b で受理へ変わった形であり、Lean の `.matchE` は対象の推論の型（比較の結果の篩）を腕の環境に置くので受理する見込みだが、Lean の実入口で確かめていない（申し送り）。

## 4. test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   型検査の公開の入口が、Lean の実入口 `checkProgramAccepted` の R40-L.14g（と R40-L.16b）の判断と一致する契約を守る。特に、呼び出しの引数の位置の if を期待の型で検査せず（c06・c07 の拒否）、注釈付きの束縛に置いてから渡す形（c05）と、結果型を持つ match の引数（(B 引数)）は受理する境界を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   引数の位置の if・else if へ期待の型を再び渡すと c06・c07 の行が受理になって失敗する（修正前の版で c06 の失敗を確認した）。期待の型を注釈付きの束縛・return から外すと A if・c05・(B 束縛) の受理の行が失敗する。枝の義務や条件の事実を落とすと対照の拒否の行が通って失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
   既存の表に引数の位置の if の行が無く、R40.14b の受理の広がりを捕まえなかった。新しい表は既存の `run_rows` と `check` を使い、R40-L.14g の一つのモジュールの行を一つの表にまとめた。既存の4行は重ねて写さず、コメントだけを直した。A if・A else if は property_library の2行と同じ本体だが、property_library の行は Property の import を伴う生成器の形の表であり、R40-L.14g の行を一か所で照合できるよう、依頼に従って import の無い字面で写した。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**
   要しない。公開の `pipeline::check_files` を使う。

既存の試験は削除・ignore していない。新しい試験は深い入れ子・長い列を含まず、`--exact` の実行で1.69秒であり、長い試験には当たらない。

## 5. 検査の記録

`<B_WORK>` は `76cb149172a6ce61ebc04f438bfd8f648c585dc6`（`git rev-parse HEAD` の出力）。dry-run は fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally の7単位を選んだ。

```sh
scripts/check.sh --level work --base <B_WORK> --dry-run
scripts/check.sh --level work --base <B_WORK> \
  --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally \
  --test refinement_domains --test property_library --test desugar_export --test golden
```

後者は外側の時間 206.85秒、終了1。fmt・lint_default（clippy の lib・tests・examples）・lib_default は成功し、tests_related の最初のターゲット desugar_export で止まった（後続の tests_related の残りと source_rules・skill_generated・spec_tally は、この入口では未実行）。残りを次で実行した。

```sh
cargo test -p benitoite --no-fail-fast --test refinement_domains --test property_library --test golden
scripts/check.sh --level work --base <B_WORK> --only fmt,source_rules,skill_generated,spec_tally
cargo build -p benitoite
```

| 対象 | 結果 |
|---|---|
| fmt | 成功（二度目も成功。途中でコメントだけを直した後の確認を含む） |
| lint_default（clippy） | 成功 |
| lib_default | `test result: ok. 2125 passed; 0 failed; 33 ignored; 0 measured; 0 filtered out; finished in 119.03s`（この環境では HTTP の6件も成功した） |
| desugar_export | `test result: FAILED. 69 passed; 1 failed; 1 ignored`。失敗は `export_corpus_sample_with_refined_stdlib`（`exchange.rs:1145` の `invalid refinement mapping: MappingError("unknown refinement call")`）。**本単位の変更の前から落ちる**: generate.rs を B_WORK の版に戻して `--exact` で実行しても同じ panic で失敗した（`0 passed; 1 failed`）。本単位の変更による失敗ではない |
| refinement_domains | `test result: ok. 79 passed; 0 failed; 0 ignored; … finished in 13.90s` |
| property_library | `test result: ok. 21 passed; 0 failed; 2 ignored; … finished in 8.79s` |
| golden | `test result: ok. 2 passed; 0 failed; 0 ignored; … finished in 88.10s`（network の入力も成功） |
| 上の3ターゲット | 外側の時間 118.44秒、終了0 |
| source_rules・skill_generated・spec_tally | 終了0、`Unfilled first-release acceptance conditions (未記入)` は `none`、`selected checks passed`（5.43秒） |
| build | `cargo build -p benitoite`、終了0、`Finished dev profile … in 5.26s` |

### 完全名の存在と成功

```sh
cargo test -p benitoite --test refinement_domains -- --list
```

```text
expected_branch_merges_keep_nonempty_type_arguments: test
expected_branch_merges_preserve_checking_boundaries: test
expected_branch_rows_follow_lean_entry: test
list_at_calls_follow_lean_entry: test
```

```sh
cargo test -p benitoite --test refinement_domains -- --exact expected_branch_rows_follow_lean_entry
cargo test -p benitoite --test refinement_domains -- --exact expected_branch_merges_preserve_checking_boundaries
cargo test -p benitoite --test refinement_domains -- --exact list_at_calls_follow_lean_entry
```

```text
test expected_branch_rows_follow_lean_entry ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 78 filtered out; finished in 1.69s
test expected_branch_merges_preserve_checking_boundaries ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 78 filtered out; finished in 0.68s
test list_at_calls_follow_lean_entry ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 78 filtered out; finished in 1.57s
```

20分を超えたコマンドは無い。長い検査、Lean のビルド、形式化の比較、release_stack は実行していない。

## 6. 共通の指示10の grep

```sh
git diff 76cb149172a6ce61ebc04f438bfd8f648c585dc6 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力は0行（grep の終了状態1）。`git diff --check` は終了0。本番のコードの差分は generate.rs の1関数（追加11行・削除3行のうち大半はコメント）である。

## 7. 申し送り

- desugar_export の `export_corpus_sample_with_refined_stdlib` は B_WORK（`76cb14917`）の時点で既に落ちる（`MappingError("unknown refinement call")`）。合わせた版（群 B〜D・F・X）のどれかの取り込みの組み合わせで起きたと見られる。本単位では原因を調べていない。
- c15（ラムダの return の if）は処理系が Lean より狭い。表は今の E0474 を固定し、コメントに明記した。広げるなら別の単位で、行の期待を受理へ変える。
- Boolean の比較で照合する match を引数の位置に置く形（第3.3節の前の2行）は処理系が受理するが、Lean の実入口の行が無い。(B 引数) と同じ `.matchE` の規則で受理する見込みだが、Lean の探りに加えることを勧める。
- `ArgSlot` を読む期待の型を match へ渡さない条件は、手元の探りで判断の差を生まなかった。差の出る入力と Lean の行が無いので、試験の行は置いていない。
- "conjunction in else if" と (C 入れ子) は、R40-L.16b の後の Lean が証明書付きで受理する。処理系の交換の書き出しは証明書を載せないので、交換の書き出しでの照合は R50 に残る。
- ディスクの空きは作業の途中で 29GiB（`df -h /`）だった。
