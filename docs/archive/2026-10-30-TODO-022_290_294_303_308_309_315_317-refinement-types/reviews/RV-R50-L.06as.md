# RV-R50-L.06as R50-L.06as の独立レビュー

対象は作業木 `<repo>`（ブランチ `m014/r50-l.06as`、HEAD `0f67e3ba9324073352c5f3a01262cd50668e40d3`）の、コミットしていない変更である。`git diff HEAD` の 17 ファイル（492 行の追加、1,161 行の削除）と、未追跡の `StandardModel.lean`・`StandardBodyBundles/Inventory.lean`・`StandardBodyBundles/CatalogKeys.lean`・`r50/r50-l.06as/results.md` を読んだ。手元では `lake`・`lean`・`cargo`・`python3 formal/tests/...`・`scripts/check*.sh` を走らせていない。別機の Lean も使っていない。差分の機械的な照合（旧 `Bundle1〜8.lean` と `Inventory.lean` の対応部分の比較、定理の言明の比較、鍵の数え上げ）だけを、作業木の外の一時ファイルで行った。所見は、読めば確定するもの（確定）と、記録や机上の推論によるもの（机上）を分けて書く。

## 判定

**条件付きで可**とする。重は 0 件、中は 4 件である。

- 弱め方は見つからなかった。取り込んだ本体は信頼の宣言ではなく被検査の定義として結合先に入る。証明書待ちの 22 行は受理に数えていない。束の検査と定理の言明は保たれている（「特に判定を求められた点」）。
- 中-1 は、取得関数の衝突を直した後の `opaque-wrapper-key` の期待と `surfaceCounts` が古い値のまま残っている点である。
- 中-2 は、直した後に現れた `k4`・`g3`・`opaque-wrapper-key` の本体検査の拒否（P1 の不成立）に、原因の切り分けと受け手の単位がない点である。
- 中-3 は、最終の状態での再検査の欠け（束 1〜8 と、全件入口の件数の意味の変更を読むほかの試験）である。
- 中-4 は、07-04 に準備の変更が反映されていない点である。

条件は末尾の「受け入れの条件」に書く。

## 特に判定を求められた点

