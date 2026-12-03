# R10a.16a の結果

2026-11-09。篩を書ける残りの位置（本体の中の注釈、定数の型、data の構成子の欄、`implement` の対象）と、型の中の値引数の適用の名前解決を実装した。あわせて、処置の確認の軽N1・軽N2 を直した。

## 1. 基準と変えたファイル

- B_WORK: `ecbb867137cce53c99285d990c7c661e55397879`
- ブランチ: `m014/r10a.16a`
- 追跡しているファイルの変更: 7。ほかに `testdata/names/` の新しいゴールデン 1 ケース（4 ファイル）と、この `results.md` を新規に作った。
- `git diff <B_WORK> --stat` は 7 ファイル・495 行の追加・20 行の削除である（新しいゴールデンと `results.md` は未追跡なので含まない）。

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/resolve/walk.rs` | 型の中の値引数の適用を値の文脈で辿る。本体の中の注釈の値の文脈を作る。定数・data の構成子の欄・`implement` の対象で篩を辿る。値引数の適用の断りを外した。 |
| `crates/benitoite/src/resolve/lookup.rs` | 値の文脈の種類に本体の中の注釈を足した。前後の値の検査の腕を合わせた。文書コメントを直した。 |
| `crates/benitoite/src/resolve/shadow.rs` | `bind`・`shadow` の注釈を、その位置の局所の値の文脈で解く。 |
| `crates/benitoite/src/resolve/builders.rs` | 構築器の注釈の型引数を、その位置の局所の値の文脈で解く。 |
| `crates/benitoite/src/resolve/tests.rs` | 完了条件の単体テスト 3 件を足し、別名の値引数のテストに軽N1 の行を足した。 |
| `crates/benitoite/src/syntax/parser/types.rs` | `expand_effect` を、範囲引数として読めない要素を含む群では展開しない形にした。軽N2 のテストを足した。 |
| `crates/benitoite/src/typeck/tests.rs` | `new_forms_stop_type_checking_with_an_internal_error` に、この単位で名前解決を通した 5 つの形の行を足した。 |

`resolve/scope.rs`・`resolve/text.rs`・`diag/codes.rs`・生成物（`skill/references/diagnostics.md`）は変えていない。新しい符号を足していないので、診断の表の作り直しは要らなかった。

## 2. 位置ごとの値の文脈と名前を引く順

型の中の小文字の名前は、内側から外側へ、篩の束縛名、その位置で見える値（引数・局所・欄）、同じモジュールのトップレベルの定数・関数の順に引く。篩の束縛名はその篩の述語の中だけに積み、基の型には見せない。値引数の適用の式も、その型を書いた位置の同じ値の文脈で `expr` として辿る。

| 型を書く位置 | 値の文脈 | 前後の値の扱い |
|---|---|---|
| 関数・ラムダの引数の型 | 宣言順の引数。宣言の段で先に束縛を作る | 前の引数だけを引ける。後の引数と自分自身は E0342 |
| 関数・ラムダの結果型 | 全ての引数 | 全て引ける |
| 関数・ラムダの `uses` とその型引数 | 全ての引数 | 全て引ける |
| ファイル単位の `uses` | 定数・関数 | 引数は無い |
| 別名の値引数の型 | 値引数について閉じている | 前・後・自分自身のいずれも E0346（ラムダの署名の中も同じ） |
| 別名の本体 | 宣言した全ての値引数 | 全て引ける |
| record の欄の型 | 宣言順の欄 | 前の欄だけを引ける。後の欄と自分自身は E0343 |
| `bind`・`shadow` の注釈 | その位置で見える局所の束縛と関数の引数 | 見えるものは全て引ける。束縛名と引数の同名は E0341（3 節） |
| 構築器の注釈の型引数 | その位置で見える局所の束縛と関数の引数 | 同上 |
| 定数の型 | 定数・関数 | 局所の値は無い |
| data の構成子の欄の型 | 定数・関数 | 前の欄を値にしない。前の欄が導入した名前を書くと E0301 |
| `implement` の対象の型 | 定数・関数 | 引数・局所の値は無い |

名前の参照は、解決できたものを参照の表に載せたうえで、前後の誤りを報告する。解けない名前は参照の表に載せず、既存の E0301・E0302 にする。値を落として受理する形は書いていない。

## 3. 篩の束縛名と同じ名前の局所・引数の扱い

本体の中の注釈の篩の束縛名（`Integer{v | …}` の `v`）と、その位置で見える名前が同じときの扱いを次のように決めた。

- **関数の引数・ラムダの引数と同じなら E0341。** R1（束縛名と引数名の同名を拒否する）に揃えた。束縛名の段は述語の中だけとはいえ、述語の小文字の名前は最も内側の束縛名から引くので、引数を指すつもりの名前が束縛名に隠れる。E0341 の主文と補助の位置の文言は、関数の引数のときと同じである。
- **局所の `bind` の変数と同じなら診断しない。** 既存の隠しの規則（`implicit_shadow`）は、`LocalKind::Param` と `LocalKind::BindVar` を隠す側にしたとき E0338 を出さない。`bind` の変数が外側の局所を隠すのと同じ扱いにした。述語の中の名前は束縛名を指すことをテストで確かめている。
- **外側の篩の束縛名と同じなら診断しない。** 入れ子の篩の束縛名は、内側の述語の中だけの名前であり、局所の引数ではない。
- **新しい符号は足していない。** 引数と同じ場合の E0341 を使い、局所の `bind` の変数との同名は拒否しないためである。

この判断は、束縛名が同名の値を隠すと取り違えやすいという R1 の理由と、`bind` の変数が外側の局所を隠すことを既に許している規則の両方を読んで決めた。

## 4. 外した断りと残した断り

| 位置 | この単位の扱い | 根拠 |
|---|---|---|
| 本体の中の `bind`・`shadow` の注釈 | **断りを外した**。基と述語を辿り、見える局所と引数を値として引く | 依頼の「bind の注釈」 |
| 構築器の注釈とその型引数 | **断りを外した**。見える局所と引数を値として引く | 依頼の「builder の注釈」 |
| 定数の型 | **断りを外した**。定数と関数を値として引く | 依頼の「定数の型」 |
| data の構成子の欄の型 | **断りを外した**。定数と関数を値として引く。前の欄は値にしない | 依頼の「data の構成子の欄の型」 |
| `implement` の対象の型 | **断りを外した**。定数と関数を値として引く | 依頼の「implement の対象の型」 |
| 型の中の値引数の適用 | **断りを外した**。その型を書いた位置の値の文脈で式を解く | 依頼の「型の中の値引数の適用」 |
| 関数・ラムダの署名、別名の本体、record の欄 | 前の単位で外した断りをそのまま保つ。値引数の適用も同じ文脈で解く | 前の単位の範囲 |
| 型の別名の値引数の型 | 値引数について閉じたまま。E0346 を保つ | S6・DET-L06 |
| 整数を取る属性、範囲パラメータ、別名の値引数などのほかの断り | この単位の対象外として残す | ほかの単位の範囲 |

`TypeExpr::Refined` の `!ctx.refinements` の断り（`refined type reached name resolution`）は、防御としてコードに残した。この単位の後、通常の宣言と本体から辿る全ての型の位置が値の文脈を持つようになったため、この断りへ届く経路は無い。値引数の適用の断り（`value arguments in a type reached name resolution`）はコードから消した。

## 5. 型検査で止まることの確かめ

型検査の本番のコードは変えていない。次の経路を読んで、名前解決を通った形が篩の無い型・値引数の無い型として黙って読まれないことを確かめた。

- `bind` の注釈: `generate::bind_stmt` が `Body::annotation` を呼び、`Decls::ty` の `ty_inner` が `TypeExpr::Refined` を `refined type reached type checking` の処理系の不具合にする。
- 定数の型: `Decls` の宣言の検査が `d.ty(&c.ty, …)` を呼び、同じ腕で止まる。
- data の構成子の欄: 同じ宣言の検査が `d.ty(t, &scope)` を呼び、同じ腕で止まる。
- `implement` の対象: `typeck::traits::collect` が `d.ty(&i.target, …)` を呼び、同じ腕で止まる。
- 型の中の値引数の適用: `Decls::named` が `t.value_args.is_some()` を `value arguments in a type reached type checking` の処理系の不具合にする。型引数だけを読んで値引数を落とす経路は無い。

`typeck::tests::new_forms_stop_type_checking_with_an_internal_error` に、次の 5 つの行を足した。各行で、名前解決に利用者向けの誤りが無いこと、型検査の診断に符号の無い `ReportKind::Internal` があり、その注記がその形の断りの文言であること、全体として誤りが出て受理されないことを確かめる。

- refined bind annotation（`refined type reached type checking`）
- refined constant（同上）
- refined constructor field（同上）
- refined implementation target（同上）
- value argument application（`value arguments in a type reached type checking`）

## 6. 軽N1・軽N2 の処置

### 6.1 軽N1

`resolve::tests::alias_value_parameter_is_visible_in_body` の拒否の表に、値引数の型の中のラムダの署名から値引数を引く行を足した。

```
type W(n: Integer, m: Integer{k | (lambda(q: Integer{z | z < n}) return q end lambda)(k) = k}) = Integer
```

`closed_value_params` は `type_names` と別の欄なので、ラムダの署名で `type_names` が入れ替わっても残る。テストは E0346 が 1 件、主な位置が `n`、補助の位置が `n` の宣言であることを確かめる。今の構文のまま書けたので、例を直す必要はなかった。

### 6.2 軽N2

`expand_effect` を、文字列・ポート・範囲パラメータの名前だけから成る群にだけ展開する形にした。`Invalid` の要素を含む群は、以前どおり一つの効果として残し、要素を落とさない。これで、形の誤った群の診断が誤った要素の数だけ増えない。

テスト `syntax::parser::types::tests::invalid_effect_group_stays_one_effect` を足した。次の二つを固定する。

- `Http.Connect["a.example", 443, foo, 123, bar]` は一つの効果のままで、五つの要素を保つ。名前解決では E0520 が 1 件になる。
- `Http.Connect["a.example", 443, "b.example"]` は二つの効果に分かれ、最初が `0..2`、次が `2..3` を選ぶ。名前解決では、二つ目の原子が E0520 を 1 件出す。

`cargo run -p benitoite -- check` でリポジトリの外の一時ファイルを確かめ、どちらの形も E0520 が 1 件で終了状態 2 になることを見た。件数は意図どおりである。

## 7. Lean と照らした点

読んだのは `formal/Benitoite/Release/Refinement/Surface/` の `Syntax.lean`・`Basic.lean`・`Check.lean`・`CheckFormation.lean`・`CheckFormationBase.lean`・`Aliases.lean` と、`formal/Benitoite/Release/Refinement/` の `Typing.lean`・`ProgramWellFormed.lean`・`TypeFormation.lean` である。ビルドはしていない。

- Lean の核は名前解決を持たず、解決済みの `Ty` の形成と宣言の条件だけを持つ。名前解決の順の比較は、その条件が読む文脈との対応で行った。
- `CheckFormationBase.lean` の `wfTy` は `.refined a p` に `p.WF (nv + 1)` を要求する。束縛名が値の変数を一つ増やし、その述語の中だけで見えることに対応する。実装でも束縛名の段を述語の間だけ積む。
- `CheckFormation.lean` の `declaredPred` は `.refined a p` で `(some a)` を述語の宣言自身として渡す。述語の中の束縛名がその基の型の値として引けることに対応する。
- `Surface/Check.lean` の `B_Bind` は、注釈 `t` を現在の文脈 `Γ` で式 `e` と照合し、その後に `Γ.extend t` で次の文へ進む。本体の中の注釈が、その位置で見える局所と引数の文脈で解かれることに対応する。
- `Surface/Check.lean` の `E_Const` は、定数の型 `t` を値の無い文脈（`Γ.map fun _ => none`）で本体と照合する。定数の型に局所の値が無く、定数と関数だけを引くことに対応する。
- `Refinement/ProgramWellFormed.lean` の `ConDecl.Scoped` は、構成子の各欄 `a` を `SourceScoped 0 cd.ntys 0 0` かつ `Ty.Annotation P (List.replicate cd.ntys TypeCtx.valueParam) [] a` とする。欄の型に値の変数が無く、前の欄を参照しないことに対応する。実装で前の欄の束縛名や record の欄の名前を書くと E0301 になることをテストで確かめた。
- `Surface/Basic.lean` の `RecordDecl.fieldEnv` と `conDecl` は、record の欄の依存を欄の観測へ写し、核の構成子の欄からは篩を除く。record の欄だけが前の欄を参照できることに対応する。
- `Surface/Aliases.lean` の `AliasDecl.context` は値引数を全て束縛した文脈を本体に渡し、`AliasDecl.WellFormed` の `sorts` は値引数の型を値の文脈から独立に検査する。本体で全ての値引数を引き、値引数の型では値引数を引けないこと（E0346）に対応する。
- `AliasDecl.expand` は値引数の項の列を本体へ置換し、`AliasArgs` はその像が展開する位置の文脈 `Γa Γ` で整形式・整列・宣言済みであることを要求する。値引数の適用の式を、その型を書いた位置の値の文脈で解くことに対応する。Lean の `aliasValueEnv` は最後の値引数を番号 0 とし、実装の「宣言順の前の引数ほど小さい番号」と向きが合う。
- `Typing.lean` の `bindParams` は、引数の型の列を全て束縛した文脈を作る。関数の引数の型が前の引数だけを見る `CheckFormationBase.lean` の `wfTel` と合わせて、DET-L06 の向きが実装と同じであることを確かめた。

Lean と食い違う点は見つからなかった。実装を止める必要は無かった。

## 8. ゴールデンの作り方

`crates/benitoite/testdata/names/` に `refinement-annotation-invisible-name.{bnt,mode,exit,diag.json}` を置いた。本体の中の `bind` の注釈の篩で、見えない名前 `missing` を引く形である。

```
function f(x: Integer) -> Integer
  bind y: Integer{v | v < missing} <- x
  return y
