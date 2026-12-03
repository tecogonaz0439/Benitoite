# 群 C のレビューの処置（その1）の結果

## 基準

- 作業ブランチ: `m014/r10a-c-fix`
- 基準のコミット（B_WORK）: `959d8f3d11d287e7bcdc40606b6cfa0a4219a51e`
- 読んだレビュー: `../../reviews/RV-R10a.C.md`

## 処置した所見

### 中4: E0469〜E0473 を名前の章（E03）へ移した

`src/diag/codes.rs` の E03 の章の末尾（E0340 の後）へ五つを順に移した。E0341〜E0345 が空いていることは、移す前に `git grep` で確かめた。文言・ラベルの型板・説明は変えていない。

| 旧 | 新 | 用途 |
|---|---|---|
| E0469 | E0341 | 篩の束縛名が引数名と同じ |
| E0470 | E0342 | 引数の型が後の引数・自分自身を参照 |
| E0471 | E0343 | record の欄の型が後の欄・自分自身を参照 |
| E0472 | E0344 | 篩の束縛名が欄名と同じ |
| E0473 | E0345 | 範囲パラメータを置けない宣言 |

同じ変更で、符号を参照する `src/resolve/lookup.rs`・`src/resolve/walk.rs`・`src/resolve/tests.rs` を直した。`testdata/names/refinement-*` の四つの `.diag.json` は `BENITOITE_GOLDEN_FILTER=testdata/names/refinement- BENITOITE_BLESS=1 cargo test -p benitoite --test golden` で作り直し、差分が `code` の値だけであること（メッセージ・主な位置・補助の位置・終了状態が変わっていないこと）を確かめた。`cargo run -p benitoite --example gen_skill` で `crates/benitoite/skill/references/diagnostics.md` を作り直した。差分は五つの節の移動だけで、内容の変更はない（44 行の追加と 44 行の削除）。`r10a.13`〜`r10a.15` の results.md は記録として書き換えていない。

### 軽5: ラムダの署名の後の `ctx.type_names` を外側へ戻した

`src/resolve/walk.rs` の `resolve_lambda` で、外側の `type_names` を `take` して退避し、ラムダの署名を解いた後に戻すようにした。本体の後でも退避した値を戻す。ラムダの本体を解く間の `refinements` は、関数の本体と同じく偽にした（関数の署名は本体の注釈の篩を辿らない）。本体の後で外側の値へ戻す。

これで、関数の引数の型の篩の述語の中のラムダより後で後の引数を参照した形が E0342 になる。テスト `resolve::tests::lambda_in_refinement_keeps_outer_parameter_scope` を足した。篩の述語の中にラムダを置く構文は既存の式の文法で書ける（`(lambda(q: Integer) return q end lambda) = v and 0 < y`）ので、最も近い形を選ぶ必要はなかった。

### 軽3: 名前解決を通る新しい形が型検査で止まることを固定した

`src/typeck/tests.rs` に `typeck::tests::new_forms_stop_type_checking_with_an_internal_error` を一つ足し、次の六つの形を表の行にした。

- 範囲パラメータを宣言した関数（`File.Read[R]`）
- 範囲パラメータと閉じた原子の混在（`File.Read[R, "/tmp/**"]`）
- 範囲パラメータを宣言した別名
- 関数の引数の篩
- 別名の値引数
- 判定の関数の呼び出し

各行で、名前解決に誤りが無いこと、型検査の診断に処理系の不具合（`ReportKind::Internal`、符号なし）が少なくとも一つあり、その注記がその形の断りの文言であること、全体として誤りが出て受理されないことを確かめる。断りを外す単位は、この表の該当の行を受理の検査へ置き換える（テストのコメントに書いた。作業の ID は書いていない）。

### 軽6: DET-L14 の拒否の例を構文のゴールデンに置いた

`range` の無い `[R: path]` を選んだ。`[range R]` は E0201（`expected `:`, found `]``）になり、種類の欠落を名指ししないためである。`[R: path]` は E0222（`` `path` is not a built-in constraint ``）になり、修正案が `R` を `range R` に置き換える。終了状態は 2 である。

