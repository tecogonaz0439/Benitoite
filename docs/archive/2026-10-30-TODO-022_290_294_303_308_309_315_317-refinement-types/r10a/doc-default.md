# doc_default の要否の食い違いと処置の案

2026-11-09。R10a-plan の下書き。基準は `75bae762c2af183357b9fb5da6429120068c0338`。ファイルは直さず、直す文の案だけを書く。

## 1. 食い違い

| 文書 | 対象の作業 | 求める検査 |
|---|---|---|
| AGENTS.md「テストの運用」 | 「ヒープの不変条件や安全点を越える値を変える作業」を一括 | compile_fail を含む文書テスト（doc_default）・局所の heap-verify・gc-stress と必要な `check-heap.sh` を、次の作業の前提にする前に通す |
| 07-03「四水準の責任と例外」の例外の表、第1行 | 確保・回収・ポインタの生存・根・書き込みの障壁の不変条件を変える | 関係する既定・heap-verify、doc_default、局所の gc-stress、必要な長い対象と `check-heap.sh`。改造末は最後の関係変更の成功を引用できれば繰り返さない |
| 同、第2行 | VM 等で安全点を越える値の保存を変える | 関係する heap-verify と gc-stress。GC 本体に及ぶなら check-heap。改造末に全件の特殊構成を一度 |

差は三つある。(a) AGENTS.md は安全点の行にも doc_default を求めるが、07-03 は求めない。(b) 07-03 は第1行に「関係する既定」の構成と「必要な長い対象」を求めるが、AGENTS.md は挙げない。(c) 07-03 は第2行の改造末に「全件の特殊構成を一度」を求めるが、AGENTS.md は挙げない。

## 2. compile_fail の文書テストが確かめていること（ソースで確かめた）

doc_default は `scripts/check.sh` の `cargo test --workspace --doc` である（同ファイルの `doc_default)` の行）。処理系の中の `compile_fail` は 17 個で、二つのファイルにだけある。

| ファイル | 個数 | 確かめていること |
|---|---:|---|
| `crates/benitoite/src/runtime/heap/ctx.rs` | 11 | `Heap::epoch` の閉包から `Value<'e>` を戻り値や外の変数へ持ち出せないこと（コメントの H3）、別のヒープの区間へ値を渡せないこと（H9）など、公開の層の型と寿命の印が誤った使い方をコンパイルの誤りにすること。各 `compile_fail` の隣に、正しい形が通ることを示す `no_run` の例がある |
| `crates/benitoite/src/builtins/iface.rs` | 6 | 組み込みの関数の型付きの形で、純粋な関数が待つ応答を返す・IO の口を使うといった権限の誤りと、大きさを確かめずに Rust の `String` を結果にする値の作り方の誤りが、コンパイルの誤りになること |

どちらも、公開の層の型・寿命・権限の文脈の**宣言**が誤用を型で拒むことを確かめるテストである。成否が変わりうるのは、`runtime::heap` の公開の層（`ctx.rs`・`Value`・`Slot` などの型）か `builtins/iface.rs` の宣言のマクロと文脈の型を変えたときだけである。VM が安全点の前に値を保存領域へ置く手順（`vm/` の変更）を変えても、これらの型の宣言は変わらないので、`compile_fail` の結果は変わらない。安全点を越える値の保存の誤り（保存し忘れ・読み直し忘れ）は型では拒めず、heap-verify と gc-stress が実行で捕まえる。

`scripts/check.sh` の自動の分類も 07-03 と同じ分け方である。`crates/benitoite/src/runtime/heap/*` の変更は `heap`（`lint_heap doc_default heap_checks`）と `long`・`default_lib` を選び、`runtime/*`・`vm/*`・`refinterp/*` の変更は `rust` と `long` だけを選ぶ。ただし `builtins/iface.rs` の変更は `heap` に入らず、doc_default を自動では選ばない（第4節の (3)）。

## 3. 推す案

