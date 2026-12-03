# RV-R50-plan R50 の詳細の下書きのレビュー

2026-11-20。レビューアは Claude Opus 5.5 のサブエージェント（文脈なし）。対象は作業木 `<repo>`（ブランチ `m014/r50-plan`、HEAD `fb287ec43`、基準 `00791ee7d` の次）の改造の `r50/` の6文書である。「改造」は `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/` を指す。作業木は読むだけにし、ファイルと git の状態を変えていない。ビルド・Lean・全比較・cargo の試験は走らせていない。確かめた方法は、文書・ソース・manifest の読み取りと、manifest の JSON の集計（python）である。

## 判定

**条件付きで可**。義務の対応表の件数、交換の欄、除外の件数、証明書の構成子の一覧は、作業木と一致した。P1 の教訓（括弧で囲んだ頭、逆変の位置のスロット、混在のラムダ）も探りの表に入っている。条件は重-1（証明書の鍵の割り当ての全規則が無く、鍵を直す Lean の単位が鍵を使う Rust の単位より後にある）を群 A の範囲として直すことと、中-1〜中-7 を計画の改訂で処置することである。

## 所見の数

| 重さ | 件数 |
|---|---|
| 重 | 1 |
| 中 | 7 |
| 軽 | 9 |
| 情報 | 4 |

## 重

### 重-1 証明書の鍵の割り当ての全規則が無く、鍵を直す L.09 が鍵を使う R50.09 の後にある

- **ファイルと節**: `signatures.md` の C2・C3、`units.md` 第3節の R50.09、第4節の R50-L.01・R50-L.09、第2節の群の表。
- **問題**: 処理系の問い合わせ（`RefineProofSite`）から Lean の鍵 `(path, index)` への写像は、C3 に一部の規則（定義・実装の根、実引数の値と部分型、条件の事実、合流、List 要素）しか無い。Lean の推論が鍵を作る位置は、`CheckInfer.lean`・`CheckOpenInfer.lean`（`Check.child path 0`、外側の値の閉じ方の子 18、`inferLe … path 0/1` の対）、`CheckOpenArguments.lean`（`path ++ [0]` 10箇所・`[1]` 9箇所・`[2]` 4箇所）、`CheckInferCertificates.lean`（`path ++` 31箇所）、`CheckDeclarations.lean`（メソッドの `q.methods.idxOf m`、実装の `path ++ [1] ++ [...]`）に分かれている。R50.09 の完了条件「実際に採った経路の証明を対応する Lean 鍵へ出す」は、この全規則が無いと機械的に判定できない。担当は Lean の推論を読み直して写像を作ることになり、試験で確かめるのは形 D/E・f2・else if など少数の形だけである。
  加えて、TODO-358（鍵が重なりうる残りの箇所）を再現して鍵を分ける R50-L.09 は群 D にあり、鍵を使って書き出す R50.07〜.09（群 C）より後である。L.09 が鍵の規則を変えると、R50.09 の写像と試験を作り直すことになる。detail.md 第5節の J50-2 も「鍵衝突の再現が F-CONN の入力に出れば Lean を先に直す」と後追いである。下書き自身の方針（後で作り直すと波及が大きい証明書の書き出しの形と鍵を最初の群に置く。依頼の「やること」7）と食い違う。
