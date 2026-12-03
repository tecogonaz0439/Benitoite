# R50.18a の実装結果

基準 B_WORK と対象 HEAD は `5acdc3649e4765c6a3fdd8a1fd9782a091bedf61`、作業ブランチは `m014/r50.18a` である。初回の作業木に差分はなかった。二表の入力集合と静的判定を局所で照合し、C14 の準備で版・入力・訂正資料の食い違いを拒否するようにした。群 E の承認と実 corpus を用いた旧読者の照合が残る。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| [routing-manifest.json](../../../../../crates/benitoite/tests/desugar_export/routing-manifest.json) | corpus 19 を固定し、golden 40 件と、旧外部除外から復帰した 30 件の経路を記録した。 |
| [exchange-manifest.json](../../../../../crates/benitoite/tests/desugar_export/exchange-manifest.json) | 40 件の追加と 30 件の復帰を同じキーで記録した。プログラム網羅性 9 と独立網羅性 8 を現行の欄で固定した。取得関数の旧差に付いた作業 ID は意味を表す名前へ置き換えた。 |
| [formal_plan.py](../../../../../scripts/check/formal_plan.py) | `prepare` で交換の版、資料の入力と計画の区間・行のキー、差分台帳の基準と訂正の証拠を照合する。基準の期待ハッシュは、旧行をキーの正準 JSON 順に並べて計算する。現行の期待ハッシュは計画の順で計算する。 |
| [expected-diff.md](expected-diff.md)、本記録 | 版・起点・旧新の期待の根拠、初稿と訂正候補、局所検査を保存した。 |

交換文書と CLI の公開署名は従前の契約を用いた。比較で使う入力文書を実在庫として読み、比較の期待の値は独立の台帳に求める。差分の理由・証拠・承認を照合する。訂正には初稿からの連鎖、別の失敗の資料、入力の前後の参照、新しい承認を要求する。

## 完了条件と局所検査

コマンドの起点は `<repo>` とした。Rust の三つのコマンドには指定の `CARGO_TARGET_DIR=<共有の cargo-target>` と `CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true` を付けた。Lean は `<repo>/formal` で、指定のロック先を使い、`lakefile.toml` の `-M 12288` で実行した。最大常駐量は計画上の非採取である。

| 項目 | コマンドと結果 |
|---|---|
| 基準の Rust 全ターゲット | `cargo build -p benitoite --all-targets` 終了 0、`Finished dev profile … in 1m 08s`。 |
| 基準の Lean 既定ビルド | `LAKE_LOCK_DIR=<共有の locks> <指定の lake-locked.sh> codex-r50 build`。終了 0、`Build completed successfully (2752 jobs)`、ロック待ち 86 秒・ビルド 874 秒。 |
| Rust の lint と書式 | `cargo clippy -p benitoite --all-targets -- -D warnings` 終了 0、`Finished dev profile`、外側 59.61 秒。`cargo fmt --all -- --check` 終了 0、出力なし、15.99 秒。 |
| 経路表をソースから個別に照合 | `python3 -B <一時台本>/check_static.py routing` 終了 0、`old=1792 present=1832 golden=832 random=1000 added=40 removed=0 external-restored=30`、0.18 秒。入力集合の独立側は `check_named.py::discover_golden` と seed 0〜999 とした。 |
| 交換表をソースから個別に照合 | `python3 -B <一時台本>/check_static.py exchange` 終了 0、同じ件数、0.22 秒。表の `version=1`、corpus 19、表 10、プログラム網羅性 9、独立網羅性 8 を確認した。 |
| 旧 1,792 キーと期待の差 | `python3 -B <一時台本>/check_static.py cross` 終了 0、`cross: 1832 paired, 70 changed keys beyond version, 124 restored definitions`、0.22 秒。両表の除外・分類・網羅性の件数が一致する。版以外で値が変わった旧キーは外部の 30 件。説明のない入力行の差は 0 件。 |
| B6 の追跡 | `git ls-tree -r --name-only 9842ebe01 -- crates/benitoite/testdata` と `git diff --name-only 9842ebe01 HEAD -- <B6 の元ファイルと資料>`。終了各 0、`B6: 34 inputs, 122 files and sidecars, 0 changed/deleted`。B6 後の追加は 6 件。 |
| 独立期待の初稿と局所の再照合 | 40 件に `benitoite check --diagnostics=json` を各一回実行した初稿は `matched: 36, mismatched: 4`、照合終了 1、2.10 秒。規則と名前解決の順から訂正候補を作った後、`python3 -B <一時台本>/check_static.py cli --binary <指定の cargo-target>/debug/benitoite` 終了 0、`CLI: {'accepted': 41, 'rejected': 29}`、5.89 秒。対象は追加 40 件と外部 30 件。CLI は診断の符号列と退出を照合した。実 corpus の本体・網羅性の件数は、ソースから数えた期待である。承認済みの C14 訂正としての再実行は未実施。 |
| C14 の版不一致・欠け・増えた行と独立生成の負例 | `bash scripts/check-formal.sh --self-test` 終了 0、4.93 秒。下記の `prepare rejected …` と、既存の `prepare exports: 12 commands`、`negative cases: 36 refused`、`rejected missing expected difference: approved difference not observed` を確認した。 |
| 検査方針 | `python3 -B scripts/check/test_policy.py` 終了 0、`Ran 32 tests in 64.618s`、`OK`、外側 64.72 秒。 |
| 旧読者の入力の過不足の検査 | `python3 -B <一時台本>/check_static.py legacy-reader`。終了 0 は次の拒否を確認した対照の結果である。現行の書き手と同じく Rust 拒否のキーを三つの補助文書に空行として置く一入力で、`check_named.py::routing_entries` は `named-programs-coverage input coverage` を返した。0.11 秒。現行書き出しを用いた旧読者の成功は未実施。 |
| lib 全件、作業末の work、別機、全書き出し・全比較 | 未実施。Rust ソースに編集はない。work、別機、全比較は取りまとめの割り当てである。 |
| 本番の Rust の指定差分と空白 | 下記 `grep` は終了 1、該当行 0。`git diff --check` は終了 0。 |

