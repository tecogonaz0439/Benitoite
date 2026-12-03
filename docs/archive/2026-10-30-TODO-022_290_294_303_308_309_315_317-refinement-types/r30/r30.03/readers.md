# R30.03 の範囲の読者

2026-11-17。B_WORK は `6ea316b7f18902e7823d736a40852adee9951a1b`。`src/` は `<repo>/crates/benitoite/src/` を指す。

## 作業後の `.range()` の読者

次の表は `git grep -n '\.range()' -- crates/benitoite/src` の試験外の各行に一対一で対応する。試験内は `types/builtin.rs` の `#[cfg(test)]` 以後の2行を除く。定義の宣言、`RangeIndex::range` のメソッド参照はこの grep に含まれない。型の追随で `.absolute_range()` に移った読者は別の表に記す。

| 番号 | 場所 | 分類 | 処置 |
|---:|---|---|---|
| 1 | `src/bytecode/codegen/emit.rs:389` | 範囲の式のまま使う | 閉じた判定は `is_none()` を維持。組込みへ渡す列は式を複写し、開いた添字は既存の `internal(..)`。 |
| 2 | `src/bytecode/codegen/emit.rs:446` | 範囲の式のまま使う | 閉じた判定は `is_none()` を維持。組込みへ渡す列は式を複写し、開いた添字は既存の `internal(..)`。 |
| 3 | `src/bytecode/codegen/emit.rs:1261` | 範囲の式のまま使う | 閉じた判定は `is_none()` を維持。組込みへ渡す列は式を複写し、開いた添字は既存の `internal(..)`。 |
| 4 | `src/bytecode/codegen/emit.rs:1286` | 範囲の式のまま使う | 閉じた判定は `is_none()` を維持。組込みへ渡す列は式を複写し、開いた添字は既存の `internal(..)`。 |
| 5 | `src/bytecode/codegen/emit.rs:1748` | 範囲の式のまま使う | 閉じた判定は `is_none()` を維持。組込みへ渡す列は式を複写し、開いた添字は既存の `internal(..)`。 |
| 6 | `src/ir/check.rs:518` | 範囲の式のまま使う | 範囲の種類の検査を式のまま行う。 |
| 7 | `src/ir/decision/arena.rs:402` | 範囲の式のまま使う | 絶対形の文字列は既存の計数へ渡す。起点付きの幹は `RangeIndex::allocation_bytes` で計数済み。secrets は動的な欄を持たない。 |
| 8 | `src/ir/decision/arena.rs:432` | 範囲の式のまま使う | 絶対形の文字列は既存の計数へ渡す。起点付きの幹は `RangeIndex::allocation_bytes` で計数済み。secrets は動的な欄を持たない。 |
| 9 | `src/refinterp/eval.rs:261` | 範囲の式のまま使う | 閉じた判定は `is_none()` を維持。組込みの列を式のまま保持し、開いた添字は既存の `fault(..)`。 |
| 10 | `src/refinterp/eval.rs:278` | 範囲の式のまま使う | 閉じた判定は `is_none()` を維持。組込みの列を式のまま保持し、開いた添字は既存の `fault(..)`。 |
| 11 | `src/refinterp/eval.rs:291` | 範囲の式のまま使う | 閉じた判定は `is_none()` を維持。組込みの列を式のまま保持し、開いた添字は既存の `fault(..)`。 |
| 12 | `src/refinterp/eval.rs:579` | 範囲の式のまま使う | 閉じた判定は `is_none()` を維持。組込みの列を式のまま保持し、開いた添字は既存の `fault(..)`。 |
| 13 | `src/typeck/decls.rs:1610` | 範囲の式のまま使う | 種類の検査と診断の種類名。絶対形の種類は従来どおり、Based・Secrets は Path として扱う。解析の入口は変更しない。 |
| 14 | `src/typeck/decls.rs:1614` | 範囲の式のまま使う | 種類の検査と診断の種類名。絶対形の種類は従来どおり、Based・Secrets は Path として扱う。解析の入口は変更しない。 |
| 15 | `src/typeck/scoped_calls.rs:535` | 絶対形だけを受ける | `absolute_index` は `absolute_range()` を使う。`None` を開いた添字と起点付き・secrets に分け、後者は `Err(())` から既存の内部診断を出す。 |
| 16 | `src/typeck/solve.rs:4253` | 範囲の式のまま使う | 診断の分類。閉じた判定と Top との比較を式のまま保つ。 |
| 17 | `src/typeck/solve.rs:4257` | 範囲の式のまま使う | 診断の分類。閉じた判定と Top との比較を式のまま保つ。 |
| 18 | `src/types/builtin.rs:678` | 絶対形だけを受ける | `absolute_range` の実装。Absolute は原子を返し、Based・Secrets・変数は公開契約どおり None。利用側の拒否経路は下記に記す。 |
| 19 | `src/types/mod.rs:183` | 範囲の式のまま使う | 原子の範囲の転送と種類の整合性を式のまま検査する。 |
| 20 | `src/types/mod.rs:197` | 範囲の式のまま使う | 原子の範囲の転送と種類の整合性を式のまま検査する。 |
| 21 | `src/types/mod.rs:899` | 範囲の式のまま使う | 原子の範囲の転送と種類の整合性を式のまま検査する。 |
| 22 | `src/types/signature.rs:62` | 範囲の式のまま使う | 種類・許容・具体化・節の選択を式のまま行う。節の選択の Top は従来の開いた添字／複数原子／行ありの規則だけであり、起点付き・secrets はそのまま保持する。 |
| 23 | `src/types/signature.rs:256` | 範囲の式のまま使う | 種類・許容・具体化・節の選択を式のまま行う。節の選択の Top は従来の開いた添字／複数原子／行ありの規則だけであり、起点付き・secrets はそのまま保持する。 |
| 24 | `src/types/signature.rs:268` | 範囲の式のまま使う | 種類・許容・具体化・節の選択を式のまま行う。節の選択の Top は従来の開いた添字／複数原子／行ありの規則だけであり、起点付き・secrets はそのまま保持する。 |
| 25 | `src/types/signature.rs:394` | 範囲の式のまま使う | 種類・許容・具体化・節の選択を式のまま行う。節の選択の Top は従来の開いた添字／複数原子／行ありの規則だけであり、起点付き・secrets はそのまま保持する。 |

