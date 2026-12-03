# R50-L.06ae の結果

基準 B_WORK は `e4e2eaffd67b0c151f0f279c1be12b26c4eb685c`、ブランチは `m014/r50-l.06ae` である。担当は Claude（Opus）である。設計者の指示（2026-11-22）により、Lean は `<repo>/formal` で `remote-lake.sh claude-r50 <lake の引数>`、Rust は `<repo>` で `remote-run.sh claude-r50 '<コマンド>'` の包みを通して別機で走らせ、手元ではビルドも試験も走らせていない。

束2 を置いた最初の検査は、共有の検査 `Check.lean` が標準表に載る data の取得関数を誤って拒否したので止まった。取りまとめの判断（2026-11-22）で `Check.lean` の取得関数の比較の直しをこの単位で行い、その後に束2 の完了条件を確かめた。直しは下の「Check.lean の直し」に書く。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| [Bundle2.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Bundle2.lean)（新規） | 束2 の 72 行、旧核の行 27 件、親辞書の位置の数 0、受理を待つ行 0 件と、それらの `#guard` |
| [Benitoite.lean](../../../../../formal/Benitoite.lean) | `Bundle2` の import を `Bundle1` の直後に 1 行加えた |
| [Check.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Check.lean) | 取得関数の実現の比較を、入口と同じ写しを施した入力の組と比べる形に直した |
| [CheckInput.lean](../../../../../formal/Benitoite/Exchange/CheckInput.lean) | 準備の写しを `canonicalSource` に切り出し、写した入力を返す公開の `canonicalInput` を加えた |
| 本記録 | |

`CoreLinks.lean` と Rust のファイルは変えていない。

## 完了条件

束2 の対象は R50-L.06g の割り当て表の L.06ae の行（IO.File、Network.Http、Scope の 2 行、Test.Property の縮小器、UnsignedInteger、UnsignedInteger8）で、関数 56、取得 16 の計 72 行である。実装の行と親辞書の位置はない。

| 項目 | 結果 |
|---|---|
| 束2 の対象内全件の実現 | 完了。72 行すべてを、Rust が型検査・脱糖して採取した本体のまま閉包の入力に置き、正規名の準備が成功した材料に被検査の本体または取得関数として入ったことを確かめた。内訳は関数 56、取得 16 で、束のファイルの行から数えた期待と一致した。信頼する実装と対象外は 0 件、信頼する関数は核の鍵で渡した依存 3 件だけである |
| 実入口での受理 | 完了。72 行すべてを受理した（関数 56、取得 16）。項目ごとの判定でも閉包の 64 項目がすべて受理され、受理を待つ行は 0 件である |
| 旧核の 27 行の照合 | 完了。UnsignedInteger の 18 行（fn:436〜453）と UnsignedInteger8 の 9 行（fn:373〜381）の本体を除き、採取した署名を核の鍵の宣言として渡した入力を `checkCanonical` が受理した。核の鍵を取り違えた負例は拒否された |
| 旧核の署名の差（39 行）のうち束2 に入るもの | 0 件。39 行は List・Map・Set・Range・NonEmptyList の行で、束2 にない |
| 束1 の対照 | 直した検査で束1 を走らせ、R50-L.06ad の記録と同じ結果（64 行の実現、60 行の受理、受理を待つ 4 行と理由、依存、負例 3 件）を得た |

### 束2 の検査の結果

採取資料の 552 行から束の 72 行を種にして閉包を求めると、本体を置く行が 82 行（束の外が 10 行）、核の鍵で渡す行が 3 行になった。

| 区分 | 行 |
|---|---|
| 本体を置いた束の外の依存 | `Property.Shrinker.candidates`（fn:941、取得）、`Property.mapSteps`（fn:946）、`Property.appendSteps`（fn:947）、`charactersToString`（fn:987）、`some`（fn:988）、`mapShrinker`（fn:1009）、`mapShrinkSteps`（fn:1010）、`deleteMapSteps`（fn:1011）、`replaceMapSteps`（fn:1012）、`Scope.CheckedEndpoint.maximumPort`（fn:1032、取得） |
| 核の鍵で渡した束の外の依存 | `List.find`（fn:172）、`Pair.first`（fn:227）、`Pair.second`（fn:228） |

`RunBundle2.lean`（`RunBundle1.lean` の写し）の出力である（改行を詰めた）。束の検査全体の所要は約 74 秒だった。

