# V10.08 の候補実体・同梱物・ソース導入の照合

対象は公開候補 C `5beeec48237a76ea28af6f566c295c8745fdfbb5`、木 `bad2d429426c76af67f4235f1d95b2afaded61d4` である。2026-12-01、別機 Linux x86_64 で、通常の最適化 CLI と新規 prefix へソースから導入した CLI の双方を観測した。版、同梱 Skill の全 74 件、Skill のプロジェクトへの導入は静的期待と一致し、最適化したビルドでの深い入力の試験（release_stack）は成功ちょうど 10 件であった。

2026-12-02、同じ最適化 CLI を使って固定票の 568 行を実行した。再固定を承認された 3 行の診断 5 出現は一致した。別の 3 行で期待と違ったため、候補 C の V10.08 は不合格とした。設計者は 3 件を修正し、新候補で検査することを承認した。[CLI の実測と原因](../cli-results.md)

## 候補と実際の実行

[実行摘要](evidence/distribution/summary.json)、[独立照合の集計](independent-check.json)、[証拠の索引](evidence-index.json)に入力・コマンド・終了・出力の指紋を残した。実行台本は [release-run.sh](scripts/release-run.sh)、[manual-run.sh](scripts/manual-run.sh)、[配布確認の driver.py](evidence/distribution/driver.py) である。候補は detached HEAD で用意し、実行前後の未コミット・未追跡は各 0 件であった。版 JSON の dirty は `null`、出どころは `notCollected` であり、版 JSON が清浄さを収集したとは扱わない。実際の作業木の状態は別のコマンド記録で確認した。

| 対象 | 実際の内容 | 結果・根拠 |
|---|---|---|
| 通常 CLI のビルド | `cargo build --release --locked -p benitoite` | release profile、optimized。[ビルド出力](evidence/build.log) |
| 最適化した深い入力の試験 | `scripts/check.sh --level release --base 80e8127a4f7edff946529153b2002666cc35edc1 --only release_stack`。内部は `cargo test --release -p benitoite --lib -- pipeline::tests::stages_fit_the_measured_stack_ --include-ignored` | 成功 10、失敗 0、ignored 0、filtered 2,239。試験本体 81.26 秒、コンパイルを含む単位 246 秒。[実出力](evidence/release_stack.log) |
| ソースからの導入 | `cargo install --locked --path crates/benitoite --root <out>/source-prefix` | 新規 prefix、終了 0、release profile、optimized。[command 158](evidence/distribution/commands/0158/command.json)、[導入出力](evidence/distribution/commands/0158/stderr.redacted.txt) |
| 配布確認の全体 | 312 コマンド。製品 CLI は 153×2、Git 4、Cargo 2 | 終了はすべて 0。台本の個別 check 299/299 成功、実行時間は約 4 秒。[状態](evidence/distribution.status) |

通常 CLI とソース導入のいずれも、既定機能を有効にしたビルドである。実行台本には `--no-default-features` と追加の `--features` がなく、候補 manifest の既定は `gc-mark-sweep` である。版 JSON は Cargo の feature と profile を公開していないため、この判断は manifest・実行引数・ビルド出力の対応による。`CARGO_INCREMENTAL=0`、`GIT_OPTIONAL_LOCKS=0` を使い、ソース導入の `CARGO_TARGET_DIR` は候補の target に指定した。`BENITOITE_BUILD_COMMIT`・`BENITOITE_BUILD_DIRTY` による版の上書きは外した。

新規なのは導入先 prefix であり、Cargo のビルドキャッシュではない。ソース導入は通常ビルドの target を再利用し、Cargo の記録では 1.37 秒で完了した。同一状態を独立して二度コンパイルした再現性の試験ではない。通常 CLI は導入の前に別のパスへコピーし、保存した SHA と一致させている。

| 観測した実体 | バイト数 | SHA-256 |
|---|---:|---|
| 通常の最適化 CLI | 46,100,736 | `dddb9b1c2109023051202669f5b7c0a6fd0e36c12163c941023b98d937821e46` |
| `cargo install` 後の CLI | 46,100,736 | `dddb9b1c2109023051202669f5b7c0a6fd0e36c12163c941023b98d937821e46` |

二実体の SHA は一致し、問い合わせ中に変化しなかった。生のハッシュ記録は [binary.sha256](evidence/binary.sha256) にある。実行ファイル自体は公開用の証拠に含めない。

## 版・形式番号・producer

両実体の `--version` は `benitoite 0.0.14` と `Unicode 17.0.0` の 2 行で一致した。`--version=json` は製品名 benitoite、版 0.0.14、Unicode と表示幅の Unicode がともに 17.0.0、commit が C、target が `x86_64-unknown-linux-gnu` で一致した。言語版 0.0.14 と JSON の形式番号は別の値として扱う。

