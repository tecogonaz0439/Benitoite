# R40-L.16 and の条件の事実を真の枝へ渡す（Lean）

2026-11-20。基準 B_WORK は `1a53b020017ee2aedf2d28b2930ae5262bacb8e2`、作業枝は `m014/r40-lean-merge` である。git の書き込み操作はしていない。以下のパスの `S/` は `formal/Benitoite/Release/Refinement/Surface/` を表す。

## 1. 結論

`if a and b then … else … end if`（else if・else のない if を含む）の真の枝で、左辺 `a` の比較の事実と、`a` が真の文脈で評価した右辺 `b` の比較の事実を使えるようにした。偽の枝には何も足さない。変えた規則は表層の型付けの `E_And`（閉じた表層 `S/Rules.lean` と範囲を開いた表層 `S/OpenSurface.lean` の二構成子）だけであり、核の型付けの規則（statements.py が全バイトを照合する7ファイル）・脱糖・主な定理の言明は変えていない。値でない呼び出しの境界（J-R40-22）も変えていない。

- 実入口の例（新しいモジュール `S/AndConditionEntryExamples.lean`）で、`bind n <- List.length(xs: xs)` の後の `if 0 <= i and i < n then List.at(xs: xs, i: i) else 0 end if` と、処理系の property_library の "conjunction condition" の行を、証明書を載せた入力で受理する。証明書を渡さない入力ではどちらも断る（入れ子の if と同じ）。
- 偽の枝で真の事実を使う形、`or` の真の枝で左辺の事実を使う形、篩付きの引数を持つ `List.at` を篩の無い関数型の位置へ渡す形（逆変の探り）は、証明書の有無によらず断る。
- 既定の `lake build` は通り（第5節）、既存の `#guard` の判断は変わっていない（既存のファイルで直したのは `Synth` の無名の構成子の欄の数だけ）。主な言明の照合は PASS、A-L は許容集合の内である。

## 2. 調べたこと（やること1）

- **and の評価と脱糖**: and は脱糖で `let x ⇐ ⟦e1⟧ in if x then ⟦e2⟧ else return false` になる（`S/Desugar.lean` の `.and`）。短絡の専用の核の構文は無い。
- **型付け**: 表層の `E_And` は、左辺の型 a の真の事実 Φr の下で右辺を `Boolean` に型付け、結果の型を篩の無い `Boolean` に固定していた。推論（`CheckInfer`・`CheckOpenInfer` の `.and`）も結果を `Boolean` にする。条件分岐の `E_If`・`E_ElseIf`・`E_IfOnly` は条件の型の篩から枝の事実を導く（`branchFacts`・`boolHints`）ので、条件が and だと篩が無く、事実が渡らなかった。
- **案内の再検査と健全性**: 検査器（`S/CheckNoRangeClauses.lean`・`S/CheckOpen.lean` の `checkExprAt`）が案内から表層の導出を作り（`S/CheckExprControlSound.lean`・`S/CheckOpenExprControlSound.lean` の `and_step`）、性質1（`S/Property1.lean`・`S/OpenSurfaceProperty1.lean`）が表層の導出から核の導出を作る。推論器の出力は信頼せず、検査器で再検査する。
- **最小の変更の場所**: `E_And` の結果の型を一般化すれば、条件分岐の規則は変えずに条件の型の篩から事実を導ける。脱糖の if の二つの枝（右辺と false）がともに結果の型を持てば、性質1は既存の if の補題（`ite_typed`・`if_core`）で示せる。したがって表層の型付けの規則・検査器・健全性・推論で済み、核の型付けまで及ばない。

## 3. 変えた規則と実装

### 3.1 表層の規則 `E_And`（閉じた表層と開いた表層）

```text
E_And : HasTypeQ Φ .other lhs a ε → Ordinary a → LeQ (Γ.extend a) Φ↑ a↑ Boolean →
        (∀ q ∈ Φr, Entails ((Γ.extend a).facts ++ boolCond (var 0) true :: Φ↑) q↑) →
        HasTypeQ Φr p rhs b ε →                          -- 従来は rhs : Boolean
        HasTypeQ Φ p (literal (boolean false)) b ε →     -- 追加（脱糖の偽の枝）
        Ty.Declared D.core C Γ b →                       -- 追加
        HasTypeQ Φ p (and lhs rhs) b ε                    -- 従来は結果 Boolean
```

