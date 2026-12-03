# K10.14 の結果

基準は `2a659ff5e8f74ad8a2e1f0a8baa5271e6fd42719`（`m014/k10.14`）。旧版は `4e3d2af6c48dd17ba2e59499058dd01acb0c605e`、書き出しを修正したコミットは `252468591cd891c6005d479246f0d394ee8cb7b3` である。ここでの修正後の対照は取り込み後の基準を使う。Lean は手元でビルド・実行していない。

## 案 A 適用後の 57 スロット

再開時の HEAD は `58ebbe0768a321eea9646c6490884b9591bb601e`。前の追査で位置を特定した 57 スロットのうち、15 件は Lean が交換の式から再構成する。残る 42 件は `structuralKeys` のスロットであり、Lean は再構成しないが、テストの実入口で受理した。案 A に従い、後者は `notRebuiltLeanAccepted` として別に数え、欠落にも再構成にも含めない。この 3 本体での欠落、未確認、実入口待ちはいずれも 0 件である。

| 入力鍵と本体 | 再構成 | 再構成せず受理 | 実入口 |
|---|---:|---:|---|
| `golden / testdata/syntax/f02_bindings.bnt`、`increment` | 1 | 0 | 通常の `formal-check` を別機で両側が受理 |
| `golden / testdata/warnings/width-arithmetic.bnt`、`f` | 1 | 0 | 同上 |
| `golden / testdata/test/opaque-wrapper-key.bnt`、`structuralKeys` | 13 | 42 | 既存の `formal_plan.py _surface` によるテストの公開済み交換 |

mpgz690edgew の `58ebbe076` の実行は終了 0。単独の `surfaceCheck` は `result.ok = true`、一括の `surfaceCheckAll` は `structuralKeys` の `fn:43` に対し `matched: 1`、準備失敗・対象外・不一致は 0。二入口とも追加照会、証明書の拒否、比較上限での停止は 0 だった。[受理証拠の台帳](evidence/lean-acceptance.json)には、鍵・本体・入口と、元の JSON を圧縮して保管した原報告の場所・非圧縮時の SHA-256 を記す。[57 件の位置台帳](evidence/slot-positions.json)は 42 件をこの報告に結ぶ。実入口の受理は再構成の根拠に使わず、15 件と 42 件を分ける根拠は次節の Lean の規則に置く。

共通 writer の採取を有効にした時だけ、式の `NodeId` と元位置を表層のパスに結ぶ。採取の目印は三文書を組み立てる前に除く。台本はスロット番号と writer の引数位置を突き合わせ、`Desugar.lean::directCallee`・`Expr.argValueOf?`・`Exprs.argPlan` の分岐を表層の式で判断する。値のまま渡す形は、鍵、元ソースの SHA-256、宣言の元位置、書き出した三文書の SHA-256、三文書内の定義と実入口の原報告がそろった場合だけ受理済みとする。原報告の SHA-256 が異なる場合や、指定した本体が実入口で受理されなかった場合は台本を失敗させる。証拠を渡さない場合や、受理を記録した本体と異なる場合は `awaitingLeanEntry` とする。元位置や値の経路自体が結べないものは引き続き `unconfirmed` である。

## 前の追査と Lean の規則

前の追査では 57 スロットをすべて表層 JSON の位置に結んだ。15 件では同じ関係を Lean が再構成した。残る 42 件はいずれも直接呼び出しに値のまま渡るリストの要素にあり、当時の判定では欠落とし、残りの走査に進まなかった。42 件を欠落とした根拠は関係の再構成の不在であり、Lean の拒否や P1 の違反を観測したわけではない。

| 入力と所有者 | 交換の形 | 関係 | 再構成 | 再構成しない |
|---|---|---|---:|---:|
| `syntax/f02_bindings.bnt`、`increment` | `Pair(x, 2)` の第 1 引数 | `v = x` | 1 | 0 |
| `warnings/width-arithmetic.bnt`、`f` | リストの第 1 要素。第 2 要素は減算式なので、直接の呼び出しでもリスト式を評価する | `v = 18446744073709551615` | 1 | 0 |
| `test/opaque-wrapper-key.bnt`、`structuralKeys` | `Pair` の第 1 引数。CheckedLength 5、CheckedIndex 4、NonEmptyList 4 | 前二者は各構成子の判定の同値、後者は長さの等式 | 13 | 0 |
| 同上 | `Assert.equal` の第 2 引数と `Set.fromList` の第 1 引数の、値だけのリスト 9 箇所 | 構成子の判定の同値 29、長さの等式 13 | 0 | 42 |
| 合計 | 3 入力・3 本体 |  | 15 | 42 |

[57 件の位置台帳](evidence/slot-positions.json)には入力鍵と SHA-256、所有者の元位置、`call` とスロット番号、要素の `NodeId`・元位置、表層のパス、値の式、採った義務と述語、規則を記録した。前回の [未確認の証拠](evidence/unconfirmed-golden.json) と再採取を同じ検査内の `call`・スロット番号・元位置・述語・義務番号で突き合わせた。57 件とも採用した型の経路に葉があり、確定したスロット型とその義務の `from` が等しい。

### 再構成する 15 件

[CheckInfer.lean の `inferExprFuel`](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean) は `.conCall`・`.list` の要素列を `inferExprsFuel` の `.related` で処理する。[CertificateDraftInfer.lean の `ClosedInfer.inferExprFuel`](../../../../../formal/Benitoite/Release/Refinement/Surface/CertificateDraftInfer.lean) にも同じ分岐がある。直接呼び出しであっても、値でない要素を含むリストは `Expr.argValueOf?` が値を返さず、`args.evaluated` に残る。`width-arithmetic.bnt` の第 2 要素の減算と `opaque-wrapper-key.bnt` の `Map.fromList` に渡す `Pair` のリストがこれに当たる。各 `Pair` の引数には、構成子呼び出しの要素列の規則が別に適用される。

[CheckValueBinding.lean の `bindingAt?`](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckValueBinding.lean) は `Expr.valueOf?` から `local` またはリテラルの項を得て、`valueBindingType` により元の型へ関係を足す。整数（`UnsignedInteger64` を含む）の場合は等式、リストの場合は長さの等式である。data の場合は、標準カタログから形成した `CheckedLength` と `CheckedIndex` の各 1 構成子を [Convert.lean の `dataConstructors`](../../../../../formal/Benitoite/Exchange/Convert.lean) で得て、Rust の `finish_slot_values` と同じ構成子判定の同値を作る。[ValueBindingRelation.lean](../../../../../formal/Benitoite/Release/Refinement/ValueBindingRelation.lean)、[FieldRelationSyntax.lean](../../../../../formal/Benitoite/Release/Refinement/FieldRelationSyntax.lean)、[標準カタログ](../../../../../formal/Benitoite/Exchange/standard/catalog.json)

