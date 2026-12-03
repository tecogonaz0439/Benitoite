# RV-R20.G 群 G（反例の実現・判定の入口・葉の問い合わせ・上限と報告）の本レビュー

- 日付: 2026-11-14
- レビュー担当: Opus 5.5 のサブエージェント（J-R20-7 の決定。群 B〜H の本レビュー）
- 対象: san_benito のコミット `1b19bfce439a1de4e8c80813b9b6d44cc4f949e7`。`git diff 7f690750bb3fcfb433f4a5ee9edfbac017824b4d 1b19bfce439a1de4e8c80813b9b6d44cc4f949e7` のうち `proof/realize.rs`・`decide.rs`・`query.rs`・`outcome.rs`・`text.rs`・`mod.rs`・`search/`、`typeck/refine_query.rs`・`typeck/tests/refine_query.rs`（R20.34〜.40。群 F の処置は対象外）
- 読んだもの: detail.md 第2〜4・6・8節（J-R20-2・3・8・12）、units.md 群 G の各節、signatures.md 第1.3・5〜8・15〜21節、r20.34〜r20.40 の results.md、Lean の `ProofContract.lean`（`checkAccounted`・`replayProof`）・`Surface/CheckSubtyping.lean`（`classify`・`LogicCertificate.result`）・`Context.lean`（`Ty.carrierFacts`・`Ty.assume`・`Ctx.facts`）・`Le.lean`（`assumptions`・`introduce`・`refine`）
- 試したこと: scratchpad の写し（`git archive` で展開）で、群 G の完了条件のテスト 34 件、写しだけに置いた乱数の問い合わせの試験（後述）、変異の試験 2 件、確保の試験 2 件、反例の台本 87 件を走らせた。リポジトリの作業木は、この所見のファイルのほかに変えていない

## 乱数の問い合わせによる独立の確かめ（重点 1）

写しの `proof/` に試験だけのモジュールを置き、`decide`（上限 400,000）を乱数の問い合わせで走らせた。問い合わせは、整数の変数 3 個と、列・bytes・文字列・文字の変数の measure（`ListLength`・`BytesLength`・`StringCharacters`・`StringBytes`・`CharacterCode`）を項に持つ `Le`・`Lt`・`Eq`・`Not`・`And`・`Or` の深さ 2 の述語で、前提 0〜3 個と結論 1 個である。種 5 個で計 8,300 件を走らせた。

| 確かめたこと | 方法 | 結果 |
|---|---|---|
| `Proved` 2,566 件の証明書 | 新しい計上器（上限 `u64::MAX`）で `check_certificate` に再び通す | 全件受理 |
| `Proved` の意味 | 整数 −3〜3 の全組と、列・bytes の長さ 0〜2、文字列の（文字数, byte 数）6 組、符号 3 種の全組で、前提が真なら結論が真かを独立の評価器で確かめる | 反例 0 件 |
| `Refuted` 3,842 件の反例 | 独立の評価器で、問い合わせの全変数に値があること、値が sort に合うこと（列は `ListValue`、文字列は `String` など）、前提が全て真で結論が偽であることを確かめる。文字列の文字数と byte 数は実際の文字列から数え直す | 全件成立 |
| steps の超過がどの段でも `Unknown(StepsExhausted)` か | 上限なしの使用数 U について、上限 U で同じ構成子になること、上限 U−1 と 0〜U−1 の乱数の上限で `Unknown(StepsExhausted)` と予約 0 になること | 例外 0 件（入力・探索・実現・検査器のどこで切れても同じ） |
| `Rejected` | 整った問い合わせでは出ないはず | 0 件 |

候補不足（`Unproved`）は 1,683 件で、そのうち `UnsupportedKey` が 946 件である（所見 6）。`Unknown(StepsExhausted)` は 209 件で、`Unknown(CoefficientRepresentation)` は小さな係数のため出なかった。

## 所見

### 1. 中（重点 2・5）: 文字列の実現が steps を数える前に byte 数分を確保し、既定の上限でプロセスが落ちる

