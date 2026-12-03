# RV-R20.B 群 B（項の計上・鍵・線形化・否定標準形）の独立レビュー

2026-11-13。レビューア: Opus 5.5 のサブエージェント（依頼文 `RV-R20.B-prompt` による）。対象は作業ディレクトリ `Benitoite-r20`（ブランチ `m014/r20-b-review`、HEAD `97256b4dd`）の `git diff 0067e994f 97256b4dd`（R20.07〜.12）。所見のファイル以外は変えていない。git の書き込みはしていない。

## 確かめた方法

- 読んだもの: `proof/term.rs`・`keys.rs`・`nnf.rs` の本番の部分の全体とテストの主な部分、`types/refine.rs` の `sort_checked`・`check_references`・`Pred::check_sorts`・`ValueEnv`、detail.md 第3節・第4.0節・第4.2節・第8節、units.md の群 B、signatures.md 第0〜2節・第9〜10節・第21節、RV-R20.A と処置の確認、`r20/r20.07`〜`r20.12` の results.md、`r20/r20-a-fix/results.md` の申し送り、設計書 01-12「篩の係数と基本操作の計上」。Lean は `TermStructuralEq`（`termEq`・`predEq`）・`TermSyntax`（`termBind?`・`predBind`・`Pred.open`）・`Conjunction`・`CertificateData`・`CertificateKeys`・`CertificateSyntax`（`keyIndex`・`NNF.toPred`）・`Linearization`・`LinearizationExamples`・`LogicNormalization`・`LogicNormalizationExamples`・`LinearSyntax`・`CertificateKernelExamples`・`AccountingWork`（`cloneElements`）・`ScopeSyntax`（`FieldRef`）。
- 試し（scratchpad の新しいディレクトリ `rvb-copy`。HEAD の `git archive` に、テストの写しのモジュール `proof/rvb.rs` を足した。release でビルド）:
  - T1 `rvb_differential`: 乱数の述語と項 60,000 組で、`pred_eq`・`term_eq` を導出の `==` と、等しい項の `term_hash` の一致、`open` を `Pred::bind`（`images: [Some(t)]`・`shift_rest: 0`）と、`conjuncts`・`of_conjuncts`・`pred_linear_keys` を Lean の定義の再帰の写しと、`KeyTable::lookup` を「最初の `==` の位置」と、`linearize` を Lean の `linearize` の再帰の写し（`i128` の checked で、Lean の `do` と同じく左・右・合成の順に計算）と、`normalize`（二つの表 × 二つの極性）を Lean の `normalize`・`normalizeBound` の写しと、`nnf_to_pred` を Lean の `NNF.toPred`・`linearTerm` の写しと比べた。項は整数の端（`i128::MAX`・`MIN`・`2^100`）、`Add`・`Neg`・`Scale`・`Measure`・列（`None` の位置を含む）・データ（構成子の名前は空・`#1`・`C`）を含み、述語は 14 構成子のうち `DecimalRepresented` 以外を含む。鍵の表は重複を含み、結論の鍵だけの表（前提の鍵が欠ける表）も使った。結果: `test result: ok`。線形化は一致 11,238・`None` 47,728・表現外 1,034、正規化は一致 170,366・`None` 54,063・表現外 15,571 で、食い違いは無かった（表現外は参照の写しも同じ位置で表現外になった）。
  - T2 `rvb_check_sorts_differential`: 乱数の述語 100,000 個で、`proof::term::check_sorts` を `Pred::check_sorts`（最初の誤りの値まで）と比べた。通る 10,014・誤り 89,986 で一致した。
  - T3 `rvb_eq_early_exit_pushes_uncounted`: 先頭の位置だけが違う二つの列で `term_eq` を走らせた（所見 1）。
  - T4（変異）: 同じ写しで `walk_keys` の証明書の `Cases` と反証の `Cases`・`Split` の積む順を入れ替え、証明書の `Leaf` の鍵を落とした。`proof::keys::tests::certificate_keys_match_lean_concatenation_order` を含む `proof::` の全件が `test result: ok. 37 passed; 0 failed; 5 ignored` のまま通った（所見 2）。

## 所見

### 所見 1（中）等号が早く偽を返すとき、位置の並びを数える前に全部積んでおり、その仕事を数えない

