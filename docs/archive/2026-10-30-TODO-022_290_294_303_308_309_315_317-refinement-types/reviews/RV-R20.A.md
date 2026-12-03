# RV-R20.A 群 A（共有の型と契約）の独立レビュー

2026-11-13。レビューア: Opus 5.5 のサブエージェント（依頼文 `RV-R20.A-prompt` による）。対象は作業ディレクトリ `Benitoite-r20`（ブランチ `m014/r20-a-review`、HEAD `ced52e9f4`）の `git diff c6ab30485 ced52e9f4`。所見のファイル以外は変えていない。git の書き込みはしていない。

## 確かめた方法

- 読んだもの: 差分の全体（`proof/` の 9 ファイル、`types/refine.rs`・`typeck/refine_lower.rs`・`typeck/decls.rs`・`types/mod.rs`・`typeck/tests/refinement.rs`）、detail.md 第3節・第4.0節・第4.2節・第8節、units.md の群 A、signatures.md 第0〜8節・第20〜21節、checker-cases.md 第1節、各単位の results.md、Lean の `StepAccounting`・`CoefficientModel`・`ProofContract`・`ProofReplayExamples`（`negativeDivisor` など）・`AccountingWork.rollback`・`LinearSyntax`・`CertificateSyntax`・`RefutationSyntax`・`EqualityMode`・`EqProofSyntax`・`LinearCombination`（`LinearStep`）・`PreparedLeafSyntax`・`CertificateData`・`Surface/CheckSubtyping`（`Decision`・`classify`）・`Types.lean`（`ConName`）、設計書 01-12「篩の係数と基本操作の計上」。
- 試し（作業ディレクトリの外の scratchpad）:
  - T1: `proof/steps.rs`・`wide.rs`・`coefficient.rs` のテストの外の部分だけを写した小さなクレート（`rva`）で、(a) 外側の計上器の予約を内側の計上器の `destroy` に渡す、(b) 予約を `with_meter` の戻り値で外へ出して別の計上器に渡す、(c) 二つの計上器を `std::mem::swap` で入れ替える、の三つが `error[E0521]`、(d) 予約の `clone()` が `error[E0599]` になることを確かめた。群 A の完了条件の「別の計上器の予約を渡す形がコンパイルの誤りになる」は、この写しでも成り立つ。
  - T2: 同じクレートで `WideInt::zero().mul_pow10(u32::MAX, …)` を上限 10 で走らせた（所見 1）。
  - T3: クレート全体の写し（`rv-copy`）の `types/refine.rs` に試しのモジュールを足し、旧版（`c6ab30485`）の `Term::shift`・`bind`・`bind_opt`・`sort_checked`・`check_references` と `Pred::shift`・`bind`・`check_sorts` を機械的に写した関数と、導出の `Term` の写しを置いて、乱数で作った項・述語で新旧を比べた（結果は「試しの結果」の節）。

注記（手順の事故）: T1 の写しを作るとき、scratchpad に既にあった `brand/`（取りまとめの印の確かめ直しの写しと思われる）の `Cargo.toml` を上書きし、`src/` に 4 ファイルを足してしまった。足した 4 ファイルは消し、`Cargo.toml` は `benitoite` への path 依存を持つ形に書き戻したが、元の字面と同じかは分からない。`src/main.rs` は触っていない。取りまとめが `brand/` を使い直すときは `Cargo.toml` を確かめてほしい。

## 所見

### 所見 1（中）`WideInt::mul_pow10` は 0 の値で指数の回数だけ数えずに回る

- 場所: `crates/benitoite/src/proof/wide.rs` の `WideInt::mul_pow10`（`for _ in 0..exponent { value = value.mul(&ten, phase, meter)?; }`）と `WideInt::mul` の先頭（`if self.is_zero() || other.is_zero() { return Ok(Self::zero()); }`）。
- 内容: `mul` は 0 を掛けるとき基本操作を数えずに返す（これ自体は O(1) なので正しい）。`mul_pow10` は値が 0 のとき、その O(1) の呼び出しを `exponent` 回（最大 2^32−1 回）繰り返し、各回で何も数えない。T2 では上限 10 で `Ok(true)`、`used: 1`（`from_i128(10)` の一語だけ）を返し、デバッグのビルドで 62.4 秒かかった（release では最適化でループが消えて 1µs）。計上器を受け取る関数の中の可変長の仕事を数えない形で、detail.md 第4.0節の 3「計上の省略」と signatures.md 第1.3節の 1 に当たる。群 C の閉じた Decimal の比較（`decimalAligned c s d t`、係数 0 と大きな scale）や、R50 の交換から来る `Term::Decimal` の scale で届く。
- 修正案: 複製の後に `if value.is_zero() { return Ok(value); }` を置く（数学の値は 0 のまま。正確さは変わらない）か、各回の掛け算の前に `meter.work(phase, Operation::Mul)?` を数える。`stops_before_the_operation_when_steps_run_out` か `matches_i128_where_it_fits` に「0 × 10^大きな指数」の行を足し、使用数が指数に依らない（又は指数以上である）ことを確かめる。
- 確度: 試して確かめた（T2）。

