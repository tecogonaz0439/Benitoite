# R50-L.06g の結果

基準 B_WORK は `0895732a220e4db5aa5a0338a9cdded1fc3aa56a`、ブランチは `m014/r50-l.06g` である。

## 完了条件

| 項目 | 結果 |
|---|---|
| 旧核 130 件の鍵 | `Body.name` と `Body.key` の全 130 行を照合し、核の鍵の重複は 0 件であった。Lean の `StandardStatic.coreFunctions` と合成プログラムの lookup で 130 件すべてを確認した。121 行を Rust の実採取に対応させた。Rust の鍵は異なる行どうしの共有を除くと 103 件（関数 93 件、取得 10 件）である。残る 9 行は Lean の内部補助である。下の対応表に全件を示す |
| 署名 | `surfaceCheck` に実採取した 121 署名を 1 行ずつ渡した。基準では受理 81、署名の不一致による拒否 40 であった。変更後の受理 82、拒否 39 との差は b033 の 1 行であった。入力内の data ID は採取時のモジュールと型の名前を照合してそろえた |
| 小束の受理と所要 | Rust で採取した通常関数 `Integer64.absolute`、篩付き関数 `NonEmptyList.toList`、`Monoid[String]` と親の `Semigroup[String]` を基準と変更後の `surfaceCheck` が受理した。親辞書を 1 行除く対照は実装の検査で拒否された。 `checkCanonical` を直接呼ぶ検査でも、正例の受理と同じ位置での拒否を確認した |
| ad〜ak への割り当て | 550 行すべてを 8 枠に一度ずつ割り当てた。実装ごとの行とその全メソッドは同じ枠に置いた。親辞書は 14 位置である。対象外は `Http.serve (fn:888) → TaskGroup.open` と `Http.serveLoop (fn:889) → TaskGroup.spawn` の 2 行である |
| `NonEmptyList` の接続 | b033 は篩付き List の精密側 b105 と同じ本体を引き、採取署名 `fn:1188` を受理した。b127・b128 の旧鍵には、展開済みの List を受ける head・tail の本体を置いた。完成側の宣言列から名目型の構成子と metadata を取り除いた |

## 署名照合で拒否された行

| 系統 | 行 |
|---|---|
| 通常・精密を別に持つ List | b001、b002、b129、b130 |
| Map・Set | b008〜b015、b108〜b111 |
| Range の公開関数 | b016〜b028 |
| Range の生成取得 | b117〜b125 |
| NonEmptyList | b029（基準では b033 も拒否） |

たとえば `List.map` の Rust の結果には入力と同じ長さの篩があり、b001 の結果は篩のない `List` である。 `Map.fold` の鍵パラメータは採取値では `[true,true]`、旧核の `keyParam` は `[false,true]` である。 `NonEmptyList.fromList` の Rust の戻り値では `Result` が正規の data であり、b029 は旧核の `Benitoite.Result.Result` を参照する。照合はこれらの差を保存して拒否した。 `Map.fold` は採取値のままでは終了 2、署名の最初の型パラメータの等値制約の印だけを変えた切り分け用入力では終了 0 であった。この入力を 81 件の受理の内訳には加えていない。

## 編集の範囲の追加

| ファイル | 変更理由 |
|---|---|
| `StandardModelDeclarations.lean`、`StandardModelProgram.lean`、`StandardModelWellFormed.lean` | b033・b127・b128 の本体を篩付き List の既存定義へ接続し、型付けと整形式の証明に同じ定義を使う |
| `StandardModelGeneral.lean` | 合成側から旧名目型の構成子と metadata を除いた列で、既存の欄の支持を示す |
| `StandardOrdinaryCoreBodies.lean`、`StandardOrdinaryCoreProgram.lean`、`StandardModelCoreBodies.lean` | 合成側の証明が使う宣言の範囲を明示する。独立した旧核の証明は旧名目型の宣言を使う場合も検査する |
| `StandardSafeBodies.lean`、`StandardModelSafeBodies.lean` | 範囲検査の補助証明が使用する宣言を、合成側が供給する範囲に合わせる |
| `PublicNames.lean` | NonEmptyList の内部鍵の本体が篩付き List を扱うことをコメントに反映する |

指定内の `Exchange/CheckInput.lean` では、標準関数の本体鍵の存在を `StandardStatic.coreFunctions` で確かめる。L.06h との重なりは旧入口の `validateFunctionBindings` である。標準のデータ列は L.06f の `StandardStatic.dataRows` を使う。L.06r・s が扱う意味論と応答のファイルへの差分は 0 件である。

## 局所検査

コマンドは `<repo>` で実行した。 `T` は一時ディレクトリである。指定のロックディレクトリと包みを `R50_LOCK_DIR`・`R50_LOCKED_LAKE` で表す。既定のビルドでは `lakefile.toml` の `-M 12288` が適用される。

