# K10.04 の結果

基準は `9aeb672dac0e10209adf88522bb459c50ae009df` である。CLI の試験と S10 の採取台本を実装し、Rust 側と独立照合を手元で確認した。重 1 の閉鎖には、別機で実 Lean の終端と負例を採取し、作業末の検査とレビューを行う必要がある。製品の Rust・Lean、利用者向けの CLI、診断、交換 JSON は変更していない。

## 停止理由

旧 S10 は `candidate: uint` を要求したが、K10.12 の実報告では照会計 24 件・終端応答計 24 件の候補はすべて三欄のオブジェクトだったため作業を止めた。取りまとめが [S10 の追記](../signatures.md#s10-の追記2026-11-28) で既存の候補オブジェクトと別欄の `priority: uint|null` を定めた。再開後は、その署名を使う。候補を `priority` に置き換えない。[単体の実報告](../k10.12/evidence/owned/formal-check.json) [project の実報告](../k10.12/evidence/project/formal-check.json)

## 変更と S10

統合試験の [設定対照と期待](../../../../../crates/benitoite/tests/fixtures/formal-check/) は、改造の保管後も試験から読める場所に置いた。以下の改造内の資料は当時の採取の入力と証拠である。

| ファイル | 変更 |
|---|---|
| [CLI の試験](../../../../../crates/benitoite/tests/cli_process/formal_check.rs) | `formal_check_exports_selected_body_limits` は通常の報告と実際の比較 CLI が子に渡した corpus を照合する。実 Lean の採取を起動する ignored テストは削除した。 |
| [設定対照](settings-methods/)・[独立した期待](expected.json) | [R70 の元入力](../../r70/r70.24/sources/settings-entry/) は編集せず、比較対象を追加した。入口と依存に同名で対象型の異なる実装メソッドを置き、入口から二つとも呼ぶ。照会を要しない `noQuery` も呼ぶ。 |
| [採取台本](replay.py) | 独立照合、実 CLI・単独と一括の Lean の終端、倍率 1 の終端、停止と証明書の拒否、S10 の JSONL の生成を行う。実 Lean の採取では取りまとめが台本を直接起動する。Rust だけのモードは S10 の完了行を生成しない。 |

| 入力・本体 | 出どころ | `productionLimit` | `comparisonLimit`（倍率 10） |
|---|---|---:|---:|
| `settings-entry` の `fixed` | 関数の属性 | 9,000 | 90,000 |
| 同じ入力の入口 `inherits` | 入口の設定 | 17,000 | 170,000 |
| 同じ入力の `Dep.Limits.inherits` | 製品の既定値 | 100,000 | 1,000,000 |
| `settings-methods` の入口 `Measure[Unit].measure` | 入口の設定 | 17,000 | 170,000 |
| 同じ入力の依存 `Measure[Boolean].measure` | 依存の設定 | 12,000 | 120,000 |

通常報告の入口・依存の値と出どころを元資料の期待に照合する。属性は関数名のソース位置で照合する。交換の本体の上限は corpus から読み、通常報告で確認した選択と元資料に別々に突き合わせる。上位辞書の単位は、実装と所有者が対応し属性・実効値がともに null の場合に限り、本体の表に含めない。実 Lean の単独と倍率 1 の報告では `scopeRuns`、比較の再検査と一括の報告では選んだ本体の位置も照合する。照会がないことを本体の欠落の理由にはしない。

S10 は元の候補オブジェクトを保存する。照会と応答は入口・ラウンド・位置・照会番号・候補・照会の文脈で照合し、発行時の `priority` を別欄へ写す。終端にしかない応答は行を残し、`priority:null` と理由を記す。応答器へ送らない内部判定の観測では、上限を記録して操作数と採用状態を null にする。候補を作れず照会がない観測は、元の報告と `withoutQuery` に残す。発行した照会への応答の欠落・重複は不合格にする。標準の固定上限・継承の照会は利用者の本体に混ぜず、その上限を別に検査する。

J-K10-8 (a) に従い、製品上限の超過は終端の操作数から再計算し、超過表と照合する。超過した応答の `used` と `unused` を保存し、製品上限内の証拠には数えない。超過だけで通常比較の一致の意味を変えない。倍率 1 の終端は比較用の応答表を渡さず別に採り、倍率 10 の採否から補わない。局所行では旧版の採否を採らないため、受理した比較は `currentOnly`、意図的な交換失敗は `notComparable` として理由を添える。

## 局所の検査

Cargo は `CARGO_TARGET_DIR=<tmp>/target`、`CARGO_INCREMENTAL=0`、`CARGO_NET_OFFLINE=true` を指定した。時間は外側の時間である。最大常駐量は割り当て外のため未取得。コマンドごとに 20 分で打ち切る設定を使い、超過はなかった。

| コマンド | 終了と結果 | 所要 |
|---|---|---:|
| `cargo build -p benitoite --features formal-exchange --bin benitoite` | 0。 | Cargo の表示 26.59 秒 |
| `cargo test -p benitoite --features formal-exchange --test cli_process formal_check::` | 0。3 件成功、実 Lean の 1 件は既定の無視。初回は試験の JSON の参照型の比較でコンパイルが止まり、参照同士を比較して再実行した。 | 起動用試験の削除前 6.96 秒 |
| `cargo test -p benitoite --lib typeck::` | 0。632 件成功、既定の無視 2 件。 | 86.72 秒 |
| `cargo test -p benitoite --lib pipeline::` | 0。24 件成功、既定の無視 6 件。 | 3.78 秒 |
| `cargo test -p benitoite --lib cli::` | 0。100 件成功。 | 2.58 秒 |
| `cargo test -p benitoite --test golden` | 101。946 入力の差は下記の通信依存 10 入力。Direct と Request とも `Operation not permitted (os error 1)`。参照インタプリタとの差分 296 件は一致。 | 88.81 秒 |
| `cargo test -p benitoite --test cli_process` | 0。78 件成功。 | 22.64 秒 |
| `cargo test -p benitoite --test test_command` | 0。57 件成功。 | 5.01 秒 |
| `cargo build -p benitoite --all-targets` | 0。 | 25.04 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。 | 19.82 秒 |
| `cargo test -p benitoite --features formal-exchange --example answer_proof_queries` | 0。18 件成功。 | 3.19 秒 |
| `cargo clippy -p benitoite --features formal-exchange --all-targets -- -D warnings` | 101。未変更の `wit_transfer_cost` が取り込む `pipeline.rs` の `check_reachable` が未使用。 | 19.77 秒 |
| 同じ clippy の `--example wit_transfer_cost` 指定／`--test cli_process` 指定 | example 単独は 101 で同じ診断。今回変更した CLI 試験だけは 0。 | 7.44 秒／0.13 秒 |
| `cargo fmt --all -- --check` | 0。 | 4.42 秒 |
| `python3 -B replay.py --rust-only --rust <formal-exchange 付きの benitoite> --output <新規の出力先>` | 0。二つの最終入力を通常報告・実 CLI の corpus に照合し、下記の変異はすべて意図した理由で拒否した。先行する実報告を読み、超過 8 件に採用・未使用があり、候補が照会発行時にない場合は優先度が null になることも確認した。Lean は起動していない。 | 約 2 秒 |
| 採取台本の構文・読込み、採取用シェルの `sh -n` | 0。 | 1 秒未満 |

通信依存の 10 入力はいずれも `testdata/network/` の下にある。 `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt`。既定 lib 全件は手元では実行していないため、そちらの通信依存試験は今回の失敗件数に含めない。

### 採取の起動用の試験を削除した後の再検査

実 Lean の採取は外部の実行ファイルと保存先を必要とする。入力の大きさで性質を確かめる長いテストには当たらず、環境変数を前提とする起動用の試験は Cargo の ignored テストに残さない。`run_ignored.py` と検査方針は変更していない。

| コマンド | 終了と結果 | 所要 |
|---|---|---:|
| `cargo test -p benitoite --features formal-exchange --test cli_process formal_check::` | 0。3 件成功、無視 0 件。試験バイナリの `formal_check:: --ignored --list` も 0 件。 | 7.01 秒 |
| `cargo test -p benitoite --test cli_process` | 0。78 件成功。 | 21.20 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。 | 0.24 秒 |
| `cargo fmt --all -- --check` | 0。 | 4.27 秒 |
| `python3 -B replay.py --rust-only --rust <formal-exchange 付きの benitoite> --output <新規の出力先>` | 0。両入力の独立照合と変異の拒否を再確認。 | 1.76 秒 |

### 作成時の関門と変異

| 対照 | 守る観察・捕まえる退行 | 既存の検査で届かない理由 |
|---|---|---|
| Rust の CLI と採取台本の独立照合 | 元資料と通常報告が正しいまま、書き出しと応答器が参照する照会と Lean の報告だけが一律 100,000／1,000,000 を使うと不一致になる。同名メソッドの所有者入替と `noQuery` 一件の欠落も拒否する。 | 通常報告の試験は交換を読まない。応答器と Lean の相互照合だけでは同じ誤値を使う場合を検出できない。 |
| 台本を直接起動する実 Lean の採取 | 同じ交換三文書で、受理、比較用上限での停止、証明書の操作数の拒否を区別する。比較の全体の補助値や、子の準備拒否を実終端の代わりに使わない。 | Rust だけの CLI 試験では Lean の再検査を行わず、先行試験は R70 の設定対照を読まない。 |

本番に試験用の公開範囲・フラグ・差し込み口を追加していない。Rust の本番コードは増減なし。基準から試験のファイルは 129 行増えた。取りまとめの確認を受けて、この単位で追加した実 Lean の起動用の試験を削除し、基準にあった試験は残した。この単位では不具合を直す本番の差分を作っていないため、修正の前後に代えて、正の corpus と実報告を読んでから写しに退行を入れた。100,000 の変異は corpus の元資料照合と、照会の元資料照合がそれぞれ拒否した。後者に渡す応答と Lean の報告は同じ誤った照会を参照する。所有者入替は所有者・本体の照合、欠落は全本体と期待の集合の照合で拒否した。三者の変異は照合台本の負例であり、Lean を実行した負例とは別である。

変更した試験と台本に `unwrap_or`、`=> true`、`continue`、`filter_map` はない。数値のない観測、固定標準、上位辞書の分類と検査は上記のとおりである。超過・停止・拒否の観測を捨てて合格にはしない。

## mpgz690edgew での実入口の検査

リポジトリの根で、取り込む状態と同じ実行ファイルを使う。`T` は Cargo の出力先、`O` は新規の出力先、`HEAD_ID` は検査する状態の完全なコミット ID である。未コミットの差分が残る場合はその一覧と指紋も保存する。各コマンドは 20 分で打ち切り、終了状態を残す。実 Lean の採取は外部の実行ファイルを必要とするため、長いテストの一括実行には含めない。取りまとめが通常の局所テストとは別に、台本を直接起動する。

```sh
T='<tmp>/target'
O='<tmp>/k10.04-evidence'
HEAD_ID='<検査する状態の完全なコミット ID>'
export CARGO_TARGET_DIR="$T" CARGO_INCREMENTAL=0
(cd formal && lake build surfaceCheck surfaceCheckAll)
cargo build --locked -p benitoite --features formal-exchange --bin benitoite --example answer_proof_queries
python3 -B docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10.04/replay.py \
  --rust "$T/debug/benitoite" --lean "$PWD/formal/.lake/build/bin" \
  --solver "$T/debug/examples/answer_proof_queries" --head "$HEAD_ID" --output "$O"
```

この実行では、各入力のディレクトリを `benitoite formal-check <directory> --lean-bin <採取用の子>` に渡す。子が実行するのは `surfaceCheck` で、引数と交換を保存する。さらに同じ交換三文書を `surfaceCheckAll` に渡し、倍率 1 の `surfaceCheck` は比較の応答表を渡さず実行する。Rust・Lean の道具の版も記録する。過去の K10.12 の二入力は再実行せず、今回の 2 入力と区別する。

| 条件 | 合格に必要な観測 |
|---|---|
| 2 入力の `original-multiplier-10` と `batch-multiplier-10` | 比較の終了 0、受理、`result.ok = true`、拒否証明書 0、比較上限の停止 0。倍率 1 の正常な終端と採否を別に保存する。改めた設定の入力では、製品上限を超えた採用と未使用を単独・一括でそれぞれ確認する。 |
| `comparison-stop` | 同じ corpus・照会・倍率で、採用された超過応答の位置に対する応答だけを正規の上限停止に差し替える。終了 1、`stage = failed`、理由 `comparisonStepsExhausted`、`result.ok = false`、該当の停止が一覧にあり、証明書の拒否は 0。探索量の測定ではなく、停止を一致に数えない実 Lean の再検査を確認する。 |
| `certificate-rejected` | 同じ交換で、採用された応答一件の申告操作数だけを 1 減らし、参照の指紋を更新する。終了 1、`stage = failed`、理由 `rejectedCertificates`、操作列との不一致で指定の証明書だけを拒否する。比較上限の停止は 0。元の `result.ok` を保存し、型の判定が真でも交換の完了には数えない。 |

採取が成功すれば `O/p1-acceptance.jsonl` に 6 行を生成する。参照のパスは `O` 相対である。 `executables.json`、各入力の `fixtures.json`、`limits-summary.json`、正負の終端とコマンドの記録を対応させて保存する。大きな交換の資料は大きさ・SHA-256 と保管先を残す。実入口が終了 0 でも、上限・候補・証明書を照合できなければ閉鎖に数えない。

## 計画との差と申し送り

| 残る工程 | 担当 | 見込み |
|---|---|---|
| 実 Lean の単独・一括、倍率 1、負例、S10 の採取 | mpgz690edgew の取りまとめ。上のコマンドと条件を使う。 | 短い試行から更新する |
| 既定 lib 全件・書き出しと網羅性の統合テスト・CLI・clippy・fmt 等の作業末検査、golden の通信 10 入力、レビュー・受け入れ | 取りまとめ。比較機能付き全対象 clippy の未使用関数は今回の変更外の失敗として切り分ける。製品変更はないため短い性能測定はない。 | 作業末の検査は既往約 13〜15 分。clippy の処置とレビュー待ちは不明 |
| J-K10-9 の 24 入力の取り直し | [K10.13 の最初の割り当て](../checks.md#j-k10-9-の再試行)。重 1 を閉じた版で、束縛型の書き出しを直す前に実行する。説明のつかない差や停止が出たら止めて設計者に諮る。この単位では元の台本を変更していない。 | 少数の入口から見積もる |

## 取りまとめの実行（mpgz690edgew、2026-11-28）

取りまとめは、統合の枝 `m014/k10-int` の `191e6ea3e49f7dd7eeb87e9562fdb9914cd9c13b`（K10.04 の `79cf2d57632b86d07794292101ec918e9c0f3889` を取り込んだ版）を、mpgz690edgew の Lean のビルド済みの作業ディレクトリと Rust 用の作業ディレクトリに取り出し、未コミットの差分のない状態で次を走らせた。上の「mpgz690edgew での実入口の検査」のコマンドを使い、Cargo の出力先は前の単位の target を使い回した（`CARGO_INCREMENTAL=0`、並列 4）。メモリは 24 GiB の上限の scope の中で走らせた。

| 実行 | 終了 | 所要（外側） |
|---|---|---:|
| `cargo build --locked -p benitoite --features formal-exchange --bin benitoite --example answer_proof_queries` | 0 | 32 秒 |
| `(cd formal && lake build surfaceCheck surfaceCheckAll)`（Lean は前の版から変わらず、再ビルドなし） | 0 | 1 秒未満 |
| `python3 -B …/k10.04/replay.py --rust … --lean … --solver … --head 191e6ea3e… --output …` | 0 | 17 秒 |
| `scripts/check.sh --level work --base 9aeb672dac0e10209adf88522bb459c50ae009df`（fmt・lint_default・lib_default・tests_related（全統合ターゲット）・source_rules・skill_generated・spec_tally） | 0。2,947 件成功、失敗 0 | 879 秒 |
| `cargo test --locked -p benitoite --features formal-exchange --test cli_process formal_check::`（作業末の検査は比較の機能のない構成なので、この試験を含まない） | 0。3 件成功 | 37 秒 |

採取の結果は [S10 の行](evidence/p1-acceptance.jsonl)（6 行、140,806 バイト、SHA-256 `9bc81a58dada400abc6b32d7ec2a5803ff8c18e3048669d20b13c8fc9a1b2eda`）である。道具の版と指紋は [executables.json](evidence/executables.json)、入力ごとの照合は `evidence/<入力>/` の `fixtures.json`・`limits-summary.json`・`expected.json`、比較と倍率 1 の終端の報告は同じ場所の `formal-check.json`・`production.json` に写した。生の交換・照会・応答・証明書（139 ファイル、計 30,829,200 バイト）は改造に写さず、[一覧](evidence/raw-manifest.txt)に SHA-256 と大きさを残した（保管は mpgz690edgew の作業用のディレクトリで、片付けのときに消える）。

| 入力 | 条件 | Lean | `result.ok` | 拒否の証明書 | 照会の上限 | 製品の上限の超過 | 分類 |
|---|---|---|---|---:|---:|---:|---|
| `settings-entry` | `original-multiplier-10` | accepted | 真 | 0 | 36 | 0 | currentOnly |
| `settings-entry` | `batch-multiplier-10` | accepted | 真 | 0 | 36 | 0 | currentOnly |
| `settings-methods` | `original-multiplier-10` | accepted | 真 | 0 | 60 | 4 | currentOnly |
| `settings-methods` | `batch-multiplier-10` | accepted | 真 | 0 | 60 | 4 | currentOnly |
| `settings-methods` | `comparison-stop` | unknown（`comparisonStepsExhausted`） | 偽 | 0 | 60 | 8 | notComparable |
| `settings-methods` | `certificate-rejected` | unknown（`rejectedCertificates`） | 真 | 1 | 60 | 4 | notComparable |

- 本体ごとの上限は、6 行の全ての本体で、元資料から作った期待と所有者・値・出どころが一致した（`comparison: "match"`）。照会のない `noQuery`、入口と依存の同名の実装メソッド（入口の `Measure[Unit].measure` が 17,000、依存の `Measure[Boolean].measure` が 12,000）を含む。
- 正の 4 行は受理・`result.ok` 真・拒否の証明書 0・比較の上限での停止 0 で、重 1 の閉鎖の条件を満たす。`settings-methods` の製品の上限を超えた応答 4 件は、J-K10-8 (a) に従い一致の意味を変えずに別に記録した。
- 倍率 1 の終端（`productionResultOk`）は、正の 4 行とも偽である。`settings-entry` は超過の応答が 0 件でも、`path [0,0,1]` で「型か証明書の検査の失敗」となった。この入口は比較の証明書の表を渡さないため、J-K10-8 (a) と S10 の記述のとおり記録だけとし、受理を求めない。K10.12 の二入力と同じ振る舞いである。
- 負例の 2 行は、停止を一致に数えず、証明書の拒否を交換の完了に数えなかった。

重 1 は、この実行で閉じたとする（レビューと受け入れは群 B の末にまとめて行う）。
