# R50-L.06al の結果

基準 B_WORK は `597d2c1220c6d567a778c7ee123b0c6518221f26`、ブランチは `m014/r50-l.06al` である。幅付き数値、書式付き補間、拡張可能な型の独立 fixture と、Rust の固定ソースの書き出しを corpus 19・table 10 へ移した。単位の完了条件は未達である。

## 完了条件

| 条件 | 結果 |
|---|---|
| 現役の期待をソースから新版へ移す | 一部実施。独立した幅付き数値40定義、書式付き補間29定義、拡張可能な型の5定義と1実装を新版の `surfaceCheck` が受理した。固定の期待コアと元入力の幅・書式・宣言所属・照合と束縛の期待を保持した。書式付き補間と拡張可能な型のプログラム網羅性も、それぞれ1件と4件が一致した。六入口での照合と残る独立 fixture の移行は未完了である。 |
| 旧版の受理・再生だけを目的とする入口と試験を削除 | 一部実施。書式付き補間と拡張可能な型の試験から、別の旧 fixture の受理を繰り返す呼出しを削除した。四つの名前付き smoke と `named::Export` を使う版19対象の固定ソースは、既存の標準表照合と書き出しへ接続した。`scripts/check-formal.sh` の旧比較の呼出しの撤去は未実施である。 |
| 新版の受理と旧版の拒否を確かめる | 書式付き補間で、標準表の識別子違い3件、識別子の欠落3件、入力の必須欄の欠落3件、組込み参照の改変8件を終了2で拒否した。版17・18と表8・9の各入口での版診断の確認は未完了である。 |

幅付き数値の演算は固定の標準鍵を使う。別名の型を式と値に使う対照、8件の幅・値の不正、8件の数値定数パターンの不正、符号なしのゼロの負号の拒否を残した。書式付き補間の変換関数は14型を保持し、型表で署名を上書きする旧形式の負例を、鍵・種別・所有者の改変と旧署名欄の混入に置き換えた。拡張可能な型の本体とプログラム網羅性の view に、所属の異なる標準の5型を加えた。独立網羅性 corpus の期待は従来の宣言だけで判定する。

## 変更ファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/tests/desugar_export.rs`、`desugar_export/{named,batch3,batch5,at_entry,range_sources}.rs` | 名前付き呼出し、幅、batch2〜5 の実ソース、At、範囲、標準本体を参照する固定ソースから新版を書き出す。Rust 内で照合する宣言・本体の期待と出力ファイル名を保持する。At の専用表示は同じ新版の核を使う。 |
| `crates/benitoite/tests/desugar_export/{check_at,check_named}.py`、`formal/tests/{test_batch2_exchange,test_named_exchange,test_range_sources}.py` | At、幅、batch2 と範囲の実ソース出力に、新版の版検査を適用する。幅と範囲の表では三文書の標準表の識別子も照合する。 |
| `formal/tests/{test_width_exchange.py,width-exchange.json}` | 幅付き数値の独立入力は標準鍵を選び、独立の期待コアと件数で照合する。実入口 `surfaceCheck` の正負例を加えた。 |
| `formal/tests/{test_batch5_exchange.py,batch5-exchange/{README.md,corpus.json,builtins.json,stdlib.json,coverage-program.json}}` | 書式付き補間の入力と参照表、網羅性の view を新版へ移した。 |
| `formal/tests/{test_extensible_exchange.py,extensible-exchange/{README.md,corpus.json,builtins.json,stdlib.json,coverage-program.json}}` | 拡張可能な型の入力と網羅性の view を新版へ移し、入力固有の宣言の不整合の対照を保った。 |
| 本記録 | 結果、失敗した境界、残る作業を記録する。 |

## 局所検査

Rust はルートで `CARGO_NET_OFFLINE=true` を指定した。表中の `<bin>` は `<repo>/formal/.lake/build/bin`、`<tmp>` は試行ごとの一時ディレクトリである。`<locks>` と `<lake-locked>` は依頼で指定されたロックのディレクトリと実行ファイルである。

| コマンド | 終了と出力 |
|---|---|
| `cargo test -p benitoite --test desugar_export` | 終了0。`84 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 39.47s`。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.71s``。 |
| `cargo fmt --all -- --check`、`bash -n scripts/check-formal.sh`、`git diff --check 597d2c1220c6d567a778c7ee123b0c6518221f26` | 終了0。検査の出力なし。 |
| `LAKE_LOCK_DIR=<locks> <lake-locked> codex-r50 build` | `formal/` で実行し終了0。`Build completed successfully (2594 jobs).`、`[lake-locked] wait=25s run=1s rc=0`。`sorry` の警告は0件。メモリの上限は `lakefile.toml` の `-M 12288`。 |
| `#print axioms` | 対象なし。Lean の定義・定理に変更はない。 |
| `python3 -I formal/tests/test_width_exchange.py -v` | 終了1、4テスト・36失敗。`surfaceCheck` は正例の40定義を受理し、16件の形成負例を想定の理由で終了2、符号なしゼロの負号を位置 `[0,0,1,0,0]` の `operator has no primitive` で終了1とした。36件の失敗は残りの入口が corpus 19 を拒んだためである。 |
| `<bin>/surfaceCheck formal/tests/batch5-exchange/{corpus,builtins,stdlib}.json golden independent-batch5 <tmp>/surface.json` | 終了0、`"definitions":29`、`"result":{"ok":true}`。 |
| `<bin>/coverageProgramDiff formal/tests/batch5-exchange/{coverage-program,builtins}.json <tmp>/coverage.json`、`<bin>/coverageDiff formal/tests/batch5-exchange/coverage.json <tmp>/standalone.json` | ともに終了0。プログラム側は `inputs=1 matches=1 bindings=0 matched=1 mismatched=0 outOfScope=0 fuelExhausted=0`、独立側は `cases=1 matched=1 mismatched=0 fuelExhausted=0`。 |
| `python3 -B formal/tests/test_batch5_exchange.py <6件のテスト名> -v` | 終了0、`Ran 6 tests in 6.684s`、`OK`。`test_counts_and_direct_head`、`test_invalid_specs_and_types`、`test_required_fields`、`test_formatted_head_identity_and_membership`、`test_format_builtin_references`、`test_catalog_identity_and_required_fields` を選んだ。 |
| `cargo test -p benitoite --test desugar_export batch5::export_batch5_formats -- --exact --nocapture`、`python3 -B formal/tests/test_batch5_exchange.py --rust-dir <export>/batch5 -v` | 同じ専用出力先を指定した。Rust は `1 passed; 0 failed`。比較段は終了1、`Ran 8 tests in 13.919s`、`FAILED (failures=8)`。3入口が新版の正例を版検査で拒否し、5件の旧版負例で欄の診断が先に出た。実ソース側の六入口の呼出しまで未到達。 |
| `<bin>/surfaceCheck formal/tests/extensible-exchange/{corpus,builtins,stdlib}.json golden independent-extensible <tmp>/surface.json`、`<bin>/coverageProgramDiff formal/tests/extensible-exchange/{coverage-program,builtins}.json <tmp>/coverage.json` | ともに終了0。`"definitions":5`、`"implementations":1`、`"result":{"ok":true}`。網羅性は `inputs=1 matches=3 bindings=1 matched=4 mismatched=0 outOfScope=0 fuelExhausted=0`。 |
| `python3 -I formal/tests/test_extensible_exchange.py -v` | 終了1、`Ran 21 tests in 20.694s`、`FAILED (failures=113)`。105件で corpus 19 の版診断、6件で旧版の入力に対する欄の診断、2件で後述の record の負例の受理を確認した。 |
| `python3 -B formal/tests/test_batch2_exchange.py Batch2ExchangeTests.test_missing_rust_output_is_not_success Batch2ExchangeTests.test_rust_output_rejects_old_and_mismatched_versions -v` | 終了0、2件成功。出力欠落と版違いを失敗にする。 |
| `python3 -B crates/benitoite/tests/desugar_export/check_at.py --self-test` | 終了0、`At correspondence selftest: 2 accepted, 22 rejected`。実ソースの At 段は `check_at.py <at-export>` が終了1、`absolute: desugar preparation failed: 2`。 |
| `check_named.py` の `check_width(<width-export>, manifest["width"])`、`python3 -B formal/tests/test_range_sources.py --exports <range-export> --cli target/debug/benitoite --output <tmp>` | 幅の3入力に対する単独入口を通過し、両段とも `desugarDiff: unsupported corpus exchange version: 19; regenerate with version 18` で停止。 |
| 名前付き等の実ソース8入力を `<bin>/surfaceCheck <corpus> <builtins> <stdlib> golden <name> <tmp>/report.json` で検査 | 終了0は `named-calls`、`named-static-calls`、`named-annotation-only`、`named-positional-holes`、`extensible-package`、`r50-dependent`、`t2-holes.bnt` の7件。`generated-record-property` は終了2、`unknown standard function body key: Benitoite.Result.mapError`。 |

残る範囲の比較、作業末の work、sandbox 外の試験、別機の実行、全比較、独立レビューは未実施。上記の失敗は版検査または通常の読者の結果であり、sandbox の既知の失敗として数えていない。

変更した Python 8ファイルを `ast.parse`、JSON 9ファイルを `json.loads` で読み込めた。基準との差を比べ、書式付き補間29定義の期待コアは演算子名 `String.add` の正規鍵 `%String.add` への変更だけであること、拡張可能な型の6定義の期待コアと両 fixture の独立網羅性文書が一致することを確かめた。

指定の Rust 本体の差分検査は `grep` 終了1、該当0行である。

