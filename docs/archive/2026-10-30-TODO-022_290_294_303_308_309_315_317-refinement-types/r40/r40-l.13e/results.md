# R40-L.13e 射影を局所に束縛して使う形の実入口の確かめ（Lean）

2026-11-20。Claude（Opus 5.5 のサブエージェント）が行った。基準 B_WORK は `9816b89d4c3db33ab291ab97db2c1181a9a2d3f6`、作業枝は `m014/r40-lean-merge` である。git の書き込み操作はしていない。入力と `#guard` は `formal/Benitoite/Release/Refinement/Surface/CheckedRangeEntryExamples.lean`（以下「例のモジュール」）の末尾の節「射影を局所に束縛し、その関係を注釈の篩と引数の篩で使う形」に置いた。既存の定義・`#guard` の期待・公理・信頼条件・主な言明は変えていない。

## 結論

- 同じ成功値 `c` の射影を局所に束縛し、その関係を注釈の篩（f1）や引数の篩（f3）で使う形は、**証明書なしでは型付けの段で拒否し、核の検査（`Certificate.check`）を通る証明書を載せると受理する**。CheckedLength（h）と CheckedIndex（i）の同じ形も同じである。
- 別の検査の成功値の端点を混ぜる形（g1・g2）は、証明書の有無によらず型付けの段（`rejected`、理由 `type or certificate check failed`）で拒否する。
- **R40.12 の探索入力の字面（f2。注釈付きの束縛 `bind n: Integer{q | low <= q} <- Range.value(c)` に射影の呼び出しを直接置く形）は、証明書付きでも拒否する。** 同じ位置 `[0,0,1,0,1,0,1,0]` に二つの問い合わせ（呼び出しの結果を注釈の型へ渡す部分型の義務と、呼び出しの引数 `c` の篩の義務）が並び、個々には証明書があるが、`logicCertificates` の鍵（位置と番号）で一つの証明書が両方を閉じない。R40-L.08a の形 D と同じ理由である。`bind x <- Range.value(c)` で一度局所に束縛してから `bind y: Integer{q | m <= q} <- x` とする f1 は受理する。

## 入力と判断

`#guard` の「拒否」は、実入口 `CheckAccept.checkProgramAccepted` が `.error (.typing e)` を返し、`e.kind = rejected` かつ `e.path` が表の位置であることを確かめた（例のモジュールの `localRejectedAt`）。「受理」は `.ok ()`（`localAccepted`）である。

| 行（例のモジュールの定義） | 形 | 証明書なし（`input`） | 証明書付き（`wideCertifiedInput`） |
|---|---|---|---|
| f1 `integerLocalBoundDef` | 同じ `c` の minimum・value を局所に束縛し、注釈の篩 `m <= q` | 拒否（型付け、位置 `[0,0,1]`） | 受理 |
| f2 `integerLocalDirectDef` | R40.12 の探索入力（注釈付きの束縛に `Range.value(c)` を直接） | 拒否（型付け、位置 `[0,0,1]`） | 拒否（型付け、位置 `[0,0,1]`） |
| f3 `integerLocalArgDef`（＋`atLeast`） | 局所の `m`・`x` を `m <= x` を要する引数へ | 拒否（型付け、位置 `[0,1,1]`） | 受理 |
| g1 `integerLocalOtherCheckedDef` | `m` を `d` から、`x` を `c` から取り、注釈の篩 `m <= q` | 拒否（型付け、位置 `[0,0,1]`） | 拒否（型付け、位置 `[0,0,1]`） |
| g2 `integerLocalOtherArgDef`（＋`atLeast`） | g1 の `m`・`x` を `atLeast` の引数へ | 拒否（型付け、位置 `[0,1,1]`） | 拒否（型付け、位置 `[0,1,1]`） |
| h `lengthLocalBoundDef`（＋`atMost`） | CheckedLength: lengthMaximum・lengthValues を局所に束縛し、長さの篩付きの引数へ | 拒否（型付け、位置 `[0,1,1]`） | 受理 |
| i `indexLocalBoundDef` | CheckedIndex: indexValue を局所に束縛し、注釈の篩 `0 <= q` | 拒否（型付け、位置 `[0,0,1]`） | 受理 |