- **根拠**: `formal/Benitoite/Release/Refinement/Surface/CheckInferCertificates.lean` の `argumentObligation`（330行）・`argumentObligationPath`（357行）・`factIndex`（432行）、`CheckInfer.lean` の 85〜115行・159〜162行・185〜252行、`CheckTablesBase.lean::checkNamed`（42〜49行）と `CheckProgramSound.lean` 22〜23行（根 `[0]`・`[1]` と、表に無い名前でも進む番号 i）。C3 の規則そのものは、これらと一致した（情報-1）。
- **修正の案**:
  1. R50-L.01 の成果物に「Lean の鍵の全規則の表」を加える。行は推論の規則ごとに、子の番号、番号 index、前提 Φ の並び（`Γ.facts ++ Φ` の順）、束縛の扱い（`certs.bindingMode` と `closeValues` の選択）を持つ。`path ++ [k]`・`Check.child` の全出現を grep で数え、表の行数と照合する。R50.09 の完了条件は、この表の全行に対応する Rust の Site があることと、表の行ごとの正例・誤った鍵の負例を実入口に通すことにする。
  2. R50-L.09 のうち TODO-358 の再現と鍵を分ける補題を、群 A（または群 C の R50.07 の前）へ移す。return の L.08 系とは依存が無いので、順序を入れ替えても Lean の担当の直列には影響しない。
  3. J50-2 に独立の選択肢として二段方式を加えて比べる。二段方式では、Lean の実入口が要求した問い合わせ（鍵・前提・結論。`CheckSubtyping.LogicQuery` の形）を先に書き出し、Rust の解き手がその問い合わせごとに証明書を作る。この方式では、Rust の側に Lean の鍵の写像を持たなくてよい。その代わり、Rust の採用した経路と Lean の問い合わせが一致することを別に照合しなければならない（P1 の判定は、Rust が受理した入力で Lean の問い合わせを全て Rust の解き手が閉じられるかで行う）。推す案と理由、作り直しの範囲を群 A の前に設計者へ示す。

## 中

### 中-1 比較を受け入れる条件が行の単位で明文化されておらず、既存の黙って落とす箇所の棚卸しが無い

- **ファイルと節**: `signatures.md` の C14〜C16、`checks.md` 第3節「分割と合わせ方」の5・7、`detail.md` 第3.3節。
- **問題**: C16 は比較の分類（`matched,mismatched,knownNarrower,notComparable,expectedRejection,excluded,notReached`）を定め、`knownNarrower/notComparable` を一致に数えないとする。しかし「`matched` 以外の行は計画の `expected` に鍵・分類・理由・承認の記録とともに載っていなければ失敗、`expected` にあって現れない行も失敗」という受け入れの述語が書かれていない。`excluded` の分類に入れてよい理由の範囲も定めていない。このままでは `expected` に行を足すだけで除外を増やせる。外部・依存する関数の型の理由を `excluded` に残す形も、名前で禁じていない。
  また、既存の読者にある黙って落とす箇所を数えておらず、どの単位が直すかが決まっていない。読んだ範囲で次がある。
  - `formal/SurfaceCheck/Batch.lean` の `run`（`c.inputs.filter (fun i => i.excluded.isEmpty)`）。除外の印のある入力を件数に出さずに飛ばす。
  - `crates/benitoite/tests/desugar_export/check_named.py` の `check_programs`（486行の `if item["excluded"]: … continue`）。
  - `crates/benitoite/tests/desugar_export/interval.rs` の `export_interval_manifest`（`excludedDefinitions` の `unwrap_or("0")`。欄が無い入力を0件と数える）。
- **修正の案**: C16 に受け入れの述語を書く。(a) `matched` 以外の行は `expected` の行（鍵・分類・理由・証拠・承認の日付と判断者）と一致しなければ終了1。(b) `expected` の行で現れないものも終了1。(c) `excluded` は Rust の診断による拒否と入口の誤りに限り、理由の文字列 `external function`・`externalType`・`outsideDependentFunction` 等を名前で禁じる。(d) `expected` の基準からの差分を `prepare` が表示し、記録する。上の既存の3箇所を R50.17（台本）・R50.18（check_named）・R50-L.11（Batch）・R50.14（区間）の完了条件へ一つずつ割り当て、件数を出す形へ直す。

### 中-2 二つの manifest は版 16 の旧値で、作り直す手順が「生成結果から再集計」になっている

