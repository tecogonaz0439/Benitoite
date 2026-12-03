# R50-L.14c の実装結果

基準 B_WORK は `a7939bf3c082feb8aabe00958e6714a77c384c67`（`m014/r50-l.14b`）である。作業木の根を `<repo>`、採取先を `<out>`、指定された Cargo の出力先を `<cargo-target>` と呼ぶ。`L` は `LAKE_LOCK_DIR=<locks> <lake-locked.sh> codex-r50` を表す。単一ファイルの Lean の検査には `-M 12288` を付けた。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| `formal/Benitoite/Release/Refinement/Surface/{CheckInfer,CheckOpenInfer}.lean` | 追加の枝の事実と篩付きの `and` の偽の子に、供給されていない証明書の自動探索が使われ、手数の上限に達した場合は、その候補を採らずに続ける。継承した事実、供給された証明書、係数の表現外と必須の義務は従来の再検査に従う。 |
| 同ディレクトリの `generate_certificate_scan.py`、`CertificateDraftInfer.lean` | 照会の収集では応答前に保留を仮置きできる。応答後と、保留を仮置きしない再走査では、手数の上限で止まった追加候補を厳密な入口と同じ条件で除く。 |
| `formal/Benitoite/Exchange/ProofRecheck.lean`、`formal/SurfaceCheck/Batch.lean` | 発行時の同じ照会の観測から義務の種類を照合する。証明書のない任意の照会が比較用上限で停止した場合、鍵・手数・理由を報告に残す。完了には実入口の受理と、保留を仮置きしない再走査での照合が要る。 |
| `docs/design/01-spec/01-12-core-calculus.md`、[`signatures.md`](../signatures.md) | 推論の候補を採らない条件、C17 の完了条件、C4 の内部の構成子を記録する。C3 の上限超過の扱いは C17 を参照する。 |
| `formal/Benitoite.lean`、`formal/Benitoite/Exchange/ProofSearchExamples.lean`、`formal/tests/ConjunctiveGoals.lean` | 連言の正例・負例・38/39 手の境界を `#guard` として既定のビルドへ移した。交換の失敗の物体、任意の事実、打切り、探索上限の配線の対照を置いた。 |
| `formal/Benitoite/Exchange/CheckedDataEntryExamples.lean`、`formal/Benitoite/Release/Refinement/Surface/RangeProjectionEntryExamples.lean`、`formal/tests/test_proof_recheck.py` | 分割で受理する元の前提の正例と、C17 の対照を足した。 |
| [`Axioms.lean`](Axioms.lean)、[`check_optional_batch.py`](check_optional_batch.py)、本記録 | 変更した定義と実入口の公理依存を調べる。未変換入口で停止した任意の応答をバッチ入口へ渡す局所の対照と、実行結果を記録する。 |

## 完了条件

