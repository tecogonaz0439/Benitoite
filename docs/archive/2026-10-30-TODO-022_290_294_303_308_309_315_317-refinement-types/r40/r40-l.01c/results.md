# R40-L.01c の局所確認の結果（未完・停止）

2026-11-19。B_WORK は `4fd5848943ea1708e9015c53ebd13c295aaa7b4b` である。`<repo>` は依頼された作業木、`<main-repo>` は取りまとめのリポジトリ、`<shared>` は依頼されたロック・控えの保存先を表す。以下の lake のコマンドは `<repo>/formal` で実行する。

**以下の第1〜7節は前回の停止時点の記録である。続きの指示を受けた後の調査・現在の期待・既定の import への登録・最終検査は第8節を正とする。**

## 1. 結果と停止の理由

**本単位は未完である。四条件の (4) を閉じておらず、Rust の R40.01b を起動する前提にしない。** (b) の長さの篩付き引数への引渡しと (c) の `Range.getFrom` は、実際の `checkProgramAccepted` に拒否される。受理を期待する `#guard` を false へ変更せず、未完の再現入力として残す。

前の .01a1・.01a2・.01b の results.md を読み、三本の契約・`Refinement.check` を使う本体・宣言表と公開名の接続を確認した。本単位では既存の定義、証明、検査器を変更していない。署名を試験用の写しに置き換えず、実際の `StandardModel.program []` の定義から `FunDecl` を取り、射影と getFrom の鍵は `PublicNames.safeEntries` から取る。

最初に、例の入力側の誤りを除いた。Range の結果の構成子は短い名前の Result の構成子ではなく、`Benitoite.Result.Result.Ok` と `.Error` である。また、多相の関数に対し、例の環境に空制約の判定を明示する必要があった。空制約だけを認める判定を使い、制約付きの型を無条件に許していない。三本の署名の形成・具体化の検査と、これらの入力側の問題は区別する。

さらに、開いた整数比較の連言には交換の証明書が要る。省略時の `CheckInfer.logicProof` は同じ一つの前提・閉じた評価・命題論理の候補を試すが、二つの線形の事実を足す反証を生成しない。例の中に、二行の非負結合による反証の候補を作る小さな補助を置いた。候補は `Certificate.check` と実入口の証明書の会計・再検査を通るものだけを渡す。証明書の生成や検査の失敗を受理に変えていない。これは新しい公理・信頼条件・型付け規則ではない。

それでも残る二例では、呼出しが束縛した Checked 値と元の受け手の欄を結ぶ関係が必要になる。現在の `ValueSlot.retainableAt` は data のスロットを指す整数の欄・List の欄の長さを保持する条件を持たず、`CheckOuterValues.closeLayers` は条件外の層を除く。`CheckValueBinding.fieldRelation` の data の関係は構成子の判定を結ぶもので、全欄の等号ではない。これらは、(b)・(c) の拒否を調べる次の箇所である。本書は、全ての別の導出が不可能だと結論するものではない。

検査器の候補生成・値の関係・篩の移送の変更は、この単位の「新しい例のモジュール」の範囲を越える。補足で許された参照先の切り替えに伴う証明の付け替えにも当たらないため、変更せずに停止する。公理や主定理を変える必要性を確定したものではない。追加単位で、必要な定義と証明の範囲を先に判断する必要がある。

## 2. ファイルと入力

新規のファイルは次の三つである。

| ファイル | 内容 |
|---|---|
| [CheckedRangeEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckedRangeEntryExamples.lean) | 実際の標準表を読む環境、五つの条件と (d) の正の対照、検査する交換の証明書の候補。(b)・(c) の受理の期待は失敗のまま保持 |
| [axioms.lean](axioms.lean) | 三つの公開行の依存列の一致と、既存の主な定義・定理36件の公理監査 |
| 本書 | 入力、結果、停止の根拠、検査と申し送り |

新しい例を `formal/Benitoite.lean` へ import する変更は行っていない。指定された触るファイルの外であり、既知の失敗を既定のビルドへ登録する段階でもない。したがって、後述の既定 build の成功は、この新しいモジュールの成功を含まない。モジュールの成否は個別検査の終了1と二つの失敗で示す。

処理系の R40.01b に引き渡す入力の字面を以下に固定する。これは Lean の型付き表層の構文へ手で写した入力であり、この単位で Rust の構文解析・型検査を実行したものではない。篩の中の公開の射影は、現在の精密な契約と同じ `InternalContracts.integerField`・`lengthField` 等の項へ写す。名前から項への対応の追加を済みとするものでもない。

(a) は、成功値を二つの精密な射影へ渡して比較する形である。

```text
import Range
import Result

function integer(v: Integer) -> Boolean
  return match Range.checkInteger(minimum: 0, maximum: 9, value: v) with
    case Result.Ok(c) -> Range.minimum(c) <= Range.value(c)
    case Result.Error(_) -> false
  end match
end function
```

(b) は、成功値と、その射影の List を、長さの等号を要求する引数へ渡す形である。

```text
import Range
import Result
import List

function requireLength(c: Range.CheckedLength[Integer], xs: List[Integer]{ys | List.length(ys) = Range.checkedLength(c)}) -> Unit
  return ()
end function

function length(xs: List[Integer]) -> Unit
  return match Range.checkLength(minimum: 0, maximum: 9, values: xs) with
    case Result.Ok(c) -> requireLength(c: c, xs: Range.lengthValues(c))
    case Result.Error(_) -> ()
  end match
end function
```

(c) は、成功値の `indexValues` と同じ長さの List を渡す形である。

```text
import Range
import Result

function index(xs: List[Integer], i: Integer) -> Unit
  return match Range.checkIndex(index: i, values: xs) with
    case Result.Ok(c) ->
      discard Range.getFrom(checked: c, ys: Range.indexValues(c))
    case Result.Error(_) -> ()
  end match
end function
```

(d) は、成功値そのものに契約を越える篩を要求する。射影の結果の篩の移送の失敗と区別するため、`Range.value(c)` を新たな整数の束縛へ移す形にはしない。対照では、篩を `Range.minimum(d) <= Range.value(d)` に変えるだけである。

