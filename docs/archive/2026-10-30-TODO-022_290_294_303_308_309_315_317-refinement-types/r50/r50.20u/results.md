# R50.20u 比較の道具の入れ子の上限と応答器のメモリ

2026-11-26。ブランチは `m014/r50.20u` である。設計者の指示で、比較の道具の見直しは R50 と並行して進め、R50 の完了条件にしない（[応答器の常駐メモリを減らす方式の検討](answerer-reduction.md)の末尾）。本書は、`san_benito`（`b7943367c783b56e2657837e0bc4cebff36355de`）の取り込み、入れ子の上限の案 A と方式 1＋2 の実装、測り直し、方式 3 の試作の記録である。調査の経緯は [入れ子の上限の調査](investigation.md)、[応答器の常駐メモリの調査](answerer-memory.md)、[減らす方式の検討](answerer-reduction.md) にある。

実行は mpgz690edgew で行った。作業用に、全比較の担当の作業木を元にした clone（ホームの下の `src/benitoite-m014/r50u-impl/wt`。元の置き場を外し、作業のブランチを bundle で取り込んだもの）を作った。全比較の担当の作業木の中身と `target/fconn5`・`target/fconn6` は変えていない（Lean のビルド済みの `surfaceCheck` と F-CONN 6 の記録は読むだけにした。作業末の検査の前に、`formal/.lake` を作業の clone へ写した）。応答器・formal-check・Lean は、起動するたびに `systemd-run --user --scope -p MemoryMax=… -p MemorySwapMax=0` の下で起動した。

前の調査の置き場（ホームの下の `src/benitoite-m014/r50u-nest/`）は、この作業を始めたとき既に無かった。消したのはこの作業ではない（同機の空きは 412 GB から 1.2 TB に増えていた）。入力と台本は、記録の `evidence/` から作り直した。

## 取り込み

`git merge --no-ff b7943367c783b56e2657837e0bc4cebff36355de` は衝突なく済んだ（`6f9196e69899392527ec014d8282092573561a96`）。変える対象の 4 ファイルは、取り込みで変わっていない。

## 実装

コミットは `4e7c849d159c52ec90ad39d234ede5a69e8d4a92` である。処理系の本番の検査は変えていない。変えたのは比較の道具（機能 `formal-exchange` の中）だけである。

| ファイル | 変えた関数・型 | 行数（増・減） |
|---|---|---|
| `crates/benitoite/tests/desugar_export/proof_query_corpus.rs` | `MAX_DEPTH`（256 → 4,064）、`parse`（`pub(crate)` に）、`Deep`（新規。積み重ねで解放する入れ物） | 34 行の変更 |
| `crates/benitoite/tests/desugar_export/proof_queries.rs` | `answer_to`（新規。応答を一件ずつ書く）、`answer`（試験だけの包み）、`Solved`（新規。`summary`・`into_value`・`write`）、`write_bytes`・`write_json`（新規）、`parse`（深さを制限した読者へ）、`select`（複製せず抜き取る）、`Bundle::read`・`Bundle::row`・`Bundle::solve`・`proved`・`unsuccessful`（`Solved` を返す）、試験 3 件（新規 2・改訂 1） | 319 行の変更 |
| `crates/benitoite/src/cli/formal_check/cycle.rs` | `compare` の応答の段（一件ずつファイルへ書き、証拠は行の要約と参照に）、`DigestWriter`（新規）、`Artifact::json`・`read_json`（深さを制限した読者へ）、`text::SHORT_WRITE`（新規） | 84 行の変更 |
| `crates/benitoite/examples/answer_proof_queries.rs` | `run`（一件ずつ書き、失敗したら書きかけの文書を消す） | 31 行の変更 |

### 入れ子の上限（案 A）

読者の上限は 4,064 である。構文解析器の AST の深さの上限 1,000（設計書 02-03「入れ子の深さ」）に、AST の一段あたりの容器の段の数の最大 4（`else if` の連なり。[入れ子の上限の調査](investigation.md)の「形ごとの深さの増え方」）を掛け、文書と定義の枠の分として 64 を足した。この関係は試験 `nesting_limit_covers_the_syntax_limit` が確かめる。Lean の報告・照会の索引・照会・証明書と、応答器が読む builtins・stdlib・照会も、同じ読者で読むようにした（serde_json の既定の上限 128 を使わない）。

深い値の解放と複製は、serde_json の値では深さだけ再帰する。そのため、上限ちょうどの corpus の試験（`corpus_nesting_limit_reaches_proof_solver`、4,063 段）は、最初の版では既定の試験のスレッドのスタックを溢れた。応答器が corpus の入力を複製していた（`select(...).cloned()`）ことと、文書を再帰で解放していたことが原因である。入力を文書から抜き取り、深い文書を積み重ねで解放する `Deep` に入れて、スレッドのスタックを変えずに通るようにした。

### 応答の書き出し（方式 1＋2）

応答器は、証明した照会の操作列を `Vec<Action>` のまま持ち、応答を一件解くごとに書き出して捨てる。応答の欄は名前の順に書き、`actions` は他の欄より前に来る。書いたバイト列は、同じ欄を持つ JSON の値の直列化と同じである（試験 `streamed_responses_match_the_json_value_serialization`）。formal-check は、応答を `answers-N.json` へ一件ずつ書き、大きさと SHA-256 を書きながら数える（`DigestWriter`）。証拠 `evidence` には、応答の全体の代わりに、行ごとの要約（`path`・`index`・`candidate`・`status`・`reason`・`usedOperations`）と応答の文書の参照（`responsesFile`）を残す。交換の形式（`proofResponses` 版 1）は変えていない。

## 応答のバイト単位の一致

| 比べたもの | 件数 | 結果 |
|---|---|---|
| 元の応答器（取り込みの版の release）と直した応答器の応答。n=8・16・todo-handler | 3 | 3 件とも同じ |
| 直した応答器の todo-handler の応答と、F-CONN 6 の記録の応答 | 1 | 同じ |
| F-CONN 6 の記録の応答（`target/fconn6/merged` の `program/response-*.json`。大きい順の 5 件と、残りから乱数の種 20261126 で選んだ 25 件） | 30 | 30 件とも同じ（[evidence/fconn6-compare.tsv](evidence/fconn6-compare.tsv)） |
| F-CONN 6 の記録の一括の照会の応答（`surface-all-0034/input-0000/batch/response-0-0.json`） | 1 | 同じ |

比べた台本は [evidence/compare_fconn.py](evidence/compare_fconn.py) である。

## 測り直し

応答器は release の example を、`MemoryMax=16G` の下で走らせた（[evidence/measure3.sh](evidence/measure3.sh)）。入力は [応答器の常駐メモリの調査](answerer-memory.md) と同じ `refined-bind-n` の Lean の周回 0 の照会と、todo-handler（F-CONN 6 の記録の入力）である。

| 入力 | 直す前の常駐量 | 直す前の時間 | 直した後の常駐量 | 直した後の時間 | 応答の大きさ |
|---|---|---|---|---|---|
| n=8 | 811 MB | 0.46 秒 | 69 MB | 0.18 秒 | 24.1 MB |
| n=16 | 2.79 GB | 1.44 秒 | 81 MB | 0.53 秒 | 84.1 MB |
| n=32 | 12.3 GB（前の調査） | 6.36 秒（前の調査） | 124 MB | 2.18 秒 | 375 MB |
| n=64 | 16 GB を超える（前の調査の見込みは約 70 GB） | — | 292 MB | 11.90 秒 | 2.08 GB |
| todo-handler | 1.82 GB | 0.94 秒 | 64 MB | 0.34 秒 | 50.8 MB |

