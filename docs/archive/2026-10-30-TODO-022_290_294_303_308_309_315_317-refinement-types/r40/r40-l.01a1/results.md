# R40-L.01a1 の実装の結果

2026-11-19。B_WORK と確認した HEAD は `ff864d7e8218bb3af8cfa3bd843a015be3412b41` である。`<repo>` は依頼された作業木、`<shared>` は取りまとめが指定した `work/m014/r40-lean` の保存先、`<main-repo>` は取りまとめのリポジトリを表す。`L/` は `<repo>/formal/Benitoite/Release/Refinement/` である。

## 1. 変更したファイルと範囲

| ファイル | 変更 |
|---|---|
| `L/StandardSafeContracts.lean` | `checkInteger`・`checkLength`・`checkIndex` の三つの依存列、各 `*_wf` と `*_annotation` の六定理を追加した。追加110行、削除0行 |
| [axioms.lean](axioms.lean)（新規） | 新しい定義・形成定理9件と、合成表・主な定理・実入口の既存の定理13件を監査する |
| 本書（新規） | 完了条件、検査、公理と言明、控えと引き継ぎの記録 |

`Result` の成功型に、既存の `checkedIntegerType`・`checkedLengthType`・`checkedIndexType` をそのまま置いた。失敗型は `Benitoite.Range.RangeError`・`LengthError`・`IndexError` である。入力の名前と順、Integer と List の入力型、空の効果を保つ。型引数に自由な値変数がある場合も束縛数を誤らないように、List の要素型は引数と結果の位置に応じて `shiftV` する。

`checkInteger_wf` は型変数のない依存列、残る二本の `*_wf` は任意の `a.WF 0 nt 0` に対する形成を示す。`*_annotation` は実際の多相署名に対応し、整数版は型文脈が空、List を使う二本は `[TypeCtx.valueParam]` と `.tvar 0` である。

注釈の証明は任意の `P` と既存の `Names` を取り、Checked 型・Result・対応するエラー型の `DataArity` と、観測する Checked 構成子の正確な欄の宣言を前提とする。これらは形成を導くために照合する宣言表の条件であり、実行時の値や成功を仮定する条件ではない。`Term.HasData.var` と `FieldRef.Declared` の証人で、各欄の位置・型・sort を検査する。新しい公理や `CoreAssumptions` の欄は加えていない。

公開表・本体・既存の `InternalContracts.all` は変更していない。したがって、この単位の形成の証明を、公開の `Range.check*` が新しい契約を使う証拠として扱わない。

## 2. 完了条件と検査

| 完了条件 | 結果 | 根拠 |
|---|---|---|
| 三つの依存列の `Tel.WF` | 済み | C1 の最終個別検査で終了0。`checkInteger_wf`・`checkLength_wf`・`checkIndex_wf` |
| 三つの依存列の `Ty.Annotation` | 済み | C1 の最終個別検査で終了0。`checkInteger_annotation`・`checkLength_annotation`・`checkIndex_annotation` |
| 既定 `lake build`、work | 済み | B1 は `Build completed successfully (2546 jobs).`、W-L は `selected checks passed`。各終了0 |
| A-L | 済み | 全体ビルドの後に実行し終了0。22件とも許可された三公理の範囲 |
| 既存の言明と信頼条件の維持 | 済み | 第4節の差分の監査と第3節の A-L |
| 四条件の参照先・合成表・本体接続・実入口 | 未実施。この単位では対象外 | units-lean.md の当該節どおり .01a2〜.01c に残す |

全ての Lean の起動は指定された同じロックのラッパーを通す。C1 のコマンドは `formal/` で実行した。

```sh
rtk proxy env LAKE_LOCK_DIR=<shared>/locks \
  <main-repo>/private/tools/lean/lake-locked.sh codex \
  env lean -M 12288 Benitoite/Release/Refinement/StandardSafeContracts.lean
```

C1 の最終実行は終了0。出力:

