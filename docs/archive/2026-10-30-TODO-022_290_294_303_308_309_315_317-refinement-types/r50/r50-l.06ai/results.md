# R50-L.06ai の結果

基準 B_WORK は `e4e2eaffd67b0c151f0f279c1be12b26c4eb685c`、ブランチは `m014/r50-l.06ai` である。担当は Claude（Opus）である。設計者の指示（2026-11-22）により、Lean は `<repo>/formal` で `remote-lake.sh claude-r50 <lake の引数>`、Rust の採取は `<repo>` で `remote-run.sh claude-r50 '<コマンド>'` の包みを通して別機で走らせた。手元ではビルドも試験も走らせていない。束の書き方は R50-L.06ad の「後の束への手引き」に従った。

**この単位は完了していない。** 束6 の検査（`check`）は、束のファイルだけでは直せない三つの原因で失敗する。原因は (1) 組込みの名前の不一致、(2) 共有の検査の取得関数の比較の不具合、(3) 旧核の Map の 4 行の署名の差と、受理を待つ旧核の行の扱いである。どれも共有のファイル（採取の書き手、`Check.lean`、旧核の標準の模型）か、他の束と重なる箇所の変更を要する。取りまとめの指示に従い、それらのファイルは変えずに止めた。下の「止めた原因」に、原因ごとの切り分けの証拠と直し方の候補を書く。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| [Bundle6.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Bundle6.lean)（新規） | 束6 の 70 行、旧核の行 4 件、親辞書の位置の数 0、受理を待つ行 3 件と、それらの `#guard` |
| [Benitoite.lean](../../../../../formal/Benitoite.lean) | `Bundle1` の import の直後に `Bundle6` の import を 1 行加えた |
| 本記録 | |

`Check.lean`・`CoreLinks.lean`・Rust のファイル・旧核の標準の模型は触っていない。

## 完了条件

束6 の対象は R50-L.06g の割り当て表の L.06ai の行（Map、Result、Scope の一部、Trait の Show・Order の実装と List・Option の補助）で、関数 29、取得 9、メソッド 16、実装 16、親辞書の位置 0 の計 70 行である。採取資料の表示名と種別から作った行の数は、割り当て表の値と一致した。

| 項目 | 結果 |
|---|---|
| 束6 の対象内全件の実現 | 未完了。採取資料のままでは、閉包の準備が `unknown builtin: Map.replaceValues` で失敗する（原因 1）。名前を読み替えた切り分けの写しでは準備が成功し、取得 9 行が共有の検査の不具合で `accessor not realized` になる（原因 2）。取得を除く 61 行（関数 29、メソッド 16、実装 16）は切り分けの写しで実現した |
| 実入口での受理 | 未完了。切り分けの写しで、取得を除く 61 行のうち 58 行を受理した（関数 26、メソッド 16、実装 16）。3 行（`Map.map`・`Map.filter`・`Scope.checkEndpoint`）は項目ごとの判定で `type or certificate check failed` により拒否された |
| 旧核の 4 行の照合 | 未完了。`Map.map`・`Map.filter`・`Map.fold`・`Map.forEach` の 4 行とも `standard function signature disagrees with its body` で拒否された。差は鍵の型パラメータの制約の印だけである（原因 3）。`Map.map`・`Map.filter` は受理を待つ行でもあり、共有の検査は旧核の行を受理待ちにすることを許さない |
| 旧核の署名の差（39 行）のうち束6 に入るもの | 4 件（b108・b109・b010・b011）。R50-L.06g の拒否の表の Map の行である |

### 束のファイルの内容

`Bundle6.lean` は、採取資料の事実をそのまま書いた。`core` は `coreLinks` にある束の 4 行を精密側の鍵で並べ、`deferred` は項目ごとの判定で `type or certificate check failed` により拒否された 3 行である。共有の検査の制約（旧核の行を受理待ちにしない）や原因 1〜3 に合わせて行を省く書き方はしていない。このため、今の共有の検査と採取資料では `check` が失敗する。