- 場所: `crates/benitoite/src/proof/term.rs` の `run_eq`（`ListValue`・`SetValue`・`MapValue`・`DataValue` の腕）と `push_eq_slots`。同じ形が `push_hash_slots`（`term_hash`）、`push_size_slots`（`pred_size`）、`push_reference_slots`（`check_references`）にある。
- 内容: 列の節を訪ねると `Node` を一回数えたあと、n 個の位置の組を数えずに全て待ちへ積む。位置は取り出したときに一つずつ `Node` を数えるので、走査を終える場合は数が合う。しかし等号は最初に違う位置で `Ok(false)` を返し、残りの n−1 個の組は数えないまま捨てる。T3 では n = 5,000,000 で使用数が 3、一回の呼び出しが約 7.5 ms（n = 10 では約 0.65 µs）だった。数えた一操作ごとに、入力の幅に比例する数えない仕事が起きる。signatures.md 第1.3節の 1（各基本操作の直前に数える）と detail.md 第4.0節の 3「計上の省略」に当たる。群 B の中で違う項どうしの `term_eq` を呼ぶのは同じ hash の候補（衝突のときだけ）なので今は目立たないが、群 D・E は事実と結論・原子どうしの照合で `pred_eq` を違う述語に繰り返し呼ぶので、列・対応・データの snapshot を含む原子で「使用数 × 幅」の数えない仕事になる。hash・大きさ・参照の検査は早く返さないので、数えない積みは停止のときの一度だけである。健全性には関わらない（01-12 の `Accepted.sound` は計上が全実作業を覆うことを前提にしない）。
- 修正案: 位置の並びを一つの待ちとして積み、取り出すたびに一組だけ進める（例: `EqTask::Slots { left: &[Option<Term>], right: &[Option<Term>], next: usize }`。`rebuild_term` の `TermFrame::Slots` と同じ考え方）。こうすると数え方（位置一つに `Node` 一回）は変わらず、待ちの大きさも入れ子の深さに比例するだけになる。`push_hash_slots` などの三つも同じ形に揃えるとよい。テストは、`counted_ops_stop_before_work` の操作列か `counted_ops_match_uncounted` に「先頭の位置が違う長い列」の行を足し、使用数が位置の数に依らないことを確かめる（数えない仕事の有無そのものは .43 の照合表の付表で読んで確かめる）。
- 確度: 試して確かめた（T3）。

### 所見 2（中）証明書の鍵の順の表が、二つの子を持つ節と一部の構成子を含まず、順の誤りを捕まえない

- 場所: `crates/benitoite/src/proof/keys.rs` の `tests::certificate_keys_match_lean_concatenation_order`。
- 内容: 表の 3 行（`twice`・`negativeLength`・`replacing`）の木は、証明書の `Refute`・`Substitute`・`Use` と、反証の `Consume`・`Derive`・`Builtin`・`DiscardTodo`・`CloseLinear` だけでできている。`Certificate.extraKeys` と `Refutation.keys` の `l.keys ++ r.keys` の順が効く証明書の `Cases` と反証の `Cases`・`Split`、および証明書の `Leaf`・`Consume`・`Discard`、反証の `DiscardFact`・`CloseAtom` の腕は表を通らない。T4 で `Cases`・`Split` の左右を入れ替え、`Leaf` の鍵を落としても全件が通った。今の実装の順は Lean と同じである（読んで確かめた。右を先に積み左から取り出す。T1 は証明書の鍵を通していない）。順の誤りは、探索と検査器が同じ `certificate_keys` を使う限り処理系の中の健全性を崩さない（線形化の健全性はどの鍵の表でも成り立ち、`keyIndex` はどの一致の位置でもよい）が、Lean の `Certificate.keys` と違う鍵の表になり、R50 の交換で同じ証明書の線形の段が Lean と別の鍵の位置を指す。群 D が鍵の表を前提に線形の導出を確かめるので、群 B のうちに表で固めておくべき契約である。
- 修正案: 表に次の行を足す。期待は Lean の定義（`CertificateData.lean`）から手で書き、行のコメントに Lean の宣言名と比べる入口を書く。(1) 証明書の `Cases(Leaf(p), Leaf(q))` を `Consume` と `Discard` で包んだ木（`p`・`q` の鍵が違い、左が先に並ぶ）。(2) 反証の `Split { left, right }` と `Cases(left, right)` の左右に、鍵の違う `Builtin` の葉を置いた木。(3) `DiscardFact` を挟み `CloseAtom` で閉じる木。(1)〜(3) は `refutation_keys` の行も置く。T4 の変異で落ちることを確かめる。
- 確度: 試して確かめた（T4）。順が今 Lean と同じことは読めば確定する。

### 所見 3（中）作った要素の後始末の予約（signatures.md 第1.3節の 4）と、群 A からの申し送り（`truncate` の破棄の粒度）が決まっていない

