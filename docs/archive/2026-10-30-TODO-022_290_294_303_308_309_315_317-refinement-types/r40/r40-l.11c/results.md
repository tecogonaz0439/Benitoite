# R40-L.11c 利用者の篩型と呼び出しの結果の局所確認

**最新の結果（続きの指示後）**: (4)は今の拒否を確認する期待へ変更し、List.tail・List.appendの対照を追加した。(5)はR40.05aと同じ文の形へ直し、5件の有限な交換証明書で実入口の受理を確認した。最新の検査と監査は末尾の「続き（2026-11-19）」を正とする。以下の停止の記録は、その続きの指示を受ける前の経緯である。

2026-11-19。基準 B_WORK は `864360fe7ff5007778c2be862dba01f65e48e5eb`、作業枝は `m014/r40-lean-x` である。`<repo>` はこの作業木、`<shared>` は指定されたロック・控えの保存先、`<main-repo>` は取りまとめのリポジトリを表す。

行18の停止条件に当たり、R40-L.11c は未完である。`List.length(List.map(xs,f))` の結果を優先の候補と同じ Integer で束縛した入力が、準備と表検査の成功後に実入口で拒否されることを確認した。規則・推論器を変更する処置は行わず、J-R40-19・J-R40-11へ返す。

## 停止の根拠と完了条件の範囲

正確な入力の字面と層の数は [signatures.md 第3.6.3節](../signatures.md) に置く。以下は元の処理系の入力の形の説明であり、交換の入力には同節の型と番号を書く。

```text
function probe(xs: List[Integer], f: (value: Integer) -> Integer)
    -> Integer{r | r = List.length(xs)}
  let n = List.length(xs: List.map(xs: xs, f: f))
  n
```

交換の let に書く型は Integer である。これは利用者のソースに明示的な Integer の注釈を加えたものではなく、`Check.checkExpr` が同じ式を推論した型と一致することを guard で別に確認する。内側の List.map は全値の直接呼び出しであり、その長さの篩を持つ。外側の List.length の引数は式なので元の項を持たず、closeCallResult が引数を参照する一層を落とす。let の続きの文脈には n と xs の長さを結ぶ型が無く、最後の要求を拒否する。

単独検査で観測した同じ Prepared の入口の出力は次のとおりである。復号・準備・表検査の失敗をこの結果の代用にしていない。

```text
("lengthMapJson",
  "Benitoite.Release.Refinement.Surface.CheckAccept.EntryError.typing\n  { path := [0, 0, 1],\n    reason := \"type or certificate check failed\",\n    kind := Benitoite.Release.Refinement.Surface.Check.ErrorKind.rejected }")
```

元の `#guard accepted lengthMapJson` は guard_msgs の中に残し、意図した受理の目標の失敗を記録する。別の guard は、同じ入力について準備・表検査の成功と typing.rejected を要求する。この確認を「行18の受理を達成した」とは数えない。Rust 側の同形の実行は未実施であり、処理系の受理が実際に広いことまでは今回の結果から主張しない。List.tail・List.append の追加の交換入力は、停止条件に従い未実施である。

局所の List を挟む lengthMapLocalJson も拒否されたが、停止後にその原因を分析していない。非値の入力と同じ層の除去が原因とは断定しない。

比較の精密名は makeOpPrim が受け、CanonicalNames.primitiveName が保つ。通常名の比較の結果は Boolean、精密名の結果は元の局所を参照する比較の篩である。一方、clampRefinedJson のプログラム全体の受理の目標は未達であり、その guard も guard_msgs の中に残す。名前を受けないことを理由とする J-R40-21 の案 B の条件は成立しないが、clamp 全体を受理済みとする根拠にはしない。

## 変更したファイル

| ファイル | 変更と理由 |
|---|---|
| `formal/Benitoite/Exchange/CallResultClosingExamples.lean` | 新規。sortと引数の形、同時置換、eligible、if・match・リテラルを確認する31個の guard |
| `formal/Benitoite/Exchange/UserRefinedEntryExamples.lean` | 新規。四つの代表と負例、後戻り、比較、行18を確認する。通常の guard 20個と、未達の受理の目標を残す guard_msgs 2個（内側の guard を含めて22個） |
| `formal/Benitoite.lean` | 新しい二つの例を既定 build に登録する import 2行。列挙外の追随であり、規則・公理・言明は変えない |
| `r40/signatures.md` | 第3.6.3節に閉じ方の表、入力の各段の層の数、9個の完全な JSON、4個の負例の結果型を写す。完全署名は変更しない |
| `r40/r40-l.11c/axioms.lean` | 交換・実入口・閉じ方・主な定理の公理依存を確認する46件の print |
| 本書 | 停止の根拠、検査と監査、計画との差、取りまとめへの申し送り |

新しい例の補助は非公開である。本番の定義、Surface の規則・脱糖・推論器、既存の定理は変更しない。既存の検査の削除や期待の弱化は無い。今回の未達の目標を拒否へ変更して単位を完了とする処置も行わない。

## 前提と対象

