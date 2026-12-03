# R20.18 欄の関係と measured

2026-11-13。基準のコミット B_WORK は `1d5aac6c782f7237232ff91e3685bde819bc74ae`、ブランチは `m014/r20.18`。`<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしておらず、読むだけの `git log`・`git diff`・`git status` を使った。コミットと取り込みは取りまとめが行う。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/proof/builtin/field.rs`（新規） | Lean の `fieldRelation`・`floatFieldRelation`・`constructorFieldRelation`・`fieldTransfer`・`fieldCandidates`・`measuredCandidates` を、計上器を受け取る形で実装した。公開は署名の三関数（`field_relation`・`field_candidates`・`measured_candidates`）だけである |
| `crates/benitoite/src/proof/builtin/mod.rs` | `pub mod field;` とモジュールの説明を足した。`mod tests` の中に完了条件の 4 テストと、期待を作る補助の関数を足した。本番の `check_raw` と `schema::candidates` の振る舞いは変えていない |

触ったファイルはこの 2 ファイルだけである。署名の型の欄・構成子・関数の引数と戻り値は変えていない。公開の追加は無く、非公開の補助の関数・定数（`float_field_relation`、`constructor_field_relation`、`field_transfer`、`predicate_iff`、`member_name` などと `SCALAR_SORTS`・`COMPARISONS`・`FLOAT_CLASSES`・`MEASURES`）を足した。テストのための差し込み口は足していない。

## 実装の概要

- **`field_relation`（Lean の `fieldRelation`）**: `measure` が `Some(m)` なら `m` の測度の等号を返す。`None` なら sort ごとに、integer は値の等号、character は比較と符号位置の等号、string は比較・bytes の等号・characters の等号の三節、decimal・boolean・unit は比較、list・bytes・map・set は測度の等号、data は構成子の列の連言、target は真を返す。連言は Lean の `foldr` と同じ右の入れ子にし、data の構成子は渡された葉の順に辿る。
- **`float_field_relation`**: 最初の節を「IEEE の等号か両辺が NaN」にし、続く六節を class の列（finite・nan・positiveInfinity・negativeInfinity・positiveZero・negativeZero）の同値にする。同値は Lean の `predicateIff` と同じ `or (and p q) (and (not p) (not q))` である。
- **`constructor_field_relation`**: 構成子の列を右から包み、`and (predicateIff (constructorIs a c) (constructorIs b c)) ...` を渡された順に並べる。空の列では `truth` を返す。
- **`field_transfer`**: `R` を一度作り、逆向きの節のために複製する。二節は `implies (and R p) q` と `implies (and R q) p` である。
- **`field_candidates`（Lean の `fieldCandidates`）**: 引数が `[a, b, t]` で sort が scalar の 7 sort なら、6 比較の左辺と右辺の二方向に移送の二節を作る（24 候補）。`[a, b, t]` で sort が data かつ `t` が構成子の列に含まれる字面なら、その名前の移送の二節を作る。`[a, b, char, char]` で sort が string なら `charactersIn` の二節、`[a, b]` で sort が float32・float64 なら六分類の二節（12 候補）を作る。他の形は空の列を返す。
- **`measured_candidates`（Lean の `measuredCandidates`）**: `same_closed_observation` が真のときだけ、7 測度の等号を Lean の `measures` の順に返す。開いた項・観測の失敗・観測の不一致では空の列を返す。測度の部分評価が不能でも、閉じた観測が同じなら候補を作る。
- **計上**: 述語の節を一つ作るごとに `Operation::Element` を、その直前に数える。項の複製は `clone_term`、述語の複製は `clone_pred` で数える。`Pred::True` も節として数える。構成子の列の所属は、字面の byte の読取りと比較を数える。上限が尽きたら、その節を作らずに `Err(ProofStop::StepsExhausted)` を返す。段は署名に指定が無いので `schema`・`closed` と同じ `Phase::Search` で数える。

## 完了条件の結果

各完全名の実行では `running 1 test` と `test <名前> ... ok` も出力された。次の表は `test result` の行を写したものである。