```text
import Range
import Result

function overclaim(v: Integer) -> Unit
  return match Range.checkInteger(minimum: 0, maximum: 9, value: v) with
    case Result.Ok(c) ->
      bind impossible: Range.CheckedInteger{d | Range.value(d) < Range.minimum(d)} <- c
      ()
    case Result.Error(_) -> ()
  end match
end function
```

(e) は、未分岐の Result を射影へ渡す形である。

```text
import Range

function unchecked(v: Integer) -> Unit
  discard Range.value(Range.checkInteger(minimum: 0, maximum: 9, value: v))
end function
```

## 3. テストの作成時の関門

`test-audit` の四つの問いを、その文のまま記す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   公開の三本の検査関数の成功型を、実入口が精密な射影と getFrom の前提として使うこと、契約を越える篩と未分岐の Result を拒否することを確かめる。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   公開表を篩の無い旧結果型へ戻すこと、射影への引渡しで成功型の篩を失うこと、検査に失敗する義務を省略して受理することが対象である。今回、実入口への接続で未解決の拒否が実際に再現した。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   .01a1〜.01b は契約の形成・本体の型付け・公開表への接続を示す。既存の SurfaceCheckedMainExamples は結果を捨てる。今回必要な、利用者の本体の引数・篩への引渡しは、それらの証明の対象ではない。環境と評価の補助を一つの新しいモジュールで共有する。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。既存の実入口・標準表・公開名・交換の証明書の欄を使う。補助は例のモジュールの中に置き、本番の公開範囲・引数・フラグを増やしていない。

## 4. 最終の局所検査

最終の記録は C18 である。コマンド:

```sh
env LAKE_LOCK_DIR=<shared>/locks \
  <main-repo>/private/tools/lean/lake-locked.sh codex \
  env lean -M 12288 \
  Benitoite/Release/Refinement/Surface/CheckedRangeEntryExamples.lean
```

終了1。ロック内の所要は91秒、待ちは0秒である。最終の出力のうち、六つの guard と実入口の二つの拒否は次のとおりである。

```text
(a) 比較の受理: true
(b) 長さの引数の受理: false
Benitoite/Release/Refinement/Surface/CheckedRangeEntryExamples.lean:233:0: error: Expression
  false
did not evaluate to `true`
(c) getFrom の受理: false
Benitoite/Release/Refinement/Surface/CheckedRangeEntryExamples.lean:236:0: error: Expression
  false
did not evaluate to `true`
(d の対照) 下限の篩の受理: true
(d) 過剰な主張の拒否: true
(e) 未分岐の Result の拒否: true
(b) 実入口の結果: Except.error
  (CheckAccept.EntryError.typing { path := [0, 1, 1], reason := "type or certificate check failed" })
(c) 実入口の結果: Except.error
  (CheckAccept.EntryError.typing { path := [0, 0, 1], reason := "type or certificate check failed" })
[lake-locked] wait=0s run=91s rc=1
```

| 完了条件 | 状態 | C18 の出力 |
|---|---|---|
| (a) 成功値の比較 | 済み | `(a) 比較の受理: true` |
| (b) 長さの篩付き引数への引渡し | 未完・拒否を再現 | `(b) 長さの引数の受理: false`、233行の guard が失敗 |
| (c) getFrom への同じ長さの List の引渡し | 未完・拒否を再現 | `(c) getFrom の受理: false`、236行の guard が失敗 |
| (d) 契約を越える篩の拒否 | 済み | `(d) 過剰な主張の拒否: true` |
| (d) の正の対照 | 済み | `(d の対照) 下限の篩の受理: true` |
| (e) 未分岐の Result の拒否 | 済み | `(e) 未分岐の Result の拒否: true` |

`true` は各 guard の期待との一致を示す。(d)・(e) は拒否の期待を満たすという意味であり、過剰な主張を受理したという意味ではない。C18 のエラーを数え直し、二つの失敗以外の構文・型・証明のエラー、`sorry` の警告が無いことを確認した。両方の拒否は `typing` の `rejected` であり、`unknown` の打切りではない。


途中の検査では、構成子名・空制約の判定・補助の構文・比較の行番号の誤りを修正した。また、単なる整数の束縛にした (d) では移送の失敗による拒否と区別できなかったため、成功値そのものに篩を要求する形へ直し、許される下限の篩を同じ場所で要求する正の対照を追加した。これらを既存の検査器の不具合として数えていない。最終の局所検査で残る失敗だけを本単位の未完の根拠にする。

C17 は完了の記録が得られず、割り込んで終了した。成功・失敗の根拠に使わず、同じソースを C18 で実行し直した。rtk を通さない C18 も、lake のロックと `-M 12288` は維持する。

## 5. 既定 build と A-L

既定のターゲットは次の呼出しで確認した。

```sh
env LAKE_LOCK_DIR=<shared>/locks /usr/bin/time -l \
  <main-repo>/private/tools/lean/lake-locked.sh codex build
```

lake 自身は終了0である。新しい例のモジュールを含まない既定の2546 jobs の確認であり、(b)・(c) の成功の証拠にはしない。

```text
Build completed successfully (2546 jobs).
[lake-locked] wait=0s run=1s rc=0
        0.74 real         0.96 user         0.59 sys
time: sysctl kern.clockrate: Operation not permitted
```

| 計測 | 値 |
|---|---:|
| 外側の所要 | 0.745秒 |
| ロック待ち | 0秒 |
| ロック内の所要 | 1秒 |
| lake の終了 | 0 |
| time の終了 | 1 |
| 子プロセスの最大常駐量 | 98,926,592バイト（約94.3 MiB） |

`/usr/bin/time -l` の sysctl が sandbox に拒否されたため、time 自身の終了は1である。lake 自身の成否はラッパーの `rc=0` から取り、最大常駐量は `resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss` で補った。これは同時に動いた全プロセスの常駐量の合計ではない。計測の台本は次のとおりである。

