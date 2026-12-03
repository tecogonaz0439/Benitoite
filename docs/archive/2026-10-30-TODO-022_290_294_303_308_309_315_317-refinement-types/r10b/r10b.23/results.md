# R10b.23 定数の篩型 — 結果

## 1. 基準と変えたファイル

- 基準のコミット（B_WORK）: `cbab0bdffad1e6dc1e379da5824213720de4575f`
  （`m014/r10b.23` の出発点。R10b.14 の取り込み後）。
- 変更したファイル:

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/decls.rs` | `Item::Const` の宣言の型の変換に、空の値の文脈（`ValueContext::default()`）を渡した。宣言の型の中の篩を、処理系の不具合ではなく型として読む。 |
| `crates/benitoite/src/typeck/consts.rs` | 定数の値の流れを、`add_refine_obligation` と `Constraint::Equal` の組から `generate::flow_with_reason_value` へ変えた。値の式なら値の項の候補を義務へ渡す。 |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | `typeck::tests::refine_check::refined_constant_is_decided` を足した（受理・E0474・使う位置の三つ）。 |
| `crates/benitoite/src/typeck/tests.rs` | `new_forms_stop_type_checking_with_a_diagnostic` の「refined constant」の行を、受理の試験への案内のコメントに置き換えた。**単位の「触るファイル」の外である。第7節の 1 で報告する。** |

## 2. 実装の概要

1. **宣言の型の変換**（`decls.rs`）: `Item::Const` は `d.ty`（値の文脈を持たない変換）を使っていた。
   `refined_type` は値の文脈が無いと、基だけを型にして述語を落とす代わりに処理系の不具合
   （`refined type reached type checking`）で断る。`S/CheckInfer.lean` の定数の腕は、本体と
   宣言の型を `Γ.map fun _ => none`（局所を全て隠した文脈）で扱う。処理系も空の
   `ValueContext` を渡し、篩の束縛だけを値の文脈に置く。
2. **値の流れ**（`consts.rs`）: 定数の値は `flow`（`Constraint::Flow`）で宣言の型へ流す。
   `Equal` で結ぶと、行き先の宣言の型が値の型と単一化され、宣言の篩を値について
   判定しない。`flow_with_reason_value` は `Flow` の制約と義務を同時に積む。
   値の式（リテラル・局所・Unit・引数の無い構成子）は `value_candidate` の項を義務へ渡し、
   `S/Rules.lean` の `E_Const` の本体を `S/CheckInfer.lean` の `coerceExpr` が受け止める形
   （値の項の `E_Refine`）で判定する。値の式でない本体は項を渡さず、型の経路の分解で判定する。
3. **使う位置の型**: `decl_types` には宣言の型をそのまま入れる。定数の名前の型は
   `generate::name` が `decl_types` の scheme から引くので、使う位置の型は宣言の型
   （篩を含む）になる。この単位でコードを足した箇所ではない。
4. **根の事実だけの文脈**: `consts::check` は `Body::new` の後で
   `ValueCtxEntry::Fact(Pred::True)` だけを積み、その文脈で値の義務を作る（変更なし）。
   局所の文脈は積まない。Lean の `Γ.map fun _ => none` と `Φ = []` に対応する。

## 3. 完了条件の確かめ

完了条件は `typeck::tests::refine_check::refined_constant_is_decided` の一つである。
実行したコマンドと出力の行を次に写す。

| # | 完了条件 | 実行したコマンドと出力の行 |
|---:|---|---|
| 1 | `typeck::tests::refine_check::refined_constant_is_decided`（受理・`const c: Integer{v \| 0 < v} = 0` の E0474・使う位置で篩を事実にする形） | `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::refined_constant_is_decided` / `test typeck::tests::refine_check::refined_constant_is_decided ... ok` / `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1841 filtered out; finished in 0.23s` |

試験が確かめる三つの形は次のとおりである（試験の行ごとに Lean の定義名をコメントに書いた）。

| 行 | ソース | 期待 | Lean の根拠 |
|---|---|---|---|
| 受理 | `const positive: Integer{v \| 0 < v} = 1` | 誤りなし・`RefineVerdict::Accepted` | `E_Const` の本体の値の項 `1` について `E_Refine` が `0 < 1` を閉じた評価で証明する |
| 拒否 | `const zero: Integer{v \| 0 < v} = 0` | E0474・`ReportKind::Internal` なし・`RefineVerdict::NotProved` | 値の項 `0` は `0 < 0` を満たさず、`classify` は `proved` にしない |
| 使う位置 | `const one: Integer{v \| 0 < v} = 1` を `takes(x: Integer{v \| 0 < v})` へ渡す | 誤りなし・参照の `expr_types` が篩型 | `E_Const` の結果の型 `a` が使う位置の型になる。基の型 `Integer` に落とすと `introduce` の葉が仮定から証明できず E0474 になる |

### 3.1 退行の確認（直す前のコードで失敗すること）

`decls.rs` と `consts.rs` の変更を手元で一時に戻し、同じ試験を実行した。出力は
`test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1841 filtered out`
であり、失敗の理由は意図したものだった。

```text
E_Const/E_Refine: 値の項 1 について 0 < 1 を閉じた評価で証明する: [
    Diagnostic { kind: Internal, ... notes: [..., "refined type reached type checking", ...] }
]
```

一時に戻した二つの変更を復元した後、同じ試験が `test result: ok. 1 passed; ...` で通ることを
確かめた。

## 4. test-audit の作成時の関門

1. **守る観察可能な振る舞い**: 定数の宣言の型の篩を型検査が処理系の不具合にせず、
   値について判定すること（`S/Rules.lean` の `E_Const`・`S/CheckInfer.lean` の
   `coerceExpr`）。受理・E0474・使う位置の型の三つが独立した契約である。
2. **失敗する現実的な退行**: 宣言の型の変換から値の文脈を外す（内部の不具合に戻る）、
   値の流れを `Equal` に戻す（値の項が義務へ渡らず、`const c: Integer{v | 0 < v} = 1` が
   E0474 になる）、値の項を義務へ渡さない（同じく `= 1` を E0474 にする）、
   使う位置で型を基へ落とす（`takes(one)` を E0474 にする）。試験はどれでも落ちる。
3. **既存の試験が捕まえない理由**: `new_forms_stop_type_checking_with_a_diagnostic` は
   定数の形を「処理系の不具合で断る」行として持っていた（この単位で外す。第7節の 1）。
   `annotation_with_matching_refinement_is_accepted` と
   `literal_satisfying_refinement_is_accepted` は束縛の注釈を扱い、定数の宣言の型の
   変換と値の流れの組を通らない。既存の試験に同じ契約は無い。
4. **本番のコードに要る差し込み口**: 無い。`flow_with_reason_value` と
   `value_candidate` は既に本番の経路（束縛の注釈）が使っている。公開の範囲を広げていない。

試験の名前は、確かめる内容（定数の篩が判定されること）を表している。表の形の試験なので、
受理の行と同じ表に拒否の行（`0`）を置いた。

## 5. 共通の指示の 9 の grep

```text
$ git diff cbab0bdffad1e6dc1e379da5824213720de4575f -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
+        .expect("main must be a function");
+    let body = main.body.as_ref().expect("main must have a body");
+    let reference = reference.expect("the call argument must reference the constant");
+        .expect("the reference must have a type");
```

四行とも `crates/benitoite/src/typeck/tests/refine_check.rs` の試験のモジュールの中にあり、
テストの失敗を panic で表すためのものである（AGENTS.md「`#[allow]` を書いてよい箇所」）。
試験のモジュールの外の行は無い。

