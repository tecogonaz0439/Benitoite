# RV-R20.D 群 D（検査器）の独立レビュー

2026-11-13。レビューア: Opus 5.5 のサブエージェント（依頼文 `RV-R20.D-prompt` による）。対象は作業ディレクトリ `Benitoite-r20`（ブランチ `m014/r20-d-review`、HEAD `b39c72d52`）の `git diff d5e7ec983 b39c72d52`（R20.20〜.24）。所見のファイル以外は変えていない。git の書き込みはしていない。

## 確かめた方法

- 読んだもの: `proof/kernel/` の `mod.rs`・`branch.rs`・`refute.rs`・`eq.rs`・`certificate.rs` の本番の部分の全体と主なテスト。群 A〜C の部品のうち検査器が呼ぶもの（`keys.rs` の `conjuncts`・`of_conjuncts`・`KeyTable`・`refutation_keys`・`certificate_keys`、`certificate.rs` の `push_*`・`set_root`・`from_parts`、`builtin/mod.rs` の `check_raw`、`nnf.rs` の署名、`types/refine.rs` の `Term`・`Pred`・`TermVar`・`FieldRef`・`Sort`・`Measure`）。detail.md 第3節・第4.0節・第4.2節・第6節・第8節、units.md の群 D、signatures.md 第1.3節・第4節・第7節・第12節・第14.4節・第21節、checker-cases.md、RV-R20.A〜C、`r20/r20.20`〜`r20.24` の results.md。Lean は `RefutationSyntax`（`CertificateKernel.refute` と 9 規則）・`CertificateKernel`（`Certificate.check`・`CertificateKernel.check`）・`CertificateSyntax`（`keyIndex`・`NNF.toPred`）・`CertificateData`（`Refutation.keys`・`Certificate.keys`）・`EqProofSyntax`（`EqProof.checkRaw`）・`EqCertificate`（`RewritePosition`・`IntegerRewritePosition`）・`TermSyntax`（`VarsIn`・`Pred.open`）・`Conjunction`・`LinearCombination`（`LinearStep.check`）・`BuiltinLogic`（`PreparedLeaf.checkRaw`）・`CoefficientModel`・`ProofContract`・`Surface/CheckSubtyping`（`LogicCertificate.result`）・`CertificateKernelExamples`・`LogicKernelExamples`・`ProofReplayExamples`。設計書 01-12 の `Refutation` の段落。
- 試し（scratchpad の新しいディレクトリ `r20d-review`。作業ディレクトリを `target/`・`.git`・`formal/` の Lean のソース・`tools/` を除いて写し、写しの中に別の `target/` を作ってビルドした。作業ディレクトリの `target/` は使っていない。終了後に写しとその生成物を消した）:
  - T1 `diff`: Lean の定義を再帰のまま写した参照の検査器（`Certificate.check` の 7 場合、`CertificateKernel.refute` の 9 規則を `List` の値の todo・facts で、`Refutation.keys`、`EqProof.checkRaw`、`RewritePosition`・`IntegerRewritePosition`・`VarsIn`、builtin の葉は `facts.map (NNF.toPred keys)` を全て写してから `checkRaw` に渡す）をテスト側に書いた。群 A〜C の部品（`normalize`・`check_linear_step`・`check_raw`・`conjuncts`・`of_conjuncts`・`pred_linear_keys`・`KeyTable`・`key_coefficients`・`nnf_to_pred`・`pred_eq`・`term_eq`）は共有し、群 D の論理だけを独立に写した。乱数の生成器は、前提と結論を作り、検査器と同じ手順で鍵と開始の NNF を作って状態を追いながら証明書を作る（Consume・Cases・Discard・Use・Substitute の Hyp と Symm と Refl・Leaf・Refute、反証は Consume・Cases・Fourier–Motzkin の Combine・Round・Split・DiscardFact・DiscardTodo・Builtin・CloseLinear・CloseAtom）。半数の証明書には一点の変異（番号の ±1、左右の入れ替え、mode の反転、cut・乗数・上端の ±1、規則の差し替え、葉の参照の追加）を入れた。各件で `check_certificate_list` と参照の `Certificate.check`、`check_certificate` と参照の `Certificate.check (conjuncts (ofConjuncts Φ))` を比べ、さらに使用数より小さい乱数の上限で `check_certificate_list` を走らせ、結果が `Stopped(StepsExhausted)` か上限なしの結果と同じであること、上限なしで受理する証明書を小さい上限で受理しないことを確かめた。生成器の第 1 版で 4 種 × 20 万件、入れ子の文脈を狙う形（前提に `x = y`、結論に `y`、`Discard` と範囲外の `Hyp` を増やした）の第 2 版で 4 種 × 20 万件、計 160 万件。受理は 1 種あたり第 1 版で約 3.0 万件、第 2 版で約 3.8 万件（変異の後も受理するものを含む）。結果: 食い違い 0 件、`Stopped(Malformed)` 0 件、上限の性質の違反 0 件。
  - T2 `mutation`: 検査器の本体に、受理を広げるか Lean と違える変異 56 個を一つずつ入れ、`cargo test -p benitoite --lib proof::kernel`（12 件。長いテストを除く）と T1 の 2 万件を走らせた（`build.warnings` を許してビルドした）。内訳は反証 17（右の枝を調べない・事実の戻し・`closeLinear`・`closeAtom`・`discardFact`・葉・極性・`discardTodo`・切断・`derive`・鍵の範囲・連言の順）、入口 22（`use`・`leaf`・`substitute` の 4 条件と子の結論・`consume`・`cases`・`discard`・`refute` の鍵と極性と否定・二つの入口の分解・入れ子の節が読む前提と結論）、等号 17（`neg`・`scale`・`hyp`・`field`・`measure` の条件、子の mode、書き換えの位置の各腕、`trans`・`symm`・`add`）。`proof::kernel` のテストは 51 個を捕まえ、5 個（所見 1・2）は全件が通った。
  - T3 `rows`: 所見 1・2 の 4 行を書き、今の実装で拒否、対応する変異で受理になることを確かめた。
  - T4 `deep`: 証明書の `Discard` の 1,000,000 段の鎖（前提 1,000,001 個）と、等号の証拠の `Symm` の 1,000,000 段の鎖を、上限 `u64::MAX` で検査した。どちらも受理し、使用数は 2,000,006 と 1,000,014（節の数以上）。反証の深い鎖は既存の長いテストが受け持つ。

