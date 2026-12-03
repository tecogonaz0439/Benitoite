# R40.15b and の条件の事実を真の枝へ渡す（処理系）

2026-11-20。作業枝は `m014/r40.b2`、基準 B_WORK は `09635f3fa4c961a5d8e77f3f6decac57ad994283` である。git の書き込み操作はしていない。非公開の `private/AGENTS.md` はこの作業木に無かった。

## 1. 変更の範囲と根拠

`if`・`else if`・else のない `if` の条件の式そのものが `and`（括弧を含む）のとき、左辺の真の事実を加えてから右辺を検査し、真の枝へ両辺の事実を左から順に加える。左右の入れ子も同じ順に辿る。偽の枝・枝の後の文へ事実を残さない。`or`・`not`・match の guard・条件の位置にない連言は従来の入口を使う。通常の連言の型は Boolean のままである。

根拠は plan.md の2026-11-20の設計者の決定と、Lean の作業木のコミット `c8104bd4c162c64771d969efe5276a482309b3d7` の次のファイルである。`git -C ../Benitoite-r40lean show c8104bd4c:<path>` で、R40-L.16 の申し送り、`CheckInfer.lean` の `condAs`・`condition`・`.and`、01-12「演算子」の二段落を読んだ。この作業木の例も読み、Lean のビルドは実行していない。

- `formal/Benitoite/Release/Refinement/Surface/AndConditionEntryExamples.lean`
- `formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean`
- `docs/design/01-spec/01-12-core-calculus.md`
- `r40/r40-l.16/results.md`（改造からの相対パス）

同例の `standardDecl` は `PublicNames.safeEntries` の合成側と `FunctionNames.publicTarget` の精密側から標準の宣言を引く。`declMatches` の #guard は `List.at` の宣言を `InternalContracts.safeGet` の依存列と照合し、各受理・拒否の #guard は `entry` から `CheckAccept.checkProgramAccepted` を呼ぶ。核の導出だけを受理の根拠にはしていない。

値でない呼び出しを比較の右辺に置く形は拒否する。`generate.rs` の `defer_binary_relation` は両辺が値の候補を持つときだけ演算子の層を遅延登録し、`refine_ctx` と `context.rs` の事実の確定は呼び出しのスロットを閉じた型を読む。今回もその入口を通す。R40.17 の `calls.rs::predicate_callee` は直接の Float 判定の結果へ同値の篩を付ける入口であり、その結果も既存の `push_branch_fact` から使う。比較や呼び出しの精密な型を作る規則を追加・変更していない。

## 2. 変えたファイル

処理系のパスは `crates/benitoite/` からの相対パスである。

| ファイル | 変更 |
|---|---|
| `src/typeck/generate.rs` | `if_condition` は括弧と連言を明示の `Vec` で辿り、左辺の真の事実の下で右辺を検査する。`push_if_true_facts` は葉の型を既存の `push_branch_fact` へ順に渡す。`finish_expr` は式の型・位置・効果の記録を共有する |
| `src/typeck/text.rs` | 検査済みの条件の型が表に無い場合の内部診断の文を追加 |
| `tests/refinement_domains.rs` | `list_at_calls_follow_lean_entry` の局所長さとの連言を受理へ変更し、条件の形と境界の対照を追加。`and_condition_boundaries_follow_lean_entry` に or・逆変の表を追加 |
| `tests/property_library.rs` | `refined_generator_shapes_typecheck` の “conjunction condition” を R40-L.16 (iv) に従って受理へ変更 |
| `r40/r40.15b/results.md`（本書） | 根拠、各行の対応、検査、申し送りを記録 |

`if_expr` と通常の式の再帰に局所変数・構造体の欄を増やしていない。新しい走査は明示の積み重ねで行う。条件の葉の型が無い場合は内部診断を出し、そのプログラムを受理しない。失敗を既定の事実へ落として続ける形は加えていない。

## 3. 各行と Lean の対応

下表の `A` は `AndConditionEntryExamples`（R40-L.16）、`S` は `SafeGetEntryExamples`（R40-L.15g）を表す。表の #guard の文言は `#guard and_cond%` 又は `#guard safe_get%` のラベルである。受理は証明書付きの `accepted true` を正とする。ただし (v 対照) は証明書なしでも受理する。今回の拒否行の診断は E0474 とした。