- 場所: `crates/benitoite/src/proof/realize.rs` の `build_string`、534 行の `String::with_capacity(byte_count)`
- 内容: `build_string` は、文字ごとに `meter.work` を呼ぶ前に、byte 数の全体を `with_capacity` で確保する。byte 数は算術の段の整数の割当で、上限と関係なく大きくなりうる。signatures.md 第1.3節の 1（各基本操作の直前に数える。確保を含む）と、AGENTS.md「組み込みの関数の書き方」の「値を作る関数は、確保の前に大きさを確かめる」に反する。
- 再現（試して確かめた）: sort が `String` の `Bound(0)` について、前提 `2^50 ≤ chars(x)` と `bytes(x) == chars(x)`、結論 `False` の問い合わせを `decide`（上限 100,000、既定の値）に渡すと、`memory allocation of 1125899906842625 bytes failed` でプロセスが SIGABRT で止まる。`realize` に（文字数 2^50, byte 数 2^50）の候補を直接渡しても同じである。R10b が型検査から呼ぶと、利用者の篩一つで型検査が abort する。panic 境界も通らない。
- 修正案: `with_capacity` を外すか、`work_many(REALIZE_PHASE, Operation::Element, character_count)` と byte 数の計上を済ませた後に確保する。`u64`・`usize` への変換の失敗（503〜519 行）は `StringLengthsInconsistent` でなく、bytes の経路（422・425 行）と同じく `StepsExhausted` にする（その長さの文字列は上限の内で作れない）。上の再現の問い合わせを `outcome_table` の行（期待 `Unknown(StepsExhausted)`）か `realize` のテストに足し、上限 100,000 で終わることを確かめる。
- 補足（情報）: bytes の経路は `work_many(count)` を確保の前に呼ぶので、既定の上限では起きない。ただし `work_many` は一回の呼び出しで n を数えるので、利用者が `@proofSteps` に大きな値（構文は `u64` の範囲を受ける）を書くと、n steps に当たる n byte の確保が O(1) の時間で起きる。steps は時間の上限であり記憶域の上限ではない点を、R70 の上限の測り直しへ申し送る。
- 確度: 試して確かめた

### 2. 中（重点 3）: 行き先の頂上が篩でなく内側に篩を持つ義務を `NoRefinement`（義務ではない）と返す

- 場所: `crates/benitoite/src/typeck/refine_query.rs` の `leaf_query`、139〜141 行。signatures.md 第19節の `QueryShape::NoRefinement` の説明、detail.md 第2.2節の R10b の行
- 内容: `leaf_query` は `outcome.to` の頂上が `Ty::Refined` でなければ、常に `NoRefinement` を返す。一方、`typeck/context.rs` の `finish_refine_obligations` は `to.has_refinement()`（型のどこかに篩型か依存する関数型がある）で義務を残す（`types/mod.rs` の `Ty::has_refinement`）。したがって `from = List<Integer>`、`to = List<Integer{v | 0 < v}>` のような、分解の要る義務が `NoRefinement` になる。署名は `NoRefinement` を「行き先が篩を持たない（義務ではない）」と定義しており、R10b がこの説明どおりに義務から外すと、頂上だけを比べて受理する形（重点 3 の弱め方）になる。コードの文書コメントは「どちらも受理ではない」と書くので現時点の振る舞いは受理を広げないが、R10b が読む契約の名前と説明が実際の場合を表していない。`unrefined_target_is_not_a_query` の 3 行はどれも篩を全く持たない `to` で、この場合を含まない。
- 修正案: `to` の頂上が篩でなく `to.has_refinement()` が真なら `NeedsDecomposition` を返し、`NoRefinement` は `to` が篩を全く持たないときだけにする。`structured_target_needs_decomposition` に `(list(Integer), list(refined(Integer, p)))` と依存する関数型の行（期待 `NeedsDecomposition`）を足す。signatures.md 第19節と detail.md 第2.2節の説明を同じに直す。
- 確度: 読めば確定（`finish_refine_obligations` の 855・873 行と `Ty::has_refinement` を読んだ）

### 3. 中（重点 1）: 探索・実現・入口の内部の不具合を `Rejected(Malformation::WrongTodoShape)` に寄せる分類が、名前と意味で合わない