| 点 | 判定 | 根拠 |
|---|---|---|
| 1. 束の本体・実装の取り込み | 可 | `StandardModel.lean` の `functionBody`・`implementation`・`collect` は、核の本体を持たない行の本文を `body rows key true` で引き、受理を待つ行を `standard body awaits a certificate` で断る。実装は所有者と全メンバーの受理を要求する。核の本体を持つ参照（`function rows key false`）だけは受理を要求しない。待ちの 22 行のうち 16 行がこれに当たる（下の「情報」の 3）。本体の鍵はカタログの `definitions` を鍵で引き、`checkBundleFunction` が交換の見出しと辞書の列を束の本体と照合する。実装は `toJson` の全体の等号で交換の署名と照合する。束にない鍵は `unknown standard function body key`・`unknown standard implementation body key`・`missing catalog signature for a bundled body` で断る。核の依存の見出しと組込みの行は束（カタログ）から補うが、前者は `checkStandardFunction` で核の署名と、後者はカタログの行と照合する |
| 2. 定理の言明 | 可（軽-1） | 実入口の四定理、`checkCanonical_realizes`・`checkCanonical_basis`・`checkCanonical_additions`・`prepareCanonical_realizes`・`prepare_sound`・`LinkEvidence`・`SeparateKey`・`programKeys`・`KeysSeparate`・`overlappingProgramKeys`・`desugar_defs_key`・`parts_separate` の言明を、基準と現行から `:=` の前まで切り出して比べた。すべて一致した（確定）。変えた言明はなく、消えた宣言もない。足した `checkCanonical_body_material` は、言明の範囲が説明より狭い（軽-1） |
| 3. 束の検査 | 可（中-3） | 旧 `Bundle1〜8.lean` の `/-! # 標準本体の束N` から `end` までと、`Inventory.lean` の対応部分を八つとも比べ、差は 0 行だった（確定）。`#guard`・`rows`・`core`・`deferred`・`parents` は同じである。`Check.lean` の `check` は採取の鍵の順の照合を足しただけで、ほかの手順と `Summary.agrees` は変わらない。順の負例も記録にある。ただし最終の状態での束の再実行がない（中-3） |
| 4. 全件入口 | 可（情報の 4） | 標準の本体の失敗は `recordStandard` が `counts.mismatched` に加え、終了状態 1 になる。利用者の本体の末尾の照合と注釈の比較は変わらない。利用者の本体が準備の後に欠けると `source body is missing from the prepared program` で断る。一方、`standardBodies` の件数と取り込んだ本体の一致は Lean の入口では照合せず、`check_named.py` の `standard_body_checks` と `test_range_sources.py` の固定の件数が照合する |
| 5. 取得関数の二重登録 | 可（軽-3） | `splitStandardAccessors` は、保持済みの鍵について、構成子・欄数・指定欄だけの束縛・ガードなし・その値を返すことを `matchesAccessorBody` で照合し、署名を `checkStandardFunction` で核と照合する。違う束縛は `standard accessor binding disagrees with its body` で断る。利用者の名乗りは、`importedAccessors` 全体との重なりの検査（`standard accessor overlaps a program definition`）と、`ownAccessors` を含む `KeysSeparate` が断る。`SeparateKey` などの定義と証明は基準と一致する。負例は Lean の `#guard`（同じ型の第二欄）と `check_batch3.py` の `k4` の変異の二つがある |
| 6. 試験の期待 | 一部（中-1） | 受理へ移した 12 件は処理系の受理から決めた期待である。`generated-record-property`・`k3/scope`・`old-ip` は、待ちの行の固定の診断へ置き換えた。いずれも以前から固定していた拒否の診断の更新であり、新しい入力を拒否の期待に加えていない。`check_named.py`・`check_batch3.py` の新しい照合は、期待の集合を stdlib の参照とカタログの閉包から先に求め、件数・鍵・種別の全体の等号で比べる。標準の失敗を拒む。件数 0 を成功にする経路は見つからなかった。`b3` の打ち切りは例外として失敗になる。ただし `opaque-wrapper-key` の期待が古い（中-1） |
| 7. 残った拒否の受け手 | 一部（中-2） | 証明書待ちは R50-L.07b、`json-pure` の打ち切りと `fn:584` の標本は R50-L.06at、`Task.all` で止まる全件照合と manifest の 40 入力の差は R50.08・R50.15 と取りまとめ、と記録にある。`k4`・`g3`・`opaque-wrapper-key` の本体検査の拒否は「後続の型・証明書の検査へ渡す」とだけあり、単位の名がない |
| 8. 弱め方 | なし | 下の「弱め方の点検」 |

## 所見

### 中-1 取得関数の衝突を直した後、`opaque-wrapper-key` の期待と `surfaceCounts` を直していない（確定）

- 箇所: `crates/benitoite/tests/desugar_export/exchange-manifest.json` の `testdata/test/opaque-wrapper-key.bnt`（10,096 行の項目の `preparationRejected`）と、`programReports.surfaceCounts`（25,860 行）。
- 問題: この項目は、取得関数 10 鍵の衝突による準備の拒否を期待したままである。記録の「3 入力の単独入口と全件入口」によれば、直した後のこの入力は準備を通り、`structuralKeys (fn:43)` の本体検査で `type or certificate check failed` になる。`surfaceCounts` の `preparationFailure: 11` は、並行の操作の 10 件にこの 1 件を足した値であり、これも直す前の状態を前提にする。今の期待は、P1（処理系の受理 ⊆ Lean の受理）から決めた値でも、直した後の観測とも合わない。
- 影響: 全件の照合を走らせれば、`recorded preparation rejection disappeared` か件数の不一致で失敗する。失敗する向きなので受理を隠しはしない。ただし、今の全件照合は `Task.all` で手前で止まるため、この食い違いは観測されないまま残る。
- 修正案: P1 に従い、この項目の `preparationRejected` を外して受理を期待する。`surfaceCounts` の算術の期待を、`preparationFailure: 10` と、この入力の検査 1 件を `matched` に加えた値に改める。本体検査の拒否は中-2 の受け手へ渡し、期待は受理のまま残す。記録の「取りまとめの決定を受けた追記」の 51,731 と 11 の算出に、この入力の扱いを書き足す。

### 中-2 直した後に現れた本体検査の拒否に、原因の切り分けと受け手がない（確定）