### 所見 2（中）木の規則の表に、反証と等号の配列の「届かない節」と、`push_*` の経路の拒否の行が無い

- 場所: `crates/benitoite/src/proof/certificate.rs` の `tests::tree_rules_reject_malformed_arrays`。
- 内容: units.md R20.05 の完了条件は「三つの配列それぞれの自分の参照・後ろの参照・二度の参照・届かない節」だが、届かない節の行は証明書の配列（`certificate_unreachable`）だけで、反証の配列（例 `refutations [CloseLinear(0)]`・証明書 `[Use(0)]`）と等号の配列（例 `equalities [Refl]`・証明書 `[Use(0)]`）の行が無い。`validate` の末尾の `refutations_seen`・`equalities_seen` の二つのループを消しても、このテストは全行通る。届かない節を受理すると、J-R20-10 の「証明書の大きさ（節の数）が Lean の木の節の数と一致する」が崩れる（`node_count` と `ProofMeasures::certificate_nodes`）。また、表は全行を `from_parts` で通し、`push_*`＋`set_root` の経路は長いテストの正しい鎖だけで、拒否の行が一つも無い。読むと `set_root` は `from_parts` と同じ `validate` を通るので、受理と拒否の別は二つの入口で一致する（下の所見 8）が、`set_root` の中で `validate` を呼ばない書き換えをテストが捕まえない。また、反証の節を反証の親と証明書の `Refute` の両方から参照する行（配列をまたぐ共有。等号では `equality_shared_across_certificates` がある）も無い。
- 修正案: 表に `refutation_unreachable`・`equality_unreachable`・`refutation_shared_across_arrays`（`refutations [CloseLinear(0), Consume(R0)]`、証明書 `[Refute(R0), Refute(R1), Cases(C0, C1)]` の形）の 3 行を足す。各行を `from_parts` と、`push_*` で一節ずつ足して `set_root` する経路の両方に通し、二つの受理・拒否が一致することを確かめる（`push_*` が途中で断った行は、その時点の拒否を期待にする）。checker-cases.md 第1節の行を減らさず、表の外の行として足す（R20.05 の results.md の 5 と同じ扱い）。
- 確度: 読めば確定する（行の欠け）。ループを消してもテストが通ることは、`validate` の制御の流れから読んで確かめた（試していない）。

### 所見 3（中）積み重ねの組み直しで、取り出しの失敗を `Pred::True`・`Term::Unit`・整数の 0 で埋める

- 場所: `crates/benitoite/src/types/refine.rs` の `Pred::bind`（`BuildAnd`・`BuildOr`・`BuildNot` の `results.pop().unwrap_or(Self::True)` と末尾の `results.pop().unwrap_or(Self::True)`）、`impl Clone for Term`（取り出しの失敗の `return Term::Unit` 九箇所と末尾）、`Term::bind_opt`（`?` で `None` を返し、`Term::bind` が整数の 0 にする）、`impl Ord for Term` の `_ => {}`（等しいものとして続ける）。
- 内容: どれも積み重ねの対応が崩れたときだけ通る腕で、今の作りでは届かない（T3 でも届かなかった）。ただし、崩れたときの結果は「述語を真にする」「項を別の項にする」で、`Pred::bind` は篩の述語の置換（前提と結論の両方）に使うので、結論が `True` に化けると型検査の受理が広がる。detail.md 第4.0節の 3 の「失敗を `true` として返す」の形そのものであり、書き換えの前の `map_chain`・`bind_chain` は `ChainFrame::Awaiting { left }` の作りで「対応が崩れる経路が無い」形だった（旧のコメント）。`Term::shift` は崩れると `None`（呼び出し側が処理系の不具合として扱う）で、こちらは閉じる側に倒れている。
- 修正案: 署名（`Pred::bind -> Pred`・`Clone`）は変えられないので、取り出しが失敗しない作りにする。例えば、子の結果を別の並びへ積まず、`enum Frame { And { left: Option<Pred>, right: &Pred }, Or { … }, Not }` のように親の枠が左の結果を持ち、右の結果が出た時点で枠から組み直す（旧の `ChainFrame` と同じ考え方）。それが重いなら、少なくとも `Pred::bind` の埋め値を `Pred::False` にして（前提では強め、結論では証明できない側へ倒れる。結論側では受理が狭まるだけ）、コメントで「届かない腕であり、崩れたときは受理を広げない側へ倒す」と書く。`Term::clone` の `Term::Unit` も同じく、届かないことを型で示せる形が望ましい。
- 確度: 読めば確定する（形）。届かないことは T3 の範囲で試して確かめた（反例は出なかった）。

