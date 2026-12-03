# R50.07 の結果

基準 B_WORK は `29802d4a83ec95c40c7e43c067919c91b6da0174`、作業ブランチは `m014/r50.07` である。基準に対して、証明書一件の書き出しと群 B の残り三件を実装した。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| [`tests/desugar_export/certificates.rs`](../../../../../crates/benitoite/tests/desugar_export/certificates.rs) | 証明書・反証・等号の三配列を根から辿り、C3 の一件を C4 の構成子で書く。係数・境界・切断点・乗数・除数は既存の精密な整数の書き出しを使う。操作列と予約票を記録順に書く。 |
| [`tests/desugar_export/refined.rs`](../../../../../crates/benitoite/tests/desugar_export/refined.rs) | 証明書の書き手を接続し、既存の項・述語・sort・構成子名の変換を共有する。 |
| [`tests/desugar_export/exchange.rs`](../../../../../crates/benitoite/tests/desugar_export/exchange.rs) | ラムダと部分適用の穴の注釈を出力する位置で、篩が `Image::Dropped` になれば失敗する。明示ラムダの退行試験を加えた。 |
| [02-05「型検査器」](../../../../design/02-impl/02-05-typechecker.md#出力) | 出力の表に `TypeckOutput::alias_types` の保持条件・鍵・用途を記載した。 |
| [R50.05 の結果](../r50.05/results.md#data-型の欄を読む-lean-の入口) | `Person.nickname` の申し送りを、R50-L.Bfix で閉じた結果に合わせた。 |

## 完了条件

| 項目 | 確認方法と結果 |
|---|---|
| 根から三配列の全構成子を辿る | `export_logic_certificate_encodings` で証明書・反証・等号の配列を使う三例を固定 JSON と照合した。Lean の再読でも各例の鍵と JSON の再符号化が一致した。Rust の節の7・9・9構成子、線形導出2種、等号の意味2種、登録済み補題14種を個別に扱う。 |
| 係数の精度、符号、順 | 線形反証では、係数と除数が `170141183460469231731687303715884105727`、結合の境界が `-170141183460469231731687303715884105726` である。Rust の出力を整数の字面まで照合し、Lean の再生で `linear: proved`、係数列 `[1,0]` を `[0,1]` にすると `reordered-coefficients: Benitoite.Release.Refinement.ProofStop.malformed` となった。 |
| 操作列と予約票 | `ActionLog` が記録した生成・作業・破棄を順に出力し、票は `[0,"body"]` と照合した。Lean は票番号を1にした例と操作列を逆順にした例を `malformed`、上限を3から2にした例を `stepsExhausted` と判定した。 |
| 独立の正例3件 | Rust の `check_certificate`、固定した JSON とのバイト列の照合、Lean の `LogicCertificateEntry` の読取りと `checkAccounted` が、閉じた葉・線形反証・等号を含む分岐で成功した。出力は `closed: proved`、`linear: proved`、`branch-equality: proved` であった。 |
| 根・枝・未知の節 | Rust の書き手は根のない木を `missing logic certificate root`、文脈の外の局所値を参照する証明書を `unmappable logic certificate term or predicate` で拒否した。Lean は証明書欄の欠落、右枝の欠落、未知の構成子を読取り時に拒否し、左右を交換した枝を再生時に `malformed` と判定した。 |
| 既存の再生行 | `proof::kernel::tests::entries_match_lean_replay_rows` の結果は下表に示す。 |

Lean の `valueBindingRefl`、`valueSlotTransfer`、`listValueLength` に対応する節は基準の Rust の `BuiltinLemma` にない。Rust の書き手は既存の Rust の値から変換する。供給した操作列の上限と予約票は既存の Lean の `checkAccounted` が検査する。

## 群 B の残り

| 所見 | 処置と結果 |
|---|---|
| 軽-N1 | `lambda_annotation` から引数・結果・潜在効果の型を書く間、`Image::Dropped` を明示の失敗にした。明示ラムダの結果注釈に別の関数の局所束縛を入れた試験は、修正前に `test did not panic as expected` で終了101、修正後に `exchange_rejects_unmappable_lambda_annotation - should panic ... ok` で終了0であった。 |
| 軽-N4 | 02-05「出力」に別名の束縛番号ごとの展開済みの型を加えた。保持条件と引数の束縛番号を `TypeckOutput` の定義、宣言だけの収集からの代入、在庫の読者と照合した。 |
| 情報 | R50.05 に「閉じた（R50-L.Bfix）」と、同じ入力での比較1件・不一致0件を記載した。今回の `Person.nickname` の再実行は未実施である。 [R50-L.Bfix の比較](../r50-l.bfix/results.md) |

## test-audit の作成時の関門

| 試験 | 観察できる契約 | 捕まえる退行 | 既存の試験で届かない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `export_logic_certificate_encodings` | Rust の木と操作列を Lean の証明書一件に書き出せる。符号と整数の精度、子・係数・操作の順、予約票、変換不能の失敗を観察する。 | 枝の取り違え、係数の丸めや並べ替え、操作または票の欠落、根のない木や写せない述語の黙認。 | Rust のカーネルの試験は交換バイト列を読まない。既存の Lean の手書き例には Rust の書き手が入らない。 | 不要。既存の `CertificateTree`、`ActionLog`、交換の直列化と Lean の読取り・再生を使う。 |
| `exchange_rejects_unmappable_lambda_annotation` | 明示ラムダの注釈を文脈に写せない場合に、交換を失敗にする。 | 結果型の篩を落とし、基の型で脱糖比較へ渡す。 | 既存の依存ラムダの入力は有効な束縛を参照するため、注釈の変換に失敗した経路を通らない。 | 不要。型検査済みの入力の注釈だけを壊し、既存の `named_definitions` を呼ぶ。 |

## 検査の記録

Rust のコマンドは `<repo>` で `CARGO_NET_OFFLINE=true` を指定して実行した。

| コマンド | 終了状態と出力 |
|---|---|
| `cargo test -p benitoite --test desugar_export export_logic_certificate_encodings -- --nocapture` | 終了0。 `export_logic_certificate_encodings ... ok`。 `1 passed; 0 failed; 0 ignored; 0 measured; 78 filtered out`。 |
| `cargo test -p benitoite --test desugar_export exchange_rejects_unmappable_lambda_annotation` | 終了0。 `exchange_rejects_unmappable_lambda_annotation - should panic ... ok`。 `1 passed; 0 failed; 0 ignored; 0 measured; 78 filtered out`。 |
| `cargo test -p benitoite --test desugar_export` | 終了0。 `78 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out`。 |
| `cargo test -p benitoite --lib proof::kernel::tests::entries_match_lean_replay_rows` | 終了0。 `proof::kernel::tests::entries_match_lean_replay_rows ... ok`。 `1 passed; 0 failed; 0 ignored; 0 measured; 2162 filtered out`。 |
| `cargo test -p benitoite --lib exchange_tests` | 終了0。 `9 passed; 0 failed; 0 ignored; 0 measured; 2154 filtered out`。 |
| `cargo build -p benitoite --all-targets` | 終了0。 ``Finished `dev` profile [unoptimized + debuginfo] target(s)``。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0。 ``Finished `dev` profile [unoptimized + debuginfo] target(s)``。 |
| `cargo fmt --all -- --check` | 終了0、出力なし。 |
| `cargo test -p benitoite --lib` | 終了101。 `2124 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out`。失敗は下記の sandbox の既知の失敗6件で、各件に `Operation not permitted` が出た。 |
| `lake env lean -M 12288 --run "$R50_TMP/ReplayExport.lean" "$R50_TMP"` | `<repo>/formal` で終了0。正例3件の再生と負例8件の拒否・停止を確認した。コマンドと出力は下記のとおりである。 |

`cargo test -p benitoite --lib` の sandbox の既知の失敗は、`runtime::io::http::tests` の次の6件である。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

最初の符号化試験で分岐の固定 JSON の閉じ括弧が一つ多いと分かり、括弧の対応を数え直して直した。根の確定後に節を加える試行は既存 API が `UnreachableNode` で断ると分かったため、書き手の負例には未確定の根と写せない述語を用いた。最初の lib の局所フィルタと全ターゲットのビルドは共有の書き手を組み込む際に `E0432` と `E0425` で終了101であった。共有のモジュールからの相対参照に直し、再生用の JSON をテストの捕捉出力へ書く形にした。Clippy の初回は注釈の試験入力を探す箇所の `wildcard_enum_match_arm` で終了101であった。関数宣言を `let … else` で選ぶ形に改め、再実行で通った。

次の照合の出力は0行であり、終了状態は `git diff=0 grep=1` であった。`git diff --check` は終了0であった。

```sh
git diff 29802d4a83ec95c40c7e43c067919c91b6da0174 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### Lean の読取りと再生

`R50_TMP` は一時ディレクトリである。正例は Rust の捕捉出力の JSON バイト列を使った。破損例は各正例の指定箇所を一つずつ変えた。上限の負例では、入力の操作列をそのまま使って適用する上限だけを変えた。

```sh
CARGO_NET_OFFLINE=true cargo test -p benitoite --test desugar_export export_logic_certificate_encodings -- --nocapture > "$R50_TMP/encodings-final.log" 2>&1 && \
python3 "$R50_TMP/make-rows.py" "$R50_TMP" && \
(cd formal && lake env lean -M 12288 --run "$R50_TMP/ReplayExport.lean" "$R50_TMP")
```

```text
closed: proved
linear: proved
branch-equality: proved
swapped-branches: Benitoite.Release.Refinement.ProofStop.malformed
reordered-coefficients: Benitoite.Release.Refinement.ProofStop.malformed
wrong-ticket: Benitoite.Release.Refinement.ProofStop.malformed
reordered-actions: Benitoite.Release.Refinement.ProofStop.malformed
action-limit: Benitoite.Release.Refinement.ProofStop.stepsExhausted
missing-root: decode rejected: Benitoite.Exchange.LogicCertificateEntry.certificate: no inductive tag found
missing-branch: decode rejected: Benitoite.Exchange.LogicCertificateEntry.certificate: property not found: right
unknown-node: decode rejected: Benitoite.Exchange.LogicCertificateEntry.certificate: no inductive constructor matched
```

#### `make-rows.py`

```python
from copy import deepcopy
import json
from pathlib import Path
import sys

out = Path(sys.argv[1])
names = {"closed", "linear", "branch-equality"}
rows = {}
for line in (out / "encodings-final.log").read_text().splitlines():
    name, _, payload = line.partition("\t")
    if name in names:
        assert name not in rows
        rows[name] = json.loads(payload)
        (out / f"{name}.json").write_bytes(payload.encode("utf-8"))
assert rows.keys() == names
closed, linear, branches = (rows[name] for name in ("closed", "linear", "branch-equality"))

def write(name, row):
    (out / f"{name}.json").write_text(json.dumps(row))

row = deepcopy(closed)
del row["certificate"]
write("missing-root", row)
row = deepcopy(closed)
row["certificate"] = {"unknown": {}}
write("unknown-node", row)
row = deepcopy(branches)
del row["certificate"]["cases"]["right"]
write("missing-branch", row)
row = deepcopy(branches)
cases = row["certificate"]["cases"]
cases["left"], cases["right"] = cases["right"], cases["left"]
write("swapped-branches", row)
row = deepcopy(linear)
refutation = row["certificate"]["refute"]["proof"]
for _ in range(3):
    refutation = refutation["consume"]["next"]
refutation["derive"]["next"]["derive"]["step"]["round"]["expected"]["coefficients"].reverse()
write("reordered-coefficients", row)
row = deepcopy(closed)
row["actions"][2]["destroy"]["ticket"][0] = 1
write("wrong-ticket", row)
row = deepcopy(closed)
row["actions"].reverse()
write("reordered-actions", row)
```

#### `ReplayExport.lean`

```lean
import Benitoite.Exchange.RefinedJson
open Lean Benitoite.Exchange Benitoite.Release.Refinement

def readRow (dir : System.FilePath) (name : String) : IO (Except String (Json × LogicCertificateEntry)) := do
  let bytes ← IO.FS.readFile (dir / (name ++ ".json"))
  return do
    let json ← Json.parse bytes
    let row ← fromJson? json
    return (json, row)

def main (args : List String) : IO Unit := do
  let [dir] := args | throw (IO.userError "expected input directory")
  let big : Int := 170141183460469231731687303715884105727
  let premise : Pred := .le (.scale big (.var 0)) (.integer (1 - big))
  let goal : Pred := .le (.var 0) (.integer (-1))
  let branch : Pred := .or .truth (.and .truth .truth)
  let rows : List (String × String × Nat × Pred × Pred × Option ProofStop) := [
    ("closed", "closed", 3, .truth, .truth, none),
    ("linear", "linear", 0, premise, goal, none),
    ("branch-equality", "branch-equality", 0, branch, .truth, none),
    ("swapped-branches", "swapped-branches", 0, branch, .truth, some .malformed),
    ("reordered-coefficients", "reordered-coefficients", 0, premise, goal, some .malformed),
    ("wrong-ticket", "wrong-ticket", 3, .truth, .truth, some .malformed),
    ("reordered-actions", "reordered-actions", 3, .truth, .truth, some .malformed),
    ("action-limit", "closed", 2, .truth, .truth, some .stepsExhausted)]
  for (name, file, limit, p, q, expected) in rows do
    let .ok (json, row) ← readRow ⟨dir⟩ file | throw (IO.userError (name ++ " failed to decode"))
    unless row.path == [4, 1] && row.index == 2 && toJson row == json do
      throw (IO.userError (name ++ " changed on re-encoding"))
    let result := checkAccounted limit row.actions p q row.certificate
    match result, expected with
    | .proved _, none => IO.println (name ++ ": proved")
    | .stopped actual, some stop =>
      unless actual == stop do throw (IO.userError (name ++ " wrong stop"))
      IO.println (name ++ ": " ++ reprStr actual)
    | _, _ => throw (IO.userError (name ++ " unexpected result"))
  for name in ["missing-root", "missing-branch", "unknown-node"] do
    match ← readRow ⟨dir⟩ name with
    | .error message => IO.println (name ++ ": decode rejected: " ++ message)
    | .ok _ => throw (IO.userError (name ++ " accepted"))
```

## 計画との差と申し送り

証明書の一件の書き出しを加えた。実際の型検査が採用した問い合わせの観測と照合は R50.09a、鍵の割り当てと corpus の `logicCertificates` への接続は R50.09 の作業である。署名、交換の形式、既存台本の引数に変更はなかった。テスト専用の Rust ファイルに2試験を加えた。処理系本体のコードの変更は0行である。

作業末の work、sandbox 外でしか通らない試験、別機の実行、全比較、群のレビューは未実施である。