ゴールデンは `crates/benitoite/testdata/syntax/refinement-syntax-det-l14-range-keyword-rejected.{bnt,mode,exit,diag.json}` に置いた。`.bnt` と `.mode` を書いた後に `BENITOITE_GOLDEN_FILTER=refinement-syntax-det-l14 BENITOITE_BLESS=1 cargo test -p benitoite --test golden` で期待を作り、中身を読んで、E0222 の主な位置が `path`、修正案が `range R` の挿入であることを確かめた。群 B のゴールデンには同じ拒否の例が無かった（`testdata/syntax/` の範囲パラメータのゴールデンは受理の二つだけである）。

## 変えたファイル

- `crates/benitoite/src/diag/codes.rs`（符号の移動だけ）
- `crates/benitoite/src/resolve/lookup.rs`（参照する符号）
- `crates/benitoite/src/resolve/walk.rs`（参照する符号、ラムダの文脈の退避と復帰）
- `crates/benitoite/src/resolve/tests.rs`（参照する符号、ラムダのテスト）
- `crates/benitoite/src/typeck/tests.rs`（型検査の断りのテスト）
- `crates/benitoite/skill/references/diagnostics.md`（`gen_skill` の生成物）
- `crates/benitoite/testdata/names/refinement-det-l06-later-parameter.diag.json`
- `crates/benitoite/testdata/names/refinement-r1-binder-reuses-parameter.diag.json`
- `crates/benitoite/testdata/names/refinement-r10-later-field-rejected.diag.json`
- `crates/benitoite/testdata/names/refinement-r5-range-parameter-on-data-rejected.diag.json`
- `crates/benitoite/testdata/syntax/refinement-syntax-det-l14-range-keyword-rejected.bnt`
- `crates/benitoite/testdata/syntax/refinement-syntax-det-l14-range-keyword-rejected.mode`
- `crates/benitoite/testdata/syntax/refinement-syntax-det-l14-range-keyword-rejected.exit`
- `crates/benitoite/testdata/syntax/refinement-syntax-det-l14-range-keyword-rejected.diag.json`

## test-audit の作成時の関門

### `resolve::tests::lambda_in_refinement_keeps_outer_parameter_scope`

1. 守る振る舞い: 関数の引数の型の篩の述語の中のラムダを解いた後も、外側の引数の文脈が残り、ラムダより後の後の引数の参照が E0342 になること。診断の主な位置は参照、補助の位置は引数の宣言である。
2. 現実的な退行: ラムダの署名の後に `type_names` を戻さない（以前のコード）と、ラムダより後の参照が検査されず、診断が出ないので失敗する。
3. 既存のテストが捕まえない理由: 既存の `later_parameter_reference_is_rejected` は述語にラムダを置かない。ラムダの署名を解く経路で外側の文脈が消えることを確かめるテストは無かった。
4. 本番のコードに差し込み口を要するか: 要さない。`resolve_files` の公開の出力と既存の AST を読むだけである。

### `typeck::tests::new_forms_stop_type_checking_with_an_internal_error`

1. 守る振る舞い: 名前解決を通る六つの新しい形が、型検査で処理系の不具合の診断（符号なし・`Internal`）になり、利用者向けの誤りだけを出して受理されることがないこと。範囲付きの型・効果では、この段の断りが無いと `RangeIndex::TOP` として広く読む経路が開く。
2. 現実的な退行: 範囲パラメータ・篩・値引数・判定の関数の断りのいずれかを外すと、その行で期待する注記の内部診断が無くなり失敗する。
3. 既存のテストが捕まえない理由: これらの断りを確かめるテストは無く、results.md の手での確認だけだった。既存の型検査のテストは、断りを外した後の受理や他の型の誤りを見る。
4. 本番のコードに差し込み口を要するか: 要さない。`check_files` の既存の補助と診断の表を読むだけである。

### `testdata/syntax/refinement-syntax-det-l14-range-keyword-rejected`

