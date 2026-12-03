# V10.07 リストの値の長さの証明のレビュー

判定は**修正後に再確認**。追加した `listValueLength` の葉について、Rust が Lean の生の検査より広く受理する経路は見つからなかった。一方、旧応答器が証明できた照会の一部は、同じ比較上限で証明できなくなる（中-1）。修正を要した入力の Rust と Lean の実入口の比較は、定例の全比較に含まれていない（中-2）。

対象は `m014/v10-listlen` の `2d004a7bee5f9bc55952fdffe653cbca2da01c35..0b0f038e5`（実装 `049d6c2c5`、記録 `0b0f038e5`）。行番号は旧版と明記したものを除き対象版を指す。このレビューではビルド、テスト、Lean の実行は行っていない。実行結果の引用元は[担当の記録](../v10/v10.07/listlen-fix.md)である。

## 読めば確定する指摘

### 重

なし。

### 中-1　旧応答器が葉一枚で証明した等号が、通常探索では比較上限で止まる

- **箇所** `crates/benitoite/tests/desugar_export/proof_queries.rs:774–782, 854–890, 2467–2473, 2661–2672`。旧版の同ファイル 866–885 行と、削除した `crates/benitoite/tests/desugar_export/proof_query_lengths.rs` の旧版 42–47、124–142、341–348 行。
- **問題と根拠** 既存の `readable` 行と同じ、前提なし、sort 表 `[null]`、目標 `List.length(listValue [var 0]) = 1` の照会を、比較上限 20 で考える。旧版は入力の大きさ 6、sort の検査 7、専用の探索と葉の生成 3 の計 16 操作で、Lean の生の検査を通る葉を返す。新版は同じ入力検査の 13 操作の後、閉じた評価を試す。代入のない変数に達するまでに、節と位置を 5 回、変数表の照会を 2 回数えるため、そこで 20 操作を使い切る。評価は真にならず、その後の探索に残りがないため `stopped/comparisonStepsExhausted` になる。絞り込みも `Measure` を含む目標には適用されない。現行テストは既定の上限での成功と、旧版も停止する上限 1 を調べるので、この差を捕まえない。計数の根拠は `crates/benitoite/src/proof/decide.rs:109–158, 167–189`、`proof/closed.rs:818–870, 884–929`、`proof/term.rs:181–205, 233–255, 1484–1523, 1597–1635`、`crates/benitoite/tests/desugar_export/proof_query_slice.rs:44–55, 91–105`。
- **別の停止条件** 同じ目標に十分な上限を与えても、sort の検査を通る前提 `i128::MIN ≤ var 1`（sort 表 `[null, "integer"]`）を加えた交換照会では差が出る。旧版は入力と sort を検査して葉を返し、前提を線形化しない。新版は探索の冒頭でこの前提を正規化し、上端の計算 `0 - i128::MIN` が保存幅に収まらず `stopped/coefficientRepresentation` になる。これは交換照会についての反例であり、この照会を通常のソースから実入口が発行するとは確認していない。根拠は `crates/benitoite/src/proof/search/mod.rs:750–783`、`proof/nnf.rs:408–410, 516–542`、`proof/coefficient.rs:60–77`、`crates/benitoite/tests/desugar_export/proof_query_syntax.rs:95–110`、`formal/Benitoite/Release/Refinement/CertificateKernel.lean:17–20`。
- **修正案** 入力検査の後、通常探索の前に、目標が登録済み補題の候補そのものなら葉一枚を作る経路を共通の判定器に置く。候補生成と独立検査は既存の Rust の実装を共有し、前提の追加や応答器専用の JSON 生成は戻さない。上限の差は共通の検査に必要な操作数も含めて扱い、旧版と同じ上限での成功を保つのか、追加の計上による停止を許すのかを明記する。応答器の表に、上限の境界と、算術を要しない直接の等号に無関係な前提が付く行を加える。

### 中-2　P1 の退行を捕まえる入力が全比較に入っていない