```text
Benitoite.Release.Refinement.InternalContracts.all (n : Names) (a b : Ty) (e : Eff) : List (String × Tel)
fun n => all n (Ty.tvar 0) (Ty.tvar 1) Eff.empty : Names → List (String × Tel)
[lake-locked] wait=0s run=0s rc=0
```

最初の実装途中の個別検査は終了1だった。二つの `*_wf` の最後で、`Ty.wf_shiftV` の結論の `a.shiftV` を `a` へ戻す書き換えが足りなかった。`simpa [Ty.shiftV_of_wf_zero ha]` で同じ形成の結論を示し直した。次の個別検査は終了0だったが整数版の不要な `Measure.input`・`Measure.output` に警告があり、これを除いた後が上の最終実行である。最終のソースに対する警告は無い。

work の自動選択の確認:

```sh
rtk proxy scripts/check.sh --level work \
  --base ff864d7e8218bb3af8cfa3bd843a015be3412b41 --dry-run
```

終了0。出力の該当行:

```text
== plan: level work against ff864d7e8218bb3af8cfa3bd843a015be3412b41 (2 changed file(s))
   [formal_build] because of formal/Benitoite/Release/Refinement/StandardSafeContracts.lean (estimate: several min (cache dependent))
      command: (cd formal && lake build); reject declarations using sorry
```

W-L はこの自動選択の `formal_build` を一度実行した。`check.sh` 本体を変えず、作業用の PATH にだけ `lake` の包みを置いた。包みは本来の PATH に戻してから、指定のロック経由で本物の `lake build` を呼ぶ。`/usr/bin/time -l` と補助の `getrusage` による計測もこの位置に置く。検査の対象と既定のターゲットは変えていない。

```sh
R40_ORIGINAL_PATH="$PATH" PATH="<shared>/r40-l.01a1-bin:$PATH" \
  rtk proxy scripts/check.sh --level work \
  --base ff864d7e8218bb3af8cfa3bd843a015be3412b41
```

計測の包みの台本を、絶対パスだけを置き換えて残す。PATH 上の `lake` はこの台本へ引数をそのまま渡すだけである。`/usr/bin/time -l` の終了状態と `lake-locked` が記録する lake 自身の終了状態を区別する。

```python
import json, os, re, resource, subprocess, sys, time
from pathlib import Path
root = Path('<shared>')
env = dict(os.environ)
env['PATH'] = env['R40_ORIGINAL_PATH']
env['LAKE_LOCK_DIR'] = str(root / 'locks')
log = root / 'R40-L.01a1-build-01.log'
started = time.perf_counter()
with log.open('w') as stream:
    measurement_exit = subprocess.call([
        '/usr/bin/time', '-l',
        '<main-repo>/private/tools/lean/lake-locked.sh',
        'codex', *sys.argv[1:]
    ], env=env, stdout=stream, stderr=subprocess.STDOUT)
elapsed = time.perf_counter() - started
content = log.read_text()
print(content, end='')
markers = re.findall(r'\[lake-locked\] wait=(\d+)s run=(\d+)s rc=(\d+)', content)
if not markers:
    print('lake-locked の終了記録が無い')
    sys.exit(2)
wait, run, lake_exit = map(int, markers[-1])
record = {
    'lake_exit': lake_exit, 'time_wrapper_exit': measurement_exit,
    'elapsed_seconds': round(elapsed, 3),
    'lock_wait_seconds': wait, 'lock_run_seconds': run,
    'maxrss_bytes': resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss,
    'rss_source': 'getrusage(RUSAGE_CHILDREN).ru_maxrss', 'platform': sys.platform
}
(root / 'R40-L.01a1-build-01-measurement.json').write_text(json.dumps(record, indent=2) + '\n')
print(json.dumps(record, ensure_ascii=False))
sys.exit(lake_exit)
```

## 3. build の計測と A-L

