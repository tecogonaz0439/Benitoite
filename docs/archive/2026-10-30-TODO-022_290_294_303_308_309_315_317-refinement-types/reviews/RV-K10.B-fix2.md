# RV-K10.B-fix2（f06235dcc）のレビュー

レビュー担当: Claude（Opus 5.5）。基準 `089d393a65a25054b049393837cfb697d40550da`、対象 `f06235dccbbdfd8dcc68797441f0534efaf24f57`。未コミットの `evidence/p1-0245-fixed/` も読んだ。読むだけで行い、cargo・lake・Python は走らせていない。`formal/` の Lean の定義を読み、証明書を手で再生した。

## 判定

**条件付きで取り込んでよい。** 重はない。応答器が作る証明書は、照会の前提・目標とカタログの補題 `listValueLength` だけから組み立てられている。手で追った限り、Lean の `Certificate.check`・`CertificateKernel.refute`・`normalize`・`Certificate.keys`・`Pred.conjuncts` と食い違わない。Rust の通常の検査の採否は変わらない。

取り込む前に、中-2（別機の確認の記録をコミットし、P1 の 1 件を移して要約を直す）を済ませる。中-1（Lean も試験も通っていない証明書の形）と軽は、K10.05 の最初の単位に同梱してもよい。

件数: 重 0、中 2、軽 4、情報 4。

## 読めば確定する事項（確かめたこと）

**証明書の健全性と範囲**（`proof_query_lengths.rs` 66–105 行、213–338 行）

- 照会にない仮定は足していない。`builtin` の葉 `listLength(listValue(…)) = n` は、Lean が `checkRaw` で再検査する。`hyp` は使っていない。
- 再生の追跡: `builtin` で `todo` は `[and(l1,l2), q]` になる。続く `consume` 3 回で facts は `[L−n≤0, n−L≤0]`。次の `consume` で `q = and(P, ¬G)` を分ける。前提の数を p とすると、開く `consume` が p−1 回あり、選んだ前提は `consume`、ほかは `discardTodo`。最後に `consume` で ¬G を facts[3] に置く。`combine [(b,1),(2,1),(3,1)]` の結果が facts[4] になり、`closeLinear 4` で閉じる。
- 定数項も含めて、四つの組み合わせで和が係数 0・上界 −1 になる。
  - Lt と Lt、目標の右が定数（on_right）では b=0。
  - Le と Le では、Le の否定の上界 −1 で揃う。
  - 目標の左が定数（!on_right）では b=1（l2）。
  - `strict` の対応（Lt 同士、Le 同士）は必要十分ではないが、健全である。前提が Lt で目標が Le の組は取りこぼすだけで、誤りにはならない。
- 連言を数える `conjuncts` は Lean の `Pred.conjuncts` と一致する。`And` だけを左から展開し、`True` は数えない。選ばない前提が `and`・`truth`・`falsity` に正規化されても、`discardTodo` が形を問わずに捨てる。
- `key_count` は、Lean の `Term.linearKeys`・`Pred.linearKeys`・`Refutation.keys` と同じ数え方である。整数は数えない。`add`・`neg`・`scale` は下りる。ほかの項は 1 と数える。`and`・`or`・`not` は下りる。`compare` などは 0。これに葉の 1 を足す。Lean の `linearCombination` は長さが一致することを要求するので、総数だけで足りる。
- 0245 の実際の応答は、係数 6 個、`consume` 7・`discardTodo` 2・`consume` 1 の並びで、上の追跡と一致した。
- `MAX_DEPTH` の判定: 証明書の深さは 4p+18 段、応答の枠は 3 段である。判定 `2p+8 ≤ MAX_DEPTH/2−8` は p ≤ 1758 に当たり、7,064 段に収まる。超えたら `None` を返して decide へ戻るので、安全側である。
- `selected` は最初に一致した前提だけを取るが、どの一致でも証明は成り立つ。
- `term_eq` は構造の等号（Lean の `termEq`）なので、線形化の鍵が同じになって相殺する。

**通常の経路**

- 応答器は `src/lib.rs` の `#[cfg(all(feature = "formal-exchange", not(test)))]` の下でだけ製品に入る。
- `exchange.rs` の変更は、`?` の評価順の移動（旧軽-5）だけである。
- 通常の検査・診断・CLI の経路は変わらない。

**台本**

