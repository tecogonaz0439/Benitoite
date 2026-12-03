# V10.07 List.map・filter を添字で読む本体（Lean の段）

## 目的と範囲

改造の開始版 B0（`80e8127a4`）から、200 万要素の `List.map` が 2.23 秒から 3.06 秒に遅くなった。増えた時間のほぼ全ては、R40.08（`91eb8dad0`）が `mapFrom`・`filterFrom` に入れた `List.tail` による部分列の生成である。設計者の決定（2026-12-01）に従い、公開の `List.map`・`List.filter` の署名（篩の型・効果・意味）を変えずに、補助の本体を非公開の組込み `List.getFront` で添字に読む形に直す。

この記録は、処理系の検査で新しい本体の受理を確かめた結果と、Lean の段（形式化・交換の目録と固定証明書）の変更を書く。Rust のテストの期待、形式化の交換の期待台帳、ゴールデン、03-06 の標準ライブラリの写しは、次の段で直す。

作業木は `m014/v10-perf-index`（起点 `b35e2ee55`）。ビルドと検査は mpgz690edgew の作業木で行った。手元の絶対パスは `<repo>` と書く。

## 新しい本体と篩の不変条件

```text
public function map[T, U, effect E](xs: List[T], f: function(value: T) -> U uses E) -> List[U]{r | List.length(r) = List.length(xs)} uses E
  return mapFrom(xs: xs, f: f, n: length(xs: xs), i: 0, acc: [])
end function

function mapFrom[T, U, effect E](xs: List[T], f: function(value: T) -> U uses E, n: Integer{k | k = List.length(xs)}, i: Integer{k | k <= n}, acc: List[U]{a | List.length(a) = i}) -> List[U]{r | List.length(r) = List.length(xs)} uses E
  return if i < n then
    bind x <- getFront(xs: xs, index: i)
    bind y <- f(x)
    mapFrom(xs: xs, f: f, n: n, i: i + 1, acc: append(xs: acc, x: y))
  else
    acc
  end if
end function
```

`filterFrom` は同じ引数の並びで、累積の篩が `List.length(a) <= i`、結果の篩が `List.length(r) <= List.length(xs)` である。`p(x)` が真なら `append` した累積で、偽なら同じ累積で、`i + 1` へ進む。

| 引数 | 篩 | 役割 |
|---|---|---|
| `n` | `k = List.length(xs)` | 長さを公開の関数で一度だけ求めて渡す |
| `i` | `k <= n` | 出口で `not (i < n)` と合わせて `i = n` を導く |
| `acc` | map は `List.length(a) = i`、filter は `List.length(a) <= i` | 出口で結果の篩へ移す |

`i` に `0 <= k` を置かない。`getFront` の署名は添字の篩を持たない（範囲外は実行の停止で、型の義務ではない）ので、不変条件に要らない。初回の呼出しの `0 <= n` は長さの非負から導く。

要素の取得と callback は、map も filter も `bind x <- getFront(...)` の後に `bind y <- f(x)`（filter は `bind keep <- p(x)`）とした。`f(getFront(...))` と書くと脱糖が入れ子の `let` を作り、Lean の本体と形が分かれるためである。

処理系の脱糖の形（`collision_names_point_to_refined_definitions` の形の書き出しで確かめた。変数の番号は引数から順に数える）:

```text
List.map:       let(List.length(v0),List.mapFrom(v0,v1,v2,Int(0),[]))
List.mapFrom:   let(%Integer.less(v3,v2),if(v5,let(List.getFront(v0,v3),let(v1(v6),let(%Integer.add(v3,Int(1)),let(List.append(v4,v7),List.mapFrom(v0,v1,v2,v8,v9))))),ret(v4)))
List.filterFrom: let(%Integer.less(v3,v2),if(v5,let(List.getFront(v0,v3),let(v1(v6),if(v7,let(%Integer.add(v3,Int(1)),let(List.append(v4,v6),List.filterFrom(v0,v1,v2,v8,v9))),let(%Integer.add(v3,Int(1)),List.filterFrom(v0,v1,v2,v8,v4))))),ret(v4)))
```

### 影響を受ける公開の関数

