# R40-L.11b 精密な標準の宣言を持つ交換入力の実入口の局所確認

## 対象と変更

基準 B_WORK は `8423641d7e226f722d52ffec53c0bff281ae0ed1`、作業枝は `m014/r40-lean-x` である。依頼文の単位の節と units-lean.md の R40-L.11b に食い違いはない。作業開始時に `.lake` の生成物は既に存在し、「まだ無い」という補足とは異なった。初回の既定 build はキャッシュを使って成功した。git の書き込み操作と全比較は行っていない。

| ファイル | 変更と理由 |
|---|---|
| `formal/Benitoite/Exchange/StandardRefinedEntryExamples.lean` | 新規。独立に書いた二つの JSON の字面を復号し、準備・表検査・実入口の受理と拒否を10個の `#guard` で確かめる |
| `formal/Benitoite.lean` | 例のモジュールを既定 build に登録するため、import を一行追加する。単位の列挙外の追随であり、規則・定理・信頼条件は変えない |
| `r40/signatures.md` | 第3.6.2節へ二つの入力の字面、受理と拒否、明示した証明書の必要性を写す。Rust の型・構成子・関数の署名の欄は変えない |
| `r40/r40-l.11b/axioms.lean` | 復号・準備・実入口と主な定理の公理依存を確認する26件の `#print axioms` |
| `r40/r40-l.11b/results.md` | この記録 |

Exchange の入口と BuiltinAgreement の本番のコードの変更は不要だった。Surface の規則・脱糖・推論器、SurfaceCheck の読み手、標準の参照先は変更していない。本番の定義の変更は0行、例は437行追加・削除0行、既定の import は1行追加である。既存のテストの削除・期待の弱化はない。

## 入力と検査の境界

