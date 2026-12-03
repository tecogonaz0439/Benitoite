# R40-L.06x2 の実装の結果

2026-11-19。Set.size・add・remove・union・intersection・difference（p291・p284・p290・p293・p289・p286）の参照先を R40-L.06x1 の精密な行（`L/StandardSetSizeRelations.lean`）へ切り替え、行ごとの場合のファイルを接続し、実際の表と実入口で確かめた。基準 B_WORK と作業末の HEAD はともに `bd9836d450aff574711e0709f8777f1da8bf4191` である（git の書き込み操作はしていない）。`<repo>` は依頼された作業木、`<main-repo>` は取りまとめのリポジトリ、`L/` は `<repo>/formal/Benitoite/Release/Refinement/`、`S/` は `L/Surface/` の略である。lake は全て推論サーバの包み（`<main-repo>/private/tools/lean/remote-lake.sh claude …`、以下 `<remote-lake>`）で走らせた。

## 1. 四条件の結果

| 条件 | 結果 | 根拠 |
|---|---|---|
| (1) 参照先の切り替え | 済み | `L/StandardModelSignatures.lean` の `Primitive.provider` の6行を `StandardSetSizeRelations.withSignatures collectionProvider signatureBase.sat`（δ は `collectionProvider` のまま）、`Primitive.signature` の6行を `StandardSetSizeRelations.API.signature signatureBase.sat .size`・`.add`・`.remove`・`.union`・`.intersection`・`.difference` に替え、`StandardSetSizeRelations` を import した。制約の判定で署名を作る `L/StandardModelGeneral.lean` の `Primitive.signatureWith` の6行も同じ精密な署名（`API.signature sat …`）に替えた（`signatureWith_base` は `rfl` のまま通る）。6名は組込みの行なので、公開名の対応（`L/PublicNames.lean`）と本体の行（`L/StandardModelDeclarations.lean`）は変えない。p285（contains）・p287（empty）・p288（fromList）・p292（toList）は変えていない |
| (2) 実際の表の確認 | 済み | `L/StandardModelResponse.lean` の `setRelation_signature`（`(builtins P).sig api.name = some (API.signature signatureBase.sat api)`、6名とも `rfl`）、`setRelation_provider_delta`（6行の provider の δ が `collectionProvider.delta` と等しい、`rfl`）、6名の依存列を字面で書いた `example … := rfl` 6件。既定 build で検査 |
| (3) 応答の証明の接続 | 済み | 下層の `StandardSetSizeRelations.response` → `PureRow.setRelation`（`L/StandardModelCollectionRows.lean`）→ `collection_rows_of` の6行。入力の充足（`PureRow.Satisfiable.setRelation`）・形成（`scoped_setRelation`）・有限支持（`group6` の6行）を含め、既定 build が成功（第4節） |
| (4) 実入口の局所確認 | 済み | `S/SetSizeRelationEntryExamples.lean`（新規）の `#guard` 24件が全て真（第2節）。受理13件・拒否11件。依頼文が名指しした「`Set.add` の結果は常に n+1」「union は和に等しい」「difference は S(b) 以下」の主張の拒否と、逆変の位置の対照（スロットを参照する篩を callback の引数に置く形）を含む |

### R40.33 の期待との照合

units.md の R40.33 の行（「同じ形（6行）。上下限だけ（union ≤ n+k 等）」）と群 F の「起こりやすい弱め方: Lean の行より強い等号を付ける」は、今の Lean の判定と一致した。add の結果について二枝と `n ≤ S(r) ≤ n+1` の主張は受理され、常に n+1・常に n の主張は拒否された。remove の結果について `S(r) ≤ n` と `n−1 ≤ S(r)` は受理され、常に n−1 の主張は拒否された。union は和以下・両入力以上・三つの連言（左から積む形）が受理され、和に等しいという主張は拒否された。intersection は両入力以下・b 以下が受理され、a に等しいという主張は拒否された。difference は a 以下が受理され、b 以下は拒否された。**食い違いは無い。** 24件とも初回の評価で真だった（期待と外れた行は無い）。

