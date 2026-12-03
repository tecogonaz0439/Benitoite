# RV-R60.A R60 の群 A（篩の判定の診断と型の表示）の独立レビュー

2026-11-27。対象は統合の枝 `m014/r60-int` の `e73bf34d05060dc8e42308af118ecc1945db3006` と、`3c0d927c651fc4a6e2bd5dffdaab73eeed68234c`（R60 の詳細の了承の取り込み）からの差分である。単位は R60.01・.01b・.01c・.02・.03・.04・.05・.06・.07・.08 と R60-L.01。計画の正は [r60/detail.md](../r60/detail.md)・[units.md](../r60/units.md)・[signatures.md](../r60/signatures.md)・[checks.md](../r60/checks.md)・[obligations.md](../r60/obligations.md)、各単位と集約の記録は [r60/results.md](../r60/results.md) である。レビューアは Claude（群のレビュー、J-R60-8）。リポジトリのコードは変えていない。

所見は重 0・中 4・軽 8・情報 6。受理と拒否の変化は、基準と HEAD の処理系を同じ入力で比べて確かめた（「確かめたこと」の 1）。

## 結論

- 受理と拒否: 変化を見つけていない。符号の変化は J-R60-2 の E0481 と、`@proofSteps(n)` の溢れ（終了 3 の処理系の不具合 → E0201 の終了 2。どちらも受理しない）だけである。R60.06〜.08 の構文解析・名前解決の変更（`expect_name_with`・`unexpected_with`・`push_type_param`・`proof_steps_integer`・`report_unclaimed`・`range_argument_error`・`undeclared_name`・別名の範囲の種類）は、読む字句・残す AST・回復・報告の件数を変えていないことをコードで確かめた。R60.05 の分解（`decompose`）は `trace: None` で `decompose_within` が `decompose` を直に呼び、断る箇所は同じ `Mismatch` を返す。
- 例外として、受理は変えないが符号の選び方が型の表示に依る箇所が一つある（軽-1）。
- 義務: 群 A の行は R60 の部分をおおむね満たす。欠けは O122（群 A の short の記録が無い。中-4）と、O069 の行 9・11 が lib だけであること（受け入れてよい。下の表）。
- 単位の完了条件の未達（R60.02 の golden の無い 3 か所、R60.03 の入力から届かない 2 理由、R60.05 の O069 の行 9・11）は、届かない理由が記録にあり、同じ組み立ての関数を通る golden か lib の試験があるので、受け入れてよい。ただし R60.02 の隠れた層の衝突（`layers.rs`）は軽-1 の理由で入力を作れないことの意味が変わったので、記録に一文を足す。

## 所見

### 中

**中-1 依存する関数型の反例の変数名が、引数の位置を逆に数えて誤る（再現した）**

- 場所: `crates/benitoite/src/typeck/text.rs` 785 行（`counterexample_name` の `TermVar::Bound(depth) => format!("parameter {depth} of the function type")`）。あわせて 340・352 行の `required_hidden`・`required_flipped_hidden` の選び方（`crates/benitoite/src/types/mod.rs` の `show_refinement_pred` が `Bound(k>0)` を描かない）。
- 問題: `Bound(k)` は依存列の内側から数えた番号（`Decomposer.binders` に外側から積み、葉の内側が 1）であり、引数の位置ではない。引数が二つ以上前にある形で、反例の名前が別の引数を指す。また述語が関数型の名前付きの引数（`a`）だけを読む場合も「call argument or an unnamed value」を読むとして述語を隠す。
- 再現（intelmacmini、HEAD の処理系の `check`）:

  ```text
  function apply(f: function(a: Integer, b: Integer, c: Integer{v | 0 < v}) -> Unit) -> Unit
    f(a: 1, b: 2, c: 3)
  end function
  function main() -> Unit
    bind g <- lambda(a: Integer, b: Integer, c: Integer{v | b < v}) -> Unit
      ()
    end lambda
    apply(f: g)
  end function
  ```

  出力は `counterexample: v = 1, parameter 1 of the function type = 1, parameter 2 of the function type = -9223372036854775808`。`b < v` を偽にする `b = 1` が「parameter 1」と呼ばれ、`b` は 2 番目の引数である。述語を `a < v` にすると `parameter 2 … = 1` になり、`a`（1 番目）を 2 番目と呼ぶ。どちらも求める条件は `the given value's type has a refinement condition here that refers to a call argument or an unnamed value, so it is not shown` で、名前の分かる `b < v` を示さない。既存の golden `types/refinement-o069-dependent` は引数が二つで、`Bound(1)` と 1 番目が偶然一致するので誤りが表に出ていない。