## 所見

### 所見 1（中）入れ子の節が「その位置の」前提の列と結論を読むことを、テストが固定していない

- 場所: `crates/benitoite/src/proof/kernel/certificate.rs` の `check_certificate_list` の `Leaf` の閉包（328 行の `chain.get(task.premises, …)`）、`Substitute`（360 行の `chain.to_vec(task.premises, …)`）、`Refute`（431 行の `chain.rebuild(task.premises, …)`、440 行の `clone_pred(current_goal, …)`）。テストは `proof::kernel::tests` の三つの表と `refute`・`eq` の表。
- 内容: Lean の `Certificate.check` は `consume`・`cases`・`discard` の後の `Φ` と、`substitute` の後の結論 `p.open t` を子へ渡し、`.leaf` の `checkRaw Φ`、`.substitute` の `eq.checkRaw Φ`、`.refute` の `ofConjuncts (Φ.flatMap conjuncts)` と `not goal` はその位置の値を読む。今の実装はこのとおりで、T1 の 160 万件でも食い違いは無い。しかし、それぞれを入口の前提の列（`head`）・入口の結論（`goal`）へ置き換える 4 つの変異が、`proof::kernel` の 12 件を全て通った。うち 3 つは Lean より多くを受理する。T3 の行（`x`・`y` は Integer の局所の変数、`□` は `Bound(0)`）:
  - (a) 葉の参照: 入口 `list`、前提 `[member(pa, ⊤), 0 ≤ 1]`・結論 `member(pa, ⊤)`、証明書 `Discard(Leaf { predicate: member(pa, ⊤), lemma: SameObservation, arguments: [pa, pa], references: [0] })`。Lean は捨てた後の `Φ[0] = (0 ≤ 1)` を読んで偽。今の実装は拒否（`M(LeafRejected)`）。参照が入口の列を読む変異は受理する。
  - (b) 等号の `hyp`: 入口 `list`、前提 `[x = y, 0 ≤ 1, 0 ≤ x]`・結論 `0 ≤ y`、証明書 `Discard(Substitute { 0 ≤ □, x, y, Hyp(0), Use(1), Integer })`。Lean は `Φ[0] = (0 ≤ 1)` で偽。今の実装は拒否（`M(EqProofRejected)`）。`hyp` が入口の列を読む変異は受理する。
  - (c) 入れ子の反証の前提: 入口 `list`、前提 `[0 ≤ −1, x ≤ 0]`・結論 `false`、証明書 `Discard(Refute(Consume(Consume(Consume(CloseLinear(0))))))`。Lean は `x ≤ 0` だけを組み直して偽。今の実装は拒否（`M(NotContradiction)`）。入口の前提を組み直す変異は受理する。
  - (d) 入れ子の反証の結論（入口の結論を否定する変異）は T1 の第 2 版が捕まえた（`Substitute` の子の `Refute` で、子の結論 `p.open t` と入口の結論 `p.open u` の否定で鍵と事実が変わる形）。
  変異 (a)〜(c) が受理を広げても、入口の前提は文脈で真なので意味の上では偽を導かないが、受理の集合が Lean と違い、群 D の完了条件「二つの入口が Lean と同じ受理・拒否」をテストが守らない。重点 5（外すと受理が広がる条件ごとに落ちるか）に当たる。
- 修正案: 上の (a)〜(c) と、(d) の形の受理の行（子の `Refute` が `p.open t` の否定で閉じる）を表の行にする。checker-cases.md は正の表なので、行を足すのは取りまとめと設計者の了承を得てから行う。了承を待つ間は `entries_match_lean_replay_rows` の表の外の対照として置いてもよい。
- 確度: 試して確かめた（T2・T3）。

### 所見 2（中）置換の行の `x` が穴そのもの（`Bound(0)`）で、子の結論を開かない変異（Lean より多くを受理する）を捕まえない