取りまとめの判断（06x1 の申し送りの 1・2）に従い、union の下限は保ち、署名の連言は 06x1 の右結合のままにした。利用者が書く `p and q and r` は処理系の篩の写しと同じく左から積んだ形で入力し（(d 全体)）、実入口は結合の向きの違いに関わらず受理した（実入口の論理は前提と目標を正規化して扱うため）。署名そのものの字面（右結合）は (2) の `example` で固定した。

## 2. 実入口の入力（R40.33 の `refinement_domains` と同じにする入力）

各入力は `S/SetSizeRelationEntryExamples.lean` の定義の注釈に同じ表層の形を書いた。全て `main` を持たない関数の定義だけの入力であり、Rust の行では既存の行と同じく `function main() -> Unit` を足してよい（受理・拒否に影響しない）。実引数は全て局所の名前か呼び出しで、括弧を付けていない。拒否は型検査の `rejected`（打ち切りの `unknown` ではない）に限って数える。`Set.size(s) - 1` は処理系の篩の写しと同じく `S(s) + (-1)`（`.add … (.integer (-1))`）で書いた。Set の組込みは型引数 `[Integer]` で呼ぶ。

| 名前（`#guard` の表示） | 入力 | 判定 | Lean の定義 |
|---|---|---|---|
| (a) | `function count(s: Set[Integer]) -> Integer{r \| r = Set.size(s)}` / `return Set.size(s: s)` | 受理 | `sizeSignature`（p291） |
| (a 対照) | (a) の戻り値の篩を `r = Set.size(s) + 1` にした形 | 拒否 | 同上 |
| (b) | `function put(s: Set[Integer], x: Integer) -> Set[Integer]{r \| Set.size(r) = Set.size(s) or Set.size(r) = Set.size(s) + 1}` / `return Set.add(s: s, x: x)` | 受理 | `addSignature`（p284） |
| (b 範囲) | (b) の戻り値の篩を `Set.size(s) <= Set.size(r) and Set.size(r) <= Set.size(s) + 1` にした形 | 受理 | 同上 |
| (b 対照) | (b) の戻り値の篩を `Set.size(r) = Set.size(s) + 1` にした形（「`Set.add` の結果は常に n+1」） | 拒否 | 同上 |
| (b 対照2) | (b) の戻り値の篩を `Set.size(r) = Set.size(s)` にした形 | 拒否 | 同上 |
| (c) | `function drop(s: Set[Integer], x: Integer) -> Set[Integer]{r \| Set.size(r) <= Set.size(s)}` / `return Set.remove(s: s, x: x)` | 受理 | `removeSignature`（p290） |
| (c 下限) | (c) の戻り値の篩を `Set.size(s) - 1 <= Set.size(r)` にした形 | 受理 | 同上 |
| (c 対照) | (c) の戻り値の篩を `Set.size(r) = Set.size(s) - 1` にした形 | 拒否 | 同上 |
| (d) | `function join(a: Set[Integer], b: Set[Integer]) -> Set[Integer]{r \| Set.size(r) <= Set.size(a) + Set.size(b)}` / `return Set.union(a: a, b: b)` | 受理 | `unionSignature`（p293） |
| (d 下限) | (d) の戻り値の篩を `Set.size(a) <= Set.size(r) and Set.size(b) <= Set.size(r)` にした形 | 受理 | 同上 |
| (d 全体) | (d) の戻り値の篩を `Set.size(a) <= Set.size(r) and Set.size(b) <= Set.size(r) and Set.size(r) <= Set.size(a) + Set.size(b)`（左から積む `(p and q) and r`）にした形 | 受理 | 同上 |
| (d 対照) | (d) の戻り値の篩を `Set.size(r) = Set.size(a) + Set.size(b)` にした形（「union は和に等しい」） | 拒否 | 同上 |
| (e) | `function meet(a: Set[Integer], b: Set[Integer]) -> Set[Integer]{r \| Set.size(r) <= Set.size(a) and Set.size(r) <= Set.size(b)}` / `return Set.intersection(a: a, b: b)` | 受理 | `intersectionSignature`（p289） |
| (e 片側) | (e) の戻り値の篩を `Set.size(r) <= Set.size(b)` にした形 | 受理 | 同上 |
| (e 対照) | (e) の戻り値の篩を `Set.size(r) = Set.size(a)` にした形 | 拒否 | 同上 |
| (f) | `function minus(a: Set[Integer], b: Set[Integer]) -> Set[Integer]{r \| Set.size(r) <= Set.size(a)}` / `return Set.difference(a: a, b: b)` | 受理 | `differenceSignature`（p286） |
| (f 対照) | (f) の戻り値の篩を `Set.size(r) <= Set.size(b)` にした形（「difference は S(b) 以下」。S23 にない上限） | 拒否 | 同上 |
| (g) | `function grown(s: Set[Integer], x: Integer) -> Integer{v \| v <= Set.size(s) + 1}` / `return Set.size(s: Set.add(s: s, x: x))` | 受理 | `sizeSignature`・`addSignature`（入れ子の呼び出し） |
| (g 対照) | (g) の戻り値の篩を `v <= Set.size(s)` にした形 | 拒否 | 同上 |
| (h) | `function joinTo(a: Set[Integer], b: Set[Integer], f: function(value: Set[Integer]{v \| Set.size(a) <= Set.size(v)}) -> Integer) -> Integer` / `return f(value: Set.union(a: a, b: b))` | 受理 | `unionSignature`（逆変の位置） |
| (h 対照) | (h) の callback の引数の篩を `Set.size(v) = Set.size(a) + Set.size(b)` にした形 | 拒否 | 同上 |
| (i) | `function grow(s: Set[Integer], x: Integer, f: function(value: Set[Integer]{v \| Set.size(v) <= Set.size(s) + 1}) -> Integer) -> Integer` / `return f(value: Set.add(s: s, x: x))` | 受理 | `addSignature`（逆変の位置） |
| (i 対照) | (i) の callback の引数の篩を `Set.size(v) = Set.size(s) + 1` にした形 | 拒否 | 同上 |