| 形式 | 受け付ける版 |
|---|---|
| version | 1 |
| diagnostics | 1 |
| checkReport | 1 |
| testCheckReport | 1, 2 |
| testResults | 1, 2 |
| effectLimit | 1 |
| loaderEnvironment | 1 |
| skillList | 1 |
| skillDocument | 1 |

九つの形式は両実体で一致した。これは形式の版の広告を照合した結果であり、九形式のすべての振る舞いを試験したという意味ではない。期待の定義は候補の [cli/mod.rs](../../../../../crates/benitoite/src/cli/mod.rs) の `--version` の分岐、実出力は通常の [command 4](evidence/distribution/commands/0004/stdout.raw) とソース導入後の [command 159](evidence/distribution/commands/0159/stdout.raw) にある。

全 Skill JSON の producer は、同じ実体が返した版 JSON の name/version/build と完全一致した。commit の出どころは `git`、dirty の出どころは `notCollected` で、両実体間の差はなかった。loaderEnvironment の版・値も両実体で一致した。

## Skill の表示と導入

[静的 inventory](static/skill-inventory.json) は候補の `bundle.rs` とソースから実行前に作ったものであり、実出力から期待を作り直していない。同梱は Skill 配下の 72 ファイルと root の二つの許諾文、計 74 件である。日本語訳は含まれない。通常一覧・JSON 一覧は論理名の集合と辞書順に一致した。

各実体について 74 件すべての `skill show <論理名>` と `skill show --format=json <論理名>` を照合した。通常出力は UTF-8 の全バイト、JSON は schemaVersion/kind、producer、name、byteLength、SHA-256、text の UTF-8 全バイトが一致した。独立照合は二実体で 296 回である。`SKILL.md` は `{{benitoite-version}}` を 0.0.14 へ置換し、44,472→44,457 bytes、表示後の SHA-256 は `b73619ca72bb3b05c968562a86709d83dfef3860b88fce99917b76dfa81dec87` で一致した。それ以外も inventory の文書別の長さ・ハッシュに一致した。

両実体それぞれについて空の一時プロジェクトで `skill install --project --agent codex` を実行した。台本は `.agents/skills/benitoite` を再帰的に走査し、symlink と Skill 外の余分なファイルを拒否したうえで、全 74 件の本文を静的期待に照合した。導入時の走査で得た 74 行の byteLength/SHA-256 は、今回の独立照合でも inventory と表示した本文に一致した。導入先のディレクトリ自体のコピーは回収していないため、これは導入時の台本の走査記録を根拠とする。実機のファイルを取りまとめ時に再走査したとは主張しない。

74 件の各コマンドは summary の label と ID から追える。導入の生出力は [通常実体 command 156](evidence/distribution/commands/0156/stdout.redacted.txt) と [ソース導入後 command 311](evidence/distribution/commands/0311/stdout.redacted.txt) に残した。

## 文書・生成物・勧告との対応

[手動の静的照合](static/results.md) は、製品版、二 lock、ソースだけの配布、許諾、移行案内、翻訳の対応を扱う。[入力の指紋](static/static-evidence.json)と今回の manifest・lock・inventory は一致した。文書例と生成器の実行結果は [V10 の結果](../results.md) の .04/.07 と候補への対応を参照する。本記録で生成器を再実行してはいない。

勧告は [release の依存照合](../../advisories/v10/release/report.json)、[四ツールの照合](../../advisories/v10/toolchain-release.md)、[判断の記録](../../security-advisories.md)に結ぶ。workspace 12 件・fuzz 11 件の既知の検出を、配布確認の成功で消したり検出 0 と扱ったりしない。実機で記録したツールは Rust/Cargo 1.98.1、Lean 4.34.1、elan 4.4.0 である。手元の elan 4.2.4 と区別する。

導入文書の source-only の削除手順の指摘は、0.0.13 にも存在する既存の不整合であり、この候補から生じた差ではない。ソース導入の試験と文書の指摘を区別する。今回のソース導入では、元の lock が変化せず、終了後も候補の作業木は清浄であった。タグ後の tar.gz/zip、実行ファイルの公開、crates.io への登録は本記録の対象ではない。

## 証拠の扱いと未完了範囲

[証拠索引](evidence-index.json)は回収した各ファイルの原バイト数・原 SHA-256 と公開用のパス・バイト数・SHA-256 を分けて保存する。機微情報を含まない生ストリームは無変更で置き、実機のパスや自宅の識別を含む原バイトは公開せず、正規化版へ置き換えた。変更した `.raw` は `.redacted.txt` とし、原 SHA と正規化後の SHA を混同しない。summary 内の raw のパスに対応する公開ファイルは証拠索引で引ける。公開済み許諾文の著作権表示は、本文の一致を保つため維持した。

