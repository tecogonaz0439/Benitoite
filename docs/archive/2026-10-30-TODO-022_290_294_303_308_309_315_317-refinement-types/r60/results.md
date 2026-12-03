# R60 の結果の集約

ブランチは `m014/r60-int`、開始版は `3c0d927c651fc4a6e2bd5dffdaab73eeed68234c`（R60 の詳細の了承の取り込み）。各単位の記録は単位のディレクトリの `results.md` にある。

## 群 A の取り込み（R60.01・.01b・.01c・L.01）

2026-11-26。次の四つの枝を `m014/r60-int` へ順に取り込んだ。HEAD は `793cb85188db1c847378387cfbb13f28ef2d48d8` である。

| 単位 | 枝の最後のコミット | 記録 |
|---|---|---|
| R60.01 型と篩の表示 | `da88d87e9` | [r60.01](r60.01/results.md) |
| R60.01b 実行時の期待の型の表示 | `da8a9a8bd` | [r60.01b](r60.01b/results.md) |
| R60.01c 生成物の追随 | `0fb4b7c5e` | [r60.01c](r60.01c/results.md) |
| R60-L.01 formal/ のコメントの作業の番号 | `74ed9ec5d` | [r60-l.01](r60-l.01/results.md) |

R60.01c の取り込みで `tools/derive/test_derive.py` のコメントだけが衝突し、R60.01b の側（HEAD）を残した。

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 取り込んだ版の作業末の検査（mpgz690edgew の作業の clone、`CARGO_TARGET_DIR` なし、`MemoryMax=32G`） | `bash scripts/check.sh --level work --base 3c0d927c651fc4a6e2bd5dffdaab73eeed68234c` | 0 | 1,234 秒 |

選ばれた単位は、fmt・lint_default・lib_default・tests_related（全ての統合試験）・source_rules・skill_generated・spec_tally・python_syntax・migrate_selftests・formal_build である（dry-run で確認）。計画からのずれはない。

## R60.02 の取り込み

2026-11-26。`m014/r60.02`（`1c8d003488e19f9bb9bb2ce837584b6ae32638c0`、基準 `793cb8518`）を取り込んだ。単位の work（m1macmini、`--test golden --test refinement_domains --test property_library`）は終了 0、6 分 4 秒である（[r60.02](r60.02/results.md)）。取り込みで衝突はない（基準からの差は本書だけ）。

取りまとめが受け入れた計画からのずれと、群 A のレビュー（RV-R60.A）で見てほしい点:

- `refine_failure` に第 5 引数 `condition: Option<&RefineCondition>` を足した。関数と型の名前は変えていない（signatures.md の冒頭の決まりの範囲）。`ProofOutcome` だけでは求める述語と文脈の事実を作れないためである。
- 完了条件の「6 か所と位置ごとに一件の golden」のうち、3 か所（`context.rs` の位置を引けなかった最初の義務、義務の文脈を作れない経路、`layers.rs` の隠れた層の衝突）は、入力を探して見つからず golden が無い。前の二つは届かない見込み、後の二つは注記を組み立てる関数を 3220 の経路と共有する。resume・handle の位置は lib の試験だけで確かめている。
- 単位の編集範囲の外の `typeck/calls.rs`・`records.rs`・`refine_check.rs`・`types/mod.rs` も変えた（位置の名前の記録のため）。
- 申し送り: .23・K10 へ、`types/refinement-pending-obligation.diag.json` の書き直しと新しい golden 10 件（承認済みの期待に行が無い）。.05 へ、反変の位置の文。.22 へ、02-10 に E0474 の節が無いこと。

## R60.08 の取り込み

2026-11-27。`m014/r60.08`（`90bf266c96e64f3c5f1eac11d308a3d590f9cf12`、基準 `793cb8518`）を取り込んだ（`9e71eabc8`）。`diag/codes.rs` と生成 Skill の `diagnostics.md` は自動で合わさった。単位の work（mpgz690edgew、`--test golden --test spec_examples --test fmt_command`）は終了 0、330 秒である。構文解析の報告の関数の引数を変えたので、`stages_fit_the_measured_stack_` の 10 件（ignored を含む）も走らせ、全て成功した（[r60.08](r60.08/results.md)）。

取りまとめが受け入れた点と、群 A のレビューで見てほしい点:

- (1) 型の直後で同じ行に中身が続く `{` は、基準で E0201 だった。符号は E0201 のまま変えず、E0201 と E0216 に `refinement_form` と `brace_block` の修正案を併記した。units.md は「E0212 に揃えるなら」と条件で書いているので、計画の範囲である。checks.md 第2節の符号の変更の許可（.08 の E0201→E0212）を使う行は 0 件、K10 の `rustDiagnostic` への影響も無い。
- (6) `@proofSteps(n)` の u64 の溢れは、内部の不具合（終了 3）から構文の誤り E0201（終了 2）に変わった。前も受理していないので、受理の変化ではない。CHANGELOG の候補として V10 へ申し送る。
- units の三つの形の外で、`Point { x: …` に E0212 の `record` の修正案を足した。
- 申し送り: .23・K10 へ、`syntax/refinement-syntax-det-l22-interval-shorthand-rejected.diag.json` の書き直しと新しい golden 10 件（目録と承認済みの期待に行が無い）。.22 へ、修正案の一覧（r60.08 の results.md 第9節）。
- docs/todo の候補（群 A の締めで設計者に問う）: 式の位置の `{` に閉じの `}` が無い形で、`newline.rs` の近似がファイルの終わりまで改行を捨て、意図と違う「expected a newline」の案内が出る。

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| R60.02・.08 を取り込んだ版（`9e71eabc8`）の作業末の検査（mpgz690edgew の作業の clone、`CARGO_TARGET_DIR` なし、`MemoryMax=32G`） | `bash scripts/check.sh --level work --base 1dd1bee7fbf6b57f3e6dbfa8671637a397a30667 --test golden --test spec_examples --test fmt_command --test refinement_domains --test property_library` | 0 | 482 秒 |

選ばれた単位は fmt・lint_default・lib_default・tests_related（指定の 5 統合ターゲット）・source_rules・skill_generated・spec_tally である（dry-run で確認）。自動で合わさった生成 Skill の `diagnostics.md` が `gen_skill` の出力と一致することを skill_generated で確かめた。

## R60.03 の取り込み

2026-11-27。`m014/r60.03`（`d31c860b3b2dc9ae8171fbcbf544fefaa04211ef`、基準 `1dd1bee7f`）を取り込んだ。`diag/codes.rs` と生成 Skill の `diagnostics.md` は自動で合わさった。単位の work（m1macmini、`--test golden --test refinement_domains`）は 2 回目に終了 0、5 分 13 秒である（1 回目は clippy の `wildcard_enum_match_arm` で終了 1、腕を列挙に直した）（[r60.03](r60.03/results.md)）。R60.08 と合わせた版の検査は、次の取り込みと合わせて一度行う。

群 A のレビューで見てほしい点:

- 反例の値を Show と同じ書き方にした（R60.02 は Rust の `{:?}` だった）。bytes は Show が無いので `Bytes.fromList([...])` の式で示す。割り当て全体を 4096 バイトに収め、描けない変数は `and N more` で数を示す。
- 候補不足の 8 理由のうち `NegativeMeasure`・`InvalidCharacterCode` は、探索が補題を足すので入力から届かない（探した入力はそれぞれ 6 本・8 本）。8 種を回す lib の試験だけが受け持つ。
- `UnsupportedKey` にだけ、E0474 の新しい鍵 `unsupported` の注記を足した。`proof/text.rs` の理由の文は、F-CONN の書き出しが承認済みの期待へ写しているので言い換えていない。
- 申し送り: .23・K10 へ、`record-unproved.diag.json` の書き直しと新しい golden 5 件。.22 へ、反例の値の書き方と `unsupported` の注記。
- 群 A の締めで設計者に問う: 篩の述語の中のリテラルは R60.01 の `Ty::show` のまま Rust の `{:?}` で、反例の値だけが Show の書き方になるので、同じ診断の中に二つの書き方が並ぶことがある。揃えるか。

