# R50 の束と実入口の取り込み結果

`m014/r50-merge-try` の `8e879e30f` と `m014/r50-l.06an` の `b17605652` を取り込む途中の作業木を対象とした。束の実現と旧核の署名の取り扱いは R50-L.06g2・L.06ak、全件表と応答契約は R50-L.06an の記録に従った。[R50-L.06g2](../r50-l.06g2/results.md)・[R50-L.06ak](../r50-l.06ak/results.md)・[R50-L.06an](../r50-l.06an/results.md)

作業木の 12 ファイルの衝突を解消した。既定ビルドと実入口の三定理を確認し、束 1〜8 の内訳は実現 550・受理 528・証明書待ち 22 であった。Git のインデックスは取り込み途中である。

## 衝突した 12 ファイル

表の Lean ファイルは `formal/Benitoite/` 以下にある。

| ファイル | 解き方と理由 |
|---|---|
| `docs/design/07-quality/07-04-formal-semantics.md` | 正規名の準備に全件表と名前の対応を記し、辞書付きの名前の値化、依存列の有効範囲、corpus 19 の `ret`、脱糖で選ぶラムダの形を残した。全件表で署名を引いた後にも依存列の検査が必要である。 |
| `Exchange/CheckInput.lean` | `canonicalSource` で入力の写しと標準実装の閉包を作り、`withStandardCatalog` で検査器の全件表を作る。旧核の関数署名は引き続き入力別の交換表で形成して照合する。`canonicalStandardFunctions` の原子の一覧を実入口と同じ全件表から形成する。両方の `Map.replaceValues` の核の鍵を含む全域の一致を検査する。 |
| `Release/Refinement/RangeStandardIORows.lean` | 範囲閉性が対象とする出典は合成表の 459 行である。旧模型の二操作を合成表から外す決定と、二つの純粋な登録を含める決定を反映した。 |
| `Release/Refinement/RangeStandardPureRows.lean` | `frontArgs` の閉性から二つの前方取得名の δ の閉性を得る。`p460` の出典 `namedFrontBuiltins` には同じ閉性を移し、`p461` は既存のコレクションの応答の閉性を使う。対象を 459 行とした。 |
| `Release/Refinement/StandardModelCoreRows.lean` | 純粋行 445（`List.getFront` と `Map.replaceValues` を含む）、IO 8、参照・明示遅延 5、発行 1 とした。旧模型の `print` と `exit` は IO の 8 行に含まれない。 |
| `Release/Refinement/StandardModelIORows.lean` | `PureRow.namedFront` は `p460` の出典が返す応答を `front_response_at` で型付ける。束側の `PureRow.frontSource` にも同じ証明を使う。これにより内部名とソースの登録名の契約を共有できる。 |
| `Release/Refinement/StandardModelPrimitiveLookup.lean` | 二重に取り込まれた `lookup_p460` を一つにし、`lookup_p461` とその場合分けを残した。両名の検索結果を対応する行に固定する。 |
| `Release/Refinement/StandardModelScoped.lean` | `p460` と `p461` の署名を含む 459 行の形成を証明する。旧二操作の分岐は、合成表から二行を外したことに合わせて除いた。 |
| `Release/Refinement/StandardModelSignatures.lean` | 署名木と行の定義から旧二操作を外し、`p460` と `p461` の名前、署名、出典を置いた。`p460` の出典は取得名専用の `namedFrontBuiltins`、`p461` の出典は内部名と応答を共有する `source1` である。 |
| `Release/Refinement/StandardSafeAccess.lean` | `front_response_at` で任意の同じ署名の型付き呼出しを取得の実装に接続し、`front_response_of` では `frontDelta_names` で応答を各登録名に移す。応答の存在、型付け、適格性、終了応答の不在を一つの証明で得る。 |
| `Release/Refinement/Surface/PredicateSimulationListArguments.lean` | `safe_front_response` で同じ署名の型付き引数について内部名での応答の対応と名前の不在を示し、`safe_front_response_of` で二つの登録名に移す。前方取得の応答の証明を共有する。 |
| `Release/Refinement/Surface/PredicateStandardSupport.lean` | `p460` は `support_p460`、`p461` は `support_p461` に接続した。前方取得と Map の値の置換は、それぞれ内部名と同じ署名の支持を持つ。 |

