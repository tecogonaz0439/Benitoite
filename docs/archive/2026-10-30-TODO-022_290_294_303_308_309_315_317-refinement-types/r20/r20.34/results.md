# R20.34 候補の割当・結果

## 基準

- 基準のコミット（B_WORK）: `7f690750bb3fcfb433f4a5ee9edfbac017824b4d`
- 作業ブランチ: `m014/r20.34`
- `<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしていない。読むだけの `git status`・`git diff`・`git log` を使った。
- 変えたファイル:
  - 新 `crates/benitoite/src/proof/realize.rs`（271 行。候補の組み立てと `#[cfg(test)] mod tests`）
  - `crates/benitoite/src/proof/search/mod.rs`（2,878 行。開いた枝で候補を組み立てる）
  - `crates/benitoite/src/proof/mod.rs`（23 行。`pub mod realize;` の一行）
- 変えたファイルの SHA-256:
  - `proof/realize.rs`: `595a656fc90b9ad9878bb6ee12e5f8f4bf9b470b34097b0eb4c977763fa36379`
  - `proof/search/mod.rs`: `8ef36d35e4c0bef000086ff0d9c31b25711246a4cf2217c864d18c2125bb5ac5`
  - `proof/mod.rs`: `694fd0f07e017d399166287ee0b61bc88a3d39ffd6b751cd814438c5e3f75a4e`

## 実装の概要

- 新 `proof/realize.rs` に `candidate_from_model`（`pub(crate)`）を置いた。算術の段（`close_branch`）が返した整数の割当（鍵の番号と値）を、探索の鍵の表の項と値の組（`Candidate::keys`）にする。鍵の表の位置の順に項を並べ、同じ項が重複して現れる位置（線形化が列を零にする位置）にも同じ値を置く。
- 値の無い鍵を 0 で埋めない。割当に無い位置、鍵の表の範囲外の位置、同じ位置に二つの値を置く割当は、候補を作らずに `None` を返す。呼ぶ側（探索）は空の候補と理由 `UnrealizedReason::UnconstrainedAtom` を返す（`open_candidate`）。この理由は「実現の前の理由」であり、実際に実現できるかは .35 の反例の実現が閉じた評価で決める。
- 返す前に、割当が枝の線形の事実を全て満たすことを事実ごと・係数ごとに確かめる（`model_satisfies`）。零の係数は比較だけを数え、非零の係数は固定幅の乗算と加算を `coefficient::binary` で行い、保存幅を超えたら「満たさない」として候補を作らない。位置ごとの値の表の作成、割当の一組の読み出し、鍵の複製、確認の比較・乗算・加算を `Phase::Search` で一つずつ数える（signatures.md 第1.3節）。
- 探索の葉（`proof/search/mod.rs`）は、`close_branch` が `ArithOutcome::Model` を返したら割当を保持し、登録済みの補題の葉を足せなかったときに `candidate_from_model` で候補を組み立てて `SearchResult::Open(candidate)` を返す。葉を足せたときは割当を捨て、次の葉で新しい鍵の表と事実で算術をやり直す（補題の葉は鍵を足すため）。
- 算術・検査器（`proof/kernel/`）は変えていない。群 F の実装（`proof/arith/`）も書き換えていない。候補は既存の `ArithOutcome::Model` の値だけを使い、割当を作れない枝（有理数の解しか無い、分枝が steps で止まった）は値を作らずに空の候補と理由を返す（steps で止まった場合は `SearchResult::Stopped`）。
- 「枝の literal の一覧」は、署名（signatures.md 第6節）の `Candidate` が `keys: Vec<(Term, i128)>` と `reason` だけを持つため、枝の線形の事実の鍵の項（重複を含む）と値の一覧として実装した。署名を変えず、枝の原子（literal）は候補に持たせていない。この読みは「計画からのずれと申し送り」に書く。

## 完了条件

### 1. `proof::realize::tests::candidate_satisfies_branch_linear_facts`

**達成。**

```text
$ cargo test -p benitoite --lib -- --exact proof::realize::tests::candidate_satisfies_branch_linear_facts

running 1 test
test proof::realize::tests::candidate_satisfies_branch_linear_facts ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1706 filtered out; finished in 0.00s
```

