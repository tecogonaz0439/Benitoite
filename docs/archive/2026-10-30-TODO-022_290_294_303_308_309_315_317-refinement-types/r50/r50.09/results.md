# R50.09 の結果

基準 B_WORK は `13079e804db016c46336188ee381b4c585c132b7`、作業ブランチは `m014/r50.09` である。R50-L.07a・L.07b の照会と再検査を接続した。現行の `surfaceCheck` は、Rust が答えた明示 `return` と `need(xs: [x])` を受理した。 [署名](../signatures.md#1-証明書)

## 変更先

| ファイル | 内容 |
|---|---|
| `crates/benitoite/Cargo.toml` | 既定で無効の `formal-exchange` と、同機能で有効になる比較用の example |
| `crates/benitoite/examples/answer_proof_queries.rs` | 署名どおりの五つのファイル引数と終了状態 |
| `crates/benitoite/tests/desugar_export/proof_queries.rs` | 版・入力束・候補付きの鍵・上限の検査、解き手の呼出し、操作の再計上と応答 |
| `crates/benitoite/tests/desugar_export/proof_query_syntax.rs` | 項・述語・sort の読書きと宣言の解決 |
| `crates/benitoite/tests/desugar_export/proof_query_scope.rs` | 絶対範囲と対象の読書き、記号付き範囲の未対応の理由 |
| `crates/benitoite/tests/desugar_export/certificates.rs` | 通常の書き出しで型検査の束縛を移す処理 |
| `crates/benitoite/tests/desugar_export/certificate_json.rs` | R50.07 の証明書の木と操作列の符号化を通常の書き出しと比較用で共用 |
| 本ファイル | 完了条件の証拠と申し送り |

比較用の受け口は、三文書の実バイトの SHA-256、版、標準表の識別子、入力の鍵を照合する。元の表の定義・構成子・欄を参照し、前提は照会にある順で読む。付け直された値スロットは `TermVar::Bound` に対応し、応答には同じ番号を使う。本番上限を Header の明示値または継承値と照合し、比較上限は積を `u64::MAX` で丸めた値と照合する。`StepLimit` の関数指定の位置は Header に無い。比較用の内部値でのみ空位置を使い、解き手は操作上限の数値を使用する。応答の出どころは C2 の `basis` に保持する。

`decide_recorded` の後始末まで含む `StepUsage` を、記録した操作列を `StepMeter` で再生した結果と照合する。記録の欠落による件数の不一致と、予約込みの上限による再生の停止にはそれぞれ理由を付ける。証明書を返す行には全操作を入れる。照会時の本番上限と比較用上限の違いは C17 の `aboveProductionLimit`、`comparisonLimitExceeded` で確認した。R50.09a の観測は今回の応答に使っていない。

## 完了条件の確認

以下の `Q` は `formal/.lake/build/bin/surfaceCheck`、`R` は `<target>/debug/examples/answer_proof_queries`、`T` は作業木外の一時ディレクトリである。照会と再検査で使用した `Q` の SHA-256 は L.07b の処置後の実行ファイルと同じ `d1a640cec4969540489d1a56bb70a7782bbb4aadddccf479dcf46cc49547270e` である。既定 build・A-L・レビューと処置は受け入れ済みの記録を確認した。 [L.07a の結果](../r50-l.07a/results.md)・[レビュー](../../reviews/RV-R50-L.07a.md)・[L.07b の結果](../r50-l.07b/results.md)・[レビュー](../../reviews/RV-R50-L.07b.md)

| 条件 | 実行と出力 |
|---|---|
| 明示 `return` の一巡 | `Q → R → Q` の `return`。鍵 `([0,0,1,0,0],0)`、前提3件、整数1スロット。6件とも `proved`、各1,050操作。再検査終了0、`result.ok=true`、`stage=rechecked`、`used=1`、`unused=5` |
| `need(xs: [x])` の一巡 | 同じ入口の `list`。値導入の照会の鍵は `([0,1,1,0,0,1,0,0],0)`。6件とも `proved`、各1,050操作。再検査終了0、`result.ok=true`、`used=1`、`unused=5` |
| 値スロットの付け直しと復元 | `sparse` と `sparse-two`。sort の無い元のスロットを挟む照会に、6件ずつ各1,050操作・各2,119操作を返した。再検査はともに終了0、`result.ok=true`、`used=1`、`unused=5` |
| record の射影 | `record`。前提14件の4候補は各11,750操作、前提12件の2候補は各6,463操作。全6件が `unsupported / UnsupportedKey`。再検査終了1、`no progress: no new or changed pending query`。ゴールには元の射影2箇所を保持した |
| リストの長さと展開 | `list-measure` の `0 ≤ List.length(var0)` は 792操作で `proved`。実入口の `spread` の `List.length([var2]) = 1` は全6件が2,602操作で `unsupported / UnsupportedKey`。再検査終了1、`no progress: no new or changed pending query` |
| 測度・欄の原子・未解釈関数 | `string-measure` の `0 ≤ stringBytes(var0)` は770操作で `proved`。`field-atom` の `0 < var0.a ⊢ 0 ≤ var0.a` は565操作で `proved`。欄の位置2、欄の Boolean sort への変更は終了1、`field position out of range: R/2` と `field result sort mismatch: R/0`。項 `apply` を加えた対照は終了1、`unknown term constructor apply` |
| 版・鍵・sort・別入力 | `R` の版欄なしと版2、path・index・sort・前提欄なし、同じ候補の鍵の重複、未宣言の定義、index の u32 幅超過、sort の欄数不足、Boolean の誤った sort、未知の sort は全件終了1。三文書のうち corpus の実バイトだけを変えた対照は終了1、`corpus SHA-256 mismatch` |
| 前提の改変・別の鍵 | 元の `return` 応答とともに、最初の候補の前提順を逆にした照会を再検査へ渡した。破損後の実バイトのハッシュも更新したが終了1、`round 1: recorded queries differ from the recalculated query document`。元の照会を使い、答えの path 末尾だけを変えた対照は終了1、`missing or duplicate response` |
| 操作の欠落 | 会計の試験 `proof_queries::tests::accounting_rejects_missing_work_and_reservation_overflow` を実行した。中間の `work` を除いた列は再生自体が可能でも `operations differ from the solver meter`。Lean の再検査でも答えから一操作だけを除くと `rejectedCertificates` 1件、`usedOperations does not match the action count`、比較終了1。別候補による実入口の受理は `result.ok=true` として残った |
| 本番上限と比較上限 | 本番200・比較2,000の `return` では、1,050操作の答え6件が `aboveProductionLimit` に入った。再検査終了0、`comparisonLimitExceeded=0`。本番73・比較730の `return-open` は6件が730操作で `stopped / comparisonStepsExhausted`、再検査終了1。同じ理由で、作成に続く予約を含めた再計上の上限超過も検出する。本番上限だけを Header と異なる値にし、比較上限も連動して改変した対照、比較上限だけを改変した対照は、`R` が各終了1 |
| 係数・構成子 | `2^127` の係数は解き手の起動前に `stopped / coefficientRepresentation`、`usedOperations=null`。 `(2^127−1) × (2 × var0)` は326操作で同じ理由。未知の述語 `implies` は終了1 |
| 絶対範囲と記号付き範囲 | `["sample","file"]` が `{"path":{"tree":["sample"]}}` に属する照会は34操作で `proved`。同じ範囲を `based` にすると起動前に `unsupported / symbolic based range` |
| 機能の有無の受理・診断 | 「局所 Rust 検査」を参照 |

照会を作った三文書は `formal/tests/test_proof_recheck.py` の `fixtures` を使った。

| 文書 | バイト数 | SHA-256 |
|---|---:|---|
| corpus | 65,411 | `2519e7c0a68722858d2ec529a38beabeb35064fe7ece064ec7a252ab0030ab72` |
| builtins | 2,666 | `b27bcf53784fce5ac392aa730da11605afe5487ae21c30b09d9b54e3c8499a80` |
| stdlib | 2,341 | `2cac2c6a8976585e7b2045f485db1558beca936356f2c45f90c257e6440279ab` |

### 実行の再現

`T` を空の一時ディレクトリとして、`<repo>` で次を実行する。 `case` は `return`、`list`、`record`、`spread`、`sparse`、`sparse-two`、`return-open` のいずれかを指定する。本番200の対照では `case=return` とし、両方の `--proof-steps` に200を渡す。通常の対照では100000を渡す。初回・再検査の外側上限は各60秒である。最終ビルドの8応答は再検査した文書と実バイトが一致した。

```sh
PYTHONPATH=formal/tests python3 -B -c '
from pathlib import Path
from test_proof_recheck import fixtures
import sys
fixtures(Path(sys.argv[1]))
' "$T"
"$Q" "$T/corpus.json" "$T/builtins.json" "$T/stdlib.json" certificate-scan "$case" \
  "$T/initial.json" --write-queries "$T/initial" --proof-multiplier 10 --proof-steps "$steps"
"$R" "$T/corpus.json" "$T/builtins.json" "$T/stdlib.json" \
  "$T/initial/queries.json" "$T/initial/responses.json"
python3 -B - "$T/initial" <<'PY'
from pathlib import Path
import hashlib, json, sys
root = Path(sys.argv[1])
def ref(path):
    data = path.read_bytes()
    return dict(path=path.name, bytes=len(data), sha256=hashlib.sha256(data).hexdigest())
query = root / "queries.json"
answer = root / "responses.json"
basis = json.loads(query.read_bytes())["basis"]
rounds = [dict(round=1, queries=ref(query), responses=ref(answer))]
(root / "answers-index.json").write_text(
    json.dumps(dict(version=1, runs=[dict(basis=basis, rounds=rounds)])))
PY
"$Q" "$T/corpus.json" "$T/builtins.json" "$T/stdlib.json" certificate-scan "$case" \
  "$T/recheck.json" --read-answers "$T/initial/answers-index.json" \
  --write-queries "$T/next" --write-certificates "$T/certificates" \
  --proof-multiplier 10 --proof-steps "$steps"
```

Rust の入力対照は `return` の第1候補を独立に変えた文書を使い、欄の対照は `record` の宣言を使った。前提・鍵・操作の Lean の負例では6候補を保ち、第1候補だけを変えた。前提改変では照会と応答の `queriesSha256` と索引を変え、鍵と操作の改変では照会の実バイトを保った。

## 項・述語・sort の対応

| RefinedJson の Term | Rust の Term | 条件 |
|---|---|---|
| `var` | `Var(Bound)` | 詰めた番号。照会の sort 列を外れる番号を拒否 |
| `integer`, `decimal` | `Integer`, `Decimal` | 整数・仮数を i128、scale を u32 で保持。i128 の表現外は停止 |
| `character` | `Character` | Unicode のスカラー値 |
| `float64`, `float32` | `Float64`, `Float32` | 十進文字列の64ビット列、JSON 数の32ビット列 |
| `boolean`, `unitValue`, `string`, `bytesValue` | `Boolean`, `Unit`, `String`, `BytesValue` | Bytes の各要素は 0〜255 |
| `listValue`, `setValue`, `mapValue` | `ListValue`, `SetValue`, `MapValue` | 観測されない要素の null と各列の順序を保持。Map の鍵列と値列の長さを照合 |
| `dataValue` | `DataValue` | 構成子と欄数を宣言から引く |
| `targetValue` | `TargetValue` | 絶対対象の Path・Host・Endpoint を保持。起点の写し付きの対象は未対応 |
| `field` | `Field` | 所有者・構成子・位置を照合。宣言から決まる欄の sort を照会と照合 |
| `measure` | `Measure` | `stringBytes`、`stringCharacters`、`listLength`、`bytesLength`、`mapSize`、`setSize`、`characterCode` |
| `add`, `neg`, `scale` | `Add`, `Neg`, `Scale` | i128 の係数を保持。解き手の計算が表現外に達した場合も停止 |

| RefinedJson の Pred | Rust の Pred | 条件 |
|---|---|---|
| `truth`, `falsity` | `True`, `False` | 定数 |
| `eq`, `le`, `lt` | `Eq`, `Le`, `Lt` | 整数 |
| `compare`, `floatClass` | `Compare`, `FloatClass` | sort・演算、幅・分類を保持 |
| `decimalRepresented`, `charactersIn` | `DecimalRepresented`, `CharactersIn` | 仮数の表現条件、文字の両端 |
| `member` | `Member` | 絶対範囲は対応。記号付きの `based`・`secrets` は未対応 |
| `constructorIs` | `ConstructorIs` | 構成子の宣言を参照 |
| `and`, `or`, `not` | `And`, `Or`, `Not` | 子と順序を保持 |

sort は `integer`、`character`、`float64`、`float32`、`decimal`、`boolean`、`unit`、`string`、`list`、`bytes`、`map`、`set`、`data`、`target(kind)` の14構成子に対応する。 `target` の kind は path・host・endpoint の全3種を扱う。部分的に対応する構成子は Term の `targetValue` 1種と Pred の `member` 1種である。未知の構成子や sort は形式の誤りであり、終了1で理由を出す。record・spread の `UnsupportedKey` 12件は構文を読み取った後、現行解き手の反例候補の実現が打ち切られた行である。

## 束の証明書待ち22行

R50-L.06ar と同じ採取資料を読み、`StandardBodyBundles.closure`・`selectInput`・`readMaterial` と `prepareCanonical` で束の宣言と依存を準備した。比較用の観測では走査する定義の列を `Bundle.deferred` に限定した。 `CertificateScan.collect` と `ProofQueries.report` を倍率10で呼んだ。鍵はこの診断の走査順に対応する。Rust は実際の `Bundle::solve` を一時の実行器から呼んで、照会を書いた順に C2 の前提・ゴール・sort とカタログの宣言を解決した。

この診断は束の採取資料から得た照会の内容を調べる。三文書の読者と全プログラムの受理は「完了条件の確認」に挙げた corpus 19 の実入口で確認した。束の全プログラムの受理は群 C の締めで確かめる。 [L.06 の引き渡し](../r50-l.06/acceptance.md)・[採取資料の記録](../r50-l.06ar/results.md#束-18-の検査)

| 束 | 定義 | proved | unsupported | unproved | stopped | 理由と件数 |
|---|---|---:|---:|---:|---:|---|
| 1 | `fn:973` Property.integer | 0 | 0 | 0 | 0 | Lean の `type formation failed` 6、照会なし |
| 1 | `fn:980` listOfLengthFrom | 2 | 0 | 12 | 0 | 非空のコレクションが必要 7、反例 5 |
| 1 | `fn:981` Property.listOfLength | 8 | 5 | 18 | 1 | `UnsupportedKey` 5、原子の値を実現できない 12、反例 6、比較上限で停止 1 |
| 1 | `fn:982` Property.stringOfLength | 0 | 0 | 0 | 0 | Lean の `type formation failed` 6、照会なし |
| 3 | `fn:160` List.map | 0 | 6 | 0 | 0 | `UnsupportedKey` 6 |
| 3 | `fn:161` mapFrom | 6 | 0 | 6 | 0 | 非空のコレクションが必要 6 |
| 3 | `fn:162` List.filter | 0 | 6 | 0 | 0 | `UnsupportedKey` 6 |
| 3 | `fn:163` filterFrom | 12 | 0 | 6 | 0 | 非空のコレクションが必要 6 |
| 3 | `fn:1184` NonEmptyList.fromList | 0 | 0 | 6 | 0 | 反例 6 |
| 3 | `fn:1187` NonEmptyList.tail | 0 | 0 | 6 | 0 | 非空のコレクションが必要 6 |
| 3 | `fn:1188` NonEmptyList.map | 6 | 0 | 0 | 0 | 全照会に証明書あり |
| 3 | `fn:202` Set.map | 0 | 0 | 6 | 0 | 非空のコレクションが必要 6 |
| 3 | `fn:203` Set.filter | 0 | 0 | 6 | 0 | 非空のコレクションが必要 6 |
| 4 | `fn:1149` Range.checkInteger | 6 | 30 | 0 | 0 | `UnsupportedKey` 30 |
| 4 | `fn:1162` Range.checkLength | 5 | 32 | 0 | 7 | `UnsupportedKey` 32、比較上限で停止 7 |
| 4 | `fn:1165` Range.checkedLength | 6 | 0 | 0 | 0 | 全照会に証明書あり |
| 4 | `fn:1166` Range.lengthValues | 6 | 0 | 0 | 0 | 全照会に証明書あり |
| 4 | `fn:1173` Range.checkIndex | 4 | 22 | 2 | 0 | `UnsupportedKey` 22、非空のコレクションが必要 2 |
| 6 | `fn:187` Map.map | 6 | 0 | 0 | 0 | 全照会に証明書あり |
| 6 | `fn:188` Map.filter | 0 | 0 | 6 | 0 | 非空のコレクションが必要 6 |
| 6 | `fn:1128` Scope.checkEndpoint | 36 | 0 | 0 | 0 | 全照会に証明書あり |
| 8 | `fn:1174` Range.indexValue | 6 | 0 | 0 | 0 | 全照会に証明書あり |
| 合計 | 22定義、292照会 | 109 | 101 | 74 | 8 | 走査の型形成エラー12件 |

`LEAN_PATH=<repo>/formal/.lake/build/lib/lean lean -M 12288 --run T/BundleQueries.lean N <capture>/standard-bodies-input.json <capture>/standard-bodies-builtins.json <capture>/standard-bodies-operators.json T/bundleN.json` を `<repo>/formal` で実行した。束1・3・4・6・8は終了0、照会数は順に46・72・120・48・6。束1は `incomplete=true` と報告した。診断の Rust 側は `T/bundle-probe T/bundleN.json`。5件とも終了0で全292行の結果を返した。

局所診断で保存した JSON の長さと SHA-256 は次のとおりである。

| 束 | 照会・診断のバイト数と SHA-256 | Rust の応答のバイト数と SHA-256 |
|---|---|---|
| 1 | 107,428 / `f2a4558df37cc710d42331019a3011ca430b9edde260075cad99bda856313217` | 6,577 / `39fbac96cd6e677277cd6fde98efd3eef71dcff20f8c5fe98a753cde39ba287f` |
| 3 | 117,679 / `aa6ac2400740decdc00a06eff6f9dcef2454c7b5b99e5b84932e9bbdf7c6471f` | 9,431 / `82646756a787007db3283f160e8a5c7e9fccb4a6a42e7f756cf7e718ff970d98` |
| 4 | 287,427 / `35a8825246f1630192f51f6bffef78b45fd517be9cc9dc28f6e29f093f235a0a` | 14,910 / `e805414835b6f23bf2020a9708e6fe84e8705cfc273a7f9aed82936584f13648` |
| 6 | 181,867 / `0bb157a5f4093a39432908539253b2e1d9cb37ffd30f7530c15aea4dd5692119` | 5,441 / `83e32933f8970edd75b4064684b5201e0551e44cdf1521a1a5bf8955bc7e7b5e` |
| 8 | 46,128 / `c3766d21e82ad420777afa0b71a1c7312ec8a97003340bbab3700254a6e5325c` | 617 / `3b4782aaf7267bb5606a082b835b5512cf5f63c586ffa162f61c240f66d3b2db` |

<details>
<summary>束の照会を採取する台本</summary>

```lean
import Benitoite.Exchange.StandardBodyBundles.Bundle1
import Benitoite.Exchange.StandardBodyBundles.Bundle3
import Benitoite.Exchange.StandardBodyBundles.Bundle4
import Benitoite.Exchange.StandardBodyBundles.Bundle6
import Benitoite.Exchange.StandardBodyBundles.Bundle8
import Benitoite.Exchange.ProofQueries

open Lean Benitoite.Exchange Benitoite.Exchange.CheckInput
open Benitoite.Exchange.StandardBodyBundles
open Benitoite.Release.Refinement.Surface

def main (args : List String) : IO Unit := do
  let [bundle, source, builtins, operators, output] := args | throw (IO.userError "bundle and four paths required")
  let b ← IO.ofExcept <| match bundle with
    | "1" => .ok Bundle1.bundle
    | "3" => .ok Bundle3.bundle
    | "4" => .ok Bundle4.bundle
    | "6" => .ok Bundle6.bundle
    | "8" => .ok Bundle8.bundle
    | _ => .error "unknown bundle"
  let m ← load source builtins operators
  let idx ← IO.ofExcept m.index
  let sel ← IO.ofExcept (closure idx (b.rows.map (·.key)))
  let input ← IO.ofExcept (selectInput m idx sel.bodies)
  let (i, table, ops) ← IO.ofExcept (readMaterial m input)
  let dependencies ← IO.ofExcept (coreEntries m idx coreLinks sel.core)
  let s : StdlibInput := {group := i.group, name := i.name, functions := dependencies, impls := []}
  let prepared ← IO.ofExcept (prepareCanonical i table s ops)
  let ready := CheckPreparation.prepare prepared.input prepared.materials.program
  for key in b.deferred do
    unless ready.input.defs.contains key do
      throw (IO.userError s!"missing deferred definition {key}")
  let q := {prepared.input with defs := b.deferred, impls := []}
  let scan ← IO.ofExcept <| (CertificateScan.collect q prepared.materials.program 10).mapError (fun e => e.reason)
  let report ← IO.ofExcept (ProofQueries.report scan 10)
  IO.FS.writeFile output <| (Json.mkObj [
    ("deferred", toJson b.deferred), ("queryRows", toJson (report.rows.map (·.query))),
    ("errors", toJson report.errors), ("incomplete", toJson report.incomplete),
    ("supplementalData", table.supplementalData |> toJson),
    ("dataDecls", table.dataDecls |> toJson)]).compress
  IO.println s!"bundle {bundle}: {b.deferred.length} deferred, {report.rows.size} queries, {report.errors.size} errors, incomplete={report.incomplete}"
```

Rust 側では `proof_queries.rs` を一時ディレクトリへ写し、次の本文を同じモジュールに置いた。補助の三ファイルも同じディレクトリへ写した。標準表の `include_bytes!` はその写しから `<repo>/formal/Benitoite/Exchange/standard/catalog.json` を参照した。

```rust
pub(super) fn probe(bytes: &[u8]) -> Result<Value, String> {
    let query = parse("bundle query probe", bytes)?;
    let catalog = parse("standard catalog", CATALOG)?;
    let declarations = Declarations::read(&catalog, &json!({"dataTypes":[],"records":[]}),
        &json!({"dataDecls":[]}), &json!({"standardRefs":[]}))?;
    let bundle = Bundle { declarations, inherited: StepLimit::default_limit(), multiplier: 10,
        definitions: Vec::new(), methods: BTreeMap::new() };
    let mut results = Vec::new();
    for row in array(field(&query, "queryRows")?)? {
        let limit = StepLimit {value: nat(field(row, "comparisonLimit")?)?, source: LimitSource::Default};
        let (status, reason, operations) = match bundle.solve(row, limit) {
            Ok(response) => (field(&response,"status")?.clone(),
                field(&response,"reason")?.clone(), field(&response,"usedOperations")?.clone()),
            Err(SyntaxError::Unsupported(reason)) => (json!("unsupported"), json!(reason), Value::Null),
            Err(SyntaxError::Coefficient) => (json!("stopped"), json!("coefficientRepresentation"), Value::Null),
            Err(SyntaxError::Invalid(reason)) => (json!("invalid"), json!(reason), Value::Null)
        };
        results.push(json!({"path":field(row,"path")?, "index":field(row,"index")?,
            "priority":field(row,"priority")?, "status":status, "reason":reason,"usedOperations":operations}));
    }
    Ok(json!({"rows":results}))
}
```

一時実行器の `main` から、引数に指定したファイルの実バイトを `probe` に渡し、返った JSON を保存した。 `rustc --edition 2024` に共有 build 先の `debug/deps` と、比較用構成の `benitoite`・`serde_json`・`sha2` を渡した。

</details>

## test-audit の作成時の関門

| 対照 | 守る振る舞い | 捕まえる退行 | 既存の試験で確かめられない点 | 差し込み口 |
|---|---|---|---|---|
| `accounting_rejects_missing_work_and_reservation_overflow` | 記録と解き手の使用数の一致、予約込みの上限 | 再生できる操作の欠落を成功にする、予約済みの後始末を無視して追加の操作を認める | 既存の `StepMeter` の試験は記録列と外から与えた使用数との照合を扱わない | なし。応答を出す直前の実際の再計上に独立した3操作を渡す |
| C2・C3 の局所対照 | 現行版の実入口での受理、二重の上限、前提・鍵・操作の改変の拒否 | 同じ候補の鍵を上書きする、前提や値スロットを並べ替える、別入力の答えを再利用する | L.07b の実入口の試験は手書きの答えを対象とし、Rust 側の読者と解き手を起動しない | なし。一時の台本から実際の実行ファイルを呼ぶ |
| 通常の受理と拒否 | 比較用機能の有無と通常の型検査の診断の一致 | 機能を有効にすると受理または診断の一部が変わる | 既存の書き出しの試験は一構成で診断の符号・位置を検査する | なし。同じ固定ソースを両構成の `pipeline::check_files` に渡す |

## 局所 Rust 検査

表の Cargo コマンドは `CARGO_TARGET_DIR=<target>` と `CARGO_NET_OFFLINE=true` を指定した。最終の比較用ビルド前の空きは51 GiB、既定の lib ビルド前は50 GiBだった。時間は Cargo の表示であり、最大常駐量は採取していない。

| 対象 | 実行 | 出力 |
|---|---|---|
| 比較用の全ターゲット | `cargo build -p benitoite --all-targets --features formal-exchange --locked` | 終了0、`Finished … in 24.37s` |
| 比較用の全ターゲットの Clippy | `cargo clippy -p benitoite --all-targets --features formal-exchange --locked -- -D warnings` | 終了0、`Finished … in 7.25s` |
| 操作列の独立した再計上 | `cargo test -p benitoite --features formal-exchange --example answer_proof_queries --locked` | 終了0、`1 passed; 0 failed` |
| 比較用構成で通常の書き出し | `cargo test -p benitoite --features formal-exchange --test desugar_export export_connection_examples --locked -- --exact` | 終了0、`1 passed; 0 failed; 86 filtered out`、実行1.96秒 |
| 既定構成の lib 全件 | `cargo test -p benitoite --lib --locked` | 終了101、`2132 passed; 6 failed; 34 ignored`、実行150.48秒。失敗は sandbox の既知の失敗 |
| 既定構成の書き出し・篩の領域 | `cargo test -p benitoite --test desugar_export --test refinement_domains --locked` | 終了0。 `desugar_export` は `85 passed; 0 failed; 2 ignored`、31.40秒。 `refinement_domains` は `79 passed; 0 failed`、17.12秒 |
| fmt | `cargo fmt --all -- --check` | 終了0、出力なし |
| 複数の本体と明示上限 | `Q`・`R` の `multi` | `R` は終了0。36行のうち比較上限170では `stopped` 18行、継承上限の18行は各1,050操作で `proved`。後者のうち実装メソッドは6行 |
| 上限の丸め | `Q`・`R` の `saturation`。 `--proof-steps 18446744073709551615` | 両方終了0。丸め前184467440737095516150、比較上限18446744073709551615、`proved=6` |

lib の sandbox の既知の失敗は、いずれも `runtime::io::http::tests` の下で `Operation not permitted (os error 1)` を報告した。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

通常の書き出しと同じ `pipeline::check_files` に `connection-proof.bnt` と `connection-proof-rejected.bnt` を渡した。 `require_main=false`、`deny_warnings=false` で、診断は `diag::render::render_json_line` で全件を書いた。 `rustc --edition 2024 T/check_writer_pair.rs -L dependency=<target>/debug/deps --extern benitoite=<既定または比較用のrlib> -o T/check-pair-<構成>` で両方の実行器を作り、`cmp` は終了0。出力の SHA-256 は両方 `17a299ddaa651c4015d243ab63c096d6795ba4110a29c3033d129f3fe9665b02`。

```text
connection-proof.bnt accepted=true diagnostics=0
connection-proof-rejected.bnt accepted=false diagnostics=1
{"kind":"check","severity":"error","code":"E0474","message":"the refinement condition is not satisfied","primary":{"file":"connection-proof-rejected.bnt","start":{"line":2,"column":10,"offset":59},"end":{"line":2,"column":11,"offset":60},"label":""},"secondary":[],"notes":[],"helps":[]}
```

Rust の入口の正負は `python3 -B T/controls.py "$R"`、Lean の負例は `python3 -B T/negative_recheck.py` で確認した。対照を作る変更箇所と期待は「完了条件の確認」の表に記した。初回の Python 台本で使用した `zip(strict=True)` を手元の Python が受け付けなかった。応答件数の一致を先に確かめる表明を保ち、通常の `zip` で全件を再実行した。比較用 Clippy は途中の照合で `indexing_slicing`、`wildcard_enum_match_arm`、`collapsible_match` を報告した。該当箇所の修正後、表の最終検査を行った。

```sh
git diff --check 13079e804db016c46336188ee381b4c585c132b7
git diff 13079e804db016c46336188ee381b4c585c132b7 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

空白の検査は終了0、出力なし。指定の Rust 差分走査は `git diff` が終了0、`grep` が終了1、該当0行。差分のある Rust ファイルは比較用の example と交換器である。

## 計画との差と申し送り

- 比較用の実行入口には Cargo example を使った。 `cargo run -p benitoite --features formal-exchange --example answer_proof_queries -- CORPUS BUILTINS STDLIB QUERIES RESPONSES` で起動できる。引数と交換の欄は計画どおりである。 `formal-exchange` は JSON の係数を i128 の全幅で読書きするために `serde_json/arbitrary_precision` を有効にする。
- R50.09b に、明示 `return` の record 対照の鍵・二つの射影と `UnsupportedKey` 6件を渡す。展開の前置でリストの長さを示せなかった6件も結果に残した。型形成で照会が出なかった束1の2定義を含め、束の受理は群 C の締めで確認する。
- 現行の `surfaceCheck` が発行する未変換プログラムの照会を実入口で確認した。 `surfaceCheckAll` の定義・実装の照会は R50-L.11 と R50.17、ライブラリへの共用は R50.21、記号付き範囲の接続は R50.15a へ渡す。
- 作業末の work、Lean の再ビルド・A-L の再実行、sandbox 外の試験、別機、全比較は未実施である。Lean のソースと git の履歴には変更を加えていない。

## 作業末の work（取りまとめ）

基準は `13079e804db016c46336188ee381b4c585c132b7`。手元の sandbox の外で実行した（lib の HTTP の試験を含めるため）。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 13079e804db016c46336188ee381b4c585c132b7 --test desugar_export --test refinement_domains`（先に同じ指定の `--dry-run` で選択を確かめた） |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally、licenses、advisories（理由はいずれも `crates/benitoite/Cargo.toml` の変更） |
| 終了状態と時間 | 終了 0、外側の時間 220 秒、`selected checks passed` |
| lib | `2138 passed; 0 failed; 34 ignored` |
| 統合試験 | `desugar_export` `85 passed; 0 failed; 2 ignored`、`refinement_domains` `79 passed; 0 failed` |
| 記録 | 生のログ 282,836 バイト、SHA-256 `69d1402bce8042ddff7f3e647339d17e45d121c6ecce262ffaefe29120b47657` |

勧告の照合（advisories）は、両 manifest で勧告を検出した（単位の終了は 0。07-03 の定めにより不合格の条件にしない）。workspace は 12 件（`rustix` 1.1.5 の RUSTSEC-2026-0486、`wasmtime` 49.0.4 の RUSTSEC-2026-0422・0423・0424・0566〜0573）、fuzz は `wasmtime` 49.0.4 の 11 件である。改造の最初の照合（2026-10-30、[security-advisories](../../security-advisories.md)）は両対象とも 0 件で、`Cargo.lock` の SHA-256 は同じ（`075ddfa3…`）なので、いずれも改造の開始の後に公開された勧告である。取りまとめが設計者に報告し、次の改造の最初の判断へ引き継ぐ。生の出力と対象別の結果は [advisories/20261122T193151Z/](../../advisories/20261122T193151Z/report.json) に置いた（パスは `<repo>`・`<home>`・`<tmp>` に置換済み）。
