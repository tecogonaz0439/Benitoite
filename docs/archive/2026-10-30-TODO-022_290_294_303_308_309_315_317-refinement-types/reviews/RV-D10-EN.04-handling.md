# RV-D10-EN.04 の所見の処置

- 日付: 2026-11-28
- 対象レビュー: [RV-D10-EN.04.md](RV-D10-EN.04.md)（重 0・中 1・軽 4・情報 3）
- 基準コミット: `30ff9c87cd90e9e589ad4b51aebab01ac124442b`（枝 `m014/d10-en`）

## 1. 所見ごとの処置

| 所見 | 対象 | 処置 |
|---|---|---|
| 中 1（用語の照合の追加） | `d10/en/proposal.md` 第 8.4 節、`d10/en/tools/check_terms.py` | 第 8.4 節に項目 7（原文の用語集術語 vs 英語版の同じ行）・項目 8（日本語版注記 `日本語（English）` vs 英語版の対応行）を追加し、標準ライブラリのみで `python3 -I` で動く照合台本 [check_terms.py](../d10/en/tools/check_terms.py) を作成した。自己検査（`--self-test`、4 ケース）を実行し合格を確認した。 |
| 中 1（5 語の統一と B01〜B04 照合） | `01-02`, `01-03`, `01-04`, `01-06`, `01-07`, `01-09`、および照合で見つかった `README`, `00-03`, `01-02`, `01-03`, `01-05`, `01-06`, `01-07`, `01-09` | 指摘の 5 語を用語集の英語へ揃えた: 範囲引数 → `scope argument(s)`（`01-02` L748×2・L749・L1087×2、`01-06` L51・L77・L269×2・L275・L277・L279、`01-07` L67）、起点付きの範囲 → `based` / `based range(s)`（`01-06` L79×2、`01-07` L31×2・L47×2）、設定ファイル → `settings file(s)`（`01-02` L474、`01-03` L281・L289・L291×2・L293・L295・L299・L301・L305、`01-03` L299 の暫定リンクとアンカーも `"Settings file checking"`・`#settings-file-checking` へ統一し、06-09 を訳す B16 への申し送りとする）、最近接偶数丸め → `round half to even`（`01-04` L205・L216・L344・L349・L409・L417・L418・L430・L435 の全 9 か所）、受け渡しの予算 → `value-transfer budgets`（`01-09` L166）。さらに B01〜B04 全 16 ファイルへ `check_terms.py` を走らせて検出した追加の不一致（下記第 2 節）も合わせて修正した。 |
| 軽 1（規範の語） | `01-06` L275・L500、`01-07` L98・L158・L277、`01-08` L155・L212 | `01-06` L275 を `scope arguments can be written only as names`、`01-08` L155 を `can appear at top level`、`01-06` L500 を `may have ... may carry ... or may have`、`01-07` L277 を `Cells may be shared`、`01-07` L158 を `some written output can go unflushed`、`01-08` L212 を `some output can go unflushed`、`01-07` L98 を `so that a function's type shows whether it only reads files or can launch external commands` へ直した。 |
| 軽 2（意味のずれ） | `01-03` L218、`01-05` L218・L259、`01-06` L55 | `01-03` L218 を `regardless of where the import is written or its \`as\` alias`、`01-06` L55 を `Other named types that contain resources can be indexed only by \`Top\`.`、`01-05` L218 を `every value \`v\` matches at least one pattern`、`01-05` L259 を `when every value matching \`q\` also matches some alternative counted before \`q\`` へ直した。 |
| 軽 3（原文に無い語の追加・処理系） | `01-03` L149・L157、`01-04` L72、`01-06` L324・L325・L595 | `01-03` L149 を `The language implementation emits no warning.`、`01-03` L157 と `01-06` L324 を `function declaration`、`01-04` L72 を `128-bit decimal numbers`、`01-06` L325 の `(unreachable statement)` を原文どおり `(the subsequent statements are never executed)`、`01-06` L595 の `hidden` を削り `a dictionary parameter` とした。 |
| 軽 4（日本語版の注記の漏れと付け違い） | 日本語版 `01-04` L30、`01-05` L51・L61・L182・L210・L212・L233・L235・L238・L245・L261、`01-06` L21・L57・L61・L83・L87・L253・L422・L442・L446・L654、`01-08` L30 | `01-05` の「選択肢」へ `（alternative）`（括弧内定義の L210 は `（選択肢、alternative）`）を追加し、`01-04`・`01-05`・`01-06` の「・」並びの「レコード（record）」「パイプ（pipe）」の注記を補った。`01-08` L30 の一般用法の「選ばれない分岐」から `（unreachable branch）` 2 か所を外し、`01-06` L87 を `正規形（normal form）` へ直した。 |
| 付随（blob SHA-1 更新） | 日本語版 10 ファイル、`B02.md`・`B03.md`・`B04.md` | 英語版を修正した全 10 ファイル（下記第 3 節）について、修正後の英語版 blob SHA-1 で日本語版先頭 L3 の「訳の元」と各回の記録表を更新した。 |

## 2. B01〜B04 全 16 ファイルに対する `check_terms.py` の照合結果

### 2.1 新規に見つけて直した箇所（10 箇所群、上記 5 語指摘を除く）

- **英語版（Check 1 で検出・修正、6 箇所）**:
  1. `README.md` L60: `Compiler core IR` → `Core IR of the language implementation`（「処理系」を `compiler` と訳していた揺れ）
  2. `00-03-roadmap.md` L90: `HM inference` → `Hindley–Milner type inference`（用語集の正式形へ統一）
  3. `00-03-roadmap.md` L96: `major compiler stage` → `major part of the language implementation`（「処理系の主要部」の揺れ）
  4. `01-02-syntax.md` L474: `package manifests` → `settings files`（「設定ファイル」の揺れ）
  5. `01-03-names-modules.md` L289: `` `package.bnt` `` → `the settings file`（原文「設定ファイル」へ統一）
  6. `01-06-type-system.md` L77: `range or type arguments` → `scope arguments or type arguments`（原文「範囲引数と型引数」へ統一）
