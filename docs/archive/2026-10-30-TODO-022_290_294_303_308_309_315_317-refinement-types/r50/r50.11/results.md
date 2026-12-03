# R50.11 の結果

## 再開前の記録

基準 B_WORK は `73fd45f4145d83a6cecfde582cae3c93e02d439c`、作業ブランチは `m014/r50.11` である。変更したファイルは本記録のみである。区間の型付き材料に外部型を含めるには、編集指定にない書き出し器と固定試験を変更する必要があるため、実装を停止した。

## 停止箇所

区間の書き出しは `definitions_recorded(p, &core, true)` を使う。この経路では `Surface::ty_mode` が外部型を `outside("external type")` にし、外部関数の名前を C9 の `externalName` にする分岐も `record_origins` が偽の場合に限る。`manifest.rs` に届いた時点で、元の型の名目 ID は区間の本文にない。`exclusion_reasons` から表示名を取り除くと列挙が未完了になる一方、本文を材料へ加えるには元の型と呼出しを出す必要がある。[区間の書き出し器](../../../../../crates/benitoite/tests/desugar_export/interval/manifest.rs#L165) [外部型の分岐](../../../../../crates/benitoite/tests/desugar_export/exchange.rs#L1755) [外部関数の分岐](../../../../../crates/benitoite/tests/desugar_export/exchange.rs#L2120)

通常の corpus 19 は同じ入力から C8 の表および C9 の型と呼出しを出す。この既存の表現を区間側でも保持するには、少なくとも次の三箇所を編集範囲に含める必要がある。

| 編集箇所 | 必要な変更 |
|---|---|
| `export/exchange.rs` | 元位置を記録する区間の経路でも、外部型の名目 ID と外部呼出しの関数 ID を書き出す。 |
| `export/interval/source.rs` | `Walk::children` が `externalName` を子のない式として列挙し、通常解析の位置と照合できるようにする。現行の分岐では未知の式として停止する。 |
| `export/interval.rs` | `export_interval_manifest` の独立期待を更新する。現行の試験は総除外 30 定義と、`json-wasm-same` の `.compare`・`.pointers` に `externalType` が付くことを明示している。 |

また、区間の実読者は埋込み Surface 18 を要求し、Rust の manifest 用 corpus は 17 を出す。既存の出力を `intervalDiff` に渡すと終了 2 で版を拒否した。この版差は R50.13・R50.16b への既知の引き渡しである。現行の Lean の区間射影は外部型の ID を `%external:<id>` に写し、`externalName` の ID を評価用の式には残さない。C8・C9 の型付き材料の保持と、区間評価の可否は別々に照合する必要がある。[区間の読者](../../../../../formal/Benitoite/Interval/Exchange.lean#L663) [区間への射影](../../../../../formal/Benitoite/Interval/SurfaceSyntax.lean#L232) [先行の引き渡し](../r50-l.06/acceptance.md#引き渡し)

## 完了条件

| 条件 | 基準版で確かめた結果と残り |
|---|---|
| `.compare`・`.pointers` を含む外部理由 0 | `export_interval_manifest` の固定 18 入力（検査成功 17、拒否 1）から集計した。総除外 30 定義。理由別の出現は `externalType` 12、`outsideDependentFunction` 17、`outsideRangeVariable` 2、`outsideGeneratedTester` 2。外部理由 0 の条件は未達である。 |
| 評価不能でも型付き区間材料を保持 | 外部理由の付く 12 定義の全 16 本体が `interval-observations.json` にあった。対応する 12 定義のすべてが `interval-material.json` の `modules[].definitions[]` になかった。 |
| coverage・脱糖の型付き入力 | 同じ書き出しの通常 corpus 19 では、下表の 4 入力すべてで `excluded=[]`、外部宣言は計 32 行、定義内の `outOfScope` は 0。対応する coverage 8 には 3 入力で `external` 型タグが各 1 件あり、`wit-docs-declarations` には match・binding がともに 0 件だった。深い外部型を追加した入力と Lean の網羅性・脱糖との照合は未実施。 |
| List・Option・Result・record の経路、同一 ID、別名・別資源・不正置換 | 新規の対照は未実施。先行の R50.10 は Option の結果、別名と別資源の書き出しを確認している。基準版の `external_cannot_return_path_bases_or_path_in` はスカラーの受理と、record・List・Option・Result に入れた対象型を含む 10 件の `E1010` を確認した。 |
| L.05 の準備の拒否 17 件 | 元の負例と理由は [L.05 の実 CLI の結果](../r50-l.05/results.md#基準版と候補版の実-cli-の出力) および [FormatExamples.lean の固定式](../../../../../formal/Benitoite/Exchange/FormatExamples.lean#L559)にある。同一宣言の Rust 入力の固定、個別の理由の照合、型付き資料だけの例の対応可否の判定は未実施。上述の `E1010` の既存試験は、17 件の個別照合には数えない。 |
| 深さ 100 と節点 100,000 の各境界内・境界超過 | 入力の作成と、Rust・Lean の両方での実行は未実施。 |
| 篩付き外部呼出しの証明書付き再検査 | 同一入力への `surfaceCheck --write-queries`、`answer_proof_queries`、`surfaceCheck --read-answers` の連続実行は未実施。 |

### 区間に残る外部型の全件

| 入力 | `externalType` が付く定義 | 定義数／本体数 |
|---|---|---:|
| `testdata/external/resource` | `.createMany`、`.main` | 2／2 |
| `testdata/external/wit-docs-declarations` | `.main` | 1／1 |
| `testdata/packages/json-wasm-same` | `.compare`（別本体 1）、`.pointers`（別本体 2） | 2／5 |
| `testdata/packages/wasm-regex-same` | `.compare`（別本体 1、`outsideDependentFunction` も付く）、`WasmRegex.Pattern` の `compile`・`isMatch`・`find`・`findAll`・`replaceAll`・`count` | 7／8 |

`interval-summary.json` の `inputs[].excluded[]` を全件読み、理由を出現ごとに数えた。各外部行について、同じ `group:name` の観測に `bodies[]` の全名称があり、同じ材料に `definition` がないことを確かめた。通常の corpus と coverage は同じ試験の出力を `group` と `name` で照合した。採取した出力の識別値は次のとおりである。

| 出力 | バイト数 | SHA-256 |
|---|---:|---|
| `interval-summary.json` | 39,728 | `b1226ab87725a6a9ac49d9d7d78575121f798831006d8e9c3044e6a726701af0` |
| `interval-material.json` | 2,298,992 | `57ad83059ae1969e958f3fb10ca2e7e87027a96152433cab1378f28a87c888d7` |
| `interval-observations.json` | 3,827,260 | `95416e1a10eddde3693c659592a281ffb78be0cbeaaa11e8cdd056c3a1f77a96` |
| `interval-manifest-corpus.json` | 2,335,918 | `040348476fc8aa9abf9cd621a861eb4600356a86e74cc6131e74f3cbc6adfeda` |
| `manifest-corpus.json` | 1,446,329 | `a6d983990fb87ac08a23b6e302f06f93a6e27a6c74ab17e46d896902bd660d02` |
| `manifest-coverage.json` | 46,709 | `49b621232ca07373dc3bb6b22faa2661a21c738694c97e290f68ad862ca4a1fb` |

## 局所検査

`<repo>` で Rust のコマンドを実行し、指定の共有 `CARGO_TARGET_DIR`、`CARGO_INCREMENTAL=0`、`CARGO_NET_OFFLINE=true` を設定した。試験の既定出力先は `target/interval-manifest/export-<pid>/manifest-interval/` である。秒数は外側の時間である。

| コマンド | 終了・時間 | 出力 |
|---|---|---|
| `cargo test -p benitoite --test desugar_export export_interval_manifest -- --exact --nocapture` | 0、36.83 秒 | `1 passed; 0 failed; 0 ignored; 86 filtered out`。現行の除外条件で成功。 |
| `cargo test -p benitoite --test declarations external_cannot_return_path_bases_or_path_in -- --exact` | 0、3.86 秒 | `1 passed; 0 failed; 0 ignored; 37 filtered out`。 |
| `cargo test -p benitoite --test coverage_export` | 0、2.77 秒 | `3 passed; 0 failed; 1 ignored`。独立の全件生成 `export_coverage` は未実施。 |
| `formal/.lake/build/bin/intervalDiff analyze <出力先>/interval-manifest-corpus.json <tmp>/interval-reader.json` | 2 | `intervalDiff: unsupported Surface version; regenerate with the current exchange version`。 |
| `cargo build -p benitoite --all-targets` | 0、50.16 秒 | `Finished`、dev profile の表示は 50.04 秒。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0、18.46 秒 | `Finished`、dev profile の表示は 18.33 秒。 |
| `cargo fmt --all -- --check` | 0、3.99 秒 | 出力なし。 |

`cargo test -p benitoite --lib` は未実施。Rust の変更がなく、sandbox の既知の失敗 6 件は今回再計数していない。試験の追加がなく、test-audit の作成時の関門を適用する新規試験はない。作業末の work、別機、sandbox 外の試験、全比較、独立レビューは未実施である。

## Rust 本体の差分

```sh
git diff 73fd45f4145d83a6cecfde582cae3c93e02d439c -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

該当 0 行、`grep` の終了値は 1。`git diff --check 73fd45f4145d83a6cecfde582cae3c93e02d439c` は終了 0、出力なし。

## 計画との差と申し送り

計画の編集範囲では現行の除外を解消できず、基準版の局所検査と残件の特定までを行った。取りまとめで区間の書き出し器・列挙器・固定試験を含む編集範囲と、埋込み Surface 17/18 の切替をどの単位で行うかを確定する必要がある。今回の版の拒否は既知の交換版の差であり、型検査の P1 候補は未判定である。

| 残る手順 | 検査・受け入れ | 見込み |
|---|---|---|
| 区間の外部型と呼出しの書き出し | 固定 18 入力で定義・別本体・型と ID を照合し、外部理由 0 を確認する。埋込み版をそろえた実読者へ渡す。 | 不明 |
| 外部署名と coverage の対照 | 深い経路、L.05 の 17 件、上下限の 2 対、篩付き外部呼出しの証明書付き再検査を実行し、Rust が受理する判定差を P1 候補として記録する。 | 不明 |
| 取りまとめ | 作業末の work、全比較、群 C の独立レビューと処置の確認を行う。 | 不明 |

## 再開後の変更

基準とブランチは初回の記録と同じである。追加指定に従い、`crates/benitoite/tests/desugar_export/` の区間の書き出し器・列挙器・固定試験を編集した。

| ファイル | 変更 |
|---|---|
| [exchange.rs](../../../../../crates/benitoite/tests/desugar_export/exchange.rs) | 元位置を記録する経路でも C9 の `external` と `externalName` を書き出す。 |
| [interval/source.rs](../../../../../crates/benitoite/tests/desugar_export/interval/source.rs) | `externalName` を子のない出現として列挙し、通常解析が付けた `FunName` と照合する。書き出す式には関数 ID を保持する。 |
| [interval/manifest.rs](../../../../../crates/benitoite/tests/desugar_export/interval/manifest.rs) | 旧 `externalType` を許容除外の一覧から除いた。未認識の理由を列挙未完了として報告する既存の経路を使う。 |
| [interval.rs](../../../../../crates/benitoite/tests/desugar_export/interval.rs) | 固定18入力の総除外を19定義とし、外部理由0件を確認する。 |
| [desugar_export.rs](../../../../../crates/benitoite/tests/desugar_export.rs)、[外部ソース](../../../../../crates/benitoite/tests/desugar_export/external-deep.bnt)、[コンポーネント](../../../../../crates/benitoite/tests/desugar_export/external-deep.wat) | 深い使用経路を同一ソースから区間・網羅性・脱糖へ書き出す。別の名目型・資源・成分への差し替えを検査する。 |
| 本記録と `evidence/` | L.05 の元入力の再生成、Rust の対応入力、上限の両側、区間の固定入力の照合を再現する資料を置いた。 |

### 区間・網羅性・脱糖

`export_interval_manifest` の固定18入力では検査成功17、入力拒否1、総除外19定義だった。理由別の出現は `externalType` **0**、`outsideDependentFunction` 17、`outsideRangeVariable` 2、`outsideGeneratedTester` 2である。Python の照合では、外部理由だけが付いていた11定義の型付き材料と14本体の観測を確認した。`json-wasm-same` の `.compare` は別本体1、`.pointers` は別本体2を保った。`wasm-regex-same` の `.compare` には従来の `outsideDependentFunction` が残り、その2本体は通常観測にある。[全11定義を照合する台本](evidence/interval-check.py)

`exports_deep_external_paths` は、`List[Option[Result[Envelope[Cell], String]]]` の引数・結果で、同じ `Cell` の名目 ID と `Element → Option.Some.0 → Result.Ok.0 → Envelope.0` の経路を確認した。引数は借用、結果は所有である。二段の別名は `Cell` と同じ ID を指す。同一資源の別宣言は別 ID になり、呼出しの実引数をその型に変えると `E0401` で拒否した。別資源と別成分を引数の署名に使うと `E1008` で拒否した。Lean の実入口で結果の使用行の ID だけを同一資源の別宣言・別資源・別成分に変えた3対照は、すべて終了2、`external resource uses mismatch` だった。

深い入力では通常解析の `unsupportedBodies` は2である。区間材料には両方の本体があり、`.probe` の引数型・結果型・呼出し ID、網羅性の検査対象型および脱糖後の専用 `externalCall` を確認した。

| コマンド（`D` は深い試験の出力先、`T` は一時ディレクトリ） | 結果 |
|---|---|
| `python3 -B evidence/interval-check.py <固定試験の区間出力先>` | 終了0。 `inputs=18 checkerSucceeded=17 excludedDefinitions=19 externalType=0`。 |
| `coverageProgramDiff D/deep-coverage.json D/deep-builtins.json T/coverage.json` | 終了0。 `inputs=1 matches=1 bindings=0 matched=1 mismatched=0 outOfScope=0 fuelExhausted=0`。 |
| `desugarDiff D/deep-corpus.json D/deep-builtins.json D/deep-stdlib.json T/desugar.json` | 終了0。golden のプログラム1件、関数3件が一致し、対象外0、不一致0。 |
| `intervalDiff analyze <区間出力先>/interval-manifest-corpus.json T/reader.json` | 固定18入力と深い1入力の束の両方で終了2。 `unsupported Surface version; regenerate with the current exchange version`。比較の成功件数には含めない。 |

固定試験の大きな出力は次の大きさとハッシュで識別する。

| 出力 | バイト数 | SHA-256 |
|---|---:|---|
| `interval-summary.json` | 38,628 | `7ee477258d2c7cf0fd5ae636e593d622d585313ecba7c497cc86acd89a13eec0` |
| `interval-material.json` | 2,401,285 | `95d9967a5ff19bf1190c68f1773eef257ccdf090b42516b59f6c9ee9a2070d26` |
| `interval-observations.json` | 3,827,260 | `95416e1a10eddde3693c659592a281ffb78be0cbeaaa11e8cdd056c3a1f77a96` |
| `interval-manifest-corpus.json` | 2,439,539 | `b1388f7a5e6dfd11dc84c7edcc2fa6686e1f8cd04bd8abfbd6560bf9d16f9161` |

### L.05 の準備で拒否した17件

L.05 の `ExternalEntryCheck` と同じ `input pureHeader 1`、`rows`、`nestedUses` を使い、変更前の材料を固定した。下の再現手順では17件すべてを `CheckInput.prepare` に渡し、拒否理由の完全一致を確認した。旧材料の builtins を最初に table 10 の外枠だけで包んだ試行は、実読者が `missing exchange field: primitives` で拒否した。この試行は17件の判定に使っていない。[元入力の生成と確認](evidence/l05-prepare.lean.inc) [元入力と共通表のハッシュ](evidence/l05-inputs.sha256.json)

Rust 側では `Map[Integer, List[Box[Box[AliasA]]]]` を引数、同じ `Handle` の別名 `AliasB` を使う型を結果とし、WIT の引数に `borrow`、結果に `own` を持つ対照を使った。基準の宣言と、結果の名目型を同一 WIT 資源の別宣言へ署名全体で差し替えた対照はともに終了0だった。下表は各行を独立に `benitoite check --diagnostics=json` へ渡した結果である。[ソース](evidence/l05.bnt) [WAT](evidence/l05.wat) [Rust の対照と固定期待](evidence/l05-rust.py)

| 入力 | Lean の準備の拒否理由 | Rust の対応入力と結果 |
|---|---|---|
| `different-use-id` | `external resource uses mismatch` | `uses[].typeId` は署名と WIT から生成する欄で、署名を固定したまま別 ID を指定するソースはない。元の妥当な宣言は終了0。 |
| `borrowed-result` | `external resource uses mismatch` | WAT の結果を `borrow` にすると終了2、`E1004` 3件。いずれも結果に borrow が含まれるという理由で、コンポーネントの検証で拒否する。 |
| `owned-argument` | `external resource uses mismatch` | WAT の引数を `own` にすると終了2、`E1008`。必要な `borrow` と実際の `own<cell>` を示す。 |
| `truncated-path` | `external resource uses mismatch` | 二重の `Box.Full` の経路を1段だけ欠く使用行はソースから指定できない。元の妥当な宣言は終了0。 |
| `missing-use` | `external resource uses mismatch` | 型を固定したまま結果の使用行を消すソースはない。元の妥当な宣言は終了0。 |
| `surplus-use` | `external resource uses mismatch` | スカラー署名に余分な資源使用行を添えるソースはない。元入力と同じスカラー署名の `uses State` は終了2、`E0812`。 |
| `duplicate-use` | `duplicate external resource use` | 同じ位置・経路の使用行を繰り返すソースはない。元の妥当な宣言は終了0。 |
| `unknown-type` | `unknown external type ID: 99` | 数値鍵は交換で生成される。対応する未知名 `Missing` は終了2、`E0301`。 |
| `different-component` | `external type belongs to a different component: 2` | 結果だけ `y.wasm` の型へ変えると終了2、`E1009`。`x.wasm` と `y.wasm` の両方を理由に示す。 |
| `type-arguments` | `external type argument count mismatch: 0` | 結果を `Handle[Integer]` にすると終了2、`E0410`。期待0個、実際1個。 |
| `type-arity` | `nonzero external type arity: 3` | `type Handle[T]` は終了2、`E0811`。外部型宣言は型パラメータを持てない。 |
| `duplicate-type` | `duplicate external declaration ID` | ソースから ID の衝突は指定できない。同じ名前の外部型を重ねた対照は終了2、`E0305`。 |
| `duplicate-function` | `duplicate external declaration ID` | ソースから ID の衝突は指定できない。同じ名前の外部関数を重ねた対照は終了2、`E0306`。 |
| `missing-state` | `external signature effect mismatch` | `transfer` の `uses State` を外すと終了2、`E0816`。 |
| `extra-effect` | `external signature effect mismatch` | `transfer` に `Console.Write` を足すと終了2、`E0812`。 |
| `pure-state` | `external signature effect mismatch` | `scalar` に `uses State` を付けると終了2、`E0812`。 |
| `path-bases` | `unsupported external ABI type` | 結果を `Box[Scope.PathBases]` とすると終了2、`E1010`。拒否対象の型は `Scope.PathBases`。 |

#### 元入力と Rust の対照の再現

`E` は本記録と同じディレクトリの `evidence`、`T` は空の一時ディレクトリ、`B` は指定の Cargo ビルド先とする。下記は `<repo>` で実行する。追加の Lean コードは一時ファイルに置く。

```sh
python3 -B - "$E" "$T" <<'PY'
from pathlib import Path
import sys
e, t = map(Path, sys.argv[1:])
source = Path("formal/Benitoite/Exchange/FormatExamples.lean").read_text()
anchor = "end ExternalEntryCheck"
assert source.count(anchor) == 1
main = """
def main (args : List String) : IO Unit := do
  let [dir] := args | throw (IO.userError "expected output directory")
  Benitoite.Exchange.FormatExamples.ExternalEntryCheck.replayMain dir
"""
(t / "L05.lean").write_text(
    source.replace(anchor, (e / "l05-prepare.lean.inc").read_text() + "\n" + anchor) + main
)
PY
(cd formal && LEAN_PATH="$PWD/.lake/build/lib/lean" lean -M 12288 --run "$T/L05.lean" "$T/l05")
rustc --edition 2024 -L "dependency=$B/debug/deps" --extern "wat=$WAT_RLIB" \
  "$E/wat-pack.rs" -o "$T/wat-pack"
python3 -B "$E/l05-rust.py" "$T" "$B/debug/benitoite"
```

`WAT_RLIB` は既定構成でビルドした `$B/debug/deps/libwat-*.rlib` のパスである。Rust の対照は固定の診断コード・終了値と突き合わせ、`nested` と `same-resource-header` を加えた19行を出した。

### 外部型の展開上限

深さは根を含め100と101とした。節点数は整数の葉を1、10欄のレコード4段を11・111・1,111・11,111と数え、最上位の9欄で100,000とした。対照には最上位の整数欄を一つ足した。四組のソース・WAT・交換の三文書は `PYTHONPATH=formal/tests python3 -B "$E/boundaries.py" "$T/boundaries"` で生成する。WAT は上記の `wat-pack` で Wasm に変換し、各組で `benitoite check --diagnostics=json main.bnt` と `surfaceCheck corpus.json builtins.json stdlib.json certificate-scan <組の名前> report.json` を実行した。[独立の入力生成](evidence/boundaries.py)

| 組 | Rust | Lean |
|---|---|---|
| `depth-100` | 終了0、診断0。 | 終了0、`result.ok=true`。 |
| `depth-101` | 終了2、`E1010`。注記に深さ100と展開節点の上限。 | 終了2、`external type expansion depth exceeded`。 |
| `nodes-100000` | 終了0、診断0。 | 終了0、`result.ok=true`。 |
| `nodes-100001` | 終了2、`E1010`。注記に型ごと100,000と検査全体1,000,000。 | 終了2、`external type expansion node limit exceeded`。 |

最初の100,000節点の WAT は最上位型と関数の輸出名が衝突していた。型の輸出名を `boundary-type` に区別し、四組を再生成して実行した。比較したソース表現と交換の範囲で、Rust が受理し Lean が判定で拒否した P1 候補は0である。

### 篩付き外部呼出し

深いソースの `proof` は `0 < v` の引数を `0 <= v` を要求する外部関数 `scalar` に渡す。実照会の鍵 `([0,1,1,0,0,1], 0)` はこの引数に対応する。同じ corpus・builtins・stdlib に対して以下を順に実行した。

| コマンド | 結果 |
|---|---|
| `surfaceCheck D/deep-corpus.json D/deep-builtins.json D/deep-stdlib.json golden external-deep T/initial.json --write-queries T/queries --proof-multiplier 10 --proof-steps 100000` | 終了0、`stage=collected`、`result.ok=false`。照会6件。 |
| `cargo run -p benitoite --features formal-exchange --example answer_proof_queries -- D/deep-corpus.json D/deep-builtins.json D/deep-stdlib.json T/queries/queries.json T/responses.json` | 終了0、照会6件すべて `proved`、操作数は各1,050。 |
| `surfaceCheck D/deep-corpus.json D/deep-builtins.json D/deep-stdlib.json golden external-deep T/recheck.json --read-answers T/answer-index.json --write-queries T/next --write-certificates T/certificates --proof-multiplier 10 --proof-steps 100000` | 終了0、`stage=rechecked`、`round=1`、`result.ok=true`。`used` 1、`unused` 5、内部の観測6、拒否0。 |

索引は C2・C3 の実バイトの SHA-256 と大きさを入れ、応答の `basis`、`round`、`queriesSha256` を C2 と照合して作った。C2 は4,681バイト、`e1e825424da48a62861793bb1ef5b4a0806f53ea1a2bc86dd07c8a27641e1824`。C3 は289,621バイト、`efb14b570210b13d4074782cccc0fa8f711ca3e0850d3d26fdde3e7101fed074`。三つの入力は後の統合試験で再生成したものともバイト単位で一致した。[索引の再現](../r50.09/results.md#実行の再現)

### test-audit の作成時の関門

| 試験・対照 | 観察する契約 | 捕まえる退行 | 既存試験で届かない理由 | 本番の差し込み口 |
|---|---|---|---|---|
| `export_interval_manifest` と出力の照合 | 型検査済みの定義、別本体、型付き区間材料を元の名前で照合する。 | 外部型を含む本文を除外する。理由の表示だけ消して材料を出さない。 | 基準の固定試験は外部理由を期待していた。基準の出力で外部理由12件と材料の欠落を再現した。 | 既存の書き出しと独立の観測を読む。 |
| `exports_deep_external_paths`、置換と証明書の対照 | 具体化した4段の経路の名目 ID・借用・所有、各書き出し、篩付き呼出しが実入口で結び付く。 | record の欄の経路や ID を落とす。同じ WIT 資源の別の名目型を受け入れる。証明書を使う引数検査を飛ばす。 | R50.10 は単段の Option と外部型の ID を確かめている。区間・型付き網羅性の出力や同じ呼出しを証明書と再検査する経路を通らない。 | なし。通常のチェックと交換、および実読者を使う。 |
| L.05 の再検査、上限4組 | 外部表固有の異常、同じ宣言に対応する Rust の診断、深さと節点数の各境界を観察する。 | 名目 ID・位置・モードの照合の欠落、上限の過不足、片側のみにある早い拒否を捕まえる。 | L.05 の Lean の元の負例には Rust の対応と境界内外の対がない。 | なし。既存の準備と CLI に固定入力を渡す。 |

### 再開後の Rust 検査

各 Cargo コマンドは初回の記録と同じ環境指定で実行した。共有ビルド先の開始時点の空きは78 GiB。最初の局所テストのコンパイルは1分07秒だった。

| コマンド | 終了と出力 |
|---|---|
| `cargo test -p benitoite --test desugar_export export_interval_manifest -- --exact --nocapture` | 終了0、`1 passed; 0 failed`。外部理由0の最初の確認。 |
| `cargo test -p benitoite --test desugar_export exports_deep_external_paths -- --exact --nocapture` | 終了0、`1 passed; 0 failed`。最終の対照も下記の全ターゲット検査で成功。 |
| `cargo test -p benitoite --no-fail-fast --test desugar_export --test coverage_export --test declarations --test verify` | 初回は終了101、130.64秒。`coverage_export` は3成功・1 ignored、`declarations` は37成功・1 ignored、`verify` は3成功。`external_cannot_return_path_bases_or_path_in` は成功。`desugar_export` の失敗1件は次の行で再検査した。 |
| `cargo test -p benitoite --test desugar_export` | 再検査は終了0、`86 passed; 0 failed; 2 ignored`。 `exports_deep_external_paths` と `export_interval_manifest` はともに成功。 |
| `cargo test -p benitoite --lib` | 終了101、155.49秒。 `2132 passed; 6 failed; 34 ignored; 0 measured; 0 filtered out`。失敗6件は sandbox の既知の失敗。 |
| `cargo test -p benitoite --lib exchange_tests` | 終了0、`13 passed; 0 failed; 1 ignored; 2158 filtered out`。 |
| `cargo build -p benitoite --all-targets` | 終了0、24.16秒。 `Finished … target(s) in 24.06s`。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0、35.36秒。 `Finished … target(s) in 35.25s`。 |
| `cargo fmt --all -- --check` | 終了0、3.98秒。出力なし。 |
| `scripts/check.sh --level work --base 73fd45f4145d83a6cecfde582cae3c93e02d439c --test desugar_export --test coverage_export --test declarations --test verify --dry-run` | 終了0。整形、既定構成の Clippy、lib 全件、指定の統合4ターゲット、ソース規約、Skill 生成、仕様の対応件数を選んだ。work の実行は取りまとめに引き渡す。 |

初回の統合検査では固定18入力の型付き材料を試験内の `serde_json::from_slice` で一括復号した。乱択の2入力が復号器の再帰上限に達し、`recursion limit exceeded` となった。外部定義の材料と別本体は、全18入力を読む独立台本で照合した。Rust 側では固定入力の全除外行と元定義を要約で確認し、深い局所入力を型付き材料から読む。修正後、`desugar_export` を全件再検査した。

`runtime::io::http::tests` の六つはソケット操作が `Operation not permitted (os error 1)` で失敗した。いずれも sandbox の既知の失敗である。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

初回の記録に載せた `crates/benitoite/src` の差分抽出を再開後にも実行した。該当0行、`grep` の終了値は1。`git diff --check 73fd45f4145d83a6cecfde582cae3c93e02d439c` は終了0。Git は読み取りのみ行った。

### 再開後の申し送り

区間の書き出し・抜けの集計、外部宣言の局所対照、証明書付きの実入口の検査を終えた。区間の実読者の結果は埋込み Surface 17/18 の版差による終了2である。版を切り替えた後の照合は R50.13・R50.16b へ渡す。`wasm-regex-same` の依存関数型の除外は、依存の残りの単位へ渡す。

| 残る手順 | 検査・受け入れ | 見込み |
|---|---|---|
| R50.13・R50.16b | 版をそろえ、固定入力の型付き材料を区間の実読者で照合する。本単位での照合は版の拒否まで確認した。 | 不明 |
| 取りまとめ | 作業末の work、sandbox 外の HTTP 試験、全比較、群 C の独立レビューと処置の確認。いずれも本単位では未実施。 | 不明 |

## 作業末の work（取りまとめ）

基準は `73fd45f4145d83a6cecfde582cae3c93e02d439c`。手元の sandbox の外で実行した（lib の HTTP の試験を含めるため）。先に同じ指定の `--dry-run` で選択を確かめた。ディスクの空きのため `CARGO_INCREMENTAL=0` を付けた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 73fd45f4145d83a6cecfde582cae3c93e02d439c --test desugar_export --test coverage_export --test declarations --test verify` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally |
| 終了状態と時間 | 終了 0、外側の時間 270 秒、`selected checks passed` |
| lib | `2138 passed; 0 failed; 34 ignored` |
| 統合試験 | 4 ターゲットで `3 passed; 1 ignored`、`37 passed; 1 ignored`、`86 passed; 2 ignored`、`3 passed`（失敗 0） |
| 記録 | 生のログ 212,664 バイト、SHA-256 `5caf58afc2b25304db89ab2b5401613ef24a45712a6041ff93f3e04258ec129f` |

区間の実読者での照合は、埋込みの表層の版 17/18 の差による既知の失敗（R50.13・R50.16b へ）であり、成功に数えていない。独立のレビューは群 C のレビューで行う。