## R60.06 の取り込みと、R60.03・.06・.08 を合わせた版の検査

2026-11-27。`m014/r60.06`（`5d954b2fe8a095bb2e1139c7aee990aa81673d39`、基準 `1dd1bee7f`）を取り込んだ（`061dc4889`）。`diag/codes.rs` の E0469 の行が衝突した（R60.08 が `relative_path` の修正案を足し、R60.06 が説明を書き直した）。両方を残して解いた。単位の work（intelmacmini、`--test golden --test spec_examples --test skill_docs`）は 2 回目に終了 0、10 分 46 秒である（1 回目は fmt で終了 1）（[r60.06](r60.06/results.md)）。

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| R60.03・.06・.08 を合わせた版（`061dc4889`）の作業末の検査（intelmacmini、`CARGO_TARGET_DIR` なし） | `bash scripts/check.sh --level work --base 1dd1bee7fbf6b57f3e6dbfa8671637a397a30667 --test golden --test spec_examples --test fmt_command --test refinement_domains --test property_library --test skill_docs` | 0 | 780 秒 |

選ばれた単位は fmt・lint_default・lib_default・tests_related（指定の 6 統合ターゲット）・source_rules・skill_generated・spec_tally である。自動で合わさった生成 Skill の `diagnostics.md` と衝突を解いた E0469 が `gen_skill` の出力と一致することを skill_generated で確かめた。

群 A のレビューで見てほしい点と、締めで設計者に問う点:

- units.md は data の E0425 に `range R: path` の修正案を足すと書いたが、data は範囲パラメータを持てず当てると E0345 になるので、置き換えを付けず注記と help にした。
- data から生成する判定の関数の英語の呼び名を「constructor test」とした。用語集と英語のリファレンスに揃えるかは .22 で決める。
- docs/todo の候補: `implement[R: path]` に付く E0222 の `range R` の置き換えも、当てると E0345 になる（開始版からの振る舞い）。
- 申し送り: .23・K10 へ、E0306 の golden の書き直しと新しい golden 1 件。.22 へ、E0306・E0425 の新しい注記。

## R60.07 の取り込み

2026-11-27。`m014/r60.07`（`e359e44d85610a0ecc24e0145c43df77d8820355`、基準 `237a30d9e`）を取り込んだ（`089e3b1d7`）。`diag/codes.rs` と生成 Skill の `diagnostics.md` は自動で合わさった。単位の work（mpgz690edgew、`--test golden --test scoped_calls --test scope_annotations --test skill_docs`）は一度で終了 0、4 分 57 秒である（[r60.07](r60.07/results.md)）。R60.03・.06 と合わせた版の検査は、R60.04 の取り込みと合わせて一度行う。

群 A のレビューで見てほしい点:

- E0514 の節の外への逃げ出しは、注記を足すだけでなく主文を別の型板に替えた（符号は E0514 のまま）。型版の旧の主文が `` `T` and `T` `` で何も示さなかったため。修正案に「Top の型に広げてから投げる」を入れていない（`widenPathIn` が断る形のため）。
- E0513 の文の組み立てを名前解決と型検査で共有した（`resolve::effect_arguments_diagnostic`）。
- 別名の範囲の位置の誤り（E0520）を、別名が宣言した種類で報告するようにした（基準は常に path の文）。
- 申し送り: .23・K10 へ、既存の golden 4 件（`handlers/f1-arguments-*` 3 件、`syntax/c11-attribute-unknown`）の再固定と、新しい golden 8 件。.22 へ、節のパラメータを含む失敗の型の逃げ出しの診断を N-4 の記述と合わせる。
- 単位の外の三件（取りまとめがどの単位で直すかを決める）: E0247 の修正案 `other` の属性の一覧に `@extensible`・`@opaque`・`@proofSteps` が無い。E0802 の説明に `@proofSteps` を付けられる宣言が無い。E0220 の説明「Attribute arguments are string literals」が整数を取る `@proofSteps` と合わない。

## R60.04 の取り込み

2026-11-27。`m014/r60.04`（`bbd6d32bcdecd9a402940c144f579079d966d644`、基準 `a9e06460b`）を取り込んだ（`31bf97e52`）。単位の work（m1macmini、`--test golden --test refinement_domains`）は終了 0、5 分 51 秒である（[r60.04](r60.04/results.md)）。

- 符号が変わったのは J-R60-2 の案 A の「係数の表現外を E0475 から E0481 へ」だけである。承認済みの期待（R50.20c の `expected.json` と `tests/desugar_export/` の 4 つの表、目録の `excluded`）に E0475 の行と表現外の行は 0 件で、判定の欄が変わる行も K10 への一覧に載る E0481 の行も 0 件である。J-R60-11 で設計者の承認に回すものは無い。
- R20-a-fix の所見 9 の残り（計上の停止を `CheckFailure::Stopped` へ写す補助 5 つ、不正を写す補助 4 つ）は、この単位では一つに絞っていない。群 A のレビューで扱いを見る。
- E0475 の help の鍵を `raise_limit` にした（注記の `steps` と衝突するため）。E0481 には上限を上げる help と `per_query` の注記を付けない。
- 申し送り: .21・.23 へ、新しい golden 2 件（目録と承認済みの期待に行が無い）。.22 へ、02-05「篩の検査の診断コード」の表を E0475・E0481 の二行に分けること、02-05「判定の上限と steps の計上」と 02-10 の符号の一覧に E0481 を足すこと。

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 群 A を合わせた版（`31bf97e52`。R60.01〜.04・.06〜.08、L.01）の作業末の検査（intelmacmini、`CARGO_TARGET_DIR` なし） | `bash scripts/check.sh --level work --base 1dd1bee7fbf6b57f3e6dbfa8671637a397a30667 --test golden --test spec_examples --test fmt_command --test refinement_domains --test property_library --test skill_docs --test scoped_calls --test scope_annotations --test cli_process --test desugar_export` | 0 | 999 秒 |

選ばれた単位は fmt・lint_default・lib_default・tests_related（指定の 10 統合ターゲット）・source_rules・skill_generated・spec_tally である。

## R60.05 の取り込み（群 A の最後）

2026-11-27。`m014/r60.05`（`17d1f2a1c8316fbba4f63f7a16571a5a011a4dfc`、基準 `4309d0674`）を取り込んだ（`7547738b6`）。基準の後に統合の枝へ入ったのは本書だけなので、単位の work（mpgz690edgew、`--base 4309d0674… --test golden --test refinement_domains --test named_arguments --test skill_docs`、2 回目に終了 0、4 分 41 秒。1 回目は clippy の 3 件で終了 1）が、群 A の全てを合わせた版の検査を兼ねる（[r60.05](r60.05/results.md)）。

群 A のレビューで見てほしい点:

- 型の位置を外側から一段ずつ注記にした。反対の向きの段が奇数個のとき、求める条件の主語を元の値の側にした（R60.02 の申し送りへの対処）。
- `RefinePosition::Invariant` に `index: Option<usize>` を足した（名前は変えていない。Map の鍵と値を区別するため）。
- O069 の表の行 9（効果の縮小）と行 11（Fail の縮小）は、CLI では F3 の分解より前の段（E0519・E0501）が断るので、効果の行の注記は lib の試験だけが確かめる。行 11 の E0501 は、渡した関数値の効果が引数の関数型の効果の行に収まらないことを示さない。どの単位が受け持つかを群 A の締めで決める。
- 申し送り: .11a へ、行 9 の E0519 の注記を `EffectRow` と同じ語にする。.22 へ、02-05「篩の検査の診断コード」に型の位置の注記の規則。.23・K10 へ、`absent-local` の golden の再固定と新しい golden 17 件。

## R60.09 の取り込み（群 B）

