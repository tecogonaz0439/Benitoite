# R40-L.11e 局所を挟む長さの例の拒否の原因（Lean）

2026-11-20。基準 B_WORK は `31f622883a78f944a31ec6cc616ff559bad36d94`、作業枝は `m014/r40-lean-x` である。`<repo>` はこの作業木を表す。git の書き込み操作はしていない。同じ作業木の R40-L.10g のファイル（`Surface/MapSetHigherEntryExamples.lean` と `r40/r40-l.10g/`）には触れていない。

## 結論

`lengthMapLocalJson` の拒否は、型付けの段（`typing.rejected`）で起きる。復号・準備・表検査は通る。本体の推論は成功し、問い合わせは return の位置 `[0,0,1,1,1,0]` の一つだけで、その含意 `n = L(m) ∧ L(m) = L(xs) ⇒ n = L(xs)`（推移）が閉じない。理由は証明書の欠けである。`logicCertificates` が空なので `CheckInfer.logicProof` は自動の候補（`CheckPropositional.candidate`）に頼るが、この候補は同じ原子の矛盾と閉じた述語だけを探し、線形の結合を探さない。候補が無いので閉じた葉に落ち、検査器が断る（`Decision.rejected`）。R40.08 の申し送りの読みは正しかった。規則の不足や層の切り捨てではない。

同じ入力に、その問い合わせを係数1の線形結合で閉じる反証の証明書を載せた `lengthMapLocalCertJson` は、実入口 `checkProgramAccepted` が受理する。List.tail を局所を挟んで呼ぶ形も同じ原因で、証明書が無いと断り（`tailAppendLocalJson`）、載せると受理する（`tailAppendLocalCertJson`）。手順4の停止条件（証明書以外の原因）には当たらない。

## 処理系の R40.01b・R40.07 が読む表

| 入力（JSON の名前） | BNT の字面（交換の入力の形） | `logicCertificates` | Lean の判断 | 段と理由 |
|---|---|---|---|---|
| `lengthMapLocalJson` | 下の「入力 A」 | 空 | 拒否（`#guard rejected`） | 型付け。`[0,0,1,1,1,0]` の推移の含意が自動の候補で閉じず `rejected` |
| `lengthMapLocalCertJson` | 入力 A と同じ | 1件（鍵 `[0,0,1,1,1,0]`・`index 0`） | 受理（`#guard accepted`） | 全段を通る |
| `tailAppendLocalJson` | 下の「入力 B」 | 空 | 拒否（`#guard rejected`） | 型付け。Some の腕の `[0,0,1,1,1,0,1,1,0,0]` が自動の候補で閉じず `rejected` |
| `tailAppendLocalCertJson` | 入力 B と同じ | 1件（鍵 `[0,0,1,1,1,0,1,1,0,0]`・`index 0`） | 受理（`#guard accepted`） | 全段を通る |

入力 A（R40.01b の行18の局所を挟む形と同じ。注釈は利用者が書いたもの）:

```benitoite
function probe(xs: List[Integer], f: function(value: Integer) -> Integer) -> Integer{v | v = List.length(xs)}
  bind m: List[Integer]{v | List.length(v) = List.length(xs)} <- List.map(xs: xs, f: f)
  bind n: Integer{v | v = List.length(m)} <- List.length(xs: m)
  return n
end function
```

入力 B（交換の入力の形。`t` の let の型は、注釈の無い束縛が書き出す型である。下の guard で推論した型との一致を確かめた）:

```text
function probe(xs: List[Integer]) -> Unit
  bind a: List[Integer]{v | List.length(v) = List.length(xs) + 1} <- List.append(xs: xs, x: 1)
  bind t: Option[List[Integer]]{tail の結果の篩を a へ置いたもの} <- List.tail(xs: a)
  match t
    case Option.None -> ()
    case Option.Some(ys) ->
      bind u: List[Integer]{v | List.length(v) = List.length(xs)} <- ys
      ()
end function
```