前単位 .11a・.11b・.11d・.13b の results.md と、judgments.md 冒頭の設計者の回答を読んだ。J-R40-15・19・21 は案 A、22 は案 B とする。依頼文の単位の写しと units-lean.md の当該節は一致する。作業開始時に HEAD は B_WORK と一致し、差分は空だった。補足の「.lake はまだ無い」と異なり生成物は既に存在したが、初回の既定 build は多くの依存を作り直した。

全ての lake は指定の共通ロックを通す。git の書き込み操作、Rust と標準のソースの変更、全比較は行わない。Surface の規則・脱糖・推論器は変更しない。依存とツールチェーンの変更はなく、改造の既存の勧告照合を引き継ぐ。

## test-audit の作成時の関門

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   交換の利用者の位置の篩型が、JSON の復号・準備・表検査・実入口まで保持される契約を守る。呼び出しの結果を閉じる有限構文の規則を、Rust の書き出しが参照する独立した期待として示す。非値引数・候補の後戻り・比較の名前は、同じ契約を実入口が使えるかを確認する。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   header・let の型・型引数の篩を消す変換、引数と自己束縛の番号の混同、同時置換の逐次置換への変更、sort や元の項を調べず層を残す変更、全値の直接呼び出しを再束縛する変更、準備や型検査の失敗を成功に数える変更で失敗する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   .11b は標準の宣言、.11d は Checked* の使用位置を扱うが、利用者の契約を呼び出した結果の型を let に書き出す境界を扱わない。OuterValueExamples は表層から始まり、交換の復号・準備を通さない。追加する例は、Rust が必要とする交換入力と、閉じ方の表の指定された境界に限る。復号・準備・実入口・拒否の確認は各入力で共通の補助を使う。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。新しい例の非公開の補助と既存の公開の入口だけを使う。本番の差し込み口・規則・信頼条件は追加しない。

大きな具体値や長いリストを decide で評価する形は追加しない。閉じ方の構文の表に置く関数型・target・構成子の無い data の行は、型の形成や実入口の受理を主張する例ではない。実入口の例と区別して記録する。

## 完了条件と検査の記録

全ての lake は次の包みを通して実行した。包みは呼出元が作業木の根の場合も formal/ に移って lake を実行する。以下の略記は手元の絶対パスを記録しないためのものであり、実行時は依頼された保存先とスクリプトを指定した。

```sh
env LAKE_LOCK_DIR=<shared>/locks <main-repo>/private/tools/lean/lake-locked.sh codex <引数>
```

| 完了条件 | 結果 | コマンドと出力の根拠 |
|---|---|---|
| (1) 閉じ方の読みの表 | 済み。6種のsort又は型、引数の形、eligible、文脈の退出、if・match・Listリテラル、同時置換を記録 | C1。31個のguard。`[lake-locked] wait=838s run=3s rc=0` |
| (2) 四つの代表の復号から実入口の受理・拒否まで | 済み。利用者header・let・型引数と、四つの過剰な主張を確認 | E2。通常のguardのうち最初の8個。`[lake-locked] wait=803s run=2s rc=0` |
| (3) 候補の後戻りのブロック | 済み。関連する優先の案内は再検査に失敗し、ordinaryの案内は成功する。精密な直接呼び出しのletを含む同じプログラムを実入口が受理する | E2。`accepted fallbackJson`・`!fallbackCandidate .related true`・`fallbackCandidate .ordinary true`。同上の終了0 |
| (4) 行18のListの非値引数 | 未達、停止条件。List.lengthとList.mapの入力はtyping.rejected。局所のListを挟む対照も拒否されたが原因は未分析。List.tail・List.appendの追加は未実施 | E2。未達の `accepted lengthMapJson` の失敗をguard_msgsに残し、`rejected lengthMapJson`と、letの型が実際の推論型Integerと一致することを別に確認。終了0を受理目標の達成とは数えない |
| (5) 精密な比較とscalar clamp | 部分確認。通常名の拒否、精密名の保持、makeOpPrimの成功、精密な演算子の結果型まで。精密名のclamp全体の受理は未達 | E2。`accepted clampRefinedJson` の失敗をguard_msgsに残す。`operatorType`の二行は成功。同上の終了0 |
| signatures.mdへの字面と層の数の転記 | 済み。9個の完全なJSONと4個の負例の結果型、各段の層の数 | 下の静的照合。全13入力は独立のJSON解析でも成功 |
| 例を含む既定build | 済み | B1。`Build completed successfully (2551 jobs).`、`[lake-locked] wait=0s run=6s rc=0` |
| A-L | 済み。46件、許す三公理の範囲 | A1。`[lake-locked] wait=0s run=2s rc=0`。全文は後節 |

(3)は後戻りをする実入口の受理を確認するが、中間のcloseValues=false候補とordinary候補のどちらが最終的に採用されたかまでは、この確認から断定しない。全値の直接呼び出しは、どちらの候補でもcloseCallResultを通らない。

C1は `env lean -M 12288 Benitoite/Exchange/CallResultClosingExamples.lean`、E2は `env lean -M 12288 Benitoite/Exchange/UserRefinedEntryExamples.lean` である。通常のguardは合わせて51個あり、別に2個のguard_msgsが未達の受理の目標の失敗を記録する。全53個がプログラムの受理を主張するわけではない。

