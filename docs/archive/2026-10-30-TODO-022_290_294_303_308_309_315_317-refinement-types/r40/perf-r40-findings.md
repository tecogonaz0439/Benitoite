# R40 の short の退行の疑いの原因（調べだけ）

2026-11-20、Claude Opus 5.5（サブエージェント）。ソースは変えていない。直し方はすべて候補であり、直して測り直すまでは見立てである。

## 測った条件

- 比べた版: R40 の開始 `922bfdd7b74d2c272055c44b7dbdd1f0f2c4b6d0` と最終 `9fa2dc5fe3a896760feab61f025ea25b88ba25fd`。二つの版は compare が作った既存のビルド（`target/bench/builds/<ID>-default/release/benitoite`）を使った。途中の単位の版は、scratchpad の一時の作業木（`git worktree add --detach`）で `cargo build --release --locked -p benitoite` を一つずつ実行してビルドし、バイナリだけを残して作業木と target を消した。alloc-stats の版（0c5fa44b5・91eb8dad0）は別の target でビルドした。
- 入力は short の入力そのもの（`target/bench/compare/inputs/<名前>/…/main.bnt`）と、それを関数の数で増やした派生の入力。時間は CLI の起動から終了までの外側の時間の中央値（5〜11 回）。
- 負荷: 始めた時点の load average は 14（ほかの作業が動いていた）。単位ごとの比較の表は load 3〜6 のときに取った。差は数 ms から数十 ms と大きく、ぶれ（±0.5 ms 前後）を大きく上回る。
- プロファイル: samply（`-r 8000` または既定の 1 kHz）、`tools/bench/profile_summary.py` の読み込みを使った包含の集計。

## 行ごとの原因の単位（単位の版で同じ入力を測った結果）

| 行 | 段 | 開始 → 最終 | 増えた単位 | ほかの単位 |
|---|---|---|---|---|
| interval-range-256 | 検査 | 41.2 → 119.7 ms | **R40.12（6087cce51）**: 42.5 → 118.1 ms | 前後の単位は ±1 ms |
| interval-range-64 | 検査 | 19.7 → 39.2 ms | R40.12（同上、比例する） | |
| runtime-list-short（10000） | 実行 | 26.4 → 53.9 ms | **R40.08（91eb8dad0）**: 26.7 → 53.7 ms | 100000 要素では 149 → 522 ms |
| classes-300 | 検査 | 37.7 → 45.3 ms | **R40.39（f2917caae）**: 38.3 → 43.0 ms | R40.08 の後に +1 ms ほど |
| higher-0-300 | 検査 | 29.0 → 32.6 ms | **R40.40（1b22160d8）**: 30.9 → 32.9 ms | R40.41 は IR の段だけで検査に影響しない |
| order-string/map/record-candidates | 検査（run の差もほぼ検査） | 16.8 → 19.2 ms（string の検査） | 一つに集中しない: R40.39 +0.4〜0.6、R40.08 +0.7、R40.36〜R40.28 の終わりで +0.9 ms | 空の入力の検査も 7.7 → 8.3 ms |

runtime-list-short の検査だけの時間は 10.9 → 12.5 ms であり、増えた 27 ms のほとんどは実行である。

## 1. runtime-list-short（R40.08、実行）

### 原因

R40.08 で、List の map・filter の標準の本体の helper（`mapFrom`・`filterFrom`）が、添字の `get(xs: xs, i: i)` の代わりに、`head(xs: rest)` と `tail(xs: rest)` で残りの列を進む形になった。`List.tail` は `runtime::list::slice(list, 1, MAX)` であり、RRB の木の左の境界の道筋を `rrb::cut` で写す。一回の tail で、先頭の葉（最大 31 要素の写し）・道筋の緩和したノード（子と累積の数で最大 64 欄）・頭を新しく確保し、作業用の `Vec` も複数確保する。添字の `get` は確保しない。

根拠:

- プロファイル（300000 要素）: 最終の版では `builtins::funcs::list::tail` が包含 62%、`rrb::cut` が 60%、malloc が self 24.5%。開始の版では `list::get` が 8.7% で、tail は現れない。
- 確保の回数（alloc-stats、runtime-list-short の 100000 要素）: 0c5fa44b5 は allocations=565342、allocated_bytes=88 MB、collections=20。91eb8dad0 は allocations=1691826、allocated_bytes=467 MB、collections=109。
- 単独の測り（100000 要素、それぞれ List.range を含む）: 再帰で `List.tail` を 100000 回辿る形は 189 ms・確保 566475 回・192 MB、`List.get` を添字で辿る形は 30 ms・確保 103233 回（List.range の分だけ）。tail は 1 回あたり約 1.6 µs、確保 4.6 回、1.8 KB である。List.map だけの形は 77 → 260 ms、確保 31 万 → 87 万回。
- 要素あたりの実行は 1.37 µs → 5.1 µs で、要素数に比例する（二乗ではない）。

VM の命令数を数える仕組みは今の処理系に無いので、命令数は取っていない。確保の回数と時間の内訳から、増えた分の大部分は tail の写しと、それが増やした回収（collections が 5 倍強）である。

### 直し方の候補

1. **（推す）リストの頭に先頭の葉の中のずれ（offset）を持たせ、tail を O(1) にする。** 先頭の葉の中で進むあいだは、頭だけを作り直して木と葉を共有する。葉の終わりに達したときだけ今の cut で葉を一枚落とすので、写しの費用は 32 回に 1 回に下がる。保持する死んだ要素は先頭の葉の 31 個までに限られる。標準の本体の字面・検査・Lean は変わらない。len・get・slice・concat・prepend・Cursor・to_vec・構造の等号と hash・heap-verify の不変条件がずれを読む必要がある。設計書 03-06「List の内部の表現」を改める。
   - 見込み: tail が頭一つと Some の確保になり、runtime-list-short（10000）は 53 → 28〜30 ms 程度（開始の版に近い値）と見る。利用者が `List.tail` で再帰するプログラム（R40 の前から遅かった形）も同じ割合で速くなる。
   - 作業量: 実装と試験（gc-stress・heap-verify を含む）で 5〜8 時間。heap の不変条件に触れるので、AGENTS.md の「テストの運用」のヒープの検査が要る。
2. `slice` の先頭からの切り出しの専用の経路を作り、作業用の `Vec`（`pending`・`ready`・`visits`・`elements`・`children`）を確保しない形にする。表現は変えない。
   - 見込み: malloc の self の一部（作業用の Vec の分）が減るが、ヒープの対象の確保は 1 回あたり約 4 個のまま残る。runtime-list-short は 53 → 40〜45 ms 程度と見る。
   - 作業量: 2〜3 時間。
3. 標準の本体を添字の形（`List.at` と精密な添字）へ戻す。Lean の `StandardHeadTailBodies` の本体と証明も変えることになるので、R40 の制約（Lean の本体と同じ字面）の中では採れない。組込みの map・filter で閉包を呼ぶ案も、「言語の関数の呼び出しで Rust の関数を入れ子に呼ばない」（AGENTS.md「再帰の深さ」）に反するので採れない。

### 直さない場合の影響

`List.map`・`List.filter`（と、それを使う `Map.map`・`Map.filter`・`Set.map`・`Set.filter`・`NonEmptyList.map`）の実行が、要素あたり約 3.7 倍遅くなり、確保の量は約 5 倍になる。大きなリストを map・filter で変換するスクリプト（行の一覧の変換など）がそのまま遅くなる。fold・forEach・any・all・find は添字の形のままで、影響しない。

## 2. interval-range-64・256（R40.12、検査）

### 原因

R40.12 で、標準の `CheckedInteger`・`CheckedLength`・`CheckedIndex` の型が、使う位置ごとに欄の篩を持つ篩型（`checked_record_type`、`src/typeck/decls.rs`）になり、`Range.value` などの射影が精密な結果（`Integer{r | r = CheckedInteger.value(checked)}`）を持つようになった。入力は `Range.checkInteger` の結果を照合して `Range.value` を使う形の繰り返しなので、呼び出しごとに篩を持つ型が推論の型・義務・文脈に入る。

根拠:

- 形を分けた入力（各 1024 回、4 関数）: `bind result <- Range.checkInteger(...)` だけの形でも 43.4 → 149.0 ms（R40.01b の版 → R40.12 の版）。照合して値を使わない形は 76.7 → 247.1 ms、元の形は 131.9 → 461.8 ms。呼び出しの数に比例し、一つの関数の長さには依らない（16 関数 × 32 回と 1 関数 × 512 回が同じ時間）。呼び出し一つあたり約 0.1 ms 増えた。
- プロファイル（`Range.checkInteger` だけの形、8 kHz、488 → 1325 標本）: 増えた 837 標本のうち、`Pred` の複製（`Pred::clone` 268、うち `clone_pred_spine` 232）と解放（`Pred` の drop 254）だけで約 520 標本（増分の約 6 割）を占める。複製の呼び出し元は `Solver::zonk_checked`（増分の 9%）と `ITy::clone`（3.6%）、解放は `ITy` の drop が大半である。そのほかは `LayerState::finish`（+270、うち `decide_components` +60）、`finish_refine_obligations`（+260）、証明（`proof::decide`・`check_certificate`・`LinearStep` の伸長で合わせて約 100）である。
- 篩は `IRefinedTy { pred: refine::Pred }`（`src/typeck/infer.rs`）と `RefinedTy { pred }`（`src/types/mod.rs`）が値として持つ Box の木であり、`Pred::clone` と `Drop` は作業用の Vec を確保して木全体を辿る。型の複製（zonk・finalize・文脈の写し）のたびに述語の木が丸ごと写される。

### 直し方の候補

1. **（推す）篩型の述語を共有にする（`IRefinedTy`・`RefinedTy` の `pred` を `Rc<Pred>`、型を作業用のスレッドへ渡す箇所があれば `Arc<Pred>`）。** 型の複製と解放が O(1) になる。述語を書き換える箇所だけを `make_mut` か組み直しにする。受理と拒否、述語の意味、Lean との対応は変えない。
   - 見込み: 増分の約 6 割が消え、interval-range-256 は 119 → 65〜75 ms 程度と見る。篩を持つ型を多く扱うほかの検査（Range・NonEmptyList・精密な List の結果を使う利用者のプログラム、標準の本体の検査）にも効く。
   - 作業量: 3〜5 時間（型の欄の変更と呼び出し側の追従、試験）。
2. 同じ本体の中で同じ形の義務の判定（`proof::decide` と証明書の検査）の結果を覚える。義務の述語と前提を正規化した形を鍵にする。判定は決定的なので受理と拒否は変わらない。
   - 見込み: 証明の分（増分の約 1 割）が減る。1 と合わせて 119 → 55〜65 ms 程度。
   - 作業量: 2〜3 時間。鍵に文脈の前提を含める範囲を誤ると受理を変えるので、レビューの観点に入れる。
3. 1・2 を入れても開始の版（41 ms）には戻らない見込みである。増えた分の残りは、R40.12 が意図して加えた篩の検査（呼び出しごとの層の決定と義務）そのものである。

### 直さない場合の影響

`Range.checkInteger`・`checkLength`・`checkIndex` の結果と、`Range.value`・`minimum`・`maximum` などの射影を使う呼び出しの検査が、一つあたり約 0.1〜0.3 ms 遅くなる。数十の呼び出しのスクリプトでは数 ms であり、数百の呼び出しを一つのファイルに並べたときに数十 ms になる。実行の時間は変わらない。

## 3. classes-300（R40.39）と higher-0-300（R40.40）（検査）

### 原因

R40.39 は、型クラスのメソッドの呼び出しも「全引数が値の直接呼び出し」として、元の値の項で引数と結果を具体化するようにした（`direct_value_terms`、`src/typeck/calls.rs`）。R40.40 は、値と値でない引数が混ざる呼び出し（`apply(value: x0, f: lambda …)`）でも値の引数を束縛せずに残すようにした。どちらも、引数の義務が値の項（`obligation.value`）を持つようになる。

`finish_refine_obligations`（`src/typeck/context.rs`）には、篩の無いスカラーへ頂上の篩を忘れるだけの義務を省く二つの近道があり、以前の short の classes-300・interval-http-256 の対策として入れたものである。しかしどちらも「値の項を持たない義務」に限る（`obligation.value.is_none()`）。値の項が付いたことで、`Trait.Show.show(0)`・`Trait.Order.compare(x: 0, y: 1)`・`apply(value: x0, …)` の引数の義務がこの近道を外れ、義務ごとに文脈の写し（`obligation_context`・`obligation_context_refs`・`out_context_entries_checked`・`relevant_out_context`）と `finalize` を通るようになった。

根拠:

- classes の入力を 8 倍にした形（8 kHz）: R40.39 の前後で 2061 → 2369 標本。増分 308 のうち `finish_refine_obligations` が +273 で、その中は `out_context_entries_checked` +78、`finalize` +68、`Pred` の複製 +44、`relevant_out_context` +24 などである。
- higher の入力を 8 倍にした形: R40.40 の前後で 1550 → 1715 標本。増分 165 のうち `finish_refine_obligations` が +129、`obligation_context` +70、`obligation_context_refs` +51、`out_context_entries_checked` +38。

### 直し方の候補

1. **（推す）近道の条件を、値の項を持つ義務にも広げる。** 行き先が篩の無い引数の無いスカラーで、出どころの基の型と一致するなら、値の項の有無によらず `Ty.LeQ.forget` で成り立ち、判定は常に `Accepted { usage: [] }` になる。値の項は行き先の篩が読むときにだけ意味を持つ。記録する文脈と、文脈を作る途中の検査（E0407・E0474）は今の近道と同じく残す。受理と拒否は変わらない見込みだが、Lean の判定の関数が値の項付きの forget を同じく受理することを、実入口の例（AGENTS.md の記録「Lean の受理は実入口まで読む」）で確かめてから入れる。
   - 見込み: classes-300 は 45 → 39〜40 ms、higher-0-300 は 33 → 30〜31 ms 程度（開始の版の近く）と見る。order-*-candidates の増分の一部（R40.39 の分）も戻る。
   - 作業量: 1〜2 時間と試験。
2. 1 と別に、同じ本体の義務の文脈の写しを、文脈の位置ごとに一度だけ作って義務の間で使い回す。
   - 見込み: 値の項が行き先の篩に必要な義務（1 で省けないもの）にも効く。作業量 3〜4 時間。1 で足りるなら不要。

### 直さない場合の影響

型クラスのメソッドをリテラルや変数で呼ぶ形（`Trait.Show.show(x)`・`Trait.Order.compare(…)`）と、値と lambda を混ぜて渡す高階の関数の呼び出しが多い本体の検査が、呼び出し一つあたり数 µs〜20 µs 遅くなる。300 個並べた入力で 2〜6 ms（7〜13%）である。

## 4. order-string/map/record-candidates と、全体に薄く乗る増分

一つの単位に集中しない。検査の時間（order-string-candidates）は、R40.39 で +0.4、R40.08 で +0.7、R40.36 から R40.28 の終わりまでで +0.9 ms 増え、合わせて +2.4 ms（約 14%）である。run の差（20.7 → 22.7 ms）もほぼ検査の差であり、8 要素の List.map の実行の差は小さい。空の入力の検査も 7.7 → 8.3 ms（約 0.6 ms）増えており、全行に薄く乗る増分は、標準の宣言と本体の篩の付いた署名が増えたことによる検査の固定の費用と見る（分けて測っていないので見立て）。

直し方は、3 の候補 1（値の項付きの近道）と 2 の候補 1（述語の共有）が、この増分の一部にも効く見込みである。専用の対策は勧めない。

## 推す順と見込みのまとめ

| 順 | 候補 | 対象の行 | 見込み | 作業量 |
|---|---|---|---|---|
| 1 | 値の項を持つ義務にも forget の近道を広げる | classes-300、higher-0-300、order の一部 | ほぼ開始の版へ戻る | 1〜2 時間 |
| 2 | 篩型の述語の共有（`Rc`/`Arc`） | interval-range、篩を使う検査の全般 | range-256 で 119 → 65〜75 ms | 3〜5 時間 |
| 3 | リストの頭の先頭の葉のずれで tail を O(1) に | runtime-list-short、tail で辿る利用者のプログラム | 53 → 28〜30 ms | 5〜8 時間（ヒープの検査を含む） |
| 4 | 義務の判定の結果を覚える | interval-range | 2 と合わせて 55〜65 ms | 2〜3 時間 |

## 未取得と限界

- VM の実行の命令数は、数える仕組みが無いので取っていない。
- 段の時間（load_parse・resolve・typeck）は compare の補助バイナリのビルドが失敗していて取れていない（short の記録の unavailable_probes と同じ）。検査の段と実行の段は、`check` と `run` の外側の時間の差で分けた。
- 見込みの数値は、プロファイルの増分の割合から引いたものであり、実装して測るまでは確かでない。
- 測定の記録（スクリプト・派生の入力・プロファイル）は scratchpad に置いた一時のものであり、改造のディレクトリへは写していない。