1. 守る振る舞い: `[R: path]`（`range` の無い範囲パラメータ）が E0222 で拒否され、`range R: path` への修正案が出て、終了状態が 2 になること。
2. 現実的な退行: 構文解析が `range` の無い種類付きの宣言を受け付ける、診断の符号・位置・修正案を変える、終了状態を変える、のいずれかで失敗する。
3. 既存のテストが捕まえない理由: 群 B のゴールデンは受理の二つだけで、DET-L14 の拒否の例が無かった。
4. 本番のコードに差し込み口を要するか: 要さない。CLI の `check` のゴールデンである。

## 途中の検査

| コマンド | 結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | 成功（25.58 秒） |
| `cargo test -p benitoite --lib -- --exact resolve::tests::lambda_in_refinement_keeps_outer_parameter_scope` | `test result: ok. 1 passed` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::new_forms_stop_type_checking_with_an_internal_error` | `test result: ok. 1 passed` |
| `cargo test -p benitoite --lib resolve::` | 56 passed、0 failed（1.32 秒） |
| `cargo test -p benitoite --lib syntax::` | 138 passed、0 failed（2.89 秒） |
| `cargo test -p benitoite --lib typeck::` | 228 passed、0 failed、1 ignored（39.25 秒） |
| `cargo test -p benitoite --test golden --test spec_examples --test declarations --test desugar_export` | declarations 33 passed、desugar_export 49 passed、golden 2 passed、spec_examples 7 passed。失敗 0 |
| `cargo run -p benitoite --example gen_skill` の後の `git status --short crates/benitoite/skill` | `diagnostics.md` だけが変更 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 成功（17.54 秒） |
| `cargo fmt --all -- --check` | 成功（`cargo fmt --all` の後に再実行） |

`git diff 959d8f3d11d287e7bcdc40606b6cfa0a4219a51e -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'` の一致は 0 件であった。本番のコードにもテストにも、この形の追加はない。

## 計画からのずれと申し送り

- 型検査のテストで、範囲付きの効果の二つの形（`File.Read[R]` と混在）は、範囲パラメータの断りの内部診断に加えて、効果の引数の検査の利用者向けの E0513 も出す。テストは「内部診断があり、全体として誤りが出て受理されない」ことを確かめ、「利用者向けの誤りが一つも無い」ことは確かめていない。内部診断だけで止め、E0513 も出さないようにするには `src/typeck/decls.rs` の効果の引数の検査を変える必要があり、この依頼で触ってよいファイルの外である。範囲パラメータの断りを外す単位が、効果の引数の扱いも合わせて直す必要がある。
- DET-L14 の例は E0222（`path` は組込みの制約ではない）で拒否される。専用の DET-L14 の符号ではなく、型パラメータの制約の検査の符号である。修正案は `range R: path` を示す。R60 で文言を見直すとき、この診断が範囲パラメータの書き忘れにも使われることを一覧に加えるとよい。
- `testdata/names/refinement-*` の `.diag.json` は符号だけを変えた。`.bnt`・`.mode`・`.exit` は変えていない。
- `J-R10a-4` の「名前は E04xx」という文面は、実際の `codes.rs` と 02-10 の区分（名前は E03xx、型は E04xx）に合わないままである。この依頼では計画の文書を触らないので、取りまとめが `J-R10a-4` の文面を直すか、例外として記録する必要がある。
- レビューのほかの所見（中1・中2・中3・軽1・軽2・軽7）は、設計者の判断や計画の直しを待つので触っていない。

## 処置（その1）の作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 959d8f3d11d287e7bcdc40606b6cfa0a4219a51e --test golden --test spec_examples --test declarations --test desugar_export`（macOS の `/usr/bin/time -l` を付けて一度） |
| 終了状態 | 0（selected checks passed。lib 1436 件成功） |
| 外側の時間・最大常駐量 | 227.32 秒・2355216384 バイト |
| ヒープの検査 | 対象外。名前解決・診断の符号・テストだけを変え、07-03「四水準の責任と例外」の例外の行に当たらない |

## 処置（その2）

2026-11-09 の設計者の決定に従い、中1と軽7を処置し、軽2 はコードを変えないことを確かめた。

### 中1: 別名の値引数の型から値引数を参照することを禁じた

