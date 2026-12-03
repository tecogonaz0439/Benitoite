# R20 群 E のレビュー所見 1・2・3・5 の処置の結果

## 基準

- 基準のコミット（B_WORK）: `84906e35a`（ブランチ `m014/r20-e-fix`）。
- 対象: [RV-R20.E](../../reviews/RV-R20.E.md) の所見 1・2・3・5。所見 4（鍵の幅）は取りまとめの指示により扱っていない。
- 変えたファイル:
  - `crates/benitoite/src/proof/search/mod.rs`
  - `crates/benitoite/src/proof/search/atoms.rs`
- 変えたファイルの SHA-256:
  - `search/mod.rs`: `e91650f79f783672d62eae73c080b8dab294e70bdf8b9a6e87e950eca36fd9bb`
  - `search/atoms.rs`: `ea0bd49fc3b317815f797455e2f18311e26f4283dc679a4e5a87bbd6ad9de6b0`
- 公開の型の欄・構成子・関数の引数と戻り値は変えていない。変えたのは探索の非公開の契機、補助の関数、テストである。探索は検査器を呼ばず、作った証明書を検査器が受理する形を保っている。

## 所見ごとの処置

### 所見 1（選言を展開する前の試行が `closeAtom` を試さない）

- `run` の `NnfNode::Or` の第一の試行で、定数の矛盾の次に `close_atom` を呼ぶ。事実に正負の原子の対があれば、選言を `Cases` で展開せずに `CloseAtom` で枝を閉じる。
- `discard_trial` は、事実へ足した位置について `close_constant_fact_at` の次に `close_atom_at` を呼ぶ。`close_atom_at` は足した位置と、それより前の反対の符号の原子だけを `pred_eq` で比べる。既に読んだ事実どうしの対は読み直さない。走査の一歩ごとに `Operation::Node` を数える。
- 足した行: `proof::search::tests::unrelated_disequalities_with_atom_contradiction_are_not_expanded`。無関係な `≠` 10 個と `member(p, ⊤) ∧ ¬member(p, ⊤)` の連言を、矛盾が選言の前にある行と後にある行の二つで確かめる。どちらも `Cases` 0 で閉じ、証明書は検査器が受理する。
- 直す前は、矛盾が選言の前にある行で `Cases` が 1023 になった（最初の行で失敗したため、後の行の `Cases` は観測していない。同じ展開をする）。直した後は二行とも `Cases` 0 で、使用数は前の行 2,089、後の行 2,322 である。

### 所見 2（`is_applied` の走査を数えない）

- `Apply::is_applied` の `applied` の反復の頭で `meter.work(PHASE, Operation::Node)?` を呼ぶ。`Consume` を飛ばす反復、補題の種類が違う反復、引数の数が違う反復も一つの仕事として数える。
- 足した行: `proof::search::tests::applied_leaf_scan_is_counted`。同じ B03 の葉の前に `Consume` を 1024 個置き、走査の `Operation::Node` が 1024 回増えることを確かめる。直す前は `Consume` 0 個のとき 155、1024 個のとき 155 で差が無く、直した後は 156 と 1,180 で差が 1,024 である。
- 表で引く形には変えていない。走査の反復を数える形にした。

### 所見 3（一つの等号の literal から `eqSymm` を使えない）

- `collect_triggers` に `Trigger::ScalarEqSymm` を足した。正の `compare eq` の literal 一つから、`scalarOrder` の候補を持つ 7 sort（Character・Decimal・Float64・Float32・Boolean・String・Unit）の対称の葉を作る。
- 葉の引数は `[a, b, b]` とした。候補は `builtin::schema::candidates` の `ScalarOrder` から選び、`a == b` と `b == a` の両方を含む候補だけを試す。引数 `[a, b, b]` では、この二つを含むのは `eqSymm` だけである（`eqTrans` の結論は `a == b` になる）。候補を作り直さず、登録済みの候補の範囲で選んでいる。
- 足した行: `proof::search::tests::string_equality_is_symmetric`。String の `x == y ⊢ y == x` と `x == y ∧ ¬(y == x) ⊢ false` の二行を、検査器の `CertificateKernel.check` の入口で受理する。証明書に B09 の葉があることを確かめる。直す前はどちらも `Open` で、直した後はどちらも閉じ、使用数は 4,854 と 4,915 である。
- 整数の等号は `scalarOrder` の候補に無いため、この処置の対象外である。

### 所見 5（前件が枝の事実に無い含意の葉を足す）

- 契機を集めるときに、補題の前件になる原子の符号を確かめる形にした。
  - Character の比較（B11）は正の literal だけを契機にする。否定の `compare` は B05 の契機であり、B11 の前件 `a == b` は事実に無い。
  - Boolean の等号（B04）、`charactersIn` の対（B06）、`constructorIs` の対（B07）も正の literal だけを契機にする。
  - Float の分類（B12）は正の分類の原子だけを契機にする。比較だけの契機は作らない。B12 の候補の前件は分類の原子であり、分類の原子が事実に無い枝では前件が満たされない。`Trigger::FloatCompareClass` の分類を必須にし、`float_candidate` から比較だけの腕を除いた。
- `CompareComplement`（B05）は否定の `compare` を前件にするので、これまでどおり否定の literal を契機にする。`MeasureNonnegative`（B03）・`CharacterCodeRange`（B10）は線形式の鍵の契機であり、含意の前件を要求しないため変えていない。
- 足した行: `proof::search::tests::implication_leaves_require_their_antecedents`。Character の `¬(a == b) ∧ ¬(a != b)` は B05 の葉と `closeAtom` で閉じ、Float64 の `x < y` だけの枝は開いた枝として止まる。どちらも使用数が既定の上限 `DEFAULT_PROOF_STEPS`（100,000）より少ないことを確かめる。Character の行は検査器が証明書を受理することも確かめる。
- 直す前は、Character が 476,719 使用数で閉じ、Float64 が 188,774 使用数で `Open` になり、どちらも既定の上限 100,000 を超えた（レビューの測定では、どちらも上限 100,000 で `StepsExhausted` になった）。直した後は Character が 620 で閉じ、Float64 が 67 で `Open` になる。

### 所見 4（扱っていない）

鍵の幅と `derive` の節を作る時期は、取りまとめが方式を決めて別の単位で行う。この処置では `SearchKeys` の幅、`derive`、署名の第16節を変えていない。

