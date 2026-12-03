# R30.11a 実装の結果

2026-11-17。担当は Codex。以下のコマンドの作業ディレクトリは `<repo>` である。シェルからの実行には `rtk proxy` を付け、Cargo の生の出力を記録した。

## 基準と変更

基準 B_WORK は `309d909d515f560c894fa07de1469f481cd5b674`。開始時の HEAD と一致し、開始時の `git diff --stat` は出力なしだった。git の書き込み操作は行っていない。依頼の写しと detail.md 第5.0節・units.md の冒頭および R30.11a の節に食い違いは無かった。取りまとめの補足に従い、work は取りまとめが実行する。

| ファイル（`crates/benitoite/` からの相対パス） | 変更と理由 |
|---|---|
| `src/typeck/effects/declarations.rs` | `check_uses` のキーに宣言本体と同じ範囲の添字を使う。同じ名前でも R と S は別の原子とし、同じ原子の E0419 と修正案は保つ |
| `src/typeck/decls.rs` | 既存の範囲の読み取りを `effect_range_index` へ抽出し、宣言本体と重複検査で共用する。単位の名指しの外の読者の追随として、取りまとめの許可の範囲で変更した。読み取りの規則・診断・受理の規則は変えていない |
| `src/typeck/effects/tests.rs` | 指定の二つの表の試験を追加。宣言の受理と重複の拒否、原子ごとの被覆を型検査の入口から確かめる |
| `src/vm/tests.rs` | 既存の観測用のソースに `bothRead` を追加し、指定の観測表に同じ効果の二範囲の受け渡しと S が無い宣言の拒否を追加 |

起点付き・secrets は `RangeIndex` のまま比較する。範囲を読めなければ重複検査で仮の原子を作らず、宣言本体の既存の診断へ進む。型の名前を File の範囲引数に置く行は、設計書 02-04「範囲引数の解決」で定める E0520 を確認する。範囲の群の解決が欠けた場合の既存の内部診断も保つ。範囲を Top・絶対形・空の列へ変える処理は追加していない。

固定署名の変更、誤りの構成子の追加、後の単位向けの項目、`#[cfg(test)]` の追加、`#[allow(dead_code)]` の追加は無い。再帰の関数に局所や欄を追加していない。

## 原子の同一性を使う読者の点検

次の検索で、名前だけを取り出す候補を数えた。最終差分での出力は43行・12ファイルである。候補の全行を末尾に記録する。

```sh
git grep -n -E 'same_effect_name|same_name\(|EffectName::(Builtin|User)\([^,]+, _\)' -- crates/benitoite/src
```

集合の処理は次の検索と各関数の読み取りで追った。

```sh
git grep -n -E '(names|handled|effect).*(retain|filter|find|dedup|binary_search)|same_effect_name|same_name\(' -- crates/benitoite/src/types crates/benitoite/src/typeck crates/benitoite/src/ir
```