b = `Boolean` とすれば従来の規則と同じ判断になる（検査器の子が二つの案内がそれを作る）。

### 3.2 証明

| ファイル | 変更 |
|---|---|
| `S/Property1.lean` | `E_And` の場合を `ite_typed` に、偽の枝を `shift_one` と新しい補題 `facts_lift_cond` で渡す |
| `S/Property1Control.lean` | `facts_lift_cond`（条件の真偽の事実を一つ加えた文脈で元の事実の列を導く） |
| `S/OpenSurfaceBasicExpr.lean`・`S/OpenSurfaceProperty1.lean` | `and_core` を結果の型 b・false の導出・Declared を受ける形にし、`if_core` に Φn = Φ で渡す |
| `S/ScopedProof.lean`・`S/OpenSurfaceScoped.lean` | 引数の数の変更だけ |
| `S/OpenSurface.lean` | `rebuild` の `E_And` の引数の数 |
| `formal/Benitoite/Release/Refinement/SurfaceCheckedMainExamples.lean` | `Synth` の無名の構成子に新しい欄を足す（第6節の3） |
| `formal/Benitoite.lean` | 末尾に `import Benitoite.Release.Refinement.Surface.AndConditionEntryExamples` の一行 |

### 3.3 検査器と健全性

`checkExprAt` の `.E_And` に子が三つの案内 `[gl, gr, gf]` を加えた（閉じた側と開いた側）。左辺・Ordinary・部分型・左辺の事実は従来と同じに検査し、右辺を左辺の事実の下で期待型 a に、`false` を子の位置2で元の事実の下で期待型 a に検査し、a の Declared を検査する。子が二つの従来の案内は、結果の型 Boolean の導出（false は `E_Literal` を `E_Sub` で効果だけ広げる）として健全性を示した。`S/CheckInferRequests.lean` は三つの子の案内の継続の要求を左右の子から集める。

### 3.4 推論（`S/CheckInfer.lean`・`S/CheckOpenInfer.lean`）

`Synth` に欄 `condAs : Option (Ty × Eff × List Pred × Guide)`（既定 none）を加えた。関係を付ける候補（`bindingMode = related`）の `.and lhs rhs` で、次の篩付きの版を作る。

1. Fa: 左辺の真の事実（従来の `branchFacts` の結果から外側の事実 Φ を除いたもの）。左辺が版を持つ and なら、その型と事実（`trueFacts` で検査した列）を使い、右辺をその事実の下で推論し直す。
2. Fb: 右辺の型の各篩を true で開いた述語。右辺が版を持つ and なら、その事実。Fb は個別に検査しない。
3. b = `Boolean{v | not (v = true) or (Fa and Fb)}`（`andType`。事実は束縛の下へ一つ移す）。
4. 案内は子が三つの `E_And`: 左辺（従来と同じ位置）、右辺を `E_Sub` で b へ広げる（部分型の証明書は位置 `path ++ [3]`、番号 0）、`false` を `E_Refine` で b にする（証明書は位置 `path ++ [2]`、番号 0。効果が空でなければ外側に効果だけの `E_Sub`）。左辺の事実の証明書は従来の `boolHints` と同じ位置 `path`・番号 `1 + i`。
5. 版を付ける条件: Fa ++ Fb が空でない、右辺から b への部分型が通る又はその位置に外部の証明書がある、false の篩が通る又は外部の証明書がある、b の注釈が通る。満たさなければ版を付けない（従来の推論と同じ）。

`.paren` は子の版を `E_Paren` で包んで受け渡す。`.ite`・`.elseIf`・`.ifOnly` は条件の推論結果を `condition` で読み、版があれば条件の型を b、真の枝の事実を Φ に Fa・Fb を順に加えた列（`trueFacts`。各事実を b の篩から、if の位置 `path`・番号 `1 + i` の証明書で検査し、拒否されたものは外部の証明書が無ければ除く）、偽の枝の事実を Φ とする。版が無ければ従来の `branchFacts`・`boolHints` のままである。ordinary の候補、条件の位置にない and、or は従来のまま Boolean である。

