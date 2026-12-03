# R60.03 の結果

基準 B_WORK は `1dd1bee7fbf6b57f3e6dbfa8671637a397a30667`（R60 の統合の枝 `m014/r60-int` の先頭。R60.01・01b・01c・L.01・R60.02 を取り込み済み）、作業ブランチは `m014/r60.03` である。単位の定義は [units.md](../units.md) の R60.03 の行、注記の形は [signatures.md](../signatures.md) 第1.1節・第1.4節、O026 は [obligations.md](../obligations.md) に従い、R60.02 の組み立て（[r60.02/results.md](../r60.02/results.md)）の上に足した。ビルドと試験は m1macmini の作業木 `~/src/benitoite-m014/r603` で行い、手元（m4macmini）では走らせていない。

## 1. 変えたこと

E0474 の主文・符号・主位置・件数は変えず、反例の値の書き方と、候補不足のうち未対応の注記だけを変えた。受理と拒否は変えていない（第4節）。

### 1.1 確かめた反例（`Decision::Refuted`）

`counterexample: {assignments}` の `{assignments}` を、型の表示の書式から `Trait.Show` と同じ書式に改めた（`typeck/text.rs` の `assignments`）。値は判定の結果の `Counterexample` を参照で読み、複製しないので、描く仕事は判定の steps の外である（J-R20-12、R20 signatures の 18）。

| 値（反例の実現の段が作る形） | R60.02 の表示 | 新しい表示 |
|---|---|---|
| 整数 | `7` | 変えない |
| 文字 | Rust の `{:?}`（`'\0'`、`'\u{10ffff}'`） | Show の逃がし（`'\u{0}'`、`'\''`。U+10FFFF は逃がさない） |
| 文字列 | Rust の `{:?}` | Show の逃がし（`\n`・`\$`・`\"` など。`base::literal::escape_into`） |
| bytes（各 byte は 0） | `#bytes[4]` | `Bytes.fromList([0x00u8, 0x00u8, 0x00u8, 0x00u8])`、空は `Bytes.empty()`（bytes は Show を持たないので、同じ値を作る式） |
| 空の列 | `[]` | 変えない |
| 空の対応・集合 | `#[] => []`・`[]` | `Map.fromList([])`・`Set.fromList([])`（`Trait.Show` の Map・Set の書式） |
| 実現の段が作らない形 | 型の表示 | 変えない（型の表示で描いて上限で切る） |

上限: 割り当ての全体を 4096 バイト以内に収める（06-04「結果の報告」の値の上限と同じ大きさ。R60.02 と同じ）。R60.02 は全体を描いてから文字の境界で切り、最初の値が上限を超えると後ろの変数を黙って落とし、引用符と逃がしを途中で切っていた。今の版は、値ごとに残りの大きさを渡して途中で描くのをやめ、03-06「Scope」の Show と同じく完成した逃がしの後で切って `…` と閉じる引用符を置く（`"aaa…"`、bytes は `Bytes.fromList([0x00u8, …])`）。後ろに変数が残る間は句の分（32 バイト）を残し、描けない変数は `and {count} more` で数を示す（既知の事実の `and {count} more` と同じ語。関数 `and_more` を共用）。

### 1.2 候補不足（`Decision::Unproved`）

`unproved` の注記（`the known facts do not imply the condition; no counterexample was confirmed ({reason})`、`{reason}` は `UnrealizedReason::text`）は R60.02 のまま 8 種の全てに付け、候補の鍵と値は示さない。8 種のうち `UnsupportedKey`（値へ写せない形の鍵。D36 の「未対応」）にだけ、E0474 の新しい鍵 `unsupported` の注記を足した。

| 鍵 | 文 |
|---|---|
| `unsupported`（新規） | `building concrete values for terms of this kind, such as record fields, is not supported, so a counterexample cannot be confirmed` |

`proof/text.rs` の理由の文（「candidate」「key」を含む）は変えていない。F-CONN の交換の書き出し（`tests/desugar_export/proof_queries.rs`）が同じ文を `reason` の欄に写し、承認済みの期待に入っているためである。未対応の区別も交換の側の分け方（`UnsupportedKey` だけを `unsupported`）に揃えた。

### 1.3 変えた関数と行数（`git diff --numstat`、基準から）