## 使用数の前後

| 行 | 直す前 | 直した後 |
|---|---:|---:|
| Character `¬(a == b) ∧ ¬(a != b)` | 476,719（既定 100,000 を超える） | 620 |
| Float64 `x < y` だけ | 188,774（既定 100,000 を超える） | 67 |
| 原子の矛盾が選言の前の `Cases` | 1023 | 0（使用数 2,089） |
| 原子の矛盾が選言の後の `Cases` | 同じ展開をする（観測は最初の行で停止） | 0（使用数 2,322） |
| `is_applied` の走査の `Node`（`Consume` 0 個 / 1024 個） | 155 / 155 | 156 / 1,180 |
| String の等号の対称（2 行） | どちらも `Open` | 4,854 / 4,915 で閉じる |

## 直す前の確認

リポジトリの外の一時ディレクトリに HEAD のソースを写し、新しいテストだけを足して実行した。作業ディレクトリのソースは変えていない。

```text
$ cargo test -p benitoite --lib proof::search
test result: FAILED. 14 passed; 4 failed; 1 ignored; 0 measured; 1651 filtered out; finished in 0.08s
```

失敗の行:

```text
applied_leaf_scan_is_counted:
走査の Node が足りない: Consume 0 個のとき 155、1024 個のとき 155

string_equality_is_symmetric:
探索が閉じなかった: Open(Candidate { keys: [], reason: UnconstrainedAtom })

unrelated_disequalities_with_atom_contradiction_are_not_expanded:
assertion `left == right` failed: 矛盾が選言の前: 選言を展開した Cases の数
  left: 1023
 right: 0

implication_leaves_require_their_antecedents:
Character: 結果は閉じた・使用数 476719（上限 100000）、Float64: 結果 Open(Candidate { keys: [], reason: UnconstrainedAtom })・使用数 188774（上限 100000）
```

既存の 14 件はこの状態でも通り、新しい 4 件だけが意図した理由で落ちた。

## 直した後の検査

### 探索と証明書の受理

```text
$ cargo test -p benitoite --lib proof::search
test result: ok. 18 passed; 0 failed; 1 ignored; 0 measured; 1651 filtered out; finished in 0.01s

$ cargo test -p benitoite --lib proof::
test result: ok. 95 passed; 0 failed; 7 ignored; 0 measured; 1568 filtered out; finished in 0.21s
```

探索の閉じた行は、既存の行も足した行も `assert_checked` を通し、`check_certificate` が受理することを確かめている。足した行のうち証明書を作るのは、原子の矛盾の 2 行、String の等号の 2 行、Character の含意の 1 行である。Float64 の含意の行は `Open` で、`is_applied` の行は探索の入口を通らず `apply_leaf` を直接呼ぶ試験なので、どちらも証明書を作らない。

### 長いテスト

```text
$ cargo test -p benitoite --lib proof::search -- --ignored
test proof::search::tests::long_premise_list_is_searched_without_recursion ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1669 filtered out; finished in 7.26s

$ cargo test -p benitoite --lib proof::search --features gc-stress -- --ignored
test proof::search::tests::long_premise_list_is_searched_without_recursion ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1669 filtered out; finished in 0.09s
```

gc-stress の構成ではクレートの再ビルドに 38.20 秒かかった。長いテストの前提の数は `cfg!(feature = "gc-stress")` で 10,000 に下げる既存の形を変えていない。

### ビルド・lint・整形

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.14s

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.59s

$ cargo fmt --all -- --check
（出力なし。終了状態 0）
```

### 使用数の測定

直した後の使用数は、テストに一時的な出力を入れて測り、その後にファイルを復元した。復元後の SHA-256 は上の値と一致し、復元後に新しい 4 件を個別に実行してすべて `test result: ok. 1 passed` だった。

```text
scan nodes: without=156, with=1180
Character: used=620; Float64: used=67 open=true
矛盾が選言の前: used=2089 reserved=0
矛盾が選言の後: used=2322 reserved=0
string equality: used=4854
string equality: used=4915
```

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `unrelated_disequalities_with_atom_contradiction_are_not_expanded` は、O020 の「選言を展開する前に既知の連言の矛盾を試す」を原子の矛盾で守る。矛盾を選言の前に置く行は第一の試行の `closeAtom`、後に置く行は捨てる試行の足した位置の `closeAtom` を確かめる。
   - `applied_leaf_scan_is_counted` は、signatures.md 第1.3節の規則 1（各基本操作の直前に数える）を `is_applied` の走査で守る。`Consume` を飛ばす反復も一つの仕事として数える契約である。
   - `string_equality_is_symmetric` は、一つの等号の literal から B09 の `eqSymm` を使い、String の等号の向きを入れ替えた証明書を検査器が受理することを守る。
   - `implication_leaves_require_their_antecedents` は、補題の葉を前件が枝の事実にあるときだけ足す契約を守る。既定の上限の下で、閉じる問い合わせが閉じ、開いた問い合わせが `Unknown` ではなく `Open` になることを確かめる。

2. **どんな現実的な退行があれば、そのテストは失敗するのか。**
   - 第一の試行の `closeAtom` を外す、又は捨てる試行で足した位置の `closeAtom` を外すと、`Cases` が 1023 になる。
   - `is_applied` の反復の計上を外すと、`Consume` 0 個と 1024 個の `Node` の数が等しくなる。
   - `ScalarEqSymm` の契機を外すと、String の等号の二行が `Open` になる。
   - Character の否定の比較を B11 の契機にする、又は比較だけの B12 の契機を戻すと、使用数が 476,719・188,774 に増え、既定の上限で `StepsExhausted` になる。

3. **既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。**
   既存の探索のテストは、定数の矛盾と、無関係な `≠` に定数の矛盾を組み合わせた形だけを扱う。原子の矛盾を選言の前に置く行、`is_applied` の走査の `Node` を直接観測する行、一つの等号から `eqSymm` を使う行、否定の Character の比較だけの枝、Float64 の比較だけの枝は無い。したがって、この四つの契約は既存のどのテストも通らない。似た契約の行は、それぞれの表の形のテストの行として足した。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。**
   要さない。`apply_leaf` と `drive_to_leaf` は既にテストのモジュールが使っており、`Wrapper` は探索の本番の型をそのまま読む。公開の範囲を広げていない。`is_applied` のテストは `apply_leaf` をそのまま呼び、テストのためだけの分岐や引数を足していない。

## 作業末の grep

```text
$ git diff 84906e35a -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+                sort: sort.clone(),
+                and(contradiction.clone(), disequalities.clone()),
+                    .expect("葉の計上")
+                    .expect("B03 の葉が足されない");
+                    .expect("葉の計上");
+                branch.leave(base, meter).expect("枝の後始末");
+        let forward = compare(Sort::String, Comparison::Eq, x.clone(), y.clone());
+            (vec![forward.clone()], backward.clone()),
+            a.clone(),
+            b.clone(),
```

テストのモジュールの外の行は `sort.clone()` の 1 行だけである。`Sort` は `Term`・`Pred` など計上の対象の型の一覧に無く、`Target(scope::Kind)` を含めて固定の大きさの複製なので、`Operation::Element` を足す対象にしない。他の行はすべて `#[cfg(test)] mod tests` の中である。

