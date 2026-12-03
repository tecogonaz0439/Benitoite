# R50-L.06ad の結果

基準 B_WORK は `6aefdebdbf1f9bc7ae0fc7f742f00cf2b80ba6fa`、ブランチは `m014/r50-l.06ad` である。担当は Claude（Opus）である。設計者の指示（2026-11-22）により、Lean は `<repo>/formal` で `remote-lake.sh claude-r50 <lake の引数>`、Rust は `<repo>` で `remote-run.sh claude-r50 '<コマンド>'` の包みを通して別機で走らせ、手元ではビルドも試験も走らせていない。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| [Check.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Check.lean)（新規） | 束の検査の共有部分。採取資料から束の行と依存の閉包を選び、正規名の実入口 `CheckInput.checkCanonical` で実現・受理・旧核の署名の照合・負例を確かめる |
| [CoreLinks.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/CoreLinks.lean)（新規） | 採取資料の入力内の鍵のうち旧核の本体を持つ 103 行と、その核の鍵の対応（R50-L.06g の対応表から作成） |
| [Bundle1.lean](../../../../../formal/Benitoite/Exchange/StandardBodyBundles/Bundle1.lean)（新規） | 束1 の 64 行、旧核の行 9 件、親辞書の位置の数 8、受理を待つ行 4 件と、それらの `#guard` |
| [Benitoite.lean](../../../../../formal/Benitoite.lean) | `Bundle1` の import を 1 行加えた |
| [exchange.rs](../../../../../crates/benitoite/tests/desugar_export/exchange.rs) | 標準本体の採取（`export_standard_bodies`）が、実入口で検査するための入力・組込みの表・演算子の列の 3 ファイルも書く |
| 本記録 | |

## 完了条件

束1 の対象は R50-L.06g の割り当て表の L.06ad の行（Failure、Float64、Json、Test.Property の一部、Trait の Option・List の実装）で、関数 38、取得 4、メソッド 12、実装 10、親辞書の位置 8 の計 64 行である。

| 項目 | 結果 |
|---|---|
| 束1 の対象内全件の実現 | 完了。64 行すべてを、Rust が型検査・脱糖して採取した本体のまま閉包の入力に置き、正規名の準備（`prepareCanonical`）が成功した材料に被検査の本体として入ったことを確かめた。内訳は関数 38、取得 4、メソッド 12、実装 10、親辞書 8 で、束のファイルの行から数えた期待と一致した。親辞書はすべて同じ入力で検査した実装を指す。信頼する実装と対象外は 0 件、信頼する関数は核の鍵で渡した依存 4 件だけである |
| 実入口での受理 | 64 行のうち 60 行を受理した（関数 34、取得 4、メソッド 12、実装 10、親辞書 8）。受理を待つ 4 行（`Property.integer`、`listOfLengthFrom`、`Property.listOfLength`、`Property.stringOfLength`）を除いた閉包の入力を `checkCanonical` が受理した。4 行は項目ごとの判定で `type or certificate check failed` により拒否された。下の「受理を待つ 4 行」を参照 |
| 旧核の 9 行の照合 | 完了。Float64 の 9 行（旧核の b076〜b084）の本体を除き、採取した署名を核の鍵の宣言として渡した入力を `checkCanonical` が受理した。核の鍵を取り違えた負例は `standard function signature disagrees with its body: Float64.isNaN` で拒否された |
| 旧核の署名の差（39 行）のうち束1 に入るもの | 0 件。39 行は List・Map・Set・Range・NonEmptyList の行で、束1 にない |
| 後の束への形 | 束ごとの本体の一覧を `StandardBodyBundles/Bundle<N>.lean` に分け、共有のファイルへの追記は `Benitoite.lean` の import 1 行だけとした。手順は「後の束への手引き」に書いた |

### 束1 の検査の結果

採取資料の 552 行から束の 64 行を種にして閉包を求めると、本体を置く行が 74 行（束の外が 10 行）、核の鍵で渡す行が 4 行になった。