- `entry_rejections` は登録鍵 `k` だけを除外の候補にする。
- 対応ソースを名指しすると、`prepare` は出力を作らずに終了 1 で断る。試験はその両方を確かめている。
- 残りがあるときは終了 3（`PENDING_EXIT`）、例外は 1 で区別される。
- `collect` は、状態記録のある全試行の `stamp` が同一であることを要求する。
- `except` で落とす・停止を一致に数える・`continue` で飛ばす形はない。`run_case` の `except` は、未完として数えるだけである。

**記録**

- `full-replay.json` の 21 行は、546+73+1=620 関係、55+29+1=85 本体で、results.md と一致する。
- 0245 は `p1Violation` で、範囲外の 19 行は `lean.status = notRun` と `outsideNames` を持つ。
- `leafless-source-guard.json` の 2 義務（`mixed-lambda-plain-counterpart`・`mixed-lambda-refined`、`fn:46`、義務 3）は、受理の行に結び付いている。結び付きは、鍵・`entry = surfaceCheck+surfaceCheckAll`・報告の SHA-256・目録の SHA-256（`cb48b291…`）である。
- 未コミットの `p1-0245-fixed`: CLI は両側 `accepted`。`_surface` は全入口で `complete`、`rejectedCertificates` 0、`comparisonLimitExceeded` 0、一括は matched 3。6 応答の全てが `proved`（各 76 操作）で、`listValueLength` を含む。
- 改造の文書に、手元の絶対パス、`work/`・`private/` の参照、docs/todo へのリンクはない。
- コメントが引く 01-12「閉じた述語の評価と捕捉」は実在する。作業 ID のコメント、`unwrap`・`expect`・`as` もない。

## 中

**中-1 Lean の実入口と試験のどちらも通っていない証明書の形がある**

- 場所: `proof_queries.rs` 2307 行と 2346–2357 行（`collection_literal_length_exchange`）。`proof_query_lengths.rs` 79–91 行と 293 行。
- 問題: 正例は `status = proved` と、証明書・操作列が空でないことだけを見る。Lean が通したのは 0245 の一つの形だけである（Lt、on_right、選んだ前提が 0 番、p=3、鍵 6）。次の形は、`length_bound`・`selected`・開く `consume`・`keys` を間違えても、どの試験も失敗しない。
  - `n < x`（b=1）
  - `Le`
  - 選んだ前提が先頭でない形（前に捨てる前提がある）
  - 鍵に `add`・`neg`・`scale` を含む形（例: `v0+1 < L`）
- 影響: 誤りがあれば、Lean は証明書を拒否する（`rejectedCertificates`）。健全性は崩れないが、正しい入力を落とす退行になる。上の手計算では今の式は正しいので、将来の変更を捕まえられない、という指摘である。
- 負例について: 受け入れる状態が `unproved | unsupported` で、未対応の形が `UnsupportedKey` のまま残ることを固定していない。次の負例もない。
  - 向きの違い: 前提 `L < x`、目標 `x < 3`
  - 種類の違い: 前提 `Le`、目標 `Lt`。これは健全性に関わる取り違えである
  - 一辺の違い: 前提 `v1 < L`、目標 `v0 < 3`
- 修正案:
  1. 0245 の照会と、上の 4 形について、期待する証明書の JSON を固定して比べる。少なくとも `terms`、`closeLinear` の番号、係数の長さ、`consume`・`discardTodo` の並びを確かめる。
  2. 種類・向き・一辺の三つの負例を足し、`reason == "UnsupportedKey"` まで表明する。
  3. できれば `n < x` の形の局所対照を一つ別機で通す。Lean を通る記録を残すためである。

**中-2 別機の確認がまだ記録になく、P1 の 1 件が残ったままである**

- 場所: 未追跡の `evidence/p1-0245-fixed/`。results.md の「別機での 0245 の局所確認」の「残り」の表。`full-replay.json` の `projected.p1Violation: 1`。
- 問題: 合格の観測（取りまとめの確認と一致）を results.md の新しい節に記録していない。三文書の指紋と照会の指紋が旧 0245 と同一であることも記録していない。結論の「P1 の 1 件を移さない」の更新もない。
  - `raw-sha256.txt` の名前（`./surface/input-0000/program/report-1.json` など）と、写したときの平たい名前の対応も書いていない。
- 修正案:
  1. 証拠をコミットする。置き換え前と後の指紋は分けたまま、名前の対応を書く。
  2. 観測と work 検査の結果を記録する。
  3. P1 の 1 件を移すかどうかを判定する。
  4. あわせて軽-1 の古い記述を直す。

