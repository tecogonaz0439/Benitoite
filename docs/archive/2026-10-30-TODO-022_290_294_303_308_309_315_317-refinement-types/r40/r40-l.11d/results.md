# R40-L.11d Checked* を四つの位置に持つ交換入力の局所確認

四つの位置の受理・拒否と通常の構成子の欄を11個の guard で確認し、新しい例を含む既定 build と32件の A-L が成功した。依存する単位の未完の範囲と、取りまとめ担当の W-L は、第6節と第4節のとおり別に扱う。

2026-11-19。基準 B_WORK は `7db326336d3f0cda3baf3e3ebccbb63d936cc822`、作業枝は `m014/r40-lean-x` である。`<repo>` は依頼された作業木、`<shared>` は指定されたロック・控えの保存先、`<main-repo>` は取りまとめのリポジトリを表す。手元の絶対パスを本書に記載しない。

## 1. 変更したファイルと確認する範囲

| ファイル | 変更と理由 |
|---|---|
| `formal/Benitoite/Exchange/CheckedDataEntryExamples.lean` | 新規。四つの位置の独立した JSON の字面を復号し、同じ入力を準備・表検査・実入口へ渡す。受理4件、拒否4件、合成表の標準 header の照合2件、構成子の欄の照合1件の計11個の guard |
| `formal/Benitoite.lean` | 新しい例を既定 build に含める import 一行。単位の列挙外の追随であり、規則・言明・信頼条件を変えない |
| `r40/signatures.md` | 第3.6.4節に四つの受理入力と四つの拒否入力の変更の字面を写す。Rust の型の欄・構成子・関数の引数と戻り値は変えない |
| [axioms.lean](axioms.lean) | 復号・準備・合成表・主な定理・Checked* の型の公理依存32件を監査する |
| 本書 | 検査、公理と言明、差分、依存の状態、取りまとめへの申し送り |

`decoded` は JSON の解析と四つの交換入力の復号、`prepared` は同じ復号結果に対する `CheckInput.prepare` である。`ready` は `outside.isEmpty`・`constructors`・`records`・`implNames`・`unknownBuiltins.isEmpty` を全て要求する。受理・拒否とも、準備した同じ `p.input`・`p.accept`・`p.materials.program` を `checkProgramAccepted` へ渡す。復号・変換・準備の失敗と表検査の失敗は全て false にする。拒否の確認は、準備の成功後の `.typing` の `.rejected` に限り、準備の失敗や打ち切りを拒否の成功に数えない。

`sameType` は復号した使用位置の型を `Ty.toRelease` で変換し、`InternalContracts.checkedIntegerType`・`checkedLengthType`・`checkedIndexType` の実定義と比較する。期待は符号化の出力から作らない。`Range.minimum` と `Range.checkInteger` の交換した標準 header は、それぞれ合成表の `%Range.minimum.refined`（b092）と `Range.checkInteger`（b016）の実宣言の依存列とも比較する。minimum の公開名は `PublicNames.safeEntries` の精密な参照先を照合する。

構成子の確認は四つの入力それぞれに必要な Checked* の行があることを要求し、交換した表と実際の合成表の両方で所属名・型引数の数・欄の数と型を独立した期待に照合する。三つの構成子の欄は次の篩を含まない型である。

| 構成子 | 型引数の数 | 欄の型 |
|---|---:|---|
| CheckedInteger | 0 | Integer, Integer, Integer |
| CheckedLength | 1 | Integer, Integer, Integer, List[tvar 0] |
| CheckedIndex | 1 | List[tvar 0], Integer, tvar 0 |

## 2. 四つの入力と拒否の対照

入力の完全な字面は [signatures.md 第3.6.4節](../signatures.md) と例のモジュールに同じものを置く。Rust の群 X はこの字面を期待として読む。Rust の実行をこの単位で済みとしない。

