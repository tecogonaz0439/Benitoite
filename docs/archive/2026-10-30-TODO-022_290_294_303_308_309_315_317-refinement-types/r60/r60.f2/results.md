# R60.F2 の結果

2026-11-27。基準 B_WORK は `8c6577204c8cd448bf65df7b64d4b2e024fa29ee` である。[段末レビューの処置表](../../reviews/RV-R60-stage-chatgpt-handling.md)の中 4 と軽 1〜6 を処置した。処理系の受理・拒否、診断の符号・主位置、終了状態、公開の Rust 型・シグネチャは変えていない。

## 所見ごとの処置

| 所見 | 処置 | 変更ファイル |
|---|---|---|
| 中 4 | C16 の全行を抽出前にキーで一意化する。符号と主位置がともに null の `noMainFile` は、`rust.detail` の入口がキーに対応するリポジトリ相対パスと一致する場合に限り結び付ける。固定資料の正例 419 行を検査し、二つの入口の交換と同じキーの受理行の追加を拒否した。 | [verify_rejections.py](../r60.21/verify_rejections.py) |
| 軽 1 | 診断だけで拒否した葉の問い合わせの前提を引き直す。元の篩、依存する引数の事実、外側の文脈の事実を含み、値の番号は引数の名前で示す。前提を取得できないときは表示できないことを注記する。依存する三引数の例には `0 < v` と `a`・`b` の値域が出る。 | `src/typeck/{context,refine_check,text}.rs`、`src/diag/codes.rs`、`skill/references/diagnostics.md`、`testdata/types/refinement-*.diag.json`、設計書 02-10 |
| 軽 2 | check に登録しない work・tmp・secrets は、他の起点の観測に失敗しても `notRegistered` となる。実 CLI の main と通常の test で同じ入力を使い、観測の成功・失敗を比較した。 | `src/cli/check_report.rs`、`tests/cli_process/scoped_reports.rs`、設計書 06-01 |
| 軽 3 | 同じ `Pair` で先頭が閉じた要素・名前と閉じた要素の混在・名前だけを示し、名前だけの過不足が E0410 または E0304 となる条件を記した。構文解析・名前解決・型検査の規則は変えていない。 | 設計書 01-02・01-06・02-04 |
| 軽 4 | 依存の葉の件数と同じ順に別名を検査報告の内部へ渡し、`proofSteps.packages` の行に任意の `alias` を加えた。`package` と報告の版 1 は維持した。同名の二依存の宣言順を入れ替え、別名から件数を引けることを確かめた。 | `src/{pipeline.rs,pipeline/proof_steps.rs}`、`src/cli/{check_report.rs,mod.rs,tools/test_runner/mod.rs,tools/test_runner/check_report.rs}`、`tests/cli_process/limit_reports.rs`、設計書 02-05・06-01 |
| 軽 5 | 最外層の篩は既存のヘルプを保つ。リストの要素型の最外層なら要素ごとの検査と収集を案内し、それ以外の入れ子ではヘルプを付けない。 | `src/typeck/text.rs`、`src/diag/codes.rs`、`skill/references/diagnostics.md`、`testdata/types/refinement-list-element.{bnt,mode,exit,diag.json}`、関係する E0474 の既存の期待、設計書 02-10 |
| 軽 6 | host の未使用と比較するのは関数の未使用の型パラメータであると限定した。別名では範囲パラメータの未使用は許し、通常の型パラメータの未使用は誤りにする規則を引いた。 | 設計書 01-06・01-07 |

`src/`・`tests/`・`testdata/`・`skill/` は `crates/benitoite/` からのパスである。

## 退行の確認