- **ファイルと節**: `detail.md` 第3.3節の最後の段落（「旧 manifest と現行ソースの差 … は現在の生成結果から再集計する」）、`units.md` の R50.18。
- **問題**: `routing-manifest.json` の各要素は `version: 16`、`exchange-manifest.json` の `namedVersions` は `{"corpus":16,"table":8,"coverage":8}` である。一方で Rust の書き出しは `"version":17`（`named.rs` 69行、`desugar_export.rs` 471・502行ほか）、Lean は `corpusVersion = 17` である。`check_named.py::check_programs` は `corpus["version"] == versions["corpus"]` を要求するので、manifest を直さないと F-CONN の最後の照合はここで止まる。manifest は比較の期待の役を持つ。それを今の書き出しから作り直すと、07-03「結果の保存と引用」の「期待値を Rust または Lean の出力から生成しない」に反し、新しい除外・件数の変化を黙って期待へ取り込める。R50.18 には、作り直しの手順も差分の確かめ方も書かれていない。
- **修正の案**: R50.18 に、manifest の更新を次の形で行うと書く。旧と新を入力の鍵ごとに比べる差分の表を出す。各差分に原因の単位（R50.05・.06・.10 など）と理由を付ける。期待が新しく変わる行は群 E のレビューで一行ずつ確かめる。理由の無い差分があれば失敗とする。版 16→17 の変更も、この表に一行として載せる。

### 中-3 R30 から送られた「組込みの効果の ops と issuers を交換の版に入れる」申し送りが、義務と単位に無い

- **ファイルと節**: `obligations.md` 第4節の R30 の行、`detail.md` 第3.1節の種類5、`units.md` の R50.08。
- **問題**: `r30/detail.md` の効果の差し引きの判断（設計者の回答 2026-11-17、案 A）の申し送りは、組込みの効果の所属（`ops` と `issuers`。Lean の `B.effects`）、IR の `Program.issuer_effects`、差し引きの判定（Lean の `issuesSelected`）を交換の版に入れ、処理系の `handled` を Lean の `handled` と比べることを R50 に求めている。`r30/r30.05b/results.md` の 423行・786行も、この申し送りを保つと書く。下書きのどの文書にも `issuer`・`issuesSelected`・`B.effects` は現れない。
  今の交換は `Exchange.Syntax.EffectEntry` が `name,ops` の二欄だけである。Rust の `exchange.rs` 3784〜3790行は、`filter_map` で利用者の効果以外と `Failure.Fail` を除き、範囲付きの効果の宣言を `assert_eq!(…, RangeIndex::TOP, "scoped effect declaration requires the new exchange format")` で止める。3763行にも範囲付きの操作の同じ関門がある。
- **修正の案**: 義務の第4節に R30 のこの行を加え、R50.08（または新しい単位）と Lean の単位（L.04 か L.06）に割り当てる。完了条件は次の三つとする。効果の表に issuers の欄が載り、Lean の `issuesSelected` と Rust の `handled` の判定が正負の例で一致する。範囲付きの効果・操作の二つの関門の assert を外すか、残す理由を入力の件数とともに記録する。`filter_map` で落とす効果の種類を件数で出す。

### 中-4 義務と単位の対応はあるが、一部の義務の判定が単位の完了条件に入っておらず、L70 #36 が抜けている

- **ファイルと節**: `obligations.md` 第1節・第3節、`units.md` 第3節。
- **問題**: plan の義務の対応表は、受け持つ段の欄に R50 を含む行が40行あり、下書きの40行と一致した（情報-1）。ただし、単位の側の完了条件にその義務の判定が書かれていない行がある。
  - O023（guard の評価とカーネルの証明を別に記録し、実行時間の差を残す）は L.01・R50.09 に割り当てられているが、両単位の手順と完了条件に時間の別記が無い。
  - O118（本番の書き出し・期待値・警告に作業 ID を残さない）は R50.18・.20 に割り当てられているが、両単位に grep の条件が無い。
  - O124〜O144 の21行を R50.16 の一単位（40〜55分）が受け持ち、完了条件が「21義務に受理と否定の対応を置く」だけである。行ごとの入力・期待・比較の分類が決まっていない。
  L70 の申し送りの #36（「R 段の各段・改造の終わり」に 07-04「目的と範囲」を処理系の実装と合わせる）は、受け持ち欄に R50 の文字が無いので下書きの18行に入っていない。しかし R 段の各段の義務である。設計書への反映を D10 に任せるなら、その旨を境界の表に書く必要がある。
