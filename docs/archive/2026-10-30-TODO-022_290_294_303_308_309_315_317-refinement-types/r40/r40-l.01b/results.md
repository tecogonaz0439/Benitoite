# R40-L.01b の実装の結果

2026-11-19。基準 B_WORK は `aafcdb9682fedb57447bc51f3f38f64231eae94f` である。`<repo>` は指定された作業木、`<shared>` は指定された控え・ロックの保存先、`<main-repo>` は取りまとめのリポジトリを表す。`L/` は `<repo>/formal/Benitoite/Release/Refinement/` である。

## 1. 開始時の公開名と本体の対応

前単位 R40-L.01a1・.01a2 の results.md を先に読んだ。.01a2 の三本の本体は `Refinement.check` を使い、その `Row.BodyTyped` は `Checks.Environment` に対する一般の定理である。本単位では実際の表からその環境を構成する。

開始時の対応は次のとおりであった。射影の公開名はすでに精密側を指し、検査関数の三本は通常側の本体を指していた。

| 公開名 | 開始時の合成表の鍵 | 行・参照先 |
|---|---|---|
| `Range.checkInteger` | `Range.checkInteger` | b016、`StandardOrdinaryCoreProgram.program.defs` |
| `Range.checkLength` | `Range.checkLength` | b020、同上 |
| `Range.checkIndex` | `Range.checkIndex` | b025、同上 |
| `Range.minimum` | `%Range.minimum.refined` | b092、精密な射影 |
| `Range.maximum` | `%Range.maximum.refined` | b093、精密な射影 |
| `Range.value` | `%Range.value.refined` | b094、精密な射影 |
| `Range.lengthMinimum` | `%Range.lengthMinimum.refined` | b095、精密な射影 |
| `Range.lengthMaximum` | `%Range.lengthMaximum.refined` | b096、精密な射影 |
| `Range.checkedLength` | `%Range.checkedLength.refined` | b097、精密な射影 |
| `Range.lengthValues` | `%Range.lengthValues.refined` | b098、精密な射影 |
| `Range.indexValue` | `%Range.indexValue.refined` | b099、精密な射影 |
| `Range.indexValues` | `%Range.indexValues.refined` | b100、精密な射影 |
| `Range.get` | `Internal.CheckedIndex.get` | b087、安全な入口 |
| `Range.getFrom` | `Internal.sameLengthGet` | b088、安全な入口 |

通常側の射影も別の鍵で残っていた。たとえば b017 は `%Range.minimum.ordinary` であり、公開の `Range.minimum` の対応は `PublicNames.safeEntries` の精密側である。三つの検査関数は衝突18名に含まれず、公開名と鍵が一致する。b016・b020・b025 の `refined = false` は名前の写像の選択であり、結果の型に篩があるかどうかの判定ではない。

## 2. 変更したファイルと接続

| ファイル | 変更 |
|---|---|
| `L/StandardModelDeclarations.lean` | b016・b020・b025 の元定義を、それぞれ `Checks.Kind.row .integer`・`.length`・`.index` の定義へ切り替えた。鍵と行番号は保つ |
| `L/PublicNames.lean` | 三つの公開名の `checkEntries` と、実際の合成表の lookup を新しい本体へ結ぶ `check_lookup`・`checkEntries_lookup` を追加した |
| `L/StandardModelSafeBodies.lean` | 実際の表から `Checks.Environment` を構成する `StandardSafe.Composed.checks_environment` と、その環境で三本を型付けする `checks_row_typed` を追加した |
| `L/StandardModelProgram.lean` | 三行の型付けを `checks_row_typed` へ接続した |
| `L/StandardModelWellFormed.lean` | 三行の深さの条件を新しい本体へ接続した。私有補助の展開後に現れる Checked 系の型も、同じ条件で検査する |
| `L/SurfaceCheckedMainExamples.lean`（計画外の追随） | 公開の検査関数を呼んで結果を捨てる既存の例について、宣言の結果と推論の期待を篩付きの成功型へ更新した |
| [axioms.lean](axioms.lean) | 実際の三つの lookup の依存列を `example … := rfl` で確認し、新しい接続と既存の主な定理の公理依存を監査する |
| 本書 | 変更・検査・監査・申し送りの記録 |

`PublicNames.safeEntries` は `InternalContracts.all` の19行との対応を持つため、その行数と既存の定理を保ち、検査関数の三行を `checkEntries` に置いた。`checkEntries_lookup` は各行の公開名・鍵・本体の対応を示す。`check_lookup` は任意の外部宣言と三種類全てを量化し、場合分けした後の `rfl` で実際の `program.defs` を確認する。

