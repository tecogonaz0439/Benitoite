# R10b.31 match の腕の事実と腕の束縛の文脈

## 1. 基準と変えたファイル

- 基準（`B_WORK`）: `365fff4947841e5f1175dd22a1f121d3f2b20114`（R10b.30 の取り込みの後）。
- 変えたファイル（`crates/benitoite/src/` の下）:
  - `typeck/refine_ctx.rs`（腕の事実 `arm_facts`・`PendingArmFact`・経路の試験・欄の関係）
  - `typeck/generate.rs`（対象のスロット・腕の事実の生成・`match_expr`）
  - `typeck/context.rs`（**単位の「触るファイル」の外**。`pending_arm_facts` と `finish_refine_obligations` の解決）
  - `typeck/patterns.rs` は読むだけで変えていない。リストの残りの束縛は実際には
    `typeck/pattern_ext.rs` が作るため、**外**の `typeck/pattern_ext.rs` を変えた。
  - `typeck/pattern_ext.rs`（**外**。リストのパターンの `..rest` を値の文脈へ積む）
  - `typeck/effects/handle.rs`（節の引数を値の文脈へ積み、節を出るときに戻す）
  - `typeck/tests/refine_check.rs`（完了条件の五試験）
- 新 `r10b/r10b.31/results.md`・`r10b/r10b.31/probes/`（探りと性能の入力）。
- 公開の signature・構成子・関数の引数と戻り値は変えていない。`signatures.md` 第10節の
  `arm_facts(ctx, scrutinee, pattern, excluded)` を置き、非公開の補助に
  `arm_facts_with_tests`・`arm_path_facts`・`excluded_tests`・`observation_type`・
  `PendingArmFact`・`PathTest` などを足した。

## 2. 実装の概要

### 2.1 対象のスロット

`generate::match_expr` は、腕を型付ける前に値の文脈へ
`ValueCtxEntry::Arg { call: <match のノード>, index: 0, ty: <対象の型> }` を積む。
事実の項は `TermVar::ArgSlot { call: <match のノード>, index: 0 }` で対象を指し、
**外側の局所の束縛とは同一視しない**（Lean の `.matchE` が対象を新しい値へ束縛する
ことに当たる）。腕のパターンの束縛と事実は、対象のスロットの子の節として積み、
腕を出るときに `ctx.value_context` を対象のスロットへ戻し、match を出るときに元へ
戻す。ガードと本体はこの文脈の下で読む（L70 の申し送り #5）。

対象の型が生成の時点で確定していない（型変数が残る）ときは、仮の `Fact(True)` を
置き、`finish_refine_obligations` が解いた後の型から `HasArmsQ` の事実を作って
置き換える（`PendingArmFact`）。型引数を持たない data・record・基の型は生成の時点で
欄の型が確定するので、その場で事実にする。

### 2.2 腕の事実

`refine_ctx::arm_facts` は Lean の `HasArmsQ` の三つを作る。

- `pathFacts`（`matchedTests`）: 構成子の判定・リテラル・範囲・リストの空/非空・
  選択肢の選言。後の腕には、前のガードの無い腕の `excludedTests` を
  `pathFacts` として足す（`not (constructorIs ...)` など）。
- `fieldFacts`（`FieldLink.predicate`）: 単一の選択肢で根が構成子（レコードを含む）
  のパターンだけを対象にし、束縛した変数と対象の欄の項を sort ごとの関係で結ぶ
  （整数の等号、Character の比較の等号と `characterCode` の測度、Float の NaN と
  ±0 の分類を含む連言、String の二つの長さ、List・Bytes・Map・Set の測度、
  data の構成子の判定の同値）。複数の選択肢には欄の関係を作らない
  （Lean の `inferFieldLinks` も `alts = [alt]` のときだけ作る）。
- ガードの `q.open true`: 既存の `.29` の `push_branch_fact`（`PendingFact`・
  `branch_atoms`）をそのまま使う。腕の事実も同じ `ValueCtxEntry::Fact` の節に置き、
  条件の事実とは材料（パターンと型）だけを分ける。

