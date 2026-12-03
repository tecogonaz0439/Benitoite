# R30.30 設計書への反映の結果

2026-11-18。作業場所は `<repo>`。開始時の B_WORK と HEAD は `73f83962e3aa0b9c8d7ae2a655a1c6cb7963ad6f`、ブランチは `m014/r30.30` である。git の書き込み操作・ネットワークの利用・サブエージェントの起動は行っていない。

## 指示と作業範囲

AGENTS.md の設計書の規約・文章の規範・実装の規約・テストの運用、detail.md 第5.0節、units.md の冒頭、units-de.md の R30.30、checks.md 第7.2節、signatures.md の範囲・実行・検査計画の署名を確認した。R30 の各単位の結果と、現在の Rust・Lean の該当する定義を照合した。`private/AGENTS.md` は存在しなかった。

依頼文の写しは R30.30 を units.md に置いているが、現在は群 D・E が units-de.md に分割されている。R30.30 の本文は写しと一致した。共通の指示10の work は、取りまとめの補足を優先して未実施である。

スキル `japanese-tech-writing` は共通のスキルの場所から読み込めた。日本語の常体と既存の用語を用いた。追加した用語集の行は、既存の仕様・形式化の「範囲の式」と、依頼が指定した PathBases・入口のルートディレクトリ・パス変数の定義であり、新しい言語機能や独自の訳語を作っていない。`test-audit` も読み、下の四つの問いへ答えた。シェルの実行には `rtk` を用い、Cargo と検査の生の出力が必要な箇所は `rtk proxy` を経由した。

作業中に別の更新によって HEAD が `a90a5d177d8bba7b7695856b26329d9f6411882d` へ進んだ。`git diff --numstat B_WORK HEAD` は、R30.27b と R30.29 の results.md がそれぞれ4行追加・削除0行だった。本担当はこの二ファイルを変更していない。処理系・テスト・生成物の B_WORK からの差分は0行であり、今回の照合と局所検査の対象コードは変わっていない。

## 変更したファイル

設計書15ファイルと本記録だけを変更した。以下のパスは `docs/design/` からの相対パスである。

| ファイル | 反映した内容 |
|---|---|
| `00-overview/00-04-glossary.md` | 範囲の式、パス変数、入口のルートディレクトリ、PathBases。閉じた範囲と束縛された範囲変数の区別 |
| `01-spec/01-06-type-system.md` | At の添字の選択・成功値の射影と拡大、PathBases、Refinement.check の型引数の許容・推論・実行時検査、発行を持つ効果の差し引きの制限、範囲パラメータの具体化 |
| `01-spec/01-07-effects.md` | 起点・相対範囲・secrets、正規形と静的な被覆、Environment の差し引きの制限 |
| `02-impl/02-04-resolver.md` | 範囲引数の解決が RangeExpr を保存し、起点を OS で解決しないこと |
| `02-impl/02-05-typechecker.md` | RangeIndex と RangeExpr、At の入力と追加拒否、handled(H)、Refinement.check の型付けと消去前の計画、外部結果の全入れ子の計画。E0821 の旧表の行を撤去 |
| `02-impl/02-06-ir-and-lowering.md` | 開いた範囲の列と捕捉、RefineCheck の計画・隠れた環境、篩のない目標の通常の Ok への脱糖 |
| `02-impl/02-08-vm.md` | PathIn・PathBases の表現、範囲の表と隠れた値、待つ IO と両 VM 方式・参照実行器、Refinement.check と外部結果の検査 |
| `02-impl/02-09-runtime.md` | σ の固定・HOME 未束縛・入口の RequiredBases と R0302、部分観測と閉じた篩の検査の共有処理 |
| `02-impl/02-10-diagnostics.md` | R0302、R0602 の文章・JSON・終了状態、E0821 の欠番 |
| `03-interop/03-01-library-structure.md` | 非公式の Refinement、Scope の組み込み不透明型と公開保存型、pathBases の発行 |
| `03-interop/03-06-stdlib.md` | At の署名・解析と解決・失敗順、PathBases、AtDetail の九欄と公開保存型、ScopeError.At の Show、Refinement の公開 API |
| `03-interop/03-07-io-modules.md` | At の解決済みパスを使う File の六操作、Process.pathBases と Environment |
| `03-interop/03-10-external-functions.md` | WIT の照合と受信後の全入れ子の篩検査、不透明標準型の境界の拒否 |
| `07-quality/07-01-security-model.md` | 固定した σ の下の所属、篩検査と権限制御の区別、外部結果の保証の範囲 |
| `07-quality/07-04-formal-semantics.md` | 現在の処理系と形式化の対応表、At の既知の受理差、home 未束縛の模型の保証外、TODO-341、検査の消去を実装していないこと |

