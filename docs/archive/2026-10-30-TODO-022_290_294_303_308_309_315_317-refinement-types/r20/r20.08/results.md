# R20.08 連言の分解と線形の鍵

2026-11-13。基準のコミット B_WORK は `8bb291b5278ec60c841f3b807a82518c4563509e`、ブランチは `m014/r20.08`。`<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしておらず、読むだけの `git log`・`git diff`・`git status` を使った。コミットと取り込みは取りまとめが行う。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/proof/keys.rs`（新規 633 行。`#[cfg(test)]` は 185 行目から） | 署名の第9.1節の四つの関数（`conjuncts`・`of_conjuncts`・`term_linear_keys`・`pred_linear_keys`）と、その非公開の補助。完了条件の 3 件のテスト |
| `crates/benitoite/src/proof/mod.rs`（1 行を追加） | `pub mod keys;` を足した |

触ったファイルはこの 2 ファイルだけである。署名の型の欄・構成子・関数の引数と戻り値は変えていない。公開の項目は署名の第9.1節にある四つの関数だけで、署名にない公開の追加は無い。テストのための差し込み口も足していない。

## 実装の概要

- 数の数え方は `proof::term` に合わせた。入力の述語と項の節を一つ訪ねるごとに `Operation::Node` を、その仕事の直前に数える。
- `conjuncts` は `Pred.conjuncts` と同じく、`True` を落とし、`And` を左右とも葉までほどき、`Or`・`Not` などを葉として残す。葉は `proof::term::clone_pred` で複製するので、複製した節の訪問と生成も数えられる。`And` の右の部分木は明示の積み重ねへ回し、再帰しない。
- `of_conjuncts` は `Pred.ofConjuncts` と同じく、空を `True`、一つをその葉、二つ以上を右へ入れ子にした `And` にする。`True` を特別扱いせず落とさない（Lean の定義に `True` の腕が無い）。入力の `Vec` は所有権を受け取るので葉を複製せず、作った `And` の節ごとに `Operation::Element` を数える。葉が一つのときは作る節が無く、仕事は定数なので数えない。
- `term_linear_keys`・`pred_linear_keys` は、`Term.linearKeys`・`Pred.linearKeys` と同じ腕で鍵を並べる。整数は鍵を持たず、`Add`・`Neg`・`Scale` は子の鍵を、`Field`・`Measure` を含む他の項は項全体を一つの鍵にする。述語は `Eq`・`Le`・`Lt`・`And`・`Or`・`Not` だけが子の鍵を並べ、`Compare` などを含む他の述語は鍵を持たない。鍵にする項は `proof::term::clone_term` で複製し、その訪問と生成を数える。待ちへ右の子を先に積むので、取り出す順が Lean の `++` と同じ左から右になる。
- 鍵は `out` の末尾へ足し、前の内容を消さない（署名の `out: &mut Vec<Term>`）。証明書の鍵が前提・結論・追加の鍵を同じ並びへ続けて足せるようにするためである。
- 全ての `match` は構成子を明示に並べ、`_ =>` の腕を置いていない。重複は除かず、`extend_conjuncts`・`and_of_conjuncts` を呼んでから数える形にもしていない。

## 完了条件の結果

各完全名の実行では `running 1 test` と `test <名前> ... ok` も出力された。次の表は `test result` の行を写したものである。外側の時間は `/usr/bin/time -p` の `real` である。