- 場所: `proof/term.rs` の `clone_term`・`clone_pred`・`open`、`proof/keys.rs` の `conjuncts`・`linear_keys`（鍵の複製）・`KeyTable::from_keys`、`proof/nnf.rs` の `normalize_bound`（差の項 `a + (−b)` を作って捨てる）・`linear_to_pred`・`nnf_to_pred`・`NnfArena::push`・`truncate`、`nnf.rs` の冒頭の `//!`（4〜6 行）。
- 内容: signatures.md 第1.3節の 4 は「作った要素の後始末は、作るときに `create` で予約する」と定める。群 B の全ての生成は `work(Element)`（`NnfArena::push` は `Node`）だけで `create` を呼ばず、作った項・述語・鍵の列・途中の差の項の破棄はどこにも数えない。`nnf.rs` の冒頭は「節の生成の後始末の予約は、作った側（正規化）の取り消しの記録が持つ」と書くが、`normalize` は予約を作らない（関数の `///` と R20.11 の results.md も「予約を作らない」と書く）ので、冒頭の説明は実装と食い違う。`r20/r20-a-fix/results.md` の申し送り「`truncate` の破棄の粒度（節一つを `Element` 一回で数え、`Literal` の `Pred` の破棄の大きさに依らない）は、群 B の NNF の後始末の予約で決める」は、R20.11・.12 の記録に扱いが無く閉じていない。units.md の R20.07 の手順は「作った節ごとに `Element`」と書くので、担当は単位の文に従っており、計画の二つの文の食い違いである。Lean の例示 `AccountingWork.cloneElements` は要素ごとに `element`・`create body`・`edge` を置くが、01-12 は例示の操作数を規範にしない。健全性には関わらない。
- 修正案: 群 D・E が枝の取り消しを作る前に、取りまとめが次のどちらかに決めて signatures.md 第1.3節と nnf.rs の冒頭を直す。(a) 「判定の手続きの中で作る項・述語・鍵・NNF の節は生成を `Element`（配列の節は `Node`）で数え、個別の予約を持たない。破棄の仕事は生成の数に抑えられる。枝の配列の戻しは探索の取り消しの記録（`RollbackEntry`）と `truncate` が数える」と第1.3節の 4 を改め、`truncate` が `Literal` の述語の大きさを数えない点を .43 の付表に載せる。(b) 第1.3節の 4 のとおり、作った要素ごとに `create(Cleanup::Body)` で予約し、捨てるときに `destroy` する（`Ticket` を項に持たせられないので、関数の終わりに数を合わせて破棄する形になる）。(a) が今の実装と単位の文に合い、作り直しが少ない。
- 確度: 読めば確定する。

### 所見 4（軽）長いテストが通らない深い経路がある

- 場所: `term.rs` の `deep_terms_are_walked_without_recursion`、`keys.rs` の `long_conjunction_is_walked_without_recursion`、`nnf.rs` の `deep_negation_is_normalized_without_recursion`・`wide_linear_fact_is_encoded_without_recursion`。
- 内容: 読むと全ての関数が明示の積み重ねで辿るが、次の経路は深い入力のテストを通らない。`open`・`check_sorts`（`term_sort`）に深い `Add` の項を渡す経路（深い項のテストは `Not` の述語の中の浅い `Eq` だけを開く）、`term_linear_keys`・`pred_linear_keys` の深い `Add` と長い連言、`walk_keys` の長い証明書の鎖（例: 1,000,000 段の `Consume`）、`normalize` の長い `And` の鎖と深い `Add` を持つ比較（深い `Not` のテストの葉は `True` で、`normalize_bound` に届かない）、`nnf_to_pred` の深い `And`。これらを再帰に戻す退行を捕まえない。単位の完了条件の書き方どおりであり、実装の食い違いではない。
- 修正案: 既存の長いテストに行を足す（gc-stress では 10,000）。深い項のテストに `open(Le(deep, 0), t)` と `check_sorts(Le(deep, 0))`、連言のテストに `pred_linear_keys` と、同じ連言を `normalize` してから `nnf_to_pred` で戻す行、鍵のテストに長い `Consume` の鎖の `certificate_keys` を足す。
- 確度: 読めば確定する。

### 所見 5（軽）本番のコメントに計画の語「この単位では」が残る

- 場所: `term.rs` の 14・321・445・883・1272 行（`scope::Target`・`scope::Range` を葉として扱う理由）。
- 内容: AGENTS.md「実装の規約」は作業 ID と保管した計画の節を本番のコードに引かないとし、根拠は設計書の節で示す。「この単位では」は作業の単位を指す語で、.43 で数える入口を足すかを決めた後に意味を失う。
- 修正案: 「`types::scope` に部品から組み直す入口が無いので、値を一つの葉として数え、内部の要素と byte を数えない（計上の外の仕事。設計書 01-12「篩の係数と基本操作の計上」）」の形に直す。
- 確度: 読めば確定する。

### 所見 6（軽）`KeyTable` の導出の trait が、数えない使用を禁じる一覧に無い

