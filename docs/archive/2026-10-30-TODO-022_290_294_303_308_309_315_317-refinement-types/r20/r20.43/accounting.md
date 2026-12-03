# R20.43 全処理の計上の照合表

2026-11-14。R20.43 の成果物である。基準のコミット（B_WORK）は
`b557dfff241e292f5f46718efb8903b8f134c151`（ブランチ `m014/r20.43`）。`<repo>` は
作業ディレクトリの根を指す。行番号は B_WORK の `crates/benitoite/src/proof/` の
ソースの行である。この単位は `crates/benitoite/src/proof/` を変えない。

この表は、[l30/l/r20-contract.md](../../l30/l/r20-contract.md) の「全実作業との照合を
受け持つ読者」の 11 行を、Rust の実装の関数と行に対応づける。あわせて付表 A に
`src/proof/` の全ての `loop`・`while`・`for` を、付表 B に計上器を受け取らない
公開の関数を置く。付表 C に、計上の外にある可変長の仕事と、これまでの群から
この単位へ回された費用の申し送りを置く。

## 1. 11 行の照合表

| # | 処理・読者（r20-contract の行） | Rust の実装（ファイル:関数:行） | 基本操作への対応 | 判定 |
|---:|---|---|---|---|
| 1 | 入力 I・証明書 C の読取り | `decide.rs` の `inspect`（162 行）が `pred_size`（`term.rs` 181 行）と `check_sorts`（`term.rs` 233 行）で前提と結論を読む。`kernel/certificate.rs` の `check_certificate_list`（278 行）と `check_certificate`（488 行）が証明書を読む。`certificate.rs` の `validate`（623 行）が三つの配列の節を読む。 | 述語と項の節、位置（`None` を含む）、証明書の節点・辺・要素を一つずつ `Operation::Node`・`Operation::Element` で数える。steps が先に尽きたら `StepsExhausted`、読み終えた不正は `Malformed` にする。 | 済み。付表 A の `inspect`・`check_certificate_list`・`check_certificate`・`validate` の行。 |
| 2 | 名前比較・ハッシュ/鍵の同定 | `term.rs` の `compare_bytes`（669 行）、`hash_bytes`（786 行）。`builtin/field.rs` の `names_text_equal`（454 行）、`builtin/schema.rs` の `texts_differ`（352 行）。`keys.rs` の `lookup`（257 行）と `earlier_duplicates`（286 行）。 | 文字列・bytes・構成子の字面は byte ごとに `ReadByte`・`CompareByte` を数え、最初の異なる byte で止まる。鍵の同定は `term_eq` の構造比較で数え、hash だけで同じ項とみなさない。 | 済み。付表 A の同名の行。`Hasher::write_usize` が長さをホストの `usize` の幅で書く点は付表 C の 10。 |
| 3 | lookup・参照の変換 | `keys.rs` の `lookup`（257 行）と `earlier_duplicates`（286 行）。`kernel/certificate.rs` の `get`（145 行）・`column`（177 行）・`rebuild`（202 行）。`CertificateTree` の `refutation`・`certificate`・`equality`（562・568・574 行）。 | 訪れた鍵・節点・辺を数える。番号から `usize` への変換は `usize::try_from` で行い、範囲外は `Malformed` にする。`BTreeMap` の照会（`realize.rs` の 300・389・588 行）は一回の `CompareWord` として数える（付表 C の 7）。 | 済み。付表 A の `lookup`・`earlier_duplicates`・`get`・`column`・`rebuild` の行。 |
| 4 | 正規化・係数 merge | `nnf.rs` の `linearize`（163 行）、`normalize`（355 行）、`nnf_to_pred`（628 行）。`linear_step.rs` の `check_combine`（65 行）、`check_round`（131 行）。`keys.rs` の `conjuncts`（39 行）、`of_conjuncts`（81 行）。 | 項・述語・鍵・NNF の節を一つずつ数え、係数の和・積・比較は固定幅の一演算として数える。長さの違う列は規則に応じて `Malformed` か `Ok(None)`、保存幅の外は `CoefficientRepresentation` にする。 | 済み。付表 A の同名の行。 |
| 5 | clone・共有 prefix | `term.rs` の `clone_term`（158 行）、`clone_pred`（168 行）。`search/mod.rs` の `copy_lemma`（411 行）、`copy_leaf`（444 行）。`certificate.rs` の `validate`（623 行）が共有の節を断る。 | 項・述語の複製は節ごとに `Element` を数える。証明書は木に限り、各節は一度だけ参照される。共有の prefix は `CertificateTree` の節を再利用せず、必要な写しを数える。 | 済み。付表 A の `clone_term` は `term.rs` の `rebuild_term`（888 行）等と同じ数え方。 |
| 6 | DNF/FM・整数分枝・捨てる規則 | `search/mod.rs` の `search`（1083 行）、`run`（724 行）、`discard_trial`（271 行）、`wrap_trial_steps`（241 行）。`arith/difference.rs` の `close_difference`（78 行）、`arith/fm.rs` の `close_fourier_motzkin`（187 行）と `eliminate`（387 行）、`arith/integer.rs` の `branch_and_bound`（302 行）。 | 候補の生成・係数の演算・参照・枝への追記・枝の終了を数える。捨てる試行の仕事も、枝を戻す前後で計上器に残す。選言の展開は二つの試行が閉じないときだけ行う。 | 済み。付表 A の同名の行。費用の申し送りは 4.3〜4.5。 |
| 7 | 一時の正確な算術 | `wide.rs` の `from_i128`（45 行）、`mul`（162 行）、`compare`（278 行）と、`coefficient.rs` の `binary`（47 行）、`neg`（84 行）、`store`（100 行）。 | 語の読取り・加算・乗算・比較を一つずつ数える。保存する係数は `store` で `i128` に収まることを確かめ、収まらなければ `CoefficientRepresentation` にする。 | 済み。付表 A の `wide.rs` と `coefficient.rs` の行。 |
| 8 | 反例候補の実現確認 | `realize.rs` の `realize`（255 行）、`realize_key`（300 行）、`remember`（389 行）、`build_string`（511 行）、`predicate_variables_are_realized`（588 行）。 | 鍵の割当・値の構成・文字列の文字と byte・前提と結論の閉じた評価を数える。実現できない候補は `Unproved` のままにする。 | 済み。付表 A の同名の行。`BTreeMap` の照会は付表 C の 7。 |
| 9 | 証明書の書込み | `certificate.rs` の `push_refutation`（421 行）、`push_certificate`（456 行）、`push_equality`（509 行）、`discard_reservations`（405 行）。`search/mod.rs` の `wrap_trial_steps`（241 行）と `assemble`（668 行）。 | 節の生成は `create(Cleanup::StackEntry)` で使用数と予約数を同時に確保する。結果に残らない中間の木は `discard_reservations` で節ごとに破棄する。独立の証明書量上限は置かない。 | 済み。付表 A と付表 C の 4・5。 |
| 10 | 独立検査 | `kernel/certificate.rs` の `check_certificate`（488 行）と `check_certificate_list`（278 行）、`kernel/refute.rs` の `walk`（138 行）、`kernel/eq.rs` の `check_eq_with`（84 行）と `rewrite_position`（257 行）。 | 元の前提・結論・証明書だけから鍵・NNF・枝を再計算し、全参照と各有限規則を再検査する。探索の trace・鍵の表・NNF を入力に取らない。 | 済み。付表 A の `kernel/` の行。 |
| 11 | rollback・明示スタック・終了 | `steps.rs` の `with_meter`（146 行）と `rollback_all`（280 行）、`search/branch.rs` の `leave`（173 行）、`kernel/branch.rs` の `leave`（196 行）、`search/mod.rs` の `discard_trial`（271 行）と `cleanup`（358 行）。 | 生成時の個別予約を使用済みへ移す。停止した接頭辞の予約を失わず、`with_meter` の終わりに Lean の `pending` の順で一度ずつ破棄する。解放のためだけの独立上限は置かない。 | 済み。付表 A の `rollback_all`・`leave`・`cleanup` の行。 |

