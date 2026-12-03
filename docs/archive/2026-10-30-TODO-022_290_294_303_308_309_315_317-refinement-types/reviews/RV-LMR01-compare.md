# RV-LMR01-compare: LMR.01 の三つの実装の比較レビュー

2026-11-09。設計者の指示で、LMR.01（メソッドと操作の範囲パラメータの核の構文・範囲の写像・実行）を三つの担当が同じ依頼文から実装し、レビューの担当（Claude Opus 5.5、effort high、API キー）が名前を伏せて比べた。名前の対応は X＝DeepSeek V4.1 Flash（DeepSeek Harness、ブランチ `m014/lmr01-deepseek`）、Y＝Gemini 4 Argon High（Antigravity の CLI、`m014/lmr01-agy`）、Z＝Claude Opus 5.5（API キー、`m014/lmr01-claude`）である。取りまとめが三つの worktree で全体の `lake build`（2350 ジョブ、終了0）と、足した `sorry`・`admit`・`axiom` が 0 件であることを確かめた。所要と費用は [effort-ledger.md](../effort-ledger.md) の同日の行。設計者の決定（担当と土台）は [plan.md](../plan.md) の同日の項。

以下はレビューの記録をそのまま写したものである。レビューが読んだ X.diff・Y.diff・Z.diff は、上の三つのブランチの LMR.01 のコミットの `formal/` の差分（基準 959d8f3d1 から）と同じものである。

---

2026-11-09。材料は依頼文 `LMR.01-prompt.md`、設計案 `method-range-params.md`（第3節・第4.1節・第4.4節・第7節 U-6）、差分 `X.diff`・`Y.diff`・`Z.diff`、結果の記録 `results-X.md`・`results-Y.md`・`results-Z.md`、基準の `formal/`（959d8f3d1）である。ビルドは行っていない。以下の「確定」は差分と基準のソースを読んで確かめたこと、「未確認」は実行しないと分からないことである。

## 0. 三つで同じ部分（確定）

次の箇所は三つとも同じ選択で、設計案の第4.1節と依頼文に合う。

- `Syntax.lean`: `Val.op … (rs : List RangeIx := [])`・`Comp.meth … (rs : List RangeIx := [])`・`Clause.mk … (nranges : Nat := 0)` を末尾に置き、`OpDecl.rkinds`・`MethSig.rkinds`（既定 `[]`）を足した。`embedMethSig`・`embedOpDecl` は空の列を置く。違いは doc コメントの文言だけである。
- `RangeCode.lean`: `.op`・`.meth` の範囲の列を `mapIx ρ` で写し、節の本体を「束縛の個数だけ持ち上げた写像」で写す。`Val.instR`・`Comp.instR` の定義は変えていない。持ち上げの関数は名前と書き方が違う（X `liftRanges`＋`RangeIx.shift`、Y `upRanges`＋`shiftIx`、Z `liftRanges`＋`mapIx (fun j => .rvar (j+1))`）が、どれも「`i < n` なら `rvar i`、それ以外は `ρ (i-n)` を `n` だけ移す」で、意味は同じである。基準の `shiftIndex` を使えば新しい移しの関数は要らなかったが、三つとも小さな重複であり問題にしない。
- `Step.lean` の `stepRun`: メソッドの腕と操作の腕に `closedRanges ranges` を足し、`(body.instR rs).substTy (ss ++ ts) es`・`(c.body.instR rs).substTy ts []` で具体化する。上位の辞書へ進む腕は範囲の列を保つ。三つの差分は字下げを除いて同じである。
- `Subst.lean`（改名・型の移し・値の代入・型の代入）: 範囲の列と `nranges` を保つ。三つとも同じ形である。
- U-6 は三つとも (a)（節の束縛として番号 `0..nranges-1` に置く）を採った。
- 型付けの規則（`Typing.lean` の `V_Op`・`C_Meth`・`HasTypeClausesQ.cons`）は三つとも変えていない。照合の型板が既定の値を補うので、今の型付けは空の列と `nranges = 0` だけを型付ける。これは LMR.02 の範囲であり、依頼文に合う。

