# D10 取り込み時の衝突解消と見出しの移行

D10 の開始時の HEAD は `ce73484b5bca9640e8ea1ac2c21cac91c68c2c5a`、取り込み元の `san_benito` と `MERGE_HEAD` は `3d3262f8d3c1cc016aa768f043fb08c6ba25d811` である。設計書の旧版に対する K10 の差分は、共通祖先 `892867ded68c41bc6e01e7f74708624a763f7159` との比較で求めた。作業木だけを編集し、Git のインデックス、参照、履歴は変更していない。

## 衝突の解消

| ファイル | 採った変更 |
|---|---|
| `crates/benitoite/src/pipeline.rs` | K10 の標準本体の到達可能性を調べる対照と `cfg(test)` を採り、02-05 の英語見出しを引いた |
| `crates/benitoite/src/typeck/context.rs` | K10 の交換用の束縛型、義務の出どころの照合、本体の宣言に応じた診断を採り、02-05 の参照を英語にした |
| `crates/benitoite/src/typeck/interval/flow/range.rs` | K10 の組み込み名と通常の呼び出しの扱いを採り、内部入力の英語見出しを引いた |
| `crates/benitoite/src/typeck/text.rs` | K10 の属性を指定できない宣言についての説明を採り、02-05 の英語見出しを引いた |
| `crates/benitoite/tests/desugar_export/exchange.rs` | K10 の `rangeParams` の収集と範囲の深さを採り、コメントを実際の処理と 07-04 の英語見出しに揃えた |
| `effort-ledger.md` | 両側の表と行を残した。両親の記録行が残り、同一行の重複がないことを照合した |
| `docs/design/01-spec/01-12-core-calculus.md` | 区間交換の版 3 と `rangeParams`、構成値の欄に対する七つの測度の簡約と `withProjection` を、旧版に追加された箇所へ訳して入れた |
| `docs/design/07-quality/07-04-formal-semantics.md` | 区間交換の読者・報告・全比較の接続、照会と再検査の射影の対応を、旧版の差分に従って移した |
| `formal/README.md` | 既存の英語見出しとアンカーを保ち、区間交換の版と必須欄について、旧版で更新された部分を英訳した |
| `formal/tests/test_range_exchange.py` | K10 の corpus 21 と table 10、および参照先の英語見出しを残した |
| `scripts/check.sh` | D10 の `heading_refs` と K10 の `python_syntax` の自動選択を両方残した。既存の見出し検査を `--include-lean` 付きで呼ぶ |
| `scripts/check/test_policy.py` | D10 の全章の入力と K10 の構文検査用入力を両方残した。既存の見出し検査の試験で、Lean の正しい参照を受理し、存在しない参照を拒否することも確認した |

