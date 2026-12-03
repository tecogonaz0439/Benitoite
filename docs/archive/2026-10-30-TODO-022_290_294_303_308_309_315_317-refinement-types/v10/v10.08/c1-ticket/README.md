# C1 の CLI 固定票の事前点検

2026-12-02。設計者が候補 C で確認した三件の修正と新候補への移行を承認した後の、票と入力の事前固定である。候補 C の保存票・期待 JSON・観測・再照合集計は保持する。C1 の実行による受け入れは未実施である。

基準は、候補 C の実行前に独立な根拠から承認した指紋十五件と診断三行の補足を反映した公開票である。[準備記録](evidence/preparation.json)に基準・提案の SHA-256 とバイト数を記す。[票の差分](evidence/document.patch)と[入力の差分](evidence/fixture.patch)を同時に読む。

| 対象 | 事前に固定した変更 | 独立な根拠 | 実行による確認 |
|---|---|---|---|
| O101/unobserved-settings | E0933 の主位置を依存名 `Words` の [38,43)、[155,160) とする。終了 2、status checkError、doc 版 2、両例 complete false などは維持する | 元実装 `0ac1c56ef22322247df43aeaf00c14ada1debcce` の `block.name.span`、固定入力の UTF-8 バイト位置、元テスト | C1 で固定した `test --doc --check --report=json .` を実行するまで保留 |
| DET-L14/refinement-syntax-s8-range-parameter-accepted | CLI 専用コピーに Scope と IO.File の import を各一つ加える。固定した `check --report=json refinement-syntax-s8-range-parameter-accepted.bnt` で診断 0・終了 0 を要求する | 型名 `Scope.PathIn` と `File.readTextIn` の明示的な名前解決、元の range 宣言と関数本文、標準ライブラリの宣言 | C1 の同コマンドまで保留 |
| O097/detail | 入力・期待・argv を保つ | 元の固定票と CLI 入力。Rust の等値比較の修正・回帰テストは別の担当が行う | C1 の元の六条件と全 CLI 採取まで保留 |

O101 の元実装は、例の準備時に記録されていない依存設定を読もうとすると E0933 を作り、依存ブロックの名前の位置を主位置にする。[元実装の抜粋](evidence/original-load.rs.txt)は `0ac1c56ef22322247df43aeaf00c14ada1debcce` の同ファイルから切り出した。[元テストの抜粋](evidence/original-test_command.rs.txt)は同じコミットの `doc_inherits_only_settings_observed_by_the_project` であり、終了値・status・complete・E0933・ファイル・行と help を検査する。元テストはバイト範囲までは検査していない。元ファイル全体と抜粋の指紋は準備記録に記す。

固定した `Docs.bnt` の各 `//! dependency Words` 行から UTF-8 の位置を数えると、名前の範囲は [38,43) と [155,160) になる。従来の票が指定した [27,37) と [144,154) はキーワード `dependency` の範囲であった。この訂正は実行結果から期待を作り直したものではない。

DET-L14 の元ゴールデンは `fmt-check` 用であり、名前解決を目的とする入力ではない。元の 175 バイトの `.bnt` と `.mode`、`.exit` は保持する。CLI 専用コピーの 218 バイトに二つの import を加えた提案は 288 バイトである。import を取り除けば、元の CLI コピーと全バイトが一致する。`readInput[range R: path]`、`Scope.PathIn[R]`、`File.Read[R]`、関数本文と純粋な Unit の main は保つ。名前解決の根拠は `crates/benitoite/src/prelude/stdlib/Scope.bnt` と `crates/benitoite/src/prelude/stdlib/IO/File.bnt` の宣言である。

## C1 台帳を完成させる手順

現在の [718 件の台帳](../../cli-inputs/sha256.tsv)は、基準台帳のパス集合・順序を保ち、既知の DET-L14 入力一件だけを更新した予備版である。Rust 実装と回帰テストを取り込む前の版なので、このまま最終採取に使わない。[基準台帳](evidence/base-ledger.tsv)は上書きしない。

Rust の変更を取り込んだ後、取りまとめ担当は候補 C と C1 の全変更パスを確認する。その集合と基準台帳の 718 パスの共通部分にあるファイルは、最終内容の SHA-256 とバイト数へ更新する。例えば `tests/scoped_calls/at.rs`、`tests/scoped_calls.rs`、`src/typeck/scoped_calls_tests.rs` は台帳にある。実装の変更先がこれらに限られるとは仮定しない。台帳外の Rust ファイルにも旧新指紋・差分・レビューを別の C1 根拠 manifest と外部 seal に記録する。

[complete-ledger.py](complete-ledger.py)は 718 実ファイルを読み、未使用の出力先へ差分を記録する。候補 CLI・ビルド・Git の変更は実行しない。最初は `--approved` を付けず、差分だけを出す。

```sh
python3 -B complete-ledger.py --repo '<C1 作業木>' --out '<未使用の差分出力>'
```