end function
```

`.mode` は `check`、`.exit` は `2` とした。期待のファイルは、ケースを置いた後に

```
BENITOITE_GOLDEN_FILTER=refinement-annotation-invisible-name BENITOITE_BLESS=1 cargo test -p benitoite --test golden
```

を実行して作った。その後に `.diag.json` を読み、`kind` が `check`、`severity` が `error`、`code` が `E0301`、主文が ``cannot find `missing` in this scope``、主な位置が 2 行 27 列の `missing`、補助の位置が無いことを確かめた。診断は 1 件だけで、意図どおりである。

受理の対照のゴールデンは、前の単位と同じ理由で置いていない。ゴールデンの方式に名前解決だけで止めるものが無く、`check` は型検査まで進んで篩を断るためである。受理の側は単体テストで確かめる。

## 9. 途中の検査

すべて作業ディレクトリの根で実行した。作業末の `scripts/check.sh --level work` は取りまとめが実行するので、実行していない。

| コマンド | 終了状態 | 主な出力 |
|---|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | `Finished \`dev\` profile [unoptimized + debuginfo] target(s)`（25.61 秒） |
| `cargo test -p benitoite --lib -- --exact resolve::tests::refinement_in_annotation_sees_local_bindings` | 0 | `test result: ok. 1 passed; 0 failed`（0.12 秒） |
| `cargo test -p benitoite --lib -- --exact resolve::tests::refinement_in_constant_and_constructor_field_is_resolved` | 0 | `test result: ok. 1 passed; 0 failed`（0.07 秒） |
| `cargo test -p benitoite --lib -- --exact resolve::tests::value_argument_application_is_resolved_in_context` | 0 | `test result: ok. 1 passed; 0 failed`（0.25 秒） |
| `cargo test -p benitoite --lib -- --exact resolve::tests::alias_value_parameter_is_visible_in_body` | 0 | `test result: ok. 1 passed; 0 failed`（0.14 秒） |
| `cargo test -p benitoite --lib -- --exact syntax::parser::types::tests::invalid_effect_group_stays_one_effect` | 0 | `test result: ok. 1 passed; 0 failed`（0.00 秒） |
| `cargo test -p benitoite --lib -- --exact typeck::tests::new_forms_stop_type_checking_with_an_internal_error` | 0 | `test result: ok. 1 passed; 0 failed`（0.58 秒） |
| `cargo test -p benitoite --lib resolve::` | 0 | 60 passed、0 failed（2.89 秒） |
| `cargo test -p benitoite --lib syntax::` | 0 | 139 passed、0 failed（2.99 秒） |
| `cargo test -p benitoite --lib typeck::` | 0 | 228 passed、0 failed、1 ignored（43.22 秒） |
| `cargo test -p benitoite --test declarations --test desugar_export --test golden --test scope_annotations --test scoped_calls --test spec_examples` | 0 | declarations 33 passed・1 ignored、desugar_export 49 passed・1 ignored、golden 2 passed、scope_annotations 18 passed、scoped_calls 34 passed、spec_examples 7 passed。失敗 0 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 警告なし（7.24 秒） |
| `cargo fmt --all -- --check` | 0 | 差なし（先に `cargo fmt --all` を実行） |
| `git diff <B_WORK> -- crates/benitoite \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` | 0 | 13 行。すべて `#[cfg(test)]` のテストのモジュールの中であり、本番のコードには無い |

