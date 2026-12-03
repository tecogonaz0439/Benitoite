# RV-D10-EN.01 の所見の処置

- 対象レビュー: [RV-D10-EN.01.md](RV-D10-EN.01.md)（2026-11-28、Claude）
- 処置作業: D10-EN.01b（2026-11-28、Antigravity Gemini 4 Neon）
- 基準コミット: `1c3cb273d2f8f51428565a5ed89120c621eedfc4`（ブランチ `m014/d10-en`）

## 所見ごとの処置一覧

| 所見 | 処置の内容 | 直したファイルと節 |
|---|---|---|
| **重 1**: 取り込みの順序と方針、`spec_coverage` 失敗、他章からのアンカー | 枝での一括取り込み（案 1・推す案）、部・回ごとの同時移行（案 2）、移行道具の先行用意（案 3）の三案を比較し、設計者の選択点 1 として独立させた。今の試行コミットの `spec_coverage` 失敗 25 件の扱い（案 1 なら枝上で既知として保持）を明記した。各回の検査に `python3 -I tools/spec-coverage/spec_coverage.py` の実行と、他章から入るアンカー付きリンクの機械抽出・更新手順（`02-09` L204 の 1 件を含む）を加えた | `d10/en/proposal.md` 8.1・8.4・10（選択点 1）、`d10/en/trial.md`「試行の後の検査の確認結果」 |
| **中 1**: 「—」の語の英語名と裏付けの整理 | 優先順（既存英語文書・診断 → Rust/Lean 識別子 → 外部一次資料 → 設計者選択）を 61 語へ当てはめ直した。指摘の 4 語を `minimal implementation`・`path base symbol`（`起点 = path base` と衝突回避）・`lower IR`・`unreachable branch`（用語集「前提」の `arm` 記述の改訂を含む）へ改めた。`ValueShape`・`entry_root`・`RangeIndex`・`Covers`・`ValueCtx`・`value_term`・`ArgSlot`・`NodeId`・`CompiledProgram`・`RunState`・`TokenKind::Error`・`ExecMode`・`first release`・`join_type` 等にファイルと行の裏付けを添えて区分 A（43 語）へ移した。「必ず抜ける文」は `terminating statement`（Go 仕様）へ一本化し、一次資料 PDF 未確認の語は「要確認」と記した。裏付けが不足・競合する 10 語だけを区分 C に絞り、一括採択を外して個別に選んでもらう表にした（`許可の関係` は造語を避ける `the Eff.Allows relation` を推す） | `d10/en/proposal.md` 1.3・10（選択点 9） |
| **中 2**: 【方針】の訳が暫定の意味を落とす | 【方針】（暫定の既定路線）の英語印として `[Provisional]`（推す案）・`[Tentative]`・`[Policy]`・太字記法の 4 案を語義で比較し、凡例に定義を書く方針を明記した。試行の英語版 `01-10-resources.md` も推す案の `[Provisional]` へ更新した | `d10/en/proposal.md` 1.2・10（選択点 3）、`docs/design/01-spec/01-10-resources.md`、`d10/en/trial.md` |
| **中 3**: 影響の一覧の漏れと件数の食い違い | 区分 A に `.claude/agents/impl-{low,medium}.md`、`.claude/skills/{benchmark,skill-eval}/SKILL.md`、`tools/skill-eval/README.md`、`crates/benitoite/testdata/interval-budget/README.md`、`formal/tests/batch5-exchange/README.md`、`formal/README.md` の全 16 行、`tools/bench/README.md` の全 4 行、`AGENTS.md` の L7・L63・L126・L147-158 を加えた（計 22 ファイル群）。区分 B に `crates/benitoite/src`（16 ファイル・74 行）と `tests`（5 ファイル・21 行）の計 21 ファイル・95 行の `// spec:`、`fuzz/`（7 ファイル・9 参照）、`regenerate-reference.py` L1・L119 を加えた（計 13 箇所群）。2.2 の 1,075 と 1,007 の食い違いを解消し、走査範囲・正規表現・見出し単位の数え方と再現コマンドを示した（1,156 ファイル・4,586 参照・4,781 見出し）。改造ディレクトリ自身（350 ファイル・1,099 参照）と `docs/todo/` の扱いを独立の節と選択点 11 にした | `d10/en/proposal.md` 2.2・7.1・7.2・7.3・10（選択点 11） |
| **中 4**: 1 回の量、`07-04` の切り方、分割章の途中状態 | B01（155.1 KiB）と B02（140.4 KiB）を較正の回とし、実測から B03 以降の量と分割数を決め直す方針を明記した。`07-04` の節サイズを実測し、節途中の空行境界（L367・L792・L1529）で切る 4 分割案（推す案）と 3 分割案を比べた。分割章の途中状態は `d10/en/parts/` の一時ファイルへ書き出して結合後に本体へ反映する案（推す案）と本体直接書き換え案を比べ、選択点 12 とした | `d10/en/proposal.md` 8.2・8.3・10（選択点 12） |
| **中 5**: 日本語版の保守規則と訳元版の記録 | 日本語版の追随時期について、同じ改造の中で同期する案（推す案）とリリースのときに同期する案を比べ、選択点 7 とした。既存の `docs/ja/reference/` に合わせて先頭注記へ訳元の版・基準コミットを記す形を定め、試行の日本語版にも反映した。`AGENTS.md`「改造の進め方」4 と `docs/ja/` の行を区分 A へ加えた | `d10/en/proposal.md` 4.2・4.3・7.1・10（選択点 7）、`docs/ja/design/01-spec/01-10-resources.md`、`d10/en/trial.md` |
| **中 6**: 両表記の細則と用語集「前提」の改め方 | 案 1 に五つの細則（英語版の語との一致、二重括弧の統合または次出送り、一般語の除外、複合語全体への付与と動詞形回避、用語集「前提」の「原語」を「英語版の対応する術語」へ改めること）を加えた。試行の日本語版の二重括弧 3 か所（L27・L66・L94）と複合語「エフェクトの操作（effect operation）」を直した | `d10/en/proposal.md` 5・10（選択点 6）、`docs/ja/design/01-spec/01-10-resources.md`、`d10/en/trial.md` |
| **軽 1**: 試行英語版の規範語のずれ | 英語版 `01-10` の L9（`must be closed` → `needs to be closed`）、L29（`may be listed` → `can be listed`）、L48（`may fail` → `can fail`）、L49（`may be used` → `can be used`）、L60（`may hold` → `can hold`）、L92（`may also be bound` → `can also be bound`）を修正し、1.1 の対応表に構文上の可能性・能力（`can`）と許容（`may`）の例を明記した | `docs/design/01-spec/01-10-resources.md`、`d10/en/proposal.md` 1.1、`d10/en/trial.md` |
| **軽 2**: 英訳の小さな追加と脱落 | 英語版 `01-10` の L84（`an unreceived failure` → `a failure that no other caller has received yet`）、L90（`static`・`before execution` を削除）、L92（`explicitly`・`automatically` を削除）を原文どおりに直した。1.1 に原文にない限定語を補わない原則を明記した | `docs/design/01-spec/01-10-resources.md`、`d10/en/proposal.md` 1.1、`d10/en/trial.md` |
| **軽 3**: `builtin function` と `built-in function` の綴り差 | B01 で用語集 L233 の `builtin function` を既存英語文書（Skill・診断の計 12 か所）に合わせて `built-in function` へ統一する案を推し、点検項目と選択点 8 に加えた | `d10/en/proposal.md` 1.3・6・10（選択点 8） |
| **軽 4**: 固定見出し「前提」の訳の選択肢 | 2.1 と選択点 4 に `Background`（推す案）・`Prerequisites`（試行の暫定訳）・`Assumptions` の三案を並べて理由を記した | `d10/en/proposal.md` 2.1・10（選択点 4）、`d10/en/trial.md` |
| **軽 5**: 見込みモデルの改善と合計一致、日本語版の写し作成法 | 固定時間（5〜10 分 × 23 回 ＝ 1.9〜3.8 時間）と性質別の変動時間（7〜18 秒/KiB、計 10.4〜18.6 時間）＋最終統合（0.8〜1.5 時間）へ分け、表の行和と合計（案 A: 13.1〜23.9 時間）を完全一致させた。元の日本語を写して注記だけ差分編集する案 B（推す案、約 10.5〜19.5 時間）を加え、レビューの見立て（約 10.4〜22.2 時間）との整合を示した | `d10/en/proposal.md` 9.1・9.2・10（選択点 6） |
| **情報 1**: 原文の食い違い 3 点の行き先 | 英訳では元の意味のまま訳して記録を集め、D10 の R 段・K10 内容反映の回で直すか `docs/todo` へ登録するかを設計者に問う節と選択点 10 を設けた | `d10/en/proposal.md` 3.3・10（選択点 10）、`d10/en/trial.md` |
| **情報 2**: 他章の節名の暫定訳の照合 | B23 の最終統合検査に、本文中で引用している他章の節名（`「...」` / `"..."`）と `headings.tsv` の突き合わせ照合を加えた | `d10/en/proposal.md` 8.2・8.4、`d10/en/trial.md` |
| **情報 3**: `headings.tsv` の検索鍵 | `headings.tsv` は `(chapter, ja_heading)` の組を鍵として引く前提であることを 2.3 と 7.2 に明記した | `d10/en/proposal.md` 2.3・7.2 |

