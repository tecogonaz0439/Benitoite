# R60.A-fix の結果

基準は `38db8a044faaff6ff2452d088d8da25540e5c352`（R60 の統合の枝 `m014/r60-int` の先頭。群 A を全て取り込み、[RV-R60.A](../../reviews/RV-R60.A.md) とその[処置](../../reviews/RV-R60.A-handling.md)を足した版）、作業ブランチは `m014/r60.a-fix` である。処置の表で「R60.A-fix」と書いた行（中-1・中-2・中-3、軽-1 の記録・軽-2〜軽-8、情報 3 の調べ、情報 4 の三件、情報 5 の試験）を受け持った。ビルドと試験は mpgz690edgew の作業木 `~/src/benitoite-m014/r60af` で行い、手元（m4macmini）では走らせていない。変更は git bundle で送った。

R60 の規則どおり、受理と拒否は変えていない。符号・件数・主位置も変えていない（第4節）。変えたのは診断の注記・修正案・符号の説明と、型の表示（J-R60-10 の案 B により診断・実行時の値 `CheckError.expected`・生成物に共通）である。

## 1. 所見ごとの処置

### 中-1 依存する関数型の反例と述語の名前

`Bound(k)`（`k ≧ 1`）は依存列の内側から数えた番号であり、引数の位置ではない。拒否の診断を作るときだけ通る分解のやり直し（`refine_check::trace`）が、葉ごとに依存列の引数の名前（`SubtypeSite.binders` と同じ並び）を記録するようにし、`Bound(k)` を長さ n の並びの `n − k` 番目の名前で示す。判定の経路（`decompose`、`trace: None`）は名前を積まない。

- `refine_check.rs`: `DecomposeTrace.leaf_binders` と `Decomposer.binder_names` を足し、`compare_telescope` が期待側の引数の名前を積み、`decompose_fn` が依存列と同じ深さへ戻す。`failing_path` は位置と同じ葉の引数の名前を返す（非公開の補助の戻り値を変えた。名前は変えていない）。
- `context.rs`: `refine_condition` に葉の引数の名前を渡し、求める条件の述語を `types::show_refinement_pred_in`（`bounds` 付きの新しい入口）で描く。名前の引ける依存の述語は `required_flipped` などで示し、`required_hidden` に落とさない。
- `text.rs`: `RefineCondition.bounds` を足し、`counterexample_name` が `Bound(k)` を引数の名前で示す。名前を引けないときの語は `an earlier parameter of the function type`（定数 `UNNAMED_PARAMETER`）とし、番号を文に出さない。

確定した文（新しい golden `types/refinement-o069-dependent-three`）:

```text
= note: the given value's type requires `b < v` here, so the destination's type must guarantee it
= note: required by argument `f` of `apply`
= note: in parameter `c` of the function type, which is checked in the opposite direction
= note: known facts: none
= note: counterexample: v = 1, b = 1, a = -9223372036854775808
```

既存の `refinement-o069-dependent`（引数二つ）は `required_flipped_hidden` と `parameter 1 of the function type = 1` から、`` requires `a < v` `` と `a = 1` に変わった。`refinement-o069-result`・`refinement-o069-option-in-result` の反例も `parameter 1 of the function type = 0` から `x = 0`（ラムダの引数の名前）に変わった。

### 中-2 篩の述語の字面

`types/mod.rs` の述語の項の表示を、利用者が書ける形にした。

| 項 | 旧 | 新 | 根拠 |
|---|---|---|---|
| `Term::Character`、`String.charactersIn` の `minimum`・`maximum` | Rust の `{:?}` | `base::literal::quoted`（Show と同じ逃がし） | 01-01「文字リテラル」 |
| `Term::String` | Rust の `{:?}`（`$` を逃がさない） | 同上（`\$` を逃がす） | 01-01「文字列リテラル」 |
| `Term::Float64` | `Float64(0x3ff8000000000000)` | 有限は `Float.toString` と同じ最短の十進表記（`1.5`、`-0.0`、`1.0e+21`） | 01-04「型の変換」 |
| `Term::Float32` | `Float32(0x…)` | 有限は `Float32.toString` と同じ表記に接尾辞 `f32`（`-0.25f32`、`3.4e+38f32`） | 01-04、01-01「浮動小数リテラル」 |
| NaN・無限大（両幅） | 同上 | `(0.0 / 0.0)`・`(1.0 / 0.0)`・`(-1.0 / 0.0)`、`f32` の同じ式 | 往復しない値だけを書ける式にした |
| `Term::Decimal` | `150e-2` | `Decimal.toString` と同じ数字に接尾辞 `m`（`1.50m`） | 01-04、01-01「Decimal リテラル（初回リリース版）」 |