### 3.1 `refinement_domains::list_at_calls_follow_lean_entry`

| 処理系の行 | Lean の定義・#guard 又は規則 | 結果 |
|---|---|---|
| nested bound | A `atNestedBoundDef`、(i 入れ子) 受理（証明書あり） | 受理 |
| conjunction | A `atAndCallDef`、(i 呼び出し) 拒否（証明書あり・なし） | E0474 |
| bound conjunction | A `atAndBoundDef`、(i) 受理（証明書あり） | 受理へ変更 |
| parenthesized conjunction | A `atAndParenDef`、(i 括弧) 受理（証明書あり） | 受理 |
| left nested conjunction | A `atAndLeftDef`、(i 左の入れ子) 受理（証明書あり） | 受理 |
| right nested conjunction | A `atAndRightDef`、(i 右の入れ子) 受理（証明書あり） | 受理 |
| nested left facts check right operand | `CheckInfer .and` は左辺の `condAs` の真の事実の下で右辺を再推論する。右辺の `List.at` の添字を検査できる | 受理 |
| conjunction before else if | A `atAndElseIfDef`、(i else if) 受理（証明書あり） | 受理 |
| conjunction in else if | `CheckInfer.condition` を `.elseIf` の後の `.ite` にも適用する。同じ `boundAnd` と `boundAt` をその真の枝に置く | 受理 |
| conjunction false branch | A `atAndElseDef`、(ii) 偽の枝の拒否 | E0474 |
| conjunction both branches | A `atAndBothDef`、(ii 片側) 偽の枝の拒否 | E0474 |
| bound boolean loses conjunction facts | `CheckInfer .and` の通常の型は Boolean。束縛は `condAs` を使わない | E0474 |
| not does not expose conjunction facts | `CheckInfer .not` は `condAs` を使わず Boolean を返す | E0474 |
| guard does not expose conjunction facts | `inferArmsFuel` は guard の `condAs` を使わない | E0474 |
| nested direct length | S `atNestedDef`、(a 入れ子) 拒否 | E0474（維持） |
| unchecked | S `atUncheckedDef` | E0474（維持） |
| lower only | S `atLowerOnlyDef` | E0474（維持） |
| negative | S `atNegativeDef` | E0474（維持） |
| checked negative | S `atNegativeCheckedDef` | E0474（維持） |
| conjunction statement | A `atAndStatementDef`、(i 文) 受理（証明書あり） | 受理 |
| statements | S `atStatementDef` | 受理（維持） |
| plain function control | S `contraPlainDef`・`takeDef`・`plainDef` | 受理（維持） |
| contravariant index | S `contraDef`・`takeDef`。checks.md 第10節の行10 | E0474（維持） |

### 3.2 `refinement_domains::and_condition_boundaries_follow_lean_entry`

| 処理系の行 | A の定義・#guard | 結果 |
|---|---|---|
| or true branch | `nonnegOrDef`、(iii) or の真の枝の拒否 | E0474 |
| and true branch | `nonnegAndDef`、(iii 対照) and の真の枝の受理（証明書あり） | 受理 |
| or false branch | `nonnegOrElseDef`、(iii 対照) or の偽の枝の拒否 | E0474 |
| contravariant in and | `contraAndDef`・`takeDef`、(v) List.at を篩の無い関数型の位置へ渡す形の拒否 | E0474 |
| plain function in and | `contraAndPlainDef`・`takeDef`・`plainDef`、(v 対照) 篩の無い関数の値の受理（証明書なし） | 受理 |

### 3.3 `property_library::refined_generator_shapes_typecheck`

“conjunction condition” は A の `conjunctionDef`、#guard「(iv) 受理（証明書あり）」と同じ引数・結果の篩・本体である。期待を `RejectAt(E0474, …)` から `Accept` へ変えた。期待を変えた既存の行はこれと `bound conjunction` の2行であり、どちらも設計者が明示した受理の変更である。

コピーした例のコメントには A の #guard のラベルを付けた。追加した境界の探りで A に同一の #guard が無いものには、その判断を定める `CheckInfer` の分岐名を書いた。

