# R20.17 登録済みの論理補題の候補（B08〜B12）

2026-11-13。基準のコミット B_WORK は `676d3d4614f415c10c0ca3da01521d3db3cd2081`、ブランチは `m014/r20.17`。`<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしておらず、読むだけの `git log`・`git diff`・`git status` を使った。コミットと取り込みは取りまとめが行う。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/proof/builtin/schema.rs` | Lean の `BuiltinSchema.candidates` のうち B08〜B12（`sameObservation`・`scalarOrder`・`characterCodeRange`・`characterCompare`・`floatCompareClass`）の候補を、引数の複製・項の比較・節の生成を数えながら Lean と同じ順と形で作る腕を足した。十の補題（B03〜B12）の候補を作り、`closed`・`lengthNonnegative`・`fieldAtom`・`measured` は空の列を返す |
| `crates/benitoite/src/proof/builtin/mod.rs`（`mod tests` の中だけ） | 完了条件の 2 件のテストと、その期待を作る補助の関数を足した。本番のコードは変えていない |

触ったファイルはこの 2 ファイルだけである。署名の型の欄・構成子・関数の引数と戻り値は変えていない。公開の追加は無く、非公開の補助の関数・定数・型（`observation_atom`、`scalar_order` などと `ScalarRule`）を足した。テストのための差し込み口は足していない。

## 実装の概要

- **B08 `sameObservation`（16 候補）**: Lean の `sorts` の順に、integer・character・float64・float32・decimal・boolean・unit・string・list・bytes・map・set・data・target path・target host・target endpoint の観測の原子の含意を作る。引数の二項は `proof::term::term_eq`（Lean の `termEq`）で比べ、構造が等しくないときは空の列を返す。data の原子は Lean と同じく `Pred::ConstructorIs { value, constructor: ConName::empty() }` であり、宣言された構成子の名前で代えない（J-R20-1 の決定）。
- **B09 `scalarOrder`（30 候補）**: Lean の `orderedScalarSorts`（character・decimal・float64・float32）に `scalarRules` の 6 規則（eqSymm・eqTrans・ltTrans・leTrans・ltLe・leLt）を、`equalityScalarSorts`（boolean・string・unit）に `equalityRules` の 2 規則（eqSymm・eqTrans）を、Lean と同じ順に並べる。
- **B10 `characterCodeRange`（1 候補）**: `0 ≤ characterCode(t) ≤ 1114111` かつ、代理対の範囲（55296〜57343）の外にあることを 1 候補で返す。
- **B11 `characterCompare`（6 候補）**: Lean の `comparisons`（eq・ne・lt・le・gt・ge）の順に、`compare character o a b` と `comparisonInteger o (characterCode a) (characterCode b)` の同値を 2 方向の含意の連言で返す。整数側の比較は生の項ではなく **`characterCode` の measure の項**を比べる（Lean の `comparisonInteger o (.measure .characterCode a) (.measure .characterCode b)`）。
- **B12 `floatCompareClass`（12 候補）**: Lean の `[binary32, binary64]` と `classes`（finite・nan・positiveInfinity・negativeInfinity・positiveZero・negativeZero）の順に、`floatPartition` の連言と類ごとの含意を返す。NaN の類では eq・lt・le・gt・ge の否定を、正のゼロは `floatZero w true`（負のゼロのビット列）との等号を、負のゼロは `floatZero w false`（正のゼロのビット列）との等号を使う。Float の比較に反射則は足していない。
- **計上**: 候補に引数の項が現れるたびに `proof::term::clone_term` で複製し、項と述語の節を一つ作るごとに `Operation::Element` を、その仕事の直前に数える。字面の複製は `ReadByte` を数える。上限が尽きたら節を作らずに `Err(ProofStop::StepsExhausted)` を返す。段は署名に指定が無いので `Phase::Search` で数える（`proof::closed` と同じ扱い）。
- `unwrap`・`expect`・添字・`as` の数値変換・`todo!()`・`unsafe` は本番のコードで使っていない。テストのモジュールの中だけで `unwrap`・`.clone()` を使っている。

## 完了条件の結果

各完全名の実行では `running 1 test` と `test <名前> ... ok` も出力された。次の表は `test result` の行を写したものである。