## 計画からのずれと申し送り

- `Trigger::FloatCompareClass` を分類の原子を必須にする形に変え、`float_candidate` から比較だけの腕を除いた。これは所見 5 の処置であり、署名の公開の型は変えていない。
- 所見 5 の処置は、レビューが挙げた B11 と B12 だけでなく、B04・B06・B07 の否定の literal も契機から外す。表の「契機」が前件として事実にあるときだけ葉を足す規則を、同じ形の含意を持つ補題に揃えたものである。
- 所見 4（鍵の幅と `derive` の節を作る時期）は、取りまとめの指示により扱っていない。群 F の依頼の前に、`SearchKeys` の幅と `derive` の節の作り方を決める必要が残る。
- `applied_leaf_scan_is_counted` は、テストの中で `Wrapper::Consume` を 1024 個並べて走査の計上を観測する。本番の探索がその形の積み重ねを作るかには依存せず、`is_applied` の計上の契約だけを確かめる。

## 取りまとめの検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 927 秒（基準は群 E を取り込んだ後の `82f56509c` の上の本レビューの記録）。取りまとめが R20.28・.29 を取り込んだ san_benito を合わせて（`164d79a51`、衝突なし）から検査した。
- `proof::` は `104 passed; 7 ignored`、`proof::search` の長いテストは通常 7.35 秒・gc-stress 0.08 秒で通過。
- work: `scripts/check.sh --level work --base 164d79a51f9448f4d1eb2cf018db8aab5271343a --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 136.81 秒。lib は `1648 passed; 0 failed; 31 ignored`。

## 処置その2（2026-11-13）

### 基準

- 基準のコミット: `fcf056b57`（ブランチ `m014/r20-e-fix`）。
- 対象: [RV-R20.E](../../reviews/RV-R20.E.md) の「処置の確認（2026-11-13）」の所見 12〜16 と、本レビューの所見 6〜10。
- 変えたファイル:
  - `crates/benitoite/src/proof/search/mod.rs`
  - `crates/benitoite/src/proof/search/atoms.rs`
  - `../signatures.md`（第1.3節の規則4の文）
  - `../units.md`（R20.43 の付表に載せる対象）
  - `../r20.27/results.md`（ずれ3の説明）
- 公開の署名・型の欄・構成子・関数の引数と戻り値は変えていない。探索は検査器を呼ばず、作った証明書を検査器が受理する形を保っている。
- 所見4（鍵の幅）は取りまとめの指示により扱っていない（単位 R20.29a）。所見5 の残り（B06・B12 の閉じる場面と閉じた偽の比較の速い経路）は所見12・14 の処置で扱った。

### 所見ごとの処置

#### 所見12（B06 と B12 の否定の literal）

- B06 `charactersSubset` は、前件の原子が正で後件の原子が否定の literal の対だけを契機にした。対の向きは `first` を前件にする。両方が正の対は契機にしない。
- B12 `floatCompareClass` は、分類の否定の literal もその分類の候補（`floatPartition` を含む）を足す契機にした。分類と比較の対は、分類の値が比較の左辺にあるときだけ作る。比較だけの契機は作らないままである。
- 足した行: `proof::search::tests::characters_subset_and_float_partition_close` の四行（B06 の結論、B06 の否定の後件、B12 の分類の分割、B12 の分類の否定と等号）。B06 の二行は 296・343 で閉じ、B12 の二行は 1,826・732,715 で閉じた。四行とも `assert_checked` を通る。
- 直す前は、B06 の二行と B12 の分類の分割が `Open` だった。B12 の分類の否定と等号は `Open`（391,332）だった（処置その1 の前は上限 10,000,000 で 2,678,131）。

#### 所見13（一つの等号から B09 の葉を足し続ける）

- 結論が既に正の事実にある B09 の葉と、`a == a` を結論にする葉を足さないようにした（`useful_b09_conclusion`）。
- 対称の契機は、枝に `b == a` の原子（どちらの符号でも）が現れるときだけ作るようにした（`has_swapped_eq`）。対称の葉が足されるのは、その原子の否定が事実にあるときになる。
- `is_applied` の同一を、引数の比較でなく葉の述語の構造の一致で決めるようにした。`[a, b, b]` と `[a, b, a]` の `eqSymm` は同じ述語として扱う。
- 足した行: `proof::search::tests::equality_does_not_expand_open_branches` の三行（String の `x == y`、String の `x == y ∧ y == z`、Character の `x == y`）。どれも既定の上限の下で `Open` になり、使用数は 83・2,317・7,441 である。所見3 の対称（`x == y ⊢ y == x`）は `string_equality_is_symmetric` のまま閉じている。

#### 所見14（閉じた偽の比較の速い経路）

- `collect_triggers` で閉じた述語の契機を最初に置いた。
- 閉じて偽の正の literal には `Not(atom)` の葉を足すようにした（`Trigger::Closed { fact, negated }`）。枝の正の原子と `closeAtom` の対になる。
- 足した行: `proof::search::tests::closed_false_literals_close_before_other_leaves` の三行（閉じて偽の正の literal、閉じて真の負の literal、`¬('c' == 'c')` と `¬(x <char 'b') ∧ 'c' == 'c'`）。使用数は 187・165・400 で、どれも既定の上限より少ない。
- 直す前は、閉じて偽の正の literal の行が `Open`、速い閉鎖の行が上限 100,000 で `StepsExhausted`（レビューの測定では 102,566）だった。

#### 所見15（試行の原子の比較が事実の数に比例する）

- 探索の本体で原子を事実へ移すたびに `close_atom_at` を呼び、矛盾が現れた時点で枝を閉じるようにした。これにより、選言の第一の試行と枝の葉の `close_atom` は要らなくなったので外した。
- 捨てる試行の比較を述語の構造の索引で定数にする案は、レビューの「急がないなら .43 の付表に載せる」に従い、この処置では行っていない。`../units.md` の R20.43 の付表に、探索の積み重ね（`frames`・`pending`・試行の `steps`）の計上とあわせて載せる。
- 足した行: `proof::search::tests::disjunction_trials_do_not_rescan_atom_pairs`。一致しない正の `member` 80 個と負の `member` 80 個、右の枝に `member` を足しながら次の選言へ進む形を 80 個並べ、開いた枝で止まる問い合わせである。使用数は 395,154 で、直す前は 2,687,864 だった（同じ機械・同じテストの構成で測った）。
- 原子を事実へ移すたびに調べる費用は、事実の数に比例する。捨てる試行の索引は .43 で扱う。

#### 所見16（コメントが計画の文書と無い見出しを引く）

- `mod.rs` の `//!` と第一の試行のコメントの「設計書 01-12「Refutation」」を、実在する「篩を含むコア計算の形式化」に直した。
- `atoms.rs` の `is_applied` の「signatures.md 第1.3節の規則1」を「設計書 01-12「篩の係数と基本操作の計上」」に直した。
- 探索のソースに作業 ID（R20.nn）と計画の文書の参照が残っていないことを `git grep` で確かめた（0 行）。

