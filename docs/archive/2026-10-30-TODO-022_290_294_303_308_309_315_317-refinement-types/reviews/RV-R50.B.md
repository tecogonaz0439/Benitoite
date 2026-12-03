# RV-R50.B 群 B（型・宣言・脱糖）のレビューの報告

2026-11-21。レビューアは Claude Opus 5.5 のサブエージェント（文脈なし）。対象は作業木 `<repo>`（`m014/r50.B`、HEAD `8fa3a994da4884478ebf5c0c6b5162cca7be07f2`）、基準は群 A の受け入れ `561e7da2de02e51953c7762392b5edadd6fcefee` である。差分は `git diff 561e7da2d HEAD` の 65 ファイル。「改造」は `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/` を指す。

cargo・lake・台本は走らせていない。ビルド・`#guard`・公理の結果は各 results.md の記録に拠る。処理系の振る舞いは、ビルド済みの `<repo>/target/debug/benitoite check` に、セッションの一時ディレクトリに置いた入力を与えて確かめた。管理下の交換の JSON の走査には、作業木の外に置いた読み取りだけの Python を一つ使った。リポジトリと git の状態は変えていない。

## 判定

**条件付きで可**。

R50-L.03b は健全性の主な定理（進行・保存・エフェクトの健全性・脱糖の型の保存・実入口の健全性）の言明を変えず、消えた補題の保証はすべて新しい定義・補題か、規則の前提の形の変更で置き換わっている（第1節）。依存の判定は Bool の完全な判定であり、`shift_outerType` が非依存の側の型の移し直しを証明するので、判定の誤りが受理を広げる経路は無い。群 B の変更の後で、処理系だけが受理する形は見つからなかった（第2節）。

次を条件とする。中-1 は版の切替（R50.08c）の前、中-3 は R50.18 の起動の前に処置する。中-2 は docs/todo への登録と記録の訂正で足りる。

## 所見の数

| 重さ | 件数 |
|---|---|
| 重 | 0 |
| 中 | 3 |
| 軽 | 5 |
| 情報 | 5 |

## 1. R50-L.03b の健全性（見てほしい点 1）

### 規則の変更の読み取り

`Desugar.lean`・`Rules.lean`・`OpenSurface.lean`・`CheckInfer.lean`・`CheckOpenInfer.lean`・`CheckOpen.lean`・`CheckNoRangeClauses.lean` と、閉じた側・開いた側の健全性の証明の差分を読んだ。

- **明示ラムダ（`E_Lam`）**: 引数を `(hideConts Γ).extendMany ps` で順に束縛し、本体を結果 `r`・効果 `ε` で検査し、型を `lambdaTy` とする。`lambdaTy` は `lambdaIndependent` が真なら `fn ns (outerParams ps 0)`（結果と効果は外側へ戻す）、偽なら `dependentFn (signatureTel …)` である。`Ty.Annotation` は `lambdaTy` の結果に掛かるので、どちらの分岐でも形成を検査する。核の `lam_core` は二分岐を、`V_DependentLam`（依存）と `V_Lam`（非依存。`extendMany_outerParams`・`shift_outerType`・`shift_outerEffect` で文脈と型を移す）で閉じている。
- **部分適用の四規則**: 非依存の二規則（`E_PartialCallDirect`・`E_PartialCall`）は前提 `paramsIndependent args.holeTypes 0 = true` を足し、型を `outerParams` で外側へ戻す。依存の二規則は、旧の古典的な前提 `¬∃ r0 e0, …` を Bool の `lambdaIndependent … = false` に変え、`holeTel` を `signatureTel`、`bindParams (hideConts Γ) holeTypes` を `extendMany` に変えた。非依存の規則は結果を構文上 `r.shiftV m 0` の形で持つので、依存の規則（`lambdaIndependent = false`）と同じ式に二つの規則が当たることはない。
- **判定の正しさ**: `lambdaIndependent` は `renameFixed (shiftImage k)` による有限の判定である。真のときに型を外側へ戻して再びずらすと元に戻ることを `shift_outerType`・`shift_outerEffect` が示し、`lam_core` と `holeLam_shift` がこれを使う。したがって「先行の束縛を参照するのに非依存と判定する」誤りは証明の上で起きない。逆の「参照しないのに依存と判定する」誤りは、`dependentFn` の型が正規化で `fn` に畳まれる（`Ty.norm` の `.dependentFn t => Ty.foldFn …`）ので型付けを壊さず、受理を広げない。
- **形の場合分け**: 前方参照（最初の穴の型が後ろの穴を指す）は、後ろの穴が束縛されていない位置で読むので、外側の値か未束縛の番号にしかならない。`forwardHoles` の負例と、処理系の E0342・E0476（下表）がこれに当たる。二つの穴が互いに後ろを参照する形は、同じ理由で表せない。効果だけが依存する形（`effectLambda`）は Lean が受理し、処理系は断る（中-2）。Lean の側が広いので P1 には当たらない。

