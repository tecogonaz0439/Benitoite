# R40-L.07b: リストのリテラルの長さの補題を判定の補題の表に足す

2026-11-19。Claude（Opus 5.5 のサブエージェント）が行った。R40-L.07 の続きである。

## 着手前の読み（足す場所と波及）

実装の前に読んだ結果を記す。主な言明の前提・結論を変える必要は無いと判断し、実装へ進んだ。

### 足す場所

| 場所 | 現状 | 足すもの |
|---|---|---|
| `BuiltinLemma`（`Refinement/PreparedLeafSyntax.lean`） | 16 構成子。`deriving DecidableEq`。交換の JSON は `Exchange/RefinedJson.lean` の `deriving instance ToJson, FromJson` が導出する | 構成子 `listValueLength`（引数なし）を末尾に足す。JSON は導出で増える |
| 候補の表 `BuiltinSchema.candidates`（`Refinement/BuiltinSchema.lean`） | 登録種類と実際の項の引数から有限の候補の述語を作る。既定の腕 `_, _ => []` | 引数がちょうど一項の `listValue slots` のとき、候補 `List.length(listValue slots) = slots.length`（`.eq (.measure .listLength (.listValue slots)) (.integer slots.length)`）だけを作る |
| 葉の検査 `PreparedLeaf.checkRaw`（`Refinement/BuiltinLogic.lean`） | `closed`・`lengthNonnegative`・`sameObservation`・`valueSlotTransfer` 以外は既定の腕（参照列が空、かつ候補のどれかと構造一致） | 変えない。新しい構成子は既定の腕に入る |
| 候補の健全性 `BuiltinSchema.candidates_sound_at`（同） | 候補の各腕について、任意の置換 ν と全域の解釈 η で `(predBind ν p).interpret η = true` を示す | 新しい腕の場合を足す。根拠は `termBind` がスロットの列 `bindSlots` の長さを保つこと、`Term.interpret` が `listValue` を `observeSlots` の列（長さを保つ）として返し、`Observation.measure .listLength` がその要素の数を返すことである。閉性・観測の成功は仮定しない（観測できないスロットも要素として数える） |

健全性の連鎖は既存のまま通る。葉の健全性 `PreparedLeaf.raw_sound_at` の既定の腕は `candidates_sound_at` を使い、核の検査の健全性 `Certificate.sound_at`（`.leaf`）、反駁の `builtin_sound_at`（`.builtin`）、導出への接続 `PreparedLeaf.raw_entails`（`CertificateEntails.lean`。最後の腕は `cases hl : l.lemma <;> simp_all [PreparedLeaf.checkRaw]`）、旧形の `PreparedLeaf.raw_of_check`（`CertificateLegacy.lean`。`check` は新しい構成子に偽を返す）は、構成子ごとの場合分けを `simp_all` で閉じるか既定の腕で受ける。正規化（`normalize`）は葉の述語を他の述語と同じく線形化し、`List.length(listValue slots)` を鍵（原子）として扱う。正規化の健全性 `normalize_holds_at` は述語の形によらない。

### 主な言明への波及

- 07-04 の主な言明の7ファイル（`MainStatements`・`MainTheorems`・`MainEffects`・`Typing`・`Semantics`・`Step`・`External`）は補題の表を参照しない。触らない。
- `CheckAccept.checkProgramAccepted_sound` の前提（`input.Sound`・`NamesComplete`・`DefSupport`・`ImplSupport`・`ImplNamesComplete`・`Extends`）と結論は、補題の表を名指ししない。証明書（`logicCertificates`）は核の `Certificate.check` が再検査し、その健全性は上の連鎖による。言明は変わらない。
- `program_typed`（`StandardModelProgram.lean` ほか）は標準の本体の型付けであり、補題の表を使わない。
- 公理・信頼条件は足さない。

### 実入口の既定（証明書が無いとき）は変えない