| # | 完了条件の完全名 | 実行したコマンド | 出力の行 | 終了 |
|---|---|---|---|---:|
| 1 | `proof::builtin::tests::field_relation_matches_lean_order` | `cargo test -p benitoite --lib -- --exact proof::builtin::tests::field_relation_matches_lean_order` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1631 filtered out; finished in 0.00s` | 0 |
| 2 | `proof::builtin::tests::field_atom_float_and_data_are_accepted` | `cargo test -p benitoite --lib -- --exact proof::builtin::tests::field_atom_float_and_data_are_accepted` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1631 filtered out; finished in 0.01s` | 0 |
| 3 | `proof::builtin::tests::measured_requires_same_closed_observation` | `cargo test -p benitoite --lib -- --exact proof::builtin::tests::measured_requires_same_closed_observation` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1631 filtered out; finished in 0.00s` | 0 |
| 4 | `proof::builtin::tests::field_relation_stops_before_building` | `cargo test -p benitoite --lib -- --exact proof::builtin::tests::field_relation_stops_before_building` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1631 filtered out; finished in 0.03s` | 0 |

### 完了条件の表の行の一覧

- `field_relation_matches_lean_order`: Lean の `R/BuiltinSchema.lean` の `sorts` の順の 16 sort の行（integer・character・float64・float32・decimal・boolean・unit・string・list・bytes・map・set・data・target path・target host・target endpoint）。data の行は構成子 `["A", "B"]` を使い、右の入れ子と葉の順を比べる。非 data の行にも同じ構成子を渡し、Lean と同じく読まないことを確かめる。加えて、measure の 7 行（stringBytes・stringCharacters・listLength・bytesLength・mapSize・setSize・characterCode）を確かめ、sort によらず測度の等号だけを返すことを見る。
- `field_atom_float_and_data_are_accepted`: 比較の行は 7 sort（character・decimal・float64・float32・boolean・string・unit）× 6 比較（eq・ne・lt・le・gt・ge）× 2 方向（`a` と `t`、`t` と `a`）で、sort ごとに 24 候補。charactersIn の行は string の 2 候補。float の行は binary32 と binary64 のそれぞれで 6 分類 × 2 方向の 12 候補。data の行は字面の構成子 `["A", "B"]` で `t = "B"` の 2 候補、宣言された構成子 `["#5", "#7"]` で `t = "#7"` の 2 候補、`cs` に無い `t = "C"` の 0 候補。
- `measured_requires_same_closed_observation`: 同じ閉じた整数（候補 7）、違う閉じた整数（0）、開いた項（0）、種類の違う閉じた値（0）、同じ部分的な Map（7）、違う部分的な Map（0）の 6 行。
- `field_relation_stops_before_building`: 4096 個の構成子の列で、十分な上限の成功と使用数、使用数 − 1 の `StepsExhausted`、使用数ちょうどの成功、上限 0 の `StepsExhausted`、8 個の列より 4096 個の列の使用数が多いことを確かめる。

## test-audit（作成時の関門の四つの問い）

問いは SKILL.md の文のまま写す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

### `field_relation_matches_lean_order`

1. Lean の `fieldRelation` の 16 sort の形と、連言の右の入れ子・Float の七原子の順・String の二測度の順・data の構成子の葉の順・measure の分岐を守る。
2. 連言を左の入れ子にする、String の bytes と characters を入れ替える、Float の NaN の節や分類の順を変える、data の構成子を並べ替える・落とす、integer を `Compare` にする、list などの測度を取り違える、measure の分岐を無視する、といった退行で失敗する。
3. `proof::builtin` の既存のテストは候補の並びと `check_raw` を確かめるが、`fieldRelation` の 16 sort の連言の形は作らない。`proof::closed` は閉じた観測を確かめるが、欄の関係の構文は作らない。持ち主の境界は `proof::builtin::field::field_relation` である。
4. 要しない。公開の `field_relation` と既にある `with_meter` だけを使う。

### `field_atom_float_and_data_are_accepted`

