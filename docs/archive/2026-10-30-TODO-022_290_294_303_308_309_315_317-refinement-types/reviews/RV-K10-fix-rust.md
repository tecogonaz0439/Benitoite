# K10 段末の直しのレビュー（Rust と台本）

担当は Claude（Opus 5.5 のサブエージェント）。2026-11-30。以下は担当の報告の本文である。

## 判定: 条件付きで可

条件は指摘 1（中）を直すことです。直し 1（束縛の関係の出どころ）は可で、健全性の穴は見つかりませんでした。直し 2（定数の上限）は、照会の番号の数え方に誤りがあります。

## 指摘 1（中）: 部分適用の穴 `_` の後ろの定数で、応答器と比較台本の番号が Lean とずれる

**場所**
- `crates/benitoite/tests/desugar_export/proof_query_constants.rs` の `ListKind::Holes` の腕（189〜194 行付近）
- `scripts/check/formal_plan.py` の `_constant_children`（3085〜3097 行）
- 正しい側は `formal/Benitoite/Exchange/ConstantProofSteps.lean:95` と `formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean:919-924`（`inferFixedFuel`）

**事実（コード）**
- Lean は、残りの引数の列を、穴の後では子 0、固定の引数の後では子 1 として数えます。
- Rust と Python は、穴の後でも子 1 を足します。
- そのため、穴より後ろの固定の引数にある定数の出現位置が誤ります。

**事実（実行、別機）**
単一ファイルで、次の定数を使いました。`need(a: Integer, b: Integer{v | 0 < v})` と `data Pair  Pair(Integer, Integer)` を宣言しています。

```
const base: Integer{v | 10 < v} = 20
const positive: Integer{v | 0 < v and 1 < v and 2 < v} = base
@proofSteps(5000)
function value() -> Integer
  bind f <- need(a: _, b: positive)
  return 0
end function
```

| 形 | `check` | `formal-check` |
|---|---|---|
| `need(a: _, b: positive)` | 通過 | `toolFailure`（`query path [0,1,1,0,0,0,0,0,20] … productionLimit differs from the limit at the proof path`） |
| `Pair.Pair(_, positive)` | 通過 | 同じく `toolFailure` |
| `need(a: positive, b: _)` | 通過 | `accepted` |
| `@proofSteps` なし（本体も定数も 100,000） | 通過 | `accepted`（上限が同じなので表に出ない） |

**影響**
- 受理が緩くなることはありません。Rust 側の誤った番号は Lean が使わない部分木に当たるので、結果は不一致の停止になります（コードから考えた推測）。
- ただし、正しいプログラムの比較が道具の失敗になります。全比較の母集団にこの形があれば失敗します。
- 直しの前は照会の上限が本体の値で一致していたので、この直しで生じたと考えます（旧版では実行していません）。
- Python の側はコードを読んだだけで、実行していません。

**直しの案**
- Rust: `Holes` の腕で、`expr` があれば次の子を 1、穴なら 0 にします。
- Python: 同じく、`holes` で `"expr"` が無い項の `tail` を 0 にします。
- 回帰入力: 「穴の後ろの定数」（関数の部分適用と構成子の部分適用、本体の上限は定数と別の値）を、Rust の応答器の試験、`_test_generated_limit_exchange`、`constant-proof-steps` の fixture に足します。今の試験には穴を含む形がありません。

## 重・軽
ありません。

## 情報

1. **型変数の分岐（`matches!(local, ITy::Var(_))`）は安全と判断します。**
   - コードを読む限り、別の束縛の型変数がそのまま式の型になるのは、名前・括弧・block・with だけで、どれも出どころを記録します。
   - `if`・`match`・`handle`・`try`・呼び出し・演算の結果は、新しい型変数か宣言の型です。
   - この分岐はおそらく通りません。`== Some(binding)` だけに絞れる可能性はありますが、確かめていません。
2. **偽の事実が入る経路は、ほかに見つかりませんでした（実行）。**
   - `if`、`match`（腕の順を入れ替えた形と `Option` のパターンを含む）、総称の呼び出し、パイプ、ラムダ、`lazy`、`try`、block の中の束縛、影の別名と連鎖を、範囲変数の版と `List[Integer]` の版で試しました。
   - 負例はすべて拒否されました（主に E0474。`try` は E0441 も出ます）。`handle` は追加の lib 試験に入っているので、私は試していません。
3. **正しいプログラムの受理（実行）**
   - 直接の返却、別名の 2〜3 段の連鎖、括弧、`if`、`match`、総称、パイプは受理されました。
   - `bind ws <- block ys end block; return ws` と `match ys with case w -> w end match` で元との長さの等しさを要る形は拒否されます。範囲変数のない版でも同じです。
   - 前者は、以前の範囲変数の版では型の一致で受理されていた可能性があります（コードからの推測。旧版は実行していません）。
4. **書く値は型検査の値と一致します。**
   - `Body::for_definition` が選んだ `proof.limit` を記録し、それを書いています。
   - 別機で、依存 100,000・入口 17,000・本体 4,000 の構成を 17 の形で比較しました。指摘 1 の形以外の 16 はすべて `accepted` でした。
5. **版 20 の拒否と照合の厳しさ（コードを読んだ事実）**
   - 版 20 は、Rust の応答器、Python の読み手、`test_try_exchange.py` で拒否します。
   - 上限は一つの期待値との等号のままです。比較台本は利用者のメソッドの照会も照合するようになり、以前より厳しくなっています。
6. **期待の書き換えは不一致を消していません（機械照合）。**
   - 期待台帳は 59 行の `sha256` だけが変わり、証拠 1,003 ファイルの大きさと指紋は現物と一致しました。
   - `routing-manifest.json` は 1,938 行の版の欄だけ、`exchange-manifest.json` は 1 欄だけの変更です。
   - 固定件数の変更はありません。
7. **小さい残り**
   - `formal/tests/test_width_exchange.py` は版 21 を直に書くようになり、`width-exchange.json` の `exchangeVersions.corpus` は 20 のまま使われません。
   - `try-exchange/corpus20.json` は中身が版 21 で、名前が古くなっています。
   - `formal/tests` の固定 corpus には定数がないので、定数の欄はそれらでは確かめられません。

## 実行の記録と範囲
- **確認した版:** `43ebee895` です。レビュー中に手元の作業木の HEAD は別の記録のコミット `bd2d2601e`（docs のみ）に進みました。私は手元を変えていません。
- **別機:** mpgz690edgew の作業木は清浄で HEAD も同じです。`formal-check` を走らせるため、cargo の出力先の `formal-cli` に、`formal-exchange` 機能付きの `benitoite` をビルドし直しました（37 秒）。`surfaceCheck` は既存のビルドを使いました。一時ディレクトリは削除しました。
- **実行していないもの:** lib と統合試験の再実行、Python の自己検査、全比較。
- **Lean:** 定義の差分は見ていません。番号の数え方を確かめるために、上の 2 箇所の周辺だけを読みました。
