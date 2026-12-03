# R20.09 鍵の表と証明書の鍵

2026-11-13。基準のコミット B_WORK は `2bb33d7d1656dc0ce5ed3bf2ee876e611951dde3`、ブランチは `m014/r20.09`。`<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしておらず、読むだけの `git log`・`git diff`・`git status` を使った。コミットと取り込みは取りまとめが行う。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/proof/keys.rs`（`#[cfg(test)]` は 450 行目から） | 署名の第9.2節の `KeyTable`・`KeyTable::from_keys`・`len`・`get`・`lookup`、`certificate_keys`、`refutation_keys` と、その非公開の補助（`walk_keys`・`CertificateKeyTask`・`checked_stop`）。完了条件の 3 件のテスト |

触ったファイルはこの 1 ファイルだけである。署名の型の欄・構成子・関数の引数と戻り値は変えていない。ただし、`KeyTable` に署名に無い公開の `is_empty` を 1 つ足した（clippy の `len_without_is_empty` を避けるため。下の「計画からのずれ」に書く）。テストのための差し込み口は本番に足していない。

## 実装の概要

- `KeyTable` は署名のとおり `keys: Vec<Term>` と `index: HashMap<u64, Vec<u32>>` を持つ。`index` の候補は `keys` へ足した順（位置の昇順）に並ぶ。
- `from_keys` は鍵を一つ取るごとに `proof::term::term_hash` で hash を数え、`keys` の位置と `index` の候補の位置を `Operation::Element` として、その仕事の直前に数える。鍵の数が `u32` に収まらなければ `ProofStop::Malformed` で断る。表は結果として残るので、鍵の後始末の予約は持たない。
- `lookup` は問い合わせの hash を数え、同じ hash の候補だけを位置の昇順に読む。候補を一つ読むごとに `Operation::Node` を数え、同一性は `proof::term::term_eq` の構造の一致で確かめる。hash の一致だけで位置を返さず、最初の構造一致を返す。候補の位置が範囲外なら、表が壊れているので `ProofStop::Malformed` を返す。
- `certificate_keys` は Lean の `Certificate.keys` と同じく、前提の `pred_linear_keys`、結論の `pred_linear_keys`、`Certificate.extraKeys` の順につなぐ。重複は除かない。証明書の根が無ければ `Malformed(MissingRoot)`、節の番号が範囲外なら `Malformed(CrossReferenceOutOfRange)` で断る。
- `refutation_keys` は反証の根から `Refutation.keys` の順（consume・derive・discardTodo・discardFact は次へ、cases・split は左右、builtin は葉の述語の鍵の後に次へ、close は鍵なし）に `out` の末尾へ足す。
- 証明書・反証の訪問は再帰せず、`CertificateKeyTask` の `Vec` を積み重ねとして使う。右の子を先に、左の子を後に積むので、Lean の `++` と同じ左から右の順になる。`Substitute` は `p.open t`、`p.open u`、子の順に処理する。
- 計上の停止を `CheckFailure` へ写す `checked_stop` を置いた。署名の第7節が「`Stopped(Malformed)` は作らない」と定めるので、`ProofStop::Malformed` は `Malformed(KeyOutOfRange)` へ写す（大きさが `u32` を超える鍵の表など、通常の入力では届かない経路）。`StepsExhausted` と `CoefficientRepresentation` は `Stopped` のまま返す。
- `match` は構成子を全て明示し、`_ =>` の腕を置いていない。

## 完了条件の結果

各完全名の実行では `running 1 test` と `test <名前> ... ok` も出力された。次の表は `test result` の行を写したものである。外側の時間は `/usr/bin/time -p` の `real` である。

