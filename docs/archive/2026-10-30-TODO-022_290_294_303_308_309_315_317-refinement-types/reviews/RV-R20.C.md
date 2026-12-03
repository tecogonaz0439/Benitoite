# RV-R20.C 群 C（線形の導出・閉じた評価・登録済みの論理補題）の独立レビュー

2026-11-13。レビューア: Opus 5.5 のサブエージェント（依頼文 `RV-R20.C-prompt` による）。対象は作業ディレクトリ `Benitoite-r20`（ブランチ `m014/r20-c-review`、HEAD `25ab31488`）の `git diff 1dc3185cd 25ab31488`（R20.13〜.19）。所見のファイル以外は変えていない。git の書き込みはしていない。

## 確かめた方法

- 読んだもの: `proof/linear_step.rs`・`closed.rs`・`builtin/mod.rs`・`builtin/schema.rs`・`builtin/field.rs` の本番の部分の全体と主なテスト、`nnf.rs` の差分、`types/scope.rs`（`Path::parse`・`Name::parse`・`HostTarget::parse`）と `types/scope/ip_text.rs`（`parse_address`・`format_address`）、`types/refine.rs` の `ConName`・`FieldRef`、`typeck/refine_lower.rs` の Decimal の定数の写し。detail.md 第3節・第4.0節・第4.2節・第8節、units.md の群 C、signatures.md 第1.3節・第11〜14節・第21節、RV-R20.A・RV-R20.B、`r20/r20.13`〜`r20.19` の results.md。Lean は `LinearCombination`・`RefutationExamples`・`ClosedEvaluation`・`Observation`・`Context`（`Pred.Sorted`・`Term.Shape`）・`TermSyntax`（`Comparison.Allowed`）・`TargetText`（`parseTargetInput`・`parseHost`・`canonicalV6`）・`Scope/Domain`（`PathPartWF`・`NameWordWF`）・`BuiltinSchema`・`ScalarLogic`（sort の並び）・`FieldRelationSyntax`・`BuiltinLogic`（`PreparedLeaf.checkRaw`）・`BuiltinLogicExamples`・`ProofReplayExamples`・`MembershipInferenceBoundary`・`RefutationSound`（`checkRaw` に渡す `facts.map (NNF.toPred keys)`）。
- 試し（scratchpad の新しいディレクトリ `rvc/diff`。作業ディレクトリの crate を path で読む別の crate を作り、既存の `target/` を使ってビルドした。終了後に消した）:
  - T1 `parse`: Lean の `parseTargetInput` の `.path`（`.absolute` だけ）と `parseHost`（`parseIPv4`・`v6Groups`・`canonicalV6`・`NameWordWF`）を Rust へそのまま写し、`scope::Path::parse`・`scope::HostTarget::parse` と比べた。固定の境界 54 字面（空・`/`・`//`・末尾の `/`・`/./a`・`/a/..`・`~`・`~/a`・`.`・`./a`・`\`・NUL・`*`・非 ASCII・大文字・末尾の `.`・`-` の端・IDN の `xn--` と `bücher`・`1.2.3`・`01.2.3.4`・`256.1.1.1`・`0x1.2.3.4`・`::`・`::ffff:1.2.3.4`・`::ffff:0:0`・`::1.2.3.4`・大文字の IPv6・非正規の圧縮・`example.com:80`・`[::1]` など）と乱数の字面 40 万件（自由な字面・IPv4 風・IPv6 風を混ぜた。Lean が受理する host は 77,974 件、うち IPv6 24,347 件、path は 11,329 件）。結果: 食い違い 0 件。
  - T2 `e2e`: 上の 10 万件で `Pred::Member { kind: Path|Host, value: Term::String(s), range: Range::Top }` を `eval_pred_with(…, &[])` と `closed_true` に通し、Lean で解析できる字面だけが `Some(true)`、他が `Some(false)` になることを確かめた。食い違い 0 件。
  - T3 `setSize`: 長さ m の文字列 n 個（末尾だけが違う）の集合の `0 ≤ setSize(…)` を `closed_true` に通し、使用数と時間を測った（所見 1）。
  - T4 `decimal key`: `{Decimal(0, scale), Decimal(0, 0)}` の `setSize` を同じく測った（所見 1）。
  - T5 `field/key rows`: 欄の射影（構成子の一致・位置の範囲外・欠けた位置・結果の sort の不一致・非正規の名前 `#03`）、位置の中の `i128` を超える整数、値の欠けた対応、集合の集合、鍵としての対応（同じ鍵の後の値）、宣言された名前と字面の名前のデータの鍵、Decimal の鍵の正規化の 14 行を、Lean の `Term.observe`・`Observation.measure`・`keyCode?` から手で求めた期待と比べた。食い違い 0 件（`i128` を超える行は Lean の `some true` に対し Rust は `None` で、取りまとめが受け入れた狭い側のとおり）。

## 所見

### 所見 1（中）鍵の比較と Decimal の正規化が、可変長の仕事を一回の操作として数える

- 場所: `crates/benitoite/src/proof/closed.rs` の `distinct_keys`（1355 行）・`insert_unique`（1524 行）・`canonical_map`（1497 行）の `==`、`sort_keys`（1540 行）・`sort_pairs`（1565 行）の `cmp`、`key_of_term`（1400 行）の `Term::String`・`Term::BytesValue` の腕、`normalize_decimal`（1591 行）。同じ形の小さいものとして `eval_atom` の `ConstructorIs` の `found.eq(constructor)`（996 行）と、`AssignmentSorts::find`（718 行。`assignment_sorts` の各変数の出現と、`check_sorts` が `SortCtx` を引くたびに数えずに線形に走査する）。
- 内容: 集合・対応の大きさの鍵（Lean の `keyCode?`）は、導出の `==`・`Ord` を持つ `Key` で比べる。`Key::String(Arc<str>)`・`Key::Bytes`・入れ子の `Key::List` などの比較は長さに比例するが、一回の比較を `CompareWord` 一回だけ数え、鍵を作るときも文字列の byte を数えない（`Element` 一回）。T3 では n = 100 で、m = 16 と m = 1,000,000 の使用数がどちらも 6,064 で、時間は 37.6 µs と 94.2 ms だった。n = 300・m = 1,000,000 では使用数 48,164 で 0.84 秒かかった。`normalize_decimal` は係数が 0 のとき scale の回数だけ回るが、一度も数えない。T4 では scale = 10^8 と 10^9 で使用数がどちらも 35、時間は 0.59 秒と 5.6 秒だった。signatures.md 第1.3節の 1（各基本操作の直前に数える）と detail.md 第4.0節の 3「計上の省略」に当たる。`proof::term::term_eq` は文字列を byte ごとに数えるので、同じ比較が入口によって数え方を変える。今の型検査器が作る Decimal の scale は 28 以下（`refine_lower.rs` の `Decimal::parse_literal`。scale は `u8`）なので `normalize_decimal` は今の入力では短いが、`proof` は公開のモジュールで、R50 の交換の項は scale を `u32` で持つ。文字列の長さは利用者のソースの字面で決まり、今の入力でも起こる。健全性には関わらない。
- 修正案: 鍵の比較を数える関数にする。(a) `Key` を作るときに文字列・bytes・構成子の字面の byte を `ReadByte` で数え、比較は `proof::term` の `term_eq` と同じく長さが同じなら byte ごとに `ReadByte`・`CompareByte` を数える自前の比較（明示の積み重ね）にする。導出の `PartialEq`・`Ord` は使わない。(b) `normalize_decimal` は 1 回の割り算ごとに `Divide` を数える（計上器を引数に足す）。(c) `ConstructorIs` は `field.rs` の `names_equal` と同じ数え方にする。(d) `AssignmentSorts::find` の走査を `CompareWord` で数えるか、`.43` の照合表の付表に「代入の大きさ × 出現の数」として載せる。テストは `evaluation_counts_work_before_work` に「長い文字列の集合」と「scale の大きい 0 の Decimal」の行を足し、使用数が長さ・scale とともに増えることを確かめる。
- 確度: 試して確かめた（T3・T4）。