| 区分 | 行 |
|---|---|
| 本体を置いた束の外の依存 | `Option.map`（fn:209）、`Option.andThen`（fn:210）、`Option.unwrapOr`（fn:211）、`applyFrom`（fn:728）、`flatMapFrom`（fn:730）、`traverseFrom`（fn:733）、`appendToList`（fn:744）、`Property.Gen.run`（fn:939）、`Functor[Option].map`（fn:719）と `Functor[Option] supers`（impl:7510） |
| 核の鍵で渡した束の外の依存 | `List.map`（fn:160 → `%List.map.refined`）、`List.fold`（fn:164 → `List.fold`）、`Pair.first`（fn:227）、`Pair.second`（fn:228） |

`Functor[Option]` は `Applicative[Option]` と `Traversable[Option]` の親辞書で、割り当てでは別の束（L.06ag 以降のどれか）に属する。同じ鍵の実装を同じ入力に置き、親辞書がその実装に解決することを確かめた。

### 受理を待つ 4 行

| 行 | 位置と理由 |
|---|---|
| fn:973 `Property.integer` | `[0, 29, 1] type or certificate check failed` |
| fn:980 `listOfLengthFrom` | `[0, 36, 1] type or certificate check failed` |
| fn:981 `Property.listOfLength` | `[0, 37, 1] type or certificate check failed` |
| fn:982 `Property.stringOfLength` | `[0, 38, 1] type or certificate check failed` |

4 行はいずれも、戻り値の篩の条件（`low <= x and x <= high`、`List.length(xs) = n`、長さの上下限）を、本体の分岐の条件や再帰の引数の事実から導く必要がある。Lean の判定は、事実の列に同じ述語があるか命題論理の候補で閉じる場合を除き、入力の論理の証明書を使う（`CheckInferCertificates.logicProof`）。Rust の採取資料はこれらの本体に証明書を付けない（`logicCertificates` が空）。証明書を渡せば受理されるかは確かめていない。4 行の受理は、証明書の照会と応答を実入口に接続した後（R50-L.07a・L.07b と R50.09 の割り当て）に確かめ直す必要がある。4 行は束の外の依存ではなく、閉包の中で互いを呼ぶ（`listOfLength` が `integer` と `listOfLengthFrom` を、`stringOfLength` が `listOfLength` を呼ぶ）。束の他の行はこの 4 行に依存しない（受理の閉包が 4 行を含まないことを検査で確かめた）。

この 4 行の一覧（`Bundle1.deferred`）は、この検査の項目ごとの判定の結果を見て書いた。独立の期待ではない。検査は、拒否される行がちょうどこの一覧であり、理由が上の文言であることを確かめるので、受理が増えても減っても検査が失敗する。

## 局所検査

`L` は `<repo>/formal` での `remote-lake.sh claude-r50`、`X` は `<repo>` での `remote-run.sh claude-r50` を表す。`T` は作業木の外の一時ディレクトリで、包みが別機の一時の置き場へ送る。既定のビルドと `lake env lean` には `-M 12288` が適用される。外側の時間は包みの記録（`sync=…s run=…s`）である。