`Map.map`・`Map.filter`・`Set.map`・`Set.filter`・`NonEmptyList.map` は、公開の `List.map`・`List.filter` を呼ぶ。公開の署名を変えないので、これらの本体と署名は変わらない。Lean の `StandardCollectionRefinedBodies` の四本と `nonempty_public_typed` も、公開の依存列だけを読む。

## 処理系の検査で受理を確かめた結果

標準の本体は処理系では篩の義務を作らずに検査する（`tests/refinement_domains.rs` の `LIST_FROM_BODIES` の注記と同じ）。そこで、本体の字面を利用者の定義に写し、`getFront` の代わりに篩の無い関数の引数 `get` を渡して `benitoite check` にかけた。`get` は篩を持たないので、義務は標準の本体と同じである。

| 入力 | 変更 | 結果 |
|---|---|---|
| 基本 | 新しい本体の写し（map・filter と公開の二本） | 終了 0 |
| `neg-skip-append` | map で `append` を落とす | 終了 2、E0475 |
| `neg-no-increment` | map で `i + 1` を `i` にする | 終了 2、E0474 |
| `neg-else-append` | 出口で累積に一要素を足す | 終了 2、E0474 |
| `neg-filter-twice` | filter で同じ要素を二度足す | 終了 2、E0474 |
| `neg-start-one` | 初回の添字を 1 にする | 終了 2、E0474 ×2 |
| `neg-filter-le-swap` | filter の条件を `i <= n` にする | 終了 2、E0474 ×2 |

同じ処理系で、`List.map`・`List.filter`・`Set.map`・`Set.filter` と空の列を使う小さなスクリプトの `check` と `run` は終了 0 で、期待どおりの結果を出した。

## Lean の変更

### 本体と依存列（StandardHeadTailBodies）

[StandardHeadTailBodies.lean](../../../../../formal/Benitoite/Release/Refinement/StandardHeadTailBodies.lean) の定義を次のように変えた。

| 定義 | 変更 |
|---|---|
| `invariant filter acc index` | `relation filter (length acc) index`（旧は `length acc + length rest` と `length total` の関係） |
| `fromTel` | 五引数 `xs`・`f/p`・`n{k = length xs}`・`i{k ≤ n}`・`acc{invariant}`。結果は同じ |
| `fromBody` | `%Integer.less.refined` の結果で分岐し、真の枝で `List.getFront`・callback・`%Integer.add.refined`・`List.append`・再帰、偽の枝で累積を返す。処理系の脱糖と同じ並び |
| `publicBody` | `List.length` を一度束縛し、`[xs, f, n, 0, []]` で補助を呼ぶ |
| `Common`（新規）・`Inputs` | Option の宣言と制約充足を `Common` に分けた。`Inputs` は `Common` を延長し、`List.length`・`List.getFront`・`lessName`・`addName`・`List.append` の署名と補助の定義の lookup を持つ。head・tail の欄は外した |
| `bodyBuiltins`（新規） | 本体が読む五つの組込みの精密な署名と実 δ の有限表 |
| `builtins` | 変えない。合成表の head・tail・append の行が読む |

`lessName`・`addName`・`lessEntry`・`addEntry` を加えた。`lessEntry.name = lessName` と `addEntry.name = addName` は `rfl` である。処理系は `%Integer.less`・`%Integer.add` を呼び、検査器は二項演算子を精密な別名へ写す。別名の δ は元の名前の δ と同じ（`StandardOperatorPrecision.Entry.delta`）である。

### 言明の変更

| 言明 | 変更 |
|---|---|
| `from_typed`・`public_typed` | 結論は同じ。前提の `Inputs` が、添字の本体の読む五つの署名の lookup を要求する（旧は head・tail・append） |
| `nonempty_typed`・`nonempty_public_typed` | 前提を `Common`（Option の宣言と制約充足）と `List.map` の lookup に絞った。組込みの署名の条件を要求しない |
| 合成表の写しの `public_tail_typed` | 前提を `TailInputs`（`Common` と `List.tail` の署名）に絞った |
| `concrete_typed`・`definition_typed`・`concrete_nonempty_typed`・`concrete_nonempty_public_typed` | 具体の表を `builtins` から `bodyBuiltins` に替えた |
| `concrete_response` | `bodyBuiltins` の五つの署名について、全ての型付き引数への実 δ の応答を示す。旧は head・tail・append の三つ |