```sh
git diff 597d2c1220c6d567a778c7ee123b0c6518221f26 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## test-audit の作成時の関門

| 対象 | 守る契約 | 捕まえる退行 | 既存試験で届かない理由 | 差し込み口 |
|---|---|---|---|---|
| 幅・補間・属性の独立 fixture | 手書きの本体、型、効果、期待コアと独立した網羅性期待が同じ標準表の下で読める。 | 幅の換算、符号、NaN のビット、変換関数と局所番号、所属付き view の照合を誤る。 | 実ソースの書き出し同士の比較は、書き出しが作った表層と期待コアの双方の誤りを共有しうる。旧版の独立入力は新版の参照の形成を通らない。 | 不要。ビルド済みの交換入口を使う。 |
| 書式の参照・識別子・必須欄の負例 | 三文書は同じ標準表を指定し、組込み参照を種類と所有者まで検証する。 | 識別子・必須欄を省略できる、入力が定めた旧署名を読める、別の鍵・種類・所有者を選べる。 | 旧版には標準表の識別子と種別付き参照がなかった。R50.08c の同種の対照は局所試行であった。 | 不要。通常の `surfaceCheck` に同じ固定入力を一欄ずつ変えて渡す。 |
| 属性の `isRecord` の改変 | 構成子の欄と record の印の不一致を拒む。 | corpus と表の印が一致したために、構成子と印の不一致を許す。 | 片側だけを変えると、二文書の照合で先に拒否する。両方を変えて必要な検査まで到達させる。 | 不要。実入口に変異入力を渡す。 |
| Rust の固定ソースと台本 | 元ソースと同じ定義数・入力順・型付き本体を、標準表付きの出力へ渡す。 | 旧版を出す、書き出しで宣言を落とす、別の表を組み合わせる、比較失敗を成功として扱う。 | 独立 fixture は通常の型検査と Rust の書き出しを通らない。 | 不要。既存の型検査・脱糖・書き出し・比較を使う。 |

## 編集の範囲の追加

該当なし。変更は Rust の fixture とその比較器、`formal/tests/`、本記録のみである。

## 計画との差と申し送り

基準の `desugarDiff`・`builtinCheck`・`surfaceCheckAll` は corpus 19 を `regenerate with version 18` で拒否する。旧版だけを選んだ負例では、corpus 18 の `missing exchange field: operators`、builtins 9 の `unexpected exchange field: standardTable` が出る場合がある。L.06am で新版を三入口へ接続し、17・18と8・9を版で拒否した後に同じ局所段を再実行する必要がある。

table 10 には record の印の検証漏れがある。`formal/tests/batch5-exchange` と独立した `formal/tests/extensible-exchange` の新版正例を確認した後、後者の `corpus.inputs[0].dataTypes[1].isRecord` と `builtins.inputs[0].dataDecls[1].isRecord` をともに `false` にした。構成子の `fields` は元のままである。この入力に対して `surfaceCheck` は終了0で `"recordsOk":true`、`coverageProgramDiff` は終了0で4件一致した。`test_record_flag_must_agree_with_constructor_fields` に再現を残した。旧読者の `isRecord/fields mismatch` に対応する検証を新版に戻す処置は、Lean の判定を変えるため本単位の編集範囲を超える。

`scripts/check/test_policy.py` は `scripts/check-formal.sh` に `test_batch3_exchange.py --rust-dir` の旧呼出しが一度あることを検査する。同じ実ソースの比較は `check_batch3.py` でも行う。旧呼出しと自己検査を同時に更新するため、指定範囲の外にある自己検査の編集可否を確認待ちとした。移行前の `named`・`try`・batch2〜4・範囲の独立 fixture、`check_batch3.py`、範囲の拒否比較、全件の `check_named.py` の旧表の読み方が残る。現役の期待には、標準カタログに鍵のない `stdlib:identity` などの模擬標準宣言があり、実ソースの宣言・呼出しから後継の期待を固定する必要がある。独立 corpus 10 の lib の規則試験と区間独自の版は再設計上の別契約である。

| 残る手順 | 検査・受け入れ | 見込み |
|---|---|---|
| L.06am の新版読者と record の検証漏れの処置 | 新版の正例、版17・18と表8・9の拒否、二文書に同じ不正な record の印がある負例を実入口で照合する。 | 不明 |
| 残る独立 fixture と台本の移行 | 元ソースから固定した期待と六入口の件数・理由を照合する。旧呼出しを撤去し、自己検査で失敗伝播を確かめる。 | 不明 |
| 取りまとめの検査と受け入れ | 作業末の work、群 C の独立レビューと処置の確認。全比較の割り当ては [R50 の検査計画](../checks.md) に従う。 | 不明 |

## 続き（取りまとめの判断を反映）

基準 B_WORK は `5fcbc1b7ab503d805ffa9f2fdf3a9e0a8c89cc65` である。残っていた独立入力を新版へ移した。比較入口のうち `surfaceCheckAll` を新版に接続し、プログラム網羅性で table 10 の標準鍵を保つようにした。二入口の引数の判断と範囲の判定差が残る。

### 変更ファイルと完了条件

| 条件 | 変更と結果 |
|---|---|
| 新版の比較入口 | `formal/SurfaceCheck/Batch.lean` は既存の `V19.readCorpus/readBuiltins/readStdlib`、`normalizeV19`、`StandardDocument.materialize`、`prepareCanonical` を使う。三文書の入力鍵・順序を照合してから既存の定義別検査を実行する。旧経路は別関数へ移した。`desugarDiff`・`builtinCheck` は下記の理由で未接続。 |
| 網羅性の正規鍵 | `formal/CoverageProgramDiff/Main.lean` は既存の交換検査を通してから table 10 と組になる本文の正規鍵を読む。旧表との組では従来どおり Result の別名へ変換する。範囲の `Result.Ok/Result.Error` のプログラム網羅性1件が一致した。 |
| 独立入力 | `formal/tests/{named,batch2,batch3,batch4,try}-exchange/` と対応する `test_*_exchange.py`、`test_range_exchange.py`、`test_range_rejections.py` を新版に切り替えた。網羅性の独立期待は同じ版8である。try の旧 `corpus.json` は lib の独立した規則試験に使い、六入口は `corpus19.json` を読む。 |
| 台本と自己検査 | `scripts/check-formal.sh`、`scripts/check/{formal_plan,test_policy}.py` から、batch3 の独立入力を二度起動する旧 `--rust-dir` 呼出しを除いた。自己検査は新版の `check_batch3.py` に渡す4群の正確な引数、各群1回の実行、失敗伝播を検査する。`crates/benitoite/tests/desugar_export/check_batch3.py` は同じ固定の manifest と新版の独立期待を読む。 |
| record の不整合 | 前回追加した table 10 用の二文書同時変異を `formal/tests/test_extensible_exchange.py` から外した。単独の網羅性文書の既存の不整合検査を保つ。table 10 の再現・修正・追加試験は L.06am に申し送る。 |

named の標準関数の対照は、模擬の宣言から実際の `List.map` と `Integer64.absolute` に移した。batch3 の新版 corpus は既存の正例11定義を保持する。旧構築器を使う正例の役割は、専用構築器を使う batch4 にある。batch4 では `stringLength`、`triBool`、`task` を利用者の関数として明示し、45定義の比較に3定義を加えた。try の辞書の対照は、標準本体を使える `Show[Integer]` を選んだ。lib の規則試験は従来の `Show[String]` の期待を使う。区間の独自文書の版は `1` で、埋め込み Surface の対照は基準の読者が受ける `surfaceVersion=18` に合わせた。

### 局所検査

| コマンド | 終了と出力 |
|---|---|
| `LAKE_LOCK_DIR=<locks> <lake-locked> codex-r50 build`（`<repo>/formal`） | 終了0。`Build completed successfully (2594 jobs).`、`[lake-locked] wait=755s run=7s rc=0`。`sorry` の警告0。メモリ上限は `lakefile.toml` の `-M 12288`。 |
| `LAKE_LOCK_DIR=<locks> <lake-locked> codex-r50 env lean -M 12288 <tmp>/Batch.lean` と同じ形の `<tmp>/Public.lean` | ともに終了0。下記の公理を確認した。 |
| `python3 scripts/check/test_policy.py` | 終了0。`Ran 32 tests in 30.139s`、`OK`。全比較のシェルは自己検査の外部プロセスを置換した環境でのみ起動した。 |
| `python3 -B crates/benitoite/tests/desugar_export/check_batch3.py --rust-dir target/formal-batch3/b3 --report <tmp>/report.json` | 終了1。版・固定件数・構築器の期待・網羅性の段を通過し、`desugarDiff: expected 0, got 2: desugarDiff: unsupported corpus exchange version: 19; regenerate with version 18` で停止した。初回は網羅性が `matched=6 mismatched=3` だった。正規鍵の処置後に再実行した。 |
| `<bin>/surfaceCheckAll <corpus> <builtins> <stdlib> <tmp>/report.json` | named、try、batch2〜5、extensible はいずれも終了0。一致数は順に17、12、7、11、48、29、6で、準備失敗・対象外・不一致はいずれも0。try の12件には11定義と標準から準備した1実装が含まれる。範囲の固定対照は終了1、`matched=9 mismatched=5 preparationFailure=0`。別々に builtins と stdlib の入力順を逆にした2件は、いずれも終了2、`exchange input identities or order disagree`。 |
| `<bin>/coverageProgramDiff <coverage-program> <builtins> <tmp>/report.json` | named、try、batch2〜5、extensible、範囲はすべて終了0。一致は順に2、2、2、2、3、1、4、1件。不一致・対象外・燃料枯渇は0。 |
| `python3 -B formal/tests/test_batch2_exchange.py` の辞書・NoFail・版違いの3テストと、`test_batch3_exchange.py` の二引数クラス・空出力・部分出力の3テスト | ともに終了0、`Ran 3 tests`、`OK`。 |
| `python3 -B formal/tests/test_batch4_exchange.py` の構築器・捕捉・番号・block・Log の5テスト | 終了0、`Ran 5 tests in 5.046s`、`OK`。 |
| `python3 -B formal/tests/test_try_exchange.py TryExchangeTests.test_checker_checks_exchanged_die_contracts -v`、`python3 -B formal/tests/test_named_exchange.py ExchangeTests.test_implementation_and_method_dictionaries ExchangeTests.test_checker_rejects_false_contracts -v` | ともに終了0。try は1テスト、named は2テスト。 |
| `python3 -B` で `test_range_rejections.py` の `write_inputs` と固定期待を読み、全群を `<bin>/surfaceCheck` の `fn:901` 指定で検査 | 終了1、`groups=16 mismatches=1 [('request-widen-rejected', 'required', 0, {'ok': True})]`。残る15群は受理・拒否と固定理由が一致した。 |
| `target/debug/benitoite test --check crates/benitoite/tests/desugar_export/range-sources/request-widen-rejected.bnt` | 終了2、`error[E0519]`、`reason: unknownSource`、`knownUpperBound: Top (all targets)`、`scope call: .sample at surface preorder 0`。 |
| `python3 -I formal/tests/test_extensible_exchange.py ExtensibleExchangeTests.test_record_flag_must_agree_with_constructor_fields -v` | 終了0。単独の網羅性の構成子と record の印の不整合を拒否した。 |
| `bash -n scripts/check-formal.sh`、`git diff --check` | 終了0、出力なし。変更した Python と JSON の構文も検査した。 |

`Batch.lean` の一時コピーに `#print axioms runLegacy`、`#print axioms runV19`、`#print axioms run` を足して検査した。`CoverageProgramDiff.Main` を import した別ファイルでは `#print axioms CoverageProgramDiff.run` を実行した。出力は次のとおりである。