| 位置 | 入力名 | 受理する形 | 拒否の対照 |
|---|---|---|---|
| 標準 header の引数 | `checked_standard_header` | 篩付き CheckedInteger を受ける probe が、同じ型を引数とする Range.minimum を呼ぶ | 利用者 header の c だけを篩のない data にする |
| 利用者 header の引数 | `checked_user_header` | `lengthSummary(value: Range.CheckedLength[Integer]) -> Unit` を模し、value を同じ篩付き型へ束縛する | 束縛の型に length < 0 を追加する |
| Ok の let の注釈 | `checked_ok_binding` | `Range.checkInteger(minimum: 0, maximum: 9, value: v)` の Ok(c) を CheckedInteger として束縛する | 束縛の型に value < minimum を追加する |
| 式の型引数 | `checked_type_argument` | 篩付き CheckedIndex[Integer] を `Option.Some` の同じ型引数へ渡す | 利用者 header の value だけを篩のない data にする。式の型引数と結果型は保つ |

標準 header と式の型引数の二例は、`logicCertificates` に有限な証明書を明示する。前提の二つの不等式が含意する同じ連言を、自動候補だけでは証明できないことを途中の実行で確認した。既存の実入口が要求する鍵 `[0,0,1,0,1]`・`[0,0,1,0]` の番号0に、有限な反証を置く。連言の否定で場合を分け、各枝で前提の不等式とその否定の不等式を係数1で足す。結果の全係数0・上限−1を既存のカーネルが検査する。

証明書の途中の `discardTodo` は、反証に使わない構成子の関係の前提だけを捨てる。ゴールの含意や型検査の義務を除いて受理するものではない。空の actions も既存の会計と証明書の再検査を通す。同じ証明書を、元の値の篩を除いた拒否の入力にも保持する。証明書なしの自動候補による同じ二例の受理は主張しない。候補を調べる補助と診断出力は最終の例のモジュールに残さない。

## 3. test-audit の作成時の関門

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   Checked* の篩付き data の型が標準・利用者の header、Ok の let の型、式の型引数の四つの位置で復号され、準備と実入口まで使われる契約を守る。data の構成子の宣言の欄は通常の型であり、使用位置の篩とは区別する。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   篩の復号漏れ、欄の順や sort の変更、連言や等号の向きの変更、使用位置の型を通常の data に落とす変換、標準 header の参照先の後戻り、期待型の篩を元の引数の事実にする変更、証明書や構成子の表の再検査を省く変更で失敗する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   .11a は述語の構成子の復号と変換、.11b は List.map・List.head の接続を扱い、Checked* の使用位置と篩のない構成子の欄を対にして検査しない。.01c の表層の例は交換の復号と準備を通さない。今回は各位置固有の交換の読み手を通す四行とし、復号・準備・受理・拒否・型比較・構成子の比較を共有する。既存の検査や期待を変更しない。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。補助は新しい例のモジュールの非公開の定義に限る。既存の公開の交換入口と有限な証明書の欄だけを使い、本番の公開範囲・検査器・規則は変えない。

大きな具体値や長いリストを decide で評価する形を追加していない。証明書の整数は小さな位置・係数0/1・上限−1に限る。Rust のテスト、標準のソース、同梱 Skill は変えないため、Cargo の完全名の存在と成功の確認、gen_skill、ソケットの試験は対象外・未実施である。テストの削除と期待の弱化は無い。

## 4. 完了条件と検査

最終の個別検査は、指定されたラッパーを用いて実行した。ラッパーは `formal/` で lake を走らせる。

```sh
env LAKE_LOCK_DIR=<shared>/locks <main-repo>/private/tools/lean/lake-locked.sh codex \
  env lean -M 12288 Benitoite/Exchange/CheckedDataEntryExamples.lean
```

終了0。出力は次の一行であり、11個の guard が全て成功した。

```text
[lake-locked] wait=180s run=5s rc=0
```