| 行 | 拒否の位置と理由 | 篩の条件の出どころ |
|---|---|---|
| fn:187 `Map.map` | `[0, 0, 1] type or certificate check failed` | `replaceValues` の引数の条件 `List.length(vs) = Map.size(m)` を、`List.map` の結果の長さ（`= List.length(pairs)`）と `Map.toList` の長さ（`= Map.size(m)`）から導く |
| fn:188 `Map.filter` | `[0, 1, 1] type or certificate check failed` | 戻り値の上限 `Map.size(r) <= Map.size(m)` を、`Map.fromList`・`List.filter`・`Map.toList` の上限と等式の連なりから導く |
| fn:1128 `Scope.checkEndpoint` | `[0, 40, 1] type or certificate check failed` | `inspectEndpoint` の結果から `CheckedEndpoint` の篩を導く |

Rust の採取資料はこれらの本体に論理の証明書を付けない（`logicCertificates` が空）。証明書を渡せば受理されるかは確かめていない。鍵の印を旧核の形に変えた写しでも 3 行の拒否は変わらなかったので、拒否の原因は原因 3 の鍵の印ではない。

## 止めた原因

### 原因 1: 組込みの名前 `Map.replaceValues`

Rust の `Map.map` の本体は非公開の組込み `Map.replaceValues`（`crates/benitoite/src/prelude/stdlib/Map.bnt`）を呼び、採取資料の入力と組込みの表もこの名前で書く。Lean の標準表は同じ組込みを内部名 `%Map.replaceValues`（`StandardMapReplaceValues`、旧核の p076）で持つ。正規名の準備の組込みの登録の照合（`CompletionAgreement.checkRegistration`）が、合成側にも仮定側の登録にもない名前として断る。Rust の試験の対応表（`prelude/tests.rs` の `MODEL_ONLY`）は、この差を「p076: StandardMapReplaceValues の内部名。Rust の宣言名は Map.replaceValues」と記録している。

採取資料の入力と組込みの表で、文字列 `"Map.replaceValues"` を `"%Map.replaceValues"` に置き換えた写し（下の「切り分けの写し」の probe）では、準備が成功した。置き換えた箇所は入力の 2 か所と表の 1 か所である。組込みの署名の照合も、この写しで通った。

直し方の候補は二つある。標準本体の採取の書き手（`tests/desugar_export/exchange.rs` の `export_standard_bodies`）で、標準表の内部名との対応に従って名前を写す案と、利用者の入力と共通の表の書き手（R50.08c の受け持ち）で写す案である。どちらも共有の書き手を変え、採取資料の SHA-256 が R50-L.06ad の記録から変わるので、並行する束の照合と合わせて取りまとめの判断を要する。

### 原因 2: 取得関数の実現の比較（取りまとめの通知した不具合）

取りまとめが束2 で見つけた共有の `Check.lean` の不具合に当たった。束6 の取得 9 行すべてが `accessor not realized` になる。

| 行 | 交換の構成子 | 準備の材料の構成子 |
|---|---|---|
| fn:1091 `Scope.CIDR.family` | `con:1090:0` の欄 0 | `Scope.CIDR` の欄 0 |
| fn:1092 `Scope.CIDR.network` | `con:1090:0` の欄 1 | `Scope.CIDR` の欄 1 |
| fn:1093 `Scope.CIDR.prefixLength` | `con:1090:0` の欄 2 | `Scope.CIDR` の欄 2 |
| fn:1104 `Scope.PortRange.minimum` | `con:1103:0` の欄 0 | `Scope.PortRange` の欄 0 |
| fn:1105 `Scope.PortRange.maximum` | `con:1103:0` の欄 1 | `Scope.PortRange` の欄 1 |
| fn:1107 `Scope.Endpoint.host` | `con:1106:0` の欄 0 | `Scope.Endpoint` の欄 0 |
| fn:1108 `Scope.Endpoint.port` | `con:1106:0` の欄 1 | `Scope.Endpoint` の欄 1 |
| fn:1110 `Scope.EndpointPattern.host` | `con:1109:0` の欄 0 | `Scope.EndpointPattern` の欄 0 |
| fn:1111 `Scope.EndpointPattern.ports` | `con:1109:0` の欄 1 | `Scope.EndpointPattern` の欄 1 |

準備の材料は 9 行とも取得関数を持ち、欄の番号は交換と一致する。違うのは構成子の名前だけで、材料は標準表の名前へ写した後の名前、`Check.lean` の `realized` は交換の写す前の名前で比べる。取りまとめの指示どおり、`Check.lean` と束のファイルの取得の行は直していない。