### 所見 2（中）`schema::candidates` が `fieldAtom`・`measured` に空の列を返し、署名と Lean の `candidates` と違う

- 場所: `crates/benitoite/src/proof/builtin/schema.rs` の `candidates`（150〜151 行の `FieldAtom { .. } | Measured => Ok(Vec::new())`）と、`builtin/mod.rs` の `check_raw` の一般の腕（105 行付近で `field::field_candidates`・`field::measured_candidates` へ振り分ける）。
- 内容: signatures.md 第14.1節の `candidates` は「Lean と同じ順と同じ集合」と固定し、Lean の `BuiltinSchema.candidates` は `.fieldAtom s cs, args => fieldCandidates s cs args` と `.measured, [a,b] => measuredCandidates a b` を持つ。.16 の単位の手順は、.18 までのあいだ空の列を返すことを Lean の `_ => []` の写しとして許したが、.18・.19 は触るファイルの制限から `schema::candidates` を直さず、`check_raw` の側で振り分けた（r20.19 の results.md の申し送り）。`check_raw` の受理は Lean と同じになった（T5 と完了条件の行で確かめた）が、公開の `candidates` は Lean より狭いまま残り、文書（`schema.rs` の冒頭と `candidates` の `///`）は「他の補題は空の列」と書いている。群 E の探索（units.md R20.27「補題の適用」）が葉の候補を `schema::candidates` から作ると、`fieldAtom`・`measured` の葉を作れず、検査器と探索で候補の入口が二つに分かれる。健全性には関わらない（狭い側）。
- 修正案: 群 E の前に、`schema::candidates` の `FieldAtom`・`Measured` の腕から `field::field_candidates`・`field::measured_candidates`（引数が二項でなければ空）を呼び、`check_raw` の一般の腕は `schema::candidates` だけを呼ぶ形に戻す。`schema.rs` の文書を直し、`candidates_b08_to_b12_match_lean_registry` か新しい行で、`candidates(FieldAtom{..}, …)`・`candidates(Measured, …)` が `field_candidates`・`measured_candidates` と同じ列を返すことを確かめる。
- 確度: 読めば確定する。

### 所見 3（中）閉じた評価の欄の射影と鍵の符号化に表の行が無く、受理を広げる変異を捕まえない

- 場所: `crates/benitoite/src/proof/closed.rs` の `tests`（`observations_match_lean_examples`・`measures_match_lean`・`evaluation_failure_is_not_true`）。対象の本番は `eval_term_in` の `TermTask::Field` の腕と `key_of_term`・`canonical_set`・`canonical_map`。
- 内容: `closed.rs` のテストには `Term::Field` の行が一つも無い。射影の腕は、構成子の一致（`binding() != Some(reference.constructor)`）、位置の範囲、欠けた位置、結果の sort の一致の四つで `None` を返し、どれを外しても Lean の `Term.observe` の `.field` が `none` にする項を観測できる側（真になりうる側）へ広がる。今のテストはこれらの変異で落ちない。鍵の符号化も、集合の集合・鍵としての対応（同じ鍵の後の値）・データの鍵の名前・Decimal の負の係数と 0 の正規化・値の欠けた対応（Lean の `mapKeys` は値の `none` を許す）・位置の中の `i128` を超える整数（取りまとめの判断の (3) の狭い側）の行が無い。今の実装はどれも Lean と同じ（T5 で確かめた）なので、実装の誤りではなくテストの不足である。完了条件の文の行は揃っている。
- 修正案: `measures_match_lean` か新しい表の形のテストに、T5 の 14 行を足す。行ごとに Lean の宣言（`Observation.lean` の `Term.observe` の `.field`、`Observation.keyCode?`・`mapKeys`・`decimalNormal`）と比べる入口（`Pred.evalClosed`）をコメントに書く。`i128` を超える行は「Lean は `some true`、Rust は狭い側の `None`」と期待とともに書き、.42 の「Rust が Lean より狭い点」へ載せる。
- 確度: 読めば確定する（行が無いこと）。今の振る舞いが Lean と同じことは試して確かめた（T5）。

### 所見 4（軽）`eval_term_in` が位置の並びを先に積み、表現外の整数で早く返すと残りを数えずに捨てる

- 場所: `closed.rs` の `push_slot_tasks`（235 行）と、`TermTask::Slots`・`MapSlots`・`Data` の腕の `closed_to_term` が `None` のときの `return Ok(None)`（350・375・389・412 行）。`TermTask::Missing` も数えずに積む（位置は組み立てのときに `Element` で数える）。
- 内容: r20.15 の results.md が「残る仕事」として取りまとめに判断を求めた形で、判断の記録が無い。RV-R20.B の所見 1 と同じ形だが、早く返る経路は位置の中に `i128` を超える整数があるときだけで、捨てる仕事は一回の呼び出しで項の大きさまでである。公開の入口のうち `closed_true`・`eval_pred_with` は先に `assignment_sorts`（位置を一つずつ数える）で項の全体を辿り、`same_closed_observation` は先に `term_is_closed` で辿るので、数えない積みは直前の数えた走査で抑えられる。抑えの無い入口は、本番で呼ばれていない `eval_term`・`eval_pred` だけである。
- 修正案: `term_is_closed` と同じ `Slots { items, next }` の形にそろえるか、上の抑えを `push_slot_tasks` のコメントと .43 の照合表の付表に書いて閉じる。
- 確度: 読めば確定する。