- **日本語版注記（Check 2 で検出・修正、5 箇所）**:
  1. `01-02-syntax.md` JA L654: 一般表現「その範囲の式」に誤って付いていた `（range expression）` を削除
  2. `01-02-syntax.md` JA L657: 改行の継続「式の継続」に誤って付いていた `（continuation）` を削除
  3. `01-05-data-types.md` JA L116: `（byte order, endianness）` → `（byte order）`（英語版の `byte-order` と一致）
  4. `01-07-effects.md` JA L53: IPv4/IPv6 の「正規形」に付いていたフォーマッタ用の `（canonical form）` を削除
  5. `01-09-errors.md` JA L162: 「TLS の証明書」に誤って付いていた証明書の `（proof certificate）` を削除

### 2.2 修正後に残った機械検出の件数と直さない理由

全 16 ファイル（`00-01` は英語版の標語重複行 1 行を揃えて、`README` は英語版の翻訳案内 2 行を除いて照合）の修正後件数は、Check 1 が **計 604 件（`term` 218 件、`ordinary` 386 件。`00-04-glossary.md` を除くと `term` 170 件、`ordinary` 294 件）**、Check 2 が **計 171 件（`00-04-glossary.md` を除くと 137 件）** である。`00-04-glossary.md` を除く全件を確認し、すべて次のいずれかの妥当な理由によるものであることを確かめた。

1. **英語の定型複合語（Check 1・2 の過半）**: `型検査の誤り` → `type error`（18 件）、`字句解析の誤り` / `字句の規則` / `字句解析器` → `lexical error` / `lexical rules` / `lexer`（44 件）、`診断` を動詞 `report` や前文からの指示に吸収した文（17 件）。
2. **用語集の同義語・語形・語順差**: `穴` → 用語集で同義の `placeholder`（10 件）、`型パラメータを持つ型` → `parameterized type`（12 件）、`進行と保存` → `progress, preservation, and effect soundness`（1 件）、`末尾で再開する節` → `the clause is not tail-resumptive`（3 件）、`終了状態` → `success status` / `failure status` / `non-zero status`（6 件）。
3. **文脈上の省略・指示語化**: 同一文・同一表内で直前に出した `language implementation`・`module`・`effect`・`type class` を代名詞や省略で受ける箇所（`処理系` 16 件、`モジュール` 7 件、`エフェクト` 6 件、`型クラス` 2 件、`ハンドラ` 2 件、`実行時エラー` 2 件）。
4. **用語集の術語でない一般の日本語**: `シンボリックリンク` の部分一致 `リンク`（4 件）、`その範囲の式`（1 件）、`ordinary` 区分（`利用者`・`実行`・`検査`・`操作`・`段`・`範囲`・`公開` 等の一般用法、294 件）。
5. **`00-04-glossary.md` 固有の表構造**: `00-04` は 1 行に複数語・定義文・Benitoite での扱いが詰まっており、`ガードのない`・`正規化` 等の簡潔な表現や表見出しの差（Check 1 `term` 48 件・Check 2 34 件）によるもので、全 298 語の英語列自体は確定値と一致している。

## 3. 更新した英語版 blob SHA-1 一覧（全 10 ファイル）

| ファイル | 修正前 blob SHA-1 | 修正後 blob SHA-1 |
|---|---|---|
| `docs/design/README.md` | `2ba262d61e7cc44b2d5d003cbcd16e85d6b64223` | `3476dfc0dd82e357c2e52ff43c0962a88edb29d3` |
| `docs/design/00-overview/00-03-roadmap.md` | `478b987702cf7f8f9528b12681520068b7483908` | `77121f7310562a3300363e5d998658eaee5fa2a0` |
| `docs/design/01-spec/01-02-syntax.md` | `d230e8c88809f99efca4c70196afddf975b7f3f1` | `d437505902b377df86813f91ce8c44e594d20586` |
| `docs/design/01-spec/01-03-names-modules.md` | `a7c5b09f278b42a9f444ba520733d188d7a657ad` | `950538b633dceb1760ef731d9d015345039c8e23` |
| `docs/design/01-spec/01-04-types-basic.md` | `ca236ae317112c5cabe2bc9e19ecc0de5b30b6be` | `d5cf90e63ba726f4234b56753fa7f4766f11c20c` |
| `docs/design/01-spec/01-05-data-types.md` | `eaacb8c8c0cb333406d86a3050d5ccd4efe793d8` | `578b0e4b1e8741f74dcfe8740902c7a435b6142a` |
| `docs/design/01-spec/01-06-type-system.md` | `dc782e90444701cf5c58105f8ac9d00e0c0a1329` | `a3346e9776578fb5fa2fdd4e0f42f03693a01290` |
| `docs/design/01-spec/01-07-effects.md` | `d0a9b0077f29caa851e1bc5afaef2391af02008e` | `84fbbf00899c647206e08b92f86fefc76c7ed82f` |
| `docs/design/01-spec/01-08-evaluation.md` | `8ee70c5d12db5d1fa6d16c88596cdf1dd9a7a01b` | `0a9b9fa62ef501591b32ad25fd431c450feec42a` |
| `docs/design/01-spec/01-09-errors.md` | `a964e943c8243bbbb585f9b71662989f4bf5ec90` | `49c0534bb796a5d3d8268f185578000330ff45a4` |
