# R40 の作業単位（Lean）

2026-11-19。[units.md](units.md) の群 L を、再開3で units.md が 100 KB に近づいたため、このファイルへ分けた。各単位の依頼文には、units.md の「共通の指示」の全文と、このファイルの冒頭の四条件と当該の単位の節を写す。再開4（RV-R40-plan-claude の処置）で、R40-L.11a〜.11c の `#guard` の字面を正とし（N6）、R40-L.11c に呼び出しの結果の閉じ方の読み（J-R40-19。N2）を足し、R40-L.11d（Checked* の型。N5）を足した。再開5（処置の確認の C2・C3）で、R40-L.11c の読むものを Lean の定義の名前で名指しし、後戻りの候補と行18 の `#guard` を足した。RV-R40.A の処置で、R40-L.11c に J-R40-21 の (5) を、R40-L.01c に `List.length` を関数の値として渡す形の `#guard` を足した。J-R40-22（設計者の決定）で、R40-L.13a（済み）〜.13d を足した。

## 群 L: Lean

Lean の担当は Codex（GPT-6.1-Sol、effort high）。各単位は `lake env lean -M 12288 <file>` を途中の検査に使い、作業末に取りまとめが既定の `lake build` と公理依存の確認（A-L: 改造の `r40/<id>/axioms.lean` に主な定義の `#print axioms`。許す公理は propext・Quot.sound・Classical.choice だけ）を行う。全比較（`scripts/check-formal.sh`）は R50 の F-CONN に残す。止める条件は plan の「全 L 作業の停止条件」と同じ（公理の追加・主定理の前提と結論の変更・結論の弱化は止めて相談）。

**全ての Lean の単位の完了条件（四条件。RV-R40-plan の所見3）**。契約の定義・証明を足しただけで終えない。

1. 参照先の切り替え: 組込みは `L/StandardModelSignatures.lean` の `Primitive.provider`・`Primitive.signature`、定義は `L/StandardModelDeclarations.lean` の `Body` の本体の参照先と `L/PublicNames.lean` の公開名の対応を、新しい契約へ切り替える。
2. 実際の表の確認: 合成表の `builtins.sig name`（又は `defs name`）が新しい依存列を返すことを `example … := rfl` か `#guard` で示す。
3. 応答の証明の接続: 合成表の応答の証明（`L/StandardModelResponse.lean` 等）へ接続し、既定の `lake build` が通る。
4. 実入口の局所確認: 新しい契約を使う小さなプログラムを `S/CheckAccept.lean` の `checkProgramAccepted` が受理し、契約を越える主張を拒否することを `#guard` で示す。入力は Rust の対応する単位の `refinement_domains` の行と同じ形にし、両方の results.md に同じ入力を書く。これは R50 の全比較の前倒しではなく、R40 で変えた行を実入口が使うことの局所の証拠である。

**参照先を切り替える単位が触るファイル（RV-R40-plan-3 の所見4）**。合成表の行ごとの証明は、参照先の定義のファイルとは別のファイルに行ごとの場合（`case pNNN =>`・`case bNNN =>`）として置かれている。参照先を切り替える単位は、次の表のファイルを全て触るファイルに含める（取りまとめは起動の前に `git grep -l "case pNNN =>" formal/` で数え直して依頼文に写す）。

| 切り替えるもの | 行ごとの場合を持つファイル |
|---|---|
| 組込みの行（`Primitive.provider`・`Primitive.signature`。p256・p261〜p263・p265・p125・p129・p135・p295・p298・p273〜p276・p278・p284・p286・p289〜p291・p293・p309 で確かめた） | `L/StandardModelSignatures.lean`（参照先）、`L/StandardModelCollectionRows.lean`（応答の行。例 `case p309 => exact PureRow.string …`）、`L/StandardModelCollectionInputs.lean`（`PureRow.Satisfiable`）、`L/StandardModelScoped.lean`、`L/SurfaceStandardSupport.lean` |
| 本体の行（`Body`。b016・b017・b020・b025・b032 で確かめた） | `L/StandardModelDeclarations.lean`（参照先）、`L/StandardModelProgram.lean`、`L/StandardModelWellFormed.lean` |

R30 の Lean L1 では、標準表の一行・δ・全応答（D1）が外側の時間 4,625 秒、実入口への接続（D4）が 4,744 秒だった。下の見込みはこれを参考にし、一つの単位を署名・本体の証明・宣言表への接続・実入口の局所確認のどこまでにするかで分けた。四条件の (1)〜(4) のうち一部だけの取り込みは、Rust の単位の前提にしない。

### R40-L.00 `checkLength` の本体の方式（読み。群 A）