浮動小数点数と十進の小数は、Show（`toString`）の数字に幅のリテラルの接尾辞を足した。接尾辞の無い `-0.25` は `Float` のリテラルになり、`Float32` と `Decimal` の述語へ写すと型が合わないためである。`Float` は Show と同じ文字列のままである。

例（新しい golden `types/refinement-e0474-literal-display`）: `` `v < 1.5` ``、`` `v < -0.25f32` ``、`` `v < 1.50m` ``、`` `not (s = "\$a\t")` ``、`` `String.charactersIn(text: s, minimum: '\'', maximum: 'z')` ``。

J-R60-10 の案 B の読者の追随:

| 読者 | 処置 |
|---|---|
| 診断 | golden を作り直した（第3節）。既存の golden に浮動小数点数・十進の小数・逃がしの要る文字列の述語の表示は無く、作り直しは中-1・軽-2・軽-6・情報 3 の分だけだった |
| `CheckError.expected` と実行時の Show | lib の試験 `refinterp::tests::refinement_check_expected_matches_diagnostic_display` に `Float`・`Float32`・`Decimal`・`$` と `\t` を含む文字列の 4 行を足し、VM と参照インタプリタの両方で診断と同じ書式を確かめる。実行のゴールデン（`.stdout`）に篩の期待型を出すものは無い（`git grep` で確かめた） |
| derive の在庫と `tools/derive/test_derive.py` の期待 | 同梱の例（`tools/derive/examples`）の篩は整数・`String.characterCount`・`List.length` だけで、在庫の `metadata.resolved` は変わらない。`test_derive.py` を期待を変えずに走らせた（第5節）。`metadata.resolved` は意味ハッシュ・生成記録・承認の照合に入らない（R60.01 の第2.4節、R60.01c の第2.4節）ので、生成規則の版と意味ハッシュの入力は変わらない |
| 生成 Skill | `cargo run -p benitoite --example gen_skill` で作り直した。変わったのは `skill/references/diagnostics.md` だけである（標準の署名に該当の述語は無い） |
| 外部の照合（`external/check.rs`） | E1008・E1009・E1010 の期待に篩の述語を表示する型は無い（R60.01c の第2.5節）。work の golden（`testdata/external`）が期待を変えずに通った |
| 01-spec・03 の記述 | 旧の表示（`Float64(0x`・`#bytes`・`e-N}`）の例は設計書・参照の文書・Skill に無い（`git grep`）。変更なし |

届かない形（bytes・対応の値の項、`decimal_represented`・端点の `member`・`target`）は、篩の下ろし（`typeck::refine_lower`）が作らないことを、コードと入力の探りで確かめた（第2節）。表示は変えていない。

### 中-3 `@proofSteps` を書けない位置の E0475

`text::proof_cut_off` に `attribute_allowed: bool` を足した（非公開の補助の引数）。呼び出し側（`context.rs` の `finish_refine_obligations` の `Decision::Unknown` の腕）は、義務の持ち主（`refine_owner`）の束縛の種類が `BindingKind::Fn`（トップレベルの関数）のときだけ真を渡す。偽のとき、steps の超過の E0475 は `raise_limit` を付けず、注記 `no_attribute` を足す。係数の表現外（E0481）は元から `raise_limit` を持たないので変わらない。

| 欄 | 文 |
|---|---|
| 注記 `no_attribute`（新） | `` `@proofSteps` can be written only on top-level functions, so this declaration cannot raise its own limit `` |
| 説明（`explain`・生成 Skill） | `… State an intermediate fact in an annotation, split the condition with `if` or `match`, or, in a top-level function, raise the limit with `@proofSteps(n)`.` |