| 箇所 | 確認した内容と処置 |
|---|---|
| `EffectName::covers`・`covers_at_clause_boundary`、`EffectSet::covers`・`covers_at_clause_boundary` | 名前と添字で一原子ずつ比較する。Lean の `Atom.Covers`・`Eff.Covers` に対応する。変更不要 |
| `EffectSet::insert_name`・`union`・`is_subset` | 添字を含む `EffectName` の構造等号と順序を使う。名前だけで統合しない。変更不要 |
| `EffectName`・`EffectSet` の `instantiate_indices`・`instantiate_ranges` | 各原子を別々に具体化して挿入する。同じ具体化結果になった原子だけを重複除去する。Lean の `Atom.instR`・`instAtoms_spec` に対応する。変更不要 |
| `typeck/effects/declarations.rs::check_uses` | 固定範囲は元からキーに含んでいたが、範囲変数は Top のままだった。本変更で宣言本体の読み取りと共用する |
| `typeck/effects/handle.rs::select`・`same_name` | 全操作を処理し、発行元が無い効果について、保護本体の同名の原子を全て列挙して `handled` に挿入する。名前だけで一つにまとめない。Lean の `handled` は同名の全添字を扱うので、この名前の比較は維持する |
| `typeck/effects/handle.rs` の本体の制約、`solve.rs::includes`・`effect_accepts` | `Structural` の差し引きは `handled` に含まれる原子の構造の所属で判定する。`Cover` は一つの外側の原子による被覆で判定する。変更不要 |
| `ir/desugar/effects.rs::without` | `removed.names.contains(n)` で各原子を差し引く。変更不要 |
| `ir/check.rs::handle` | 型検査と同様に、全操作を処理した同名の原子を全て列挙する。添字の列を潰さない。変更不要 |
| `types/signature.rs::clause_ranges` | 同名の候補の二個目まで調べ、一つの閉じた原子の場合だけ狭い範囲を選ぶ。複数なら従来の Top の節で扱う。`CheckHandler.clauseRangeCheck`・`clauseIxCheck` の規則であり変更しない。原子の集合そのものは保つ |
| `typeck/calls.rs::collect_effect_ranges`・`same_effect_name` | 潜在効果から範囲変数の候補を集める際、同名でも異なる添字の候補が複数あれば `CandidateConflict`（E0520）とする。最初の候補を採らない。推論の受理の規則は今回変更しない |
| `typeck/solve.rs` の `same_named` | 被覆に失敗した後の診断で、同名の宣言の上限と位置を全て示すための比較である。受理や差し引きには使わない |
| `typeck/solve.rs::widen_clause_atom`、`typeck/effects/handle.rs::widen_clause_ranges`、`ir/desugar/effects.rs::widen_clause_atoms` | 今閉じる節が束縛した剛な範囲だけを既存の境界の規則で扱う。通常の関数の R・S や固定の起点付き・secrets の原子をまとめない。変更不要 |
| `typeck/decls.rs`、`types/signature.rs::effects_valid` | 名前から要求する範囲の種類を引く。添字は別途検査する。変更不要 |
| `types/mod.rs` の型の表示、`typeck/effects/declarations.rs` の入口の制約と名前の表示 | 名前を取り出した後も添字付きの各原子を使う。変更不要 |
| `cli/inspection.rs` | 実行前の契約で、操作の一覧は効果 ID を重複除去し、上限は別の `bounds` へ各原子の範囲を保存する。読めない上限は既存の `InternalError`。今回変更しない |
| `bytecode/codegen/tables.rs` | 操作の実行時の識別子を作るために名前を読む。範囲の値は別の隠れた引数で渡す。変更不要 |
| `typeck/tests/refinement.rs` | 試験の出力を読む分岐。今回変更不要 |

Lean の対応は `ScopeSyntax.lean` の `Atom`、`Types.lean` の `EffR`、`Atoms.lean` の被覆と具体化、`Le.lean` の `Eff.Covers`、`HandlerContracts.lean` の `handled`、`Surface/Syntax.lean` の宣言の `eff : Eff` を読んで確認した。Lean の定義は変更していない。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   宣言の試験は、同じ効果の別の原子を受理し、同じ原子の重複を E0419 で断る契約を守る。被覆の試験は、R の宣言で S の要求を覆えない契約を守る。VM の既存の観測表への追加は、同じ効果の二つの範囲を逆順で二度具体化しても、組込みへ渡る列と順序が変わらないことを守る。同じ表の拒否の行は、S が無いソースが実行前に止まることを確かめる。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   範囲変数を読み落として Top のまま重複判定する、重複検査を全て外す、被覆を効果名だけで判定する、具体化で最初の同名原子だけを残す、隠れた範囲の引数を逆順や前の呼び出しの値で渡す、といった退行で失敗する。修正前のコードで指定の三試験が E0419 により失敗し、修正後に通ることを確かめた。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存の重複検査は無範囲の同名原子を扱い、R と S の違いを確かめていなかった。既存の二範囲の観測は File.Read[R]・File.Write[S] を使っており、同じ効果の二原子が宣言から実行まで保たれることを確かめられなかった。型検査の受理・拒否は指定の二つの表へまとめ、実行時の列の保持は既存の VM の観測表へ行を加えた。読み込みから VM までは本物を使い、既存の外部 IO の観測の仕組みを共用する。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。追加した `effect_range_index` は本番の宣言と重複検査が実際に共用する。試験専用の本番の経路や公開 API は加えていない。

既存の試験の削除、ignore の追加、既存の期待値の変更は無い。追加の不正入力の行では当初 E0513 と書いたが、設計書 02-04「範囲引数の解決」の「File に型引数を書いた場合……は E0520」と照合し、E0520 に訂正した。本番のコードはその訂正に合わせて変えていない。深い入れ子や長い列の試験は追加していない。追加の試験の実行時間は下記の完全名の出力を参照する。10秒を超える追加の試験は無いため、長い試験への分類と gc-stress 用の大きさの調整は不要である。

