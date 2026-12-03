# R20.27 原子の矛盾と補題の適用の結果

## 基準

- 基準のコミット（B_WORK）: `654ad1cee552b656f0ce43db8e0a0bf87d4f55bf`
- 作業ブランチ: `m014/r20.27`
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。
- 変えたファイル:
  - 新 `crates/benitoite/src/proof/search/atoms.rs`
  - `crates/benitoite/src/proof/search/mod.rs`
- 変えたファイルの SHA-256:
  - `search/atoms.rs`: `f79b175b8387588dfefe11bc2f9350190976e4cefe6f9425c21fe244d0406194`
  - `search/mod.rs`: `559d1ff57703d46da9fb8748551f40c53fdf0ad8ed899df9f26c3787053c52a6`

## 実装の概要

- 新 `proof/search/atoms.rs` に次を置いた。
  - `close_atom`: 枝の事実の並びを先頭から一つずつ読み、同じ原子の正負の対を `proof::term::pred_eq` の構造の一致で探し、`CloseAtom { positive, negative }` を足す。位置は一つずつ数えて進める。
  - `SearchKeys`: 前提と結論の線形の鍵から始め、葉を足すたびにその述語の線形の鍵を末尾へ足して `KeyTable` を作り直す。検査器の `Certificate.keys` と同じく、葉の述語の鍵を証明書の前置の順に足す。
  - `apply_leaf`: 枝の事実から表の 10 の契機を集め、`builtin::schema::candidates` の候補を一つずつ試す。候補の正規化が通れば待ちの先頭へ足し、`Builtin` の葉を返す。通らなければ鍵の表と NNF の配列を戻す。同じ補題・引数・述語の葉は一度だけ足す。
  - `Wrapper`: 枝が閉じたときに内側から重ねる `consume` と `Builtin` の遷移。
- `proof/search/mod.rs` の探索の骨格を、閉鎖の節に `Builtin` を重ねられる形に広げた。`cases` の左の枝と右の枝の境目は、重ねる遷移の並びの位置（`base`・`outer`）で持つ。葉では定数の矛盾、原子の矛盾、補題の葉の順に閉じる根拠を探す。
- 契機と葉の対応は units.md の表の 10 行に限った。B02（`lengthNonnegative`）と B08（`sameObservation`）は表に無いので足さない。`Closed` の葉は Lean と同じく候補を作らず、閉じた原子そのものを述語にする（`schema::candidates` は `closed` に空の列を返す）。

## 完了条件

各完全名を `cargo test -p benitoite --lib -- --exact <名前>` で実行した。出力の `test result: ok. 1 passed` を写す。

### 1. `proof::search::tests::atom_contradiction_closes`

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::atom_contradiction_closes

test proof::search::tests::atom_contradiction_closes ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1665 filtered out; finished in 0.03s
```

path の sort の変数の `Member` の正負を事実に持ち、`closeAtom` で閉じる。証明書は `check_certificate` が受理する。`Cases` 0・閉鎖 1・`DiscardTodo` 0 を確かめる。

### 2. `proof::search::tests::length_fact_is_added`

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::length_fact_is_added

test proof::search::tests::length_fact_is_added ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1665 filtered out; finished in 0.01s
```

前提 `ListLength(s) ≤ −1` の線形式の鍵 `Measure(ListLength, s)` が B03 の契機になる。`apply_leaf` が `measureNonnegative [s]` の候補のうち契機の鍵を含むものを選び、正規化した `−ListLength(s) ≤ 0`（`0 ≤ len(s)`）を枝の事実へ入れることを確かめる。閉鎖は一変数の上下端の衝突なので、この段では開いた枝として止まる。閉鎖は .28 の区間の行で確かめる（テストの期待のコメントに同じことを書いた）。

### 3. `proof::search::tests::character_order_moves_to_codes`

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::character_order_moves_to_codes