2026-11-27。`m014/r60.09`（`fd96a99ff043e7128de64f77d715d067d98debe7`、基準 `e73bf34d0`）を取り込んだ。単位の work（m1macmini、`--test golden --test cli_process --test package_command --test scope_annotations`）は終了 0、6 分 3 秒である（[r60.09](r60.09/results.md)）。既存の `.diag.json` 544 件の SHA-256 は前後で全て同じだった。群 B を合わせた版の検査は、群 B の取り込みの後に一度行う。

群 B のレビューで見てほしい点:

- effect と値型の W0405 は名前解決の段（`resolve/scope.rs`）で出し、判定は `typeck/scope/warnings.rs` に置いて `typeck/mod.rs` から `scope_warnings` の名で再公開した。名前解決が型検査のモジュールを呼ぶ依存が一つ増える（段の依存の向きとして妥当か）。
- 注記の末尾を「no request can use」から「no target can match」に替えた（`Scope.checkHost` は要求を扱わないため）。
- 範囲パラメータを一つ持つ別名への endpoint の範囲は開始版で E0410 になる（R60.18 の対象）ので試験に入れていない。R60.18 の後に W0405 が出るかを確かめる。
- 申し送り: .22 へ、02-10「警告の扱い」と 01-07 への記述。V10 へ、DET-R16 の呼び名。K10・.21 へ、deny の golden 3 件は比較の corpus で W0405 として除外される。

## R60.10 の取り込みと、群 B の二単位を合わせた版の検査

2026-11-27。`m014/r60.10`（`ab773738ed526a94acffecfc9b6d51e488915fdb`、基準 `e73bf34d0`）を取り込んだ（`626b23278`）。単位の work（mpgz690edgew、`--test golden --test scoped_calls --test cli_process`）は終了 0、428 秒である（[r60.10](r60.10/results.md)）。R60.09 と同じ新しいファイル `typeck/scope/warnings.rs` を作っていたので、`warnings.rs`・`checked_args.rs`・`typeck/scope/mod.rs`・`diag/codes.rs`・生成 Skill の `diagnostics.md` が衝突した。どれも両方の追加なので、両方を残してまとめた（`warnings.rs` は先頭の説明と `use` を一つにし、W0405 の塊の後に W0406 の塊を置いた）。`checked_args.rs` のコメントの作業の ID（D62）を設計書の節に直した。

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---|
| 合わせた版（`626b23278`）の作業末の検査（m1macmini） | `bash scripts/check.sh --level work --base e73bf34d05060dc8e42308af118ecc1945db3006 --test golden --test cli_process --test package_command --test scope_annotations --test scoped_calls --test checked_args --test desugar_export` | 1（fmt） | — |
| `use` の行を整形して（`27db19c36`）やり直し | 同じ | 1（skill_generated。手でまとめた `diagnostics.md` の空行が一つ足りない） | — |
| `gen_skill` で作り直して（`079bdad20`）古くなった単位だけ | `bash scripts/check.sh --level work --base 27db19c36acfe72242b978c6a6fd1a3bf6bb77a6 --only skill_generated,spec_tally,source_rules` | 0 | — |

二回目の実行で、fmt・lint_default・lib_default・指定の 7 統合ターゲット（golden・cli_process・package_command・scope_annotations・scoped_calls・checked_args・desugar_export）は全て通った。

設計者の答え（2026-11-27）: 起点が違い全ての有効な σ で不所属の組（今の E0462 が出ない形）にも W0406 を出し、注記を「どの起点の値でも対象は pattern の外にある」旨の別の文にする。E0462 をこの組へ広げる形は docs/todo の TODO-373 とした。追加の実装は R60.10 の担当が `m014/r60.10` に足す。

群 B のレビューで見てほしい点（R60.10）:

- 判定は直接の `Scope.checkPathInAt` で、pattern と target がともに既知の文字列のときだけ行う。W0406 の pattern の補助ラベルの文は signatures.md に無かったので、W0301・W0403 の言い方に揃えて決めた。
- 申し送り: .21・.23 へ、新しい golden 5 件（承認済みの期待に行が無い）。.22・D10 へ、記録の第7節。

### R60.10 の追加の取り込み

2026-11-27。設計者の答えに従った R60.10 の追加（`7a4050b9fa3110b4631ffbe12c6065baf55cf54c`）を取り込んだ（`f20168e5c`、衝突なし）。起点が違い全ての有効な σ で不所属の組に、注記 `outside` の W0406 を出す。全 σ で不所属の例は完全一致の `~/notes` と `data/a` である（`~/notes/**` のような木の pattern は、Lean の `PathBasesDiffer.tree_not_outside` のとおり全 σ で不所属にならず、注記 `bases` で出る）。`w0406-path-bases`・`w0406-path-bases-denied` の `.diag.json` が初版から変わったので、R60.23 は r60.10 の results.md 第4節の今の値を使う。

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 取り込んだ版（`f20168e5c`）の作業末の検査（m1macmini） | `bash scripts/check.sh --level work --base 83a951f6dd889b3f02345f663cccab72bd33e1b0 --test golden --test scoped_calls --test cli_process` | 0 | 354 秒 |

## R60.A-fix の取り込み

2026-11-27。`m014/r60.a-fix`（`3410f8eb12096d3253382dede786fb7a34c90e3e`、基準 `38db8a044`）を取り込んだ（`826a10bf1`、衝突なし）。[RV-R60.A の処置](../reviews/RV-R60.A-handling.md)で R60.A-fix の受け持ちとした行を全て処置した。基準と HEAD の処理系に同じ `.bnt` 1,255 本を通し、終了状態と（符号・重さ・主位置）の差は 0 本だった。情報 3（O069 の行 11 の E0501）は、注記 `function_argument` と修正案 `parameter_uses` を足すことで直した（主文と符号は変えない）。単位の work は終了 0、540 秒、`stages_fit_the_measured_stack_` の 10 件（ignored を含む）は 288 秒で通った（[r60.a-fix](r60.a-fix/results.md)）。

## R60.13 の取り込み（群 C）

2026-11-27。`m014/r60.13`（`26327261c03fc087841656b1aed68e6dab0e01dc`、基準 `eeda3e984`）を取り込んだ。四経路（check の報告、`run --allow-effects`、`test --allow-effects`、doc の例の準備）の終了 3 を基準で 18 通り再現し、共有の `function_contract` を直して解消した。単位の work（intelmacmini、`--test cli_process --test test_command --test desugar_export`）は終了 0、820 秒である（[r60.13](r60.13/results.md)）。書き直したゴールデンと期待は 0 件。

群 C のレビューで見てほしい点:

- `bounds` で、起点付きと secrets の原子を `all` に写した後に同じになった原子を一つにまとめた。06-01 の「構造上異なる原子をそれぞれ残す」と少しずれる（精密な原子は R60.14 の `contracts` が示す）。.22 で 06-01 を直すか、まとめずに並べる形へ戻すかを群 C の締めで決める。
- `{secrets}` と `{work}` を宣言した入口の実行は、照合を通った後に R0302 の終了 1 になる（この版の実行がそれらの起点を登録しないため。02-09「パスの起点の固定と実行の準備」どおり）。

## R60.11a の取り込み（群 B）

2026-11-27。`m014/r60.11a`（`644233935cc00c95dc078315e2a85460c33b3d3c`、基準 `27db19c36`）を取り込んだ（`b8b4b6fdf`、衝突なし）。E0519 の機械向けの値を公開の診断 JSON の任意の欄 `data`（`{"scope":{role,reason,definition,surfacePreorder,required,known,uncoveredAtom,source,budget}}`）へ移し、人向けの文から `requiredUpperBound`・`knownUpperBound`・`uncoveredAtom`・`surface preorder` と先頭の点を除いた。開始版の補足欄と `data` の一致は lib の試験（27 入力）と新旧の CLI の比較（1,212 本、E0519 は新旧とも 29 件、値の不一致 0）で確かめた。単位の work（mpgz690edgew）は 3 回目に終了 0、471 秒（1 回目は clippy の添字、2 回目は `Diagnostic` が大きくなりスタックの試験が溢れたので `ScopeData` を `Box` に置いた）、`stages_fit_the_measured_stack_` の 10 件は 166 秒で通った（[r60.11a](r60.11a/results.md)）。