```text
bundle 2: rows=72 selected=82 core=27 ns=73876280383
realized: functions=56 accessors=16 methods=0 implementations=0 parents=0
accepted: functions=56 accessors=16 methods=0 implementations=0 parents=0
rejected items: []
dependencies (bodies): [fn:941, fn:946, fn:947, fn:987, fn:988, fn:1009, fn:1010, fn:1011, fn:1012, fn:1032]
dependencies (core keys): [fn:172, fn:227, fn:228]
agrees with the bundle file: true
without Property.Shrinker.candidates: rejected: ….EntryError.typing { path := [0, 45, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0], reason := "call signature is invalid", kind := ….rejected }
without Scope.CheckedEndpoint.maximumPort: rejected: ….EntryError.typing { path := [0, 62, 1, 0, 0], reason := "call signature is invalid", kind := ….rejected }
UnsignedInteger8.toString as UnsignedInteger8.fromInteger: rejected: standard function signature disagrees with its body: UnsignedInteger8.fromInteger
negatives as expected: true
```

| 入力 | 結果 |
|---|---|
| 受理の閉包（束の 72 行を種にした閉包と、その核の鍵の依存） | 受理。束の 72 行が被検査の材料に入る |
| 同じ閉包から依存の取得関数 `Property.Shrinker.candidates`（fn:941）を除く | `call signature is invalid` で拒否 |
| 同じ閉包から依存の取得関数 `Scope.CheckedEndpoint.maximumPort`（fn:1032）を除く | `call signature is invalid` で拒否 |
| 旧核の行 `UnsignedInteger8.toString`（fn:375）に核の鍵 `UnsignedInteger8.fromInteger` を渡す | `standard function signature disagrees with its body: UnsignedInteger8.fromInteger` で拒否 |

束2 は実装の行を持たないので、束1 の負例のうち親辞書を除く負例は置けない。代わりに、束の外の取得関数の依存を除く負例を、Test.Property と Scope で一つずつ置いた。

## Check.lean の直し

### 起きたこと

直す前の `realized` は、取得関数の行について、受理した材料の `accessors` の組が、採取した入力の `(構成子, 位置)` と等しいことを確かめていた。正規名の準備（`prepareCanonical`）は、入力を標準表の名前へ写してから材料を作る。このとき標準表に載る data の構成子は標準の名前に変わるので、材料の構成子は入力の構成子と一致しない。直す前の検査は `accessor not realized: fn:869` で止まった。探り（`ProbeAcc.lean`）で入力と材料の組を並べた結果は次のとおりである（抜粋）。

| 行 | 入力の構成子 | 材料の構成子 |
|---|---|---|
| fn:863〜867（`Http.Request.*`） | `con:862:0` | `con:862:0` |
| fn:869〜871（`Http.Response.*`） | `con:868:0` | `Http.Response` |
| fn:873〜877（`Http.ClientRequest.*`） | `con:872:0` | `Http.ClientRequest` |
| fn:585〜587、fn:941、fn:1032 | 入力と同じ | 入力と同じ |

位置はすべて一致した。束1 の取得関数（`Json.ParseError.*` など）は、標準表で名前の写されない data の取得関数だったので、直す前の比較でも通った。

### 直した形

比較の相手を、入口と同じ関数で写した入力の組にした。

- `CheckInput.lean`: `prepareCheckedParts` の冒頭の写し（`canonicalDocuments`、標準の実装の閉包 `standardImplClosure`、型クラスの補い `completeStandardClasses`）を、非公開の `canonicalSource` に切り出した。`prepareCheckedParts` は `canonicalSource` を呼び、前と同じ順で同じ値を得る。加えて、`canonicalSource true` で写した入力を返す公開の `canonicalInput` を置いた。`prepareCheckedParts` の判定と、定理の言明・証明は変えていない（`prepareCheckedParts` を展開する証明はない）。
- `Check.lean`: 非公開の `canonicalAccessors` を加えた。`canonicalAccessors` は、材料と同じ入力・核の鍵の宣言を `canonicalInput` で写し、写した入力の取得関数の行から鍵ごとの `(構成子, 位置)` を読む。取得関数の行の選び方は、準備が材料の取得関数の表を作るときと同じである。`realized` の取得関数の枝は、次の三つを確かめる。写した入力に行が無ければ誤りにする。写す前と後で位置が変わらない。材料の組が、写した後の組と等しい。実現（閉包の全行）と受理（受理の閉包）の二か所では、それぞれの材料を作った入力と核の鍵で `canonicalAccessors` を呼ぶ。

