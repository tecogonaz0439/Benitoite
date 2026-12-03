# RV-R40.DF 群 D・群 F のレビューの報告

2026-11-20。レビューアは Claude Opus 5.5 のサブエージェント。対象は作業木 `Benitoite-r40`（`m014/r40.all`、HEAD `76cb14917`）のコミットであり、未コミットの変更は無かった。リポジトリは変えていない。「改造」は `docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/` を指す。

実行の探りは、作業木の既存の実行ファイル `target/debug/benitoite`（15:53 のビルド。R40.31 と R40.33 の変更を含むことを `pos_effect` の受理と `Set.size` の精密な結果で確かめた）で `check` だけを行った。入力は scratchpad の `p/` に置いた。cargo の試験と `test_derive.py` は走らせていない。

## 所見の数

| 重さ | 件数 |
|---|---|
| 重 | 0 |
| 中 | 1 |
| 軽 | 5 |
| 情報 | 5 |

P1（処理系が Lean の実入口より多くを受理する形）は見つからなかった。

## 中

### 中-1 R40.31 の効果の型引数の既定化が J-R40-23 (d) の決定の範囲を越え、handle で精密な失敗を受ける形を新たに断る

- **ファイルと行**: `crates/benitoite/src/typeck/solve/layers.rs` の `non_positive_result_arguments`（2085〜2107行。効果の行の `failures` を `Polarity::Both` で辿る）と `mark_default_arguments`（1462〜1475行。`ReasonKind::FailureType` の等しさの対）。`crates/benitoite/src/typeck/tests/refine_check.rs` の `r10b.26/probes/pos_effect.bnt` の行（11050〜11060行）。
- **問題**: J-R40-23 (d)（`r40/judgments.md` 32行、`plan.md` 568行）は「精密な署名の結果を総称の関数へ渡すとき、未固定の型引数のうち**生成する型**の不変・負の位置に現れるもの」を基の型に決める設計者の決定である。R40.31 はこれを、呼び出す関数自身の潜在する効果の Fail の型引数へ、精密な署名に限らず全ての推論に広げた。判断は `r40/r40.31/results.md` の「続き1」の取りまとめの判断（案 A）だけにあり、`plan.md` の 2026-11-20 の行に無い。案 A・B・C の比較は `pos_effect` を受理に変える影響だけを述べ、次の狭まりを挙げていない。
- **根拠（実行で確かめた）**: 次の二つの入力は、今の実行ファイルで E0474 になる。

```text
import Benitoite.Unofficial.Failure
function caught(p: Integer{v | 0 < v}) -> Integer{v | 0 < v}
  return handle Failure.raise(error: p) with
    case Failure.raise(error) -> error
  end handle
end function
```

  節の値を `need(n: Integer{v | 0 < v})` へ渡す形（`f3.bnt`）も同じく E0474 である。`E` が基の `Integer` に既定化され、節の `error` が篩を失うためである。Lean は `Expr.raise` と `handleFail` で E を明示するので、E を篩付きの型と書いた形を受理する（`S/CheckInfer.lean` の `.handleFail` は節の局所 `error` に E を与える。R40-L.31g の結果の第4節）。処理系には E を明示する構文が無いので、利用者は精密な失敗を handle で受けて使う手段を失う。
- **実行しないと分からない疑い**: R40.31 の前にこの二入力を受理していたかは、前の版の実行ファイルが無く確かめていない。前は E に頂上の篩を採っていた（同じ仕組みで `pos_effect` が E0514 だった）ので、受理していたと推定する。lib の全件が通ったことから、この形の既存の試験は無い。
- **修正の案**: (1) 範囲の拡張と狭まりを、受理・拒否の例を添えて設計者に問う（MEMORY の「制限する決定は独立した問いに」）。(2) 候補: 既定化を「Fail の型が宣言の効果の基の型との等しさの対に入る型引数」に限り、handle が捕える Fail の型引数には頂上の篩を保つ。あるいは今の規則を残し、狭まりを docs/todo に登録する。(3) どちらでも、上の二入力を `failure_precise_results_follow_lean_entry` か J-R40-23 の表に行として足し、Lean の R40-L.31g に E を篩付きで明示した handle の受理の `#guard` を足す。(4) 決定を `plan.md` に記録する。