## 4. test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   `pipeline::check_files` が返す受理・拒否と診断を境界とし、条件の位置の and だけが両辺の真の事実を使えること、J-R40-22 と逆変の拒否が保たれることを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
   左辺だけを加える、入れ子・括弧・else if・ifOnly の一部で事実を落とす、右辺の検査前には左辺の事実を加えない、偽の枝・束縛・guard まで事実を広げる、直接の呼び出しの比較や引数の逆変を受理する変更を検出する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
   旧 `List.at` の表は連言を拒否する期待であり、括弧・左右の入れ子・else if・偽の枝の対照を持っていなかった。同じ表と `run_rows` を使って拡張した。or と逆変の対照は同じ引数・関数の準備を表で共有する。property_library は既存の行の期待を設計の変更へ合わせ、同じ試験を別の層へ追加していない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**
   要しない。既存の公開入口と標準の宣言をそのまま使う。

新しい単独の試験は表を一つ追加しただけであり、テストダブルや本番の公開範囲の変更はない。試験を削除・ignore 化していない。追加した2表の完全名の実行はそれぞれ1.67秒・0.59秒で、深い入力・長いリストを加えていないため、長い試験への分類や gc-stress 用の大きさの調整は不要である。property_library の変更先の試験は既存の全体で13.17秒であり、追加した処理ではない。

## 5. 検査

各 cargo・検査台本のコマンドには20分の時間制限を設けた。20分を超えたコマンドは無い。Lean のビルド・形式化の全比較・長い検査・測定は実行していない。

### 5.1 変更前と完全名の確認

本番の実装を変える前に、期待だけを先に変えた次の試験を実行した。

```sh
cargo test -p benitoite --test refinement_domains -- --exact list_at_calls_follow_lean_entry
```

8.97秒、終了101。`List.at/bound conjunction: expected acceptance` と E0474 を報告し、`test result: FAILED. 0 passed; 1 failed` となった。その前の直接の `List.length(xs)` の行は拒否の期待を満たした。変更前の失敗を確認してから実装した。

存在の確認には次の列挙を使った（38.92秒、終了0）。lib 2151件、desugar_export 69件、golden 2件、property_library 18件、refinement_domains 66件で、下表の3完全名がいずれも `: test` として存在した。

```sh
cargo test -p benitoite --lib --test refinement_domains --test property_library --test desugar_export --test golden -- --list
```

完全名での成功の確認は次のとおりである。各コマンドの先頭は `cargo test -p benitoite` である。