## 衝突の印がない箇所の修正

- `Surface/PredicateSimulationFixedProviders.lean` では、二重になった `p460` の場合分けを統合した。`p377` と `p460` の選ぶ出典は、その行の名前で同じ取得を行うため、`safe_front_response` を共用する。`p461` には Map の応答の対応と名前の不在を与える。
- `SurfaceStandardSupport.lean` では、`p460` に二重に用意された署名の支持を `group8` の証明に統合し、`p461` の支持を残した。
- `Exchange/CanonicalNames.lean` は `Regex.Pattern` と `Regex.Match` を不透明型の名前の対応に加えた。採取した `21:[]`・`22:[]` が本体に残ると、全件表の `Regex.findAt`・`Regex.spanAt` が読む型と一致しないためである。
- `crates/benitoite/tests/desugar_export/exchange.rs` は、束用に書き出す組込み表の `supplementalData` に標準 data の採取鍵と完全修飾名の 67 組を加えた。`builtins.rs` の既存の `qualified_data` をこの書き手からも呼ぶ。全件表の署名は標準名を読むため、`CanonicalNames.ofInputs` が採取鍵を同じ名前へ写してから従来の宣言照合を行う。

## 定義域の照合

版 19 のカタログの対象内 583 鍵と、精密な整数演算の内部 18 鍵を形成する。交換の `Map.replaceValues` は R50-L.06an の名前の写しで `%Map.replaceValues` になる。R50-L.06g2 が加えた `Map.replaceValues` の核の登録は、この 601 鍵に 1 鍵を加える。検査器の表の定義域は合計 602 鍵となる。照合は、カタログ由来の鍵と内部鍵、追加の核の鍵の重複拒否、および完成表の名前の一覧との集合の一致を要求する。

## 検査

Lean は `formal/` で次の包みを通して起動した。 `T` は一時ディレクトリである。既定ビルドには `lakefile.toml` の `-M 12288` が適用され、一ファイルの検査には引数で同じ値を指定した。

`L` は、`lake` を共有のロックの下で起動する包み（リポジトリの外の取りまとめの道具）である。

```sh
L() { <共有のロックの包み> "$@"; }
```

| コマンド | 結果 |
|---|---|
| `L build`（初回） | ロック取得後の実行が 20 分に達して中断した。終了 130、進捗は 2,460 / 2,721。中断までのエラーと `sorry` の警告は各 0 件。 |
| `L build`（再開） | `Build completed successfully (2721 jobs).`、`wait=0s run=691s rc=0`。エラーと `sorry` の警告は各 0 件。 |
| `L build`（正規表現の型名を修正した最終版） | `Build completed successfully (2721 jobs).`、`wait=0s run=170s rc=0`。エラーと `sorry` の警告は各 0 件。 |
| `L env lean -M 12288 T/Axioms.lean` | 終了 0、実行 1 秒。構成版と旧版の進行・保存・エフェクトと到達先の健全性、表層の二つの保証、篩の構成模倣の二つの系、結合の転送、実入口の三定理の計 16 件。すべての出力は `[propext, Classical.choice, Quot.sound]` であり、`sorryAx` は 0 件。 |
| `L env lean -M 12288 T/Catalog.lean` | 終了 0、実行 17 秒。`catalog coverage: (583, 583, [], [])`。実入口で 602 鍵を引いた。`File.Read` の所属列は完成表と一致し、入力の `Process.exit` の行を除くと `builtin operation membership mismatch: Process.Exit` で拒否した。二組の取得・置換の登録の応答と、旧模型にだけ残る二操作も照合した。 |
| `L env lean -M 12288 --run T/SigDiffAll.lean <3 ファイル>` | 終了 0、実行 36 秒。`rows=121 agree=121 differ=0 []`。 |
| `L env lean -M 12288 --run T/Ledger.lean <3 ファイル>` | 終了 0、実行 1 秒。`capture=552 assigned=550 duplicates=0 missing=0 outside=2 groups=84 parents=14 core=103`。 |

