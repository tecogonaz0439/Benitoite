# K10 段末レビュー 担当 A: 束縛の型

担当は Claude（Opus 5.5 のサブエージェント）。2026-11-29。以下は担当の報告の本文である。

対象は `0d6a93589` で、別機 mpgz690edgew の `6413188de` のビルド済み `benitoite`（debug）と `surfaceCheck` を使って確かめた。手元ではビルドしていない。別機の作業木は HEAD が変わらず `git status` も空で、一時ディレクトリは削除した。手元の作業木の `git status` も空である。

## 判定: 不可

指摘 1 は、Rust の型検査が偽の篩を受理する健全性の穴で、P1 の違反でもある。これを直して回帰入力を加え、確認し直すまで段を閉じられない。

- 指摘 1 は K10 が持ち込んだものではなく、段の基準 `081aec16f` に既にある。
- K10.13 が交換に足した関係そのものに誤りは見つからなかった。

## 指摘 1（重）: 束縛の関係が、無関係な値の義務の出どころに差し込まれる

**場所**
- `crates/benitoite/src/typeck/context.rs` の `finish_binding_values`。`if obligation.from == local { obligation.from = inferred }`（1600〜1612 行付近）
- `crates/benitoite/src/typeck/generate.rs` の `bind_stmt`。`ity_has_range_variable(&target)` のとき `ctx.locals.insert(id, target)` する箇所

**原因（コードを読んで確定した事実）**
- 置き換えは型の構造の等しさで対象を選んでいる。
- 通常、局所の型は束縛ごとの型変数なので、その束縛の参照にしか当たらない。
- 型に範囲変数があると局所の型が具体型になる。すると、本体内の同じ型を持つ全ての義務の出どころに、`R = {v | v と右辺の関係}` が入る。

**再現（実行して確かめた事実）**

次は `benitoite check` が終了 0 で受理する。`zs` は空でもよいので誤りである。

```
import Benitoite.Unofficial.Scope

function probe[range R: path](flag: Boolean, xs: List[Scope.PathIn[R]], ok: Unit{u | 0 < List.length(xs)}, zs: List[Scope.PathIn[R]]) -> List[Scope.PathIn[R]]{v | 0 < List.length(v)}
  if flag then
    return zs
  else
    bind ys <- xs
    return ys
  end if
end function

function main() -> Unit
  ()
end function
```

- **束縛より前の別の枝にも及ぶ。** 上の例では、else の `bind ys <- xs` の関係が、then の `return zs` の前提になる。
- **対照は拒否される。** 束縛を除くと E0474 になる。範囲変数をやめて `List[Integer]` にしても E0474 になる（この二つの対照は、`flag` を除き `bind ys <- xs` の後に `return zs` する形で行った）。
- **診断にも偽の事実が出る。** 拒否される形では、`return zs` の known facts に `List.length(v) = List.length(xs)` が現れる。束縛がなければ現れない。
- **実行でも型が破れる。**
  - 要素型を `function(p: Scope.PathIn[R]) -> Unit` にすると、呼び出し側を実際に書ける。
  - `xs` に非空のリスト、`ok: ()`、`zs: []` を渡し、`List[...]{v | 0 < List.length(v)}` を要求する関数へ結果を渡した。
  - `benitoite run` は受理して終了 0 になり、長さ 0 を表示した。
- **P1 の違反である。** 戻り値の形（`bind ys <- xs` の後に `return zs`）と上の実行例の `formal-check` は、Rust が `accepted` だった。Lean は前者が必須の問い合わせを証明できず（終了 1）、後者が `rejected` だった。

**範囲**
- 導入は `de0e169b1`（R10b.15L、2026-11-15）の置き換えと、`003e8a596` の範囲変数の上書きの組み合わせである。どのタグにも含まれない。
- 私が確かめた経路は `Benitoite.Unofficial.Scope` の型を使う。
- 呼び出し結果の型を閉じる経路（`record.local = closed`）でも同じことが起きうると推測し、2 形を試したが再現しなかった（未確認）。
- 節の型（`handle` の範囲変数）の経路は試していない。

**K10.14 の数え上げが見逃した理由（コードを読んだ事実）**

`binding_relation_inventory.rs` の `obligations` は、文脈の `Binding` の前提と、値の項が同じ局所である義務の `from` だけを期待に集める。値の違う義務へ混入した関係は対象にならない。

**直しの案**
- 置き換える義務は、型の等しさでなく出どころの束縛で選ぶ。局所の型が型変数でないときは `obligation.value == Some(Var(Local(binding)))` を要求するか、義務の生成時に参照元の束縛を記録する。
- 値の項を持たない義務（スロットへ移したものなど）で受理が狭まらないかを確かめる。
- 負例を加える。束縛の後の戻り値、束縛より前の別の枝、束縛なしの対照の三つと、`formal-check` の比較入力である。
- 同じ型の等しさで置き換える箇所が他にないかは、`typeck/*.rs` の `.from ==` の検索ではこの 1 件だけだった。

