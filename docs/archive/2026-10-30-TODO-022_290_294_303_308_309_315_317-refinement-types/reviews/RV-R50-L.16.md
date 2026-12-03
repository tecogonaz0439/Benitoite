# RV-R50-L.16 のレビュー（Scope の受理の拒否の理由を揃える。Lean 先行）

- 対象: 作業木 作業木のブランチ `m014/r50-l.16`（`1f3a8ff929e91d0a0e14da5fd37893a7b1061d73`）。基は `e9c67063c`。
- レビューア: Claude（2026-11-25）。リポジトリは変えていない。試しの実行は mpgz690edgew の `<mpgz690edgew の作業用の置き場>/rv-r50-l.16/` に置いた（`probe/`、`axioms-all.*`）。一時の worktree は作っていない（Rust が受理した入力がなく、手順 3 に進まなかったため）。

## 受け入れ

**可。** 定義は設計者の決定 1〜4 に合い、主言明・公理・仮定の文は変わらず、`@[csimp]` の等式は全体の等号のまま保たれている。公理の依存は、記録の一覧に漏れていた定理を足して 73 件を調べ直し、全件が標準の三つ以下で `sorryAx` はなかった。懸念 1 の形は Rust の `.bnt` として作れなかった（下の「懸念 1 の再現の結果」）。下の軽の指摘は、取り込みの前に直しても、R50.22 の取り込みや改造の保管の時にまとめて直してもよい。

## 指摘