| 項目 | 局所の結果 |
|---|---|
| (1) 自動探索の打切り | 上限 1・追加候補ありの小さい入力は、基準で `unknown`、変更後は受理した。閉じた範囲と開いた範囲で追加事実を必要とする本体は同じ上限で拒否される。01-12 は候補の採否の手順を記す。[対照](#標準本体とバッチ入口) |
| (2) 比較用上限の超過 | Wasm 版を含む JSON 4 件が一巡で完了した。Wasm 版の 4 行は鍵・手数・理由付きで報告に残った。必須照会の停止と、任意の照会に対する不正な証明書は、それぞれ終了 1 だった。[交換](#json-4-件と旧バッチ) |
| (3) 連言と証明書の交換 | 前提の欠落と違う前提を拒否し、38 手では停止し 39 手で受理する。試験を `#guard` で既定の import に移した。失敗の物体を C4 の証明書として復号できないことと、元の前提での分割の受理を検査する。[局所検査](#局所の検査) |
| (4) 上限の配線と資料の一致 | 4,096 手で停止する目標を、実入口と収集入口で上限を増やして証明した。`declined` と供給済み証明書の打切りを固定した。12 束の manifest と全 36 文書の照合値は R50.17p に一致する。[入力](#比較に使った入力)・[固定例](#標準本体とバッチ入口) |

## test-audit の作成時の関門

| 対象 | 1. 守る振る舞い | 2. 捕まえる退行 | 3. 既存例で捕まらない理由 | 4. 持ち主の境界 |
|---|---|---|---|---|
| 枝の追加候補 | 閉じた範囲と開いた範囲で、上限 1 でも追加事実が不要なら受理し、必要なら拒否する。供給した証明書の打切りは `unknown` になる。 | 追加候補を無条件に保持する、供給済みまで除く、必須の証明を判定しない。 | 以前の 7/8 手の例は、必須の証明の会計だけを検査した。 | `CheckDeclarations.checkDef`。試験用の入口は加えていない。 |
| 証明探索と交換の形 | 38 手で停止、39 手で受理し、右側の前提の欠落と置換は拒否する。内部の連言の証明書を符号化した失敗の物体は、証明書として復号できない。 | 分割や残り手数の共有を外す、右側の証明を照合しない、内部の証明書を交換で通す。 | 旧試験は既定のビルドから呼ばれず、交換の失敗の物体を検査していなかった。 | `bodyResult`、`CertificateKernel.check`、交換の `ToJson`・`FromJson`。本番の差し込み口は加えていない。 |
| 探索上限と `declined` | 4,096 手で止まる照会を、より大きな本体の上限と比較用上限で解ける。拒否済みの必須照会が再び発行されず、候補を失敗にする。 | `forInput` または `inTel` で上限の伝達を外す、`declined` を未応答に戻す。 | 以前の短い証明は、探索だけが既定値のままでも、再検査の会計で同じ結果になった。 | `checkDef`、`CertificateScan.collectWith`、`proofDraft`。本番の差し込み口は加えていない。 |
| 元の前提での受理 | CheckedIndex の型引数と `checkedLength` の結果を内部の分割で証明する。 | 該当の実入口の前提を分割から外し、外部の証明書なしの入力を拒否する。 | L.14b で従来の負例の入力を調整したので、元の前提での受理を固定していなかった。 | 準備と `checkProgramAccepted`。既存の正負例を保った。 |
| 比較の完了 | 使わなかった任意の停止を報告に残して完了する。必須照会が停止した場合と、任意の照会に不正な証明書が来た場合は、実入口が受理しても交換は失敗する。 | 停止を一律に失敗にする、一律に許す、停止に付く出現・手数・理由を落とす。 | 既存の予約の例は、必須照会の停止と証明書の会計違反が同時に起きるため、前者だけの判定の退行を捕まえない。 | `surfaceCheck` の既存の照会・再検査入口。比較の応答は文書で与え、検査を差し替えない。 |

## 計画との差と申し送り

L.14b の元の固定例 5 件は、目標の連言を分けると拒否から受理に変わった。L.14c では、CheckedIndex の型引数の子 1 と子 3、`checkedLength` の結果の等号の計 3 件について、元の前提で証明書なしに受理する正例を固定した。`indexValue` の結果の等号と CheckedIndex の局所束縛の元の形は R50-L.12 に渡した。L.14b が調整した拒否の対照は保持した。 [L.14b の対照](../r50-l.14b/results.md#既存の証明書の対照)

比較台本 `scripts/check/formal_plan.py` の `_proof_cycle` は `stage`・`reason` と実入口の判定を確認する。`_proof_assessment` は `comparisonLimitExceeded` を件数として保持する。完了した報告にも上限超過の件数を保持できるため、台本の変更を要しない。作業末の work、sandbox の外だけで通る試験、別機の実行と全比較は取りまとめの担当であり、未実施である。

## 比較に使った入力

`CARGO_TARGET_DIR=<cargo-target> CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_OPT_LEVEL=1` で `cargo test --offline -p benitoite --test desugar_export --no-run --message-format=json` を実行した。終了 0、`Finished test profile`（1 分 8 秒）。得たテスト実行ファイルの `export_desugar_corpus --exact --ignored --nocapture` を `<repo>/crates/benitoite` から実行し、`BENITOITE_DESUGAR_DIFF_DIR=<out>/golden-stream-final` を指定した。corpus・builtins・stdlib の三ストリームに `"name":"random-1.bnt"` が現れた時点で、その子にだけ TERM を送った（35.95 秒、シグナル 15）。先行試行は入力ファイルの生成だけで停止させたため、未書き込みの行が残って `JSONDecodeError: Unterminated string` になった。


採取の停止条件は次の台本で確かめた。`<repo>` から実行し、`<out>` を `target/r50-l.14c` とした。Cargo の JSON 出力は `<out>/build-json` に保存した。

```python
import json, os, subprocess, time
from pathlib import Path

root = Path.cwd()
out = root / "target/r50-l.14c"
exe, = [row["executable"]
        for row in map(json.loads, (out / "build-json").read_text().splitlines())
        if row["reason"] == "compiler-artifact" and row["target"]["name"] == "desugar_export"
        and row["executable"]]
stream = out / "golden-stream-final"
files = [stream / f"named-programs-{role}.inputs.tmp"
         for role in ("corpus", "builtins", "stdlib")]

def sentinel_written(path):
    if not path.is_file():
        return False
    with path.open("rb") as source:
        source.seek(max(0, path.stat().st_size - 2_000_000))
        return b'"name":"random-1.bnt"' in source.read()

started = time.monotonic()
with (out / "golden-export-final.log").open("wb") as log:
    process = subprocess.Popen([exe, "export_desugar_corpus", "--exact", "--ignored", "--nocapture"],
        cwd=root / "crates/benitoite", env=dict(os.environ, BENITOITE_DESUGAR_DIFF_DIR=str(stream)),
        stdout=log, stderr=subprocess.STDOUT)
    try:
        while not all(map(sentinel_written, files)):
            if process.poll() is not None:
                raise RuntimeError(f"export exited before golden end: {process.returncode}")
            if time.monotonic() - started >= 600:
                raise TimeoutError("golden export did not reach its end")
            time.sleep(0.2)
    finally:
        if process.poll() is None:
            process.terminate()
        code = process.wait(timeout=10)
assert code == -15
```

`python3 -B <r50.17p>/inputs.py <out>/golden-stream-final <out>/bundles --golden-stream <out>/golden-final` は終了 0。`batch-81 inputs=81 excluded=42 definitions=147 bodies=138 largestInputBytes=446645`。採取した三文書と、12 束の鍵・件数・三文書の SHA-256 を含む manifest は R50.17p に一致した。manifest の各記載値を 36 文書の実バイトから再計算して照合した。[R50.17p の照合値](../r50.17p/results.md#採取資料の照合値)

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| golden の corpus | 8,027,616 | `bdea2a0986464aba8324615c8a93c0b3072490541a9563fb73135934337bac46` |
| golden の builtins | 850,859 | `bafb873e4666a32eb08476a92c7bdc138a2c108816fe2d0b2f73ab0602e4d7db` |
| golden の stdlib | 9,316,552 | `7b10ccebe79f67ef72de779efbabb76f7b44c7c5b7ed5f03110d08885c52a9bd` |
| 12 束の manifest | 16,742 | `99636e1735400b14c4d8b607ab1096a12f45b02fa48348021143399731c56c27` |
| `batch-81` の corpus | 983,050 | `caa915a9244f577d9cb139d7d58bd2f09a24c4118aee037fe5188c502da9ea0b` |
| `batch-80` の corpus | 536,404 | `d7dbed23cb1753f3b2ab9979e1aaeccd6122abfe771e026997342aa5a3cac5c6` |
| `batch-1` の corpus | 8,403 | `d8f8700b4bfcf0b0b879097c4431345cdb44e3bef9acf0ad14d9a639adb5e16a` |
| `batch-4` の corpus | 29,463 | `835f10ed1d406ad51d20d8748f6f702bcd33aa00280598cc59a21cf4f275b1fd` |
| `batch-16` の corpus | 154,661 | `fc8f66a029a79ae5a4ceffb9fb57934f83caaa1dc10e2e485a677b6483c376fa` |
| `batch-32` の corpus | 297,299 | `d6fa24ddb699cbc19e7a2be00e6b33b630833e1b2b06a6b8359df384a1d02f5f` |
| `batch-json` の corpus | 446,855 | `3504b2a0984694de44306cbcfbe13ca0b2ac198d5b060272d60eb3f147f8ef70` |
| `json-pure-depth-array` の corpus | 424,488 | `3019e3a625a7728bcb71b26848b03b70039c6fcf46abb8d200090f21f316b1b6` |
| `json-pure-depth-object` の corpus | 421,966 | `b42312c555f2d2eb5a240d580f7ad3e2790a664a9469ce3d58803606ccdbc942` |
| `json-pure-same` の corpus | 446,855 | `3504b2a0984694de44306cbcfbe13ca0b2ac198d5b060272d60eb3f147f8ef70` |
| `json-wasm-same` の corpus | 584,293 | `3b913d6ddd1ba8e9d4473e763339f8c5eee7901d5a911d982f86519f591d1e27` |
| `query-control` の corpus | 4,321 | `8a5948e08f1718c4f31c132be96142e0e76d7ad5ba0092bf4f49e70863a7ab4e` |

R50-L.14 の全 golden corpus と manifest は過去の記録で異なるハッシュを持つ。R50-L.14 の当時の束ごとの照合値と差の箇所は、当時の manifest と corpus の実バイトを利用できないため未確認である。今回の比較の入力は R50.17p と R50-L.14b の記録に一致する。[R50-L.14 の採取資料](../r50-l.14/results.md#採取資料の照合値)・[R50-L.14b の採取資料](../r50-l.14b/results.md#採取資料の照合値)

## 局所の検査

| コマンド | 結果 |
|---|---|
| `python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check` | 終了 0、出力なし。 |
| `cargo test --offline -p benitoite --test spec_examples` | 終了 0、`7 passed; 0 failed`。 |
| `cargo test --offline -p benitoite --test desugar_export exchange::export_standard_bodies -- --exact --ignored --nocapture` | 終了 0、`1 passed; 0 failed`。`accessor: 108, inScope: 442, outside: 2`。入力・組込み・演算子の三文書は R50-L.14b の SHA-256 に一致した。 |
| `git diff --check` | 終了 0、出力なし。 |
| `git diff a7939bf3c082feb8aabe00958e6714a77c384c67 -- crates/benitoite/src \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` | 該当行 0、grep は終了 1。 |

初回は `L build -j 1` が `unknown short option '-j'` で終了 1 だった。`LEAN_NUM_THREADS=1 L --wfail build` に切り替え、閉じた範囲・開いた範囲の推論と照会生成、および `CheckedRangeEntryExamples` のビルドを確認した。`RangeProjectionEntryExamples` の処理中、約 19 分 20 秒で終了 130 とした。固定例が多い既定のビルドを分け、同じ増分成果から、交換の二入口と新しい固定例を先に検査した。終了した作業のロックは、所有していたプロセスとそのグループが存在しないことを確認して解除した。

対象を `L build surfaceCheck surfaceCheckAll Benitoite.Exchange.ProofSearchExamples` に絞った初回は、レコードの欄の構文と固定例の型名の解決で終了 1。構文と名前空間を直した再試行では、`Built Benitoite.Exchange.ProofRecheck`、`Built SurfaceCheck.Batch`、`Built surfaceCheck:exe`、`Built surfaceCheckAll:exe` が出た。固定例に残っていた `collectWith` の結果型の食い違い（`CheckInfer.Result` と `Check.Result`）を訂正し、`L env lean -M 12288 Benitoite/Exchange/ProofSearchExamples.lean` は終了 0（1 秒）だった。

`L env python3 -B tests/test_proof_recheck.py .lake/build/bin/surfaceCheck` は終了 0（20 秒）。新しい対照では初回に `ret` の import を足し、既存例が読み直す照会の変数と追加例の変数を分けた。不正な `use` の番号は再生の形式の検査に失敗するので、その診断を固定した。

```text
required-stop: exit=1 result={'ok': True} stage=failed reason=comparisonStepsExhausted
optional-stops: exit=0 result={'ok': True} stage=rechecked reason=None
optional-bad-proof: exit=1 result={'ok': True} stage=failed reason=rejectedCertificates
optional branch: 12 stops retained, invalid optional proof rejected
```

### JSON 4 件と旧バッチ

`L env python3 -B <r50-l.14>/measure.py <repo>/formal/.lake/build/bin <cargo-target>/debug/examples/answer_proof_queries <out>/bundles <out>/current --seconds 60 json-pure-depth-array json-pure-depth-object json-pure-same json-wasm-same batch-81` は終了 0（109 秒）。本番の継承値は 100,000、JSON の比較用倍率は 10 である。

| 入力 | 初回照会の件数・秒 | 応答の秒 | 再検査の秒・結果 | 上限超過・不正な証明書・追加照会 |
|---|---:|---:|---|---|
| `json-pure-depth-array` | 76・2.442 | 1.232 | 17.809、終了 0、`rechecked` | 0・0・0 |
| `json-pure-depth-object` | 76・2.487 | 1.229 | 17.957、終了 0、`rechecked` | 0・0・0 |
| `json-pure-same` | 76・2.598 | 1.229 | 19.460、終了 0、`rechecked` | 0・0・0 |
| `json-wasm-same` | 80・3.976 | 1.614 | 27.697、終了 0、`rechecked` | 4・0・0 |

旧バッチは照会を指定せず、`batch-81 strict {"code": 0, "seconds": 6.268}`。81 入力、Rust の拒否による対象外 42、一致 176、不一致 0 であった。

同じ台本を `<out>/baseline-bin` と `<out>/baseline` に切り替え、Wasm 版だけを基準の実行ファイルで走らせた。終了 1（36 秒）、再検査は 27.690 秒、`stage=failed`、`reason=comparisonStepsExhausted`、`result.ok=true`。二版の照会文書・応答文書はそれぞれ `cmp` で一致した。変更後は全 6 候補の証明書表で実入口が受理し、保留を仮置きしない再走査が 71 本体を照合した。P1 の判定に使う未変換の実入口で、追加の応答は 0 回であった。

Wasm 版の上限超過 4 行は、照会時の義務がすべて `branchFact`、候補の優先度が 0、上限と使用数がともに 1,000,000、理由が `comparisonStepsExhausted` である。位置と番号の組は、`[0,54,1,0,0,1,1,0,0,1,1,1,1,1,1,0,0,2]` の 11・22 と、`[0,54,1,0,0,1,1,0,0,1,1,1,1,1,1,1,0,0,2]` の 12・24 である。四つとも `comparisonLimitExceeded` と応答履歴に残った。

| 採取資料 | バイト数 | SHA-256 |
|---|---:|---|
| 基準の `surfaceCheck` | 160,465,872 | `e8ea42ed6a25c3888280b270c6c6f84a2223934bdea210edff3dac0b65ce4d4a` |
| 応答器 `answer_proof_queries` | 7,541,464 | `ea5852e36e9dce2539757498bf90bffcfb4a9064c1f33444fe3ba604f52efe5c` |
| 二版共通の Wasm 版の照会 | 254,451 | `7e7a5f409e9c4c2a1ab7f63b4a1bdb8cce1230e91be234e9ff797aa7bacb3d5a` |
| 二版共通の Wasm 版の応答 | 12,255,370 | `d5021d9a0d33a78ceba1e4e8525f3596d78415c858d95d235d11d918b35c1722` |
| 基準の Wasm 版の再検査報告 | 27,026,584 | `9924f45520639f6a6d97f95d3452c5825371aed92137c36eae912404fc6369d0` |
| 変更後の Wasm 版の再検査報告 | 27,026,565 | `19631d493f7ad544c6b7ceb560c2f421becfc97cc144db5253134b16dc163302` |
| 変更後の旧バッチの報告 | 91,594 | `906abd824989bb9fda52ffb71c8a7682859d1cf5d34b9e09bb736edaa7051ddb` |

### 標準本体とバッチ入口

`L env lean -M 12288 --run tests/StandardBundleCertificates.lean check <束の番号> <input> <builtins> <operators>` は 1〜8 の全束で終了 0。合計は実現 550、受理 550、保留 0 である。

```text
bundle 1: realized=64 accepted=64 deferred=0 agrees=true
bundle 2: realized=72 accepted=72 deferred=0 agrees=true
fixed certificates: another body's proof and a shifted position rejected
bundle 3: realized=68 accepted=68 deferred=0 agrees=true
bundle 4: realized=75 accepted=75 deferred=0 agrees=true
bundle 5: realized=54 accepted=54 deferred=0 agrees=true
bundle 6: realized=70 accepted=70 deferred=0 agrees=true
bundle 7: realized=76 accepted=76 deferred=0 agrees=true
bundle 8: realized=71 accepted=71 deferred=0 agrees=true
```

`L build surfaceCheckAll Benitoite.Exchange.ProofSearchExamples` は終了 0（7 秒）。`Built Benitoite.Exchange.ProofSearchExamples`、`Built SurfaceCheck.Batch`、`Build completed successfully (2341 jobs).` が出た。固定例では、上限 1 の追加事実の対照、供給した証明書の打切り、`declined`、連言の正負と 38/39 手の境界、`ToJson` の失敗の物体、閉じた範囲・開いた範囲の実入口と収集入口の上限の配線を検査した。

`L env python3 -B <単位>/check_optional_batch.py <out>/optional-batch-final <out>/baseline-bin/surfaceCheck` は終了 0（2 秒）。初回の実行は手書きの corpus に `annotations` がなく終了 2 だった。照合式のない入力なので `tailMatch` を `[0,0]` とし、再試行した。

```text
old-initial: exit=0 result={'ok': False, 'error': {'reason': 'proof accounting stopped', 'path': [0, 0, 1], 'kind': 'unknown'}} stage=collected reason=None
new-initial: exit=0 result={'ok': True} stage=collected reason=None
batch: one matched target; rechecked after reading 12 original optional stops
```

バッチの対照は、未変換入口で止まった任意の応答を読み直すときに、バッチ入口だけが全停止を失敗にする退行を検出する。単独入口の固定例からはこの処理に到達しない。既存の書き出しと `surfaceCheckAll` をつなぎ、試験用の入口を足していない。

`surfaceCheckAll` の再ビルド後に、同じ台本の `batch-81` だけを再実行した。終了 0、`inputs=81`、`matched=176`、`mismatches=[]`（5.179 秒）。二つの報告を JSON として比較すると、差は `elapsedNanos` だけだった。再実行の報告は 91,594 バイト、SHA-256 は `5d505370a72590d98af805781bf8f3e90271c6a020e5bf1467d286b261953117` である。

`L env .lake/build/bin/surfaceCheck <corpus> <builtins> <stdlib> golden testdata/packages/<入力名> <報告> --proof-steps 100000` は JSON 4 件すべてで終了 0、`result={"ok":true}`。照会を指定しない厳密な入口でも受理した。

標準の 8 束に渡した資料は、`standard-bodies-input.json` が 1,337,347 バイト、SHA-256 `fa7a40ae3218ec40eccc1d3c294595f3bc778b36965d8009d4d96394c468bd79`、`standard-bodies-builtins.json` が 139,095 バイト、SHA-256 `84608a8e2b8e888862d9065b12e81b9e4640ce382713ac47d4eb0531feeb495e`、`standard-bodies-operators.json` が 9,281 バイト、SHA-256 `984fe59c8d279c2e28a906446288a7bb8fb123f9da701da08536efe1cdd0c5b7` である。

### 既定のビルドと公理依存

`LEAN_NUM_THREADS=1 L build` は、篩の分岐、分岐後の依存値の合流、期待型を枝へ渡す例、演算子推論、診断の固定例まで進んだ。1 コマンド 20 分の上限に達する前の約 19 分 50 秒で終了 130 とし、終了した所有者のロックを確認して解除した。同じコマンドを増分で再開し、244 秒で終了 0、`Built Benitoite`、`Build completed successfully (2753 jobs).` が出た。いずれも `sorry` の警告は 0 件だった。既定のビルドに含まれる CheckedIndex の型引数の正例と、`checkedLength` の結果を証明書なしで受理する正例が通った。

`L env lean -M 12288 <単位>/Axioms.lean` は終了 0。29 宣言の依存は `propext`・`Classical.choice`・`Quot.sound` の範囲で、`sorryAx` は 0 件。出力は次のとおりである。

```text
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.branchProofs' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.branchProofs_candidate_keys' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckInfer.0.Benitoite.Release.Refinement.Surface.CheckInfer.branchProofs_length' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.inferExprFuel' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.branchProofs' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.branchProofs_candidate_keys' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CheckOpenInfer.0.Benitoite.Release.Refinement.Surface.CheckOpenInfer.branchProofs_length' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckOpenInfer.inferExprFuel' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CertificateDraftInfer.0.Benitoite.Release.Refinement.Surface.CertificateScan.ClosedInfer.branchProofs' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Release.Refinement.Surface.CertificateDraftInfer.0.Benitoite.Release.Refinement.Surface.CertificateScan.OpenedInfer.branchProofs' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.ProofRecheck.0.Benitoite.Exchange.ProofRecheck.optionalStop' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.ProofRecheck.0.Benitoite.Exchange.ProofRecheck.advance' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.Benitoite.Exchange.ProofRecheck.0.Benitoite.Exchange.ProofRecheck.summarize' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.optionalStop' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.advance' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.finishExchange' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.originalAnswers' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckInfer.inferBlockExpected' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckOpenInfer.inferBlockExpected' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.ClosedInfer.inferExprFuel' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.ClosedInfer.draftWith' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.OpenedInfer.inferExprFuel' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.Surface.CertificateScan.OpenedInfer.draftWith' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.ProofRecheck.run' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Release.Refinement.Surface.CheckAccept.checkProgramAccepted_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_linked_transfer' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_complete_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_resource_sound' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.CheckInput.checkCanonical_simulation' depends on axioms: [propext, Classical.choice, Quot.sound]
```

`L env lean -M 12288 tests/CertificateScan.lean` は終了 0（2 秒）。`2483 declarations audited, no unexpected axioms or sorryAx`、`C2 record length rechecked; the unapproved projection remained unsupported`、`closed and open reverse joins accepted; rejected forward certificates preserved (6 each)`、`propositional search: 7 stops and emits the query, 8 proves both branches` が出た。

| ログ | バイト数 | SHA-256 |
|---|---:|---|
| `build-default-retry.log` | 395,499 | `337ab3b999df70a0cc87fb4e533c3c646eb6e2fef8b633e43cb6307c8e4cb216` |
| `Axioms.log` | 4,362 | `3143bd7849f008735b71ab03efb34989052d35b08bcab6e4ec39f5ed5d6bb3c5` |
| `certificate-scan-tests.log` | 3,867 | `c3a940d66b83ee170ee8531ba376a3380a21bb4bd9659667fc0d0e8f2fde1d30` |
| `proof-recheck-final.log` | 6,712 | `1bb20a969fceec186d19689a6b2fac5df011bf0e204ca5385e1e35e98946c582` |
| `standard-results.log` | 808 | `e5d49af4cfcfd0f0cc4aa3027f65e91ac8a0a9b0f41e94bbe2f11a6ef9e0e411` |
| `batch-optional-final.log` | 469 | `e6a6d5668c4f5143eb9a1c98e1d618bb69197486dacc3d58740a2bfc4fea1ad0` |

採取した資料、基準の実行ファイルの写し、局所の作業ファイルとログは確認後に削除した。

## 作業末の work（取りまとめ）

基準は `a7939bf3c082feb8aabe00958e6714a77c384c67`。`CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base a7939bf3c082feb8aabe00958e6714a77c384c67` は spec_tally・spec_examples・formal_build を選び、終了 0、外側の時間 28 秒、`selected checks passed`。`spec_examples` は `7 passed; 0 failed`。ログ 6,093 バイト、SHA-256 `bed980eb44b9c843d43a51121cb8e9e624b752bbdc7059cb0089b2de2e01a4e1`。