`mapJson` と `headJson` は `Exchange/Syntax.lean` の `encodeTy`・`decodeExpr` と `RefinedJson.lean` の欄を読み、構成子から独立に書いた JSON の字面である。入力の型を `toJson` で生成していない。復号後の篩型を、Lean の構成子で独立に書いた期待と照合する。二つの JSON の全文は [signatures.md 第3.6.2節](../signatures.md#362-精密な標準の-header-と組込みの型を読む実入口r40-l11b) に写した。JSON の `core` は必須の欄を埋めるための値であり、この入口は期待の核を参照しない。

対応する Rust の単位が使うプログラムの形は次である。型や関数の書き方は説明用であり、正確なスロットと型・述語の構造は前述の JSON を正とする。Rust の対応する検査は、この作業では未実施である。

```text
function mapped(xs: List[Integer], f: (value: Integer) -> Integer)
    -> List[Integer]{r | List.length(r) = List.length(xs)}
  List.map(xs: xs, f: f)

function headNone(xs: List[Integer]) -> Unit
  match List.head(xs: xs) with
    case Option.None ->
      let empty: List[Integer]{r | List.length(r) = 0} = xs
      ()
    case Option.Some(_) -> ()
```

負例の `mapBeyondJson` は結果型を `L(r) = L(xs) + 1` に変える。`headBeyondJson` は None の腕の要求を `L(r) = 1` に変える。いずれも準備と表検査が成功した後、実入口が `.typing` の `.rejected` を返すことを要求する。準備の失敗や `unknown` を型検査の拒否の成功に数えない。`headBadSignatureJson` は組込みの結果型の述語だけを「None なら長さ1」に変え、署名の不一致として準備で拒否されることを別に確かめる。

`List.map` の header は、二つの値の型変数と一つの行パラメータを持つ。結果の self は番号0、`xs` は番号2である。`FunEntry.convert` から `materials.trustedFuns.lookup "fn:103"` を経て、合成プログラムの実宣言 `program.defs "%List.map.refined"`（b103）の依存列と照合する。型パラメータの個数・制約・種類、行パラメータの個数、範囲の種類、辞書が無いことも照らす。zip の前に型パラメータの個数を照合するので、列の余りを捨てて成功させない。

`List.head` の入力では、`closure.prims` が `["List.head"]`、未知の組込みが空であることも確認する。準備がこの署名を合成表と照合し、検査器は同じ交換の表を使う。Option の data の宣言と構成子も、同じ入力のメタデータと合成表に照らされる。

### None の腕の有限な証明書

長さ0の前提は実入口まで保持されるが、既存の `CheckPropositional.candidate` は、選言の右枝にある整数の等号とゴールを、線形の反証として自動生成できない。この入力を自動候補だけで走らせた検査は終了1で、実入口の出力は `[0, 0, 1]: type or certificate check failed` だった。内部の診断では最初の三つの問い合わせは `proved`、最後の問い合わせは `rejected` だった。前提は「None でない、又は長さ0」と「None」、ゴールは元の列の長さ0である。値や述語を落としていない。

既存の `logicCertificates` の欄に、鍵 `[0,0,1,0,1,0,0]`・番号0の有限な証明書を置いた。`cases` の左枝は、四回の `consume` で `not None` と `None` の原子を並べ、`closeAtom 1 0` で矛盾を示す。右枝は前提の等号を `use 0` で使う。操作列は空であり、既存の会計と証明書の再検査は保つ。同じ証明書を `headBeyondJson` に渡すと、右枝の等号と長さ1のゴールが一致せず拒否される。

このため、今回の受理は明示した証明書を含む交換入力についての結果である。証明書なしの自動生成で同じプログラムが受理されることは主張しない。公理・信頼条件・型付け規則を足していない。後続の Rust の対応する行では、同じプログラムと結果を使い、Lean の交換入力ではこの欄も保持する。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 精密な標準の header と組込みの署名が、復号・準備・表検査を経て実入口の受理と拒否に使われる契約を守る。普通の標準の関数については、信頼する宣言と合成表の実宣言の対応も守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 篩の復号漏れ、スロット番号の変更、header の変換での篩の脱落、合成表の参照先の後戻り、署名照合の対象からの欠落、証明書を検査せず受理する変更、実入口が交換の表を読まない変更で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** R40-L.11a の境界は述語の復号と変換であり、宣言表・準備・実入口の接続は通さない。今回は実際の `CheckInput.prepare` と `checkProgramAccepted` を同じ復号結果でつなぐ。普通の関数の header と組込みの署名は異なる検査を経るため、二つの代表を置く。復号・準備・表検査の補助は共有する。型検査での拒否と署名不一致での拒否を別に要求し、別の理由で通る負例を避ける。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。追加した補助は例のモジュールの非公開の定義であり、既存の公開の入口と、既存の交換形式の証明書の欄だけを使う。

大きな具体値を `decide` で評価する形、長いリスト、Rust のテストは追加していない。短い局所例のため、新しい長い試験の扱いは不要である。

## 検査の記録

以下の `lake-locked.sh codex` は、指定の共通ロック置き場を `LAKE_LOCK_DIR` に設定した実行である。コマンドは `formal/` を作業ディレクトリとする。改造の文書には手元の絶対パスを書かない。

単一ファイルの最終検査は `lake-locked.sh codex env lean -M 12288 Benitoite/Exchange/StandardRefinedEntryExamples.lean`。終了0、出力は次の一行である。10個の `#guard` は全て成功した。

```text
[lake-locked] wait=75s run=1s rc=0
```

| 完了条件 | 対応する `#guard` と結果 |
|---|---|
| (1) JSON の字面を復号する | モジュール357行・363行。`mapJson` の header の結果型と `headJson` の組込みの結果型を独立した期待と照合。上の単一ファイル検査は終了0 |
| (2) `prepare` の成功 | 372行・375行。復号した同じ入力を `prepare` へ渡す。上の単一ファイル検査は終了0 |
| (3) `outside` と三つの表検査 | 同じ372行・375行の `ready`。`outside.isEmpty`・`constructors`・`records`・`implNames` を要求。head は照合対象が `List.head` であり、未知の組込みが空であることも要求。上の単一ファイル検査は終了0 |
| (4) 同じ `Prepared` を実入口へ渡す | 380行・386行。`p.input`・`p.accept`・`p.materials.program` をそのまま渡す。上の単一ファイル検査は終了0 |
| (5) 契約の利用と過剰な主張の拒否 | 380行・386行が受理、411行・412行が準備後の型検査の拒否。上の単一ファイル検査は終了0 |
| 変換後の header と b103 の対応 | 422行。`trustedFuns` と合成表の実宣言の依存列を比較。上の単一ファイル検査は終了0 |
| 述語だけが違う署名の負例 | 415行。JSON の復号成功後、`prepare` のエラーが `builtin signature disagrees with the standard table: [List.head]` であることを照合。上の単一ファイル検査は終了0 |

既定の全体 build は `/usr/bin/time -l lake-locked.sh codex build` を、同じ実行の外側の時間と子プロセスの最大常駐量を補足する Python の `subprocess.run` で包んだ。`LAKE_LOCK_DIR` は指定の共通の置き場である。build 自体は終了0、`time -l` は sandbox の既知の失敗で終了1である。

```text
✔ [2546/2548] Built Benitoite.Exchange.StandardRefinedEntryExamples (932ms)
✔ [2547/2548] Built Benitoite (832ms)
Build completed successfully (2548 jobs).
[lake-locked] wait=0s run=2s rc=0
        2.03 real         1.36 user         1.35 sys
time: sysctl kern.clockrate: Operation not permitted
{"time_exit": 1, "outer_wall_seconds": 2.039, "ru_maxrss_bytes": 2569764864}
```

外側の時間は2.039秒、ロック待ちは0秒、実行はロックの記録で2秒である。`time -l` の最大常駐量の表示は `sysctl` の拒否により未取得である。同じ実行について、`resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss` から子プロセスの最大常駐量2,569,764,864バイト（約2,450.72 MiB）を取得した。この値は単独の Lean のプロセスだけを対象にした値ではない。別のキャッシュ済み build の値で代用していない。build の出力に `sorry` と `error:` はいずれも0件だった。

作業末の自動選択は `scripts/check.sh --level work --base 8423641d7e226f722d52ffec53c0bff281ae0ed1 --dry-run`。終了0で、選択は次のとおりだった。Rust の検査は選ばれない。W-L の実行記録は取りまとめの担当であるため、上の指定のロック経由の build と混同しない。

```text
== plan: level work against 8423641d7e226f722d52ffec53c0bff281ae0ed1 (5 changed file(s))
   [formal_build] because of formal/Benitoite.lean (estimate: several min (cache dependent))
      command: (cd formal && lake build); reject declarations using sorry
```

A-L は `lake-locked.sh codex env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r40/r40-l.11b/axioms.lean` を実行し、終了0、ロック待ち5秒・実行1秒だった。26件は全て公理なし、又は `propext`・`Classical.choice`・`Quot.sound` のみに依存する。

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
[lake-locked] wait=5s run=1s rc=0
```



## 公理・言明と差分の監査

新しい公理・信頼条件・主な言明・既存の定理の前提と結論は変えていない。既存の formal のファイルの差分は、`Benitoite.lean` の import 一行だけである。新しい例の定義は非公開であり、`sorry`・`admit`・新しい公理・定理はない。

静的な照合の実際の出力は次のとおりである。この照合は Lean の成功の代用にはしない。

```text
mapJson: JSON literal matches signatures.md; data metadata matches builtin declarations
headJson: JSON literal matches signatures.md; data metadata matches builtin declarations
10 #guard commands; no new axiom, theorem, sorry, admit, or public def
New example module: 437 added lines; no existing test removed
```

共通の指示10のコマンドを実行した。

```sh
git diff 8423641d7e226f722d52ffec53c0bff281ae0ed1 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、grep 終了1。Rust の差分はなく、事実や義務を落とす行はない。新しい Lean の補助は、復号・準備の失敗を全て `false` とする。過剰な主張の検査でも、準備の失敗を成功と数えない。`ready` の四条件を省略していない。

`git diff --check` は終了0、出力0行である。追加した改造の文書に手元の絶対パスはない。


## 計画との差と申し送り

明示した有限な証明書が None の腕の受理に必要だった。交換形式・入口・主な言明は変えず、同じ証明書に対する過剰な主張の拒否を確かめた。後続の Rust の単位は signatures.md 第3.6.2節の字面を期待として読む。

作業木の生成物は開始時から存在した。共有ロックの待ちは記録の `wait` とし、Lean の実行時間と分ける。チェックポイントは指定の場所へ `R40-L.11b-01.patch`・`R40-L.11b-02.patch`・`R40-L.11b-03.patch` を置いた。まず指定どおり `git diff <B_WORK> -- formal` を書き、新規の未追跡のモジュールが抜けるため、読み取り専用の `git diff --no-index /dev/null <新規の例>` を追記した。この diff の終了1は差分の存在を表す。

全比較 `scripts/check-formal.sh` と Rust の対応する行の実行は未実施である。全比較は R50 の F-CONN に残す。独立レビューと取り込みは取りまとめが行う。

## 取りまとめの work

checks.md 第2.1節・第8節に従い、取りまとめの W-L の正は `r40/results.md` の群 L の締めの該当行（未実施）とする。