表は25行。基準の試験外25行から CLI の1行が `.absolute_range()` へ移り、新しい `RangeIndex::absolute_range` の内部の1行が加わった。元の `candidate` の1行は `absolute_index` の1行に対応する。その他の23行は元の読者に対応する。

## 絶対形へ移った読者と grep に含まれない読者

| 場所 | 分類 | 処置 |
|---|---|---|
| `src/cli/inspection.rs` の `effect` | 絶対形だけを受ける | `absolute_range().ok_or_else(|| internal(..))?`。契約の書き出しに起点付き・secrets・変数が届けば既存の内部エラー。 |
| `src/typeck/scoped_calls.rs` の `scope_shape` の fallback | 絶対形だけを受ける | 旧 `and_then(RangeIndex::range)` は `absolute_index` へ。起点付き・secrets は内部診断を出して戻る。元から未選択・開いた添字だった場合の Top は維持。 |
| `examples/derive_inventory/ranges.rs` の `index` | 絶対形だけを受ける | 型変更のコンパイルエラーへの追随。`absolute_range().ok_or(text::INVALID_SCHEMA)?`。書き出せない形は既存のスキーマエラー。 |
| `tests/desugar_export/scope.rs` の `index` | 絶対形だけを受ける | `absolute_range().expect(..)`。試験の交換形式は絶対形だけなので、他の形は試験を明示に失敗させる。 |
| `tests/desugar_export/exchange.rs` の二つの書き出し | 絶対形だけを受ける | `absolute_range()` の None は試験を明示に失敗させる。列の `filter_map` は `map` と `expect` にし、読めない要素を落とさない。開いた判定の `.range().is_none()` は維持。 |
| `src/builtins/funcs/scope.rs` の旧 API | 絶対形だけを受ける | check は Absolute の一要素を照合し、widen は両要素が Absolute かを先に検査。他は `Stop::Internal`。widen の被覆は `RangeExpr::covers`。 |
| `src/builtins/funcs/http_client/checked_request.rs` の旧 API | 絶対形だけを受ける | check は Absolute の一要素、widen は両要素が Absolute。他は `Stop::Internal`。 |

## `instantiate` と範囲の列の型の追随

| ファイル | 理由 |
|---|---|
| `src/types/mod.rs` | EffectName・EffectSet・Ty の具体化の引数を式の列へ追随。 |
| `src/types/signature.rs` | `admits`・`instantiate`・`instantiate_top`・`clause_ranges` を式の列へ追随。固定署名にない既存の関連 API の型だけを変更。 |
| `src/typeck/effects/handle.rs` | 再開で明示に許可された `Selection::ranges` の保存型。節の具体化へ式を保持して渡す。 |
| `src/typeck/scoped_calls.rs` | 既存の絶対形の解析結果は `absolute_exprs` で包んで署名へ渡す。候補が起点付き・secrets のときは明示の内部診断。 |
| `src/ir/check.rs` | `clause_ranges` の結果を `fixed_expr` で添字へ戻す。 |
| `src/ir/desugar.rs` | Top での既定の具体化を式の Top へ追随。 |
| `src/bytecode/program.rs`・`codegen/mod.rs`・`codegen/tables.rs`・`codegen/emit.rs` | BuiltinRef と組込みの表・原型のキャッシュを式の列へ追随。 |
| `src/bytecode/asm.rs` | 既定の Top の列を式の列へ追随。 |
| `src/builtins/iface.rs`・`table.rs`・`src/vm/dispatch/tasks/io.rs` | 実行文脈と VM の列を式のまま渡す。 |
| `src/refinterp/value.rs`・`eval.rs`・`convert.rs` | 参照インタプリタの保存と組込みへの列を式へ追随。 |
| `src/types/signature.rs`・`types/mod.rs`・`bytecode/codegen/tests.rs`・`tests/runtime_builtins.rs` の既存試験 | 入力と期待値の原子を Absolute へ包むだけ。意味・拒否の行・期待する失敗は保つ。 |

`examples/derive_inventory/ranges.rs` は単位の元の一覧にないが、再開時の追加の許可に従った読者の型の追随である。他のソースは元の一覧または明示に加えられた `effects/handle.rs` に含まれる。`bytecode/liveness.rs`・`verify.rs` は型推論で追随し、ファイルの変更を要しなかった。