`git diff` の 13 行は次のとおりである。すべてテストの準備と期待値の取り出しに使う `expect`・`unwrap` であり、テストの失敗を panic で表す規約の範囲にある。

```
+    let body = f.body.as_ref().expect("f has no body");
+    let Stmt::Bind(annotation) = &f.body.as_ref().expect("f has no body").stmts[0] else {
+    let Stmt::Bind(annotation) = &f.body.as_ref().expect("f has no body").stmts[1] else {
+        .expect("constant c is missing");
+        .expect("data Box is missing");
+        .expect("implementation is missing");
+    let Stmt::Bind(annotation) = &body.body.as_ref().expect("body has no body").stmts[1] else {
+    let uses = uses_param.uses.as_ref().expect("uses_param has no uses");
+    let args = effect.args.as_ref().expect("Failure.Fail has no args");
+        let uses = function.uses.as_ref().unwrap();
+        let scope = effect.scope.as_deref().unwrap();
+        let uses = function.uses.as_ref().unwrap();
+            let scope = effect.scope.as_deref().unwrap();
```

## 10. test-audit の作成時の関門

問いの文は `r10a/detail.md` の第 4.0 節のとおりに写す。

### 10.1 `resolve::tests::refinement_in_annotation_sees_local_bindings`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。本体の中の `bind` の注釈の篩が、その位置で見える局所の束縛と関数の引数を引けること。見えない名前は E0301 になること。構築器の注釈の型引数も同じ文脈で解かれること。束縛名が引数と同じなら E0341、局所の `bind` の変数と同じなら診断せず述語の名前が束縛名を指すこと。
2. どんな現実的な退行があれば、そのテストは失敗するのか。注釈を `local_type` で辿らず `refinements` を偽のままにする、`type_names` を本体の注釈で置き換えず外側の署名の文脈を残す、構築器の型引数だけ `self.ty` のままにする、束縛名の同名の検査を引数に広げる、局所の `bind` の変数との同名まで拒む、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。本体の中の注釈の篩を名前解決が辿るテストが無かった。構築器の注釈の型引数の篩も無かった。束縛名と局所・引数の同名の扱いを確かめるテストも無かった。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要さない。クレート内の公開の入口 `resolve` と本物の読み込み・構文解析だけを使う。