実入口の三定理 `checkCanonical_simulation`・`checkCanonical_complete_sound`・`checkCanonical_resource_sound` と結合の転送 `checkCanonical_linked_transfer` の言明を R50-L.06an のソースと照合し、4 件が一致した。01-12 の `text` コードブロック 26 件も取り込み開始時と一致した。

最終の既定ビルドの全出力は 390,061 バイト、SHA-256 は `d61d4b574e3e10ef377a02cdb16445817194b2d0e4ea3fcf0f8b27574134a08c` である。

## 採取資料

前回の採取資料で `RunBundle1.lean` を実行すると、辞書付きの名前の `ret` が欠けており、交換読者が `property not found: ret` を返した。取り込み開始版から現行の交換形式で再採取すると、束 1 は成功し、束 2 は `Http.json`（`fn:892`）を `[0, 30, 1] type or certificate check failed` で拒否した。本体の採取行は前回と等しいが、引数の型に残った `data:788` は、全件表の `Json.stringify` の引数の型 `Benitoite.Json.Value` と一致しない。束用の組込み表には名前の対応がなく、準備では旧形式化の短い名前で引ける data だけが標準名に写っていた。

`ProbeJson.lean` を `L env lean -M 12288 --run T/ProbeJson.lean <3 ファイル>` で実行して、この拒否を対象 1 行で再現した。Rust の採取した宣言を基に `supplementalData` を埋めた対照は、同じ実入口で `Http.json accepted` を出力した。束用の書き手を直して再採取した結果、最初の再採取からの差は組込み表の 67 対応だけとなった。定義 552 件の鍵と順序は前回と一致した。[辞書付きの名前の値化](../r50-l.06i3/results.md)

```sh
CARGO_TARGET_DIR=<共有のビルドの領域> \
CARGO_NET_OFFLINE=true CARGO_INCREMENTAL=0 \
cargo test --offline --locked -p benitoite --test desugar_export \
  exchange::export_standard_bodies -- --exact --ignored --nocapture
```

終了 0、採取の試験は 1 件成功した。関数 381（取得を含む）・組込みの宣言 349・実装 84 を出力した。下表の順に三ファイルを Lean の台本へ渡した。

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| `standard-bodies-input.json` | 1,309,569 | `f65744ccf4f5e72a3ee888fb830c5fa3e33339d38adeb71c4664b25c35f599eb` |
| `standard-bodies-builtins.json` | 138,625 | `2945d74fe435721d858ed881c383c55ee6e056436bda230720845bab62f2c35c` |
| `standard-bodies-operators.json` | 9,273 | `b43f977ba00ef607d0345ecbce05181c31376381b3fcff1232b43c48528d0918` |

## 束の検査

`RunBundle<N>.lean` の import を一つの `RunBundles.lean` にまとめ、各台本の本文を束ごとの名前空間に置いた。束番号を受け取る `main` から元の台本の `main` に三つの採取資料をそのまま渡す。取り込み後の `formal/` をローカル依存にした一時プロジェクト `T/native` で `L build runBundles` を実行した。`Build completed successfully (2327 jobs).`、終了 0、実行 2 秒であった。各束は `formal/` で `L env T/native/.lake/build/bin/runBundles <束番号> <3 ファイル>` を実行した。

| 束 | 実現 | 受理 | 証明書待ち | 閉包の本体 | 旧核の署名一致 | 実行秒数 | 終了 |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | 64 | 60 | 4 | 74 | 9 | 125 | 0 |
| 2 | 72 | 72 | 0 | 82 | 27 | 122 | 0 |
| 3 | 68 | 59 | 9 | 80 | 25 | 111 | 0 |
| 4 | 75 | 70 | 5 | 75 | 20 | 61 | 0 |
| 5 | 54 | 54 | 0 | 86 | 15 | 149 | 0 |
| 6 | 70 | 67 | 3 | 109 | 4 | 131 | 0 |
| 7 | 76 | 76 | 0 | 80 | 0 | 78 | 0 |
| 8 | 71 | 70 | 1 | 75 | 3 | 81 | 0 |
| 計 | 550 | 528 | 22 | — | 103 | — | — |

