# R40.14b 篩付きの型を返す if・match の合流

2026-11-20。枝は `m014/r40.b2`、B_WORK と開始時の HEAD は `e930fc35047c3347f791e3f40b53c1bbdd32fb76` である。git の書き込み操作は行っていない。

## 1. 変更したファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/generate.rs` | 確定した篩付きの期待型を if・match の枝へ伝え、枝から期待型へ直接 Flow と篩の義務を作る。条件の事実を持つ文脈で if の枝を検査する |
| `crates/benitoite/tests/refinement_domains.rs` | Lean 第7.2節の9行と、期待型の適用範囲・逆変の拒否・R40-L.14p refined-b の診断位置を確かめる2件の表の試験 |
| `crates/benitoite/tests/property_library.rs` | 既存の if 式・else if 式の狭さの期待2行を、Lean の枝ごとの期待型の検査に従い受理へ変更 |
| 本書 | 原因、対応表、検査の結果、申し送り |

標準のソース、解き手、Lean、signatures.md は変更していない。既存の `property_library::refined_generator_shapes_typecheck` の狭さの期待2行だけを、後述の Lean の根拠により受理へ変更した。

## 2. 原因と修正の範囲

修正前の `generate::if_expr` と `match_expr` は、常に新しい合流の型変数を作り、各枝からその変数への Flow を作っていた。`mark_expected_call` は `return` と注釈付き束縛の期待型を直接の呼び出しと括弧へ記録するが、if・match の枝へは伝えていなかった。呼び出しの引数の期待型は `calls::evaluate_arguments` の `scoped_calls.expected_value_type` に別に保持される。

合流を決める `refine_ctx::join_pair` は、同じ型、一方向の部分型関係、逆向きの部分型関係、篩を除いた共通の芯の順に候補を選ぶ。篩の無い型と篩付きの型を合流すると、篩付きの型から篩の無い型への部分型関係があるため、篩の無い側を選ぶ。どちらの含意も成立しない場合も、芯が同じなら芯を選ぶ。今回の失敗は、型引数の篩を厳しい構造の等号で比べて E0401 にする失敗ではない。空の構成子の未固定の型引数に篩を確定する期待が伝わらず、合流の層を決めた後に、その枝から非空の篩への義務が E0474 になる。

既存の `Body::expand_join_obligations` は、解いた後で、期待型への義務を各出どころへの義務に展開する。この双方向の検査の経路は存在するが、構成子の型引数の層を選ぶ段階に期待型を戻すものではない。このため義務の展開だけでは今回の空の枝を救えない。

修正では、篩を含み、未解決の型変数を含まない期待型がある位置で、枝の末尾と構成子の呼び出しへ期待型を記録する。if・match の結果型にはその期待型を使う。`push_join` は結果が合流の型変数の場合だけ記録するので、この位置では推論の合流を挟まず、各枝を同じ期待型へ流す。if の各枝の Flow と義務は、条件の事実を積んだ文脈の中で作る。途中の文、条件式、照合対象へ期待型は渡さない。`return`、注釈付き束縛、宣言された関数の引数を同じ入口へ接続した。

期待型の無い位置、未確定の期待型、篩の無い期待型、型の範囲添字に Top 以外の制約を含む期待型、層の決定を行わない標準本体は従来の経路のままである。標準本体の検査を外したり、到達可能性の外へ移したりはしていない。標準本体にも結果の篩型を直接採る試行では総称の List の比較に E0401 が出たため、既存の標準本体の経路を保った。

`expr`・`if_expr`・`match_expr` の局所と欄は増やしていない。期待型の複製、枝の義務の作成、引数の期待型との接続は `#[inline(never)]` の補助へ出した。期待型を伝える走査は `Vec` と else if のループで行い、元の括弧の再帰も除いた。

明示の範囲を持つ期待型まで先渡しする最初の試行では、既存の `typeck::tests::refine_check::join_of_ranges_and_refinements_does_not_accept_wrong_annotations` が失敗した。強すぎる篩の行は E0474 で拒否したが、狭い範囲の行は、期待した E0401 でなく Scope の E0519 で拒否した。注釈の `/data/a` が先に Scope の呼び出しへ渡り、`/data/b` の検査を先に断ったためである。`expected_branch_keeps_ranges` で型の範囲を明示の積み重ねで調べ、Top 以外の範囲を含む期待型は元の合流へ戻した。範囲と篩の合流の既存試験は変更せず、同じ拒否を確認する。