群 B のレビューで見てほしい点:

- 主文の末尾の `({reason})` の理由の名前は残した（02-10 の決定と試験の読者が読むため）。実装のメソッドの `data.scope.definition` は内部の鍵の形（`%impl:…`）のまま。効果の被覆の注記は五つから一つになった。
- 申し送り: .11b へ、台本の読者 3 か所を `data` から読む表（r60.11a の results.md 第5節）。.23・K10 へ、E0519 の注記の文を証拠に固定する承認済みの期待は 1 行（R50.20c の `golden/budget-whole-inner`）。.22 へ、02-10・02-05 の E0519 の記述（欄の表、`data` の欄、「文章と JSON は同じ内容」の例外）。

## 群 A の検査と short（O122）

| 検査 | 内容 | 結果 |
|---|---|---|
| 群 A の直しと R60.09・.10 を合わせた版（`826a10bf1`）の作業末の検査（m1macmini） | `bash scripts/check.sh --level work --base eeda3e9844c4d1c6022853a705baf017248da3a3 --test golden --test refinement_domains --test spec_examples --test skill_docs --test scoped_calls --test scope_annotations --test named_arguments --test cli_process --test desugar_export --test checked_args --test runtime_builtins` | 終了 0、493 秒 |
| 群 short A（手元の m4macmini。R50 の群 short と同じ機械） | `python3 tools/bench/compare/run.py --tier short --state before=3c0d927c651fc4a6e2bd5dffdaab73eeed68234c --state after=826a10bf1ce4635d7794a642d0ce0fea6268f59c --name r60-groupA-vs-start`（[記録](../../../../tools/bench/results/2026-11-27-826a10bf-r60-groupA-vs-start/alerts.json)） | 94 点の全てが判定不能（差が計時のぶれ以下か標本の不足）で、退行の疑いは 0 件。見落とさない 4 点の差は +1.2%（higher-0-300）・+1.8%（classes-300）・+0.8%（interval-range-256）・−1.4%（runtime-list-short） |

RV-R60.A の中-4（O122 の記録が無い）は、この short で処置した。これで群 A を受け入れた（2026-11-27、取りまとめ）。

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| R60.11a と R60.13 までを合わせた版（`4f47f5a08`）の作業末の検査（m1macmini） | `bash scripts/check.sh --level work --base 826a10bf1ce4635d7794a642d0ce0fea6268f59c --test golden --test scoped_calls --test cli_process --test scope_annotations --test desugar_export --test skill_docs --test test_command` | 0 | 508 秒 |

## R60.14 の取り込み（群 C）

2026-11-27。`m014/r60.14`（`ca06ed5e7`、基準 `579f48db8`）を取り込んだ。検査報告の `targets[0].main.contracts`（`{"version":1,"basis":"declaredUpperBound","atoms":[…]}`、原子ごとに `name`・`written`・`scope`・`observed`・`origins`）を足した。`aggregateEffects` には置かない。観測は `run::run_input` を入口が決まった直後に一度だけ呼んだ `PathEnv` から読み、観測できない起点を cwd で代用しない。単位の work（intelmacmini、`--test cli_process --test test_command`）は終了 0、536 秒である（[r60.14](r60.14/results.md)）。書き直したゴールデンと期待は 0 件。

群 C のレビューで見てほしい点:

- `written` はソースの span を切り出さず、解読した要素の値から作った（`CheckedProgram` がソースの表を持たないため）。エスケープを書いた場合だけ元の字句と違う。units.md の「字面を元のソースの span から取る」からのずれである。
- 未確定の理由に `unavailable`（解こうとして解けなかった起点）を `notRegistered` と別に足した。
- test と doc の報告の `contracts` は R60.16 の受け持ち。

## R60.15 の取り込み（群 C）

2026-11-27。`m014/r60.15`（`51b094002c0b2510354bb5112d9f32ccc7aff2e5`、基準 `9dae25e71`）を取り込んだ。検査報告の全体と `targets[0]` に `proofSteps`（`limit`・`packages`・`functions`・`conditions`・`maxUsed`・`measures`）と `limits`（`maxCallStack` と wasm の三つ）を足した。単位の work（mpgz690edgew、`--test cli_process --test test_command --test refinement_domains --test package_command`）は終了 0、286 秒である（[r60.15](r60.15/results.md)）。書き直したゴールデンと期待は 0 件。

群 C のレビューで見てほしい点:

- `RefineVerdict` の公開の形を変えず、判定と並べて葉の会計を残すために `typeck/refine_check.rs` に `check_outcome_recorded`・`chosen_route` を足し、`combine_routes` を同じ表で選ぶ形に書き直した（振る舞いは同じとしている）。篩の判定の経路に入る変更なので、受理・拒否が変わらないことを重く見る。
- 集計は `CheckedProgram` でなく `CheckResult.proof_steps` に置いた（誤りのある検査でも集計を残すため）。`proof_steps_value` に `sources: &SourceTable` を足し `Result<Value, InternalError>` を返す形にした（signatures.md からのずれ）。
- 合流の含意の問い合わせ（`refine_ctx::implied`）と、事実・スロットの関係を作る段の問い合わせは数えない。
- 申し送り: .16 へ、test の Target での使い方。.22 へ、06-01 と 02-05 への記述。R70 へ、上限の出どころの追加。

## R60.12 の取り込み（群 B の最後の Rust の単位）

2026-11-27。`m014/r60.12`（`23914e1e59c8e5dcd9fcc2f87ff9bc684db52d8e`、基準 `9dae25e71`）を取り込んだ。範囲が決まらない形と必須の判定の由来の未知を E0519 の主文と注記で述べ、At を使えば通る形に help で At への案内を付けた（符号は変えない）。全 1,222 本の入力で符号・件数・主位置・終了状態は基準と同じだった。四つの照合（Show と Lean の `Detail.publicTree`、ScopeError を JSON にする経路が無いこと、公開の構成子の網羅、R0602）はどれも直さずに記録した。単位の work（mpgz690edgew）は終了 0、303 秒である（[r60.12](r60.12/results.md)）。

群 B のレビューで見てほしい点:

- 範囲が決まらない形の `data.scope.reason` を `notCovered` から `unknownSource` に変えた（R60.11a が決めた値からの変更）。Lean では受理の段の理由に対応が無い型付けの失敗なので、.21 の対応表で扱いを決める。
- 由来の未知の主文を書き換え、注記 `reason_unknown_source` も残したので、主文と一部重なる。範囲の許容の誤りで注記と help が同じ文を二度示す点は残した。
- Show の字面と J-R30-4 の案 A の例の食い違い（欄名の書き方、取得できない欄を `None` と書くこと、secrets の要約）は、Show が公開の観測なので変えていない。
- 申し送り: .22 へ、02-10 と 03-06 の文。.23・K10 へ、F-CONN の範囲の比較の入力のうち主文か help が変わった 7 本（`at-entry` 4 本、`range-sources` 3 本。符号・主位置・`data.reason` は同じ）。

## R60.16 の取り込み（群 C の最後）

2026-11-27。`m014/r60.16`（`92bbf58e1`、基準 `682875516`）を取り込んだ。test の検査報告（版 1）の `tests[]` に `contracts`、Target に `proofSteps`・`limits` を置き、doc（版 2）には置かない。単位の work（mpgz690edgew、`--test test_command --test cli_process`）は 2 回目に終了 0、368 秒（1 回目は fmt）である（[r60.16](r60.16/results.md)）。書き直したゴールデンと期待は 0 件。

群 C のレビューで見てほしい点:

- `test --check` の `limits` は常に既定値にした（`test --check` は明示した `--max-call-stack` と `--wasm-*` を使い方の誤りにするため。06-01「`test` のコマンドライン（初回リリース版）」）。R60.15 の申し送りの `args.rs` の字面と `WasmOptions` の出どころは届かないので作っていない。
- 着手しなかった入口の `proofSteps` は null（件数 0 で補わない）。`proofSteps` と `limits` は Target だけに置き、報告全体には置かない（signatures.md 第2.5節）。
- 申し送り: .22 へ、06-01「テストの非実行の検査報告」の形。R70 へ、`entryPackage` の出どころを足すときに `for_test_check` を改める。

