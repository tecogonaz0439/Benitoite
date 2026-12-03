# R40-L.11a 交換の入口の述語 JSON の局所確認

## 対象と変更

基準 B_WORK は `eea6b63e41b5e0bbc87c024a0ceab3d59ca6eef9`、作業枝は `m014/r40-lean-x` である。git の書き込み操作と全比較は行っていない。依頼文の R40-L.11a と units-lean.md の当該節に食い違いはない。`.lake` の有無の補足は二つあり、実際にはコピー済みの `.lake` が存在した。

| ファイル | 変更と理由 |
|---|---|
| `formal/Benitoite/Exchange/RefinedExamples.lean` | `Pred` 14構成子・`Term` 20構成子の JSON の字面と独立した期待値を置き、三つの表の `#guard` を追加する。拒否例は5行。既存の22個の `#guard` は保つ |
| `r40/signatures.md` | 第3.6.1節へ39入力を完全な篩型の JSON として写す。当該単位に明記された字面の転記であり、Rust の署名の欄・引数・戻り値は変えない |
| `r40/r40-l.11a/axioms.lean` | 復号・変換の定義と既存の主な定理の公理依存を19件確認する |
| `r40/r40-l.11a/results.md` | この記録 |

`predicateJsonPreserved` は、字面を `Json.parse` で読み、`decodeTy` の結果を独立した期待型と比べる。同じ入力について `encodeTy` の JSON の一致、`Ty.toRelease` の述語の一致、`fromTy` の読み戻しを確認する。失敗の枝は全て `false` である。項の行も `eq` の左項として同じ入口へ渡す。共通の基の型は Integer であり、各述語の sort や型形成の受理をこの例から主張しない。

拒否の表は JSON の解析が成功した入力だけについて、`decodeTy` の失敗を要求する。未知の述語・右項の欠落・未知の項・Unicode のサロゲート・負の binary32 のビット列を拒否する。`float64.bits` は Lean の UInt64 の JSON に従って文字列とし、`float32.bits` は RefinedJson の専用 instance に従って数値とした。観測しないスロットの `null` と対象値の PathEnv は保持する。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 交換の入口が篩型の JSON の述語を全構成子について復号し、Release 型へ変換しても同じ有限構文を保持する契約を守る。Rust の書き出しが読む字面も固定する。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 欄名・タグ・数値の表現の変更、構成子の復号漏れ、`null` の除去、述語や項の構造を変える変換、列順の変更、不正な文字やビット列の受理で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の依存する関数型の例は `toJson` で入力を作る読み戻しであり、符号化と復号の同時の字面変更や、未使用の構成子の欠落を検出しない。今回の境界は実際の `decodeTy` と変換であり、共通の検査を一つにまとめた表にする。仕様の全称の証明や不具合修正の退行テストとは扱わない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。追加した補助と表は例のモジュールの非公開の定義だけであり、本番の復号・変換の定義と公開範囲は変えない。

本番のコードの増減は0行、例のモジュールは139行追加・削除0行である。テストの削除・期待の弱化はない。大きなリストや大きな数を `decide` で評価する例を追加していない。

## 検査の記録

以下の `lake-locked.sh codex` は、取りまとめ指定のスクリプトに共通の `LAKE_LOCK_DIR` を設定した実行である。実際の手元の絶対パスは記載しない。

- 初回の単一ファイル検査: `formal/` で `lake-locked.sh codex env lean -M 12288 Benitoite/Exchange/RefinedExamples.lean`。終了1。出力は `error: object file '<repo>/formal/.lake/build/lib/lean/Benitoite/Release/Refinement/Surface/CheckFinite.olean' of module Benitoite.Release.Refinement.Surface.CheckFinite does not exist` と `[lake-locked] wait=0s run=1s rc=1`。依存の生成物の欠落であり、追加した例の検査前に終了した。
- 依存の補充: `lake-locked.sh codex build Benitoite.Exchange.RefinedExamples`。終了0。出力は `Built Benitoite.Exchange.RefinedExamples (1.0s)`、`Build completed successfully (1022 jobs).`、`[lake-locked] wait=0s run=964s rc=0`。
- 単一ファイル検査の再実行: `formal/` で `lake-locked.sh codex env lean -M 12288 Benitoite/Exchange/RefinedExamples.lean`。終了0。出力は `[lake-locked] wait=0s run=3s rc=0`。25個の `#guard` が全て成功し、そのうち追加した三つの表で34構成子と5拒否例を検査した。
- 作業末の自動選択: `scripts/check.sh --level work --base eea6b63e41b5e0bbc87c024a0ceab3d59ca6eef9 --dry-run`。終了0。出力は `[formal_build] because of formal/Benitoite/Exchange/RefinedExamples.lean` と `command: (cd formal && lake build); reject declarations using sorry`。Rust の検査は選ばれない。