- **目的**: detail.md 第7節 A1b の (i)・(ii) を比べ、Lean の `Range.checkLength` の篩付きの本体の方式を決める（推す案 (i): `List.length` に精密な行 `r = L(xs)` を足し、本体はそのまま）。`checkInteger`・`checkIndex` の本体が今の規則で篩付きの結果を構築できるか（比較の枝・`List.get` の Some の枝で足りるか）も読む。
- **触るファイル**: `r40/r40-l.00/reading.md` だけ。
- **完了条件**: 三本の本体の方式と、要る組込みの精密な行の名前を書く。(i) なら R40-L.03a を R40-L.01a1 の前に置く。
- **見込み**: 30〜45 分。

### R40-L.03a `List.length` の精密な行（A1b の (i) のとき。必須）

- **目的**: `List.length` の結果を `Integer{r | r = L(xs)}` にする。
- **触るファイル**: `L/StandardListResponse.lean`（又は新しい下層のモジュール）、`L/StandardModelResponse.lean`、冒頭の表の組込みの行の5ファイル（p262 の参照先と行ごとの場合）。
- **完了条件**: 四条件。(4) の入力は `function n[T](xs: List[T]) -> Integer{r | r = List.length(xs)} return List.length(xs)`（試行 t9）の受理と、`r = List.length(xs) + 1` の拒否。
- **見込み**: 60〜90 分（行ごとの場合の4ファイルの接続を含む）。

### R40-L.01a1 Checked* の検査関数の篩付きの依存列

- **目的**: `Range.checkInteger`・`checkLength`・`checkIndex` の結果を、`checkedIntegerType` 等を包む `Result` にした依存列を `L/StandardSafeContracts.lean` に置き、形成（`Tel.WF`・`Ty.Annotation`）を示す。
- **触るファイル**: `L/StandardSafeContracts.lean`。
- **完了条件**: 三つの依存列の形成の定理、既定の `lake build`、A-L。この単位だけでは Rust の単位を起動しない（四条件は .01a2〜.01c でそろう）。
- **依存**: R40-L.00、（(i) なら）R40-L.03a。
- **見込み**: 45〜75 分。

### R40-L.01a2 Checked* の検査関数の篩付きの本体の型付け

- **目的**: R40-L.00 で決めた三本の本体を `L/StandardSafeBodies.lean` に置き、`Row.BodyTyped` を示す。
- **触るファイル**: `L/StandardSafeBodies.lean`。
- **完了条件**: 三本の `Row.BodyTyped`、既定の `lake build`、A-L。
- **依存**: R40-L.01a1。
- **見込み**: 45〜75 分。

### R40-L.01b 宣言表と公開名の切り替え

- **目的**: 公開の `Range.checkInteger`・`checkLength`・`checkIndex` が R40-L.01a2 の本体を指すように、`Body`（b016・b020・b025 又は新しい行）・`PublicNames`・合成表の定義の lookup を切り替える。今の公開名の対応（`Range.minimum` 等が精密側を指すか通常側を指すか）を最初に読み、results.md に写す。
- **触るファイル**: `L/PublicNames.lean`、`L/StandardModelSafeBodies.lean`、冒頭の表の本体の行の3ファイル（b016・b020・b025 の参照先と行ごとの場合）。
- **完了条件**: 四条件の (1)〜(3)。
- **依存**: R40-L.01a2。
- **見込み**: 60〜90 分。

### R40-L.01c Checked* の実入口の局所確認

- **目的**: 四条件の (4)。
- **触るファイル**: 新しい例のモジュール（`S/` の下の `…Examples.lean`）。
- **完了条件**: `#guard` で、(a) `match Range.checkInteger(minimum: 0, maximum: 9, value: v) with case Result.Ok(c) -> Range.minimum(c) <= Range.value(c) を使う形` の受理、(b) `Range.lengthValues(c)` を長さの篩付きの引数へ渡す受理、(c) `Range.getFrom` の前提に同じ長さの List を渡す受理、(d) 契約を越える主張（`Range.value(c) < Range.minimum(c)` を篩で要求する）の拒否、(e) `Range.checkInteger` の結果を検査せずに射影へ渡す形（`Result` の `Error` の腕で c を作れない）の拒否。 R40-L.03a で p262 を精密にした後に Lean が新しく断る向きの確認として、`List.length` を関数の値として渡す形（`List.map(xs: xss, f: List.length)` に当たる入力）の受理を実入口の `#guard` で確かめる。R40.01b の処理系の側の同じ形と結果を results.md に並べ、Lean だけが断るなら止めて返す（RV-R40.A の所見8）。
- **依存**: R40-L.01b。
- **見込み**: 60〜105 分（所見8 の `#guard` を含む）。