### 原因 3: 旧核の Map の 4 行の署名

採取した署名の鍵の型パラメータは、制約の印が `[true, true]`（等価と鍵）である。旧核の本体の `keyParam` は `TParam.keyC`（鍵だけ、`[false, true]`）である。署名の照合（`CompletionAgreement.checkFunction`）は型パラメータの宣言を等式で比べるので、4 行とも拒否される。採取資料の 4 行の表層と核の両方の署名で、最初の型パラメータの印だけを `[false, true]` に変えた写し（probe2）では、`Map.fold`・`Map.forEach` の照合が通った（`Map.map`・`Map.filter` は本体の受理を待つので、照合の列から除いて確かめた）。引数・戻り値・効果・範囲の欄には差がない。

この差を消すには、次のどれかが要る。いずれも束のファイルの外で、他の束と重なる。

- 旧核の Map の本体の `keyParam` を採取の署名（等価と鍵）にそろえる。`StandardCollectionBodies.lean`・`StandardModelCollectionBodies.lean`・`StandardOrdinaryCoreProgram.lean` などの `keyParam` は Set と共有であり、束3（L.06af）の Set の 4 行と同じ変更になる。型付けの証明の直しも伴う。
- 署名の照合で、組込みの署名と同じく鍵の印をそろえて比べる（`BuiltinAgreement.normKeys` の扱い）。判定の中身を変えるので、この単位の範囲の追加には入らない。

あわせて、`Map.map`・`Map.filter` は旧核の行であり、本体が証明書を待つ。共有の検査は `a core row is deferred` で、旧核の行を受理待ちにすることを断る。束のファイルの `#guard` は、`coreLinks` にある束の行がすべて `core` にあることを求める（束1 の形のまま）。照合の列から 2 行を外すと、その 2 行の照合を黙って落とすことになるので、外していない。この 2 行の扱い（照合だけを先に行う、証明書の接続まで束全体の受理を待つ、など）は `Check.lean` の変更を要し、取りまとめの判断を要する。

## 切り分けの写しでの結果

原因 1〜3 を除いた場合に束の他の行が実現・受理されるかを、次の切り分けで確かめた。いずれも採取資料の写しを手で変えたもので、束の検査の結果ではない。

| 写し | 採取資料からの変更 | SHA-256（入力・表） |
|---|---|---|
| probe | 入力と表の `"Map.replaceValues"` を `"%Map.replaceValues"` に置換（`sed`） | `34f06d86…e364`・`c64879b6…55e8` |
| probe2 | probe に加え、fn:187〜190 の表層と核の署名の最初の型パラメータの印を `[false, true]` に変更（Python） | `063cf9f5…5226`・`c64879b6…55e8` |

probe2 の切り分けの束は、行から取得 9 行を除き（原因 2）、`core` から受理を待つ `Map.map`・`Map.filter` を除いた（原因 3）。`deferred` は束のファイルの 3 行のままである。出力（改行を詰めた）を示す。

```text
probe: bundle 6 (probe): rows=61 selected=108 core=2 ns=87578074855
realized: functions=29 accessors=0 methods=16 implementations=16 parents=0
accepted: functions=26 accessors=0 methods=16 implementations=16 parents=0
rejected items: [(fn:187, [0, 0, 1] type or certificate check failed), (fn:188, [0, 1, 1] type or certificate check failed), (fn:1128, [0, 40, 1] type or certificate check failed)]
dependencies (bodies): [fn:651, …, fn:670, fn:1023, fn:1024, fn:1026, fn:1027, fn:1029, fn:1030, fn:1031, fn:1033, fn:1035, fn:1036, fn:1037, fn:1038, fn:1040, fn:1041, fn:1088, fn:1089, fn:1092, fn:1093, fn:1104, fn:1105, fn:1107, fn:1108, fn:1110, fn:1111, fn:1141, fn:688, impl:6575]
dependencies (core keys): [fn:160, fn:162, fn:164, fn:166, fn:227, fn:228]
agrees with the bundle file: true
without Show[Integer].show: rejected: ….EntryError.typing { path := [1, 3], reason := "implementation declaration or body is invalid", kind := ….rejected }
without fn:651 (called by atAtoms): rejected: ….EntryError.typing { path := [0, 10, 1, 0, 0, 0, 0], reason := "call signature is invalid", kind := ….rejected }
Map.fold as Map.forEach: rejected: standard function signature disagrees with its body: Map.forEach
negatives as expected: true
```

