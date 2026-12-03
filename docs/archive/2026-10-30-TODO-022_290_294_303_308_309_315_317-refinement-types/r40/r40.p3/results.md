# R40.P3: List.tail を O(1) にする（リストの頭に先頭の葉の中のずれを持たせる）

2026-11-20。担当は Claude（Opus 5.5、サブエージェント）。作業場所は git worktree `<repo>`、ブランチは `m014/r40.p3`、基準 B_WORK は `7ca3d39e081cf5846ab7f7a02e3a3a683d10b05f` である。開始時の HEAD は B_WORK と一致し、差分は空であった。git の書き込み操作は行っていない。

## 状態と範囲

設計者の決定（2026-11-20、改造の plan.md）に従い、リストの頭に先頭の葉の中のずれを持たせて `List.tail` を O(1) にした。標準の本体の字面（`mapFrom`・`filterFrom` 等）、篩の検査、Lean は変えていない。組込みの map で閉包を呼ぶ案と、添字の本体へ戻す案は採っていない。

読んだもの: 依頼文、`r40/perf-r40-findings.md`、スキル `benchmark`・`test-audit`、`tools/bench/compare/README.md`、設計書 02-09「メモリの管理」、03-06「List の内部の表現」、AGENTS.md の「実装の規約」「テストの運用」、`runtime/list.rs`・`runtime/list/rrb.rs` の全体と、リストの値を読む側（`runtime/equal.rs`・`runtime/map/keys.rs`・`runtime/assert.rs`・`refinterp/convert.rs`・`external/convert.rs`・`runtime/heap/builders.rs`）。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/runtime/list.rs` | 頭に5欄目（先頭のずれ）を足し、全ての操作をずれに合わせた（下の「操作の一覧」）。`parts` がずれを返し、`exact_parts`（ずれを落とした根と末尾の葉）と `total_len` を足した。`slice` に、末尾まで残し最初の葉の中で始まる切り出しの共有の経路を足した（`tail` はこの経路を通る）。モジュールの先頭のコメントを改めた。試験 `repeated_tails_share_nodes_and_match_vec` を足し、試験の補助 `oversized_head`・`assert_valid_tree` を5欄とずれに合わせた |
| `crates/benitoite/src/runtime/list/rrb.rs` | `first_leaf_size`（最も左の葉の要素数を、左の境界の道筋を辿るだけで求める。作業用の領域を確保しない）と `WIDTH_U32` を足した。`Cursor` に最初の葉で読み飛ばす数 `skip` を足した |
| `docs/design/03-interop/03-06-stdlib.md` | 「List の内部の表現」に先頭のずれの項を足し、不変条件の表の一つ目の行を「木と末尾の葉の要素の数の和は、長さと先頭のずれの和である。先頭のずれは最初の葉の要素の数より小さい」に改めた。見出しは変えていない |
| `r40/r40.p3/results.md` | 本記録 |

## 設計

頭の欄を `[長さ, 根のシフト量, 根（空なら Unit）, 末尾の葉, 先頭のずれ d]` とした。d は、木と末尾の葉を順に並べた列（以下「下の列」）の先頭から隠す要素の数である。

- 長さ（欄0）は隠した後の要素の数とする。下の列の長さは「長さ + d」であり、木の大きさ + 末尾の葉の大きさに等しい。
- d は最初の葉（根があれば根の最も左の葉、なければ末尾の葉）の要素数より小さい（よって 31 以下）。`parts` は毎回 `d < 32` と長さの和を確かめ、最初の葉との比較は `head` の `debug_assert!` と、それを使う `slice` の経路で確かめる。添字を読むたびに左の道筋を辿らないためである。
- `tail`（= `slice(list, 1, 長さ)`）は、下の列の位置 `start + d` が最初の葉の中にあれば、根・末尾の葉を共有して d だけを変えた頭を一つ作る。最初の葉を使い切る位置（`start + d` = 最初の葉の大きさ）では従来の `rrb::cut` で左の境界の道筋を写してその葉を落とし（葉の要素の写しは無い）、d = 0 にする。根が一枚の葉だけなら、その葉を落として末尾の葉だけの頭にする（写しは無い）。
- 書き出した値（空でないリストの頭）は全て d を持つ。空のリストは従来どおり `Value::EmptyList` である。

理由: 頭だけを作る経路にすると、tail 一回の確保がヒープの対象一つ（頭）になり、木と葉を写す費用は葉の大きさ（32）の回数に一回になる。d を最初の葉の中に限るので、隠した要素で回収されずに残るのは 31 個までである。

## 操作の一覧

「下の位置」は d を足した位置である。

| 操作 | ずれの扱い | 結果の d |
|---|---|---|
| 長さ `len` | 欄0（隠した後の長さ）をそのまま返す | — |
| 添字 `get`（`List.head` は `get(0)`） | 下の位置 `i + d` を引く | — |
| `tail` | `slice(1, 長さ)` の共有の経路。最初の葉の中なら頭だけを作り、使い切るときだけ cut | 最初の葉の中なら `d + 1`、使い切ったら 0 |
| 切り出し `slice`（`List.take`・`List.drop` 等） | 下の位置 `start + d`・`end + d` で切る。末尾まで残し、最初の葉の中で始まるときは共有の経路 | 共有の経路は `start + d`、他は 0（cut は正確な範囲を作る） |
| 追加 `append` | 右端（末尾の葉、または `push_leaf` の右の道筋）だけを変え、最初の葉を縮めない（根が無ければ末尾の葉が広がるか根になる） | d を保つ |
| 連結 `concat`（`List.concatenate`） | 境界の葉の要素を詰め直すので、`exact_parts` で両辺の d を落としてから結ぶ（d のある辺だけ、最初の葉の残りと左の道筋を写す） | 0 |
| 先頭への追加 `prepend` | `concat(一要素, list)` なので、list の d を落としてから結ぶ | 0 |
| 構築（`from_values`・`from_iter_exact`・`TryListBuilder`・`ListBuilder.copy`） | 新しい頭を作る | 0 |
| 走査 `cursor`・`to_vec` | `Cursor` が最初の葉に入るときに d 個を読み飛ばす。d が葉に収まらなければ要素を黙って落とさず `Stop::Internal` | — |
| 等値（`runtime/equal.rs`）・鍵の順（`runtime/map/keys.rs`）・`List.contains`・`List.sort` | `len` と `cursor` だけで読む。頭の欄を直接読まない | — |
| Show・表示（`runtime/assert.rs`） | `cursor` で読む | — |
| ハッシュ | 言語の値のハッシュの関数は処理系に無い（Map と Set の鍵は順序の比較で扱う）。等値の共有の記憶（`runtime/equal.rs` の `SharedPairs`）は、比べた頭の対象の識別の組を覚えるだけで、頭の欄を読まない | — |
| 書き出し・変換（`external/convert.rs`・`external/typed.rs`・JSON・CSV・参照インタプリタの `refinterp/convert.rs` 等） | `len`・`get`・`cursor`・`to_vec` で読む | — |
| GC のマーク | 頭は普通の欄の対象（`FieldsKind::ListNode`）であり、ヒープの子の走査が全ての欄を辿る。d は `Value::Int` で指す先を持たない。隠した要素も最初の葉の欄なので印が付く | — |
| 参照カウントの解放の連鎖 | 処理系は参照カウントの方式を持たない（設計書 02-09「メモリの管理」）。解放はマーク・スイープだけで、頭の形に依らない | — |
| `is_list` | 頭の欄の数を 4 から 5 に改めた | — |

ずれの外の読み手は無い。リストの頭の欄を `runtime/list.rs` の外で読む箇所は、`git grep` で `ListNode` と `list::` を探して確かめた（`ListNode` を名指すのは種類の判定と、比較できない値の拒否だけ）。したがって、要素の並びが同じリストは、d の値や木の形によらず、等値・順序・表示で区別されない。

## ヒープの不変条件

確保・回収・ポインタの生存・根・書き込みの障壁の不変条件は変えていない。

- 確保: 頭は従来と同じ公開の層の `alloc_fields` で作る。欄が一つ増え、頭一つが 8 バイト（Slot 一つ分）大きくなる。
- 回収・ポインタの生存: 頭・内部ノード・葉は作った後に変えない。新しい頭は既存の根・末尾の葉を指すだけであり、欄の子の走査で辿られる。
- 根: VM の根の扱いは変えていない。
- 書き込みの障壁: 既存の対象を書き換えないので、障壁を通る書き込みは増えていない。
- `unsafe`: 足していない。`runtime::heap` は変えていない。

保持の量の変化（不変条件ではない）: tail で辿る途中のリストは、隠した最大 31 個の要素を最初の葉に残す。


## check-heap.sh の見込み（実行の前に記す）

`scripts/check-heap.sh` は、Miri（nightly）で `runtime::heap::` と `vm::miri_tests::` を二構成、heap-verify で `runtime::heap::` の到達可能性の比較を 20000 列走らせる。台本の先頭のコメントは全体を 10 分以内に収めるとする。Miri の sysroot と依存を作り直す場合を含め、見込みは 10〜15 分とする。この作業は `runtime::heap` を変えていないので、対象を絞らずに全体を走らせる。20 分を超えたら止めて報告する。

## 試験と検査

基準のコミットは B_WORK（`7ca3d39e081cf5846ab7f7a02e3a3a683d10b05f`）、手元（Apple Silicon の macOS）で行った。別の作業木で P1・P2 の担当が並行して動いていたので、負荷（load average）を添える。

| 検査 | コマンド | 終了 | 外側の時間 | 件数・注記 |
|---|---|---|---|---|
| 既定の lib 全件と関係する統合試験 | `cargo test -p benitoite --lib --test runtime_builtins --test golden --test random_programs` | 101 | 300 秒 | lib 2126 成功・33 無視、golden 2 成功。`random_differential` だけが時間の予算（60 秒）の超過で失敗した（79.8 秒、反例 0 件、load 約 11）。Cargo がここで止めたので runtime_builtins は次の行で走らせた |
| 同（残り） | `cargo test -p benitoite --test runtime_builtins` と `cargo test -p benitoite --test random_programs` | 0・0 | 7 秒・60 秒 | runtime_builtins 35 成功、random_programs 7 成功（59.5 秒、load 4〜7） |
| heap-verify の lib と関係する統合試験 | `cargo test -p benitoite --no-default-features --features gc-mark-sweep,heap-verify --lib --test runtime_builtins --test golden --test random_programs --no-fail-fast` | 101 | 420 秒 | lib 2133 成功、golden 2、runtime_builtins 35 成功。`random_differential` だけが時間の予算の超過で失敗した（69.5 秒、反例 0 件、load 9〜12） |
| gc-stress の lib と関係する統合試験 | 同じ指定の機能を `gc-mark-sweep,heap-verify,gc-stress` に | 0 | 1437 秒 | lib 2133 成功、golden 2、random_programs 7、runtime_builtins 35 成功。下の「計画からのずれ」1 |
| 足した試験の gc-stress の時間 | `cargo test -p benitoite --no-default-features --features gc-mark-sweep,heap-verify,gc-stress --lib runtime::list` | 0 | — | 7 成功・4 無視、8.6 秒（足した試験を含むリストの試験の全体） |
| ヒープの検査 | `scripts/check-heap.sh` | 0 | 668 秒 | Miri（mark-sweep）59 成功、Miri の対象ごとの確保 52 成功、到達可能性の比較 20000 列 51 成功。見込み（10〜15 分）の中に収まった |
| fmt | `cargo fmt --all --check` | 1 → 0 | — | 足した試験の一行の整形だけを直して（`rustfmt`）、再実行で 0 |
| clippy（既定） | `cargo clippy -p benitoite --lib --tests --examples --no-default-features --features gc-mark-sweep` | 0 | — | 警告なし |
| clippy（heap-verify） | `cargo clippy --workspace --all-targets --no-default-features --features gc-mark-sweep,heap-verify,alloc-stats` | 0 | 45 秒（二つの clippy の合計） | 警告なし |
| release と alloc-stats のビルド | `cargo build --release --locked -p benitoite`、同 `--features alloc-stats --target-dir target/alloc-stats` | 0 | 81 秒 | 性能の測りに使った |

`random_differential` の失敗は、どの構成でも反例 0 件の時間の予算の超過だけであり、負荷の低いときの既定の構成の再実行で通った（59.5 秒）。この試験は R40.34・R40.41 でも予算の超過が既知である。

足した試験 `runtime::list::tests::repeated_tails_share_nodes_and_match_vec` は、既定の構成で 2.3 秒である。修正の前の形（`slice` の共有の経路を外した版）で、確保の上限の表明が `463242 allocations for 100000 tails` で失敗することを確かめてから戻した。修正の後は 100000 回の tail で 108230 回（一回あたり 1.08 回）である。

`scripts/check.sh --level work` は取りまとめが割り当てるので実行していない。

## 性能の前後

### 時間（CLI の外側の時間の中央値、`BENITOITE_DEV_IO_MODE=direct`）

台本は調べの台本（`perf/t.py`）に、この作業用の `perf/measure-p3.sh` を足して使った（scratchpad の一時のもの）。入力は short の `runtime-list-short` の入力そのものと、調べの派生の入力（`mapOnly.bnt`：10 万要素の `List.map` だけ、`tailOnly.bnt`：利用者の関数が `List.tail` で 10 万回再帰する形、`getOnly.bnt`：`List.get` で 10 万回辿る形）、ベンチマークの `tools/bench/programs/list.bnt`（150 万要素。runtime-list-short と同じ本体）である。版は R40 の開始 `922bfdd7b`（compare の既存のビルド）、基準 B_WORK（`7ca3d39e0`、この作業木で同じ指定でビルド）、変更の後（未コミット）。三つを続けて測り、load は 3〜5 である。

| 行 | 標本 | R40 の開始 922bfdd7b | 基準 7ca3d39e0 | 変更の後 | 基準→後 |
|---|---|---|---|---|---|
| runtime-list-short（10000）run | 9 | 25.9 ms | 53.7 ms | 31.4 ms | −42% |
| runtime-list-short（10000）check | 5 | 11.2 ms | 12.7 ms | 12.9 ms | 変わらない |
| runtime-list-short（100000）run | 5 | 148.0 ms | 514.8 ms | 192.6 ms | −63% |
| `List.map` 10 万要素（mapOnly） | 5 | 76.6 ms | 264.4 ms | 100.7 ms | −62% |
| 利用者の `List.tail` の再帰 10 万回（tailOnly） | 5 | 198.2 ms | 194.5 ms | 37.5 ms | −81% |
| `List.get` の添字 10 万回（getOnly） | 5 | 30.7 ms | 30.5 ms | 30.1 ms | 変わらない |
| ベンチマーク list（150 万要素） | 3 | 2357.7 ms | 10535.4 ms | 3287.3 ms | −69% |

runtime-list-short（10000）は、見込み（28〜30 ms）より少し遅い 31.4 ms で、開始の版より 5.5 ms 遅い。そのうち 1.7 ms は検査の時間の差（R40 の他の単位の分。P1・P2 の対象）であり、実行の分は開始の版の約 14.7 ms に対して約 18.5 ms である。残りの差は、標準の本体が要素ごとに `get` 一回の代わりに `head` と `tail` の二回の組込みの呼び出しをし、`Option.Some` を二つと頭を一つ作るためである（下の確保の回数の差と合う）。これは本体の字面から来る費用であり、表現の変更では消せない。

### 確保の回数（alloc-stats のビルド、`BENITOITE_DEV_ALLOC_STATS=1`）

R40.08 の前の版 `0c5fa44b5`（調べで作った alloc-stats のビルド。R40 の開始の代わり）、基準、変更の後を比べた。

| 入力 | 0c5fa44b5（R40.08 の前） | 基準 7ca3d39e0 | 変更の後 |
|---|---|---|---|
| `List.map` 10 万要素（mapOnly） | allocations=311650、allocated_bytes=55466464、collections=12 | allocations=874892、allocated_bytes=244743424、collections=57 | allocations=519880、allocated_bytes=82127776、collections=19 |
| 利用者の `List.tail` の再帰 10 万回（tailOnly） | 566475、191754944、45 | 566475、191754944、45 | 211463、25939296、6 |
| runtime-list-short（100000） | 565342、88238304、20 | 1691826、466792224、109 | 981802、139960928、32 |
| runtime-list-short（1500000） | 8523599、1342467200、28 | 27276887、8985199936、185 | 14828403、2179624128、45 |

10 万要素の map の確保は、基準の 874892 回から 519880 回（−41%）、確保の量は 245 MB から 82 MB（−66%）になった。R40.08 の前（311650 回）との差の約 21 万回は、要素あたり約 2 回（`head` の `Some`、`tail` の `Some` と頭。以前の `get` の形は `Some` 一つ）であり、本体の字面から来る。tail 一回の確保は約 4.6 回から約 1.1 回に下がった。

### short

compare は状態をコミットの完全 ID から `git archive` でビルドし（`tools/bench/compare/README.md`「ビルドと機能の違い」）、`--import-build` もコミットとバイナリの照合を要するので、作業木の未コミットの版は測れない。short は取りまとめがコミットした後に、R40 の開始 `922bfdd7b` と比べて測る。

## test-audit の四つの問い

足した試験は `runtime::list::tests::repeated_tails_share_nodes_and_match_vec` 一件である。既存の試験は、補助の `oversized_head`（頭を5欄に）と `assert_valid_tree`（木と末尾の葉の和を長さ + ずれで比べ、ずれが最初の葉より小さいことを表明）を表現に合わせて直しただけである。

1. **守る振る舞い・不変条件・契約**: `List.tail` を繰り返して長いリストを辿るとき、tail ごとのヒープの確保が定数（頭一つと、32 回に一回の道筋の写し）であること。先頭のずれを持つ値への `get`・`append`・`prepend`・`concat`・`slice`（末尾まで残す・残さない）と走査が `Vec` のモデルと一致し、元の値と途中の値が変わらないこと。
2. **捕まえる退行**: tail が再び毎回 cut で道筋と葉を写す退行（修正の前の形で `463242 allocations for 100000 tails` として失敗することを確かめた）。ずれを足し忘れる・二重に足す、最初の葉を使い切る境界の誤り、連結で隠した要素が戻る、走査が隠した要素を出す退行は、要素の照合で失敗する。
3. **既存の試験が捕まえない理由**: 既存の無作為の試験（`operations_match_vec_and_keep_previous_lists`・`boundary_operations_match_vec_and_preserve_shared_inputs`）は tail を数回しか連ねず、確保の量を見ない。最初の葉を何度も使い切る長い tail の連なりと、その途中の値への各操作に届かない。契約の持ち主はリストの公開の関数（07-03「持ち主の境界」の永続コレクション）なので、`runtime::list` の試験に一件を置いた。
4. **本番に要らない差し込み口**: 要しない。公開の関数と、既存の試験が使う `Heap::stats` と `parts`（同じモジュールの非公開の関数）だけを使う。

規模は、Miri で 200、gc-stress で 5000、既定で 100000 要素である。既定で 2.3 秒なので長い試験にはしていない。

## 共通の指示の grep

`git diff 7ca3d39e081cf5846ab7f7a02e3a3a683d10b05f -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'` の出力は14行であり、全てが `runtime/list.rs` の試験のモジュール（`#[cfg(test)] mod tests`）の行である（足した試験の `unwrap`・`unwrap_or(Value::EmptyList)`・`continue;` と、`assert_valid_tree` の `unwrap`）。本番のコードには該当が無い。`unsafe`・`#[allow]`・`as` の変換・大域の状態は足していない。本番のコードの新しい関数（`first_leaf_size`・`exact_parts`・`total_len`）はループで下り、再帰しない。

