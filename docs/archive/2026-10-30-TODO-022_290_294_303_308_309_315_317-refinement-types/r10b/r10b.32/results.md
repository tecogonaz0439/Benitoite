# R10b.32 網羅性に篩を使う

## 1. 基準と変えたファイル

- 基準（`B_WORK`）: `7c9325819fa7a54a7b174620fe9213af3fab92ee`（R10b.31 の取り込みの後）。
- 変えたファイル（`crates/benitoite/src/` の下）:
  - `typeck/patterns.rs`（初期の領域 `InitialDomain`・`initial_domain`・述語の判定・
    候補の制限 `target`・`check_match_with`・`check_binding`・`covering_alternatives`）
  - `typeck/tests/refine_check.rs`（完了条件の二試験）
- 新 `r10b/r10b.32/results.md`・`r10b/r10b.32/probes/`（探り）。
- 公開の signature・構成子・関数の引数と戻り値は変えていない。`patterns.rs` の公開の
  関数（`check_match_diagnostic`・`check_match`・`check_binding`）の署名はそのままで、
  内部で初期の領域を選ぶ。非公開の補助（`InitialDomain`・`initial_domain` など）を足した。

## 2. 実装の概要

### 2.1 初期の領域

`L/Coverage.lean` の `initialDomain` を写した。照合する式の型の**頂上の篩**だけを読み、
文脈の事実（`if` の枝・前の腕の除外・腕の事実）は読まない。

| 篩の形 | 初期の領域 | 基の型 | 問い（`InitialDomain.query`） |
|---|---|---|---|
| `a{v | false}` | `Empty` | 値なし | 使わない |
| `Integer{v | 1 <= v and v <= 12}` | `Month` | `Integer`（篩を落とす） | `1..12` |
| `List[a]{v | 0 < List.length(v)}` | `Nonempty` | `List[a]` | `[_, ..]` |
| `List[a]{v | List.length(v) = n}` | `Length(n)`（`n >= 0`）/ `LengthNegative`（`n < 0`） | `List[a]` | 長さ `n` の `[_, …]` / `[]` |
| 上のいずれでもない形 | `Plain` | 元の型（篩を含む） | `_` |

- 述語は構文で比べる（Lean の `predEq`）。`and` は右に入れ子に正規化されているので、
  月の範囲は `And(Le(1, v), Le(v, 12))` の形で一致する。`0 <= v and v <= 2` や
  `1 <= List.length(v)` は一致しない（`Plain`）。
- 基の型は `.plain` のとき元の型（篩を含む）をそのまま使い、行列の判定は従来どおり
  篩を落とした芯の形で行う。四つの形は基の型（篩を落とした型）で判定する。
- 範囲の添字を持つ型（`RangeIndex::TOP` でない基）は Lean の `Ty.base` ではないので
  `Plain` とする（Lean より狭い側）。
- 篩を読まない型（`Plain`）は候補のパターンを複製せず `Cow::Borrowed` で渡す。篩を
  書かないプログラムの確保を増やさないためである（第 6.2 節）。

### 2.2 網羅性・選ばれない選択肢・束縛

- `check_match_with` は、各選択肢を `InitialDomain.target` で領域へ制限し、`None` なら
  先行の腕がなくても選ばれないとする（Lean の `domainAlternativeReport`）。制限した
  候補が `Some` なら、従来の行列判定で先行の腕に対する有用性を調べる。最後の網羅性は
  問い `InitialDomain.query` を行列に渡して判定する（Lean の `domainReport`）。
- 選ばれない選択肢の覆っている位置（`covering_alternatives`）も、同じ領域の候補で
  調べる（Lean の `coveringAlternativesWithView`）。候補が `None` なら空の位置を返す。
- `check_binding` は `domainReport` と同じく、問い `InitialDomain.query` を左辺の
  パターンが覆うかで必ず照合するかを決める（Lean の `irrefutableWithView`）。
- 空の領域（`{a | false}`）は値を持たないので網羅的であり、どの選択肢も選ばれない。
  負の長さ（`List.length(v) = -1`）は値を持たないが、Lean の `exactLengthPattern n.toNat`
  が `[]` になるので、問いを `[]` とする（`LengthNegative`）。
- 判定が閉じない場合（仕事量の上限、`MAX_DOMAIN_LENGTH` を超える長さ）は `Undecided` を
  返し、腕を除かない（E0609）。

## 3. 完了条件の確かめ

各完全名について、リポジトリの根で `cargo test -p benitoite --lib -- --exact <名前>` を
実行した。次の表はその出力の `test result:` の行を写したものである。

| 完了条件 | 出力の行 |
|---|---|
| `typeck::tests::refine_check::coverage_reads_four_refinement_shapes` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1950 filtered out; finished in 0.95s` |
| `typeck::tests::refine_check::impossible_arm_is_still_checked` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1950 filtered out; finished in 0.29s` |

### 3.1 `coverage_reads_four_refinement_shapes` の行