### 所見 4（軽）深い項の長いテストが `Term::shift`・`bind`・`sort`・`check_references` を通らない

- 場所: `types::refine::tests::deep_term_is_cloned_compared_hashed_and_dropped_without_recursion`・`deep_negation_binds_and_sorts_without_recursion`。
- 内容: 深い `Add` の項のテストは trait の実装（複製・等号・順序・hash・`Debug`・破棄）だけを通り、深い `Not` のテストは本体が浅い `Eq` なので、項の側の `shift`・`bind_opt`・`sort_checked`・`check_references` の深い入力を通らない。第3節の契約「深い項の明示の積み重ね」のうち、項の関数の側は長いテストで守られていない。これらを再帰へ戻す退行を捕まえない。単位の完了条件の書き方どおりではあり、実装の食い違いではない。
- 修正案: 深い `Add` の項を `Pred::Le(deep, 0)` に入れて `shift`・`bind`・`check_sorts`・`Term::sort` を通す行と、`ListValue` の入れ子の深い鎖（`check_references` の経路）の行を、既存の長いテストに足す（gc-stress では同じく 10,000）。
- 確度: 読めば確定する。

### 所見 5（軽）`term_impls_match_derived` は同じ構成子どうしの違う値の順序を比べない

- 場所: `types::refine::tests::term_impls_match_derived`。
- 内容: 20 行は構成子ごとに一つの値で、全対の比較は違う構成子どうしと自分自身だけになる。同じ構成子の中の比較（位置の並びの `None` と `Some`、長さの違い、対応の鍵を値より先に比べること、データの構成子を欄より先に比べること、欄の射影の `FieldRef` を受け手より先に比べること、`Scale` の係数を先に比べること）は、手書きの `Ord` の積み重ね（`TermCmpTask::Slots`）の要の部分だが、表では導出と比べていない。T3 の乱数の比較（同じ構成子の組を多く含む）では食い違いは無かった。
- 修正案: 同じ構成子で違う値の組を各構成子に一つ以上足す（上の六つを含める）。又は、T3 と同じく、浅い乱数の項の組を導出の写しと比べる行をテストに足す。
- 確度: 読めば確定する（行の欠け）。実装の正しさは T3 で試して確かめた。

### 所見 6（軽）計上の外の可変長の仕事と、数えない導出の trait の範囲

- 場所: `proof/certificate.rs` の `validate`（最初に三つの `vec![false; len]` を作る）、`proof/wide.rs` の `mul`（`vec![0u32; length]`）、`proof/nnf.rs` の `truncate`（節一つを `Element` 一回で数え、`Literal` の `Pred` の破棄の大きさに依らない）。`WideInt`・`Linear`・`CertificateTree`・`NnfNode`・`EqNode` などの導出の `Clone`・`PartialEq`。
- 内容: 前の三つは、確保と後始末が入力の大きさに比例するのに、数える前に行うか、一回にまとめる。設計書 01-12 は確保の時間を数えないとするので規則の違反ではないが、上限 0 で 10^9 節の `from_parts` を呼ぶと、最初の `work` で止まる前に 10^9 バイトの印を確保する。後ろの導出の trait は可変長の複製と比較を計上器なしで行う公開の関数であり、signatures.md 第1.3節の 3 が数えない使用を禁じるのは `Term`・`Pred` だけである。今の群 A の本番のコードはこれらを使っていない。
- 修正案: 第1.3節の 3 の一覧に `WideInt`・`Linear`・証明書と NNF の型の導出の `Clone`・`==` を足し、.43 の照合表の付表で確かめる。`validate` は印の配列を作る前に `meter.work_many(Phase::Input, Operation::Element, 節の総数)` で数えるか、`work` の後に節ごとに伸ばす。`truncate` の破棄の粒度は群 B の NNF の後始末の予約（取り消しの記録）で決めるので、そこへの申し送りとする。
- 確度: 読めば確定する。

### 所見 7（軽）手書きの `Debug` は `{:#?}` で導出と違う

- 場所: `impl fmt::Debug for Term`（`write!(f, "Var({value:?})")` など）。
- 内容: `{:?}` の書式は導出と同じ（T3 で乱数の項でも確かめた）。`{:#?}`（整形）では、導出は複数行に字下げするが、手書きは一行のままで、`Decimal` だけ `debug_struct` を使うので整形になる。処理系の本番のコードで項に `{:#?}` を使う箇所は無く（`grep` ではテストの診断の表示だけ）、署名の第21節の 15 は `{:?}` の意味で閉じてよい。
- 修正案: 閉じる記録に「`{:?}` に限る」と書く。手書きの実装のコメントにも同じことを書く。
- 確度: 読めば確定する。

