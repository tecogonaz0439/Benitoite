# R50.20e F-CONN の二つの失敗の処置

2026-11-25。基準は `c52cbfae9e7806ab88d839eb32fc134b706386b6`（ブランチ `m014/r50-f-int`）、作業のブランチは `m014/r50.20e` である。F-CONN の 2 部分の失敗を、当該失敗のファイルに限定した補足作業として直した（[units.md の R50.20](../units.md)）。ビルドと試験は Linux・x86_64 の別機の作業木で行い、比較の Lean の実行ファイルは基準で既定のビルドを済ませたもの（`<F-CONN の取り出し>/formal/.lake/build/bin/`）を使った。Lean は変えていない。

## 失敗 1: `named-input-generated-record-property-0000`

### 原因

record は構成子の束縛（`BindingKind::Ctor`）を持たず、record の束縛そのものが tag 0 の唯一の構成子を表す（交換の `con:<record>:0`、`refined.rs` の構成子の写像も `BindingKind::Record` を構成子として扱う）。取得関数の関係を作る `typeck/decls.rs` の `data_constructor_names` は `BindingKind::Ctor` だけを集めていたため、欄の基の型が record のときは構成子の列が空になり、`accessor_predicate` が `None` を返した。Lean の `accessorConstructors` は `p.dataConstructors` を使い、record の data にもその構成子を返すので、`accessorRet` は `refined data:<record>` と `constructorFieldRelation [con:<record>:0]` を持つ。

依頼の仮説（別のモジュールの record の構成子が見つからない）は、原因の一部ではなかった。新しい試験を修正前の版で走らせると、同じモジュールの record `Near` を欄に持つ `Outer.near` が先に失敗した（`left: None`）。別のモジュールかどうかによらず、record を欄の型に持つ取得関数のすべてで関係が欠けていた。

### 修正

`data_constructor_names` は、引数の data が `BindingKind::Record` なら `[ConName::declared(record)]` を返す。関係の形は既存の `refine_check::accessor_predicate`（Lean の `fieldRelation`）がそのまま作る。

### 確かめたこと

- 修正後の `named::export_generated_record_property` の書き出しを `python3 -B scripts/check/formal_plan.py _named-input <dir> generated-record-property` に渡し、終了 0 を得た（修正前は終了 2、`mismatch: golden/generated-record-property: Person.address (fn:45): definition.header.ret`）。
- 書き出しの `stdlib.json`・`builtins.json`・`coverage.json` は修正前と同じ SHA-256 である（`7f51d245…`・`e589cebf…`・`a707ebd8…`）。変わったのは `corpus.json` だけである。

## 失敗 2: `surface-all-0026` の `testdata/patterns/float_and_list_wild.bnt`

### 原因

Lean の `SurfaceCheck.walkExpr`（`formal/SurfaceCheck/Walk.lean`）は、末尾の match の型を R へ置き換えるのを、全ての腕が抜ける（`Arms.Exits`。腕が無ければ真）ときに限る。置き換えの数 `replacements` はこの規則で数える。Rust の書き出し（`tests/desugar_export/exchange.rs` の `annotation`）は、腕が抜けない末尾の match でも、型検査の Rust の型 `original` と結果型 `ret` が違えば置き換えに数えていた。

`list_size` の `match values with case items -> List.length(items) end match` は、Rust の型が `Integer{r | r = List.length(items)}`（腕の局所 `items` を読む推論の篩）であり、`ret` の `Integer` と違う。書き出す `matchE.ret` は、腕の外では `items` を読めないので閉じて `Integer` になり、Lean は置き換えない。このため Rust の注釈は `[2, 1]`、Lean は `tailMatches=2`・`replacements=0` となり、`tailMatchAgrees=false` になった。定義の比較は 3 件とも一致しており、食い違いは数え方だけである。`float_name` の `case _ -> "float"` は両側とも置き換えなしで一致していた。