| コマンド | 終了と出力 |
|---|---|
| `X 'cargo test --offline --locked -p benitoite --test desugar_export exchange::export_standard_bodies -- --include-ignored --exact --nocapture …'`（初回） | 終了 0、`running 0 tests`。試験の完全名がモジュールを含むので `--exact` では選ばれなかった。採取資料は作られていない |
| `X 'cargo test --offline --locked -p benitoite --test desugar_export exchange::export_standard_bodies -- --include-ignored --nocapture …'`（変更前） | 終了 0、`381 functions (including accessors), 349 builtin declarations, 84 implementations, {"accessor": 108, "inScope": 442, "outside": 2}`、`1 passed`。`standard-bodies.json` は 1,284,176 バイト、SHA-256 `6389e910…be99` で R50-L.06m の記録と一致した。入力内の鍵と表示名は R50-L.06g の割り当て表と一致した |
| 同じ（3 ファイルを書く変更の後） | 終了 0、`1 passed`。`standard-bodies-builtins.json` の `admitsR` は 211 行すべて `any` だった（下の 4 回目の Lean で拒否） |
| 同じ（範囲の許容の行を範囲パラメータを持つ組込みに限った後） | 終了 0、`1 passed`、`run=10s`。3 ファイルは下表 |
| `L build Benitoite.Exchange.StandardBodyBundles.Bundle1`（初回） | 終了 1、`run=1454s`。別機の写しの増分ビルドで 1,057 ジョブを作った後、`Check.lean` の `String.dropRight` の非推奨と、`Scope` を省いた点付きの構成子のパターンの誤りで止まった |
| 同じ（直した後） | 終了 0、`Build completed successfully (1059 jobs).`、`run=4s` |
| `L env lean -M 12288 --run T/RunBundle1.lean <3 ファイル>`（1 回目） | 終了 1、`unknown builtin: List.getFront`。組込みの表が全標準本体の参照を集めた表であり、Lean の標準表に無い `List.getFront`（`List.at` と `Range.getFrom` だけが参照）を含んでいた。表を入力が参照する組込みに限る `tableFor` を加えた |
| 同じ（2 回目） | 終了 1、`builtin issuer membership mismatch: IO.Process.Environment`。効果の所属（発行）に現れる組込みも残すよう直した |
| 同じ（3 回目） | 終了 1、`builtin range admission disagrees with the standard table: %Integer.add`。Rust の表は範囲パラメータの無い組込みにも `any` の規則を書き、Lean の標準表はその組込みに規則を持たない。Rust の採取を直した（下の「計画からのずれと申し送り」） |
| 同じ（4 回目） | 終了 1、`[0, 0, 1] type or certificate check failed`。入力の順で最初の定義である `List.map`（fn:160）の本体が拒否された。旧核の本体を持つ束の外の依存を、本体でなく核の鍵の宣言として渡すよう直した（`CoreLinks.lean`） |
| 同じ（5 回目） | 終了 1、`[0, 29, 1] type or certificate check failed` |
| `L env lean -M 12288 --run T/DiagBundle1.lean <3 ファイル>` | 終了 0、`run=94s`。項目ごとの判定で `items=56 rejected=4`。拒否は上の 4 行だけで、残る定義 41 件と実装 11 件は受理された |
| `L build Benitoite.Exchange.StandardBodyBundles.Bundle1`（最終） | 終了 0、`Build completed successfully (1060 jobs).`。`Bundle1.lean` の `#guard` 5 件と `CoreLinks.lean` の `#guard` 2 件が通った |
| `L env lean -M 12288 --run T/RunBundle1.lean <3 ファイル>`（最終） | 終了 0、`run=143s`。出力は下の「正負の対照」 |
| `X 'rustfmt --edition 2024 --config skip_children=true --check crates/benitoite/tests/desugar_export/exchange.rs'` | 終了 0、出力なし |
| `X 'cargo clippy --offline --locked -p benitoite --all-targets -- -D warnings'` | 終了 0、`Finished dev profile … in 1m 24s` |
| `X 'cargo test --offline --locked -p benitoite --test desugar_export -- --include-ignored --skip export_desugar_corpus'` | 終了 0、`82 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 33.22s`。`export_standard_bodies` を含む |
| `L build`（既定） | 終了 0、`Build completed successfully (2595 jobs).`、`run=2092s`（別機の写しが既定の全対象を作ったため）。ログの `declaration uses 'sorry'` と `sorryAx` は 0 行 |
| `Check.lean` の冒頭のコメントを直した後の `L build`（既定） | 終了 0、`Build completed successfully (2595 jobs).`、`run=6s`。`Check` と `Bundle1` が作り直され、警告なし。`sorry` と `sorryAx` は 0 行 |
| 同じ後の `L env lean -M 12288 --run T/RunBundle1.lean <3 ファイル>` | 終了 0、`run=207s`。実現・受理・受理を待つ行・依存・負例の出力は下の「正負の対照」と同じで、束の検査の所要は約 159 秒だった |
| `L env lean -M 12288 T/AxiomsAd.lean` | 終了 0、`run=1s`。出力は「A-L」 |
| `git diff --check 6aefdebdbf1f9bc7ae0fc7f742f00cf2b80ba6fa` | 終了 0、出力なし |