### 初回と途中の失敗

| 記号 | 引数 | 終了と出力の行 | 扱い |
|---|---|---|---|
| B0 | `build` | `Build completed successfully (2549 jobs).`、`[lake-locked] wait=5s run=1362s rc=0` | 初回の基準版の全体build。新しい二モジュールの登録前 |
| E0 | `env lean -M 12288 Benitoite/Exchange/UserRefinedEntryExamples.lean` | 終了1、`SurfaceDef.body: Bool expected`、`[lake-locked] wait=1221s run=1s rc=1` | 作成したJSONのshadowを文字列にしていた誤り。Boolのfalseへ修正。復号の失敗を停止条件の反例に数えない |
| C0 | `env lean -M 12288 Benitoite/Exchange/CallResultClosingExamples.lean` | 終了1、`cs has type List ConName but is expected to have type List Release.ConName`、`[lake-locked] wait=1015s run=0s rc=1` | 例の名前の解決の誤り。Stringと篩の表層の完全名へ修正。規則は変更しない |
| E1 | E0と同じ引数、JSON修正後 | 終了1、`accepted clampRefinedJson did not evaluate to true`、`[lake-locked] wait=0s run=1s rc=1` | 四つの代表の受理、四つの負例の拒否、後戻り、行18の拒否を観測した。clampの未達の目標は消さず、guard_msgsで失敗を保持した |

C1とE2の途中の報告では長い時間を検査の実行と説明したが、実際には共有ロックの待ちだった。上のwait/runの行を正とする。どのコマンドも40分の上限を超えていない。

大きい生の出力は本文へ写さず、大きさとSHA-256を記録する。

| 出力 | バイト数 | SHA-256 |
|---|---:|---|
| initial-build | 320700 | `66f17825f54390ab7d4daf6b6c1dc3f7dd0feff43b9e3cf1ce4e4e87664da7d9` |
| probe | 6051 | `b2848e8cf86f41b23505c7ec60fc540c0b36da728ee31524c24d11cf9abf14cf` |
| closing | 10381 | `ac98d81388e8dfb092645ab91ea074dacfcfd24df90488a1703f01be50cde553` |
| probe-2 | 2284 | `bdac5e4d16737cbffff7eb4f6f7ea439c5cfe32e78b3fa43ea34b7c6e0c7351b` |

### B1の時間と最大常駐量

B1は `/usr/bin/time -l <指定の包み> codex build` で実行した。Pythonの同じ一回のsubprocessの外側でtime.perf_counterとresource.getrusage(RUSAGE_CHILDREN).ru_maxrssも取得した。キャッシュ後の別のbuildの測定で代用していない。time自身の成否とlakeの成否を分ける。

```text
✔ [2548/2551] Built Benitoite.Exchange.CallResultClosingExamples (1.3s)
✔ [2549/2551] Built Benitoite.Exchange.UserRefinedEntryExamples (1.9s)
✔ [2550/2551] Built Benitoite (2.0s)
Build completed successfully (2551 jobs).
[lake-locked] wait=0s run=6s rc=0
        6.03 real         3.16 user         2.62 sys
time: sysctl kern.clockrate: Operation not permitted
{"time_exit":1,"outer_wall_seconds":6.04,"maxrss_bytes":2552758272,"lock_wait_seconds":0,"lock_run_seconds":6,"lake_exit":0,"sorry_lines":0,"error_lines":0}
```

lakeは終了0、time自身はsandboxの既知の計測の失敗で終了1である。外側は6.04秒、子プロセスの最大常駐量は2,552,758,272バイト（2,434.5 MiB）だった。time -l自身はsysctlを拒否され、最大常駐量の表示を完了していない。補助値は同じ実行の子プロセスの記録であり、単独のLeanだけの値でも、同時に動く全プロセスの常駐量の合計でもない。最終出力のdeclaration uses sorryとerror:は各0行である。既存のlinterの警告の再表示はある。

同じ実行に使った台本を次に写す。固定された手元のパスだけを上記の記号と `<temporary>` に置き換えた。別の実行の数値を代用していない。

```python
import os,re,resource,subprocess,time,json
from pathlib import Path
root=Path('<repo>')
log=Path('<temporary>/r40-l11c-final-build.log')
env=dict(os.environ)
env['LAKE_LOCK_DIR']='<shared>/locks'
started=time.perf_counter()
with log.open('w') as out:
    status=subprocess.call(['/usr/bin/time','-l','<main-repo>/private/tools/lean/lake-locked.sh','codex','build'],cwd=root/'formal',env=env,stdout=out,stderr=subprocess.STDOUT)
wall=time.perf_counter()-started
body=log.read_text()
match=re.search(r'\[lake-locked\] wait=(\d+)s run=(\d+)s rc=(\d+)',body)
summary=dict(time_exit=status,outer_wall_seconds=round(wall,3),maxrss_bytes=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss,lock_wait_seconds=int(match[1]) if match else None,lock_run_seconds=int(match[2]) if match else None,lake_exit=int(match[3]) if match else None,sorry_lines=sum(bool(re.search(r'declaration uses .sorry.',line)) for line in body.splitlines()),error_lines=sum('error:' in line for line in body.splitlines()))
print(json.dumps(summary))
Path('<temporary>/r40-l11c-final-build-metrics.json').write_text(json.dumps(summary,indent=2)+'\n')
raise SystemExit(0 if summary['lake_exit']==0 else 1)
```