formal-check 全体（Lean を含む。`/usr/bin/time` の最大常駐量は子のプロセスを含む）は次のとおりである。

| 入力 | 直す前 | 直した後 |
|---|---|---|
| n=8 | 1.62 GB、11.8 秒、道具の失敗（証明書の読み込みが serde_json の上限 128 を超える）、出力 24.2 MB | 0.67 GB、11.1 秒、受理、出力 0.42 MB |
| n=16 | 5.58 GB、65.1 秒、Lean の周回 1 が 60 秒で打ち切り、出力 84.6 MB | 1.31 GB、61.9 秒、同じく打ち切り、出力 0.44 MB |

直した後の最大常駐量は Lean の周回 1 の分（n=8 で 0.67 GB、n=16 で 1.42 GB。[減らす方式の検討](answerer-reduction.md)）とほぼ同じで、応答器の分は残っていない。

## 上限で止める仕組みの案（実装していない）

（この節は方式 3 の前の案である。方式 3 の後の値から作り直した案は「上限の値の案（方式 3 の後の値から）」にある。）

直した後の応答器の常駐量は、照会の文書の大きさの分（n=64 で 292 MB）だけになり、操作の数にほとんどよらない。上限は、Lean の再検査の時間と応答の文書の大きさで決める案を推す。

- 操作の合計の上限: formal-check の Lean の一周回は 60 秒で打ち切る。元の応答では、周回 1 は操作 54 万で 9.6 秒、186 万で 77 秒だった。60 秒に収まるのは 150 万前後と見込む。F-CONN 5・6 の最大は 122 万である。案は二つある。(1) formal-check と全比較で同じ 250 万（F-CONN の最大の約 2 倍、応答の文書で約 110 MB）。(2) formal-check は 150 万、全比較は 250 万。超えたら、応答の文書を書き終える前に止める。formal-check では `stopped`（理由に上限と数を書く）、全比較では承認の無い差として部分を失敗させる。
- 実行器のメモリの上限: 応答器 2 GB（直した後の最大の約 7 倍）、Lean 8 GB（周回 1 の最大 1.42 GB の約 5 倍）。全比較の記録の `memoryLimitBytes` に上限を、`peakRssBytes` に `wait4` の `ru_maxrss` を書く。
- 方式 3 を入れたときは、操作の数が束縛の数に比例する量になるので、上限を見直す。

## 方式 3 の試作

### 葉の算術だけを絞る形（効果が小さかった）

最初に、持ち上げの要らない形として、葉の算術（`search` の葉の `close_branch`）に渡す事実を、否定した目標から鍵で辿れるものに絞って先に試す形を試した（[evidence/patch_leaf.py](evidence/patch_leaf.py)）。事実の位置と鍵の表は元のままなので、証明書は元の前提に対するものになる。結果は、n=64 の応答が 2.08 GB から 1.82 GB になっただけだった（深さ 2。深さ 1 では逆に増えた）。手数の大半は葉の算術ではなく、全ての前提を読むことと、前提の数だけの幅を持つ係数の列（鍵の表は前提ごとの鍵を重複を含めて並べるので、係数の列の長さが前提の数に比例する）を事実ごとに読むことに使われている。

### 前提を絞って解き、証明書を持ち上げる形

次に、照会の前提を目標の変数から深さ 2 まで辿って絞って解き（[evidence/patch_slice.py](evidence/patch_slice.py)）、できた証明書を元の前提に対する証明書に直した（[evidence/lift_answers.py](evidence/lift_answers.py)。Python の試作）。持ち上げは次の三つである。

- 証明書の先頭の `consume` の連なりは、前提の連言（右に入れ子の `and`）の節と前提の原子を順に読む。元の前提の連言の形に組み直し、捨てた前提は `discardTodo` で飛ばす。前提の原子を読む節の数は、`le`・`lt` で 1、`eq`（二つの不等式の連言になる）で 3 である（実際の証明書の先頭の節の数と一致することを確かめた）。
- 線形式の係数の列を、元の前提の鍵の表の位置へ移す。鍵の表は、前提の鍵・目標の鍵の順に並ぶ（`formal/Benitoite/Release/Refinement/CertificateData.lean` の `Certificate.keys`）。係数は鍵の最初の位置に置く。
- 事実の番号は変わらない（捨てた前提は事実にならない）。足した節と書いた係数の数だけ、操作列に `work` を足す。Lean は操作列の計上と上限内であることと証明書の検査だけを確かめ、実作業との一致は求めない（`formal/Benitoite/Release/Refinement/ProofContract.lean` の `checkAccounted`）。

扱えるのは、前提が `eq`・`le`・`lt` の原子で、証明書の節が `consume`・`derive`・`closeLinear`・`closeAtom`・`discardTodo` のものだけである。この形の入力の証明した照会は、全てこの範囲だった。

### Lean の受理と時間

formal-check の周回 1 の置き場を残し（[evidence/wrap4.sh](evidence/wrap4.sh)）、応答を持ち上げたものに差し替えて、Lean の周回 1 を打ち切りなしで直接起動した（[evidence/lean_round1.sh](evidence/lean_round1.sh)）。

| 入力 | 証明した照会 | 元の応答: 大きさ・Lean の時間・常駐量 | 持ち上げた応答: 大きさ・Lean の時間・常駐量 | Lean の結果（持ち上げ） |
|---|---|---|---|---|
| n=8 | 16 | 24.1 MB・9.6 秒・0.67 GB | 8.0 MB・2.9 秒・0.46 GB | 受理、拒否した証明書 0 |
| n=16 | 32 | 84.1 MB・77.4 秒・1.42 GB | 16.2 MB・9.1 秒・0.56 GB | 受理、拒否した証明書 0 |
| n=32 | 64 | 375 MB・900 秒で終わらず打ち切り・4.57 GB 以上 | 32.9 MB・39.5 秒・0.80 GB | 受理、拒否した証明書 0 |

Lean は持ち上げた証明書を全て受理した。応答の大きさは束縛の数にほぼ比例するようになった。Lean の時間は大きく減ったが、束縛の数の二乗程度で増え続ける（n=8 → 16 → 32 で 3.1 倍、4.3 倍）。照会と証明書の検査が、前提の数に比例する仕事を照会の数だけ行うためと見込む（分けて測っていない）。n=64 は 60 秒を超える見込みである。

### 方式 3 の案と見込み

- 実装の場所: 応答器（比較の道具）の中で、照会の前提を深さ 2 まで絞って解き、証明できなければ全ての前提で解き直す。証明できたら、Rust の証明書の木の上で持ち上げる（試作の Python の処理を Rust に移す）。持ち上げの仕事は計上器で数える。処理系の本番の検査と証明器は変えない。
- P1 への影響: Lean は全ての前提に対して証明書を検査するので、受理の正しさは変わらない。証明できなければ全ての前提で解き直すので、応答器が証明できる照会は今より減らない。束縛 72 個以上で照会が比較の上限に達する件（P1 違反の候補）は、絞った照会の手数が一定（11,152）なので解ける見込みである。
- 交換の形式: 変えない。ただし応答の中身（証明書と操作列）が変わるので、F-CONN の応答の文書は今と同じにならず、全比較のやり直しを要する。
- 作業量: 応答器の Rust の実装（絞り込み・解き直し・持ち上げ・計上）と試験（持ち上げた証明書が元の前提で検査器を通ること、捨てた前提の数と位置の組み合わせ、`eq` の前提、扱えない形の解き直し）で 1〜2 日。全比較を一度。
- 残る限界: Lean の再検査の時間（n=32 で 39.5 秒、n=64 は 60 秒を超える見込み）。Lean の照会の作り方（範囲の束縛を全て前提にする）は変わらない。