`dependencies (bodies)` の `fn:651, …, fn:670` は fn:651〜670 の 20 行である。本体を置いた束の外の依存 47 行（Trait の fn:651〜670 と `Show[String]`（af）、Scope の fn:1023〜1041・1088・1089（ak）と fn:1141（ae）、束6 の取得のうち切り分けで行から除いた 8 行）は、同じ入力で検査され、項目ごとの判定で拒否は束の 3 行だけだった。核の鍵で渡した依存 6 行（`List.map`・`List.filter`・`List.fold`・`List.forEach`・`Pair.first`・`Pair.second`）は署名の照合を通った。

負例の三つは、期待の理由を実行の前に台本へ書いた（束1・束5 の負例の理由と、実装の検査・呼び出しの推論・署名の照合の文言から選んだ）。束6 の実装は親辞書を持たないので、束5 と同じく、親辞書を除く負例の代わりに実装のメソッドの本体（fn:676）を除いた。核の鍵の取り違えには、引数の数の異なる `Map.fold`（3 引数）と `Map.forEach`（2 引数）の組を選んだ。

## 局所検査

`L` は `<repo>/formal` での `remote-lake.sh claude-r50`、`X` は `<repo>` での `remote-run.sh claude-r50` を表す。`T` は作業木の外の一時ディレクトリで、包みが別機の一時の置き場へ送る。既定のビルドと `lake env lean` には `-M 12288` が適用される。外側の時間は包みの記録（`run=…s`）である。

| コマンド | 終了と出力 |
|---|---|
| `X 'cargo test --offline --locked -p benitoite --test desugar_export exchange::export_standard_bodies -- --include-ignored --nocapture'` | 終了 0、`381 functions (including accessors), 349 builtin declarations, 84 implementations, {"accessor": 108, "inScope": 442, "outside": 2}`、`1 passed`、`run=2s` |
| `X 'cat <出力先>/standard-bodies-<名前>.json'`（3 ファイル） | 終了 0。SHA-256 は下表で、R50-L.06ad の記録と一致した |
| `L build Benitoite.Exchange.StandardBodyBundles.Bundle6` | 終了 0、`Build completed successfully (1060 jobs).`。`Bundle6.lean` の `#guard` 5 件が通った |
| `L env lean -M 12288 --run T/DiagBundle6.lean <採取の 3 ファイル>` | 終了 1、`prepared: unknown builtin: Map.replaceValues`（原因 1） |
| `L env lean -M 12288 --run T/DiagBundle6.lean <probe の 3 ファイル>` | 終了 0、`run=50s`。`items=67 rejected=3`（fn:187・188・1128）。旧核の 4 行の照合はすべて `standard function signature disagrees with its body` |
| `L env lean -M 12288 --run T/DiagBundle6.lean <probe2 の 3 ファイル>` | 終了 0、`run=80s`。項目の拒否は同じ 3 行。旧核の 4 行の照合は署名を通り、閉包に残る fn:187 の本体の拒否 `[0, 0, 1] type or certificate check failed` で止まった |
| `L env lean -M 12288 --run T/RunBundle6.lean bundle <採取の 3 ファイル>` | 終了 1、`check failed: unknown builtin: Map.replaceValues` |
| `L env lean -M 12288 --run T/RunBundle6.lean bundle <probe の 3 ファイル>` | 終了 1、`check failed: accessor not realized: fn:1091` |
| `L env lean -M 12288 --run T/RunBundle6.lean accessors <probe の 3 ファイル>` | 終了 1、`run=7s`。取得 9 行がそれぞれ `accessor not realized: <鍵>` |
| `L env lean -M 12288 --run T/AccessorDiag6.lean <probe の 3 ファイル>` | 終了 0、`run=1s`。原因 2 の表の構成子の名前 |
| `L env lean -M 12288 --run T/RunBundle6.lean probe <probe2 の 3 ファイル>` | 終了 0、`run=116s`。出力は「切り分けの写しでの結果」 |
| `L build`（既定） | 終了 0、`Build completed successfully (2596 jobs).`、`run=1s`。ログの `declaration uses 'sorry'` と `sorryAx` は 0 行 |
| `L env lean -M 12288 T/AxiomsAi.lean` | 終了 0。出力は「A-L」 |
| `git diff --check e4e2eaffd67b0c151f0f279c1be12b26c4eb685c` | 終了 0、出力なし |