### 消えた補題と言明を変えた補題の保証の対応

| 旧の補題・定義 | 旧の保証 | 新の対応 |
|---|---|---|
| `Check.dependentCheck_sound`・`CheckOpen.dependentCheck_sound` | 検査器の Bool `dependentCheck`（`rawTyEq` による往復の比較）が真なら、規則の古典的な前提 `¬∃ r0 e0, ret = r0.shiftV k 0 ∧ eff = …` が成り立つ | 規則の前提を Bool の `lambdaIndependent holeTypes ret eff = false` に変え、検査器も同じ式 `!lambdaIndependent ps ret eff` を検査する（`CheckOpen.lean`・`CheckNoRangeClauses.lean` の `allChecks`）。証明は `by simpa using hdep` で前提を得る。古典的な条件との同値は `shiftImage_pair_iff` が `holeLam_shift` の中で使う |
| `Check.dependentCheck`（定義） | 上の Bool | 削除。`lambdaIndependent` に一本化 |
| `holeTel_support` | 旧の依存列（穴の型を外側の型としてずらした列）の支持 | `Check.signatureTel_support`（ずらさない依存列）、`Check.outerParams_support`、`Check.lambdaTy_support` |
| `holeTel`（定義） | 穴の型を外側から移した依存列 | `signatureTel`（先行の束縛の下の注釈をそのまま置く） |
| `holeLamDecide`・`holeLam_eq_decide`（`@[csimp]`） | 古典的な選択の `holeLam` と実行できる判定の一致 | `holeLam` 自体を Bool の判定で定義したので不要。実行と仕様は定義で一致する |
| `holeTel_body` | 穴を順に束縛した文脈の本体の型付けから、依存列の本体の型付け | `signatureTel_body` |
| `telBinders_holeTel` | 依存列の束縛の数 | `telBinders_signatureTel`（`Theorems.lean` から前のモジュールへ移した。言明は同じ） |
| `rangeTel_holeTel` | 範囲の具体化との可換 | `rangeTel_signatureTel` |
| `holeLam_shift`（言明を変更） | 結果と効果がずらした形なら `lam ns ps` | 前提 `paramsIndependent ps 0 = true` を足し、結論を `lam ns (outerParams ps 0)` にした |
| `holeLam_dependent`（言明を変更） | 古典的な前提から `dependentLam (holeTel …)` | Bool の前提から `dependentLam (signatureTel …)` |
| `lam_core`（言明を変更） | `Ty.fn` と `bindParams` の下の本体から核の型付け | `lambdaTy` と `extendMany` の下の本体から核の型付け。`OpenSurfaceBasicExpr.lean` から `OpenSurfacePartial.lean` へ移し、二分岐を証明 |
| `basic_val_lam_instR` | 範囲の具体化と `lam` の可換 | 既存の `lam_instR` を使う |
| `rangeCtx_extendMany` | 範囲の具体化と `extendMany` の可換 | 言明は基準と同じで、`OpenSurfaceHandlers.lean` から `OpenSurfaceBasicExpr.lean` へ移しただけである。申し送りの「言明を変えた」は誤り |

欠けは見つからなかった。主な定理の宣言の行は差分に出ない。`HasTypeQ` の規則が変わったので `desugar_typed` などの意味は新しい規則に従うが、結論は核の型付けのままである。公理は results.md の 76 件の照合（許された三つの外は 0 件）に拠る。

### 01-12 と Lean の一致