### R40-L.02a NonEmptyList.tail の精密な本体と宣言表

- **目的**: `NonEmptyList.tail` の公開名を、`safeTail` の依存列を持つ精密な本体へ写す（今は `composed = none` で、`.b032` は通常側の旧 getter。RV-R40-plan の所見1）。
- **触るファイル**: `L/StandardSafeBodies.lean`（本体と型付け）、`L/PublicNames.lean`（`composed` の欄）、冒頭の表の本体の行の3ファイル（b032）。
- **完了条件**: 四条件の (1)〜(3)。`safeEntries_origins` 等の既存の定理を、行の `composed` を変えた後も成り立つ形に直す（弱めない）。
- **見込み**: 60〜90 分。

### R40-L.02b1 NonEmptyList の型の名前を宣言表の別名にする

- **目的**: 型の名前 `NonEmptyList[T]` が宣言表で `nonemptyType T` の別名として読まれ、名目の record（first・rest と自動の取り出し b127・b128）が公開の経路から外れることを確かめ、要るなら切り替える。
- **触るファイル**: `L/StandardOrdinaryCoreProgram.lean`（別名の宣言を置くなら）、冒頭の表の本体の行の3ファイル（b029〜b033・b127・b128）。
- **完了条件**: 四条件の (1)〜(3)。
- **依存**: R40-L.02a。
- **見込み**: 45〜75 分。

### R40-L.02b2 NonEmptyList の実入口の局所確認

- **目的**: 四条件の (4)。
- **触るファイル**: 新しい例のモジュール。
- **完了条件**: R40.14 の受理 (a)〜(d) と拒否 (e)・(f) と同じ入力の `#guard`。
- **依存**: R40-L.02b1。
- **見込み**: 30〜60 分。

### R40-L.13a 値の引数で依存列を具体化する呼び出しの小さな試行（J-R40-22 の案 B。済み）

- **状態**: 済み（枝 `m014/r40-lean` の `r40/r40-l.13a/results.md`）。全引数が `Expr.valueOf?` で値になる直接の呼び出しについて、元の値で依存列を具体化する脱糖の候補（`Surface/ValueCallTrial.lean`）を、既存の `C_DependentApp` と `HasTypeTelArgsQ.instantiate` へ接続して証明した。核の規則・主な定理・信頼条件を変える必要は、この試行では見つからなかった。本番の表層規則・脱糖・検査器への接続と Checked* の実入口の受理は、R40-L.13b〜.13d が行う。
- **分割案**（同記録の第9節の写し。時間は試行からの概算で、全体のビルドと独立レビューの待ちは別。大きな単位は先頭の30〜60分で依存の再ビルド量と追随の件数を確かめ、見込みの更新を取りまとめへ返す）:

| 単位 | 範囲 | 見込み |
|---|---|---:|
| R40-L.13b | `.app` の全値の経路。閉じた・開いた表層規則、脱糖、`ArgVal` の全成功形、両推論・検査と健全性、帰納法の読者の追随。局所検査の後、既定ビルドと公理監査を一度行う | 3〜5時間 |
| R40-L.13c | メソッド・外部の全値の経路、名前付きの並べ替え・辞書・範囲変数の代表。旧経路・部分適用・パイプ・resume の対象の境界を確かめる。既存の導出の移行、既定ビルドと公理監査 | 1.5〜3時間 |
| R40-L.13d | 値と値でない引数の計画、評価の順・一回性・文脈の証明、両推論・検査、開いた範囲。`getFrom` の直接の形を実入口で確かめ、既定ビルドと公理監査 | 3〜5時間 |
| 接続のレビュー・受け入れ | 定義・言明・仮定の独立レビュー、01-12 の写し・07-04 の記述、CheckedLength・CheckedIndex の実入口と R40-L.01c の期待の更新。全比較は R50 の割り当て | レビューと全比較の所要は不明。文書・局所の受け入れの確かめは 0.5〜1.5時間 |

パイプ・部分適用・間接の呼び出しへ値の保持を広げることは、この分割に含めない。

### R40-L.13b 全値の直接の呼び出しの本実装（J-R40-22 の案 B。起動済み）

