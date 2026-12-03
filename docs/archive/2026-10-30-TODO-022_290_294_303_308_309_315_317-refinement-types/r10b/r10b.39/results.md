# R10b.39 の実施記録

2026-11-17。B_WORK は `39ffcb811826006b5da4192cd3616191097b5142`、開始時のHEADも同じである。ブランチと作業ディレクトリは依頼の指定を使った。開始時の `git diff --stat` は出力0行であった。`private/AGENTS.md` はこの作業ディレクトリに無かった。gitの書き込み操作・ネットワークの利用はしていない。

## 1. 変更したファイルと完了条件

変更は次の新規文書2ファイルだけである。

- [correspondence.md](correspondence.md): 署名表の対応、三相化、Leanより狭い点と先行候補の再確認、判断・レビューの処分、R10aの訂正、R20の引き継ぎ、O070。
- [results.md](results.md): 基準、コマンド、出力、件数、確認の限界と申し送り。

処理系のソース・試験・Lean・署名表・既存の探りは変更していない。テストの新設・削除・期待の変更は0件である。実装の前の勧告の再照合は、実装の単位でないため実施していない。

| 完了条件 | 確かめ方 | 結果 |
|---|---|---|
| 署名表第15節の各区分と対応表の行の集合が一致 | 第4節の集合の照合。計画と表を別に読み、モジュールと欄の表記だけを正規化して比較 | 51項目、各区分の不足0・余分0 |
| Leanの名前のgrepの件数 | `git grep -n -F <宣言の断片> -- <ファイル>`。各断片・名前・場所は対応表第8節 | 65名を確認、見つからない名前0 |
| 三相化後の型・関数・不変条件 | 設計案と段2〜5のresults、現在のlayers.rsを照合 | 署名表の件数の外の26行。L1・L2・L3・L5・L6を各行にした。L4は欠番 |
| 指定の狭さの候補を現在の版で一つずつ確かめる | 第2・3節の `check --diagnostics=json` | 元の15項目を対応表第3節の24行に分け、閉じた例・残る差・受理根拠未確認の候補を区別 |
| 判断・C〜E・段5P3の処分の確認 | 対応表第5節。修正コミットと既存試験の宣言を照合。広すぎた受理の代表を第2節で再実行 | 監査の範囲で未処置の既知のP1違反0。全比較の未完を解消済みとしない |
| O070 | 対応表第7節 | F3・組込み変性・data推論・U1・範囲パラメータの独立の5行と設計書の章 |
| (b) J-R10b-7 | .38c3の完了の証拠を引用。現在のc-s09も再実行 | 対応表第4節。既存の実装を再変更しない |

署名表の各区分の計画数は `7,3,1,5,1,11,1,6,12,4`、計51である。最後の4は診断の新規3と撤去1である。公開の型の暫定構成子1は撤去済みでも履歴の行を残す。三相化の26行とLeanの索引65名はこの51に加算しない。

## 2. 現在のCLIで再実行した既存の探り

依頼の補足に従い、debugのbinを一度だけビルドした。

```sh
cargo build -p benitoite --bin benitoite
```

終了0。出力の行は ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.55s`` である。`rtk proxy` を通したが、Cargoの出力のフィルタはしていない。取得済みの依存を使い、ネットワークへ接続する操作はしていない。

各入力には次のコマンドを一件ずつ実行した。表の「出力の行」は収集した終了状態と診断のcode欄を、実行用のPythonが `相対名 終了状態 符号` と印字した行である。`-` は診断の符号なしである。CLIのstdout・stderrはそのまま収集し、生の記録の大きさとハッシュは第7節に示す。

```sh
target/debug/benitoite check --diagnostics=json <入力>
```

呼び出しは1件60秒を上限として逐次実行した。タイムアウトは0件である。指定入力43件、追加の対照27件、P1の処置の代表25件、Dの確認の候補21件の計116回で、同じ入力の再実行3回を含む。各実行のコマンドの入力は次表のリンク先である。

