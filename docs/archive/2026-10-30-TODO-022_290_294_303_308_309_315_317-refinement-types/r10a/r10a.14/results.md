# R10a.14 の結果

2026-11-09。別名の値引数と record の前の欄を、名前解決が型の中の値の名前として引くようにした。別名の右辺の篩と record の欄の型の篩の断りを外し、値引数の型からは前の値引数だけを、本体からは全ての値引数を引けるようにした。record の欄の型からは前の欄だけを引き、後の欄と自分自身は E0471、篩の束縛名と欄名の同名は E0472 で拒む。

## 1. 基準と変えたファイル

- B_WORK: `4306432b95b3a00cea357cb948ee819c354df7b6`
- ブランチ: `m014/r10a.14`
- 追跡しているファイルの変更: 5。ほかに `testdata/names/` の新しいゴールデン 1 ケース（4 ファイル）と、この `results.md` を新規に作った。
- `git diff <B_WORK> --stat -- crates/benitoite` は 5 ファイル・274 行の追加・49 行の削除である（新しいゴールデンと `results.md` は未追跡なので含まない）。

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/resolve/walk.rs` | 別名の値引数と record の欄を、値の名前の段を作って辿る。`alias_body`・`record_fields` を足し、`refinement_binder` が値の一覧の種類に応じた符号を選ぶ。`parameter_bindings` を `value_bindings` に広げた |
| `crates/benitoite/src/resolve/lookup.rs` | `TypeNames` の一覧を引数に限らず値一般に広げ、`ValueScope`・`ValueBinding` を足した。`check_later_parameter` を `check_later_value` にして、引数なら E0470、欄なら E0471 を出す |
| `crates/benitoite/src/resolve/tests.rs` | 完了条件の単体テスト 3 件と、欄名と束縛名の同名を確かめる 1 件を足した。別名・record の宣言を引く試験用の補助を足した |
| `crates/benitoite/src/diag/codes.rs` | E0471・E0472 の行を足した（ほかの行は変えていない） |
| `crates/benitoite/skill/references/diagnostics.md` | `cargo run -p benitoite --example gen_skill` で作り直した（E0471・E0472 の 18 行の追加だけ） |

`resolve/scope.rs` と `resolve/text.rs` は変えていない。名前を引く順の実装と `text` の定数はこの単位では要らなかった。

## 2. 名前を引く順の実装

名前は、内側から、篩の束縛名、その宣言の値の名前（引数・値引数・欄）、同じモジュールのトップレベルの定数・関数の順に引く。篩の束縛名の段は述語の中だけに積むので、基の型からは見えない。

### 2.1 別名の値引数

`walk::alias_body` が次の順に処理する。

1. `ctx.refinements` を真にし、値引数の名前のための段を一段積む。
2. `parameters` で値引数の束縛を宣言順に作る（重複した名前は関数の引数と同じ E0310）。
3. `TypeNames` に値引数の一覧と「今どの値引数の型を解いているか」を置く。
4. 各値引数の型を、その位置を `current` にして辿る。前の値引数への参照はその束縛に解け、後の値引数と自分自身への参照は E0470 になる。
5. `current` を `None` に戻し、別名の本体の型を辿る。本体の篩からは全ての値引数を引ける。
6. `TypeNames` と段を降ろす。

値引数の束縛の種類は `BindingKind::Local(LocalKind::Param)` にした。関数の引数と同じく、型の中の値としてだけ見える名前であり、新しい束縛の種類を足すと `BindingKind` を網羅する腕が単位の外のファイルに及ぶためである。値引数の型の中の束縛名の同名は、関数の引数と同じ E0469 で拒む（`TypeNames` の一覧が値引数であるため）。

別名の適用の値引数（`Window[Integer](3)` の `3`）は、この単位の対象ではない。`TypeExpr::Named` の値引数の適用は従来どおり処理系の不具合として断る（展開は後の単位）。

### 2.2 record の欄

`walk::record_fields` が次の順に処理する。

1. `ctx.refinements` を真にし、欄の名前のための段を一段積む。
2. 宣言の収集が作った欄の束縛（`BindingKind::Field { record, index }`）を、欄の名前でその段に置く。
3. `TypeNames` に欄の一覧と「今どの欄の型を解いているか」を置く。
4. 各欄の型を、その位置を `current` にして辿る。前の欄への参照は欄の束縛に解け、後の欄と自分自身への参照は E0471 になる。
5. `TypeNames` と段を降ろす。

欄の型の基底の型も同じ段で辿るので、基底の中に入れ子で書いた篩からも前の欄を引ける。欄の束縛は収集の段で作ったものをそのまま使うので、参照の表は欄の宣言のノードを指す。

篩の束縛名と欄名の同名は、全ての欄の名前と照合して E0472 で拒む（関数の引数と同じく、後の欄の名前とも照合する）。述語の中の小文字の名前は内側の束縛名から引くので、欄と同じ名前にすると欄を指すつもりの名前が束縛名に隠れるためである。

### 2.3 値の一覧の種類と診断

`lookup::TypeNames` に `ValueScope` を持たせ、一覧が関数・別名の引数か record の欄かを区別した。`check_later_value` は参照が一覧の位置 `current` 以前かを調べ、引数なら E0470、欄なら E0471 を出す。`refinement_binder` は同名の値を見つけたとき、引数なら E0469、欄なら E0472 を出す。参照は解けた束縛を参照の表に載せたうえで誤りにするので、名前を捨てて受理する形にはしていない。

## 3. 割り当てた符号と理由

`diag/codes.rs` の名前の章（E04xx）の空き番号のうち、E0470 の次の二つを割り当てた。行の追加だけを行い、ほかの符号の行は変えていない。

| 符号 | 文言 | 理由 |
|---|---|---|
| E0471 | the type of a record field cannot refer to `{name}` here | record の欄の型は前の欄だけを参照できる。E0470 の文言は「引数の型」であり、欄には意味が合わない |
| E0472 | the refinement binder `{name}` has the same name as a field | 篩の束縛名と欄名の同名。E0469 の文言は「引数と同じ名前」であり、欄には意味が合わない |

E0469 は別名の値引数にはそのまま使える（値引数は「引数」であり、E0469 の意味が合う）。E0470 も別名の値引数の型にそのまま使える。どちらも主な位置のラベルと、宣言の位置を示す補助のラベル `declared` を持つ。文言は既存の書き方に揃えた最小のものであり、R60 で見直す。

## 4. 外した断りと残した断り

| 位置 | この単位の扱い | 根拠 |
|---|---|---|
| 型の別名の右辺 | **断りを外した**。値引数を宣言順に束縛し、本体の篩から全ての値を引く | 依頼の「別名の右辺の篩の名前解決の断りを外す」 |
| 型の別名の値引数の型 | **断りを外した**。前の値引数だけを値として引く | 依頼の「値引数の型の中の篩は、関数の引数と同じく前の値引数だけ」 |
| record の欄の型 | **断りを外した**。前の欄だけを値として引く | 依頼の「record の前の欄」 |
| 型の別名の値引数の適用（`Window[Integer](3)`） | **残した**（処理系の不具合の報告） | 値引数の展開は後の単位。ここで値を落とすと別名の意味が変わる |
| data の構成子の欄の型 | **残した**（同上） | 依頼のとおり。record の欄と同じ段ではない |
| 定数の型 | **残した**（同上） | 依頼のとおり。値の名前を引く文脈を作らない |
| `implement` の対象の型 | **残した**（同上） | 依頼のとおり |
| 本体の中の注釈（`bind` の型・builder の注釈）とその入れ子 | **残した**（同上） | 依頼のとおり。関数の署名ではない |

「残した」位置では、篩に出会うと基も述語も解かずに、従来どおりの処理系の不具合の報告（`refined type reached name resolution`、値引数の適用は `value arguments in a type reached name resolution`）を返す。述語を落として基だけを受理する形にはしていない。名前解決を通った record の欄と別名の本体は、型検査がまだ篩と別名の値引数を断るので、その段で `refined type reached type checking` または `alias value parameters reached type checking` の処理系の不具合の報告になる。これは依頼のとおり正しい（7 節の確かめ）。

## 5. Lean と照らした点

読んだのは `formal/Benitoite/Release/Refinement/Surface/` の `Syntax.lean`・`Basic.lean`・`Aliases.lean`・`Typing.lean` と、`formal/Benitoite/Release/Refinement/Typing.lean` の `bindParams` である（ビルドはしていない）。

- `Surface/Syntax.lean` の `AliasDecl.valueParams` は値引数の名前と型の並びであり、`Surface/Aliases.lean` の `AliasDecl.context` は値引数を束縛した文脈、`aliasValueEnv` は最後の値引数を番号 0 とする像である。実装でも、別名の本体から全ての値引数を引け、値引数の型からは前の値引数だけを引く。
- 値引数の型の依存について、Lean は `AliasDecl.WellFormed.sorts` で各値引数の型が sort を持つことだけを求め、`AliasDecl.context` は値引数の型を全ての値引数の数だけ shift して束縛する。値引数の型どうしの依存を明示に許す条件も禁じる条件も無い。本実装が値引数の型から前の値引数だけを見せるのはソースの規則であり、Lean の `Ty.HasSort` は基の型の sort だけを見るので、Lean の整形式と衝突しない。ただし、この形を後の展開（`AliasDecl.expandOpen` の前提）が受けるかは、値引数の適用を扱う単位で確かめる必要がある（9 節）。
- `Surface/Basic.lean` の `fieldBase`・`fieldPreds`・`RecordDecl.fieldEnv`・`RecordDecl.refinement` は、欄 i の述語の番号 0 を欄 i 自身、番号 1〜i を前の欄、それより外を record の外の値へ写す。実装でも、欄の型の篩の束縛名は `RefinementBinder` として欄自身の値になり、前の欄の名前は `BindingKind::Field` に解ける。後の欄と自分自身の名前は E0471 で拒む。
- Lean の `RecordDecl.conDecl` は欄の型から篩を除いた基の型を構成子の宣言に置き、欄の篩は `RecordDecl.refinement` で record 全体の篩へ写す。名前解決は、この写しを作る前の段で欄の篩の中の名前を解き、参照を参照の表に残す。核の構成子の宣言を変えない点は、この単位でも変えていない。
- Lean の `Ty.refined` は束縛名を持たない。R1・E0469・E0472 はソースの名前の規則であり、Lean の型の表現には対応する条件が無い。実装でも束縛名は名前の表だけに置き、型の表現には持ち込まない。

Lean と食い違うと断定できる点は見つからなかった。値引数の型の依存の扱いだけは、後の展開の単位で Lean の前提と照らす必要がある。

## 6. ゴールデンの作り方

`crates/benitoite/testdata/names/refinement-r10-later-field-rejected.bnt` を置いた。

```text
record Span
  low: Integer{h | h <= high}
  high: Integer