入力 B は R40.07 の処理系の行「P3 row18 local append then tail relates to xs」と義務は同じ（Some の欄の長さ = `L(xs)`）だが、形が二点異なる。処理系の行は `bind a`・`bind t` に注釈が無く、Some の腕で `same(xs: xs, ys: ys)` を呼ぶ。入力 B は既存の `tailAppendJson` に合わせ、Some の腕を篩付きの `bind u` にした。`a` の注釈は推論した型と同じである。このため問い合わせの位置（`[0,0,1,1,1,0,1,1,0,0]`）は、処理系の行の `same` の引数の位置とは一致しない。

### 失敗した問い合わせ（証明書が無い入力）

番号は問い合わせの文脈の de Bruijn の番号である（[diagnostics.log](diagnostics.log) の `failed`）。

| 入力 | 位置 | 前提（要点） | ゴール |
|---|---|---|---|
| A | `[0,0,1,1,1,0]` | `n` の Integer の範囲2件、`n = L(m)`、`L(m) = L(xs)`（var0=n、var1=m、var3=xs） | `n = L(xs)` |
| B | `[0,0,1,1,1,0,1,1,0,0]` | `t` と照合対象の束縛の tail の篩（各2件の選言）、`L(a) = L(xs) + 1`、`L(ys) = L(照合対象.Some.0)`、照合対象は Some・None でない（var0=ys、var1=照合対象、var2=t、var3=a、var4=xs） | `L(ys) = L(xs)` |

どちらも案内の問い合わせはこの一件だけである。入力 A の二つの bind の注釈の篩は、List.map と List.length の署名の篩を引数で置き換えたものと同じであり、束縛の位置には問い合わせが現れない。

### 証明書の中身の要点

どちらも `Certificate.refute` の一つの反証で、`actions` は空である。検査器は前提の連言とゴールの否定を否定標準形にし（`normalize`）、等号は二つの `≤` に、否定した等号は二つの `≤ -1` の選言になる。

| 入力 | 鍵の数 | 反証の形 |
|---|---|---|
| A | 8 | 前提の連言を12回 `consume` して線形の事実を並べ、否定したゴールを `cases` で分ける。左（`n - L(xs) ≤ -1`）は事実 3・5・6、右（`L(xs) - n ≤ -1`）は事実 2・4・6 を係数1で結合（`combine`）すると係数が全て0で上限 -1 となり、`closeLinear 7` で閉じる |
| B | 12 | 使わない選言（None の側と、t の側の篩）を `discardTodo` で捨て、照合対象の Some の側の選言を `cases` で分ける。左（Some でない）は腕の事実「Some である」と `closeAtom 5 0` で閉じる。右は否定したゴールを `cases` で分け、`L(ys) = L(照合対象.Some.0)`・`L(照合対象.Some.0) = L(a) - 1`・`L(a) = L(xs) + 1` の向きを選んだ3件にゴールの否定を加えた4件を係数1で結合して `closeLinear 9` で閉じる |

証明書は [diagnostics.lean](diagnostics.lean) が作った。実入口と同じ準備・推論で失敗した問い合わせを取り出し、選言を先に捨てて試し、葉で原子の矛盾か係数1の線形結合（4件まで）を探す。見つけた証明書を `LogicCertificate.result` で再検査し（両方 `proved`）、`LogicCertificateEntry` の JSON を表示する。例の二つの `...CertJson` は、証明書の無い入力の `"logicCertificates":[]` を、表示した一件の行に置き換えたものである。この台本は証明書の作り方の記録であり、受理の根拠は例のモジュールの `#guard`（実入口の再検査）である。

## 読んだ定義

行は作業後の作業木のものである。

