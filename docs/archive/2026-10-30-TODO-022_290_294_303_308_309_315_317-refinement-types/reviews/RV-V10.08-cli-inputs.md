# RV-V10.08 CLI の入力・根拠の再固定と採取の独立レビュー

2026-12-02。候補 C `5beeec48237a76ea28af6f566c295c8745fdfbb5`、木 `bad2d429426c76af67f4235f1d95b2afaded61d4` に対し、根拠調査・再固定案の生成とは別に、旧新blob、固定票、入力、候補以前のレビュー、採取後の原本を確認した。[再固定の記録](../v10/v10.08/cli-repin/README.md)に台本と証拠を保存した。

## 結論と設計者の判断

二つの診断原本のnotes三欄を、CLIの三行五出現に対応付ける再固定の範囲は妥当である。設計者は2026-12-02 00:02:48 JSTに「3 行を再固定して続行（推奨）。残る 13 ファイルは根拠の指紋だけを更新する」と判断した。[decision.json](../v10/v10.08/cli-repin/decision.json)に候補・木・元票・旧新台帳・診断全文の指紋と判断を保存した。

初めの独立点検は承認と候補CLIの実行より前に行った。その時点の「未承認」「未実行」「今後照合する」は、後日の実績を先に推定していたという意味へ読み替えない。生成者のoriginと生成記録には当時の提案状態・自己記録を保持し、設計者の判断を別ファイルに分けた。採取後には生原本と公開用控えの指紋を区別して再読した。この判断と再読は、既知の実差に対する期待の変更を認めるものではない。[CLI結果](../v10/cli-results.md)に実差と最終の採否を分けて記録する。

## 旧新の根拠と実行入力

旧台帳718件をgitオブジェクトから独立に読み、703一致・15差を確認した。[15組の対応](../v10/v10.08/cli-repin/tools/repin/replacements.json)の旧blobは旧台帳のSHAと一致し、新blobは候補Cに一致した。旧参照・変更・レビューの計32コミットは候補Cの祖先である。[レビュー出典](../v10/v10.08/cli-repin/evidence/prestart/review-provenance.json)は取り出した本文のblob・SHAを保持する。

[実行原本の独立検証](../v10/v10.08/cli-repin/evidence/prestart/execution-input-verification.json)では、568行が配置する513原本がすべて旧台帳のSHA・bytesと一致した。15差は実行原本に含まれない。入力、配置、argv、環境、言語版、終了・符号・位置・件数、明示参照を維持する。新台帳は15行のSHA/bytesだけを替え、703行、行順、行番号、パスを維持した。

直接参照されるRustの37関数は36が全文一致し、変わったo131_list_lengthは既存行を保った二つの新規対照の追加だった。[抽出した関数](../v10/v10.08/cli-repin/evidence/prestart/rust-referenced-functions.json)と[設計書の変更節](../v10/v10.08/cli-repin/evidence/prestart/doc-changed-sections.json)で、実際の引用先と関連する契約を照合した。以下の表は採取前に「期待を変えない」と判断した根拠であり、各実行の成功を示す表ではない。

