# RV-R50-L.06ap-b 交換と実入口の P1・弱め方の独立レビュー

対象は作業木 `<repo>`（ブランチ `m014/r50-l.06ap`、HEAD `d9b27306da4dafc5c7507b8ff58a4b37b783a754`）、基準は群 B の受け入れ `29802d4a8`。担当 b（交換と実入口の P1、弱め方）として差分を読み、確かめたい二点だけを別機の Lean で探った（「探りの記録」）。作業木のファイルは本報告のほかに変えていない。手元では `lake`・`cargo`・`python3 formal/tests/...` を走らせていない。

## 判定

**条件付きで可**。L.06aq の二つの広げ方（標準の取得関数の取り込み、範囲付きの操作の頭の `rangeImageTel`）は、読んだ範囲で検査を外しておらず、`head_sound` は同じ `.opRanges`・`.opDictsRanges` を導く。実入口の準備（602 鍵の照合、カタログの埋め込みと照合、範囲の規則の抽出）にも、値・義務を黙って落とす形は見つからなかった。一方で、群 C の受け入れの根拠とする固定の試験と比較の状態に、次の条件が残る。

1. 重-1 を処置する（固定例の corpus 19 の必須欄 `ret` の欠落。digest の更新だけでは独立の固定例が読者を通らない）。処置の後に、`formal/tests` の固定例の試験を try 以外も全メソッドで実行し、結果を記録する。
2. 中-1 の P1 の正負例（`request-in`・`ranged-valid`・`ranged-rejected`）を、期待を固定した恒久の検査として置くか、置く単位と時期を計画に書く。
3. 中-2・中-3 の残り（証明書待ちの分類の根拠、manifest の準備拒否 34 入力と区間の版の差による全比較の不成立）を、群 C の受け入れの記録の申し送りに明示し、設計者の了承を得る。
4. 中-4（範囲付きのメソッドの頭）の再現を確かめ、再現すれば操作の頭と同じ処置をする。

重は 1 件（重-1。別機の探りで再現した）、中は 4 件である。

## 所見

### 重-1 独立の固定例が corpus 19 の必須欄 `ret` を持たず、digest の更新の後も読者で拒否される（再現した）

- 箇所: `formal/tests/batch2-exchange/corpus.json`（`opDicts` 4 箇所）、`formal/tests/batch3-exchange/corpus.json`（`opDicts` 4・`methName` 4）、`formal/tests/batch4-exchange/corpus.json`（`opDicts` 6・`methName` 5）、`formal/tests/named-exchange/corpus.json`（`methName` 1・`funDicts` 1）。読者は `formal/Benitoite/Exchange/Syntax.lean` の `decodeExpr`（`opDicts`・`funDicts`・`methName` の分岐）。
- 問題: L.06i3（`90c210ab4`）が三つの構成子に必須の `ret` を加え、corpus の版は 19 のまま変えなかった。上の固定例は `ret` を持たない。L.06aq はこれらを含む 21 ファイルの `standardTable.digest` だけを更新し、実行したのは `test_try_exchange.py`（try の固定例は三構成子を含まない）だけである。L.06i3 の後は全固定例が digest の不一致で先に拒否されていたので、`ret` の欠落が隠れていた。
- 根拠: 上の件数は固定例の JSON を数えた値（`ret` を持つ出現は 0）。L.06al の記録（`r50-l.06al/results.md` 199 行）では named・batch2〜4 の試験がすべて OK だったが、その後の i3 で読者が変わった。六入口と同じ `StandardDocument.readInputs` に固定例を渡すと、batch2・batch3・batch4 は `missing opDicts field: ret`、named は `property not found: ret` で拒否され、batch5・extensible・try は読めた（「探りの記録」の 1）。
- 影響: `scripts/check-formal.sh` が呼ぶ `test_named_exchange.py`・`test_batch2/3/4_exchange.py` の正例は、六入口の読み取りで失敗する（試験の台本そのものは手元の制約で走らせていない）。L.06ap・aq の「新版六入口の正例」の根拠は try の固定例だけになっている。版を変えずに形を変えたため、旧形の corpus 19 は版でなく欄の欠落で拒否される（拒否はされるので弱めではない）。
- 修正案: 固定例の三構成子に、手書きの期待と同じ根拠（宣言の依存列）から `ret` を書き足し、`named-exchange/README.md` の欄の表にも `ret` を加える。期待は Rust や Lean の出力から作らない。版を据え置く判断なら、その理由を i3 の記録か 07-04 に一文で書く。処置の後、全固定例の試験を走らせる。