| 定義 | 場所 | 読んだ点 |
|---|---|---|
| `accepted`・`rejected` | `formal/Benitoite/Exchange/UserRefinedEntryExamples.lean` 123・128 行 | 復号・準備・表検査の成功を要し、`rejected` は `typing` の `kind = rejected` だけを数える |
| `CheckAccept.checkProgramAccepted` | `Surface/CheckAccept.lean` 16 行 | 型付け（`checkProgram`）の後に必須の判定の受理 |
| `CheckTables.checkProgram` | `Surface/CheckTables.lean` 21 行（`checkNamed` は 15〜16 行） | 関数の位置は `[0] ++ [番号]` |
| `CheckDeclarations.checkDef`・`bodyResult` | `Surface/CheckDeclarations.lean` 128 行・13 行 | 本体の位置は `位置 ++ [1]`。推論の後に `checkBlockAt` で再検査し、失敗は `proofFailure` |
| `Check.proofFailure` の理由 | `Surface/CheckEntrypoints.lean` 20 行 | `"type or certificate check failed"`・`rejected` |
| `CheckInfer.logicProof` | `Surface/CheckInferCertificates.lean` 26 行 | 交換の証明書を優先し、無ければ同じ前提、閉じた述語、`CheckPropositional.candidate` の順 |
| `CheckPropositional.candidate`・`search` | `Surface/CheckPropositional.lean` 61 行・46 行 | 原子の矛盾と閉じた述語だけを探す。冒頭の説明に「整数の不等式の探索は行わない」 |
| `CheckDiagnostics.guideQueries`・`certificateDecision` | `Surface/CheckDiagnostics.lean` 48 行・64 行 | 案内に残る全ての問い合わせと三値の判定 |
| `LogicCertificate.result` | `Surface/CheckSubtyping.lean` 49 行 | `checkAccounted` の結果を `proved`・`unknown`・`rejected` に分ける |
| `Certificate.check` | `Release/Refinement/CertificateKernel.lean` 9 行 | `refute` は鍵の表を作り、前提の連言とゴールの否定を正規化して反証を検査する |
| `normalize` | `Release/Refinement/LogicNormalization.lean` 15 行 | 等号は二つの `≤`、否定した等号は `≤ -1` の選言 |
| `CertificateKernel.refute` | `Release/Refinement/RefutationSyntax.lean` 65 行 | `consume`・`cases`・`derive`・`closeLinear`・`closeAtom`・`discardTodo` |
| `LinearStep.check`・`linearCombination` | `Release/Refinement/LinearCombination.lean` 54 行・15 行 | 非負の係数の結合が `expected` と一致することを確かめる |

段ごとの評価は [diagnostics.lean](diagnostics.lean) で行った。両方の入力で、復号と準備が成功し、`outside` は空、構成子・record・実装名は真、未知の組込みは無かった。実入口の出力は `EntryError.typing { path := [0, 0, 1], reason := "type or certificate check failed", kind := rejected }` である。同じ準備の入力で `inferBlockExpected`（`checkDef` と同じ `telQ` の行と位置 `[0,0,1]`）は成功し、案内の問い合わせは各1件、その判定は `rejected` だった。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| `formal/Benitoite/Exchange/UserRefinedEntryExamples.lean` | 入力の字面3件（`tailAppendLocalJson`・`lengthMapLocalCertJson`・`tailAppendLocalCertJson`）と `#guard` 5件を追加。`#guard rejected lengthMapLocalJson` は期待を変えず、直前に拒否の理由のコメントを足した |
| `r40/r40-l.11e/diagnostics.lean`・`diagnostics.log` | 段ごとの評価、失敗した問い合わせ、証明書の生成と再検査の台本と出力 |
| `r40/r40-l.11e/axioms.lean`・`axioms.log` | A-L |
| 本書 | 新規 |

追加の `#guard`:

1. `accepted lengthMapLocalCertJson`
2. `rejected tailAppendLocalJson`
3. `accepted tailAppendLocalCertJson`
4. 入力 B の二つの let の型が、`Check.checkExpr` で推論した `List.append(xs, 1)` と `List.tail(a)` の型と `rawTyEq` で一致する（`closeCallResult` が値の引数の結果の篩を保つことと、手書きの let の型が書き出しの型と同じであること）
5. 既存の `rejected lengthMapLocalJson` の直前のコメント（期待は変えていない）

公理・信頼条件、主な言明、既存の定理、既存の `#guard` の期待は変えていない。新しい公開の定義・補題は無い。追加は非公開の字面と `#guard` だけである。

逆の期待（4件の受理と拒否を入れ替えたもの）を作業木の外の写しに置いて単独検査し、4件とも `did not evaluate to true` で失敗することを確かめた。guard 4 も、推論した型が篩の無い `Option[List[Integer]]` と一致しないことを同じ方法で確かめた。

## test-audit の作成時の関門

