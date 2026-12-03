# R40-L.02b2 の実装の結果

2026-11-19。基準 B_WORK は `8218a0607b229cb2e6f2d97a267b868ecc1fe845` である。`<repo>` は指定された作業木、`<shared>` は指定された控え・ロック・記録の保存先、`<main-repo>` は取りまとめのリポジトリを表す。`S/` は `<repo>/formal/Benitoite/Release/Refinement/Surface/` である。担当は Claude（Opus 5.5 のサブエージェント）。

## 1. 内容

Lean の単位の四条件の (4)（実入口の局所確認）として、R40.14 の受理 (a)〜(d) と拒否 (e)・(f) と同じ入力を、実入口 `CheckAccept.checkProgramAccepted` に通す `#guard` を新しい例のモジュール `S/NonEmptyListEntryExamples.lean` に置いた。前例 `S/CheckedRangeEntryExamples.lean` と同じ形である。公開名は R40-L.02b1 の申し送りどおり `PublicNames.publicKey` で合成表の鍵を引き（b029〜b032、map は b105）、宣言の表 `funs` の既定に置く。呼び出しは公開の引数名 `values`・`value`（map は `value`・`f`）で書く。組込みの表は `StandardModel.builtins` を cbv から隠し、精密な `List.append`（p255）の署名の参照だけを `cbv_eval` の補題 `append_lookup`（`rfl`）で与える。

拒否の行は、実入口の結果が `Except.error (.typing e)` で、`e.kind = .rejected`（打ち切りの `unknown` でない）であることを確かめる（`rejected`）。受理の行は結果が `Except.ok` であることを確かめる（`accepted`）。

## 2. 変更したファイル

| ファイル | 変更 |
|---|---|
| `S/NonEmptyListEntryExamples.lean`（新規、299行） | 入力の定義、証明書の探索、13個の `#guard` と非公開の補助の `#print axioms` |
| `formal/Benitoite.lean` | 末尾に `import Benitoite.Release.Refinement.Surface.NonEmptyListEntryExamples` の一行 |
| [axioms.lean](axioms.lean) | A-L（公開名の鍵の `example`、例が読む公開の定義・実入口・主な言明の `#print axioms`） |
| 本書 | 記録 |

既存の規則・表・本体・例のファイルは触っていない（`git diff --stat B_WORK` は `formal/Benitoite.lean | 1 +` だけ）。Rust と標準のソースの差分は無い（`git diff --name-only B_WORK -- crates` は 0 行）。

## 3. 入力（R40.14 の `refinement_domains` の行と同じ形）

Lean の入力を Benitoite のソースの形で書く。R40.14 の results.md にも同じ入力を書く（四条件の (4)）。型の名前 `NonEmptyList[Integer]` は Lean では展開済みの `nonemptyType int`（`List[Integer]{v | 0 < List.length(v)}`）で書いた。