Rust・標準ソース・テストの追加・変更・削除は0行である。生成 Skill は指定の生成器を実行して作り直したが、差分は0行だった。

## 完了条件と確認の証拠

| 項目 | 結果・確認したコマンドと出力 |
|---|---|
| W-D の work | **未実施（取りまとめの担当）**。checks.md 第7.2節の文書だけの単位の指定と、依頼の補足に従う。担当が実行する局所検査は下表の全件が済み |
| 指定された設計書への反映 | 済み。`git diff --name-only B_WORK -- docs/design` を確認し、上表の15ファイル。実装と設計書の差分をレビューし、後の予定の文を書いていない |
| 現行の At と Lean の範囲の区別 | 済み。`Surface/ScopeSound.lean` の productionRules、OpenScopeAccept と Rust の `scope/accept.rs`・`scope/local.rs`・`scope/lower.rs`、R30.17b・.17d・.28 の記録を照合。At の非 Top の成功値の射影・拡大を Rust が受理し、現在の Lean の実入口が断る差を07-04に明記。Lean の定義と01-12の写しは変更していない |
| TODO-341 の制限 | 済み。R30.28 の denials.md の「処理系が Lean より少なく受理する行」と、R30.21 の最終の記録を照合。元の関数引数の文の位置の射影・拡大は受理しないと記載。直接 return 内・節の入口とは区別 |
| E0821 の行の撤去と欠番 | 済み。`git grep -n E0821 -- crates/benitoite/src docs/design` の該当は、codes.rs の「撤去済み。欠番を保つ」コメントと02-05・02-10の欠番の説明だけ。診断の表の旧行は0件 |
| 既存の見出しの改名・削除と参照 | 済み。基準版を `git show B_WORK:<path>` で読み、現在の全見出しと比較。出力は `headings: 15 files, 0 removed/renamed, 9 added`。改名・削除がないので、それに伴うコードコメント・テストの印・生成器の参照の変更は不要 |
| 仕様の text の例 | `01-spec text examples: 0 files changed`。基準と現在の text のブロックを比較し、例の変更なし。依頼が必須とする spec_examples は変更の有無によらず実行済み |
| 相対リンク | 済み。後述の Python を実行し、更新した設計書と本記録のファイルの存在と Markdown の見出しの参照先を検査。最終出力は後述 |

共通の指示7の完全名を指定する新しい試験は、この単位の完了条件にない。表の形の試験の追加行もない。spec_examples は依頼が指定した統合ターゲット全件を実行した。

## 局所の検査

Cargo はオフラインで実行した。各コマンドには20分の上限を設け、超過したコマンドはない。`rtk` の hook 未設定の通知は、Cargo や検査の診断ではないため、以下の出力の抜粋から除いている。

| 実行したコマンド | 結果 | 出力の行・所要 |
|---|---|---|
| `cargo build -p benitoite --all-targets` | 済み、終了0 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 52s``。外側112.55秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 済み、終了0 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 37.72s``。外側37.83秒 |
| `cargo fmt --all -- --check` | 済み、終了0 | 整形差分の出力なし。外側3.84秒。fmt による修正は不要 |
| `cargo run -p benitoite --example gen_skill` | 済み、終了0 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.15s``、``Running `target/debug/examples/gen_skill` ``。生成先の wrote の行も確認。外側0.52秒 |
| `cargo test --test spec_examples` | 済み、終了0 | `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.77s`。外側9.78秒 |
| `python3 tools/spec-coverage/spec_coverage.py --self-test` | 済み、終了0 | `self-test passed (6 runner marker(s), first-release headings, directory tests, shebang, ignored fixtures, completion tables and invalid input)`。外側0.07秒 |
| `git diff --check` | 済み、終了0 | 出力なし |

sandbox の既知の失敗に該当するコマンドは、今回の担当の検査にはない。lib 全件・HTTP・golden・Lean のビルド・交換の全比較・change・release は本単位では未実施であり、成功とは扱っていない。

## test-audit の作成時の関門

テストの追加・変更・削除はない。四つの問いを SKILL.md の文のまま示す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   新しいテストは作らない。指定の既存の spec_examples は設計書の例が検査可能であることを確かめ、spec-coverage の自己検査は見出しと検査の印を読む道具を確かめる。相対リンクの検査と差分レビューで、文書の参照と実装との対応を確認した。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   仕様例の構文や期待する失敗を壊せば spec_examples が失敗する。参照先ファイルや見出しを失えば相対リンクの検査が失敗する。実装と本文の意味の食い違いはこれらだけで検出できないので、現在のソースとの照合も行った。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   本番の振る舞いを変えないため、既存の境界のテストを使い、新しい試験を重ねない。設計書の文章を字面で探すだけの恒久的なテストは追加しない。取りまとめが本改造の既存の回帰検査を実行する分担も保つ。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。処理系とテストの差し込み口は変更していない。新しい長い試験と gc-stress の大きさを調整する試験もない。