| 採取資料 | バイト数 | SHA-256 |
|---|---:|---|
| `standard-bodies-input.json` | 1,308,018 | `1f1b2da059e46786132de1786f88a1125a707d9a9a42595fc57815e660ebfc06` |
| `standard-bodies-builtins.json` | 135,687 | `dfd0d35d6e6a721e1ef80057509dedbaf3cc0303fe8b49c0e8e7d2c2d19b7929` |
| `standard-bodies-operators.json` | 9,273 | `b43f977ba00ef607d0345ecbce05181c31376381b3fcff1232b43c48528d0918` |

指定の Rust 本体の追加行の検査は `grep` が終了 1、該当 0 行であった。Rust の変更は試験のファイルだけである。

```sh
git diff 6aefdebdbf1f9bc7ae0fc7f742f00cf2b80ba6fa -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

作業末の work、sandbox の外の試験、全比較、独立レビューは取りまとめの担当であり、未実施である。最大常駐量は未取得（計画上の非採取）である。

### 正負の対照

最終の `RunBundle1.lean` の出力である（改行を詰めた）。束の検査全体の所要は約 104 秒で、実入口の検査 3 回（閉包の準備、受理、旧核の照合）と項目ごとの判定 1 回を含む。

```text
bundle 1: rows=64 selected=74 core=9 ns=103623310997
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

| 入力 | 結果 |
|---|---|
| 受理の閉包（受理を待つ 4 行を種にしない閉包と、その核の鍵の依存） | 受理。束の 60 行が被検査の材料に入る |
| 同じ閉包から `Traversable[List]` の親辞書を表層と核の両方で除く | `[1, 9] implementation declaration or body is invalid` で拒否 |
| 同じ閉包から依存 `Property.Gen.run`（fn:939）の取得関数を除く | `call signature is invalid` で拒否 |
| 旧核の行 `Float64.toString`（fn:473）に核の鍵 `Float64.isNaN` を渡す | `standard function signature disagrees with its body: Float64.isNaN` で拒否 |

### A-L

公開の 34 定義と非公開の 5 定義の `#print axioms` の出力である（出力中の改行を詰めた）。すべて許可された三公理（`propext`・`Classical.choice`・`Quot.sound`）の範囲にあり、`sorryAx` は 0 件である。束の検査は定理を持たない計算の定義であり、公理は使う既存の定義（`Lean.Json`、`checkCanonical` など）に由来する。

```text
'Benitoite.Exchange.StandardBodyBundles.Kind' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Row' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle.count' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Material' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.Counts' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Summary' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.splitName' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.Index' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.index' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.Material.index' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.Selection' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.step' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.closure' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.acceptedSelection' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.selectInput' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.tableFor' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.readMaterial' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.coreEntries' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.accept' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.itemResults' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.prepared' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.check' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.expected' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Summary.agrees' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.withoutParents' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.negative' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.swappedCore' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.load' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.coreLinks' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle1.rows' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle1.core' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle1.deferred' does not depend on any axioms
'Benitoite.Exchange.StandardBodyBundles.Bundle1.bundle' does not depend on any axioms
'_private.Benitoite.Exchange.StandardBodyBundles.Check.0.Benitoite.Exchange.StandardBodyBundles.owner' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.StandardBodyBundles.Check.0.Benitoite.Exchange.StandardBodyBundles.kindOf' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.StandardBodyBundles.Check.0.Benitoite.Exchange.StandardBodyBundles.trustedExactly' depends on axioms: [propext]
'_private.Benitoite.Exchange.StandardBodyBundles.Check.0.Benitoite.Exchange.StandardBodyBundles.realized' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.StandardBodyBundles.Check.0.Benitoite.Exchange.StandardBodyBundles.itemKey' depends on axioms: [propext, Classical.choice, Quot.sound]
```

### 試験の作成時の関門

恒久の試験は加えていない。Lean の `#guard` は束のファイルの行の数え方と核の鍵の存在を確かめる定数の検査で、採取資料を読まない。束の検査は採取資料を読むので、既定のビルドに入れず、一時の台本から公開の関数を呼ぶ。