| # | 完了条件の完全名 | 実行したコマンド | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---|---:|---:|
| 1 | `proof::keys::tests::key_index_is_first_structural_match` | `cargo test -p benitoite --lib -- --exact proof::keys::tests::key_index_is_first_structural_match` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 0.00s` | 0 | 0.10 秒 |
| 2 | `proof::keys::tests::hash_collision_is_not_identity` | `cargo test -p benitoite --lib -- --exact proof::keys::tests::hash_collision_is_not_identity` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 0.00s` | 0 | 0.08 秒 |
| 3 | `proof::keys::tests::certificate_keys_match_lean_concatenation_order` | `cargo test -p benitoite --lib -- --exact proof::keys::tests::certificate_keys_match_lean_concatenation_order` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1596 filtered out; finished in 0.00s` | 0 | 0.08 秒 |

長いテストの指定はこの単位には無い。既存の `proof::keys::tests::long_conjunction_is_walked_without_recursion` は変えていない。

### 途中の検査

`cargo test -p benitoite --lib proof::keys` を走らせ、次の行を得た（終了 0、外側 0.10 秒）。

```text
test result: ok. 5 passed; 0 failed; 1 ignored; 0 measured; 1591 filtered out; finished in 0.00s
```

### 完了条件 1 の内容

`key_index_is_first_structural_match` は、`KeyTable::from_keys` で鍵 `[Integer(1), Var(0), Integer(1), Var(0), Var(1)]` の表を作り、次を確かめる。

- `len` が 5、`get(0)` から `get(4)` が入力の並び、`get(5)` が `None` であること。
- 構築と引きが仕事を数えていること（使用数が 1 以上）。
- 重複した `Var(0)` が位置 1 と 3 にあり、引きが最初の 1 を返すこと（`Integer(1)` は 0、`Var(1)` は 4）。
- 未登録の `Integer(2)`・`Var(2)`・`Add(Var(0), Var(1))` が `None` であること。
- 等しいが別に作った `Var(0)` が、構造の一致で同じ位置 1 を返すこと。
- 重複だけの表 `[Var(0), Var(0), Var(1)]` でも、`Var(0)` が最初の 0、`Var(1)` が 2 を返すこと（最後の一致を返さない）。

### 完了条件 2 の内容（衝突の試験について）

`hash_collision_is_not_identity` は、まず構造が等しい鍵 `[Var(0), Var(0)]` の表で、同じ hash の束に二つの位置（0 と 1）があることと、引きが最初の 0 を返すことを確かめる。次に、試験の中で `term_hash` を比べて、`Var(0)` と `Integer(7)` の hash が等しくないことを確かめてから、この二つの項を持つ表を作り、それぞれの位置（`Var(0)` は 1、`Integer(7)` は 0）を引く。

そのうえで、64 ビットの FNV-1a の実際の衝突は試験の中の探索では見つからないので、衝突した場合に `lookup` が見る束（同じ hash の下に、等しくない項が先、等しい項が後ろ）を、このモジュールの非公開の `index` を直接書き換えて作る。この表で `Var(0)` を引くと、hash だけを見て 0 を返す実装は 0 を返し、構造の一致で確かめる実装は 1 を返す。未登録の `Integer(7)` と `Integer(9)` は `None` である。本番に試験のための差し込み口は足しておらず、公開の範囲も広げていない。この作り方は単位の「束へ入る項の組は、試験の中で hash の値を比べて探して使う」の「実際の衝突を探索する」部分とは違う。下の「計画からのずれ」に書く。

### 完了条件 3 の内容（表の行）

`certificate_keys_match_lean_concatenation_order` は、`R/CertificateKernelExamples.lean` の証明書を平らな木にして、`Certificate.keys` の三つの `++` の順を比べる。行ごとの Lean の宣言名と比べる入口は次のとおりである。どの行も `proof::keys::certificate_keys`（Lean の `Certificate.keys`）を比べ、その入口は `Certificate.check` 又は `CertificateKernel.check` の上層が使う。

| 行 | Lean の宣言名 | 比べる入口 | 期待した鍵の列 | `Refutation.keys` |
|---|---|---|---|---|
| `twice` | `CertificateKernelExamples.twice` | `Certificate.keys`（`CertificateKernel.check` の上層） | `[v0, v0]`（前提 `[v0]` ++ 結論 `[v0]` ++ 追加 `[]`） | 根 `R4`、`[]` |
| `negativeLength` | `CertificateKernelExamples.negativeLength` | `Certificate.keys`（`CertificateKernel.check` の上層） | `[len, len]`（前提 `[len]` ++ 結論 `[]` ++ `Builtin` の葉 `[len]`） | 根 `R6`、`[len]` |
| `replacing` | `CertificateKernelExamples.replacing` | `Certificate.keys`（`Certificate.check` の上層） | `[v0, v1, v0, v0, v1, v1, v0, v0, v1, v1]`（前提 `[v0, v1, v0, v0]` ++ 結論 `[v1, v1]` ++ `(p.open v0)` の `[v0, v0]` ++ `(p.open v1)` の `[v1, v1]` ++ 子 `[]`） | 無し |

ここで `v0` は `Var(Bound(0))`、`v1` は `Var(Bound(1))`、`len` は `Measure(ListLength, v0)` である。各行では、表の長さ、全ての位置の鍵、重複を含む各鍵の最初の一致（`lookup`）、未登録の `Integer(12345)` が `None` であること、予約が 0 であることを確かめる。反証の根がある行では、`refutation_keys` の出力も上の `Refutation.keys` の列と比べる。

## test-audit（作成時の関門の四つの問い）

問いは SKILL.md の文のまま写す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `key_index_is_first_structural_match`: `KeyTable` の構築・長さ・位置の引きと、`keyIndex` の「構造が一致する最初の位置を返し、未登録の項は `None`」という契約。重複した鍵の束でも最後の一致を返さないこと。
   - `hash_collision_is_not_identity`: 鍵の同一性が hash ではなく構造の一致で決まること（O072 が名指しする契約）。hash の一致だけで候補を返さないこと。
   - `certificate_keys_match_lean_concatenation_order`: `Certificate.keys` の前提・結論・追加の鍵の順と重複の保存、`Refutation.keys` の左右と `Builtin` の順が Lean の `++` と同じであること。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。**
   - `key_index_is_first_structural_match`: 引きが最後の一致を返す、hash が同じ候補を全部同じ項とみなす、位置の対応を逆にする、`len` や `get` の範囲を誤る、未登録の項がある位置を返す。
   - `hash_collision_is_not_identity`: 引きが hash の一致だけで位置を返す（模擬した衝突の束で 0 を返す）、同じ hash の束の二番目の位置を最初と取り違える、範囲外の位置を読む。
   - `certificate_keys_match_lean_concatenation_order`: 前提と結論の順を入れ替える、`extraKeys` を前提の前に置く、`Cases`・`Split` の左右を入れ替える、`Builtin` の葉の鍵を次より後ろに置く、`Substitute` の `p.open t` と `p.open u` の順を入れ替える、重複を除く。
3. **既存のテストがその失敗を捕まえないのはなぜか。**
   - `proof::term` のテストは `term_eq`・`term_hash`・`clone_term` の個々の仕事を確かめるが、鍵の表の構築と引きは確かめない。`types::refine` の数えない版にも鍵の表は無い。`proof::certificate` のテストは木の規則を確かめるが、`Certificate.keys`・`Refutation.keys` の並びは確かめない。`R/CertificateKernelExamples.lean` の証明書を Rust の平らな木にして鍵の順を比べるテストは無かった。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。**
   - 要しない。テストは署名の公開の関数と、既にある `with_meter`・`NoRecord`・`StepUsage`、`CertificateTree::from_parts` だけを使う。`hash_collision_is_not_identity` は同じモジュールの非公開の `index` を読むが、本番の公開の範囲・フラグ・ラッパー・注入の引数は足していない。`is_empty` はテストのためではなく clippy の `len_without_is_empty` のためであり、`len` の対の O(1) の読み出しである。

## 共通の指示 9 の grep

指定されたコマンドは次である。作業ディレクトリの根から当てた。B_WORK は `2bb33d7d1656dc0ce5ed3bf2ee876e611951dde3` である。

```text
$ git diff 2bb33d7d1656dc0ce5ed3bf2ee876e611951dde3 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+        (result.unwrap(), usage)
+        (result.unwrap(), usage)
+        (result.unwrap(), usage)
+        (result.unwrap(), usage)
+        (result.unwrap(), usage)
+        (result.unwrap(), usage)
+        result.unwrap().unwrap()
+            let (rebuilt, _) = run_of_conjuncts(row.expected.clone());
+        assert_eq!(run_of_conjuncts(vec![p.clone()]).0, p);
+            run_of_conjuncts(vec![p.clone(), q.clone()]).0,
+            and(p.clone(), q.clone())
+            run_of_conjuncts(vec![p.clone(), q.clone(), r.clone()]).0,
+            and(p.clone(), and(q, r))
+            run_of_conjuncts(vec![Pred::True, p.clone()]).0,
+        result.unwrap();
+        result.unwrap();
+            assert_eq!(table.get(u32::try_from(index).unwrap()), Some(key));
+        let (duplicates, _) = run_table(vec![a.clone(), a.clone()]);
+        let hash_a = hash_a.unwrap();
+        let (table, _) = run_table(vec![b.clone(), a.clone()]);
+        assert_ne!(hash_a, hash_b.unwrap(), "この二つの項の hash は違う");
+                premise: lt(length.clone(), int(0)),
+                expected: vec![length.clone(), length.clone()],
+                refutation: Some((RefIx(6), vec![length.clone()])),
+            let table = table.unwrap();
+                u32::try_from(row.expected.len()).unwrap(),
+                let position = u32::try_from(index).unwrap();
+                let first = row.expected.iter().position(|other| other == key).unwrap();
+                    Some(u32::try_from(first).unwrap()),
+                assert_eq!(keys.unwrap(), expected, "{}: Refutation.keys", row.name);
```

`grep -n '#\[cfg(test)\]' crates/benitoite/src/proof/keys.rs` は `450:#[cfg(test)]` を返した。上の行は全て 450 行目より後ろ（テストのモジュールの中）にある。テストのモジュールの外の行は無いので、理由を書く行は無い。