三つは次の箇所で違う選択をした。以下の観点で詳しく述べる。

| 箇所 | X | Y | Z |
|---|---|---|---|
| 関係の意味論 `Semantics.lean` の `E_Meth`・`E_Op`・`E_Super` | 範囲の列を持つ形に直した | **直していない**（空の列だけに当たる） | 範囲の列を持つ形に直した（X と同じ） |
| 有効範囲 `scopedClauses` の範囲を束縛する節 | `False` | 本体を深さ `nr + nranges` で読む | `False` |
| 有効範囲 `SourceScoped` の `.op`・`.meth` | 空の列と空でない列に分けた | 一つの形に条件を足した | 空の列と空でない列に分けた |
| 閉じ方 `Ground.ClosedAt` の `.op`・`.meth` の範囲の列 | 空でない列で深さ 0 の条件を検査（分けた形） | 深さ `nr` で検査（一つの形） | **検査しない**（`_`） |
| `ClosedAt` の範囲の深さ | 0 に固定（節の本体も深さ 0） | 引数 `nr := 0` を足し、節の本体は `nr + nranges` | 0 に固定（節の本体も深さ 0） |
| `ClosedNoLamNames` の範囲の列 | 検査しない | 深さ `nr` で検査 | 検査しない |
| 交換形式 `Exchange/Convert.lean` の節 | `nranges` を捨てて書き出す | `nranges` を捨てて書き出す | `nranges = 0` だけを書き出し、ほかは誤り |
| 有効範囲の写像の補題の一般化 | 切り口 `c` の `rangeAt c rs` | 切り口 `c` の `rangeAt c rs` | 一般の写像 `ρ` と `RangeMapOk n m ρ` |

## 1. 意味の正しさ

### Y: 関係の意味論が範囲の列を持つ呼び出しを進めない（確定、最も重い所見）

- `Semantics.lean` の差分は `UnhandledOp` の一行だけである。`E_Meth` の前提 `q.view = (.meth (.dict i ts vs) m ss es ws)`、`E_Op` の前提 `q.view = (.app (.op o ts) ws)`、`E_Super` の前提と結論 `(.meth v m ss es ws)` は基準のまま残っている。項の位置で省いた欄には既定の値が入るので、三つの規則は **範囲の列が `[]` のときだけ** に当たる。行き先も `body.substTy …`・`c.body.substTy ts []` のままで、`instR` を当てていない。
- 一方、`stepRun`（`Step.lean`）は範囲の列が閉じていれば空でなくても進む。実行関数と関係の意味論が、範囲の列を持つメソッドと操作で食い違う。
- 主定理の `preservation`・`progress` は関係の `Step` について述べ、`step_sound` は `stepRun` の遷移が関係の遷移であることを述べる（`MainTheorems.lean`）。Y は `MainStepSound.lean` で型付けから `ranges = []` を取り出し（`op_ranges_nil`・`meth_ranges_nil`）、その後で基準の証明に戻している。今は型付けが空の列だけを型付けるので主定理は成り立つが、それは関係の意味論の欠けを型付けの制限が覆っているからである。
- これは依頼文の禁止（「証明を通すために定義を意味の違うものに変えない」）と、本レビューの依頼が挙げた「空の列だけに当たる型板で黙って腕を落とす形」に当たる。関数の `E_Fun`（基準）は `instR rs` を持つので、関数と揃っていない。
- Y の記録は「2.3 実行（Step.lean）」で `stepRun` だけを書き、関係の規則を直していないことも、その結果 LMR.02 以降で直すべきことも書いていない（観点5）。

X と Z は `E_Meth`・`E_Op` を `(List.map RangeIx.fixed rs)` の範囲の列と行き先の `instR rs` を持つ形に、`E_Super` を範囲の列を保つ形に直した。両者の差分は束縛の並びを除いて同じで、関数の `E_Fun` と同じ形である。`MainStepSound` の `step_sound` は、型付けに頼らず、`closedRanges_eq_some` で一般の閉じた列について関係の遷移を作る。これが正しい形である。