**07-03 を正とし、AGENTS.md を 07-03 に合わせる。** 理由: (1) AGENTS.md「テストの運用」自身が「検査方針の正は 07-03」と定めている。(2) 上の読みのとおり、安全点の保存の変更は compile_fail の結果を変えないので、doc_default を足しても誤りを捕まえる力が増えず、作業ごとに文書テストの全件の時間だけが増える。(3) 07-03 が求める「関係する既定」「必要な長い対象」「改造末の全件の特殊構成」は、AGENTS.md の要約から落ちている条件であり、落としたままだと担当が少ない検査で済ませうる。

退けた案: AGENTS.md に合わせて 07-03 の第2行へ doc_default を足す。安全点の変更で compile_fail の結果が変わる経路が無いので、検査の意味が無い。

## 4. 直す文の案

(1) AGENTS.md「テストの運用」の該当の段落を次に置き換える。

> - ヒープの検査の要否は 07-03「四水準の責任と例外」の例外の表に従う。確保・回収・ポインタの生存・根・書き込みの障壁の不変条件を変える作業は、関係する既定・heap-verify の構成、compile_fail を含む文書テスト（doc_default）、局所の gc-stress、必要な長い対象と `check-heap.sh` を、次の作業の前提にする前に通す。VM などで安全点を越える値の保存を変える作業は、関係する heap-verify と gc-stress を通し（GC の本体に及ぶなら `check-heap.sh` も）、改造末に全件の特殊構成を一度実行する。runtime::heap の公開の層の型と寿命、または組み込みの関数の型付きの形（`builtins/iface.rs`）を変える作業は、doc_default も通す。形式化は Lean を先行し、Rust と Lean の接続を閉じる区切りと最終の関係状態で `check-formal.sh` 全体を通す。済んだ結果の引用条件は 07-03 に従う。

（最後の二文は今の段落の後半をそのまま保つ。）

(2) 【別の問い】次は第1節の食い違いの処置ではなく、新しい規則の追加である（再開1、[RV-R10a-plan](../reviews/RV-R10a-plan.md) 情2）。設計者へは (1) と別に問う。採らなくても (1) は成り立つ。07-03「四水準の責任と例外」の例外の表の第1行の後に、次の行を足す。

> | runtime::heap の公開の層の型・寿命の印、または組み込みの関数の型付きの形（`builtins/iface.rs` の宣言のマクロと文脈の型）を変える | doc_default（compile_fail を含む文書テスト）。heap の公開の層なら第1行の検査も | 最後の関係変更に対する成功を引用できれば繰り返さない |

(3) `scripts/check.sh` の自動の分類は、`builtins/iface.rs` の変更で doc_default を選ばない。直すかは (2) の採否とあわせて設計者が決める。直す場合は、`crates/benitoite/src/builtins/iface.rs` の場合分けに `select_check heap` ではなく doc_default だけを選ぶ単位を足す案になる（policy_selftest の期待も同じ変更で直す。07-03 と check.sh を同じ変更で保守する規則に従う）。本改造の R 段では、iface.rs を変える作業（R30・R40 で組み込みを足す作業）の work に `--only` で doc_default を名指しすれば足り、check.sh を直さなくても進められる。

## 5. R 段への当てはめ

| 段 | ヒープの検査の当てはめ（推す案のとき） |
|---|---|
| R10a | 型表現・構文・名前解決・制約・IR の表現だけを変え、`runtime/heap`・`vm`・`builtins/iface.rs` を変えない計画である（[detail.md](detail.md) 第4節）。ヒープの例外の行に当たらないので、heap-verify・gc-stress・doc_default・check-heap は対象外とし、その根拠を各作業の results.md に書く |
| R30 | 範囲付きの値の保持・VM・組み込みを変えるので第2行（heap-verify・gc-stress）。iface.rs に組み込みを足すなら doc_default を `--only` で名指し |
| R40 | 標準本体と組み込みを足すなら doc_default を名指し |
| V10 | change の doc_default（既定の全件）と、安全点の行の「全件の特殊構成を一度」 |
