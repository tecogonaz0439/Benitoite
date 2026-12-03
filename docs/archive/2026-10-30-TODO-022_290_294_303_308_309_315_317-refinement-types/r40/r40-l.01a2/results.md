# R40-L.01a2 の実装の結果

2026-11-19。B_WORK と作業末の HEAD は `9594917bd69d0954465d2e6f352bb8090831bd63` である。`<repo>` は指定された作業木、`<shared>` は指定された控え・ロックの保存先、`<main-repo>` は取りまとめのリポジトリを表す。`L/` は `<repo>/formal/Benitoite/Release/Refinement/` である。

## 1. 結果と変更したファイル

**続きの指示の案2を採用し、三本の本体と Row.BodyTyped、閉じた検査の成功の補題を実装した。** 検査器・公理・主な言明を変更していない。既定 build と A-L の最終結果は第5節に記す。最初の停止時の結果は現在の実装の結果へ更新した。

| 変更したファイル | 内容 |
|---|---|
| `L/StandardSafeBodies.lean` | `StandardSafe.Checks` の三本の本体、共通の包み直し、宣言と組込みの型付けの環境、三本の `Row.BodyTyped`、三本の閉じた評価の補題を追加した。追加560行、削除0行 |
| [axioms.lean](axioms.lean) | 案1の局所確認、案2の成功・拒否、実際の署名と型引数の許容の確認、実際の `RefinementCheck.run` の成功の補題、公理監査を置いた |
| 本書 | 方式、型付けの範囲、検査、R40.01b・.01b・.01c への申し送りを記録した |

元の StandardSafeBodies の本文は、新しい import と末尾の追加ブロックを除けば B_WORK とバイト単位で同じである。他の Lean のファイル、Rust、Range.bnt、signatures.md、計画は変更していない。

## 2. 案1〜3の確認

案1では、`inferFieldLinks` が整数三欄の単一構成子のパターンから三つの経路を生成することを確認した。一方、構築式そのものの `Expr.valueOf?` は `none` であり、その式への `bindValue` は値の関係を付けない。構築後の局所参照には値の項があるが、data の束縛の関係は構成子の判定を結ぶもので、欄と元の引数の等号を含まない。`closeValues` が使う `ValueSlot.retainableAt` も、data のスロットを受け手とする欄の射影を移送しない。この組合せで必要な等号を得る導出は組めなかった。これらの入力は axioms.lean の `CheckOptions` に保存し、最終の A-L で実行した。

案2では、比較の成功後に構築した record を `Refinement.check` へ渡し、その `Result.Ok` の値を Range の `Result.Ok` に包む。検査の `Result.Error` の腕も残し、対応する範囲外の失敗と同じ構成子・同じ引数の Range のエラーを返す。検査の失敗を成功にする枝は無い。

案2で三本を型付けできたので、案3の追加調査は未実施である。射影の補題を Entails 又は証明書検査器へ追加していない。

## 3. 本体・型付け・閉じた評価

追加した本体と型付けの名前は次のとおりである。名前の接頭辞は `Benitoite.Release.Refinement.StandardSafe.Checks` である。

| 関数 | 本体 | 行・型付け | 閉じた評価の成功条件 |
|---|---|---|---|
| checkInteger | `integerBody` | `Kind.row .integer`・`checkInteger_row_typed` | `integer_check_true`: `minimum ≤ value` かつ `value ≤ maximum` |
| checkLength | `lengthBody` | `Kind.row .length`・`checkLength_row_typed` | `length_check_true`: 閉じた列、`n = length(xs)`、`minimum ≤ n ≤ maximum` |
| checkIndex | `indexBody` | `Kind.row .index`・`checkIndex_row_typed` | `index_check_true`: 閉じた列と要素、`0 ≤ index < length(xs)` |

checkInteger は、端点の逆転を先に拒否し、下限・上限を順に比較する。checkLength は、負の下限と端点の逆転を先に拒否し、長さを一度束縛して下限・上限と比べる。checkIndex は R40-L.00 の末尾の取りまとめの判断に従い、長さを先に一度束縛し、負の添字と上限を調べてから List.get を呼ぶ。None の枝も同じ OutOfBounds を返す。