- **箇所** `formal/tests/test_list_value_length.py:30–75, 89–103`、`scripts/check/formal_plan.py:93–122`、担当の記録 [listlen-fix.md](../v10/v10.07/listlen-fix.md) 85–89、115–118 行。
- **問題と根拠** 新しい台本は、旧版が Lean で拒否した `NonEmptyList.head([seed])` や、依存する結果の長さを後続で使う形を、両側の実入口で検査する。しかし全比較から呼ばれず、これらの入力も全比較の対象に追加されていない。応答器の表や保存済み証明書の照合では、実入口が当該の義務を発行し、応答を採用するまでの経路は検査できない。負例 3 件は `Lean = notRun` と E0474 を要求するため、Rust が誤って受理する退行は捕まえるが、Lean 自身の拒否は確かめない。これは P1 の向きとは矛盾しない。
- **修正案** 既存の両入口の検査に、旧版が失敗する代表例を組み込む。例えば sort を持たない要素の `head` と、長さを前提側から伝える依存結果の例を一つずつ選ぶ。台本をそのまま組み込むなら、実入口から照会が出て応答の再検査に進んだことも、補題の使用を確認する代表例に限って検査する。現状の正例は `proved` 以外の応答がないことを調べるが、応答が空でもこの条件を満たす。負例は Rust の拒否を守る検査と明記する。

### 軽-1　設計書の「同じ証明書」と補題を使う範囲が実装より広い

- **箇所** `docs/design/02-impl/02-05-typechecker.md:718, 934`、`docs/ja/design/02-impl/02-05-typechecker.md:720, 936`、`docs/design/07-quality/07-04-formal-semantics.md:537`、`docs/ja/design/07-quality/07-04-formal-semantics.md:539`。
- **問題と根拠** Rust の `list_refined_value` は期待型の下で観測のないスロットを並べる。Lean の `E_ListRefined` は各要素を束縛した変数をスロットに並べる。たとえば長さ 1 の期待型に `[seed]` を置くと、Rust の結論は `listValue [None]` を含むため閉じた評価で証明できるが、Lean の結論には束縛の変数が残る。Rust の型検査が作る証明書と、応答器が Lean の照会に対して作る証明書は同一ではない。空のリストの探索も `listValueLength` ではなく長さ 0 の閉じた葉を使う。根拠は `crates/benitoite/src/typeck/generate.rs:60–89`、`crates/benitoite/src/proof/decide.rs:128–137`、`formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean:768–777`、`formal/Benitoite/Release/Refinement/Syntax.lean:606–607, 629–631`、`crates/benitoite/src/proof/search/atoms.rs:1277–1301`。
- **修正案** 英日とも、型検査と応答器が判定手続きを共有し、応答器が Lean の照会用に作った証明書を Lean が再検査する、と書く。`listValueLength` を加える条件は、閉じた評価や従来の算術で閉じなかった枝の線形の事実に、空でないリストの値の長さが現れる場合に限定する。

## 照合結果