```python
import json, os, re, resource, subprocess, time
from pathlib import Path
root = Path('<shared>')
env = dict(os.environ)
env['LAKE_LOCK_DIR'] = str(root / 'locks')
started = time.perf_counter()
log = root / 'R40-L.01c-build.log'
with log.open('w') as out:
    rc = subprocess.call(['/usr/bin/time', '-l', '<main-repo>/private/tools/lean/lake-locked.sh', 'codex', 'build'], env=env, stdout=out, stderr=subprocess.STDOUT)
content = log.read_text()
markers = re.findall(r'\[lake-locked\] wait=(\d+)s run=(\d+)s rc=(\d+)', content)
record = dict(time_exit=rc, elapsed_seconds=round(time.perf_counter()-started,3), maxrss_bytes=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)
if markers:
    wait, run, lake_exit = map(int, markers[-1])
    record.update(lock_wait_seconds=wait, lock_run_seconds=run, lake_exit=lake_exit)
(root/'R40-L.01c-build-measurement.json').write_text(json.dumps(record,indent=2)+'\n')
print('\n'.join(content.splitlines()[-8:]))
print(json.dumps(record))
raise SystemExit(record.get('lake_exit',2))
```


A-L のコマンド:

```sh
env LAKE_LOCK_DIR=<shared>/locks \
  <main-repo>/private/tools/lean/lake-locked.sh codex \
  env lean -M 12288 \
  ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.01c/axioms.lean
```

A-L は終了0、ロック内の所要は8秒である。三つの lookup の `example … := rfl` もこの実行で検査した。36件の全出力:

```text
'Benitoite.Release.Refinement.InternalContracts.checkInteger' does not depend on any axioms
'Benitoite.Release.Refinement.InternalContracts.checkInteger_wf' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.InternalContracts.checkInteger_annotation' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.InternalContracts.checkLength' does not depend on any axioms
'Benitoite.Release.Refinement.InternalContracts.checkLength_wf' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.InternalContracts.checkLength_annotation' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.InternalContracts.checkIndex' does not depend on any axioms
'Benitoite.Release.Refinement.InternalContracts.checkIndex_wf' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.InternalContracts.checkIndex_annotation' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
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
'Benitoite.Release.Refinement.StandardSafe.Composed.checks_environment' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardSafe.Composed.checks_row_typed' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardModel.body_typed_of' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardModel.body_scoped' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.PublicNames.check_lookup' depends on axioms: [propext]
'Benitoite.Release.Refinement.PublicNames.checkEntries_lookup' depends on axioms: [propext]
'Benitoite.Release.Refinement.PublicNames.safeEntries_rows' does not depend on any axioms
'Benitoite.Release.Refinement.PublicNames.collision_refined' depends on axioms: [propext]
'Benitoite.Release.Refinement.PublicNames.composed_lookup' depends on axioms: [propext]
'Benitoite.Release.Refinement.PublicNames.checkEntries' does not depend on any axioms
'Benitoite.Release.Refinement.StandardModel.Body.original' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.Body.definition' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.body_lookup' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.checks_scoped' depends on axioms: [propext, Classical.choice, Quot.sound]
[lake-locked] wait=0s run=8s rc=0
```

C18 では、新しい例の定義三件にもソース末尾の `#print axioms` を実行した。guard の二つの失敗によってコマンド全体は終了1であり、その事実を隠して終了0の A-L と混ぜない。三件の出力:

```text
'_private.Benitoite.Release.Refinement.Surface.CheckedRangeEntryExamples.0.Benitoite.Release.Refinement.Surface.CheckedRangeEntryExamples.comparison_lookup' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckedRangeEntryExamples.0.Benitoite.Release.Refinement.Surface.CheckedRangeEntryExamples.certifiedInput' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckedRangeEntryExamples.0.Benitoite.Release.Refinement.Surface.CheckedRangeEntryExamples.accepted' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
```

出力の名前の数と各公理の集合を機械的に照合した。

```text
A-L: 36 / 36 only allowed axioms
candidate definitions: 3 / 3 only allowed axioms
```

許可された `propext`・`Classical.choice`・`Quot.sound` 以外の公理は無い。主な定義の監査の成功は、未完の二つの受理の成功を意味しない。


## 6. 言明・弱化・範囲の監査

作業末にも HEAD は B_WORK のままである。既存の全ての formal ファイルに B_WORK との差分が無いことを確認した。したがって、主な言明・既存の定理の前提と結論・公理・信頼条件はバイト単位で変わっていない。

```text
HEAD = B_WORK; tracked formal files unchanged; Rust source/examples diff: empty
candidate source: no sorry, axiom, unsafe; added Lean lines: 265
new guards: 6
```

本番のコードの追加・削除は0行、既存の試験の変更は0行、新しい例のモジュールは265行である。二つの未完の guard を消す・ignore する・拒否の期待へ変更する処置はしていない。

共通指示10のコマンド:

```sh
git diff 4fd5848943ea1708e9015c53ebd13c295aaa7b4b \
  -- crates/benitoite/src crates/benitoite/examples | \
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、末尾の grep は終了1（該当なし）である。Rust の差分自体も無い。`git diff --check B_WORK` は終了0だった。新規の三ファイルにも、行末の空白、絶対パス、相対リンクを別に検査した。


`certifiedInput` の `bodyQueries` の `.error => []` と、証明書を探す `findSome?` は、証明書の候補だけを作る処理である。候補が無ければ、実入口は元の必須の含意を検査し、証明できないものを拒否する。事実又は義務を省略して受理する変更ではない。`standardKey` も、公開名の行が `composed = none` なら `none` を返し、通常側の型へ落とさない。

作業末の検査は補足を優先し、既定 build と A-L を行う。`scripts/check.sh`・全比較 `scripts/check-formal.sh`・Cargo の検査・gen_skill は未実施で、本単位では対象外である。ネットワークの検査を起動しておらず、sandbox の既知のネットワークの失敗を本単位の失敗に混ぜていない。

依頼の写しと units-lean.md のこの単位の節に食い違いは無い。補足の「formal/.lake がまだ無い」と現物には差があり、開始時点で約6.0 GB があった。これを消さずに使った。計画外の既存ファイルの追随は無い。

## 7. 控え・記録・申し送り

指定された checkpoints に控えを置いた。`git diff B_WORK -- formal` だけでは git にまだ登録していない新規ファイルが入らないため、読み取りだけの `git diff --no-index -- /dev/null <新規ファイル>` の差分も同じ控えへ続けて保存した。git の登録・コミット・ブランチ・checkout・stash・reset は行っていない。

生の記録を改造の根拠へのリンクにはせず、要る入力・出力・計測の台本を本書と axioms.lean へ写した。控えは第1版（入力の準備）、第2版（失敗の特定）、第3版（C18 の最終ソース）である。

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| `R40-L.01c-initial-build.log` | 229,383 | `26dd08f30ad39dfd720a3b402398c521520708b457cdd0f9e5345a24f0d5619d` |
| `R40-L.01c-C15.log` | 291 | `357f5f3c579a28f4139cb8c558783539f5cf7b099ec97ed79448ecdea2df80e4` |
| `R40-L.01c-C16.log` | 1,377 | `bb4e92d972994e4e46a7133e7f2e067af3bad88f2d3277bc4e01e4a1b1b80244` |
| `R40-L.01c-C18.log` | 1,419 | `f83d5850c3afb7c143f2ff10c268c8b30ca129fd1b49f0778e2b68fbdfe6302c` |
| `R40-L.01c-build.log` | 229,504 | `1c5f0a9d261e5efd897e9097b69b997cc5d1479fb28f63b5cc8ba17d17b042bb` |
| `R40-L.01c-build-measurement.json` | 146 | `455f402ec20e26648a9addfaecc326c566bae6134d0b51e61f015fd305663cc2` |
| `R40-L.01c-axioms.log` | 3,958 | `9ad5e9c72dd2654cf59812befd0d36fa14b8eb18655c67d8d4f3f57e18856a14` |
| `R40-L.01c-measure.py` | 1,085 | `23f178dbf6808a074b97483d89c4a37e024b43d5f842bc0659e60151449c4e69` |
| 最終の控え 第3版 | 12,628 | `711751486347de8a59580d0052f802f44af09c926dbd1eda8da70fbff6ec2cc1` |


残りは次のとおりである。追加の実装を了承されたものとして進めない。

| 残り | 見込み | 受け入れの条件 |
|---|---|---|
| (b)・(c) の失敗した含意と data の欄の関係の調査、追加単位の範囲の決定 | 不明 | 定義・言明・信頼条件への影響を先に判断する |
| 必要な候補生成又は移送の変更と証明、レビュー | 不明 | 公理・主定理の前提と結論を黙って変えない |
| 五条件と (d) の正の対照の個別検査、既定 build、A-L | 個別検査は今回約1〜2分。変更後の全体 build は不明 | 受理の二例も true になり、局所モジュール全体が終了0になる |
| 例の既定ターゲットへの登録と取りまとめの受け入れ | 不明 | 四条件を閉じてから Rust の前提にする |

## 8. 続き

### 8.1 調査の結果と現在の扱い

取りまとめの続きの指示1〜3を実行した。**(b)・(c) は、射影をいったん局所へ束縛する形でも拒否された。本来の受理は未完のままである。** 変更案は本節に記録し、型付け規則・検査器・公理・主な言明は変更していない。

(a)・(d)・(e) と (d) の正の対照は元の形を保ち、新しい例のモジュールを `formal/Benitoite.lean` から import する。(b)・(c) の直接の形と局所束縛の形は、続きの指示3に従い、現在の拒否を確認する guard として登録する。この期待の変更は取りまとめの明示の指示によるものであり、O142・O143 の受理を達成したという扱いにはしない。

| 条件 | 現在の実入口 | 本来の受理の完了条件 |
|---|---|---|
| (a) 比較 | 受理 | 確認済み |
| (b) lengthValues を直接引数へ渡す | 拒否 | 未完 |
| (b) lengthValues を局所へ束縛して引数へ渡す | 拒否 | 未完 |
| (c) getFrom へ indexValues を直接渡す | 拒否 | 未完 |
| (c) indexValues を局所へ束縛して getFrom へ渡す | 拒否 | 未完 |
| (d) 過剰な篩／許される篩の対照 | 拒否／受理 | 確認済み |
| (e) 未分岐の Result を射影へ渡す | 拒否 | 確認済み |

P1 の下では、この四つの (b)・(c) を現在の処理系が受理してよいとは言えない。R40.01b・R40.12 は、今回受理された形だけを Lean の受理の証拠として使う。これらの四つを処理系も拒否するなら、この入力での拒否は一致する。処理系だけが受理するなら、Lean より多く受理する差であり、P1 に適合しない。「処理系の方が少なく受理する差」として扱うことはできない。本単位では Rust の検査を行っていないため、処理系で実際にどちらになるかは未確認である。

### 8.2 局所束縛版の入力

(b) の `length` の成功腕は、次に置き換えて調べた。`requireLength` とそれ以外の宣言は第2節と同じである。

```text
case Result.Ok(c) ->
  bind ys <- Range.lengthValues(c)
  requireLength(c: c, xs: ys)
```

(c) の `index` の成功腕は、次に置き換えて調べた。

```text
case Result.Ok(c) ->
  bind ys <- Range.indexValues(c)
  discard Range.getFrom(checked: c, ys: ys)