## 2. 付表 A: `src/proof/` の全ての `loop`・`while`・`for`

`#[cfg(test)] mod tests` の外の 267 個のループを、ファイルと関数ごとにまとめた。
行番号はループの開始行である。分類は次の四つである。

- **計上**: 反復ごとに `StepMeter::work`・`work_many`・`create`・`destroy` を呼ぶか、
  それらを呼ぶ補助（`pred_eq`・`term_eq`・`key_eq`・`key_cmp`・`conjuncts` など）を
  呼ぶ。理由の欄に補助の名前を書いた。
- **定数**: 反復の回数が Lean の登録表（比較・sort・測度・類・規則）や固定の子の
  数（高々二つ）で決まり、入力の長さに依らない。登録表の内側で行う生成・比較は
  別に数える。
- **補助**: 反復そのものは O(1) で、要素の生成・比較・破棄の側で数える
  （signatures.md 第1.3節第4項の「生成を数え、個別の予約を持たない」に当たる）。
- **計上器**: `StepMeter` 自身の実装（`work_many`・`rollback_all`）。

| ファイル | 関数 | 行 | 分類 | 数え方・数えない理由 |
|---|---|---|---|---|
| `arith/difference.rs` | `close_difference` | 96, 105, 190, 194, 195, 206, 219, 242, 252, 254, 300, 316, 341 | 計上 | 節点・辺・緩和の各操作を数える。 |
| `arith/fm.rs` | `close_fourier_motzkin` | 204, 222, 227, 237, 288 | 計上 | 事実・行・係数を数える。 |
| `arith/fm.rs` | `active_keys` | 354, 358, 361, 372 | 計上 | 幅・行・有効な鍵ごとに数える。 |
| `arith/fm.rs` | `eliminate` | 395, 403, 408, 413, 421, 450, 451, 539, 542 | 計上 | 行と係数の要素、結合の演算を数える。 |
| `arith/fm.rs` | `combine` | 622 | 計上 | 係数の語ごとに数える。 |
| `arith/fm.rs` | `close_with_row` | 726, 741, 765, 805, 831, 866 | 計上 | 行・係数・証明書の節を数える。 |
| `arith/integer.rs` | `round_linear` | 69, 86 | 計上 | 係数ごとに数える。 |
| `arith/integer.rs` | `gcd_with` | 116 | 計上 | 除算と剰余を数える。 |
| `arith/integer.rs` | `analyse` | 163, 176, 192 | 計上 | 係数と幅を数える。 |
| `arith/integer.rs` | `unify` | 237 | 計上 | 係数と解を数える。 |
| `arith/integer.rs` | `satisfies` | 265, 269 | 計上 | 事実と係数を数える。 |
| `arith/integer.rs` | `branch_and_bound` | 323 | 計上 | 課題・分枝・証明書の節を数える。 |
| `arith/integer.rs` | `split_right` | 662 | 計上 | 係数ごとに `neg`・`binary` が数える。 |
| `arith/integer.rs` | `materialize` | 688, 691 | 計上 | `copy_fact` が係数を数える。 |
| `arith/integer.rs` | `copy_fact` | 706 | 計上 | 係数の要素を数える。 |
| `arith/integer.rs` | `discard_facts` | 726, 728 | 計上 | 事実と係数を数える。 |
| `arith/integer.rs` | `take_back_fact` | 753 | 計上 | 係数の要素を数える。 |
| `arith/integer.rs` | `copy_staging` | 771 | 計上 | 節ごとに写しと生成を数える。 |
| `arith/integer.rs` | `copy_step` | 856 | 計上 | 乗数と係数を数える。 |
| `arith/integer.rs` | `copy_linear` | 883 | 計上 | 係数の要素を数える。 |
| `arith/interval.rs` | `close_interval` | 68, 75, 81, 165 | 計上 | 幅・事実・係数を数える。 |
| `arith/interval.rs` | `close_with` | 208 | 計上 | 幅の係数を数える。 |
| `arith/rational.rs` | `solve` | 154, 159 | 計上 | 段と係数を数える。 |
| `arith/rational.rs` | `back_substitute` | 186, 192, 197, 209 | 計上 | 係数と代入の演算を数える。 |
| `builtin/field.rs` | `field_candidates` | 137, 215 | 定数 | 比較の登録表と Float の類の登録表（入力に依らない）。内側の生成は `compare_pred`・`field_transfer` が数える。 |
| `builtin/field.rs` | `measured_candidates` | 249 | 定数 | 7 測度の登録表（入力に依らない）。各節の生成は `measure_term`・`equal` が数える。 |
| `builtin/field.rs` | `float_field_relation` | 276 | 定数 | Float の類の登録表（入力に依らない）。各節の生成は数える。 |
| `builtin/field.rs` | `constructor_field_relation` | 296 | 計上 | 構成子の列は入力の長さ。各反復で `constructor_is`・`predicate_iff`・`conjunction` が数える。 |
| `builtin/field.rs` | `member_name` | 421 | 計上 | 構成子の列は入力の長さ。`names_equal` が字面の byte を数える。 |
| `builtin/field.rs` | `names_text_equal` | 463 | 計上 | byte ごとに `ReadByte`・`CompareByte` を数える。 |
| `builtin/mod.rs` | `any_pred_eq` | 120 | 計上 | 候補ごとに `pred_eq` が数える。 |
| `builtin/schema.rs` | `measure_nonnegative` | 172 | 計上 | 引数の列は入力の長さ。各節の生成を数える。 |
| `builtin/schema.rs` | `boolean_apart` | 191 | 定数 | `false`・`true` の二値（入力に依らない）。 |
| `builtin/schema.rs` | `compare_complement` | 227, 236 | 定数 | 比較の登録表と sort の登録表（入力に依らない）。 |
| `builtin/schema.rs` | `texts_differ` | 361 | 計上 | byte ごとに `ReadByte`・`CompareByte` を数える。 |
| `builtin/schema.rs` | `same_observation` | 516 | 定数 | 観測の 16 sort の登録表（入力に依らない）。 |
| `builtin/schema.rs` | `scalar_order` | 599, 600, 604, 605 | 定数 | 順序と等号の規則の登録表（入力に依らない）。 |
| `builtin/schema.rs` | `character_compare` | 693 | 定数 | 比較の登録表（入力に依らない）。 |
| `builtin/schema.rs` | `float_compare_class` | 772, 773 | 定数 | 幅と類の登録表（入力に依らない）。 |
| `certificate.rs` | `discard_reservations` | 409 | 計上 | 予約ごとに `destroy_reserved` を呼び、使用数を一つ増やす。 |
| `certificate.rs` | `push_refutation` | 438 | 定数 | 子は高々二つ（固定）。節の生成は `meter.create` が数える。 |
| `certificate.rs` | `push_certificate` | 473 | 定数 | 子は高々二つ（固定）。節の生成は `meter.create` が数える。 |
| `certificate.rs` | `push_equality` | 526 | 定数 | 子は高々二つ（固定）。節の生成は `meter.create` が数える。 |
| `certificate.rs` | `validate` | 647, 653, 664, 670, 693, 699, 717, 723, 730 | 計上 | 配列の節と子を一つずつ読み、`meter.work` で数える。 |
| `closed.rs` | `eval_pred_in` | 167 | 計上 | 待ちの節ごとに `meter.work` で数える。 |
| `closed.rs` | `eval_term_in` | 255 | 計上 | 待ちの節ごとに `meter.work` で数える。 |
| `closed.rs` | `eval_term_in` | 346, 405, 418, 454 | 補助 | 評価済みの値の並びを戻す。各要素は訪問時に数えてある。 |
| `closed.rs` | `term_is_closed` | 662 | 計上 | 節ごとに数える。 |
| `closed.rs` | `lookup_assignment` | 755 | 計上 | 代入の各組を読み、比較を数える。 |
| `closed.rs` | `assignment_sorts` | 829, 853 | 計上 | 述語と項の節ごとに数える。 |
| `closed.rs` | `eval_atom` | 1030 | 計上 | 文字列の文字ごとに数える。 |
| `closed.rs` | `measure_value` | 1370 | 計上 | 文字列の文字ごとに数える。 |
| `closed.rs` | `distinct_keys` | 1441, 1450 | 計上 | 位置と `key_eq` の比較を数える。 |
| `closed.rs` | `key_of_term` | 1554, 1636 | 計上 | 項の節と位置を数える。 |
| `closed.rs` | `canonical_set` | 1702 | 計上 | `insert_unique`・`sort_keys` が比較を数える。 |
| `closed.rs` | `canonical_map` | 1717, 1720 | 計上 | `key_eq`・`sort_pairs` が比較を数える。 |
| `closed.rs` | `insert_unique` | 1743 | 計上 | `key_eq` が比較を数える。 |
| `closed.rs` | `sort_keys` | 1759, 1761 | 計上 | `key_cmp` が比較を数える。 |
| `closed.rs` | `sort_pairs` | 1784, 1786 | 計上 | `key_cmp` が比較を数える。 |
| `closed.rs` | `key_cmp` | 1843 | 計上 | 鍵の byte と要素を一つずつ数える。 |
| `closed.rs` | `compare_byte_slices` | 1984 | 計上 | byte ごとに `CompareByte` を数える。 |
| `closed.rs` | `normalize_decimal` | 2046 | 計上 | 桁を一つ減らすごとに `Divide` を数える。 |
| `decide.rs` | `inspect` | 167, 176 | 計上 | 前提と結論の節を `pred_size` と `check_sorts` で数える。 |
| `kernel/branch.rs` | `remove_fact` | 172 | 計上 | 位置ごとに数える。 |
| `kernel/branch.rs` | `leave` | 204 | 計上 | 記録の要素ごとに破棄を数える。 |
| `kernel/certificate.rs` | `from_slice` | 93 | 計上 | 前提ごとに `conjuncts` が数える。 |
| `kernel/certificate.rs` | `get` | 154 | 計上 | 前提の鎖の節ごとに数える。 |
| `kernel/certificate.rs` | `column` | 185 | 計上 | `get` が節ごとに数える。 |
| `kernel/certificate.rs` | `rebuild` | 210 | 計上 | `conjuncts` と `of_conjuncts` が数える。 |
| `kernel/certificate.rs` | `check_certificate_list` | 294 | 計上 | 証明書の節ごとに数える。 |
| `kernel/certificate.rs` | `check_certificate` | 495 | 計上 | 前提ごとに `conjuncts` が数える。 |
| `kernel/eq.rs` | `check_eq_with` | 97 | 計上 | 等号の節ごとに数える。 |
| `kernel/eq.rs` | `rewrite_position` | 267 | 計上 | 位置の節ごとに数える。 |
| `kernel/refute.rs` | `walk` | 148, 252 | 計上 | 反証の節ごとに数える。 |
| `kernel/refute.rs` | `split_right` | 481 | 計上 | 係数ごとに `neg`・`binary` が数える。 |
| `keys.rs` | `conjuncts` | 46 | 計上 | 述語の節ごとに数える。 |
| `keys.rs` | `of_conjuncts` | 89 | 計上 | 連言の節ごとに生成を数える。 |
| `keys.rs` | `linear_keys` | 134 | 計上 | 項の節ごとに数える。 |
| `keys.rs` | `from_keys` | 219 | 計上 | 鍵の要素ごとに数える。 |
| `keys.rs` | `lookup` | 267 | 計上 | 候補ごとに `term_eq` が数える。 |
| `keys.rs` | `earlier_duplicates` | 292, 297, 304 | 計上 | 鍵ごと・候補ごとに `term_eq` が数える。 |
| `keys.rs` | `walk_keys` | 414 | 計上 | 証明書の節ごとに数える。 |
| `linear_step.rs` | `check_combine` | 79, 86, 97, 110 | 計上 | 乗数と係数の語ごとに数える。 |
| `linear_step.rs` | `check_round` | 155 | 計上 | 係数の語ごとに数える。 |
| `linear_step.rs` | `copy_linear` | 211 | 計上 | 係数の要素を数える。 |
| `nnf.rs` | `linearize` | 172, 228, 240, 252 | 計上 | 項の節と係数を数える。 |
| `nnf.rs` | `zero_coefficients` | 285 | 計上 | 幅の係数を数える。 |
| `nnf.rs` | `key_coefficients` | 305 | 計上 | 一つの鍵の係数を数える。 |
| `nnf.rs` | `normalize` | 365 | 計上 | 述語の節と生成を数える。 |
| `nnf.rs` | `linear_to_pred` | 572 | 計上 | 係数の幅を数える。 |
| `nnf.rs` | `nnf_to_pred` | 628 | 計上 | NNF の節ごとに生成を数える。 |
| `realize.rs` | `candidate_from_model` | 56, 60, 83 | 計上 | 幅・事実・係数を数える。 |
| `realize.rs` | `model_satisfies` | 114, 119 | 計上 | 事実と係数を数える。 |
| `realize.rs` | `realize` | 261, 275, 284 | 計上 | 鍵・割当・前提を数える。 |
| `realize.rs` | `build_string` | 541 | 計上 | 文字と byte を数え、確保の前に数える。 |
| `realize.rs` | `variables_are_realized` | 579 | 計上 | 前提ごとに数える。 |
| `realize.rs` | `predicate_variables_are_realized` | 594 | 計上 | 述語の節ごとに数える。 |
| `search/atoms.rs` | `rollback_to` | 171 | 計上 | 取り消しの要素ごとに破棄を数える。 |
| `search/atoms.rs` | `build_table` | 191 | 計上 | 鍵の生成を数える。 |
| `search/atoms.rs` | `close_atom_at` | 253 | 計上 | 位置と比較を一つずつ数える。 |
| `search/atoms.rs` | `apply_leaf` | 299 | 補助 | 契機の列を回るだけで、各契機の適用は `trigger` が数える。 |
| `search/atoms.rs` | `trigger` | 336, 362, 387, 403, 423, 441, 462, 487, 510 | 補助 | 候補の列の生成は `schema::candidates` が数え、各候補の検査は `candidate_has_key`・`contains_atom`・`try_candidate` が数える。反復の移動は O(1)。 |
| `search/atoms.rs` | `try_candidate` | 557 | 計上 | 鍵の追加は `push_key`、節の生成は `push_refutation`・`create` が数える。 |
| `search/atoms.rs` | `is_applied` | 595 | 計上 | 反復ごとに `Operation::Node` と `pred_eq` を数える。 |
| `search/atoms.rs` | `float_candidate` | 867 | 補助 | 候補の生成は `schema::candidates`、検査は `try_candidate` が数える。反復の移動は O(1)。 |
| `search/atoms.rs` | `clone_arguments` | 995 | 計上 | `clone_term` が項の節を数える。 |
| `search/atoms.rs` | `candidate_has_key` | 1047 | 計上 | `term_eq` が項の比較を数える。 |
| `search/atoms.rs` | `contains_atom` | 1062 | 計上 | 述語の節ごとに `Operation::Node` を数える。 |
| `search/atoms.rs` | `positive_literal_exists` | 1110 | 計上 | 事実の位置ごとに数える。 |
| `search/atoms.rs` | `negative_literal_exists` | 1138 | 計上 | 事実の位置ごとに数える。 |
| `search/atoms.rs` | `collect_triggers` | 1220, 1225, 1270, 1311, 1330, 1349, 1361, 1365, 1396, 1400, 1434, 1435, 1475, 1499, 1515, 1527 | 計上 | 事実の位置と係数の要素を一つずつ数える。 |
| `search/atoms.rs` | `symmetry_trigger_is_useful` | 1597 | 計上 | `contains_atom` が述語の節を数える。 |
| `search/atoms.rs` | `transitivity_conclusion_is_useful` | 1669 | 計上 | `contains_atom` が述語の節を数える。 |
| `search/atoms.rs` | `float_leaf_applied` | 1741 | 計上 | `pred_eq` が述語の比較を数える。 |
| `search/atoms.rs` | `predicate_has_float_class` | 1773 | 計上 | 述語の節ごとに数える。 |
| `search/branch.rs` | `leave` | 181 | 計上 | 記録の要素ごとに `destroy` を数える。 |
| `search/mod.rs` | `close_constant_fact_at` | 137 | 計上 | 係数の比較を数える。 |
| `search/mod.rs` | `close_constant_fact` | 170 | 計上 | 事実の位置ごとに `close_constant_fact_at` が数える。 |
| `search/mod.rs` | `linear_facts` | 192, 199 | 計上 | 事実の位置と係数の要素を数える。 |
| `search/mod.rs` | `wrap_trial_steps` | 247 | 計上 | 節ごとに `push_refutation` が数える。 |
| `search/mod.rs` | `discard_trial` | 291 | 計上 | 待ちの節と事実の追加を数える。 |
| `search/mod.rs` | `copy_lemma` | 430 | 計上 | 構成子の列と名前の写しを数える。 |
| `search/mod.rs` | `copy_leaf` | 451, 457 | 計上 | 引数と参照の列を数える。 |
| `search/mod.rs` | `dense_linear` | 484, 488 | 計上 | 係数の要素を数える。 |
| `search/mod.rs` | `dense_step` | 521 | 計上 | 乗数と係数の要素を数える。 |
| `search/mod.rs` | `assemble` | 680, 691, 705 | 計上 | 中間の節を一つずつ写し、`push_*` が数える。 |
| `search/mod.rs` | `run` | 735, 748, 750, 833, 836 | 計上 | 枝の遷移・候補・証明書の節を一つずつ数える。 |
| `steps.rs` | `work_many` | 192 | 計上器 | 計上器の実装。`counted` 回を使い数へ足し、記録先へ一操作ずつ記録する。 |
| `steps.rs` | `rollback_all` | 281 | 計上器 | 計上器の実装。残った予約を新しい順に破棄する。 |
| `term.rs` | `term_hash` | 68 | 計上 | 項の節と byte を数える。 |
| `term.rs` | `pred_size` | 188 | 計上 | 述語と項の節、位置を一つずつ数える。 |
| `term.rs` | `check_sorts` | 240 | 計上 | 述語の節と項の sort を数える。 |
| `term.rs` | `run_eq` | 343 | 計上 | 項の節ごとに数える。 |
| `term.rs` | `compare_bytes` | 678 | 計上 | byte ごとに数える。 |
| `term.rs` | `write` | 736 | 補助 | `Hasher` の実装。可変長の直接の呼び出しは無い。`hash_bytes` は byte ごとに `write_u8` と `meter.work` を呼び、`write_usize` の既定の実装は固定幅の 8 byte を書くだけである。 |
| `term.rs` | `hash_bytes` | 793 | 計上 | byte ごとに数える。 |
| `term.rs` | `rebuild_term` | 888 | 計上 | 項の節と位置を数える。 |
| `term.rs` | `continue_slots` | 1126 | 計上 | 位置ごとに数える。 |
| `term.rs` | `rebuild_pred` | 1247 | 計上 | 述語の節と位置を数える。 |
| `term.rs` | `term_sort` | 1481 | 計上 | 項の節ごとに数える。 |
| `term.rs` | `check_references` | 1599 | 計上 | 項の節と参照を数える。 |
| `wide.rs` | `from_i128` | 53 | 計上 | 語ごとに数える。 |
| `wide.rs` | `to_i128` | 81 | 計上 | 語ごとに数える。 |
| `wide.rs` | `mul` | 182, 186, 215 | 計上 | 語の積と桁上がりを数える。 |
| `wide.rs` | `mul_pow10` | 271 | 計上 | 各反復の `mul` が語の積を数える。 |
| `wide.rs` | `copy_magnitude` | 329 | 計上 | 語ごとに数える。 |
| `wide.rs` | `magnitude_add` | 352 | 計上 | 語ごとに数える。 |
| `wide.rs` | `magnitude_sub` | 394 | 計上 | 語ごとに数える。 |
| `wide.rs` | `compare_magnitude` | 432 | 計上 | 語ごとに数える。 |
| `wide.rs` | `normalize` | 460 | 補助 | 先頭の零の語を取り除くだけで、各反復は O(1)。語の生成時に数えてある。 |

