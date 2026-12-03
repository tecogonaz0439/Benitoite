# 候補 C の全 CLI 固定票の読解

2026-12-02。候補 C `5beeec48237a76ea28af6f566c295c8745fdfbb5`、木 `bad2d429426c76af67f4235f1d95b2afaded61d4` に対する固定票 137 節・821 表行を読み、採取した 568 実行と照合した。**固定票本文への実差は三行であり、候補の受け入れは保留である。** 採取完了、読解完了、期待一致、設計者の受け入れを区別する。

| 区分 | 行数 | 扱い |
|---|---:|---|
| 実行 | 568 | 確認した固定期待に一致 565、未処置の実差 3 |
| 明示参照 | 234 | 到達先を照合し、同じ観測を引用。新しい実行に数えない |
| 根拠の説明 | 7 | 形式比較・文書・判断・保証範囲の別根拠へ帰属 |
| 節全体への参照 | 7 | 参照先の全行・本文の所見を引く |
| CLI 対象外 | 4 | 所要・配分・除外構成の未確認。成功に数えない |
| 報告の追加照合 | 1 | O092 の四つの既存報告から確認。新しい実行に数えない |
| 合計 | 821 | 全 137 節の行 ID に欠落・余分・重複なし |

起点は[三差と処置](findings.md)、[全節の索引](section-index.md)、[集計](data/summary.json)である。固定票の文書 SHA-256 は `198592c711f5b1a7481a824ac51e8e826f5ec199a76287b5750bb5bdaed98953`、凍結した expected.json は `caf335eb96b5a5bd25f24fd4337b7e65fd3e8980603c2ab99268170a1b3856b7`、observations.jsonl は `d3ba87fa8b7ab9ae9958ab1a330e0a86fd1a5c01b8a7b2958e8dadc47566839f` である。

## 確かめた範囲

最初の読解は O082〜O120 と DET-R の 62 節・379 行、次の読解は残る 75 節・442 行で行い、この記録で統合した。比較器を import せず、固定票本文、候補 C の Git blob、保存した実出力と前後のファイルを読んだ。821 行の論理行全文の SHA と固定票の原文への所属、718 入力・根拠ファイルの候補 blob への SHA を独立に照合した。機械的に抽出した assertions は 1,319 条件、原入力・環境・型注釈・効果・報告・上限・状態・HTTP・移行の追加照合は 7,180 条件である。これらを実行件数へ足さない。

全観測で、同じ実体の記録 SHA `dddb9b1c2109023051202669f5b7c0a6fd0e36c12163c941023b98d937821e46` を使っている。版 0.0.14、release、既定機能 gc-mark-sweep、target `x86_64-unknown-linux-gnu` である。構成の根拠は[配布・ビルドの記録](../results.md)へ結ぶ。producer の dirty=null は notCollected であり、これだけで清浄な作業木とは推定しない。

568 行の stdout/stderr、各 result.json、前後に保存した本文、実 argv の hex、cwd・HOME・指定された環境差分を照合した。0xff 引数を文字列へ置換していない。シェバンはスクリプトを直接起動し、PATH は固定 binary の親だけであった。共有状態の指定がある行は各時点の before/after を使った。全 PID 568、captured 568、timeout・blocked・capture_error は各 0 である。終了は 0 が 299、2 が 245、1 が 24 である。期待する拒否と Result.Error も含むため、終了 0 の件数を合格件数とはしない。

型は原入力の引数・結果・束縛と消費側の注釈の型検査で照合した。報告にない内部の推論型を作っていない。とくに O070 の mkSink の内部 T の選択は直接の観測ではなく、固定した反変の Sink と型推論の規則への対応付けである。準備や使用法で止まる行は、本体の型・効果・上限を確定済みとしない。

上限は入口・依存・関数の値と出どころを分け、O150 の unmarked も試行の実効上限から読んだ。O152 の葉分類・合計・最大は原本の不等式を使い、根拠のない操作回数の定数を新設していない。O161 の representation と stepsExceeded、詳細欄の不存在と試行の outcome を区別した。O158 は proof-steps の 1 と 400000 の間で固定予算が変わらないことを、採否・全診断・区間解析の欄で照合した。

