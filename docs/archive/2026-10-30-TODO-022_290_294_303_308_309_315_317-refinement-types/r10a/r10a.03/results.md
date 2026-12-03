# R10a.03 の結果

2026-11-09。腕の振り分けの表を [arms.md](arms.md) に置いた。読むだけで、ソースは変えていない。

## 1. 基準と対象

- B_WORK: `820c0bcfa37566ef008cbd4062789e7403dcaf88`
- ブランチ: `m014/r10a.03`
- 触ったファイル: `r10a/r10a.03/arms.md` と `r10a/r10a.03/results.md` の二つだけ。
- ビルドとテストは行っていない（ソースを変えないため）。実行したのは読み取りの `grep` と、表の行数を数える `python3` だけである。

## 2. 使ったコマンドと行数

リポジトリの根で実行した。

```text
cd crates/benitoite && grep -rnE '(^|[^I])Ty::Rigid \{' src | wc -l
61
cd crates/benitoite && grep -rlE '(^|[^I])Ty::Rigid \{' src | wc -l
23
cd crates/benitoite && grep -rnF 'ITy::Rigid' src | wc -l
49
cd crates/benitoite && grep -rlF 'ITy::Rigid' src | wc -l
10
```

`Constraint` は次の順で探した。

```text
cd crates/benitoite && grep -rn 'Constraint' src | wc -l
305
cd crates/benitoite && grep -rn 'Constraint::' src | grep -vE 'BuiltinConstraint|ClassConstraint|EffectConstraint|ConstraintRef' | wc -l
146
cd crates/benitoite && grep -rnE 'match (&?c|constraint|&constraint) \{' src/typeck | wc -l
13
```

13 行のうち `src/typeck/decls.rs:200` と `src/typeck/traits/collect.rs:49` は `ConstraintRef`、`src/typeck/patterns.rs:1075` は文字の match であり、`infer::Constraint` の match は 10 行である（`src/typeck/effects/special.rs` の 3、`src/typeck/solve.rs` の 7）。

表の行数は、`Ty` 61、`ITy` 49、`Constraint` 10 であり、それぞれの grep の行数と一致する。`Ty` と `ITy` の表のファイル:行は、grep の出力と順序まで一致することを `python3` で照合した。

## 3. 三つの表の振り分けごとの件数

| 表 | 基へ委ねる | 篩を保って写す | 処理系の不具合 | 迷う | 腕でない | 合計 |
|---|---:|---:|---:|---:|---:|---:|
| `Ty` | 25 | 6 | 11 | 1 | 18 | 61 |
| `ITy` | 39 | 6 | 0 | 1 | 3 | 49 |
| `Constraint` | 10 | 0 | 0 | 0 | 0 | 10 |
| 合計 | 74 | 12 | 11 | 2 | 21 | 120 |

「迷う」の 2 行は、推す案の側で数えると `Ty` は基へ委ねる 26、`ITy` は篩を保って写す 7 になる。`Constraint` の 10 行はすべて「基へ委ねる（義務を集めるだけ。判定は R10a.28）」である。

「腕でない」の 21 行の内訳は、`Ty::Rigid`・`ITy::Rigid` の構築 15、文書コメント 1、別の型の腕 5（`Ty` の表にある `ITy` の腕 4、`ITy` の表にある `Ty` の腕 1）である。grep は腕だけでなく構築も拾うため、依頼の三つの振り分けの外にこの欄を足した。

## 4. 「迷う」の行の一覧

| 表 | ファイル:行 | 関数 | 案 A | 案 B | 推す |
|---|---|---|---|---|---|
| `Ty` | `crates/benitoite/src/ir/decision/arena.rs:441` | `ty_bytes` | 基だけ数える。述語の分を数えない（単純。述語の大きさは構文の上限で抑える） | 基と述語を数える（`Pred` の計数関数を足す） | A。計数の厳密化は R10b へ送れる |
| `ITy` | `crates/benitoite/src/typeck/solve/effect_key.rs:149` | `EffectConstraintKey::new` | 述語も鍵に含める（異なる篩を持つ制約を同じ鍵にしない） | 基だけを鍵にする（簡単だが別の制約を同一視し得る） | A。重複の除去で義務を落とさない |

## 5. 計画からのずれと申し送り

### 5.1 計画からのずれ