ほかの判定（種別、関数・メソッド・親辞書の実現、信頼の欄、項目ごとの判定、照合、負例）は変えていない。

### 検査を弱めていないことの対照

直した検査で束1 を走らせた出力は、R50-L.06ad の最終の出力と、所要の値（`ns=`）を除いて同じだった（改行を詰めた）。

```text
bundle 1: rows=64 selected=74 core=9 ns=87458706635
realized: functions=38 accessors=4 methods=12 implementations=10 parents=8
accepted: functions=34 accessors=4 methods=12 implementations=10 parents=8
rejected items: [(fn:973, [0, 29, 1] type or certificate check failed), (fn:980, [0, 36, 1] type or certificate check failed), (fn:981, [0, 37, 1] type or certificate check failed), (fn:982, [0, 38, 1] type or certificate check failed)]
dependencies (bodies): [fn:209, fn:210, fn:211, fn:728, fn:730, fn:733, fn:744, fn:939, fn:719, impl:7510]
dependencies (core keys): [fn:160, fn:164, fn:227, fn:228]
agrees with the bundle file: true
without Traversable[List] parents: rejected: ….EntryError.typing { path := [1, 9], reason := "implementation declaration or body is invalid", kind := ….rejected }
without Property.Gen.run: rejected: ….EntryError.typing { path := [0, 27, 1, 0, 0, 0, 0, 0, 0], reason := "call signature is invalid", kind := ….rejected }
Float64.toString as Float64.isNaN: rejected: standard function signature disagrees with its body: Float64.isNaN
negatives as expected: true
```

## 局所検査

`L` は `<repo>/formal` での `remote-lake.sh claude-r50`、`X` は `<repo>` での `remote-run.sh claude-r50` を表す。`T` は作業木の外の一時ディレクトリである。`lake env lean` には `-M 12288` を付けた。外側の時間は包みの記録（`run=…s`）である。

| コマンド | 終了と出力 |
|---|---|
| `X 'cargo test --offline --locked -p benitoite --test desugar_export exchange::export_standard_bodies -- --include-ignored --nocapture'` | 終了 0、`381 functions (including accessors), 349 builtin declarations, 84 implementations, {"accessor": 108, "inScope": 442, "outside": 2}`、`1 passed`、`run=65s` |
| `X 'cat target/standard-bodies/export-527194/standard-bodies-<名>.json'`（3 ファイル） | 終了 0。SHA-256 は R50-L.06ad の記録と一致した（下表） |
| `L build Benitoite.Exchange.StandardBodyBundles.Bundle1`（変更前） | 終了 0、`Build completed successfully (1060 jobs).`、`run=1s` |
| `L build Benitoite.Exchange.StandardBodyBundles.Bundle2`（直す前） | 終了 0、`Build completed successfully (1060 jobs).` |
| `L env lean -M 12288 --run T/DiagBundle2.lean <3 ファイル>`（直す前） | 終了 0、`run=25s`。閉包は本体 82 行・核の鍵 3 行、`items=64 rejected=0` |
| `L env lean -M 12288 --run T/RunBundle2.lean <3 ファイル>`（直す前） | 終了 1、`run=5s`、`uncaught exception: accessor not realized: fn:869` |
| `L env lean -M 12288 --run T/ProbeAcc.lean <3 ファイル>` | 終了 0、`run=5s`。「Check.lean の直し」の表 |
| `L env lean -M 12288 --run T/ProbeFixRun.lean <3 ファイル>` | 終了 0、`run=108s`。`Check.lean` の写しで取得関数の比較だけを替えた探り。束2 の出力は直した後と同じだった |
| `L build Benitoite.Exchange.StandardBodyBundles.Bundle1 Benitoite.Exchange.StandardBodyBundles.Bundle2`（直した後） | 終了 0、`Build completed successfully (1061 jobs).`、`run=45s`。`CheckInput`・`Check`・`Bundle1`・`Bundle2` が作り直され、警告なし。`Bundle2.lean` の `#guard` 6 件が通った |
| `L env lean -M 12288 --run T/RunBundle1.lean <3 ファイル>`（直した後） | 終了 0、`run=112s`。出力は「検査を弱めていないことの対照」 |
| `L env lean -M 12288 --run T/RunBundle2.lean <3 ファイル>`（直した後） | 終了 0、`run=110s`。出力は「束2 の検査の結果」 |
| `L build`（既定、直した後） | 終了 0、`Build completed successfully (2596 jobs).`、`run=10s`。ログの `declaration uses 'sorry'` と `sorryAx` は 0 行、`error:` の行も 0 行。直したファイルとその下流に警告なし |
| `L env lean -M 12288 T/AxiomsAe.lean` | 終了 0。出力は「A-L」 |
| `git diff --check e4e2eaffd67b0c151f0f279c1be12b26c4eb685c` | 終了 0、出力なし |

