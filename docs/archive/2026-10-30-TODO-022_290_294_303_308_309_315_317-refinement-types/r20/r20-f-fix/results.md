# R20.F 群 F（算術）のレビューの処置の結果

## 基準

- 基準のコミット（B_WORK）: `c77e18a24`（`m014/r20-f-fix` の HEAD。レビューの対象
  `7f690750b` の後の取り込みを含む）
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作はしていない。
- 変えたファイル:
  - `crates/benitoite/src/proof/arith/fm.rs`
  - `crates/benitoite/src/proof/arith/rational.rs`
  - `crates/benitoite/src/proof/arith/integer.rs`
  - `crates/benitoite/src/proof/arith/difference.rs`
  - `crates/benitoite/src/proof/arith/interval.rs`
  - `crates/benitoite/src/proof/arith/mod.rs`
  - `crates/benitoite/src/proof/certificate.rs`
  - `crates/benitoite/src/proof/keys.rs`
  - `crates/benitoite/src/proof/search/branch.rs`
  - `crates/benitoite/src/proof/search/mod.rs`
  - `crates/benitoite/src/proof/steps.rs`
  - `r20/signatures.md`（第1.3節第4項・第16節の説明だけ。署名は変えていない）
- 公開の型・関数の引数と戻り値は変えていない。`close_branch`・`ArithOutcome`・
  `CertificateTree`・`KeyTable` の既存の署名はそのままである。足したのは
  `pub(crate)` の補助（`CertificateTree::discard_reservations`・
  `StepMeter::destroy_reserved`）と `KeyTable::earlier_duplicates` だけである。

## 所見ごとの処置

### 所見1（中）結合の乗数を最大公約数で割る

- `fm.rs` の `eliminate` で、正の式の乗数 `−c` と負の式の乗数 `a` の最大公約数を
  `integer::gcd_with` で求め、両方をその値で割る `reduce_multipliers` を足した。
  どちらかが 1 のときは最大公約数が 1 と分かるので互除法を省く。割り切れることは
  剰余で確かめる。最大公約数と二つの割り算を計上する。乗数は正の整数のままである。
- 丸めの順を見直した。R20.32 の「丸めを消去の後に置く」理由（表現外のテストが
  丸めで閉じないようにする）は、乗数を割る処置と表現外テストの入力の差し替えで
  無くなった。いまは、まず丸めずに消去し、閉じなかったときと、係数の表現外で
  止まったときに丸めた消去を試す。丸めた消去も表現外で止まった場合は、丸めて
  いない消去の記録があればそれを有理数の解に使い、どちらも収まらないときだけ
  `CoefficientRepresentation` を返す。丸めた式は必ず `Round` の節として書く。
- 表現外のテストの入力を、最大公約数が 1 の大きな係数に替えた。事実は
  `(2^70+1)·x + y ≤ 0` と `−(2^70−1)·x + y ≤ −1` である。各事実の係数の最大公約数は
  1（`x` の係数と `y` の係数 1 が互いに素）なので丸めは働かない。消す鍵 `x` の
  二つの乗数 `2^70−1` と `2^70+1` の最大公約数も 1 である。結合の積
  `(2^70+1)·(2^70−1) = 2^140−1` は `i128` の上端を超えるので、本当に表現外で止まる。
- `rational.rs` の消去は所見2(a) で削除したので、結合の乗数は `fm.rs` の一箇所だけに
  残った（所見2 の項を参照）。

### 所見2（中）葉ごとの算術の費用を下げる

(a) **消去の記録の共有**: `fm::eliminate` が消去の式（`rows`）と鍵ごとの段の並び
（`stages`）と最後の式（`current`）を `Elimination` として返し、
`close_fourier_motzkin` → `attempt_branch` → `integer::analyse` →
`rational::solve` へ渡す。`rational::solve` は消去をやり直さず、記録の検査と
後ろ向きの代入だけを行う。同じ消去を二度行わない。

(b) **線形の事実が増えない葉の算術を飛ばす**: 探索の枝（`search/branch.rs`）に
線形式の事実の数を O(1) で読める計数器を足した。`search::run` は前回の算術を
試したときの数を覚え、葉に来たときの数が同じなら `close_branch` を呼ばない。
前回の線形の事実と割当は、算術を飛ばした葉で開いた枝の候補を作るために保持する。
枝を出るとき（`cases` の左右・選別の試行の後）は印を戻す。