| # | 完了条件の完全名 | 実行したコマンド | 出力の行 | 終了 |
|---|---|---|---|---:|
| 1 | `proof::builtin::tests::candidates_b08_to_b12_match_lean_registry` | `cargo test -p benitoite --lib -- --exact proof::builtin::tests::candidates_b08_to_b12_match_lean_registry` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 0.01s` | 0 |
| 2 | `proof::builtin::tests::data_observation_atom_matches_lean` | `cargo test -p benitoite --lib -- --exact proof::builtin::tests::data_observation_atom_matches_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1627 filtered out; finished in 0.00s` | 0 |

### 完了条件の表の行の一覧

- `candidates_b08_to_b12_match_lean_registry`: Lean の `R/BuiltinLogicExamples.lean` の `samples`・`registry` の B08〜B12 の 5 行。行は B08 `sameObservation`（registry 16）・B09 `scalarOrder`（30）・B10 `characterCodeRange`（1）・B11 `characterCompare`（6）・B12 `floatCompareClass`（12）。Lean の `registry_100` の長さの列 `[1,1,7,2,22,1,1,16,30,1,6,12]` の B08〜B12 の部分と、候補の数・位置ごとの形を比べる。候補を一つずつ `check_raw` に通して受理されること、`falsity` に差し替えた葉が拒否されることを確かめる。加えて、構造の等しくない二項（`var(0)` と `var(1)`）には `sameObservation` の候補が空であることを確かめる（Lean の `if termEq a b`）。比べる入口は `proof::builtin::check_raw`（Lean の `PreparedLeaf.checkRaw`）。証明書全体の `Certificate.check` はこの段に無いため通さない（raw の葉だけを比べる）。
- `data_observation_atom_matches_lean`: `sameObservation` の 16 候補のうち、構成子の判定を含む行が 0 起点の 12 番目（Lean の `sorts` の 13 番目、`.data`）だけであること、その行が `implies (constructorIs a "") (constructorIs b "")` の形であること、両側の名前が `ConName::empty()`（空）であることを確かめる。data の行を除く退行と、空の名前を宣言された構成子の名前に代える退行を捕まえる。

## test-audit（作成時の関門の四つの問い）

問いは SKILL.md の文のまま写す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

### `candidates_b08_to_b12_match_lean_registry`

1. Lean の `samples`・`registry` の B08〜B12 の 5 行について、候補の数・並び・形が Lean と同じであること、各候補の葉が受理され、`falsity` の葉が拒否されること、構造の等しくない `sameObservation` に候補を作らないことを守る。
2. `sameObservation` の 16 sort を減らす・並べ替える・data の行を除く、`scalarOrder` の sort や規則の順を入れ替える・ltLe と leLt を取り違える、`characterCodeRange` の上限・代理対の端点・向きを変える、`characterCompare` で整数側に生の項を使う（measure を落とす）・比較の順を変える・両方向の含意の左右を逆にする、`floatCompareClass` の幅・類の順を変える・NaN に反射則を足す・正のゼロと負のゼロの比較の相手を入れ替える、といった退行で失敗する。
3. `proof::builtin` は前の単位で B03〜B07 と閉じた葉・長さの葉だけを確かめており、B08〜B12 の候補も `sameObservation` の引数の比較も通さない。`proof::closed` のテストは `pred_eq` による候補の照合を行わない。持ち主の境界は `proof::builtin::schema::candidates` と `proof::builtin::check_raw` である。
4. 要しない。公開の `candidates`・`check_raw` と既にある `with_meter`・`term_eq` だけを使う。

### `data_observation_atom_matches_lean`

1. `sameObservation` の data の行が、Lean と同じ 0 起点 12 番目の位置にあり、空の名前 `ConName::empty()` の `constructorIs` の原子であることを守る（J-R20-1 の決定）。
2. data の行を除く、空の名前を宣言された構成子の名前（`from_text("#0")` など）に代える、data の行を別の位置へ移す、`constructorIs` を別の述語に代える、といった退行で失敗する。
3. `candidates_b08_to_b12_match_lean_registry` は全 16 行の形を比べるが、data の行の名前が空であることと、その行が 12 番目だけであることを名指しでは確かめない。`proof::builtin` の他のテストは data の行を通さない。持ち主の境界は `proof::builtin::schema::candidates`。
4. 要しない。公開の `candidates` と既にある `with_meter` だけを使う。

## 局所の検査

| 検査 | 実行したコマンド | 出力・終了 |
|---|---|---|
| 途中の検査 | `cargo test -p benitoite --lib proof::builtin` | `running 6 tests`、`test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1622 filtered out; finished in 0.01s`、終了 0 |
| ビルド | `cargo build -p benitoite --all-targets` | `Finished dev profile [unoptimized + debuginfo] target(s) in 0.09s`、終了 0 |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | 一度、テストの補助 `collect_constructors` の `_ =>` が `wildcard_enum_match_arm` に当たったので、`Pred` の全構成子を並べた後の実行は出力なし、`Finished dev profile [unoptimized + debuginfo] target(s) in 0.14s`、終了 0 |
| 整形 | `cargo fmt --all -- --check` | 出力なし、終了 0（作業の途中で `cargo fmt --all` を実行済み） |
| lib 全件（回帰の確認） | `cargo test -p benitoite --lib` | `test result: ok. 1599 passed; 0 failed; 29 ignored; 0 measured; 0 filtered out; finished in 84.58s`、終了 0 |

20 分を超えたコマンドは無い。この単位の完了条件に「長いテスト」の指定は無い。

## 共通の指示の 9 の grep

`git diff 676d3d4614f415c10c0ca3da01521d3db3cd2081 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'` の出力は 72 行である。全行を写す。