```text
'_private._stdin.0.SurfaceCheck.Batch.runLegacy' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.SurfaceCheck.Batch.runV19' depends on axioms: [propext, Classical.choice, Quot.sound]
'SurfaceCheck.Batch.run' depends on axioms: [propext, Classical.choice, Quot.sound]
'CoverageProgramDiff.run' depends on axioms: [propext, Classical.choice, Quot.sound]
```

指定の Rust 本体の差分検査は `grep` 終了1、該当0行である。続きの Rust ファイルの変更は0件。Rust 統合試験と Clippy の再実行、作業末の work、sandbox 外の試験、別機の実行、全比較、独立レビューは未実施。

```sh
git diff 5fcbc1b7ab503d805ffa9f2fdf3a9e0a8c89cc65 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### test-audit の作成時の関門

| 対象 | 守る契約 | 捕まえる退行 | 既存試験で届かない理由 | 差し込み口 |
|---|---|---|---|---|
| 新版の台本と固定件数 | 四群を一度ずつ実行し、旧い重複起動を撤去し、途中で失敗した群を報告する。 | 群の省略、引数や群の入れ替え、途中の失敗の上書き、版違いや空出力の受理。 | 単独 fixture の受理は全体の起動順・失敗伝播を確かめない。 | 不要。既存の自己検査と比較器の入口を使う。 |
| 新版の名前付き・操作・構築器・try・範囲の固定入力 | 正規の標準鍵を選んで、ソース順、型、効果、辞書、期待コアと固定件数を照合する。 | 別名から別の実体を選ぶ、穴や辞書で局所番号をずらす、範囲や義務を落とす。 | 旧版の定義は新版の標準参照を形成しない。Rust が出力する表層と期待コアだけを使うと両方の誤りを共有しうる。 | 不要。既存の独立期待を実入口に渡す。 |
| record の単独網羅性 | 旧来の単独文書で構成子の欄と record の印の不一致を拒否する。 | 同じ型の表示が一致するために不整合を受理する。 | プログラム網羅性の table 10 とは文書と検査の入口が異なる。 | 不要。現行の単独 `coverageDiff` を使う。 |

### 編集の範囲の追加と申し送り

取りまとめが追加した範囲のうち、`scripts/check-formal.sh` と `scripts/check/` を編集した。`formal/SurfaceCheck/Batch.lean` は新版の実入口に接続し、`formal/CoverageProgramDiff/Main.lean` は同じ版の表と構成子の鍵を合わせるために編集した。試験用の差し込み口、利用者の書ける形、交換文書の欄の追加は0件である。

`desugarDiff` の現行引数は corpus と報告、`builtinCheck` は corpus・builtins と報告である。C7 で入力の局所鍵から標準鍵を引く表は stdlib のみが持つ。たとえば、Rust の外部の実ソースの書き出しは corpus に `data:216` と `con:216:0` を持ち、対応する stdlib 行に `Option` と `Option.Some` がある。同じ標準型を別入力で `data:214` としている例もある。現行の引数だけでは正規化や宣言表の照合に必要な情報が足りない。比較入口に表のパスを追加するか、現行引数で表を特定する規約を決めるか、取りまとめの判断を待っている。

範囲の独立入力 `request-widen-rejected` は、`test_range_rejections.py --freeze <tmp>` で生成した三文書を `<bin>/surfaceCheck <tmp>/corpus.json <tmp>/builtins.json <tmp>/stdlib.json golden request-widen-rejected <tmp>/report.json fn:901` に渡すと終了0である。固定の期待は終了1、`cover.reason=unknownSource` である。カタログの `Http.widenRequestIn` の `admitsR` は `covers {inner:0,outer:1}` である。固定の期待、Rust 診断との対応、拒否を要求する比較は保持した。

record の再現は `extensible-exchange` の corpus の `inputs[0].dataTypes[1].isRecord` と builtins の `inputs[0].dataDecls[1].isRecord` を同時に `false` にする。構成子の `fields` を元のままにして `surfaceCheck` と `coverageProgramDiff` に渡すと、前回はいずれも終了0だった。table 10 の検証と対照は L.06am の受け持ちである。

| 残る手順 | 検査・受け入れ | 見込み |
|---|---|---|
| 二入口への表の渡し方の確定と接続 | 新版の固定入力を脱糖と組込みの両入口に渡し、正負の結果・件数・必要な表の欠落時の失敗を確認する。台本と自己検査の対応を更新する。 | 不明 |
| 範囲の判定差と旧版の扱い | `request-widen-rejected` の Rust 診断と Lean の必須判定を照合する。L.06am で旧分岐の撤去と record の検証を確認する。 | 不明 |
| 取りまとめの work と受け入れ | 変更した段の局所比較を閉じ、work、群 C の独立レビュー、処置の確認を行う。 | 不明 |

## 続き（二回目）

基準 B_WORK は `0304e010b26364735cfff1f5fb997e1a3a1c7d4a`、ブランチは `m014/r50-l.06al` である。

### 編集の範囲の追加

- `formal/DesugarDiff/Main.lean` と `formal/BuiltinCheck/Main.lean` に corpus 19、builtins 10、stdlib 10 の順で渡す入口を加えた。既存の V19 読者で三文書の標準表・入力鍵・順序を照合し、正規化した材料を既存の比較へ渡す。脱糖結果の引数なしの不透明型は corpus 19 の `opaqueApp` に書き戻し、範囲添字を比較する。組込みの等値・鍵の要約は再計算し、収束を検査する。table 10 は要約を伝送しないため、伝送値との比較件数は新版で0になる。
- `formal/Benitoite/Exchange/StandardCatalog.lean` と `formal/SurfaceCheck/{Main,Batch}.lean` で三文書の照合を共有した。標準表を持つ文書は版番号が古くても新版の版検査へ渡す。`formal/Benitoite/Exchange/Builtins.lean` の網羅性用の表の入口も同様にした。旧 adapter は L.06am の撤去対象である。
- `scripts/check-formal.sh`、`scripts/check/{formal_plan,test_policy}.py` と `crates/benitoite/tests/desugar_export/{check_at,check_batch3,check_named}.py` を三文書の呼出しへ移した。現役の `exchange-manifest.json` は corpus 19・table 10・coverage 8 を要求する。全入力の分類と固定件数の更新は R50.18a の受け持ちである。
- `formal/tests/test_{named,try,width,range}_exchange.py` と `formal/tests/test_range_{sources,budget_sources,rejections}.py` の引数または試験を更新した。try の正例を使い、corpus 17・18、表8・9、網羅性7の版番号を版の診断で拒む試験を復帰した。

### `request-widen-rejected` の判定差

独立入力の corpus 19 は、関数のパラメータに `opaqueApp(Http.RequestIn, [], EP)`、束縛の注釈に `opaqueApp(Http.RequestIn, [], EP_WIDE)` を持つ。表層と核の呼出しの `ranges` はともに `[EP, EP_WIDE]` である。builtins 10 の `Http.widenRequestIn` は標準表中の同じ鍵を選ぶ。標準表の `valKinds` は `Http.RequestIn` を endpoint とし、`admitsR` は位置1が位置0を覆うことを要求する。stdlib 10 は同じ標準表を指定する。これは R50.08c で決めた `opaqueApp` と添字の契約に一致する。 [交換の契約](../r50.08c/results.md#交換の契約の確定)

`CanonicalNames.V19.normalizeOpaqueApplications` は標準の型の鍵と arity を照合する。`Ty.toRelease` は `opaqueToRelease` を通して `Ty.opaque "Http.RequestIn" EP` へ移す。正規名は `OpenScopeAccept.Rule.requestWiden.typeName` と一致するため、`OpenScopeAccept.selectExpr` が元パラメータ型から EP を選ぶ。`OpenScopeAccept.acceptSelection` は呼出しの位置0にある EP がその EP を覆うことを確認する。行き先 EP_WIDE は標準の範囲の許容で EP を覆う。旧 fixture の型名は `105:[]` で、旧経路では `sourceRange` の名前の照合に一致せず、局所の由来を要求する `ScopeAccept` の判定で `unknownSource` になった。

`surfaceCheck` は終了0で `"result":{"ok":true}`、`surfaceCheckAll` は終了0で `matched=1`、`nonTopRanges=7` を返す。Rust の固定ソースは終了2、`E0519`、`reason: unknownSource`、`knownUpperBound: Top (all targets)`、`.sample at surface preorder 0` を返す。固定期待は終了1・`unknownSource` のままである。07-04 の「起点と実行時の検査の処理系との対応」は、この形を Lean が元パラメータ型から選び、Rust が局所の由来なしで拒否する既知差と定める。新版で固定期待を満たすには、この形の受理の規則を変更する判断が要る。 [07-04 の対応](../../../../design/07-quality/07-04-formal-semantics.md#起点と実行時の検査の処理系との対応)

範囲の独立期待コアでは、値である直接呼出しの引数を契約順に渡す規則を適用した。旧 fixture はリテラルと局所参照も `letIn` で束縛していた。`Scope.checkPathIn`、`Http.checkRequestIn`、`File.writeTextIn`、`Http.widenRequestIn` の期待コアを現行の規則から書き、範囲・引数位置・期待する受理と拒否の理由を保持した。契約だけを変えた実ソース3件からの書き出しと、独立入力の型・表層・コアが一致した。 [01-12 の脱糖規則](../../../../design/01-spec/01-12-core-calculus.md#契約名を持つ関数と呼び出し)

### test-audit の作成時の関門

| 対象 | 守る契約 | 捕まえる退行 | 既存試験で届かない理由 | 差し込み口 |
|---|---|---|---|---|
| 旧版の拒否 | 新版の入口で corpus・表・網羅性の版を照合する。 | 直前の版への差し替えを受理する、または新版の表を旧 adapter の別の欄の誤りとして断る。 | 残っていた try の版検査は corpus 17・18 と表8・9を対象にしていなかった。 | 不要。新版の try の同一入力を六入口へ渡す。 |
| stdlib の必須欄と入力の同一性 | 脱糖と組込みの比較で、三文書が同じ入力を指す。 | stdlib を読まずに結果を返す、別入力の表から参照を引く。 | 既存の照合は単独の表層検査だけを起動していた。 | 不要。既存の名前付きの対照を二入口にも実行する。 |
| 台本の引数と失敗伝播 | 二入口へ三文書を同じ順で一度ずつ渡し、終了状態を段末まで保つ。 | 引数の欠落、順の違い、後続の成功で比較失敗が消える。 | 既存の自己検査は入口名の有無だけを見ていた。 | 不要。既存の置換プロセスで引数と失敗を確認する。 |

### 完了条件と局所検査

`<bin>` は `<repo>/formal/.lake/build/bin`、`<export>` は `desugar_export` の局所出力先、`<tmp>` は試行ごとの一時ディレクトリである。

| 条件 | 実行したコマンドと結果 |
|---|---|
| 既定 Lean build | `LAKE_LOCK_DIR=<locks> <lake-locked> codex-r50 build` を `<repo>/formal` で実行し終了0。`Build completed successfully (2594 jobs).`、`[lake-locked] wait=951s run=28s rc=0`。`declaration uses 'sorry'` の警告は0件。メモリ上限は `-M 12288`。 |
| 二入口を新版へ接続 | `scripts/check-formal.sh` の `diff_start=` から `program_coverage_start=` の直前までを `awk` で取り出し、実ソースの名前付き出力を置いた `<tmp>` を `output_dir`、`coverage_status=0` として `bash <tmp>/stage.sh` で一度実行した。`golden programs: matched=9 mismatched=0`、`golden functions: matched=42 mismatched=0`、`builtinCheck: inputs=9, prim entries=189, converted=189`、`summary comparisons: 0; mismatches: 0; nonconverged inputs: 0`。両入口と取り出した段は終了0。 |
| 台本と自己検査 | `python3 -B scripts/check/test_policy.py` は `Ran 32 tests in 55.234s`、`OK`。`python3 -B scripts/check/formal_plan.py --self-test` は `legacy commands: 43 direct invocations in order (argv, cwd, output directory)`、`negative cases: 34 refused`。`bash -n scripts/check-formal.sh` は終了0。 |
| 独立 fixture と旧版の拒否 | `python3 -B formal/tests/test_<群>_exchange.py -v` は named 13件、try 8件、batch2 8件、batch3 6件、batch4 15件、batch5 8件、extensible 21件、width 4件、range 9件がすべて `OK`。try の `test_current_input_and_old_version_refusal` は六入口の28対照で版の診断を照合した。named・batch2〜4 の `corpus.json` では、値を直接渡す呼出しの期待コアを 01-12 の規則に合わせた。非値のラムダ・構築器操作と効果を持つ引数の束縛・順序を保持した。 |
| 実ソースの fixture | `python3 -B crates/benitoite/tests/desugar_export/check_batch3.py --rust-dir target/formal-batch3/<群> --report <tmp>/<群>.json` は `blocks` が終了0、`2 inputs, 10 definitions, six entries checked (empty comparisons: [])`。`b3`・`g2`・`g3` は下記の申し送りの理由で終了1。`python3 -B formal/tests/test_batch5_exchange.py --rust-dir target/formal-batch5 -v` は終了0、独立8件と実ソースの照合を通過した。 |
| 名前付き・幅・所属の実ソース | `python3 -B` で `check_named.py` の `check_named` を smoke ごとに実行した。`named-calls`、`named-static-calls`、`named-positional-holes`、`named-annotation-only`、`independent-program`、`extensible-package` が成功した。`generated-record-property` は下記の準備エラーで停止した。`check_rejections` は `six mutations rejected for the intended reason`、`check_width` は `three inputs and all 30 definitions agree`、`check_extensible_package` は `IOErrorKind view and constant declaration package agree`。 |
| 実ソースの範囲と拒否 | `python3 -B formal/tests/test_range_sources.py --exports <range-export> --cli target/debug/benitoite --output <tmp>` は範囲の実ソース17入力の脱糖・組込みの比較を通過し、続く `run_rejections` の `request-widen-rejected` で終了1。`python3 -B` で `test_range_rejections.py` の `compare_contract_counterparts` を直接実行すると、拒否の対照の実ソース3件が `passed comparisons= 3`。同ファイルの `write_inputs`、`one_input`、`invoke` を使う16群の `surfaceCheck` と `surfaceCheckAll` の局所照合は `groups=16 mismatches=1 [('request-widen-rejected', 0, 0, {'ok': True}, 7)]`。Rust の `target/debug/benitoite test --check crates/benitoite/tests/desugar_export/range-sources/request-widen-rejected.bnt` は終了2・E0519。 |
| 範囲の予算 | `python3 -B formal/tests/test_range_budget_sources.py --rust-dir <budget-export> --output-dir <tmp>` は終了0。`last-run-exceeded` と `inner-exceeded-outer-recovered` は脱糖・組込みが終了0、二つの表層入口が終了1・`budgetExceeded`。`numbering-stop` は既存の契約どおり Rust の番号付け限界だけを検査した。 |
| Rust・差分 | `CARGO_NET_OFFLINE=true cargo test -p benitoite --test desugar_export` は `84 passed; 0 failed; 2 ignored`。 `CARGO_NET_OFFLINE=true cargo clippy -p benitoite --all-targets -- -D warnings`、`cargo fmt --all -- --check`、`git diff --check 0304e010b26364735cfff1f5fb997e1a3a1c7d4a` は終了0。旧 fixture を投影する規則試験 `CARGO_NET_OFFLINE=true cargo test -p benitoite --lib exchange_tests::typed_try_exchange_matches_independent_corpus_ten -- --exact` も終了0、`1 passed`。 |

`python3` の `ast.parse` と `json.loads` で変更した Python 13ファイルと JSON 5ファイルを読めた。独立 corpus の変更は named 4件、batch2 2件、batch3 5件、batch4 15件の期待コアの本体だけであり、表層・定義数・双方の範囲添字を変えていない。

### Lean の公理と範囲の確認

`LAKE_LOCK_DIR=<locks> <lake-locked> codex-r50 env lean -M 12288 <tmp>/axioms-and-probe.lean` を `<repo>/formal` で実行し、`[lake-locked] wait=483s run=4s rc=0`。三入口の `Main.lean` を一時ファイルの名前空間 `VerifyDesugarDiff`、`VerifyBuiltinCheck`、`VerifySurfaceCheck` に置き、同じ定義の `#print axioms` を実行した。出力の改行を一行にそろえた。