| 問い | 答え |
|---|---|
| 守る契約 | 束の各行が、Rust の採取した本体のまま正規名の実入口の被検査の材料に入り、親辞書が同じ入力の実装に解決し、旧核の行の署名が核の本体と一致する。受理を待つ行の集合が変わらない |
| 捕まえる退行 | 本体が信頼欄へ移る、親辞書が落ちる、依存の本体が欠けたまま受理される、旧核の鍵を取り違える、採取の鍵と表示名がずれる、受理を待つ行が増える |
| 既存の試験との違い | 既存の例（R50-L.06g の小束）は 6 行で、依存の閉包・旧核の依存の宣言・項目ごとの判定を持たない |
| 試験専用の差し込み口 | 不要。公開の `checkCanonical`・`prepareCanonical` と、全プログラムの検査が使う `CheckDeclarations.checkDef`・`checkImpl` を同じ準備の値に適用する |

## 編集の範囲の追加

| ファイル | 理由 |
|---|---|
| `crates/benitoite/tests/desugar_export/exchange.rs` | 採取資料 `standard-bodies.json` は入力の断片で、data の属性・view・採用上限・候補と組込みの表を持たない。利用者の入力と同じ補完（`attach_metadata`）をした入力と表を書かないと、実入口で検査できない。既存の 3 ファイルは変えていない |
| `formal/Benitoite.lean` | 束の検査の定義を既定のビルドに入れる import 1 行 |

`Exchange/CheckInput.lean` は触っていない。後の単位の行の「編集」と重なるファイルはない。

## 後の束への手引き

### 置き場所

| ファイル | 内容 | 後の束の扱い |
|---|---|---|
| `formal/Benitoite/Exchange/StandardBodyBundles/Check.lean` | 共有の検査（閉包、表の絞り込み、実現・受理・照合・負例） | 原則として触らない。直す必要が出たら、直す箇所を取りまとめに申し送り、他の束と同時に変えない |
| `formal/Benitoite/Exchange/StandardBodyBundles/CoreLinks.lean` | 旧核の本体を持つ 103 行の入力内の鍵と核の鍵 | 触らない。精密と通常の両方を持つ行は精密側の鍵を引く |
| `formal/Benitoite/Exchange/StandardBodyBundles/Bundle<N>.lean` | 束 N の行・旧核の行・親辞書の位置の数・受理を待つ行と `#guard` | 束ごとに新規に作る。ae は `Bundle2.lean`、af は `Bundle3.lean`、…、ak は `Bundle8.lean` |
| `formal/Benitoite.lean` | 束のファイルの import | `import Benitoite.Exchange.StandardBodyBundles.Bundle1` の直後に、自分の束の 1 行だけを足す |

### 書き方

`Bundle1.lean` を写し、名前空間を `Benitoite.Exchange.StandardBodyBundles.Bundle<N>` に変える。

1. `rows` に、R50-L.06g の割り当て表の自分の行を、モジュールごとに入力内の鍵の昇順で並べる。各行は `⟨入力内の鍵, 表示名, 種別⟩` で、表示名は採取資料の定義名から ` (鍵)` を除いた文字列、種別は `.function`（取得とメソッド以外の関数）・`.accessor`・`.method`・`.implementation`（`… supers` の行）である。表示名は採取資料の `definitions[].name` から写す。
2. `core` に、束の行のうち `coreLinks` にある行を `(入力内の鍵, 核の鍵)` で並べる。`coreLinks` の組と同じにする（`#guard` が確かめる）。
3. `parents` に、束の実装が持つ親辞書の位置の数（割り当て表の「親辞書」の列）を書く。
4. `deferred` は最初は空にする。検査で受理されない行が出たら、項目ごとの判定（`DiagBundle1.lean` の形）で理由を確かめ、証明書の不足による `type or certificate check failed` だけを、理由をコメントに書いて加える。他の理由の拒否は `deferred` に入れず、原因を調べる。
5. `#guard` は、行の鍵の一意性、種別ごとの件数（割り当て表の値を直接書く）、`core` と `coreLinks` の一致、`deferred` が束の行であることを確かめる。