#### 前回の所見6（閉じた偽の正の literal）

所見14 と同じ処置である。閉じて偽の正の literal に `Not(p)` の葉を足し、既定の上限の下で閉じる行を `closed_false_literals_close_before_other_leaves` に置いた。

#### 前回の所見7（比較の向きが逆の場合の説明）

- 分類と比較の対は、分類の値が比較の左辺にあるときだけ作るようにした。値が右辺にある比較は、Lean の `floatClass` の候補の原子 `compare(値, …)` と一致しないので対にしない。`float_candidate` も左辺が値でなければ `None` を返す。
- `../r20.27/results.md` のずれ3の説明を、今の実装（比較だけの契機を作らない、対は左辺だけ、分類の否定の literal も契機にする）に直した。

#### 前回の所見8（積み重ねの要素の予約）

- `../signatures.md` 第1.3節の規則4の文を、`create` と予約を使うのは証明書の節と探索の取り消しの記録（`Cleanup::RollbackEntry`）だけに直した。探索の積み重ね（`frames`・`pending`・試行の `steps`）は `Operation::Node`・`Operation::Element` の生成で数え、個別の予約を持たない。
- `../units.md` の R20.43 の付表に、探索の積み重ねの計上を載せる対象として足した。実装の変更は要らない（レビューの「前者が変更が小さい」に従った）。

#### 前回の所見9（変異を捕まえないテストの行）

- `atom_contradiction_closes` を表にし、正・負の順と負・正の順の二行にした。
- `unrelated_disequalities_are_not_expanded` を表にし、定数の矛盾が選言の後にある行と前にある行の二行にした。
- `disjunction_branches_close_by_different_rules` を足した（左の枝が `closeAtom`、右の枝が `closeLinear` で閉じる選言）。
- 鍵の幅の行は所見4 のとおり群 F（R20.29a）で扱う。

#### 前回の所見10（コメント）

所見16 と同じ変更で直した。探索のソースに「Refutation」と計画の文書の参照は残っていない。

### 使用数の前後

#### 所見12・14・15

「処置その1 の前」はレビューの `164d79a51` での測定、「直す前」はこの処置の基準 `fcf056b57` での測定である。

| 行 | 処置その1 の前 | 直す前（`fcf056b57`） | 直した後 |
|---|---:|---:|---:|
| B06 `charactersIn(s,'b','c') ⊢ charactersIn(s,'a','z')` | 298（閉じる） | `Open`（102） | 296（閉じる） |
| B06 `charactersIn(s,'b','c') ∧ ¬charactersIn(s,'a','z') ⊢ false` | 343（閉じる） | `Open` | 343（閉じる） |
| B12 `⊢ finite ∨ nan ∨ +∞ ∨ −∞` | 9,193（閉じる） | `Open`（268） | 1,826（閉じる） |
| B12 `¬finite ∧ ¬+∞ ∧ ¬−∞ ∧ x == y ⊢ false` | 2,678,131（上限 10,000,000 で閉じる） | `Open`（391,332） | 732,715（閉じる） |
| 閉じて偽の正の literal `'b' <char 'a'` | `Open` | `Open` | 187（閉じる） |
| 速い閉鎖 `¬('c' == 'c') ⊢ ¬(x <char 'b') ∧ 'c' == 'c'` | 2,561（閉じる） | `StepsExhausted`（102,566） | 400（閉じる） |
| 選言 80 個の試行（n = k = 80） | 測っていない | 2,687,864 | 395,154（`Open`） |

B06 の二行目は、処置その1 の前は 343 で閉じていた。直す前の版では `Open` になった（レビューの測定）。B12 の二行目は、処置その1 の前の 2,678,131 より少ない。選言 80 個の行は、レビューの n = k の表とは別の構成（右の枝に `member` を足しながら次の選言へ進む形）で測った。

#### 所見13（直す前は処置その1 の前の `164d79a51`。レビューの測定）

| 行 | 直す前 | 直した後 |
|---|---:|---:|
| String の `x == y ⊢ false` | 68 | 83 |
| String の `x == y ∧ y == z ⊢ false` | 1,927 | 2,317 |
| Character の `x == y ⊢ false` | 6,899 | 7,441 |

どれも `Open` で、使用数は処置その1 の前と同じ程度に戻った。直す前（`fcf056b57`）の手元の測定では、String の `x == y` が 380,832 でテストの上限 10,000 を超えた。

### 足した行

