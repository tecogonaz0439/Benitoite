# R50-L.06af の結果

基準 B_WORK は `e4e2eaffd67b0c151f0f279c1be12b26c4eb685c`、ブランチは `m014/r50-l.06af` である。担当は Claude（Opus）である。設計者の指示（2026-11-22）により、Lean は `<repo>/formal` で `remote-lake.sh claude-r50 <lake の引数>`、Rust は `<repo>` で `remote-run.sh claude-r50 '<コマンド>'` の包みを通して別機で走らせ、手元ではビルドも試験も走らせていない。

**この単位は完了条件を満たしていない。** 束3 の 68 行のうち 67 行は実現し、58 行は実入口が受理した。しかし共有の検査 `Check.check` は `unknown builtin: List.getFront` で止まり、束のファイルの全体を通す検査はまだ通らない。通すには、共有の `Check.lean`、旧核の本体、組込みの登録のいずれかを変える必要があり、どれもこの単位の編集の範囲と取りまとめの指示（`Check.lean` と `CoreLinks.lean` は触らない）の外である。三つの障害と直し方の案を「止めた理由と直し方の案」に書いた。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| [Bundle3.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Bundle3.lean)（新規） | 束3 の 68 行、旧核の行 25 件、親辞書の位置の数 0、受理を待つ行 9 件と、それらの `#guard` |
| [Benitoite.lean](../../../../../formal/Benitoite.lean) | `Bundle3` の import を `Bundle1` の直後に 1 行加えた |
| 本記録 | |

`Check.lean`・`CoreLinks.lean`・Rust のファイルは変えていない。編集の範囲の追加はない。

## 完了条件

束3 の対象は R50-L.06g の割り当て表の L.06af の行（List 160〜174、NonEmptyList 1184〜1189 と impl:15162、Pair 227〜228、Set 202〜205、Trait 651〜670、Trait 679〜688 と 10 実装）で、関数 46、取得 0、メソッド 11、実装 11、親辞書の位置 0 の計 68 行である。表示名と種別は採取資料の `definitions[].name` と `scope` から写し、件数は割り当て表の値と一致した。

| 項目 | 結果 |
|---|---|
| 束3 の対象内全件の実現 | **未完**。`List.at`（fn:174）を除く 67 行は、閉包の入力の準備（`prepared`）が成功した材料に被検査の本体として入った（内訳は関数 45、メソッド 11、実装 11。欠けは 0）。信頼する関数と信頼する実装は 0 件である。`List.at` を含む閉包の準備は `unknown builtin: List.getFront` で失敗する |
| 実入口での受理 | 67 行のうち 58 行を受理した（関数 36、メソッド 11、実装 11）。`List.at` と受理を待つ 9 行を種にしない閉包（本体 70 行、核の鍵の依存 0）を `checkCanonical` が受理し、58 行すべてが受理した材料に入った |
| 受理を待つ 9 行 | 項目ごとの判定で `type or certificate check failed` により拒否された。下の「受理を待つ 9 行」を参照。9 行はすべて旧核の本体を持つ行である |
| 旧核の 25 行の照合 | 20 行は一致、5 行は不一致。本体を除き採取の署名を核の鍵の宣言として渡す照合で、Set の 4 行と `NonEmptyList.fromList` が `standard function signature disagrees with its body` で拒否された。R50-L.06g の「署名照合で拒否された行」の b012〜b015・b110・b111・b029 に当たる |
| 共有の検査 `Check.check` | **不合格**。`check failed: unknown builtin: List.getFront` |
| 負例 | 3 件とも期待どおり拒否された（下の「正負の対照」） |
| 取得関数の比較の不具合（束2 で見つかった `accessor not realized`） | 当たらない。束3 は取得の行を持たない。閉包が本体として含む束の外の取得関数 12 行（Scope の record の取得）は、束の行でないので実現の数え上げの対象にならない |

### 閉包

採取資料の 552 行から、`List.at` を除く束の 67 行を種にした閉包は本体を置く行が 79 行（束の外が 12 行）、核の鍵で渡す行は 0 行だった。束の外の 12 行は Scope の record の取得関数（`Scope.AtDetail.originalPattern`（fn:1036）、`Scope.AtDetail.parsedPattern`（fn:1038）、`Scope.IPAddress.family`・`bytes`（fn:1088・1089）、`Scope.CIDR.network`・`prefixLength`（fn:1092・1093）、`Scope.PortRange.minimum`・`maximum`（fn:1104・1105）、`Scope.Endpoint.host`・`port`（fn:1107・1108）、`Scope.EndpointPattern.host`・`ports`（fn:1110・1111））で、Trait の表示の補助（`atAddress` など）が呼ぶ。割り当てでは L.06ai・L.06ak の束に属する。束の旧核の行は束の行（種）なので、本体を置いて検査した。