- **補題の候補と生の検査** Rust と Lean はともに、引数が一つのリストの値で参照列が空の場合だけ、`List.length(listValue slots) = slots.length` との構造一致を調べる。空のリストも候補になり、変数を含むスロットと観測のないスロットのどちらも一位置と数える。等号の向き、測度、引数そのものが違えば通らない。集合には適用しない。生の検査が変数の sort を要求しないことと、照会の入力検査がスロット内の変数に参照可能性を求めることは別である。Rust の `usize` から `i128` への変換に、対応する環境で Lean より広い受理はない。根拠は `crates/benitoite/src/proof/builtin/schema.rs:157–179`、`proof/builtin/mod.rs:88–125`、`proof/term.rs:440–445, 1518–1523, 1596–1648`、`formal/Benitoite/Release/Refinement/BuiltinSchema.lean:220–222`、`BuiltinLogic.lean:170–177, 268–286`、`TermStructuralEq.lean:10–38, 52–55`。
- **証明書の交換** Rust は文字列 `"listValueLength"` と `predicate`・`arguments`・`references` を、既存の Lean の読み取りと同じ形で書く。観測のない位置は要素の `null` であり、参照可能で sort のない変数を示す sort 表の `null` とは別である。Lean は圧縮した照会で検査した後、述語と引数をともに改番して元の照会でも再検査する。根拠は `crates/benitoite/tests/desugar_export/certificate_json.rs:275–311`、`proof_query_syntax.rs:432–442, 614–616`、`formal/Benitoite/Exchange/RefinedJson.lean:85–94`、`ProofAnswerData.lean:27–36, 74–98, 148–165`。
- **探索と計上** 契機は現在の枝にある線形式の非零係数から拾う。空のリストは従来の閉じた葉を使い、空でないリストは長さの等号を使う。同じ鍵ではどちらも非負性より先であり、等号が足された後に算術を再試行する。既に同じ補題と述語を足した枝には重ねて足さない。前提の注入は `leaf_query`・`site_query_with`・`value_query_with` の三経路から消えている。変更は既存の基本操作による計上であり、数える単位、既定の上限、Lean の計上規則は変わっていない。Lean は提出された操作列の使用数と上限を照合し、証明書を別に再生するので、探索で費やした数が変わること自体は計上規則の不一致ではない。根拠は `crates/benitoite/src/proof/search/atoms.rs:337–362, 587–650, 1263–1301, 1869–1876`、`proof/search/mod.rs:921–961`、`typeck/refine_query.rs:225–232, 343–347, 419–423`、`formal/Benitoite/Release/Refinement/ProofContract.lean:85–91`。
- **テストの役割** Rust の生の検査の表は、変数と観測のない位置を含む正例と空のリスト、長さ・引数・参照・等号の向き・集合を変えた負例を押さえる。探索のテストは前提の注入なしで葉を生成し、独立検査を通すことを確かめる。応答器の表は、旧専用処理の形に加え、正の下限・上限・等号を経由する形を含み、証明書の木全体を固定せず葉の存在を調べる。固定値だけは、Lean が採用したと記録にある証明書と構造を照合する。根拠は `crates/benitoite/src/proof/builtin/mod.rs:2172–2268`、`proof/search/mod.rs:2070–2104`、`crates/benitoite/tests/desugar_export/proof_queries.rs:2488–2507, 2528–2660`。
- **o069 と期待台帳** 診断の変更は `known facts` から `List.length([0, 1]) = 2` を取り除いた分だけであり、旧 `with_list_value_lengths` が追加していた事実と一致する。匿名の事実の件数、E0474、位置、反例その他の欄は同じである。台帳を JSON として全行比較し、515 行の当該 `.diag.json` の `bytes`（644 → 617）と `sha256` 以外に差がないことを確認した。現物の SHA-256 は `51a6df74b9e951eabdceceb12486bfb895b6ed55df53d8251376d3462b2f5325` で台帳と一致する。
- **固定値と原本** [現在の固定値](../../../../crates/benitoite/tests/fixtures/formal-check/list-length-premise.json)は 9,880 バイト、SHA-256 は `92458536bc8d7d650a2873b14daed9d9acfdbd1c9b4db0c72d6fd216d32a9bca`。旧版と `query` が構造で一致し、`candidate`・`index`・`path` は新旧の応答と照会で一致する。新しい証明書には `[1, 2, 3]` の長さを示す参照なしの葉が一つある。担当の記録と固定値の README は、`entry-acceptance/contravariant-paren-head-counterpart.bnt` の実行から得た `queries-0/queries.json` の `queryRows[0]`（6,122 バイト、`9bf489917aa27aaec1a111b6a3598c554b6cbc57ef5626805c8ca00d24530e85`）と、`answers-1.json` の `responses[0]` の一部（829,511 バイト、`ef7c69ccfed48d557121589127f017d7d61768a77a57b39828986062cacbf41d`）で一致する。新しい原本二つは対象作業木に見当たらず、その実バイトの SHA-256 と採用結果は再確認していない。
- **英日両版** 02-05 の `5d13d54efe1e61234cf0368573ddd92fd123e9ed` と 07-04 の `59743600a40a9219ca22f8f7d89ab15ed96b1955` は、いずれも英語版の `git hash-object` の結果と日本語版の記載が一致する。見出しの数と水準の並びも一致し、見出しの変更はない。