- 箇所: `r50/r50-l.06as/results.md` の「3 入力の単独入口と全件入口」の表と、その次の段落の「上表の拒否の内訳は後続の型・証明書の検査へ渡す」。同じ記録の「batch3 の `k4` と `g3`」の「R50.05 の取得関数と R50.15 の標準本体との接続へ申し送り」。
- 問題: `k4` の `recheck (fn:48)`・`checkedValue (fn:49)`、`g3` の `lengthSummary (fn:44)`・`indexSummary (fn:46)`・`main (fn:50)`、`opaque-wrapper-key` の `structuralKeys (fn:43)` は、処理系が受理し Lean が拒否する入力である。理由は一般の `type or certificate check failed` で、証明書の照会を待つもの（R50-L.07b の対象）か、Lean の偽の拒否かを切り分けていない。前の受け手の R50.05・R50.15 は衝突を渡した先であり、衝突は今回直した。今の拒否の受け手はどの単位の完了条件にもない。RV-R50-L.06ar の中-3 と同じ形の欠けである。
- 修正案: 各本体の拒否を、証明書の照会の有無（交換の `logicCertificates` が空か、篩の条件を分岐の事実から導く形か）で分ける。証明書待ちなら R50-L.07b の完了条件の対象に加え、そうでなければ受け手の単位を一つ名指しして完了条件に書く。群 C の受け入れの記録の申し送りにも書く。

### 中-3 最終の状態で、束 1〜8 と全件入口の件数を読むほかの試験を走らせていない（確定と机上）

- 箇所: 記録の「manifest と範囲の再検査」の最後の項（束 1〜8 の再集計は未実施）と、`formal/SurfaceCheck/Batch.lean` の `checkInput`。全件入口を読む `formal/tests/test_batch2_exchange.py`・`test_batch3_exchange.py`・`test_batch4_exchange.py`・`test_extensible_exchange.py`、`crates/benitoite/tests/desugar_export/range-budget/expected.json` を使う試験。
- 問題: 束の実行（実現 550・受理 528・証明書待ち 22）は第一回の差分で行い、その後の `splitStandardAccessors`・`prepareTrustedFunctions`・`preparedAdmitsStable` の変更の後には走らせていない。記録は、束の入力の `accessorKeys` が空なので影響しないと論じる。ただし `addBundledBodies` は `accessorKeys` に束の取得関数を足すので、束の入力が束の本体を取り込む場合は空でなくなる。記録の「依存の関数も核の鍵で渡す」が成り立てば取り込みは起きないが、これは実行で確かめていない（机上）。また `Batch.lean` は、全件入口の `definitions`・`implementations` を利用者の分だけにし、標準の成功を `counts.matched` から外した。基準では保持済みの実装の材料（`standardMaterials`）も利用者の本体と同じく数えていた。この件数を読む上の試験は記録に実行がない。
- 影響: 失敗を成功に数える変更ではないので、検査の弱めではない。ただし受け入れの根拠の束の件数は、受け入れる状態の結果ではない。
- 修正案: 最終の状態で `runBundles` の 1〜8 を一度走らせ、件数・`agrees`・負例を記録する。上の試験を走らせるか、全件入口の件数の意味の変更が影響しないことを固定例ごとに示す。群 C の締めの全比較へ回すなら、引用の条件（07-03「結果の保存と引用」）を満たす形で計画に書く。

### 中-4 07-04 に準備と全件入口の変更が書かれていない（確定）

- 箇所: `docs/design/07-quality/07-04-formal-semantics.md` の 68 行（`prepareCanonical` の説明）と 849 行（`surfaceCheck`・`surfaceCheckAll` の説明）。
- 問題: 今の処理系は、正規名の準備が束の受理済みの本体と実装をカタログの鍵で選び、被検査の定義として加える。受理を待つ行は `standard body awaits a certificate` で断る。保持済みの取得関数は署名を照合して宣言だけを供給する。全件入口は標準の本体を `standardBodies` に別に数え、末尾の照合から外し、失敗は不一致に数える。07-04 にはどれもない。記録にも設計書へ反映する時期と担当がない。
- 修正案: 68 行の段落に取り込みと待ちの拒否と取得関数の扱いを、849 行の段落に全件入口の別欄を、それぞれ 2〜4 文で足す。この単位で書かないなら、群 C の締めの作業に割り当てて記録に書く。

### 軽-1 `checkCanonical_body_material` の言明は、取り込んだ本体を名指ししない（確定）