### 所見 5（軽）公開の `eval_pred` は `evalClosed` でなく `evalWith` であり、取り違えると Lean より多くを真にする

- 場所: `closed.rs` の `eval_pred`（76 行）と `eval_term`。
- 内容: `eval_pred` は閉性と sort の関門を通さない（文書にそう書いてある）。たとえば `Or(True, Eq(Var x, 0))` は `Some(true)` だが、Lean の `evalClosed` は `WF 0` で `none` にする。Lean の `evalWith (fun _ => none)` とは一致するので、今の定義は誤りではない。本番では呼ばれていないが、群 D〜G が葉や反例の確認で `closed_true` の代わりに使うと、閉じていない述語を真にする入口になる。
- 修正案: `eval_pred` の `///` の先頭に「Lean の `evalWith`（η は常に `none`）であり `evalClosed` ではない。受理の判定には `closed_true`・`eval_pred_with` を使う」と書く。外から要らなければ `pub(crate)` か非公開にする（署名の変更なので取りまとめの判断）。
- 確度: 読めば確定する。

### 所見 6（軽）閉じた評価と葉の検査の段が `Search` に固定され、検査器から呼ぶと検査の仕事が探索の段で記録される

- 場所: `closed.rs`・`builtin/mod.rs`・`builtin/schema.rs`・`builtin/field.rs` の `const PHASE: Phase = Phase::Search`。
- 内容: 取りまとめの判断 (4)（.43 で段を分けるかを決める）のとおりで、健全性には関わらない。ただし群 D の検査器（.21・.23）は `check_raw` を呼び、`check_linear_step` には `Phase::CheckCertificate` を渡すので、一つの証明書の検査の記録に `Search` と `CheckCertificate` が混ざる。Lean の例（`Surface/CheckSubtyping.lean` など）は検査の仕事を `.work .checkCertificate _` で記録しており、R50 が操作列を書き出すなら段の印も照合の対象になりうる。署名の引数を足す変更は、群 D がこれらを呼ぶ前のほうが小さい。
- 修正案: 群 D を起動する前に、`check_raw`・`candidates`・`field_*`・`closed_true`・`same_closed_observation`・`eval_pred_with` に `phase: Phase` を足すかを取りまとめが決める。足さないなら、.43 の付表と R50 の申し送りに「葉の検査の仕事は `Search` で記録する」と書く。
- 確度: 読めば確定する。

### 所見 7（軽）文書と本番のコメントの小さな誤り

- `closed.rs` の `string_member` の `///`（1006〜1009 行）と r20.15 の results.md は、endpoint の字面を `None` にすることを「Lean より狭い側」とするが、Lean の `memberReady` の `.string` の腕は `(k = .path ∨ k = .host)` を要し、endpoint の文字列は Lean でも `none` である。Rust は Lean と同じで、狭くない（テストの `endpoint_string` 行のコメントは正しい）。また括弧の「AGENTS.md「実装の規約」の計上の省略を避ける」は、この判断の根拠ではない。文を「Lean の `memberReady` と同じく、文字列からの所属は path と host だけを評価し、endpoint は評価不能とする」に直す。`match` の `scope::Kind::Endpoint => return Ok(None)` の腕は届かないことも書く。
- 本番のコメントが計画の文書を引く: `linear_step.rs` 174 行の「`l30/detail.md` 第3節」、`builtin/schema.rs` 461 行の「J-R20-1 の決定」、`closed.rs` 15 行の「README の設計者の決定 2026-10-31」。AGENTS.md「コメントと名前」は根拠を今の設計書の節で示すとする。設計書 01-12 の該当の節（整数の除算の向き、構成子の名前、強い Kleene の三値）へ置き換える。
- `builtin/mod.rs` の `check_raw` の `///` は、`fact` の約束（範囲外の番号は `Ok(None)` を返す、番号は枝の事実の並びの位置、写しの仕事は渡された計上器で数える、Lean の `facts.map (NNF.toPred keys)` の i 番目に当たる）を書いていない。r20.19 の results.md の申し送りにだけある。群 D の担当は `///` を読むので、`///` に写す。
- 確度: 読めば確定する。

### 所見 8（軽）`Key` と `key_of_term` が再帰で辿り、`ClosedValue` の導出の trait が数えない操作の一覧に無い

- 場所: `closed.rs` の `key_of_term`・`key_slots`（相互の再帰）、`Key` の導出の `PartialEq`・`Ord`・`Drop`、`ClosedValue` の `#[derive(Clone, PartialEq, Eq, Debug)]`。
- 内容: 鍵の符号化は値の入れ子の深さだけ Rust のスタックを使う。今の入れ子はソースの字面の入れ子（構文の上限 `MAX_DEPTH` = 1000）に抑えられるので、今の入力で溢れはしない。AGENTS.md「再帰の深さ」は実行時の値を辿る処理を明示の積み重ねで書くとし、signatures.md 第1.4節は深い項を明示の積み重ねで扱う。`ClosedValue` は `Term` を含む公開の型で、導出の `Clone`・`==` は数えない（第1.3節の 3 の一覧に無い）。本番では使っていない。
- 修正案: 所見 1 の自前の比較を作るときに、鍵の構築・比較を明示の積み重ねで書く。第1.3節の 3 の一覧に `ClosedValue` を足し、.43 の付表で確かめる。
- 確度: 読めば確定する。

### 所見 9（情報）Lean より多くを真にしないことの確認（食い違いなし）