途中の誤り（第6節の1）を直した後の形では、受理に使う問い合わせはすべて最終の案内に記録される（探索で拾えない問い合わせは無い）。

### 3.5 文書

`docs/design/01-spec/01-12-core-calculus.md` の「演算子」の節（E_Binary・E_Neg の一般化の段落の後）に、`E_And` の結果の型の一般化と、推論の版・枝の事実の決まりを【決定】として加えた。

## 4. 例の判断（`S/AndConditionEntryExamples.lean`）

宣言表・入力・証明書の探索は R40-L.15g の `SafeGetEntryExamples` を写した（非公開なので写した）。全ての拒否は型付けの段の `rejected`・`"type or certificate check failed"`（推論が成功した後の義務の再検査）である。`proofRejected` は証明書の有無の両方でこの段で断り、推論が求めた問い合わせの中に核の検査を通る証明書を持たないものがあることまで確かめる。共通の頭は `function probe(xs: List[Integer], i: Integer) -> Integer` で、「束縛」は `bind n <- List.length(xs: xs)`（注釈なし）である。

| 行 | 本体 | 証明書なし | 証明書あり |
|---|---|---|---|
| (i) `atAndBoundDef` | 束縛、`return if 0 <= i and i < n then List.at(xs: xs, i: i) else 0 end if` | 拒否 | **受理** |
| (i 括弧) | 条件を `(0 <= i and i < n)` | 拒否 | **受理** |
| (i 文) | `function use(...) -> Unit`、束縛、`if 0 <= i and i < n then bind x <- List.at(xs: xs, i: i) () end if`、`()` | 拒否 | **受理** |
| (i 左の入れ子) | 条件を `(0 <= i and i < n) and 0 <= n` | 拒否 | **受理** |
| (i 右の入れ子) | 条件を `0 <= n and (0 <= i and i < n)` | 拒否 | **受理** |
| (i else if) | `if 0 <= i and i < n then List.at(…) else if 0 <= i then 0 else 0 end if` | 拒否 | **受理** |
| (i 入れ子)（R40-L.15g と同じ） | 束縛、`if 0 <= i then if i < n then List.at(…) else 0 end if else 0 end if` | 拒否 | 受理（変化なし） |
| (i 呼び出し) | 束縛しない `if 0 <= i and i < List.length(xs) then List.at(…) else 0 end if` | 拒否 | 拒否（J-R40-22 の境界、変化なし） |
| (ii) | 束縛、`if 0 <= i and i < n then 0 else List.at(…) end if` | 拒否 | 拒否 |
| (ii 片側) | 束縛、両方の枝で `List.at(…)` | 拒否 | 拒否 |
| (iii) | `function nonneg(k: Integer{v \| 0 <= v}) -> Integer` を置き、束縛、`if 0 <= i or i < n then nonneg(k: i) else 0 end if` | 拒否 | 拒否 |
| (iii 対照 and) | 同じ形を `and` に | 拒否 | **受理** |
| (iii 対照 or の偽) | `if i < 0 or i < n then 0 else nonneg(k: i) end if` | 拒否 | 拒否 |
| (iv) conjunction | `function conjunction(low: Integer, high: Integer{h \| low <= h}, x: Integer) -> Integer{v \| low <= v and v <= high}`、`if low <= x and x <= high then return x end if`、`return low` | 拒否 | **受理** |
| (iv 対照) | 条件を `low <= x and x <= x` | 拒否 | 拒否 |
| (iv 入れ子) | `if low <= x then if x <= high then return x end if end if` | 拒否 | 受理 |
| (v 対照) | `function take(g: function(xs: List[Integer], i: Integer) -> Integer) -> Integer` と篩の無い `plain` を置き、束縛、`if 0 <= i and i < n then take(g: plain) else 0 end if` | 受理 | （調べていない） |
| (v) 逆変の探り | 同じ位置で `take(g: List.at)` | 拒否 | 拒否 |

