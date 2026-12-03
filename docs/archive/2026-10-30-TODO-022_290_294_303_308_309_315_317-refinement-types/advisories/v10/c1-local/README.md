# C1 の手元の許諾・勧告と四ツールの再照合

2026-12-02。対象はC1 `138d6785cb6e70880d55d47187ee5e94b04678a1`、木 `d6ae5a60a38c077468f4db5b61e46544c701fc6f` である。changeの手元2単位とreleaseの勧告を別々に新規実行した。workspaceは12件、fuzzは11件の既知勧告を検出し、前回CからID・クレート版・勧告記録の増減や変更はなかった。検出0件という結果ではない。

四ツールの公式16資料も今回取得した。Rust/Cargo 1.98.1、Lean 4.34.1、elan 4.2.4は、この手元端末で導入済みを確認して版表示した値である。別機のC1の版へ読み替えない。製品ビルド・テスト、Lean/Lakeのビルド、新規ツールチェーン導入は行っていない。

## 二水準の実行と入力

| 割当 | 実行した内容 | UTC開始/終了 | 検査本体の経過 | 結果 |
|---|---|---|---:|---|
| changeの手元分 | `scripts/check.sh --level change --base 80e8127a4f7edff946529153b2002666cc35edc1 --only licenses,advisories`。同じ引数のdry-run後に一回実行 | 00:28:39〜00:28:43 | 2.718秒 | 表示単位終了0、許諾成功、二lockに既知勧告 |
| releaseの手元分 | `scripts/check.sh --level release --base 80e8127a4f7edff946529153b2002666cc35edc1 --only advisories`。同じ引数のdry-run後に一回実行 | 00:31:14〜00:31:17 | 1.753秒 | 表示単位終了0、二lockに既知勧告 |

実行の包みは `run_local_checks.py` であり、[実行した台本](scripts/run_local_checks.py)と[共通の版・入力の採取](scripts/common.py)を保存した。二水準を同じ実行の引用で済ませていない。各水準の全コマンド・終了・時間・出力指紋は [change/summary.json](change/summary.json) と [release/summary.json](release/summary.json) にある。見込みは許諾が秒〜数分、二lockが約1〜3分＋DB取得だった。今回の短い値はこの端末とこのDB取得の実測であり、別機の見込みへ一般化しない。

候補のmanifest、二lock、deny/about、固定版、実行器等の12入力をC1の追跡blobと照合し、実行前後の全bytes/SHAが同じであること、終了後の候補・木と清浄性を確認した。`CARGO_INCREMENTAL=0`を使い、producer/Rust flags等の指定を引き継がない。DBの保存先だけを一時の共通設定へ加え、追跡設定へignoreやその他の例外を足していない。

| 入力 | bytes | SHA-256 |
|---|---:|---|
| `Cargo.lock` | 50,695 | `31aec6efdf14b4aa1205082e560cb30e71b5242848ca5192bb495ac47cbfc286` |
| `fuzz/Cargo.lock` | 50,173 | `1b6372ad7b0aeeb30758c73e4a053b66e7ba3bb7d633f22643301cb7df16d9a3` |
| `deny.toml` | 303 | `be3a44ae7ba8be1804238592020094f8c49b5e9e9ed2fc0f625d6d72f5ab5d31` |

denyのgraph対象はaarch64-apple-darwin、x86_64-unknown-linux-musl、aarch64-unknown-linux-muslである。許諾の既存単位はworkspaceだけを対象とし、denyの許可一覧とcargo-aboutのacceptedの順序一致を確かめて `cargo deny check licenses` を実行する。fuzzの許諾まで実行したとはしない。fuzzを含む二lock別の照合はadvisories単位である。

## 二lockの勧告と前回との差

cargo-denyは0.20.2だった。二水準ともRustSec DBを更新し、今回のDB commitは `8b46c1ad6c00f8bf237b4b12a64652364eb3b2e8` だった。Cのreleaseでは `de4a3c7e9234de943aab02d2def9a317873c6dc4` であった。取得URL・時刻・対象別の生の終了状態は [changeのreport](change/advisories/report.json) と [releaseのreport](release/advisories/report.json) に残す。