`logicProof`（`Surface/CheckInferCertificates.lean`）の既定は、同じ前提の `use`、閉じた葉、`CheckPropositional.candidate` の順である。この単位は既定を変えず、新しい補題は証明書（`logicCertificates`）で渡す。依頼の「判定の補題の表に足す」「証明書は検査器の `certificate.check` を通るものだけを渡す」に従った。既定の候補に足すかは検査器の変更なので、申し送りに書く。

## 結論

- 判定の補題の表に `listValueLength` を足した。候補は「引数がちょうど一項の `listValue slots` のとき `List.length(listValue slots) = slots.length` だけ」である。健全性 `BuiltinSchema.listValueLength_sound_at`（任意の置換 ν・全域の解釈 η で真）を証明し、`candidates_sound_at` に場合を足した。公理・信頼条件は足していない。主な言明・既存の定理の言明は変えていない（照合は下の表）。
- 新しい補題の葉を `Refutation.builtin` で加えた証明書を渡すと、実入口 `checkProgramAccepted` は束縛の位置のリテラル `bind a: List[Integer]{v | List.length(v) = 2} <- [1, 2]` を受理し、長さ3を拒否する。値でない要素 `[1, block 2 end block]`・局所の変数の要素 `[x, x]` も同じである。J-R40-5 の案 A の束縛の位置の目標は、証明書を渡す条件で成り立つ。
- **引数の位置に直接書いたリテラル `same(xs: xs, ys: [1, 2])`（逆変の位置）は今も拒否する。** 原因は補題の表ではない。値でない引数として先に束縛され、束縛の型が推論した通常の `List[Integer]` なので、問い合わせ `[0,1,1,0,2,1]` の義務 `L(var 0) = L(var 1)` の前提が `L(var 1) = 2`（xs の篩）だけになり、束縛した引数の長さの事実が無い（`#guard` で確かめた）。受理させるには推論がリテラルに長さの篩を付ける必要があり、検査器の推論の変更なのでこの単位では行っていない。局所の変数を挟む形 `bind ys: List[Integer]{v | L(v) = 2} <- [1, 2]` の後の `same(xs: xs, ys: ys)` は受理し、`L(xs) = 3` と長さを越える篩を拒否する。
- 証明書を渡さない既定（`logicCertificates` が空）は変えていないので、要素のあるリテラルを今も同じ位置で拒否する（`#guard` で確かめた）。

## 足した補題と健全性の証明

```lean
-- PreparedLeafSyntax.lean（BuiltinLemma の末尾）
  | listValueLength

-- BuiltinSchema.lean（candidates）
  | .listValueLength, [.listValue slots] =>
      [.eq (.measure .listLength (.listValue slots)) (.integer slots.length)]

-- BuiltinLogic.lean
theorem listValueLength_sound_at (slots : List (Option Term))
    (ν : ObservationEnv) (η : ObservationEnvModel) :
    (predBind ν (.eq (.measure .listLength (.listValue slots)) (.integer slots.length))).interpret η = true
```

証明は、`termBind` が `listValue` を `listValue (bindSlots ν slots)` に写し、`bindSlots` がスロットの数を保つこと（非公開の `bindSlots_length`）、`Term.interpret` が `listValue` を `observeSlots` の列として返し、それもスロットの数を保つこと（非公開の `observeSlots_length'`。観測できないスロットも `none` として数える）、`Observation.measure .listLength` が要素の数を返すことを `simp` で合わせる。閉性・観測の成功・要素の型を仮定しない。`candidates_sound_at` の新しい腕は、候補が一つであることからこの定理へ渡す。`PreparedLeaf.checkRaw` は既定の腕（参照列が空、かつ候補と構造一致）で新しい構成子を受けるので変えていない。`PreparedLeaf.raw_sound_at`・`raw_entails`・`raw_of_check`・`Certificate.sound_at`・`Certificate.sound`・`builtin_sound_at` は証明を変えずに通った（作業末の既定 build）。

Set の値の大きさは重複を除くので対象にせず、`setValue` の引数は候補を作らない（`BuiltinLogicExamples` で拒否を確かめた）。

## 主な言明への波及