267 個の内訳は、計上 230・定数 18・補助 17・計上器 2 である（`eval_term_in` の
二行は主の `while` を計上、値の並びを戻す四つの `for` を補助に分けた）。
数えずに可変長の仕事をするループは 0 件である。定数の登録表の行は、反復の
回数が入力に依らないので、反復そのものを数えない。補助の行は、反復が要素を
移すだけで、要素の生成・比較・破棄の側で数えてある。

## 3. 付表 B: 計上器を受け取らない公開の関数

`#[cfg(test)] mod tests` の外の `pub fn`・`pub(crate) fn`・`pub(super) fn` のうち、
`StepMeter` を引数に取らないものを全て挙げる。`pub fn` は 39 件、`pub(crate)`・
`pub(super)` は 23 件の計 62 件である。O(1) の読み出しと、計上器そのものの関数、
判定の入口、問い合わせの構築を分ける。

### 3.1 O(1) の読み出し・生成

- `CertificateTree::new`（`certificate.rs` 396 行）は空の三つの配列を作る。
  `root`・`refutation`・`certificate`・`equality`（557・562・568・574 行）は
  `Option` と `Vec::get` の読み出し、`node_count`（607 行）は三つの長さの和である。
- `Keys::len`・`is_empty`・`get`（`keys.rs` 234・241・246 行）は長さと `Vec::get`。
- `NnfArena::new`・`get`・`len`・`is_empty`（`nnf.rs` 71・97・103・109 行）は空の
  配列の生成と `Vec::get`・長さ。