## 方式 3 の実装

設計者の答え（2026-11-26）に従い、方式 3 を Rust で実装した。上限の値は方式 3 の後に測って決める。コミットは `ad9f7e0b38edb635caaec2fab72a543de228b07d` である。方式 1＋2 と案 A のレビュー（RV、中 1・軽 3・情報 2）の処置も同じコミットに入れた（後の「レビューの所見の処置」）。処理系の本番の検査と証明器は変えていない。

| ファイル | 変えた関数・型 | 行数（増・減） |
|---|---|---|
| `crates/benitoite/tests/desugar_export/proof_query_slice.rs`（新規） | `DEPTH`、`plan`・`Plan`（絞り込みの計画）、`linear_atom`・`linear_term`、`lift`（持ち上げ）、`push`、`Parts`、`KeyMap`・`key_map`・`keys`（鍵の表の対応）、`KeyMap::node`・`KeyMap::linear` | 408 行 |
| `crates/benitoite/tests/desugar_export/proof_queries.rs` | `Bundle::solve`（絞った試行の後に全ての前提で解く）、`Bundle::solve_sliced`・`Bundle::solve_full`（新規。`solve_full` は元の `solve` の後半）、`Attempts`（新規。試行の操作列をつなぎ、後の試行の予約の番号をずらす）、試験だけの `answer`（文書の全体の同一性を確かめる）、試験 `sliced_certificate_lifts_to_the_full_premises`・`several_rows_are_written_in_query_order`・`nesting_limit_is_derived_from_the_measured_shapes`（新規・改名）と試験の土台 `depth_fixture` | 369 行の変更 |
| `crates/benitoite/tests/desugar_export/proof_query_corpus.rs` | `MAX_DEPTH` を測った形の最大から導く const 式に（7,064）、`SYNTAX_DEPTH`・`TYPE_DEPTH`・`AST_LEVEL`・`TYPE_LEVEL`・`ENVELOPE` | 28 行の変更 |
| `crates/benitoite/src/cli/formal_check/cycle.rs` | 証拠の欄の名前（`responseSummaries`）、証明書を `Deep` で解放、注（参照の有効な範囲、主スレッドの前提、`DigestWriter` の照合） | 17 行の変更 |

### 解き方

応答器は、前提と目標が全て整数の線形の原子（`eq`・`le`・`lt` で、項が変数・整数・和・符号の反転・定数倍だけ）のときに限り、目標の変数から変数を共有する前提を深さ 2 まで辿って選ぶ。前提が減るなら、選んだ前提だけの照会を証明器（`decide_recorded`）で先に解く。証明できたら、証明書を Rust の証明書の木の上で持ち上げる。

- 先頭の `consume` の連なり（前提と否定した目標の連言、前提の右に入れ子の連言の節、前提の原子。`eq` は不等式二つの連言なので 3 節）を、元の前提の連言の形に組み直す。捨てた前提は `discardTodo` で飛ばす。捨てた前提は事実にならないので、事実の番号は変わらない。
- 線形式（`derive` の期待する式）の係数の列と、`split` の鍵の番号を、元の前提の鍵の表の位置へ移す。鍵の表は `certificate_keys` で絞った前提と元の前提の両方について作り、`KeyTable::lookup` で最初の位置を対応させる。
- 組み直した節の列を `CertificateTree::from_parts` で検査して木にする。補題の葉を持つ証明書や形の合わない証明書は持ち上げない。

証明できないとき、または持ち上げられないときは、全ての前提で今と同じ手順（長さの探索、証明器）で解き直す。絞った試行・持ち上げ・解き直しは、それぞれの計上器で数え、一つの操作列につなぐ。計上器は試行ごとに予約の番号を 0 から振るので、後の試行の破棄の番号を、前の試行までの生成の数だけずらす（`Attempts::append`）。つないだ操作列は、既存の照合（`account`）が一つの計上器で再生して確かめる。絞り込みの対象にならない照会は、操作列も証明書も今と同じになる。

## 方式 3 で確かめたこと

### 試作の持ち上げとの一致

試作（Python）の持ち上げた応答と、Rust の応答を、同じ照会で行ごとに比べた（[evidence/compare_lift.py](evidence/compare_lift.py)）。状態と証明書は全ての行で同じだった。操作の数は Rust が多い（鍵の表の作成と木の検査を数えるため）。

| 入力 | 行 | 状態が同じ | 証明した行 | 証明書が同じ | 操作の数（試作・Rust） |
|---|---|---|---|---|---|
| n=8 | 48 | 48 | 16 | 16 | 180,424・194,040 |
| n=16 | 96 | 96 | 32 | 32 | 362,768・396,912 |
| n=32 | 192 | 192 | 64 | 64 | 733,216・829,152 |

### 証明できた照会の比べ方（方式 3 の最初の版）

方式 1＋2 の応答器（`4e7c849d1`）と方式 3 の応答器の応答を、行ごとに比べた（[evidence/compare_status.py](evidence/compare_status.py)）。測った入力では、前に証明した行は全て証明のままだった。減らないことは構造上は保証されない（後の「証明した行の比べ方」）。

| 入力 | 方式 1＋2 の状態 | 方式 3 の状態 | 証明が減った・増えた | 操作の数（前・後） |
|---|---|---|---|---|
| n=8 | 証明 16・未証明 32 | 同じ | 0・0 | 536,248・194,040 |
| n=16 | 証明 32・未証明 64 | 同じ | 0・0 | 1,860,464・396,912 |
| n=32 | 証明 64・未証明 128 | 同じ | 0・0 | 8,236,768・829,152 |
| n=64 | 証明 128・未証明 256 | 同じ | 0・0 | 45,448,640・1,799,616 |
| n=72 | 証明 134・停止 38・未証明 260 | 証明 144・停止 28・未証明 260 | 0・10 | 51,203,678・2,064,312 |
| n=96 | 証明 134・停止 182・未証明 260 | 証明 192・停止 124・未証明 260 | 0・58 | 51,203,678・2,911,392 |
| todo-handler | 証明 12 | 同じ（応答の文書も同じ） | 0・0 | 1,219,350・1,219,350 |

方式 3 では、束縛 72・96 個の全ての義務について、`bindingMode` が `related` の二つの候補が証明になった（144 = 2 × 72、192 = 2 × 96）。残る停止は、もとから証明できない候補（`ordinary` など）が全ての前提で解き直して上限に達したものである。

### Lean の受理

formal-check（一周回 60 秒で打ち切り）で、方式 3 の CLI を n=8・16・32・64・72・96 に通した（[evidence/fc_run.sh](evidence/fc_run.sh)、[evidence/wrap5.sh](evidence/wrap5.sh)。打ち切りの後に残った子は記録した PID で止めた）。