| 対象 | 状態 | 件数 | 検出ID | cargo-denyの原終了 |
|---|---|---:|---|---:|
| workspace | ADVISORIES FOUND | 12 | RUSTSEC-2026-0422、0423、0424、0486、0566、0567、0568、0569、0570、0571、0572、0573 | 1 |
| fuzz | ADVISORIES FOUND | 11 | 上のうち0486を除く11件 | 1 |

0486はrustix 1.1.5、他11件はwasmtime 49.0.4に対する検出である。今回のDBではrustixは1.1.6以上、wasmtimeの該当系列はIDにより49.0.5または49.0.6以上等が修正版として報告される。各IDの元記事・版範囲・修正版と依存経路はreportの個別欄に保存した。lock内にあること、選択したgraphで有効であること、この製品の機能/APIからの到達性は区別する。今回、既知勧告のAPI到達性を新たに再現した結果ではない。

[comparison.json](comparison.json) はCの同じ水準とそれぞれ比較し、新規ID0・削除ID0、同じIDの勧告記録にも変更0を確認した。入力とDB・実行日時は今回のC1の値であり、Cの実行結果を候補名だけ替えていない。[prior-C-records.json](prior-C-records.json) は、Cの過去の記録5件がC1にも元のbytes/SHAで追跡されていることを示す。過去の候補と結論を改稿していない。

表示単位の終了0は、勧告が見つかった結果を表示して完走したことを表す。原cargo-denyの終了1を隠さず、照合不能や入力・設定の誤りとも混同しない。今回は二対象とも照合できており、取得不能・lock更新要求はなかった。

## 四ツールの資料と実版

公式資料の採取は2026-12-02 00:30:28〜00:30:40 UTC（09:30 JST）に、同じC1を指定して行った。16資料すべてHTTP200で保存できた。[採取したURL・時刻・元bytes/SHA](tool-sources.json)、[採取器](scripts/fetch_tool_sources.py)を参照する。採取成功は本文の全範囲を評価した印ではない。大きいHTML/API原文は公開資料へ複写せず、公式URLと保存原文のbytes/SHAを残す。

| ツール | 手元の実版 | 今回の評価と限界 |
|---|---|---|
| Rust | 1.98.1、`48a229ceaefd4985c50990b14116b6d856af0985`、aarch64-apple-darwin | 公開一覧6件と最新の個別GHSAを再読。Cygwinのパス処理のGHSA-rv9c-3mvf-cw9hは1.87.0以上1.89.0未満が対象、1.89.0で修正。実版は範囲外 |
| Cargo | 1.98.1、`797e8a9bca276c1c9f9f738d2a20f484fa4eea9d` | 公開一覧7件、GHSA-p688-r7jv-fm6f／GHSA-jq42-7mfv-hm57を再読。上流crate版0.97.0未満とCLI版を直接数値比較せず、公式本文がRust 1.96.0同梱Cargoで修正とすることから1.98.1を修正後と扱う |
| Lean | 4.34.1、`5045d0056413266e57c625dcd7c365b10e377c52` | 既知2CVEは公表された版範囲外。runtimeの3修正のbackportを公式記録で確認。#16279のmerge非包含と未判定の範囲は下記 |
| elan | 4.2.4、`227caca13` | 保存済み公式APIのv4.2.4 commit `227caca133724d5516bee25c2aeb3e609478f2d8` と対応。#211を含まない。既存Leanの版表示と新規アーカイブ展開を区別 |