`LetBindingSource.relation?` と `completeLetType` は同じ `fieldRelation` を局所束縛の由来に基づいて作る規則であり、この 15 件の実引数・要素に適用する規則ではない。また `closeValues` は呼び出し結果からスロットを閉じる処理等を制御し、`operatorRelations` は演算の結果に関係を付ける候補を制御する。どちらも、リストを値のまま渡すかどうかを決める条件には含まれない。

### 再構成しない 42 件

[Desugar.lean の `Expr.argValueOf?` と `Exprs.argPlan`](../../../../../formal/Benitoite/Release/Refinement/Surface/Desugar.lean) は、要素がすべて `local` のリストを `.direct (.list …)` にする。9 箇所の呼出しの頭は実際の交換ですべて `primName` であり、`directCallee` が認める。 `Set.fromList` の 3 箇所は `callValues?` の成功から `E_CallDirectValues` へ進む。 `Assert.equal` の 6 箇所は第 1 引数が呼出しなので混在する `E_CallDirect` へ進むが、第 2 引数のリストは `args.evaluated` に入らない。どちらの分岐も対象のリストに `.list` 式の `inferExprsFuel .related` を適用しない。

代わりに [CheckInferCertificates.lean の `inferArg`・`inferElems`](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInferCertificates.lean) が、渡された `Val.list` を仮引数の型で検査する。`Val.var` は元の文脈の型を読み、篩の要求があれば述語を元の値に対して開く。新しい要素の束縛も、その束縛の値と元の局所の関係も作らない。証明書の採取側の `CertificateDraftInfer.lean::Inference.inferArg`・`inferElems` も同じである。実際の交換では両プリミティブの型引数に該当する関係を書いておらず、リストの `elem` の注釈には型自身の欄の制約または非空の制約だけがある。例として 17 行の `expected: [a, b, c, d, e]` の先頭 `a` はバイト 865–866、call 82 / index 0、義務 17 である。交換では `call.args[1].list.elems[0]` の `local` となり、要素の自己と元の `a` を結ぶ構成子判定の同値は作られない。

この差は候補を `related` にしても残る。別機の実入口での受理と再構成しない規則の両方を確かめたため、案 A の区分に入る。書き出し、Lean、比較の期待は変更しない。

### 別機の既存報告

mpgz690edgew の既存の `252468591cd891c6005d479246f0d394ee8cb7b3` の Rust CLI とビルド済み `surfaceCheck` の報告を読んだ。`f02_bindings.bnt` と `width-arithmetic.bnt` は Rust・Lean とも受理、`rechecked`、証明書の拒否 0、比較上限での停止 0。これは上の規則の照合を補助する証拠である。`opaque-wrapper-key.bnt` は `formal-check` が `main` を要求するため E0414、Lean 未起動。テスト本体の拒否には数えない。[原報告の指紋と結果](evidence/remote-slot-entry-summary.json)

### 別機でテスト本体を確かめたコマンド

[`opaque-wrapper-key.bnt` の一入力の三文書](evidence/opaque-formal/)は、ゴールデン writer と同じ `require_main=false` の検査の結果である。既存の `formal_plan.py::_exchange_inputs`・`_scope`・`_single_input` に手元で読ませ、`golden / testdata/test/opaque-wrapper-key.bnt` の一鍵、`structuralKeys` の一 `inScope` 定義、Rust の除外なし、対象外の標準宣言なしを確認した。ここでは Lean を起動していない。

mpgz690edgew では既存の `_surface` を使う。既定の `formal/.lake/build/bin` に同じ版のビルド済み `surfaceCheck` と `surfaceCheckAll` がある状態で、リポジトリの根から起動する。この手順ではテストのソースに `main` を足さず、`formal-check` の `main` を要求する入口も使わない。 `T`・`O`・`HEAD_ID` を置き換える。

```sh
set -eu
T='<tmp>'
O='<output>'
HEAD_ID='<full-id>'
B_WORK=2a659ff5e8f74ad8a2e1f0a8baa5271e6fd42719
test "$(git rev-parse HEAD)" = "$HEAD_ID"
K=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10.14
mkdir -p "$T" "$O"
test -x formal/.lake/build/bin/surfaceCheck
test -x formal/.lake/build/bin/surfaceCheckAll
CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$T/slot-run/formal-exchange" \
  cargo build --locked -p benitoite --features formal-exchange --example answer_proof_queries
CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$T/slot-run" \
  python3 -B scripts/check/formal_plan.py _surface \
  "$K/evidence/opaque-formal" "$O/opaque-surface" opaque-wrapper-key.bnt-
# 作業末の work は停止の処置を取り込み、再開した版で一度だけ実行する。
# CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$T/work-target" bash scripts/check.sh \
#   --level work --base "$B_WORK" --test desugar_export --test cli_process
```

`proof-report.json` と各回の原報告を残す。鍵と本体が一致し、準備の成功、単独・一括の表層入口の終端の採否、証明書の拒否・比較上限での停止を区別できることが確認条件である。終端が受理でも、スロットの再構成の有無の判定は変えない。既存の一入力の実行上限は各回 60 秒で、全回を要した場合は二入口で最大 6 分に書き出し・応答の時間が加わる。冷たいビルドの所要は不明。作業末の work は K10.13 の実績約 5 分を目安とし、冷たいビルドは別とする。

### 採取と残る範囲

今回の位置採取は手元の展開した写しだけで行った。[位置採取の差分](evidence/slot-origin-observation.patch)を example と共通 writer の写しに当て、既存の `instrument.py` で採った Rust の判定と突き合わせた。各入力は本節の三つのソースの `file` とし、`requireMain` は前二つが真、テストだけ偽、`verifyWriter` を真とした。 `K10_INSPECT_DIR` を新規の出力先にして、同じ example の JSONL と通常の三文書を保存する。位置採取から通常の corpus 行への差がないことを同じ入力で確認した。版をまたぐ数え上げ道具には今回の暫定の採取を入れていない。

この追査の時点では残りの母集団を走査せず、新しい回帰入力と採否も確定しなかった。それ以前の固定対照、ゴールデン 832 入力の検査、リストの停止と clippy の記録は以下に残す。

## 固定の対照

[既知の 8 入力](../k10-p.01/evidence/bindvar/)を変更せず、旧版・修正後とも通常の型検査に通した。通常の writer と同じ入力・網羅性の JSON が、位置を採った場合にも得られることを各入力で比較した。所有者のソース・宣言の位置、束縛文のバイト位置、表層の JSON のパスで新旧を対応させる。検査内の整数 ID は同じ検査の義務と束縛を結ぶためだけに使った。