- 場所: `crates/benitoite/src/proof/kernel/mod.rs` の `tests` の `fn var(index)`（37 行。`Term::Var(TermVar::Bound(index))`）と、それを `x = var(0)`・`y = var(1)` として使う `rejects_malformed_certificates` の行 14〜50 と `entries_match_lean_replay_rows` の `le_substitute`・`list_substitute`・`child_substitute`（384〜410 行）。本番は `certificate.rs` の 368 行（`let opened_left = open_pred(predicate, left, …)`）。
- 内容: checker-cases.md の記法は `x`・`y` を局所の変数（`TermVar::Local`）、`□` を `Bound(0)` と分ける。テストは `x` を `Bound(0)` にしているので、置換の行（46〜50 と入口の表の置換の行）の `left` は穴そのもので、子の結論 `p.open x` は `p` と同じ形になる。そのため、子の結論を `p.open t` でなく `p` のまま渡す変異が 12 件を全て通った。この変異は Lean より多くを受理する: 入口 `list`、前提 `[0 ≤ □, x = y]`・結論 `0 ≤ y`、証明書 `Substitute { 0 ≤ □, x, y, Hyp(1), Use(0), Integer }` を、今の実装（`M(UsePredicateMismatch)`）と Lean は拒否し（子の結論 `0 ≤ x` が `Φ[0]` と違う）、変異は受理する（T3）。Lean の `CertificateKernelExamples.replacing` も `.var 0` を左に置くので、Lean の例を写した行は同じ盲点を引き継いでいる。T1 は前提に `Bound(0)` を置かないので、変異を狭い側（`M(GoalMismatch)`）でだけ捕まえた。
- 修正案: (1) テストの `x`・`y` を表の記法どおり局所の変数（`Term::Var(TermVar::Local(BindingId(..)))`）にする。表の期待は変わらない（行 46〜50 の受理・拒否は左の項が穴でなくても同じ）。表を変えないので了承は要らない。(2) 上の行（前提に穴を含む述語がある置換）を表の行か表の外の対照として足す（表に足すなら所見 1 と同じく了承を得る）。
- 確度: 試して確かめた（T2・T3）。

### 所見 3（軽）行 54 の停止は `cut+1` の途中のあふれから来ており、表の出どころの欄と合わない

- 場所: `crates/benitoite/src/proof/kernel/refute.rs` の `split_right`（469 行。489 行の `binary(Binary::Add, cut, 1, …)` の後に `neg`）、checker-cases.md の行 54 の「Lean の出どころ」の欄。
- 内容: R20.24 で取りまとめが下した判断（Lean の `split` は `left … && right …` で、左の枝が閉じてから右の事実を作るので、実装の順を変えずに表の入力を左が閉じる形へ直す）は、受理の集合について正しい。左が閉じない旧の入力で Rust が `M(NotContradiction)`、Lean が偽になるのは一致している。ただし、新しい入力で Rust が止まる理由は `cut + 1 = 2^127` の途中の値であり、右の事実に保存する値 `−(cut+1) = i128::MIN` は保存幅に収まる。表が出どころに挙げる `CoefficientModel.save`・`storeCoefficient` は保存する値だけを確かめるので、この値を受ける。停止を支えるのは、右の事実を `CoefficientModel.binary .add cut 1` と `neg` の二段で計算するという実装の選び方である。その結果、この入力で Lean の raw の検査は偽（拒否）、Rust は `Unknown(CoefficientRepresentation)` になる。どちらも受理しないので健全性には関わらない。
- 修正案: 次のどちらかにする。(a) 行 54 の出どころを「`CoefficientModel.binary .add`（途中の `cut+1` の保存）と `neg`」に直し、.42 の対応表の「Rust が Lean より狭い点」に「`cut = i128::MAX` の `split` は、保存する値が収まっても `Unknown(CoefficientRepresentation)`」と書く。(b) `−(cut+1)` を `!cut`（2 の補数のビット反転。全ての `i128` で正確）で一語の演算として計算し、`split` があふれないようにする。(b) は行 54 の期待を `M(NotContradiction)` に変えるので、表の変更として了承が要り、`CoefficientRepresentation` に届く行を別の規則（`derive` の和のあふれ）で作り直す。(a) が変更が小さい。
- 確度: 読めば確定する（`CoefficientModel.save`・`binary` の定義と `split_right` を照らした）。

### 所見 4（軽）本番のコメントが計画の文書と番号を根拠に引く

- 場所: `certificate.rs` の 9 行（`J-R20-8`・「R20 の対象外」）、20 行と 46 行（`signatures.md 第7節`）、`refute.rs` の 14 行（`O018`）と 45 行（`signatures.md 第7節`）。
- 内容: AGENTS.md「コメントと名前」と detail.md 第4.0節の 5 は、根拠を今の設計書の節で示し、計画の節と作業の番号を本番のコードに残さないと定める。改造を終えると計画は `docs/archive/` へ移り、コメントは保管した計画を指す。群 B の所見 5・13 と同じ形である。
- 修正案: `Stopped(Malformed)` を作らない理由は 01-12「篩の係数と基本操作の計上」（停止の理由の区別）へ、raw の検査だけを行う理由は 01-12「篩を含む表層の検査と受理」へ、枝の状態を複製しない理由は 02-01 か 01-12 の該当の節へ直す。`O018` を引くテストのコメント（`refute.rs` の 1314 行）はテストなので残してよい。
- 確度: 読めば確定する。

### 所見 5（軽）`substitute` の節ごとに、その位置の前提の列を全て写す