| 採取資料 | バイト数 | SHA-256 |
|---|---:|---|
| `standard-bodies-input.json` | 1,308,018 | `1f1b2da059e46786132de1786f88a1125a707d9a9a42595fc57815e660ebfc06` |
| `standard-bodies-builtins.json` | 135,687 | `dfd0d35d6e6a721e1ef80057509dedbaf3cc0303fe8b49c0e8e7d2c2d19b7929` |
| `standard-bodies-operators.json` | 9,273 | `b43f977ba00ef607d0345ecbce05181c31376381b3fcff1232b43c48528d0918` |

Rust のファイルを変えていないので、clippy と統合試験は走らせていない（未実施）。指定の Rust 本体の追加行の検査は `grep` が終了 1、該当 0 行であった。

```sh
git diff e4e2eaffd67b0c151f0f279c1be12b26c4eb685c -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

作業末の work、sandbox の外の試験、全比較、独立レビューは取りまとめの担当であり、未実施である。最大常駐量は未取得（計画上の非採取）である。

### A-L

束6 で足した 4 定義の `#print axioms` の出力である。いずれも公理に依存せず、`sorryAx` は 0 件である。共有の検査の定義の公理は R50-L.06ad の記録のとおりで、この単位では変えていない。

```text
'Benitoite.Exchange.StandardBodyBundles.Bundle6.rows' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle6.core' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle6.deferred' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle6.bundle' does not depend on any axioms
```

### 試験の作成時の関門

恒久の試験は加えていない。Lean の `#guard` は束のファイルの行の数え方と核の鍵の存在を確かめる定数の検査で、採取資料を読まない。束の検査は採取資料を読むので、既定のビルドに入れず、一時の台本から公開の関数を呼ぶ。

| 問い | 答え |
|---|---|
| 守る契約 | 束の各行が、Rust の採取した本体のまま正規名の実入口の被検査の材料に入り、旧核の行の署名が核の本体と一致する。受理を待つ行の集合が変わらない |
| 捕まえる退行 | 本体が信頼欄へ移る、実装のメソッドが落ちる、依存の本体が欠けたまま受理される、旧核の鍵を取り違える、採取の鍵と表示名がずれる、受理を待つ行が増える |
| 既存の試験との違い | 束1・束5 と同じ共有の検査を、束6 の行（旧核の Map の 4 行、標準表に載る Scope の data の取得、親辞書の無い実装）に適用する |
| 試験専用の差し込み口 | 不要。`Check.lean` の公開の関数だけを使う |

## 編集の範囲の追加

`formal/Benitoite.lean` の import 1 行（手引きの指定どおり）。ほかに範囲を広げたファイルはない。

## 計画からのずれと申し送り

- 束6 の完了には、取りまとめの判断が三つ要る。原因 1 の名前の写しをどの書き手で行うか、原因 3 の鍵の印を旧核と照合のどちらでそろえるか（束3 の Set の 4 行と同じ判断）、受理を待つ旧核の行（`Map.map`・`Map.filter`）を共有の検査でどう扱うかである。原因 2 は束2 の担当が直す `Check.lean` の取り込みを待つ。
- 判断の後に確かめ直す手順は、採取資料を作り直し、`RunBundle6.lean bundle` を採取の 3 ファイルで走らせることである。終了 0 で `agrees with the bundle file: true` を確かめ、負例の三つ（台本の probe の負例と同じ組）を束6 そのものに対して走らせる。
- 受理を待つ 3 行は、証明書の照会と応答を実入口に接続する単位（R50-L.07a・L.07b、R50.09）で受理を確かめ直す。R50-L.06ak の完了条件「全束の和で対象内の未受理0」に対して、束6 の 3 行は束1 の 4 行と同じ扱いになる。
- 束6 の閉包は、他の束が受け持つ 39 行の本体（Trait の fn:651〜670 と `Show[String]`、Scope の fn:1023〜1041・1088・1089・1141）を同じ入力で検査し、切り分けの写しで拒否は無かった。これらの束の受理を保証するものではないが、各束の担当への参考として記す。
- 束5（L.06ah）の結果は、束5 の閉包の中で束6 の `Result.map`・`Result.mapError` が受理されたと記録している。この単位の切り分けでも 2 行は受理された。
- `Benitoite.lean` の import は `Bundle1` の直後に足した。並行する束も同じ位置に 1 行ずつ足すので、取り込みのときに import の行が衝突する。順序は束の番号順にそろえればよい。

