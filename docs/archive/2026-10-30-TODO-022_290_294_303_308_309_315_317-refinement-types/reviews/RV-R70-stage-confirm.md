# RV-R70-stage の処置の確認

- 日付: 2026-11-28
- 担当: Claude（Opus）
- 対象: 統合の枝の先頭 `570854afabba47194b2fcbb914dd975bd6699053`（R70.S-fix の取り込み）
- 基準: 段末レビューの対象 `a3cfbef40aa5e56e571c92433810c4709bac422f`
- 元のレビュー: [RV-R70-stage-chatgpt](RV-R70-stage-chatgpt.md)、処置の方針: [RV-R70-stage-chatgpt-handling](RV-R70-stage-chatgpt-handling.md)、実施: [R70.S-fix の結果](../r70/r70.s-fix/results.md)
- 方法: `git diff a3cfbef40 570854afa` と現行のソースを読んだ。cargo・lake・全比較は走らせていない。実行したのは `r70.24/test_collect.py`（書き込みなし、`python3 -B`）だけで、1 件成功した。CLI の振る舞いは、どれもコードを読んで判断したものである。
- 設計者の決定（2026-11-28）: 中 3 は版 1 のまま。重 1 は K10 の未完の項目として登録する。

## 所見ごとの確認

| 所見 | 結果 | 根拠 |
|---|---|---|
| 重 1 本体別の証明上限 | 登録は済んだ（K10 では未完のまま）。軽い欠けが一つある（新しい軽 1） | `r70/checks.md` の「K10 へ渡す比較への影響」に「F4 の未完項目」の行を足し、定義と所有パッケージの対応付け、関数属性と所有者別の継承値の受け渡し、`settings-entry` の `fixed` 9,000・`inherits` 17,000・`Dep.inherits` 100,000 の受け入れ試験、`productionLimit` と `comparisonLimit` を別に照合すること、製品の上限を超えた応答の有無、`result.ok`、証明書の拒否件数を書いた。Lean を先に改めることと、R70 では記録だけにすることも書いた。「F4 の補足」の行には `Bounded.bnt` の 20,621→20,622 と、`disequality-10` の非既定の点（途中版は 25,000 で拒否、50,000・200,000・400,000 で受理）がある。既定の 100,000 の Lean の結果を流用しないことも書いてある。測定点は `r70.e-fix2/results.md`「R70.24 の 5 点と U04」と食い違わない。`r70/r70.26/results.md` は重 1 の要点を書いて F4 へリンクしている。境界の二点は F4 の補足の行だけにあるが、リンクで辿れるので足りる |
| 中 1 `--secrets` の値の表示 | 指摘の三経路は閉じた。分離した値の経路が残る（新しい軽 2） | `cli/mod.rs` に共通の `usage_argument` を置き、引数の字面を使用法の誤りに入れる箇所のうち `--secrets=` が届く四つで使う。四つは `--version=json` の余分な引数（mod.rs 314）、`check` の余分な引数（mod.rs 387）、`package` の未知のオプション（package/mod.rs 101）、`skill` の未知のオプション（skill/mod.rs 408）である。字面を入れる残りの箇所は `--secrets` が届かない。`run` の未知のオプション（mod.rs 434）、`fmt`（args.rs 118）、`test`（args.rs 283）はいずれも登録のオプションの分岐の後にあり、skill/mod.rs 414 は `-` で始まらない引数だけを扱う。登録のオプションは `=` を要するので（registration.rs）、`--secrets 値` と書いても値は登録の誤りとして名前だけを示す。試験 `unsupported_commands_hide_secret_option_values` は三経路ごとに終了 2・名前あり・目印なしを確かめる。目印の有無で判定するので、どの経路が退行しても捕まえる。`check` の経路は既存の `cli_process.rs` の表（`unexpected argument `--secrets``）が全文を照合している |
| 中 2 診断の順 | 閉じた | `check_report.rs` は診断を `ReportDiagnostic`（値・対象の添字・`docExampleId`）の一つの列に発行の順で積み、その添字を `diagnosticIndex` にする。設定だけの診断は `targetId: null` のまま並べ替えない。通常の `--diagnostics=json` も、全ての空プロジェクトの設定を検査してから（`validate_empty_projects`）各入口を検査する。報告の `prepare_all` も同じ順なので、設定だけの診断が複数あってもその順を保つ。設定と対象の診断が交互に出る形は、どちらの形式にも構造上ない（入口を持つ root の設定の診断は、その対象の通常の診断に入る）。内部の誤り（`diagnose`）は、失敗の時点の対象の添字を付けて末尾に積み、通常の出力と同じ位置に来る。試験 `test_check_report_preserves_config_and_entry_diagnostic_order` はレビューの対照で、符号・重さ・主位置の列と `diagnosticTargets` を両形式で照合する。版 2 にも順の変化がある（新しい軽 3） |
| 中 3 版 1 の `limits` | 閉じた（記録） | `r70.25/design-updates.md` に 06-01 の行を足し、版 1 で未解決なら `null`、既定値で補わないこと、設計者の決定、v0.0.13 に欄が無いことを書いた |
| 中 4 `check_with_limits` | 閉じた。文言に軽い不整合がある（新しい軽 4） | `size_override_diagnostics` が `max_call_stack`・`wasm_memory`・`wasm_transfer` の三つを、設定と CLI と同じ `parse_stack_size`・`parse_wasm_size` で検証し、バイト数を照合する。誤りは全部集めて返す。`proof_steps` と `wasm_fuel` は字面を持たない `NonZeroU64` で、許す範囲は 1〜u64::MAX なので、検証する対象はない。比べるのはバイト数だけなので、同じ値の別の表記（`65536KiB`・`67108864`・`64MiB`）は断らず、字面・値・出どころを保つ。公開の型 `SizeLimitInput`・`LimitOverrides`・`CheckResult` と署名は変えていない（新しい関数は `pub(crate)`）。CLI は `check_with_limits` を通らず（呼び出しは pipeline.rs の試験だけ。ほかのクレート・examples・fuzz にもない）、`pipeline::check` は全欄 `None` を渡すので、既存の経路の受理と拒否は変わらない。E0930 を主位置なしで返すのは妥当である。埋め込みの入口にはソースの位置が無く、S05 の「値の元位置は設定を検証するときに使い、診断の主位置にする」は設定から読んだ値だけに当てはまる。設定の経路の `invalid_value` は、鍵の名前と主位置（`field.value.span`）を以前と同じに保つ |
| 軽 1 反映の一覧 | 閉じた | `r70.25/design-updates.md` に 06-09・01-02・02-10（E0930〜E0933、任意名の E0927）・06-01 の `formats.runPreflight: [1]` の案を足し、100,000 の理由に「R70.24 の、解き手の直しの前の最適化したビルドでは」の限定を加えた。リンク先の見出しは全てある |
| 軽 2 採取器 | 閉じた | `collect.py` の欄を `obligationIdsWithProvedLeafAfterExhaustion` などに改め、`set` で一つの義務を一度だけ数える。`r70.24/results.md` に旧欄名と新欄名の対応、保存済みの要約が旧欄名のままであること、U04 に影響しないことを書いた。`test_collect.py` は指摘の合成記録（`stepsExceeded(10), proved(1), unproved(2)`）、打ち切りの前だけに成功がある義務、成功した葉が複数ある義務、集計の二欄を確かめ、今回の実行でも成功した |
| 情報 1 最終の再検査の証拠 | 残る（手順だけを記録した） | `r70.e-fix2/formal-check-interval-final-replay.md` にコマンドと残す欄を書いたが、`lake build surfaceCheck` が 20 分で止まったため、最終版の要約はまだ無い。取りまとめの再採取が要る。手順の書き方に直す点がある（新しい軽 5） |

