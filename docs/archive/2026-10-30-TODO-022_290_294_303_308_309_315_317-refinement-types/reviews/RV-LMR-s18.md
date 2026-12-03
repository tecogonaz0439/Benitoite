# RV-LMR-s18: LMR 段18（節が束縛した範囲変数の原子を同名の Top が覆う被覆）のレビュー

- 対象: 枝 `m014/lmr-s18` のコミット `291b62db728e3e21a90f8b53c5cb3421c74c5a50`（基準 `f0beba10c28acac9d10cdc29cb84f742a7fed702`）
- レビュー担当: Claude Opus 5.5（サブエージェント）、2026-11-14
- 読んだもの: 形式化の差分（既存10ファイルと新規 `Surface/ClauseCoverage.lean`）、01-12・07-04 の差分、`r10a/lmr-codex/results.md` の「段18」、`r10a/method-range-params.md` の第3.3節（Q1）、処理系のレビュー RV-R10a.27n の F-2、段18の依頼文

## 実行した確かめ

コミットを `git archive` で scratchpad の新しいディレクトリへ写し、その `formal/` で次を実行した。生成物は、`<repo>/formal/.lake/build` を APFS の複製（`cp -c`）で写して増分の再構築にした。空からの構築の時間ではない。

| 確かめ | コマンド | 結果 |
|---|---|---|
| 既定の build | `lake build`（既定の8入口） | `Build completed successfully (2478 jobs).`、終了0、誤り0件、外側の時間 434.7 秒 |
| 穴 | `grep -rnE '\b(sorry\|admit)\b' formal --include='*.lean'`（`.lake` を除く） | 0件。build の出力にも `sorry` の警告なし |
| 公理の宣言 | 行頭の `axiom` の宣言の検索 | 0件 |
| 公理の依存 | `lake env lean -M 12288 <自作の入力>` で `#print axioms` | 主な十の言明（`MainTheorems.lean` の八つ、`desugar_typed`、`checkProgram_sound`）、`OpenSurface.clause_ranges_desugar`、`CheckOpen.checkClausesAt_step`・`checkClausesAt_sound`、`ClauseCoverage.instR`、`CheckCompare.clauseEffCovers_sound`、`ClauseTopCoverage` の5定理の全てが `[propext, Classical.choice, Quot.sound]` だけに依存 |
| 主な言明の字面 | `git diff --quiet f0beba10c 291b62db7 -- MainTheorems.lean Surface/Theorems.lean Surface/CheckProgramSound.lean` | 差なし。核の `Atoms.lean`（`Atom.Covers`）・`Le.lean`（`Eff.Covers`）・`Typing.lean`（核の `consRanges`・`C_Eff`）も差分の対象外 |
| 01-12 の写し | 01-12 の `-- Surface.OpenSurface.HasClausesQ` のブロックと `OpenSurface.lean` の `consRanges` を、行頭の空白を除いて比較 | 21行が一致。`-- Surface.ClauseCoverage` の写しも Lean の `AtomCovers`・`Covers` と一致（Lean 側の `AtomCovers` の docstring 1行だけを省く） |
| 例の追加の確かめ | `lake env lean -M 12288 <自作の入力>` の `#eval`（下記） | 下記の F-2・F-1 に記す |

追加の確かめの入力では、`ClauseTopCoverage` の定義をそのまま使い、次を評価した（`#eval` はコンパイルした評価であり、核の型検査の証明ではない）。

| 形 | 入口 | 結果 |
|---|---|---|
| 外側 Top、`fixedInput`（Secrets の原子を足した一覧） | `fixed_rejected` と同じ部品の入口（`inferClausesFuel` → `checkClausesAt`） | 受理（`some true`） |
| 外側 Top、`"/**"`（`.path (.tree [])`）の原子を足した一覧 | 同上 | 受理 |
| 外側 Secrets | 同上 | 拒否（`some false`） |
| 外側 `File.Read["/**"]` | 同上 | 拒否 |
| 外側 `File.Read["/**"]` / Top | `checkDef`（全定義の入口） | 拒否 / 受理 |
| 外側 Secrets / Top（`fixedInput`） | `checkDef` | 拒否 / 受理 |
| 節の本体の中のラムダ（潜在効果 `File.Read[節の R]`）、外側 Top | `checkDef` | 受理 |
| 節の本体の中のラムダ（潜在効果 Top の `File.Read`、本体で `File.Read[節の R]` を読む）、外側 Top | `checkDef` | 拒否 |

写しと生成物はレビューの後に消した。

## 重点ごとの判断

### 1. 健全性