| ファイル | 追加 | 削除 | 関数 |
|---|---:|---:|---|
| `src/typeck/text.rs` | 208 | 20 | 変更: `refine_failure`（`Unproved` の腕に `unsupported`）、`known_facts`（`and_more` を使う）、`assignments`（書き直し）。新規: `counterexample_name`・`counterexample_value`・`quoted`・`bounded_items`・`and_more` と定数 `COUNTEREXAMPLE_MORE_RESERVE`・`COUNTEREXAMPLE_VALUE_MIN`・`EMPTY_BYTES`・`BYTES_OPEN`・`BYTES_CLOSE`・`EMPTY_MAP`・`EMPTY_SET`・`EMPTY_LIST`・`LIST_SEPARATOR`・`ASSIGN` |
| `src/diag/codes.rs` | 1 | 0 | E0474 の鍵 `unsupported` |
| `src/typeck/tests/refine_check.rs` | 121 | 0 | 試験 1 件（第2.1節） |
| `skill/references/diagnostics.md` | 1 | 0 | `gen_skill` の生成物 |
| `testdata/types/` | — | — | golden 5 件を新規、1 件を作り直し（第3節） |

型と関数の公開の名前は変えていない（足した関数はすべて非公開の補助）。

## 2. 検査

### 2.1 局所の試験

| コマンド（m1macmini の作業木） | 終了 | 外側の時間 | 結果 |
|---|---:|---:|---|
| `cargo build -q -p benitoite` | 0 | 1 分 37 秒（基準の初回） | 誤り・警告なし |
| `BENITOITE_BLESS=1 cargo test -q -p benitoite --test golden` | 0 | 2 分 40 秒（23:57:23〜00:00:03） | 2 件成功（作り直しの内容は第3節） |
| `cargo run -q -p benitoite --example gen_skill` | 0 | 数秒 | `skill/references/diagnostics.md` に `unsupported` の 1 行 |
| `cargo test -q -p benitoite --lib -- typeck::tests::refine_check proof::realize::tests` | 0 | 1 分 24 秒（00:02:28〜00:03:52、ビルドを含む） | 181 件成功、1 件 ignored |
| `cargo fmt --check` | 0 | 数秒 | 差なし |

足した試験（test-audit の作成時の関門に従った）: `typeck::tests::refine_check::refine_counterexample_and_candidate_display`。持ち主の境界は R60.02 の試験と同じ `refine_failure` である。(1) 8 種の理由の全てで、`unproved` の注記に理由の語が入り、候補の鍵の値を示さず、`counterexample` の注記を付けず、`unsupported` は `UnsupportedKey` だけに付くこと、(2) 逃がしを要する文字だけから成る長い文字列 2 つ・文字・整数の反例で、割り当てが 4096 バイト以内、制御文字を含まず、先頭の値が完成した逃がしの後で切られて引用符が閉じ、後ろの 3 変数が `and 3 more` で示されることを確かめる。golden が届かない 2 理由（第3.2節）と、変数が上限を越える形（ソースからは steps の上限に先に当たる。第5節の 4）をこの試験が受け持つ。R60.02 の版では (1) の `unsupported` と (2) の閉じた引用符・`and 3 more` で失敗する。

### 2.2 作業末の work

先に `--dry-run` で選択を確かめた（fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally。formal_build は選ばれない）。

```sh
bash scripts/check.sh --level work --base 1dd1bee7fbf6b57f3e6dbfa8671637a397a30667 \
  --test golden --test refinement_domains
```

| 回 | HEAD | 終了 | 外側の時間 | 結果 |
|---|---|---:|---:|---|
| 1 | `0aa823b43`（後に修正して置き換えた） | 1 | 57 秒（00:04:39〜00:05:36） | fmt 成功、lint_default（clippy）が `typeck/text.rs` の `counterexample_value` の `_` の腕（`clippy::wildcard_enum_match_arm`）で失敗 |
| 2 | `6ebaa28b3` | 0 | 5 分 13 秒（00:07:05〜00:12:18） | fmt・clippy 成功、lib 2,154 件成功（ignored 34）、`golden` 2・`refinement_domains` 81 件成功、source_rules・skill_generated（生成 Skill の差なし）・spec_tally 成功 |

1 回目の失敗の原因は、実現の段が作らない形を `_` でまとめたことである。腕を項の形の列挙に直し（取り込む版に `_` は無い）、同じコミットに含めて（未 push のコミットを改めた）2 回目を走らせた。2 回目の後の変更は本記録だけである。

## 3. 書き直した・足した `.diag.json`

`BENITOITE_BLESS=1` の作り直しの差分を全件読んだ。(1) 文言・注記だけが変わった行 1 件（`refinement-e0474-record-unproved` に `unsupported` の注記が足された）、(2) 符号が変わった行 0 件、(3) 件数・位置が変わった行 0 件である。足した golden 5 件は新しい入力である。反例を持つ既存の golden（`refinement-e0474-argument` など）は値が整数だけなので変わらなかった。

