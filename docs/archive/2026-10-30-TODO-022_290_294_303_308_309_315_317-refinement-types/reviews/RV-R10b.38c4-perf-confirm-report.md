# RV-R10b.38c4-perf 処置の確認

対象は処置のコミット `b101797fcb1ad28957b341a27af492b1bda0e702`（親 `1720806e2b111ad4c4cdd8d73cbb31473ac9729e`）である。2026-11-16 に、[本レビュー](RV-R10b.38c4-perf-report.md)と[処置の説明](RV-R10b.38c4-perf-handling.md)を照合し、指定親 `5871f4c75d97095467d8206bb4dd4396d9b26716` と実行比較した。依頼された処置の確認の一回として実施し、ソース・試験・gitへの書き込み操作は行っていない。

所見は1件である。元のF1の再現入力は全て指定親と一致し、F2も解消した。一方、型の大きさの上限検査も演算子の層を読むため、型クラスを使わない別の入力で拒否から受理への変化が残る。

| 番号 | 重さ | 内容 | 証拠の区分 |
|---|---|---|---|
| C1 | 受理・拒否が変わる | 型の大きさの後検査を省略判断の参照先から落としている | コードの読解と指定親との実行比較で確認 |

## C1: 型の大きさの後検査も演算子の層を数える

**場所:** `crates/benitoite/src/typeck/solve.rs:2307` と`:2861` の省略判断、`crates/benitoite/src/typeck/solve/layers.rs:248` の `drop_unread_operators`。重さは「受理・拒否が変わる」である。

### 読んだコードから確定する原因

処置は型クラスを参照先に加えたが、型の大きさの上限検査を考慮していない。`Body::check_type_limits`（`context.rs:992`）は、第二相の後に `expr_types`・`operand_types`・`interp_types`・tryの戻り型・型引数を全て再検査し、`solver.zonk_checked` が上限を超えればE0208を出す（`:1015`）。呼び出し位置は `generate.rs:406` である。

`zonk_checked` は型の各節で `budget.enter(depth)` を呼び（`solve.rs:706`）、`ITy::Refined` も一節として数えた上で基の型を子として辿る（`:723`）。したがって、芯が同じでも演算子の関係の層を捨てると、型の節数と上限への到達が変わる。上限は `typeck/limits.rs:8` の16,384節である。

この後検査は照合・分解する束縛・型クラスの有無に依存しない。今回の早い判断と遅い判断のどちらも、次の入力の演算子の規則を捨てる。これは処置で新しく導入された別の経路ではなく、元の省略条件に残る参照先の見落としである。

### 実行して確認した入力と結果

`/tmp/rv-r10b38c4-perf-confirm/type-budget-12.bnt` の全文は次のとおりである。255バイトであり、篩の記法、型クラス、照合、分解する束縛を含まない。`dup` の結果型で同じ型引数を二つの位置へ写し、型の木を増やす。

```text
data Duo[A, B]
 Mk(A, B)
end data
function dup[T](x: T) -> Duo[T, T]
 return Duo.Mk(x, x)
end function
function f() -> Unit
 bind _ <- dup(dup(dup(dup(dup(dup(dup(dup(dup(dup(dup(dup(1 + 2))))))))))))
end function
function main() -> Unit
 ()
end function
```

指定親と処置後の最適化した実行ファイルで、同じ入力を次のように検査した。

```sh
target/r10b38c4/base/target/release/benitoite check --diagnostics=json \
  /tmp/rv-r10b38c4-perf-confirm/type-budget-12.bnt
target/release/benitoite check --diagnostics=json \
  /tmp/rv-r10b38c4-perf-confirm/type-budget-12.bnt
```

| `dup` の段数 | 指定親 | 処置後 |
|---|---|---|
| 8 | 終了0、診断無し | 終了0、診断無し |
| 11 | 終了0、診断無し | 終了0、診断無し |
| 12 | 終了2、E0208が1件 | 終了0、診断無し |

12段の指定親の標準エラーは次のJSONだった。処置後の標準エラーは空である。

```json
{"kind":"check","severity":"error","code":"E0208","message":"the program is nested too deeply","primary":{"file":"/tmp/rv-r10b38c4-perf-confirm/type-budget-12.bnt","start":{"line":7,"column":10,"offset":112},"end":{"line":7,"column":11,"offset":113},"label":"nesting limit of 16384 nodes in a type reached here"},"secondary":[],"notes":[],"helps":[]}
```

