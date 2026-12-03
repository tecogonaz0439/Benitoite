# RV-R20-chatgpt: 段 R20 の段末のレビュー（ChatGPT Pro）

- 依頼: 2026-11-14、設計者の決定（段末の担当は ChatGPT Pro）。依頼文は、R10a-G の段末で最初の依頼文がサイバーセキュリティの疑いで表示されなかったことを踏まえ、篩型と決定手続きの中立な言葉で書いた。
- 対象: 枝 `review/r20`（コミット `d4d7e2951efac25b620354f692f6a7a71ec6e87d`）。
- 回答は設計者が ChatGPT Pro の会話から写した。以下の「回答」の節がその要旨と所見の全文である（GitHub のリンクはファイルと行の形に直した）。処置は末尾の「処置」の節に書く。

## 回答

**条件付き可。** 指定コミットを対象に照合した範囲では、Lean が断る含意を Rust が `Proved` にする経路は見つからなかった。指摘は中が2件、軽が1件。主な問題は、問い合わせの整形式検査に未記載の保守的制限があることと、三箇所で計上対象の操作を計上より先に実行していることである。証明書の検査条件を緩める問題としては確認していない。今回はソースと定義による静的レビューであり、実行環境に Rust／Lean のツールチェーンがなかったため、既存テストの再実行や Rust–Lean の差分実行は行っていない。

### 1. 【中】スナップショット内の参照にも sort を要求しており、Lean の `Pred.Sorted` より狭い

場所: `crates/benitoite/src/proof/term.rs` の `check_references`（1592–1655 行）、`crates/benitoite/src/proof/query.rs` の `VarSorts`（30–78 行）、`crates/benitoite/src/typeck/refine_query.rs` の `leaf_query`（185–204 行）、`correspondence.md` 第2.9節の `check_sorts` の行と第5.3節。

Lean は、変数を参照できること（`Ctx.Readable`: 文脈に存在し、型が `Ordinary`）と、項が特定の sort を持つこと（`Term.HasSort := References ∧ Shape`）を分けている。`listValue` などのスナップショットの `Shape` は外側の sort を決め、各スロット内の項に sort は要求しない（`Context.lean` 76–109 行）。したがって、通常の関数型のような「`Ordinary` だが `Ty.sort? = none`」の変数も、スナップショットのスロット内では参照できる。

一方、Rust の `check_references` は、スロット内まで走査し、変数ごとに `ctx.bound/local/arg_slot(...)` が `Some(Sort)` を返すことを要求する。`VarSorts` は `BTreeMap<TermVar, Sort>` なので、「参照可能だが sort がない」を表せない。`leaf_query` も `sort_of_ty(ty)` が `Some` の変数だけを表に登録する。

差を示す問い合わせ（定義の展開による例であり、実行試験の結果ではない）:

```text
f : 通常の関数型（Ordinary、ただし Ty.sort? = none）

p := Eq(
       Measure(ListLength, ListValue([Some(Var(f))])),
       Integer(1)
     )

問い合わせ： [p] ⊢ p
証明書：     use 0
```

Lean では `f` は参照可能で、リストの長さは整数 sort になるため `p.Sorted` が成立し、証明書 `use 0` も受理される。Rust では `f` の sort を登録できず、`check_references` が `UnboundVar` を返し、`decide::inspect`（`decide.rs` 176–183 行）が探索・証明書検査より前に `QueryError::IllSorted` にする。

これは受理を狭める差である。`correspondence.md` は `check_sorts` を `Pred.Sorted` と「同じ規則」とし、第5.3節でもその対応を前提にしているが、この制限は第5節に記載されていない。ただし、上のスナップショットを含む述語は現行の `Term.Source`／`Pred.Source`（`TermSyntax.lean` 160–185 行）の範囲外であり、通常の表層ソースから、この誤拒否が実際に到達するとは主張しない。公開の `LogicQuery` と `decide`、および対応表が掲げる `Pred.Sorted` 全体との一致に関する契約上の問題として中とした。

修正案: `Pred.Sorted` 全体に合わせるなら、変数の参照可否と `Option<Sort>` を別に保持し、スナップショット内の参照確認には参照可否を使い、`Shape` が変数の sort を要求する位置では従来どおり sort を確かめる。現在の入力範囲に限定する設計なら、対応表の「同じ規則」を条件付きの記述に直し、この制限を第5節と差分照合の入力条件に足す。上の `p ⊢ p` は、その境界を固定する回帰ケースにできる。

### 2. 【中】三箇所で、計上対象の更新・削除を `work` より先に実行している

| ファイル・関数 | 今の順序 |
|---|---|
| `proof/arith/integer.rs` の `unify`（248–249 行） | `*slot = value` → `meter.work(..., Element)?` |
| `proof/arith/rational.rs` の `back_substitute`（256–257 行） | `*slot = chosen` → `meter.work(..., Element)?` |
| `proof/search/atoms.rs` の `SearchKeys::rollback_to`（172–173 行） | `self.terms.pop()` → `meter.work(..., Element)?` |