B1 は W-L 内で一度実行した既定の全体ビルドである。開始時の生成物を使う増分ビルドであり、生成物を消した全体の作り直しではない。全ての既定ターゲットが成功し、ビルドの再実行はしていない。

| 項目 | 結果 |
|---|---|
| lake 自身の終了 | 0 |
| W-L（`formal_build` と sorry の拒否）の終了 | 0 |
| 外側の所要（time の real） | 1,030.91秒（17分10.91秒） |
| Python の外側の計時 | 1,030.917秒 |
| ロック待ち | 0秒 |
| 最大常駐量 | 7,245,217,792バイト（6.748 GiB） |
| `/usr/bin/time -l` 自身の終了 | 1。下記の sandbox の計測の制約 |

B1 の最後の出力:

```text
✔ [2544/2546] Built Benitoite.Release.Refinement.Surface.OperatorInferenceExamples (164s)
✔ [2545/2546] Built Benitoite (2.0s)
Build completed successfully (2546 jobs).
[lake-locked] wait=0s run=1031s rc=0
     1030.91 real      4549.27 user       329.12 sys
time: sysctl kern.clockrate: Operation not permitted
```

W-L の終了の出力:

```text
== formal_build
selected checks passed
```

この sandbox では、前単位と同じく `/usr/bin/time -l` の `sysctl kern.clockrate` が拒否された。最大常駐量を time 自身から取得できなかったため、前節の台本で `resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss` を取得した。最大常駐量は子プロセスから得た最大値であり、並行する全プロセスの常駐量の合計ではない。計測の制約を lake の失敗として数えていない。台本は lake の成功を推定せず、ロックのラッパーが明示する終了状態を返す。

A-L は `formal/` で次を実行した。終了0。

```sh
rtk proxy env LAKE_LOCK_DIR=<shared>/locks \
  <main-repo>/private/tools/lean/lake-locked.sh codex \
  env lean -M 12288 \
  ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.01a1/axioms.lean
```

全22件の出力:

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
[lake-locked] wait=0s run=0s rc=0

```

監査する名前の一覧と出力の名前・順を照合し、22件全ての公理の集合が `propext`・`Classical.choice`・`Quot.sound` の部分集合であることを確認した。

```text
axiom audit: 22/22, only propext, Classical.choice, Quot.sound
```


## 4. 公理・言明・弱化の差分の監査

B_WORK のファイルと比較し、新しい110行のブロックを除いた `StandardSafeContracts.lean` がバイト単位で同じであることを確認した。既存の定義・定理・例の変更と削除は無い。主な定理と型付け、適格性、許容条件の定義のファイルも基準版とバイト単位で同じである。監査の出力:

```text
existing StandardSafeContracts source: byte-identical after removing the added block
new contracts: 3; Tel.WF theorems: 3; Ty.Annotation theorems: 3
added Lean source: no sorry, axiom, unsafe
typing, main statements/theorems/effects, adequate, admissible: byte-identical to B_WORK
```

比較したファイルは `Typing.lean`・`MainStatements.lean`・`MainTheorems.lean`・`MainEffects.lean`・`Adequate.lean`・`Admissible.lean` である。今回の差分が一ファイルの追加だけであることも照合する。新しい `*_annotation` の宣言表の前提を、主な言明へ追加していない。既存の篩の層・述語・エラーの枝・義務を消す変更は無い。

共通指示10の確認:

```sh
git diff ff864d7e8218bb3af8cfa3bd843a015be3412b41 \
  -- crates/benitoite/src crates/benitoite/examples | \
  rg -n '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、末尾の `rg` は終了1（該当なし）。Rust の差分自体が無いため、事実や義務を落とす追加行は無い。`git diff --check B_WORK` は終了0である。

## 5. テストの作成時の関門と検査の範囲

