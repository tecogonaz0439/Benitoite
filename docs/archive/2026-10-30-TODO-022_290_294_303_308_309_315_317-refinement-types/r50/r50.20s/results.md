# R50.20s 比較の道具の段別の補助（probe）のビルドの修正

2026-11-26。基準は `51d57833c94b569f881bcf1bc38f9716534a0970`、作業のブランチは `m014/r50.20s` である。ビルドと実行は intelmacmini（Linux x86_64、4 コア）で、比較の道具の Python の自己検査（実ビルドを伴わないもの）は m4macmini で行った。処理系（`crates/benitoite/src/`）は変えていない。

設計者の決定（F-CONN の後に直す。docs/todo には足さない）に従い、R50.20n の short で基準・修正後の両方で失敗した段別の補助（`tools/bench/compare/timing_probe.rs`）のビルドを直した。

## 原因

基準の処理系の release ビルドに対して、`build.py` と同じ指定で probe を `rustc` でコンパイルし、失敗の全文を再現した（17 の誤り）。原因は二つあり、どちらも probe 側が処理系の宣言の変化に追従していなかったことによる。

| 原因 | 誤り | 処理系の変更 |
|---|---|---|
| コア IR の `Program`（`ir/core_ir.rs`）に欄 `issuer_effects`（発行を持つ効果の名前）が加わった。probe の `irenv` は `CoreProgram` を構造体の式で作るので、欄の不足で失敗する | E0063（1 件） | `9b21ec49f3d0599f23c0bdefc58437e058453ec1`（2026-11-17、R30.05） |
| `refinterp/convert.rs` の変換の後ろに、篩の検査の参照側（`refine_check` と `mod refinement`）が加わった。`bridge_probe.py` は `convert.rs` の変換の部分を「`enum RefKey` から `#[cfg(test)] mod tests` の直前まで」として写すので、参照側も写る。参照側は `builtins::funcs::refinement`、`runtime::refine_check` の `Cursor`・`Scopes`・`evaluate_layer`・`keys_view` など、処理系の crate の内側だけに見える部品を使い、別の crate の probe からはコンパイルできない | E0603（5 件）と、それに伴う型の推論の失敗の E0614（10 件）・E0308（1 件） | `2b8931bac6d97f6c8f8e24c29ddb3c5230a79b40`（2026-11-18、R30.25） |

過去の比較の記録の `manifest.json` では、probe は `2026-11-17-633592aa-comparison` の after（`633592aaf`）まで成功し、`2026-11-17-a5782b3c-comparison` の after（`a5782b3c5`）から失敗している。`a5782b3c5` は一つ目の変更だけを含み、`922bfdd7b` 以降（R50.20n の基準 `00afbf01e` を含む）は両方を含む。

R50.20n の short で `bridge-shared-8` が「`timing_probe` の機能が無い」として測られなかったのも同じ原因である。`run.py` は状態ごとの `timing_probe` の機能を probe のビルドの成否で決め（`capabilities[state]['timing_probe']['supported'] = bool(build.get('probe'))`）、`bridge` は probe の中のモードなので、probe のビルドの失敗で `command=probe` の点がすべて除かれる。bridge だけの別の原因は無かった。

## 直した内容

| ファイル | 行（追加・削除） | 内容 |
|---|---|---|
| `tools/bench/compare/timing_probe.rs` | +4・−0 | `CoreProgram` の構築で、`--cfg benitoite_issuer_effects` がある場合だけ `issuer_effects` を空で初期化する |
| `tools/bench/compare/build.py` | +5・−1 | `probe_api` が archive の `Program` の宣言から `issuer_effects` の欄の有無を判定し、ある版だけに `--cfg benitoite_issuer_effects` を渡す。判定は `probe_api` に入り、probe のキャッシュの鍵にも入る（既存の `range_signatures` と同じ扱い） |
| `tools/bench/compare/bridge_probe.py` | +9・−2 | 変換の単位の終わりを、`pub(super) fn refine_check` の前（前に付く doc と属性の行を含めて外す）か `#[cfg(test)] mod tests` の前の早い方にする。参照側を持たない旧版は従来どおり。関数の途中の `import re` を先頭へ移した |
| `tools/bench/compare/test_compare.py` | +46・−0 | `issuer_effects` の判定と cfg の受け渡しの検査（`range_signatures` の検査と同じ形）と、変換の単位が参照側を含まないことの検査（`BridgeSourceTests`）を足した |
| `tools/bench/compare/README.md` | +5・−1 | `issuer_effects` の cfg と、bridge が参照側を写さないことを書き足した |