無い。`statements.py`（R40-L.13d の台本の基準を B_WORK `6d06ef8d…` に替えた写し）で、主な言明の7ファイルの全バイトの一致と、`checkProgramAccepted_sound`・`desugar_typed` などの16言明の一致を確かめた（`PASS`）。A-L で、主な定理・実入口の健全性・足した補題と葉・証明書の健全性の18定理と、変えた6モジュールの全2,631宣言が許す三つの公理だけに依ることを確かめた。

## `#guard` の判定の前後

全て `Surface/ListLiteralEntryExamples.lean` にある。実入口は `CheckAccept.checkProgramAccepted (certifiedInput defs) accept (source defs)`。`certifiedInput` は推論の問い合わせごとに証明書を探し、核の `Certificate.check` を通ったものだけを渡す。探索は、前の単位の反駁の探索（補題の葉なし）を先に試し、閉じなければ問い合わせの線形の鍵に現れる `List.length(listValue slots)` ごとに `listValueLength` の葉を `Refutation.builtin` で加えて試す（核と同じ鍵の表を使う）。`plain…` は証明書を渡さない `input defs` の実入口である。

| 入力 | R40-L.07 | この単位 | 理由 |
|---|---|---|---|
| `bind a: {L(v)=2} <- [1, 2]`（`accepted`） | 偽（`#guard_msgs` で記録） | 真 | 補題の葉 `L(listValue [var 1, var 0]) = 2` が目標と一致し、核が再検査する |
| 同じ入力の `rejectedAt … [0,0,1]` | 真 | （受理に変わったので外し、証明書なしの `plainRejectedAt … [0,0,1]` を真として置いた） | 既定は変えていない |
| `{L(v)=3} <- [1, 2]` の `rejectedAt [0,0,1]` | 真 | 真 | 葉は `= 2` だけを出すので反駁が見つからない |
| `{L(v)=2} <- [1, block 2 end block]` | 拒否 | 受理 | 長さは要素の値によらない |
| `{L(v)=3} <- [1, block 2 end block]` | 拒否 | 拒否（`[0,0,1]`） | |
| `{L(v)=2} <- [x, x]` | 拒否 | 受理 | 同上 |
| `{L(v)=3} <- [x, x]` | 拒否 | 拒否（`[0,0,1]`） | |
| `{L(v)=0} <- []`・`{L(v)=1} <- []` | 受理・拒否 | 受理・拒否 | 閉じた目標。証明書なしの受理も `plainEntry` で確かめた |
| `same(xs: xs, ys: [1, 2])`、`L(xs) = 2`（逆変の位置） | 拒否 | 拒否（`rejectedAt [0,1,1]`） | 引数の束縛の型が通常の List で長さの事実が無い。問い合わせ `[0,1,1,0,2,1]` の目標 `L(var 0) = L(var 1)`・前提一つ・証明書なしを `#guard` で確かめた |
| 同じで `L(xs) = 3`、及び篩 `L(ys) = L(xs) + 1` | 拒否・拒否 | 拒否・拒否 | |
| 篩の無い `same` への同じリテラル | 受理 | 受理 | |
| 新: `bind ys: {L(v)=2} <- [1, 2]` の後に `same(xs: xs, ys: ys)`、`L(xs) = 2` | — | 受理 | 束縛の位置は補題の葉、引数は値の `ys` の篩で閉じる |
| 新: 同じで `L(xs) = 3`、及び篩 `L(ys) = L(xs) + 1` | — | 拒否・拒否 | |
| 新: 葉の核の検査（`= 2` は通り、`= 3` は通らない） | — | 真・真 | |
| 局所の変数を挟む tail(append) の5件 | 受理・拒否・拒否・拒否・受理 | 同じ | 補題の葉なしの探索を先に試すので、証明書は前と同じ |

`BuiltinLogicExamples.lean` に、`listValueLength` の候補がちょうど一つで期待の述語と構造一致すること、束縛の変数と観測のないスロットを含む葉・空のリストの葉の受理、長さの違い・別のリスト・リストの値でない引数・余分な引数・参照列・向きを変えた等号・Set の値の拒否、任意の ν・η での意味（`raw_sound_at` 経由）の例を足した。

