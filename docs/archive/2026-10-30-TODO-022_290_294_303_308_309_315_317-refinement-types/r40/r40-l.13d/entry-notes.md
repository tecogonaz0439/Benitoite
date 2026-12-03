# 混在引数の実入口の確認

2026-11-19。R40-L.13d の実入口の例と 01-12 の写しを担当した記録である。全体の結果、既定 build、A-L は [results.md](results.md) へ取りまとめる。本書の検査はその代わりにしない。

## 変更したファイル

| ファイル | 変更と理由 |
|---|---|
| [CheckedRangeEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/CheckedRangeEntryExamples.lean) | 直接の lengthValues/indexValues の引渡しを受理へ更新し、別の検査の成功値の List と長さ0の List の拒否を加える。現在の実入口から採取する長さの問い合わせと、拒否箇所も表示する。 |
| [ValueCallEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ValueCallEntryExamples.lean) | 既存の準備と同じ checkProgramAccepted に、混在する名前付き引数、外部、辞書、範囲付きメソッド、逆変の位置の篩の15行を加える。 |
| [01-12-core-calculus.md](../../../../../docs/design/01-spec/01-12-core-calculus.md) | 呼び出し、型クラスと操作の脱糖の表、表層の契約と値の配置、値の束縛の推論の写しを更新する。非値だけの束縛数 k、元の引数数と位置数の一致、argValues による ValsTel、外部の許容と範囲の条件を記載する。見出しは変更しない。 |

公開の API・標準表・公理・信頼条件・主な定理をこの担当では変更していない。例に置く利用者の関数の契約も、同じプログラムの本体を検査する。外部とメソッドは通常の宣言と引数の辞書を使う。

## guard の前後と四件の経緯

L.01c の停止時には、直接の (b)・(c) と、その後に登録した局所束縛版の (b)・(c) の四件が拒否の確認だった。L.13b で局所束縛版の二件を受理へ更新済みであり、今回の B_WORK `66181d52bf40aa34512b46d15e51ecead8dc492c` では直接の二件だけが拒否の期待として残っていた。今回その二件を更新し、四件とも受理を確認した。過去の結果は書き換えていない。

B_WORK の直接の二件は次の字面である。

```lean
#guard checked_range% "(b 直接) 現在の拒否"
  (!(accepted [("requireLength", requireLength), ("length", lengthDef)]))
#guard checked_range% "(c 直接) 現在の拒否" (!(accepted [("index", indexDef)]))
```

今回の字面は次のとおりである。

```lean
#guard checked_range% "(b 直接) 依存する長さの受理"
  (accepted [("requireLength", requireLength), ("length", lengthDef)])
#guard checked_range% "(c 直接) 同じ長さの List の受理" (accepted [("index", indexDef)])
```

L.13b の開始版 `ec70cba7be580b2259f61d1caa76cad0cd376768` にあった局所束縛版の拒否の字面は、読み取り専用の `git show` で次のように確認した。

```lean
#guard checked_range% "(b 局所束縛) 現在の拒否"
  (!(accepted [("requireLength", requireLength), ("length", lengthBoundDef)]))
#guard checked_range% "(c 局所束縛) 現在の拒否" (!(accepted [("index", indexBoundDef)]))
```

L.13b で受理へ更新し、今回の B_WORK から保った字面は次のとおりである。局所の注釈は、L.13b が更新した getter の精密な結果型を保持するものを使う。

```lean
#guard checked_range% "(b 局所束縛) 依存する長さの受理"
  (accepted [("requireLength", requireLength), ("length", lengthBoundDef)])
#guard checked_range% "(c 局所束縛) 依存する長さの受理" (accepted [("index", indexBoundDef)])
```

実行後の出力は四件とも `true` であり、直接の二件と局所束縛の二件は `Except.ok PUnit.unit` だった。受理を増やす根拠は J-R40-22 の元の値を保持する規則であり、実装が返した結果へ理由なく期待を合わせた変更ではない。

