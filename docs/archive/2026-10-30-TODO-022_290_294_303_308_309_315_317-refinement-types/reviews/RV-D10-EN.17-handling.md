# RV-D10-EN.17 の処置記録

本記録は、`RV-D10-EN.17.md`（B17 および `RV-D10-EN.16` 処置のレビュー、重 0・中 1・軽 6・情報 5）の判定 1〜6、全所見、および設計者の決定（「副次的な通信」の英語を `secondary communication`／`secondary OS communication` に揃える）に対する処置をまとめたものである。すべての処置と `check_terms.py` の自己検査（23/23）・処置対象 7 章の再照合・全 43 日本語版ファイルの訳元 blob SHA-1 一致確認を終えたうえで、`07-04` の全 21 見出しの決定と B18（`07-04` L1–L454）へ進んだ。

## 1. 所見ごとの処置一覧

| 番号 | 重要度 | 対象 | 処置 |
|---|---|---|---|
| 判定 1（中 1・設計者の決定） | 中 | `docs/design/00-overview/00-01-goals.md` L37、`docs/design/01-spec/01-12-core-calculus.md` L4965・L5119、`docs/ja/design/` 同 2 章 L3、`B01.md` 2、`B08.md` 7.2、`B18.md` 5 | 設計者の決定に従い、原文「副次的な通信」の英語を `07-01` に揃えて `secondary communication`（原文が「OS の」「OS が行う」と書く箇所は `secondary OS communication`）とした。英語版 `00-01` L37 を `secondary communication` に、`01-12` L4965 を `isolation of secondary communication` に、`01-12` L5119 を `isolation of underlying entities or secondary communication` に直した（`01-12` は `d10/en/parts/` ではなく本体を修正）。`docs/design/` 全体で `side-channel` の残存が 0 件であることを確認した。両章の日本語版は注記を付けない語であるため本文は変えず、L3 の「訳の元」blob を更新して `B01.md`・`B08.md` の表を更新した。`07-04` の 5 箇所（B18 の L153・L252、B19 の L836・L849、B20 の L977）にもこの英語を適用し、語・行・理由を下記第 2 節と `B18.md` 第 5 節に記録した |
| 判定 2（軽 1〜軽 4） | 軽 | `07-01` L72・L102、`07-02` L36・L64・L66・L82、`07-03` L23・L27・L107・L171・L220・L238・L462、`B17.md` 2・3.1・3.2・3.5・4 | 英語版の全 13 箇所を修正案どおりに直した（`07-01` L102 `Only the synthesized adapter outer wrapper imports an internal failure-reporting function, through which it reports a numeric category, the requested amount, and the limit;`、L72 `` `run` compiles the checked program that was matched, and `test` retains the matched and compiled artifacts and executes them directly ``；`07-02` L64 `Separates short comparisons sustainable on ordinary changes from ...`、L66 `before the main measurement`、L36 `Lua (the official implementation written in C)`、L82 `the VM executes the standard library written in OCaml`；`07-03` L23 `(Japanese translation: *Tantai Tesuto no Kangaekata/Tsukaikata*)` を補記、L27 `and readability` へ戻し同書原語の `maintainability` との違いを `B17.md` 第 4 節 #7 に記録、L220 ``Because purity of messages and single evaluation of their display (`Show`) cannot be distinguished from results alone``、L171 `Missing correspondences for any relevant definition, mismatches, ...`、L238 ``(reporting warnings; `check` exits with status 0 and `run` executes the script)``、L107 ``When rewriting, `.exit` may be absent, and the actual exit status is written.``、L462 `according to each machine's workload at the time`）。`B17.md` の Check 1（`07-03` `term` 18 → 19、L238 `exits with status 0`）・Check 5（`07-02` 9 → 7、3 章計 52 → 50）の記録も更新した |
| 判定 3（軽 5） | 軽 | `docs/ja/design/07-quality/07-01-security-model.md` L74、`docs/ja/design/06-tooling/06-01-cli.md` L260、`B16.md` 2・5、`B17.md` 2・5 | 2 箇所の「組み込みエフェクト（effect）」を、用語集の「組み込みのエフェクト」（`built-in effect †`）に合わせて「組み込みエフェクト（built-in effect）」へ直した。Check 2a = 0 件、注記数不変（`06-01`: 276、`07-01`: 174）を確認し、`B16.md`・`B17.md` の第 2 節（JA サイズ・blob）と第 5 節（迷った点）へ追記した |
| 判定 4（軽 6） | 軽 | `B17.md` 3.1 | 規範の語の一覧を訂正した。「できる」の系を 44 行 → **47 行**（`07-01`: L62・L112 を補い 16 行、`07-02`: 2 行、`07-03`: L410 を補い 29 行。完了形 `07-03` L255 と条件形 L320・L569 は別記）、「てよい」の系を活用形込みで 4 行 → **6 行**（`07-03` L107「なくてもよく」〔軽 4 で `may` へ修正〕と L434「付けるだけでよく」〔`requires only`〕を追加）へ改めた |
| 判定 5 | blob 更新 | `00-01`・`01-12`・`07-01`・`07-02`・`07-03` の日本語版 L3、`B01.md` 2、`B08.md` 7.2、`B16.md` 2、`B17.md` 2 | 英語版を直した 5 章（および判定 6 の `02-05`）の日本語版 L3 の「訳の元」blob SHA-1 を埋め直し、全 43 日本語版ファイル（既訳 42 章＋`README.md`）の訳元 blob が現行の英語版と一致すること（不一致 0 件）を確認した。`B01.md`・`B08.md`・`B10.md`・`B16.md`・`B17.md` の表を更新した |
| 判定 6（任意、情報 2） | 情報 | `docs/design/02-impl/02-05-typechecker.md` L920、`docs/ja/design/02-impl/02-05-typechecker.md` L3、`B10.md` 2 | `02-05` 英語版 L920 の `derived diagnostics` を、`07-03` の確定見出しと用語集に合わせて `cascading diagnostics` へ直した。日本語版 L3 の訳元 blob と `B10.md` 2 の結合版・日本語版の行を更新した |
| 情報 1・3・4・5 | 情報 | 確認済み | 情報 4 の記録の時刻の書き分け、および情報 5 の `07-04` 全 21 見出しの先決め・アンカー 12 件の配分・`secondary communication` の 5 箇所を確認したうえで本回の作業へ進んだ |