### 所見 8（情報）`push_*` と `from_parts` の検査の一致

- `set_root` と `from_parts` は同じ `validate` を通るので、配列が同じなら受理と拒否は一致する。`push_*` は子の番号・一つの節の中の同じ子・配列をまたぐ範囲を先に断るだけで、`validate` より多くを受理する経路は無い。根を決めた後の `push_*` は `UnreachableNode` で断る。理由の構成子は経路で違いうる（索引 0 の `Cases(R1, R1)` は `push_refutation` では `SharedChild`、`validate` では `ForwardChild`）が、Lean の raw は理由を持たないので受理・拒否の一致だけが要る。
- 木の性質の論証: 反証と等号の節は同じ配列の前の節だけを指し、証明書の節だけが配列をまたいで反証と等号を指す。`validate` は根以外の各証明書の節がちょうど一度参照され、全ての反証と等号の節がちょうど一度参照されることを要求する。親の番号は子より大きいので、親を辿る列は有限で、証明書の配列では参照されない唯一の節である根に着き、反証と等号の配列ではどこかで証明書の節に着く。したがって共有・循環・届かない節は無い。根が他の節から参照される形は、最大の番号の節が参照され得ないことから、別の節が届かない節として断られる。

### 所見 9（情報）結果の型の構成と R10b・R60 への申し送り

- `Decision::Proved { certificate }` と `ProofOutcome` の欄は公開で、根の無い `CertificateTree::new()` で `Proved` を作れる（`only_proved_is_proved` が実際に作る）。型は「`Proved` なら検査器が受理した」を守らない。署名どおりであり群 A の誤りではないが、R10b は `decide` の戻り値だけを型付けの根拠にし、外から作った `ProofOutcome` を受け取る口を持たないことを .36 と R10b の詳細化に書くとよい。
- `ProofOutcome` は `usage.limit` と `limit.value` の両方を持ち、`report` は `usage.limit` を写す。二つが食い違う値を作れるので、.36 で同じ値になることを確かめる行を置くとよい。
- `CheckFailure::Stopped(ProofStop::Malformed)` を作らない約束はコメントだけで、型は禁じない。.13 で `CheckFailure` を作る関数を一つに絞るとよい。
- `Decision` の五分類と Lean の `classify` の対応: Lean の `proved`・`unknown (some stop)`・`rejected` に対し、Rust は `Proved`・`Unknown(UnknownReason)`・`Rejected` に `Refuted`・`Unproved` を足す。`is_proved` は `Proved` だけを真とし、`UnknownReason::from_stop` は `Malformed` を `None`（Lean の `.stopped .malformed => .rejected`）にする。受理の向きで Lean より広い点は無い。

### 所見 10（情報）Lean との対応で確かめた点（食い違いなし）

- 計上器: `work` は使用数＋予約数＋1 ≦ 上限、`create` は＋2 ≦ 上限で使用数と予約数を 1 ずつ増やし、予約の番号は生成の順（Lean の `next`）、`destroy` は予約の集合にある組だけを消して使用数を 1 増やし残りを要求しない、無い組は `Malformed`。`work_many` の停止は Lean の `execute` の停止した接頭辞と同じ状態と記録になる。`with_meter` の終わりは Lean の `rollback s.pending`（新しい予約から）と同じ順で破棄を記録する（`AccountingWork.rollback`）。印は T1 で確かめた。
- 係数: `binary` は Lean の `CoefficientModel.binary 128`（入力は `i128` なので常に表現可能、零除数は `none`、結果の保存）と一致し、除算は `checked_div_euclid`（Lean の `Int` の `/`。`ProofReplayExamples` の `negativeDivisor` の `(−3)/(−2) = 2` と一致）。最小値/−1 は `NotRepresented`。`store` は Lean の `storeCoefficient` の `coefficientRepresentation` を返し、steps の超過と混ぜない。
- 一時の正確な整数: 符号と `u32` の語の正規形（上位の 0 の語なし、0 は正）で、和・差・積・比較・`i128` との往復を読んで確かめた。`to_i128` の負の端（2^127）も正しい。
- 構成子の数と欄: `CertificateNode` 7・`RefutationNode` 9・`LinearStep` 2・`EqNode` 9・`BuiltinLemma` 14（`FieldAtom { sort, constructors: Vec<ConName> }`）・`NnfNode` 6・`EqualityMode` 2・`PreparedLeaf` の 4 欄が、Lean の構成子と欄の順に一致する。`Substitute` の三つの欄の `Box` は欄の数と順を変えない。整数の番号（`u32`）と係数（`i128`）は Lean の `Nat`・`Int` より狭く、受理を広げない。
- 構成子の名前: `ConName` の等号は字面の一致（`from_text` が正規の `#<n>` だけを `Declared` にするので内部の形が一意）で、Lean の `ConName := String` の等号と一致する。空の名前どうしは一致し、宣言された名前とは一致しない。順序は Lean の字面の順と違うが、detail.md 第8.1節のとおり Lean で順序を読む規則は `keyCode?`・`sortCodes` だけで、観測される結果は向きに依らない。
- `UnknownReason` は二つだけで、`ProofStop` の三つと区別される。

