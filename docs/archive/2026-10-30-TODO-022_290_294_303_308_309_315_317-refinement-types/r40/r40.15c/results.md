# R40.15c 調査・修正・検査の結果

以下は初回調査終了時の記録である。再開後の判断・実装・検査は末尾の「続き1」を参照する。

2026-11-20。基準 B_WORK: `a834167d48e776945b57e18cf59f5b3e9cb7e437`。作業木は `<repo>`。本単位は**未完了**であり、本番コード・テストは変更していない。git の書き込み操作は行っていない。`private/AGENTS.md` はこの作業木には無かった。

## 停止の理由

依頼の手順3は「Lean に例の無い受理を新しく増やすなら止めて報告する」と定めている。使われない未確定のラムダ引数を文脈から除く方針 (a) は、`outer-refined.bnt` の `lambda(x)` の本体にある `P(a: n)` の検査を先へ進める。欄の型は `Integer`、渡す値は `Integer{v | 0 < v}` であり、この流れ自体は篩を忘れるだけである。型注釈を付けた対照は現在の版で既に受理される。したがって、この不要な文脈を除く修正は、元の入力を新たに受理する方向になる。

この作業木の `formal/Benitoite/Release/Refinement/Surface/` を検索し、`ValueBindingInferExamples.lean`、`ValueBindingExamples.lean`、`LetBindingProgramExamples.lean`、`OuterValueCases.lean`、`CheckAccept.lean` を確認したが、未注釈の使われないラムダ引数を持つ本体から、外の篩付きの値を record の欄に渡す同じ入力の例は見つからなかった。**Lean に同じ入力なし**。`ValueBindingInferExamples.elements_and_fields` は欄の検査の例を持つが、このラムダの文脈も `checkProgramAccepted` の同じプログラムも検査していないので、代わりの根拠にはしない。

この停止条件に従い、受理を増やす修正、退行試験の追加、作業末の全件検査は実施していない。先に Lean の担当が同じ入力の実入口の判断を用意する必要がある。拒否の診断だけに置き換えてこの入力も断ることは、不要な束縛を除く方針 (a) の代わりにはならないので行わなかった。

## 再現と原因の分類

入力の写しは [probes/](probes/)、CLI の出力全文と終了状態は [before.json](before.json) に保存した。すべて、この作業木でビルドした `target/debug/benitoite check <入力>` で確認した。修正後の結果は全行とも未実施である。

以下の行番号は `crates/benitoite/src/typeck/context.rs` の基準版を指す。

| 入力 | 修正前の終了状態・内部エラー | 原因 | 検出・報告の位置 | 修正後 |
|---|---|---|---|---|
| `range-empty.bnt` | 3、`refine obligation has an unresolved type` | `ys: []` の要素型が決まらず、長さを照合する義務の型に残る | `Body::finish_refine_obligations` の2971〜2974行で検出、2986行で報告 | 未実施 |
| `head-empty.bnt` | 3、同上 | 空リストの要素型・戻り値の型が決まらず、非空の義務の型に残る | 同上 | 未実施 |
| `need-empty.bnt` | 3、同上 | 型引数 `U` が決まらず、長さ1の義務の `List[U]` に残る | 同上 | 未実施 |
| `phantom_param.bnt` | 3、同上 | 欄が型引数 `A` を使わないため、構築結果 `Phantom[A]` の型が決まらず義務に残る | 同上 | 未実施 |
| `outer-refined.bnt` | 3、`refine obligation context has an unresolved type` | 義務の流れとは無関係なラムダ引数 `x` の型が記録用の文脈に残る | `Body::finish_refine_obligations` の3047行又は3071行で報告。内部の枝の一意の特定は未実施 | 未実施 |
| `block-tester-return.bnt` | 3、同上 | `p = Opt.None` の型引数が未確定で、判定の結果の関係を持つ文脈に残る | 同上。内部の枝の一意の特定は未実施 | 未実施 |

文脈の型の検出箇所は、速い経路では `Body::always_kept_context` の1615〜1616行及び `Body::kept_entry_state` の1702〜1703行、通常の経路では `obligation_context_refs` の3634〜3635行である。引数の節にも同種の検査がある（1622〜1623行、1711〜1712行、3647〜3648行）。これらの経路の同期が修正の対象となる。

## 型注釈と正の対照

出力全文は [controls-before.json](controls-before.json) に保存した。ここにある受理はすべて**修正前からの受理**であり、新たに受理するよう変更した入力ではない。

