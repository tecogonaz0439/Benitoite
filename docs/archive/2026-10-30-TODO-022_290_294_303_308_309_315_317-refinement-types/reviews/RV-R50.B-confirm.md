# RV-R50.B の処置の確認

2026-11-21。確認者は Claude Opus 5.5 のサブエージェント（文脈なし）。対象は作業木 `<repo>-r40`（`m014/r50.B`、HEAD `9b3dababbf193ffb881fac90d0168b488d97d11e`）、処置の前の群 B は `797611b53`、差分は `git diff 797611b53 HEAD` の 28 ファイルである。「改造」は `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/` を指す。

cargo・lake・台本は走らせていない。Lean のビルド・`#guard`・公理と、Lean の実行ファイルの局所照合は、R50-L.Bfix と R50.Bfix の results.md の記録に拠る。処理系の振る舞いは、ビルド済みの `<repo>-r40/target/debug/benitoite check` に、セッションの一時ディレクトリに置いた入力を与えて確かめた。処置は処理系の本体（`crates/benitoite/src`）を変えていない（差分 0）。ファイルと git の状態は変えていない。

## 判定

**処置は可**。

中-1〜中-3・軽-1〜軽-5 は、取りまとめの判断（中-1 は Lean をそろえる、中-2 は TODO-360 への登録）に照らしてすべて閉じた。Lean の `E_PartialCon` は通常と範囲を開いた側の規則・推論・案内の検査・脱糖・束縛位置の検査・改名・交換の変換で新しい読み方にそろい、処理系の書き手と一致する。主な定理の宣言は差分に出ず、公理は許された三つの外に増えていない（記録）。受理を広げる経路と、処理系だけが受理する構成子の部分適用の形は見つからなかった。新しい所見は軽 4 件と情報 3 件で、重と中は無い。

## 所見ごとの状態

| 所見 | 状態 | 確かめた内容 |
|---|---|---|
| 中-1 | 閉じた | 下の「中-1 の確認」 |
| 中-2 | 閉じた | docs/todo の TODO-360（`13a8e8c`）に再現の入力と確かめることがある。R50.06 の記録の該当文は「終了 3、E0514 は出ない」に直った。手元の再現も終了 3 で一致した。レビューの案にあった E0514 の文言（`incompatible failure types Integer and Integer`）は TODO-360 に書かれていない（軽-N3） |
| 中-3 | 閉じた | `Input.operationProgram` が `dataTypes` から構成子名を宣言順に `dataConstructors` へ渡す。`nicknameAccessor` の `#guard` を足し、Rust の書き出しから取り出した `Person.nickname` の `desugarDiff` が比較 1・不一致 0 になった（記録）。R50.05 の記録は「R50.18 で直す」のままである（情報-N1） |
| 軽-1 | 閉じた | R50-L.03b と R50-L.04 の記録の `work/`・`private/` の名指しが `R50_LOCK_DIR`・`R50_LOCKED_LAKE` に置き換わった。差分の追加行に手元の絶対パス・`work/`・`private/`・別機の名前は無い |
| 軽-2 | 閉じた | 両側の `E_Lam` のコメントが「引数型は先行する引数の下、結果型と潜在効果は全引数の下」になった |
| 軽-3 | 閉じた | 01-12 の穴と明示ラムダの段落に「理由:」が付いた。corpus 18・17 の読み方の段落は 07-04「交換の形式の版」へ移り、01-spec に交換の版の記述は残っていない（01-12 の既存の交換の記述は処置の範囲外）。07-04 の 807・811 行などの「corpus 17 だけを受理」は残るが、レビューのとおり R50.20 と D10 の割り当てである |
| 軽-4 | 閉じた | 02-05「出力」の表に `TypeckOutput::alias_declarations` の行が加わり、`AliasDeclTypes` の二つの欄（宣言順の値引数、宣言の番号で保持する展開済みの本体）と一致する。同じ構造体の `alias_types` は表に無い（軽-N4） |
| 軽-5 | 閉じた | `named.rs` に `reorderedHoles`（宣言順 `n, m, x` を穴順 `m, n, x` で部分適用）と `dependentArgument` を足した。期待の番号（`x` の篩で `n` が 1・`m` が 2、核の実引数 `[1, 2, 0]`、明示ラムダの第二引数で `n` が 1・結果で 2）を手で辿って正しいと確かめた。両定義は Lean の実入口と独立脱糖の局所照合（18 定義）に通り、前方の穴・未束縛の番号・前方の引数の負例も拒否された（記録） |

### 中-1 の確認