## 公理・言明と差分の監査

A1は次の引数で実行し、終了0だった。

```sh
env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.11c/axioms.lean
```

46件の依存の集合を照合し、propext・Classical.choice・Quot.sound以外の依存は0件だった。新しい公理・信頼条件・主な言明の前提と結論・既存の定理の結論は変更しない。既存の篩の定義と定理のディレクトリのdiffは空である。

MainStatements・MainTheorems・MainEffects・Typing・Semantics・Step・Surface/CheckAccept・Surface/Property1の8ファイルは、`git show <B_WORK>:<path>`のバイト列と現在の全内容をPythonで照合し、全件UNCHANGEDだった。新しい例は334行の追加、削除0行であり、本番の定義の増減は0行である。既定のimportだけを2行加える。新しい二つのモジュールにaxiom・theorem・sorry・admit・公開のdefは無い。#guard_msgsの中の未達の目標は型付けや証明の穴を導入しない。

8ファイルの照合の出力は次のとおりである。

```text
MainStatements: UNCHANGED sha256=875777b82c4d3bd789b30408a7e53440c1127c4c3b1bb3514f8a638673351ba8
MainTheorems: UNCHANGED sha256=8417f0bafe1a88f842c57c9aa51b14c523cec86b34f2054373fb6d9e1463b8de
MainEffects: UNCHANGED sha256=6206a47f96aa1187ae88b662bbd1c76f58d988bafe11688eb58a3c2c6a130f9e
Typing: UNCHANGED sha256=7f26fcd9df8e1de9b1b3925b4ee7061bca9fd2ada57d1fe34d46b27ea3ab16a6
Semantics: UNCHANGED sha256=5f994dff7a4c1f83a13efb25e85241e400eb4a47a38b0afb3bc96b18868f6532
Step: UNCHANGED sha256=b3de55a7f70058bdc5b30b9a0792a8186d850accd12f6d74541e5d67d9b44096
Surface/CheckAccept: UNCHANGED sha256=2c8d638864baca6ae66b77d19f3e353276fb33e762869cab52f10efc8f92192f
Surface/Property1: UNCHANGED sha256=48907517ffc5181b0467eacc17b5dfff89a4d9a74df3ac7657fe58791ad2cbc1
```

静的な照合の出力は次のとおりである。これはLeanの終了0の代用にはしない。

```text
9 complete JSON texts and 4 negative result types match signatures section 3.6.3
CallResultClosingExamples: 31 guard commands; 0 guard_msgs commands
CallResultClosingExamples: no new axiom, theorem, sorry, admit or public def
UserRefinedEntryExamples: 22 guard commands; 2 guard_msgs commands
UserRefinedEntryExamples: no new axiom, theorem, sorry, admit or public def
Changed documents contain no local absolute paths
Existing refinement rules and theorems: no diff
```

共通の指示10のコマンドも実行した。