共通の `finish` は、短い名前の `Result` を返す Refinement.check と、Range が返す `Benitoite.Result.Result` を、実際の構成子宣言に従って分岐・包み直す。`Environment` は、合成先の有限な arity・構成子・網羅性、通常の組込みの型、および既存の Refinement.check の関数型を受け取る。三本の Row.BodyTyped は、この明示された型付けの環境を引数に取る一般の定理である。検査の成功や、示したい篩の含意を Environment の前提にしていない。CoreAssumptions と ValueAssumptions の欄は変更していない。

`checkValue` は一層の述語の閉じた評価を表す補助である。RefinementCheck をこのファイルから import すると、PublicNames・StandardModelDeclarations を経て循環するため、閉じた評価そのものについて補題を置いた。axioms.lean では実際の RefinementCheck.accepts と定義を展開して同じ評価に帰着すること、実際の表の p392 の署名、および正規化した二つの型引数の PublicNames.checkAdmits を照合する。`integer_run_ok`・`length_run_ok`・`index_run_ok` は、上の条件から実際の RefinementCheck.run が同じ値を持つ Ok を返すことを示す。

List と要素は任意の閉じた値であり、固定した長さや Integer の上限以下の具体的な列に限っていない。観測できない要素の slot は None のまま保持し、既定の整数へ置換しない。checkLength の長さの等号と、checkIndex の下限・上限を省略していない。長さが Integer に収まらない場合の List.length の停止を、正常値へ変える変更は無い。

`finish` を呼ぶ位置の変数の照合も行った。左から index 0 の順の文脈である。

| 本体 | finish の直前の文脈 | record の欄 | 検査の Error 腕の引数（check の結果を一つ束縛した後） |
|---|---|---|---|
| integerBody | above, below, invalid, value, maximum, minimum | 5, 4, 3 | OutOfRange(6, 5, 4) |
| lengthBody | above, below, length, invalid, negative, values, maximum, minimum | 7, 6, 2, 5 | OutOfRange(8, 7, 3) |
| indexBody（Some） | element, option, inside, negative, length, values, index | 5, 6, 0 | OutOfBounds(7, 5) |

## 4. R40.01b・.01b・.01c への申し送り

**R40.01b の Range.bnt も Refinement.check を使う形へ変更する必要がある。** import に Refinement を加え、以下の操作・分岐の順で三本を移す。検査の結果型を明示して目標の Checked* を定め、検査の入力には同じ record の構築式を渡す。処理系の refinement_check.rs の infer_inputs は、入力側の型を目標の基から選ぶので、利用者向けの新しい raw 型名を足す形にはしない。

以下は移植の対応を示す BNT の形である。今回は BNT と Rust を変更せず、この BNT の型検査・交換の検査は未実施である。R40.01b で、実際の標準のソースによる型検査と交換の検査を行う。