前提 `x + y ≤ 2 ∧ 1 ≤ x ∧ 1 ≤ y`・結論 `false` の枝は x = y = 1 という整数の解を持ち、閉じない。探索は開いた枝の割当を、鍵の項の順（`x`・`y`・`x`・`y`）と値（どれも 1）の組として返す。テストは次を確かめる。

- `SearchResult::Open` の候補の `keys` が `[(x, 1), (y, 1), (x, 1), (y, 1)]` である（重複した鍵の位置にも同じ値が付く）。
- 候補の値だけで、枝の三つの線形の事実 `[1,1,0,0]·v ≤ 2`・`[-1,0,0,0]·v ≤ -1`・`[0,-1,0,0]·v ≤ -1` を全て満たす。
- 終わりの予約数が 0 である。
- 位置 2・3 の値を欠いた割当 `[(0, 1), (1, 1)]` を `candidate_from_model` に渡すと `None`（候補を作らない）になる。位置 2・3 は三つの事実の係数が零なので、0 で埋めると事実の確認では捕まらない。この対照が「割当を作れない鍵を 0 で埋める」実装を落とす。

## 途中の検査

```text
$ cargo test -p benitoite --lib proof::realize

running 1 test
test proof::realize::tests::candidate_satisfies_branch_linear_facts ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1706 filtered out; finished in 0.00s
```

参考として、探索を含む `proof::` の全体と、lib の全体も実行した。

```text
$ cargo test -p benitoite --lib proof::

test result: ok. 131 passed; 0 failed; 8 ignored; 0 measured; 1568 filtered out; finished in 0.22s
```

```text
$ cargo test -p benitoite --lib

test result: ok. 1675 passed; 0 failed; 32 ignored; 0 measured; 0 filtered out; finished in 99.87s
```

`.33` の取り込みの後の lib は 1674 passed・32 ignored だったので、この単位で足したテストの 1 件だけが増えている。8 ignored は既存の長いテストであり、この単位は長いテストを足していない。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
   開いた枝の整数の割当が、探索の `SearchResult::Open` の候補として、枝の鍵の項の一覧（重複を含む）と値の組で返り、その値が枝の線形の事実を全て満たすことを守る。これは .35 の反例の実現が読む候補の契約である。加えて、値の無い鍵を 0 で埋めずに候補を作らないことを守る（起こりやすい弱め方）。
2. **どんな現実的な退行があれば、そのテストは失敗するのか。**
   `ArithOutcome::Model` を無視して空の候補を返す、鍵の表の位置ではなく別の順で項を並べる、重複した鍵を一つにまとめる、位置の値を別の位置へ写す、有理数の解を丸めて候補にする、返す前の確認を省いて事実を満たさない割当を返す、のいずれかで `keys` の比較か事実の確認が落ちる。値の無い鍵を 0 で埋める実装は、位置 2・3 の対照の `is_none` が落ちる。
3. **既存のテストがその失敗を捕まえないのはなぜか（一つの契約には主となるテストを一つ置き、似たテストは表の形のテストの行にする）。**
   `.33` の `integer_model_is_returned` は算術の段の `ArithOutcome::Model` までを確かめ、探索の候補への写しを見ない。探索の既存のテストは `SearchResult::Open(_)` の形だけを照合し、`Candidate` の中身（鍵の項と値）を読まない。`.25` の段は空の候補を返すことを期待しており、候補の組み立てはこの単位で初めて入る。したがって、探索が割当を捨てても既存のテストは通る。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。**
   要さない。`candidate_from_model` は `pub(crate)` の補助で、本番の `search` がそのまま呼ぶ。テストは既存の `search`・`KeyTable::from_keys`・`pred_linear_keys`・`with_meter` と、本番と同じ `candidate_from_model` を使う。フラグ・ラッパー・テスト専用の引数は足していない。

## 共通の指示の 9 の grep

```text
$ git diff 7f690750bb3fcfb433f4a5ee9edfbac017824b4d -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'

（出力なし。終了状態 1。一致 0 行）
```

新 `realize.rs` は未追跡なので上の `git diff` には現れない。同じ正規表現を新しいファイルにも当てた。