(c) **零の列の除去**: `fm::eliminate` の前に、どの事実にも非零の係数を持たない鍵を
`active_keys` で求め、その鍵だけを消去する。重複した鍵の列（線形化では零）はここで
落ちる。`difference` の Bellman–Ford は、辺に出てこない節点を除いて番号を詰め、
緩和の回数を必要な節点の数にした。

(d) **`unify` の比較の削減**: `KeyTable::earlier_duplicates` を足し、hash で候補を
絞って「より前で構造が一致する最初の位置」の写像を一度作る。`integer::unify` は
位置の対を全て比べず、その写像を写す。

- 確かめたこと: レビューが挙げた T1 に倣った問い（Character の等号
  `x == y ⊢ x == u`）は、既定の上限 100,000 で処置の前は `Stopped(StepsExhausted)`
  （上限を外した使用数 100,013）、処置の後は `Open`（75,173）になった。表のテスト
  `proof::search::tests::character_equality_with_another_key_stays_open_within_default_budget`
  がこの形を固定する。Character の等号の推移の行 3 は 267,858 から 189,444 に下がった
  （まだ既定の上限 100,000 を超える。使用数は下の表に記録する）。
- 同じ系統でもう一つ測った `x == y ∧ y == z ⊢ x == u` は 507,148 から 320,330 に
  下がったが、既定の上限 100,000 はまだ超える。

### 所見3（軽）`Split` の鍵の引き直しを確かめる

`proof::search::tests::split_key_is_rebuilt_in_tree_order` を足した。探索の鍵の順
`[y, x, x, y]` の中間の木に `Split { key: 0 }`（探索の順で `y`）を持たせ、最終の
`Certificate.keys` の順 `[x, x, y, y]` では `y` が位置 2 になる形である。左の枝は
`−y ≤ −2` と枝の事実 `y ≤ 1`、右の枝は `y ≤ 1` と枝の事実 `−y ≤ −2` から
`0 ≤ −1` を導く。`dense_key` を `Ok(key)` にした変異では、検査器が
`Malformed(ExpectedMismatch)` で断ることを確かめた（下の「直す前の確かめ」）。

### 所見4（軽）一時の木の予約を破棄する

- `CertificateTree` に、`push_*` が作った予約の番号を記録する欄を足した（証明書の
  中身ではないので、木の比較には使わない）。`CertificateTree::discard_reservations`
  が木を消費し、節ごとに `StepMeter::destroy_reserved` で予約を破棄する。
- `integer::branch_and_bound` は、分枝の一時の木を `Model` で捨てるときと、
  `copy_staging` で現れる木へ写した後に破棄する。`search::run` は、組み立ての後に
  中間の木を `std::mem::take` で取り出して破棄してから、組み立てた木へ入れ替える。
- `signatures.md` 第1.3節第4項に、結果として残らない一時の木はこの入口で破棄する
  ことを書いた。

### 所見5（軽）長さに比例する走査を数える

- `difference.rs` の閉路へ入るための歩きで、一歩ごとに `Operation::Edge` を数える。
- `interval.rs` の鍵ごとの衝突の確かめで、鍵の反復の頭に `Operation::Node` を数える。
- `integer.rs` の `analyse` の小数の鍵の走査で、各位置に `Operation::Node` を数える。

### 所見6（軽）幅の外の係数を黙って捨てない

`fm.rs` の事実を式に写すループで、鍵の幅より後ろの係数を一つずつ読み、非零なら
`ProofStop::Malformed` を返す。`rational.rs` の消去は所見2(a) で削除したので、
この検査は事実を読む `fm.rs` の一箇所に集約された。

### 所見7（軽）整数の割当の確認のあふれを表現外にする

`integer::satisfies` の積と和のあふれを、`Ok(false)` ではなく
`ProofStop::CoefficientRepresentation` にした。空の `Model` は「割当を作れなかった」
（有理数の解が無い・満たさない）だけに使い、保存幅の外とは区別する。`ArithOutcome`
の `///` と `signatures.md` 第16節にこの区別を書いた。

### 所見8（軽）計画の文書を引くコメント

`integer.rs` の二箇所を、設計書 01-12「篩の係数と基本操作の計上」への引用に直した。

### 所見9（軽）Character の行の使用数の記述と上限

`arithmetic_inside_cases_is_closed` のコメントを処置の後の 189,444（前は 267,858）に
直し、行 3 だけ使用数が 210,000 未満であることを確かめる欄を足した。267,858 の
ような増え方を捕まえる。既定の上限 100,000 の内で閉じない事実は記録に残す。