01-12 と 07-04 の日本語版には、旧版で変わった箇所だけを反映した。07-03 は [区分 B の取り込み手順](B-category.md#取り込みのときの手順)に従って `heading_refs` の範囲と選択を両言語で記した。`docs/workflow/` の雛形は実行単位を列挙せず 07-03 を参照するため、差分は不要である。3 章とも英語版の blob SHA-1 と日本語版の訳元の印、見出しの数・水準・順序を照合した。交換の版 21 など、[K10 の引き渡し](../../../reviews/RV-K10.09-handling.md)で後の単位に分けた仕様の更新は含めていない。

## 見出しの参照

[見出しの移行器](../tools/migrate_heading_references.py)を `--apply` で実行し、自動で 856 件、残りの 59 件を現行の節に合わせて修正した。59 件には、一括置換の対象外だった複数行の引用と、「同」などで章番号を継いだ引用を含む。旧名が現行の節にない場合は、参照元が扱う規則を確かめた。例えば「部分適用」は 01-12 の `Calls`、「部分型と被覆」は同章の `Finite guides and independent checking`、「data の変性」は 02-05 の `Variance inference for data and records` を引く。

| 対象 | 自動 | 個別 | 計 |
|---|---:|---:|---:|
| Lean のコメント | 792 | 59 | 851 |
| Rust と Python のコメント・docstring | 64 | 0 | 64 |
| 計 | 856 | 59 | 915 |

[Lean の保留一覧](heading-lean-deferred.tsv)の全 800 件（置換先確定済み 759 件、要確認 41 件）を、パス・章・旧見出し・出現数で照合した。残りの 51 件は取り込み後に加わった参照である。変更した 402 個の Lean ファイルは、行コメントと入れ子を含むブロックコメントを除いたバイト列が移行前と一致した。今回の置換による `// spec:` 印、`.bnt`、`.formatted`、`.stderr` の変更はない。Lean を含めた `heading_refs` は 6,023 件を検査し、不一致は 0 件だった。

## 診断台帳

[区分 B の位置の更新手順](B-category.md#k10-の取り込み時に台帳の位置を揃える)で、入力の比較元を `c673e6e0fc48c30dbbacbf4e659f7518dbcae1c4`、移行後の入力の版を上記 D10 の HEAD、台帳の版を上記 `san_benito` とし、候補を生成した。すべての位置について、取り込み元と作業木で指すバイト列が一致することを確認した。K10 で新設または変更した入力 4 件は、取り込み元の先頭診断の符号とバイト範囲を保っている。

| 台帳 | 全行 | 位置の変更（`san_benito` 比） | 指紋の変更 |
|---|---:|---:|---:|
| `formal-fragment-rejections.json` | 32 | 16 | 0 |
| `formal-surface-expectations.json` | 524 | 379（ゴールデン 363、手書き台帳 16） | 延べ 422 参照、391 ファイル（手書き台帳を指す参照 32 件を含む） |

`_draft_surface_expectations()` は 523 行、未説明は 0 件であった。該当する台帳の行はいずれも独立起草と、鍵、比較区分、Rust と Lean の判定（診断符号・対象・位置を含む）、理由、`batch`、指紋が一致した。残りは独立起草に含まれない別承認の `budget-whole-inner` 1 行であり、行全体が不変である。全 524 行を承認済みの表として形式検証の実行器の独立期待の検査に渡し、受理された。

取り込み元と更新後の JSON を読み、配列順のまま全行を照合した。更新後の位置の `start`・`end`、証拠の `bytes`・`sha256` だけを取り込み元の値に戻すと、両台帳の全行が元と一致した。したがって鍵・判定・承認、証拠のパスや順序は不変である。全証拠のバイト数と SHA-256 は作業木のファイルからも再計算した。更新後の台帳の SHA-256 は手書き台帳が `7b3fd1340856502f449bad96a2c9606847634a61d687e8a02cee51d0cc463cc0`、期待台帳が `856d77a312ef03ac0c0e70698899674c03a3aa69862e327583b68318cf3848e1` である。

## 生成物と検査

`cargo run -p benitoite --example gen_skill` で生成し、診断の参照文書だけが変わった。これは D10 の HEAD との差分であり、取り込み時に用意された生成物からは変わらなかった。作業末の再生成照合で追加差分がないことも確かめた。

指定の `scripts/check.sh --level work --base ce73484b5ad1f8fdba4ac6c4e4669342a5c3cfa6` は、基準が存在しないため実行前に終了 3 となった。上記の実在する HEAD で自動選択を dry-run し、実行できる単位を名指しまたは個別実行した。作業木の検査を緩める変更はしていない。

| 検査 | 結果 |
|---|---|
| Rust の整形・既定構成の clippy、仮置きと `unsafe` の規約、生成 Skill の照合 | いずれも合格 |
| 仕様の印・完了条件の集計（`spec_tally`）と見出し検査（`heading_refs`） | 合格。未照合の仕様印・未記入の初回リリース版の完了条件・不明な見出しはいずれも 0 件 |
| 現役の Python の構文、許諾の一覧と Cargo の許諾検査 | いずれも合格 |
| 移行器の自己検査 | 6 件と 10 件が合格。試行動作の移行器には指定の Cargo 出力先でビルドした補助を渡した |
| Rust の単体試験 | 2,204 件合格、失敗 0 件。既定の ignored は 34 件、通信を要する 6 件は除外 |
| Rust の統合試験（ゴールデン以外） | 38 ターゲットで 700 件合格、既定の ignored は 13 件。`skill_examples` の HTTP 例 1 件だけは `Http.listen` のソケット操作が拒否された。同じ検査が読んだ残りの 62 例は合格。仕様の例 7 件、同梱 Skill の文書照合 8 件、交換の書き出し 117 件も合格 |
| ゴールデン | 実通信が必要な `testdata/network/` の 10 件を除き、952 ケースが合格。参照インタプリタとの比較は 296 件が一致 |
| Lean の既定ビルド（`formal_build`）と勧告（`advisories`） | 未実施。環境の制約で `lake` と通信を使わない |
| 検査方針の自己検査 | `ps` を使う `test_formal_plan_self_test` を除外。42 件が初回に合格。残る 1 件は一時 Git の `objects` の片付けで `Directory not empty` となったが、個別の再試行では合格 |
| Skill 評価器の自己検査 | 本物の CLI を指定したが、ループバックのサーバを起動する際にソケットの bind が拒否された。LLM を呼ぶ評価は行っていない |

静的検査は `--only fmt,lint_default,source_rules,skill_generated,spec_tally,heading_refs,python_syntax` と `--only licenses` で実行した。Rust の試験は `cargo test -p benitoite --lib --test '*' --no-run` でビルドし、その実行ファイルを使った。既定の lib からループバックを使う 6 件を、統合試験から実通信が必要なケースを除いた。ゴールデンは既存の `BENITOITE_GOLDEN_FILTER` で、`testdata/network/` 以外を分けて実行した。

作業木の衝突マーカーは 12 ファイルとも残っていない。Git は未解消の 12 パスを表示するが、インデックスは取りまとめが更新するためそのまま残した。

## 取りまとめの作業末の検査（2026-11-30）

コミット `e47538a61dc1fb45d2af3a66ef5161f02eb08901`、基準 `3d3262f8d3c1cc016aa768f043fb08c6ba25d811`（K10 を含む `san_benito`）。自動の分類が `scripts/check-heap.sh` と `scripts/release/licenses.sh` で止まったので、設計者の決定で自動の 18 単位から `heap_checks` を除いた（D10 の変更はこの二つとヒープの Rust の 17 ファイルでコメントだけ）。

| 単位 | 機械 | 結果 |
|---|---|---|
| fmt、lint_default、lint_heap、lib_default、tests_related（86 対象）、doc_default、source_rules、skill_generated、spec_tally、heading_refs、python_syntax | mpgz690edgew | 合格（893 秒の実行の一部） |
| migrate_selftests、skill_eval_selftest | mpgz690edgew | 一回目は cargo の出力先を移していたため道具が実行ファイルを見つけられず失敗。出力先を既定に戻し、CLI をビルドして合格 |
| licenses、advisories | m4macmini（`cargo-deny` がこの機械にだけある） | 合格。勧告は新しく 12 件（wasmtime 49.0.4 の RUSTSEC-2026-0422・0423・0424・0566〜0573、rustix 1.1.5 の RUSTSEC-2026-0486）。記録は `target/check-advisories/` の下 |
| policy_selftest、formal_build | mpgz690edgew | 合格（2,806 秒） |
| 公理の監査 | mpgz690edgew | `Benitoite axiom scan: 208680 constants; axioms: [propext, Classical.choice, Quot.sound]` |

レビューの処置（`9ff265989`）は文書と `formal/tests/*/README.md` だけで、`spec_coverage`・`heading_refs`・`spec_examples` を担当が手元で確かめた。