```text
+            Sort::Integer => Pred::Eq(value.clone(), int(0)),
+                value.clone(),
+                value.clone(),
+                value.clone(),
+                value.clone(),
+            Sort::Boolean => compare(Sort::Boolean, Comparison::Eq, value.clone(), boolean(false)),
+            Sort::Unit => compare(Sort::Unit, Comparison::Eq, value.clone(), Term::Unit),
+            Sort::String => compare(Sort::String, Comparison::Eq, value.clone(), text("")),
+            Sort::List => le(int(0), measure_term(Measure::ListLength, value.clone())),
+            Sort::Bytes => le(int(0), measure_term(Measure::BytesLength, value.clone())),
+            Sort::Map => le(int(0), measure_term(Measure::MapSize, value.clone())),
+            Sort::Set => le(int(0), measure_term(Measure::SetSize, value.clone())),
+                value: value.clone(),
+                value: value.clone(),
+                compare(sort.clone(), first_op, a.clone(), b.clone()),
+                compare(sort.clone(), second_op, b.clone(), c.clone()),
+            compare(sort.clone(), conclusion_op, a.clone(), c.clone()),
+                compare(sort.clone(), Comparison::Eq, a.clone(), b.clone()),
+                compare(sort.clone(), Comparison::Eq, b.clone(), a.clone()),
+                compare(sort.clone(), Comparison::Eq, a.clone(), b.clone()),
+                compare(sort.clone(), Comparison::Eq, b.clone(), a.clone()),
+        let code = measure_term(Measure::CharacterCode, term.clone());
+            le(int(0), code.clone()),
+                le(code.clone(), int(1_114_111)),
+                    Pred::Lt(code.clone(), int(55_296)),
+            Comparison::Eq => Pred::Eq(a.clone(), b.clone()),
+            Comparison::Ne => not(Pred::Eq(a.clone(), b.clone())),
+            Comparison::Lt => Pred::Lt(a.clone(), b.clone()),
+            Comparison::Le => Pred::Le(a.clone(), b.clone()),
+            Comparison::Gt => Pred::Lt(b.clone(), a.clone()),
+            Comparison::Ge => Pred::Le(b.clone(), a.clone()),
+            let first_code = measure_term(Measure::CharacterCode, a.clone());
+            let second_code = measure_term(Measure::CharacterCode, b.clone());
+                    compare(Sort::Character, op.clone(), a.clone(), b.clone()),
+                    expected_comparison_integer(op.clone(), &first_code, &second_code),
+                    expected_comparison_integer(op.clone(), &first_code, &second_code),
+                    compare(Sort::Character, op, a.clone(), b.clone()),
+            width: width.clone(),
+            class: class.clone(),
+            value: value.clone(),
+                or(or(finite.clone(), nan.clone()), positive.clone()),
+                negative.clone(),
+                    finite.clone(),
+                    or(or(nan.clone(), positive.clone()), negative.clone()),
+                    not(and(nan.clone(), or(positive.clone(), negative.clone()))),
+                    not(compare(sort.clone(), Comparison::Eq, a.clone(), b.clone())),
+                        not(compare(sort.clone(), Comparison::Lt, a.clone(), b.clone())),
+                            not(compare(sort.clone(), Comparison::Le, a.clone(), b.clone())),
+                                not(compare(sort.clone(), Comparison::Gt, a.clone(), b.clone())),
+                                not(compare(sort, Comparison::Ge, a.clone(), b.clone())),
+                    compare(sort.clone(), Comparison::Gt, a.clone(), b.clone()),
+                    not(compare(sort, Comparison::Le, a.clone(), b.clone())),
+                    compare(sort.clone(), Comparison::Lt, a.clone(), b.clone()),
+                    not(compare(sort, Comparison::Ge, a.clone(), b.clone())),
+                            a.clone(),
+                            a.clone(),
+            Pred::ConstructorIs { constructor, .. } => out.push(constructor.clone()),
+                vec![a.clone(), b.clone()],
+                vec![a.clone(), b.clone(), c.clone()],
+                vec![a.clone()],
+                vec![a.clone(), b.clone()],
+                vec![a.clone(), b.clone()],
+            let actual = run_candidates(&lemma, &arguments).unwrap();
+                    candidate.clone(),
+                    lemma.clone(),
+                    arguments.clone(),
+        let unequal = run_candidates(&BuiltinLemma::SameObservation, &[var(0), var(1)]).unwrap();
+            run_candidates(&BuiltinLemma::SameObservation, &[a.clone(), b.clone()]).unwrap();
+                value: a.clone(),
+                value: b.clone(),
+        width: width.clone(),
+        class: class.clone(),
```

