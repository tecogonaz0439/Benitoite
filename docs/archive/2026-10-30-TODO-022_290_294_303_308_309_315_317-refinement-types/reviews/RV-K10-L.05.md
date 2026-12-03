# RV-K10-L.05: 構成値の欄の測度の簡約のレビュー

レビュー担当: Claude（Opus 5.5）。基準 `3dfd403538ab588b5a61a49697d4a78ae34bc593`（設計）、対象 `19f2fd3d7436bf41590136f74f7791e3699b4546`（実装）と `082349f316bc4f379bc27104ebc582caa113ebb6`（別機の結果の記録）。読むだけで行い、lake と cargo は走らせていない。

**判定: 取り込んでよい。** 重 0・中 1・軽 6・情報 4。健全性・許可・送信と再検査の一致に、読めば確定する誤りはない。中の 1 件は記録の主張が証拠より強いという問題であり、取り込みの前に results.md を直すことを推す。

## 確かめた結果

**1. 健全性**

- `integerAs_constructed_measure_at` の仮定は `hc`・`hs`・`hi` だけである。任意の `ν`・`η` について `integerAs` の等式を述べており、カタログが正しいという仮定はない。
- `projectInteger_sound`・`predicate_sound`・`encodedQuery_sound` の言明の行は差分にない。変わった補題は非公開のものだけである。
- `predicate_sound` は `approved` について全称である。`Certificate.sound_at` の `withProjection` の場合（CertificateKernel.lean 139–145 行）もこれを使う。したがって、許可の関数が誤っていても健全性は崩れない。許可は保守性のための条件にとどまる。
- `termBind? ν a = none` の場合（Observation.lean 198–211 行、TermSyntax.lean 72 行）、元の側は `bindSlots` の欄が欠けて `Observation.default r.result` を読み 0 になる（String とコレクションは空の値、Character は NUL で `characterCode` は 0）。簡約した側は `.measure m (.integer 0)` が sort に適合せず `getD 0` で 0 になる。像があるときは、`interpretFieldSlot` が sort を照合せずに欄の項の解釈を返すので、両辺は同じ観測を読む。部分観測（`observe`）に関する結論はない。`absentMeasureChecks` の例も、観測が `none` のままであることを確かめている。
- 補足: `hs`（`r.result = m.input`）は意味の上では不要である。sort が違っても両辺は 0 になる。射影の側の照合は保守的な条件であり、健全性の問題はない。

**2. 許可の条件**

- `certificateProjectionCheck` の第二の選択肢は、宣言の存在（`P.cons constructor`）と構成子・所有者・欄数の一致、位置にある `some (some selected)`、`fieldCheck`（fieldValid で `cd.args[ref.position]?` の宣言型を具体化し、その sort を照合する）、選んだ項の `HasSort Γ ref.result` を全て確かめる。
- `dataCheck` は構成値の欄の型を見ない（CheckFormationData.lean 169–170 行）。そのため選んだ項の sort の照合は独立した条件であり、負例 `[some a, some int]` がこれを分けて確かめている。
- `FieldRef.result` だけで許可する経路はない。`projectInteger` は `m.input` を照合し、選んだ項 `t` をさらに簡約しない。受け手とほかの欄にも入らない。
- 許可は検査器が準備した `formation` から作る（`LogicCertificate.projection`、`compactProjection`）。照会や応答から許可を受け取る経路はない。`withProjection` を含む応答は `renameCertificate` が拒否する。

**3. 送信と再検査の一致**

- `encodedQuery`・`queryJson` の `approve`・`replay`（`prepareProjection` を二回使う）・実入口の `inContext` は、どれも同じ `certificateProjectionCheck` と `IntegerProjection.predicate` を使う。
- 射影は一回だけで、入れ子の欄には同じ結果にならない。それでも `Certificate.check` の `withProjection` は「元の形 || 簡約した形」なので、番号を詰めた照会と元の照会の両方で通る。
- 測度の簡約がない照会（整数欄だけの照会を含む）の送信は、条件が `listField` のときと同じで変わらない。

**その他の照合**: 行数（Lean の定義は +31/−23、検査例は +175/−10）は差分と一致する。日本語の写しの 4 箇所は差分の 4 つの塊と一致する。01-12 と 07-04 の見出しへのリンクは存在する。追加した行に手元の絶対パス・`work/`・`private/`・docs/todo への参照はない。

## 所見

### 中

**M1. Bounded について、計画した観測の二つが記録にない**（読めば確定）

