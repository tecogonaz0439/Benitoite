# R40.34 述語と項の交換の出力と変数の写し

2026-11-19。基準 B_WORK は `5ac19e9449517a31173452de1c18723db4ea7d24`、作業枝は依頼文の `m014/r40.34` である。作業場所は `<repo>` と表記する。git の書き込み操作は行っていない。

状態は部分完了である。(b)・(c)・(d) の個別試験と指定の局所検査を終えた。(a) の Member の例を Rust が持つ絶対範囲で照合してよいかは回答待ちであり、R40.34 全体の完了や受け入れとは数えていない。

## 実装した範囲

`Surface::predicate`・`Surface::term`、`RefinementScope { env, depth }`、`Image::Kept`・`Dropped`、`MappingError` を追加した。`Bound` はその番号を保ち、`Local` は書き出しの文脈を逆順に数えて深さを足す。`ArgSlot` の像はソース順の引数と契約位置の `positions` から引き、各層の保持を元の述語で判定してから一度だけ同時に置換する。像の番号には篩の束縛の深さだけを足す。

保持の条件は `CheckOuterValues.eligible`・`retainableLayer`・`Slot.retainable`、`ValueSlot.retainableAt`・`integerPosition`・`directPosition`、`bindingRelationEnabled` に従う。基の型の内部に同じ呼び出しのスロットを読む篩がある場合と引数の個数が合わない場合は、引数を読む層を落とす。引数を読まない層は保持する。写しの失敗を `Dropped` に変えず、`Err(MappingError)` を返す。層の一部だけを残す処理は行わない。

`ty_in` は文脈を受け取る入口だけを置いた。`Surface::ty` の `Ty::Refined` の扱いは変更していない。呼び出しの引数の sort・構成子列・元の項と `positions` は `refinement_call` に供給する。実際の型の各位置からこれらの入口へ接続するのは R40.35a・.35b の範囲である。`TargetValue` の起点のスナップショットは明示された場合だけ出し、供給されなければ `null` とする。整数・十進係数・定数倍の係数は i128 の全幅を JSON の数として保つ。

| 変えたファイル | 内容と理由 |
|---|---|
| `crates/benitoite/tests/desugar_export/refined.rs`（新規） | 述語・項の JSON、変数の像、層の保持と写しの失敗の区別、試験の共通の本体 |
| `crates/benitoite/tests/desugar_export/exchange.rs` | 子モジュールの一行、SurfaceSlot の試験内の可視性、Surface の写しの文脈、i128 の書き出し |
| `crates/benitoite/tests/desugar_export.rs` | 完了条件の四つの試験の入口 |
| `crates/benitoite/tests/desugar_export/lib.rs` | 触るファイルの外の追随。交換器は lib の `exchange_tests` にも組み込まれるため、同じ有限構文の契約を検査する入口を追加した。受理・診断・公開 API・既存の期待は変えていない |
| 本ファイル | 実行した検査と申し送り |

標準のソースは変更していない。`gen_skill` と、標準を変えた単位だけが名指しする四件は対象外である。P1 については `src/`・`examples/`・Lean・標準のソースに変更がなく、処理系の受理は変わらない。Lean のビルドと形式化の全比較は実行していない。

## 計画との相違と字面の確認

R40.34 の節は `units.md` 本体から `units-x.md` へ分かれている。依頼文の当該節と `units-x.md` の条件に実質的な相違はなかった。

完了条件 (a) の字面には Rust の表現との差が一つある。`RefinedExamples.predicateJsonExamples` の `Pred.member` は `range = "secrets"` を持つが、Rust の `Pred::Member.range` は閉じた絶対範囲の `scope::Range` であり、`RangeExpr::Secrets` を持てない。公開 API や署名は変更せず、現状の試験では絶対範囲 `Top` を `"top"` と照合した。これは `RefinedJson.encodeRangeExpr.absolute` の形であり、R40-L.11a の当該 guard の字面そのものではない。この差について確認を依頼した。回答を得るまでは (a) の厳密な字面の条件を完了とは数えない。