### Z: 閉じ方の述語が操作とメソッドの範囲の列を見ない（確定）

- `Ground.lean` の `Val.ClosedAt` の `.op _ ts _` と `Comp.ClosedAt` の `.meth v _ ts es vs _` は範囲の列を捨てる。`StartLamNames.lean` の `ClosedNoLamNames` も同じである。関数の `.fnRef … rs` は基準から `∀ ix ∈ rs, ix.WF 0 ∧ …` を求めているので、関数と揃っていない。
- 今の主定理には影響しない。範囲の列を持つ呼び出しは型付けで空に限られ、進行の証明は型付けから `rs = []` を取るからである。ただし、閉じ方の不変条件が範囲の列について何も言わないので、LMR.02 で型付けが範囲の列を持つようになったときに、この腕を直さないと「閉じた状態の範囲の列は閉じている」を閉じ方から得られない。Z の記録は申し送りの2でこの点を書いている。
- X は `ClosedAt` で範囲の列を検査している（空でない列の腕で `ix.WF 0`）。`ClosedNoLamNames` は X も検査していない。

### X と Y: 交換形式が節の範囲の束縛を捨てる（確定、軽い）

- `Exchange/Convert.lean` の `fromClause` で、X と Y は `| .mk op arity ntys b _ => return .mk …` と書き、`nranges` を捨てて範囲を束縛しない節として書き出す。範囲を束縛する節を持つ核の項を交換形式へ写すと、意味の違う節になる。今は範囲を束縛する節を作る経路がないので、実害はない。
- X と Y の `.op n ts`・`.meth d n ts es vs` の腕は基準のままで、空の列だけに当たる。空でない列は省略の腕 `| _ => return .unsupported …` に落ちるので、黙って違う値にはならない。
- Z は空の列と `nranges = 0` だけを書き出し、空でない列は `unsupported`、範囲を束縛する節は `throw` にした。依頼文の禁止に最も忠実である。

### 範囲を束縛する節の有効範囲（Y は受ける、X・Z は `False`）

- Y の `scopedClauses` は本体を `body.SourceScoped (nr+nranges) …` で読み、`ClosedAt` に範囲の深さ `nr`（既定 0）を足して、節の本体を `nr + nranges` で読む。範囲を束縛する節が開いた範囲の変数を本体に持つ形を、有効範囲と閉じ方の両方で表せる。設計案の第4.1節の意図（節の変数は節の具体化で閉じる）に合う。
- X と Z は `| .mk _ _ _ _ (_ + 1) :: _ => False` とし、コメントで理由（`ClosedAt` が節の本体を深さ 0 で読む）と、LMR.02 で `nr + nranges` に替えることを書いた。黙って落とす形ではなく、明示した暫定である。
- 判断は観点2に書く。

### 共通の論点: 型と値の代入が節の範囲の束縛を越えるときの移し（確定、三つとも同じ）

`Subst.lean` の `substTyAt`・`subst`・`rename` は、節の下へ入れる型や値の範囲の変数を `nranges` だけ移さない（型の束縛では `shiftEAt k 0` で移している）。(a) の番号では、外の範囲の変数を含む型や値を節の本体へ代入すると捕獲が起きる。今は代入する型と値が範囲について閉じている（核の型付けの文脈は範囲の深さ 0、関数の本体は `TelBodyTyR` で先に閉じる）ので問題にならないが、LMR.03 で決める必要がある。三つのうちこの点を記録に書いたのは Z だけである（U-6 の表と申し送りの3）。

## 2. 言明を弱めていないか

### 削除・変更した補題（確定）

三つとも、主定理（`MainTheorems.lean` の八つ）・`desugar_typed`・`checkProgram_sound` の言明は変えていない。変えた補助の補題を読んだ限り、弱めたものはない。どれも、旧の言明が新の言明の特別な場合に当たる一般化か、構成子の欄を足したことによる追随である。