- **目的**: 全引数が `valueOf?` で値になる普通の `.call`（名前付きの関数・組込み・操作の `.app` の頭）で、値の引数を新しい変数へ束縛し直さず、元の値で依存列を具体化する。表層の新しい規則 `E_CallDirectValues`（旧 `E_CallDirect` には `values? args = none` の条件）、脱糖の分岐（`vs.map ArgPlan.direct` を `callArgs 0` へ）、`ArgVal` の引数なし構成子、推論（`inferExprFuel` の `.call` で `bindParams` と `closeCallResult` を通さず元の Γ/Φ で `valTelInfo`）と検査（`checkExprAt`）と健全性、`HasTypeQ` の帰納法の読者の追随を行う（R40-L.13a の第3節の表）。
- **触るファイル**: R40-L.13a の第3節の表の `Desugar.lean`・`Rules.lean`・`OpenSurface.lean`・`Property1Base.lean`・`Property1Calls.lean`・`Property1.lean`・`OpenSurfaceCalls.lean`・`OpenSurfaceCallExpr.lean`・`OpenSurfaceProperty1.lean`・`Theorems.lean`・`CheckGuide.lean`・`CheckInfer.lean`・`CheckOpenInfer.lean`・`CheckNoRangeClauses.lean`・`CheckOpen.lean`・`CheckArguments.lean`・`CheckOpenArguments.lean`・`CheckInferCertificates.lean`・`CheckExprCallSound.lean`・`CheckOpenExprCallSound.lean`・`CheckSound.lean`・`CheckOpenSound.lean`・`CheckInferRequests.lean`、帰納法の読者（`ScopedProof.lean`・`PredicateSimulationTyping.lean`・`PredicateProjectSource.lean`・`PredicateSimulationPipeSafety.lean`・`PredicateSimulationOpenPipeSafety.lean`）、手書きの導出（`MethodRangeExamples.lean`・`RangeFunctionExamples.lean`・`Monad2Examples.lean`）。試行の `ValueCallTrial.lean` は本実装へ統合した時点で統合する。
- **完了条件**: `Surface.desugar_typed`・開いた側の脱糖の定理・`checkProgramAccepted_sound` の前提と結論を変えない（変えなければならないと分かれば止めて設計者に諮る）。実入口の `#guard`: R40-L.01c の (b)・(c) の局所束縛の形（`bind ys <- Range.lengthValues(c)` の後の `requireLength(c: c, xs: ys)`、`bind ys <- Range.indexValues(c)` の後の `Range.getFrom(checked: c, ys: ys)`）の受理と、R40-L.01c の過剰な篩の拒否の対照。Checked* に依らない代表（利用者の関数の結果の篩が引数を参照する形、引数の篩が前の引数を参照する形）の受理と拒否も置き、処理系の R40.38 が同じ入力を読む。既定の `lake build`、A-L。
- **依存**: R40-L.13a、R40-L.01c。
- **見込み**: 180〜300 分。

### R40-L.13c メソッド・外部・名前付き引数・辞書・範囲の全値の経路（J-R40-22 の案 B）

- **目的**: R40-L.13b の全値の経路を、メソッド（`CallHeadTy.glue`・`glue_core` のメソッドの場合を0束縛で使う）、外部の関数（`E_CallExternal` 系と `C_External`。専用の表層規則と健全性を一緒に接続する）、名前付きの引数の並べ替え（抽出はソース順、具体化は `recordFields` の宣言順。`CallOk` の検査）、辞書付きの関数・操作（`DictEv.toValList ds` を先頭に置く）、範囲引数・範囲変数を持つ頭（閉じた規則では `RangesFit` 等を保ち、開いた規則では同じ `ks` の全 `Instance` に対して具体化する）へ広げる。部分適用・パイプ・resume・間接の呼び出しは対象の外であることを確かめる（R40-L.13a の第4節の表）。
- **触るファイル**: R40-L.13b と同じ表の該当するファイル。
- **完了条件**: 各形の代表の実入口の `#guard`（受理と、旧経路に残る形の今の判断）。既存の導出の移行。既定の `lake build`、A-L。処理系の R40.39 が同じ入力を読む。
- **依存**: R40-L.13b。
- **見込み**: 90〜180 分。

### R40-L.13d 値と値でない引数が混ざる直接の呼び出し（J-R40-22 の案 B）