新しい golden `types/refinement-e0475-steps-exhausted-method`（トレイトの実装のメソッドに、`refinement-e0475-steps-exhausted` の `inherited` と同じ引数と本体を置いた形）で、注記と二つの修正案（annotate・split）を確かめる。トップレベルの関数の中のラムダは持ち主が囲む関数なので、従来どおり `raise_limit` が付く。

### 軽-1 隠れた層の衝突の符号（記録）

符号の選び方は変えていない。[R60.02 の記録](../r60.02/results.md)の末尾に「取りまとめの追記」を足した（表示の規則を変えると E0474 と E0401 の選び方が変わる箇所であり、入力から届かないことを .21 の対応表で確かめる項目として K10 へ渡す）。この単位の表示の変更（中-1・中-2・軽-7）が `layers.rs` の比較に及ぶのは、比べる二つの型の表示が文字・浮動小数点数・十進の小数・否定した等号の述語を含む場合である。どちらの型も同じ関数で描くので、一致・不一致が変わるのは、旧の表示で区別できた二つの述語が新の表示で同じ文字列になる場合と、その逆の場合である。新の表示で区別を失う組は見つからなかった。最短表記は読み戻すと同じ値になり（篩の浮動小数リテラルは有限の値だけで、NaN は作られない）、十進の小数は桁数を保ち、文字と文字列の逃がしは一文字ずつ別の字面になる。`<>` で描く `Not(Eq)` は整数の比較だけに作られ、ほかの sort の `<>` は `Compare` の `Ne` になる（`refine_lower` の `lower_comparison`）ので、同じ sort の二つの述語が同じ `a <> b` になることはない。この箇所への入力はなお見つかっていない（R60.02 の 25 本の探り）。

### 軽-2 `unsupported` の注記の例

例の句を外した。`` building concrete values for some terms of the condition is not supported, so a counterexample cannot be confirmed ``。`refinement-e0474-record-unproved` を作り直した。

### 軽-3 型板の鍵の列挙

lib の試験 `typeck::tests::refine_check::refine_note_keys_are_in_the_tables` を足した。`typeck/text.rs` の字面から `refine_extra(` と `because(` の呼び出しの鍵を全て列挙し、E0474・E0401 の表にあることを確かめる。字面でない鍵の呼び出しがあれば失敗する。そのために `path_notes` の型引数の腕を、鍵を変数に置かず二つの呼び出しに分けた。`refine_extra`・`reason_position` のコメントに、この試験が守ることを書いた。

### 軽-4 存在しない節を引くコメント

`context.rs` の `refine_site` の「02-10「E0474 の注記」」を「02-10「診断コード」」に直した。

### 軽-5 コメントの作業の ID

`typeck/tests/refine_check.rs` の `O069 の位置の表` の 3 か所（235・481・494 行）を、02-05「篩の義務の構造の分解」と `function_positions_follow_f3` の表の名で言い換えた。`types/mod.rs` の `refinement_is_displayable` の `RV-R10b.D の所見 7` を 02-10「型の表示」に改めた。群 A の前からある同じ形のコメント（`types/mod.rs` の `RV-R10b.D` の 3 か所、`refine_check.rs` の試験の `O069` の 5 か所・`O068` の 1 か所）は .19・.20 の検索に残した（第7節）。

### 軽-6 E0520 の修正案

`kind` を、別の名前の範囲パラメータを足して使う例にした。`` use a range parameter of kind `{expectedScopeKind}` at this position, such as a new one declared as `[range S: {expectedScopeKind}]` with a name different from `{param}` ``。`types/range-parameter-kind` を作り直した。

### 軽-7 `<>` の表示

`show_pred` が `Pred::Not(Pred::Eq(a, b))` を `a <> b` で描く。篩の下ろしは整数などの `<>` を否定した等号にする（`refine_lower` の `Comparison::Ne`）ので、利用者が書いた形に戻る。利用者が `not (v = 3)` と書いた場合も同じ意味なので `v <> 3` と出る。文字列の `not (s = "…")` は下ろしの形が違い（`Pred::Compare`）、書いたとおりに出る。`refinterp` の試験の 2 行の期待を `v <> 3`・`String.byteLength(s) <> 1` に改めた。

### 軽-8 実装の頭の `[R: path]`

