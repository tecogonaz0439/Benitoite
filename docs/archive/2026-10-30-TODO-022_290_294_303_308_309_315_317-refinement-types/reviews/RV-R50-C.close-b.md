# RV-R50-C.close-b R50-C.close-a・close-b の独立レビュー（Claude）

基準はブランチ `m014/r50-c.close-b` の HEAD `52996d30eee507d7f381798cbd789fd655d8bc9d`（R50-C.close-a を含む）である。対象は、作業木の未コミットの変更（Rust 3 ファイル、Lean 10 ファイル、改造の README、[R50-C.close-b の記録](../r50/r50-c.close-b/results.md)）と、HEAD の [R50-C.close-a の記録](../r50/r50-c.close-a/results.md) である。[改造の README](../README.md) の 2026-11-23 の項、[単位の表](../r50/units.md) の R50-C.close-a・close-b の行、[C1〜C4](../r50/signatures.md#1-証明書) に照らした。

確かめ方は読むことだけである。`lake`・`lean`・`cargo`・試験の台本は走らせていない。以下の所見は、読んで確定したものと、記録とソースから推定したもの（机上）を分けて書く。

## 判定

条件付きで可とする。Lean の判定の健全性と、Rust の本番の判定・診断には問題を見つけなかった。一方で、束 1〜8 の「実現 550・受理 550」は、比較用上限を超えて得た証明書と、束の検査だけが使う入力に依っており、リポジトリにも実入口にも反映されていない（重 1・重 2）。条件は末尾の「判定の条件」に書く。

## 所見

### 重 1　束 1・4 の 23 証明書が比較用上限を超えた別試行と、検査の段だけを切り出した操作列に依る

[記録](../r50/r50-c.close-b/results.md) の「Range の再検査」（347 行）、「Property の結果」（363 行）、「最終の再採取と束の再検査」の手順 3（400 行）と、「最終の束の件数」の注（394 行）。束 4 の優先度 0 の 11 件と束 1 の 12 件は、比較用上限 40,960 の Rust の探索で `stopped` になった。記録は、同じ照会を上限 250,000（比較用上限の約 6.1 倍、本番の上限 4,096 の約 61 倍）で別に解き、得た応答の操作列から「最初の `checkCertificate` の段以降の同じ段の操作と、そこで作った ticket の作成・破棄」だけを採り、ticket の番号を付け直して、元の比較用上限で再生した。束の受理はこの 23 証明書を含む表で得ている。

この扱いは C2・C3・C4 の定めに合わない。

- C3 は「`proved` は証明書と全操作を持つ」とし、比較用上限を超えたら `comparisonStepsExhausted` として報告すると定める。切り出した列は全操作ではなく、探索の操作を落としている。
- C4 は「計上漏れは `decide_recorded` の計数器の消費と、応答に記録した操作列を同じ規則で計上し直した消費を照合して調べる」とする。Lean の `checkAccounted` は与えた操作列だけを数え、全実作業との一致を要求しない（`ProofContract.lean` の `checkAccounted` の注釈）。そのため計数器との照合が、計上の欠けを捕まえる唯一の仕組みである。切り出した列では、この照合を行っていない。束の台本の `readProofs` は `usedOperations == actions.length` を要求するので、別試行の応答の `usedOperations` も切り出した長さに合わせたと推定する（机上。`with-bounded1.json`・`with-bounded4.json` は削除済みで確かめられない）。
- 記録の「計画との差と申し送り」と最後の申し送りは、この手順を計画からのずれとして挙げていない。どの定義が別試行の証明書を使ったかも、定義ごとには書いていない（束 1 の 4 定義と束 4 の `fn:1149`・`fn:1162`・`fn:1173` の一部と推定する）。

健全性には影響しない。証明書は元の前提とゴールに対して `ProofAnswerData.replay` で検査されている。問題は、受理の根拠が「比較用上限の中で Rust が見つけた証明書」ではなく「比較用上限を超えた探索で見つけ、検査の費用だけを数えた証明書」である点にある。これは依頼の「比較用の上限を黙って広げる」に近い。

修正案: (a) この手順で受理した定義と鍵を一覧にし、計画からのずれとして記録に書く。(b) 設計者に、比較用上限の中で得られない証明書を束の受理に数えるかを諮る。数えないなら該当の定義を受理待ちに戻すか、解き手・倍率を見直す。数えるなら C3・C4 にその例外（探索の上限、操作列の範囲、計数器の照合の扱い）を書く。(c) 別試行の手順を、台本と入力のハッシュとともに再現できる形で改造のディレクトリに残す。

### 重 2　受理 550 がリポジトリと実入口に反映されていない

`<repo>/formal/Benitoite/Exchange/StandardBodyBundles/Inventory.lean` の各束の `deferred`（124・389・542・771 行）、`<repo>/formal/Benitoite/Exchange/standard/catalog.json`、`<repo>/formal/Benitoite/Exchange/StandardModel.lean` の `index`・`body`（42〜72 行）、`<repo>/crates/benitoite/tests/desugar_export/exchange.rs` の `standard_body_operators`（5744 行）。

束の受理は、作業木の外の一時台本（`RunFinal.lean` など）と、削除した証明書の表の上でだけ成り立っている。リポジトリの状態は次のとおりで、どれも close-b の前と同じである。

- `Inventory.lean` の `deferred` は 22 定義を列挙したままである。`check_named.py` の `standard_body_checks` はこの一覧から受理待ちの鍵を作り、`StandardModel.body` は一覧にある鍵に `standard body awaits a certificate` を返す。記録の「通常入力の最終比較」でも、範囲の実ソースの 1 件はこの理由で準備を拒否された。
- 実入口が読む標準の本体は `catalog.json`（`V19.standardCatalogText`）であり、作り直していない。たとえば `%List.mapFrom.refined` の二つの `matchE.ret` は今も篩のない `List[T]` である（読んで確定）。close-b の書き出しで得た注釈は、束の検査用の採取資料にしかない。
- 証明書は改造のディレクトリにもリポジトリにも置かれていない。束 7 の先行の例は証明書を記録の中の台本に固定したが、close-b は手順の文章だけを残し、表と応答を削除した。
- 書き出しは、標準本体の採取資料だけで整数の加算を `%Integer.add.refined` に写す（`standard_body_operators`）。利用者のプログラムの演算子表 `operators()` は `%Integer.add` を使う。実入口が利用者のプログラムの表で標準本体を検査する限り、`listOfLengthFrom` の再帰の実引数の照会（`k + 1` の精密な値に依る）は、束の検査と同じ前提を得られない（机上）。
- 比較用の倍率 10 も束の検査だけの設定である。R50-C.close-a の 4 定義は倍率 1 で `proof accounting stopped` になると記録されている。

このため、README の 2026-11-23 の決定 (c)（manifest の準備の拒否 25 件・`old-ip`・`request-errors` が群 C の締めで受理に変わること）と、単位の表の R50-L.06as の行の「束で未受理の行は L.07b の後に同じ経路で受理へ移す」は満たされていない。close-b の記録の申し送りはこの点を挙げていない。単位の表の close-b の行は編集の範囲に「束の検査に渡す証明書と記録」を含む。

修正案: 取りまとめが、接続をこの単位で行うか、別の単位にするかを決めて記録する。接続には少なくとも次が要る。採取資料からの `catalog.json` の作り直し（`standard/generate.py`）、`deferred` の更新、標準本体の照会の証明書を実入口へ渡す経路、束の検査と実入口の演算子表と上限の揃え方（揃えないならその理由）、そのうえでの `check_named.py`・`test_range_sources.py`・manifest の再照合。

### 中 1　射影の簡約を List 長の欄へ広げたことと、照会を簡約した形で書き出すことが、設計書と C2 に反映されていない

`<repo>/formal/Benitoite/Release/Refinement/Surface/CheckFormation.lean` の `certificateProjectionCheck`（85 行）、`CheckSubtyping.lean` の `LogicCertificate.projection`（30〜33 行）、`CertificateIntegerProjection.lean` の `projectInteger` の新しい腕（52 行）、`<repo>/formal/Benitoite/Exchange/ProofQueries.lean` の `encodedQuery`（51 行）、`ProofAnswerData.lean` の `replay`（93 行）。

健全性は読んで確定した。`LogicCertificate.sound`・`soundAt` は承認の関数に何も仮定せず、`projected` の構成子の健全性は任意の `allow` について `projectInteger_sound` から得る。新しい腕も `integerAs_constructed_list_length_at` で証明されている。`encodedQuery_sound` は、任意の値置換と解釈で簡約前後の述語の解釈が等しいことを示す。`replay` は簡約した照会で検査した後、元の前提とゴールでも検査する。

一方で、実入口の証明書の受理は広がった。設計書は次のとおり今の実装と食い違う。

- [01-12](../../../design/01-spec/01-12-core-calculus.md) 4213 行は、簡約を「整数比較の二辺とその下の加算・符号反転・定数倍」に限り、「射影の受け手と複合値の中には降りない」とする。新しい腕は List 長の測度の引数へ降りる。
- [07-04](../../../design/07-quality/07-04-formal-semantics.md) 519 行は「照会は元の前提とゴール…を書き出す」「処理系も同じ整数位置と照合を使い」とする。`encodedQuery` は List 長の射影があるときと、sort のない値スロットが参照されているときに、簡約した前提とゴールを書き出す。処理系の本番は List 長の簡約をしない。
- [02-05](../../../design/02-impl/02-05-typechecker.md) 910 行は「測度の引数…では、この簡約を適用しない」とする（処理系の記述としては今も正しいが、Lean との差を書いていない）。
- C2 の「値スロットの番号」は、参照されるスロットの sort が得られない照会を `missing sort` で失敗にすると定める。`encodedQuery` はその前に簡約し、参照が消えれば省く。

設計者の 2026-11-23 の決定（レコードの射影の証明規則）は `field(R, i, R(a0, …))` を `a_i` に簡約すると書き、整数の欄に限っていない。それでも、依頼文の止める条件（01-12 の規則、交換の形 C2〜C4）に当たるかの判断が記録にない。

修正案: 取りまとめが止める条件に当たるかを判断して記録する。当たらないとするなら、01-12・07-04・02-05 と C2 の該当の文を今の実装に合わせて直す。

### 中 2　書き出しの注釈が、決定が定めた match の結果型より広い

`<repo>/crates/benitoite/tests/desugar_export/exchange.rs` の `complete_result_constructor`（3226 行）、`complete_constructor_arguments`（3250 行）、`complete_generator_binding`（3289 行）、`complete_refinement_check`（3312 行）、`collection_binding_type`（2512 行）、`standard_body_operators`（5744 行）、`export_standard_bodies` の record の追加（5678 行）。

README の決定と取りまとめの追記が認めたのは、結果の位置の `match` の `matchE.ret` に関数の宣言の結果型を書くことである。実装はほかに次を書き出す。

1. 結果の位置の `Result`・`Pair` の構成子の型実引数を、宣言の篩付きの型にする。
2. 明示の型を持つ `Gen` の束縛のレコードの型実引数を、束縛型の篩付きの型にする。
3. `Refinement.check` の型実引数 `[基の型, 基の型]` を `[篩付きの型, 篩付きの型]` に書き換える。Lean では実引数が篩を静的に満たすことを要求する形に変わる。
4. 基の型で注釈した `Set.fromList`・`Map.fromList` の束縛の型を、推論した篩付きの型に置き換える。利用者のプログラムにも適用される。
5. 標準本体の採取資料だけで、加算を `%Integer.add.refined` に写し、Range の 3 レコードの宣言を足す。

1〜4 は、Lean が構成子の欄・呼び出しの実引数・束縛を検査するので、注釈を信頼する形にはなっていない（読んで確定）。不足の場合は従来の書き出しへ戻るので、誤った注釈は拒否を生むだけで、受理を誤らせない。ただし、記録はこれらを「計画との差」に挙げておらず、決定の範囲を広げたことへの取りまとめ・設計者の確認がない。5 は重 2 の食い違いの原因の一つである。

修正案: 1〜5 を記録の「計画との差」に一覧にし、取りまとめの確認を得る。README の 2026-11-23 の項に、取りまとめの解釈（宣言の型を書いてよい範囲）と、構成子・`Refinement.check`・束縛型への拡張を記録する。

### 中 3　変更した振る舞いを守る恒久の試験がない

`<repo>/crates/benitoite/src/proof/search/atoms.rs` の `Trigger::EmptyListLength`（207・323・1253 行）、`exchange.rs` の位置の規則（`Position::Returned*`・`return_type_in_scope`）、`CheckInfer.lean` 777 行・`CheckOpenInfer.lean` 784 行の照合値の束縛。

記録の作成時の関門の表は、追加の試験を 0 件とした。恒久の試験として足されたのは、Lean の固定例 `ExpectedBranchEntryExamples.lean` の 2 件（120・537・539 行）と A-L の `tests/CertificateScan.lean` の 1 件だけである。次の振る舞いは、一時台本でしか確かめていない。

- 本番の解き手の新しい契機。本番の型検査の判定を広げうる変更だが、`cargo test` には、この契機を消しても失敗する試験がない。
- 書き出しの位置の規則。golden 832 件と生成入力 1,000 件の交換資料が前後でバイト一致したことは、利用者のプログラムにこの経路を通る入力が一つもないことを意味する。依頼の「結果の位置でない `match` に付いていないこと」を守る試験もない。
- 空リストの腕と変数の腕の組の `match` で照合値を束縛する推論。
- 束の受理（重 2 と同じ理由で、リポジトリに検査がない）。

修正案: test-audit の作成時の関門に従い、少なくとも次を足す。`proof::search` の単体試験（前提なしの `len([]) + len(xs) = len(xs)` が `Proved` になり、`check_certificate` を通り、計上が契機の 2 操作を含む）。`desugar_export` の試験（宣言の結果に篩を持つ利用者の関数で、末尾・腕の中の `return`・`block` の中の `match` には宣言の型が入り、照合値・束縛の右辺・実引数・else のない `if`・`and` の右辺・戻り値の型を書かないラムダ・プレースホルダの実引数の中の `match` には入らないこと）。Lean の固定例（空リストを除いた次の腕で照合値の長さを使う受理と、腕の形が違うときの対照）。

### 中 4　R50-C.close-b の 16 定義について、本番の上限を超えた件数と例の記録がない

[記録](../r50/r50-c.close-b/results.md) の「最終の束の件数」。C3 は「本番上限を超えた件数と例を記録」すると定める。R50-C.close-a は 6 定義について倍率 1 の対照を取り、4 定義の位置と操作数を記録した（C2・C3 に合う）。close-b の倍率 1 の対照は、空リストの段の束 3 だけ（72 行）であり、最終の状態の束 1・3・4・6・8 では取っていない。

修正案: 最終の証明書の表で、倍率 1 の対照を束 1・3・4・6・8 に取り、本番の上限で止まる定義・位置・操作数を記録する。重 1 の別試行の証明書は分けて数える。

### 軽 1　生成入力 1,000 件は構造上 Lean の型検査に届かない

`<repo>/crates/benitoite/tests/random_programs/generator.rs` 862〜866 行。形式化用の生成は、どのシードでも `TaskGroup.open()` を使う。J70-8（Task・TaskGroup の 7 名を主定理の系の範囲の外とする）に従い、Lean の読み込みは `unknown builtin catalog key: TaskGroup.open` で拒否する。記録はこれを成功に数えておらず、扱いは正しい。ただし、拒否が時間や環境によらず構造的であることと、取りまとめの追記の条件「生成した入力 1,000 件で Lean の受理が減らない」が生成入力については確かめようがないことを書いていない。

修正案: 記録にこの理由を書く。生成入力で Lean の受理を比べる必要があるなら、並行の操作を含まない生成の型を足すかを取りまとめが決める。

### 軽 2　golden の 4 件の時間上限は以前からある

`json-wasm-same`・`json-pure-same`・`json-pure-depth-array`・`json-pure-depth-object`。[R50-L.06as の記録](../r50/r50-l.06as/results.md) 161 行で、うち 3 件はすでに 240 秒で打ち切っている。close-b の前後とも約 1,135 秒で報告なしであり、記録はこれを比較に含めていない。扱いは正しい。ただし、この 4 件では close-b の変更で Lean の受理が減ったかを判定できていない。性能の課題として設計者に諮るか（TODO-028 の子の候補）を、申し送りに書くとよい。

### 軽 3　記録の古い記述と、意味の分からない数

[記録](../r50/r50-c.close-b/results.md) は作業の順に追記しており、後で覆った記述が残る。8 行の「編集したファイルは、この記録と…`atoms.rs` である」、228 行の「書き手の修正…はいずれも未実施」、241 行の「通常の書き出しによる集計は実現 550・受理 536 のまま」などである。冒頭の要約と 468 行の一覧が最終の状態であることを、各節の見出しか注で示す。

また、478 行の golden の「定義と実装の分類は `matched=850`、`mismatched=20`」「その他の検査結果 18」が、何と何の一致か、前後で同じかが読み取れない。前後一致の 828 件に含まれることと、`mismatched` の意味を書く。

### 軽 4　照合値の束縛の推論を設計書に書いていない

`CheckInfer.lean` 777〜784 行と、写しの `CheckOpenInfer.lean`・`CertificateDraftInfer.lean`。関係付きの候補だけで、照合値が局所変数で、最初の腕がガードのない空リスト、次の腕が変数一つのとき、照合値を `bindValue` で束縛する。推論は案内を作るだけで、独立の検査が受理を決め、ordinary の候補が残る（01-12 3744 行の `preferChecked_legacy`）ので、受理が減ることはない。この特別な形を、01-12 か 07-04 の値の束縛の箇所に書く。

### 情報

- 定理の言明: `git diff` で、既存の定理の言明の変更は 0 件だった。足したのは `encodedQuery_sound` と非公開の `integerAs_constructed_list_length_at` で、`projectInteger_sound` は証明に場合を足しただけである。`sorry`・`axiom`・`native_decide`・`implemented_by` の追加もない。実入口の四定理と主な定理のファイルは変更されていない。
- 型の形成: `CheckFormation.lean` の変更は証明書の射影の承認の関数を足しただけで、型の形成の規則は変わっていない。束 1 の形成失敗は、書き出しの `matchE.ret`（`Unit`）を直して解消した。
- 書き出しの注釈の位置: 読んだ範囲では、`Returned*` の位置は定義・区間の定義の本体、戻り値の型を書いたラムダの本体、`return` の値からだけ始まる。`if`・`match` の腕・括弧・`block`・`with`・文の並びの末尾・ビルダーの続きへ伝わり、else のない `if` の then の枝、`and`・`or` の右辺、照合値、束縛の右辺、実引数では外れる。プレースホルダの部分適用とラムダの中では外側の宣言を使わない。参照番号は表層の環境で数え、腕の照合値の束縛は Lean の `Convert.toArms` が挿入する（写しの束 3 の受理と整合する）。
- Lean の負例: `returnedMatchDef (.negInt 1)` は、Lean が `matchE.ret` を信頼して腕を検査しなければ受理されるので、注釈を信頼する退行を捕まえる。ただし Lean の手書きの定義であり、Rust の書き出しの出力ではない（中 3）。
- Rust の解き手: `len([]) = 0` を `LemmaKind::Closed` の葉として作り、本番の `closed_true` と Lean の `closed`（`closedTrue`）で再生できる。本番と比較用の応答は同じ解き手を使う。記録の前後比較（golden 832 件・生成入力 1,000 件・範囲の実ソース 115 ファイルで診断の差 0）は、本番の判定と診断が変わらないことを支える。
- 生成器の `--check`、A-L の公理の監査、既定の `lake build` の結果は記録のとおりと読んだ（再実行していない）。

## 判定の条件

1. 重 1: 別試行の証明書で受理した定義と鍵を記録し、束の受理に数えるかを設計者が決める。数えるなら C3・C4 に例外を書き、手順を再現できる形で残す。
2. 重 2: 受理 550 をリポジトリと実入口へ接続する作業（`catalog.json`・`deferred`・証明書・演算子表と上限）をこの単位で行うか、別の単位にするかを取りまとめが決めて記録する。別の単位にするなら、群 C の締めの条件「未受理 0」と README の決定 (c) の確かめをその単位へ移すことを明記する。
3. 中 1・中 2: 止める条件と決定の範囲についての取りまとめの判断を記録し、設計書（01-12・07-04・02-05）と C2 を今の実装に合わせる。
4. 中 3・中 4: 恒久の試験を足し、最終の状態の倍率 1 の対照を記録する。

## 処置の確認

確かめた対象は、同じ作業木の処置後の未コミットの変更（README の 2026-11-23 の最後の決定、[記録](../r50/r50-c.close-b/results.md) の「レビューの処置」、`signatures.md` の C2〜C4、設計書 01-12・02-05・07-04、`StandardProofs.lean`・`CheckInput.lean`・`ProofRecheck.lean`・`StandardModel.lean`・`StandardBodyBundles/{Check,Inventory}.lean`・`catalog.json`・`bundle-certificates.json`、`formal/tests` と `tests/desugar_export` の新しい試験と台本、`scripts/check-formal.sh`）である。前回と同じく読むだけで、Lean・cargo・試験は走らせていない。カタログの前後の差だけは、HEAD の `catalog.json` と作業木の版を作業木の外で JSON として比べた。

### 判定

条件付きで可とする。重 1 は設計者の決定 (a) に沿って C3・C4 に例外と手順が書かれ、23 件は台本と表で再現できる形になった。重 2 は、`deferred` を空にし、カタログを作り直し、固定証明書を実入口に渡して、manifest・範囲の実ソースの期待を処理系の受理から更新した。中 1〜4 にも対応がある。ただし、処置が実入口に持ち込んだ上限と演算子の扱いが、決定と文書の書き方より広い（追 中 1・中 2）。処置後の全体の再照合も不足している（追 中 3）。

### 前回の所見への対応

| 所見 | 対応 | 確認 |
|---|---|---|
| 重 1 | C3・C4 に「標準本体の束の例外」、`standard_bundle_retry.py`・`StandardBundleCertificates.lean`、23 鍵の表 | 足りる。`usedOperations` を別試行の計数器の値のまま記録し、全操作数との照合の後に検査段を切り出すと定めた。前回の推定（計数器の値を切り出した長さへ合わせた）は、今の手順には当たらない |
| 重 2 | `deferred` 0 行、`catalog.json` の作り直し、`StandardProofs.attach`、決定 (c) の 25 件の照合 | 概ね足りる。追 中 1〜4 が残る |
| 中 1 | 01-12・02-05・07-04・C2 を改めた | 足りる |
| 中 2 | 決定 (c) と 07-04 に位置の規則、`test_result_annotations.py` の正負 | 足りる |
| 中 3 | `empty_list_length_proves_additive_identity`、`exported_match_result_annotations_follow_return_positions`、注釈の正負、`list-contrast`・`refinement-contrast` | 足りる。`check-formal.sh` に注釈の正負を加えた。束の検査は追 中 4 |
| 中 4 | 倍率 1 の対照（16 本中 10 本が停止） | 足りる |
| 軽 1〜4 | 記録と 07-04 | 足りる |

### 依頼の三点

**固定証明書を誤った定義へ付けられないか。** 誤った定義へ付けても、健全性は損なわない（読んで確定）。`attach` は証明書の鍵を `[0, 位置] ++ 本体からのパス` に置くだけで、実入口と `ProofRecheck` が、その位置の定義から再計算した前提とゴールで検査する。表はカタログの SHA-256（`V19.standardCatalogDigest`）と照合し、本体名と採取鍵の重複を拒否し、各鍵の操作数が 40,960 以下であることを確かめる。一方で、位置は `attach` の時点の `input.definitions` から、実装のメンバーでない範囲内の定義を数えて決める。この数え方が準備後の関数の番号と一致することは、型の上では保証されていない。一致しなければ、受理されるはずの標準本体が拒否される（偽の拒否）。この方向の退行を捕まえる負例（表の本体名の入れ替え、位置のずれ）はない（追 中 4）。

**利用者の入力の鍵と衝突しないか。** 利用者の定義の名前が標準本体の鍵と重なる入力は、準備で `standard function binding overlaps a program definition` として拒否する（`CheckInput.lean` の既存の検査）。`attach` は利用者の入力の `logicCertificates` と固定証明書を合わせて `LogicCertificateEntry.validate` を通すので、同じ鍵の証明書があれば入力全体を拒否する。比較の再検査の `withCertificates` は固定証明書を優先し、`validateSelection` はその鍵の応答の照合を飛ばす。固定証明書は検査されるので健全性は保たれる。ただし、比較では、同じ鍵への Rust の応答が使われずに残る。衝突を拒否する経路の固定例はない。

**カタログの作り直しで判定が変わっていないか。** HEAD と作業木の `catalog.json` を比べた。定義は 552 行で鍵の集合は同じであり、変わった本体は 14 行だった。どれも前回まで受理待ちだった 22 定義に含まれる。差はすべて型の注釈（`matchE.ret`、束縛の型、構成子・レコード・`Refinement.check` の型実引数、data の型実引数）で、本体の構造の差はない。最上位の欄で変わったのは `records`（空から Range の 3 レコード）だけで、`operators` などは同じである。したがって、カタログの本体の側からは、前回までに受理していた標準本体の判定は変わらない。ただし、次の追 中 2・中 3 の経路で、利用者のプログラムの判定が変わりうる。

### 追 中 1　固定証明書の例外と 40,960 の上限が、利用者のプログラムの実入口と比較にも入り、比較では 10 倍になる

`<repo>/formal/Benitoite/Exchange/StandardProofs.lean` の `limit`・`attach`（63 行）、`CheckInput.lean` の `addBundledBodies`（2359〜2360 行）、`CertificateScan.lean` の `comparisonInput`（35〜42 行）、`signatures.md` の C3 の「標準本体の束の例外」。

`attach` は、利用者のプログラムを検査する実入口でも、選んだ標準本体に固定証明書を付け、その定義の `proofSteps` を 40,960 にする。固定証明書には、決定 (a) の 23 件の別試行の証明書も含む。決定 (a) は「束の検査（標準の本体）に限って受理に数える。利用者のプログラムの比較は今の定めのまま」とし、C3 の例外も「利用者のプログラムの比較には、C3 の全操作の計上を適用する」と書く。利用者のプログラムの中の標準本体がどちらに当たるかを、決定も C3 も書いていない。決定 (c)（manifest の 25 件などの受理）はこの経路なしには満たせないので、実装の方向は妥当である。それでも、文書の上では例外の範囲を超えている。

さらに、`attach` の値は定義の明示の上限として入る。比較の `comparisonInput` は明示の上限にも倍率を掛けるので、倍率 10 の比較では、これらの標準本体の上限は 409,600 になる（読んで確定）。記録の「束と実入口で同じ 40,960 操作を指定する」と合わない。束の検査は倍率を掛けない経路で 40,960 を使う。

修正案: 利用者のプログラムの実入口と比較で、標準本体に固定証明書と 40,960 を使うことを、設計者の決定 (a) の範囲として確認し、C3 と 07-04 に書く。比較で倍率を掛けないなら `attach` の上限を倍率の変換から外し、掛けるならその値を記録と C3 に書く。

### 追 中 2　精密な加算への切り替えが、鍵の名前で利用者の定義全体に及ぶ

`CheckInput.lean` の `bundleOperators` と、その呼び出し（2627 行）、`StandardBodyBundles/Check.lean` の `readMaterial`。

標準本体の閉包に `stdlib:Benitoite.Test.Property.listOfLengthFrom` が入ると、正規名の準備は演算子の表の `%Integer.add` を `%Integer.add.refined` に置き換える。表はプログラム全体で一つなので、利用者の定義の `+` も精密な結果型で型付けされる（`ownInput` で元の表を使うのは、提出した組込みの照合だけである）。精密な加算の応答は基の加算と同じで、結果型の篩は真の事実なので、健全性は損なわない。また、この標準本体は前回まで受理待ちで、それに到達するプログラムは準備で拒否されていた。そのため、前回までに受理していたプログラムの判定は変わらない（読んで確定）。

一方で、利用者のコードの Lean での型付けが、ある標準関数に到達するかどうかで変わる。この規則は鍵の名前で書かれており、01-12・07-04・02-05 のどこにも書かれていない。

修正案: 精密な加算を標準本体の定義だけに使えるかを調べ、できるならそうする。できなければ、利用者の定義にも及ぶことと、その理由（基の加算と応答が同じこと）を 07-04 に書き、判断を記録する。

### 追 中 3　処置の後の全体の再照合が記録にない

記録の「最終状態の検査」は、既定のビルド、A-L、公理、走査の生成器、照会と再検査、固定例、Rust の lib と二つの統合試験、範囲の実ソース、決定 (c) の 25 件を挙げる。処置は実入口の準備（固定証明書、精密な加算、`records`）とカタログを変えた。それなのに、前回実施した交換の固定例の 9 系統（`test_<対象>_exchange.py`）、golden の Lean の前後比較（前回の 828 件）、batch3 の k3 以外の組、batch4 は、処置後に再実行した記録がない。

とくに `StandardBodies.select` は、標準本体を一つでも選ぶと、カタログの全レコード（今は Range の 3 レコード）を返す（`StandardModel.lean` 191 行）。`addBundledBodies` は、これを利用者の入力の `records` の後ろに重複の確認なしで連結する（`CheckInput.lean` 2359 行）。Range のレコードを使う入力（`testdata/stdlib/range.bnt`、`tests/desugar_export/batch3/range.bnt`、`batch4/checked-lists.bnt`、`opaque-wrapper-*`）で、利用者の書き出しが同じレコードを持つ場合に、重複による拒否か読み替えが起きないかは確かめていない（机上。再現していない）。

修正案: 処置後の版で、交換の固定例の 9 系統、batch3 の全組、batch4、golden の Lean の前後比較を走らせ、受理が減った入力がないことを記録する。Range のレコードを使う入力が受理されることを確かめ、必要なら重複を除く。

### 追 中 4　固定証明書の取り違えと衝突を捕まえる試験と、束の検査の自動実行がない

記録の作成時の関門の表の「固定証明書と束」は「誤った定義への証明書の付け替え、操作数・演算子・カタログの食い違いで失敗する」とする。`StandardBundleCertificates.lean` の `check`・`production` は手で走らせる台本であり、`lake build`・`check-formal.sh` のどちらからも呼ばれない。付け替えや衝突の負例もない。

修正案: 束 1〜8 の `check` を `check-formal.sh` か既定の試験に加える。負例を固定する（表の本体名の入れ替えで偽の拒否になる、利用者の入力が固定証明書と同じ鍵の証明書を持つと拒否する、表のカタログの SHA-256 の不一致を拒否する）。

### 追 中 5　決定 (c) の 25 件のうち 4 件が型検査で拒否され、扱いが決まっていない

記録の「決定 (c) の検査」。受理は 11 件、並行の操作による読込みの拒否は 10 件で、残る 4 件は準備を通った後に型検査で拒否された。`json-pure-depth-array`・`json-pure-depth-object`・`json-pure-same` の `PureJson.Strings.readFrom (fn:734)` と、`opaque-wrapper-key` の `structuralKeys (fn:43)` である。10 件は J70-8 と 2026-11-23 の決定 (d) に合う。4 件は処理系が受理するプログラムの利用者の定義なので、P1 の候補である。単位の表の R50-L.06as の行は、準備の後に拒否される 6 定義（`k4` の fn:48・49、`g3` の fn:44・46・50、`opaque-wrapper-key` の fn:43）を「群 C の締めで受理を確かめる」とする。記録は fn:43 の拒否が続くことだけを書き、他の 5 定義の状態と、新しく現れた fn:734 の扱いを書いていない。

修正案: 4 件と 6 定義を、群 C の締めで直すか、P1 の候補として後へ渡すかを取りまとめが決め、記録する。

### 軽 1　証明書待ちの許容の一覧が古い

`<repo>/formal/tests/test_range_sources.py` 65〜68 行の `DIRECT_GAPS` は、`standard body awaits a certificate` の鍵として `Benitoite.Scope.checkEndpoint` と `Benitoite.Test.Property.integer` を残している。入力ごとの期待（`expected.json`）が拒否を許さなくなったので、試験の判定は弱まっていない。ただし、分類の表としては実態と合わない。二つの鍵を除く。

### 判定の条件

1. 追 中 1: 利用者のプログラムの実入口と比較で固定証明書と 40,960 を使うことを、設計者の決定 (a) の範囲として確認し、比較での倍率の扱いを決めて、C3・07-04 に書く。
2. 追 中 2: 精密な加算の切り替えの範囲を決め、文書に書く。
3. 追 中 3: 処置後の版で、交換の固定例、batch3・batch4、golden の Lean の前後比較を記録する。Range のレコードの重複を確かめる。
4. 追 中 4・中 5: 束の検査の自動実行と負例を加え、決定 (c) の残る 4 件と L.06as の 6 定義の扱いを記録する。