- **目的**: 通常の直接の呼び出しの全引数をソース順に `ArgPlan` にし、`valueOf? = some v` は direct、失敗した式は evaluate とする。束縛数は `argEvals plans` の長さとし、評価する式だけを元の文脈から挿入済みの束縛数で改名して `letChain` に置く（R40-L.13a の第5節）。評価はソース順に一度ずつで、値の引数（`c`）は再束縛しない。表層の引数判断は `Γ' = bindParams Γ evaluatedTypes` の下で `argValues k plans` に対する `ValsTel` を要求する。証明は、計画に沿う値の文脈と評価列の対応、評価列の型保存、最後の値列の型付け、範囲の具体化との可換性である。
- **触るファイル**: R40-L.13b と同じ表の該当するファイル。全値の `values?` と混在の計画は共通の抽出から作り、脱糖と推論で束縛数の数え方を別々に実装しない。
- **完了条件**: R40-L.01c の (b)・(c) の直接の形（`requireLength(c: c, xs: Range.lengthValues(c))`、`Range.getFrom(checked: c, ys: Range.indexValues(c))`）の実入口の受理の `#guard` と、過剰な篩の拒否の対照。R40-L.01c の拒否の `#guard`（取りまとめの指示で登録した四つ）を受理の `#guard` へ置き換え、置き換えの前と後を results.md に書く。評価の順と一回性の証明。既定の `lake build`、A-L。処理系の R40.40 が同じ入力を読む。非値を先に並べ替えたり、欄の関係を追加の仮定として補ったりしない。
- **依存**: R40-L.13c。
- **見込み**: 180〜300 分（接続のレビューと受け入れの 30〜90 分は別。第11.1節のレビューの行に入れた）。

### R40-L.03b〜.06 長さ・大きさの精密な行（J-R40-2 の案 A のとき）

各対象を二つの単位に分ける。「1」は下層の署名の行と応答の定理の準備、「2」は参照先の切り替え・冒頭の表の組込みの行の5ファイルの行ごとの場合の接続（四条件の (3)）・実際の表の確認・実入口の局所確認（四条件の (1)・(2)・(4)）である。「2」がそろうまで群 F の Rust の単位を起動しない。

| 単位 | 足す行 | 切り替える参照先 | 使う既存の補題 | 見込み |
|---|---|---|---|---|
| R40-L.03b1・.03b2 | List.isEmpty（`r ⇔ L(xs) = 0`）・prepend（`L(r) = L(xs)+1`）・concatenate（`L(r) = L(xs)+L(ys)`）・reverse（`L(r) = L(xs)`） | p261・p263・p256・p265（今は `source9`） | `StandardCollections.concatenate_reply`・`reverse_reply`、`StandardListResponse` | 30〜60 分・45〜75 分 |
| R40-L.04x1・.04x2 | Bytes.fromList・toList・length、String.byteLength・characterCount | p125・p135・p129・p295・p298（今は `source7`） | `StandardBytesResponse`・`StandardBytesOrdinaryResponse`・`StandardStringOrdinaryResponse` の応答 | 45〜75 分・45〜75 分 |
| R40-L.05x1・.05x2 | Map.size・set・remove・keys・values | p276・p275・p274・p273・p278（今は `source22`） | `StandardMapSet` の set/remove/keys/values の応答 | 45〜75 分・45〜75 分 |
| R40-L.06x1・.06x2 | Set.size・add・remove・union・intersection・difference | p291・p284・p290・p293・p289・p286（今は `source22`） | `StandardMapSet.set_union_reply_bounds` ほか | 45〜75 分・45〜75 分 |

(4) の入力は群 F の対応する単位の `refinement_domains` の行と同じにする。既存の通常の行の照合（`StandardCollectionModel`）を消さない（L40 E の方式）。

### R40-L.07 リストのリテラルの局所確認（J-R40-5 の案 A のとき）

- **目的**: `S/CheckInfer.lean:499` の `E_ListRefined` を通って、`bind a: List[Integer]{v | List.length(v) = 2} <- [1, 2]` を実入口が受理し、`= 3` を拒否することを `#guard` で示す。要素が値でない式のときの扱いも読んで書く。
- **触るファイル**: 新しい例のモジュール、`r40/r40-l.07/results.md`。
- **完了条件**: 二つの `#guard`。受理しないなら J-R40-5 を案 B に戻す。
- **見込み**: 30〜60 分。

### R40-L.08a R11 の公開名の欄と観測の項の固定と、今の実入口への局所例（J-R40-13 の案 A のとき）

- **目的**: RV-R40-plan-2 の所見2 の順の 1・2。9個の公開名について、対応する正確な `FieldRef`（所有の record・構成子・位置・sort）と観測の項を固定する。整数を返す7名（`minimum`・`maximum`・`value`・`lengthMinimum`・`lengthMaximum`・`checkedLength`・`indexValue`）は欄の値そのものの項、List を返す2名（`lengthValues`・`indexValues`）は欄の List の項で、篩の中では `List.length` の measure を通して長さの観測として使う（本体が欄を取り出すことと、契約が持つ長さの等号を分ける）。その写しによる `Ty.refined` を含む小さなプログラムを、**今の** `checkProgramAccepted` へ渡す `#guard`（受理か拒否か、拒否ならその段）を置く。
- **触るファイル**: 新しい例のモジュール、`r40/r40-l.08a/reading.md`。
- **完了条件**: 9行の `FieldRef` と観測の項の表、`#guard` の結果。既定の `lake build`。
- **見込み**: 30〜60 分。