test proof::search::tests::character_order_moves_to_codes ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1665 filtered out; finished in 0.01s
```

`a < b ∧ b < a`（Character）の最初の比較の原子から B11 の葉を足す。葉の述語の線形の鍵 `Measure(CharacterCode, a)`・`Measure(CharacterCode, b)` が鍵の表に増え、正規化した葉の最初の含意の右の枝（符号位置の比較）が `code(a) − code(b) ≤ −1` として枝の事実へ入ることを確かめる。閉鎖は差の負の閉路なので、この段では止める。閉鎖は .29 の行で確かめる（テストの期待のコメントに同じことを書いた）。

### 4. `proof::search::tests::float_nan_is_not_less`

```text
$ cargo test -p benitoite --lib -- --exact proof::search::tests::float_nan_is_not_less

test proof::search::tests::float_nan_is_not_less ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1665 filtered out; finished in 0.00s
```

`floatClass(binary64, nan, x)` と `x < y` の連言を探索する。B12 の NaN の節を足し、`nan(x) → ¬(x < y)` と `x < y` を `closeAtom` で対にして閉じる。証明書に B12 の `Builtin` の節と `CloseAtom` があり、`check_certificate` が受理することを確かめる。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   - `atom_contradiction_closes` は、同じ原子の正負の事実から `CloseAtom` を作り、探索が作った証明書を検査器が受理することを守る。原子の同一を構造の一致で決める契約（`proof::term::pred_eq`）と、`Member` の正負の位置の契約を守る。
   - `length_fact_is_added` は、線形式の鍵の `Measure(m, t)` が B03 の契機になり、葉の述語が候補から選ばれ、`0 ≤ len(s)` が枝の事実に入ることを守る。候補を通さずに述語を組み立てない契約を守る。
   - `character_order_moves_to_codes` は、Character の比較の原子が B11 の契機になり、葉の述語の線形の鍵（符号位置）が探索の鍵の表へ足され、符号の線形式が枝に入ることを守る。追加の鍵の順と葉の適用の契約を守る。
   - `float_nan_is_not_less` は、Float の分類と比較の原子が B12 の契機になり、B12 の葉と `closeAtom` だけで閉じ、検査器が受理することを守る。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。**
   - `close_atom` の走査を落とす、負の符号を無視する、原子の比較を `==` にする（又は比較を飛ばす）と `atom_contradiction_closes` が失敗する。
   - B03 の候補を契機の鍵で選ばず、正規化が通る最初の measure の候補を足すと `length_fact_is_added` が失敗する（この実装の途中で実際に `StringBytes` の候補が選ばれ、係数が 0 になって落ちた）。候補の生成を飛ばして述語を組み立てる退行でも失敗する。
   - 葉の述語の線形の鍵を正規化の前に足さない、又は鍵の表を作り直さないと `character_order_moves_to_codes` が失敗する。B11 の候補を比較の原子で選ばない退行でも、符号の線形式が入らない。
   - B12 の幅と類の候補の位置を取り違える、NaN に反射則を足す、`closeAtom` を呼ばない、`Builtin` の節を証明書へ重ねないと `float_nan_is_not_less` が失敗する（探索が `Open` になるか、検査器が拒否する）。
3. **既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。**
   既存の `proof::search` のテストは、定数の矛盾（全係数 0・上端が負）と無関係な `≠` の選言だけで閉じる。`Member`・`Measure`・Character・Float の原子を含まず、証明書に `Builtin` の節も `CloseAtom` の節も現れない。したがって、原子の矛盾と補題の適用の経路は既存のどのテストも通らない。4 つのテストはそれぞれ別の契機（原子の矛盾、B03、B11、B12）の主となるテストであり、同じ契約の重複した行は置いていない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。**
   要さない。`apply_leaf`・`close_atom`・`SearchKeys` は探索の本番の経路がそのまま使う。テストの補助 `drive_to_leaf` は `#[cfg(test)] mod tests` の中だけにあり、探索の入口を広げない。これは、`length_fact_is_added` と `character_order_moves_to_codes` の閉鎖が .28・.29 なので、この段では探索が `Open` を返し、枝の途中の事実を入口から観察できないためである。補助は探索の consume の遷移をテストの中で写し、本番の `apply_leaf` を呼ぶ。

## 共通の指示の 9 の grep

