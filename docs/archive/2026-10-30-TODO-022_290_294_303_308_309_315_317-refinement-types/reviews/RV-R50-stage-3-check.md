# RV-R50 段末のレビュー 観点 3 の処置の確認

対象は作業木 `<repo>-r50u`（ブランチ `m014/r50-f-int`、HEAD `9aa805c89`）である。読んだのは `git diff 7cd3942b3 9aa805c89 -- crates/benitoite/tests/desugar_export formal/tests docs/design/07-quality`、HEAD の `exchange.rs` の `Surface::annotation` 前後、`改造/r50/r50-s.fix/results-rust.md` である。作業木のファイルは変えていない。`cargo`・`lake`・`lean` は走らせていない。

## 判定

**可。**

中-1 は処置済みである。軽-1 も処置済みで、軽-2 は取りまとめへの引き渡しになっている。直した後の書き出しに軽い残りが二つあるが、どちらも P1 の差の向き（処理系が受理し Lean が拒否する）に限られ、健全性には関わらない。F-CONN（R50.20）の前か中で扱えば足りる。

## 中-1 の処置

`Surface::annotation` は次のように直された。

- 返却の印のない `Position::Result` では、式自身の型（`original`）を書く。宣言の結果型を書かない。else のない `if` の then の枝と `and`・`or` の右辺から入る `with` の本体は、07-04 の結果位置から外れる。
- `Position::ReturnedResult`（返却の位置の `with` の本体）では、`match` か `return` かを問わず `return_type_in_scope(true)` を使う。局所の数だけ番号をずらした宣言の結果型を書き、篩のない型も書く。宣言が無いとき（結果型を書いていないラムダ）は、ラムダの `return_ty` を書く。

固定例と負例を照合した。

| 固定例（`match-result-annotations.bnt`） | 期待 | 確かめる点 |
|---|---|---|
| `ifOnlyWith`・`andWith` | 基の `Unit`・`Boolean` | 非返却の位置の `with` が宣言型に置き換わらない（中-1 の 1） |
| `returnedWith`・`returnedWithExit` | `r = var 2`（自己 0、Reader 1、`n` 2）。後者は `returnE.ret` も同じ | 資源の束縛の分だけ番号をずらす（中-1 の 2） |
| `unrefinedWithMatch` | 基の `Integer` | 全腕が抜ける `match` を `Unit` にしない |
| `builderRest` | `r = var 2` | ビルダーの続き（軽-1） |
| `handlerReturn` | `r = var 3` | ハンドラの節の `return`。継続と節の引数を数える（軽-1） |
| `lambdaWithMatch` | 基の `Integer` | 結果型を書いていないラムダの中の `with` |

Lean の負例として、`test_result_annotations.py` に `with-result`（依存する結果型の番号を 2 から 1 に替える）と `with-exiting-match`（`Integer` を `Unit` に替える）が加わった。results-rust.md によれば、原本 10 件を受理し、変えた 10 件を拒否した。直す前の実装で `exported_match_result_annotations_follow_return_positions` が失敗すること（`returnedWithExit`）も記録されている。生成入力の側にも、`File.openReader` の Reader を `with` で束縛する生成規則（`formalWith`）が入った。種 0・1・4・5 は Lean で受理し、倍率 1 と倍率 10 でも受理している。私の元の修正案（非返却の位置は式自身の型にする、番号をずらす、固定例と負例を足す）を満たす。

書き出しの差が出る固定入力として results-rust.md が名指ししたのは、`returnedWithExit`（`returnE.ret` が基の `Integer` から `r = n` へ）と、直す前の試作で拒否された生成の種 0 である。golden の全入力について、直す前後の書き出しの差の一覧は作っていない。全件の書き出しと比較は R50.20 に割り当てられているので、それで足りる（下の残り 3）。

## 軽-1・軽-2

- 軽-1: 処置済み。`with`（返却・非返却）、ビルダーの続き、ハンドラの節の `return` の固定例がそろった。Lean の負例は `with` の二つだけである。ビルダーとハンドラは Rust の固定例で番号を確かめており、同じ `annotation_ty` の経路なので、これで足りる。
- 軽-2: results-rust.md の表で「取りまとめに渡す」とされた。07-04 の該当の段落は変わっていない。受け手として R50.20 か R50-L.12 の行を名指しすることを勧める（残り 1）。

## 残り（いずれも軽）

1. **07-04 の注釈の段落が、返却の位置の `with` での新しい書き方を書いていない。** 07-04 の 535 行は「結果位置の `match` に宣言の篩付き結果型を書く」とだけ書いている。直した後の実装は `ReturnedResult` で次の三つも行う。
   - `return` 式（`returnE.ret`）にも宣言型を書く。
   - 篩のない宣言型も書く。
   - 結果型を書いていないラムダでは、推論した結果型を書く。

   Lean が検査するので信頼は増えないが、位置の規則の文書と実装が合っていない。軽-2 と同じ機会に、07-04 の同じ段落へ一文足す。
2. **結果型を書いていないラムダの `ReturnedResult` は、番号をずらさない。** この場合は `declared_result` が無いので、`self.ty(self.return_ty)` をそのまま書く。中-1 の 2 と同じ形の問題が、狭い範囲に残る。ラムダの推論した結果型の篩が、そのラムダの引数を読み（期待型から依存する結果型を受けた場合など）、かつ本体の `with` の中の `match`・`return` がその型で書かれるときに当たる（机上、未確認）。固定例 `lambdaWithMatch` は篩のない `Integer` なので、この場合を確かめていない。直し方は二つある。ラムダでは書いた結果型がなくても引数の数を `declared_result` と同じ形で記録し、`return_type_in_scope` と同じずらしを当てる。あるいは、篩が値の番号を読むときは `original` に戻す。R50.20 の全件の比較でこの形が拒否として現れたら、それで判断してもよい。
3. **golden の書き出しの差の一覧は R50.20 で確かめる。** 非返却の `Position::Result` の `matchE.ret`・`returnE.ret` が `return_ty` から `original` に変わった。これは golden の書き出しを変えうる。results-rust.md は固定例と生成の 4 種だけを示している。R50.20 の全件の書き出しと比較で、この変更による新しい拒否が 0 件であることを、束縛の型の注釈と同じ扱いで数える。