```text
public function checkInteger(minimum: Integer, maximum: Integer, value: Integer) -> Result[CheckedInteger, RangeError]
  return if minimum > maximum then
    Result.Error(RangeError.InvalidBounds(minimum, maximum))
  else if value < minimum then
    Result.Error(RangeError.OutOfRange(minimum, maximum, value))
  else if value > maximum then
    Result.Error(RangeError.OutOfRange(minimum, maximum, value))
  else
    bind checked: Result[CheckedInteger, Refinement.CheckError] <- Refinement.check(value: CheckedInteger(minimum: minimum, maximum: maximum, value: value))
    match checked with
      case Result.Ok(c) -> Result.Ok(c)
      case Result.Error(_) -> Result.Error(RangeError.OutOfRange(minimum, maximum, value))
    end match
  end if
end function

public function checkLength[T](minimum: Integer, maximum: Integer, values: List[T]) -> Result[CheckedLength[T], LengthError]
  return if minimum < 0 then
    Result.Error(LengthError.InvalidBounds(minimum, maximum))
  else if maximum < minimum then
    Result.Error(LengthError.InvalidBounds(minimum, maximum))
  else
    bind length <- List.length(values)
    if length < minimum then
      Result.Error(LengthError.OutOfRange(minimum, maximum, length))
    else if maximum < length then
      Result.Error(LengthError.OutOfRange(minimum, maximum, length))
    else
      bind checked: Result[CheckedLength[T], Refinement.CheckError] <- Refinement.check(value: CheckedLength(minimum: minimum, maximum: maximum, length: length, values: values))
      match checked with
        case Result.Ok(c) -> Result.Ok(c)
        case Result.Error(_) -> Result.Error(LengthError.OutOfRange(minimum, maximum, length))
      end match
    end if
  end if
end function

public function checkIndex[T](index: Integer, values: List[T]) -> Result[CheckedIndex[T], IndexError]
  bind length <- List.length(values)
  return if index < 0 then
    Result.Error(IndexError.OutOfBounds(index, length))
  else if index < length then
    bind found <- List.get(xs: values, i: index)
    match found with
      case Option.None -> Result.Error(IndexError.OutOfBounds(index, length))
      case Option.Some(element) ->
        bind checked: Result[CheckedIndex[T], Refinement.CheckError] <- Refinement.check(value: CheckedIndex(values: values, index: index, element: element))
        match checked with
          case Result.Ok(c) -> Result.Ok(c)
          case Result.Error(_) -> Result.Error(IndexError.OutOfBounds(index, length))
        end match
    end match
  else
    Result.Error(IndexError.OutOfBounds(index, length))
  end if
end function
```

Lean の .01b では、実際の合成表から Environment を構成する。通常の組込みについては StandardModel.core_context の arity・cons・options・prim を使える。List.length の通常型は、先行する R40-L.03a の精密な署名から結果の篩を忘れる既存の接続で供給する。Refinement.check の欄には、p392 の実際の署名を二つの型引数 `[Kind.carrier, Kind.success]` で具体化した関数の型を供給する。その後、b016・b020・b025 と公開名の参照先を Kind.row の新しい定義へ切り替える。

この単位は Environment の合成表上の構成・公開の参照先の切り替えを完了したものではない。新しい定理の条件を、実入口の受理の証拠と扱わない。.01b で実際の表への接続、.01c で実入口の受理・拒否を行う。群 L の四条件と P1 全体はその後にそろう。

## 5. 完了条件と実行した検査

| 完了条件 | 結果 | 根拠 |
|---|---|---|
| 三本の Row.BodyTyped | 済み。明示された Environment に対する一般の型付け | C1・B2・A-L。三つの check*_row_typed |
| 比較の成功後の閉じた検査の成功 | 済み | C1 の三つの *_check_true と、A-L の実際の *_run_ok |
| 既定 lake build | 済み | B2 終了0、Build completed successfully (2546 jobs). |
| A-L | 済み | 終了0、37件全てが許可された三公理の範囲 |
| 案1と案2の局所確認 | 済み | 最終 A-L の14個の guard。成功例と拒否例は三組 |
| 公開表への切り替えと実入口 | 未実施。本単位の対象外 | .01b・.01c に残す |

全ての lake は指定されたラッパーで実行した。以下は formal/ でのコマンドである。

C1:

```sh
rtk proxy env LAKE_LOCK_DIR=<shared>/locks \
  <main-repo>/private/tools/lean/lake-locked.sh codex \
  env lean -M 12288 Benitoite/Release/Refinement/StandardSafeBodies.lean
```

終了0。出力:

```text
[lake-locked] wait=0s run=8s rc=0
```

本体と閉じた評価の補題は、先に一時ファイルで検査してからソースへ移した。途中には構成子の欄の形成、値変数の位置、局所の builder の文脈の引継ぎ等の証明の失敗があり、宣言・言明を変えずに修正した。最終のソースに対する C1 と B2 が通った結果を記録している。

B2:

```sh
env LAKE_LOCK_DIR=<shared>/locks /usr/bin/time -l \
  <main-repo>/private/tools/lean/lake-locked.sh codex build
```

計測と記録には、次の台本を使った。手元の絶対パスは置き換えてある。