実入口の設定は `S/MapSizeRelationEntryExamples.lean`（R40-L.05x2）と同じであり、宣言は合成プログラム（`StandardModel.program []`）の構成子と公開名の表から引き、組込みの表は `.standard (StandardModel.program [])` である。違いは許容の判定 `admitsDec` だけで、6名で型引数がちょうど一つ、かつそれが Integer のときだけ真とした（各署名の許容は `ts.length = 1` と鍵の制約。Integer は鍵の制約を満たす（`integer_sat`）ので、この判定は許容の健全性の向きに収まる）。論理の証明書は、問い合わせごとに探索した候補のうち核の `Certificate.check` を通ったものだけを渡し、通らなければ none にする。探索は前例と同じ（二つ・三つの事実の線形結合、論理和の枝ごとの場合分け、List の長さの非負の葉 `measureNonnegative`）であり、Set の大きさの非負の葉を含め受理を広げる葉を足していない。

既定 build の出力（`#guard` の評価の表示。各行の頭の `info: Benitoite/Release/Refinement/Surface/SetSizeRelationEntryExamples.lean:<行>:7: ` を省いた）:

```text
ℹ [2546/2561] Built Benitoite.Release.Refinement.Surface.SetSizeRelationEntryExamples (131s)
(a) size の結果が S(s) に等しい受理: true
(a 対照) size の結果が S(s) より1多いという主張の拒否: true
(b) add の結果の大きさの二枝の受理: true
(b 範囲) add の結果の大きさが n 以上 n+1 以下である受理: true
(b 対照) add の結果は常に n+1 という主張の拒否: true
(b 対照2) add の結果は常に n という主張の拒否: true
(c) remove の結果の大きさが n 以下である受理: true
(c 下限) remove の結果の大きさが n-1 以上である受理: true
(c 対照) remove の結果は常に n-1 という主張の拒否: true
(d) union の結果の大きさが和以下である受理: true
(d 下限) union の結果の大きさが両入力以上である受理: true
(d 全体) union の上下限の三つの連言（左から積む形）の受理: true
(d 対照) union は和に等しいという主張の拒否: true
(e) intersection の結果の大きさが両入力以下である受理: true
(e 片側) intersection の結果の大きさが b 以下である受理: true
(e 対照) intersection は a に等しいという主張の拒否: true
(f) difference の結果の大きさが a 以下である受理: true
(f 対照) difference は b 以下という主張の拒否: true
(g) 追加した集合の大きさが n+1 以下である受理: true
(g 対照) 追加した集合の大きさが n 以下という主張の拒否: true
(h) union の結果を a 以上を要求する callback へ渡す受理: true
(h 対照) union の結果を和に等しいことを要求する callback への拒否: true
(i) add の結果を n+1 以下を要求する callback へ渡す受理: true
(i 対照) add の結果を常に n+1 を要求する callback へ渡す拒否: true
```