- 修正案: 葉の `binders` の並び（`SubtypeSite.binders`）と行き先の関数型の `param_names` を `RefineCondition` に渡し、`Bound(k)` を `binders.len() + 1 - k` 番目の引数の名前（`b`）で示す。述語の表示にも同じ名前の表（`show_term` の `bounds`）を渡して、名前の引ける依存の述語を `required_flipped` で示す。引数が三つの依存の形の golden を足す（今の `refinement-o069-dependent` は誤りを捕まえない）。

**中-2 篩の述語の字面が、利用者の書けない内部の形や Rust の書式で出る（再現した）**

- 場所: `crates/benitoite/src/types/mod.rs` の述語の項の表示。Rust の `{:?}` は 4 か所（1945・1948 行の `String.charactersIn` の `minimum`・`maximum`、2026 行の `Term::Character`、2034 行の `Term::String`）。内部の形は 56〜61 行の `Float64(0x…)`・`Float32(0x…)`、67 行の十進の小数 `{coefficient}e-{scale}`、63 行の `#bytes[N]`、2036〜2041 行の対応 `#[…] => […]`、72〜75 行の `decimal_represented`・`member`・`target(…)`。
- 問題: R60.01 の完了条件（`#数字`・`constructor_is`・`rvar 数字` が 0）は満たすが、項目 3 の観点の「Rust の `{:?}` と内部の表記」が残る。J-R60-10 の案 B により、同じ文字列が `CheckError.expected`（実行時の値）と derive の在庫・外部の照合にも入る。R60.03 が指摘した「述語のリテラルは `{:?}`、反例の値は Show」の食い違いは上の 4 か所で、反例の側（`typeck/text.rs` の `quoted`）だけが Show の逃がしを使う。
- 再現（HEAD の `check`）:
  - `function f(x: Float{v | v < 1.5}) -> Unit` に `f(x: 2.0)` → `= note: the destination requires `v < Float64(0x3ff8000000000000)``。
  - `function f(x: String{s | not (s = "\$a\t")}) -> Unit` に `f(x: "\$a\t")` → `= note: the destination requires `not (s = "$a\t")``。Rust の `{:?}` は `$` を逃がさないので、写して書くと補間 `$a` になる。
- 修正案: 文字と文字列は反例と同じ `base::literal::escape_into` で描く（4 か所）。浮動小数点数は Show と同じ十進の表示（03-06「標準の型クラス」の Float の Show）で描き、往復しない値だけを `Float.fromBits` などの書ける式にする。十進の小数も Show の書式に揃える。届かない形（bytes・対応の値の項、`decimal_represented`・端点の `member`・`target`）は届かないことを記録に書くか、docs/todo へ登録する。どこまで直すかは群 A の締めで設計者に問う（R60.03 の問いと同じ問い）。直す場合は J-R60-10 の案 B の読者（`CheckError.expected` の期待、V10 の互換登録の一覧）も同じ単位で追随させる。

**中-3 `@proofSteps` を書けない位置の E0475 にも「上限を上げよ」の修正案が出る（再現した）**

- 場所: `crates/benitoite/src/typeck/text.rs` 573〜580 行（`proof_cut_off` の `UnknownReason::StepsExhausted` の腕が常に `raise_limit` を付ける）。`@proofSteps` はトップレベルの関数だけに書ける（`syntax/parser/items.rs` 225 行の `"proofSteps" => function`）。
- 問題: 実装（`implement … end implement`）のメソッドの本体で steps を使い切ると、E0475 に `raise the limit with `@proofSteps(n)`` が付く。メソッドの前に `@proofSteps(10000000)` を書くと E0201 `expected `function`, found `@`` になる。R60.06 が見つけた「当てると別の誤りになる修正案」と同じ種類である。説明の文（`explain`・生成 Skill）も同じ案内を無条件に書く。
- 再現: R60.04 の golden `types/refinement-e0475-steps-exhausted` の `inherited` と同じ引数・本体を、トレイトのメソッドの実装に置いた入力で、E0475 と三つの修正案（annotate・split・raise_limit）が出た。メソッドに属性を付けた入力は E0201 だった。トップレベルの関数の中のラムダは、囲む関数に属性を書けるので正しい案内である。
- 修正案: 義務の持ち主が `@proofSteps` を書けない宣言（実装のメソッド、定数など）のときは `raise_limit` を付けず、その理由を注記にする。説明の文は「トップレベルの関数では」と限る。golden を一件足す。