テストのモジュールの外の行は、最後の 2 行だけである。

```text
+        width: width.clone(),
+        class: class.clone(),
```

- どちらも `schema.rs` の `float_class_atom` が `Pred::FloatClass` の欄に入れる `FloatWidth`・`FloatClass` の複製である。どちらも固定幅の enum で複製は O(1) であり、signatures.md 第1.3節の可変長の型（`WideInt`・`Linear`・`LinearStep`・`EqNode`・`BuiltinLemma`・`PreparedLeaf`・`RefutationNode`・`CertificateNode`・`CertificateTree`・`NnfNode`・`NnfArena`・`KeyTable` と `Term`・`Pred`）に含まれない。値の項の `clone` は `clone_term` で数えており、この複製は数えない。

残りの 70 行はすべて `builtin/mod.rs` の `#[cfg(test)] mod tests` の中であり、期待値の構築とテストの準備に使うものである。

## 計画からのずれと申し送り

- **署名**: signatures.md 第14.1節の `candidates` のシグネチャは変えていない。追加は非公開の補助（`observation_atom`・`scalar_order`・`character_code_range`・`character_compare`・`float_compare_class` と、項・述語を作る小さな関数、`ScalarRule` 型と定数の表）だけである。
- **`characterCompare` の整数側**: Lean の `characterCompare` は `comparisonInteger` に `measure .characterCode a` と `measure .characterCode b` を渡す。生の項 `a`・`b` を渡す実装は Lean の候補と一致しないので、measure の項を作って渡した。テストの期待も同じ形にした。
- **`sameObservation` の参照付きの腕**: この単位は候補だけを作る。`check_raw` の `sameObservation` の参照付きの腕（Lean の `[i]` の枝で、事実 `Φ[i]` が先行する原子であることを読む）は .19 の範囲なので実装していない。参照がある葉は従来どおり一般の腕で拒否する（受理を広げない側）。
- **`fieldAtom`・`measured`**: .18 の範囲なので、引き続き空の列を返す。
- **段**: signatures.md に段の引数が無いので、B08〜B12 の候補も `Phase::Search` で数える（前の単位の B03〜B07 と同じ）。
- **`ConName` の表示**: `data` の原子は `ConName::empty()` で作り、字面は空である。`ConName::from_text("")` も同じ字面になるが、単位の指定どおり `empty()` を使った。
- **テストの位置**: 共通の指示の 8 と単位の「触るファイル」に従い、`builtin/mod.rs` の既存の `#[cfg(test)] mod tests` に置いた。新しいテスト用のファイル・公開の入口は足していない。
- 文書と写しの食い違いは見つからなかった。`units.md` の節・signatures.md 第14.1節・Lean の `BuiltinSchema.candidates`・`ScalarLogic.lean` の `orderedScalarSorts`・`equalityScalarSorts`・`scalarSorts`・`BuiltinLogicExamples.lean` の `samples`・`registry` は、この実装の範囲で一致している。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 608 秒。
- 点検: B08〜B12 の候補は Lean の `BuiltinSchema.candidates` と同じ順で、data の行は空の名前 `ConName::empty()` の原子を含む。`characterCompare` の整数側は Lean と同じく `measure .characterCode` の項を渡す。Float の比較に反射則を足していない。参照付きの `sameObservation` の腕はまだ受理しない（Lean より狭い側。.19）。
- 完了条件の 2 件を取りまとめが実行し直し、各 `test result: ok. 1 passed`。`proof::builtin` は `6 passed`。
- work: `scripts/check.sh --level work --base 676d3d4614f415c10c0ca3da01521d3db3cd2081 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 106.59 秒。lib は `1599 passed; 0 failed; 29 ignored`。