### R40-L.08b 必要な作業の分類（J-R40-13 の案 A のとき）

- **目的**: 所見2 の順の 3。.08a の結果から、必要な作業を「名前から項への対応の形式化」（処理系の写しが正しいことを Lean の表層の写しとして示す。`S/Predicates.lean` の `fieldTermOf` の類の定義と、その写しが精密な射影の結果と一致する補題）、「注釈規則・判定器の変更」、「追加変更なし」に分類し、取りまとめへ返す。
- **触るファイル**: `r40/r40-l.08b/classification.md`。「名前から項への対応の形式化」なら同じ単位でその定義と補題を置いてよい（触るファイルに `S/Predicates.lean` を足す）。
- **完了条件**: 分類と根拠（定義の名前と行）。対応の形式化を置いたなら、既定の `lake build` と A-L。
- **依存**: R40-L.08a。
- **見込み**: 30〜60 分（対応の形式化を置くなら 60〜90 分）。

### R40-L.08c 注釈規則・判定器の変更（.08b が規則の不足と分類したときだけ）

- **目的**: 所見2 の順の 4。規則の不足が確認されたときだけ、その変更を Rust より先に行う。型付けの規則の変更なら、最初に plan の「全 L 作業の停止条件」に当たるかを書いて返す。
- **完了条件**: 四条件。
- **依存**: R40-L.08b。
- **見込み**: 60〜120 分（起動時に区切りを決める）。

### R40-L.09 照合の対象と外側の変数を結ぶ事実（J-R40-12 の案 A のとき）

- **目的**: 照合の対象が局所の変数のとき、`.matchE` の新しい変数と外側の変数の等号を腕の事実に足す。型付けの規則の変更なので、最初に plan の「全 L 作業の停止条件」に当たるかを書いて取りまとめへ返す。
- **見込み**: 180〜360 分（停止条件に当たれば止める。起動するときに 30〜90 分の区切りへ分ける）。

### R40-L.11a 交換の入口が篩型の述語を復号することの局所確認（J-R40-15 の案 A）

- **目的**: 述語の JSON を、Lean の交換の層（`formal/Benitoite/Exchange/Syntax.lean` の `decodeTy`、`Exchange/RefinedJson.lean`、`Exchange/Convert.lean` の述語を保持する変換）が復号することを `#guard` で確かめる。`Pred` と `Term` の全ての構成子を一つずつ入れる。この単位の `#guard` の入力の字面を正とし、signatures.md 第3.6節の例へ写す（R40.34 はそれを期待として読む。RV-R40-plan-claude の N6）。字面は `encodeTy` と `Pred` の `toJson` を読んで書く。復号しない構成子があれば、その追加をこの単位で行うか止めるかを書いて返す。
- **触るファイル**: `formal/Benitoite/Exchange/RefinedExamples.lean`（又は新しい例のモジュール）。
- **完了条件**: `#guard`、既定の `lake build`、A-L。
- **見込み**: 30〜45 分。

### R40-L.11b 篩付きの標準の宣言と組込みの型を持つ交換の入力の、復号から実入口までの局所確認（J-R40-15 の案 A）

- **目的**: RV-R40-plan-3 の所見2 の一続きを、通常の標準関数の代表（精密な header を持つ `List.map`。header は `Exchange/CheckInput.lean:393` で `trustedFuns` に変わる）と精密な組込みの代表（`List.head`。`BuiltinAgreement.standardCheck` が合成表の primitive の署名と比べる）の二つについて `#guard` で確かめる。
- **完了条件**（全てを一続きの同じ入力で）:
  1. この単位で `encodeTy` を読んで書いた JSON の字面を復号する。この字面を正とし、signatures.md 第3.6節の例へ写す（R40.35a はそれを期待として読む。N6）。
  2. `CheckInput.prepare`（`Exchange/CheckInput.lean:528`）が成功する。
  3. `outside` が空で、構成子・record・実装名の検査が成功する（`formal/SurfaceCheck/Main.lean` の86〜88行と同じ判定）。
  4. その `Prepared` の `input`・`accept`・`materials.program` を `checkProgramAccepted` へ渡す（`SurfaceCheck/Main.lean` の40・93行と同じ形）。
  5. 新しい契約を使うプログラム（`List.map` の結果の長さの等号を使う、`List.head` の `None` の枝で長さ0を使う）を受理し、契約を越える主張をするプログラム（結果の長さを元より1多いと主張する）を拒否する。
  あわせて、通常の標準関数の変換後の header（`trustedFuns` の行）と、合成表の宣言（b103 の `%List.map.refined` の tel）の対応の局所例を別の `#guard` に置く。述語を一つ変えた入力の署名の不一致の負例は、交換表の一致の負例として別の行に残す（過剰な主張の拒否とは検査の対象が違う）。合わない形は、Lean の入口を直す（R30 の Lean L1 の D4c〜D4f の前例）か、止めて返す。