end record

function main() -> Unit
  return ()
end function
```

`low` の型の篩が、後の欄 `high` を参照する。`.mode` は `check`、`.exit` は `2` である。期待の `.diag.json` は、ケースを置いた後に `BENITOITE_BLESS=1 BENITOITE_GOLDEN_FILTER=refinement-r10-later-field-rejected` を付けて `cargo test -p benitoite --test golden` を実行して作った。`.mode` は `BENITOITE_BLESS` が先に読むため、先に `check` と書いて置いた。作った後に `.diag.json` を読み、次の点を意図どおりと確かめた。

- 診断は 1 件で、符号は E0471、種別は `check` の誤りである。
- 主な位置は `low` の述語の中の `high`（2 行 25 列）であり、ラベルは `refers to this or a later field` である。
- 補助の位置は 3 行目の欄 `high` の宣言であり、ラベルは `field declared here` である。
- 終了状態は 2 である。

## 7. 途中の検査

すべて作業ディレクトリの根で実行した。作業末の `scripts/check.sh --level work` は取りまとめが実行するので、実行していない。

| コマンド | 終了状態 | 主な出力 |
|---|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | `Finished \`dev\` profile [unoptimized + debuginfo] target(s)`（53.57 秒） |
| `cargo test -p benitoite --lib -- --exact resolve::tests::alias_value_parameter_is_visible_in_body` | 0 | `test result: ok. 1 passed; 0 failed`（0.09 秒） |
| `cargo test -p benitoite --lib -- --exact resolve::tests::record_field_refers_to_earlier_field` | 0 | `test result: ok. 1 passed; 0 failed`（0.02 秒） |
| `cargo test -p benitoite --lib -- --exact resolve::tests::record_field_cannot_refer_to_later_field` | 0 | `test result: ok. 1 passed; 0 failed`（0.04 秒） |
| `cargo test -p benitoite --lib -- --exact resolve::tests::refinement_binder_rejects_same_field_name` | 0 | `test result: ok. 1 passed; 0 failed`（0.02 秒） |
| `cargo test -p benitoite --lib -- --exact resolve::tests::refinement_binder_rejects_same_parameter_name` | 0 | `test result: ok. 1 passed; 0 failed`（0.04 秒） |
| `cargo test -p benitoite --lib -- --exact resolve::tests::later_parameter_reference_is_rejected` | 0 | `test result: ok. 1 passed; 0 failed`（0.04 秒） |
| `cargo test -p benitoite --lib -- --exact resolve::tests::result_type_sees_all_parameters` | 0 | `test result: ok. 1 passed; 0 failed`（0.02 秒） |
| `cargo test -p benitoite --lib resolve::` | 0 | `49 passed; 0 failed; 0 ignored`（1.25 秒） |
| `cargo test -p benitoite --lib syntax::` | 0 | `137 passed; 0 failed; 0 ignored`（2.87 秒） |
| `cargo test -p benitoite --test golden` | 0 | `2 passed; 0 failed`（57.96 秒。全ケース） |
| `cargo test -p benitoite --test spec_examples` | 0 | `7 passed; 0 failed`（3.48 秒） |
| `cargo run -p benitoite --example gen_skill` | 0 | 生成物を書き出した。`git status --short crates/benitoite/skill` は `M crates/benitoite/skill/references/diagnostics.md` の 1 行だけ（18 行の追加） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 警告なし（21.15 秒） |
| `cargo fmt --all -- --check` | 0 | 先に `cargo fmt --all` を実行した後、差なし |
| `git diff <B_WORK> -- crates/benitoite \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` | 0 | 2 行。どちらも `tests.rs` の試験用の補助（`alias`・`record`）の `.unwrap()` であり、テストのモジュールの中である |
| （確かめ）`cargo run -q -p benitoite -- check <一時ファイル>`（受理の record） | 3 | `refined type reached type checking`（名前解決を通った後、型検査が篩を断る） |
| （確かめ）`cargo run -q -p benitoite -- check <一時ファイル>`（受理の別名） | 3 | `alias value parameters reached type checking`（同上） |