| ID | 入力 | 出力の行 |
|---|---|---|
| P001 | [r10b.28c/probes/c-h01.bnt](../r10b.28c/probes/c-h01.bnt) | `r10b.28c/probes/c-h01.bnt 0 -` |
| P002 | [r10b.28c/probes/c-h03.bnt](../r10b.28c/probes/c-h03.bnt) | `r10b.28c/probes/c-h03.bnt 0 -` |
| P003 | [r10b.28c/probes/c-h04.bnt](../r10b.28c/probes/c-h04.bnt) | `r10b.28c/probes/c-h04.bnt 0 -` |
| P004 | [r10b.30/probes/c5-g03.bnt](../r10b.30/probes/c5-g03.bnt) | `r10b.30/probes/c5-g03.bnt 0 -` |
| P005 | [r10b.30/probes/c5-k02.bnt](../r10b.30/probes/c5-k02.bnt) | `r10b.30/probes/c5-k02.bnt 0 -` |
| P006 | [r10b.30/probes/c5-k03.bnt](../r10b.30/probes/c5-k03.bnt) | `r10b.30/probes/c5-k03.bnt 0 -` |
| P007 | [r10b.30/probes/c5-k04.bnt](../r10b.30/probes/c5-k04.bnt) | `r10b.30/probes/c5-k04.bnt 0 -` |
| P008 | [r10b.30/probes/c5-f10.bnt](../r10b.30/probes/c5-f10.bnt) | `r10b.30/probes/c5-f10.bnt 0 -` |
| P009 | [r10b.31/probes/c-e01-if-fact.bnt](../r10b.31/probes/c-e01-if-fact.bnt) | `r10b.31/probes/c-e01-if-fact.bnt 0 -` |
| P010 | [r10b.31/probes/c-e02-guard-int-scrutinee.bnt](../r10b.31/probes/c-e02-guard-int-scrutinee.bnt) | `r10b.31/probes/c-e02-guard-int-scrutinee.bnt 0 -` |
| P011 | [r10b.31/probes/c-e05-if-bind-local.bnt](../r10b.31/probes/c-e05-if-bind-local.bnt) | `r10b.31/probes/c-e05-if-bind-local.bnt 0 -` |
| P012 | [r10b.31/probes/c-e07-if-pattern-tuple.bnt](../r10b.31/probes/c-e07-if-pattern-tuple.bnt) | `r10b.31/probes/c-e07-if-pattern-tuple.bnt 0 -` |
| P013 | [r10b.31/probes/c-e08-if-bind-param.bnt](../r10b.31/probes/c-e08-if-bind-param.bnt) | `r10b.31/probes/c-e08-if-bind-param.bnt 0 -` |
| P014 | [r10b.31/probes/c-e09-if-bind-call.bnt](../r10b.31/probes/c-e09-if-bind-call.bnt) | `r10b.31/probes/c-e09-if-bind-call.bnt 0 -` |
| P015 | [r10b.31/probes/c-d09-guard-fact.bnt](../r10b.31/probes/c-d09-guard-fact.bnt) | `r10b.31/probes/c-d09-guard-fact.bnt 0 -` |
| P016 | [r10b.31/probes/c-d06b-later-field-bound.bnt](../r10b.31/probes/c-d06b-later-field-bound.bnt) | `r10b.31/probes/c-d06b-later-field-bound.bnt 2 E0474` |
| P017 | [r10b.31/probes/c-d01-nested-literal-not-excluded.bnt](../r10b.31/probes/c-d01-nested-literal-not-excluded.bnt) | `r10b.31/probes/c-d01-nested-literal-not-excluded.bnt 2 E0474` |
| P018 | [r10b.31/probes/c-d01b-field-range-accept.bnt](../r10b.31/probes/c-d01b-field-range-accept.bnt) | `r10b.31/probes/c-d01b-field-range-accept.bnt 0 -` |
| P019 | [r10b.31/probes/c-d02-some-literal-not-excluded.bnt](../r10b.31/probes/c-d02-some-literal-not-excluded.bnt) | `r10b.31/probes/c-d02-some-literal-not-excluded.bnt 2 E0469` |
| P020 | [r10b.31/probes/c-d02b-some-excluded-contradiction.bnt](../r10b.31/probes/c-d02b-some-excluded-contradiction.bnt) | `r10b.31/probes/c-d02b-some-excluded-contradiction.bnt 2 E0469` |
| P021 | [r10b.31/probes/c-d03-single-list-not-excluded.bnt](../r10b.31/probes/c-d03-single-list-not-excluded.bnt) | `r10b.31/probes/c-d03-single-list-not-excluded.bnt 2 E0474` |
| P022 | [r10b.31/probes/c-d04-empty-list-contradiction.bnt](../r10b.31/probes/c-d04-empty-list-contradiction.bnt) | `r10b.31/probes/c-d04-empty-list-contradiction.bnt 2 E0602` |
| P023 | [r10b.28/probes/c-r12.bnt](../r10b.28/probes/c-r12.bnt) | `r10b.28/probes/c-r12.bnt 0 -` |
| P024 | [r10b.32/probes/c-h02-nested-option.bnt](../r10b.32/probes/c-h02-nested-option.bnt) | `r10b.32/probes/c-h02-nested-option.bnt 2 E0601` |
| P025 | [r10b.32/probes/c-h07-bind-nonempty-run.bnt](../r10b.32/probes/c-h07-bind-nonempty-run.bnt) | `r10b.32/probes/c-h07-bind-nonempty-run.bnt 2 E0474` |
| P026 | [r10b.32/probes/c-h08-length-exact-run.bnt](../r10b.32/probes/c-h08-length-exact-run.bnt) | `r10b.32/probes/c-h08-length-exact-run.bnt 2 E0474` |
| P027 | [rv-e-probes/p/b01.bnt](../rv-e-probes/p/b01.bnt) | `rv-e-probes/p/b01.bnt 0 -` |
| P028 | [rv-e-probes/p/b03.bnt](../rv-e-probes/p/b03.bnt) | `rv-e-probes/p/b03.bnt 2 E0474` |
| P029 | [rv-e-probes/p/e45.bnt](../rv-e-probes/p/e45.bnt) | `rv-e-probes/p/e45.bnt 2 E0474` |
| P030 | [rv-e-probes/p/e46.bnt](../rv-e-probes/p/e46.bnt) | `rv-e-probes/p/e46.bnt 2 E0474` |
| P031 | [rv-e-probes/p/d10.bnt](../rv-e-probes/p/d10.bnt) | `rv-e-probes/p/d10.bnt 2 E0474` |
| P032 | [rv-e-probes/p/k04.bnt](../rv-e-probes/p/k04.bnt) | `rv-e-probes/p/k04.bnt 2 E0474` |
| P033 | [rv-e-probes/p/q11.bnt](../rv-e-probes/p/q11.bnt) | `rv-e-probes/p/q11.bnt 0 -` |
| P034 | [rv-e-probes/p/q12.bnt](../rv-e-probes/p/q12.bnt) | `rv-e-probes/p/q12.bnt 0 -` |
| P035 | [rv-e-probes/p/q13.bnt](../rv-e-probes/p/q13.bnt) | `rv-e-probes/p/q13.bnt 0 -` |
| P036 | [rv-e-probes/p/q14.bnt](../rv-e-probes/p/q14.bnt) | `rv-e-probes/p/q14.bnt 0 -` |
| P037 | [rv-e-probes/p/o01.bnt](../rv-e-probes/p/o01.bnt) | `rv-e-probes/p/o01.bnt 2 E0474` |
| P038 | [rv-e-probes/p/o08.bnt](../rv-e-probes/p/o08.bnt) | `rv-e-probes/p/o08.bnt 2 E0474` |
| P039 | [rv-e-probes/p/e19.bnt](../rv-e-probes/p/e19.bnt) | `rv-e-probes/p/e19.bnt 2 E0401` |
| P040 | [rv-e-probes/p/g10.bnt](../rv-e-probes/p/g10.bnt) | `rv-e-probes/p/g10.bnt 2 E0401` |
| P041 | [r10b.34a/probes/c-k04.bnt](../r10b.34a/probes/c-k04.bnt) | `r10b.34a/probes/c-k04.bnt 0 -` |
| P042 | [r10b.38c5/probes/d01.bnt](../r10b.38c5/probes/d01.bnt) | `r10b.38c5/probes/d01.bnt 2 E0474` |
| P043 | [r10b.38c5/probes/d02.bnt](../r10b.38c5/probes/d02.bnt) | `r10b.38c5/probes/d02.bnt 2 E0474` |
| P044 | [r10b.32/probes/length_huge.bnt](../r10b.32/probes/length_huge.bnt) | `r10b.32/probes/length_huge.bnt 2 E0609` |
| P045 | [r10b.32/probes/length_negative.bnt](../r10b.32/probes/length_negative.bnt) | `r10b.32/probes/length_negative.bnt 2 E0602` |
| P046 | [rv-e-probes/p/c49.bnt](../rv-e-probes/p/c49.bnt) | `rv-e-probes/p/c49.bnt 2 E0474` |
| P047 | [rv-e-probes/p/e22.bnt](../rv-e-probes/p/e22.bnt) | `rv-e-probes/p/e22.bnt 2 E0601` |
| P048 | [rv-e-probes/p/e23.bnt](../rv-e-probes/p/e23.bnt) | `rv-e-probes/p/e23.bnt 2 E0601` |
| P049 | [rv-e-probes/p/e30.bnt](../rv-e-probes/p/e30.bnt) | `rv-e-probes/p/e30.bnt 2 E0601` |
| P050 | [r10b.27/probes/c-s09.bnt](../r10b.27/probes/c-s09.bnt) | `r10b.27/probes/c-s09.bnt 0 -` |
| P051 | [r10b.27/probes/impl_target.bnt](../r10b.27/probes/impl_target.bnt) | `r10b.27/probes/impl_target.bnt 2 E0479` |
| P052 | [r10b.34/probes/c-s03-arm-top-value.bnt](../r10b.34/probes/c-s03-arm-top-value.bnt) | `r10b.34/probes/c-s03-arm-top-value.bnt 2 E0519` |
| P053 | [r10b.34/probes/c-s07-idT-top.bnt](../r10b.34/probes/c-s07-idT-top.bnt) | `r10b.34/probes/c-s07-idT-top.bnt 2 E0519` |
| P054 | [rv-d-probes/k07.bnt](../rv-d-probes/k07.bnt) | `rv-d-probes/k07.bnt 2 E0474` |
| P055 | [rv-d-probes/v04.bnt](../rv-d-probes/v04.bnt) | `rv-d-probes/v04.bnt 0 -` |
| P056 | [rv-d-probes/u05.bnt](../rv-d-probes/u05.bnt) | `rv-d-probes/u05.bnt 0 -` |
| P057 | [rv-d-probes/y22.bnt](../rv-d-probes/y22.bnt) | `rv-d-probes/y22.bnt 0 -` |
| P058 | [rv-d-probes/y23.bnt](../rv-d-probes/y23.bnt) | `rv-d-probes/y23.bnt 0 -` |
| P059 | [r10b.29/probes/if_return_no_fact.bnt](../r10b.29/probes/if_return_no_fact.bnt) | `r10b.29/probes/if_return_no_fact.bnt 2 E0474` |
| P060 | [r10b.38c5/probes/c01.bnt](../r10b.38c5/probes/c01.bnt) | `r10b.38c5/probes/c01.bnt 0 -` |
| P061 | [r10b.38c5/probes/c01f.bnt](../r10b.38c5/probes/c01f.bnt) | `r10b.38c5/probes/c01f.bnt 0 -` |
| P062 | [r10b.38c5/probes/r04.bnt](../r10b.38c5/probes/r04.bnt) | `r10b.38c5/probes/r04.bnt 2 E0474` |
| P063 | [r10b.38c5/probes/a01.bnt](../r10b.38c5/probes/a01.bnt) | `r10b.38c5/probes/a01.bnt 2 E0474` |
| P064 | [r10b.38c5/probes/a07.bnt](../r10b.38c5/probes/a07.bnt) | `r10b.38c5/probes/a07.bnt 2 E0474` |
| P065 | [rv-c-probes/perfd20.bnt](../rv-c-probes/perfd20.bnt) | `rv-c-probes/perfd20.bnt 0 -` |
| P066 | [rv-c-probes/perfd40.bnt](../rv-c-probes/perfd40.bnt) | `rv-c-probes/perfd40.bnt 0 -` |
| P067 | [rv-c-probes/perfd80.bnt](../rv-c-probes/perfd80.bnt) | `rv-c-probes/perfd80.bnt 0 -` |
| P068 | [rv-c-probes/perfh20.bnt](../rv-c-probes/perfh20.bnt) | `rv-c-probes/perfh20.bnt 0 -` |
| P069 | [rv-c-probes/perfh40.bnt](../rv-c-probes/perfh40.bnt) | `rv-c-probes/perfh40.bnt 0 -` |
| P070 | [rv-c-probes/perfh80.bnt](../rv-c-probes/perfh80.bnt) | `rv-c-probes/perfh80.bnt 0 -` |
| P071 | [r10b.38c5/probes/a01.bnt](../r10b.38c5/probes/a01.bnt) | `r10b.38c5/probes/a01.bnt 2 E0474` |
| P072 | [r10b.38c5/probes/a07.bnt](../r10b.38c5/probes/a07.bnt) | `r10b.38c5/probes/a07.bnt 2 E0474` |
| P073 | [r10b.38c5/probes/r04.bnt](../r10b.38c5/probes/r04.bnt) | `r10b.38c5/probes/r04.bnt 2 E0474` |
| P074 | [rv-c-probes/d01.bnt](../rv-c-probes/d01.bnt) | `rv-c-probes/d01.bnt 0 -` |
| P075 | [rv-c-probes/d02.bnt](../rv-c-probes/d02.bnt) | `rv-c-probes/d02.bnt 0 -` |
| P076 | [rv-c-probes/h13.bnt](../rv-c-probes/h13.bnt) | `rv-c-probes/h13.bnt 2 E0476` |
| P077 | [rv-c2-probes/c10.bnt](../rv-c2-probes/c10.bnt) | `rv-c2-probes/c10.bnt 2 E0474` |
| P078 | [rv-c2-probes/c11.bnt](../rv-c2-probes/c11.bnt) | `rv-c2-probes/c11.bnt 2 E0474` |
| P079 | [rv-c2-probes/p01.bnt](../rv-c2-probes/p01.bnt) | `rv-c2-probes/p01.bnt 2 E0474` |
| P080 | [rv-c2-probes/p08.bnt](../rv-c2-probes/p08.bnt) | `rv-c2-probes/p08.bnt 2 E0474` |
| P081 | [rv-c2-probes/p10.bnt](../rv-c2-probes/p10.bnt) | `rv-c2-probes/p10.bnt 2 E0474` |
| P082 | [rv-d-probes/r12h.bnt](../rv-d-probes/r12h.bnt) | `rv-d-probes/r12h.bnt 2 E0455,E0480` |
| P083 | [rv-d-probes/r12run.bnt](../rv-d-probes/r12run.bnt) | `rv-d-probes/r12run.bnt 2 E0455,E0480` |
| P084 | [rv-d-probes/r16d.bnt](../rv-d-probes/r16d.bnt) | `rv-d-probes/r16d.bnt 2 E0480` |
| P085 | [rv-d-probes/r31b.bnt](../rv-d-probes/r31b.bnt) | `rv-d-probes/r31b.bnt 2 E0480` |
| P086 | [rv-e-probes/p/q01.bnt](../rv-e-probes/p/q01.bnt) | `rv-e-probes/p/q01.bnt 2 E0474` |
| P087 | [rv-e-probes/p/q02.bnt](../rv-e-probes/p/q02.bnt) | `rv-e-probes/p/q02.bnt 2 E0474` |
| P088 | [rv-e-probes/p/q03.bnt](../rv-e-probes/p/q03.bnt) | `rv-e-probes/p/q03.bnt 2 E0474` |
| P089 | [rv-e-probes/p/q04.bnt](../rv-e-probes/p/q04.bnt) | `rv-e-probes/p/q04.bnt 2 E0474` |
| P090 | [rv-e-probes/p/q05.bnt](../rv-e-probes/p/q05.bnt) | `rv-e-probes/p/q05.bnt 2 E0474` |
| P091 | [rv-e-probes/p/q06.bnt](../rv-e-probes/p/q06.bnt) | `rv-e-probes/p/q06.bnt 2 E0474` |
| P092 | [rv-e-probes/p/q07.bnt](../rv-e-probes/p/q07.bnt) | `rv-e-probes/p/q07.bnt 2 E0474` |
| P093 | [rv-e-probes/p/q08.bnt](../rv-e-probes/p/q08.bnt) | `rv-e-probes/p/q08.bnt 2 E0474` |
| P094 | [rv-e-probes/p/q09.bnt](../rv-e-probes/p/q09.bnt) | `rv-e-probes/p/q09.bnt 2 E0474` |
| P095 | [rv-e-probes/p/q10.bnt](../rv-e-probes/p/q10.bnt) | `rv-e-probes/p/q10.bnt 2 E0474` |
| P096 | [rv-d2-probes/e08.bnt](../rv-d2-probes/e08.bnt) | `rv-d2-probes/e08.bnt 2 E0477` |
| P097 | [rv-d2-probes/e12.bnt](../rv-d2-probes/e12.bnt) | `rv-d2-probes/e12.bnt 2 E0474` |
| P098 | [rv-d2-probes/e13.bnt](../rv-d2-probes/e13.bnt) | `rv-d2-probes/e13.bnt 2 E0474` |
| P099 | [rv-d2-probes/e14.bnt](../rv-d2-probes/e14.bnt) | `rv-d2-probes/e14.bnt 2 E0474` |
| P100 | [rv-d2-probes/e26.bnt](../rv-d2-probes/e26.bnt) | `rv-d2-probes/e26.bnt 2 E0474` |
| P101 | [rv-d2-probes/e27.bnt](../rv-d2-probes/e27.bnt) | `rv-d2-probes/e27.bnt 2 E0474` |
| P102 | [rv-d2-probes/f01.bnt](../rv-d2-probes/f01.bnt) | `rv-d2-probes/f01.bnt 2 E0474` |
| P103 | [rv-d2-probes/f02.bnt](../rv-d2-probes/f02.bnt) | `rv-d2-probes/f02.bnt 2 E0474` |
| P104 | [rv-d2-probes/f03.bnt](../rv-d2-probes/f03.bnt) | `rv-d2-probes/f03.bnt 2 E0406` |
| P105 | [rv-d2-probes/f04.bnt](../rv-d2-probes/f04.bnt) | `rv-d2-probes/f04.bnt 2 E0406` |
| P106 | [rv-d2-probes/f05.bnt](../rv-d2-probes/f05.bnt) | `rv-d2-probes/f05.bnt 2 E0474` |
| P107 | [rv-d2-probes/f06.bnt](../rv-d2-probes/f06.bnt) | `rv-d2-probes/f06.bnt 2 E0474` |
| P108 | [rv-d2-probes/f07.bnt](../rv-d2-probes/f07.bnt) | `rv-d2-probes/f07.bnt 2 E0406` |
| P109 | [rv-d2-probes/f08.bnt](../rv-d2-probes/f08.bnt) | `rv-d2-probes/f08.bnt 2 E0406` |
| P110 | [rv-d2-probes/f09.bnt](../rv-d2-probes/f09.bnt) | `rv-d2-probes/f09.bnt 2 E0406` |
| P111 | [rv-d2-probes/f10.bnt](../rv-d2-probes/f10.bnt) | `rv-d2-probes/f10.bnt 2 E0406` |
| P112 | [rv-d2-probes/f11.bnt](../rv-d2-probes/f11.bnt) | `rv-d2-probes/f11.bnt 2 E0474` |
| P113 | [rv-d2-probes/f12.bnt](../rv-d2-probes/f12.bnt) | `rv-d2-probes/f12.bnt 2 E0474` |
| P114 | [rv-d2-probes/f13.bnt](../rv-d2-probes/f13.bnt) | `rv-d2-probes/f13.bnt 2 E0474` |
| P115 | [rv-d2-probes/f14.bnt](../rv-d2-probes/f14.bnt) | `rv-d2-probes/f14.bnt 2 E0474` |
| P116 | [rv-d2-probes/k10.bnt](../rv-d2-probes/k10.bnt) | `rv-d2-probes/k10.bnt 2 E0477` |

