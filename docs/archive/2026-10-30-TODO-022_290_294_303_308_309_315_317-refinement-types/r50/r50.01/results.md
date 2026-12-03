# R50.01 の結果

基準 B_WORK は `b354944cabb3e7bf19d61332c685e5440a32e814`。HEAD は基準と一致した。作業日は 2026-11-21 である。

変更は [formal_plan.py](../../../../../scripts/check/formal_plan.py) と本記録の新設である。台本に旧コマンドと段の対応、C14 の計画と C15・C16 の部分結果の照合・合成・読み戻し、`--self-test` を加えた。

## 完了条件

| 条件 | 実行と出力 |
|---|---|
| 元コマンドと新しい段の対応 | `python3 -B scripts/check/formal_plan.py --self-test`。既存のシェルを外部コマンドの捕捉下で実行した。`legacy commands: 44 direct invocations in order (argv, cwd, output directory)`。既定ビルド、各実行ファイルのビルド、独立交換8段、Rust の書き出し、範囲・区間、合流後の比較と最終読者、manifest の確認の直接起動が一致した。 |
| 2部分の順序・重複・鍵・件数 | 同じ自己検査。`merge and verify: 2 parts; 3 matched, 1 notComparable`。逆順に渡した部分を計画順に合成し、保存した集約を再計算した。`rejected gap: noncontiguous or empty interval`、`rejected overlap: noncontiguous or empty interval`、`rejected input duplicated across parts: duplicate input across parts`、`rejected duplicate part: selected parts: duplicate`、`rejected missing part: missing or extra part`、`rejected reversed input keys: part keys differs`、`rejected duplicate row: duplicate`、`rejected wrong row key: row keys differ`。 |
| 版差・報告の欠落・0件・誤った差分・SHA-256 破損・timeout の拒否 | 同じ自己検査。`rejected plan version: plan: unsupported version`、`rejected part version: part: unsupported version`、`rejected different plan: plan SHA-256 differs`、`rejected missing raw report: missing or misplaced artifact: report.json`、`rejected unrecorded report: part artifact inventory differs`、`rejected empty rows: part has zero rows`、`rejected zero counts: part counts differ`、`rejected wrong difference reason: unexpected reason`、`rejected wrong difference judgment: unexpected lean judgment`、`rejected wrong batch observation: unexpected batch`、`rejected extra difference: unapproved difference`、`rejected missing expected difference: approved difference not observed`、`rejected corrupt raw report: report.json: artifact size or SHA-256 differs`、`rejected timeout despite later success: unexpected timeout`。子の非ゼロ終了とシグナル、P1 違反も含め、負例は `negative cases: 27 refused`。 |
| 比較不能を一致件数から除く | 同じ自己検査。合成結果は一致3件・比較不能1件であった。一致件数に比較不能を加えた集約の読み戻しは `rejected notComparable counted as matched: merged result differs on read-back`。比較不能だけの部分は `rejected part with only notComparable rows: part has zero compared or verified rejection rows`。 |

O121 のうち、計画と部分結果を使った合成の局所検査を済ませた。六入口、独立交換、区間と VM の実比較は未実施である。改造全体で O121 を閉じるために R50.16〜.20 と F-LOCAL・F-CONN の証拠を要する。

## 局所検査

| コマンド | 終了と出力 |
|---|---|
| `python3 -B scripts/check/formal_plan.py --self-test` | 終了0、外側1.08秒。`legacy commands: 44 direct invocations in order (argv, cwd, output directory)`、`merge and verify: 2 parts; 3 matched, 1 notComparable`、`negative cases: 27 refused`。初回は Lean 実行ファイルの argv を絶対パスに展開して旧台本の相対パスと食い違い、次の実行では計画単位の必須欄 `dependsOn` を誤って拒否した。両方を修正し再確認した。 |
| `cargo build -p benitoite --all-targets` | Cargo は ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 2m 08s`` を出力した。実行後に zsh の読み取り専用変数 `status` に代入したため、外側のコマンドは終了1となり、Cargo の終了値は未記録である。実際の Cargo 起動は1回。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 29.36s``。 |
| `cargo fmt --all -- --check` | 終了0、出力なし。 |
| `bash -n scripts/check-formal.sh` | 終了0、出力なし。 |
| `cargo test -p benitoite --lib` | 未実施。Rust の変更は0件であり、sandbox の既知の失敗6件も今回の実行件数には含まれない。 |
| 作業末の work、sandbox 外・別機の試験、全比較 | 未実施。取りまとめの担当である。 |

Cargo のビルドと Clippy は `CARGO_NET_OFFLINE=true` で起動した。最大常駐量は計画上の非採取である。

指定された Rust の差分検査は以下のとおりである。該当行0件、`grep` は終了1であった。試験の外で理由を付す行も0件である。

```sh
git diff b354944cabb3e7bf19d61332c685e5440a32e814 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## 自己検査の作成時の関門

| 自己検査 | 観察可能な契約 | 捕まえる退行 | 既存の試験で捕まらない理由 | 本番に試験用の差し込み口を要するか |
|---|---|---|---|---|
| `_test_legacy_commands` | 段の対応表と、旧台本が直接起動するコマンドの順序、全 argv、作業ディレクトリ、書き出し先が一致する。 | 例えば view の網羅性比較、batch5 の兼用起動、区間の4書き出しの環境変数、最終 manifest の読み戻しが移行時に落ちる。 | 既存の台本の試験は旧入口の振る舞いを検査する。今回新設した段の対応表とは照合しない。 | 要しない。一時ディレクトリに写した実シェルを起動し、外部コマンドだけを記録用の実行ファイルに置き換える。期待するコマンド列は対応表、観測値は旧シェルの実行から得る。 |
| `_test_merge` と2部分の fixture | 固定計画と部分結果をファイルから読み、鍵、独立期待、報告とハッシュ、終了状態、集計を照合する。集約の読み戻しでも同じ条件を課す。 | 抜け・重複・並べ違い・0行、分類を保った判定の変更、欠けた報告や破損、子の失敗が後続の成功で消える処理、比較不能の一致件数への加算を捕まえる。 | 旧 manifest と個々の比較器は C14〜C16 の部分結果を合成しない。 | 要しない。本番の照合・合成と読み戻しの関数を一時ファイルに対して呼ぶ。鍵、期待、件数は fixture の定数で与える。 |

## 申し送り

- R50.17 は段の対応表を C13 の実入口へ接続する。現時点のコマンド捕捉は旧台本の直接起動が対象であり、`check_named.py` の内部から起動する `surfaceCheck` などの読者と At は最終読者の内側に残っている。実行時の失敗連鎖の保存、`budget-whole-inner` の600秒枠は実入口の接続時に確認する。
- R50.18・.18a は、各 reader の生報告から C16 の比較値・必須欄を再確認する処理と、元の入力在庫および独立期待の訂正台帳をつなぐ。今回の合成は部分結果に記録した判定と証拠ファイルの参照・バイト数・ハッシュを照合する。判定件数の `accepted` と `rejected` は両側で同じ判定の行を数え、比較の分類は別の件数として集計する。比較不能の fixture の期待と承認は試験の定数であり、段の受け入れに使う承認とは別である。
- 非ゼロの子の終了は今回の自己検査では拒否した。既定の拒否の非ゼロ終了を採用するには、後段の reader が実入口の退出契約と生報告を照合する必要がある。予算の timeout に対する J50-10 の個別承認を扱う経路は後段で確認する。今回の合成はすべての timeout を拒否する。
- 計画・部分結果・集約は v1 の欄を使った。ビルドで終了値を保存できなかった点を除き、指定からのずれはない。