旧核の署名の差（R50-L.06g の 39 行）を持つ束（List・Map・Set・Range・NonEmptyList を持つ af・ag・ai・ak）は、旧核の本体を採取の署名にそろえてから `core` に入れる。そろえるまでは、その行の照合と、その行に依存する他の束の核の鍵の宣言が `standard function signature disagrees with its body` で拒否される。

### 照合の手順

1. 採取資料を作る。`<repo>` で `remote-run.sh claude-r50 'cargo test --offline --locked -p benitoite --test desugar_export exchange::export_standard_bodies -- --include-ignored --nocapture'` を走らせ、表示された出力先（`target/standard-bodies/export-<PID>/`）の `standard-bodies-input.json`・`standard-bodies-builtins.json`・`standard-bodies-operators.json` を、`remote-run.sh claude-r50 'cat <出力先>/<ファイル>'` で作業木の外の一時ディレクトリへ取る。SHA-256 を本記録の表と比べ、違えば入力内の鍵の対応を割り当て表と照合し直す。
2. 束のファイルをビルドする。`<repo>/formal` で `remote-lake.sh claude-r50 build Benitoite.Exchange.StandardBodyBundles.Bundle<N>`。
3. 下の `RunBundle1.lean` を写して `Bundle1` を自分の束に、負例の三つを自分の束の行（親辞書を持つ実装、束の外の依存、旧核の行。無ければその負例を除く理由を記録）に変え、`remote-lake.sh claude-r50 env lean -M 12288 --run <台本> <3 ファイル>` を走らせる。終了 0 で、`agrees with the bundle file: true` と `negatives as expected: true` を確かめる。束1 では約 2 分半かかった。
4. 受理されないときは `DiagBundle1.lean` を写して項目ごとの判定を見る。束の外の依存の本体が拒否されたときは、その依存を受け持つ束に申し送る。
5. 結果を `r50/r50-l.06<束>/results.md` に、実現と受理の件数、受理を待つ行と理由、閉包の依存、負例、A-L とともに書く。

### 束1 で分かった注意

- 採取資料の組込みの表は全標準本体の参照を集めた表である。`tableFor` が入力・演算子・効果の所属に名前が現れる組込みに限る。`List.getFront` は Lean の標準表に無く、`List.at`（fn:174、af）と `Range.getFrom`（fn:1178、ak）がこれを参照する。この 2 行を閉包に含む束は `unknown builtin: List.getFront` で止まる見込みがある（確かめていない）。
- 核の鍵で渡す依存は、旧核の署名が採取の署名と一致しないと拒否される。Map・Set の精密側（`%Map.map.refined` など）は R50-L.06g の照合で拒否された行であり、これらに依存する束はそろえた後でないと受理されない見込みがある。
- 束の外の依存の本体は閉包の入力に置かれ、同じ入口で検査される。依存の本体が拒否されると束の受理も失敗するので、依存を受け持つ束と順序を調整する。

## 計画からのずれと申し送り

- 受理を待つ 4 行（上の表）は、証明書の照会と応答を実入口に接続する単位（R50-L.07a・L.07b、R50.09）で受理を確かめ直す。R50-L.06ak の完了条件「全束の和で対象内の未採取・未実現・未受理0」は、証明書の接続（L.06ap の後）より前の単位であり、この 4 行の受理を満たせない。L.06ak の完了条件をそのままにするか、証明書の接続の後の確認に移すかを設計者に諮る必要がある。
- Rust の組込みの表の書き手は、範囲パラメータの無い組込みにも範囲の許容の規則 `any` を書く。Lean の正規名・交換名の準備は、閉包の組込みの規則を標準表（範囲パラメータの無い組込みは規則なし）と照合して拒否する（`CompletionAgreement.checkRangeRule`）。この単位の採取の書き手だけを直した。範囲パラメータの無い組込みの呼び出しは範囲の実引数を持たず、Lean の `rangeAdmissible` は空の実引数の列で規則を読まないので、行を省いても許容の判定は変わらない。利用者の入力の表を書く共通の書き手（`scope_export::table_data`）は直していないので、同じ不一致が基準の利用者の入力の表にも残る可能性がある。確かめていない。table 10 の書き手（R50.08c）と全比較の担当に申し送る。
- 採取資料には `handlerObservations` と `excluded` が無い。標準本体はハンドラの観測の対象でないので、この単位の書き出しで空の列を書いた。
- 旧核の本体を持つ依存は、その本体を閉包に置くと篩の条件で拒否される場合がある（`List.map`）。束の検査は、束の外の旧核の依存を核の鍵の宣言として渡す。束の中の旧核の行（Float64 の 9 行）は、本体を置いた検査と、核の鍵で渡した照合の両方を行う。
- 採取資料の入力内の鍵は採取ごとの番号であり、標準のソースか処理系の変更で変わりうる。束の検査は、束のファイルの表示名と採取資料の表示名の一致を確かめる。