表の形の試験である。各行の期待は、`InitialDomain` の枝と `InitialDomain.target`・
`domainReport` から決めた。診断は出力の順（本体の誤り、選ばれない選択肢、網羅性）で
比べる。

| 行 | 入力 | Lean の規則 | 期待 |
|---|---|---|---|
| `empty binding` | `Integer{v | false}` の `bind 1 <- n` | `InitialDomain.empty`・`irrefutableWithView`（`domainReport` の witness なし） | 受理 |
| `empty type arm` | 同じ型の `case 1` | `InitialDomain.target` が none・`checkMatchWithView` の `unreachable` | E0602 |
| `month covers 1 to 12` | 月の 1..12 の 12 腕 | `.month`・`monthTarget`・`domainReport` | 受理 |
| `month misses 12` | 同じ型の `case 1..11` | 同上（12 が残る） | E0601、反例 `12` |
| `month outside arm` | `case 0` と `case 1..12` | `monthTarget` が範囲外の定数を none にする | E0602 |
| `month wide range` | `case 0..20` | `monthTarget` が 1..12 へ切り詰める | 受理 |
| `nonempty head arm` | `0 < List.length(v)` の `case [x, ..rest]` | `.nonempty`・`headRestPattern` | 受理 |
| `nonempty empty arm` | 同じ型の `case []` | `InitialDomain.target` が none・問い `[_, ..]` も覆わない | E0601、反例 `[_, ..]`、E0602 |
| `length exact arm` | `List.length(v) = 2` の `case [a, b]` | `.length`・`exactLengthPattern 2` | 受理 |
| `length rest arm` | 同じ型の `case [a, ..rest]` | `.length` の `target` が長さの問いへ埋める | 受理 |
| `length empty arm` | 同じ型の `case []` | `.length` の `target` が none・問い `[_, _]` も覆わない | E0601、反例 `[_, _]`、E0602 |
| `length wrong arm` | `List.length(v) = 3` の `case [a, b]` | 同上（長さ 2 は 3 に合わない） | E0601、反例 `[_, _, _]`、E0602 |
| `other integer refinement stays plain` | `Integer{v | 0 <= v and v <= 2}` の `case 0, 1, 2` | `initialDomain` が認めない形は `.plain` | E0601 |
| `other list refinement stays plain` | `List{v | 1 <= List.length(v)}` の `case [x, ..rest]` | 同上（`[]` が残る） | E0601、反例 `[]` |
| `branch fact is not read` | `if 0 < List.length(xs)` の枝の `match xs` | `initialDomain` は文脈の事実を読まない | E0601、反例 `[]` |

### 3.2 `impossible_arm_is_still_checked` の行

初期の領域の値を持たない腕でも、名前・型・効果を検査することを確かめる。

| 行 | 入力 | Lean の規則 | 期待 |
|---|---|---|---|
| `empty type arm with a type error` | `Integer{v | false}` の `case 3` の本体の `String <- Integer` | `.empty` の腕も `E_Match` が本体を型付ける | E0401、E0602 |
| `empty type arm with an effect error` | 同じ腕で `Console.writeLine` | 同上 | E0501、E0602 |
| `empty type arm with a name error` | 同じ腕で未定義の `missing` | 同上 | E0301（match の型が誤りの型になるので網羅性の診断は出ない） |
| `nonempty empty arm with a type error` | `0 < List.length(v)` の `case []` の本体の `String <- Integer` | `.nonempty` の `target` が none の腕も型付ける | E0401、E0602 |
| `nonempty empty arm with a name error` | 同じ腕で未定義の `missing` | 同上 | E0301 |
| `month outside arm with a name error` | 月の型の `case 0` で未定義の `missing` | `.month` の `target` が none の腕も型付ける | E0301 |

腕の全ての選択肢が選ばれないときは `E0602`（`whole`）、一部のときは `E0608` に
なる。第 3.2 節の腕はどれも選択肢が一つなので `E0602` である。

## 4. test-audit の作成時の関門

### `coverage_reads_four_refinement_shapes`

1. 守る契約: `L/Coverage.lean` の `initialDomain` が型の頂上の篩から選ぶ四つの初期の
   領域と、`InitialDomain.target`・`domainReport` による候補の制限・網羅性。文脈の
   事実を読まないこと。Lean の `initialDomain` が認めない形を `Plain` のままにすること。
2. 現実的な退行: 四つの形の判定を落とす、月の範囲を 1..12 の外へ広げる、非空・長さの
   問いを取り違える、`0 <= v and v <= 2` などの近い形を月とみなす、`1 <= List.length(v)`
   を非空とみなす、枝の事実を読む、`target` の none を選ばれないとしない、のいずれかで
   落ちる。
3. 既存のテストが捕まえない理由: 既存の網羅性の試験は篩を落とした基の型だけを見る。
   `.31` の試験は腕の事実（値の文脈）を見るが、初期の領域を見ない。型検査の受理と
   反例の形を、型の頂上の篩ごとに固定する試験は無い。
4. 本番のコードが必要としない差し込み口: 要らない。`check_files` と診断の公開の出力
   だけを読む。