- C16 の負例二つは基準版で誤って通った。修正後は、それぞれ入口の不一致とキーの重複で拒否した。固定資料から組み立てた正例は、この台本の検査であり、新しく実行した Lean と処理系の全比較ではない。
- 基準版の実 CLI では、main と通常の test のいずれも、作業ディレクトリ名にバックスラッシュがある場合に work・tmp が `unavailable` となった。修正後は両方とも `notRegistered` であり、観測に成功した場合と効果の上限が一致した。同名依存の試験は基準版では `alias` がなく失敗し、修正後は `First` の条件 1 件と `Second` の 0 件をどちらの宣言順でも識別した。既存の試験にない条件は報告の入口で確かめ、本番に試験用の差し込み口は設けていない。
- 診断は既存の E0474 の期待がある 27 入力と新しいリストの 1 入力で、基準版と作業版の CLI を実行した。全件で終了 2、診断列・主位置・補助位置・主文は一致し、相違は E0474 の注記とヘルプに限られた。既存の期待 26 ファイルを更新した。新しいリストのゴールデンでは、基準版の値全体に対するヘルプと、修正後の要素単位のヘルプの違いを確かめた。
- 基準版の CLI で `Pair["/a", "/b"]`・`Pair[P, "/b"]`・`Pair[P, P]` が終了 0、`Pair[P]` と `Pair[P, P, Integer]` が E0410、`Pair[P, P, P]` が E0304、`Pair["/a"]` と `Pair[P, "/a", "/b"]` が E0520 で終了 2 となることを確かめた。

## 局所検査

Cargo はオフラインで実行した。`<照合台本>` は [verify_rejections.py](../r60.21/verify_rejections.py) のリポジトリ相対パスである。

| コマンド | 終了 | 出力・確認 |
|---|---:|---|
| `python3 -B <照合台本> --self-test` | 0 | 開始版・R60 末とも `拒否の結び付け 419 行`、`未結合 0 行`。末尾は `自己検査の正例: 拒否 419 行、未結合 0 行`、`自己検査: 入口の入れ替えを拒否`、`自己検査: 同じ鍵の受理行の追加を拒否` |
| `python3 -B <照合台本> --c16 <部分JSON> <行JSONL>` | 0 | 固定資料から構成した 419 行を二つに分けて入力し、`C16 実測: 拒否 419 行、未結合 0 行` |
| `cargo test -p benitoite --test cli_process` | 0 | `61 passed; 0 failed`。起点の観測と依存パッケージの両試験を含む |
| `BENITOITE_GOLDEN_FILTER=testdata/types/refinement- cargo test -p benitoite --test golden -- --nocapture` | 0 | `golden: 51 cases`、`formatter properties: 51 checked, 0 excluded`、`2 passed; 0 failed` |
| `cargo test -p benitoite --test refinement_domains` | 0 | `81 passed; 0 failed` |
| `cargo test -p benitoite --lib -- refine_counterexample_and_candidate_display refine_note_keys_are_in_the_tables proof_steps_names_each_measure_and_uses_its_total_and_maximum` | 0 | `3 passed; 0 failed` |
| `cargo run -p benitoite --example gen_skill` | 0 | 診断・文法・標準ライブラリの参照文書と同梱物の一覧を書き出した。差分は `skill/references/diagnostics.md` の E0474 だけで、文法の生成物は同じ |
| `cargo test -p benitoite --test spec_examples --test skill_docs --test reference_examples` | 0 | 仕様・付録の例 7 件、Skill 文書と同梱物 8 件、英語リファレンスの例 1 件が成功 |
| `cargo build -p benitoite --all-targets` | 0 | 全ターゲットをビルド。生成物を更新した後の再実行は `Finished`、14.76 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 全ターゲットで警告なし。終了表示は `Finished`、1 分 45 秒 |
| `cargo fmt --all -- --check` | 0 | 書式の差分なし |
| `python3 -B` で設計書のリンク先のファイルと見出しを照合、`git diff --check` | 0 | 設計書 48 ファイルの相対リンク 2,328 件に切れなし。空白の指摘なし |

## 計画との差と申し送り