## 2. 設計者決定の詳細と処置後の検証結果

### 「副次的な通信」の英語の統一（設計者の決定・中 1）

- 決定内容: 原文の「副次的な通信」は保証を定める `07-01` の英語に揃えて `secondary communication` とし、原文が「OS の」「OS が行う」と書く箇所は `secondary OS communication` とする。
- 理由: 当該の概念は DNS の問い合わせや OCSP・中間証明書の取得など OS が行う付随の通信であり、セキュリティ用語の `side-channel`（タイミング等で情報が漏れる経路）とは異なる。保証の範囲を述べる章（`00-01`・`01-12`・`07-01`・`07-04`）とネットワーク章（`03-09`）で英語を揃える。
- 既訳章で直した行:
  - `docs/design/00-overview/00-01-goals.md` L37: `They do not guarantee underlying entities, side-channel communication, or content flow` → `They do not guarantee underlying entities, secondary communication, or content flow`
  - `docs/design/01-spec/01-12-core-calculus.md` L4965: `isolation of side-channel communication, underlying entities, or information flow` → `isolation of secondary communication, underlying entities, or information flow`
  - `docs/design/01-spec/01-12-core-calculus.md` L5119: `isolation of underlying entities or side-channel communication` → `isolation of underlying entities or secondary communication`
- 既訳全章の確認: `docs/design/` 全体で `side-channel`（大小文字不問）の残存が **0 件**であることを確認した。
- `07-04` の 5 箇所: B18（L153・L252）、B19（L836・L849）、B20（L977）で同じ英語を用いる。

### 処置後の 7 章の blob SHA-1・サイズ・検査結果

- `check_terms.py --self-test`: **`SELF_TEST: OK (23/23 cases passed)`**
- 全 43 日本語版ファイル（既訳 42 章＋`README.md`）の L3 訳元 blob 照合: **不一致 0 件**。

| 章 | EN blob SHA-1 / サイズ | JA blob SHA-1 / サイズ / 注記数 | Check 1 (`t/c/o`) | Check 2a / 2b (`ts/tp/tc/o`) / 2c | Check 3 (`lines: m/mg/mf/a`) / 4 / 5 / 6 | Check 7 (29 語: 件数 / `en` / `ja`) |
|---|---|---|---|---|---|---|
| `00-01` | `52c6494f…` / 10,927 B | `8e48b412…` / 13,323 B / 既存保持 | —（B01 時点で原文 104 行 vs EN 103 行のため行対照対象外） | — | — / `0` / `1` / — | — |
| `01-12` | `4641ed56…` / 1,107,107 B | `3d13bf76…` / 1,155,338 B / 既存保持 | `191/17/588` | `2` / `60/131/306/2810` / `0` | `172(2/5/0/211)` / `20` / `299` / `352(111/241)` | `783` (`678` / `488`) |
| `02-05` | `22f18e03…` / 277,975 B | `86a50694…` / 328,303 B / 1,544 | `77/6/203` | `0` / `31/3/181/1080` / `1` | `99(0/11/0/154)` / `3` / `207` / `89(23/66)` | `337` (`304` / `217`) |
| `06-01` | `3a0206c7…` / 77,229 B | `3da38777…` / 87,764 B / 276 | `10/7/69` | `0` / `10/2/24/211` / `0` | `27(0/0/0/33)` / `0` / `23` / `20(2/18)` | `99` (`81` / `55`) |
| `07-01` | `0dfd24cb…` / 23,490 B | `527fd8ad…` / 28,656 B / 174 | `5/6/29` | `0` / `4/4/3/141` / `0` | `0(0/0/0/0)` / `0` / `8` / `2(1/1)` | `48` (`40` / `30`) |
| `07-02` | `24666aa8…` / 15,224 B | `97b091f1…` / 18,331 B / 79 | `3/1/16` | `0` / `1/0/2/49` / `0` | `0(0/0/0/0)` / `0` / `7` / `1(0/1)` | `15` (`14` / `12`) |
| `07-03` | `b51e437e…` / 114,447 B | `1b9c6387…` / 130,201 B / 393 | `19/9/73` | `0` / `24/0/9/370` / `1` | `30(0/0/0/32)` / `2` / `35` / `15(2/13)` | `87` (`73` / `52`) |

※ 全章で Check 3 の `malformed = 0` である。`01-12` の Check 2a（2 件）・Check 3（`missing=2, merged=5`）・Check 4（20 件）、`02-05` の Check 2c（1 件）・Check 3（`merged=11`）・Check 4（3 件）、`07-03` の Check 2c（1 件）・Check 4（2 件）はいずれも既知項目であり、本処置による新規の悪化は 0 件である。