再現するときは、次の収集処理の入力列へ上表の入力を渡す。診断の有無を実装の期待として書き換える処理は無い。受理の期待は対応表のLeanの根拠から判断する。

```python
from pathlib import Path
import os
import re
import subprocess

record = Path("docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r10b/r10b.39/results.md")
links = re.findall(r"^\| P\d+ \| \[[^\]]+\]\(([^)]+)\) \|", record.read_text(), re.M)
inputs = [os.path.normpath(record.parent / target) for target in links]
for path in inputs:
    result = subprocess.run(
        ["target/debug/benitoite", "check", "--diagnostics=json", path],
        capture_output=True, text=True, timeout=60,
    )
    codes = sorted(set(re.findall(r"\b[EW][0-9]{4}\b", result.stdout + result.stderr)))
    print(Path(path).relative_to(record.parent.parent), result.returncode, ",".join(codes) or "-")
```

## 3. 最小の形へ分けて実行した入力

既存の探りに余分な本体がある場合と、判断の説明を直接確かめる場合に、次の6入力を一時の場所へ書いて同じCLIで実行した。処理系の試験や新しい探りのファイルとしてリポジトリへ加えていない。入力の全文をここへ保存し、一時のファイルを根拠にしない。

コマンドは `target/debug/benitoite check --diagnostics=json <tmp>/<名前>.bnt` である。既存の同形の出どころは対応表のN12・N10d・N15cおよび引用する既存試験にある。