旧版との互換は、欄と参照側の有無を各版の archive の宣言から判定して保つ。呼び出し側の作業木の API では判定しない（README の既存の決まり）。

## 確かめた手順と結果

| 手順 | 場所 | コマンド | 終了状態 | 外側の時間 |
|---|---|---|---|---|
| 処理系の release ビルド（基準） | intelmacmini | `cargo build --release --locked -p benitoite --target-dir <作業用の target>`（`BENITOITE_DEV_IO_MODE=direct`） | 0 | 222 秒 |
| 直す前の probe のコンパイル | intelmacmini | `build.py` と同じ `rustc --edition=2024 -O timing_probe.rs --extern benitoite=… --extern serde_json=… -L dependency=… --cfg benitoite_range_index --cfg benitoite_range_signatures`（bridge の単位は `bridge_probe.prepare` で作成） | 1（17 の誤り。上の表） | 1 秒未満 |
| 直した後の probe のコンパイル | intelmacmini | 同上に `--cfg benitoite_issuer_effects` を加える | 0（警告は値の定義の未使用の 7 件だけ） | 3 秒 |
| probe の各モードの実行 | intelmacmini | 下の表 | すべて 0 | 各 1 秒未満 |
| 自己検査（実ビルドを伴わないもの） | m4macmini | `test_compare.py` と `test_scenarios.py` から `CommonProbeCompilationTests` を除いた 38 件 | 0（38 件成功。直す前は 37 件） | 3 秒 |
| 自己検査の実ビルド（`test_both_revisions_compile_through_the_common_builder`） | intelmacmini | `PYTHONPATH=tools/bench/compare python3 -m unittest -v test_compare.CommonProbeCompilationTests.test_both_revisions_compile_through_the_common_builder` | 0（1 件成功。下の段落） | 443 秒（下の「計画からのずれ」の失敗した一回目の 199 秒を除く） |

実ビルドの自己検査は、共通の `build.py` を通して三つの版（`c31e64b03`（0.0.9）、`612477578`（0.0.13 の期間）、基準 `51d57833c`）を archive からビルドし、各版の probe をコンパイルして、short の quick に含まれる `command=probe` の全点（`irenv` と `bridge`）と `bridge-shared-8`、縮小器の段別出力の専用の validator を、版ごとに一度ずつ実行して検査する。三つの版とも probe のビルドに成功した。各版に渡した cfg は、`c31e64b03` が無し、`612477578` が `benitoite_parser_pending`、`51d57833c` が `benitoite_parser_pending`・`benitoite_range_index`・`benitoite_range_signatures`・`benitoite_issuer_effects` であり、`issuer_effects` の欄を持たない旧版の構築は変わらない。

probe の各モードの出力の欄は次のとおりである。0.0.13 の期間の記録（`tools/bench/results/2026-11-17-633592aa-comparison/` の section の JSON）と比べ、`check` と `bridge` の欄は同じで、欠けた欄は無い。`stages`・`irenv` の欄は過去の short の記録に無いので、probe のソースが出す欄と、シナリオが求める欄（`codegen` の `vm_run`・`hole_lets`、`irenv` の `ir_check`・`ir_errors`・`sibling_rejected`）と照らした。

| モードと入力 | 出力の欄 |
|---|---|
| `irenv 0`、`irenv 1000` | `ir_check`・`ir_errors`（0）・`sibling_rejected`（1） |
| `bridge shared 8` | `bridge_to_heap`・`bridge_from_heap`・`bridge_time`・`unique_nodes`（9）・`edges`（16）・`heap_nodes`（9）・`observation`（7） |
| `bridge nodes 8`、`bridge empty 0` | 同上（nodes は 8・14・8、empty は 0・0・0） |
| `check`（`tools/bench/programs/fib.bnt`） | `load_parse`・`reparse`・`resolve`・`typeck`・`errors`（0） |
| `stages`（`fib.bnt`、引数 20） | 上の 5 欄に加え、`desugar`・`hole_lets`（27）・`ir_check`・`lower`・`codegen`・`vm_run`・`output`（`6765\n`。CLI の `run` と同じ） |