1. **grep は腕だけを拾わない。** detail.md の R10a.03 の行は 61 行・49 行を「腕」として扱うが、実際には構築・文書コメント・別の型の腕が `Ty` で 18 行、`ITy` で 3 行含まれる。行数を grep と一致させるため、三つの振り分けの外に「腕でない」を足した。
2. **`Constraint` の match は 10 箇所である。** detail.md は数を定めていなかった。`match` ではない `if let`・`matches!`・`let ... else` は腕を要さないので表に入れず、arms.md 第3節の末尾に列挙した。
3. **交換の書き出しは `src` に無い。** 実体は `crates/benitoite/tests/desugar_export/exchange.rs` にあり、依頼の grep の範囲外である。detail.md の R10a.04 の行が「書き出しの腕」と呼ぶ箇所はこのファイルであり、61 行には入っていない。
4. **`src` の外にも腕がある。** `tests/` と `examples/` に `Ty::Rigid` の腕が 10 行ある。R10a.04 の完了条件は `cargo build -p benitoite --all-targets` なので、これらの腕も揃えないとビルドが通らない。arms.md 第5節に振り分けを置いた。
5. **型の表示に述語を描く関数がまだ無い。** `Ty`・`ITy` に `Display` の実装は無く、`show_ty` が描画の実体である。`Integer{p | 1 <= p}` の形にするには、R10a.04 で `show_ty` の `Ty::Refined` の腕と、述語を描く関数（`Pred` の表示）を足す必要がある。
6. **zonk は grep の行の外にも腕が要る。** `Solver::zonk_checked` は `ZonkHead` と `ZonkStep::Args` で型を組み立て直す。`ITy::Refined` を通すには `ZonkHead::Refined`（束縛名と述語を持つ）を足し、`ZonkStep::Args` の組み立てにも腕を足す。grep に出るのは 339 行目と 398 行目だけである。
7. **保の腕は述語をそのまま写す。** 「篩を保って写す」の 12 行（`Ty` 6・`ITy` 6）は、型パラメータ・範囲の具体化・zonk・表示だけであり、述語の値の番号を移さない。したがって `shift`・`bind` は使わない。番号を移すのは別名の展開（R10a.22）・捕獲（R10a.23）・依存する引数（R10a.26）である。

### 5.2 申し送り

- **R10a.04 へ**: `show_ty` の腕と述語の表示関数を足すこと。`src` の 23 ファイルに加え、`tests/coverage_export.rs`・`tests/desugar_export/exchange.rs`・`tests/desugar_export/builtins.rs`・`tests/desugar_export/named.rs`・`examples/derive_inventory/`・`examples/try_actions_inventory.rs` の腕も揃えること。交換の書き出し（`tests/desugar_export/exchange.rs`）は、篩型と依存する `FnTy` の両方に処理系の不具合を返すこと。`ir/check.rs` の 9 つの腕はすべて処理系の不具合にすること。
- **R10a.06 へ**: `Solver::zonk_checked` に `ZonkHead::Refined` と `ZonkStep::Args` の腕を足すこと。`equal_with_outer` に `(Refined, Refined)` の腕を足し、基を単一化して述語を構造の等号で比べること（正規形の一致の仕上げは R10a.28）。`Constraint::Refine` は 10 箇所すべてで集めるだけにし、`solve_pair` と `bounds` では解かないこと。`EffectConstraintKey` は推す案 A なら述語も鍵に含めること。
- **R10a.28 へ**: Equal の篩型の判定（基の単一化と正規形の述語の一致）と、`Constraint::Refine` の義務の出力への写し。
- **R10b へ**: `ty_bytes` が述語の大きさを数えないこと（迷うの案 A を選んだ場合）。また、`runtime::assert` の `substitute` は篩を保つ腕にしたが、実行時の表明が述語を見ないことは変わらない。
- **申し送りの確認**: R10a.04 の担当は、上の 5.1 の 3・4 を R10a.04 の results.md に写し、`cargo build -p benitoite --all-targets` で `src` の外の腕も確かめること。

## 取りまとめの確かめと判断

- 行数: `grep -rnE '(^|[^I])Ty::Rigid \{' crates/benitoite/src` は 61 行、`grep -rnF 'ITy::Rigid' crates/benitoite/src` は 49 行で、表の行数と一致した。
- 迷う 1（`src/ir/decision/arena.rs` の `ty_bytes`）: **案 B（基と述語を数える）を採る**。`ty_bytes` は型を複製する前に確保量を数えて上限を確かめる関数であり（設計書 02-09「一つの操作で作る値の大きさの上限」）、述語の分を数えないと複製の大きさを少なく見積もる。述語の大きさが構文で抑えられていても、置換と正規化の後の大きさは構文の上限と一致しない。`Pred` の確保量を数える非公開の関数は、`Ty` の腕を書く R10a.04 が `types/refine.rs` に足す（`And`・`Or` の連なりはループで下りる）。
- 迷う 2（`src/typeck/solve/effect_key.rs` の `EffectConstraintKey::new`）: 担当の推す案 A（述語も鍵に含める）を採る。
- 作業末の検査: 文書だけの単位なので Rust の検査を足さない（`scripts/check.sh --level work --dry-run` は文書だけの変更と表示する）。