- **触るファイル**: 新しい例のモジュール。入口を直すなら `Exchange/CheckInput.lean`・`BuiltinAgreement.lean` を足す。
- **依存**: R40-L.11a。
- **見込み**: 45〜75 分（入口を直すなら 75〜105 分。その場合は直しの単位を分ける）。

### R40-L.11c 利用者の位置の篩型と呼び出しの結果の閉じ方の、復号から実入口までの局所確認（J-R40-15・J-R40-19 の案 A。RV-R40-plan-3 の所見1、RV-R40-plan-claude の N2・C2・C3）

- **目的**: (1) J-R40-19 の案 A の写しの規則（units-x.md 群 X の冒頭「変数の写し」）を、Lean の定義を読んで表にする。読むのは、`S/CheckInfer.lean` の `closeCallResult`（77行）・`dropBound`・`outerType`（64〜74行）・`bindValue`（117〜122行）・`inferExprsFuel`（644〜655行）・`coerceExpr`・束縛の検査（778〜783行）・候補の `inferExprCandidates`・`inferBlockCandidates`・`inferBlockExpectedCandidates`（1083〜1170行）、`S/CheckValueBinding.lean:128` の `bindingAt?`、`S/CheckOuterValues.lean` の `Slot.retainable`・`retainableLayer`・`slots`・`valueSlotsFree`・`closeLayers`・`eligible`・`outerValues?`、`L/ValueSlotSyntax.lean` の `ValueSlot.retainableAt`（39行）・`ValueSlot.predFree`（12行）、`L/ValueBindingRelation.lean` の `bindingRelationEnabled`（10行）である。表の行は、引数の sort（整数・List・構成子のある data・構成子の無い data・`target`・関数の型）と引数の形（局所の変数・定数・値でない式）の組合せ、基の型が引数のスロットを参照する形（`eligible` が偽）、文脈を出る束縛を参照する形、呼び出しでない式の型（`if`・`match` の合流の型。Lean の優先の候補が推論する合流の型と同じ型を書き出す。J-R40-5 の案 A のリテラルの型も同じ扱いで、R40.35b と R40.15 が読む。二回目の処置の確認の D3）とし、各行に「残す層・項へ置き換える層・落とす層の数」を書く。(2) R40.35b が出す利用者の位置の篩型（利用者の定義の header の篩付きの別名の展開、let の束縛の式の型、型引数）を持つ交換の入力が、R40-L.11b と同じ一続き（復号 → `prepare` → `outside` 空と表の検査 → `checkProgramAccepted` → 受理と拒否）を通ることを `#guard` で確かめる。代表は、`batch4/checked-lists.bnt` の `nonemptySummary` を模した入力（引数 `List[Integer]{xs | 0 < List.length(xs)}`）、引数を参照する結果の篩を持つ関数を局所の変数で呼んで let に束縛する入力、同じ関数を値でない式で呼ぶ入力、文脈を出る束縛を参照する篩の入力である。演算子の結果の関係（`exchange.rs:911` の `is_operator_refinement`）が交換の版に無いこともここで確かめ、R40.35b へ返す。(3) 優先の候補が検査に通らず `closeValues := false` か `ordinary` へ後戻りするブロックの中に、精密な呼び出しの結果の束縛を置いた入力を一つ作り、(1) の規則で書き出した束縛の型で受理されるかを `#guard` で確かめる。断られるなら、その形の書き出しの規則（後戻りの候補の閉じ方に合わせるか）を J-R40-19 の問いとして返す（RV-R40-plan-claude の処置の確認の C2）。(5) J-R40-21 の比較の精密な行: `Exchange/Convert.lean` の `makeOpPrim`（481行）と `CanonicalNames.primitiveName` を読み、R40.05a の `scalar clamp`（入れ子の正の比較の文の中の `return x`）を、比較を通常の名前で出した交換の入力（拒否の見込み）と、精密な行の名前（`%Integer.lessOrEqual.refined` など）で出した入力（受理の見込み）の二つで `#guard` で確かめ、精密な名前を `makeOpPrim` が受けるかを results.md に書く。受けないなら J-R40-21 の案 B（Lean の側で写す）の要否として返す（RV-R40.A の所見2）。(4) checks.md 第10節の行18 の Lean の側を、R40.02・R40.07・R40.01b・R40.08 の処理系の側と同じ形の入力（`List.tail`・`List.append`・`List.length`・`List.map` を値でない引数で呼んだ結果の事実を使う形）で `#guard` で確かめ、断るなら止めて J-R40-19・J-R40-11 の問いとして返す（C3）。
- **触るファイル**: 新しい例のモジュール。
- **完了条件**: (1) の表、(2) の四つの代表について R40-L.11b の 1〜5 と同じ一続きの `#guard`、(3)・(4)・(5) の `#guard`（(5) は J-R40-21 の案 A のとき）。`#guard` の入力の字面と (1) の表の層の数を signatures.md 第3.6節の例へ写す（R40.34 の (b) と R40.35b がそれを期待として読む）。既定の `lake build`、A-L。
- **依存**: R40-L.11b。
- **見込み**: 75〜120 分（J-R40-21 の案 A なら +30〜45 分）。