型付け環境の通常の部分には `StandardModel.core_context_of` を用いる。`List.length` は、既存の接続が精密な結果の篩だけを部分型規則で忘れた通常の関数型として供給する。`Refinement.check` は、`RowLookup.sig .p392` が返す実際の署名を `[Kind.carrier, Kind.success]` で具体化し、型引数の許容・kind・形成・注釈を `V_Prim` の全前提として示す。検査の成功を環境の仮定に加えていない。

短い名前の `Result` と Range の結果に使う `Benitoite.Result.Result` は区別したままである。短い名前の Result の arity・二つの構成子・網羅性も、同じ合成プログラムの宣言から導く。`BodyEnv`・`RowEnv`・`Checks.Environment` の欄を増やしていない。

## 3. 完了条件と検査

| 完了条件 | 状態 | 根拠 |
|---|---|---|
| (1) 本体・公開名の参照先の切り替え | 済み | C0-D・C0-P、B2・A-L が終了0。b016・b020・b025、`PublicNames.checkEntries` |
| (2) 実際の表の確認 | 済み | C0-P と B2 が `check_lookup` を検査。A-L 終了0で三つの `example … := rfl` も検査 |
| (3) 合成表の応答・全本体の証明への接続、既定 build | 済み | C1〜C4 が終了0。B2 は `Build completed successfully (2546 jobs).`、lake の終了0 |
| A-L | 済み | 終了0。三つの lookup の例、36件の宣言の公理依存を確認 |
| (4) 実入口の受理・拒否 | 未実施。本単位の対象外 | R40-L.01c に残す |

全ての lake は、同じロックのラッパーで実行した。以下のコマンドは `formal/` からの実行である。個別の検査では `-M 12288` を指定した。依存する後続ファイルを検査するために `-o .lake/build/lib/lean/Benitoite/Release/Refinement/<module>.olean` を付けた。この出力だけで全体 build の成功とはせず、最後に既定 build を実行した。

```sh
rtk proxy env LAKE_LOCK_DIR=<shared>/locks \
  <main-repo>/private/tools/lean/lake-locked.sh codex \
  env lean -M 12288 \
  -o .lake/build/lib/lean/Benitoite/Release/Refinement/<module>.olean \
  Benitoite/Release/Refinement/<module>.lean
```

| 個別の検査 | モジュール | 最終の出力 |
|---|---|---|
| C0-D | `StandardModelDeclarations` | `[lake-locked] wait=0s run=49s rc=0` |
| C0-P | `PublicNames` | `[lake-locked] wait=0s run=1s rc=0` |
| C1 | `StandardModelSafeBodies` | `[lake-locked] wait=0s run=19s rc=0` |
| C2 | `StandardModelWellFormed` | `[lake-locked] wait=0s run=7s rc=0` |
| C3 | `StandardModelProgram` | `[lake-locked] wait=0s run=2s rc=0` |
| C4 | `SurfaceCheckedMainExamples` | `[lake-locked] wait=0s run=27s rc=0`。この検査は `-o` なし |

C2 の最初の実行は終了1だった。私有補助の展開後に再び現れる `Kind.success`・`Kind.error` が深さの条件の簡約に残ったため、簡約する定義へ加えた。言明や深さの条件は変えていない。環境の証明も先に小さな作業用ファイルで検査した。最終のソースに未解決の証明は無い。C4 の前の全体 build では、更新した結果型を展開する処理が足りず、既存例の値引数の具体化三件と支持の証明一件が失敗した。新しい結果型とその閉じた述語を展開して同じ結論を示し直し、C4 は終了0だった。期待は先行単位の `Kind.result`・`checkedIntegerType` から定めたもので、実装の出力を写していない。結果型を Unit に変える既存の拒否例も維持する。

## 4. 公理・言明・弱化の監査

B_WORK の同じファイルとバイト単位で照合した。

```text
main statements, typing, assumptions, logic, certificate checker: byte-identical to B_WORK
existing named theorem statements in changed files: 160 unchanged
added Lean source: no sorry, axiom, unsafe
changed formal files: 6
Rust source/examples diff: empty
```

主な定義の照合の対象は `Typing`・`MainStatements`・`MainTheorems`・`MainEffects`・`Adequate`・`Admissible`・`Logic`・`BuiltinSchema`・`BuiltinLogic`・`CertificateKernel` である。変更した六ファイルに元からある名前付き定理160件について、宣言名から `:=` までが変わっていないことも機械的に照合した。

三つの本体は .01a2 のものをそのまま指す。本体の比較・長さ・構成子・篩の検査、検査の失敗の腕を削っていない。`Checks.Environment` を外部に仮定させるだけの形にせず、実際の表から構成している。

共通指示10のコマンド:

```sh
git diff aafcdb9682fedb57447bc51f3f38f64231eae94f \
  -- crates/benitoite/src crates/benitoite/examples | \
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、末尾の grep は終了1（該当なし）。Rust の差分自体が無いため、事実や義務を落とす追加行は無い。

## 5. テストの作成時の関門

`test-audit` の四つの問いを、その文のまま記す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   実際の `program.defs` が、成功型に Checked 系の篩を持つ三つの依存列を返す契約を確かめる。一般の環境に対する .01a2 の証明だけでは、この参照先は保証されない。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   b016・b020・b025 のいずれかを通常側の元定義へ戻した場合、公開名の lookup と依存列の同一性が成立しなくなる。鍵と公開名の取り違えは `checkEntries_lookup` が検出する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   従来の本体の型付けは、通常側の元定義を正しく型付けするだけでも通る。今回の確認は、契約と公開の表の接続という別の義務を検査する。三種類を一つの一般の lookup 定理へまとめ、監査ファイルでは依頼された三つの具体の依存列を示す。プログラムの受理の例は追加せず、実入口の対照例は .01c に残す。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。検査するのは実際の合成表であり、試験用の標準表や切り替えフラグを加えていない。`checks_environment` は全本体の型付け証明が使う接続である。

## 6. 計画との差と申し送り

依頼の写しと units-lean.md の当該節に内容の食い違いは無い。作業末の検査は補足を優先し、`scripts/check.sh` と全比較 `scripts/check-formal.sh` を実行しない。Rust と標準のソースを変更していないので、Cargo の完全名の存在・成功の確認、`gen_skill`、標準の文書の例も未実施で、本単位では対象外である。

補足の「formal/.lake がまだ無い」と現物には差があり、開始時点で約6.0 GB の生成物があった。これを消さず、既定 build で使った。作業木に `private/AGENTS.md` は無いため、取りまとめのリポジトリの運用指示を読んだ。git の書き込み操作は行っていない。

Lean の五ファイルは計画の範囲内である。計画外の追随は `SurfaceCheckedMainExamples.lean` の一ファイルであり、補足で許された「例の期待の精密な形への更新」に当たる。旧例の標準関数の宣言と推論の期待が篩の無い結果型を持っていたため、実際の表の変更に合わせた。例の目的（標準関数を呼び、結果を捨てる実入口の証人）と既存の定理の言明を保つ。既存の主な言明・公理・信頼条件・定理の結論を変えていない。四条件の (4) は .01c の対象であり、本単位だけで群 L の四条件又は P1 全体がそろったとは報告しない。

## 7. 既定 build の結果と計測

B1・B2 とも、既定のターゲットを選ぶ次の呼出しを使った。

```sh
env LAKE_LOCK_DIR=<shared>/locks /usr/bin/time -l \
  <main-repo>/private/tools/lean/lake-locked.sh codex build
```

B1 は途中の既存例の四つの証明の失敗を含む。最終の失敗対象の一覧は `SurfaceCheckedMainExamples` であり、これに依存する最上位の `Benitoite` は完了しなかった。C4 でその例の個別検査を通した後、最終のソースに対する B2 を実行した。B2 の開始から後に Lean のソースは変えていない。

| 項目 | B1 | B2（最終） |
|---|---:|---:|
| lake 自身の終了 | 1 | 0 |
| time の外側の所要（秒） | 886.687 | 30.587 |
| ロック待ち（秒） | 0 | 0 |
| ロック内の所要（秒） | 887 | 30 |
| 最大常駐量（バイト） | 7,159,087,104 | 3,247,177,728 |
| time 自身の終了 | 1 | 1 |

B2 の最後の出力:

```text
✔ [2544/2546] Built Benitoite.Release.Refinement.Surface.PredicateMainExamples (10s)
✔ [2545/2546] Built Benitoite (1.9s)
Build completed successfully (2546 jobs).
[lake-locked] wait=0s run=30s rc=0
       30.58 real        67.97 user         6.94 sys
time: sysctl kern.clockrate: Operation not permitted
```

`/usr/bin/time -l` の `sysctl kern.clockrate` が sandbox に拒否されたため、time 自身の終了は1である。lake の成否はロックのラッパーが明示する `rc` から取得し、計測の失敗と分けた。最大常駐量は `resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss` で補った子プロセスの最大値であり、並行する全プロセスの常駐量の合計ではない。B2 の最大常駐量は約3.024 GiB である。ネットワークの既知の失敗を起動・分類したものではない。

計測の台本（B2。B1 は記録名の末尾だけが `01`）:

```python
import json, os, re, resource, subprocess, time
from pathlib import Path
root = Path('<shared>')
log = root / 'R40-L.01b-build-02.log'
env = dict(os.environ)
env['LAKE_LOCK_DIR'] = str(root / 'locks')
started = time.perf_counter()
with log.open('w') as out:
    measurement_exit = subprocess.call([
        '/usr/bin/time', '-l',
        '<main-repo>/private/tools/lean/lake-locked.sh', 'codex', 'build'
    ], env=env, stdout=out, stderr=subprocess.STDOUT)