- 箇所: `formal/Benitoite/Exchange/CheckInput.lean` の `checkCanonical_body_material`（4,055 行）と、記録の「標準本体の準備」の第三段落。
- 問題: 第一・第二の連言は既存の `checkCanonical_realizes` の `.2.2` と `basis.fields` の写しである。第三・第四の連言は、受理したプログラムの任意の定義と実装について `linkProgram` の定義から成り立つ。束から取り込んだ本体が `m.defs` にあること、信頼の宣言（`trustedFuns`）に入らないことは述べていない。宣言の注釈「準備に加えた本体は…結合先に残る」は、言明より強く読める。
- 健全性への影響: ない。`LinkEvidence.trusted` が信頼の宣言のすべてに `StandardAgrees`（同じ鍵の保持済みの核の本体の存在）を要求するので、核の本体を持たない束の本体を信頼の宣言として黙って通す経路はない（確定）。
- 修正案: 注釈と記録を、言明どおり「受理した材料の定義・実装は結合先に同じ鍵で残る」に改める。取り込みを定理で言うなら、核の本体を持たない標準の束縛の鍵が `m.defs` にあり、`trustedFuns` にないことを足す。

### 軽-2 旧名の準備（`standardNames = false`）が、束の関数の鍵を信頼の宣言として通すようになった（確定）

- 箇所: `CheckInput.lean` の `validateFunctionBindings`（76 行）と、`prepareCheckedParts` の `unless standardNames do`（2,590 行）。
- 問題: 実装の側は、旧名の準備で従来の標準表（`standardImpl`）だけを許すよう残した。関数の側は両方の準備が `StandardBodies.functionBody` を許すので、旧名の準備（`prepare`）では、束の受理済みの関数の鍵を持つ束縛が、本体を取り込まずに信頼の宣言として通る。基準では `unknown standard function body key` で断っていた。`prepare` を使うのは固定例（`FormatExamples` など）であり、実入口の四定理には関わらない。
- 修正案: 実装と同じく、旧名の準備では核の鍵だけを許す。許すことを選ぶなら、その理由を注釈に書く。

### 軽-3 新しい拒否の経路の恒久の負例が足りない（確定）

- 箇所: `checkBundleFunction` の `standard function signature disagrees with its body`、`addBundledBodies` の `input declaration overlaps standard body`・`standard implementation signature mismatch`・`standard implementation overlaps a program body`、`StandardModel.implementation` の所有者の照合。
- 問題: 見出しの不一致と未知の鍵は一時の実行器 `probeBindings` で確かめただけで、残していない。待ちの行の拒否は実ソースと manifest の入力でだけ確かめている。
- 修正案: `probeBindings` の二例を `CheckInput.lean` の `#guard` として残す。実装の署名の不一致と、本体と実装の重なりを一例ずつ足す。test-audit の作成時の四つの問いへの答えを記録に書く。

### 軽-4 範囲の実ソースの照合は、標準の本体の件数だけを固定し、鍵を照らさない（確定）

- 箇所: `formal/tests/test_range_sources.py` の `check_surface`（93 行の `standard = case.get('standardBodies', 0)`）と `range-sources/expected.json` の `request-errors` の `standardBodies: 1`。
- 問題: 名前の照合がないので、別の本体を 1 件取り込んでも通る。`check_named.py` と `check_batch3.py` は `standard_body_checks` で鍵まで照らす。
- 修正案: 同じ `standard_body_checks` を呼ぶか、`expected.json` に鍵（`Benitoite.Network.Http.clientRequest`）を固定して照らす。

## 弱め方の点検

- 失敗を真として返す・検査を外す: 見つからない。`validateFunctionBindings` は核にない鍵を `functionBody` の成功に置き換えただけで、失敗は `throw` のまま返す。`canonicalSource` の `legacy` の絞り込みで従来の照合から外れる実装は、`addBundledBodies` が同じ照合（署名の全体の等号、本体との重なり、束縛の欠け）を行う。
- 層や義務を捨てて受理する: ない。取り込んだ本体は `input.definitions` に加わり、`ordinary`・`views`・`methodNames` を通って `m.defs`・`m.impls` に入るので、主な定理の型付けと必須の判定の対象になる。束の `deferred` は受理を許す印ではなく断る印として使うので、`Inventory.lean` の行を誤っても受理は広がらない。
- 範囲を Top や空に落とす: ない。束の本体の検査の前に `validateMethodRanges`・`validateClauses`・`validateFormatHeads` を通す。
- `filter`・既定値の補完: `addBundledBodies` の `filter` は核の束縛と新しい束縛の振り分けで、どちらも後で照合する。`Batch.lean` の `(lookup ws n).getD {}` は基準からある。標準の本体の歩みの状態は空で、末尾の件数に入らない。
- 件数 0 や打ち切りを成功に数える: 見つからない。`standard_body_checks` は期待の集合が空でも、報告の標準の行が空であることを全体の等号で要求する。`b3` の打ち切りは `subprocess.TimeoutExpired` で失敗する。
- 期待を出力から作る: 受理へ移した 12 件は処理系の受理から決めた。`programReports.surfaceCounts` は算術の期待であると記録にある（中-1 の古さは別）。
- 試験を消す・弱める: 旧 `Bundle1〜8.lean` の内容は `Inventory.lean` へそのまま移った。`DIRECT_GAPS` から消えた四つの鍵と二つの実装は、取り込みで不要になった。新しい `standard body awaits a certificate` の二鍵は、入力ごとに manifest と `expected.json` の固定の診断で照らす（RV-R50-L.06ar の重-1 の処置の経路）。