## 実行しないと確定しない点

担当の記録では、通常の上限で代表 13 件を両側が受理し、負例 3 件を Rust が E0474 で拒否した。この結果を否定する証拠はない。一方、中-1 は応答器に渡す照会についてコードから確定した差であり、通常のソースで Rust が受理した後に Lean が拒否する例を、このレビューで再現したわけではない。たとえば直接の長さの等号を持つ束縛・結果型について、新旧で同じ `@proofSteps` の値を与え、型検査の結果、発行された照会、応答と再検査の結果を比較すれば、その影響を切り分けられる。

全比較は担当も未実行である。長さの等号を最初から前提に置く場合と、枝が閉じなかった後に補題を足す場合では、最初の算術と枝分けにかける手数も変わる。既定の上限で既存の入力に受理の縮小がないことや、証明書と操作列を答え直した全比較の結果は未確認である。

## 処置の確認

判定は**修正後に再確認**。対象は `0b0f038e5..ffb1d6337` と[処置の記録](RV-V10.07-listlen-handling.md)。葉一枚の経路の適用条件と健全性、13 形の追加と表層の固定件数は妥当である。残る指摘は、葉の引数一要素の計上漏れと、既存の期待台帳に残る旧マニフェストの指紋である。以下の行番号は処置後の版を指す。ビルド、テスト、Lean の実行は行っていない。

### 中-1　葉一枚の経路と計上

- **適用条件と独立検査は確認済み。** `proof::decide` は入力の節と sort を検査し、承認済みの射影を処理してから、結論を `Eq(Measure(ListLength, ListValue(slots)), Integer(n))` と照合する。`n` が位置の数に等しい場合だけ、結論を述語、リストの値を唯一の引数とし、参照のない葉を作る。空のリストや観測のない位置も Lean の候補と一致する。逆向きの等号・長さ違い・別の測度にはこの経路を使わない。独立検査は元の照会を使い、射影が必要なら元の前提と結論から作り直す。結論との構造一致を確認した後、既存の `builtin::check_raw` で補題を再検査するので、Lean の生の規則より広く受理しない。前提を線形化しないため、前回の `i128::MIN ≤ v1` の反例でも係数の変換で止まらない。根拠は `crates/benitoite/src/proof/decide.rs:119–145, 232–299`、`crates/benitoite/src/proof/kernel/certificate.rs:321–345, 488–500`、`formal/Benitoite/Release/Refinement/BuiltinSchema.lean:220–222`、`formal/Benitoite/Release/Refinement/BuiltinLogic.lean:285–286`。
- **残る指摘は引数の生成の計上漏れ。** `decide.rs:251–257` の `clone_term` は項自身を複製する仕事を数えるが、`arguments: vec![argument]` で引数列に要素を一つ作る仕事は数えない。同じ葉を探索で作る `crates/benitoite/src/proof/search/atoms.rs:613–619, 1032–1052` と、証明書へ写す `crates/benitoite/src/proof/search/mod.rs:448–459` は、項の複製と列への追加を別々に数える。01-12 の計上の粒度（`docs/design/01-spec/01-12-core-calculus.md:4386–4396`）と既存の実装に揃え、引数列を作る直前に `Operation::Element` を一つ計上する。処置の記録の 57 操作（無関係な前提付きは 71 操作）にこの一操作だけを足すなら、それぞれ 58、72 になる。応答器の試験の成功・停止の境界（`crates/benitoite/tests/desugar_export/proof_queries.rs:2661–2703`）と記録も合わせて直す。
- **上限の方針と E0481 の更新は妥当。** 旧応答器の 16 操作と同じ上限での成功を維持せず、共有の判定器で独立検査の仕事も数える判断は妥当である。本番の既定 100,000、比較の倍率 10 から、比較の既定上限 1,000,000 も合う（個別の上限指定などは別）。ただし「全ての判定の使用数が 1 増える」は正しくない。照合に達して形が違い、同じ後続処理を終える場合の増分は 1 だが、リストの値の長さの等号で右辺の数が違う場合は長さの比較も行うため増分は 2 である。照合前の停止に追加はなく、一致した場合は判定の経路自体が変わる。記録をこの範囲に限定する。E0481 の対象 2 件は目標が `v = 0` なので形を見る一歩だけが増える。診断の差は注記 2 箇所の 6202→6203 のみであり、台帳 496 行の当該診断の指紋（1,488 バイト、`2b90657f199c7fb3b229d95e3cc077f906834cacb6438a663e23671f37492803`）は現物と一致した。