- 線形の導出（`check_linear_step`）: `Combine` は Lean の `linearCombination` と同じ条件（範囲内の線形の事実・非負の乗数・幅 n・和の全係数と上端の一致）で受理し、和は `WideInt` で切り詰めない。`Round` は `0 < d`、`source = expected × d`（`WideInt` の積で比べる）、上端はユークリッド除算（正の除数では Lean の `Int./` と同じ床）、幅 n で受理する。拒否の理由の付け方は Lean より細かいが、受理の集合は同じ。`Malformed` は拒否へ写す。表は `RefutationExamples` の 15 例を含む。
- 閉じた評価: `closed_true` は `assignment_sorts`（変数が残れば `None`。Lean の `WF 0`）と `check_sorts` の後に評価する。Lean の `Pred.Sorted` の `Term.Shape` は浅く、観測の成功（`termReady`・`memberReady`）が含意するので、`check_sorts` が Lean より強くても弱くても受理は広がらない。原子は `atomReady` と同じ条件で `None` を返し、`Comparison.Allowed`・Float の bits の比較と分類（`ieeeCompare`・`ieeeClass`）・Decimal の桁合わせ・`decimalRepresented`（`|c| < 2^96 ∧ s ≤ 28`）・`charactersIn`・`constructorIs`（字面の一致）・7 つの measure・`keyCode?` の重複除去と正規化が Lean と同じ。強い Kleene の `And`・`Or`・`Not` は Lean の `evalWith` と同じ。評価できないものを 0・空・真にする腕は無い。`same_closed_observation` は閉性・両辺の観測の成功・構造の一致（Decimal は係数と scale をそのまま、Float は bits）で、Lean の `observationEq` と同じ。
- 取りまとめが受け入れた判断: (a) 位置の中の `i128` を超える整数で観測全体を `None` にする形は、原子ごとの結果が「Lean と同じか `None`」になり、強い Kleene の三つの結合は情報の順序で単調なので、最終の結果も「Lean と同じか `None`」になる。`closed_true` は Lean が `some true` のときだけ真で、受理は広がらない。`same_closed_observation` の偽は候補を作らない側である。(b) `memberReady` の `t.WF`・`r.WF`・`resolveSnapshot` を読まない形は、`scope::Path`・`Name`・各パターン・`Port` の範囲が非公開の欄と検査付きの構築でしか作れず、範囲が閉じた形だけなので、Lean の条件が常に成り立つ。(c) `Phase::Search` で数える形は受理に関わらない（所見 6）。
- 文字列からの所属: `Path::parse`・`HostTarget::parse` が受ける字面と結果は、Lean の `parseTargetInput` の `.path` の `.absolute` と `.host` と一致した（T1・T2。`..`・`.`・空の語・`~`・末尾の `/`・二重の `/`・逆斜線・NUL・大文字の小文字化・非 ASCII と IDN・四つの全数字のラベル・先頭の 0・IPv6 の正規形の照合と mapped 形・ポート付きの字面を含む）。`format_v6` の最長の零列の選び方（同長なら左、長さ 2 以上）は Lean の `canonicalV6` と同じ。endpoint は両方とも評価不能である（所見 7）。
- 登録済みの補題: B03〜B12 の候補の形と順（`compareComplement` の 7 sort と順序の 2 sort、`sameObservation` の 16 sort と data の空の名前の原子、`scalarOrder` の 4×6＋3×2、`characterCodeRange`、`characterCompare` の `measure .characterCode` を渡す整数側、`floatCompareClass` の分割と 6 類の本体と `floatZero` の符号の向き）を Lean の定義と照らし、一致した。`fieldRelation`・`floatFieldRelation`・`constructorFieldRelation` の右の入れ子、`fieldTransfer` の二節、`fieldCandidates` の腕（`[a,b,t]` の比較と data、`[a,b,lo,hi]`、`[a,b]` の分類）と `measuredCandidates` も一致した。`constructorApart` と data の欄の構成子の所属は、`ConName` の内部の形（正規の `#<n>` だけを宣言された名前にする。構築子は非公開）により字面の一致と同じになる。`check_raw` は Lean の `PreparedLeaf.checkRaw` と同じ腕で、参照付きの `sameObservation` は範囲外を偽にし、事実が連言・選言・否定なら偽にする。
- 計上（群 B の所見 1・10 の形）: `term_is_closed`・`assignment_sorts` は位置を一つずつ進めて数える形に直っている。`linear_step.rs` は事実ごとに `Node`、係数ごとに `Element` を仕事の前に数える。所見 1・4 の外に、数えずに積んで早く返す形は見つからなかった。
- 規約: 本番の部分に `unwrap`・`expect`・添字・`as` の数値の変換・`#[allow]`・panic・英語の文は無い。本番の `.clone()` は固定幅の enum と `ConName`（`Arc` の共有）だけである。

## 全体の結論

条件付き可。Lean より多くを真にする腕・候補の取り違え・範囲外を空や真にする形は見つからず、文字列からの所属の解析も Lean と同じ集合を受けた（重の所見なし）。群 D へ進む前に、所見 2（`schema::candidates` の入口を一つにする）と所見 6（段の引数を足すかの判断）を処置し、所見 1・3 は群 D と並行してよいが群 C の処置の中で直すのがよい。所見 4・5・7・8 は群 C の処置か .43 の付表で扱える。

signatures.md 第21節:

- #11（`ClosedValue` の形）: 閉じてよい。`Integer(WideInt) | Term(Term)` は、位置の中に表現外の整数を置けない点を除いて Lean の `Observation` を表せ、その点は Lean より狭い側に倒れる（所見 9 の (a)）。.42 の「Rust が Lean より狭い点」にこの点を載せることと、第1.3節の 3 の一覧に `ClosedValue` を足すこと（所見 8）を条件に付ける。
- #12（葉の検査が参照された事実だけを写す閉包の形）: 形は閉じてよい（Lean の `Φ[i]?` を、参照された一つの番号だけを `fact(i)` で写す形に置き換えており、写しは渡された計上器で数えられる）。ただし `fact` の約束を `check_raw` の `///` に書くこと（所見 7）と、群 D の .21 で `facts.map (NNF.toPred keys)` の i 番目を返す実装と範囲外の `Ok(None)` を表の行で確かめることを条件にし、記録上は .21 の取り込みで閉じるのがよい。

## 処置の確認（2026-11-13）

レビューア: Opus 5.5 のサブエージェント（依頼文 `RV-R20.C-confirm-prompt` による）。対象は作業ディレクトリ `Benitoite-r20`（ブランチ `m014/r20-c-fix`、HEAD `e3e6fe635`）の `git diff bac719730 e3e6fe635`、処置の記録 `r20/r20-c-fix/results.md`、署名の改め（`r20/signatures.md` 第13・14節。`bac719730` で書かれたもの）。所見のファイル以外は変えていない。git の書き込みはしていない。

### 確かめた方法

