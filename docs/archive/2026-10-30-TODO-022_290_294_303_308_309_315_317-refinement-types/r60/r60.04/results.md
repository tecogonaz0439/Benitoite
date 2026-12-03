# R60.04 の結果

基準 B_WORK は `a9e06460b6c412fff112c5180682b62ce6af7551`（R60 の統合の枝 `m014/r60-int` の先頭。R60.01・01b・01c・L.01・R60.02・R60.08・R60.03 を取り込み済み）、作業ブランチは `m014/r60.04` である。単位の定義は [units.md](../units.md) の R60.04 の行、文の案は [signatures.md](../signatures.md) 第1.1節、符号の追加は [detail.md](../detail.md) の J-R60-2（設計者の決定は案 A、E0481）に従った。ビルドと試験は m1macmini の作業木 `~/src/benitoite-m014/r604` で行い、手元（m4macmini）では走らせていない。

## 1. 最初の数え上げ

### 1.1 F-CONN の承認済みの期待

基準の版で、承認済みの期待のファイルを `git grep` と JSON の読み出しで数えた。

| 期待のファイル | 行（または欄）の数 | E0474 | E0475 | E0519 | 表現外の行 |
|---|---:|---:|---:|---:|---:|
| `r50/r50.20c/expected.json`（R50.20c の 443 行） | 443 | 0 | 0 | 0（Rust の欄。Lean の欄に 1） | 0 |
| `tests/desugar_export/refinement-cases.json` | — | 25 | 0 | 2 | 0 |
| `tests/desugar_export/at-entry/cases.json` | — | 0 | 0 | 14 | 0 |
| `tests/desugar_export/entry-acceptance/cases.json`（と `controls.json`） | — | 8（と 1） | 0 | 0 | 0 |
| `tests/desugar_export/range-sources/expected.json` | — | 0 | 0 | 8 | 0 |
| `tests/desugar_export/exchange-manifest.json`・`routing-manifest.json` の `excluded` | — | 各 1（`Some(E0474)`） | 0 | 0 | 0 |

「表現外の行」は、打ち切りの理由が係数の表現外である行（`CoefficientRepresentation`）である。`coefficient`・`representation` の語を含む欄は二つあった（`refinement-cases.json` 561 行の係数の値 `"coefficient": 101`、`range-sources/expected.json` の `primOccurrencesPerRepresentation`）が、どちらも打ち切りの理由ではない。R50.20c の期待の `rust.code` の集計にも E0475・E0481 は無い。基準のゴールデンの `.diag.json` にも E0475 は一つも無い（`testdata` の `git grep '"E0475"'` が 0 件）ので、期待が証拠に固定した `.diag.json` に E0475 の行は無い。

| 変更 | 触れる行 | 判定の欄（`status`・`code`・`location`）の変化 |
|---|---:|---:|
| 表現外を E0475 から E0481 へ（J-R60-2） | 0 | 0 |
| E0475 の注記・修正案の追加（文言だけ） | 0（E0475 を含む証拠が無い） | 0 |

判定の欄が変わる行は無いので、J-R60-11 による設計者の承認に回す行は無い。K10 への一覧（[checks.md](../checks.md) 第5節の「符号の変更」の行）に載せる E0481 の行も 0 件である。detail.md 第4節の表は `refinement-cases.json` を 27 行と数えているが、上の数え（E0474 25・E0519 2）の和と一致する。

### 1.2 `CheckFailure` を作る関数の残り（R20-a-fix の所見9）

計上の停止（`ProofStop`）を `CheckFailure::Stopped` へ写す補助は、基準の版で 5 つ残っている（`proof/kernel/certificate.rs` の `stopped`、`proof/kernel/eq.rs` の `stopped`、`proof/kernel/refute.rs` の `stopped`、`proof/keys.rs` の `checked_stop`、`proof/linear_step.rs` の `checked_stop`）。不正を写す `malformed`（または `rejected`）は 4 つ（certificate・eq・refute・linear_step）。この単位は判定の手続きを変えないので、一つに絞る作業はしていない（第6節の申し送り）。所見9 のもう一つの点（`usage.limit` と `limit.value` の一致）は第3.1節の試験で確かめた。

## 2. 変えたこと

### 2.1 符号と文（確定した英語の文）