```sh
git diff 864360fe7ff5007778c2be862dba01f65e48e5eb -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、grep終了1。Rustの差分は無く、事実や義務を落とす行は無い。新しいLeanの補助は、復号・準備の失敗を全てfalseとし、readyの五条件を全て要求する。拒否はtyping.rejectedだけを認める。guard_msgsは単位の未達を明示するためのものであり、拒否を受理の成功へ変える処理ではない。

`git diff --check`は終了0、出力0行である。新しい例は大きな具体値・長いリストをdecideで評価しない。Rustのソースと標準のソースを変えていないため、Cargoの完全名の存在・成功の確認、gen_skill、ソケットの試験は対象外・未実施である。

### A-Lの出力

```text
'Benitoite.Exchange.decodeTy' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.encodeTy' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.Ty.toRelease' does not depend on any axioms
'Benitoite.Exchange.fromTy' does not depend on any axioms
'Benitoite.Release.Refinement.termEq' depends on axioms: [propext]
'Benitoite.Release.Refinement.predEq' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.response_assumptions' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.program_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.steps_preservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.progress' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.step_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.initial_typing' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.step_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.reachable_target_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.reachable_target_sound_event' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.effect_soundness' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.effect_soundness_noLamNames' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.FunEntry.convert' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_entry' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepare_agrees' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.BuiltinAgreement.standardCheck' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.Expr.valueOf?' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.callValues?' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.bindingRelationEnabled' depends on axioms: [propext]
'Benitoite.Release.Refinement.ValueSlot.predFree' depends on axioms: [propext]
'Benitoite.Release.Refinement.ValueSlot.retainableAt' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.CheckValueBinding.bindingAt?' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckOuterValues.Slot.retainable' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.CheckOuterValues.retainableLayer' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.CheckOuterValues.slots' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.CheckOuterValues.valueSlotsFree' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.CheckOuterValues.closeLayers' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.CheckOuterValues.eligible' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.CheckOuterValues.outerValues?' depends on axioms: [propext]
'Benitoite.Release.Refinement.Surface.CheckInfer.bindValue' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.coerceExpr' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.inferExpr' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.inferBlockExpected' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.desugar_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.makeOpPrim' depends on axioms: [propext]
'Benitoite.Exchange.CanonicalNames.primitiveName' does not depend on any axioms
[lake-locked] wait=0s run=2s rc=0
```

## 計画との差と取りまとめへの申し送り

(4)の停止条件により、List.tail・List.appendの追加の交換入力、局所の列を挟んだ対照の拒否の分析、clampの受理を通すための追加の切り分けは未実施である。名前の対応の不足と型付け・証明書の不足を混ぜてJ-R40-21の案Bへ切り替える判断はしていない。呼び出しの結果を優先の候補の型へ合わせる書き出しで必要な事実が失われる形を、J-R40-19・J-R40-11の問いとして返す。処理系の受理を狭める判断も、Leanの閉じ方を広げる判断も、この単位では行わない。

演算子の精密な比較の結果には篩があること、全値の直接呼び出しはcloseCallResultを通らないこと、eligibleが偽のときdropBoundが消すのは頂上の層だけであること、リテラルの通常の推論と期待型の検査を区別することを、R40.34・.35b・.15へ申し送る。四つの代表の確認だけを根拠に、R40-L.11cを完了済みとしてRustの依存の前提にしない。

| 再開後に残る手順 | 見込み |
|---|---|
| J-R40-19・J-R40-11の判断と、必要な処置の範囲・計画の確定 | 不明。取りまとめと設計者が判断する |
| その判断に従う検査入力の追加、List.tail・List.appendと局所の対照・clampの再検査 | 不明。処置の範囲の確定後に見積もる |
| 取りまとめの独立レビュー、W-Lの再実行と受け入れの判断 | 不明。未達の条件を含めて確認する |

全比較scripts/check-formal.shは未実施であり、R50のF-CONNに残す。gitの書き込み操作は行っていない。控えは指定の場所へR40-L.11c-01.patch・02.patch・03.patchを置いた。いずれも `git diff <B_WORK> -- formal` に、新しい未追跡の二つの例の `git diff --no-index /dev/null <file>` を追記する。差分の存在を表す後者の終了1を検査の失敗には数えない。

## 取りまとめのwork

checks.md第2.1節・第8節に従い、取りまとめのW-Lの正はr40/results.mdの群Lの締めの該当行（未実施）とする。担当のdry-runは終了0でformal_buildだけを選び、Rustのlibの全件は選ばれなかった。B1は指定の包みを通した既定buildであり、取りまとめのW-Lの実行を代行した記録にはしない。

## 続き（2026-11-19）

### 取りまとめの指示と期待の変更

取りまとめの続きの依頼1は「(4) は止める理由にしない」「期待は『今の Lean は断る』にし」と指示し、guard_msgsの中の受理の期待を今の拒否へ変えてよいと明示した。この指示に従って、lengthMapJsonの未達の受理のguard_msgsを除き、typing.rejectedを要求するguardを正の期待とした。これは取りまとめの指示による期待の変更であり、実装の出力へ黙って合わせた変更ではない。units-lean.mdに残る旧停止条件より、この続きの指示を優先する。値と値でない引数が混ざる呼び出しで受理を広げるかはR40-L.13dへ申し送る。

### (4)の追加の確認

全ての行でJSONの復号、prepare、outside空、構成子・record・実装名、未知の組込み無しを確認してから、同じPreparedのcheckProgramAcceptedを実行する。

| 入力 | 結果 | 拒否又は受理の根拠 |
|---|---|---|
| lengthMapJson | typing.rejected | 外側のlengthの非値引数を参照する一層を落とし、letの型はIntegerとなる。元のxsとの等号を続きで要求できない |
| lengthMapLocalJson | typing.rejected | 前回の局所の列を挟む対照も保持する。その拒否を非値引数の層の除去と同じ原因だとは断定しない |
| appendNonvalueJson | typing.rejected | append(block{xs},1)を通常のListへ束縛し、結果の長さ=L(xs)+1を要求する |
| appendBaseJson | accepted | 同じ入力の関数の結果だけを通常のListにする。復号・表や呼び出し自体の不一致で拒否されたのではない |
| appendValueJson | accepted | 全引数が値のappend(xs,1)を精密なletへ束縛し、同じ増分を要求する |
| tailAppendJson | typing.rejected | tail(append(xs,1))を通常のOption[List]に束縛し、Some(t)でL(t)=L(xs)を要求する |
| tailAppendBaseJson | accepted | 同じ入力のSomeの欄の束縛だけを通常のListにする |

appendの非値の入力の失敗した問い合わせは[0,0,1,1,0]であり、前提は空、目標はL(result)=L(xs)+1である。tailの入力は[0,0,1,1,0,1,1,0,0]で失敗する。Someの欄と照合対象の欄の長さの等号、SomeとNoneでないことは残るが、元のxsとの関係が無い。元の依存層を閉じる規則に従った拒否である。

Rust側の同形の行の実行は今回未実施である。R40.02・.07・.01b・.08へ同じ入力と期待を渡し、Leanだけで受理の範囲を広げない。層の数と字面はsignatures.md第3.6.3節を更新した。

### (5)の形の照合と拒否の経路

比較元はコミットe289ef429417f29cd848d4305018ffa6d8efdf8eのcrates/benitoite/tests/property_library.rsにあるrefined_generator_shapes_typecheckのscalar clamp行である。該当する本体がコミットに含まれることを読み取りで確認した。Rustの試験はこの作業では再実行していない。照合した本体は次である。

```text
function clamp(low: Integer, high: Integer{h | low <= h}, r: Integer)
    -> Integer{x | low <= x and x <= high}
  if low <= r then
    if r <= high then
      return r
    end if
    return high
  end if
  return low