## 情報

1. 公理は記録のとおり `propext`・`Classical.choice`・`Quot.sound` の範囲であり、差分に `sorry`・`native_decide`・`implemented_by`・`axiom` はない。`StandardModel.references` は `partial` だが、計算にだけ使い、出力は後の検査が照らす。
2. カタログの採取の鍵の列（`CatalogKeys.lean`）は 552 個で重複がなく、カタログの `definitions` の 552 行（対象内 442・取得 108・対象外 2）と数が合う。束の行は 550 で、束にない 2 鍵は対象外の `fn:888`・`fn:889` である。`captureKeys_catalog` は定数の等式だが、`StandardSource.lean` がビルドのときにカタログのバイト列をこの SHA-256 と照らすので、カタログが変われば止まる。
3. 待ちの 22 行のうち 16 行（束 3 の 9、束 4 の 5、束 6 の 2、束 8 の 1、`%...refined` と `Range.check*` など）は核の本体を持つ。これらを参照する本体は、基準と同じく保持済みの核の本体と結ぶ。受理に数えておらず、記録の 528 は変わらない。
4. 全件入口の Lean の側は、準備の後の材料のうち利用者の鍵以外をすべて標準として数える。標準として分類した行の集合が取り込んだ本体と一致することは、Python の照合が担う。中-3 の試験がこの欄を読まない間も、標準の失敗は `mismatched` と終了状態 1 になるので、失敗を隠しはしない。
5. `standard_body_checks` は保持済みの実装の集合と `Monoid[String]` から `Semigroup[String]` への閉包を Python に書き写している。Lean の `standardImpls` と食い違えば照合が失敗する向きなので、弱めではない。
6. 並行の操作の入力の数（manifest の 10 件と設計者の決定の 9 入力）の差は、記録が取りまとめへ渡している。

## 受け入れの条件

1. 中-1: `opaque-wrapper-key` の期待を P1 に従って受理に改め、`surfaceCounts` の算術の期待を直す。算出の根拠を記録に書く。
2. 中-2: `k4`・`g3`・`opaque-wrapper-key` の本体検査の拒否を切り分け、受け手の単位とその完了条件を記録と単位の表に書く。
3. 中-3: 最終の状態で束 1〜8 を一度走らせて件数を記録する。全件入口を読むほかの試験を走らせるか、群 C の締めへ回す計画を引用の条件とともに書く。
4. 中-4: 07-04 の二か所に準備と全件入口の変更を書くか、群 C の締めの作業に割り当てる。
5. 軽-1〜4 は、この単位で直すか、直さない理由を記録に書く。

## 処置の確認

`r50/r50-l.06as/results.md` の「レビューの処置」の節（513 行以降）と、作業木の変更（新しく `docs/design/07-quality/07-04-formal-semantics.md`・`formal/tests/StandardPreparation.lean`・`formal/tests/test_try_exchange.py`・`scripts/check-formal.sh` が加わった）を、一回だけ確かめた。手元では Lean・cargo・台本を走らせていない。

### 判定

**条件付きで可**とする。条件は一つで、中-2 の受け手を単位の表と群 C の申し送りに書くことである（取りまとめの作業）。処置が持ち込んだ弱め方は見つからなかった。