標準出力は双方とも空だった。12段の検査は指定親が17.897秒、処置後が0.069秒で完了した。13段も試したが指定親が25秒の制限に達したため、その段数について結果の比較はしていない。

型の節数の計算もこの結果を説明する。0段の芯の `Integer` は1節、層付きの `Integer{value | value = 1 + 2}` は2節である。各 `Duo[T, T]` で節数は `2 × Tの節数 + 1` となる。11段の型は芯4,095節・層付き6,143節、12段は芯8,191節・層付き12,287節である。最外の `dup` の呼び出し先の型は `function(T) -> Duo[T, T]` なので、関数型の根を含めると芯12,287節・層付き18,431節となり、上限16,384節を挟む。呼び出し先の式の型も後検査の対象である。

この再現が示すのは受理・拒否の不変条件の破れである。処置後に受理する入力をLeanが拒否することは確認しておらず、P1そのものの違反とは断定しない。

### 修正案

型の上限検査を演算子の層の参照先として扱う。演算子の層が付いた場合にも全ての後検査対象が型の深さ・節数の上限内に収まると確認できる場合だけ省略し、確認できない場合は第二相まで規則を残す方法が考えられる。芯の大きさから層付きの型の大きさの安全な上限を求める場合も、結果の型だけでなく、呼び出し先の関数型を含む出力対象の全てを覆う必要がある。

型の上限自体を芯だけで判定する方式へ変えるなら、指定親から受理・拒否が変わる規則変更として判断する必要がある。型クラスの処置だけで受理・拒否の不変を達成したとはしない。上の11段・12段の表は、この見落としに対する確認に使える。

## F1の既知の再現入力の確認

元の `class-missing`、`class-budget-253`〜`255` と、照合を加えた `class-missing-reader` は全て指定親と一致した。比較は終了状態・標準出力・標準エラーの全文を、そのままバイト列で行った。

| 入力 | 指定親と処置後の結果 | 全文の差 |
|---|---|---:|
| `class-missing` | 終了2、E0705。`Integer{value \| value = 1 + 2}` を表示 | 0 |
| `class-missing-reader` | 終了2、同じE0705 | 0 |
| `class-budget-253` | 終了0、診断無し | 0 |
| `class-budget-254` | 終了2、E0715 | 0 |
| `class-budget-255` | 終了2、E0715 | 0 |

使用した入力は `/tmp/rv-r10b38c4-perf-confirm/` に置いた。本レビューの入力と生成器の内容を変えずに使った。実行コマンドは上の `check --diagnostics=json` の入力名だけを各行へ置き換えたものである。

指定親の実行ファイルは、本レビュー時に `git archive 5871f4c75d97095467d8206bb4dd4396d9b26716` を `/tmp/rv-r10b38c4-perf-baseline` へ展開してビルドしたものを用いた。今回、ソース・manifest・lock・ツールチェーン指定の545ファイルが指定親と同一であることと、実行ファイルのSHA-256が本レビュー時と同じであることを確認した。処置後はHEADが対象コミットであることを確認して、`cargo build --offline --release -p benitoite --bin benitoite` を実行した（37.92秒、終了0）。

| 実行ファイル | SHA-256 |
|---|---|
| 指定親 | `ebedf548e411c0f0e90c214d660e00456cabe12daccfea08cc24eedd90289c96` |
| 処置後 | `3ea4f4628acc9a0dce051737f2278a7e9f5b0f2eedb0dd52776ab76160a398e5` |

## 型クラスの発生源と二つの判断の確認

型クラスを見落とす追加の所見は無し。`Constraint::Class` の新しい値を作る箇所を全検索し、次の2箇所を確認した。既存の制約を移す腕と、新しく作る箇所を分けて調べた。

| 生成元 | 発生する時点と入口での保護 | 第二相前までの保持 |
|---|---|---|
| `traits/mod.rs:50` | `Body::instantiate`（`context.rs:3029`、`:3103`）が型スキームの要求を追加する。通常の生成は入口の `constraints` 又は `ctx.constraints` の `Class` で保護される | `solve.rs:2424`、`:2556`、`:2965` が `ctx.constraints` へ残す |
| `effects/special.rs:210` | `solve_try` が `try ... or die` のResultの誤り型に標準Showを要求する。入口の元の `Try` 制約で保護される | `effects::solve_ready` と最終の `solve_special` が遅い判断より前に終わり、追加した `Class` が残る |