| # | 完了条件の完全名 | 実行したコマンド | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---|---:|---:|
| 1 | `proof::keys::tests::conjuncts_match_lean` | `cargo test -p benitoite --lib -- --exact proof::keys::tests::conjuncts_match_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1593 filtered out; finished in 0.00s` | 0 | 0.10 秒 |
| 2 | `proof::keys::tests::linear_keys_keep_duplicates_in_lean_order` | `cargo test -p benitoite --lib -- --exact proof::keys::tests::linear_keys_keep_duplicates_in_lean_order` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1593 filtered out; finished in 0.00s` | 0 | 0.09 秒 |
| 3 | `proof::keys::tests::long_conjunction_is_walked_without_recursion` | `cargo test -p benitoite --lib -- --ignored --exact proof::keys::tests::long_conjunction_is_walked_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1593 filtered out; finished in 1.32s` | 0 | 1.42 秒 |
| 3' | 同じ（gc-stress、10,000 個） | `cargo test -p benitoite --lib --features gc-stress -- --ignored --exact proof::keys::tests::long_conjunction_is_walked_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1593 filtered out; finished in 0.03s` | 0 | 14.35 秒（直前の再コンパイルを含む。テスト本体は 0.03 秒） |

長いテストは 1 件である。`#[ignore = "long: 1,000,000 個の連言の分解と組み直し"]` を作るときに付け、上の二つの構成を一度ずつ走らせた。`cfg!(feature = "gc-stress")` が偽の構成では 1,000,000 個、gc-stress では 10,000 個である。どちらも上限 `u64::MAX` で走らせ、入口で止まった実行を成功としないため、分解と組み直しの両方が `Ok` を返すこと、分解の使用数が入力の節の数（`count`）以上であること、予約が 0 であること、葉の数と最初と最後の葉が期待どおりであること、組み直した連言を分解し直すと元の並びに戻ることを確かめた。

### 途中の検査

`cargo test -p benitoite --lib proof::keys` を走らせ、次の行を得た（終了 0、外側 0.10 秒）。

```text
test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 1591 filtered out; finished in 0.00s
```

### 完了条件 1 の表の行

`conjuncts_match_lean` は、Lean の `Pred.conjuncts`（`R/Conjunction.lean`）と `proof::keys::conjuncts` を、次の 13 行で比べる。行の入力は `And`・`True`・葉の組み合わせで、期待は Lean の定義から手で書いた。各行では分解の結果が期待と等しいこと、使用数が 1 以上であること、期待の葉を `of_conjuncts` で組み直してから分解すると元の並びに戻ること（Lean の `Pred.conjuncts_ofConjuncts` に当たる）を確かめる。

- `truth_is_no_leaf`（`Pred::True` → `[]`）
- `falsity_is_a_leaf`
- `eq_is_a_leaf`
- `or_is_a_leaf`
- `not_is_a_leaf`
- `true_inside_or_is_not_dropped`
- `true_inside_not_is_not_dropped`
- `leading_true_is_dropped`
- `trailing_true_is_dropped`
- `all_true_has_no_leaf`
- `right_nested_chain_keeps_order`
- `left_nested_chain_keeps_order`
- `or_and_not_stay_leaves_in_place`

同じテストの後半で、Lean の `Pred.ofConjuncts` と `proof::keys::of_conjuncts` を、空・一つ・二つ・三つ・`True` を含む並びの 5 行で比べる（`[]` → `True`、`[p]` → `p`、`[p,q]` → `And(p,q)`、`[p,q,r]` → `And(p, And(q,r))`、`[True,p]` → `And(True,p)`）。単位の完了条件が三つのテスト名だけを挙げているので、`of_conjuncts` の行は新しいテストを増やさず、この表のテストに置いた。

行ごとの Lean の宣言名は `Pred.conjuncts`・`Pred.ofConjuncts`（`R/Conjunction.lean`）であり、比べる入口は `proof::keys::conjuncts`・`proof::keys::of_conjuncts` である。証明書の例の表ではないので、`Certificate.check`・`CertificateKernel.check` の入口は無い。

### 完了条件 2 の行

`linear_keys_keep_duplicates_in_lean_order` は、Lean の `Term.linearKeys`・`Pred.linearKeys`（`R/CertificateData.lean`）と `proof::keys` の関数を、次の行で比べる。

- 項の 10 行: `integer_has_no_key`・`variable_is_a_key`・`add_lists_left_then_right`・`add_keeps_duplicate_keys`・`nested_add_keeps_lean_order`・`integer_child_is_skipped`・`neg_passes_through_to_child`・`scale_passes_through_to_child`・`field_is_one_whole_key`・`measure_is_one_whole_key`。
- 述語の 11 行: `truth_has_no_key`・`falsity_has_no_key`・`compare_has_no_key`・`eq_keeps_duplicate_terms`・`le_lists_left_then_right`・`lt_lists_left_then_right`・`and_lists_left_then_right`・`or_lists_left_then_right`・`not_passes_through_to_child`・`true_inside_and_contributes_nothing`・`nested_chain_keeps_lean_order`。
- `out` の末尾へ足す契約の 2 行（項と述語）。先に `9` を入れた `out` へ鍵を足し、前の内容が消えないことを確かめる。