- `ProofOutcome::is_proved`（`outcome.rs` 36 行）は `Decision` の照合、
  `ReportKind::text`・`UnknownReason::text`・`UnrealizedReason::text`・
  `LimitSource::text`（127・185・205 行、`query.rs` 119 行）は定数の選択、
  `ProofOutcome::report`（137 行）は `&self` からの写しで、反例を参照で持つ
  （J-R20-12 の案 A）。`UnknownReason::from_stop`（176 行）は三つの構成子の照合。
- `StepLimit::default_limit`（`query.rs` 135 行）は定数、`for_function`（148 行）は
  一つの `Option` の照合。
- `Ticket::id`・`cleanup`（`steps.rs` 76・81 行）と `StepMeter::usage`・`remaining`
  （265・274 行）は欄の読み出し。
- `WideInt::zero`・`is_zero`・`is_negative`（`wide.rs` 37・300・305 行）は空の
  大きさと先頭の語の読み出し。
- `Elimination::stages`・`current`・`row`（`arith/fm.rs` 119・124・129 行）は
  段の並びと行の `get`。`Rational::integer`・`to_integer`（`arith/rational.rs`
  43・51 行）は固定幅の欄の読み出し。
- `SearchKeys::table`・`mark`（`search/atoms.rs` 142・147 行）、
  `search::Branch::new`・`enter`・`todo_head`・`fact`・`fact_len`・
  `linear_fact_count`（`search/branch.rs` 68・73・83・88・95・101 行）、
  `kernel::Branch::new`・`enter`・`todo_head`・`fact`・`facts`
  （`kernel/branch.rs` 72・77・86・91・97 行）は、空の配列の生成と欄・`Vec::get`
  の読み出し。