八つの台本で `agrees with the bundle file: true` と `negatives as expected: true` を得た。負例は 23 件である。実行時間を除く出力は全束で R50-L.06ak の実行記録と一致した。証明書待ち 22 行は鍵、順序、位置、理由まで一致した。束 7 は所定の証明書 2 件で 76 行を受理し、同じ閉包から証明書を外した負例を `type or certificate check failed` で拒否した。

## 作業末の検査

`CARGO_TARGET_DIR` は採取時と同じ共有領域とし、`CARGO_NET_OFFLINE=true` を指定した。`check.sh` が呼ぶ `lake` は一時ディレクトリの起動用スクリプトから上の共有ロックを通した。

```sh
scripts/check.sh --level work --base 8e879e30f --test desugar_export
scripts/check.sh --level work --base 8e879e30f \
  --only tests_related,source_rules,skill_generated,spec_tally,spec_examples,formal_build \
  --test desugar_export
```

初回は整形と既定 Clippy（lib・tests・examples）が通った。既定の lib 全件は 2,132 件成功、6 件失敗、34 件 ignored で、`check.sh` は終了 1 で停止した。失敗は HTTP の六つの試験で、ループバックのソケットを用意する際の `Operation not permitted (os error 1)` である。R50-L.06i3 と同じ六件である。[既知の六件](../r50-l.06i3/results.md#作業末の検査)

停止時点の未実行項目を二回目に指定した。採取の統合テストは 84 件成功、2 件 ignored。ソースの規約、同梱 Skill の生成、仕様対応の集計、仕様の例 7 件、Lean の既定ビルドと `sorry` の検査が通り、`selected checks passed`、終了 0 であった。`git diff HEAD --check` に空白の指摘はなかった。

HTTP の六件は、取りまとめが sandbox の外の別機で `cargo test --offline --locked -p benitoite --lib runtime::io::http::tests` を実行して確かめた。17 件成功、0 件失敗、終了 0 であった（六件を含む）。作業木の衝突の印は 0 件である。

## 計画からのずれ

- 初回は別の作業木の Lean の生成済み成果物をコピーしてから始めた。共有ロック取得前の待機時間を除いて 20 分で中断し、その実行が終わって残ったロックを解放した。再開には、この作業木で生成済みの成果物を使った。`df -h /` の空きは初回前は 51 GiB、再開前は 48 GiB であった。
- 前回の束の採取資料に必須の `ret` がなかったため、現行の書き手で再採取した。全件表を読む署名のため、採取の組込み表に標準 data の名前の対応を加えた。束の台本、証明書、期待件数は R50-L.06ak の記録と同じものを使った。
- R50-L.06an の全件表の対照を再実行した。初回は旧試料の標準表の識別子が不一致で、追加した台本にも型名の曖昧さと再帰深さの不足があった。両カタログの JSON の差が値化の `ret` に限られることを確認し、`try-exchange` の三文書の一時コピーでは `standardTable.digest` を現行カタログの SHA-256 に合わせた。試料本文、読者の識別子検査、正負例の判定は維持した。台本では型名を修飾し、表の行数を簡約するため再帰深さを 4,096 にした。
- 束 5 の初回は、`findAllFrom`・`splitFrom`・`replaceAllFrom`・`replaceFrom` の 4 行を `type or certificate check failed` で拒否した。採取行に差がないことと、採取表と全件表の不透明型の鍵の差を確認し、名前の写しを修正した。
- 台本の解釈実行で束 1 は 276 秒（前回 94 秒）を要した。全件表を形成する準備を各正負例で繰り返すため、最終検査には同じ台本をコンパイルした実行ファイルを使った。一時プロジェクトの初回のビルドでは、個別の台本のモジュールが未登録で `unknown module prefix 'RunBundle1'` となった。各台本を一つのルートにまとめてビルドし直した。
- 全件表の対照の数は、カタログと内部算術行の 601 鍵に、合成表に残る `Map.replaceValues` の核の鍵 1 件を加えた 602 とした。使用する名前の一覧と実際の署名の定義域の照合を通した。