## R40.40 と共有する Checked Range の入力

以下は [L.01c の結果の第2節](../r40-l.01c/results.md) の (b)・(c) と同じ入力である。関数の本体も、`lengthDef`・`indexDef` から変更していない。公開の射影を精密側へ結ぶ既存の `PublicNames.safeEntries` と、実際の `StandardModel.program []` の宣言を使う。Rust R40.40 も、この二つの直接の形を読む。

```text
import Range
import Result
import List

function requireLength(c: Range.CheckedLength[Integer], xs: List[Integer]{ys | List.length(ys) = Range.checkedLength(c)}) -> Unit
  return ()
end function

function length(xs: List[Integer]) -> Unit
  return match Range.checkLength(minimum: 0, maximum: 9, values: xs) with
    case Result.Ok(c) -> requireLength(c: c, xs: Range.lengthValues(c))
    case Result.Error(_) -> ()
  end match
end function
```

```text
import Range
import Result

function index(xs: List[Integer], i: Integer) -> Unit
  return match Range.checkIndex(index: i, values: xs) with
    case Result.Ok(c) ->
      discard Range.getFrom(checked: c, ys: Range.indexValues(c))
    case Result.Error(_) -> ()
  end match
end function
```

| Lean の入力 | 期待と結果 | R40.40 が同じにする点 |
|---|---|---|
| `lengthDef` | 受理 | c は直接値、lengthValues(c) は非値。ラベル `[c,xs]`、positions `[0,1]`、全引数数2、評価数1。 |
| `indexDef` | 受理 | checked は直接値、indexValues(c) は非値。ラベル `[checked,ys]`、positions `[0,1]`、全引数数2、評価数1。 |
| `lengthOtherCheckedDef` | 拒否 | 独立した xs と ys を二回 checkLength で検査し、最初の成功値 c1 と、二つ目の成功値 c2 の lengthValues(c2) を requireLength へ渡す。最後の腕で c1 は local 2、c2 は local 0。 |
| `indexOtherCheckedDef` | 拒否 | 同じ任意の i に対して独立した xs と ys を二回 checkIndex で検査し、c1 と indexValues(c2) を getFrom へ渡す。最後の腕で c1 は local 2、c2 は local 0。 |
| `indexWrongDirectDef` | 拒否 | 成功した c に対して、非値の `.list int .nil` を getFrom の ys へ直接渡す。 |
| 既存の `indexWrongDef` | 拒否を維持 | 長さ0の List を先に局所へ束縛してから渡す。直接の混在の形と、局所の全値の形を区別する。 |
| 既存の `integerClaimDef true`・`uncheckedDef` | 拒否を維持 | 成功値の契約を越える篩と、成功へ分岐していない Result をそれぞれ拒否する。 |

新しい三つの拒否は全て `EntryError.typing` であり、長さの義務を採取できた。length の拒否箇所は `[0,1,1]`、index の二つは `[0,0,1]` である。別の検査の例では、採取した目標は ys の長さと c1 の欄の等号であり、c2 の getter の結果型が持つ等号とは依存先が違う。実際のパスと `FieldRef`・値番号は [checked-entry.log](checked-entry.log) の「長さの義務」に残す。

## R40.40 と共有する一般の混在の15行

全て [ValueCallEntryExamples.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/ValueCallEntryExamples.lean) の有限の材料から、同じ `CheckAccept.checkProgramAccepted` を呼ぶ。以下は追加した15行を一行ずつ列挙したものである。呼出し元の局所番号は0が最後の引数である。受理・拒否はいずれも規則を読んで定めた期待であり、39行を含む同モジュールの build で全て一致した。

