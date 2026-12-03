# R50-L.11 の結果

2026-11-24。基準 B_WORK と HEAD は `8cfa96f4326542dfc0a6030a11f73c2702348afb`、ブランチは `m014/r50-l.11` である。C17 が求める定義・実装別の照会に Rust の応答器が対応しておらず、指定された編集範囲の外に変更が必要なため、実装に入る前に停止した。追加したファイルは本記録と [再現台本](reproduce_entry_rejection.py) の二つである。

## 停止した箇所

C2 は `basis.entry={mode,target,variant}` で入口を識別する。C17 は、末尾の照合を補正して照会の前提が変わる定義・実装について、別の `entry` で収集し、Rust の応答を読んで再検査するよう求めている。 [C2](../signatures.md#c2-観測される成功した問い合わせ)・[C17](../signatures.md#c17-lean-のバッチ入口)

Rust の `answer_proof_queries` が呼ぶ `Bundle::read` は、`mode="program"`、`target=null`、`variant="original"` の組だけを読む。この組と異なる入口は、束のハッシュや照会の前提を検査する前に拒否する。Lean 側で既定の上限、報告、分割を実装しても、この条件がある限り正規化後の照会に対する応答は得られない。異なる入口を未変換の入口名で発行すると、C2 が定める入口の同一性を失う。 [Rust の入口の検査](../../../../../crates/benitoite/tests/desugar_export/proof_queries.rs#L223)

## 再現と局所検査

コマンド中の `<r50-work>` は取りまとめ指定のロックと Cargo のビルド先の親、`<lean-tools>` は指定された `lake-locked.sh` の親である。全て作業木の根から実行した。

```sh
LAKE_LOCK_DIR=<r50-work>/locks <lean-tools>/lake-locked.sh codex-r50 build
LAKE_LOCK_DIR=<r50-work>/locks <lean-tools>/lake-locked.sh codex-r50 \
  env lean -M 12288 tests/CertificateScan.lean
CARGO_TARGET_DIR=<r50-work>/cargo-target CARGO_INCREMENTAL=0 cargo build \
  --offline --locked -p benitoite --features formal-exchange --example answer_proof_queries
/usr/bin/time -p python3 -B <改造>/r50/r50-l.11/reproduce_entry_rejection.py \
  formal/.lake/build/bin/surfaceCheck <r50-work>/cargo-target/debug/examples/answer_proof_queries
git diff 8cfa96f4326542dfc0a6030a11f73c2702348afb -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

再現台本は、既存の `certificate-scan/multi` を未変換の `surfaceCheck` に渡して C2 の照会を得る。`fn:1` の根 `[0,1]` と `ProbeInt` の根 `[1,0]` を選び、各 6 件の候補について同じ三文書と同じ照会行を応答器に渡す。対照の間で変える欄は `basis.entry` だけである。試行の値には `definition`、`implementation`、`normalized` を使った。C17 の文字列の確定や、正規化で照会の前提が変わる例の確認は未実施である。ソースの分岐から、試行した文字列以外でも、未変換の組と異なれば同じ箇所で拒否されると分かる。

| 実行 | 終了・出力 |
|---|---|
| 基準版の既定の Lean ビルド（lakefile の `-M 12288`） | 終了 0、`Build completed successfully (2752 jobs).`、`[lake-locked] wait=0s run=82s rc=0` |
| 基準版の照会・再検査の公理監査と C2 の検査 | 終了 0、`2477 declarations audited, no unexpected axioms or sorryAx`、`C2 duplicate=1, distinct candidates=2, same-candidate collisions rejected=2`、`[lake-locked] wait=0s run=2s rc=0` |
| 比較用機能付きの Rust 応答器のビルド | 終了 0、`` Finished `dev` profile [unoptimized + debuginfo] target(s) in 25.07s `` |
| 再現台本 | 終了 0。初回は外側 1.23 秒、既定の Lean ビルドの後は 1.83 秒。両回とも下記 4 行 |
| Rust のキャスト・パニックの差分検索 | 出力 0 行、`grep` 終了 1。Rust ソースの差分は 0 行 |

```text
definition: original entry exit=0 responses=6
definition: changed entry exit=1 answer_proof_queries: unsupported or invalid query entry definition
implementation: original entry exit=0 responses=6
implementation: changed entry exit=1 answer_proof_queries: unsupported or invalid query entry implementation
```

基準版の公理監査のうち、収集・再検査・コマンド入口の出力は次のとおりである。

```text
'Benitoite.Release.Refinement.Surface.CertificateScan.observe' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofAnswerData.read' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.ProofRecheck.run' depends on axioms: [propext, Classical.choice, Quot.sound]
'run' depends on axioms: [propext, Classical.choice, Quot.sound]
'main' depends on axioms: [propext, Classical.choice, Quot.sound]
```

常駐量は未取得（局所の再現は採取対象外）。再現用の三文書、照会・応答、報告は一時ディレクトリに生成し、台本の終了時に削除した。

## 完了条件の状態

| 条件 | 結果 |
|---|---|
| 二入口の `--proof-steps` と Header の優先、L.07a/b の比較用引数の統合、旧の省略形 | 未実施 |
| 三文書の鍵・順・余りの拒否、単独と 2 分割の判定の一致 | 未実施 |
| 未変換の実入口の判定、定義・実装別の型付けと必須判定、末尾の照合の補正を保持する C17 報告 | 未実施 |
| バッチの照会収集・応答・再検査、全定義と実装の鍵、再利用・追加照会の件数、前提が変わる正例と旧の表を付け替えた負例 | 未実施。前提として必要な Rust 側の入口の拒否を再現した |
| 除外・準備拒否・走査結果の欠落を含む `inputOutcomes` と入力キーの全件・一意性の照合 | 未実施 |
| 分類前の `check`、理由付きの未変換、分類が同じで判定が変わる対と欠落を C16 で終了 1 とする照合 | 未実施 |
| A-L（追加定義の `#print axioms`） | 未実施。Lean の追加定義は 0 件 |
| 作業末の work・全比較・sandbox の外の検査 | 未実施（取りまとめの割り当て） |

表層の推論・検査の生成元は変更していない。P1 の新規判定は未実施である。この再現で確認したのは C2 の入口識別子に対する応答器の拒否である。

## test-audit の作成時の関門

| 問い | `reproduce_entry_rejection.py` の答え |
|---|---|
| 守る境界は何か | 既存の Lean 実入口が書いた照会を Rust 応答器へ渡し、入口の識別子だけの変更が終了状態に与える影響を再現する |
| 捕まえる退行は何か | C17 の新しい入口を Lean が出しても、Rust が未変換の組しか受け付けなければ定義・実装別の応答が途切れる |
| 既存の試験で捕まらない理由は何か | C2/C3 の既存の一巡は未変換の `program/original` を使う。本台本は停止時の診断を保存する台本であり、恒久の試験には登録していない |
| 試験用の差し込み口が要るか | 要らない。既存の二つの実行ファイルと固定入力を使う |

## 取りまとめへの申し送り

再開に必要なのは、`crates/benitoite/tests/desugar_export/proof_queries.rs` の C2 読者を編集範囲に含めるか、並行の Rust 担当にその変更を割り当てて結果を受け渡すことである。未変換と正規化後の入口を識別した上で、正規化対象が元の入力内にあり、照会の根が対象の定義・実装に属することを照合できる形にする。入口の識別子は Rust と Lean で揃える。C2 の文書の欄と CLI の引数を増やす必要は、この拒否の調査では確認していない。

## 編集範囲の追加後の結果

取りまとめが C2 の Rust 読者とその試験を編集範囲に加えた。同じ B_WORK から作業を再開し、局所の完了条件を確認した。

| ファイル | 変更 |
|---|---|
| `formal/Benitoite/Exchange/CheckInput.lean` | `prepareWithProofSteps` を追加した。継承値を準備時に設定し、Header の明示値と標準本体の固定上限を保つ |
| `formal/SurfaceCheck/Main.lean` | 比較用と通常の入口で末尾の `--proof-steps` を共通に読み、報告に有効な既定値を出す。未変換プログラムの判定は `result` に保持する |
| `formal/SurfaceCheck/Batch.lean` | 報告を版 2 にした。全入力の状態、分類前の `check`、末尾照合の補正前の診断と位置を記録する。定義・実装の元の位置を使って、正規化後の照会、応答と再検査の索引、採用した表を出す |
| `crates/benitoite/tests/desugar_export/proof_queries.rs` | C2 の対象を元の入力から解決し、照会本体と依存先のパスを調べる。既存の Header と継承上限の照合を経て C3 を返す |
| [check_entries.py](check_entries.py)、[check_c16.py](check_c16.py)、[Axioms.lean](Axioms.lean) | 局所の実入口、C16 の固定期待との照合、公理監査の再現手順 |

C2 の `basis.entry` は `program/null/original`、`definition/<関数鍵>/normalized`、`implementation/<実装鍵>/normalized` の三形とした。後ろの二形の対象は corpus 内の利用者の定義と実装である。照会本体と依存先のパスは、元の並びの定義位置または実装・メソッド位置を指す。三文書のハッシュ、C2/C3 の欄、CLI の引数は C17 の定めを使う。

バッチの応答の管理は `SurfaceCheck.Batch` に置き、既存の C2 の符号化、C3 の復号・再生、表への追加を使った。走査時には対象の本体を選び、名前一覧と元の位置を維持する。対象の外について走査器が返す本体未指定の報告を照合し、対象外の位置で別のエラーが出れば失敗する。採用した表で型付けと必須判定をやり直し、採用された候補の照会内容も照合する。

元の応答は、未変換の収集を再現して C3 の文書と証明書を検証する。候補、位置、番号、符号化前後の前提・ゴール・sort、操作上限が一致した行を再利用する。未変換の全プログラム判定は単独入口の `result` を読む。C2 の走査を再現する際に、この全プログラム判定を再実行する工程は設けていない。

### 局所の完了条件

| 条件 | 結果 |
|---|---|
| `--proof-steps` と Header の優先、旧の省略形 | 両入口で既定 4,096 と指定 6,000 を確認した。既定を省略した呼出しと 4,096 を明示した呼出しのバッチ判定が一致した。C2 は Header が 17 の本体に比較上限 170、継承が 6,000 の本体に比較上限 60,000 を出した。不正な指定を両入口で各 5 件、終了 2 で拒否した |
| 三文書と分割 | 鍵違い、並び違い、余分な sidecar の行、重複 corpus 鍵を拒否した。三入力の全体と 2 分割で、単独入口の三判定、バッチの六つの本体鍵と判定、末尾補正 1 件が一致した |
| 入力キーごとの結果 | `checked`、`excluded`、`preparationFailed`、`notReached` を固定対照で確認した。出力された入力鍵と予定鍵を順序付きで照合し、各鍵は一度だけ現れた。空の部分は終了 1。未変換の本体には理由と `check=null` があり、理由が空の場合は準備を拒否した |
| 分類前の判定と必須判定 | 型付けの拒否の位置・理由を保持した。既存の固定例 `range-budget/fn:21` では単独・バッチとも必須判定を拒否し、バッチの `check` は `requiredCheck`、`E0519`、先行順 0、`budgetExceeded` であった |
| 定義・実装別の C2 と C3 | 定義 `fn:1` と実装 `ProbeInt` の応答が各 6 件得られ、それぞれの応答を読んだバッチで両方を受理した。対象不存在、照会の根違い、依存先の根違いを各入口で終了 1 とした |
| 前提の変化、再利用、追加照会 | `certificate-scan/changed` の未変換プログラムは、証明書なしで拒否し、Rust の応答の後に単独入口で受理した。バッチは元の 12 行から同一文脈の候補 6 行の応答を再利用し、6 行を追加で照会した。バッチの最終表には採用された証明書が 2 件あり、末尾補正後の本体を受理した。元の照会文書の入口だけを正規化後へ付け替えた対照は、再計算した文書との不一致で終了 1 |
| C16 の失敗伝播 | `outOfScope` と `lazyRestriction` の固定期待は終了 0。分類を固定したままの新規拒否・打切り、理由・位置・符号の変更、判定の null 化・欄の欠落・行の欠落は、既存の照合器で各分類 7 件すべて終了 1 |
| 既定の Lean ビルドと A-L | 2,752 ジョブ、終了 0。`sorry` の警告は 0 件。416 宣言の公理監査で想定外の公理と `sorryAx` は 0 件 |
| Rust の検査 | fmt、通常構成と `formal-exchange` を有効にした clippy、応答器の試験 2 件が終了 0。`desugar_export` は 91 件成功、3 件 ignored。`lib` は 2,133 件成功、34 件 ignored、HTTP 6 件は sandbox の既知の失敗 |
| 作業末の work、別機、全比較 | 未実施（取りまとめの割り当て）。手書きの交換対照は、本番の Rust ソースの受理を根拠にした P1 の新規判定には用いていない |

`changed` では、末尾の `match` の腕が `with` の内側から返る。補正前の部分型の照会の根は `[0,0,1,0,20]`、補正後の根は `[0,0,1,0,1,0,0,20]` である。優先度 0 の元の sort は `[integer,integer]` で、前提の一つは `0 < var 1`。補正後は `[integer,unit,integer]` と `0 < var 2` になった。返す値の照会 `[0,0,1,0,1,0,0,1,0,0]` は文脈が一致し、再利用した。固定入力と独立期待は [check_entries.py](check_entries.py) に保存した。

### コマンドと出力

作業木の根で実行した。下記の `D` はこの単位のディレクトリ、`L` は `formal/.lake/build/bin`、`R` は `<r50-work>/cargo-target/debug/examples/answer_proof_queries` である。Cargo は全て `CARGO_TARGET_DIR=<r50-work>/cargo-target CARGO_INCREMENTAL=0` を付けた。Lean のビルドは指定されたロックで実行した。

```sh
LAKE_LOCK_DIR=<r50-work>/locks <lean-tools>/lake-locked.sh codex-r50 build
LAKE_LOCK_DIR=<r50-work>/locks <lean-tools>/lake-locked.sh codex-r50 \
  env lean -M 12288 "../$D/Axioms.lean"
python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check
/usr/bin/time -p python3 -B "$D/check_entries.py" "$L/surfaceCheck" "$L/surfaceCheckAll" "$R"
python3 -B "$D/check_c16.py"
/usr/bin/time -p python3 -B formal/tests/test_certificate_scan.py
/usr/bin/time -p python3 -B formal/tests/test_proof_recheck.py "$L/surfaceCheck"

cargo fmt --all -- --check
cargo clippy --offline --locked -p benitoite --lib --test desugar_export -- -D warnings
cargo clippy --offline --locked -p benitoite --features formal-exchange \
  --lib --example answer_proof_queries --test desugar_export -- -D warnings
cargo test --offline --locked -p benitoite --features formal-exchange --example answer_proof_queries
cargo build --offline --locked -p benitoite --features formal-exchange --example answer_proof_queries
CARGO_PROFILE_TEST_DEBUG=1 cargo test --offline --locked --no-fail-fast -p benitoite --lib --test desugar_export
git diff --check 8cfa96f4326542dfc0a6030a11f73c2702348afb
```

| 実行 | 終了・出力 |
|---|---|
| 最終の既定ビルド | 終了 0、`Build completed successfully (2752 jobs).`、`[lake-locked] wait=0s run=5s rc=0` |
| A-L | 終了 0、`416 preparation and C17 definitions audited, no unexpected axioms or sorryAx`、`[lake-locked] wait=0s run=1s rc=0` |
| 走査の生成物の照合 | 終了 0、出力なし |
| C2/C17 の局所対照 | 終了 0、外側 19.65 秒。下記 9 行 |
| C16 の局所対照 | 台本は終了 0。子の終了 0 が 2、終了 1 が 14 |
| 既存の照会の検査 | 終了 0、外側 10.99 秒。`C17 invalid argument forms rejected=4`、`all expected C2 and strict-entry outcomes reached` |
| 既存の再検査の正負例 | 終了 0、外側 20.37 秒。`strict-positive: exit=0`、`strict-negative: exit=1`、`no-progress: exit=1`、`bad-hash: exit=2` |
| Rust fmt と clippy | すべて終了 0。clippy は通常構成 9.68 秒、比較機能付き 0.30 秒 |
| 比較機能付きの応答器のビルド・試験 | 終了 0。ビルド 0.96 秒。`test result: ok. 2 passed; 0 failed; 0 ignored` |
| Rust lib と `desugar_export` の再実行 | コマンドは終了 101。`lib` は `2117 passed` の初回から `2133 passed; 6 failed; 34 ignored`（99.47 秒）まで回復した。残る 6 件は `runtime::io::http::tests` による通信の `Operation not permitted`。 `desugar_export` は `91 passed; 0 failed; 3 ignored`（18.07 秒） |
| 差分検査 | `git diff --check` は終了 0。前節と同じ Rust 本体の `git diff ... | grep -E` は終了 1、出力 0 行 |

```text
C17 whole / two parts: 3 single verdicts; 6 body keys; 1 tail replacement
C17 default and explicit steps: 4096/6000; 5 invalid forms per entry
C17 sidecars: wrong key, order, surplus and duplicate rejected; empty part failed
C17 unconverted: reason and null check preserved; missing reason refused
C2 target reading: 6 definition and 6 implementation answers; 6 invalid targets/paths rejected
C17 separate entries: definition and implementation both rechecked using their own answers
C17 proof chain: 12 original queries; 6 reused candidate answers, 6 additional queries; accepted with 2 certificates
C17 old context reattached under normalized entry: rejected, exit 1
C17 required check: E0519 at fn:21 preorder 0, budgetExceeded
```

Rust の初回は通常の試験プロファイルで `--lib --test desugar_export` を指定した。別の作業木でコンパイルした実行ファイルが共有のビルド先から選ばれ、`lib` の 23 件が失敗した。別起動の `--test desugar_export` は同じ理由で 44 件失敗した。試験時のマニフェストの絶対パスが別の作業木を指すことは、実行ファイルの文字列で確認した。デバッグ情報の設定を `CARGO_PROFILE_TEST_DEBUG=1` とし、同じビルド先で成果物を作り直した。最終の `lib` の 6 件は HTTP の sandbox の既知の失敗である。外での試験は未実施。常駐量は未取得（局所検査は採取対象外）。

| 生記録 | バイト数 | SHA-256 |
|---|---:|---|
| 最終の既定の Lean ビルド | 391697 | `a334702b8fa341e29a35d5d8ada11f8192e17e5ffd5d5531b026e07c1fab26cb` |
| 最終の A-L | 43640 | `e73052c2b49ce0fd65ef02cb77c8a3192c07281c93bbdef5124a10b784b3b6f9` |
| C2/C17 の局所対照 | 762 | `9af4d2c69f1b049ab801cb69d178cc15e8fdba6f10f58e8fe6b839cbc708e483` |
| Rust lib・`desugar_export` の再実行 | 209156 | `1a62c08c93c69b8f7781499c66c69d2ff13eb20f10d2968389bde58571785ba9` |

### test-audit の作成時の関門

| 固定対照 | 守る観察可能な契約 | 捕まえる退行 | 既存の試験で捕まらない理由 | 試験専用の差し込み口 |
|---|---|---|---|---|
| `split_and_reader` | 両 CLI の上限、文書の鍵の照合、分割の判定、入力状態、未変換の理由 | 上限の無視、鍵の欠落・重複、準備失敗の成功扱い、理由の省略 | L.07a/b の比較は単独入口を対象とする。旧バッチ報告には入力別の状態がない | なし |
| `c2_targets` と `paired_targets` | 定義・実装別の C2/C3 の応答、対象と依存先の照合、実際の採否 | 未変換の入口しか読まない、別の本体の鍵に応答する、実装の応答を再検査時に参照しない | 既存の C3 応答は `program/original` を取る。基準版で定義・実装別の入口を拒否することは前節の再現で確認した | なし |
| `proof_chain` | 末尾の照合の補正前後の判定と、同一文脈に限った証明書の再利用 | 位置または前提が異なる旧証明書を再利用する、追加照会を取り落とす | 未変換の中の回間の変化を扱う既存試験には、末尾補正と別入口にまたがる応答がない | なし |
| `required_check` | 必須判定の段・符号・位置・理由をバッチの `check` に残す | 既存の型付けエラーの形への変換で先行順や E0519 が欠ける | 既存の負例のバッチ観測は `error.reason` を読む。追加欄の完全性は確認できない | なし |
| `check_c16.py` の分類固定の対 | C16 の固定期待と、生の判定・診断が変わった行の失敗伝播 | 同じ分類の拒否、打切り、欄・行の欠落を一致にする | 既存の自己検査は分類と変換できない名前の違いを確認する。各分類での下の判定・診断の変更と欠落を個別には扱わない | なし。既存の C16 の照合関数を固定された入力と期待で実行した |

### R50.17・R50.18 への引き渡し

| 引き渡し | 残りの作業 | 所要 |
|---|---|---|
| R50.17 | 同じ部分の三文書と予算で未変換の照会・応答を作り、バッチの `ANSWER_INDEX` に未変換の run と正規化後の必要な run を置く。各 run の `rounds` は空または一回分ずつ出力される。追加の応答を得た再実行時には、それまでの回と合わせて索引を作る。再現の手順は [check_entries.py](check_entries.py) の `proof_chain` | 不明（取りまとめの割り当て） |
| R50.18 | バッチ v2 の `tailMatchNormalized`、`tailMatchPaths`、`tailMatchAgrees` などを旧 q11 の意味から対応付ける。未変換では対象名・変換不能の理由を生報告から読む。`unconvertiblePrims` は実際に特定した組込みの名前の列であり、未変換の理由だけがある場合は空である。現在の C16 の試作読者には `check=null` で組込み名を要求する分岐がある。理由と対象名を落とさずに照合する箇所を .18 に渡す。分類固定の負例は [check_c16.py](check_c16.py) | 不明（取りまとめの割り当て） |
| 取りまとめ | sandbox の外の HTTP 6 件を含む work と、群の比較・レビュー・受け入れ | 不明（取りまとめの割り当て） |

### 変更した準備と入口への `#print axioms`

追加した関数と署名を変えた補助関数の出力を示す。生成した補助宣言を含む 416 宣言は [Axioms.lean](Axioms.lean) で監査した。

```text
'Benitoite.Exchange.CheckInput.prepareWithProofSteps' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareCanonical' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.Benitoite.Exchange.CheckInput.0.Benitoite.Exchange.CheckInput.prepareCheckedParts' depends on axioms: [propext, Classical.choice, Quot.sound]
'SurfaceCheck.Batch.run' depends on axioms: [propext, Classical.choice, Quot.sound]
'run' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.outcomeJson' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.record' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.recordStandard' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.normalizeBodies' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.coverError' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.Target.name' does not depend on any axioms
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.Target.kind' does not depend on any axioms
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.Target.path' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.Target.entry' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.Target.check' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.legacyResult' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.checkJson' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.recordBody' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.recordOutside' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.sameOccurrence' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.replaySource' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.scan' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.scanAnswers' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.occurrenceFields' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.removeResolved' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.changedContexts' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.refresh' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.advance' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.responseRow' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.rejectReason' does not depend on any axioms
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.overLimit' does not depend on any axioms
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.adoptObservation' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.tables' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.selectUses' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.finishExchange' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.positiveLimit' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.parseOptions' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.ExchangeIO.basis' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.newExchangeIO' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.ExchangeIO.read' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.indexRun' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.ExchangeIO.write' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.writeIndex' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.originalAnswers' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.borrowAnswers' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.checkExchange' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.inputOutcome' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.checkInput' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.runV19' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Main.0.splitProofSteps' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Main.0.runQueries' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## 作業末の work（取りまとめ）

基準は `8cfa96f4326542dfc0a6030a11f73c2702348afb`（群 D の受け入れ）。手元の sandbox の外で実行した（lib の HTTP の試験を含めるため）。先に同じ指定の `--dry-run` で選択を確かめた。`CARGO_INCREMENTAL=0` を付けた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 8cfa96f4326542dfc0a6030a11f73c2702348afb --test desugar_export` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally、formal_build |
| 終了状態と時間 | 終了 0、外側の時間 275 秒、`selected checks passed` |
| lib | `2140 passed; 0 failed; 34 ignored` |
| 統合試験 | `desugar_export` `93 passed; 0 failed; 3 ignored` |
| 記録 | 生のログ 209,768 バイト、SHA-256 `2cb8b7f1956d09650e0df3f60db6daf5072db1f262bcc717eaea4c22ea11fc30` |

取りまとめの判断で、Rust の応答器の C2 読者（`proof_queries.rs` の `Bundle::read`）を編集範囲に加えた。

## レビューの処置

作業の基準は `52e2c284c9e1bc97904569d220872a97e56d6bf5`、既定のバッチの比較対象は親の `8cfa96f4326542dfc0a6030a11f73c2702348afb` である。[独立レビュー](../../reviews/RV-R50-L.11.md)

| 所見 | 処置 |
|---|---|
| 中-1 | `prepareWithProofSteps` は `prepareCanonical` で準備した後、検査入力に `CertificateScan.withInheritedLimit` を適用する。`inheritedPreparation` がこの関係を示す。`inheritedRecheck` はこの関係と `proofRecheck_sound` から再検査の健全性を示す。`inheritedStrict` は `checkProgramAccepted_sound` から、証明書交換を伴わない実入口の健全性を示す。三つの言明を保って公開定理として既定ビルドの `Benitoite.Exchange.ProofRecheckSound` に移した。[Axioms.lean](Axioms.lean) では三つの公理依存を表示する |
| 中-2 | バッチは `used`・`unused`・`undetermined` のいずれでも再利用した行を `proofExchange.responses` の回 0 に保存する。C16 の `proved` と `used` の集計には回 0 を含める。C17 の決定に従い、件数専用の欄は追加しない。`proof_chain` は回 0 の応答行数と、回 1 以降に発行した C2 文書の `queryRows` の行数を、それぞれ独立の期待値 6 と照合する。各回の `used` 1 行も確かめる |
| 中-3 | 現役の Python の読者と自己検査を `tailMatch*` に揃えた。`check_named.py` は固定された旧 manifest の件数と診断を v2 に写して比較する。既存の型付けの拒否を段・位置・理由に写し、必須判定の行には独立の v2 期待を要求する。manifest 自体と過去の記録に付属する台本はその版を指す。親と現行の固定入力の比較台本は [check_default_parity.py](check_default_parity.py) に置いた |
| 軽-1 | `tailMatchOriginalError` は旧欄と同じ意味に戻した。補正があった通常の定義についてのみ、補正前の型付けの結果の `path`・`reason` または null を保持する。現在の判定は別の `check` に保持する |
| 軽-2 | 必須判定の `location.path` を本体の位置に揃えた。通常の定義は `[0,i,1]`、メソッドは `[1,i,1,j]`、`location.index` はその本体の先行順である。固定入力 `fn:21` で `[0,0,1]` と先行順 0 を照合した |
| 軽-3 | 後述の終了値と判定の読み方を R50.17・R50.18 に渡す |
| 軽-4 | R50.17 に渡す。同じ path・index・候補で sort または上限だけが異なる元の応答を使い、再利用に入らず追加照会となる固定対照を置く。現行の前提が変わる対照では、照会の位置も変わる |
| 軽-5 | [reproduce_entry_rejection.py](reproduce_entry_rejection.py) は、現行の Rust 応答器で両入口とも各 6 行の同じ答えを返すことを確認する。基準版の拒否は前節の履歴である。対象内の照会の内容は、Lean の再検査が再計算して元の文脈との差を拒否する |
| 軽-6 | [check_c16.py](check_c16.py) に、二行の一方だけが欠け `row keys differ` となる対照を各分類に追加した。バッチの `counts.outOfScope` は `category="outOfScope"` と `category="unconverted"` の和である。後者は対象名・理由付きで `check=null` を持つ。入力の `excludedInputs` はこの和と別に数える |
| 情報-1 | 固定対照の恒久の試験への接続を R50.17・R50.18 に渡す |

### 交換を指定したときの終了値

既定のバッチの `check` は本番の上限の判定を保持する。交換を指定したときの `check` は比較用の上限と試した証明書表の下の判定を保持する。後段は観測とともに各行の `proofExchange.stage`・`reason`・`nextRound` を読む。次の回がある `collected` は `check` が拒否でも収集が成功した段なので、終了 0 で応答を待つ。初回の収集で照会が無い場合も `collected` となり、`nextRound=null` となる。交換の完了は再検査の `rechecked` で確認する。

`failed` は表の生の判定が受理でも失敗である。分類付きの拒否で照会がなく進展しない場合も、交換では終了 1 である。既定のバッチでその分類を許す場合と区別する。準備の失敗、または索引の残余など入力の構造の失敗は終了 2。後段は、終了 0 や `check.status`・`counts` だけで証明書の比較の一致を作らない。

### 試験の作成時の関門

| 追加・変更した対照 | 観察可能な契約 | 想定する退行 | 既存の試験の範囲 | 差し込み口 |
|---|---|---|---|---|
| `check_default_parity.py` | 既定の終了値、診断、件数と本体の鍵について親版との一致 | 欄名の移行に伴う誤分類、旧診断の取り落とし | C17 の専用例は親版の同じ固定入力を実行しない | なし。親の Batch と All のソースをロック付きの Lean で実行する |
| `proof_chain` の回 0 と回 1 | C17 が定める再利用と追加照会の件数、C16 が数える使用の帰属 | 再利用の採否の行が欠ける、追加照会の回がずれる、再検査後も照会が残る | 既存の確認は追加の C2 文書の回と、再検査後の索引の残余を照合しなかった | なし |
| `check_c16.py` の部分欠落 | 非空の報告でも予定された一行を欠くと失敗する | ゼロ件だけを断り、既知の一行の欠落を許す | 既存の空の報告の対照は鍵集合の比較まで到達しない | なし |
| `reproduce_entry_rejection.py` | 現行の読者が定義・実装別の照会の根を読む | 対象を識別する入口を拒否する | 基準版の停止時の対照は拒否を期待していた | なし |

現役の試験の q11 の改名は既存の固定期待の比較を保つ。Rust のソース差分は無い。生の検査記録を読み、結果と一時資料の削除を本節末に記す。

### 再検査

作業木の根で、前節と同じ `D`・`L`・`R` を使った。

```sh
LAKE_LOCK_DIR=<r50-work>/locks <lean-tools>/lake-locked.sh codex-r50 build
LAKE_LOCK_DIR=<r50-work>/locks <lean-tools>/lake-locked.sh codex-r50 \
  env lean -M 12288 "../$D/Axioms.lean"
python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check
LAKE_LOCK_DIR=<r50-work>/locks python3 -B "$D/check_default_parity.py" "$L/surfaceCheckAll" <lean-tools>/lake-locked.sh
CARGO_TARGET_DIR=<r50-work>/cargo-target CARGO_INCREMENTAL=0 cargo rustc \
  --offline --locked -p benitoite --features formal-exchange --example answer_proof_queries -- -C codegen-units=17
python3 -B "$D/check_entries.py" "$L/surfaceCheck" "$L/surfaceCheckAll" "$R"
python3 -B "$D/check_c16.py"
python3 -B "$D/reproduce_entry_rejection.py" "$L/surfaceCheck" "$R"
python3 -B -m unittest discover -s formal/tests -p 'test_*_exchange.py'
python3 -B formal/tests/test_try_exchange.py
python3 -B formal/tests/test_range_exchange.py
python3 -B scripts/check/test_policy.py
git diff --check
```

| 検査 | 結果 |
|---|---|
| Lean 既定ビルド・公理監査 | `Benitoite.Exchange.ProofRecheckSound` をビルドし、`Build completed successfully (2752 jobs).`、待ち 0 秒・実行 6 秒・終了 0。`sorry` の警告は 0。監査は終了 0。準備と C17 の 416 宣言に想定外の公理と `sorryAx` は 0。公開した三つの定理の公理依存は下記のとおり |
| 既定バッチの親版との照合 | 終了 0、27.12 秒。現行で使う固定入力 10 件の報告 144 行。うち利用者の一致 138、必須判定等の不一致 5、標準本体 1。退出、旧診断、行の鍵、件数が一致した。旧 corpus 17 の対照は両側終了 2 で理由も一致した |
| C17 と C16 | C17 は終了 0、22.35 秒。`C17 proof chain: 12 original queries; 6 reused candidate answers, 6 additional queries; accepted with 2 certificates`。回 1 の C2 文書で追加照会 6 行を確認し、受理後の索引の回が空であることを確かめた。旧の表の付け替えは終了 1。C16 の負例は各分類 8 件、計 16 件が終了 1。固定対照 2 件は終了 0。軽-5 の前回の再検査は両入口で `original and normalized entries exit=0 responses=6 each` |
| 独立入力の範囲検査・検査方針 | `test_range_exchange.py` は 9 件、`test_policy.py` は 32 件、いずれも終了 0 |
| Rust から書き出した資料の読者 | `check_batch3.py` は b3 の 9 入力・52 定義を六入口で照合した。現行の Rust で書き出し直した `check_named.py::check_width` は 3 入力・30 定義、`test_range_sources.py` は 17 群・20 定義で一致した。範囲の負例の読者は 16 群・26 定義を検査して終了 0 |
| 走査の生成器・差分 | `generate_certificate_scan.py --check` と `git diff --check` は終了 0。前節と同じ Rust 本体の差分検索は出力 0 行。レビューの処置では Rust のファイルを変えていないため、clippy と fmt の再実行は未実施 |

親版の実行は `git show` で親の `SurfaceCheck/Batch.lean` と `All.lean` を読み、既定バッチの入口を単一のファイルにして、ロック付きの `lean -M 12288 --run` で起動した。両側とも同じ `Walk`、標準表、正規名の準備を使用した。標準本体の v2 に追加した `unconvertiblePrims=[]` と `check` を検査してから、旧欄・旧分類へ対応付けて比較した。

範囲の実ソースの既存成果物には旧カタログの識別子が入り、最初の試行は `P1 export catalog identity differs` で止まった。再実行では、共用の Cargo のビルド先で `CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=1` を付け、`BENITOITE_DESUGAR_DIFF_DIR` を作業木の中の一時ディレクトリに設定した。`cargo test --offline --locked -p benitoite --test desugar_export export_width_smoke -- --nocapture` と同じ形の `export_range_sources` が各 1 件成功した。その出力を `runpy` で読んだ `check_named.py::check_width` と、`test_range_sources.py --exports <書き出し先>/range-sources --cli <共有のビルド先>/debug/benitoite --output <一時の照合先>` に渡した。後者は範囲の負例の試験も呼ぶ。

初回の既定の Lean ビルドは `recordBody` の内側の `return` の型が外側の型を要求したため失敗した。`pure` を用いて欄の型を確定し、既定ビルドを通した。親版との初回照合では旧版の全体拒否にバッチ版の欄が無いことと、標準本体に v2 の空の `unconvertiblePrims` があることを報告の比較に反映し、旧の理由と全判定の照合を再実行した。

今回の C17 の初回は、共有のビルド先にあった応答器が `unsupported or invalid query entry definition` で終了 1 となった。通常の `cargo build` では同じ成果物が選ばれた。表の `cargo rustc` で応答器だけを現行のソースから再構築し、C17 の再検査が通った。

```text
'Benitoite.Exchange.CheckInput.inheritedPreparation' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.inheritedRecheck' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.inheritedStrict' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.prepareWithProofSteps' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.recordBody' depends on axioms: [propext, Classical.choice, Quot.sound]
```

| 生記録 | バイト数 | SHA-256 |
|---|---:|---|
| 既定の Lean ビルド | 391619 | `6cbe4e0408efc8965b5653399ff30a2df86d7d67d44a9344b552bb7692e6e5f6` |
| A-L | 44690 | `7b9b19f10d739f6d1f8209739aaa2ea8e3889d8a3758f4719cb9cae821ea69f2` |
| C17 の再検査 | 762 | `79f3a6206c0a6c68cd26f0a1df0d0d98b5efb527475da41c962e86fd66151815` |
| 親版との照合 | 1332 | `d0ae05af32b314893305ea89b36a09c6a693f95c637b1a35c6ddf3a8a6946127` |
| 幅付き整数と範囲の書き出し・照合 | 24044 | `843a7e4cd10a74b00985e811a9f22070612a5d7642e8100ef5237f52a3be28f2` |

独立交換の一括試験は 94 件を実行した。最初は `test_try_exchange.py` の旧版拒否の 12 対照が、準備失敗だけを持つ旧 `counts` を期待して失敗した。他の 92 テストメソッドには失敗がなかった。該当する二つのテストメソッドは、拒否の退出と理由に加え、v2 の件数、予定の入力鍵と理由付きの `notReached` を照合する形に変えた。変更後の `python3 -B formal/tests/test_try_exchange.py` は `Ran 9 tests in 85.577s`、`OK`、終了 0 であった。

```text
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.checkJson' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.finishExchange' depends on axioms: [propext, Classical.choice, Quot.sound]
```

R50.17・R50.18 では、再利用は応答の回 0、追加照会は発行済みの C2 文書の回 1 以降から数える。恒久の全比較、取りまとめの work、群の受け入れは未実施。一時の記録と親版の実行用ファイルは削除した。

## 作業末の work（取りまとめ、レビューの処置の後）

基準は `52e2c284c9e1bc97904569d220872a97e56d6bf5`（R50-L.11 の本体）。手元の sandbox の外で実行した。先に同じ指定の `--dry-run` で選択を確かめた。`CARGO_INCREMENTAL=0` を付けた。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 52e2c284c9e1bc97904569d220872a97e56d6bf5 --test desugar_export` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally、policy_selftest、formal_build |
| 終了状態と時間 | 終了 0、外側の時間 227 秒、`selected checks passed` |
| lib | `2140 passed; 0 failed; 34 ignored` |
| 統合試験 | `desugar_export` 93 passed（3 ignored）、失敗 0 |
| 記録 | 生のログ 209,842 バイト、SHA-256 `c8ac7811cb0f26061c588a87bbcd11dc4309a34c99ff3c05876c36917c917a48` |

C17 の件数の数え方（欄を足さず、回 0 の行数と回 1 以降の `queryRows` で数える）は取りまとめの判断として [signatures.md](../signatures.md) の C17 に足した。