### 10.2 `resolve::tests::refinement_in_constant_and_constructor_field_is_resolved`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。定数の型・data の構成子の欄の型・`implement` の対象の型の篩が、定数と関数を値として引けること。data の構成子の欄は前の欄の名前を値にせず、前の欄が導入した名前を書くと E0301 になること。
2. どんな現実的な退行があれば、そのテストは失敗するのか。定数・data・`implement` の型を `refinements` を偽のまま辿る、data の欄に record と同じ前の欄の束縛を置く、値引数の適用を落とす、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。定数・data・`implement` の型の篩を名前解決が辿るテストが無かった。record の欄の依存のテストはあるが、data の構成子の欄に同じ規則を当てないことを見ていない。
4. 本番のコードが必要としない差し込み口を要するか。要さない。10.1 と同じ入口だけを使う。

### 10.3 `resolve::tests::value_argument_application_is_resolved_in_context`

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。型の中の値引数の適用の式が、前の引数・結果型の全ての引数・`uses` の全ての引数・本体の注釈の局所・record の前の欄で解かれること。後の引数の型では後の引数を引くと E0342 になること。
2. どんな現実的な退行があれば、そのテストは失敗するのか。値引数の適用を断る、値引数の式を捨てる、値引数の式を型の文脈で解く、前後の値の検査を値引数の式に当てない、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。型の中の値引数の適用を名前解決が解くテストが無く、`resolve` は値引数を見ると処理系の不具合で止まっていた。
4. 本番のコードが必要としない差し込み口を要するか。要さない。10.1 と同じ入口だけを使う。