| 行 | 入力 | 期待と結果 |
|---:|---|---|
| 1 | `mixedNamed [1,0]` | 受理。ラベル `[value,flag]`、値の型は宣言順で `[Boolean,Unit]`、ソース順の式は `[paren Unit,true]`。 |
| 2 | `mixedNamed [0,1]` | 拒否。同じソースのラベルと宣言位置が一致しない。 |
| 3 | `mixedNamed [1,1]` | 拒否。同じソースの位置が重複する。 |
| 4 | `mixedExternal 0` | 受理。閉じた呼出し元。y は sameValue(x)、x は元の局所。 |
| 5 | `mixedExternal 1` | 拒否。y を sameValue(other) に変え、x との等号を主張する。 |
| 6 | `mixedExternal 0 [.path]` | 受理。呼出し元の範囲の種類列が `[path]` でも、同じ外部の閉じた契約を使う。 |
| 7 | `mixedExternal 1 [.path]` | 拒否。同じ開いた呼出し元で、無関係の other を使う。 |
| 8 | `mixedDictCall 1` | 受理。辞書は local 1、Unit の値引数は非値の `paren(local 0)`。 |
| 9 | `mixedDictCall 0` | 拒否。辞書の位置を Unit の値引数 local 0 に変える。 |
| 10 | `mixedMethod [] (.fixed .top) [.fixed .top]` | 受理。閉じた Top の path と、非値の flag を渡す。 |
| 11 | `mixedMethod [] (.fixed .top) []` | 拒否。メソッドが要求する path の範囲一個を渡さない。 |
| 12 | `mixedMethod [.path] (.rvar 0) [.rvar 0]` | 受理。呼出し元・path・メソッドの範囲を同じ変数で具体化する。 |
| 13 | `mixedMethod [.host] (.fixed .top) [.rvar 0]` | 拒否。メソッドが要求する path の位置へ host の範囲変数を渡す。 |
| 14 | `higherOrder (.local 1)` | 受理。x を直接値に保ち、x を参照する関数を非値 `paren(local 0)` として渡す。 |
| 15 | `higherOrder (.literal (.integer ⟨0, by decide⟩))` | 拒否。第一引数だけを0へ変え、元の x を前提にする関数が0を引数に取れると主張する。 |

名前付きの1〜3行は、`ordered(flag: Boolean,value: Unit) -> Boolean` へ、ソース順の `.cons (.paren .unit) (.cons (.literal (.boolean true)) .nil)` を渡す。`valueOf?` は paren を直接値として抽出しないので、全式数2に対する評価数は1である。参照だけを最後に `[1,0]` で宣言順へ並べる。

外部の4〜7行の契約と実引数は次の形である。sameValue の本体も同じ入力で検査する。非値の式へ等号を追加の仮定として与えず、その関数が宣言して満たす結果型を使う。

```text
sameValue(x: Integer) -> Integer{r | r = x}  （本体は x）
external same(x: Integer, y: Integer{r | r = x}) -> Unit
main(other: Integer, x: Integer) -> Unit
  same(y: sameValue(x), x: x)
```

`externalCall` はソース順のラベル `[y,x]`、positions `[1,0]`、式 `[sameValue(local index), local 0]` を保持する。index 0 は x、index 1 は other である。外部の型引数・辞書・範囲引数はいずれも空であり、6〜7行の `[path]` は呼出し元の範囲パラメータである。

辞書の8〜9行は、空の Marker クラスを使う `identity[T: Marker](value: T) -> T` である。main の引数は `[dictionary: Marker[Unit],value: Unit]` であり、頭は次の形、公開引数のラベルは `[value]`、positions は `[0]` である。辞書を公開の位置表へ混ぜない。

```lean
.funDicts "identity" [unit] [] [.local dictionary] ["value"] [unit]
```

メソッドの10〜13行は、値 kind のクラス MixPaths の `choose` に、範囲パラメータ一個 `[path]`、引数 `[path: PathIn[R],flag: Boolean]`、結果 `PathIn[R]`、空の効果を宣言する。main の局所は `[dictionary: MixPaths[Unit],path: PathIn[ix],flag: Boolean]` の逆順であり、頭の辞書は local 2、直接の path は local 1、非値の flag は `paren(local 0)` である。ラベルは `[path,flag]`、positions は `[0,1]`、明示の型引数と前置のメソッド自身の辞書は空である。メソッドの範囲引数を表の ranges の列と同じにする。

