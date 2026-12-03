# R40-L.12a の実装の結果

2026-11-19。下層の応答の定理、既定 build、A-L を完了した。基準 B_WORK は `84deb5c733ab058f5e933b69f70d17f8bd17f965` である。`<repo>` は依頼された作業木、`<main-repo>` は取りまとめのリポジトリを表す。`L/` は `<repo>/formal/Benitoite/Release/Refinement/` の略である。

## 1. 変更と範囲

J-R40-18 の案 A に従い、`String.fromCharacters` の下層の精密な署名と応答を `L/StandardStringOrdinaryResponse.lean` の `FromCharacters` 名前空間へ追加した。署名は `List[Character] -> String{r | String.characterCount(r) = List.length(cs)}` である。既存の通常行の δ と、大きさの検査を共有する。

| ファイル | 内容 |
|---|---|
| `L/StandardStringOrdinaryResponse.lean`（117行追加、削除0行） | 精密な述語・署名・依存列の具体化、型付きの文字の抽出、正常値の篩と全入力の応答、通常行と δ を共有する表 |
| [axioms.lean](axioms.lean) | 新しい定義・定理と既存の主な定理の公理依存の監査 |
| 本書 | 実装・検査・監査と申し送りの記録 |

標準表の p309 の参照先と実入口は変更していない。四条件の参照先の切り替え・実表の確認・合成応答への接続・実入口の受理と拒否は L.12b の作業であり、この単位だけで Rust の R40.37 を起動しない。`Surface/` の規則のファイルは変更していない。

型付きの入力の各要素は Character の定数であり、文字の抽出に失敗する場合を成功へ写していない。正常値の文字数は `String.toList_ofList` と観測する列の長さから証明する。文字列のバイト数が上限を超える場合は、既存の `ValueTooLarge` の応答を保つ。大きさの上限を型付きの入力の新しい仮定にしていない。

## 2. 完了条件と検査

以下の `<locked-lake>` は、依頼で指定された共有ロックのラッパーである。全て `<repo>/formal/` で実行した。

```sh
LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks \
  <main-repo>/private/tools/lean/lake-locked.sh codex <引数>
```

| 検査 | コマンド（`<locked-lake>` の引数） | 結果 |
|---|---|---|
| 単一ファイル | `env lean -M 12288 Benitoite/Release/Refinement/StandardStringOrdinaryResponse.lean` | 済み。終了0、`[lake-locked] wait=15s run=2s rc=0`。既存の unusedSimpArgs の警告4件あり |
| 既定 build | `build`（`/usr/bin/time -l` で包む） | 済み。lake は終了0。`Build completed successfully (2551 jobs).`、`[lake-locked] wait=0s run=933s rc=0` |
| A-L | `env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.12a/axioms.lean` | 済み。終了0、`[lake-locked] wait=698s run=3s rc=0`。17件とも許可された三公理の範囲 |

単一ファイルの初回と二回目は終了1だった。初回は相互帰納で定義された型付けへの直接の帰納、評価関数の簡約のタイムアウト、結果種の等号の不足があり、`wait=10s run=116s rc=1` だった。二回目は簡約のタイムアウトだけが残り、`wait=10s run=115s rc=1` だった。List 自体への帰納、結果種の明示、対象の評価の枝の直接の簡約へ直し、上記の成功を得た。heartbeat の上限を上げて解決していない。


### 既定 build の時間と最大常駐量

作業末の既定 build は一度実行し、既定の全対象が成功した。開始時に確認した生成物を使う増分 build である。

```sh
/usr/bin/time -l env LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks \
  <main-repo>/private/tools/lean/lake-locked.sh codex build
```

終了の出力:

```text
✔ [2550/2551] Built Benitoite (2.1s)
Build completed successfully (2551 jobs).
[lake-locked] wait=0s run=933s rc=0
      932.85 real      4286.37 user       331.29 sys
time: sysctl kern.clockrate: Operation not permitted
```

`time` の外側でも Python の `time.perf_counter()` で所要を測り、`resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss` で子プロセスの最大常駐量を取得した。測定の記録は次のとおりである。

```json
{
  "lake_exit": 0,
  "time_wrapper_exit": 1,
  "elapsed_seconds": 932.865,
  "lock_wait_seconds": 0,
  "lock_run_seconds": 933,
  "maxrss_bytes": 7152091136,
  "maxrss_gib": 6.661,
  "rss_source": "getrusage(RUSAGE_CHILDREN).ru_maxrss"
}
```

lake 自体の終了はラッパーの `rc=0` で確認した。`/usr/bin/time -l` 自体は、`sysctl kern.clockrate` を sandbox に拒否されて終了1になり、最大常駐量を表示しなかった。これは計測の sandbox の既知の失敗であり、ビルドの失敗とは分ける。