- `proof::search::tests::atom_contradiction_closes`: 正・負、負・正の二行。
- `proof::search::tests::unrelated_disequalities_are_not_expanded`: 矛盾が後、矛盾が前の二行。
- `proof::search::tests::disjunction_branches_close_by_different_rules`: 左が `closeAtom`、右が `closeLinear` の一行。
- `proof::search::tests::characters_subset_and_float_partition_close`: B06 の二行と B12 の二行。
- `proof::search::tests::closed_false_literals_close_before_other_leaves`: 三行。
- `proof::search::tests::equality_does_not_expand_open_branches`: 三行。
- `proof::search::tests::disjunction_trials_do_not_rescan_atom_pairs`: 一行。
- `proof::search::tests::string_equality_is_symmetric` は既存の行をそのまま残した（対称は閉じたまま）。

### 直す前の確認

リポジトリの外の一時ディレクトリに `git archive HEAD` を写し、新しいテストのモジュールだけを足して実行した。作業ディレクトリのソースは変えていない。直す前の版では、意図した四つのテストだけが落ちた。

```text
$ cargo test -p benitoite --lib proof::search
test result: FAILED. 22 passed; 4 failed; 1 ignored; 0 measured; 1657 filtered out; finished in 0.19s
```

失敗したテスト:

```text
closed_false_literals_close_before_other_leaves:
探索が閉じなかった: Open(Candidate { keys: [], reason: UnconstrainedAtom })

characters_subset_and_float_partition_close:
探索が閉じなかった: Open(Candidate { keys: [], reason: UnconstrainedAtom })

equality_does_not_expand_open_branches:
String の x == y: 使用数 380832 が 10000 以上

disjunction_trials_do_not_rescan_atom_pairs:
使用数 2687864 が 1,000,000 以上
```

### 直した後の検査

```text
$ cargo test -p benitoite --lib proof::
test result: ok. 109 passed; 0 failed; 7 ignored; 0 measured; 1568 filtered out; finished in 0.23s

$ cargo test -p benitoite --lib proof::search
test result: ok. 30 passed; 0 failed; 1 ignored; 0 measured; 1657 filtered out; finished in 0.03s

$ cargo test -p benitoite --lib proof::search -- --ignored
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1683 filtered out; finished in 16.56s

$ cargo test -p benitoite --lib proof::search --features gc-stress -- --ignored
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1683 filtered out; finished in 0.09s

$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.86s

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.71s

$ cargo fmt --all -- --check
（出力なし。終了状態 0）

$ cargo test -p benitoite --lib
test result: ok. 1653 passed; 0 failed; 31 ignored; 0 measured; 0 filtered out; finished in 88.03s
```

長いテストの 16.56 秒は、同じ機械で直す前の写しを同じ構成で走らせた 17.21 秒と同程度である。この行は原子を含まないので、今回の変更の影響を受けない。

work の検査:

```text
$ scripts/check.sh --level work --base fcf056b57 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally
selected checks passed
```

### 作業末の grep

```text
$ git diff fcf056b57 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+            ("矛盾が後", and(disequalities.clone(), le(int(0), int(-1)))),
...
```

一致したのはテストのモジュールの中の `clone` だけで、本番のコードに `unwrap`・`expect`・`as` の数値の変換・導出の `clone` は無い。

### test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `characters_subset_and_float_partition_close` は、B06 の前件が正・後件が否定の literal のときに葉を足して枝を閉じることと、B12 の分類の否定の literal から `floatPartition` を含む候補を足して閉じることを守る。どれも検査器が受理する証明書を作る。
   - `closed_false_literals_close_before_other_leaves` は、閉じて偽の正の literal に `Not(atom)` の葉を足して `closeAtom` で閉じることと、閉じた述語を最初に試すことを守る。既定の上限の下で閉じる。
   - `equality_does_not_expand_open_branches` は、B09 の葉を足し続けず、等号を含む開いた枝が既定の上限の下で止まることを守る。
   - `atom_contradiction_closes` と `unrelated_disequalities_are_not_expanded` は、`CloseAtom` の二つの腕と、選言の前の定数の矛盾を試すことを守る。
   - `disjunction_branches_close_by_different_rules` は、`cases` の左右で違う規則を使って閉じ、左右を取り違えないことを守る。
   - `disjunction_trials_do_not_rescan_atom_pairs` は、原子を事実へ移すときの `closeAtom` の計上が、選言ごとに事実の正負の全ての対を読み直さないことを守る。

2. **どんな現実的な退行があれば、そのテストは失敗するのか。**
   - B06 の対の符号の条件を戻す、又は B12 の分類の否定の契機を外すと、`characters_subset_and_float_partition_close` が `Open` になる。
   - 閉じて偽の正の literal の葉を外す、又は閉じた述語の契機を最後に戻すと、`closed_false_literals_close_before_other_leaves` が `Open` 又は `StepsExhausted` になる。
   - 対称の契機の条件、結論の確認、`is_applied` の述語の一致を戻すと、`equality_does_not_expand_open_branches` の使用数が 10,000 を超える。
   - 原子を事実へ移すときの `close_atom_at` を外して第一の試行の `close_atom` を戻すと、`disjunction_trials_do_not_rescan_atom_pairs` の使用数が 1,000,000 を超える。
   - `close_atom_at` を外す、又は選言の前の定数の試行を外すと、`atom_contradiction_closes`・`unrelated_disequalities_are_not_expanded` が落ちる。

3. **既存のテストがその失敗を捕まえないのはなぜか。**
   既存の探索のテストは、B06 の両方が正の対、正の分類だけの B12、閉じた真の負の literal、String の対称だけの行を持つ。B06 の否定の後件、B12 の分類の否定、閉じて偽の正の literal、等号だけの開いた枝、定数の矛盾が選言の前にある形、負・正の順の `CloseAtom`、左右で閉じ方が違う選言、選言を 80 個並べた費用の行は無い。したがって、この契約は既存のどのテストも通らない。似た契約の行は、それぞれの表の形のテストの行として足した。

4. **本番のコードが必要としない差し込み口を要するか。**
   要さない。新しいテストは既存の `run_search`・`assert_checked`・`builtin_count`・`refutation_counts` と、テストのモジュールの補助（`characters_in`・`float_class`）だけを使う。公開の範囲を広げていない。テストのためだけの分岐や引数を足していない。

### 計画からのずれと申し送り