| コマンド | 出力 |
|---|---|
| `rustc --edition 2024 -L dependency=target/debug/deps --extern "benitoite=$R50_RLIB" "$T/BodyOwners.rs" -o "$T/owners"` と `"$T/owners" > "$T/owners.tsv"` | 終了 0。既存のテストビルドのライブラリを使用した。所有者は実際の名前解決・コア IR から取得した |
| `python3 "$T/ledger.py" "$T" "$BODIES"` | 終了 0。 `130 unique Lean keys, 121 source links, 103 distinct Rust keys, 9 Lean-internal rows` と `550 partition entries in 8 bundles, 84 implementation groups intact, 2 outside` |
| `python3 "$T/old_signature_audit.py" "$T" "$SMOKE" "$BODIES" "$DECL_B"` | 終了 0。121 件を実行し、受理 81、署名の不一致による拒否 40。外側 5.997 秒。台本の再実行は 7.936 秒で同じ件数であった。拒否は上表のとおり |
| 同じ台本を変更後の `surfaceCheck` で実行 | 終了 0。受理 82、署名の不一致による拒否 39、外側 8.611 秒。各行の終了値を基準と照合し、b033 だけが終了 2 から終了 0 に変わった |
| `/usr/bin/time -p formal/.lake/build/bin/surfaceCheck "$T/corpus-v18.json" "$T/builtins-v9.json" "$T/stdlib-v9.json" stdlib r50-l.06g "$T/baseline-surface.json"` | 終了 0。 `"definitions":2,"implementations":2`、信頼関数と信頼実装は各 0、`"result":{"ok":true}`。 `preparationNanos=8174167`、`checkNanos=[542375]`、外側 0.04 秒 |
| 同じ実行器に `corpus-v18-missing-super.json` を渡す | 終了 1。 `"path":[1,1],"reason":"implementation declaration or body is invalid"`。 `preparationNanos=8593875`、`checkNanos=[933292]`、外側 0.06 秒 |
| 上の正負例を変更後の `surfaceCheck` で実行 | 正例は終了 0、`preparationNanos=6321417`、`checkNanos=[580542]`。親辞書欠落は終了 1、同じ実装の位置と診断で拒否し、`preparationNanos=5899166`、`checkNanos=[424083]`。両方とも外側 0.04 秒で、通常関数と実装の件数は各 2、信頼欄は各 0 |
| `LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 build Benitoite.Release.Refinement.StandardOrdinaryCoreProgram` | 初回は終了 1、共有ロック待ち 910 秒、実行 171 秒。 `StandardOrdinaryCoreBodies` は通り、補助証明の構文エラーと、自由変数を含む `decide` が失敗した |
| 同じ包みの `build Benitoite.Exchange.CheckInput Benitoite.Release.Refinement.StandardModelProgram Benitoite.Release.Refinement.StandardModelWellFormed` | 終了 1、共有ロック待ち 462 秒、実行 151 秒。 `Built Benitoite.Release.Refinement.StandardOrdinaryCoreProgram (141s)`。 `StandardSafeBodies.lean:1401` の `decide` を場合分けによる証明に改めた |
| 同じ包みの既定 `build`（初回） | 終了 1、共有ロック待ち 564 秒、実行 350 秒。 `StandardModelCoreBodies` で補助証明の既定引数が先に補われたため、定義の適用時に必要な根拠を明示した |
| 同じ包みの既定 `build`（2 回目） | 終了 1、共有ロック待ち 171 秒、実行 129 秒。 `StandardModelCoreBodies`・`StandardModelSafeBodies`・`StandardModelCollectionBodies` が通った。 `StandardModelProgram.lean:62` の b033 の型付けで Lean の手数上限 200,000 に達したため、全 130 本体の定理に限って 800,000 にした |
| 同じ包みの既定 `build`（3 回目） | sandbox の既知の失敗。共有ロック待ちが 1,200 秒に達し、Lean の実行前に停止した。 `timeout after 1200s`、`elapsed=1200.005s rc=124` |
| 同じ包みの既定 `build`（4 回目） | 終了 1、共有ロック待ち 61 秒、実行 26 秒。b033 の型付けで手数上限 800,000 に達した。上限の変更を戻し、b033 と b105 の本体の等式を明示して型付けを移した |
| 同じ包みの `env lean -M 12288 "$T/MapEq.lean"` | 終了 0、共有ロック待ち 0 秒、実行 1 秒。候補の本体の等式が通った。 `'Benitoite.Release.Refinement.StandardModel.checkMap' depends on axioms: [propext]` |
| 同じ包みの `build Benitoite.Release.Refinement.StandardModelProgram` | 終了 0。 `Built Benitoite.Release.Refinement.StandardModelProgram (1.0s)`、`Build completed successfully (807 jobs).`。共有ロック待ち 0 秒、実行 2 秒 |
| 同じ包みの既定 `build`（5 回目） | 終了 1、共有ロック待ち 0 秒、実行 24 秒。 `StandardModelWellFormed.lean:269` でも b033 の簡約が手数上限に達したため、整形式の証明でも同じ本体の等式を使った |
| 同じ包みの既定 `build`（6 回目） | 終了 0。 `Build completed successfully (2588 jobs).`、`[lake-locked] wait=0s run=1004s rc=0`、外側 1,003.576 秒。 `StandardModelProgram`、`StandardModelWellFormed`、`Exchange.CheckInput` が通り、`NonEmptyListEntryExamples` の正負 12 件がすべて期待どおりであった。 `declaration uses 'sorry'` と `sorryAx` は 0 行 |
| 同じ包みの `env lean -M 12288 --run "$T/CheckG.lean" "$T"`（初回） | 終了 1、共有ロック待ち 0 秒、実行 2 秒。公開の 21 定義の公理を出力した。非公開名の数値成分を直接書いた箇所に構文エラーがあり、`mkPrivateNameCore` を使うよう直した |
| 同じ局所検査（2 回目） | sandbox の既知の失敗。共有ロック待ちが 1,200 秒に達し、Lean の実行前に停止した。 `timeout after 1200s`、`elapsed=1200.009s rc=124` |
| 同じ局所検査（3 回目） | 終了 0、`[lake-locked] wait=0s run=4s rc=0`、外側 4.392 秒。 `core keys=130 unique=130 lookups=130`、`accepted: functions=2, implementations=2, methods=2, supers=1, trusted=0, ns=156776084`。親辞書欠落は `path := [1, 1]`・`ErrorKind.rejected`。 `source NonEmptyList.map signature accepted for %NonEmptyList.map.ordinary` |
| `git diff --check` | 終了 0、出力なし |

小束の本体は L.06d の採取資料の `fn:362`・`fn:1185`・`fn:715`・`fn:716`・`impl:7443`・`impl:7452` の 6 行を使った。使用する組込みは `Integer.absolute` と `%String.add` であり、既存の同じ書き出しの登録を渡した。負例は `impl:7452` の親辞書を同じ入力から除いた。署名検査では、同じ呼出し先を同一入力内で重ねないよう 1 行ずつ照合した。各回の検査に `Integer64.absolute` 由来の 1 本体を含めた。

一時検査 `Audit.lean` の初回は `Body.all` の名前を誤って終了 1 だった。再試行は共有ロックの待ちで中断した。起動元を止めた後も包みが残り、sandbox からの停止操作は `Operation not permitted` となった。共有ロックが解放された後に部分ビルドを続けた。この一時検査は件数の根拠に含めていない。

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| L.06d の `standard-bodies.json` | 1,284,037 | `c4256be13d7b8ba918f82207cc53f64aa262fda074e76c7153abf85f44cf8e98` |
| `named-declarations-builtins.json` | 78,264 | `7e0a944e10c408de6cb01c8052a673be6c941731f04c39894d3dc06ac556efc3` |
| `owners.tsv` | 34,198 | `1b5dc746932cb8506e4d1b666f6b712046de767c7f8e54a78f9c7502840ee130` |
| `corpus-v18.json` | 8,375 | `b25fd0f56d4cf5c56b6af8e3c9cea56109d04258e367838d34ef650701fd8212` |
| `corpus-v18-missing-super.json` | 8,237 | `1f262f20ede9554c96e217a3b19bc5899fc73d14ec049df2a08425f5c87fa938` |
| 署名照合の再実行の `signatures.json` | 40,298 | `1a77124b9eab6afd4fa20d1871c6567c6b2c928d9eafa107e883e36b90098c8b` |
| 変更後の署名照合の `signatures.json` | 40,653 | `2d1051baccec02e59e90a3517f13d53cdcc0f70574f8e86d5ee07119904cab3f` |

指定の Rust 差分検査は終了 1、該当 0 行であった。

```sh
git diff 0895732a220e4db5aa5a0338a9cdded1fc3aa56a -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

最大常駐量は未取得（計画上の非採取）である。作業末の work、sandbox 外の検査、別機の実行、全比較、独立レビューは未実施である。

### A-L

公開・非公開の 23 定義・補題の `#print axioms` の出力を示す。出力中の改行を詰めた。