`Body::instantiate` の全呼び出し元は `generate.rs:505, 509, 522, 526, 565, 3046`、`records.rs:93, 753`、`traits/mod.rs:67` である。呼び出しの解決と範囲署名の具体化に、別の `Class` の生成元は無い。

ただし、ハンドラの節の `ctx.block_in`（`effects/handle.rs:680`）からは、解く途中にも名前の具体化と型クラス制約の生成が起こり得る。この場合は `pending_handlers` への登録（`:354`）によって入口の `seeds` が真となり（`solve.rs:2293`）、早い判断と遅い判断の両方の省略対象から外れる。したがって、「型スキームの具体化は常にsolveの呼び出し前に終わる」ことを正しさの前提にはしなかった。

遅い判断（`solve.rs:2861`）より前に、型クラスの制約を消費する解決は走らない。`solve_ready_classes` と `solve_classes` はそれぞれ`:2888`、`:2913`であり、`layers.finish` より後である。途中の `Class` の移動も含め、遅い判断は未消費の制約の集合を見る。

次の追加入力でも指定親との全文比較を行い、差は無かった。

- `late-class-handler`: `handle ping() with case ping() -> ...` の節の中だけで、実装の無い `Show.show(1 + 2)` を使う。双方が終了2、篩付きのIntegerを表示するE0705だった。
- `late-class-die`: `uses Process.Exit` の関数で `return try Result.Error(1 + 2) or die` を使う。双方が終了0、診断無しだった。
- `try-without-class`: `Option.Some(1 + 2)` を `try` し、Optionで返す。双方が終了0、診断無しだった。

これらも一時領域へ置き、同じ二つの実行ファイルの `check --diagnostics=json` を使った。コードの全生成元の確認を主な根拠とし、この3入力だけで全経路を実行したとはしない。

## F2と追加した試験の確認

所見は無し。F2は解消している。`layers_follow_sources_after_cores`（`typeck/tests/refine_check.rs:10973`）は `.34b` かつ篩を明示しない行だけを無層の期待に分け、残りは全て `else` で有層を確認する。`u05` もこの `else` に入り、確認の無い行を作っていた旧分岐は無くなった。

追加した `class_constraints_read_operator_layers`（`:10991`）は診断の型表示を確認する。`class_dictionary_budget_reads_operator_layers`（`:11010`）は探索予算の境界を、253では誤り無し、254・255では誤りの一覧がE0715一件だけになることとして確認する。別の構文・型の誤りで拒否されただけでは通らない。いずれも本物の型検査入口を使い、独立した観察可能な契約を確かめている。

次の3試験を実行し、全て終了0、各1件成功だった。長い試験は指定のignored試験だけを実行した。

| コマンド | 結果 |
|---|---|
| `rtk cargo test -p benitoite --lib layers_follow_sources_after_cores` | 1成功、1972除外、3.22秒 |
| `rtk cargo test -p benitoite --lib class_constraints_read_operator_layers` | 1成功、1972除外、0.09秒 |
| `rtk cargo test -p benitoite --lib class_dictionary_budget_reads_operator_layers -- --include-ignored` | 1成功、1972除外、75.40秒 |

## その他の後段と処置で新しく入った問題

C1以外の追加所見は無し。区間解析と定数による警告が `interval_input` の区間で篩を消して読むこと、`narrowed` が `matches`・`bindings` の後検査から書かれること、型の出力とLeanへの交換用の書き出しの扱いを本レビューに続いて照合した。出力の層を省く変更自体と、その出力に先行する型の上限検査への影響は区別した。後者の不変条件はC1で満たさない。

処置が変更した本番コードは `solve.rs` の判断2箇所であり、新たな再帰、大域の可変状態、固定の巨大な確保、`unsafe`、`panic` は増えていない。型の大きさの問題は、省略条件の分類に残る問題であり、今回加えた型クラスの保持による新しい不具合は確認しなかった。

HTTPの試験、goldenの `network/`、全2,678入力の再収集、work全件、全体のLean比較と性能の再測定は実行していない。実行で確認した差、コードから説明した原因、未確認のP1を区別して記録した。