- 読んだもの: 差分の全体（`closed.rs`・`builtin/mod.rs`・`builtin/schema.rs`・`builtin/field.rs`・`linear_step.rs`・`nnf.rs`）と、`closed.rs` の本番の部分の全体、足したテスト。Lean は `Observation.lean`（`keyCode?`・`keySlotCodes`・`keyMapCodes`・`keySetCodes`・`insertKey`・`decimalNormal`・`mapKeys`・`Observation.measure`・`Term.observe` の `.field`）。設計書 01-12「閉じた述語の評価と捕捉」（本番のコメントの引き先）。
- 試し（scratchpad の新しいディレクトリ `rvcc`。`git archive` で `bac719730` と `e3e6fe635` のクレートを写し、作業ディレクトリの `target/` を使ってビルドした。処置の前の写しと変異の写しはクレートの相対パスを変え、作業ディレクトリの生成物と同じ名前にならないようにした。終了後に写しと、写しが残した生成物を消した）:
  - T6 `keys`: Lean の `keyCode?`・`keySetCodes`・`mapKeys` をテスト側の Rust へ写し、`eval_term(Measure(SetSize|MapSize, …))` と比べた。乱数の値（整数・文字・Decimal・真偽・単位・文字列・バイト列・Float・欠けた位置を葉にし、列・集合・対応・データを深さ 3 まで入れ子にした）2 万件。処置の前は食い違い 0 件、処置の後は 9 件（Lean が `some` を返したのは 9,071 件）。固定の行も足した（所見 10）。
  - T7 `cost`: 長さ m の文字列 n 個（末尾だけが違う）の `setSize` と、`{Decimal(0, scale), Decimal(0, 0)}` の `setSize` の使用数と時間を、処置の後で測った（所見 1）。
  - T8 `mutation`: 処置の後の `closed.rs` に、受理を広げる 8 つの変異を一つずつ入れ、`cargo test -p benitoite --lib proof::` を走らせた（所見 3）。
  - T9 `fix`: 所見 10 の修正案を写しに当て、`proof::` の 63 件、T6 の 20 万件（食い違い 0 件）、T8 の K2 の変異を確かめた。

### 所見ごとの判定

| 所見 | 判定 | 理由 |
|---|---|---|
| 1（中） | 計上は閉じた。全体は閉じていない | 鍵の構築・比較・並べ替え・重複の確認と `normalize_decimal` は、byte・要素・割り算ごとに数えるようになった。T7 で、n = 20 の文字列の集合は m = 16 で使用数 12,003、m = 100,000 で 59,002,563、n = 40・m = 100,000 で 238,009,523 になり、時間あたりの使用数は約 7.0×10^7 /秒で一定だった。Decimal は scale = 10^3 で 2,019、10^6 で 2,000,019 になり、上限 10,000 では scale = 10^8 でも 0.33 ms で使用数 10,000 で止まった。n = 300・m = 10^6 の集合も上限 5×10^7 で 0.66 秒で止まった。ただし、自前の比較 `key_cmp` が鍵の等しい先頭で比較を打ち切るため、結果が処置の前と違う（所見 10）。依頼の「結果は処置の前と同じか」を満たさない |
| 2（中） | 閉じた | `schema::candidates` の `FieldAtom` が `field::field_candidates`、`Measured` が二項のときだけ `field::measured_candidates` を呼び、`Closed`・`LengthNonnegative` は空（Lean の `_ => []`）。`check_raw` の一般の腕は `schema::candidates` だけを呼ぶ。処置の前の `check_raw` の振り分けと同じ引数・同じ関数であり、`field.rs` の変更は段の引数と `field_transfer` の `[Pred; 2]` だけで、節の順と複製は同じである。`check_raw` の受理は、補題の候補の側では処置の前と同じである。閉じた評価を使う `closed`・`lengthNonnegative` の葉と、閉じた評価に依る候補は、所見 10 の分だけ広がる |
| 3（中） | 閉じていない | 15 行の表が足された。T8 で、構成子の一致を外す（M1）、位置の範囲を外す（M2）、欠けた位置を既定の値にする（M3）、`decimalNormal` を外す（K1）、データの欄を鍵から外す（K3）、`mapKeys` で値の観測を要求する（K4）の 6 変異は `field_projection_and_key_rows_match_lean` で落ちた。結果の sort の一致を外す変異（M4）と、対応の同じ鍵で後の値を落とす変異（K2）は、63 件の全てを通った（所見 11） |
| 4（軽） | 閉じた | `TermTask::Slots`・`MapSlots`・`Data` は一位置ずつ `Element` を数えて進め、`push_slot_tasks` は消えた。表現外の整数で早く返すのは全ての位置を訪ねて数えた後の組み立ての時点であり、数えていない仕事を捨てる形は無い。コメントの文は実際の動きと違う（所見 12） |
| 5（軽） | 閉じた | `eval_pred` は `eval_pred_with(pred, &[], …)` を呼び、`assignment_sorts`（値の変数が残れば `None`。Lean の `WF 0`）と `check_sorts`（`Sorted`）を通ってから評価する。Lean の `evalClosed` と同じ関門である。関門を通さない述語の評価は非公開の `eval_pred_in` だけで、公開の入口に閉じていない述語を真にするものは残っていない（`eval_term` は項の観測だけを返す）。`closed_true_requires_some_true` に `Or(True, Eq(Var 0, 0))` が `None` になる行がある |
| 6（軽） | 閉じた | 第13節の 5 関数と第14節の 5 関数に `phase: Phase` が `meter` の前にあり、署名は signatures.md のコードの塊と一致する。本番の部分に `const PHASE` と `Phase::Search` の固定は無い（モジュールの文書の例示だけ）。`leaf_check_counts_in_the_given_phase` が `Phase::CheckCertificate` の記録を確かめる |
| 7（軽） | 閉じた | `string_member` の `///` は Lean の `memberReady` と同じと書き、届かない腕も書いた。`check_raw` の `///` に `fact` の約束（位置・範囲外の `Ok(None)`・計上器）がある。計画の文書を引くコメントは 01-12「閉じた述語の評価と捕捉」に替わり、`linear_step.rs` の床除算（同節の `Linear.round_sound` の段落）と `closed.rs` の三値はその節にある。`schema.rs` の data の空の名前の原子だけは、その節に記述が無い（所見 12） |
| 8（軽） | 閉じた | 鍵の構築（`KeyTask`）と比較（`KeyCmpTask`）は明示の積み重ねで書かれ、`Key` は導出の `PartialEq`・`Ord` を持たない。本番の `.clone()` は `TermVar` の 1 行だけである。`Drop` の連鎖を .43 の付表に載せる申し送りがある |
| 9（情報） | 前提が崩れた | 「Lean より多くを真にしない」は、処置の後の鍵の比較では成り立たない（所見 10） |
| 第21節 #11・#12 | 記録のとおり | #11 は `field_integer_beyond_i128` の行と .42 への申し送りがある。#12 は `check_raw` の `///` に約束が書かれ、.21 で閉じる条件は残る |

### 所見 10（重）`key_cmp` が等しいスカラーの鍵で比較を打ち切り、入れ子の鍵を誤って等しいとする