- 場所: `keys.rs` の `#[derive(Clone, PartialEq, Eq, Debug, Default)] pub struct KeyTable`、signatures.md 第1.3節の 3。
- 内容: `KeyTable` の導出の `Clone`・`==` は鍵の項を数えずに複製・比較する公開の関数である。第1.3節の 3 の一覧（`WideInt`・`Linear`・`NnfArena` など）に `KeyTable` が無い。今の本番のコードは使っていない。また `Debug` の `HashMap` の表示の順は実行ごとに変わる。
- 修正案: 第1.3節の 3 の一覧に `KeyTable` を足し、.43 の照合表の付表で確かめる。
- 確度: 読めば確定する。

### 所見 7（軽）hash の値が違うことを確かめる行は契約でない

- 場所: `term.rs` の `counted_ops_match_uncounted` の hash の行（異なる項の 3 対で値が違うことを確かめる）。
- 内容: `term_hash` の文書は「衝突してよい」とし、契約は「等しい項は等しい値」だけである。3 対の不等は FNV-1a の今の書き込みの順に結び付いた確認で、hash の関数や書き込みの形を変えると、`lookup` の正しさに関わらずに落ちうる（test-audit の「実装の詳細に結び付いたテスト」）。`hash_collision_is_not_identity` の `assert_ne!` は、模擬の束を作る前提の確認なので、こちらは残してよい。
- 修正案: 3 対の行を外すか、「区分けが働くことの目安で、衝突は許す」と注を書き、失敗したら行を差し替える扱いにする。
- 確度: 読めば確定する。

### 所見 8（情報）Lean との対応で確かめた点（食い違いなし）

- 構造の一致: `term_eq`・`pred_eq` は Lean の `termEq`・`predEq` と同じ構成子・欄の組を比べる（`FieldRef` は Lean と同じく `owner`・`constructor`・`position`・`result` の四つ）。`Scalar`・`ConName`・`Range` の待ちは比べる順を Lean の `&&` に合わせるだけで、結果の真偽は順に依らない。構成子の名前の比較は、`from_text` が正規の `#<n>` だけを宣言された名前にするので、字面の一致と同じになる。`_ => Ok(false)` の二つの腕は判別の後で届かず、偽（等しくない）を返す。鍵の引きでの偽は Lean より狭い側（`keyIndex` はどの一致の位置でも健全）である。群 D 以降で `term_eq` の偽を「違う」ことの証拠に使う箇所を作るなら、その時点で届かない腕の扱いを見直すとよい。T1 で `==` と一致した。
- hash と鍵の表: 等しい項は等しい hash（`ConName` は宣言の番号か字面の byte、`TargetValue` は導出の `Hash` と導出の `==` の組で一致する）なので、同じ hash の候補を位置の昇順に構造の一致で確かめる `lookup` は Lean の `keyIndex`（全体での最初の構造一致）と同じ位置を返す。T1 で確かめた。`hash_collision_is_not_identity` の模擬の束は、64 ビットの衝突を試験で探せない以上、妥当な代わりである（units.md の文の「探して使う」は直されていない）。
- `Pred.open`: 番号 0 を開く項の複製へ、1 以上を一つ下げ、`Local`・`ArgSlot` は変えず、位置の `None` を保つ。開く項の中の番号 0 は置換しない（Lean の `termBind?` は像を二度置換しない）。T1 で `Pred::bind` と一致した。
- 連言と線形の鍵: `conjuncts` は `True` を落とし `And` だけをほどく、`of_conjuncts` は右へ入れ子にし `True` を特別扱いしない、`linearKeys` は `Integer` を除き `Add`・`Neg`・`Scale` の子を並べ、残りは項全体を鍵にする（`Field`・`Measure` の子は鍵にしない）。重複を除かない。T1 で一致した。
- 証明書の鍵: `certificate_keys` は前提・結論・`extraKeys` の順、`Substitute` は `p.open t`・`p.open u`・子の順、反証の `Builtin` は葉の述語の鍵の後に子の順で、Lean と同じ（所見 2 のとおり表は一部の腕だけを通る）。
- 線形化の 20 場合: 4 形と 16 形の分け方、`keyCoefficients` の範囲外の零の列、`checkAffine` の長さの照合が Lean と同じ。T1 で一致した。
- 否定標準形の 28 場合と `normalizeBound`: 極性ごとの上端（`Eq` は負で −1、`Le` の負は左右を入れ替えて −1、`Lt` の負は左右を入れ替えて 0 など）、De Morgan、`Not` の極性の反転、6 原子の `literal` が Lean と同じ。線形化の失敗は `Ok(None)` で、`Truth` に置き換えない。T1 で両方の極性・前提の鍵が欠ける表を含めて一致した。
- `NNF.toPred`・`Linear.toPred`・`linearTerm`: 右へ入れ子の `add (scale c k) …` で、短い方の列で打ち切り末尾を `integer 0` にし、係数 0 も省かない。T1 で一致した。
- 組み直しの取り出しの失敗は、`linearize`・`normalize`・`nnf_to_pred` とも `ProofStop::Malformed`（受理しない側）で、群 A の所見 3 の種類の形は無い。`rebuild_term`・`rebuild_pred` は親の枠が結果を持つ形で、取り出しが無い。`KeyTable::len`・`NnfArena::len` の `unwrap_or(u32::MAX)` は `from_keys`・`push` が長さを確かめるので届かず、届いても受理を広げない。