- 場所: `crates/benitoite/src/proof/decide.rs` の `checked_decision`（235 行）と `decision_from_stop`（251 行）
- 内容: Lean の `classify` は `.stopped .malformed` を `.rejected` へ写すので、構成子を `Rejected` にすること自体は Lean と一致する。しかし理由の `WrongTodoShape` は検査器の「枝の読み」の理由（証明書の待ちの形が違う）であり、`ProofStop::Malformed` の出どころ（入口の節の数の溢れ、探索の枝の戻しの不一致、実現の文字列の数え直しの不一致、算術の内部など）を表さない。signatures.md 第6節は `Rejected` を「検査器が証明書を断った」と定義し、報告の文 `REJECTED`（`proof/text.rs`）も「the certificate failed the checker」と書くので、実現の段の不具合が「証明書が検査器に断られた／待ちの形の誤り」として R60 に届く。処理系の不具合の調べる手がかりを誤らせる。
- テストの欠け（試して確かめた）: `decision_from_stop` の `ProofStop::Malformed` の腕を `Decision::Unknown(UnknownReason::StepsExhausted)` に変えても、`proof::` と `typeck::tests::refine_query` の 161 件が全て通る。`checker_refusal_is_rejected_not_unknown` は `CheckFailure::Malformed`（`MissingRoot`）の腕だけを確かめ、`ProofStop::Malformed` の腕は確かめない。detail.md 第4.0節の 3 が禁じる「拒否を Unknown にする」を捕まえる行が無い。
- 修正案: 署名の変更として設計者に諮る。案は (a) `Malformation` に処理系の内部の不具合を表す構成子（例 `Internal`）を足し、報告の文を「検査器が断った」と「内部の不具合」で分ける、(b) 現状の構成子のまま、`Rejected` の意味を signatures.md 第6節・`text.rs` の文で「検査器の拒否または内部の不具合」に広げる。どちらでも、`decision_from_stop(ProofStop::Malformed)` と `checked_decision` の `Stopped(Malformed)` の腕を直接呼ぶ行（期待 `Rejected`）を `decide` のテストに足す。取りまとめのメモの「入力の走査を入口と探索で二度行う費用」は所見 7 に書く。
- 確度: 読めば確定（分類）、試して確かめた（テストの欠け）

### 4. 軽（重点 2・7）: 結論の評価が `None` のときに反例にしないことを確かめるテストが無い

- 場所: `crates/benitoite/src/proof/realize.rs` の `realize`（290 行）と同ファイルの `mod tests`
- 内容: 本体は正しく、結論が `Some(false)` のときだけ反例にする。しかし 290 行の条件を `== Some(true)`（`None` を偽とみなす）に変えても、`proof::` の全テストが通る（試して確かめた）。前提の `None` は `premise_false_under_realization_is_unproved` の `charactersIn` の行が捕まえるが、結論の側の行が無い。units.md R20.35 の「評価が `None` の前提を真とする」の対になる弱め方である。
- 修正案: `premise_false_under_realization_is_unproved` か `realized_integer_model_is_refuted` に、結論が評価できない行（整数の項への `charactersIn` など。期待 `Unproved(GoalNotFalse)`）を足す。
- 確度: 試して確かめた

### 5. 軽（重点 5）: 失敗の理由の取り違え（受理の側ではないが、理由を別の値で埋める）

- 場所: `crates/benitoite/src/proof/realize.rs` の `model_satisfies`（129〜136 行）、`build_value` の文字列の腕（437〜441 行）
- 内容: (1) `model_satisfies` は割当の確認の乗算・加算が保存幅を超えると「満たさない」とし、探索は空の候補（`UnconstrainedAtom`）を返す。群 F の所見 7 の処置（保存幅の外で割当を確かめられないときは空の割当にせず `Stopped(CoefficientRepresentation)`）と扱いが違う。算術の段が同じ事実で既に確かめているので実際には届きにくいが、届けば理由が誤る。(2) byte 数が負で文字数が 0 以上のとき、`NegativeMeasure` でなく `StringLengthsInconsistent` になる。(3) 所見 1 の変換の失敗の理由。
- 修正案: (1) は `Err(_)` を `Err(ProofStop::CoefficientRepresentation)` に写す（または関数の約束として書く）。(2) は `bytes < 0` を先に `NegativeMeasure` にする。
- 確度: 読めば確定

### 6. 情報（重点 2）: 文字列の measure が片方しか鍵に無い候補は、全て `UnsupportedKey` になる

- 場所: `crates/benitoite/src/proof/realize.rs` の `build_value`（434〜436 行）
- 内容: 乱数の試験の `Unproved(UnsupportedKey)` 946 件は、表示した例が全て、文字列の変数の `StringCharacters` か `StringBytes` の片方だけが鍵にある候補であった。うち 809 件は、小さな領域に反例があった。units.md R20.35 の表は「同じ String の変数の `StringCharacters` c と `StringBytes` b」を実現の行とし、片方だけの形は「他の形」に当たるので、実装は表どおりである。ただし `len(s) ≥ 1` のような篩の違反が反例でなく候補不足として利用者に示される。
- 修正案（設計者の判断）: 片方だけのときは、もう片方を最小の値（文字数 c だけなら ASCII で b = c、byte 数 b だけなら c = b）に決めて閉じた評価にかける案がある。閉じた評価が前提と結論を確かめるので健全性は変わらず、J-R20-2 の「元の型に属する具体値」にも収まる。採るなら R20.35 の表の行を足す。
- 確度: 試して確かめた（件数）、読めば確定（原因）

### 7. 軽（重点 1・5）: 入力の走査を入口と探索で二度数え、探索の数え直しの結果は捨てる