Lean の規則は 0.0.2 の形式化から `armsExits`（今の `Arms.Exits`）を条件にしており、交換の契約（Lean は `[r.tailMatches, r.replacements]` と比べる。`Batch.lean`）にも合う。誤っているのは Rust の数え方である。

### 修正

`annotation` の `tailMatch` の置き換えの数は、全ての腕が抜ける（`block_exits` が真。腕が無ければ真）ときだけ数える。抜ける場合の既存の比較（宣言の結果型を書いた末尾の match は書いた型と宣言の比較、それ以外は Rust の型の比較）は変えない。`resultMatch`・`resultReturn` の数は Lean が比べないので変えない。

### 確かめたこと

修正後の書き出しで当該入力だけのコーパスを作り、F-CONN と同じ引数で `surfaceCheckAll` に渡した。`expectedTailMatch=[2,0]`、`tailMatches=2`、`replacements=0`、`tailMatchAgrees=true`、`matched=3`、終了 0 であった。同じ実行ファイルに F-CONN の当該入力の交換文書（`<F-CONN の出力>/surface-all-0026/input-0003/exchange/`）を渡すと、`expectedTailMatch=[2,1]`、`tailMatchAgrees=false`、終了 1 で、失敗を再現した。

## 同じ原因の入力の調査

基準と修正後の二つの版で、同じ入力の集合を同じ書き出し（`CorpusStream`。test プロファイルの最適化レベル 1）に通し、入力ごと・定義ごとに交換文書を比べた。入力は golden の全件（`discover`）、`tests/desugar_export/` の固定の入力 6 件、derive の例 3 件（`People.bnt`・`Bounded.bnt`・`Address.bnt`）、生成入力の種 0〜999 である。調査用の一時の試験と出力は作業木の外に出さず、コミットしていない。検査で拒否する 418 件は書き出さない。

| 版 | 書き出した入力 | corpus のバイト | SHA-256 |
|---|---:|---:|---|
| 基準 | 1,417 | 356,098,688 | `a2f5c11a83501c2b22e69ca05bf5290e98c849954bf172f8784957e1e33840b3` |
| 修正後 | 1,417 | 356,785,083 | `16419a5cdcc61224e5e09835d930766e83017cca94bf96576d47e77e7730a41b` |

変わった定義は次のとおりである。ほかの定義・宣言の表・`standardTable` は同じであった。

| 入力 | 定義 | 変わった欄 | 原因 |
|---|---|---|---|
| 生成入力 1,000 件すべて | `FormalOuter.inner`（欄の型は同じモジュールの record `FormalRow`） | 取得関数の `header.ret` | 失敗 1 と同じ |
| `testdata/eval/k1-opaque` | `Model.Positive.hidden`（欄の型は同じモジュールの record `Hidden`） | 取得関数の `header.ret` | 失敗 1 と同じ |
| `tools/derive/examples/People.bnt` | `Person.address` | 取得関数の `header.ret` | 失敗 1（F-CONN では named の入力） |
| `testdata/patterns/float_and_list_wild.bnt` | `list_size` | `annotations.tailMatch` の `[1,1]` → `[1,0]` | 失敗 2 |
| `tools/derive/examples/Bounded.bnt` | `decodeWindow` | `annotations.tailMatch` の置き換えの数 | 失敗 2 と同じ（腕が値を返す末尾の match。F-CONN の比較の対象外） |

全体の注釈の合計は、基準 `tailMatch=[7184,6]`、修正後 `[7184,0]` である。腕が抜けない末尾の match で Rust の型が `ret` と違うものは、`float_and_list_wild.bnt` の `list_size` と `Bounded.bnt` の 5 か所だけであった（書き出しに一時の出力を足して数えた）。

標準ライブラリの record を欄に持つ record（`Log.Record.location`、`File.Info.modified`、`Scope.EndpointPattern.ports`、`Property.Counterexample.config`）の取得関数にも関係が付くようになった。`stdlib.json`・`builtins.json` は修正の前後で同じであり、標準の固定の本体の交換は変わらない。