end function
```

前回のclampRefinedJsonはif式であり、この形とは違った。その入力をclampExpressionJsonとして残し、clampRefinedJsonを上の文の形へ置き換えた。新しい本体はseq・ifOnly・returnEであり、条件の論理積や、早いreturnの後の否定の事実を使わない。非末尾のreturnEの式の型はUnitであり、返す値自体は関数の篩付きの結果型で検査する。これを確認するため、非末尾のreturn highを不正なreturn rへ変えたclampBadReturnJsonも拒否する。

正しい文の形でも、証明書を省略したclampStatementsNoCertificatesJsonは拒否された。失敗は復号・標準表の一致・名前解決ではなく、checkProgramAccepted → checkProgram → CheckPreparation.prepare → checkPreparedProgram → checkDef → checkDefWith/bodyChecker → inferBlockExpected → checkBlockAtの本体の型検査である。入口の診断はtyping.rejected、位置[0,0,1]である。

診断の再実行では、同じ準備済みプログラムのfunction viewとfunctionStepsを適用し、checkBodyTelと同じ順で依存列からΓと結果型を組み立てる。inferBlockExpectedが選んだ案内のguideQueriesをc.resultで全件再検査し、不成功の行だけを表示した。この表示用の選別で実入口の義務は落とさない。

証明書なしの13問い合わせのうち、次の3件がrejectedである。Γでr=var0、high=var1、low=var2である。

| path | 目標 | その時点の前提 |
|---|---|---|
| [0,0,1,0,1,0,1,0,0] | low<=r ∧ r<=high | 各整数の値域とlow<=high。二つの真の枝の事実が無い |
| [0,0,1,0,1,1,0,0] | low<=high ∧ high<=high | 同上。含意自体は成立するが自動候補が証拠を生成しない |
| [0,0,1,1,0,0] | low<=low ∧ low<=high | 同上。含意自体は成立するが自動候補が証拠を生成しない |

CheckInfer.branchFactsは、Boolの篩と真という条件が含意する層の証明書をlogicProofで作る。証明書を省略した候補がrejectedなら、その層を枝の事実に加えない。明示した証明書やunknownの候補では事実を案内に残す場合もあるが、boolHintsと実検査器が同じ含意の証拠を再検査し、実入口での受理には全件の成功が必要である。現在のCheckPropositional.candidateは、命題の分解・同じ原子の矛盾・閉じた矛盾等を探すが、線形制約の非負結合は探索しない。この入力では枝の事実を導入する二つの証拠も自動で見つからず、rのreturnには必要なΦが入らない。返す端点の二つの目標も、論理的に成立することと自動で証拠を生成できることは異なる。

### 明示した有限な交換証明書

J-R40-21の案Aのまま、既存のlogicCertificates欄へ次の5件を明示すると受理する。φ1をlow<=rの精密なBoolの層をtrueで開いた述語、φ2をr<=highの層をtrueで開いた述語とする。Boolの束縛下では各目標を1だけ持ち上げる。

| 用途 | path | index | 自動候補 | 明示した証拠 |
|---|---|---:|---|---|
| 外側の真の枝のφ1 | [0,0,1,0] | 1 | rejected | proved |
| 内側の真の枝のφ2 | [0,0,1,0,1,0] | 2 | rejected | proved |
| return rの契約 | [0,0,1,0,1,0,1,0,0] | 0 | rejected | proved |
| return highの契約 | [0,0,1,0,1,1,0,0] | 0 | rejected | proved |
| return lowの契約 | [0,0,1,1,0,0] | 0 | rejected | proved |

同じ前提と目標に対する自動候補と明示した証拠の結果を実行して比較した。証拠は既存のrefuteのconsume・cases・閉じたBoolのbuiltinと、二つの線形制約の係数1のcombineを使う。反証の全係数0・負の上限を既存のカーネルが再検査する。actionsは空であるが、既存の会計・適格性・証明書の検査を全て通る。証拠の作成に使った一時の補助は最終の例から除き、固定した有限なJSONの証拠だけを残した。公理や信頼条件の追加でも、検査器への解法の追加でもない。5件がこの書き出しを受理するための十分な証拠であることを確認しており、全ての書き出しに対する証拠の最小性は主張しない。

証明書を入れたclampRefinedJsonは実入口でaccepted、案内の全16問い合わせはprovedである。通常名のclampOrdinaryJsonにも同じ証明書表を渡すが、比較の篩の前提が無いため拒否する。証明書の結合が参照する事実番号を99へ変えたclampBadCertificateJsonもtyping.rejectedである。99は証明書の範囲外参照を確かめる番号であり、プログラムの大きな具体値をdecideで評価する例ではない。

makeOpPrimとCanonicalNamesは精密名を受けて保持する。今回の不足は名前の対応や規則ではなく、現在の自動候補が作らない有限な証拠であり、案Bや規則・検査器の変更を要しない。R40.35bはこの文の書き出しと、現在の入口が必要とする証明書表を保持する必要がある。精密な比較名への置換だけで証明書なしの同形の入力も受理されるとはしない。

### 保存した根拠と変更したファイル

- formal/Benitoite/Exchange/UserRefinedEntryExamples.lean: 行18の期待の変更、append・tailの入力と対照、正しい文のclamp、5件の証明書と負例。通常のguardは29個であり、guard_msgsと診断用のevalは無い。CallResultClosingExamplesの31個と合わせて60個のguardである。
- r40/signatures.md: 第3.6.3節を現在の期待と入力へ更新。20個のJSONの字面のうち16個を完全に写し、4個のBeyondの結果型、証明書の破損・returnの破損の二つの字面の置換を明記した。
- diagnostics.lean: 例のモジュールにあるJSONの字面を読み、同じ公開入口と本体の問い合わせを再実行する台本。ソースの字面をテストの期待として検査するものではない。全体の実入口を走らせ、表示用に失敗した問い合わせを選別するだけである。
- clamp-diagnostics.json: 各入力の入口の結果・前提・目標と、5件の自動／明示の証拠の比較を保管する。診断の台本の再実行とJSONとして一致することを確認する。
- 本書: この続きの記録。主な定義・言明・既存の定理の前提と結論は変更しない。

### test-auditの作成時の関門（続き）

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   行18のP1の対照として、今のLeanが非値引数を閉じた後の関係を拒否することを守る。clampは、精密な比較名・枝の事実・返す値の篩の契約と、交換の有限な証明書の再検査を守る。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   非値引数の層を根拠なく残す変更、比較を通常名へ戻す変更、必要な交換証明書を欠落させる変更、範囲外の事実番号を受ける変更、非末尾のreturnEの式の型がUnitなら返す値の篩を検査しない変更があれば失敗する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   以前はtail・appendの非値引数の入力が無く、clampはR40.05aと違うif式だった。今回の入力は既存の復号・準備・実入口の共通の補助を使う表へ足した。診断の台本は主なテストとは別であり、同じ公開入口と問い合わせを再実行して記録を再現するために置く。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。既存のlogicCertificates欄を使い、公開の範囲・検査器・規則・信頼条件は変えない。証明書を作る一時の補助は最終の例から外し、有限なJSONの証拠だけを既存の再検査へ渡す。

### 続きの検査と監査

以下は非末尾の不正なreturnの負例まで含めた最終版の実行である。formal/を作業ディレクトリとし、全てのコマンドを次の共通の包みで実行した。手元の絶対パスは冒頭で定義した記号へ置き換えた。

```sh
LAKE_LOCK_DIR=<shared>/locks <main-repo>/private/tools/lean/lake-locked.sh codex <引数>
```

| 検査 | 上の包みへ渡した引数 | 最終出力の行と終了 |
|---|---|---|
| E3: 交換の実入口 | `env lean -M 12288 Benitoite/Exchange/UserRefinedEntryExamples.lean` | `[lake-locked] wait=1615s run=4s rc=0`、終了0 |
| B2: 既定build | `build`。包みの外側に`/usr/bin/time -l`を付ける | `Build completed successfully (2551 jobs).`、`[lake-locked] wait=1575s run=9s rc=0`。lakeは終了0 |
| A3: 公理依存の監査 | `env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.11c/axioms.lean` | 46件のprint、`[lake-locked] wait=55s run=2s rc=0`、終了0 |
| D3: 診断の再実行 | `env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.11c/diagnostics.lean` | 8入力と5証明要求のJSON、`[lake-locked] wait=50s run=3s rc=0`、終了0 |

E3の29個と閉じ方の表の31個を合わせ、既定buildで60個の通常のguardが通った。未達の受理を許容するguard_msgsは残していない。JSONの復号から実入口までの四つの代表と各負例、候補の後戻りの例も引き続き含む。通常の比較名、証明書無し、壊れた証明書、非末尾の不正なreturnは全てtyping.rejectedである。最後の負例では16問い合わせのうち位置[0,0,1,0,1,1,0,0]の一件が拒否され、返す値の篩の義務を外していないことを確かめた。

[公理監査の台本](axioms.lean)の46件の依存の和集合はpropext・Classical.choice・Quot.soundだけである。主な定理を含む。次は最終実行からの出力である。

```text
'Benitoite.Release.Refinement.Surface.desugar_typed' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.makeOpPrim' depends on axioms: [propext]
'Benitoite.Exchange.CanonicalNames.primitiveName' does not depend on any axioms
[lake-locked] wait=55s run=2s rc=0
```

B2の外側の時間は1,584.599秒（26分24.599秒）、共有ロック待ちは1,575秒、包みの実行時間は9秒である。`/usr/bin/time -l`の出力と、B1と同じ計測方法で同じ一回の子プロセスから得た値は次である。

```text
Build completed successfully (2551 jobs).
[lake-locked] wait=1575s run=9s rc=0
     1584.59 real         4.52 user         4.27 sys