| # | 重さ | 箇所 | 問題 | 修正案 |
|---|---|---|---|---|
| 1 | 軽 | `r50-l.16/axioms.lean`、results.md「公理の依存」 | 文を直した定理のうち、`ScopeAccept.acceptBody_some`・`acceptBody_sound_unrecorded`・`acceptBody_some_unrecorded`・`OpenScopeAccept.acceptBody_no_ranges_of_closed`・`CheckAccept.Accepted.def_body_no_ranges`・`acceptDef_no_ranges`・`acceptDef_no_ranges_of_closed` と、証明を変えた `AcceptIndex.acceptOccurrence_congr` が一覧にない。results.md が主言明として挙げる `legacy_checkProgramAccepted_main` もない。レビューで足して調べた結果は全件 `propext`・`Classical.choice`・`Quot.sound`（下の「問題なしを確かめた点」）なので、結論は変わらない | 一覧に 9 件を足し、表の件数（「計 18 件」）を直す |
| 2 | 軽 | `Surface/AtScopeAccept.lean` の `acceptRecord`、`dispatch_cases` | `source? = none` の腕を `.ok ()` にしたので、`acceptRecord … = .ok ()` は由来の認定を含意しなくなった。`at_dispatch_total`・`Accepted.at_dispatch` は仮定に `dispatched = true` があり `acceptRecord_dispatched` と合わせて従来の内容を得られるが、`dispatch_cases` の右の選言は `dispatched = true` を持たないので、文は同じでも中身が弱くなった（使うのは監査の `#print axioms` だけ）。また、将来 `dispatched` の定義が変わってこの腕に届くと、黙って受理する向きに倒れる | 腕を `.error .notCovered` にする（未知・超過の理由は返さないので決定 4 に合い、拒否の向きに倒れる）か、`dispatch_cases` の右の選言に `dispatched … = true` を加える。どちらでも 01-12「At の成功値の局所解析と受理」の `dispatch_cases` の説明は今のままでよい |
| 3 | 軽 | `ScopeAccept`・`OpenScopeAccept`・`CheckAcceptBase` | 「印は受理を変えない」を定理にしたのは `acceptOccurrence_ok_iff`・`acceptBody_ok_iff`（閉じた由来の判定）までで、`OpenScopeAccept.acceptBody` と入口（`acceptFn`・`acceptDef`）の版がない。読めば `acceptBody_ok_iff` と `acceptOccurrence_ok_iff` から従うが、01-12・07-04 は印が「受理するかどうかを変えない」と入口の水準で述べている | `OpenScopeAccept.acceptBody_ok_iff`（印 a・a' で ok が同値）と、`acceptFn A n k b = .ok () ↔ (acceptAt A n b = .ok () ∧ ScopeAccept.acceptBody … false = .ok ())`（`acceptDef` も同様）を足す。数行で済む |
| 4 | 軽 | `formal/SurfaceCheck/Main.lean` の `scopeRunsJson` の docstring、07-04 の予算入力の段落 | 欄の形（`key`・`legacy`・`at`、`stopped` の `{scope, resource}` か null、`wholeOperations`）の正が改造のディレクトリの `run-state-contract.md` だけにあり、コードのコメントもそれを引く。改造を保管すると、R50.22 以降の両側の照合の契約が設計書から読めず、コメントは `docs/archive/` を指すことになる | 改造の保管までに、形と値の意味（最後の Run、上限を超えた計上は加えない、内側だけ超過して回復した場合は null）を 07-04「交換の形式の版」か予算入力の段落へ写し、コメントは 07-04 の節を引く形にする。R50.22 で Rust 側の書き出しを入れる時にまとめてよい |
| 5 | 情報 | results.md「計画からのずれと申し送り」の最後の項（懸念 1） | 下の再現の結果のとおり、この形は標準署名の widen の被覆の許容で両側とも拒否されるので、P1 の違反にはならない。`nonAbsoluteReason` の「失敗する位置がなければ `notCovered`」の分岐も、型付けを通った入力からは届かない（規則の選ぶ位置が一つしかなく、二つ目の位置を持つのは二つの widen だけで、その二つ目は許容で一つ目を覆う必要があるため） | 申し送りを「作れない。理由は widen の許容」と閉じる。分岐はそのまま残してよい（届かないことを定理にするには型付けの許容を受理の入口へ持ち込む必要があり、割に合わない） |
| 6 | 情報 | 01-12「Scope の必須の判定の受理と拒否の理由」の表の `unknownSource` | 「予算を超えずに」は、内側だけ超過して回復した場合を含むかが表だけでは読みにくい（下の段落で回復は超過とみなさないと定めているので、規範としては足りている） | 「旧と At のどちらの最後の Run も超過せずに」と書くと表だけで閉じる |
| 7 | 情報 | `formal/SurfaceCheck/Main.lean` の `runs` | 報告のために二つの解析を本体ごとにもう一度走らせる。計時（`checkNanos`）の外なので比較には影響しないが、`surfaceCheck` の外側の時間を測る記録（R50-L.15 の約 39 秒と比べるもの）は、この分を含むことになる | 時間の比較を記録するときに、外側の時間がこの分を含むと一言書く |

## 懸念 1 の再現の結果

**再現しなかった。作れない理由は、規則の選ぶ位置が一つしかなく、二つ目の位置を持つ規則付きの呼び出しは `Scope.widenPathIn`・`Http.widenRequestIn` だけであり、その二つ目（行き先）は標準署名の許容で一つ目（元の契約）を覆わなければならないことである。**

### 読んだ箇所と推論

- Lean: 本番の規則（`ScopeRules.lean` の `checkRule`・`projectRule`）の `index` は常に長さ 1 の列を返す。したがって `acceptIxs` の「選ばない位置」は契約の列の 2 番目以降だけである。範囲の位置を二つ持つ規則付きの宣言は widen の二つだけである（`builtin_range_positions` の表、Lean の `CompletionAgreement.lean` の `.covers 0 1`）。
- Rust: `required_ranges` も状態ごとに一要素の列を返し（`accept.rs`。番号付けの停止・パイプも一要素）、`accept_call` は位置 0 だけを照らす。これは懸念の記述のとおりである。しかし `scoped_calls.rs` の受理のループは、`accept_call` の後に必ず `admits_indices` で標準署名の許容（`RangeAdmission::Covers { outer: 1, inner: 0 }`）を確かめ、型付けの段（`symbolic_ranges`・`admits`）でも同じ許容を確かめる（02-05「規則が選ぶ位置だけに被覆を要求し、列の個数・種類と widen の被覆は標準署名でも検査する」）。
- 被覆の判定（`RangeExpr::covers`、`RangeIndex::covers`、`scope_value_covers`）では、起点付きは起点付きだけを、秘密は秘密だけを、範囲変数・節の剛な範囲変数は同じ変数だけを覆い、Top でない絶対範囲・絶対の Top のどちらも覆わない。したがって位置 0 の契約が絶対範囲（Top を含む）なら、行き先も絶対範囲でなければ許容に失敗する。位置 0 の契約が絶対範囲でないなら、懸念の前提（選ぶ位置が絶対範囲の契約で覆われる）を満たさない。