- 場所: `crates/benitoite/src/proof/decide.rs` の `inspect`・`run`（129〜143 行）、`proof/search/mod.rs` の 734〜743 行と 1091 行
- 内容: `decide` は `inspect` で前提と結論の節を数え（`Phase::Input`）、探索も同じ入力を `pred_size` で数える（`Phase::Search`）。探索の数え直しは `measures.input_nodes` のためだけで、`decide` はその値を捨てる。実在の仕事を数えているので計上の規則には反しないが、入力の節の数だけ上限を余分に使う。探索の `sorts` の引数も使われない（`let _ = sorts;`）。
- 修正案: 署名を変えない範囲では、`.43` の照合表の付表に「入口と探索の二度の入力の走査」として載せる。直すなら、探索の入力の数え直しを `decide` から呼ぶ経路で省く非公開の入口を置く。
- 確度: 読めば確定

### 8. 軽（重点 5）: 実現の段の `BTreeMap` の引きを一操作と数える

- 場所: `crates/benitoite/src/proof/realize.rs` の `realize_key`（306・317 行の `sorts.get`）、`remember`（392〜398 行）、`predicate_variables_are_realized`（620〜621 行）
- 内容: `VarSorts` と実現の表の引き・挿入は、`TermVar`（固定幅）の比較を O(log n) 回行うが、一回の `CompareWord` として数える。比較一つずつは固定幅なので、群 A〜F の「長さに比例する仕事を一回と数える」形の対数の版である。
- 修正案: `.43` の照合表の付表に載せる（群 C の `ClosedValue`、R20.07 の `scope::Target` と同じ扱い）。
- 確度: 読めば確定

### 9. 軽（重点 7）: 本番のコメントが計画の文書を引く

- 場所: `crates/benitoite/src/proof/realize.rs` 7 行（「signatures.md 第1.3節「計上の規則」」）、`crates/benitoite/src/typeck/refine_query.rs` 114 行（「signatures.md 第1.3節の 4」）
- 内容: AGENTS.md「コメントと名前」は根拠を今の設計書の節か AGENTS.md の節で示すとする。signatures.md は改造の終わりに `docs/archive/` へ移るので、保管した計画を引くコメントになる。
- 修正案: 設計書 01-12「篩の係数と基本操作の計上」を引く。
- 確度: 読めば確定

### 10. 情報（重点 6）: 群 F の確認の軽の所見 12・15 は群 G で直っていない

- 内容: 群 F の処置（`a6bb4a037`）の後に `proof/search` を変えた群 G の単位は無い（R20.34 の `35bafd149` は処置より前）。所見 12（開いた枝と停止の経路で中間の木の予約を `discard_reservations` で破棄しない）は、`search` の `Err` と `Open` の経路（1108〜1121 行）に `discard_reservations` が無いまま残る。後始末は `with_meter` の終わりの一括の破棄で数えられるが、`Open` の後の実現の段の間も予約が上限を占める。所見 15（`Frame::CasesLeft` の腕の `arithmetic_at = None` を外す変異を捕まえる行）も足されていない。群 H で直す。
- 確度: 読めば確定

### 11. 情報: 確かめて問題が無かった点

- `decide` は探索が閉じた木を、同じ計上器で `check_certificate`（Lean の `CertificateKernel.check`）に元の前提と結論で通し、`Ok` のときだけ `Proved` を返す。閉じた結論の葉も同じ経路を通る。検査器の拒否は `Rejected`、`StepsExhausted`・`CoefficientRepresentation` は対応する `Unknown` に写り、Lean の `classify` と同じ区分である。
- 反例の実現は J-R20-2 の表の行に限られる。整数は `Integer` の sort の変数だけ、bytes は 0 以上、文字列は `0 ≤ c ≤ b ≤ 4c`、列・対応・集合は 0 だけ、文字は Unicode のスカラ値だけで、欄の射影と他の形は `UnsupportedKey`、鍵に無い変数は `UnconstrainedAtom` になる。前提の評価が `Some(true)` でなければ `PremiseNotTrue`、結論が `Some(false)` でなければ `GoalNotFalse` で、`None` を真偽に読み替えない。`build_string` は 4・3・2・1 byte の文字の組で b − c を正確に作り、作った文字列の文字数と byte 数を数え直す（式を確かめ、乱数の試験で実際の文字列から数え直した）。
- `carrier_facts` は Lean の `Ty.carrierFacts` の 9 場合（`Integer` は i64 の端、七整数と Byte の上下端、Decimal の `decimalRepresented`）と同じ集合を同じ順で返し、他の芯（Float・Character・型引数を持つ組み込みなど）は空である。`assume` は篩の連言の葉を後ろに連ねる（`Ty::refined` が平坦化を保証する）。
- `leaf_query` の前提は、`refine` で `p` を先頭に、続けて基の型の `assume`、文脈の値の型の事実（内側の節が先。Lean の `Ctx.facts` の `zipIdx` の順）、事実の節（`Pred.lift`）の順で、Lean の `p :: assumptions Γ Φ a` と同じである。基の型は構造全体の等号で比べ、型引数の中の篩が違えば `NeedsDecomposition` になる。`OpenContext` は `Err` で返り受理を広げない。結論や `p` に残る外側の `Bound` は、`decide` の sort の検査で `IllSorted` になり、事実の持ち上げで自己に捕まらない。
- 報告は使用数・上限・出どころ・版を持ち、証明書と節の番号を持たない。`ReportKind`・`UnknownReason`・`UnrealizedReason`・`LimitSource` の全構成子に `proof::text` の文があり、`match` で網羅される。`Malformation` と `QueryError` に文が無いのは、処理系の不具合の説明を診断の文に載せない AGENTS.md「文言」の規約に合う。
- 本番のコードの `unwrap`・`expect`・添字・`as` の変換・`#[allow]`・`panic!` は 0 件である（差分の grep。テストのモジュールの許可は規約の表の範囲）。計上の外の複製は `TermVar`（固定幅）と型検査の側の写しだけである。