```

`lengthBoundDef` と `indexBoundDef` がこの入力の型付き構文である。射影の呼出し結果を閉じた後の型は、二つとも `List[Integer]` であることを別の guard で確認する。したがって、この時点で型付き構文の `Block.bind` に置く型も、推論された篩の無い `List[Integer]` である。篩付きの型を先に忘れた試験入力を作ったわけではない。

### 8.3 拒否する判断の経路

[CheckAccept.checkProgramAccepted](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckAccept.lean) は `checkProgram` を先に実行する。今回の四入力は型付けで拒否され、`acceptProgram` の被覆の判定へは進まない。

1. **射影の実際の契約は精密である。** `standardKey` は `PublicNames.safeEntries` から `%Range.lengthValues.refined`・`%Range.indexValues.refined` を選び、`standardDecl` は実際の `StandardModel.program []` の定義から署名を取る。`InternalContracts.checkedLengthValues` の結果は、List の長さと CheckedLength の length 欄の等号と上下限を持つ。`checkedIndexValues` の結果も、List の長さと CheckedIndex の values 欄の長さの等号を持つ。

2. **呼出しで受け手を一つの新しいスロットへ束縛する。** [CheckInfer.inferExprFuel](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckInfer.lean) の `.call` の直接の callee の場合は、`inferExprsFuel`・`bindValue` で引数の型と関係を作り、`bindParams` の環境で `inferValsTel` を実行する。射影の結果型の述語は、この新しい data のスロットの欄を参照する。

3. **data の束縛の関係は欄の等号を含まない。** [CheckValueBinding.bindingAt?](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckValueBinding.lean) は [valueBindingRelation?](../../../../../formal/Benitoite/Release/Refinement/ValueBindingRelation.lean) を通し、[fieldRelation](../../../../../formal/Benitoite/Release/Refinement/FieldRelationSyntax.lean) を使う。sort が data のときは、`constructorFieldRelation` が作る構成子判定どうしの同値である。同じ CheckedLength の構成子と分かっても、二つの値の length 欄が等しいという前提は生成されない。CheckedIndex の values 欄の長さも同じである。

4. **結果型を外側へ閉じるとき、欄を指す篩の層が除かれる。** `CheckInfer.closeCallResult` → [CheckOuterValues.outerValues?](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckOuterValues.lean) → `closeLayers` → `retainableLayer` → `Slot.retainable` → [ValueSlot.retainableAt](../../../../../formal/Benitoite/Release/Refinement/ValueSlotSyntax.lean) を辿る。`integerPosition` は、対象スロットを含む整数の欄の射影や、List の欄を受け手にした長さを保持する場合を持たない。例えば `field(length, var 1)` と `L(field(values, var 1))` は、data スロット1を指す位置として許されない。このため当該の層を除き、二つの射影とも `List[Integer]` になる。ordinary の経路の `outerType` でも、引数のスロットを指す同じ層を外す。

5. **局所束縛は失った事実を取り戻さない。** `.bind` の経路は `Γ.extend t` を作り、[Ctx.facts](../../../../../formal/Benitoite/Release/Refinement/Context.lean) がその型の事実を読む。ここで `t` は既に篩の無い List である。さらに `Expr.call` は `valueOf?` を持たないため、`bindingAt?` によって元の呼出し結果との関係を新しく付けることもできない。

6. **局所を次の呼出しへ渡すと、その局所の長さとの等号だけを得る。** 引数位置では局所 `ys` が値なので、List の `fieldRelation` による `L(ys_arg) = L(ys_local)` は付く。しかし Checked 値の再束縛には構成子の関係しか付かない。`inferValsTel` → `inferArg` が求める長さの等号には、`ys_local` と Checked の欄を結ぶ前提が無い。これが局所束縛版の失敗した義務である。

(b) の実際の問い合わせの位置は `[0, 1, 1, 0, 1, 0, 1, 0, 2, 1]`、(c) は `[0, 0, 1, 0, 1, 0, 1, 0, 2, 1]` であった。いずれも `inferArg` の篩の導入の位置である。問い合わせを構成したのは、実際の `certifiedInput` の下で `bodyQueries` が再度推論した案内であり、別の表や本体に差し替えていない。

この位置では、`var 0` が List の引数のスロット、`var 1` が Checked 値の引数のスロット、`var 2` が束縛した `ys`、`var 3` が元の成功値 `c`、`var 4` が照合した Result である。`L` を List の長さ、`F` を正確な FieldRef の射影と略記すると、必要な部分は次の形になる。

| 入力 | 実際の前提にある事実 | 欠けている事実 | 失敗した結論 |
|---|---|---|---|
| (b) 局所束縛 | `L(var 0) = L(var 2)`、`F_length(var 1) = L(F_values(var 1))`、`var 1` と `var 3` の構成子判定の同値、両 CheckedLength の不変条件 | `L(var 2) = F_length(var 3)`、`F_length(var 1) = F_length(var 3)` | `L(var 0) = F_length(var 1)` |
| (c) 局所束縛 | `L(var 0) = L(var 2)`、`0 <= F_index(var 1) < L(F_values(var 1))`、`var 1` と `var 3` の構成子判定の同値、両 CheckedIndex の不変条件 | `L(var 2) = L(F_values(var 3))`、`L(F_values(var 1)) = L(F_values(var 3))` | `L(var 0) = L(F_values(var 1))` |

実際の問い合わせの全文を [followup-queries.txt](followup-queries.txt) に保存した。`hasLengthCountermodel` は同じ入力から問い合わせを再生成し、各前提の解釈が全て true で結論が false になる観測を探す。観測は、List を空、両 Checked の values 欄を一要素、length を1、index を0とする小さなものである。Result のスロットは、同じ Checked を持つ実際の Ok のタグにする。

これはプログラムの実行結果の反例ではなく、現在の推論の候補が要求する含意の前提が不足していることの反モデルである。`Entails.sound` により、こうした観測が存在する含意は証明書の探索を強くするだけでは証明できない。全ての別の型付けの導出が不可能だとは結論しない。

最終の既定 build で、次の四つの判断経路の guard が通った。

```text
(b 経路) 射影の結果は篩を持たない List: true
(c 経路) 射影の結果は篩を持たない List: true
(b 経路) 実際の失敗した義務の反モデル: true
(c 経路) 実際の失敗した義務の反モデル: true
```

二つの反モデルは、保存した別の表の写しに対してだけ調べたものではなく、`certifiedInput` の下の実入力から再生成した問い合わせに適用している。問い合わせのデータを得る段階と、その同じデータの解釈を評価する段階を分けても、`model_stage_eq` の `rfl` が示すとおり条件は変わらない。


### 8.4 受理に要る変更の案（未実装）

以下は追加単位を決めるための案である。今回、いずれの変更も実装していない。`ValueSlot.retainableAt` に data の field を許す一行だけを足す案は採れない。`ValueSlotSound.integerPosition_sound`・`retainableAt_sound` は現在の構成子だけの関係から示す定理であり、その前提から欄の等号は導けないためである。

**案A: 束縛の際に、宣言済みの欄の観測を結ぶ関係を追加し、それを前提に移送する。**

- `CheckValueBinding.bindingAt?`・`valueBindingRelation?` に接続する補助で、同じ受け手の宣言済みの整数の欄と、List の欄の長さを列挙する。既存の data の `fieldRelation` は構成子判定の関係として保ち、整数の欄どうしの等号と List の欄の長さどうしの等号を、生成する篩の事実に追加する。元の `c` と新しい引数のスロットを結ぶとき、この同じ欄の関係も保存する。
- 同じ値への束縛で追加した関係が真であることと、その関係を使った一回の置換が真を保存することを証明する。`ValueSlotSound` の既存の前提から強い結論を出すようには変更せず、欄の等号を明示した補助の定理と検査を追加する。`ValueSlotStable` の別スロットの非干渉・置換の可換性も、その新しい場合について示す。
- `BuiltinSchema.candidates`・`BuiltinLogic` の葉の検査と健全性、`CheckValueBinding` の反射性の証明書、`CheckOuterValues.Slot.retainable`・`retainedLayerCertificate`・`closeLayers` を新しい証拠へ接続する。外へ移す List の長さの事実と、getFrom の第一引数の再束縛で要る欄の関係の両方を対象にする。
- `CheckInfer`・`CheckOpenInfer` の候補生成も接続する。長さの等号の移送に要る証明書は、既存の等号の置換又は線形結合で作って再検査する。証明書なしで含意を真と扱わない。
- **規則と主な定理への影響:** 既存の `E_Refine`・`V_Refine`・部分型の規則で表せる関係の追加とする方針であり、核の型付け規則は変えない。証明書検査器の新しい場合とその健全性の証明は要る。`outerValues_sound`・`checkExprAt_sound`・開いた検査の対応する定理・`checkProgramAccepted_sound` の前提と結論を保って接続する。07-04 の主な定理（`progress`・`preservation`・`steps_preservation`・`step_sound`・`initial_typing`・三つの対象健全性・`effect_soundness`）の前提と結論は変えない。追加の葉の健全性を証明して既存の一般の証明へ接続する範囲とする。これが成立しないと分かった時点で再び停止する。
- **注意:** Checked 系だけを手で特別扱いするなら、対象の宣言と FieldRef の照合を明示する必要がある。任意の data へ広げるなら、観測する欄の有限列、型引数の具体化、入れ子の扱いを別に定める。観測不能な欄を既定の整数へ置き換えて受理する実装にはしない。

**案B: 値の実引数は再束縛せず、元の値で依存列を具体化する呼出しの経路を追加する。**

- `Surface/Rules.lean` の `E_CallDirect` と `OpenSurface` に、値の実引数を元の文脈で直接読む場合を追加するか、同じ意味の派生規則を証明する。`CheckGuide`・`CheckInfer`・`CheckOpenInfer`・`CheckNoRangeClauses`・`CheckOpen` に同じ場合を接続する。`inferValsTel` の依存列の具体化に、元の `Val` を渡す。
- `Surface/Desugar.callComp` は現在、値の式も含めて `letChain` で再束縛する。したがって推論器だけを変える案にはしない。`callArgs`・`sequenceArgs` の既存の値／評価の計画を利用できるか調べ、値の式には余分な let を置かず、値でない式の評価順と回数を保つ脱糖に接続する。核の `C_DependentApp` の実値での具体化を使い、核の `C_Let` の規則は変更しない。
- 局所束縛版では、射影の受け手 `c` と、getFrom の `c`・`ys` はいずれも値なので、この経路を使う候補になる。元の直接の getFrom の形まで受理するには、値と値でない式が混在した引数の計画も必要である。全引数が値の場合だけの実装を、元の直接の形も受理する変更と呼ばない。
- **規則と主な定理への影響:** 表層の呼出しの規則と脱糖を変更する案であり、案Aより接続の範囲が広い。`CheckExprCallSound.callDirect_step`・`CheckOpenExprCallSound.callDirect_step`、`OpenSurfaceCallExpr.callDirect_core` などの表層から核への呼出しの保存、`Surface.desugar_typed`、`checkProgramAccepted_sound` の証明の追随が必要となる。核の型付け規則・実行規則・主な定理の前提と結論は保つ方針である。核の主な証明へ新しい仮定を追加する案にはしない。脱糖の意味の一致も確かめる必要がある。
- **注意:** 先に値だけの経路を小さく試す必要がある。既存の部分適用、引数の並べ替え、辞書、パイプ、継続、範囲引数との相互作用は未検証である。

案Aは現在の全引数を再束縛する方式を保ち、欠けた二つの関係をともに補う候補である。まずは案Aの、宣言済みの整数一欄と List 一欄についての反射性と移送の証明を、小さな試行にすることを提案する。案Bは、表層の規則と脱糖も変える選択肢として分ける。設計者の判断は未取得である。

以下は未測定の見込みであり、今回この作業を始める了承を得たものではない。

| 残りの作業 | 案A | 案B | 区切りと受け入れ |
|---|---|---|---|
| 小さな試行と範囲の確定 | 30〜45分 | 30〜60分 | 一つの getter と局所束縛版の getFrom の証明を読み、主な言明を保てるか判断する |
| 定義・候補生成・証明の実装 | 3〜6時間 | 4〜8時間 | 試行の結果で見直す。主定理の前提・結論を変える必要があれば停止する |
| 関係する個別検査と既定 build、A-L | 個別検査は今回数分。変更後の全体 build は不明 | 同左 | 五条件・正負の対照・同じ入力の受理範囲を確認する |
| 定義・言明・仮定のレビュー | 不明 | 不明 | 追加の葉又は表層規則と脱糖を独立に確認する |
| 取りまとめの受け入れ、Rust の前提への反映 | 不明 | 不明 | Lean が実際に受理した入力だけを R40.01b・R40.12 の前提にする |

### 8.5 今回の変更と検査

今回の変更は、例の局所束縛版・判断経路の確認と拒否の記録、`formal/Benitoite.lean` の import 一行、A-L の説明、結果の記録である。実際の失敗した問い合わせの全文は [followup-queries.txt](followup-queries.txt) に写した。案A・案Bの定義・規則・検査器の変更は無い。

全ての lake は、これまでと同じ `LAKE_LOCK_DIR` と `lake-locked.sh codex` を通した。個別の検査のコマンドは F01〜F04 で共通である。

```sh
env LAKE_LOCK_DIR=<shared>/locks \
  <main-repo>/private/tools/lean/lake-locked.sh codex \
  env lean -M 12288 \
  Benitoite/Release/Refinement/Surface/CheckedRangeEntryExamples.lean