**中-4 群 A の取り込みの後の short の記録が無い（O122）**

- 場所: [r60/results.md](../r60/results.md)（群 A の各取り込みの節）、[checks.md](../r60/checks.md) 第1節、[obligations.md](../r60/obligations.md) の O122 の行。
- 問題: checks.md 第1節と O122 は、処理系を変えた群の取り込みの後ごとに short を置く。群 A は型検査の義務の経路（`typeck/calls.rs` の `refine_arg_positions` の記録、`records.rs` の欄の位置の記録、R60.05 の `decompose_within`）と表示の関数を変えたが、results.md に short の実行も、取りまとめが対象外とした理由も無い。
- 修正案: 群 A の締め（このレビューの処置の後）に `python3 tools/bench/compare/run.py --tier short --state before=3c0d927c651fc4a6e2bd5dffdaab73eeed68234c --state after=<群 A の取り込み後>` を実行して `r60/results.md` に記す。対象外にするなら理由を書く。

### 軽

**軽-1 隠れた層の衝突の符号（E0474 か E0401 か）が型の表示の一致で決まり、R60.01 がその条件を動かした**

- 場所: `crates/benitoite/src/typeck/solve/layers.rs` 821 行（`if ctx.show_type_with(solver, &left) == ctx.show_type_with(solver, &right)` なら E0474 と `HIDDEN_LAYER_CONFLICT`、違えば E0401）。
- 問題（読めば確定する点）: 二つの型が表示で区別できないときだけ E0474 になる。R60.01 は局所を含む層を基の型でなく束縛の名前で示すようにし（同じ名前で束縛し直した局所は区別しない）、名前を引けない範囲変数を `[_]` にした。同じ入力で表示の一致が変わると符号が E0474 と E0401 の間で入れ替わる。符号の変化は J-R60-2 の外である。R60.02 はこの箇所の入力を作れなかったので（25 本の探り）、今の golden と承認済みの期待には現れない。
- 実行しないと分からない点: この箇所に入力から届くか、届くなら符号が変わるか。確かめていない。
- 修正案: 表示の文字列の一致ではなく、表示が描かない層の有無（`refinement_is_displayable` が偽の層を両側が持つか）で判定するか、R60.02 の記録に「表示の規則を変えると符号の選び方が変わる箇所であり、入力から届かないことを .21 の対応表で確かめる」と書いて K10 へ渡す。`HIDDEN_LAYER_CONFLICT` の「omitted from this type display」は、局所の層を示すようになった後は引数のスロットの層だけを指す。

**軽-2 `unsupported` の注記の例が、record の欄の無い入力にも出る（再現した）**

- 場所: `crates/benitoite/src/diag/codes.rs` 978 行（E0474 の `unsupported`: `building concrete values for terms of this kind, such as record fields, is not supported, …`）。
- 再現: `String{s | not (s = "\$a\t")}` と `String{s | String.charactersIn(text: s, minimum: '\'', maximum: 'z')}` の拒否で、理由 `a key of the candidate cannot be realized` とともにこの注記が出た。どちらも record の欄を含まない。
- 修正案: 例の句を外すか、候補の鍵の種類（欄の射影・measure など）を注記の引数にして示す。

**軽-3 型板の鍵が見つからないとき、鍵の名前をそのまま利用者向けの文にする**

- 場所: `crates/benitoite/src/typeck/text.rs` 518 行（`refine_extra` の `.map_or(key, …)`）と 642 行（`reason_position` の `because` の同じ形）。
- 問題: 鍵を書き誤ると `in_parameter` のような内部の名前が注記に出る。units.md の「読めない値を黙って落とさない」の逆向きの弱め方である。今は全ての鍵が表にあり、lib の試験が文を確かめるので出ない。
- 修正案: 見つからなければ `debug_assert!` か `InternalError` 相当の扱いにする（本番では panic を使わない規約に合わせ、空にせず鍵を出す今の形を残すなら、全ての鍵が E0474・E0401 の表にあることを lib の試験で列挙して確かめる）。