- **修正の案**: 義務の行ごとに、受け持つ単位の完了条件へ機械的な判定（試験の名前、比較の行の鍵、grep の式と期待する件数）を写す。O118 は `git grep -nE 'R50\.|R50-L\.|R40\.|L70\.'` を書き出しと期待値のパスに限って数え、0件を条件にする。R50.16 は O124〜O144 の行ごとに受理と拒否の入力の対と、F-CONN の行の鍵を表にする。単位は二つ程度に分ける。#36 は第3節に加え、R50 で 07-04 と 02 部の交換の記述のどこが古くなるかを D10 への申し送りとして記す。

### 中-5 見込みの根拠が弱い。Lean の大きな単位の幅、plan の枠との比べ方、F-CONN の分割前の見込み

- **ファイルと節**: `units.md` 第4節の R50-L.06・.07・.08a・.08b、第5節、`checks.md` 第4節の表。
- **問題**:
  - R50-L.06・.07 は L70 の申し送り #18〜#20（完成表と交換の表の接続、受理から型付けまで）で、L70 が閉じずに送った定理である。R50-L.08a は `Interval/Sound.lean` の `BaseApprox` に返却の成分を足す。`BaseApprox` は22ファイルに268回現れる。これらを各45〜60分とするのは、R40 の Lean の実績と合わない。effort-ledger.md の R40-L の単位は1,000〜4,800秒で、L.13b は68ファイル・4,773秒、続きの起動を要した単位も多い。
  - plan の「残りの手順と見込み」の R50 の行は、14〜32時間を「external Rust 差額。共通交換/K10 準備は既存の R 本体/固定枠の内数」としている。下書きは、共通交換・return・Lean の接続を含めた合計（25時間15分〜34時間40分）を、この32時間と比べている。比べる範囲がそろっていない。中心どうしでは約30時間対23時間であり、この差も書かれていない。
  - F-CONN の分割前の見込み「手元1台で8〜18時間」に段ごとの導出が無い。B6 の二回目（別機）の段の時間は、`surfaceCheckAll` 49,859秒、Rust の書き出し1,850秒、区間1,478秒である。入力ごとの表層の検査（`check_named.py` の `surfaceCheck` の繰り返し）は、経路の照合で止まって走っていない。L70 の F-REG は7時間31分である。
- **修正の案**: Lean の大きな単位は、R40-L の実績の幅（20〜80分の起動を2〜3回）で見積もり直すか、群 A の L.01・L.02 の結果から更新すると明記する。plan の枠との比較は、「external Rust 差額」にあたる単位の和と、共通の枠にあたる単位の和に分けて書く。F-CONN は、B6 の段ごとの時間を機械の速さの比で直した表（段・入力件数・時間・最大常駐量・分割できるか）を作り、未計測の段（入力ごとの表層の検査、標準の本体、外部、証明書の付いた入力）を未確定として分けて書く。

### 中-6 J50-7 と J50-5 が複数の独立した判断を一つの項目に束ねている

- **ファイルと節**: `detail.md` 第5節の J50-5・J50-7、`checks.md` 第3節の7。
- **問題**: J50-7 は、(a) 全比較の分割の方式、(b) `budget-whole-inner` の600秒の打切りを既知の `notComparable` として認める終了状態の契約、(c) 比較不能が残るときの段の受け入れを、一つの推す案にまとめている。(b) は「打切りを成功とする形」にあたるので、独立の問いにすべきである（`checks.md` も「J50-7 で確認するまでは全体の終了0を出さない」と書く）。J50-5 も、診断の符号、公開 API の追加（`pipeline::check_with_refine_proofs` ほか3関数を lib の pub として加える。C1）、inventory と意味ハッシュの版を束ねている。
- **修正の案**: J50-7 を (a)・(b)・(c) の三つの問いに分け、(b) には「600秒で判定を返さない入力が1件残ると、F-CONN の終了状態がどうなるか」の例を添える。J50-5 から公開 API の追加を別の問いに分け、代案（`#[doc(hidden)]`、Cargo の機能で外す、テストの crate だけから呼べる形）と実用への影響を添える。

