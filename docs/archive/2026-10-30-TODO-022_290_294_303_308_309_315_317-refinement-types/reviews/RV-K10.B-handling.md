# RV-K10.B-handling（K10.B-fix の処置の確認）

- 日付: 2026-11-29
- 担当: Claude（Opus）
- 対象: 作業木 `Benitoite-k10-bfix`（ブランチ `m014/k10.b-fix`）の `git diff 7d446d2c7 b731bda59`（4 コミット、51 ファイル）。処置の記録は `k10/k10.b-fix/results.md` と `evidence/`。設計者の決定は README の 2026-11-28「K10.B-fix の葉のない受理の義務の数え方」（案 B）と、2026-11-29「K10.B-fix の全件の再生の残り」。後者は `san_benito` の作業木の README で読んだ。
- 方法: 読むだけで行った。cargo・lake は走らせていない。台本の振る舞いは、`b731bda59` の `k10.14/summarize.py` をスクラッチに写し、合成の入力を与えて一つだけ確かめた。Lean の判断の根拠は `formal/` を読んで確かめた。原報告が改造にない事項は「要確認」と書く。

## 確かめたこと

- **製品と書き出しの変更は、通常の出力を変えない。**
  - `crates/benitoite/src` の差分は、`typeck/mod.rs` の文書コメントの 1 行だけである。
  - `exchange.rs` の変更は、`binding_inventory` が `Some` の経路にだけ効く。対象は、`Unit` の目印 `$bindingInventoryScalar`、`finish_inventory`、定数の本体の目印、`inventory_annotation_ty` である。通常の書き出しでは `s.coverage.binding_inventory` が `None` なので、`finish_inventory` は `body` をそのまま返す。
  - 版の数は `exchange_version.rs` の一か所にまとめた。書き手（`program.rs`）と応答器（`proof_queries.rs`。製品の `cli/formal_check/cycle.rs` と example が `#[path]` で取り込む）は、これを `include!` で共有する。
  - 公開の署名、交換・報告の欄、比較鍵、判定欄に変更はない。
  - 規約の禁止事項（`unwrap`・`expect`・添字・`as`・`#[allow]`・大域の状態・作業 ID のコメント）も、製品の差分にはない。
- **期待型の書き出しの状態の扱い。** `ty_mode` が書き換える状態は、`outside` と `telescope_depth` だけである。篩の写像の `calls.insert` と `lambdas.insert` は式の側にあり、型の書き出しからは呼ばれない。`inventory_annotation_ty` はこの二つを戻し、範囲外が増えたら誤りにする。再生は全 1,311 入力に `verifyWriter: true` を付けて行ったので、通常の書き出しとの一致も広く確かめられた。
- **対応規則が引く Lean の規則は実在し、主張と合う。** 対象は `CheckInfer.lean::inferPipeFuel`（左辺を先に推論し、`bindValue .related` を呼ぶ。`.call` の直接の頭では、左辺の項を位置 0 に置く。`.conCall` は `E_PipeConCall`）、`CheckValueBinding.lean::bindingAt?`（`e.valueOf?` が値の式にだけ働く。Python の `as_value` の照合と合う）、`Desugar.lean::Exprs.argPlan`、`BodyFormation.lean::expandConstant`、`CheckInfer.lean` の `.constE`、`inferBlockFuel`、`inferExprsFuel .related`、`Batch.lean::Target.check` である。
- **集約器と再生台本は、受理の条件を弱めていない。**
  - `acceptance_rows` は、単独と一括の両入口、`complete`・比較上限での停止 0・拒否 0、`matched`・`accepted`、`sourceArtifacts` と準備済みの三文書の指紋の一致、一括の basis の鍵・入口・指紋の一致を全て要求する。
  - `collect` は保存済みの試行を、この条件で読み直す。
  - `same_creation` が一件にまとめるのは、`CallArg` の番号の起点だけが違い、ほかの欄が全て等しい場合に限る。
  - 読めない位置は、従来どおり `except` で `unconfirmed` に数える。定数を使う本体が 0 なら `unconfirmed`、`refs` の欠落は例外で止まる。
