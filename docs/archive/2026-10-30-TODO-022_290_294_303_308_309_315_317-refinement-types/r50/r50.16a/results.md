# R50.16a の結果

基準 B_WORK は群 D の受け入れ `8cfa96f4326542dfc0a6030a11f73c2702348afb`、作業ブランチは `m014/r50.16a` である。
採取に使った Rust 2 ファイルの基準からの差分の SHA-256 は `984ae559b1f0a76b476b5f50579dd60d27e88935f41ce60707389fb7790df50c` である。ビルド前の空きは 70 GiB であった。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| [exchange.rs](../../../../../crates/benitoite/tests/desugar_export/exchange.rs) | 標準本体の書き出しで、選択した関数・取得関数・実装のメソッド・上位辞書の鍵を出力と双方向に照合する。対象外の行も照合する。欠落、余分な行、重複は失敗とする。全標準を選ぶ試験を加えた。 |
| [named.rs](../../../../../crates/benitoite/tests/desugar_export/named.rs) | `List.at`、`NonEmptyList.fromList`、`List.head`、`Show[Integer]` を使う入力を corpus 19、builtins・stdlib 10、coverage 8 に書き出す。二つの sidecar が同じ入力を指し、関数・組込み・実装の鍵が揃うことを確かめる。 |
| 本記録 | 完了条件、局所検査、再現手順を記録する。 |

## 標準本体と宣言の照合

採取は `cargo test -p benitoite --test desugar_export exchange::export_standard_bodies -- --exact --ignored --nocapture` で行った。終了 0、`1 passed; 0 failed`。出力は `381 functions (including accessors), 349 builtin declarations, 84 implementations, {"accessor": 108, "inScope": 442, "outside": 2}` であった。対象外は `Http.serve (fn:888) -> TaskGroup.open` と `serveLoop (fn:889) -> TaskGroup.spawn` の 2 行である。 `cargo test -p benitoite --test desugar_export exchange::export_standard_body_selection -- --exact` は終了 0、`1 passed; 0 failed`。全標準の採取時に、信頼する関数・実装の欄がともに空であることも確かめた。

同じ採取の宣言と本体からカタログを再生成し、固定の `catalog.json` と全バイトを照合した。 `cmp` は終了 0、SHA-256 は `00f1237e2f4927516f9051a7ef0fad2b6ab3349873d91133eed02a04440b051e` であった。R40 の九モジュールを含む関数・内部補助・生成取得・実装の全 552 行（範囲内 550）、組込み表 590 行、実装の宣言 84 行とメソッド・上位辞書の鍵が一致した。固定のカタログには宣言の鍵 1,027 行があり、付随する型・構成子・効果等の宣言も比較に含めた。 [R40 の在庫](../../r40/inventory.md) [固定カタログ](../../../../../formal/Benitoite/Exchange/standard/catalog.json)

束の実入口では、各束に属する行を本体として検査し、閉包から参照する旧核の本体への署名は `coreLinks` の独立した 103 対から引く。 `StandardBodyBundles.check` は、束の行と実装の親辞書の実現、検査対象の受理、信頼する関数の鍵の完全一致、信頼する実装 0、旧核の署名との一致を個別に確かめる。 [束の検査](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Check.lean) [旧核との対応](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/CoreLinks.lean)

Lean のビルドと採取は、指定の共有の `LAKE_LOCK_DIR` を使い、`lake-locked.sh codex-r50` 経由で実行した。 `build surfaceCheck` は終了 0、`Build completed successfully (2336 jobs).`。以降のコマンド中の `lake` はこの起動を表す。 `T` は一時ディレクトリ、`D` は採取先、`I B O` は `D` 内の `standard-bodies-input.json`、`standard-bodies-builtins.json`、`standard-bodies-operators.json` である。 `Keys.lean` と `StandardBundleCertificates.lean` は `formal/` から、他の操作は `<repo>` から実行した。