| 条件 | 判定 | 根拠 |
|---|---|---|
| 中-1 | 解けた | `opaque-wrapper-key` の `preparationRejected` を外し、受理を期待した。`surfaceCounts` は入力ごとの `surfaceChecks` の和 51,762 から、残る準備拒否 10 入力の 20 件と `q11`・`outOfScope`・`mismatched` の 10 件を引き、`matched: 51732`・`preparationFailure: 10` とした。算出の根拠は記録にある。batch3 の `k4`・`g3` も受理の期待のままである。三入力は今は本体の検査で拒否される。`check_named.py` の `check_programs` は件数の等号と `surfaceOutcomes` の全体の等号で、`check_batch3.py` は単独入口の `{"ok": true}` の要求と件数で失敗する。不一致は失敗として残り、成功に数える経路はない（確定）。記録も `k4`・`g3` の終了 1 と `opaque-wrapper-key` の `mismatched=1` を、受理の期待との不一致として書いている |
| 中-2 | 一部 | 6 定義の拒否を同じ準備の上で再現し、44 候補がすべて篩の連言の義務の `ProofStop.malformed`、入力の `logicCertificates` は空、と切り分けた。受け手を「群 C の合わせの後、R50-L.07a の照会の書き出しと R50.09 の応答で再検査」と記録に書いた。ただし `r50/units.md` の R50-L.07a・R50.09 の行は変わっておらず、この 6 定義はどの単位の完了条件にもまだない |
| 中-3 | 解けた | 最終の状態で束 1〜8 を再実行し、実現 550・受理 528・証明書待ち 22、`agrees`・負例とも 8 件が真だった。全件入口を読む `formal/tests` の台本を洗い出して走らせた。`test_try_exchange.py` は保持済みの実装 `Trait.Show.Integer` が利用者の件数から標準の欄へ移ったので、期待を `matched=11` と標準 1 件（種別と鍵を固定）に改めた。これは所見で懸念した件数の意味の変更そのものであり、stdlib 文書の構造から決まる期待である |
| 中-4 | 解けた | 07-04 の準備の段落と全件入口の段落に、束の受理済みの本体の取り込み、証明書待ちの拒否、取得関数をまとめる条件、`standardBodies` の別欄と失敗の扱いを書いた。今の実装と一致する |
| 軽-1 | 解けた | 注釈を言明どおりに改めた |
| 軽-2 | 解けた | `validateFunctionBindings` に `allowBundled` を足し、`prepareCheckedParts` は `standardNames` を渡す。旧名の準備は核の鍵以外を `unknown standard function body key` で断る。交換の読み取り（238 行）は既定値の真で受理済みの束の鍵を許すが、旧名の準備が改めて偽で照合するので、旧名の経路で束の鍵が信頼の宣言になることはない |
| 軽-3 | 解けた | `formal/tests/StandardPreparation.lean` に四つの負例（同じ鍵で別の欄、利用者の通常定義が標準取得の鍵を名乗る、証明書待ち、旧名の準備で束の鍵）を置いた。食い違えば `IO.userError` で終了が 0 でなくなる。`check-formal.sh` は `set -euo pipefail` の下でこれを実行する |
| 軽-4 | 解けた | `test_range_sources.py` は `standardBodyKeys`（既定は空の列）から件数と鍵の両方を照らす。期待にない標準の本体を取り込むと不一致になる |

### 処置についての所見

- 軽-5 別の欄の負例を、既定の `lake build` の `#guard` から `check-formal.sh` だけが走らせる固定例へ移した（確定）。照合の強さは同じだが、走る頻度が下がった。全比較の台本は今は途中の段で失敗し、長い。移した理由は記録にない（記録の「欄番号の例は交換の欄に表せない」は、固定例を交換の入力にしない理由であり、`#guard` を外す理由ではない）。修正案: `CheckInput.lean` の `#guard` も残すか、外した理由を記録に書く。
- 情報: 多くの一括実行が外側の上限で終了 124 になり、個別に分けて走らせて全件を照合している。分けた実行も全件の照合として扱える。ただし `check-formal.sh` の通しの実行の所要の見積もりに影響するので、R50-L.06at の直す前と後の時間の記録に含める。

### 残る条件

1. 中-2 の 6 定義（`k4` の `fn:48`・`fn:49`、`g3` の `fn:44`・`fn:46`・`fn:50`、`opaque-wrapper-key` の `fn:43`）の応答を適用した後の受理を、`r50/units.md` の R50-L.07a か R50.09 の完了条件と、群 C の受け入れの申し送りに書く。
2. 軽-5 は、直すか理由を記録に書く。