- 場所: `crates/benitoite/src/proof/closed.rs` の `key_cmp`（1854〜1880 行）の `Key::Integer`・`Key::Character`・`Key::Boolean` の腕と、`Key::Decimal` の scale の比較。
- 内容: ループは `while decided.is_none()` で回り、上の腕は `decided = Some(left.cmp(right))` を等しいときも置く。`Ordering::Equal` が置かれるとループが終わり、積んだ残りの位置（`Slots` の続き、`Pair` の値、データの欄）を比べずに `Equal` を返す。文字列・バイト列・単位・構成子の腕は等しいときに `decided` を置かないので正しく、上の 4 つの腕だけが違う。そのため、先頭のスカラーが等しい列・データ・対応が等しい鍵になる。T6 の固定の行で、`setSize({[1,2],[1,3]})`・`setSize({C(1,2), C(1,3)})`（同じ構成子）・`setSize({{1:2},{1:3}})` は、処置の後で 1、処置の前と Lean で 2 だった。`closed_true(setSize({[1,2],[1,3]}) <= 1)` は処置の後で真、処置の前で偽である。Lean の `evalClosed` は `some false` を返す。乱数の 2 万件でも 9 件が食い違い、いずれも Rust の大きさが Lean より小さかった。`setSize`・`mapSize` を小さく見積もるので、閉じた評価が Lean より多くを真にする。`check_raw` の `closed`・`lengthNonnegative` の葉はこれを受理する。処置の前の導出の `Ord` は正しかった（処置の前は食い違い 0 件）ので、処置で入った退行である。r20-c-fix の results.md の「この処置は受理の集合を変えない」は誤りである。既存の 63 件と足した表は、先頭の要素が違う組（`data_same_constructor_different_fields` は `[1]` と `[2]`）しか持たないので、捕まえなかった。
- 修正案: 上の 4 つの腕を、等しくないときだけ `decided` を置く形にする（たとえば `if left != right { decided = Some(left.cmp(right)); }`。Decimal の scale も同じ）。T9 でこの修正を写しに当て、`proof::` の 63 件が通り、T6 の 20 万件（Lean が `some` を返したのは 90,606 件）で食い違い 0 件、固定の行も Lean と同じになることを確かめた。あわせて所見 11 の行を足す。修正は計上の数え方を変えない。
- 確度: 試して確かめた（T6・T9）。

### 所見 11（中）所見 3 の表が、結果の sort の一致と対応の後の値の変異を捕まえない

- 場所: `closed.rs` の `field_projection_and_key_rows_match_lean` の `field_result_sort_mismatch` と `map_key_keeps_later_value` の行。
- 内容: (a) `field_result_sort_mismatch` は `Pred::Eq(Field(ref String, D{7}), 7)` を `eval_pred_with` に通す。この行は、射影の腕に届く前に `check_sorts`（`Field` の結果の sort が String で、整数の等号の位置に合わない）で `None` になる。そのため、射影の腕の `sort == reference.result` を `true` に変えても落ちない（T8 の M4。63 件の全てが通った）。この変異は、sort の関門を通らない入口で観測を広げる。`eval_term(Field(ref String, D{7}))` は Lean の `Term.observe` の `none` に対し `Integer(7)` を返し、`same_closed_observation(Field(ref String, D{7}), 7)` は偽から真に変わる。`same_closed_observation` は `measured_candidates` の候補の条件なので、`check_raw` の `measured` の葉が Lean より多く受理される。(b) `map_key_keeps_later_value` は `{ {1:10, 1:20}, {1:20} }` の大きさ 1 を見るが、所見 10 で `{1:10}` と `{1:20}` が等しい鍵になるため、後の値を落とす変異（K2）でも 1 のままで通る。T9 で所見 10 を直した写しでは、K2 はこの行で落ちた。(c) 先頭のスカラーが等しく後ろが違う入れ子の鍵の行が無い（所見 10 を見逃した原因）。
- 修正案: (a) `field_result_sort_mismatch` を sort の関門の無い入口で確かめる行にする。`eval_term(Field(ref String, D{7}))` が `None` であることと、`same_closed_observation(Field(ref String, D{7}), Integer 7)` が偽であることの 2 行を足す（Lean の `Term.observe` の `.field` の `x.sort = r.result`）。(b)・(c) `setSize({[1,2],[1,3]}) = 2`、同じ構成子で第二の欄だけが違うデータの集合の大きさ 2、`setSize({{1:2},{1:3}}) = 2`、Decimal の係数が等しく scale が違う要素を含む列の組の行を足す（Lean の `keySlotCodes`・`keyMapCodes`）。所見 10 を直した後に K2 の変異で落ちることを確かめる。鍵の比較はテスト側の Lean の写し（`keyCode?` を `Vec<Nat>` で作る形）との小さな全数か乱数の比較にすると、同じ種類の退行をまとめて捕まえられる。
- 確度: 試して確かめた（T8・T9）。(a) の入口ごとの結果は読めば確定する。

### 所見 12（軽）処置で書いたコメントの三つの不正確

- `closed.rs` 366〜368 行の「残りの位置は、子の観測が値を表せないと分かった時点で積まずに捨てる」: 実際は全ての位置を一つずつ数えて訪ね、組み立ての時点で表現外の整数を見つけて `None` を返す。捨てるのは数えた仕事だけである。文を「位置は一つずつ数えて訪ねる。表現外の整数は組み立ての時点で観測全体を評価不能にし、捨てるのは数えた後の仕事だけである」に直す。
- `key_cmp`・`compare_constructors` の `///` の「導出の `Ord` と同じ順序で比べる」: 文字列・バイト列・構成子の字面は長さを先に比べるので、導出の辞書式の順と違う。集合・対応の正規形には全順序であれば足り、結果は変わらない（T9 の修正の後で Lean と一致した）。文を「長さを先に比べる全順序。正規形の並べ替えにだけ使い、順序そのものは Lean の `sortCodes` と一致させない」に直す。
- `schema.rs` の `same_observation` の `///` は、data の空の名前の `constructorIs` の根拠を 01-12「閉じた述語の評価と捕捉」とするが、その節（と 01-12 の全体）に空の名前の原子の記述は無い。Lean の `BuiltinSchema.observationAtom` を引くか、01-12 の該当の節に一文を足す。
- 確度: 読めば確定する。

### 所見 13（情報）記録の小さな食い違い

- 依頼文は取りまとめの検査の記録 `R20.C-fix1-check.log` に長いテスト・work・stack_probe・反例の台本 87 件があるとするが、そのファイルは work の 4 行（`1607 passed; 0 failed; 29 ignored`、`selected checks passed`、外側の時間 115.69 秒）だけだった。他の検査の結果はこの確認では見ていない。
- signatures.md 第13節のコードの塊の `eval_pred` のコメントは「強い Kleene の三値（README 2026-10-31）」のままで、同節の後の段落の「`eval_pred` は Lean の `evalClosed`」と合わない。コメントを「Lean の `evalClosed`（強い Kleene の三値）」に直すとよい。