## 指摘 2（軽）: 交換の関係が、Rust にない Lean だけの義務になる

**場所**: `crates/benitoite/tests/desugar_export/exchange.rs` の束縛型の選択（`related_binding_type` の腕）。

**事実（実行）**
- `@proofSteps(1)` の本体で、`bind y <- x`（`Float`、`String`、40 構成子の data）を書くと、Rust は受理し、Lean は `stopped`（比較の上限 10、`comparisonStepsExhausted`）になる。
- `bind y: Float <- x` のように注釈した対照は、両側が受理する。
- `@proofSteps(10)` 以上では受理した。

**解釈**
- 関係は型検査が「使った」ものに限られない。値の式を右辺に持つ注釈なしの束縛の全てに付く。
- Rust はこの関係を本体の上限の手数で検査しない。
- 版をまたぐ比較なしの推論だが、K10.13 の前は束縛型が基の型だったので、この停止はなかったはずである。

**直しの案**: 小さい上限ではこの形が「比較の停止の別掲」になることを `limits.md` か `docs/todo` に記録する。D10 にも引き渡す。

## 指摘 3（軽）: 長い文字列リテラルの束縛で、Lean の検査時間が大きく伸びる

**事実（実行、各 1 回）**

| 入力 | 結果 |
|---|---|
| 注釈なし `bind y <- "…"`（20,000 文字） | 受理、33 秒 |
| 同じ長さで `bind y: String <- "…"` | 受理、2 秒 |
| 注釈なし 100,000 文字 | Rust は受理、Lean は 60 秒の制限で `stopped` |

**推測**: 伸びの原因は、関係（`v = "…"` と二つの長さ）の右辺の検査である。プロファイルは取っていない。

**直しの案**: 製品の受理には影響しないので、比較の母集団の限界として記録する。

## 情報

1. **交換に足した関係の忠実さ（コードを読んだ事実）**
   - 表の鍵は束縛文の NodeId で、型はその束縛の右辺の型と値の項から作る。
   - 書き出しは、注釈なし・通常名・`record_origins` でないときだけ表を読む。
   - 偽の関係を実入口が拒否することは K10.13 の対照の記録に依り、私は再実行していない。指摘 1 では交換は正しく、Lean が拒否する側に回る。
2. **利用者から見た受理の変化（コードを読んだ事実）**: K10.13 の `typeck` の差分は、表への記録、内部診断、属性の案内だけで、Rust の受理は変えない。K10.14 は主に開発用の数え上げである。
3. **追加で通った形（実行）**: `formal-check` で両側が受理したのは次の形である。
   - 各スカラー型の別名（既定の上限）
   - 200 構成子の data の別名
   - 依存パッケージの `@opaque` の data の別名
   - 範囲変数を持つリストと `Option` の別名
   
   レコードと総称 data をまとめた私の入力は構文を誤ったため、未確認である。
4. **`Float` の別名は既定の上限でも比較の停止を残す（実行）**: 8 種のスカラー型とリテラル 3 件の 1 本体で、`ordinary` の候補が 1,000,000 手を使い切った記録が 12 件出た。`related` の候補で受理するので、採否は変わらない。
5. **応答器（`proof_query_lengths.rs` の `premise_length`、読んだだけ）**: 作る証明書は Lean が検査し直すので、誤った証明書が受理を広げる経路は見当たらない。

## 読まなかったもの・確かめなかったもの

- Lean の定義と差分（担当 B の範囲）。`LetBindingSource`・`CheckValueBinding` などの本文も読んでいない。
- `proof_queries.rs` の版 20 の読み手の部分。`proof_query_lengths.rs` 以外の応答器の差分は、検索で眺めただけである。
- K10.07 の区間の交換と、上限の選択（K10.01〜.04、.10〜.11）。
- K10-P.01・K10.13・K10.14 の `evidence/` の JSON と台本の全文。記録の本文は抜粋して読んだ。
- K10.13・K10.14 の対照と母集団の再実行。全比較と `lake build` は実行していない。
- 別機のバイナリが `6413188de` から作られたことは、依頼文とファイルの時刻からの前提で、作り直して確かめてはいない。

## 取りまとめの確認

2026-11-29、指摘 1 の再現を mpgz690edgew の `k10.08-b3`（`6413188de` のビルド）で走らせ直した。`bind ys <- xs` のある入力は `check` が終了 0 で、`formal-check` は Rust が受理し Lean が拒否した。else の枝の束縛を外して `return xs` にした対照は、`return zs` の位置の E0474 で終了 2 だった。指摘 1 を再現した。