| 符号 | 主文 | 注記・補助の位置 | 修正案 |
|---|---|---|---|
| E0475（`UnknownReason::StepsExhausted`） | `the refinement condition could not be decided within the proof steps`（変えない） | `steps`: `used {used} of {limit} proof steps for this proof query (limit: {source}; counting: {version})`／`per_query`: `the limit applies to each proof query, not to the whole function`／補助の位置 `function_limit`: ``the limit comes from `@proofSteps` here``（`LimitSource::Function(span)` のときだけ、その元位置） | `annotate`: `state the needed fact in an annotation where the value is bound`（E0474 と同じ文）／`split`: ``split the condition with an explicit `if` or `match` so that each branch needs fewer steps``／`raise_limit`: ``raise the limit with `@proofSteps(n)` `` |
| E0481（新規。`UnknownReason::CoefficientRepresentation`） | `the refinement condition needs a coefficient outside the supported range` | `representation`: `coefficients are limited to signed 128-bit integers`／`steps`: E0475 と同じ文 | `split`: ``split the condition with an explicit `if` or `match` so that each branch needs smaller coefficients``／`constants`: `use smaller constants or move the large arithmetic out of the refinement` |

説明の文（`explain` と生成 Skill に出る）:

- E0475: ``The proof search used up its step limit before deciding the refinement condition. The limit applies to each proof query separately. State an intermediate fact in an annotation, split the condition with `if` or `match`, or raise the limit with `@proofSteps(n)`.``
- E0481: ``The proof stopped because a coefficient it needed does not fit in a signed 128-bit integer. Raising the limit with `@proofSteps(n)` does not change this result. Use smaller constants, move the large arithmetic out of the refinement, or split the condition with `if` or `match`.``

`{source}` は `LimitSource::text` の文、`{version}` は `STEPS_VERSION`（`proof-steps-v1`）、`{used}`・`{limit}` は `ProofOutcome::report` の `used`・`limit`（計上器の値）である。関数の指定の文（`proof/text.rs` の `FUNCTION_LIMIT`）は、診断のほかの文と同じく属性名を引用符で囲み ``the function's `@proofSteps` attribute`` とした（読者はこの診断だけ。F-CONN の書き出しはこの文を読まない）。

E0481 は「上限を上げれば変わりうる」ことを示さない。上限を上げる修正案も `@proofSteps` の補助の位置も付けず、説明の文で上限を上げても変わらないと述べる。四項目（使用数・上限・出どころ・版）は E0475 と同じ文で付ける。

### 2.2 変えた関数と行数（`git diff --numstat`、基準から）

| ファイル | 追加 | 削除 | 内容 |
|---|---:|---:|---|
| `src/typeck/text.rs` | 42 | 1 | 新規 `proof_cut_off`（打ち切りの理由で符号を選び、注記・補助の位置・修正案を付ける）。`refine_failure` のコメント 1 行 |
| `src/typeck/context.rs` | 10 | 5 | 義務の結果を診断にする `match` の `Decision::Unknown` の腕（`proof_cut_off` を呼ぶ） |
| `src/diag/codes.rs` | 14 | 2 | E0475 の鍵 6 つと説明の文、E0481 の行 |
| `src/proof/text.rs` | 1 | 1 | `FUNCTION_LIMIT` の引用符 |
| `src/proof/decide.rs` | 13 | 1 | 試験 `representation_and_steps_are_distinct` に上限の一致の確認（第3.1節） |
| `skill/references/diagnostics.md` | 18 | 1 | `gen_skill` の生成物（E0475 の鍵と説明、E0481 の節） |
| `testdata/types/` | — | — | golden 2 件を新規（第4節） |

型と関数の公開の名前は変えていない。`proof_cut_off` は `pub(crate)` の補助である。

## 3. 検査

### 3.1 局所の試験

| コマンド（m1macmini の作業木） | 終了 | 外側の時間 | 結果 |
|---|---:|---:|---|
| `cargo build -q -p benitoite`（基準） | 0 | 1 分 38 秒（00:17:33〜00:19:11） | — |
| 再現の入力 6 本を基準と変更後で、11 本を変更後だけで `check`（第5節） | — | 各 1 秒未満 | 第5節 |
| `BENITOITE_BLESS=1 cargo test -q -p benitoite --test golden` | 0 | 2 分 40 秒（00:22:16〜00:24:56） | 2 件成功。作り直しの内容は第4節 |
| `cargo run -q -p benitoite --example gen_skill` | 0 | 数秒 | `skill/references/diagnostics.md` だけが変わった |
| `cargo test -q -p benitoite --lib -- proof::decide::tests::representation_and_steps_are_distinct proof::outcome typeck::tests::refine_check` | 0 | 1 分 24 秒（02:12:34〜02:13:58、ビルドを含む） | 176 件成功、1 件 ignored |
| `cargo test -q -p benitoite --test refinement_domains` | 0 | 27 秒 | 81 件成功。E0475 を名指しする 4 行は全て steps の超過で、E0481 に変わった行は無い |