位置は関数の本体（`[0, 関数の番号, 1]`）である。f3・g2・h は補助の関数を番号0に置いたので `[0,1,1]` になる。

### BNT の字面（`refinement_domains` の行へ写す形）

注釈の無い `bind` の束縛の型は、交換の書き出しが書く推論した型（依存先を `c` に置き換えた契約の結果の型。R40-L.08a の `resultTy` と同じ）として例のモジュールに書いた。成功値 `c` の型は、検査関数の結果の型引数の篩付き data（`checkedIntegerType` など）である。

f1（受理の見込み。仮名 `integerLocalBoundDef`）:

```benitoite
import Benitoite.Unofficial.Range
function integer(v: Integer) -> Boolean
  return match Range.checkInteger(minimum: 0, maximum: 9, value: v) with
    case Result.Ok(c) ->
      bind m <- Range.minimum(c)
      bind x <- Range.value(c)
      bind y: Integer{q | m <= q} <- x
      m <= y
    case Result.Error(_) -> false
  end match
end function
```

f2（R40.12 の探索入力と同じ字面）:

```benitoite
import Benitoite.Unofficial.Range
function integer(v: Integer) -> Boolean
  return match Range.checkInteger(minimum: 0, maximum: 9, value: v) with
    case Result.Ok(c) ->
      bind low <- Range.minimum(c)
      bind n: Integer{q | low <= q} <- Range.value(c)
      low <= n
    case Result.Error(_) -> false
  end match
end function
```

f3:

```benitoite
import Benitoite.Unofficial.Range
function atLeast(m: Integer, x: Integer{q | m <= q}) -> Unit
  return ()
end function
function integer(v: Integer) -> Unit
  return match Range.checkInteger(minimum: 0, maximum: 9, value: v) with
    case Result.Ok(c) ->
      bind m <- Range.minimum(c)
      bind x <- Range.value(c)
      atLeast(m: m, x: x)
    case Result.Error(_) -> ()
  end match
end function
```

g1（拒否の見込み。仮名 `integerLocalOtherCheckedDef`）:

```benitoite
import Benitoite.Unofficial.Range
function integer(v: Integer, w: Integer) -> Boolean
  return match Range.checkInteger(minimum: 0, maximum: 9, value: v) with
    case Result.Ok(c) ->
      match Range.checkInteger(minimum: 0, maximum: 9, value: w) with
        case Result.Ok(d) ->
          bind m <- Range.minimum(d)
          bind x <- Range.value(c)
          bind y: Integer{q | m <= q} <- x
          m <= y
        case Result.Error(_) -> false
      end match
    case Result.Error(_) -> false
  end match
end function
```

g2: g1 の `atLeast` 版（f3 の `atLeast` を置き、内側の腕を `bind m <- Range.minimum(d)`、`bind x <- Range.value(c)`、`atLeast(m: m, x: x)` とし、戻り値を `Unit`、失敗の腕を `()` にする）。

h（CheckedLength）:

```benitoite
import Benitoite.Unofficial.Range
function atMost(n: Integer, ys: List[Integer]{v | List.length(v) <= n}) -> Unit
  return ()
end function
function length(xs: List[Integer]) -> Unit
  return match Range.checkLength(minimum: 0, maximum: 9, values: xs) with
    case Result.Ok(c) ->
      bind n <- Range.lengthMaximum(c)
      bind ys <- Range.lengthValues(c)
      atMost(n: n, ys: ys)
    case Result.Error(_) -> ()
  end match
end function
```

i（CheckedIndex）:

```benitoite
import Benitoite.Unofficial.Range
function index(xs: List[Integer], i: Integer) -> Unit
  return match Range.checkIndex(index: i, values: xs) with
    case Result.Ok(c) ->
      bind k <- Range.indexValue(c)
      bind j: Integer{q | 0 <= q} <- k
      ()
    case Result.Error(_) -> ()
  end match
end function
```