`FieldRef` の所有者と構成子の字面は、既存の交換器の `data:<id>`・`con:<id>:<tag>` を使う。Lean の例の `Pair`・`Pair.Pair` と欄名・位置・sort は同じである。試験は実際に読み込んだ Pair 宣言の束縛番号をこれらの既定の識別名へ写した値と比較し、名前の付け方を変えていない。`TargetValue` の例は Lean と同じ明示の起点のスナップショットを供給して字面を照合する。

## 作成時の関門

以下の四問は test-audit の SKILL.md の文をそのまま引用する。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 交換境界の JSON の構成子・欄名・数・null の位置、Lean の閉じ方に従う層の保持と個数、写しの不具合を層の除去で隠さない契約を守る。期待は `RefinedExamples.lean` と `CallResultClosingExamples.lean` の guard、および上記の絶対範囲と識別名の対応から書いた。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** float64 の bits を数として出す、None の位置を消す、Local の逆順や深さを間違える、positions をソース位置と取り違える、引数の値がない層を残す、関係の対象外の sort や欄の下を置換する、不明な束縛や構成子を true・空・Dropped にする、といった退行で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の交換器は一般の篩型を版の外としていたので、これらの構成子と閉じ方の出力を検査していなかった。述語と項の構成子、閉じ方の行はそれぞれ一つの表と共通の準備へまとめた。lib の入口も同じ本体を使い、別の層の期待や代用品を置いていない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。処理系の本体の公開範囲やフラグは変えず、すべて既存の交換器がある試験のモジュールの内側に置いた。実際の pipeline で Pair と名前付きの呼び出しを検査し、その構成子の表と `CallPlan.source_to_param = [1,0]` を使う。構文上の閉じ方の表は Lean の guard と同じく sort・元の項を入力とし、その型形成やプログラムの受理までは主張しない。

既存のテストは削除・ignore 化・期待の変更をしていない。追加した個別の試験の実行時間は0.06〜0.09秒であり、10秒を超える試験や深い入れ子・長い列の試験は加えていない。

## 完全名の存在の確認

`cargo test -p benitoite --test desugar_export -- --list` は終了0で、次の行を出した。

```text
export_refinement_mapping_failure_stops: test
export_refinement_predicates_match_lean_json: test
export_refinement_unwritable_constructor_stops: test
export_refinement_variables_follow_lean_closing: test
64 tests, 0 benchmarks
```

`cargo test -p benitoite --lib -- --list` は終了0で、次の行を出した。存在の確認だけであり、成功の確認は次節と lib 全件の結果による。

```text
exchange_tests::refinement_exchange_contracts_match_lean: test
2120 tests, 0 benchmarks
```

## 完了条件の実行

| 条件 | 実行したコマンド | 出力の行・終了 |
|---|---|---|
| (a) 全14述語・全20項（変数も含む）。Member の字面の例外は前述 | `cargo test -p benitoite --test desugar_export -- --exact export_refinement_predicates_match_lean_json` | `test export_refinement_predicates_match_lean_json ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 63 filtered out; finished in 0.09s`、終了0 |
| (b) Local・ArgSlot・層の保持と除去、positions | `cargo test -p benitoite --test desugar_export -- --exact export_refinement_variables_follow_lean_closing` | `test export_refinement_variables_follow_lean_closing ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 63 filtered out; finished in 0.08s`、終了0 |
| (d) 存在しない Local の束縛と、層を落とせる場合でも不具合が隠れない行 | `cargo test -p benitoite --test desugar_export -- --exact export_refinement_mapping_failure_stops` | `test export_refinement_mapping_failure_stops ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 63 filtered out; finished in 0.06s`、終了0 |
| (c) 不明な構成子、欄数・mapの長さ・positionsの不正 | `cargo test -p benitoite --test desugar_export -- --exact export_refinement_unwritable_constructor_stops` | `test export_refinement_unwritable_constructor_stops ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 63 filtered out; finished in 0.06s`、終了0 |