- 所見15 の捨てる試行の索引は、レビューの「急がないなら .43 の付表に載せる」に従い、この処置では行っていない。R20.43 の付表に、探索の積み重ねの計上とあわせて載せる。
- 所見12 の B12 の「分類の否定と等号」の行は 732,715 使用数で閉じる。既定の上限 100,000 では `StepsExhausted` になる。この行は閉じることと証明書の受理を確かめる行であり、既定の上限で閉じることは求めていない（レビューも閉じることを求めている）。
- 所見4（鍵の幅）と、所見5 の docs/todo への登録の判断は、取りまとめの指示の範囲外である。
- 長いテストの時間は、同じ機械で直す前の写しを走らせた値（17.21 秒）と同程度であり、今回の変更の退行ではない。

### 処置その2の作業末の検査（取りまとめ）

- work: `scripts/check.sh --level work --base fcf056b57b3e13bb865f33d49553eedf078939e5 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 105 秒。lib は `1653 passed; 0 failed; 31 ignored`。
- DeepSeek の所要: 1,237 秒、出力 118,311 トークン（キャッシュの読み 29,513,856）。

## 処置その3（2026-11-14）

### 基準

- 基準のコミット: `1ea6e409c`（ブランチ `m014/r20-e-fix`）。
- 対象: [RV-R20.E](../../reviews/RV-R20.E.md) の「処置の確認その2（2026-11-14）」の所見 17〜21。
- 変えたファイル:
  - `crates/benitoite/src/proof/search/atoms.rs`
  - `crates/benitoite/src/proof/search/mod.rs`
  - `../units.md`（R20.43 の目的）
- 公開の署名・型の欄・構成子・関数の引数と戻り値は変えていない。探索は検査器を呼ばず、作った証明書を検査器が受理する形を保っている。
- 所見4（鍵の幅）と、場合分けの左の枝の算術（情報の項）は扱っていない（単位 R20.29a）。所見21 は文書だけを変えた。
- レビューの「起こりやすい弱め方」は足していない。計上しない仕事、引けない値を受理側で埋める形、等しい要素で順を早く決める形、長さに比例する仕事を一回と数える形は無い。

### 所見ごとの処置

#### 所見17（向きの合わない推移が閉じない）

- `symmetry_trigger_is_useful` を足し、正の `a == b` から対称の葉を足す条件を三つにした。(1) 枝に `b == a` の原子（どちらの符号でも）がある。(2) 対称の結論 `b == a` が別の正の等号（自身を除く）と推移の対になる。すなわち、左辺が `a` の正の等号か、右辺が `b` の正の等号がある。(3) `¬(a == a)` か `¬(b == b)` が事実にある（所見18 と共通）。
- 足した行: `proof::search::tests::equality_orientation_closes_through_symmetry` の十行（String・Decimal・Unit・Boolean・Float64 の各 sort に `x == y ∧ z == y ⊢ x == z` と `y == x ∧ y == z ⊢ x == z`）。どれも既定の上限の内で閉じ、`check_certificate` が受理し、B09 の葉を含む。
- 直す前は十行とも `Open`（3,492〜3,941）だった。直した後は 9,696〜26,033 で閉じる。レビューの試し1 の 9,561〜25,600 と同程度である。
- 所見13 の開いた行（同じ表）: String の `x == y` は 83、`x == y ∧ y == z` は 38,391、Character の `x == y` は 7,441。`x == y ∧ y == z` は 2,317 から 38,391 に増えたが、処置その2 の前の 380,832（レビューの測定）より小さく、既定の上限 100,000 の内にある。この行のテストの上限を 10,000 から `DEFAULT_PROOF_STEPS` に変えた。このテストの契約は「既定の上限の内で `Open` になる」であり、上限を固定の 10,000 にすると所見17 の処置と両立しない。

#### 所見18（反射的な結論の否定がある枝が閉じない）

- `useful_b09_conclusion` の反射的な結論の判定を、`negative_literal_exists` で `¬(a == a)` が事実にあるかを見るように変えた。否定が無い枝では反射的な結論の葉を足さない（所見13 の処置を保つ）。
- レビューの修正案は `useful_b09_conclusion` だけを挙げるが、対称の契機を所見13 の条件のままにすると、反射的な結論を作る `eqSymm`・`eqTrans` の葉がそもそも生成されず、`x == y ⊢ x == x` と種 2948 は `Open` のままになる（直す前の測定で確かめた）。そのため、所見17 の対称の契機の条件 (3) に「`¬(a == a)` か `¬(b == b)` が事実にある」を足した。葉の述語は `builtin::schema::candidates` の `eqSymm`・`eqTrans` の候補だけであり、検査器が受理する形は変わらない。
- 足した行: `proof::search::tests::negated_reflexive_equality_closes` の六行（五つの sort の `x == y ⊢ x == x` と、種 2948 の形の Unit の `x == y ∧ ¬(y == y) ⊢ false`）。どれも既定の上限の内で閉じ、`check_certificate` が受理する。
- 直す前は六行とも `Open`（3,070〜3,348）だった。直した後は 6,088〜7,007、種 2948 は 9,925 で閉じる。

#### 所見19（否定の分類の literal ごとに分割の選言を足す）

- `float_leaf_applied` と `predicate_has_float_class` を足し、否定の `FloatClass` の literal を契機にするのは、同じ値と幅の B12 の葉がまだこの枝の遷移に無いときだけにした。幅も照らす（レビューの試し4 は値だけを照らした）。正の分類の literal の契機は変えていない。
- 足した行: `proof::search::tests::negative_float_classes_do_not_repeat_partitions` の二行（`¬finite(x) ∧ x <f64 y` と `¬finite(x) ∧ ¬nan(x) ∧ x <f64 y`）。どちらも既定の上限の内で `Open` になる。
- 所見12 の B12 の二行は閉じたままである。`characters_subset_and_float_partition_close` の「B12 分類の否定と等号」の上限を 1,000,000 から `DEFAULT_PROOF_STEPS` に締めた。732,715 から 8,552 になった。
- 直す前は二行とも既定の上限を超えた（245,214・252,392）。

#### 所見20（閉じた literal が他の補題の契機になる）

- `collect_triggers` で、`closed_true(atom)` か `closed_true(Not(atom))` が真の literal を「値が決まった literal」として覚え、`Closed` の契機だけに使うようにした。他の補題（B04・B05・B06・B07・B09・B11・B12）の契機からは外す。閉じて真の正の literal と閉じて偽の負の literal は冗長なので `Closed` の葉も足さない。
- 足した行: `proof::search::tests::decided_literals_do_not_seed_other_lemmas` の二行（種 2226 の形 `¬(x ≤char x) ∧ 'c' != 'd' ⊢ false` と、種 11966 の形 `¬(x ≤char x) ∧ 'a' ≤char 'b' ⊢ false`）。どちらも既定の上限の内で閉じ、`check_certificate` が受理する。
- 直す前は 269,307・108,375 だった。直した後は 1,473・1,474 である。

#### 所見21（捨てる試行の索引が units.md に無い）

- `../units.md` の R20.43 の目的に、捨てる試行の `close_atom_at` の比較を述語の構造の索引で引く案と、索引の無い今の実装で原子が選言の後にある形の使用数が三乗に近く増えることを載せた。実装は変えていない。

### 使用数の前後

「直す前」は基準 `1ea6e409c` の版で測った。「閉」は閉じた証明書（検査器が受理）、`Open` は開いた枝として止まったことを表す。

| 行 | 直す前 | 直した後 |
|---|---:|---:|
| String `x == y ∧ z == y ⊢ x == z` | `Open` 3,604 | 閉 25,155 |
| Decimal `x == y ∧ z == y ⊢ x == z` | `Open` 3,492 | 閉 23,459 |
| Unit `x == y ∧ z == y ⊢ x == z` | `Open` 3,632 | 閉 25,339 |
| Boolean `x == y ∧ z == y ⊢ x == z` | `Open` 3,930 | 閉 26,033 |
| Float64 `x == y ∧ z == y ⊢ x == z` | `Open` 3,532 | 閉 23,996 |
| String `y == x ∧ y == z ⊢ x == z` | `Open` 3,615 | 閉 10,520 |
| Decimal `y == x ∧ y == z ⊢ x == z` | `Open` 3,503 | 閉 9,696 |
| Unit `y == x ∧ y == z ⊢ x == z` | `Open` 3,643 | 閉 10,618 |
| Boolean `y == x ∧ y == z ⊢ x == z` | `Open` 3,941 | 閉 10,953 |
| Float64 `y == x ∧ y == z ⊢ x == z` | `Open` 3,543 | 閉 9,956 |
| String `x == y ⊢ x == x` | `Open` 3,182 | 閉 6,792 |
| Decimal `x == y ⊢ x == x` | `Open` 3,070 | 閉 6,088 |
| Unit `x == y ⊢ x == x` | `Open` 3,210 | 閉 6,872 |
| Boolean `x == y ⊢ x == x` | `Open` 3,331 | 閉 7,007 |
| Float64 `x == y ⊢ x == x` | `Open` 3,107 | 閉 6,310 |
| 種 2948（Unit `x == y ∧ ¬(y == y) ⊢ false`） | `Open` 3,348 | 閉 9,925 |
| `¬finite(x) ∧ x <f64 y ⊢ false` | `Open` 245,214 | `Open` 12,797 |
| `¬finite(x) ∧ ¬nan(x) ∧ x <f64 y ⊢ false` | `Open` 252,392 | `Open` 7,600 |
| `¬finite(x) ∧ ¬+∞(x) ∧ ¬−∞(x) ∧ x ==f64 y ⊢ false` | 閉 732,715 | 閉 8,552 |
| 種 2226 `¬(x ≤char x) ∧ 'c' != 'd' ⊢ false` | 閉 269,307 | 閉 1,473 |
| 種 11966 `¬(x ≤char x) ∧ 'a' ≤char 'b' ⊢ false` | 閉 108,375 | 閉 1,474 |
| String `x == y ⊢ false`（開いた枝） | `Open` 83 | `Open` 83 |
| String `x == y ∧ y == z ⊢ false`（開いた枝） | `Open` 2,317 | `Open` 38,391 |
| Character `x == y ⊢ false`（開いた枝） | `Open` 7,441 | `Open` 7,441 |

### 足した行と変えた行

- `proof::search::tests::equality_orientation_closes_through_symmetry`: 十行（所見17）。
- `proof::search::tests::negated_reflexive_equality_closes`: 六行（所見18）。
- `proof::search::tests::negative_float_classes_do_not_repeat_partitions`: 二行（所見19）。
- `proof::search::tests::decided_literals_do_not_seed_other_lemmas`: 二行（所見20）。
- `proof::search::tests::characters_subset_and_float_partition_close`: 「B12 分類の否定と等号」の上限を `DEFAULT_PROOF_STEPS` に変えた（所見19）。
- `proof::search::tests::equality_does_not_expand_open_branches`: `String の x == y ∧ y == z` の上限を `DEFAULT_PROOF_STEPS` に変えた（所見17）。

### 直す前の確認

作業ディレクトリの `atoms.rs` だけを HEAD `1ea6e409c` の内容に一時的に戻し、新しいテストを含む `mod.rs` のまま `cargo test -p benitoite --lib proof::search` を走らせた。実行の後に処置の後の `atoms.rs` を戻した。作業ディレクトリの他のファイルは変えていない。

```text
$ cargo test -p benitoite --lib proof::search
test result: FAILED. 25 passed; 5 failed; 1 ignored; 0 measured; 1657 filtered out; finished in 0.09s
```

落ちたのは、期待した次の五件だけである。ほかの探索のテストは通った。

```text
equality_orientation_closes_through_symmetry:
探索が閉じなかった: Open(Candidate { keys: [], reason: UnconstrainedAtom })