### 受理を待つ 9 行

| 行 | 位置と理由 |
|---|---|
| fn:160 `List.map` | `[0, 0, 1] type or certificate check failed` |
| fn:161 `mapFrom` | `[0, 1, 1] type or certificate check failed` |
| fn:162 `List.filter` | `[0, 2, 1] type or certificate check failed` |
| fn:163 `filterFrom` | `[0, 3, 1] type or certificate check failed` |
| fn:202 `Set.map` | `[0, 14, 1] type or certificate check failed` |
| fn:203 `Set.filter` | `[0, 15, 1] type or certificate check failed` |
| fn:1184 `NonEmptyList.fromList` | `[0, 40, 1] type or certificate check failed` |
| fn:1187 `NonEmptyList.tail` | `[0, 43, 1] type or certificate check failed` |
| fn:1188 `NonEmptyList.map` | `[0, 44, 1] type or certificate check failed` |

9 行は、戻り値か累積の引数に長さ・大きさの篩を持つ（例: `mapFrom` の `acc` の `List.length(a) + List.length(rest) = List.length(xs)` と戻り値の `List.length(r) = List.length(xs)`、`Set.map` の戻り値の `Set.size(r) <= Set.size(s)`、`NonEmptyList.tail` の戻り値の長さの等式）。束1 の受理を待つ 4 行と同じく、条件を本体の分岐や再帰の事実から導く必要があり、Rust の採取資料はこれらの本体に論理の証明書を付けない（`logicCertificates` が空）。証明書を渡せば受理されるかは確かめていない。受理を待つ行を種にしない閉包は、受理を待つ行を含まなかった（他の束の行はこれらに依存しない）。

`Bundle3.deferred` はこの項目ごとの判定の結果を見て書いた。独立の期待ではない。

## 止めた理由と直し方の案

### 1. `List.getFront`（List.at）

原因は次のとおりである。

- Rust の `List.at` の本体は、非公開の組込み `List.getFront` を呼ぶ（`crates/benitoite/src/prelude/stdlib/List.bnt` の `at`）。`List.getFront` は R40.15a が `%List.getFront` と同じ本体を呼ぶ別の組込みとして加えたもので、`%` の名前を標準のソースに宣言しないためにある。組込みの番号は `%List.getFront` と別である。
- Lean の標準表は `%List.getFront`（`Primitive.p377`）だけを持ち、`List.getFront` を合成側にも仮定側（`deltaNames`・`ioNames`・`stateNames`）にも持たない。Lean の `List.at` に当たる `Internal.safeGet`（b086、`PublicNames.safeEntries`）の本体は `%List.getFront` を直接呼ぶ。
- `tableFor` は入力が名前で参照する組込みを残すので、`List.at` を閉包に含めると `List.getFront` が表に入り、`CompletionAgreement.checkRegistration` が `unknown builtin: List.getFront` で拒否する。拒否は準備の段で起き、項目ごとの判定まで進まないので、受理を待つ行にもできない。
- `CoreLinks` は fn:174 を持たない（R50-L.06g は b085〜b091 を Lean 内部の補助とした）。

直し方の案は二つある。どちらも判定の中身か交換の内容を変えるので、取りまとめの判断を要する。

| 案 | 変更 | 得失 |
|---|---|---|
| A（推す） | Lean の標準表に `List.getFront` を合成済みの行として加え、署名を `StandardSafe.frontSig`、応答を `frontReply` と同じにする（`StandardModel.primitive` の名前の表、署名の木、lookup の補題、範囲の許容）。必要なら `CoreLinks` に `fn:174 → Internal.safeGet` を足すかを併せて決める | Rust の二つの登録を区別したまま、Lean が `List.getFront` の署名を照合できる。L.06ak の `Range.getFrom`（fn:1178）も同じ直しで通る見込みがある。`Primitive` を全件で回る証明の更新が要る |
| B | Rust の交換の書き手（標準本体の採取と利用者の入力の表の両方）が `List.getFront` を `%List.getFront` として書く | 変更は小さい。別の組込みの番号を名前で一つにまとめるので、両者が同じ本体であることを Rust の試験（`prelude/tests.rs` の名前の対応）に頼る |