01-12 の 427 行と 467・474 行の段落は、`partialCall` と明示ラムダについて Lean と一致する。ただし 427 行は「穴の型は…前にある穴の束縛の下で読む」をプレースホルダ全般の規則として書いており、構成子の部分適用 `E_PartialCon` は旧の読み方のままである（中-1）。

## 2. P1 の探り（見てほしい点 2）

処理系に与えた入力と結果を示す。Lean の受理は、記録（R50.06・R50-L.03b の results.md）と規則の読み取りに拠る。

| 入力 | 処理系 | Lean の規則・記録 | 判断 |
|---|---|---|---|
| 名前付きの穴の順を入れ替えて、前の穴の型が後ろの穴を指す `target(x: _, n: _)`（返す型の注釈あり・なし、適用まで） | E0342 または E0476 | 前方参照は外側か未束縛の番号になり、`forwardHoles` が拒否 | 一致 |
| 宣言順 `(x, n: {v = x})` に対して `target(n: _, x: _)` | E0476 | 同上 | 一致 |
| 穴の順を宣言と入れ替え、三番目の穴が二つの穴を参照する `target(m: _, n: _, x: _)`（`x: {v = n + m}`） | 受理 | 規則上は受理（`x` の型で `n` が 1、`m` が 2） | 書き手の番号を確かめた試験が無い（軽-5） |
| 依存する引数を持つ明示ラムダ `lambda(n: Integer, x: Integer{v \| v = n}) -> Integer{v \| v = n}` | 受理 | `E_Lam` の依存の分岐で受理するはず | R50.06 の 15 定義に無い（軽-5） |
| 後ろの引数を参照する明示ラムダ | E0342 | 同上 | 一致 |
| 逆変の位置。依存列を持つ callback `function(a: Integer, b: Integer{v \| v > a})` に `b: Integer` のラムダ（広い）を渡す | 受理 | `fn` は正規化で `dependentFn` と変換でき、`TelLe.param` が逆変を与える | 規則上一致 |
| 同じ callback に `b: Integer{v \| v > a + 1}`（狭い）、結果を `v >= a` へ弱めたラムダ | E0474 | 拒否 | 一致 |
| スロットを参照する篩を引数の位置に置く `callbackTarget(n: 7, callback: …)`（`value: Integer{v \| v = n}`） | `Integer` を受理、`v = 8` を E0474 | R50.06 の `contravariant`・`narrow-callback` が受理・拒否 | 一致 |
| R50.06 の負例の元の形（ラムダの結果が 8、二穴の適用で `x: 8`） | E0474 | 拒否（記録） | 一致 |
| 固定の式に依存する穴の型 | E0476 | 規則上表せない | 一致 |

R50-L.03（値域外のリテラル）は、処理系の `ConstValue` が固定幅の Rust の整数（`Integer8(i8)`・`Byte(u8)`・`UnsignedInteger64(u64)` など）を持ち、直接の負号も `unsigned_abs` で書くので、範囲外の値を書き出せない（情報-3）。R50-L.04（閉包の外の data の変性）は、書き手が全 data の変性を `invariant` で書く（`exchange.rs` 152 行）ので、今の処理系の出力を断らない（情報-2）。R50-L.04a で断るようになった利用者の効果・操作の非 Top の範囲は、01-07 の 25 行が利用者のエフェクトに範囲引数を許さないので、処理系の出力に現れない。

## 中

### 中-1 構成子の部分適用の穴の型を、書き手は先行の束縛の下で、Lean は外側の文脈で読む