- 場所: `certificate.rs` の `Premises::to_vec`（172 行）と 360 行の呼び出し。
- 内容: `check_eq` が前提をスライスで受ける（signatures.md 第12.2節）ので、`substitute` の節ごとに前提の列の全ての述語を `clone_pred` で写す。写しは数えられているので計上の規則には反しないが、置換が k 段続く証明書の使用数は k × |Φ| × 述語の大きさで増え、`hyp` を一つも使わない証拠（`refl` だけなど）でも同じだけ使う。Lean の `Φ` は共有の列である。受理には関わらない。
- 修正案: 署名を変えるなら `check_eq` が前提を読む関数（`Premises` を引く閉包。builtin の `FactReader` と同じ形）を受け取る形にし、参照された `hyp` の番号だけを引く。署名を変えないなら、等号の部分木に `Hyp` があるときだけ写す（部分木の走査は節ごとに数える）。どちらも .43 の照合表の判断でよい。
- 確度: 読めば確定する。

### 所見 6（情報）Lean より多くを受理しないことの確認（食い違いなし）

- 二つの入口: `check_certificate_list` は `Certificate.check` の 7 場合を明示の積み重ねで辿り、前提の列を先頭への追加が O(1) の鎖（尾の共有）で持つ。`use` は `Φ[i]?` と `predEq`、`leaf` は結論の一致の後に `checkRaw`、`substitute` は `predEq goal (p.open u)`・`checkRaw Φ mode t u`・`rewritePosition p mode`・子の結論 `p.open t` の順、`consume`・`cases` は `p::q::rest`・`p::rest`／`q::rest`、`discard` は空を拒否、`refute` はその位置の前提を `ofConjuncts (Φ.flatMap conjuncts)` に組み直し、鍵を「前提の鍵 ++ 結論の鍵 ++ その反証の部分木の `Refutation.keys`」（重複を残す）で作り、`and premise (not goal)` を `false` の旗で正規化する。`check_certificate` は `Φ.flatMap conjuncts` を渡し、`Pred.conjuncts (Pred.ofConjuncts ps) = ps.flatMap Pred.conjuncts` が `ofConjuncts` の定義の帰納で成り立つので、`CertificateKernel.check (ofConjuncts Φ)` と同じである（T1 は組み直してから分ける形と比べた）。根の無い木は `MissingRoot`。木は `from_parts`・`set_root` を経ないと根を持てず、根を決めた後の `push_*` は断られる。
- 反証の 9 規則: 枝の状態は todo と facts の一本の配列と取り消しの記録で、二つの子を持つ規則（`cases`・`split`）は左へ入る前の印を続きに積み、左の枝が閉じたら印へ戻し、NNF の配列を印の長さへ切り詰めてから右の枝を準備する。印へ戻すと左の枝で足した事実と todo は全て消え（行 20 と T2 の変異 M3 で確かめた）、切り詰めた節を指す番号は残らない（印の時点の todo・facts と、続きが持つ右の選言肢は印より前の節）。続きは LIFO で、再帰の深さ優先の順と同じ。`consume` の `falsity` は todo に残したまま閉じ、子を読まない（Lean と同じ）。`discardFact` は隣との交換で末尾へ移してから取り出すので、残りの順は `eraseIdx` と同じ。`split` は鍵の範囲を確かめ、左に `keyCoefficients n key ≤ cut`、左が閉じた後に右に `−keyCoefficients ≤ −(cut+1)` を足す（所見 3）。`closeLinear` は全係数 0 と `bound < 0`、`closeAtom` は正と負の literal と `predEq`。`builtin` は `checkRaw` に `facts` の i 番目の `nnf_to_pred` だけを写す閉包を渡し、範囲外は `Ok(None)`、受理の後に葉の述語を `false` の旗で正規化して todo の先頭へ足す。
- 等号の証拠と位置: `check_eq` は 9 構成子を明示の積み重ねで辿り、`neg`・`scale`・`hyp` は integer の mode だけ、`scale` は両辺の係数との一致、`hyp` は `Pred::Eq` だけ、`field`・`measure` は参照・種類の一致と構造の mode の子、`add`・`trans`・`symm`・`refl` は両方の mode。`FieldRef` の 4 欄は Lean の `FieldRef` の 4 欄と同じ。`rewrite_position` は Lean の `RewritePosition`・`IntegerRewritePosition`・`VarsIn (· ≠ 0)` と同じ腕で、処理系だけの `TermVar::Local`・`ArgSlot` は `Pred.open` が書き換えない定数として扱う。
- 検査器が探索を読まないこと: `grep -rnE 'proof::(search|arith|realize|decide)|super::super::(search|arith|realize|decide)' crates/benitoite/src/proof/kernel` は 0 行。鍵の表・NNF・枝の facts は検査器が自分で作る。
- 停止と拒否: 本番の全ての経路は `ProofStop::Malformed` を `CheckFailure::Malformed` へ写し、`Stopped` には `StepsExhausted` と `CoefficientRepresentation` だけを入れる（`kernel` の 5 ファイルと、呼ぶ `keys.rs`・`linear_step.rs` の写しの関数を読んだ。T1 で `Stopped(Malformed)` は 0 件）。`split_right` の表現外は `Stopped(CoefficientRepresentation)`。失敗の経路の後始末の停止は捨てるが、元の失敗を返すので受理へは進まない。成功の経路の後始末の停止は `Stopped` を返す。T1 の上限の性質で、小さい上限の結果が `Stopped(StepsExhausted)` 以外のときは上限なしと同じであることを確かめた。
- 計上: 証明書・反証・等号の節を読む直前に `Node`、前提の鎖の節ごとに `Element`、`Use` の鎖の辿りごとに `Node`、係数ごとに `CompareWord`、todo・facts の変更ごとに `RollbackEntry` の予約、`discardFact` の交換ごとに予約、組み立てる `And`・`Not` の二節を `Element`、結論の配列への追加を `Element` で数える。群 A〜C で繰り返した形（位置を数えずに積む、失敗を受理の側の値で埋める、等しい要素で比較を打ち切る、長さに比例する仕事を一回と数える）は見つからなかった。積み重ねの要素は節を読むときに数えるので、早く失敗して捨てる要素は節一つにつき一つまでである。`Sort`・`Measure` の導出の `==` は固定の大きさの enum である。
- 深い入力: 証明書・反証・等号・書き換えの位置・鍵の走査は全て明示の積み重ねで、T4 の 100 万段の鎖を受理した。
- 規約: 本番の部分に `unwrap`・`expect`・添字・`as` の数値の変換・`#[allow]`・panic・英語の文は無い。本番の `.clone()` は無い（`Copy` の番号を除く）。数値の変換は `u32::try_from`・`usize::try_from` で、失敗を範囲外として断る。