### 中-2　golden の件数と期待台帳

- **13 形と件数は整合する。** 新規の `.bnt` 13 件は台本の正例 13 件と空白の違いを除いて一致し、すべて `.mode` は `check`、`.exit` は `0` である。両マニフェストに同じ `(group, name)` の 13 行が加わり、既存の 1,938 行に変更はない。13 行の除外・範囲・網羅の欄は両マニフェストで一致し、除外なし、全定義 `inScope`、実装なしで、`surfaceChecks` の合計は 35 である。よって新規分がすべて `matched` なら 1158→1193 になる。受理が一致する行は承認済みの差を記す期待台帳には足さない（`scripts/check/formal_plan.py:408–425, 4123–4128`）。単独の `formal-check` と書き出しの成功は処置の記録による。表層バッチが 1193 件を返すことは未確認である。
- **残る指摘は既存 59 行の指紋。** `scripts/check/fixtures/formal-surface-expectations.json` の 354–377 行は `exchange-manifest.json`、38 行など 35 行は `routing-manifest.json` を証拠にする。いずれも旧版のバイト数と SHA-256 のままで、新版の現物とは合わない。たとえば 38 行の `testdata/fmt/blank_lines.bnt` は旧 routing の 433,059 バイトを要求するが、現物は 436,375 バイトである。`scripts/check/formal_plan.py:300–305, 5174–5192, 5219–5233` は全比較の束を作る際に証拠の現物を検査するため、台帳をそのまま使うと表層バッチより先に止まる。新規行は不要だが、既存行の判定・理由・承認を変えず、次の 59 件の証拠の指紋を更新する。

| 証拠 | 参照行数 | 新版のバイト数 | 新版の SHA-256 |
|---|---:|---:|---|
| `exchange-manifest.json` | 24 | 594,870 | `9d8e551f4b6133efd9cc9d7bc4f8875c09c80633de8783ff6795790961d96179` |
| `routing-manifest.json` | 35 | 436,375 | `711978aab0c7138b37561e1813ac0cc11e2b805fc47012da90eeb0c30346ceaa` |

### 軽-1　英日設計書

「同じ証明書」を使うという記述はなくなり、型検査と応答器が手続きを共有し、応答器が作った証明書を Lean が再検査するという区別がついた。02-05 の探索の記述も、非零係数と空・非空の区別を実装どおりに記す。訳の元の blob SHA-1 は 02-05 が `a819f9a75d2eba4dbfa5efdc721c7575a5ab0299`、07-04 が `bd2862ec495945c8fe154b0ea2ef4ac4ca82c53f` で、いずれも対象コミットの英語版と一致する。見出しの数と水準の並びも両版で一致した。

一方、02-05 の英語版 932 行と日本語版 934 行は、三つの経路を挙げた後に「both paths」「どちらの経路」と書く。葉一枚、閉じた評価、探索のいずれも独立検査を通すと明記する。07-04 の英語版 537 行と日本語版 539 行は、新しい葉一枚の経路を除けば、算術で閉じなかった枝の線形の事実に長さが現れると補題の葉を加えると読める。空リストには閉じた葉を使い、係数が 0 の鍵を契機にしないという限定を、02-05 と揃えるか同節への参照で示す。02-05 冒頭側の概要（英語 718 行、日本語 720 行）も、長さの証明が常にその補題を使うとは読めないようにする。