## R60.17 の取り込み（群 D）

2026-11-27。`m014/r60.17`（`6ec5ecb2d`、基準 `682875516`）を取り込んだ。新しい構文のうち直す必要があったのは複数行の篩の閉じの `}` だけで、`Walker::ty` の `TypeExpr::Refined` の腕で `}` を丸括弧と同じ閉じと中身として記録した（u02 の S5 の案）。`testdata/fmt/` に 6 形のゴールデンを足し、整形後の検証・AST の一致（lib の試験）・冪等・`fmt --check` の終了 0 を確かめた。構文解析・改行の判定・受理は変えていない。単位の work（mpgz690edgew、`--test fmt_command --test golden`）は終了 0、315 秒である（[r60.17](r60.17/results.md)）。

申し送り: .22 へ、06-03 の字句の間の空白・字下げ・空の行とコメントの規則と、02-03「処理の流れ」の工程 2 に篩の `{` を積む規則が無いこと（`syntax/newline.rs` のコメントがこの節を引く）。

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| R60.12・.16・.17 を合わせた版（`71a6fec24`）の作業末の検査（mpgz690edgew、`MemoryMax=24G`、`CARGO_BUILD_JOBS=4`） | `bash scripts/check.sh --level work --base 6828755162b091fc266eddf0657ad3b7b7ca523c --test golden --test fmt_command --test test_command --test cli_process --test runtime_builtins --test scoped_calls --test external_signals --test refinement_domains --test package_command` | 0 | 479 秒 |

## 群 B の申し送りの補い（RV-R60.B の軽-7・軽-8）

- .09 から .23 へ: 新しい `.diag.json` 7 件（r60.09 の results.md 第6節）。
- .10 から V10 へ: 実 CLI の候補（r60.10 の results.md 第7節）。
- V10 の CHANGELOG の候補: W0405・W0406 の追加、公開の診断 JSON の `data` の欄、E0519 の文の改め、At への案内、`@proofSteps` の溢れの終了 3 から E0201 への変更。
- .09 から .18 へ: 範囲パラメータを持つ別名への endpoint の範囲で W0405 が出るかの確認。
- R60.12 を R60.11b より先に取り込んだので、統合の枝の HEAD では `formal/tests/test_range_sources.py`・`test_range_rejections.py` が注記の文を読めずに失敗する（work には入らない）。.11b を取り込むまで、統合の枝で `check-formal.sh` と F-LOCAL を走らせない。

## R60.18 の取り込み（群 D の最後）

2026-11-27。`m014/r60.18`（`f1ceaa11379ad1d5da3500937635595b6c4cca37`、基準 `40dc61b58`）を取り込んだ。実装は Codex（gpt-6.2-sol）で、取りまとめがコミットした。範囲パラメータを複数持つ別名へ、閉じた範囲の群を宣言順に種類の幅（path・host 1、endpoint 2、範囲変数 1）で分けて受理する（受理を広げる。J-R60-5 の案 A）。数が合わない形は E0520 にし、どの範囲パラメータかを注記で示す。単一の endpoint の別名の E0410 は変えていない。

Lean の実入口の確かめ（mpgz690edgew の別機の担当）: 正の 3 形（`alias-range-group-path-endpoint`・`two-endpoints`・`mixed`）の交換の書き出しを `formal/.lake/build/bin/surfaceCheck` に既定と `--proof-steps 100000` で掛け、全て終了 0・`result: {ok: true}` だった。負の 2 形（`too-few`・`too-many`）は CLI の `check` で E0520 一件・終了 2。単位の work（`--test golden --test scope_annotations --test desugar_export`）は終了 0、430 秒（Codex の sandbox で通信の制限のために落ちたゴールデン 10 件と HTTP の lib 6 件もここでは通った）（[r60.18](r60.18/results.md)）。正負 5 件は F-CLOSE の入力に足す（K10 へ申し送り）。

## R60.BC-fix の取り込み（群 B・群 C のレビューの処置）

2026-11-27。`m014/r60.bc-fix`（`d674871cef8af0b02a5aedc00979f449d1d99d28`、基準 `e33787264`）を取り込んだ。実装は Codex（gpt-6.2-sol、1,488 秒）で、取りまとめがコミットした。[RV-R60.B の処置](../reviews/RV-R60.B-handling.md)・[RV-R60.C の処置](../reviews/RV-R60.C-handling.md)の受け持ちの行を処置し、基準と変更後の 1,233 本の入力で受理・拒否・符号・件数・主位置の差は 0 件だった（[r60.bc-fix](r60.bc-fix/results.md)）。処置の確認 [RV-R60.BC-confirm](../reviews/RV-R60.BC-confirm.md) は 14 行のうち 12 行が直り、群 B 中-2 が一部と判定した。残り（`data.scope` の Top を `{"kind":"all"}`、`definition` を利用者の名前と種類に分ける）は R60.BC-fix2 で直す。

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| R60.BC-fix（`d674871ce`）の作業末の検査（mpgz690edgew の別機の担当、`MemoryMax=24G`、`CARGO_BUILD_JOBS=4`） | `bash scripts/check.sh --level work --base e33787264a5900c93ba8607637a927ddd5d777ed --test golden --test cli_process --test test_command --test scoped_calls --test scope_annotations --test desugar_export --test package_command --test checked_args --test skill_docs` | 0 | 562 秒 |

lib 2,174 件成功。Codex の sandbox で通信の制限のために落ちたゴールデンの `network/` 10 件と `runtime::io::http::tests` の 6 件も通った。差分で変わった `tests/vm_handlers.rs` は名指しに入れていない（Codex の局所の実行で 9 件成功）。

## R60.D-fix の取り込み（群 D のレビューの処置）

2026-11-27。`m014/r60.d-fix`（`790c846bf153b833915d4e7d5bf117348d4d0202`、親 `d674871ce`）を取り込んだ。実装は Codex（963 秒）で、取りまとめがコミットした。[RV-R60.D の処置](../reviews/RV-R60.D-handling.md)の受け持ちの行を処置した（[r60.d-fix](r60.d-fix/results.md)）。設計者の答えのとおり、範囲パラメータが一つの別名にも同じ幅の規則を当て、閉じた host と endpoint を新たに受理する。比較の書き出しの `interval_definitions` の panic（範囲変数を含む効果の原子が二つ以上）を、原子を落とさずに直した。

別機の担当（mpgz690edgew）の確かめ:

| 確かめ | 結果 |
|---|---|
| Lean の実入口 `surfaceCheck`（`alias-range-group-single`・`alias-range-group-effects` の書き出し、既定と `--proof-steps 100000`） | 四回とも終了 0・`result.ok == true`。effects の原子には `rvar` の 0・1・2 と閉じた endpoint の `Http.Connect` が並ぶ |
| CLI の `check` | 新しく受理する形（`H1["api.example.com"]`・`Ep["api.example.com", 443]`・`Ep["api.example.com", 80..81]`・`Dir["/data/**"]` とゴールデン 2 件）は終了 0・診断なし。数の合わない形はゴールデン 4 件・局所 5 件とも E0520 |
| 作業末の検査 `bash scripts/check.sh --level work --base d674871cef8af0b02a5aedc00979f449d1d99d28 --test golden --test scope_annotations --test desugar_export --test fmt_command --test cli_process` | 終了 0、409 秒。lib 2,174 件成功。Codex の sandbox で落ちた通信の試験もここで通った |

これで群 D を受け入れる（群 D の short は群 E の前に取りまとめが手元で行う）。

## R60.BC-fix2 の取り込み