```text
$ grep -nE '(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))' crates/benitoite/src/proof/realize.rs
207:            pred_linear_keys(&premise, &mut terms, Phase::Normalize, meter).expect("前提の鍵");
208:            pred_linear_keys(&goal, &mut terms, Phase::Normalize, meter).expect("結論の鍵");
209:            KeyTable::from_keys(terms, Phase::Normalize, meter).expect("鍵の表")
264:            .expect("候補の組み立て")
```

- 四つの `.expect` は全て `#[cfg(test)] mod tests`（135 行目から）の中である。テストのモジュールの外の一致は無い。
- `as` の数値の変換と `.clone()` は、テストのモジュールを含めて一致 0 行である。本番は `usize::try_from`・`u32::try_from` と `proof::term::clone_term` を使う。

## 局所の検査

```text
$ cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.95s
（終了状態 0）

$ cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 9.30s
（終了状態 0）

$ cargo fmt --all -- --check
（出力なし。終了状態 0）
```

共通の指示の 10 の作業末の work（`scripts/check.sh --level work`）は取りまとめが行うため、この単位では実行していない（依頼の補足「取りまとめからの補足」）。上の三つが、この単位で行う局所の検査である。

## 計画からのずれと申し送り

- **ずれ 1（「literal の一覧」の読み）**: units.md の目的は「枝の literal の一覧とともに `Candidate` として返す」と書くが、signatures.md 第6節の `Candidate` は `keys: Vec<(Term, i128)>` と `reason` だけを持ち、原子（literal）の欄が無い。署名を変えないため、枝の線形の事実の鍵の項（重複を含む）の一覧を `keys` として実装した。原子の事実は候補に持たせず、.35 の閉じた評価が問い合わせ全体を読んで判定する。文書と署名の食い違いというより、目的の文の「literal」を鍵の項と読んだ結果である。
- **申し送り 1（候補の理由）**: 探索が返す候補の `reason` は `UnconstrainedAtom` を置く。実現前の仮の理由であり、.35 は実現に失敗した理由（`NegativeMeasure`・`NonEmptyCollection` など）で候補を返し直すこと。探索の候補の理由を判定に使わないこと。
- **申し送り 2（候補の鍵の範囲）**: 候補の `keys` は探索の鍵の表の全ての位置（前提・結論の線形の鍵と、足した補題の葉の鍵）を並べる。開いた枝が選ばなかった選言の鍵も含みうる。.35 は問い合わせの原子にだけ現れる変数を実現しない（units.md .35 の表）ため、候補の鍵のうち変数でない項（欄の射影・測度）をどう扱うかをそこで決める。
- **申し送り 3（確認の重複）**: 割当が事実を満たすことの確認は、算術の段（`integer::analyse`）と候補の組み立ての両方で行う。依頼の補足「返す前に一つずつ確かめる」に従ったもので、候補の確認の仕事も steps に数える。O024 の比較（各枝の再消去）には影響しない。
- **申し送り 4（検査器の変異の行）**: 検査器の受理の条件を変えていないので、新しい変異の行は足していない。この単位は探索の候補の組み立てだけを変え、証明書の節と受理の条件に触れていない。
- **申し送り 5（長いテスト）**: この単位が指定する長いテストは無い。既存の長いテスト（8 ignored）は実行していない。
- **申し送り 6（分枝の候補）**: `close_branch` が分枝の後に返す `Model` は、子の枝の事実（`鍵 ≤ cut` など）を足した枝の割当である。親の枝の事実は子の事実に含まれるので、候補は親の枝の事実を満たす（組み立ての確認で確かめる）。証明書の受理とは独立である。
- **食い違いの報告**: 依頼文の写しと `units.md`・`detail.md`・`signatures.md` の間に、完了条件を妨げる食い違いは見つからなかった。上のずれ 1 は目的の文と署名の読みの差である。

## 取りまとめの確かめと判断

- ずれ（「枝の literal の一覧」を線形の事実の鍵の項で代えた）は受け入れた。署名の `Candidate` は鍵の割当と理由だけを持ち、R20.35 の `realize` は元の問い合わせを受け取って閉じた評価で確かめるので、literal の一覧は要らない。

## 作業末の検査（取りまとめ）

- work: `scripts/check.sh --level work --base 7f690750bb3fcfb433f4a5ee9edfbac017824b4d --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`。
- DeepSeek の所要: 767 秒、出力 75,043 トークン（キャッシュの読み 11,946,496）。
