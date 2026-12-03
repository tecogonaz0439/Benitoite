# R50.08b の結果

基準 B_WORK は `a27de5f409d0a76632e322ee1d2bbf5a4f420711`、作業ブランチは `m014/r50.08b` である。[C19](../signatures.md#c19-効果の所属範囲と差し引き)、[R30.05b](../../r30/r30.05b/results.md)、[L.04a](../r50-l.04a/results.md)、[L.06 の再設計](../r50-l.06/redesign.md) に従った。

## 変更ファイル

| ファイル | 変更 |
|---|---|
| [builtins.rs](../../../../../crates/benitoite/tests/desugar_export/builtins.rs) | 効果の操作と発行を型検査済みの標準宣言から宣言順に書く。入力側に登録された組込みの宣言を標準と照合する。PathBases 発行は操作とは別の `kind=pathBases` の署名にする |
| [exchange.rs](../../../../../crates/benitoite/tests/desugar_export/exchange.rs) | 利用者の効果・操作の宣言範囲と `CoreProgram.issuer_effects` を書く。効果・操作の在庫を照合する。PathBases の直接適用は、引数が空であることを照合してから `issuePathBases` に写す |
| [named.rs](../../../../../crates/benitoite/tests/desugar_export/named.rs) | `export_effect_issuers_and_range` に Rust の実入口を通る固定対照と交換の採取を加えた |
| [scope_tables.rs](../../../../../crates/benitoite/tests/desugar_export/scope_tables.rs) | 全操作の既存の集合照合に、未読込の発行 1 件とその所属・実行区分の照合を加えた |
| 本記録 | 両側の判定、採取値、全件表の接続までの申し送りを記録した |

## C19 の差し引きと範囲

C14 の必須キー 6 件は下表の `input` と、共通の `group=effects, kind=program, name=null` である。Rust はソースから型検査し、正例 5 件の全プログラムを `ir::check::check_program` でも検査した。Lean は L.04a の独立入力を現行の `surfaceCheck` で検査した。2 つの入力束を `group,input`、表層の本体位置、効果の宣言で照合した。発行の有無と差し引きの値は、各段の結果から取得し、R30 の規則から定めた期待と比べた。

| `input` | Rust 型検査・IR | Lean の独立対照 |
|---|---|---|
| `environment-complete` | 受理。発行あり。4 節でも両段で残る。発行の呼出しは核で `issuePathBases` | 終了 0、`leanIssuesSelected=true, leanHandled=false` |
| `environment-unused-issuer` | 受理。発行の呼出しなし。4 節でも両段で残る | 終了 0、`leanIssuesSelected=true, leanHandled=false` |
| `ordinary-complete` | 受理。発行なし。2 節で両段とも差し引く | 終了 0、`leanIssuesSelected=false, leanHandled=true` |
| `ordinary-partial` | 受理。発行なし。1 節で両段とも残る | 終了 0、`leanIssuesSelected=false, leanHandled=false` |
| `ranged-valid` | 受理。効果 `Source`・操作 `fetch` の宣言範囲は Top。操作の `header.rangeParams=["path"]`、`Scope.PathIn[R]` の添字は `rvar 0`。呼出しは `/data/**` を実引数として保持 | 終了 0、`result.ok=true`。原子に `File.Write["/data/**"]` がある |
| `ranged-rejected` | `E0519`、`reason: notCovered`。要求上限は `File.Write["/other/**"]`、実引数による上限は `File.Write["/data/**"]` | 宣言の要求上限を同様に変更した独立対照は終了 1、位置 `[0,0,1]`、`type or certificate check failed`。L.04a の操作の具体化を誤らせる既存対照も終了 1、位置 `[0,0,1,0]`、`call signature is invalid` |

観測行はいずれも表層の `[0,0,1,0]` に 1 行である。Rust の定義名と効果は Environment 2 件が `probe (fn:43)` と `IO.Process.Environment`、普通の効果 2 件が `probe (fn:46)` と `effect:43`。Lean の独立対照の定義名は `probe (fn:0)` で、普通の効果は `Ordinary` を宣言の鍵に使う。Rust の `effect:43` は `Ordinary` の唯一の宣言行に結び、宣言の操作 2 件と観測位置を照合した。

`File.writeTextIn` の署名は `rkinds=["path"]` と `IO.File.Write[rvar 0]` を保持する。組込みの `IO.File.Write` の宣言範囲は Top である。Rust の `effect Source["/data/**"]` は `E0201`、操作に `uses Source["/data/**"]` を付けた入力は `E0510` で拒否された。Lean では `ranged-valid` の宣言範囲を片方だけ非 Top にした 2 件を別に試した。効果は `surfaceCheck: user effect range must be Top: Source`、操作は `surfaceCheck: user operation range must be Top: fetch` で、両方とも形成の終了 2 であった。

## 所属の全数

`seen` と型検査の操作束縛の集合は一致した。発行の束縛は操作集合と互いに素で、発行のある宣言を順に写した結果は `CoreProgram.issuer_effects` と一致した。標準の組込み効果の操作 66 件と発行 1 件は、それぞれ一つの所属で書き出した。Environment の操作は宣言順に `Process.arguments`、`Process.scriptDirectory`、`Process.environmentVariable`、`Process.workingDirectory`。発行は `Benitoite.IO.Process.pathBases` である。Process 未読込の入力の `issuerEffects=[]` と、同じ入力に添える全件標準表の発行 1 件を確かめた。

| 入力 | 型検査の効果の総数と内訳 | `seen` |
|---|---|---:|
| 標準全件 | 14 = 利用者 0 + ソース宣言の組込み 13 + 専用 Fail 1 | 67 = 組込み 66 + `Failure.raise` 1 |
| Environment 2 件 | 各 8 = 利用者 0 + 組込み 8 + Fail 0 | 各 26 |
| 普通の効果 2 件 | 各 9 = `Ordinary` 1 + 組込み 8 + Fail 0 | 各 28 |
| `ranged-valid` | 11 = `Source` 1 + 組込み 10 + Fail 0 | 56 |
| Process 未読込 | 5 = 利用者 0 + 組込み 5 + Fail 0 | 18 |

旧 `named_operation_tables` の `filter_map` が標準全件から出さなかったソース宣言は、組込み 13 件と専用の `Failure.Fail` 1 件であった。組込みの名前は `Assert.Check`、`Log.Log`、`IO.Clock.Time`、`IO.Console.Write`、`IO.Console.Read`、`IO.File.Read`、`IO.File.Write`、`IO.Process.Environment`、`Process.Exit`、`IO.Process.Run`、`IO.Random.Generate`、`Network.Http.Listen`、`Network.Http.Connect` である。標準表にはこれら 13 件とソース宣言のない `State` 1 件を置いた。旧 `named_builtin_tables` の `filter_map` が除いた `IO.All` 1 件は別名在庫に数えた。標準の合計は効果 15 件（組込み 14、専用 Fail 1）と別名 1 件で、未配属は 0 件である。

## 実行と再現

Rust のコマンドは `CARGO_NET_OFFLINE=true` で実行した。新規対照は `cargo test -p benitoite --test desugar_export export_effect_issuers_and_range -- --nocapture` で再現する。改造前の効果表では `issuerEffects` の照合が `left: Null, right: ["IO.Process.Environment"]` で失敗した。改造後は `1 passed; 0 failed; 0 ignored; 79 filtered out` で、次の行を出力した。

```text
without Process import: Rust issuerEffects=[], standard issuer=Benitoite.IO.Process.pathBases
source declaration guards: effect E0201, operation E0510
ranged-rejected: Rust diagnostic E0519
```

Lean は `formal/` で `lake build surfaceCheck` （`Build completed successfully (2112 jobs).`）、`lake build +Benitoite.Release.Refinement.Surface.CheckOperationRangeExamples` （`Build completed successfully (1020 jobs).`）を実行した。[L.04a の局所入力の作り方](../r50-l.04a/results.md#検査の実行) と同じく、`FormatExamples.lean` の一時コピーから `lake env lean -M 12288 --run "$FIXTURE_WRITER" "$EFFECTS_OUT"` で 3 文書を生成した。各行は次のコマンドで検査した。

```sh
.lake/build/bin/surfaceCheck "$EFFECTS_OUT/corpus.json" "$EFFECTS_OUT/builtins.json" \
  "$EFFECTS_OUT/stdlib.json" effects "$EFFECTS_INPUT" "$EFFECTS_OUT/report.json"
```

`ranged-rejected` の要求上限を誤らせる独立対照は、Lean の `ranged-valid` を同名の負例として複写し、表層と核の `header.eff` の `File.Write` の添字だけを `{"fixed":{"path":{"tree":["other"]}}}` に変えた。宣言範囲の形成の負例は、`ranged-valid` の `effects[0].declaredRange` または `ops[0].declaredRange` だけを `{"fixed":{"path":{"tree":["data"]}}}` に変えた。終了 1 の負例 2 種では `result.ok=false` と上表の位置・理由を照合した。組込み表の `File.Write` の宣言範囲だけを同じ非 Top に変えた負例も終了 2 であり、`builtin signature effect range mismatch: File.writeTextIn` と表示した。

Rust の採取結果は試験の `effect exchange` 行が示す `<repo>/target/effect-issuers-and-range/` の配下で再生成できる。

| 採取物 | バイト数 | SHA-256 |
|---|---:|---|
| `effects-corpus.json` | 134575 | `5fc7dba924870bc79438a6ff84f35837ff661afec77f6e067f53ed58f2622db4` |
| `effects-builtins.json` | 470413 | `27d3707a9561bec22e4cdc1c176d0e535f4d35947423d26775b5942a614b3e70` |
| `effects-stdlib.json` | 11721 | `1c99b4033d2a8023f8f10d3fe7aad7fdc6e14da4c6c5e4731501b44bd8ccb658` |

## Rust の局所検査

| コマンド | 終了・出力 |
|---|---|
| `cargo test -p benitoite --test desugar_export export_effect_issuers_and_range -- --nocapture` | 0。 `1 passed; 0 failed; 0 ignored; 79 filtered out` |
| `cargo test -p benitoite --lib issuer_keeps_label_even_without_path_bases_call` | 0。 `1 passed; 0 failed; 0 ignored; 2163 filtered out` |
| `cargo test -p benitoite --lib environment_handler_keeps_issuer_effect` | 0。 `1 passed; 0 failed; 0 ignored; 2163 filtered out` |
| `cargo test -p benitoite --lib exchange_tests` | 0。 `9 passed; 0 failed; 0 ignored; 2155 filtered out` |
| `cargo test -p benitoite --no-fail-fast --test desugar_export --test declarations --test scope_annotations --test scoped_calls` | 101。 `desugar_export` は 73 成功・6 失敗・1 ignored。 `export_effect_issuers_and_range` と `exports_all_unused_operations_from_complete_stdlib` は成功。 `declarations` は 36 成功・1 ignored、`scope_annotations` は 20 成功、`scoped_calls` は 69 成功 |
| `cargo build -p benitoite --all-targets` | 0。 `Finished dev profile [unoptimized + debuginfo]` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。 `Finished dev profile [unoptimized + debuginfo]` |
| `cargo fmt --all -- --check` | 0。出力なし |
| `cargo test -p benitoite --lib` | 101。 `2125 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out` |
| `git diff --check` | 0。出力なし |

初回の Clippy は新規対照の列挙型のワイルドカードパターンを拒否した。パターンを修正し、既存の全操作対照に発行も含める変更を加えた後、統合試験・ビルド・Clippy・整形検査を再実行した。lib の検査に共有される `exchange.rs` と `builtins.rs` の内容は、lib 全件の実行時点から同じである。

`desugar_export` の 6 件は、効果表と既存の全操作対照を基準のソースに戻し、追加試験を外して `cargo test -p benitoite --test desugar_export -- --skip export_effect_issuers_and_range` で再現した。終了 101、`72 passed; 6 failed; 1 ignored; 1 filtered out` であった。6 件とも `named_builtin_tables` の `unregistered primitive references` で停止した。精密な整数比較の prim 名を既存の組込み登録から引けないことが原因である。この 6 件の処置は、標準プリミティブの正規鍵と署名の接続を扱う取りまとめへ渡す。

| 試験 | 未登録の名前 |
|---|---|
| `export_accepts_generated_guard_local_handler` | `%Integer.greater.refined` |
| `export_accepts_generated_placeholder_escapes` | `%Integer.greater.refined` |
| `export_corpus_sample_with_refined_stdlib` | `%Integer.greater.refined`、`%Integer.greaterOrEqual.refined` |
| `export_interval_manifest` | `%Integer.greater.refined` |
| `export_refined_comparisons_match_lean_json` | `%Integer.lessOrEqual.refined` |
| `export_refined_positions_are_covered` | `%Integer.lessOrEqual.refined` |

lib の 6 件は sandbox の既知の失敗である。いずれも `runtime::io::http::tests` で `PermissionDenied`（`Operation not permitted`）を報告した。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

指定の検査を実行した。該当行は 0 件で、`grep` は終了 1 であった。

```sh
git diff a27de5f409d0a76632e322ee1d2bbf5a4f420711 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## 作成時の関門

| 問い | 答え |
|---|---|
| どの契約を守るか | Rust の宣言・型検査・IR の発行と差し引きの結果を、C19 の効果名、宣言範囲、節の位置に対応させる。全操作の既存の集合照合に、発行を操作から区別して加える |
| どの退行を捕まえるか | 発行の欠落・操作への混入、全節の Environment を差し引く判定、通常の効果の欠けた節でも差し引く判定、範囲引数や具体化の Top への置換、範囲の上限を誤った入力の受理で失敗する |
| なぜ既存の試験だけでは足りないか | R30 の試験は型検査と IR それぞれの判定を守る。L.04a の試験は独立の交換入力から Lean の判定を検査する。どちらも型検査済みソースを使う Rust の書き出しで、宣言・発行・差し引き・具体化が一緒に出ることを検査しない |
| 本番専用でない差し込み口を要するか | 要しない。通常の型検査・脱糖・IR 検査と既存の試験専用の書き出しを使った。処理系の `src/` に変更はない |

## 申し送り

Rust の採取物は現行の局所読者が読む corpus 18・table 9 の包みで書いた。Rust の採取物をそのまま `surfaceCheck` に渡すと、入力文書と組込み表の読取後、標準宣言の旧形に対し `Benitoite.Exchange.CheckInput.TrustedImpl.bodyKeys: Benitoite.Exchange.CheckInput.ImplBodyKeys.implementation: String expected` で終了 2 となった。定義本体に標準の関数・実装参照がないことを確かめた一時対照でも、組込みの全件表に対し `builtin range admission disagrees with the standard table: Console.write` で終了 2 となった。これらの終了は上表の型検査の負例に数えなかった。Rust の書き出しを Lean で受理・拒否まで結ぶ同一入力の比較は、L.06h/m と R50.08c の corpus 19・table 10 の接続後に実行する。F-CONN に渡す 6 件と観測欄は上表のとおりである。

| 残りの作業 | 担当と検査 | 計画の見込み |
|---|---|---|
| 標準表の読者との接続 | R50.08c。L.06h/m の後、Rust の採取入力で発行・差し引き・範囲を照合する | 80–130 分 |
| work と群の受け入れ | 取りまとめ。統合テストと lib 全件を含む work、群 C の接続と独立レビュー | 不明 |
| F-CONN の入力登録と全比較 | R50.17 以降と取りまとめ。C14 の 6 件の計画、終了・理由・観測の照合 | 不明 |

`scripts/check.sh --level work`、sandbox の外の試験、別機の実行、全比較は未実施である。