- **`json-wasm-same` の停止の結論は、Lean のソースで支えられる。** `ProofAnswerData.lean::optionalComparisonStop` は、証明書がなく、使用数が上限かその 1 手前の停止を任意の停止とする（発行時の観測が `branchFact` なども条件）。`ProofRecheck.lean` の `blockingStops` は、この停止を除く。`CertificateDraftInfer.lean::branchProofs` は、`stepsExhausted` の答えを、供給された場合のほかは事実に加えない。両側とも受理しているので、Rust が受理し Lean が拒否する P1 の違反ではない。Rust の `refine_ctx.rs::comparison_branch_atom` も実在する。

## 所見ごとの処置の確認

### RV-K10.B-product

| 所見 | 確認 | 根拠・残り |
|---|---|---|
| 中-1 | 閉じた | 既定の上限で 2 入力を各 2 回、設定付きの `lower`・`higher` で照合した。いずれも採否の差はない。パッケージをまたぐ形の残りは新しい情報-2 |
| 軽-1 | 閉じた（小さな残りあり） | `finish_inventory` と、`definitions_for_inventory` のクロージャで直した。`definition` に一か所残る（新しい軽-5） |
| 軽-2 | 閉じた | `inventory_annotation_ty`。再生の全件に `verifyWriter: true` を付けた |
| 軽-3 | 閉じた | `typeck/mod.rs` 303 行 |
| 軽-4 | 閉じた | `exchange_version.rs` を `include!` で共有した |
| 情報-1 | 閉じた | results.md の処置表に記した |
| 情報-2 | 閉じた | 同上 |
| 情報-3 | 閉じた | 処置不要 |
| 情報-4 | 一部 | 「取りまとめの判断に残す」のままである。docs/todo に足すかどうかを決めて記録する |

### RV-K10.B-tests

| 所見 | 確認 | 根拠・残り |
|---|---|---|
| 中-1 | 一部 | 案 B の対応規則で欠落 0・未確認 0 とし、固定対照で修正の前後を示した。ただし、葉なしの受理で `from` が作成済みの関係と同じ型なのに、出どころを結べないまま「使用なし」になる経路が残る（新しい軽-1）。全件の再生には、登録済みの負例でない入力の除外が混じる（新しい重-1） |
| 中-2 | 閉じた | `tests/fixtures/formal-check/` へ写し、試験もそこを読む。`expected.json` の `path` も直した。dry-run は `tests_related` を選ぶ |
| 中-3 | 閉じた（記録は薄い） | w01〜w06 を転記した。F-LOCAL は `4b487da7a` で終了 0、1,170 秒。ただし原記録は終了の指紋だけである（新しい軽-4） |
| 中-4 | 閉じた | 2 入力の formal-check を 2 回ずつ実行し、四報告とも両側受理である |
| 軽-1 | 一部 | `7d446d2c7` で advisories を実行し、終了 0、新しい勧告はない。生の出力（77,291 B）は指紋だけで、レビューが求めた evidence への配置がない（新しい軽-4） |
| 軽-2 | 閉じた | 実際の報告から N を読み、N と N−1 で受理と停止を確かめる。依存の上限は 1,000 にした。`below > 1_000` の前提も表明している |
| 軽-3 | 閉じた | `zero_or_unissued` |
| 軽-4 | 閉じた | 別機で読者を終了 0 で通した。合格条件も明記した |
| 軽-5 | 閉じた | アンカーを直した |
| 軽-6 | 閉じていない（受け入れ可） | 台帳に K10.B-fix の行を足した。群 B の前半の行は足していない。レビュー自身が「指摘にとどめる」としたもの |
| 情報-1 | 処置不要 | 変更なし |
| 情報-2 | 閉じた | 件数の定義の注記を results.md「葉のない受理の再集計」に置いた |
| 情報-3 | 処置不要 | 変更なし |
| 情報-4 | K10.05 へ回した | 理由は妥当 |
| 情報-5 | 処置不要 | 変更なし |

## 新しく見つけたもの

件数は重 1、中 1、軽 5、情報 4。

### 重

