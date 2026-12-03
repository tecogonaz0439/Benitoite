# RV-R30.32 性能の対策のレビュー

2026-11-18。レビュー担当: Codex。対象は `2ce82fb5a..m014/r30.32` の `048677829` と `4c39966d3`（レビュー時の HEAD）である。要求起点の一括計算、範囲引数の借用、篩の評価環境、標準の本体の到達計算と CLI・脱糖への接続を確認した。リポジトリの AGENTS.md に従い、三つの担当へ読み取りと限定実行を分担し、所見を照合した。`private/AGENTS.md` はこの作業木にはなかった。

ソース・試験・git は変更していない。lib と統合テストの全件、Lean のビルド、性能測定は実行していない。本書の `<repo>` はリポジトリの根、`<input>` は依頼で指定された作業木外の一時入力ディレクトリを表す。一時入力への参照を証拠の保存先とはせず、必要な入力の全文と出力を本書に記載する。

## 結論

**条件付き可**。重・中の不具合は見つからなかった。所見1・2の文書とテストの整理を、R30 全体の受け入れまでに行うことを条件とする。所見3は今回の受け入れを妨げない。

要求起点の伝播と篩の評価の変更には、意味保存の破れを見つけなかった。標準の本体の到達計算についても、辞書の引数・上位辞書・`try … or die` の Show、脱糖の挿入、定数・getter・tester・ハンドラ・外部関数・試験関数・文書例・篩の検査計画を追い、必要な標準定義の脱落は確認できなかった。これは精読と限定実行の結果であり、全入力についての証明ではない。Lean の実入口より多く受理する反例も見つからなかったが、Lean との実行比較は今回行っていない。

## 所見の一覧

| # | 重さ | 場所 | 要旨 | 確度 |
|---|---|---|---|---|
| 1 | 軽 | `docs/design/02-impl/02-05-typechecker.md:46`・`:124`、`02-01-pipeline.md:73` | 設計書は標準を含む全本体の検査を記述したままで、CLI の到達範囲による省略と一致しない。新しいコメントの参照見出しも一致しない。 | 文書とコードで確定 |
| 2 | 軽 | `crates/benitoite/src/pipeline.rs:239`、`typeck/reachable.rs:234` | 新テストだけが使うラッパーを追加している。テストのコメントも、実際には行わない実行結果の比較まで約束している。 | コードと規約で確定 |
| 3 | 情報 | `crates/benitoite/src/typeck/reachable.rs:100`・`:146` | 到達計算は各巡で既検査分を含む密な表と辞書を走査し直す。大きな利用者入力での費用は今回未計測である。 | 反復構造はコードで確定、性能への影響は未計測 |

## 所見の詳細

### 所見1: 設計書と CLI の検査範囲

- 場所: `docs/design/02-impl/02-05-typechecker.md`「検査の単位と手順」の手順5・6（46行以降）と必須の受理の説明（124行）、`docs/design/02-impl/02-01-pipeline.md`「検査と実行の経路」（73行）。新しい参照コメントは `crates/benitoite/src/typeck/reachable.rs:1` と `pipeline.rs:136`。
- 内容: 02-05 は標準の関数を含む本体の検査と、全定義・実装メソッドの必須の受理を無条件に記述する。02-01 も「標準ライブラリのソースに誤りがある場合はコンパイルへ進まない」とする。一方、CLI の `check`・`run`・`test` は `StdlibBodies::Reachable` を使い、未到達の標準本体は型検査・Scope の必須の受理・脱糖の対象にならない。全検査の入口を維持している点も、設計書には反映されていない。対象の二コミットに `docs/design/` の変更はない。
- 内容の補足: 新しいソースのコメントが挙げる「02-05『検査の順序』」という見出しは存在せず、現在の見出しは「検査の単位と手順」である。
- 修正案: R30 全体の受け入れまでに、宣言と定数は全て検査すること、利用者本体は全て検査すること、CLI の標準本体は到達したものに限ること、全検査の入口と既定テストを維持すること、脱糖が同じ集合に従うことを設計書に反映する。標準本体の誤りを検出する時点についても、CLI と全検査の入口を区別する。参照コメントを実在する見出しに合わせる。
- 確度: 文書とコードで確定。実行に依存しない不一致である。改造全体の終わりに設計書を反映する運用は認められているため、R30.32 の実装上の欠陥とは区別して軽とした。

### 所見2: 新テストのラッパーと保証する内容