- **読み手の一致**: 規則（`Rules.lean`・`OpenSurface.lean` の `E_PartialCon`）は前提 `paramsIndependent args.holeTypes 0 = true` を足し、関数の型・注釈・引数文脈・部分型の文脈を `outerParams args.holeTypes 0` で作る。推論（`CheckInfer`・`CheckOpenInfer` の `inferPartialConFuel`）は同じ判定で `partial constructor hole depends on an earlier hole` を返し、案内の検査（`CheckNoRangeClauses`・`CheckOpen`）は `allChecks` に同じ判定を加えた。脱糖は核の `lam` の引数型を `outerParams` にした。`Expr.Scoped` は構成子の穴を `holes := some 0` で数え、`SourceRename.rewriteHoleArgs` は `partialCall` と同じく `upRen k ξ` で穴の型を改名する。交換の変換（`Convert.lean` の `toSurface`）も同じ判定で断るので、実入口と独立脱糖の両方で先行する穴への参照が拒否される。ほかに `partialCon` を辿る箇所（`SurfaceCheck/Walk`・`Interval/*`・`RangeMap`・`PredicateCalls` など）は番号を付け替えないので、読み方の変更の影響を受けない。
- **書き手との一致**: 書き手の `annotate_partial_call` は構成子の穴の型を `telescope(f, false)`（先行する束縛の下）で書き、`!f.is_dependent()` を表明する。Lean は同じ番号を先行する穴の下で読み、非依存を確かめて外側へ戻すので、外側の値への参照の番号が一致する。依存する構成子の穴は、書き手では試験の panic、Lean では拒否になり、黙って食い違う経路は無い。
- **証明**: 両側の `partialCon_step`・`partialCon_core`・`HasTypeQ.desugar`・`scoped_ranges`／`scoped`・`rebuild` は、`E_PartialCon` の場合を新しい規則へ接続しただけで、言明の差分は規則の引数の一つ増加と `outerParams` への置き換えである。既存の `outerParams_length`・`outerParams_support`・`outerHoleTypes_scoped` を使い、新しい補題・公理・`sorry` は無い。主な定理（進行・保存・エフェクトの健全性・脱糖の型の保存・プログラム型検査と全プログラム受理の健全性）の宣言の行は差分に出ない。
- **旧の保証の対応**: R50-L.Bfix の「旧の保証と対応」の表が `E_PartialCon`・`partialCon_core`・`partialCon_step` ほかを挙げる。消えた補題は無い。定義 `Expr.Scoped` と `rewriteHoleArgs` の変更は「変更したファイル」の表にだけあり、対応の表には無い（軽-N2）。
- **受理の広さ**: Lean の実入口の例は、外側を参照する二穴の正例（通常と範囲を開いた側）、篩 `v = 7` の欄へ 8 を渡す負例、一番目の穴の未束縛の番号の負例、二番目の穴が一番目を参照する負例を持つ。基準の `surfaceCheck` が旧の番号の組を受理し、新しい番号の組を拒否した対照もある（記録）。既存の `#guard` の期待を変えた行は無く、消えた `#guard` は 0 行である。補助の `prepareEntry` などに足した既定値付きの引数は、既存の呼び出しの入力を変えない。

### 処理系の探り

構成子の部分適用が依存する穴か外側を参照する穴を持つ形に処理系が到達するかを確かめた。

| 入力 | 処理系 | 判断 |
|---|---|---|
| `Two.Two(_, _)` を依存列 `function(arg1: Integer, arg2: Integer{v \| v > arg1}) -> Two[Integer]` として返す（直接と束縛を経由） | 受理 | 穴の型は `Integer` で記録される（R50.Bfix の書き出しの確認と同じ）。逆変で依存列の型へ入る。Lean は `fn` の正規化と `TelLe` で受理するはずである（未実行） |
| スロットを参照する篩を引数の位置に置く `takes(n: 3, callback: Two.Two(_, _))`（`arg2: Integer{v \| v > arg1 + n}`）、`apply(n: 3, callback: Box.Box(_, _))`（両穴が `v = n`） | 受理 | 同上。構成子の穴は基の型なので、明示ラムダの `contravariant` と同じ形になる |
| 穴と結果に外側の `n` を参照する篩を書いた `Two.Two(_, _)`、固定実引数付きの `Two.Two(n, _)`・`Three.Three(_, n, _)` | E0474 | 処理系の側が狭い。P1 に当たらない |
| 結果が穴を参照する `function(arg1: Integer) -> Two[Integer{v \| v = arg1}]` | E0474 | 同上 |
| 依存する欄を持つ record の構成子の部分適用 `Span(low: _, high: _)` | E0204（record の構成子の部分適用は書けない） | 構成子の引数型が値引数に依存する経路は、data の構成子にも record にも無い |
| 値引数を持つ別名を穴の型に使う `function(arg1: AtLeast(n), arg2: AtLeast(n)) -> Box[Integer]` | 受理 | 穴の型は基の型になると読む。書き出しは走らせていない |

## 新しい所見

重と中は無い。

### 軽