```text
'Benitoite.Exchange.V19.StandardDocument.readInputs' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.StandardDocument.comparisonInput' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.readBuiltins' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.VerifyDesugarDiff.compareInputWith' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.VerifyDesugarDiff.encodeV19OpaqueApplications' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.VerifyDesugarDiff.compareCorpus' depends on axioms: [propext, Classical.choice, Quot.sound]
'VerifyDesugarDiff.compareInput' depends on axioms: [propext, Classical.choice, Quot.sound]
'VerifyDesugarDiff.run' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.VerifyBuiltinCheck.validateWith' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.VerifyBuiltinCheck.runLegacy' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.VerifyBuiltinCheck.runV19' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.VerifyBuiltinCheck.writeReport' depends on axioms: [propext, Classical.choice, Quot.sound]
'VerifyBuiltinCheck.run' depends on axioms: [propext, Classical.choice, Quot.sound]
'VerifySurfaceCheck.run' depends on axioms: [propext, Classical.choice, Quot.sound]
'SurfaceCheck.Batch.run' depends on axioms: [propext, Classical.choice, Quot.sound]
```

同じコマンドで `test_range_rejections.py` の `one_input` が出力した `request-widen-rejected` の三文書を `prepareCanonical` まで進めると、パラメータの型は `Http.RequestIn`、そのポートは `443..443` であった。出現0の選択はその範囲を `source` とし、契約列のポートは `443..443`、`80..443` であった。同じ本体について `selection accepted: true`、`closed origin rejected: 0, "unknownSource"` を得た。