### 全プログラムの脱糖の比較

F-CONN の束の `named-programs-corpus.json` から P1 の対象外の 24 入力を除いた写し（取りまとめの R50.20g の調査の写し。SHA-256 `d17ef6b0…`）を基準として、上の表の変わった定義だけを修正後の定義へ置き換えた。置き換えたのは、束の定義が基準の版の書き出しと一致する 1,002 定義に限った（一致しない定義は 0 件）。Rust が拒否した行の `rustDiagnostic` 欄は、基準の Lean の読み手が受け付けないので両方の写しから除いた（415 行。比較の対象の行ではない）。基準のビルドの `desugarDiff` に通した結果は次のとおりである。

| 文書 | golden の定義 | random の定義 | 不一致 | 終了 | 外側の時間 |
|---|---|---|---|---:|---:|
| 束の写し（基準） | 一致 1,189・不一致 2 | 一致 71,778・不一致 1,000 | `FormalOuter.inner` 1,000、`Model.Positive.hidden` 1、`structuralEquality` 1 | 1 | 361.5 秒 |
| 修正後の定義へ置き換えた写し | 一致 1,190・不一致 1 | 一致 72,778・不一致 0 | `structuralEquality` 1 | 1 | 470.8 秒 |

残る 1 件は、失敗 1・2 と別の原因である（次節）。

### 残る 1 件: `testdata/test/opaque-wrapper-equality.bnt` の `structuralEquality`

`NonEmptyList.fromList([1, 2]) = NonEmptyList.fromList([1, 2])` の等値の型実引数である。Lean の脱糖（`Surface/Desugar.lean` の `.binary`、`Operator.typeArgs`）は、表層の `binary` に書き出された被演算子の型 `Result[List[Integer]{v | 0 < List.length(v)}, EmptyListError]` をそのまま `%eq` の型実引数にする。Rust の脱糖（`ir/desugar/exprs.rs` の二項演算）は、設計書 02-06「脱糖」の決定（`eq[T]`・`ne[T]` の T は芯で持つ）に従い `erase_refinements` で篩を消す。Rust の表層の書き出し（`exchange.rs` の `binary`）は、等値の被演算子だけ芯にせず `self.ty(operand)` で篩を残すので、型引数の中の篩が両側で食い違う。失敗 1・2 の原因（取得関数の構成子の列、末尾の match の数え方）とは別であり、この作業では直していない。修正の候補は次の三つである。

1. Rust の表層の書き出しで、等値の被演算子の型を芯（`erase_refinements`）で書く。Lean の表層の型付けは書き出した t で被演算子を検査するので、t から篩を消すと受理が変わりうる（この作業では Lean の規則を読み切っていない。特に不変の型引数の位置）。P1 に響くので、全件で受理が変わらないことを確かめる必要がある。
2. Lean の脱糖で等値の型実引数の篩を消す。Lean の定義の変更であり、この作業の範囲外である。
3. 既知の差として比較の期待に登録する。


## 足した試験（test-audit の作成時の関門）

| 試験 | 守る契約 | 捕まえる退行 | 既存の試験で捕まらない理由 | 試験用の差し込み口 |
|---|---|---|---|---|
| `typeck::tests::refine_check::accessor_of_record_field_relates_the_record_constructor` | 欄の基の型が record の取得関数は、Lean の `accessorRet` と同じく、record の唯一の構成子の判定の `predicateIff` を truth へ畳んだ関係を持つ。同じモジュールの record と import した別のモジュールの record の両方で成り立つ。 | record の構成子を見落として関係を付けない。別の構成子・別の述語の形を付ける。 | 既存の `accessor_result_has_field_relation` は Integer の欄だけを扱い、data の欄の関係を照合しない。golden の比較は全件の F-CONN でしか走らない。 | 不要。期待は Lean の `constructorFieldRelation` から手で組んだ。 |
| `result_annotations::tail_match_count_follows_lean_replacements` | 腕が値を返す末尾の match は、Rust の型が腕の局所を読む篩を持っても、注釈の置き換えの数に入らない（Lean の `walkExpr`）。 | 腕が抜けない末尾の match を Rust の型の違いで置き換えに数える。 | 既存の `exported_match_result_annotations_follow_return_positions` の末尾の match は全ての腕が抜ける形だけを持つ。 | 不要。golden の `float_and_list_wild.bnt` を書き出す。 |