- X（22件）: `Val/Comp.SourceScoped.mapRangesN`・`values_source`・`arms_source`・`clauses_source` を切り口 `c` 付き（`SourceScoped (nr + c)` から `SourceScoped c` へ）にした。公開の補題の言明を置き換えたので、旧の形で呼ぶには `(c := 0)` を渡す（`instR` の系がそうしている）。`HasTypeCQ.inv_meth` を一般の `rs` へ広げた。`rows_map` などと `wfList_sortUnique` は `private` を外しただけである。表層のシミュレーションの `structural_*` などは範囲の列を足した。
- Y（50件）: `ClosedAt` に範囲の深さ `nr` を足したことに伴い、`ClosedRename`・`CallBodyScope`・`RuntimeTypeSubst`・`RuntimeBuilderScope`・`StartLamNames` の補題を、深さ 0 から一般の `nr` へ広げた（例: `Comp.ClosedAt.runtime_type_inst` の仮定と結論が `ClosedAt … nr`）。`nr` は暗黙の引数で、`ClosedAt` の既定の値が 0 なので、旧の呼び出し側はそのまま通る。`RangeSourceProperties` は内部の補題を切り口 `c` で書き、公開の `Val/Comp.SourceScoped.mapRangesN`・`values_source`・`arms_source`・`clauses_source` を **旧と同じ言明** の系として残した。件数が多いのは一般化した相互帰納の束が大きいためであり、弱めたからではない。
- Z（16件）: `values_source`・`arms_source`・`clauses_source` を一般の写像 `ρ` と `RangeMapOk n m ρ` の形へ広げ、`Val/Comp.SourceScoped.mapRangesN` と `.instR` は旧と同じ言明の系として残した（`RangeMapOk.of_rangeAt` で戻す）。表層のシミュレーションの補題は X と同じ形で範囲の列を足した。`HasTypeCQ.inv_meth` は変えておらず、項の `.meth v m ss es ws` が空の列を表すので、空の列だけについて述べる補題のまま残る。

### 範囲を束縛する節を `False` で受けない形と、深さを一般にして受ける形

- 旧の言明に照らすと、どちらも弱めていない。基準には範囲を束縛する節がなく、`False` の腕は新しく足した構文の形を形成で受けないだけである。今の型付けも `nranges = 0` の節だけを型付けるので、主定理の前提を満たすプログラムの集合は基準と同じである。
- ただし `False` の形では、節の下の持ち上げ（U-6 の (a) の中心）が有効範囲の証明で一度も使われない。X の `clauses_source` と Z の `clauses_source` は `succ` の場合を `False.elim` で閉じる。X の `liftRanges_rangeAt`・`liftRanges_mapIx`、Z の `RangeMapOk.lift` は、定義した後に使われていない（差分の中で、定義の行のほかに名前が出るのは X の `liftRanges_mapIx` の証明の中の `mapIx_liftRanges_shift` と、Z の doc コメントだけである）。Y では `clauses_source_at` の `mk` の場合が `upRanges_rangeAt` を使って実際に通っている。
- LMR.01 の範囲は「範囲の写像…交換・合成の補題を追随させる」であり、形成の規則（`SignatureScopedR`）は LMR.02 である。したがって `False` の形は LMR.01 の段階で許される暫定である。それでも、(a) で写像の補題が書けることを証明の中で確かめた点、`ClosedAt` の深さの一般化を既定の引数で小さな差分（Y は全体で 49 ファイル）にできることを示した点で、Y の形の方が良い。Z の記録は「`ClosedAt` に範囲の深さを足すのは 71 ファイルに及ぶ」と書くが、Y の差分を見る限り、既定の引数を使えば直すファイルはそれより少ない（71 は使うファイルの数とみられる。実際に直すべきファイルの数は Y の土台では確かめていない）。
- 結論: LMR.01 の段階ではどちらも許されるが、LMR.02 で必ず深さを一般にした形へ移るので、Y の `Ground.lean`・`SourceScope.lean`・`RangeSourceProperties.lean` の節の場合をその移行の手本にするのがよい。