- 場所: results.md「別機の検査の結果」の最後の文「合格に必要な観測（上の表）は全て満たした」。
- 問題: 合格条件の表は、017・018 の実入口について、単独の `decodeSample` の照会が欄を経由せず元の項の文字数を読むことと、一括の必須処理が完了し `mismatched` と `preparationFailure` が 0 であることを求めている。結果の節が示すのは、単独の `lean` の欄と本体の上限だけである。
- 根拠: S10 の検査の台本と `acceptance.py` の `lean_verdict` は、単独の終端だけを見る。bounded-rows.json にも、照会の目標と一括の指標はない。受理が射影によるものだという、この改造の要点が証拠に残っていない。
- 修正案: 017・018 の `program/queries-*/queries.json` から本体の接頭辞 `[0,3,1]`・`index` 0 の目標を取り出し、`stringCharacters(v0)` が残る形と SHA-256 を evidence に置く。一括の報告の `mismatched`・`preparationFailure` の件数も記録する。確かめられない場合は、最後の文を確かめた範囲に弱める。

### 軽

**L1. 公理の監査の証拠が空のファイルで、比較になっていない**（読めば確定）

- evidence の `*.axioms` の 4 つは 0 バイトだった。`formal_axioms.awk` は誤りを stderr に出すだけなので、標準出力はいつも空になる。「差がない」という記述は、宣言ごとの公理の集合の比較を示していない。
- 修正案: ログの `depends on axioms` の行を宣言名ごとに抽出して両版で diff し、件数と SHA-256 を残す。または表現を「両版とも許容の三公理だけで awk を終了 0 で通った」に改める。あわせて、型の書き出しで変わった 229 件と宣言数の差 7 件について、比較の出力（名前の一覧と SHA-256）を evidence に残す。

**L2. 整数欄を送信の条件から除いた判断を確かめる例がない**

- `ProofQueries.encodedQuery` の `!(r.result == .integer)` を外しても、どの局所例も失敗しない（CertificateScan の `row` は `projection := fun _ => false`、RecordProjection は `replay` だけを使う）。
- 修正案: CertificateScan に、sort が全て分かっていて許可された整数欄だけを含む照会で、送信される目標が未簡約のままであることを確かめる一例を加える。

**L3. 射影の側の `r.result = m.input` を単独で外す負例がない**

- 負例 `{ r with result := .integer }` は許可の側でも落ちるので、射影の条件を外しても検出できない（健全性には影響しない。情報 I2）。
- 修正案: List の欄を許可した状態で `stringCharacters` などの別の測度を当てる交差の負例を加える。

**L4. design.md が文字数だけの設計のまま**

- design.md の測度の表と「迷った点」の `stringBytes` の段落が、六つの測度へ広げた決定（改造の README の 2026-11-29 の項）を反映していない。results.md の「設計者の決定に従い」から、その項へのリンクがない。
- 修正案: results.md の冒頭に README の決定へのリンクを置き、design.md に六つの測度へ広げたことを一文で追記する。

**L5. 01-12 の用語が同じ章の他の箇所と揃っていない**

- 01-12 の追加段落の「Character の符号」は、同じ章の表の `characterCodeRange` の行の「文字コード」と揃っていない。どちらかに揃える。

**L6. 07-04「証明する性質」の追加段落が `encodedQuery` の条件を写していない**

- 送信の形を変える条件は測度の簡約か sort の未確定であり整数欄だけでは送信の形を変えないこと、条件が成り立つと許可された整数欄も同時に簡約されること、が書かれていない。一文を加える。

### 情報

- I1. 主な言明・信頼条件・証明書の構成子・交換の形式は変わっていない（差分で確かめた）。
- I2. 測度の補題は `hs` がなくても成り立つ。`r.result = m.input` と `BuiltinSchema.measures.any` の照合は保守的な条件である。射影した形の sort の誤りは、`AdmissibleIn` の `Sorted` が別に拒否する。
- I3. 局所例の範囲: Rust の応答器の固定例は前提と目標が同じ照会（P ⊢ P）で、応答器の線形の探索は試していない。CertificateScan での Rust との往復は `BENITOITE_MEASURE_FIXTURE` を与えたときだけ走る。六つの測度で、番号を詰めるスロットを挟む例と前提の側を `encodedQuery` で簡約する例はない（List の長さの既存例がこの経路を代表し、コードは測度について一様なので健全性への影響はない）。
- I4. results.md は「Rust の lib 全件などの作業末の検査は K10.06 と合わせて」と書く。この作業は Lean・Python・文書だけを変えている。AGENTS.md の「Lean だけの作業に Rust の全 lib を追加しない」と矛盾しないよう、K10.06 の側の割り当てであることを明記するとよい。