### 実行した試し

mpgz690edgew の `<mpgz690edgew の作業用の置き場>/repo/target/debug/benitoite`（11-24 22:47 のビルド）で `check` した。repo の HEAD は `cff690272` で、基 `e9c67063c` との Rust の差はない。ビルドの後に入った Rust の変更（R50.20n など）は、`typeck/scope`・`typeck/scoped_calls.rs`・`types/`・`builtins/table.rs` に触れていない（`git log --since="2026-11-24 12:00"` で確かめた）。各入力の末尾に空の `main` を足した。

| 入力 | 形 | Rust の結果 |
|---|---|---|
| p1 | `checkPathIn("/data/a")` の成功値を `Scope.PathIn["{root}/**"]` へ widen | 終了 2、E0519（widen、`notCovered`） |
| p2 | 同じ成功値を `Scope.PathIn["{secrets}"]` へ widen | 終了 2、E0519（widen、`notCovered`） |
| p3 | `[range R: path]` の関数で、同じ成功値を `Scope.PathIn[R]` へ widen | 終了 2、E0519（widen、`notCovered`） |
| p4 | 動的なパターンの成功値（Top）を `Scope.PathIn["{root}/**"]` へ widen | 終了 2、E0519（widen、`unknownSource`） |
| p5 | p1 をパイプ（`value \|> Scope.widenPathIn()`）で書いた | 終了 2、E0519（widen、`unknownSource`） |
| p6 | Top の引数 `value: Scope.PathIn` を `Scope.PathIn[R]` へ widen | 終了 2、E0519（widen、`notCovered`） |
| p8 | ハンドラの節の剛な範囲変数へ、注釈なしの widen の結果を単一化で合わせる | 終了 2、E0519（widen、`notCovered`） |
| p9 | 範囲変数へ、注釈なしの widen の結果を単一化で合わせる | 終了 2、E0519（widen、`notCovered`） |
| p10 | 起点付きの引数を取る関数の引数の位置に widen を入れ子にした | 終了 2、E0519（widen、`unknownSource`） |
| p11 | `Http.widenRequestIn` で、既知の要求を `Http.RequestIn[R]` へ widen | 終了 2、E0519（widen、`notCovered`） |
| p7（対照） | 同じ成功値を `Scope.PathIn["/data/**"]` へ widen | widen は受理。後続の `pathInValue(path: wide)` が `unknownSource` で拒否（既存の `legacy-widen` と同じ。`legacy-widen.bnt` も同じ診断で拒否し、`legacy-widen-counterpart.bnt`・`based-widen.bnt` は受理した） |

Rust が受理した懸念 1 の形の入力はないので、交換への書き出しと新旧の `surfaceCheck` の比較（手順 3）は行っていない。p1 の入力は次のとおりである（ほかは widen の注釈・引数だけが違う）。

```text
import Benitoite.Unofficial.Scope
function sample(bases: Scope.PathBases, input: String) -> String
 bind checked <- Scope.checkPathIn(pattern: "/data/a", path: input)
 return match checked with
 case Result.Ok(value) -> bind wide: Scope.PathIn["{root}/**"] <- Scope.widenPathIn(path: value)
 Scope.pathInValue(path: wide)
 case Result.Error(_) -> "missing"
 end match
end function
function main() -> Unit
 ()
end function
```