```text
'Benitoite.Release.Refinement.StandardOrdinaryCoreBodies.Record.Declared' does not depend on any axioms
'Benitoite.Release.Refinement.StandardOrdinaryCoreBodies.getter_typed_under' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardOrdinaryCoreBodies.getter_reference_under' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardOrdinaryCoreBodies.projection_typed_under' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardOrdinaryCoreProgram.API.usesNominalList' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardOrdinaryCoreProgram.Ref.usesNominalList' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardOrdinaryCoreProgram.ConAt.usesNominalList' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardOrdinaryCoreProgram.StandardArities' does not depend on any axioms
'Benitoite.Release.Refinement.StandardOrdinaryCoreProgram.reference_under' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardOrdinaryCoreProgram.primitive_under' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardOrdinaryCoreProgram.ContextUnder' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardOrdinaryCoreProgram.body_typed_under' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardSafe.Checks.Environment' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.core_context_of' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardSafe.Composed.checks_environment' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.Body.definition' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.program' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.nonempty_map_same' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.body_typed_of' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.program_wellFormed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Release.Refinement.StandardOrdinaryCoreBodies.0.Benitoite.Release.Refinement.StandardOrdinaryCoreBodies.Records.at' depends on axioms: [propext]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.validateFunctionBindings' depends on axioms: [propext, Classical.choice, Quot.sound]
```

### 試験の作成時の関門

| 一時検査 | 守る境界 | 検出する退行 | 既存の試験で届かない理由 | 本番への差し込み口 |
|---|---|---|---|---|
| 標準本体の小束と親辞書欠落 | 被検査側に置いた依存と実装を同時に検査し、親辞書が揃ったものだけを受理する | 親辞書が欠けても通る、採取した実装本体が信頼欄だけに入る | L.06d の局所検査は被検査側の準備で止まり、親を信頼欄に置く | 不要。既存の復号・準備・全プログラム検査を使う |
| `CheckG.lean` の鍵・篩・親辞書の対照 | 合成表で各核の鍵から本体を引き、`checkCanonical` が同じ材料を検査する | 鍵の衝突や欠落、名目型の再登録、採取した map の署名の拒否、親辞書を欠く実装の受理 | 従来の固定例は当該 Rust の採取行と合成表の全 130 件を一緒に確認していない | 不要。既存のカタログ、合成プログラムと検査入口を使う |
| 旧核と Rust 採取署名の照合 | Rust の解決済みの行を対応する核の鍵に渡し、署名の差を報告する | 通常側と精密側を取り違える、篩・制約・名前の差を見落とす | 既存例は一部の手書きの標準参照である | 不要。既存の標準束縛と準備中の署名検査を使う |

## 計画との差と申し送り

旧核の通常側の `NonEmptyList.map` と旧の取得 2 行は、核の鍵を維持し、展開済みの篩付き List の本体を参照する。b127・b128 に対応する Rust の生成取得は存在しない。公開名は `PublicNames` が定める b029〜b032 と b105 に対応する。独立した旧核を検査する入口には旧名目型を含む証明を保った。

今回の署名照合で拒否された 39 行を、対応表と分割表から追えるようにした。とくに b029 の差は戻り値の外側の `Result` に残り、List の別名の展開は両側にある。L.06h と L.06m では入力内の番号を今回の採取に限る識別子として扱い、解決済みの宣言から新しい交換の鍵を割り当てる。対象内 550 行の本体の実現と受理の全件確認は L.06ad〜ak に割り当てた。

## ad〜ak の割り当て

番号は今回の Rust 採取時の入力内 ID である。 `fn:` 列は通常関数、生成取得、メソッドを含む。 `impl:` 列は実装と親辞書の行を指す。モジュール名は解決済みの名前から標準の接頭辞を除いた値である。実装の全メソッドを同じ単位へ置き、20 行を超えるモジュールは入力内 ID の昇順で分割した。1 行あたり 2,500 に資料の JSON のバイト数を足した値を配分の目安にした。表のバイト数は各行の空白なし JSON の合計である。小束の検査時間は 8 枠の実装時間を見積もるには足りないため、各枠の所要見込みは計画の 45〜90 分を引き継ぐ。

| 単位 | 関数 | 取得 | メソッド | 実装 | 親辞書 | 本体資料のバイト数 |
|---|---:|---:|---:|---:|---:|---:|
| ad | 38 | 4 | 12 | 10 | 8 | 169,822 |
| ae | 56 | 16 | 0 | 0 | 0 | 151,076 |
| af | 46 | 0 | 11 | 11 | 0 | 159,845 |
| ag | 16 | 19 | 20 | 20 | 0 | 141,223 |
| ah | 52 | 0 | 1 | 1 | 0 | 192,005 |
| ai | 29 | 9 | 16 | 16 | 0 | 154,905 |
| aj | 21 | 33 | 11 | 11 | 2 | 139,495 |
| ak | 13 | 27 | 16 | 15 | 4 | 150,618 |

### L.06ad

| モジュール | `fn:` | `impl:` |
|---|---|---|
| Failure | 898–899 | — |
| Float64 | 473–481 | — |
| Json | 797–799, 803–811 | 8759 |
| Test.Property | 966, 970–988 | — |
| Trait | 720–727, 729, 731–732 | 7565, 7591, 7628, 7677, 7702, 7741, 7819, 7896, 7929 |

### L.06ae

| モジュール | `fn:` | `impl:` |
|---|---|---|
| IO.File | 582, 585–587 | — |
| Network.Http | 863–867, 869–871, 873–877, 890–895 | — |
| Scope | 1137, 1141 | — |
| Test.Property | 989–1008 | — |
| UnsignedInteger | 436–453 | — |
| UnsignedInteger8 | 373–381 | — |

### L.06af

| モジュール | `fn:` | `impl:` |
|---|---|---|
| List | 160–174 | — |
| NonEmptyList | 1184–1189 | 15162 |
| Pair | 227–228 | — |
| Set | 202–205 | — |
| Trait | 651–670 | — |
| Trait | 679–688 | 6458, 6471, 6484, 6497, 6510, 6523, 6536, 6549, 6562, 6575 |

### L.06ag

| モジュール | `fn:` | `impl:` |
|---|---|---|
| Log | 513–522 | 4377, 4390, 4403, 4418, 4433, 4448, 4463, 4478, 4493, 4508 |
| Option | 209–214 | — |
| Range | 1143–1145, 1149–1152, 1155–1158, 1162–1166, 1168–1170, 1173 | — |
| Time | 746, 748–755 | — |
| Trait | 689–698 | 6591, 6602, 6636, 6667, 6703, 6750, 6776, 6823, 6849, 6875 |

### L.06ah

| モジュール | `fn:` | `impl:` |
|---|---|---|
| Integer64 | 357–371 | — |
| Json.Codec | 925–937 | 10755 |
| Regex | 817, 824–826, 830–836 | — |
| Test.Property | 1009–1019 | — |
| Triple | 231–233 | — |

### L.06ai

| モジュール | `fn:` | `impl:` |
|---|---|---|
| Map | 187–190 | — |
| Result | 218–224 | — |
| Scope | 1091–1093, 1104–1105, 1107–1108, 1110–1111, 1122–1123, 1128–1136 | — |
| Trait | 671–678, 711, 728, 730, 733, 744 | 6380, 6393, 6406, 6419, 6432, 6445 |
| Trait | 699–708 | 6901, 6927, 6953, 6979, 7026, 7052, 7078, 7104, 7130, 7154 |

### L.06aj

| モジュール | `fn:` | `impl:` |
|---|---|---|
| Csv | 838–839, 845 | 9390 |
| IO.Process | 609–613, 615–618 | — |
| Json.Codec | 905–924 | — |
| SourceLocation | 483–485 | — |
| Test.Property | 939, 941, 946–949, 951–955, 957–965 | — |
| Trait | 709–710, 712–719 | 7167, 7189, 7313, 7361, 7428, 7443, 7452, 7473, 7485, 7510 |