| 入力 | 変更した点 | 現状の結果 | 同じ入力の Lean の判断 |
|---|---|---|---|
| `outer-annotated.bnt` | `lambda(x: Integer)` | 0、受理 | Lean に同じ入力なし |
| `block-annotated.bnt` | `p: Opt[Integer]` | 0、受理 | Lean に同じ入力なし |
| `phantom-annotated.bnt` | `x: Phantom[Integer]` | 0、受理 | Lean に同じ入力なし |
| `range-annotated-empty.bnt` | `ys: List[Integer] <- []` を束縛して渡す | 2、E0474、6行43列 | 対応する長さ0の拒否: `CheckedRangeEntryExamples.indexWrongDef`（ここで Lean は実行していない） |
| `head-annotated-empty.bnt` | `bind _: Integer` | 2、E0474、3行39列 | Lean に同じ入力なし |
| `need-annotated-empty.bnt` | `ys: List[Integer] <- []` を `acc` に渡す | 2、E0474、6行21列 | Lean に同じ入力なし |
| `range-projection.bnt` | `Range.indexValues(c)` を渡す | 0、受理 | `CheckedRangeEntryExamples.indexDef` の同じ射影の受理。実入口の確認は同ファイル392行（ここで Lean は実行していない） |
| `head-positive.bnt` | `head([1])` | 0、受理 | Lean に同じ入力なし |
| `need-positive.bnt` | `acc: [1]` | 0、受理 | Lean に同じ入力なし |

空リストを非空又は長さ1として要求する3入力は、型注釈だけでは受理にならない。注釈を付けても篩自体が偽なので、E0474 が正の対照と対になる拒否である。

## 修正案（未実装）

義務自身の型が未確定のときは、既存の E0407「the type of this expression cannot be determined」と `annotate` の help を、`obligation.reason.span` を primary にして出す。診断表の説明には篩の義務も型の確定を必要とすることを加える案である。既定の型を選んでこの義務を判定することはしない。

文脈の未確定の束縛は、義務の型・値が読む局所と引数のスロット、さらに残す節の型・事実から参照されるものを区別する。参照されない節だけを前提から除き、参照される未確定の型が残れば位置付きの E0407 で断る。除くのは事実であり、義務は除かない。速い経路と通常の経路に同じ規則を適用する必要がある。既存の `defaultable_slot_core` と `type_independent_subtyping` を経た既定化も、今回の「既定の型を勝手に選ばない」という条件との関係を確認する必要がある。

この案のうち不要な束縛を除く部分は、上記の Lean の停止条件を解消するまで実装しない。

## test-audit の四つの問い

試験をまだ追加していない。追加する場合の作成時の関門の回答を記す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 未確定の型を持つ篩の義務とその文脈を、内部エラーで終了せず、位置付きの利用者向け診断又は Lean と対応した受理として扱う契約を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 義務の型、引数の節、使われない束縛の型のいずれかを再び InternalError にする退行、必要な節や義務を落として偽の篩を受理する退行で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。** 既存の `range_get_from_projection_rows_follow_lean_entry` の空リストの行は `bind _: Integer` で型を確定している。今回の `_` の行や、型の決まらないラムダ引数・Phantom の形を含まない。追加先は同じ `refinement_domains` の表を基本とし、内部エラーを既に拒否する共通の実行器を使う。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。** 不要。公開の型検査の入口と診断で確認できる。

## 検査と未実施の範囲

| コマンド又は対象 | 結果 |
|---|---|
| `cargo build -p benitoite --bin benitoite`（rtk 経由） | 終了0。`Finished dev profile ... in 47.11s` |
| `target/debug/benitoite check <probesの各入力>` | 15入力を実行。6入力で終了3、注釈付きの3入力で終了2/E0474、6入力で終了0。出力は二つの JSON に保存 |
| `refinement_domains`・`desugar_export`・`golden` 全件 | 未実施（実装前に停止条件に該当） |
| lib 全件・clippy・fmt・作業末の work と dry-run | 未実施（同上） |
| 完全名の `--list` と `--exact` | 未実施（試験を追加していない） |
| 長い検査・Lean のビルド | 依頼どおり未実施 |

共通の指示10のコマンドを実行した。