```

| 記録 | 内容 | 終了と出力 |
|---|---|---|
| F01 | 局所束縛版も受理を期待して実行 | 終了1、134秒。元の直接の二例と、局所束縛の二例がいずれも false |
| F02 | 現在の拒否を記録し、実際の問い合わせを抽出 | 終了0、186秒。八つの guard が true。問い合わせの全文を followup-queries.txt へ保存 |
| F03 | 結果型と反モデルの診断を追加 | 終了1、297秒。(c) の診断だけが elaboration の上限に達した |
| F04 | 診断で全ての証明書を再検査する重複を除いた | 終了1、271秒。同じ (c) の診断で上限に達した |
| B1 | その一件の上限を1200万にした既定 build | lake は終了1、外側476.207秒。失敗ターゲットは CheckedRangeEntryExamples、その依存先の Benitoite は未完了 |
| F17 | 保存した同じ問い合わせの観測の評価だけをカーネルで確認 | 終了0、1秒。`recorded query countermodel by kernel reduction: true` |
| F18 | 実入力からの再生成もカーネルの簡約だけで試行 | 終了1、2秒。非計算的な lengthQueries の定義で止まった。成功として数えない |
| F19 | 実入力からの再生成を含む二段階の診断 | 終了0、10秒。`actual countermodel in two stages: true` |
| B2（最終） | 二段階に直し、上限を400万に戻した後の既定 build | lake は終了0。下の2547 jobs と12個の guard を確認 |
| A-L（最終） | 現在の root を import した公理監査 | 終了0、1秒。36件と三つの依存列の rfl の例を確認 |

F05〜F16 は、問い合わせを単独で評価する切り分けである。F05 は一時ファイルの構文の誤り、F06〜F08・F12・F13 の p2・F14・F16 は途中で中断したため完了の根拠にしない。F09・F10・F11・F13 の p1 は個々の前提の評価、F15 は整数比較と欄の長さを別々に評価する確認が終了0だった。これらの一時の入力を最終の例の代わりにはしていない。

最終の B2 のコマンド:

```sh
env LAKE_LOCK_DIR=<shared>/locks /usr/bin/time -l \
  <main-repo>/private/tools/lean/lake-locked.sh codex build