指定の Rust 本体の差分検査は `grep` 終了1、該当0行である。この回の `.rs` の編集は0件である。

```sh
git diff 597d2c1220c6d567a778c7ee123b0c6518221f26 -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### 申し送り

- `request-widen-rejected` は範囲の読み方と必須判定まで確認した。正式な受理の規則を変える判断が必要であり、単位の完了条件は未達である。
- 標準本体の接続を後続の L.06ad〜ak へ引き渡す。実ソースの `b3` は `Benitoite.Failure.toResult`、`g2` は `Benitoite.Log.attribute`、`generated-record-property` は `Benitoite.Result.mapError`、batch2 の `op` と `failure` はそれぞれ `stdlib:Benitoite.Trait.Trait.Show[String]`、`Benitoite.Failure.fromResult` の本体の鍵を表層の準備段階で引けなかった。batch2 の `character` は同じ局所検査に成功した。 [標準本体の割り当て](../r50-l.06/redesign.md)
- `g3` の `checked-lists/main (fn:50)` は `desugarDiff` が終了1である。`definition.body.letIn.body.letIn.body.letIn.body.letIn.body.letIn.bound.letIn.bound.letIn.body.letIn.bound.ret.value.lam.body.letIn.body.app.callee.fnRef.tys[0]` で、Lean 側は長さが正である篩付きリスト、Rust の核は基のリストを持つ。
- `check_at.py --self-test` は `2 accepted, 22 rejected`。At の実ソースの `at-entry` と `at-runtime` は終了1、`At: stale desugar report`。`with-at-value` と `runtime-ab` の `definition.body.letIn.bound` では、Lean の `Example.pathBases` への通常の適用と Rust の `issuePathBases` が不一致である。比較報告の `actualDefinition` は標準参照を正規化した核であり、台本の同一性の照合先は元の参照鍵を持つ核である。この二つの形と発行の不一致を分けて処置する必要がある。
- 版17・18の旧 adapter の撤去と、corpus と builtins の record の印をともに `false` にして構成子の `fields` を残す負例は L.06am の受け持ちである。`StandardDocument.readInputs` を呼ぶ新版の処理、脱糖と組込みの旧 arity の腕、`readBuiltins` と `SurfaceCheck` の版の分岐が重なる。
- 作業末の work、sandbox 外の試験、別機、全比較、独立レビューは未実施。上記の比較差と準備の拒否は sandbox の既知の失敗に該当しない。

## 続き（三回目）

基準 B_WORK は `c361851e007a90cdd70a60f57c5e5a16733694fa`、ブランチは `m014/r50-l.06al` である。

### 変更と編集の範囲

- `formal/DesugarDiff/Main.lean` は、旧版と分岐した後の corpus 19 の核の書き出しで、呼出しの型実引数の篩を再帰的に消す。`g3` の `checked-lists/main (fn:50)` の三箇所では、別名の展開が済んだ型が脱糖後の `fnRef.tys[0]` に渡っていた。処理系はこの位置の `CheckedLength`、`CheckedIndex`、`NonEmptyList` の篩を `ir/desugar.rs` の `State::targs` で消す。Lean も脱糖結果から比較用の核を作る段で消し、入力の表層と核のヘッダの検査用注釈は保持する。Rust が書いた核は正規鍵に解決した後、そのまま比較に用いる。
- 同じ新版の書き出しで、照合済みの builtins 行が発行と定める鍵の引数なしの適用を `issuePathBases` に写す。実ソースの `Benitoite.IO.Process.pathBases` は、stdlib の参照によって `Example.pathBases` に解決される。型・効果・範囲・値の引数を一つでも持つ発行の適用は拒否する。 [交換の契約](../r50.08c/results.md#交換の契約の確定)
- `crates/benitoite/tests/desugar_export/check_at.py` は一時の出力先へ `desugarDiff` の報告を作り直し、入力の同一性、定義の範囲、終了状態と件数を照合する。Lean と Rust の核の全欄は `desugarDiff` が標準鍵に解決して比較する。台本はこの報告の差を同じ正規鍵の核の上で判定する。Rust が別に書き出した専用核は、同じ元の鍵を使う Rust の通常核と比較して、At の引数・添字・周囲の項を確かめる。
- `crates/benitoite/tests/desugar_export.rs` と `desugar_export/scope_tables.rs` で、過去の比較だけが読んだ `known-scope-failures.json`、`record-accessors-corpus.json`、`scope-tables-{corpus,builtins,expected}.json` の書き出しを外した。既存の範囲の診断・除外、レコードの篩、標準署名と表の独立期待の試験は残した。
- `crates/benitoite/tests/desugar_export/interval.rs` と `interval/{prepare-range.py,README.md}` は、現役の Range の補助台本が読む corpus と表を19/10へ移した。既存の新版書き出しを再利用し、旧版専用の `write_exchange` を撤去した。Range の同定には `range-bindings.json`、区間の読者には独自の文書を使う。これら二つの文書の契約は維持した。

### 設計者への申し送り

`request-widen-rejected` は二回目の記録と同じ状態である。`python3 -B` で `formal/tests/test_range_rejections.py` の `write_inputs` と `one_input` を使い、固定期待からこの入力の三文書を一時ディレクトリに書いた。同ファイルの `invoke` に選択 `fn:901` を指定した `surfaceCheck` は終了0で `{"ok":true}`、`surfaceCheckAll` は終了0で `matched=1`、`nonTopRanges=7`。`target/debug/benitoite test --check crates/benitoite/tests/desugar_export/range-sources/request-widen-rejected.bnt` は終了2、`E0519`、`reason: unknownSource`、`knownUpperBound: Top (all targets)`、`.sample at surface preorder 0`。固定期待は `unknownSource` の拒否であり、受理規則とともに設計者の判断に渡す。

### 標準本体の申し送り

| 実ソースの比較 | 未接続の本体の正規鍵 | 入力内の鍵 |
|---|---|---|
| `b3` の `failure` | `Benitoite.Failure.toResult` | `fn:539` |
| `g2` の `log-standard` | `Benitoite.Log.attribute` | `fn:534` |
| `generated-record-property` | `Benitoite.Result.mapError` | `fn:248` |
| `g3` の `checked-lists` | `Benitoite.Result.mapError` | `fn:227` |
| batch2 `op` | `stdlib:Benitoite.Trait.Trait.Show[String]`、メソッド本体 `stdlib:Benitoite.Trait.Trait.Show[String].show` | `impl:6228`・`impl:6221`・`impl:6220`・`impl:6230`・`impl:6246`、`meth:542`〜`meth:544` |
| batch2 `failure` の `failure-polymorphic` | `Benitoite.Failure.fromResult` | `fn:539` |

各正規鍵は実ソースの stdlib の `functions[].bodyKey` 又は `impls[].bodyKeys` で確認した。標準本体の実現と実入口への接続は L.06ad〜ak に渡す。

### test-audit の作成時の関門

| 対象 | 守る契約 | 捕まえる退行 | 既存試験で届かない理由 | 差し込み口 |
|---|---|---|---|---|
| `g3` の実ソース | 脱糖した核の型実引数が、同じ入力の Rust の核と一致する。 | 展開後の標準の篩が核の型実引数に残る。 | 型検査を単独で通す試験では、脱糖時の型実引数を照合できない。既存の `check_batch3.py` の `g3` が実際に失敗した。 | 不要。既存の corpus 19 と `desugarDiff` を使う。 |
| At の実ソース | 発行を専用の核の項で表し、At の引数・添字・周囲の項を保持する。 | 発行が通常の適用になる、異なる鍵の空間で報告を照合して失敗する、古い報告を使う。 | At の手書きの専用核の試験には、stdlib 参照を持つ実ソースの発行と比較報告の更新がない。 | 不要。既存の `check_at.py` と Rust の `at-entry`・`at-runtime` を使う。 |
| Range の台本 | 実ソースを新版の本文に接続し、固定の範囲の例と先行順の定義を得る。 | 旧 corpus を受ける、移行で定義や Range の呼び出しの同定を落とす。 | 区間文書の試験は、この補助台本の corpus の版を検査しない。 | 不要。現役の `prepare-range.py` を起動する。 |

### 検査

| コマンド | 結果 |
|---|---|
| `CARGO_NET_OFFLINE=true cargo test -p benitoite --test desugar_export` | 終了0、`84 passed; 0 failed; 2 ignored`。範囲の診断・除外、独立した署名と表、取得関数の篩、Range の書き出しの四試験も `ok`。 |
| `CARGO_NET_OFFLINE=true cargo clippy -p benitoite --all-targets -- -D warnings`、`cargo fmt --all -- --check` | ともに終了0。Clippy は `Finished dev profile … in 10.00s`。 |
| `python3 -B crates/benitoite/tests/desugar_export/interval/prepare-range.py <range-export>` | 終了0、`15例・65定義の元Surfaceと番号対応を保存`。corpus 19・builtins 10・stdlib 10・coverage 8 の入力鍵が各11件で同じ順であり、三文書の標準表識別子も一致した。corpus の版だけを17に変えた一時入力は終了1、`Range input requires corpus version 19`。 |
| `python3 -B scripts/check/test_policy.py` | 終了0、`Ran 32 tests in 37.417s`、`OK`。 |
| `LAKE_LOCK_DIR=<locks> <lake-locked> codex-r50 build` | `<repo>/formal` で実行し終了0、`Build completed successfully (2594 jobs).`、`[lake-locked] wait=783s run=5s rc=0`。`sorry` の警告0件。 |
| `<bin>/desugarDiff target/formal-batch3/g3/{corpus,builtins,stdlib}.json <tmp>/g3.json` | 基準は終了1、`checked-lists/main (fn:50)` の `fnRef.tys[0]` が不一致。変更後は終了0、`golden programs: matched=1 mismatched=0`、`golden functions: matched=8 mismatched=0`。 |
| `python3 -B crates/benitoite/tests/desugar_export/check_batch3.py --rust-dir target/formal-batch3/<群> --report <tmp>/<群>.json` | `blocks` は終了0、`2 inputs, 10 definitions, six entries checked (empty comparisons: [])`。`b3`、`g2`、`g3` は脱糖と組込みを通過し、表層の入口がそれぞれ `Benitoite.Failure.toResult`、`Benitoite.Log.attribute`、`Benitoite.Result.mapError` に `unknown standard function body key` を返した。 |
| `python3 -B crates/benitoite/tests/desugar_export/check_at.py <at-entry-export>` と同じ形の `<at-runtime-export>` | ともに終了0。`At correspondence: 37 inputs, 31 At occurrences matched` と `At correspondence: 1 inputs, 1 At occurrences matched`。定義はそれぞれ45件・4件。`at-runtime` では一時の出力先に旧報告の代わりの印を入れ、新たな報告に置き換わったことも確認した。基準の実行ファイルに修正後の台本を組み合わせると、`runtime-ab/main (fn:46)` の `definition.body.letIn.bound` の差を報告して終了1となる。 |
| `<bin>/desugarDiff <mutated-corpus> <builtins> <stdlib> <tmp>/report.json` | 二つの一時入力で終了1、不一致は各1件。`g3` の Rust 側の核だけに長さが正という篩を戻すと `fnRef.tys[0]` の差が出た。`runtime-ab` の Rust 側の `issuePathBases` を通常の適用に変えると `definition.body.letIn.bound` の差が出た。 |
| `python3 -B crates/benitoite/tests/desugar_export/check_at.py --self-test` | 終了0、`At correspondence selftest: 2 accepted, 22 rejected`。 |
| `python3 -B formal/tests/test_<群>_exchange.py -v` | named 13件、try 8件、batch2 8件、batch3 6件、batch4 15件、batch5 8件、extensible 21件、width 4件、range 9件の計92件が `OK`。新版の旧版拒否の対照も通過した。 |

`<bin>` は `<repo>/formal/.lake/build/bin`、`<tmp>` と `<*-export>` は局所の書き出し先である。`git diff --check c361851e007a90cdd70a60f57c5e5a16733694fa` は終了0であった。

`formal/DesugarDiff/Main.lean` の一時コピーに `#print axioms` を足し、`LAKE_LOCK_DIR=<locks> <lake-locked> codex-r50 env lean -M 12288 <tmp>/axioms.lean` を `<repo>/formal` で実行した。終了0、`[lake-locked] wait=0s run=3s rc=0`。