## 群 G の完了条件

| 条件（detail.md 第4.2節・units.md） | 状態 |
|---|---|
| R20.34〜.40 の完了条件のテスト | 34 件が存在し、写しで通った |
| `outcome_table` が構成子と理由で通る | 通る。行 10（負の長さ）は `realize` の入口（取りまとめの判断どおり） |
| `leaf_query` が分解の要る形を受理しない | 頂上が篩の形では満たす。頂上が篩でなく内側に篩を持つ形は `NoRefinement` になり、契約の説明と合わない（所見 2） |
| 反例の台本 87 件の外れが 0 件 | 写しの debug の実行ファイルで `misses=0`（本レビューで実行） |
| O025・O026・O137・O152 のテスト | 全て存在し通る |

## 全体の結論

**条件付き可**。健全性に関わる誤り（検査器を通さない `Proved`、実現できない候補の反例、文脈の篩の欠落、頂上だけの比較による受理）は、読んだ範囲と 8,300 件の乱数の試験で見つからなかった。群 G の完了条件は形の上では満たす。条件は次の三つである。

1. 所見 1（文字列の実現の確保が計上より先で、既定の上限で abort する）を直し、再現の行をテストに足す。R10b が型検査から `decide` を呼ぶ前に必要である。
2. 所見 2（内側に篩を持つ行き先の `NoRefinement`）を直すか、R10b が読む前に契約の説明を改める。
3. 所見 3（`ProofStop::Malformed` の分類）を設計者に諮り、選んだ形でテストの行を足す。

軽の所見 4〜9 と群 F から持ち越した所見 10 は、群 H の単位（`proof/search` に触る .43 など）で直してよい。

## 処置の確認（2026-11-14）

- 確認の担当: Opus 5.5 のサブエージェント（本レビューと同じ担当の型）
- 対象: san_benito のコミット `b557dfff2`（群 G の処置の取り込み）。処置の差分は `git diff b557dfff2^1 b557dfff2^2`（ソース 8 ファイルと文書 3 ファイル）。比較の基準は処置の前の `b557dfff2^1`（`6936482a1`）
- 読んだもの: 処置の差分の全体、処置の記録 `r20/r20-g-fix/results.md`、処置の依頼文、Lean の `Surface/CheckSubtyping.lean`（`classify`・`LogicCertificate.unknown_accounting`・`malformed_rejected`）、`types/mod.rs` の `Ty::has_refinement`・`FnTy::is_dependent`・`ty_references_own_values`、`typeck/context.rs` の `finish_refine_obligations`、`proof/kernel/certificate.rs` の `stopped`、docs/todo の language.md（所見 6 の登録）
- 試したこと: scratchpad に `git archive` で処置の版と処置の前の版を写し、写しだけに置いた乱数の問い合わせの試験（統合テストの一ファイル）、`proof::` と `typeck::tests::refine_query` の lib テスト、変異の試験 5 件を release の構成で走らせた。リポジトリの作業木は、この節の追記のほかに変えていない。写しと生成物は確認の後に消した

### 乱数の問い合わせによる再確認（確かめること 1）

本レビューと同じ形の生成器（整数の変数 3 個と、列・bytes・文字列・文字の変数の measure を項に持つ `Le`・`Lt`・`Eq`・`Not`・`And`・`Or` の深さ 2 の述語、前提 0〜3 個と結論 1 個、定数 −3〜3、`Add`・`Neg`・`Scale`）を書き直し、`decide`（上限 400,000）を走らせた。本レビューの試験のコードは残っていないので、乱数の列は本レビューと同じではない。

