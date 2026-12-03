# D10-EN: 設計書の英語版化と日本語版の両表記の修正案

本修正案は、2026-11-28 の設計者の決定に基づき、Benitoite の設計書を英語版（正、`docs/design/`）と日本語版（訳、`docs/ja/design/`）の二本立てへ移行するための規約・手順・影響範囲・見積もりを定める。対象は `docs/design/` 配下の全 48 ファイル（47 章と目次 `README.md`、計 4,542,708 バイト・25,271 行・944 見出し）である。本作業では現行の日本語の設計書の内容（規則・決定・数値）を変えずに訳し、R 段・K10 の変更の反映は英語版の作成後に行う。

本版はレビュー [RV-D10-EN.01](../../reviews/RV-D10-EN.01.md)・処置の確認 [RV-D10-EN.01-confirm.md](../../reviews/RV-D10-EN.01-confirm.md)・B01 のレビュー [RV-D10-EN.02.md](../../reviews/RV-D10-EN.02.md) の所見と、2026-11-28 の設計者の決定（12 点および追加 2 点）をすべて反映した確定版である。処置の対応は [RV-D10-EN.01-handling.md](../../reviews/RV-D10-EN.01-handling.md) と [RV-D10-EN.02-handling.md](../../reviews/RV-D10-EN.02-handling.md) に記録した。

---

## 0. 設計者の決定（2026-11-28。問い直さない）

修正案の 12 点と B01 レビュー後の追加 2 点について、設計者が確定した内容は次のとおりである。点 5・点 6 および点 9 の一部は当初の推す案と異なる。

| 点 | 確定した内容 |
|---|---|
| 1 取り込みの順序 | 案 1。枝 `m014/d10-en` で全章の英訳と見出しの移行を終え、すべての検査が通ってから一度に `san_benito` へ取り込む。枝上の `spec_coverage` や Rust テストの失敗は既知として各回に記録する |
| 2・3 規範の語と印 | 小文字の `must` / `must not` / `may`（できる・しうるは `can`）、`[Decision]`・`[Provisional]`、`Rationale:` |
| 4 見出し | 全水準 Sentence case、`（初回リリース版）` は `(first release)`、「前提」は `Background`（試行 `01-10` の `Prerequisites` も `Background` へ改めた） |
| 5 コード・図・規則・数式・EBNF のブロック内の日本語（追加決定を含む） | **英語版では、コードブロック内の日本語コメントに加え、図のラベルと規則・数式・EBNF のブロックの中の日本語も英訳する**。コード・記号・識別子・式・EBNF の規則・行数と行順は元と一致させる。規則・数式のブロックで、英訳により語の長さが変わって列がずれるときは、列を揃えるための空白の変更を認める（日本語を含まない行でも、同じブロック内で列を揃える行を含む）。空白を変えた行は回の記録に一覧し、照合は「空白を詰めれば日本語以外が一致する」で行う。`01-12` の規則ブロックは Lean の定義と対応するため、規則ブロック内で英訳した箇所の一覧（章・行・元の日本語・英語）も回の記録に残し、取りまとめが Lean との対応を別に照合できるようにする。日本語版は元のブロックのまま（元の章の写し）とする。テスト（`spec_examples.rs` の `EXPECTED_FAILURES` 等）と道具（`include_str!`、`generate.rs`）の追随は区分 B（別担当）とする |
| 6 日本語版の両表記と作り方（追加決定を含む） | **日本語版では、用語集に載る語を術語として使うすべての出現に英語を添える**（`脱糖（desugaring）` の形）。見出し・リンクの文字・コード内・既に英語の語と、ふつうの日本語として使う箇所（「利用者」「設計者」「実行」「検査」「段」「操作」「公開」など）には添えない。境目の判断は担当が行い、レビューで確かめる。括弧の統合と複合語・動詞形の細則を適用する。日本語版の作り方は、元の章の写しに注記を足す案 B とする |
| 7 日本語版を揃える時期と訳元（軽 2・軽 3 反映） | 英語版を変えた改造の中で揃え、英語版に書き足した・書き換えた文も同じ内容で日本語版へ訳して入れる。先頭の注意書きには英語版のファイルの blob SHA-1（`git hash-object docs/design/<章のファイル>` で求める 40 桁）を `訳の元: 英語版 docs/design/<章のファイル>（blob <40桁>）` の形で記す |
| 8 用語集（中 2 反映） | 英語版 3 列・日本語版 4 列。綴りは `built-in function` に揃える。元の用語集で原語の欄が「—」だった 61 語（本設計書で定めた語）は両版とも `†` を付けて区別を残し、「前提」にその意味を記す |
| 9 裏付けの足りない 10 語 | 9 語は推す案で確定。呼び出しの情報だけは `call stack`（`--max-call-stack`・`CallStackTooDeep` と揃える。`call state` は使わない） |
| 10 原文の食い違い | 英訳では元の意味のまま訳し、`trial.md` と各回の記録に集める（直し方は後で設計者が決める） |
| 11 改造ディレクトリ内の見出し参照 | 本版の改造ディレクトリ内の文書の見出し参照は直さない。章の番号が合っていればよい |
| 12 大きな章の分割と途中状態 | `01-12` と `07-04` は 4 回に分け、途中の英訳は `d10/en/parts/` の一時ファイルへ出して全部がそろってから本体へ入れる |

---

## 1. 英語版の書き方

### 1.1 文体と規範の文

英語版の設計書は、既存の英語文書（`docs/reference/benitoite.md` および `crates/benitoite/skill/SKILL.md`）に揃えた平易な技術英語で書く。現在形と能動態を基本とし、不要な修辞や曖昧な副詞を避ける。原文にない限定語（`static`、`before execution`、`explicitly`、`automatically` など）を勝手に補わず、原文の意味の範囲をそのまま写す。英語の文構造上どうしても補う必要がある語は、主語の明示など意味を変えない最小限に限る。