### 処置の確認の結論

処置が要る。所見 2・4〜8 は閉じ、所見 1 の計上の比例も確かめたが、鍵の比較を自前に書き換えたときに、先頭の等しい入れ子の鍵を等しいとする退行（所見 10、重）が入り、閉じた評価と `check_raw` が Lean より多くを真にする。所見 10 を直し、所見 11 の行を足し、所見 12 の文を直してから、群 C を閉じる。所見 10・11 の処置の後は、T6 と同じ形の Lean の写しとの比較（または所見 11 の行）と、K2・M4 の変異で落ちることを確かめるのがよい。

## 処置の確認その2（2026-11-13）

レビューア: Opus 5.5 のサブエージェント（依頼文 `RV-R20.C-confirm2-prompt` による）。対象は作業ディレクトリ `Benitoite-r20`（ブランチ `m014/r20-c-fix`、HEAD `eaa7d56a7`）の `git diff ae140c06a eaa7d56a7` と、`r20/r20-c-fix/results.md` の「処置その2」の節。所見のファイル以外は変えていない。git の書き込みはしていない。

### 確かめた方法

- 読んだもの: 差分の全体（`closed.rs`・`builtin/schema.rs`・`r20/signatures.md`・`results.md`）、処置の後の `key_cmp`・`compare_byte_slices`・`compare_constructors`・`constructors_equal`・`distinct_keys`・`canonical_set`・`canonical_map`・`sort_keys`・`sort_pairs`・`same_closed_observation`・`compare_values`、`builtin/mod.rs` の `check_raw`、`builtin/field.rs` の `measured_candidates`、`types/refine.rs` の `ConName`。Lean は `Observation.lean`（`keyCode?`・`keySlotCodes`・`keyMapCodes`・`keySetCodes`・`insertKey`・`sortCodes`・`mapKeys`・`Observation.measure`）、`BuiltinSchema.lean`（`observationAtom`）と、`sortCodes`・`keyCode?`・`keySetCodes`・`mapKeys` を使う全てのファイル（`StandardListRemainingResponse`・`StandardMapSet`・`ClosedKeys`・`ObservationOrder`・`MeasureContracts`・`MeasureNonnegative`・`ObservationContractsExamples`・`LogicKernelExamples`）。detail.md 第4.0節。
- 試し（scratchpad の新しいディレクトリ `rvc2`。`git archive` で `bac719730`（処置その1 の前）と `eaa7d56a7` のクレートを別のディレクトリへ写し、前者の版の番号だけを変えて、両方を名前を変えた依存として読む比較用のクレートを作った。ビルドは scratchpad の中の target で行い、作業ディレクトリの `target/` は使っていない。終了後に写しと target を消した）:
  - T10 `diff`: 同じ乱数の入力を両方の版へ渡し、`eval_term`、`eval_pred_with(p, &[])`（処置の前）と `eval_pred`（処置の後。どちらも Lean の `evalClosed`）、`eval_pred_with`、`closed_true`、`same_closed_observation`、`check_raw` の `closed`・`lengthNonnegative`・`measured`（引数 `[a, b]`、述語 `measure(a) = measure(b)`、7 測度）・`sameObservation`（参照なし）の葉の結果を `Debug` の文字列で比べた。値は整数・文字・Decimal（`(1,0)`・`(10,1)`・`(0,2)`・`(-10,1)` など正規化で等しくなるもの）・真偽・単位・長さの違う文字列（`""`・`"a"`・`"ab"`・`"abc"`・`"é"` など）・バイト列・Float・欠けた位置を葉にし、列・集合・対応・データ（`#1`・`#2`・`A`・空・非正規の `#01`）を深さ 3 まで入れ子にした。集合は、一つの入れ子の値と、その後ろの要素だけを変えた写し（先頭が等しい組）を混ぜて作り、対応は同じ鍵の重複と長さの違う並びを含めた。項は欄の射影（結果の sort の不一致を含む）・measure・和・符号の反転・整数倍・変数を含め、述語はその上の比較・`Compare`（7 sort と 6 演算）・`ConstructorIs`・連言・選言・否定である。種を変えて 20 万件を 2 回（各 1 分強）。
  - T11 `lean`: 上の集合と対応のうち値だけからなるものについて、Lean の `keyCode?`・`keySetCodes`・`mapKeys`（`insertKey`・`sortCodes`・`decimalNormal`・`pack` を含む）を比較用のクレートへ写し、`eval_term(Measure(SetSize|MapSize, …))` と比べた（各回 40 万件）。
  - T12 `mutation`: 処置の後の写しに、所見 10 の誤り（4 つの腕をまとめて戻す B10、腕を一つずつ戻す B10i・B10c・B10d・B10b）、M4（射影の `sort == reference.result` を常に真）、K2（対応の同じ鍵で後の値を捨てる）を一つずつ入れ、`cargo test -p benitoite --lib proof::` を走らせた。B10・M4・K2 は T10 の比較の台本にも当て、台本が誤りを捕まえることを確かめた。変異を戻した写しが処置の後のファイルと同一であることを `cmp` で確かめ、その写しで `proof::` が `63 passed; 0 failed; 5 ignored` であることも確かめた。

### 所見ごとの判定