修正前の版で、前者は `near の結果の関係`（`left: None`）、後者は `list_size`（`[1, 1]` と `[1, 0]`）で失敗し、修正後は通った。既存の試験の期待は変えていない。

## P1 の論証

- 失敗 1: 取得関数の結果型に足した関係は、Lean の `accessorRet c cd k (accessorConstructors p.dataConstructors cd k)` と同じ形（`constructorFieldRelation [con:<record>:0]` に truth を連ねた述語）だけである。欄の宣言の篩と record 全体の篩は足さない。Lean の実入口 `checkProgramAccepted` は宣言の表から同じ結果型を使うので、Rust の型検査が取得関数の結果について持つ事実は Lean の事実を超えない。欄を鍵にした関係（`record_refinements`）は交換の書き出し（`exchange.rs` の取得関数の結果型）だけが読み、呼び出しの型は宣言の表（`decl_types`）の基の型のままなので、Rust の受理は変わらない。変わるのは書き出す `header.ret` だけである。書き出しの `definition.header.ret` は Lean の期待と一致した。
- 失敗 2: 変えたのは書き出しの注釈の数だけであり、処理系の受理・型・書き出す型は変わらない。この書き出しは `tests/desugar_export/exchange.rs` にあり、機能 `formal-exchange` の `benitoite formal-check`（`src/cli/formal_check.rs` が `#[path]` で取り込む）も見出しの `annotations` として Lean へ渡す。単一の入力を検査する `surfaceCheck` は注釈の数を照合しないので、`formal-check` の判定は変わらない。

## 検査

基準のコミットは `c52cbfae9e7806ab88d839eb32fc134b706386b6`。Cargo の target は作業木の中の `target/` を使った（共有しない）。

| コマンド | 終了 | 外側の時間 | 出力 |
|---|---:|---:|---|
| `scripts/check.sh --level work --base c52cbfae9e7806ab88d839eb32fc134b706386b6 --dry-run` | 0 | 数秒 | 4 ファイル。fmt・lint_default・lib_default・tests_related（全統合対象）・source_rules・skill_generated・spec_tally。`== stop:` なし |
| `scripts/check.sh --level work --base c52cbfae9e7806ab88d839eb32fc134b706386b6` | 1 | 967 秒 | fmt・lint_default 合格。lib_default `2142 passed; 0 failed; 34 ignored`。tests_related は `random_programs` の `random_differential` が `exceeded the 60 second budget: 82.80s`（反例 0）で失敗し、ここで止まった |
| `cargo test -p benitoite --no-fail-fast` に、止まった後の 14 対象（`reference_examples` から `vm_reference_cells` まで）を `--test` で名指し | 0 | 185 秒 | 14 対象とも `0 failed` |
| `scripts/check.sh --level work --base c52cbfae9e7806ab88d839eb32fc134b706386b6 --only source_rules,skill_generated,spec_tally` | 0 | 1 秒 | 3 項目とも合格 |

`random_differential` の時間の上限は、この別機（Linux・x86_64、最適化なしの test プロファイル）では基準の版でも超える。他の作業が止まった後に同じ機械で修正後と基準を交互に 2 回ずつ走らせ、修正後 81.3 秒・80.2 秒、基準 80.6 秒・79.4 秒（いずれも 300 プログラム、反例 0）であった。修正による退行ではない。統合試験の残りは、cargo が失敗した対象で止まったため、上の名指しで走らせた。