### 中-7 P1 の探りが少数の局所入力にとどまり、F-CONN の入力に入るかが書かれていない

- **ファイルと節**: `detail.md` 第4節の探りの表、`units.md` の R50.15、`obligations.md` 第4節の「R40 義務。混在のラムダ」。
- **問題**: 探りの表には、括弧で囲んだ頭・入れ子の括弧・括弧で囲んだ引数・逆変の位置のスロット・混在のラムダが入っている（R40 の段末の重-1 と情報-1 の教訓は反映されている）。しかし R50.15 の編集先は `export/at_entry.rs`・`check_at.py`・「R50 の少数入力」であり、これらが golden や F-CONN の corpus に入るとは書かれていない。`r40/obligations.md` の「混在の呼び出しのラムダの引数の型」は、閉じる条件を「全比較の入力に入れ」としている。R40 の重-1 は群のレビューを通った形の変種であった。手で選んだ少数の形だけでは、同じ種類の漏れを機械的に捕まえられない。
- **修正の案**: 探りの表の各入力を、固定した期待（Rust の受理・拒否と符号、Lean の実入口の判定）とともに F-CONN の入力束に入れることを、R50.15 の完了条件にする。加えて、受理された篩付きの golden の呼び出しの頭と引数を括弧で囲む変種を機械的に作り、Rust の受理が Lean の受理に含まれることを比べる案を、所要時間の見込みとともに設計者に問う（長い実行を勝手に足さないため）。

## 軽

### 軽-1 義務の表の欄の名前が plan と違う

- **ファイルと節**: `obligations.md` 第1節の冒頭。
- **問題**: 「義務ID・根拠・内容・担当・証拠・状態の全欄」「証拠26行」と書くが、plan の表の欄は「義務・出どころ・本番で閉じる内容・受け持つ段・作業・完了の判定・状態と証拠」である。26行は「完了の判定」の欄の件数である。件数（40・26・1）は正しい。
- **修正の案**: 欄の名前を plan に合わせる。

### 軽-2 routing の除外419入力の内訳が書かれていない

- **ファイルと節**: `detail.md` 第3.3節の第1行。
- **問題**: 419入力（理由555出現）の内訳は、Rust の診断による拒否が386入力（522出現）、`external function` が30入力、入口の `NoMainFile` が3入力である（`routing-manifest.json` を集計した）。0件にするのは外部の30だけで、残りは拒否の対照として保つ。表からは、この区別が読み取れない。
- **修正の案**: 内訳と、それぞれの R50 の終了の判定（外部は0、診断の拒否と入口の誤りは `expectedRejection` として符号を保つ）を書く。

### 軽-3 読者の棚卸しに、lib に組み込んだ交換器が無い

- **ファイルと節**: `detail.md` 第3.2節。
- **問題**: `crates/benitoite/src/lib.rs` の `#[cfg(test)] mod exchange_tests`（`#[path = "../tests/desugar_export/lib.rs"]`）は、同じ `exchange.rs` を lib の試験に組み込み、旧版の独立した corpus 10 と照合する。`exchange.rs` を変える単位（R50.04〜.11・.15a・.16a）は、統合ターゲットに加えてこの lib の試験の読者になる。
- **修正の案**: 読者の表に一組として加え、`exchange.rs` を変える単位の局所の検査に `cargo test -p benitoite --lib exchange_tests` を名指しする。

### 軽-4 `check_named.py` の入力ごとの60秒の制限が、新しい台本の終了の扱いに写されていない