| 番号・根拠 | 差と直接の引用先の確認 | 変更しない固定期待と、照合対象 |
|---|---|---|
| 01 solve.rs | 合流の範囲を集め、同値類を解き、同じ型を結ぶ処理と上限の変更である。DET-L13 の根拠である `flow_inner` と `render_failure` は旧・新で全文一致した。合流の処置は [RV-V10.07-join-c](RV-V10.07-join-c.md) に確認がある。 | DET-L13 の E0402 と関数値を渡す位置、DET-L23 の E0407 と try/or die の位置を維持する。未確定型の実際の符号と字面を固定した各入力で照合する。 |
| 02 refine_check.rs | narrow の期待を E0401→E0519 に直した行と、標準の `rest` のコメントの修正である。直接引用する `function_positions_follow_f3`、`try_expected_types_follow_o068`、`impossible_arm_is_still_checked` は全文一致した。`decimal add has no relation` のケースも変更部分に入っていない。 | DET-L05 の E0474、DET-L13 の関数の位置、DET-L23 の注釈案内、DET-L24 の到達しない腕の名前の誤りを維持する。narrow の E0519 をこれらへ移さない。 |
| 05 refinement_domains.rs | `o131_list_length` に sort を持たない要素の長さの二対照を足し、私的な map/filter の本体に似せた退行検査を添字方式に直した。固定票が引く残りの 29 関数は全文一致し、o131 の既存の三対照を削除・置換した差はない。根拠は readable と perf-index-lean のレビュー・処置。 | O124〜O144、O167、DET-L21/25 の固定入力・符号・型と効果を維持する。O131 の既存の長さと map/filter の精密な結果を各 CLI 行で照合する。新規の Rust 行を既存の固定 CLI 入力と混同しない。 |
| 06 scoped_calls.rs | 新しい合流の順・閉路などの検査の追加である。O166 が直接引く `legacy_api_never_returns_at` と `legacy_relative_dynamic_input_is_invalid_target` は全文一致した。根拠は join-c のレビュー。 | O166 の絶対パス API、相対/home の旧 InvalidTarget、At を返さないことを維持する。stdout、終了、固定済み入力の assert の結果で照合する。 |
| 07 01-12 | 私的な map/filter の形式化した本体を remaining-list 方式から添字方式へ替えた。公開の map/filter の二引数、結果の長さの等号・上限は文中でも保っている。他の差は kinded、visibility-boundary の用語である。根拠は perf-index-lean と D10 のレビュー。 | 型と契約の受理・拒否、篩の正規形、変性の制限、Map/Set/非空の結果の長さを維持する。形式化の私的な本体の引数を利用者の呼出しに要求しない。 |
| 08 02-03 | `doc comments`→`documentation comments` だけである。Type parsing の範囲引数の分岐は変更されていない。根拠は D10 のレビュー。 | DET-L14 の targets の E0201、DET-R14 の範囲引数の構文と位置を維持する。 |
| 09 02-04 | 外部宣言の参照見出しを Verification→Matching、01-12 の参照名を Modules に直した。名前解決と範囲引数の規則は変わっていない。根拠は D10 のレビュー。 | O107 の単体・project の依存の見え方、DET-R14 の E0520 と対象の角括弧の位置を維持する。 |
| 10 02-05 | sort のない値を参照可能として扱う説明、listValueLength の葉の追加、既存の余分な長さ前提の除去、三つの独立検査経路の説明、用語の修正である。listlen/readable/D10 のレビューが対応する。 | 診断二ファイルの notes の再固定候補を除き、規範の型・効果・上限の値と source、proved/refuted/representation 等の分類を維持する。proofSteps の全使用数を一律に +1 として補正しない。固定票に厳密値のない使用数を新しく固定しない。 |
| 11 02-09 | project entry、起点を固定する説明、preflight report の用語の修正である。起動時に一度固定する σ、HOME 未設定、必要起点の R0302 の規則は同じである。根拠は D10 のレビュー。 | O085/092〜094/097 の root・cwd・home・work、実行前報告の有無と出る時点、dynamic の AtDetail を維持する。 |
| 12 03-06 | List の head offset と内部表現、私的な map/filter の本体と計算量の説明を変更した。公開 map/filter の署名・効果 E・結果の長さは同じで、Scope の契約と List.at の契約は変更されていない。根拠は perf-tail と perf-index-lean のレビュー・処置。 | O092〜094/097/110 の Scope と固定起点、O138 の List.at、DET-L20 の型クラスの結果の流れを維持する。内部の表現差を stdout や型の変更に置き換えない。 |
| 13 06-01 | project→project entry、隣の settings file、exit status の用語を明確にした。報告の版・鍵・限界値・entryForm/rootSource の文字列には差がない。根拠は D10 のレビュー。 | 三コマンドの入口の扱い、O145〜154 の上限、O158/161 の集計、O120 の版・formats/producer、O163 の設定出所を維持する。 |
| 14 06-09 | settings file、refinement type、exit status の用語の修正である。言語版の値、E0907/E0908、dependency のハッシュ規則、設定鍵、移動・更新の操作の規則には差がない。根拠は D10 のレビュー。 | O095/100/106/109 の内容と前後状態、O120 の旧言語版の本文・案内、O155 の project、O162/164 の設定の拒否を維持する。 |
| 15 07-01 | preflight→preflight reports だけである。静的上限、実行時起点、隔離を提供しないという保証の境界は同じである。根拠は D10 のレビュー。 | O156 の根拠の説明と参照先の観測を維持し、CLI 成功から隔離や情報フロー制御を推定しない。 |


## 三行五出現の構造差

[診断の構造差](../v10/v10.08/cli-repin/evidence/prestart/diagnostic-changes-proposed.json)には旧新の全文とJSON Pointerを保存した。ファイル名のproposedとapproved:falseは承認前の比較記録を保ったものであり、後日の承認を生成者が書き込んだ記録にはしていない。

| 元票の実行行 | 限定した変更 | 変更しない内容 |
|---|---|---|
| O161/refinement-e0481-coefficient-representation（558行） | E0481二件のnotes[1]の使用数6202→6203 | error、二件の順序、主位置[373,374)と[555,556)、本文、係数制限の注記、補助位置、helps、上限100000/defaultと50000/function |
| 同-details（559行） | 同じ二出現。入力は同じ612バイトでmain.bntへ配置 | fileの対応名だけを限定して読み替え、その他の全欄を通常行と同じ基準で比較する。BENITOITE_DEV_PROOF_ATTEMPTS=1を維持 |
| O114/refinement-o069-standard-signature（1025行） | E0474のnotes[3]からList.length([0, 1]) = 2だけを除く | error、一件、主位置[148,149)、反変の説明、counterexample: v = 0、ほかのnotes、空の補助位置とhelps |