- **ファイルと行**: `crates/benitoite/tests/desugar_export/exchange.rs` 2913 行 `annotate_partial_call`。`formal/Benitoite/Release/Refinement/Surface/Rules.lean` 764 行、`OpenSurface.lean` 781 行の `E_PartialCon`。`Desugar.lean` の `.partialCon` の脱糖。01-12 の 427 行。改造 `r50/signatures.md` 105 行。
- **問題**: R50.06 は `annotate_partial_call` で、`partialCall` と `partialCon` の両方の `args[].hole.ty` を `lambda_annotation`（`telescope(f, false)`）の `params` で上書きした。`telescope` は各引数を先行の束縛の下で書き、`outer_params` を通さない。基準の書き手は穴の型を `node_ty(placeholder)`（外側の文脈）で書いていた。一方、L.03b は `E_PartialCon` を変えておらず、Lean は構成子の穴の型を `bindParams (hideConts Γ) args.holeTypes` と `.fn … args.holeTypes` で外側の文脈として読み、脱糖もそのまま核の `lam` の引数型にする。書き手の核の `lam` は `outer_params` で外側に戻すので、穴が二つ以上あり二番目以降の型が外側の値を参照する入力では、表層の番号が一つずつずれ、独立脱糖の核も書き手の核と食い違う。
- **根拠**: 01-12 の 427 行は穴の型の読み方をプレースホルダ全般に述べ、`signatures.md` 105 行は `partialCall.args[].hole.ty` だけを名指しする。同じ欄 `args[].hole.ty` の読み方が親の構成子で変わることは、どの文書にも書かれていない。到達するかは確かめていない。処理系は `apply2(f: Two.Two(_, _), x: x)`（`x: Integer{v | v < n}`、`T` を推論）を受理するが、穴の型が `n` を参照する形で記録されるかは、書き出しを走らせないと分からない。
- **修正の案**: 次のどちらかを群 B の補いで選ぶ。(a) 書き手の `partialCon` の分岐で `outer_params` を通して外側の文脈に戻し、01-12 と `signatures.md` に「構成子の部分適用の穴の型は外側の文脈で読む」と書く。(b) Lean の `E_PartialCon` を新しい読み方にそろえる。(a) は Lean の証明を変えずに済む。どちらでも、二つの穴が外側の値を参照する構成子の部分適用の正例を Rust の書き出しから作って比較するか、到達しないなら書き手で外側の参照を明示の失敗にする。

### 中-2 潜在効果だけが引数に依存する明示ラムダで、処理系が内部の誤り（終了 3）になる

- **ファイルと行**: `crates/benitoite/src/typeck/refine_lower.rs` 203・309 行の `internal("refinement name is not a value")`。改造 `r50/r50.06/results.md` の末尾の段落。
- **問題**: 次の入力で `benitoite check` は終了 3 の `internal compiler error`（`refinement name is not a value`）を返した。

  ```benitoite
  import Benitoite.Unofficial.Failure
  function make() -> function(n: Integer) -> Integer uses Failure.Fail[Integer{v | v = n}]
    return lambda(n: Integer) -> Integer uses Failure.Fail[Integer{v | v = n}]
      return n
    end lambda
  end function
  ```

  同じ形の部分適用は E0514（`incompatible failure types Integer and Integer in one effect set`）で断る。R50.06 の記録は前者を「E0514 と内部診断」と書くが、手元の再現では E0514 は出ず、終了 3 だけである。docs/todo に該当する項目は無い（`refinement name is not a value` で探した）。
- **根拠**: 処理系の不具合の報告（終了 3）は、型の規則で断る形にも使わない（02-09「panic 境界」と AGENTS.md「失敗を panic で表さない」の趣旨）。群 B の差分は型検査の判定を変えていないので、群 B の退行ではない。
- **修正の案**: docs/todo に、再現の入力と、Lean が `effectLambda` を受理することを添えて登録する。R50.06 の記録の該当文を、実際の出力（終了 3）に直す。E0514 の文言の不自然さも同じ項目に書く。

### 中-3 `Person.nickname` の Lean 側の直しが、どの Lean の単位にも割り当てられていない

- **ファイルと行**: `formal/Benitoite/Exchange/Convert.lean` の `Input.operationProgram`（返す `Program` に `dataConstructors` が無い）。`formal/DesugarDiff/Main.lean` 377 行の `desugarAccessor … operationProgram`。改造 `r50/r50.05/results.md`「data 型の欄を読む Lean の入口」。`r50/units.md` の R50.18・R50-L.11 の行。
- **問題**: 独立脱糖の読み手は `operationProgram` から取得関数を作るが、構成子の一覧を渡さないので、`Option[String]` の欄を持つ `Person.nickname` の `accessorRet` が処理系と食い違う。R50.05 はこれを R50.18 へ申し送ったが、R50.18 は Rust と台本の単位であり、units.md 第1節で Rust と Lean は別の担当である。L.11 の範囲にもこの直しは書かれていない。R50.05 の完了条件「取得関数の差0を固定入力で確かめる」は満たされていない。
- **根拠**: 実入口の準備は `Materials.program` で `dataConstructors := m.constructors` を渡す（`CheckMaterials.lean` 87 行）。したがって実入口の受理には影響せず、P1 ではない。食い違うのは独立脱糖の比較だけである。J50-4（決めた形を Lean が断るなら Lean を先に直す）は字義どおりには当たらないが、R50.18 が既知差の分類を廃止する前提として、Lean の直しが先に要る。
- **修正の案**: R50-L.11 の範囲に「`operationProgram`（または `DesugarDiff` の取得関数の経路）へ構成子の一覧を渡し、`Person.nickname` 型の固定例を `#guard` で照合する」を加えるか、R50.18 の前に小さな Lean の単位を置く。plan.md の決定の行と R50.05 の完了条件の行に、移した先を記す。群 B の受け入れを止める必要はない。