`test-audit` の四つの問いを、その文のまま記す。今回はテストを追加・変更していない。形成の定理は後続の本体の型付けから使う契約であり、実入口の局所例を今回の済みの範囲には含めない。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   新しいテストは無く、対象外。今回示すのは三つの依存列の形成であり、六つの定理を Lean のカーネルで検査する。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   新しいテストは無く、対象外。形成に反する変数の位置・欄の型・sort の変更は、対応する形成証明の検査を失敗させる。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   テストの追加は無い。参照先の切り替えと実入口の受理・拒否は、既に割り当てられた .01b・.01c に残す。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。新しい三つの契約と六つの形成定理以外に、検査のためだけのインターフェイスは加えていない。W-L の計測の包みはリポジトリ外の作業用である。

Rust・標準のソース・同梱 Skill は変更しておらず、Cargo の完全名の存在と成功の確認、`gen_skill`、ソケットの試験は未実施であり、本単位では対象外である。全比較 `scripts/check-formal.sh` は依頼どおり未実施で、R50 の F-CONN に残す。大きな具体値を評価する `decide` は追加していない。

## 6. 計画との差と申し送り

前単位 R40-L.00 の結果と末尾の取りまとめの判断、R40-L.03a の結果を先に読んだ。依頼の写しと units-lean.md の当該節に内容の食い違いは無い。`private/AGENTS.md` はこの作業木に存在しなかった。

補足の「formal/.lake がまだ無い」と現物には差があり、開始時点で既に約6.0 GB の生成物があった。これを消さずに使った。ソースの変更範囲は計画内である。追加の追随は無い。git の書き込み操作は行っていない。

形成の定理だけを、Lean の四条件や P1 全体の完了として扱わない。この単位だけでは Rust の単位を起動しない。.01a2 で本体の型付け、.01b で公開の参照先の切り替え、.01c で実入口の受理・拒否をそろえる必要がある。

指定どおり `git diff B_WORK -- formal` を区切りごとに保存した。第1版はソースを完成した後、第2版は build と A-L を終えた後である。二つの patch は同じ内容である。控えは指定された checkpoints の `R40-L.01a1-01.patch` と `R40-L.01a1-02.patch` に置いた。

大きな生の build の記録から、必要な出力と計測の台本を本書へ写した。控えと生の記録の大きさ・SHA-256:

| 記録 | バイト数 | SHA-256 |
|---|---:|---|

| 控え 第1版 | 7,012 | `148b271035290cd547010090c7a1442e9e843c9a9f8b02f3d495dabdba5a4afe` |
| 控え 第2版 | 7,012 | `148b271035290cd547010090c7a1442e9e843c9a9f8b02f3d495dabdba5a4afe` |
| B1 | 259,396 | `38591ee2d9be5a80878f303fab6a5df97f85799779e93e31544d775026ae69e1` |
| W-L | 438 | `4c5a1c3eea02df7847c1322aaf42448ab7f20dd880f84ac2014df28243f08369` |
| B1 の計測 | 242 | `ae4e34777275c47c91909357ee051a32e44dd133d24dc0fd4cb7c92e4f91bfb1` |
| A-L | 2,547 | `dc92d10a05e133788db0d3189e00535ef2312acef9492157efeae6d635e43cc8` |

最終の文書と公理監査ファイルの UTF-8、末尾改行、行末空白、相対リンク、絶対パスを含めないことを確認した。`git diff --check ff864d7e8218bb3af8cfa3bd843a015be3412b41` は終了0だった。共通指示10の原文の `grep -E` を使うコマンドも実行し、終了1・出力0行（該当なし）を確認した。コミットと取り込みは取りまとめへ委ねる。

最終の文書の検査の出力:

```text
axioms.lean: UTF-8, final newline, whitespace, paths OK
results.md: UTF-8, final newline, whitespace, paths OK
relative link targets: 1 OK
unit files: axioms.lean, results.md
formal diff files: StandardSafeContracts.lean only
checkpoint-01 = checkpoint-02 = final formal diff
HEAD = B_WORK
```