**軽-4 存在しない設計書の節を引くコメントが一つ残る**

- 場所: `crates/benitoite/src/typeck/context.rs` 2500〜2501 行（`refine_site` の「設計書 02-10「E0474 の注記」」）。R60.02 は 12 行を「診断コード」へ直したが、改行をまたぐこの一行が残った。群 A の差分の追加・変更の行のコメントが引く節（改行をまたぐものを含む）を全て見出しと照らし、存在しないのはこの一つだけだった。
- 修正案: 「02-10「診断コード」」に直す（.22 で E0474 の節を足すならその節へ）。

**軽-5 群 A が足したコメントに作業の ID が増え、.19 の検索の形に入らないものがある**

- 場所: `crates/benitoite/src/typeck/tests/refine_check.rs` 481・494 行（R60.05 が足した `O069 の位置の表`）、235 行（同じ語）。`crates/benitoite/src/types/mod.rs` 2179 行（R60.01 が書き直した行に `RV-R10b.D の所見 7` を残した）。
- 問題: AGENTS.md「コメントと名前」は作業の ID を引かない。detail.md 第3.4節の検索の形（`R10a.12`・`L70.36`・`RV-R10b.E`・`J-R30-9`・`DET-R03`・`K10.2`・`V10.1`）は義務の番号 `O069` を拾わない。
- 修正案: .19・.20 の依頼に `O[0-9]{3}` を検索の形として足す。R60.05 の行は「O069 の位置の表」を r10b の結果の文書ではなく 02-05「篩の検査の診断コード」の位置の規則で言い換える。

**軽-6 E0520 の種類の修正案が、同じ名前の範囲パラメータの宣言を勧める**

- 場所: `crates/benitoite/src/diag/codes.rs` の E0520 の `kind`（``declare a range parameter of kind `{expectedScopeKind}` for this position, such as `[range {param}: {expectedScopeKind}]` ``）、golden `types/range-parameter-kind`。
- 問題: `{param}` は既に別の種類で宣言した名前（golden の `R`）である。例のとおりに足すと名前が重なり、宣言を書き換えると同じ範囲パラメータの他の使い方（golden の `path` 関数の `Scope.PathIn[R]`）が別の E0520 になる。置き換えを持たない文なので当てて壊れる形ではないが、読み手を誤らせうる。
- 修正案: 例を「別の名前の範囲パラメータ（`[range S: path]`）を足し、この位置で使う」にする。

**軽-7 `<>` を書いても多くの位置で `not (v = 5)` と表示される（再現した）**

- 場所: `crates/benitoite/src/types/mod.rs` の `show_pred`（`Pred::Not(Pred::Eq…)` を `not (…)` で描く）。R60.01 の結果の表は「`a != b` → `a <> b`」とするが、篩の下ろしが `<>` を否定した等号にした形（R60.01c が E1010 で記録）では `not (v = 5)` になる。
- 再現: `function f(x: Integer{v | v <> 5})` に `f(x: 5)` → `the destination requires `not (v = 5)``。ラムダの引数の `Integer{v | v <> 5}` でも同じだった。
- 修正案: `Pred::Not(Pred::Eq(a, b))` を `a <> b` で描く（意味は同じで、利用者の書いた形に近い）。直さないなら 02-10「型の表示」（.22）に下ろしの形で示すことを書く。

**軽-8 `implement[R: path]` の E0222 の置き換えを当てると E0345 になる（基準からの振る舞い、再現した）**

- 場所: `crates/benitoite/src/syntax/parser/types.rs` の `push_type_param`（実装の頭は関数と同じ `full` の並びで読み、`report_missing_range_keyword` が `range R` の置き換えを付ける）。
- 再現: `implement[R: path] Named[Integer]` は E0222 と置き換え `implement[range R: path]` を出し、置き換えた入力は E0345 `a range parameter cannot be declared here` になった。基準の処理系も同じ E0222 を出す。R60.06 が取りまとめへ返した件である。
- 修正案: 群 A の締めで受け持ちを決める。R60.06 が data・record に付けた置き換えなしの注記（E0425 の `range_kind` と同じ趣旨）を、実装の頭の E0222 にも使う。直さないなら docs/todo に登録する。