既定の全体 build は `/usr/bin/time -l env LAKE_LOCK_DIR=<共通のロック置き場> <指定の lake-locked.sh> codex build` で実行した。build 自体は終了0、計測器は sandbox の既知の失敗で終了1となった。build と計測器の終了状態を混同しない。

```text
Build completed successfully (2547 jobs).
[lake-locked] wait=0s run=821s rc=0
      821.28 real      3412.55 user       264.58 sys
time: sysctl kern.clockrate: Operation not permitted
```

外側の時間は821.28秒（13分41.28秒）である。この実行の最大常駐量は、`time -l` が `sysctl` を拒否されて表示を完了しなかったため未取得である。終了1は Lean の失敗ではない。全体の出力に `declaration uses .sorry.` は0件だった。

最大常駐量の補助計測として、Python の `subprocess.run` で同じ `/usr/bin/time -l <指定の lake-locked.sh> codex build` を呼び、`time.monotonic` と `resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss` を取得した。`LAKE_LOCK_DIR` は同じ置き場を設定した。次はキャッシュ後の別実行であり、最初の全体 build の最大常駐量の代用にはしない。

```text
Build completed successfully (2547 jobs).
[lake-locked] wait=0s run=0s rc=0
time: sysctl kern.clockrate: Operation not permitted
{"time_exit": 1, "outer_wall_seconds": 0.707, "ru_maxrss_bytes": 98942976, "ru_maxrss_mib": 94.359}
```

補助実行も build 自体は終了0、計測器は同じ sandbox の既知の失敗で終了1である。取得できた子プロセスの最大常駐量は98,942,976バイト（94.359 MiB）である。子プロセスの計測は単独の Lean のプロセスだけを対象にした値ではない。

A-L は `formal/` で `lake-locked.sh codex env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.11a/axioms.lean` を実行し、終了0、ロック待ち0秒・実行1秒だった。19件全てが公理なし、又は `propext`・`Classical.choice`・`Quot.sound` のみに依存する。出力を次節に写す。

## 公理・言明と差分の監査

新しい公理・信頼条件・型付け規則・定理は追加していない。主な言明と既存の定理の前提・結論は変えていない。表と補助は非公開の実行可能な定義であり、`sorry`・`admit` を含まない。formal/ 配下では、Surface の呼び出しの規則・脱糖・推論器を含め、Exchange/RefinedExamples 以外のファイルは変更していない。

TermSyntax の構成子を読み取って、例のコメントの定義名と照合した出力は次のとおりである。これは構成子の件数の監査であり、Lean の成功の代用にはしない。

```text
Term: 20 constructors, each cited exactly once
Pred: 14 constructors, each cited exactly once
RefinedExamples: 25 #guard commands (3 added)
No new axiom, theorem, sorry, admit, or public def: True
```

共通の指示10のコマンドを実行した。

```sh
git diff eea6b63e41b5e0bbc87c024a0ceab3d59ca6eef9 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、grep 終了1。Rust の差分はなく、事実や義務を落とす行はない。

`git diff --check` は終了0、出力0行だった。文書の39入力を Lean の字面と照合した結果も次のとおりである。

```text
signatures JSON: all 39 inputs match the Lean fixture text
changed documents: no local absolute paths
```

### A-L の出力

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
[lake-locked] wait=0s run=1s rc=0
```

## 計画との差と申し送り

既存の例のモジュールは `formal/Benitoite.lean` が既に import しているため、新しいモジュールの登録は不要である。全構成子を復号でき、復号器の変更は不要だった。`.lake` の不足を補う対象付き build を途中に追加した。

この単位は参照先を切り替えない。checks.md 第8節と当該単位の範囲に従い、JSON の復号と述語の保持までを確認する。`CheckInput.prepare` と `checkProgramAccepted` の受理・拒否は R40-L.11b〜.11d に残す。Rust の R40.34 は signatures.md 第3.6.1節の字面を期待として読む。全比較 `scripts/check-formal.sh` は未実施であり、R50 の F-CONN に残す。

指定の共通ロックを全ての lake 呼び出しに使用した。ただし、全体 build（10:54の単一ファイル検査の直後から約821秒）の継続中に、共有の実行記録には別の作業木の実行完了（10:59:56・11:00:40）が `wait=0` として記録され、11:01:06にロックの owner も更新された。同時実行を防げているかは、この環境では確認できない。指定のロックのスクリプトは変更していない。この所要を単独負荷での測定として扱わない。

## 取りまとめの work

checks.md 第2.1節・第8節に従い、取りまとめの W-L の正は `r40/results.md` の群 L の締めの該当行（未実施）とする。