`signatures.md` 第1.3節（86–93 行）は、各基本操作の直前に計上し、上限が尽きた場合はその操作を行わずに `StepsExhausted` を返すと定める。上の三箇所では順序が逆で、当該操作に到達した時点で残り予算が尽きていると、値の更新または鍵の削除を済ませた後で停止する。その操作は、成功した操作の記録にも使用数にも入らない。特に `rollback_to` では、計上に失敗した一要素も既に取り除かれており、実際に行った操作と、計上した成功済みの接頭辞との対応を崩す。

確認した呼出し経路では、失敗は伝播して判定を停止し、この更新を利用して探索を続け、誤った `Proved` に到達する経路は見つからなかったので重ではない。一方、これは停止時の動作について明示した計上契約の違反であり、Lean の `checkAccounted`（`ProofContract.lean` 85–91 行）も、与えられた操作列と全実作業との一致を別の義務として明記している。

修正案: 三箇所とも、必要な参照・範囲の検証をした後、代入または `pop` の前に `meter.work(...)` を移す。計上量は増やさない。当該操作の直前で予算が尽きる境界に絞り、「停止した当該一要素については、書換え・削除が行われない」を確かめる。

### 3. 【軽】計上照合表の付表Cに、修正前の実装を説明する行が残っている

場所: `r20/r20.43/accounting.md` 第4.1節、付表Cの11・12行（295–299 行）。

| 行 | 照合表の記載 | 指定コミットの実装 |
|---|---|---|
| 11 | 置換の `Hyp` は参照のたびに前提の鎖を読む | 一つの `Substitute` の処理中、最初の `Hyp` で前提参照の列を作り、以後は添字で読む（`kernel/certificate.rs` 363–378 行） |
| 12 | 葉の検査を `Phase::Search` で記録し、段の照合をR50へ申し送る | 検査器から `check_raw` へ `Phase::CheckCertificate` を渡している（`kernel/certificate.rs` 328–341 行、`kernel/refute.rs` 354–366 行） |

証明書の受理条件には影響しないが、R50で操作列や使用数を照合する際、実装と違う期待値を作る原因になる。修正案: 11行目を「`Substitute` ごとの遅延作成・再利用」に、12行目を探索と検査器がそれぞれの段を渡す今の動作に直す。

### 優先項目ごとの照合結果（要旨）

- 検査器と Lean の一致: `check_certificate_list` は前提の列をそのまま、`check_certificate` は各前提の連言を平坦化して渡し、`CertificateKernel.check (Pred.ofConjuncts premises) goal certificate` に対応する（`kernel/certificate.rs` 481–500 行）。鍵の表（順序と重複の保持、最初の構造一致）、`combine`（幅、負の乗数の拒否、多語整数での正確な計算）、`round`（除数が正、幅、係数、上端の下方丸め）、`split`（鍵の参照と左右両枝。`cut = i128::MAX` は既知の停止制限）、`closeLinear`、`closeAtom`、等号・置換、登録済みの補題の候補を照合し、Lean にない候補を受理する差は見つからなかった。`Certificate.checkIn` 相当の上層条件は raw の検査器との比較から外した（対応表が境界を明記している）。
- 入口の分類と反例の実現: `decide` は一つの `with_meter` の中で入力検査・探索・証明書検査・実現を進め、`Proved` は同じ計上器を渡した `check_certificate` の成功に結び付く（`decide.rs` 62–153・220–228 行）。`Refuted` は元の問い合わせの全前提が `Some(true)`、結論が `Some(false)` になることを再評価している（`realize.rs` 284–296 行）。停止理由の写しは Lean の `classify` と受理・拒否の向きが一致する。
- 型検査からの写し: 所見1を除き、`leaf_query` の前提の組立てに受理を広げる差は無い。行き先の頂上が篩型でなくても内部に篩を含めば `NeedsDecomposition` にする（`Ty::has_refinement`）。
- 計上と対応表: 追加の具体的な不一致は所見2。付表Cの例外を含む契約であり、「すべての実作業を厳密に一操作ずつ数える」意味での完全一致とは区別する。`correspondence.md` 第5節の既知の差に、実際には受理を広げている例は無い。追加すべき差は所見1。

### 全体の結論

受理の安全性を支える、探索結果を独立の検査器に通すことと、反例候補を元の問い合わせで閉じて再評価することは実装されている。受け入れの条件は、所見2の三箇所を操作前に計上する順序へ直すこと、所見1について参照可否を sort と分けるか入力範囲と既知の保守的制限を明記すること、所見3の照合表を今の実装に更新することの三点。Rust と Lean の受理集合の完全一致まで保証するには、条件を揃えた差分実行による確認が別途必要である。

**全体の結論：条件付き可。**