| 群 | 件数 | 結果の内訳 | 誤り |
|---|---:|---|---:|
| 小さな定数（種 5 個） | 8,300 | `Proved` 2,317・`Refuted` 2,041・`Unproved(UnsupportedKey)` 2,067・`Unproved(NonEmptyCollection)` 847・`Unproved(StringLengthsInconsistent)` 587・`Unknown(StepsExhausted)` 441 | 0 |
| 大きな定数を混ぜた群（種 3 個。4 回に 1 回、定数を ±2^20・2^40・2^50・2^62・2^64・2^70 にする） | 3,000 | `Proved` 796・`Refuted` 730・`Unproved` 1,298・`Unknown(StepsExhausted)` 176 | 0（後述の所見 12 の 5 件は誤りに数えていない） |

各件で確かめたことは本レビューと同じである。`Proved` の証明書は新しい計上器（上限 `u64::MAX`）で `check_certificate` に再び通して全件受理した。`Proved` の意味は、問い合わせに現れる変数だけを、整数 −3〜3、列と bytes の長さ 0〜2、文字列 6 個（`""`・`"a"`・`"é"`・`"あ"`・`"😀"`・`"ab"`）、文字 3 個の全組で独立の評価器にかけ、前提が真で結論が偽の組は 0 件だった。`Refuted` の反例は、問い合わせの全変数に値があること、値の形が sort に合うこと、実際の値から数え直した measure で前提が全て真・結論が偽であることを確かめ、全件成立した。`Rejected` は 0 件、終わりの予約数は全件 0 である。上限で切る確かめは、`Unknown(StepsExhausted)` でない各件の使用数 U について、上限 U で同じ `Decision` になり、上限 U−1・0・[0, U) の乱数 2 個で `Unknown(StepsExhausted)` と予約 0 になることを確かめ、例外は 0 件だった。

処置の前の版（`b557dfff2^1`）で同じ 8,300 件を走らせると、結果の構成子と理由は 8,300 件全てで一致した。本レビューの版で閉じた・反例にした問い合わせを処置の版で落としたものは無い。使用数が変わったのは `Refuted` の 260 件だけで、文字列の実現で確保の byte 数を数えるようになった分である（処置の記録の申し送り 3 のとおり）。大きな定数の群は、処置の前の版では所見 1 の abort で止まるので比べていない。

所見 1 の問い合わせは `outcome_table` の行として通る。加えて、文字数の下限 2^17・2^40・2^50・2^62・2^63 と byte 数 = 文字数 × 1・2・4 の 6 通りを上限 100,000 と 400,000 で走らせ、全て abort せずに `Unknown(StepsExhausted)`・予約 0 を返した。2^17 × 1 は処置の前の数え方なら上限 400,000 に収まる長さであり、確保の計上が加わって `Unknown(StepsExhausted)` になる。これは申し送り 3 の費用の増加の例であり、誤りではない。

### 所見ごとの確認

| 所見 | 処置 | 確かめたこと | 状態 |
|---|---|---|---|
| 1（中） | `build_string` は確保の前に `work_many(Element, byte 数)` を呼び、長さの変換の失敗を `StepsExhausted` にした。`outcome_table` に上限 100,000 の再現の行を足した | 上の乱数の群と 6 通りの変種で abort しない。`proof/` の他の確保（bytes の `vec!` など）が計上の後であることを処置の記録どおりに読んで確かめた | 閉じた。ただし変換の失敗の扱いに所見 12 を足す |
| 2（中） | 頂上が篩でないとき `to.has_refinement()` が真なら `NeedsDecomposition` | 確かめること 3 の節。`has_refinement` を `false` に置き換える変異で `structured_target_needs_decomposition` が落ちる | 閉じた |
| 3（中） | `Malformation::Internal` を足し、`ProofStop::Malformed` を `Rejected(Internal)` に写す。`checked_decision` の停止の腕も同じ写しを通す | 確かめること 2 の節。`decision_from_stop` の `Malformed` の腕を `Unknown(StepsExhausted)` に変える変異で `internal_stop_is_rejected_not_unknown` が落ちる | 閉じた |
| 4（軽） | `premise_false_under_realization_is_unproved` に結論が評価できない行を足した | 結論の条件を `== Some(true)` に変える変異で落ちる | 閉じた |
| 5（軽） | (1) `model_satisfies` の保存幅の超過を `CoefficientRepresentation`、(2) 負の byte 数を先に `NegativeMeasure`、(3) は所見 1 と同じ | 差分を読み、足した二つの行が理由を構成子で比べていることを確かめた。(1) は群 F の所見 7 の処置と同じ扱いで、候補を作らないので受理の側へ寄らない | 閉じた |
| 8（軽） | 対数の分を数えず、.43 の照合表の付表に載せる | 処置の記録に付表の文がある。群 C の `ClosedValue`・R20.07 の `scope::Target` と同じ扱いで、選んだ理由も妥当である | 付表で代えてよい（下の結論の 2） |
| 9（軽） | `realize.rs`・`refine_query.rs` のコメントを設計書 01-12「篩の係数と基本操作の計上」に直した | `crates/benitoite/src` の本番のコメントに `signatures.md` は残らない | 閉じた。テストのコメントに所見 13 を足す |
| 群 F の 12（軽） | 開いた枝で終わった探索で、中間の木の予約を `discard_reservations` で破棄する | 破棄を外す変異で `open_branch_discards_intermediate_reservations` が落ちる。`destroy_reserved` は残りの予算を要求しないので、破棄が新しい `StepsExhausted` を生まない。停止の経路は `with_meter` の終わりの一括の破棄に任せる（RV-R20.F の修正案どおり） | 閉じた |
| 群 F の 15（軽） | `cases_left_restores_arithmetic_marker` を足した | `Frame::CasesLeft` の腕の `arithmetic_at = None` を外す変異で落ちる | 閉じた |