`syntax/parser/types.rs` に `parse_impl_type_params`（非公開の補助）を足し、実装の頭（`traits.rs` の `parse_impl_decl`）がそれで型パラメータを読む。実装の頭の `[R: path]` は、符号と主位置を変えずに E0222 のまま、`range` を足す置き換えを付けず、注記 `range_impl_head` を付ける（R60.06 が data・record の E0425 に付けた `range_kind` と同じ趣旨）。`` `{kind}` is a range parameter kind, but an implementation head cannot take range parameters; only functions, type aliases, methods, and effect operations take them ``。新しい golden `syntax/range-parameter-impl-head-missing-keyword`。

### 情報 3 O069 の行 11 の E0501

調べた結果、診断の文だけで直せたので直した（調べと実装で約 20 分）。

- 原因: 渡した関数値の効果が引数の関数型の効果の行に収まらない形は、効果の制約の理由が `ReasonKind::CallArg { index }` で、補助位置（`related`）が引数の関数型の注釈である。`context::effect_diagnostic` は理由の種類を見ずに `add_uses`（囲む関数の署名へ足す案内）を付けていた。`refinement-o069-fail-shrink` の `run` は既に `uses Failure.Fail[Integer]` を持つので、この案内は当てても直らない。
- 処置: `effect_diagnostic` が、E0501 で理由が `CallArg` のときだけ、注記 `function_argument` と修正案 `parameter_uses` を付け、`add_uses` を付けない。主文・ラベル・補助位置・符号・件数は変えていない。

| 欄 | 文 |
|---|---|
| 注記 `function_argument`（新） | `` the function given as argument {index} performs `{effect}`, but the `uses` of the parameter's function type does not include it `` |
| 修正案 `parameter_uses`（新） | `` add `uses {effect}` to the parameter's function type, or pass a function that does not perform `{effect}` `` |

work の golden で、E0501 を持つほかの 9 件（`effects/*`・`acceptance/effect_violation`・`syntax/todo250-die-no-uses`）は変わらなかった。golden の中で理由が `CallArg` の E0501 はこの一件だけである。主文の「this function」は引数の関数値を指すと読めるので変えていない（主文を分けるには符号の型板を分ける必要があり、この単位の範囲を超える）。

### 情報 4 R60.07 の単位の外の三件

| 符号 | 変更 |
|---|---|
| E0247 の `other` | 属性の一覧に `@extensible`・`@opaque`・`@proofSteps(n)` を足した |
| E0802 の説明 | 末尾に `` `@proofSteps` is written on top-level functions. `` を足した |
| E0220 の説明 | 末尾に `` `@proofSteps(n)` is the exception: it takes one positive integer literal. `` を足した |

どれも golden の期待には現れない（E0247 の `other` を出す golden は無い）。生成 Skill の `diagnostics.md` に入る。

### 情報 5 深い再帰の試験

作業末に `stages_fit_the_measured_stack_` で始まる試験を ignored を含めて走らせた（第5節）。

## 2. 届かない形の確かめ

篩の下ろし（`typeck::refine_lower`）と義務を作る型検査の側で、表示が内部の形のまま残る項と述語を作る箇所を `git grep` で調べた。型検査の側で新しく作るのは `Pred::Member`（`refine_lower` の `Scope.pathMatches`・`Scope.hostMatches` と、`calls.rs` の同じ二つの呼び出しの事実）だけで、`Pred::DecimalRepresented` は既存の述語を写す二か所（`generate.rs`・`refine_ctx.rs`）だけである。`refine_lower` は端点の所属を作らず（`refinement member has no endpoint range` の内部の誤り）、関数の呼び出しとリストの字面を篩の中で断る（E0469）。

入力の探りは [probes/](probes/) の 12 本で、出力は [probes/outputs.txt](probes/outputs.txt) である（HEAD の処理系の `check`）。