## 3. 直したファイルと理由

| ファイル | 内容と理由 |
|---|---|
| `L/StandardModelSignatures.lean` | 条件 (1)。6行の provider と signature を切り替え、`StandardSetSizeRelations` を import |
| `L/StandardModelGeneral.lean`（依頼の5ファイルの外、追随） | `Primitive.signatureWith`（制約の判定 sat で行の署名を作る関数。`RowLookup.sig` と `signatureWith_base` が読む）の6行を精密な署名へ替えた。替えないと `signatureWith_base`（`row.signatureWith signatureBase.sat = row.signature`、`rfl`）が成り立たない。Set の行は鍵の制約を読む28行に入る（前例 R40-L.05x2 の Map と同じ追随）。主な言明・既存の定理の結論は変えない |
| `L/StandardModelCollectionRows.lean` | 条件 (3)。`PureRow.setRelation`（δ は通常の行と同じ `collectionDelta`、応答は下層の全入力の `StandardSetSizeRelations.response`）を足し、`collection_rows_of` の6行を接続 |
| `L/StandardModelCollectionInputs.lean` | `PureRow.Satisfiable.setRelation`（型引数 Integer と空の集合。add・remove は整数1、集合演算は二つ目の空の集合も）を足し、`collection_inputs` の6行を接続。一回目の単一ファイルの検査で `ground` の値が決まらない誤り（`?m = inhabitant …` の未解決）が出たので、`ground` の型を明示して直した（Map の版では期待の型が値を決めていた） |
| `L/StandardModelScoped.lean` | `scoped_setRelation`（形成・kind・sort・範囲）を足し、`sig_scoped` の6行を接続 |
| `L/SurfaceStandardSupport.lean` | `group6` の6行の有限支持を、R40-L.05x2 の p273〜p278 と同じ証明に替えた。もとの `support001`・`support016` は他の行が使うので残した（使われなくなった補題は無い） |
| `L/StandardModelResponse.lean` | 条件 (2)。実際の表の署名・依存列・provider の δ の確認 |
| `S/SetSizeRelationEntryExamples.lean`（新規、367行。SHA-256 `7cd0df09a00be8e5abf79399192a2d6c3116901997272a3cd8ef9bc62c369262`） | 条件 (4)。実入口の `#guard` 24件 |
| `<repo>/formal/Benitoite.lean`（1行追加） | 新しい例のファイルを既定 build へ入れる import |
| [axioms.lean](axioms.lean)（新規） | A-L の監査 |
| 本書 | 記録 |