### 所見 7（情報）表の 61 行と変異の対応

T2 の 56 個の変異のうち、所見 1・2 の 5 個を除く 51 個を `proof::kernel` のテストが捕まえた。checker-cases.md の表（`rejects_malformed_certificates`）だけでは捕まえない変異もあった（証明書の `cases` の右の枝を調べない・右の枝で左の選言肢を使う・`discard` の空・`refute` で結論を否定しない・`leaf` の結論の一致・等号の `scale`・`measure`・`field`・`symm`・`trans`・`add` の条件・`neg` と `hyp` の mode・`neg` と `field` の子の mode）が、いずれも `entries_match_lean_replay_rows` か `eq_proof_matches_lean_examples` が捕まえる。群 D の完了条件は三つの表を合わせて読む形で満たしている。

## 全体の結論

条件付き可。Lean の `CertificateKernel.check`・`Certificate.check` より多くを受理する腕・番号の丸め・枝の漏れは見つからず、Lean の定義を写した参照の検査器との 160 万件の比較で、二つの入口の受理・拒否と停止の別は一致した（重の所見なし）。条件は所見 1・2 のテストの行を足すことで、所見 2 の (1)（テストの `x`・`y` を表の記法どおり局所の変数にする）は表を変えずにできる。表に行を足す部分は取りまとめと設計者の了承を得てから行う。所見 3・4・5 は群 D の処置か .42・.43 で扱える。

- signatures.md 第21節の #12（葉の検査が参照された事実だけを写す閉包の形）: 閉じてよい。`refute.rs` の閉包は枝の facts の i 番目を `nnf_to_pred` で写し、範囲外で `Ok(None)` を返す。`certificate.rs` の `leaf` の閉包は、その位置の前提の列の i 番目を写す。Lean の `checkRaw` が `Φ` を読むのは `sameObservation` の `Φ[i]?` だけである。表の `builtin_fact_reader_maps_position`・`builtin_fact_reader_out_of_range` が確かめ、T1 の参照は Lean のとおり全ての事実を写してから渡して一致した。ただし、`leaf` の閉包がその位置の列を読むことは所見 1 の (a) の行で固定するのがよい。
- 群 D の完了条件（detail.md 第4.2節）: 満たす。二つの入口は行ごとに指定した Lean の入口と同じ受理・拒否で（表の 3 つと T1）、checker-cases.md の 61 行が通り（写しで `test result: ok`）、`proof::kernel` が探索のモジュールを読まない（grep 0 行）。work に release_stack を足した実行は R20.24 の results.md の取りまとめの節にある（`release_stack` 10 passed）。

## 処置の確認（2026-11-13）

レビューア: Opus 5.5 のサブエージェント（依頼文 `RV-R20.D-confirm-prompt` による）。対象は作業ディレクトリ `Benitoite-r20`（ブランチ `m014/r20-d-fix`、HEAD `3279ca432`）の `git diff e4cfa8371 3279ca432` と、処置の記録 `r20/r20-d-fix/results.md`。この節のほかは変えていない。git の書き込みはしていない。

### 確かめた方法