- `text.rs` の `report_kind`・`unknown_reason`・`unrealized_reason`・
  `limit_source`（60・71・79・96 行）は定数の選択。

### 3.2 計上器そのものの関数

`with_meter`（`steps.rs` 146 行）は計上器を作って `f` に渡し、`work`・`work_many`・
`create`・`destroy`（168・184・204・237 行）は一操作の遷移、`destroy_reserved`
（246 行）は番号と後始末の組による破棄である。これらは計上器の関数であり、
O(1) の規則の対象外である。`destroy_reserved` が `Ticket` を経ない点は付表 C の 4。

### 3.3 判定の入口

`decide`（`decide.rs` 48 行）と `decide_recorded`（54 行）は `StepLimit` を受け、
`with_meter` で計上器を作って判定全体を走らせる。入力の長さに比例する仕事は、
作った計上器の内側で数える。入口が計上器を受け取らないのは、R10b が問い合わせ
一つごとに新しい計上器を作る契約（J-R20-3 の案 A）による。

### 3.4 問い合わせの構築（判定の外）

`VarSorts::new`（`query.rs` 46 行）は空の `BTreeMap` を作る。`VarSorts::insert`
（51 行）と `get`（62 行）は `BTreeMap` の挿入と照会であり、鍵の数に対して
O(log n) の比較を行う。O(1) の読み出しではない。問い合わせの構築は判定の
手続きの外の仕事であり、`query.rs` の冒頭（1〜6 行）が「問い合わせを作る仕事は
判定の手続きの外にあり、steps に数えない」と定める。したがってこの二つは
判定の操作列に入らず、計上の規則の例外としてここに記す。判定の内側の
`VarSorts` の照会は `realize.rs` の 300・389・588 行で一回の `CompareWord` と
して数える（付表 C の 7）。