- 場所: `crates/benitoite/src/pipeline.rs:239` の `check_text_reachable`、`crates/benitoite/src/typeck/reachable.rs:234` 以降の `reachable_checks_called_bodies_and_skips_the_rest`。
- 内容: `check_text_reachable` は `#[cfg(test)]` のラッパーであり、呼び出し元はこの新テスト一つだけである。`memory_entry` と内部の検査関数を包み、本番の CLI が使う `check_reachable` 自体は呼ばない。`test-audit` の作成時の関門は、本番が必要としないラッパーを要する場合、テストを本当の境界へ移すよう定めている。
- 内容の補足: コメントは「どちらも実行の結果は同じ」とするが、全検査側では `skipped_bodies` が空であることだけを確認し、到達検査側でも脱糖・IR 検査・コンパイルまでしか行わない。実行と出力の比較は行っていない。到達した補助関数を残し、省略後もコード生成できることを確認する契約自体には価値がある。
- 修正案: テストを `pipeline` のテストモジュールへ移し、既存の `memory_entry` と本番の `check_reachable` を使ってラッパーを削除する。コメントは、実際に確かめる到達・省略・コード生成の範囲へ合わせる。実行結果の同一性は、既存の CLI・VM の振る舞いを確認する試験と役割を分け、同じ確認を重ねて増やさない。
- 確度: コードとスキルの規約で確定。本番の振る舞いの不具合ではない。
- 実行確認:

  ```console
  $ cargo test -p benitoite --lib -- --exact typeck::reachable::tests::reachable_checks_called_bodies_and_skips_the_rest
  test typeck::reachable::tests::reachable_checks_called_bodies_and_skips_the_rest ... ok
  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2112 filtered out
  ```

### 所見3: 到達計算の全表の再走査

- 場所: `crates/benitoite/src/typeck/reachable.rs:100` の反復と、146行以降の `collect`。
- 内容: 各巡で `expr_types`・`dicts`・`try_kinds`・`impls` を再走査し、既に処理した参照と辞書も待ち行列へ積み直す。`NodeMap::iter` は内部の `Vec<Option<T>>` の全スロットを走査するため、空の部分も走査対象になる。密な表の長さを N、到達の反復回数を D とすれば、その表の走査だけで O(DN) になる。利用者モジュールは先に読み込まれるため、大きな利用者入力のノード番号も標準本体の表の長さへ反映される。
- 評価: 利用者本体は全て最初に検査され、D を増やすのは標準の関数・実装の依存である。標準の集合は実行ファイルに固定され、処理済みの集合もあるので、利用者関数の数に応じて D まで増えるとはいえない。今回の精読から性能の退行とは判定しない。提示された小入力の計時は独立に再測定していない。
- 修正案: 今回の必須修正にはしない。大入力でこの部分の費用が目立つ場合に、検査した本体から新しく生じた参照・辞書だけを渡す方式か、差分を処理する待ち行列を検討する。設計変更前に、到達する標準定義が異なる入力で費用を測る。
- 確度: 再走査と計算量の構造はコードで確定。効果を打ち消す規模・入力は未計測である。

## 意味保存と到達範囲の確認

| 対象 | 確認した根拠 |
|---|---|
| 要求起点の一括計算 | 宣言の参照は現在の `owner` からの辺になり、宣言内の `pending` を空にしてから次の宣言へ移る。逆辺による和は単調であり、循環する宣言でも固定点へ達する。入口ごとの結果は分離される。欠落した宣言は従来と同種の内部エラーになる。複数の不整合がある場合の検出順は変わりうる。 |
| `RangeRefs` | 閉じた範囲は組込み参照内、隠れた範囲は従来と同じプログラムの範囲表から借用する。IO の完了時も同じ範囲を再解決する。現在の標準署名の範囲は高々2個で、上限4を超える経路は確認できなかった。 |
| `Scopes::resolve` | 状態は `(node, scope)` であり、状態数は `nodes.len() * (scopes.len() + 1)` 以下である。正常な解決は同じ状態を再訪しないので、新しい上限で正常な計画を断らない。 |
| `evaluate_layer` | `lookup_assignment` は最初の同名変数を使い、`assignment_sorts` もその像から sort を得る。先頭の像の一時置換は旧 `retain`＋`push` と評価が一致する。評価がエラーを返しても復元してから結果を返す。 |
| 辞書と通常の参照 | 型付けた名前の式は `expr_types` と解決済み参照から収集する。`DictExpr::Impl.args`、到達した標準実装と利用者実装の `supers`、`try_kinds` の `Die.show` を辿る。`Param`・`Clause` は実行時に受け取る辞書を指す。 |
| 脱糖の挿入 | 本体を必要とする `stdlib` 参照は現在の `DESUGAR_ROOTS` に含まれる。構成子は省略する関数本体を持たず、文字列補間の変換・書式は組込みを直接作る。 |
| その他の生成と実行 | 定数は本体の到達計算より先に全て検査される。getter は生成を維持し、tester の生成条件も従来と同じである。ハンドラの本体は利用者本体の検査に含まれる。外部関数は本体なしの宣言として省略集合へ入らない。`Refinement.check` の計画は専用の脱糖で作り、未到達の標準本体を要求しない。 |
| `test` と文書例 | 試験関数を選ぶ前に利用者本体を全て検査する。文書例も独立した利用者入口として検査する。試験の選択によって起点から漏れる経路は確認できなかった。 |