### 所見 9（情報）取りまとめが受け入れたずれと、規約

- `scope::Target`・`scope::Range` の内部を数えない（第1.3節の 3a）: 健全性には関わらない。数えない仕事は「数えた一操作 × 対象の字面の大きさ」で抑えられ、所見 1 と同じ乗算の形になる。.43 の付表で、所見 1 と合わせて扱うとよい。
- 線形化と `normalizeBound` の途中の `i128` の表現外を `Unknown(CoefficientRepresentation)` にする: Lean より狭い側で、受理を広げない。Lean が `some` を返す入力に加え、左の部分項で表現外になり右の部分項に鍵が無い（Lean は `none`）入力でも Rust は表現外を返す（T1 の参照の写しは同じ順で表現外になったので、Rust の順は Lean の `do` の評価の順と一致する）。.42 の Lean との対応表の「Rust が Lean より狭い点」に、`WideInt` を使うかの判断（.30・.43）とともに載せるとよい。
- `ProofStop::Malformed` を `Malformed(KeyOutOfRange)` に写す `checked_stop`: 拒否の側で、`Stopped(Malformed)` を作らない。
- 規約: 本番の部分に `unwrap`・`expect`・添字・`as` の数値の変換・`panic!`・`todo!()`・`unsafe` は無い。`#[allow]` はテストのモジュールだけにある。英語の文は無い（`proof::text` に足すものは無い）。`_ =>` の腕は `run_eq` の二つだけで、届かず偽を返す。コメントの根拠の節（01-12「篩を含むコア計算の形式化」「閉じた述語の評価と捕捉」「篩の係数と基本操作の計上」、02-01「関数の呼び出しと処理系のスタック」、07-03「長い対象と方針の自己検査」）は設計書にある。
- 深い入力: 群 B の全ての関数は明示の積み重ねで辿る（読んで確かめた）。長いテストの不足は所見 4。広い線形式を `normalize` へ戻すと、鍵ごとに長さ n の係数の列を作るので仕事と記憶が n² になるが、係数ごとに `Element` を数えるので上限で抑えられる（Lean の密な表現の帰結）。

## 全体の結論

**条件付き可**。群 B の関数は、試した範囲（T1・T2）で Lean の `termEq`・`predEq`・`Pred.open`・`conjuncts`・`ofConjuncts`・`linearKeys`・`keyIndex`・`linearize`・`normalize`・`NNF.toPred` と同じ結果になり、Lean より多くを受理する入口（鍵の取り違え、線形化の失敗を真にする、極性の取り違え、取り出しの失敗を受理の値で埋める）は見つからなかった。条件は次の三つである。

1. 所見 1 を直す（等号の早い偽で数えない位置の積み）。群 D・E が `pred_eq` を違う述語に繰り返し呼ぶ前に要る。
2. 所見 2 の行を足す（証明書の `Cases`・`Leaf`・`Consume`・`Discard`、反証の `Cases`・`Split`・`DiscardFact`・`CloseAtom`）。T4 の変異で落ちることを確かめる。
3. 所見 3 を計画で決め、signatures.md 第1.3節の 4 と `nnf.rs` の冒頭を直す（群 A からの `truncate` の申し送りも閉じる）。

所見 4〜7 は群 D の前までに処置すればよい。

## signatures.md 第21節の #8（項の hash の計上の粒度）

**閉じてよい**。粒度は、項の節と位置ごとに `Node` 一回、文字列・バイト列・字面の構成子の名前の byte ごとに `ReadByte` 一回で、固定幅の欄（整数・文字・浮動小数点数の bits・十進の仮数と桁数・`FieldRef`・`Measure`・宣言の構成子の番号）は O(1) として数えない。01-12 の「byte の読取りは一 byte、構造は一節点」に合う。等しい項は等しい値を返し（T1）、値は鍵の表の区分けだけに使い外へ出さない。残る点は二つで、#8 を閉じる記録に書くとよい。(1) `scope::Target` の内部は第1.3節の 3a のとおり数えず、.43 の付表に残す。(2) 長さを `Hasher::write_usize` で書くので値はホストの `usize` の幅に依る。値を外へ出さない限り問題にならないので、R50 の交換で hash の値を書き出さないことを .43 か R50 の詳細化に書く。