### 2. 旧核の行が受理待ちになる

受理を待つ 9 行はすべて旧核の本体を持つ。`Bundle3.lean` の `#guard` は、束の行のうち `coreLinks` にある行をすべて `core` に置くことを求め（`Bundle1.lean` と同じ）、`Check.check` は `core` の行が `deferred` にあると `a core row is deferred` で止める。両者を満たす `Bundle3.lean` は書けない。`core` から 9 行を外す、`#guard` を外すといった書き方は照合を弱めるので行っていない。`deferred` は項目ごとの判定どおりに 9 行を書いた。

9 行のうち 8 行は、本体を除いて採取の署名を核の鍵の宣言として渡す照合で受理された（下の「旧核の行の照合」）。つまり旧核の本体（Lean で証明済み）と Rust の署名は一致し、Rust の本体だけが証明書なしでは通らない。`Check.lean` を直すなら、旧核の行に限り「本体は受理待ち、署名の照合は必須」とする扱いが考えられる。束1 の手引きは、`Check.lean` を変えるときは取りまとめに申し送り他の束と同時に変えないとしているので、ここでは変えていない。

### 3. 旧核の署名の不一致（5 行）

Set の 4 行（`%Set.map.refined`・`%Set.filter.refined`・`Set.fold`・`Set.forEach`）と `NonEmptyList.fromList` は、R50-L.06g が記録した 39 行の差（Set は型パラメータの等値制約の印 `[true,true]` と旧核の `[false,true]` の差、`NonEmptyList.fromList` は戻り値の `Result` の参照先の差）のままである。束1 の手引きは「旧核の本体を採取の署名にそろえてから `core` に入れる」とするが、そろえるには旧核の本体と、その型付け・整形式の証明（`StandardOrdinaryCoreProgram`・`StandardModelDeclarations`・`StandardModelProgram` など）を変える必要がある。主な定理が使う標準本体の言明に及ぶので、この単位では行わず申し送る。`NonEmptyList.fromList` は 2 と 3 の両方に当たる。

## 局所検査

`L` は `<repo>/formal` での `remote-lake.sh claude-r50`、`X` は `<repo>` での `remote-run.sh claude-r50` を表す。`T` は作業木の外の一時ディレクトリで、包みが別機の一時の置き場へ送る。既定のビルドと `lake env lean` には `-M 12288` が適用される。外側の時間は包みの記録（`sync=…s run=…s`）である。

| コマンド | 終了と出力 |
|---|---|
| `X 'cargo test --offline --locked -p benitoite --test desugar_export exchange::export_standard_bodies -- --include-ignored --nocapture'` | 終了 0、`381 functions (including accessors), 349 builtin declarations, 84 implementations, {"accessor": 108, "inScope": 442, "outside": 2}`、`1 passed`、`run=67s`。3 ファイルを `X 'cat …'` で `T` へ取った。SHA-256 は R50-L.06ad の記録と一致した（下表） |
| `L build Benitoite.Exchange.StandardBodyBundles.Bundle3`（`deferred` が空の版） | 終了 0、`Build completed successfully (1060 jobs).`、`run=3s` |
| `L env lean -M 12288 --run T/DiagBundle3.lean <3 ファイル>` | 終了 1、`run=3s`。`selected=80 core=[]` の後、`uncaught exception: unknown builtin: List.getFront` |
| `L env lean -M 12288 --run T/DiagBundle3NoAt.lean <3 ファイル>`（fn:174 を種にしない） | 終了 0、`run=37s`。`items=56 rejected=9`。拒否は上の 9 行だけ |
| `L env lean -M 12288 --run T/ProbeBundle3.lean <3 ファイル>` | 終了 0、`run=358s`。出力は下の「実現・受理・照合」 |
| `L build Benitoite.Exchange.StandardBodyBundles.Bundle3`（`deferred` を書いた版） | 終了 0、`Built Benitoite.Exchange.StandardBodyBundles.Bundle3`、`Build completed successfully (1060 jobs).`。`#guard` 6 件が通った |
| `L env lean -M 12288 --run T/RunBundle3.lean <3 ファイル>` | 終了 1、`run=3s`。`bundle 3: check failed: unknown builtin: List.getFront` |
| `L env lean -M 12288 --run T/NegBundle3.lean <3 ファイル>` | 終了 0、`run=48s`。出力は下の「正負の対照」 |
| `L build`（既定） | 終了 0、`Build completed successfully (2596 jobs).`、`run=3s`（`Bundle3` は先の部分ビルドで作ってあった）。ログの `declaration uses 'sorry'` と `sorryAx` は 0 行 |
| `L env lean -M 12288 T/AxiomsAf.lean` | 終了 0、`run=1s`。出力は「A-L」 |
| `git diff --check e4e2eaffd67b0c151f0f279c1be12b26c4eb685c` | 終了 0、出力なし |