1. 守る契約: 局所を挟む List.map・List.length・List.append・List.tail の呼び出しで、署名の篩が実入口まで保たれ、残る線形の義務が交換の証明書で閉じること。証明書の無い同じ入力は型付けで断ること。
2. 失敗させる退行: 値の引数の結果の篩を落とす変更（guard 4 と受理の guard）、証明書の表の鍵の位置・番号の変更、証明書の検査の弱化（拒否の guard）、自動の候補を広げたときの期待のずれ（拒否の guard が受理に変わり、見直しを促す）。
3. 既存の検査で捕まらない理由: 既存の局所の例（`localJson`）は Integer の等号で線形の結合を要さず、`clampRefinedJson` は比較の篩で List の長さと局所の連鎖を持たない。`tailAppendJson` は非値の引数で層が落ちる形であり、局所を挟む形を持たなかった。同じ補助（`prepared`・`ready`・`accepted`・`rejected`）を使い、準備の処理は増やしていない。
4. 差し込み口: 要しない。本番のコード・規則は変えていない。

## 検査の記録

全ての lake は `LAKE_LOCK_DIR=<共有のロック> <main-repo>/private/tools/lean/lake-locked.sh claude <引数>` を formal/ で実行した。待ちはすべて0秒だった。

| 検査 | コマンドの引数 | 終了 | 走った時間 |
|---|---|---|---|
| 段ごとの評価と証明書の生成 | `env lean -M 12288 ../<改造>/r40/r40-l.11e/diagnostics.lean` | 0 | 1秒 |
| 例の単独検査 | `env lean -M 12288 Benitoite/Exchange/UserRefinedEntryExamples.lean` | 0 | 1秒 |
| A-L | `env lean -M 12288 ../<改造>/r40/r40-l.11e/axioms.lean` | 0 | 1秒 |
| 既定の build | `build` | 0 | 3秒（`Build completed successfully (2556 jobs).`、`Built Benitoite.Exchange.UserRefinedEntryExamples (1.6s)`、最大常駐量 2,577,170,432 バイト） |

build の生の記録は 284,883 バイト、SHA-256 は `f67064aedf5a553b3a875d65d11a715b7030032466b4b4589e7a4657d6c8b53b` である。全比較は走らせていない。

### A-L

[axioms.lean](axioms.lean) の11件（`CheckInput.prepare`、`checkProgramAccepted`・`checkProgramAccepted_sound`、`checkProgram`、`logicProof`、`CheckPropositional.candidate`、`LogicCertificate.result`、`Certificate.check`・`Certificate.sound_at`、`CertificateKernel.refute`、`LinearStep.sound`）は、全て `[propext, Classical.choice, Quot.sound]` に依存する（[axioms.log](axioms.log)）。許す範囲の内である。

## 処理系への申し送り

- **R40.01b**: 行18の局所を挟む形（入力 A）を Lean が断るのは、手書きの交換の入力に証明書が無いためである。`[0,0,1,1,1,0]`・`index 0` に推移の含意を閉じる証明書を載せた同じ入力を、Lean の実入口は受理する。処理系が `List.length` を精密にしてこの入力を受理し、書き出す交換の入力の `logicCertificates` に同じ鍵で `Certificate.check` を通る証明書を載せれば、Lean と処理系の判断は一致する。処理系の行18の期待（E0474 の拒否）を受理へ変えるかは取りまとめの判断である。処理系が実際に書き出す JSON をこの実入口で確かめることは、この単位では行っていない。
- **R40.07**: 局所を挟む List.tail の形（入力 B）も、証明書を載せれば Lean は受理する。処理系の行（注釈の無い束縛と `same` の呼び出し）とは形が異なるので、問い合わせの位置も異なる。処理系の行と同じ形の交換の入力を Lean で確かめるなら、`same` を二つ目の定義に持つ入力が要る。
- **自動の候補の範囲**: Lean の `CheckPropositional.candidate` は線形の結合を探さない。交換の入力に証明書を載せない手書きの例では、等号の推移のような線形の義務は常に断る。今後の例で局所を挟む形を足すときは、証明書の有無で受理と拒否が分かれることを期待に書く。