| 行 | ソースの形 | Lean の定義 | 期待 |
|---|---|---|---|
| (a) | `function use(xs: List[Integer]) -> Unit` の本体 `match NonEmptyList.fromList(values: xs) with case Result.Ok(ne) -> bind h: Integer <- NonEmptyList.head(value: ne); bind t: List[Integer] <- NonEmptyList.tail(value: ne); () case Result.Error(_) -> () end match` | `fromListDef ints` | 受理 |
| (a 対照) | (a) の `t` の型を `List[Integer]{v \| 0 < List.length(v)}` にする | `fromListDef nonemptyInts` | 拒否（tail は空でありうる） |
| (b) | `function use(rest: List[Integer], h: Integer) -> Integer` の本体 `bind ys <- List.append(xs: rest, x: h)`（束縛の型は精密な結果型 `List[Integer]{v \| List.length(v) = List.length(rest) + 1}`）の後 `return NonEmptyList.head(value: ys)` | `appendBoundDef` | 受理 |
| (b 対照) | (b) と同じ束縛の後 `return NonEmptyList.head(value: rest)` | `appendRestDef` | 拒否 |
| (b 直接) | `return NonEmptyList.head(value: List.append(xs: rest, x: h))` | `appendDirectDef` | 受理 |
| (c) | `function use(xs: List[Integer]{v \| 0 < List.length(v)}) -> Integer` の本体 `return NonEmptyList.head(value: xs)` | `refinedParamDef` | 受理 |
| (d) | `function use(value: NonEmptyList[Integer], f: function(value: Integer) -> Integer) -> NonEmptyList[Integer]` の本体 `return NonEmptyList.map(value: value, f: f)` | `mapDef nonemptyInts` | 受理 |
| (d 対照) | (d) の戻り値の型を `List[Integer]{v \| List.length(v) = List.length(value) + 1}` にする | `mapDef (.refined ints …)` | 拒否 |
| (e) | `function use(xs: List[Integer]) -> Integer` の本体 `return NonEmptyList.head(value: xs)` | `plainListDef` | 拒否 |
| (f) | `function use(xs: List[Integer]) -> Integer` の本体 `return match xs with case [h, ..rest] -> NonEmptyList.head(value: xs) case [] -> 0 end match` | `outerMatchDef false` | 拒否（J-R40-12 の案 B） |
| (f 対照) | (f) の腕を `case [h, ..rest] -> h` にする | `outerMatchDef true` | 受理 |
| (f 対照2) | (f) の腕で、照合が加えた対象の変数（ソースには名前が無い。局所の番号 2）を渡す | `outerMatchDef false 2` | 受理 |

(f) には `case [] -> 0` の腕を足した。網羅性の不足で断る形にせず、外側の `xs` の非空が導けないことだけで断るためである。(f 対照2) はソースで書けない形であり、(f) の番号が外側の `xs` を指すことの確認として置いた（第5節）。

## 4. 完了条件

| 条件 | 状態 | 根拠 |
|---|---|---|
| R40.14 の受理 (a)〜(d) と拒否 (e)・(f) と同じ入力の `#guard` | 済み | B1 の出力（下）。13個の `#guard` が全て `true` |
| 四条件の (1)〜(3) | 対象外 | R40-L.02a・R40-L.02b1 で済み（本単位は (4) だけ） |
| 既定の `lake build` | 済み | B1 `Build completed successfully (2551 jobs).` |
| A-L | 済み | 27名、許さない公理なし、誤りなし（第7節） |

B1 の出力の該当行（`info: Benitoite/Release/Refinement/Surface/NonEmptyListEntryExamples.lean:<行>:7:` を省いた）:

```text
(a) fromList の成功値の受理: true
(a 対照) tail の結果の非空の主張の拒否: true
(b) 精密な append の結果の受理: true
(b 対照) append の入力 rest の拒否: true
(b 直接) 入れ子の append の受理: true
(c) 引数の篩で受けた値の受理: true
(d) map の結果の受理: true
(d 対照) 長さを越える主張の拒否: true
(e) 空かもしれない List の拒否: true
(f) 照合の腕の外側の xs の拒否: true
(f 対照) 同じ腕の h の受理: true
(f 対照2) 照合の対象の変数の受理: true
```

| `#guard` の名前 | Lean の判定 | R40.14 の期待 | 一致 |
|---|---|---|---|
| (a) | 受理 | 受理 | 一致 |
| (b) | 受理 | 受理 | 一致 |
| (c) | 受理 | 受理 | 一致 |
| (d) | 受理 | 受理 | 一致 |
| (e) | 拒否（`rejected`） | 拒否 | 一致 |
| (f) | 拒否（`rejected`） | 拒否（Lean も断る） | 一致 |

R40.14 の期待との食い違いは無い。

### 検査のコマンドと出力

lake は全て `env LAKE_LOCK_DIR=<shared>/locks <main-repo>/private/tools/lean/lake-locked.sh claude …` で、`formal/` から走らせた。build は `/usr/bin/time -l` で包んだ。