### 入力 join-comparable

```text
function need(n: Integer{v | 0 < v}) -> Unit
  ()
end function
function f(c: Boolean, a: Integer{v | 1 < v}, b: Integer{v | 0 < v}) -> Unit
  bind n <- if c then a else b end if
  need(n: n)
end function
function main() -> Unit
  ()
end function
```

出力の行: `join-comparable 0 -`。

### 入力 lambda-binding

```text
type Pos = Integer{v | 0 < v}
function need(n: Pos) -> Unit
  ()
end function
function f() -> Unit
  bind g: function(x: Pos) -> Unit <- lambda(x) need(n: x) end lambda
  ()
end function
function main() -> Unit
  ()
end function
```

出力の行: `lambda-binding 2 E0474`。

### 入力 closed-true-good

```text
function need(n: Integer{v | 0 < v}) -> Unit
  ()
end function
function f() -> Unit
  if 1 = 1 then
    need(n: -1)
  end if
end function
function main() -> Unit
  ()
end function
```

出力の行: `closed-true-good 2 E0474`。

### 入力 closed-true-dead

```text
function need(n: Integer{v | 0 < v}) -> Unit
  ()
end function
function f() -> Unit
  if 1 = 2 then
    need(n: -1)
  end if
end function
function main() -> Unit
  ()
end function
```