作り直しの実行は、この単位と無関係な環境に依る出力 6 件（`concurrency/c12-deadlock.stdout`・`c12-group-released.stdout`、`modules/f18_directory.stderr`・`f18_hello.stderr`・`f18_implicit_shebang.stderr`、`patterns/todo195-decision-tree-budget.diag.json`）を消した（R60.02 と同じ）。採らずに `git checkout` で元へ戻し、`BENITOITE_BLESS` なしの `--test golden`（work の tests_related）が元の期待で通ることで確かめた。

| パス（`crates/benitoite/testdata/`） | 旧の大きさ | 旧の SHA-256 | 新の大きさ | 新の SHA-256 |
|---|---:|---|---:|---|
| `types/refinement-e0474-record-unproved.diag.json` | 754 | `d896f4b571739fa2644ba17c307b7e7c57700383703c6bb9c6b97701da9ab64f` | 886 | `f3da64f488af1ae89cd1d747884be40cd93f094f9d671aa40339ea40d6973d42` |
| `types/refinement-e0474-counterexample-show.diag.json`（新規） | — | — | 8988 | `aaf0fd97a9e991923f19277f8db7860c9fe827f4f21b1ab6b0476d41672c738f` |
| `types/refinement-e0474-unproved-nonempty.diag.json`（新規） | — | — | 765 | `ba990bd645233e8631caf80f8641d75f2f2782c3f537a560f3dbc9ea9f80feeb` |
| `types/refinement-e0474-unproved-atom.diag.json`（新規） | — | — | 754 | `56649a716ed5145c5aeca24ad5f0d7be2643b72134ffa62a044dcc310e814b8e` |
| `types/refinement-e0474-unproved-premise.diag.json`（新規） | — | — | 811 | `ae6ec7199a77f7e2d28f3e01782e5ca031958d4fbb9ef0eef434a949bd2de7ca` |
| `types/refinement-e0474-unproved-goal.diag.json`（新規） | — | — | 767 | `52092ba77894fa3c41af71b0c45ffa6d6c1c1ae9e5f5296aa4fecdc895561c7c` |

`refinement-e0474-record-unproved.diag.json` は R60.02 が足したもので、旧の値は R60.02 の記録の新の値と同じである。

### 3.1 反例の golden

`types/refinement-e0474-counterexample-show`（E0474 が 7 件）:

| 関数 | 反例の注記 |
|---|---|
| `nul` | `counterexample: v = '\u{0}'` |
| `apostrophe` | `counterexample: v = '\'', c = '\''` |
| `emptyMap` | `counterexample: v = Map.fromList([])` |
| `emptySet` | `counterexample: v = Set.fromList([])` |
| `zeros` | `counterexample: v = Bytes.fromList([0x00u8, 0x00u8, 0x00u8, 0x00u8]), b = Bytes.fromList([0x00u8, 0x00u8, 0x00u8, 0x00u8])` |
| `wide` | `counterexample: v = "𐀀€", s = "𐀀€"`（2 文字 7 byte） |
| `long` | 5000 文字の `v` を `"aaa…a…"` で閉じ、`s` も残りの大きさで `"aaa…"`。割り当ては 4096 バイト |

### 3.2 候補不足の 8 理由

| 理由（`UnrealizedReason`） | `{reason}` の語 | `unsupported` | golden |
|---|---|---|---|
| `NegativeMeasure` | `a measure is negative` | なし | なし（入力を作れない。下記）。lib の試験だけ |
| `StringLengthsInconsistent` | `the string byte length is inconsistent with its character length` | なし | 既存 `types/refinement-e0474-unproved-string`（R60.02） |
| `NonEmptyCollection` | `the candidate needs a non-empty collection` | なし | 新規 `types/refinement-e0474-unproved-nonempty` |
| `InvalidCharacterCode` | `the character code is not a Unicode scalar value` | なし | なし（入力を作れない。下記）。lib の試験だけ |
| `UnsupportedKey` | `a key of the candidate cannot be realized` | あり | 既存 `types/refinement-e0474-record-unproved`（作り直し） |
| `UnconstrainedAtom` | `an atom in the query has no value in the candidate` | なし | 新規 `types/refinement-e0474-unproved-atom` |
| `PremiseNotTrue` | `a premise is not true for the realized values` | なし | 新規 `types/refinement-e0474-unproved-premise` |
| `GoalNotFalse` | `the goal is not false for the realized values` | なし | 新規 `types/refinement-e0474-unproved-goal` |