### 情報

1. **合成表の `CheckError.expected` の表示器（L70 #17）**: units.md の R60.01b の完了条件「同じ表示に揃える」は満たしていない。R60.01b は Lean の型が束縛の名前を持たないことを理由に J-R40-9 の案 A（比較から `expected` を外す）のままにし、取りまとめへ返した。detail.md 第7節の 8（全ての読者で同じ書式）も、この表示器と節の範囲変数（実行時の値は `[_]`、診断は `[R]`）の二点で例外になる。群 A の締めで閉じ方を決め、results.md に書く。
2. **R20-a-fix の所見 9 の残り**: `CheckFailure` へ写す補助（停止 5 つ、不正 4 つ）は R60.04 が数えて残した。detail.md 第3.5節は「残っていれば取りまとめへ返す」なので、閉じるか docs/todo へ回すかの判断が要る。
3. **O069 の行 11 の E0501**: 渡した関数値の効果が引数の関数型の効果の行に収まらないことを示さない（R60.05 の申し送り）。効果の推論の診断で群 A の単位の外である。受け持ちを決めるか docs/todo へ登録する。
4. **R60.07 の単位の外の三件**（E0247 の属性の一覧、E0802 の説明、E0220 の説明）と、R60.08 の docs/todo の候補（閉じの `}` の無い式の位置の `{`）は、群 A の締めで扱いを決める。
5. **深い再帰の試験**: `stages_fit_the_measured_stack_` は診断の無い入力だけを通すので、R60.01 の表示と R60.05 の `trace`（`decompose_within` が段ごとに枠を一つ足す）の診断の経路の深さを測らない。判定の経路の `decompose` も、`trace: None` で `decompose_within` の枠が一つ増える。lib_default が ignored でない 6 件を通しているので、今の深さの上限での退行は捕まえる見込みである。ignored の 4 件（deep_records・deep_blocks・nested_patterns・nested_lists）は R60.08 の後に走らせていない。段末の stage か R60.05 の後の版で一度走らせるとよい。
6. **生成 Skill**: HEAD で `cargo run -p benitoite --example gen_skill` を走らせ、作業木に差が出なかった（`skill/references/` と `bundle.rs` が生成の出力と一致）。

## 確かめたこと