| 完了条件 | guard の行 | 結果 |
|---|---|---|
| 標準 header の引数の篩の復号から実入口まで | 525 | 済み。上の個別検査で終了0 |
| 利用者 header の引数の篩の復号から実入口まで | 534 | 済み。同上 |
| Ok の let の型の篩の復号から実入口まで | 545 | 済み。同上 |
| 式の型引数の篩の復号から実入口まで | 556 | 済み。同上 |
| 標準 header と実際の合成表の依存列の一致 | 567・580 | 済み。同上 |
| ConDecl の通常の欄の一致 | 603 | 済み。同上。四入力全てに必要な構成子を要求 |
| 四つの拒否の対照 | 631・633・635・637 | 済み。同上。準備・表検査の後の型検査の拒否 |
| 例を含む既定 build | 以下の B1 | 済み。2549 jobs、lake 終了0 |
| A-L | 第5節 | 済み。32件、終了0、許可された三公理の範囲 |

B1 は `/usr/bin/time -l env LAKE_LOCK_DIR=<shared>/locks <main-repo>/private/tools/lean/lake-locked.sh codex build` に相当する既定 build である。`LAKE_LOCK_DIR` は台本の subprocess の環境へ設定し、time の直後にラッパーを置いた。Python の同じ一回の subprocess の外側で時間と子プロセスの最大常駐量も取得した。生成物を消した全体の作り直しではない。

```text
✔ [2547/2549] Built Benitoite.Exchange.CheckedDataEntryExamples (2.2s)
✔ [2548/2549] Built Benitoite (3.4s)
Build completed successfully (2549 jobs).
[lake-locked] wait=0s run=6s rc=0
        6.46 real         2.82 user         1.86 sys
time: sysctl kern.clockrate: Operation not permitted
{"time_exit": 1, "outer_wall_seconds": 6.474, "maxrss_bytes": 2572288000, "lock_wait_seconds": 0, "lock_run_seconds": 6, "lake_exit": 0, "sorry_lines": 0, "error_lines": 0}
```

| 項目 | B1 の結果 |
|---|---|
| lake 自身の終了 | 0 |
| `/usr/bin/time -l` 自身の終了 | 1（sandbox の既知の計測の失敗） |
| 外側の所要 | 6.474秒。time の real は6.46秒 |
| ロック待ち | 0秒 |
| ロック内の実行 | 6秒 |
| 子プロセスの最大常駐量 | 2,572,288,000バイト（約2,453.125 MiB） |
| build 出力の sorry・error: | 各0行 |

`time -l` の `sysctl kern.clockrate` は sandbox に拒否されたため、time 自身の最大常駐量の表示は未取得である。同じ実行の `resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss` で補った。これは単独の Lean のプロセスだけの値でも、同時に動いた全プロセスの常駐量の合計でもない。別のキャッシュ済み build の測定で代用していない。

計測の台本の要点は次のとおりである。lake の成否は、計測器の終了から推定せず、ラッパーの終了記録を読む。

```python
import os, re, resource, subprocess, time
from pathlib import Path
env = dict(os.environ)
env['LAKE_LOCK_DIR'] = '<shared>/locks'
log = Path('<temporary>/r40-l11d-final-build.log')
started = time.perf_counter()
with log.open('w') as out:
    time_exit = subprocess.call([
        '/usr/bin/time', '-l', '<main-repo>/private/tools/lean/lake-locked.sh',
        'codex', 'build'
    ], env=env, stdout=out, stderr=subprocess.STDOUT)
outer_wall_seconds = time.perf_counter() - started
maxrss_bytes = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
markers = re.findall(r'\[lake-locked\] wait=(\d+)s run=(\d+)s rc=(\d+)', log.read_text())
assert markers
wait_seconds, run_seconds, lake_exit = map(int, markers[-1])
```