### J-R40-23 とパイプの穴との関係

J-R40-23 案 (d) は、未固定の型引数が生成される型の負・不変の位置に現れる場合の既定化である。`solve/layers.rs` の `non_positive_result_arguments` と `mark_default_arguments` が対象を選び、`default_base` の類は基の型を採る。固定の篩が流れ込む類は `annotated` として既定化の対象から外れる。Option・Result の今回の要素型は正の位置であり、問題の原因は (d) の負の位置への既定化そのものではない。

R40.14 の直しは、その場でパイプから適用する穴の部分適用を負の位置に数えず、同じ層への `CallArg { index: 0 }` の Flow を循環の辺として数えない例外である。後で使う部分適用は (d) のままである。本単位では、この例外も既定化も変更していない。期待型を持つ枝に元からの Flow を作ることで既存の層の決定を使い、値の出どころと篩の義務を残す。負の位置でスロットを読む関数型の拒否も追加の表で確認した。

## 3. Lean の実入口との対応

出どころは [R40-L.18g 第7.2節](../r40-l.18g/results.md#72-nonemptylist-の値の分岐の合流) と、この作業木の `formal/Benitoite/Release/Refinement/Surface/DependentValueMergeEntryExamples.lean` である。表のラベルは同ファイルの `#guard dependent_merge%` の文字列を指す。各入力は `CheckAccept.checkProgramAccepted` を通る。Lean のビルド・再評価は実施せず、既存の定義と判断の記録を読んだ。

| 試験の行 | Lean の定義・#guard のラベル | Lean | 処理系 |
|---|---|---|---|
| if Option | `optionIfDef ne ne` / `(2 if Option)` | 受理（証明書なし・あり） | 受理 |
| match Result | `resultMatchDef ne ne` / `(2 match Result)` | 受理（証明書なし・あり） | 受理 |
| match Option | `optionMatchDef ne ne` / `(2 match Option)` | 受理（証明書なし） | 受理 |
| if Result | `resultIfDef ne ne` / `(2 if Result)` | 受理（証明書なし） | 受理 |
| direct Some | `optionDirectDef ne ne` / `(2 直接)` | 受理 | 受理 |
| plain input if | `optionIfDef ints ne` / `(2 対照 if)` | 義務で拒否 | E0474 |
| plain input match | `resultMatchDef ints ne` / `(2 対照 match)` | 義務で拒否 | E0474 |
| plain result if | `optionIfDef ints ints` / `(2 対照 篩なし if)` | 受理 | 受理 |
| plain result match | `resultMatchDef ints ints` / `(2 対照 篩なし match)` | 受理 | 受理 |

この9行は `expected_branch_merges_keep_nonempty_type_arguments` に置き、各行のコメントに定義名と `#guard` のラベルを書いた。引数の `ne` は `NonEmptyList.NonEmptyList[Integer]`、`ints` は `List[Integer]` である。修正前に同試験を実行し、最初の if Option が E0474 になることを確認した。期待型を構成子の呼び出しへ記録するだけの試行でも同じ失敗を確認した。

追加の `expected_branch_merges_preserve_checking_boundaries` は、次を確かめる。以下の判断は各行のコメントに挙げた既存の Lean の規則から書いたものであり、新しい Lean の `#guard` を実行したとの主張ではない。

| 行 | 根拠 | 処理系 |
|---|---|---|
| annotated binding and nested else if | `B_Bind` / `E_ElseIf.exprAs` | 受理 |
| call argument expects a refined match result | `inferExprsExpectedFuel` / `E_Match` | 受理 |
| unannotated if still loses its refinement | 期待型の無い `B_Bind` の `joinType` | E0474（従来の合流） |
| unannotated match still loses its refinement | 同上 | E0474（従来の合流） |
| expected merge rejects a weaker callback precondition | `E_CallDirectValues` / `Ty.rawBind.fn` / `LeQ` の逆変。引数の篩が元の `n` を読む関数を、`v < n + 1` まで引数を許す位置に渡せない | E0474 |
| R40-L.14p refined-b | `E_Match` / `NonEmptyListEntryExamples.outerMatchDef false` | Error の腕は受理、Ok の腕は E0474 |

### 既存の Property の試験の期待の更新

`property_library::refined_generator_shapes_typecheck` は、既存のコメントでも Lean が枝へ期待型を渡せると説明していた2行を、処理系の狭さとして E0474 の期待にしていた。今回の修正で受理するため、最初の全件実行では `if expression` が「期待1件、実際0件」で失敗した。入力を変えず、この2行だけを受理へ変更した。

| 行 | 以前 | 更新後 | Lean の根拠 |
|---|---|---|---|
| if expression | `RejectAt(E0474, function expression の x)` | `Accept` | `CheckInfer.lean` の `.ite` の `exprAs`（`E_If`、619行）。`coerceBlock` は条件の真の事実の下で `x` を期待する非負の型へ合わせる。期待型を枝へ渡す経路は `DependentValueMergeEntryExamples` の `(2 if Option)` と共通である |
| else if expression | 同上 | `Accept` | 同ファイルの `.elseIf` の `exprAs`（`E_ElseIf`、629行）。同じ経路は `AndConditionEntryExamples` の `(i else if) 受理（証明書あり）`（`atAndElseIfDef`）にも使われる |

この2入力に対応する新しい Lean の実入口を実行したわけではない。既存の Lean の規則と実入口の行を読み、条件が真なら `0 <= x`、他の全ての枝は0であることから期待を決めた。早い return の後の否定の事実の拒否、Shrinker の不変な位置の拒否はそのまま残す。新規の表に一度置いた同種の単純な条件の受理行は、この既存の行へ集約し、重ねて維持しない。

### R40-L.14p の別の所見

読むだけの作業木 `../Benitoite-r40leanx` の同じ改造の `r40/r40-l.14p/results.md` 第6節と `probe/refined-b.bnt` を確認し、後者の入力を試験へ写した。

```benitoite
function refined(values: List[Integer]) -> Result[List[Integer]{v | 0 < List.length(v)}, String]
  return match values with
    case [] -> Result.Error("empty")
    case [first, ..rest] -> Result.Ok(values)
  end match
end function
```

Error の腕の E0474 は解消した。関数全体は拒否を保つ。Ok が包む外側の `values` は照合対象のスロットと同一視しないため、非空の事実を持たない。試験では、エラーが1件以上あり、全件が通常の検査の E0474 で、全件の位置が `Result.Ok(values)` 以降であることを確認した。関数全体の期待は拒否とした。

## 4. test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   型検査の公開の入口が、Lean の実入口で受理する4形を受理し、篩の無い引数から非空を要求する対照を E0474 で拒否する契約を守る。追加の表は、期待型の適用範囲、枝の事実、逆変の検査、Error の腕の診断の解消を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   未固定の空の構成子の型引数を通常の合流で先に基へ落とすと受理の行が失敗する。枝の義務を省くと拒否の行が通って失敗する。期待型を注釈の無い束縛へ漏らすと2行の拒否が失敗し、条件の事実の外で義務を作ると条件の行が失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
   既存の `o142_nonempty_list_is_usable` は、直接の構成子と標準の関数の結果・通常の照合を扱い、空の構成子と篩付きの要素を包む構成子の合流4形を持たない。追加は既存の `run_rows` と `check` を使う表とし、内部の解き手に同じ試験は加えていない。修正前の失敗は E0474 で確認した。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**
   要しない。公開の `pipeline::check_files` を使い、本番の公開範囲・フラグ・注入の引数は追加していない。

既存の試験は削除せず、ignore と入力の大きさは変えていない。if 式・else if 式の狭さの期待2行だけは、依頼の指示に従い、前述の Lean の根拠で受理へ変更した。深い入れ子と長い列の試験は追加していない。新規2件の最終の完全名による実行はそれぞれ2.05秒・0.87秒であり、10秒を超える長い試験には該当しない。

## 5. 検査の記録

### コマンドの割り当てと途中の停止

`<B_WORK>` は上記の完全 ID である。自動の dry-run は、変更が2ファイルの時点と結果の記録を加えた3ファイルの時点で実行し、どちらも次の7単位を選んだ。固定集合に足す別の単位は無かった。tests_related の対象は checks.md 第2節の固定集合へ依頼の `property_library` を足した13ターゲットとした。

```sh
scripts/check.sh --level work --base <B_WORK> --dry-run
scripts/check.sh --level work --base <B_WORK> \
  --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally \
  --test refinement_domains --test runtime_builtins --test golden \
  --test stdlib_doc_examples --test skill_docs --test skill_examples \
  --test declarations --test desugar_export --test coverage_export \
  --test checked_args --test named_arguments --test random_programs --test property_library
```

| 試行 | 実行済み | 停止と未実行 |
|---|---|---|
| 初回、9.50秒、終了1 | fmt、lint_default | enum の `_ => {}` に `clippy::wildcard_enum_match_arm`。列挙を戻して修正。lib_default、tests_related、source_rules、skill_generated、spec_tally は未実行 |
| 次、147.80秒、終了1 | fmt、lint_default、lib_default 全件（2111成功・7失敗・既存の33 ignore） | 型の範囲添字の診断の変化1件と既知の HTTP 6件。範囲の期待型の適用条件を修正。後続の4単位は未実行 |
| 本番コードの最終版、197.47秒、終了1 | fmt、lint_default、lib_default 全件（2112成功・6失敗・既存の33 ignore） | 既知の HTTP 6件だけ。tests_related、source_rules、skill_generated、spec_tally はこの入口では未実行なので、次のコマンドで続けた |

未実行の統合試験は、失敗するターゲットがあっても残りを実行する `--no-fail-fast` で一度全件を走らせた（237.56秒、終了101）。

```sh
cargo test -p benitoite --no-fail-fast \
  --test refinement_domains --test runtime_builtins --test golden \
  --test stdlib_doc_examples --test skill_docs --test skill_examples \
  --test declarations --test desugar_export --test coverage_export \
  --test checked_args --test named_arguments --test random_programs --test property_library
scripts/check.sh --level work --base <B_WORK> --only source_rules,skill_generated,spec_tally
```

後者は1.74秒、終了0。source_rules の2項目、生成 Skill の一致、仕様集計の自己検査と集計を実行した。出力は `self-test passed (6 runner marker(s), ...)`、`Unfilled first-release acceptance conditions (未記入): none`、`selected checks passed` である。仕様集計が列挙する未参照の節を失敗として扱う指定は追加していない。標準のソースは変えておらず、生成 Skill に差分は無い。

Property の既存の狭さの期待を更新し、新規の単純な条件の受理行をそこへ集約した後は、本番コードを変えていない。古くなった fmt、tests を含む clippy、変更した2ターゲットだけを次で再確認した。lib 全件と他のターゲットの結果は、同じ本番コードの結果を用いる。

```sh
scripts/check.sh --level work --base <B_WORK> --only fmt,lint_default,tests_related \
  --test refinement_domains --test property_library
```

この再確認は35.72秒、終了0、`selected checks passed` であった。

### 全件の集計

| 対象 | 結果 |
|---|---|
| lib_default | `test result: FAILED. 2112 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 179.52s`。失敗6件は下記の sandbox の制約 |
| refinement_domains | `test result: ok. 68 passed; 0 failed; 0 ignored; ... finished in 10.62s` |
| property_library | `test result: ok. 16 passed; 0 failed; 2 ignored; ... finished in 8.07s`。初回は15成功・1失敗・既存の2 ignore |
| desugar_export | `test result: ok. 68 passed; 0 failed; 1 ignored; ... finished in 16.56s` |
| golden | 845入力を全件実行。`testdata_components_match_their_text` 成功、`golden_suite` は network の10入力だけ失敗。Rust の結果は1成功・1失敗（67.47秒） |
| checked_args | 11成功、0失敗（11.22秒） |
| coverage_export | 3成功、0失敗、既存の1 ignore（1.09秒） |
| declarations | 36成功、0失敗、既存の1 ignore（23.64秒） |
| named_arguments | 22成功、0失敗（3.19秒） |
| random_programs | 7成功、0失敗（58.65秒） |
| runtime_builtins | 35成功、0失敗（5.78秒） |
| skill_docs | 8成功、0失敗（0.10秒） |
| skill_examples | 3成功・1失敗。手書きの文書の63例のうち、`idioms.md:505` の HTTP サーバの1例だけ、ソケットの権限で失敗（3.61秒） |
| stdlib_doc_examples | 1成功、0失敗（1.56秒） |
| build | `cargo build -p benitoite`、終了0。`Finished dev profile ... in 8.64s`（最終の本番コードで実行） |
| fmt、clippy | 最終の再確認も終了0。clippy は lib・tests・examples の既定構成を対象とする |
| source_rules、skill_generated、spec_tally | 全て終了0、生成物に差分なし |

### sandbox の制約による失敗

lib の6件はいずれも `Operation not permitted (os error 1)` / `PermissionDenied` である。試験を外したり、ignore を加えたりはしていない。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

golden の差分の入力名を集めると次の10入力だけであり、全て network である。Direct・Request の両方式のソケットの操作が失敗した。

```text
testdata/network/address-in-use.bnt
testdata/network/redirect.bnt
testdata/network/respond-twice.bnt
testdata/network/routes-and-post.bnt
testdata/network/status-above-range.bnt
testdata/network/status-below-range.bnt
testdata/network/status-informational.bnt
testdata/network/todo194-json-parse-server.bnt
testdata/network/todo198-cancelled-accept-reregisters.bnt
testdata/network/unanswered-exchange.bnt
```

加えて、`skill_examples::code_examples_in_hand_written_documents_behave_as_written` は、`idioms.md:505` の `Http.listen(host: "127.0.0.1", port: 0)` が同じ `Operation not permitted` で停止した。これは共通の指示12の列挙には無いが、出力で同じソケット権限の制約と確認できた失敗である。他の62例は成功している。通常の型検査や実行の退行と混ぜない。

### 完全名の存在と成功

存在は次のコマンドで確かめた（いずれも終了0）。

```sh
cargo test -p benitoite --test refinement_domains -- --list
cargo test -p benitoite --lib -- --list
```

出力の該当行:

```text
expected_branch_merges_keep_nonempty_type_arguments: test
expected_branch_merges_preserve_checking_boundaries: test
typeck::tests::refine_check::join_of_ranges_and_refinements_does_not_accept_wrong_annotations: test
```

成功は次をそれぞれ実行した。

```sh
cargo test -p benitoite --test refinement_domains -- --exact expected_branch_merges_keep_nonempty_type_arguments
cargo test -p benitoite --test refinement_domains -- --exact expected_branch_merges_preserve_checking_boundaries
cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::join_of_ranges_and_refinements_does_not_accept_wrong_annotations
```

実際の出力:

```text
test expected_branch_merges_keep_nonempty_type_arguments ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 2.05s

test expected_branch_merges_preserve_checking_boundaries ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.87s

test typeck::tests::refine_check::join_of_ranges_and_refinements_does_not_accept_wrong_annotations ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2150 filtered out; finished in 0.23s
```

Property の変更した試験も、存在と成功を別に確かめた。

```sh
cargo test -p benitoite --test property_library -- --list
cargo test -p benitoite --test property_library -- --exact refined_generator_shapes_typecheck
```

```text
refined_generator_shapes_typecheck: test

test refined_generator_shapes_typecheck ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 17 filtered out; finished in 4.04s
```

どちらも終了0である。

作業末の検査はコマンドごとに20分の上限を設定し、20分に達したものは無かった。長い ignored の検査、Lean のビルド、形式化の比較、release_stack は実施していない。

## 6. 共通の指示10の grep と差分のレビュー

```sh
git diff e930fc35047c3347f791e3f40b53c1bbdd32fb76 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力は0行、grep の終了状態は1（該当なし）であった。本番のコードに義務や事実を落とす該当行は加えていない。`git diff --check` は終了0であった。本番のコードは追加166行・削除32行（差し引き134行増）、試験は `refinement_domains.rs` が追加152行、`property_library.rs` が追加6行・削除4行である。

## 7. 申し送り

- 受理4形と対照2形は、既存の Lean の実入口の判断と一致した。解き手と Lean の規則を変更する必要は無かった。
- R40-L.14p refined-b の Error の腕は解消したが、外側の `values` を使う Ok の腕は J-R40-12 案 B の境界を保つ。関数全体を受理する変更は本単位の対象外である。
- 型の範囲添字に Top 以外の制約を含む期待型、未確定の期待型、層の決定を行わない標準本体は従来の検査経路を保つ。期待型の無い位置の合流と、後で使う穴の部分適用の既定化も保つ。
- ソケットが使える環境で lib の HTTP 6件、golden の network 10入力、手書きの Skill の HTTP の実行例1件を確認する必要が残る。これらは sandbox の制約として記録し、試験を外していない。
- Lean のビルド、長い検査、release_stack、形式化の全比較は実施していない。設計書への反映と段の取りまとめの検査は既存の割り当てに委ねる。