公理、`Builtins.Assumptions`、検査の規則は変えていない。個別の定理の前提（組込みの署名の lookup の条件）は上表のとおり変わった。添字の本体を型付ける定理だけが新しい五つの署名を要求し、非空 map と公開の tail の定理は本体が使う条件だけを要求する（レビュー RV-V10.07-perf-index-lean の中-1 の処置）。

### 足した補題

| 補題 | 内容 |
|---|---|
| `operator_reference`・`operator_annotation` | 比較と加算の精密な別名の参照の型付け。`StandardOperatorPrecision.instantiated` で具体化する |
| `primitive_reference` | `List.length`・`List.getFront`・`List.append` の参照（旧の head・tail・append を置き換えた） |
| `less_true`・`less_false` | 比較の結果の `predicateIff` と分岐の条件から `i < n` と `not (i < n)` を導く。偽の枝は `booleanApart` の葉で真と偽の矛盾を閉じる |
| `exit_entails` | 出口の含意。`invariant`・`i ≤ n`・`n = length xs`・`not (i < n)` から結果の篩 |
| `bound_entails` | `i < n` と `j = i + 1` から `j ≤ n` |
| `append_entails`・`skip_entails` | 一要素を足した累積と進めた添字の関係、filter の読み飛ばし |
| `start_entails` | `n = length xs` から `0 ≤ n`（`measureNonnegative` の葉） |
| `empty_entails` | 空の累積と添字0の関係 |

線形の含意の証明書は、一時の探索（`BytesLengthEntryExamples` の `proofSearch` と同じ形で、組み合わせる事実を五つまで試す）で得て、ソースに字面で置いた。各証明書は `decide` で核の検査を通し、`Entails.checkedAt` で実際の項へ写す。

### 証明の方針

`from_body` は、旧と同じく `TelBodyTy.param` を五回適用した後、本体の構文に沿って `C_Let`・`C_If`・`C_DependentApp`・`C_App`・`C_Return` を適用する。比較の結果の変数は篩を忘れた Boolean として `C_If` に渡し、分岐の事実 `boolCond c true/false` を `Φ` から読む。再帰の呼出しでは、`n`・`i`・`acc` の三つの篩付きの引数をそれぞれ `V_Refine` で渡し、含意の義務を上の補題で閉じる。文脈の事実は `variable_refinement`（`walk_assumption`）で読む。

### 合成表の写し（StandardModelListBodies）

[StandardModelListBodies.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelListBodies.lean) の `StandardModelPreciseList` は、合成表の名前（`%List.mapFrom.refined` など）で同じ本体と証明を持つ。新しい `StandardHeadTail` の定義と証明を写し、名前を替えた。公開の `NonEmptyList.tail`（`public_tail_typed`）が使う head・tail の参照、Option の補題、`tailLinks` は残した。`precise_inputs` は五つの署名を合成表の行から `RowLookup.sig_eq` で引く。非空 map には `precise_common`（宣言と制約充足）、公開の tail には `precise_tail`（宣言・制約充足・`List.tail` の署名）を渡す。

### 集合の本体の表（StandardCollectionRefinedBodies）

[StandardCollectionRefinedBodies.lean](../../../../../formal/Benitoite/Release/Refinement/StandardCollectionRefinedBodies.lean) の有限表に、`List.length`・`List.getFront`・`%Integer.less.refined`・`%Integer.add.refined` の四つの署名と実 δ を加えた（全十二）。`concrete_response` は、加えた四つに `StandardListLengthResponse.response`・`StandardSafe.front_response_of`・`StandardOperatorPrecision.response` を使う。

### 設計書

01-12 の `StandardHeadTailBodies` の段落と、07-04 の同じモジュールの一文を、新しい引数と不変条件に合わせて直した。日本語版も同じ箇所を訳し、訳の元の blob を更新した。

## 交換の目録と固定証明書

R50-C.close-b の手順（目録の再生成、束の照会、Rust の応答、再検査、表の生成）に従った。