| 入力 | Rust | Lean | Lean の周回 0・周回 1 | formal-check 全体の最大常駐量・時間 |
|---|---|---|---|---|
| n=8 | 受理 | 受理 | 0.7 秒・2.9 秒 | 0.48 GB・4.0 秒 |
| n=16 | 受理 | 受理 | 0.8 秒・9.2 秒 | 0.59 GB・10.8 秒 |
| n=32 | 受理 | 受理 | 1.3 秒・40.7 秒 | 0.91 GB・43.7 秒 |
| n=64 | 受理 | 周回 1 が 60 秒で打ち切り | 4.1 秒・— | 0.76 GB・66.6 秒 |
| n=72 | 受理 | 周回 1 が 60 秒で打ち切り | 5.3 秒・— | 1.00 GB・68.5 秒 |
| n=96 | 受理 | 周回 1 が 60 秒で打ち切り | 11.8 秒・— | 1.63 GB・77.1 秒 |

周回 1 を打ち切りなし（上限 900 秒）で直接起動すると（[evidence/lean_r1_m3.sh](evidence/lean_r1_m3.sh)）、次のとおりだった。

| 入力 | Lean の周回 1 | 最大常駐量 | 結果 |
|---|---|---|---|
| n=64 | 433 秒 | 1.47 GB | 受理、拒否した証明書 0 |
| n=72 | 410 秒 | 1.66 GB | 判定は受理（`result` は `ok`）、拒否した証明書 0。ただし交換は `failed`・`comparisonStepsExhausted`（下の注） |
| n=96 | 900 秒で終わらず打ち切り | 2.31 GB 以上 | 判定なし |

n=72 の周回 1 は、判定（`result`）は受理だったが、交換の段は `failed`（理由 `comparisonStepsExhausted`）だった。束縛 72 個では、もとから証明できない候補（`ordinary` など 28 行）の応答が、全ての前提で解き直して比較の上限に達した `stopped` になる。Lean はこの停止を交換の失敗として返し、formal-check はこの形を `stopped` に分ける。前の応答器でも同じ候補は停止していた（38 行。うち 10 行は証明できる候補）。P1 違反（Rust は受理、Lean は拒否）にはならないが、比較の行としては受理の一致でなく打ち切りになる。

todo-handler は `main` を持たない package なので formal-check の入口（`main` を要する）に通らない（E0414）。方式 3 の応答は F-CONN 6 の記録の応答とバイト単位で同じなので、Lean の判定も F-CONN 6 と同じである（後の F-CONN 6 の入力の再検査で、受理を確かめた）。

### F-CONN 6 の入力

F-CONN 6 の記録の program の応答のうち、大きい順の 5 件と、残りから乱数の種 20261126 で選んだ 25 件について、その入力の照会に方式 3 の応答器で答え、写しの置き場で Lean の周回 1 の再検査を走らせた（[evidence/recheck_fconn.py](evidence/recheck_fconn.py)、結果は [evidence/fconn6-recheck.tsv](evidence/fconn6-recheck.tsv)）。元の置き場は読むだけにした。

- 30 件とも、Lean は受理し（`rechecked`、拒否した証明書 0）、元の再検査の判定と同じだった。
- 前に証明した行は全て証明のままだった（減った 0、増えた 0）。
- 応答の文書は 29 件で変わった（todo-handler の 1 件だけ同じ）。操作の数は 30 件の合計で 3,439,974 から 3,270,720 になった。F-CONN の入力は前提が少ないので、減り方は小さい。

変わった応答の例（`random-832.bnt`、`surface-all-0052/input-0028`。前提 15 個の照会の一行）: 前は使った手数 24,502・操作 24,502、証明書の節は `consume` 38・`derive` 6・`closeLinear` 2・`cases` 1。後は使った手数 19,136・操作 19,136、証明書の節は `consume` 34・`discardTodo` 4・`derive` 6・`closeLinear` 2・`cases` 1。

### P1 の違反の候補（束縛 72・96 個）

Rust の本番の検査は、束縛 72・96 個の形をどちらも受理する。方式 3 の応答器は、両方で全ての義務の `related` の候補の証明を返すようになった（前は束縛 68 個目以降の義務が比較の上限で停止していた）。Lean は、n=72 で判定を受理（`result` が `ok`）としたが、もとから証明できない候補の停止で交換を `failed`（`comparisonStepsExhausted`）とし、formal-check はこれを打ち切りに分ける。n=96 は周回 1 が 900 秒で終わらず、判定を得ていない。どちらも、Rust が受理して Lean が拒否する形（P1 違反）にはならなかったが、受理の一致も確かめられていない。formal-check の一周回 60 秒の打ち切りの中では、n=64 以上は周回 1 が終わらない。

## 測り直し（方式 3 の後）

（この節の値は、持ち上げた証明書を検査器に通す前の版 `ad9f7e0b3` のものである。通した後の値は「持ち上げの検査の後の測り直し」にある。）

応答器（release の example、`MemoryMax=16G`、[evidence/measure3.sh](evidence/measure3.sh)）。

| 入力 | 方式 1＋2: 常駐量・時間・応答 | 方式 3: 常駐量・時間・応答 | 方式 3 の操作の数 |
|---|---|---|---|
| n=8 | 69 MB・0.18 秒・24.1 MB | 69 MB・0.13 秒・8.7 MB | 194,040 |
| n=16 | 81 MB・0.53 秒・84.1 MB | 81 MB・0.21 秒・17.8 MB | 396,912 |
| n=32 | 124 MB・2.18 秒・375 MB | 124 MB・0.55 秒・37.4 MB | 829,152 |
| n=64 | 292 MB・11.9 秒・2.08 GB | 292 MB・2.57 秒・81.8 MB | 1,799,616 |
| n=72 | 353 MB・13.9 秒・2.35 GB | 354 MB・2.76 秒・94.0 MB | 2,064,312 |
| n=96 | 587 MB・15.0 秒・2.35 GB | 587 MB・4.20 秒・133 MB | 2,911,392 |
| todo-handler | 64 MB・0.34 秒・50.8 MB | 64 MB・0.44 秒・50.8 MB | 1,219,350 |

方式 3 の応答の操作の数は、束縛の数にほぼ比例する（n=32 → 64 で 2.2 倍、64 → 96 で 1.6 倍）。常駐量は照会の文書の大きさの分で、方式 3 で変わらない。Lean の周回 1 の時間は、上の表のとおり n=8・16・32 で 2.9・9.2・40.7 秒、n=64 で 433 秒であり、束縛の数より速く増える。応答の操作の数ではなく、Lean が全ての前提で証明書を検査する仕事が残っていると見込む（分けて測っていない）。

## 上限の値の案（方式 3 の後の値から。実装していない）

（設計者は案 1 の 400 万に決めた。実装は「持ち上げの検査と上限の実装」にある。）

方式 3 の後は、応答器の常駐量はどの入力でも 0.6 GB 以下で、操作の数は束縛の数にほぼ比例する。一方、Lean の周回 1 の時間は操作の数より照会の大きさで決まる（n=32 で操作 83 万・40.7 秒、F-CONN の json-wasm-same で操作 33 万・41.9 秒、todo-handler で操作 122 万・4.5 秒）。操作の数の上限は、Lean の時間の目安ではなく、応答器と応答の文書の大きさの歯止めとして決める案を推す。