## 軽

### 軽-1 R50-L.03b と R50-L.04 の記録が `work/` と `private/` の場所を名指しする

- **ファイルと行**: 改造 `r50/r50-l.03b/results.md` 31・32 行、`r50/r50-l.04/results.md` 23・24 行。
- **問題**: `<repo>/work/m014/r50/locks` と `<repo>/private/tools/lean/lake-locked.sh` を書いている。RV-R50.A の軽-1 と同じ形である。R50-L.04a は `R50_LOCK_DIR`・`R50_LOCKED_LAKE` の変数で書いており、こちらに倣える。
- **修正の案**: 変数名か「依頼で指定したロックの包み」に置き換える。

### 軽-2 `E_Lam` の説明のコメントが新しい規則と食い違う

- **ファイルと行**: `Rules.lean` 856 行、`OpenSurface.lean` 873 行の `/-- 01-12 同節: lambda(x̄) B。引数は外側の文脈の型を持つ。 -/`。
- **問題**: L.03b の後、引数の型は先行する引数の下で読み、型は `lambdaTy` である。
- **修正の案**: 「引数の型は先行する引数の下、結果と潜在効果は全引数の下で読む」に直す。

### 軽-3 01-12 の追加段落に「理由:」が無く、交換の版の記述が 01-spec に入っている

- **ファイルと行**: 01-12 の 427・474・476 行（476 行は「交換の corpus 18 では…」）。
- **問題**: 427 行と 474 行の段落は決定であるが、直後に「理由:」が無い。476 行は交換の形式（corpus 18 と 17 の読み方の違い）であり、AGENTS.md の「`01-spec/` には処理系の実装方式に依存する記述を入れない」に照らすと 07-04「交換の形式の版」に置く内容である。また 07-04 の 807・811 行は今も「交換の読者は corpus 17…だけを受理」と書き、L.04a の後の Lean（corpus 18・表 9・coverage 8）と食い違う。07-04 の直しは R50.20 と D10 の割り当て（`units.md` 59 行）にあるので、ここでは 01-12 の段落の置き場所だけを指摘する。
- **修正の案**: 427・474 行に「理由: 先行する穴・引数を参照する注釈を、依存列としてそのまま表すためである。」の形の一文を足す。476 行を 07-04「交換の形式の版」へ移し、01-12 からは節名で参照する。移す時期は R50.20 の 07-04 の直しにまとめてよい。

### 軽-4 02-05「出力」に `alias_declarations` が書かれていない

- **ファイルと行**: `crates/benitoite/src/typeck/mod.rs` の `AliasDeclTypes` のコメント「（02-05「出力」）」。`docs/design/02-impl/02-05-typechecker.md` 410 行「出力」。
- **問題**: コメントが引く節の表に、別名の宣言の表（`alias_types` も含めて）が無い。設計書は実装している内容を書くので、引用先が空になる。
- **修正の案**: 02-05「出力」の表に「型の別名の宣言 | 別名の束縛番号 | 値引数の名前と型（宣言順）と展開済みの本体（`alias_declarations`） | 交換の書き出し」の行を加える。

### 軽-5 書き手の番号を確かめる入力に、穴の順の入れ替えと依存する引数を持つ明示ラムダが無い