- 足した前提は `OpenSurface.HasClausesQ.consRanges` の一つだけである。本体を実際の効果 `δ` で型付け、外の移した効果が `δ` を `ClauseCoverage.Covers (nr + 1)` で覆うことを求める。旧の規則は `δ` を外の移した効果に取り `ClauseCoverage.of_covers`（`Eff.Covers` の反射）で得られるので、旧の導出は全て新の導出になる。
- `clause_ranges_desugar` は、核の `consRanges` が求める任意の適格な `us` について、帰納仮定の `δ` の具体化の導出に、核に既にある `HasTypeCQ.C_Eff` を当てて外の効果の具体化へ広げる。その被覆は `ClauseCoverage.instR` が `nr + 1 ≤ (us ++ σ.val).length` から作る。`rangeAt 0 (us ++ σ.val)` は番号 `i < nr + 1` を全て `.fixed` に写すので、足した枝は `Atom.Covers (.name l (.fixed .top)) (.name l (.fixed u))`、つまり `RangeExpr.top_covers` に帰着する。前提を意味のない仮定で満たす箇所はない。`instR` の長さの前提は、核の規則が与える `us.length = nr + 1` から `omega` で得ている。
- `Eff.Covers` は `Γ`・`Φ` を使わない定義（`Le.lean`）なので、`instR (Γ := []) (Φ := [])` の選び方は結論を弱めない。
- 新しい公理・`sorry`・`admit`・`Builtins.*Assumptions` はない。公理の依存は上表のとおりである。

### 2. 範囲

- `AtomCovers n` の足した枝は、外側が厳密に `.name l (.fixed .top)`、内側が同名の `.rvar i` で `i < n` の場合だけである。`consRanges` は `n = nr + 1` を渡し、本体の範囲文脈は `od.rkinds ++ ks`（内側が先頭）なので、覆えるのは節が新しく束縛した番号だけである。外の範囲変数（番号 `≥ nr + 1`）は従来の `Atom.Covers`（同じ番号どうしだけ）で比べる。
- `ClauseCoverage`・`clauseEffCovers` を使うのは、`OpenSurface.consRanges`、その検査器の腕（`CheckOpen.checkClausesAt`）と健全性（`checkClausesAt_step`）、`clause_ranges_desugar`、例だけである（`git grep` で確認）。核の `consRanges` を扱う約40箇所は差分の対象外である。
- 失敗の型は従来の正規形による包含のままである。

### 3. 例

`top_checked`（外側の範囲文脈が空・非空の両方）、`outer_rejected` と対照の `outer_same_checked`、`result_escape_rejected` と対照は、実際の `checkDef` の成功・失敗を `cbv` で示している。`fixed_rejected` は部品の入口での拒否である（F-2）。

### 4. 写し

01-12 の `consRanges` と `ClauseCoverage` の写しは Lean と一致した。07-04 の説明とモジュールの表の行は、Lean の名前（`CheckCompare.clauseEffCovers_sound`、`CheckOpen.checkClausesAt_step` は `CheckOpenCollectionSound.lean` の `namespace ...Surface.CheckOpen` にある）と一致した。

## 所見

### F-1【軽】節の境界以外の比較では、節の変数を Top が覆わない。核と処理系より狭い形が残る

- 場所: `Surface/OpenSurface.lean` の `HasTypeQ.E_Lam`（とラムダの潜在効果・関数型の部分型 `Ty.LeQ.fn_effect` など、`Eff.Covers` を使う節の本体の中の比較）、`Surface/ClauseCoverage.lean`
- 内容: 段18は、取りまとめの判断どおり、被覆を節の本体の効果が外へ出る比較だけに足した。そのため、節の本体の中でラムダに Top の `File.Read` を潜在効果として宣言し、その本体で `File.Read[節の R]` を読む形は、開いた表層の検査器が拒否する（上表の最後の行で確かめた。潜在効果を `File.Read[節の R]` にした対照は受理する）。核の `consRanges` は節の本体を閉じた `us` へ具体化してから型付けるので、この形も Top が `File.Read[u]` を覆って受理されるはずである。処理系は RV-R10a.27n の F-2 の 1 のとおり、`RangeIndex::covers` を全ての被覆の比較（ラムダの宣言した潜在効果を含む）で使うので受理する。段18の判断の範囲の内側の差であり、健全性の問題ではない（開いた表層が狭い側）。ただし、results.md の申し送りは「新しい節境界の被覆と本節の受理・拒否例を渡す」とだけ書き、この残る差に触れていない。
- 修正案: Lean は変えなくてよい。R10a.31 の対応表と R50 の F-CONN・F-REG に、「節の本体の中の、節の境界以外の効果の比較（ラムダの潜在効果、関数型の部分型、コールバックの引数など）では、処理系は節の変数を Top で覆い、Lean の開いた表層は覆わない」を、比較から外す理由とともに記録する。実用で要るなら、開いた表層の全ての被覆の比較を `ClauseCoverage` の形へ広げる案を docs/todo の項目にする（その場合、入れ子の節で外の節の変数が内の節の境界で番号 `≥ nr' + 1` になる点も扱う必要がある）。
- 確度: 開いた表層の拒否は試して確かめた（`#eval`）。核の受理は規則を読んだ推論であり、核の導出は作っていない。処理系の受理は RV-R10a.27n の記述による。