言語仕様（`01-spec/`）における規範の文は、設計者の決定（点 2）に従い、小文字の `must` / `must not` / `may`（[The Rust Reference](https://doc.rust-lang.org/reference/) および既存の Benitoite 英語文書に準拠）を使う。日本語の表現と英語の対応は次の表に揃える。

| 日本語の表現 | 英語の対応 | 用途と例 |
|---|---|---|
| 〜しなければならない／〜でなければならない | `must` | 仕様上の必須要件（例: 「`e` の型はリソースの型でなければならない」→ `The type of e must be a resource type.`）。定義の文の「〜する必要がある」（例: 「使い終えた時点で閉じる必要があるもの」）には `must` を使わず `needs to` とする |
| 〜してはならない | `must not` | 仕様上の禁止（誤りになる条件は `is a type error`・`is a runtime error` のように結果も明示する） |
| 〜してもよい／〜してよい | `may` | 仕様上の許容・実装や仕様章の裁量（例: 「例外を定めてよい」→ `may define an exception`） |
| 〜できる／〜しうる／〜られる | `can` | 構文上の可能性・能力・起こりうる性質（例: 「複数を並べられる」→ `can be listed`、「`e2` の中で `a` を使える」→ `a can be used in e2`、「バッファを持ちうる」→ `can hold buffers`、「束縛することもできる」→ `can also be bound`） |
| 定義・事実の記述（「〜である」「〜する」） | 直説法現在 | 仕様の定義・振る舞いの記述 |

### 1.2 決定の印（【決定】【方針】）と理由

設計者の決定（点 3）に従い、英語版では次のように表記する。英語版の凡例（`docs/design/README.md`）に `[Decision]`（agreed）と `[Provisional]`（tentative default direction）の定義を書く。

- `【決定】`（1,455 か所） → `[Decision]`
- `【方針】`（641 か所） → `[Provisional]`
- `理由: 〜。`（731 か所） → `Rationale: ...`

日本語版（`docs/ja/design/`）では、既存の `【決定】`・`【方針】`・`理由: 〜。` をそのまま保つ。

### 1.3 術語の訳（用語集の原語と「—」の語）

`docs/design/00-overview/00-04-glossary.md` には全 298 語が登録されている。このうち「原語」欄に英語がある 237 語は、その原語を英語版の正とする（ただし L233 の `builtin function` は決定 8 に従い `built-in function` へ統一する）。

「原語」欄が「—」（または形式化の判断名注記）の 61 語は、既存の英語文書・診断 → Rust/Lean 識別子 → 外部一次資料 → 設計者決定（点 9）の優先順で次のように確定した。

#### 区分 A: 既存の英語文書・識別子・一次資料で裏付けがある語（43 語）

| 日本語（用語集） | 英語（確定） | 裏付け・出典 |
|---|---|---|
| 最小実行版 | `minimal implementation` | `CHANGELOG.md:462`、`docs/reference/benitoite-minimal.md:3` ほか計 3 か所 |
| 初回リリース版 | `first release` | `CHANGELOG.md:462`、`docs/reference/benitoite-minimal.md:3` |
| 組 | `tuple` | `docs/reference/benitoite.md`（18 か所）・`SKILL.md`（13 か所） |
| 鍵の型、鍵の順序 | `key type`, `key order` | `docs/reference/benitoite.md`（`key type` 1 か所、`key order` 7 か所） |
| 範囲付きのエフェクト | `scoped effect` | `docs/reference/benitoite.md:20` ほか 3 か所、`SKILL.md`（2 か所） |
| 範囲付きの値型 | `scoped value type` | `docs/reference/benitoite.md` の `scoped value`（3 か所） |
| 実行時の権限制御 | `runtime permission control` | `docs/reference/benitoite.md:20` の `runtime permissions`（3 か所） |
| 束縛の文 | `binding statement` | `docs/reference/benitoite.md`（1 か所）・`crates/benitoite/skill/`（3 か所） |
| 局所の名前 | `local name` | `docs/reference/benitoite.md`（4 か所）・`crates/benitoite/skill/`（17 か所） |
| 公開 | `visibility`（修飾子は `public`） | `docs/reference/benitoite.md`（3 か所）・`crates/benitoite/skill/`（11 か所） |
| 実行を始めるモジュール | `starting module` | `crates/benitoite/skill/`（2 か所）・`crates/benitoite/src/diag/codes.rs`（2 か所） |
| 標準のモジュール、非公式のモジュール | `standard module`, `unofficial module` | `docs/reference/benitoite.md`（3 か所・5 か所） |
| 選ばれない分岐 | `unreachable branch` | `crates/benitoite/src/diag/codes.rs:1179`（E0602 `"unreachable branch"`）、`docs/reference/benitoite.md`（`branch` 16 回、`arm` 0 回）。用語集「前提」の例（`match` の arm）は原文どおり残す（`RV-D10-EN.02` 軽 1） |
| 等値の型 | `equality type` | `docs/reference/benitoite.md`（1 か所）・`codes.rs`（1 か所）。*The Definition of Standard ML (Revised)*（1997）Section 4.4（検索要約で確認。原書 PDF の頁番号は未確認） |
| テストの関数 | `test function` | `docs/reference/benitoite.md`（3 か所）・`crates/benitoite/skill/`（13 か所） |
| 組み込みのエフェクト | `built-in effect` | `docs/reference/benitoite.md`（5 か所）・`crates/benitoite/skill/`（6 か所） |
| エフェクトの包含 | `effect subsumption`（別名 `subeffecting`） | 型とエフェクトシステムの標準用語（Talpin & Jouvelot 1992/1994 の `subeffecting`、Nielson & Nielson 1999 *Type and Effect Systems*、Madsen & van de Pol OOPSLA 2022 Flix 論文。原論文 PDF を直接開いた頁確認は未実施） |
| 型クラスの制約 | `type class constraint` | `docs/reference/benitoite.md` の `type class` と `constraint` の組み合わせ |
| 組み込みの制約 | `built-in constraint` | `docs/reference/benitoite.md`（2 か所）・`crates/benitoite/skill/`（6 か所） |
| 標準の型クラス | `standard type class` | `docs/reference/benitoite.md`（1 か所）・`crates/benitoite/skill/`（2 か所） |
| 幅付きの数 | `sized numeric type` | `docs/reference/benitoite.md`（`sized` 1 か所）・`crates/benitoite/skill/`（`sized` 8 か所） |
| 篩の義務 | `refinement obligation` | `crates/benitoite/skill/`（1 か所）・`crates/benitoite/src/diag/codes.rs`（1 か所） |
| 同時代入 | `simultaneous substitution` | [Programming Language Foundations in Agda (PLFA)](https://plfa.github.io/) の de Bruijn 項に対する同時置換の標準用語 |
| 誤りの型 | `error type` | [Rust Compiler Development Guide (`TyKind::Error`)](https://rustc-dev-guide.rust-lang.org/ty.html) および `docs/reference/benitoite.md`（8 か所） |
| 資源の不足 | `resource exhaustion` | 計算機科学一般の定着語（`docs/reference/benitoite.md:141` では動詞句 `ran out of a resource` を使用） |
| 必ず抜ける文 | `terminating statement` | [The Go Programming Language Specification "Terminating statements"](https://go.dev/ref/spec#Terminating_statements)。Benitoite では `return` による終了に限ることを定義文で明記する |
| 値の形 | `value shape` | Rust `crates/benitoite/src/typeck/solve/provenance.rs:9`（`enum ValueShape`）、Lean `formal/Benitoite/Release/Refinement/IntervalRelationBoundary.lean:8`（`def ValueShape`） |
| 入口のルートディレクトリ | `entry root directory` | Rust `crates/benitoite/src/modules/load.rs:300`（`entry_root`）および `docs/reference/benitoite.md:104`（`root directory`） |
| 範囲の添字 | `range index` | Rust `crates/benitoite/src/types/builtin.rs:626`（定義）・`builtins/table.rs:945`（`RangeIndex`） |
| 被覆 | `covering`（動詞 `covers`） | Lean `formal/Benitoite/Exchange/CompletionAgreement.lean:54,70`（`.covers`, `rangeExprCovers`）、`codes.rs`（47 か所で `cover`） |
| ネットワークの操作 | `network operation` | `docs/reference/benitoite.md` の `network` と `operation` の対（`IO operation` と対になる語） |
| 値の文脈 | `value context` | Rust `crates/benitoite/src/typeck/context.rs:4,188`（`ValueContext`, `ValueCtx`） |
| 値の項 | `value term` | Rust `crates/benitoite/src/runtime/refine_check/tests.rs:265`（`value_term`）、Lean `formal/Benitoite/Release/Refinement/Surface/ValueBindingExamples.lean:131`（`substValueTerms`） |
| 引数のスロット | `argument slot` | Rust `crates/benitoite/src/ir/desugar/refinement_check.rs:81`（`TermVar::ArgSlot`）、`crates/benitoite/src/proof/arith/mod.rs:218` |
| 型の合流 | `type join` | Rust `crates/benitoite/src/typeck/context.rs:123`（`join_type`）、`crates/benitoite/src/typeck/interval/domain.rs:162`（`pub fn join`） |
| 問い合わせ | `proof query`（文脈で `query`） | `crates/benitoite/tests/desugar_export/proof_queries.rs` |
| 証明書 | `proof certificate`（文脈で `certificate`） | `crates/benitoite/tests/desugar_export/certificates.rs` |
| ノード番号 | `node ID` | Rust `crates/benitoite/src/base/mod.rs:46`（`pub struct NodeId`） |
| コア IR、下位 IR | `core IR`, `lower IR` | Rust `crates/benitoite/src/ir/mod.rs:6,9`（`pub mod core_ir;`, `pub mod lower_ir;`） |
| コンパイル済みプログラム | `compiled program` | Rust `crates/benitoite/src/bytecode/program.rs:354`（`pub struct CompiledProgram`） |
| 実行ごとの状態 | `per-run state`（または `run state`） | Rust `crates/benitoite/src/vm/state.rs:18`（`pub struct RunState`） |
| 誤りの字句 | `error token` | Rust `crates/benitoite/src/syntax/lexer.rs:423`（`TokenKind::Error`） |
| IO の実行方式 | `IO execution mode` | Rust `crates/benitoite/src/vm/mod.rs:63`（`pub enum ExecMode`） |

#### 区分 B: 原綴り・識別子をそのまま使う語（8 語）

`At`、`core` / `std`、`RowsIn` / `VarsIn`、`ValueMeaning`、`ValueApprox` / `FlowApprox`、`IO.All`、`NetworkError`、`try`。

#### 区分 C: 設計者の決定（点 9）で確定した 10 語

| # | 日本語（用語集） | 確定した英語 | 根拠と補足 |
|---|---|---|---|
| 1 | パス変数 | `path base symbol` | `diagnostics.md:1731` 等 22 か所の `path base`（用語集 L159 の「起点」）と衝突しないよう、固定の起点記号を指す語として確定 |
| 2 | 構造上の包含 | `structural inclusion` | 被覆（`covering`）と対比する語として確定 |
| 3 | 許可の関係 | `the Eff.Allows relation` | Lean の判断名 `Eff.Allows`（`formal/Benitoite/Exchange/Observe.lean:11`）をそのまま用い造語を避ける |
| 4 | 芯、篩の層 | `core type`, `refinement layer` | 形式化の `Ty.core` との違いは定義文で明記する |
| 5 | 合成ノード、由来位置 | `synthetic node`, `origin span` | `crates/benitoite/src/typeck/interval/identity.rs` L23・L30 に区間解析用の `Origin` と `enum Synthetic` がある（02-02 の合成ノードより狭い用途） |
| 6 | 呼び出しの情報 | `call stack` | 設計者の決定（点 9）で確定。CLI の `--max-call-stack` と `ResourceError::CallStackTooDeep` に揃える（レジスタを含むことは定義文で示す） |
| 7 | IO 実行器 | `IO executor` | トレイト名は `IoServices` だが、VM を動かして IO の要求に応えるランタイムの役割を示す語として確定 |
| 8 | ハンドラの連鎖 | `handler chain` | タスクが引き継ぐ `handle` の並び |
| 9 | 関数の境界 | `function boundary` | コア計算の `mark` に対応する呼び出し枠 |
| 10 | 止める手順 | `shutdown procedure` | 異常停止・終了・中断時の共通解放手順 |

---

## 2. 見出しの訳と対応表

### 2.1 見出しの英訳規則

設計者の決定（点 4）に従い、次の規則で英訳する。

1. **大文字小文字**: H1〜H5 の見出しはすべて文頭と固有名詞・型名・識別子だけを大文字にする Sentence case とする。
2. **章の固定見出し**: 全章（付録を除く）の冒頭の三つの見出しを統一する。
   - `## 目的と範囲` → `## Purpose and scope`
   - `## 前提` → `## Background`
   - `## 仕様` → `## Specification`
3. **`（初回リリース版）` の接尾辞（計 73 見出し）**: `(first release)` として残す（`07-03` の「テストの種類」と「テストの種類（初回リリース版）」の重複を防ぎ、一括置換の一対一対応を守る）。
4. **コード・識別子を含む見出し**: バッククォートと綴りをそのまま保つ（例: ``### `with` の構文`` → ``### `with` syntax``）。
5. **章内の一意性（必須）**: 同じ章のファイル内で、水準を問わず英語の見出し文字列を重複させてはならない。

### 2.2 処理系・テスト・道具からの見出し参照の件数と数え方

`###` 以下の見出しは、コードコメント・テストの仕様印・道具の直書き文字列が名前で参照している。走査範囲・正規表現・単位を固定して数え直した結果は次のとおりである（基準版 `892867ded`・`1c3cb273d` で同一）。

- **コードコメントの設計書参照**: `crates/`・`formal/`・`scripts/`・`tools/`・`fuzz/`（`.lake`・`target`・`__pycache__` とバイナリ拡張子を除く）に対し、参照全体 `(?:設計書\s+)?\d{2}-\d{2}「[^」]+」(?:・?「[^」]+」)*`、`設計書 ` 付き `設計書\s+\d{2}-\d{2}「[^」]+」`、個別見出し `「[^」]+」` で集計すると、**1,156 ファイル、4,586 参照（うち `設計書 ` 付き 3,518 参照）、引いている見出し総数 4,781 個**（内数として `fuzz/` は 7 ファイル・9 参照）。置換の道具が数えるべき単位は、並べた見出しを含む **4,781 個の見出し**である。
- **テストとソースの `// spec:` 印**: `crates/benitoite/testdata/` に **745 ファイル・966 行**（有効印）、`crates/benitoite/src/` に **16 ファイル・74 行**、`crates/benitoite/tests/` に **5 ファイル・21 行**（`src`＋`tests` 計 21 ファイル・95 行）。`.files`/`.formatted` と `spec_coverage.py` 自己検査を含めた全体では **776 ファイル・1,075 行**。
- **道具と処理系テストの直書き文字列**: 第 7.2 節に列挙する 13 箇所群。

件数の再計測コマンド（`<repo>` 直下で実行）:

```sh
python3 -c '
import re
from pathlib import Path
rx_ref = re.compile(r"(?:設計書\s+)?\d{2}-\d{2}「[^」]+」(?:・?「[^」]+」)*")
rx_full = re.compile(r"設計書\s+\d{2}-\d{2}「[^」]+」")
rx_q = re.compile(r"「[^」]+」")
rx_spec = re.compile(r"//\s*spec:\s*\d{2}-\d{2}\s+")
rf, rt, rfull, htot, sf, sl = set(), 0, 0, 0, set(), 0
for b in ("crates", "formal", "scripts", "tools", "fuzz"):
    for p in Path(b).rglob("*"):
        if not p.is_file() or any(x in p.parts for x in (".lake", "target", "__pycache__")): continue
        if p.suffix in {".png", ".wasm", ".bin", ".tar", ".gz", ".zip", ".pdf", ".olean", ".ilean"}: continue
        t = p.read_text(encoding="utf-8", errors="ignore")
        for m in rx_ref.finditer(t):
            rf.add(p); rt += 1; htot += len(rx_q.findall(m.group(0)))
        rfull += len(rx_full.findall(t))
        for l in t.splitlines():
            if rx_spec.search(l): sf.add(p); sl += 1
print(f"refs: {len(rf)} files, {rt} refs ({rfull} full), {htot} headings; spec: {len(sf)} files, {sl} lines")
'
```

### 2.3 対応表の形（`d10/en/headings.tsv`）

対応表は `<repo>/docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/d10/en/headings.tsv` に UTF-8（LF 改行、BOM なし）の 4 列タブ区切りファイル（`chapter`, `level`, `ja_heading`, `en_heading`）で置く。章をまたいで同じ日本語見出しが現れうるため、置換の道具は `(chapter, ja_heading)` の組を鍵として引く。

---

## 3. 変えてはならない部分、コードブロック内コメント、原文の食い違い

### 3.1 変えてはならない部分

次の要素は英語版・日本語版ともに原文から変更しない。

- **コードブロックのコード本体**: 識別子、型名、関数名、演算子、キーワード、文字列リテラルの中身、数値、空白・字下げ、行数と行順。
- **表と本文の中のコード要素**: 識別子、型名、関数名、演算子、キーワード、診断コード（`E0xxx`・`W0xxx`）、ファイル名・パス、CLI オプション名、数値、ビット幅、上限値。ただし、本文のコード要素の中に日本語のメタ変数（例: `` `%Format.<基本型名>` ``、`[制約なしのT]`）が含まれる場合は英訳してよく、変えた箇所を回の記録に一覧する。

### 3.2 ブロック内の日本語の扱い、分類規則と検査の方法（決定 5・追加決定・軽 5）

設計者の決定（点 5 および B01・B05 レビュー後の追加決定）に従い、**英語版ではコードブロック内の日本語コメントだけでなく、図のラベルと規則・数式・EBNF のブロックの中の日本語も英訳する**。コード・記号・識別子・式・EBNF の規則・行数・行順は元の章と一致させる。規則・数式のブロックでは、英訳で語の長さが変わって列がずれるときに限り、列を揃えるための空白の変更を認める（同じブロック内で列を揃える日本語なしの行を含む）。空白を変えた行は回の記録に一覧し、照合は「空白を詰めれば日本語以外が一致する」で行う。日本語版は元の章の写しであるため、元のブロックのまま保つ。

` ```text ` のブロックは、次の機械分類規則で 4 種類に分ける（コード判定は `crates/benitoite/tests/spec_examples.rs` の `is_source_block` を参照し、それ以外の ` ```text ` を EBNF・規則/数式・図へ分類する）。

| ブロックの種類 | 機械分類の基準 | 英訳する範囲 | 検査方法（日本語以外のバイト一致） |
|---|---|---|---|
| 1. Benitoite コード（` ```text `・` ```benitoite `） | `is_source_block` に該当する（`function`・`data`・`record`・`bind`・`import`・`trait`・`implement`・`effect`・`type`・`const`・`match`・`if`・`with`・`handle`・`#!/usr/bin/env` 等で始まる、または構文例・式例として書かれた Benitoite コード） | 行コメント `//`・ドキュメントコメント `///`・`//!`・`////` の本文のみ（`01-01-lexical.md` L56-60 に従い複数行コメントはなく、文字列リテラル内の `//` はコメントでない） | 行ごとに文字列リテラルを飛ばしてコメント開始位置を検出し、(a) コメントのない行は行全体がバイト一致、(b) コメント行は `//` より前（末尾空白含む）と接頭辞がバイト一致、(c) 英語版コメントに日本語文字 0 件、を機械検査する |
| 2. EBNF（`01-02-syntax.md` 等の ` ```text `） | `::=` を含む生成規則ブロック | `(* ... *)` 注釈（非入れ子、`generate.rs:290-303` に準拠）の中の日本語、および非終端記号以外の日本語説明 | `(* ... *)` を除いた外側の規則・記号・空白・行数・行順が元とバイト一致し、`(* ... *)` 内に日本語が残っていないことを機械検査する |
| 3. 規則・数式（`01-12-core-calculus.md` 等の ` ```text `・` ```math `） | 推論規則の横線（`---`）、型付け・評価の判断記号（`⊢`・`→`・`⇒`・`⇓`・`∈`・`⊆`）、文法定義や条件文を含むブロック | 規則名・条件文・側条件・説明の中の日本語（列を揃えるための空白調整を含む） | 行数・行順を保ち、空白を詰めれば数式記号・規則名・識別子・式構文が元と一致することと、英語版に日本語文字が残っていないことを機械検査する。さらに **`01-12` の規則ブロックでは、英訳した箇所の一覧（部・ブロック・行・元の日本語・英語）と、列揃えのため空白を変えた行の一覧（日本語を含まない行を含む）を回の記録に残し、取りまとめが Lean との対応を別に照合できるようにする** |
| 4. 図（`00-02-architecture.md` 等の ` ```text `） | ASCII アートの枠線・矢印（`+---`・`|`・`-->`・`v`・`│`・`─` 等）で構成された構成図・フロー図 | 図中の日本語ラベル・注釈 | 行数・行順と図の構造（枠線・矢印・識別子）を保ち、英語版に日本語文字が残っていないことを検査する |

` ```text ` 以外の言語タグ付きブロックの扱いは次のとおりである。

- **Lean 4 ブロック（`01-12-core-calculus.md` の ` ```lean `）**: 行コメント `-- ...` とブロック・ドキュメントコメント `/- ... -/`・`/-- ... -/`（入れ子可）のみ英訳し、Lean 定義本体・識別子・行数・行順のバイト一致を機械検査する（`formal/` の実ソース自体は本担当の編集対象外）。
- **他言語の比較ブロック（`08-appendix/08-04-fp-syntax-comparison.md`）**: 各言語のコメント記号（Haskell/Elm `--`、OCaml `(* ... *)`、Rust/F#/Gleam/Flix/Scala `//`、Roc `#`）より前のコード本体・行数のバイト一致と、コメントの英訳を検査する。
- **字句一覧・記号一覧などの非コード ` ```text `（例: `01-01` のキーワード一覧・演算子一覧）**: 日本語を含まないため英語版・日本語版とも元とバイト一致させる。

なお、英語版でコード内コメントおよびブロック内日本語を英訳することにより、`crates/benitoite/tests/spec_examples.rs` の `EXPECTED_FAILURES` 3 件（L36 `// 関数型の例`、L44・L48 `// 本体は省略`）や、テスト・道具が `include_str!` で読むブロック（`01-02` の 49 個の ` ```text ` ブロック等）に影響が出る。各回の記録に「変えたブロックと行の一覧（章・ブロック番号・行・元・英語）」を残し、テストと道具の追随は区分 B（別担当）が行う（第 7.2 節）。

### 3.3 英訳中に見つけた原文の食い違いの扱い（決定 10）

英訳は現行の日本語の設計書の内容を変えない作業である。英訳中に見つけた原文の誤りや不整合は直さずに元の意味のまま訳し、`trial.md` および各回の記録（`d10/en/batches/Bnn.md`）に集める。直し方は後で設計者が決める。

---

## 4. リンクと日本語版の保守規則

現行の `docs/design/` の相対リンクを走査した結果、設計書内のファイルリンクが 2,347 か所（コードブロック除外）、フラグメント（`#アンカー`）付きリンクが 266 か所（ファイル跨ぎアンカーの出現は 275 件）、設計書の外へ向かう相対リンクが 21 か所あった。

### 4.1 英語版（`docs/design/`）のリンク

- **設計書内の相対パス**: ファイルパス（例: `../03-interop/03-07-io-modules.md`）はそのまま保ち、リンク文字列は英語の章題に改める。
- **フラグメント（`#アンカー`）**: 設計書内の見出しを指す `#...` は、リンク先章の英語見出しに対応する GitHub Flavored Markdown 規則のアンカーへ書き換える。他章から対象章へ入るアンカーリンク（例: `02-09-runtime.md:204` の `../01-spec/01-10-resources.md#解放の失敗`）は各回で機械抽出して記録し、リンク元章の回と B23 で全件解決を検証する。
- **設計書の外の文書へのリンク（21 か所）**: 相対パスは変わらない。リンク先文書が日本語のままのアンカー（`formal/README.md#検査` 等）はそのまま保つ。

### 4.2 日本語版（`docs/ja/design/`）のリンクと先頭の注意書き（決定 7・軽 2・軽 3）

日本語版は `docs/design/` よりディレクトリが 1 段深くなる（`docs/design/NN-part/file.md` → `docs/ja/design/NN-part/file.md`）。

- **英語版の正への誘導と訳元の blob SHA-1 の記録（各ファイルの先頭）**: B01 レビュー（`RV-D10-EN.02.md` 軽 3）と設計者の決定（点 7）に従い、英語版のファイルを書き終えた直後に `git hash-object docs/design/<章のファイル>` で求める 40 桁の blob SHA-1 を記す。コミット前に確定して内容を一意に指せるため、仮置きを残さない。英語版を修正したときは、修正後の blob SHA-1 で更新する。
  - 各章（`docs/ja/design/NN-part/file.md`）:
    ```markdown
    > この文書は、[英語版](../../../../design/NN-part/file.md)（`docs/design/NN-part/file.md`）の日本語の訳である。訳の元: 英語版 `docs/design/NN-part/file.md`（blob `<40桁のSHA-1>`）。英語版を正とし、食い違うときは英語版に従う。
    ```
  - 目次（`docs/ja/design/README.md`）:
    ```markdown
    > この文書は、[英語版](../../design/README.md)（`docs/design/README.md`）の日本語の訳である。訳の元: 英語版 `docs/design/README.md`（blob `<40桁のSHA-1>`）。英語版を正とし、食い違うときは英語版に従う。
    ```
- **英語版で書き足した・書き換えた文の日本語版への反映（軽 2）**: 英語版を正とする以上、決定に基づいて英語版へ書き足した・書き換えた文（例: `README.md` の英語版を正とする段落、用語集「前提」の規則変更）は、その日本語の訳を日本語版にも同じ内容で入れ、一覧を各回の記録に残す。
- **日本語版の章どうしのリンク**: 構造が同型であるため、章間の相対パスと日本語アンカーはそのまま通じる。
- **設計書の外の文書へのリンク（21 か所）**: 階層が 1 段深くなるため、先頭に `../` を 1 つ足す（`docs/reference/` 2 か所、`docs/workflow/` 2 か所、`tools/`・`crates/`・`formal/` 17 か所）。`docs/reference/benitoite.md` へのリンクは英語の正（`../../../reference/benitoite.md#...`）を指す。

### 4.3 日本語版の保守（決定 7）

英語版を変えた改造の中で、同じ改造の文書反映作業として `docs/ja/design/` も揃え、英語版で追加・変更した文を日本語版へ訳して反映し、先頭注記の訳元 blob SHA-1 を更新し、英語版と日本語版の見出し数・水準が一致することを検査する。

---

## 5. 日本語版の英語・日本語の両表記（決定 6・追加決定・中 3）

設計者の決定（点 6 および B01 レビュー後の追加決定）に従い、**日本語版では、用語集（`00-04-glossary.md`）に載る語を術語として使うすべての出現に英語を添える**（`脱糖（desugaring）` の形）。ただし、見出し・リンク文字列・コード内・既に英語表記の語（`span`・`prelude`・`TaskGroup` 等）、および用語集に載る語であってもふつうの日本語として使う箇所（「利用者」「設計者」「実行」「検査」「段」「操作」「公開」など）には添えない。術語か一般語かの境目の判断は担当が行い、レビューで確かめる。

すべての術語出現へ適用する細則は次の五つとする。

1. **英語版の語との一致**: 括弧の中に添える英語は、英語版 `docs/design/` の同じ箇所で使った術語と一致させる（例: 「処理系」は英語版で使う `language implementation` に揃える）。
2. **二重括弧の回避**: 元の日本語で直後に括弧書きが続く箇所では、`語（English）（補足）` と括弧を二つ並べず、一つの括弧にまとめる（例: `組み込みのエフェクト（built-in effect。`File.Read` など）`、`実行時エラー（runtime error。リソースの解放の失敗）`）。
3. **一般の語として使う箇所の除外（設計者の追加決定）**: 用語集に載る語であっても、文脈上ふつうの日本語として使う箇所（「利用者」「設計者」「実行」「検査」「段」「操作」「公開」など）には英語を添えない。対象とするのは、概念・術語として定義・対比・規定する箇所である。
4. **複合語・動詞形の扱い**: 英語版で複合術語になる箇所（例: `effect operation`、`built-in effect`、`resource scope`、`let-polymorphism`）は、個別の語へ分解せず複合語全体に一度だけ添える（例: `エフェクトの操作（effect operation）`、`リソーススコープ（resource scope）`、`let多相（let-polymorphism）`）。また、動詞形（「束縛して」「解放する」「解放した」等）や接尾辞の付いた形（「解放済み」）の途中に括弧を挟まず、名詞としての出現（「束縛（binding）」「解放（release）」）に添える。
5. **用語集「前提」の文言の改め方**: 両版の用語集の「前提」では、上記の設計者の決定（点 6 と追加決定）どおり、術語として使うすべての出現に英語を添えることと、除外範囲（見出し・リンクの文字・コード・既に英語の語・ふつうの日本語として使う箇所）を明記する。

### 5.1 注記の要否の判断基準と迷う語の扱い（`RV-D10-EN.09` 中 1・中 2 反映）

照合の台本 `d10/en/tools/check_terms.py` の `ORDINARY_JA_TERMS` は、Check 1・Check 2b の出力を `term` と `ordinary` に仕分けるための補助集合であり、**「注記を付けない語」の一覧ではない**。日本語版で各出現に英語を添えるかは、決定 6 と細則 1〜4 に従って次の三段階で判断する。

1. **原則として全出現に添える術語群（`check_terms.py` の `term` 区分）**: 用語集（`00-04-glossary.md`）に載る語のうち、仕様・処理系・形式化の概念を指す語（`処理系`・`エフェクト`・`モジュール`・`構成子`・`タスク`・`ラムダ`・`レコード`・`ハンドラ`・`ガード`・`契約`・`不透明型`・`多相`・`純粋`・`継続`・`リソース`・`クロージャ`・`モナド`・`ストア`・`字句`・`識別子`・`名前空間`・`変性`・`有用性`・`有効範囲`・`終了状態`・`定数`・`属性`・`診断`・`権限`・`パッケージ`・`パイプ`・`ハンドル`・`正規形`・`燃料`・`区画`・`証明書`・`修正案`・`バージョン`・`コードネーム`・`実験的` 等を含む）。ただし、細則 4 に反する動詞活用の途中・接尾辞の直前・複合語の途中には挟まない。
2. **文脈ごとに判断する境界の語**: 名詞として術語を指す出現に添え、動詞形・接尾辞付き・一般語としての出現には添えない。
3. **原則として一般語として添えない語群（細則 3 の語と一般用法の語）**: 定義・対比で特に術語として導入する箇所以外は添えない。

迷いやすい語の扱いを次の表に定める。

| 語 | 区分 | 注記の扱い | 複合語・活用・除外の例 |
|---|---|---|---|
| `処理系`・`エフェクト`・`モジュール`・`構成子`・`ハンドラ`・`ラムダ`・`レコード`・`ガード`・`タスク`・`リソース`・`不透明型`・`多相`・`純粋`・`継続`・`契約`・`ストア`・`正規形`・`定数`・`診断`・`属性`・`パッケージ`・`字句`・`識別子`・`名前空間`・`変性`・`有用性`・`有効範囲`・`終了状態`・`燃料`・`証明書`・`被覆`・`起点` | 術語（原則全出現） | 単独名詞または独立語（`自身`・`自体`・`全体`・`以外`・`又は`）の前で、英語版の対応行に該当語がある出現に添える（`証明書` は英語版が `certificate` の行で `証明書（certificate）`、`起点` の日本語版注記はすべて用語集どおり `起点（path base）` に揃え、英語版で文脈から短く `base` と書く行は Check 2a の許容略記 `ALLOWED_JA_ANNOTATION_ABBREVS` として認める〔2026-11-28 設計者決定、`RV-D10-EN.11` 軽 5〕。`RV-D10-EN.10` 情報 1 で `被覆`・`起点` を一般語から術語へ移した） | `純粋さ`・`継続型`・`契約名`・`定数倍`・`不変性`・`小文字識別子`・`字句解析器`・`エフェクト引数`・`ラムダ本体`・`ストア型`・`起点付き` の途中には挟まない。DFS の開始点など一般用法の「起点」には添えない |
| `非純粋`・`純粋性` | 術語（前置き・接尾辞付き） | 純粋かどうかを区別する概念を指すときは、複合語全体の後に `非純粋（impure）`・`純粋性（purity）` と添える | `非` や `性` の前後で語を分けたり、全体に `pure` を添えたりしない（2026-11-29 設計者決定と RV-D10-EN.22 情報 7） |
| `解放` | 文脈判断 | リソース解放を名詞で指す出現（助詞・句読点が続く箇所、かつ英語版に `release` がある行）に `解放（release）` と添える | `解放する`・`解放した`・`解放済み` の動詞・接尾辞形には挟まない |
| `脱糖`・`部分適用`・`書式化`・`単一化`・`型検査` | 術語（動詞・複合に注意） | 名詞としての単独出現に添える。`型検査器`・`字句解析器`・`構文解析器`・`型の整形式性`・`閉じた範囲引数`・`診断エンジン` は複合語全体の後に添える | `脱糖した`・`脱糖する`・`部分適用した`・`書式化し、`・`単一化し、`・`型検査済み`・`型検査後`・`脱糖列`・`型パラメータ数` には挟まない |
| `束縛`・`操作`・`実装`・`制約`・`範囲`・`分岐`・`依存`・`書式` | 一般用法が多い語 | 複合術語（`エフェクトの操作（effect operation）`・`閉じた範囲（closed range）` 等）として用語集に載る形には全体に添える。単独の一般用法には原則として添えず、概念を定義・対比する箇所に限って添える | 「実行」「検査」「段」「公開」「利用者」「設計者」「組」「根」「枠」「芯」「単位」「版」「変数」「型」「穴」「リンク」「問い合わせ」も同様に一般用法には添えない |

`check_terms.py` は次の六つの照合を行う（`RV-D10-EN.10` 軽 1・軽 3・情報 1 および `RV-D10-EN.11` 中 1〜3・軽 5 反映）。

- **Check 1（原文 vs 英語版）**: `term`・`conflict`・`ordinary` の三区分で報告する。`ordinary` の語（例: `範囲`）であっても、英語版の同じ行に別の用語集術語の英語（例: `scope`）が散文で現れた場合は `conflict` へ格上げし、`--exclude-ordinary` で隠さない。ただし原文の「範囲」が「範囲付き」の一部である場合と、英語が `scoped`・`scoping` である場合は除外し、語境界の `scope`／`scopes` のみに一致させる。
- **Check 2a（日本語版注記 vs 英語版）**: `日本語（English）` の英語（日本語を含む括弧の入れ子注記を含む）が英語版の対応行にあるかを照合する。`ALLOWED_JA_ANNOTATION_ABBREVS`（`path base` に対する `base` 等）に登録した略記を許容する。
- **Check 2b（日本語版注記漏れ）**: `ORDINARY_JA_TERMS` を除外せず、`term:standalone`・`term:paren`・`term:prefixed`・`term:compound`・`ordinary` の区分で無注記の出現を報告する。`非純粋` と `純粋性` は、表の英語が全体の後にあるときに注記済みとする。中身に日本語を含まない注記括弧のみを伏せ、日本語を含む原文括弧の内部は検査対象とし、括弧内の単独術語出現を `paren` として別区分で出す。片仮名語の判定から中黒 `・`〔U+30FB〕を除外する。
- **Check 2c（細則 4 違反）**: 動詞語尾（`す`・`し`〔`しか` 除く〕・`さ`・`せ`・`ず`・`でき`・`ん` 後の `で`）および独立語一覧（`自身`・`自体`・`全体`・`以外`・`又は`・`以上` 等）に当たらない任意の漢字・片仮名語文字の直前の注記挿入を機械検出する（日本語を含む括弧内の入れ子注記も対象）。
- **Check 3（バッククォート識別子差分、`--check-identifiers`）**: 原文と英語版の行ごとにバッククォート内 ASCII 要素を照合し、欠落（`missing`）だけでなく置き換え・新規出現（`added`）も報告する。
- **Check 4（リンク文字列と引用見出し、`--check-links`）**: 同じ章へのリンク文字列の統一（既訳章の H1 との一致を含む）と、`"..." in [章](...)`・`"..." above/below` の引用見出し名が引用先の見出し一覧（実ファイルおよび `headings.tsv`）に実在するかを機械照合する。

---

## 6. 用語集（`00-04-glossary.md`）の英語版の組み替え（決定 8・中 2）

設計者の決定（点 8）と B01 レビュー（中 2）の処置に従い、次のように組み替える。

- **英語版（`docs/design/00-overview/00-04-glossary.md`）**: 3 列構成とする（関数型・処理系は `Term | Definition | In Benitoite`、Benitoite 固有は `Term | Definition | Defining chapter`）。
- **日本語版（`docs/ja/design/00-overview/00-04-glossary.md`）**: 4 列構成とする（`語 | 英語 | 定義 | Benitoite での扱い` および `語 | 英語 | 定義 | 定める章`）。全 298 語の「英語」列を確定した英語術語で埋める。
- **本設計書で定めた語の区別（中 2）**: 元の用語集で原語の欄が「—」（または形式化の判断名注記）だった 61 語について、英語版は 1 列目の語の末尾に `†` を、日本語版は 2 列目（英語）の末尾に `†` を付け、両版の「前提」に「`†` を付けた語は本設計書で定めた語である（元の用語集で原語の欄が「—」だった語）」と明記する。
- **綴りの統一**: 用語集 L233 の `builtin function` は `built-in function` へ統一する。
- **語順**: 現行の概念群ごとの並び順を保つ。

---

## 7. 影響の一覧

### 7.1 区分 A: 文書の変更（本担当の後の起動で行う。計 22 ファイル群）

| ファイル | 該当行 | 変更内容 |
|---|---|---|
| `AGENTS.md` | L7, L41-44, L50, L63, L69-114, L126, L137-158, L174-176, L219-307 | 概要、`docs/design/`（英語版正）と `docs/ja/design/`（日本語版訳）、`formal/` の 01-12 写し、設計書の規約・決定印・規範語、改造の進め方 4（日本語版の同期規則）、文章の規範（日本語版の全出現両表記）とレビューの観点、設計書への見出し参照とアンカーリンクの更新 |
| `docs/design/README.md` | L1-110（全体） | 英語版化、凡例（`[Decision]`・`[Provisional]` 等）、日本語版 `docs/ja/design/README.md` への案内追加（B01 で実施） |
| `docs/ja/design/README.md` | 新規作成 | 日本語版の目次・凡例、英語版への誘導注記（B01 で実施） |
| `docs/design/06-tooling/06-06-agent-skills.md` | L37, L67-76 | L37 の文法抽出元見出し名の英語化、L67-76 における `docs/ja/design/` の位置付け整理 |
| `docs/design/07-quality/07-03-compiler-testing.md` | `spec_examples`・`spec_coverage`・設計書参照箇所 | 英語版見出し名への反映 |
| `docs/workflow/implementation-request.md` | L3 | `07-03`・`07-04` への日本語アンカーリンクの更新 |
| `docs/workflow/change-plan-template.md` | L3 | 同上 |
| `formal/README.md` | L3, L16, L44, L46, L52, L54, L200, L219, L223, L263, L267, L269, L294, L296, L306, L315（全 16 行） | `01-12`・`07-03`・`07-04` へのリンク文字列とアンカーリンクの更新 |
| `formal/tests/batch5-exchange/README.md` | L5 | 設計書への参照の更新 |
| `tools/spec-coverage/README.md` | L3-36 | 見出し名規則、`NON_RULE_SECTIONS` の表、完了条件表の説明の更新 |
| `tools/bench/README.md` | L74, L112, L142, L248（全 4 行） | `07-02` 等の設計書参照・アンカーの更新 |
| `tools/skill-eval/README.md` | L3, L66 | 設計書への参照の更新 |
| `tools/syntax-measure/README.md` | L59 | `02-10` への参照の確認・更新 |
| `crates/benitoite/testdata/interval-budget/README.md` | L3 | 設計書への参照の更新 |
| `fuzz/README.md` | L16 | `00-03` への参照の確認・更新 |
| `.claude/skills/test-audit/SKILL.md` | L10, L33, L65 | `07-03` の節名参照の更新 |
| `.claude/skills/git-workflow/SKILL.md` | L38 | リリース時の `docs/ja/` の同期対象の確認・反映 |
| `.claude/skills/clean-build/SKILL.md` | L24 | `07-03` の節名参照の更新 |
| `.claude/skills/security-advisories/SKILL.md` | L8 | `07-03` の節名参照の更新 |
| `.claude/skills/benchmark/SKILL.md` | L71, L96 | 設計書への参照の更新 |
| `.claude/skills/skill-eval/SKILL.md` | L8, L67 | 設計書への参照の更新 |
| `.claude/agents/impl-low.md`・`impl-medium.md` | L3, L11, L13, L15 | 最小実行版の保管済み実装プラン向けの定義。原則保持し、言及箇所のみ確認 |

### 7.2 区分 B: 処理系・道具・テストの変更（別担当が行う。計 13 箇所群）

| 対象ファイル・範囲 | 該当行・件数 | 影響と必要な変更 |
|---|---|---|
| `crates/benitoite/src/cli/tools/skill/generate.rs` | L29, L192, L642, L648 | `GRAMMAR_HEADING = "初回リリース版の文法の全体"`、エラー文言、単体テストの見出しを `01-02` の英語見出しへ変更（EBNF 内の `(* ... *)` は英語化後も `strip_comments` が除去する） |
| `crates/benitoite/tests/skill_docs.rs` | L28, L87 | L87 の `chapter.find("### 初回リリース版の文法の全体")` を `01-02` の英語見出しへ変更 |
| `crates/benitoite/tests/spec_examples.rs` | L27-50, L724 | L724 の `Some("### 例")` を `01-02` の英語見出しへ変更。**決定 5（コメント英訳）に伴い、L36・L44・L48 の `EXPECTED_FAILURES` 3 行のコメント文字列（`// 関数型の例`、`// 本体は省略`）も英語コメントへ更新する** |
| `crates/benitoite/src/syntax/parser/effects.rs` | L655-656 | `spec.split_once("### エフェクトの宣言とハンドラ")` を `01-02` の英語見出しへ変更 |
| `crates/benitoite/src/syntax/parser/mod.rs` | L1961-1980 | `"### プログラムと宣言"`, `"### ブロックと文"`, `"### モジュールと import"`, `"### 例"`, `"### 改行による区切り"` の 5 見出しを英語見出しへ変更 |
| `crates/benitoite/src/syntax/parser/traits.rs` | L473-480 | `01-10-resources.md` の最初の ` ```text ` ブロックを `include_str!` で読む。コード本体無変更なら通るが、決定 5 の影響確認対象として記録 |
| `crates/benitoite/src/bytecode/codegen/tests.rs` | L114-160 | `docs/design/01-spec/*.md` と `08-04` の ` ```text ` ブロックをコンパイルする。コメント以外のコード本体は無変更なので通るが、影響確認対象として記録 |
| `tools/spec-coverage/spec_coverage.py` | L23, L25-33, L183, L193, L221, L227, L284, L305-410 | `MILESTONES`、`NON_RULE_SECTIONS`（7 件）、`#### 完了条件`、表ヘッダ、完了条件見出し、および `self_test()` を英語見出し・英語完了条件表へ対応させる。見出しの対応表（`headings.tsv`）に加え、条件の文の対応表（`d10/en/completion-conditions.tsv`）を使って照合を移行する |
| `crates/benitoite/testdata/acceptance/INDEX.md` | L1-26 | `00-03-roadmap.md` の完了条件表と条件の文で突き合わせるため、見出しのほかに条件の文の対応表（`d10/en/completion-conditions.tsv`）が要る。区分 B で `INDEX.md` の条件文を英語へ揃えるか照合方式を調整する |
| `crates/benitoite/testdata/interval-budget/regenerate-reference.py` | L1, L119 | L119 が設計書の見出し参照を生成物へ書き出すため、英語見出しへ更新し、必要なら生成物も再生成する |
| `scripts/check/test_policy.py` | L110-121 | サンドボックス内の `// spec: 01-02 EBNF の表記`、および fixture の `00-03-roadmap.md`・`INDEX.md` を英語化に合わせる |
| `scripts/check.sh` | L321-330, L346 | 現行の自動分類は維持。設計者の決定にある「見出しが存在することの検査」の組み込みは別担当が設計・追加する |
| コードコメント・`// spec:` 印・Skill 再生成 | コードコメント: 1,156 ファイル・4,586 参照・**4,781 見出し**（`fuzz/` 7 ファイル・9 参照を含む）。`// spec:`: `testdata/` 745 ファイル・966 行＋`src/` 16 ファイル・74 行＋`tests/` 5 ファイル・21 行（全体 776 ファイル・1,075 行） | `headings.tsv` を `(chapter, ja_heading)` 鍵で引いて道具で一括置換し、置換表と見出し存在検査を残す。`generate.rs` 更新後に `cargo run -p benitoite --example gen_skill` で生成 Skill に差分がないことを確かめる |

### 7.3 本版の改造ディレクトリ内の文書（決定 11）

設計者の決定（点 11）に従い、本版の改造ディレクトリ内の文書（350 ファイル・1,099 参照）の見出し参照は直さない（章番号が合っていればよい）。worktree 外の `docs/todo/` は英訳完了後に必要に応じて整理する。

---

## 8. 取り込みの方針、分割と各回の検査

### 8.1 取り込みの方針と移行中の既知の失敗（決定 1）

設計者の決定（点 1）に従い、ブランチ `m014/d10-en` 上で B01〜B23 の全章英訳・周辺文書更新を完了し、同じ枝上で別担当が区分 B（見出し一括置換・テストと道具の直書き更新・`EXPECTED_FAILURES` 更新・見出し存在検査の追加・Skill 再生成）を実施する。`scripts/check.sh` を含むすべての検査が通ってから、`m014/d10-en` を一度に `san_benito` へ取り込む。

- **移行中の既知の失敗の記録**: 各回の記録（`d10/en/batches/Bnn.md`）に、既訳章の見出し・コメント変更に起因する既知の失敗を記録する。具体的には、(a) `spec_coverage.py` の失敗（B01 時点で `00-03-roadmap.md` の完了条件表と `01-10` の 25 印）、および (b) B02 以降で壊れる Rust テストと生成道具の直書き（`spec_examples.rs`、`skill_docs.rs`、`generate.rs`、`parser/mod.rs`、`parser/effects.rs`）の該当箇所である。
- **公開時期への配慮**: 全章の英訳と区分 B の移行が揃うまで枝を `san_benito` へ取り込めないため、`0.0.14` の公開計画（K10 完了後の D10 内容反映）との日程調整は較正の回（B01・B02）の実測を踏まえて取りまとめが行う。

### 8.2 起動の順序・較正の回・大章の分割（全 23 回）

B01（155.1 KiB）と B02（140.4 KiB）を較正の回とし、実測から B03 以降の 1 回の量と分割数を見直す。

| 回 | 対象ファイル | ファイル数 | 原文容量 | 目的・注意 |
|---|---|---:|---:|---|
| B01（較正 1） | `00-04-glossary.md`, `00-01`〜`00-03`, `README.md` | 5 | 155.1 KiB | 全術語・全章題の英訳を確定し、表中心の章の処理量を較正する |
| B02（較正 2） | `01-01-lexical.md`, `01-02-syntax.md` | 2 | 140.4 KiB | 仕様章とコード内コメント英訳の処理量を較正する |
| B03 | `01-03`, `01-04`, `01-05` | 3 | 120.7 KiB | `01-04` の実行例ブロックはコード本体をバイト一致保持 |
| B04 | `01-06`〜`01-09`, `01-11`（`01-10` は他章節名引用の最終確認） | 6 | 217.6 KiB | `01-06` の `EXPECTED_FAILURES` 2 件の英語コメントを記録 |
| B05〜B08（4 回） | `01-12-core-calculus.md`（4 分割） | 1 | 1,085.8 KiB | `d10/en/parts/` へ 4 分割出力し、B08 で結合・検証して本体へ反映 |
| B09 | `02-01`〜`02-04` | 4 | 187.6 KiB | パイプライン〜名前解決 |
| B10〜B11（2 回） | `02-05-typechecker.md`（2 分割） | 1 | 294.1 KiB | `d10/en/parts/` へ 2 分割出力し、B11 で結合・検証して本体へ反映 |
| B12 | `02-06`〜`02-08` | 3 | 210.9 KiB | IR・バイトコード・VM |
| B13 | `02-09`〜`02-11` | 3 | 222.8 KiB | ランタイム・診断・埋め込み（`02-09` L204 の `01-10` アンカーを更新） |
| B14 | `03-01`, `03-06` | 2 | 173.7 KiB | ライブラリ構成と標準ライブラリ（表 338 行） |
| B15 | `03-07`〜`03-10`, `05-01` | 5 | 210.0 KiB | IO・テキスト・ネットワーク・外部関数・配布 |
| B16 | `06-01`, `06-03`, `06-04`, `06-06`, `06-09` | 5 | 229.6 KiB | ツールチェーン全体 |
| B17 | `07-01`〜`07-03` | 3 | 160.3 KiB | セキュリティ・性能・テスト戦略 |
| B18〜B21（4 回） | `07-04-formal-semantics.md`（4 分割） | 1 | 757.5 KiB | `d10/en/parts/` へ 4 分割出力（各回 160〜246 KiB、上限 275 KiB 以内） |
| B22 | `08-01`〜`08-04` | 4 | 270.1 KiB | 付録全体（`08-04` の 150 コードブロックはコメントのみ英訳） |
| B23 | 全章の `#anchor`・節名引用照合、`headings.tsv` 確定、区分 A 更新 | — | — | 全アンカー、本文中の節名引用、外部リンク 21 件を検証し、`AGENTS.md` 等を更新 |

### 8.3 大章（`01-12`・`07-04`）の分割境目と途中状態（決定 12・軽-2）

設計者の決定（点 12）に従い、複数回に分ける章（`01-12`・`02-05`・`07-04`）の途中の出力は `d10/en/parts/<章番号>.part<N>.md` へ書き出し、最後の回で全パートを結合・検証してから `docs/design/` と `docs/ja/design/` へ反映し、一時パートを削除する。

`01-12-core-calculus.md`（1,085.8 KiB、5,335 行）は H3 見出しの境目で 4 分割し、全 4 回を 275 KiB 以下へ揃える。

- B05: L1–L1434（270.2 KiB、冒頭〜「区間解析の対象構文の評価関係」）
- B06: L1435–L2838（271.6 KiB、「区間解析の直接引数と固定の定義域」〜「操作の対象の範囲の領域と被覆」）
- B07: L2839–L4010（269.2 KiB、「Scope の局所解析の状態と規則の表」〜「篩を含む定義とプログラムの適格性」）
- B08: L4011–L5335（274.8 KiB、「旧判断の適格な入力」〜末尾）

`07-04-formal-semantics.md`（757.5 KiB、1,877 行）は確認レビュー（軽-2）を受けて境目を調整し、全 4 回を 250 KiB 以下（上限 275 KiB 以内）へ揃えた。

- B18: L1–L454（176.3 KiB、冒頭〜「篩を含む形式化の範囲」前半）
- B19: L455–L871（175.1 KiB、「篩を含む形式化の範囲」後半〜「形式化で仮定するもの」中盤）
- B20: L872–L1529（246.0 KiB、「形式化で仮定するもの」後半〜「01-12 との対応」前半）
- B21: L1530–L1877（160.2 KiB、「01-12 との対応」後半〜末尾）

### 8.4 各回の検査

B01〜B22 の各回の終了時に、次の 8 項目をスクリプトで確かめ、`d10/en/batches/Bnn.md` へ記録する。

1. **コードブロックの整合（決定 5・B05 追加決定）**:
   - **英語版**: 第 3.2 節の規則に従い、コードブロック内のコメント以外のコード本体・空白・行数・行順が基準版（`892867ded`）とバイト一致し、コメントの行の位置と数が一致し、コメントに日本語が残っていないこと。規則・数式のブロックは行数・行順を保ち、空白を詰めれば日本語以外（規則名・記号・識別子・式）が一致し、日本語が残っていないこと（列揃えのため空白を変えた行は日本語を含まない行も含めて回の記録に一覧する）。図ブロックは構造を保ち日本語が残っていないこと。
   - **日本語版**: すべてのコードブロックが基準版（`892867ded`）とバイト単位で完全一致すること。
2. **見出しと `headings.tsv` の対応**: 英語版・日本語版とも、見出しの数・水準・順序が基準版と一致し、`headings.tsv` の行と一対一に対応する。章内に英語見出しの重複がない。
3. **相対リンクと他章から入るアンカーの棚卸し**: 英語版内の相対リンクが切れていないこと（設計書外リンクは日本語版で `../` が 1 段増えていること）を確認する。同時に、設計書全体から今回の対象章へ入っている `#アンカー` リンクを機械抽出し、記録に残す。
4. **`spec_coverage.py` と既知失敗の確認**: `python3 -I tools/spec-coverage/spec_coverage.py` を実行し、失敗が既訳章の未移行の `// spec:` 印および `00-03-roadmap.md` の完了条件表だけであることを確かめて件数を記録する。あわせて、B02 以降で影響を受ける Rust テスト・道具の既知失敗一覧を更新する。
5. **日本語版の内容非改変と英語版追加文の同期（軽 2）**: 先頭の翻訳注記・設計書外リンクの `../` 追加・用語集術語への全角括弧英語注記、および英語版で原文から書き足した・書き換えた文の日本語訳を除き、基準版と本文の内容が一致すること。英語版で原文から変えた文がある場合は、その一覧を各回の記録に書き、同じ内容を日本語版へも反映する。先頭の注意書きの `訳の元` は、英語版を書き終えた後の `git hash-object` の 40 桁 blob SHA-1 で埋める。
6. **大章（`01-12`・`07-04`）の追加検査**: バッククォート内の識別子集合と数値を基準版と照合し、欠落がないことを確かめる。
7. **原文の用語集術語と英語版の照合（RV-D10-EN.04 中 1・RV-D10-EN.05 軽 5）**: `python3 -I d10/en/tools/check_terms.py`（標準ライブラリのみ）を実行し、元の日本語の章の行にある用語集（`00-04-glossary.md`）の語について、確定した英語（複数形・活用・ハイフン有無の揺れを許す）が英語版の同じ行に原文の出現回数以上あるかを照合する（文脈で訳が分かれる「正規形」は型・効果の文脈で `normal form`、整形の文脈で `canonical form` を求める）。不足する行はすべて一件ずつ確認し、訳語を直すか、用語集の術語でない一般の用法など直さない理由を回の記録に残す。
8. **日本語版の英語注記の付け違い・付け漏れの照合（RV-D10-EN.04 中 1・RV-D10-EN.05 軽 5・RV-D10-EN.06 情報 3）**: 同台本 `check_terms.py` で、(a) 日本語版の注記 `日本語（English）` の English が英語版の対応する行にあるか（付け違い）と、(b) 日本語版の本文（見出し・リンク文字・コード・括弧内・引用見出しを除く）に非一般の用語集術語が注記なしで現れていないか（付け漏れ）を照合する。設計者の決定（点 6 と追加決定）に従い、術語として使う箇所は同じ行・同じ段落の二度目以降の出現も注記の対象とする（ふつうの語として使う箇所のみ除外する）ため、Check 2b が同じ行の二度目以降の裸の出現を報告する仕様を正とし、B08 以降の日本語版作成でも全ての術語出現へ注記を添える。検出した行はすべて一件ずつ確認し、直すか、直さない理由を回の記録に残す。

最終統合（B23）では、設計書全体の全アンカーリンク（266〜275 か所）、設計書外の相対リンク（21 か所）、本文中で引用している他章の節名（`"..."`）が `headings.tsv` と一致することを全件照合する。

---

## 9. 所要時間と起動回数の見込み（較正前・軽-3 反映）

1 回あたりの固定時間（起動・規約と用語集の確認・末尾の自動検証: 5〜10 分 / 回 × 23 回 ＝ **1.9〜3.8 時間**）と、原文 4,436.2 KiB に対する性質別の変動時間に分けて見積もる。

| 区分 | ファイル数 | 原文容量 | 想定単価（秒 / KiB） | 根拠 | 所要見込み（時間） |
|---|---:|---:|---:|---|---:|
| 固定時間（23 回 × 5〜10 分） | — | — | — | 起動・用語集と規約の確認・自動検証 | 1.9〜3.8 |
| 通常散文中心の章 | 30 | 1,377.3 KiB | 7〜13 | 試行実測 7.3 秒/KiB を下端基準とし、難度差の余白を置く | 2.7〜5.0 |
| 表が多い章（`00-04`・`03-06`・`08-03`・`02-10` 等） | 12 | 962.1 KiB | 10〜18 | 表の列組み替え・セル対応・外部出典照合 | 2.7〜4.8 |
| コード例が多い章（`01-02`・`08-04`・`06-03`・`06-04`） | 4 | 253.5 KiB | 5〜9 | コード本体をバイト一致保持しコメントのみ英訳 | 0.4〜0.6 |
| 形式化・Lean 写しの大章（`01-12`・`07-04`） | 2 | 1,843.3 KiB | 9〜16 | 全体の 41.5%。Lean 識別子・定理名・規則名の精密照合と分割結合 | 4.6〜8.2 |
| 最終統合と周辺文書（B23、変動分） | — | — | — | 全アンカー・節名引用照合と区分 A の 22 ファイル群の更新 | 0.8〜1.5 |
| **合計（案 A: 日英全文出力・本担当の能動時間）** | **48** | **4,436.2 KiB** | — | **表の各行の和と一致（起動 23 回）** | **13.1〜23.9 時間（中心 18.5 時間）** |

- **案 B（決定 6 の写し＋差分編集）の導き方（軽-3）**: 案 A の変動時間小計（`2.7+2.7+0.4+4.6 = 10.4` 時間 〜 `5.0+4.8+0.6+8.2 = 18.6` 時間）について、日本語版の全文出力を省くことで変動時間が 2〜3 割縮む（0.7〜0.8 倍: 下端 `10.4 × 0.7 = 7.28` 時間、上端 `18.6 × 0.8 = 14.88` 時間）と仮定し、固定時間（1.9〜3.8 時間）と B23（0.8〜1.5 時間）を加えると、下端 `7.28 + 1.9 + 0.8 = 9.98`（約 10.0 時間）、上端 `14.88 + 3.8 + 1.5 = 20.18`（約 20.2 時間）、すなわち **10.0〜20.2 時間（中心 約 15.1 時間）** となる。なお、決定 6 で日本語版が「全出現への英語注記」へ広がったため、案 B の実際の単価は B01（較正 1）・B02（較正 2）の実測で更新し、`d10/en/batches/B01.md` に改定後の見込みを記録する。
- **見積もりに含まないもの**: 取りまとめ（Claude）のレビュー、手戻り、起動待ち時間、および別担当による区分 B の所要時間。