試験の追加（test-audit の作成時の関門に従った）: 新しい試験の関数は足さず、units.md が局所の対象に挙げた `proof::decide::tests::representation_and_steps_are_distinct` に確認を足した。守る契約は、打ち切りの診断が一つの上限として示す二つの値（計上器の上限 `usage.limit` と結果の上限 `limit.value`）が、steps の超過と表現外のどちらの停止でも一致し、`ProofOutcome::report` が同じ使用数と上限を写すことである（R20-a-fix の所見9）。既存の `report_carries_four_step_items` は手で作った結果で写しを確かめるだけで、判定が作った停止の結果では確かめていない。`decide_with_sink` が計上器に渡す値と結果に置く値を別にする変更は、この確認で落ちる。診断の文・補助の位置・修正案の有無は、golden 2 件が 2 理由 × 出どころ 2 値の全ての組で固定するので、lib の試験を重ねていない。

### 3.2 作業末の work

先に `--dry-run` で選択を確かめた（fmt・lint_default・lib_default・tests_related（`--test golden --test refinement_domains`）・source_rules・skill_generated・spec_tally。formal_build は選ばれない）。

```sh
bash scripts/check.sh --level work --base a9e06460b6c412fff112c5180682b62ce6af7551 \
  --test golden --test refinement_domains
```

| 回 | HEAD | 終了 | 外側の時間 | 結果 |
|---|---|---:|---:|---|
| 1 | `162ac50105f043ac1b87edbed98d0b571614ada9` | 0 | 5 分 51 秒（02:14:58〜02:20:49） | fmt・lint_default（clippy）成功、lib 2,154 件成功（ignored 34）、`golden` 2・`refinement_domains` 81 件成功、source_rules・skill_generated（生成 Skill の差なし）・spec_tally 成功 |

続けて、符号の一覧の試験 `cargo test -q -p benitoite --test skill_docs` を直接走らせた（終了 0、8 件成功、5 秒、02:20:58〜02:21:03）。work の後の変更は本記録と再現の入力（`probes/`）だけである。

## 4. 書き直した・足した `.diag.json`

`BENITOITE_BLESS=1` の作り直しの差分を全件読んだ。既存の `.diag.json` で変わったものは 0 件である（基準のゴールデンに E0475 が無いため）。(1) 文言だけが変わった行 0、(2) 符号が変わった行 0、(3) 件数・位置が変わった行 0。足した 2 件は新しい入力である。

作り直しの実行は、この単位と無関係な環境に依る出力 6 件（`concurrency/c12-deadlock.stdout`・`c12-group-released.stdout`、`modules/f18_directory.stderr`・`f18_hello.stderr`・`f18_implicit_shebang.stderr`、`patterns/todo195-decision-tree-budget.diag.json`）を消した（R60.02・.03 と同じ）。採らずに `git checkout` で元へ戻し、`BENITOITE_BLESS` なしの `--test golden`（work の tests_related）が元の期待で通ることで確かめた。

| パス（`crates/benitoite/testdata/`） | 旧の大きさ | 旧の SHA-256 | 新の大きさ | 新の SHA-256 |
|---|---:|---|---:|---|
| `types/refinement-e0475-steps-exhausted.diag.json`（新規） | — | — | 1773 | `5f5e03a25c14c1ee7b52b4c4ee8cab1e407f20f694d6b305a37f96726ed16461` |
| `types/refinement-e0481-coefficient-representation.diag.json`（新規） | — | — | 1488 | `d6760e2e649eed2ad274e187d01ed4db391dae20304468025a3e9dbef6774a07` |

二つの新しい入力は F-CONN の入力の目録（`tests/desugar_export/exchange-manifest.json`・`routing-manifest.json`）と承認済みの期待に無い。どちらも拒否の入力（`rustDiagnostic` で除外される形）であり、K10 の F-CLOSE の前に目録と期待へ足す（.21・.23 への申し送り）。

### 4.1 golden の組

| golden | 関数 | 符号 | 出どころ | 注記と補助の位置 | 修正案 |
|---|---|---|---|---|---|
| `refinement-e0475-steps-exhausted` | `limited`（`@proofSteps(1000)`） | E0475 | `function` | `used 1000 of 1000 …`（`the function's `@proofSteps` attribute`）・`per_query`・補助の位置は属性の引数 `1000` | annotate・split・raise_limit |
| 同上 | `inherited`（指定なし） | E0475 | `default` | `used 100000 of 100000 …`（`the default`）・`per_query`・補助の位置なし | annotate・split・raise_limit |
| `refinement-e0481-coefficient-representation` | `inherited`（指定なし） | E0481 | `default` | `representation`・`used 6202 of 100000 …` | split・constants |
| 同上 | `limited`（`@proofSteps(50000)`） | E0481 | `function` | `representation`・`used 6202 of 50000 …`・補助の位置なし | split・constants |