- 読んだもの: 差分の全体（`kernel/certificate.rs`・`eq.rs`・`refute.rs`・`mod.rs` のテスト、`checker-cases.md`・`detail.md`）、`r20/r20-d-fix/results.md`、処置の依頼文、Lean の `Certificate.check`（`CertificateKernel.lean`）と `EqProof.checkRaw`（`EqProofSyntax.lean`）、設計書 01-12 の「篩を含む表層の検査と受理」「閉じた述語の評価と捕捉」（`Certificate.checkIn` の段落）「篩の係数と基本操作の計上」、detail.md 第2.2節（J-R20-8 の行）・第3節。
- 試し（scratchpad の新しいディレクトリ `r20d-confirm` にワークスペースの写しを作り、写しの中の別の `target/` でビルドした。終了後に写しとその生成物を消した。作業ディレクトリの `target/` は作っていない）:
  - C1 `diff`: 処置の前（`e4cfa8371`）の `kernel/` の 4 ファイルを写しの中に別のモジュールとして置き、処置の後の検査器と同じテストのバイナリで呼べるようにした。Lean の `Certificate.check` の 7 場合と `EqProof.checkRaw` の 9 場合を再帰と `List` の値のまま写した参照の検査器を書いた（`termEq`・`predEq` は `==`。`Pred.open`・`PreparedLeaf.checkRaw`・`rewritePosition`・鍵・正規化と、処置で変わっていない反証の検査は群 A〜C と同じ部品を共有した。葉は全ての前提を写してから `checkRaw` に渡す）。乱数の生成器は、等号の前提・穴を含む述語 `p` の `p.open t` を前提に、`p.open u` を結論に置き、`Consume`・`Cases`・`Discard` で列を進めながら `Substitute`（`Hyp`・`Symm(Hyp)`・`Trans(Hyp, Hyp)`・`Trans(Hyp, Refl)`・`Refl`、mode の 85% は integer）・`Use`・閉じた `Leaf`・`Refute` を作る。半数に一点の変異（`Hyp`・`Use` の番号 ±1、`Refl` を `Hyp` へ、置換の左右の入れ替え・mode の反転・左の項の差し替え、`CloseLinear` の番号 +1、根に `Discard` を足す）を入れた。第 2 版は `Discard` と範囲外の `Hyp` を増やし、前提に穴を含む述語 `p` そのものを置く（所見2 の形）。各件で、`check_certificate_list` の前・後・参照、`check_certificate` の前・後・参照（`Φ.flatMap conjuncts` へ）を上限 `u64::MAX` で比べ、前と後は失敗の理由まで一致することを確かめた。さらに後と前を、使用数以下の乱数の上限で 2 回ずつ走らせ、結果が `Stopped(StepsExhausted)` か上限なしの結果と同じであること、上限なしで受理する証明書を使用数より小さい上限で受理しないことを確かめた。第 1 版・第 2 版をそれぞれ 2 種の種 × 40 万件、計 160 万件。結果: 受理・拒否・停止の別の食い違い 0 件、前と後の理由の食い違い 0 件、`Stopped(Malformed)` 0 件、上限の性質の違反 0 件（上限付きの実行 320 万回）。受理は list の入口で 89,833 件、kernel の入口で 79,658 件。2 万件 × 4 の抜き取りでは、受理 4,548 件のうち 1,229 件が `Hyp` を含み、727 件が `Hyp` と `Discard`・`Consume`・`Cases` を両方含む。乱数の 160 万件では、後の使用数が前を超えた件は 0 件、下回った件は 663,498 件だった。
  - C2 `mutation`: 写しの処置の後の `certificate.rs` に前回の変異 (a)〜(e) を一つずつ入れ、`rejects_malformed_certificates` が最初に落ちる行と、C1 の 2 万件 × 4 を見た。(a) 葉の閉包の `chain.get(head, ..)` → 行 63（`Accept` / `M(LeafRejected)`）、(b) 置換の等号の閉包の `chain.get(head, ..)` → 行 64（`Accept` / `M(EqProofRejected)`）、(c) `chain.rebuild(head, ..)` → 行 65（`Accept` / `M(NotContradiction)`）、(d) `clone_pred(goal, ..)` → 行 66（`M(ExpectedMismatch)` / `Accept`）、(e) `open_pred(predicate, left, ..)` を `clone_pred(predicate, ..)` に → 行 50（`M(UsePredicateMismatch)` / `Accept`）。(e) は行 50・66 を一時的に飛ばした実行で行 67（`Accept` / `M(UsePredicateMismatch)`）が落ちることも確かめた。(a) は C1 の生成器が `Leaf` の参照を作らないので C1 では捕まらず、(b)〜(e) は C1 も捕まえた。加えて、新しい読み出しの経路の変異 (f)（置換の等号の閉包で `chain.get` の停止を `Ok(None)` へ写す）を入れた。`proof::kernel` の本番のテストは全て通り、C1 の上限の性質だけが捕まえた（所見 10）。
  - C3 `cost`: 前提 `[0 ≤ x, (x = x) × n]`・結論 `0 ≤ x`、証明書 `Substitute { 0 ≤ □, x, x, Trans の鎖で Hyp(n) を k 個, Use(0), Integer }` の使用数を前と後で比べた（所見 8）。
  - 写しで `cargo test -p benitoite --lib proof::`（比較のモジュールを除く）は `75 passed; 6 ignored`、長いテスト `deep_certificate_is_checked_without_recursion` は通過。写しの `kernel/` が HEAD と同じであることを `cmp` で確かめてから変異を入れ、各変異の後に元へ戻して `cmp` で確かめた。

### 所見ごとの判定