逆変の14〜15行の具体の型は次の Lean の定義である。`usesArgument` の関数の引数型に、前の x のスロットを参照する篩を置く。consume と main は同じ `[x,f]` の引数列を宣言する。ラベルは `[x,f]`、positions は `[0,1]`、型・範囲引数・辞書は空である。

```lean
sameArgument := Ty.refined int (Pred.eq (Term.var 0) (Term.var 1))
usesArgument := Ty.fn ["value"] [sameArgument] unit Eff.empty
params := [int, usesArgument]
args := Exprs.cons (.local 1) (.cons (.paren (.local 0)) .nil)
```

これは `f : (value: Integer{v | v = x}) -> Unit` の引数の位置である。14行では元の x と f の依存先が一致する。15行では0と任意の x を同一とは仮定しない。篩を外す、逆変の義務を捨てる、型の全体を普通の関数型へ置き換える処置は行っていない。

## 実行したコマンドと出力

コマンド中の `<lake-locked>` と `<locks>` は依頼された包みと共有のロックを表し、作業場所は `<repo>/formal` である。全て `-M 12288` の設定を使った。最終の既定 build と単位全体の A-L は取りまとめが別に実行する。

| 確認 | コマンド | 出力と終了 |
|---|---|---|
| 既存24行と追加15行の実入口 | `LAKE_LOCK_DIR=<locks> <lake-locked> codex build Benitoite.Release.Refinement.Surface.CheckedRangeEntryExamples Benitoite.Release.Refinement.Surface.ValueCallEntryExamples` | ValueCallEntryExamples は `✔ [1037/1038] Built …ValueCallEntryExamples (1.3s)`。39 guard 全て成功。同じコマンド全体は次行の構文ミスで終了1。 |
| 最初の Checked Range の検査 | 同上 | `✖ [1038/1038] Building …CheckedRangeEntryExamples (166s)`、`error: …:158:65: unexpected identifier; expected '}'`、167行にも同じ原因。`[lake-locked] wait=326s run=1067s rc=1`。成功の全体 build として扱わない。 |
| 修正後の Checked Range 16行 | `LAKE_LOCK_DIR=<locks> <lake-locked> codex env lean -M 12288 Benitoite/Release/Refinement/Surface/CheckedRangeEntryExamples.lean` | 終了0。`[lake-locked] wait=0s run=202s rc=0`。以下の出力を含む。 |
| 担当の差分の点検 | `git diff --check -- docs/design/01-spec/01-12-core-calculus.md formal/Benitoite/Release/Refinement/Surface/CheckedRangeEntryExamples.lean formal/Benitoite/Release/Refinement/Surface/ValueCallEntryExamples.lean` | 終了0、出力なし。 |

修正後の主要な出力は次のとおりである。

```text
(b 直接) 依存する長さの受理: true
(c 直接) 同じ長さの List の受理: true
(b 局所束縛) 依存する長さの受理: true
(c 局所束縛) 依存する長さの受理: true
(b) 実入口の結果: Except.ok PUnit.unit
(c) 実入口の結果: Except.ok PUnit.unit
(b 対照) 別の検査の List の拒否: true
(c 対照) 別の検査の List の拒否: true
(c 直接の対照) 長さ0の List の拒否: true
(d) 過剰な主張の拒否: true
(e) 未分岐の Result の拒否: true
[lake-locked] wait=0s run=202s rc=0
```

16行は受理・拒否の12行、旧経路の射影の閉じ方2行、現在の問い合わせへの有限の観測モデル2行からなる。最後の2行は否定した guard なので、診断の生の値は `false` であり、それが期待に一致する。39行は追加した15行と既存24行である。件数は各ソースの `^#guard` の行を数え、モジュールの成功と分けて照合した。