## 試しの結果

T3（`cargo test -p benitoite --lib --release -- --exact types::refine::rv_diff::rv_differential`、写しの中だけ）: `test result: ok. 1 passed`（0.75 秒）。

- 項 200,000 組（深さ 3 まで、20 構成子の全て、構成子の名前は宣言・空・任意の字面、組の 1/4 は複製どうし、148,421 組が導出の写しで不等）で、`{:?}` の字面・hash・`cmp`・`==`・複製が導出の写しと一致し、`shift`（`u32::MAX` の移しで `None` になる場合を含む）・`bind`・`bind_opt`（像の `None` と範囲の外の番号を含む）・`sort_checked`・`check_references` が旧版と一致した。
- 述語 50,000 個（`And`・`Or`・`Not` を深さ 4 まで）で、`shift`・`bind`・`check_sorts`（最初の誤りの種類まで）が旧版と一致した。
- 最初の実行は、`arg_slot` が `Some` を返す文脈で `ArgSlot` の sort が旧版（常に `UnboundVar`）と違って止まった。これは J-R20-4 の決定どおりの変更なので、旧版との比較は `arg_slot` が `None` の文脈に限った。既定の実装の文脈（`DefCtx`）でも一致した。
- したがって、R20.04 の書き換え（de Bruijn の番号の移し、位置の中の像の無い番号を `None` に残し位置の外で 0 にする扱い、`ArgSlot` の既定の扱い、最初の誤りの順）は、浅い入力の範囲で書き換えの前と同じ振る舞いである。深い入力は所見 4 のとおりテストが無い。

## 全体の結論

**条件付き可**。群 A の六つの契約（raw と上層の境界は群 D で固まるので除く）は、署名どおりにコンパイルでき、Lean の状態遷移・係数の部分演算・構成子の数と欄・結果の分類と一致する。Lean より多くを受理する入口は見つからなかった。条件は次の三つである。

1. 所見 1 を直す（`mul_pow10` の 0 の値の計上の省略）。群 C の閉じた Decimal の比較より前に要る。
2. 所見 2 の表の行（反証と等号の届かない節、配列をまたぐ反証の共有、`push_*`＋`set_root` の経路での同じ行）を足す。
3. 所見 3 の、取り出しの失敗を `Pred::True` などで埋める腕を、失敗しない作りに直す（少なくとも `Pred::bind` は受理を広げない側へ倒す）。

所見 4〜7 は群 B の .07 の前までに処置すればよい。

## signatures.md 第21節の点

| # | 点 | 閉じてよいか |
|---:|---|---|
| 1 | `work_many` の停止した接頭辞と `ActionSink` の記録の形 | **閉じてよい**。記録は Lean の `Action` と一対一（`Work { phase, op }`・`Create(cleanup)`・`Destroy { id, cleanup }`、番号は Lean の `next` と同じ）で、成功した接頭辞だけを記録し、`runActions` の写しで再生すると同じ状態になる（`recorded_actions_replay_to_the_same_state`・`work_many_keeps_the_stopped_prefix`）。停止の理由は記録でなく戻り値にあることを、R50 の詳細化で書き出しの形に入れる |
| 2 | `WideInt` の語の幅と計上の粒度 | **所見 1 を直した後に閉じてよい**。語は `u32` でホストに依らず、語の読取り・生成・語の演算を各一回数える粒度は第3.1節と単位の節に合う |
| 3 | 木の規則の検査の形、`Box<PreparedLeaf>` | **所見 2 の行を足した後に閉じてよい**。検査の形（節ごとの参照の印、配列をまたぐ範囲、根以外がちょうど一度参照）は木の性質を与え（所見 8）、`push_*` と `from_parts` は同じ `validate` を通る。`Box<PreparedLeaf>` と `Substitute` の `Box` は Lean の欄の数と順を変えない |
| 4 | `VarSorts` の `BTreeMap<TermVar, Sort>` と `SortCtx` の実装 | **閉じてよい**。三つの変数の形を一つの表で引き、違う sort の二度目の挿入を断る。表の仕事は問い合わせを作る側で steps に数えない（第5節） |
| 5 | `Decision`・`ProofOutcome`・`ProofReport`・`Malformation` の欄と構成子 | **群 A の範囲では閉じてよい**（`Malformation` の過不足は .24、R10b・R60 の読む形は各詳細化で照らす、のとおり残す）。所見 9 の三点を .36・.13 と R10b の詳細化へ申し送る |
| 15 | `Term` の手書きの `Debug` が導出と同じ書式 | **`{:?}` に限って閉じてよい**（所見 7）。`term_impls_match_derived` と T3 で確かめた |