独立照合では、312 コマンドの stdout/stderr 計 624 ストリームの原 SHA と長さ、個別 command.json と summary の一致を再検証した。二実体の実バイナリは回収しておらず、SHA は実行台本が観測した値と通常ビルドのハッシュ記録を対応させた。実機の最大常駐量は未取得である。今回の整理では製品 CLI、Cargo、Lean、検査、SSH を実行していない。

312 回の各コマンドの記録と標準ストリーム 1,557 ファイルは [commands.tar.gz](evidence/distribution/commands.tar.gz) にまとめた。展開時の名前は索引の `published` と同じである。本文から直接引いたファイルは個別にも読める。すべての格納物を展開して公開用の長さと SHA-256 を照合した。

この結果は候補 C の配布確認に対するものである。C の CLI の判定と新候補への処置は [CLI の実測](../cli-results.md) に記す。

## 修正後の候補 C1 と O102 の事前確認

C1 の O097 回帰テストは、旧候補で失敗し、修正後の同じテストで成功した。C1 の作業末の検査では見出し参照 9 件が失敗し、候補 C の性能調査が保存した旧ソースの引用が原因だった。元のバイト列と SHA-256 を保存できる gzip 形式に改め、C1 にこの記録形式の変更だけを加えた別機で見出し参照 6,085 件がすべて一致した。[修正前後の結果と原因](c1-ticket/regression.md)

C1 の手元の許諾・勧告照合と、開始版に対する short の全 94 ケースを別に記録した。設計者は O102 の文書の改名と参照の修正を今回行うことを決めた。次の候補に向けて、設計書・実装・固定票の原本を照合した。[C1 の許諾・勧告](c1-local.md)・[C1 の short](c1-short.md)・[O102 の原本と修正](c2-evidence/o102.md)・[CLI が実行しない根拠](c2-evidence/non-cli.md)

## 候補 C2 の静的照合

C2 `402196448c447c2a952fa4c4cf8ba919f45cec18` の manifest、二つの lock、既定機能、0.0.14 の互換表、CHANGELOG、日英の導入・移行の案内を読んだ。候補 C の静的照合に使った 19 ファイルを両候補で読み直し、英語と日本語の言語リファレンスの変更を確認した。同梱 Skill と許諾文の全 74 件について、原文と版置換後の本文が候補 C の独立期待に一致した。ソースからの既定の導入先と削除例のパスのずれは `v0.0.13` にもあり、V10.10 へ引き継ぐ。[入力の指紋と読解](c2-static/README.md)

手元での許諾確認と、改造・公開の両水準の依存勧告照合を C2 の追跡木で実行した。workspace 12 件・fuzz 11 件の検出内容は C1 と一致した。[初回に fuzz が未照合となった原因、再照合と四ツールの範囲](c2-local.md)

## 候補 C2 の公開用ビルドとソースからの導入

mpgz690edgew の清浄な C2 作業木で、開始版 B0 を基準に `scripts/check.sh --level release --base 80e8127a4f7edff946529153b2002666cc35edc1 --only release_stack` の dry-run と本実行を行った。最適化ビルドで深い入力を処理するテストはちょうど 10 件が成功した。本実行は 248.056 秒だった。続く `cargo build --release --locked -p benitoite` は 65.192 秒で終了した。対象は `x86_64-unknown-linux-gnu`、既定の GC は `gc-mark-sweep` だった。

通常の最適化ビルドと、同じソースを別の接頭ディレクトリにインストールした実行ファイルを回収した。両方とも 46,099,888 バイト、SHA-256 は `b006ed3108c0e6ab527fe2ffbabb2cabfae438f5bbf45645dd4eb691c08182ac` だった。配布の実行記録は 312 コマンド・299 項目。うち 296 項目は 74 個の同梱ファイルを二つの実行ファイルで表示して照合した結果である。配布の前後で候補の commit と木が一致し、作業木は清浄だった。

### C2 の配布証拠と全 CLI の正式結果

採用した [C2 の配布記録](c2-distribution/results.md)は、親 10 コマンドの 20 ストリーム、配布子 312 コマンドの 624 ストリーム、299 判定、通常実体とソース導入実体それぞれの 74 文書を含む。二実体そのものを回収して個別に再ハッシュし、双方の Skill 導入木も全 74 ファイルの生バイトへ照合した。CLI の版 JSON の dirty は `null`、出どころは `notCollected` であり、実行前後の Git 清浄状態の観測と分ける。[公開用ビルドの摘要](c2-distribution/evidence/release/summary.redacted.json)・[配布の独立再読](c2-distribution/distribution-check.json)