### `impossible_arm_is_still_checked`

1. 守る契約: Lean の `E_Match` が、初期の領域の値を持たない腕（`InitialDomain.target`
   が none）でも本体を型付けすること。名前・型・効果の誤りを報告すること。
2. 現実的な退行: 選ばれない腕の本体を型付けしない、腕の本体の誤りを網羅性の診断で
   隠す、処理系の不具合にする、のいずれかで落ちる。
3. 既存のテストが捕まえない理由: 既存の「選ばれない分岐」の試験は診断の符号と位置を
   見るが、選ばれない腕の本体の名前・型・効果の誤りを見ない。
4. 本番のコードが必要としない差し込み口: 要らない。`check_files` の診断だけを読む。

## 5. 共通の指示の 9 の grep

`git diff 7c9325819fa7a54a7b174620fe9213af3fab92ee -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'`:

```text
（出力なし。0 行）
```

## 6. 局所の検査

### 6.1 コマンドと結果

| 検査 | 実行したコマンド | 結果 |
|---|---|---|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 11.96s` |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.18s` |
| fmt | `cargo fmt --all -- --check` | 差なし（終了 0） |
| 完了条件の二試験 | 第 3 節の二つの `cargo test ... -- --exact` | すべて `1 passed` |
| 途中の検査（型検査） | `cargo test -p benitoite --lib typeck::` | `test result: ok. 500 passed; 0 failed; 1 ignored; 0 measured; 1450 filtered out; finished in 34.06s` |
| 確保 | `cargo test -p benitoite --test call_allocations` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.53s` |
| lib 全件（参照） | `cargo test -p benitoite --lib` | `test result: ok. 1919 passed; 0 failed; 32 ignored` |
| ゴールデン（参照） | `cargo test -p benitoite --test golden` | `test result: ok. 2 passed; 0 failed` |
| 網羅性の書き出し（参照） | `cargo test -p benitoite --test coverage_export` | `test result: ok. 3 passed; 0 failed; 1 ignored` |

### 6.2 確保（`call_allocations`）

`--nocapture` の出力:

```text
20000 constants: 8.656789208s, 507872116 allocated bytes
5000 constants, 1000 diagnostics: 1.34003725s, 268167033 allocated bytes
```

`repeated_constant_diagnostics_share_bounded_origin_work` は 268,167,033 バイトで、
R10b.31 の取り込みの後と同じ値である（上限 268,435,456 バイトまでの余裕は 268,423
バイト）。最初の版は `InitialDomain::target` が篩を読まない形でも候補を複製していたため
2,968 バイト増えた（268,170,001 バイト）。`Cow::Borrowed` にして複製をやめ、同じ値へ
戻した。篩を書かないプログラムの確保は増えていない。

## 7. 探りと前の単位との比較

### 7.1 この単位の探り（`probes/`）

基準の版（基準のコミット `7c93258…` を `git archive` で別のディレクトリへ展開して
ビルドした `target/debug/benitoite`）とこの版の `check` の終了状態である。

| 入力 | 基準の版 | この版 | この版の符号 |
|---|---|---|---|
| `empty_bind.bnt` | 拒否（E0601） | 受理 | − |
| `empty_arm.bnt` | 拒否（E0601） | 拒否 | E0602 |
| `month_all.bnt` | 拒否（E0601） | 受理 | − |
| `month_partial.bnt` | 拒否（E0601） | 拒否 | E0601（反例 `12`） |
| `month_outside.bnt` | 拒否（E0601） | 拒否 | E0602 |
| `month_wide_range.bnt` | 拒否（E0601） | 受理 | − |
| `nonempty_head.bnt` | 拒否（E0601） | 受理 | − |
| `nonempty_nil.bnt` | 拒否（E0601） | 拒否 | E0601（反例 `[_, ..]`）・E0602 |
| `length_exact.bnt` | 拒否（E0601） | 受理 | − |
| `length_rest.bnt` | 拒否（E0601） | 受理 | − |
| `length_nil.bnt` | 拒否（E0601） | 拒否 | E0601（反例 `[_, _]`）・E0602 |
| `length_wrong.bnt` | 拒否（E0601） | 拒否 | E0601（反例 `[_, _, _]`）・E0602 |
| `length_negative.bnt` | 受理 | 拒否 | E0602 |
| `length_huge.bnt` | 受理 | 拒否 | E0609 |
| `other_refinement_plain.bnt` | 拒否（E0601） | 拒否 | E0601 |
| `other_nonempty_plain.bnt` | 拒否（E0601） | 拒否 | E0601 |
| `context_fact_not_read.bnt` | 拒否（E0601） | 拒否 | E0601 |
| `impossible_arm_false_type.bnt` | 拒否（E0601） | 拒否 | E0401・E0602 |
| `impossible_arm_false_effect.bnt` | 拒否（E0601） | 拒否 | E0501・E0602 |
| `impossible_arm_false_name.bnt` | 拒否（E0601） | 拒否 | E0301 |
| `impossible_arm_nonempty_type.bnt` | 拒否（E0601） | 拒否 | E0401・E0602 |
| `impossible_arm_nonempty_name.bnt` | 拒否（E0601） | 拒否 | E0301 |
| `impossible_arm_month_name.bnt` | 拒否（E0601） | 拒否 | E0301 |
| `run_month.bnt` | 拒否（E0601） | 受理（`check`） | −（`run` は第 8.1 節） |

### 7.2 `.25`〜`.31` の探り

`r10b.25`〜`r10b.31` の `probes/*.bnt` 306 本を、基準の版とこの版で `check` して終了状態を
比べた。外れは 2 本で、どちらもこの単位で `0 < len` の `[]` の腕を選ばれないと判定した
ためである（第 8.2 節）。処理系の不具合（終了 3）は 1 本（`r10b.26/probes/phantom_param.bnt`）
で、基準の版でも同じ終了 3 である（この単位とは無関係の既存の不具合。原因は調べて
いない）。

| 入力 | 基準の版 | この版 | 理由 |
|---|---|---|---|
| `r10b.31/probes/c-d04-empty-list-contradiction.bnt` | 受理 | 拒否（E0602） | 非空の型の `case []` を `InitialDomain.target` が none にする。腕の事実の矛盾で本体を受理していた形が、腕の選択の検査で断られる |
| `r10b.31/probes/c-d28-alias-generic.bnt` | 受理 | 拒否（E0602） | 同上（`type NonEmpty[T] = List[T]{v | 0 < List.length(v)}` が同じ篩へ展開される） |

### 7.3 性能

debug の実行ファイルで各 3 回の最小である（`r10b.31/probes/`）。

| 入力 | 基準の版（秒） | この版（秒） |
|---|---|---|
| `wide_arms.bnt`（300 腕） | 0.21 | 0.20 |
| `nested_match.bnt`（120 段） | 0.06 | 0.06 |
| `nested_match_refined.bnt` | 0.07 | 0.07 |
| `wide_fields.bnt`（200 欄） | 0.07 | 0.07 |

取りまとめの性能の入力 `http64`・`http256`・`classes300`・`range256` はこの作業の手元に
無いため測っていない（取りまとめの確かめに回す）。

## 8. 計画からのずれと申し送り

### 8.1 網羅と判定した match が `run` の判定の段で終了 3 になる（第 10 節で直した）

一回目は、この単位で受理に移った match を `run` で実行すると判定の木への変換が
`empty pattern matrix` の `InternalError` で止まることを見つけ、単位の「触るファイル」の
外なので直さずに報告した。続き（第 10 節）で判定の段を直した。原因と直し方は第 10.1 節・
第 10.2 節にある。

### 8.2 `.31` の探り 2 本が受理から拒否へ移る（意図した変化）

`c-d04`・`c-d28`（第 7.2 節）は、非空の型の `case []` の腕を `InitialDomain.target` が
none にするため、この版では E0602（選ばれない分岐）で断る。Lean の
`Refinement/Coverage.lean` の `domainAlternativeReport` も、初期の領域で選ばれない
選択肢を報告する。処理系はその報告を E0602 として出すので、**この単位の意図した変化**
であり、直さない（取りまとめの判断、2026-11-16）。`c-d04`・`c-d28` の受理から E0602 への
変化はこの節に記録する。

### 8.3 初期の領域の形の一致（Lean と同じ構文の比較）

- `Integer{v | 1 <= v and v <= 12}` だけを月とする。`0 <= v and v <= 2`（三つの
  リテラル）は `Plain` である（第 3.1 節の行）。
- `List{v | 0 < List.length(v)}` だけを非空とする。`1 <= List.length(v)` は `Plain`
  である（同）。
- `List{v | List.length(v) = n}` の `n` は整数のリテラルに限る。値のパラメータ
  （`type Window[T](n: Integer) = List[T]{xs | List.length(xs) = n}`）は `Plain` である。
- 型の別名は型の展開の後に同じ篩になるので、`type NonEmpty[T] = List[T]{v | 0 <
  List.length(v)}` は非空として読む（`c-d28`）。別名を展開した型の篩を読むのは Lean と
  同じであり、由来を区別する欄は足さない（取りまとめの判断、2026-11-16。「別名を経た
  篩で網羅と判定しない」は取りまとめの追記の書き誤り）。

### 8.4 篩型の長さの上限（今のまま）

`List{v | List.length(v) = n}` の `n` が `1 << 10` を超えるときは、問いの列と反例の
表示を有界に保つため `Undecided`（E0609）とする。Lean は `exactLengthPattern n.toNat`
を作るので、同じ入力は仕事量の上限で unknown（受理しない）になる見込みである。
負の `n` は Lean の `exactLengthPattern n.toNat = []` に合わせて `LengthNegative` とし、
問いを `[]`、どの候補も値を持たないとする。`length_negative.bnt` の `case []` の腕が
選ばれないのは、初期の領域の `target` が none になるためであり、第 8.2 節と同じ規則で
ある。この扱いは今のままとし、`.39` の候補に書く（取りまとめの判断、2026-11-16）。

### 8.5 確保と性能

- `InitialDomain::target` は篩を読まない形で `Cow::Borrowed` を返し、候補を複製しない
  （第 6.2 節）。
- 初期の領域の判定は match と束縛のたびに型の頂上だけを見る。篩を持たない型では
  述語の比較をしない（`Ty::Refined` でないので即 `Plain`）。
- `.25`〜`.30` の解く順序（`awaiting_calls`・`pending_join`・`decide_joins`）には
  触れていない。`.29` の枝の事実・`.31` の腕の事実も読まない。
- `run_month.bnt` は `check` と `run` の両方で受理し、12 か月と `monthWild` の値を出す
  （第 10 節）。

### 8.6 測っていないもの

- 取りまとめの性能の入力 4 本と、作業末の work（`scripts/check.sh --level work`）。
- 前の単位の探りは `check` の終了状態だけを比べた（`run` は比べていない）。
- `r10b.26/probes/phantom_param.bnt` の終了 3 は基準の版でも同じで、原因は調べていない。

## 9. テストの監査の報告

- 消したテスト: なし。既存の試験の期待・行は変えていない。
- 本番のコードの簡素化: なし。初期の領域の判定と候補の制限を足した。テストのためだけの
  公開の範囲・フラグ・ラッパーは足していない（`check_files` と診断の公開の出力だけを
  読む）。
- 候補にしたが残したテスト: なし。
- 実際に実行した検査: 第 3 節・第 6 節のコマンドと、第 7 節の探り。
- 行数: `crates/benitoite/src` は 534 行の追加と 7 行の削除（`git diff --numstat`。
  `patterns.rs` が +316/−7、`refine_check.rs` が +218/−0）。
- 次に行う作業: 第 8.1 節の判定の段の扱いの決定と、その実装（「触るファイル」の拡大）。

## 10. 一回目の続き（2026-11-16）

### 10.1 原因

型検査の網羅性は初期の領域（月なら 1..12、非空なら `[_, ..]`、長さ 2 なら `[_, _]`）で
判定するが、判定の木への変換は、篩を落とした基の型（`Integer`・`List`）の全域で網羅して
いると仮定していた。`build_tree` は「網羅性検査を通った行列には行がある」（手順 1）と
して空の行列を `InternalError` にする。

- 月の腕 `1..12` は `range_tree` の既定の分岐（0 や 13 の側）の行列を空にする。
- 非空の `[x, ..]`・長さ 2 の `[a, b]` は `list_tree` の長さ 0・1 の分岐の行列を空にする
  （`list_branch`）。

コア IR は `Ty::erase_refinements` で篩を消すので（`ir/desugar.rs` の `ty`）、判定の段は
初期の領域を知らない。`main` から呼ばない関数でも、変換は全ての定義を変換するので
終了 3 になった。

### 10.2 直し方

1. 型検査は、篩で網羅と判定した `match` の式の位置と `bind` の文の位置を
   `TypeckOutput::narrowed`（`HashSet<Span>`）に記録する。`match` は `MatchInfo` に
   足した `span`（`e.span`）、`bind` は分解するパターンの束縛に持たせた `bind.span` で
   ある。初期の領域が `Plain` の `match` と `bind` は記録しない。名前だけの束縛
   （`bind x`・`bind _`）はもともと後検査の対象でないので、`Body::bindings` に積まない
   （確保も減る）。
2. `pipeline::compile` が `TypeckOutput::narrowed` を受け取り、新しい
   `decision::lower_program_with` へ渡す。判定の段は `Comp::origin`（`match` の位置、
   `bind` の文の位置）で照合し、その位置の `match` だけ `match_narrowed` とする。
   `lower_program` は今までどおり空の集合で呼ぶ（テストの入口）。
3. 行の無い枝の扱い（`match_narrowed` のときだけ）。
   - 構成子と定数の分岐: 既定の枝を置かない（`default: None`）。
   - 長さの分岐: 行の無い長さの枝を、隣の行のある枝の辺で埋める（次の長さ、前の長さの
     順に探す）。`otherwise` に行が無いときは、最も長い行のある枝を使う。使わない枝の
     欄の番号を作らないよう、`list_branch_has_rows` で行の有無を先に調べる。
   - `Plain` の `match` は今までどおり `empty pattern matrix` などの `InternalError` に
     する（網羅性の検査の不具合を捕まえる働きを弱めない）。
4. 値が篩を満たさない場合（処理系の不具合のときだけ起きる）の挙動。
   - 定数・範囲の分岐: コード生成（`bytecode/codegen/emit.rs` の `case_const`）は既定の
     枝が無いとき最後の腕を比較なしで終端にするので、**最後の腕（最も大きい範囲）の
     本体を実行する**（別の腕へ行く）。
   - 構成子の分岐: 既定の枝が無い `Switch` に載らないタグは、VM が
     `switch has no matching branch` の `Stop::Internal` で止まる（`vm/dispatch.rs`。
     未定義の動作にしない）。定数と構成子で挙動が違うことを確かめた。
   - 長さの分岐: 埋めた隣の枝の取り出しで、リストの範囲の確かめ（`%List.getFront` などの
     `Stop::Internal`）に止まるか、取り出しが範囲内ならその腕の本体を実行する。
   - 参照インタプリタ（`refinterp`）は行を順に照合し、どの行にも照合しなければ
     `non-exhaustive core match` の `Stop::Internal` にする（同じく未定義の動作にしない）。
5. コア IR（`core_ir.rs`）と交換の書き出しは変えていない。どの `match` を篩で許すかは
   コア IR に載せず、`pipeline::compile` の引数で判定の段へ渡す。`desugar_export`・
   `coverage_export` の出力は変わらない。

### 10.3 変えたファイル（一回目からの追加）

`crates/benitoite/src/` の下:

- `typeck/context.rs`: `MatchInfo.span` を足し、`Body::bindings` を分解するパターンだけの
  `(Pattern, ITy, Span)` にした。
- `typeck/generate.rs`: `MatchInfo.span` と、分解する束縛の文の位置の記録。
- `typeck/patterns.rs`: `narrowed_domain`（初期の領域が `Plain` でないか）を足した。
- `typeck/pattern_ext.rs`: 篩で網羅と判定した `match`・`bind` を `TypeckOutput::narrowed`
  へ記録する。
- `typeck/mod.rs`: `TypeckOutput::narrowed`（公開の欄）。
- `pipeline.rs`: `compile` の第三引数 `narrowed`（公開の署名の変更）。
- `ir/decision.rs`: `lower_program_with`・`Lowerer::narrowed`・`match_narrowed`・
  `default_edge`・`list_branch_has_rows`・`fill_length_branches`。
- `ir/decision/block_tests.rs`: `Lowerer::new` の引数。
- `builtins/funcs/runtime_test_support.rs`・`bytecode/codegen/tests.rs`・
  `external/tests.rs`・`runtime/assert/tests.rs`・`runtime/io/http/tests.rs`・
  `runtime/run.rs`・`vm/builder_tests.rs`・`vm/dispatch/cell/tests.rs`・
  `vm/dispatch/tasks/tests.rs`・`cli/mod.rs`・`cli/tools/test_runner/mod.rs`:
  `pipeline::compile` の呼び出し。
- `tests/` の 25 ファイルと `examples/` の 5 ファイル: `pipeline::compile` の呼び出し。
- 新 `testdata/patterns/refined_initial_domain_run.bnt`（と `.mode`・`.exit`・`.stdout`）。

公開の署名の変更:

- `TypeckOutput` に `pub narrowed: HashSet<Span>` を足した（`TypeckOutput` は公開の型）。
- `pipeline::compile` に `narrowed: &HashSet<Span>` を足した（呼び出し側 52 箇所）。
- `decision::lower_program_with` を足した（`lower_program` はそのまま）。
- `desugar_checked`・`CoreProgram`・`CompKind::Match` の署名は変えていない。

### 10.4 24 本の `check` と `run`

`r10b/r10b.32/probes/` の 24 本を、この版の `check` と `run` で走らせた。終了 0 は受理、
2 は誤り、3 は処理系の不具合である。

| 入力 | check | run | 符号 |
|---|---|---|---|
| `empty_bind.bnt` | 0 | 0 | − |
| `empty_arm.bnt` | 2 | 2 | E0602 |
| `month_all.bnt` | 0 | 0 | − |
| `month_partial.bnt` | 2 | 2 | E0601 |
| `month_outside.bnt` | 2 | 2 | E0602 |
| `month_wide_range.bnt` | 0 | 0 | − |
| `nonempty_head.bnt` | 0 | 0 | − |
| `nonempty_nil.bnt` | 2 | 2 | E0601・E0602 |
| `length_exact.bnt` | 0 | 0 | − |
| `length_rest.bnt` | 0 | 0 | − |
| `length_nil.bnt` | 2 | 2 | E0601・E0602 |
| `length_wrong.bnt` | 2 | 2 | E0601・E0602 |
| `length_negative.bnt` | 2 | 2 | E0602 |
| `length_huge.bnt` | 2 | 2 | E0609 |
| `other_refinement_plain.bnt` | 2 | 2 | E0601 |
| `other_nonempty_plain.bnt` | 2 | 2 | E0601 |
| `context_fact_not_read.bnt` | 2 | 2 | E0601 |
| `impossible_arm_false_type.bnt` | 2 | 2 | E0401・E0602 |
| `impossible_arm_false_effect.bnt` | 2 | 2 | E0501・E0602 |
| `impossible_arm_false_name.bnt` | 2 | 2 | E0301 |
| `impossible_arm_nonempty_type.bnt` | 2 | 2 | E0401・E0602 |
| `impossible_arm_nonempty_name.bnt` | 2 | 2 | E0301 |
| `impossible_arm_month_name.bnt` | 2 | 2 | E0301 |
| `run_month.bnt` | 0 | 0 | − |

受理する 7 本は全て `run` で終了 0 になった。`run_month.bnt` の出力は
`10 20 30 40 50 60 70 80 90 100 110 120 1` である（12 か月と `monthWild` の値）。

### 10.5 検査の結果

| 検査 | 実行したコマンド | 結果 |
|---|---|---|
| lib 全件 | `cargo test -p benitoite --lib` | `test result: ok. 1920 passed; 0 failed; 32 ignored` |
| 統合（11 本） | `cargo test -p benitoite --test golden --test declarations --test named_arguments --test checked_args --test scoped_calls --test scope_annotations --test vm_handlers --test desugar_export --test coverage_export --test random_programs --test call_allocations` | `golden` 2・`declarations` 33・`named_arguments` 22・`checked_args` 11・`scoped_calls` 34・`scope_annotations` 18・`vm_handlers` 5・`desugar_export` 55・`coverage_export` 3・`random_programs` 7・`call_allocations` 3 が passed（0 failed） |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished`（10.66s） |
| fmt | `cargo fmt --all -- --check` | 差なし（終了 0） |
| 反例の台本 | `bash docs/…/r10b/sweep/run.sh target/debug/benitoite` | `column=now`・`misses=0` |
| 完了条件の二試験 | `cargo test -p benitoite --lib -- --exact <名前>` | 第 3 節の二つとも `1 passed` |
| 決定の段の試験 | `cargo test -p benitoite --lib ir::decision::tests::narrowed_matches_allow_empty_branches -- --exact` | `1 passed` |
| 確保 | `cargo test -p benitoite --test call_allocations -- --nocapture` | `5000 constants, 1000 diagnostics: … 267838779 allocated bytes`（第 6.2 節の 268,167,033 から 328,254 バイト減）・`20000 constants: … 507869526 allocated bytes`（507,872,116 から 2,590 バイト減） |

確保が減ったのは、名前だけの束縛（`bind x`・`bind _`）を `Body::bindings` に積まなく
なったためである（第 10.2 節の 1）。`call_allocations` の入力の 1000 個の `bind _` が
積まれなくなり、分解する束縛だけの表になった。

### 10.6 test-audit の作成時の関門（続きの試験）

ゴールデンケース `testdata/patterns/refined_initial_domain_run.bnt` と、決定の段の試験
`narrowed_matches_allow_empty_branches` について、四つの問いに答える。

#### ゴールデンケース `refined_initial_domain_run`

1. 守る契約: 篩で網羅と判定した `match` と `bind` を、判定の木へ変換して `run` で
   正しく実行できること（12 か月の `match`、`0..20` の `match`、`bind 1..12 <- n`、
   非空・長さ 2 の `match` のコンパイル）。CLI の終了状態と標準出力。
2. 現実的な退行: 判定の段が行の無い枝を不具合にする、`default: None` の分岐を
   取り違える、長さの枝の埋め方を誤る、月の腕の値を誤る、のいずれかで落ちる。
3. 既存のテストがその失敗を捕まえない理由: 型検査の試験は診断だけを見て実行しない。
   決定の段の試験は木の形と値を見るが、コード生成・VM・参照インタプリタを通した実行を
   見ない。CLI のゴールデンは `run` の終了状態と出力を持ち主の境界にする。
4. 本番のコードが必要としない差し込み口: 要らない。既存のゴールデンの仕組み
   （`.bnt`・`.mode`・`.exit`・`.stdout`）と差分比較だけを使う。

#### 決定の段の試験 `narrowed_matches_allow_empty_branches`

1. 守る契約: `narrowed` の位置の `match` だけ行の無い枝を許し、`Plain` の `match` は
   今までどおり `InternalError` にすること。定数の既定の枝を置かないこと。長さの枝を
   埋めること。
2. 現実的な退行: `match_narrowed` の照合を誤る、`Plain` の `match` でも行の無い枝を
   許す、長さの枝を埋めない、のいずれかで落ちる。
3. 既存のテストがその失敗を捕まえない理由: `malformed_core_inputs_report_decision_internal_errors`
   は `Plain` の不具合だけを見る。ゴールデンは受理する形だけを見て、`Plain` の
   `InternalError` を残すことを見ない。
4. 本番のコードが必要としない差し込み口: 要らない。既存の `lower_program_with`・
   `lower_program`・`eval_low` を使う。

### 10.7 申し送り（続き）

- 8.2〜8.4 の扱いは第 8 節で書き直した（E0602・別名・長さの上限は今のまま）。
- 行の無い枝へ値が届くのは、値が篩を満たさない処理系の不具合のときだけである。
  そのときの挙動は第 10.2 節の 4 のとおりで、未定義の動作にはならない。
- `Plain` の `match` の `InternalError` は残している（決定の段の試験の前半で確かめる）。
- 測っていないもの: 取りまとめの性能の入力 4 本と作業末の work（第 8.6 節のまま）。
  24 本以外の `run` の横並びの比較。参照インタプリタの行の無い枝の挙動はコードで
  確かめた（値が届く入力を作れないため実行していない）。
- ゴールデンケースの非空・長さ 2 の `match` は、値をユーザーのコードで作れない
  （リストのリテラルに篩の値の項を作る経路が無い。既存の制限）ため、コンパイルだけを
  確かめる。月は 12 か月と `monthWild` を実行し、`bind 1..12 <- n` も実行する。

## 取りまとめの確かめ（2026-11-16）

- 取り込む版は、一回目の続きの結果（`97b7a534b`）に、取りまとめの直し一件を足したものである。
  - 一回目は、篩で網羅と判定して受理した 7 本が、`run` で全て終了 3 になった（判定の木への変換）。判定の木の段は篩を落とした基の型の全域の網羅を前提にしていたので、`main` から呼ばない関数でも止まった。一回目の続き（第 10 節）で、初期の領域が `Plain` でない match と `bind` に限って行の無い枝を許した。
  - 取りまとめの直し: 新しい golden `testdata/patterns/refined_initial_domain_run.bnt` の 2 行目の印 `// spec: 02-05 本体の後の検査` を消した。work の spec_tally が、言語仕様の外の見出しとして落としたためである（印は言語仕様の節だけを引く）。直した後に spec_tally と `golden` を走らせ直して通った。
- 申し送り 2（非空の型の `case []` を E0602 で断る）は直さない。Lean の網羅性の規則 `Refinement/Coverage.lean` の `domainAlternativeReport` も、初期の領域で選ばれない選択肢を報告するので、網羅性の報告は Lean と揃う。Lean の受理の入口（`checkProgramAccepted`）は選ばれない選択肢を断らないので、処理系はこの点で Lean より狭い。.31 の探りの `c-d04`・`c-d28` が受理から E0602 に変わったのは、この扱いによる。
- 判定の木への伝え方（`TypeckOutput::narrowed` と `pipeline::compile` の第三引数、呼び出し 52 箇所）は受け入れる。コア IR に載せれば引数を足さずに済んだ。設計書へ反映するとき（02-06「判定の木への変換」の手順 1）に書く。
- 網羅を広げる単位なので、取りまとめは取り込み前の版（.31 の取り込みの後）と探りを比べた。
  - 自前の探り 15 本（[probes/](probes/) の `c-h*`）を比べた。網羅と誤って判定した形は無かった。
    - 網羅と判定しない（期待どおり）: 長さが値の引数の篩（`c-h01`）、型引数の中の篩（`c-h02`。別の理由の E0401）、record の欄の型の篩（`c-h03`）、順序を入れ替えた月の範囲（`c-h05`）、if の条件の事実（`c-h09`）、篩の無いリスト（`c-h13`）。
    - 契約を破る値が届く経路を断る: 篩付きの引数の関数を篩の無い引数の関数の位置へ渡す形（`c-h10`）、`Reference` に空のリストを入れる形（`c-h11`）、総称の恒等関数で層を足す形（`c-h12`）、月の範囲外の値で呼ぶ形（`c-h15`）。
    - 受理して実行できる: 型の別名の月（`c-h04`。`run` の出力 `2`・`1`）、`{v | false}` の `bind 1 <- n`（`c-h14`）。
    - `c-h07`・`c-h08` の関数の本体は受理する。`main` のリストの式 `[5, 6]` が長さの篩を満たさない（E0474）ので、実行までは確かめていない。この単位の golden と `r10b.32/probes/run_month.bnt` で実行を確かめた。
  - この単位の探り 24 本のうち、受理する 7 本は `run` で終了 0、残りの 17 本は `check`・`run` とも終了 2 だった。
  - 群 C・D のレビューの探り、.24〜.31・.28a・.28c の探り、計 1,221 本を比べた。終了状態が変わったのは、上の `c-d04`・`c-d28` の 2 本だけだった。
  - 反例の台本は `misses=0` である。
- Lean より狭い点として、.39 の一覧に次を載せる。型引数の中のリストのパターン（`c-h02`）、長さを持たないリストの式（`c-h07`・`c-h08`）、1024 を超える長さの篩（E0609）。
- 性能は、debug の実行ファイルで各 3 回の最小を .31 の取り込みの後と比べ、同じだった（http64 0.161→0.162、http256 0.288→0.288、classes300 0.276→0.275、range256 0.294→0.296、`wide_arms` 0.214→0.215、`nested_match` 0.070→0.070 秒）。
- `call_allocations` の繰り返しの診断の試験は 267,838,779 バイトに減った（第 10 節）。上限までの余裕は 596,677 バイトである。
- work は `scripts/check.sh --level work --base 7c9325819fa7a54a7b174620fe9213af3fab92ee --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` に 11 の `--test`（`call_allocations` を含む）を付けて実行した。spec_tally だけが上の印で落ちた（終了 1、外側の時間 332 秒、lib 1,920 件）。印を直した後に、古くなった spec_tally と `golden` を走らせ直して通った。