- **ファイルと行**: `crates/benitoite/tests/desugar_export/named.rs` 1029 行 `export_dependent_lambda_annotations`。
- **問題**: 処理系は `target(m: _, n: _, x: _)`（宣言順は `n, m, x`、`x: {v = n + m}`）と、`lambda(n: Integer, x: Integer{v | v = n}) -> Integer{v | v = n}` を受理する。前者は穴の型の番号（`n` が 1、`m` が 2）と核の実引数の宣言順への並べ替えが同時に効く形、後者は引数の型の依存で `dependentLam` になる明示ラムダの形であり、15 定義のどれにも無い。`ordered` は並べ替えを持つが穴の型が依存しない。
- **修正の案**: 二つを同じ入力に加え、表層の番号と核の `dependentLam` の署名を手書きの期待と照合し、R50.06 と同じ実入口の比較に通す。

## 情報

- **情報-1 版の切替までの状態**: R50.06 の書き手は表層の注釈を corpus 18 の読み方で書くが、通常の書き手の `version` は R50.08c まで 17 のままである（`desugar_export.rs`・`named.rs`・`lib.rs` など）。Lean の読み手は 17 を断るので（`Refined.readVersion` の `example` が 17 の拒否を確かめる）、作業木の中で 17 の入力を 18 の読み方で読む経路も、18 の内容を 17 の読み方で読む経路も無い。古いビルドの読み手（基準の `surfaceCheck` など）へ今の書き出しを渡すと、外側の参照を黙って読み違える。R50.08c まで、作業木の外のビルドで比較しないこと。管理下の corpus の JSON を走査し、表層の `lam` の注釈と `partialCall` の穴の型に値の参照を持つものは 0 件だった。版の番号を 18 に上げても、既存の固定入力の番号を直す必要は無い。
- **情報-2 L.04 の全表の検査の出番**: 今の書き手は全 data を `invariant` で書くので、変性の検査が処理系の出力を断ることはない。R50.08 が `data_variances` の実際の値を書くときに、L.04 の全表の検査と処理系の変性の推論が一致するかを確かめる必要がある。全 `dataDecls` の形成の検査は、R50.06 の `r50-dependent` の実際の表でだけ通っており、全入力での確認は F の全比較になる。
- **情報-3 値域の検査**: R50-L.03 の値域外の拒否は、処理系の出力に対しては表現上到達しない。Lean の独立脱糖が期待コアの範囲外を断るようになった点は、独立の固定入力の作り手（Python の台本）にだけ効く。
- **情報-4 `alias_declarations`**: `if !self.type_limit` の中で `alias_types` と同時に挿入するだけで、検査の分岐と診断は変えていない。本体は `alias_types` と重複して持つ。
- **情報-5 消えた `#guard`**: 差分で消えた `#guard` 8 行は、版 17・表 8 の受理の例と `readOperation` の戻り値の形の変更に伴う書き直しで、同じ観点の `#guard` が新しい版・新しい欄で残っている。`UserRefinedEntryExamples.lean` は 54 から 65、`ExpectedBranchEntryExamples.lean` は 63 から 65 で、記録と一致する。

## 3. corpus 18 の束縛の読み方（見てほしい点 3）

取りまとめの判断（版 18 の注釈を新しい読み方にそろえ、版 17 の読み手は残さない）は、Lean の読み手・`Exchange.Convert`（番号をそのまま表層へ渡す）・閉じた入口と開いた入口・独立検査器で一貫している。`Refined.versionOf` は corpus 18 だけを返し、`exchangeJson` もこれを使うので、同じ版の中で二つの読み方を選ぶ分岐は無い。書き手は `lam` と `partialCall` について同じ読み方で書く。例外は中-1 の `partialCon` である。版 17 の入力が版 18 の読み手で誤って読まれる経路は無い（版の番号で断る）。

## 4. R50.05 の型検査の出力（見てほしい点 4）

`alias_declarations` の追加は判定を変えない（情報-4）。`Person.nickname` の差は独立脱糖の読み手の接続の欠けであり、実入口は構成子を渡すので P1 ではない。R50.18 より前に Lean の直しを置くべきである（中-3）。

## 5. 黙って弱める形（見てほしい点 5）

差分の追加行を `unwrap_or`・`=> true`・`continue`・`filter_map`・`getD`・`| _ => true`・`.ok()` などで探した。`=> true` の 3 行は `#guard` の判定の書き方、`| [], _ => true` は `paramsIndependent` の空列、`.ok()` は既存の桁あふれの検査であり、値や義務を落とすものは無かった。期待の変更は、版・欄名・鍵の位置の書き直しだけである（情報-5）。