- 案 1（推す）: formal-check と全比較で同じ上限 4,000,000 操作（方式 3 の n=96 の 291 万と F-CONN の最大 122 万を上回り、応答の文書で約 180 MB）。超えたら応答の文書を書き終える前に止め、formal-check では `stopped`（理由に上限と数）、全比較では承認の無い差として部分を失敗させる。
- 案 2: formal-check は 2,000,000、全比較は 4,000,000 に分ける。formal-check の 60 秒の打ち切りに合わせる考え方だが、上のとおり Lean の時間は操作の数と結び付かないので、推さない。

## 全比較の実行器のメモリの上限と常駐量の欄（案。今回は入れていない）

`scripts/check/formal_plan.py` は並行の R50.20q が大きく変えているので、今回は変えていない。必要な形だけを書く。

- Linux: 応答器・formal-check・Lean を `systemd-run --user --scope -q -p MemoryMax=<上限> -p MemorySwapMax=0 <コマンド>` で起動する（mpgz690edgew で使えることを確かめた。上限を超えると子は止められる）。上限の案は、応答器 2 GB（方式 3 の後の最大 0.59 GB の約 3 倍）、Lean 8 GB（周回 1 の最大 1.63 GB の約 5 倍）。
- macOS: cgroup が無いので `systemd-run` は使えない。仮想メモリの上限（`ulimit -v`）が効くかは確かめていない。実行器が子の常駐量を `ps -o rss=` で一定の間隔で読み、上限を超えたら止める見張りの方式を推す。
- 欄: `memoryLimitBytes` には起動に付けた上限（バイト）を書く。`peakRssBytes` には、実行器が子を待つときの `os.wait4` の `ru_maxrss` を書く。単位は Linux がキロバイト、macOS がバイトである（各 OS の `getrusage(2)` の説明。Linux の `RUSAGE_CHILDREN` は待った子孫のうち最大のもの）。Linux では 1,024 倍してバイトに揃える。

## F-CONN で確かめる項目（受け入れは R50.20q と一組）

方式 3 で応答の中身（証明書と操作列）が変わるので、受け入れの F-CONN で次を確かめる。

1. 全ての部分の行の判定（受理・拒否・比較不能・除外の数）が F-CONN 6 と同じか、受理が増える側にだけ変わること。証明できる行は減らない（上の比較）が、全件では確かめていない。
2. Lean の再検査で拒否した証明書（`rejectedCertificates`）が全件で 0 であること。
3. 応答器の操作の数と使った手数の合計、`aboveProductionLimit`・`comparisonLimitExceeded` の数の変わり方（集計の欄が変わる）。
4. 応答器の最大常駐量（実行器の欄を入れた場合）と、Lean の周回 1 の時間の変わり方。
5. 応答の文書の深さ（12 × 束縛の数 ＋ 81 程度）が読者の上限 7,064 を超える入力が無いこと。
6. F-CONN 6 で `proved` だった行が `proved` 以外になった数を、行ごとに数えて 0 であること。
7. `aboveProductionLimit` の数の F-CONN 6 からの変化（照会ごとの手数が変わるので変わりうる）。
8. 応答器が操作の合計の上限（400 万）で止めた入力が無いこと（あれば承認の無い差として部分が失敗する）。

## レビューの所見の処置

方式 1＋2 と案 A（`b466c309c`）のレビューの所見を、方式 3 と同じコミットで処置した。

| 所見 | 処置 |
|---|---|
| 中-1 4,064 は測った AST の形だけが根拠 | 型が育つ束縛の連なりを測った。`bind x_k <- [x_{k-1}]` は corpus の深さ `4k + 12`（k=10〜400。束縛 2 段と `List` の型 2 段）、`bind x_k <- Option.Some(x_{k-1})` は `5k + 16`（k=100。束縛 2 段と型構成子の適用 3 段）だった。上限を、AST 一段 4 段 × 1,000 と、型一段 3 段 × 1,000（型の深さの上限。設計書 02-03「入れ子の深さ」）と、枠の 64 段の和 7,064 にし、const 式で導いた。コメントと試験名を「測った形の最大から導いた値」に改め、全ての形の深さを証明したものではないことも書いた。k=990 の二つの形は、Rust の検査だけで 120 秒を超えたので、深さを測っていない。Lean の出力は、方式 3 の後の n=64 で証明書 849 段・報告 12 段、応答の文書は `12n + 81`（n=96 で 1,233）だった。証明書の深さは前提の数とともに増え、構文の上限から導けないことをコメントに書いた。7,064 を超えるのは n≈582 からで、そのときは `JSON nesting exceeds 7064 containers` の理由つきの道具の失敗になり、黙って比較から外れない。上限の試験は、上限の手前で読み、超えた文書を同じ理由で断ることを確かめる |
| 軽-2 `responsesFile` の参照が実行の後に消える | 行の要約の欄の名前を `responseSummaries` にし、参照は実行の中だけで有効であることをコメントに書いた。formal-check の出力は証明書を含まず、`responsesFile` の参照は実行の中だけで有効である |
| 軽-3 試験の不足 | 試験だけの `answer` で、一件ずつ書いた文書の全体と、読み直した値の直列化のバイト列が同じことを確かめるようにした。三行の照会の試験を足した。`MAX_DEPTH` を const 式にした。入れ子の試験のコメントを今の実装（抜き取りと積み重ねの解放）に合わせた。`DigestWriter` は、formal-check のモジュールが試験のビルドに入らない（`lib.rs` の `cfg(all(feature = "formal-exchange", not(test)))`）ので、単体の試験を置けなかった。参照の大きさと SHA-256 は、Lean が応答の索引を読むときに照合し、一致しなければ断る（`formal/Benitoite/Exchange/ProofAnswerData.lean` の `readArtifact`）。n=8・16・32 の formal-check は、この照合を通って受理した。偽の子を使う cli_process の試験は足していない |
| 軽-4 `Deep` が効かない深い値 | 証明書の文書を `Deep` で解放するようにした。Lean の報告と索引は、formal-check の主スレッドで複製・表示・再帰の解放を通る。読者の上限までの深さが主スレッドのスタックに収まる前提をコメントに書いた（試験の 2 MiB のスレッドでは、debug の複製と解放で約 4,000 段を越えられなかった）。深い報告を返す偽の子の試験は足していない。応答器の中の証明書の値（`Solved`）は、方式 3 の後も前提の数とともに深くなる（n=96 で約 1,200 段） |
| 情報-5 同じ鍵の重複を拒否するようになった | 深さを制限した読者は、オブジェクトの同じ鍵の重複を `duplicate JSON object member` で断る。serde_json の既定の読み込みは後の値で上書きしていた。Lean の報告・照会・証明書を読む箇所もこの読者に替えたので、重複を断る |
| 情報-6 強制終了したときの書きかけのファイル | 応答器の example は、失敗したときに書きかけの応答の文書を消す。プロセスが外から強制終了されたときは消せず、書きかけの文書が残る |

## 持ち上げの検査と上限の実装

方式 3 のレビュー（重なし、P1 は損なわれない、中 3・軽 1）と、設計者の決定（2026-11-26。上限は formal-check と全比較で同じ 400 万操作、超えたら書き終える前に止める）に従って直した。コミットは `b196fd8d6d9815cf8587e0b4e91f3e0b51035641` である。実行器のメモリの上限と常駐量の欄は、R50.20q を取り込んだ後の別の単位で入れる（今回は入れていない）。