なお、同じ「Rust は受理し Lean の旧の受理は絶対範囲でない契約で拒否する」向きの差は、Rust の局所解析が At の由来（`ScopeBound::Selected`）を認定し、Lean の At の解析が振り分けない場合にも起こりうる。これは懸念 1 ではなく At の認定の一致の問題であり、F-CONN の at-entry の比較（本単位の新旧で 74 件の判定が一致）が受け持つ範囲である。

## 問題なしを確かめた点

1. **定義が決定に合う。**
   - 決定 2: `ScopeAccept.acceptBody` の印は `result.1.exceeded.isSome || atExceeded` で、本体単位（地点によらない）である。`acceptIxAt` は絶対範囲でない契約の位置で `Required` の種類だけから理由を選び、契約の形によらず Top の超過の位置を `budgetExceeded` にする。開いた範囲の受理（`OpenScopeAccept.acceptBody`）と索引の版（`closedAcceptIx`・`openAcceptBodyIx`）も同じ印を使う。記号側の選択の `unknownSource` は Top の位置の理由ではないので印の対象外であり、01-12 の表の書き分けと合う。
   - 決定 3: `nonAbsoluteReason` は既知の範囲を `notCovered` とし、状態の順・位置の順の最初の失敗を返す。Rust の `accept_call` の順と同じである。規則があれば必ず拒否する形を保つ（`acceptOccurrence_nonAbsolute`）。
   - 決定 4: `acceptIndex` の引数を `RangeIx` にし、`exceeded` を除いたので、At の受理は `notCovered` しか返さない。
   - 依頼との違い（`acceptFn`・`acceptDef` に引数を足さず、内部で `atExceeded` を計算する）は妥当である。印を `acceptAt` と同じ入力（`primResolve`・`A.limits`・`bodyKey`・`⟨[],0⟩`）の At の解析から作るので、渡し間違いの余地がなく、`Accepted`・`acceptProgram`・主言明の文を変えずに済む。仕様の版は At の解析を三回書くが、実行は `@[csimp]` で索引の版（一度だけ解析し `.1` と `.2` を使う）になる。
   - 依頼との違い（`acceptRecord` の届かない腕を `.ok ()`）は、`acceptRecord_dispatched` で届かないことを示しており妥当である。ただし指摘 2 の改善を勧める。
2. **言明の扱い。**
   - 主言明の置き場（`CheckAccept.lean`・`SurfaceLibrary.lean`・`SurfaceCheckedMainExamples.lean`）と仮定・公理のファイルは差分に含まれない。差分に `axiom`・`sorry` の追加はない。
   - 文を直した定理は、いずれも受理の仮定に印 `atExceeded`（又は実入口の `atExceeded A key body`）を足して一般化しただけで、結論（被覆・範囲の証人・`BodyRanges`・`OccurrenceAccepted`）は変わらない。`OccurrenceAccepted` と `BodyRanges` の定義は変えず、`acceptOccurrence_ok_iff` で印 `false` 相当の形へ移している。`acceptBody_occurrence` だけは結論の印も `… || atExceeded` になったが、仮定と同じ印であり弱めていない。
   - `@[csimp]` の `acceptFn_eq_ix : @acceptFn = @acceptFnIx`・`acceptDef_eq_ix` は文が変わらず、全体の等号のままである。`acceptBody_eq_ix`・`openAcceptBody_eq_ix` も印を引数に足した全称の等号である。
   - `#print axioms`: 記録の `axioms.lean` の 62 件に、指摘 1 の 9 件と `Accepted.at_body`・`at_method` を足した 73 件を、`r50-l.16` の作業木（`1f3a8ff92`、ビルド済み）で `lake env lean -M 12288` に渡した（終了 0、外側 0.96 秒、最大常駐 3,998,240 KiB）。`allOk_eq_ok_iff` は `propext`、`acceptRange_ofIndex_ok_iff`・`acceptRanges_ofIndex_ok_iff`・`AtScopeAccept.acceptIndex_sound`・`acceptCall_sound`・`acceptCall_widen` は `propext`・`Quot.sound`、残りの 66 件は `propext`・`Classical.choice`・`Quot.sound` であり、記録の表と一致する。`sorryAx` はない。