**重-1 `0245` の `contravariant-paren-head-counterpart` は登録済みの負例ではない。Rust が受理し、Lean の実入口が拒否した入力である**

- 場所: `k10/k10.b-fix/replay_entries.py` 71〜97 行の `entry_rejections`（89 行の `for name in (k[1], counterpart)` が、対応ソースを負例に登録する）。results.md 405〜409 行「登録済みの負例を計画から外す」と、`evidence/full-replay.json` の `0245` の行（`expectedRejection`）。README の 2026-11-29 の決定（「Rust の受理を Lean が拒否した入力はなかった」「Rust と Lean がともに拒否する負例」）。照合先: `crates/benitoite/tests/desugar_export/check_at.py` 166 行の `rejection_surface`、210〜212 行、262 行。
- 問題: `cases.json` の `contravariant-paren-head` の行が登録した Lean の拒否 `[0,2,1]` は、括弧付きの頭の表層に対するものである。その表層は、Rust が受理した対応ソースを `at_entry.rs` が書き出し、`check_at.py::rejection_surface` が頭を `paren` で包んで作る。
  - 対応ソース `need(xs: [1, 2, 3], g: h)` は、Rust が受理する。`at_entry.rs` も `error_count() == 0` を表明している。この変換前の対応ソースを Lean に通した記録は、これまでなかった。
  - K10.B-fix の再生は、`binding_relation_inventory` が書いた変換前の三文書を `_surface` に渡した。`run_case` には `rejection_surface` に当たる処理がない。その結果、Lean は `[0,2,1]` で拒否した。
  - これは checks.md の「Rust が受理し Lean が完了して拒否した program は P1 違反」に当たる。K10.14 のスロットの決定（2026-11-28）も、「この区分に入る本体が拒否されたら止めて改めて諮る」と定めている。
  - 同じ形の `length-paren-head-counterpart` と `mixed-lambda-plain-counterpart` は、Lean が受理した。逆変の位置だけが拒否された。この形は、スロットを参照する篩を引数の位置に置く探りと RV-R50.D の中-3 が警告した形と同じである。
  - 括弧の有無によらず同じ位置で拒否されるなら、登録済みの負例 `contravariant-paren-head` は、括弧の頭が拒否の原因であることも示せていない。
  - `entry_rejections` は、正例の行に現れない対応ソースを全て負例として除外できる。現に除外できるのは、Rust が受理する `length-paren-head-counterpart`、`mixed-lambda-plain-counterpart`、`contravariant-paren-head-counterpart` である。
  - Lean の原報告（reason と path）は改造にない。拒否か、停止か、範囲外かの区別は要確認である。
- 修正案:
  1. 別機の `0245` の `surface/proof-report.json` と単独の報告を改造へ写し、拒否の reason・path・照会を確かめる。
  2. 拒否であれば P1 違反の候補として扱う。設計者には「Rust 受理・Lean 拒否」と正しく示して改めて諮る。README の 2026-11-29 の決定の前提（両側拒否の負例）が誤っていたことも、あわせて伝える。
  3. `entry_rejections` は、Rust が拒否する入力の鍵（`k[1]`）だけを除外の候補にする。対応ソースは負例に入れない。Rust が受理する入力を名指ししたら断る対照（たとえば `length-paren-head-counterpart`）を足す。
  4. K10.05 は、この対応ソースを `expectedRejection` として登録しない。採否の期待は設計者の答えの後に決める。

### 中

**中-1 範囲外 19 入力の分類の根拠が改造にない**

- 場所: results.md 403 行（「範囲外の個別の出力は受領していない」「取りまとめの観測を用いた」）。`evidence/full-replay.json` の `exceptions` は、21 行とも理由の文字列が「failed, stopped or outside at the …」だけである。
- 問題: この理由の文字列は Lean の拒否と範囲外を区別しない。ソースが `Task.all`・`TaskGroup`・`Http.serve` を使うことは確かめた。それでも、各入力で Lean が範囲外を返し、拒否ではなかったことを示す記録が改造にない。P1 の母集団から外す根拠としては足りない。
- 修正案: 21 入力の `cli.stdout`（`formal-check` の JSON）と `surface/proof-report.json` の結果を写す。または、`rust.status`・`lean.status`・`result.error`・範囲外の要素を抜き出して `full-replay.json` に加える。範囲外 19 の各行について、Lean の状態が範囲外であることを確かめる。