```sh
git diff a834167d48e776945b57e18cf59f5b3e9cb7e437 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、grep の終了状態1。本番コードに差分が無いためである。義務を除く行・事実を除く行の追加も無い。本番コード・テストの行数の増減はいずれも0である。

## TODO-337 と再開の条件

TODO-337 は閉じられない。元の6入力はすべて未修正である。文脈内の未確定の引数の節、義務の型が読む局所の型、不要な節を除いた後に別の節から参照が残る形の試験も未実施である。非公開の TODO リポジトリは変更していない。

再開には、少なくとも `outer-refined.bnt` の同じ入力について、この作業木に取り込まれた Lean の実入口の例と判断が必要である。その後に本番の修正と退行試験を行い、全件検査と最終の grep を実行する。今回の記録は修正の完了又は検査の成功の証拠ではない。


## 続き1（2026-11-20）

### 設計者の決定と実装

取りまとめの判断に従い、6入力すべてを E0407 で断る。使われない未確定の節を除く方針 (a) は採らない。受理する入力を増やさず、内部エラーだった経路を位置付きの診断へ変更した。今回の修正で既定の型を選ぶ処理は追加していない。

`Body::finish_refine_obligations` で、義務自身の型が未確定の場合に、`obligation.reason.span` を primary とする E0407 と既存の `annotate` の help を出す。文脈の検査は、単に失敗の有無を返す代わりに `UnresolvedContextType` で未確定だった束縛又は引数の識別子を返す。速い経路のキャッシュもこの識別子を保持する。`BindingValue` に右辺の span を加え、文脈内の `p` の参照位置ではなく `Opt.None` 自身の位置を primary にする。ラムダの引数には名前解決済みの束縛の span を用いる。位置の記録が無い場合も、義務の位置を使って位置付きの E0407 にする。

新たに事実又は義務を除いて成功する処理は無い。`obligation_context_with` の Option の既存の呼び出し契約と、狭い文脈を作れない場合に全文脈で判定する経路は、`Result::ok()` により従来の失敗の意味を保つ。既存の型に依存しない包含と引数の外形の検査の条件は変更していない。今回の6入力は、その既存の既定化の経路へ流さず E0407 で断る。

E0407 のメッセージと help は既存の診断表を使い、`diag/codes.rs` の説明に篩の義務とその文脈を加えた。英語の文を型検査の本体へ追加していない。診断表の変更に合わせ、`cargo run -p benitoite --example gen_skill` で `skill/references/diagnostics.md` を再生成した。他の生成物に差分は無い。

### 文脈の2入力の報告経路

基準版の二つの報告位置へ一時の経路表示を加えて同じ入力を実行し、[context-paths-before.json](context-paths-before.json) に出力を保存した。経路表示は本番の修正前に除いた。

| 入力 | 基準版の報告位置 | 型が未確定だった節 | 修正後の primary |
|---|---|---|---|
| `outer-refined.bnt` | `context.rs:3047`。`always_kept_resolved` の `Some(false)` を処理する速い経路 | ラムダの引数 `x` | 8行19列、`x` |
| `block-tester-return.bnt` | `context.rs:3071`。`recorded_obligation_context` の失敗を処理する経路 | 型引数の決まらない `p: Opt[?]` | 9行12列、`Opt.None` |

### 各入力の前後と受理の範囲

修正後の CLI の全文は [after.json](after.json) に保存した。全15入力を再実行し、終了状態3は0入力だった。注釈付き対照と正の対照の結果は、初回調査の `controls-before.json` と変わらない。新たな受理は無い。受理の入力の Lean の同じ入力の有無は、初回調査の表のとおりである。

| 元の入力 | 修正前 | 修正後 | primary | 注釈付き対照の修正後 |
|---|---|---|---|---|
| `range-empty.bnt` | 内部エラー、終了3 | E0407、終了2 | 5行43列、`[]` | E0474、終了2 |
| `head-empty.bnt` | 内部エラー、終了3 | E0407、終了2 | 3行30列、`[]` | E0474、終了2 |
| `need-empty.bnt` | 内部エラー、終了3 | E0407、終了2 | 5行21列、`[]` | E0474、終了2 |
| `outer-refined.bnt` | 内部エラー、終了3 | E0407、終了2 | 8行19列、`x` | 受理、終了0 |
| `block-tester-return.bnt` | 内部エラー、終了3 | E0407、終了2 | 9行12列、`Opt.None` | 受理、終了0 |
| `phantom_param.bnt` | 内部エラー、終了3 | E0407、終了2 | 5行26列、record の構築結果の義務の位置 | 受理、終了0 |

`head-positive.bnt`、`need-positive.bnt`、`range-projection.bnt` も修正前後とも終了0である。

### test-audit の四つの問いと退行の確認

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 篩の義務又はその文脈の型が決まらないとき、E0407・型注釈を求める help・ソース位置を出す契約を守る。注釈で型が決まっても偽の篩は E0474 で断る。CLI の golden は、この診断を内部エラーの終了状態3にせず、終了状態2と JSON の診断へ写す契約を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 義務自身・速い経路の文脈・通常の文脈のいずれかを再び内部エラーにする、使われない節を除いて新たに受理する、`x` 又は `Opt.None` の位置を義務の位置に取り違える、型の確定を篩の証明と取り違える退行で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。** 既存の Range の拒否の行は `bind _: Integer` で型を確定しており、型の決まらない6入力を持たない。`refinement_domains::unresolved_refinement_types_require_annotations` の一つの表に6入力と各々の注釈付き対照を置いた。CLI の終了状態と診断の直列化は型検査の表からは確かめられないため、`testdata/types/refine-context-undetermined` の一例だけを既存の golden 実行器へ加えた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。** 不要。既存の `pipeline::check_files` と CLI の golden の境界を使う。追加した型と関数は本番の失敗の情報と診断のための非公開のものである。

修正前に、新しい表の完全名を実行し、`range-empty` が InternalError のため失敗することを確認した。出力は `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 67 filtered out; finished in 0.16s` だった。新しい golden も、期待した終了2に対し実際は終了3、期待した E0407 に対し実際は InternalError のため失敗した（`test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.19s`）。期待の値は実装の出力へ合わせて変更していない。

新しい表は約1秒、golden の一例は約0.2秒で終わった。10秒を超えず、長い試験へ分類する必要は無い。テストの削除・ignore の追加・既存の期待の変更は無い。

### 検査の割り当てと記録

作業末の dry-run の自動選択は `fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` だった。checks.md 第2節の固定集合に無い検査単位は無かった。固定の12統合ターゲットを指定した。長い検査・Lean のビルドは割り当てていない。各コマンドに20分の上限を設けて実行する。

実行したコマンドの引数・終了状態・外側の時間は `work-1.json` 以降の各 JSON に保存した。`--only` による固定集合の最初の実行は一度であり、その後は失敗で未実施になった検査だけを再開した。

| 実行 | 結果と実行範囲 |
|---|---|
| `cargo build -p benitoite --bin benitoite`（修正後） | 終了0。`Finished dev profile ... in 19.78s` |
| `cargo run -p benitoite --example gen_skill` | 終了0。診断の参照1ファイルだけに差分が生じた |
| [work-1.json](work-1.json)・[work-1.log](work-1.log) | 終了1、196.42秒。fmt・lint_default 成功。lib_default は2115成功・6失敗・33無視、116.06秒。失敗は下記の sandbox の既知の6件だけ。後続の tests_related・source_rules・skill_generated・spec_tally は未実施で停止 |
| [work-2.json](work-2.json)・[work-2.log](work-2.log) | 終了1、145.45秒。未実施の tests_related から再開。checked_args・coverage_export・declarations・desugar_export は成功。golden の既知の10入力で停止し、後続の7統合ターゲットと source_rules・skill_generated・spec_tally は未実施 |

lib 全件の結果は `test result: FAILED. 2115 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 116.06s` である。基準の直前の取り込み R40.37 の記録と成功・失敗・無視の件数が一致し、計2154件から減っていない。本単位では lib のテストを足していない。

lib の失敗6件は次のとおりで、すべて `Operation not permitted` 又は `PermissionDenied` の **sandbox の既知の失敗** である。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

golden は `BENITOITE_GOLDEN_FILTER=""` で全846入力を実行し、`golden_suite` の失敗は次の10入力だけだった。すべて `Operation not permitted (os error 1)` の **sandbox の既知の失敗** である。`testdata_components_match_their_text` は成功した。`golden: 846 cases; differential (golden run and bench): 296 matched`、`formatter properties: 678 checked, 104 excluded`、`test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 85.25s` だった。既存の除外条件と期待は変更していない。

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

### 未実施だった後続の検査

| 実行 | 結果と実行範囲 |
|---|---|
| [work-3.json](work-3.json)・[work-3.log](work-3.log) | 終了1、66.25秒。named_arguments 成功。random_programs は6成功・1失敗で停止。後続の refinement_domains・runtime_builtins・skill_docs・skill_examples・stdlib_doc_examples と source_rules・skill_generated・spec_tally は未実施 |
| [work-4.json](work-4.json)・[work-4.log](work-4.log) | 終了1、21.55秒。refinement_domains・runtime_builtins・skill_docs 成功。skill_examples は下記のソケットの制約により3成功・1失敗で停止。後続の stdlib_doc_examples と source_rules・skill_generated・spec_tally は未実施 |
| [work-5.json](work-5.json)・[work-5.log](work-5.log) | 終了0、5.05秒。残った stdlib_doc_examples・source_rules・skill_generated・spec_tally はすべて成功 |

最終的に、固定集合の7検査単位と12統合ターゲットをすべて実行した。途中で失敗のため未実施になった検査は、上のとおり後続の実行で補った。無条件に work 全体をやり直してはいない。

| 統合ターゲット | 成功 | 失敗 | 無視 | 実行の記録 |
|---|---:|---:|---:|---|
| `checked_args` | 11 | 0 | 0 | work-2.log |
| `coverage_export` | 3 | 0 | 1 | work-2.log |
| `declarations` | 36 | 0 | 1 | work-2.log |
| `desugar_export` | 68 | 0 | 1 | work-2.log |
| `golden` | 1 | 1 | 0 | work-2.log |
| `named_arguments` | 22 | 0 | 0 | work-3.log |
| `random_programs` | 6 | 1 | 0 | work-3.log |
| `refinement_domains` | 68 | 0 | 0 | work-4.log |
| `runtime_builtins` | 35 | 0 | 0 | work-4.log |
| `skill_docs` | 8 | 0 | 0 | work-4.log |
| `skill_examples` | 3 | 1 | 0 | work-4.log |
| `stdlib_doc_examples` | 1 | 0 | 0 | work-5.log |

`skill_examples::code_examples_in_hand_written_documents_behave_as_written` の失敗は、`skill/references/idioms.md:505` の HTTP サーバの例1件だけである。63例のうち、この例の `Http.listen(host: "127.0.0.1", port: 0)` が `Operation not permitted (os error 1)` になる。共通指示の6件・10入力に加え、同じ sandbox のソケット制約による失敗として分けて記録する。期待・例・テストは変更していない。

`random_programs::random_differential` は300プログラムのうち seed 27 に反例1件を報告した。これは反例0件の時間予算超過とは区別する。縮小済み入力は [probes/random-seed-27-minimized.bnt](probes/random-seed-27-minimized.bnt) に保存した。List の展開の中で、関数値の呼び出しと match の式を同じリストへ置く入力が E0474 になる。今回の修正後の CLI でも同じ拒否を確認した（[random-seed-27-current.json](random-seed-27-current.json)）。基準版との比較結果は次の節に記す。

### seed 27 の基準版との比較

[baseline-replay.json](baseline-replay.json) と [baseline-build.log](baseline-build.log) に、基準のコミット・実行コマンド・終了状態・CLI 出力を保存した。読み取り専用の `git archive a834167d48e776945b57e18cf59f5b3e9cb7e437` の出力を `<tmp>` の新しい一時ディレクトリに展開し、そこで `cargo build --offline --locked -p benitoite --bin benitoite` を実行した。git の作業木又はブランチは作らず、別の担当の作業木は参照していない。

基準版のビルドは終了0、69.13秒。縮小済み入力に対する基準版と修正後の CLI は、ともに終了2・E0474・11行58列であり、出力全文が完全に一致した。この失敗は今回の差分による退行ではなく、B_WORK に既にある篩の拒否である。対象の型は明示した `List[Integer]` であり、本単位の未確定の型による InternalError とは区別する。

この入力は残る課題として取りまとめへ渡す。既存のテスト・生成器・種・期待を変えて失敗を隠してはいない。`random_programs` の全件成功又は単なる既知の時間予算超過としては数えない。

### 完全名の存在と成功

存在は `cargo test -p benitoite --test refinement_domains -- --list` と `cargo test -p benitoite --test golden -- --list` で別に確認した。出力は [refinement-list.log](refinement-list.log) と [golden-list.log](golden-list.log) に保存した。

```text
unresolved_refinement_types_require_annotations: test
68 tests, 0 benchmarks
golden_suite: test
2 tests, 0 benchmarks
```

成功の確認のコマンドと外側の時間は [exact.json](exact.json) に保存した。

```text
cargo test -p benitoite --test refinement_domains -- --exact unresolved_refinement_types_require_annotations
test unresolved_refinement_types_require_annotations ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 67 filtered out; finished in 2.35s