content = log.read_text()
markers = re.findall(r'\[lake-locked\] wait=(\d+)s run=(\d+)s rc=(\d+)', content)
record = {
    'time_wrapper_exit': measurement_exit,
    'elapsed_seconds': round(time.perf_counter() - started, 3),
    'maxrss_bytes': resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss,
    'platform': os.sys.platform
}
if markers:
    wait, run, lake_exit = map(int, markers[-1])
    record.update(lock_wait_seconds=wait, lock_run_seconds=run, lake_exit=lake_exit)
(root / 'R40-L.01b-build-02-measurement.json').write_text(json.dumps(record, indent=2) + '\n')
print('\n'.join(content.splitlines()[-18:]))
print(json.dumps(record))
raise SystemExit(record.get('lake_exit', 2))

```

## 8. A-L の結果

`formal/` で次を実行し、終了0だった。

```sh
rtk proxy env LAKE_LOCK_DIR=<shared>/locks \
  <main-repo>/private/tools/lean/lake-locked.sh codex \
  env lean -M 12288 \
  ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.01b/axioms.lean
```

三つの例は、実際の公開の `program.defs` の結果から `Def.tel` を取り、先行単位の `checkInteger`・`checkLength`・`checkIndex` と `rfl` で一致させる。A-L の全出力:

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
[lake-locked] wait=0s run=1s rc=0

```

監査ファイルの36個の名前と出力の名前・順を照合し、各公理の集合を機械的に確認した。

```text
axiom audit: 36/36, only propext, Classical.choice, Quot.sound
lookup examples: 3/3, rfl; A-L exit: 0
```

## 9. 控えと最終の確認

控えは指定された checkpoints に `R40-L.01b-01.patch`〜`R40-L.01b-05.patch` として置いた。`git diff B_WORK -- formal` の生の差分である。第1版は五ファイルの切り替え後、第2版は個別検査を通した後、第3版は既存例の期待型を更新した後、第4版はその証明の追随後、第5版は全ての検査を終えた後である。第4版と第5版は一致する。

Lean の差分は六ファイル、追加185行・削除18行である。生成物を除く新規ファイルは本書と axioms.lean である。生の記録は大きさと SHA-256 を残し、必要な入力・出力・計測の台本を本書と axioms.lean へ写した。

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| B1 | 260,966 | `0902cc900fa55719d99c70d987e4e7f91285be428c0786d50b1b077d65a3bbd0` |
| B1 の計測 | 184 | `73ebb468cee8fdf4318aecfa52ec9c2c829f2c350d5894f959424b7d3bd91f85` |
| B2 | 230,232 | `45b890a8fcc03addc57e393d13b122d7b6e195d73bd5db77ba64f194f884c538` |
| B2 の計測 | 182 | `4254e3e493752a29fd5ab2834fe65b4e1d7409077820b1b1bc0e3afe07115bdb` |
| C1 | 35 | `ef7afdcaa6efb7c08e2885cd4548c20293ec94c8d647d7368df3083cfcbef1e9` |
| C2（最終） | 34 | `676c2e34f9bb60023634c56c64700549e617fe86513a11645ceb2dfa37776734` |
| C3 | 34 | `7b1795354930b81177d48042b31b1a749037910d5836f282ded1eb0a23af0d91` |
| C4 | 352 | `b8c6e2f4ff45a6dec42c7a8b5bf6e489c4cd7cd48c9fd745734b86e7948fc3cc` |
| A-L | 3,958 | `db2469350ef143d0c36023b7ab73bfadc36b62216a6286b79f48fe6882b4c3c5` |
| 控え 第4版 | 25,150 | `fdcaa6a641d17b6bace8d185060547715310852d805c3913f5218e120e78e6dc` |
| 控え 第5版 | 25,150 | `fdcaa6a641d17b6bace8d185060547715310852d805c3913f5218e120e78e6dc` |

最終のソースに対する既定 build と A-L は済みである。コミットと取り込みは取りまとめへ委ねる。本単位の三条件の完了を、未実施の .01c の実入口の受理・拒否と混同しない。

最終の文書と控えの照合の出力:

```text
results.md: UTF-8, final newline, whitespace, absolute paths OK
axioms.lean: UTF-8, final newline, whitespace, absolute paths OK
relative link targets and completion status: OK
formal diff: 6 files; Rust diff: empty; HEAD = B_WORK
checkpoint-04 = checkpoint-05 = final formal diff
final build: success; no error, declaration using sorry, or sorryAx
```

`git diff --check B_WORK` も終了0だった。