```sh
mkdir -p "$T/standard"
lake env lean -M 12288 --run Benitoite/Exchange/standard/Keys.lean "$D/catalog-capture.json" > "$T/keys.json"
python3 -I formal/Benitoite/Exchange/standard/generate.py "$D/catalog-capture.json" "$I" "$T/keys.json" "$T/standard/catalog.json"
cmp "$T/standard/catalog.json" formal/Benitoite/Exchange/standard/catalog.json
```

`lake env lean -M 12288 --run tests/StandardBundleCertificates.lean check N I B O` を各束に実行した。全て終了 0、`deferred=0 agrees=true`。束 3 は `fixed certificates: another body's proof and a shifted position rejected` も出した。

| 束 | `realized` | `accepted` | 実行秒（ロック待ちを除く） |
|---|---:|---:|---:|
| 1 | 64 | 64 | 113 |
| 2 | 72 | 72 | 26 |
| 3 | 68 | 68 | 33 |
| 4 | 75 | 75 | 57 |
| 5 | 54 | 54 | 12 |
| 6 | 70 | 70 | 22 |
| 7 | 76 | 76 | 14 |
| 8 | 71 | 71 | 13 |
| 計 | 550 | 550 | 290 |

## 標準本体の篩の照会と再検査

束 3 は `List.map` と内部補助 `mapFrom`、`NonEmptyList.fromList` などの篩の照会を含む。照会の上限は本番相当 4,096、比較用 40,960 であった。先行の `RunBundle.rs` と `proof_queries::probe` を同じ手順で一時ディレクトリに写し、この作業の版で `Bundle::solve` を呼ぶ応答器を作った。照会と再検査には上の 8 束の検査と同じ採取資料を渡した。 [応答器のソースとビルド手順](../r50-c.close-a/results.md#再現用の台本と資料)

| 検査 | コマンド | 終了と出力 |
|---|---|---|
| Lean の照会 | `lake env lean -M 12288 --run tests/StandardBundleCertificates.lean queries 3 I B O T/bundle3-queries.json` | 0、`bundle 3: 90 queries`。照会の形成失敗 0。 |
| Rust の応答 | `T/run-bundle T/bundle3-queries.json > T/bundle3-answers.json` | 0、`proved=88 unproved=2`、優先度 0 は `proved=15`。照会と応答の 90 行が `(path,index,candidate,priority)` と順序で一致した。 |
| Lean の再検査 | `lake env lean -M 12288 --run tests/StandardBundleCertificates.lean replay 3 I B O T/bundle3-answers.json T/bundle3-fixed.json` | 0、実行 7 秒、ロック待ち 135 秒。`bundle 3: 15 fixed certificates rechecked`。9 定義の 15 件すべてで、束 3 の実入口が使った固定証明書と位置・番号・証明書・操作列が一致した。 |
| 本体の欠落 | `lake env lean -M 12288 --run tests/StandardBundleCertificates.lean check 3 T/body-missing.json B O` | 1、`standard body capture order disagrees with catalog keys`。 |
| 本体の重複 | 同じ `check 3` に `T/body-duplicate.json` | 1、`duplicate standard body key: fn:1178`。 |
| 応答の欠落 | 同じ `replay 3` に応答 `T/reply-missing.json`、出力 `T/rejected-missing.json` | 1、`response count differs from query count`、出力なし。 |
| 応答の重複 | 同じ `replay 3` に応答 `T/reply-duplicate.json`、出力 `T/rejected-duplicate.json` | 1、`bundle response path differs at { path := [0, 4, 1, 0, 0, 1, 1, 0, 0, 1], index := 0 }`、出力なし。総行数は元の応答と同じ。 |

負例では `fn:1184` の本体と、その優先度 0 の応答を各 1 行除いた。重複の対照はそれぞれの位置に直前の行を写し、総行数を保った。採取資料を変更してから先の検査と同じ Lean の入口へ渡した。

<details>
<summary>負例の作成と証明書の照合の再現</summary>

```sh
python3 -I - "$T" "$I" <<'PY'
import json
from pathlib import Path
import sys

root, capture = map(Path, sys.argv[1:])
for kind, source, field, target in (
    ("body", capture, "definitions",
     lambda row: row["name"].endswith(" (fn:1184)")),
    ("reply", root / "bundle3-answers.json", "rows",
     lambda row: row["path"][:2] == [0, 4] and row["priority"] == 0),
):
    document = json.loads(source.read_bytes())
    rows = document[field]
    [position] = [i for i, row in enumerate(rows) if target(row)]
    duplicate = rows[position - 1] if position else rows[position + 1]
    for variant, edited in (
        ("missing", rows[:position] + rows[position + 1:]),
        ("duplicate", rows[:position] + [duplicate] + rows[position + 1:]),
    ):
        (root / f"{kind}-{variant}.json").write_text(json.dumps({**document, field: edited}))

queries = json.loads((root / "bundle3-queries.json").read_bytes())
answers = json.loads((root / "bundle3-answers.json").read_bytes())

def key(row):
    return tuple(row["path"]), row["index"], json.dumps(row["candidate"], sort_keys=True), row["priority"]

expected = list(map(key, queries["queryRows"]))
assert len(set(expected)) == len(expected) == 90
assert list(map(key, answers["rows"])) == expected
PY

python3 -I - "$T/bundle3-fixed.json" formal/Benitoite/Exchange/standard/bundle-certificates.json <<'PY'
import json
from pathlib import Path
import sys

actual, archive = [json.loads(Path(path).read_bytes()) for path in sys.argv[1:]]
wanted = {"fn:160", "fn:161", "fn:162", "fn:163", "fn:1184", "fn:1187", "fn:1188", "fn:202", "fn:203"}
assert set(actual) == wanted
expected = {}
for body in archive["bodies"]:
    key = body["capture"]
    if key in wanted:
        assert key not in expected
        expected[key] = [
            {**entry, "actions": [archive["actions"][code]
                                 for code, count in entry["actions"]
                                 for _ in range(count)]}
            for entry in body["entries"]
        ]

def index(rows):
    result = {(tuple(row["path"]), row["index"]): row for row in rows}
    assert len(result) == len(rows)
    return result

assert set(expected) == wanted
assert sum(map(len, actual.values())) == 15
for key in sorted(wanted):
    assert index(actual[key]) == index(expected[key]), key
    print(key, len(actual[key]), "proof and trace equal")
PY
```

</details>

## 利用者の corpus の局所比較

`cargo test -p benitoite --test desugar_export export_corpus_sample_with_refined_stdlib -- --nocapture` は終了 0。既存の短い corpus と新しい標準本体の参照の試験が `2 passed; 0 failed` であった。

新しい入力を `surfaceCheck C B L golden corpus-sample-with-refined-stdlib REPORT` へ渡した。C、B、L は採取先の同じ接頭辞 `corpus-sample-with-refined-stdlib` に、順に `-corpus.json`、`-builtins.json`、`-stdlib.json` を付けたファイルである。終了 0、`result.ok=true`、`definitions=5`、`implementations=1`、`trustedFunctions=1`、`trustedImplementations=0`、`unknownBuiltins=[]`。利用者の 4 定義に `List.at` の本体が加わり、`Show[Integer]` のメソッド本体を持つ実装 1 件を受理した。 `NonEmptyList.fromList` はこの入力では旧核の署名 1 件として読み、採取した本体は標準の束 3 で検査した。

同じコマンドに `--write-queries Q --proof-multiplier 10 --proof-steps 100000` を加えた実行も終了 0、`result.ok=true`。 `queries.json` の応答対象は 0 行で、`List.at` の引数の篩の候補 6 行はいずれも `internal` であった。この入力の Rust 応答は未実施（応答対象なし）。篩の証明書の往復は標準本体の束 3 で実施した。

## Rust の局所検査

Cargo には `CARGO_TARGET_DIR=<target>`、`CARGO_INCREMENTAL=0`、`CARGO_NET_OFFLINE=true` を指定した。所要は外側の時間である。

| コマンド | 終了・所要 | 出力 |
|---|---:|---|
| `cargo build -p benitoite --all-targets` | 0、53.70 秒 | `Finished dev profile` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0、18.40 秒 | `Finished dev profile` |
| `cargo fmt --all -- --check` | 0、4.10 秒 | 出力なし |
| `cargo test -p benitoite --lib exchange_tests` | 0、3.71 秒 | `15 passed; 0 failed; 1 ignored` |
| `cargo test -p benitoite --lib` | 101、106.37 秒 | `2134 passed; 6 failed; 34 ignored`。失敗は下記の sandbox の既知の失敗である。 |
| `cargo test -p benitoite --test desugar_export --test declarations --test property_library --test coverage_export` | 0、61.62 秒 | `desugar_export` 93 成功・3 無視、`declarations` 37 成功・1 無視、`property_library` 21 成功・2 無視、`coverage_export` 3 成功・1 無視。各失敗 0。 |
| `cargo build -p benitoite --features formal-exchange --example answer_proof_queries` | 0、0.15 秒 | `Finished dev profile` |
| `git diff --check` | 0 | 出力なし |

以下はすべて `runtime::io::http::tests` の sandbox の既知の失敗である。6 件とも `Operation not permitted (os error 1)` または `PermissionDenied` を出した。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

指定の追加行の検索は該当 0 行で、`grep` は終了 1 であった。 `crates/benitoite/src` の差分は空である。

```sh
git diff 8cfa96f4326542dfc0a6030a11f73c2702348afb -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## テスト作成時の関門

| 追加した試験 | 観察する契約 | 捕まえる退行 | 既存の試験との差 | 本番の差し込み口 |
|---|---|---|---|---|
| `exchange::export_standard_body_selection` | 型検査・脱糖済みの全標準の採取で、関数、生成取得、実装のメソッド・上位辞書の鍵を一度ずつ出し、対象外の理由を残す。選択した本体は信頼する宣言に入らない。 | 内部補助や生成取得の漏れ、同じ本体の重複、実装を署名に落とす、対象外の理由を失う場合に失敗する。 | 既存の `standard_body_trust_partition` は List と Monoid の部分選択を検査する。全標準の独立の鍵は固定カタログと Lean の 8 束で照合する。 | 不要。既存の採取、宣言書き出し、Lean の読者を使う。 |
| `named::export_corpus_sample_with_refined_stdlib_body_refs` | 同じ検査済みの利用者入力から出した 19/10 の表が、精密な標準関数、組込み、実装とメソッドを別々の鍵で参照する。 | 篩付きの標準関数の鍵が別の本体を指す場合、組込みを関数の欄へ入れる場合、実装またはメソッドの鍵を落とす場合に失敗する。 | 既存の `export_corpus_sample_with_refined_stdlib` は旧来の宣言欄の篩と書き出し可否を検査する。追加例では 19/10 の選択鍵を固定の期待と比べ、Lean の実入口にも渡す。 | 不要。既存の `Export::for_exchange` を使う。 |

処理系の本番コードの増減は 0 行である。試験と書き出しの補助には 179 行を追加し、定義鍵を取り出す既存処理の 5 行を共通の関数に置き換えた。

## 採取資料と生の報告

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| `catalog-capture.json` | 470,807 | `fde2fe12f43e5ef3e5faa809c4f0cabd78a5b4822e3078266995e675bc04853c` |
| `standard-bodies-input.json` | 1,337,347 | `fa7a40ae3218ec40eccc1d3c294595f3bc778b36965d8009d4d96394c468bd79` |
| `standard-bodies-builtins.json` | 139,095 | `84608a8e2b8e888862d9065b12e81b9e4640ce382713ac47d4eb0531feeb495e` |
| `standard-bodies-operators.json` | 9,281 | `984fe59c8d279c2e28a906446288a7bb8fb123f9da701da08536efe1cdd0c5b7` |
| `corpus-sample-with-refined-stdlib-corpus.json` | 8,508 | `6611dee1b85a4e54986a2ad48815ccbf9982c29c9edda4931346c72af4561593` |
| `corpus-sample-with-refined-stdlib-builtins.json` | 1,626 | `fa13bfceebbe0f7c013865c0ec0f3b665c416ae464f3ee71df72961cb5c84f6f` |
| `corpus-sample-with-refined-stdlib-stdlib.json` | 25,039 | `ade94a006d23c6e3b44d93f9cc57545f6896f32b8462d39b2d015ad10ff80b40` |
| `bundle3-queries.json` | 168,192 | `bb72c65c71996476ad62f4fbd6e9621701d40b0e484b249b4e98860b01e506c9` |
| `bundle3-answers.json` | 44,348,178 | `8084a382fd237e9e04b2e0e5d0ed11254394f2c1023a352318c2a7d0bfa9cd50` |
| `bundle3-fixed.json` | 7,448,066 | `218306da51217cdf770ed705db04d840b0289d8390b0d337d6311c46c0ee01ce` |
| 利用者入力の実入口の報告 | 1,324 | `a26848c136571f2da9dc22b1fb4e428b0c179318aabcec537756210ad7f1ca05` |
| 利用者入力の照会の報告 | 7,403 | `a8903b913322a54f7684b3fd6139e71dbb5aec51054e16a2399086a80493e853` |
| lib 全件のログ | 199,251 | `6de12b7f000460430b4217befd4086a0b9100fcc4d4aff563c90840a227e9b53` |
| 統合 4 ターゲットのログ | 11,471 | `f4053057bc92c21ebc0f6e55e6868032cceadae15a0821517fed1ab39b709866` |

## 計画との差と申し送り

基準には標準本体の採取用入口と `export_corpus_sample_with_refined_stdlib` が既にあった。既存の入口に本体の鍵の照合を加え、後者と同じ名前のフィルタで標準本体の参照を検査できるよう、追加試験の名前に `_body_refs` を付けた。短い入力の最初の試行では、`Benitoite.NonEmptyList` の import が E0321 で拒否された。既存の `Benitoite.Unofficial.NonEmptyList` に合わせて再実行し、Rust と Lean の両方で受理を確認した。

R50.17・R50.18a へは、標準の既存の束の採取先と、新しい入力キー `golden/corpus-sample-with-refined-stdlib` を渡す。後者は C7 の本体、旧核署名、組込み、実装の各参照を一件で確認できる。局所の比較で新たな P1 候補は 0 件である。群 D から渡された逆変の対照は R50.16c の指定である。

作業末の work、sandbox の外での HTTP の再実行、別機、区間と全入力の全比較は未実施で、取りまとめの割り当てである。Lean の表層の推論・検査の元ファイルには差分がなく、`generate_certificate_scan.py --check` は未実施。最大常駐量はこの単位では未取得である。

## 作業末の work（取りまとめ）

基準は `8cfa96f4326542dfc0a6030a11f73c2702348afb`（群 D の受け入れ）。手元の sandbox の外で実行した（lib の HTTP の試験を含めるため）。先に同じ指定の `--dry-run` で選択を確かめた。`CARGO_INCREMENTAL=0` を付けた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 8cfa96f4326542dfc0a6030a11f73c2702348afb --test desugar_export --test declarations --test property_library --test coverage_export` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally |
| 終了状態と時間 | 終了 0、外側の時間 280 秒、`selected checks passed` |
| lib | `2140 passed; 0 failed; 34 ignored` |
| 統合試験 | 4 ターゲットで `3 passed; 1 ignored`、`37 passed; 1 ignored`、`93 passed; 3 ignored`、`21 passed; 2 ignored`（失敗 0） |
| 記録 | 生のログ 214,904 バイト、SHA-256 `c32eeccf4511dafdd373efa3e339ed93745e3fc7bdfe107b547a29704dad6d8f` |