配布の公開コピー 6,310 ファイルは [証拠の束](c2-distribution/evidence.tar.gz)に相対名・容量・SHA を保って保存した。本文から引く摘要等は個別にも読める。大きな生観測と三つの実行可能物の計 4 件は原容量/SHAだけを保存し、[原本と公開版の索引](c2-distribution/evidence-index.json.gz)で区別した。[束と索引の指紋](c2-distribution/archive-info.json)・[再照合台本](c2-distribution/verify_archive.py)

同じ通常実体で採取した CLI 568 行は、四担当による全 137 節 821 行の独立読解と、追加条件 2,178 件の一致、重点再読を経て、採取元の正式比較が終了 0 となった。正式結果は受理 814、V10.09 への引渡し 3、対象外 4、機械的不一致 0 で、`accepted:true`、`cli_complete:true` である。[CLI の正式 report](c2-cli/report.normalized.json.gz)・[結合読解票](c2-cli/reviews.normalized.json.gz)・[全節の本文読解](c2-cli/sections137.json)・[各行の観測と照合](../cli-results.md#c2-の全行の正式照合と独立読解)

対象 568 起動と技術的な版照会 1 起動は分けて記録した。実入力 513 ファイルと根拠を含む 718 書類、事前の 56 対照、採取 manifest の実体指紋、全 stdout/stderr と入力の前後状態が [CLI の公開記録](c2-cli/results.md)へ結び付く。原 SHA と公開 view の SHA を混同せず、固定キット 22 ファイルは元の全バイトを一束に保存した。[主資料の原・公開・展開後指紋](c2-cli/public-artifact-provenance.json)・[固定キット](c2-cli/scripts/fixed-kit.tar.gz)

2026-12-02 の [C2 の .08 完了票](c2-stage08-receipt.json)は原バイトのまま保存した。受理範囲は C2 の V10.08 の実 CLI・配布・勧告の照合であり、V10 全体の受け入れを評価していない。引渡しは O084、O086、O157 の「根拠の区分」の 3 行で、V10.09 の最終全比較に属する証拠を CLI の成功で代用しない。先行 C の不合格・原票・観測と、C1 の確認は各候補の履歴として保つ。[証拠の独立レビュー](../../reviews/RV-V10.08-C2-evidence.md)

## 候補 C3 の配布と CLI の確定結果

2026-12-02、中央機で候補 `b34f502269fa717c98150c05cc792f2a10e42012` を検査した。V10.06 で同じ候補からビルドした通常の最適化 CLI を採用し、別の新しいディレクトリにソースからもインストールした。最適化ビルドで深い入力を処理するテストは10件とも成功した。配布では312コマンドとその標準出力・標準エラー624件を記録した。74個の同梱文書をそれぞれの実行ファイルで照合し、配布の299項目が全て一致した。[配布の結果](c3-distribution/results.md)・[実行ファイルと同梱物の照合](c3-distribution/distribution-check.json)

| 実行ファイル | バイト数 | SHA-256 |
|---|---:|---|
| V10.06 でビルドした通常の CLI | 46,100,040 | `bbbea4c805620d3dfde26ff4e5b4cc18378c6592f8a214750c6c93f9b4668dc8` |
| V10.08 でソースからインストールした CLI | 46,100,448 | `7329dbde4ec9caa50577fb37e7d359e3c5560a5abd5e9a3d6a5f0758db11a178` |

CLI は実行前に513ファイルを含む718件の入力と期待を固定した。事前対照56件では正例11件を受理し、作為的に期待を崩した45件を拒否した。通常の CLI で568行を実行し、別に版を1回照会した。568行の終了コードは0が301件、1が23件、2が244件で、全て固定した期待と一致した。技術的な版照会と配布の操作はこの568行に含めない。[入力・観測・判定の索引](c3-cli/results.md)

4担当が137節の本文と821行の期待を確認した。追加条件は46箇所を2,178件に展開し、全件が一致した。さらに21箇所を既存の照合処理と対応付け、2箇所を元資料で確認した。中央機の正式比較は終了0、機械的不一致0件だった。814行を受理し、3行をV10.09に引き渡した。4行は固定した対象外である。初回の結合後、13行の説明で `runPreflight` の出力に `status` 欄がないことを明記した。同じ観測原本を用いて確定票を比較し、全821行の判定が初回と一致することを確認した。[確定結果](c3-cli/report.normalized.json.gz)・[137節の読解](c3-cli/sections137.json)・[V10.09に渡した完了票](c3-stage08-receipt.json)

許諾と勧告は、同日にC2で実行した改造全体・公開候補の両水準の記録を引用した。二つのlock、検査設定、固定したツール、勧告データベースの同一性と、引用に含めた範囲を記録した。[C3で照合した入力と引用元](c3-cited-local/results.md)