参考: 群 A の終わりに閉じる予定の #17（`ConName` の順序で表示の順が変わらない）は、`failure_types_keep_order_and_display` が書き換えの前の期待で通り、取りまとめの記録で R10a の既存の試験と反例の台本 87 件の外れ 0 件なので、閉じてよい。

## 処置の確認（2026-11-13）

レビューア: Opus 5.5 のサブエージェント（依頼文 `RV-R20.A-confirm-prompt` による）。対象は `git diff 822ff19ca 5411a6cd1`（ブランチ `m014/r20-a-fix`）、処置の記録 `r20/r20-a-fix/results.md`、取りまとめの検査の記録（長いテスト 3 件×2 構成、work、stack_probe、反例の台本 87 件）。所見のファイル以外は変えていない。git の書き込みはしていない。

### 確かめた方法

- 差分の全体（`proof/wide.rs`・`proof/certificate.rs`・`types/refine.rs`・`signatures.md`）を読んだ。Lean の `formal/Benitoite/Release/Refinement/TermSyntax.lean` の `termBind?`・`slotBind`・`bindSlots`・`termBind`・`predBind` と照らした。
- T4（scratchpad の新しいディレクトリ `rv-fix-copy`。`5411a6cd1` の `git archive` に、前回の T3 の試しのモジュール `rv_diff.rs` を写して足した）: 前回の T3 の比較（書き換えの前の再帰の版 `c6ab30485` の `shift`・`bind`・`bind_opt`・`sort_checked`・`check_references`・`Pred::shift`・`bind`・`check_sorts` と、導出の写し）をそのまま走らせ、加えて新しい比較 `rv_fix_differential` を足した。項 150,000 組（深さ 5 まで、110,775 組が不等）で複製・`cmp`（両向き）・`==`・hash を導出の写しと、`bind_opt`・`bind`・`env.lifted()` での `bind`（像の `None` を含む環境 59,300 個）を旧版と比べた。述語 100,000 組（`And`・`Or`・`Not` を深さ 5 まで、`True`・`False`・`Eq`・`Le`・`Lt`・`ConstructorIs`・`DecimalRepresented` の葉）で、複製・`cmp`・`==` を導出の述語の写しと、`bind`（`lifted` を含む）・`shift` を旧版と比べた。結果: `test result: ok. 2 passed`（release、0.89 秒）。食い違いは無かった。同じ写しで `deep_term_is_cloned_compared_hashed_and_dropped_without_recursion` を `--ignored --exact`（release）で走らせ、`test result: ok. 1 passed`。
- 前回の T3 で書き換えの前の版（`ced52e9f4` = `822ff19ca` の `src`）が旧の再帰の版と一致したので、T4 と合わせて、処置の書き換え（`RebuildFrame`・`Pred::bind` の枠・`Ord` の腕）は `822ff19ca` と同じ振る舞いである（浅い乱数の入力の範囲。深い入力は長いテストが通ることまで）。

### 所見ごとの判定