2026-11-27。`m014/r60.bc-fix2`（`c05364f0b0e58c4ad9f74c5544a9323a3ecd2c5d`、親 `790c846bf`）を取り込んだ。実装は Codex（704 秒）で、取りまとめがコミットした。設計者の答え（`data.scope` は `contracts` の `scope` と同じ構造、`definition` は利用者の名前）に合わせ、Top の要素を `{"kind":"all"}` にし（範囲の配列そのものが分からない場合の null は残す）、実装のメソッドを `definition` と `definitionKind`、節の同名の範囲変数を `name` と `operation` に分けた。signatures.md 第4節と R60.11b の読者の表も改めた（[r60.bc-fix2](r60.bc-fix2/results.md)）。

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| R60.BC-fix2（`c05364f0b`）の作業末の検査（mpgz690edgew の別機の担当。一回目は非ログインのシェルの PATH に cargo が無く終了 1、`. ~/.cargo/env` を読んで同じ指定でやり直した） | `bash scripts/check.sh --level work --base 790c846bf153b833915d4e7d5bf117348d4d0202 --test golden --test cli_process --test scoped_calls --test scope_annotations --test desugar_export --test skill_docs` | 0 | 443 秒 |

## 群 B〜D の short（O122）

| 検査 | 内容 | 結果 |
|---|---|---|
| 群 short B〜D（手元の m4macmini） | `python3 tools/bench/compare/run.py --tier short --state before=826a10bf1ce4635d7794a642d0ce0fea6268f59c --state after=40be40e89e4970b3b94ae0239c0996a5a2cb3356 --name r60-groupBCD-vs-A`（[記録](../../../../tools/bench/results/2026-11-27-40be40e8-r60-groupBCD-vs-A/alerts.json)） | 94 点の全てが判定不能で、退行の疑いは 0 件。見落とさない 4 点の差は +0.4%（higher-0-300）・+0.3%（classes-300）・−3.3%（interval-range-256）・+1.0%（runtime-list-short） |

後の版（`40be40e89`）は群 B（R60.11b を除く）・群 C・群 D とその処置（BC-fix・D-fix）を含む。R60.BC-fix2 は診断の JSON の描き方だけを変えるので、この short の後に取り込んだ。RV-R60.C の軽-6、RV-R60.D の軽-5 を処置した。群 C と群 D を受け入れた（2026-11-27、取りまとめ）。群 B は R60.11b の後に受け入れる。

## 比較の道具の見直しの取り込み

2026-11-27。設計者の指示（全比較を後の作業のボトルネックにしない）に従い、比較の道具の見直しを合わせた枝 `m014/r50.20-tools`（`bd5f103ff552eb97c9fdc8e619bbb6c0190dc36b`。R50.20q・u・x・m・tf・tf2）を、受け入れの全比較が終わる前に統合の枝へ取り込んだ（`3684ff403`、衝突なし）。これで R60.11b と R60.20 が全比較の台本を直せる。受け入れの全比較で問題が見つかったら、その直しを重ねる。

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 取り込んだ版（`3684ff403`）の作業末の検査（mpgz690edgew） | `bash scripts/check.sh --level work --base 679fc883cc905995913b51c3bbf4332e3246acfe` | 0 | 980 秒 |

選ばれた単位は fmt・lint_default・lib_default・tests_related（全ての統合試験）・source_rules・skill_generated・spec_tally・policy_selftest・formal_build である。

## R60.19 の取り込み（群 E）

2026-11-27。`m014/r60.19`（`1b1de054a2bc36cd4dd1d5af04c7ad70a10330eb`、基準 `679fc883c`）を取り込んだ（`b6418f1ce`、衝突なし）。実装は Codex（1,121 秒）で、取りまとめがコミットした。`crates/benitoite/src/` のコメントと試験の文字列の作業 ID・レビューの ID・義務の番号・改造の文書の節の参照を、74 ファイル・745 行で現行の設計書の節か意味の名前へ置き換え、同じ検索で 0 件にした（[r60.19](r60.19/results.md)）。R60.19 の基準は比較の道具の見直しの取り込みの前なので、取りまとめが、その取り込みで `src/`・`examples/` に入ったコメントの追加行を同じ形で検索し、0 件を確かめた。合わせた版の作業末の検査は R60.11b・R60.20 の取り込みの後に一度行う。

## R60.11b・.20 の取り込みと、R60.11b・.19・.20 を合わせた版の検査

2026-11-27。`m014/r60.20`（`b90592a9aa8a2ca5d9c81cdf4dc52b564606f5c4`。R60.11b `ca40388f3e5dc0f98eb08871aabc5673432689d2` の上に重ねた）を取り込んだ（`2fe725ea4`、衝突なし）。どちらも実装は Codex で、取りまとめがコミットした。R60.11b は E0519 の機械の値を読む三つの台本を `data.scope` から読む形にし、開始版と理由 8 件・先行順の番号 4 件・既知の上限 8 件が一致した（[r60.11b](r60.11b/results.md)）。R60.20 は `tests/`・`scripts/`・`tools/` と `formal/` の残りの文字列の作業 ID を 56 ファイル・458 行で置き換え、全比較の計画に入る `source` の文字列を 1 件（`_TIMEOUTS["stageDefault"]`、打ち切りの 300 秒は同じ）変えた（[r60.20](r60.20/results.md)）。

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 合わせた版（`2fe725ea4`）の作業末の検査（mpgz690edgew の別機の担当） | `bash scripts/check.sh --level work --base 3684ff403e8bf7d1a0ac6c78ccade635853d9843` | 1（policy_selftest の 1 件。下の注） | 986 秒 |
| 同じ版の Lean のビルド | 同じ基準で `--only formal_build` | 0 | 416 秒 |
| Lean を要る範囲の比較の試験 | `formal/tests/test_range_sources.py`（`rejections: 8`、表層の matched 17・mismatched 0）と `test_range_rejections.py`（`sourceRejections: 8`、outcomes 16） | 0・0 | 79 秒・30 秒 |

通った単位は fmt・lint_default・lint_heap・lib_default（2,174 件）・tests_related（43 ターゲット 702 件。ゴールデンと HTTP の試験を含む）・doc_default・source_rules・skill_generated・spec_tally・python_syntax・migrate_selftests・skill_eval_selftest。R60.12 を先に取り込んだために落ちていた範囲の比較の試験二つが、R60.11b で直ったことを確かめた。

- policy_selftest の失敗: `formal_plan.py --self-test` の打ち切りの試験の後の判定は、`systemctl --user list-units --all "benitoite-formal-*"` が空であることを求める。同じ機械で受け入れの全比較が走っていて、その scope が一覧に出た（R60 の変更による退行ではなく、自己検査が他の実行の scope まで数える道具の不具合。R50.20m から有る）。自己検査が自分で起動した scope だけを数える形への直しを、R60 の単位として足す（Codex。R60.22 の後）。直した後に policy_selftest を名指しで走らせる。
- heap_checks の省略: `runtime/heap/verification_tests.rs` の変更（R60.19）は、`alloc_str` の第二引数（大きさの上限を超えたときの誤りの文に入る呼び手の名前。`CheckedLen::bytes` に渡すだけ）の字面を作業 ID の `R11` から `heap test` に替えた 4 行だけで、確保・回収・ポインタの生存・根・書き込みの障壁に関わらない。この試験は `cfg(test)` の lib の試験で、lib_default の 2,174 件に含まれて通った。07-03「四水準の責任と例外」の「ヒープのコメント等だけを変える」の行に従い、Miri の heap_checks を省く（推論サーバの nightly に Miri の部品が無いことも確かめた）。

## R60.23・R60.21・R60.22 と自己検査の直しの取り込み（群 E の残り）

2026-11-27。`m014/r60.23`（`203b2ee76`）→ `m014/r60.21`（`9be347cc0`）→ `m014/r60.22`（`fafa1151d`）→ `m014/r60.scope-selftest`（`526e147e8e903000323ef377b442f6ce331f2a0a`）を重ねた枝を取り込んだ（`bc0f7a41d`、衝突なし）。どれも実装は Codex で、取りまとめがコミットした。

