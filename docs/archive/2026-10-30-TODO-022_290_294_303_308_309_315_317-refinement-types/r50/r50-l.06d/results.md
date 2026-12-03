# R50-L.06d の結果

基準 B_WORK は `b2b097689210d100ab019706c4d681645b3f9671`、ブランチは `m014/r50-l.06d` である。[exchange.rs](../../../../../crates/benitoite/tests/desugar_export/exchange.rs) と本記録を変更した。

## 完了条件

| 項目 | 結果 |
|---|---|
| 本体・実装・super の採取 | 標準の AST と型検査・脱糖の結果を照合した。ソース関数273件、生成取得108件、組込み宣言349件、実装84件、メソッド本体87件、12実装の親辞書14件を得た。実装はメソッドと親辞書の宣言順を保つ。未型検査の本体、宣言に対応する本体の欠落、依存先の欠落、鍵の重複は採取時のエラーとなる |
| 対象内・外・未対応の区別 | 対象内の行は550件（通常関数271件、生成取得108件、メソッド87件、実装ごとの親辞書の行84件）。対象外は `Http.serve (fn:888) → TaskGroup.open` と `serveLoop (fn:889) → TaskGroup.spawn` の2件で、どちらも脱糖済みの組込み ID から辿った。対象外の組込みは7名。Rust の書き出しが未対応とした本体は0件 |
| 被検査本体と信頼欄 | 全件採取では実装宣言84件を保持し、信頼関数と信頼実装は各0件であった。局所の `prepareParts` では、関数 `List.map` と `mapFrom`、実装 `Monoid[String]` が被検査側に入り、依存先の `Semigroup[String]` が信頼実装に残った。同じ入力の信頼関数に `List.map` を重ねる負例は、鍵の重複として拒否された |

## 検査

Rust のコマンドは `<repo>` で実行した。Lean のコマンドは `<repo>/formal` で実行した。下の `R50_LOCK_DIR` と `R50_LOCKED_LAKE` は依頼にあるロックディレクトリと `lake-locked.sh` を指す。既定ビルドには `lakefile.toml` の `-M 12288` が適用される。

| コマンド | 終了と出力 |
|---|---|
| `cargo test --offline --locked -p benitoite --test desugar_export -- --include-ignored --skip export_desugar_corpus --nocapture` | 終了0。 `standard-bodies: 381 functions (including accessors), 349 builtin declarations, 84 implementations, {"accessor": 108, "inScope": 442, "outside": 2}`、`test result: ok. 80 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 16.95s` |
| `cargo test --offline --locked -p benitoite --lib exchange_tests::exchange::standard_body_trust_partition -- --exact` | クレート内の同じ境界も終了0。 `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2165 filtered out` |
| `LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 env lean -M 12288 <一時ディレクトリ>/StandardBodyParts.lean` | 終了0。被検査の関数、被検査の実装、信頼関数、信頼実装の順に `([fn:160, fn:161], ([impl:7452], ([], [impl:7443])))`。負例は `standard function binding overlaps a program definition: fn:160`。 `[lake-locked] wait=0s run=1s rc=0` |
| `LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 build` | 終了0。 `Build completed successfully (2586 jobs).`、`[lake-locked] wait=0s run=1s rc=0`。既存のリンカの警告（`-L/usr/local/lib` のディレクトリ不在）が出た。ビルドのログで `declaration uses 'sorry'` と `sorryAx` は0行 |
| `rustfmt --edition 2024 --config skip_children=true --check crates/benitoite/tests/desugar_export/exchange.rs` | 終了0、出力なし |
| `git diff --check` | 終了0、出力なし |

Lean の定義は追加していない。準備入口の `#print axioms` の出力は次のとおりであった。

```text
'Benitoite.Exchange.CheckInput.prepareParts' depends on axioms: [propext, Classical.choice, Quot.sound]
```

Rust の追加行に対する次のコマンドは終了1、該当0行であった。