### 所見10（情報）丸めは入力の事実だけに働く

処置しない。消去で作った式を丸める案は探索の完全性の改善であり、丸める式の集合を
変えると証明書の探索空間と `deep_branching_stops_by_steps_without_recursion` の
入力に影響する。レビューの分類どおり情報として扱い、docs/todo（TODO-028 の子）へ
送る。理由をここに記録する。

### 所見11（情報）組み立ては根が `Refute` であることを前提にする

処置しない。現在の探索は根の `Refute` だけを作るので、木全体の `Certificate.keys`
と `Refute` ごとの鍵の表は一致する。探索が `Refute` の上に `Substitute`・`Cases`
などを作るようになったときは、`Refute` ごとに鍵の表を引き直す必要がある。この前提は
所見10 と同じく記録に残し、そのような節を作る変更の担当への申し送りにする。

## 使用数の前後

すべて `cargo test -p benitoite --lib` の `with_meter` で測った値である。処置の前は
HEAD `c77e18a24` の `git archive` の写し、処置の後はこの作業ディレクトリで測った。

| 問い | 処置の前 | 処置の後 | 差 |
|---|---:|---:|---:|
| Character の等号の推移 `x == y ∧ y == z ⊢ x == z`（行 3） | 267,858 | 189,444 | −29% |
| `x == y ⊢ x == u`（既定の上限 100,000 での結果） | `Stopped(StepsExhausted)`（上限を外すと 100,013） | `Open`（75,173） | −25% |
| `x == y ∧ y == z ⊢ x == u`（上限を外した使用数） | 507,148 | 320,330 | −37% |

- 行 3 は処置の後も 189,444 で、既定の上限 100,000 の内では閉じない。取りまとめが
  .43 の付表と docs/todo に載せる値である。
- 2 行目が、レビューの T1 に倣った「既定の上限で `StepsExhausted` に移った形」が
  `Open` に戻った例である。
- レビューの T1' の乱数の生成器は写しに残っていないので、同じ数（2,620 件など）を
  再現してはいない。上の二つの問いで、同じ原因（葉ごとの算術のやり直し・
  有理数の解の再消去）に対する前後の使用数を確かめた。

## 足した行と直す前の確かめ

- 足したテスト:
  - `proof::search::tests::split_key_is_rebuilt_in_tree_order`（所見3）
  - `proof::search::tests::character_equality_with_another_key_stays_open_within_default_budget`
    （所見2 の T1 に倣った形）
  - `arithmetic_inside_cases_is_closed` の行 3 の使用数の上限（所見9）
- 直す前の確かめ:
  - `split_key_is_rebuilt_in_tree_order` は、`dense_key` を一時的に `Ok(key)` に
    変えると、`検査器が受理しなかった: Err(Malformed(ExpectedMismatch))` で落ちた。
    変異を戻すと通る。
  - `character_equality_with_another_key_stays_open_within_default_budget` は、
    HEAD の写しで `既定の上限で開いた枝として止まらない: Stopped(StepsExhausted)`
    で落ちた。処置の後は通る。
  - 行 3 は HEAD の写しで 267,858（新しい上限 210,000 を超える）、処置の後は
    189,444 で通る。
  - 表現外のテストは、新しい入力で処置の後も
    `Stopped(CoefficientRepresentation)` になり、`Mul` の位置で切った実行は
    `Stopped(StepsExhausted)` になる。丸めを表現外の後に試す変更に合わせて、
    「最後の操作が `Mul`」ではなく「保存幅を超えた `Mul` の直前で切る」形にした。
    表現外と steps の超過の区別は保っている。

## test-audit の作成時の関門

問いは SKILL.md の文のまま写す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
2. どんな現実的な退行があれば、そのテストは失敗するのか。
3. 既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを
   一つ置き、似たテストは表の形のテストの行にする）。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、
   注入のための引数）を要するか。

- `split_key_is_rebuilt_in_tree_order`
  1. 探索の鍵の順と `Certificate.keys` の順が違っても、`Split` の鍵を項で引き直して
     検査器が受理する証明書になるという契約。
  2. `dense_key` が引き直さない、又は `Split` の鍵だけを写さないと、枝の事実が
     `x` のものになり、期待する式と食い違って `ExpectedMismatch` で落ちる。
  3. `search_key_order_differs_from_tree_order` は `Derive` の期待する式だけを写し、
     `Split` を持たない。`proof::kernel` の `split_both` は検査器の単体を見るが、
     組み立ての段の鍵の引き直しを見ない。
  4. 要さない。既存の `assemble`・`KeyTable::from_keys`・`CertificateTree` だけを使う。