- R60.23: 承認済みの期待 443 行のうち 7 行で `.diag.json` の大きさと SHA-256 だけを再固定した。判定の欄の変化は 0 件で、J-R60-11 の案 A により報告にとどめる。新しいゴールデン 92 件は一覧（`r60/r60.23/new-goldens.tsv`）にし、期待へ足すかは K10 が決める（[r60.23](r60.23/results.md)）。
- R60.21: [拒否の理由の対応表](r60.21/rejection-reasons.json)（246 行・228 符号）が両版の承認済みの期待の 208 符号を覆う。元の診断との結び付けは開始版・R60 末とも拒否 419 行・未結合 0 行。K10 への一覧を置いた（[r60.21](r60.21/results.md)）。
- R60.22: 設計書 10 章（01-02・01-06・01-07・02-03・02-04・02-05・02-10・03-06・06-01・06-03）を R60 の実装に合わせ、生成 Skill の文法を作り直した。各単位とレビューの処置からの .22 宛ての申し送りの処置を表にし、用語集の候補 4 件を D10 へ渡す（[r60.22](r60.22/results.md)）。
- 自己検査の直し: `formal_plan.py --self-test` の scope の判定を、自分で起動した scope だけを確かめる形にした（[r60.scope-selftest](r60.scope-selftest/results.md)）。

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| 取り込んだ版（`bc0f7a41d`）の作業末の検査（mpgz690edgew の別機の担当） | `bash scripts/check.sh --level work --base de5cae69ff6d318d9f1036d8e10843b462a85680 --test desugar_export --test spec_examples --test skill_docs --test reference_examples --test cli_process --test scope_annotations` | 0 | 398 秒 |
| R60.21 の自己検査 | `python3 -B r60/r60.21/verify_rejections.py` | 0 | 1 秒 |
| R60.23 の起草と照合 | `formal_plan.py draft-surface-expectations` と `r60/r60.23/verify_expectations.py` | 0・0 | 1 秒 |
| `formal_plan.py --self-test`（Codex の sandbox で止まった分） | 同じ | 0 | 24 秒 |

選ばれた単位は fmt・lint_default・lib_default（2,174 件）・tests_related（指定の 6 ターゲット）・source_rules・skill_generated（差なし）・spec_tally・policy_selftest（39 件）。policy_selftest は、同じ機械で受け入れの全比較が走り、その scope が一つ残っている状態で通った（前回落ちた件の直しの確かめ）。R60.23 の起草案は記録と SHA-256 が一致した。

## R60.E-fix の取り込みと段末の short

2026-11-27。`m014/r60.e-fix`（`1f6d522a53849d5fea7cdb0ed2b80d10d63bf25b`、親 `65a0760e8`）を取り込んだ（`8c37ce686`、衝突なし）。実装は Codex（705 秒）で、取りまとめがコミットした。[RV-R60.E の処置](../reviews/RV-R60.E-handling.md)の受け持ちの 13 件を処置した（[r60.e-fix](r60.e-fix/results.md)）。対応表の `same` は 3 件になった。これで R60 の全ての単位と処置を取り込んだ（段末の版 `8c37ce6860d749205ecb0b898caf9551cd7c6e81`）。

RV-R60.E の軽-9（表示の二つの例外の記録）: detail.md 第7節の 8（全ての読者で同じ書式）の例外として、設計者の答え（[RV-R60.A の処置](../reviews/RV-R60.A-handling.md)）のとおり次の二つを残す。合成表の表示器（Lean の固定の文 `"expected refinement"`。全比較は J-R40-9 の案 A でこの欄を比べない）と、実行時の期待の型の節の範囲変数 `[_]`（診断は宣言の名前）。R60.22 で設計書に書いた。

| 検査 | 内容 | 結果 |
|---|---|---|
| 段末の short（手元の m4macmini） | `python3 tools/bench/compare/run.py --tier short --state before=3c0d927c651fc4a6e2bd5dffdaab73eeed68234c --state after=8c37ce6860d749205ecb0b898caf9551cd7c6e81 --name r60-stage-vs-start`（[記録](../../../../tools/bench/results/2026-11-27-8c37ce68-r60-stage-vs-start/alerts.json)） | 94 点のうち 93 点が判定不能、1 点（existing-fib、差 0.33 ms が閾値 2 ms の内）が達成で、退行の疑いは 0 件。見落とさない 4 点の差は −0.1%（higher-0-300）・+1.7%（classes-300）・+0.7%（interval-range-256）・−0.5%（runtime-list-short） |

群 E の short は、群 E が製品の検査と実行の経路を変えない（コメント・試験の文字列・設計書・台本と、`typeck/text.rs` のコメントの節名だけ）ので、checks.md 第1節の例外によりこの段末の short で兼ねた（RV-R60.E の O122）。

## 段末の検査

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| R60.E-fix の作業末の検査（段末の版 `8c37ce686`、mpgz690edgew の別機の担当） | `bash scripts/check.sh --level work --base 65a0760e8fff7447cd8404f1ee34d9ca8ebd7589` | 0 | 851 秒 |
| R60.21 の自己検査（R60.E-fix の後の置き場） | `python3 -B r60/r60.21/verify_rejections.py` | 0 | 1 秒 |
| 段末の stage（checks.md 第3節） | `scripts/check.sh --level stage --base 3c0d927c651fc4a6e2bd5dffdaab73eeed68234c --only tests_related --test cli_process --test test_command --test fmt_command --test package_command --test golden --test scoped_calls --test desugar_export --test spec_examples --test reference_examples --test skill_examples --test skill_docs --test stdlib_doc_examples` | 0 | 195 秒 |

work で選ばれた単位は fmt・lint_default・lib_default（2,174 件）・tests_related（43 ターゲット 702 件）・source_rules・skill_generated・spec_tally・python_syntax・migrate_selftests・skill_eval_selftest・policy_selftest・formal_build。`random_programs::random_differential` は 180 秒の予算の内で通った。stage は 12 ターゲットで 345 件成功（ignored 4）。R60.21 の自己検査は開始版・R60 末とも承認済みの期待 443 行・符号 208 種・結び付け 419 行・未結合 0、対応表 246 行（`noLeanCounterpart` 242・`same` 3・`rustNarrower` 1）。

これで、段末のレビューの前の検査を終えた。残りは段末のレビュー（J-R60-8: ChatGPT Pro、セキュリティの判定で断られたら Claude）とその処置である。

## R50.20tf3 の取り込み（比較の道具）

2026-11-27。受け入れの全比較の二組目で、区間の比較の段（`interval-0000`）が台本の段の上限 10 GiB で止まったので、その段の事前の検査（Lean の `validate-source`）を分けて走らせる形に直した R50.20tf3（`6b778cdb6` と記録）を `m014/r50.20-tools` に取り込み（`809e6e2aa`）、その枝を統合の枝へ取り込んだ（`f11eaa0b4`、衝突なし）。同じ入力で 12.4 GB → 1.09 GB、保存物は SHA-256 で一致した（`r50/r50.20tf3/results.md`）。受け入れの全比較は、この版を計画の HEAD として三組目を走らせている。

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| R50.20tf3 を取り込んだ版（`bd263bdd5`）の作業末の検査（mpgz690edgew） | `bash scripts/check.sh --level work --base 8d5268f625bd03a6a3cadb5afecf71f788ba4677` | 0（policy_selftest 39 件、formal_build） | 68 秒 |

## 段末のレビューの処置

2026-11-27。段末のレビューは ChatGPT Pro が担当し、レビューの枝 `review/r60-stage` の `19a0b88a4` を対象にした。判定は条件付きで可、指摘は重 1・中 5・軽 6・情報 1 だった（[レビュー](../reviews/RV-R60-stage-chatgpt.md)、[処置](../reviews/RV-R60-stage-chatgpt-handling.md)）。設計者の指示で、指摘はすべて直した。直した後の再レビューは Claude が担当した。実装はどの単位も Codex が行い、取りまとめがコミットした。

