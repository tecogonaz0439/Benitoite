# R50-L.13 の実装結果

2026-11-24。基準 B_WORK は `9321f7caa9858d1587609e2d7311b9f03c5243dd`、作業ブランチは `m014/r50-l.13` である。[R50.17 の P1 の再現](../r50.17/results.md#p1-の原因と最小の再現) のうち、資源名 11 定義と `width-arithmetic` は Lean の両入口で受理した。プログラムの網羅性の交換を版 9 にし、`at-open-io` の照合を 1 件比較した。未変換の `f04_list_spread` と元の `f02_bindings` には、それぞれ型注釈と束縛型に原因が残る。

## 変更したファイル

| ファイル | 変更 |
|---|---|
| `formal/Benitoite/Exchange/CanonicalNames.lean` | `withE.o` は不透明型の識別名と同じ対応で写す |
| `formal/SurfaceCheck/Batch.lean` | 応答の証明書を、照会の文脈が一致する候補だけに渡す。同じ鍵に異なる文脈がある場合は、応答を受けた候補だけに渡す |
| `formal/Benitoite/Exchange/Refined.lean`、`formal/Benitoite/Exchange/Version.lean`、`formal/CoverageProgramDiff/Main.lean` | プログラムの網羅性を版 9 とし、照合とパターン束縛ごとに `rangeParams` を必須にした。種類の列を読み、参照する範囲変数の番号を宣言の深さと照合する。独立の網羅性は版 8 である |
| `crates/benitoite/tests/desugar_export/exchange.rs` | `match` とパターン束縛の行に、その位置の範囲パラメータを `rvar` の番号順で書く。ハンドラの節では、節の宣言が外側の宣言よりも小さい番号を占める |
| `crates/benitoite/tests/desugar_export.rs`、`crates/benitoite/tests/desugar_export/named.rs`、`crates/benitoite/tests/coverage_export.rs` | 共有の Rust 試験。順に `CorpusStream::finish`、名前付きの交換の書き出し、整数のプログラムの網羅性の書き出しを版 9 にした |
| `formal/tests/{batch2-exchange,batch3-exchange,batch4-exchange,batch5-exchange,extensible-exchange,named-exchange,try-exchange}/coverage-program.json` | 共有の固定例。各文書の版を 9 にし、閉じた照合・束縛の行に空の宣言列を明記した |
| `formal/tests/test_named_exchange.py`、`formal/tests/test_try_exchange.py`、`formal/tests/test_range_exchange.py` | 共有の試験。順に版の期待、版 8 の拒否、開いた範囲の受理と宣言欄・番号の検査を更新した |
| 本記録、[`Axioms.lean`](Axioms.lean)、[`shadow_annotation.py`](shadow_annotation.py) | 公理を表示する台本と、元の交換と同じ右辺に対し `shadow` の束縛型だけに等式を記す診断用の対照を保存した |

## 完了条件と局所の証拠

| 条件 | 結果 |
|---|---|
| (1) 資源名 | `check_handoffs.py golden-prefix` の該当 10 入力。すべて Rust 受理・対象内で、未変換入口が `ok=true`、バッチが `fullyCheckedInputs=1` である。下表の 11 定義はすべて `check.status=accepted`、`category=matched` である |
| (2) 末尾の `match` | `f04_list_spread` の未変換入口は `type or certificate check failed`、`incomplete certificate query collection`。バッチの `fn:43` は `check.status=accepted`、`category=tailMatchNormalized`、`tailMatchPaths=[[0,0,1,0]]`、`nonUnitReplacements=0`。原因は以下のとおりである |
| (3) `shadow` | 元の `f02_bindings` は未変換とバッチの両方で `no progress: no new or changed pending query`。未変換とバッチの初回照会への応答はそれぞれ `unproved/counterexample` 6 件。束縛の型だけを変えた対照では未変換入口が `ok=true`、バッチが `matched=2`、`reused=1`、`additionalQueries=0`。元の入力の受理は未完了である |
| (4) 候補別の再生 | `width-arithmetic` の未変換入口は `ok=true`。バッチは `matched=2`、`mismatched=0`、`reused=4`、`additionalQueries=0`。対象の `fn:43` は `stage=rechecked`、応答は `used=1`、`unused=3`、`rejectedCertificates=0` |
| (5) 開いた範囲の網羅性 | Rust の `at-open-io` の書き出しの照合行は `node=44`、`rangeParams=["path"]`、`scrutineeTy.data.args[0].opaqueApp.ix={"rvar":0}`。比較器は終了 0、`coverageProgramDiff: inputs=1 matches=1 bindings=0 matched=1 mismatched=0 outOfScope=0 fuelExhausted=0`。旧版は終了 2、`unsupported coverage-program exchange version: 8; regenerate with version 9` |

資源の定義の鍵を、元の書き出しとバッチの報告から照合した。

| golden 入力（`testdata/` の下） | 受理した定義 |
|---|---|
| `effects/f04_resources.bnt`、`effects/first-release-with.bnt` | 各 `fn:43` |
| `handlers/c12-discard-reader.bnt` | `fn:45` |
| `io/c12-close-reader-twice.bnt`、`io/c12-process-exit-flush.bnt`、`io/c12-reader-lines.bnt` | 各 `fn:43` |
| `io/c12-with-reader-release.bnt`、`io/c12-with-return-release.bnt`、`io/c12-with-try-release.bnt` | 各 `fn:43` |
| `io/l40-file-resources.bnt` | `fn:43` と `fn:45` |

`f04_list_spread` の未変換の交換では `matchE.ret` が `Unit`、関数の戻り値が `List[Pair[String, Integer]]` である。現行の `E_Match` は注釈の結果型で各腕を検査する。末尾の `E_ReturnTail` は戻り値の型で値を検査するので、`return [pair]` の型と腕の `Unit` が一致しない。バッチの `SurfaceCheck.walkExpr` は末尾で全腕が抜けるときに限り `matchE.ret` を関数の戻り値に置換し、その後で検査する。この置換後の受理は元の注釈を持つ項の受理を示さない。未変換の検査は元の注釈を読ませた。

`f02_bindings` の `B_Bind` は後続を `Γ.extend t` と `Φ.map Pred.lift` で検査する。元の交換の `t` は `Integer` であり、後続の `Pair(x, 2)` は最初の型引数で等式を要求する。鍵 `[0,0,1,1,0,1]`、番号 0 の照会には `v0=2` と `v1=v2` があるが、目標 `v1=v3+1` を導けない。反例 `(2,0,0,0)` はその前提を満たす。01-12「値の束縛の観測関係と値の項置換」の `LetBindingSource.completeLetType` は、由来が推論で元の右辺が `valueOf?` と `toTerm?` を通った値の式を対象とする。二項演算 `x + 1` はその対象にならない。照会器に等式だけを足すと、元の `B_Bind` で後続を独立に再検査する際に根拠が欠ける。

診断用の対照では `B_Bind` が受け取る既存の型欄に、自己値 0 と束縛前の変数 1 を使う `self = old_x + 1` を記した。右辺の二項演算の結果をこの型で検査し、同じ型で後続の文脈を延長するので、01-12 の規則で両入口が受理する。元の交換に対する修正は、右辺の関係を表層の束縛型に反映する書き出しの処置として引き渡す。

`width-arithmetic` の再生では、応答を受けた鍵・候補、前提と結論の元の式、符号化した文脈を確認する。別候補の同じ鍵が異なる文脈を持つ場合、その候補には応答を渡さない。固定の証明書の優先順位、実入口による証明書表の検査、再生の整合性の検査、証明書を除いた再検査による採用判定は従来どおりである。

## 局所の検査

Lean のコマンドは指定の `lake-locked.sh codex-r50` を使用した。以下の `<repo>` は共有の主リポジトリ、`<scratch>` は作業木内の検査用ディレクトリ、`<unit>` は本記録のディレクトリである。Cargo は `CARGO_TARGET_DIR=<共有のビルドの領域>` と `CARGO_INCREMENTAL=0`、書き出しのビルドは `CARGO_PROFILE_TEST_OPT_LEVEL=1` を指定した。

| 検査・コマンド | 観測した出力 |
|---|---|
| `lake-locked.sh codex-r50 build`（`LAKE_LOCK_DIR=<ロックの置き場>`） | 既定のビルド。初回は `SurfaceCheck/Batch.lean` の文書コメントの位置で `unexpected token 'open'`。位置を直した。最終差分は `Build completed successfully (2752 jobs).`、`rc=0`。出力に `sorry` の警告と `sorryAx` はなかった |
| `lake-locked.sh codex-r50 env lean -M 12288 <unit>/Axioms.lean` | `rc=0`。初回の私有名の指定は数値の名前成分の構文で失敗したため、台本で完全名を組み立てて再実行した。出力は下のとおり |
| `python3 -I formal/Benitoite/Release/Refinement/Surface/generate_certificate_scan.py --check` | 終了 0、出力なし |
| `cargo test --offline -p benitoite --test desugar_export --no-run --message-format=json` と `python3 -B <unit>/../r50.17/measure_export.py sample <build-json> <scratch>/golden` | ビルド終了 0。採取は 25.44 秒で golden を通過し、台本が生成側の先頭 100 件の時点で子を停止した（終了 143）。後続の再現台本で golden 832 件と `random-0.bnt` の境界を三文書について照合した |
| `python3 -B <unit>/../r50.17/check_handoffs.py golden-prefix <scratch>/golden/export-sample <scratch>/handoffs <入力名の列>` | 上表の資源 10 入力と `f04_list_spread f02_bindings width-arithmetic` を選択。終了 1 は表の (2) と (3) が残ったためである。バッチの合計は `matched=20`、`tailMatchNormalized=1`、`mismatched=1`、対象外と準備失敗 0 |
| `python3 -B <unit>/../r50.17/trace_formation.py <lake-locked.sh> <scratch>/formation <f04_resources の exchange> <f04_list_spread の exchange>` | 終了 0。`f04_resources` の `[0,0,1]` は `formed=true, observations=0`。`f04_list_spread` の同位置は `formed=false, observations=1`。最初の腕は `subtype list (data Pair ([String, Integer])) <: Unit at [0, 0, 1, 0, 0, 1, 0, 0]`、外側は `subtype Unit <: list (data Pair ([String, Integer])) at [0, 0, 1, 0]` |
| `python3 -B -I <unit>/shadow_annotation.py <shadow の exchange> <対照の exchange>`、`python3 -B <unit>/../r50.17/check_handoffs.py exchange <対照の exchange>/ <scratch>/shadow-check testdata/syntax/f02_bindings.bnt` | 対照の交換と再検査はいずれも終了 0。表の (3) の受理と再利用 1 件を確認した |
| `lake-locked.sh codex-r50 env lean -M 12288 --run <unit>/../r50.17/CheckReplay.lean <width-arithmetic の exchange> <バッチの certificates-0.json>` | 診断の台本は終了 0。旧方式と同じく全候補に表を渡し、`integrityError=true, formationErrors=0` と `supplied certificate rejected` 5 件を再現した。実入口を使った `check_handoffs.py golden-prefix` の `width-arithmetic` 単独の再実行は終了 0 |
| `python3 -B -I <unit>/../r50.16c/compare.py sources <scratch>/at-sources`、`cargo test --offline -p benitoite --test desugar_export scope_tables::at_entry::exports_at_entry_comparison -- --exact --nocapture` | `Rust comparison sources: 33`、`1 passed; 0 failed; 95 filtered out`。Rust は作成した入力一覧を `BENITOITE_AT_ENTRY_SOURCES`、出力先を `BENITOITE_DESUGAR_DIFF_DIR` から読んだ |
| `coverageProgramDiff <at-open-io の coverage> <同じ builtins> <報告>` | 最終ビルドで表の (5) の比較 1 件を再確認した。同じ入力を版 8 とし範囲の宣言欄を削った文書は終了 2、報告なし。宣言欄の欠落と宣言外の番号を検査する固定例も再実行し `Ran 1 test`、`OK` |
| `python3 -B <unit>/../r50.17/check_handoffs.py exchange <at-open-io の交換の接頭辞> <scratch>/at-entrances at-open-io` | 終了 0、同じ書き出しで未変換入口は `ok=true`、バッチは `matched=1` |
| `coverageProgramDiff <整数の accepted-program.json / hole-program.json> <各 builtins> <報告>` | `accepted` は終了 0、`matches=2 matched=2 mismatched=0`。`hole` は終了 1、`matches=1 matched=0 mismatched=1`。両方とも対象外・燃料切れ 0 |
| `cargo test --offline -p benitoite --test coverage_export -- --include-ignored --nocapture` | `6 passed; 0 failed`、`coverage export: 10020 cases (20 boundary, 10000 random)`、`budget stopped: 0` |
| `python3 -B -I formal/tests/test_range_exchange.py`、`python3 -B -I formal/tests/test_named_exchange.py` | それぞれ `Ran 10 tests`、`Ran 13 tests`、いずれも `OK` |
| `python3 -B -I` で `test_batch2_exchange.py` から `test_batch5_exchange.py` の `test_six_entries` と `test_extensible_exchange.py` の `test_six_entries_share_author_external_and_record_views` を指定 | `Ran 5 tests`、`OK`。変更した共通の固定文書を各入口から確認した |
| `python3 -B -I formal/tests/test_try_exchange.py TryExchangeTests.test_current_input_and_old_version_refusal` | `Ran 1 test`、`OK`。版だけの変更とプログラムの網羅性の旧版の形を、入口の版の診断と終了状態で確認した |
| `rustfmt --edition 2024 --check --config skip_children=true <変更した Rust の四ファイル>`、`git diff --check` | 終了 0、出力なし |
| 作業末の work、全比較、別機、独立レビュー | 未実施。作業末の既定 lib・clippy・fmt の一式と全比較は取りまとめの担当である |

検査の対象として指定された Rust 本番コードの差分は空である。以下の `grep` は終了 1、出力なしであった。

```sh
git diff 9321f7caa9858d1587609e2d7311b9f03c5243dd -- crates/benitoite/src |
  grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### 公理の依存

```text
'_private.Benitoite.Exchange.CanonicalNames.0.Benitoite.Exchange.CanonicalNames.renameString' does not depend on any axioms
'Benitoite.Exchange.CanonicalNames.json' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.Refined.coverageProgramVersion' does not depend on any axioms
'Benitoite.Exchange.Refined.versionOf' does not depend on any axioms
'_private.Benitoite.Exchange.Version.0.Benitoite.Exchange.validateCoverageProgramRanges' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Exchange.validateRangeInput' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.exchangeJson' depends on axioms: [propext, Classical.choice, Quot.sound]
'CoverageProgramDiff.RawMatch' does not depend on any axioms
'CoverageProgramDiff.RawBinding' does not depend on any axioms
'CoverageProgramDiff.run' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.TableTrial' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.trialSource' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.tables' depends on axioms: [propext, Classical.choice, Quot.sound]
'_private.SurfaceCheck.Batch.0.SurfaceCheck.Batch.selectUses' depends on axioms: [propext, Classical.choice, Quot.sound]
```

## test-audit の作成時の関門

| 問い | 答え |
|---|---|
| 何を守るか | プログラムの網羅性の公開交換の入口で、束縛内の範囲変数で比較を完了し、宣言の欠落、宣言外の番号、旧版をそれぞれの理由で拒否する契約である |
| どんな退行で失敗するか | 宣言の列を読まず深さ 0 で検査する、宣言を任意欄にする、番号の上限を検査しない、旧版を現在と同じ形として読むと、正例の比較件数又は負例の終了状態・診断が合わない |
| 既存の試験で捕まらない理由 | 閉じた既存の固定例には `rvar` がなく、従来の旧版の試験にはプログラムの網羅性の版 8 がなかった。既存の同じ比較器と変異の試験に追加した |
| 本番の差し込み口は必要か | 必要ない。手書きの JSON と公開の `coverageProgramDiff` を使い、期待する件数・診断は固定した。変更前に開いた範囲を拒否した実入力の証拠は [R50.17 の記録](../r50.17/results.md#p1-の原因と最小の再現) にある |

## 採取資料

| 資料 | バイト数 | SHA-256 |
|---|---:|---|
| golden を含む corpus の一時列 | 42,582,608 | `21ae118abfafc015c140a5350cad1a9c11b436bbb1852b103c1bb3e12313973d` |
| golden を含む builtins の一時列 | 1,383,986 | `9a2ab81b63c87a49f0b229c822099df1dd0e63bae8a0acd753ab0f9efbf01900` |
| golden を含む stdlib の一時列 | 11,565,788 | `e037272195d6cdaedbdb69a9d78fec565a4a70fa8f9a30e32b129ddaf6a90f32` |
| 13 入力の表層比較の報告 | 67,920 | `65bfcabf7974cb97453260488f87be8d1242bc1e3af3aa78f694225a197a774a` |
| 元の `f02_bindings` の未変換入口への応答 | 1,910 | `f9b8288f0c0d7471c9e017a94e737d6546fecccca1d17a0a818c41d11eccd4e9` |
| `f02_bindings` の束縛型を変えた対照の報告 | 8,282 | `5cb05d7fae2b1201d40a1b7122d47aa05659ab292a7f2c04ae20625268f92a93` |
| `f04_list_spread` のバッチ報告 | 20,312 | `52a251d46018dcacc0660ec044768dd778aeaa36c61f8e21614b3fd33ebcf1b1` |
| `f04_resources` と `f04_list_spread` の形成の診断 | 2,420 | `e9f96534f8aabad8dea66b73bca0a67cc5fc3dcec3246d31efbab98024347523` |
| `width-arithmetic` だけの再検査の報告 | 7,938 | `ec75d0b52fb8b795d89a462130fbff94429176b35d871b82befc1ddfbd4f532b` |
| `width-arithmetic` の全候補に表を渡した診断 | 5,593 | `9242c40632c2371f29e816ceae47a55ef3cc8dce910e99a1571dd0095db19008` |
| `at-open-io` の網羅性の書き出し | 650 | `edac566fb7650b90436d06a2484a28347583dce2ff5c0d039e02947f92786edf` |
| `at-open-io` の網羅性の比較の報告 | 373 | `975c2aef85a95bbb638fa42a54aa1e2130da1469bc41be2ccc0df736bc7cbb86` |

## 計画との差と申し送り

(2) は計画にある原因の切り分けまで行った。(3) は元の交換で未解決のため、P1 候補として残す。主定理、実入口の四定理の言明、判定の規則、01-12 を維持した。

| 残り | 見込み |
|---|---|
| R50.17 側の `scripts/check/formal_plan.py` の `_DOCUMENT_VERSIONS`、`_comparison_sources`、`_run_final_comparisons` と `scripts/check/test_policy.py` の固定文書に版 9 を反映する。群の取り込み時に `formal/README.md` と 07-04 の「交換の形式の版」を合わせる | 不明 |
| `f02_bindings` の元の書き出しの束縛型を処置し、同じ二入口と照会を再検査する | 不明 |
| 取りまとめが作業末の検査、全比較と群の独立レビュー、処置の確認、受け入れを行う | 不明 |

## 作業末の work（取りまとめ）

基準は `9321f7caa9858d1587609e2d7311b9f03c5243dd`。手元の sandbox の外で実行した。先に同じ指定の `--dry-run` で選択を確かめた。`CARGO_INCREMENTAL=0` を付けた。

初回は `lint_default`（機能を外した構成の clippy）で失敗した（終了 1、22 秒、ログ 2,310 バイト、SHA-256 `59d1e82debed40cd51cf1b24fffb391ae56e6e40634b3249e7dd082ddd5d5328`）。`exchange.rs` は lib の試験の構成にも読み込まれ、そこでは版の定数 `COVERAGE_PROGRAM_VERSION` を使わないため `dead_code` になった。取りまとめが定数を使う側の試験の根（`crates/benitoite/tests/desugar_export.rs`）へ移し、`named.rs` と根からその定数を参照するように直した。値（9）は変えていない。

| 項目 | 内容 |
|---|---|
| コマンド | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<共有のビルドの領域> scripts/check.sh --level work --base 9321f7caa9858d1587609e2d7311b9f03c5243dd --test desugar_export --test coverage_export` |
| 選んだ単位 | fmt、lint_default、lib_default、tests_related、source_rules、skill_generated、spec_tally、formal_build |
| 終了状態と時間 | 終了 0、外側の時間 275 秒、`selected checks passed` |
| lib | `2140 passed; 0 failed; 34 ignored` |
| 統合試験 | `coverage_export` 5 passed（1 ignored）、`desugar_export` 93 passed（3 ignored）。失敗 0 |
| 記録 | 生のログ 210,222 バイト、SHA-256 `39198de31a17de83b838e5c09a8dbd7854f53067df0a88bdbff12e9eab1a7f6f` |

未完了の 2 件（`f04_list_spread` の末尾の `match` の注釈、`f02_bindings` の束縛型）は、原因が Rust の書き出しの側にあるので、取りまとめが Rust の単位 R50.17e に渡す。