1. `fieldCandidates` が Lean の `fieldTransfer` の二節だけを返すこと、float の 12 候補の分類の順、data が指定された構成子の列をそのまま関係へ渡すこと、`cs` に無い名前を受理しないことを守る。比較と charactersIn の腕も同じ移送の形であることを同時に確かめる。
2. 片方向だけを返す、前件と結論を入れ替える、分類の順を変える、data の関係を単一の構成子へ縮める、`cs` に無い名前で候補を作る、比較の左右を取り違える、charactersIn の腕を落とす、といった退行で失敗する。
3. `field_relation_matches_lean_order` は関係だけを確かめ、移送の二節は作らない。`proof::builtin` の B08〜B12 の表は `fieldAtom` の候補を含まない。持ち主の境界は `proof::builtin::field::field_candidates` である。
4. 要しない。公開の `field_candidates` と既にある `with_meter` だけを使う。

### `measured_requires_same_closed_observation`

1. `measuredCandidates` が、閉じた二項の同じ観測のときだけ 7 測度の等号を Lean の順に返し、開いた項・観測の失敗・観測の不一致では返さないことを守る。部分的な Map の観測も構造で比べる。
2. 開いた項や違う観測に候補を作る、部分的な Map を不一致とする、測度の順を変える・落とす、測度の評価の成功を条件にする、といった退行で失敗する。
3. `proof::closed` は `same_closed_observation` の真偽を確かめるが、7 測度の候補の並びは作らない。`field_relation_matches_lean_order` は measured を通さない。持ち主の境界は `proof::builtin::field::measured_candidates` である。
4. 要しない。公開の `measured_candidates` と既にある `with_meter` だけを使う。

### `field_relation_stops_before_building`

1. `field_relation` が述語の節を作る直前に計上し、上限が尽きたら述語を返さずに `StepsExhausted` で止まること、上限ちょうどでは成功すること、仕事の数が構成子の列の長さに比例することを守る。
2. 仕事を数えない、列全体を一節として数える、上限を越えて述語を返す、境界を一つ外す、といった退行で失敗する。
3. `proof::builtin::tests::candidates_stop_at_the_limit_before_building` は `compareComplement` の候補で同じ境界を確かめるが、`field_relation` の構成子の `foldr` は通さない。持ち主の境界は `proof::builtin::field::field_relation` である。
4. 要しない。公開の `field_relation` と既にある `with_meter` だけを使う。

## 局所の検査

| 検査 | 実行したコマンド | 出力・終了 |
|---|---|---|
| 途中の検査 | `cargo test -p benitoite --lib proof::builtin` | `running 10 tests`、`test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 1622 filtered out; finished in 0.03s`、終了 0 |
| ビルド | `cargo build -p benitoite --all-targets` | `Finished dev profile [unoptimized + debuginfo] target(s) in 17.93s`、終了 0 |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | 一度、`field.rs` の `if` の入れ子が `collapsible_if`、sort の `_` の腕が `wildcard_enum_match_arm` に当たった。補助の関数へ分け、全構成子を並べた後の実行は `Finished dev profile [unoptimized + debuginfo] target(s) in 0.14s`、終了 0 |
| 整形 | `cargo fmt --all -- --check` | 最初は差分があり、`cargo fmt --all` で直した後の実行は出力なし、終了 0 |

20 分を超えたコマンドは無い。この単位の完了条件に「長いテスト」の指定は無い。`scripts/check.sh --level work` は取りまとめが行うので、この単位では実行していない。

## 共通の指示の 9 の grep

`git diff 1d5aac6c782f7237232ff91e3685bde819bc74ae -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'` の出力は 78 行である。全行を写す。