```sh
git diff b2b097689210d100ab019706c4d681645b3f9671 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### 採取結果

全件の採取資料は `target/standard-bodies/export-<PID>/` に書く。上の Rust のコマンドが出力先を表示する。Python で3ファイルを復号し、行の内訳、被検査実装の宣言、信頼欄の件数、対象外2件の理由を照合した。網羅性の資料は match 121件、bind 18件であった。

| ファイル | バイト数 | SHA-256 |
|---|---:|---|
| `standard-bodies.json` | 1,284,037 | `c4256be13d7b8ba918f82207cc53f64aa262fda074e76c7153abf85f44cf8e98` |
| `standard-bodies-stdlib.json` | 69 | `cf74f38e1aec3ab03c31ac61e3b4e48fc76f6550ff35a577b779081d07c7cf1b` |
| `standard-bodies-coverage.json` | 46,443 | `b272533140635f16c774363833494b4d2401b5b05819e902623fe35639d2bc4e` |

### Lean の局所入力

一時的な計測用の Rust の行で、`standard_body_trust_partition` の正例と、既存の `attach_metadata` が出す表を書き出した。未加工の入力は `Benitoite.Exchange.Input.issuerEffects: expected JSON array, got 'null'` で停止した。局所試行では、対象を `List.map` と `mapFrom`、`Monoid[String]` とその親に絞った。採取した定義4行と `Option` の宣言、`List.head`・`List.tail`・`List.append` の登録を保持し、この入力にない発行とハンドラの列を空とした。親には現行の Lean 側の固定鍵 `Trait.Semigroup.String` と `Trait.Semigroup.String.combine` を明示した。負例ではこの表を保ち、信頼関数に `fn:160` と `%List.map.refined` の行を一つ加えた。局所試行の整形と失敗の再現に使ったコードは作業差分から除いた。

一時ファイル `StandardBodyParts.lean` で使った確認手順を示す。局所入力のディレクトリには、入力、組込み表、信頼宣言、空の演算子列をそれぞれ `input.json`、`builtins.json`、`stdlib.json`、`operators.json` として置く。正例は `checkParts`、信頼行を重ねた負例は `rejectOverlap` を評価する。

```lean
import Benitoite.Exchange.CheckInput

open Lean Benitoite.Exchange Benitoite.Exchange.CheckInput

def load (dir name : String) : IO Json := do
  let text ← IO.FS.readFile (dir ++ "/" ++ name ++ ".json")
  IO.ofExcept (Json.parse text)

def checkParts (dir : String) : IO Unit := do
  let (input : Input) ← IO.ofExcept (fromJson? (← load dir "input"))
  let (b : BuiltinInput) ← IO.ofExcept (fromJson? (← load dir "builtins"))
  let (s : StdlibInput) ← IO.ofExcept (fromJson? (← load dir "stdlib"))
  let (ops : List OperatorEntry) ← IO.ofExcept (fromJson? (← load dir "operators"))
  let p ← IO.ofExcept (prepareParts input b s ops)
  let m := p.materials
  IO.println (m.defs.map Prod.fst, m.impls.map Prod.fst,
    m.trustedFuns.map Prod.fst, m.trustedImpls.map Prod.fst)

def rejectOverlap (dir : String) : IO Unit := do
  try
    checkParts dir
    throw (IO.userError "overlap accepted")
  catch e =>
    unless (toString e).contains "standard function binding overlaps a program definition: fn:160" do
      throw e
    IO.println (toString e)

#print axioms Benitoite.Exchange.CheckInput.prepareParts
```

## 試験の作成時の関門

| 試験 | 守る境界 | 検出する退行 | 既存試験で届かない理由 | 本番への差し込み口 |
|---|---|---|---|---|
| `standard_body_trust_partition` | 同じ入力の被検査本体と信頼宣言の分離、実装と super の対応 | 標準関数が信頼側にも出る、選んだ標準実装が信頼側に残る、親実装や被検査実装の宣言が消える | 既存の書き出しは標準の本体を検査入力に選ばない | 不要。実際の標準ソースの型検査、脱糖、書き出しを使う |
| `export_standard_bodies` | 全標準ソースの採取と理由付きの対象外 | 非公開の補助関数や生成取得、実装のメンバーが抜ける、未型検査と対象外を混同する | 既存の全書き出しは利用者の本体を出し、標準については信頼宣言を出す | 不要。全標準の型検査と既存の変換を使う |
| 一時ファイルの `checkParts` と `rejectOverlap` | 交換資料を受けた `prepareParts` の材料と重複拒否 | 関数か実装が意図した欄に入らない、同一の関数を信頼欄にも置ける | 既存例には今回採取した通常・補助関数と super を持つ標準実装を同じ入力に置く例がない | 不要。既存の復号と `prepareParts` を呼ぶ |

## 計画との差と申し送り

C7 の署名を使った。採取資料は既存の定義・宣言・網羅性の欄を使う断片である。130件の旧核本体と採取資料の鍵の全件照合および Lean での標準本体の受理は L.06g 以降、実 ID からの正規鍵の書き出しは L.06m、新版の corpus 19・table 10 と C19 の書き手・読者の接続は R50.08c の割り当てである。全件との対応に使う標準 data の推論済み変性は L.06c/f に引き継ぐ。

作業末の work（既定の Rust lib 全件、関係する統合テスト、clippy、fmt）、sandbox 外の試験、別機の実行、全比較、独立レビューは未実施である。