### 10.4 `resolve::tests::alias_value_parameter_is_visible_in_body`（軽N1 で直したテスト）

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。別名の本体では値引数を値として引けること。値引数の型では前・後・自分自身のいずれも参照できず E0346 になること。ラムダの署名の中の参照も同じであること。束縛名と値引数の同名は E0341 のままであること。
2. どんな現実的な退行があれば、そのテストは失敗するのか。`closed_value_params` を `type_names` と一緒に退避してラムダの署名で消す、値引数の型の閉じた一覧を本体の前に外し忘れる、ラムダの署名で外側の値を引き直す、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。ラムダの署名の中から値引数を引く行が無かった。ラムダを挟むと `type_names` が入れ替わるため、閉じた一覧を別に持つことが必要である。
4. 本番のコードが必要としない差し込み口を要するか。要さない。10.1 と同じ入口だけを使う。

### 10.5 `syntax::parser::types::tests::invalid_effect_group_stays_one_effect`（軽N2）

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。範囲引数として読めない要素を含む効果の角括弧が、一つの効果として残り、要素を落とさないこと。文字列とポートだけの群は原子に分かれ、endpoint の組の後に残る文字列が別の原子になること。
2. どんな現実的な退行があれば、そのテストは失敗するのか。`Invalid` を含む群も原子に分ける、群を一つの効果に戻して文字列とポートの群まで分けなくする、要素の範囲を誤る、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。範囲パラメータと閉じた原子の混在は見ていたが、範囲引数として読めない要素を含む群の展開を見ていなかった。
4. 本番のコードが必要としない差し込み口を要するか。要さない。構文解析の公開の入口で AST を読むだけである。