## 処置の確認（2026-11-13）

レビューア: Opus 5.5 のサブエージェント（依頼文 `RV-R20.B-confirm-prompt` による）。対象は作業ディレクトリ `Benitoite-r20`（ブランチ `m014/r20-b-fix`、HEAD `efb8b7723`）の `git diff 359de9325 efb8b7723`。この節を足した以外にファイルは変えていない。git の書き込みはしていない。

### 確かめた方法

- 読んだもの: 処置の差分の全体（`term.rs`・`keys.rs`・`nnf.rs`）、`r20/r20-b-fix/results.md`、処置の依頼文、取りまとめの検査の記録、signatures.md 第1.3節（`359de9325` で足した 3 の `KeyTable` と 4 の決定）、detail.md 第4.0節、設計書 01-12「篩の係数と基本操作の計上」、Lean の `CertificateData.lean`（`Refutation.keys`・`Certificate.extraKeys`・`Certificate.keys`）。
- 試し（scratchpad の新しいディレクトリ。`efb8b7723` の `git archive` に、処置の前の `term.rs`（`359de9325`、テストのモジュールを除く）を `proof::term_old` として足し、テストの写しのモジュールを足した。release でビルドした。試しの後に写しを消した）:
  - C1（処置の前後の比較）: 乱数の項と述語 40,000 組で、`term_eq`・`term_hash`（両方の項）・`pred_eq`・`pred_size`・`check_sorts`（三つの文脈）を処置の前後で走らせ、結果・`StepUsage`・`ActionLog` の操作の列を比べた。上限は半分を `u64::MAX`、半分を 0〜39 の乱数にした（上限で止まった実行は 5,145 回）。項は位置の `None`・長さの違う対応・`ConName` の空・`#1`・`C`・`Add`・`Neg`・`Scale`・`Measure`・`Field`・局所の変数を含む。上限が無いときは、`term_eq`・`pred_eq` を導出の `==`（Lean の `termEq`・`predEq` の写しとして前回の T1 で一致を確かめたもの）と、`check_sorts` を `Pred::check_sorts` と比べ、等しい項の hash の一致も確かめた。結果: 全て一致した（`term_eq` 真 11,170・偽 8,931、`pred_eq` 真 12,782・偽 7,319、sort の検査 通る 17,611・誤り 42,692）。
  - C2（所見 1 の再試し）: 先頭の位置だけが違う長さ 5,000,000 の列の `term_eq` は、処置の後が使用数 3・約 4.7 µs、処置の前が使用数 3・約 12.6 ms だった。
  - C3（所見 2 の変異）: `walk_keys` に一つずつ変異を入れ、`proof::keys::tests::certificate_keys_match_lean_concatenation_order` を走らせた。証明書の `Cases` の左右の入れ替え・反証の `Cases` だけの入れ替え・反証の `Split` だけの入れ替え・証明書の `Leaf` の鍵の落とし・証明書の `Discard` の子を辿らない形は、全て失敗した。反証の `DiscardFact` の子を辿らない形は通った（所見 11）。元に戻すと通った。

### 所見ごとの判定