| 形 | 入力 | 結果 |
|---|---|---|
| bytes の値の項 | `u1-bytes`（`b = Bytes.fromList([])`） | E0469（篩に関数の呼び出しを書けない）。`u2-bytes-length` は measure の `Bytes.length(b) = 0` で示す |
| 対応の値の項 | `u3-map`（`m = Map.empty()`） | E0469。`u4-map-size` は `Map.size(m) = 0` |
| リスト・集合の値の項 | `u10-list-set` | E0469 |
| `decimal_represented` | `u5-decimal-arith`（Decimal の和と積を結果の篩へ渡す） | 求める条件は `` `1.5m < v` ``・`` `v < 100.0m` ``、既知の事実は `` `0.0m < x` `` で、`decimal_represented` は出ない |
| 端点の `member` | `u8-endpoint` | `Scope` に端点の判定の関数が無い（E0303） |
| パスとホストの `member` | `u6-path-member`・`u7-host-member` | `Scope.pathMatches(pattern: "/data/**", path: v)`・`Scope.hostMatches(…)` で示す |
| `target` | `u9-path-scope` | 篩の中で対象の値を書く関数が無い（E0303）。`Term::TargetValue` は `types/refine.rs` の項の組み直しと実行時の検査だけが作る |
| 浮動小数点数の特殊な値 | `u11-float-special` | 篩の浮動小数リテラルは有限の値だけを受け付ける（`refine_lower` の `is_finite`）。演算は E0469。`-0.0`・`3.4e+38f32`・`1.0e+21` を確かめた |
| 制御文字の逃がし | `u12-char-escape` | `` `v <> '\n'` ``・`` `v <> "\u{1b}[0m"` `` |

## 3. 書き直した・足したゴールデンと生成物

既存の `.diag.json` を 6 件書き直し、4 件を足した（足した入力は `.bnt`・`.mode`・`.exit` を伴う）。書き直した 6 件は、全ての行で符号・重さ・主位置が基準と同じで、行数も同じである（変わったのは注記・修正案）。実行のゴールデンは変えていない。`BENITOITE_BLESS=1` の作り直しで消えた環境依存の 6 件（`concurrency/c12-deadlock.stdout`・`c12-group-released.stdout`、`modules/f18_directory`・`f18_hello`・`f18_implicit_shebang` の `.stderr`、`patterns/todo195-decision-tree-budget.diag.json`）は採らずに戻した。

| ファイル | 旧の大きさ | 旧 SHA-256 | 新の大きさ | 新 SHA-256 |
|---|---|---|---|---|
| `testdata/types/range-parameter-kind.diag.json` | 2001 | `8c4eea97a375bb81ccd558022154121a17b08aec35f698caf18147c5734323f5` | 2145 | `8cd2def2e0d2d95c898e3fd9cb212dad187b39db018d416d1dd3e13d950b9e2c` |
| `testdata/types/refinement-e0474-record-unproved.diag.json` | 886 | `f3da64f488af1ae89cd1d747884be40cd93f094f9d671aa40339ea40d6973d42` | 871 | `c4e217ab683d71c9b7371458cdb49dcdc452d8dd59ad531848b19c16e0a380b3` |
| `testdata/types/refinement-o069-dependent.diag.json` | 823 | `0859973c7d03673d62c0d7737c185beef4d38cd54b9c7da0600510dc707f7edf` | 756 | `f02dffb9afb41cf316ffb4e2cc5a5a64c67d6e6566f772af5fb624db4a94c2ef` |
| `testdata/types/refinement-o069-fail-shrink.diag.json` | 678 | `96e720407bb7eaedca63f16eff4ac72f979b2fa1cd7c67e6412e1560e3e7b8d1` | 829 | `7967994b1eeefddf1fa7a98ffb165902353532ba20469dce0b15f9b91b8c8fef` |
| `testdata/types/refinement-o069-option-in-result.diag.json` | 823 | `82c55224a0e49bbd1cdf75234821220f645bdb7aeaf4402926d6a4c5b081dcf2` | 792 | `bf0666c976654dd6ee6a0bf7e5a00c4faa2002713d6855d607e9aa7fddcf1842` |
| `testdata/types/refinement-o069-result.diag.json` | 720 | `cd18833d4b8e3803a6d67d00eafd4ac46a9c4f38123b90dc32fb100d55226b9b` | 689 | `d31502bd59e7b0a2ca402d064ac1c6b0cbc98124fa2166f6b320fe23172bcc79` |
| `testdata/syntax/range-parameter-impl-head-missing-keyword.diag.json`（新） | - | - | 479 | `a624fbb40c873fcb3f0704af7f1b804f9180b0848c42ce9b3cc1a809d2182aad` |
| `testdata/types/refinement-e0474-literal-display.diag.json`（新） | - | - | 4540 | `7edfd14db51c88185c0a142e57ade3d79b6ef611e37a7d5b4980dd4e7a443928` |
| `testdata/types/refinement-e0475-steps-exhausted-method.diag.json`（新） | - | - | 827 | `16f37b6e3acc11fbbcfa953c2a9df61b7e2603392156fd1f667b7861d9c323e4` |
| `testdata/types/refinement-o069-dependent-three.diag.json`（新） | - | - | 790 | `50640024b4379b0341203c3db88515cdfe2b24811dfab80f73482ca957cdbaa8` |
| `testdata/syntax/range-parameter-impl-head-missing-keyword.bnt`（新） | - | - | 393 | `f0eb1e75337e9ef328f5206b6e24f4adb4cead5fa30d4740b44f3ae9e5ec8f46` |
| `testdata/types/refinement-e0474-literal-display.bnt`（新） | - | - | 857 | `05aca38dff0fae1a3efbac926586e4e6fa969d70059085ba1750c6592be53743` |
| `testdata/types/refinement-e0475-steps-exhausted-method.bnt`（新） | - | - | 775 | `add4c3d36c50fc24985b157e81bac15c1e30a261634a0d115df8d12ff85a2e0f` |
| `testdata/types/refinement-o069-dependent-three.bnt`（新） | - | - | 486 | `5dcd36310bf97f14df70f63a47cb7c90fa71614c262cafb283e6bf5bea21f9bb` |
| `skill/references/diagnostics.md`（生成 Skill） | 130945 | `e4b2188b8ab14ea8bb81c2b65589b7263bdf8fa5a62a7ca54c478934a00635ff` | 131756 | `753dc87455bb4c05fe06ba699cc4227b28606344808c9df0d3d63be0b72ae92b` |