```python
import json, os, re, resource, subprocess, time
from pathlib import Path
root = Path('<shared>')
log = root / 'R40-L.01a2-build-02.log'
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
(root / 'R40-L.01a2-build-02-measurement.json').write_text(json.dumps(record, indent=2) + '\n')
print('\n'.join(content.splitlines()[-14:]))
print(json.dumps(record))
raise SystemExit(record.get('lake_exit', 2))
```

| 計測 | 結果 |
|---|---|
| lake 自身の終了 | 0 |
| time の real | 928.93秒 |
| Python の外側の所要 | 928.94秒 |
| ロック待ち | 0秒 |
| 最大常駐量 | 7,203,291,136バイト（6.709 GiB） |
| time 自身の終了 | 1。sandbox の sysctl kern.clockrate 拒否 |

最大常駐量は getrusage(RUSAGE_CHILDREN).ru_maxrss で補った子プロセスの最大値であり、並行する全プロセスの常駐量の合計ではない。time の計測の失敗を lake の失敗として数えていない。先行単位からの .lake が既に存在したので、消さずに増分の既定 build を実行した。新しい本体と、それに依存する合成表・主な定理・表層チェッカを作り直している。

B2 の最後の出力:

```text
✔ [2542/2546] Built Benitoite.Release.Refinement.Surface.PredicateProgramObservations (907ms)
✔ [2543/2546] Built Benitoite.Release.Refinement.Surface.PredicateMainExamples (9.3s)
✔ [2544/2546] Built Benitoite.Release.Refinement.Surface.OperatorInferenceExamples (163s)
✔ [2545/2546] Built Benitoite (2.0s)
Build completed successfully (2546 jobs).
[lake-locked] wait=0s run=929s rc=0
      928.93 real      4207.18 user       325.42 sys
time: sysctl kern.clockrate: Operation not permitted
```

A-L:

```sh
rtk proxy env LAKE_LOCK_DIR=<shared>/locks \
  <main-repo>/private/tools/lean/lake-locked.sh codex \
  env lean -M 12288 \
  ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.01a2/axioms.lean
```

最初の A-L では、任意の値についての accepts と checkValue の一致を rfl だけで示そうとして、三つの例で失敗した。値の項の有無を場合分けして両定義を展開する証明へ直した。ソースの変更と build の再実行は要していない。以下は修正後の最終の実行である。

終了0。14個の guard、定義を展開した一致、実際の run の成功の補題も同じ実行で検査した。全出力:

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
'Benitoite.Release.Refinement.StandardSafe.registered_bodies' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.StandardSafe.precise_rows_typed' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardSafe.Checks.Kind.body' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardSafe.Checks.Kind.row' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardSafe.Checks.Environment' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardSafe.Checks.finish' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardSafe.Checks.checkInteger_row_typed' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardSafe.Checks.checkLength_row_typed' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardSafe.Checks.checkIndex_row_typed' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardSafe.Checks.integer_check_true' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardSafe.Checks.length_check_true' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardSafe.Checks.index_check_true' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'CheckedBodyAudit.integer_run_ok' depends on axioms: [propext, Classical.choice, Quot.sound]
'CheckedBodyAudit.length_run_ok' depends on axioms: [propext, Classical.choice, Quot.sound]
'CheckedBodyAudit.index_run_ok' depends on axioms: [propext, Classical.choice, Quot.sound]
[lake-locked] wait=0s run=1s rc=0
```

監査の名前と順を axioms.lean と照合し、37件全ての公理の集合が propext・Classical.choice・Quot.sound の部分集合であることを確認した。

## 6. 公理・言明・弱化・差分の監査

```text
existing StandardSafeBodies source: byte-identical after removing new import and added block
main statements, typing, admissibility, logic, lemma table, certificate checker: byte-identical to B_WORK
new source: no sorry, axiom, unsafe
```

比較したのは Typing・MainStatements・MainTheorems・MainEffects・Adequate・Admissible・Logic・BuiltinSchema・BuiltinLogic・CertificateKernel である。既存の定理の前提・結論、主な言明、信頼条件に変更は無い。追加の閉じた評価の補題の ground・境界の条件は、その補題が示す正常応答の条件であり、主な言明へ追加していない。

共通の指示10のコマンドも実行した。

```sh
git diff 9594917bd69d0954465d2e6f352bb8090831bd63 \
  -- crates/benitoite/src crates/benitoite/examples | \
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、末尾の grep は終了1（該当なし）。Rust の差分自体が無い。Lean の追加の checkValue は、値の項が無いと false を返す。Kind.predicate の想定外の形も falsity にする。事実や篩の義務を捨てて成功する追加行は無い。