| 所見 | 判定 | 理由 |
|---|---|---|
| 1（中） | 閉じた | 行 63〜66 を表の行として足し、前回の変異 (a)〜(d) がそれぞれ狙った行で落ちる（C2）。行 66 は受理の対照で、子の `Refute` が子の結論 `0 ≤ x` の否定で閉じ、入口の結論の否定では `M(ExpectedMismatch)` になる。行の番号の並びと 66 行の数の照合も直した |
| 2（中） | 閉じた | `x`・`y` を `local(0)`・`local(1)` にし、行 46〜50 の述語の穴を `var(0)` にした（期待は同じ）。変異 (e) は行 50 が先に捕まえ、行 67 も単独で捕まえる（C2）。Lean の例を写した `entries_match_lean_replay_rows` の置換の行は `Bound` のままだが、表の行 50・67 が同じ変異を受け持つので足りる |
| 3（軽） | 閉じた（申し送りが一つ残る） | 行 54 の出どころの欄を `CoefficientModel.binary .add` の `cut + 1` に直した。前回の修正案 (a) の後半（.42 の「Rust が Lean より狭い点」に「`cut = i128::MAX` の `split` は、保存する値が収まっても `Unknown(CoefficientRepresentation)`」と書く）は、処置の記録にも R20 の取りまとめの記録にも申し送りとして書かれていない。units.md の .42 の「表現外の止め方」に含めて読めるが、この具体の点を .42 への申し送りとして取りまとめの記録に残すのがよい |
| 4（軽） | 閉じた（新しい記述に誤りが一つある） | 本番のコメントの `J-R20-8`・`signatures.md 第7節`・`O018` は消えた（残るのはテストのコメントの `O018` 1 行で、前回の修正案どおり）。ただし書き直した `certificate.rs` のモジュールのコメントが計画の決定と食い違う（所見 9） |
| 5（軽） | 閉じた（新しい費用の形を生んだ） | `substitute` は前提の列を写さず、`Hyp` が読む番号だけを鎖から引く。受理・拒否・停止の別と失敗の理由は前と同じ（C1）。一方で、`Hyp` ごとに鎖を先頭から辿るので、`Hyp` の多い証拠では使用数が前より大きくなる（所見 8） |

### 処置が受理の規則と停止の区別を変えていないこと

- 本番の受理の規則の変更は無い。`certificate.rs` の差分は、モジュールと `stopped` のコメント、`Premises::to_vec` の削除、`substitute` の等号の検査を `check_eq_with` と鎖を引く閉包へ替えた部分だけである。`refute.rs` はコメントだけ、`branch.rs` は差分なし。`eq.rs` は `check_eq` の中身を `check_eq_with` へ移し、`Hyp` の読み出しを閉包に替えただけで、mode の確かめ（integer だけ）を読み出しの前に行う順、`Pred::Eq` の形、左右の `term_eq` は前と同じである。`check_eq`（スライス）の閉包は範囲外を `Ok(None)` にし、Lean の `Φ[i]?` の `none` と同じく拒否へ進む。
- 停止の区別: 閉包が返す `Err` は `Premises::get` の `stopped(ReferenceOutOfRange, ..)` で、`StepsExhausted` は `Stopped` のまま、`ProofStop::Malformed` は不正へ写す。`check_eq_with` はその `Err` を `?` でそのまま返す。範囲外は `Ok(None)` から `EqProofRejected`。C1 の上限の性質と、前と後の理由の一致で確かめた。
- 規約: 足したコードに `unwrap`・`expect`・添字・`as` の数値の変換・`#[allow]`・panic・英語の文は無い。数値の変換は `usize::try_from`。`check_eq_with` は `pub(super)` で、`///` の説明がある。検査を弱める形（失敗を受理の側の値で埋める、数えずに辿る）は無い。鎖を辿る仕事は `Premises::get` が一節ごとに `Operation::Node` で数える。
- 処置の後、`check_eq`（スライスの入口）を呼ぶのは `eq.rs` のテストだけになった（本番の呼び出しは `check_eq_with`）。署名は signatures.md 第12.2節が固定するので残してよい。.43 の照合表の付表で、この関数が本番から呼ばれないことを記すのがよい（情報）。

### 新しい所見

前回のレビューが所見 6・7 を情報として使ったので、新しい所見は 8 から番号を付ける。

#### 所見 8（軽）`Hyp` ごとに前提の鎖を先頭から辿るので、`Hyp` の多い証拠では使用数が前より大きくなる。処置の記録は減る向きだけを書く

- 場所: `crates/benitoite/src/proof/kernel/certificate.rs` の `substitute` の閉包（`chain.get(task.premises, index, PHASE, m)`）と `Premises::get`、`r20/r20-d-fix/results.md` の「所見5」の最後の文。
- 内容: 処置の前は、置換の節ごとに前提の列を一度写した（費用は前提の数 × 述語の大きさ）。処置の後は、`Hyp(i)` を一つ読むごとに鎖を先頭から i + 1 節辿る（費用は `Hyp` の数 × 番号）。C3 の使用数は次のとおり。

  | 前提の数 n | `Hyp` の数 k | 前 | 後 |
  |---:|---:|---:|---:|
  | 11 | 1 | 107 | 52 |
  | 11 | 50 | 303 | 787 |
  | 101 | 1 | 737 | 232 |
  | 101 | 100 | 1,133 | 10,627 |
  | 1,001 | 1,000 | 11,033 | 1,006,027 |

  k が 50・100・1,000 の 3 行は、上限を前の使用数に固定すると後は `Stopped(StepsExhausted)` になる。仕事は全て数えているので計上の規則には反せず、受理・拒否も変わらない（Lean の `Φ[i]?` も `List` の先頭から辿る）。しかし、処置の記録の「使用数は写しの分だけ減るので … 以前は `StepsExhausted` だった入力が受理側へ移りうる」は片方の向きだけで、上限を固定すると受理だった入力が `StepsExhausted` へ移る向きもある。探索（群 E）が `Hyp` を多く含む等号の証拠を作ると、この形に当たる。