1. `cargo test -p benitoite --test desugar_export exchange::export_standard_bodies -- --exact --ignored --nocapture` で採取した。終了 0。`381 functions (including accessors), 349 builtin declarations, 84 implementations, {"accessor": 108, "inScope": 442, "outside": 2}`。
2. `Benitoite/Exchange/standard/Keys.lean` と `generate.py` で `catalog.json` と `StandardDigest.lean` を作り直した。SHA-256 は `ae951e95ccc1918a55b98bd614b8dfcc2a217bf2799b8a2714794d9d3310bc2c`。`CatalogKeys.lean` の `captureKeys_catalog` と、`formal/tests/` の試験資料 21 本の標準表の識別の digest を同じ値に替えた。
3. `tests/StandardBundleCertificates.lean queries 3` は `bundle 3: 112 queries`。
4. Rust の応答は、close-a の `probe` と同じく `proof_queries.rs` の `Bundle::solve` を呼ぶ一時の実行器で作った（リポジトリに入れない）。現在の `Bundle` の欄に合わせ、`target` を `EntryTarget::Program`、`constant_occurrences` を空にした。112 行のうち優先度 0 の証明 19 行。
5. 優先度 0 の `fn:161`（mapFrom）の一行（パス `[0, 1, 1, 0, 0]`、添字 2）は、比較の上限 40,960 で停止した（`comparisonStepsExhausted`）。束 1・4 と同じく `standard_bundle_retry.py` で上限 250,000 の別試行を行い、45,710 操作で証明した。証明書の検査の操作列は 3,974 で、元の上限に収まる。道具の `BUNDLE_COUNTS` に束 3 の 1 件を加えた。
6. `replay 3` は `bundle 3: 20 fixed certificates rechecked`。本体ごとの固定証明書の数は `fn:161` が 3 から 5、`fn:163` が 4 から 7 に変わり、他の七本体は同じであった。`StandardBundleCertificates.lean` の `targets` と `pack_standard_bundle_certificates.py` の `EXPECTED` を同じ数に直した。
7. 束 3 以外の 14 本体 79 鍵は、既存の `bundle-certificates.json` から操作列を元の形へ戻して再利用した。`pack_standard_bundle_certificates.py` で 23 本体 99 鍵の表を作った。SHA-256 は `76a2eb619a22476ebd23740be4d536b3ec3f946a528c7b100020e9edf10e8000`、5,477,103 バイト。
8. 束 1〜8 の `check` と `list-contrast 3`・`refinement-contrast 4` は全て終了 0 であった（下表）。

### 実装の鍵の番号のずれ

採取の実装の鍵 `impl:N` は構文木の節の番号を使う。`List.bnt` の本体を変えたので、`List` より後のモジュールの実装 84 本の番号がすべて 3 ずつ増えた（関数の鍵 `fn:N` は変わらない）。束の検査は採取の鍵の列を `CatalogKeys.lean` の `captureKeys` と照合するので、`captureKeys` と `Inventory.lean` の実装の鍵 84 個を、同じ採取の位置の順で新しい番号に替えた。他の `impl:N` の字面（試験の中で作る `impl:0` など）は標準の実装を指さないので変えていない。

### 目録の既存の食い違い

`b35e2ee55` のソースから再生成した目録も、`b35e2ee55` にコミットされていた `catalog.json` と一致しなかった。違いは取得関数の 4 行（`Benitoite.Log.Record.location`、`Benitoite.IO.File.Info.modified`、`Benitoite.Test.Property.Counterexample.config`、`Benitoite.Scope.EndpointPattern.ports`）の結果型で、現在の処理系は data 型の欄の取得関数の結果を篩付き（構成子の判定の関係）で書き出す。今回の目録はこの 4 行も現在の書き出しに合わせる。

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| `catalog-capture.json` | 470,807 | `9ca054154abb9f186404ed420ece8d20daf50cf69b82bb96c8c1f7927239bdc4` |
| `standard-bodies-input.json` | 1,340,263 | `784fc77e1d289771e852941a842433a0d9cd041c96516e22a898b47fee6fe9c3` |
| `standard-bodies-builtins.json` | 139,095 | `84608a8e2b8e888862d9065b12e81b9e4640ce382713ac47d4eb0531feeb495e` |
| `standard-bodies-operators.json` | 9,281 | `984fe59c8d279c2e28a906446288a7bb8fb123f9da701da08536efe1cdd0c5b7` |
| `keys.json` | — | `701532c7af04cfe15e0ecbf3bd657571fd6317247018c2ea8a0afedd8721a60e` |
| 束 3 の照会 | 187,709 | `8d35daaff56167558fded53f90bf3e340e59ffcc2a53304a6e2d4d58815d6882` |
| 束 3 の Rust の応答（別試行の前） | 28,785,607 | `988a8b4a81d0c1062de6bd0abf6428ee55b8bb781a7ca7bf200374ddf716802f` |
| 束 3 の Rust の応答（別試行の後） | 28,990,651 | `709b14fdf0dab38832130dbf4719474041360578089e3bd4f732ca336b0ac87e` |
| 束 3 の固定証明書 | 11,641,885 | `cbda74a2dd96151f2bf294593109d0d5bb935c1c1d53824f2e6e06f2c48b19d0` |

