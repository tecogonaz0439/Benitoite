# C2 の手元の許諾・勧告と四ツールの再照合

2026-12-02。対象は C2 commit `402196448c447c2a952fa4c4cf8ba919f45cec18`、tree `d60020d86ba5ed277fd3aa3ef9fcb061fd2255a2` である。親は C1 `138d6785cb6e70880d55d47187ee5e94b04678a1` である。C2 の change の許諾・二 lock の勧告と、release の二 lock の勧告を、別々の実行・出力として採取した。

両水準の最終実行は完走し、両方で workspace 12 件、fuzz 11 件の勧告を検出した。勧告の ID、パッケージと版、注記、依存経路の記録は C1 と同一だった。今回の表示単位の終了 0 は勧告がないことや解消したことを意味しない。生の cargo-deny は各対象で終了 1 だった。

## 実行と入力

| 実行 | UTC の開始・終了 | 検査本体の時間 | 範囲 |
|---|---|---:|---|
| C2 change | 01:22:59.736109–01:23:04.347317 | 2.107 秒 | 既存の workspace の許諾確認、および workspace/fuzz の勧告 |
| C2 release | 01:23:33.612098–01:23:37.783416 | 1.771 秒 | workspace/fuzz の勧告 |

元の [実行器](scripts/run_local_checks.py) と [共通処理](scripts/common.py) は C1 で確認した台本を変更せず使った。引数は C2 の commit/tree と B0 `80e8127a4f7edff946529153b2002666cc35edc1` である。それぞれ同じ指定の dry-run で対象を確認した後に実行した。[change の記録](change/summary.json) と [release の記録](release/summary.json) にコマンド、全入力の前後指紋、実版、終了状態を残した。許諾確認は workspace の既存の `licenses` 単位であり、fuzz の許諾確認を実行したとはしていない。

| 入力 | bytes | SHA-256 |
|---|---:|---|
| `Cargo.lock` | 50,695 | `31aec6efdf14b4aa1205082e560cb30e71b5242848ca5192bb495ac47cbfc286` |
| `fuzz/Cargo.lock` | 50,173 | `1b6372ad7b0aeeb30758c73e4a053b66e7ba3bb7d633f22643301cb7df16d9a3` |
| `deny.toml` | 303 | `be3a44ae7ba8be1804238592020094f8c49b5e9e9ed2fc0f625d6d72f5ab5d31` |

両実行で、manifest・二 lock・設定・検査台本等の 12 入力は前後不変であり、候補の Git blob とも一致した。二 lock の内部の前後 SHA も一致した。対象構成は既存の `deny.toml` の aarch64-apple-darwin、x86_64-unknown-linux-musl、aarch64-unknown-linux-musl である。未調査の構成へ結論を広げていない。

cargo-deny は `0.20.2`。RustSec DB は両水準で取得し、commit は C1 と同じ `8b46c1ad6c00f8bf237b4b12a64652364eb3b2e8` だった。共通設定の写しへ DB の保存先だけを加えた有効設定の SHA は `d5b98243f07c231a6dad8553baeff313ce71fde8e4aca7a6bfaf491af72fed9a` である。C1 との差はこの保存先であり、allow/ignore や対象構成を変えていない。実際に渡した設定の SHA と、公開用にパスを正規化したファイルの SHA は別々に保持している。

## 最初の試行とソースの写し

候補 P と既存作業へ出力を作らないため、C2 の追跡木を `git archive` で読み出して検査した。最初に改造の作業領域内へ置いた写しでは、Cargo が fuzz の親を探索して外側のワークスペースを見つけ、fuzz の metadata 取得に失敗した。workspace は 12 件を検出したが、fuzz は未照合であり、検出 0 件として扱っていない。この [最初の試行](initial-change/summary.json) と [原因](initial-attempt.json) は、そのまま保持した。最終の change には採用していない。

取りまとめの了承後、祖先に `Cargo.toml` のない専用の一時パスへソースの写しを移した。検査の `target` は証拠用領域へ向け、結果・DB・原ログをそこへ保存した。新しい change と release を順に行い、両方の二 lock を最後まで照合した。候補の追跡ファイル、正式な検査台本、入力をこの回避のために変更していない。

写しの commit/tree、清浄性、アーカイブの指紋、配置変更の理由は [source-copy.json](source-copy.json) にある。元の候補の清浄性・12 入力と index の指紋も終了時に照合した。候補の Git 履歴・index・作業木には書き込んでいない。製品のビルド・テスト、Lean のビルド、新しいツールチェーンの導入は実行していない。

## C1 と比べた依存の勧告