| # | 判定 | 理由 |
|---:|---|---|
| 1 | **閉じた** | `mul_pow10` は複製の後に `value.is_zero()` で返す。0 の複製は語を持たないので計上も 0。`stops_before_the_operation_when_steps_run_out` に `0 × 10^e`（e = 0, 1, 100, `u32::MAX`）を上限 10 で走らせ、値 0・使用数 0・予約 0 を確かめる行が入った。値が 0 でない大きな指数は各回の `mul` が数えるので、上限で止まる |
| 2 | **閉じた** | `refutation_unreachable`・`equality_unreachable`・`refutation_shared_across_arrays` の 3 行が入り、期待は `UnreachableNode`・`UnreachableNode`・`SharedChild`。全行を `from_parts` と、`push_*`（反証・等号・証明書の順）＋`set_root` の二経路に通し、各経路の結果を同じ `expected` と比べ、二つの一致も確かめる。`set_root` が `validate` を呼ばない書き換えは届かない節の行で落ちる。既存の行と期待は変わっていない |
| 3 | **閉じた**（`Term::shift`・`Pred::shift` は所見 11 に分けた） | `impl Clone for Term`・`Term::bind_opt`/`bind` は `rebuild_term` の枠（`RebuildFrame`）に載り、子の結果は親の枠が持つ。結果の並びから取り出す箇所が無く、`Term::Unit`・整数の 0 で埋める腕は無い（葉の `TermLeaf::Unit => Term::Unit` は値の写しである）。`Pred::bind` は `AndLeft`/`AndRight`・`OrLeft`/`OrRight`・`Not` の枠で、`unwrap_or(Self::True)` は無い（テストの外の grep で 0 件を確かめた）。`impl Ord for Term` は先頭の番号の比較をやめ、20 の構成子の全てに同じ構成子どうしの腕があり、`_` の腕は違う構成子の組だけが届き `term_rank` の順を返す。`cmp_pred_leaf` の `_` も同じ形に直った。`Term::bind` の最上位の `None => Term::Integer(0)` は、`bind_opt` の `None` が最上位の `Bound` の像の無い場合だけであり、Lean の `termBind ν t := (termBind? ν t).getD (.integer 0)`（`termBind? (.var i) = ν i`）と同じ意味である。位置の中の `slot` の判定は Lean の `slotBind (some t) = termBind? ν t`、位置の外の子の整数の 0 は `.field r ((termBind? ν t).getD (.integer 0))` などと一致する。T4 でも旧版と一致した |
| 4 | **閉じた**（軽い残りを所見 12 に書いた） | 深い `Add` の項を `Pred::Le` に入れて `Term::sort`・`check_sorts`・`shift`・`bind` を通す行と、`ListValue` の 1,000,000 段（gc-stress で 10,000）の入れ子で `check_references` を通す行が入った。長いテストは二構成で通っている |
| 5 | **閉じた** | 11 行（`ListValue` 3・`MapValue` 2・`DataValue` 2・`Field` 2・`Scale` 2）が入った。各組は、後の欄を先に比べる誤りと、正しい比較とで向きが逆になる値で作ってある（例: 鍵 1 と 2 に値 9 と 0、構成子 52 と 51 に欄 0 と 9、`FieldRef` の owner 61 と 63 に受け手 9 と 0、係数 1 と 2 に引数 9 と 0）。`None` と `Some`、長さの違いもある |
| 6 | **閉じた**（`truncate` の粒度は群 B への申し送りのまま） | `validate` は三つの配列の総数を `work_many(Phase::Input, Element, 総数)` で数えてから印を確保し、`mul` は長さを `work_many(phase, Element, length)` で数えてから結果の領域を確保する。`work_many` は上限までだけ数えて止まるので、上限 0 で大きな配列を確保しない。`EXPECTED` の変更は計上の規則に合う: 段 5 の 5×8 は長さ 1+1=2 語で `Element` が 2 増え、段 8 の 3×10 と 30×10 もそれぞれ 1+1=2 語で各 2 増える。`Mul` の前の `Element` の数（段 5 は 3→5、段 8 は複製 2・10 の生成 1・領域 2・語の読取り 3 で 6→8、二つ目の積は前の積の語の生成 1・上位の 0 の読取り 2・領域 2・語の読取り 3 で 6→8）と、長さ 51+2+4=57 を数え直して一致した。`Element` どうしは区別されないので、足した位置の前後は Lean の写しとの比較に影響しない。期待を出力に合わせただけの変更ではない。設計書 01-12 は基本操作の粒度を規範とし、例示の操作数を実装ごとに固定しないので、確保の前の計上を足すことは規則の範囲にある。signatures.md 第1.3節の 3 に `WideInt` ほかの導出の `==`・`clone` の禁止が入った |
| 7 | **閉じた** | `impl fmt::Debug for Term` の直前に「`{:?}` に限る」旨のコメントが入った |

### 規約と「黙って弱める形」の確かめ

- `git diff 822ff19ca 5411a6cd1 -U0 -- crates/benitoite/src` の追加行に、`unwrap`・`expect`・`as` の数値の変換・`#[allow]`・`unwrap_or` は無い。`panic!` の 3 行はいずれも `#[cfg(test)] mod tests` の中である。添字は無い。`u64::try_from(..).map_err(|_| ProofStop::Malformed)` は `usize` からの変換の失敗を処理系の不具合として返す形で、規約どおり。
- detail.md 第4.0節の 3: 失敗を `Ok`・`true` にする腕、`_ =>` で未知の形を受理する腕、計上の省略、テストの行の削除・期待の弱めは見つからなかった（`EXPECTED` の変更は上の所見 6 の判定のとおり規則に合わせたもの）。`Ord` の `_` は受理でなく順序を返し、届くのは違う構成子の組だけである。
- 取りまとめの work では `random_programs` の `random_differential` が 60 秒の予算を超えて落ち、単独の再実行で通った（results.md）。処置の差分はこのテストの経路の速さに関わらない（`Term`・`Pred` の複製と束縛の組み直しの形が変わったが、T4 で振る舞いは一致し、長いテストの所要も小さい）ので、同時に動いていた Lean のビルドの負荷という見立てに反する材料は無い。ただし予算の余裕が 5〜10 秒しかない点は、群 B 以降の work でも同じ落ち方をしうる（情報）。