`<一時ファイル>` は受理の例を書いたリポジトリの外の一時ファイルであり、リポジトリには残していない。

## 8. test-audit の作成時の関門

問いの文は `r10a/detail.md` の第 4.0 節のとおりに写す。

### 8.1 `alias_value_parameter_is_visible_in_body`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。別名の本体の篩から値引数を引くと値引数の束縛（`Local(Param)`）に解けること。値引数の型から後の値引数を引くと E0470 になり、前の値引数は通ること。束縛名が値引数の名前と同じなら E0469 になること。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。値引数の束縛を作らずに本体を解く、値引数を型の名前として扱う、値引数の型でも「今の値引数」の制限を掛けない、束縛名の照合から別名の値引数を外す、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。別名の値引数を含む名前解決のテストが無い。R10a.13 の E0469・E0470 のテストは関数の引数だけを見る。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要さない。クレート内の公開の入口 `resolve` と本物の読み込み・構文解析だけを使う。

### 8.2 `record_field_refers_to_earlier_field`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。record の欄の型の篩から前の欄を引くと、その欄の束縛（`Field { index: 0 }`）に解けること。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。欄の名前を段に置かない、欄を値でなく型として引く、前の欄の参照を後の欄と同じ誤りにする、欄の束縛を新しく作り直して宣言のノードと結び付かない、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。record の欄の型の篩を含む名前解決のテストが無い。既存の record のテストは構築と取り出しの参照だけを見る。
4. 本番のコードが必要としない差し込み口を要するか。要さない。8.1 と同じ入口だけを使う。