### 3.5 一覧の数

| 区分 | 件数 | 内容 |
|---|---:|---|
| O(1) の読み出し・生成 | 49 | 3.1 の全件（`CertificateTree` 6・`Keys` 3・`NnfArena` 4・結果と理由 7・上限 2・`Ticket` と計上器の読み出し 2・`WideInt` 3・算術の読み出し 5・探索の読み出し 13（`SearchKeys` 2・`search::Branch` 6・`kernel::Branch` 5）・`text` 4。実際の集合は重複を除いて 49） |
| 計上器そのもの | 8 | `with_meter`・`work`・`work_many`・`create`・`destroy`・`destroy_reserved`・`usage`・`remaining` |
| 入口 | 2 | `decide`・`decide_recorded` |
| 問い合わせの構築 | 3 | `VarSorts::new`・`insert`・`get`（`new` は O(1)、`insert`・`get` は O(log n)） |
| 計 | 62 | `pub fn` 39・`pub(crate)`/`pub(super)` 23 |

O(1) の関数は 50 件（49 と `VarSorts::new`）、O(log n) の関数は
`VarSorts::insert`・`get` の 2 件である。O(1) でない公開の関数はこの 2 件だけで、
どちらも判定の外の問い合わせの構築である。

## 4. 付表 C: 計上の外の仕事と、これまでの群からの申し送り

### 4.1 計上の外にある可変長の仕事