取りまとめの判断（2026-11-25）: 時間の上限だけの失敗（反例 0、基準でも同じく超える）として、この作業の受け入れでは例外とする。`random_differential` は、改造全体の検査（change）で、上限を定めた構成で通す。

局所の比較（失敗した 2 部分に当たるもの）は次のとおりである。比較の Lean の実行ファイルは基準のビルド（`<F-CONN の取り出し>/formal/.lake/build/bin/`）を使った。

| コマンド | 終了 | 外側の時間 | 出力 |
|---|---:|---:|---|
| `BENITOITE_DESUGAR_DIFF_DIR=<dir> cargo test -p benitoite --test desugar_export -- named::export_generated_record_property --exact`（修正前） | 0 | 59 秒（ビルド待ちを含む） | 書き出し |
| `python3 -B scripts/check/formal_plan.py _named-input <dir> generated-record-property`（修正前） | 2 | 7 秒 | `golden functions: matched=39 mismatched=1`、`Person.address (fn:45): definition.header.ret`（F-CONN の失敗を再現） |
| 同じ二つ（修正後） | 0・0 | 16 秒・7 秒 | 不一致なし。バッチ `matched=30` |
| 当該入力だけの corpus（一時の試験で `CorpusStream` に書き出した）を `surfaceCheckAll <corpus> <builtins> <stdlib> <report> --write-queries <dir> --proof-multiplier 10 --proof-steps 100000` に渡す（修正後） | 0 | 1 秒未満 | `tailMatchAgrees=true`、`expectedTailMatch=[2,0]`、`replacements=0`、`matched=3` |
| 同じ実行ファイルに F-CONN の当該入力の交換文書（`<F-CONN の出力>/surface-all-0026/input-0003/exchange/`）を渡す | 1 | 1 秒未満 | `tailMatchAgrees=false`、`expectedTailMatch=[2,1]`（F-CONN の失敗を再現） |
| `cargo test -p benitoite --test desugar_export`（修正後） | 0 | 32 秒 | `97 passed; 0 failed; 4 ignored` |

| 資料 | バイト | SHA-256 |
|---|---:|---|
| 置き換えた写しの `desugarDiff` の報告 | 95,345 | `abc8190efe2e0bcb38d94df5b5bd18c3c342c082ed85354d877717d3c0c52c1d` |
| 束の写し（基準）の `desugarDiff` の報告 | 4,575,825 | `42b28e29bec96b7d6abbcdad186965fa71d3f9baa552160a9f23b6070fa561fc` |
| 当該入力だけの corpus（失敗 2、修正後） | — | `e4bf4dd7e8cbe465138bc7efab9f3094cb5aa2096b1f39db16be58a041c877f4` |
| 同 `surfaceCheckAll` の報告 | — | `d550064e5cf970a981cd9f07489d28dfdbfa55b3fa779d016f2a9e4e2b35c5fc` |

生の出力は作業木の `target/` に置いたままで、改造のディレクトリへは写していない。

## 計画からのずれ・申し送り

- F-CONN の結果は、この修正で古くなる。少なくとも、m1macmini の `program-desugar`（全プログラムの脱糖の比較。基準の書き出しでは上の 1,002 件の不一致で失敗する見込み）、named の `generated-record-property`、`float_and_list_wild.bnt` を含む `surface-all-0026` は、修正後の書き出しでやり直す必要がある。record を欄に持つ取得関数の結果型が変わったので、`FormalOuter.inner`・`Model.Positive.hidden` を呼ぶ入力と、標準の record（`Log.Record.location` など）の取得関数を呼ぶ入力の表層の比較も、修正後の書き出しで確かめ直すのがよい。どの部分をやり直すかは取りまとめが決める。
- `opaque-wrapper-equality.bnt` の `structuralEquality` の不一致は直していない（前節の候補）。
- 全件の書き出しをやり直していない。上の全プログラムの比較は、束の写しの変わった定義だけを置き換えた写しで行った。
- `scripts/check/formal_plan.py` と Lean は変えていない。