### 2.3 ハンドラの節の引数とリストの残り

`HasClausesQ.cons` の `sg.context Γ t ε` に当たる。節の引数を値の文脈の
`Binding` として節の本体の間だけ積み、節を出るときに元の文脈へ戻す。`join_sources`
の文脈は節の引数を積む前のものにする。リストのパターンの `..rest` も
`Binding { binding: rest, ty: List[element] }` として積む。入れ子のリストの
再帰の枠を大きくしないよう、積む処理は `#[inline(never)]` の補助へ出した。

### 2.4 `C_Match` の `Ty.Declared`

対象のスロットの型が解いた後に未確定の型か誤りの型を含むときは、腕の事実を作らない
（Lean の `C_Match` の `Ty.Declared` の前提に当たる。P1 の「受理を広げない側」）。
型を宣言から解決する処理系では受理は変わらない。試験は、宣言した照合する値の型
（`MyOption[Integer]`）がスロットに載ること、型変数と誤りの型から事実を作らないこと、
処理系の不具合にしないことを確かめる。

### 2.5 確保を増やさないための省略

対象の型に**頂上の篩が無い** match（篩を書かないデータ・数値・リストの照合）は、
対象のスロットを読む義務が無いので、スロットも腕の事実も作らない。欄の関係を
作らない match では、前の腕の除外の試験を腕ごとに積まない（Lean の
`excludedTests` はこの形では受理に使われない）。`observation_type` は、欄の関係を
作らない match で型引数を落とした浅い型をスロットへ置く（深い型の写しで処理系の
スタックを使わない）。対象のスロットを読む義務が無いことの根拠は、`fieldFacts` の
右辺（対象の欄の項）が義務の型に現れるのは、対象の型の頂上の篩が欄を読む場合だけ
であることである。

## 3. 完了条件の確かめ

各完全名について、リポジトリの根で
`cargo test -p benitoite --lib -- --exact <名前>` を実行した。次の表は、その出力の
`test result:` の行を写したものである。