### 10.6 `typeck::tests::new_forms_stop_type_checking_with_an_internal_error`（行を足したテスト）

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。名前解決を通った本体の注釈の篩・定数の型の篩・data の構成子の欄の篩・`implement` の対象の篩・型の中の値引数の適用が、型検査で符号の無い処理系の不具合の診断になり、利用者向けの誤りだけで受理されないこと。
2. どんな現実的な退行があれば、そのテストは失敗するのか。型検査の `TypeExpr::Refined` の断りを外して基だけを型にする、`NamedType.value_args` の断りを外して型引数だけを読む、のいずれか。
3. 既存のテストがその失敗を捕まえないのはなぜか。このテストはもともと範囲パラメータ・混在・別名の範囲パラメータ・関数の引数の篩・別名の値引数・判定の関数の六つの形だけを見ており、この単位で名前解決を通した位置を見ていなかった。
4. 本番のコードが必要としない差し込み口を要するか。要さない。`check_files` の既存の補助と診断の表を読むだけである。

### 10.7 ゴールデン `refinement-annotation-invisible-name`

| 問い | 答え |
|---|---|
| 1. 守るもの | CLI の `check` が、本体の中の注釈の篩で見えない名前を引くと E0301 を 1 件出して終了状態 2 になること。主な位置が `missing` であること |
| 2. 現実的な退行 | 注釈の篩を辿らずに処理系の不具合で止める、E0301 の位置・文言・終了状態を変える、別の診断が先に出て隠れる、のいずれか |
| 3. 既存のテストが捕まえない理由 | 単体テストは `ResolveOutput` の診断を見るが、CLI の終了状態と診断 JSON の位置は見ない。`testdata/names/` に本体の注釈の篩のケースが無かった |
| 4. 差し込み口 | 要さない。既存の `check` の方式と `BENITOITE_BLESS`（テストの実行器だけが読む）をそのまま使う |