- `src/resolve/walk.rs` の `alias_body` で、値引数の型を解く間は `ctx.closed_value_params` にその別名の値引数の一覧を置き、値引数の型を解き終えてから本体の前に外す。本体では今までどおり全ての値引数を引ける。
- `src/resolve/lookup.rs` の `Ctx` に `closed_value_params` を足し、`check_later_value` の先頭で、参照がその一覧の値引数なら E0346 を報告する。`type_names` はラムダの署名で入れ替わるが、`closed_value_params` は値引数の型を解き終えるまで残すので、入れ子のラムダの署名や本体でも値引数を参照できない。
- 新しい符号 E0346 を `src/diag/codes.rs` の E03 の章の末尾（E0345 の後）に足した。E0346 が B_WORK で空いていることは `git grep` で確かめた。文言は E0342 に揃え、主文を ``a value parameter type cannot refer to `{name}` here``、主な位置のラベルを `refers to a value parameter`、補助の位置のラベルを `value parameter declared here` とした。設計者の例の主文には名前が無いが、既存の E0342 と同じく参照した名前を示す形にした。
- `resolve::tests::alias_value_parameter_is_visible_in_body` を新しい規則に合わせた。本体では `n` を引けること、値引数の型では後の値引数・前の値引数・自分自身を参照すると E0346 になること、束縛名が値引数の名前と同じなら E0341 のままであることを確かめる。
- ゴールデン `crates/benitoite/testdata/names/refinement-alias-value-parameter-dependency-rejected.{bnt,mode,exit,diag.json}` を足した。前の値引数 `n` を後の値引数 `m` の型で参照する形である。処理系を実行して期待を作り、E0346 の主な位置が `n`、補助の位置が `n` の宣言、終了状態が 2 であることを読んで確かめた。

### 軽7: 範囲パラメータと閉じた原子の混在で閉じた原子を複数書けるようにした

- `src/syntax/parser/types.rs` の `expand_effect` を、角括弧の群を原子ごとに効果へ分ける形に広げた。範囲パラメータの名前は一つずつ、閉じた原子は文字列一つ（path）または文字列とポートの組（endpoint）ごとに分ける。名前と閉じた原子が混ざる群も、要素を落とさずに全ての原子を残す。どの効果の種類かは名前解決が決めるので、ここでは文字列の直後がポートなら endpoint の組、それ以外は一要素として扱う。
- 展開した後の閉じた原子だけの効果は今の閉じた範囲の表に載り、名前だけの効果は載らない。前の処置の `range_parameter_mixes_with_closed_atom` は、三つの効果（閉じた原子、名前、混在の閉じた原子）を見る形に直し、名前を含む群の範囲を表に載せないことと、閉じた原子を捨てないことを保つようにした。
- `resolve::tests::range_parameter_mixes_with_several_closed_atoms` を足した。`File.Read[R, "/a/**", "/b/**"]` が三つの効果に展開され、`R` は範囲パラメータへ解かれ、二つの閉じた原子はそれぞれ `["/a/**"]`・`["/b/**"]` の閉じた範囲として表に載ることを確かめる。endpoint の `Http.Connect[E, "a.example", 443, "b.example", 80..81]` も三つに展開され、二つの組が閉じた範囲として表に載ることを確かめる。
- 構文解析の側の既存テスト `syntax::parser::types::tests::range_parameter_mixes_with_closed_atom_in_brackets` は、一つの効果を期待していたので、名前だけの効果と閉じた原子だけの効果の二つを期待する形に直した。元の群の要素数と、各効果の `selected()` が一要素であることも確かめる。

### 値型の閉じた原子の複数の扱い（確かめの結果）

`Scope.PathIn["/a/**", "/b/**"]` と `Scope.PathIn[R, "/a/**", "/b/**"]` を CLI の `check` で確かめた。どちらも E0520（``invalid scope arguments for `Scope.PathIn` (expected exactly one path string literal)``）で拒否され、閉じた原子だけの値型でも複数は書けない。値型は一つの型を複数に展開できないので、混在の値型も今のとおり誤りのままにした。効果の混在だけを原子ごとに展開する。この結果をここに記録する。