```text
$ git diff 654ad1cee552b656f0ce43db8e0a0bf87d4f55bf -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
+            for leaf in conjuncts(premise, PHASE, meter).expect("連言の分解") {
+        let premise = of_conjuncts(flat, PHASE, meter).expect("連言の組み直し");
+        pred_linear_keys(&premise, &mut key_terms, PHASE, meter).expect("前提の鍵");
+        pred_linear_keys(goal, &mut key_terms, PHASE, meter).expect("結論の鍵");
+        let keys = SearchKeys::from_terms(key_terms, meter).expect("鍵の表");
+        let goal_copy = clone_pred(goal, PHASE, meter).expect("結論の複製");
+            .expect("正規化の計上")
+            .expect("正規化");
+        branch.push_todo(start, meter).expect("待ちの初期化");
+            meter.work(PHASE, Operation::Node).expect("節の読み出し");
+            match arena.get(head).expect("節") {
+                    branch.pop_todo(meter).expect("真の取り出し");
+                    branch.pop_todo(meter).expect("事実の取り出し");
+                    branch.push_fact(head, meter).expect("事実の追加");
+                    branch.pop_todo(meter).expect("連言の取り出し");
+                    branch.push_todo(*right, meter).expect("連言の右");
+                    branch.push_todo(*left, meter).expect("連言の左");
+        let certificate = tree.certificate(CertIx(0)).expect("証明書の根の節が無い");
+            match tree.refutation(index).expect("反証の節が無い") {
+        let premises = vec![and(member.clone(), not(member))];
+        let premise = le(length.clone(), int(-1));
+                .expect("葉の計上")
+                .expect("B03 の葉が足されない");
+            let index = usize::try_from(key).expect("鍵の位置");
+            let head = branch.todo_head().expect("B03 の正規化が待ちに無い");
+            let NnfNode::Linear(linear) = arena.get(head).expect("節") else {
+            branch.pop_todo(meter).expect("B03 の取り出し");
+            branch.push_fact(head, meter).expect("B03 の事実");
+            let count = u32::try_from(branch.fact_len()).expect("事実の数");
+                let fact = branch.fact(position).expect("事実");
+            branch.leave(base, meter).expect("枝の後始末");
+            left: a.clone(),
+            right: b.clone(),
+            left: b.clone(),
+            right: a.clone(),
+                .expect("葉の計上")
+                .expect("B11 の葉が足されない");
+            assert_eq!(leaf.arguments, vec![a.clone(), b.clone()], "引数");
+            let code_a = Term::Measure(Measure::CharacterCode, Box::new(a.clone()));
+            let code_b = Term::Measure(Measure::CharacterCode, Box::new(b.clone()));
+            let first_key = usize::try_from(key_position(&keys, &code_a)).expect("鍵の位置");
+            let second_key = usize::try_from(key_position(&keys, &code_b)).expect("鍵の位置");
+            let root = branch.todo_head().expect("B11 の正規化が待ちに無い");
+            branch.pop_todo(meter).expect("連言の取り出し");
+            branch.push_todo(*comparison, meter).expect("右の枝");
+                .expect("比較の取り出し")
+                .expect("比較の節");
+            let NnfNode::Linear(linear) = arena.get(fact).expect("節") else {
+            branch.push_fact(fact, meter).expect("符号の事実");
+            branch.leave(base, meter).expect("枝の後始末");
+            value: x.clone(),
```

上の 51 行はすべて `proof::search::mod.rs` の `#[cfg(test)] mod tests` の中である（テストのモジュールでは `unwrap`・`expect`・添字・算術の禁止を許している。AGENTS.md「`#[allow]` を書いてよい箇所」）。テストのモジュールの外の行は無い。

新ファイル `atoms.rs` は未追跡なので上の `git diff` に含まれない。同じパターンを新ファイルへ直接当てた結果は 0 行である。

```text
$ grep -nE '(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))' crates/benitoite/src/proof/search/atoms.rs
（出力なし）
```

## 途中の検査

```text
$ cargo test -p benitoite --lib proof::search

test result: ok. 14 passed; 0 failed; 1 ignored; 0 measured; 1651 filtered out; finished in 0.01s
```

（`long_premise_list_is_searched_without_recursion` は既存の長いテストで、この単位の完了条件ではないため ignored のままである。）

## 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.83s

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.33s

$ cargo fmt --all -- --check
FMT OK
```

`cargo test -p benitoite --lib proof::` も参考のために実行し、91 passed・0 failed・7 ignored だった。

参考として、既存の長いテスト `proof::search::tests::long_premise_list_is_searched_without_recursion` も一度実行した（この単位の完了条件ではない）。

```text
$ cargo test -p benitoite --lib -- --ignored --exact proof::search::tests::long_premise_list_is_searched_without_recursion