<details>
<summary>RunBundle1.lean</summary>

```lean
import Benitoite.Exchange.StandardBodyBundles.Bundle1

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
  let b := Bundle1.bundle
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
  let n1 ← expectReject "without Traversable[List] parents" (negative b m (edit := withoutParents "impl:7929"))
    "implementation declaration or body is invalid"
  let n2 ← expectReject "without Property.Gen.run" (negative b m (drop := ["fn:939"])) "call signature is invalid"
  let n3 ← expectReject "Float64.toString as Float64.isNaN" (swappedCore b m "fn:473" "Float64.isNaN")
    "standard function signature disagrees with its body: Float64.isNaN"
  IO.println s!"negatives as expected: {n1 && n2 && n3}"
  return if s.agrees b && n1 && n2 && n3 then 0 else 1
```

</details>

<details>
<summary>DiagBundle1.lean</summary>

```lean
import Benitoite.Exchange.StandardBodyBundles.Bundle1

open Benitoite.Exchange.StandardBodyBundles

def main (args : List String) : IO UInt32 := do
  let [input, builtins, operators] := args | throw (IO.userError "expected three files")
  let m ← load input builtins operators
  let b := Bundle1.bundle
  let ix ← IO.ofExcept m.index
  let sel ← IO.ofExcept (closure ix (b.rows.map (·.key)))
  let entries ← IO.ofExcept (coreEntries m ix coreLinks sel.core)
  let rs ← IO.ofExcept (itemResults m (← IO.ofExcept (selectInput m ix sel.bodies)) entries)
  for (n, r) in rs do
    IO.println s!"{n}: {r.getD "ok"}"
  IO.println s!"items={rs.length} rejected={(rs.filter (·.2.isSome)).length}"
  return 0
```

</details>

<details>
<summary>AxiomsAd.lean</summary>

```lean
import Benitoite.Exchange.StandardBodyBundles.Bundle1

open Benitoite.Exchange.StandardBodyBundles
#print axioms Kind
#print axioms Row
#print axioms Bundle
#print axioms Bundle.count
#print axioms Material
#print axioms Counts
#print axioms Summary
#print axioms splitName
#print axioms Index
#print axioms index
#print axioms Material.index
#print axioms Selection
#print axioms step
#print axioms closure
#print axioms acceptedSelection
#print axioms selectInput
#print axioms tableFor
#print axioms readMaterial
#print axioms coreEntries
#print axioms accept
#print axioms itemResults
#print axioms prepared
#print axioms check
#print axioms expected
#print axioms Summary.agrees
#print axioms withoutParents
#print axioms negative
#print axioms swappedCore
#print axioms load
#print axioms coreLinks
#print axioms Bundle1.rows
#print axioms Bundle1.core
#print axioms Bundle1.deferred
#print axioms Bundle1.bundle

open Lean Elab Command in
run_cmd
  for d in [`owner, `kindOf, `trustedExactly, `realized, `itemKey] do
    let id := mkIdent (mkPrivateNameCore `Benitoite.Exchange.StandardBodyBundles.Check
      (`Benitoite.Exchange.StandardBodyBundles ++ d))
    elabCommand (← `(command| #print axioms $id:ident))
```

</details>