## 局所の検査

| 検査 | 実行したコマンド | 出力 | 終了 | 外側の時間 |
|---|---|---|---:|---:|
| ビルド | `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.08s`（警告なし） | 0 | 0.14 秒 |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.16s`（警告なし） | 0 | 0.24 秒 |
| fmt | `cargo fmt --all -- --check` | 出力なし（途中の `--check` で差が出たため `cargo fmt --all` を一度実行し、その後に再度 `--check` を通した） | 0 | — |

## 計画からのずれと申し送り

- **署名に無い公開の `is_empty` を足した。** `KeyTable` は公開の `len` を持つため、clippy の `len_without_is_empty` が `-D warnings` で失敗する。`#[allow]` は AGENTS.md の表に無い箇所には書けないので、`len` の対の `is_empty`（O(1) の読み出し）を足した。署名の変更ではないが、公開の範囲が 1 つ増えるので取りまとめの確認を要する。R20.05 の `NnfArena` が同じ理由で `is_empty` を足した前例（signatures.md 第10.2節の注記）に合わせた。
- **`hash_collision_is_not_identity` は実際の 64 ビット衝突を探索していない。** FNV-1a の 64 ビットの衝突は、同じ長さの二つの byte 列では起こらず（最初に違う byte 以降の状態が一致しない）、違う長さでも試験の中で見つけるには約 2^32 の探索を要する。そこで、試験の中で `term_hash` の値を比べて二つの項の hash が違うことを確かめたうえで、衝突した場合に `lookup` が見る束を非公開の `index` で直接作った。本番の差し込み口は足していない。この作り方は単位の「束へ入る項の組は、試験の中で hash の値を比べて探して使う」の「実際の衝突を探す」部分と違う。実際の衝突の対を用意するか、この模擬で足りるかは取りまとめの判断を仰ぐ。模擬で足りるなら、単位の文のこの部分を「衝突した場合の束を作る」に直すのがよい。
- **計上の付け方を .43 の照合表で確かめてほしい。** `from_keys` は鍵ごとに「`keys` の位置」と「`index` の候補の位置」の 2 つの `Element` を数える。`lookup` は候補を一つ読むごとに `Node` を数え、その後に `term_eq` の仕事を数える。`refutation_keys`・`certificate_keys` は証明書・反証の節を一つ訪ねるごとに `Node` を数える。`.08` の申し送りは「.09 は鍵の表の構築と最初の構造一致の比較（`term_eq`）を数えればよい」としていたが、候補の読みと位置の生成も実際の仕事として数えた。過少計上より安全側である。
- **`checked_stop` の写しを .43・.24 で確かめてほしい。** 署名の第7節の「`Stopped(Malformed)` は作らない」に従い、`ProofStop::Malformed` を `Malformed(KeyOutOfRange)` へ写した。通常の大きさでは届かない経路（鍵の数が `u32` を超える、項の位置の数が `u64` を超えるなど）だけである。より適切な `Malformation` があれば .24 で決めるのがよい。
- **次の単位 .10 への申し送り。** `KeyTable` の `keys` は非公開のまま、`get` と `lookup` で読む。`linearize` は最初の一致の番号を使うので、重複した鍵の後ろの位置は引かれず、係数 0 になる（checker-cases.md の記法と同じ）。
- 計画からのずれは上の 2 点（`is_empty` と衝突の模擬）だけである。見込みの 30〜45 分の範囲で終えた。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 658 秒。
- 点検: `lookup` は同じ hash の候補を位置の昇順に構造の一致（`term_eq`）で確かめ、最初の一致を返す。等しい項は同じ hash を持つので、これは Lean の `keyIndex`（鍵の表の全体での最初の構造一致）と同じ結果になる。`certificate_keys` は Lean の `Certificate.keys` の順（前提・結論・`extraKeys`）、`refutation_keys` は `Refutation.keys` の順で、重複を除かない。`ProofStop::Malformed` は `Malformed(KeyOutOfRange)` に写し、`Stopped(Malformed)` を作らない（拒否を格上げしない）。
- ずれの受け入れ: `KeyTable::is_empty` を署名に足した。衝突のテストは、64 ビットの hash の実際の衝突を探索で見つけられないので、テストのモジュールから非公開の `index` に衝突した束を作って確かめた（本番の差し込み口は無い）。
- 完了条件の 3 件を取りまとめが実行し直し、各 `test result: ok. 1 passed`。
- work: `scripts/check.sh --level work --base 2bb33d7d1656dc0ce5ed3bf2ee876e611951dde3 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 103.37 秒。lib は `1570 passed; 0 failed; 27 ignored`。