workspace は `RUSTSEC-2026-0422`、`0423`、`0424`、`0486`、`0566`、`0567`、`0568`、`0569`、`0570`、`0571`、`0572`、`0573`。fuzz はそのうち `0486` を除く 11 件である。`0486` は rustix `1.1.5`、ほかの 11 件は wasmtime `49.0.4` に対応する。修正版と依存経路は各 [change の report](change/advisories/report.json)・[release の report](release/advisories/report.json) にある。rustix は `1.1.6`、今回の wasmtime 49 系では初めの 3 件が `49.0.5`、後の 8 件が `49.0.6` 以降を案内している。

[comparison.json](comparison.json) は C1 と C2 の各対象を分け、新規 ID、消失 ID、内容が変わった勧告記録がすべて 0 件だったことを記録する。比較に使った C1 原記録の指紋は [C1-reference-fingerprints.json](C1-reference-fingerprints.json) にある。C1 の実行を C2 の実行へ読み替えていない。各 API への到達性を今回あらためて全件検証したとはしておらず、評価は [C1 の資料](../c1-local/README.md) と既存の判断を引用する。

## Rust・Cargo・Lean・elan

今回の実版は Rust `1.98.1`、Cargo `1.98.1`、Lean `4.34.1`、elan `4.2.4` だった。導入済み一覧を先に確認したうえで版を照会し、自動導入は行っていない。Rust commit は `48a229ceaefd4985c50990b14116b6d856af0985`、Cargo は `797e8a9bca276c1c9f9f738d2a20f484fa4eea9d`、Lean は `5045d0056413266e57c625dcd7c365b10e377c52`。実版の全出力は各実行記録にある。

C2 の候補を指定して [取得器](scripts/fetch_tool_sources.py) を使い、01:19:20.889702–01:19:31.925118 UTC に公式の 16 資料を新しく取得した。すべて HTTP 200 であり、URL・時刻・bytes・SHA は [tool-sources.json](tool-sources.json) に保存した。取得成功と影響の評価は別である。

- Rust の Cygwin の勧告は公表範囲 `>=1.87.0,<1.89.0`、修正版 `1.89.0` であり、実版はその範囲外である。Rust の告知と他の全個別勧告本文を今回すべて再評価したとはしていない。
- Cargo の二つの GHSA は、公開本文が修正を同梱する Rust `1.96` / `1.96.0` を示している。実 Cargo は `1.98.1` である。crate の `0.97.0` と CLI の版を直接数値比較していない。
- Lean の既知二 CVE の公開範囲は、`CVE-2026-72844` が `4.32.2` 未満と `4.33.0-rc1`、`CVE-2026-72711` が `4.32.2` 未満であり、実版 `4.34.1` は範囲外である。4.35 の公式資料にある runtime の三修正は 4.34.1 への backport が記載されている。一方、`#16279` の同等修正・到達性・現在の証明への影響は未確認のままである。
- elan `4.2.4` は、C1 で確認した履歴上、アーカイブのパス処理の `#211` を含まない。今回は導入済み Lean の版を照会しただけで、elan による新規アーカイブの取得・展開は行っていない。過去や今後の展開の安全性を確認したとはしない。

Rust/Cargo の勧告一覧の ID 集合はそれぞれ 6 件・7 件で、C1 からの増減はなかった。Lean/elan の同じ一覧には公開 GHSA がなかった。[一覧の比較](advisory-list-comparison.json) と [対象ごとの評価](toolchain-assessment.json) を参照する。この範囲の確認を四ツール全体の無影響の証明にはしていない。

上流のタグ・PR・比較の 11 本文と評価は C1 の取得を引用し、実行版が C1 と完全一致することを C2 で新しく確認して結び付けた。[upstream-provenance.json](upstream-provenance.json) は引用元と本文の指紋を持ち、C2 で API を再取得した記録とはしていない。コミット API の verification は unsigned であり、タグ署名を検証済みとはしていない。他端末の C2 の実版、fuzz/Miri の nightly、Lean `#16279` の影響、elan の全依存・全変更の対応は未照合として残る。

## 判断と保存

2026-11-30 の既存の設計者判断は、依存更新をこの版へ加えず、次の改造の最初の照合で判断するというものである。[security-advisories.md](../../../security-advisories.md) と C1 の評価を引用し、新しい ignore や候補を止める条件は加えていない。今回の結果によって新しい版判断を代行していない。

元の記録の指紋と公開用ファイルの指紋は [normalization.json](normalization.json) で区別した。コマンドの stdout/stderr の生の指紋と終了状態を保ち、公開用のテキストだけパスを正規化した。公式 HTML/API の大きい本文は公開ツリーへ重複して置かず、URL・時刻・bytes・SHA と引用の来歴を残した。この資料は手元の二単位と四ツールの照合結果であり、C2 全体の受け入れは別である。
