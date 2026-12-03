# R50-L.06aj・R50-L.06ak の結果

基準 B_WORK は `40e8da33aa75ed58d8641b78d93e88e6148bfc20`、ブランチは `m014/r50-bundles` である。

対象内 550 行をすべて採取し、8 束の正規名の準備で実現した。局所検査では 528 行を実入口が受理し、22 行が `type or certificate check failed` で受理待ちとなった。束 7 の受理には既存の交換欄へ固定の証明書を 2 件添えた。証明書を外した同じ本体の閉包は拒否された。

## 変更ファイル

| ファイル | 内容 |
|---|---|
| [Bundle3.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Bundle3.lean) | `deferred` の 9 行を `rows` の順にし、旧核の署名を照合する扱いを記した |
| [Bundle4.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Bundle4.lean)、[Bundle6.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Bundle6.lean) | 受理待ちでも旧核の署名を照合する扱いを記した |
| [Bundle7.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Bundle7.lean) | 対象の 76 行、親辞書 2 位置と割り当ての検査を加えた |
| [Bundle8.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Bundle8.lean) | 対象の 71 行、親辞書 4 位置、旧核 3 行、受理待ち 1 行と割り当ての検査を加えた |
| [Benitoite.lean](../../../../../formal/Benitoite.lean) | 束 7・8 の import を束番号順に加えた |
| 本記録 | 局所検査の結果と全件の台帳を記録した |

## 編集の範囲の追加