| 記号 | コマンド（lake の引数） | 最終の出力 |
|---|---|---|
| B0 | `build`（最初の全体の build。第1版の控えの状態） | `error: build failed`、`[lake-locked] wait=3615s run=25s rc=1` |
| D1〜D3 | `env lean -M 12288 S/NonEmptyListEntryExamples.lean`（調査用の `#eval` 相当の出力を一時に足した状態） | 調査の出力（第5節）。D1・D2 は `rc=1`（`#guard` の失敗を含む）、D3 は `wait=241s run=23s rc=1` |
| C1 | `env lean -M 12288 S/NonEmptyListEntryExamples.lean`（探索と (f) の番号を直した後） | 10個の `#guard` が `true`、`(b 直接) 実入口の結果: Except.ok PUnit.unit`、`[lake-locked] wait=0s run=23s rc=0` |
| B1 | `build`（作業末の既定の build。(b 対照)・(b 直接)・(f 対照2) の `#guard` を足した後） | `Build completed successfully (2551 jobs).`、`[lake-locked] wait=5s run=30s rc=0` |
| A-L | `env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.02b2/axioms.lean` | `[lake-locked] wait=5s run=1s rc=0` |

B0 の作業木の `formal/.lake` は前の単位の build で既にあり、ロック内の所要は 25 秒だった（依頼の「`.lake` はまだ無い」と違う）。B1 の後に Lean のソースを変えていない。

## 5. 途中で見つけて直したこと

B0 では (b)・(d)・(f) の三つの `#guard` が失敗した。いずれも例の入力と証明書の探索の誤りであり、検査器・規則・期待は変えていない。

1. **(d)**: 推論は同じ位置 `[0,0,1,0]` に二つの問い合わせを出す。`logicCertificates` の第二引数（検査器の内部の添字）は問い合わせの記録に無いので、前例の探索（位置だけで引く）は二つ目の問い合わせへ一つ目の証明書を渡し、核の検査で断られていた。位置に複数の問い合わせがあれば、その全てで核の検査（`Certificate.check`）を通る証明書だけを渡し、無ければ `none`（検査器の既定の候補 `.use`・`CheckPropositional.candidate`）にした。
2. **(b)**: 問い合わせ `len(ys) = len(rest) + 1 ⊢ 0 < len(ys)` の前提に `0 ≤ len(rest)` が無く、二つの事実の結合では反証できなかった。登録済みの補題 `measureNonnegative`（`BuiltinSchema.candidates`、`PreparedLeaf.checkRaw` が再検査する）の葉を、問い合わせの鍵に現れる List の長さごとに反証の先頭へ置き（`Refutation.builtin`）、枝の末尾で三つの事実を係数1で足す結合を足した。鍵の表は核と同じ並び（前提・目標・葉、`Certificate.keys`）で作る。葉なしの探索を先に試し、失敗したときだけ葉を加える。どちらも核の検査を通った証明書だけを返す。(b 対照) で、葉を加えても `rest` が非空にならないことを確かめた。
3. **(f)**: 照合（E_Match、`CheckInfer.lean` の `.matchE`）は照合の対象を新しい変数として文脈に加え（`Γ.extend se.type`、`localExtend 1 Δ`）、表層の局所の番号も一つ進む（`CheckInferRequests.lean` の `armsRequests atoms (depth+1)`）。腕の中の局所は `rest` が 0、`h` が 1、照合の対象が 2、外側の `xs` が 3 である。最初の入力は番号 2（照合の対象）を渡していたので受理された。外側の `xs`（番号 3）を渡す形に直すと拒否される。調査の出力:

```text
DBG fq: [([0, 0, 1, 0, 1, 0, 0, 1], [... Pred.lt (Term.integer 0) (Term.measure Measure.listLength (Term.var 2))],
    Pred.lt (Term.integer 0) (Term.measure Measure.listLength (Term.var 2)), true)]
DBG fb: Except.error (CheckAccept.EntryError.typing { path := [0, 0, 1], reason := "type or certificate check failed" })
DBG f3: Except.error (CheckAccept.EntryError.typing { path := [0, 0, 1], reason := "type or certificate check failed" })
```