### 中-1 L.06aq の P1 の正負例に、期待を固定した恒久の検査がない

- 箇所: `crates/benitoite/tests/desugar_export/named.rs`（`effect-issuers-and-range` の書き出し、`ranged-valid`・`ranged-rejected`）、`crates/benitoite/tests/desugar_export/scope_tables.rs`（`request-in` の書き出し）、`scripts/check-formal.sh`。
- 問題: 二つの書き出しは Rust の側で正例の型検査と負例の E0519 を確かめるが、Lean の入口へ渡して結果を照合する台本・試験がリポジトリにない（`git grep` で `effect-issuers-and-range`・`request-in` を読む Python・シェル・Lean は 0 件）。L.06aq の受理と拒否は、作業者の一時の採取と一時台本（`EntryHeads.lean` の追記）による一回の実行だけが根拠である。負例の拒否理由は `type or certificate check failed`（位置 `[0,0,1]`）という一般の文言で、範囲の被覆で拒否したこと（`effCovers=false`）は一時台本の出力でしか示されていない。
- 影響: 取り込み関数の取り込みや `rangeImageTel` が後で退行しても検出されない。負例が別の理由（たとえば署名の誤り）で拒否されるようになっても成功に見える。
- 修正案: 次のどちらかを置く。(a) `check_named.py` に二つの書き出しを六入口（少なくとも `surfaceCheck`）へ渡す段を加え、`ranged-valid`・`request-in`・発行と差し引きの 4 例は `{"ok":true}`、`ranged-rejected` は終了 1 と位置を固定し、範囲の被覆の失敗を区別できる診断（例: 拒否の理由に被覆の不足を含める）で照合する。(b) Lean の `#guard` の例として、`ranged-rejected` と同形の最小入力で `CheckCompare.effCovers = false` と実入口の拒否、取得関数の重複（`standard accessor overlaps a program definition`・`must identify one constructor field`）の拒否を固定する。どちらも置かないなら、置く単位（R50.18 など）を計画に名指しする。

### 中-2 証明書待ちの 22 行の分類が、一般の拒否の文言だけに依っている

- 箇所: `formal/Benitoite/Exchange/StandardBodyBundles/Check.lean` の `check` の手順 3、各 `BundleN.lean` の `deferred`。
- 問題: `deferred` の行は、項目ごとの判定で拒否された理由が `type or certificate check failed` と一致することだけで「証明書待ち」と分類される。この文言は型の検査の失敗一般を含むので、証明書を足しても受理されない行（Lean の規則・標準モデルと Rust の差）と区別できない。束 7 の `fn:916` だけは固定の証明書 2 件で受理する根拠がある（L.06ak「束 7 の証明書」）が、残る 22 行には、案内の問い合わせのどれが拒否されたか、証明書で閉じられる形か、の記録がない。
- 影響: 弱めではないが、22 行は処理系が受理する標準の本体を Lean が受理しない P1 の候補であり、「証明書を待つ」という分類が根拠を持たないまま後続の単位（L.07a・L.07b・R50.09）へ渡る。L.06ap の完了条件の「全宣言・本体」は満たしていない。
- 修正案: 群 C の受け入れの記録で、22 行を「未受理（理由未分類）」として申し送り、L.07a の照会で各行の拒否された問い合わせの位置と種類を記録することを完了条件にする。束の検査に、拒否された項目が証明書の不足で止まったか（含意の照会の失敗か）を区別する診断を足せるなら、`deferred` の判定をそれで行う。