出力の行: `closed-true-dead 2 E0474`。

### 入力 opaque-invariance

```text
@opaque
public record O[T]
  value: T
end record
function need(o: O[Integer]) -> Unit
  ()
end function
function f(o: O[Integer{v | 0 < v}]) -> Unit
  need(o: o)
end function
function main() -> Unit
  ()
end function
```

出力の行: `opaque-invariance 2 E0401`。

### 入力 external-result

```text
@external("wasm", "wasm/fuzzy.wasm", "distance")
function distance(a: String, b: String) -> Integer{v | 0 < v}
function main() -> Unit
  ()
end function
```

出力の行: `external-result 2 E0821`。

既存の探り116回とこの6回を合わせ、CLIの実行は122回である。終了0は39回、終了2は83回、終了3・タイムアウトは0回であった。異なる入力は、既存の探り113本と最小の6本の計119本である。

`closed-true-good` と `closed-true-dead` はRV-EのP2の申し送りの対照である。偽と分からない条件を矛盾として使って受理する挙動は、この二入力では出なかった。閉じた比較の全形の網羅的な確認とはしない。

## 4. 集合・宣言・リンクの照合

署名表第15節の表から、各区分のバッククォート内の名前を抽出した。`value`の欄の追加は型の変更として一つ、`Body`の三欄も型の変更として一つに数えた。対応表のPT・PC・CT・IT・IC・PF・FC・IF・SF・DGの各行のRust列を読み、モジュール名と欄の表記を正規化して、各区分の集合と件数を比較した。DG03は計画のE0476をキーとし、現在のE0479への変更を同じ行に記した。構成子の現在の宣言の有無と、計画の履歴の件数を混同していない。