## 軽

### 軽-1 群 F の「証明書付きで Lean が受理する形」の記録と R50 の義務の出どころの欠け

- **ファイル**: `r40/r40.30`〜`r40.33/results.md`（「証明書」の語が0件）、`r40/obligations.md` 65行（「解き手の含意の証明書の書き出し」の出どころは R40.01b・.12・.13・.15・.15b だけ）。
- **問題**: `plan.md` 561行 (4) は、Lean が証明書付きでだけ受理する形を処理系が受理するとき、その旨を記録すると定める（R40.01b 以降の全ての単位）。群 F の Lean の例（`ListLengthRelationEntryExamples`・`MapSizeRelationEntryExamples`・`SetSizeRelationEntryExamples`・`BytesLengthEntryExamples`・`FailurePreciseEntryExamples`）は全て `certifiedInput`／`certified` だけで判定しており、証明書なしの行が無い。`Set.size(add(s, x)) <= Set.size(s) + 1` や union の上下限などの受理の行は線形の含意を要する。
- **修正の案**: 群 F の各 results.md に、証明書付きでだけ受理する行を名指しで記し、obligations.md 65行の出どころに R40.30〜.33 を足す。

### 軽-2 R40.31 で区間の比較から外れた PureJson の4定義が R50 の義務に無い

- **ファイルと行**: `crates/benitoite/tests/desugar_export/interval.rs` 118〜132・183〜217行（除外の数を 26 から 30 へ）、`r40/obligations.md` 64行。
- **問題**: 精密な `String.byteLength` のために、`PureJson.Parser.ident`・`PureJson.Scan.input`・`PureJson.Numbers.written`・`PureJson.Numbers.trimZeros` が `outsideDependentFunction` として Lean の区間解析の比較から外れた。試験の一覧で見張るのは前例どおりである。ただし R50 の義務「区間の比較の除外を戻す」の閉じる条件は R40.12 の range の30定義と VM の32定義だけを挙げ、R40.01b・.07・.09・.31 の分を含まない。PureJson は区間の比較の代表の入力なので、戻し忘れると比較の範囲が恒久的に狭まる。
- **修正の案**: obligations.md 64行の閉じる条件に、`export_interval_manifest` の `outsideDependentFunction` の全件（30の数え）を戻すことを書く。

### 軽-3 `pos_effect` の期待の変更が引く Lean の根拠は同じ入力ではない。新しい行の名前が拒否の理由と合わない

- **ファイルと行**: `refine_check.rs` 11050〜11055行のコメント、`src/typeck/tests/refinement.rs` の行「failure effect fixed by the declared effect keeps the argument obligation」。
- **問題**: (a) コメントは Lean の `FailurePreciseEntryExamples` の (a)（`accepts raiseIntegerMaterial`）を根拠に挙げる。(a) は handle の節で `String.characterCount` の精密な結果を `Fail[Integer]` へ raise する入力である。`pos_effect` は record `Pos` の局所の注釈 `Pos{z | 0 < Pos.n(z)}` を `Fail[Pos]` へ raise する入力である。規則（値の位置の部分型と `failSub` の等しさ）は同じなので結論は妥当だが、同じ入力の `#guard` ではない。(b) 新しい行は宣言 `Fail[Integer{v | 0 < v}]` の中で `Failure.raise(n)`（`n: Integer`）を断る。実際の診断は `incompatible failure types Integer{v | 0 < v} and Integer`（E0514）であり、E が `n` の型から基に決まって Fail の型が合わないための拒否である。値の義務（`n` が E の部分型であること）は試されていない。
- **修正の案**: (a) コメントに「同じ規則の類例」と書くか、R40-L.31g に `Pos` の形の `#guard` を足す。(b) 行の名前を「the declared refined failure does not refine an inferred base type argument」のように実際の理由に合わせる。

### 軽-4 derive の生成器は欄の篩を型付けでなく実行時の検査と除算0の停止で示す