開始時の既定 build は `formal/` で `env LAKE_LOCK_DIR=<shared>/locks <main-repo>/private/tools/lean/lake-locked.sh codex build`。終了0だった。

```text
Build completed successfully (2548 jobs).
[lake-locked] wait=0s run=1s rc=0
```

依頼の補足とは異なり、開始時に `.lake` の生成物は存在した。上は新しい例を追加する前の既存の状態の検査であり、新しい guard の成功と数えない。

途中の個別検査では、利用者 header と Ok の let の受理、構成子の照合は通った。標準 header と式の型引数は、準備と表検査の成功後の `.typing`・`.rejected` で失敗した。診断から二つの不等式の連言の問い合わせを取り出し、有限な証明書を追加した。途中の診断の補助で Exchange.Block と Surface.Block を取り違えた型の誤り、および構成子の公開名の Option の比較の誤りも修正した。これらの途中の終了1は最終の成功と混ぜない。

work の選択は `scripts/check.sh --level work --base 7db326336d3f0cda3baf3e3ebccbb63d936cc822 --dry-run` で確認し、終了0。選ばれたのは `formal_build` のみである。

```text
[formal_build] because of formal/Benitoite.lean (estimate: several min (cache dependent))
command: (cd formal && lake build); reject declarations using sorry
```

checks.md 第8節の W-L は取りまとめが単位末に一度実行する割り当てであり、本担当の既定 build と混同しない。W-L の実行は本担当では未実施である。

## 5. 公理・言明・差分の監査

A-L は `formal/` で次のコマンドを実行した。終了0、ロック待ち5秒、実行はラッパーの秒単位の記録で0秒である。

```sh
env LAKE_LOCK_DIR=<shared>/locks <main-repo>/private/tools/lean/lake-locked.sh codex \
  env lean -M 12288 \
  ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.11d/axioms.lean
```

32件の全出力:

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
'Benitoite.Release.Refinement.InternalContracts.checkedIntegerType' does not depend on any axioms
'Benitoite.Release.Refinement.InternalContracts.checkedLengthType' does not depend on any axioms
'Benitoite.Release.Refinement.InternalContracts.checkedIndexType' does not depend on any axioms
'Benitoite.Release.Refinement.StandardModel.Body.definition' depends on axioms: [propext]
'Benitoite.Release.Refinement.StandardModel.body_typed_of' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.PublicNames.safeEntries_rows' does not depend on any axioms
[lake-locked] wait=5s run=0s rc=0
```

axioms.lean の32個の完全名と出力の完全名・順を機械的に照合した。32件全てが公理なし、又は `propext`・`Classical.choice`・`Quot.sound` のみに依存する。Checked* の型の三つの定義は公理に依存しない。

静的な照合は Python で JSON を解析し、例のモジュールの四つの raw string と signatures.md の四つの JSON が字面まで一致すること、data の属性と dataDecls の対応、guard の数、既存の formal の差分を確認した。出力:

```text
standardHeaderJson: JSON literal equals signatures.md; data metadata matches dataDecls
userHeaderJson: JSON literal equals signatures.md; data metadata matches dataDecls
okBindingJson: JSON literal equals signatures.md; data metadata matches dataDecls
typeArgumentJson: JSON literal equals signatures.md; data metadata matches dataDecls
11 #guard; no new axiom, theorem, sorry, admit, unsafe, #eval, public def, or permissive failure branch
existing formal files: only the new module import; main statements, axioms, trust conditions, rules and checker unchanged
HEAD = B_WORK; Rust source/examples diff: empty
production: +0/-0; existing examples: +0/-0; new example module: +639/-0
A-L: 32/32; only propext, Classical.choice, Quot.sound
```

共通指示10のコマンドもそのまま実行した。

```sh
git diff 7db326336d3f0cda3baf3e3ebccbb63d936cc822 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、grep の終了1（該当なし）。Rust の差分自体がない。新しい Lean の補助に失敗を true にする枝、層や義務を落として受理する枝はない。証明書で前提を捨てる操作は第2節に記した。既存の定理の前提・結論、公理・信頼条件・規則の変更はない。`git diff --check 7db326336d3f0cda3baf3e3ebccbb63d936cc822` は終了0・出力0行である。
新しい例の外の formal の差分は、既定 build への import 一行だけである。呼び出しの規則と脱糖のファイル、主な言明、既存の定理、公理、信頼条件は変更しない。