```text
+        or(and(left.clone(), right.clone()), and(not(left), not(right)))
+        let equality = compare(sort, Comparison::Eq, left.clone(), right.clone());
+                    constructor_is(left.clone(), constructor),
+                    constructor_is(right.clone(), constructor),
+                compare(Sort::Character, Comparison::Eq, left.clone(), right.clone()),
+                    measure_term(Measure::CharacterCode, left.clone()),
+                    measure_term(Measure::CharacterCode, right.clone()),
+                compare(Sort::String, Comparison::Eq, left.clone(), right.clone()),
+                        measure_term(Measure::StringBytes, left.clone()),
+                        measure_term(Measure::StringBytes, right.clone()),
+                        measure_term(Measure::StringCharacters, left.clone()),
+                        measure_term(Measure::StringCharacters, right.clone()),
+                compare(sort.clone(), Comparison::Eq, left.clone(), right.clone())
+            implies(and(relation.clone(), first.clone()), second.clone()),
+            implies(and(relation.clone(), second.clone()), first.clone()),
+                Pred::Eq(left.clone(), right.clone()),
+                    compare(Sort::Character, Comparison::Eq, left.clone(), right.clone()),
+                        measure_term(Measure::CharacterCode, left.clone()),
+                        measure_term(Measure::CharacterCode, right.clone()),
+                compare(Sort::Decimal, Comparison::Eq, left.clone(), right.clone()),
+                compare(Sort::Boolean, Comparison::Eq, left.clone(), right.clone()),
+                compare(Sort::Unit, Comparison::Eq, left.clone(), right.clone()),
+                    compare(Sort::String, Comparison::Eq, left.clone(), right.clone()),
+                            measure_term(Measure::StringBytes, left.clone()),
+                            measure_term(Measure::StringBytes, right.clone()),
+                            measure_term(Measure::StringCharacters, left.clone()),
+                            measure_term(Measure::StringCharacters, right.clone()),
+                    measure_term(Measure::ListLength, left.clone()),
+                    measure_term(Measure::ListLength, right.clone()),
+                    measure_term(Measure::BytesLength, left.clone()),
+                    measure_term(Measure::BytesLength, right.clone()),
+                    measure_term(Measure::MapSize, left.clone()),
+                    measure_term(Measure::MapSize, right.clone()),
+                    measure_term(Measure::SetSize, left.clone()),
+                    measure_term(Measure::SetSize, right.clone()),
+            let actual = run_field_relation(&sort, &constructors, None, &left, &right).unwrap();
+                measure_term(measure.clone(), left.clone()),
+                measure_term(measure.clone(), right.clone()),
+                Some(measure.clone()),
+            .unwrap();
+                    sort.clone(),
+                    comparison.clone(),
+                    left.clone(),
+                    third.clone(),
+                    sort.clone(),
+                    comparison.clone(),
+                    right.clone(),
+                    third.clone(),
+                    sort.clone(),
+                    comparison.clone(),
+                    third.clone(),
+                    left.clone(),
+                    sort.clone(),
+                    comparison.clone(),
+                    third.clone(),
+                    right.clone(),
+                run_field_candidates(&sort, &[], &[left.clone(), right.clone(), third.clone()])
+                    .unwrap();
+        let first = characters_in(left.clone(), 'a', 'z');
+        let second = characters_in(right.clone(), 'a', 'z');
+            &[left.clone(), right.clone(), character('a'), character('z')],
+        .unwrap();
+            let actual = run_field_candidates(&sort, &[], &[left.clone(), right.clone()]).unwrap();
+        let first = constructor_is(left.clone(), &constructors[1]);
+        let second = constructor_is(right.clone(), &constructors[1]);
+            &[left.clone(), right.clone(), text("B")],
+        .unwrap();
+        let first = constructor_is(left.clone(), &constructors[1]);
+        let second = constructor_is(right.clone(), &constructors[1]);
+            &[left.clone(), right.clone(), text("#7")],
+        .unwrap();
+            run_field_candidates(&Sort::Data, &constructors, &[left, right, text("C")]).unwrap();
+                partial_map.clone(),
+                partial_map.clone(),
+            let actual = run_measured_candidates(&left, &right).unwrap();
+                    measure_term(measure.clone(), left.clone()),
+                    measure_term(measure, right.clone()),
+            used.checked_sub(1).unwrap(),
```

78 行はすべて `builtin/mod.rs` の `#[cfg(test)] mod tests` の中である。

`field.rs` は新規で未追跡なので、上の `git diff` の出力に含まれない。取り込みで追跡された後に同じ条件で現れる 6 行を、`grep -nE '(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))' crates/benitoite/src/proof/builtin/field.rs` で確かめた。