3. **受理の集合。** `*_ok_iff` 群は「新しい定義で印を変えても ok は変わらない」を示す。旧の定義との一致は一つのビルドの中で定理にできないが、読めば次のとおり従う。旧の絶対範囲でない分岐は `.error .unknownSource`、新は `.error (nonAbsoluteReason …)` でともに拒否である。At の側は、旧の `acceptIndex` が `some` でしか呼ばれておらず、旧の `acceptRecord` の `none` 腕は振り分けた記録から届かない（`acceptRecord_dispatched`）。したがって印 `false` の新の受理は旧の受理と同じであり、`*_ok_iff` で印 `atExceeded` の実入口も同じになる。経験の側では、`cmp-at-entry.jsonl` 74 行・`cmp-calls.jsonl` 39 行・`cmp-budget.jsonl` 4 行を数え、`sameVerdict`・`sameReport` が全行 true であることを確かめた。`compare.py` は時間の欄と `scopeRuns` だけを除き、理由の名前だけを伏せて判定を比べている。三段で理由が変わった行はなく、決定 3 の `notCovered` の分岐は F-CONN の入力では通らない（Lean の例 B が受け持ち、比較の負例は design-options の作業の並びの手順 4 で R50.22 が足す）。
4. **`scopeRuns` と契約の文書。** `bodyRuns` は受理と同じ索引の表で二つの解析を走らせ、`bodyRuns_eq` が旧の Run・At の Run が受理の使う解析の `.1` に等しく、At の超過が `atExceeded` に等しいことを示す。`programRuns` は `acceptProgram` と同じ順（`q.defs`、`q.impls` ごとの `q.methods`）・同じ鍵・同じ局所の個数で並べる（読んで確かめた。定理はない）。定義を一つ選ぶ実行は `acceptDef` と同じ鍵と `d.coreParams.length` を使う。型付けで拒否した入力でも欄を書く（`cmp-calls.jsonl` の型付けの誤りの行に `scopeRuns` がある）。07-04「交換の形式の版」の版は入力の文書の版であり、報告の欄を足すことは版を変えない。報告を読む既存の台本（`formal/tests` の Python、`desugar_export` の Rust）を探し、`surfaceCheck` の報告の欄の集合を厳密に照合する箇所はなかった（`BTreeSet` で欄を照合するのは入力の `scopeAcceptance` だけ）。
5. **01-12・07-04 の変更。** 01-12 の表と段落は、絶対範囲でない契約の理由の決め方、Top の理由の印、回復を超過とみなさないこと、印が受理を変えないことを定めており、実装者が判断できる。01-12 の予算の段落（At は旧と別に同じ `Limits`）は変えていない。Rust 側の 01-06・02-05・02-10 は「受理に使う最後の解析の状態」（一つの Run）を前提に書かれており、二つの Run とは今も食い違うが、これは本単位の前からある差で、R50.22 が直す割り当てである。理由の分類（既知なら `notCovered`、未知なら `unknownSource`、超過なら地点によらず `budgetExceeded`、widen の許容の失敗も先に Required で分類）は 02-10 と食い違わない。

## 処置（取りまとめ、2026-11-25）

軽 1〜4 と情報 5〜7 を、作業者が `7b652c38d86b66d07f07516c0cc6bc4d11533e3d` で処置した。指摘ごとの処置は [R50-L.16 の記録](../r50/r50-l.16/results.md)の「レビューの処置（RV-R50-L.16）」にある。届かない腕は `.error .notCovered` にした。入口の水準の定理（`acceptFn_ok_iff`・`acceptDef_ok_iff`・`OpenScopeAccept.acceptBody_ok_iff`）を足した。`scopeRuns` の正は 07-04 に写した。処置の後も、直す前の L.16 と比べて判定・理由・`scopeRuns` は全行一致した。`#print axioms` の 78 件は、標準の公理だけに依存している。取りまとめが差分を読み、処置が修正案に合うことを確かめて取り込んだ。