## 検査のコマンドと結果

Lean は `formal/` で実行し、各プロセスに `-M 12288` を付けた。重い処理は `systemd-run --user --scope -p MemoryMax=24G -p MemorySwapMax=0` で包んだ。時間は外側の時間である。

| コマンド | 終了 | 時間 | 出力 |
|---|---:|---:|---|
| `cargo build -p benitoite --bin benitoite` | 0 | 83 秒 | — |
| `benitoite check`（利用者の写しと負例の 7 入力） | 上表 | — | — |
| `cargo test -p benitoite --lib collision_names_point_to_refined_definitions`（形の書き出しを一時に足した版） | 101 | 52 秒 | 署名の照合で期待どおり失敗（次の段で期待を直す） |
| `lake env lean -M 12288 Benitoite/Release/Refinement/StandardHeadTailBodies.lean` | 0 | 58 秒 | 出力なし |
| `lake build Benitoite.Release.Refinement.StandardModelListBodies Benitoite.Release.Refinement.StandardModelWellFormed Benitoite.Release.Refinement.StandardCollectionRefinedBodies` | 0 | 12 分 16 秒 | 最大常駐 5.3 GB |
| `lake build Benitoite.Exchange.CheckInput Benitoite.Exchange.StandardBodyBundles.Check` | 0 | 7 分 53 秒 | — |
| 採取・目録・照会・応答・別試行・再検査・表の生成 | 各 0 | — | 上記 |
| `lake build`（既定の全対象。最後の本体で） | 0 | 31 分 38 秒 | `Build completed successfully`、`sorry` の警告 0、最大常駐 11.3 GB |
| `lake build`（固定証明書の表を替えた後。`StandardProofs` の生成物を消して作り直した） | 0 | 2 分 23 秒 | — |
| `StandardBundleCertificates.lean check 1`〜`8` | 各 0 | 83・13・43・58・16・27・10・17 秒 | realized/accepted は 64/64・72/72・68/68・75/75・54/54・70/70・76/76・71/71、各 `deferred=0 agrees=true` |
| `StandardBundleCertificates.lean list-contrast 3`・`refinement-contrast 4` | 各 0 | 13・27 秒 | それぞれ期待どおりに拒否 |
| `standard_bundle_retry.py --self-test` | 0 | — | `1 positive and 4 negative cases passed` |
| `#print axioms`（`from_typed`・`public_typed`・`concrete_response`・`StandardModel.list_bodies_typed`・`StandardCollectionRefinedBodies.program_typed`） | 0 | — | 各 `propext`・`Classical.choice`・`Quot.sound` だけ |

`StandardProofs.lean` は `include_str` で固定証明書の表を埋め込むが、`lake` はこのファイルの変更を追跡しない。表を替えた後は、`StandardProofs` の生成物を消して作り直した。

## Rust 側の段