`L/PublicNames.lean`・`L/StandardModelDeclarations.lean`・`L/StandardModelProgram.lean`・`L/StandardModelWellFormed.lean` は、6名が本体の行でなく組込みの行なので変えていない。06x1 の申し送りで挙げた追随の候補のうち、`StandardModelPrimitiveLookup.lean`（名前の lookup の `rfl` だけ）・`StandardSignatureExamples.lean`（通常の `SetAPI` 自体の例）・`S/PredicateSimulationSetProviders.lean`（δ の対応だけ）・`S/PredicateStandardSupport3.lean`（`support_set` が定義の展開で精密な署名の支持も示す）・`StandardCollectionExamples.lean`・`StandardCollectionResponse.lean`・`StandardMapSet.lean` は、変えずに既定 build を通った（`S/PredicateStandardSupport3` 9.5秒、`S/PredicateSimulationSetProviders` 2.9秒で再検査され成功）。`S/` の規則のファイル、既存の通常の行（`StandardCollectionModel`・`StandardCollectionResponse`・`StandardMapSet`）は変えていない。

## 4. 検査

全て `<repo>/formal/` で実行した。

```sh
LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks \
  <main-repo>/private/tools/lean/remote-lake.sh claude <引数>
```

| 検査 | 引数 | 結果（包みの記録） |
|---|---|---|
| 開始時の既定 build | `build`（`/usr/bin/time -l`） | `sync=1 run=0 rc=0`。サーバの作業木ごとの `.lake` は前の単位の build のまま最新であり、作り直しは無かった |
| Signatures | `env lean -M 12288 Benitoite/Release/Refinement/StandardModelSignatures.lean` | `sync=1s run=19s rc=0` |
| 行ごとの場合の4ファイルと Response | `build …StandardModelResponse …StandardModelCollectionRows …StandardModelCollectionInputs …StandardModelScoped …SurfaceStandardSupport` | `sync=1s run=581s rc=1`。`StandardModelCollectionInputs` だけが失敗（上の `ground` の誤り）。他は成功 |
| CollectionInputs（失敗の確認） | `env lean -M 12288 …/StandardModelCollectionInputs.lean` | `run=10s rc=1`、`774:63: error: unsolved goals … ⊢ ?m.17 = inhabitant (Ty.base BaseTy.integer).set` |
| CollectionInputs（修正後） | 同上 | `sync=1s run=11s rc=0` |
| 途中の既定 build | `build`（`/usr/bin/time -l`） | `Build completed successfully (2561 jobs).`、`sync=0s run=636s rc=0`、外側 636.77 秒 |
| 作業末の既定 build | `build`（`/usr/bin/time -l`） | 次の小節 |
| A-L | `env lean -M 12288 <repo>/docs/…/r40/r40-l.06x2/axioms.lean`（絶対パスで渡した） | 第5節 |

途中の既定 build の主なファイルの所要（同じ出力の行）: `StandardModelCollectionInputs` 44秒、`SurfaceStandardSupport` 64秒、`S/SetSizeRelationEntryExamples` 131秒、`S/PredicateStandardSupport3` 9.5秒、`S/PredicateSimulationSetProviders` 2.9秒。Signatures・General・Rows・Scoped・Response はその前の部分の build で作られた（成功したモジュールは lake が保存し、既定 build で再利用した）。変えたファイルは、既定 build の出力の警告の再表示（`Replayed` の86行）に一つも現れない。変えたファイルの警告は無い。

### 作業末の既定 build と A-L

作業末の既定 build は一度実行し、既定の全対象が成功した（途中の build の後にソースを変えていないので、作り直しは無い）。

```sh
/usr/bin/time -l env LAKE_LOCK_DIR=<main-repo>/work/m014/r40-lean/locks \
  <main-repo>/private/tools/lean/remote-lake.sh claude build
```

```text
Build completed successfully (2561 jobs).
[remote-lake] host-wait=1s
[remote-lake] sync=0s run=1s rc=0 host=mpgz690edgew
        1.38 real         0.05 user         0.10 sys
            10371072  maximum resident set size
```