### L.06ak

| モジュール | `fn:` | `impl:` |
|---|---|---|
| Log | 499–500, 502–505, 511–512, 523–528, 530–532 | 4351, 4364 |
| Range | 1153, 1174–1176, 1178–1180 | 14479, 14974, 14994 |
| Refinement | 1191, 1193 | 15193 |
| Scope | 1023–1024, 1026–1027, 1029–1033, 1035–1043, 1088–1089 | — |
| Trait | 734–743 | 8022, 8080, 8110, 8150, 8186, 8239, 8255, 8276, 8289 |

## 旧核の鍵と Rust の採取鍵

| 旧核の行 | 核の鍵 | Rust の採取鍵 |
|---|---|---|
| b001 | `%List.map.ordinary` | `fn:160` |
| b002 | `%List.filter.ordinary` | `fn:162` |
| b003 | `List.fold` | `fn:164` |
| b004 | `List.forEach` | `fn:166` |
| b005 | `List.any` | `fn:168` |
| b006 | `List.all` | `fn:170` |
| b007 | `List.find` | `fn:172` |
| b008 | `%Map.map.ordinary` | `fn:187` |
| b009 | `%Map.filter.ordinary` | `fn:188` |
| b010 | `Map.fold` | `fn:189` |
| b011 | `Map.forEach` | `fn:190` |
| b012 | `%Set.map.ordinary` | `fn:202` |
| b013 | `%Set.filter.ordinary` | `fn:203` |
| b014 | `Set.fold` | `fn:204` |
| b015 | `Set.forEach` | `fn:205` |
| b016 | `Range.checkInteger` | `fn:1149` |
| b017 | `%Range.minimum.ordinary` | `fn:1150` |
| b018 | `%Range.maximum.ordinary` | `fn:1151` |
| b019 | `%Range.value.ordinary` | `fn:1152` |
| b020 | `Range.checkLength` | `fn:1162` |
| b021 | `%Range.lengthMinimum.ordinary` | `fn:1163` |
| b022 | `%Range.lengthMaximum.ordinary` | `fn:1164` |
| b023 | `%Range.checkedLength.ordinary` | `fn:1165` |
| b024 | `%Range.lengthValues.ordinary` | `fn:1166` |
| b025 | `Range.checkIndex` | `fn:1173` |
| b026 | `%Range.indexValue.ordinary` | `fn:1174` |
| b027 | `%Range.indexValues.ordinary` | `fn:1175` |
| b028 | `Range.get` | `fn:1176` |
| b029 | `NonEmptyList.fromList` | `fn:1184` |
| b030 | `NonEmptyList.toList` | `fn:1185` |
| b031 | `NonEmptyList.head` | `fn:1186` |
| b032 | `NonEmptyList.tail` | `fn:1187` |
| b033 | `%NonEmptyList.map.ordinary` | `fn:1188` |
| b034 | `Integer64.toString` | `fn:357` |
| b035 | `Integer64.parse` | `fn:358` |
| b036 | `Integer64.toFloat` | `fn:359` |
| b037 | `Integer64.floorDivide` | `fn:360` |
| b038 | `Integer64.floorModulo` | `fn:361` |
| b039 | `Integer64.absolute` | `fn:362` |
| b040 | `Integer64.minimum` | `fn:363` |
| b041 | `Integer64.maximum` | `fn:364` |
| b042 | `Integer64.bitwiseAnd` | `fn:365` |
| b043 | `Integer64.bitwiseOr` | `fn:366` |
| b044 | `Integer64.bitwiseExclusiveOr` | `fn:367` |
| b045 | `Integer64.bitwiseNot` | `fn:368` |
| b046 | `Integer64.shiftLeft` | `fn:369` |
| b047 | `Integer64.shiftRight` | `fn:370` |
| b048 | `Integer64.shiftRightUnsigned` | `fn:371` |
| b049 | `UnsignedInteger.fromInteger` | `fn:436` |
| b050 | `UnsignedInteger.toInteger` | `fn:437` |
| b051 | `UnsignedInteger.parse` | `fn:438` |
| b052 | `UnsignedInteger.toString` | `fn:439` |
| b053 | `UnsignedInteger.toFloat` | `fn:440` |
| b054 | `UnsignedInteger.toDecimal` | `fn:441` |
| b055 | `UnsignedInteger.fromDecimal` | `fn:442` |
| b056 | `UnsignedInteger.absolute` | `fn:443` |
| b057 | `UnsignedInteger.minimum` | `fn:444` |
| b058 | `UnsignedInteger.maximum` | `fn:445` |
| b059 | `UnsignedInteger.floorDivide` | `fn:446` |
| b060 | `UnsignedInteger.floorModulo` | `fn:447` |
| b061 | `UnsignedInteger.bitwiseAnd` | `fn:448` |
| b062 | `UnsignedInteger.bitwiseOr` | `fn:449` |
| b063 | `UnsignedInteger.bitwiseExclusiveOr` | `fn:450` |
| b064 | `UnsignedInteger.bitwiseNot` | `fn:451` |
| b065 | `UnsignedInteger.shiftLeft` | `fn:452` |
| b066 | `UnsignedInteger.shiftRight` | `fn:453` |
| b067 | `UnsignedInteger8.fromInteger` | `fn:373` |
| b068 | `UnsignedInteger8.toInteger` | `fn:374` |
| b069 | `UnsignedInteger8.toString` | `fn:375` |
| b070 | `UnsignedInteger8.bitwiseAnd` | `fn:376` |
| b071 | `UnsignedInteger8.bitwiseOr` | `fn:377` |
| b072 | `UnsignedInteger8.bitwiseExclusiveOr` | `fn:378` |
| b073 | `UnsignedInteger8.bitwiseNot` | `fn:379` |
| b074 | `UnsignedInteger8.shiftLeft` | `fn:380` |
| b075 | `UnsignedInteger8.shiftRight` | `fn:381` |
| b076 | `Float64.toString` | `fn:473` |
| b077 | `Float64.parse` | `fn:474` |
| b078 | `Float64.truncate` | `fn:475` |
| b079 | `Float64.isNaN` | `fn:476` |
| b080 | `Float64.absolute` | `fn:477` |
| b081 | `Float64.floor` | `fn:478` |
| b082 | `Float64.ceiling` | `fn:479` |
| b083 | `Float64.round` | `fn:480` |
| b084 | `Float64.squareRoot` | `fn:481` |
| b085 | `Internal.safeHead` | Lean 内部の補助 |
| b086 | `Internal.safeGet` | Lean 内部の補助 |
| b087 | `Internal.CheckedIndex.get` | Lean 内部の補助 |
| b088 | `Internal.sameLengthGet` | Lean 内部の補助 |
| b089 | `Internal.NonEmptyList.fromList` | Lean 内部の補助 |
| b090 | `Internal.NonEmptyList.toList` | Lean 内部の補助 |
| b091 | `Internal.NonEmptyList.head` | Lean 内部の補助 |
| b092 | `%Range.minimum.refined` | `fn:1150` |
| b093 | `%Range.maximum.refined` | `fn:1151` |
| b094 | `%Range.value.refined` | `fn:1152` |
| b095 | `%Range.lengthMinimum.refined` | `fn:1163` |
| b096 | `%Range.lengthMaximum.refined` | `fn:1164` |
| b097 | `%Range.checkedLength.refined` | `fn:1165` |
| b098 | `%Range.lengthValues.refined` | `fn:1166` |
| b099 | `%Range.indexValue.refined` | `fn:1174` |
| b100 | `%Range.indexValues.refined` | `fn:1175` |
| b101 | `%List.mapFrom.refined` | `fn:161` |
| b102 | `%List.filterFrom.refined` | `fn:163` |
| b103 | `%List.map.refined` | `fn:160` |
| b104 | `%List.filter.refined` | `fn:162` |
| b105 | `%NonEmptyList.map.refined` | `fn:1188` |
| b106 | `Pair.first` | `fn:227` |
| b107 | `Pair.second` | `fn:228` |
| b108 | `%Map.map.refined` | `fn:187` |
| b109 | `%Map.filter.refined` | `fn:188` |
| b110 | `%Set.map.refined` | `fn:202` |
| b111 | `%Set.filter.refined` | `fn:203` |
| b112 | `List.foldFrom` | `fn:165` |
| b113 | `List.forEachFrom` | `fn:167` |
| b114 | `List.anyFrom` | `fn:169` |
| b115 | `List.allFrom` | `fn:171` |
| b116 | `List.findFrom` | `fn:173` |
| b117 | `Benitoite.Range.CheckedInteger.minimum` | `fn:1143` |
| b118 | `Benitoite.Range.CheckedInteger.maximum` | `fn:1144` |
| b119 | `Benitoite.Range.CheckedInteger.value` | `fn:1145` |
| b120 | `Benitoite.Range.CheckedLength.minimum` | `fn:1155` |
| b121 | `Benitoite.Range.CheckedLength.maximum` | `fn:1156` |
| b122 | `Benitoite.Range.CheckedLength.length` | `fn:1157` |
| b123 | `Benitoite.Range.CheckedLength.values` | `fn:1158` |
| b124 | `Benitoite.Range.CheckedIndex.values` | `fn:1168` |
| b125 | `Benitoite.Range.CheckedIndex.index` | `fn:1169` |
| b126 | `Benitoite.Range.CheckedIndex.element` | `fn:1170` |
| b127 | `Benitoite.NonEmptyList.NonEmptyList.first` | Lean 内部の旧鍵。接続先は `fn:1186` |
| b128 | `Benitoite.NonEmptyList.NonEmptyList.rest` | Lean 内部の旧鍵。接続先は `fn:1187` |
| b129 | `%List.mapFrom.ordinary` | `fn:161` |
| b130 | `%List.filterFrom.ordinary` | `fn:163` |