negated_reflexive_equality_closes:
探索が閉じなかった: Open(Candidate { keys: [], reason: UnconstrainedAtom })

decided_literals_do_not_seed_other_lemmas:
種 2226: 使用数 269307（上限 100000）

negative_float_classes_do_not_repeat_partitions:
否定の分類と比較: 使用数 245214（上限 100000）

characters_subset_and_float_partition_close:
B12 分類の否定と等号: 使用数 732715（上限 100000）
```

### 直した後の検査

```text
$ cargo test -p benitoite --lib proof::
test result: ok. 113 passed; 0 failed; 7 ignored; 0 measured; 1568 filtered out; finished in 0.83s
（外側の時間 21.9 秒。コンパイルを含む）

$ cargo test -p benitoite --lib proof::search
test result: ok. 30 passed; 0 failed; 1 ignored; 0 measured; 1657 filtered out; finished in 0.03s

$ cargo test -p benitoite --lib proof::search -- --ignored
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1687 filtered out; finished in 9.36s

$ cargo test -p benitoite --lib proof::search --features gc-stress -- --ignored
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1687 filtered out; finished in 0.08s

$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 19.30s

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 10.88s

$ cargo fmt --all -- --check
（出力なし。終了状態 0）

$ cargo test -p benitoite --lib
test result: ok. 1657 passed; 0 failed; 31 ignored; 0 measured; 0 filtered out; finished in 96.40s
```

- `proof::search` のテストは 30 件が通り、1 件（長いテスト）が無視された。足した四つのテストの閉じた行は全て `assert_checked` を通り、探索の作った証明書を `check_certificate` が受理した。
- 長いテストの 9.36 秒は、処置その2 の節の 16.56 秒と同程度以下である。この行は等号と分類を含まないので、今回の変更の影響を受けない。

work の検査（`--dry-run` で選択を確認した後に実行した）:

```text
$ scripts/check.sh --level work --base 1ea6e409c --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally
selected checks passed
（外側の時間 2 分 14 秒）
```

### 作業末の grep

```text
$ git diff -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
（16 行。全てテストのモジュールの `clone` である）
```

一致したのはテストのモジュールの中の `clone` だけで、本番のコードに `unwrap`・`expect`・`as` の数値の変換・導出の `clone` は無い。`#[allow]` は増えていない。探索のソースに作業 ID（R20.nn）と計画の文書の参照も無い（grep 0 行）。