### 軽2: record の後ろの欄との同名（コードの変更なし）

設計者の決定どおり、record の欄の篩の束縛名を後の欄の名前とも照合して E0344 にする今の扱いを保つ。コードは変えていない。

### 変えたファイル（その2）

- `crates/benitoite/src/diag/codes.rs`（E0346 の行だけ。その1の移動はそのまま）
- `crates/benitoite/src/resolve/lookup.rs`
- `crates/benitoite/src/resolve/walk.rs`
- `crates/benitoite/src/resolve/tests.rs`
- `crates/benitoite/src/syntax/parser/types.rs`
- `crates/benitoite/skill/references/diagnostics.md`（`gen_skill` の生成物。E0346 の 9 行の追加だけ）
- `crates/benitoite/testdata/names/refinement-alias-value-parameter-dependency-rejected.bnt`
- `crates/benitoite/testdata/names/refinement-alias-value-parameter-dependency-rejected.mode`
- `crates/benitoite/testdata/names/refinement-alias-value-parameter-dependency-rejected.exit`
- `crates/benitoite/testdata/names/refinement-alias-value-parameter-dependency-rejected.diag.json`

### test-audit の作成時の関門（その2）

#### `resolve::tests::alias_value_parameter_is_visible_in_body`（直したテスト）

1. 守る振る舞い: 別名の本体では値引数を値として引けること。値引数の型では前の値引数・後の値引数・自分自身のいずれも参照できず、E0346 になること。束縛名と値引数の同名は E0341 のままであること。
2. 現実的な退行: 値引数の型を解く間の閉じた一覧を外すと、前の値引数の参照が通る（以前の実装は前の値引数を許していた）。本体の前に一覧を外し忘れると、本体の値引数の参照が誤りになる。
3. 既存のテストが捕まえない理由: 以前のテストは「前の値引数は型で参照できる」という規則を確かめており、新しい規則では逆になる。本体の参照と型の参照を同じテストで対照にする必要がある。
4. 本番のコードに差し込み口を要するか: 要さない。`resolve_files` の公開の出力と AST を読むだけである。

#### `resolve::tests::range_parameter_mixes_with_several_closed_atoms`（足したテスト）

1. 守る振る舞い: 名前と複数の閉じた原子を含む効果の角括弧が、原子ごとの効果に展開されること。名前は範囲パラメータへ解け、閉じた原子はそれぞれ閉じた範囲として表に載り、名前だけの効果は表に載らないこと。path と endpoint の両方を確かめる。
2. 現実的な退行: 混在の群を展開しない（E0520 になる）、閉じた原子を一つだけ残して他を捨てる、名前の効果に閉じた範囲を載せる、endpoint の組を壊す、のいずれかで失敗する。
3. 既存のテストが捕まえない理由: 既存の `range_parameter_mixes_with_closed_atom` は閉じた原子が一つだけの混在を見る。複数の閉じた原子と endpoint の混在は、前の実装では E0520 になっていた。
4. 本番のコードに差し込み口を要するか: 要さない。`resolve_files` の公開の出力と AST を読むだけである。

#### `syntax::parser::types::tests::range_parameter_mixes_with_closed_atom_in_brackets`（直したテスト）

1. 守る振る舞い: 名前と閉じた原子の混在の角括弧が、名前だけの効果と閉じた原子だけの効果に分かれ、どちらも元の群の要素を保持すること。
2. 現実的な退行: 展開をやめて一つの効果に戻す、要素の区間を誤る、閉じた原子を落とす、のいずれかで失敗する。
3. 既存のテストが捕まえない理由: 前のテストは一つの効果を期待しており、展開の規則が変わったことを検出できなかった。
4. 本番のコードに差し込み口を要するか: 要さない。構文解析の公開の入口で AST を読むだけである。

#### `testdata/names/refinement-alias-value-parameter-dependency-rejected`