### 中-3 処理系が受理して Lean が準備で拒否する入力が、群 C の申し送りから漏れている

- 箇所: `crates/benitoite/tests/desugar_export/exchange-manifest.json` の `preparationRejected`（34 項目。named 2、programs 32。原因は `refined result`・`Http.sendIn`・`Scope.ScopeError.At`）と `batch3/manifest.json` の `k3`。分類の表は `formal/tests/test_range_sources.py` の `STANDARD_GAPS`・`DATA_GAPS`。
- 問題: これらはゴールデンの実プログラムで、処理系が受理し、Lean の実入口が準備の段（`builtin signature disagrees with the standard table` など）で拒否する。基準でも同じ 34 項目があり、計画（`r50/detail.md` 3.3「表層準備と表層分類」）は R50.05/.08/.10/.15 へ戻すとしている。L.06ap の「群 C のレビューへの申し送り」9 点には現れず、L.06 で正規名の準備（602 鍵の検査器、標準データの写し）を変えた後に、拒否が残るか・消えたか・原因が変わったかは確かめられていない（全比較は未実施）。
- 区間: Lean の区間の読者は埋め込み Surface 18、Rust の書き出しと Python の区間の台本は 17 であり、Lean は 17 を明示的に拒否する（`formal/Benitoite/Interval/ExchangeExamples.lean`）。したがって今の HEAD では `scripts/check-formal.sh` の区間の比較は成立せず、全比較を群 C の受け入れの根拠に引けない。これは L.06ap の申し送り 4 に書かれている。
- 修正案: 群 C の受け入れの記録に、34 項目の P1 の残りと担当の単位、HEAD での状態が未確認であることを書く。区間の版の差と合わせ、全比較が成立するまでの単位（R50.13・R50.16b・R50.18 など）を名指しし、設計者の了承を得る。

### 中-4 範囲付きのメソッドの頭に、`ranged-valid` と同じ落ち方が残る（机上の反例、再現は未確認）

- 箇所: `formal/Benitoite/Release/Refinement/Surface/CheckArguments.lean` の `head` の `.methName … , .method …` の分岐（`q.atoms.all (fun a => decide (a.instR rs ∈ q.atoms))`）と、`head_sound`・`head_result_support` の同じ分岐。
- 問題: L.06aq が操作の頭で外した「有限支持の全原子の像が一覧にある」という要求が、メソッドの頭に残っている。処理系は型クラスのメソッドに範囲パラメータを許し（`crates/benitoite/src/typeck/traits/impls.rs` の `same_ranges`、02-05「実装の検査」）、書き出しもクラスの表のメソッドの見出しを `ranged_header` で書く（`exchange.rs` の `named_class_tables`）。`StandardDocument.materialize` は `methName` の範囲引数についても入力が選んだ組込み表の原子の像しか候補に加えないので、`ranged-valid` で像を持たなかった `Http.Connect` の `rvar:0` の原子は、範囲付きのメソッドの呼び出しでも像を持たない見込みである。
- 机上の反例: `ranged-valid` の操作 `fetch[range R: path](path: Scope.PathIn[R])` と同じ署名を型クラスのメソッドとして宣言し、実装を一つ与え、`Scope.PathIn["/data/**"]` の値でそのメソッドを呼ぶプログラム。処理系はこれを受理する見込みで、Lean の実入口はメソッドの頭で `call signature is invalid` として拒否する見込みである。処理系での受理と Lean での拒否は、どちらも実行していない。
- 修正案: 再現を確かめたうえで、メソッドの頭も `rangeImageTel q.atoms rs ms.tel` に揃え、`head_sound` の同じ分岐を `operationRangeTel_checked` で書き直す。再現しない場合は、範囲付きのメソッドの呼び出しを固定の正例として置き、その理由を記録する。

### 軽-1 標準の取得関数の取り込みが、標準名でない準備でも走る