追加された本番コードに、失敗を表す panic、禁止された `unwrap`・添字、許可範囲外の lint の抑制、大域の可変状態、問題となる数値変換を見つけなかった。グラフと実行時の走査は明示の作業列を使う。

## 全標準本体の検査を維持する前提

`typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics`（`crates/benitoite/src/typeck/effects/tests.rs:210`）は、`STDLIB` の全非 prelude モジュールを import し、prelude は常時読み込む。`typeck::test_support::check_files` → `typecheck` → `StdlibBodies::All` → `check_bodies` を通り、全ての関数と実装メソッドの本体を検査する。`ignore` のない既定のテストである。今回の個別実行も成功した。

```console
$ cargo test -p benitoite --lib -- --exact typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics
test typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2112 filtered out
```

`pipeline::tests::u3_sources_import_names_and_record_tags_pass_check` も各標準モジュールと全体を全検査の入口で確認し、全体ではモジュール数も確かめる。脱糖とコード生成にも全標準の既存テストがある。これら後二者は今回実行していない。このため、「未到達の標準本体の誤りは全検査の既定テストで捕まえる」という前提は、単に入口を残しただけでなく、実際のテストの接続でも満たされている。

## 限定実行の記録

以下は `<repo>` から実行した。lib の全件と統合テストの全件は実行していない。上記の全標準本体と到達検査のテストに加え、次を確認した。

| コマンド | 結果 |
|---|---|
| `cargo test -p benitoite --lib -- --exact ir::required::tests::required_bases_for_all_entries_match_single_entries` | `1 passed; 0 failed; 2112 filtered out` |
| `cargo test -p benitoite --lib -- --exact ir::required::tests::required_bases_follow_lean_required runtime::refine_check::tests::environment_changes_the_result runtime::refine_check::tests::recursive_values_follow_lean` | `3 passed; 0 failed; 2110 filtered out` |
| `cargo test -p benitoite --lib -- --exact vm::tests::hidden_ranges_survive_io_wait refinterp::tests::hidden_ranges_survive_io_wait vm::tests::hidden_ranges_reach_builtin_in_order refinterp::tests::hidden_ranges_reach_builtin_in_order` | VM の2件が実行され、`2 passed; 0 failed; 2111 filtered out`。参照側の同名関数はテストの補助関数であるため、次の親テストで確認した。 |
| `cargo test -p benitoite --lib -- --exact refinterp::tests::open_ranges_match_vm` | `1 passed; 0 failed; 2112 filtered out`。参照側の範囲の順序と IO 待機を含む。 |
| `target/debug/benitoite run crates/benitoite/testdata/traits/combine-all.bnt` | 終了0、無出力。Monoid → Semigroup と String/List の辞書。 |
| `target/debug/benitoite run crates/benitoite/testdata/traits/show.bnt` | 終了0、無出力。入れ子の辞書と関数値。 |
| `target/debug/benitoite run crates/benitoite/testdata/traits/monad2-result.bnt` | 終了0。`Ok:42` 等の出力。Monad2 → Applicative2 → Functor2 とメソッド値。 |
| `target/debug/benitoite run crates/benitoite/testdata/traits/functor.bnt` | 終了0、無出力。標準と利用者の高カインド実装。 |

`try_kinds` からの Show と、その制約引数の多段到達は、次の入力でも確認した。

```text
import Benitoite.Trait
import Benitoite.Unofficial.IO.Process
function main() -> Unit uses Process.Exit
  bind result: Result[Integer, List[Option[Pair[String, Integer]]]] <- Result.Error([Option.Some(Pair("a", 7))])
  bind _ <- try result or die
end function
```

```console
$ target/debug/benitoite run <input>/dicts-nested-die.bnt
error: explicit failure exit
  --> <input>/dicts-nested-die.bnt:5:13
   |
 5 |   bind _ <- try result or die
   |             ^^^^^^^^^^^^^^^^^
   |
   = note: cause: [Option.Some(Pair("a", 7))]
```

終了状態は期待する1であり、`missing required implementation` などの内部エラーは出なかった。