## 軽

**軽-1 results.md に 0245 を「負例」とする古い記述が残る**

- 場所: results.md 3 行（「残りは範囲外 19、登録済みの負例 1、比較の上限での停止 1」）、12 行（「範囲外・負例・比較停止は一致に数えず」）、487 行（「範囲外・負例・停止の 21 入力の分類」）。
- 問題: 407 行の訂正と `full-replay.json` の `p1Violation` に反する。
- 修正案: 「P1 違反 1（修正後に別機で受理を確認）」などに改める。

**軽-2 局所対照は既存のファイルと同一の写しで、どの試験も読まない**

- 場所: `crates/benitoite/tests/fixtures/formal-check/contravariant-paren-head-counterpart.bnt`。
- 問題:
  - このファイルは `tests/desugar_export/entry-acceptance/contravariant-paren-head-counterpart.bnt` とバイト単位で同一である。
  - `cli_process/formal_check.rs` が読むのは `bindvar/` と `expected.json` だけで、このファイルを読む試験はない（`git grep` でも参照は文書だけ）。
  - README の決定は「この入力を回帰の入力に加えて」としている。今は手動の別機確認と、checks.md の K10.05 の候補の行に留まる。
  - results.md の「固定対照の作成時の関門」の表は「固定対照」と呼んでいるが、自動では走らない。
  - ファイル末尾に改行がない。
- 修正案: 写しを消し、手順と checks.md から元の `entry-acceptance/` のファイルを引く。または、写しを残す理由を書く。K10.05 で `cases.json` に `matched` として登録する（J-K10-4 の後）ことを、checks.md の行に明記する。

**軽-3 一致しないときの探索の手数が、Lt・Le を目標とする照会全体の使用数を変える**

- 場所: `proof_query_lengths.rs` 126–130 行と 234–266 行、`proof_queries.rs` 846–862 行。
- 問題: 一辺が整数の Lt・Le の目標では、一致しなくても前提の節の数だけ `Search/Node` を計上し、decide へ渡す残りの手数が減る。`usedOperations` が変わるので、`formal_proof_compare.py` の前後比較（`aboveProductionLimit` など）に差が出る。全件の再生（`1a7884f28`）は旧い応答器で行ったもので、この影響を含まない。
- 推測の反例: 前提が数千の束縛の連なりで、decide が比較の上限（1,000,000）の手前まで使っていた照会は、新たに `comparisonStepsExhausted` で停止しうる。実例は未確認である。
- 修正案: results.md に、全件の再生が修正前の版であることと、この差が出うることを書く。F-CLOSE か K10.05 の全比較で、使用数の差を 0245 の修正のためと説明できるようにしておく。

**軽-4 `search` の文書コメントが新しい経路を書いていない**

- 場所: `proof_query_lengths.rs` 121–122 行。
- 問題: 今のコメントは「等号の葉と Bytes の置換」だけを書いている。前提の不等式から反駁する経路（`premise_length`）を書いていない。
- 修正案: 一文足す。

## 情報

1. **原本の再読は未実行（要確認）。** results.md の「現行版でこの原本を再読する場合」（終了 3・35270/620）は、まだ実行していない。旧い出力で 311–471 を再実行したときに道具の指紋が違っていれば、新しい `collect` は「saved run used different tools」で断る。再読するなら一度確かめる。
2. **範囲外 19 の根拠は Rust 側の判定である。** 根拠は、Rust の書き手の `outsideNames` と、Lean の読者が起動しなかったこと（`notRun`）である。Lean 自身の範囲外の判定ではない。Lean の拒否ではないので P1 にはならず、受理の証拠にも数えない。results.md の書き方はこれと合っている。
3. **`MAX_DEPTH` の境界の試験はない。** 超えたときは decide に戻るので、安全側である。
4. **前提の長さの事実を補うのは Rust 側である。** `same-shape.json` の Rust の追跡では、葉の前提に Rust の検査器自身が `Eq(listLength(…), 3)` を含めている。Lean の照会にはこの事実がない。応答器は Lean の補題でこれを補っており、照会にない仮定を足してはいない。

## 照合した Lean の定義

`formal/Benitoite/Release/Refinement/` の `CertificateData.lean`・`CertificateKernel.lean`・`RefutationSyntax.lean`・`LogicNormalization.lean`・`LinearCombination.lean`・`Conjunction.lean`・`Linearization.lean`。
