# R10a.12 の結果

2026-11-09。型の直後の篩の `{` から対応する `}` までを、`(`・`[` の中と同じく改行を読み飛ばす範囲にした。群 B の受理の例（S1〜S10・R6）と拒否の例（DET-L22・R6・R7）を `testdata/syntax/` に置き、`stack_probe` に形 `refined-type`・`refinement-predicate` を足した。

## 1. 基準と変えたファイル

- B_WORK: `b39ba2df758e31caa268feae09da41e570a58e5b`
- ブランチ: `m014/r10a.12`
- 追跡しているファイルの変更: 3。ほかに `testdata/syntax/` の新しいゴールデン 15 ケース（49 ファイル）と、この `results.md` を新規に作った。

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/syntax/newline.rs` | `Opening` に篩の `{` の印を足し、`{` の判別・対応する `}` の閉じ方・改行の読み飛ばしを加えた |
| `crates/benitoite/src/syntax/parser/types.rs` | `mod tests` に `multiline_refinement_is_parsed` を足した。構文解析器の本体は変えていない |
| `crates/benitoite/examples/stack_probe/support.rs` | 形の表に `refined-type`・`refinement-predicate` を足し、そのソースを作る腕を足した |

`git diff <B_WORK> --stat` は 3 ファイル・129 行の追加・7 行の削除である（新しいゴールデンと `results.md` は未追跡なので含まない）。

## 2. 複数行の篩の読み方

### 2.1 変えた仕組み

`newline.rs` の `resolve_newlines` は、字句の列を読むときに開きの括弧を積み、`LineBreak` がその内側にあれば NEWLINE を置かずに捨てる。`(`・`[` について行っていたこの扱いに、篩の `{` を加えた。

- `{` は字句として `BadSymbol` であり、字句の種類だけではほかの `{` と区別できない。そこで構文解析器の `types::refinement_ahead` と同じ判別を使う。すなわち、`{` の直後が改行・ファイルの終わり・字句の誤り・`}` のどれでもないときだけ、開きとして積む。
- 積んだ開きには `refinement_brace` の印を付ける。閉じの `}` は、その印の最も内側の開きだけを閉じる。ほかの `}` と `(`・`[` の閉じ方には触れない。
- NEWLINE を残すかの判定で使う `in_parens` に、この印の開きを加えた。これにより、篩の中の `LineBreak` は括弧の中と同じに捨てられる。

構文解析器の側は、`parse_refinement` が束縛名と `|` を必須のまま読み、述語を通常の式として読む。篩として読み始めた後の誤りからの回復も変えていない。読めない入力を捨てて基の型として受理する経路は無い。

### 2.2 読めるようになった形

依頼の形は診断なしで構文解析と整形を通る。

```text
type Window[T](n: Integer) =
  List[T]{xs |
    List.length(xs) = n
    and 0 < n
  }
```

`cargo run -p benitoite -- fmt` の出力は次の形になり、`fmt --check` も通る。

```text
type Window[T](n: Integer) =
  List[T]{xs |
    List.length(xs) = n
      and 0 < n
  }
```

### 2.3 篩でない `{` の扱い

直後が改行か `}` の `{` は開きにしないので、型注釈の後のブロックを書いた誤りの E0212 の経路は変わらない。既存の `brace_after_bind_annotation_keeps_e0212_hint` とゴールデン `c11-braces.bnt`・`brace_next_line.bnt` で確かめた。

同じ行に中身が続く `{` は、R10a.09 の構文解析器が既に篩の形として読む。この形では改行の読み飛ばしも働くため、たとえば `function f() -> Unit { ()\n}` のような誤りでは、回復が改行で止まらず `}` まで読む。受理は変わらず、誤りの入力の診断だけが変わる。この点は第 7 節の申し送りに書いた。

## 3. 構文のゴールデン

### 3.1 置いたファイルと決定

受理の 11 ケースは `.mode` を `fmt-check`、`.exit` を `0` にした。名前解決と型検査はまだ篩・値引数・整数の属性を断るため、構文解析と整形だけを通す。拒否の 4 ケースは `.mode` を `check`、`.exit` を `2` にし、`.diag.json` を置いた。

| ファイル | 決定の例 | 内容 |
|---|---|---|
| `refinement-syntax-s1-brace-accepted.bnt` | S1 | `type Port = Integer{p \| 1 <= p and p <= 65535}`。型の直後の `{` を篩として読む |
| `refinement-syntax-s2-binder-accepted.bnt` | S2 | `type Length[T] = List[T]{xs \| 0 < List.length(xs)}`。束縛名を必ず書き、measure で長さを読む |
| `refinement-syntax-s3-predicate-accepted.bnt` | S3 | `Decimal{v \| 0m <= v and v <= 1m}` と `Integer{n \| 2 * (n div 2) = n}`。述語を通常の式として読む（`div` の行は型検査で断る形であり、この受理は構文の段だけ） |
| `refinement-syntax-s4-deciders-accepted.bnt` | S4 | `not Float.isNaN(v)` と `Option.isSome(o) or Option.isNone(o)`。組込みの判定の綴りを述語に書く |
| `refinement-syntax-s5-record-refinement-accepted.bnt` | S5 | `record Span` と `type ValidSpan = Span{s \| Span.low(s) <= Span.high(s)}`。record 全体の条件を別名で書く |
| `refinement-syntax-s6-value-parameters-accepted.bnt` | S6 | 型引数の後の値引数 `type Window[T](n: Integer) = ...` と、複数行の篩 |
| `refinement-syntax-s7-value-arguments-accepted.bnt` | S7 | `Bounded(List.length(xs))` の値引数の適用 |
| `refinement-syntax-s8-range-parameter-accepted.bnt` | S8 | `[range R: path]` の宣言と `Scope.PathIn[R]`・`File.Read[R]` の使用 |
| `refinement-syntax-s9-range-uses-accepted.bnt` | S9 | 関数型の中の `Scope.PathIn[R]` とエフェクトの引数の `File.Read[R]` |
| `refinement-syntax-s10-proof-steps-accepted.bnt` | S10 | トップレベルの関数への `@proofSteps(200000)` |
| `refinement-syntax-r6-proof-steps-accepted.bnt` | R6 | 正の十進の `@proofSteps(42)` |
| `refinement-syntax-det-l22-comparison-chain-rejected.bnt` | DET-L22 | `Integer{x \| 0 < x < 10}`。E0202「comparison operators cannot be chained」と、比較を分ける修正案 |
| `refinement-syntax-det-l22-interval-shorthand-rejected.bnt` | DET-L22 | `Integer{x \| x in 0..10}`。E0201「expected `}`, found `in`」 |
| `refinement-syntax-r6-proof-steps-rejected-values.bnt` | R6 | `-1`・`0x10`・`1_000`・`"200000"` の 4 つ。それぞれ E0201「expected a positive decimal integer literal, such as `200000`, found ...」 |
| `refinement-syntax-r7-proof-steps-rejected-non-function.bnt` | R7 | data・record・型の別名への `@proofSteps`。それぞれ E0802「`@proofSteps` cannot be written on ...」 |

### 3.2 期待のファイルの作り方

1. `.bnt` と `.mode` を置く。受理の入力は、先に整形して `fmt-check` がそのまま通る形にした。

   ```text
   cargo run -p benitoite -- fmt crates/benitoite/testdata/syntax/refinement-syntax-s1-brace-accepted.bnt
   ```

2. ゴールデンの実行器の書き直しで `.exit` と `.diag.json` を作る。フィルタは新しいファイル名だけに当てた。

   ```text
   cd crates/benitoite
   BENITOITE_GOLDEN_FILTER=refinement-syntax BENITOITE_BLESS=1 \
     cargo test -p benitoite --test golden
   ```

3. 生成された `.exit` と `.diag.json` を読み、第 3.1 節の表のとおりであることを確かめた。受理は 11 件すべて `0`、拒否は 4 件すべて `2` で、符号と位置も表のとおりであった。
4. 書き直さずに `cargo test -p benitoite --test golden` を通した。

単体の実行でも同じ結果を確かめた（受理 11 件は終了 0、拒否 4 件は終了 2）。

```text
<repo>/target/debug/benitoite fmt --check crates/benitoite/testdata/syntax/refinement-syntax-s1-brace-accepted.bnt
<repo>/target/debug/benitoite check --diagnostics=json crates/benitoite/testdata/syntax/refinement-syntax-det-l22-comparison-chain-rejected.bnt
```

### 3.3 どの段で断ったか

DET-L22 の比較の連鎖と区間専用の略記、R6 の 4 つの値、R7 の 3 つの宣言は、いずれも構文解析の段で断れた（E0202・E0201・E0802、終了 2）。したがって、これらの拒否を後の段のゴールデンへ送る例は無い。`0` の拒否は R10a.11 の `refinement-proof-steps-rejected-zero.bnt` が引き続き持つ。

型検査の段でしか断れない形（S3 の `div` など DET-L07 の演算）は、この単位の受理のゴールデンには入れず、R10b の型検査の拒否のゴールデンへ送る。

## 4. 深さの形

### 4.1 足した形

| 形 | ソースの作り方 | 深さ |
|---|---|---|
| `refined-type` | `(Integer){x \| true}` を `n` 回、基の側から括弧で包み、その外側に篩を重ねる | `n + 3` |
| `refinement-predicate` | 篩の述語を `(((true and true and ...)))` にする。外側の括弧は三段で固定し、`and` の連なりを `n` 個にする | `n + 7` |

`refined-type` は、基の型を括弧で包む子と、篩の段と述語の子で一巡ごとに一段深くなる。`refinement-predicate` の `and` の連なりは、深さを一段ずつ数えるが、`exprs::continue_bp` のループで下りる。外側の括弧の三段と、篩の述語の一段を定数にしている。

### 4.2 測定の出力

列は `形,段,深さ,半分の深さの最小スタック,上限の深さの最小スタック,一段あたりのバイト数` である。

| コマンド | 終了状態 | 出力 |
|---|---:|---|
| `cargo run -p benitoite --example stack_probe -- measure refined-type max parse` | 0 | `refined-type,parse,997,491520,950272,919` |
| `cargo run -p benitoite --example stack_probe -- measure refinement-predicate max parse` | 0 | `refinement-predicate,parse,993,81920,147456,131` |
| `cargo run --release -p benitoite --example stack_probe -- measure refined-type max all` | 2 | 第 4.3 節のとおり、check の段で停止 |
| `cargo run --release -p benitoite --example stack_probe -- measure refinement-predicate max all` | 2 | 第 4.3 節のとおり、check の段で停止 |

最適化したビルドでも parse の段だけを測った（`all` が check で止まるため、測れた段の上限を残す）。

| コマンド | 終了状態 | 出力 |
|---|---:|---|
| `cargo run --release -p benitoite --example stack_probe -- measure refined-type max parse` | 0 | `refined-type,parse,997,196608,376832,361` |
| `cargo run --release -p benitoite --example stack_probe -- measure refinement-predicate max parse` | 0 | `refinement-predicate,parse,993,32768,81920,98` |

上限の深さでは、`refined-type` の `997` と `refinement-predicate` の `993` が構文解析を通り、それぞれ 1 増やした `998`・`994` は E0208「the program is nested too deeply」で終了 2 になった。深さの式 `n + 3`・`n + 7` と上限の 1000 が一致している。

上限の深さで要した最小のスタックは、最適化しないビルドで `refined-type` が 950,272 バイト（約 928 KiB）、`refinement-predicate` が 147,456 バイト（約 144 KiB）である。最適化したビルドでは、それぞれ 376,832 バイト（約 368 KiB）と 81,920 バイト（約 80 KiB）である。いずれも 16 MiB を超えない。

`refinement-predicate` の一段あたりは、最適化しないビルドで 131 バイト、最適化したビルドで 98 バイトである。深さ 993 の `and` の連なりを、再帰の積み重ねではなくループで下りていることと整合する。

### 4.3 `all` が止まった段

`all` は、構文解析の後の名前解決が篩を処理系の不具合として断るため、check の段で終了 2 になる。

```text
child exited with 2: check: [Diagnostic { kind: Internal, severity: Error, code: None,
  message: "refined type reached name resolution", ... }]
```

名前解決と型検査の篩の対応は、この単位より後の段（R10a.13 以降）で入る。この単位で測れた段は parse までである。`pipeline` の `stages_fit_the_measured_stack_through_refined_types` を足すかは、取りまとめが測った値を見て決める（第 7 節）。

## 5. 途中の検査

すべて作業ディレクトリの根で実行した。作業末の `scripts/check.sh --level work` は取りまとめが実行するので、実行していない。

| コマンド | 終了状態 | 主な出力 |
|---|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | `Finished \`dev\` profile [unoptimized + debuginfo] target(s)` |
| `cargo test -p benitoite --lib -- --exact syntax::parser::types::tests::multiline_refinement_is_parsed` | 0 | `test result: ok. 1 passed; 0 failed` |
| 群 B の既存のテスト 10 件の `--exact`（第 6.1 節の一覧） | 0 | 各 `test result: ok. 1 passed; 0 failed` |
| `cargo test -p benitoite --lib syntax::` | 0 | `135 passed; 0 failed; 0 ignored`（2.87 秒） |
| `cargo test -p benitoite --lib cli::tools::formatter` | 0 | `32 passed; 0 failed; 0 ignored`（0.60 秒） |
| `cargo test -p benitoite --test golden` | 0 | `2 passed; 0 failed`（57.89 秒。全ケース） |
| `cargo test -p benitoite --test spec_examples` | 0 | `7 passed; 0 failed`（3.46 秒） |
| `cargo test -p benitoite --test random_programs` | 0 | `7 passed; 0 failed`（47.73 秒） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 警告なし |
| `cargo fmt --all -- --check` | 0 | 差なし（先に `cargo fmt --all` を実行） |
| `git diff <B_WORK> -- crates/benitoite \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` | 1 | 0 行（`grep` が一致なしで終了 1） |
| （追加）`cargo test -p benitoite --lib` | 0 | `1418 passed; 0 failed; 22 ignored`（79.66 秒） |

## 6. test-audit の作成時の関門

問いの文は `r10a/detail.md` の第 4.0 節のとおりに写す。

### 6.1 足したテスト

- 単体テスト: `syntax::parser::types::tests::multiline_refinement_is_parsed`
- ゴールデン: 第 3.1 節の 15 ケース（受理 11・拒否 4）
- 群 B の既存のテスト（`--exact` で実行した）: `refinement_after_named_type_is_parsed`・`refinement_inside_list_and_function_types_is_parsed`・`brace_after_bind_annotation_keeps_e0212_hint`・`refinement_without_binder_is_a_syntax_error`・`alias_value_parameters_follow_type_parameters`・`value_arguments_use_call_rules`・`range_parameter_declares_its_kind`・`missing_range_keyword_gets_a_fix`・`syntax::parser::items::tests::proof_steps_takes_one_positive_decimal_integer`・`cli::tools::formatter::tests::refined_types_keep_the_brackets_and_the_binder`

### 6.2 `multiline_refinement_is_parsed`

1. 守るもの: 型の直後の `{` から対応する `}` までの改行が式の区切りにならず、束縛名の後の述語と、その後の宣言が今までどおり読まれること。基が `List[T]`、束縛名が `xs`、述語が `List.length(xs) = n and 0 < n` の連言になること。
2. 現実的な退行: 改行の判定が篩の `{` を開きにしない、閉じの `}` で開きを閉じない、`{` の判別を構文解析器と食い違わせる、述語の `and` を改行で切り落とす、誤りからの回復が後続の宣言を失う、のいずれか。
3. 既存のテストが捕まえない理由: 篩の単体テストはすべて一行の入力を使い、改行の判定を通る複数行の篩が無かった。E0212 のテストはブロックの `{` だけを見て、篩の内側の改行を見ない。
4. 差し込み口: 要さない。公開の `parse_source` と本物の字句解析・改行判定だけを使う。

### 6.3 受理のゴールデン（11 件）

Q1・Q2 は行ごとに、Q3・Q4 は 11 件に共通の答えとして書く。

| ファイル | Q1 守るもの | Q2 現実的な退行 |
|---|---|---|
| S1 | 型の直後の `{` が篩として読まれ、別名の型になる | `{` を読まずに型の誤りにする、整形が `{`・`}` を落とす |
| S2 | 束縛名と `List.length` の measure が述語として読まれる | 束縛名を固定名にする、measure を一般の呼び出しとして落とす |
| S3 | 述語が通常の式の文法で読まれ、`and`・`div`・Decimal のリテラルが残る | 専用の文法に切り替えて `div` を構文の誤りにする、`and` を切り落とす |
| S4 | `not`・修飾した判定の呼び出しが述語として読まれる | 判定の綴りを予約語として拒否する、修飾名を読まない |
| S5 | record の型に篩を付けた別名と、射影の呼び出しが読まれる | record の型を基にした篩を読まない、射影を式として読まない |
| S6 | 型引数の後の値引数と、複数行の篩が読まれる | 値引数の宣言を型引数として読む、複数行の篩を切り落とす |
| S7 | 値引数の適用が型の位置で読まれる | 値引数を関数の引数の並びと取り違える、適用を読まずに構文の誤りにする |
| S8 | `range R: 種類` の宣言と、型・エフェクトの引数の `R` が読まれる | `range` を制約として読む、範囲の種類を落とす |
| S9 | 関数型の中とエフェクトの引数の中の `R` が読まれる | 関数型の引数で範囲の名前を型引数として読めない、エフェクトの引数を落とす |
| S10 | トップレベルの関数の `@proofSteps(200000)` が読まれる | 整数の引数を文字列として読む、属性を落とす |
| R6 | 正の十進の `@proofSteps(42)` が読まれる | 正の十進を誤りにする、値の桁を落とす |

3. 既存のテストがその失敗を捕まえない理由: `testdata/syntax/` には、篩・値引数・範囲パラメータを構文の受理として通すゴールデンが無かった。単体テストは AST を見るが、CLI の `fmt-check` の終了状態と整形の冪等性は見ていない。既存の `refinement-proof-steps-accepted.bnt` は一行の属性だけを覆う。
4. 差し込み口: 要さない。既存の `fmt-check` の方式と `BENITOITE_BLESS`（テストの実行器だけが読む）をそのまま使う。

### 6.4 拒否のゴールデン（4 件）

Q1・Q2 は行ごとに、Q3・Q4 は 4 件に共通の答えとして書く。

| ファイル | Q1 守るもの | Q2 現実的な退行 |
|---|---|---|
| DET-L22 比較の連鎖 | `0 < x < 10` が E0202 になり、比較を分ける修正案が付く | 連鎖を入れ子の比較として受理する、符号を変える、修正案を落とす |
| DET-L22 区間の略記 | `x in 0..10` が E0201 の構文の誤りになる | `in` を演算子として受理する、別の式として読み飛ばす |
| R6 の値 | `-1`・`0x10`・`1_000`・`"200000"` が E0201 になり、`200000` の形を示す | いずれかを正の十進として受理する、符号を変える、位置を `@proofSteps` にする |
| R7 の宣言 | data・record・型の別名への `@proofSteps` が E0802 になる | トップレベルでない宣言にも属性を付けて受理する、宣言の種類を取り違える |

3. 既存のテストがその失敗を捕まえない理由: R6 のゴールデンは `0` の 1 件だけで、十六進・`_`・文字列・負の数を CLI の診断 JSON と終了状態で見ていない。DET-L22 と R7 のゴールデンは無く、単体テストは符号と AST を見ても CLI の出力と終了状態を見ない。
4. 差し込み口: 要さない。既存の `check` の方式と `.diag.json` だけを使う。

## 7. 計画からのずれと申し送り

- **`stages_fit_the_measured_stack_through_refined_types` は足していない。** `pipeline.rs` はこの単位で触れるファイルの外であり、detail.md の第 6.3 節も「測った値を見て取りまとめが決める」としている。上限の深さの最小スタックは 16 MiB を大きく下回る（第 4.2 節）。足すかは取りまとめが決める。
- **`refined-type` は `List[…]` で包む形ではなく、基を括弧で包んで篩を重ねる形にした。** 依頼の例は「`List[…]` で包む・篩の基を括弧で包むなど」のどちらでもよく、一段ごとに深さが増えることを優先した。`List` で包む形も同じ深さの数え方で作れる。
- **`refinement-predicate` は外側の括弧を三段に固定し、`and` の連なりを長くした。** 述語の連なりがループで下りているかを測るには、`and` の数を深さの主な原因にする必要がある。三段の括弧は定数で、測定値の一段あたり 131 バイト（最適化しないビルド）は、`and` の数が増えても再帰が積み重ならないことと整合する。
- **S3 の受理のゴールデンに `div` を入れた。** S3 の候補の例をそのまま使うためであり、この受理は `fmt-check` の構文の段だけを意味する。`div` を篩の中で拒否する型検査は DET-L07 であり、R10b の拒否のゴールデンへ送る。
- **S10 と R6 の受理のゴールデンは、どちらも `@proofSteps` の正の十進を確かめる。** S10 は属性の綴りと置き場所、R6 は値の形の決定であり、決定が別なのでファイルを分けた。
- **同じ行に中身が続く `{` の診断が、改行の読み飛ばしで変わりうる。** この `{` は R10a.09 の構文解析器が既に篩の形として読むため、改行の判定も同じ判別に揃えた。受理は変わらないが、`function f() -> Unit { ()\n}` のような誤りでは、回復が改行で止まらず `}` まで読む。E0212 の経路（`{` の直後が改行か `}`）は変えていない。同じ行のブロックの `{` に E0212 の修正案を併記するかは、R10a.09 の申し送りと同じく R60 で決める。
- **値引数・範囲パラメータ・整数の属性を `check` で受理するゴールデンは、後の段へ送った。** 名前解決と型検査がまだこれらを処理系の不具合として断るため、この単位では `fmt-check` の受理だけを置いた。`check` の受理は、それぞれの段の作業（R10a.13 以降・R10a.21）で足す。
- 設計書（01-02 の文法と属性）は変えていない。この単位で触れるファイルの外であり、D10 で反映する。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base b39ba2df758e31caa268feae09da41e570a58e5b --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally,release_stack --test golden --test spec_examples --test random_programs --test fmt_command`（通常の選択を dry-run で確かめ、release_stack を足した。macOS の `/usr/bin/time -l` を付けて一度） |
| 終了状態 | 0（selected checks passed）。lib 1,418 件成功・22 件 ignored。統合テストは 23・2・7・7 件成功。release_stack（最適化したビルドでの深い再帰のテスト）10 件成功 |
| 外側の時間・最大常駐量 | 297.79 秒・4,817,879,040 バイト |
| ヒープの検査 | 対象外。構文解析器・ゴールデン・stack_probe だけを変え、07-03「四水準の責任と例外」の例外の行に当たらない |

stack_probe（最適化したビルド、`measure <形> max all`。出力は 形,段,深さ,最小のスタック,…）: `list-type,all,997,770048,1540096,1543`、`function-type,all,997,458752,901120,886`。`refined-type` と `refinement-predicate` は名前解決が篩型をまだ断るので `all` は測れず、`parse` の値は上の担当の節のとおり（いずれも 16 MiB を大きく下回る）。`stages_fit_the_measured_stack_through_refined_types` は、篩型が全ての段を通る群 D 以降で足すかを決める。
