# D10 の取り込みと K10 の反映のレビュー

担当は Claude（Opus 5.5 のサブエージェント）。2026-11-30。対象は `e7a57fd92` と `e47538a61`。以下は担当の報告の本文である。

## レビュー結果（e7a57fd92 の取り込みと e47538a61 の反映）

作業木は変更していません。ビルドもしていません。走らせたのは読むだけの検査です。
- `check_headings.py --include-lean`: 6,023 件を検査し、無効は 0 件でした。
- `spec_coverage.py`: 初回リリース版の完了条件に未記入はありませんでした。
- 変更した章の相対リンクと錨: 自作の照合で、壊れた錨は 0 件でした。数式の角括弧による偽陽性は除いています。
- 英日の訳元の印（15 章）: 全章で現行の英語版の blob と一致しました。

### 判定: 条件付きで可（中-1 を直すこと）

衝突の解消で、処理の変更が失われた箇所は見つかりませんでした。設計書の主要な記述も今の実装と一致しています。ただし 01-12 の日本語版に、取り込みでの訳し漏れが一件あります。

---

### 重
なし。

### 中

**中-1 日本語版 01-12 に、K10 の測度の簡約の追加が入っていないのに、訳元の印は最新になっている**
- 場所: `docs/ja/design/01-spec/01-12-core-calculus.md`「閉じた述語の評価と捕捉」の 4245 行付近。英語版では「Closed predicate evaluation and capture」の 4166〜4170 行付近です。
- 問題: 英語版は取り込みで次のように変わりました。
  - 「Before linearizing integer comparisons…」の段落から、リストの長さの置き換えの文を除いた。
  - その後に二段落を加えた。一つは測度が構成値の欄を直接読む場合（`Measure.input` との照合と七つの測度）、もう一つは像のない欄の既定の観測（空の値・NUL、整数 0）の段落である。
  - 日本語版は、旧い文「リストの長さを取る位置では、同じ照合を通ったリスト欄の項の長さに置き換える」を残したまま、二段落を欠いています（日本語版に `Measure.input` は 0 件、英語版は 1 件）。
- 根拠:
  - 取り込みでの増減は、英語版が +7 −4 行、日本語版が +5 −4 行です。日本語版の +5 には訳元の印の行を含みます。
  - K10 側（`3d3262f8d`）の旧い日本語の設計書には、この段落がありました（4243 行「測度が構成値の欄を直接読むときは…」）。
  - それでも訳元の印は現行の blob `1b0a4482…` に更新されています。merge.md の「見出しの数・水準・順序を照合した」は、見出しの照合なので、段落の欠けを検出できません。
- 直しの案:
  - K10 の旧い日本語の文（`3d3262f8d` の当該段落）を基に、二段落を英語版に合わせて入れ、旧い文を消す。
  - 同じ取り込みで変えた 07-04・07-03 の日本語版も、段落の単位で照合し直す。行数の照合では 07-04 と 07-03 に欠けは見つかりませんでした。

### 軽

**軽-1 07-04 の `proofSteps` の一致の検査を、関数のヘッダだけと読める**
- 場所: 英語版 07-04「Exchange format versions」の 893 行付近「A function header’s `proofSteps` preserves an explicit attribute and, when present, must match the effective value.」。日本語版も同じです。
- 根拠: 実装では、実装メソッドのヘッダにも `proofSteps` を書きます。Rust の `exchange.rs` は、`implementation.is_some()` でもヘッダへ明示値を書きます。Lean の `Convert.lean::SurfaceDef.validateMethodProofSteps` は、メソッドでも実効値との一致を検査し、実装とメソッドの鍵の両方を要求します。
- 直しの案: 「A function or implementation-method header’s `proofSteps` …」とし、日本語版も「関数・実装メソッドのヘッダ」とする。

**軽-2 独立入力の README の版が古い（引き渡しの一覧の外）**
- 場所: `formal/tests/{batch2,batch3,batch4,batch5,extensible}-exchange/README.md`。
- 問題: いずれも「corpus 20」のままですが、各フィクスチャの `corpus.json` は `"version": 21` です。`try-exchange/corpus20.json` も、名前は 20 で中身は 21 です。
- 直しの案: README を corpus 21 に直す。ファイルの名前は、参照する台本と合わせて直すか、名前が版を表さないことを README に一言書く。named-exchange の README の「を使う。 利用者本体…」にある全角句点の後の余分な空白も、ついでに直す。

**軽-3 新しい術語が用語集にない**
- 場所: `docs/design/00-overview/00-04-glossary.md`（日本語版も）。
- 問題: 今回 01-03・02-09・06-01・06-09 に入った「single-file entry」（単一ファイルの入口）、「project」の入口、「preflight report」（実行前の確認）が、用語集にありません。AGENTS.md「文章の規範」は、新しい術語を用語集へ加えることを求めています。
- 直しの案: 用語集に行を足す。訳語が定まっていなければ、他言語の用例とあわせて設計者に問う。