途中の指定コマンド `cargo test -p benitoite --test desugar_export -- export_refinement_` は、最初の有効な実行で構成子の分類を見落として1件失敗した。レコードの束縛は BindingKind::Record であるため、その場合の既存の構成子名を出すよう直した。その後の実行は `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 60 filtered out; finished in 0.08s` だった。追加の不正な外形の行まで含む最終版の確認は上の完全名の四件である。

(b) の主な18行は `CallResultClosingExamples.row` の順であり、各行で入力の二層のうち除く層の数と、独立層・依存層の JSON を照合した。

| sort又は型 | 元の項 | 除く層の数 |
|---|---|---:|
| Integer | 局所0、整数7、非値 | 0、0、1 |
| List | 局所0、listValue[]、非値 | 0、0、1 |
| 構成子Cを持つdata | 局所0、dataValue C[]、非値 | 0、0、1 |
| 構成子の無いdata | 局所0、dataValue C[]、非値 | 1、1、1 |
| target | 局所0、整数7、非値 | 1、1、1 |
| 関数（sortなし） | 局所0、整数7、非値 | 1、1、1 |

その他に、eligible が偽になる基の内部の参照と個数の不一致（独立層は保持、依存層は各1層除去）、文脈を出た既知の Local（1層除去）、欄の下の参照（1層除去）、名前付きの位置の逆転（0層除去）、深さ2と Ignored の位置を含む Local の番号（0層除去）を検査した。写しの失敗の行は除去の件数には混ぜていない。

## 局所の検査

| 検査 | 出力の行・終了 |
|---|---|
| `cargo build -p benitoite --all-targets` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 38.08s``、終了0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.91s``、終了0 |
| `cargo fmt --all -- --check` | 出力0行、終了0。先の確認で新しいファイルの整形差が出たため `cargo fmt --all` で直した後の結果である |
| `cargo test -p benitoite --lib -- --exact exchange_tests::refinement_exchange_contracts_match_lean` | `test exchange_tests::refinement_exchange_contracts_match_lean ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2119 filtered out; finished in 0.26s`、終了0 |

最後に `cargo test -p benitoite --lib` を一度実行し、終了101だった。出力は次のとおりである。

```text
running 2120 tests
test exchange_tests::refinement_exchange_contracts_match_lean ... ok
test result: FAILED. 2081 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 100.96s
```

失敗は次の6件であり、全てソケット操作の `Operation not permitted (os error 1)` 又は `PermissionDenied` による **sandbox の既知の失敗** である。それ以外の失敗は0件だった。33件の ignore は既存の指定であり、今回追加したものではない。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

最初の4件の共通の誤りの行は `Failure { kind: 7, reason: "Operation not permitted (os error 1)" }`、最後の2件は `Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }` だった。20分を超えたコマンドはない。work と長い検査、Lean のビルドは依頼に従って実行していない。

途中の構築では、試験の入口をまだ置いていない段階の未使用警告、存在しない Ty の便宜的な構築関数名、clippy の wildcard_enum_match_arm の指摘が出た。試験の入口・既存の型構成子・明示の enum の腕へ直し、最終の build・clippy で警告なしを確認した。新しい lint の許可は加えていない。

## 差分の監査

共通の指示10のコマンドは次のとおりである。