O096 の HTTP は受信原バイトの経路・クエリ・重複ヘッダ・本文、元の口への接続一件、decoy 接続 0、一応答を確かめた。実行前報告の時点は子の生存を記録した受信イベントを使い、ストリームの保存順からは推定しない。O095/O109 は配置した二ファイルから内容ハッシュを再計算し、編集と非書換え、main の不在・保持、権限、巻戻しを別々に読んだ。rollback-existing の内容は戻るが mtime は変わり、全メタデータ不変とはしていない。

## 台帳

| ファイル | 内容 |
|---|---|
| [rows.json](data/rows.json) | 全 821 行の固定文、行 SHA、観測 SHA、基本条件、読解処置 |
| [sections.json](data/sections.json) | 全 137 節の本文 SHA、行 ID、直接の差と引用先の差 |
| [references.json](data/references.json) | 全 234 明示参照の連鎖、到達先と差の波及 |
| [non-cli.json](data/non-cli.json) | 実行・明示参照以外の 19 行の役割と帰属 |
| [annotations.json](data/annotations.json) | 配置した原入力の宣言・消費側の注釈と指紋 |
| [extra-checks.json](data/extra-checks.json)・[remaining-checks.json](data/remaining-checks.json) | 追加 7,180 条件の根拠と結果 |
| [ledger-verification.json](data/ledger-verification.json) | 718 入力・根拠の候補 C の Git blob への照合 |
| [historical-references.json](data/historical-references.json) | 歴史的なリンク 77 出現の指紋と役割 |
| [differences.json](data/differences.json) | 未処置三差の入力指紋と必要な診断抜粋 |
| [derivation-errors.json](data/derivation-errors.json) | 比較器の機械的抽出・構造走査の誤り 23 行の読解 |
| [inputs.json](data/inputs.json) | 原資料の生バイト数・原 SHA、比較器修正と採取再読の出典 |
| [followup-summary.json](data/followup-summary.json) | 正式な保存原本の再照合と、元の568件に足さない追加診断 |

rows.json の differences は凍結した機械 assertions との差を保つ。本文の採否には literal_disposition を使い、機械期待の抽出誤りを製品の差へ数えない。元の期待と実出力を上書きする処置ではない。

## 読み直しと自己検査

保存済みの原採取を読む手順は[再読の手順](reproduce.md)に示した。候補 CLI を再実行する手順ではない。この整理で製品・Cargo・Lean・SSH を呼んでいない。再読用の台本は新規出力先を要求し、期待と採取物へ書かない。

[自己検査](data/selftest.json)は台帳 821 行・137 節と参照連鎖、三差の保持、非 CLI の分母を確かめる。さらに正例五つと負例十三を用い、行の欠落・重複、候補の変更、未処置での accepted=true、差の成功への変更、参照の破損・循環、非 CLI の欠落、偽になった条件、指紋破損、本文で禁止した診断の追加などを拒否する。比較器修正そのものの正負対照とは分ける。

## 限界と受け入れ

三差は未処置であり、accepted=false を保つ。234 明示参照のうち、三差を直接引くのは O107/O101/unobserved-settings、O111 の同参照、DET-R22/O097/detail の三行である。節全体への参照では O112 も O101 の未処置の差を引く。

19 非実行行は、CLI だけで満たしたことにしない。形式比較・除外件数・独立交換は .09、用語・訳・生成物は .04、棚卸しは .02、時間と配分は所要・実績台帳、採択は設計者の決定へ帰属する。DET-L28 の除外構成がない対照は未確認であり、O081 の32ビット未閉鎖の扱いとともに成功へ数えない。O156 の σ は静的な上限の意味であり、実行時の隔離や情報フロー制御の保証ではない。

大きな生報告と前後のスナップショットは重ねて同梱せず、原 SHA・バイト数と必要な抜粋を保管した。原採取は 4,523 ファイル、28,216,983 bytes である。この公開台帳だけでは全生バイトを復元できない。入力を別に与えた再読は可能だが、ハッシュだけで原本の取得可能性を保証しない。実 binary 本体も回収対象外であり、手元で再ハッシュしたとは扱わない。集約後に commit が変わる場合の build/producer の再照合は、この C の観測の成功で代用しない。