候補以前の[RV-V10.07-listlen](RV-V10.07-listlen.md)と[処置](RV-V10.07-listlen-handling.md)は、E0481ではlistValueLengthの形を見る一歩、E0474では問い合わせの前提へ注入していた長さの事実の除去を説明する。候補の実stdoutから期待を作った差ではない。[事前に固定した診断全文](../v10/v10.08/cli-repin/tools/repin/diagnostic-expectations.json)は、三行の配列順・重複・全欄とfileの許された対応を固定した。

O152/representationには同じ計上の変化が現れ得るが、同じnotesの旧数値は固定されていない。この行へ6203の定数期待を追加せず、元票のrepresentation二件、maxUsedと上限の不等式、limitedの50000/function、位置、合計と最大の関係を維持する。再固定の三行だけに出力変化が生じるという解釈はしない。

## ゲートと採取前の対照

元の採取器・比較器の通常動作は旧15差で止まる。明示した--ledgerだけが、コードへ固定したSHA、新旧台帳、15組、703維持、候補Cの実HEAD・木・追跡木・index、元票、718実ファイルを照合する。公開用に追記した票を候補Cの元票へ代入しない。原文の保管場所と再現の入口は[申送り](../v10/v10.08/cli-repin/README.md#再現するときの申送り)に記した。

[計画作成だけの8対照](../v10/v10.08/cli-repin/evidence/preflight/summary.json)は、通常の旧15差、明示した正規台帳、別HEAD、新台帳・旧台帳・診断期待の改変、追跡入力の改変、生成者の承認自己申告を確認した。正規の明示と自己記録対照だけが計画を作り、候補CLIは起動せず、観測と生出力を生成していない。自己申告は設計者の承認へ昇格しない。

## 採取後の独立再読

[採取後の集計](../v10/v10.08/cli-repin/evidence/readback/summary.json)では568対象・568観測・568個別PIDが一致し、終了0/2/1は299/245/24、timeout・blocked・capture_errorは0だった。生出力、前後保存内容、HTTP受信の3026参照、718書類、921入力コピーの元と配置後のSHA・bytesを再計算して全件一致した。8継続、argvの非UTF-8生バイト、シェバンの直接exec、HTTPの受信全バイトとdecoy接続0、84件のpreflightの子完了前受信、O096実行後ファイルも別に照合した。

[三行五診断の実比較](../v10/v10.08/cli-repin/evidence/readback/refrozen-diagnostics.json)は全構造で一致した。正規化はfile欄の当該root付き配置名だけであり、basenameへの一括短縮、notesの数値置換、配列順・重複の除去はしていない。採取完了を全期待の一致と同一視せず、実差と抽出誤りは[結果](../v10/cli-results.md)へ接続する。

比較器f53102…からcbb0a9…への差分も独立に読み、通常runのJSON値を報告と誤認した箇所に限定されることを確認した。元の25正負対照を元の結果ファイルに書かず再実行し、さらにschema・executed・status・producer・targets・preflight上限・stdout全バイトの10負例を加え、すべて対応する失敗を確認した。568行で旧例外が消えたのはO091の42とDET-L20の[3,4]の二行だけで、残る566行の失敗名集合は不変だった。[独立の比較器レビュー記録](../v10/v10.08/cli-repin/evidence/readback/compare-review.json)に結果を保存した。

全821行の本文が自動assertionsに尽くされているとは扱わない。O161の条件件数とdetails、O147/O151の依存上限は生報告を追加で読み一致を確認した。型は元票の共通規則どおり宣言と消費側で照合し、内部の推論型の表示を要求しない。O070の内部Tの選択が報告に列挙されないことを、CLIの不一致に数えない。未観測、未照合、実不一致を分け、全137節の本文・引用・契約の読解へつなぐ。

同じ実機での正式再照合は2026-12-02 00:33:30〜00:33:31 JSTに終了した。[集計](../v10/v10.08/cli-repin/evidence/formal-reread/summary.json)は821行、例外0、終了1、accepted=false、failed26・pendingReview561・aliasPending234・余分0を保持する。固定期待・台帳行・観測は前後の指紋が不変で、元比較器f53102…と修正版cbb0a9…を別々に保存した。正式なゲート検証JSONは採取時の全バイトと一致する。26候補を既知の実差と抽出誤りに分類しても、この機械結果自体を受理へ書き換えず、最終の読解・判断を別に記録する。