- **ファイルと行**: `tools/derive/property_gen.py` の `refined_factory`・`checked`・`require`（130〜160行）と `generate` の末尾（306〜320行）、`r40/r40.22/results.md` 201〜203行。
- **問題**: 生成物は `Property.integer`・`listOfLength`・`stringOfLength` の篩付きの `Gen` を篩の無い型へ忘れ、値ごとに `Refinement.check` で欄の型へ戻し、Error なら `1 div 0` で停止する。引き直しや既定値への置き換えは無く、篩を満たさない値は出ない。一方で、`r40/obligations.md` 13行の O119 (2)「生成した全ての値の篩を型付けで示す」とは方式が違う。区間の抽出（`interval`）の誤り（開いた端点の一つのずれ等）は `check` で見つからず、実行時に原因を失った算術の誤りとして現れる。担当は途中で確認を求めた後、自分で取り下げて進めた（同201行）。
- **修正の案**: 欄の境界が定数なので、`bind g: Property.Gen[<欄の型>] <- require(result: Property.integer(low: <定数>, high: <定数>))` のように欄の型を期待型に置けば、処理系の部分型の検査が区間の抽出を静的に確かめる。長さの上限に `size` を含む List・String は今の実行時の検査を残す。方式を残すなら、O119 (2) の閉じ方（標準の関数は型付け、derive の生成物は実行時の検査）を obligations.md に分けて書く。

### 軽-5 Codec の失敗の `expected` が表層にない名前と `and(…)` を利用者へ示し、R40.25 の試験がそれを固定する

- **ファイルと行**: `crates/benitoite/tests/l21_json.rs` の `refined_decode_rejects_first_failing_field`（期待 `"String{s | and(2 <= String.characters(s), String.characters(s) <= 3)}"`）、`crates/benitoite/src/types/mod.rs` 81行（`Measure::StringCharacters => "String.characters"`。R10a.04 から）。
- **問題**: `String.characters` は `List[Character]` を返す実在の関数であり、文字数の測度の表層の名前は `String.characterCount` である。`String.bytes` も同じである。診断の第一の読み手は LLM なので、この文を写すと型の誤りのスクリプトを書く。表示は R40 より前からだが、R40.25 で利用者向けの Codec の失敗の文として試験に固定された。
- **修正の案**: docs/todo に登録し、表示を表層の構文（`String.characterCount(s)`、`p and q`）へ直すときに試験の期待を合わせる。

## 情報

### 情報-1 `List.isEmpty` の精密な結果を `if` の枝で使えない

`if List.isEmpty(xs: xs) then return 0 end if` の後の `NonEmptyList.head(value: xs)` は、条件を直接書く形・束縛してから `if e` と書く形・`if not e` と書く形のどれも E0474 である（`l1`〜`l3.bnt`）。Lean の `ListLengthRelationEntryExamples` にも枝の行は無いので、P1 には当たらない。精密な `isEmpty` を使う主な形であり、O142（非空のリストを実際に使えること）の「実際に」に関わる。Lean の枝の例と処理系の行を足すか、制限として docs/todo に登録することを勧める。

### 情報-2 群 F の署名の表と実入口の行は Lean と一対一で一致する

- 署名の表: `list_length_relation_signatures_match_lean`（4行）、`bytes_string_length_signatures_match_lean`（5行）、`map_size_relation_signatures_match_lean`（5行）、`set_size_relation_signatures_match_lean`（6行）の述語・変数の番号・引数名・型引数の制約を、`StandardListLengthRelations`・`StandardBytesPreciseResponse`・`StandardMapSizeRelations`・`StandardSetSizeRelations` の定義と、`StandardCollectionResponse.lean` の `MapAPI.names`・`SetAPI.names` で照合した。Map の set・remove は等号の枝が先で `+1`／`+(-1)` の枝が後、Set の union は `S(a) ≤ S(r) ∧ (S(b) ≤ S(r) ∧ S(r) ≤ S(a) + S(b))` の右結合で、どちらも Lean と同じ順である。
- 実入口の行: List 16、Bytes・String 16、Map 19、Set 24 の各行が、同名の Lean の `#guard` と入力・受理と拒否の期待で一致する。逆変の位置の探り（callback の引数の篩が先行の引数を参照する形）も各群にある。
- 参照先: `StandardModelSignatures.lean` の `Primitive.signature` が p125・p129・p135・p256・p261・p263・p265・p273〜p276・p278・p284・p286・p289〜p291・p293・p295・p298 を精密な署名に切り替えていることを確かめた。