[entry.log](entry.log) は最初の target build の全出力、[checked-entry.log](checked-entry.log) は修正後の単一ファイルの全出力である。保存時には、作業木と elan の手元の絶対パスをそれぞれ `<repo>`・`<elan>` へ置換した。実行の終了状態・出力の行・所要は変更していない。

| 保存した記録 | バイト数 | SHA-256 |
|---|---:|---|
| entry.log | 220782 | `e5880ab35e9a8e279000eb495fa49dba03e7c4dd50c86c9f09e288423e05c796` |
| checked-entry.log | 4094 | `3af07b45197bcab62ec8b4fa82c5b77884a545dc83a6bde79362fcffd2261776` |


最初の失敗は、この担当が追加した二つの record 更新で、`with` と同じ行に書いた names・params の後から次の行へ移った body の字下げが揃わなかったことによる。`with` の直後から全フィールドを同じ字下げで書く形へ修正した。構文回復が以前の body を残したため、その実行では二つの拒否の guard も false になった。そこを実装の意味上の失敗や受理の根拠として使わず、修正後の全16行を単一ファイルで再検査した。

Checked Range の `comparison_lookup`・`certifiedInput`・`accepted`・既存の `model_stage_eq` の四つの `#print axioms` も同じ単一ファイルで成功し、全て `[propext, Classical.choice, Quot.sound]` だけだった。単位全体の監査は取りまとめの A-L に残す。

## 有限の観測モデルの確認の範囲

従来の直接の二件には、実際に失敗した長さの問い合わせへ、二通りの深さ0・1の観測環境を当てる反モデルの再現があった。今回も `certifiedInput`・`bodyQueries`・`requestedQueries`・`lengthQueries` から現在の実入口の問い合わせを生成する。古い問い合わせを固定して、その事実を単に否定したものではない。`logicProof` は証明書を供給した場合も `query := some …` を保持する定義なので、供給によって元の問い合わせを捨てない。

更新した字面は `#guard !(checked_model% …)` であり、現在の二件について表示される `modelOnQueries` の値は false である。これは、従来の再現用の二観測環境が現在の問い合わせの反モデルにならないことを確かめる。全てのモデルを列挙した判定や、全反モデル不在の独立の証明とはしない。現在の受理そのものは、別に同じ実入口と証明書の再検査が成功した結果である。

`closedProjection` の旧経路の補助の二件は変更していない。全件を再束縛した場合の篩を外へ閉じる従来の動作を、今回の値を保持する呼出しとは区別して確認する。

## 試験の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 元の直接値を保持し、非値だけを束縛して標準の依存する長さの契約を実入口で使えることを守る。名前付きの配置、辞書、範囲、外部の依存引数、逆変の位置の篩の義務も保つ。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 全引数を再束縛する、評価数を全引数数と混同する、位置表を評価列の短い長さへ切り詰める、別の成功値の欄を同じと扱う、辞書の位置や範囲の個数・種類、逆変の篩の義務を省く変更で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** L.13c の既存24行は全値の経路を主に使い、元の引数数と非値の束縛数が異なる配置を確かめない。既存の実入口の材料を共有し、同じ二つのモジュールの表へ行を追加した。別の検査の成功値と空の List は、長さの契約の負の対照として同じ入口で確認する。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。既存の実入口と有限の宣言材料、実際の標準表、推論と独立した再検査を使う。本番に試験専用の API は追加しない。

大きな具体値・深い入れ子を追加せず、具体の整数は既存の0・9と対照の0だけを使う。ValueCall のモジュールは1.3秒で検査できた。Checked Range は既存の標準表と証明書の計算を含む非計算可能な実入口を cbv で検査し、既存の長い例に三つの対照を加えたもので、修正後の全ファイルは202秒だった。Rust の試験・gc-stress・全比較はこの担当では実行していない。