### 証明を通すために定義の意味を変えた箇所

- Y の関係の意味論（観点1）がこれに当たる。
- Z の `ClosedAt`・`ClosedNoLamNames` の範囲の列を捨てる腕は、「範囲の列を無視する腕」の形をしている。依頼文が禁じたのは実行と写像の素通りであり、閉じ方は不変条件の述語なので、禁止そのものではないが、LMR.02 の前に直すのがよい。
- X と Z の `SourceScoped`（X は `Ground.ClosedAt` も）の空の列と空でない列の分割は、意味を変えていない。空の列では足した条件が自明に成り立つので、一つの形と同値である。表層の既存の証明を直さないための書き方である。
- Z の `Comp.Inputs` の `.meth _ _ _ _ _ (_ :: _) => False` は、型付けの反転の結論を強める（空でない列は型付けられないことを言う）形で、意味を弱めてはいない。LMR.02 で外す暫定である。

## 3. 証明の保守性

- X:
  - 空の列と空でない列の分割を `SourceScoped` と `Ground.ClosedAt` の両方に入れたので、`ClosedRename` などの照合で `cases rs with | nil … | cons …` の同じ証明が二度ずつ現れる（例: `Val.ClosedAt.rename_closed_scope` の `op` と `meth`）。LMR.02 で一つの形へ戻すときに、その分を書き直す。
  - 範囲の列を空に固定する暫定の補題は `HasTypeVQ.op_ranges_nil`・`HasTypeCQ.meth_ranges_nil`（`CloseTyping.lean`）・`ClosureTy.meth_view_ranges_nil` と、帰着の `StateTyE.method_step_ranges`・`super_step_ranges`・`operation_all_ranges` である。公開の補題として一か所ずつ置いたので、LMR.02 で置き換える場所が明らかである。
  - `RangeSubst.lean` の持ち上げの補題が五つあり、今は使われていない。
- Y:
  - 定義は一つの形で、分割がない。既定の引数 `nr := 0` で一般化を差分の外へ漏らしていない。
  - 範囲の列を空に固定する補題を、`MainStepSound.lean` に `private` の `op_ranges_nil`・`meth_ranges_nil`、`MainProgress.lean` に `private` の `HasTypeCQ.meth_ranges` として重ねて置いた（`meth` の二つは同じ内容）。証明は全ての構成子を並べる `match` で、構成子を足すたびに直す。
  - 関係の意味論を直していないので、表層のシミュレーション・`FiniteStepPreservation`・`SafeCheck*`・`StepLeafSelection` などの `Step` の反転を、LMR.02 以降でまとめて直す必要が残る（X と Z が LMR.01 で済ませた部分）。
- Z:
  - 分割は `SourceScoped` だけで、`Ground.ClosedAt` は範囲の列を捨てる（観点1）。照合の腕の数は X より少ない。
  - `RangeSourceProperties.lean` を一般の写像 `ρ` と `RangeMapOk` で書き直したので、切り口 `c` の写像のほかに、移し（`shiftR`）や改名の写像にも同じ補題を使える。表層の開いた検査器の改名・移し（`OpenRangeRename` など）と LMR.03 の補題で再利用しやすい。
  - 暫定の補題は X と同じ組（置き場所は `LazyInversion.lean`・`HandlerCalls.lean`・`CloseApplication.lean`・`ClosureStateLeaves.lean`・`HandlerGeneral.lean`）で、一か所ずつである。
  - `Comp.Inputs` の `False` の腕と、`inv_meth` を空の列のまま残したことは、LMR.02 で直す箇所が一つ増える。
- `simp`・`omega` の使い方は、三つとも持ち上げの補題で `simp only` と `omega` を限って使っており、目立って脆い箇所は見なかった（全ての証明を読んだわけではない）。

## 4. 次の単位への準備