| # | 仕事 | 場所 | 扱いと理由 |
|---:|---|---|---|
| 1 | `scope::Target`・`scope::Range` の内部の比較と複製 | `term.rs` 14〜15・350〜351・619 行 | 一つの葉として数え、内部は数えない（signatures.md 第1.3節の 3a）。`types::scope` に部品からの構築の入口が無いため。大きさは利用者のソースの字面に抑えられる。数える入口を足すかは R20.43 では決めない。 |
| 2 | `Key` の `Drop` の連鎖 | `closed.rs` 1466〜1480 行 | `Key` は `Vec<Key>` の入れ子を持ち、導出の `Drop` が再帰する。ソースの入れ子の上限（`MAX_DEPTH` = 1000）に抑えられる（RV-R20.C の所見 8 の申し送り）。 |
| 3 | `NnfArena::truncate` が `NnfNode::Literal` の述語を捨てるときの大きさ | `nnf.rs` 118〜137 行 | 節の数は `work_many(Element)` で数えるが、`Literal` が持つ述語の節の破棄は数えない。生成の数に抑えられる（signatures.md 第1.3節の 4、RV-R20.B の所見 3）。 |
| 4 | `destroy_reserved` が `Ticket` を経ない破棄の入口 | `steps.rs` 246〜262 行、`certificate.rs` 405〜418 行 | `CertificateTree` は寿命の印を持たず、番号と後始末の組で予約を破棄する。今の呼び出しは木を作った同じ計上器の中だけで、木を消費する。別の計上器へ木を渡して破棄する経路は今は無い（RV-R20.F の確認の所見 13）。可視性は `pub(crate)` のままで、`proof` の外へは出していない。 |
| 5 | 開いた枝と停止で終わった探索の中間の木の予約 | `search/mod.rs` 1110〜1128 行 | 開いた枝では `discard_reservations` を呼ぶ（R20-g-fix で処置済み）。停止の経路は計上器が止まっているので、`with_meter` の終わりの一括の破棄で数える。 |
| 6 | `AssignmentSorts` の `HashMap` の照会 | `closed.rs` 770〜792 行 | 固定幅の `TermVar` の一つの照会として数える。内部の hash の仕事は一操作に含める（RV-R20.C の所見 8 の申し送り）。 |
| 7 | `BTreeMap` の照会を一回の `CompareWord` と数える | `realize.rs` 300・389・588 行（`VarSorts::get`・実現の表） | `TermVar` の比較は固定幅だが、表の引きは O(log n) 回の比較を行う。一回の `CompareWord` にまとめている（RV-R20.G の所見 8）。 |
| 8 | `VarSorts::insert`・`get` の `BTreeMap` の仕事 | `query.rs` 51・62 行 | 判定の外の問い合わせの構築であり、steps に数えない（3.4）。 |
| 9 | 鍵の表（`KeyTable`）・`ClosedValue`・`WideInt`・`Linear`・証明書と NNF の型の導出の `==`・`clone` | `keys.rs`・`closed.rs`・`wide.rs`・`certificate.rs`・`nnf.rs` | `proof` の中のテストの外では使わない（signatures.md 第1.3節の 3）。使う比較・複製は `proof::term` と `key_cmp` の数える入口を通す。 |
| 10 | `Hasher::write_usize` が長さをホストの `usize` の幅で書く | `term.rs` 730〜752 行 | hash の値は外へ出さず、鍵の同定は構造の一致で行う。R50 の交換で hash の値を書き出さない（RV-R20.B の情報）。 |
| 11 | 置換の `Hyp` の前提参照の列 | `kernel/certificate.rs` 366〜378 行 | `Substitute` ごとに前提参照の列を遅延して作り、以後は添字で読む。使用数は前提の数と `Hyp` の数の和に比例する（RV-R20.D の所見 10 の (b)）。 |
| 12 | 葉の検査の段の印 | `search/`・`kernel/`・`builtin/` | 探索は `Phase::Search`、検査器は `check_raw` へ `Phase::CheckCertificate` を渡す。R50 への申し送りはしない（RV-R20.C の所見 6 の処置）。 |
| 13 | `check_eq` が本番から呼ばれない | `kernel/eq.rs` | 本番の呼び出しは `check_eq_with` である。`check_eq` はテストの入口として残す（RV-R20.D の情報）。 |
| 14 | 本番のコメントの根拠を計画の文書から設計書へ直す | `proof/realize.rs` 7 行、`typeck/refine_query.rs` 114 行 | 設計書 01-12「篩の係数と基本操作の計上」を引く形に直した。両ファイルの本番のコメントに `signatures.md` は残っていない（RV-R20.F の所見 17、RV-R20.G の所見 9。段末の処置で確認した）。 |

### 4.2 探索の積み重ねの要素の計上

探索の三つの積み重ねは、要素ごとの予約を持たない（signatures.md 第1.3節の 4）。

| 積み重ね | 場所 | 要素の生成の数え方 |
|---|---|---|
| `frames: Vec<Frame>` | `search/mod.rs` 817 行 | `cases` を適用するときの枝の変更（`pop_todo`・`push_todo`）が `create(Cleanup::RollbackEntry)` で数える。`Frame` は固定幅の構造体で、追加・取り出しは O(1)。 |
| `pending: Vec<Wrapper>` | `search/mod.rs` 819 行 | 節を閉じた後の遷移を積む。`Wrapper::Consume` は `push_refutation` が、`Wrapper::Builtin` は `apply_leaf` の候補の生成と検査が数える。要素の追加・取り出しは O(1)。 |
| 試行の `steps: Vec<TrialStep>` | `search/mod.rs` 271 行の `discard_trial` | 待ちの節を読むたびに `Operation::Node`、事実へ移すたびに `push_fact`・`pop_todo` が数える。`steps` の要素の追加は O(1) で、証明書の節にするときに `wrap_trial_steps` が `push_refutation` で数える。 |

### 4.3 捨てる試行の `close_atom_at` の索引と、原子が選言の後にある形

`close_atom_at`（`search/atoms.rs` 240 行）は、足した原子の位置から前の全ての
事実を読み、反対の符号の原子と `pred_eq` で比べる（253 行の `while`）。原子が
選言の後にある形では、選言を捨てる試行（`search/mod.rs` 271 行）が残りの原子を
事実へ移すたびにこの走査を行い、捨てた試行の数と事実の数の積になる。RV-R20.E の
所見15 の表（T3、上限なしの使用数）は次のとおりである。

| n = k | 原子が選言の前・処置その2 | 原子が選言の後・処置その2 |
|---:|---:|---:|
| 25 | 45,683 | 160,925 |
| 100 | 666,458 | 6,999,950 |
| 200 | 2,622,908 | 1,000 万超 |