作業末の work と全比較はこの作業では行わない。ローカルの検査ではネットワークを使わなかった。ループバックを要する既知の対象 `open_062_http` の `open_062_r14_query_rejects_invalid_utf8_and_keeps_malformed_escape`、`open_062_r14_server_header_rejects_invalid_utf8`、`open_062_r14_client_header_returns_invalid_http_data`、`open_062_r04_blocked_stdout_does_not_block_http_accept` は、sandbox の権限拒否が記録されているため実行していない。[既知の失敗の記録](../r60.20/results.md#局所の検査)

| 担当 | 残る確認 | 見込み時間 |
|---|---|---|
| 取りまとめ | 別機で作業末の work を実行し、既定の lib・関係する統合テスト・整形と lint を確認する。段末の再レビューと受け入れを行う | 不明 |
| K10 | 01-02 の文法表とそこから生成する参照文法を整備する。`Pair["/a", "/b"]`・`Pair[P, "/b"]`・`Pair[P, P]` の三形、名前だけの過不足と閉じた要素がある場合の診断の違いを、構文解析器と照合する | 不明 |
| K10 | [台本](../r60.21/verify_rejections.py)で最終の C16 の部分を照合する。既存の固定された 419 行は書き換えていない。`refinement-pending-obligation.diag.json` は [R60.23 の固定期待](../r60.23/expected.json)の証拠なので、再固定するときはバイト数と SHA-256 を更新する。新規入力 `testdata/types/refinement-list-element.bnt` は、最終の比較へ入れる場合に新規入力と元の診断の目録へ加える | 不明 |

並行担当のファイルは変更していない。Git の書き込み操作は行っていない。

## レビューの処置

2026-11-27。R60.F2b の基準 B_WORK は `71552a89a6d2cddef95bd2bf5c7c18cffa6cc1e0` である。[レビューの処置表](../../reviews/RV-R60.F2-handling.md) の中 1・中 2 と軽 1〜4 を処置した。

E0474 の `known facts` では、型の値域から加えた前提を省き、篩と文脈の事実を残した。浮動小数点数の単一値を表す連言は `v = 2.0` の形にまとめる。該当する既存のゴールデンで Float と Float32 の表示と、表示の上限 8 件に利用者の事実が残ることを確認した。基準 B_WORK と比べた 23 ファイル、E0474 の 28 診断の差は `known facts` の注記だけである。終了状態、符号、主位置、補助位置、主文、修正案、判定に使う前提は変更していない。

前提を取得できない場合の注記は、型検査の診断を組み立てる既存の単体試験で、反例も残ることと合わせて確認した。実際の型検査では成功した問い合わせの組み立てを同じ入力で繰り返すため、この場合をソースから作れない。依存の関数は `proofSteps.functions` に `alias` を加えて `packages` の行と対応させた。同名の二つの依存が同名の関数を持つ場合を既存の CLI 試験に加え、修正前は別名がなく失敗することを確認した。診断の文書コメントと、設計書 01-07・02-05・02-10・06-01 を更新した。

### 診断の証拠の再固定

R60.F2 が変更した既存の 26 ファイルのうち、R60.F2 の開始版との最終差分が残った 24 件を以下に示す。旧値は R60.F2 の開始版（`8c6577204c8cd448bf65df7b64d4b2e024fa29ee`）、新値は R60.F2b の処置後である。表は [照合台本](../r60.23/verify_expectations.py) が読む。

| 証拠（`testdata/` からの相対パス） | 旧バイト数 | 旧 SHA-256 | 新バイト数 | 新 SHA-256 |
|---|---:|---|---:|---|
| `types/refinement-e0474-absent-local.diag.json` | 1,302 | `a7ae73fb8492cf73fb0eb50b951ce19466e6733692db6b18b5e2e8aa9ebae86d` | 1,146 | `b154eea874d9e144ff0b209a169e65008c063a75b555da9f090e4e957eab15f0` |
| `types/refinement-e0474-argument.diag.json` | 635 | `2fd266df881ef88d721f12776b939f431a589cac2ff56273a95120a518c07f7a` | 709 | `dc3087b3945d86cfdb4007ab9b812206730058d47d3d4d6d949858b1a1fb327f` |
| `types/refinement-e0474-const.diag.json` | 611 | `0244630a9fb352cabe9915efb3b61d3ac2255f5d25c91bd636b4e0e9a9f1c8be` | 642 | `365ea11c61f602a5ed105f533808a3a799da873feed9cb483f5dc26298c70f38` |
| `types/refinement-e0474-constructor-argument.diag.json` | 643 | `35c1ca92b73626b4d87a4f3bf60df6de672143c589ca3a09ed2032be02cddbd1` | 699 | `d3eee35f6c069e2d7511134ae9b96ddef62d979514d28aa8caca4e56adeaf292` |
| `types/refinement-e0474-counterexample-show.diag.json` | 8,988 | `aaf0fd97a9e991923f19277f8db7860c9fe827f4f21b1ab6b0476d41672c738f` | 9,232 | `120703c28006ab0624f5d5c59fcdf54e97e1f19aa44134f2581091788eb8c3dd` |
| `types/refinement-e0474-literal-display.diag.json` | 4,540 | `7edfd14db51c88185c0a142e57ade3d79b6ef611e37a7d5b4980dd4e7a443928` | 5,119 | `d38f7098bdd97a526118554e9552eb8c5d69d5d46dc46191801f24706932a7d3` |
| `types/refinement-e0474-record-unproved.diag.json` | 871 | `c4e217ab683d71c9b7371458cdb49dcdc452d8dd59ad531848b19c16e0a380b3` | 902 | `5b9e506c49d2b1ee75acb38caa05a31afb58a90d1c3dfada13afe7b1f5322a4a` |
| `types/refinement-e0474-slot-contravariant.diag.json` | 1,088 | `dbbe3137383f545d37ee1a0061892419295650a835dfd9d703a635ae26e22e61` | 1,141 | `a24e824b924ca93b4fc16b4a2e1aa339cb2188cedae0fae1c0c3d29625d5a1ef` |
| `types/refinement-e0474-unproved-atom.diag.json` | 754 | `56649a716ed5145c5aeca24ad5f0d7be2643b72134ffa62a044dcc310e814b8e` | 769 | `82b00777bcbc3dcf2578fa07f48f8fcc398c50ffc83c58aed7269fbb473f8430` |
| `types/refinement-e0474-unproved-goal.diag.json` | 767 | `52092ba77894fa3c41af71b0c45ffa6d6c1c1ae9e5f5296aa4fecdc895561c7c` | 799 | `bc76b40b85041598fbf9c1ca8587a332d694e90e8c6258c10e247f7cdf2036d3` |
| `types/refinement-e0474-unproved-nonempty.diag.json` | 765 | `ba990bd645233e8631caf80f8641d75f2f2782c3f537a560f3dbc9ea9f80feeb` | 787 | `430c17db270c9c297c31596a5902ff59804eab3524f5519b41358c7b36472913` |
| `types/refinement-e0474-unproved-premise.diag.json` | 811 | `ae6ec7199a77f7e2d28f3e01782e5ca031958d4fbb9ef0eef434a949bd2de7ca` | 858 | `044875cc840cb1c5b56a448e1e99bcaf3b4ae462b3701a9dac126c68d107eb08` |
| `types/refinement-e0474-unproved-string.diag.json` | 803 | `1af456eb3b3167b01b0d29a0cc2733f92ac5b7618c2424b6bde8b4055254296b` | 835 | `bcd6870f01d23239e091142ffb880230f6e40f5670551021c0dac7246a038351` |
| `types/refinement-o069-data-contravariant.diag.json` | 758 | `6ff847703b205e8742fa89f257e3a6785115be2f38761f0b1d815933fa000573` | 615 | `7ccd1a5c717e0abfdb223389580d8dccbe79cb6640eec338ec06fa3b5c5983a3` |
| `types/refinement-o069-dependent-three.diag.json` | 790 | `50640024b4379b0341203c3db88515cdfe2b24811dfab80f73482ca957cdbaa8` | 606 | `eef2ebbe6114eebe60cf4fec8e850953eae64a8bbfb3426e3f579a37a7567d56` |
| `types/refinement-o069-dependent.diag.json` | 756 | `f02dffb9afb41cf316ffb4e2cc5a5a64c67d6e6566f772af5fb624db4a94c2ef` | 572 | `3b71f178f353797e3bdfeec5e2845baa26722ddb58b6d09dbf3d3650fab9ad1b` |
| `types/refinement-o069-list-parameter.diag.json` | 863 | `f1c1c7534f0a9f62e73669b30864bc384a159c67426477c933ab5c364fdbea8a` | 707 | `e35c4bbd8041c4024997c19c62bb6876fd36903a925ea1e461dd05b5d98dc2cf` |
| `types/refinement-o069-option-in-result.diag.json` | 792 | `bf0666c976654dd6ee6a0bf7e5a00c4faa2002713d6855d607e9aa7fddcf1842` | 636 | `697b8813a0cde8f8ea4993d620478c881a92eccfc44706a4f0d4a82718acafbe` |
| `types/refinement-o069-parameter-of-parameter.diag.json` | 789 | `ecb442eb80566b7080b5653fbf9cb5b4ee8efa97db2a0f71edd214ea1ac9ddc1` | 633 | `9b3b41e8c50a4c41ebb02d87b1fdde157c5b2d9f3a89206f494e53d738aabc4e` |
| `types/refinement-o069-parameter.diag.json` | 749 | `9e3bdd1c4aa4a65d2d9de28321a28f3ab86a9defb457586e3f66e7dafafe2645` | 593 | `7ce56115899555c72ecb875cda5cda1ae372e780b22b9585c47a846bb551b7b9` |
| `types/refinement-o069-result.diag.json` | 689 | `d31502bd59e7b0a2ca402d064ac1c6b0cbc98124fa2166f6b320fe23172bcc79` | 533 | `940ade9ba954abbf8abdd138fb22fd7e0888c4d867b80a4acf4ca2393a04206c` |
| `types/refinement-o069-resume.diag.json` | 642 | `7426417deefcf782e592f31b612bcb313a4d4012bb6b230668af4678c94a3090` | 673 | `78e70a323e3755a31d8c192696c906e8841fb68a9d30d22673edfd2f020adafc` |
| `types/refinement-o069-standard-signature.diag.json` | 760 | `fa5d03867487dd4ac135a2aedd8f2ef5e30b31896acb98720c63d3eed6ef284b` | 644 | `98bd262b2e4eef9dbee98eada858de673592f9093f495651193a40431a8ef506` |
| `types/refinement-pending-obligation.diag.json` | 622 | `0534244e41255cc5851a24209a2e635fdc9999151eb41c76e20c98498213f5c1` | 653 | `a7a2c8417108c5c108981d53558c3de772eb113da854eba6920c6361340b3610` |

残る 2 件は型の値域を除くと R60.F2 の開始版に戻った。差分が相殺されたことを示すため、中間の R60.F2 と処置後の値を別表に残す。この表は照合台本が読む差分には含めない。

| 確認 | 証拠（`testdata/` からの相対パス） | R60.F2 のバイト数 | R60.F2 の SHA-256 | 処置後のバイト数 | 処置後の SHA-256 |
|---|---|---:|---|---:|---|
| 開始版と一致 | `types/refinement-e0474-field.diag.json` | 817 | `7b7fed259dc655b72013e511056afa0b8a4e5ce8ea49dd46e3788d3a4be28436` | 754 | `01e68d9d415f9fa2e512fb654b1b77991bda71e69cf05344b2ad81b81e126aff` |
| 開始版と一致 | `types/refinement-e0474-known-facts-limit.diag.json` | 924 | `287742452255d84415026ee2f48a4beb20e863cc1cd0b1f80635848b2bc45ff0` | 806 | `a4fa313be4bbcfcb6da559a96bae29a1c08a8aed7295c01bfead0c94dd8324de` |

次の 1 件は R60.F2 で追加した入力である。証拠は照合するが、R60.23 の固定目録と承認済みの期待には登録しない。F-CLOSE への登録は K10 が判断する。

| 証拠（`testdata/` からの相対パス） | 旧バイト数 | 旧 SHA-256 | 新バイト数 | 新 SHA-256 |
|---|---:|---|---:|---|
| `types/refinement-list-element.diag.json` | — | — | 698 | `d675d263d54de9d9a7efe8d3ec7fc9eaaf75b91299c7591aa7afd76afd804913` |

`refinement-pending-obligation.diag.json` を参照する 440 行目の証拠のバイト数と SHA-256 を [承認済みの期待](../r60.23/expected.json) で更新した。判定欄、証拠のパス、承認、行数と並びは変えていない。上の申し送りにあった再固定は R60 の中で済ませた。取りまとめが確認し、設計者へ報告する。

[拒否の照合台本](../r60.21/verify_rejections.py) は、再固定直後には過去のコミットの診断と現在の期待の指紋を比べて失敗した。過去の診断と保存済みの結び付けは、同じコミットの期待で照合するようにした。現在の期待は過去の期待と比べ、証拠のバイト数と SHA-256 以外が一致することと、変わった指紋が実ファイルに一致することを別に確かめる。過去の記録と入力目録は更新していない。

### 処置後の局所検査

Cargo はオフラインで実行した。台本へのパスはリポジトリの根から指定する。`<出力先>` は空のディレクトリとする。

| 検査 | 終了 | 外側の時間 | 結果 |
|---|---:|---:|---|
| `BENITOITE_GOLDEN_FILTER=testdata/types/refinement- cargo test -p benitoite --test golden -- --nocapture` | 0 | 18.29 秒 | 51 入力と整形の性質を確認。E0474 の差は注記のみ |
| `cargo test -p benitoite --lib -- refine_counterexample_and_candidate_display refine_note_keys_are_in_the_tables proof_steps_names_each_measure_and_uses_its_total_and_maximum typeck::tests::refine_query` | 0 | 4.29 秒 | 問い合わせの前提、診断の注記、集計の単体試験 17 件 |
| `cargo test -p benitoite --test cli_process --test refinement_domains --test spec_examples --test skill_docs --test reference_examples` | 0 | 55.04 秒 | 順に 61・81・7・8・1 件。依存の二通りの宣言順で関数を別名から引けた |
| `cargo build -p benitoite --all-targets` | 0 | 15.42 秒 | 全ターゲットをビルド |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 25.40 秒 | 全ターゲットで警告なし |
| `cargo fmt --all -- --check` | 0 | 6.03 秒 | 書式の差分なし |
| `python3 -B scripts/check/formal_plan.py draft-surface-expectations --output <出力先>` | 0 | 0.34 秒 | 独立資料から 442 行、未説明 0 行 |
| `python3 -B <verify_expectations.py のパス> <出力先>/expected-diff.draft.json` | 0 | 0.54 秒 | 固定期待 443 行、診断 87 ファイルの差分を照合。起草案の `rust.status` を変えた対照は終了 1 |
| `python3 -B <verify_rejections.py のパス>`（既定、`--self-test`） | いずれも 0 | 5.59 秒、5.61 秒 | 開始版・R60 末とも拒否 419 行、未結合 0 行。入口の交換と鍵の重複を拒否 |
| 実 CLI の追加確認 | 2（想定どおり） | 1 秒未満 | 明示した `-128 <= v` を残し、`-0.0` の単一値を `Float.isNegativeZero(v)` と表示 |
| `git diff --check` | 0 | 1 秒未満 | 空白の指摘なし |

診断コードの表は変更していない。`skill_docs` は既存の生成物が最新であることも確認した。ネットワークを使う既知の対象は sandbox で実行していない。`open_062_http` の `open_062_r14_query_rejects_invalid_utf8_and_keeps_malformed_escape`、`open_062_r14_server_header_rejects_invalid_utf8`、`open_062_r14_client_header_returns_invalid_http_data`、`open_062_r04_blocked_stdout_does_not_block_http_accept` が該当する。[既知の失敗の記録](../r60.20/results.md#局所の検査)

作業末の work と実際の C16 の全比較は、上の申し送りどおり取りまとめが行う。並行担当のファイルには触れず、Git の書き込み操作は行っていない。