## 11. 計画からのずれと申し送り

- **`resolve/builders.rs` を変えた。** 単位の行の「触るファイル」は `walk.rs`・`scope.rs`・`lookup.rs`・`text.rs`・`tests.rs` だが、依頼の「触るのは `crates/benitoite/src/resolve/`」の範囲であり、構築器の注釈の型引数を同じ値の文脈で解くために要った。`scope.rs` と `text.rs` は変えていない。
- **型検査の本番のコードは変えていない。** 5 節の経路を読んで、既存の断りで止まることを確かめた。触ってよいとした「型検査の該当の腕」を変える必要は無かった。
- **新しい診断の符号は足していない。** 束縛名と関数の引数の同名は既存の E0341 を使い、局所の `bind` の変数との同名は拒否しないことにした。`diag/codes.rs` と生成物は変えていない。
- **篩の型式の断りは防御として残した。** 通常の宣言と本体から届く型の位置は全て値の文脈を持つため、この断りへ届く経路は無い。将来、型を書ける位置を足したときに、値を落として受理しないための防御である。
- **data の構成子の欄の「前の欄の名前」は、欄が導入する束縛名として確かめた。** data の構成子の欄は位置だけを持ち、欄の名前を持たない。そこで、前の欄の篩の束縛名を次の欄で引く形と、record の欄の名前を data の欄で引く形の二つを試し、どちらも E0301 になることを確かめた。決定に data の欄どうしの依存が無いことに対応する。
- **軽N2 のテストは構文解析の側に置いた。** `expand_effect` の契約は効果の原子への分け方であり、診断の件数はその結果である。テストは原子の数と選ぶ範囲を固定し、E0520 の件数は CLI で 1 件になることを確かめて記録した。診断の件数そのものを固定するテストを名前解決の側に別に置くかは、取りまとめが決めてよい。
- **受理のゴールデンは置いていない。** 前の単位と同じく、名前解決だけで止めるゴールデンの方式が無いためである。受理の側は単体テストで確かめる。
- **`r10a.13`〜`r10a.15` の results.md は書き換えていない。** この単位の結果は本ファイルにだけ置いた。
- **範囲パラメータを持つ関数の効果の引数で E0513 も出る今の振る舞い**（`r10a-c-fix/results.md` の申し送り）は、この単位の対象外である。範囲パラメータの断りを外す単位が直す。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base ecbb867137cce53c99285d990c7c661e55397879 --test golden --test spec_examples --test declarations --test desugar_export --test scoped_calls --test scope_annotations`（macOS の `/usr/bin/time -l` を付けて一度） |
| 終了状態 | 0（selected checks passed） |
| 外側の時間・最大常駐量 | 266.24 秒・1815216128 バイト |
| ヒープの検査 | 対象外。名前解決・構文解析の展開・テストだけを変え、07-03「四水準の責任と例外」の例外の行に当たらない |

取りまとめの点検: 値引数の適用の要素のうち式を持たない `_`（プレースホルダ）は名前を含まないので辿らない。それ以外の要素と篩の述語は全て辿り、捨てて受理する経路は無い。新しく名前解決を通る形は、型検査が処理系の不具合で断ることを `typeck::tests::new_forms_stop_type_checking_with_an_internal_error` の行で確かめている。