```text
prepare rejected wrong-version: named-all-corpus.json: coverage exchange version differs from plan
prepare rejected missing-input: coverage-0000: prepared interval and input keys differ
prepare rejected duplicate-input: coverage inputs: duplicate ('coverage', 'integer-boundary')
prepare rejected extra-input: coverage: prepared parts do not cover the ordered inputs
prepare rejected unrecorded-change: expected-diff baseline SHA-256 differs
prepare rejected missing-draft: expected change: invalid fields
prepare rejected missing-failure: correction: invalid fields
prepare rejected unobserved-expectation: coverage-0000: prepared interval and input keys differ
```

```sh
git diff 5acdc3649e4765c6a3fdd8a1fd9782a091bedf61 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

基準の `formal_plan.py` に追加した局所試験と同じ小束を渡すと、版 9 の独立網羅性を受理し、試験は `prepare accepted wrong-version` を返した。候補は上の `coverage exchange version differs from plan` で拒否した。

### test-audit の作成時の関門

| 問い | 答え |
|---|---|
| どの契約を守るか | 準備は承認済みの行だけを実在庫のキーに結び、同じ版・順序・件数で凍結する。訂正前の期待、失敗と入力資料を保存する。 |
| どの退行を検出するか | 独立網羅性とプログラム網羅性の版の取り違え、入力の欠落・重複・過剰、存在しない入力の期待の受理、差分の理由や訂正資料の脱落。 |
| なぜ既存試験では届かないか | 既存の版の負例は比較用資料の読取りを、件数と差の負例は結合後の結果を検査していた。公開 `prepare` が空の凍結先へ進む前の拒否を確認する。 |
| 差し込み口が必要か | 外側の実行と書込み先だけを既存の自己検査で置き換える。実際の準備の関数、文書の読者、ハッシュ、キー照合を呼ぶ。本番の公開範囲を広げていない。 |

## O118 の監査

[指定の式と対照](../units.md#o118-の監査0518a1820) を用いた。`LC_ALL=C git grep -nE "$O118_PATTERN" <B_WORK> -- <対象>` と `LC_ALL=C rg -n -e "$O118_PATTERN" <対象>` を各全ファイルへ実行し、JSON のキーと値は復号して再走査した。対象は書き手、網羅性の書き出し、manifest と固定期待、比較台本、型検査・診断・区間の記録、Lean の交換・比較入口と試験で、追跡ファイル 486 件である。正例と負例を指定表の全件で照合した。今回は全件の交換出力と正式計画を生成していないので、それらの監査は未実施である。

| 観測 | 基準 | 候補 |
|---|---:|---:|
| 生ソースの一致行 | 1,028 | 1,036 |
| 復号 JSON の出現 | 227 | 235 |
| 復号 JSON の対象内の追跡 ID | 128 | 127 |
| 復号 JSON の対象外の一致 | 99 | 108 |

復号 JSON の対象内 127 出現は `refinement-cases.json` の義務 114、`interval/range-expectations.json` の由来 1、範囲 source・budget・対照の判断者 5、旧報告の `q11` 3、独立網羅性の旧入力鍵 `q3` 4 である。 `q11Paths` 等は追加で字面を調べた。これらの欄や値は既存の読者・書き手が参照する。 `V4` と `V6` は構成子、`l40-…`・`r41-…` 等は元のテストファイル名、`l70` は資料の出どころである。今回の元入力追加で増えた 10 出現は 5 ファイルのパスが二表に現れたもの。旧取得関数の `obligation` 値の `R10b` を意味名へ置き換え、説明に使っていた `P1` の略記 1 出現も除いた。旧読者の `KNOWN_PROGRAM_DESUGAR_DIFFERENCES` に残る作業 ID は編集範囲外である。O118 の閉鎖は未実施。

### 採取資料

| 資料 | バイト | SHA-256 |
|---|---:|---|
| 基準の O118 一致行 | 2,057,662 | `f38e8bd6cc729718b3eda559df1a846b584817f8a306b311b6a26022f1669aa5` |
| 候補の O118 一致行 | 2,016,584 | `cc71ce1991c5ecf7de2c2b7e04daba297138784fe194829bfbc4f96509e48c88` |
| 基準の復号 JSON の一致 | 44,982 | `61870b1539473c392409ab0447940fec55a7b52aa87a3a665aaa11fc375cae92` |
| 候補の復号 JSON の一致 | 46,763 | `a46e8e6e8a161d9e90cad2d38150d195cb4f6732fc3ef28d77bc4bdfea22029b` |
| 個別照合の一時台本 | 5,063 | `1bf1bc703fee687da7c87dfd18f9b8dd66397edfa51be316d673e852f5a96b95` |
| 監査の一時台本 | 2,781 | `63643792379ad97885241a7a0576d5abe408a027cb15bc94844bba7770847c41` |

## 残る検査と受け入れ

| 担当 | 残る手順・検査 | 見込み |
|---|---|---|
| 群 E の独立レビュー | 旧新の全変更行と、整形断片の初稿・4 件の失敗・同一の元資料・訂正理由を承認する。承認済みの C14 の `draft/corrections` を凍結して再実行する。 | 不明 |
| R50.18 | `check_named.py::routing_entries` と分割網羅性の既存の読者を、Rust 拒否にも空の補助行がある契約へ追随させる。空行の項目・順序と拒否の元ソースを照合する。現行の出力と全比較を用いて `programReports` の旧集計・準備拒否・既知差の取り扱いを確認する。 | 不明 |
| 取りまとめ | 作業末の work、候補の全書き出しと全比較、O118 の正式計画・出力の監査、群 E の受け入れ。 | 不明 |

既存の `programReports` の更新で独立の期待を確定できない行は、[差分台帳](expected-diff.md#旧集計を使う読者への引き渡し) のとおり申し送る。作業木の `target/` に置いたこの単位の一時資料を削除した。

## 作業末の work（取りまとめ）

基準は `5acdc3649e4765c6a3fdd8a1fd9782a091bedf61`（群 E の R50.16 系・R50-L.11・R50.17・R50.17a・R50-L.13・R50.17e を合わせた版）。手元の sandbox の外で実行した。先に同じ指定の `--dry-run` で選択を確かめた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 5acdc3649e4765c6a3fdd8a1fd9782a091bedf61 --test desugar_export` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally、policy_selftest |
| 終了状態と時間 | 終了 0、外側の時間 196 秒、`selected checks passed` |
| lib | `2140 passed; 0 failed; 34 ignored` |
| 統合試験 | `desugar_export` 94 passed（3 ignored）、失敗 0 |
| 記録 | 生のログ 209,773 バイト、SHA-256 `5397be19c4d6c09064ac118cd46686e23c928a7c82b401c6185082a2f2776e3d` |

manifest の変更行（golden 40 件の追加、旧外部除外 30 件の比較への復帰、整形専用の 4 件の訂正の候補）は、群 E のレビューが承認する。旧 `check_named.py` の空の補助行の拒否への追随は R50.18 が受け持つ。