```sh
git diff 5ac19e9449517a31173452de1c18723db4ea7d24 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、grep の終了1であった。`src/` と `examples/` に差分はない。新しいコードは `tests/` に置いた。そこでの continue は、その焦点の引数を参照しない枝を通る時だけであり、参照のある層の義務を省くものではない。`Dropped` は Lean の閉じ方が除く事実の層を返すもので、処理系の篩の検査や署名の義務を除く処理には接続していない。raw の写しを全て作ってから保持を判定するため、別の枝の不具合を層の除去で隠さない。

`git diff --check` は最終の確認でも終了0、出力0行だった。新規の `refined.rs` は1,554行であり、別に全行の末尾の空白、unsafe・todo!・収まりを確かめない数値の as 変換がないことを確認した。結果の文書には手元の絶対パスと誤った制御文字のエスケープがない。処理系の本体の行数の差は追加0・削除0、試験のコードは新規ファイルも含めて追加1,600・削除1である。テストの削除や既存の期待の変更はない。

## 申し送り

R40.35b では、精密な比較の行の名前だけでなく、文の clamp の受理に必要な有限な論理の証明書を既存の交換欄へ含めること。R40-L.11c の「続き」と `UserRefinedEntryExamples.lean` の guard が根拠である。今回の単位は述語・項の出力と変数の写しだけを扱い、候補の選択や証明書の生成・交換の接続は行っていない。

R40.35a・.35b は `ty_in` を実際の型の位置へ接続し、各呼び出しの引数の型・構成子列と `valueOf?` / `bindingAt?` に対応する元の項を `refinement_call` へ供給する必要がある。List のリテラルを some(listValue[]) と扱わないこと、全値の直接呼び出しと旧分岐の閉じ方を混同しないこと、後戻りで優先候補と別の型になる場合を独自に強化しないことは R40-L.11c の範囲の説明に従う。

Member の字面の差の解決と、取りまとめの work・独立レビュー・受け入れは未実施である。

## 取りまとめの判断（2026-11-19）: `Pred::Member` の範囲の字面

Lean の R40-L.11a の例の `Pred.member` は範囲の式 `secrets` を使うが、処理系の `Pred::Member.range` は絶対の範囲（`scope::Range`）だけを持つ。交換の書き出しが出す必要があるのは処理系が作れる述語だけであり、処理系の型検査は起点付き・`secrets` の範囲を `Pred::Member` に入れない（範囲の式は At の解析と範囲付きの型の添字の側にあり、篩の述語の所属には入らない）。したがって完了条件 (a) は、処理系が作れる形（絶対の範囲。`Top` を含む）について Lean の JSON の字面と一致することで満たす。Lean の交換の層が絶対の範囲の JSON を復号することは R30 の Lean L1（D4c）で確かめてある。処理系が将来 `Pred::Member` に範囲の式を持たせるときは、同じ試験に行を足す。

## 取りまとめの work（2026-11-19）

基準は R40.38 の取り込み `e289ef429417f29cd848d4305018ffa6d8efdf8e`、HEAD は `ed26c9d34505ceae50f4e86412d7fa5994184502` である。check.sh は最初の失敗で止まるので、二回に分けて実行した。

| 回 | コマンド | 終了状態 | 外側の時間 |
|---|---|---|---|
| 1（intelmacmini） | `scripts/check.sh --level work --base e289ef429…` | 1 | 1392 秒 |
| 2（m1macmini） | `scripts/check.sh --level work --base e289ef429… --only tests_related,source_rules,skill_generated,spec_tally` に、`random_programs` より後の直下の統合テスト14件を `--test` で名指し | 0 | 213 秒 |

2026-11-25 に、上の表の機械の欄を、生の記録の 1 行目の `host=` に合わせて直した（それまでの符号は機械を取り違えていた）。

一回目は fmt・lint_default・lib_default を通り、tests_related の `random_differential` だけが失敗した（139 秒、反例0件。別機での時間の予算の超過で既知）。ほかの統合テストは失敗していない。二回目で残りの統合テストと source_rules・skill_generated・spec_tally が通った。生の記録は一回目 239245 バイト（SHA-256 `85a21de45a23ef955c4b421867e4d2159ad29904bc0c345ec7366db5d1596dbd`）、二回目 26360 バイト（SHA-256 `04834683497499c5fe63d2b2e2187ed6054e438bdb8d933f1331fd59b0a9d5fd`）である。