| 所見 | 判定 | 理由 |
|---|---|---|
| 10（重） | 閉じた | `key_cmp` の全ての腕を読んだ。`Integer`・`Character`・`Boolean` と Decimal の scale は値が違うときだけ `decided` を置き、Decimal の係数は違えば決める。`Unit` は決めない。`String`・`Bytes` は `compare_byte_slices` が等しいときに `None` を返す。`List`・`Set`・`Map`・`Data` は待ちを積み、`Slots`・`Pairs` の両方が尽きたときは決めない。`Constructors` は `Some(Equal)` を続行とし、宣言された名前の `Some(left.cmp(&right))` が等しくても先へ進む。`Pair` は鍵を値より先に比べる。等しい先頭で比較を打ち切る形は残っていない。T10 の 40 万件で、9 の比較の全てで処置の前（`bac719730`）との食い違いは 0 件だった（2 回目の種で、`evalClosed` が `some true` 24,586 件・`some false` 24,823 件、`eval_term` が `some` 140,672 件、`same_closed_observation` と `measured` の葉が真 75,913 件）。T11 の 80 万件で、処置の後も処置の前も Lean と食い違い 0 件だった（Lean が `some` を返したのは 597,541 件。2 回目の種では大きさ 2 以上が 192,528 件）。B10 を当てた比較の台本は、2 万件で `check_raw` の `closed` の葉の 22 件、`eval_term` の 141 件、Lean との大きさの 7,315 件の食い違いを出した |
| 11（中） | 閉じた | T12 で、B10・B10i は `set_of_lists_equal_prefix`、B10c は `set_of_lists_equal_prefix_character`、B10d は `set_of_lists_equal_prefix_decimal`、B10b は `set_of_maps_equal_boolean_key`、M4 は `field_result_sort_mismatch_eval_term`、K2 は `map_key_keeps_later_value` の行で落ちた（どれも `62 passed; 1 failed`）。腕を一つずつ戻す変異が、それぞれ別の行で落ちる。M4 は比較の台本でも `same_closed_observation` と `measured` の葉の 126 件の食い違いを出し、前回の確認で述べた受理の広がりが実際に起きることを確かめた。`field_result_sort_mismatch_same_closed_observation` の行は、同じテストの先の行が先に落ちるため、単独で落ちることは確かめていない（読めば M4 で偽から真に変わる） |
| 12（軽） | 閉じた | 366 行のコメントは実際の動き（一位置ずつ数えて訪ね、表現外の整数は組み立ての時点で評価不能にする）と合う。`key_cmp`・`compare_constructors` の `///` は長さを先に比べることと、順序を `sortCodes` と一致させないことを書いた。`schema.rs` の `same_observation` は Lean の `BuiltinSchema.observationAtom` の `.data` の腕（`.constructorIs t ""`）を引き、その腕は Lean にある。新しく、`key_rank` の `///` の文が残っている（所見 14） |
| 13（情報） | 閉じた | `signatures.md` 第13節の `eval_pred` のコメントは「Lean の `evalClosed`（強い Kleene の三値）。閉じていない述語は `None`。」になり、同節の後の段落と合う。`results.md` の所見 4 の文と「この処置は受理の集合を変えない」の文は直され、後者は所見 10 の分だけ受理が広がっていたことと、処置その2 で処置の前へ戻したことを書いた（T10 の結果と合う）。検査の記録の欠けは復元せず、そのことを記録に書いた |

### 鍵の順序を「長さを先に比べる」形にしたことの影響

観測される結果に影響しない。理由は二つある。

- Rust の側: `key_cmp` の順序を使うのは、集合と対応の鍵を正規形にする `sort_keys`・`sort_pairs` だけであり、他は `key_eq`（`Equal` かどうか）だけを見る。`key_cmp` は、種類の番号、固定幅の値、長さを先に比べる byte 列、要素ごとの辞書式の比較、構成子（宣言された名前が字面より先）を順に組み合わせた全順序であり、`Equal` は鍵が構造で等しいときに限る。正規形の要素は重複が無いので、同じ鍵の集まりは全順序のもとで一つの並びに整列され、二つの集合・対応の鍵が等しいかどうかは順序の選び方に依らない。`ConName::from_text` は正規の `#<n>` だけを宣言された名前にするので、宣言された名前と字面の名前が Lean で等しい（同じ字面）場合は Rust でも同じ内部の形になる。集合・対応の等号を述語として評価する腕は `compare_values` に無く（Character・Decimal・Float・Boolean・String・Unit だけ）、`same_closed_observation` は鍵を使わず `term_eq` で位置の並びを比べる。`setSize`・`mapSize` は重複を除いた鍵の数だけを返す。
- Lean の側: `sortCodes` は `keyCode?` の `.mapValue`・`.setValue` の腕で符号を作るときと、`StandardListRemainingResponse` の集合の等号（`sortCodes x == sortCodes y`）だけで使われる。`keyCode?` の結果を使う箇所（`keySetCodes` の `k ∈ acc`、`insertKey` の `key = k`、`Observation.measure` の `List.length`、`ClosedKeys` の `Key.code?`、`MeasureContracts`・`MeasureNonnegative` の補題）は、符号の等号と並びの長さだけを見る。符号どうしの大小を観測する定義は無い（`StandardMapSet` の `compare`・`mergeSort` は標準ライブラリの対応の並びの定義で、閉じた評価の符号ではない）。
- T10・T11 で、長さの違う文字列とバイト列（`"ab"` と `"b"` など、長さを先に比べると辞書式と順が逆になる組）を集合の要素・対応の鍵・入れ子の集合の要素に含めて、処置の前と Lean の両方と一致した。

### 所見 14（軽）`key_rank` の `///` が無い導出の `Ord` を引く

- 場所: `crates/benitoite/src/proof/closed.rs` 1482 行の「鍵の種類の順序。導出の `Ord` の構成子の順と同じにする。」
- 内容: 処置その1 で `Key` は導出の `Ord` を持たなくなった（1465 行の `///` もそう書く）ので、この文が指す順序はもう無い。所見 12 で直した `key_cmp` の `///` と同じく、全順序であればよく Lean の `keyCode?` の先頭の番号の順（Bytes が 7、List が 6）とも一致させない、という理由に直すのがよい。振る舞いには影響しない。
- 修正案: 「鍵の種類の順序。正規形の並べ替えに使う全順序の第一の鍵であり、Lean の `keyCode?` の先頭の番号の順とは一致させない。」に直す。群 D の作業か .43 の付表の整理の中で直してよい。
- 確度: 読めば確定する。

### 処置が検査を弱めていないか

- 本番の振る舞いの変更は `key_cmp` の 4 つの腕だけで、比較を飛ばす・失敗を真にする・`_ =>` で受理する形は無い。同じ型どうしでない腕の `_ => return Err(ProofStop::Malformed)` は処置の前のまま。計上は変えておらず、Decimal の係数と scale の `CompareWord` も前と同じ位置で数える。
- テストは行を足しただけで、行・期待・大きさを減らしていない（`proof::` は 63 件のまま）。足した行の `.unwrap()` はテストのモジュールの中である。本番に足した `unwrap`・`expect`・添字・`as`・`.clone()` は無い。作業 ID や保管した計画を引くコメントは足していない（`schema.rs` の「（B08）」は群 C の前からある）。

### 処置の確認その2 の結論

群 C を閉じてよい。所見 10（重）と所見 11・12・13 は閉じ、処置の後の閉じた評価と葉の検査は、処置その1 の前と Lean の写しの両方と、乱数の入力で一致した。鍵の順序の変更は観測に影響しない。新しい所見は軽の所見 14 だけで、群 C を閉じる妨げにならない。前回までに群 D へ回した条件（第21節 #12 の .21 での確認、.42・.43 への申し送り）は変わらない。