### F-2【軽】固定の範囲の拒否例は部品の入口であり、同じ入口の対照が無い。`"/**"` の形は定義から拒否が確定し、追加の確かめでも拒否した

- 場所: `Surface/CheckOperationRangeExamples.lean` の `ClauseTopCoverage.fixed_rejected`
- 内容: `fixed_rejected` は `checkDef` ではなく、`inferClausesFuel` の成功と、その案内に対する `CheckOpen.checkClausesAt` の `false` を示す。`allChecks` のどの部品が偽でも `false` になるので、例だけでは新しい比較が拒否の原因であることを特定しない。また外側の範囲は依頼の意図の `File.Read["/**"]` ではなく Secrets である。
  一方、`clauseAtomCovers` の足した枝は `r = .top` を `decide` で要求し、元の枝の `Atom.Covers (.name l (.fixed r)) (.name m (.rvar i))` はどの `r` でも `False` なので、Top 以外の固定の範囲はどれも同じ理由で拒否される（読めば確定）。追加の確かめでは、同じ部品の入口で外側を Top にすると受理し（`fixedInput` と `"/**"` を足した一覧の両方）、Secrets・`"/**"` で拒否した。`checkDef` でも `"/**"`・Secrets を拒否し、同じ一覧で Top を受理した。したがって Secrets の例は、意図の形の拒否の代わりとして十分である。核の `RangeExpr.Covers` でも、`"/**"`（`.absolute (.path (.tree []))`）は Top（`covers_top_iff`）も `.based` の範囲（`.absolute` と `.based` の組は `False`）も覆わない。これらが path の種類の適格な具体化に含まれるかは確かめていないが、含まれるなら拒否は核と一致する（意図の Q1 も Top だけが覆うとする）。
- 修正案: 必須ではない。補うなら、同じ部品の入口で外側を Top にした受理（例 `fixed_entry_top_checked`）を `fixed_rejected` の隣に置き、拒否の原因が被覆であることを例の組で示す。`"/**"` の `checkDef` の拒否は `cbv` が重いと記録にあるので、部品の入口で `"/**"` の拒否を加えるのでもよい（追加の確かめでは部品の入口の `#eval` は瞬時に終わった）。
- 確度: 定義の場合分けは読めば確定。対照と `"/**"` の結果は試して確かめた（`#eval`。核の証明ではない）。

### F-3【情報】`result_escape_rejected` が確かめるのは範囲の不変性による拒否である

- 場所: `ClauseTopCoverage.result_escape_rejected`
- 内容: `consRanges` の結果型 `t` は外の文脈に置かれるので、節の変数を `handle` の結果型に書くことは規則の形で起きない。この例が拒否する理由は、節の引数の `Scope.PathIn[節の R]` を結果型 `Scope.PathIn`（Top）として返せないこと（範囲付きの値の型は不変）である。完了条件 (iv) の例としては足りる。記録で「漏れの拒否」と読むときは、規則の形による保証と、不変性による拒否の例の二つが合わさっていると読むのがよい。
- 修正案: なし（必要なら例の docstring に、結果型は外の文脈に置かれ、例は不変性による拒否を示すことを一言足す）。
- 確度: 読めば確定。

### F-4【情報】例は範囲パラメータが一つの操作だけである

- 場所: `ClauseTopCoverage` の各例
- 内容: 例の操作 `fetch` は `rkinds = [.path]`（`nr + 1 = 1`）だけであり、`i < nr + 1` の境界を、節の番号が二つ以上ある場合で計算した例はない。証明は一般の `nr` で閉じており、非空の外の文脈での `top_checked` と `outer_rejected` が境界の両側（番号0と1）を確かめているので、健全性の欠けではない。
- 修正案: なし（処理系の F-CONN の比較の入力を作るときに、二つの範囲パラメータの操作を一つ含めるとよい）。
- 確度: 読めば確定。

### F-5【情報】07-04 のモジュールの表の行の書き方

- 場所: `docs/design/07-quality/07-04-formal-semantics.md` の表の `Surface.ClauseCoverage` の行
- 内容: 前後の行は「同節。」で始めるが、この行だけ「01-12「篩を含むコア計算の形式化」。」と書く。指す節は同じであり、見出し（01-12 の 2917 行目）も存在するので誤りではない。
- 修正案: 「同節。」にそろえる（任意）。
- 確度: 読めば確定。

## 結論

**可**。重・中の所見はない。足した被覆は節が新しく束縛した番号の原子に限られ、核の `Atom.Covers`・`Eff.Covers` と主な十の言明の字面は変わっていない。開いた表層の健全性は、核に既にある `C_Eff` と `ClauseCoverage.instR` で、全ての閉じた内側の具体化について閉じている。公理の依存は `propext`・`Classical.choice`・`Quot.sound` だけである。F-1 の残る差（節の境界以外の比較）は、取りまとめの判断の範囲の内側だが、R10a.31 の対応表と F-CONN へ申し送る必要がある。