E0475 の入力は、四つの引数がそれぞれ二値を取る場合分けで既定の上限を使い切る。同じ条件は `@proofSteps(1000000)` で受理される（第5節）ので、上限を上げる修正案が正しい案内である。E0481 の入力は、2^60 前後の係数の消去で積が符号付き 128 ビットを超える。使用数 6202 は上限より小さく、上限を変えても理由は変わらない。

## 5. 受理と拒否が変わらないことの確認

再現の入力（[probes/](probes/)）を基準と変更後の処理系で `check` にかけ、符号の列と終了状態を比べた。

| 入力 | 基準 | 変更後 | 理由 |
|---|---|---|---|
| `p1.bnt`・`p2.bnt`・`p4.bnt`（大きな係数の消去） | E0475（終了 2） | E0481（終了 2） | 係数の表現外。J-R60-2 で許された符号の変更 |
| `p3.bnt`（定数の積の篩） | E0474 | E0474 | 定数の積は表現外にならず反例を確かめる。変わらない |
| `s1.bnt`（`@proofSteps(1)`）・`s2.bnt`（別名のリストの要素） | E0475 | E0475 | steps の超過 |
| `d2.bnt`・`d3.bnt`（変更後だけで走らせた） | — | 受理 | — |
| `d4.bnt`〜`d14.bnt`（既定の上限。変更後だけで走らせた） | — | E0475 | steps の超過 |
| `d4-1000000.bnt`・`d4-10000000.bnt` | — | 受理 | 上限を上げれば受理される |

符号の変化は表現外の E0475 → E0481 だけで、終了状態と受理は変わらない。統合試験 `refinement_domains` の E0475 の 4 行と lib の `typeck::tests::refine_check` の E0475 の試験は全て steps の超過で、符号は変わらなかった。打ち切り（`Decision::Unknown`）の判定と、文脈を絞って試し直す条件（`typeck/context.rs` の `entries_len > NARROW_CONTEXT_THRESHOLD` の腕）は変えていない。

## 6. 計画からのずれと申し送り

1. 推す案で進めた点: signatures.md は E0475 の注記の鍵と修正案の鍵に同じ `steps` を使っていたが、`diag::codes` の鍵は符号ごとに一つの表なので、修正案の鍵を `raise_limit` とした。
2. 推す案で進めた点: `steps` の注記の括弧の中を、出どころの語（`the default` など）が名詞句のまま読めるように `limit: {source}; counting: {version}` とした（案は `{source}; counting {version}`）。
3. 推す案で進めた点: E0481 の `split` の修正案を「fewer steps」でなく「smaller coefficients」とした。表現外に steps を減らす案内を出さないためである（units.md の弱め方「表現外にも steps を上げよの help を付ける」の類い）。E0481 には `per_query` の注記と `@proofSteps` の補助の位置も付けていない。上限の出どころは `steps` の注記の四項目で示す。
4. 推す案で進めた点: `proof/text.rs` の `FUNCTION_LIMIT` を ``the function's `@proofSteps` attribute`` に改めた。この文を読むのはこの診断だけである（`git grep`）。
5. 設計書（.22 へ）: 02-05「篩の検査の診断コード」の表の「`Unknown` の steps 超過・係数の表現外 | E0475」を、steps の超過は E0475、係数の表現外は E0481 の二行に分け、E0475 が四項目・問い合わせ一つあたりの上限・`@proofSteps` の位置を示し、E0481 が上限を上げる案内をしないことを書く。02-05「判定の上限と steps の計上」の「保存時に収まらなければ係数の表現外で停止」の後に E0481 を引く。02-10 の符号の一覧に E0481 を足す。
6. .21・.23 へ: 新しい golden 2 件（第4節）を F-CONN の目録と承認済みの期待に足す。既存の証拠の再固定に .04 の分は無い。
7. 取りまとめへ: 第1.2節の `CheckFailure` へ写す補助 5 つ（と不正の補助 4 つ）は、この単位では一つに絞っていない。所見9 の残りとして、閉じるか後の項目にするかを決める。
8. 生成 Skill（`skill/references/diagnostics.md`）は `gen_skill` で作り直し、符号の一覧の試験（`tests/skill_docs.rs` の `diagnostics_list_every_code_and_no_retired_code` を含む 8 件）を直接走らせた（第3.2節）。

## 7. 外側の時間

00:16 に始め、00:25〜02:12 は利用の制限で止まった。再開後 02:12〜02:24（能動の時間は合わせて約 25 分）。m1macmini には作業木 `~/src/benitoite-m014/r604`、bundle `r604-base.bundle`・`r604-1.bundle`、差分 `r604-1.diff`・`r604-2.diff`・`r604-skill.diff`、記録 `r604-testdata-before.sha`・`r604-work.log`、再現の入力 `r604-probes/` を残した。