受理と拒否・符号・主位置の変化: 変わったのは三つで、使用法の誤りの文言（`--secrets` の値を伏せる）、`--report=json` の診断の並びと `diagnosticTargets`、埋め込みの入口だけで出る新しい E0930 である。言語の受理条件、ゴールデンの期待値、設定の経路の E0930 の主位置は変わっていない。規約の面では、新しい文言を `settings.rs` の子のモジュール `text` に置いたこと、コメントが日本語で設計書の節を引いていること、試験の外に `unwrap` も添字も無いこと、試験の先頭に関門のコメントがあることを確かめた。

## 新しい所見

### 軽 1　F4 の未完項目に、実装メソッドの継承値とヘッダの制約が明記されていない

- 場所: `r70/checks.md`「K10 へ渡す比較への影響」の「F4 の未完項目 — 段末レビューの重 1」の行
- 問題: レビューの修正案は、属性の無い入口・依存・**実装メソッド**にも所有者の継承値を届けること、メソッドのヘッダには明示の属性を置けないので、要るなら交換の仕様の再審査に戻すことを挙げていた。登録した行は「関数属性と所有者別の継承値を Lean の比較に渡す」とだけ書き、メソッドに触れていない。
- 根拠: RV-R70-stage-chatgpt の重 1 の修正案。
- 修正案: 行に「実装メソッドを含む、属性の無い本体にも所有者の継承値を届ける。メソッドのヘッダに明示の属性を置けない点は、交換の仕様の再審査で扱う」を足す。受け入れの試験にメソッドを一つ含めるかを、K10 の計画で決める。