- **所見 1（中）: 閉じた。** 四つの待ちは位置の並びを一つの `Slots { …, next }` として積み、取り出すたびに続きを先に積んでから位置の中の項を積むので、位置の中の項を続きより先に済ませ、訪ねる順は処置の前と同じである。早い偽の後に数えない位置の組は残らない（C2）。数え方と結果は処置の前と同じである（C1。上限で止まる接頭辞の操作の列まで一致した）。届かない腕は、等号が `Ok(false)`、hash と大きさが `Malformed`、参照の検査が `SortError::NoSort` で、いずれも受理を広げない側である。ただし参照の検査には、位置の `None` を数えずに辿る仕事が残る（所見 10）。足した試験の行は、処置の前の形でも通る（所見 12）。
- **所見 2（中）: 閉じた（一つの行を除く）。** 足した 4 行の期待は Lean の定義と合う。`Certificate.extraKeys` の `discard`・`consume`・`cases`・`leaf` から `[v0, v1, v2, v3]`、`refute` と `Refutation.keys` の `cases`・`split`・`builtin`・`closeLinear` から `[v0, v1, v2, v3]`、`builtin`・`discardFact`・`closeAtom` から `[v0, v1]` になる。`refutation_keys` の行も、根の番号を含めて正しい。証明書の (1) の木に反証の行を置かない理由（証明書だけの木）は妥当である。C3 で `Cases`・`Split` の左右の入れ替えと `Leaf` の鍵の落としは捕まえた。`DiscardFact` の行は、子が鍵を持たない `CloseAtom` なので、`DiscardFact` の子を辿らない退行を捕まえない（所見 11）。レビューの修正案 (3) の書き方が弱かったことによる。
- **所見 3（中）: 閉じた。** `nnf.rs` の冒頭は「NNF の節（配列の節）の生成は `Operation::Node` で数え、個別の後始末の予約を持たない。破棄は `truncate` が戻す節ごとに `Operation::Element`」と書き、signatures.md 第1.3節の 4 の決定（項・述語・鍵は `Element`、配列の節は `Node`、個別の予約なし、枝の戻しは `RollbackEntry` と `truncate`）と合う。`NnfArena::push` の `///` も合わせてある。決定は健全性を損なわない（01-12 の `Accepted.sound` は計上を前提にしない）。01-12「篩の係数と基本操作の計上」は、`create` の意味（生成と後始末の予約を一度に行う）を定めるが、どの生成に `create` を使うかは定めず、`AccountingWork` の操作数を例示とし規範にしない。そのため、決定は同節の規範の範囲にある。破棄の仕事は生成の数に抑えられ、数えない部分（`truncate` の `Literal` の述語の大きさ）は .43 の付表に載せると書いてある。群 A からの `truncate` の粒度の申し送りも、この決定で閉じる。ただし冒頭の根拠の書き方が計画の文書を引く（所見 13）。
- **所見 4（軽）: 閉じた。** 足した行はどれも深い入力を通る。`open(Le(深い Add, 0))` は `rebuild_pred` の項の写しを、`check_sorts(Le(深い Add, 0))` は `term_sort` の `Add` の待ちを、長い連言の `pred_linear_keys`・`normalize`・`nnf_to_pred` はそれぞれの `And` の連なりの待ちを、長い `Consume` の鎖の `certificate_keys` は `walk_keys` の待ちを通る。nnf の深い `Add` の比較は `normalize_bound` と線形化の待ちを通る。どれも上限 `u64::MAX` で、使用数が深さ以上であることと結果の形（`And` の段数など）を確かめるので、入口で止まった実行を成功としない。取りまとめの記録で、既定と gc-stress の両方で 4 件が通った。残りとして、深い `Add` の `term_linear_keys` を直接通る行は無い（レビューの内容に挙げ、修正案には入れなかった経路）。群 D の線形の段の試験で通すとよい。
- **所見 5（軽）: 閉じた。** 本番のコメントの「この単位では」は 5 箇所とも内容の説明と 01-12 の節に直った。テストの補助の 1 箇所（`nnf.rs` の `key_table`）は本番ではない。
- **所見 6（軽）: 閉じた。** signatures.md 第1.3節の 3 に `KeyTable` が入った（`359de9325`）。.43 の付表への申し送りは results.md にある。
- **所見 7（軽）: 閉じた。** 3 対の不等の行を外し、契約を「等しい項は等しい値」とコメントに書いた。`hash_collision_is_not_identity` の前提の確認は残っている。この削除はレビューが求めたもので、detail.md 第4.0節の 3 の「テストを弱める」には当たらない。

### 弱める形と規約

- 第4.0節の 3: 検査を失敗させない書き換え、結果の格上げ、計上の省略の追加、独立の上限、テストの期待の書き換えは無い。既存の表の行と期待は変わっていない（所見 7 の削除を除く）。
- 規約: 本番の差分に `unwrap`・`expect`・添字・`as` の数値の変換・`panic!`・`#[allow]`・`unsafe`・`todo!()` は無い。位置は `slots.get(next)` で引き、`next` は `saturating_add` で進める。足した `unwrap`・`expect`・`panic!` は全てテストのモジュールの中である。`.clone()` などの grep は 8 行で、results.md の「7 行」は数え違い（列挙は 8 行あり、全てテストの中）。英語の文は増えていない。

### 新しい所見

#### 所見 10（中）参照の検査が位置の `None` を数えずに辿る

- 場所: `term.rs` の `check_references` の `ReferenceTask::Slots` の腕（処置の前は `push_reference_slots` の `flatten`）。
- 内容: 参照の検査は `Some` の項を取り出したときだけ `Node` を数え、`None` の位置は数えずに飛ばす。`term_eq`・`term_hash`・`pred_size` は位置一つに `Node` 一回を数えるので、この腕だけが「位置一つに `Node` 一回」に揃っていない。試しでは、`None` だけの長さ 5,000,000 の列を両辺に持つ `Eq` の `check_sorts` が、使用数 3・約 8.2 ms だった（同じ述語の `pred_size` は使用数 10,000,003）。数えた一操作ごとに入力の幅に比例する数えない仕事が起きる、所見 1 と同じ形である。signatures.md 第1.3節の 1 と detail.md 第4.0節の 3「計上の省略」に当たる。処置の前も同じだった（今回の処置が足した形ではない。前回のレビューは「早く返さない」と書いて見落とした）。群 D 以降で証明書の節ごとに `check_sorts` を呼ぶと、「呼び出しの数 × 幅」になる。健全性には関わらない。
- 修正案: `ReferenceTask::Slots` を取り出すたびに `Node` を一回数える（`pred_size` と同じ）。sort の検査の使用数が変わるので、`counted_ops_match_uncounted`・`counted_ops_stop_before_work` の期待を確かめ直し、`None` だけの長い列の `check_sorts` の使用数が位置の数以上になる行を足す。
- 確度: 試して確かめた。