test proof::search::tests::long_premise_list_is_searched_without_recursion ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1665 filtered out; finished in 7.28s
```

## 計画からのずれと申し送り

- **ずれ 1（枝の途中の観察）**: `length_fact_is_added` と `character_order_moves_to_codes` は、探索の入口が `Open` を返す段なので、テストのモジュールに置いた補助 `drive_to_leaf` で前提を事実へ移し、本番の `apply_leaf` を直接呼んで枝の途中を観察した。単位の完了条件は「葉が足され、事実が入る」ことまでを求めており、閉鎖は .28・.29 に送る。入口の公開の範囲は広げていない。
- **ずれ 2（B09 の三つ組）**: `scalarOrder` は、同じ sort の二つの正の `compare` の原子が `right` と `left` でつながる対から `[a, b, c]` を作る。表の「同じ sort の `compare` の literal が二つ以上」のうち、規則の二つの前提が事実である三つ組に限った。これは探索の完全性を狭める側であり、候補は `schema::candidates` の `scalarOrder` だけを使う。枝に現れない項は使わない。
- **ずれ 3（B12 の比較だけの契機）**: Float の `compare` だけの契機は作らない（RV-R20.E の所見5 の処置）。分類の原子があるときは、その幅と類の候補の位置を選ぶ。分類と比較の対は、分類の値が比較の左辺にあるものだけを選ぶ。値が右辺にある比較は、Lean の `floatClass` の候補の原子 `compare(値, …)` と一致しないので対にしない（RV-R20.E の所見7 の処置。値が右辺にある比較と分類の対を作らない）。分類の否定の literal も、その分類の候補（`floatPartition` を含む）を足す契機にする（RV-R20.E の所見12 の処置）。
- **申し送り 1（鍵の幅）**: 探索は前提と結論の鍵で初期の式を正規化してから、葉を足すたびに葉の述語の線形の鍵を表へ足す。したがって、初期の式から作った `Linear` の係数の並びは、葉の鍵を足した後の最終の表の幅より短い。この単位では定数の矛盾（全係数 0 と上端）と原子の同値だけを読むので、短い並びの 0 は最終の幅でも 0 であり、検査器は受理する。.28 以降の算術が複数の事実を結合するときは、探索の側の `Linear` を最終の鍵の幅へ 0 で埋める（又は葉の鍵を先に固定して正規化し直す）必要がある。この単位では `Derive` を作らないので、いまは表面化しない。
- **申し送り 2（閉鎖の移し替え）**: `length_fact_is_added` と `character_order_moves_to_codes` の行は、.28 の区間の行と .29 の差分の行で `Proved` へ移す。期待のコメントにその旨を書いた。
- **申し送り 3（探索の費用）**: `apply_leaf` は葉ごとに事実を走査し直し、候補を作る。葉の数が多い入力では仕事が増えるが、可変長の仕事は一つずつ計上し、steps の上限で止まる。上限の下での探索の順と補題の適用の順は R70 の測定で見直す（detail.md 第8節の J-R20-5 の注記と同じ扱い）。
- **食い違いの報告**: 写しと文書の間に、この単位の実装を妨げる食い違いは見つからなかった。B02 と B08 が表に無いことは、units.md の表の 10 行のとおりに実装した。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 1,106 秒。
- 点検: 葉は `builtin::schema` の候補から選び、原子の同一は `proof::term` の構造の一致で判定する。表に無い事実を足していない。ずれ 2・3 は探索の完全性を狭める側で、受理の判定は検査器が行う。
- 申し送り 1（初期の線形式の幅が葉の鍵を足した後の鍵の表の幅より短い）は、算術で事実を結合する .28〜.30 の依頼文に写す。
- 完了条件の 4 件を取りまとめが実行し直し、各 `test result: ok. 1 passed`。`proof::search` は `14 passed; 1 ignored`。
- work: `scripts/check.sh --level work --base 654ad1cee552b656f0ce43db8e0a0bf87d4f55bf --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 116.39 秒。lib は `1635 passed; 0 failed; 31 ignored`。
