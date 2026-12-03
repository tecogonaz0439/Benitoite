# V10.02 候補 CLI の入力と期待

初回に入力と根拠を拾った版は `m014/v10` の `03bbb8113e8dd5575c8ad7a33c7a305d69484bdf` である。実行対象は .08 が別に固定する 0.0.14 の候補 C であり、この開始版ではない。独立レビューの処置では `8b055a83b1f1ea6d60f4aba8fa5f2453143f4115` のファイルも照合した。候補 CLI は未実行である。最後の未固定の O120 は、V10.04 の後に取りまとめが固定した（2026-11-30）。

## 範囲と網羅の照合

[原本](checks.md#候補-cli-の入力と期待)の SHA-256 は `1b7243fec05fb1cd256515f26c58b5ddf9c22d40db26629c6000bc9ccec0b829`。同節から表の第 1 欄の O と DET を抽出し、この文書の個別見出しと比較した。併記された O167/DET-L01 と O168/DET-R01 は別々に数えた。12 項目の対応表は別枠で数えた。

| 区分 | 原本の識別子数 | 固定票の識別子数 | 欠落 / 余分 / 重複 |
|---|---:|---:|---|
| O | 80 | 80 | 0 / 0 / 0 |
| DET-L | 31 | 31 | 0 / 0 / 0 |
| DET-R | 26 | 26 | 0 / 0 / 0 |
| 主計画の項目 | 12 | 12 | 0 / 0 / 0 |

原本と固定票の 137 識別子は、[O070](#o070) を含めて欠落・余分・重複がない。識別子の内訳は固定 133（[DET-L13](#det-l13) のパイプと部分適用の二例を含む）、未固定 0、CLI 対象外 4 である。二例は DET-L13 に属するため、識別子の総数は変わらない。同じ対照を参照する場合は実行を一度だけ記録する。網羅の一致は検査の合格を意味しない。

未固定はない。[O120](#o120) の Skill 三章の本文と指紋は、V10.04 の後のコミット済みファイルから固定した。版の診断本文と案内は V10.03 で更新した。

| # | 主計画の項目 | 対応する行 |
|---|---|---|
| 1 | 整数各幅・Byte・Character・String の文字範囲・Float/Float32・Decimal | [O124](#o124), [O125](#o125), [O126](#o126), [O127](#o127), [O128](#o128), [O129](#o129) |
| 2 | 長さ・大きさ・record | [O130](#o130), [O131](#o131), [O132](#o132), [O133](#o133), [O134](#o134), [O135](#o135) |
| 3 | 値依存・算術・分岐・関数・高階関数 | [O136](#o136), [O137](#o137), [O138](#o138), [O139](#o139), [O140](#o140) |
| 4 | 権限用途・非空・添字・案 I | [O141](#o141), [O142](#o142), [O143](#o143), [O144](#o144), [O167](#o167), [DET-L01](#det-l01), [DET-L02](#det-l02), [DET-L03](#det-l03), [DET-L04](#det-l04), [DET-L05](#det-l05), [DET-L06](#det-l06), [DET-L07](#det-l07), [DET-L08](#det-l08), [DET-L09](#det-l09), [DET-L10](#det-l10), [DET-L11](#det-l11), [DET-L12](#det-l12), [DET-L13](#det-l13), [DET-L14](#det-l14), [DET-L15](#det-l15), [DET-L16](#det-l16), [DET-L17](#det-l17), [DET-L18](#det-l18), [DET-L19](#det-l19), [DET-L20](#det-l20), [DET-L21](#det-l21), [DET-L22](#det-l22), [DET-L23](#det-l23), [DET-L24](#det-l24), [DET-L25](#det-l25), [DET-L26](#det-l26), [DET-L27](#det-l27), [DET-L28](#det-l28), [DET-L29](#det-l29), [DET-L30](#det-l30), [DET-L31](#det-l31) |
| 5 | 三コマンドと関数上書き | [O145](#o145), [O146](#o146) |
| 6 | 設定の鍵・優先順・依存 | [O147](#o147), [O148](#o148), [O149](#o149), [O150](#o150), [O151](#o151) |
| 7 | 上限の報告・互換登録 | [O152](#o152), [O153](#o153), [O154](#o154), [O158](#o158) |
| 8 | 単体と project・σ・依存の説明 | [O082](#o082), [O083](#o083), [O084](#o084), [O085](#o085), [O086](#o086), [O087](#o087), [O088](#o088), [O089](#o089), [O090](#o090), [O091](#o091), [O092](#o092), [O093](#o093), [O094](#o094), [O095](#o095), [O096](#o096), [O097](#o097), [O098](#o098), [O099](#o099), [O100](#o100), [O101](#o101), [O102](#o102), [O103](#o103), [O104](#o104), [O105](#o105), [O106](#o106), [O107](#o107), [O108](#o108), [O109](#o109), [O110](#o110), [O111](#o111), [O112](#o112), [O113](#o113), [O114](#o114), [O115](#o115), [O155](#o155), [O156](#o156) |
| 9 | 追加決定の境界 | [O161](#o161), [O162](#o162), [O163](#o163), [O164](#o164), [O165](#o165), [O166](#o166) |
| 10 | DET-L の制限 | [O167](#o167), [O144](#o144), [DET-L01](#det-l01), [DET-L02](#det-l02), [DET-L03](#det-l03), [DET-L04](#det-l04), [DET-L05](#det-l05), [DET-L06](#det-l06), [DET-L07](#det-l07), [DET-L08](#det-l08), [DET-L09](#det-l09), [DET-L10](#det-l10), [DET-L11](#det-l11), [DET-L12](#det-l12), [DET-L13](#det-l13), [DET-L14](#det-l14), [DET-L15](#det-l15), [DET-L16](#det-l16), [DET-L17](#det-l17), [DET-L18](#det-l18), [DET-L19](#det-l19), [DET-L20](#det-l20), [DET-L21](#det-l21), [DET-L22](#det-l22), [DET-L23](#det-l23), [DET-L24](#det-l24), [DET-L25](#det-l25), [DET-L26](#det-l26), [DET-L27](#det-l27), [DET-L28](#det-l28), [DET-L29](#det-l29), [DET-L30](#det-l30), [DET-L31](#det-l31) |
| 11 | DET-R の制限 | [O168](#o168), [O162](#o162), [O163](#o163), [O164](#o164), [O165](#o165), [O166](#o166), [DET-R01](#det-r01), [DET-R02](#det-r02), [DET-R03](#det-r03), [DET-R04](#det-r04), [DET-R05](#det-r05), [DET-R06](#det-r06), [DET-R07](#det-r07), [DET-R08](#det-r08), [DET-R09](#det-r09), [DET-R10](#det-r10), [DET-R11](#det-r11), [DET-R12](#det-r12), [DET-R13](#det-r13), [DET-R14](#det-r14), [DET-R15](#det-r15), [DET-R16](#det-r16), [DET-R17](#det-r17), [DET-R18](#det-r18), [DET-R19](#det-r19), [DET-R20](#det-r20), [DET-R21](#det-r21), [DET-R22](#det-r22), [DET-R23](#det-r23), [DET-R24](#det-r24), [DET-R25](#det-r25), [DET-R26](#det-r26) |
| 12 | 外部型・外部呼出し・診断 | [O086](#o086), [O087](#o087), [O088](#o088), [O089](#o089), [O090](#o090), [O091](#o091), [O092](#o092), [O093](#o093), [O094](#o094), [O095](#o095), [O096](#o096), [O097](#o097), [O098](#o098), [O099](#o099), [O117](#o117), [O157](#o157) |

## .08 での実行と照合

1. [入力と根拠の SHA-256](cli-inputs/sha256.tsv) を照合する。台帳の `cli-inputs/` で始まるパスはこの文書のあるディレクトリを起点とし、ほかはリポジトリの根を起点とする。古い版のゴールデンを参照する場合、言語の版の置換は明示したコピーだけに適用する。候補が出した診断・集計・指紋でこの票を書き換えない。
2. 各ケースに新しい `<root>` を用意し、入力欄の「配置先 ← 原本」をその相対位置へバイト単位で写す。ケース間の状態を引き継ぐ指定に限り同じ `<root>` を使う。cwd は `<root>` からの相対位置で、空の cwd も作る。正規化した `<root>` を使い、入力・環境・引数の `<root>` とポートの記号は指定箇所だけ置換する。代入後の入力の SHA-256 と代入の対応も記録する。既存の `.diag.json`、`.exit`、`.stdout` は比較の根拠であり実行の補助ファイルではない。
3. 表の JSON 配列を `<bin>` に一引数ずつ渡す。環境の標準は `HOME=<root>/home`（空のディレクトリを作る）、`LC_ALL=C`、`TZ=UTC`、`BENITOITE_DEV_PANIC`・`BENITOITE_DEV_IO_MODE`・`BENITOITE_DEV_PROOF_ATTEMPTS`・`NO_COLOR` を未設定、stdin は EOF とする。個別の環境指定はこの条件に対する差分である。HTTP は当該行のループバックだけを使う。シェバンは表の例外に従い、候補を `benitoite` の名前で探索できる場所だけを PATH に置く。`{"bytesHex":"ff"}` は Unix の argv でバイト 0xff 一個を渡す指定であり、文字列ではない。
4. stdout、stderr、終了状態を分けて保存する。実行前報告の時点は、stderr の報告一行を子の完了前に読み、応答を返さなくても処理が進むことを確かめる。別ストリームの保存順を時刻の証拠にしない。診断のパスを比較するときは `<root>` に正規化し、実際の入力の UTF-8 バイト範囲と照合する。純粋な差し替え以外に出力を書き換えない。
5. [観測欄](#08-の観測欄)の書式で `cli-results.md` に記録する。未固定のケースは対照の合否に数えず、独立レビューの処置と再固定を先に行う。CLI 対象外は指定された記録を引き、実行成功に数えない。

### 共通の期待と対象外

- `check --report=json` は版 1 の `checkReport` が stdout に一件（末尾 LF）、stderr は空。受理は終了 0・`ok`・`complete:true`、拒否は終了 2・`checkError`・`complete:false`、`executed:false`。`--diagnostics=json` だけの場合は検査診断を stderr の JSON Lines に出し、stdout は空。位置の角括弧は開始を含み終了を含まない 0 起点のバイト範囲である。ゴールデン参照の場合、ソース位置を含む診断の期待はその JSON Lines を参照する。
- `test --check --report=json` の受理・拒否と非実行は同じ対応で、`testCheckReport` の通常版は 1、`--doc` は 2。通常版の `limits` と `proofSteps` は Target のみにあり、doc 版では省く。受理例に診断を指定しないときはエラーなしを比較し、警告の個数まで根拠がある場合だけ件数を固定する。
- 型は宣言と型を要求する消費側で照合する。推論型の表示は求めない。成功した主関数・テストの効果は宣言に従い、純粋なら `expanded: []`。`main.effects` と `main.contracts` は入口の宣言だけを表す。呼出しや拡大前の添字は型注釈で確かめ、報告の契約から内部の値を推定しない。失敗で主関数・テストが確定しなければその型と効果は対象外である。
- 型検査に着手し上限指定がなければ `proofSteps.limit = {value:100000, source:"default"}`。回数は根拠のない定数を置かず、個別に指定したときだけ比較する。型検査前は `proofSteps:null`、上限確定前は `limits:null`（使用法の報告では欄自体を求めない）。通常の run/test、fmt、package、版照会で報告を要求しない場合は上限表示を照合しない。
- `run --preflight=json` の stderr に実行開始前の `runPreflight` 版 1、`executed:false` を期待する。起点の準備で R0302 のときは出ない。宣言契約の報告と、後でスクリプトが返す値や診断は別に記録する。正例の実行時診断は個別記載がなければなし。設定／引数で止まる場合に、実行値・実行時の効果を期待しない。
- **固定**は、入力のバイト列と、採否に必要な期待が候補の実行前にそろった行である。符号だけを比較する原本についても、主位置を設計書、ゴールデン、または既存の診断の組み立てから一意に決められる場合は、出どころを分けて記す。使用法の誤りなど、ソース位置を持たないものには位置を求めない。入力の不足、規則の未決定、または先行作業待ちで採否を決められない行は **未固定**とする。同じ義務に含まれる独立した固定済みの対照はそのまま残す。

## 型と契約

Rust の `run_rows` から取るのは先頭エラーの符号である。主位置は、ゴールデンがあればその JSON Lines を使い、なければ [02-05「Diagnostic codes for refinement checking」](../../../design/02-impl/02-05-typechecker.md#diagnostic-codes-for-refinement-checking) の該当行と入力の字句で決める。E0474・E0475・E0481 と、分解の不一致による E0401・E0454 の「義務の流れの位置」は、引数なら渡す式、戻り値なら戻す式、注釈付き束縛なら右辺の式である。先に分解以外の検査が失敗する入力にはその診断の規則を使う。

### O070

固定。[原本の対応表](checks.md#型と契約)、[主計画の義務の対応表](../plan.md#義務の対応表) と [V10 の義務の対応](detail.md#義務の対応) に従い、次の五区分を照合する。下表の受理と拒否は候補 C に対する期待である。.03 の互換表ではこの五区分を別々に登録し、旧候補の符号や受理差は出どころが特定できるものだけを記す。以下に引く局所段階の差を、0.0.13 と候補 C の実行結果としては扱わない。旧版の規則を比較するときはタグ `v0.0.13` の 01-02 の `FnTypeParam` と `Type` の文法、および 03-06「NonEmptyList」を使う。

| 区分 | 受理側 | 維持する制約・拒否側 | 旧側の根拠と比較の扱い |
|---|---|---|---|
| F3 | [O114](#o114) の `refinement-o069-accepted` と [O140](#o140) の 01・02 | O114 の名前・逆向き・Fail の型の不変と縮小、O140 の 03・04 | [R60.05「受理の変化」](../r60/r60.05/results.md#4-受理の変化) の 1・3・5・8・10 が旧受理の拡大として挙げた形である。`v0.0.13` の型の文法に篩付き型がなく、同じ `refinement-o069-accepted` はその時点の構文では書けない。局所段の F3 の受理拡大とは別に記録し、旧版での診断符号は求めない。 |
| 組込みの変性 | [DET-L11](#det-l11) の List/Option・関数位置の共変と O114 の List 内の関数 | O114 の Map の鍵・Set・Reference は不変 | R60.05 の 5 と追加行を照合する。型引数一般への拡大ではない。 |
| data の推論 | 下の `data-contravariant-inference` | O114 の `refinement-o069-data-invariant` の E0401 と `refinement-o069-data-contravariant` の逆向きの E0474 | [R10b.38c5 の P3 処置](../r10b/r10b.38c5/results.md) の p3/c01f は処置前 E0474、処置後は受理。その前の基準でも受理しており、0.0.13 の拒否とは記さない。 |
| U1 | [O131](#o131) の長さの流れと [O142](#o142) の非空を要求する位置、[O113](#o113) の caller/closures/resume | O131/02、O142/10・11 と O113 の範囲の負例 | [R30「U1 の値の流れの期待」](../r30/detail.md) と [R30.21 の期待](../r30/r30.21/expectations.md) に旧位置制限の拒否と更新した対照がある。0.0.13 の `NonEmptyList` は不透明な名目型で、O142/03 の `List.append` の結果を直接 `head` に渡す形は適合しない。List の全受理例が旧版で拒否されたとは扱わない。 |
| 範囲パラメータ | [O141](#o141) の 01 と [O144](#o144) の 02 | O141/02（同じ変数を Top で代用しない）、O144/04（広い値は狭めない）と DET-L14 の固定済みの宣言位置の負例 | [R30.21 の期待](../r30/r30.21/expectations.md) の具体化の行と対応させる。0.0.13 の `FnTypeParam` に `range` がなく、O141/01 の宣言は旧文法では書けない。O144/02 のような範囲パラメータ宣言のない入力まで旧版の拒否とはしない。 |

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| data-contravariant-inference | `main.bnt` ← `cli-inputs/O070/data-contravariant-inference/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。受理。エラーなし。 反変の `Sink` により `mkSink(x: 0)` の `T` を `Integer` のまま選ぶ。R10b.38c5 の p3/c01f と 02-05「Destination-driven type arguments and element types」。 |

### O124

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o124_integer_widths_and_signs`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[refinement-width-implicit-accepted.bnt](../../../../crates/benitoite/testdata/types/refinement-width-implicit-accepted.bnt)、[refinement-width-implicit-accepted.exit](../../../../crates/benitoite/testdata/types/refinement-width-implicit-accepted.exit)、[refinement-width-implicit-rejected.bnt](../../../../crates/benitoite/testdata/types/refinement-width-implicit-rejected.bnt)、[refinement-width-implicit-rejected.exit](../../../../crates/benitoite/testdata/types/refinement-width-implicit-rejected.exit)、[refinement-width-implicit-rejected.diag.json](../../../../crates/benitoite/testdata/types/refinement-width-implicit-rejected.diag.json)、[01-04-types-basic.md](../../../design/01-spec/01-04-types-basic.md) の `Integer`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`。

[02-05「Constraint generation」](../../../design/02-impl/02-05-typechecker.md#constraint-generation) に従い、符号を直接付けたリテラルの主位置は負号を含め、括弧で負号から分けた場合は中の正のリテラルだけを指す。[02-10「Internal representation of diagnostics」](../../../design/02-impl/02-10-diagnostics.md#internal-representation-of-diagnostics) では、接尾辞なしの `Integer` と `s64` の式の域外に E0408、`s8`・`s16`・`s32` の域外に E0447 を割り当てる。接尾辞なしの E0408 は [int_literal_range.diag.json](../../../../crates/benitoite/testdata/types/int_literal_range.diag.json) にもある。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (integer8 positive literal) | `main.bnt` ← `cli-inputs/O124/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (integer8 negative is not positive) | `main.bnt` ← `cli-inputs/O124/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `-1s8`（[57,61)）。 |
| 03 (integer8 literal is outside the width) | `main.bnt` ← `cli-inputs/O124/03/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0447`。主位置は `main.bnt` の `128s8`（[46,51)）。 |
| refinement-width-implicit-accepted | `refinement-width-implicit-accepted.bnt` ← `crates/benitoite/testdata/types/refinement-width-implicit-accepted.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-width-implicit-accepted.bnt"]` | 終了 0。共通の検査報告。 |
| refinement-width-implicit-rejected | `refinement-width-implicit-rejected.bnt` ← `crates/benitoite/testdata/types/refinement-width-implicit-rejected.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-width-implicit-rejected.bnt"]` | 終了 2。共通の検査報告。`E0401`（error、refinement-width-implicit-rejected.bnt [39,44)）。診断本文と補助位置はゴールデンを参照する。 |
| s8-ends | `main.bnt` ← `cli-inputs/O124/s8-ends/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。最小 -128、最大 127 の型は Integer8、main は Unit、純粋。 |
| s8-outside | `main.bnt` ← `cli-inputs/O124/s8-outside/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否 E0447、`main.bnt` の `128s8`（[48,53)）。 |
| s16-ends | `main.bnt` ← `cli-inputs/O124/s16-ends/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。最小 -32768、最大 32767 の型は Integer16、main は Unit、純粋。 |
| s16-outside | `main.bnt` ← `cli-inputs/O124/s16-outside/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否 E0447、`main.bnt` の `32768s16`（[49,57)）。 |
| s32-ends | `main.bnt` ← `cli-inputs/O124/s32-ends/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。最小 -2147483648、最大 2147483647 の型は Integer32、main は Unit、純粋。 |
| s32-outside | `main.bnt` ← `cli-inputs/O124/s32-outside/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否 E0447、`main.bnt` の `2147483648s32`（[49,62)）。 |
| s64-ends | `main.bnt` ← `cli-inputs/O124/s64-ends/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。最小 -9223372036854775808、最大 9223372036854775807 の型は Integer64、main は Unit、純粋。 |
| s64-outside | `main.bnt` ← `cli-inputs/O124/s64-outside/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否 E0408、`main.bnt` の `9223372036854775808s64`（[49,71)）。 [02-10「Internal representation of diagnostics」](../../../design/02-impl/02-10-diagnostics.md#internal-representation-of-diagnostics) の `s64` の域外リテラルの規則に従う。 実装の読み取り（[typeck/generate.rs](../../../../crates/benitoite/src/typeck/generate.rs) の `literal` による E0408 とその主位置）。 |
| u16-ends | `main.bnt` ← `cli-inputs/O124/u16-ends/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。最小 0、最大 65535 の型は UnsignedInteger16、main は Unit、純粋。 |
| u16-outside | `main.bnt` ← `cli-inputs/O124/u16-outside/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否 E0447、`main.bnt` の `65536u16`（[57,65)）。 |
| u32-ends | `main.bnt` ← `cli-inputs/O124/u32-ends/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。最小 0、最大 4294967295 の型は UnsignedInteger32、main は Unit、純粋。 |
| u32-outside | `main.bnt` ← `cli-inputs/O124/u32-outside/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否 E0447、`main.bnt` の `4294967296u32`（[57,70)）。 |
| u64-ends | `main.bnt` ← `cli-inputs/O124/u64-ends/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。最小 0、最大 18446744073709551615 の型は UnsignedInteger64、main は Unit、純粋。 |
| u64-outside | `main.bnt` ← `cli-inputs/O124/u64-outside/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否 E0447、`main.bnt` の `18446744073709551616u64`（[57,80)）。 |
| s8-negative-outside | `main.bnt` ← `cli-inputs/O124/s8-negative-outside/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0447`。主位置は `main.bnt` の `128s8`（[50,55)）。 01-04「Integer」の直接の単項マイナスだけを例外とする規則。同じ幅の受理例の最小値と比較する。 |
| s16-negative-outside | `main.bnt` ← `cli-inputs/O124/s16-negative-outside/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0447`。主位置は `main.bnt` の `32768s16`（[51,59)）。 01-04「Integer」の直接の単項マイナスだけを例外とする規則。同じ幅の受理例の最小値と比較する。 |
| s32-negative-outside | `main.bnt` ← `cli-inputs/O124/s32-negative-outside/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0447`。主位置は `main.bnt` の `2147483648s32`（[51,64)）。 01-04「Integer」の直接の単項マイナスだけを例外とする規則。同じ幅の受理例の最小値と比較する。 |
| s64-negative-outside | `main.bnt` ← `cli-inputs/O124/s64-negative-outside/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0408`。主位置は `main.bnt` の `9223372036854775808s64`（[51,73)）。 01-04「Integer」の直接の単項マイナスだけを例外とする規則。同じ幅の受理例の最小値と比較する。 [02-10「Internal representation of diagnostics」](../../../design/02-impl/02-10-diagnostics.md#internal-representation-of-diagnostics) の規則では、括弧内の `s64` リテラルだけを指す。 実装の読み取り（[typeck/generate.rs](../../../../crates/benitoite/src/typeck/generate.rs) の `unary` と `literal` による E0408 とその主位置）。 |
| s8-below-minimum | `main.bnt` ← `cli-inputs/O124/s8-below-minimum/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否 `E0447`。主位置は `main.bnt` の `-129s8`（[48,54)）。01-04「Integer」の符号込みの値域。[02-10「Internal representation of diagnostics」](../../../design/02-impl/02-10-diagnostics.md#internal-representation-of-diagnostics) の直接の単項マイナスの規則では負号を含める。 実装の読み取り（[typeck/generate.rs](../../../../crates/benitoite/src/typeck/generate.rs) の `unary` と `literal`）により、主位置に負号を含める。 |
| s16-below-minimum | `main.bnt` ← `cli-inputs/O124/s16-below-minimum/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否 `E0447`。主位置は `main.bnt` の `-32769s16`（[49,58)）。01-04「Integer」の符号込みの値域。[02-10「Internal representation of diagnostics」](../../../design/02-impl/02-10-diagnostics.md#internal-representation-of-diagnostics) の直接の単項マイナスの規則では負号を含める。 実装の読み取り（[typeck/generate.rs](../../../../crates/benitoite/src/typeck/generate.rs) の `unary` と `literal`）により、主位置に負号を含める。 |
| s32-below-minimum | `main.bnt` ← `cli-inputs/O124/s32-below-minimum/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否 `E0447`。主位置は `main.bnt` の `-2147483649s32`（[49,63)）。01-04「Integer」の符号込みの値域。[02-10「Internal representation of diagnostics」](../../../design/02-impl/02-10-diagnostics.md#internal-representation-of-diagnostics) の直接の単項マイナスの規則では負号を含める。 実装の読み取り（[typeck/generate.rs](../../../../crates/benitoite/src/typeck/generate.rs) の `unary` と `literal`）により、主位置に負号を含める。 |
| s64-below-minimum | `main.bnt` ← `cli-inputs/O124/s64-below-minimum/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否 `E0408`。主位置は `main.bnt` の `-9223372036854775809s64`（[49,72)）。01-04「Integer」の符号込みの値域。[02-10「Internal representation of diagnostics」](../../../design/02-impl/02-10-diagnostics.md#internal-representation-of-diagnostics) の直接の単項マイナスの規則では負号を含める。 実装の読み取り（[typeck/generate.rs](../../../../crates/benitoite/src/typeck/generate.rs) の `unary` と `literal`）により、主位置に負号を含める。 |

### O125

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o125_byte_value_range`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[01-04-types-basic.md](../../../design/01-spec/01-04-types-basic.md) の `Basic types semantics`、[c11-byte-arithmetic.bnt](../../../../crates/benitoite/testdata/types/c11-byte-arithmetic.bnt)、[c11-byte-arithmetic.exit](../../../../crates/benitoite/testdata/types/c11-byte-arithmetic.exit)、[c11-byte-arithmetic.diag.json](../../../../crates/benitoite/testdata/types/c11-byte-arithmetic.diag.json)、[width-bits.bnt](../../../../crates/benitoite/testdata/stdlib/width-bits.bnt)、[width-bits.exit](../../../../crates/benitoite/testdata/stdlib/width-bits.exit)、[width-bits.stdout](../../../../crates/benitoite/testdata/stdlib/width-bits.stdout)、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (byte upper endpoint) | `main.bnt` ← `cli-inputs/O125/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (byte lower endpoint) | `main.bnt` ← `cli-inputs/O125/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 03 (byte literal differs) | `main.bnt` ← `cli-inputs/O125/03/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `1u8`（[55,58)）。 |
| 04 (byte literal is outside the range) | `main.bnt` ← `cli-inputs/O125/04/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0446`。主位置は `main.bnt` の `256u8`（[42,47)）。 |
| c11-byte-arithmetic | `c11-byte-arithmetic.bnt` ← `crates/benitoite/testdata/types/c11-byte-arithmetic.bnt` | `.` / 標準 | `["check", "--report=json", "c11-byte-arithmetic.bnt"]` | 終了 2。共通の検査報告。`E0405`（error、c11-byte-arithmetic.bnt [75,80)）。診断本文と補助位置はゴールデンを参照する。 |
| width-bits | `width-bits.bnt` ← `crates/benitoite/testdata/stdlib/width-bits.bnt` | `.` / 標準 | `["run", "--diagnostics=json", "width-bits.bnt"]` | 終了 0。 stdout は `crates/benitoite/testdata/stdlib/width-bits.stdout` の全バイト。 |

### O126

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o126_character_value_range`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[01-04-types-basic.md](../../../design/01-spec/01-04-types-basic.md) の `Basic types semantics`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (character comparison holds) | `main.bnt` ← `cli-inputs/O126/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (character comparison fails) | `main.bnt` ← `cli-inputs/O126/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `'a'`（[61,64)）。 |

### O127

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o127_string_character_range`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[01-04-types-basic.md](../../../design/01-spec/01-04-types-basic.md) の `Basic types semantics`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (characters inside the range) | `main.bnt` ← `cli-inputs/O127/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (characters outside the range) | `main.bnt` ← `cli-inputs/O127/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `"Abc"`（[130,135)）。 |

### O128

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o128_float_and_float32`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[01-04-types-basic.md](../../../design/01-spec/01-04-types-basic.md) の `Basic types semantics`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`、[width-f32-convert-math.bnt](../../../../crates/benitoite/testdata/stdlib/width-f32-convert-math.bnt)、[width-f32-convert-math.exit](../../../../crates/benitoite/testdata/stdlib/width-f32-convert-math.exit)、[width-f32-convert-math.stdout](../../../../crates/benitoite/testdata/stdlib/width-f32-convert-math.stdout)、[float_semantics.bnt](../../../../crates/benitoite/testdata/eval/float_semantics.bnt)、[float_semantics.exit](../../../../crates/benitoite/testdata/eval/float_semantics.exit)、[float_semantics.stdout](../../../../crates/benitoite/testdata/eval/float_semantics.stdout)。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (float literals satisfy their ranges) | `main.bnt` ← `cli-inputs/O128/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (false branch does not exclude NaN) | `main.bnt` ← `cli-inputs/O128/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `x`（[96,97)）。 |
| f32-class | `width-f32-convert-math.bnt` ← `crates/benitoite/testdata/stdlib/width-f32-convert-math.bnt` | `.` / 標準 | `["run", "--diagnostics=json", "width-f32-convert-math.bnt"]` | 終了 0。 stdout は `crates/benitoite/testdata/stdlib/width-f32-convert-math.stdout` の全バイト。 Float32 の分類と通常値の実行。 |
| f64-class | `float_semantics.bnt` ← `crates/benitoite/testdata/eval/float_semantics.bnt` | `.` / 標準 | `["run", "--diagnostics=json", "float_semantics.bnt"]` | 終了 0。 stdout は `crates/benitoite/testdata/eval/float_semantics.stdout` の全バイト。 Float の分類と通常値の実行。 |

### O129

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o129_decimal_range_and_comparison`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[01-04-types-basic.md](../../../design/01-spec/01-04-types-basic.md) の `Basic types semantics`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (decimal scales normalize) | `main.bnt` ← `cli-inputs/O129/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (decimal equality differs) | `main.bnt` ← `cli-inputs/O129/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `1.0m`（[60,64)）。 |

### O130

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o130_string_lengths`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (byte length and character count differ) | `main.bnt` ← `cli-inputs/O130/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (two byte character is not three bytes) | `main.bnt` ← `cli-inputs/O130/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `"é"`（[74,78)）。 |

### O131

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o131_list_length`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `list_head_tail_append_precise_results`、[refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `list_map_filter_precise_results`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`、[refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `list_length_relations_follow_lean_entry`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (same length flows) | `main.bnt` ← `cli-inputs/O131/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (different lengths do not flow) | `main.bnt` ← `cli-inputs/O131/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `xs`（[160,162)）。 |
| 03 (list expression has the exact length) | `main.bnt` ← `cli-inputs/O131/03/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| head-01 (head None branch knows the list is empty) | `main.bnt` ← `cli-inputs/O131/head-01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| head-02 (tail Some field is one shorter) | `main.bnt` ← `cli-inputs/O131/head-02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| head-03 (append result is nonempty) | `main.bnt` ← `cli-inputs/O131/head-03/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| head-04 (append result does not have two elements) | `main.bnt` ← `cli-inputs/O131/head-04/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `List.append(xs: xs, x: 1)`（[134,159)）。 |
| head-05 (head None branch cannot pass the list as nonempty) | `main.bnt` ← `cli-inputs/O131/head-05/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `xs`（[183,185)）。 |
| head-06 (head Some branch does not prove nonempty for a refined callback) | `main.bnt` ← `cli-inputs/O131/head-06/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `xs`（[203,205)）。 |
| head-07 (head branch passes an ordinary function to a refined callback position) | `main.bnt` ← `cli-inputs/O131/head-07/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| head-08 (head branch cannot pass a refined callback to an ordinary position) | `main.bnt` ← `cli-inputs/O131/head-08/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `k`（[266,267)）。 |
| head-09 (head None fact discharges a slot-referencing callback parameter) | `main.bnt` ← `cli-inputs/O131/head-09/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| head-10 (head Some branch cannot discharge a slot-referencing callback parameter) | `main.bnt` ← `cli-inputs/O131/head-10/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `zero`（[401,405)）。 |
| map-01 (map result has the length of xs) | `main.bnt` ← `cli-inputs/O131/map-01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| map-02 (map result is not one longer than xs) | `main.bnt` ← `cli-inputs/O131/map-02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `List.map(xs: xs, f: f)`（[142,164)）。 |
| map-03 (filter result is not required to keep the length) | `main.bnt` ← `cli-inputs/O131/map-03/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `List.filter(xs: xs, p: p)`（[138,163)）。 |
| map-04 (filter result is at most as long as xs) | `main.bnt` ← `cli-inputs/O131/map-04/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| map-05 (map result bound to a local keeps the length) | `main.bnt` ← `cli-inputs/O131/map-05/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| map-06 (map result fits an argument that refers to xs) | `main.bnt` ← `cli-inputs/O131/map-06/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| map-07 (filter result does not fit an argument that requires the length of xs) | `main.bnt` ← `cli-inputs/O131/map-07/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `List.filter(xs: xs, p: p)`（[181,206)）。 |
| map-08 (map then replace the reference) | `main.bnt` ← `cli-inputs/O131/map-08/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| map-09 (length of a non-value map cannot relate to xs) | `main.bnt` ← `cli-inputs/O131/map-09/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `n`（[171,172)）。 |
| map-10 (length of a local map relates to xs with a proof) | `main.bnt` ← `cli-inputs/O131/map-10/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| reverse-preserves-length | `main.bnt` ← `cli-inputs/O131/reverse-preserves-length/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理、長さを保つ。 |
| reverse-does-not-add-an-element | `main.bnt` ← `cli-inputs/O131/reverse-does-not-add-an-element/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否 E0474、`main.bnt` の `List.reverse(xs: xs)`（[101,121)）。1 長いとは証明しない。 |
| reverse-result-satisfies-the-callback-length | `main.bnt` ← `cli-inputs/O131/reverse-result-satisfies-the-callback-length/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理、長さを保つ。 |

### O132

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o132_bytes_length`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (same bytes length flows) | `main.bnt` ← `cli-inputs/O132/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (different bytes lengths do not flow) | `main.bnt` ← `cli-inputs/O132/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `bs`（[146,148)）。 |

### O133

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o133_map_size_and_variance`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (map size flows) | `main.bnt` ← `cli-inputs/O133/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (map value position is covariant) | `main.bnt` ← `cli-inputs/O133/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 03 (map key position is invariant) | `main.bnt` ← `cli-inputs/O133/03/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0401`。主位置は `main.bnt` の `m`（[149,150)）。 |
| 04 (refined map key cannot widen) | `main.bnt` ← `cli-inputs/O133/04/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0401`。主位置は `main.bnt` の `m`（[133,134)）。 |

### O134

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o134_set_size_and_invariance`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (set size flows) | `main.bnt` ← `cli-inputs/O134/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (set element position is invariant) | `main.bnt` ← `cli-inputs/O134/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0401`。主位置は `main.bnt` の `s`（[69,70)）。 |

### O135

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o135_record_fields_and_whole_condition`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[l21_json.rs](../../../../crates/benitoite/tests/l21_json.rs) の `refined_record_decode_checks_in_order`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (field and whole refinement hold) | `main.bnt` ← `cli-inputs/O135/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (field refinement fails) | `main.bnt` ← `cli-inputs/O135/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `0`（[117,118)）。 |
| 03 (whole record refinement fails) | `main.bnt` ← `cli-inputs/O135/03/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `Box(n: 0)`（[94,103)）。 |
| codec-valid | `main.bnt` ← `cli-inputs/O135/codec-valid/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout 空。decodeWindow の期待値は入力に固定した `valid` の比較式。main は Result[Unit, String]、expanded は空。 |
| codec-low | `main.bnt` ← `cli-inputs/O135/codec-low/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout 空。decodeWindow の期待値は入力に固定した `low` の比較式。main は Result[Unit, String]、expanded は空。 |
| codec-high | `main.bnt` ← `cli-inputs/O135/codec-high/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout 空。decodeWindow の期待値は入力に固定した `high` の比較式。main は Result[Unit, String]、expanded は空。 |
| codec-whole | `main.bnt` ← `cli-inputs/O135/codec-whole/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout 空。decodeWindow の期待値は入力に固定した `whole` の比較式。main は Result[Unit, String]、expanded は空。 |
| codec-kind | `main.bnt` ← `cli-inputs/O135/codec-kind/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout 空。decodeWindow の期待値は入力に固定した `kind` の比較式。main は Result[Unit, String]、expanded は空。 |
| codec-extra | `main.bnt` ← `cli-inputs/O135/codec-extra/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout 空。decodeWindow の期待値は入力に固定した `extra` の比較式。main は Result[Unit, String]、expanded は空。 |

### O136

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o136_dependent_endpoints_and_linear_relations`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (dependent argument endpoint flows) | `main.bnt` ← `cli-inputs/O136/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (dependent result endpoint flows) | `main.bnt` ← `cli-inputs/O136/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 03 (dependent argument endpoint fails) | `main.bnt` ← `cli-inputs/O136/03/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `2`（[136,137)）。 |
| 04 (dependent result endpoint is too strong) | `main.bnt` ← `cli-inputs/O136/04/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `inc(x: p)`（[166,175)）。 |

### O137

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o137_arithmetic_contracts`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[width-signed-s8-add-overflow.bnt](../../../../crates/benitoite/testdata/eval/width-signed-s8-add-overflow.bnt)、[width-signed-s8-add-overflow.exit](../../../../crates/benitoite/testdata/eval/width-signed-s8-add-overflow.exit)、[width-signed-s8-add-overflow.diag.json](../../../../crates/benitoite/testdata/eval/width-signed-s8-add-overflow.diag.json)、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (addition and negation carry their relations) | `main.bnt` ← `cli-inputs/O137/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (subtraction does not prove the addition relation) | `main.bnt` ← `cli-inputs/O137/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `x - 1`（[68,73)）。 |
| 03 (a width overflow keeps the normal result contract) | `main.bnt` ← `cli-inputs/O137/03/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| width-signed-s8-add-overflow | `width-signed-s8-add-overflow.bnt` ← `crates/benitoite/testdata/eval/width-signed-s8-add-overflow.bnt` | `.` / 標準 | `["run", "--diagnostics=json", "width-signed-s8-add-overflow.bnt"]` | 終了 1。`R0102`（error、width-signed-s8-add-overflow.bnt [105,110)）。診断本文と補助位置はゴールデンを参照する。 stdout は空。 静的受理とは別に、実行時 Stop で正常値はない。 |

### O138

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o138_branch_and_short_circuit_facts`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`、[refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `list_at_calls_follow_lean_entry`。[03-06「List」](../../../design/03-interop/03-06-stdlib.md#list) の `List.at` の契約に従う。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (true branch carries the comparison) | `main.bnt` ← `cli-inputs/O138/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (short circuit right operand sees the left fact) | `main.bnt` ← `cli-inputs/O138/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 03 (false branch does not prove positivity) | `main.bnt` ← `cli-inputs/O138/03/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `x`（[152,153)）。 |
| match-guard-boundary | `main.bnt` ← `cli-inputs/O138/match-guard-boundary/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `i`（[158,159)）。 `List.at` の添字の義務に match の guard の `and` を if と同じ証拠として使わない。 |

### O139

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o139_named_function_and_lambda_contracts`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (annotated lambda keeps its contract) | `main.bnt` ← `cli-inputs/O139/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (lambda result must satisfy the expected result) | `main.bnt` ← `cli-inputs/O139/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `bad`（[245,248)）。 |

### O140

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o140_higher_order_contracts`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (callback result is covariant) | `main.bnt` ← `cli-inputs/O140/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (callback argument is contravariant) | `main.bnt` ← `cli-inputs/O140/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 03 (callback result cannot drop the refinement) | `main.bnt` ← `cli-inputs/O140/03/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `bad`（[195,198)）。 |
| 04 (callback argument cannot be narrowed) | `main.bnt` ← `cli-inputs/O140/04/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `narrow`（[172,178)）。 |
| 05 (map callback cannot narrow the element) | `main.bnt` ← `cli-inputs/O140/05/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `g`（[132,133)）。 |
| 06 (map callback accepts the refined element) | `main.bnt` ← `cli-inputs/O140/06/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 07 (filter predicate cannot narrow the element) | `main.bnt` ← `cli-inputs/O140/07/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `p`（[135,136)）。 |
| 08 (filter predicate accepts the refined element) | `main.bnt` ← `cli-inputs/O140/08/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 09 (map callback argument refers to another parameter) | `main.bnt` ← `cli-inputs/O140/09/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 10 (map callback argument cannot require more than the element) | `main.bnt` ← `cli-inputs/O140/10/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `g`（[158,159)）。 |

### O141

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o141_permission_uses_and_target_membership`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`。

02 の主位置は [02-10「Internal representation of diagnostics」](../../../design/02-impl/02-10-diagnostics.md#internal-representation-of-diagnostics) の E0519 と [scope-effect-at-help.diag.json](../../../../crates/benitoite/testdata/types/scope-effect-at-help.diag.json) の呼び出し名の位置を根拠とする。Rust 原本の `run_rows` には補助の外部ファイルがないので、置くものはない。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (the caller's range variable covers itself) | `main.bnt` ← `cli-inputs/O141/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (top does not cover the caller's range variable) | `main.bnt` ← `cli-inputs/O141/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0519`。主位置は `main.bnt` の `File.readTextIn`（[161,176)）。 |

### O142

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o142_nonempty_list_is_usable`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[nonempty-list-test.bnt](../r70/r70.24/sources/nonempty-list-test.bnt)、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (fromList success feeds head and tail) | `main.bnt` ← `cli-inputs/O142/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (tail can be empty) | `main.bnt` ← `cli-inputs/O142/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `NonEmptyList.tail(value: ne)`（[263,291)）。 |
| 03 (append result feeds head) | `main.bnt` ← `cli-inputs/O142/03/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 04 (append does not make its input nonempty) | `main.bnt` ← `cli-inputs/O142/04/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `rest`（[173,177)）。 |
| 05 (refined parameter feeds head) | `main.bnt` ← `cli-inputs/O142/05/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 06 (map result remains nonempty) | `main.bnt` ← `cli-inputs/O142/06/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 07 (map result has the original length) | `main.bnt` ← `cli-inputs/O142/07/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 08 (map result cannot have one extra element) | `main.bnt` ← `cli-inputs/O142/08/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `NonEmptyList.map(value: ne, f: f)`（[216,249)）。 |
| 09 (map cannot increase the length) | `main.bnt` ← `cli-inputs/O142/09/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `NonEmptyList.map(value: value, f: f)`（[208,244)）。 |
| 10 (possibly empty list cannot feed head) | `main.bnt` ← `cli-inputs/O142/10/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `xs`（[118,120)）。 |
| 11 (outer scrutinee is not refined by a list pattern) | `main.bnt` ← `cli-inputs/O142/11/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `xs`（[156,158)）。 |
| 12 (pattern head is available) | `main.bnt` ← `cli-inputs/O142/12/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 13 (head function cannot accept an arbitrary list) | `main.bnt` ← `cli-inputs/O142/13/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `NonEmptyList.head`（[160,177)）。 |
| 14 (nonempty alias removes the empty arm) | `main.bnt` ← `cli-inputs/O142/14/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 15 (the tail of a nonempty list may be empty) | `main.bnt` ← `cli-inputs/O142/15/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `rest`（[214,218)）。 |
| asserts | `nonempty-list-test.bnt` ← `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r70/r70.24/sources/nonempty-list-test.bnt` | `.` / 標準 | `["test", "nonempty-list-test.bnt"]` | 終了 0。ファイル内の各 assert が成立し、テスト成功 1 件。型はソース内の消費側、効果は Assert.Check。通常 test では proofSteps を比較しない（非実行報告ではない）。 |

### O143

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o143_same_length_index_is_usable`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `range_get_matches_the_retained_list_index`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (same length refinements flow) | `main.bnt` ← `cli-inputs/O143/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (checked index projection is safe) | `main.bnt` ← `cli-inputs/O143/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 03 (different length refinements do not flow) | `main.bnt` ← `cli-inputs/O143/03/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `right`（[289,294)）。 |
| range_get_matches_the_retained_list_index | `main.bnt` ← `cli-inputs/O143/range_get_matches_the_retained_list_index/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `"true\ntrue\n"`。実行前報告の宣言効果は Console.Write、main は Result[Unit, String]。 |

### O144

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o144_logic_measure_and_target_membership`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (linear logic and builtin measures) | `main.bnt` ← `cli-inputs/O144/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 02 (target membership is kept) | `main.bnt` ← `cli-inputs/O144/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 03 (nested measures are excluded) | `main.bnt` ← `cli-inputs/O144/03/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0470`。主位置は `main.bnt` の `String.byteLength("a")`（[38,60)）。 |
| 04 (a broader target does not narrow) | `main.bnt` ← `cli-inputs/O144/04/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0401`。主位置は `main.bnt` の `value`（[119,124)）。 |
| DET-L18/forall-predicate | — | — | — | [DET-L18](#det-l18) の `forall-predicate`。実行を重ねない。 |

## 上限と報告

### O145

固定。根拠は [checked-lists-test.bnt](../r70/r70.24/sources/checked-lists-test.bnt)、[06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の `Options / Preflight report / Non-executing inspection report for main / Non-executing inspection report for tests`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Decision limits and steps accounting`、[mod.rs](../../../../crates/benitoite/src/cli/mod.rs) の `proof_steps_option_has_same_grammar_in_run_check_test`。

06-01「Non-executing inspection report for main」に従い、`main` に `Assert.Check` を宣言すると E0415 になる。Unit の `main` を添えた check/run は、同じファイルの `checkedLists` の本体を型検査して上限引数を照合する。assert 自体の実行と成功は `asserts` の test で照合する。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| asserts | `checked-lists-test.bnt` ← `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r70/r70.24/sources/checked-lists-test.bnt` | `.` / 標準 | `["test", "checked-lists-test.bnt"]` | 終了 0。ファイル内の各 assert が成立し、テスト成功 1 件。型はソース内の消費側、効果は Assert.Check。通常 test では proofSteps を比較しない（非実行報告ではない）。 |
| check-default | `main.bnt` ← `cli-inputs/O145/check-default/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 終了 0、proofSteps.limit は 100000・default。 main は Unit、純粋。元の assert は通常 test の対照で実行する。 |
| check-25000 | `main.bnt` ← `cli-inputs/O145/check-default/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=25000", "main.bnt"]` | 終了 0、proofSteps.limit は 25000・commandLine。 main は Unit、純粋。元の assert は通常 test の対照で実行する。 |
| check-0 | `main.bnt` ← `cli-inputs/O145/check-default/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=0", "main.bnt"]` | 終了 2、型検査・実行なし。stdout の単一報告の status は usageError、stderr 空。診断のソース位置・型・効果・上限は対象外（引数で停止）。 |
| check-no | `main.bnt` ← `cli-inputs/O145/check-default/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=no", "main.bnt"]` | 終了 2、型検査・実行なし。stdout の単一報告の status は usageError、stderr 空。診断のソース位置・型・効果・上限は対象外（引数で停止）。 |
| check-18446744073709551616 | `main.bnt` ← `cli-inputs/O145/check-default/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=18446744073709551616", "main.bnt"]` | 終了 2、型検査・実行なし。stdout の単一報告の status は usageError、stderr 空。診断のソース位置・型・効果・上限は対象外（引数で停止）。 |
| run-default | `main.bnt` ← `cli-inputs/O145/check-default/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、proofSteps.limit は 100000・default。 main は Unit、純粋。元の assert は通常 test の対照で実行する。 stdout 空、stderr は実行前報告一行。 |
| run-25000 | `main.bnt` ← `cli-inputs/O145/check-default/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "--proof-steps=25000", "main.bnt"]` | 終了 0、proofSteps.limit は 25000・commandLine。 main は Unit、純粋。元の assert は通常 test の対照で実行する。 stdout 空、stderr は実行前報告一行。 |
| run-0 | `main.bnt` ← `cli-inputs/O145/check-default/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "--proof-steps=0", "main.bnt"]` | 終了 2、型検査・実行なし。stdout 空、stderr の使用法エラー、実行前報告なし。診断のソース位置・型・効果・上限は対象外（引数で停止）。 |
| run-no | `main.bnt` ← `cli-inputs/O145/check-default/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "--proof-steps=no", "main.bnt"]` | 終了 2、型検査・実行なし。stdout 空、stderr の使用法エラー、実行前報告なし。診断のソース位置・型・効果・上限は対象外（引数で停止）。 |
| run-18446744073709551616 | `main.bnt` ← `cli-inputs/O145/check-default/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "--proof-steps=18446744073709551616", "main.bnt"]` | 終了 2、型検査・実行なし。stdout 空、stderr の使用法エラー、実行前報告なし。診断のソース位置・型・効果・上限は対象外（引数で停止）。 |
| test-default | `main.bnt` ← `cli-inputs/O145/test-default/main.bnt` | `.` / 標準 | `["test", "--check", "--report=json", "main.bnt"]` | 終了 0、proofSteps.limit は 100000・default。 test のみ Assert.Check。 |
| test-25000 | `main.bnt` ← `cli-inputs/O145/test-default/main.bnt` | `.` / 標準 | `["test", "--check", "--report=json", "--proof-steps=25000", "main.bnt"]` | 終了 0、proofSteps.limit は 25000・commandLine。 test のみ Assert.Check。 |
| test-0 | `main.bnt` ← `cli-inputs/O145/test-default/main.bnt` | `.` / 標準 | `["test", "--check", "--report=json", "--proof-steps=0", "main.bnt"]` | 終了 2、型検査・実行なし。stdout の単一報告の status は usageError、stderr 空。診断のソース位置・型・効果・上限は対象外（引数で停止）。 |
| test-no | `main.bnt` ← `cli-inputs/O145/test-default/main.bnt` | `.` / 標準 | `["test", "--check", "--report=json", "--proof-steps=no", "main.bnt"]` | 終了 2、型検査・実行なし。stdout の単一報告の status は usageError、stderr 空。診断のソース位置・型・効果・上限は対象外（引数で停止）。 |
| test-18446744073709551616 | `main.bnt` ← `cli-inputs/O145/test-default/main.bnt` | `.` / 標準 | `["test", "--check", "--report=json", "--proof-steps=18446744073709551616", "main.bnt"]` | 終了 2、型検査・実行なし。stdout の単一報告の status は usageError、stderr 空。診断のソース位置・型・効果・上限は対象外（引数で停止）。 |

### O146

固定。根拠は [06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の `Options / Preflight report / Non-executing inspection report for main / Non-executing inspection report for tests`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Decision limits and steps accounting`、[limit_reports.rs](../../../../crates/benitoite/tests/cli_process/limit_reports.rs) の `proof_steps_report_function_limits_and_leaf_outcomes`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| plain-default | `main.bnt` ← `cli-inputs/O146/plain-default/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理、診断なし。main は Unit、純粋。shift の型は同じ。入口の上限 100000・default。明示の functions 行なし。 |
| plain-entryPackage | `main.bnt` ← `cli-inputs/O146/plain-default/main.bnt`<br>`package.bnt` ← `cli-inputs/O146/plain-entryPackage/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 受理、診断なし。main は Unit、純粋。shift の型は同じ。入口の上限 17000・entryPackage。明示の functions 行なし。 |
| plain-commandLine | `main.bnt` ← `cli-inputs/O146/plain-default/main.bnt`<br>`package.bnt` ← `cli-inputs/O146/plain-entryPackage/package.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=50000", "."]` | 受理、診断なし。main は Unit、純粋。shift の型は同じ。入口の上限 50000・commandLine。明示の functions 行なし。 |
| annotated-default | `main.bnt` ← `cli-inputs/O146/annotated-default/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理、診断なし。main は Unit、純粋。shift の型は同じ。入口の上限 100000・default。shift の名の位置で 200,000・function。 |
| annotated-entryPackage | `main.bnt` ← `cli-inputs/O146/annotated-default/main.bnt`<br>`package.bnt` ← `cli-inputs/O146/plain-entryPackage/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 受理、診断なし。main は Unit、純粋。shift の型は同じ。入口の上限 17000・entryPackage。shift の名の位置で 200,000・function。 |
| annotated-commandLine | `main.bnt` ← `cli-inputs/O146/annotated-default/main.bnt`<br>`package.bnt` ← `cli-inputs/O146/plain-entryPackage/package.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=50000", "."]` | 受理、診断なし。main は Unit、純粋。shift の型は同じ。入口の上限 50000・commandLine。shift の名の位置で 200,000・function。 |

### O147

固定。根拠は [06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の `Options / Preflight report / Non-executing inspection report for main / Non-executing inspection report for tests`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Decision limits and steps accounting`、[checks.md](../r70/checks.md) の `設定と表示の反例の固定`、[main.bnt](../r70/r70.24/sources/settings-entry/main.bnt)、[limit_reports.rs](../../../../crates/benitoite/tests/cli_process/limit_reports.rs) の `dependency_packages_report_their_conditions_and_function_limits`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| entry-and-dependencies | `main.bnt` ← `cli-inputs/O147/entry-and-dependencies/main.bnt`<br>`package.bnt` ← `cli-inputs/O147/entry-and-dependencies/package.bnt`<br>`deps/dep/package.bnt` ← `cli-inputs/O147/entry-and-dependencies/deps/dep/package.bnt`<br>`deps/dep/Limits.bnt` ← `cli-inputs/O147/entry-and-dependencies/deps/dep/Limits.bnt`<br>`deps/other/package.bnt` ← `cli-inputs/O147/entry-and-dependencies/deps/other/package.bnt`<br>`deps/other/Limits.bnt` ← `cli-inputs/O147/entry-and-dependencies/deps/other/Limits.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 受理。入口 17,000・entryPackage、Dep 60,000・dependencyPackage、Other 100,000・default、fixed 9,000・function。main は Unit、純粋。 |

### O148

固定。根拠は [06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の `Options / Preflight report / Non-executing inspection report for main / Non-executing inspection report for tests`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Decision limits and steps accounting`、[checks.md](../r70/checks.md) の `設定と表示の反例の固定`、[limit_reports.rs](../../../../crates/benitoite/tests/cli_process/limit_reports.rs) の `limits_headers_are_rejected_outside_their_config_block`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| max-call-stack-entry | `main.bnt` ← `cli-inputs/O148/max-call-stack-entry/main.bnt`<br>`package.bnt` ← `cli-inputs/O148/max-call-stack-entry/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 受理、Unit、純粋。limits.maxCallStack は 2MiB・entryPackage、bytes = 2097152。 |
| max-call-stack-dependency | `main.bnt` ← `cli-inputs/O148/max-call-stack-entry/main.bnt`<br>`package.bnt` ← `cli-inputs/O148/max-call-stack-dependency/package.bnt`<br>`dep/package.bnt` ← `cli-inputs/O148/max-call-stack-dependency/dep/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 拒否 E0931、`dep/package.bnt` の `max-call-stack`（[49,63)）。型・効果・proofSteps は対象外（設定の拒否）。 |
| max-call-stack-out-of-range | `main.bnt` ← `cli-inputs/O148/max-call-stack-entry/main.bnt`<br>`package.bnt` ← `cli-inputs/O148/max-call-stack-out-of-range/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 拒否 E0930、`package.bnt` の `"1"`（[22,25)）。型・効果・proofSteps は対象外（設定の拒否）。 |
| wasm-memory-entry | `main.bnt` ← `cli-inputs/O148/max-call-stack-entry/main.bnt`<br>`package.bnt` ← `cli-inputs/O148/wasm-memory-entry/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 受理、Unit、純粋。limits.wasmMemory は 4MiB・entryPackage、bytes = 4194304。 |
| wasm-memory-dependency | `main.bnt` ← `cli-inputs/O148/max-call-stack-entry/main.bnt`<br>`package.bnt` ← `cli-inputs/O148/max-call-stack-dependency/package.bnt`<br>`dep/package.bnt` ← `cli-inputs/O148/wasm-memory-dependency/dep/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 拒否 E0931、`dep/package.bnt` の `wasm-memory`（[49,60)）。型・効果・proofSteps は対象外（設定の拒否）。 |
| wasm-memory-out-of-range | `main.bnt` ← `cli-inputs/O148/max-call-stack-entry/main.bnt`<br>`package.bnt` ← `cli-inputs/O148/wasm-memory-out-of-range/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 拒否 E0930、`package.bnt` の `"1048575"`（[19,28)）。型・効果・proofSteps は対象外（設定の拒否）。 |
| wasm-fuel-entry | `main.bnt` ← `cli-inputs/O148/max-call-stack-entry/main.bnt`<br>`package.bnt` ← `cli-inputs/O148/wasm-fuel-entry/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 受理、Unit、純粋。limits.wasmFuel は 7・entryPackage、数値で bytes 欄なし。 |
| wasm-fuel-dependency | `main.bnt` ← `cli-inputs/O148/max-call-stack-entry/main.bnt`<br>`package.bnt` ← `cli-inputs/O148/max-call-stack-dependency/package.bnt`<br>`dep/package.bnt` ← `cli-inputs/O148/wasm-fuel-dependency/dep/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 拒否 E0931、`dep/package.bnt` の `wasm-fuel`（[49,58)）。型・効果・proofSteps は対象外（設定の拒否）。 |
| wasm-fuel-out-of-range | `main.bnt` ← `cli-inputs/O148/max-call-stack-entry/main.bnt`<br>`package.bnt` ← `cli-inputs/O148/wasm-fuel-out-of-range/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 拒否 E0930、`package.bnt` の `"0"`（[17,20)）。型・効果・proofSteps は対象外（設定の拒否）。 |
| wasm-transfer-entry | `main.bnt` ← `cli-inputs/O148/max-call-stack-entry/main.bnt`<br>`package.bnt` ← `cli-inputs/O148/wasm-transfer-entry/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 受理、Unit、純粋。limits.wasmTransfer は 3MiB・entryPackage、bytes = 3145728。 |
| wasm-transfer-dependency | `main.bnt` ← `cli-inputs/O148/max-call-stack-entry/main.bnt`<br>`package.bnt` ← `cli-inputs/O148/max-call-stack-dependency/package.bnt`<br>`dep/package.bnt` ← `cli-inputs/O148/wasm-transfer-dependency/dep/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 拒否 E0931、`dep/package.bnt` の `wasm-transfer`（[49,62)）。型・効果・proofSteps は対象外（設定の拒否）。 |
| wasm-transfer-out-of-range | `main.bnt` ← `cli-inputs/O148/max-call-stack-entry/main.bnt`<br>`package.bnt` ← `cli-inputs/O148/wasm-transfer-out-of-range/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 拒否 E0930、`package.bnt` の `"4294967297"`（[21,33)）。型・効果・proofSteps は対象外（設定の拒否）。 |

### O149

固定。根拠は [06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の `Options / Preflight report / Non-executing inspection report for main / Non-executing inspection report for tests`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Decision limits and steps accounting`、[checks.md](../r70/checks.md) の `設定と表示の反例の固定`、[limit_reports.rs](../../../../crates/benitoite/tests/cli_process/limit_reports.rs) の `limits_headers_are_rejected_outside_their_config_block`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| entry | `main.bnt` ← `cli-inputs/O149/entry/main.bnt`<br>`package.bnt` ← `cli-inputs/O149/entry/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 拒否 E0901、`package.bnt` の `allow-effects`（[7,20)）。型・効果・上限は対象外（設定の拒否）。 |
| dependency | `main.bnt` ← `cli-inputs/O149/entry/main.bnt`<br>`package.bnt` ← `cli-inputs/O149/dependency/package.bnt`<br>`dep/package.bnt` ← `cli-inputs/O149/dependency/dep/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 拒否 E0901、`dep/package.bnt` の `allow-effects`（[49,62)）。型・効果・上限は対象外（設定の拒否）。 |
| O115/function-run-allow | — | — | — | [O115](#o115) の `function-run-allow`。実行を重ねない。 |
| O115/function-run-deny | — | — | — | [O115](#o115) の `function-run-deny`。実行を重ねない。 |

### O150

固定。根拠は [06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の `Options / Preflight report / Non-executing inspection report for main / Non-executing inspection report for tests`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Decision limits and steps accounting`、[checks.md](../r70/checks.md) の `設定と表示の反例の固定`、[limit_reports.rs](../../../../crates/benitoite/tests/cli_process/limit_reports.rs) の `dependency_packages_report_their_conditions_and_function_limits`。

`unmarked` の上限は [limit_reports.rs](../../../../crates/benitoite/tests/cli_process/limit_reports.rs#L845-L874) の `proof_steps_report_function_limits_and_leaf_outcomes` と同じく、`proofSteps.work.conditionDetails[].attempts[].limit` で照合する。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| function | `main.bnt` ← `cli-inputs/O150/function/main.bnt`<br>`package.bnt` ← `cli-inputs/O150/function/package.bnt` | `.` / BENITOITE_DEV_PROOF_ATTEMPTS=1 | `["check", "--report=json", "--proof-steps=50000", "."]` | 受理。shift の実効上限 70,000・function、unmarked は 50,000・commandLine。main は Unit、純粋。 |
| cli | `main.bnt` ← `cli-inputs/O150/cli/main.bnt`<br>`package.bnt` ← `cli-inputs/O150/function/package.bnt` | `.` / BENITOITE_DEV_PROOF_ATTEMPTS=1 | `["check", "--report=json", "--proof-steps=50000", "."]` | 受理。shift の実効上限 50,000・commandLine、unmarked は 50,000・commandLine。main は Unit、純粋。 |
| entry | `main.bnt` ← `cli-inputs/O150/cli/main.bnt`<br>`package.bnt` ← `cli-inputs/O150/function/package.bnt` | `.` / BENITOITE_DEV_PROOF_ATTEMPTS=1 | `["check", "--report=json", "."]` | 受理。shift の実効上限 40,000・entryPackage、unmarked は 40,000・entryPackage。main は Unit、純粋。 |
| default | `main.bnt` ← `cli-inputs/O150/cli/main.bnt` | `.` / BENITOITE_DEV_PROOF_ATTEMPTS=1 | `["check", "--report=json", "."]` | 受理。shift の実効上限 100,000・default、unmarked は 100,000・default。main は Unit、純粋。 |

### O151

固定。根拠は [06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の `Options / Preflight report / Non-executing inspection report for main / Non-executing inspection report for tests`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Decision limits and steps accounting`、[checks.md](../r70/checks.md) の `設定と表示の反例の固定`、[limit_reports.rs](../../../../crates/benitoite/tests/cli_process/limit_reports.rs) の `dependency_packages_report_their_conditions_and_function_limits`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| with-cli | `main.bnt` ← `cli-inputs/O151/with-cli/main.bnt`<br>`package.bnt` ← `cli-inputs/O151/with-cli/package.bnt`<br>`deps/dep/package.bnt` ← `cli-inputs/O151/with-cli/deps/dep/package.bnt`<br>`deps/dep/Limits.bnt` ← `cli-inputs/O151/with-cli/deps/dep/Limits.bnt`<br>`deps/other/package.bnt` ← `cli-inputs/O151/with-cli/deps/other/package.bnt`<br>`deps/other/Limits.bnt` ← `cli-inputs/O151/with-cli/deps/other/Limits.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=50000", "."]` | 受理。Dep は 60,000・dependencyPackage、Other は 50,000・commandLine。入口は 50,000・commandLine、入口の設定を依存へ伝播しない。main は Unit、純粋。 |
| without-cli | `main.bnt` ← `cli-inputs/O151/with-cli/main.bnt`<br>`package.bnt` ← `cli-inputs/O151/with-cli/package.bnt`<br>`deps/dep/package.bnt` ← `cli-inputs/O151/with-cli/deps/dep/package.bnt`<br>`deps/dep/Limits.bnt` ← `cli-inputs/O151/with-cli/deps/dep/Limits.bnt`<br>`deps/other/package.bnt` ← `cli-inputs/O151/with-cli/deps/other/package.bnt`<br>`deps/other/Limits.bnt` ← `cli-inputs/O151/with-cli/deps/other/Limits.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 受理。Dep は 60,000・dependencyPackage、Other は 100,000・default。入口は 40,000・entryPackage、入口の設定を依存へ伝播しない。main は Unit、純粋。 |
| O148/max-call-stack-dependency | — | — | — | [O148](#o148) の `max-call-stack-dependency`。実行を重ねない。 |
| O148/wasm-memory-dependency | — | — | — | [O148](#o148) の `wasm-memory-dependency`。実行を重ねない。 |
| O148/wasm-fuel-dependency | — | — | — | [O148](#o148) の `wasm-fuel-dependency`。実行を重ねない。 |
| O148/wasm-transfer-dependency | — | — | — | [O148](#o148) の `wasm-transfer-dependency`。実行を重ねない。 |

### O152

固定。根拠は [06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の `Options / Preflight report / Non-executing inspection report for main / Non-executing inspection report for tests`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Decision limits and steps accounting`、[refinement-e0474-known-facts-limit.bnt](../../../../crates/benitoite/testdata/types/refinement-e0474-known-facts-limit.bnt)、[refinement-e0474-known-facts-limit.exit](../../../../crates/benitoite/testdata/types/refinement-e0474-known-facts-limit.exit)、[refinement-e0474-known-facts-limit.diag.json](../../../../crates/benitoite/testdata/types/refinement-e0474-known-facts-limit.diag.json)、[refinement-e0474-unproved-goal.bnt](../../../../crates/benitoite/testdata/types/refinement-e0474-unproved-goal.bnt)、[refinement-e0474-unproved-goal.exit](../../../../crates/benitoite/testdata/types/refinement-e0474-unproved-goal.exit)、[refinement-e0474-unproved-goal.diag.json](../../../../crates/benitoite/testdata/types/refinement-e0474-unproved-goal.diag.json)、[limit_reports.rs](../../../../crates/benitoite/tests/cli_process/limit_reports.rs) の `proof_steps_report_function_limits_and_leaf_outcomes`。

steps の本体は [refinement-e0475-steps-exhausted.bnt](../../../../crates/benitoite/testdata/types/refinement-e0475-steps-exhausted.bnt) から先頭のコメント 2 行（215 バイト）を除いたものと一致する。[診断のゴールデン](../../../../crates/benitoite/testdata/types/refinement-e0475-steps-exhausted.diag.json) の主位置からその差を引いた。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| plain | `main.bnt` ← `cli-inputs/O152/plain/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。proved 1。 counting は proof-steps-v1。既定の入口上限、packages は空。合計と最大は原本の不等式による。 |
| annotated | `main.bnt` ← `cli-inputs/O152/annotated/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。proved 1、shift は 200,000・function。plain と conditions、maxUsed、measures が同じ。 counting は proof-steps-v1。既定の入口上限、packages は空。合計と最大は原本の不等式による。 |
| steps | `main.bnt` ← `cli-inputs/O152/steps/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。E0475 が 2 件。二つの `return s` で、主位置は `main.bnt` の `s`（[239,240) と [477,478)）。 stepsExceeded 2、maxUsed 100000、limited は 1,000・function。 counting は proof-steps-v1。既定の入口上限、packages は空。合計と最大は原本の不等式による。 |
| representation | `main.bnt` ← `cli-inputs/O152/representation/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。representation 2、0 < maxUsed < 100000、limited は 50,000・function。二つの E0481 は各 `return y` で、主位置は `main.bnt` の `y`（[150,151) と [332,333)）。 counting は proof-steps-v1。既定の入口上限、packages は空。合計と最大は原本の不等式による。 |
| refinement-e0474-known-facts-limit | `refinement-e0474-known-facts-limit.bnt` ← `crates/benitoite/testdata/types/refinement-e0474-known-facts-limit.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-e0474-known-facts-limit.bnt"]` | 終了 2。共通の検査報告。`E0474`（error、refinement-e0474-known-facts-limit.bnt [278,315)）。診断本文と補助位置はゴールデンを参照する。 conditions（proved, refuted, unproved, stepsExceeded, representation）は (2, 1, 0, 0, 0)。 |
| refinement-e0474-unproved-goal | `refinement-e0474-unproved-goal.bnt` ← `crates/benitoite/testdata/types/refinement-e0474-unproved-goal.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-e0474-unproved-goal.bnt"]` | 終了 2。共通の検査報告。`E0474`（error、refinement-e0474-unproved-goal.bnt [203,204)）。診断本文と補助位置はゴールデンを参照する。 conditions（proved, refuted, unproved, stepsExceeded, representation）は (0, 0, 1, 0, 0)。 |
| O145/run-default | — | — | — | [O145](#o145) の `run-default`。実行を重ねない。 |
| O145/test-default | — | — | — | [O145](#o145) の `test-default`。実行を重ねない。 |

### O153

固定。根拠は [06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の `Options / Preflight report / Non-executing inspection report for main / Non-executing inspection report for tests`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Decision limits and steps accounting`、[limit_reports.rs](../../../../crates/benitoite/tests/cli_process/limit_reports.rs) の `limits_report_command_line_values_and_defaults`。

resolved-check-error の main.bnt は [O152](#o152) の steps と同一である。入口の上限 1 は、既定の上限 100,000 でも打ち切った未注釈の義務を完了させない。`limited` の上限 1,000 は属性で決まり変わらない。根拠は 02-05「Decision limits and steps accounting」の次の操作と予約を上限内で行う規則である。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| default | `main.bnt` ← `cli-inputs/O153/default/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理、Unit、純粋。maxCallStack は 1GiB、1073741824 bytes、default。残りは wasmMemory 64MiB = 67108864 bytes、wasmFuel 10000000000、wasmTransfer 256MiB = 268435456 bytes、すべて default。 |
| 512MiB | `main.bnt` ← `cli-inputs/O153/default/main.bnt` | `.` / 標準 | `["check", "--report=json", "--max-call-stack=512MiB", "main.bnt"]` | 受理、Unit、純粋。maxCallStack は 512MiB、536870912 bytes、commandLine。残りは wasmMemory 64MiB = 67108864 bytes、wasmFuel 10000000000、wasmTransfer 256MiB = 268435456 bytes、すべて default。 |
| 1GiB | `main.bnt` ← `cli-inputs/O153/default/main.bnt` | `.` / 標準 | `["check", "--report=json", "--max-call-stack=1GiB", "main.bnt"]` | 受理、Unit、純粋。maxCallStack は 1GiB、1073741824 bytes、commandLine。残りは wasmMemory 64MiB = 67108864 bytes、wasmFuel 10000000000、wasmTransfer 256MiB = 268435456 bytes、すべて default。 |
| 1048576KiB | `main.bnt` ← `cli-inputs/O153/default/main.bnt` | `.` / 標準 | `["check", "--report=json", "--max-call-stack=1048576KiB", "main.bnt"]` | 受理、Unit、純粋。maxCallStack は 1048576KiB、1073741824 bytes、commandLine。残りは wasmMemory 64MiB = 67108864 bytes、wasmFuel 10000000000、wasmTransfer 256MiB = 268435456 bytes、すべて default。 |
| resolved-ok | `main.bnt` ← `cli-inputs/O153/default/main.bnt`<br>`package.bnt` ← `cli-inputs/O153/resolved-ok/package.bnt` | `.` / 標準 | `["check", "--report=json", "--max-call-stack=1048576KiB", "."]` | 受理。版 1、executed は false。limits は stack 1048576KiB = 1073741824 bytes・commandLine、memory "67108864" = 67108864 bytes・entryPackage、fuel 10000000・entryPackage、transfer 2MiB = 2097152 bytes・entryPackage。 |
| resolved-check-error | `main.bnt` ← `cli-inputs/O153/resolved-check-error/main.bnt`<br>`package.bnt` ← `cli-inputs/O153/resolved-ok/package.bnt` | `.` / 標準 | `["check", "--report=json", "--max-call-stack=1048576KiB", "."]` | 拒否。E0475 が 2 件。二つの `return s` で、主位置は `main.bnt` の `s`（[239,240) と [477,478)）。 版 1、executed は false。limits は stack 1048576KiB = 1073741824 bytes・commandLine、memory "67108864" = 67108864 bytes・entryPackage、fuel 10000000・entryPackage、transfer 2MiB = 2097152 bytes・entryPackage。 |
| missing-entry | — | `.` / 標準 | `["check", "--report=json", "missing.bnt"]` | 拒否 E0101、limits と proofSteps は null。型と効果は対象外（入口を読めない）。 |
| run-cli-limits | `main.bnt` ← `cli-inputs/O153/default/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "--max-call-stack=2MiB", "--wasm-memory=4MiB", "--wasm-fuel=7", "--wasm-transfer=3MiB", "main.bnt"]` | 終了 0、stdout 空、実行前の stderr 一行。limits は stack 2MiB、memory 4MiB、fuel 7、transfer 3MiB、すべて commandLine。Unit、純粋。 |
| inspect-test | `main.bnt` ← `cli-inputs/O153/inspect-test/main.bnt`<br>`package.bnt` ← `cli-inputs/O153/resolved-ok/package.bnt` | `.` / 標準 | `["test", "--check", "--report=json", "."]` | 受理。版 1。Target にだけ limits と proofSteps。上限は設定の各鍵から選ぶ。test verifies は Unit、純粋。 |

### O154

固定。根拠は [06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の `Options / Preflight report / Non-executing inspection report for main / Non-executing inspection report for tests`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Decision limits and steps accounting`、[units.md](units.md) の `V10.03 処理系の版・言語版・互換の登録`、[checked-lists-test.bnt](../r70/r70.24/sources/checked-lists-test.bnt)。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| check-default | `main.bnt` ← `cli-inputs/O154/check-default/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 終了 0、proofSteps.limit は 100000・default。 main は Unit、純粋。元の assert は通常 test の対照で実行する。 |
| check-100000 | `main.bnt` ← `cli-inputs/O154/check-default/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=100000", "main.bnt"]` | 終了 0、proofSteps.limit は 100000・commandLine。 main は Unit、純粋。元の assert は通常 test の対照で実行する。 |
| run-default | `main.bnt` ← `cli-inputs/O154/check-default/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、proofSteps.limit は 100000・default。 main は Unit、純粋。元の assert は通常 test の対照で実行する。 stdout 空、stderr は実行前報告一行。 |
| run-100000 | `main.bnt` ← `cli-inputs/O154/check-default/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "--proof-steps=100000", "main.bnt"]` | 終了 0、proofSteps.limit は 100000・commandLine。 main は Unit、純粋。元の assert は通常 test の対照で実行する。 stdout 空、stderr は実行前報告一行。 |
| test-default | `main.bnt` ← `cli-inputs/O154/test-default/main.bnt` | `.` / 標準 | `["test", "--check", "--report=json", "main.bnt"]` | 終了 0、proofSteps.limit は 100000・default。 test のみ Assert.Check。 |
| test-100000 | `main.bnt` ← `cli-inputs/O154/test-default/main.bnt` | `.` / 標準 | `["test", "--check", "--report=json", "--proof-steps=100000", "main.bnt"]` | 終了 0、proofSteps.limit は 100000・commandLine。 test のみ Assert.Check。 |

### O158

固定。根拠は [06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の `Options / Preflight report / Non-executing inspection report for main / Non-executing inspection report for tests`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Decision limits and steps accounting`、[limit_reports.rs](../../../../crates/benitoite/tests/cli_process/limit_reports.rs) の `unrelated_disequalities_fit_default_proof_steps / fixed_budgets_do_not_accept_when_evidence_is_missing`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| noise | `main.bnt` ← `cli-inputs/O158/noise/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。proved 1、0 < maxUsed <= 100000。main は Unit、純粋。 |
| scope-1 | `main.bnt` ← `cli-inputs/O158/scope-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=1", "main.bnt"]` | 拒否 E0519、`main.bnt` の `Scope.checkPathIn`（[34900,34917)）。data.scope.reason は budgetExceeded、known は all、budget は空でない。 CLI 指定 1 は固定予算を変えない。 |
| scope-400000 | `main.bnt` ← `cli-inputs/O158/scope-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=400000", "main.bnt"]` | 拒否 E0519、`main.bnt` の `Scope.checkPathIn`（[34900,34917)）。data.scope.reason は budgetExceeded、known は all、budget は空でない。 CLI 指定 400000 は固定予算を変えない。 |
| scope-literal-1 | `main.bnt` ← `cli-inputs/O158/scope-literal-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=1", "main.bnt"]` | 受理。 CLI 指定 1 は固定予算を変えない。 |
| scope-literal-400000 | `main.bnt` ← `cli-inputs/O158/scope-literal-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=400000", "main.bnt"]` | 受理。 CLI 指定 400000 は固定予算を変えない。 |
| constant-1 | `main.bnt` ← `cli-inputs/O158/constant-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=1", "main.bnt"]` | 拒否 E0435、`main.bnt` の `c17 + c17`（[633,642)）。 CLI 指定 1 は固定予算を変えない。 |
| constant-400000 | `main.bnt` ← `cli-inputs/O158/constant-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=400000", "main.bnt"]` | 拒否 E0435、`main.bnt` の `c17 + c17`（[633,642)）。 CLI 指定 400000 は固定予算を変えない。 |
| constant-fits-1 | `main.bnt` ← `cli-inputs/O158/constant-fits-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=1", "main.bnt"]` | 受理。 CLI 指定 1 は固定予算を変えない。 |
| constant-fits-400000 | `main.bnt` ← `cli-inputs/O158/constant-fits-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=400000", "main.bnt"]` | 受理。 CLI 指定 400000 は固定予算を変えない。 |
| coverage-1 | `main.bnt` ← `cli-inputs/O158/coverage-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=1", "main.bnt"]` | 拒否 E0609、`main.bnt` の `flags`（[2972,2977)）。 CLI 指定 1 は固定予算を変えない。 |
| coverage-400000 | `main.bnt` ← `cli-inputs/O158/coverage-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=400000", "main.bnt"]` | 拒否 E0609、`main.bnt` の `flags`（[2972,2977)）。 CLI 指定 400000 は固定予算を変えない。 |
| uncovered-1 | `main.bnt` ← `cli-inputs/O158/uncovered-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=1", "main.bnt"]` | 拒否 E0601、`main.bnt` の `flags`（[2972,2977)）。 CLI 指定 1 は固定予算を変えない。 |
| uncovered-400000 | `main.bnt` ← `cli-inputs/O158/uncovered-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=400000", "main.bnt"]` | 拒否 E0601、`main.bnt` の `flags`（[2972,2977)）。 CLI 指定 400000 は固定予算を変えない。 |
| nodes-1 | `main.bnt` ← `cli-inputs/O158/nodes-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=1", "main.bnt"]` | 拒否 E0208、`main.bnt` の `List[T13]`（[386,395)）。 CLI 指定 1 は固定予算を変えない。 |
| nodes-400000 | `main.bnt` ← `cli-inputs/O158/nodes-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=400000", "main.bnt"]` | 拒否 E0208、`main.bnt` の `List[T13]`（[386,395)）。 CLI 指定 400000 は固定予算を変えない。 |
| nodes-fit-1 | `main.bnt` ← `cli-inputs/O158/nodes-fit-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=1", "main.bnt"]` | 受理。 CLI 指定 1 は固定予算を変えない。 |
| nodes-fit-400000 | `main.bnt` ← `cli-inputs/O158/nodes-fit-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=400000", "main.bnt"]` | 受理。 CLI 指定 400000 は固定予算を変えない。 |
| depth-1 | `main.bnt` ← `cli-inputs/O158/depth-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=1", "main.bnt"]` | 拒否 E0208、`main.bnt` の内側の 499 重の List[A1]（[3046,6042)）。 CLI 指定 1 は固定予算を変えない。 |
| depth-400000 | `main.bnt` ← `cli-inputs/O158/depth-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=400000", "main.bnt"]` | 拒否 E0208、`main.bnt` の内側の 499 重の List[A1]（[3046,6042)）。 CLI 指定 400000 は固定予算を変えない。 |
| depth-fit-1 | `main.bnt` ← `cli-inputs/O158/depth-fit-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=1", "main.bnt"]` | 受理。 CLI 指定 1 は固定予算を変えない。 |
| depth-fit-400000 | `main.bnt` ← `cli-inputs/O158/depth-fit-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=400000", "main.bnt"]` | 受理。 CLI 指定 400000 は固定予算を変えない。 |
| interval-1-1 | `main.bnt` ← `cli-inputs/O158/interval-1-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=1", "main.bnt"]` | 受理。intervalAnalysis.bodyBudgetExceeded は 0。 |
| interval-run-1-1 | `main.bnt` ← `cli-inputs/O158/interval-1-1/main.bnt` | `.` / 標準 | `["run", "--diagnostics=json", "--proof-steps=1", "main.bnt"]` | 終了 1、stdout 空、R0101、`main.bnt` の `10 div p0`（[63,72)）。 |
| interval-1-400000 | `main.bnt` ← `cli-inputs/O158/interval-1-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=400000", "main.bnt"]` | 受理。intervalAnalysis.bodyBudgetExceeded は 0。 |
| interval-run-1-400000 | `main.bnt` ← `cli-inputs/O158/interval-1-1/main.bnt` | `.` / 標準 | `["run", "--diagnostics=json", "--proof-steps=400000", "main.bnt"]` | 終了 1、stdout 空、R0101、`main.bnt` の `10 div p0`（[63,72)）。 |
| interval-200-1 | `main.bnt` ← `cli-inputs/O158/interval-200-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=1", "main.bnt"]` | 受理。intervalAnalysis.bodyBudgetExceeded は 1。coverage は some。 |
| interval-run-200-1 | `main.bnt` ← `cli-inputs/O158/interval-200-1/main.bnt` | `.` / 標準 | `["run", "--diagnostics=json", "--proof-steps=1", "main.bnt"]` | 終了 1、stdout 空、R0101、`main.bnt` の `10 div p0`（[4737,4746)）。 |
| interval-200-400000 | `main.bnt` ← `cli-inputs/O158/interval-200-1/main.bnt` | `.` / 標準 | `["check", "--report=json", "--proof-steps=400000", "main.bnt"]` | 受理。intervalAnalysis.bodyBudgetExceeded は 1。coverage は some。 |
| interval-run-200-400000 | `main.bnt` ← `cli-inputs/O158/interval-200-1/main.bnt` | `.` / 標準 | `["run", "--diagnostics=json", "--proof-steps=400000", "main.bnt"]` | 終了 1、stdout 空、R0101、`main.bnt` の `10 div p0`（[4737,4746)）。 |

### O161

固定。根拠は [06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の `Options / Preflight report / Non-executing inspection report for main / Non-executing inspection report for tests`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Decision limits and steps accounting`、[refinement-e0481-coefficient-representation.bnt](../../../../crates/benitoite/testdata/types/refinement-e0481-coefficient-representation.bnt)、[refinement-e0481-coefficient-representation.exit](../../../../crates/benitoite/testdata/types/refinement-e0481-coefficient-representation.exit)、[refinement-e0481-coefficient-representation.diag.json](../../../../crates/benitoite/testdata/types/refinement-e0481-coefficient-representation.diag.json)、[refinement-e0475-steps-exhausted.bnt](../../../../crates/benitoite/testdata/types/refinement-e0475-steps-exhausted.bnt)、[refinement-e0475-steps-exhausted.exit](../../../../crates/benitoite/testdata/types/refinement-e0475-steps-exhausted.exit)、[refinement-e0475-steps-exhausted.diag.json](../../../../crates/benitoite/testdata/types/refinement-e0475-steps-exhausted.diag.json)。

集計・欄の有無・試行の結果は [limit_reports.rs](../../../../crates/benitoite/tests/cli_process/limit_reports.rs#L634-L685) の `proof_steps_report_function_limits_and_leaf_outcomes` に従う。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| refinement-e0481-coefficient-representation | `refinement-e0481-coefficient-representation.bnt` ← `crates/benitoite/testdata/types/refinement-e0481-coefficient-representation.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-e0481-coefficient-representation.bnt"]` | 終了 2。共通の検査報告。`E0481`（error、refinement-e0481-coefficient-representation.bnt [373,374)） `E0481`（error、refinement-e0481-coefficient-representation.bnt [555,556)）。診断本文と補助位置はゴールデンを参照する。 `proofSteps.conditions.representation` は 2、`stepsExceeded` は 0。 `proofSteps.work.conditionDetails` は欄自体がない。 承認済み再固定（2026-12-02）：診断二件の notes[1] の使用数は 6203（旧 6202）。ほかの全構造は維持し、[事前固定した診断全文](v10.08/cli-repin/tools/repin/diagnostic-expectations.json)で比較する。 |
| refinement-e0481-coefficient-representation-details | `main.bnt` ← `cli-inputs/O161/refinement-e0481-coefficient-representation-details/main.bnt` | `.` / BENITOITE_DEV_PROOF_ATTEMPTS=1 | `["check", "--report=json", "main.bnt"]` | 終了 2。共通の検査報告。`E0481`（error、main.bnt [373,374)） `E0481`（error、main.bnt [555,556)）。診断本文と補助位置はゴールデンを参照し、入力ファイル名は main.bnt に読み替える。 `proofSteps.conditions.representation` は 2、`stepsExceeded` は 0。 `proofSteps.work.conditionDetails` には `symbol` が `limited` と `inherited` の行があり、それぞれの `attempts` に `outcome: "representation"` が少なくとも一つある。 承認済み再固定（2026-12-02）：通常行と同じ二件の notes[1] を 6203（旧 6202）へ限定して再固定する。診断の file 欄は main.bnt へ配置した名前だけを読み替え、[事前固定した診断全文](v10.08/cli-repin/tools/repin/diagnostic-expectations.json)の順序・重複・全欄を比較する。 |
| refinement-e0475-steps-exhausted | `refinement-e0475-steps-exhausted.bnt` ← `crates/benitoite/testdata/types/refinement-e0475-steps-exhausted.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-e0475-steps-exhausted.bnt"]` | 終了 2。共通の検査報告。`E0475`（error、refinement-e0475-steps-exhausted.bnt [454,455)） `E0475`（error、refinement-e0475-steps-exhausted.bnt [692,693)）。診断本文と補助位置はゴールデンを参照する。 `proofSteps.conditions.stepsExceeded` は 2、`representation` は 0。 `proofSteps.work.conditionDetails` は欄自体がない。 |
| refinement-e0475-steps-exhausted-details | `main.bnt` ← `cli-inputs/O161/refinement-e0475-steps-exhausted-details/main.bnt` | `.` / BENITOITE_DEV_PROOF_ATTEMPTS=1 | `["check", "--report=json", "main.bnt"]` | 終了 2。共通の検査報告。`E0475`（error、main.bnt [454,455)） `E0475`（error、main.bnt [692,693)）。診断本文と補助位置はゴールデンを参照し、入力ファイル名は main.bnt に読み替える。 `proofSteps.conditions.stepsExceeded` は 2、`representation` は 0。 `proofSteps.work.conditionDetails` には `symbol` が `limited` と `inherited` の行があり、それぞれの `attempts` に `outcome: "stepsExceeded"` が少なくとも一つある。 |

## 入口と外部境界

### O082

固定。根拠は [cli_process.rs](../../../../crates/benitoite/tests/cli_process.rs) の `implicit_run_and_shebang_remain_single_file`、[06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の 「Specifying directories (first release)」「Execution omitting `run` and shebang (first release)」「Preflight report」。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| project-from-work | `package.bnt` ← `cli-inputs/O082/project-from-work/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O082/project-from-work/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O082/project-from-work/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O082/project-from-work/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O082/project-from-work/scripts/main.bnt` | `work` / 標準 | `["run", "--preflight=json", "../scripts"]` | 終了 0、stdout `work\n`。stderr は実行前報告一行、root は &lt;root&gt;/scripts・projectRoot、cwd は &lt;root&gt;/work・workingDirectory、requested は ../scripts。 main は Unit、expanded は Console.Write と File.Read。 |
| project-from-entry | `package.bnt` ← `cli-inputs/O082/project-from-work/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O082/project-from-work/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O082/project-from-work/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O082/project-from-work/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O082/project-from-work/scripts/main.bnt` | `scripts` / 標準 | `["run", "--preflight=json", "."]` | 終了 0、stdout `entry\n`。stderr は実行前報告一行、root と cwd の値は &lt;root&gt;/scripts、出どころは projectRoot と workingDirectory。 main は Unit、expanded は Console.Write と File.Read。 |
| O110/same | — | — | — | [O110](#o110) の `same`。実行を重ねない。 |
| O110/other | — | — | — | [O110](#o110) の `other`。実行を重ねない。 |
| O110/explicit-cwd | — | — | — | [O110](#o110) の `explicit-cwd`。実行を重ねない。 |

### O083

固定。根拠は [cli_process.rs](../../../../crates/benitoite/tests/cli_process.rs) の `implicit_run_and_shebang_remain_single_file`、[06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の 「Specifying directories (first release)」「Execution omitting `run` and shebang (first release)」「Preflight report」、[06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の `Non-executing inspection report for main`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O082/project-from-work | — | — | — | [O082](#o082) の `project-from-work`。実行を重ねない。 |
| O082/project-from-entry | — | — | — | [O082](#o082) の `project-from-entry`。実行を重ねない。 |
| work-run | `package.bnt` ← `cli-inputs/O083/work-run/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O083/work-run/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O083/work-run/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O083/work-run/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O083/work-run/scripts/main.bnt` | `work` / 標準 | `["run", "--preflight=json", "../scripts"]` | 終了 0、実行前報告。File.Read の basedPathExact は固定値 &lt;root&gt;/work/input.txt。stdout は `work\n`。 |
| work | `package.bnt` ← `cli-inputs/O083/work-run/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O083/work-run/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O083/work-run/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O083/work-run/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O083/work-run/scripts/main.bnt` | `work` / 標準 | `["check", "--report=json", "../scripts"]` | 受理、実行なし。root は &lt;root&gt;/scripts・projectRoot、File.Read の basedPathExact の observed は当該 cwd の input.txt。 main は Unit、expanded は Console.Write と File.Read。 |
| entry-run | `package.bnt` ← `cli-inputs/O083/work-run/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O083/work-run/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O083/work-run/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O083/work-run/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O083/work-run/scripts/main.bnt` | `scripts` / 標準 | `["run", "--preflight=json", "."]` | 終了 0、実行前報告。File.Read の basedPathExact は固定値 &lt;root&gt;/scripts/input.txt。stdout は `entry\n`。 |
| entry | `package.bnt` ← `cli-inputs/O083/work-run/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O083/work-run/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O083/work-run/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O083/work-run/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O083/work-run/scripts/main.bnt` | `scripts` / 標準 | `["check", "--report=json", "."]` | 受理、実行なし。root は &lt;root&gt;/scripts・projectRoot、File.Read の basedPathExact の observed は当該 cwd の input.txt。 main は Unit、expanded は Console.Write と File.Read。 |

### O084

固定。根拠は [detail.md](detail.md) の `義務の対応`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 根拠の区分 | — | — | — | docs/todo の TODO-250 の今回の例外と主定理・交換は .09。差の原因は入力ごとに区別する。 |
| O167/01 | — | — | — | [O167](#o167) の `01`。実行を重ねない。 |
| O167/02 | — | — | — | [O167](#o167) の `02`。実行を重ねない。 |
| O165/same | — | — | — | [O165](#o165) の `same`。実行を重ねない。 |
| O165/different | — | — | — | [O165](#o165) の `different`。実行を重ねない。 |
| O088/resource | — | — | — | [O088](#o088) の `resource`。実行を重ねない。 |
| O088/resource-check | — | — | — | [O088](#o088) の `resource-check`。実行を重ねない。 |

### O085

固定。根拠は [cli_process.rs](../../../../crates/benitoite/tests/cli_process.rs) の `implicit_run_and_shebang_remain_single_file`、[06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の 「Specifying directories (first release)」「Execution omitting `run` and shebang (first release)」「Preflight report」、[02-09-runtime.md](../../../design/02-impl/02-09-runtime.md) の `Fixing path bases and preparing execution`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O104/implicit | — | — | — | [O104](#o104) の `implicit`。実行を重ねない。 |
| O104/explicit | — | — | — | [O104](#o104) の `explicit`。実行を重ねない。 |
| O104/shebang | — | — | — | [O104](#o104) の `shebang`。実行を重ねない。 |
| O103/execute | — | — | — | [O103](#o103) の `execute`。実行を重ねない。 |
| O103/inspect | — | — | — | [O103](#o103) の `inspect`。実行を重ねない。 |

### O086

固定。根拠は [detail.md](detail.md) の `義務の対応`、[03-10-external-functions.md](../../../design/03-interop/03-10-external-functions.md) の `Matching / Type correspondence`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 根拠の区分 | — | — | — | 外部除外の件数、通常・名前付き・独立交換は .09。CLI の成功を除外 0 の証拠にしない。 |
| O088 | — | — | — | [O088](#o088) の記録を参照する。 |

### O087

固定。根拠は [desugar_export.rs](../../../../crates/benitoite/tests/desugar_export.rs) の `exports_deep_external_paths`、[03-10-external-functions.md](../../../design/03-interop/03-10-external-functions.md) の `Component paths / Matching / Type correspondence`。

取りまとめの記録によれば、mpgz690edgew で、固定した `cli-inputs/O087/external-deep/external-deep.wat` を、原本のテストと同じ `wat::parse_str` で変換した。ワークスペース外の一時クレートから、[Cargo.lock](../../../../Cargo.lock) と同じ `wat` 1.261.0・`wast` 261.0.0 をオフラインで使った。rustc は 1.98.1 である。固定した WAT は [テストの原本](../../../../crates/benitoite/tests/desugar_export/external-deep.wat) とバイト単位で一致した。変換後の `x.wasm` と `y.wasm` も同一のバイト列で、それぞれ 554 バイト、SHA-256 は `6e9352d7b3762e1fc9b0cc1297d0d4a52165eab23a3fddbf47382395e5772cd2` である。

[external-deep.bnt](../../../../crates/benitoite/tests/desugar_export/external-deep.bnt) に純粋な Unit の `main` だけを足した。外部宣言とその利用箇所は原本のままであり、受理とエラー 0 件は `exports_deep_external_paths` の `checked.error_count()` の比較に従う。03-10「Component paths」「Matching」「Type correspondence」に従い、二部品はバイト列が同じでも別のパスに通常ファイルとして置く。外部型は指定した部品のリソースと照合し、入れ子の型に含まれる外部型も引数では borrow、結果では own として照合する。外部型を扱う `transfer` の宣言は `uses State` を保つ。WAT は変換の根拠であり、実行時には置かない。独立交換の負例は .09 で照合する。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O088/resource-check | — | — | — | [O088](#o088) の `resource-check`。実行を重ねない。 |
| external-deep | `main.bnt` ← `cli-inputs/O087/external-deep/main.bnt`<br>`x.wasm` ← `cli-inputs/O087/external-deep/x.wasm`<br>`y.wasm` ← `cli-inputs/O087/external-deep/y.wasm` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。終了 0、`status:ok`、`complete:true`、`executed:false`。エラー 0 件。外部型を含む入れ子の契約を通し、`main` は Unit、純粋。外部呼び出しの実行結果と形式比較の除外件数は、この行の比較対象ではない。 |

### O088

固定。根拠は [main.bnt](../../../../crates/benitoite/testdata/external/resource/main.bnt)、[resource.exit](../../../../crates/benitoite/testdata/external/resource.exit)、[resource.stdout](../../../../crates/benitoite/testdata/external/resource.stdout)、[main.bnt](../../../../crates/benitoite/testdata/external/resource-effect/main.bnt)、[resource-effect.exit](../../../../crates/benitoite/testdata/external/resource-effect.exit)、[resource-effect.diag.json](../../../../crates/benitoite/testdata/external/resource-effect.diag.json)、[03-10-external-functions.md](../../../design/03-interop/03-10-external-functions.md) の `Matching / Type correspondence`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| resource | `Lib/Cell.bnt` ← `crates/benitoite/testdata/external/resource/Lib/Cell.bnt`<br>`main.bnt` ← `crates/benitoite/testdata/external/resource/main.bnt`<br>`src/core.wasm` ← `crates/benitoite/testdata/external/resource/src/core.wasm`<br>`x.wasm` ← `crates/benitoite/testdata/external/resource/x.wasm` | `.` / 標準 | `["run", "--diagnostics=json", "."]` | 終了 0。 stdout は `crates/benitoite/testdata/external/resource.stdout` の全バイト。 main の宣言は State と Console.Write（State を IO に置き換えない）。 |
| resource-effect | `main.bnt` ← `crates/benitoite/testdata/external/resource-effect/main.bnt`<br>`x.wasm` ← `crates/benitoite/testdata/external/resource-effect/x.wasm` | `.` / 標準 | `["check", "--report=json", "."]` | 終了 2。共通の検査報告。`E0816`（error、main.bnt [222,226)）。診断本文と補助位置はゴールデンを参照する。 State を覆わない効果の拒否。 |
| resource-check | `main.bnt` ← `crates/benitoite/testdata/external/resource/main.bnt`<br>`x.wasm` ← `crates/benitoite/testdata/external/resource/x.wasm`<br>`Lib/Cell.bnt` ← `crates/benitoite/testdata/external/resource/Lib/Cell.bnt`<br>`src/core.wasm` ← `crates/benitoite/testdata/external/resource/src/core.wasm` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。main は Unit、expanded は Console.Write と State。borrow/own の型位置は 01-12 と .09 で確認。 |

### O089

CLI 対象外。根拠は [detail.md](detail.md) の `義務の対応`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 根拠の区分 | — | — | — | CLI 対象外。能動時間と待ちの実績台帳を用いる。 |

### O090

CLI 対象外。根拠は [detail.md](detail.md) の `義務の対応`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 根拠の区分 | — | — | — | CLI 対象外。return と共有範囲の見込みを所要表で確認する。実観測は O091。 |

### O091

固定。根拠は [main.bnt](../../../../crates/benitoite/testdata/external/refinement-ok/main.bnt)、[refinement-ok.exit](../../../../crates/benitoite/testdata/external/refinement-ok.exit)、[refinement-ok.stdout](../../../../crates/benitoite/testdata/external/refinement-ok.stdout)、[main.bnt](../../../../crates/benitoite/testdata/external/refinement-outer-failure/main.bnt)、[refinement-outer-failure.exit](../../../../crates/benitoite/testdata/external/refinement-outer-failure.exit)、[refinement-outer-failure.diag.json](../../../../crates/benitoite/testdata/external/refinement-outer-failure.diag.json)、[refinement-outer-failure.text.stderr](../../../../crates/benitoite/testdata/external/refinement-outer-failure.text.stderr)、[main.bnt](../../../../crates/benitoite/testdata/external/refinement-field-failure/main.bnt)、[refinement-field-failure.exit](../../../../crates/benitoite/testdata/external/refinement-field-failure.exit)、[refinement-field-failure.diag.json](../../../../crates/benitoite/testdata/external/refinement-field-failure.diag.json)、[refinement-field-failure.text.stderr](../../../../crates/benitoite/testdata/external/refinement-field-failure.text.stderr)、[03-10-external-functions.md](../../../design/03-interop/03-10-external-functions.md) の `Matching / Type correspondence`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| refinement-ok | `main.bnt` ← `crates/benitoite/testdata/external/refinement-ok/main.bnt`<br>`x.wasm` ← `crates/benitoite/testdata/external/refinement-ok/x.wasm` | `.` / 標準 | `["run", "--diagnostics=json", "."]` | 終了 0。 stdout は `crates/benitoite/testdata/external/refinement-ok.stdout` の全バイト。 外部応答を含む篩の対照。交換と returned 所属は .09。 |
| refinement-outer-failure | `main.bnt` ← `crates/benitoite/testdata/external/refinement-outer-failure/main.bnt`<br>`x.wasm` ← `crates/benitoite/testdata/external/refinement-outer-failure/x.wasm` | `.` / 標準 | `["run", "--diagnostics=json", "."]` | 終了 1。`R0602`（error、main.bnt [81,140)）。診断本文と補助位置はゴールデンを参照する。 stdout は空。 外部応答を含む篩の対照。交換と returned 所属は .09。 |
| refinement-field-failure | `main.bnt` ← `crates/benitoite/testdata/external/refinement-field-failure/main.bnt`<br>`x.wasm` ← `crates/benitoite/testdata/external/refinement-field-failure/x.wasm` | `.` / 標準 | `["run", "--diagnostics=json", "."]` | 終了 1。`R0602`（error、main.bnt [292,327)）。診断本文と補助位置はゴールデンを参照する。 stdout は空。 外部応答を含む篩の対照。交換と returned 所属は .09。 |
| O136/01 | — | — | — | [O136](#o136) の `01`。実行を重ねない。 |
| O136/02 | — | — | — | [O136](#o136) の `02`。実行を重ねない。 |
| O136/03 | — | — | — | [O136](#o136) の `03`。実行を重ねない。 |
| O137/width-signed-s8-add-overflow | — | — | — | [O137](#o137) の `width-signed-s8-add-overflow`。実行を重ねない。 |

### O092

固定。根拠は [03-06-stdlib.md](../../../design/03-interop/03-06-stdlib.md) の `Scope`、[02-09-runtime.md](../../../design/02-impl/02-09-runtime.md) の `Fixing path bases and preparing execution`、[at.rs](../../../../crates/benitoite/tests/scoped_calls/at.rs) の `at_support::compiled / at_support::checked`、[at.rs](../../../../crates/benitoite/tests/scoped_calls/at.rs) の `at_secrets_unbound_and_bound`、[mod.rs](../../../../crates/benitoite/src/cli/mod.rs) の `run_preflight_matches_checked_limits_and_fixed_bases / registrations_distinguish_unset_empty_and_patterns`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| unregistered | `main.bnt` ← `cli-inputs/O092/unregistered/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 1、R0302（起点 {secrets}）、stdout 空、実行前報告なし。実行時診断のソース位置はない（実行用起点の準備）。 |
| dynamic-unregistered | `main.bnt` ← `cli-inputs/O092/dynamic-unregistered/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `secrets-unbound\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| empty | `main.bnt` ← `cli-inputs/O092/unregistered/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "--secrets=", "main.bnt"]` | 終了 0、stdout `dynamic-condition\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| second-atom | `main.bnt` ← `cli-inputs/O092/unregistered/main.bnt`<br>`data/a` ← `cli-inputs/O092/second-atom/data/a`<br>`home/x` ← `cli-inputs/O092/second-atom/home/x`<br>`other/a` ← `cli-inputs/O092/second-atom/other/a` | `.` / 標準 | `["run", "--preflight=json", "--secrets=<root>/other/**", "--secrets=<root>/data/**", "main.bnt"]` | 終了 0、stdout `<root>/data/a\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| outside | `main.bnt` ← `cli-inputs/O092/unregistered/main.bnt`<br>`data/a` ← `cli-inputs/O092/second-atom/data/a`<br>`home/x` ← `cli-inputs/O092/second-atom/home/x`<br>`other/a` ← `cli-inputs/O092/second-atom/other/a` | `.` / 標準 | `["run", "--preflight=json", "--secrets=<root>/other/**", "main.bnt"]` | 終了 0、stdout `dynamic-condition\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| mixed | `main.bnt` ← `cli-inputs/O092/unregistered/main.bnt`<br>`data/a` ← `cli-inputs/O092/second-atom/data/a` | `.` / 標準 | `["run", "--preflight=json", "--secrets=", "--secrets=<root>/data/**", "main.bnt"]` | 終了 2、stdout 空。使用法エラー an empty `--secrets=` cannot be combined with secret paths。型・効果・上限・ソース位置は対象外（引数の拒否）。 |
| suffix | `main.bnt` ← `cli-inputs/O092/suffix/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `invalid-pattern\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| 報告の追加照合 | — | — | — | empty は count 0、second-atom は count 2、outside は count 1。いずれも pathBases.secrets の name は secrets、source は commandLine。dynamic-unregistered は notRegistered・count null。登録の値は実行前報告にない（スクリプトが stdout に値を表示することとは別）。 |

### O093

固定。根拠は [03-06-stdlib.md](../../../design/03-interop/03-06-stdlib.md) の `Scope`、[02-09-runtime.md](../../../design/02-impl/02-09-runtime.md) の `Fixing path bases and preparing execution`、[at.rs](../../../../crates/benitoite/tests/scoped_calls/at.rs) の `at_support::compiled / at_support::checked`、[units.md](../r30/units.md)。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| dot-stem | `main.bnt` ← `cli-inputs/O093/dot-stem/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `<root>\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| dot-prefix | `main.bnt` ← `cli-inputs/O093/dot-prefix/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `<root>/a\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| parent-pattern | `main.bnt` ← `cli-inputs/O093/parent-pattern/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `invalid-pattern\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| dot-pattern | `main.bnt` ← `cli-inputs/O093/dot-pattern/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `invalid-pattern\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| empty-pattern-component | `main.bnt` ← `cli-inputs/O093/empty-pattern-component/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `invalid-pattern\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| trailing-slash-pattern | `main.bnt` ← `cli-inputs/O093/trailing-slash-pattern/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `invalid-pattern\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| nonterminal-tree | `main.bnt` ← `cli-inputs/O093/nonterminal-tree/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `invalid-pattern\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| one-glob | `main.bnt` ← `cli-inputs/O093/one-glob/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `invalid-pattern\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| terminal-tree | `main.bnt` ← `cli-inputs/O093/terminal-tree/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `<root>/a/b\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| home-user | `main.bnt` ← `cli-inputs/O093/home-user/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `invalid-pattern\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| unknown-base | `main.bnt` ← `cli-inputs/O093/unknown-base/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `invalid-pattern\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| parent-target | `main.bnt` ← `cli-inputs/O093/parent-target/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `invalid-target\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| dot-target | `main.bnt` ← `cli-inputs/O093/dot-target/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `invalid-target\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| empty-target-component | `main.bnt` ← `cli-inputs/O093/empty-target-component/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `invalid-target\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| trailing-slash-target | `main.bnt` ← `cli-inputs/O093/trailing-slash-target/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `invalid-target\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |

### O094

固定。根拠は [03-06-stdlib.md](../../../design/03-interop/03-06-stdlib.md) の `Scope`、[02-09-runtime.md](../../../design/02-impl/02-09-runtime.md) の `Fixing path bases and preparing execution`、[at.rs](../../../../crates/benitoite/tests/scoped_calls/at.rs) の `at_support::compiled / at_support::checked`、[at.rs](../../../../crates/benitoite/tests/scoped_calls/at.rs) の `at_home_target_uses_fixed_home`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| fixed-home | `main.bnt` ← `cli-inputs/O094/fixed-home/main.bnt`<br>`data/a` ← `cli-inputs/O094/fixed-home/data/a`<br>`home/x` ← `cli-inputs/O094/fixed-home/home/x`<br>`other/a` ← `cli-inputs/O094/fixed-home/other/a` | `.` / HOME=&lt;root&gt;/home | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `<root>/home/x\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |

### O095

固定。根拠は [06-09-packages.md](../../../design/06-tooling/06-09-packages.md) の `Settings file checking / Content hash` と「`benitoite package`」、[package_command.rs](../../../../crates/benitoite/tests/package_command.rs) の `add_and_update_record_hashes_effect_deltas_and_unchanged_state`、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

V10.03 で更新。配置する `deps/words/` の二ファイルから 06-09「Content hash」の手順で再計算し、表のハッシュと一致した。Rust 原本とは `Value.bnt` の中身が異なる。配置する設定と Rust 原本はいずれも `language "0.0.14"` を使う。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| entry | `deps/words/Value.bnt` ← `cli-inputs/O095/entry/deps/words/Value.bnt`<br>`deps/words/package.bnt` ← `cli-inputs/O095/entry/deps/words/package.bnt`<br>`main.bnt` ← `cli-inputs/O095/entry/main.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 受理、main は Unit、root は &lt;root&gt;。範囲は {root}/data/**、依存の親を起点にしない。 |
| add | `deps/words/Value.bnt` ← `cli-inputs/O095/entry/deps/words/Value.bnt`<br>`deps/words/package.bnt` ← `cli-inputs/O095/entry/deps/words/package.bnt`<br>`main.bnt` ← `cli-inputs/O095/add/main.bnt` | `.` / 標準 | `["package", "add", "Text", "--path", "deps/words"]` | 終了 0、stderr 空。stdout に hash sha256:0c3afd2bee89274d39264f6b8b953a29a58eee5e928dbf550c9ce51382b9b3cf、effects: File.Read と components: (none)。main.bnt の先頭に固定した hash と effects "File.Read" の宣言を追加。 |
| unchanged | — | `.` / 標準 | `["package", "update"]` | 終了 0、stderr 空、stdout は unchanged dependency Text から始まる。main.bnt を再書込みしない（mtime も不変）。 O095/add の成功後と同じ領域。。 |
| update | `deps/words/Value.bnt` ← `cli-inputs/O095/update/deps/words/Value.bnt` | `.` / 標準 | `["package", "update", "Text"]` | 終了 0、stderr 空。effects の差は + File.Write と - File.Read。main.bnt の hash は sha256:d417161ea70955ddc8a6ad14bafe244115987ff258d11588203ca3210eb8e45c、effects は File.Write。 O095/unchanged と同じ領域で列のファイルだけを上書き。。 |

### O096

固定。根拠は [file_io.rs](../../../../crates/benitoite/tests/scoped_calls/file_io.rs) の `at_value_reads_and_writes_same_target`、[http_io.rs](../../../../crates/benitoite/tests/scoped_calls/http_io.rs)、[l32_http_client.rs](../../../../crates/benitoite/tests/l32_http_client.rs) の `send_in_uses_retained_endpoint`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| readTextIn-check | `main.bnt` ← `cli-inputs/O096/readTextIn-check/main.bnt`<br>`data/a` ← `cli-inputs/O096/readTextIn-check/data/a`<br>`a` ← `cli-inputs/O096/readTextIn-check/a`<br>`decoy/a` ← `cli-inputs/O096/readTextIn-check/decoy/a` | `data` / 標準 | `["check", "--report=json", ".."]` | 受理、main は Result[Unit, String]、File.Read の添字は root の data/**、Process.Environment。W0406 の主位置 `main.bnt` の `"a"`（[308,311)）。 |
| readTextIn-run | `main.bnt` ← `cli-inputs/O096/readTextIn-check/main.bnt`<br>`data/a` ← `cli-inputs/O096/readTextIn-check/data/a`<br>`a` ← `cli-inputs/O096/readTextIn-check/a`<br>`decoy/a` ← `cli-inputs/O096/readTextIn-check/decoy/a` | `data` / 標準 | `["run", "--preflight=json", "--diagnostics=json", ".."]` | 終了 1（main の明示 Result.Error `cwd target`。Stop ではない）、stdout 空。W0406 の主位置 `main.bnt` の `"a"`（[308,311)）、実行前報告で root=&lt;root&gt;、cwd=&lt;root&gt;/data。実行後 data/a は `cwd target`、a と decoy/a は変更なし。 |
| readBytesIn-check | `main.bnt` ← `cli-inputs/O096/readBytesIn-check/main.bnt`<br>`data/a` ← `cli-inputs/O096/readTextIn-check/data/a`<br>`a` ← `cli-inputs/O096/readTextIn-check/a`<br>`decoy/a` ← `cli-inputs/O096/readTextIn-check/decoy/a` | `data` / 標準 | `["check", "--report=json", ".."]` | 受理、main は Result[Unit, String]、File.Read の添字は root の data/**、Process.Environment。W0406 の主位置 `main.bnt` の `"a"`（[308,311)）。 |
| readBytesIn-run | `main.bnt` ← `cli-inputs/O096/readBytesIn-check/main.bnt`<br>`data/a` ← `cli-inputs/O096/readTextIn-check/data/a`<br>`a` ← `cli-inputs/O096/readTextIn-check/a`<br>`decoy/a` ← `cli-inputs/O096/readTextIn-check/decoy/a` | `data` / 標準 | `["run", "--preflight=json", "--diagnostics=json", ".."]` | 終了 1（main の明示 Result.Error `63776420746172676574`。Stop ではない）、stdout 空。W0406 の主位置 `main.bnt` の `"a"`（[308,311)）、実行前報告で root=&lt;root&gt;、cwd=&lt;root&gt;/data。実行後 data/a は `cwd target`、a と decoy/a は変更なし。 |
| writeTextIn-check | `main.bnt` ← `cli-inputs/O096/writeTextIn-check/main.bnt`<br>`data/a` ← `cli-inputs/O096/readTextIn-check/data/a`<br>`a` ← `cli-inputs/O096/readTextIn-check/a`<br>`decoy/a` ← `cli-inputs/O096/readTextIn-check/decoy/a` | `data` / 標準 | `["check", "--report=json", ".."]` | 受理、main は Result[Unit, String]、File.Write の添字は root の data/**、Process.Environment。W0406 の主位置 `main.bnt` の `"a"`（[309,312)）。 |
| writeTextIn-run | `main.bnt` ← `cli-inputs/O096/writeTextIn-check/main.bnt`<br>`data/a` ← `cli-inputs/O096/readTextIn-check/data/a`<br>`a` ← `cli-inputs/O096/readTextIn-check/a`<br>`decoy/a` ← `cli-inputs/O096/readTextIn-check/decoy/a` | `data` / 標準 | `["run", "--preflight=json", "--diagnostics=json", ".."]` | 終了 1（main の明示 Result.Error `done`。Stop ではない）、stdout 空。W0406 の主位置 `main.bnt` の `"a"`（[309,312)）、実行前報告で root=&lt;root&gt;、cwd=&lt;root&gt;/data。実行後 data/a は `new`、a と decoy/a は変更なし。 |
| appendTextIn-check | `main.bnt` ← `cli-inputs/O096/appendTextIn-check/main.bnt`<br>`data/a` ← `cli-inputs/O096/readTextIn-check/data/a`<br>`a` ← `cli-inputs/O096/readTextIn-check/a`<br>`decoy/a` ← `cli-inputs/O096/readTextIn-check/decoy/a` | `data` / 標準 | `["check", "--report=json", ".."]` | 受理、main は Result[Unit, String]、File.Write の添字は root の data/**、Process.Environment。W0406 の主位置 `main.bnt` の `"a"`（[309,312)）。 |
| appendTextIn-run | `main.bnt` ← `cli-inputs/O096/appendTextIn-check/main.bnt`<br>`data/a` ← `cli-inputs/O096/readTextIn-check/data/a`<br>`a` ← `cli-inputs/O096/readTextIn-check/a`<br>`decoy/a` ← `cli-inputs/O096/readTextIn-check/decoy/a` | `data` / 標準 | `["run", "--preflight=json", "--diagnostics=json", ".."]` | 終了 1（main の明示 Result.Error `done`。Stop ではない）、stdout 空。W0406 の主位置 `main.bnt` の `"a"`（[309,312)）、実行前報告で root=&lt;root&gt;、cwd=&lt;root&gt;/data。実行後 data/a は `cwd target+`、a と decoy/a は変更なし。 |
| writeBytesIn-check | `main.bnt` ← `cli-inputs/O096/writeBytesIn-check/main.bnt`<br>`data/a` ← `cli-inputs/O096/readTextIn-check/data/a`<br>`a` ← `cli-inputs/O096/readTextIn-check/a`<br>`decoy/a` ← `cli-inputs/O096/readTextIn-check/decoy/a` | `data` / 標準 | `["check", "--report=json", ".."]` | 受理、main は Result[Unit, String]、File.Write の添字は root の data/**、Process.Environment。W0406 の主位置 `main.bnt` の `"a"`（[309,312)）。 |
| writeBytesIn-run | `main.bnt` ← `cli-inputs/O096/writeBytesIn-check/main.bnt`<br>`data/a` ← `cli-inputs/O096/readTextIn-check/data/a`<br>`a` ← `cli-inputs/O096/readTextIn-check/a`<br>`decoy/a` ← `cli-inputs/O096/readTextIn-check/decoy/a` | `data` / 標準 | `["run", "--preflight=json", "--diagnostics=json", ".."]` | 終了 1（main の明示 Result.Error `done`。Stop ではない）、stdout 空。W0406 の主位置 `main.bnt` の `"a"`（[309,312)）、実行前報告で root=&lt;root&gt;、cwd=&lt;root&gt;/data。実行後 data/a は `new`、a と decoy/a は変更なし。 |
| appendBytesIn-check | `main.bnt` ← `cli-inputs/O096/appendBytesIn-check/main.bnt`<br>`data/a` ← `cli-inputs/O096/readTextIn-check/data/a`<br>`a` ← `cli-inputs/O096/readTextIn-check/a`<br>`decoy/a` ← `cli-inputs/O096/readTextIn-check/decoy/a` | `data` / 標準 | `["check", "--report=json", ".."]` | 受理、main は Result[Unit, String]、File.Write の添字は root の data/**、Process.Environment。W0406 の主位置 `main.bnt` の `"a"`（[309,312)）。 |
| appendBytesIn-run | `main.bnt` ← `cli-inputs/O096/appendBytesIn-check/main.bnt`<br>`data/a` ← `cli-inputs/O096/readTextIn-check/data/a`<br>`a` ← `cli-inputs/O096/readTextIn-check/a`<br>`decoy/a` ← `cli-inputs/O096/readTextIn-check/decoy/a` | `data` / 標準 | `["run", "--preflight=json", "--diagnostics=json", ".."]` | 終了 1（main の明示 Result.Error `done`。Stop ではない）、stdout 空。W0406 の主位置 `main.bnt` の `"a"`（[309,312)）、実行前報告で root=&lt;root&gt;、cwd=&lt;root&gt;/data。実行後 data/a は `cwd target+`、a と decoy/a は変更なし。 |
| O097/work-required | — | — | — | [O097](#o097) の `work-required`。実行を重ねない。 |
| http-check | `main.bnt` ← `cli-inputs/O096/http-check/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。main は Result[Unit, String]、Console.Write と Http.Connect。checkRequestIn の受取り型は 127.0.0.1:1234 の添字、widenRequestIn の結果は Top。接続しない。 |
| http-retained | `main.bnt` ← `cli-inputs/O096/http-retained/main.bnt`<br>`response.http` ← `cli-inputs/O096/http-retained/response.http` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `retained endpoint\n`、実行前報告の宣言は Console.Write と Http.Connect。元の口に POST /retained?q=%2F が一件、X-Probe の one と two が各一つ、本体 posted猫、別の口への接続は 0。応答 200、本文 retained。 127.0.0.1 上だけに受信用と接続がないことを確認するための二つのリスナーを用意し、各 OS 割当ポートを &lt;port&gt; と &lt;decoy-port&gt; へ代入する。受信用は response.http を一回返す。元テストどおりの環境を作れない場合は未実行にする。 |

### O097

固定。根拠は [03-06-stdlib.md](../../../design/03-interop/03-06-stdlib.md) の `Scope`、[02-09-runtime.md](../../../design/02-impl/02-09-runtime.md) の `Fixing path bases and preparing execution`、[at.rs](../../../../crates/benitoite/tests/scoped_calls/at.rs) の `at_support::compiled / at_support::checked`、[w0406-bad-pattern.bnt](../../../../crates/benitoite/testdata/warnings/w0406-bad-pattern.bnt)、[w0406-bad-pattern.exit](../../../../crates/benitoite/testdata/warnings/w0406-bad-pattern.exit)、[w0406-bad-pattern.diag.json](../../../../crates/benitoite/testdata/warnings/w0406-bad-pattern.diag.json)、[w0406-bad-target.bnt](../../../../crates/benitoite/testdata/warnings/w0406-bad-target.bnt)、[w0406-bad-target.exit](../../../../crates/benitoite/testdata/warnings/w0406-bad-target.exit)、[w0406-bad-target.diag.json](../../../../crates/benitoite/testdata/warnings/w0406-bad-target.diag.json)、[at.rs](../../../../crates/benitoite/tests/scoped_calls/at.rs) の `at_projection_returns_resolved_absolute_path / at_unbound_work_is_error / at_unbound_home_is_error`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| resolved | `main.bnt` ← `cli-inputs/O097/resolved/main.bnt`<br>`data/a` ← `cli-inputs/O097/resolved/data/a`<br>`home/x` ← `cli-inputs/O097/resolved/home/x`<br>`other/a` ← `cli-inputs/O097/resolved/other/a` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `<root>/data/a\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| detail | `main.bnt` ← `cli-inputs/O097/detail/main.bnt`<br>`data/a` ← `cli-inputs/O097/resolved/data/a`<br>`home/x` ← `cli-inputs/O097/resolved/home/x`<br>`other/a` ← `cli-inputs/O097/resolved/other/a` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `dynamic-condition\n`、stderr は実行前報告一行。型付き AtDetail の原入力・解決済みの値・起点・失敗の種類も assert。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| work-dynamic | `main.bnt` ← `cli-inputs/O097/work-dynamic/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `unbound-work\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| home-target-dynamic | `main.bnt` ← `cli-inputs/O097/home-target-dynamic/main.bnt` | `.` / HOME 未設定 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `unbound-home\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| home-pattern-dynamic | `main.bnt` ← `cli-inputs/O097/home-pattern-dynamic/main.bnt` | `.` / HOME 未設定 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `unbound-home\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| work-required | `main.bnt` ← `cli-inputs/O097/work-required/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 1、R0302（起点 {work}）、stdout 空、実行前報告なし。位置は対象外（起点準備）。 |
| w0406-bad-pattern | `w0406-bad-pattern.bnt` ← `crates/benitoite/testdata/warnings/w0406-bad-pattern.bnt` | `.` / 標準 | `["check", "--report=json", "w0406-bad-pattern.bnt"]` | 終了 2。共通の検査報告。`E0459`（error、w0406-bad-pattern.bnt [233,252)）。診断本文と補助位置はゴールデンを参照する。 |
| w0406-bad-target | `w0406-bad-target.bnt` ← `crates/benitoite/testdata/warnings/w0406-bad-target.bnt` | `.` / 標準 | `["check", "--report=json", "w0406-bad-target.bnt"]` | 終了 2。共通の検査報告。`E0460`（error、w0406-bad-target.bnt [292,308)）。診断本文と補助位置はゴールデンを参照する。 |

### O098

固定。根拠は [w0406-not-shown.bnt](../../../../crates/benitoite/testdata/warnings/w0406-not-shown.bnt)、[w0406-not-shown.exit](../../../../crates/benitoite/testdata/warnings/w0406-not-shown.exit)、[w0406-bad-pattern.bnt](../../../../crates/benitoite/testdata/warnings/w0406-bad-pattern.bnt)、[w0406-bad-pattern.exit](../../../../crates/benitoite/testdata/warnings/w0406-bad-pattern.exit)、[w0406-bad-pattern.diag.json](../../../../crates/benitoite/testdata/warnings/w0406-bad-pattern.diag.json)、[w0406-bad-target.bnt](../../../../crates/benitoite/testdata/warnings/w0406-bad-target.bnt)、[w0406-bad-target.exit](../../../../crates/benitoite/testdata/warnings/w0406-bad-target.exit)、[w0406-bad-target.diag.json](../../../../crates/benitoite/testdata/warnings/w0406-bad-target.diag.json)、[scoped_diagnostics.rs](../../../../crates/benitoite/tests/cli_process/scoped_diagnostics.rs) の `path_base_warning_remains_when_run_observes_the_same_base`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| w0406-not-shown | `w0406-not-shown.bnt` ← `crates/benitoite/testdata/warnings/w0406-not-shown.bnt` | `.` / 標準 | `["check", "--report=json", "w0406-not-shown.bnt"]` | 終了 0。共通の検査報告。 |
| w0406-bad-pattern | `w0406-bad-pattern.bnt` ← `crates/benitoite/testdata/warnings/w0406-bad-pattern.bnt` | `.` / 標準 | `["check", "--report=json", "w0406-bad-pattern.bnt"]` | 終了 2。共通の検査報告。`E0459`（error、w0406-bad-pattern.bnt [233,252)）。診断本文と補助位置はゴールデンを参照する。 |
| w0406-bad-target | `w0406-bad-target.bnt` ← `crates/benitoite/testdata/warnings/w0406-bad-target.bnt` | `.` / 標準 | `["check", "--report=json", "w0406-bad-target.bnt"]` | 終了 2。共通の検査報告。`E0460`（error、w0406-bad-target.bnt [292,308)）。診断本文と補助位置はゴールデンを参照する。 |
| normal | `main.bnt` ← `cli-inputs/O098/normal/main.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 受理、W0406 warning。主位置は `main.bnt` の `"data/in.txt"`（[288,301)）。 |
| denied | `main.bnt` ← `cli-inputs/O098/normal/main.bnt` | `.` / 標準 | `["check", "--report=json", "--deny-warnings", "."]` | 拒否、W0406 を error に昇格。主位置は `main.bnt` の `"data/in.txt"`（[288,301)）。 |
| O110/same | — | — | — | [O110](#o110) の `same`。実行を重ねない。 |
| O110/other | — | — | — | [O110](#o110) の `other`。実行を重ねない。 |
| O110/explicit-cwd | — | — | — | [O110](#o110) の `explicit-cwd`。実行を重ねない。 |

### O099

固定。根拠は [w0405-effect.bnt](../../../../crates/benitoite/testdata/warnings/w0405-effect.bnt)、[w0405-effect.exit](../../../../crates/benitoite/testdata/warnings/w0405-effect.exit)、[w0405-effect.diag.json](../../../../crates/benitoite/testdata/warnings/w0405-effect.diag.json)、[w0405-effect.text.stderr](../../../../crates/benitoite/testdata/warnings/w0405-effect.text.stderr)、[w0405-effect-denied.bnt](../../../../crates/benitoite/testdata/warnings/w0405-effect-denied.bnt)、[w0405-effect-denied.exit](../../../../crates/benitoite/testdata/warnings/w0405-effect-denied.exit)、[w0405-effect-denied.diag.json](../../../../crates/benitoite/testdata/warnings/w0405-effect-denied.diag.json)、[w0405-effect-denied.text.stderr](../../../../crates/benitoite/testdata/warnings/w0405-effect-denied.text.stderr)、[w0405-effect-denied.options](../../../../crates/benitoite/testdata/warnings/w0405-effect-denied.options)、[cli_process.rs](../../../../crates/benitoite/tests/cli_process.rs) の `mapped_host_warning_is_reported_once_and_denied_only_on_request`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| w0405-effect-report | `w0405-effect.bnt` ← `crates/benitoite/testdata/warnings/w0405-effect.bnt` | `.` / 標準 | `["check", "--report=json", "w0405-effect.bnt"]` | 終了 0。共通の検査報告。`W0405`（warning、w0405-effect.bnt [122,140)）。診断本文と補助位置はゴールデンを参照する。 一件。通常は警告、昇格時は error。 stderr 空。 main の型と効果はソースの宣言を照合する。 |
| w0405-effect-lines | `w0405-effect.bnt` ← `crates/benitoite/testdata/warnings/w0405-effect.bnt` | `.` / 標準 | `["check", "--diagnostics=json", "w0405-effect.bnt"]` | 終了 0。`W0405`（warning、w0405-effect.bnt [122,140)）。診断本文と補助位置はゴールデンを参照する。 一件。通常は警告、昇格時は error。 stdout 空、stderr JSON Lines。 main の型と効果はソースの宣言を照合する。 |
| w0405-effect-denied-report | `w0405-effect-denied.bnt` ← `crates/benitoite/testdata/warnings/w0405-effect-denied.bnt` | `.` / 標準 | `["check", "--report=json", "--deny-warnings", "w0405-effect-denied.bnt"]` | 終了 2。共通の検査報告。`W0405`（error、w0405-effect-denied.bnt [122,140)）。診断本文と補助位置はゴールデンを参照する。 一件。通常は警告、昇格時は error。 stderr 空。 main の型と効果はソースの宣言を照合する。 |
| w0405-effect-denied-lines | `w0405-effect-denied.bnt` ← `crates/benitoite/testdata/warnings/w0405-effect-denied.bnt` | `.` / 標準 | `["check", "--diagnostics=json", "--deny-warnings", "w0405-effect-denied.bnt"]` | 終了 2。`W0405`（error、w0405-effect-denied.bnt [122,140)）。診断本文と補助位置はゴールデンを参照する。 一件。通常は警告、昇格時は error。 stdout 空、stderr JSON Lines。 main の型と効果はソースの宣言を照合する。 |

### O100

固定。根拠は [06-09-packages.md](../../../design/06-tooling/06-09-packages.md) の `Settings file checking / Content hash` と「`benitoite package`」、[main.bnt](../../../../crates/benitoite/testdata/packages/header-overlap/main.bnt)、[header-overlap.diag.json](../../../../crates/benitoite/testdata/packages/header-overlap.diag.json)。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| both-project | `main.bnt` ← `cli-inputs/O100/both-project/main.bnt`<br>`package.bnt` ← `cli-inputs/O100/both-project/package.bnt`<br>`deps/textkit/package.bnt` ← `cli-inputs/O100/both-project/deps/textkit/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 拒否 E0911 の順は language、dependency。主位置は main.bnt の各鍵、補助位置は package.bnt の対応する鍵。V10.03 で更新した原本と三つの入力が一致するため、二ファイルの位置はゴールデンのままで、版を置換せずに照合する。 |
| both-single | `main.bnt` ← `cli-inputs/O100/both-project/main.bnt`<br>`package.bnt` ← `cli-inputs/O100/both-project/package.bnt`<br>`deps/textkit/package.bnt` ← `cli-inputs/O100/both-project/deps/textkit/package.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否 E0932、`main.bnt` の `dependency`（[102,112)）。先頭にある dependency のため単体は準備で拒否。 |
| entry-only-project | `main.bnt` ← `cli-inputs/O100/both-project/main.bnt`<br>`package.bnt` ← `cli-inputs/O100/entry-only-project/package.bnt`<br>`deps/textkit/package.bnt` ← `cli-inputs/O100/both-project/deps/textkit/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 受理。main 先頭の language と dependency を読む。main は Unit、純粋。 |
| entry-only-single | `main.bnt` ← `cli-inputs/O100/both-project/main.bnt`<br>`package.bnt` ← `cli-inputs/O100/entry-only-project/package.bnt`<br>`deps/textkit/package.bnt` ← `cli-inputs/O100/both-project/deps/textkit/package.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否 E0932、`main.bnt` の `dependency`（[102,112)）。先頭にある dependency のため単体は準備で拒否。 |
| settings-only-project | `main.bnt` ← `cli-inputs/O100/settings-only-project/main.bnt`<br>`package.bnt` ← `cli-inputs/O100/both-project/package.bnt`<br>`deps/textkit/package.bnt` ← `cli-inputs/O100/both-project/deps/textkit/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 受理。package.bnt の language と dependency を読む。main は Unit、純粋。 |
| settings-only-single | `main.bnt` ← `cli-inputs/O100/settings-only-project/main.bnt`<br>`package.bnt` ← `cli-inputs/O100/both-project/package.bnt`<br>`deps/textkit/package.bnt` ← `cli-inputs/O100/both-project/deps/textkit/package.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理、単体は設定を読まない。Unit、純粋。 |

### O101

C1 の主位置は、元実装 `0ac1c56ef22322247df43aeaf00c14ada1debcce` の `crates/benitoite/src/modules/load.rs` が E0933 に `block.name.span` を指定することと、固定入力の依存名 `Words` の UTF-8 バイト位置から定める。元の `doc_inherits_only_settings_observed_by_the_project` は診断コード・ファイル・行を検査しているが、バイト範囲は検査していない。[事前固定の根拠](v10.08/c1-ticket/README.md)を参照する。

固定。根拠は [test_command.rs](../../../../crates/benitoite/tests/test_command.rs) の `doc_inherits_explicit_entry_headers_without_recursing_into_imported_docs / doc_inherits_only_settings_observed_by_the_project`、[mod.rs](../../../../crates/benitoite/tests/doc_examples/mod.rs)。

共有実行器 [doc_examples/mod.rs](../../../../crates/benitoite/tests/doc_examples/mod.rs) の `needs_project` は、`files` にルートの `package.bnt` があるか、例の先頭に `dependency` があれば project を選ぶ。[reference の「Local dependencies」](../../../reference/benitoite.md#local-dependencies) は後者、「File headers, settings, and language versions」の言語版だけを記す例は前者である。依存に到達する例は、言語版二箇所だけを `0.0.14` に置き換えた O155/project を共用する。[設定だけを読む例](../../../reference/benitoite.md#file-headers-settings-and-language-versions)は、言語版一箇所を同じ版に置き換えた下の `reference-settings` で照合する。.04 で両例の入力を変えた場合は、O155/project と `reference-settings` の該当行を再固定する。

三つの読者の対象は [spec_examples.rs](../../../../crates/benitoite/tests/spec_examples.rs) の `numeric_spec_examples_behave_as_written` が読む [01-04](../../../design/01-spec/01-04-types-basic.md)、[reference_examples.rs](../../../../crates/benitoite/tests/reference_examples.rs) の `DOCUMENTS`、[skill_examples.rs](../../../../crates/benitoite/tests/skill_examples.rs) の `DOCUMENTS` である。01-04 と同表の同梱 Skill の四文書には project に切り替える例がない。仕様の章の `text` ブロックを別に検査する `spec_and_appendix_examples_are_readable` はこの共有実行器を使わない。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| documented-import | `deps/words/package.bnt` ← `cli-inputs/O101/documented-import/deps/words/package.bnt`<br>`deps/words/Word.bnt` ← `cli-inputs/O101/documented-import/deps/words/Word.bnt`<br>`Docs.bnt` ← `cli-inputs/O101/documented-import/Docs.bnt` | `.` / 標準 | `["test", "--doc", "--diagnostics=json", "."]` | 終了 0、stdout JSON Lines の末尾は testSummary、passed 1。Word.number は Integer の 7、例の効果は Assert.Check。依存側 never は実行されない。版 2 の非実行欄をこの実行結果に求めない。 |
| unobserved-settings | `deps/words/package.bnt` ← `cli-inputs/O101/documented-import/deps/words/package.bnt`<br>`deps/words/Word.bnt` ← `cli-inputs/O101/documented-import/deps/words/Word.bnt`<br>`Docs.bnt` ← `cli-inputs/O101/unobserved-settings/Docs.bnt` | `.` / 標準 | `["test", "--doc", "--check", "--report=json", "."]` | 終了 2、status checkError、版 2、例は二つとも complete false。各例の observedDiagnostics[0] は E0933。主位置は `Docs.bnt` の依存名 `Words`（[38,43) と [155,160)）。準備エラーを期待静的エラーの成功に数えない。型・効果は未確定、版 2 では上限欄なし。 |
| O155/project | — | — | — | [O155](#o155) の `project`。project 指定で `Textkit.Slug` に到達し、reference の `output` の `hello-packages
` と比較する。実行を重ねない。 |
| reference-settings | `package.bnt` ← `cli-inputs/O101/reference-settings/package.bnt`<br>`main.bnt` ← `cli-inputs/O101/reference-settings/main.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 受理。エラー・警告なし。ルートの `package.bnt` にだけ言語版があり、main は Unit、純粋。[英語 reference §21 の設定だけを読む例](../../../reference/benitoite.md#file-headers-settings-and-language-versions)を共有実行器と同じ project 指定で検査する。 |

### O102

固定。根拠は [detail.md](detail.md) の `義務の対応`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 根拠の区分 | — | — | — | .04 の用語と見出しの照合（19 文書、131 箇所以上）は CLI の出力に含めない。GC の根とは区別する。 |
| O085 | — | — | — | [O085](#o085) の記録を参照する。 |
| O110 | — | — | — | [O110](#o110) の記録を参照する。 |

### O103

固定。根拠は [test_command.rs](../../../../crates/benitoite/tests/test_command.rs) の `prepared_sources_are_reused_and_the_next_file_is_prepared_after_execution`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| execute | `first.bnt` ← `cli-inputs/O103/execute/first.bnt`<br>`nested/next.bnt` ← `cli-inputs/O103/execute/nested/next.bnt` | `.` / 標準 | `["test", "."]` | 終了 0、first/second 成功、2 passed、stderr 空。scriptDirectory は String、各ファイルの親、宣言効果 Assert.Check, Process.Environment。実行報告には proofSteps を要求しない。 |
| inspect | `first.bnt` ← `cli-inputs/O103/execute/first.bnt`<br>`nested/next.bnt` ← `cli-inputs/O103/execute/nested/next.bnt` | `.` / 標準 | `["test", "--check", "--report=json", "."]` | 受理。Target の root は共通の &lt;root&gt;。first/second の宣言効果は Assert.Check, Process.Environment、実行なし（scriptDirectory の値はこの報告では未観測）。 |

### O104

固定。根拠は [cli_process.rs](../../../../crates/benitoite/tests/cli_process.rs) の `implicit_run_and_shebang_remain_single_file`、[06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の 「Specifying directories (first release)」「Execution omitting `run` and shebang (first release)」「Preflight report」。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| implicit | `package.bnt` ← `cli-inputs/O104/implicit/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O104/implicit/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O104/implicit/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O104/implicit/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O104/implicit/scripts/main.bnt`<br>`scripts/package.bnt` ← `cli-inputs/O104/implicit/scripts/package.bnt` | `work` / 標準 | `["../scripts/main.bnt"]` | 終了 0、stdout `work\n`、stderr 空。単体は隣の設定を読まない。 main は Unit、expanded は Console.Write と File.Read。 報告を要求しないため上限値は照合しない。 |
| explicit | `package.bnt` ← `cli-inputs/O104/implicit/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O104/implicit/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O104/implicit/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O104/implicit/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O104/implicit/scripts/main.bnt`<br>`scripts/package.bnt` ← `cli-inputs/O104/implicit/scripts/package.bnt` | `work` / 標準 | `["run", "../scripts/main.bnt"]` | 終了 0、stdout `work\n`、stderr 空。単体は隣の設定を読まない。 main は Unit、expanded は Console.Write と File.Read。 報告を要求しないため上限値は照合しない。 |
| shebang | `package.bnt` ← `cli-inputs/O104/implicit/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O104/implicit/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O104/implicit/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O104/implicit/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O104/implicit/scripts/main.bnt`<br>`scripts/package.bnt` ← `cli-inputs/O104/implicit/scripts/package.bnt` | `work` / PATH=&lt;bin&gt; の親、スクリプトを 0755 にし &lt;bin&gt; を介さず argv の先頭を直接 exec | `["../scripts/main.bnt"]` | 終了 0、stdout `work\n`、stderr 空。単体は隣の設定を読まない。 main は Unit、expanded は Console.Write と File.Read。 報告を要求しないため上限値は照合しない。 |
| project-bad-config | `package.bnt` ← `cli-inputs/O104/implicit/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O104/implicit/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O104/implicit/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O104/implicit/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O104/implicit/scripts/main.bnt`<br>`scripts/package.bnt` ← `cli-inputs/O104/implicit/scripts/package.bnt` | `work` / 標準 | `["run", "--diagnostics=json", "../scripts"]` | 終了 2、stdout 空、stderr E0930、`scripts/package.bnt` の `"0"`（[17,20)）。型・効果は設定で拒否するため対象外。 |

### O105

CLI 対象外。根拠は [detail.md](detail.md) の `義務の対応`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 根拠の区分 | — | — | — | CLI 対象外。英語／訳・inspection・診断生成・互換の配分は .04 と所要表で照合。 |

### O106

固定。根拠は [06-09-packages.md](../../../design/06-tooling/06-09-packages.md) の `Settings file checking / Content hash` と「`benitoite package`」、[06-09-packages.md](../../../design/06-tooling/06-09-packages.md) の `Settings file checking`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| dependency-only | `main.bnt` ← `cli-inputs/O106/dependency-only/main.bnt`<br>`package.bnt` ← `cli-inputs/O106/dependency-only/package.bnt`<br>`deps/textkit/package.bnt` ← `cli-inputs/O106/dependency-only/deps/textkit/package.bnt`<br>`deps/other/package.bnt` ← `cli-inputs/O106/dependency-only/deps/other/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 拒否 E0911 一件。主位置 `main.bnt` の `dependency`（[84,94)）、補助位置 `package.bnt` の `dependency`（[18,28)）。deps/textkit/package.bnt だけを依存設定として読む。Other は読まない。 型と効果は準備の診断のため対象外。 |
| language-only | `main.bnt` ← `cli-inputs/O106/language-only/main.bnt`<br>`package.bnt` ← `cli-inputs/O106/dependency-only/package.bnt`<br>`deps/textkit/package.bnt` ← `cli-inputs/O106/dependency-only/deps/textkit/package.bnt`<br>`deps/other/package.bnt` ← `cli-inputs/O106/dependency-only/deps/other/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 拒否 E0911 一件。主位置 `main.bnt` の `language`（[84,92)）、補助位置 `package.bnt` の `language`（[0,8)）。deps/other/package.bnt も sources に含む。 型と効果は準備の診断のため対象外。 |
| settings-loaded | `main.bnt` ← `cli-inputs/O106/settings-loaded/main.bnt`<br>`package.bnt` ← `cli-inputs/O106/settings-loaded/package.bnt`<br>`deps/textkit/package.bnt` ← `cli-inputs/O106/dependency-only/deps/textkit/package.bnt`<br>`deps/other/package.bnt` ← `cli-inputs/O106/dependency-only/deps/other/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 受理。設定だけに依存がある場合は Other の package.bnt を読む。Unit、純粋。 |

### O107

固定。根拠は [test_command.rs](../../../../crates/benitoite/tests/test_command.rs) の `doc_inherits_headers_and_directory_root_without_recursing_into_imported_docs`、[units.md](units.md) の `V10.02`。

file-doc の `Words.Word` は単体入口から見るとルートのモジュール名である。隣接の設定を読まず、例の中にも `dependency` がないため、E0932/E0933 ではない。[02-04「Module lookup」](../../../design/02-impl/02-04-resolver.md#module-lookup) と [c11-missing.diag.json](../../../../crates/benitoite/testdata/modules/c11-missing.diag.json) の E0318、[find.rs](../../../../crates/benitoite/src/modules/find.rs) の `import_span` から符号と字句を取る。文書中への位置の写し方は [test_command.rs](../../../../crates/benitoite/tests/test_command.rs#L3336-L3368) の同じ文書例の検査に従う。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| project-check | `deps/words/package.bnt` ← `cli-inputs/O107/project-check/deps/words/package.bnt`<br>`deps/words/Word.bnt` ← `cli-inputs/O107/project-check/deps/words/Word.bnt`<br>`main.bnt` ← `cli-inputs/O107/project-check/main.bnt`<br>`package.bnt` ← `cli-inputs/O107/project-check/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 受理。main は Unit、純粋。entryForm project、rootSource projectRoot。 |
| project-run | `deps/words/package.bnt` ← `cli-inputs/O107/project-check/deps/words/package.bnt`<br>`deps/words/Word.bnt` ← `cli-inputs/O107/project-check/deps/words/Word.bnt`<br>`main.bnt` ← `cli-inputs/O107/project-check/main.bnt`<br>`package.bnt` ← `cli-inputs/O107/project-check/package.bnt` | `.` / 標準 | `["run", "--preflight=json", "."]` | 終了 0、stdout 空。実行前の起点は projectRoot。 |
| project-test | `deps/words/package.bnt` ← `cli-inputs/O107/project-check/deps/words/package.bnt`<br>`deps/words/Word.bnt` ← `cli-inputs/O107/project-check/deps/words/Word.bnt`<br>`main.bnt` ← `cli-inputs/O107/project-check/main.bnt`<br>`package.bnt` ← `cli-inputs/O107/project-check/package.bnt` | `.` / 標準 | `["test", "--check", "--report=json", "."]` | 受理。entryForm project、rootSource projectRoot。 テストの実行なし。 |
| singleFile-check | `deps/words/package.bnt` ← `cli-inputs/O107/project-check/deps/words/package.bnt`<br>`deps/words/Word.bnt` ← `cli-inputs/O107/project-check/deps/words/Word.bnt`<br>`main.bnt` ← `cli-inputs/O107/project-check/main.bnt`<br>`package.bnt` ← `cli-inputs/O107/project-check/package.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。main は Unit、純粋。entryForm singleFile、rootSource entryParent、設定未読取。 |
| singleFile-run | `deps/words/package.bnt` ← `cli-inputs/O107/project-check/deps/words/package.bnt`<br>`deps/words/Word.bnt` ← `cli-inputs/O107/project-check/deps/words/Word.bnt`<br>`main.bnt` ← `cli-inputs/O107/project-check/main.bnt`<br>`package.bnt` ← `cli-inputs/O107/project-check/package.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout 空。実行前の起点は entryParent。 |
| singleFile-test | `deps/words/package.bnt` ← `cli-inputs/O107/project-check/deps/words/package.bnt`<br>`deps/words/Word.bnt` ← `cli-inputs/O107/project-check/deps/words/Word.bnt`<br>`main.bnt` ← `cli-inputs/O107/project-check/main.bnt`<br>`package.bnt` ← `cli-inputs/O107/project-check/package.bnt` | `.` / 標準 | `["test", "--check", "--report=json", "main.bnt"]` | 受理。entryForm singleFile、rootSource entryParent。 テストの実行なし。 |
| O162/directory-with-dependency | — | — | — | [O162](#o162) の `directory-with-dependency`。実行を重ねない。 |
| O101/documented-import | — | — | — | [O101](#o101) の `documented-import`。実行を重ねない。 |
| O101/unobserved-settings | — | — | — | [O101](#o101) の `unobserved-settings`。実行を重ねない。 |
| project-doc | `deps/words/package.bnt` ← `cli-inputs/O107/project-check/deps/words/package.bnt`<br>`deps/words/Word.bnt` ← `cli-inputs/O107/project-check/deps/words/Word.bnt`<br>`main.bnt` ← `cli-inputs/O107/project-check/main.bnt`<br>`package.bnt` ← `cli-inputs/O107/project-check/package.bnt` | `.` / 標準 | `["test", "--doc", "--check", "--report=json", "."]` | 受理、版 2。main.bnt の例の import が Words.Word へ到達、依存文書の never は列挙しない。型と効果は例本体の注釈、上限欄なし。 |
| file-doc | `deps/words/package.bnt` ← `cli-inputs/O107/project-check/deps/words/package.bnt`<br>`deps/words/Word.bnt` ← `cli-inputs/O107/project-check/deps/words/Word.bnt`<br>`main.bnt` ← `cli-inputs/O107/project-check/main.bnt`<br>`package.bnt` ← `cli-inputs/O107/project-check/package.bnt` | `.` / 標準 | `["test", "--doc", "--check", "--report=json", "main.bnt"]` | 終了 2。版 2、全体・対象・例は `checkError`、`complete:false`。例は `mode:test`、`observedDiagnostics` の先頭は E0318。主位置は `main.bnt` の `Words.Word`（[33,43)）。型・効果は未確定、上限欄なし。 |

### O108

固定。根拠は [test_command.rs](../../../../crates/benitoite/tests/test_command.rs) の `directory_walk_skips_settings_and_nested_package_roots`、[fmt_command.rs](../../../../crates/benitoite/tests/fmt_command.rs) の `directory_walk_formats_package_settings`。

[06-01](../../../design/06-tooling/06-01-cli.md) の「Specifying directories (first release)」と「Options」に従う。`--diagnostics=json` は報告の指定ではない。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| collect | `package.bnt` ← `cli-inputs/O108/collect/package.bnt`<br>`tests.bnt` ← `cli-inputs/O108/collect/tests.bnt`<br>`ordinary/checks.bnt` ← `cli-inputs/O108/collect/ordinary/checks.bnt`<br>`deps/textkit/package.bnt` ← `cli-inputs/O108/collect/deps/textkit/package.bnt`<br>`deps/textkit/tests.bnt` ← `cli-inputs/O108/collect/deps/textkit/tests.bnt`<br>`deps/textkit/deeper/Broken.bnt` ← `cli-inputs/O108/collect/deps/textkit/deeper/Broken.bnt` | `.` / 標準 | `["test", "."]` | 終了 0、stderr 空、rootTest と nestedTest の 2 passed、packageTest を実行しない。両テストは Unit、純粋。 |
| run | `package.bnt` ← `cli-inputs/O108/collect/package.bnt`<br>`tests.bnt` ← `cli-inputs/O108/collect/tests.bnt`<br>`ordinary/checks.bnt` ← `cli-inputs/O108/collect/ordinary/checks.bnt`<br>`deps/textkit/package.bnt` ← `cli-inputs/O108/collect/deps/textkit/package.bnt`<br>`deps/textkit/tests.bnt` ← `cli-inputs/O108/collect/deps/textkit/tests.bnt`<br>`deps/textkit/deeper/Broken.bnt` ← `cli-inputs/O108/collect/deps/textkit/deeper/Broken.bnt` | `.` / 標準 | `["run", "--diagnostics=json", "."]` | 終了 2、stdout 空。stderr は main.bnt がない旨の使用法の誤りと案内の 2 行。診断 JSON と主位置はない。実行なし。型・効果・上限は対象外。 |
| check | `package.bnt` ← `cli-inputs/O108/collect/package.bnt`<br>`tests.bnt` ← `cli-inputs/O108/collect/tests.bnt`<br>`ordinary/checks.bnt` ← `cli-inputs/O108/collect/ordinary/checks.bnt`<br>`deps/textkit/package.bnt` ← `cli-inputs/O108/collect/deps/textkit/package.bnt`<br>`deps/textkit/tests.bnt` ← `cli-inputs/O108/collect/deps/textkit/tests.bnt`<br>`deps/textkit/deeper/Broken.bnt` ← `cli-inputs/O108/collect/deps/textkit/deeper/Broken.bnt` | `.` / 標準 | `["check", "--diagnostics=json", "."]` | 終了 2、stdout 空。stderr は main.bnt がない旨の使用法の誤りと案内の 2 行。診断 JSON と主位置はない。実行なし。型・効果・上限は対象外。 |
| config-invalid | `package.bnt` ← `cli-inputs/O108/config-invalid/package.bnt`<br>`tests.bnt` ← `cli-inputs/O108/collect/tests.bnt`<br>`ordinary/checks.bnt` ← `cli-inputs/O108/collect/ordinary/checks.bnt`<br>`deps/textkit/package.bnt` ← `cli-inputs/O108/collect/deps/textkit/package.bnt`<br>`deps/textkit/tests.bnt` ← `cli-inputs/O108/collect/deps/textkit/tests.bnt`<br>`deps/textkit/deeper/Broken.bnt` ← `cli-inputs/O108/collect/deps/textkit/deeper/Broken.bnt` | `.` / 標準 | `["test", "--diagnostics=json", "."]` | 終了 2、E0930、`package.bnt` の `"0"`（[17,20)）。設定で拒否しテストを始めない。 |
| format | `package.bnt` ← `cli-inputs/O108/format/package.bnt`<br>`nested/package.bnt` ← `cli-inputs/O108/format/nested/package.bnt` | `.` / 標準 | `["fmt", "."]` | 終了 0。両 package.bnt の language / package / limits の間に空行、license・proof-steps は空白二つの字下げ、値は保持（0 も整形する）。型・効果・上限は対象外。 |

### O109

固定。根拠は [06-09-packages.md](../../../design/06-tooling/06-09-packages.md) の `Settings file checking / Content hash` と「`benitoite package`」、[package_command.rs](../../../../crates/benitoite/tests/package_command.rs) の `add_update_project_targets_preserve_limits_and_reject_other_files / move_preserves_check_results_and_rolls_back_when_entry_is_read_only`。

[02-10「Diagnostics for package commands」](../../../design/02-impl/02-10-diagnostics.md#diagnostics-for-package-commands) では、編集前のソース位置が分かる場合にだけ主位置を置く。E0927 の不適切なファイルパスは CLI 引数であり、巻き戻しの E0126 はファイルの書き込み失敗なので、いずれも位置を比較しない。

V10.03 で更新。配置する `deps/words/` の二ファイルから 06-09「Content hash」の手順で再計算し、表のハッシュと一致した。更新時は `Value.bnt` の差し替え後を使う。二つのハッシュは、0.0.14 に移行した Rust 原本の固定値とも一致する。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| directory | `deps/words/Value.bnt` ← `cli-inputs/O109/directory/deps/words/Value.bnt`<br>`deps/words/package.bnt` ← `cli-inputs/O109/directory/deps/words/package.bnt`<br>`package.bnt` ← `cli-inputs/O109/directory/package.bnt`<br>`main.bnt` ← `cli-inputs/O109/directory/main.bnt` | `.` / 標準 | `["package", "add", "Text", "--path", "deps/words", "."]` | 終了 0、stderr 空。package.bnt の先頭の設定を保持し、依存 Text に effects "File.Read"、hash `sha256:702f30a8da33b349cf8fae77fe34cbd5e645e6b786b3a3c37d301c8c3a4836bb` を追加。main の内容/不在を維持。型・実行上限は対象外（編集）。 |
| directory-update | `deps/words/Value.bnt` ← `cli-inputs/O109/directory-update/deps/words/Value.bnt` | `.` / 標準 | `["package", "update", "Text", "."]` | 終了 0、stderr 空。File.Write と `sha256:65a23386ad890fb51b5d3523dbd3e7afacf2f00c17c7b19a3349fd4242a5a541` に更新し既存の上限と main を保持。型・実行上限は対象外。 同じ一時領域で O109/directory の add 成功後、列のファイルだけを上書き。。 |
| main | `deps/words/Value.bnt` ← `cli-inputs/O109/directory/deps/words/Value.bnt`<br>`deps/words/package.bnt` ← `cli-inputs/O109/directory/deps/words/package.bnt`<br>`package.bnt` ← `cli-inputs/O109/directory/package.bnt`<br>`main.bnt` ← `cli-inputs/O109/directory/main.bnt` | `.` / 標準 | `["package", "add", "Text", "--path", "<root>/deps/words", "main.bnt"]` | 終了 0、stderr 空。package.bnt の先頭の設定を保持し、依存 Text に effects "File.Read"、hash `sha256:702f30a8da33b349cf8fae77fe34cbd5e645e6b786b3a3c37d301c8c3a4836bb` を追加。main の内容/不在を維持。型・実行上限は対象外（編集）。 |
| main-update | `deps/words/Value.bnt` ← `cli-inputs/O109/directory-update/deps/words/Value.bnt` | `.` / 標準 | `["package", "update", "Text", "main.bnt"]` | 終了 0、stderr 空。File.Write と `sha256:65a23386ad890fb51b5d3523dbd3e7afacf2f00c17c7b19a3349fd4242a5a541` に更新し既存の上限と main を保持。型・実行上限は対象外。 同じ一時領域で O109/main の add 成功後、列のファイルだけを上書き。。 |
| settings-no-main | `deps/words/Value.bnt` ← `cli-inputs/O109/directory/deps/words/Value.bnt`<br>`deps/words/package.bnt` ← `cli-inputs/O109/directory/deps/words/package.bnt`<br>`package.bnt` ← `cli-inputs/O109/directory/package.bnt` | `.` / 標準 | `["package", "add", "Text", "--path", "deps/words", "package.bnt"]` | 終了 0、stderr 空。package.bnt の先頭の設定を保持し、依存 Text に effects "File.Read"、hash `sha256:702f30a8da33b349cf8fae77fe34cbd5e645e6b786b3a3c37d301c8c3a4836bb` を追加。main の内容/不在を維持。型・実行上限は対象外（編集）。 |
| settings-no-main-update | `deps/words/Value.bnt` ← `cli-inputs/O109/directory-update/deps/words/Value.bnt` | `.` / 標準 | `["package", "update", "Text", "package.bnt"]` | 終了 0、stderr 空。File.Write と `sha256:65a23386ad890fb51b5d3523dbd3e7afacf2f00c17c7b19a3349fd4242a5a541` に更新し既存の上限と main を保持。型・実行上限は対象外。 同じ一時領域で O109/settings-no-main の add 成功後、列のファイルだけを上書き。。 |
| settings-with-main | `deps/words/Value.bnt` ← `cli-inputs/O109/directory/deps/words/Value.bnt`<br>`deps/words/package.bnt` ← `cli-inputs/O109/directory/deps/words/package.bnt`<br>`package.bnt` ← `cli-inputs/O109/directory/package.bnt`<br>`main.bnt` ← `cli-inputs/O109/directory/main.bnt` | `.` / 標準 | `["package", "add", "Text", "--path", "<root>/deps/words", "package.bnt"]` | 終了 0、stderr 空。package.bnt の先頭の設定を保持し、依存 Text に effects "File.Read"、hash `sha256:702f30a8da33b349cf8fae77fe34cbd5e645e6b786b3a3c37d301c8c3a4836bb` を追加。main の内容/不在を維持。型・実行上限は対象外（編集）。 |
| settings-with-main-update | `deps/words/Value.bnt` ← `cli-inputs/O109/directory-update/deps/words/Value.bnt` | `.` / 標準 | `["package", "update", "Text", "package.bnt"]` | 終了 0、stderr 空。File.Write と `sha256:65a23386ad890fb51b5d3523dbd3e7afacf2f00c17c7b19a3349fd4242a5a541` に更新し既存の上限と main を保持。型・実行上限は対象外。 同じ一時領域で O109/settings-with-main の add 成功後、列のファイルだけを上書き。。 |
| other-add | `deps/words/Value.bnt` ← `cli-inputs/O109/directory/deps/words/Value.bnt`<br>`deps/words/package.bnt` ← `cli-inputs/O109/directory/deps/words/package.bnt`<br>`main.bnt` ← `cli-inputs/O109/directory/main.bnt`<br>`other.bnt` ← `cli-inputs/O109/other-add/other.bnt`<br>`package.bnt` ← `cli-inputs/O109/other-add/package.bnt` | `.` / 標準 | `["package", "add", "Extra", "--path=deps/words", "other.bnt"]` | 終了 2、E0927。案内 specify a project directory containing main.bnt, or create package.bnt。三ファイルは変更なし。型・効果・上限は対象外。 |
| other-update | `deps/words/Value.bnt` ← `cli-inputs/O109/directory/deps/words/Value.bnt`<br>`deps/words/package.bnt` ← `cli-inputs/O109/directory/deps/words/package.bnt`<br>`main.bnt` ← `cli-inputs/O109/directory/main.bnt`<br>`other.bnt` ← `cli-inputs/O109/other-add/other.bnt`<br>`package.bnt` ← `cli-inputs/O109/other-add/package.bnt` | `.` / 標準 | `["package", "update", "Text", "other.bnt"]` | 終了 2、E0927。案内 specify a project directory containing main.bnt, or create package.bnt。三ファイルは変更なし。型・効果・上限は対象外。 |
| move-before | `deps/words/Value.bnt` ← `cli-inputs/O109/directory/deps/words/Value.bnt`<br>`deps/words/package.bnt` ← `cli-inputs/O109/directory/deps/words/package.bnt`<br>`main.bnt` ← `cli-inputs/O109/move-before/main.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 受理、main は Unit、純粋。 |
| move | — | `.` / main.bnt を 0755 | `["package", "move", "main.bnt"]` | 終了 0、stderr 空。stdout に moved language, dependency Text from。package.bnt に // version と language・dependency を移し 0644、main の先頭 //! main と import・本体を残し 0755。 O109/move-before と同じ領域。。 |
| move-after | — | `.` / 標準 | `["check", "--report=json", "."]` | 受理。move-before と同じ Unit・純粋・既定上限。 O109/move の後と同じ領域。。 |
| rollback-new | `deps/words/Value.bnt` ← `cli-inputs/O109/directory/deps/words/Value.bnt`<br>`deps/words/package.bnt` ← `cli-inputs/O109/directory/deps/words/package.bnt`<br>`main.bnt` ← `cli-inputs/O109/move-before/main.bnt` | `.` / main.bnt を 0444 にし所有者として実行 | `["package", "move", "main.bnt"]` | 終了 2、E0126、main と package.bnt の内容または不在を保存する。 |
| rollback-existing | `deps/words/Value.bnt` ← `cli-inputs/O109/directory/deps/words/Value.bnt`<br>`deps/words/package.bnt` ← `cli-inputs/O109/directory/deps/words/package.bnt`<br>`main.bnt` ← `cli-inputs/O109/move-before/main.bnt`<br>`package.bnt` ← `cli-inputs/O109/rollback-existing/package.bnt` | `.` / main.bnt を 0444 にし所有者として実行 | `["package", "move", "main.bnt"]` | 終了 2、E0126、main と package.bnt の内容または不在を保存する。 |

### O110

固定。根拠は [scoped_diagnostics.rs](../../../../crates/benitoite/tests/cli_process/scoped_diagnostics.rs) の `path_base_warning_remains_when_run_observes_the_same_base`、[03-06-stdlib.md](../../../design/03-interop/03-06-stdlib.md) の `Scope`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| same | `main.bnt` ← `cli-inputs/O110/same/main.bnt` | `.` / 標準 | `["run", "--diagnostics=json", "."]` | 終了 0。stdout `<root>/data/in.txt\n`。 stderr は W0406 warning 一件、`main.bnt` の `"data/in.txt"`（[288,301)）。案内に `{cwd}/data/**`、pattern と target の別、root・cwd・home の出どころがあり、--root と --project-root がない。 main は Unit、Process.Environment と Console.Write。報告を要求しないため上限値は照合しない。 |
| other | `main.bnt` ← `cli-inputs/O110/same/main.bnt` | `nested` / 標準 | `["run", "--diagnostics=json", ".."]` | 終了 0。stdout `outside\n`。 stderr は W0406 warning 一件、`main.bnt` の `"data/in.txt"`（[288,301)）。案内に `{cwd}/data/**`、pattern と target の別、root・cwd・home の出どころがあり、--root と --project-root がない。 main は Unit、Process.Environment と Console.Write。報告を要求しないため上限値は照合しない。 |
| explicit-cwd | `main.bnt` ← `cli-inputs/O110/explicit-cwd/main.bnt` | `nested` / 標準 | `["run", "--diagnostics=json", ".."]` | 終了 0。stdout `<root>/nested/data/in.txt\n`、stderr 空。 main は Unit、Process.Environment と Console.Write。報告を要求しないため上限値は照合しない。 |

### O111

固定。根拠は [detail.md](detail.md) の `義務の対応`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 根拠の区分 | — | — | — | Q09c/Q10(A)/Q21 は採択済み。重複した実行は行わない。 |
| O104/implicit | — | — | — | [O104](#o104) の `implicit`。実行を重ねない。 |
| O104/explicit | — | — | — | [O104](#o104) の `explicit`。実行を重ねない。 |
| O104/shebang | — | — | — | [O104](#o104) の `shebang`。実行を重ねない。 |
| O104/project-bad-config | — | — | — | [O104](#o104) の `project-bad-config`。実行を重ねない。 |
| O101/documented-import | — | — | — | [O101](#o101) の `documented-import`。実行を重ねない。 |
| O101/unobserved-settings | — | — | — | [O101](#o101) の `unobserved-settings`。実行を重ねない。 |

### O112

固定。根拠は [detail.md](detail.md) の `義務の対応`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 根拠の区分 | — | — | — | 棚卸しの 52/9/2/1 は .02 で再確認する。CLI の実行数と区別する。 |
| O101 | — | — | — | [O101](#o101) の記録を参照する。 |
| O162 | — | — | — | [O162](#o162) の記録を参照する。 |

### O113

固定。根拠は [at_instantiation.rs](../../../../crates/benitoite/tests/scoped_calls/at_instantiation.rs) の `cases`、[at_instantiation_vm.rs](../../../../crates/benitoite/tests/scoped_calls/at_instantiation_vm.rs) の `check`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| caller-check | `main.bnt` ← `cli-inputs/O113/caller-check/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。添字と期待型はソースの型注釈に一致。main は Result[Unit, String]、Process.Environment。 |
| caller-run | `main.bnt` ← `cli-inputs/O113/caller-check/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 1（main の明示 Result.Error "ok\|static-index"、Stop ではない）。stdout 空、実行前報告あり。Process.Environment、型の範囲は各消費側で照合。 |
| parameters-check | `main.bnt` ← `cli-inputs/O113/parameters-check/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。添字と期待型はソースの型注釈に一致。main は Result[Unit, String]、Process.Environment。 |
| parameters-run | `main.bnt` ← `cli-inputs/O113/parameters-check/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 1（main の明示 Result.Error "ok\|static-index;static-index\|ok"、Stop ではない）。stdout 空、実行前報告あり。Process.Environment、型の範囲は各消費側で照合。 |
| closures-check | `main.bnt` ← `cli-inputs/O113/closures-check/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。添字と期待型はソースの型注釈に一致。main は Result[Unit, String]、Process.Environment。 |
| closures-run | `main.bnt` ← `cli-inputs/O113/closures-check/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 1（main の明示 Result.Error "static-index\|ok"、Stop ではない）。stdout 空、実行前報告あり。Process.Environment、型の範囲は各消費側で照合。 |
| resume-check | `main.bnt` ← `cli-inputs/O113/resume-check/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。添字と期待型はソースの型注釈に一致。main は Result[Unit, String]、Process.Environment。 |
| resume-run | `main.bnt` ← `cli-inputs/O113/resume-check/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 1（main の明示 Result.Error "before:ok\|before:static-index\|after:static-index\|after:ok"、Stop ではない）。stdout 空、実行前報告あり。Process.Environment、型の範囲は各消費側で照合。 |
| method-check | `main.bnt` ← `cli-inputs/O113/method-check/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。添字と期待型はソースの型注釈に一致。main は Result[Unit, String]、Process.Environment。 |
| method-run | `main.bnt` ← `cli-inputs/O113/method-check/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 1（main の明示 Result.Error "ok\|static-index"、Stop ではない）。stdout 空、実行前報告あり。Process.Environment、型の範囲は各消費側で照合。 |
| expected-result-check | `main.bnt` ← `cli-inputs/O113/expected-result-check/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。添字と期待型はソースの型注釈に一致。main は Result[Unit, String]、Process.Environment。 |
| expected-result-run | `main.bnt` ← `cli-inputs/O113/expected-result-check/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 1（main の明示 Result.Error "ok\|static-index"、Stop ではない）。stdout 空、実行前報告あり。Process.Environment、型の範囲は各消費側で照合。 |
| O114/refinement-o069-accepted | — | — | — | [O114](#o114) の `refinement-o069-accepted`。実行を重ねない。 |
| O114/refinement-o069-dependent | — | — | — | [O114](#o114) の `refinement-o069-dependent`。実行を重ねない。 |
| O114/refinement-o069-list-parameter | — | — | — | [O114](#o114) の `refinement-o069-list-parameter`。実行を重ねない。 |
| O114/refinement-o069-result | — | — | — | [O114](#o114) の `refinement-o069-result`。実行を重ねない。 |
| O114/refinement-o069-resume | — | — | — | [O114](#o114) の `refinement-o069-resume`。実行を重ねない。 |
| interpolation-accept | `main.bnt` ← `cli-inputs/O113/interpolation-accept/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。受理。エラーなし。 負例と同じ位置を使い、値の添字と宣言上限をそろえる。 |
| interpolation-reject | `main.bnt` ← `cli-inputs/O113/interpolation-reject/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0519`。主位置は `main.bnt` の `read(path: value, suffix: "")`（[369,398)）。 02-10「Internal representation of diagnostics」の E0519。呼び出しからの File.Read の範囲を同名の上限が覆わない。 |
| nested-accept | `main.bnt` ← `cli-inputs/O113/nested-accept/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。受理。エラーなし。 負例と同じ位置を使い、値の添字と宣言上限をそろえる。 |
| nested-reject | `main.bnt` ← `cli-inputs/O113/nested-reject/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0519`。主位置は `main.bnt` の `read(path: value, suffix: "")`（[382,411)）。 02-10「Internal representation of diagnostics」の E0519。呼び出しからの File.Read の範囲を同名の上限が覆わない。 |
| hole-accept | `main.bnt` ← `cli-inputs/O113/hole-accept/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。受理。エラーなし。 負例と同じ位置を使い、値の添字と宣言上限をそろえる。 |
| hole-reject | `main.bnt` ← `cli-inputs/O113/hole-reject/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0401`。主位置は `main.bnt` の `value`（[380,385)）。 01-06「Scoped opaque standard types」の不変の添字。引数の流れは 02-05「Generating refinement obligations」。 |
| indirect-accept | `main.bnt` ← `cli-inputs/O113/indirect-accept/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。受理。エラーなし。 負例と同じ位置を使い、値の添字と宣言上限をそろえる。 |
| indirect-reject | `main.bnt` ← `cli-inputs/O113/indirect-reject/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0401`。主位置は `main.bnt` の `value`（[401,406)）。 01-06「Scoped opaque standard types」の不変の添字。引数の流れは 02-05「Generating refinement obligations」。 |

### O114

固定。根拠は [refinement-o069-accepted.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-accepted.bnt)、[refinement-o069-accepted.exit](../../../../crates/benitoite/testdata/types/refinement-o069-accepted.exit)、[refinement-o069-data-contravariant.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-data-contravariant.bnt)、[refinement-o069-data-contravariant.exit](../../../../crates/benitoite/testdata/types/refinement-o069-data-contravariant.exit)、[refinement-o069-data-contravariant.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-data-contravariant.diag.json)、[refinement-o069-data-invariant.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-data-invariant.bnt)、[refinement-o069-data-invariant.exit](../../../../crates/benitoite/testdata/types/refinement-o069-data-invariant.exit)、[refinement-o069-data-invariant.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-data-invariant.diag.json)、[refinement-o069-dependent-three.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-dependent-three.bnt)、[refinement-o069-dependent-three.exit](../../../../crates/benitoite/testdata/types/refinement-o069-dependent-three.exit)、[refinement-o069-dependent-three.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-dependent-three.diag.json)、[refinement-o069-dependent.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-dependent.bnt)、[refinement-o069-dependent.exit](../../../../crates/benitoite/testdata/types/refinement-o069-dependent.exit)、[refinement-o069-dependent.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-dependent.diag.json)、[refinement-o069-fail-shrink.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-fail-shrink.bnt)、[refinement-o069-fail-shrink.exit](../../../../crates/benitoite/testdata/types/refinement-o069-fail-shrink.exit)、[refinement-o069-fail-shrink.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-fail-shrink.diag.json)、[refinement-o069-fail-type.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-fail-type.bnt)、[refinement-o069-fail-type.exit](../../../../crates/benitoite/testdata/types/refinement-o069-fail-type.exit)、[refinement-o069-fail-type.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-fail-type.diag.json)、[refinement-o069-list-parameter.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-list-parameter.bnt)、[refinement-o069-list-parameter.exit](../../../../crates/benitoite/testdata/types/refinement-o069-list-parameter.exit)、[refinement-o069-list-parameter.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-list-parameter.diag.json)、[refinement-o069-map-key.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-map-key.bnt)、[refinement-o069-map-key.exit](../../../../crates/benitoite/testdata/types/refinement-o069-map-key.exit)、[refinement-o069-map-key.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-map-key.diag.json)、[refinement-o069-names.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-names.bnt)、[refinement-o069-names.exit](../../../../crates/benitoite/testdata/types/refinement-o069-names.exit)、[refinement-o069-names.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-names.diag.json)、[refinement-o069-option-in-result.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-option-in-result.bnt)、[refinement-o069-option-in-result.exit](../../../../crates/benitoite/testdata/types/refinement-o069-option-in-result.exit)、[refinement-o069-option-in-result.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-option-in-result.diag.json)、[refinement-o069-parameter-of-parameter.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-parameter-of-parameter.bnt)、[refinement-o069-parameter-of-parameter.exit](../../../../crates/benitoite/testdata/types/refinement-o069-parameter-of-parameter.exit)、[refinement-o069-parameter-of-parameter.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-parameter-of-parameter.diag.json)、[refinement-o069-parameter.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-parameter.bnt)、[refinement-o069-parameter.exit](../../../../crates/benitoite/testdata/types/refinement-o069-parameter.exit)、[refinement-o069-parameter.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-parameter.diag.json)、[refinement-o069-reference.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-reference.bnt)、[refinement-o069-reference.exit](../../../../crates/benitoite/testdata/types/refinement-o069-reference.exit)、[refinement-o069-reference.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-reference.diag.json)、[refinement-o069-result.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-result.bnt)、[refinement-o069-result.exit](../../../../crates/benitoite/testdata/types/refinement-o069-result.exit)、[refinement-o069-result.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-result.diag.json)、[refinement-o069-resume.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-resume.bnt)、[refinement-o069-resume.exit](../../../../crates/benitoite/testdata/types/refinement-o069-resume.exit)、[refinement-o069-resume.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-resume.diag.json)、[refinement-o069-set.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-set.bnt)、[refinement-o069-set.exit](../../../../crates/benitoite/testdata/types/refinement-o069-set.exit)、[refinement-o069-set.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-set.diag.json)、[refinement-o069-standard-signature.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-standard-signature.bnt)、[refinement-o069-standard-signature.exit](../../../../crates/benitoite/testdata/types/refinement-o069-standard-signature.exit)、[refinement-o069-standard-signature.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-standard-signature.diag.json)、[results.md](../r60/r60.05/results.md) の `F3 の対照`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| refinement-o069-accepted | `refinement-o069-accepted.bnt` ← `crates/benitoite/testdata/types/refinement-o069-accepted.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-accepted.bnt"]` | 終了 0。共通の検査報告。 |
| refinement-o069-data-contravariant | `refinement-o069-data-contravariant.bnt` ← `crates/benitoite/testdata/types/refinement-o069-data-contravariant.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-data-contravariant.bnt"]` | 終了 2。共通の検査報告。`E0474`（error、refinement-o069-data-contravariant.bnt [250,251)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-data-invariant | `refinement-o069-data-invariant.bnt` ← `crates/benitoite/testdata/types/refinement-o069-data-invariant.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-data-invariant.bnt"]` | 終了 2。共通の検査報告。`E0401`（error、refinement-o069-data-invariant.bnt [245,246)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-dependent-three | `refinement-o069-dependent-three.bnt` ← `crates/benitoite/testdata/types/refinement-o069-dependent-three.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-dependent-three.bnt"]` | 終了 2。共通の検査報告。`E0474`（error、refinement-o069-dependent-three.bnt [470,471)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-dependent | `refinement-o069-dependent.bnt` ← `crates/benitoite/testdata/types/refinement-o069-dependent.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-dependent.bnt"]` | 終了 2。共通の検査報告。`E0474`（error、refinement-o069-dependent.bnt [225,226)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-fail-shrink | `refinement-o069-fail-shrink.bnt` ← `crates/benitoite/testdata/types/refinement-o069-fail-shrink.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-fail-shrink.bnt"]` | 終了 2。共通の検査報告。`E0501`（error、refinement-o069-fail-shrink.bnt [238,239)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-fail-type | `refinement-o069-fail-type.bnt` ← `crates/benitoite/testdata/types/refinement-o069-fail-type.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-fail-type.bnt"]` | 終了 2。共通の検査報告。`E0401`（error、refinement-o069-fail-type.bnt [303,304)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-list-parameter | `refinement-o069-list-parameter.bnt` ← `crates/benitoite/testdata/types/refinement-o069-list-parameter.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-list-parameter.bnt"]` | 終了 2。共通の検査報告。`E0474`（error、refinement-o069-list-parameter.bnt [155,158)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-map-key | `refinement-o069-map-key.bnt` ← `crates/benitoite/testdata/types/refinement-o069-map-key.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-map-key.bnt"]` | 終了 2。共通の検査報告。`E0401`（error、refinement-o069-map-key.bnt [156,157)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-names | `refinement-o069-names.bnt` ← `crates/benitoite/testdata/types/refinement-o069-names.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-names.bnt"]` | 終了 2。共通の検査報告。`E0454`（error、refinement-o069-names.bnt [173,174)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-option-in-result | `refinement-o069-option-in-result.bnt` ← `crates/benitoite/testdata/types/refinement-o069-option-in-result.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-option-in-result.bnt"]` | 終了 2。共通の検査報告。`E0474`（error、refinement-o069-option-in-result.bnt [220,221)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-parameter-of-parameter | `refinement-o069-parameter-of-parameter.bnt` ← `crates/benitoite/testdata/types/refinement-o069-parameter-of-parameter.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-parameter-of-parameter.bnt"]` | 終了 2。共通の検査報告。`E0474`（error、refinement-o069-parameter-of-parameter.bnt [221,222)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-parameter | `refinement-o069-parameter.bnt` ← `crates/benitoite/testdata/types/refinement-o069-parameter.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-parameter.bnt"]` | 終了 2。共通の検査報告。`E0474`（error、refinement-o069-parameter.bnt [184,185)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-reference | `refinement-o069-reference.bnt` ← `crates/benitoite/testdata/types/refinement-o069-reference.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-reference.bnt"]` | 終了 2。共通の検査報告。`E0401`（error、refinement-o069-reference.bnt [195,196)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-result | `refinement-o069-result.bnt` ← `crates/benitoite/testdata/types/refinement-o069-result.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-result.bnt"]` | 終了 2。共通の検査報告。`E0474`（error、refinement-o069-result.bnt [216,217)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-resume | `refinement-o069-resume.bnt` ← `crates/benitoite/testdata/types/refinement-o069-resume.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-resume.bnt"]` | 終了 2。共通の検査報告。`E0474`（error、refinement-o069-resume.bnt [146,147)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-set | `refinement-o069-set.bnt` ← `crates/benitoite/testdata/types/refinement-o069-set.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-set.bnt"]` | 終了 2。共通の検査報告。`E0401`（error、refinement-o069-set.bnt [140,141)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-standard-signature | `refinement-o069-standard-signature.bnt` ← `crates/benitoite/testdata/types/refinement-o069-standard-signature.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-standard-signature.bnt"]` | 終了 2。共通の検査報告。`E0474`（error、refinement-o069-standard-signature.bnt [148,149)）。診断本文と補助位置はゴールデンを参照する。 承認済み再固定（2026-12-02）：notes[3] は known facts: 1 that refer to call arguments or unnamed values（旧文の List.length([0, 1]) = 2 だけを除去）。ほかの全構造は維持し、[事前固定した診断全文](v10.08/cli-repin/tools/repin/diagnostic-expectations.json)で比較する。 |
| O140/01 | — | — | — | [O140](#o140) の `01`。実行を重ねない。 |
| O140/02 | — | — | — | [O140](#o140) の `02`。実行を重ねない。 |
| O140/03 | — | — | — | [O140](#o140) の `03`。実行を重ねない。 |
| O140/04 | — | — | — | [O140](#o140) の `04`。実行を重ねない。 |
| O140/05 | — | — | — | [O140](#o140) の `05`。実行を重ねない。 |
| O140/06 | — | — | — | [O140](#o140) の `06`。実行を重ねない。 |
| O140/07 | — | — | — | [O140](#o140) の `07`。実行を重ねない。 |
| O140/08 | — | — | — | [O140](#o140) の `08`。実行を重ねない。 |
| O140/09 | — | — | — | [O140](#o140) の `09`。実行を重ねない。 |
| O140/10 | — | — | — | [O140](#o140) の `10`。実行を重ねない。 |
| DET-L23/result_map_error_refined_success | — | — | — | [DET-L23](#det-l23) の `result_map_error_refined_success`。実行を重ねない。 |
| DET-L23/argument_map_error | — | — | — | [DET-L23](#det-l23) の `argument_map_error`。実行を重ねない。 |
| DET-L23/error_from_return_type | — | — | — | [DET-L23](#det-l23) の `error_from_return_type`。実行を重ねない。 |
| DET-L23/annotate_for_unresolved_target | — | — | — | [DET-L23](#det-l23) の `annotate_for_unresolved_target`。実行を重ねない。 |
| DET-L23/annotate_for_die | — | — | — | [DET-L23](#det-l23) の `annotate_for_die`。実行を重ねない。 |
| renamed-parameters | `main.bnt` ← `cli-inputs/O114/renamed-parameters/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0454`。主位置は `main.bnt` の `g`（[186,187)）。 原本は `refinement-o069-names.diag.json`。引数名の不一致を保つ。 |
| equivalent-constraints | `main.bnt` ← `cli-inputs/O114/equivalent-constraints/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0474`。主位置は `main.bnt` の `g`（[225,226)）。 原本は `refinement-o069-dependent.diag.json`。比較の向きを書き換え、名前付き引数の記述順を逆にしても、後の引数の反変位置で `v > a` を証明できない。条件の比較は 01-12「Refinement normal forms and constraint interpretation」、枝の事実は 02-05「Branch and matching facts」に従う。 |
| swapped-branches | `main.bnt` ← `cli-inputs/O114/swapped-branches/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0474`。主位置は `main.bnt` の `x`（[139,140)）。 O138/03 の二枝を補条件とともに入れ替えた。非正の枝には必要な正の条件がない。 |

### O115

固定。根拠は [cli_process.rs](../../../../crates/benitoite/tests/cli_process.rs) の `scoped_contracts_reach_reports_and_name_limits`、[02-10-diagnostics.md](../../../design/02-impl/02-10-diagnostics.md) の `Internal representation of diagnostics`、[06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の `Pre-execution effect bound checking / Preflight report / Non-executing inspection report for main`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| file-check | `main.bnt` ← `cli-inputs/O115/file-check/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。main は Unit。expanded は File.Write, Http.Connect。bounds は File.Write の /backup と /data の tree、Http.Connect の v4 CIDR 192.168.1.0/24・ポート 443..445。 aggregateEffects と main.effects は一致。 |
| file-test-check | `main.bnt` ← `cli-inputs/O115/file-check/main.bnt` | `.` / 標準 | `["test", "--check", "--report=json", "main.bnt"]` | 受理、verifies は Unit。expanded は File.Write, Http.Connect。bounds は File.Write の /backup と /data の tree、Http.Connect の v4 CIDR 192.168.1.0/24・ポート 443..445。 aggregateEffects と test の effects は同じ。 |
| file-check-text | `main.bnt` ← `cli-inputs/O115/file-check/main.bnt` | `.` / 標準 | `["check", "main.bnt"]` | 終了 0、stderr 空。stdout は空。 報告を指定しないため上限値は照合しない。 |
| file-run | `main.bnt` ← `cli-inputs/O115/file-check/main.bnt` | `.` / 標準 | `["run", "main.bnt"]` | 終了 0、stderr 空。stdout は空。 報告を指定しないため上限値は照合しない。 |
| file-test | `main.bnt` ← `cli-inputs/O115/file-check/main.bnt` | `.` / 標準 | `["test", "main.bnt"]` | 終了 0、stderr 空。成功 1 件。 報告を指定しないため上限値は照合しない。 |
| file-run-allow | `main.bnt` ← `cli-inputs/O115/file-check/main.bnt` | `.` / 標準 | `["run", "--diagnostics=json", "--allow-effects=File.Write,Http.Connect", "main.bnt"]` | 終了 0、stderr 空。実操作はない。 stdout 空。 |
| file-run-deny | `main.bnt` ← `cli-inputs/O115/file-check/main.bnt` | `.` / 標準 | `["run", "--diagnostics=json", "--allow-effects=Http.Connect", "main.bnt"]` | 終了 2、実行なし、E0512。notes[0] は effects not allowed: File.Write、secondary は 空でない。主位置は `main.bnt` の `main`（[170,174)）。 |
| file-test-allow | `main.bnt` ← `cli-inputs/O115/file-check/main.bnt` | `.` / 標準 | `["test", "--diagnostics=json", "--allow-effects=File.Write,Http.Connect", "main.bnt"]` | 終了 0、stderr 空。実操作はない。 成功 1 件。 |
| file-test-deny | `main.bnt` ← `cli-inputs/O115/file-check/main.bnt` | `.` / 標準 | `["test", "--diagnostics=json", "--allow-effects=Http.Connect", "main.bnt"]` | 終了 2、実行なし、E0512。notes[0] は effects not allowed: File.Write、secondary は 空でない。主位置は `main.bnt` の `verifies`（[213,221)）。 |
| function-check | `main.bnt` ← `cli-inputs/O115/function-check/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。main は Unit。expanded は File.Write, Http.Connect。bounds は File.Write の /backup と /data の tree、Http.Connect の v4 CIDR 192.168.1.0/24・ポート 443..445。 aggregateEffects と main.effects は一致。 |
| function-test-check | `main.bnt` ← `cli-inputs/O115/function-check/main.bnt` | `.` / 標準 | `["test", "--check", "--report=json", "main.bnt"]` | 受理、verifies は Unit。expanded は File.Write, Http.Connect。bounds は File.Write の /backup と /data の tree、Http.Connect の v4 CIDR 192.168.1.0/24・ポート 443..445。 aggregateEffects と test の effects は同じ。 |
| function-check-text | `main.bnt` ← `cli-inputs/O115/function-check/main.bnt` | `.` / 標準 | `["check", "main.bnt"]` | 終了 0、stderr 空。stdout は空。 報告を指定しないため上限値は照合しない。 |
| function-run | `main.bnt` ← `cli-inputs/O115/function-check/main.bnt` | `.` / 標準 | `["run", "main.bnt"]` | 終了 0、stderr 空。stdout は空。 報告を指定しないため上限値は照合しない。 |
| function-test | `main.bnt` ← `cli-inputs/O115/function-check/main.bnt` | `.` / 標準 | `["test", "main.bnt"]` | 終了 0、stderr 空。成功 1 件。 報告を指定しないため上限値は照合しない。 |
| function-run-allow | `main.bnt` ← `cli-inputs/O115/function-check/main.bnt` | `.` / 標準 | `["run", "--diagnostics=json", "--allow-effects=File.Write,Http.Connect", "main.bnt"]` | 終了 0、stderr 空。実操作はない。 stdout 空。 |
| function-run-deny | `main.bnt` ← `cli-inputs/O115/function-check/main.bnt` | `.` / 標準 | `["run", "--diagnostics=json", "--allow-effects=Http.Connect", "main.bnt"]` | 終了 2、実行なし、E0512。notes[0] は effects not allowed: File.Write、secondary は 空。主位置は `main.bnt` の `main`（[86,90)）。 |
| function-test-allow | `main.bnt` ← `cli-inputs/O115/function-check/main.bnt` | `.` / 標準 | `["test", "--diagnostics=json", "--allow-effects=File.Write,Http.Connect", "main.bnt"]` | 終了 0、stderr 空。実操作はない。 成功 1 件。 |
| function-test-deny | `main.bnt` ← `cli-inputs/O115/function-check/main.bnt` | `.` / 標準 | `["test", "--diagnostics=json", "--allow-effects=Http.Connect", "main.bnt"]` | 終了 2、実行なし、E0512。notes[0] は effects not allowed: File.Write、secondary は 空。主位置は `main.bnt` の `verifies`（[213,221)）。 |
| fixed-preflight | `main.bnt` ← `cli-inputs/O115/function-check/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "--allow-effects=File.Write,Http.Connect", "main.bnt"]` | 終了 0、stdout 空、stderr は実行前報告一行。expanded は File.Write, Http.Connect。bounds は File.Write の /backup と /data の tree、Http.Connect の v4 CIDR 192.168.1.0/24・ポート 443..445。 起点は実行用に固定される。 |
| doc-bounds | `Docs.bnt` ← `cli-inputs/O115/doc-bounds/Docs.bnt` | `.` / 標準 | `["test", "--doc", "--check", "--report=json", "Docs.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。受理。版 2、`executed:false`。例一件、`mode:test`、`status:ok`、`complete:true`。 `docExamples[0].effects` の `basis` は `declaredUpperBound`、`expanded` は `["File.Write"]`、`bounds` は `[{"name":"File.Write","scope":{"kind":"pathTree","path":"/data"}}]`。テスト一件と集約の効果も同じ。Target に上限欄なし。06-01「Non-executing inspection report for tests」と「Non-executing inspection report for main」の Effects の表に従う。 |

### O117

固定。根拠は [range-undetermined.bnt](../../../../crates/benitoite/testdata/types/range-undetermined.bnt)、[range-undetermined.exit](../../../../crates/benitoite/testdata/types/range-undetermined.exit)、[range-undetermined.diag.json](../../../../crates/benitoite/testdata/types/range-undetermined.diag.json)、[scope-effect-at-help.bnt](../../../../crates/benitoite/testdata/types/scope-effect-at-help.bnt)、[scope-effect-at-help.exit](../../../../crates/benitoite/testdata/types/scope-effect-at-help.exit)、[scope-effect-at-help.diag.json](../../../../crates/benitoite/testdata/types/scope-effect-at-help.diag.json)、[signatures.md](../r60/signatures.md) の `E0519 の人向け・機械向けの表示`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| range-undetermined | `range-undetermined.bnt` ← `crates/benitoite/testdata/types/range-undetermined.bnt` | `.` / 標準 | `["check", "--report=json", "range-undetermined.bnt"]` | 終了 2。共通の検査報告。`E0519`（error、range-undetermined.bnt [623,627)） `E0519`（error、range-undetermined.bnt [741,745)） `E0519`（error、range-undetermined.bnt [806,812)）。診断本文と補助位置はゴールデンを参照する。 JSON の data.scope.reason と範囲の形は当該 golden を参照。 |
| range-undetermined-text | `range-undetermined.bnt` ← `crates/benitoite/testdata/types/range-undetermined.bnt` | `.` / 標準 | `["check", "range-undetermined.bnt"]` | 終了 2、stdout 空。stderr に E0519、JSON と同じ主位置、元の字句を引用。surface preorder や先頭に点を付けた内部名は出さない。 |
| scope-effect-at-help | `scope-effect-at-help.bnt` ← `crates/benitoite/testdata/types/scope-effect-at-help.bnt` | `.` / 標準 | `["check", "--report=json", "scope-effect-at-help.bnt"]` | 終了 2。共通の検査報告。`E0519`（error、scope-effect-at-help.bnt [380,395)） `E0519`（error、scope-effect-at-help.bnt [731,739)）。診断本文と補助位置はゴールデンを参照する。 JSON の data.scope.reason と範囲の形は当該 golden を参照。 |
| scope-effect-at-help-text | `scope-effect-at-help.bnt` ← `crates/benitoite/testdata/types/scope-effect-at-help.bnt` | `.` / 標準 | `["check", "scope-effect-at-help.bnt"]` | 終了 2、stdout 空。stderr に E0519、JSON と同じ主位置、元の字句を引用。surface preorder や先頭に点を付けた内部名は出さない。 |

### O120

固定（V10.04 の後、取りまとめ、2026-11-30）。根拠は [06-09-packages.md](../../../design/06-tooling/06-09-packages.md) の `Settings file checking / Content hash` と「`benitoite package`」、[README.md](../README.md) の `2026-11-30 の設計者の決定・問い 1`、[units.md](units.md) の `V10.03 処理系の版・言語版・互換の登録`、[06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の `Version and supported format queries`、[checks.md](checks.md) の `候補の実 CLI・同梱物・配布`、[grammar.md](../../../../crates/benitoite/skill/references/grammar.md)、[diagnostics.md](../../../../crates/benitoite/skill/references/diagnostics.md)、[inspection.md](../../../../crates/benitoite/skill/references/inspection.md)、[06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の「`skill` command line (first release)」。

診断の本文と案内は、V10.03 で更新した [older-language.diag.json](../../../../crates/benitoite/testdata/packages/older-language.diag.json) と [newer-config.diag.json](../../../../crates/benitoite/testdata/packages/newer-config.diag.json) を根拠とする。比較するのは診断の `message`・`notes`・`helps` である。入力と主位置には下の表を使う。

- Skill 三章の本文は、V10.04 の処置を取り込んだ `3bf31444916bc7fb3b973c34206fcc971be65a61` のコミット済みファイルとバイト単位で一致することを期待する（候補の出力からは取らない。同じ版の作業末で `skill_generated` が生成の差なしを確かめた）。 `references/grammar.md` は 15662 バイト、SHA-256 `b7668c3212f609e77122b53b04d24c9ab3c59b0f0b51498a24782f6700e2cc90`。 `references/diagnostics.md` は 140137 バイト、SHA-256 `9a55392fc3d4498ffd15b5abee2a4e19aafb650723d9920f4500e4f4571ac67b`。 `references/inspection.md` は 26465 バイト、SHA-256 `d6cd40b4b1ce8ab0b4f51364e6de08ecc0f7a63567db94732ed2eb2f43c768d6`。V10.11 の集約の後は、コミットに依存する build と producer を集約後の候補で取り直す。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| language-0.0.13 | `main.bnt` ← `cli-inputs/O120/language-0.0.13/main.bnt`<br>`package.bnt` ← `cli-inputs/O120/language-0.0.13/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 拒否 E0908、`package.bnt` の `"0.0.13"`（[9,17)）。型・効果・上限は対象外（版の拒否）。V10.03 で更新。本文は `this file was written for Benitoite 0.0.13, and the language changed incompatibly in 0.0.14`。注記と修正案は `older-language.diag.json` の末尾にある 0.0.14 の項目をそれぞれ一件だけ示し、修正案の `edits` は空。 |
| language-0.0.14 | `main.bnt` ← `cli-inputs/O120/language-0.0.13/main.bnt`<br>`package.bnt` ← `cli-inputs/O120/language-0.0.14/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 受理。Unit、純粋。 |
| language-99.0.0 | `main.bnt` ← `cli-inputs/O120/language-0.0.13/main.bnt`<br>`package.bnt` ← `cli-inputs/O120/language-99.0.0/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 拒否 E0907、`package.bnt` の `"99.0.0"`（[9,17)）。型・効果・上限は対象外（版の拒否）。V10.03 で更新。本文は `this file needs Benitoite 99.0.0 or later, but this is Benitoite 0.0.14`。注記と修正案は空。 |
| language-0.0.4 | `main.bnt` ← `cli-inputs/O120/language-0.0.13/main.bnt`<br>`package.bnt` ← `cli-inputs/O120/language-0.0.4/package.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 拒否 E0908、`package.bnt` の `"0.0.4"`（[9,16)）。型・効果・上限は対象外（版の拒否）。V10.03 で更新。本文・注記・修正案は `older-language.diag.json` と一致し、本文は最初に該当する 0.0.5 を名指す。案内は 0.0.5 から 0.0.14 まで古い順に示す。 |
| version | — | `.` / 標準 | `["--version=json"]` | 終了 0、stdout は単一 JSON と LF、stderr 空。version 0.0.14、schemaVersion 1、kind version、name benitoite。build は候補 C の固定票と一致。V10.11 で集約した後は build と producer を取り直す。formats は CLI 06-01 の九鍵。型・効果・上限は対象外（版の照会）。 |
| version-text | — | `.` / 標準 | `["--version"]` | 終了 0、stdout の版は 0.0.14、続いて Unicode の版。stderr 空。型・効果・上限は対象外。 |
| skill-list | — | `.` / 標準 | `["skill", "list", "--format=json"]` | 終了 0、stdout 版 1 の skillList 一件、stderr 空。producer は --version=json の名前・版・build と一致。論理名は昇順で重複せず、日本語訳を含めない。型・効果・上限は対象外。 |
| skill-grammar | — | `.` / 標準 | `["skill", "show", "--format=json", "references/grammar.md"]` | 終了 0、stdout は skillDocument 版 1、stderr 空。name は引数、producer の版は 0.0.14、text は `crates/benitoite/skill/references/grammar.md` と同じ本文（15662 バイト、SHA-256 `b7668c3212f609e77122b53b04d24c9ab3c59b0f0b51498a24782f6700e2cc90`）で、一覧の同じ名前の項目と一致する。型・効果・上限は対象外。 |
| skill-diagnostics | — | `.` / 標準 | `["skill", "show", "--format=json", "references/diagnostics.md"]` | 終了 0、stdout は skillDocument 版 1、stderr 空。name は引数、producer の版は 0.0.14、text は `crates/benitoite/skill/references/diagnostics.md` と同じ本文（140137 バイト、SHA-256 `9a55392fc3d4498ffd15b5abee2a4e19aafb650723d9920f4500e4f4571ac67b`）で、一覧の同じ名前の項目と一致する。型・効果・上限は対象外。 |
| skill-inspection | — | `.` / 標準 | `["skill", "show", "--format=json", "references/inspection.md"]` | 終了 0、stdout は skillDocument 版 1、stderr 空。name は引数、producer の版は 0.0.14、text は `crates/benitoite/skill/references/inspection.md` と同じ本文（26465 バイト、SHA-256 `d6cd40b4b1ce8ab0b4f51364e6de08ecc0f7a63567db94732ed2eb2f43c768d6`）で、一覧の同じ名前の項目と一致する。型・効果・上限は対象外。 |

### O155

固定。根拠は [06-09-packages.md](../../../design/06-tooling/06-09-packages.md) の `Settings file checking / Content hash` と「`benitoite package`」、[benitoite.md](../../../reference/benitoite.md) の `21. Experimental: packages and external functions / Local dependencies`、[benitoite.md](../../../ja/reference/benitoite.md) の `第21節の依存例`、[merge.md](../d10/en/batches/merge.md) の `取りまとめの作業末の検査`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| project | `packages/textkit/package.bnt` ← `cli-inputs/O155/project/packages/textkit/package.bnt`<br>`packages/textkit/Slug.bnt` ← `cli-inputs/O155/project/packages/textkit/Slug.bnt`<br>`main.bnt` ← `cli-inputs/O155/project/main.bnt` | `.` / 標準 | `["run", "."]` | 終了 0、stdout `hello-packages\n`、stderr 空。Slug.slug は String -> String、main は Unit、Console.Write。報告なしのため上限値は比較しない。 |
| single | `packages/textkit/package.bnt` ← `cli-inputs/O155/project/packages/textkit/package.bnt`<br>`packages/textkit/Slug.bnt` ← `cli-inputs/O155/project/packages/textkit/Slug.bnt`<br>`main.bnt` ← `cli-inputs/O155/project/main.bnt`<br>`package.bnt` ← `cli-inputs/O155/single/package.bnt` | `.` / 標準 | `["run", "--diagnostics=json", "main.bnt"]` | 終了 2、stdout 空。E0932、`main.bnt` の `dependency`（[74,84)）。隣の package.bnt を読まず、型・効果・上限は対象外。 |

### O156

固定。根拠は [detail.md](detail.md) の `義務の対応`、[07-01-security-model.md](../../../design/07-quality/07-01-security-model.md) の `What each mechanism guarantees`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 根拠の区分 | — | — | — | σ に依存するのは静的な上限。実行時の対象の隔離や情報フロー制御は保証しない。 |
| O082/project-from-work | — | — | — | [O082](#o082) の `project-from-work`。実行を重ねない。 |
| O082/project-from-entry | — | — | — | [O082](#o082) の `project-from-entry`。実行を重ねない。 |
| O082/O110/same | — | — | — | [O082](#o082) の `O110/same`。実行を重ねない。 |
| O082/O110/other | — | — | — | [O082](#o082) の `O110/other`。実行を重ねない。 |
| O082/O110/explicit-cwd | — | — | — | [O082](#o082) の `O110/explicit-cwd`。実行を重ねない。 |
| O083/O082/project-from-work | — | — | — | [O083](#o083) の `O082/project-from-work`。実行を重ねない。 |
| O083/O082/project-from-entry | — | — | — | [O083](#o083) の `O082/project-from-entry`。実行を重ねない。 |
| O083/work-run | — | — | — | [O083](#o083) の `work-run`。実行を重ねない。 |
| O083/work | — | — | — | [O083](#o083) の `work`。実行を重ねない。 |
| O083/entry-run | — | — | — | [O083](#o083) の `entry-run`。実行を重ねない。 |
| O083/entry | — | — | — | [O083](#o083) の `entry`。実行を重ねない。 |
| O115/function-check | — | — | — | [O115](#o115) の `function-check`。実行を重ねない。 |
| O115/function-check-text | — | — | — | [O115](#o115) の `function-check-text`。実行を重ねない。 |
| O115/fixed-preflight | — | — | — | [O115](#o115) の `fixed-preflight`。実行を重ねない。 |

### O157

固定。根拠は [detail.md](detail.md) の `義務の対応`、[03-10-external-functions.md](../../../design/03-interop/03-10-external-functions.md) の `Matching / Type correspondence`。

候補 CLI では [O087](#o087) の `external-deep` と O086・O088 の対照を共用する。`external-deep` の期待は受理・エラー 0 件であり、O157 専用の入力や実行は増やさない。形式比較の外部除外は CLI の成功から推定せず、.09 で候補から取り直す。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 根拠の区分 | — | — | — | R50 の除外 0 は候補の結果ではない。.09 で比較対象を取り直す。 |
| O086 | — | — | — | [O086](#o086) の記録を参照する。 |
| O087/external-deep | — | — | — | [O087](#o087) の `external-deep`。受理・エラー 0 件。実行を重ねない。 |
| O088 | — | — | — | [O088](#o088) の記録を参照する。 |

### O162

固定。根拠は [cli_process.rs](../../../../crates/benitoite/tests/cli_process.rs) の `implicit_run_and_shebang_remain_single_file`、[06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の 「Specifying directories (first release)」「Execution omitting `run` and shebang (first release)」「Preflight report」、[cli_process.rs](../../../../crates/benitoite/tests/cli_process.rs) の `cli_keeps_file_and_directory_entry_forms`、[fmt_command.rs](../../../../crates/benitoite/tests/fmt_command.rs) の `directory_walk_formats_package_settings`、[06-09-packages.md](../../../design/06-tooling/06-09-packages.md) の `Settings file checking / Content hash` と「`benitoite package`」。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| file-ignores-config | `package.bnt` ← `cli-inputs/O162/file-ignores-config/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O162/file-ignores-config/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O162/file-ignores-config/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O162/file-ignores-config/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O162/file-ignores-config/scripts/main.bnt`<br>`scripts/package.bnt` ← `cli-inputs/O162/file-ignores-config/scripts/package.bnt` | `work` / 標準 | `["check", "--report=json", "../scripts/main.bnt"]` | 受理、診断なし。Local.bnt を読み、scripts/package.bnt は sources にない。 main は Unit、expanded は Console.Write と File.Read。 |
| directory-reads-config | `package.bnt` ← `cli-inputs/O162/file-ignores-config/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O162/file-ignores-config/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O162/file-ignores-config/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O162/file-ignores-config/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O162/file-ignores-config/scripts/main.bnt`<br>`scripts/package.bnt` ← `cli-inputs/O162/file-ignores-config/scripts/package.bnt` | `work` / 標準 | `["check", "--report=json", "../scripts"]` | 拒否 E0930、`scripts/package.bnt` の `"0"`（[17,20)）。型・効果は対象外（準備で停止）。 |
| file-with-dependency | `package.bnt` ← `cli-inputs/O162/file-ignores-config/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O162/file-ignores-config/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O162/file-ignores-config/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O162/file-ignores-config/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O162/file-with-dependency/scripts/main.bnt`<br>`scripts/dep/package.bnt` ← `cli-inputs/O162/file-with-dependency/scripts/dep/package.bnt`<br>`scripts/dep/Helper.bnt` ← `cli-inputs/O162/file-with-dependency/scripts/dep/Helper.bnt` | `work` / 標準 | `["check", "--report=json", "../scripts/main.bnt"]` | 拒否 E0932、`scripts/main.bnt` の `dependency`（[25,35)）。案内は project directory。型・効果は対象外（準備で停止）。 |
| directory-with-dependency | `package.bnt` ← `cli-inputs/O162/file-ignores-config/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O162/file-ignores-config/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O162/file-ignores-config/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O162/file-ignores-config/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O162/file-with-dependency/scripts/main.bnt`<br>`scripts/dep/package.bnt` ← `cli-inputs/O162/file-with-dependency/scripts/dep/package.bnt`<br>`scripts/dep/Helper.bnt` ← `cli-inputs/O162/file-with-dependency/scripts/dep/Helper.bnt` | `work` / 標準 | `["check", "--report=json", "../scripts"]` | 受理。Local と Dep.Helper を読む。entryForm は project、rootSource は projectRoot。 main は Unit、expanded は Console.Write と File.Read。 |
| fmt-needs-edit | `main.bnt` ← `cli-inputs/O162/fmt-needs-edit/main.bnt` | `.` / 標準 | `["fmt", "--check", "."]` | 終了 1、要整形。型・効果・上限は対象外（fmt）。 |
| fmt-package-syntax | `main.bnt` ← `cli-inputs/O162/fmt-package-syntax/main.bnt`<br>`package.bnt` ← `cli-inputs/O162/fmt-package-syntax/package.bnt` | `.` / 標準 | `["fmt", "--check", "."]` | 終了 2、E0201、`package.bnt` の `0`（[21,22)）。要整形の終了 1 とは別。型・効果・上限は対象外（fmt）。 |

### O163

固定。根拠は [cli_process.rs](../../../../crates/benitoite/tests/cli_process.rs) の `implicit_run_and_shebang_remain_single_file`、[06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の 「Specifying directories (first release)」「Execution omitting `run` and shebang (first release)」「Preflight report」。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| project | `package.bnt` ← `cli-inputs/O163/project/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O163/project/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O163/project/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O163/project/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O163/project/scripts/main.bnt`<br>`scripts/package.bnt` ← `cli-inputs/O163/project/scripts/package.bnt` | `scripts` / 標準 | `["run", "--preflight=json", "."]` | 終了 0、実行前報告一行。stdout `entry\n`。上限の出どころはすべて entryPackage、proof 4321、stack 2MiB、memory 4MiB、fuel 7、transfer 3MiB。 main は Unit、expanded は Console.Write と File.Read。 |
| single | `package.bnt` ← `cli-inputs/O163/project/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O163/project/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O163/project/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O163/project/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O163/project/scripts/main.bnt`<br>`scripts/package.bnt` ← `cli-inputs/O163/project/scripts/package.bnt` | `work` / 標準 | `["run", "--preflight=json", "../scripts/main.bnt"]` | 終了 0、実行前報告一行。stdout `work\n`、すべて default。rootSource は entryParent。 main は Unit、expanded は Console.Write と File.Read。 |
| cli | `package.bnt` ← `cli-inputs/O163/project/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O163/project/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O163/project/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O163/project/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O163/project/scripts/main.bnt`<br>`scripts/package.bnt` ← `cli-inputs/O163/project/scripts/package.bnt` | `scripts` / 標準 | `["run", "--preflight=json", "--proof-steps=25000", "--max-call-stack=512MiB", "--wasm-memory=64MiB", "--wasm-fuel=9", "--wasm-transfer=4MiB", "."]` | 終了 0、実行前報告一行。stdout `entry\n`、proof 25000、stack 512MiB、memory 64MiB、fuel 9、transfer 4MiB は commandLine。 main は Unit、expanded は Console.Write と File.Read。 |

### O164

固定。根拠は [cli_process.rs](../../../../crates/benitoite/tests/cli_process.rs) の `implicit_run_and_shebang_remain_single_file`、[06-01-cli.md](../../../design/06-tooling/06-01-cli.md) の 「Specifying directories (first release)」「Execution omitting `run` and shebang (first release)」「Preflight report」、[06-09-packages.md](../../../design/06-tooling/06-09-packages.md) の `Settings file checking / Content hash` と「`benitoite package`」。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| ancestor-future | `package.bnt` ← `cli-inputs/O164/ancestor-future/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O164/ancestor-future/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O164/ancestor-future/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O164/ancestor-future/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O164/ancestor-future/scripts/main.bnt` | `work` / 標準 | `["check", "--report=json", "../scripts"]` | 受理、診断なし。祖先の package.bnt は読まない。root=&lt;root&gt;/scripts、project・projectRoot。 main は Unit、expanded は Console.Write と File.Read。 |
| ancestor-invalid | `package.bnt` ← `cli-inputs/O164/ancestor-invalid/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O164/ancestor-future/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O164/ancestor-future/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O164/ancestor-future/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O164/ancestor-future/scripts/main.bnt` | `work` / 標準 | `["check", "--report=json", "../scripts"]` | 受理、診断なし。祖先の package.bnt は読まない。root=&lt;root&gt;/scripts、project・projectRoot。 main は Unit、expanded は Console.Write と File.Read。 |
| implicit--root | `package.bnt` ← `cli-inputs/O164/ancestor-invalid/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O164/ancestor-future/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O164/ancestor-future/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O164/ancestor-future/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O164/ancestor-future/scripts/main.bnt` | `work` / 標準 | `["--root=.", "../scripts/main.bnt"]` | 終了 2、stdout 空、stderr `error: unknown option `--root=.`\nrun `benitoite --help` for usage\n`。ソース位置・型・効果・上限は対象外（使用法の拒否）。 |
| run--root | `package.bnt` ← `cli-inputs/O164/ancestor-invalid/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O164/ancestor-future/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O164/ancestor-future/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O164/ancestor-future/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O164/ancestor-future/scripts/main.bnt` | `work` / 標準 | `["run", "--root=.", "../scripts/main.bnt"]` | 終了 2、stdout 空、stderr `error: unknown option `--root=.`\nrun `benitoite --help` for usage\n`。ソース位置・型・効果・上限は対象外（使用法の拒否）。 |
| implicit--project-root | `package.bnt` ← `cli-inputs/O164/ancestor-invalid/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O164/ancestor-future/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O164/ancestor-future/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O164/ancestor-future/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O164/ancestor-future/scripts/main.bnt` | `work` / 標準 | `["--project-root=.", "../scripts/main.bnt"]` | 終了 2、stdout 空、stderr `error: unknown option `--project-root=.`\nrun `benitoite --help` for usage\n`。ソース位置・型・効果・上限は対象外（使用法の拒否）。 |
| run--project-root | `package.bnt` ← `cli-inputs/O164/ancestor-invalid/package.bnt`<br>`scripts/Local.bnt` ← `cli-inputs/O164/ancestor-future/scripts/Local.bnt`<br>`scripts/input.txt` ← `cli-inputs/O164/ancestor-future/scripts/input.txt`<br>`work/input.txt` ← `cli-inputs/O164/ancestor-future/work/input.txt`<br>`scripts/main.bnt` ← `cli-inputs/O164/ancestor-future/scripts/main.bnt` | `work` / 標準 | `["run", "--project-root=.", "../scripts/main.bnt"]` | 終了 2、stdout 空、stderr `error: unknown option `--project-root=.`\nrun `benitoite --help` for usage\n`。ソース位置・型・効果・上限は対象外（使用法の拒否）。 |

### O165

固定。根拠は [scoped_calls_tests.rs](../../../../crates/benitoite/src/typeck/scoped_calls_tests.rs) の `different_bases_are_not_identified_even_when_equal`、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| same | `main.bnt` ← `cli-inputs/O165/same/main.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 受理。sample の潜在効果はソースの範囲、main は Unit、純粋。 |
| different | `main.bnt` ← `cli-inputs/O165/different/main.bnt` | `.` / 標準 | `["check", "--report=json", "."]` | 拒否 E0519、`main.bnt` の `action()`（[160,168)）。値が同じでも起点間の被覆を成立させない。 |

### O166

固定。根拠は [scope-legacy-at-help.bnt](../../../../crates/benitoite/testdata/types/scope-legacy-at-help.bnt)、[scope-legacy-at-help.exit](../../../../crates/benitoite/testdata/types/scope-legacy-at-help.exit)、[scope-legacy-at-help.diag.json](../../../../crates/benitoite/testdata/types/scope-legacy-at-help.diag.json)、[scope-legacy-at-index.bnt](../../../../crates/benitoite/testdata/types/scope-legacy-at-index.bnt)、[scope-legacy-at-index.exit](../../../../crates/benitoite/testdata/types/scope-legacy-at-index.exit)、[scope-legacy-at-index.diag.json](../../../../crates/benitoite/testdata/types/scope-legacy-at-index.diag.json)、[scoped_calls.rs](../../../../crates/benitoite/tests/scoped_calls.rs) の `legacy_api_never_returns_at / legacy_relative_dynamic_input_is_invalid_target`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| scope-legacy-at-help | `scope-legacy-at-help.bnt` ← `crates/benitoite/testdata/types/scope-legacy-at-help.bnt` | `.` / 標準 | `["check", "--report=json", "scope-legacy-at-help.bnt"]` | 終了 2。共通の検査報告。`E0459`（error、scope-legacy-at-help.bnt [264,273)） `E0459`（error、scope-legacy-at-help.bnt [342,358)） `E0460`（error、scope-legacy-at-help.bnt [447,455)） `E0459`（error、scope-legacy-at-help.bnt [626,639)） `E0459`（error、scope-legacy-at-help.bnt [703,712)） `E0462`（error、scope-legacy-at-help.bnt [794,804)）。診断本文と補助位置はゴールデンを参照する。 |
| scope-legacy-at-index | `scope-legacy-at-index.bnt` ← `crates/benitoite/testdata/types/scope-legacy-at-index.bnt` | `.` / 標準 | `["check", "--report=json", "scope-legacy-at-index.bnt"]` | 終了 2。共通の検査報告。`E0520`（error、scope-legacy-at-index.bnt [293,310)） `E0520`（error、scope-legacy-at-index.bnt [445,462)）。診断本文と補助位置はゴールデンを参照する。 |
| legacy-runtime | `main.bnt` ← `cli-inputs/O166/legacy-runtime/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout 空。旧 InvalidPattern / InvalidTarget / OutsideScope なら対応する assert を通過し、At なら失敗する。main は Result[Unit, String]、純粋。 |
| legacy-dynamic-0 | `main.bnt` ← `cli-inputs/O166/legacy-dynamic-0/main.bnt`<br>`data/a` ← `cli-inputs/O166/legacy-dynamic-0/data/a` | `.` / HOME=&lt;root&gt;/data | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout 空。main は Result[Unit, String]、純粋。絶対パスの対照は成功値から同じ絶対形を読む。 |
| legacy-dynamic-1 | `main.bnt` ← `cli-inputs/O166/legacy-dynamic-1/main.bnt`<br>`data/a` ← `cli-inputs/O166/legacy-dynamic-0/data/a` | `.` / HOME=&lt;root&gt;/data | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout 空。main は Result[Unit, String]、純粋。旧 API は相対/home 形に旧 InvalidTarget と元の入力を返す。 |
| legacy-dynamic-2 | `main.bnt` ← `cli-inputs/O166/legacy-dynamic-2/main.bnt`<br>`data/a` ← `cli-inputs/O166/legacy-dynamic-0/data/a` | `.` / HOME=&lt;root&gt;/data | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout 空。main は Result[Unit, String]、純粋。旧 API は相対/home 形に旧 InvalidTarget と元の入力を返す。 |
| legacy-dynamic-3 | `main.bnt` ← `cli-inputs/O166/legacy-dynamic-3/main.bnt`<br>`data/a` ← `cli-inputs/O166/legacy-dynamic-0/data/a` | `.` / HOME=&lt;root&gt;/data | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout 空。main は Result[Unit, String]、純粋。旧 API は相対/home 形に旧 InvalidTarget と元の入力を返す。 |
| legacy-dynamic-4 | `main.bnt` ← `cli-inputs/O166/legacy-dynamic-4/main.bnt`<br>`data/a` ← `cli-inputs/O166/legacy-dynamic-0/data/a` | `.` / HOME=&lt;root&gt;/data | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout 空。main は Result[Unit, String]、純粋。旧 API は相対/home 形に旧 InvalidTarget と元の入力を返す。 |
| legacy-dynamic-5 | `main.bnt` ← `cli-inputs/O166/legacy-dynamic-5/main.bnt`<br>`data/a` ← `cli-inputs/O166/legacy-dynamic-0/data/a` | `.` / HOME=&lt;root&gt;/data | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout 空。main は Result[Unit, String]、純粋。旧 API は相対/home 形に旧 InvalidTarget と元の入力を返す。 |
| O097/resolved | — | — | — | [O097](#o097) の `resolved`。実行を重ねない。 |

## 否定の制限

先頭エラーの符号と位置の出どころを分ける。流れの位置には「型と契約」と同じ規則を使い、述語そのものが許されない場合は [01-12「Refinement normal forms and constraint interpretation」](../../../design/01-spec/01-12-core-calculus.md#refinement-normal-forms-and-constraint-interpretation) と該当するゴールデンを引く。Rust の原本が符号だけを確かめる場合、既存の診断の組み立てから同じ入力の位置まで確定できるときは、その箇所を別に示す。

2026-11-30 の設計者の決定（コミット `2c6d7e66e` の改造の `README.md`）に従い、言語に書く形がない制限では、禁じた形を書いた箇所そのものを主位置とする構文・名前解決・制約検査の拒否を、その制限の拒否に数える。ほかの箇所の誤りが先に出た結果は採らない。入力は禁じた形以外に誤りのない最小の形とし、先頭エラーの符号と主位置のバイト範囲を候補の実行前に固定する。

### O167

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `o167_inference_restrictions_and_their_contrasts`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Surface checking and acceptance with refinements`、[02-05-typechecker.md](../../../design/02-impl/02-05-typechecker.md) の `Diagnostic codes for refinement checking`、[checks.md](checks.md) の `否定の制限（各 DET の別行を参照）`。

[DET-L14](#det-l14) の `dynamic-set-in-type` は、型に動的な集合を直接書いた箇所の拒否を確かめる。その実行は DET-L14 で一度だけ記録する。

07 は [refinement-width-implicit-rejected.diag.json](../../../../crates/benitoite/testdata/types/refinement-width-implicit-rejected.diag.json) を使う。入力は末尾の改行の有無だけが異なる。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 01 (division in a refinement is rejected) | `main.bnt` ← `cli-inputs/O167/01/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0469`。主位置は `main.bnt` の `1 div v`（[26,33)）。 |
| 02 (linear arithmetic is accepted) | `main.bnt` ← `cli-inputs/O167/02/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 03 (a reference cell is not observable) | `main.bnt` ← `cli-inputs/O167/03/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0469`。主位置は `main.bnt` の `r`（[72,73)）。 [02-05「Diagnostic codes for refinement checking」](../../../design/02-impl/02-05-typechecker.md#diagnostic-codes-for-refinement-checking) の比較の規則に従い、観測できない被演算子を指す。 実装の読み取り（[typeck/refine_lower.rs](../../../../crates/benitoite/src/typeck/refine_lower.rs) の `lower_comparison` が観測できない左辺を指す）。 |
| 04 (an integer value is observable) | `main.bnt` ← `cli-inputs/O167/04/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 05 (a function value is not observable) | `main.bnt` ← `cli-inputs/O167/05/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0469`。主位置は `main.bnt` の `Shape.isCircle(f)`（[89,106)）。 [02-05「Diagnostic codes for refinement checking」](../../../design/02-impl/02-05-typechecker.md#diagnostic-codes-for-refinement-checking) の構成子の判定の規則に従い、受け手の型が合わない呼び出し全体を指す。 実装の読み取り（[typeck/refine_lower.rs](../../../../crates/benitoite/src/typeck/refine_lower.rs) の `lower_predicate_call` が受け手の型の不一致で判定の呼び出し全体を指す）。 |
| 06 (a data tester is accepted) | `main.bnt` ← `cli-inputs/O167/06/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 07 (an implicit width conversion is rejected) | `main.bnt` ← `cli-inputs/O167/07/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0401`。主位置は `main.bnt` の `v < a`（[39,44)）。 |
| 08 (the same width is accepted) | `main.bnt` ← `cli-inputs/O167/08/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 09 (a later parameter is not referable) | `main.bnt` ← `cli-inputs/O167/09/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0342`。主位置は `main.bnt` の `m`（[31,32)）。 |
| 10 (an earlier parameter is referable) | `main.bnt` ← `cli-inputs/O167/10/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 11 (the result may refer to all arguments) | `main.bnt` ← `cli-inputs/O167/11/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 12 (an unprovable refinement is rejected without a dynamic check) | `main.bnt` ← `cli-inputs/O167/12/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `x`（[120,121)）。 |
| 13 (a provable refinement is accepted) | `main.bnt` ← `cli-inputs/O167/13/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 14 (a join of different refinements falls to the base type) | `main.bnt` ← `cli-inputs/O167/14/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0474`。主位置は `main.bnt` の `x`（[158,159)）。 |
| 15 (a join of the same refinement keeps it) | `main.bnt` ← `cli-inputs/O167/15/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 16 (an invariant type argument is rejected) | `main.bnt` ← `cli-inputs/O167/16/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0401`。主位置は `main.bnt` の `r`（[85,86)）。 |
| 17 (a covariant type argument is accepted) | `main.bnt` ← `cli-inputs/O167/17/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 18 (function parameter names must match) | `main.bnt` ← `cli-inputs/O167/18/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0454`。主位置は `main.bnt` の `g`（[94,95)）。 |
| 19 (the same parameter names are accepted) | `main.bnt` ← `cli-inputs/O167/19/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 20 (exhausted proof steps do not accept) | `main.bnt` ← `cli-inputs/O167/20/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0475`。主位置は `main.bnt` の `x`（[69,70)）。 |
| 21 (the same step limit accepts a proved value) | `main.bnt` ← `cli-inputs/O167/21/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 22 (a user predicate parameter is rejected) | `main.bnt` ← `cli-inputs/O167/22/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0469`。主位置は `main.bnt` の `p(v)`（[64,68)）。 |
| 23 (a closed builtin measure is accepted) | `main.bnt` ← `cli-inputs/O167/23/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 24 (a comparison chain is rejected by the syntax) | `main.bnt` ← `cli-inputs/O167/24/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0202`。主位置は `main.bnt` の `<`（[29,30)）。 |
| 25 (separate comparisons with and are accepted) | `main.bnt` ← `cli-inputs/O167/25/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 26 (a user function is not a measure) | `main.bnt` ← `cli-inputs/O167/26/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0469`。主位置は `main.bnt` の `myLength(v)`（[121,132)）。 |
| 27 (a standard measure is accepted) | `main.bnt` ← `cli-inputs/O167/27/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |
| 28 (a nested measure is rejected) | `main.bnt` ← `cli-inputs/O167/28/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。Rust 原本の先頭エラーは `E0470`。主位置は `main.bnt` の `String.byteLength("a")`（[38,60)）。 |
| 29 (a field chain inside a measure is accepted) | `main.bnt` ← `cli-inputs/O167/29/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。型はソースの引数・結果・束縛と消費側の注釈、主関数の効果はソースの宣言で照合する。 |

### DET-L01

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`、[refinement-div-product-rejected.bnt](../../../../crates/benitoite/testdata/types/refinement-div-product-rejected.bnt)、[refinement-div-product-rejected.exit](../../../../crates/benitoite/testdata/types/refinement-div-product-rejected.exit)、[refinement-div-product-rejected.diag.json](../../../../crates/benitoite/testdata/types/refinement-div-product-rejected.diag.json)。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O167/01 | — | — | — | [O167](#o167) の `01`。実行を重ねない。 |
| O167/02 | — | — | — | [O167](#o167) の `02`。実行を重ねない。 |
| O144/01 | — | — | — | [O144](#o144) の `01`。実行を重ねない。 |
| refinement-div-product-rejected | `refinement-div-product-rejected.bnt` ← `crates/benitoite/testdata/types/refinement-div-product-rejected.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-div-product-rejected.bnt"]` | 終了 2。共通の検査報告。`E0469`（error、refinement-div-product-rejected.bnt [32,39)） `E0469`（error、refinement-div-product-rejected.bnt [136,141)）。診断本文と補助位置はゴールデンを参照する。 |

### DET-L02

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O167/03 | — | — | — | [O167](#o167) の `03`。実行を重ねない。 |
| O167/04 | — | — | — | [O167](#o167) の `04`。実行を重ねない。 |
| O167/05 | — | — | — | [O167](#o167) の `05`。実行を重ねない。 |
| O167/06 | — | — | — | [O167](#o167) の `06`。実行を重ねない。 |
| io | `main.bnt` ← `cli-inputs/DET-L02/io/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。エラーは `E0469` の一件。主位置は `main.bnt` の `Random.boolean()`（[69,85)）。[IO.Random の宣言](../../../../crates/benitoite/src/prelude/stdlib/IO/Random.bnt)では `Random.Generate` の操作であり Boolean を返すが、01-12 の閉じた述語にない。 [既存の任意呼び出しのゴールデン](../../../../crates/benitoite/testdata/types/refinement-unknown-function-rejected.diag.json)と同様に、呼び出し全体を指す。 |
| resource | `main.bnt` ← `cli-inputs/DET-L02/resource/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。エラーは `E0469` の一件。主位置は `main.bnt` の `readSucceeded(reader: reader)`（[225,254)）。`readSucceeded` は [IO.File の `readLine`](../../../../crates/benitoite/src/prelude/stdlib/IO/File.bnt) の成否を [`Result.isOk`](../../../../crates/benitoite/src/prelude/stdlib/Result.bnt) で Boolean にし、その本体には `File.Read` を宣言する。拒否するのは、この利用者定義の関数を篩の述語に直接書いた呼び出しである。[DET-L07](#det-l07) が引く O167/26 と同じ規則による。資源を読み取る `File.readLine` 自体は補助関数の本体にあり、その直接呼び出しの拒否はこの例では確かめない。 |

### DET-L03

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O124/refinement-width-implicit-accepted | — | — | — | [O124](#o124) の `refinement-width-implicit-accepted`。実行を重ねない。 |
| O124/refinement-width-implicit-rejected | — | — | — | [O124](#o124) の `refinement-width-implicit-rejected`。実行を重ねない。 |
| O167/07 | — | — | — | [O167](#o167) の `07`。実行を重ねない。 |
| O167/08 | — | — | — | [O167](#o167) の `08`。実行を重ねない。 |

### DET-L04

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O128/01 | — | — | — | [O128](#o128) の `01`。実行を重ねない。 |
| O128/02 | — | — | — | [O128](#o128) の `02`。実行を重ねない。 |

### DET-L05

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`、[01-04-types-basic.md](../../../design/01-spec/01-04-types-basic.md) の `Decimal (first release)`、[refine_check.rs](../../../../crates/benitoite/src/typeck/tests/refine_check.rs) の `decimal add has no relation`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O129/01 | — | — | — | [O129](#o129) の `01`。実行を重ねない。 |
| O129/02 | — | — | — | [O129](#o129) の `02`。実行を重ねない。 |
| decimal-add | `main.bnt` ← `cli-inputs/DET-L05/decimal-add/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否 E0474、`main.bnt` の `x + 1.0m`（[69,77)）。丸め前の等式・近似を、正常値の厳密な約束にしない。 |

### DET-L06

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`、[refinement-det-l06-later-parameter.bnt](../../../../crates/benitoite/testdata/names/refinement-det-l06-later-parameter.bnt)、[refinement-det-l06-later-parameter.exit](../../../../crates/benitoite/testdata/names/refinement-det-l06-later-parameter.exit)、[refinement-det-l06-later-parameter.diag.json](../../../../crates/benitoite/testdata/names/refinement-det-l06-later-parameter.diag.json)。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| refinement-det-l06-later-parameter | `refinement-det-l06-later-parameter.bnt` ← `crates/benitoite/testdata/names/refinement-det-l06-later-parameter.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-det-l06-later-parameter.bnt"]` | 終了 2。共通の検査報告。`E0342`（error、refinement-det-l06-later-parameter.bnt [31,32)）。診断本文と補助位置はゴールデンを参照する。 |
| O167/10 | — | — | — | [O167](#o167) の `10`。実行を重ねない。 |
| O167/11 | — | — | — | [O167](#o167) の `11`。実行を重ねない。 |

### DET-L07

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`、[refinement-unknown-function-rejected.bnt](../../../../crates/benitoite/testdata/types/refinement-unknown-function-rejected.bnt)、[refinement-unknown-function-rejected.exit](../../../../crates/benitoite/testdata/types/refinement-unknown-function-rejected.exit)、[refinement-unknown-function-rejected.diag.json](../../../../crates/benitoite/testdata/types/refinement-unknown-function-rejected.diag.json)。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O167/26 | — | — | — | [O167](#o167) の `26`。実行を重ねない。 |
| O167/27 | — | — | — | [O167](#o167) の `27`。実行を重ねない。 |
| refinement-unknown-function-rejected | `refinement-unknown-function-rejected.bnt` ← `crates/benitoite/testdata/types/refinement-unknown-function-rejected.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-unknown-function-rejected.bnt"]` | 終了 2。共通の検査報告。`E0469`（error、refinement-unknown-function-rejected.bnt [26,45)）。診断本文と補助位置はゴールデンを参照する。 |

### DET-L08

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`、[00-01-goals.md](../../../design/00-overview/00-01-goals.md) の `Scope of guarantees`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O088/resource | — | — | — | [O088](#o088) の `resource`。実行を重ねない。 |
| O088/resource-check | — | — | — | [O088](#o088) の `resource-check`。実行を重ねない。 |

### DET-L09

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O167/12 | — | — | — | [O167](#o167) の `12`。実行を重ねない。 |
| O167/13 | — | — | — | [O167](#o167) の `13`。実行を重ねない。 |
| blocked-before-run | `main.bnt` ← `cli-inputs/DET-L09/blocked-before-run/main.bnt` | `.` / 標準 | `["run", "--diagnostics=json", "main.bnt"]` | 終了 2、stdout 空、E0474。引数の所属の位置は `main.bnt` の `x`（[120,121)）。 |

### DET-L10

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O167/14 | — | — | — | [O167](#o167) の `14`。実行を重ねない。 |
| O167/15 | — | — | — | [O167](#o167) の `15`。実行を重ねない。 |

### DET-L11

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`、[refinement-o069-data-invariant.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-data-invariant.bnt)、[refinement-o069-data-invariant.exit](../../../../crates/benitoite/testdata/types/refinement-o069-data-invariant.exit)、[refinement-o069-data-invariant.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-data-invariant.diag.json)、[refinement-o069-data-contravariant.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-data-contravariant.bnt)、[refinement-o069-data-contravariant.exit](../../../../crates/benitoite/testdata/types/refinement-o069-data-contravariant.exit)、[refinement-o069-data-contravariant.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-data-contravariant.diag.json)、[refinement-o069-accepted.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-accepted.bnt)、[refinement-o069-accepted.exit](../../../../crates/benitoite/testdata/types/refinement-o069-accepted.exit)。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O133/02 | — | — | — | [O133](#o133) の `02`。実行を重ねない。 |
| O140/01 | — | — | — | [O140](#o140) の `01`。実行を重ねない。 |
| O140/02 | — | — | — | [O140](#o140) の `02`。実行を重ねない。 |
| refinement-o069-data-invariant | `refinement-o069-data-invariant.bnt` ← `crates/benitoite/testdata/types/refinement-o069-data-invariant.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-data-invariant.bnt"]` | 終了 2。共通の検査報告。`E0401`（error、refinement-o069-data-invariant.bnt [245,246)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-data-contravariant | `refinement-o069-data-contravariant.bnt` ← `crates/benitoite/testdata/types/refinement-o069-data-contravariant.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-data-contravariant.bnt"]` | 終了 2。共通の検査報告。`E0474`（error、refinement-o069-data-contravariant.bnt [250,251)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-accepted | `refinement-o069-accepted.bnt` ← `crates/benitoite/testdata/types/refinement-o069-accepted.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-accepted.bnt"]` | 終了 0。共通の検査報告。 |

### DET-L12

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`、[refinement-o069-reference.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-reference.bnt)、[refinement-o069-reference.exit](../../../../crates/benitoite/testdata/types/refinement-o069-reference.exit)、[refinement-o069-reference.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-reference.diag.json)、[refinement-o069-map-key.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-map-key.bnt)、[refinement-o069-map-key.exit](../../../../crates/benitoite/testdata/types/refinement-o069-map-key.exit)、[refinement-o069-map-key.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-map-key.diag.json)、[refinement-o069-set.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-set.bnt)、[refinement-o069-set.exit](../../../../crates/benitoite/testdata/types/refinement-o069-set.exit)、[refinement-o069-set.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-set.diag.json)、[refinement-o069-fail-type.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-fail-type.bnt)、[refinement-o069-fail-type.exit](../../../../crates/benitoite/testdata/types/refinement-o069-fail-type.exit)、[refinement-o069-fail-type.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-fail-type.diag.json)、[refinement-o069-accepted.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-accepted.bnt)、[refinement-o069-accepted.exit](../../../../crates/benitoite/testdata/types/refinement-o069-accepted.exit)。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| refinement-o069-reference | `refinement-o069-reference.bnt` ← `crates/benitoite/testdata/types/refinement-o069-reference.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-reference.bnt"]` | 終了 2。共通の検査報告。`E0401`（error、refinement-o069-reference.bnt [195,196)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-map-key | `refinement-o069-map-key.bnt` ← `crates/benitoite/testdata/types/refinement-o069-map-key.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-map-key.bnt"]` | 終了 2。共通の検査報告。`E0401`（error、refinement-o069-map-key.bnt [156,157)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-set | `refinement-o069-set.bnt` ← `crates/benitoite/testdata/types/refinement-o069-set.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-set.bnt"]` | 終了 2。共通の検査報告。`E0401`（error、refinement-o069-set.bnt [140,141)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-fail-type | `refinement-o069-fail-type.bnt` ← `crates/benitoite/testdata/types/refinement-o069-fail-type.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-fail-type.bnt"]` | 終了 2。共通の検査報告。`E0401`（error、refinement-o069-fail-type.bnt [303,304)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-accepted | `refinement-o069-accepted.bnt` ← `crates/benitoite/testdata/types/refinement-o069-accepted.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-accepted.bnt"]` | 終了 0。共通の検査報告。 |

### DET-L13

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`、[refinement-o069-names.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-names.bnt)、[refinement-o069-names.exit](../../../../crates/benitoite/testdata/types/refinement-o069-names.exit)、[refinement-o069-names.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-names.diag.json)、[refine_check.rs](../../../../crates/benitoite/src/typeck/tests/refine_check.rs) の `function_positions_follow_f3`。

[RV-V10.04 の D1](../reviews/RV-V10.04.md#実行しないと分からない点机上の反例と確認の依頼) のパイプと部分適用も固定判定に含める。両例とも、一引数の関数を求める `List.map` の `f` に二引数の `g` を渡す。[02-10「Internal representation of diagnostics」](../../../design/02-impl/02-10-diagnostics.md#internal-representation-of-diagnostics) の E0402 の規則に従い、主位置は渡す式 `g` とする。V10.08 では各行について実際の先頭エラーの符号と主位置の字面・UTF-8 バイト範囲を記録し、固定期待と照合する。実測で期待を上書きしない。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O167/18 | — | — | — | [O167](#o167) の `18`。実行を重ねない。 |
| O167/19 | — | — | — | [O167](#o167) の `19`。実行を重ねない。 |
| refinement-o069-names | `refinement-o069-names.bnt` ← `crates/benitoite/testdata/types/refinement-o069-names.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-names.bnt"]` | 終了 2。共通の検査報告。`E0454`（error、refinement-o069-names.bnt [173,174)）。診断本文と補助位置はゴールデンを参照する。 |
| different-arity | `main.bnt` ← `cli-inputs/DET-L13/different-arity/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0402`。主位置は `main.bnt` の `g`（[185,186)）。 [R60.05「受理の変化」](../r60/r60.05/results.md#4-受理の変化) の 14 が符号の根拠である。[02-10「Internal representation of diagnostics」](../../../design/02-impl/02-10-diagnostics.md#internal-representation-of-diagnostics) の規則では、期待する関数型と引数個数が違う関数値を与えた式を指す。 実装の読み取り（[typeck/solve.rs](../../../../crates/benitoite/src/typeck/solve.rs) の `flow_inner` の引数個数の比較と `render_failure` の `primary(r.span)`）により、関数値を渡す式を主位置とする。 |
| pipe-callback-arity | `main.bnt` ← `cli-inputs/DET-L13/pipe-callback-arity/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。先頭エラーは `E0402`。主位置は `main.bnt` の `g`（[163,164)）。パイプの右辺で `f: g` を渡す。 |
| partial-callback-arity | `main.bnt` ← `cli-inputs/DET-L13/partial-callback-arity/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。先頭エラーは `E0402`。主位置は `main.bnt` の `g`（[178,179)）。第 1 引数を穴にした部分適用で `f: g` を渡す。 |

### DET-L14

C1 の型検査用 CLI コピーには `Benitoite.Unofficial.Scope` と `Benitoite.Unofficial.IO.File` の import を加える。`Scope.PathIn` と `File.readTextIn` を明示的に解決し、下表の固定した `check --report=json` では診断 0・終了 0 を要求する。元の `refinement-syntax-s8-range-parameter-accepted` は `fmt-check` 用の構文入力として保持し、変更しない。追加した import を取り除いた CLI コピーの本文・宣言・main は元の CLI コピーと同じである。[事前固定の根拠](v10.08/c1-ticket/README.md)を参照する。

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`、[refinement-syntax-det-l14-range-keyword-on-data-rejected.bnt](../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l14-range-keyword-on-data-rejected.bnt)、[refinement-syntax-det-l14-range-keyword-on-data-rejected.exit](../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l14-range-keyword-on-data-rejected.exit)、[refinement-syntax-det-l14-range-keyword-on-data-rejected.diag.json](../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l14-range-keyword-on-data-rejected.diag.json)、[refinement-syntax-det-l14-range-keyword-rejected.bnt](../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l14-range-keyword-rejected.bnt)、[refinement-syntax-det-l14-range-keyword-rejected.exit](../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l14-range-keyword-rejected.exit)、[refinement-syntax-det-l14-range-keyword-rejected.diag.json](../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l14-range-keyword-rejected.diag.json)、[refinement-syntax-s8-range-parameter-accepted.bnt](../../../../crates/benitoite/testdata/syntax/refinement-syntax-s8-range-parameter-accepted.bnt)、[refinement-syntax-s8-range-parameter-accepted.exit](../../../../crates/benitoite/testdata/syntax/refinement-syntax-s8-range-parameter-accepted.exit)。

動的な集合は `targets: Set[String]` として受け取る。その値を `Scope.PathIn` の角括弧内に直接書くと、[01-02「Full first-release grammar」](../../../design/01-spec/01-02-syntax.md#full-first-release-grammar) と [02-03「Type parsing」](../../../design/02-impl/02-03-frontend.md#type-parsing) の分岐では、最初の字句が小文字の名前なので型引数の並びとして読む。小文字の値名は型を始められないため、名前解決に進む前の構文解析で `targets` を拒否する。[02-10「Diagnostic codes」](../../../design/02-impl/02-10-diagnostics.md#diagnostic-codes) の構文エラーに当たり、型を始められない字句が E0201 の主位置になる。同じ位置の `targets` を `"/data/**"` に置き換えれば、ほかを変えずに正しい宣言になる。既存の宣言位置の二つの拒否と種類付き範囲の受理も維持する。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| refinement-syntax-det-l14-range-keyword-on-data-rejected | `refinement-syntax-det-l14-range-keyword-on-data-rejected.bnt` ← `crates/benitoite/testdata/syntax/refinement-syntax-det-l14-range-keyword-on-data-rejected.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-syntax-det-l14-range-keyword-on-data-rejected.bnt"]` | 終了 2。共通の検査報告。`E0425`（error、refinement-syntax-det-l14-range-keyword-on-data-rejected.bnt [12,16)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-syntax-det-l14-range-keyword-rejected | `refinement-syntax-det-l14-range-keyword-rejected.bnt` ← `crates/benitoite/testdata/syntax/refinement-syntax-det-l14-range-keyword-rejected.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-syntax-det-l14-range-keyword-rejected.bnt"]` | 終了 2。共通の検査報告。`E0222`（error、refinement-syntax-det-l14-range-keyword-rejected.bnt [14,18)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-syntax-s8-range-parameter-accepted | `refinement-syntax-s8-range-parameter-accepted.bnt` ← `cli-inputs/DET-L14/refinement-syntax-s8-range-parameter-accepted/refinement-syntax-s8-range-parameter-accepted.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-syntax-s8-range-parameter-accepted.bnt"]` | 終了 0。共通の検査報告。 |
| dynamic-set-in-type | `main.bnt` ← `cli-inputs/DET-L14/dynamic-set-in-type/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。構文解析で拒否。先頭エラーは `E0201`。主位置は `main.bnt` の `targets`（[94,101)）。 |

### DET-L15

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O165/same | — | — | — | [O165](#o165) の `same`。実行を重ねない。 |
| O165/different | — | — | — | [O165](#o165) の `different`。実行を重ねない。 |
| O144/02 | — | — | — | [O144](#o144) の `02`。実行を重ねない。 |
| O144/04 | — | — | — | [O144](#o144) の `04`。実行を重ねない。 |
| path | `main.bnt` ← `cli-inputs/DET-L15/path/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0474`。主位置は `main.bnt` の `text`（[166,170)）。 長さだけでは絶対パスの字句的な所属を証明しない。03-06「Scope」。主位置は戻す式。 |
| url | `main.bnt` ← `cli-inputs/DET-L15/url/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0401`。主位置は `main.bnt` の `"https://" + text`（[148,165)）。 連結しても String であり HTTP の検査済み型にならない。01-06「Scoped opaque standard types」。主位置は戻す式。 |
| cidr | `main.bnt` ← `cli-inputs/DET-L15/cidr/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0474`。主位置は `main.bnt` の `text`（[172,176)）。 長さだけでは CIDR への所属を証明しない。03-06「Scope」。主位置は戻す式。 |

### DET-L16

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O167/20 | — | — | — | [O167](#o167) の `20`。実行を重ねない。 |
| O167/21 | — | — | — | [O167](#o167) の `21`。実行を重ねない。 |
| O161/refinement-e0475-steps-exhausted | — | — | — | [O161](#o161) の `refinement-e0475-steps-exhausted`。実行を重ねない。 |
| O161/refinement-e0475-steps-exhausted-details | — | — | — | [O161](#o161) の `refinement-e0475-steps-exhausted-details`。実行を重ねない。 |

### DET-L17

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O161/refinement-e0481-coefficient-representation | — | — | — | [O161](#o161) の `refinement-e0481-coefficient-representation`。実行を重ねない。 |
| O161/refinement-e0481-coefficient-representation-details | — | — | — | [O161](#o161) の `refinement-e0481-coefficient-representation-details`。実行を重ねない。 |
| O161/refinement-e0475-steps-exhausted | — | — | — | [O161](#o161) の `refinement-e0475-steps-exhausted`。実行を重ねない。 |
| O161/refinement-e0475-steps-exhausted-details | — | — | — | [O161](#o161) の `refinement-e0475-steps-exhausted-details`。実行を重ねない。 |
| O152/plain | — | — | — | [O152](#o152) の `plain`。実行を重ねない。 |
| O152/steps | — | — | — | [O152](#o152) の `steps`。実行を重ねない。 |
| O152/representation | — | — | — | [O152](#o152) の `representation`。実行を重ねない。 |

### DET-L18

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O167/22 | — | — | — | [O167](#o167) の `22`。実行を重ねない。 |
| O167/23 | — | — | — | [O167](#o167) の `23`。実行を重ねない。 |
| forall-predicate | `main.bnt` ← `cli-inputs/DET-L18/forall-predicate/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0469`。主位置は `main.bnt` の `forall(values: self, predicate: lambda(value: Integer) -> Boolean return 0 < value end lambda)`（[196,290)）。 01-12「Refinement normal forms and constraint interpretation」。言語には量化専用の構文がないため、通常の式で List 上の全称量化を表す利用者定義の `forall` を篩に書き、その呼び出し自体の拒否を量化の制限の対照とする。拒否の規則は [DET-L07](#det-l07) が引く O167/26 と同じである。[既存の `String.isEmpty` の負例](../../../../crates/benitoite/testdata/types/refinement-unknown-function-rejected.diag.json)と同じく呼び出し全体が主位置。 |

### DET-L19

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`、[refinement-alias-type-argument-capture.bnt](../../../../crates/benitoite/testdata/types/refinement-alias-type-argument-capture.bnt)、[refinement-alias-type-argument-capture.exit](../../../../crates/benitoite/testdata/types/refinement-alias-type-argument-capture.exit)、[refinement-alias-type-argument-capture.diag.json](../../../../crates/benitoite/testdata/types/refinement-alias-type-argument-capture.diag.json)、[refinement-alias-value-args-missing.bnt](../../../../crates/benitoite/testdata/types/refinement-alias-value-args-missing.bnt)、[refinement-alias-value-args-missing.exit](../../../../crates/benitoite/testdata/types/refinement-alias-value-args-missing.exit)、[refinement-alias-value-args-missing.diag.json](../../../../crates/benitoite/testdata/types/refinement-alias-value-args-missing.diag.json)。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| refinement-alias-type-argument-capture | `refinement-alias-type-argument-capture.bnt` ← `crates/benitoite/testdata/types/refinement-alias-type-argument-capture.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-alias-type-argument-capture.bnt"]` | 終了 2。共通の検査報告。`E0471`（error、refinement-alias-type-argument-capture.bnt [162,167)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-alias-value-args-missing | `refinement-alias-value-args-missing.bnt` ← `crates/benitoite/testdata/types/refinement-alias-value-args-missing.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-alias-value-args-missing.bnt"]` | 終了 2。共通の検査報告。`E0402`（error、refinement-alias-value-args-missing.bnt [116,123)） `E0402`（error、refinement-alias-value-args-missing.bnt [219,226)） `E0416`（error、refinement-alias-value-args-missing.bnt [227,230)）。診断本文と補助位置はゴールデンを参照する。 |
| O142/asserts | — | — | — | [O142](#o142) の `asserts`。実行を重ねない。 |

### DET-L20

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`、[03-06-stdlib.md](../../../design/03-interop/03-06-stdlib.md) の `NonEmptyList / Standard type classes (first release)`。

[元の問い L20](../study/questions-full.md) のとおり、Show や順序による比較で値を利用できることと、Semigroup や Monoid の結果が篩に閉じることを別に照合する。根拠は [02-05「Resolving type class constraints」](../../../design/02-impl/02-05-typechecker.md#resolving-type-class-constraints)。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O142/asserts | — | — | — | [O142](#o142) の `asserts`。実行を重ねない。 |
| show | `main.bnt` ← `cli-inputs/DET-L20/show/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `[3, 4]\n`、stderr 実行前報告。shown の非空の別名と Trait.Show の委譲を照合、main は Unit、Console.Write。 |
| monoid-empty | `main.bnt` ← `cli-inputs/DET-L20/monoid-empty/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0474`。主位置は `main.bnt` の `Trait.Monoid.empty()`（[129,149)）。 02-05「Resolving type class constraints」。`List` の辞書を選ぶため、結果の型は `List[Integer]`。非空の結果を要求する位置の義務を証明できない。 |
| semigroup-combine | `main.bnt` ← `cli-inputs/DET-L20/semigroup-combine/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0474`。主位置は `main.bnt` の `Trait.Semigroup.combine(x: xs, y: ys)`（[207,244)）。 02-05「Resolving type class constraints」。`List` の辞書を選ぶため、結果の型は `List[Integer]`。非空の結果を要求する位置の義務を証明できない。 |

### DET-L21

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `range_integer_boundaries_and_error_show_are_preserved`、[results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| range_integer_boundaries_and_error_show_are_preserved | `main.bnt` ← `cli-inputs/DET-L21/range_integer_boundaries_and_error_show_are_preserved/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `"1,9,1\n1,9,9\nInvalidBounds(9, 1)\nOutOfRange(1, 9, 0)\nOutOfRange(1, 9, 10)\n"`。実行前報告の宣言効果は Console.Write、main は Result[Unit, String]。 |

### DET-L22

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`、[refinement-syntax-det-l22-comparison-chain-rejected.bnt](../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l22-comparison-chain-rejected.bnt)、[refinement-syntax-det-l22-comparison-chain-rejected.exit](../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l22-comparison-chain-rejected.exit)、[refinement-syntax-det-l22-comparison-chain-rejected.diag.json](../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l22-comparison-chain-rejected.diag.json)、[refinement-syntax-det-l22-interval-shorthand-rejected.bnt](../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l22-interval-shorthand-rejected.bnt)、[refinement-syntax-det-l22-interval-shorthand-rejected.exit](../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l22-interval-shorthand-rejected.exit)、[refinement-syntax-det-l22-interval-shorthand-rejected.diag.json](../../../../crates/benitoite/testdata/syntax/refinement-syntax-det-l22-interval-shorthand-rejected.diag.json)。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| refinement-syntax-det-l22-comparison-chain-rejected | `refinement-syntax-det-l22-comparison-chain-rejected.bnt` ← `cli-inputs/DET-L22/refinement-syntax-det-l22-comparison-chain-rejected/refinement-syntax-det-l22-comparison-chain-rejected.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-syntax-det-l22-comparison-chain-rejected.bnt"]` | 終了 2。共通の検査報告。`E0202`（error、refinement-syntax-det-l22-comparison-chain-rejected.bnt [52,53)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-syntax-det-l22-interval-shorthand-rejected | `refinement-syntax-det-l22-interval-shorthand-rejected.bnt` ← `cli-inputs/DET-L22/refinement-syntax-det-l22-interval-shorthand-rejected/refinement-syntax-det-l22-interval-shorthand-rejected.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-syntax-det-l22-interval-shorthand-rejected.bnt"]` | 終了 2。共通の検査報告。`E0201`（error、refinement-syntax-det-l22-interval-shorthand-rejected.bnt [48,50)）。診断本文と補助位置はゴールデンを参照する。 |
| O167/25 | — | — | — | [O167](#o167) の `25`。実行を重ねない。 |

### DET-L23

固定。根拠は [refine_check.rs](../../../../crates/benitoite/src/typeck/tests/refine_check.rs) の `try_expected_types_follow_o068`、[results.md](../r10b/r10b.25/results.md) の `31 行の独立期待`、[results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`。

Rust 原本は E0407 と型注釈の案内を確かめる。主位置の出どころは各行に示す。V10.08 では拒否の二例の実測を下表の観測欄に従って記録する。不一致があれば理由を調べ、実測で固定期待を上書きしない。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 | V10.08 の観測 |
|---|---|---|---|---|---|
| result_map_error_refined_success | `main.bnt` ← `cli-inputs/DET-L23/result_map_error_refined_success/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。注釈の成功型を保ち、誤り型はソースの期待型どおり。main は Unit、純粋。 | — |
| argument_map_error | `main.bnt` ← `cli-inputs/DET-L23/argument_map_error/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。注釈の成功型を保ち、誤り型はソースの期待型どおり。main は Unit、純粋。 | — |
| error_from_return_type | `main.bnt` ← `cli-inputs/DET-L23/error_from_return_type/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。注釈の成功型を保ち、誤り型はソースの期待型どおり。main は Unit、純粋。 | — |
| annotate_for_unresolved_target | `main.bnt` ← `cli-inputs/DET-L23/annotate_for_unresolved_target/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。先頭エラーは E0407。案内は `add a type annotation`。主位置は `main.bnt` の `try x`（[71,76)）。 [02-05「Constraint solving」](../../../design/02-impl/02-05-typechecker.md#constraint-solving) と [02-10「Internal representation of diagnostics」](../../../design/02-impl/02-10-diagnostics.md#internal-representation-of-diagnostics) の対象型が未確定のときの規則に従い、`try` 式全体を指す。 実装の読み取り（[typeck/effects/mod.rs](../../../../crates/benitoite/src/typeck/effects/mod.rs) の `try_expr` が式全体の位置を記録し、[typeck/effects/special.rs](../../../../crates/benitoite/src/typeck/effects/special.rs) がその位置で対象の型の確定を求め、[typeck/solve.rs](../../../../crates/benitoite/src/typeck/solve.rs) が未確定の対象型をその位置で報告する）。 | D2。対象型の未確定で、最初の符号が E0407 か E0440 など別の符号かを記録する。主位置の字面と UTF-8 バイト範囲を `try x` の固定期待と照合する。 |
| annotate_for_die | `main.bnt` ← `cli-inputs/DET-L23/annotate_for_die/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否。先頭エラーは E0407。案内は `add a type annotation`。主位置は `main.bnt` の `or die`（[107,113)）。 [02-05「Constraint solving」](../../../design/02-impl/02-05-typechecker.md#constraint-solving) と [02-10「Internal representation of diagnostics」](../../../design/02-impl/02-10-diagnostics.md#internal-representation-of-diagnostics) の `Show` 辞書を決められないときの規則に従い、`or die` を指す。 実装の読み取り（[typeck/effects/special.rs](../../../../crates/benitoite/src/typeck/effects/special.rs) が `TryConstraintAction::Die` の処置の位置を `Show` の制約へ渡し、[typeck/traits/solve.rs](../../../../crates/benitoite/src/typeck/traits/solve.rs) が未確定の誤り型をその位置で報告する）。 | D2。対象が Result と分かるが誤り型が未確定の経路で、先頭エラーの符号と主位置の字面・UTF-8 バイト範囲を記録し、`or die` の固定期待と照合する。 |

### DET-L24

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`、[refine_check.rs](../../../../crates/benitoite/src/typeck/tests/refine_check.rs) の `impossible_arm_is_still_checked`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| unreachable-name | `main.bnt` ← `cli-inputs/DET-L24/unreachable-name/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否 E0301、`main.bnt` の `missing`（[99,106)）。網羅性の E0601/E0602 は加えない。 |

### DET-L25

固定。根拠は [refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `refinement_check_runs`、[refinement_domains.rs](../../../../crates/benitoite/tests/refinement_domains.rs) の `refinement_check_value_evaluated_once`、[results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| refinement_check_runs | `main.bnt` ← `cli-inputs/DET-L25/refinement_check_runs/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `""`。実行前報告の宣言効果は Console.Write、main は Result[Unit, String]。 |
| refinement_check_value_evaluated_once | `main.bnt` ← `cli-inputs/DET-L25/refinement_check_value_evaluated_once/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `"value\nvalue\n"`。実行前報告の宣言効果は Console.Write、main は Result[Unit, String]。 |

### DET-L26

固定。根拠は [property_library.rs](../../../../crates/benitoite/tests/property_library.rs) の `bounded_generators_meet_their_refinements`、[property_library.rs](../../../../crates/benitoite/tests/property_library.rs) の `refine_shrinker_skips_failing_candidates`、[results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| bounded_generators_meet_their_refinements | `main.bnt` ← `cli-inputs/DET-L26/bounded_generators_meet_their_refinements/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout 空、実行時診断なし。ソース内の各判定を通る。main は Result[Unit, String]、expanded は空。 |
| refine_shrinker_skips_failing_candidates | `main.bnt` ← `cli-inputs/DET-L26/refine_shrinker_skips_failing_candidates/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout 空、実行時診断なし。ソース内の各判定を通る。main は Result[Unit, String]、expanded は空。 |

### DET-L27

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`、[refinement-o069-dependent.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-dependent.bnt)、[refinement-o069-dependent.exit](../../../../crates/benitoite/testdata/types/refinement-o069-dependent.exit)、[refinement-o069-dependent.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-dependent.diag.json)、[refinement-o069-result.bnt](../../../../crates/benitoite/testdata/types/refinement-o069-result.bnt)、[refinement-o069-result.exit](../../../../crates/benitoite/testdata/types/refinement-o069-result.exit)、[refinement-o069-result.diag.json](../../../../crates/benitoite/testdata/types/refinement-o069-result.diag.json)、[refinement-alias-type-argument-capture.bnt](../../../../crates/benitoite/testdata/types/refinement-alias-type-argument-capture.bnt)、[refinement-alias-type-argument-capture.exit](../../../../crates/benitoite/testdata/types/refinement-alias-type-argument-capture.exit)、[refinement-alias-type-argument-capture.diag.json](../../../../crates/benitoite/testdata/types/refinement-alias-type-argument-capture.diag.json)、[refinement-annotation-invisible-name.bnt](../../../../crates/benitoite/testdata/names/refinement-annotation-invisible-name.bnt)、[refinement-annotation-invisible-name.exit](../../../../crates/benitoite/testdata/names/refinement-annotation-invisible-name.exit)、[refinement-annotation-invisible-name.diag.json](../../../../crates/benitoite/testdata/names/refinement-annotation-invisible-name.diag.json)。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| refinement-o069-dependent | `refinement-o069-dependent.bnt` ← `crates/benitoite/testdata/types/refinement-o069-dependent.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-dependent.bnt"]` | 終了 2。共通の検査報告。`E0474`（error、refinement-o069-dependent.bnt [225,226)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-o069-result | `refinement-o069-result.bnt` ← `crates/benitoite/testdata/types/refinement-o069-result.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-o069-result.bnt"]` | 終了 2。共通の検査報告。`E0474`（error、refinement-o069-result.bnt [216,217)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-alias-type-argument-capture | `refinement-alias-type-argument-capture.bnt` ← `crates/benitoite/testdata/types/refinement-alias-type-argument-capture.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-alias-type-argument-capture.bnt"]` | 終了 2。共通の検査報告。`E0471`（error、refinement-alias-type-argument-capture.bnt [162,167)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-annotation-invisible-name | `refinement-annotation-invisible-name.bnt` ← `crates/benitoite/testdata/names/refinement-annotation-invisible-name.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-annotation-invisible-name.bnt"]` | 終了 2。共通の検査報告。`E0301`（error、refinement-annotation-invisible-name.bnt [60,67)）。診断本文と補助位置はゴールデンを参照する。 |

### DET-L28

CLI 対象外。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`、[Cargo.toml](../../../../crates/benitoite/Cargo.toml) の `features`、[README.md](../README.md) の `2026-11-30 の設計者の決定・問い 2`。

[V10.02 の組込み向けの構成](units.md#v1002-テスト監査候補-cli-の期待の固定) に従い、機能一覧に対象モジュールを除外できる構成がないため、未確認として記録する。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| 組込み向けの構成 | — | — | — | CLI 対象外。除外の構成なし。O081 とともに未確認として記録し、成功に数えない。 |

### DET-L29

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O166/scope-legacy-at-help | — | — | — | [O166](#o166) の `scope-legacy-at-help`。実行を重ねない。 |
| O166/scope-legacy-at-index | — | — | — | [O166](#o166) の `scope-legacy-at-index`。実行を重ねない。 |
| O166/legacy-runtime | — | — | — | [O166](#o166) の `legacy-runtime`。実行を重ねない。 |
| O166/legacy-dynamic-0 | — | — | — | [O166](#o166) の `legacy-dynamic-0`。実行を重ねない。 |
| O166/legacy-dynamic-1 | — | — | — | [O166](#o166) の `legacy-dynamic-1`。実行を重ねない。 |
| O166/legacy-dynamic-2 | — | — | — | [O166](#o166) の `legacy-dynamic-2`。実行を重ねない。 |
| O166/legacy-dynamic-3 | — | — | — | [O166](#o166) の `legacy-dynamic-3`。実行を重ねない。 |
| O166/legacy-dynamic-4 | — | — | — | [O166](#o166) の `legacy-dynamic-4`。実行を重ねない。 |
| O166/legacy-dynamic-5 | — | — | — | [O166](#o166) の `legacy-dynamic-5`。実行を重ねない。 |
| O166/O097/resolved | — | — | — | [O166](#o166) の `O097/resolved`。実行を重ねない。 |
| DET-L21/range_integer_boundaries_and_error_show_are_preserved | — | — | — | [DET-L21](#det-l21) の `range_integer_boundaries_and_error_show_are_preserved`。実行を重ねない。 |

### DET-L30

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O099/w0405-effect-report | — | — | — | [O099](#o099) の `w0405-effect-report`。実行を重ねない。 |
| O099/w0405-effect-lines | — | — | — | [O099](#o099) の `w0405-effect-lines`。実行を重ねない。 |
| O099/w0405-effect-denied-report | — | — | — | [O099](#o099) の `w0405-effect-denied-report`。実行を重ねない。 |
| O099/w0405-effect-denied-lines | — | — | — | [O099](#o099) の `w0405-effect-denied-lines`。実行を重ねない。 |

### DET-L31

固定。根拠は [results.md](../r10b/r10b.37/results.md) の `DET-L の全 31 行の扱い`、[01-12-core-calculus.md](../../../design/01-spec/01-12-core-calculus.md) の `Refinement normal forms and constraint interpretation / Surface checking and acceptance with refinements`、[refinement-nested-measure-rejected.bnt](../../../../crates/benitoite/testdata/types/refinement-nested-measure-rejected.bnt)、[refinement-nested-measure-rejected.exit](../../../../crates/benitoite/testdata/types/refinement-nested-measure-rejected.exit)、[refinement-nested-measure-rejected.diag.json](../../../../crates/benitoite/testdata/types/refinement-nested-measure-rejected.diag.json)、[refinement-nested-measure-accepted.bnt](../../../../crates/benitoite/testdata/types/refinement-nested-measure-accepted.bnt)、[refinement-nested-measure-accepted.exit](../../../../crates/benitoite/testdata/types/refinement-nested-measure-accepted.exit)。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| refinement-nested-measure-rejected | `refinement-nested-measure-rejected.bnt` ← `crates/benitoite/testdata/types/refinement-nested-measure-rejected.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-nested-measure-rejected.bnt"]` | 終了 2。共通の検査報告。`E0470`（error、refinement-nested-measure-rejected.bnt [38,60)）。診断本文と補助位置はゴールデンを参照する。 |
| refinement-nested-measure-accepted | `refinement-nested-measure-accepted.bnt` ← `crates/benitoite/testdata/types/refinement-nested-measure-accepted.bnt` | `.` / 標準 | `["check", "--report=json", "refinement-nested-measure-accepted.bnt"]` | 終了 0。共通の検査報告。 |
| O167/29 | — | — | — | [O167](#o167) の `29`。実行を重ねない。 |

### O168

固定。根拠は [checks.md](checks.md) の `否定の制限・DET-R01〜R26`、[checks.md](checks.md) の `否定の制限（各 DET の別行を参照）`。

実行時の一覧を直接書いた箇所の拒否は [DET-R14](#det-r14) の `runtime-list-in-effect` を引く。承認済みの起点指定と DET-R12・R15 の対照も、それぞれの節で一度だけ記録する。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| DET-R01/O164/ancestor-future | — | — | — | [DET-R01](#det-r01) の `O164/ancestor-future`。実行を重ねない。 |
| DET-R01/O164/ancestor-invalid | — | — | — | [DET-R01](#det-r01) の `O164/ancestor-invalid`。実行を重ねない。 |

### DET-R01

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O164/ancestor-future | — | — | — | [O164](#o164) の `ancestor-future`。実行を重ねない。 |
| O164/ancestor-invalid | — | — | — | [O164](#o164) の `ancestor-invalid`。実行を重ねない。 |

### DET-R02

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O093/parent-pattern | — | — | — | [O093](#o093) の `parent-pattern`。実行を重ねない。 |

### DET-R03

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O093/dot-stem | — | — | — | [O093](#o093) の `dot-stem`。実行を重ねない。 |
| O093/dot-prefix | — | — | — | [O093](#o093) の `dot-prefix`。実行を重ねない。 |
| O093/dot-pattern | — | — | — | [O093](#o093) の `dot-pattern`。実行を重ねない。 |
| O093/empty-pattern-component | — | — | — | [O093](#o093) の `empty-pattern-component`。実行を重ねない。 |
| O093/trailing-slash-pattern | — | — | — | [O093](#o093) の `trailing-slash-pattern`。実行を重ねない。 |

### DET-R04

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O093/nonterminal-tree | — | — | — | [O093](#o093) の `nonterminal-tree`。実行を重ねない。 |
| O093/one-glob | — | — | — | [O093](#o093) の `one-glob`。実行を重ねない。 |
| O093/terminal-tree | — | — | — | [O093](#o093) の `terminal-tree`。実行を重ねない。 |

### DET-R05

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O093/home-user | — | — | — | [O093](#o093) の `home-user`。実行を重ねない。 |
| O094/fixed-home | — | — | — | [O094](#o094) の `fixed-home`。実行を重ねない。 |

### DET-R06

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O093/unknown-base | — | — | — | [O093](#o093) の `unknown-base`。実行を重ねない。 |
| O110/explicit-cwd | — | — | — | [O110](#o110) の `explicit-cwd`。実行を重ねない。 |

### DET-R07

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`、[cli_process.rs](../../../../crates/benitoite/tests/cli_process.rs) の `invalid_utf8_argument_stops_before_main / cli_process_contracts`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| nul-pattern | `main.bnt` ← `cli-inputs/DET-R07/nul-pattern/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `invalid-pattern\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| nul-target | `main.bnt` ← `cli-inputs/DET-R07/nul-target/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `invalid-target\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| backslash-pattern | `main.bnt` ← `cli-inputs/DET-R07/backslash-pattern/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `invalid-pattern\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| backslash-target | `main.bnt` ← `cli-inputs/DET-R07/backslash-target/main.bnt` | `.` / 標準 | `["run", "--preflight=json", "main.bnt"]` | 終了 0、stdout `invalid-target\n`、stderr は実行前報告一行。 main は Result[Unit, String]、宣言は Process.Environment と Console.Write。 |
| argv-byte | `hello.bnt` ← `cli-inputs/DET-R07/argv-byte/hello.bnt` | `.` / 標準 | `["run", "hello.bnt", {"bytesHex": "ff"}]` | Unix。終了 1、stdout 空、stderr R0301、実行なし。診断のソース位置・型・効果・上限は対象外（引数の UTF-8 検査）。 |

### DET-R08

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O165/same | — | — | — | [O165](#o165) の `same`。実行を重ねない。 |
| O165/different | — | — | — | [O165](#o165) の `different`。実行を重ねない。 |

### DET-R09

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`、[scoped_calls_tests.rs](../../../../crates/benitoite/src/typeck/scoped_calls_tests.rs) の `split_cover_is_not_inferred`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| split | `main.bnt` ← `cli-inputs/DET-R09/split/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否 E0519、`main.bnt` の `action()`（[226,234)）。二原子を合併して被覆しない。通信なし。 |
| one-atom | `main.bnt` ← `cli-inputs/DET-R09/one-atom/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理、同じ一原子で覆う。main は Unit、純粋。通信なし。 |

### DET-R10

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O092/unregistered | — | — | — | [O092](#o092) の `unregistered`。実行を重ねない。 |
| O092/dynamic-unregistered | — | — | — | [O092](#o092) の `dynamic-unregistered`。実行を重ねない。 |
| O092/empty | — | — | — | [O092](#o092) の `empty`。実行を重ねない。 |
| O092/second-atom | — | — | — | [O092](#o092) の `second-atom`。実行を重ねない。 |
| O092/outside | — | — | — | [O092](#o092) の `outside`。実行を重ねない。 |
| O092/suffix | — | — | — | [O092](#o092) の `suffix`。実行を重ねない。 |
| O092/報告の追加照合 | — | — | — | [O092](#o092) の `報告の追加照合`。実行を重ねない。 |

### DET-R11

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O097/work-dynamic | — | — | — | [O097](#o097) の `work-dynamic`。実行を重ねない。 |
| O097/home-target-dynamic | — | — | — | [O097](#o097) の `home-target-dynamic`。実行を重ねない。 |
| O097/home-pattern-dynamic | — | — | — | [O097](#o097) の `home-pattern-dynamic`。実行を重ねない。 |
| O097/work-required | — | — | — | [O097](#o097) の `work-required`。実行を重ねない。 |
| O097/w0406-bad-pattern | — | — | — | [O097](#o097) の `w0406-bad-pattern`。実行を重ねない。 |
| O097/w0406-bad-target | — | — | — | [O097](#o097) の `w0406-bad-target`。実行を重ねない。 |
| O092/unregistered | — | — | — | [O092](#o092) の `unregistered`。実行を重ねない。 |
| O092/dynamic-unregistered | — | — | — | [O092](#o092) の `dynamic-unregistered`。実行を重ねない。 |

### DET-R12

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`、[trust_boundary.rs](../../../../crates/benitoite/src/typeck/tests/trust_boundary.rs) の `path_bases_cannot_be_forged`、[declarations.rs](../../../../crates/benitoite/tests/declarations.rs) の `external_cannot_return_path_bases_or_path_in`。

原本の WAT から `value.wasm` は生成せず、既存の [adapter-route](../../../../crates/benitoite/testdata/external/adapter-route/main.bnt) の `x.wasm` を `value.wasm` として配置する。`typed` の署名は引数なし・`s64` の結果で、原本と同じ型の対照になる。取り替えるのは部品と export 名だけで、スクリプトの三行は同じ配置で比較する。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| record | `main.bnt` ← `cli-inputs/DET-R12/record/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否 E0401、`main.bnt` の `Fake(value: "/data/a")`（[229,251)）。 |
| json | `main.bnt` ← `cli-inputs/DET-R12/json/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 拒否 E0401、`main.bnt` の `Json.parse("{}")`（[254,270)）。 |
| process | `main.bnt` ← `cli-inputs/DET-R12/process/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 受理。Process.pathBases() は PathBases、main は Unit、Process.Environment。 |
| external-integer | `main.bnt` ← `cli-inputs/DET-R12/external-integer/main.bnt`<br>`value.wasm` ← `crates/benitoite/testdata/external/adapter-route/x.wasm` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。受理。エラーなし。 03-10「Type correspondence」と `declarations.rs::external_cannot_return_path_bases_or_path_in`。 |
| external-path-bases | `main.bnt` ← `cli-inputs/DET-R12/external-path-bases/main.bnt`<br>`value.wasm` ← `crates/benitoite/testdata/external/adapter-route/x.wasm` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E1010`。主位置は `main.bnt` の `Scope.PathBases`（[95,110)）。 [03-10「Type correspondence」](../../../design/03-interop/03-10-external-functions.md#type-correspondence) と [02-10「Internal representation of diagnostics」](../../../design/02-impl/02-10-diagnostics.md#internal-representation-of-diagnostics) は、境界を通せない戻り値型に対する E1010 の主位置を、範囲引数があればその角括弧を含む型注釈全体とする。原本は `declarations.rs::external_cannot_return_path_bases_or_path_in`。実装の読み取り（[external/check.rs](../../../../crates/benitoite/src/external/check.rs) の `declaration_plan` が `f.ret.span()` を診断に渡す）。 |
| external-path-in | `main.bnt` ← `cli-inputs/DET-R12/external-path-in/main.bnt`<br>`value.wasm` ← `crates/benitoite/testdata/external/adapter-route/x.wasm` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E1010`。主位置は `main.bnt` の `Scope.PathIn["/data/**"]`（[95,119)）。 [03-10「Type correspondence」](../../../design/03-interop/03-10-external-functions.md#type-correspondence) と [02-10「Internal representation of diagnostics」](../../../design/02-impl/02-10-diagnostics.md#internal-representation-of-diagnostics) は、境界を通せない戻り値型に対する E1010 の主位置を、範囲引数があればその角括弧を含む型注釈全体とする。原本は `declarations.rs::external_cannot_return_path_bases_or_path_in`。実装の読み取り（[external/check.rs](../../../../crates/benitoite/src/external/check.rs) の `declaration_plan` が `f.ret.span()` を診断に渡す）。 |

### DET-R13

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O166/scope-legacy-at-help | — | — | — | [O166](#o166) の `scope-legacy-at-help`。実行を重ねない。 |
| O166/scope-legacy-at-index | — | — | — | [O166](#o166) の `scope-legacy-at-index`。実行を重ねない。 |
| O166/legacy-runtime | — | — | — | [O166](#o166) の `legacy-runtime`。実行を重ねない。 |
| O166/legacy-dynamic-0 | — | — | — | [O166](#o166) の `legacy-dynamic-0`。実行を重ねない。 |
| O166/legacy-dynamic-1 | — | — | — | [O166](#o166) の `legacy-dynamic-1`。実行を重ねない。 |
| O166/legacy-dynamic-2 | — | — | — | [O166](#o166) の `legacy-dynamic-2`。実行を重ねない。 |
| O166/legacy-dynamic-3 | — | — | — | [O166](#o166) の `legacy-dynamic-3`。実行を重ねない。 |
| O166/legacy-dynamic-4 | — | — | — | [O166](#o166) の `legacy-dynamic-4`。実行を重ねない。 |
| O166/legacy-dynamic-5 | — | — | — | [O166](#o166) の `legacy-dynamic-5`。実行を重ねない。 |
| O166/O097/resolved | — | — | — | [O166](#o166) の `O097/resolved`。実行を重ねない。 |

### DET-R14

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

実行時に渡される文字列 `secretPath` から作る一覧 `[secretPath]` を、`File.Read` の範囲に直接書く。[01-02「Effect declarations and handlers (first release)」](../../../design/01-spec/01-02-syntax.md#effect-declarations-and-handlers-first-release) では、閉じたパス範囲は補間のない文字列リテラルで書き、一覧を作る式は認めない。[types.rs](../../../../crates/benitoite/src/syntax/parser/types.rs) の `parse_arguments` と [scope.rs](../../../../crates/benitoite/src/syntax/parser/scope.rs) の `parse` はこの式を範囲引数の候補一要素として保持する。[02-04「Resolving scope arguments」](../../../design/02-impl/02-04-resolver.md#resolving-scope-arguments) と [resolve/scope.rs](../../../../crates/benitoite/src/resolve/scope.rs) の `effect_arguments` に従い、既知の `File.Read` を解決した後の範囲引数の検査で E0520 となる。[02-10「Internal representation of diagnostics」](../../../design/02-impl/02-10-diagnostics.md#internal-representation-of-diagnostics) の E0520 の規則どおり、[ast.rs](../../../../crates/benitoite/src/syntax/ast.rs) の `ScopeArgs::element_span` が返す不正な一要素 `[secretPath]` が主位置である。外側の角括弧は含めない。この一要素を `"/data/**"` に置き換えれば、ほかを変えずに正しい宣言になる。V10.04 後の [02-03「Type parsing」](../../../design/02-impl/02-03-frontend.md#type-parsing) は、対応する内側の角括弧も同じ候補要素に含めると定めている。承認済みの起点指定の対照は維持する。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O165/same | — | — | — | [O165](#o165) の `same`。実行を重ねない。 |
| O165/different | — | — | — | [O165](#o165) の `different`。実行を重ねない。 |
| O092/empty | — | — | — | [O092](#o092) の `empty`。実行を重ねない。 |
| O092/second-atom | — | — | — | [O092](#o092) の `second-atom`。実行を重ねない。 |
| runtime-list-in-effect | `main.bnt` ← `cli-inputs/DET-R14/runtime-list-in-effect/main.bnt` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。`File.Read` の名前解決後、範囲引数の種類の検査で拒否。先頭エラーは `E0520`。主位置は `main.bnt` の `[secretPath]`（[95,107)）。 [02-03「Type parsing」](../../../design/02-impl/02-03-frontend.md#type-parsing) が内側の角括弧を候補要素に含め、[02-04「Resolving scope arguments」](../../../design/02-impl/02-04-resolver.md#resolving-scope-arguments) と [02-10「Internal representation of diagnostics」](../../../design/02-impl/02-10-diagnostics.md#internal-representation-of-diagnostics) の E0520 の規則ではその要素だけを指す。 実装の読み取り（[parser/types.rs](../../../../crates/benitoite/src/syntax/parser/types.rs) の `parse_arguments` と [parser/scope.rs](../../../../crates/benitoite/src/syntax/parser/scope.rs) の `parse` が内側の角括弧を候補一要素に含め、[resolve/scope.rs](../../../../crates/benitoite/src/resolve/scope.rs) の `effect_arguments` が拒否してその要素を主位置とする）。 |

### DET-R15

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

[03-10「Type correspondence」](../../../design/03-interop/03-10-external-functions.md#type-correspondence) と [01-12](../../../design/01-spec/01-12-core-calculus.md) の `constructor_value_rejected`・`non_binding_pattern_rejected` に従う。構成と JSON の流れは [trust_boundary.rs](../../../../crates/benitoite/src/typeck/tests/trust_boundary.rs) の同型の偽造拒否、パターンの位置は [pattern_ext.rs](../../../../crates/benitoite/src/typeck/pattern_ext.rs) の `Option.Some(x)` の E0401 の対照と同じ。交換の拒否は .09。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O088/resource | — | — | — | [O088](#o088) の `resource`。実行を重ねない。 |
| O088/resource-effect | — | — | — | [O088](#o088) の `resource-effect`。実行を重ねない。 |
| O088/resource-check | — | — | — | [O088](#o088) の `resource-check`。実行を重ねない。 |
| construct | `main.bnt` ← `cli-inputs/DET-R15/construct/main.bnt`<br>`x.wasm` ← `crates/benitoite/testdata/external/resource/x.wasm` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0401`。主位置は `main.bnt` の `Fake(value: 1)`（[143,157)）。 内部のレコードの型と外部型は異なる。 03-10「Type correspondence」と 01-12 の外部型の規則。 |
| pattern | `main.bnt` ← `cli-inputs/DET-R15/pattern/main.bnt`<br>`x.wasm` ← `crates/benitoite/testdata/external/resource/x.wasm` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0401`。主位置は `main.bnt` の `Fake.Cell(_)`（[165,177)）。 data の構成子パターンは外部型の値に適用できない。 03-10「Type correspondence」と 01-12 の外部型の規則。 |
| json | `main.bnt` ← `cli-inputs/DET-R15/json/main.bnt`<br>`x.wasm` ← `crates/benitoite/testdata/external/resource/x.wasm` | `.` / 標準 | `["check", "--report=json", "main.bnt"]` | 新しい入力の期待（候補の実行の前に固定）。拒否。先頭エラーは `E0401`。主位置は `main.bnt` の `Json.parse("{}")`（[161,177)）。 JSON の構文解析の結果は `Json.Value` で、外部型にはならない。 03-10「Type correspondence」と 01-12 の外部型の規則。 |

### DET-R16

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O099/w0405-effect-report | — | — | — | [O099](#o099) の `w0405-effect-report`。実行を重ねない。 |
| O099/w0405-effect-lines | — | — | — | [O099](#o099) の `w0405-effect-lines`。実行を重ねない。 |
| O099/w0405-effect-denied-report | — | — | — | [O099](#o099) の `w0405-effect-denied-report`。実行を重ねない。 |
| O099/w0405-effect-denied-lines | — | — | — | [O099](#o099) の `w0405-effect-denied-lines`。実行を重ねない。 |

### DET-R17

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O082/project-from-work | — | — | — | [O082](#o082) の `project-from-work`。実行を重ねない。 |
| O082/project-from-entry | — | — | — | [O082](#o082) の `project-from-entry`。実行を重ねない。 |
| O082/O110/same | — | — | — | [O082](#o082) の `O110/same`。実行を重ねない。 |
| O082/O110/other | — | — | — | [O082](#o082) の `O110/other`。実行を重ねない。 |
| O082/O110/explicit-cwd | — | — | — | [O082](#o082) の `O110/explicit-cwd`。実行を重ねない。 |

### DET-R18

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O164/implicit--root | — | — | — | [O164](#o164) の `implicit--root`。実行を重ねない。 |
| O164/run--root | — | — | — | [O164](#o164) の `run--root`。実行を重ねない。 |
| O164/implicit--project-root | — | — | — | [O164](#o164) の `implicit--project-root`。実行を重ねない。 |
| O164/run--project-root | — | — | — | [O164](#o164) の `run--project-root`。実行を重ねない。 |

### DET-R19

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O092/mixed | — | — | — | [O092](#o092) の `mixed`。実行を重ねない。 |

### DET-R20

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O094/fixed-home | — | — | — | [O094](#o094) の `fixed-home`。実行を重ねない。 |
| O097/resolved | — | — | — | [O097](#o097) の `resolved`。実行を重ねない。 |

### DET-R21

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`、[mod.rs](../../../../crates/benitoite/src/cli/mod.rs) の `registrations_distinguish_unset_empty_and_patterns`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| work-relative | `main.bnt` ← `cli-inputs/DET-R21/work-relative/main.bnt`<br>`registration/empty` ← `cli-inputs/DET-R21/work-relative/registration/empty`<br>`home/registration/empty` ← `cli-inputs/DET-R21/work-relative/home/registration/empty` | `.` / HOME=&lt;root&gt;/home | `["run", "--preflight=json", "--work=relative/x", "main.bnt"]` | 終了 2、stdout 空、stderr の使用法エラー、実行前報告なし。引数の拒否のためソース位置・型・効果・上限は対象外。 |
| work-self | `main.bnt` ← `cli-inputs/DET-R21/work-relative/main.bnt`<br>`registration/empty` ← `cli-inputs/DET-R21/work-relative/registration/empty`<br>`home/registration/empty` ← `cli-inputs/DET-R21/work-relative/home/registration/empty` | `.` / HOME=&lt;root&gt;/home | `["run", "--preflight=json", "--work={work}/x", "main.bnt"]` | 終了 2、stdout 空、stderr の使用法エラー、実行前報告なし。引数の拒否のためソース位置・型・効果・上限は対象外。 |
| work-absolute | `main.bnt` ← `cli-inputs/DET-R21/work-relative/main.bnt`<br>`registration/empty` ← `cli-inputs/DET-R21/work-relative/registration/empty`<br>`home/registration/empty` ← `cli-inputs/DET-R21/work-relative/home/registration/empty` | `.` / HOME=&lt;root&gt;/home | `["run", "--preflight=json", "--work=<root>/registration", "main.bnt"]` | 終了 0、stdout 空、stderr 実行前報告のみ。work は commandLine、解決結果は &lt;root&gt;/registration。 |
| work-home | `main.bnt` ← `cli-inputs/DET-R21/work-relative/main.bnt`<br>`registration/empty` ← `cli-inputs/DET-R21/work-relative/registration/empty`<br>`home/registration/empty` ← `cli-inputs/DET-R21/work-relative/home/registration/empty` | `.` / HOME=&lt;root&gt;/home | `["run", "--preflight=json", "--work=~/registration", "main.bnt"]` | 終了 0、stdout 空、stderr 実行前報告のみ。work は commandLine、解決結果は &lt;root&gt;/home/registration。 |
| tmp-relative | `main.bnt` ← `cli-inputs/DET-R21/work-relative/main.bnt`<br>`registration/empty` ← `cli-inputs/DET-R21/work-relative/registration/empty`<br>`home/registration/empty` ← `cli-inputs/DET-R21/work-relative/home/registration/empty` | `.` / HOME=&lt;root&gt;/home | `["run", "--preflight=json", "--tmp=relative/x", "main.bnt"]` | 終了 2、stdout 空、stderr の使用法エラー、実行前報告なし。引数の拒否のためソース位置・型・効果・上限は対象外。 |
| tmp-self | `main.bnt` ← `cli-inputs/DET-R21/work-relative/main.bnt`<br>`registration/empty` ← `cli-inputs/DET-R21/work-relative/registration/empty`<br>`home/registration/empty` ← `cli-inputs/DET-R21/work-relative/home/registration/empty` | `.` / HOME=&lt;root&gt;/home | `["run", "--preflight=json", "--tmp={tmp}/x", "main.bnt"]` | 終了 2、stdout 空、stderr の使用法エラー、実行前報告なし。引数の拒否のためソース位置・型・効果・上限は対象外。 |
| tmp-absolute | `main.bnt` ← `cli-inputs/DET-R21/work-relative/main.bnt`<br>`registration/empty` ← `cli-inputs/DET-R21/work-relative/registration/empty`<br>`home/registration/empty` ← `cli-inputs/DET-R21/work-relative/home/registration/empty` | `.` / HOME=&lt;root&gt;/home | `["run", "--preflight=json", "--tmp=<root>/registration", "main.bnt"]` | 終了 0、stdout 空、stderr 実行前報告のみ。tmp は commandLine、解決結果は &lt;root&gt;/registration。 |
| tmp-home | `main.bnt` ← `cli-inputs/DET-R21/work-relative/main.bnt`<br>`registration/empty` ← `cli-inputs/DET-R21/work-relative/registration/empty`<br>`home/registration/empty` ← `cli-inputs/DET-R21/work-relative/home/registration/empty` | `.` / HOME=&lt;root&gt;/home | `["run", "--preflight=json", "--tmp=~/registration", "main.bnt"]` | 終了 0、stdout 空、stderr 実行前報告のみ。tmp は commandLine、解決結果は &lt;root&gt;/home/registration。 |
| secrets-relative | `main.bnt` ← `cli-inputs/DET-R21/work-relative/main.bnt`<br>`registration/empty` ← `cli-inputs/DET-R21/work-relative/registration/empty`<br>`home/registration/empty` ← `cli-inputs/DET-R21/work-relative/home/registration/empty` | `.` / HOME=&lt;root&gt;/home | `["run", "--preflight=json", "--secrets=relative/x", "main.bnt"]` | 終了 2、stdout 空、stderr の使用法エラー、実行前報告なし。引数の拒否のためソース位置・型・効果・上限は対象外。 |
| secrets-self | `main.bnt` ← `cli-inputs/DET-R21/work-relative/main.bnt`<br>`registration/empty` ← `cli-inputs/DET-R21/work-relative/registration/empty`<br>`home/registration/empty` ← `cli-inputs/DET-R21/work-relative/home/registration/empty` | `.` / HOME=&lt;root&gt;/home | `["run", "--preflight=json", "--secrets={secrets}", "main.bnt"]` | 終了 2、stdout 空、stderr の使用法エラー、実行前報告なし。引数の拒否のためソース位置・型・効果・上限は対象外。 |
| secrets-absolute | `main.bnt` ← `cli-inputs/DET-R21/work-relative/main.bnt`<br>`registration/empty` ← `cli-inputs/DET-R21/work-relative/registration/empty`<br>`home/registration/empty` ← `cli-inputs/DET-R21/work-relative/home/registration/empty` | `.` / HOME=&lt;root&gt;/home | `["run", "--preflight=json", "--secrets=<root>/registration/**", "main.bnt"]` | 終了 0、stdout 空、stderr 実行前報告のみ。secrets は commandLine、count 1、個々の値は表示しない。 |
| secrets-home | `main.bnt` ← `cli-inputs/DET-R21/work-relative/main.bnt`<br>`registration/empty` ← `cli-inputs/DET-R21/work-relative/registration/empty`<br>`home/registration/empty` ← `cli-inputs/DET-R21/work-relative/home/registration/empty` | `.` / HOME=&lt;root&gt;/home | `["run", "--preflight=json", "--secrets=~/registration/**", "main.bnt"]` | 終了 0、stdout 空、stderr 実行前報告のみ。secrets は commandLine、count 1、個々の値は表示しない。 |

### DET-R22

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O097/detail | — | — | — | [O097](#o097) の `detail`。実行を重ねない。 |
| O166/legacy-runtime | — | — | — | [O166](#o166) の `legacy-runtime`。実行を重ねない。 |

### DET-R23

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O093/parent-target | — | — | — | [O093](#o093) の `parent-target`。実行を重ねない。 |
| O093/dot-target | — | — | — | [O093](#o093) の `dot-target`。実行を重ねない。 |
| O093/empty-target-component | — | — | — | [O093](#o093) の `empty-target-component`。実行を重ねない。 |
| O093/trailing-slash-target | — | — | — | [O093](#o093) の `trailing-slash-target`。実行を重ねない。 |

### DET-R24

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O162/file-ignores-config | — | — | — | [O162](#o162) の `file-ignores-config`。実行を重ねない。 |
| O162/file-with-dependency | — | — | — | [O162](#o162) の `file-with-dependency`。実行を重ねない。 |

### DET-R25

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O104/implicit | — | — | — | [O104](#o104) の `implicit`。実行を重ねない。 |
| O104/explicit | — | — | — | [O104](#o104) の `explicit`。実行を重ねない。 |
| O104/shebang | — | — | — | [O104](#o104) の `shebang`。実行を重ねない。 |
| O104/project-bad-config | — | — | — | [O104](#o104) の `project-bad-config`。実行を重ねない。 |
| O162/file-ignores-config | — | — | — | [O162](#o162) の `file-ignores-config`。実行を重ねない。 |

### DET-R26

固定。根拠は [units.md](../r30/units.md)、[01-07-effects.md](../../../design/01-spec/01-07-effects.md) の `Closed scope arguments`。

| ケース | 配置先 ← 入力 | cwd / 環境 | `<bin>` に渡す全引数 | 期待・条件 |
|---|---|---|---|---|
| O100/both-project | — | — | — | [O100](#o100) の `both-project`。実行を重ねない。 |
| O100/both-single | — | — | — | [O100](#o100) の `both-single`。実行を重ねない。 |
| O100/entry-only-project | — | — | — | [O100](#o100) の `entry-only-project`。実行を重ねない。 |
| O100/entry-only-single | — | — | — | [O100](#o100) の `entry-only-single`。実行を重ねない。 |
| O100/settings-only-project | — | — | — | [O100](#o100) の `settings-only-project`。実行を重ねない。 |
| O100/settings-only-single | — | — | — | [O100](#o100) の `settings-only-single`。実行を重ねない。 |
| O106/dependency-only | — | — | — | [O106](#o106) の `dependency-only`。実行を重ねない。 |
| O106/language-only | — | — | — | [O106](#o106) の `language-only`。実行を重ねない。 |

## .08 の観測欄

この票の期待とは別に、同じ識別子とケースで一件ずつ記入する。候補 C・木・版・構成・実行ファイル SHA-256・日時・確認者を観測記録の冒頭に置く。下は空欄であり未実行を示す。

| O / DET・ケース | C・入力指紋（実入力） | cwd・環境・引数 | stdout / stderr・終了 | 診断と位置 | 型・効果・上限 | 照合結果・差と処置 |
|---|---|---|---|---|---|---|
| （未記入） | | | | | | |


## V10.08 の承認済み再固定（2026-12-02 追記）

初回の「候補 CLI は未実行」は固定票を作った時点の記録である。候補 C の採取前に、[独立レビュー](../reviews/RV-V10.08-cli-inputs.md)を受け、設計者は 2026-12-02 00:02:48 JST に診断三行の再固定と残る十三根拠の指紋更新を承認した。[事前固定・承認・採取・再読の記録](v10.08/cli-repin/README.md)と、[採取結果](cli-results.md)を参照する。

元の固定票と旧台帳は[元資料](v10.08/cli-repin/README.md#元資料と実使用の区別)に保存した。変更した期待は上の三行に補足した診断の notes だけである。入力513原本、配置、argv、環境、終了、符号・位置・件数、明示参照は変更していない。821表行のうち、実行指示568行は同じargvの行も個別に採取し、引用行は引用先の結果へ結び付けた。

この公開用追記を含む票を、元の候補 C の厳格検証へ代入しない。実際の freeze と capture が読んだのは、元の C の同じ配置にある追記前の票であり、新台帳を --ledger で別に指定した。通常の指定は旧台帳との十五差で止まる。既知の実差に合わせた期待変更はこの追記に含めない。