- 修正案: 次のどちらかにする。(a) 置換の節で最初の `Hyp` を読むときに、その位置の鎖を一度だけ辿って述語の参照の列（`Vec<&Pred>`）を作り（節ごとに `Operation::Node` か `Element` を数える）、以後の `Hyp` は O(1) で引く。述語を写さないので、使用数は前を超えず、`Hyp` の無い証拠は鎖を辿らない。(b) 今の形を保ち、results.md の記述を両方の向きに直し、.43 の照合表に「置換の `Hyp` は一つごとに番号に比例して数える」と書く。(a) が前の上限で受理した入力を全て受理し続けるので、こちらを推す。
- 確度: 試して確かめた（C3）。

#### 所見 9（軽）`certificate.rs` のモジュールのコメントが、上層の `Certificate.checkIn` を問い合わせの検査が受け持つと書き、計画の決定と食い違う

- 場所: `crates/benitoite/src/proof/kernel/certificate.rs` の 9〜10 行（「上層の `Certificate.checkIn` の条件は、問い合わせの検査が別に受け持つ（設計書 01-12「篩を含む表層の検査と受理」）」）。
- 内容: detail.md 第2.2節の J-R20-8 の行は、上層の `Certificate.checkIn`（途中の等号の sort・mode、置換の後の述語、`FieldRef.Declared`）を「どの段も持たない」と定め、問い合わせの入口が確かめるのは前提と結論の sort だけとする。理由は、Lean の checker の経路（`LogicCertificate.result` → `checkAccounted` → raw の `CertificateKernel.check`）が上層を通らないことである。コメントは、上層の条件を別の段が全て検査するかのように読める。また、引いた 01-12「篩を含む表層の検査と受理」は `LogicCertificate.result` が `checkAccounted` を呼ぶことを書くが、`Certificate.checkIn` の条件は「閉じた述語の評価と捕捉」の段落にある。`eq.rs` の `check_eq_with` の「前提の列を全て写さない（設計書 01-12「篩の係数と基本操作の計上」）」も、引いた節はこの選び方を述べていない（節は計上の規則を定める）。
- 修正案: 例えば「どちらも raw の検査だけで、sort と欄の宣言は検査しない。Lean の `LogicCertificate.result` は `checkAccounted` から raw の検査だけを呼び、上層の `Certificate.checkIn` を通らない（設計書 01-12「篩を含む表層の検査と受理」）。」とする。`check_eq_with` の括弧は、計上の規則を守ることの根拠として引くなら「仕事を読む直前に数える」の趣旨に合わせて書き直すか、括弧を外す。
- 確度: 読めば確定する。

#### 所見 10（軽）新しい読み出しの経路で、停止を拒否へ変える変異をテストが捕まえない

- 場所: `certificate.rs` の `substitute` の閉包、`proof::kernel` のテスト。
- 内容: C2 の変異 (f)（閉包で `chain.get` の `Err(Stopped(StepsExhausted))` を `Ok(None)` に写す）は、上限が `Hyp` の鎖の辿りの途中で尽きる入力で、`Stopped(StepsExhausted)` を `M(EqProofRejected)` に変える。受理は広がらないが、停止と拒否の区別（設計書 01-12「篩の係数と基本操作の計上」の三つの理由の区別）が崩れる。`proof::kernel` の本番のテストは全て通り、C1 の上限の性質だけが捕まえた。処置の前の `to_vec` の経路にも同じ形の対照は無かったが、読み出しの経路を作り直したので、ここで固定するのがよい。
- 修正案: 表の外の対照（表を変えないので了承は要らない）として、`Substitute { 0 ≤ □, x, x, Hyp(n), Use(0), Integer }` で前提を n + 1 個にし、上限を「`Hyp` の鎖を辿り終える直前」（上限なしの使用数から鎖の残りの節の数を引いた値）にした行を足し、`S(StepsExhausted)` を期待する。所見 8 の (a) を採るなら、作った列の辿りの途中で尽きる上限にする。
- 確度: 試して確かめた（C2 の (f)）。

### 結論

群 D を閉じてよい。所見 1・2（中）は表の行 63〜67 で閉じ、前回の五つの変異がそれぞれ狙った行で落ちる。処置は受理・拒否・停止の別と失敗の理由を変えていない（処置の前・後・Lean を写した参照の三つを 160 万件で比べて食い違い 0 件）。重・中の新しい所見は無い。軽の所見 8・9・10 と所見 3 の .42 への申し送りは、群 D の追いの処置か .42・.43 で扱える。所見 8 の (a) を採るなら、所見 10 の行とあわせて一つの処置にするのがよい。

作業ディレクトリについて: `git status` は処置の確認の前後とも、この所見のファイルのほかに変更は無い。`crates/benitoite/target/` に空のディレクトリ（11月13日 18:57 作成。この確認より前）があるが、この確認では作っていない。