コマンドは `python3 <tmp>/r10b39-verify-standalone.py` である。この読み取り用の点検処理は、上記の集合の比較、対応表の各相対リンクの存在、完全名で書いた既存試験の `fn` 宣言、改造の文書に手元の絶対パスが無いこと、ソース・試験・Leanの差分0をassertで確認する。名前を探すことを処理系の振る舞いの試験として追加したものではない。出力は次のとおりである。

```text
section 1 rows 7 missing=0 extra=0
section 2 rows 3 missing=0 extra=0
section 3 rows 1 missing=0 extra=0
section 4 rows 5 missing=0 extra=0
section 5 rows 1 missing=0 extra=0
section 6 rows 11 missing=0 extra=0
section 7 rows 1 missing=0 extra=0
section 8 rows 6 missing=0 extra=0
section 9 rows 12 missing=0 extra=0
section 10 rows 4 missing=0 extra=0
signature_total 51 missing=0 extra=0
test_declarations 62 missing=0
correspondence_links 197 missing=0
lean_names 65 missing=0
forbidden_local_paths=0
source_test_formal_diff=0
```

Leanの宣言について実行したコマンドの形は次のとおりで、各ファイル・断片・出力の行番号は対応表第8節の65行に写した。

```sh
git grep -n -F '<宣言の断片>' -- formal/Benitoite/Release/Refinement/<ファイル>
```

見つからない名前の一覧は空である。最初に推測した `Effects.lean`・`StandardPrecise.lean` はファイルの場所として誤りだったため、実在する `Le.lean` と `StandardOperatorPrecision.lean` を読み、宣言の所在を確認し直した。推測した名前を未確認のまま対応表へ残していない。

### 照合の台本

一時の場所に置いて実行した点検のコードを、ここへ全文を保存する。リポジトリの根から実行する。入力は署名表と対応表そのものであり、一時のJSONや外部のファイルを要しない。