```text
'_private._stdin.0.eraseCoreTypeArgument' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.encodeV19Core' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.compareCorpus' depends on axioms: [propext, Classical.choice, Quot.sound]
'run' depends on axioms: [propext, Classical.choice, Quot.sound]
```

### 撤去の境界と引き継ぎ

`git grep` で撤去した旧三系統の出力名を `scripts`、`formal`、`crates` から探し、現役の起動参照がないことを確認した。残る `try-exchange/corpus.json` の版17は、独立 corpus 10 を照合する Rust の規則試験への投影に使う。区間文書の `surfaceVersion` は、その文書の独自契約に従う。Lean の旧 adapter と record の欄の不整合の負例は L.06am が受け持つ。`formal/DesugarDiff/Main.lean` では corpus 19 の `encodeV19Core` と入力ごとの発行鍵を残し、旧 arity の腕が撤去の対象となる。R50.13 と R50.16b に、`export_interval_range` の副文書が corpus 19・table 10 に切り替わった箇所を申し送る。

単位の開始基準 `597d2c1220c6d567a778c7ee123b0c6518221f26` と今回の基準で、指定された `git diff -- crates/benitoite/src` の `unwrap`・`expect`・整数型への `as` の追加行を検索した。双方とも `grep` 終了1、該当0行である。作業末の work、sandbox 外の試験、別機、全比較、独立レビューは未実施。

## 続き（四回目）

基準 B_WORK は `3240c06a137bc696e2f1ef21e0f38b39d15cd357`、ブランチは `m014/r50-l.06al` である。

### 固定期待の更新