束 3・4・6 の手入れは取りまとめの追加指示、既定のビルドへの import は [束 1 の手引き](../r50-l.06ad/results.md#後の束への手引き)に従った。ほかのファイルへの拡張は 0 件である。

## 完了条件と全件の台帳

| 束 | 採取 | 実現 | 受理 | 項目で拒否 | 閉包の本体 | 旧核の署名一致 | 親辞書の位置 |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | 64 | 64 | 60 | 4 | 74 | 9 | 8 |
| 2 | 72 | 72 | 72 | 0 | 82 | 27 | 0 |
| 3 | 68 | 68 | 59 | 9 | 80 | 25 | 0 |
| 4 | 75 | 75 | 70 | 5 | 75 | 20 | 0 |
| 5 | 54 | 54 | 54 | 0 | 86 | 15 | 0 |
| 6 | 70 | 70 | 67 | 3 | 109 | 4 | 0 |
| 7 | 76 | 76 | 76（証明書 2 件） | 0 | 80 | 0（対象 0） | 2 |
| 8 | 71 | 71 | 70 | 1 | 75 | 3 | 4 |
| 合計 | 550 | 550 | 528 | 22 | — | 103 | 14 |

採取資料の 552 行と束の実値を `Ledger.lean` で照合した。対象内は関数 271 行、取得関数 108 行、メソッド 87 行、実装 84 行である。束間の重複 0、未採取 0、未実現 0、実装とメソッドの分割 0 であった。受理した 528 行の内訳は関数 249 行、取得関数 108 行、メソッド 87 行、実装 84 行である。親辞書の 14 位置はそれぞれ同じ入力の実装に解決した。

束 1・2・5 は従前の件数、拒否理由、依存の鍵、負例を再現した。束 3・4・6 は [R50-L.06g2 の対照](../r50-l.06g2/results.md#束での対照)の件数を再現した。束 3 の `List.at` と束 6 の取得関数 9 行を実入口が受理し、束 4 の取得関数 19 行も実現・受理した。

束 7 の閉包の本体 80 行には、束 4 の `Option.map`（fn:209）、束 6 の `Result.mapError`・`compareListsFrom`（fn:219・711）、束 5 の `finite`（fn:925）が入った。核の鍵で渡す依存は 0 行である。証明書を付けた入力では、束の 76 行と束外の依存の本体を実入口が受理した。

束 8 は `Range.getFrom`（fn:1178）を含む 70 行を実入口で受理した。本体を置いた束外の依存は fn:218・220・693、impl:6703 の 4 行、核の鍵で渡した依存は fn:160・166・168・227・228・1168・1169・1170 の 8 行であった。旧核の 3 行は fn:1174・1175・1176 であり、受理待ちの fn:1174 も署名照合に通った。

### 対象外の本体

| 採取鍵 | 本体 | 採取資料に記録された依存先 |
|---|---|---|
| `fn:888` | `Http.serve` | `TaskGroup.open` |
| `fn:889` | `serveLoop` | `TaskGroup.spawn` |

どちらの到達先も `outsideNames` にある。台帳の検査は、採取資料の `outOfScope.elements` が表の依存に対応し、ほかの行に `outOfScope` がないことを確かめた。[Http.bnt](../../../../../crates/benitoite/src/prelude/stdlib/Network/Http.bnt#L95)・[StandardModelNameLists.lean](../../../../../formal/Benitoite/Release/Refinement/StandardModelNameLists.lean#L44)

### 項目ごとの判定で拒否された行

局所検査の最終入力で拒否された以下の 22 行の理由はすべて `type or certificate check failed` である。位置は全行を置いた各束での項目の位置である。

| 束 | 入力鍵 | 採取名 | 位置 |
|---|---|---|---|
| 1 | `fn:973` | `Property.integer` | `[0, 29, 1]` |
| 1 | `fn:980` | `listOfLengthFrom` | `[0, 36, 1]` |
| 1 | `fn:981` | `Property.listOfLength` | `[0, 37, 1]` |
| 1 | `fn:982` | `Property.stringOfLength` | `[0, 38, 1]` |
| 3 | `fn:160` | `List.map` | `[0, 0, 1]` |
| 3 | `fn:161` | `mapFrom` | `[0, 1, 1]` |
| 3 | `fn:162` | `List.filter` | `[0, 2, 1]` |
| 3 | `fn:163` | `filterFrom` | `[0, 3, 1]` |
| 3 | `fn:1184` | `NonEmptyList.fromList` | `[0, 41, 1]` |
| 3 | `fn:1187` | `NonEmptyList.tail` | `[0, 44, 1]` |
| 3 | `fn:1188` | `NonEmptyList.map` | `[0, 45, 1]` |
| 3 | `fn:202` | `Set.map` | `[0, 15, 1]` |
| 3 | `fn:203` | `Set.filter` | `[0, 16, 1]` |
| 4 | `fn:1149` | `Range.checkInteger` | `[0, 6, 1]` |
| 4 | `fn:1162` | `Range.checkLength` | `[0, 10, 1]` |
| 4 | `fn:1165` | `Range.checkedLength` | `[0, 13, 1]` |
| 4 | `fn:1166` | `Range.lengthValues` | `[0, 14, 1]` |
| 4 | `fn:1173` | `Range.checkIndex` | `[0, 15, 1]` |
| 6 | `fn:187` | `Map.map` | `[0, 0, 1]` |
| 6 | `fn:188` | `Map.filter` | `[0, 1, 1]` |
| 6 | `fn:1128` | `Scope.checkEndpoint` | `[0, 40, 1]` |
| 8 | `fn:1174` | `Range.indexValue` | `[0, 11, 1]` |

### 束 7 の証明書

証明書なしの束 7 は、`rejectExtraFrom`（fn:916）の項目で `[0, 11, 1] type or certificate check failed` を返した。fn:916 を受理待ちに置いても、`Codec.rejectExtra`（fn:915）から同じ本体に到達し、共有の検査は `accepted closure depends on a deferred row` で停止した。fn:915 を単独の種にした閉包でも、fn:915 の項目検査は通り、実入口は fn:916 の位置 `[0, 3, 1]` で拒否した。

fn:916 は `Option.Some(key)` の腕で `List.contains` の真偽を分ける。その両枝へ持ち越す連言は、`key` と `Option.Some` の欄の文字列の等値、バイト長の等式、文字数の等式であり、分岐前の事実に同じ連言がある。診断で案内の問い合わせ 10 件を再検査すると、この二枝の問い合わせ 2 件が拒否された。証明書は文字列の等値を符号の反対の同じ原子で閉じ、長さと文字数については正規化後の反対向きの不等式を足して `0 ≤ -1` を得る。鍵と証明書を [下の台本](#runbundle7lean)に固定した。

| 分岐 | 位置 | 番号 |
|---|---|---:|
| 真 | `[0, 11, 1, 0, 0, 1, 1, 0, 0]` | 1 |
| 偽 | `[0, 11, 1, 0, 0, 1, 1, 0, 0]` | 5 |

最終の台本は採取資料 3 ファイルを読み、`logicCertificates` が空であることを照合して、同じ入力の写しに上の 2 件を加えた。実入口で証明書の含意を再検査し、全 76 行を受理した。元の資料を渡す負例は同じ実入口の `[0, 11, 1] type or certificate check failed` で拒否された。

## 局所検査

`L` は `<repo>/formal` で使う次の包み、`T` は作業木の外の一時ディレクトリである。三つの採取資料は次表の順に渡した。

```sh
L() {
  LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 "$@"
}
```

採取資料は R50-L.06ad・g2 と SHA-256 が一致した。Rust の解決済み所有者の一覧も R50-L.06g の記録と照合した。割り当て表・採取資料・所有者一覧を鍵で照合すると、対象内の全関数、取得関数、実装、メソッドが 8 束に一度ずつ現れた。

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| `standard-bodies-input.json` | 1,308,018 | `1f1b2da059e46786132de1786f88a1125a707d9a9a42595fc57815e660ebfc06` |
| `standard-bodies-builtins.json` | 135,687 | `dfd0d35d6e6a721e1ef80057509dedbaf3cc0303fe8b49c0e8e7d2c2d19b7929` |
| `standard-bodies-operators.json` | 9,273 | `b43f977ba00ef607d0345ecbce05181c31376381b3fcff1232b43c48528d0918` |
| `owners.tsv` | 34,198 | `1b5dc746932cb8506e4d1b666f6b712046de767c7f8e54a78f9c7502840ee130` |
| 最終の既定ビルドの全出力 | 383,878 | `420f057d82bc3b39b15a5e7b809909f7e68bf8ed163608cdc8a837fccff4518a` |

ビルド表の `BundleN` は `Benitoite.Exchange.StandardBodyBundles.BundleN` の完全名を指す。Lean のメモリ上限は、ビルドでは `lakefile.toml`、一ファイルの検査では引数の `-M 12288` で指定した。

| コマンド | 終了と出力 |
|---|---|
| `L build Bundle3 Bundle4 Bundle6` | 終了 0。 `Build completed successfully (1064 jobs).`、`wait=1513s run=4s rc=0` |
| `L build Bundle5` | 終了 0。 `Build completed successfully (1062 jobs).`、`wait=116s run=1s rc=0`。初回の `RunBundle5.lean` は `Bundle5.olean` が無く終了 1 だったため、このビルド後に再実行した |
| `L build Bundle7 Bundle8` | 初回と受理待ち行を加えた版は終了 0。ともに `Build completed successfully (1063 jobs).`、実行 2 秒・1 秒 |
| `L build Bundle7`（最終の束 7） | 終了 0。 `Build completed successfully (1062 jobs).`、`wait=0s run=1s rc=0` |
| `L env lean -M 12288 --run T/Probe7.lean <3ファイル>` | 終了 0。 `accepted closure: bodies=80, includes fn:915 and fn:916`、`fn:916 guide queries=10`、`fn:916 checkBlockAt: false`。初回は一時台本の診断表示に必要な `Repr` が無く終了 1 で、問い合わせの欄を個別に表示する形で再実行した |
| `L env lean -M 12288 --run T/Cert7.lean <3ファイル>` | 終了 0。 `replayed certificate [0, 11, 1, 0, 0, 1, 1, 0, 0] #1`、同じ位置の `#5`、`certified contrast only: all 76 original rows accepted`。実行 37 秒。両枝の証明書が同じであることを `Cert7Data.lean` の出力で照合し、最終の台本に固定した |
| `L env lean -M 12288 --run T/Ledger.lean <3ファイル>` | 終了 0。 `capture=552 assigned=550 duplicates=0 missing=0 outside=2 groups=84 parents=14 core=103`、実行 1 秒 |
| `L build`（最終） | 終了 0。 `Build completed successfully (2606 jobs).`、`wait=10s run=2s rc=0`。変更ファイルへの警告 0 行 |
| `L env lean -M 12288 T/Axioms.lean`（最終） | 終了 0。下の 10 行。既定ビルドと A-L の出力に `declaration uses 'sorry'` と `sorryAx` は各 0 行 |

各束のコマンドは `L env lean -M 12288 --run T/RunBundle<N>.lean <3ファイル>` である。最終の各実行は `agrees with the bundle file: true` と `negatives as expected: true` を出力した。

| 台本 | 件数の出力（所要の欄を省略） | 実行秒数 | 終了 |
|---|---|---:|---:|
| `RunBundle1.lean` | `bundle 1: rows=64 selected=74 core=9` | 94 | 0 |
| `RunBundle2.lean` | `bundle 2: rows=72 selected=82 core=27` | 93 | 0 |
| `RunBundle3.lean` | `bundle 3: rows=68 selected=80 core=25` | 84 | 0 |
| `RunBundle4.lean` | `bundle 4: rows=75 selected=75 core=20` | 41 | 0 |
| `RunBundle5.lean` | `bundle 5: rows=54 selected=86 core=15` | 119 | 0 |
| `RunBundle6.lean` | `bundle 6: rows=70 selected=109 core=4` | 106 | 0 |
| `RunBundle7.lean` | `bundle 7: rows=76 selected=80 core=0` | 56 | 0 |
| `RunBundle8.lean` | `bundle 8: rows=71 selected=75 core=3` | 56 | 0 |

束 7・8 は初回、`deferred` を空にして局所検査を実行した。両方とも終了 1 で、`rejected bundle rows differ from the deferred rows` に続いて、束 7 は fn:916、束 8 は fn:1174 を `[0, 11, 1] type or certificate check failed` と報告した。次の実行では、束 7 が上記の閉包で停止し、束 8 は受理待ちを 1 行として通った。

| 束 | 負例 | 拒否理由 |
|---|---|---|
| 3 | `Show[String].show`（fn:688）を除く | `[1, 9] implementation declaration or body is invalid` |
| 3 | `Scope.CIDR.network`（fn:1092）を除く | `[0, 29, 1, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0] call signature is invalid` |
| 3 | `Pair.first`（fn:227）に `Pair.second` の核の鍵を渡す | `standard function signature disagrees with its body: Pair.second` |
| 4 | `List.map`（fn:160）の核の宣言を除く | `[1, 12, 1, 1, 0] call signature is invalid` |
| 4 | `Range.minimum`（fn:1150）に `%Range.maximum.refined` を渡す | `standard function signature disagrees with its body: %Range.maximum.refined` |
| 6 | `Show[Integer].show`（fn:676）を除く | `[1, 3] implementation declaration or body is invalid` |
| 6 | `limited`（fn:651）を除く | `[0, 10, 1, 0, 0, 0, 0] call signature is invalid` |
| 6 | `Map.fold`（fn:189）に `Map.forEach` の核の鍵を渡す | `standard function signature disagrees with its body: Map.forEach` |
| 7 | 全行を残し証明書を除く | `[0, 11, 1] type or certificate check failed` |
| 7 | `Monoid[List[T]]`（impl:7485）の親辞書を除く | `[1, 8] implementation declaration or body is invalid` |
| 7 | `finite`（fn:925）を除く | `[0, 18, 1, 0, 0, 0] call signature is invalid` |
| 8 | `Monad2[Result]`（impl:8110）の親辞書を除く | `[1, 5] implementation declaration or body is invalid` |
| 8 | `Result.andThen`（fn:220）を除く | `[1, 5, 1, 12, 0, 0] call signature is invalid` |
| 8 | `Range.indexValue`（fn:1174）に `%Range.indexValues.refined` を渡す | `standard function signature disagrees with its body: %Range.indexValues.refined` |

束 3・4・6 の実装が持つ親辞書は 0 位置であり、束 7 の旧核の鍵は 0 行である。束 1・2・5 の負例は [束 1](../r50-l.06ad/results.md#正負の対照)・[束 2](../r50-l.06ae/results.md#束2-の検査の結果)・[束 5](../r50-l.06ah/results.md#正負の対照)の台本と同じ入力と理由を再現した。8 束の負例は計 23 件である。

`git diff --check 40e8da33aa75ed58d8641b78d93e88e6148bfc20` は終了 0 で出力なし。Rust の本体の追加行を調べた次のコマンドは `grep` が終了 1、該当 0 行であった。

```sh
git diff 40e8da33aa75ed58d8641b78d93e88e6148bfc20 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

共有ロック待ちの間に `ps` で保持元を確認する操作は `Operation not permitted` となった（sandbox の既知の失敗）。ロック解放後に指定の包みで局所検査を完了した。作業末の work、Rust の clippy と統合試験、sandbox の外の試験、別機での実行、全比較、独立レビューは未実施。最大常駐量は未取得（計画上の非採取）である。

### A-L

`#print axioms` の実出力である。

```text
'Benitoite.Exchange.StandardBodyBundles.Bundle3.deferred' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle3.bundle' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle7.rows' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle7.core' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle7.deferred' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle7.bundle' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle8.rows' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle8.core' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle8.deferred' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle8.bundle' does not depend on any axioms
```

### 試験の作成時の関門

| 検査 | 守る境界 | 捕まえる退行 | 既存の検査が届かない理由 | 試験専用の差し込み口 |
|---|---|---|---|---|
| 束 7・8 の `#guard` | 割り当て表の件数と鍵、旧核との対応、受理待ちの順 | 宣言が抜ける、重複する、旧核の鍵を取り違える | 束 1〜6 はこの 147 行を種にしない | 不要。束と `coreLinks` を読む |
| `RunBundle3`・`RunBundle4`・`RunBundle6` | 共通の直しを取り込んだ束での実現、受理と署名照合 | 正規名に写した取得を拒否する、受理待ちの旧核の署名を照合から落とす、登録を欠く | 先行の対照は取り込み前の束またはその一時コピーで実行した | 不要。共有の束の検査と既存の実入口を使う |
| `RunBundle7` | 依存の本体とその証明書を含む閉包、同じ入力の親辞書 | 証明書なしで依存の本体を受理する、親辞書や `finite` の本体が欠けたまま受理する | 先行の束は `rejectExtraFrom` を種にして検査しない | 不要。既存の `logicCertificates` 欄と実入口を使う |
| `RunBundle8` | `Range.getFrom` を含む閉包、親辞書と旧核の署名 | `List.getFront` の登録を欠く、親辞書や `Result.andThen` が欠けたまま受理する、篩付き署名の照合を落とす | 先行の束は `Range.getFrom` とこの 3 行の旧核を種にしない | 不要。共有の束の検査と既存の実入口を使う |
| `Ledger` | 全束の和と採取資料の集合、実装とメソッドの所属 | 束をまたぐ行の重複や欠落、実装の分割、根拠のない対象外 | 各束の検査は別の束の行の一覧を読まない | 不要。束の実値と既存の採取資料を読む |

## 計画からのずれと申し送り

束 7 の `rejectExtraFrom` は、受理待ちに置いても受理側の閉包に戻る。局所検査では台本で 2 件の固定証明書を渡す判断とした。位置は準備後の定義順に依存するため、接続後はその時点の照会の鍵を使う。

| 担当 | 検査と受け入れ | 見込み |
|---|---|---|
| R50-L.07a・L.07b、R50.09 | fn:916 の真偽両枝を照会し、解き手の応答で束 7 の全 76 行を同じ実入口で再検査する | 接続後の再検査は不明 |
| 取りまとめと群 C の独立レビュー | 新版の実入口で台帳の受理待ち 22 行と束 7 を再検査し、受理待ちの残数と証明書を照合する。測定は群 C の割り当てに従う | 再検査・測定・レビューは不明 |

## 局所検査の台本

束 1〜6 は [束 1 の台本](../r50-l.06ad/results.md#後の束への手引き)の形を使った。束 2〜6 は import と `bundle` を該当の束に替え、負例を「局所検査」の表と先行記録に示す組に替えた。束 4 の `List.map` の負例は、`acceptedSelection` の本体列を残し、核の依存列から fn:160 だけを除いて `coreEntries` を作り、`accept` に渡した。

### RunBundle7.lean

```lean
import Benitoite.Exchange.StandardBodyBundles.Bundle7

open Lean Benitoite.Exchange Benitoite.Exchange.StandardBodyBundles
open Benitoite.Release.Refinement

private def contradictLength (index : Nat) : Refutation :=
  .consume (.derive (.combine [(index, 1), (10, 1)] ⟨List.replicate 10 0, -1⟩)
    (.closeLinear 11))

private def branchCertificate : Certificate :=
  .refute ((List.range 20).foldl (fun proof _ => .consume proof)
    (.cases (.consume (.closeAtom 3 10))
      (.cases (.cases (contradictLength 5) (contradictLength 4))
        (.cases (contradictLength 7) (contradictLength 6)))))

private def withCertificates (m : Material) : Except String Material := do
  let original ← m.input.getObjValAs? (List LogicCertificateEntry) "logicCertificates"
  unless original.isEmpty do throw "expected the unmodified capture with no logic certificates"
  let path := [0, 11, 1, 0, 0, 1, 1, 0, 0]
  let entries : List LogicCertificateEntry :=
    [⟨path, 1, branchCertificate, []⟩, ⟨path, 5, branchCertificate, []⟩]
  return {m with input := m.input.setObjVal! "logicCertificates" (toJson entries)}

private def expectReject (label : String) (r : Except String Unit) (reason : String) : IO Bool := do
  match r with
  | .ok _ =>
    IO.println s!"{label}: accepted (expected a rejection)"
    return false
  | .error e =>
    IO.println s!"{label}: rejected: {e}"
    return (e.splitOn reason).length > 1

private def counts (c : Counts) : String :=
  s!"functions={c.functions} accessors={c.accessors} methods={c.methods} implementations={c.implementations} parents={c.parents}"

def main (args : List String) : IO UInt32 := do
  let [input, builtins, operators] := args | throw (IO.userError "expected three files")
  let m ← load input builtins operators
  let certified ← IO.ofExcept (withCertificates m)
  let b := Bundle7.bundle
  let start ← IO.monoNanosNow
  let s ← IO.ofExcept (check b certified)
  let stop ← IO.monoNanosNow
  IO.println s!"bundle {b.name}: rows={b.rows.length} selected={s.selected} core={s.core} ns={stop - start}"
  IO.println s!"realized: {counts s.realized}"
  IO.println s!"accepted: {counts s.accepted}"
  IO.println s!"rejected items: {s.rejected}"
  IO.println s!"dependencies (bodies): {s.dependencies}"
  IO.println s!"dependencies (core keys): {s.coreDependencies}"
  IO.println s!"agrees with the bundle file: {s.agrees b}"
  let n1 ← expectReject "without the branch certificates" (negative b m)
    "type or certificate check failed"
  let n2 ← expectReject "without Monoid[List[T]] parents"
    (negative b certified (edit := withoutParents "impl:7485")) "implementation declaration or body is invalid"
  let n3 ← expectReject "without finite" (negative b certified (drop := ["fn:925"]))
    "call signature is invalid"
  IO.println s!"negatives as expected: {n1 && n2 && n3}"
  return if s.agrees b && n1 && n2 && n3 then 0 else 1
```

<details>
<summary>RunBundle8.lean</summary>

```lean
import Benitoite.Exchange.StandardBodyBundles.Bundle8

open Benitoite.Exchange.StandardBodyBundles

def expectReject (label : String) (r : Except String Unit) (reason : String) : IO Bool := do
  match r with
  | .ok _ => IO.println s!"{label}: accepted (expected a rejection)"; return false
  | .error e =>
    IO.println s!"{label}: rejected: {e}"
    return (e.splitOn reason).length > 1

def counts (c : Counts) : String :=
  s!"functions={c.functions} accessors={c.accessors} methods={c.methods} implementations={c.implementations} parents={c.parents}"

def main (args : List String) : IO UInt32 := do
  let [input, builtins, operators] := args | throw (IO.userError "expected three files")
  let m ← load input builtins operators
  let b := Bundle8.bundle
  let start ← IO.monoNanosNow
  let s ← IO.ofExcept (check b m)
  let stop ← IO.monoNanosNow
  IO.println s!"bundle {b.name}: rows={b.rows.length} selected={s.selected} core={s.core} ns={stop - start}"
  IO.println s!"realized: {counts s.realized}"
  IO.println s!"accepted: {counts s.accepted}"
  IO.println s!"rejected items: {s.rejected}"
  IO.println s!"dependencies (bodies): {s.dependencies}"
  IO.println s!"dependencies (core keys): {s.coreDependencies}"
  IO.println s!"agrees with the bundle file: {s.agrees b}"
  let n1 ← expectReject "without Monad2[Result] parents" (negative b m (edit := withoutParents "impl:8110"))
    "implementation declaration or body is invalid"
  let n2 ← expectReject "without Result.andThen" (negative b m (drop := ["fn:220"]))
    "call signature is invalid"
  let n3 ← expectReject "Range.indexValue as Range.indexValues" (swappedCore b m "fn:1174" "%Range.indexValues.refined")
    "standard function signature disagrees with its body: %Range.indexValues.refined"
  IO.println s!"negatives as expected: {n1 && n2 && n3}"
  return if s.agrees b && n1 && n2 && n3 then 0 else 1
```

</details>

<details>
<summary>Ledger.lean</summary>

```lean
import Benitoite.Exchange.StandardBodyBundles.Bundle1
import Benitoite.Exchange.StandardBodyBundles.Bundle2
import Benitoite.Exchange.StandardBodyBundles.Bundle3
import Benitoite.Exchange.StandardBodyBundles.Bundle4
import Benitoite.Exchange.StandardBodyBundles.Bundle5
import Benitoite.Exchange.StandardBodyBundles.Bundle6
import Benitoite.Exchange.StandardBodyBundles.Bundle7
import Benitoite.Exchange.StandardBodyBundles.Bundle8

open Lean Benitoite.Exchange.StandardBodyBundles

def bundles : List Bundle :=
  [Bundle1.bundle, Bundle2.bundle, Bundle3.bundle, Bundle4.bundle,
   Bundle5.bundle, Bundle6.bundle, Bundle7.bundle, Bundle8.bundle]

def audit (m : Material) : Except String Unit := do
  let ix ← m.index
  let placements := bundles.flatMap fun b => b.rows.map fun r => (r.key, b.name)
  let keys := placements.map Prod.fst
  unless keys.length == 550 && keys.eraseDups.length == keys.length do
    throw "expected 550 distinct assigned keys"
  let outside := [
    ("fn:888", "standard outside dependency: Http.serve (fn:888) -> TaskGroup.open"),
    ("fn:889", "standard outside dependency: serveLoop (fn:889) -> TaskGroup.spawn")]
  let allKeys := keys ++ outside.map Prod.fst
  unless ix.rows.length == 552 && allKeys.eraseDups.length == allKeys.length &&
      (ix.rows.map Prod.fst).all allKeys.contains do
    throw "capture and partition keys differ"
  for (key, row) in ix.rows do
    let scope ← row.getObjVal? "scope"
    match outside.lookup key with
    | some reason =>
      let elements ← (← scope.getObjVal? "outOfScope").getObjValAs? (List String) "elements"
      unless elements == [reason] do throw s!"unexpected outside reason: {key} {elements}"
    | none =>
      if (scope.getObjVal? "outOfScope").isOk then throw s!"unexpected outside key: {key}"
  let decls ← m.input.getObjValAs? (List Json) "impls"
  let impls ← decls.mapM (·.getObjValAs? String "name")
  unless impls.length == 84 && impls.eraseDups.length == impls.length &&
      (ix.groups.map Prod.fst).eraseDups.length == impls.length &&
      ix.groups.all (fun (owner, _) => impls.contains owner) do
    throw "implementation declarations and groups differ"
  for (owner, members) in ix.groups do
    let some group := placements.lookup owner | throw s!"unassigned implementation: {owner}"
    unless members.contains owner && members.all (fun k => placements.lookup k == some group) do
      throw s!"implementation split between bundles: {owner}"
  let links := bundles.flatMap (·.core)
  unless links.length == 103 && (links.map Prod.fst).eraseDups.length == links.length &&
      coreLinks.length == links.length &&
      coreLinks.all (fun (key, body) => links.lookup key == some body) do
    throw "bundle core links and coreLinks differ"
  unless bundles.foldl (fun total b => total + b.parents) 0 == 14 do
    throw "expected 14 parent positions"

def main (args : List String) : IO Unit := do
  let [input, builtins, operators] := args | throw (IO.userError "expected three files")
  IO.ofExcept (audit (← load input builtins operators))
  IO.println "capture=552 assigned=550 duplicates=0 missing=0 outside=2 groups=84 parents=14 core=103"
```

</details>