レビュー RV-V10.07-perf-index-lean の処置（[処置の記録](../../reviews/RV-V10.07-perf-index-lean-handling.md)）の後に、次を直した。期待の判定（受理と拒否）は変えていない。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/tests/refinement.rs` | `collision_names_point_to_refined_definitions` の本体の形（公開の二本と補助の二本）と、`assert_list_map_filter_signatures_match_lean` の補助の署名を新しい本体に合わせた。形の書き出しで定数を `Debug` の表示で書く。処理系の `%Integer.less`・`%Integer.add` と Lean の精密な別名の対応を注記した |
| `crates/benitoite/src/typeck/tests/refine_check.rs` | `rest` の束縛を利用者のモジュールに限る理由の注記を、標準の補助の引数名に依らない形にした |
| `crates/benitoite/tests/refinement_domains.rs` | `LIST_FROM_BODIES` を新しい本体の写し（`getFront` の代わりに篩の無い関数の引数 `get`）に替えた。受理 2 行、拒否 5 行（添字1から始める、添字を進めない、callback の結果を捨てる、要素を二度足す、`i <= n` で読む） |
| `scripts/check/fixtures/formal-surface-expectations.json` | 目録の証拠の 24 行のバイト数と SHA-256 を新しい目録に合わせた。他の証拠は現在のファイルと一致した |
| `docs/design/03-interop/03-06-stdlib.md` と日本語版 | 標準ライブラリのソースの規約の一文と `List.map` の本体の写しを新しい本体に合わせた。List の内部表現の段落には触れていない |

`desugar_export` の交換の期待（`catalog_identity` など）と、実装の鍵の番号に依る Rust の期待・ゴールデンには、変更が要らなかった（`cargo test -p benitoite --test desugar_export` が終了 0）。

## 性能

mpgz690edgew で、B0（`80e8127a4`、`v10b0/target/perf-release`）と新しい版（`d64946769`、`--release`）の最適化ビルドを、同じ入力で交互に 5 回ずつ測った。外側の時間（`benitoite run` の起動から終了まで）である。入力は `List.range(start: 0, stop: 2000000)` の列を作り、`List.map(f: value + 1)` か `List.filter(p: value mod 2 = 0)` を一度呼んで長さを書く。列を作るだけの入力も測った。測定中の機械の負荷（load average）は 3〜4 であった。

| 入力 | B0 最良 | B0 中央値 | 新しい版 最良 | 新しい版 中央値 |
|---|---:|---:|---:|---:|
| 列を作るだけ | 0.055 秒 | 0.058 秒 | 0.045 秒 | 0.046 秒 |
| `List.map` | 2.509 秒 | 2.521 秒 | 2.393 秒 | 2.399 秒 |
| `List.filter` | 1.785 秒 | 1.793 秒 | 1.657 秒 | 1.659 秒 |

新しい版は、中央値で `List.map` が B0 より 0.122 秒（4.8%）、`List.filter` が 0.134 秒（7.5%）速い。測定の記録（5 回 × 3 入力 × 2 版）の SHA-256 は `78205333957e044c4c88dc61efb47b7c37b1b2db2124c5e9f161949690befc8a`。

## 作業末の検査

mpgz690edgew の作業木（`458ce7be5`、未コミットの差分なし）で実行した。

| コマンド | 終了 | 時間 | 出力 |
|---|---:|---:|---|
| `scripts/check.sh --level work --base b35e2ee55402bfd426e2d8639ca3558f1e44fd93 --dry-run` | 0 | — | fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally・heading_refs・policy_selftest・formal_build を選択。停止なし |
| `scripts/check.sh --level work --base b35e2ee55402bfd426e2d8639ca3558f1e44fd93`（1 回目、`d64946769`） | 1 | 539 秒 | tests_related の `golden` が失敗。`testdata/names/prelude_only_hidden.diag.json` の `List.bnt` の `mapFrom` の宣言の位置（offset 2975 → 2990）。判定は同じ |
| `BENITOITE_GOLDEN_FILTER=prelude_only_hidden BENITOITE_BLESS=1 cargo test -p benitoite --test golden` | 0 | — | 位置だけを更新（`458ce7be5`） |
| `scripts/check.sh --level work --base b35e2ee55402bfd426e2d8639ca3558f1e44fd93`（2 回目、`458ce7be5`） | 0 | 839 秒 | `selected checks passed`。試験の合計 2,955 成功・0 失敗、`policy_selftest` 44 件 OK、`formal_build` は `sorry` なし |
| `cargo test -p benitoite --no-default-features --features gc-mark-sweep,heap-verify --test interrupt_process` | 0 | 47 秒 | `11 passed; 0 failed` |

ログの SHA-256 は、2 回目の検査が `f132738f5a9cec15ea65ac6d6f2a2dda4865a66cc07cc84804db7ec3a10fc1bf`、ヒープの検査付きの試験が `3a1a3bec6b4cea406f950a863a2159d2780285c0c72e1ef467256f98f0054dee`。