重複は除かず、並びは Lean の `++` と同じ左から右である。`field_is_one_whole_key`・`measure_is_one_whole_key` は、子の鍵ではなく項全体が一つの鍵になることを確かめる。`compare_has_no_key` は、項を持つ `Compare` でも Lean の `Pred.linearKeys` では鍵を持たないことを確かめる。

### 完了条件 3 の確かめ方

`long_conjunction_is_walked_without_recursion` は、左へ入れ子にした `And` の連言（葉は `Eq(Integer(0), Integer(i))`）を作り、`conjuncts` → `of_conjuncts` → `conjuncts` の順に上限 `u64::MAX` で走らせる。`count` は 1,000,000（gc-stress では 10,000）である。

- 最初の分解の結果の長さが `count`、最初の葉が `Eq(0,0)`、最後の葉が `Eq(0,count-1)` であること。
- 分解の使用数が `count` 以上（左へ入れ子にした連言は `And` の節も訪ねるので、実際はさらに多い）で、予約が 0 であること。
- 組み直しの使用数が `count-1` 以上で、予約が 0 であること。
- 組み直した連言の分解の結果の長さと、最初と最後の葉が元と同じであること。

1,000,000 個の構成で本体が 1.32 秒、gc-stress の 10,000 個で 0.03 秒であり、Rust のスタックを使う再帰が無いことを、この二つの構成で確かめた。

## test-audit（作成時の関門の四つの問い）

問いは SKILL.md の文のまま写す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `conjuncts_match_lean`: Lean の `Pred.conjuncts`・`Pred.ofConjuncts` と同じ並び・`True` の扱い・`Or`/`Not` を葉に残すこと・`And` の入れ子の向きを守る。`conjuncts(of_conjuncts xs) = xs`（葉が `And`・`True` でないとき）という Lean の `Pred.conjuncts_ofConjuncts` の契約も守る。
   - `linear_keys_keep_duplicates_in_lean_order`: 鍵の並びが Lean の `++` と同じ左から右であり、重複を除かないこと。`Integer` が鍵を持たないこと、`Field`・`Measure` が項全体で一つの鍵になること、`Compare` が鍵を持たないこと。`out` へ追加する（前の内容を消さない）契約。
   - `long_conjunction_is_walked_without_recursion`: 長い連言を Rust のスタックの再帰なしで辿ること、および深い入力でも上限 `u64::MAX` で結果に到達し、使用数が入力の節の数以上になること。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。**
   - 分解で `True` を葉として残す、`And` をほどかずに葉にする、`Or`/`Not` の内部までほどく、`of_conjuncts` が `True` を落とす（`Pred::and` の簡約を使う）、`And` を左に入れ子にする、`conjuncts` が `extend_conjuncts` を呼んでから数える（計上が 0 になる）、鍵で重複を除く、鍵の順を右からにする、`Integer` を鍵にする、`Field`/`Measure` の子を鍵にする、`Compare` の項を鍵にする、`out` を消してから足す、連なりを再帰で辿る（1,000,000 個でスタックを使い切る）。
3. **既存のテストがその失敗を捕まえないのはなぜか。**
   - `types::refine` の既存のテストは数えない `extend_conjuncts`・`and_of_conjuncts` を確かめるが、`proof::keys` の数える関数は存在しなかった。`proof::term` のテストは節の等号・複製・大きさ・`open`・sort の検査を確かめるが、連言の分解と鍵の並びは確かめない。長い連言を `proof` の側で辿るテストも無かった。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。**
   - 要しない。テストは署名の公開の関数と、既にある `with_meter`・`NoRecord`・`StepUsage` だけを使う。テストのためだけの公開の追加、フラグ、ラッパー、注入の引数は足していない。

## 共通の指示 9 の grep

指定されたコマンドは次である。作業ディレクトリの根から当てた。

```text
$ git diff 8bb291b5278ec60c841f3b807a82518c4563509e -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
（出力なし。終了 1）
```

このコマンドが 0 行を返したのは、`keys.rs` がまだ追跡されていない新規のファイルであり、`git diff` に現れないためである（`mod.rs` の追加した 1 行はどれにも当たらない）。同じ条件を新しいファイルへ当てた出力は次である。テストのモジュールは 185 行目（`#[cfg(test)]`）から始まるので、15 行はすべてテストのモジュールの中にあり、理由を書く行は無い。