- **ファイルと節**: `signatures.md` の C13・C15、`checks.md` 第3節。
- **問題**: `check_named.py::run` は各入口を `timeout=60` で起動する。超えると `subprocess.TimeoutExpired` が出る。これは `run_surface` が捕える `AssertionError` ではないので、台本の全体がその場で止まる。標準の本体と証明書の付いた入力では、60秒を超える入力が出うる。C15 の `exit.timedOut` との対応も、制限の値を保つか変えるかも書かれていない。
- **修正の案**: 制限の値と由来を C14 の `config` に入れ、超えた入力を行の `notReached` か `mismatched` として記録して続ける形を、R50.18 の完了条件にする。値を変えるなら J50-7 の問いに含める。

### 軽-5 新しく置く名前が、既存の名前のように書かれている

- **ファイルと節**: `signatures.md` の C8（`tests/desugar_export/external.rs` の局所的な表を用いる）、C17（`CheckInput.prepareWithProofSteps` の入口から）。
- **問題**: どちらも基準の作業木に無い（`external.rs` は無く、`CheckInput.lean` には `defaultProofSteps` だけがある）。
- **修正の案**: 「追加」と明記する。

### 軽-6 集約の JSON に 07-03 の「修正」の欄が無い

- **ファイルと節**: `signatures.md` の C15。
- **問題**: 07-03「結果の保存と引用」の「修正」（初回の失敗、原因、修正、再実行）は、`parts[].attempts` のファイルの一覧だけで、原因と修正の欄が無い。`checks.md` は「取りまとめが … 保存」と書くが、置き場所が決まっていない。
- **修正の案**: `attempts` の要素に `{outcome, cause, fix, rerunOf}` を加えるか、`r50/results.md` の節を指す欄を置く。

### 軽-7 J50-4 が、書ける形を狭める処置を方針の中に含めている

- **ファイルと節**: `detail.md` 第5節の J50-4。
- **問題**: 「Lean の規則で証明できない形なら当該パターンだけを静的に断る案を示す」は、受理を狭める処置を、食い違いの直し方の方針の中に置いている。
- **修正の案**: 断る処置はその都度、受理と拒否の例と実用への影響を添えて独立に諮ると明記する。

### 軽-8 別機での Lean の全ビルドと、CLI を要る段の置き場所が見込みと割り当てに無い

- **ファイルと節**: `checks.md` 第3節の3・5、第4節の表。
- **問題**: 各別機で Lean を全ビルドする時間（初回のビルドはキャッシュが無い）が、分割後の見込みに入っていない。実 CLI を読む段（区間の VM の比較、`test_range_sources.py` と `test_range_known_differences.py` の `--cli`）をどの機械で走らせるかと、別の OS の機械を混ぜるときに Lean のツールチェーンの版を照合する条件も書かれていない。
- **修正の案**: 別機の準備（ツールチェーンの照合と Lean の全ビルド）を見込みの別の行にする。CLI を要る段は書き出しを行った機械に固定し、各部分の結果に `lean-toolchain` と実行ファイルの SHA-256 を記録する。

### 軽-9 実引数の番号に辞書の引数を含めるかが、C2 と C3 で食い違って読める

- **ファイルと節**: `signatures.md` の C2（「引数番号は宣言順で0から始める」）と C3（「辞書も含む宣言順の引数 i」）。
- **問題**: `RefineProofSite::Argument.index` が辞書の引数を数えるかどうかが決まらない。鍵がずれる原因になる。
- **修正の案**: C2 で、辞書の引数を含むかどうかと、変換の関数がどちらの番号を受けるかを定める。

## 情報

### 情報-1 作業木で確かめた件数と形