- `character_equality_with_another_key_stays_open_within_default_budget`
  1. 閉じない Character の等号の問いが、既定の上限 100,000 の内で `Open` になり、
     使用数が上限未満であるという契約。
  2. 葉ごとに算術をやり直す、又は有理数の解で消去をやり直すと、使用数が 100,000 を
     超えて `Stopped(StepsExhausted)` になる。
  3. `equality_does_not_expand_open_branches` は結論が `false` の問いだけを上限
     20,036 以下で見る。`arithmetic_inside_cases_is_closed` は上限 `u64::MAX` で
     閉じることを見る。別の鍵を結論にした問いを既定の上限で見るテストは無い。
  4. 要さない。既存の `search` と `with_meter` だけを使う。
- `arithmetic_inside_cases_is_closed` の行 3 の上限
  1. 行 3 の使用数が 210,000 未満であるという契約（増え方の上限）。
  2. 葉ごとの算術のやり直しが戻ると 267,858 になり、上限を超えて落ちる。
  3. 以前は上限を置かず 135,211 というコメントだけだったので、使用数が倍になっても
     落ちなかった。

## 共通の指示の 9 の grep

```text
$ git diff c77e18a24 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
```

出力は 27 行で、すべて `crates/benitoite/src/proof/search/mod.rs` の
`#[cfg(test)] mod tests` の中である（足した `split_key_is_rebuilt_in_tree_order` と、
`push_fact` の引数を足したテスト補助の行）。本番のコード（テストのモジュールの外）に
この grep に掛かる行は無い。`as` の数値の変換はテストのモジュールを含めて無い。

## 各コマンドと出力

### 群 F の完了条件のテスト

各完全名を `cargo test -p benitoite --lib -- --exact <名前>` で実行した。

```text
proof::arith::tests::odd_equation_is_closed_by_rounding => test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1722 filtered out; finished in 0.00s
proof::arith::tests::negative_bound_rounds_down => test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1722 filtered out; finished in 0.00s
proof::arith::tests::branch_and_bound_closes_integer_gap => test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1722 filtered out; finished in 0.00s
proof::arith::tests::integer_model_is_returned => test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1722 filtered out; finished in 0.00s
proof::arith::tests::each_split_branch_is_counted => test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1722 filtered out; finished in 0.00s
proof::arith::tests::unbounded_branching_stops_by_steps_only => test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1722 filtered out; finished in 0.00s
proof::arith::tests::large_coefficients_stop_as_representation => test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1722 filtered out; finished in 0.00s
proof::arith::tests::same_query_with_small_limit_stops_as_steps => test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1722 filtered out; finished in 0.00s
proof::search::tests::arithmetic_inside_cases_is_closed => test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1722 filtered out; finished in 0.01s
proof::search::tests::search_key_order_differs_from_tree_order => test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1722 filtered out; finished in 0.00s
proof::search::tests::split_key_is_rebuilt_in_tree_order => test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1722 filtered out; finished in 0.00s
proof::search::tests::character_equality_with_another_key_stays_open_within_default_budget => test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1722 filtered out; finished in 0.01s
```

### 集約

```text
$ cargo test -p benitoite --lib proof::arith
test result: ok. 19 passed; 0 failed; 1 ignored; 0 measured; 1703 filtered out; finished in 0.01s

$ cargo test -p benitoite --lib proof::search
test result: ok. 36 passed; 0 failed; 1 ignored; 0 measured; 1686 filtered out; finished in 0.03s

$ cargo test -p benitoite --lib proof::
test result: ok. 147 passed; 0 failed; 8 ignored; 0 measured; 1568 filtered out; finished in 0.20s
```

### 長いテスト（既定と gc-stress）

```text
$ cargo test -p benitoite --lib proof:: -- --ignored
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 1715 filtered out; finished in 15.46s
（外側の時間 15.68s）

$ cargo test -p benitoite --lib --features gc-stress proof:: -- --ignored
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 1715 filtered out; finished in 1.79s
（外側の時間 17.63s。ビルドは前の gc-stress の構成を再利用した）
```