time: sysctl kern.clockrate: Operation not permitted
{"time_exit":1,"outer_wall_seconds":1584.599,"maxrss_bytes":2554494976,"lock_wait_seconds":1575,"lock_run_seconds":9,"lake_exit":0,"sorry_lines":0,"error_lines":0}
```

lakeは終了0であり、time自身の終了1はsandboxの既知の計測の失敗である。最大常駐量は同じ実行のresource.getrusage(RUSAGE_CHILDREN).ru_maxrssで2,554,494,976バイト（2,436.15625 MiB）だった。別のbuildの測定値を代用していない。単独のLeanの値や同時に動く全プロセスの常駐量の合計ではない。buildのsorryとerror:は各0行である。長いロック待ちを含めても、今回の各コマンドは40分以内に終了した。

続きの途中では、入力の標準表の名前の不一致と一時の診断コードの字下げを修正した。また、正しい文のclampでも証明書無しでは受理しないことを途中のguardの失敗で確認し、失敗した問い合わせから有限な証明書を作成した。その補助を削除した最終版のE3・B2・A3・D3を上に記録した。途中の不成功を最終版の成功として数えていない。

大きい生の出力は大きさとSHA-256で記録する。実行の根拠の入力は例のモジュールとsignatures.md、再現の台本と構造化した出力は[diagnostics.lean](diagnostics.lean)と[clamp-diagnostics.json](clamp-diagnostics.json)に保管した。

| 最終出力 | バイト数 | SHA-256 |
|---|---:|---|
| E3 | 37 | `e43c3987c2e0fb67746e0630f527a81ea4605f457cff8099402b51a9f221e368` |
| B2 | 279672 | `b1aebc527ba6377973cb2433e23d868296cc7ecccc0702107a6d0f798975b077` |
| A3 | 4721 | `4f520a1cb28096f951abc32374f1c7e8bea2c3cce1df1501f301bab5376fcd87` |
| D3 | 36193 | `7a0af7a048cb4ec105bcc90d23b5ccf066c5e470004da0a148338007f5ff147c` |

最終差分の監査でもMainStatements・MainTheorems・MainEffects・Typing・Semantics・Step・Surface/CheckAccept・Surface/Property1の8ファイルはB_WORKとバイト単位で一致した。formal/Benitoite/Release/Refinement/の既存の定義・規則・証明のdiffは空である。新しい公理・信頼条件、主な言明の前提と結論、既存の定理の結論の変更は無い。署名の完全な型・構成子・引数・戻り値も変更していない。

最終の静的照合は次の出力だった。

```text
Both derived negative inputs are valid JSON; bad return preserves header and all certificates
16 complete fixture texts and four negative result types match signatures
Entry: 29 normal guards; no unverified hole, new axiom, theorem, public def, debug eval, or guard_msgs
Eight principal statement, typing, execution and surface proof files: byte-identical to B_WORK
```

共通の指示10のRustの差分のgrepは今回も出力0行・終了1だった。Rustの差分は無く、事実や義務を捨てる行は無い。JSONの解析・復号・準備の失敗は全てfalseにし、拒否を要求する行はtyping.rejectedだけを認める。規則・検査器や古いテストの期待を外して受理する変更は無い。(4)の期待の変更はこの続きの指示によるものとして冒頭に記録した。

`git diff --check`は終了0、出力0行である。改造の記録・診断の台本・JSONに手元の絶対パスは無い。診断の再実行は8入力・5証明要求で保存したJSONと意味的に一致し、以前の7入力の記録も保持した。保存したJSONは25,782バイト、SHA-256は`79ef459a9ac97c7775c0175df6c5c8b33665620f402f667c3c642608b2ebe45c`である。


### 取りまとめへの申し送り（続き）

取りまとめの新しい期待に従うLean側の局所確認を終えた。(4)の今の拒否は停止の理由とせず、混在する引数での受理を広げるかはR40-L.13dへ渡す。Rustの対応するP1の行は、この単位では未実施であり、各単位が同じ入力と期待で確認する。(5)は正しい文の形と有限な交換証明書で受理を確認したため、前回の「clamp全体の受理は未達」という状態を解消した。R40.35bは精密な比較名に加えて、必要な証拠を交換へ含めることを確かめる。

規則・検査器・公理・信頼条件・主な言明・既存の定理の結論は変更していない。全比較とgitの書き込み操作は引き続き行っていない。取りまとめのW-L・独立レビュー・取り込みの判断は取りまとめが行う。記録の正は前節の既存の取りまとめのworkの行とする。控えはR40-L.11c-04.patch・05.patchを追加した。