## 6. 計画との差と申し送り

依頼文の単位の写しと units-lean.md の当該節に食い違いはない。判断の正は judgments.md 冒頭の設計者の回答とし、J-R40-15・19・21 の案A、J-R40-22 の案Bを読んだ。本担当は .13b が扱う呼び出しの規則・脱糖・検査器を変更していない。

依存に挙がる .11c の結果と例のモジュールは、この作業木には存在しない。.01c も第8節では、lengthValues の引渡し・getFrom の直接版と局所束縛版の本来の受理が未完である。今回の四つの位置の局所例の結果から、.11c の完了や .01c の未完の受理を主張しない。取りまとめはこれらの依存と .13b の取り込みの状態を別に確認する必要がある。

全比較 `scripts/check-formal.sh` は指示どおり未実施であり、R50 の F-CONN に残す。Rust の群 X は第3.6.4節の入力を期待として読み、同じ受理と拒否を確認する。独立レビュー、W-L、コミットと取り込みは取りまとめへ委ねる。git の書き込み操作は行っていない。

## 7. 控えと記録の保存

指定された checkpoints へ `R40-L.11d-01.patch`・`R40-L.11d-02.patch` を置いた。各控えは指定どおりの `git diff <B_WORK> -- formal` の後に、新規の未追跡の例を `git diff --no-index /dev/null <例のモジュール>` で追記した。未追跡の新規ファイルは通常の git diff に入らないためである。後者の終了1は差分の存在を表す。二つの控えは同じ内容であり、最後の控えは最終の formal の変更を含む。

入力は例のモジュールと signatures.md、必要な出力と計測の台本は本書に保存した。生の build 等の記録と控えの大きさ・SHA-256を示す。改造の文書から作業用のディレクトリへリンクしない。

| 記録 | バイト数 | SHA-256 |
|---|---:|---|
| 控え 第1版 | 47,620 | `2168b7326902df906366b444d98e4ed951f99a52b093473efb2317d8dade4989` |
| 控え 第2版 | 47,620 | `2168b7326902df906366b444d98e4ed951f99a52b093473efb2317d8dade4989` |
| B1 | 233,273 | `630f56f4c62824cab34c6168e4cebee445fda31024c8da0645ff1a7e8bbfe6f6` |
| B1 の計測 | 191 | `5ac32dfa7abda4611ef07d18e74db91aab5bfbae6ca838ba563c336ce4a74fec` |
| 最終の個別検査 | 36 | `80b350f38c9b65c0300c019ca1e453f62fd06a3856507a584e062d424567e845` |
| A-L | 3,290 | `b783affba674a937f1099584d13ad0f0f99164a8a1d0c66042eebeb468980164` |

最終の文書と拒否入力の差の監査の出力:

```text
standardMissingJson: changed only the intended user header/binding; standard tables and certificates unchanged
userBeyondJson: changed only the intended user header/binding; standard tables and certificates unchanged
okBeyondJson: changed only the intended user header/binding; standard tables and certificates unchanged
typeArgumentMissingJson: changed only the intended user header/binding; standard tables and certificates unchanged
axioms.lean: UTF-8, final newline, whitespace, relative links and paths OK
results.md: UTF-8, final newline, whitespace, relative links and paths OK
results.md: no pending verification placeholders
```

拒否入力の静的な比較では、JSON を木として比較し、変更の全てが利用者の定義の header 又は let の注釈の中に限られることを確認した。標準の header・data の宣言・証明書は受理する入力と同じである。