原子が前の形は二乗、後の形は三乗に近い増え方をする。処置の案は、述語の構造
（正規化した原子の符号と鍵）の索引を作り、`close_atom_at` の比較を足した位置
ごとに定数にすることである。索引の構築・更新・破棄も steps に数え、独立の
上限は置かない（U08 の案 A）。この単位では索引を実装しない。索引の無い今の
実装の費用を、R20.43 の付表としてここに記録する（RV-R20.E の所見15・21）。

`close_constant_fact`（`search/mod.rs` 163 行）も、呼ばれるたびに事実を先頭から
末尾まで読む。選言の前に定数の矛盾が無い場合、選言ごとにこの走査を行う。

### 4.4 丸めない消去を先に置く順の理由と費用

`close_fourier_motzkin`（`arith/fm.rs` 187 行）は、まず丸めない消去
（`eliminate`、273 行）を行い、それが閉じないときと表現外で止まったときに
丸めた消去（`round_linear`、291 行）を試す。丸めた系は元の系より強いので、
丸めた消去が閉じれば元の系も閉じる。今の順は、丸めが働くが閉じない枝
（整数の分枝へ進む枝）で、丸めない消去と丸めた消去を両方行う。順を入れ替えて
丸めた消去を先に試し、表現外で止まったときだけ丸めない消去を試す案は、
健全性と証明書の形を変えずに一回分の消去を省ける（RV-R20.F の確認の所見 14）。
この単位では順を変えない。費用の大きさは測っていない。

### 4.5 算術の費用の残り

R20.29a の設計（全ての葉の手前に算術を置く）の費用として、既定の上限で
`StepsExhausted` になる形が残る。処置の後の値は、T1'' で群 E の `Open` から
`StepsExhausted` へ移ったものが 601 件、Character の等号の推移（行 3）が
189,444 使用数である（RV-R20.F の所見 2・結論）。原因は、葉を足す前に算術を
試す順と、`KeyTable` の重複した鍵の列の費用である。R20.29a の処置で三つの案は
行われ、閉じるべき形を閉じなくする退行は 0 件だった。残りは docs/todo の
TODO-334 として R70 で測る。この単位では費用を測り直さない。

### 4.6 入力の走査を入口と探索で二度数える

`decide` の `inspect`（`decide.rs` 162 行）が前提と結論の節を `Phase::Input` で
数え、探索の `run`（`search/mod.rs` 724 行）が同じ入力を `pred_size` で
`Phase::Search` でも数える。探索の数え直しの結果は `measures.input_nodes` には
使わず、`decide` は探索の値を捨てる。入力の節の数だけ上限を余分に使う。
`search` の `sorts` 引数も読まない（`search/mod.rs` 1099 行の `let _ = sorts;`）。
実在の仕事を数えているので計上の規則には反しないが、費用としてここに記録する
（RV-R20.G の所見 7）。直すなら、探索の入力の数え直しを省く非公開の入口を
`decide` から呼ぶ。

### 4.7 R20.41 の detail.md 第5.1節の wasm32 の記録の食い違い

[detail.md](../detail.md) の第5.1節（251 行）は、`<tmp>/shape` の
`cargo check --target wasm32-unknown-unknown` が標準ライブラリの不在（E0463）で
失敗したと記録する。R20.41 の結果（[results.md](../r20.41/results.md) の完了条件 4）は、
`wasm32-unknown-unknown` と `wasm32-wasip2` の標準ライブラリが入っており、
前者は `errno` の対象 OS の非対応、後者は `signal-hook-registry` の
`libc::sigaction`・`siginfo_t` の不在で止まると記録する。E0463 は今の環境の
結果ではない。detail.md はこの単位の触るファイルではないので直さず、ここに
食い違いを記録する。O081・J30-1 の「R20: 未閉鎖（実行照合は V10）」と代表 12 件の
一覧は R20.41 の結果のとおりで、変わらない。

### 4.8 `stack_probe` の `refined-type` の深さの式

`refined-type` の深さの式は、以前は `n + 3` だった。検査の段の型の入れ子は
一巡ごとに二段（内側の型と篩の型）増えるので、`max`（構文解析の上限 1000）で
`n = 997` を作ると E0208（型の入れ子の上限）で終了 2 になった。R20.04 の結果も
この失敗を記録し、形の直しをこの単位へ申し送った。この単位で式を `2n + 2` に
直し、`limit` が `n = 499` を返すようにした。深さを下げたのではなく、実際の
型の入れ子の数え方に式を合わせた。`measure refined-type max all` は
`refined-type,all,499,376832,737280,1441` を返し、終了 0 になった。

### 4.9 群 F の確認の所見 12・15 の状態

- 所見 12（開いた枝と停止で終わった探索の中間の木の予約を破棄しない）は、
  `search/mod.rs` 1110〜1128 行で開いた枝の `discard_reservations` が呼ばれる
  ようになり、閉じた。停止の経路は `with_meter` の終わりの一括の破棄で数える。
- 所見 15（`Frame::CasesLeft` の `arithmetic_at = None` を外す変異をテストが
  捕まえない）は、`search/mod.rs` 1715 行の
  `cases_left_restores_arithmetic_marker` が印の戻しを確かめる。閉じた。
- 所見 13・14 は 4.1 の 4 と 4.4 に記録した。所見 16・17 は費用と文書の
  申し送りであり、この単位では直さない。

## 5. 数え方の確認

- 267 個のループのうち、数えずに可変長の仕事をするものは 0 件である。定数の
  登録表と、要素の生成時に数える補助の反復だけを数えない。
- 計上器を受け取らない公開の関数 62 件のうち、O(1) でないものは
  `VarSorts::insert`・`get` の 2 件である。どちらも判定の外の問い合わせの構築で、
  steps の操作列に入らない（3.4）。
- 11 行の照合表の全ての行に、実装の関数と行、基本操作への対応を書いた。
- 数えているが費用の大きい仕事（4.3〜4.6）と、計上の外の可変長の仕事
  （4.1）を分けて記録した。独立の上限は足していない。