1. 守る振る舞い: 前の値引数を後の値引数の型で参照する形が E0346 で拒否され、主な位置が参照、補助の位置が値引数の宣言、終了状態が 2 になること。
2. 現実的な退行: 値引数の型の参照を許す、符号・位置・終了状態を変える、のいずれかで失敗する。
3. 既存のテストが捕まえない理由: 値引数の型の参照を拒否するゴールデンは無かった。単体テストと重なるが、CLI の診断 JSON と終了状態を固定する役割がある。
4. 本番のコードに差し込み口を要するか: 要さない。CLI の `check` のゴールデンである。

### 途中の検査（その2）

| コマンド | 結果 |
|---|---|
| `cargo build -p benitoite --all-targets` | 成功（25.60 秒） |
| `cargo test -p benitoite --lib -- --exact resolve::tests::alias_value_parameter_is_visible_in_body` | `test result: ok. 1 passed` |
| `cargo test -p benitoite --lib -- --exact resolve::tests::range_parameter_mixes_with_several_closed_atoms` | `test result: ok. 1 passed` |
| `cargo test -p benitoite --lib -- --exact resolve::tests::range_parameter_mixes_with_closed_atom` | `test result: ok. 1 passed` |
| `cargo test -p benitoite --lib -- --exact syntax::parser::types::tests::range_parameter_mixes_with_closed_atom_in_brackets` | `test result: ok. 1 passed` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::new_forms_stop_type_checking_with_an_internal_error` | `test result: ok. 1 passed` |
| `cargo test -p benitoite --lib resolve::` | 57 passed、0 failed（1.33 秒） |
| `cargo test -p benitoite --lib syntax::` | 138 passed、0 failed（2.91 秒） |
| `cargo test -p benitoite --lib typeck::` | 228 passed、0 failed、1 ignored（41.09 秒） |
| `cargo test -p benitoite --test golden --test spec_examples --test declarations --test desugar_export --test scoped_calls --test scope_annotations` | declarations 33、desugar_export 49、golden 2、scope_annotations 18、scoped_calls 34、spec_examples 7。すべて失敗 0 |
| `cargo run -p benitoite --example gen_skill` の後の `git status --short crates/benitoite/skill` | `diagnostics.md` だけが変更（E0346 の 9 行の追加） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 成功（30.18 秒） |
| `cargo fmt --all -- --check` | 成功（`cargo fmt --all` の後に再実行） |

`git diff 959d8f3d11d287e7bcdc40606b6cfa0a4219a51e -- crates/benitoite | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'` の一致は、`crates/benitoite/src/resolve/tests.rs` の新しいテストの `.expect()` だけであった。テストの失敗を panic で表すための許可の範囲にあり、本番のコードには無い。

### ずれと申し送り（その2）

- 値型の閉じた原子の複数は、閉じた原子だけでも混在でも E0520 のままにした。値型は一つの型を複数に展開できないためである。効果の混在だけを展開する。この扱いを変えるなら、値型の意味（複数の範囲の積か和か）を決める必要がある。
- 構文解析の既存テストを、一つの効果から二つの効果の期待へ直した。展開の規則が変わったためであり、テストを通すために検査を緩めたのではない。
- E0346 の主文は設計者の例に名前を加えた形にした。E0342 と同じく、どの名前を参照したかを診断に示すためである。
- 値引数の型の中の入れ子のラムダの署名・本体でも、`closed_value_params` によって値引数の参照を E0346 にする。この経路専用のテストは足していないが、値引数の型を解いている間は一覧を残す作りである。
- レビューのほかの所見（中2・中3・軽1・軽4・情報）は、この依頼では触っていない。

## 処置（その2）の作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base dc3f689e4 --test golden --test spec_examples --test declarations --test desugar_export --test scoped_calls --test scope_annotations`（macOS の `/usr/bin/time -l` を付けて一度。最初の起動は取りまとめのシェルの引数の展開の誤りで終了2になり、検査は走らなかった） |
| 終了状態 | 0（selected checks passed） |
| 外側の時間・最大常駐量 | 257.84 秒・1872461824 バイト |
| ヒープの検査 | 対象外 |

取りまとめの点検: `expand_effect` の新しい展開は、名前・閉じた原子のどの要素も落とさず、形の誤った群（ポートの無い host、文字列の無いポートなど）は展開の後も名前解決が E0520 で断る。受理を広げる経路は無い。