**軽-4 入口のファイルの `limits` の扱いが 01-02 から読めない**
- 場所: 英語版 01-02「File header」の表の「Limits」の行（499 行）。日本語版も同じです。
- 問題: 文法の `HeaderItem` は、どのヘッダにも `limits` を許します。本文は「`package.bnt` の header に一つまで」と書くだけです。実装（`modules/package.rs`）は、入口のファイルや取り込むモジュールの `limits` を E0931 で断ります。
- 直しの案: 「`package.bnt` 以外のヘッダの `limits` は E0931」と一文を足す。

**軽-5 01-02「Modules and imports」の文法の断片が、後の節の規則を先に引く**
- 場所: 英語版 01-02 の 446〜450 行（日本語版も）。
- 問題: `Type = QualUpper [ TypeArgs | ScopeArgs ]` と `ScopeArg … | EndpointArg` は、効果の節（746〜749 行）で定める `TypeArgs`・`EndpointArg` を参照します。末尾の EBNF の全体では問題ありませんが、この断片の「all other rules are the same as in Grammar」の時点では未定義です。
- 直しの案: 断片の直後に「`TypeArgs` と `EndpointArg` は『Effects』の節で定める」と注記する。

### 情報

- **情報-1 衝突の解消**: pipeline.rs・typeck/context.rs・interval/flow/range.rs・typeck/text.rs・exchange.rs・check.sh・test_policy.py・test_range_exchange.py を調べました。共通の祖先から各親で加えた行を取り込みの結果と照合し、失われたのは日本語の見出しの引用だけでした。それ以外の処理の行に欠けはありません。
  - check.sh は、D10 の `heading_refs`（`--include-lean` 付き）と K10 の `python_syntax` を、両方とも自動選択と単位の表に残しています。
  - test_policy.py は、K10 の `ADOPTION_SCRIPT` の入力と、D10 の全章の写し・見出し検査の試験（Lean の参照の正負を含む）を、両方とも残しています。
  - pipeline.rs の `check_reachable` が `cfg(test)` だけになったのは、K10 側の変更を採ったためです。
- **情報-2 実装との照合で一致を確かめた点**:
  - corpus 21・table 10（`Exchange/Refined.lean`）と、版 20 を標準表の識別子より先に拒否すること（`V19.readHeader`）。
  - `effectiveProofSteps` が 1〜`u64::MAX` か `null` であること（`CheckInput.lean`・`ConstantProofSteps.lean`）と、継承値が選択済みの本体と固定の本体を上書きしないこと（`withInheritedLimit`）。
  - 依存の上限の順（依存の設定 → CLI → 既定。pipeline の試験と一致）と、固定の前処理予算 100,000（`typeck/limits.rs`）。
  - E0475 の説明（`diag/codes.rs`）、`runPreflight` が `--version=json` の `formats` に載らないこと、`BENITOITE_DEV_PROOF_ATTEMPTS` が構成によらないこと、E0930〜E0933 の行。
  - 束縛の反射性（`CheckValueBinding.bindingAs?` が正規形の一致を要求すること）と、同じ形の篩の例外（k10.c-lean の 2026-11-30 の記録）。
  - 07-04 の日英は、追加した段落の内容が対応しています。
- **情報-3 引き渡しの一覧（RV-K10.09-handling の「D10 へ」と段末の直し）**: H06・H18・H29・H36・H37・H38、版 21、定数と照会ごとの上限、束縛の関係、同じ形の篩の例外、`returned_body_mark` の範囲は、すべて反映されていました。追加した文に、未実装・未決の事項はありません。TODO-341 の引用は規約の形です。
- **情報-4 TODO-380 の状態**: 状態の欄は「改造を終えて設計書に反映したら閉じる」です。今回の 07-04 の定数の上限の記述で反映済みになったので、改造を閉じるときに閉じる対象に含めてください。
- **情報-5 merge.md の基準の ID の誤り**: merge.md が記録した `--base ce73484b5ad1f8fd…` は存在しない ID で、正しくは `ce73484b5bca9640…` です。記録には既にそう書かれていますが、次の作業でも ID は `git rev-parse` から取ってください。
- **情報-6 check.sh の資料のパス**: K10 が check.sh に置いた `adoption_syntax_path` は、改造のディレクトリ（`docs/2026-10-30-…/k10/k10.05/verify_adoption.py`）を直接指しています。改造を `docs/archive/` へ移すときに、このパスも直す必要があります（V10 での申し送りの候補）。