```text
479:        sort: sort.clone(),
480:        op: op.clone(),
494:    Ok(Term::Measure(measure.clone(), Box::new(argument)))
519:        constructor: constructor.clone(),
533:        width: width.clone(),
534:        class: class.clone(),
```

テストのモジュールの外の行はこの 6 行だけである。どれも `Sort`・`Comparison`・`Measure`・`ConName`・`FloatWidth`・`FloatClass` の複製である。いずれも固定幅の enum か、`Arc` を共有する O(1) の複製であり、signatures.md 第1.3節が導出の `clone` を禁じる可変長の型（`WideInt`・`Linear`・`LinearStep`・`EqNode`・`BuiltinLemma`・`PreparedLeaf`・`RefutationNode`・`CertificateNode`・`CertificateTree`・`NnfNode`・`NnfArena`・`KeyTable` と `Term`・`Pred`）に含まれない。値の項と述語の複製は `clone_term`・`clone_pred` で数えており、この 6 行は数えない。

## 計画からのずれと申し送り

- **`check_raw` の接続**: この単位では `check_raw` を `field` へ接続していない。`schema::candidates` は `FieldAtom` と `Measured` に引き続き空の列を返し、それらの葉は受理されない。完了条件 `field_atom_float_and_data_are_accepted` は、`check_raw` が後で構造一致に使う移送の二節を `field_candidates` の境界で確かめる。`checkRaw` の `fieldAtom`・`measured` の腕は単位 .19 の受け持ちであり、.18 の完了条件へ後の単位の機能を入れないためにこの形にした。
- **署名**: signatures.md 第14.2節の三関数のシグネチャは変えていない。`floatFieldRelation`・`constructorFieldRelation`・`fieldTransfer` は Lean の定義に対応する非公開の補助であり、公開の追加は無い。
- **計上の細部**: 述語の節は `Pred::True` も含めて作る直前に `Operation::Element` を数える。関係の逆向きの節と `predicateIff` の二つ目の連言は `clone_pred` で複製し、その仕事を数える。構成子の所属は、字面の byte の読取りと比較を数える。段は署名に指定が無いので `Phase::Search` で数える（`schema`・`closed` と同じ）。
- **構成子の名前の比較**: `ConName::from_text` は正規の `#<n>` を宣言された名前にするので、字面だけの名前と宣言された名前は一致しない。`names_equal` はその場合に byte を読まずに偽を返す。両方が字面だけのときは byte ごとに数え、両方が宣言された名前のときは束縛の番号を `CompareWord` で比べる。
- **テストの範囲**: `field_atom_float_and_data_are_accepted` は名前の二つの行に加えて、比較の 7 sort と charactersIn の行も同じ移送の形として確かめる。`fieldCandidates` の全腕を一つの表にしたためであり、完了条件の名前は変えていない。
- **長いテスト**: 完了条件に「長いテスト」の指定は無い。`field_relation_stops_before_building` の構成子は 4096 個で、実行は 0.03 秒であり、`#[ignore]` は付けていない。
- **文書との食い違い**: units.md の当該の節・signatures.md 第14.2節・Lean の `FieldRelationSyntax.lean`・`BuiltinSchema.lean` の `fieldTransfer`・`fieldCandidates`・`measuredCandidates` は、この実装の範囲で一致している。写しと文書の食い違いは見つからなかった。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 501 秒。
- 点検: 欄の関係・移送・`fieldCandidates`・`measuredCandidates` を、Lean の `FieldRelationSyntax.lean`・`BuiltinSchema.lean` と同じ右の入れ子と葉の順で、節を作る直前に数えて作る。`check_raw` への接続は .19（`FieldAtom`・`Measured` の葉はまだ受理しない。Lean より狭い側）。テストの外の `clone` 6 行は固定幅の enum と `ConName`（`Arc` の共有）だけ。
- 完了条件の 4 件を取りまとめが実行し直し、各 `test result: ok. 1 passed`。
- work: `scripts/check.sh --level work --base 1d5aac6c782f7237232ff91e3685bde819bc74ae --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 106.07 秒。lib は `1603 passed; 0 failed; 29 ignored`。