### R40-L.11d Checked* の篩付きの data の型を持つ交換の入力の局所確認（J-R40-15 の案 A。RV-R40-plan-claude の N5）

- **目的**: Lean の `checkedIntegerType`・`checkedLengthType`・`checkedIndexType`（`L/StandardSafeContracts.lean:32〜41`）を交換の JSON の字面にし、標準の header の引数（`Range.minimum`）、利用者の header の引数（`lengthSummary(value: Range.CheckedLength[Integer])` を模した入力）、`Range.checkInteger` の `Ok` の値の let の束縛の型、Checked* を型引数に持つ式の四つの位置で、R40-L.11b と同じ一続きを通ることを `#guard` で確かめる。data の宣言（ConDecl）は篩を持たない形のままであることも確かめる。この字面を正とし、signatures.md 第3.6節の例へ写す（R40.36 がそれを期待として読む）。
- **触るファイル**: 新しい例のモジュール。
- **完了条件**: 四つの位置の `#guard`。既定の `lake build`、A-L。
- **依存**: R40-L.11c、R40-L.01c（公開名の切り替えの後の Checked* の型で確かめる）。
- **見込み**: 30〜60 分。

### R40-L.12a `String.fromCharacters` の変換の関係の下層の署名と応答の定理（J-R40-18 の案 A）

- **目的**: 下層のモジュールに `String{r | characterCount(r) = L(cs)}` の精密な署名と、全ての入力から正常値の応答とその篩を示す応答の定理を置く。参照先の切り替えと合成表の行の接続は L.12b で行う（RV-R40-plan-3 の所見4）。
- **触るファイル**: `L/StandardStringOrdinaryResponse.lean`（又は新しい下層のモジュール）。
- **完了条件**: 応答の定理、既定の `lake build`、A-L。この単位だけでは Rust の単位を起動しない。
- **見込み**: 45〜75 分。

### R40-L.12b `String.fromCharacters` の参照先の切り替え・合成応答の接続・実表と実入口の局所例（J-R40-18 の案 A）

- **目的**: p309 の `Primitive.provider`・`Primitive.signature` を `source5` から切り替え、冒頭の表の組込みの行の5ファイルの p309 の場合（`StandardModelCollectionRows.lean:266` の `PureRow.string .p309 .fromCharacters rfl rfl rfl`、`StandardModelCollectionInputs.lean:733` ほか）を新しい応答へ接続し直し、四条件の (1)〜(4) を同じビルド可能な単位でそろえる。
- **触るファイル**: 冒頭の表の組込みの行の5ファイル、`L/StandardModelResponse.lean`、新しい例のモジュール。
- **完了条件**: 四条件。(4) の入力は R40.37 と同じ。
- **依存**: R40-L.12a。
- **見込み**: 60〜90 分。

### R40-L.10 内部名 `Example.pathBases` の改名（J-R40-9 の #16 が案 A のとき）

- **目的**: 合成表の発行の内部名を `Process.pathBases` へ改める。
- **触るファイル**: `L/StandardModelSignatures.lean`（p156 の名前）、p156 の行ごとの場合を持つ `L/StandardModelScoped.lean`・`L/SurfaceStandardSupport.lean`（`git grep -l "case p156 =>" formal/` で確かめた）と、名前を引く全てのファイル（`git grep -l Example.pathBases formal/` で数えて依頼文に写す）。
- **完了条件**: 四条件の (1)〜(3)。定理の名前の波及を results.md に書く。
- **見込み**: 30〜60 分。