## 証明書

`wideCertifiedInput` は、実入口と同じ準備・推論（`bodyQueries`）で求めた問い合わせごとに、否定標準形の上で、原子の矛盾か、線形の事実を係数1で四つまで足して全係数0・負の上限になる組を探す（`sumConflict`。`RangeProjectionEntryExamples` の三つまでの探索を四つまでにした）。得た反証を `Certificate.check` で再検査し、**同じ位置の全ての問い合わせで通る**証明書だけを `logicCertificates` に渡す。通らなければ none（検査器の既定の候補）であり、含意の義務を省かない。受理の根拠は実入口の再検査である。

- f1 の線形の含意は `m = min(c)`・`x = value(c)`・`min(c) <= value(c)` から `m <= x` で、ゴールの否定を足した四つの係数1の和で閉じる。既存の `certifiedInput`（二つの組だけを探す）では足りないので、新しい探索を別に置いた（既存の `accepted` は変えていない）。
- 調査の表示（[local-01.log](local-01.log)・[local-02.log](local-02.log) の「問い合わせ」）では、f1・f2・f3・h・i の各問い合わせに個々の証明書がある。f2 は位置 `[0,0,1,0,1,0,1,0]` が二回現れ、共有の証明書が無いので拒否する。
- g1・g2 の証明書付きの評価は、既定の `maxRecDepth 4096` で cbv が深さの上限に達したので、その2行だけ `set_option maxRecDepth 65536 in` を付けた。

## 実行したコマンドと出力

| コマンド | 結果 |
|---|---|
| `remote-lake.sh claude env lean -M 12288 …/CheckedRangeEntryExamples.lean`（1回目、表示だけ） | 終了1（g1・g2 の証明書付きの3行が `maxRecDepth` の上限）。外側 767 秒。[local-01.log](local-01.log) |
| 同（2回目、`#guard` に置き換え） | 終了0。新しい `#guard` 14 件とも真。外側 601 秒。[local-02.log](local-02.log) |
| `/usr/bin/time -l remote-lake.sh claude build`（既定の build） | 終了0、`Build completed successfully (2572 jobs)`、error 0 件・`sorry` 0 件。外側 891.53 秒（推論サーバの実行 891 秒）。`/usr/bin/time` の最大常駐量 10436608 バイトは手元の ssh の包みのもので、サーバの Lean の常駐量ではない。[build.log](build.log) |
| `remote-lake.sh claude env lean -M 12288 …/r40-l.13e/axioms.lean`（A-L） | 終了0、`A-L PASS: 2 modules, 3262 declarations; axioms ⊆ [propext, Classical.choice, Quot.sound]`。主な定理11件の `#print axioms` も同じ集合。[axioms.log](axioms.log) |
| `python3 …/r40-l.13e/statements.py`（BASE `9816b89d4…`） | 終了0、`PASS`。[statements.log](statements.log) |

## 処理系の R40.12a への申し送り

1. f1・f3・h・i は、Lean が**証明書付きで受理し、証明書なしでは拒否する**形である。処理系が証明書の書き出しなしに受理するなら、R40.01b と同じく「証明書付きで Lean が受理する形」として記録し、証明書の書き出しは R50 に残す（R40.12a 設計の第4.4節の扱い）。
2. **f2（R40.12 の探索入力の字面）は、Lean が証明書付きでも拒否する。** 処理系が R40.12a の後にこの字面を受理すると、Lean より広く受理する（P1 に反する）。`refinement_domains` の受理の行には f1（`bind x <- Range.value(c)` で一度束縛してから注釈付きの束縛へ渡す形）を使い、f2 は拒否の行にするか、処理系の同じ位置の二つの義務の扱いを Lean と合わせるかを取りまとめで決める必要がある。
3. g1・g2 は拒否の行（R40.12 の完了条件の「別の CheckedInteger の端点を混ぜる拒否」）にそのまま使える。