<details>
<summary>RunBundle6.lean</summary>

```lean
import Benitoite.Exchange.StandardBodyBundles.Bundle6

open Benitoite.Exchange.StandardBodyBundles

def expectReject (label : String) (r : Except String Unit) (reason : String) : IO Bool := do
  match r with
  | .ok _ => IO.println s!"{label}: accepted (expected a rejection)"; return false
  | .error e =>
    IO.println s!"{label}: rejected: {e}"
    return (e.splitOn reason).length > 1

def counts (c : Counts) : String :=
  s!"functions={c.functions} accessors={c.accessors} methods={c.methods} implementations={c.implementations} parents={c.parents}"

/-- 束を検査して結果を表示する。`probe` は切り分けの束（旧核の行の一部を除く）であることの印。 -/
def run (label : String) (b : Bundle) (m : Material) : IO Bool := do
  let start ← IO.monoNanosNow
  match check b m with
  | .error e => IO.println s!"{label}: check failed: {e}"; return false
  | .ok s =>
    let stop ← IO.monoNanosNow
    IO.println s!"{label}: bundle {b.name}: rows={b.rows.length} selected={s.selected} core={s.core} ns={stop - start}"
    IO.println s!"realized: {counts s.realized}"
    IO.println s!"accepted: {counts s.accepted}"
    IO.println s!"rejected items: {s.rejected}"
    IO.println s!"dependencies (bodies): {s.dependencies}"
    IO.println s!"dependencies (core keys): {s.coreDependencies}"
    IO.println s!"agrees with the bundle file: {s.agrees b}"
    return s.agrees b

def main (args : List String) : IO UInt32 := do
  let [mode, input, builtins, operators] := args | throw (IO.userError "expected a mode and three files")
  let m ← load input builtins operators
  if mode == "bundle" then
    let ok ← run "bundle" Bundle6.bundle m
    return if ok then 0 else 1
  if mode == "accessors" then
    -- 切り分け: 取得の行を一行ずつの束にして、実現の確認の結果を見る。
    let mut ok := true
    for r in Bundle6.rows.filter (·.kind == .accessor) do
      let one := Bundle.mk s!"6 ({r.key})" [r] [] 0 []
      ok := (← run s!"accessor {r.key} {r.label}" one m) && ok
    return if ok then 0 else 1
  -- 切り分け: 取得の行を除き、受理待ちの旧核の行（Map.map・Map.filter）を照合の列から除いた束。
  let probeCore := Bundle6.core.filter fun (k, _) => !Bundle6.deferred.contains k
  let probeRows := Bundle6.rows.filter (·.kind != .accessor)
  let b : Bundle := Bundle.mk "6 (probe)" probeRows probeCore 0 Bundle6.deferred
  let ok ← run "probe" b m
  -- 負例の期待の理由は、束1・束5 の負例と、実装の検査・呼び出しの推論・署名の照合の文言から実行の前に選んだ。
  let n1 ← expectReject "without Show[Integer].show" (negative b m (drop := ["fn:676"]))
    "implementation declaration or body is invalid"
  let n2 ← expectReject "without fn:651 (called by atAtoms)" (negative b m (drop := ["fn:651"])) "call signature is invalid"
  let n3 ← expectReject "Map.fold as Map.forEach" (swappedCore b m "fn:189" "Map.forEach")
    "standard function signature disagrees with its body: Map.forEach"
  IO.println s!"negatives as expected: {n1 && n2 && n3}"
  return if ok && n1 && n2 && n3 then 0 else 1
```

</details>

<details>
<summary>DiagBundle6.lean</summary>