`allocated_bytes`・`peak_heap_bytes` は alloc-stats の構成の probe だけが出す。alloc-stats の構成のビルドは今回走らせていない（probe の該当箇所は `RunEnd.heap` の欄を読むだけで、今回の二つの原因に関わらない）。

## 計画からのずれ

- 自己検査の実ビルドの開始版 `6124775788579e60530f55fb85570f26ef7fa900`（2026-10-27）は、0.0.13 の公開で履歴をまとめたため、`san_benito` の祖先に無く、intelmacmini の倉庫にも無い。一回目は `c31e64b03` をビルドした後、この版の `git archive` が終了状態 128 で失敗した（199 秒）。手元の `m013/ba-decision` の枝を bundle にして intelmacmini の別の裸の倉庫へ取り込み、`GIT_ALTERNATE_OBJECT_DIRECTORIES` で読ませて自己検査を走らせた。全比較の担当の倉庫と作業木は変えていない。レビューの所見 7 で自己検査の版を祖先のタグへ替えたので、この手当ては要らなくなった（下の「レビューの所見の処置」）。
- 比較の本番（short・targets・full）は走らせていない。

## レビューの所見の処置

7a60fd16e のレビュー（オーケストレータ、2026-11-26）の所見を、同じブランチで直した。

| 所見 | 区分 | 処置 |
|---|---|---|
| 1. 止める印 `pub(super) fn refine_check` が見つからないと、黙って `mod tests` の前までに戻り、同じ失敗が気付かれずに再発する | 中・再現あり | 直した。`bridge_probe.prepare` は、切った後の単位に crate の内側だけの参照（`mod refinement`、`refine_check`、`crate::builtins::`、`crate::types::check_plan`）が残れば、単位を書かずに理由を返す。戻り値を `(path, hashes, reason)` にした。`build_all` は理由があれば rustc を呼ばずに `probe_unavailable` に記録し、CLI の比較を続ける。可視性を `pub(crate)` に、名前を `check_refinement` に変えた合成の入力で理由が返る試験と、`build_all` が rustc を呼ばずに理由を記録する試験を足した |
| 2. 印をファイルの先頭から探す | 軽 | 直した。`REFINE_START.search(source, start, end)` で変換の範囲に限った |
| 3. doc と属性の行を外す理由が書かれていない | 軽 | 直した。残すと後ろに付ける `compare_observe` にその doc と `#[inline(never)]` が付く、とコメントに書いた |
| 4. 参照側を持たない旧版の形の試験が無い | 軽 | 直した。`invalid_conversion` の直後に `mod tests` が来る形で `fn invalid_conversion` までが残る subTest を足した |
| 7. 自己検査の版 `612477578` と `706d7ca3d` が `san_benito` の祖先に無い | 中・再現あり | 直した。`612477578` を v0.0.12（`d0678ddb7`）に替えた。crates の中身は同じである（`git diff --stat` が空）。v0.0.13（`71512dfb9`）を四つ目の状態に足した。`706d7ca3d`（2026-10-24、6 回目の構文の変更の検討と決定を加えたコミット）は、区間の入力が区間の解析を入れる前の版の CLI でも受理されることを確かめるための版である。v0.0.11（`6ecc99967`）とは文書の 32 ファイルが違うだけで、crates・tools/bench・Cargo.lock は同じなので、v0.0.11 に替えた。四つのタグがすべて `san_benito` の祖先にあり、intelmacmini の倉庫にもあることを確かめた。控えの倉庫と bundle は消した |
| 8. README の写す範囲の決め方と、自己検査の版の数の記述が実装と合わない | 軽 | 直した。写す範囲の始まりと終わり、内側の参照が残った場合の扱い、自己検査の四つの版とそれぞれが確かめる性質を書いた |
| 9. probe のビルドの失敗が manifest の `unavailable_probes` にしか出ず、目立たない | 情報 | 入れた。`build_all` は状態ごとに `probe unavailable <構成>/<状態>: <理由>` を標準エラーに出す（2 行） |

各版の API の性質（`bridge_probe.py` と `build.py` が判定に使う宣言）は次のとおりである。