```text
$ grep -nE '\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\)' crates/benitoite/src/proof/keys.rs
268:        (result.unwrap(), usage)
276:        (result.unwrap(), usage)
285:        (result.unwrap(), usage)
294:        (result.unwrap(), usage)
399:            let (rebuilt, _) = run_of_conjuncts(row.expected.clone());
410:        assert_eq!(run_of_conjuncts(vec![p.clone()]).0, p);
412:            run_of_conjuncts(vec![p.clone(), q.clone()]).0,
413:            and(p.clone(), q.clone())
416:            run_of_conjuncts(vec![p.clone(), q.clone(), r.clone()]).0,
417:            and(p.clone(), and(q, r))
420:            run_of_conjuncts(vec![Pred::True, p.clone()]).0,
576:        result.unwrap();
583:        result.unwrap();
614:        assert_eq!(u64::try_from(leaves.len()).unwrap(), count_u64);
629:        assert_eq!(u64::try_from(again.len()).unwrap(), count_u64);
```

## 局所の検査

| 検査 | 実行したコマンド | 出力 | 終了 |
|---|---|---|---:|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 16.90s`（警告なし） | 0 |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.07s`（警告なし） | 0 |
| fmt | `cargo fmt --all -- --check` | 出力なし（最初の `--check` で差が出たため `cargo fmt --all` を一度実行し、その後に再度 `--check` を通した） | 0 |

## 計画からのずれと申し送り

- 単位の完了条件は三つのテスト名だけを挙げ、`of_conjuncts` のテスト名を含まない。`of_conjuncts` は署名にあり実装したので、テストを増やさずに `conjuncts_match_lean` の表の後半へ 5 行を置いた。
- `of_conjuncts` の計上は、作った `And` の節ごとの `Operation::Element` だけである。入力の `Vec` の要素は所有権として受け取って移すだけで、葉の一つの場合の仕事は定数である。入力の要素の読み取りも `Node` として数えるべきかは、計上の照合表（.43）で決めるのがよい。`conjuncts` が葉を `clone_pred` で写すときは、葉を葉と決める訪問と、複製の訪問・生成の両方を数える（実際にする仕事のとおり）。
- 単位の完了条件に停止の試験は無いので、`conjuncts`・`of_conjuncts`・`term_linear_keys`・`pred_linear_keys` の上限での停止を確かめるテストは足していない。各操作は `meter.work(...)?` で直前に数え、失敗したらその操作を行わずに `Err` を返す形であり、.07 の `counted_ops_stop_before_work` が計上器の停止の状態遷移を確かめている。
- 次の単位 .09 は、この単位の `conjuncts`・`of_conjuncts` と `term_linear_keys`・`pred_linear_keys` を使って `KeyTable`・`certificate_keys`・`refutation_keys` を作る。鍵の複製は `pred_linear_keys` が済ませるので、.09 は鍵の表の構築と最初の構造一致の比較（`term_eq`）を数えればよい。
- 計画からのずれは無い。作業の時間は測っていないが、見込みの 30〜45 分の範囲で終えた。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 407 秒。
- 点検: `conjuncts`・`of_conjuncts`・`term_linear_keys`・`pred_linear_keys` は Lean の `Pred.conjuncts`（`Conjunction.lean` 6 行目）・`Pred.ofConjuncts`（右へ入れ子）・`Term.linearKeys`・`Pred.linearKeys`（`CertificateData.lean` 17・23 行目）と同じ場合分けと順で、重複を除かない。積み重ねは右を先に積み、左から取り出すので Lean の `++` の順になる。各節の訪問を直前に数え、葉の複製は `proof::term` の数える関数で行う。
- 完了条件の 3 件（長いテストは `--ignored` 1.29 秒と gc-stress 0.01 秒）を取りまとめが実行し直し、各 `test result: ok. 1 passed`。
- work: `scripts/check.sh --level work --base 8bb291b5278ec60c841f3b807a82518c4563509e --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 105.10 秒。lib は `1567 passed; 0 failed; 27 ignored`。
- 申し送りの「`of_conjuncts` の入力の要素の読み取りを `Node` として数えるか」は .43 の照合表で決める（要素は所有権の移動だけで、作る `And` の節を数えている）。