Rust/Cargoの個別根拠は [Rust GHSA](https://github.com/rust-lang/rust/security/advisories/GHSA-rv9c-3mvf-cw9h)、[Cargoの資格情報](https://github.com/rust-lang/cargo/security/advisories/GHSA-p688-r7jv-fm6f)、[Cargoのキャッシュ](https://github.com/rust-lang/cargo/security/advisories/GHSA-jq42-7mfv-hm57)である。Rustの告知一覧も取得したが、全告知の個別本文や全修正を今回評価したとはしない。Cの記録にあった一覧件数・最新IDとの差はなかった。

LeanのCVE-2026-72844は、公式CVE JSONが4.32.2未満と4.33.0-rc1を影響ありとする。CVE-2026-72711は4.32.2未満を影響ありとする。4.34.1はこれらの公表範囲外である。前者の[公式CVE記録](https://raw.githubusercontent.com/CVEProject/cvelistV5/main/cves/2026/72xxx/CVE-2026-72844.json)と[修正](https://github.com/leanprover/lean4/commit/a39eab69e1eee9ad38f4efe507907b1026a77808)、後者の[公式CVE記録](https://raw.githubusercontent.com/CVEProject/cvelistV5/main/cves/2026/72xxx/CVE-2026-72711.json)と[修正PR](https://github.com/leanprover/lean4/pull/14498)を再取得した。修正commitの祖先判定や再現を今回実行したわけではない。

[4.35.0の公式リリースノート](https://lean-lang.org/doc/reference/latest/releases/v4.35.0/)は、runtimeの#15241・#15289・#15288を4.34.1にもbackportしたと明記する。これは極端に大きな入力やスレッド間の共有オブジェクトの修正についての範囲であり、Lean全体の未修正問題がないことを示すものではない。

## 取得済み上流11原文の引用と未判定

取得済みの上流11原文は、取得indexと全bytes/SHAが一致し、手元の実版のcommitへ対応することを再確認した。[upstream-provenance.json](upstream-provenance.json) にURL、取得時刻、元指紋、commit/比較の値を残す。C1向けの事前評価を引用するが、過去の採取時刻を今回の新規取得時刻へ替えない。

elanの[#211](https://github.com/leanprover/elan/pull/211)は、toolchainアーカイブの展開先外を指すエントリを拒否する修正で、mergeは `2e072ce88a787017a6d7de7568d64859c1150e00` である。公式比較では4.2.4はその祖先にあり修正を含まず、4.3.0/4.4.0はmergeを含む。4.2.4→4.5.0のAPIは全14 commitと21ファイルを列挙した。これは全変更・全依存の安全性評価ではない。[公式の版比較](https://github.com/leanprover/elan/compare/v4.2.4...v4.5.0)

今回確認した実4.2.4はこの修正を含まない。一方、この手元照合では導入済みLeanの版表示だけを行い、新規toolchainの取得・展開を起動していない。過去の展開が安全だったこと、今後の新規展開で影響しないことは判定していない。GitHub APIの4タグに対するcommit verificationはすべて`unsigned`であり、commit署名やタグ署名を検証済みと記さない。URL・取得原文の指紋とcommitを根拠としている。

Leanの[#16279](https://github.com/leanprover/lean4/pull/16279)のmerge `de275a3c8c923c2cc6dfa6d53205d8c91f5911c1` と固定4.34.1の公式比較はdiverged、ahead902/behind26である。このmergeは固定版の祖先ではない。ただし、同等のbackportの有無、固定版での再現、この形式化での到達性、現在の証明結果への影響は判定できない。APIはper_page=1、files300件という範囲であり、902 commit全体を読んだとはしない。[公式比較](https://github.com/leanprover/lean4/compare/v4.34.1...de275a3c8c923c2cc6dfa6d53205d8c91f5911c1)

Lean/elanのGitHub公開勧告一覧には公開勧告がなかったが、#16279/#211をその一覧の0件に吸収しない。新しいCVEやRustSec IDとも認定せず、上流ツールの修正と未評価範囲として別に引き継ぐ。別機のC1のRust/Cargo/Lean/elan実版は、同じ候補のfarm build/配布setupの記録を受けて別に結ぶ。以前のCのLinux/M1の値をC1の値にしない。

## 記録と引継ぎ

[security-advisories.md](../../../security-advisories.md)にある、既知の依存勧告をこの版では更新せず次の改造の最初の判断へ渡す2026-11-30の設計者判断を保つ。#16279の対応要否は未判断であり、elanの新規展開の利用範囲等も引継ぎ対象である。この記録から依存やツールを更新せず、新しい候補停止条件やignoreも加えない。

残る未照合は、別機C1の実版への結び付け、elan自身のRust依存と全変更の勧告との対応、fuzz/Miriのnightly、Rust/Cargoの残る個別勧告本文とRust告知の全個別本文、Lean #16279の同等修正と利用経路等である。本文を取得できたこと、表示単位の完走、四ツールの範囲付き評価、候補の最終受け入れを別々に扱う。

正規化は実機のrepo/home/DB/一時領域のパスだけに限る。生出力・入力・有効設定の元SHAは保持し、公開したテキストのbytes/SHAは別に計算した。[normalization.json](normalization.json) を参照する。候補Cの以前の記録と今回のC1の記録は上書きしていない。