入力を作れない 2 理由: 探索は、枝の線形の事実に現れる measure の鍵ごとに非負性の補題（B03、`proof/search/atoms.rs` の `Trigger::MeasureNonnegative`）を、文字の符号位置の鍵には範囲と代理対の除外の補題（B10、`Trigger::CharacterCodeRange`）を足し、候補は枝の線形の事実を全て満たすときだけ作る（`proof/realize.rs` の `candidate_from_model`）。枝の事実に無い鍵は値が無く、候補を作らずに `UnconstrainedAtom` になる。このため候補の measure は負にならず、符号位置は Unicode のスカラ値に収まり、実現の段の二つの検査は届かない守りである。探った入力は `NegativeMeasure` が 6 本（bytes・文字列・列の長さを負にする前提、選言の片方に負の長さ、負の整数と等しい長さ、文字数と byte 数の差）、`InvalidCharacterCode` が 8 本（範囲の上を越える前提、代理対の区間、`= 55296`、範囲の外の整数と等しい符号位置、選言、結論の側の範囲）で、どれも受理（空の型の前提を閉じた）か、有効な値の反例か、別の理由になった（m1macmini の `~/src/benitoite-m014/r603-probes/probes2`・`probes3`）。

## 4. 受理の変化

0 件である。根拠: 作り直した既存の golden 1 件は注記が一つ足されただけで、符号・主位置・件数は同じである。work の `golden`・`refinement_domains`（E0474 を名指しする期待を含む）と lib 全件が、期待を変えずに通った（第2.2節）。足した golden 5 件は新しい入力である。変更は E0474 の注記を組み立てる関数（誤りを出すときだけ通る）に限り、判定・義務・文脈の作り方は変えていない。

## 5. 推す案で進めた点

1. 未対応の区別を、`unproved` の注記を置き換えずに `unsupported` の注記を足す形にした。signatures.md 第1.1節の「`Decision::Unproved` は `unproved`」を保ったまま、D36 の未対応を `UnsupportedKey` に限って区別する（F-CONN の交換の分け方と同じ）。`NonEmptyCollection`・`UnconstrainedAtom` も判定の手続きの限りから来るが、交換では候補不足（`unproved`）に分けているので揃えた。
2. `proof/text.rs` の理由の語を利用者向けに言い換えなかった（第1.2節）。言い換えると F-CONN の承認済みの期待の `reason` の欄が変わるためである。語に「candidate」「key」が残る点はレビューで見てほしい。
3. bytes の反例は Show が無いので `Bytes.fromList([0x00u8, …])`／`Bytes.empty()` の式で示した（03-08 の Bytes の例と同じ字面）。
4. 上限の切り方は、06-04「結果の報告」の 4096 バイトを割り当ての全体に当て、値の中の切り方は 03-06「Scope」の Show（引用符と完成した逃がしを残す）に倣った。06-04 の規則は一つの値ごとの上限で、値の途中の逃がしを考えていないためである。複数の長い変数で `and {count} more` に至る形はソースからは作れなかった（長い文字列二つは steps の上限で E0475 になった）ので、lib の試験で確かめた。
5. 反例の golden を一つのファイルに 7 関数でまとめた。値の形ごとの表示は同じ関数を通るので、ファイルを分けずに表で読めるようにした。

## 6. 計画からのずれと申し送り

- **作れなかった golden**: 8 理由のうち `NegativeMeasure`・`InvalidCharacterCode` の 2 つ（第3.2節）。lib の試験が 8 種の全てを受け持つ。
- **.23・K10 へ**: `types/refinement-e0474-record-unproved.diag.json` の書き直し（第3節の表）と、足した golden 5 件。F-CONN の全件の書き出しの新しい入力になり、承認済みの期待に行が無い（R60.02 の 10 件と同じ扱い）。
- **.22 へ**: 02-10 に E0474 の節を書くとき、反例の値の書式（Show と同じ書式、bytes の式、全体の 4096 バイトと `and {count} more`）と `unsupported` の注記を書く。コードのコメントは今の節（03-06「標準の型クラス（初回リリース版）」・「Scope」、06-04「結果の報告」、02-10「診断コード」、01-12「篩を含む表層の検査と受理」）で根拠を示した。
- **型の表示との差**: 篩の述語の中の文字・文字列のリテラルは、R60.01 の `Ty::show` のまま Rust の `{:?}` で描く（例 `v = "abc"`）。反例の値だけが Show の逃がしになり、制御文字などでは同じ診断の中で二つの書き方が並びうる。型の表示を Show に揃えるかは R60.01 の読者の全体に及ぶので、この単位では変えていない（RV-R60.A で判断してほしい）。