### 軽

**軽-1 葉なしの受理で、`from` が作成済みの関係と同じ型でも、出どころを結べないと黙って「使用なし」になる**

- 場所: `k10/k10.14/summarize.py` 288 行の `leafless_sources` と、448〜452 行。
- 問題: 葉なしの受理で、`value` が作成記録のある局所 `Var(Local(BindingId(n)))` そのものでなく、記録された文脈も空なら、`from` が作成済みの関係の型と同じでも、使用に数えない。`unconfirmed` にもしない。
- 再現: 合成の入力で確かめた。束縛 3 に `Refined(Integer, v = 1)` を作り、葉なしの `Return` 義務の `from` を同じ型にした。`value` を `Var(Local(BindingId(4)))` か `Field(Var(Local(BindingId(3))), f)` にすると、結果は `no-used-relation-bodies: 1`、`unconfirmed-relations: 0` になった。`value` を `Var(Local(BindingId(3)))` にすると、使用に数えた。
- 影響: 実際の母集団でこの形がどれだけ起きるかは要確認である。RV-K10.B-tests の中-1 の修正案は「結べないものは unconfirmed にする」だった。
- 修正案: 葉なしで受理された義務で、`from` が同じ本体のいずれかの作成記録の型と一致するのに `leafless_sources` が空を返したら、`unconfirmed`（理由: `leafless from matches a created relation type without a located source`）にする。保存済みの原資料で再集計する。0 件でなければ、その件数を K10.05 へ渡す。

**軽-2 `collect` と `apply` の終了 1 は、「残りがある」と例外による異常終了を区別しない。異常終了のときは古い `pending.json` が残る**

- 場所: `replay_entries.py` 316〜338 行（`collect` が書き出すのは最後だけ）と、`main`。
- 問題: `collect` の中で `saved_evidence` が例外を出すと、Python は終了 1 で止まる。このとき、前回の `pending.json` と `acceptance.json` が残る。`pending.json` に選んだ ID が残っていないことを確認する運用では、古いファイルを読み違えうる。
- 修正案: 残りがある場合を別の終了（たとえば 3）にするか、開始時に出力の二ファイルを消す。手順にも、`collect` の要約の行（`N/M inputs, K accepted bodies`）の照合を加える。

**軽-3 `collect` は、保存済みの試行の道具の指紋が全件で同じことを確かめない**

- 場所: `replay_entries.py` 325 行（`stamp["plan"]` だけを照合する）。
- 問題: `run_case` は指紋の全体（`tools`・`batch`・`reader`）を照合する。一方、`collect` は計画の指紋しか見ない。別のビルドで走らせた範囲が混じっても、一つの受理目録にまとまる。
- 修正案: `collect` で全試行の `stamp` が同一であることを要求する。または、指紋の集合を `acceptance.json` に記録する。

**軽-4 根拠の小さな原記録が指紋だけで、改造に写されていない**

- 場所: `evidence/supplied-records.json`、`evidence/trial-artifacts.json`、`evidence/full-replay.json` の `localFiles`。
- 問題: AGENTS.md は、結果の根拠になる入力・出力・台本を改造へ写し、大きな生の記録だけを大きさと SHA-256 で残すと定める。`advisories-local.log`（77 KB）、formal-check の報告（2〜13 KB）、`status`・`work.sh`・`c03.sh`、`stop-queries.json`（35 KB）・`stop-queries.answers.json`・`without-conjunction.json`（12 KB）、F-LOCAL の出力は、数百 B〜数十 KB だが指紋しかない。`json-wasm-same` の節の数値（前提数、番号、10,056 手など）も、改造の中の資料からは辿れない。
- 修正案: 上の小さなファイルを `evidence/` に写し、本文から相対リンクで引く。数百 KB 以上（`without-conjunction.answers.json` 2 MB、台帳 360 MB など）は今のままでよい。

**軽-5 `definition` の `required("definition body")?` が、採取の表を `s` へ移した後に評価される**