パスは `crates/benitoite/` からの相対である。

## 4. 受理の変化が 0 件であることの確かめ方

- 書き直した 6 件の golden は、各行の符号・重さ・主位置と行数が基準と同じである（基準の `git show` と新しいファイルを JSON で比べた）。足した 4 件は新しい入力である。
- work の `golden`（全件）と、関係する統合試験（`refinement_domains`・`scoped_calls`・`scope_annotations`・`named_arguments`・`cli_process`・`desugar_export`・`checked_args`・`runtime_builtins`・`random_programs`・`spec_examples`・`skill_docs`）が、上の 6 件のほかは期待を変えずに通った。lib 全件は `refinterp` の 1 件の期待（軽-7 の 2 行と、足した 4 行）のほかは期待を変えずに通った。
- 基準と HEAD の処理系の比較: mpgz690edgew に基準の作業木 `~/src/benitoite-m014/r60af-base`（`38db8a044`）を作って debug の処理系をビルドし、HEAD の作業木の `crates/benitoite/testdata`・`crates/benitoite/tests`・`tools/derive/examples`・`r60/`（各単位の探りと、この単位の `probes/`）の全ての `.bnt` を両方の `check --diagnostics=json` に通して、終了状態と（符号・重さ・主位置の始めと終わり）の列を比べた。入力 1,255 本で差は 0 本だった（台本は [compare.py](compare.py)、出力の最終行は `inputs 1255 diff 0`）。
- 判定の経路は変えていない。`decompose`（`trace: None`）は名前を積まず、`trace` が積む名前は診断だけが読む。`proof_cut_off`・`effect_diagnostic` の変更は、組み立てる診断の注記と修正案の選び方だけである。構文解析の変更（`parse_impl_type_params`）は、同じ字句を読み、同じ E0222 を同じ主位置に一件出し、同じ AST を残す（置き換えの修正案と注記が違うだけ）。

## 5. 検査

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---|---|
| work（fmt・clippy・lib 全件・関係する統合試験・source_rules・skill_generated・spec_tally） | `bash scripts/check.sh --level work --base 38db8a044faaff6ff2452d088d8da25540e5c352 --test golden --test refinement_domains --test spec_examples --test skill_docs --test scoped_calls --test scope_annotations --test named_arguments --test cli_process --test desugar_export --test checked_args --test runtime_builtins --test random_programs` | 0（`selected checks passed`） | 540 秒 |
| 深い再帰の段の試験（16 MiB のスタックのスレッド、ignored を含む） | `cargo test -p benitoite --lib stages_fit_the_measured_stack_ -- --include-ignored` | 0（10 件が通った。ignored の deep_records・deep_blocks・nested_patterns・nested_lists を含む） | 288 秒 |
| derive の自己検査 | `cargo build -p benitoite --example derive_inventory`、`cargo build -p benitoite --bin benitoite`、`python3 -B tools/derive/test_derive.py` | 0（67 件が通った。期待は変えていない） | 793 秒（ビルドを含む） |