## 合わせた後の直し

2026-11-19。R40-L.13b と R40-L.11a・.11b・.11d を合わせた開始版は `9b5dd598092766c71b96ee52365c84f567b9fc63` である。`CheckedDataEntryExamples.lean:525` の失敗を再現し、標準 header の例の二つの有限な証明書だけを、新しい呼び出しの文脈に合わせて更新した。既定 build と二つの公理監査は終了0となった。

### 原因と問い合わせの対応

偽だったのは `accepted standardHeaderJson` である。`decoded` は成功し、復号した型と `integerType` の照合も true、`prepare` と `ready` も成功した。実入口は `.typing` の `.rejected` を返し、位置は `[0,0,1]`、理由は `type or certificate check failed` だった。型検査前の失敗でも、被覆の検査による拒否でもない。

`E_CallDirectValues` は元の Γ・Φ の実値をそのまま `inferValsTel` に渡す。旧経路が再束縛に伴って加えた事実を、新しい問い合わせの前提には加えない。問い合わせの位置と番号は変わっていないが、旧証明書の `consume`・`discardTodo` の順序と、線形係数の列長12・20が現在の問い合わせに合わず、両方とも `checkAccounted` で `.stopped .malformed` となった。

| 問い合わせの鍵（番号はいずれも0） | 生成する処理と義務 | 現在の前提数／連言を分解した後の数 | 現在の線形鍵の列長 | 旧証明書／更新後 |
|---|---|---:|---:|---|
| `[0,0,1,0,1]` | `inferValsTel` → `inferArg`。元の実値に期待する CheckedInteger の篩を導入する含意 | 2／2 | 8 | malformed／proved |
| `[0,0,1,0]` | `inferValsTel` → `inferLe`。生成した実引数の型から期待する引数型への部分型の含意 | 5／6 | 16 | malformed／proved |

二つのゴールは、いずれも CheckedInteger の `minimum ≤ value ∧ value ≤ maximum` である。更新した証明書は否定したゴールの二つの場合に分け、前提の対応する不等式と係数1で加算して矛盾を示す。第1の証明書は事実番号0又は1と2を加えて番号3で閉じ、第2は番号0又は1と6を加えて番号7で閉じる。期待する和は全係数0・上限−1である。新しい証明書に `discardTodo` はなく、空の actions も含め既存の独立検査を通す。

[merged-queries.py](merged-queries.py) は開始版の旧入力と更新した入力を、現在の同じ復号・準備・推論・実入口に渡して比較する診断用の台本である。既定 build や受理の処理には加えない。[出力](merged-queries.log) で旧入力の二つの malformed、更新後の二つの proved と `Except.ok ()` を確認した。式の型引数の例は変更前から受理され、証明書の更新を要しなかった。

### 変更の範囲と test-audit

変更した入力は `standardHeaderJson` の二つの `certificate` のみであり、位置・番号・actions・型・述語・構成子の表は変えていない。`r40/signatures.md` 第3.6.4節の同じ JSON の写しと説明も追随させた。四つの JSON の字面が例と同節で一致することを確認した。拒否の対照は更新後の受理入力から従来と同じ一か所だけを変え、証明書は共有する。

test-audit の作成時の関門は、既存の四つの使用位置の契約と11個の guard を維持する範囲で適用した。守る契約は第3節と同じであり、復号・準備後の実入口で篩付き CheckedInteger を受理し、篩の欠落を拒否することである。証明書と問い合わせの文脈がずれる退行を既存の標準 header の guard が検出したため、その同じ境界の入力を直した。新しい guard、公開の差し込み口、探索器、予算の増加は加えていない。受理から拒否への期待変更、guard の削除・弱化、篩の除去はない。規則・定理・公理・信頼条件も変更していない。

### build・公理・言明の確認