### 8.3 `record_field_cannot_refer_to_later_field`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。欄の型が後ろの欄を参照すると E0471 になり、自分自身を参照しても E0471 になること。どちらも主な位置は参照、補助の位置は欄の宣言である。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。後の欄を最初から見せずに「見つからない名前」にする、検査の向きを逆にして前の欄を拒む、自分自身の参照を受理する、E0470 を欄にも使う、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。record の欄の型が別の欄を参照する形のテストが無い。R10a.13 の DET-L06 のテストは関数の引数だけを見る。
4. 本番のコードが必要としない差し込み口を要するか。要さない。8.1 と同じ入口だけを使う。

### 8.4 `refinement_binder_rejects_same_field_name`（依頼の三つに加えたもの）

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。record の欄の型の篩の束縛名が欄の名前と同じなら E0472 になり、主な位置は束縛名、補助の位置は欄の宣言になること。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。束縛名の照合を関数の引数だけに限る、欄名との同名を黙って受理する、欄名との同名に E0469（引数の名前）を使う、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。E0469 の既存のテストは関数の引数だけを見る。record の欄の束縛名の同名を見るテストが無い。
4. 本番のコードが必要としない差し込み口を要するか。要さない。8.1 と同じ入口だけを使う。

### 8.5 拒否のゴールデン（1 件）