一点だけ、基準からある経路に R50.06 が新しい呼び手を加えた。`exchange.rs` 1491 行の `refined_ty` は、署名でない位置で篩が文脈の外の局所（`$outsideLocal`）を参照すると `Image::Dropped` として基の型を返す。R50.06 のラムダと穴の注釈は `telescope(f, false)` を通るので、この経路に入りうる。ラムダの結果の注釈は本体の契約であり、ここで篩を落とすと Lean は本体を弱い契約で検査する。利用者の書いた注釈の名前はすべて文脈にあるはずなので到達しないと読んだが、確かめてはいない。中-1 の処置と同じ単位で、注釈の位置では `Dropped` を明示の失敗にしておくとよい。

## 6. 群 B の完了条件（見てほしい点 6）

units.md 第2節 B の行と各単位の行に照らした。

| 条件 | 判定 |
|---|---|
| 型・定義（R50.04。照合の腕の束縛、篩の書き出しの順、捕捉と未写像項の失敗） | 満たした |
| 別名・record・tester（R50.05。宣言順、前欄依存、tester が 1 回、捕捉 0） | 満たした |
| 取得関数の差 0（R50.05） | 満たしていない。`Person.nickname` の 1 件が残り、R50.18 へ移した。Lean 側の直しの割り当てが無い（中-3） |
| 依存ラムダ（R50.06。`dependentFn`・`dependentLam`、穴の下の評価順、`l40-collections::main` を比較へ戻す、逆変と入れ子） | 満たした。番号の組み合わせの入力が足りない（軽-5） |
| 変性の差 | 後の単位へ移した（R50.08 が実際の変性を書く。L.04 は Lean の全表の検査を済ませた） |
| 交換関門の一時許可を戻す | 使う入力は 0 件になった。許可を取る関数の署名の整理は R50.18、依存の一時許可 0 は F の条件に移した |
| 切替前後の独立期待と番号 | L.03b の `legacy-outer`・`scoped-outer` の対照と、R50.06 の `outerHole`・`outerLambda` の番号（2・3）で確かめた。`partialCon` は欠ける（中-1） |
| R50-L.03・.04・.04a | 記録の範囲で満たした。L.04a の観測欄と発行の書き手は R50.08b・.08c に移した |

## 7. 記録の正しさ（見てほしい点 7）

- R50-L.03b の「変更したファイル」の表は、コミット `8162a5c31` の 34 ファイルと一致する。`#guard` の件数も一致する（情報-5）。
- 申し送りの「`rangeCtx_extendMany` の言明を変えた」は誤りで、移しただけである（第1節の表）。
- R50.06 の「E0514 と内部診断」は、明示ラムダの形では再現しなかった（中-2）。
- 手元の絶対パスと別機の名前は、改造の文書の差分に無かった。`work/` と `private/` の名指しは軽-1。

## 見た範囲と見なかった範囲

- 見た範囲: `git diff 561e7da2d HEAD` のうち、Lean の `Surface/` の規則・推論・独立検査・健全性の証明（閉じた側と開いた側）、`Exchange/` の `Version`・`Refined`・`Syntax`・`Convert`・`CheckInput`・`Builtins`・`CanonicalNames`、Rust の `src/typeck/{decls,mod}.rs`、書き手の `exchange.rs`（ラムダ・部分適用・篩の写し・定数）、`refined.rs` の差分、`named.rs` の R50.06 の試験。群 B の 7 単位の results.md、申し送りの群 B の項、01-12 の差分。
- 見なかった範囲: L.04a の `FormatExamples.lean`・`SurfaceCheck/Main.lean`・`CoverageProgramDiff/Main.lean` の例の一つずつの中身、`desugar_export.rs`・`exchange.rs` のうち群 B の単位が触れていない部分、`Property1.lean`・`ScopedProof.lean`・`SourceRename.lean` の証明の細部（ビルドの成功の記録に拠った）。Lean の実行ファイルと書き出しは走らせていないので、中-1 と第5節の到達の有無、軽-5 の二形の Lean の受理は未確認である。