```lean
import Benitoite.Exchange.StandardBodyBundles.Bundle6

open Benitoite.Exchange.StandardBodyBundles

def main (args : List String) : IO UInt32 := do
  let [input, builtins, operators] := args | throw (IO.userError "expected three files")
  let m ← load input builtins operators
  let b := Bundle6.bundle
  let ix ← IO.ofExcept m.index
  let sel ← IO.ofExcept (closure ix (b.rows.map (·.key)))
  IO.println s!"bodies={sel.bodies.length} {sel.bodies}"
  IO.println s!"core={sel.core}"
  let entries ← IO.ofExcept (coreEntries m ix coreLinks sel.core)
  let input ← IO.ofExcept (selectInput m ix sel.bodies)
  match prepared m input entries with
  | .ok _ => IO.println "prepared: ok"
  | .error e => IO.println s!"prepared: {e}"
  let rs ← IO.ofExcept (itemResults m input entries)
  for (n, r) in rs do
    IO.println s!"{n}: {r.getD "ok"}"
  IO.println s!"items={rs.length} rejected={(rs.filter (·.2.isSome)).length}"
  -- 旧核の束の行を核の鍵で渡す照合を、行ごとに確かめる。
  let acc ← IO.ofExcept (acceptedSelection b ix)
  let accEntries ← IO.ofExcept (coreEntries m ix coreLinks acc.core)
  for (k, body) in b.core do
    let own ← IO.ofExcept (coreEntries m ix [(k, body)] [k])
    let rest := acc.bodies.filter (· != k)
    match accept m (← IO.ofExcept (selectInput m ix rest)) (accEntries ++ own) with
    | .ok _ => IO.println s!"collate {k} as {body}: ok"
    | .error e => IO.println s!"collate {k} as {body}: {e}"
  return 0
```

</details>

<details>
<summary>AccessorDiag6.lean</summary>

```lean
import Benitoite.Exchange.StandardBodyBundles.Bundle6

open Lean Benitoite.Exchange Benitoite.Exchange.CheckInput Benitoite.Exchange.StandardBodyBundles
open Benitoite.Release.Refinement.Surface.CheckTables (lookup)

def main (args : List String) : IO UInt32 := do
  let [input, builtins, operators] := args | throw (IO.userError "expected three files")
  let m ← load input builtins operators
  let ix ← IO.ofExcept m.index
  let keys := (Bundle6.rows.filter (·.kind == .accessor)).map (·.key)
  let sel ← IO.ofExcept (closure ix keys)
  let inp ← IO.ofExcept (selectInput m ix sel.bodies)
  let (i, _, _) ← IO.ofExcept (readMaterial m inp)
  let mat ← IO.ofExcept (prepared m inp)
  for k in keys do
    let some d := i.definitions.find? fun d => ((splitName d.name).toOption.map Prod.snd) == some k | IO.println s!"{k}: missing"
    match d.scope with
    | .accessor _ con idx _ _ =>
      IO.println s!"{k}: exchange constructor={con} field={idx}; materials={(lookup mat.accessors k).map fun (c, j) => s!"{c} {j}"}"
    | _ => IO.println s!"{k}: not an accessor"
  return 0
```

</details>

<details>
<summary>AxiomsAi.lean</summary>

```lean
import Benitoite.Exchange.StandardBodyBundles.Bundle6

open Benitoite.Exchange.StandardBodyBundles
#print axioms Bundle6.rows
#print axioms Bundle6.core
#print axioms Bundle6.deferred
#print axioms Bundle6.bundle
```

</details>

<details>
<summary>切り分けの写しの作り方</summary>

probe は採取の入力と表の各ファイルに `sed 's/"Map\.replaceValues"/"%Map.replaceValues"/g'` を施した。演算子の列は採取のままである。probe2 は probe の入力に次の Python（`python3 -I`）を施した。

```python
import json, re, sys
d = json.load(open(sys.argv[1]))
for x in d['definitions']:
    if re.search(r'\((fn:18[789]|fn:190)\)$', x['name']):
        for side in ('surface', 'core'):
            x['scope']['inScope'][side]['header']['tparams'][0] = [False, True]
json.dump(d, open(sys.argv[2], 'w'))
```

</details>