| 採取資料 | バイト数 | SHA-256 |
|---|---:|---|
| `standard-bodies-input.json` | 1,308,018 | `1f1b2da059e46786132de1786f88a1125a707d9a9a42595fc57815e660ebfc06` |
| `standard-bodies-builtins.json` | 135,687 | `dfd0d35d6e6a721e1ef80057509dedbaf3cc0303fe8b49c0e8e7d2c2d19b7929` |
| `standard-bodies-operators.json` | 9,273 | `b43f977ba00ef607d0345ecbce05181c31376381b3fcff1232b43c48528d0918` |

Rust は変えていないので、指定の Rust 本体の追加行の検査（下）は該当 0 行である。clippy と統合試験は、Rust を触っていないので走らせていない。

```sh
git diff e4e2eaffd67b0c151f0f279c1be12b26c4eb685c -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

作業末の work、sandbox の外の試験、全比較、独立レビューは取りまとめの担当であり、未実施である。最大常駐量は未取得（計画上の非採取）である。

### A-L

足した定義と直した定義、束2 の定義の `#print axioms` の出力である（出力中の改行を詰めた）。すべて許可された三公理（`propext`・`Classical.choice`・`Quot.sound`）の範囲にあり、`sorryAx` は 0 件である。

```text
'Benitoite.Exchange.CheckInput.canonicalInput' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.check' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.Bundle2.rows' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle2.core' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle2.deferred' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle2.bundle' does not depend on any axioms
'_private.Benitoite.Exchange.StandardBodyBundles.Check.0.Benitoite.Exchange.StandardBodyBundles.canonicalAccessors' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.StandardBodyBundles.Check.0.Benitoite.Exchange.StandardBodyBundles.realized' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.canonicalSource' depends on axioms: [propext, Classical.choice, Quot.sound]
```

### 試験の作成時の関門

恒久の試験は加えていない。`Bundle2.lean` の `#guard` は、束のファイルの行の数え方と核の鍵の対応を確かめる定数の検査で、採取資料を読まない。束の検査は採取資料を読むので既定のビルドに入れず、一時の台本から公開の関数を呼ぶ。四つの問いへの答えは R50-L.06ad の記録と同じである。ただし、捕まえる退行に「標準表に載る data の取得関数が、写した後の構成子と違う組で材料に入る」が加わる。

## 編集の範囲の追加

| ファイル | 理由 |
|---|---|
| `formal/Benitoite/Exchange/StandardBodyBundles/Check.lean` | 取りまとめの判断（2026-11-22）で、取得関数の比較の直しをこの単位で行った |
| `formal/Benitoite/Exchange/CheckInput.lean` | `Check.lean` が入口と同じ関数で写した入力を読めるように、準備の写しを `canonicalSource` に切り出し、公開の `canonicalInput` を加えた。判定・定理の言明・交換の形は変えていない |
| `formal/Benitoite.lean` | 束2 の検査の定義を既定のビルドに入れる import 1 行 |

## 計画からのずれと申し送り

- `Check.lean` と `CheckInput.lean` の直しは、並行する束（af〜ak）の作業木には入っていない。取りまとめが後で取り込む。割り当て表で取得の行を持つ ag（19）・ai（9）・aj（33）・ak（27）のうち、標準表に載る data の取得関数を持つ束は、直す前の検査では同じ所で止まる見込みがある（確かめていない）。
- `CheckInput.lean` の `prepareCheckedParts` の冒頭を `canonicalSource` の呼び出しに置き換えた。後の単位で `CheckInput.lean` の同じ箇所を変える作業があれば、この置き換えと重なる。
- `Bundle2.lean` の行・旧核の行・件数は、採取資料の表示名から作り、`#guard` と検査の実現の件数（72 行）で照合した。受理を待つ行は 0 件である。
</content>
</invoke>