### test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `equality_orientation_closes_through_symmetry` は、対称の結論が別の正の等号と推移の対になるときに対称の葉を足し、向きの合わない等号の組から `eqSymm` と `eqTrans` で `x == z` を導いて枝を閉じることを守る。五つの sort の二つの形で、証明書が検査器に受理されることと既定の上限の内で閉じることを確かめる。
   - `negated_reflexive_equality_closes` は、反射的な結論の否定が事実にある枝でだけ反射的な葉を足し、`closeAtom` で閉じることを守る。否定が無い枝で足さないことは `equality_does_not_expand_open_branches` が守る。
   - `negative_float_classes_do_not_repeat_partitions` は、否定の分類の契機を値と幅ごとに一度に限り、開いた問い合わせが既定の上限の内で止まることを守る。
   - `decided_literals_do_not_seed_other_lemmas` は、値の決まった literal を `Closed` 以外の契機に使わず、閉じるのに要る反射的な比較の葉が後回しにならないことを守る。
   - `characters_subset_and_float_partition_close` の上限の変更は、B12 の否定の分類の処置の後に「分類の否定と等号」が既定の上限の内で閉じることを守る。
   - `equality_does_not_expand_open_branches` の上限の変更は、所見17 の処置の後も等号を含む開いた問い合わせが既定の上限の内で止まることを守る。

2. **どんな現実的な退行があれば、そのテストは失敗するのか。**
   - 対称の契機から推移の対の条件を外すと、`equality_orientation_closes_through_symmetry` の十行が `Open` になる。
   - `useful_b09_conclusion` の否定の判定、又は対称の契機の (3) を外すと、`negated_reflexive_equality_closes` の六行が `Open` になる。
   - 否定の分類の契機の適用済みの判定を外すと、`negative_float_classes_do_not_repeat_partitions` の使用数が既定の上限を超える。
   - 値の決まった literal の判定を外すと、`decided_literals_do_not_seed_other_lemmas` の使用数が既定の上限を超える。
   - B12 の否定の分類の葉を足さなくなると、`characters_subset_and_float_partition_close` の四行目が `Open` になる。対称の契機の条件を外して葉を足し続けると、`equality_does_not_expand_open_branches` の二行目が上限を超える（処置その2 の前の 380,832）。

3. **既存のテストがその失敗を捕まえないのはなぜか。**
   既存の探索のテストは、一つの等号の対称（`string_equality_is_symmetric`）、開いた等号の小さい形、B06 の正・否定の対、B12 の正の分類と否定の分類の一行、値の決まった literal を含む速い閉鎖の三行を持つ。向きの合わない二つの等号の推移、反射的な結論の否定、否定の分類だけの開いた枝、種 2226・11966 の形は無い。したがって、この契約は既存のどのテストも通らない。似た契約の行は、それぞれの表の形のテストの行として足した。

4. **本番のコードが必要としない差し込み口を要するか。**
   要さない。新しいテストは既存の `run_search`・`assert_checked`・`builtin_count` と、テストのモジュールの補助（`compare`・`and`・`not`・`float_class`）だけを使う。公開の範囲を広げていない。テストのためだけの分岐や引数を足していない。

### 計画からのずれと申し送り

- 所見18 の処置は、レビューの修正案の `useful_b09_conclusion` に加えて、対称の契機の条件にも反射的な結論の否定の場合を足した。レビューの案だけでは反射的な葉が生成されず、取りまとめが求めた種 2948 の行が閉じないためである。葉の述語は Lean の `eqSymm`・`eqTrans` の候補だけであり、検査を弱めていない。
- `equality_does_not_expand_open_branches` の `String の x == y ∧ y == z` の上限を 10,000 から `DEFAULT_PROOF_STEPS` に変えた。所見17 の処置によりこの行の使用数が 2,317 から 38,391 に増えたためである。契約は「既定の上限の内で `Open` になる」であり、処置その2 の前の 380,832 より小さいことを確認した。
- Character の等号の鎖（`x == y ∧ y == z ⊢ x == z`・`a == b ∧ b == c ∧ c == d ⊢ a == d`）は、今回の対象の五つの sort に含まれないため測っていない。レビューの情報の項のとおり、B11 の符号の葉と B10 の範囲の選言が先に足され、場合分けの左の枝で算術を試さない条件（`later == 0`）により、三つの版とも既定の上限で閉じない。R20.29a の確認で扱う。
- 所見19 の試し4 は値だけを照らしたが、実装はレビューの指示どおり幅も照らす。この違いで閉じなくなる行は無かった（所見12 の B12 の二行と、今回の三行の測定で確かめた）。
- 所見4（鍵の幅）と場合分けの左の枝の算術（情報の項）は、取りまとめの指示により扱っていない（単位 R20.29a）。
- release のビルドは作っていない。直す前の確認も debug の構成で行った。

### 処置その3の作業末の検査（取りまとめ）

- work: `scripts/check.sh --level work --base 1ea6e409cfff53c91360f2180ee41caf872b3c67 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 125 秒。
- DeepSeek の所要: 1,131 秒、出力 77,357 トークン（キャッシュの読み 12,649,344）。