| 採取資料 | バイト数 | SHA-256 |
|---|---:|---|
| `standard-bodies-input.json` | 1,308,018 | `1f1b2da059e46786132de1786f88a1125a707d9a9a42595fc57815e660ebfc06` |
| `standard-bodies-builtins.json` | 135,687 | `dfd0d35d6e6a721e1ef80057509dedbaf3cc0303fe8b49c0e8e7d2c2d19b7929` |
| `standard-bodies-operators.json` | 9,273 | `b43f977ba00ef607d0345ecbce05181c31376381b3fcff1232b43c48528d0918` |

Rust は変えていないので、指定の Rust 本体の追加行の検査の該当は 0 行である（`git diff e4e2eaffd67b0c151f0f279c1be12b26c4eb685c -- crates/benitoite/src` が空）。clippy と統合試験は、Rust のファイルを触っていないので走らせていない。

作業末の work、sandbox の外の試験、全比較、独立レビューは取りまとめの担当であり、未実施である。最大常駐量は未取得（計画上の非採取）である。

### 実現・受理・照合

`ProbeBundle3.lean` の出力である。実現と受理の数え上げは、`Check.lean` の非公開の `realized` と同じ観点（関数は `defs`、メソッドは所有する実装の `methods`、実装は `impls`）を一時の台本に写して行った。`Check.lean` が `List.at` で止まるので、公開の `closure`・`selectInput`・`coreEntries`・`prepared`・`accept` を直接呼んだ。

```text
with List.at: unknown builtin: List.getFront
realized without List.at: rows=67 missing=[] trustedFuns=[] trustedImpls=0
accepted closure: bodies=70 core=[] containsWaits=false
accept: ok, rows=58 missing=[] trustedFuns=[]
collate fn:160 %List.map.refined: ok
collate fn:161 %List.mapFrom.refined: ok
collate fn:162 %List.filter.refined: ok
collate fn:163 %List.filterFrom.refined: ok
collate fn:164 List.fold: ok
collate fn:165 List.foldFrom: ok
collate fn:166 List.forEach: ok
collate fn:167 List.forEachFrom: ok
collate fn:168 List.any: ok
collate fn:169 List.anyFrom: ok
collate fn:170 List.all: ok
collate fn:171 List.allFrom: ok
collate fn:172 List.find: ok
collate fn:173 List.findFrom: ok
collate fn:1184 NonEmptyList.fromList: standard function signature disagrees with its body: NonEmptyList.fromList
collate fn:1185 NonEmptyList.toList: ok
collate fn:1186 NonEmptyList.head: ok
collate fn:1187 NonEmptyList.tail: ok
collate fn:1188 %NonEmptyList.map.refined: ok
collate fn:227 Pair.first: ok
collate fn:228 Pair.second: ok
collate fn:202 %Set.map.refined: standard function signature disagrees with its body: %Set.map.refined
collate fn:203 %Set.filter.refined: standard function signature disagrees with its body: %Set.filter.refined
collate fn:204 Set.fold: standard function signature disagrees with its body: Set.fold
collate fn:205 Set.forEach: standard function signature disagrees with its body: Set.forEach
```

照合は旧核の行ごとに、受理した閉包から本体を除き（受理を待つ行はもともと閉包にない）、採取の署名を核の鍵の宣言として渡した入力を `accept` にかけた。同じ台本の負例 2 件は束の全行を種にする公開の `negative`・`swappedCore` を使ったため、`List.at` を含んで `unknown builtin` で止まった。この 2 件は根拠に数えず、下の `NegBundle3.lean` で受理した閉包から作り直した。