| ファイル | 変えた関数・型 | 行数（増・減） |
|---|---|---|
| `crates/benitoite/tests/desugar_export/proof_queries.rs` | `Bundle::solve_sliced`（絞った試行に比較の上限の 1/16 を渡す、持ち上げた証明書を検査器に通す、失敗と持ち上げの途中の上限は解き直しへ）、`SLICE_SHARE`（新規）、`answer_to`（操作の合計の上限）、`MAX_RESPONSE_ACTIONS`・`AnswerFailure`（新規）、試験 3 件（新規）と試験の土台 `depth_documents` | 218 行の変更 |
| `crates/benitoite/tests/desugar_export/proof_query_slice.rs` | 試験 4 件（新規。残す前提 0 個、先頭と末尾の前提を捨てる、`split` の鍵と係数の移し、補題の葉） | 159 行の追加 |
| `crates/benitoite/tests/desugar_export/proof_query_corpus.rs` | `TYPE_DEPTH` を `benitoite::typeck::MAX_TYPE_DEPTH` から読む | 5 行の変更 |
| `crates/benitoite/src/typeck/mod.rs` | `MAX_TYPE_DEPTH`（新規。`limits::MAX_TYPE_DEPTH` を `#[doc(hidden)]` で公開） | 4 行の追加 |
| `crates/benitoite/src/cli/formal_check/cycle.rs` | 上限を超えた応答器を理由つきの `stopped` にする | 18 行の変更 |
| `crates/benitoite/examples/answer_proof_queries.rs` | 上限を渡し、超えたら理由を出して失敗で終わる（書きかけの文書は消す） | 15 行の変更 |

### 所見の処置

| 所見 | 処置 |
|---|---|
| 中-1 持ち上げた証明書を検査器に通していない | 持ち上げの計上器の中で `check_certificate(&query.premises, &query.goal, &tree, meter)` を数えて実行し、形の誤りは `Ok(None)`、途中の上限は解き直しへ戻すようにした |
| 中-2 「証明できる照会は減らない」は構造上は保証されない | 前の記録の断定を、この節の下の「証明した行の比べ方」のとおりに改める。絞った試行には比較の上限の 1/16 だけを渡し、持ち上げと検査は残りで行い、途中で上限に達したら解き直す（(c) の場合）。1/4 と 1/16 を測った入力で比べると、応答の文書はバイト単位で同じだった（絞った試行はどの入力でも 1/16 に収まった）。解き直しに上限の 15/16 以上を残す 1/16 を選んだ。受け入れの F-CONN の確かめる項目に 2 件を足した |
| 中-3 試験の不足 | `Attempts` の単体の試験（二度つないだ破棄の番号が 1 になり再生が通る、ずらさない列は再生で断る）、JSON の照会の行で `Bundle::solve` を呼ぶ試験（深さ 2 の連なりは `discardTodo` を含む証明、深さ 3 の連なりは全ての前提で解き直して証明）、持ち上げの形の試験 4 件を足した |
| 軽-1 `TYPE_DEPTH` を処理系の値と結び付ける | 型検査の上限を `typeck::MAX_TYPE_DEPTH` として読めるようにし、読者の上限の const 式がこれを使う。試験 `nesting_limit_is_derived_from_the_measured_shapes` が 7,064 を固定するので、値が変われば失敗する |

### 証明した行の比べ方（中-2 の処置）

方式 3 の解き方では、証明できる照会が減らないことは構造上は保証されない。比較の上限から、絞った試行と持ち上げ・検査の手数を引いた残りで解き直すからである。(a) 絞った試行が S 手を使って失敗し、解き直しに要る X 手が残りを超えるとき、(b) 絞った試行が上限に達するとき、(c) 持ち上げの途中で上限に達するとき、以前は証明できた照会が `comparisonStepsExhausted` になりうる。直した後は、(b) は絞った試行が上限の 1/16 で止まるだけで解き直しに 15/16 以上が残り、(c) は解き直しへ戻すので、残る危険は (a) のうち X が上限の 15/16 を超える照会である。（R50.20tf で直した。この版の持ち上げには比較の上限の残りを全部渡していたので、(c) で持ち上げが上限に達すると、解き直しには手数がほぼ残らなかった。R50.20tf の後は、操作列に数える絞った試行と持ち上げを合わせて上限の 1/16 に収める。持ち上げた証明書の確かめは操作列に数えないので、解き直しの手数を減らさない。この形で、(c) の後も解き直しに 15/16 以上が残る。）測った入力（束縛 8〜96 個、todo-handler、F-CONN 6 の入力の 30 件）では、証明した行は減らなかった。

### 上限の実装

応答器は、照会を一件解くごとに応答の操作の数を足し、合計が 4,000,000 を超えたら、その応答を書く前に止める。formal-check はこれを理由つきの `stopped`（`proof response actions exceed 4000000`）にする。example は理由を標準エラーに出して終了 1 で終わり、書きかけの応答の文書を消す。

全比較の台本（`scripts/check/formal_plan.py`。変えていない）は、応答器の終了が 0 でないか応答の文書が無いと、2765 行の `_require` で例外にし、2772 行でその理由を証明の交換の失敗として持つ。2600 行の `_proof_assessment` はこれを `status="failed"`・`p1Candidate=True` にし、617 行の照合が `incomplete proof cannot be adopted` で部分を失敗させる。承認の期待の行で成功に変える道は無い。上限を超えた入力は、承認の無い差として部分が失敗する。

## 持ち上げの検査の後の測り直し

（この節は、確かめを操作列に数えていた版 `b196fd8d6` の値である。設計者の答えで確かめを数えない形に改めた。今の値は「確かめを数えない形」にある。）

### 応答器

版は三つを比べた。本番の版（`b196fd8d6`、1/16、上限 400 万）と、比べるために上限を外した 1/16 と 1/4 の版である。1/16 と 1/4 の応答は、全ての入力でバイト単位で同じだった。

| 入力 | 方式 3（検査なし、`ad9f7e0b3`）の操作の数 | 検査ありの操作の数 | 検査ありの応答の大きさ | 本番の版の結果 | 証明が減った・増えた |
|---|---|---|---|---|---|
| n=8 | 194,040 | 325,640 | 15.4 MB | 応答 | 0・0 |
| n=16 | 396,912 | 882,832 | 42.8 MB | 応答 | 0・0 |
| n=32 | 829,152 | 3,134,240 | 156 MB | 応答 | 0・0 |
| n=64 | 1,799,616 | 15,281,728 | 777 MB | 上限で止めた | 0・0（上限を外した版） |
| n=72 | 2,064,312 | 20,556,360 | 1.05 GB | 上限で止めた | 0・10（上限を外した版） |
| n=96 | 2,911,392 | 43,520,352 | 2.23 GB | 上限で止めた | 0・58（上限を外した版） |
| todo-handler | 1,219,350 | 1,219,350 | 50.8 MB | 応答（文書は今と同じ） | 0・0 |

常駐量はどの版でも変わらない（n=96 で 587 MB）。持ち上げた証明書の検査器は、元の前提の連言を全て読み、事実ごとに鍵の表（前提の数に比例する幅）の係数を読むので、照会一つあたり前提の数の二乗程度の手数を数える。このため、検査を数えると、束縛の連なりの操作の数は前提を絞らない場合に近づく（n=64 で絞らない場合 4,545 万に対して 1,528 万）。Lean も同じ検査を行う。

### Lean の受理

