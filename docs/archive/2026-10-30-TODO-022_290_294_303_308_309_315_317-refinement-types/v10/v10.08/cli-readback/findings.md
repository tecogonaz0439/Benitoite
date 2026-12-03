# 三差と機械的抽出の処置

原観測 568 件を維持して全 137 節を読んだ。三差を除く 565 実行について、読解で確認した固定票の採否条件は一致した。比較器の failed 26 行をそのまま製品の失敗 26 件とせず、本文への実差 3 行と機械的な抽出・構造走査の誤り 23 行に分けた。期待を実出力に合わせて再固定していない。

## O097/detail

固定票は終了 0、stdout `dynamic-condition\n`、stderr は実行前報告一行を要求する。元の実観測は終了 1、stdout 空、stderr は正常な runPreflight の後に `unexpected details\n` が続く。入力は 2,287 bytes、SHA-256 `b2c3911d5a8b9529695476c7b013b6e5f64bd300cca9b49dbe8389b0bf7046ee` で、固定したコピーと一致する。環境・引数・配置に採取器の逸脱はなかった。

原入力は AtDetail を取り出した後、originalPattern、originalTarget、failure、patternBase、resolvedPatterns の長さ、resolvedTarget の種類の六条件を AND で確認する。`unexpected details` はその偽の腕であり、AtDetail を得られなかった `missing At detail` とは別である。元の観測だけではどの条件かを分離できない。

取りまとめが別に行った追加診断では、六条件のうち failure と patternBase の値の等号だけが偽になり、残る四条件と failure のパターン照合による表示は成功した。[追加診断の摘要](data/followup-summary.json)は各診断用入力の SHA を元の入力と区別する。これらを元の 568 件や成功件数へ足さず、固定期待へも採用しない。引数なし構成子のヒープ表現と即値の等号に関する原因調査は別の記録で行う。ここでは修正・再測定を済ませたとはしない。

この未処置の差は DET-R22 の明示参照にも波及する。

## O101/unobserved-settings

固定票は Docs.bnt の `dependency`、[27,37) と [144,154) を E0933 の主位置とする。実出力は `Words`、[38,43) と [155,160) を指す。保存した元入力でも期待の位置には dependency があり、UTF-8 やコメントからの位置の写しの長さの違いではない。

候補の modules/load.rs は E0933 を `diagnostic.primary(block.name.span)` で作るため、実出力と一致する。固定票が引く `doc_inherits_only_settings_observed_by_the_project` は code・file・line・helps を確かめるが、dependency キーワードのバイト範囲までは確かめていない。したがって、現段階で製品の新規退行とは断定しない。位置の仕様と原本の根拠を確認し、期待の再固定か実装の修正かを判断する必要がある。

終了 2、版 2、二つの例の complete=false と checkError、effects=null、上限欄の不存在、期待エラーの例も準備失敗のまま拒否することは一致する。この差は O107 と O111 の明示参照、O112 の節全体への参照に波及する。

## DET-L14/refinement-syntax-s8-range-parameter-accepted

固定票は受理・終了 0 を要求するが、実出力は終了 2・checkError である。E0332 が Scope、File、File に三件、E0304 が R に一件出る。元の入力と採取前の本文は同一であり、Scope と File の import がない。

原本の `.mode` は fmt-check である。構文・整形専用の受理入力を check の受理へ流用したため、固定票または fixture の不足が疑われる。imports を補った入力を元の期待として黙って採用してはいない。型検査の新しい固定入力が必要かを判断し、入力と根拠を先に確定してから、その対照を記録する。元の観測を成功に書き換えない。

## 抽出した欄を本文より優先しない

[23 行の台帳](data/derivation-errors.json)に、元の機械的な失敗名、固定票本文、観測 SHA、読解理由を残した。主な区分は次のとおりである。

| 区分 | 本文と実出力の照合 |
|---|---|
| 拒否文中の「受理例」「受理の変化」 | O124 の四つの negative-outside と DET-L13/different-arity は拒否。実診断と位置も一致 |
| usageError | O145 の check/test の不正値六行は使用法で止まる。checkError の一律要求を採らない |
| 入口・依存の proofSteps.limit | O147 は入口17000、O151/without-cli は40000。package.bnt の数値を落とした default100000 の派生値を採らない。依存 Dep/Other も別に照合 |
| State・複数行 uses | O088 と O115 は本文と宣言から効果を読む。State を落としたり main を純粋としたりしない |
| 引数拒否 | O092/mixed は実行前報告を出さない使用法の拒否。argv に preflight があるだけで報告を要求しない |
| 主位置・補助位置 | O106 は main.bnt が primary、package.bnt が secondary。双方とも本文の位置に一致 |
| 入れ子の backtick | O164 の四行は固定票の stderr 全バイトを読み、途中で切れた抽出値を採らない |
| 否定 | DET-L24 は E0301 一件で、E0601/E0602 を加えない。禁止した符号を存在要求へ変換しない |

通常 run の stdout の数値 42 や一覧 `[3, 4]` はプログラムの値であり、JSON として読めるだけで報告にはならない。既存比較器の int/list への `.get` の例外は、元の出力の不一致とは別である。比較器修正の独立レビューでは正負対照を確認しているが、その修正だけで本文の全条件を比較したとはしない。この読解の台本は比較器を import/実行していない。

正式な保存原本の再照合は 568 行を完走し、failed26・accepted=false である。pendingReview には実行行だけでなく実行以外の読解行も含まれるため、成功数へ読み替えない。期待・観測の SHA は本読解と一致し、この再照合で候補 CLI を再起動したとは数えない。

## 非 CLI と未観測

[19 行の帰属](data/non-cli.json)を参照する。形式比較の除外 0、独立交換、用語と訳の件数、所要と配分、設計者の採択は CLI の出力にない。関係する V10 の記録へ結び付けて受け入れる必要がある。

DET-L28 は対象モジュールを外せる機能構成がないため未確認である。O081 の32ビットも設計者の決定に従う未閉鎖の範囲であり、CLI の成功に数えない。O070 の型引数の選択そのものも報告に列挙されない。これは固定した反変の入力と型推論の規則の対応付けであり、観測できない内部の値を追加の製品差としない。

歴史的な R 段の記録は由来の説明である。その段階の符号・件数・受理変化を候補 C や v0.0.13 の実観測へ移さない。77 出現のリンクは候補内の原本の SHA を残し、役割を分けた。現在の採否は固定入力・現在の規則・保存した候補 C の観測に結ぶ。