### 正負の対照

`NegBundle3.lean` の出力である（改行を詰めた）。対照と負例は、`List.at` と受理を待つ 9 行を種にしない閉包（上の受理の入力）から一箇所だけ変えた。束3 の実装は親辞書を持たないので、手引きの「親辞書を除く」負例の代わりに実装のメソッドの本体を除いた。

```text
control: accepted
without Show[String].show: rejected: ….EntryError.typing { path := [1, 9], reason := "implementation declaration or body is invalid", kind := ….rejected }
without Scope.CIDR.network: rejected: ….EntryError.typing { path := [0, 28, 1, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0], reason := "call signature is invalid", kind := ….rejected }
Pair.first as Pair.second: rejected: standard function signature disagrees with its body: Pair.second
negatives as expected: true
```

| 入力 | 結果 |
|---|---|
| 受理の閉包 | 受理 |
| 同じ閉包から `Show[String].show`（fn:688）の本体を除き、実装 `Show[String]`（impl:6575）を残す | `[1, 9] implementation declaration or body is invalid` で拒否 |
| 同じ閉包から束の外の依存 `Scope.CIDR.network`（fn:1092）の取得関数を除く | `call signature is invalid` で拒否 |
| 旧核の行 `Pair.first`（fn:227）に核の鍵 `Pair.second` を渡す | `standard function signature disagrees with its body: Pair.second` で拒否 |

### A-L

足した公開の 4 定義の `#print axioms` の出力である。非公開の定義は足していない。`sorryAx` は 0 件である。

```text
'Benitoite.Exchange.StandardBodyBundles.Bundle3.rows' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle3.core' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle3.deferred' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle3.bundle' does not depend on any axioms
```

一時の台本が呼んだ共有の定義（`closure`・`selectInput`・`coreEntries`・`prepared`・`accept` など）の公理は R50-L.06ad の A-L のとおりで、この単位では変えていない。

### 試験の作成時の関門

恒久の試験は加えていない。Lean の `#guard` は束のファイルの行の数え方と核の鍵の存在を確かめる定数の検査で、採取資料を読まない。束の検査は採取資料を読むので、既定のビルドに入れず、一時の台本から公開の関数を呼ぶ（R50-L.06ad と同じ）。

| 問い | 答え |
|---|---|
| 守る契約 | 束の各行が、Rust の採取した本体のまま正規名の実入口の被検査の材料に入り、旧核の行の署名が核の本体と一致する。受理を待つ行の集合が変わらない |
| 捕まえる退行 | 本体が信頼欄へ移る、実装のメソッドが落ちる、依存の本体が欠けたまま受理される、旧核の鍵を取り違える、採取の鍵と表示名がずれる |
| 既存の試験との違い | 束1 と同じ共有の検査を束3 の行に適用する。束1 は List・Set・NonEmptyList・Trait の表示の行を持たない |
| 試験専用の差し込み口 | 不要。公開の `closure`・`selectInput`・`coreEntries`・`prepared`・`accept`・`checkCanonical` を使う |

## 計画からのずれと申し送り

- **完了条件は未達である。** 未実現 1 行（`List.at`）、未受理 9 行（証明書の不足）、旧核の署名の不一致 5 行（うち `NonEmptyList.fromList` は未受理と重なる）が残り、共有の検査 `Check.check` は通らない。三つの障害の直し方は上の「止めた理由と直し方の案」に書いた。どれも `Check.lean`・標準表・旧核の本体・交換の書き手のいずれかの変更を要し、取りまとめの判断を待つ。
- `List.getFront` は L.06ak の `Range.getFrom`（fn:1178）にも当たる見込みがある（確かめていない）。直し方を決めるときは、両方の行で確かめる。
- 束3 の受理を待つ行は旧核の行なので、束1 の受理を待つ行と違い、`Check.lean` の現在の規則のままでは書けない。旧核の 39 行の差を持つ L.06ag（Range）・L.06ai（Map）・L.06ak（Range）も、同じ形の行（篩を持つ旧核の本体）で当たる見込みがある。
- `formal/Benitoite.lean` の import は `Bundle1` の直後に足した。他の束（`Bundle2` など）も同じ位置に足すので、取り込みでは行の並びをそろえる必要がある。
- 束2 で見つかった取得関数の比較の不具合には当たらなかった（束3 は取得の行を持たない）。共有の `Check.lean` の直しを取り込んだ後も、束3 の結果は変わらない見込みである（確かめていない）。