- 箇所: `formal/Benitoite/Exchange/CheckInput.lean` の `prepareCheckedParts`（`let importedAccessors ← standardAccessors s.accessorKeys`）。
- 問題: `standardNames = false` の準備（`prepare`。今は例の検査だけが使う）でも、`StandardModel.dataRows` の構成子名で取得関数を登録する。この経路の `cons` は標準の構成子を持たないので `checkGeneratedFunctions` の条件は空になり、呼び出しは頭で引けず拒否される。健全性は損なわないが、意図しない経路で行が増える。
- 修正案: `if standardNames then standardAccessors s.accessorKeys else pure []` とするか、`standardNames = false` で `accessorKeys` が空でないことを拒否する。

### 軽-2 `StdlibInput` の JSON が `accessorKeys` を落とす

- 箇所: `CheckInput.lean` の `instance : ToJson StdlibInput` と `canonicalDocuments`。
- 問題: 準備の材料の欄を JSON に書かず、`canonicalDocuments` だけが手で写し直す。今の経路では正しいが、`StdlibInput` を JSON で往復する経路を将来足すと黙って空になる。
- 修正案: 欄の注釈に「JSON で往復しない」ことと写し直す箇所を書くか、往復で欄を保つ。

### 情報

- `rangeImageTel` は `Tel.Support` と同じ位置（引数型・結果型・入れ子の型・潜在効果・Fail の型・`dependentFn`）を辿り、`rangeImageTel_sound`・`operationRangeTel_checked` を経て `functionRangeTel q rs t = rangeTel rs t` と支持を得る。`head_sound` は変更前と同じ `.opRanges`・`.opDictsRanges` の構成子を適用しており、規則を弱めていない。関数名の頭（`funName`・`funDicts`）は元から全原子の要求を持たず、操作の頭がそれに揃った。
- 標準の取得関数: `standardAccessors` は鍵ごとに構成子と位置がちょうど一つであることを要求し、取り込んだ行は `uniqueKeys m.accessors`、関数・tester との重複の明示の拒否、標準関数の束縛との重複の既存の拒否を受ける。登録した行は `checkGeneratedFunctions` で `AccessorOk` を検査される。標準の record の欄に篩・範囲付きの型はない（カタログの `data` を走査した）ので、`accessorDecl` の署名と処理系の取得関数の型の差は生じない。カタログの取得関数の 108 鍵と `StandardModel.dataRows` の対応は「探りの記録」の 2。
- 602 鍵: `prepareCheckedParts` は `expectedNames`（カタログの対象内の行・内部 18 行・`Map.replaceValues`）と完成表の名前の集合の一致、重複の不在、全名の登録、効果の所属の一致を検査する。`withStandardCatalog` は対象内の行に変換できない型やクラス制約があれば拒否し、`formedMaterials` の絞り込みで行が落ちることはない。
- 範囲の規則: `standardRangeRules` は範囲引数のない行に `any` 以外を置けば拒否し、範囲引数のある行だけを残す。`standardRangeAdmits_sound` が規則を手書きの仕様 `ScopeSignatures.admitsR` に結ぶ。
- カタログ: `StandardSource.lean` の `sha256sum` の照合は、ファイルと `StandardDigest.lean` の定数の一致だけを確かめる。Rust の書き出しは同じファイルを読み、書き出す行ごとに署名・data・効果がカタログの行と等しいことを assert する（`catalog.rs` の `export`）ので、使われる行のずれはそこで止まる。
- 旧読者の撤去と Rust の試験: `test_batch3_exchange.py` の `check_rust` の削除は `check_batch3.py` の b3 と重複していた経路の整理であり、件数・不一致・manifest の照合は残る。`desugar_export` の差分で消えた assert は、名前を添えたより強い assert か、外部関数の受理（R50.10）に伴う期待の変更に置き換わっている。try の `surfaceCheckAll` の `matched=12` は、11 定義と標準から準備した実装 1 件の和である（L.06al の記録）。
- 本体の束: 台帳は採取 552、割当 550、対象外 2（`Http.serve`・`serveLoop`。依存は `TaskGroup.open`・`TaskGroup.spawn`）であり、Rust 側の `STANDARD_OUTSIDE_PRIMITIVES` とカタログの `outside` の 7 名が一致する。束の期待の件数は束のファイルから数え、出力から作っていない。束の入力は `accessorKeys` を空で作るので、L.06aq の標準の取得関数の取り込みの経路は束では検査されない（中-1）。