```python
from pathlib import Path
import os
import html
import re
import subprocess

change = Path('docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types')
directory = change / 'r10b/r10b.39'
text = (directory / 'correspondence.md').read_text()
signatures = (change / 'r10b/signatures.md').read_text()
section = signatures.split('## 15. 件数の集計', 1)[1].split('## 16.', 1)[0]
expected = []
for line in [line for line in section.splitlines() if line.startswith('| ')][1:]:
    columns = [column.strip() for column in line.strip('|').split('|')]
    def names(column):
        return re.findall(r'`([^`]+)`', column)
    kind = columns[0]
    if kind == '公開の型':
        expected.extend([names(columns[1]), [n for n in names(columns[2]) if n != 'value']])
    elif kind == '公開の型の構成子':
        expected.append(names(columns[1]))
    elif kind == '非公開の型':
        expected.extend([names(columns[1]), names(columns[2])[:1]])
    elif kind == '公開の関数':
        expected.extend([names(columns[1]), names(columns[2])])
    elif kind == '振る舞いや引数を変える非公開の関数':
        expected.append([n for n in names(columns[2])
                         if n not in ['(Fn, Fn)', 'scoped_calls.rs', 'ir/check.rs']])
    elif kind == '`pub(super)` の関数':
        expected.append(names(columns[1]))
    elif kind == '診断の符号':
        expected.append(re.findall(r'E\d{4}', columns[1] + ' ' + columns[2]))

def canonical(label):
    name = re.findall(r'`([^`]+)`', label)[0]
    if name == 'RefineVerdict::PendingDecomposition':
        return name
    for prefix, result in [('typeck::infer::RefineObligation', 'RefineObligation'),
                           ('typeck::RefineOutcome', 'RefineOutcome'),
                           ('typeck::TypeckOutput', 'TypeckOutput'),
                           ('typeck::context::Body', 'Body')]:
        if name.startswith(prefix):
            return result
    if name == 'ir::check':
        return 'fn clause'
    if name.startswith(('typeck::', 'types::variance::', 'refine_value::', 'refine_ctx::',
                        'variance::', 'scoped_calls::', 'solve::', 'Solver::', 'Body::')):
        return name.split('::')[-1]
    return name

actual = []
for prefix in ['PT', 'PC', 'CT', 'IT', 'IC', 'PF', 'FC', 'IF', 'SF', 'DG']:
    actual.append([canonical(label) for label in
                   re.findall(r'^\| ' + prefix + r'\d+ \| (.*?) \|', text, re.M)])
assert len(expected) == len(actual)
for index, (planned, written) in enumerate(zip(expected, actual), 1):
    assert set(planned) == set(written) and len(planned) == len(written), (planned, written)
    print('section', index, 'rows', len(written), 'missing=0 extra=0')
print('signature_total', sum(map(len, actual)), 'missing=0 extra=0')

pattern = r'`((?:typeck::(?:tests::[a-z_]+|scoped_calls_tests)|types::variance::tests|ir::decision::tests|ir::desugar::tests)::[a-z_]+)`'
tests = sorted(set(re.findall(pattern, text)))
for name in tests:
    parts = name.split('::')
    root = Path('crates/benitoite/src')
    candidates = [root / ('/'.join(parts[:-1]) + '.rs'),
                  root / ('/'.join(parts[:-1]) + '/mod.rs'),
                  root / ('/'.join(parts[:-2]) + '.rs')]
    assert any(path.exists() and re.search(r'\bfn\s+' + parts[-1] + r'\b', path.read_text())
               for path in candidates), name
print('test_declarations', len(tests), 'missing=0')
links = re.findall(r'\[[^\]]+\]\(([^)]+)\)', text)
assert all((directory / target.split('#')[0]).exists() for target in links)
print('correspondence_links', len(links), 'missing=0')

lean_section = text.split('## 8. Lean の宣言名の確認', 1)[1].split('## 9.', 1)[0]
lean_rows = re.findall(r'^\| `([^`]+)` \| \[[^\]]+\]\(([^)]+)\) \| (\d+) \| `([^`]+)` \|', lean_section, re.M)
for name, target, number, fragment in lean_rows:
    path = os.path.normpath(directory / target)
    result = subprocess.run(['git', 'grep', '-n', '-F', html.unescape(fragment), '--', path],
                            capture_output=True, text=True)
    assert result.returncode == 0 and any(':' + number + ':' in line
                                         for line in result.stdout.splitlines()), name
print('lean_names', len(lean_rows), 'missing=0')
for name in ['correspondence.md', 'results.md']:
    document = (directory / name).read_text()
    assert all(forbidden not in document for forbidden in
               ['/' + 'Users/', '/' + 'private/tmp', 'wor' + 'k/'])
    assert all(line == line.rstrip() for line in document.splitlines())
print('forbidden_local_paths=0')
diff = subprocess.run(['git', 'diff', '39ffcb811826006b5da4192cd3616191097b5142', '--',
                       'crates/benitoite/src', 'crates/benitoite/tests', 'formal'],
                      capture_output=True, text=True)
assert diff.returncode == 0 and not diff.stdout
print('source_test_formal_diff=0')
```

## 5. test-audit の作成時の関門

試験の追加・変更は無い。四つの問いはSKILL.mdの文のまま示し、今回の確認に対する答えを記す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 新しい試験は作らない。既存の型検査・CLIの終了状態と診断、三相化の不変条件、Leanへ書き出す型引数の契約を対応表の根拠として読む。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 呼び出しの行き先から合成した型への層の逆流、逆変・不変の義務の脱落、辞書だけを芯にしてTの結果へ篩を残す変更などは、引用した既存試験の拒否の行が捕まえる。CLIの再実行は過去の符号を現在も同じと誤記することを防ぐ。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 今回は既存試験をそのまま引用し、同じ契約を確認する試験を足さない。候補の探索とドキュメントの集合の点検は、処理系のテストスイートへ組み込まない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。既存のCLIの入口を使用し、本番のコード・公開範囲・フラグ・注入用の引数は変えない。

本番・試験の行数の増減はともに0である。削除した試験、残すか判断した試験、テスト専用の本番の入口は無い。

## 6. 共通の指示9のgrepと局所の検査

```sh
git diff 39ffcb811826006b5da4192cd3616191097b5142 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|equal\()'
```

出力0行、grepの終了状態1である。試験のモジュールの外の該当行も0であり、理由を書く対象は無い。`rtk proxy git diff --check` は出力0行、終了0である。新規文書の末尾の空白と相対リンクは第4節の点検でも確認した。

| 検査 | 実施の状態 | 理由・結果 |
|---|---|---|
| debugのbinのビルド | 実施 | 第2節、5.55秒で終了0 |
| 現在のCLIの探り | 実施 | 第2・3節、122回、119入力、終了3とタイムアウト0 |
| 単位の完全名による新しい試験 | 対象なし | 文書の単位。処理系の試験を変更しない |
| build --all-targets・clippy --all-targets・fmt | 未実施 | 依頼の最優先の補足で不要とされた |
| check.sh のwork・全比較・性能測定 | 未実施 | 取りまとめの担当。R50の全比較の未完を終了0に読み替えない |
| (b) の三試験の再実行 | 未実施（先行の完了の証拠を引用） | .38c3へ前倒しして完了済み。現在の実装の変更は要求されていない |

(b)の引用元は [段3のresults](../r10b.38c3/results.md) の最終の完全名の実行記録である。引用した行は次のとおりであり、本単位の実行結果ではない。

| 先行で実行したコマンド | 引用した出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::class_variable_drops_layer_without_instance` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 1.28s` |
| `cargo test -p benitoite --lib -- --exact typeck::tests::refine_check::implement_target_refinement_follows_j_r10b_7` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1969 filtered out; finished in 0.54s` |
| `cargo test -p benitoite --test desugar_export -- --exact export_class_inference_core_arguments` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 0.14s` |

## 7. 生の記録の大きさとSHA-256

CLIのstdout・stderrを含むJSONの記録は、一時の出力なので根拠へのリンクに使わない。再現に必要な入力は既存の探りへの相対リンクと第3節の全文、結果は第2節の全行で保存した。以下は各記録の識別に用いる大きさとSHA-256である。

| 記録の名前 | バイト数 | SHA-256 |
|---|---|---|
| probes.json | 19082 | `a09ca6eab1a6bb1cd7e24a81a14032181058fce1b89a1650f7ae8b93ffe6dc39` |
| extra.json | 14339 | `a50927d65ed16c2e49555c03d6d0305b2387f32ab702983b81ebc991db5c954b` |
| p1.json | 17571 | `6f2e8e50a6527adf02791a63120153b00c52fb86cd70aef7a343ca24f16f53bd` |
| d-confirm.json | 13424 | `76f2d45144e6275d509e4cc224b313567f1c0c3bd1043919190c9a3712527ad9` |
| inline.json | 3963 | `516b8fbeb2b522ea3fffc1661db6bd954b794d855567c41ce4cf17e3a218d40c` |

## 8. 計画からのずれと申し送り

- 依頼の最優先の補足に従い、文書2ファイルだけを作った。処理系の実装・試験・署名の変更は不要であった。workとall-targetsの局所検査を重ねなかった。
- 署名表第15節のJ-R10b-7のE0476は、現在はE0479である。.27の結果第9節と取りまとめの確かめに、番号を変える指示と受け入れがある。既存の署名は変更せず、対応表のDG03へ写した。
- detail第8節のJ-R10b-3の狭さの説明は、.20の実行記録と現在のjoin_pairに合わない。最小入力も終了0だった。依頼の「J-R10b-12の案Aの合流」はJ-R10b-3の番号の取り違えであり、@opaqueの変性はJ-R10b-12として別に記録した。
- `c-h02` は現在E0601、`d10`・`k04`は現在E0474である。過去のE0401を現在の符号として転記しなかった。段5のF1〜F3を経た最終版で、`e19`・`g10`がE0401に戻ったことも再確認した。
- N05・N10b・N10cとN08には、同じ入力をLeanの実入口が受理するという根拠が不足する。特に裸のrecordの型へ宣言の欄の述語が自動で加わること、根がリストのパターンにfieldFactsが付くことは、今回読んだLeanの規則からは導けない。候補を削除せず、受理差と断定しない欄としてR50へ残した。
- RV-Dの確認N5が挙げる `phantom_param.bnt` は、担当が探した探りのディレクトリには無かった。取りまとめが `r10b.26/probes/phantom_param.bnt` にあることを見つけ、今の版の debug の実行ファイルで `check` を走らせた。終了3（`refine obligation has an unresolved type`）であり、型の決まらない値が義務に残る内部の不具合として docs/todo の TODO-337 に再現の入力を加えた。
- P1の「0」は指定された判断とレビューの処分を監査した範囲での未処置の既知の違反の件数である。RV-E所見4の証明書の実出力、所見5の利用者の篩の旧交換での消去、R20の入力の条件はR50へ残す。未実施のRust/Leanの全比較を「差0」として報告しない。
- 一つのコマンドが20分を超えたものは無い。大きい検査・性能測定は開始していない。

| 取りまとめに残る手順 | 見込み時間 |
|---|---|
| 対応表・件数・先行の処分のレビュー | 不明 |
| 担当の割り当てに従うwork、必要な全比較・測定の確認 | 不明 |
| D10・V10・R50への申し送りの受け入れと取り込み | 不明 |

## 取りまとめの確かめ（2026-11-17）

- 文書だけの変更なので、`scripts/check.sh --level work --base 39ffcb811826006b5da4192cd3616191097b5142 --dry-run` は「nothing to check: only documents changed」だった（detail.md 第7節の .39 の行のとおり実行しない）。
- 第3節の狭い点の表を読み、閉じた行（N01・N02・N07・N10e・N11・N12・N15b）の終了状態が段2・段3・段5 の取りまとめの比較の記録と一致することを確かめた。N13・N14 は段5 の P3 のレビューの処置の記録と一致する。
- `phantom_param.bnt` の行は、取りまとめが入力を見つけて走らせ、終了 3 を記録し直した（上の申し送りと対応表第5.3節）。
- 第5節の「未処置の既知の P1 違反は 0 件」は、判断とレビューの処分の監査の範囲の主張である。R50 の書き出し・証明書の接続で確かめる条件（RV-E 所見4・5、R20 の入力の条件）は R50 へ渡す。