## 完了条件と検査

コマンド中の `<lake-locked>` は `<repo>/private/tools/lean/lake-locked.sh`、`<locks>` は依頼で指定した共有ロックの置き場、Lean の作業場所は作業木の `formal`。ロックは他の作業木の担当と共有で、待ちの秒数を `wait=` に示す。

| 確認 | コマンド | 結果 |
|---|---|---|
| 開始版の既定 build | `/usr/bin/time -l env LAKE_LOCK_DIR=<locks> <lake-locked> claude build` | 済み。`Build completed successfully (2554 jobs).`、`[lake-locked] wait=15s run=0s rc=0`、外側 15.81 秒、最大常駐量 98,205,696 バイト。依頼の「.lake はまだ無い」と異なり、生成物が既にあった |
| 補題の表までの対象の build | `… claude build Benitoite.Release.Refinement.BuiltinLogic` | 済み。終了0、`Build completed successfully (64 jobs).`、外側 2.57 秒、最大常駐量 810,663,936 バイト |
| 補題の例の単一ファイル（1回目） | `… claude env lean -M 12288 Benitoite/Release/Refinement/BuiltinLogicExamples.lean` | 終了1。候補の列を `=` で比べた例が `decide` で評価できない（`Pred` の等号の決定は非構成的）。構造の等号 `predEq` で比べる形に直した |
| 同（2回目） | 同上 | 済み。終了0、`wait=10s run=1s rc=0`、外側 10.99 秒、最大常駐量 843,333,632 バイト |
| 例のモジュールまでの対象の build | `… claude build Benitoite.Release.Refinement.Surface.ListLiteralEntryExamples` | 終了1。例のモジュールの316行（引数の位置のリテラルの受理）だけが偽。`wait=1142s run=1327s rc=1`、外側 2,468.78 秒、最大常駐量 5,334,089,728 バイト |
| 原因の表示（一時の写し、リポジトリに置かない） | 例のモジュールの写しに cbv で評価した実入口の結果と問い合わせを表示する行を足し、`env lean -M 12288 <写し>` | 3回。1・2回目は表示の書き方の誤り（非計算的な定義への `#eval`、`Repr Pred` が無い）で何も表示せず終了1。3回目は表示の一つが名前の曖昧さで終了1だが、実入口の結果 `[0, 1, 1]` での拒否と、上の問い合わせの目標・前提・証明書なしを表示した（`wait=10s run=9s`） |
| 例のモジュールの単一ファイル（直した後） | `… claude env lean -M 12288 Benitoite/Release/Refinement/Surface/ListLiteralEntryExamples.lean` | 済み。終了0、`wait=357s run=43s rc=0`、外側 400.58 秒、最大常駐量 2,851,340,288 バイト |
| 作業末の既定 build | `/usr/bin/time -l env LAKE_LOCK_DIR=<locks> <lake-locked> claude build` | 済み。終了0、`✔ [1260/2554] Built Benitoite.Release.Refinement.BuiltinLogicExamples (2.6s)`、`ℹ [2487/2554] Built Benitoite.Release.Refinement.Surface.ListLiteralEntryExamples (214s)`（`ℹ` は `#print axioms` の表示）、`Build completed successfully (2554 jobs).`、`[lake-locked] wait=0s run=673s rc=0`。外側 673.37 秒、最大常駐量 7,191,035,904 バイト。警告は 635 件で、開始版の build と同数であり、変えたモジュールからの警告は無い。[記録](build.log) |
| A-L | `… claude env lean -M 12288 ../docs/…/r40/r40-l.07b/axioms.lean` | 済み。1回目は監査の本体が `A-L PASS` を出した後、末尾の JSON の表示の一行の構文の誤りで終了1。直した2回目は終了0、`A-L PASS: 6 modules, 2631 declarations; axioms ⊆ [propext, Classical.choice, Quot.sound]`。`#print axioms` の18件も同じ三つだけ。`wait=20s run=2s rc=0`、外側 21.43 秒、最大常駐量 2,606,514,176 バイト。[記録](axioms.log) |
| 主な言明の照合 | `python3 …/r40/r40-l.07b/statements.py` | 済み。終了0、7ファイル完全一致、16言明一致、`PASS: main statements, core typing rules, desugar_typed, checkProgramAccepted_sound`。[記録](statements.log) |