`deep_branching_stops_by_steps_without_recursion` は両方の構成で通った。gc-stress の
構成では `cfg!(feature = "gc-stress")` で上限と要求の段数を下げている。

### lib 全件

```text
$ cargo test -p benitoite --lib
test result: ok. 1691 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 85.94s
```

### 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 23.30s
（終了状態 0。外側の時間 23.35s）

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 11.92s
（終了状態 0。外側の時間 12.02s）

$ cargo fmt --all -- --check
（出力なし。終了状態 0）
```

20 分を超えたコマンドは無い（最も長い `cargo test -p benitoite --lib` が 85.94s）。

## 計画からのずれと申し送り

- **ずれ1（`rational.rs` の乗数）**: 所見1 は「`fm.rs` と `rational.rs` の両方」で
  乗数を割ることを求めたが、所見2(a) の消去の記録の共有で `rational.rs` の消去を
  削除したため、乗数は `fm.rs` の一箇所だけになった。`rational.rs` には結合の乗数が
  残らない。同じ消去を二度行わないという所見2(a) の要求を優先した。
- **ずれ2（T1' の再現）**: レビューの T1' の乱数の生成器は写しに残っていないので、
  同じ数の再現はしていない。同じ系統の二つの問い（`x == y ⊢ x == u` と
  `x == y ∧ y == z ⊢ x == u`）で前後の使用数を測った。前者は既定の上限で
  `StepsExhausted` から `Open` に戻った。後者はまだ既定の上限を超える。
- **ずれ3（表現外テストの切り方）**: 丸めを表現外の後に試す変更に合わせて、
  `same_query_with_small_limit_stops_as_steps` の上限を「最後の操作の一つ前」から
  「保存幅を超えた `Mul` の直前の操作の数」に変えた。`Mul` が記録にあることと、
  その位置で切ると `StepsExhausted` になり接頭辞が一致することを確かめる形で、
  表現外と steps の超過の区別は保っている。
- **ずれ4（`signatures.md` の更新）**: 第1.3節第4項に一時の木の予約の破棄、
  第16節に空の `Model` と表現外の区別を書いた。署名の型・引数・戻り値は変えて
  いない。
- **申し送り1（Character の行 3）**: 189,444 で既定の上限 100,000 の内では閉じない。
  取りまとめが .43 の付表と docs/todo（TODO-028 の子）に載せる。
- **申し送り2（所見10）**: 消去で作った式を丸める案は、探索の完全性の改善として
  docs/todo の TODO-028 の子に載せる。採るなら
  `deep_branching_stops_by_steps_without_recursion` の入力を別にする。
- **申し送り3（所見11）**: 探索が `Refute` の上に `Substitute`・`Cases` などを作る
  ようになったときは、`Refute` ごとに `Certificate.keys` を引き直す必要がある。
  その変更の担当への前提として残す。
- **申し送り4（所見5 の残り）**: 差分の閉路の歩き・区間の鍵の反復・整数の小数の
  鍵の反復は数えるようにした。長さに比例する他の走査で数えていないものは、.43 の
  照合表の付表で確かめる。
- **触るファイル**: 依頼の「触るファイル」の制約はこの処置には無い。`signatures.md`
  の説明だけを変え、署名は変えていない。

## 取りまとめの確かめと判断

- 乗数を割った証明書は Lean の `LinearStep.check`（`linearCombination`）が非負の
  任意の乗数を受理する形であり、既存の `check_certificate` が全て受理した。
- 消去の記録を渡した `rational::solve` は、記録の最後の式が全て零で上端が非負で
  あることを確かめてから後ろ向きの代入をする。丸めた消去の記録を使う場合も、
  丸めた式の解は元の事実の解である（各係数を最大公約数で割り、上端を負の無限大の
  向きに丸めているため）。
- 一時の木の予約の破棄は、`with_meter` の終わりの一括の破棄と同じ `destroy` の
  遷移を使う。使用数と予約数の和は、破棄した時点で予約が減る。

## 作業末の検査（取りまとめ、群 F を閉じる検査）

- work: `scripts/check.sh --level work --base c77e18a24ca59bed1f1753fabbe92496b8c90d17 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally,release_stack`。`selected checks passed`。
- 追加の関数（`KeyTable::earlier_duplicates`・`destroy_reserved`）は `pub(crate)` で、公開の署名は変わっていないことを取りまとめが確かめた。
- DeepSeek の所要: 1,585 秒、出力 162,167 トークン（キャッシュの読み 40,392,448）。