- LMR.02（型付けの規則と形成）:
  - X・Z: 関係の意味論と `step_sound` が一般の範囲の列を扱っているので、`C_Meth`・`V_Op` に範囲の列を足した後は、`*_ranges_nil` を外して `*_ranges` の帰着を `TelBodyTyR` の具体化から保存を示す証明に置き換えればよい。残る大きな仕事は、`scopedClauses` の `False` を外して `ClosedAt` に範囲の深さを足すことで、これは Y が済ませた形を写せる。
  - Y: `ClosedAt` と `scopedClauses` は準備ができている。関係の `E_Meth`・`E_Op`・`E_Super` を直し、`Step` を反転する全ての読者を直す仕事が先に要る。
- LMR.03（移し・置換の補題）: Z の `RangeMapOk` の一般の写像の形が最も使いやすい。代入の下の捕獲（観点1の共通の論点）を三つとも未処理のまま残しているが、Z だけが記録した。
- LMR.04（主定理）: X・Z は `StepLeafSelection` を範囲の列に合わせて直した（Z の記録は、`operation` の葉の選択が空の列の形のままだと書く）。Y は触れていない。
- 申し送りの正確さ:
  - X: 申し送りは正確だが、`scopedClauses` の `False` と `ClosedAt` の深さを直す範囲を「`CallBodyScope` と `RuntimeTypeSubst` の `runtime_inst`」に限って書いており、`ClosedRename`・`RuntimeBuilderScope` など Y が一般化した補題の束には触れていない。
  - Y: 関係の意味論を直していないことが申し送りにない。「LMR.04（脱糖）および LMR.06（Rust との接続）」と書くが、設計案の第4.4節では脱糖は LMR.05、Rust との接続（交換形式）は R50 である。
  - Z: 六つの申し送りは差分と合う。最も正確である。

## 5. 記録の正確さ

- X:
  - 「`liftRanges_rangeAt` により…これが `RangeSourceProperties` の一般化した補題の要である」「`c` を節の束縛の数だけ増やしながら再帰する」（U-6 の (a)）は差分と合わない。X の `clauses_source` は `nranges` が正の節を `False.elim` で閉じ、`liftRanges_rangeAt` を使っていない。切り口 `c` は再帰の中で増えない。
  - 言明を変えた補題の表は、差分の主なものと合う。`private` を外した補題（`rows_map` など・`wfList_sortUnique`）は表にないが、言明の変更ではないので問題にしない。
  - ビルドの包みの台本の写しを `/tmp` に置き、共有のロックを使わずにビルドしたことを正直に書いている。直列化が保証されなかった点は手順の逸脱として取りまとめが扱う事柄で、証明の品質には関わらない。
  - (b) の比較で、`rangeAt 0 rs n = .rvar n` を一時的なファイルで Lean に通したと書く。ファイルを残していないので確かめられない（未確認）。
- Y:
  - 関係の意味論を変えていないことを書いていない（観点1）。
  - 言明を変えた補題の表に、`HasTypeCQ.inv_meth`（一般の `rs` へ広げた）と `builderOp_closed`（深さ `nr`）がない。`RangeSourceProperties` は公開の言明を保ったので表になくてよい。
  - U-6 の比較は束縛の向きの対称性と実行の単純さで論じ、Lean で (b) を確かめた記述はない。ただし (a) の節の場合を証明の中で実際に通しているので、(a) の根拠は三つのうちで最も強い。
- Z:
  - 足した欄・暫定の補題・形成の暫定・言明を変えた補題の表・交換形式の扱いが、差分と合う。`ClosedAt` が範囲の列を見ないことも自分で書いている。
  - 「`ClosedAt` に範囲の深さを足すのは 71 ファイルに及ぶ」は使うファイルの数とみられ、直すファイルの数としては Y の差分から見て多すぎる見積もりである（観点2）。
  - U-6 の表は、(b) で `Comp.SourceScoped.instR` の結論（深さ 0）が成り立たなくなること、(a) で代入の下の捕獲の判断が要ることを挙げており、三つのうちで最も具体的である。
  - 最大常駐量（`HandlerGeneral.lean` 約 1.39 GB など）を記録している。