`fq` は番号 2 を渡した形の問い合わせで、目標は照合の対象の変数（核の番号 2）の非空である。`fb` は引数 `b: Boolean, xs: List[Integer]` で腕の中の番号 3 を Boolean として返す形で、拒否された（番号 3 は `b` でない。`b` は番号 4）。`f3` は番号 3（外側の `xs`）を渡す形で、拒否された。J-R40-12 の前提（照合の対象を新しい変数として加え、外側の `xs` との等号を作らない）と一致する。調査用の行は消した。

## 6. 試験の作成時の関門

`test-audit` の四つの問いを、その文のまま記す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   NonEmptyList の公開名（精密な本体 b029〜b032・b105）を公開の引数名で呼ぶ小さなプログラムについて、実入口 `checkProgramAccepted` が、非空の値を得る三つの方法（`fromList` の成功の値、精密な `List.append` の結果、引数の篩）と map の結果の非空を受理し、空でありうる列（篩の無い List、tail の結果、append の入力、照合の腕の外側の変数）の非空の主張と長さを越える主張を断るという契約である。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   公開名の表の鍵を名目の record の本体へ戻す、公開の依存列の引数名や `nonemptyType` を変える、`List.tail`・`List.append`・map の署名の長さの篩を弱める・強める、照合の対象の事実を外側の変数へ移す規則を足す、のどれでも、受理か拒否の `#guard` のどれかが失敗する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   R40-L.02a・R40-L.02b1 の定理は合成表の lookup と本体の型付けを述べ、実入口が公開名の表からその行を引いて使うことは述べない。実入口の受理と拒否は実入口の境界に一つの表として置いた。準備の処理（`source`・`input`・証明書の探索）は前例の `CheckedRangeEntryExamples` と同じだが、前例のものは非公開なので写した（探索は第5節の二点を足した）。前例のファイルを触らない指示に従い、共有の準備の処理へまとめることはしていない。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。実際の合成表・公開名の表・実入口をそのまま使う。証明書は交換の入力と同じ `logicCertificates` の欄で渡し、核が検査する。

受理の行（7行）と同じ表に拒否の行（6行）を置いた。各行の直前のコメントに読む Lean の定義名を書いた。期待は Lean の定義（依存列と篩）と R40.14 の節から書き、実装の出力から写していない。

## 7. 公理・言明・弱化の監査

A-L の27名の結果:

```text
21 depends on axioms: subset of [propext, Classical.choice, Quot.sound]
 6 does not depend on any axioms
names: 27/27; disallowed axioms: none; errors: none
```

主なもの:

```text
PublicNames.publicKey, nonempty_public_keys, StandardSafe.publicFromListTel, publicHeadTel, publicTailTel,
StandardHeadTail.appendSignature                                            - does not depend on any axioms
PublicNames.nonempty_lookup, nonempty_public_tels, tail_lookup, StandardHeadTail.nonemptyPublicTel,
StandardModel.program                                                       - [propext]
StandardModel.builtins, program_typed, program_wellFormed, CheckAccept.checkProgramAccepted,
checkProgramAccepted_ok, checkProgramAccepted_sound, preservation, steps_preservation, progress, step_sound,
initial_typing, step_target_sound, reachable_target_sound, reachable_target_sound_event, effect_soundness,
effect_soundness_noLamNames                                                 - [propext, Classical.choice, Quot.sound]
```

例のモジュールの非公開の補助（`append_lookup`・`certifiedInput`・`accepted`・`rejected`）は B1 の中の `#print axioms` で `[propext, Classical.choice, Quot.sound]` である。

機械的な照合（B_WORK との比較）:

```text
changed tracked files: formal/Benitoite.lean (1 insertion)
new files: S/NonEmptyListEntryExamples.lean, r40/r40-l.02b2/axioms.lean, r40/r40-l.02b2/results.md
main statement files and existing rules/tables/bodies/examples: not in the diff
new Lean source: no sorry, axiom, admit, unsafe (the only match of "admit" is the field name admitsDec)
Rust source/examples diff: empty
git diff --check B_WORK: exit 0
```

公理・信頼条件・主な言明・既存の定理を変えていない。共通の指示3 の形には当たらない。拒否の行を減らしていない。期待を実装の出力に合わせて書き換えていない（(f) の直しは入力の番号の誤りの訂正で、期待の拒否は変えていない）。証明書の探索の拡張は、核が再検査する証明書の候補を増やすだけで、検査を外すものではない（失敗した候補は `none` のまま）。`admitsDec` は `appendSignature` の許容（型引数がちょうど一つ）と同じ条件に限った。