所見 6（情報）は docs/todo の language.md に登録されている。所見 7（軽）は処置しない判断で、付表の文が処置の記録にある。

### `Malformation::Internal` と Lean の `classify`（確かめること 2）

Lean の `classify` は `.unproved` と `.stopped .malformed` を `.rejected` へ、他の停止を `.unknown (some reason)` へ写す（`Surface/CheckSubtyping.lean`）。処置の後の `decision_from_stop` は `Malformed` を `Rejected(Internal)`、`StepsExhausted`・`CoefficientRepresentation` を `Unknown` の同じ理由へ写すので、受理・拒否・打ち切りの区分は Lean と一致する。`Internal` は `Rejected` の側にあり、`Decision::is_proved` は偽である。`LogicCertificate.malformed_rejected`（malformed を不明に変えない）にも合う。

報告の文 `REJECTED` は「rejected: the certificate failed the checker or an internal invariant was violated」で、検査器の拒否と内部の不具合の両方を表し、意味と合う。`Malformation` の構成子を人向けの報告へ出さないので、R60 が二つを分けるには報告の型に欄が要る（処置の記録の申し送り 4）。これは R60 の判断であり、群 G の条件ではない。

情報: 検査器の内部（`proof/kernel/`）は、自身の `ProofStop::Malformed` を `stopped(理由, stop)` で文脈の理由へ写す（`WrongTodoShape` が 37 箇所）。したがって `CheckFailure::Stopped(ProofStop::Malformed)` は実際には作られず、`checked_decision` のその腕は防御の腕である。検査器の内部の不具合が `WrongTodoShape` などの名前で届く点は所見 3 と同じ種類の名前のずれだが、所見 3 の範囲（`decide.rs`）の外であり、受理・拒否の別は Lean と一致するので、群 G の条件にしない。

### 所見 2 の処置が篩の無い型を `NeedsDecomposition` にしないか（確かめること 3）

`Ty::has_refinement` は、`Refined` で真、`Fn` で `is_dependent()` か引数・結果・失敗の型の再帰、`Con`・`App` で型引数の再帰、`Param`・`Rigid` で偽である。`is_dependent` は `ty_references_own_values` で自身の引数への参照を探すが、値の変数への参照は `Refined` の述語の中にしか現れない（`Con`・`App`・`Fn` の腕は子を辿るだけで、`Refined` の腕だけが `pred_references_own_values` を呼ぶ）。したがって、型のどこにも `Refined` を持たない型で `has_refinement` が真になることは無く、篩の無い行き先は従来どおり `NoRefinement` になる。`unrefined_target_is_not_a_query` の三行もそのまま通る。

`finish_refine_obligations` は `to.has_refinement()` が偽の流れを義務にしないので、`leaf_query` の `NoRefinement` は「義務ではない」と同じ条件になり、所見 2 が指摘した契約の名前と実際の食い違いは無くなった。引数の位置（反変）にだけ篩がある関数型も `NeedsDecomposition` になり、受理しない側に倒れる。

### 新しい所見

#### 12. 軽（確かめること 1・4。本書の続きの番号で、群 F の確認の所見 12 とは別）: 長さの変換の失敗を `StepsExhausted` で返すが、計上器は尽きていない