| 完了条件 | 出力の行 |
|---|---|
| `typeck::tests::refine_check::match_arm_facts_follow_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1948 filtered out; finished in 0.61s` |
| `typeck::tests::refine_check::field_relations_follow_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1948 filtered out; finished in 0.61s` |
| `typeck::tests::refine_check::handler_clause_parameters_enter_context` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1948 filtered out; finished in 0.14s` |
| `typeck::tests::refine_check::list_rest_pattern_enters_context` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1948 filtered out; finished in 0.14s` |
| `typeck::tests::refine_check::match_declared_type_agrees_with_c_match` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1948 filtered out; finished in 0.20s` |

### 3.1 `match_arm_facts_follow_lean` の行

| 行 | 入力 | Lean の規則 | 期待 |
|---|---|---|---|
| 欄 | `p: Pair{v \| 0 < Pair.a(v)}`、`Pair(a: xpair, b: _)`、`needPositive(xpair)` | `HasArmsQ.plain` の `fieldFacts`・`FieldLink.predicate` | 受理。事実に `Eq(xpair, Pair.a(scrutinee))` と `constructorIs(scrutinee, Pair)` |
| 欄（拒否） | `p: Pair` の同じ本体 | 同上 | E0474（対象の型の篩が無い） |
| 構成子・前の腕の除外 | `Color.Red` の腕、`Color.Blue` の腕 | `HasArmsQ.plain` の `pathFacts (matchedTests)` と `excludedTests` | 第 1 腕に `constructorIs(scrutinee, Red)`、第 2 腕に `not (constructorIs(scrutinee, Red))`。第 1 腕に自分の除外は無い |
| 除外の受理 | `c: Color{v \| Color.isRed(v)}`、`case Color.Red`、`case _ -> needPositive(-1)` | `HasArmsQ.plain` の `excludedTests` と `E_Match` の対象の型の事実、`Entails.false_elim` | 受理（矛盾から `0 < -1`） |
| ガードの腕の除外なし | 同じ本体で第 1 腕に `if b` | `HasArmsQ.guarded` の `rest` は `Φ` のまま | E0474 |
| ガード | `Color.Red if b` の腕、`Color.Blue` の腕 | `HasArmsQ.guarded` | 第 2 腕に第 1 腕の除外を足さない |
| ガードの事実 | `match 0 with case _ if b`、`b: Boolean{v \| 0 < x}` | `HasArmsQ.guarded` の `q.open true` | 腕の事実に `0 < x` |
| 呼び出しの結果を直接照合する対象 | `match flag(x)`、`flag` の結果は `Boolean{v \| 0 < x}` | `S/CheckInfer.lean` の `.matchE` の対象の束縛 | 事実は `ArgSlot { call: match, index: 0 }`。外側の `x` を対象にしない |
| 外側の局所との同一性 | `match x with case true … case _ -> needFalse(x)` | 同上（腕の番号 0 は対象） | E0474 |

### 3.2 `field_relations_follow_lean` の行

| 行 | 欄の sort | Lean の規則 | 期待 |
|---|---|---|---|
| 整数 | Integer | `fieldRelation .integer .. none` | `Eq(v, field)` |
| 拒否 | Integer（対象の型に篩が無い） | 同上（事実を作らない） | E0474 |
| Character | Character | `fieldRelation .character .. none`（R7） | 比較の等号と `characterCode` の測度の等号 |
| Float | Float64 | `floatFieldRelation .binary64` | NaN 同士の選言と六つの分類の同値。裸の等号は無い |
| String | String | `fieldRelation .string .. none` | 等号と `stringBytes`・`stringCharacters` の二つの長さ |
| List | List | `fieldRelation .list .. none` | `listLength` の等号 |
| Map | Map | `fieldRelation .map .. none` | `mapSize` の等号 |
| data | Data | `constructorFieldRelation` | 宣言順の構成子ごとに判定の同値（`Red`・`Blue`） |
| 複数の選択肢 | Data | `inferFieldLinks` は `alts = [alt]` だけ | 欄の関係を作らず、構成子の選言だけ |

Float の行は、比較の等号だけを前提に足す実装では通らない（裸の `Eq(v, field)` と
`Compare Float64 Eq(v, field)` を葉に持たないことを確かめる）。この形の受理は
Lean でも閉じないため、受理の行ではなく事実の形の行として確かめた。

### 3.3 ハンドラ・リストの残り・宣言の型の行

- `handler_clause_parameters_enter_context`
  - `effect Logger` の `emit(nl)`・`note(nk)` の節で、二つの引数が値の文脈の
    `Binding` に入り、型の篩を保つ。一つの節の引数が他の節へ漏れない。
  - 拒否: `emit(nl: Integer{v | 0 < v})` の `nl` から `v < 0` は導けず E0474。
- `list_rest_pattern_enters_context`
  - `case [xfirst, ..rest]` の `rest` が `List[Integer{v | 0 < v}]` の `Binding`
    として義務の文脈に入る。
  - 拒否: `rest` は空でもよいので `0 < List.length(rest)` は導けず E0474。
- `match_declared_type_agrees_with_c_match`
  - `MyOption[Integer]{v | MyOption.isSome(v)}` の対象のスロットの芯が、宣言した
    `MyOption[Integer]`。経路の事実の構成子は宣言の `Some`。
  - 型変数を照合する match はスロットも事実も作らない。
  - 構成子の呼び出しの誤り（誤りの型）では事実を作らず、`Internal` を出さない。

## 4. test-audit の作成時の関門

### `match_arm_facts_follow_lean`

1. 守る契約: Lean の `HasArmsQ.plain`・`HasArmsQ.guarded` の `pathFacts`・
   `fieldFacts`・`excludedTests` と、`S/CheckInfer.lean` の `.matchE` が対象を
   新しい値へ束縛すること（外側の局所と同一視しないこと）。
2. 現実的な退行: 欄の関係を足さない、構成子の名前を取り違える、ガードの事実を
   本体へ渡さない、ガードのある腕の否定を後の腕へ足す、前の腕の除外を足さない、
   対象を外側の局所と同一視する、のいずれかで落ちる。
3. 既存のテストが捕まえない理由: `.28` の試験はパターンの型付けを見るが腕の事実を
   見ない。`.29` の試験は `if`・`and`・`or`・guard の事実を見るが、match の腕の
   構成子・欄・除外を見ない。
4. 本番のコードが必要としない差し込み口: 要らない。`check_files` と
   `TypeckOutput` の公開の出力だけを読む。

### `field_relations_follow_lean`

1. 守る契約: `L/FieldRelationSyntax.lean` の `fieldRelation` の sort ごとの形と、
   `FieldLink.Valid` が欄の関係を作る条件（単一の選択肢・根が構成子）。
2. 現実的な退行: 全ての欄を等号にする、Character の `characterCode` を落とす、
   Float を比較の等号だけにする、String の二つの長さを落とす、List/Map の測度を
   取り違える、data の構成子の宣言順を変える、複数の選択肢に欄の関係を作る、
   のいずれかで落ちる。
3. 既存のテストが捕まえない理由: `.28` の取得関数の試験は `Bound` の関係を見るが、
   match の腕の `fieldFacts` の sort ごとの形を見ない。
4. 差し込み口: 要らない。

### `handler_clause_parameters_enter_context`

1. 守る契約: `HasClausesQ.cons` が節の引数を `sg.context Γ t ε` で文脈へ入れること。
2. 現実的な退行: 節の引数を値の文脈へ積まない、別の節の引数を混ぜる、節の外へ
   残す、のいずれかで落ちる。
3. 既存のテストが捕まえない理由: 既存のハンドラの試験は節の引数の式の型・
   ワイルドカード・剛な型を見るが、義務の値の文脈を見ない。
4. 差し込み口: 要らない。

### `list_rest_pattern_enters_context`

1. 守る契約: `PatTy.P_List` が `..rest` を残りの型で束縛の列へ加えること。
2. 現実的な退行: 残りの束縛を値の文脈へ積まない、要素型を落とす、残りを非空と
   みなす、のいずれかで落ちる。
3. 既存のテストが捕まえない理由: 既存のリストの試験は式の型と lowering を見るが、
   義務の文脈の `Binding` を見ない。
4. 差し込み口: 要らない。

### `match_declared_type_agrees_with_c_match`

1. 守る契約: `C_Match` の `Ty.Declared`（宣言した照合する値の型）と、未確定・誤りの
   型から事実を作らないこと。
2. 現実的な退行: スロットに別の型（浅い型・別の宣言）を置く、型変数や誤りの型から
   事実を作る、処理系の不具合にする、のいずれかで落ちる。
3. 既存のテストが捕まえない理由: `.28` の tester の試験は対象の型を値として
   照合するが、スロットの型と宣言の一致を見ない。
4. 差し込み口: 要らない。

## 5. 共通の指示の 9 の grep

`git diff 365fff4947841e5f1175dd22a1f121d3f2b20114 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'`:

```text
+    *calls.iter().next().expect("one match slot")
```

この行は `typeck/tests/refine_check.rs` の試験のモジュールの中にあり、試験の失敗を
panic で表すためのものである（AGENTS.md「`#[allow]` を書いてよい箇所」）。本番の
コードには `.unwrap()`・`.expect()`・`as` の数値の変換・`equal(` の追加は無い。

## 6. 局所の検査

| 検査 | 実行したコマンド | 結果 |
|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.07s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 4.41s` |
| fmt | `cargo fmt --all -- --check` | 差なし（`FMT_OK`） |
| 完了条件の五試験 | 第3節の五つの `cargo test ... -- --exact` | すべて `1 passed` |
| 型検査の試験 | `cargo test -p benitoite --lib typeck::tests::refine_check::` | `test result: ok. 133 passed; 0 failed` |
| パターンの試験 | `cargo test -p benitoite --lib typeck::pattern_ext::` | `test result: ok. 17 passed; 0 failed` |
| 篩の試験 | `cargo test -p benitoite --lib typeck::tests::refinement::` | `test result: ok. 108 passed; 0 failed` |
| 効果の試験 | `cargo test -p benitoite --lib typeck::effects::` | `test result: ok. 35 passed; 0 failed` |
| ハンドラの統合試験 | `cargo test -p benitoite --test vm_handlers` | `test result: ok. 5 passed; 0 failed` |
| 確保の試験 | `cargo test -p benitoite --test call_allocations` | `test result: ok. 3 passed; 0 failed` |
| lib 全件 | `cargo test -p benitoite --lib` | `test result: ok. 1917 passed; 0 failed; 32 ignored` |
| 反例の台本 | `bash r10b/sweep/run.sh <repo>/target/debug/benitoite` | `column=now`・`misses=0` |
| 前の単位の探り | `.25`〜`.30` の `probes/*.bnt` 253 本を基準の版とこの版で `check` | 終了状態の外れ 0 |

## 7. 探り

入力は `r10b/r10b.31/probes/` にある。

| 入力 | 形 | 基準の版 | この版 |
|---|---|---|---|
| `accept_record_field.bnt` | `Span{v \| 0 < Span.low(v)}` の record の欄 `low` を束縛し `needPositive` へ渡す | 拒否（E0474、終了 2） | **受理（終了 0）** |
| `accept_excluded_constructor.bnt` | `Color{v \| Color.isRed(v)}` の `case Color.Red` の後の `case _` で `needPositive(-1)` | 拒否（E0474、終了 2） | **受理（終了 0）** |
| `reject_guarded_not_excluded.bnt` | 同じ本体で第 1 腕に `if b` | 拒否（E0474） | 拒否（E0474） |
| `reject_record_field.bnt` | 同じ本体で対象の型に篩が無い | 拒否（E0474） | 拒否（E0474） |
| `wide_arms.bnt` | 300 構成子の data を 300 腕で照合（tester の篩つき） | 受理 | 受理 |
| `wide_fields.bnt` | 200 欄の record を一つのパターンで束縛 | 受理 | 受理 |
| `wide_fields_used.bnt` | 上に加えて一欄を `needPositive` へ渡す | 拒否（E0475、手数の上限） | 拒否（E0475、手数の上限） |
| `nested_match.bnt` | 120 段の入れ子の match | 受理 | 受理 |
| `nested_match_refined.bnt` | 同じ入れ子を篩つきの局所で行う | 受理 | 受理 |

`accept_record_field.bnt` の受理は、`HasArmsQ.plain` の `fieldFacts` と対象の型の
篩（`0 < Span.low(scrutinee)`）から `0 < l` を導く、意図した受理の移りである。
`wide_fields_used.bnt` の E0475 は、基準の版でも同じである。200 個の欄の束縛が
義務の文脈に並ぶこと自体で既定の証明の手数（100,000）を超える。この版は欄の事実も
200 個加えるが、基準の版も同じ理由で E0475 になる。Lean の `fieldFacts` も同じ
200 個の連言を腕の事実に置くので、Lean の `factsEntailed` でも手数が尽きる見込みで
ある（Lean では実行して確かめていない）。

## 8. 性能と確保

時間は基準の版の実行ファイル（`git archive 365fff4…` から作ったもの）とこの版の
debug の実行ファイルで、各入力 3 回の real の中央値である。

| 入力 | 基準の版 | この版 | 比 |
|---|---|---|---|
| `wide_arms.bnt`（300 腕） | 0.183 秒 | 0.211 秒 | 1.15 倍 |
| `wide_fields.bnt`（200 欄） | 0.070 秒 | 0.072 秒 | 1.03 倍 |
| `nested_match.bnt`（120 段） | 0.068 秒 | 0.068 秒 | 1.00 倍 |
| `nested_match_refined.bnt` | 0.070 秒 | 0.070 秒 | 1.00 倍 |

`call_allocations` の三試験は通る。`repeated_constant_diagnostics_share_bounded_origin_work`
の確保は、基準の版が 268,088,597 バイト、この版が 268,167,033 バイトで、増加は
78,436 バイト（0.03%）である。上限 268,435,456 バイトまでの余裕は 268,423 バイトで
ある。増加は、取り込む標準のモジュールの、頂上の篩を持つ match の腕の事実の分である。
篩を一つも持たない match ではスロットも事実も作らないので、この試験の入力（match を
持たない）の増加はこの範囲に収まる。`long_constant_chain_has_bounded_check_allocations`
は 507,872,116 バイトで通る。

性能の入力 `http64`・`http256`・`classes300`・`range256` は取りまとめの置き場にあり、
この作業の手元には無いため測っていない（取りまとめの確かめに回す）。

## 9. 計画からのずれと申し送り

1. **単位の「触るファイル」の外へ出た変更。** `typeck/context.rs` に `pending_arm_facts`
   と `finish_refine_obligations` の解決を足した。腕の事実は、義務の文脈の鎖に
   仮の節を置いてから解いた後に述語を決めるので、鎖を持つ `Body` と解く段の終わり
   （`context.rs`）に接続が要る。`typeck/pattern_ext.rs` には、リストの `..rest` を
   値の文脈へ積む処理を足した。単位の節が `patterns.rs`（読み出しだけ）を挙げたのは、
   リストのパターンの実装が `pattern_ext.rs` にあるためと読んだ。どちらも公開の
   signature は変えていない。
2. **事実を作る範囲を狭めた（確保のため）。** 対象の型に頂上の篩が無い match は、
   対象のスロットを読む義務が無いので、スロットも腕の事実も作らない。欄の関係を
   作らない match では前の腕の除外の試験を積まない。欄の関係を作らない match では
   スロットの型を浅くする（型引数を落とす）。受理への影響は、欄の関係の右辺（対象の
   欄の項）を読む義務の型が、対象の型の頂上の篩からしか作られないことから、無いと
   判断した。Lean の `E_Match` は対象を常に文脈へ足すので、この点は Lean より狭い。
   事実の形を確かめる試験は、対象の型に頂上の篩を持つ入力で行っている。
3. **Float の「等号だけなら誤って受理する」行。** 欄の関係の右辺（対象の欄）を
   利用者が書けるのは、対象の型の頂上の篩がその欄を読む場合だけであり、束縛した
   変数と対象の欄の等号そのものを義務の型に書くことはできない。そのため、この行は
   受理の移りではなく、事実が裸の `Eq`・`Compare Float64 Eq` ではなく NaN 同士の
   選言と六つの分類の同値を持つこととして確かめた。Float に比較の等号だけを足す
   実装はこの行で落ちる。
4. **`C_Match` の `Ty.Declared` の写し。** 処理系は型を宣言から解決するので、受理は
   変えない。未確定の型・誤りの型から事実を作らないことを「宣言済みでない」の
   条件とした。テストは、宣言した `MyOption[Integer]` がスロットに載ること、型変数と
   誤りの型から事実を作らないこと、`Internal` を出さないことを確かめる。
5. **ハンドラの節の文脈の寿命。** 節の引数の `Binding` は節の本体の間だけ積み、
   本体の値の結果への流れ（`flow_with_reason_value`）の義務には渡すが、
   `join_sources` の文脈は節の引数を積む前のものにした（合流の含意に節の引数を
   混ぜない。`.29` の合流の扱いと同じ）。
6. **深いパターンの枠。** リストの残りの束縛を積む処理を `pattern_ext::pattern` の
   中で行うと、`deep_list_patterns_stay_within_the_normal_stack`（450 段）の
   スタックが足りなくなった。積む処理を `#[inline(never)]` の補助へ出し、腕の事実の
   生成も `match_expr` の外の補助へ出して、深い入れ子の試験（120〜450 段）を通した。
7. **`wide_fields_used.bnt` の E0475。** 200 欄の record の束縛を一つの義務の文脈に
   置くと、基準の版でもこの版でも既定の証明の手数で止まる。欄の関係を足したことだけが
   原因ではない。Lean でも同じ束縛と連言を前提にするので手数が尽きる見込みだが、
   Lean では実行して確かめていない（未確認）。
8. **測っていないもの。** `http64`・`http256`・`classes300`・`range256` の時間と
   RSS、`golden`・`desugar_export`・`coverage_export`・`spec_examples` などの
   統合試験、作業末の work（`scripts/check.sh --level work`）は取りまとめの担当なので
   実行していない。`.25`〜`.30` の探り 253 本は基準の版と終了状態を比べ、外れ 0 を
   確かめた。`.25`〜`.30` の結果を変える解く順序の変更はしていない。
9. **群 D・E の申し送りとの関係。** .25 の `awaiting_calls`、.26・.27 の record・data の
   構成子の引数、.28 の `P_Refined`、.29 の `PendingFact`・`branch_atoms`、.30 の
   `pending_join`・`decide_joins` には触れていない。腕のガードは .29 の
   `push_branch_fact` をそのまま使い、前の腕の除外は `ValueCtxEntry::Fact` の同じ節に
   置いた。欄の関係は .28 の `record_refinements` を型付けの流れへ広げたのではなく、
   `HasArmsQ` の `fieldFacts` として腕の文脈へ入れた。

## 10. テストの監査の報告

- 消したテスト: なし。既存の試験の期待・行は変えていない（`refine_check.rs` の
  既存の import の一行に `ConName` を足しただけである）。
- 本番のコードの簡素化: なし。腕の事実の材料と解決を足した。テストのためだけの
  公開の範囲・フラグ・ラッパーは足していない（`check_files` と `TypeckOutput` の
  既存の公開の出力だけを読む）。
- 候補にしたが残したテスト: なし。
- 実際に実行した検査: 第6節の表と、第3節の五試験。
- 行数: `crates/benitoite/src` は 1,957 行の追加と 10 行の削除
  （`git diff --numstat`。試験のファイルの追加を含む）。
- 次に行う作業: 取りまとめの性能の 4 入力と work の検査、`.25`〜`.30` の探りの
  再確認、`golden`・`desugar_export` などの統合試験。

## 取りまとめの確かめ（2026-11-16）

- 取り込む版は、一回目の結果（`c448d3c08`）である。差し戻しは無い。「触るファイル」の外の `context.rs`・`pattern_ext.rs` の変更（第9節の 1）は、腕の事実を解いた後に決める接続と、リストの残りの束縛の実装の位置のためであり、公開の署名を変えていないので受け入れる。
- 第2.5節の省略（対象の型に頂上の篩が無い match はスロットと事実を作らない。欄の関係を作らない match は前の腕の除外を積まない）を、Lean の定義と照らした。`L/FieldFacts.lean` の `FieldLink.Valid` は経路が空でないこと（根が構成子）を要し、`L/PathFacts.lean` の `excludedTest?` は欄が全て変数かワイルドカードの構成子とリテラル・範囲・空のリストに限る。根が変数のパターンは対象と結ばれないので、本体から対象のスロットを名指す項は、欄の関係の右辺だけである。したがって、この省略が受理に関わるのは、腕の事実が矛盾する腕（到達しない腕）だけであり、Lean より狭い側である。.39 の一覧に載せる。
- 受理を広げる単位なので、取りまとめは取り込み前の版（`.30` の取り込みの後と `.28c`）と探りを比べた。
  - 自前の探り 41 本（[probes/](probes/) の `c-*`）を比べた。Lean より広く受理した形は無かった。
    - 受理へ移った（Lean も受理する形）: 欄の範囲の篩から欄を束縛した値へ（`c-d01b`）、矛盾する空のリストの腕（`c-d04`・型の別名の総称の `c-d28`）、名前で順序を入れ替えた欄（`c-d05b`）、入れ子の欄の経路（`c-d10b`）、総称の record の欄（`c-d11`）、注釈付きの束縛で受ける腕の結果（`c-d12b`）、String の欄の長さ（`c-d18`）、型の別名の対象（`c-d27`）、腕で欄を捕える関数（`c-f03` の `f` の本体）。
    - 断ったまま（期待どおり）: 欄が全て変数でない構成子のパターンを除外にしない（`c-d01`）、要素が一つのリストのパターンを除外にしない（`c-d03`）、順序を入れ替えた欄の取り違え（`c-d05`）、後の欄の篩が参照する前の欄の名前を外側の引数と取り違えない（`c-d06`）、ガードのある腕を除外にしない（`c-d08`・`c-f05`）、入れ子の経路の取り違え（`c-d10`）、篩の無い総称の record（`c-d11b`）、リストの残りを空でないとみなさない（`c-d16b`）、腕の除外を match の外へ漏らさない（`c-d21`）、前の腕のガードの事実を次の腕へ漏らさない（`c-d22`）。
    - 逆変の位置: 腕が篩付きの引数の関数を返し、それを篩の無い引数の関数の位置へ渡す形（`c-f01`）、腕の合流で篩付きの引数の関数と篩の無い引数の関数を混ぜる形（`c-f02`、E0401）、腕で作るラムダの引数をそのまま篩付きの引数へ渡す形（`c-f04`）は断る。
    - 群 D のレビューの `run` の探り（`c-g01`、前の欄を参照する欄の中の篩）は、E0480 で断ったままである。
  - 群 C・D のレビューの探りと .24〜.30・.28a・.28c の探り、計 1,168 本を比べた。終了状態が変わったのは `rv-d-probes/p13`（`b: Boolean{x | x = true}` の `case false` の腕で `need(n: 0)`）だけで、E0474 から受理へ移った。対象の型の事実と腕の事実 `b = false` が矛盾するので、Lean も受理する。
  - 反例の台本は `misses=0` である。
- Lean より狭い点を探りで見つけた。どれもこの単位で狭めたものではなく、`.28c`・`.30` の版でも同じである。.39 の一覧へ載せる。
  - 比較の関係（.30）は、被演算子の型が生成の時点で確定しているときだけ付く。そのため、注釈の無い束縛（`bind y <- m`）とパターンで束縛した変数を比べた条件・ガード（`if 0 < y`・`case Pair(a: x, b: _) if 0 < x`）の事実が使えない（`c-e01`・`c-e02`・`c-e05`・`c-e07`・`c-e08`・`c-e09`・`c-d09`）。注釈付きの束縛（`c-e10`）と関数の引数（`c-e03`・`c-e04`）は使える。実用への影響が大きいので、解く段を二段に分ける単位で一緒に扱う候補とする。
  - 後の欄の型が前の欄を参照する record を両方の欄を束縛して照合しても、後の欄の値の型に束縛した前の欄の値が入らない（`c-d06b`）。
  - 標準ライブラリの data の判定関数（`Option.isSome`）を篩に書くと E0469（`c-d02`・`c-d02b`）。
  - `r10b.28/probes/c-r12.bnt`（`case Option.Some(n) -> return n`）は E0401 のままである（RV-R10b.D の所見 9）。
- 性能は、debug の実行ファイルで各 3 回の最小を `.30` の取り込みの後と比べた。

  | 入力 | .30（秒） | この版（秒） |
  |---|---|---|
  | http64 | 0.159 | 0.161 |
  | http256 | 0.281 | 0.284 |
  | classes300 | 0.267 | 0.267 |
  | range256 | 0.282 | 0.288 |
  | `wide_arms.bnt`（篩付きの対象の 300 腕） | 0.186 | 0.208 |
  | `nested_match.bnt` | 0.067 | 0.067 |
  | `wide_fields.bnt` | 0.070 | 0.072 |

  `wide_arms` の 1.12 倍は、篩付きの対象の腕ごとに事実を作る分である。篩を書かない match には及ばない。
- `call_allocations` の繰り返しの診断の試験は 268,167,033 バイト（第8節）で、上限までの余裕は 268,423 バイトである。
- work は `scripts/check.sh --level work --base 365fff4947841e5f1175dd22a1f121d3f2b20114 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` に 11 の `--test`（`call_allocations` を含む）を付けて実行し、終了 0（外側の時間 327 秒、lib 1,917 件）だった。