| 版 | session の変換 | 保留診断の引数 | `RangeIndex` | `range_signatures` | `issuer_effects` |
|---|---|---|---|---|---|
| v0.0.9 `c31e64b03` | 無 | 無 | 無 | 無 | 無 |
| v0.0.12 `d0678ddb7` | 有 | 有 | 無 | 無 | 無 |
| v0.0.13 `71512dfb9` | 有 | 有 | 有 | 有 | 無 |
| 基準 `51d57833c` | 有 | 有 | 有 | 有 | 有 |

### 所見の処置の後の確認

| 手順 | 場所 | コマンド | 終了状態 | 外側の時間 |
|---|---|---|---|---|
| 自己検査（実ビルドを伴わないもの） | m4macmini | `test_compare.py` と `test_scenarios.py` から `CommonProbeCompilationTests` を除いた 40 件 | 0（40 件成功） | 3 秒 |
| 自己検査の実ビルド（`CommonProbeCompilationTests` の 2 件）。控えの倉庫と `GIT_ALTERNATE_OBJECT_DIRECTORIES` なし | intelmacmini | `PYTHONPATH=tools/bench/compare python3 -m unittest -v test_compare.CommonProbeCompilationTests` | 0（2 件成功） | 627 秒 |

走らせる前に、intelmacmini の倉庫が `612477578` を持たないこと（`git cat-file` が失敗する）を確かめた。新しくビルドしたのは v0.0.11・v0.0.12・v0.0.13 の三つで、v0.0.9 と基準はキャッシュを使った。release ビルドは各 198〜203 秒だった。六つの版（前回の `612477578` を含む）とも probe のビルドに成功し、標準エラーの `probe unavailable` は 0 行だった。v0.0.13 に渡した cfg は `benitoite_parser_pending`・`benitoite_range_index`・`benitoite_range_signatures` であり、ほかの cfg がそろった状態で `benitoite_issuer_effects` を渡さない側も通った。区間の入力の検査（`test_interval_inputs_check_on_base_and_current_revision`）も v0.0.11 と基準の CLI で通った。

## 申し送り

- `scripts/check.sh` の分類と `scripts/check/test_policy.py` の対照は変えていない（新しい種類のファイルを足していない）。

## 処置の確認（2026-11-26、Claude のレビューア）

所見の 8 件はすべて閉じた（確認の対象 `12e7aa379`）。直しで入った点は軽 2 件・情報 1 件で、取り込みを妨げないと判断された。

| 点 | 処置 |
|---|---|
| 軽: 印を探す範囲を限ったことを確かめる試験が無い | 取りまとめが直した。`BridgeSourceTests` に、変換の範囲より前に同じ印がある合成の入力（`earlier-marker`）を足した。範囲の限定を外すと失敗することを確かめた |
| 軽: `test_both_revisions_compile_through_the_common_builder` の名前が、四つの版を通す今の中身と合わない | 見送る。名前は記録から引かれているので、改名は次に道具を直すときに参照と合わせて行う |
| 情報: `PRIVATE_REFERENCE` は名前の一覧なので、変換の部分のコメントに同じ語が入ると使える probe も使えないと判定する | そのままとする。判定は標準エラーと `probe_unavailable` に出るので見落としにくい |

直した後の実ビルドを伴わない自己検査（m4macmini、リポジトリの根から `PYTHONPATH=tools/bench/compare`）: 40 件 成功（足した場面は既存の試験の subTest）。

## 取り込みの後の作業末の検査

統合の枝 `m014/r50-f-int` の `0514e1829`（R50.20t と R50.20s の取り込みを含む）を intelmacmini の別の作業木で検査した。

| コマンド | 終了 | 外側の時間 | 備考 |
|---|---|---|---|
| `bash scripts/check.sh --level work --base 51d57833c94b569f881bcf1bc38f9716534a0970`（`CARGO_TARGET_DIR` を作業木の外に置いた一回目） | 1 | 179 秒 | `migrate_selftests` の `test_migrate.py` が作業木の `target/debug/examples/try_actions_inventory` を読むので、13 件が「ファイルが無い」で失敗した。起動の仕方の誤りで、変更の不具合ではない |
| 同じ（`CARGO_TARGET_DIR` なし） | 0 | 242 秒 | 選ばれた単位: `python_syntax`・`migrate_selftests`（`tools/bench/compare/README.md` の変更による）・`policy_selftest`（`scripts/check/formal_plan.py` の変更による） |