| 形 | 旧版の欠落本体数／束縛数 | 修正後の欠落本体数／束縛数 |
|---|---:|---:|
| v01 リテラル | 1／1 | 0／0 |
| v04 別名 | 1／2 | 0／0 |
| v05 負の数 | 1／1 | 0／0 |
| v06 真偽値 | 1／1 | 0／0 |
| v07 `shadow` | 1／1 | 0／0 |
| v02 明示注釈、v03 算術、v08 直接渡し | 0／0 | 0／0 |
| 合計 | 5／6 | 0／0 |

6 束縛はいずれも採用した義務の `Binding` の前提にあり、義務番号は各検査の 0 である。v07 では後続が読む `shadow` の型だけを確定件数とし、先行する右辺 0 の束縛は数えなかった。v03 の算術の関係は元の型にあり、新たに局所へ足した関係ではない。v02 の篩は注釈であり、v08 には束縛文がない。[位置・型・義務の記録](evidence/fixed.json)を残した。Lean の正例 8 件と、偽の束縛型・後続の要求の拒否は [K10.13 の実入口の原報告](../k10.13/results.md#対照既知の入力読者第2段)を参照する。

## リストの停止の出どころ

対象は `probe` の `bind xs <- [1, one()]` である。照会 `[0,2,1,0,1]`・番号 0 の `v1` は先頭のリテラル `1` を評価した値であり、`v0` は第 2 要素の `one()` の結果である。先頭 3 要素は `probe` の本体、次の 0 は `B_Bind` の右辺、最後の 1 は `inferValsTys` の先頭の値の位置である。`bindParams` は要素の型を逆順で積み、`boundVars 2` は `[var 1, var 0]` を渡す。該当箇所は `formal/Benitoite/Release/Refinement/Typing.lean::bindParams` と同じ階層の `Surface/Desugar.lean::boundVars` である。

照会は `Surface/CertificateDraftInfer.lean` の `ClosedInfer.inferExprFuel` の `.list`、`valTysInfo`、`Inference.inferValsTys`、`inferArg` の篩付き期待型の分岐の順で作る。`inferArg` は基の型で値を検査してから、`taggedProofWithAt` に開いた目標と文脈の事実を渡す。ここでは `Source.obligation` を別の役割に変えないため、`Surface/CertificateScanBase.lean` の既定の `required` になる。`ordinary` 候補では `bindValue` がリテラルと要素の関係を足さない。従って `v0 = 1` と二変数の値域だけがある状態で、`v1 = 1` を要求する。採った `related` 候補には、`bindValue` と `Surface/CheckValueBinding.lean::bindingAt?` によって `v1 = 1` もある。

[単体・上限 1 の報告](../k10.13/evidence/remote-stage2/retry/list/file/1/report-1.json)と[プロジェクト・上限 10 の報告](../k10.13/evidence/remote-stage2/retry/list/project/10/report-1.json)では、停止した候補の優先度は 2 と 5 で、どちらも `ordinary`。実際の比較上限と使用数は、本体上限 1 で 10、本体上限 10 で **100** である。[上限 9,000](../k10.13/evidence/remote-stage2/retry/list/file/9000/report-1.json)・[既定](../k10.13/evidence/remote-stage2/retry/list/project/default/report-1.json)では同じ 2 候補について 2,876 操作の反例付き未証明を返す。8 入力とも、優先度 0 の `related` が応答の証明書 0 件で受理した。該当位置で採用された観測は `internal`、応答の証明書を受理に使った行はない。

Rust もリストの先頭位置に型の流れを作る。`typeck/generate.rs::list` の要素のスロットと `typeck/context.rs::finish_slot_values` を経て、先頭の義務は `from = to = Integer{v | v = 1}` になる。第 2 要素も `one` の結果型から同じ型になり、呼出しの要求は同じ要素型のリストである。単体・上限 1 の実採取では、義務 1・2 は `ListElement`、義務 3 は `needOnes` の `CallArg`。この 3 件の `refine_leaves` は空である。Rust の唯一の問い合わせは `one` の戻り値（義務 0、52 操作）である。

したがって、この照会は採用しなかった候補に限って必要であり、枝の事実等に付く「任意」の区分ではない。`Exchange/ProofAnswerData.lean::optionalComparisonStop` はこの停止を任意としないが、`Exchange/ProofRecheck.lean::blocking` は受理済みの候補と異なる候補の正規の停止を終端の失敗にしない。Rust と Lean の採否の食い違いを示すものではなく、この位置の検査規則を直す必要はない。上限 1・10 の 4 入力は、決定どおり比較の停止を別掲し、一致には数えない。

## 母集団の試行

固定の 8 入力の後、入れ子・K10.13 の対照とリスト、既存の E0474 ゴールデンから 28 入力を先に調べた。Rust の書き出しと採取は外側 4.20 秒。11 入力を受理し、17 入力は通常の Rust 拒否だった。1,832 入力に試行の平均を当てると約 4 分半になる。生成入力の形や長い依存を含むため、この値は上限ではない。各コマンドが 20 分を超える見込みになった場合は、次の全体実行を行わない。

## 比較機能付きの clippy

`formal-check` で同じ `CheckRequest::without_overrides` を組み立て、通常の CLI も使う `check_reachable_with_details` を呼ぶ。従来どおり検査の結果だけを使う。結果だけを返す補助は標準ライブラリの到達可能性を調べる対照専用とし、`#[cfg(test)]` にした。警告を抑える属性は追加していない。

## 初回の母集団走査（追査前）

全比較の登録表 `crates/benitoite/tests/desugar_export/routing-manifest.json` の `golden` 832 行を、表層 writer と同じ本体・設定・依存の入口で走査した。整形の `fmt/header.bnt` では writer と同じく、ファイル指定の表示名と根を保ってプロジェクト設定を読む。走査は 151.83 秒。独立のゴールデン実行に固有のオプションはこの走査に混ぜていない。

| 区分 | 入力数または本体数 | 根拠 |
|---|---:|---|
| Rust 受理・書き出し取得 | 414 入力 | 入口 870、本体を持つ利用者モジュール 16、依存 241。依存を含む入力は 18 |
| Rust 拒否 | 415 入力 | 型検査の会計あり、エラー診断あり、交換なし |
| 型検査に未到達 | 3 入力 | `modules/c11-no-main`、`test/check_error`、`test/directory` は比較の入口に `main.bnt` がなく、`NoMainFile` |
| 利用者向けの書き出しに含まれない標準本体 | 53,571 本体行 | prelude 46,782、標準モジュール 6,789。ソースの SHA-256・宣言位置・本体名・上限でまとめると 277 本体、同じ本体の再出現は 53,294 回。この走査は標準専用の束の writer を実行していない |
| 確認できた局所束縛の欠落 | 0 本体 | 次のスロットの未確認を含めた合格ではない |
| 未確認 | 3 本体・57 スロット | 下表。いずれも通常の Rust が受理し、採用した義務に葉がある |

| 入力鍵 | 所有者 | 未確認の件数 | 代表の義務とスロット |
|---|---|---:|---|
| `testdata/syntax/f02_bindings.bnt` | `increment` | 1 | 義務 0 の `from`。 `Pair(x, 2)` の `x`、バイト 131–132、call 14 / index 0 |
| `testdata/warnings/width-arithmetic.bnt` | `f` | 1 | 義務 0 の `from`。リストの最初の `18446744073709551615u64`、バイト 417–440、call 73 / index 0 |
| `testdata/test/opaque-wrapper-key.bnt` | `structuralKeys` | 55 | 先頭は義務 5 の `from`。 `Pair(e, 5)` の `e`、バイト 756–757、call 53 / index 0 |

[未確認の証拠](evidence/unconfirmed-golden.json)に、所有者の元位置、入力の SHA-256、全 57 件のスロットと義務、各本体の先頭の確定型を残した。登録表の上では 3 本体とも `inScope` である。この 57 件は局所変数の `bind.ty` に書く関係ではない。`finish_slot_values` が構築・リスト等のスロットへ足した関係であり、Rust の採用した部分型検査の葉に型が残る。Lean は該当する式の規則で値の関係を再構成することがある。従って、交換にその関係が独立の型として現れないことも、Rust 側で値を作ったことも、それだけで欠落または一致の証拠にはならない。現状の道具は、`(call, index)` と元の右辺までは照合するが、交換上の実引数・欄・要素の並び、および対応する Lean の再構成までは照合しない。3 本体を比較外へ移さず、修正後の未確認 0 件の条件を満たさないため停止した。

生成入力の走査は上の集計が終わる前に開始していた。固定の生成器 `generator.rs::generate_formal` で種 0〜999 のソースを作り、`RealFs` のファイルとして渡した。元の全比較 writer は `MemoryFs` の `check_text` を使うので、この走査の結果は正式な母集団の行に数えない。停止時に完了した書き出しは先頭 281 入力だった。実行 PID へのシグナルは sandbox が拒否したため、元の要求を複写した上で、この実行専用の入力を閉じて終えた。先読みされていた 7 行はファイルの未読、次の JSON 行は途中で終了した。これらは Rust の拒否・比較対象外の件数に入れない。外側 308.51 秒で、先頭 281 入力から外挿すると全 1,000 入力は約 18 分である。生成入力だけの短い試行で、次の起動前に 20 分を超えないか見直す。

旧新の固定対照と試行の観測は再現した。全比較の名前付き入力、ゴールデン専用の入口、標準ライブラリの全体と独立交換の照合は未完。同一入力の別の入口や構成を重複と判定して省いていない。比較器・Lean・ S01〜S15・登録表は変更していない。

### 大きな原資料

| ファイル | バイト数 | SHA-256 |
|---|---:|---|
| `registered-golden-raw.jsonl` | 24,299,874 | `fc870f4d0182e77c690557037cab4c1c39ef649ee7de04225017c1247c09fa26` |
| `registered-golden-trace` | 11,900,834 | `70d87367018bf1ecb54fc688cba6182342958c012e94525d5a106247ae0406f3` |
| `registered-golden-ledger.jsonl` | 16,616,578 | `5655847f0280c3b26114628c8e958e1802842aeaa4e2a3fc42005a9fa03fef31` |
| `generated-raw.jsonl`（停止時） | 94,526,917 | `46ddebee56481218b388cf81945462df09ac0b9234e026bd5a5f1df4fc2b8327` |
| `generated-trace-and-time`（停止時） | 72,721,932 | `881c098ae43d451c92044259ee8ad5f01eaab273bea942a977173121baa27aba` |

リストの Rust 側の抜粋は [単体・上限 1 の採取](evidence/list-file-1-rust.json)に保存した。

## 初回停止時の入力の引き渡し

新規のゴールデンと統合テストは追加していない。比較鍵も登録せず、既存の判定欄は書き換えていない。既存対照の再利用候補と未完の境界を[採否票の準備](candidates.md)に記す。K10.05 が J-K10-4 で承認を得る前の台帳であり、採否表の確定行ではない。

試験へ追加した項目はないので test-audit の四問を要する新規テストは 0 件。位置採取の自己照合は、`bind.ty` の採取を有効にしても通常の交換が変わらない契約を既存の 8 入力で確認するために行った。目印の除去漏れや型の正規化による交換の変化を捕まえる。既存の脱糖や網羅性のテストは新しい採取モードと通常の出力を比較しない。型検査の公開欄・CLI フラグを増やさず、共通 writer の既存の出力と比較した。

## 手元の検査

次の表は初回の実行である。追査で作業木の Rust と既存の二台本は変更していない。追査でも固定の 8 入力を旧新の採取用実行ファイルに通し、旧 5 本体・6 束縛、新 0 件と未確認 0 件を再確認した。fmt、既定と比較機能付きの clippy、脱糖の書き出し（114 成功、試験本体 47.31 秒）、比較 CLI（4 成功、試験本体 6.46 秒）、対象を指定した work の dry-run は終了 0。台帳のパスが 57 件すべて一意であることと、記載したシェルの構文も確認した。

| コマンドまたは検査 | 終了・観測 |
|---|---|
| `cargo test --locked -p benitoite --test desugar_export` | 0。114 成功、4 無視。ビルド込み 80.69 秒 |
| `cargo test --locked -p benitoite --features formal-exchange --test cli_process formal_check::` | 0。4 成功。ビルド込み 34.75 秒 |
| `cargo clippy -p benitoite --features formal-exchange --all-targets -- -D warnings` | 観測の補助を加えた直後に未使用の警告が出たため、普通の writer と開発用の入口から使う補助を共有した。再実行は 0、19.95 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0、19.88 秒 |
| `cargo fmt --all -- --check`、`git diff --check` | 0、0 |
| `cargo build --locked -p benitoite --features formal-exchange --example binding_relation_inventory` | 0。手元の example も 8 入力に実行。採取用の現行版と同じ三文書の SHA-256。旧新の 6 束縛を元位置とパスで機械的に照合 |
| 台本の構文・読込み | Python の 2 台本を構文解析し、展開した旧新の採取と台帳の読込みに実行。記載したシェルの構文を `bash -n` で確認 |
| `scripts/check.sh --level work --base 2a659ff5e8f74ad8a2e1f0a8baa5271e6fd42719 --dry-run` | 0、`== stop:` なし。`docs/*` の台本・資料は既存の分類、example は Rust として分類。完全な work は実行していない |

最大常駐量は計画上の非採取。Lean のビルド・実行、作業末の work、性能測定は手元で行っていない。

## 再現と取りまとめへの申し送り

採取用の変更は [instrument.py](instrument.py) が `git archive` の展開先の `typeck/context.rs` と `typeck/refine_check.rs` だけに施す。展開先で `BINDING_INVENTORY_TRACE` を指定すると、関係の確定時の型、候補の経路、採った判定の葉の前提を標準エラーへ出す。通常の型検査や製品 CLI にはこの指定はない。葉がない試行から論理の前提を推定しない。writer 内で型を変換するための判定など、型検査の義務番号の外にある試行は台帳と結ばない。採取用の変更は製品に入れない。

以下は既存の 8 入力を取りまとめが同じ条件で再現するコマンドである。`T`、`O`、`HEAD_ID` は絶対パス二つと取り込み後の完全 ID に置き換える。`T` と `O` はこの実行専用とし、リポジトリの根で起動する。Lean を呼ばない。

```sh
set -eu
T='<tmp>'
O='<output>'
HEAD_ID='<full-id>'
B_WORK=2a659ff5e8f74ad8a2e1f0a8baa5271e6fd42719
OLD_ID=4e3d2af6c48dd17ba2e59499058dd01acb0c605e
test "$(git rev-parse HEAD)" = "$HEAD_ID"
K=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10.14
mkdir -p "$T" "$O"
mkdir "$T/old" "$T/new"
git archive "$OLD_ID" | tar -xf - -C "$T/old"
git archive "$HEAD_ID" | tar -xf - -C "$T/new"
git diff "$B_WORK" "$HEAD_ID" -- crates/benitoite/Cargo.toml \
  crates/benitoite/tests/desugar_export/exchange.rs \
  crates/benitoite/tests/desugar_export/program.rs > "$O/writer.patch"
patch -d "$T/old" -p1 < "$O/writer.patch"
cp crates/benitoite/examples/binding_relation_inventory.rs "$T/old/crates/benitoite/examples/"
python3 -B - "$K/../k10-p.01/evidence/bindvar" > "$O/fixed.jsonl" <<'PY'
from pathlib import Path
import json
import sys
files = sorted(Path(sys.argv[1]).glob('v*.bnt'))
assert len(files) == 8
for path in files:
    print(json.dumps(dict(key=path.stem, path=str(path.resolve()),
        form='file', requireMain=True, verifyWriter=True)))
PY
for version in old new; do
    tree="$T/$version"
    python3 -B "$K/instrument.py" "$tree"
    export CARGO_TARGET_DIR="$T/target-$version" CARGO_INCREMENTAL=0
    (cd "$tree" && cargo build --locked -p benitoite --features formal-exchange \
        --example binding_relation_inventory)
    BINDING_INVENTORY_TRACE=1 "$CARGO_TARGET_DIR/debug/examples/binding_relation_inventory" \
        < "$O/fixed.jsonl" > "$O/$version.raw.jsonl" 2> "$O/$version.trace"
    python3 -B "$K/summarize.py" "$O/$version.raw.jsonl" \
        "$O/$version.trace" "$O/$version.ledger.jsonl"
done
```

固定対照の合格条件は、旧が 5 本体・6 束縛の欠落、新が 0、双方の未確認が 0 であり、v02・v03・v08 が欠落に数えられないことである。既存の実入口の観測は K10.13 を参照する。この固定対照とは別に、案 A の適用後に行う作業末の検査と新規対照の実入口は後節に示す。

## 再開後の母集団と結果

以下は葉がある義務をもとにした当時の結果である。葉のない受理を追加した後の母集団と実入口待ちは [群 B の案 B の再集計](../k10.b-fix/results.md#案-b-での再集計) を参照する。

案 A を適用した。手元で確定できる範囲では欠落・未確認は 0。既知の 57 スロットは、再構成 15、再構成せず受理 42。名前付き入力の 2 本体・2 スロットは手元の走査時点では実入口待ちだったが、後節の別機の受理報告で照合した。

| 走査の入口 | 入力・本体の内訳 | 使用した関係 |
|---|---|---|
| 全比較の登録ゴールデン | 832 入力。受理 414、型検査以降の Rust 拒否 199、型検査前の拒否 219（入口 3、読込み・構文 147、名前解決 69）。受理入力から入口 870、利用者モジュール 16、依存 241 本体の表層を取得 | 再構成 15、再構成せず受理 42。ほか 0 |
| 全比較の生成入力 | 通常の生成器の seed 0〜999、1,000 入力すべて受理。通常の writer と同じ `check_text`。入口 50,778 本体、参照された標準 222,000 本体行は通常 corpus に本体を書き出さない | 0 |
| ゴールデン専用の入口 | 既存実行器が選んだ 946 ケース（通常 932、ベンチマーク 14）。登録ゴールデンとの鍵の重なりは 832。残り 114 のうち整形専用 6 は型検査なし。108 の通常 writer で、受理 33、型検査以降の拒否 54、型検査未到達 21（読込み・構文 15、名前解決 6） | 新たな対象内使用 0 |
| 全比較の Rust 側の名前付き出力 | 固定の名前付き stem 10 と、`named-programs` 9 入力。後者は既存ゴールデンと重なる。Rust 側の `desugar-export` と同じ選択で 111 テストが成功。独立の区間 writer は別の 4 テストで成功 | 独立 JSON だけの定義は Rust の義務を数えない。名前付きの追加は次行 |
| 追加で位置を照合した名前付き・区間の材料 | 129 入力。受理 106、型検査以降の拒否 23（意図した負例を含む）。内訳は `entry-acceptance` 22、`at-entry` 60、区間の出力と再検査のソース 44、残り 3。書き出した入口 793 本体 | 記載済みの局所関係 33、走査時点の実入口待ち 2（後節で解消）。欠落・未確認なし |
| 標準の全本体 | 未 import の標準も読み込む `exchange::export_standard_bodies`。関数 381（アクセサ 108 を含む）、実装 84、組込み宣言 349。書き出しの分類は `inScope` 442、アクセサ 108、対象外 2 | `finish_binding_values` / `finish_slot_values` からの使用 0 |
| 依存 | 登録ゴールデンの依存 241 本体行は 18 入力、宣言座標・所有者・ソースの SHA-256・上限で 91 本体に分かれる。ゴールデン専用の 2 入力にも依存の 5 本体。いずれも表層を取得 | 0 |

同じ入口ファイルのバイト列は登録ゴールデンで 10 組（2 件目以降 16）、専用入口で 4 組（同 4）、追加照合で 6 組（同 8）だった。設定・依存・入口が同一であるとは限らないため、これらの鍵は省かず検査した。標準の出現数は本体数と区別する。登録ゴールデンの利用者向け corpus に本体を書かない標準は 53,571 行で、同じ基準で 277 本体（再出現 53,294）。標準専用 writer の対象外は `Http.serve → TaskGroup.open` と `serveLoop → TaskGroup.spawn`。両者とも標準の型検査は行い、表層の本体を書き出さない理由を残した。採用した義務に使う関係があって本体を読めない場合は、0 件ではなく未確認とする。

初回の集計で「Rust 拒否」とした 415 には型検査より前の拒否が含まれていた。会計の版名は型検査に入らないときも既定値を持つ。今回、拒否だけを同じファイル読込み・名前解決に通し直して分類した。生成用のメモリ入口は `check_text` と同じ仮の根と一ファイルの読込みを使う。内部エラー、診断のない拒否、証拠の照合失敗はいずれも 0 と読み替えない。

ゴールデンは実行器で `check`・`run`・`test`・整形の入口と各 `.options` を選ばせた。並行して採取した 5,754 本体の区間をスレッド・元位置で分けた。採られた義務に入った関係は、受理入力では既知の 3 本体と同じだった。`refinement-o069-dependent{,-three}.bnt` と `width-constant-arithmetic.bnt` にも義務内の関係の記録があるが、入力はそれぞれ E0474、E0435・E0436 で Rust が拒否する。これらを受理側の一致に数えない。実ランタイムまで動かす既存の全ゴールデンは、サンドボックスでソケットを開けないためネットワークの 10 ケースで終了 0 にならない。型検査・書き出しの母集団とは別の結果である。

テスト専用の入口は `test --check --report=json` でも型検査の会計を照合した。例えば比較の入口に `main.bnt` がない `test/directory` は、テストの入口では 3 対象が受理。`test/check_error` は 1 対象が拒否され、別の 1 対象は受理。`--deny-warnings` と `--proof-steps=1` による拒否、未知のオプションで型検査に入らない拒否は区別した。`--wasm-transfer` は `run` のオプションなので、`check --report=json` に替えずゴールデン実行器の `run` の設定で確かめた。

生成の短い試行は 8 入力 8.78 秒。直列の見込みは約 18 分で、125 件ずつ八つに分けた。並行した実測は各 311〜351 秒。登録ゴールデンは並行時 293 秒。名前付きの Rust 全出力は 122 秒、区間の既存 writer は 33 秒。深い `bodyBudget.bnt` は最初の採取で example の主スレッドのスタックを使い切った。製品の段と同じサイズのスレッドで書き出すようにし、129 入力を完走した。書き出しの内容・正否は変えていない。

母集団の大きな原資料は `<tmp>` に置いた。[原資料の大きさと SHA-256](evidence/population-artifacts.json)

### 追加で実入口を確認した位置

| 鍵と所有者 | Rust の義務と表層の箇所 |
|---|---|
| `entry-acceptance / list-at-bare` の `main` | バイト 47–53。義務 1 の `Arg`。 `bind.expr.call.args[0]` の `[1, 2]` |
| `golden / corpus-sample-with-refined-stdlib` の `second` | バイト 378–384。義務 5 の `Arg`。 `last.expr.returnE.inner.call.args[0]` の `[1, 2]` |

両者とも直接の `List.at` にリストの長さを別のスロットの型として足すのは Rust 側だけである。Lean の `Desugar.lean::Expr.argValueOf?` がリスト値にし、`CheckInferCertificates.lean::inferArg` が実際の値を検査する。これらに拾った長さの関係を別の束縛の型として再構成する枝はない。正の入力だけを別機の実入口で確かめた。Rust が意図どおり拒否した `list-at-paren-head` 等の独立交換に使われる写しを、この実入口の受理に数えない。[位置・義務・三文書の指紋](evidence/direct-slot-positions.json)

### 新しい対照と test-audit

採否票の行 7〜11 の通常の Rust 受理と書き出しを採った。行 12〜16 はゴールデン専用の場所で E0474、主位置、終了 2 を固定した。登録表を変更していない。独立交換は、同じ右辺と要求を持つ Rust 受理版から書き出し、引数・リスト要素・欄の式を `1` から元の局所名へ一箇所だけ変えた。側文書とその他の式を保った。各対照の Lean の採否は別機で確かめる。[正例の Rust の位置と型](evidence/regression-rust.json)、[独立交換の位置と SHA-256](controls/independent.json)

| 新規のゴールデン | 守る契約 | 捕まえる故障 | 既存のテストが足りない理由 | 検査に使う入口 |
|---|---|---|---|---|
| レコード欄 | `v = 1` を要求する欄に 0 は渡せない | 局所の束縛で得た真の等式を欄の要求と取り違えて通す | 既存のレコード全体の負例は構成後の record の篩。これは一欄の検査 | `check` の JSON 診断と終了。独立交換で同じ欄 |
| リスト要素 | 最初の要素が要求を満たさなければ拒否する | 合流で後続の要素の型を全要素へ適用する | 正例と先行確認の比較停止だけでは、先頭の負例の拒否を固定しない | 同じ `check` と独立交換。 `one` は `return 1` |
| 基の型の注釈 | 明示的に基の型とした束縛から等式を補わない | 注釈なし用の関係を注釈付きにも適用する | v02 は篩付き注釈の受理であり、基の型の負例ではない | 後続の引数だけを拒否する `check` と独立交換 |
| パターンの束縛 | パターンの成分を単純な束縛の右辺と同一視しない | 分解された変数へ根拠のない等式を足す | 型として正しい既存の分解のテストは後続に篩を要求しない | 後続の引数だけを拒否する `check` と独立交換 |
| 捨てる束縛 | `_` は既に見える名前の型を変えない | 捨てた 1 を引数 `y` の事実として扱う | 未定義名の拒否は位置も段も異なり、型付けの退行を捕まえない | `y` を解決してから拒否する `check` と独立交換 |

採取の道具の変更の関門は、義務に使った関係を同じソースと交換へ結び、受理の証拠がないのに一致にしないこと。通常の writer の既存の対照は、採取の目印の除去と別機の原報告の照合を検査しない。このため公開署名を追加せず、同じ writer で採取の有無を突き合わせた。固定 8 入力では旧 5 本体・6 束縛、新 0、v02・v03・v08 の誤検出 0。原報告を外すか所有者を変えると 42 件が実入口待ちとなり、指紋を書き換えると照合が失敗した。通常の書き出しと証拠の検査を分けている。

手元では既定・比較機能付きの clippy（いずれも `--all-targets -- -D warnings`）、fmt、脱糖書き出しの統合試験（114 成功）、比較 CLI の統合試験（4 成功）、example のビルドと実行、台本の構文と読込み、作業末の dry-run を確認した。新規ゴールデンは `BENITOITE_GOLDEN_FILTER=binding-relations cargo test --locked -p benitoite --test golden` で 5 ケースを確認した。作業末の work と Lean は手元で実行していない。

### 別機の受理と作業末の検査

mpgz690edgew で `80a50bf585f1a5918f586b0073f88f12c8c7bcfe` を検査した。`surfaceCheck`・`surfaceCheckAll` のビルドは終了 0、再ビルドなし。Rust CLI と応答器のビルドはともに終了 0、101 秒と 108 秒だった。

| 対象 | 終了と観測 |
|---|---|
| `entry-acceptance / list-at-bare` の `main` | `_surface` は終了 0。単独で受理、一括は `matched: 1` |
| `golden / corpus-sample-with-refined-stdlib` の `second` | `_surface` は終了 0。単独で受理、一括は `matched: 4`。そのうち対象は `fn:45` |
| 採否票 7〜11 の正例 | `formal-check` は 5 入力すべて終了 0。Rust・Lean とも受理 |
| 採否票 13〜16 の独立対照 | 注釈・捨てる束縛・パターン・リストの 4 組。正は厳密検査で受理し、負は台帳の `bodyPath` で拒否 |
| 採否票 12 の独立対照 | レコード欄の正が旧手順の厳密検査で拒否され、全体が終了 1。負は未実行 |
| 別機の作業末の work | 524 秒、終了 1。fmt、lint、既定 lib 2,206 件、統合の CLI 78・脱糖 114・ゴールデン 2、source_rules、skill_generated、spec_tally は成功。`licenses` は `cargo-deny` がなく失敗 |
| 手元の `--only licenses` | 同じ版・作業差分なしで終了 0。`cargo-deny 0.20.2`、`licenses ok` |

`_surface` の 2 件は、追加照会、証明書の拒否、比較上限での停止、準備失敗、対象外、不一致がいずれも 0。単独・一括の原報告は、入力鍵と本体の位置、三文書の SHA-256 を照合して受理証拠に加えた。この 2 スロットは実入口待ちから `notRebuiltLeanAccepted` へ移った。登録ゴールデン等の走査の数え方は変えていない。 [受理証拠の台帳](evidence/lean-acceptance.json)、[別機と手元の原報告の指紋](evidence/remote-followup.json)

大きな原報告は `<tmp>/k10.14-remote` に残した。台帳の `originalPath` はその下の相対パスであり、バイト数と SHA-256 は圧縮していない原報告に対する値である。

| 修正後の母集団の区分 | 本体 | 関係 |
|---|---:|---:|
| 欠落 | 0 | 0 |
| 未確認 | 0 | 0 |
| Lean が再構成 | 3 | 15 |
| Lean は再構成しないが実入口で受理 | 3 | 44 |
| 実入口待ち | 0 | 0 |

この表は母集団のスロットの分類である。レコード欄の独立対照の実行待ちは、母集団の実入口待ちとは別である。

### レコードの欄の独立対照

旧手順で使った `record-negative` の正の交換は、構成子・レコード・実装名の表の準備を通過した。`fn:45` の判定は `[0,0,1]` で `type or certificate check failed`。`proofExchange` の欄がなく、元の corpus の `logicCertificates` は空だった。報告の既定上限は 4,096 であり、証明交換の入口で明示する 100,000 とは異なる。旧報告だけでは、どの証明が不足したかまでは分からない。 [旧手順の正の原報告](evidence/record-positive-strict.json.gz)

Lean の `SurfaceCheck/Main.lean::run` は、照会出力を指定しないと `timedCheck` を呼ぶ。`CheckInfer.lean::inferExprFuel` はレコードの組み立てを `E_RecordRefined` として検査し、`CheckInferCertificates.lean::logicProofAt` で、前提を開いた欄の要求に対する証明書を読む。その表に証明書がないときは `logicProof` が内部探索を行う。照会出力を指定すると `runQueries` が証明書のない葉を採取し、応答後に `Exchange/ProofRecheck.lean::checkTable` が証明書を加えて再検査する。

別機で受理した `constructor-record.bnt` では、組み立てた `Window` の第 1 欄が 1 であるという必須の照会 `[0,2,1,1,1,0]`・番号 0 に Rust が答え、Lean がその応答を `used` とした。4,318 操作で、証明書拒否・比較上限での停止はなかった。独立対照も、元の欄の要求は同じである。以上は、旧手順の厳密検査には必要な証明書の往復がなかったという見立てを支持する。独立対照そのものがどの照会を発行し、どの応答を採るかは、修正後の別機の実行で確認する。 [欄に使った応答](evidence/remote-followup.json)

照合を [independent.py](independent.py) に移した。従来どおり、正負で変わるのは実引数・リスト要素・欄の式の一箇所だけである。4 組は同じ厳密検査と期待を保つ。レコード欄に限り、[K10.13 の対照](../k10.13/results.md#別機での初回結果と束縛位置の対照の修正)と同じ単独入口の証明交換を使う。`formal_plan.py` の既存の往復処理を呼び、`answer_proof_queries CORPUS BUILTINS STDLIB QUERIES RESPONSES` は変えない。正負の応答と証明書は共有しない。

正の合格条件は、継続の `B_Bind` と `B_LastDiscard` を辿る `[0,0,1,1,0]`・番号 0 の必須の欄に対して、証明済みの応答が `used` となって受理すること。負の合格条件は、同じ欄の照会が未証明となり、往復後に `[0,0,1]` で拒否し、未処理の照会が残らないこと。準備失敗、証明書拒否、比較上限での停止、子プロセスの打切り、ラウンド超過は合格にしない。旧手順の正の拒否は証明書を交換しない実行の観測として残し、正の期待そのものは変更していない。

| test-audit の問い | レコード欄の独立対照の答え |
|---|---|
| 守る契約 | 同じ欄の篩に対し、証明書を実入口で使って 1 を受理し、0 を拒否する |
| 捕まえる退行 | 応答の採用漏れ、別の照会の応答の採用、欄の要求を読み落とす受理、停止を拒否に数える誤り |
| 既存の確認では不足する理由 | Rust のゴールデンは Lean を起動しない。複数の義務を持つ正例の受理だけでは、欄一つを変えた負例の拒否は確かめられない |
| 入口 | 既存の単独 `surfaceCheck` と Rust の応答器だけを使う。製品に差し込み口を加えない |

手元では三文書を展開して正負の差が一箇所であることを確かめ、別機の厳密検査 9 件を読み直した。欄の目標と最小の前提を手で組んだ照会には、実際の Rust 応答器が正に `proved`（1,600 操作）、負に `unproved / counterexample`（937 操作）を返した。照合の判定は、採用・終端拒否と、採用なし・位置違い・ラウンド超過の拒否を試した。手で組んだ照会は、Lean が独立対照で発行したものではない。

受理証拠の台帳を走査済みの記録へ読み直し、再構成 15、再構成せず受理 44、実入口待ち 0 を再現した。fmt、既定と比較機能付き clippy、脱糖書き出し 114 件、比較 CLI 4 件、局所ゴールデン 5 ケース、example のビルドと実行、台本の構文と読込みは成功した。ゴールデンの初回は共用の Cargo 出力先に残った展開用の版の位置を参照したため、作業木から再コンパイルして再実行した。`check.sh` は改造内の台本を既存の文書類として分類する。新しい分類と `test_policy.py` の対照は不要で、再開時の基準と作業全体の基準の dry-run ともに `== stop:` はなかった。Lean は手元でビルド・実行していない。

### 別機で残る独立対照の検査

`T` と `O` をこの実行専用の絶対パス、`HEAD_ID` を変更取り込み後の完全 ID に置き換える。`surfaceCheck` はその版のビルド済み実行ファイルを使う。前回の応答器を使う場合は Cargo ビルドを省き、`--solver` にその実行ファイルを指定してよい。

```sh
set -eu
T='<tmp>'
O='<output>'
HEAD_ID='<full-id>'
test "$(git rev-parse HEAD)" = "$HEAD_ID"
K=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10.14
L="$PWD/formal/.lake/build/bin"
test -x "$L/surfaceCheck"
mkdir -p "$T" "$O"
export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$T/independent-target"
cargo build --locked -p benitoite --features formal-exchange --example answer_proof_queries
python3 -B "$K/independent.py" --surface "$L/surfaceCheck"   --solver "$CARGO_TARGET_DIR/debug/examples/answer_proof_queries" --output "$O/independent"
```

合格時は終了 0 で、`results.json` に 5 組の対照がある。レコード欄の正では `proved` かつ `used` の欄の照会、負では欄の未証明と指定した本体の終端拒否を確認する。初回の厳密検査 9 回は 5 秒。追加の往復の実測はまだない。各子の上限は 60 秒、正負それぞれ最大 2 往復と最終の再検査なので、全子が上限近くまでかかる場合でも全体の上限の目安は 18 分である。応答器を冷たい出力先に作った前回の実績は 108 秒で、台本とは別に実行する。レビュー・受け入れの所要は不明。比較鍵・判定欄は J-K10-4 の承認後にだけ登録する。

## 取りまとめの実行（mpgz690edgew、2026-11-28）

取りまとめは、mpgz690edgew の Lean のビルド済みの作業ディレクトリに次の版を取り出し、未コミットの差分のない状態で走らせた。`timeout` コマンドは使わず、Cargo の出力先は各実行だけのものとし、メモリは 24 GiB の上限の scope の中で走らせた（`CARGO_INCREMENTAL=0`、並列 4）。

| 実行 | 版 | 終了 | 観測と所要（外側） |
|---|---|---|---|
| `formal_plan.py _surface`（`opaque-wrapper-key.bnt`、テストの入口） | `58ebbe076` | 0 | `structuralKeys` は単独 `result.ok=true`、一括 `matched: 1`、追加の照会 0。3 秒 |
| `formal_plan.py _surface`（`list-at-bare`、`corpus-sample-with-refined-stdlib`） | `80a50bf58` | 0、0 | 単独 `result.ok=true`、一括 `matched: 1`・`matched: 4`、追加の照会 0。各 2 秒 |
| 正例 5 入力の `formal-check` | `80a50bf58` | 全て 0 | 全て Rust・Lean とも受理。1〜3 秒 |
| 独立の正負（往復なしの旧い照合） | `80a50bf58` | 1 | `record-negative` の正が往復なしの厳密検査で拒否（上の「別機で残る独立対照の検査」の前の節で原因を調べて直した） |
| 作業末の work（`--level work --base 2a659ff5e… --test desugar_export --test cli_process --test golden`） | `80a50bf58` | 1 | `licenses` の段だけが、別機に `cargo-deny` がなく失敗。fmt・lint_default・lib_default（2,206 件成功、無視 34）・tests_related（cli_process 78、desugar_export 114（無視 4）、golden 2）・source_rules・skill_generated・spec_tally は成功。524 秒 |
| 手元（m4macmini）の `scripts/check.sh --level work --base 2a659ff5e… --only licenses` | `80a50bf58`（未コミットの差分なし） | 0 | `licenses ok`（cargo-deny 0.20.2）。1 秒 |
| `independent.py --surface … --solver …`（往復付きに直した独立の照合） | `a16c05df9` | 0 | 5 組とも期待どおり。`record-negative` の正は欄の照会が `proved`（3,346 操作）・`used` で、ラウンド 1 の再検査で受理（`rechecked`）。負は欄が未証明で `[0,0,1]` の終端拒否。ほかの 4 組は正が受理、負が `bodyPath` の位置で拒否。9 秒。応答器は `80a50bf58` の版でビルドしたものを使った（製品のソースは同じ） |

別機の `80a50bf58` の実行は、fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally が成功し、`licenses` で停止した。`advisories` は未到達だった。手元で `80a50bf58` の `licenses` を補い、取りまとめが `7d446d2c7` で `advisories` を別に実行して記録済みの勧告だけを確認した。`80a50bf58` から `a16c05df9` までの差は改造の文書・台本・証拠だけであり、Rust のソースは変わらない。[勧告照合の記録](../k10.b-fix/results.md#勧告の照合)

K10.14 の変更は、開発用の example、交換の書き出しの開発用の採取（通常の出力には現れない）、試験、比較の機能付きの CLI の `check_reachable` の呼び方（`formal-exchange` の構成と試験のビルドだけ）である。既定の製品のバイナリは変わらないので、取り込みの後の short は割り当てない（[局所・作業末・群末](../checks.md#局所作業末群末) の B の .14 の行）。

証拠は [`evidence/remote-final/`](evidence/remote-final/) に写した（往復付きの照合の `results.json`、実入口待ちの 2 本体と正例 5 入力の原報告、作業末の work の要約 `work-summary.txt`、手元の `licenses` のログ）。報告の中の絶対パスは別機のものである。