| 入力 | formal-check（本番の版） | Lean の周回 1 |
|---|---|---|
| n=8 | 受理 | 3.5 秒 |
| n=16 | 受理 | 12.5 秒 |
| n=32 | 周回 1 が 60 秒で打ち切り | 60 秒を超えた（検査なしの方式 3 では 40.7 秒） |
| n=64 | 応答器が上限で止めた（`stopped`） | — |
| n=96 | 応答器が上限で止めた（`stopped`） | — |

F-CONN 6 の入力の 30 件（前と同じ選び方）では、30 件とも Lean が受理し（`rechecked`、拒否した証明書 0）、証明した行は減らなかった（減った 0、増えた 0）。応答は 29 件で変わり、操作の数の合計は 3,439,974 から 3,409,020 になった（[evidence/fconn6-recheck2.tsv](evidence/fconn6-recheck2.tsv)）。

## 確かめを数えない形

設計者の答え（2026-11-26）に従い、持ち上げた証明書の確かめ（`check_certificate`）を、応答の操作列に入れない安全の確かめにした。コミットは `f31d7eae07a29de6df5fe1ecc407c344c57c8286` である。

- 確かめは数えない計上器（`NoRecord`）で走らせる。手数の上限は、比較の上限のうち、絞った試行と持ち上げで使った残りである。超えたとき、または検査器を通らないときは、全ての前提で解き直す（`proof_queries.rs` の `verified` と `Bundle::solve_sliced`）。
- 応答の操作列は、絞った試行・持ち上げ・解き直しの仕事だけになる。操作の合計の上限 400 万はこの操作列に掛かる。
- 試験 `verification_over_its_budget_falls_back` を足した（確かめの上限が足りなければ通らず、呼ぶ側は解き直しへ戻る。絞った証明書のままでは元の前提で通らない）。

`proof_queries.rs` の変更は 98 行（増 75・減 23）である。

### 測り直し

本番の版（`f31d7eae0`）で測った（[evidence/sweep3.sh](evidence/sweep3.sh)、[evidence/sweep3.log](evidence/sweep3.log)）。応答の文書は、全ての入力で検査器に通す前の版（`ad9f7e0b3`）とバイト単位で同じだった（SHA-256 が一致）。

| 入力 | 操作の数 | 応答器の常駐量・時間 | 証明が減った・増えた（方式 1＋2 との比較） | formal-check の判定 | Lean の周回 0・周回 1 |
|---|---|---|---|---|---|
| n=8 | 194,040 | 69 MB・0.11 秒 | 0・0 | 受理 | 0.7 秒・3.1 秒 |
| n=16 | 396,912 | 81 MB・0.21 秒 | 0・0 | 受理 | 0.9 秒・9.8 秒 |
| n=32 | 829,152 | 124 MB・0.53 秒 | 0・0 | 受理 | 1.4 秒・42.9 秒 |
| n=64 | 1,799,616 | 293 MB・1.89 秒 | 0・0 | 周回 1 が 60 秒で打ち切り | 4.3 秒・— |
| n=72 | 2,064,312 | 354 MB・2.39 秒 | 0・10 | 周回 1 が 60 秒で打ち切り | 7.5 秒・— |
| n=96 | 2,911,392 | 587 MB・4.03 秒 | 0・58 | 周回 1 が 60 秒で打ち切り | 12.8 秒・— |
| todo-handler | 1,219,350 | 64 MB・0.37 秒 | 0・0 | （入口に `main` が無い。応答は F-CONN 6 と同じ） | — |

F-CONN 6 の入力の 30 件（前と同じ選び方）では、30 件とも Lean が受理し（`rechecked`、拒否した証明書 0）、証明した行は減らず増えもしなかった（[evidence/fconn6-recheck3.tsv](evidence/fconn6-recheck3.tsv)）。応答は 29 件で変わり、操作の数の合計は 3,439,974 から 3,270,720 になった。どの入力も、操作の合計の上限 400 万に達していない。

n=64 の周回 1 を打ち切りなしで起動した結果（受理、433 秒）と、n=72・96 の結果は、「Lean の受理」の表と同じ応答の文書に対するものである。

### もとから証明できない候補が比較の上限に達する事例

束縛 72 個以上の篩付きの連なり（`refined-bind-72`・`refined-bind-96`）では、もとから証明できない候補（`bindingMode` が `ordinary` のものなど）の照会が、全ての前提で解き直して比較の上限に達し、応答が `stopped`（理由 `comparisonStepsExhausted`）になる。件数は n=72 で 28 行、n=96 で 124 行である（方式 1＋2 では 38 行と 182 行で、そのうち方式 3 で証明できるようになった候補を含んでいた）。Lean は n=72 の周回 1 で判定を受理（`result` が `ok`）としたうえで、この停止を交換の失敗（`failed`・`comparisonStepsExhausted`）として返し、formal-check はこれを打ち切りに分ける。Rust は受理し、Lean は拒否しないので、P1 違反にはならない。比較の行は受理の一致でなく打ち切りになる。設計者は今は扱いを変えないと決めた（2026-11-26）。

## 作業末の検査

### 方式 1＋2 と案 A の作業（`b466c309c` まで）

`bash scripts/check.sh --level work --base fd1ef5d5a0cc56fb1976ad7270dfaa152c830b48` を、作業の clone（`CARGO_TARGET_DIR` なし）で一度走らせた。取り込みで基準からの差分が 64 ファイルになったので、選ばれた単位は fmt・lint_default・lib_default・tests_related（全ての統合試験）・source_rules・skill_generated・spec_tally・python_syntax・migrate_selftests・policy_selftest・formal_build（`lake build`）である。formal_build は、全比較の作業木の `formal/.lake` を写してから走らせた（形式化のソースは全比較の作業木の版と同じ）。

一回目は終了 1、外側の時間 893 秒だった。formal_build 以外の単位は全て通った（試験の結果の行 50 件の合計で成功 2,836・失敗 0・無視 47。lib は 2,150 件成功）。formal_build は、作業の clone の非対話のシェルの道に `lake` が無く（`lake: コマンドが見つかりません`）、道具の不在で失敗した。`~/.elan/bin` を道に足し、同じ基準で `--only formal_build` を付けて formal_build だけをやり直すと、終了 0、1 秒だった（写した `formal/.lake` が最新で、ビルドの仕事は無かった。`sorry` を使う宣言の検査も通った）。

検査の前に、関係する試験を直接走らせた。`cargo test -p benitoite --features formal-exchange --example answer_proof_queries`（6 件成功）、`cargo test -p benitoite --features formal-exchange --test cli_process formal_check::`（1 件成功）、`cargo clippy -p benitoite --features formal-exchange --all-targets`（警告なし）、`cargo fmt -p benitoite`。

### 方式 3 とレビューの処置の作業（`ad9f7e0b3`）

`bash scripts/check.sh --level work --base b466c309cc6792bff20f3fc98a7998e3474bebe7` を、同じ作業の clone（`CARGO_TARGET_DIR` なし、`~/.elan/bin` を道に足した）で一度走らせた。差分は 4 ファイルで、選ばれた単位は fmt・lint_default・lib_default・tests_related（全ての統合試験）・source_rules・skill_generated・spec_tally である。新しいファイル `proof_query_slice.rs` は、dry-run で分類不能にならなかった。