以下の `<lake-locked>` と `<locks>` は依頼で指定された包みとロックの保存先、`<change>` は改造のディレクトリを表す。lake の作業場所は `formal/` であり、全て同じロックを使った。全比較、`scripts/check.sh`、Rust の検査、git の書き込み操作は行っていない。

| 確認 | 実行と結果 |
|---|---|
| 修正後の個別検査 | `LAKE_LOCK_DIR=<locks> <lake-locked> codex env lean -M 12288 Benitoite/Exchange/CheckedDataEntryExamples.lean`。終了0、待ち0秒・実行2秒。受理4件・拒否4件・標準 header の照合2件・構成子の照合1件の全11 guard が成功 |
| 既定 build | `LAKE_LOCK_DIR=<locks> <lake-locked> codex build`。終了0、2549 jobs、待ち0秒・実行2秒、外側2.431秒。`merged-build.log`（改造の外。末尾の大きさと SHA-256）。生成物を消さない増分 build であり、変更した例と `Benitoite` を再ビルドした |
| R40-L.11d の公理監査 | `LAKE_LOCK_DIR=<locks> <lake-locked> codex env lean -M 12288 ../<change>/r40/r40-l.11d/axioms.lean`。終了0、待ち0秒・実行0秒。[32件の出力](merged-r40-l.11d-axioms.log) の完全名と順序を台本と照合し、公理なし又は `propext`・`Classical.choice`・`Quot.sound` のみであることを確認 |
| R40-L.13b の公理監査 | 同じ指定で `../<change>/r40/r40-l.13b/axioms.lean`。終了0、待ち0秒・実行2秒。[出力](merged-r40-l.13b-axioms.log) は `A-L PASS: 68 modules, 23517 declarations; axioms ⊆ [propext, Classical.choice, Quot.sound]`。個別に表示する36件の完全名・順序も一致 |
| R40-L.13b 最終版との言明の照合 | `r40-l.13b/statements.py` の比較元 `BASE` を最終コミット `1eb5268a852cb698dbef65616f5e30e2c3232ca9` に置き換えて同じ `main()` を実行。終了0。[merged-statements.log](merged-statements.log) |
| 差分と入力の確認 | `git diff --check`、四つの JSON の写し、11個の guard の維持、証明書以外の入力の不変を確認。成功 |

既定 build は R40-L.11a の `Exchange.RefinedExamples`、.11b の `Exchange.StandardRefinedEntryExamples`、.11d の `Exchange.CheckedDataEntryExamples`、.01c・.13b の `Surface.CheckedRangeEntryExamples` と、.13b が追随した既存の例を含む。同じ種類のずれによる guard の失敗は残っていない。build 出力に `sorry` を使う宣言と `error:` はない。

言明の照合では `MainStatements`・`MainTheorems`・`MainEffects`・`Typing`・`Semantics`・`Step` の六つのファイル全体が R40-L.13b 最終版と一致した。`Surface.desugar_typed` と `checkProgramAccepted_sound` の言明も一致した。従って、主な進行・保存・対象健全性・エフェクト健全性の前提と結論、核の型付けと実行規則を合わせた後も維持している。

診断と、言明の比較の再現方法は次のとおりである。前者はリポジトリの根で実行し、後者も同じ場所で Python に渡す。後者は既存の台本のファイルを編集しない。

```sh
LAKE_LOCK_DIR=<locks> python3 <change>/r40/r40-l.11d/merged-queries.py <lake-locked>
```

```python
import runpy
s = runpy.run_path('<change>/r40/r40-l.13b/statements.py')
main = s['main']
main.__globals__['BASE'] = '1eb5268a852cb698dbef65616f5e30e2c3232ca9'
main()
```

合わせた後の既定の build の生の記録（`merged-build.log`）は大きいので改造の外に置いた。大きさ 279507 バイト、SHA-256 `79d3779efd738328d807214abf677a274d9725b00e1d9dc711b62d8a0b301df2`。