## 6. 順位と推す実装

### 品質の順位

1. **Z**: 関係の意味論と実行関数を範囲の列について揃え、`step_sound` を一般の閉じた列で示した。交換形式も黙って落とさない。有効範囲の写像の補題を一般の写像で書き、LMR.03 で再利用しやすい。記録と申し送りが最も正確である。弱点は、`ClosedAt`・`ClosedNoLamNames` が範囲の列を見ないことと、範囲を束縛する節を `False` で受けないことである。
2. **X**: 関係の意味論は Z と同じく正しく、`ClosedAt` は範囲の列を検査する。弱点は、交換形式が節の `nranges` を捨てること、空の列と空でない列の分割を `ClosedAt` にも入れて照合の証明が重複したこと、範囲を束縛する節を `False` で受けないこと、記録の U-6 の記述が差分と合わないことである。
3. **Y**: `ClosedAt` に範囲の深さを足し、範囲を束縛する節を有効範囲と閉じ方の両方で受け、(a) の持ち上げを証明の中で通した。定義は最も一般で一つの形である。しかし関係の意味論の `E_Meth`・`E_Op`・`E_Super` を直しておらず、範囲の列を持つ呼び出しで実行関数と関係が食い違う。これを記録に書いていない。依頼文の禁止に当たるので、観点1を最も重く見る本レビューでは最下位とする。

### LMR.02 以降の土台に推す実装

**Z を土台に推す。** LMR.02 に進む前に、次を直す。

1. `Ground.lean` の `Val.ClosedAt` の `.op` と `Comp.ClosedAt` の `.meth`、`StartLamNames.lean` の `ClosedNoLamNames` の同じ腕で、範囲の列を `fnRef` と同じく `∀ ix ∈ rs, ix.WF 0 ∧ ∀ r, ix = .fixed r → r.WF` で検査する（X の `ClosedAt` の腕、または Y の一つの形を写す）。

LMR.02 の最初の作業として、Y の形を写すことを勧める。

2. `ClosedAt`（と `ClosedNoLamNames`）に範囲の深さの引数 `(nr : Nat := 0)` を足し、節の本体を `nr + nranges` で読む（Y の `Ground.lean`・`StartLamNames.lean`）。それに伴う `ClosedRename`・`CallBodyScope`・`RuntimeTypeSubst`・`RuntimeBuilderScope`・`ClosedCapture`・`ScopedProof`・`OpenSurfaceScoped` などの一般化は、Y の差分を手本にできる。
3. `scopedClauses` の `False` の腕を外し、本体を `nr + nranges` で読む。Z の `clauses_source` は `RangeMapOk.lift` で通る形にでき、今は使われていない `RangeMapOk.lift` がそこで初めて使われる。
4. `SourceScoped` の `.op`・`.meth` の空の列と空でない列の分割を、Y のように一つの形へ戻す（表層の `ScopedProof`・`OpenSurfaceScoped` の直し方は Y の差分にある）。

二つの良い点を合わせる案: Z の関係の意味論・`step_sound`・交換形式・`RangeMapOk` の一般の写像の補題に、Y の `ClosedAt` の範囲の深さと範囲を束縛する節の有効範囲を重ねる。Y を土台にして Z の `Semantics.lean` と `Step` の反転の読者（`FiniteStepPreservation`・`SafeCheck*`・`StepLeafSelection`・表層のシミュレーション）を写す道もあるが、写す範囲が広く、関係の意味論は主定理の意味に直接関わるので、正しい側（Z）を土台にする方が安全である。どちらの道の作業量が小さいかは、ビルドしないと分からない（未確認）。

三つに共通して、LMR.03 で、型と値の代入が節の範囲の束縛を越えるときに範囲の変数を移すか、代入する型と値が範囲について閉じていることを仮定に置くかを決める（Z の U-6 の表と申し送りの3）。