(v) で失敗する問い合わせは一つで、位置 `[0,1,1,1,0,1,0,3,1,0]`、前提に外側の `0 <= i`・`i < n` の事実（and の真の枝の事実）があるが、目標は関数の値の引数 `i'` についての `0 <= i' ∧ i' < L(xs')` である。期待の型の引数 `i: Integer` が `List.at` の篩付きの引数の部分型でないので、外側の事実があっても断る。

(i) の問い合わせ（位置・番号・探索が見つけた証明書）:

```text
([0,0,1,1,0], 1, refute) ([0,0,1,1,0], 2, refute)        -- if の真の枝の事実 Fa・Fb（b の篩から）
([0,0,1,1,0,0], 1, refute)                               -- and の左辺の真の事実（従来と同じ位置）
([0,0,1,1,0,0,3], 0, refute)                             -- 右辺から b への部分型
([0,0,1,1,0,0,2], 0, refute)                             -- false の篩
([0,0,1,1,0,1,0,2,1], 0, refute)                         -- List.at の添字の義務
```

(iv) の問い合わせは位置 `[0,0,1,0]`（ifOnly）の番号 1・2、and の位置 `[0,0,1,0,0]` の番号 1、その子の位置 3・2 の番号 0、`return x` の篩 `[0,0,1,0,1,0,0]` の番号 0、末尾の `low` の篩 `[0,0,1,1,0]` の番号 0 で、全て探索が `refute` の証明書を見つけた。証明書が無いと、真の事実の含意が `true = true` の閉じた述語を含む場合分けと比較の結合を要し、自動の候補（`CheckPropositional.candidate`）で閉じず、版が付かないか事実が落ちて義務で断る（入れ子の if と同じ）。

既存の `#guard` で判断が変わった行はこの作業木には無い（既定の build の全ての `#guard` が `true`）。この作業木に無い `m014/r40-lean-x` の `S/SafeGetEntryExamples.lean`（R40-L.15g）の `(a 連言・局所) 拒否（証明書あり）` は、この決定により受理へ変わる（上表の (i) と同じ入力）。両枝を合わせるときは、この行の期待を受理へ変える。同じモジュールの `(a 連言)`（値でない呼び出しの形）は拒否のまま変わらない。

## 5. 検査

| 記号 | コマンド（`formal/` で、推論サーバの `remote-lake.sh claude` 経由） | 結果 |
|---|---|---|
| B1 | `build` に変えた規則・証明のモジュール（Property1・OpenSurfaceProperty1・ScopedProof・OpenSurfaceScoped・CheckSound・CheckOpenSound など11件）を指定 | 通る、`run=205s rc=0` |
| B2 | `build` に CheckInfer・CheckOpenInfer を指定 | 通る |
| L1 | `env lean -M 12288 S/AndConditionEntryExamples.lean`（受理の行が全て偽） | 第6節の1。`run=280s rc=1` |
| L2 | 同じ（直した後） | 全ての `#guard` が `true`、`run=281s rc=0` |
| B3 | `build`（`/usr/bin/time -l`） | 失敗。`S/../SurfaceCheckedMainExamples.lean` の `Synth` の無名の構成子が欄の数の不足で断られた（第6節の3）。`run=978s rc=1` |
| B4 | `build` に SurfaceCheckedMainExamples を指定（直した後） | 通る |
| B5 | `build`（作業末の既定の build。`/usr/bin/time -l`） | `Build completed successfully (2573 jobs).`、`run=15s rc=0`（B3 で他の全ての対象を作った後の増分）、`declaration uses 'sorry'` は B3・B5 とも0件、`did not evaluate` は0件。`/usr/bin/time -l` の値は手元の ssh の包みのもので、推論サーバの Lean の常駐量ではない（15.66 real、最大常駐量 10436608 バイト） |
| S1 | `python3 <改造>/r40/r40-l.16/statements.py` | [statements.log](statements.log)。PASS |
| A1 | `env lean -M 12288 <改造>/r40/r40-l.16/axioms.lean` | [axioms.log](axioms.log)。`A-L PASS: 18 modules, 6942 declarations; axioms ⊆ [propext, Classical.choice, Quot.sound]`。表示した18の定理も同じ集合以下で、`sorryAx` なし |