外側の所要は1.38秒、終了は0である。作り直しを含む途中の既定 build は外側636.77秒・終了0だった。build はサーバで実行したので、Lean の最大常駐量は分からない（手元の `/usr/bin/time -l` の値 10,371,072 バイトは ssh の包みのもので、Lean の値ではない）。

A-L は作業末の build の後に一度実行した。外側の所要は1.60秒（`sync=1s run=0s rc=0`）、終了は0である。

## 5. 公理と言明の監査

新しい公理・信頼条件は無い。主な言明（`Typing.lean`・`MainStatements.lean`・`MainTheorems.lean`・`MainEffects.lean`・`Adequate.lean`・`Admissible.lean`）と `S/` の規則のファイル、既存の定理の結論は変えていない（これらのファイルの差分は無い。`S/` の差分は新しい例のファイルだけ）。触るファイルの外の追随は `L/StandardModelGeneral.lean` の `Primitive.signatureWith` の6行だけで、定義の参照先の切り替えであり、定理の言明は変えていない。

```text
git diff --check: 出力なし（終了0）
差分と新しいファイルの sorry・admit・axiom・unsafe・native_decide・implemented_by・extern: 0件（grep の終了1）
共通指示10の Rust の追加行: 0件（Rust の差分は無い）
```

[axioms.lean](axioms.lean) の31件（下層の `response`・`withSignatures_sig`・`withSignatures_delta`、`Primitive.provider`・`Primitive.signature`・`Primitive.signatureWith`・`signatureWith_base`、新しい `PureRow.setRelation`・`PureRow.Satisfiable.setRelation`・`scoped_setRelation`・`setRelation_signature`・`setRelation_provider_delta`、合成表の `collection_rows_of`・`collection_inputs`・`sig_scoped`・`response_assumptions`・`core_bodies_typed_of`・`program_typed`、`StandardSupport.primitive`・`PredicateSimulation.fixed_pure_response`、主な定理11件と `checkProgramAccepted_sound`）を、作業末の build の後に実行した。監査ファイルの名前の列と出力の名前の列、出力中の公理名の集合を Python で照合した。

```text
names match: True 31 31
axioms used: ['Classical.choice', 'Quot.sound', 'propext'] subset: True
errors: 0
```

実入口の例のファイルの末尾の `#print axioms`（`size_lookup`・`certifiedInput`・`accepted`・`rejected`）も、既定 build の出力で同じ三公理の範囲だった。

## 6. 試験の作成時の関門

共通指示8に従い、test-audit の四つの問いを文のまま写し、今回の適用を記す。Rust の試験は追加・変更していない。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 実入口 `checkProgramAccepted` が合成表の p291・p284・p290・p293・p289・p286 の精密な署名を読み、大きさの関係を使うプログラムを受理し、関係を越える主張を `rejected` で断ること。実際の表の `example … := rfl` は、合成表が返す依存列が6名の精密な形（add・remove の二枝の順、`S(s) + (-1)` の形、union の右結合の三つの連言）であることを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 参照先が通常の署名に戻る（受理の行が落ちる）、篩の変数の番号を取り違えて a と b を入れ替える（(e 片側)・(f)・(f 対照)・(h) の対が落ちる）、add・remove の述語を一方の等号に強める（(b 対照)・(c 対照) は通るが (b)・(b 範囲)・(c)・(c 下限) の片方が落ちる）、union を和の等号に強める・下限を落とす（(d 対照)・(d 下限)・(h) が落ちる）、検査器が結果の篩を事実に入れない・入れ過ぎる（受理または拒否が落ちる）、callback の引数の位置で篩を逆向きに扱う（(h)・(i) の対が落ちる）。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の実入口の例に Set の組込みを呼ぶものは無い。下層の応答の定理（R40-L.06x1）は実入口の表の参照を確かめない。受理の各行に同じ定義から作る拒否の対照を置き、準備（宣言表・証明書の探索）は一つのファイルの中で共有した。Map の例と準備の処理が重なるが、前例の準備は非公開の定義なので、公開範囲を広げずに写した（R40-L.03b2・05x2 と同じ判断）。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。実入口の関数をそのまま呼び、追加の定理は合成表の行の証明そのものである。