全比較（`scripts/check-formal.sh`）・Rust の検査・`scripts/check.sh` は依頼どおり未実施である。単位の四条件の (1)〜(3) は、標準表の参照先を切り替えないので該当しない。(4) の実入口の局所確認は上の `#guard` である。一つのコマンドが40分を超えたことは無い（最長は例のモジュールまでの対象の build の外側 2,468.78 秒で、うちロック待ちが 1,142 秒）。所要は着手から作業末まで約 95 分である。

なお、共有の一時領域で、例のモジュールまでの対象の build の記録のファイル名が別の担当の記録と重なり、後半に別の担当の build（2553 jobs、1,200 秒）の出力が書き込まれた。上の表の数字は前半の私の起動のものである。

## 変更したファイル

| ファイル | 変更と理由 |
|---|---|
| `formal/Benitoite/Release/Refinement/PreparedLeafSyntax.lean` | `BuiltinLemma` の末尾に `listValueLength` を足した |
| `formal/Benitoite/Release/Refinement/BuiltinSchema.lean` | `candidates` に新しい腕を足した |
| `formal/Benitoite/Release/Refinement/BuiltinLogic.lean` | `listValueLength_sound_at` と非公開の長さの補題二つ、`candidates_sound_at` の場合 |
| `formal/Benitoite/Release/Refinement/BuiltinLogicExamples.lean` | 新しい補題の受理と改竄の拒否、意味の例。既存の例（`registry_100` など）は変えていない |
| `formal/Benitoite/Release/Refinement/Surface/ListLiteralEntryExamples.lean` | 証明書の探索に補題の葉を加える形、証明書なしの実入口、`#guard` の書き換えと追加、説明の更新 |
| `docs/design/01-spec/01-12-core-calculus.md` | 「登録済みの有限な論理補題」の表に listValueLength の行を足し、登録種類を17種類とした |
| `docs/design/07-quality/07-04-formal-semantics.md` | BuiltinSchema などの行を17種類とし、listValueLength の照合を書いた |
| `r40/r40-l.07b/`（新規） | 本書、`axioms.lean`・`axioms.log`、`statements.py`・`statements.log`、`build.log` |

触るファイルの外の Lean のファイルは直していない（依頼の補足の「追随」は要らなかった）。設計書の2ファイルは依頼の「01-12 の写しや 07-04 の対応表に補題の表の記述があれば、同じ変更で直す」による。

## 弱める形の確認（共通の指示3）

失敗を真として返す変更、検査を外す変更は無い。新しい候補は引数の形が `[.listValue slots]` でないとき空の列を返し、`checkRaw` は候補との構造一致と参照列が空であることを要求する（拒否の例を足した）。証明書の探索は例のモジュールの非公開の補助で、核の `Certificate.check` を通らない候補は none のまま（検査器の既定）にした。既存の拒否の行は減らしていない。受理に変わった行は上の表に理由を書き、拒否の対（長さ3）を同じ表に置いた。