終了 0、外側の時間 848 秒だった。全ての単位が通った（試験の結果の行 50 件の合計で成功 2,836・失敗 0・無視 47。lib は 2,150 件成功）。応答器の試験は機能 `formal-exchange` の中にあり、この水準の単位には入らないので、上の直接の実行で確かめた。

検査の前に、`cargo test -p benitoite --features formal-exchange --example answer_proof_queries`（8 件成功）、`cargo clippy -p benitoite --features formal-exchange --all-targets`（警告なし）、`cargo fmt -p benitoite` を走らせた。

### 持ち上げの検査と上限の作業（`b196fd8d6`）

`bash scripts/check.sh --level work --base bc9d070ce44e4a717c3ab9e227d22b162ba897c2` を、同じ作業の clone で一度走らせた。差分は 6 ファイル（型検査の `mod.rs` を含む）で、選ばれた単位は fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally である。

終了 0、外側の時間 1,044 秒だった。全ての単位が通った（試験の結果の行 50 件の合計で成功 2,836・失敗 0・無視 47。lib は 2,150 件成功）。

検査の前に、`cargo test -p benitoite --features formal-exchange --example answer_proof_queries`（15 件成功）、`cargo clippy -p benitoite --features formal-exchange --all-targets`（警告なし）、`cargo fmt -p benitoite --check` を走らせた。

### 確かめを数えない形の作業（`f31d7eae0`）

`bash scripts/check.sh --level work --base 53bb1bc919b0606d54e34cf27cbf429e5f17ae17` を、同じ作業の clone で一度走らせた。差分は 1 ファイルで、選ばれた単位は fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally である。

一回目は終了 1、外側の時間 520 秒だった。fmt・lint_default・lib_default は通り（lib は 2,150 件成功）、tests_related で統合試験 `interrupt_process` の `second_sigint_terminates_without_waiting_for_blocked_stdout` が失敗した（二度目の SIGINT の後の終了状態が期待の 2 でなく、信号で終わった）。この試験は今回の変更（比較の道具の中だけ）と関係がなく、同機は別の担当の検査で負荷が高かった（負荷の平均 13.5、12 コア）。同じ試験だけを直接 3 回走らせると 3 回とも通った（11 件成功）。統合試験の全件を `--only tests_related --test "*"` で同じ基準でやり直すと、終了 0、743 秒で、試験の結果の行 49 件の合計で成功 686・失敗 0・無視 13 だった。一回目で走らなかった source_rules・skill_generated・spec_tally を `--only` で同じ基準で走らせると、終了 0、2 秒だった。

検査の前に、`cargo test -p benitoite --features formal-exchange --example answer_proof_queries`（16 件成功）、`cargo clippy -p benitoite --features formal-exchange --all-targets`（警告なし）、`cargo fmt -p benitoite` を走らせた。

## 計画からのずれ

- 最初の版の試験で、上限ちょうどの corpus が既定の試験のスレッドのスタックを溢れた。原因と直し方は「入れ子の上限（案 A）」に書いた。
- 方式 3 の持ち上げは、最初は Python の試作で行い、その後 Rust で実装した（「方式 3 の実装」）。
- 型が育つ連なりの k=990 の測定は、Rust の検査が 120 秒を超えたので止めた。
- 持ち上げた証明書を検査器に通して数えるようにしたことで、束縛の連なりの操作の数は大きく増えた（「持ち上げの検査の後の測り直し」）。n=64 以上は上限 400 万で止まり、n=32 は Lean の周回 1 が 60 秒を超えるようになった。
- 確かめを数えない形の作業末の検査は、関係のない信号の試験の失敗で一度止まり、統合試験の全件と走らなかった単位を同じ基準でやり直した（「作業末の検査」）。
- 束縛 72・96 個の formal-check を走らせている間に、最終の版（`MAX_DEPTH` と証拠の欄の名前だけが違う）へビルドし直した。応答の文書は方式 3 の版と同じだった（n=8〜96 と todo-handler で SHA-256 が一致）。
- 作業末の検査の formal_build は、道具の不在で一度失敗し、道を直して formal_build だけをやり直した。

## 設計者に問う点

なし。確かめの手数（数えない）と、もとから証明できない候補の停止の扱い（今は変えない）は、設計者が答えた。

## 作ったもの

mpgz690edgew の、ホームの下の `src/benitoite-m014/r50u-impl/`（作業の clone、比較用の版の作業木、入力・照会・応答・formal-check と Lean の周回の置き場、検査の記録。約 82 GB）は、設計者の了承（2026-11-26）を受けて、全ての結果を記録へ写した後に消した。この記録が引く入力・台本・小さな出力は `evidence/` にある。大きな生の記録は写していない（下の表）。

| 記録 | 中身 | バイト数 | SHA-256 |
|---|---|---:|---|
| `check-work.log` | 方式 1＋2 と案 A の作業末の検査の出力 | 260,604 | `1660acac5133e0c13a75afa6b4b031d6244530adf7d9b75b293a6e82c1095e51` |
| `check-work2.log` | 方式 3 の作業末の検査の出力 | 258,862 | `a818802e70a0b28704c77e5195c448f4f8365371a763819788b2a326de1ac748` |
| `check-work3.log` | 持ち上げの検査と上限の作業末の検査の出力 | 258,886 | `02f92232956f7ffe150bb57e69b7f18a48ae62799c2e725400777941e594686c` |
| `check-work4.log` | 確かめを数えない形の作業末の検査の出力（一回目） | 219,127 | `ee7727fc398633423012a61cfd37f5aefff3dbe3d43fe2e982547f49da0fc021` |
| `check-work5.log` | 統合試験の全件のやり直しの出力 | 54,947 | `e8a6ee3db1e780d198f341f29fb8c6bf8eaf06725c348dc3221ca6c61e802922` |
| `check-work6.log` | 走らなかった三つの単位の出力 | 6,106 | `19206304ec46e484951a57d6734be60bef0c5eb2a0b1e6fd730fc97d5de10601` |
| `rbkeep/64/answers-new.json` | 方式 1＋2 の n=64 の応答 | 2,084,193,277 | `dc66a600f3643eb7c87cac0038383aba1729102b4f099e6c8ffb43639c6793a5` |
| `rbkeep/96/answers-m12.json` | 方式 1＋2 の n=96 の応答 | 2,349,047,861 | `1a7e21fa5ca5aeee7271beb6dd2d54c84671dee6b0dbc27a21f7e989f656ef96` |
| `rbkeep/64/answers-fin3.json` | 今の版の n=64 の応答 | 81,790,753 | `2231c95e66d85949a4c5ba9dafa49dc25533d224ee8634d355723317aa1f639a` |
| `rbkeep/96/answers-fin3.json` | 今の版の n=96 の応答 | 133,220,985 | `55554ace0846a1895fe690351331d2e143c5504a503fd76bb1d5ee1bb2b8b649` |
| `rbkeep/64/queries-0/queries.json` | n=64 の Lean の周回 0 の照会 | 8,880,017 | `3e745b4a3af247ede85bbedbb4b2e2c5271dfc01dc4dd15111d4e752182b1e09` |
| `rbkeep/96/queries-0/queries.json` | n=96 の Lean の周回 0 の照会 | 22,498,817 | `8725cac02b7f2587e0c8e07882c0de982aea0cc316b151c31a679a7e035e86c3` |

入力（`refined-bind-n` など）は [evidence/gen_shapes.py](evidence/gen_shapes.py) と各台本で作り直せる。