先に同じ指定で `--dry-run` を走らせ、fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally が選ばれることを確かめた。計画の指定に `--test checked_args --test runtime_builtins --test random_programs` を足した（`CheckError.expected` を読む実行の試験と、VM と参照インタプリタの比較）。

lib 全件は 2,158 件が通り、34 件が ignored（既定の除外）である。

外側の時間: 作業の開始 04:01、記録とコミットまで約 1 時間（work の 9 分・深い再帰の試験の 5 分・derive の自己検査の 13 分・基準のビルドと比較を含む）。情報 3 の調べと実装は約 20 分。

途中で走らせたもの: lib 全件（`refinterp` の 1 件の期待の失敗で、軽-7 の期待を直した）、golden（作り直しの前に 10 件の差を読んだ）、`BENITOITE_BLESS=1` の golden、`gen_skill`、`cargo fmt`・clippy。

## 6. 推す案で進めた点

1. 中-1 の名前は、判定の経路の `SubtypeSite` に欄を足さず、診断だけが呼ぶ `trace` の記録（`DecomposeTrace.leaf_binders`）に置いた。判定の経路の型と Lean との対応の規約（signatures.md 第5節）に触れないためである。
2. 中-2 の `Float32` と `Decimal` は、Show の数字に接尾辞を足した。Show のままでは写して書くと `Float` のリテラルになり、述語が型の誤りになるためである。
3. 中-3 の書けるかの判定は、束縛の種類が `BindingKind::Fn` か否かとした。`@proofSteps` を受け付ける構文の位置（`items.rs` の `"proofSteps" => function`、トップレベルの関数だけ）と同じ集合である。
4. 軽-7 は、利用者が `not (v = 3)` と書いた整数の述語も `v <> 3` と出す。下ろした後の形からは区別できず、意味は同じである。
5. 情報 3 は、主文を変えずに注記と修正案だけを分けた。

## 7. 計画からのずれと申し送り

- **.19・.20 へ**: 群 A の前からある作業の ID のコメント（`types/mod.rs` の `RV-R10b.D` の 3 か所、`typeck/tests/refine_check.rs` の `O069` の 5 か所と `O068` の 1 か所）は残した。検索の形 `O[0-9]{3}` で拾える。
- **.22 へ**: 02-10 に、(1) 依存する関数型の中の葉の述語と反例を引数の名前で示すこと、(2) 述語のリテラルの表示の規則（第1節の中-2 の表）、(3) `Not(Eq)` を `<>` で示すこと、(4) `@proofSteps` を書けない宣言の E0475 の注記と、`@proofSteps` を書けるのがトップレベルの関数だけであること（今の設計書は 02-05「判定の上限と steps の計上」が「関数の `@proofSteps(n)`」と書くだけで、書ける位置を明記していない）、(5) 引数の関数型の効果の行の E0501 の注記と修正案、(6) 実装の頭の E0222 の注記を書く。
- **.23・K10 へ**: 書き直した 6 件と足した 4 件の `.diag.json`（第3節の表）は、F-CONN の全件の書き出しの入力と承認済みの期待に関わる。足した 4 件は Rust の拒否の行（E0474 ×2 系・E0475・E0222）として期待に加える必要がある。
- **V10 へ**: J-R60-10 の案 B の実行時の観測の変化（`CheckError.expected` の文字列）に、浮動小数点数・十進の小数・文字・文字列のリテラルの表記と `<>` の表示を加える（R60.01b の互換登録の候補の一覧に足す）。
- **K10 へ**: 軽-1（R60.02 の記録の追記）。
- **生成 Skill の訳**: `docs/ja/skill/` は英語の版を正とし、リリースのときに訳し直す（AGENTS.md）。この単位では変えていない。