### 情報-3 R40.30 の `concat_ty` を篩を消した型で出す判断 (ii) は Lean の定義の読みで支えられる

`Interval/Exchange.lean` の `readType`（137〜139行）は全ての型を `SurfaceSyntax.eraseTy` で消してから保存し、`readTypedKey`（503〜505行）は対応表の型をこれで読む。`readDefinition`（619〜626行）が元の JSON の型を比べるのは `rawTypes[0]` と根の型だけで、`listSpread` の子の `concat` は対象外である。したがって、精密な依存する関数型を出しても消した型を出しても Lean の読み手が得る値は同じであり、(ii) は区間の比較を弱めない。Lean の読み手が将来消去をやめた場合だけ食い違う。

### 情報-4 R40.31 の既定化は Lean より広く受理しない

既定化は型引数の頂上の層を基の型に選ぶだけで、値から E への部分型の義務と Fail の型の等しさの検査は残る。Lean は書き出された型引数で判定するので、処理系が選んだ E（基の型、または宣言の Fail の型との等しさで固定した篩付きの型）を Lean に渡せば判定が一致する。次の探りで、受理が広がらないことを確かめた: 宣言の篩より強い篩の値の raise（`f5.bnt`、E0514）、宣言が篩付きで値が篩なし（`f4.bnt`、E0514）、E が callback の引数の負の位置で篩付きに固定される形と基の宣言（`g1.bnt` の `use`、E0514）、同じ形と篩付きの宣言（`use2`、受理。Lean も E を篩付きにすれば受理）。いずれも Lean と同じか、Lean より狭い。

### 情報-5 標準の本体の注釈と群 D の拒否の行

- R40.30 の `Codec.prepend`・`Log.withAttributes`・`Semigroup[Map[K, V]].combine` の注釈は、使わない長さの事実を忘れるだけで、入力の検査や結果の篩の義務を落としていない。同じ形を利用者のコードで書くと注釈なしで受理する（`a1`・`a2`・`h1`〜`h3.bnt`）ので、標準の本体の厳しい等しさに固有の追随である。
- R40.22 で受理へ移した既存の拒否の行は、直接と依存先の `Integer{x | x >= 0}` の2行だけで、単純な篩の決定の範囲に収まる。移した位置には `Integer{x | x <> 0}` の拒否と書き込まないことの検査を置き、容器の内側の篩・欄に篩の無い全体の述語・篩付きの record の別名・前の欄への参照・論理和・バイト数の拒否と無書込みの検査を保った（`test_empty_and_unsupported_refinements_refuse_without_writes` ほか）。record 全体の述語は、欄の篩の射影と一致する場合だけ受け、独立した全体の条件は断る。
- `Property.integer` の通常の乱数の結果を端点へ寄せる分岐は、乱数に精密な契約を足さない決定（R40.05b の P1）の下での届かない分岐であり、results.md に記されている。
- R40.23 の `bounded_shrinkers_keep_refinements` は、R40.05b の `refine_shrinker_skips_failing_candidates` と同じ手書きの `refineShrinker` の Skip と予算を確かめる部分が重なる。R40.23 が変えた derive の縮小器そのものは `test_derive.py` の `test_refined_shrink_candidates_keep_all_fields_and_work_budget` が受け持つ。units.md が両方の名前を完了条件に指定しているので、整理は段の後でよい。
- 既存の試験の期待の変更（`pos_effect`、`ordinary character conversion`、R40.22 の2行、区間の除外の数、診断の位置の固定値）は、いずれも理由がコメントか results.md にある。

## 総評

**条件付き可**。群 F の署名と実入口の行は Lean の定義と一対一で一致し、群 D の生成器・縮小器は篩を満たさない値を出さず、拒否の行と書き込まないことの検査を保っている。P1 の違反は見つからなかった。条件は中-1 の処置である。R40.31 の効果の型引数の既定化は J-R40-23 (d) の範囲を越える規則で、handle で精密な失敗を受ける形を新たに断る。設計者の判断を得て `plan.md` に記録し、決めた規則に合わせて行を足す。軽-1〜5 は記録と命名の直しで足りる。