## 7. テストの作成時の関門と未実施の検査

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   本体の成功型を三本の Row.BodyTyped で守る。監査の対照例は、実際の RefinementCheck.accepts が Checked* の述語を読み、境界外・長さの不一致を拒否する契約を守る。案1の guard は方式を選ぶための調査であり、受理の証拠とは扱わない。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   Checked* の欄の位置・比較の向き・長さの等号を取り違えた場合、一般の閉じた評価の補題又は成功・拒否の対照例が失敗する。checkValue と実際の accepts の対応を違えた場合は、その同一性と run_ok への接続が失敗する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   従来の通常本体は篩の無い成功値だけを型付けしており、新しい実行時検査への接続を検査していない。公理監査ファイルに一般の補題と成功・拒否の対照をまとめた。実入口の受理・拒否の試験をここへ重ねず、.01c に残す。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。Rust の差し込み口・フラグ・実行時の信頼条件を加えていない。形式化の checkValue は、循環 import を避けて閉じた評価の補題を記述する補助であり、実際の accepts と定義を展開して同じ評価に帰着することを監査ファイルで示す。

指示どおり scripts/check.sh と全比較 scripts/check-formal.sh は未実施である。Rust・標準のソースを変えていないので、Cargo の完全名の存在と成功の確認、gen_skill、標準の文書の例の検査も未実施で、本単位では対象外である。ネットワークの試験は起動していない。今回の build と A-L の失敗を sandbox の既知のネットワーク失敗へ分類した箇所は無い。

## 8. 控えと計画との差

続きの指示で認められた案2を採用したことが、本体方式の変更である。触った Lean のファイルは計画内の一ファイルだけであり、検査器の変更や対象外の追随は無い。依頼の「.lake がまだ無い」と現物の違いは、前回の記録と同じく生成物が既にあった点である。git の書き込み操作は行っていない。

指定の `git diff B_WORK -- formal` の控えは、当初の停止時の第1版（空）、ソースへ移した第2版、最終の第3版である。第2版と第3版は同じであり、B2 の間とその後にソースを変更していない。生の記録から必要な入力・出力・台本を本書と axioms.lean へ写した。大きさと SHA-256:

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| 単体の検査 | 34 | `df2ec73e7eba2c6b11d6aedbd6d5156b61d6024c93b6de0bdb9aba84f36871b0` |
| B2 | 258,924 | `b5f8a72dc341606f7d7eab708f103dc9631b15582ebf7443a80ca570bf9083e3` |
| B2 の計測 | 183 | `987ec239d64137627563e654ad13055e2c3176d0ad2729c78845658f8873de25` |
| A-L | 4,250 | `0d5cf12a1cfd35b7f4e783c929c9bd6d7ca10c75743611b8e9e0f7d0a799b1fb` |
| 控え 第2版 | 30,984 | `4c7e1e932093526ce658c5202971adb8c50ebf0f564b5aa9c9f3dfea70709031` |
| 控え 第3版 | 30,984 | `4c7e1e932093526ce658c5202971adb8c50ebf0f564b5aa9c9f3dfea70709031` |

完了したのは .01a2 の本体の型付けと閉じた検査の成功の補題である。.01b の実際の表への接続と .01c の実入口の受理・拒否を済みとはしない。

最終の文書と控えの照合も実行した。git diff --check B_WORK は終了0である。

```text
axioms.lean: UTF-8, final newline, whitespace, paths OK
results.md: UTF-8, final newline, whitespace, paths OK
relative link targets: 1 OK
formal diff: StandardSafeBodies.lean only; Rust diff: empty
checkpoint-02 = checkpoint-03 = final formal diff; HEAD = B_WORK
final build log: success; no error, declaration using sorry, or sorryAx
```