- 場所: `crates/benitoite/tests/desugar_export/exchange.rs` 6043〜6047 行。
- 問題: 6043 行で表を `s` へ移した後、6045 行の `?` が `s.block` の実引数の中で評価される。ここで失敗すると、表は `s` とともに捨てられる。その結果、`definitions_for_inventory` は元の誤りの代わりに `binding inventory` を返す。RV-K10.B-product の軽-1 と同じ形で、開発用の採取の経路だけに効く。
- 修正案: `let block = decl.body.as_ref().required("definition body")?;` を 6043 行より前に置く。

### 情報

**情報-1 2026-11-29 の決定の前提は、`json-wasm-same` の二点でも実際と違う**

- README の決定は「本体 `fn:43`」「受理に使わなかった候補の照会」としている。results.md の調べでは、照会は依存の `WasmJson.Nodes.readNode`（`fn:953`、`[0,54,1]`）のものであり、別の候補ではなく、採用した候補の任意の枝の事実である。結論（採否の差ではない）は変わらない。

**情報-2 パッケージをまたぐ篩型の定数の上限は、まだ照合していない**

- Rust は定数の本体を所属モジュールの上限で検査する（`consts.rs`）。Lean は参照する本体の中で `.constE` を展開して検査する（`BodyFormation.lean::expandConstant`、`CheckInfer.lean` の `.constE`）。今回の `lower`・`higher` は、どちらも単一のプロジェクトである。依存の設定と、入口の本体の上限が異なる組は試していない。この組では、P1 の違反ではなく、製品の上限での停止として現れる見込みである（要確認）。K10.05 の局所対照に一組足すか、F-CLOSE の範囲として記録する。

**情報-3 改造の中の Python は、`check.sh` の検査に選ばれない**

- `replay_entries.py` と `summarize.py` の変更は `docs/*` に分類される。`1a7884f28` を基準とした work が「文書のみ」になったのは、既存の扱いのとおりである。構文の確認は手元の記録だけにある。

**情報-4 製品の情報-4（E0808 の案内）は判断待ちである**

- docs/todo に足すなら、決まりどおり番号・題・理由を報告する。

## 判定

K10.B-fix の製品と試験の変更は、振る舞い・公開の署名・交換の形を変えていない。二つのレビューの所見も、重-1 に関わる部分を除けば、記録どおりに処置されている。それでも、このまま締めて群 C（K10.05）へ進めることはできない。

先に直すもの:

1. **重-1。** `0245` の原報告を写して、拒否かどうかを確かめる。拒否であれば、「Rust 受理・Lean 拒否」として設計者に諮り直す。2026-11-29 の決定の前提の訂正（情報-1 を含む）も、そのときに伝える。あわせて `entry_rejections` が対応ソースを負例に入れないように直し、Rust が受理する入力を名指ししたら断る対照を足す。K10.05 の負例の登録は、この答えの後にする。
2. **中-1。** 範囲外 19 入力の Lean の状態を、改造の中の記録で示す。
3. **軽-1。** K10.05 で束縛の行を確定する前に、ガードを足して再集計する。

統合の枝への取り込みは、1 と 2 を results.md と台本に反映した後にする。軽-2〜軽-5 と情報-2 は、K10.05 の最初の単位に同梱してよい。

## 取りまとめの追記（2026-11-29）

- 重-1: 取りまとめが `0245` の原報告を読み、拒否であることを確かめた。Lean の照会は前提 `v0 < listLength([1, 2, 3])`・目標 `v0 < 3`（`[0,2,1,0,2,3,0]`、6 候補）で、Rust の応答器は全候補で `unsupported`・`UnsupportedKey`（各 3,307 操作）と答え、再検査は `no progress` だった。設計者に「Rust 受理・Lean 拒否」の P1 の違反の候補として示し直し、前の決定の前提の訂正を伝えた。設計者は K10 の中で直すこと（案 A）を選んだ（改造の README の 2026-11-29「訂正と設計者の決定」）。
- 情報-4（E0808）: 設計者の決定で docs/todo の TODO-375 に足した（2026-11-28）。