共通の指示10 のコマンドは、Rust の差分が無いので出力0行である。P1 について: 本単位は受理を広げない（例を足すだけ）ので、逆変の位置の探りは対象外である。

## 8. build の計測

| 項目 | B0 | B1（最終） |
|---|---:|---:|
| lake の終了 | 1 | 0 |
| time の外側の所要（秒） | 3,639.81 | 34.96 |
| ロック待ち（秒） | 3,615 | 5 |
| ロック内の所要（秒） | 25 | 30 |
| 最大常駐量（バイト） | 2,683,879,424 | 3,012,083,712 |

最大常駐量は `/usr/bin/time -l` の `maximum resident set size` である。A-L は `wait=5s run=1s` だった。

## 9. 計画との差と申し送り

- 見込み 30〜60 分に対し、能動の所要はおよそ 60〜80 分、ロック待ちを含む外側はおよそ 1 時間 50 分だった（B0 のロック待ちが 3,615 秒）。
- (b) は束縛した形と入れ子の形の両方を受理する。R40.14 の Rust の行はどちらで書いてもよい。ただし Lean の受理は、証明書が `measureNonnegative` の葉（List の長さの非負）を使えることに依る。Rust の証明書の生成がこの葉を作らないと、処理系の側で (b) が通らないことがある。R40.14 の実装で確かめる。
- (d) では、同じ位置に複数の問い合わせが出る。交換の入力の証明書は位置と添字で引くので、Rust の側は添字ごとに出せばよい。この例の探索は添字を持たないので、全ての問い合わせで通る証明書だけを渡す方式にした。
- (f) の入力を書くとき、照合の腕の中の局所の番号は照合の対象の変数を一つ数える（第5節）。R40.14 の Rust の行には関係しない（ソースは名前で書く）が、交換の JSON で同じ形を作るときは番号に注意する。
- 前例 `CheckedRangeEntryExamples` の探索も、同じ位置に複数の問い合わせが出る入力では二つ目に誤った証明書を渡す（今の行では起きていない）。前例のファイルは触っていない。
- 作業末の検査は補足に従い、既定の `lake build`（B1）と A-L だけとした。`scripts/check.sh` と全比較 `scripts/check-formal.sh` は走らせていない。Rust と標準のソースを変えていないので、Cargo の完全名の確認、`gen_skill`、標準の文書の例は対象外である。
- 作業開始時のディスクの空きは 48 GiB、作業末は 44 GiB である。
- git の書き込み操作は行っていない。

## 10. 控えと記録

控えは `<shared>/checkpoints/R40-L.02b2-01.patch`〜`R40-L.02b2-03.patch` である。新しい例のモジュールは追跡されていないので、`git diff B_WORK -- formal` に `git diff --no-index /dev/null <新しいファイル>` を続けて作った。第1版は最初の下書きの後、第2版は探索と (f) を直して `#guard` を足した後、第3版は全ての検査の後で、第2版と第3版は一致する。

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| B0 のログ | 284,483 | `a2709493a16a0ccab3256cceff0254de18db44f2fc7c02a2b338e745b7402f71` |
| C1 のログ | 1,220 | `0d7ed282b3f9578f4519cf8b77da97d8bb245c50cc536248c3e61b2b9d8296e7` |
| B1 のログ | 283,348 | `f1bb39e7b118423c6509d4742fcfc4c61ffae377c8fb679b9a3277cc1ed35c84` |
| A-L の出力 | 2,861 | `bb4863908f23316022121c1bc737432b0d91a98a04f0603318b9a8e47d793b21` |
| 控え 第1版 | 14,742 | `76076a979fd6412e438680574a3588943391c5a31e2cf5c5c86ba47e43c26251` |
| 控え 第2版・第3版 | 19,105 | `cab715eb29f1d4302c327a6889406b5a44f25da78200a859723492a8936379ed` |