## L.06ap の申し送り 9 点の判定

| # | 判定 |
|---:|---|
| 1 | 後の単位へ渡すことに同意する。ただし分類の根拠は中-2 のとおり弱く、受け入れの記録では「未受理 22 行」として扱う。束 7 の固定の証明書 2 件は、証明書を外した対照の拒否があり、条件を弱めていない。 |
| 2 | 残る。`originalTable B B₀` と `B₀` での実行の同値は未証明であり、主な定理の言明の側の義務として担当 a の判定に委ねる。交換の側では、生成名の不在の照合を外す変更は見つからなかった。 |
| 3 | 残る（軽）。`formedBlock` は `partial def` であり、実入口の定理は成功を前提にするので健全性は損なわない。従来の `Block.toSurface` との一致が未証明なので、`desugarDiff` が比べる項と実入口が検査する項が同じである保証はない。 |
| 4 | 残る。中-3 のとおり、今の HEAD では区間の比較が成立せず全比較を引けない。 |
| 5 | 解けた。L.06aq が `formal/README.md` の「状態」「検査」を新版に直した。 |
| 6 | L.06aq で局所に解けた。恒久の検査がないことは中-1。 |
| 7 | 解けた。照合の意味は「情報」のカタログの項のとおり、ファイルと定数の一致である。 |
| 8 | 解けた。範囲引数のある `any` 12 行と `covers` 2 行は、`standardRangeAdmits_sound` で手書きの仕様に結ばれる。 |
| 9 | 解けた。「情報」の 602 鍵の項のとおり。 |

## 探りの記録

1. 固定例の読み取り（`FixtureRead.lean`、scratchpad に置いた一時ファイル）。HEAD の既定ビルドの後、七つの固定例の三文書を `V19.loadStandardDocument` と `StandardDocument.readInputs`（`surfaceCheck`・`desugarDiff` の `main` と同じ呼び出し）に渡した。`lake env lean -M 12288 --run` は終了 0 で、次を出力した。再現した。

   ```text
   tests/batch2-exchange: read error: …SurfaceDef.body: missing opDicts field: ret
   tests/batch3-exchange: read error: …SurfaceDef.body: missing opDicts field: ret
   tests/batch4-exchange: read error: …SurfaceDef.body: missing opDicts field: ret
   tests/batch5-exchange: read ok, inputs=1
   tests/extensible-exchange: read ok, inputs=1
   tests/named-exchange: read error: …SurfaceDef.body: property not found: ret
   tests/try-exchange: read ok, inputs=1
   ```

2. 標準の取得関数の対応（`AccessorProbe.lean`）。`standardAccessors` と同じ表（`StandardModel.dataRows` の構成子の `accessors`）を写し、カタログの `keys` の `accessor` 108 鍵の各々について、一致する行がちょうど一つか、位置がカタログの `source` の `#accessor/N` と等しいか、構成子が `StandardModel.constructors` にあり位置が欄の数より小さいかを確かめた。`lake env lean -M 12288` は終了 0、`catalog accessors identified=108 unidentified=[] indexMismatch=[] modelRows=108 modelOnly=[]`。標準の取得関数の全件が取り込みの経路で一意に決まる。

既定ビルドは別機の作業木ごとの写しで `lake build` を一度行い、終了 0、`Build completed successfully (2721 jobs).`（実行 2,617 秒）であった。中-4 の机上の反例は、処理系の書き出しを作れないため再現していない。