- 場所: `crates/benitoite/src/proof/realize.rs` の `build_string` の冒頭の四つの変換（`u64::try_from`・`usize::try_from` の `map_err(|_| ProofStop::StepsExhausted)`）、`build_value` の `Bytes` と `StringLengths` の腕の `u64::try_from(..).map_err(|_| ProofStop::StepsExhausted)`
- 内容: 文字数か byte 数が `u64` に収まらない候補（例: 文字数 ≥ 2^63 で byte 数 = 文字数 × 4）では、計上器を進めずに `StepsExhausted` を返す。結果は `Unknown(StepsExhausted)` だが、使用数は上限より小さく、上限を変えても変わらない。大きな定数の群で 5 件あり、例えば前提 `2^63 ≤ chars(s)`・`bytes(s) == 4 * chars(s)`、結論 `False` は、上限 100,000 でも 400,000 でも使用数 6,486 で `Unknown(StepsExhausted)` を返した（試して確かめた）。報告は `the step limit was exhausted` と使用数 6,486・上限 100,000 を並べ、detail.md 第6.2節の「steps を上げれば変わりうる」と食い違う。LLM が診断を読んで `@proofSteps` を上げても結果は変わらない。bytes の経路は処置の前から同じ形で、文字列の経路は所見 1 の修正案（本レビューの案）で同じ形になった。受理を広げる誤りではない。
- 補足: Lean の `LogicCertificate.unknown_accounting` は、検査器の結果の `unknown` が操作の列の停止に対応することを言う。実現の段は Lean の検査器の外なのでこの定理に直接は反しないが、操作の記録（`ActionSink`）が停止で終わらない `Unknown(StepsExhausted)` を作る点は、「steps の超過は計上器の停止である」という群 A 以来の約束から外れる。
- 修正案: 変換に失敗したとき、`StepsExhausted` を直接返さず、`meter.work_many(REALIZE_PHASE, Operation::Element, u64::MAX)` を呼んで残りの予算を数え切ってから停止を返す（その長さは `u64::MAX` 回より多い仕事を要するので、どの上限でも止まる。`work_many` は収まる分を数えてから `StepsExhausted` を返す）。上の問い合わせを `outcome_table` に足し、`Unknown(StepsExhausted)` と使用数 = 上限を確かめる。bytes の経路も同じ関数を通す。
- 確度: 試して確かめた（件数と例）、読めば確定（原因）

#### 13. 軽（重点 7）: テストのコメントがレビューの番号を引く

- 場所: `crates/benitoite/src/proof/decide.rs` の `huge_string_query` の文書コメント（「RV-R20.G の所見1」）
- 内容: AGENTS.md「コメントと名前」は、コメントに作業の ID を引かず、根拠を今の設計書の節か AGENTS.md の節で示すとする。レビューの記録は改造とともに `docs/archive/` へ移る。処置の前の `crates/benitoite/src` には `RV-R20` を引くコメントが無く、これが最初の一つである。
- 修正案: 「実現の段が確保の前に仕事を数えていなければ、2^50 byte の確保でプロセスが落ちる」までにとどめ、番号を消す（必要なら設計書 01-12「篩の係数と基本操作の計上」を引く）。
- 確度: 読めば確定

新しい重・中の所見は無い。処置の差分の本番のコードに `unwrap`・`expect`・添字・`as` の変換・`#[allow]`・`panic!` は無い（差分の追加行の grep。テストのモジュールの `expect`・`panic!` は規約の表の範囲）。受理を広げる形（`None` の読み替え、頂上だけの比較、拒否の `Unknown` への丸め）は足されていない。

### 処置の確認の結論

**群 G を閉じてよい**。中の所見 1〜3 は閉じた。乱数の問い合わせ 11,300 件で誤りは 0 件、処置の前の版と同じ 8,300 件の結果の構成子と理由は全て一致した。軽の所見 4・5・9 と群 F の確認の所見 12・15 は閉じた。

残るのは軽の所見だけであり、次のとおり .43 の付表か段末で代えてよい。

1. 新しい所見 12（変換の失敗の `StepsExhausted` で計上器が尽きていない）は、受理に関わらず、`u64` を超える長さの候補でだけ起きる。.43 か段末の処置で直してよい。R60 が `Unknown(StepsExhausted)` の診断で上限を上げるよう案内するなら、その前に直す（R60 の前提に書き写す）。
2. 所見 7・8 は .43 の照合表の付表に載せることで代えてよい。ただし付表の文は処置の記録 `r20/r20-g-fix/results.md` にだけあり、signatures.md 第1.3節（3a と同じ形）や units.md の .43 の節には写されていない。取りまとめが .43 の入力へ写すことを条件とする。
3. 新しい所見 13 は、.43 か段末で `decide.rs` に触れるときに直してよい。