```

その出力:

```text
(a) 比較の受理: true
(b 直接) 現在の拒否: true
(c 直接) 現在の拒否: true
(b 局所束縛) 現在の拒否: true
(c 局所束縛) 現在の拒否: true
(d の対照) 下限の篩の受理: true
(d) 過剰な主張の拒否: true
(e) 未分岐の Result の拒否: true
(b 経路) 射影の結果は篩を持たない List: true
(c 経路) 射影の結果は篩を持たない List: true
(b 経路) 実際の失敗した義務の反モデル: true
(c 経路) 実際の失敗した義務の反モデル: true
Build completed successfully (2547 jobs).
[lake-locked] wait=0s run=179s rc=0
      179.45 real       187.61 user         2.86 sys
time: sysctl kern.clockrate: Operation not permitted
```

(b)・(c) の四つの `現在の拒否: true` は拒否を期待する guard が通ったという意味である。本来の受理を完了とする出力ではない。実入口の結果も、四入力とも `Except.error (CheckAccept.EntryError.typing ...)` で、理由は `type or certificate check failed` である。

| B2 の計測 | 値 |
|---|---:|
| lake の終了 | 0 |
| 外側の所要 | 179.461秒 |
| ロック待ち | 0秒 |
| ロック内の所要 | 179秒 |
| 子プロセスの最大常駐量 | 4,694,523,904バイト（約4.372 GiB） |
| time 自身の終了 | 1 |

計測は第5節の台本の記録名だけを `R40-L.01c-followup-build` へ変えた。`time` の sysctl の失敗と lake 自身の終了0を分け、最大常駐量を `getrusage` で補う点も同じである。

A-L は第5節と同じコマンドで、現在の [axioms.lean](axioms.lean) を検査した。最終行と出力の機械的な照合:

```text
[lake-locked] wait=0s run=1s rc=0
A-L: 36/36, only allowed axioms
example definition axiom audit: 4/4, only allowed axioms
final build: success; guard expectations: 12/12; no errors or sorry
```

例の定義四件は `comparison_lookup`・`certifiedInput`・`accepted`・`model_stage_eq` であり、既定 build の出力で照合した。許された `propext`・`Classical.choice`・`Quot.sound` 以外の公理は無い。主な定理の前提・結論・信頼条件は変わっていない。

診断の再生成を含む guard は長い Lean の検査として扱い、取りまとめの指示3どおり既定 build に含めた。Rust の長い試験の区分や ignore を変えて検査から除く処置は行っていない。


### 8.6 テストの作成時の関門と監査

第3節に写した四つの問いへの、今回の追加分の答えは次のとおりである。問いの文面は第3節のままである。

1. 局所束縛によって本来の長さの契約を利用できるかという、取りまとめが指定した実入口の境界を守る。判断経路の guard は、実際の精密な署名から篩が除かれる箇所と、実際の失敗した義務の事実不足を分けて確かめる。
2. 束縛しただけで失った欄の等号を復元したと誤認すること、構成子の同値を欄の等号として扱うこと、証明書生成器の探索の失敗と論理的な事実不足を混同することが対象である。
3. 直接の形の拒否だけでは、取りまとめが指定した局所束縛版の可否を判断できない。既存の準備と実入口を共有し、入力の成功腕だけを変える。反モデルは実際に失敗した問い合わせに適用し、別の合成表や試験用の型付けに置き換えない。
4. 本番の公開範囲・引数・フラグは増やさない。補助と観測の小さな値は例のモジュールに閉じる。公理・主な言明・信頼条件は増やさない。

既存の formal の差分は `formal/Benitoite.lean` の import だけである。核の型付け・検査器・標準の署名・主な言明と定理は B_WORK と同じであり、前提・結論・公理・信頼条件の変更は無い。Rust のソースと example の差分も空である。HEAD は B_WORK のままで、git の書き込み操作は無い。

```text
(a), (d), (e) source definitions: byte-identical to checkpoint-03
existing formal change: root import only; core, checker, signatures, main statements/theorems unchanged
Rust diff empty; HEAD = B_WORK
```

前回の例は265行、今回の最終の例は364行で、追加99行である。既存の本番の形式化は import の一行だけを追加した。(b)・(c) の期待の変更は8.1のとおり取りまとめの続きの指示による。新しい `requestedQueries` が `query = none` の証明書を列挙しない処理は診断だけに使い、実入口の義務を減らさない。反モデルの guard は、問い合わせが無い場合にも false になり、成功扱いしない。

途中の F03・F04 は、診断用の (c) の反モデルを計算する途中で Lean の400万 heartbeats の上限に達した。その guard 一件の上限を1200万にした既定 build（B1）も、同じ診断で失敗した。これらを実入口の unknown と混同しない。

保存した同じ問い合わせに観測を適用する切り分けでは、`cbv` での評価は長くなる一方、カーネルの定義簡約での評価（F17）は終了0・1秒だった。実入口からの再生成を含む場合は、その定義に非計算的な表の構成があるため、カーネルの簡約だけでは完了しなかった（F18）。そこで、問い合わせのデータを従来どおり `cbv` で再生成し、そのデータに対する観測の評価だけをカーネルで行う二段階にした。F19 は同じ実入力で終了0・10秒だった。

最終のソースの `checked_model%` はこの二段階を使う。`model_stage_eq` は元の `hasLengthCountermodel` と同じ条件であることを `rfl` で示す。問い合わせの前提を落としたり、観測の評価の失敗を true にしたりしていない。診断の heartbeats の上限は元の400万へ戻した。実入口の `proofSteps = 1000`、`cbv.maxSteps`、`-M 12288` と型付けの規則も変えていない。大きな具体値を追加せず、観測の List は空か一要素、整数は0・1・9だけである。最終のソースには、切り分けの途中で試した算術の補助の定理や、保存した問い合わせをリテラルとして置いた試験用の写しを含めていない。

最初の既定 build は、診断の上限を変更する際の相対パスを誤り、変更前に起動してしまったため中断した。変更を適用して起動し直した最終 build を成否の根拠にする。中断した呼出しは成功として数えない。

新しいソースと文書の UTF-8・行末・絶対パス・相対リンク、控えとの一致を確認する。全比較・Rust の検査・gen_skill は引き続き未実施で、本単位の範囲外である。

### 8.7 控えと記録

控えは第4版（局所束縛版と診断）、第5版（診断の上限の試行）、第6版（最終の二段階の診断と import）を追加した。第6版と最終の formal の差分の一致を確認した。既存の tracked の差分に、新しい例の `--no-index` の差分を続ける方式は第7節と同じである。

必要な入力は例のモジュールと8.2、問い合わせの全文は followup-queries.txt、結果は本節へ保存した。大きな生の記録は大きさと SHA-256 を残す。

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| `R40-L.01c-F01.log` | 1,767 | `edbd8848e6c729e3a96bf8880d45e8cd708decce617be1daaaf0e2399c2b0b16` |
| `R40-L.01c-F02.log` | 9,417 | `d89587251e18b171ea4e050ffcae90e659c22732346d4e744ab00b28cd4aa817` |
| `R40-L.01c-F03.log` | 9,937 | `3021bb953814474aef495826ff235cc819719635aabc56538ad91b683e798847` |
| `R40-L.01c-F04.log` | 2,067 | `a1f21e8e3c8df7cfe7d686c0fb8acb622a40a357d29d5022cf8b054dff9e969b` |
| `R40-L.01c-F17.log` | 88 | `082bfc495806f69a8508d820ce42fba090c1ea5332006055496a82f5856042df` |
| `R40-L.01c-F18.log` | 493 | `1160a2ea81986b7c77ecb3b9fa281e487f65196ce275b1ee4f889de05634b734` |
| `R40-L.01c-F19.log` | 75 | `c88422d16f671c7f7466839d6347eab38b5cbbd678a1e95f6461c7acc1467d1a` |
| `R40-L.01c-followup-build-interrupted.log` | 229,486 | `50efb3d639b3f26a09a6cddf6776cf4542da2a077c3e0196cd99c4e67b506487` |
| `R40-L.01c-followup-build-01.log` | 233,993 | `bf7b1134db113b87227475e867b205524cde7c1c4e86fe4727ac7ec9c791b4c5` |
| `R40-L.01c-followup-build-01-measurement.json` | 152 | `83bc8b4c0f9cb4551933ba72230a21fb5d62767e0097dbabdec25581bbf522ae` |
| `R40-L.01c-followup-build.log` | 233,203 | `effe111bbaec38d0427676e1d3403f2d0d75b512541b8e4eadcc949d67fa17de` |
| `R40-L.01c-followup-build-measurement.json` | 152 | `bbb3beddebfb4006af0cfa0ee1b1e8a1099c8a41be9b4feea040be526b44c035` |
| `R40-L.01c-followup-axioms.log` | 3,958 | `db2469350ef143d0c36023b7ab73bfadc36b62216a6286b79f48fe6882b4c3c5` |
| 最終の控え 第6版 | 19,082 | `9294e9b77910ae16233a44f880902048616f5ba2563897db2ecf54f2d1d45d47` |
| followup-queries.txt | 7,870 | `8061d1fe84a6f4e3b659e9d75ed7173cd53fba5478cca7a48ec71b2316e8482c` |

今回の指示による調査と既定 import への登録は済みである。(b)・(c) の本来の受理は未完であり、案A・案Bは未実装のまま取りまとめへ渡す。