1. **受理と拒否の比較**: intelmacmini に基準（`3c0d927c6`）と HEAD（`e73bf34d0`）の作業木 `~/src/benitoite-m014/rva-base`・`rva` を作り、どちらも `cargo build -p benitoite --bin benitoite`（debug）でビルドした。HEAD の `crates/benitoite/testdata`・`crates/benitoite/tests`・`tools/derive/examples`・`r60/`（単位の探りの入力）の全ての `.bnt` と、このレビューの探りの入力を、両方の処理系の `check --diagnostics=json` に通し、終了状態と（符号・重さ・主位置）の列を比べた（台本 `~/src/benitoite-m014/rva-compare.py`）。結果は下の「比較の結果」。
2. **コードの読み**: 構文解析（`syntax/parser/mod.rs`・`types.rs`・`items.rs`・`foreign.rs`）、名前解決（`resolve/scope.rs`・`walk.rs`・`collect.rs`・`mod.rs`）、型検査（`typeck/context.rs`・`decls.rs`・`calls.rs`・`records.rs`・`generate.rs`・`refine_check.rs`・`refine_lower.rs`・`solve.rs`・`solve/layers.rs`・`text.rs`）、表示（`types/mod.rs`）の差分を全て読んだ。`upper`・`finalize` など診断の経路で新しく呼ぶ関数は状態を変えない（`&self`）。`Ty::show` の文字列を比べる箇所は `layers.rs` 821 行（軽-1）と、`solve.rs` 2201 行の `expanded` の注記の有無（注記だけ）の二つだった。
3. **文言の置き場所**: 群 A が足した英語の文は `diag/codes.rs` と各モジュールの `text`（`typeck/text.rs`・`syntax/parser/text.rs`・`resolve/text.rs`・`proof/text.rs`・`types/mod.rs` の `text`）にあり、処理を書く関数に直に書いた文は試験の外に無い。型板の空欄は、足した全ての鍵について引数を渡す経路を読んで確かめた（`E0513` の `range_declared` は範囲パラメータがあるときだけ、`E0306` は判定の関数の出どころが引けるときだけ付ける）。JSON の `notes` と文章は同じ `Diagnostic.notes` から描くので一致し、R60.05 の `notes-match.py` も 18 本で確かめている。
4. **実装の規約**: 追加した非試験の行に `unwrap`・`expect`・`panic!`・`todo!`・`#[allow]`・数値の `as` は無い。新しい公開の関数と型は `///` を持つ（`text` の子のモジュールの定数は周りと同じく `//` の見出しの下に並ぶ）。実行時の値を辿る処理は足していない（`show_pred` は明示の積み重ね）。
5. **formal/**: `comment_only_diff.py` を基準と HEAD で走らせ、68 ファイルの追加 327 行・削除 333 行が全てコメントで、コードの行の変化が 0 であることを確かめた。行の目視の標本でも、`--` か `/- -/` の中の文の置き換えだけだった。
6. **ゴールデンの一覧**: 基準から書き直した既存の `.diag.json` は 7 件（`handlers/f1-arguments-extra`・`-missing`・`-ordinary`、`names/refinement-r9a-tester-name-collision`、`syntax/c11-attribute-unknown`、`syntax/refinement-syntax-det-l22-interval-shorthand-rejected`、`types/refinement-pending-obligation`）、新しい `.diag.json` は 52 件、新しい `.bnt` は 53 件（受理の `refinement-o069-accepted` を含む）で、各単位の results.md の表の和（書き直し 7、新規 .02 10・.03 5・.04 2・.05 16・.06 1・.07 8・.08 10）と一致する。R60.03・.05 が書き直した `record-unproved`・`absent-local` は R60.02 の新規であり、承認済みの期待に行が無い。集約の results.md の各取り込みの申し送り（.23・K10 へ）にも全て載っている。

### 比較の結果

入力 1,246 本のうち、終了状態か（符号・重さ・主位置）の列が違ったのは 8 本で、全て許された変化か文言だけの変化だった。受理（終了 0）に変わった入力と、受理から拒否に変わった入力は 0 本である。

| 入力 | 基準 | HEAD | 分類 |
|---|---|---|---|
| `testdata/types/refinement-e0481-coefficient-representation`、`r60/r60.04/probes/p1`・`p2`・`p4` | E0475（終了 2） | E0481（終了 2）、件数と位置は同じ | J-R60-2 の符号の変更 |
| `testdata/syntax/refinement-syntax-r6-proof-steps-too-large-rejected`、`r60/r60.08/probe/p6a` | 終了 3（処理系の不具合、診断なし） | E0201 ×2（終了 2） | `@proofSteps(n)` の溢れ（R60.08 の (6)）。どちらも受理しない |
| `testdata/lexical/refinement-bar-outside` | E0105 | E0105（同じ位置） | 主位置のラベルの文だけ（台本が位置の欄にラベルを含めたため差に数えた） |
| `testdata/types/refinement-implementation-target` | E0479 | E0479（同じ位置） | 同上 |

生成 Skill は、HEAD の作業木で `gen_skill` が終了 0、作り直しの後の `git status --short` が空だった。

## 義務の対応表（群 A の行）

| 義務 | R60 の部分（群 A） | 満たした試験・golden | 欠け・残り |
|---|---|---|---|
| O026 | 実現できなかった候補を反例と呼ばない | lib `typeck::tests::refine_check::refine_counterexample_and_candidate_display`（8 理由）。golden: `refinement-e0474-unproved-string`・`-unproved-nonempty`・`-record-unproved`・`-unproved-atom`・`-unproved-premise`・`-unproved-goal`（6 理由）、反例 `refinement-e0474-counterexample-show`・`-argument` ほか | `NegativeMeasure`・`InvalidCharacterCode` は lib だけ（入力から届かない理由が r60.03 第3.2節にある）。受け入れてよい。軽-2 の注記の例 |
| O069 | F3 の位置・効果の行・Fail・旧受理の拡大の表を診断・JSON・署名の表示に一致 | lib `function_position_notes_follow_f3`（表の 14 行と追加の 5 行）、golden `refinement-o069-*` 17 件、既存 `types/arity`・`arity-single`。JSON と文章は `notes-match.py` で 18 本。署名は `refinement-o069-standard-signature` | 行 9（効果の縮小）・行 11（Fail の縮小）と「共変の位置の中の不変の型引数」は lib だけ（CLI では先の段が断る）。受け入れてよい。行 11 の E0501 の文は情報 3。依存する引数の名前は中-1。D10 の部分は残る |
| O118 | 閉じた L 段のコメントの作業 ID（R60-L.01） | `scan_ids.py` の基準 292 行・67 ファイル → 0、`comment_only_diff.py`、`lake build` | `.19`・`.20` の部分は群 E。群 A が足した `O069` の参照（軽-5）。`formal/README.md` などの Markdown 3 か所は取りまとめの判断待ち（r60-l.01 の記録） |
| O152 | steps の使用数・上限・出どころ・版、問い合わせ一つあたり、証明書の番号を出さない（診断の部分） | golden `refinement-e0475-steps-exhausted`（出どころ `function`・`default`）、`refinement-e0481-coefficient-representation`、lib `proof::decide::tests::representation_and_steps_are_distinct`（`usage.limit` と `limit.value`） | 報告の部分は .15。中-3（書けない位置の `raise_limit`） |
| O161 | 係数の表現外と steps の超過を診断で分ける | 同上の golden 2 件と lib。r60.04 の探り（`p1`・`p2`・`p4` が E0475 → E0481、`s1`・`s2` は E0475 のまま） | 報告の理由の部分は .15 |
| O167 | DET-L22 の拒否の文言と修正案、拒否と受理の対照 | golden `syntax/refinement-syntax-det-l22-*`（`interval` の help を足して書き直し 1 件）、S3 の受理の golden を保った | DET-L30（W0405）は .09 |
| O122 | 群 A の取り込みの後の short | — | 記録なし（中-4） |
| detail 3.1 #22（R40 の J-R40-9 #17） | `CheckError.expected` の表示器 | lib `refinterp::tests::refinement_check_expected_matches_diagnostic_display`（VM と参照インタプリタ）、`l21_json`・`test_derive.py` の期待 | Lean の `checkExpectedText` は揃えていない（情報 1） |

### 単位の完了条件の未達の判断

| 単位 | 未達 | 判断 |
|---|---|---|
| R60.01b | 合成表の表示器を揃える | 取りまとめの判断待ち（情報 1）。比較は `expected` を外しているので F-CONN の結果に影響しない |
| R60.02 | 6 か所のうち 3 か所（3197 の最初の義務、3375 の文脈を作れない義務、`layers.rs` の隠れた層の衝突）に golden が無い。resume・handle の位置も golden が無い | 受け入れてよい。3375 は golden のある 3220 と同じ `absent_local_diagnostic`、3197 と `layers.rs` は `refine_site_diagnostic` を通り、lib の `refine_rejection_positions_cover_every_reason_kind` が 41 種の理由の文を確かめる。`layers.rs` は軽-1 の注意を記録に足す |
| R60.03 | 8 理由のうち 2 理由の golden | 受け入れてよい（探索の補題が候補を作らせない守りであり、lib が 8 種を回す） |
| R60.04 | 所見 9 の補助の一本化 | 計画どおり取りまとめへ返した（情報 2） |
| R60.05 | O069 の行 9・11 を lib だけで確かめる | 受け入れてよい（上の表） |
| R60.06 | data の E0425 に置き換えを付けない | 正しい判断（付けると E0345）。実装の頭の E0222 は軽-8 |
| R60.07 | E0477・E0478・E0480 の golden | 受け入れてよい（E0476 と同じ関数・鍵、lib が符号を確かめる） |
| R60.08 | (1) の符号を E0201 のまま | units.md の条件の書き方の範囲。checks.md 第2節・第5節の「.08 の E0201→E0212」は該当 0 件と書き直す |

## 別機に残したもの

intelmacmini の `~/src/benitoite-m014/` の下に、作業木 `rva`（HEAD、`target/` を含む）・`rva-base`（基準、`target/` を含む）、bundle `rva.bundle`、台本 `rva-compare.py`、入力 `rva-probes/`・`rva-probes2/`、記録 `rva-build-*.{log,exit}`・`rva-gen.{log,exit,status}`・`rva-compare.{log,out}`。`repo` の枝 `rva-head` と二つの worktree の登録も残る。ほかのディレクトリは変えていない。回収の後に消してよい。