## 共通の指示9の grep

実行したコマンド:

```sh
git diff 73f83962e3aa0b9c8d7ae2a655a1c6cb7963ad6f -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力0行、grep の終了コード1（該当なし）。本番と試験の内外ともに理由を付ける追加行はない。`git diff --numstat B_WORK -- crates/benitoite` も出力0行であり、生成器によるソースと同梱物の実質の変更もない。

## 計画からのずれと申し送り

- units-de.md への分割と、別の更新による結果記録8行の追加は上記のとおりである。署名・Lean・受理の規則・実行時の処理は変更していない。
- 対象の章と整合させるため、名前解決の02-04、消去前の計画の受け渡しの02-06、外部境界の03-10にも現在の実装を反映した。いずれも許可された `docs/design/` の該当章である。
- At の既知のパターンは期待型より優先し、未知のときだけ期待型を使う。最終の差分レビューで `resolve_at` の `pending.literal.or(expected)` と照合した。既知の範囲を Top へ置き換える案や、Lean の別の作業木の変更は本文へ入れていない。
- 07-04 は L70 の申し送り #36 が求める処理系との対応のうち、この開始版で実装した範囲だけを更新した。At の必須の受理の差、home 未束縛が現在の Lean の模型の保証外であること、TODO-341 を残し、形式化の保証を拡大していない。
- D10 へ、利用者向けの `docs/reference/benitoite.md`「Complete and partial handlers」に、Environment は全操作の節があっても差し引けないことを反映する作業を申し送る。本単位では英語の利用者向け文書・日本語訳を変更していない。
- 取りまとめへ W-D の work、独立レビュー、受け入れを申し送る。本担当の局所検査は全て成功した。

## 相対リンクの検査の再現手順

次のプログラムを、`<repo>` で `python3 -` に渡して実行した。外部 URL は対象外とし、フェンスとインラインのコード内の関数記法を Markdown のリンクと誤認しないよう除く。最初の試行はインラインの関数記法14件をリンクと誤認したため、コードを除く処理を補って再実行した。文書のリンク切れの14件とは扱っていない。

```python
from pathlib import Path
import re,subprocess,sys
from urllib.parse import unquote,urlsplit
base='73f83962e3aa0b9c8d7ae2a655a1c6cb7963ad6f'
paths=[Path(s) for s in subprocess.check_output(['git','diff','--name-only',base,'--','docs/design'],text=True).splitlines()]
result=Path('docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.30/results.md')
if result.exists(): paths.append(result)
def prose(text):
 out=[]; fence=None
 for line in text.splitlines():
  m=re.match(r'^\s*(`{3,}|~{3,})',line)
  if m:
   if fence is None: fence=m.group(1)[0]
   elif fence==m.group(1)[0]: fence=None
   continue
  if fence is None: out.append(line)
 return '\n'.join(out)
def anchors(path):
 seen={};out=set()
 for line in prose(path.read_text()).splitlines():
  m=re.match(r'^#{1,6}\s+(.+?)\s*#*$',line)
  if not m:continue
  slug=re.sub(r'[^\w\- ]','',m.group(1).lower()).replace(' ','-')
  n=seen.get(slug,0);seen[slug]=n+1
  out.add(slug+('-'+str(n) if n else ''))
 return out
errors=[];links=0;fragments=0
for path in paths:
 body=re.sub(r'(`+)(.*?)\1', '', prose(path.read_text()), flags=re.S)
 for match in re.finditer(r'\[[^\]\n]*\]\(([^)\n]+)\)',body):
  dest=match.group(1).strip().strip('<>');url=urlsplit(dest)
  if url.scheme or url.netloc:continue
  target=path.parent/unquote(url.path) if url.path else path
  links+=1
  if not target.exists():errors.append(f'{path}: missing {dest}');continue
  if url.fragment and target.suffix=='.md':
   fragments+=1
   if unquote(url.fragment) not in anchors(target):errors.append(f'{path}: missing anchor {dest}')
print(f'relative-links: {len(paths)} files, {links} links, {fragments} anchors, {len(errors)} errors')
for error in errors:print(error)
sys.exit(bool(errors))
```

最終の出力:

```text
relative-links: 16 files, 1197 links, 165 anchors, 0 errors
```

終了コード0。設計書から非公開の TODO 文書・改造の履歴・作業用ディレクトリへのリンクは追加していない。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分の要所（07-04 の At の受理の差の記述、02-05 の E0821 の行の撤去、個人のパスの無いこと）を読んだ。work は別機で走らせた: `scripts/check.sh --level work --base a90a5d177d8bba7b7695856b26329d9f6411882d`（自動の選択。文書の検査）、外側 14 秒、終了 0。