## 表の行

### same_effect_with_distinct_ranges_is_accepted（10行）

| 行 | 入力の特徴 | 期待 |
|---|---|---|
| distinct variables | File.Read[R]・File.Read[S] | 受理、原子は2個 |
| distinct paths | File.Read["/a/**"]・File.Read["/b/**"] | 受理、原子は2個 |
| top and variable | File.Read・File.Read[R] | 受理、原子は2個 |
| distinct bases | cwd と root の同じ残りのパターン | 受理、原子は2個 |
| secrets and path | secrets と絶対形のパス | 受理、原子は2個 |
| duplicate variable | R が2回 | E0419 |
| duplicate path | /a/** が2回 | E0419 |
| duplicate base | cwd の同じパターンが2回 | E0419 |
| duplicate secrets | secrets が2回 | E0419 |
| invalid range argument | File.Read[Integer]・File.Read[R] | E0520 |

### distinct_range_atoms_are_covered_one_by_one（5行）

| 行 | 宣言と本体 | 期待 |
|---|---|---|
| R alone | R だけを宣言し R を読む | 受理 |
| S missing | R だけを宣言し S を読む | E0519 |
| both ranges | R・S を宣言し両方を読む | 受理 |
| S in second atom | R・S を宣言し S を読む | 受理 |
| R missing | S だけを宣言し R を読む | E0519 |

### hidden_ranges_reach_builtin_in_order（7行）

| 行 | 期待する観測または診断 |
|---|---|
| same call site | /a/**、/b/** |
| two parameters（既存） | 読み取りは /a/**、/b/**。書き込みは /b/**、/a/** |
| same effect with two parameters（追加） | 読み取りは /a/**、/b/**、/b/**、/a/**。書き込みは無し |
| same effect missing S（追加） | bothRead の宣言から S を外すと E0519、プログラム無し |
| function values reversed | /b/**、/a/** |
| builtin values reversed | /b/**、/a/** |
| lambda captures | /b/**、/a/** |

受理の行は既存の実行器による IO の Direct・Request の両方式を使う。新しい行のコメントに Lean の定義名を記した。gc-stress 機能を付けた Cargo の実行は未実施である。

## 検査の出力

### 修正前の再現

本番の変更を入れる前に、試験だけを追加した状態で次を実行した。各ログで E0419 を確認した。

```sh
cargo test -p benitoite --lib -- --exact typeck::effects::tests::same_effect_with_distinct_ranges_is_accepted
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2053 filtered out; finished in 0.12s
```

```sh
cargo test -p benitoite --lib -- --exact typeck::effects::tests::distinct_range_atoms_are_covered_one_by_one
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2053 filtered out; finished in 0.25s
```

```sh
cargo test -p benitoite --lib -- --exact vm::tests::hidden_ranges_reach_builtin_in_order
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2053 filtered out; finished in 0.13s
```

### 完了条件の完全名での確認

三件とも済み。表の全行は上の一覧のとおりである。

```sh
cargo test -p benitoite --lib -- --exact typeck::effects::tests::same_effect_with_distinct_ranges_is_accepted
```

```text
test typeck::effects::tests::same_effect_with_distinct_ranges_is_accepted ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2053 filtered out; finished in 0.86s
```

```sh
cargo test -p benitoite --lib -- --exact typeck::effects::tests::distinct_range_atoms_are_covered_one_by_one
```

```text
test typeck::effects::tests::distinct_range_atoms_are_covered_one_by_one ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2053 filtered out; finished in 0.40s
```

```sh
cargo test -p benitoite --lib -- --exact vm::tests::hidden_ranges_reach_builtin_in_order
```

```text
test vm::tests::hidden_ranges_reach_builtin_in_order ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2053 filtered out; finished in 1.21s
```

### 指定の grep

```sh
git diff 309d909d515f560c894fa07de1469f481cd5b674 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

```diff
+                .unwrap();
```

1行。`typeck/effects/tests.rs` の `same_effect_with_distinct_ranges_is_accepted` 内で、検査が成功した宣言の表を読む箇所だけである。試験のモジュールの外は0行、数値の `as` の追加も0行である。

### 最終状態の局所の検査

試験の追加行の診断を訂正した後の結果である。最初の fmt の確認には差があり、`cargo fmt --all` で整えた。最終の fmt は出力なしで成功した。

```sh
cargo build -p benitoite --all-targets
```

```text
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.10s
```

```sh
cargo clippy -p benitoite --all-targets -- -D warnings
```

```text
Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.15s
```

```sh
cargo fmt --all -- --check
```

```text
出力なし（終了0）
```

### 途中と最後の lib 全件・効果の試験

途中の効果の試験は終了0、lib 全件は sandbox の既知の失敗だけだった。

```sh
cargo test -p benitoite --lib typeck::effects
```

```text
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 2015 filtered out; finished in 3.40s
```

```sh
cargo test -p benitoite --lib
```

```text
test result: FAILED. 2015 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 104.54s
```

```sh
cargo test -p benitoite --lib
```

```text
test result: FAILED. 2015 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 105.58s
```

```sh
cargo test -p benitoite --lib typeck::effects
```

```text
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 2015 filtered out; finished in 3.43s
```

lib 全件の6件は **sandbox の既知の失敗** である。全て `Operation not permitted`（os error 1）によるソケット操作の拒否だった。失敗の全行は次のとおりであり、その他の失敗は0件である。lib の終了状態は101であり、「全件成功」とは記録しない。

```text
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
```

`stages_fit_the_measured_stack_*` は途中と最終の lib 全件で実行した。最終の出力は次のとおりである。既定で実行する5件は成功、既存の長い5件は ignore のままであり、ignore を付け足していない。

```text
test pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences ... ignored, long: wide expressions require repeated type and liveness traversal
test pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks ... ignored, long: nested Lazy types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_records ... ignored, long: nested record types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_through_nested_lists ... ignored, long: nested list types and pattern coverage are expensive
test pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns ... ignored, long: nested pattern coverage is expensive
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
```

### 差分の点検

`git diff --check` は終了0、出力なしだった。本番のコードは26行追加・15行削除、試験は181行追加・8行削除である（Rust の4ファイルの `git diff --numstat`）。試験の削除行は既存の観測表の期待文字列を `Some` に包む変更とループの共用部分の変更であり、期待する文字列・既存の行・アサーションを減らしていない。

一つのコマンドが20分を超えた実行は無い。最終の lib 全件は105.58秒、指定の完全名の最長は1.21秒だった。work・change・release、Lean のビルド、統合テスト、機能を付けた Cargo の実行は未実施であり、本単位の担当範囲の外である。


## 計画からのずれと申し送り

名指しの外の `src/typeck/decls.rs` は、取りまとめの「読者の追随の許可」に従って変更した。既存の読み取りを共用するための抽出であり、新しい受理の規則は加えていない。その他の本番の読者に変更は不要だった。

全く同じ原子の重複は E0419 のままである。同じ名前の潜在効果から範囲を一意に推論できない場合の E0520 も維持した。署名の固定を外す必要や停止条件に当たる変更は無かった。work と sandbox 外での HTTP 6件の確認は取りまとめの担当である。

## 名前を取り出す候補の全行

```text
crates/benitoite/src/bytecode/codegen/tables.rs:278:            EffectName::User(_, _) => op
crates/benitoite/src/bytecode/codegen/tables.rs:283:            EffectName::Builtin(id, _) => {
crates/benitoite/src/cli/inspection.rs:182:                        EffectName::Builtin(id, _) if effect.indices_valid(0) => {
crates/benitoite/src/ir/check.rs:1717:                        (EffectName::Builtin(a, _), EffectName::Builtin(b, _)) => a == b,
crates/benitoite/src/ir/check.rs:1718:                        (EffectName::User(a, _), EffectName::User(b, _)) => a == b,
crates/benitoite/src/ir/check.rs:1719:                        (EffectName::Builtin(_, _), EffectName::User(_, _))
crates/benitoite/src/ir/check.rs:1720:                        | (EffectName::User(_, _), EffectName::Builtin(_, _)) => false,
crates/benitoite/src/ir/desugar/effects.rs:543:                EffectName::Builtin(id, _) => {
crates/benitoite/src/ir/desugar/effects.rs:546:                EffectName::User(id, _) => {
crates/benitoite/src/typeck/calls.rs:3158:fn same_effect_name(
crates/benitoite/src/typeck/calls.rs:3164:            crate::types::EffectName::Builtin(left, _),
crates/benitoite/src/typeck/calls.rs:3165:            crate::types::EffectName::Builtin(right, _),
crates/benitoite/src/typeck/calls.rs:3167:        (crate::types::EffectName::User(left, _), crate::types::EffectName::User(right, _)) => {
crates/benitoite/src/typeck/calls.rs:3187:            if !same_effect_name(expected_name, actual_name) {
crates/benitoite/src/typeck/decls.rs:1076:                        if let EffectName::Builtin(effect, _) = &name
crates/benitoite/src/typeck/effects/declarations.rs:144:                        EffectName::User(id, _)
crates/benitoite/src/typeck/effects/declarations.rs:163:                        EffectName::Builtin(b, _) if main && b != BuiltinEffectId::IO_ALL => {
crates/benitoite/src/typeck/effects/declarations.rs:184:                        EffectName::Builtin(_, _) | EffectName::User(_, _) => {}
crates/benitoite/src/typeck/effects/declarations.rs:390:        EffectName::Builtin(b, _) => {
crates/benitoite/src/typeck/effects/declarations.rs:414:                                    Some(EffectName::Builtin(other, _)) if other == *b
crates/benitoite/src/typeck/effects/declarations.rs:445:        EffectName::User(id, _) => {
crates/benitoite/src/typeck/effects/handle.rs:77:                if same_name(atom, &effect.name) {
crates/benitoite/src/typeck/effects/handle.rs:226:            EffectName::Builtin(id, _) => EffectName::Builtin(*id, index),
crates/benitoite/src/typeck/effects/handle.rs:227:            EffectName::User(id, _) => EffectName::User(*id, index),
crates/benitoite/src/typeck/effects/handle.rs:767:fn same_name(left: &EffectName, right: &EffectName) -> bool {
crates/benitoite/src/typeck/effects/handle.rs:769:        (EffectName::Builtin(left, _), EffectName::Builtin(right, _)) => left == right,
crates/benitoite/src/typeck/effects/handle.rs:770:        (EffectName::User(left, _), EffectName::User(right, _)) => left == right,
crates/benitoite/src/typeck/effects/handle.rs:771:        (EffectName::Builtin(_, _), EffectName::User(_, _))
crates/benitoite/src/typeck/effects/handle.rs:772:        | (EffectName::User(_, _), EffectName::Builtin(_, _)) => false,
crates/benitoite/src/typeck/solve.rs:4227:                            (EffectName::Builtin(a, _), EffectName::Builtin(b, _)) => a == b,
crates/benitoite/src/typeck/solve.rs:4228:                            (EffectName::User(a, _), EffectName::User(b, _)) => a == b,
crates/benitoite/src/typeck/solve.rs:4246:                                EffectName::Builtin(BuiltinEffectId::HTTP_CONNECT, _) => {
crates/benitoite/src/typeck/solve.rs:4249:                                EffectName::Builtin(BuiltinEffectId::FILE_WRITE, _) => "top_write",
crates/benitoite/src/typeck/solve.rs:4351:                let name = if let Elem::Name(name @ EffectName::Builtin(b, _)) = &elem
crates/benitoite/src/typeck/solve.rs:4648:        EffectName::Builtin(id, _) => {
crates/benitoite/src/typeck/solve.rs:4651:        EffectName::User(id, _) => EffectName::User(*id, crate::types::builtin::RangeIndex::TOP),
crates/benitoite/src/typeck/tests/refinement.rs:2429:            EffectName::Builtin(_, _) | EffectName::User(_, _) => None,
crates/benitoite/src/types/mod.rs:1663:                        EffectName::Builtin(id, _) => {
crates/benitoite/src/types/mod.rs:1666:                        EffectName::User(id, _) => names
crates/benitoite/src/types/signature.rs:109:                EffectName::Builtin(id, _) => id.scope_kind(),
crates/benitoite/src/types/signature.rs:110:                EffectName::User(_, _) => None,
crates/benitoite/src/types/signature.rs:388:        } else if let [EffectName::Builtin(name, _)] = scheme.effects.names.as_slice() {
crates/benitoite/src/types/signature.rs:391:                EffectName::Builtin(_, _) | EffectName::User(_, _) => None,
```

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。重複の判定は効果の名前と範囲の添字の組で行い、全く同じ原子の重複は E0419 のままである。被覆・差し引き・ハンドラは原子ごとに扱っており、R の宣言で S の要求を覆わないことを `distinct_range_atoms_are_covered_one_by_one` と VM の観測の表の拒否の行が確かめる。sandbox の外で、統合テストの全てを含む自動の選択の work（`scripts/check.sh --level work --base 309d909d515f560c894fa07de1469f481cd5b674`）を走らせ、終了 0、外側 613 秒だった。