### 軽 2　分離した値として消費された `--secrets=…` が、使用法の誤りにそのまま出る

- 場所: `crates/benitoite/src/cli/effect_limit.rs` の `parse`（`INVALID_EFFECT_NAME`）、`cli/mod.rs` と `cli/tools/args.rs` の `--allow-effects` の分離した値、`cli/tools/skill/mod.rs` の `--agent` の分離した値（`UNKNOWN_AGENT`）
- 問題: 値を書き忘れたオプションの次に登録を書くと、その字面がそのオプションの値として読まれ、誤りの文に全文が出る。例は `benitoite run --allow-effects --secrets=/p main.bnt`（`test` も同じ）の「invalid effect name `--secrets=/p` in `--allow-effects`」と、`benitoite skill install --agent --secrets=/p` の「unknown agent `--secrets=/p`」である。どちらもコードを読んで判断したもので、実行はしていない。処置の方針は「使用法の誤りに引数を渡す箇所で `--secrets` の値を共通に伏せる」であり、この二つの経路はその範囲に入る。ほかに `package --path --secrets=/p` もパスとして読まれ、その後の診断に出うる（使用法の誤りではない）。
- 根拠: `takes_option_value` と `skill` の `--agent` は、次の引数が `--` で始まっても値として消費する。`effect_limit::parse` と `UNKNOWN_AGENT` は値を `{name}` に差し込む。
- 修正案: 分離した値を受け取るとき、`--secrets=` で始まる字面は `usage_argument` を通して伏せる。または、`--` で始まる分離した値を「値が無い」（`MISSING_OPTION_VALUE`）として断る。どちらにしても `unsupported_commands_hide_secret_option_values` に `run --allow-effects`・`test --allow-effects`・`skill install --agent` の三つを加える。重さを軽とした理由は、別のオプションの値の書き忘れが重なったときだけ起きるからである。漏れる内容は中 1 と同じなので、段の受け入れの前に直すかを取りまとめが決める。

### 軽 3　版 2（`--doc`）の報告で、通常の診断と文書例の診断の順が入れ替わったが、記録と試験が無い