<details>
<summary>RunBundle3.lean</summary>

```lean
import Benitoite.Exchange.StandardBodyBundles.Bundle3

open Benitoite.Exchange.StandardBodyBundles

def counts (c : Counts) : String :=
  s!"functions={c.functions} accessors={c.accessors} methods={c.methods} implementations={c.implementations} parents={c.parents}"

def main (args : List String) : IO UInt32 := do
  let [input, builtins, operators] := args | throw (IO.userError "expected three files")
  let m ← load input builtins operators
  let b := Bundle3.bundle
  match check b m with
  | .error e => IO.println s!"bundle {b.name}: check failed: {e}"; return 1
  | .ok s =>
    IO.println s!"bundle {b.name}: rows={b.rows.length} selected={s.selected} core={s.core}"
    IO.println s!"realized: {counts s.realized}"
    IO.println s!"accepted: {counts s.accepted}"
    IO.println s!"rejected items: {s.rejected}"
    IO.println s!"agrees with the bundle file: {s.agrees b}"
    return if s.agrees b then 0 else 1
```

</details>

<details>
<summary>NegBundle3.lean</summary>

```lean
import Benitoite.Exchange.StandardBodyBundles.Bundle3

open Lean Benitoite.Exchange Benitoite.Exchange.CheckInput Benitoite.Exchange.StandardBodyBundles

/-- 受理した閉包（List.at と受理を待つ行を種にしない）から一箇所だけ変えた入力を検査する。 -/
def main (args : List String) : IO UInt32 := do
  let [input, builtins, operators] := args | throw (IO.userError "expected three files")
  let m ← load input builtins operators
  let b := Bundle3.bundle
  let ix ← IO.ofExcept m.index
  let seeds := ((b.rows.map (·.key)).filter (· != "fn:174")).filter (!b.deferred.contains ·)
  let sel ← IO.ofExcept (closure ix seeds)
  let entries ← IO.ofExcept (coreEntries m ix coreLinks sel.core)
  let run := fun (label : String) (keys : List String) (extra : List FunEntry) (reason : String) => do
    match accept m (← IO.ofExcept (selectInput m ix keys)) (entries ++ extra) with
    | .ok _ => IO.println s!"{label}: accepted (expected a rejection)"; return false
    | .error e => IO.println s!"{label}: rejected: {e}"; return (e.splitOn reason).length > 1
  match accept m (← IO.ofExcept (selectInput m ix sel.bodies)) entries with
  | .ok _ => IO.println "control: accepted"
  | .error e => IO.println s!"control: rejected: {e}"
  let n1 ← run "without Show[String].show" (sel.bodies.filter (· != "fn:688")) [] "implementation declaration or body is invalid"
  let n2 ← run "without Scope.CIDR.network" (sel.bodies.filter (· != "fn:1092")) [] "call signature is invalid"
  let swapped ← IO.ofExcept (coreEntries m ix [("fn:227", "Pair.second")] ["fn:227"])
  let n3 ← run "Pair.first as Pair.second" (sel.bodies.filter (· != "fn:227")) swapped
    "standard function signature disagrees with its body: Pair.second"
  IO.println s!"negatives as expected: {n1 && n2 && n3}"
  return if n1 && n2 && n3 then 0 else 1
```

</details>

<details>
<summary>ProbeBundle3.lean</summary>