外側の所要は `time` で932.85秒、Python で932.865秒（約15分33秒）、ロックの待ちは0秒である。最大常駐量は7,152,091,136バイト（6.661 GiB）だった。バイトの単位は手元の macOS SDK の `getrusage(2)` の `ru_maxrss` の説明 “the maximum resident set size utilized (in bytes)” で確認した。この値は子プロセスについて集計される最大値であり、同時に動いた全プロセスの常駐量の合計ではない。

## 3. 公理と言明の監査

ソースの監査を B_WORK との比較で行った。既存の名前付き定理5件の宣言を名前と空白を正規化した字面で照合し、既存の定義と証明全体も空行を除いて照合した。新規名前空間と import の追加以外に差は無い。

```text
existing named theorem statements unchanged: 5
existing definitions and proofs: identical except blank lines
typing, main statements/theorems/effects, adequate, admissible: byte-identical to B_WORK
added Lean source: no sorry, axiom, unsafe
common instruction 10 risky added Rust lines: 0
```

型付けと主な言明・定理、効果、適格性・許容条件の照合対象は `Typing.lean`・`MainStatements.lean`・`MainTheorems.lean`・`MainEffects.lean`・`Adequate.lean`・`Admissible.lean` である。新しい公理・信頼条件、主な言明の前提・結論の変更、結論の弱化は無い。共通指示10の対象である Rust のソースと examples は差分自体が無く、列挙すべき追加行は0件である。事実や義務を落とす `unwrap_or`・`filter_map` などの追加も無い。

最終 build の後に [axioms.lean](axioms.lean) を実行し、新しい6件と既存の主な定理11件の計17件を監査した。監査ファイルの `#print axioms` の名前の列と、実際の出力の名前の列が同じ17件であることを Python で照合し、出力中の全公理名を `propext`・`Classical.choice`・`Quot.sound` の集合と照合した。出力は以下のとおりである。

```text
'Benitoite.Release.Refinement.StandardStringOrdinaryResponse.FromCharacters.predicate' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStringOrdinaryResponse.FromCharacters.signature' does not depend on any axioms
'Benitoite.Release.Refinement.StandardStringOrdinaryResponse.FromCharacters.instantiated' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardStringOrdinaryResponse.FromCharacters.value_response' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardStringOrdinaryResponse.FromCharacters.response' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.StandardStringOrdinaryResponse.FromCharacters.table' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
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
[lake-locked] wait=698s run=3s rc=0
```

照合の結果:

```text
axiom audit: 17/17, only propext, Classical.choice, Quot.sound
```

A-L の所要は共有ロックの待ち698秒（11分38秒）、実行3秒である。待っていた時間を監査の実行時間に含めていない。

## 4. 試験の作成時の関門

共通指示8に従い、test-audit の四つの問いを文のまま写し、今回の適用を記す。Rust の試験と Lean の具体入力の例は追加・変更していない。任意の型付き入力に対する証明をこの単位の検査とし、実入口の受理・拒否の例は L.12b に置く。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 文字の List から変換した正常な String の文字数が元の List の長さに等しい契約を、全入力の応答の証明で守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 変換が文字を落とす・加える、文字数をバイト数へ取り違える、署名の参照位置を誤る場合に証明が成立しなくなる。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 通常行の既存の応答の定理は基の String 型だけを保証する。今回は下層の精密な契約の証明を加え、実入口の例は重ねていない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 不要である。追加した署名・定理・表は L.12b が既存の標準表へ接続するための定義である。

## 5. 計画との対応と申し送り

L.12b の接続先は `StandardStringOrdinaryResponse.FromCharacters.signature`・`table`・`response` である。`instantiated` は空の型・行・範囲引数での依存列を示す。`table` の δ は通常の `StandardStringOrdinaryResponse.table` と定義上同じである。`response` の入力は新しい署名に対する任意の `BuiltinArgs` 一つであり、Option の構成子の宣言や、新しい正常応答の仮定を要求しない。

- 依頼文の写しと `units-lean.md` の当該の節、`signatures.md` 第2.5a節、判断表の J-R40-18 案 A は一致した。
- 依頼文では `.lake` がまだ無いとされていたが、開始時には生成物があり、最初の既定 build は増分で終了した（`Build completed successfully (2551 jobs).`、`[lake-locked] wait=0s run=1s rc=0`）。
- 作業末の検査は取りまとめの補足に従い、既定の `lake build` と A-L とする。共通指示の `check.sh --level work`、Rust の試験、全比較は実行しない。標準のソースを変更していないため `gen_skill` は対象外である。
- git の書き込み操作は行っていない。HEAD は B_WORK のままである。控えを `R40-L.12a-01.patch`・`R40-L.12a-02.patch`・`R40-L.12a-03.patch` として指定の checkpoint に置いた。最終の控えは、単一ファイルの成功後の控えと同一である。改造の記録は控えの一時ファイルに依存しない。
- `git diff --check` は終了0で、出力は無かった。変更した Lean のソースは117行追加・削除0行、Rust と既存の試験の差分は0行である。触るファイルの外への追随は不要だった。