## 照合の再現

`BODIES` は L.06d が採取した `standard-bodies.json`、`SMOKE` は R50.08 の `Registry.rs` で作る `smoke.tsv` である。 `DECL_C` と `DECL_B` はそれぞれ `named-declarations-corpus.json` と `named-declarations-builtins.json`、`NAMED_B` は `named-programs-builtins.json` である。ここでは同じ `desugar_export` の実行で作った採取資料を使った。 [L.06d の局所採取](../r50-l.06d/results.md#採取結果)・[R50.08 の局所採取](../r50.08/results.md#局所採取の再現)

```sh
rustc --edition 2024 -L dependency=target/debug/deps --extern "benitoite=$R50_RLIB"   "$T/BodyOwners.rs" -o "$T/owners"
"$T/owners" > "$T/owners.tsv"
python3 "$T/ledger.py" "$T" "$BODIES"
python3 "$T/make_probe.py" "$T" "$BODIES" "$DECL_C" "$NAMED_B"
python3 "$T/old_signature_audit.py" "$T" "$SMOKE" "$BODIES" "$DECL_B"
(cd formal && LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 \
  env lean -M 12288 --run "$T/CheckG.lean" "$T")
```

<details>
<summary>BodyOwners.rs</summary>

```rust
use benitoite::ir::core_ir::{DefKind, DefOrigin};
use benitoite::pipeline::{self, CheckOptions};

fn main() {
    let mut source = String::new();
    for module in benitoite::prelude::STDLIB.iter().filter(|module| !module.prelude) {
        source.push_str(&format!("import Benitoite.{}{}\n",
            if module.unofficial { "Unofficial." } else { "" }, module.path.join(".")));
    }
    let checked = pipeline::check_text("standard-bodies.bnt", source.as_bytes(),
        CheckOptions { require_main: false, deny_warnings: false });
    assert_eq!(checked.error_count(), 0);
    let p = checked.program.expect("checked program");
    for (id, adt) in p.types.adts.adts.iter() {
        let module = p.modules.get(adt.module).expect("data module");
        let tags = adt.ctors.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(",");
        println!("data\tdata:{}\t{}\t{}\t{}", id.0, module.name.dotted(), adt.name, tags);
    }
    let core = pipeline::desugar_checked(&p).expect("desugared program");
    for d in &core.defs {
        assert_ne!(d.origin, DefOrigin::User);
        let binding = p.resolved.bindings.get(d.binding).expect("definition binding");
        let module = p.modules.get(binding.module).expect("definition module");
        let kind = match d.kind {
            DefKind::Fn => "function",
            DefKind::FieldGetter { .. } => "accessor",
            DefKind::Method { .. } => "method",
        };
        println!("{}\tfn:{}\t{}\t{}", kind, d.binding.0, module.name.dotted(), d.name);
    }
    let mut owners = std::collections::BTreeMap::new();
    for module in p.modules.iter() {
        let idx = usize::try_from(module.id.0).expect("module index");
        for item in &p.asts[idx].decls {
            if let benitoite::syntax::ast::Item::Impl(implementation) = &item.item {
                assert!(owners.insert(implementation.id, module).is_none());
            }
        }
    }
    for i in &core.impls {
        assert_ne!(i.origin, DefOrigin::User);
        let owner = owners.get(&i.impl_decl).expect("implementation owner");
        println!("implementation\timpl:{}\t{}\t{}\t{}", i.impl_decl.0, owner.name.dotted(), i.name, i.supers.len());
        for method in &i.methods {
            println!("member\tfn:{}\timpl:{}\t{}", method.binding.0, i.impl_decl.0, method.name);
        }
    }
}
```

</details>

<details>
<summary>ledger.py</summary>

```python
from collections import Counter, defaultdict
import hashlib
import json
from pathlib import Path
import re
import sys

work = Path(sys.argv[1])
export = Path(sys.argv[2])
data = json.loads(export.read_text())
body = Path("formal/Benitoite/Release/Refinement/StandardModelDeclarations.lean").read_text()
def extract(start, end):
    return dict(re.findall(r'  \| \.(b[0-9]+) => "([^"]+)"',
                           body.split(start, 1)[1].split(end, 1)[0]))
lean_names = extract("def Body.name", "def Body.refined")
lean_keys = extract("def Body.key", "theorem Body.key")
assert list(lean_names) == list(lean_keys) == [f"b{i:03}" for i in range(1, 131)]
assert len(set(lean_keys.values())) == 130

owner = {}
members = {}
supers_count = {}
for line in (work / "owners.tsv").read_text().splitlines():
    kind, key, location, name, *count = line.split("\t")
    if kind == "data":
        assert key.startswith("data:")
    elif kind == "member":
        assert key not in members
        members[key] = location
    else:
        assert key not in owner
        owner[key] = (kind, location.removeprefix("Benitoite.").removeprefix("Unofficial."), name)
        if kind == "implementation":
            supers_count[key] = int(count[0])

def source_key(owner_name, name):
    if name == owner_name or name.startswith(owner_name + "."):
        return name
    return owner_name + "." + name

inventory = {}
outside = {}
groups = defaultdict(dict)
for row in data["definitions"]:
    label, key = re.fullmatch(r"(.*) \(((?:fn|impl):[0-9]+)\)", row["name"]).groups()
    scope = row["scope"]
    assert key not in inventory and key not in outside
    if "outOfScope" in scope:
        assert owner[key][0] == "function"
        outside[key] = (label, scope["outOfScope"])
    else:
        if "accessor" in scope:
            a = scope["accessor"]
            assert a["name"] == key and owner[key][0] == "accessor"
            group_key, kind, mod = key, "accessor", owner[key][1]
        else:
            s = scope["inScope"]["surface"]
            group_key = s["implementation"] or key
            mod = owner[group_key][1]
            if s["implementation"] is None:
                kind = "function"
                assert owner[key][0] == kind and s["method"] is None
            elif s["method"] is None:
                kind = "super"
                assert key == group_key and label == owner[key][2] + " supers"
                assert len(s["supers"]) == supers_count[key]
            else:
                kind = "method"
                assert members[key] == group_key and not s["supers"]
        inventory[key] = (kind, mod, label, row)
        groups[mod].setdefault(group_key, []).append(key)

assert len(owner) == 465 and len(members) == 87
assert len(inventory) == 550 and len(outside) == 2
assert Counter(row[0] for row in inventory.values()) == {
    "function":271, "accessor":108, "method":87, "super":84}
assert {i["name"] for i in data["impls"]} == set(supers_count)
assert sum(supers_count.values()) == 14
assert set(inventory) | set(outside) == set(owner) | set(members)

source = {}
for key, (kind, mod, label, row) in inventory.items():
    if kind in ("function", "accessor"):
        name = source_key(mod, label)
        assert name not in source, (key, name)
        source[name] = key

join = {}
for tag, name in lean_names.items():
    if name.startswith("Internal."):
        assert tag in [f"b{i:03}" for i in range(85, 92)]
        join[tag] = None
    elif tag in ("b127", "b128"):
        join[tag] = None
    else:
        join[tag] = source[name.removeprefix("Benitoite.")]
assert sum(v is not None for v in join.values()) == 121
assert len({v for v in join.values() if v is not None}) == 103
for tag, key in join.items():
    if key is not None:
        assert inventory[key][0] == ("accessor" if 117 <= int(tag[1:]) <= 126 else "function")

def row_size(k):
    return len(json.dumps(inventory[k][3], separators=(",", ":")).encode())

def number(k):
    return int(k.split(":")[1])

# Keep implementations intact, including every method and parent. Split only large modules.
chunks = []
for mod, by_group in groups.items():
    chunk = []
    for group_key in sorted(by_group, key=number):
        following = by_group[group_key]
        if len(chunk) + len(following) > 20:
            chunks.append((mod, chunk))
            chunk = []
        chunk.extend(following)
    assert chunk
    chunks.append((mod, chunk))

def cost(keys):
    return sum(2500 + row_size(k) for k in keys)

# Balance an estimated per-definition cost plus the bytes of the source and core materials.
batches = [[] for _ in range(8)]
for mod, keys in sorted(chunks, key=lambda x: (-cost(x[1]), x[0], x[1])):
    best = min(range(8), key=lambda i: (sum(cost(x[1]) for x in batches[i]), i))
    batches[best].append((mod, keys))
batches_all = [k for batch in batches for mod, keys in batch for k in keys]
assert len(batches_all) == len(set(batches_all)) == 550 and set(batches_all) == set(inventory)
which = {k: i for i, batch in enumerate(batches) for _, keys in batch for k in keys}
for method, impl in members.items():
    assert which[method] == which[impl]

def compress(values):
    values = sorted(values)
    spans = []
    for i in values:
        if spans and i == spans[-1][-1]+1:
            spans[-1].append(i)
        else:
            spans.append([i])
    return ", ".join(str(span[0]) if len(span)==1 else f"{span[0]}–{span[-1]}" for span in spans)

lines = ["| 単位 | 関数 | 取得 | メソッド | 実装 | 親辞書 | 本体資料のバイト数 |",
         "|---|---:|---:|---:|---:|---:|---:|"]
details = []
for unit, batch in zip(["ad","ae","af","ag","ah","ai","aj","ak"], batches):
    counts = Counter(inventory[k][0] for _, keys in batch for k in keys)
    nb = sum(row_size(k) for _, keys in batch for k in keys)
    sup = sum(supers_count[k] for _, keys in batch for k in keys if k in supers_count)
    lines.append(f"| {unit} | {counts['function']} | {counts['accessor']} | {counts['method']} | {counts['super']} | {sup} | {nb:,} |")
    details.extend(["", f"### L.06{unit}", "","| モジュール | `fn:` | `impl:` |", "|---|---|---|"])
    for mod, keys in sorted(batch):
        fn = compress(number(k) for k in keys if k.startswith("fn:"))
        im = compress(number(k) for k in keys if k.startswith("impl:"))
        details.append(f"| {mod} | {fn or '—'} | {im or '—'} |")

key_table = ["| 旧核の行 | 核の鍵 | Rust の採取鍵 |", "|---|---|---|"]
for tag, key in join.items():
    pretty = f"`{key}`" if key else "Lean 内部の補助"
    if tag == "b127": pretty = "Lean 内部の旧鍵。接続先は `fn:1186`"
    if tag == "b128": pretty = "Lean 内部の旧鍵。接続先は `fn:1187`"
    key_table.append(f"| {tag} | `{lean_keys[tag]}` | {pretty} |")
(work / "batches.md").write_text("\n".join(lines+details)+"\n")
(work / "keys.md").write_text("\n".join(key_table)+"\n")
(work / "join.json").write_text(json.dumps(join)+"\n")
print("130 unique Lean keys, 121 source links, 103 distinct Rust keys, 9 Lean-internal rows")
print("550 partition entries in 8 bundles, 84 implementation groups intact, 2 outside")
print(outside)
print(hashlib.sha256(export.read_bytes()).hexdigest())
```

</details>

<details>
<summary>make_probe.py</summary>

```python
import json
import sys
from pathlib import Path

out = Path(sys.argv[1])
path = Path(sys.argv[2])
inventory = json.loads(path.read_text())
inputs = json.loads(Path(sys.argv[3]).read_text())
owners = {"impl:7443", "impl:7452"}
classes = {"class:627", "class:629"}
names = {"Integer64.absolute (fn:362)", "NonEmptyList.toList (fn:1185)",
         "Monoid[String].empty (fn:716)", "Semigroup[String].combine (fn:715)",
         "Semigroup[String] supers (impl:7443)", "Monoid[String] supers (impl:7452)"}
rows = [r for r in inventory["definitions"] if r["name"] in names]
assert set(r["name"] for r in rows) == names
example = dict(inputs["inputs"][0])
example.update(group="stdlib", name="r50-l.06g", definitions=rows,
    constants=[], ops=[], effects=[], primOps=[], issuerEffects=[], handlerObservations=[],
    scopeAcceptance=dict(patterns=[], hosts=[], limits=example["scopeAcceptance"]["limits"]), dataTypes=[], candidates=[], excluded=[],
    classes=[r for r in inventory["classes"] if r["name"] in classes],
    impls=[r for r in inventory["impls"] if r["name"] in owners])
assert len(example["impls"]) == len(example["classes"]) == 2
for k in ["aliases","records","testers","externals","logicCertificates"]:
    example[k]=[]
for row in rows:
    body = row["scope"]["inScope"]["surface"]
    body["coverageView"]=[]
    assert not body["dictParams"]
builtin = dict(group="stdlib", name="r50-l.06g", dataDecls=[], summaries=[], effects=[], resources=[],
               statePure=[], supplementalData=[], supplementalPrims=[], valKinds=[], effKinds=[], admitsR=[],
               valContents=[], opaqueNames=[], prims=[])
prims = {}
for record in json.loads(Path(sys.argv[4]).read_text())["inputs"]:
    for prim in record["prims"]:
        if prim["name"] in ("Integer.absolute", "%String.add"):
            assert prim == prims.setdefault(prim["name"], prim)
assert set(prims) == {"Integer.absolute", "%String.add"}
builtin["prims"] = list(prims.values())
operators = [row for row in inputs["operators"] if row["name"] == "%String.add"]
assert len(operators) == 1
for f,v in [("input",example),("builtins",builtin),("stdlib",dict(group="stdlib",name="r50-l.06g",functions=[],impls=[])),("operators",operators)]:
    (out / (f+".json")).write_text(json.dumps(v)+"\n")

(out / "corpus-v18.json").write_text(json.dumps(dict(version=18,inputs=[example],operators=operators,annotations={}))+"\n")
(out / "builtins-v9.json").write_text(json.dumps(dict(version=9,inputs=[builtin]))+"\n")
(out / "stdlib-v9.json").write_text(json.dumps(dict(version=9,inputs=[dict(group="stdlib",name="r50-l.06g",functions=[],impls=[])]))+"\n")

parent = next(row for row in rows if row["name"] == "Monoid[String] supers (impl:7452)")
scopes = parent["scope"]["inScope"]
assert len(scopes["surface"]["supers"]) == len(scopes["core"]["supers"]) == 1
for side in ("surface", "core"):
    scopes[side]["supers"] = []
(out / "corpus-v18-missing-super.json").write_text(json.dumps(dict(
    version=18, inputs=[example], operators=operators, annotations={}))+"\n")
(out / "input-missing-super.json").write_text(json.dumps(example)+"\n")
mapping = [r for r in inventory["definitions"] if r["name"] == "NonEmptyList.map (fn:1188)"]
assert len(mapping) == 1
sidecar = dict(group="stdlib", name="r50-l.06g", impls=[], functions=[
    dict(name="fn:1188", bodyKey="%NonEmptyList.map.ordinary",
         header=mapping[0]["scope"]["inScope"]["surface"]["header"], dictParams=[])])
(out / "stdlib-nonempty-map.json").write_text(json.dumps(sidecar)+"\n")
```

</details>

<details>
<summary>old_signature_audit.py</summary>

```python
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import time

tmp = Path(sys.argv[1])
binary = Path("formal/.lake/build/bin/surfaceCheck").resolve()
case = json.loads((tmp / "corpus-v18.json").read_text())
builtins = json.loads((tmp / "builtins-v9.json").read_text())
corpus = case["inputs"][0]
corpus["definitions"] = [r for r in corpus["definitions"] if r["name"] == "Integer64.absolute (fn:362)"]
corpus["definitions"][0]["name"] = "r50Probe (fn:20000)"
corpus["classes"] = corpus["impls"] = []
data = json.loads(Path(sys.argv[4]).read_text())["inputs"][0]
actual = {}
by_shape = {}
for line in (tmp / "owners.tsv").read_text().splitlines():
    parts = line.split("\t")
    if parts[0] == "data":
        _, id, module, name, tags = parts
        actual[module + "." + name] = id
        by_shape.setdefault((name,tags), []).append(id)
translated = {}
for line in Path(sys.argv[2]).read_text().splitlines():
    parts = line.split("\t")
    if parts[0] == "data":
        _, id, full, *_ = parts
        translated[id] = actual[full].split(":")[1]
for row in data["dataDecls"]:
    local = row["name"].split(":")[1]
    if local not in translated:
        full = dict(data["supplementalData"]).get(row["name"])
        if full in actual:
            translated[local] = actual[full].split(":")[1]
        else:
            possibilities = by_shape[(row["typeName"], ",".join(c["constructorName"] for c in row["ctors"]))]
            assert len(possibilities) == 1, (row["name"], full, possibilities)
            translated[local] = possibilities[0].split(":")[1]
assert len(translated) == len(actual) == 67
assert len(set(translated.values())) == 67
def replace(value):
    if isinstance(value, str):
        m = re.fullmatch(r"(data:|con:)([0-9]+)(:[0-9]+)?", value)
        if m:
            return m[1] + translated[m[2]] + (m[3] or "")
    if isinstance(value, dict):
        return {k: replace(v) for k,v in value.items()}
    if isinstance(value, list):
        return [replace(v) for v in value]
    return value
data = replace(data)
builtins["inputs"][0]["dataDecls"] = data["dataDecls"]
builtins["inputs"][0]["summaries"] = data["summaries"]
builtins["inputs"][0]["supplementalData"] = data["supplementalData"]
corpus["dataTypes"] = [
    dict({k: d[k] for k in ("builtin","package","name","typeName","isRecord","extensible")},
         constructors=[[c["name"],c["constructorName"]] for c in d["ctors"]])
    for d in data["dataDecls"]
]
corpus["definitions"][0]["scope"]["inScope"]["surface"]["coverageView"] = [
    d["name"] for d in corpus["dataTypes"] if d["extensible"] and d["package"] != "stdlib"]
for f, value in [("sig-corpus.json",case),("sig-builtins.json",builtins)]:
    (tmp / f).write_text(json.dumps(value)+"\n")
rows = json.loads(Path(sys.argv[3]).read_text())["definitions"]
defs = {r["name"].rsplit("(", 1)[1][:-1]: r for r in rows}
keys = dict(re.findall(r"\| (b[0-9]+) \| `([^`]+)` \|", (tmp / "keys.md").read_text()))
join = json.loads((tmp / "join.json").read_text())
results = []
start = time.monotonic()
for tag, local in join.items():
    if local is not None:
        row = defs[local]
        scope = row["scope"]
        header = scope["inScope"]["surface"]["header"] if "inScope" in scope else scope["accessor"]["core"]["header"]
        params = scope["inScope"]["surface"]["dictParams"] if "inScope" in scope else []
        s = dict(version=9, inputs=[dict(group="stdlib", name="r50-l.06g", impls=[],
            functions=[dict(name=local, bodyKey=keys[tag], header=header, dictParams=params)])])
        (tmp / "sig-stdlib.json").write_text(json.dumps(s)+"\n")
        res = subprocess.run([str(binary), *(str(tmp / p) for p in ("sig-corpus.json","sig-builtins.json","sig-stdlib.json")),
            "stdlib", "r50-l.06g", str(tmp / "sig-report.json")], capture_output=True, text=True, timeout=10)
        status = (res.stderr.strip() or res.stdout.strip())
        results.append((tag, res.returncode, status))
(tmp / "signatures.json").write_text(json.dumps(results)+"\n")
print("elapsed",time.monotonic()-start)
print(Counter((rc, "" if rc == 0 else status.split(": ")[1]) for _,rc,status in results))
for tag,rc,status in results:
    if rc:
        print(tag,rc,status)
assert len(results)==121
```

</details>

<details>
<summary>CheckG.lean</summary>

```lean
import Benitoite.Exchange.CheckInput
import Benitoite.Release.Refinement.StandardModelProgram
import Benitoite.Release.Refinement.StandardModelWellFormed

open Benitoite.Release.Refinement
#print axioms StandardOrdinaryCoreBodies.Record.Declared
#print axioms StandardOrdinaryCoreBodies.getter_typed_under
#print axioms StandardOrdinaryCoreBodies.getter_reference_under
#print axioms StandardOrdinaryCoreBodies.projection_typed_under
#print axioms StandardOrdinaryCoreProgram.API.usesNominalList
#print axioms StandardOrdinaryCoreProgram.Ref.usesNominalList
#print axioms StandardOrdinaryCoreProgram.ConAt.usesNominalList
#print axioms StandardOrdinaryCoreProgram.StandardArities
#print axioms StandardOrdinaryCoreProgram.reference_under
#print axioms StandardOrdinaryCoreProgram.primitive_under
#print axioms StandardOrdinaryCoreProgram.ContextUnder
#print axioms StandardOrdinaryCoreProgram.body_typed_under
#print axioms StandardSafe.Checks.Environment
#print axioms StandardModel.core_context_of
#print axioms StandardSafe.Composed.checks_environment
#print axioms StandardModel.Body.definition
#print axioms StandardModel.program
#print axioms StandardModel.nonempty_map_same
#print axioms StandardModel.body_typed_of
#print axioms StandardModel.program_wellFormed
#print axioms Benitoite.Exchange.CheckInput.checkCanonical

open Lean Elab Command in
run_cmd
  let definitions : List (Name × Name) := [
    (`Benitoite.Release.Refinement.StandardOrdinaryCoreBodies,
      `Benitoite.Release.Refinement.StandardOrdinaryCoreBodies.Records.at),
    (`Benitoite.Exchange.CheckInput, `Benitoite.Exchange.CheckInput.validateFunctionBindings)]
  for (moduleName, declaration) in definitions do
    let id := mkIdent (mkPrivateNameCore moduleName declaration)
    elabCommand (← `(command| #print axioms $id:ident))

example : (StandardModel.program []).cons "Benitoite.NonEmptyList.NonEmptyList" = none := rfl
example : (StandardModel.program []).dataInfo "Benitoite.NonEmptyList.NonEmptyList" = none := rfl
example : StandardModel.Body.b033.definition = StandardModel.Body.b105.definition :=
  StandardModel.nonempty_map_same
example : StandardModel.Body.b127.definition = StandardModel.Body.b031.definition := rfl
example : StandardModel.Body.b128.definition = StandardModel.Body.b032.definition := rfl

open Lean Benitoite.Exchange Benitoite.Exchange.CheckInput
open Benitoite.Release.Refinement.Surface.CheckTables

def readProbe {α : Type} [FromJson α] (dir name : String) : IO α := do
  let json ← IO.ofExcept (Json.parse (← IO.FS.readFile (dir ++ "/" ++ name ++ ".json")))
  IO.ofExcept (fromJson? json)

def main (args : List String) : IO UInt32 := do
  let [dir] := args | throw (IO.userError "expected probe directory")
  let rows := StandardStatic.coreFunctions
  let keys := rows.map Prod.fst
  unless keys.length == 130 && keys.eraseDups.length == 130 do
    throw (IO.userError "standard core key inventory is not unique")
  for (key, item) in rows do
    let .core body := item | throw (IO.userError s!"expected standard core row: {key}")
    unless key == body.key && ((StandardModel.program []).defs key).isSome do
      throw (IO.userError s!"core body lookup failed: {key}")
  IO.println s!"core keys={keys.length} unique={keys.eraseDups.length} lookups={rows.length}"
  let (input : Input) ← readProbe dir "input"
  let (builtins : BuiltinInput) ← readProbe dir "builtins"
  let (stdlib : StdlibInput) ← readProbe dir "stdlib"
  let (operators : List OperatorEntry) ← readProbe dir "operators"
  let start ← IO.monoNanosNow
  let entry ← IO.ofExcept (checkCanonical input builtins stdlib operators)
  let finish ← IO.monoNanosNow
  let p := entry.val
  let m := p.materials
  unless m.defs.map Prod.fst == ["fn:362", "fn:1185"] &&
      m.impls.map Prod.fst == ["impl:7443", "impl:7452"] &&
      m.trustedFuns.isEmpty && m.trustedImpls.isEmpty && p.outside.isEmpty &&
      p.constructors && p.records && p.implNames do
    throw (IO.userError "unexpected material partition")
  let some monoid := lookup m.impls "impl:7452" | throw (IO.userError "Monoid input body missing")
  let some semigroup := lookup m.impls "impl:7443" | throw (IO.userError "Semigroup input body missing")
  let some (.impl "impl:7443" [] []) := lookup monoid.supers "class:627"
    | throw (IO.userError "Monoid super does not refer to selected Semigroup body")
  unless monoid.methods.map Prod.fst == ["meth:630"] && semigroup.methods.map Prod.fst == ["meth:628"] do
    throw (IO.userError "method body missing")
  IO.println s!"accepted: functions={m.defs.length}, implementations={m.impls.length}, methods={monoid.methods.length + semigroup.methods.length}, supers={monoid.supers.length + semigroup.supers.length}, trusted=0, ns={finish-start}"

  let (bad : Input) ← readProbe dir "input-missing-super"
  match checkCanonical bad builtins stdlib operators with
  | .ok _ => throw (IO.userError "missing parent accepted")
  | .error message =>
    unless (message.splitOn "implementation declaration or body is invalid").length > 1 do
      throw (IO.userError s!"missing parent rejected for the wrong reason: {message}")
    IO.println s!"missing parent rejected: {message}"

  let (mapSidecar : StdlibInput) ← readProbe dir "stdlib-nonempty-map"
  let mapProbe ← IO.ofExcept (checkCanonical input builtins mapSidecar operators)
  unless mapProbe.val.materials.trustedFuns.map Prod.fst == ["%NonEmptyList.map.ordinary"] do
    throw (IO.userError "source NonEmptyList.map did not resolve to the selected body")
  IO.println "source NonEmptyList.map signature accepted for %NonEmptyList.map.ordinary"
  return 0
```

</details>