## 計画からのずれと申し送り

1. **一つのコマンドが 20 分を超えた**: gc-stress の構成の lib と関係する統合試験を一つのコマンドにまとめたところ、1437 秒（約 24 分。lib 766 秒、golden 528 秒）かかった。超えたことに気付いたのは終わった後であり、全て成功している。次からは lib と統合試験を分けて走らせる。
2. **`random_differential` の時間の予算**: 上の「試験と検査」のとおり、負荷の高いときに反例 0 件で予算を超えた。既知の事象であり、この作業の変更とは関係しない（検査の時間が主で、リストの表現に依らない）と見るが、変更の前後で同じ負荷の比較はしていない。
3. **ディスクの空き**: 試験の途中で空きが 29 GB に下がったので、この作業木の `target/debug/incremental`（9.6 GB、作り直せる増分の生成物）を消した。終わりの空きは 36 GB である。
4. **残る差**: runtime-list-short（10000）の実行は開始の版より約 4 ms 遅いままである。標準の本体の `head`・`tail` の形が要素ごとに作る `Option.Some` と組込みの呼び出しの分であり、表現では消せない。設計者の決定で本体の字面を変えないので、直していない。
5. **short は未実施**: 上の「short」のとおり、取りまとめがコミットした後に測る。
6. **設計書**: 03-06「List の内部の表現」を改めた（見出しは変えていない）。02-09「メモリの管理」は変える点が無い。