- plan の義務の対応表は170行で、受け持つ段の欄に R50 を含む行が40行、完了の判定の欄が26行、状態と証拠の欄が1行である。下書きの40行の一覧と一致した。
- L70 の stage-results の「後段へ送った義務と申し送り」で、受け持ちに R50 を含む行は18行（#4・5・10・11・18〜31）で一致した。
- `Exchange.Syntax.Input` は18欄である。`routing-manifest.json` は1,792入力（golden 792、random 1,000）、除外419入力・理由555出現・外部30入力である。
- `DEPENDENT_RANGE_DEFINITIONS` は30名で、VM は `.importedAlias`・`.savedResult` を足した32名である。区間の manifest は固定18入力、除外の合計30（試験の `assert_eq!`）である。`exchange-manifest.json` の `surfaceCounts`（準備の失敗32・outOfScope 8・q11 1）と、準備の拒否の原因（結果型の篩22・`Http.sendIn` 10・At 1）も一致した。
- `CertificateData.Certificate`・`RefutationSyntax.Refutation`・`PreparedLeafSyntax.BuiltinLemma` の構成子の一覧は C4 と一致した。`argumentObligation`・`factIndex`・定義と実装の根（`checkNamed` の `[0]`・`[1]`）は C3 と一致した。`checkNamed` は表に無い名前でも番号を進めるので、Rust は準備の後の `q.defs` の順を使わなければならない（C3 の記述どおり）。
- C1 の `pipeline::{check, check_path, check_files, entry_spec, memory_entry, check_stages_counted}`、C2 の参照する型、C10 の `ExternalTypeSpec` の現行の4欄（`resource` は追加）、`Approx::json` の7欄、引いた既存の試験の名前は全て存在した。

### 情報-2 括弧は交換で保たれる

`exchange.rs` の `expr_unlocated`（1903行）は `a::Expr::Paren` を `paren` として書き出し、Lean の `Exchange.Syntax.Expr.paren`（251行）が読む。括弧で囲んだ頭の P1 の差は、全比較で観測できる形である。

### 情報-3 群のレビュー、群ごとの short、ヒープの検査

6群の全てに群のレビューと short が割り当てられている。性能の対策と処置の単位も群のレビューに入る。値の確保・保持・安全点を変える単位が無く、ヒープの検査を0件とする判断は妥当と読んだ。ただし、R50.09a は本番の型検査（`context.rs`・`refine_check.rs`・`refine_ctx.rs`）に観測を足すので、その単位の検査に short と `stages_fit_the_measured_stack_` を名指しすると確実である。

### 情報-4 B6 の全比較で、入力ごとの表層の検査は走っていない

`r10b/lean/B6-full-comparison-run2.md` では、`check_named.py` は経路の照合で止まった。入力ごとに `surfaceCheck`（`checkProgramAccepted`）を回す部分の所要と最大常駐量は、まだ一度も計測されていない。P1 の判定の本体はこの部分なので、F-LOCAL でこの部分の一入力あたりの時間を必ず取ることを勧める。

## 見た範囲と見なかった範囲

- 見た範囲: `r50/` の6文書の全文。依頼文の「やること」1〜12と「守ること」。plan の段の表・義務の対応表の全170行（受け持つ段・完了の判定・状態と証拠の欄を集計）・「残りの手順と見込み」の R50 の行。L70 の stage-results の申し送りの36行。r10a・r10b・r20・r30・r40 の detail の R50 の出現。r30.05b の結果の申し送り。r40/obligations.md の R50 へ送った4行。RV-R40-stage の重-1。B6 の二回目の記録。`scripts/check-formal.sh` の全段。`check_named.py` の主な関数。`exchange.rs`・`interval.rs`・`interval/manifest.rs`・`interval/vm.rs` の該当箇所。二つの manifest（集計）。Lean の `CheckInferCertificates`・`CheckInfer` の鍵の箇所・`CheckSubtyping`・`RefinedJson`・`Syntax` の Input と外部・`SurfaceCheck/{Main,Batch}`・`Interval/Sound` の `BaseApprox`。07-03「結果の保存と引用」。effort-ledger の R40 の行の一部。
- 見なかった範囲: L 段のうち L40・L50・L60 の stage-results の本文（下書きの第5節の行は照合していない）。`decisions.md` の D・DET の各行と README の設計者の決定。`r30/r30.28/denials.md`・`r40/denials.md` の本文。`formal_interval.py`・`interval_artifacts.py` の全体と、`formal/tests` の各台本の中身。07-04 の全比較の節。下書きの58の相対リンクの全数（数か所だけ確かめた）。実行による確かめは何もしていない。