### 新しい所見

#### 所見 11（軽）`Term::shift`・`Pred::shift` の取り出しの失敗は、`ValueEnv::lifted` を通ると整数の 0 になる

- 場所: `types/refine.rs` の `Term::shift`（`TermBuildTask::WrapSlot => slots.push(Some(terms.pop()?))`・`take_slots(..)?` など）、`Pred::shift`（`results.pop()?`）、`ValueEnv::lifted`（`term.shift(1, 0)` の `None => Term::Integer(0)`）。
- 内容: 処置は「`shift` の `?` は番号が `u32` に収まらないときの `None` だけを返す」として所見 3 の対象外にした。しかし R20.04 の書き換えの後の `Term::shift` は結果の並びから `pop()?` で取り出すので、積み重ねの対応が崩れたときも `None` を返し、桁あふれと区別できない。本番の経路で `Term::shift` を呼ぶのは `ValueEnv::lifted` だけであり（`Ty::shift_values` の呼び出しはテストだけ）、`lifted` は `None` を像の整数の 0 にする。`lifted` は `Ty::bind_values` が篩の述語と関数の引数の束縛を越えるときに使うので、崩れたときの結果は「像を整数の 0 に置き換えた述語」になり、結論の側では受理を広げうる。これは所見 3 で閉じた形と同じ種類である。今の作りでは届かない（T3・T4 で旧版と一致し、旧の再帰の版では桁あふれだけが `None` だった）。`lifted` の桁あふれを整数の 0 にする扱い自体は群 A より前からある。
- 修正案: `Term::shift`・`Pred::shift` を `rebuild_term` と同じ枠の形（`RebuildTerm` の実装として `ShiftRebuild` を足し、葉の `Bound` で `checked_add` に失敗したら止める形）にして、`None` を桁あふれだけに絞る。`rebuild_term` は今は失敗を返せないので、失敗を返す変種（`Result`/`Option` を返す `leaf`）が要る。重ければ、群 B の .07 の前までに処置するか、届かない理由を `shift` のコメントに書き、`lifted` の桁あふれの扱い（整数の 0）を docs/todo に回すかを取りまとめが決める。results.md の「ずれと申し送り」の該当の記述（「番号が `u32` に収まらないときの `None` だけを返す」）は、取り出しの `?` もあることに合わせて直すとよい。
- 確度: 読めば確定する（形と経路）。届かないことは T4 の範囲で試して確かめた。

#### 所見 12（軽）深い述語の `shift`・`bind` の結果を元の述語と比べていない

- 場所: `types::refine::tests::deep_term_is_cloned_compared_hashed_and_dropped_without_recursion` の追加部分。
- 内容: コメントは「項に変数は無いので、結果は元の項と同じ」と書くが、`shift`・`bind` の結果は `check_sorts` が通ることだけを確かめる。深い入力で一部の段を落とす・別の整数の項にするなどの組み直しの誤りは、sort が整数のままなら通る。また項に変数が無いので、深い位置の像の置き換え（`BindRebuild::leaf`）は通らない。再帰に戻す退行は捕まえるので、所見 4 の目的（明示の積み重ねで辿ること）は満たしている。
- 修正案: `assert!(shifted_pred == deep_pred)`・`assert!(bound_pred == deep_pred)` を足す（`==` は明示の積み重ねで比べる）。余裕があれば、最も深い葉を `Bound(0)` にした項で `shift(1, 0)` と `bind` の結果の最深の葉を確かめる。
- 確度: 読めば確定する。

### signatures.md 第21節の点

| # | 閉じてよいか |
|---:|---|
| 2 | **閉じてよい**。所見 1 が閉じた。積の結果の領域を確保の前に語数の分だけ数える粒度が足され、第1.3節の 1 にも合う |
| 3 | **閉じてよい**。所見 2 の行が入り、二つの入口の受理・拒否の一致を表の全行で確かめる |

### 結論

**群 A を閉じてよい**。所見 1〜7 は閉じた。新しい所見は軽の 2 件（所見 11・12）で、どちらも今の作りでは届かない経路かテストの強さの問題であり、群 A を閉じる条件にしない。所見 11 は群 B の .07 の前までに処置するか、docs/todo に回すかを取りまとめが決める。所見 12 は次に `types/refine.rs` のテストに触れる作業で足せばよい。