`formal/tests/test_range_rejections.py` と `crates/benitoite/tests/desugar_export/range-sources/expected.json` の `request-widen-rejected` に、処理系の拒否と Lean の受理を照合する分類を設定した。固定期待の横に、仕様 01-06 の射影・拡大の精度の制限（docs/todo の TODO-341）と、Lean の `CheckAccept.acceptDef` が `OpenScopeAccept` で元の引数の宣言型の範囲を選ぶ根拠を書いた。Lean の二つの表層入口の受理と非 Top の範囲 7 件を確かめる。処理系側は、拒否の記録に診断が一つあり、`E0519`、`reason: unknownSource`、`knownUpperBound: Top (all targets)` と対象の位置がそろうことを同じ試験で確かめる。 [仕様 01-06](../../../../design/01-spec/01-06-type-system.md#L73)

### 比較側の正規化の調査

二つの案の採用は保留した。篩の消去を `Surface.desugarProgram` の核へ移すと、既存の署名を保つ `Surface.desugar_typed` の型付けが成り立たない例がある。比較側の消去についても、現行の核で型と意味を保つ一般の補題には反例がある。[脱糖の型の保存](../../../../../formal/Benitoite/Release/Refinement/Surface/Theorems.lean#L393)

- `V_Fun` と `V_Prim` は型実引数を `instantiatedTel` に渡す。corpus 19 の一時入力で `id[T](value: T) -> T` を定義し、`Integer{0 ≤ #0}` の引数を受けて同じ型を返す定義から呼び出した。呼出しの型実引数が `Integer{0 ≤ #0}` なら `surfaceCheck` は終了0、`{"ok":true}`。反例は呼出しの型実引数だけを `Integer` にしたもので、終了1、`type or certificate check failed`、位置 `[0,1,1]` となった。`desugarDiff` に同じ表層を渡すと、期待する核に篩を残した版では `definition.body.app.callee.fnRef.tys[0]` が1件不一致で終了1、核のその一欄から篩を外した版では2定義一致で終了0となった。 [核の型付け](../../../../../formal/Benitoite/Release/Refinement/Typing.lean#L167)
- `E_Fun` は型実引数を本体へ代入する。組込みの応答でも `RefinementCheck.delta` が型実引数を読み、`Refinement.check[Integer, Integer{0 ≤ #0}](-1)` は `Result.Error` を返す。型実引数の篩を消すと述語の検査がなくなり、同じ応答関数は `Result.Ok` を返す。この例は核の意味についての反例である。 [関数の遷移](../../../../../formal/Benitoite/Release/Refinement/Semantics.lean#L128)・[組込みの応答](../../../../../formal/Benitoite/Release/Refinement/RefinementCheck.lean#L68)・[既存の型付きの例](../../../../../formal/Benitoite/Release/Refinement/CheckErasureExamples.lean#L21)
- 発行は `Builtins.CoreAssumptions.pathBases_apply_destination` が、通常の適用から同じ鍵の `issuePathBases` への無ラベルの一歩と到達先の型を示す。発行イベントは次の `E_IssuePathBases` の一歩で出る。既存の脱糖は `opPrim` と表層だけを受け取り、`desugar_typed` は任意の `B` を取る。発行の適用を脱糖で特殊化するには、交換で照合した発行の分類と、この定理の `B.sig` の条件を結ぶ必要がある。 [到達先の型付け](../../../../../formal/Benitoite/Release/Refinement/ConstraintAssumptions.lean#L195)・[発行の遷移](../../../../../formal/Benitoite/Release/Refinement/Semantics.lean#L96)

一時入力の再現には `test_range_exchange.py` の `header`、`definition`、`corpus_input`、`builtin_input`、`stdlib_input` を使った。`fn:900` の型仮引数を `tparams=[[false,false]]`、`tparamKinds=["value"]`、引数と戻り値を `tvar 0` とし、本体を `local 0` とした。`fn:901` の引数と戻り値は上記の篩付き整数、値引数は `local 0` 一つである。`surfaceCheck` には三文書、`golden`、入力名、報告先、`fn:901` の順で渡した。`desugarDiff` には同じ三文書と報告先を渡した。

### test-audit の作成時の関門

| 問い | `request-widen-rejected` の固定期待 |
|---|---|
| 守る契約 | 元の引数の宣言型の範囲を選ぶ Lean は受理し、局所の由来がない処理系は `E0519 / unknownSource` で拒否する。この向きの差だけをこの入力に許す。 |
| 捕まえる退行 | Lean が選んだ範囲を失って拒否する、処理系が受理する、コード・理由・添字・検査箇所が変わる、処理系の拒否記録が欠ける。 |
| 既存試験で届かない理由 | Rust の単独試験は Lean の受理を検査しない。範囲の比較の既存行を更新し、同じ行で両側を照合した。 |
| 差し込み口 | 不要。既存の二つの Lean 入口と Rust の実ソースの診断を使った。 |

### 局所の検査

| コマンド | 結果 |
|---|---|
| `CARGO_NET_OFFLINE=true cargo test -p benitoite --test desugar_export` | 終了0、`84 passed; 0 failed; 2 ignored`。 |
| `CARGO_NET_OFFLINE=true cargo clippy -p benitoite --all-targets -- -D warnings`、`cargo fmt --all -- --check` | ともに終了0。 |
| `LAKE_LOCK_DIR=<locks> <lake-locked> codex-r50 build` | `<repo>/formal` で起動し、共有ロック待ちが20分に達したため停止した。ビルド出力は0行で、今回のビルドと `sorry` の確認は未実施。同じ Lean コードの三回目の記録では終了0、`Build completed successfully (2594 jobs).`、`sorry` の警告0件。 |
| `python3 -B scripts/check/test_policy.py` | 終了0、`Ran 32 tests in 51.454s`、`OK`。 |
| `python3 -B formal/tests/test_<群>_exchange.py` | named 13、try 8、batch2 8、batch3 6、batch4 15、batch5 8、extensible 21、width 4、range 9 の計92件が `OK`。新版の旧版拒否の対照も通過した。 |
| `python3 -B` で `runpy.run_path("formal/tests/test_range_rejections.py")["run_rejections"](<range-export>, <tmp>)` を直接実行 | 終了0、`status: passed`、`groups: 16`、`definitions: 26`、`nonTopRanges: 56`、`rustRejectsLeanAccepts: 1`。 |
| `python3 -B formal/tests/test_range_sources.py --exports <range-export> --cli target/debug/benitoite --output <tmp>` | 拒否比較は `status: passed`、独立16群、Rust の拒否8件、許可した向きの差1件、準備での拒否0件であった。対象行は `lean: {"ok":true}`、`rustCode: E0519`、`rustReason: unknownSource`、`nonTopRanges: 7`。全段は終了1で、`surface check mismatches: old-ip, request-errors`。脱糖と組込みの対象は実ソース17群・20定義である。 |
| `target/debug/benitoite test --check crates/benitoite/tests/desugar_export/range-sources/request-widen-rejected.bnt` | 終了2、`error[E0519]`、`reason: unknownSource`、`knownUpperBound: Top (all targets)`、`.sample at surface preorder 0`。 |
| `python3 -B` で `test_range_rejections.py` の `run_rejections` に、Rust の拒否記録の一欄を変えた一時出力を渡す | 対象行の欠落は `missing Rust diagnosis for the accepted difference`、`E05190` への変更は `('request-widen-rejected', [])`、`notCovered` への変更は `('request-widen-rejected', 'unknownSource', …)` の `AssertionError`。 |
| `<bin>/desugarDiff target/formal-batch3/g3/{corpus,builtins,stdlib}.json <tmp>/report.json` | 終了0、`golden programs: matched=1 mismatched=0`、`golden functions: matched=8 mismatched=0`。現行の比較側の書き換えを経た結果である。 |
| `python3 -B crates/benitoite/tests/desugar_export/check_at.py` に `--self-test`、`<at-entry-export>`、`<at-runtime-export>` を個別に渡す | いずれも終了0。`2 accepted, 22 rejected`、`37 inputs, 31 At occurrences matched`、`1 inputs, 1 At occurrences matched`。 |
| `<bin>/desugarDiff <mutated-corpus> <builtins> <stdlib> <tmp>/report.json` | `g3/checked-lists/main` の Rust 側の核で `fn:227` の `fnRef.tys[0].list.elem.base.name` を `Integer` から `String` に変えると終了1、同じ欄の不一致1件。 `runtime-ab/main` の Rust 側の `issuePathBases.name` を `Wrong.issue` に変えると終了1、`Example.pathBases` との不一致1件。同じ実ソースの表層の発行に `unit`、ラベル `extra`、位置0を追加すると終了2、`invalid desugared issuer application: Example.pathBases`。 |

`<bin>` は `<repo>/formal/.lake/build/bin` である。`git diff --check 3240c06a137bc696e2f1ef21e0f38b39d15cd357` は終了0。今回の基準と単位の開始基準 `597d2c1220c6d567a778c7ee123b0c6518221f26` の双方で、次の検索は `git diff` が終了0、`grep` が終了1であり、該当行はなかった。

```sh
git diff <base> -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### 完了条件と申し送り

現役の独立 fixture の corpus 19・table 10 と旧版拒否の対照は再確認した。撤去した旧出力の `known-scope-failures.json`、`record-accessors-corpus.json`、`scope-tables-{corpus,builtins}.json` を `git grep -n` で `scripts`、`formal`、`crates` から検索し、参照0件を確認した。`scope-tables-expected.json` は既存の Rust の固定期待として `include_str!` で読む。Lean の旧版 adapter の撤去は L.06am が担当する。編集範囲の追加はない。

標準本体は三回目の一覧に従い L.06ad〜ak へ渡す。範囲の段が拒否比較を通過した後に、`old-ip` の `Benitoite.Scope.checkHost`（`fn:637`）と `request-errors` の `Benitoite.Network.Http.clientRequest`（`fn:700`）も表層の準備で `unknown standard function body key` となった。各鍵は実ソースの stdlib の `functions[].bodyKey` から確認した。

脱糖の正規化については、上記の反例を受け、証明の対象に消去前の型情報をどう保持するか、また処理系の核との対応で比較する項をどの段で定めるかの判断が残る。このため今回のレビュー条件は未達である。作業末の work、sandbox 外の試験、別機、全比較、独立レビューは未実施。

## 続き（五回目、Claude）

基準 B_WORK は `8c28022dabcd4916e1257f4895a8ab6722dd072c`、ブランチは `m014/r50-l.06al` である。設計者の指示により、ビルドと試験はすべて別機で走らせた。Lean は共有の台本で推論サーバへ送り、Rust の統合試験と Clippy・fmt は別の作業機で、Lean の道具を呼ぶ試験は推論サーバで走らせた。

### 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/tests/desugar_export/exchange.rs` | 発行の適用の書き出しで `issuePathBases` への書き換えを外し、IR の通常の適用のまま書く。引数・型・効果・範囲が空であることの照合は残した |
| `crates/benitoite/tests/desugar_export/named.rs` | `environment-complete` の核の期待を、発行の通常の適用 `app(prim Benitoite.IO.Process.pathBases [] [] [], [])` に改めた |
| `formal/DesugarDiff/Main.lean` | `encodeV19Core` から発行の適用の書き換えを外し、入力ごとの発行の一覧の受け渡しを除いた |
| 本記録 | 五回目の結果 |

前回の基準のコミットにある `request-widen-rejected` の期待の更新（`formal/tests/test_range_rejections.py`・`crates/benitoite/tests/desugar_export/range-sources/expected.json`）は、今回は変えずに検査した。

### 1. `request-widen-rejected` の期待

固定の期待は `rust-rejects-lean-accepts` であり、設計者の決定どおり「Lean は受理し、処理系は E0519 / unknownSource で拒否する」の向きの差として許す。根拠は期待の横のコメント（`test_range_rejections.py` の `EXPECTATIONS`）に、仕様 01-06 の射影・拡大の精度の制限の段落、docs/todo の TODO-341、Lean の実入口 `CheckAccept.acceptDef` が `OpenScopeAccept` で元の引数の宣言型の範囲を選ぶ規則として書いてある。`expected.json` は JSON でコメントを持てないため、分類の値だけを持つ。期待は規則から決めたものであり、出力から作っていない。

同じ試験が両側を確かめる。Lean の側は `desugarDiff` の一致、`surfaceCheckAll` の一致1件と非 Top の範囲7件、`surfaceCheck` の `{"ok": true}` を要求する。処理系の側は、拒否の記録が診断をちょうど一つ持ち、その診断が `E0519`、`reason: unknownSource`、`knownUpperBound: Top (all targets)`、`.sample at surface preorder 0` であることを要求する。

### 2. 比較の道具の側の正規化

前回の比較の道具は、Lean の脱糖の結果に二つの書き換えをしていた。(b) 発行の通常の適用を `issuePathBases` に置き換える書き換えは撤去した。(a) 核の型実引数の篩を消す書き換えは、推す形も代わりの形も今の核の規則と定理の言明のままでは満たせないため、変えずに残し、判断を求める。

#### (b) 発行の適用: 比較の側と処理系の書き出しの両方から書き換えを外した

仕様 01-12「篩を含む状態の型付け」は、`Comp.Source` が `issuePathBases` の直接の構築を拒むと定める。`issuePathBases` は `E_PathBasesApply` の一歩で現れる実行時の形であり、ソース由来の核は通常の適用 `app(prim b [] [] [], [])` を持つ。Lean の脱糖の結果はこの形であり、処理系の IR（`c::ValKind::Builtin` の適用）もこの形である。前回まで `issuePathBases` を書いていたのは、R50.08b が処理系の書き出し（`exchange.rs`）に足した書き換えである。比較の道具の書き換えは、これに合わせて Lean の結果を書き直していた。

そこで両方の書き換えを外し、Lean の脱糖の結果と処理系の IR を、そのままの形で比べるようにした。推す形のとおり `desugarDiff` は Lean の核を書き直さず、脱糖の定義・定理の言明・核の規則は変えていない。正規化を Lean の脱糖へ移す必要もない。両側が同じ形を作るからである。Lean の読者は `prim` と `issuePathBases` を同じ正規名の規則で読む（`CanonicalNames` の `"prim" | "primName" | "issuePathBases"`）ため、名前の解決は変わらない。

#### (a) 核の型実引数の篩: 判断を求める

処理系の脱糖は、核の型実引数の篩を消す（`ir/desugar.rs` の `State::targs` と `var` の `erase_refinements`。設計書 02-06 は「篩を消した下位 IR」と書く）。Lean の脱糖は篩を残す。比較の道具の `eraseCoreTypeArgument` は、この差を Lean の側を消して埋めていた。二つの形を確かめた結果は次のとおりである。

- 推す形（脱糖へ移す）は成り立たない。四回目の記録の反例 `id[T](value: T) -> T` を `Integer{0 ≤ #0}` で呼ぶ定義では、型実引数の篩を消した核は、`V_Fun` の `instantiatedTel` が戻り値を `Integer` とし、宣言の戻り値 `Integer{0 ≤ #0}` の型付けを失う。脱糖がこの消去をすると、表層で型付けされた入力から型付けされない核ができ、`Surface.desugar_typed` の言明が偽になる。
- 代わりの形の (i)（正規化の前後で核の型付けと意味が変わらない補題）も、一般には偽である。型付けは上の反例のとおり変わる。意味も、`E_Fun` が型実引数を本体へ代入し、`RefinementCheck.delta` が型実引数を読むため、`Refinement.check[Integer, Integer{0 ≤ #0}](-1)` の応答が `Result.Error` から `Result.Ok` に変わる。処理系の書き出しは `Refinement.check` の核（`ValKind::RefineCheck`）を対象外にしているので、この差は比較の対象内の定義には直接は現れないが、補題として成り立つのは対象を限った形だけである。

このため、比較の側の消去は前回のまま残した。黙って残すのではなく、取りまとめと設計者の判断を求める。考えられる処置は次の三つである。

| 案 | 内容 | 影響 |
|---|---|---|
| A1 | 処理系の IR が呼出しの型実引数の篩を残す（`State::targs` で消さない） | 処理系の本体の変更。コード生成と辞書の選択が型実引数の篩を読むかの確認が要る。本単位の編集の範囲の外 |
| A2 | 処理系の書き出しが、型検査の消去前の型実引数を核に書き、IR の型実引数がその消去と一致することを書き出しの中で照合する。`desugarDiff` は消去をやめる | ラムダの注釈の篩を型検査の結果から書く既存の扱いと同じ方式。IR の `TopFn` などの型実引数から元の節点の型実引数を引く手段が要り、作業量は未見積もり |
| A3 | 比較の側の消去を、型実引数の位置に限った既知の対応として設計書 07-04 に書き、消した位置の件数を報告に出す。対象を `Refinement.check` を含まない定義に限った補題を Lean で示す | 比較が保証する範囲が「処理系の核 ＝ Lean の核の型実引数の篩の消去」に変わる。設計者の了承が要る |

A2 が推す形に最も近い。Lean の結果を書き直さず、処理系の消去は IR との照合で確かめるからである。

`encodeV19Core` に残るもう一つの書き換え、`opaque` から `opaqueApp(name, [], ix)` への変換は、同じ不透明型の交換の符号化を corpus 19 の形にそろえるものである。読者 `Ty.toRelease` は両方を同じ `Ty.opaque` に戻すので、型を変えない。

### 3. 局所の検査

`<D>` は別機の作業木の写しの `target/desugar-diff/claude-r50`、`<bin>` は `formal/.lake/build/bin` である。

| コマンド | 結果 |
|---|---|
| `remote-lake.sh claude-r50 build`（`formal/` で。変更前の一回目は写しを古い基準から増分で作り直した） | 二回目（変更後）は終了0、`Build completed successfully (2594 jobs).`。`declaration uses 'sorry'` は0件。`DesugarDiff.Main` と `desugarDiff:exe` を作り直した。メモリの上限は `lakefile.toml` の `-M 12288` |
| `remote-lake.sh claude-r50 env lean -M 12288 <tmp>/axioms-desugar.lean`（`Main.lean` の写しに `#print axioms` を足した） | 終了0。下記のとおり |
| `CARGO_NET_OFFLINE=true cargo test -p benitoite --test desugar_export` | 終了0、`84 passed; 0 failed; 2 ignored`。`environment-complete` の新しい期待を含む |
| `CARGO_NET_OFFLINE=true cargo clippy -p benitoite --all-targets -- -D warnings`、`cargo fmt --all -- --check` | ともに終了0 |
| `BENITOITE_DESUGAR_DIFF_DIR=<D> cargo test --test desugar_export -- --nocapture --skip export_interval` | 終了0、`80 passed; 0 failed; 2 ignored; 4 filtered out`。局所の比較の入力を書き出した |
| `check_at.py --self-test`、`check_at.py <D>/at-entry`、`check_at.py <D>/at-runtime` | いずれも終了0。`2 accepted, 22 rejected`、`37 inputs, 31 At occurrences matched`、`1 inputs, 1 At occurrences matched`。発行を持つ `with-at-value` と `runtime-ab` の `desugarDiff` は、書き換えなしで全定義が一致した |
| 発行の負例（一時の台本で処理系の核だけを変えて `<bin>/desugarDiff` に渡した） | 発行を持つ2入力の処理系の核は、ともに通常の適用 `{"app":{"args":[],"callee":{"prim":{"name":"Benitoite.IO.Process.pathBases","tys":[],"effs":[],"ranges":[]}}}}` を1件持つ。名前を `Wrong.issue` に変えると終了1、`...bound.app.callee.prim.name` の不一致1件。旧の `{"issuePathBases":…}` の形に戻すと終了1、`...letIn.bound` の不一致1件。引数を一つ足すと終了1、`...bound.app.args.length` の不一致1件。2入力とも同じ結果である。発行を持たない残り35入力では変更する箇所がなく、比較は変わらない |
| `<bin>/desugarDiff <D>/batch3/g3/{corpus,builtins,stdlib}.json <tmp>` | 終了0。型実引数の篩の消去は残したままである |
| `check_batch3.py --rust-dir <D>/batch3/<群>` | `blocks` は終了0、`2 inputs, 10 definitions, six entries checked`。`b3`・`g2`・`g3` は終了1で、表層の入口が `Benitoite.Failure.toResult`、`Benitoite.Log.attribute`、`Benitoite.Result.mapError` に `unknown standard function body key` を返した。三回目の記録と同じ未接続の標準本体である |
| `test_range_sources.py --exports <D>/range-sources --cli target/debug/benitoite --output <tmp>` | 終了1、`surface check mismatches: old-ip, request-errors`。四回目の記録と同じ未接続の標準本体である |
| `runpy` で `test_range_rejections.py` の `run_rejections(<D>/range-sources, <tmp>)` を実行 | 終了0、`status: passed`、`groups: 16`、`definitions: 26`、`nonTopRanges: 56`、`rustRejectsLeanAccepts: 1`、`requiredIndependentExpectationComparisons: 2`。`request-widen-rejected` の行は `lean: {"ok": true}`、`rustCode: E0519`、`rustReason: unknownSource`、`requiredIndex: top`、`nonTopRanges: 7` |
| `python3 -B formal/tests/test_<群>_exchange.py` | named 13、try 8、batch2 8、batch3 6、batch4 15、batch5 8、extensible 21、width 4、range 9 の計92件がすべて `OK` |
| `python3 -B scripts/check/test_policy.py` | 終了0、`Ran 32 tests`、`OK` |
| `git diff --check` | 終了0 |

```text
'_private._stdin.0.encodeV19Core' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private._stdin.0.compareCorpus' depends on axioms: [propext, Classical.choice, Quot.sound]
'run' depends on axioms: [propext, Classical.choice, Quot.sound]
```

指定の Rust 本体の差分検査は、単位の開始基準 `597d2c1220c6d567a778c7ee123b0c6518221f26` と今回の基準の双方で該当0行である（`grep` 終了1）。今回は `crates/benitoite/src` を変えていない。

### test-audit の作成時の関門

| 問い | `environment-complete` の核の期待の変更 |
|---|---|
| 守る契約 | 発行の適用は、IR と Lean の脱糖の結果と同じ通常の適用として書き出す |
| 捕まえる退行 | 書き出しが発行を実行時の形 `issuePathBases` に書き換える、引数・型・範囲を足す、別の名前を書く |
| 既存試験で届かない理由 | 既存の期待は旧の書き換えを固定していた。新しい試験は加えず、同じ行の期待を規則（01-12 の `Comp.Source`）から改めた |
| 差し込み口 | 不要 |

### 編集の範囲の追加

`formal/DesugarDiff/Main.lean` を編集した（比較の道具の書き換えの撤去。判定の中身・定理の言明・交換の形は変えない）。`crates/benitoite/tests/desugar_export/{exchange,named}.rs` は Rust の fixture であり、単位の編集の範囲の中である。交換の欄は変えていない。発行の適用は既存の `app`・`prim` の構成子で書く。

### 申し送り

- (a) 核の型実引数の篩の消去は、上の A1〜A3 のどれにするかの判断を待つ。判断が出るまで、`desugarDiff` の `eraseCoreTypeArgument` は残る。
- 標準本体の未接続（`b3`・`g2`・`g3`・`generated-record-property`・batch2 の `op` と `failure`・範囲の `old-ip` と `request-errors`）は、計画どおり L.06ad〜ak へ引き渡す。
- `crates/benitoite/tests/desugar_export/builtins.rs` の `used_prims` は、読む核の構成子の一覧に `issuePathBases` を残している。書き出しはもう書かないが、読む一覧として残しても検査は弱まらない。
- 作業末の work、全比較、独立レビューは未実施（取りまとめが行う）。