statements.py は R40-L.08b の台本を写し、BASE を B_WORK に変えただけである。核の規則を変えていないので、7ファイルの全バイトの照合と SELECTED の言明の照合をそのまま使った（台本の照合の形は直していない）。

## 6. 途中で見つけて直したこと

1. 初めの推論は、右辺の真の事実 Fb を `branchFacts`（子の位置3）で一つずつ検査してから b を作っていた。この検査の問い合わせは最終の案内に残らないので、例の探索（全ての位置に仮の証明書を渡して問い合わせを集める方式）で拾えず、証明書を載せた実行では Fb が落ち、探索の時と違う目標の部分型に探索の時の証明書が渡って断った（L1）。Fb を個別に検査せず、右辺から b への部分型の一つの問い合わせで検査する形に改めた。b は右辺の型の篩から必ず導けるので、受理を狭めない。
2. `lake env lean` は import 先を作り直さないので、`Synth` の欄を足した後に例が読むモジュール（SurfaceStandardSupport・PublicNames）を先に build した。
3. `formal/Benitoite/Release/Refinement/SurfaceCheckedMainExamples.lean` の二つの `Synth` を無名の構成子 `⟨…, none, none⟩` で書いていたので、新しい欄 `condAs` の `none` を足した（`integerSynth`・`bodySynth`）。期待や判断は変えていない。

## 7. 処理系の R40.15b への申し送り

処理系で同じにする条件の正確な形は次のとおりである。

- **受理を広げる範囲**: `if`・`else if`・else のない `if` の条件の式そのもの（括弧で囲んだものを含む）が `and` のときだけ、真の枝に「左辺の真の事実」と「左辺の事実の下での右辺の真の事実」を、左辺・右辺の順に足す。左辺・右辺が and なら再帰的に同じ規則で事実を集める（`(a and b) and c`・`a and (b and c)` は a・b・c の事実を渡す）。偽の枝には何も足さない。`or`、`not`、条件の位置にない and（`bind ok <- a and b` の束縛や関数の結果）、match の guard の扱いは変えない。and の型は条件の位置でだけ篩付きであり、注釈の無い束縛が書き出す型は従来どおり `Boolean` である。
- **事実の形**: 各辺の事実は、その辺の型の篩を真で開いたもの（比較なら `predicateIff (true = true) (比較)` の形）であり、入れ子の if の各枝で得る事実と同じである。比較の右辺に値でない呼び出しを置く形（`i < List.length(xs)`）は、比較の結果の篩が呼び出しの結果を閉じるときに落ちるので、and でも事実を渡さない（J-R40-22）。処理系がこの形を受理するなら受理を広げずに止める。
- **証明書の位置**: 条件の and の位置を P、if の位置を I とすると、真の枝の事実は I の番号 `1 + k`（外側の事実を含めた通し番号）、and の左辺の事実は P の番号 `1 + k`、右辺から b への部分型は `P ++ [3]` の番号 0、false の篩は `P ++ [2]` の番号 0 である。b は `Boolean{v | not (v = true) or (F1 and … and Fn)}`。処理系の証明書の生成がこれらの位置を作らないと、処理系の側で受理できないことがある。
- **写せる行**: 第4節の (i)・(i 文)・(iv) を受理、(ii)・(iii)・(v) を拒否、(i 呼び出し) を拒否の行として `refinement_domains`・property_library へ写せる。property_library の "conjunction condition" の行（E0474）は、この決定で受理の行になる。

## 8. 未確認の範囲

- 自動の候補だけで閉じる and の条件（証明書を渡さない受理）は、この例では作れなかった。比較の結果の篩が `true = true` の閉じた述語を含むためで、入れ子の if と同じ扱いである。
- match の guard の and、while に相当する構文は扱っていない（この言語の表層に while は無い）。