## 6. 局所の検査

単位の依頼の「次の局所の検査」を実行した。結果はすべて終了 0 である。

| 検査 | コマンド | 出力の行 |
|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 12.44s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 5.86s` |
| fmt | `cargo fmt --all -- --check` | 出力なし（終了 0） |

完了条件の試験に加えて、変更の影響が広いので次も実行した。

| 検査 | コマンド | 出力の行 |
|---|---|---|
| 型検査の試験の全体 | `cargo test -p benitoite --lib typeck::tests::` | `test result: ok. 201 passed; 0 failed; 0 ignored; 0 measured; 1641 filtered out; finished in 13.35s` |
| lib の試験の全体 | `cargo test -p benitoite --lib` | `test result: ok. 1810 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 88.09s` |
| ゴールデン | `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 60.53s` |
| 反例の台本（`now`） | `bash docs/…/r10b/sweep/run.sh target/debug/benitoite` | `column=now` / `misses=0` |

## 7. 計画からのずれと申し送り

1. **「触るファイル」の外の変更（`src/typeck/tests.rs`）**: 既存の
   `typeck::tests::new_forms_stop_type_checking_with_a_diagnostic` は「refined constant」の
   行で、`const c: Integer{v | 0 < v} = 1` が処理系の不具合
   （`refined type reached type checking`）で断られることを期待していた。この単位は
   まさにその断りを外すので、行を残すと試験が落ちる。試験自身のコメント
   「断りを外す単位は、この表の該当の行を受理の検査へ置き換える」に従い、行を
   `typeck::tests::refine_check::refined_constant_is_decided` への案内のコメントに
   置き換えた。受理の検査は同じ契約を `refine_check.rs` の側で確かめるので、重ねていない。
   取りまとめは、この変更を単位の範囲に含めてよいかを確認し、必要なら
   `units.md` の「触るファイル」に `src/typeck/tests.rs` を足すこと。
2. **目的に挙げられた `const c: List[Integer{v | 0 < v}] = []`**: 内部の不具合では
   なくなり、E0474 の拒否になった（受理はしない）。B_WORK には .15（引数の値と
   スロットの関係）が入っておらず、リストのリテラルの要素は値の項の関係を作らない。
   同じ形は定数でなくても `bind xs: List[Integer{v | 0 < v}] <- []` が E0474 になる
   （この単位の変更は定数の経路だけで、束縛の注釈の経路は変えていない）。
   この差は .15 以降と .39（Lean より狭い点の一覧）で扱う。
   この単位の完了条件は整数の行だけを名指ししているので、試験には入れていない。
3. **反例の台本**: `expected.tsv` に定数の宣言の型の篩を使う行は無い（`cases/` と `ext/`
   を `const ` で検索して確認した）。`now` の列を直す必要は無く、走らせて外れ 0 だった。
   `cases/d01_const_pipe.bnt` は宣言の型が `Integer`（篩なし）で、`bad_shape` が先に
   E0433 で断るので、この単位の変更の影響を受けない。
4. **値の項を持たない本体**: 定数の本体が定数の名前・リスト・record・呼び出しのときは
   `value_candidate` が `None` を返す（signatures.md 第3節の表と同じ）。型の経路の
   分解だけで判定する。Lean の `e.valueOf?` が `none` の形に当たる。
5. **計画からの実装上の差**: 無し。署名・型・構成子・関数の引数と戻り値は変えていない。
   `flow_with_reason_value` と `value_candidate` は既存の公開の範囲（`pub(super)`）を
   そのまま使った。作業 ID は本番のコードに残していない。

## 取りまとめの確かめ（2026-11-15）

- 第7節のずれを読んだ。どれも受け入れる。ずれ 1（触るファイルの外の `src/typeck/tests.rs`）は、断りを外す単位が表の行を受理の検査へ置き換えるという、その試験自身の約束に従ったものなので、この単位の範囲に含める。
- 受理を広げる変更なので、取りまとめが取り込み前（`cbab0bdff`、R10b.14 の取り込み）とこの単位の debug の実行ファイルで、定数の探りの入力 15 本を走らせて比べた。取り込み前は篩型を書いた定数が全て処理系の不具合（終了状態 3）だった。この単位では Lean の `E_Const` の形に決まる。
  - 受理: リテラル `1` を `Integer{v | 0 < v}` の定数にして篩付きの引数へ渡す形、篩の強い定数から弱い篩の定数へ代入する形、`Float64{v | 0.0 < v}` に `1.5`、`Integer{v | true}`、篩付きの定数の算術。
  - E0474: `0`・`-1`・`2 - 1` を `Integer{v | 0 < v}` の定数にする形、弱い篩の定数から強い篩の定数へ代入する形、定数を強い篩の引数へ渡す形。
  - E0469: 篩の述語が別の定数の名前を読む形。
  - 処理系の不具合（終了状態 3）は出ていない。
- 前からある狭さ: `List[Integer{v | 0 < v}]` の定数を `[]` や `[1, 2]` で書く形は E0474（ずれ 2）。`[1, 2]` は .15 のリストの要素のスロットで受理へ移る見込みで、空のリストは .15 で Lean の `E_List` の扱いを確かめる（取りまとめの申し送りに書いた）。
- 反例の台本 `r10b/sweep/run.sh`（`now` の列）: `misses=0`。
- 作業末の work: `scripts/check.sh --level work --base cbab0bdffad1e6dc1e379da5824213720de4575f --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` と Rust の単位の 10 の `--test`（前の単位と同じ）。終了 0、287 秒。lib 1,810 件（ignored 32）。