- 場所: `cli/tools/test_runner/check_report.rs` の `prepare_all`、`r70/r70.s-fix/results.md` の中 2 の行
- 問題: 処置の前の `value()` は、一つの対象の中で文書例の診断を先に、入口の通常の診断を後に並べていた。処置の後は通常の診断が先になる。通常の出力（`docs.rs` の `run`）は `validate_prepared` で通常の診断を書いてから例を書くので、新しい順の方が正しい。ただし、この変化は結果の記録に書かれておらず、通常の診断と例の診断が一つの対象に混ざる形の試験も無い（既存の `doc_report_preserves_partial_unknowns_and_option_rejections` は例の診断だけを扱う）。
- 根拠: 基準と先頭の `check_report.rs` の差分と、`docs.rs` の 241〜300 行付近。
- 修正案: `results.md` の中 2 の行に版 2 の順の変化を一文で書く。型の誤りを持つ入口と、警告か誤りを持つ `check` の例で、`--doc --check --diagnostics=json` と `--report=json` の符号の列と `docExampleId` を照合する試験を加える（D10 か K10 の作業でよい）。

### 軽 4　埋め込みの入口の E0930 が、診断の表の説明・反映の一覧と合わない

- 場所: `crates/benitoite/src/diag/codes.rs` の E0930（説明の文「The location covers the entire string literal.」）、`settings.rs` の `text::SIZE_MISMATCH`、`r70/r70.25/design-updates.md` の 02-10 の行
- 問題: 新しい E0930 は主位置を持たず、字面とバイト数が合わないときは、表の理由の三つ（`decimal`・`stack_units`・`wasm_size`）に無い理由を使う。表の説明は位置が文字列の全体を覆うと述べ、生成した Skill の診断の文書にも食い違いの理由は載らない。02-10 に足す行も「上限値の不正」とだけ書き、埋め込みの入口の形に触れていない。
- 根拠: `size_override_diagnostics` と `invalid_value(name, None)`。
- 修正案: 02-10 の反映の行に「埋め込みの入口（`check_with_limits`）で検証した指定の誤りは主位置を持たず、字面とバイト数が合わないときは食い違いの理由を示す」を足す。表の説明の文を「設定から読んだ値では、位置は文字列の全体を覆う」に限定するか、食い違いを表の理由の鍵に加えるかを D10 で決め、変えたら `gen_skill` で作り直す。

### 軽 5　再採取の手順が `timeout` を前提にし、未追跡の入力を記録しない

- 場所: `r70/r70.e-fix2/formal-check-interval-final-replay.md`「取りまとめが実行するコマンド」「要約に残す欄」
- 問題: 手順はどのコマンドも `timeout -k 5s 20m` を使う。AGENTS.md「テストの運用」は、長い検査で `timeout` のあることを前提にしないと定めている（macOS の標準の環境には無い）。また、識別子を `git diff HEAD` の SHA-256 で取るので未追跡のファイルが入らず、07-03「結果の保存と引用」が求める未追跡の入力の SHA-256 が欠ける。
- 根拠: 手順の本文、AGENTS.md「テストの運用」、07-03「結果の保存と引用」。
- 修正案: `timeout` の行は「ある場合だけ使い、無ければ実行時間と進み具合を見張る」と書き換える。`git status --porcelain --untracked-files=all -- crates/benitoite formal` の一覧と、未追跡の各ファイルの SHA-256 を残す欄を加える。

## 判定

中 1・中 2・中 4 の修正、中 3・軽 1 の記録、軽 2 の採取器は、方針のとおりに処置されている。重 1 は K10 の F4 の未完の項目として登録した（K10 では未完のまま）。情報 1 は再採取の手順だけで、まだ残っている。新しい所見は軽 5 件で、段の受け入れを止めるものは無い。軽 2 は中 1 と同じ内容が漏れるので、段の受け入れの前に直すかを取りまとめが決める。残りは D10・K10 か、再採取の前の手順の修正で扱える。