| 単位 | 扱った所見 | Claude のレビューと処置 | 取り込み |
|---|---|---|---|
| R60.F1（`1aee528fa`）・R60.F1b（`6db96542b`） | 重 1・中 1・情報 | [RV-R60.F1](../reviews/RV-R60.F1.md)。既存の型引数の捕獲（中 1）は、再現を確かめてから F1b で直した。<br>受理の変化は次の二つである。<br>・誤って受理していた形 1 つが、E0519 の拒否になった。<br>・内部エラーだった形 3 つが、受理になった。<br>処置の確認では、新しい所見は 0 件だった | `6ab62c6da`・`1231952bd` |
| R60.F2（`71552a89a`）・R60.F2b（`95c9ca696`） | 中 4・軽 1〜6 | [RV-R60.F2](../reviews/RV-R60.F2.md)。<br>・中 1: J-R60-11 の案 A で、`r60.23/expected.json` の 440 行の証拠（622 バイト・`0534244e…` から 653 バイト・`a7a2c841…`）だけを再固定した。行の状態は変えていない。<br>・中 2: E0474 の表示から型の値域の事実を外した。<br>処置の確認では、新しい所見は 0 件だった | `34fe392e4`・`1231952bd` |
| R50.20tf5（`8c14475b3`）・tf5b（`d25caca60`）・tf5c（`4040b1359`） | 中 2・中 3・中 5 | `r50/r50.20tf5` と RV-R50.20tf5。<br>レビューの重 1 は、交換を終えた後の型の拒否が `unknown` に隠れ、P1 から消えていた問題である。tf5b で、基準の版と同じく終端の拒否にした。<br>確認で出た中 1（初回の必須の判定の拒否が照会を伴う形）は、tf5c で終端の拒否にした | 道具の枝 `2b60f8731` → 統合の枝 `d3de18cb1` |
| R50.20tf4（`d92ba1f42`）・tf4b（`6d1b252b3`）・tf4c（`5d6ee368d`） | 受け入れの全比較の三組目で、named-final の段が上限 10 GiB で止まった件 | `r50/r50.20tf4` と RV-R50.20tf4。<br>実入力の memory.peak は、旧版の 18.0 GB（上限 24G での測定）から 4.6〜6.3 GB（上限 10G）になった。出力は時間の欄を除いて一致した | 同上 |

F1 の記録には、新しいゴールデン `alias-mixed-missing-type.diag.json` の証拠の行がなかった。R60.23 の照合台本がこれを一覧の漏れとして断ったので、取りまとめが行を加えた（`c086917ec`）。道具の枝を取り込むとき、`formal_plan.py` の三か所が衝突した。共有の任意の義務の集合は道具の枝の側を使った。scope の後片付けの試験と打ち切りの試験は、試験用の `systemctl` の写しを一つにして両方を残した（`d3de18cb1`）。

| 検査 | コマンド | 終了状態 | 外側の時間 |
|---|---|---:|---:|
| F1・F2 を取り込んだ版（`34fe392e4`）の作業末の検査（mpgz690edgew） | `bash scripts/check.sh --level work --base 8c6577204c8cd448bf65df7b64d4b2e024fa29ee` | 0（lib 2,174 件、全統合ターゲット、計 2,880 件） | 957 秒 |
| F1b・F2b を取り込んだ版（`1231952bd`）の作業末の検査（mpgz690edgew） | `bash scripts/check.sh --level work --base 34fe392e424c237cc330b1daa4f10fda29965204` | 0（計 2,882 件） | 1,040 秒 |
| Lean の実入口（`1231952bd`） | `r60/r60.f1/results.md` の書き出しの試験と、4 入力の `lake exe surfaceCheck` | 4 件とも 0・`result.ok = true`。corpus の SHA-256 は記録と一致 | — |
| 公開の入口（`34fe392e4`） | レビューの重 1 の based・secrets の 2 入力の `benitoite check` と `formal-check` | check は 0。formal-check は 0 で、Rust・Lean とも accepted | — |
| 照合台本（`c086917ec`） | R60.23 の `verify_expectations.py`、R60.21 の `verify_rejections.py` の既定と `--self-test` | 三つとも 0 | — |
| 道具の枝（`2b60f8731`）の検査（m1macmini） | `lake build`（sorry 0）、`test_proof_recheck.py`、CertificateScan、`test_named_final.py`、`scripts/check.sh --level work --base 809e6e2aad142fb66dea58f5eedb3ae4e0000157` | すべて 0 | work 1,061 秒 |
| 道具を取り込んだ版（`d3de18cb1`）の作業末の検査（mpgz690edgew） | `bash scripts/check.sh --level work --base 9aa6609ee7fd671a6d97338dcbc95d8b7c0ef7ed`、`formal_plan.py --self-test`、`test_named_final.py -v` | すべて 0（9 単位、計 2,882 件） | 925 秒 |
| 処置の後の short（手元の m4macmini） | `python3 tools/bench/compare/run.py --tier short --state before=19a0b88a4f98c98182df38709fe191c9cee495f2 --state after=c086917ec53b2579b979f35e7cc9a996b1f0ae34 --name r60-review-fixes-vs-stage`（[記録](../../../../tools/bench/results/2026-11-27-c086917e-r60-review-fixes-vs-stage/alerts.json)） | 93 点のすべてが判定不能で、退行の疑いは 0 件。見落とさない 4 点の差は +2.3%（higher-0-300）・+0.6%（classes-300）・+3.0%（interval-range-256）・−0.3%（runtime-list-short） | — |

レビューの判定の条件 1 と 2 は、上の処置と検査で満たした。条件 3（後に回した F-CONN の記録）は、受け入れの全比較の四組目で満たした（[記録](../r50/r50.20-acceptance/acceptance-results.md)。受け入れの枝 `m014/r50.20-acceptance` の `0a38f3415` を `60fe34e14` で取り込んだ）。

| 照合した項目 | 結果 |
|---|---|
| 道具と入力の版 | 計画の HEAD は道具の枝の `e8e88b8d6462f0cf34307f69dd199d6bb4b3d150`（tf4・tf5 を含む）、計画の SHA-256 は `4e2f63f6…36fe`。三組目と比べて変わったのは、道具の SHA-256 の三つ（surfaceCheck・surfaceCheckAll・benitoite）だけである |
| 失敗・未到達の部分と再試行 | 一回目の 155 部分はすべて一度目の試行で通った。失敗・未到達・準備の失敗は 0 |
| Rust と Lean の照合 | matched 53,252、mismatched 0。`attemptP1Violations` は空、P1 の候補は 0、未完了の交換の行（`unknown`）は 0 |
| F-CONN 6 との前後比較 | 証明済み 6,144 → 6,144。証明の喪失 0、採用候補の停止 0、退行 0 |
| メモリ | 上限で止まった部分は 0。named-final は 1.01 GB／10 GiB（三組目はこの段で止まった）。最大は program-desugar-0000 の 7.96 GB／8 GiB |

二回目（部分の機械の割り当てを入れ替えた回）は、設計者の判断で合成の途中で止めた。OS の違う機械で生の資料が一致するかの確かめ（R50.20q の問う点 7）は、判定が部分を走らせた機械の OS・CPU を入力にしないため、設計者が不要と判断した（2026-11-27）。この全比較は道具の枝の上で走らせたので、R60 の処理系の変更を含まない。R60 の変更を含む全比較は、計画どおり K10 の F-CLOSE で行う（[checks.md](checks.md) 第5節）。

K10 への申し送り:
- 01-02 の文法の表と生成した文法の整備（F2・F1 の情報）。
- E0474 の説明文に、値域の事実を外すことを一言足す（RV-R60.F2 の情報 1）。
- 新しいゴールデン `refinement-list-element` と `alias-mixed-missing-type` を、比較の新しい入力と元の診断の目録に入れるかの判断。
- 最終の C16 の照合。
- F-CLOSE の影響段に、段末のレビューの処置で変えた交換の書き出しも含める。R60.F1 で、効果の原子の符号（`crates/benitoite/tests/desugar_export/atom_order.rs`）を Lean の `Refinement.Atom.code` と同じ規則にした。