#### 所見 11（軽）`DiscardFact` の行が、`DiscardFact` の子を辿らない退行を捕まえない

- 場所: `keys.rs` の `discard_fact_tree` と、それを使う二つの行（`discard_fact_is_transparent`・`refutation_discard_fact_then_close_atom`）。
- 内容: `DiscardFact` の子は `CloseAtom` で鍵を持たないので、`DiscardFact` が子を辿らなくても鍵は `[v0, v1]` のままである。C3 でその変異を入れても表のテストは通った。results.md の test-audit の (2) は「`DiscardFact` の子を辿らない」退行で失敗すると書くが、実際には失敗しない。
- 修正案: `DiscardFact` と `CloseAtom` の間に、鍵の違う `Builtin` の葉（例: `le(v2, v3)`）を挟む。期待は Lean の `builtin`・`discardFact`・`builtin`・`closeAtom` から `[v0, v1, v2, v3]`。変異で落ちることを確かめ、results.md の (2) を直す。
- 確度: 試して確かめた。

#### 所見 12（軽）所見 1 の試験の行は、処置の前の形でも通る

- 場所: `term.rs` の `counted_ops_match_uncounted` に足した長い列の行と、results.md の test-audit の (2)。
- 内容: 処置の前も後も使用数は 3 である（C2）。処置は数えない仕事を除くもので、使用数は変えないからである。results.md の (2) の「全部積む形に戻すと使用数が位置の数に比例し `usage.used <= 3` が失敗する」は誤りである。この行が捕まえるのは、位置を先にまとめて数える形への退行である。数えない積みの有無は、前回の修正案のとおり、.43 の照合表の付表で読んで確かめるしかない。
- 修正案: 行は残し、results.md の (2) とコメントを「位置を先に数える形への退行を捕まえる。数えない積みの有無は .43 の付表で読んで確かめる」に直す。
- 確度: 試して確かめた。

#### 所見 13（軽）本番のコメントが計画の文書の節を引く

- 場所: `nnf.rs` の冒頭の `//!`（6 行）と `NnfArena::push` の `///`（78 行）の「（signatures.md 第1.3節の 4）」。
- 内容: signatures.md は改造のディレクトリの計画の文書で、改造の後に `docs/archive/` へ移る。AGENTS.md「実装の規約」と detail.md 第4.0節の 5 は、保管した計画の節を本番のコードに引かず、根拠を今の設計書の節で示すとする。所見 5 と同じ種類の点である。
- 修正案: 「（設計書 01-12「篩の係数と基本操作の計上」。`AccountingWork` の操作数は例示で、どの生成に `create` を使うかは定めない）」の形に直す。決定を設計書に書く必要があるかは、改造の終わりの設計書の反映で決める。
- 確度: 読めば確定する。

#### 所見 14（情報）記録の食い違い

- 依頼文は、取りまとめの検査の記録が長いテスト・work・stack_probe・反例の台本 87 件を含むと書くが、記録（12 行）にあるのは `proof::` の 35 件、長いテスト 4 件の既定と gc-stress、work の lib 1,579 件と `selected checks passed`（外側 100.90 秒）だけで、stack_probe と反例の台本の行は無い。results.md の「取りまとめの検査」の節も、この二つを書いていない。群 B の処置は `proof` の外を変えないので結論には影響しない。実施したならその行を記録へ足し、実施していないなら依頼文の記述を直すとよい。

### 結論

**処置が要る（小さい）**。所見 1〜7 は閉じた（所見 2 は `DiscardFact` の行を除く）。処置の前後で結果と計上の操作の列が一致し、新しい弱める形と規約の違反は無い。群 B を閉じる前に、次を処置する。

1. 所見 10（中）: `check_references` が位置ごとに `Node` を数える。期待の見直しと `None` だけの長い列の行を足す。
2. 所見 11（軽）: `DiscardFact` の下に鍵を持つ葉を置き、変異で落ちることを確かめる。
3. 所見 12・13（軽）: results.md の test-audit の答えと、`nnf.rs` の根拠の書き方を直す。

所見 10 は所見 1 と同じ理由で群 D の前に要る。所見 11〜13 は所見 10 と同じ作業で済ませればよい。処置の確認は、所見 10 の期待の変化と、所見 11 の変異の結果を見れば足りる。