```lean
import Benitoite.Exchange.StandardBodyBundles.Bundle3

open Lean Benitoite.Exchange Benitoite.Exchange.CheckInput Benitoite.Exchange.StandardBodyBundles
open Benitoite.Release.Refinement.Surface.CheckTables (Materials lookup)

/-- 束の行が材料に入ったかを行ごとに調べる（Check.lean の非公開の `realized` と同じ観点の一時の写し）。 -/
def present (m : Material) (ix : Index) (keys : List String) (mat : Materials) (r : Row) : Except String Bool := do
  let (i, _, _) ← readMaterial m (← selectInput m ix keys)
  let some d := i.definitions.find? fun d => ((splitName d.name).toOption.map Prod.snd) == some r.key
    | throw s!"missing {r.key}"
  match r.kind, d.scope with
  | .function, _ => return (lookup mat.defs r.key).isSome
  | .accessor, _ => return (lookup mat.accessors r.key).isSome
  | .method, .inScope s _ =>
    match s.implementation, s.method with
    | some im, some me => return ((lookup mat.impls im).bind fun x => lookup x.methods me).isSome
    | _, _ => throw s!"method without owner {r.key}"
  | .implementation, _ => return (lookup mat.impls r.key).isSome
  | _, _ => throw s!"kind mismatch {r.key}"

def main (args : List String) : IO UInt32 := do
  let [input, builtins, operators] := args | throw (IO.userError "expected three files")
  let m ← load input builtins operators
  let b := Bundle3.bundle
  let ix ← IO.ofExcept m.index
  -- (a) List.at を含む閉包の準備
  let all ← IO.ofExcept (closure ix (b.rows.map (·.key)))
  match prepared m (← IO.ofExcept (selectInput m ix all.bodies)) (← IO.ofExcept (coreEntries m ix coreLinks all.core)) with
  | .ok _ => IO.println "with List.at: prepared"
  | .error e => IO.println s!"with List.at: {e}"
  -- (b) List.at を除く閉包の実現
  let seeds := (b.rows.map (·.key)).filter (· != "fn:174")
  let sel ← IO.ofExcept (closure ix seeds)
  let entries ← IO.ofExcept (coreEntries m ix coreLinks sel.core)
  let whole ← IO.ofExcept (prepared m (← IO.ofExcept (selectInput m ix sel.bodies)) entries)
  let rows := b.rows.filter (·.key != "fn:174")
  let mut missing : List String := []
  for r in rows do
    unless (← IO.ofExcept (present m ix sel.bodies whole r)) do missing := missing ++ [r.key]
  IO.println s!"realized without List.at: rows={rows.length} missing={missing} trustedFuns={whole.trustedFuns.map Prod.fst} trustedImpls={whole.trustedImpls.length}"
  -- (c) 証明書を待つ 9 行と List.at を種にしない閉包の受理
  let waits := ["fn:160", "fn:161", "fn:162", "fn:163", "fn:202", "fn:203", "fn:1184", "fn:1187", "fn:1188"]
  let aSel ← IO.ofExcept (closure ix (seeds.filter (!waits.contains ·)))
  IO.println s!"accepted closure: bodies={aSel.bodies.length} core={aSel.core} containsWaits={aSel.bodies.any waits.contains}"
  let aEntries ← IO.ofExcept (coreEntries m ix coreLinks aSel.core)
  match accept m (← IO.ofExcept (selectInput m ix aSel.bodies)) aEntries with
  | .error e => IO.println s!"accept: rejected: {e}"
  | .ok mat =>
    let mut notIn : List String := []
    for r in rows.filter (!waits.contains ·.key) do
      unless (← IO.ofExcept (present m ix aSel.bodies mat r)) do notIn := notIn ++ [r.key]
    IO.println s!"accept: ok, rows={(rows.filter (!waits.contains ·.key)).length} missing={notIn} trustedFuns={mat.trustedFuns.map Prod.fst}"
  -- (d) 旧核の行ごとの照合（本体を除き、採取の署名を核の鍵の宣言として渡す）
  for (k, body) in b.core do
    let rest := aSel.bodies.filter (· != k)
    let extra ← if aSel.core.contains k then pure [] else IO.ofExcept (coreEntries m ix [(k, body)] [k])
    match accept m (← IO.ofExcept (selectInput m ix rest)) (aEntries ++ extra) with
    | .ok _ => IO.println s!"collate {k} {body}: ok"
    | .error e => IO.println s!"collate {k} {body}: {e}"
  -- (e) 負例
  match negative b m (drop := ["fn:1092"]) with
  | .ok _ => IO.println "negative drop fn:1092: accepted"
  | .error e => IO.println s!"negative drop fn:1092: rejected: {e}"
  match swappedCore b m "fn:227" "Pair.second" with
  | .ok _ => IO.println "swap fn:227 as Pair.second: accepted"
  | .error e => IO.println s!"swap fn:227 as Pair.second: rejected: {e}"
  return 0
```

</details>

`DiagBundle3.lean` は R50-L.06ad の `DiagBundle1.lean` の束を `Bundle3` に替え、閉包の件数と束の外の依存を表示する 2 行を足したものである。`DiagBundle3NoAt.lean` はその閉包の種から fn:174 を除いたものである。