差分の各要素に、承認済みの修正とレビューに対応する `reason` を追記して JSON 配列として保存する。要素は `path`、`before: {sha256, bytes}`、`after: {sha256, bytes}`、`reason` を持つ。`--approved` を指定した呼び出しは、全変更のパス・旧新指紋・理由の一致を要求し、パスを足したり消したりせず台帳案を作る。

```sh
python3 -B complete-ledger.py --repo '<C1 作業木>' \
  --approved '<レビュー済みの変更配列.json>' --out '<未使用の台帳案出力>'
```

その台帳案を C1 に取り込んでから、C1 の最終 40 桁 ID と木を固定する。採取器・比較器の共通ゲートは、同じ C1 の HEAD・木・index・追跡木の清浄性、票と台帳の追跡 blob、718 実ファイル、513 実行原本、821 行・137 節・568 実行・234 明示参照を照合する。実行原本の変更は DET-L14 一件に限る。O097 と元の fmt-check fixture は同一バイトであることを確かめる。新しい根拠記録も C1 の追跡対象とし、その SHA を外部 seal に固定する。

最終 C1 の ID を記した共通ゲートの出力が揃うまで、準備記録の `candidateC1: null` と `provisional: true` を受け入れ済みへ読み替えない。候補 C の専用ゲートや保存された元票を C1 用に書き換えない。C1 で新たに固定・採取し、前後の票・台帳・期待・実行入力の SHA を別記する。

## 静的点検の結果

[selftest.py](selftest.py)は基準の 718 ファイルを一時領域へコピーし、準備道具の読取り・承認済みの台帳生成・元バイトの保持を検査する。既存の出力、変更の承認漏れ、偽の旧新指紋を拒否することも確認した。[結果](evidence/validation.json)は 729 項成功・失敗 0 である。製品 CLI は実行していない。

さらに、採取・比較の共通キットの文書抽出と行同一性の処理だけを呼び、[行の点検結果](evidence/row-identity.json)に 137 節・821 行・568 実行・234 明示参照の維持を記録した。表の論理的な差は O101/unobserved-settings の一行であり、O097/detail は不変である。表外の追記による行番号の移動は表の内容の変更と区別した。

```sh
python3 -B selftest.py --repo '<基準Cの原本を読める木>' --out '<未使用の点検結果.json>'
```

## 残る確認

| 手順 | 内容 | 時間 |
|---|---|---|
| 実装・回帰テストのレビュー | O097 修正の実装と検査結果、全変更パス・旧新指紋を確認する | 別担当の完了待ち、所要不明 |
| 最終候補の固定 | 予備台帳を完成し、清浄な最終 C1 の追跡 blob と外部 seal を照合する | 所要不明 |
| CLI 再採取と比較 | 同じ C1・票・入力・環境で 568 行を採取し、共通ゲートを通す | 実機の事前見積もりに従う |
| 読解と受け入れ | 821 行と波及する参照、CLI 外の帰属と未観測条件を独立に読む | 所要不明 |

この点検は静的な事前固定である。C1 の実行成功、全 CLI の受け入れ、V10.08 全体の完了を表さない。


## 実装前に取り込んだ二つの変更

初めの [予備台帳](evidence/preliminary-ledger.tsv) は DET-L14 の試験入力一件を更新した時点の写しである。次に公開本線で記録済みの設計者の判断と 2026-12-02 の三つの決定を改造 README の末尾に取り込んだ。元の 115,976 バイトはすべて同じで、固定票の O120・DET-L28の根拠とした従来の判断を含む。実行原本 513 件の変更は引き続き DET-L14 の一件である。

実装前の追跡台帳の SHA-256 は `4020239ac42d3dfac3db29c07a20666686e6e1ae679670ce41caaa35313402c2`。718 件を再照合し、この二つの [旧新指紋と理由](evidence/pre-implementation-changes.json) に一致した。O097 の処理系と回帰テストを取り込むときは、実際に変わった根拠を含めてもう一度台帳を確定する。予備台帳作成の自己検査は保存した予備台帳と照合する。

## O097 の取り込み時に固定した台帳

独立レビューを終えた処理系と回帰テストを取り込み、同じ 718 ファイルを再照合した。候補 C の台帳との差は、DET-L14 の CLI 入力、判断を記した改造 README、O097 の回帰テストを加えた `scoped_calls/at.rs` の 3 ファイルである。513 件の実行原本のうち更新したのは DET-L14 の 1 件である。O097 の入力と六つの条件は同じである。[差分の指紋と理由](evidence/implementation-changes.json)

完成した[台帳](../../cli-inputs/sha256.tsv)は 84,041 バイト、SHA-256 は `dddfd6ced20fb5b2c2931d71c7c07e13d5c41c19f4750013ce96215fd2d833ae` である。固定票は 361,331 バイト、SHA-256 は `a1a91e41234fe84d434aa4aae684a96eecb2f89946b802117e8b3d8210151fbf` である。最終候補からの CLI 採取では、この二つと候補のコミット・木・実行ファイルを照合する。[実装と台帳の指紋](evidence/implementation-source.json)・[独立レビューと修正前の再現](../../../reviews/RV-V10.08-o097.md)