BENITOITE_GOLDEN_FILTER=refine-context-undetermined cargo test -p benitoite --test golden -- --exact golden_suite
test golden_suite ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.29s
```

全文は [refinement-exact.log](refinement-exact.log) と [golden-exact.log](golden-exact.log) に保存した。

### 共通の指示10の grep

初回調査と同じ B_WORK の diff に対し、共通の指示10のコマンドを再実行した。該当は次の2行だった。

```text
+                    Some(Ok(())) => true,
+                        continue;
```

`Some(Ok(())) => true` は、従来の `Some(true) => true` と同じ、文脈の型の検査が成功した場合に限る分岐である。失敗を真にしていない。事実も義務も除いていない。

`continue;` は、記録用の文脈の型が未確定だった場合に E0407 を追加してから、この義務の判定を終える行である。義務は成功として記録せず、プログラムは既に誤りとして断る。文脈の節を除いて受理する処理ではない。

### TODO-337 の扱い

「未確定の型が篩の義務又は文脈に残ると InternalError になる」という TODO-337 の不具合は、本単位の6入力と共通の報告経路の修正により閉じられると判断する。取りまとめが非公開の TODO リポジトリで閉じるための判断であり、この作業木から TODO の変更又はコミットは行っていない。

未確定の節が義務に関係しない場合に、その節を文脈から除いて受理する改善は別の項目に残す。少なくとも `outer-refined.bnt` の同じ入力の Lean の実入口の例と判断を先に用意し、束縛・引数の節・残す節からの参照の閉包をどう扱うかを決める必要がある。この改善は今回の完了条件に含めず、実装していない。


### 変更したファイル

- `crates/benitoite/src/typeck/context.rs`: 未確定の義務の E0407、文脈の失敗の識別子、診断の位置の選択。
- `crates/benitoite/src/typeck/generate.rs`: 通常名の束縛の右辺の span の記録。
- `crates/benitoite/src/diag/codes.rs`: E0407 の説明への篩の義務・文脈の追加。
- `crates/benitoite/skill/references/diagnostics.md`: その診断表からの再生成。
- `crates/benitoite/tests/refinement_domains.rs`: 6入力と6注釈付き対照の表。
- `crates/benitoite/testdata/types/refine-context-undetermined.{bnt,mode,exit,diag.json}`: CLI の一例。
- 本ディレクトリ: 調査・再現入力・CLI の出力・検査の台本の実行記録。

本番の Rust は追加93行・削除57行（差し引き+36行）。統合テストの Rust は追加209行・削除0行。CLI の入力と期待の4ファイルは計16行の追加。既存のテストと本番の処理の削除・簡素化は対象としていない。`git diff --check` は終了0。

### 完了条件の照合

- 6入力の再現・原因の分類・文脈の2報告経路の一意の特定を終えた。
- 6入力はすべて E0407・型注釈を求める help・位置付きの診断となり、CLI の終了状態はすべて2である。
- 空リストの3入力は、型の確定前は E0407、注釈付き対照は E0474 となることを表で確認した。
- 文脈の2入力の primary はそれぞれ `x` と `Opt.None` である。不要な節を除く修正と新たな既定化はしていない。
- 6入力と注釈付き6対照の表、CLI の golden の一例を追加し、修正前の失敗と修正後の成功を確認した。受理を新しく増やしていない。
- 指定の全件検査・build・clippy・fmt・lib 全件を実行し、失敗で走らなかった後続も補った。実行し残した検査は無い。全件成功とはせず、sandbox の失敗と基準版の反例を上記のとおり報告する。
- 共通の指示10の grep、差分の確認、診断の生成物の照合、test-audit の四つの問いを記録した。
- TODO-337 の内部エラーの不具合は閉じられると判断する。文脈の節を除いて受理する改善と seed 27 の基準版の拒否は、別の課題として取りまとめへ渡す。

20分の上限に達したコマンドは無い。長い検査・Lean のビルド・git の書き込み操作は行っていない。共通の指示12及び checks.md 第2節に従う、取りまとめ側の残る受け入れ条件を次に示す。

| 残る手順 | 担当・条件 | 見込み時間 |
|---|---|---|
| lib の HTTP6件・golden の network10入力・Skill の HTTPサーバ例の再検査と受け入れ | 取りまとめが sandbox の外で成功を確認する。本担当の全件実行は上記で実施済み | 不明 |
| seed 27 の基準版にもある E0474 の取り扱いの判断 | 取りまとめへ同じ入力・基準版との比較結果を渡す。本単位の修正に新たな受理を足さない | 不明 |