- **軽-N1 群 B のレビューの第5節の提案（注釈の位置の `Image::Dropped`）が処置にも記録にも無い**: `exchange.rs` 1491 行の `refined_ty` は、署名でない位置で文脈の外の局所を参照する篩を `Dropped` として基の型にする。レビューは、明示ラムダと穴の注釈の位置で落とすと Lean が本体を弱い契約で検査するので、中-1 と同じ単位で明示の失敗にする案を示した。処置の二単位と取りまとめの判断のどちらにも扱いが無い。到達しないと読めるが、確かめた記録も無い。修正の案: 注釈の位置（`lambda_annotation` から呼ぶ `telescope(f, false)`）で `Dropped` を表明の失敗にするか、扱わない判断を群 B の記録に残す。
- **軽-N2 R50-L.Bfix の「旧の保証と対応」の表に、`Expr.Scoped` と `SourceRename.rewriteHoleArgs` の定義の変更が無い**: 構成子の穴の束縛位置の数え方（`none` から `some 0`）と改名（`ξ` から `upRen k ξ`）は、性質 1 の前提と脱糖後の整形式性の意味を変える。「変更したファイル」の表には一文があるが、対応の表に行が無い。修正の案: 二つの定義の旧の意味（穴の型を外側で数える）と新しい意味、それを使う `scoped_ranges`・`scoped` の対応を表に一行ずつ足す。
- **軽-N3 TODO-360 に E0514 の文言が無い**: レビューの中-2 の案は、穴が Fail の型を参照する部分適用で出る `incompatible failure types Integer and Integer in one effect set` の不自然さを同じ項目に書くとした。TODO-360 は明示ラムダの終了 3 だけを書く。修正の案: TODO-360 に部分適用の入力と文言を一段落足すか、別の項目にする。
- **軽-N4 02-05「出力」の表に `alias_types` が無い**: `TypeckOutput` のコメントは「各段へ渡す表は設計書 02-05「出力」で定める」と書くが、宣言だけの収集で残す `alias_types`（別名の束縛ごとの展開済みの型）の行は今も無い。レビューの軽-4 は「`alias_types` も含めて」と書いていた。修正の案: 同じ表に `alias_types` の行を加えるか、`alias_declarations` の行の値の欄で両者の違いを書く。

### 文書の小さな点（軽-N1〜N4 に含めない）

- 01-12 の新しい段落「直接の代数的データ構成子の部分適用では…」は、直前の段落の一般則（穴の型が先行する穴を参照すれば `dependentFn` を作る）の例外であるが、依存する場合に拒否することを明示せず、「理由:」も無い。「依存する場合は型付けしない。理由: 構成子の引数型は値引数に依存しないので、ソースから依存する穴は現れないためである。」の形にするとよい。
- 07-04「交換の形式の版」の新しい段落が、節の目的を述べる既存の段落（「交換の読者と独立入力の版・欄の契約を本節で定める」）より前にあり、【決定】の印も無い。目的の段落の後へ移すとよい。

## 情報

- **情報-N1 R50.05 の記録の申し送り**: R50.05 の results.md は今も「R50.18 でこの読者の接続と再照合を行う」と書く。直しは R50-L.Bfix で済み、R50.18 へは比較 1・不一致 0 の引き渡しになった。群 B の集約の記録で、R50.05 の完了条件「取得関数の差 0」が R50-L.Bfix で満たされたことを書くとよい。
- **情報-N2 構成子一覧の出どころの違い**: 実入口は `Materials.constructors`（`cons` の所属で列挙）、独立脱糖の `operationProgram` は `dataTypes` の宣言を名前で引く。書き出しが両方を同じ宣言順で作る限り一致する（07-04 の既存の記述「型表の dataDecls と corpus の dataTypes は…同じ宣言順から作る」）。全比較で食い違えば、ここを最初に疑う。
- **情報-N3 作業木の未追跡ファイル**: 作業木の根に未追跡の `pending-notes.md` がある。群 B の取り込みに含めないこと。

## 見た範囲と見なかった範囲

- 見た範囲: `git diff 797611b53 HEAD` の全 28 ファイル（Lean の規則・推論・案内の検査・脱糖・束縛位置・改名・健全性の証明の差分、`Convert.lean`、`UserRefinedEntryExamples.lean` の追加例、`named.rs` の追加、01-12・02-05・07-04 の差分、計画と各記録の差分）。書き手の `annotate_partial_call`・`lambda_annotation`・`refined_ty`、型検査器の `partial_telescope`、`Materials.program`、TODO-360。
- 見なかった範囲: Lean のビルド・`#guard`・公理と、Lean の実行ファイルの局所照合は走らせず、記録に拠った。上の表の Lean の受理（逆変の形）は規則の読み取りだけで、実行していない。書き出しを走らせていないので、別名を穴の型に使う形の記録の中身は未確認である。