| コマンドの残り | 実際の出力 | 外側の時間・終了 |
|---|---|---|
| `--test refinement_domains -- --exact list_at_calls_follow_lean_entry` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 65 filtered out; finished in 1.67s` | 3.50秒、0 |
| `--test refinement_domains -- --exact and_condition_boundaries_follow_lean_entry` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 65 filtered out; finished in 0.59s` | 0.89秒、0 |
| `--test property_library -- --exact refined_generator_shapes_typecheck` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 17 filtered out; finished in 13.17s` | 15.29秒、0 |

途中のビルドで、内部診断の引数に Span を渡した型の誤りを直した（そこは PanicReport の省略可能な引数であり `None` とした）。追加した guard の入力は誤って `when` と書いていたため、E0241 の指摘を受けて `case k if …` と改行を使う入力へ直した。E0474 の期待は変えていない。

### 5.2 作業末の共通検査

まず `scripts/check.sh --level work --base 09635f3fa4c961a5d8e77f3f6decac57ad994283 --test refinement_domains --test property_library --test desugar_export --test golden --dry-run` を実行した。自動の選択は `fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` であり、追加の検査単位は無かった。統合ターゲットは今回の依頼で名指しされた4件とした。

```sh
scripts/check.sh --level work --base 09635f3fa4c961a5d8e77f3f6decac57ad994283 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally --test refinement_domains --test property_library --test desugar_export --test golden
```

最初の実行は38.20秒、終了1で `lint_default` で止まった。追加した2か所のワイルドカードの match が `clippy::wildcard_enum_match_arm` に反したので、括弧と連言を `if let` で分岐する形へ直した。この回の実行済みは fmt と lint_default、未実施は lib_default・tests_related・source_rules・skill_generated・spec_tally である。

修正後に同じコマンドを実行した。174.27秒、終了1で `lib_default` で止まった。結果は次のとおりである。

| 単位・実際のコマンド | 結果 |
|---|---|
| fmt: `cargo fmt --all --check` | 成功 |
| lint_default: `cargo clippy -p benitoite --lib --tests --examples --no-default-features --features gc-mark-sweep` | 成功。`Finished dev profile … in 43.42s` |
| lib_default: `cargo test -p benitoite --lib` | `test result: FAILED. 2112 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 114.79s` |
| tests_related・source_rules・skill_generated・spec_tally | この回では未実施。後続の個別実行で補う |

lib の6失敗は全て `runtime::io::http::tests` の以下の試験であり、`Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }` で失敗した。共通の指示12が予告した **sandbox の既知の失敗** である。ほかの lib の失敗は無かった。33件の既存の ignore を実行する指定は加えていない。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

### 5.3 台本が止まった後の指定検査

各コマンドを個別に一度実行した。途中の完全名による確認とは別に、ここで全件を確認した。

| コマンド | 実際の出力・結果 | 外側の時間・終了 |
|---|---|---|
| `cargo test -p benitoite --test refinement_domains` | `test result: ok. 66 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.89s` | 17.05秒、0 |
| `cargo test -p benitoite --test property_library` | `test result: ok. 16 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 8.02s` | 9.48秒、0 |
| `cargo test -p benitoite --test desugar_export` | `test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 16.25s` | 18.24秒、0 |
| `cargo test -p benitoite --test golden` | `test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 67.51s`。失敗したのは `golden_suite`、内訳は下記の既知の10入力 | 69.13秒、101 |
| `cargo build -p benitoite` | 成功。`Finished dev profile … in 16.01s` | 16.10秒、0 |
| `scripts/check.sh --level work --base 09635f3fa4c961a5d8e77f3f6decac57ad994283 --only source_rules,skill_generated,spec_tally` | `selected checks passed` | 1.31秒、0 |

最後のコマンドは、台本が lib で止まったため未実施だった3単位だけの続きである。source_rules の二つの検査、`gen_skill` の再生成と差分の照合、仕様集計の自己検査と集計が全て通った。生成物の差分は無かった。これにより、選んだ7単位に未実施のものは残っていない。

golden は `golden: 845 cases; differential (golden run and bench): 296 matched` を出力した。失敗を報告した入力パスを重複なしで数えると、次の10入力だけであった。Direct・Request の組を数えると20組であり、いずれも `Operation not permitted (os error 1)` による **sandbox の既知の失敗** である。`testdata_components_match_their_text` は成功した。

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

統合試験の既存の ignore は property_library の2件（長い縮小の上限の試験）と desugar_export の1件である。今回の依頼に従い、長い検査を有効にする指定は加えず、無視指定そのものも変更していない。

## 6. 共通の指示10の grep と差分の確認

次の指示どおりのコマンドを実行した。出力0行、終了1（grep の一致なし）である。今回追加した本番の行に、この条件へ当たるものは無かった。事実や義務を捨てる追加行の説明対象は0件である。

```sh
git diff 09635f3fa4c961a5d8e77f3f6decac57ad994283 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

本番のコードは88行追加・2行削除（差引86行増）、試験は129行追加・5行削除（差引124行増）である。既存の試験の削除・ignore の追加・golden の期待の更新は無い。`git diff --check` は成功した。

## 7. 申し送り

Lean が受理する連言の行は、(v 対照) を除き証明書付きの入力である。証明書なしでは同じ入力を義務の段で断る。処理系は既存の事実の機構で受理するが、交換の書き出しはこの証明書を載せない。この証明書の生成と位置の接続は R50 へ申し送る。条件の and の位置 P で右辺の部分型を `P ++ [3]`・番号0、false の篩を `P ++ [2]`・番号0、if の真の枝の事実を if の位置 I・番号 `1 + k` に載せる必要がある。

値でない `List.length(xs)` を直接比較する形の拒否は維持した。R40.15 の古い結果文書は読み取り専用の記録として変えず、局所長さとの連言だけが受理へ変わったことを本書と試験に記録した。

取りまとめは、sandbox の外で lib の HTTP 6件と golden の network 10入力を含む同じ検査を確認する。担当が実行した work の結果は上記のとおりであり、既知の失敗を全件成功の証拠にはしていない。取りまとめ自身の work の記録は、checks.md 第2.1節に従って `r40/results.md` の群 B の締めに置く。