## 7. 計画との対応と申し送り

- 依頼文の写しと `units-lean.md` の R40-L.03b〜.06 の節、units.md の群 F の R40.33 の行は一致した。依頼文の「5ファイルの行ごとの場合の接続」は `StandardModelSignatures`・`StandardModelCollectionRows`・`StandardModelCollectionInputs`・`StandardModelScoped`・`SurfaceStandardSupport` であり、実表の確認は `StandardModelResponse` に置いた（R40-L.05x2 と同じ）。`git grep -l "case p291 =>" formal/` などの6名の数え直しは 06x1 の申し送りと同じ4ファイル（参照先の `StandardModelSignatures.lean` を除く）だった。
- 触るファイルの外の追随は `StandardModelGeneral.lean` の `Primitive.signatureWith` の1件で、取りまとめの補足の範囲（主な言明・公理・信頼条件・既存の定理の結論を変えない追随）に収まる。
- 作業末の検査は取りまとめの補足に従い、既定の `lake build` と A-L とした。共通指示の `check.sh --level work`、Rust の試験、全比較は実行していない。標準のソースを変えていないので `gen_skill` は対象外である。
- 控えを `R40-L.06x2-01.patch`（参照先と行ごとの場合を書いた時点）・`-02.patch`（入力の充足の修正と例のファイル）・`-03.patch`（最終）として指定の checkpoint に置いた。新しいファイルは未追跡なので、控えは `git diff <B_WORK> -- formal` に `git diff --no-index /dev/null <新しいファイル>` を足して作った（`-01` は例のファイルを書く前）。改造の記録は控えに依存しない。
- 所要: 包みの記録で、開始時の build（21:16）から A-L（21:41）まで約25分だった。見込み（45〜75分）の範囲に収まった。最も長いのは途中の既定 build（636秒）と行ごとの場合の部分の build（581秒）である。
- **R40.33（Rust）への申し送り**:
  - `refinement_domains` の行は第2節の24入力と同じにする。署名の表の試験は Lean の定義名 `StandardSetSizeRelations.sizeSignature`・`addSignature`・`removeSignature`・`unionSignature`・`intersectionSignature`・`differenceSignature` と、`L/StandardModelResponse.lean` の依存列の字面（add・remove は `or` の左が `S(r) = S(s)`、右が `S(r) = S(s) + 1`・`S(r) = S(s) + (-1)`、union は `S(a) <= S(r) and (S(b) <= S(r) and S(r) <= S(a) + S(b))` の右結合、intersection は `S(r) <= S(a) and S(r) <= S(b)`、difference は `S(r) <= S(a)`）で書く。
  - 取りまとめの判断のとおり、標準の宣言の union の篩は括弧を明示して右結合（`a and (b and c)`）に合わせる。処理系の篩の写しが括弧付きの連言を `Pred::And(a, Pred::And(b, c))` に写すことを、署名の表の試験で確かめる（Lean の側は本単位で字面を固定した。Rust の側は本単位では実行していない）。利用者のプログラムの左から積む連言（(d 全体)）は、実入口が受理することを Lean で確かめた。
  - 受理の境界（P1）: (b 対照)（常に n+1）・(b 対照2)（常に n）・(c 対照)（常に n−1）・(d 対照)（和に等しい）・(e 対照)（a に等しい）・(f 対照)（b 以下）は Lean の実入口が断る。Rust の宣言が等号に強めるか上限を足すとこれらを受理して Lean の受理の範囲を越えるので、Rust でもこれらを拒否の行に置き、受理するなら止めて報告する。