## 試験の作成時の関門（test-audit）

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 登録済みの補題 `listValueLength` の葉の検査（候補・構造一致・参照列）と、その葉を含む証明書を渡した実入口 `checkProgramAccepted` の、リストのリテラルを長さの篩付きの位置に置く形の受理と拒否（J-R40-5 の案 A）である。処理系の受理がこの範囲に収まること（P1）を判断する独立の基準になる。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 候補が長さ以外の数や別の向き・別の測度を出すようになったとき、Set の値や余分な引数・参照列を受けるようになったとき（`BuiltinLogicExamples` の拒否の例）。`E_ListRefined` の目標の形や要素の束縛の順が変わって葉が目標に一致しなくなったとき（受理の `#guard`）。長さを越える主張を受けるようになったとき（長さ3の拒否）。引数の位置のリテラルの束縛の型が変わったとき（`[0,1,1,0,2,1]` の問い合わせの `#guard` と `rejectedAt [0,1,1]`）。
3. **既存のテストがその失敗を捕まえないのはなぜか。** 新しい補題の例は他に無い。R40-L.07 の例は補題が無い状態の拒否だけを記録していた。受理の行はそれを置き換え、同じ表に拒否の行（長さ3・越える篩・証明書なし）を置いた。
4. **本番のコードが必要としない差し込み口を要するか。** 要しない。公開の実入口と既存の `logicCertificates` の欄だけを使う。

## 計画からのずれと申し送り

### 処理系への申し送り（R40.15）

処理系の証明書の検査器に同じ補題を足す必要がある。正確な形は次のとおり。

- **構成子**: Lean の `BuiltinLemma.listValueLength`（引数なし）。宣言の順で 17 番目（0 起点の番号 16。`closed` 0 … `measured` 13、`valueBindingRefl` 14、`valueSlotTransfer` 15 の後）。処理系の `builtin_lemma_rank`（`proof/certificate.rs`）のように宣言の順の番号を使う所は 16 にする。交換の JSON は導出により文字列 `"listValueLength"` である（A-L の記録の表示）。葉の例: `{"references": [], "predicate": {"eq": {"right": {"integer": {"value": 2}}, "left": {"measure": {"operation": "listLength", "argument": {"listValue": {"elements": [{"var": {"index": 1}}, {"var": {"index": 0}}]}}}}}}, "lemma": "listValueLength", "arguments": [{"listValue": {"elements": [{"var": {"index": 1}}, {"var": {"index": 0}}]}}]}`。
- **候補**（`schema.rs` の `candidates`）: 引数の列がちょうど一項で、その項が `ListValue(slots)` のとき、`Pred::Eq(Measure(ListLength, ListValue(slots)), Integer(slots.len()))` の一つだけ。他の引数の形（項の数が違う、`ListValue` でない、`SetValue` など）は空の列。スロットは `None`（観測のないスロット）や変数を含んでよい。`slots.len()` はスロットの数（`None` も数える）。
- **葉の検査**（`check_raw`）: 既定の腕と同じく、参照列が空で、葉の述語が候補のどれかと構造一致すること。閉性の検査は無い。
- 証明書の中では、目標に直接の `leaf` としても、反駁の `builtin` としても使える（例のモジュールは後者）。
- 処理系の探索が、リテラルの `E_ListRefined` の義務にこの葉を出すことが要る。Lean の既定（証明書が無いとき）は閉じないので、R50 の全比較では処理系の書き出しがこの証明書を `logicCertificates` に入れる必要がある。
- 引数の位置に直接書いたリテラル（`same(xs: xs, ys: [1, 2])`）は Lean の実入口が拒否する。処理系がこれを受理していれば P1 に反するので、R40.15 で同じ入力を拒否の行として確かめる必要がある。

### その他

- **J-R40-5**: 束縛の位置のリテラルは、証明書を渡す条件で案 A の目標を満たす。引数の位置に直接書いたリテラルの受理は、推論がリテラルに長さの篩を付ける変更（検査器の推論と `E_ListRefined` 以外の規則の経路）が要り、この単位の範囲の外である。案 A の範囲をどこまでにするか（束縛の位置だけか、引数の位置も含めるか）は取りまとめと設計者の判断が要る。
- **既定の候補**: `logicProof` の既定（`CheckPropositional.candidate`）に `listValueLength` の葉を足せば、証明書なしでも束縛の位置のリテラルを受理できる。検査器の既定の変更なので行っていない。
- 控え: `<repo>/work/m014/r40-lean/checkpoints/R40-L.07b-01.patch`〜`-04.patch`（取りまとめの手元の作業領域。本書の根拠ではない）。
- git の書き込み操作はしていない。
