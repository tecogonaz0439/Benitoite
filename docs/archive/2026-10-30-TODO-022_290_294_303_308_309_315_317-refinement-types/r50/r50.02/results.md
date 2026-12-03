# R50.02 の結果

作業日は 2026-11-21。ブランチは `m014/r50.02`、HEAD と基準 B_WORK はともに `82376144d9a7f0898ee0bef1a9edff634a695763` である。

編集先はこの単位の試験材料と本記録である。

- [resources.wat](resources.wat) と [resources.bnt](resources.bnt) は、同じ資源への二宣言、別名の書き出し、同名の別資源、同じバイト列を別パスから読む場合を含む。
- [return-u64.bnt](return-u64.bnt) と [return-expected.json](return-expected.json) は、解析対象と [C11](../signatures.md#c11-rust-の値と-lean-reader) の固定期待である。
- [probe.rs](probe.rs) は現行の公開入口から外部照合と区間の観測を取得する。[check-return.py](check-return.py) は固定期待を読み、必須欄の欠落を拒否する群 A の局所の読者である。
- 製品の Rust、Lean、既存試験、署名・交換形式・既存台本は差分0件である。

## 外部の型と C10

終了0の `"$probe" external` は、同じ `Component` の `component_type().get_export` から取り出した `ResourceType` の等号と、`pipeline::check_files` の照合結果を確認した。同じ資源を指す `Cell` と `CellTwin` の宣言 ID は別であり、関数照合もそれぞれの ID を `Borrow`・`Own` に保存した。言語の別名 `CellAlias` は元の `Cell` の ID を使った。WIT で `renamed` として書き出した資源を使う `RenamedCell` は固有の宣言 ID を持ち、元の資源を借りる関数に適合した。

```text
ResourceType: same export equal, renamed export equal, different resource and byte-identical copy unequal
readCell: Borrow(43)
readTwin: Borrow(44)
readRenamed: Borrow(45)
readAlias: Borrow(43)
makeTwin: Own(44)
other borrow: E1008 at OtherCell
copy borrow: E1008 at CopyCell
other own: E1009 at OtherCell
```

`OtherCell` は `Cell` と同じ `cell` という末尾名を持ち、同じコンポーネントの別の資源を指す。`CopyCell` は完全な書き出し名とコンポーネントのバイト列も `Cell` と一致するが、別の正準パスから読み込む。試行では `Cell`・`CellTwin`・`RenamedCell`・`OtherCell` の `Arc<ComponentSource>` が共有され、`CopyCell` の `Arc` は別であった。三つの拒否例では、各入力に照合の誤りが1件だけあり、一次位置の文字列は上の出力どおりであった。

[check_externals_counted](../../../../../crates/benitoite/src/external/check.rs) は正準パスでコンポーネントをキャッシュし、型の照合時に `resources` へ `(正準パス, ResourceType)` を登録する。[types::bind](../../../../../crates/benitoite/src/external/types.rs) はこの対と引数・結果の Wasmtime の型を照合し、`WitPlan` に宣言 ID を入れる。Wasmtime 49.0.4 の `runtime/component/types.rs::ComponentItem::from` と `runtime/component/resources/ty.rs::ResourceType` では、今回使った未インスタンス化の資源型の等号は、コンポーネントの型表の同一性と資源索引によって決まる。表示名の一覧は診断に使う。現行の [ExternalTypeSpec](../../../../../crates/benitoite/src/external/mod.rs) は `id, component, instance, name` を保持し、照合で得た資源の等価類は `check_externals_counted` の外へ渡らない。`ExternalSpec` の `WitPlan` が指すのも宣言の ID である。

[C10](../signatures.md#c10-外部の照合結果に足す欄) の追加欄は `ExternalTypeSpec.resource: u32` とする。checker が同じコンポーネントの `ResourceType` を等号で照合し、ソースの宣言順に初出の資源へ代表番号を割り当てる。交換時に `Arc<ComponentSource>` の共有関係から割り当てる `component` と合わせて、試験材料の資源の組は次のようになる。表の番号は予定する C8/C10 から求めた期待である。

| 言語の外部型宣言 | 書き出し | `(component, resource)` |
|---|---|---|
| `Cell` | `x.wasm` の `bnt:test/primary#cell` | `(0, 0)` |
| `CellTwin` | `x.wasm` の `bnt:test/primary#cell` | `(0, 0)` |
| `RenamedCell` | `x.wasm` の `bnt:test/alias#renamed` | `(0, 0)` |
| `OtherCell` | `x.wasm` の `bnt:test/other#cell` | `(0, 1)` |
| `CopyCell` | `copy.wasm` の `bnt:test/primary#cell` | `(1, 0)` |

## 早期 return の必須欄

計画の `Approx::json` に当たる現行の関数は [`Approx::observed`](../../../../../crates/benitoite/src/typeck/interval/flow.rs) である。`"$probe" return > "$scratch/return-observed.json"` は、型検査を通った `.returnMax` の本体を `typecheck_with_interval_observations` から1件取得した。既存の7欄は固定期待の対応する欄と一致し、正常継続の整数と六幅はいずれも Bottom であった。lib の `typeck::interval::flow::widths::tests::arithmetic_keeps_each_width_and_intermediate_failure` は同じ `return 18446744073709551615u64 * 1u64` を含み、内部の `returned_widths` の `UnsignedInteger64` が上限の一点区間になることを確かめている。基準の書き出しは `returnedWidths` を持たない。符号付きの `returnedInteger` は Bottom であり、六幅の return とは別に観察する。

`python3 -B "$unit/check-return.py" "$scratch/return-observed.json"` は終了0。C11 の必須欄の確認に使ったのは群 A の局所の読者である。プロファイルごとの v2 corpus・Lean reader での読取りは未実施である。

```text
C11 fixture: both required return fields and all six widths present
without returnedInteger: rejected (flow: missing returnedInteger)
without returnedWidths: rejected (flow: missing returnedWidths)
without return u64 width: rejected (returnedWidths: missing UnsignedInteger64)
baseline observation: rejected (flow: missing returnedWidths)
.returnMax: baseline normal integer and all six widths are bottom
C11 fixture: return u64 {'closed': ['18446744073709551615', '18446744073709551615']}
```

## 基準の区間 manifest の除外

`export_interval_manifest` が書き出した `manifest-interval/interval-summary.json` v1 は、18入力のうち型検査成功17入力、型検査失敗1入力（`invalid`）であった。成功した17入力で `enumerationComplete=true` と、`counts.excludedDefinitions` が `excluded` の行数に一致することを確認した。除外された30定義の理由は33出現であった。生の summary は39,728バイト、SHA-256 は `b1226ab87725a6a9ac49d9d7d78575121f798831006d8e9c3044e6a726701af0` である。

| 理由 | 出現数 |
|---|---:|
| `externalType` | 12 |
| `outsideDependentFunction` | 17 |
| `outsideGeneratedTester` | 2 |
| `outsideRangeVariable` | 2 |
| `outsideRefinement` | 0 |

二つの理由を持つ定義は、`testdata/packages/wasm-regex-same` の `.compare`（外部型と依存関数）と、`testdata/eval/tester-outside-refinement.bnt` の `.show`・`.main`（依存関数と生成判定）の3定義である。外部型12出現のうち、`testdata/packages/json-wasm-same` は `.compare` と `.pointers` の2定義、`testdata/external/resource` は `.createMany` と `.main` の2定義、`testdata/external/wit-docs-declarations` は `.main` の1定義、`testdata/packages/wasm-regex-same` は `.compare` と `WasmRegex.Pattern` の `compile`・`isMatch`・`find`・`findAll`・`replaceAll`・`count` の7定義である。

`python3 -B - "$i/manifest/manifest-interval/interval-summary.json"` に渡した集計は次のとおりである。初回は `invalid` の行に `excluded` がなく `KeyError` で停止した。型検査の成功行に `excluded` を要求し、失敗行は名前を照合するようにした。次の実行は手元の Python に `Counter.total()` がなく、合計表示で停止した。下記の `sum` で再実行し、終了0を得た。

```python
import hashlib, json, sys
from collections import Counter
from pathlib import Path

data = Path(sys.argv[1]).read_bytes()
document = json.loads(data)
assert document["kind"] == "interval-source-summary" and document["version"] == 1
inputs = document["inputs"]
assert len(inputs) == 18
classes = ("externalType", "outsideDependentFunction", "outsideGeneratedTester",
           "outsideRangeVariable", "outsideRefinement")
reasons = Counter({reason: 0 for reason in classes})
combinations = Counter()
failed = []
for row in inputs:
    if row["checker"] == "failed":
        failed.append(row["name"])
    else:
        assert row["checker"] == "succeeded" and row["enumerationComplete"] is True
        items = row["excluded"]
        assert len(items) == int(row["counts"]["excludedDefinitions"])
        assert len(items) == len({item["definition"] for item in items})
        for item in items:
            tags = item["reasons"]
            assert len(tags) == len(set(tags)) > 0 and set(tags) <= reasons.keys()
            reasons.update(tags)
            combinations[tuple(sorted(tags))] += 1
assert failed == ["invalid"]
assert sum(combinations.values()) == 30
print(f"{len(inputs)} inputs, {len(failed)} check failed, "
      f"{sum(combinations.values())} excluded definitions, {sum(reasons.values())} reason occurrences")
for reason, count in reasons.items():
    print(reason, count)
for tags, count in sorted(combinations.items()):
    print("+".join(tags), count)
print("summary bytes", len(data))
print("summary sha256", hashlib.sha256(data).hexdigest())
```

```text
18 inputs, 1 check failed, 30 excluded definitions, 33 reason occurrences
externalType 12
outsideDependentFunction 17
outsideGeneratedTester 2
outsideRangeVariable 2
outsideRefinement 0
externalType 11
externalType+outsideDependentFunction 1
outsideDependentFunction 14
outsideDependentFunction+outsideGeneratedTester 2
outsideRangeVariable 2
```

## 実行した検査

コマンドの起点は `<repo>` である。Cargo は `CARGO_NET_OFFLINE=true` で起動した。`$i` は `<repo>/target/` 内の今回の出力先、`$scratch` は一時ディレクトリ、`$unit` はこの記録のディレクトリ、`$probe` は `$scratch/probe` を表す。

| コマンド | 終了・外側の時間・出力 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了0、17.36秒。 `Finished dev profile [unoptimized + debuginfo] target(s) in 17.26s`。 |
| `cargo test -p benitoite --test declarations external -- --nocapture` | 終了0、2.64秒。 `file_uses_external_declarations_check_the_effective_contract ... ok`、`external_cannot_return_path_bases_or_path_in ... ok`。2成功、35対象外。 |
| `BENITOITE_DESUGAR_DIFF_DIR="$i/identity" cargo test -p benitoite --test desugar_export export_interval_identity -- --exact --nocapture` | 終了0、6.44秒。 `test export_interval_identity ... ok`。1成功、71対象外。 |
| `BENITOITE_DESUGAR_DIFF_DIR="$i/manifest" cargo test -p benitoite --test desugar_export export_interval_manifest -- --exact --nocapture` | 終了0、10.93秒。 `test export_interval_manifest ... ok`。1成功、71対象外。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0、7.68秒。 `Finished dev profile [unoptimized + debuginfo] target(s) in 7.53s`。 |
| `cargo fmt --all -- --check` | 終了0、4.37秒。出力なし。 |
| `rustfmt --edition 2024 --check "$unit/probe.rs"` | 終了0。出力なし。群 A の独立した試行プログラムに適用。 |
| `cargo test -p benitoite --lib` | 終了101、111.74秒。 `running 2159 tests`、`test result: FAILED. 2120 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 110.42s`。失敗は下記の sandbox の既知の失敗6件。 |
| 作業末の work、sandbox 外・別機の試験、全比較 | 未実施。取りまとめの担当である。 |

区間の二つの書き出しで、初回はリポジトリ外を出力先に指定し、いずれも `output must stay inside this repository` で終了101となった。上表はリポジトリ内の専用ディレクトリに出力して再実行した結果である。試行プログラムは次のとおりビルドした。初回の E0716 は取得したコンポーネント型を変数に束縛して修正した。末尾がハッシュのファイル名は今回の Cargo の成果物である。

```sh
rustc --edition 2024 -D warnings "$unit/probe.rs" \
  -L dependency=target/debug/deps \
  --extern benitoite=target/debug/libbenitoite.rlib \
  --extern wasmtime=target/debug/deps/libwasmtime-e021b4852ab93545.rlib \
  --extern wat=target/debug/deps/libwat-223259a67eb5af79.rlib \
  -o "$probe"
"$probe" external
"$probe" return > "$scratch/return-observed.json"
python3 -B "$unit/check-return.py" "$scratch/return-observed.json"
```

sandbox の既知の失敗は、すべて `runtime::io::http::tests` の `Operation not permitted` であった。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

次の差分検査は出力0行で、`grep` は終了1。試験の外で理由を付す行も0件である。

```sh
git diff 82376144d9a7f0898ee0bef1a9edff634a695763 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## 試験材料の作成時の関門

| 材料 | 守る観察可能な契約 | 捕まえる退行 | 既存試験で捕まらない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `resources.wat`、`resources.bnt`、`probe.rs::external` | Wasmtime の等号を根拠とする引数・結果の照合、照合後の宣言 ID と `WitPlan`、コンポーネントの共有を確かめる。 | 名前で資源を比較して同名の別資源を受理する、別名の同じ資源を拒否する、同じ資源を指す二宣言の ID を一つにする、バイト列の一致だけで別パスのコンポーネントを共有する。 | 指定の `declarations` の二件は `State` の契約と、外部結果に `PathBases` 等を使えないことを検査する。この資源の等号と宣言 ID の組を照合しない。 | 新設を要しない。Wasmtime の型取得と `pipeline::check_files` を使う。 |
| `return-u64.bnt`、`return-expected.json`、`probe.rs::return_observation`、`check-return.py` | 一つの解析済み本体に正常と早期 return の両欄を持たせ、六幅を要求する。上限の一点区間はソースと型域から固定した。 | `returnedWidths` 全体または1幅が欠ける、`returnedInteger` を省く、正常の六幅へ return を混ぜる。 | 既存の六幅の lib 試験は内部の解析値を検査する。基準の `export_interval_identity` は出現の対応を検査し、新しい返却欄の必須性を扱わない。 | 新設を要しない。既存の観測入口を使い、v2 の欄の必須性は群 A の材料で確かめる。 |

## 申し送り

- C10 の代表番号は照合中に確定できる。R50.10 で [J50-12](../detail.md#5-設計者の判断) の比較専用機能に接続し、照合後に外部表を組み立てる際はコンポーネント・資源・宣言の三つを保持する。公開署名と交換版の変更は今回の試行に含まれない。
- R50-L.02 へ C11 の正例と欠落例を渡す。R50-L.08 と R50.13 は、実際の v2 reader と書き手で同じ入力を使い、正常・返却・別本体の比較を行う。今回の基準の書き出しが C11 の必須欄を満たさないことは、群 A の局所の読者で確認した。
- R50.06・.11・.14 が扱う基準の除外は、理由の出現数と除外定義数をそれぞれ上の値と照合する。開始時点の一覧にある `outsideRefinement` は、この18入力では0出現であった。
- 計画の `Approx::json` と現行名の差、出力先指定の再実行、補助の試行での修正は上記のとおりである。対象ファイル、署名、交換形式および台本の引数の変更を要する計画のずれはなかった。