| ファイル | Q1 守るもの | Q2 現実的な退行 |
|---|---|---|
| `refinement-r10-later-field-rejected.bnt` | CLI の `check` が E0471 を 1 件出して終了 2 になる。参照と欄の宣言の位置が診断 JSON に出る | 符号・位置・終了状態のいずれかが変わる。別の診断が先に出て隠れる。前の欄の参照まで拒む |

3. 既存のテストがその失敗を捕まえないのはなぜか。単体テストは `ResolveOutput` の診断を見るが、CLI の終了状態・診断 JSON・位置の表示は見ない。`testdata/names/` に record の欄の篩を含むケースが無かった。
4. 本番のコードが必要としない差し込み口を要するか。要さない。既存の `check` の方式と `BENITOITE_BLESS`（テストの実行器だけが読む）をそのまま使う。

## 9. 計画からのずれと申し送り

- **符号を二つ足した。** 依頼は後の欄の参照に一つ割り当てる形を挙げ、束縛名と欄名の同名は E0469 と同じ扱いにするか意味が合うかを確かめて決めるとした。E0469 の文言は「引数と同じ名前」であり欄には意味が合わないため、E0472 を足した。E0469 の行は変えていない。
- **依頼の三つのテストに加えて、束縛名と欄名の同名のテストを一つ足した。** 新しい符号 E0472 の契約を確かめるためである。完了条件の三つのテストは依頼の名前のままである。
- **値引数の束縛の種類を `BindingKind::Local(LocalKind::Param)` にした。** 新しい束縛の種類を足すと `BindingKind` を網羅する腕が単位の外のファイルに及ぶ。`LocalKind::Param` のコメントは「関数・メソッド・操作の引数」であり、別名の値引数を含む形にはなっていない。`resolve/mod.rs` はこの単位で触るファイルではないので、コメントは更新していない。用語を揃えるかを次の単位か R60 で決めてほしい。
- **`TypeNames` と `ParamBinding` の名前を内部的に広げた。** `TypeNames` の `params` を `values` に、`ParamBinding` を `ValueBinding` にした。公開の型ではなく、`resolve/` の中だけで使う。record の欄を「引数」と呼び続けないためである。
- **値引数の型から前の値引数を見せる規則は、Lean の `AliasDecl.context` の shift の形と表現が異なる。** Lean は値引数の型どうしの依存を明示に禁じていないので、Lean の定理と矛盾するとまでは判断していない。値引数の適用を扱う単位（`AliasDecl.expandOpen` の前提）で、この形の受理が Lean の範囲に収まるかを確かめてほしい。
- **record の欄の束縛名の同名は、後の欄の名前とも照合する。** 関数の引数の R1 と同じ扱いである。後の欄はその位置では見えないので、前の欄だけと照合する案もありうる。関数の規則と揃える方を選んだ。
- **受け入れる形は名前解決を通り、型検査で処理系の不具合の診断になる。** 受理の record は `refined type reached type checking`、受理の別名は `alias value parameters reached type checking` で終了 3 になることを確かめた。依頼のとおりであり、群 D・E で外す。
- **`resolve/scope.rs` と `resolve/text.rs` は変えていない。** 単位の行には挙がっているが、範囲の名前空間と `text` の定数はこの単位で要らなかった。
- **ゴールデンの `.mode` は `BENITOITE_BLESS` の前に置いた。** `BENITOITE_BLESS` は `.mode` が無いと失敗する。`.bnt`・`.diag.json`・`.exit`・`.mode` の 4 ファイルを置き、`.diag.json` を読んで意図どおりであることを確かめた。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 4306432b95b3a00cea357cb948ee819c354df7b6 --test golden --test spec_examples`（macOS の `/usr/bin/time -l` を付けて一度） |
| 終了状態 | 0（selected checks passed） |
| 外側の時間・最大常駐量 | 169.18 秒・2586836992 バイト |
| ヒープの検査 | 対象外。名前解決だけを変え、07-03「四水準の責任と例外」の例外の行に当たらない |

群 C のレビューへの申し送り（取りまとめ）: 別名の値引数の束縛に `LocalKind::Param` を流用したこと、値引数の型から前の値引数を見せる規則と Lean の `AliasDecl.context` の表現の差、record の篩の束縛名を後の欄の名前とも照合すること。