## 処置の確認の所見（RV-D10-EN.01-confirm）

- 対象確認: [RV-D10-EN.01-confirm.md](RV-D10-EN.01-confirm.md)（2026-11-28、Claude、重 0・中 1・軽 4）
- 処置作業: D10-EN.02（2026-11-28、Antigravity Gemini 4 Neon）
- 基準コミット: `b18efca103c8dc729af283524648163a1f459c3e`（設計者の 12 点の決定とあわせて反映）

| 所見 | 処置の内容 | 直したファイルと節 |
|---|---|---|
| **中 1**: 日本語版の先頭注記の「翻訳元」が事実と合わない | 訳元を版の番号（`0.0.13`）ではなく英語版のコミットで記す形へ改め、未コミットの作業時点では `訳の元: 英語版 <commit>` の仮欄を置き取りまとめがコミット後に書き込む運用を明記した。初回の作り方（基準 `892867ded` の日本語章から英語版を訳し、日本語版は同じ元の章の写しに注記を足して作った）を修正案の第 0 節（点 7）と第 4.2 節に明記し、試行の日本語版と `trial.md` を更新した | `d10/en/proposal.md` 0・4.2、`docs/ja/design/01-spec/01-10-resources.md` L3、`d10/en/trial.md` |
| **軽 1**: 英語版 `01-10` L84 の理由の文が倒置で読みにくい | `Rationale:` を非倒置の語順（`A failure that no other caller has received yet is discarded only when the continuation of the caller that first requested release is discarded by cancellation, so that a failure awaited by an uncancelled caller is not lost.`）へ直した | `docs/design/01-spec/01-10-resources.md` L84、`d10/en/trial.md` |
| **軽 2**: `07-04` の 4 分割の B20 が上限（275 KiB）を超える | 空行境界を L454・L871・L1529 へ動かし、B18（176.3 KiB）・B19（175.1 KiB）・B20（246.0 KiB）・B21（160.2 KiB）の 4 回すべてを上限 275 KiB 以内（最大 246.0 KiB）へ揃えた | `d10/en/proposal.md` 8.2・8.3 |
| **軽 3**: 案 B の見込みの値の導き方が書かれていない | 変動時間（10.4〜18.6 時間）に 0.7〜0.8 を掛け、固定時間（1.9〜3.8 時間）と B23（0.8〜1.5 時間）を足す計算式を明記し、値を 10.0〜20.2 時間（中心 15.1 時間）へ揃えた。決定 6（全出現両表記）の影響は B01 の実測で較正する旨を添えた | `d10/en/proposal.md` 9 |
| **軽 4**: 区分 C の 5 の根拠とエフェクトの包含の `subeffecting` 併記 | 区分 C の 5（合成ノード・由来位置）の注記を「`crates/benitoite/src/typeck/interval/identity.rs` L23・L30 に区間解析用の `Origin` と `enum Synthetic` がある（02-02 の合成ノードより狭い用途）」へ改めた。区分 A のエフェクトの包含に `subeffecting` を併記した。あわせて設計者の決定 9 に従い区分 C の 6 を `call stack` へ確定した | `d10/en/proposal.md` 1.3 |
