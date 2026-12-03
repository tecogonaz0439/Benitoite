# R30.33 実装・比較の停止記録

2026-11-18。基準 B_WORK は `6d193e778034212cd2eeace5313c07c23236d2c2`、ブランチは `m014/r30.33` である。L1 の D4b までを取り込んだ開始状態を使った。git の書き込み操作、ネットワークの使用、処理系の受理規則と `formal/` の変更は行っていない。

## 結果と停止条件

**未完了。Lean の交換入口の直しが必要なため、実装を停止した。** 絶対形の At は処理系と Lean の `surfaceCheck` がともに受理した。起点付き・secrets は、処理系が受理し、Lean の実際の交換入口が `call signature is invalid` で拒否した。これは At の由来の認定より前の、呼び出しの範囲引数の許容の差である。

依頼の「`formal/` は変えない（Lean の側の直しが要るなら止めて報告する）」と「処理系が Lean の実入口より多く受理する形を見つけたら、処理系を直さずに……止める」に従った。入力を Top に変える、対象外へ戻す、拒否を期待の成功と数える処置はしていない。比較台本の終了値は **1** であり、不一致を保っている。

### 小さくした入力

[起点付きの入力](../../../../../crates/benitoite/tests/desugar_export/at-entry/based.bnt) は次の5行である。成功値の射影も、由来を伝える追加の束縛も必要ない。

```benitoite
import Benitoite.Unofficial.Scope
function sample(bases: Scope.PathBases) -> Unit
 bind _ <- Scope.checkPathInAt(bases: bases, pattern: "{root}/a", path: "/a")
 ()
end function
```

表層の `primName` と核の `prim` のどちらも、範囲の列は `[{"fixed":{"based":{"base":"root","pattern":{"exact":["a"]}}}}]` である。起点を解決した絶対形や Top にしていない。入力の `excluded` は空であり、全定義が `inScope` である。最小の起点付きの[交換入力](evidence/based/named-programs-corpus.json)・[組込みの表](evidence/based/named-programs-builtins.json)・[標準宣言](evidence/based/named-programs-stdlib.json)も保存した。

### 両側の判定箇所

| 側 | 定義と判定 |
|---|---|
| 処理系 | `src/typeck/scoped_calls.rs::at_literal` が `parse_pattern_text` の起点付き・secrets を `RangeIndex::fixed_expr` として選ぶ。`resolve_at` が `RangeSignature::admits_indices` を呼び、種類・番号と `RangeAdmission::Any` を検査する。`accept_program` は `CheckPathAt` の出現を `accepted_at` と照合する。射影のある対照では `ScopeAnalysis::accept_call` が契約位置0を検査する |
| Lean の交換入口 | `Benitoite.Exchange.CheckInput.prepareParts` 内の `base` は `builtinSource := .custom (builtinsOf b S ms)`、`admitsRDec := admitsRDecOf b` を使う。`Exchange.builtinsOf`（`formal/Benitoite/Exchange/Builtins.lean`）の `admitsR` は `∃ old, rs = old.map RangeExpr.absolute ∧ …` に限定される。`absoluteRanges` は `.based`・`.secrets` に `none`、`admitsRDecOf` はその場合に `false` を返す |
| Lean の診断 | `Surface.CheckInfer.headInfo`／`Surface.CheckOpenInfer.headInfo` が、`CheckArguments.head`／`CheckOpenArguments.head` の失敗を `call signature is invalid` として返す。最小入力の診断位置は `[0,0,1,0]` である |
| L1 の規則との区別 | `ScopeSignatures.checkPathInAt` と `ScopeSignatures.admitsR`、`AtScopeLower.bindAction`、`AtScopeAccept` を変更した結果ではない。交換入口が持つ絶対形だけの許容が、L1 の記号付きの範囲の規則へ接続されていない |

起点付きの最小入力には射影が無いため、処理系の由来の認定を狭めるだけではこの差は消えない。処理系を交換入口へ合わせるなら、`resolve_at` で非絶対形の選択添字を断る案になるが、明示済みの起点付き・secrets の受理を減らす。これは実装していない。推す処置は、Lean の交換側の許容の命題・判定・健全性を記号付きの範囲へ接続することである。`admitsRDecOf` だけを真に変えず、`builtinsOf.admitsR` と `admitsRDecOf_sound` も対応させる必要がある。処置は設計者に委ねる。

## 変えたファイル

すべて `crates/benitoite/tests/desugar_export/` 内、または本ディレクトリに限る。

| ファイル | 部分変更の内容 |
|---|---|
| `exchange.rs` | `PathBases` を Lean の専用型 `pathBases` へ写す。表層・核の呼び出しの閉じた範囲を `RangeExpr` のまま出力する |
| `scope.rs` | `encodeRangeExpr` と同じ absolute／based／secrets の形を出力し、閉じた添字の出力にも使う |
| `builtins.rs` | 候補の原子を集める途中の範囲の種類の確認で、path の based／secrets を扱う。個数・種類の検査は残す |
| `scope_tables.rs` | `at_entry.rs` のモジュール宣言 |
| `at_entry.rs`・`at-entry/cases.json`・同ディレクトリの3入力 | 実 pipeline で受理した At の入力を既存の交換境界へ渡し、対象外でないことを確かめる。最小の起点付きの反例と絶対形・secrets の対照 |
| `compare.py`・`evidence/`・本書 | Lean の実入口の比較、不一致の報告、入力のハッシュ・診断・再現に必要な資料 |

処理系本体の変更は0行である。`scripts/check-formal.sh`、`tests/scoped_calls/at.rs` と `formal/` は変えていない。比較器の `AtDelta.core_agrees` に基づく対応の実装には至っていない。

## 完了条件の項目ごとの確認

| 項目 | 結果と根拠 |
|---|---|
| 第5.2節の各入力群で両側の受理が一致 | **未達**。最初の絶対形・based・secrets の3行で停止した。絶対形のみ一致、based・secrets は不一致。R、拡大列、式内、節と境界、予算、実行時上限、旧六規則の新しい比較の行は未実施 |
| `with-at-value.bnt` の形を両側が受理 | **未実施**。既存の L1 の guard の結果を Rust との全比較の成功として引用していない |
| `scripts/check-formal.sh` 全体が終了0 | **未実施**。交換の接続前に停止条件に当たったため、全体を起動していない。各入口の最終の成否・失敗入口の一覧・全体の所要・全体の生出力の大きさと SHA-256 は存在しない |
| 処理系が越える形の有無と処置 | **2行を再現**。based と secrets。処理系を直さず、Lean の交換の絶対形だけの許容を原因として報告し停止した。ほかの形に差がないことは主張しない |

### 実行コマンドと出力

署名の短い試行は次の完全名で実行した。

```text
cargo test -p benitoite --test desugar_export -- --exact scope_tables::exports_used_path_checks_with_range_variables_only_in_signatures --nocapture
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 57 filtered out; finished in 0.66s
```

最初のビルドを含む所要は29.68秒であった。At の最初の試行では、Rust の書き出しは成功したが、Lean は `builtin signature disagrees with the standard table: [Scope.checkPathInAt]`（終了2）だった。`PathBases` を専用型へ写した後、絶対形の実入口は成功した。based を加えた最初の書き出しは `call range kind` で失敗したため、path の based／secrets の種類の確認を接続した。その後に上述の Lean の拒否を再現した。

現在のソースの `surfaceCheck` を確認するため、依頼文で固定されたロック付き入口（担当名 `codex-r33`、以下 `J`）を使った。

```text
J build surfaceCheck
Build completed successfully (2088 jobs).
[lake-locked] wait=0s run=0s rc=0
```

外側で測った所要は0.399秒、終了0である。生出力は183,374バイト、SHA-256 は `7669c831d12b43669502ef826b24bdbec0d6dd6c541cadce7075f79e44a16b63`。ビルド済みの内容の再利用であり、古い実行ファイルを根拠にしていない。`sorry` の検出を含む既定ビルドや全比較の代わりにはしない。ビルド前の `df -h /` は空き31 GiBであり、25 GBを上回っていた。

再現はリポジトリの根（`<repo>`）から次の順に行う。比較台本は Cargo と lake を起動せず、事前に用意した `surfaceCheck` を呼ぶ。

```sh
BENITOITE_DESUGAR_DIFF_DIR=target/r30.33/exchange cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_entry_comparison --nocapture
python3 -B docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.33/compare.py target/r30.33/exchange/at-entry target/r30.33/replay
```

比較台本は終了1である。[比較の全行](evidence/comparison.json)に各入口の終了値・所要・入力の大きさと SHA-256 を記録した。

| 行 | Rust | Lean `surfaceCheck` | 出力 |
|---|---|---|---|
| absolute | 受理 | 終了0、0.321秒 | `"result":{"ok":true}` |
| based（最小入力） | 受理 | 終了1、0.071秒 | `"result":{"ok":false,"error":{"reason":"call signature is invalid","path":[0,0,1,0]}}` |
| secrets | 受理 | 終了1、0.078秒 | 同じ理由と位置 |

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   実ソースから書き出した表層・核・標準署名が、At の専用の起点の型と静的添字を保ち、Lean の実入口の受理と照合できることを守る。P1 の全体の成功を主張するテストではなく、未接続の箇所を再現する途中の書き出しである。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   PathBases を汎用の不透明型へ戻すと、絶対形の対照も標準署名の照合で失敗する。At の定義を outOfScope に戻すと、書き出しの完全名が失敗する。based／secrets の記号付き添字の保持は今回の実出力で確認したが、期待列を自動照合する行は停止時点で未追加である。比較の終了1と診断を保存し、未接続を成功として報告しない。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存の `scope_tables` の旧検査の署名・閉じた絶対形の呼び出しの検査は PathBases と At を実入口へ渡さない。型検査の既存の At の表も Lean の交換入口を実行しない。既存の `named::Export` を再利用し、新しい3行の準備は一つのループで共有した。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。本番の公開範囲・型・引数は変えず、既存の pipeline と交換器、Lean の実実行ファイルを使った。

新しい書き出しの表の3行には `cases.json` の `lean` 欄と試験のコメントに Lean の定義名を記した。処理系も拒否する対照の行、AtDelta の対応、全入力群は停止時点で未追加であり、この表を単位の完成した受理・拒否の表として扱わない。既存の試験は削除・ignore 化・期待の緩和をしていない。新しい完全名の実行は1秒未満であり、10秒を超える試験や深い入れ子は追加していない。

## 共通の指示9の grep

```sh
git diff 6d193e778034212cd2eeace5313c07c23236d2c2 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は空、該当0行、grep の終了値は1である。`crates/benitoite/src` の差分そのものが0バイトであり、試験の外の追加行の理由付けはない。

## 計画からのずれと申し送り

- 単位の節は `units.md` の末尾の分割先 `units-de.md` にある。依頼文に写された R30.33 の節とは内容の食い違いはなかった。
- 初めの署名・代表入力の試行で、交換側の許容の未接続が判明したため、全体の `check-formal.sh` の所要は見積もれていない。40分を超えそうな全比較を起動したもの、20分を超えた単一コマンドはない。
- 起点付きの入力を最小化し、現在の `surfaceCheck` の再利用ビルドを確認してから同じ差を再実行した。L1 の At の規則そのものの健全性の反例と、交換入口の許容の不足を区別する。
- 処置の候補は、Lean の交換の範囲の許容の命題・判定・健全性を揃えることである。処理系を狭める案の実装と、Lean の拡張の採否は設計者に委ねる。
- AtDelta の専用の核との対応、R・節と境界・予算・実行時上限・with の完全な入力、および最終の関係状態での全比較は未実施である。今回の局所検査をこれらの成功として引用しない。
- work と取り込み・コミットは、依頼どおり取りまとめの担当である。

## 局所の検査

全コマンドは `rtk proxy` 経由で実行した。`cargo fmt --all -- --check` の初回は差があって終了1だったため、依頼どおり `cargo fmt --all` で整形し、下表の最終確認を行った。[実行記録](evidence/checks.json)には、終了値・外側で測った所要・生出力の大きさと SHA-256・出力の行を全件保存した。生出力は `<repo>/target/r30.33/` に保持し、文書へ大きなログを複製しない。

| コマンド | 終了値 | 所要 | 出力の行 |
|---|---:|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | 59.908秒 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 59.78s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 21.774秒 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 21.67s`` |
| `cargo fmt --all -- --check` | 0 | 3.908秒 | 出力なし |
| `cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_entry_comparison --nocapture` | 0 | 1.736秒 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 58 filtered out; finished in 0.59s` |
| `cargo test -p benitoite --test desugar_export` | 0 | 15.012秒 | `test result: ok. 58 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 14.86s` |
| `cargo test -p benitoite --test scoped_calls` | 0 | 6.569秒 | `test result: ok. 68 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.53s` |
| `cargo test -p benitoite --lib` | 101 | 112.215秒 | `test result: FAILED. 2074 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 110.87s` |

`at-exact` の表の行は absolute・based・secrets の3行である。書き出しの完全名の成功は Rust の受理と交換までを確かめており、Lean の受理の一致の成功ではない。既存の `desugar_export` の無視1件は変更していない。lib の6件は **sandbox の既知の失敗** であり、その他の失敗は0件である。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

失敗の出力は `PermissionDenied`／`Operation not permitted` であり、ソケット操作の制限による。関係しない失敗として除外して成功と数える操作や、試験の ignore 化は行っていない。全件は依頼どおり一度実行した。最長の単一コマンドは lib の約112秒であり、20分を超えたものはない。


Rust の試験と交換補助の差分は、既存4ファイルが36行追加・6行削除、新しい `at_entry.rs` が52行追加である。本番のコードの追加・削除はともに0行である。


## 続き（2026-11-18、D4c 取り込み後）

### 基準と結論

再開の基準 B_WORK は `74926fbbc10759f3a271acae7b8c0f236494bb39`、ブランチは `m014/r30.33` である。上の前回の停止記録と証拠は変更せず残す。D4c 後の `surfaceCheck` を指定されたロック付き入口でビルドし、前回の三入力を再照合した。absolute・based・secrets はいずれも両側が受理し、前回の交換層の範囲式の拒否は解消した。

**R30.33 は未完了であり、別の交換入口の制限で再び停止した。** 範囲変数 R を使う At は処理系が受理するが、交換の実入口 `surfaceCheck` は `call signature is invalid` で拒否する。第5.2節の範囲変数の入力群で発見した差である。依頼の「処理系が Lean の実入口より多く受理する形を見つけたら……止める」に従い、その後の入力群の追加・比較器の実装・全比較は進めていない。停止後は入力の最小化、判定根拠の確認、局所検査と記録だけを行った。

今回、処理系本体・受理の規則・`formal/`・`scripts/check-formal.sh` は変更していない。git の書き込み操作、ネットワークの使用も行っていない。

### 最小の再現入力と判定根拠

[range-minimal.bnt](../../../../../crates/benitoite/tests/desugar_export/at-entry/range-minimal.bnt) は次の4行である。射影・Ok 腕・witness・起点付きリテラルを必要としない。

```benitoite
import Benitoite.Unofficial.Scope
function sample[range R: path](bases: Scope.PathBases, pattern: String, path: String) -> Result[Scope.PathIn[R], Scope.ScopeError]
 return Scope.checkPathInAt(bases: bases, pattern: pattern, path: path)
end function
```

処理系はこのソースを受理する。表層・核の header は `rangeParams: ["path"]`、戻り値の PathIn の添字と At の範囲実引数はともに `{"rvar":0}` である。組込み署名も `rkinds: ["path"]` の元の署名である。`excluded` は空、全定義が `inScope` であり、Top への変更や、特定の閉じた範囲での代用はしていない。[corpus](evidence/continued/range-minimal/named-programs-corpus.json)・[組込み表](evidence/continued/range-minimal/named-programs-builtins.json)・[標準宣言](evidence/continued/range-minimal/named-programs-stdlib.json)を保存した。

| 側 | 判定の定義と根拠 |
|---|---|
| 処理系 | `src/typeck/scoped_calls.rs::resolve_at` が戻り値の期待から `candidate_index` で R を取り、`RangeSignature::admits_indices` で path の種類・番号を検査し、`analysis.select_index`・`call_ranges`・`accepted_at` へ同じ添字を登録する。`accept_program` は At の `accepted_at` を確認する。射影のある対照の由来・契約は `ScopeAnalysis::accept_call` が検査する |
| 交換入口 | `Exchange.CheckInput.prepareParts` の `base.builtinSource` は `.custom (builtinsOf b S ms)`。D4c で変えた `admitsRDecOf` に届く前に、開いた範囲の側の分岐で断る |
| Lean の拒否の直接の根拠 | `Surface.CheckOpenArguments.head` の `.primName` が `CheckOpenArguments.ranges` を要求する。`CheckOpenArgumentLeaves.lean` の `ranges` は `.custom` では `closedRanges xs` を取り、`none` を false とする。`RangeCode.lean::closedRanges` は `.rvar _ :: _` に `none` を返す。したがって `[.rvar 0]` は任意の表・署名について拒否される |
| 標準表の分岐との相違 | 同じ `CheckOpenArguments.ranges` でも `.standard`・`.predicates` は `standardRanges` を使い、At の一引数の列を許容する。D4 の At の追加はこの名前の列にはあるが、交換入口の `.custom` はこの分岐を使わない |
| 診断 | `CheckOpenInfer.headInfo` が `head` の失敗を `call signature is invalid` にする。最小入力の位置は `[0,0,1,0,0]`、射影付きの対照 `range-variable` は `[0,0,1,0]` |

[range-admission-probe.lean](range-admission-probe.lean) で、任意の B・許容関数・名前・署名について `.custom` と `[.rvar 0]` の判定が false であることを `rfl` で確かめた。また `standardRanges "Scope.checkPathInAt" [.rvar 0] = true` を `decide` で確かめた。判定を差し替えるフラグや仮定は加えていない。

```text
J env lean -M 12288 ../docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.33/range-admission-probe.lean
none
[lake-locked] wait=0s run=1s rc=0
```

J は依頼文で指定されたロック付き入口（担当名 `codex-r33`、指定の `LAKE_LOCK_DIR`）であり、実行のディレクトリは `<repo>/formal` である。初回の probe は `PrimName` の名前空間が合わず終了1だったため、型名を `Benitoite.Release.PrimName` と明示して上の確認を行った。`formal/` の修正ではない。

### 変えたファイル

以下は今回の基準からの差分であり、前回の変更を今回の実績へ重ねて数えない。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/tests/desugar_export/exchange.rs` | 関数の header の範囲パラメータと、表層・核の組込み参照の rvar を既存の交換形式へ書く。開いた番号は既存の `range_index` の上限検査を通す。閉じた列の書き出しは保つ |
| `crates/benitoite/tests/desugar_export/builtins.rs` | 候補収集で、開いた呼び出しの番号と種類を囲む header の `rangeParams` から照合する。個数・閉じた範囲の種類の照合を残す。rvar を無条件で受ける形にはしていない |
| `crates/benitoite/tests/desugar_export/at-entry/cases.json` | 既存の三行へ based-projection・with-at-value・range-variable・range-minimal を追加し、Lean の根拠の定義名を各行の `lean` 欄へ記録 |
| 同ディレクトリの新しい4入力 | 起点付きの直接射影、.32 の with の完全な入力、R の直接射影、射影なしの最小入力 |
| 本ディレクトリの `range-admission-probe.lean`・`run_command.py`・`evidence/continued/`・本書の「続き」 | 拒否の根拠の確認、20分の時間制限付きの検査記録、最終の比較出力と最小の交換入力の保存 |

`tests/scoped_calls/at.rs` と、許可の範囲外である `tests/desugar_export.rs` は変更していない。`AtDelta.core_agrees` に基づく専用の核の At と純粋 δ の比較器の対応は、まだ実装していない。

### 完了条件の各項目と比較の全行

| 完了条件 | 今回の結果 |
|---|---|
| 第5.2節の各入力群で処理系と Lean の実入口の受理が一致 | **未達**。絶対形・based・secrets と with は一致。R の二入力が不一致で停止した。based／R の拡大列、式内の全形、節と境界、未知と予算、実行時上限、旧六規則の新しい比較の全表は未実施 |
| `with-at-value.bnt` の形を両側が受理 | **確認済み**。.32 の入力と今回の入力はバイト単位で同一。実 pipeline で受理して交換し、`surfaceCheck` が終了0・`"result":{"ok":true}` を返した |
| `scripts/check-formal.sh` 全体が終了0 | **未実施**。R の不一致があり、接続を完了していないため起動していない。全比較の終了値・入口ごとの最終の成否と失敗一覧・所要は存在しない。局所の表層の比較や既定ビルドへ読み替えていない |
| 処理系が越える形の有無と処置 | **R の二入力を再現**。処理系を狭めず、Lean の交換入口が custom の開いた範囲を断ることを根拠として停止した |

最終の比較は [comparison.json](evidence/continued/comparison.json) に全行を保存した。以下の秒数は `surfaceCheck` の個別の呼び出しであり、全比較の時間ではない。

| 行 | 処理系 | Lean の終了値・結果 | 所要 |
|---|---|---|---:|
| absolute | 受理 | 0、`{"ok":true}` | 0.190秒 |
| based（前回の最小入力） | 受理 | 0、`{"ok":true}` | 0.122秒 |
| secrets | 受理 | 0、`{"ok":true}` | 0.174秒 |
| based-projection | 受理 | 0、`{"ok":true}` | 0.174秒 |
| with-at-value | 受理 | 0、`{"ok":true}` | 0.453秒 |
| range-variable | 受理 | 1、`call signature is invalid`、位置 `[0,0,1,0]` | 0.086秒 |
| range-minimal | 受理 | 1、同じ理由、位置 `[0,0,1,0,0]` | 0.077秒 |

比較台本全体は終了1、1.319秒である。最初の D4c の三入力だけの比較は終了0であり、[別の記録](evidence/continued/d4c-comparison.json)へ残した。`surfaceCheck` の再ビルドは `J build surfaceCheck`、出力は `Build completed successfully (2088 jobs).`・`[lake-locked] wait=0s run=0s rc=0`、外側で観測した所要は0.455秒である。ビルド済みの環境の再利用である。生出力の大きさ・SHA-256 は [lean-commands.json](evidence/continued/lean-commands.json)に記録した。ビルド前の空きは27 GiB、局所の all-targets ビルド前の再確認は33 GiBであり、25 GBを下回っていなかった。

再現のコマンドは、リポジトリの根 `<repo>` で次の順に実行する。lake は先に J で実行し、比較台本はその実行ファイルを使う。

```sh
BENITOITE_DESUGAR_DIFF_DIR=target/r30.33/final cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_entry_comparison --nocapture
python3 -B docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.33/compare.py target/r30.33/final/at-entry target/r30.33/final-replay
```

### test-audit の四つの問い（今回の追加分）

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   同じソースの型・添字・標準署名を保って実入口へ渡し、P1 の受理の差を検出する。R を Top や対象外へ変えず、呼び出しと戻り値に同じ rvar を保持すること、with の完全な入力が実入口で受理されることを観測する。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   R を片側だけ消すと header 又は型と項が不整合になり、実入口が拒否する。全体を一貫して Top へ変える退行を防ぐ固定期待列の自動照合は、停止時点では未追加である。At を outOfScope に戻すと既存の書き出しの完全名が失敗する。with の値の走査を失うと、非 Top の射影を実入口が拒否する。今回の R の比較自体は終了1であり、この未接続を成功として隠さない。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   前回の三行は閉じた添字だけであり、R と with を実入口へ渡さない。既存の Rust の型検査の表は Lean の交換入口を呼ばない。既存の一つの `exports_at_entry_comparison` の準備と比較台本を再利用し、別の Rust のテスト関数は足していない。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。pipeline・交換器・実際の surfaceCheck を使う。本番の公開範囲・署名・引数・信頼条件を変えていない。

受理と意図した拒否を揃えた第5.2節の完成表にはまだ達していない。今回は受理入力で Lean の拒否を発見して停止したため、処理系も拒否する対照の追加は未実施である。上の七行を単位の完成した表として数えない。新しい Rust の完全名は増えておらず、既存の書き出しの一件は1.04秒である。深い入れ子・長いリスト・10秒超の新しい試験、gc-stress の対象は追加していない。既存の試験の削除・ignore 化・期待の緩和は行っていない。

### 計画からのずれと申し送り

- 依頼文の写しと R30.33 の節に内容の食い違いは無かった。単位の本文は `units.md` の分割先 `units-de.md` にある。
- D4c は `RangeExpr` の based・secrets の交換層の許容を直したが、交換入口の `BuiltinSource.custom` と `RangeIx.rvar` の許容は別の制限として残っていた。今回の停止は At の由来の転送より前である。
- 処理系の由来の認定だけを狭めても、射影なしの最小入力の差は消えない。処理系側で差をなくすなら、`resolve_at` で変数の選択添字を断る案になるが、既存の R の受理を狭めるため実装していない。設計者の「Lean 先行・処理系の書ける形を保つ」という決定に沿う案は、交換表の構成から開いた範囲の全具体化での許容を証明し、実入口の構成元と `ranges` へ接続することである。任意の custom 表を名前だけで標準扱いしたり、`.unrestrictedRanges` を検査回避に使ったりする案ではない。Lean の処置を要するため、設計者と取りまとめへ委ねる。
- 局所検査で既存の `export_records_range_parameter_outside` が失敗した。このテストは R を持つ関数を通常の交換では outOfScope とする期待を持つ。今回は既存形式の rangeParams と rvar へ書き出せるようになり、期待と衝突した。試験の所在 `crates/benitoite/tests/desugar_export.rs` は単位の許可された `tests/desugar_export/` の外である。共通の指示2に従い、そのテストと期待は変更していない。再開時には、この旧い対象外の契約をどう更新するかと、当該ファイルを触る範囲の明示が必要である。
- `AtDelta.core_agrees` の比較器、残りの入力群、最終の全比較は未実施である。全比較の所要はまだ不明で、40分を超えそうな全比較を起動したものはない。単一コマンドを20分で止める `run_command.py` を用い、今回20分超のコマンドはない。
- work・コミット・取り込みは、依頼どおり取りまとめの担当である。


### 続きの局所検査と生出力

各コマンドは `run_command.py <記録名> <コマンド>` で20分の上限を付けて実行した。[checks.json](evidence/continued/checks.json) に終了値・外側の所要・生出力の大きさと SHA-256・出力の行を保存した。記録内の個人のパスだけ `<repo>` に置換し、ハッシュは置換前の生出力から計算した。生出力は `<repo>/target/r30.33/continued-checks/` に保持する。

| コマンド | 終了値 | 所要 | 出力の行 |
|---|---:|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | 17.105秒 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.02s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 7.769秒 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.63s` |
| `cargo fmt --all -- --check` | 0 | 3.860秒 | 出力なし |
| `cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_entry_comparison --nocapture` | 0 | 2.130秒 | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 58 filtered out; finished in 1.04s` |
| `cargo test -p benitoite --test desugar_export` | 101 | 15.322秒 | `test result: FAILED. 57 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 15.20s` |
| `cargo test -p benitoite --test scoped_calls` | 0 | 6.832秒 | `test result: ok. 68 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.55s` |
| `cargo test -p benitoite --lib` | 101 | 109.597秒 | `test result: FAILED. 2074 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 108.31s` |

完全名の表の行は absolute・based・secrets・based-projection・with-at-value・range-variable・range-minimal の七行である。この `test result: ok. 1 passed` は処理系の受理と書き出しの成功であり、Lean との受理の一致は上の別の比較で検査した。

`desugar_export` の失敗1件は **sandbox の既知の失敗ではない**。`export_records_range_parameter_outside` が、通常の交換で R を持つ定義の `scope.outOfScope.elements` に `["range variable outside the exchange version"]` を期待するのに対し、今回の出力は R を保持した `scope.inScope` であり、当該欄は null になる。所在は `crates/benitoite/tests/desugar_export.rs:1670` である。他の失敗は0件。既存の無視1件はそのままである。

lib の6件は **sandbox の既知の失敗** である。出力はいずれも `PermissionDenied`／`Operation not permitted` であり、ソケットの操作で失敗した。他の失敗は0件である。失敗名は次のとおりで、前回と同じ6件である。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

lib 全件、desugar_export 全件、scoped_calls 全件は今回の最終の局所検査で各一度実行した。書き出し器の途中の修正の後に build を再確認しており、上表は最終ソースの結果である。新しく加えた試験の削除は0件、本番コードの簡素化は0行である。既存の失敗した `export_records_range_parameter_outside` は対象外の旧契約を検出する試験として残し、許可の範囲外の期待を変更していない。

### 続きの共通の指示9の grep と差分の確認

```sh
git diff 74926fbbc10759f3a271acae7b8c0f236494bb39 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は空、該当0行、grep の終了値は1である。本番の `crates/benitoite/src` の差分自体が0バイトであり、試験モジュールの外の追加行の理由付けは無い。`formal/`、`scripts/check-formal.sh`、`tests/scoped_calls/at.rs`、`tests/desugar_export.rs` も差分0バイトである。

今回の Rust の交換補助は56行追加・26行削除、入力の表は16行追加・削除0行、新しい四つの `.bnt` は合計40行である。本番のソースは追加・削除とも0行である。文書・証拠を除き、比較の台本と根拠の確認用ファイルは本ディレクトリだけに足した。

[最終確認](evidence/continued/final-check.json)で、前回の results.md がそのまま接頭辞として残ること、最小入力の rvar と header の一致、全比較入力のハッシュ、with の原ソースとのバイト一致、許可範囲外の差分0バイト、個人の絶対パスが無いこと、`git diff --check` の終了0を確認した。


## 続き2（2026-11-18、D4d 取り込み後）

### 基準と停止理由

今回の基準 B_WORK は `dd78d08b6e3d9f5fe261f5647a606a835cabc33a`、ブランチは `m014/r30.33` である。前二回の記録と証拠は残した。依頼の写しと `detail.md` 第5.0節・`units-de.md` の R30.33 の節に、今回の判断に関わる食い違いはなかった。取りまとめの追加許可に従って `tests/desugar_export.rs` の旧い期待を変更した。git の書き込み、ネットワーク、本体のソース、Lean のソース、固定署名の変更は行っていない。既存の改造の勧告照合を継承し、新しい照合を行ったとは扱わない。

**未完了。R から Top への拡大が脱糖で内部エラーとなるため、許可範囲外の本体の修正が必要になり停止した。** D4d 後の Lean の交換入口は、前回停止した `range-minimal`・`range-variable` を受理する。既存7行と、追加の `range-header`・`based-widen` の計9行は両側で受理された。その後の `range-widen` は型検査を通るが、`pipeline::desugar_checked` が `InternalError { stage: "desugar", message: "builtin reference range instantiation failed" }` を返す。対象外への変更や Top の別入力への置き換えでは回避していない。

共通の指示2「他のファイルを直す必要が生じたら、直さずに報告する」に従い、本体の修正と残りの接続は進めていない。これは今回新たに再現した **Rust の脱糖の失敗** であり、処理系が Lean の実入口より多く受理する差を再現したものとは区別する。

### 最小入力と実際の CLI の結果

[range-widen-top-minimal.bnt](range-widen-top-minimal.bnt) は次の入力である。成功値の射影、二段階の拡大、文字列の演算、実際の関数の呼び出しを必要としない。

```benitoite
import Benitoite.Unofficial.Scope
function sample[range R: path](bases: Scope.PathBases, pattern: String, path: String) -> Unit
 bind checked: Result[Scope.PathIn[R], Scope.ScopeError] <- Scope.checkPathInAt(bases: bases, pattern: pattern, path: path)
 match checked with
 case Result.Ok(value) ->
  bind wide: Scope.PathIn <- Scope.widenPathIn(path: value)
  ()
 case Result.Error(_) -> ()
 end match
end function
function main() -> Unit
 ()
end function
```

同じ位置を `Scope.PathIn[R]` にした [same の対照](range-widen-same-minimal.bnt) も保存した。`main` は Unit を返すだけであり、失敗は実行する関数の中でなく、全定義の脱糖時に発生する。

以下のコマンドでは `U=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.33` とする。コマンドと証拠のパスは `<repo>` からの相対パスである。実行は `rtk proxy python3 "$U/check.py" <記録名> <コマンド>` で包み、実コマンドの終了値をそのまま返した。

| 実コマンド | 終了値 | 観測 |
|---|---:|---|
| `target/debug/benitoite check --report=json "$U/range-widen-same-minimal.bnt"` | 0 | 型検査の成功。記録 `same-check.json` |
| `target/debug/benitoite run "$U/range-widen-same-minimal.bnt"` | 0 | 出力なし。記録 `same-run.json` |
| `target/debug/benitoite check --report=json "$U/range-widen-top-minimal.bnt"` | 0 | 型検査の成功。記録 `top-check.json` |
| `target/debug/benitoite run "$U/range-widen-top-minimal.bnt"` | 3 | `the error occurred in the desugar stage` / `builtin reference range instantiation failed`。記録 `top-run.json` と [生出力](evidence/continued2/top-run.log) |

### 判定箇所と修正候補

| 箇所 | 確かめた内容 |
|---|---|
| `src/typeck/scoped_calls.rs::scope_value_ranges_admitted` | 値の明示拡大には `scope_value_covers` を使い、R から Top への拡大を全具体化について受理する。`accept_program` からこの判定へ進む |
| `src/ir/desugar/exprs.rs::State::direct_name_at`（組込み参照の具体化、362行付近） | `RangeSignature::instantiate_indices` が None の場合、上記の内部エラーを返す。型検査の `call_ranges` と呼出し元の `range_kinds` を渡している |
| `src/types/signature.rs::RangeSignature::instantiate_indices` / `admits_indices` | `RangeAdmission::Covers` の列を `RangeIndex::covers` で再判定する |
| `src/types/builtin.rs::RangeIndex::covers` | 効果原子の構造上の被覆として、外側 Top・内側 `Var` は false と定義される。これは同関数の明示の契約であり、ここを全体的に緩める修正は適切でない |
| Lean の既存規則 | `AtCallAdmissibleR.instR` と `AtCovers`。`Surface/AtScopeEntryExamples.lean` の R→R／R→Top の受理の guard（130〜133行付近）もある。ただし今回は R→Top の Rust の交換入力を作れないため、その guard を Rust との実入口比較の成功として数えない |

修正候補は、値の明示拡大に対して全具体化の許容を使う型検査と、脱糖時の組込み参照の具体化とを揃えることである。`RangeIndex::covers` の効果原子向けの規則は保ち、範囲列の個数・種類・番号、署名の検査を省略しない形を検討する必要がある。具体の修正対象は `src/ir/desugar/exprs.rs` と署名の具体化の経路であり、今回の編集許可範囲に含まれない。固定署名を変えずに直せるかは未実装であり、取りまとめへ申し送る。

### 変えたファイル

| ファイル | 内容 |
|---|---|
| `crates/benitoite/tests/desugar_export.rs` | `export_records_range_parameter_outside` を `export_preserves_range_parameter_context` へ改名。通常の交換の header の `rangeParams: ["path"]` と引数型の `rvar: 0` を確認する。範囲文脈を持たない区間専用材料の明示の対象外の確認と、範囲パラメータのない定義の不変性の確認は残す |
| `crates/benitoite/tests/desugar_export/at_entry.rs` | 脱糖の失敗を入力名とともに示し、交換前の失敗を成功と数えない |
| 同 `at-entry/cases.json` と追加12入力 | range-header、based-widen、range-widen、式内の9形。range-widen の退行を隠さず残した。式内の9行は停止後に進めておらず未検証である |
| 本ディレクトリ | 最小入力2件、局所検査の記録用 `check.py`、`evidence/continued2/`、本節 |

`compare.py`、`scripts/check-formal.sh`、`tests/scoped_calls/at.rs`、本体のソースと `formal/` は今回変更していない。前二回の記録で旧試験名を使う箇所は履歴のため保ち、本節で改名と新旧の結果を対応付けた。試験の削除・ignore 化は0件、本番のコードの追加・削除はともに0行である。

### 完了条件の項目ごとの結果

| 完了条件 | 結果と実行の根拠 |
|---|---|
| 第5.2節の全入力群を実入口で比較 | **未達**。下記9行まで一致。R の拡大列の脱糖失敗で停止した。式内・節と境界・未知と予算・実行時上限・旧六規則の今回の比較は未実施 |
| `with-at-value.bnt` の形を両側で受理 | **確認済み**。元の r30.32 のファイルと追加済みの fixture はバイト単位で同一。今回の `surfaceCheck` は終了0、`"result":{"ok":true}`。`prefix-nine.json` の同名の行 |
| `AtDelta.core_agrees` に基づく比較器の対応 | **未実装**。脱糖の接続前に停止した。表層・核の JSON が出力されたことだけを、この対応の成功と数えない |
| `scripts/check-formal.sh` 全体が終了0 | **未実施**。交換が未接続のため起動していない。全体の終了値・各入口の成否・所要・生出力の大きさと SHA-256 は存在しない |
| 処理系が Lean を越える形の有無と処置 | 今回比較した9行にはなし。既知の起点付き・secrets と開いた R の拒否は解消。未比較の群に差がないとは主張しない。今回の停止原因は Rust の脱糖の内部エラー |

### 短い試行と比較の出力

ビルド前の `df -h /` は空き32 GiBで、25 GBを上回った。依頼で固定されたロック付きの J（担当 `codex-r33`）を通した `J build surfaceCheck` は `Build completed successfully (2090 jobs).` と `[lake-locked] wait=0s run=92s rc=0`、終了0であった。[生出力の大きさと SHA-256](evidence/continued2/lake-surface.json)を保存した。`lake` の直接呼び出し、`formal/` の変更は行っていない。

最初の7行の書き出しは、入力追加前に次の完全名で実行した。

```text
BENITOITE_DESUGAR_DIFF_DIR=target/r30.33/continued2/exchange cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_entry_comparison --nocapture
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 58 filtered out; finished in 1.52s
```

続いて `python3 -B "$U/compare.py" target/r30.33/continued2/exchange/at-entry target/r30.33/continued2/replay` は終了0であった。[7行の記録](evidence/continued2/rechecked-seven.json)に各入口の終了値・所要・入力のハッシュを保存した。

追加後の同じ完全名は `range-widen` の脱糖で終了101となった。それまでに書き出された9行だけを明示した `rust-observed.json` を target の比較用入力へ作り、`python3 -B "$U/compare.py" target/r30.33/continued2/expanded/at-entry target/r30.33/continued2/prefix-comparison` を実行した。これは **接頭辞9行の局所比較** であり、最終の全入力の書き出し・比較の成功ではない。台本は終了0、所要3.003秒。各行は終了0・`"result":{"ok":true}`・`"matches":true` である。[9行の記録](evidence/continued2/prefix-nine.json)を保存した。

| 行 | Lean の判定の出力 | 根拠の定義 |
|---|---|---|
| absolute | `"ok":true` | `AtScopeAccept.acceptBody` / `AtScopeLower.bindAction` |
| based（最小形） | `"ok":true` | 同上 |
| secrets | `"ok":true` | 同上 |
| based-projection | `"ok":true` | 同上 |
| with-at-value | `"ok":true` | `AtScopeLower.lowerExpr.withE` / `CheckAccept.checkProgramAccepted` |
| range-variable | `"ok":true` | `AtCallAdmissibleR.instR` / `AtScopeAccept.acceptBody` |
| range-minimal | `"ok":true` | `CheckOpenArguments.ranges` / `CheckInput.prepareParts` |
| range-header | `"ok":true` | `CheckInput.prepareParts` / `CheckOpenArguments.ranges` |
| based-widen | `"ok":true` | `AtScopeLower.transfer.widen` / `RangeExpr.Covers` |

各比較入力の `excluded` は空、全定義は inScope である。based-widen は exact→同じ root の tree→Top の順で拡大し、元・中間・最後の三つの射影を含む。常に Top だけを使う代替入力ではない。追加のケースの `lean` 欄に根拠を記した。範囲変数の数・種類・別変数の取り違え、異なる起点と逆向きの拡大の実入口の負例は、停止により今回未追加である。前段の guard の結果をこれらの実行済みと扱わない。このため、表全体は受理・拒否の完成した比較の表として扱わない。

### test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   通常の交換境界が範囲の文脈・番号を保持し、実ソースから At の拡大列までを脱糖・書き出し・Lean の実入口へ渡せることを守る。範囲パラメータの旧い対象外の期待は、追加許可と D4d の入口の契約に従って直した。区間専用材料の対象外の期待とは区別した。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   rangeParams の欠落、引数の rvar の消失、R→Top の具体化の再検査の不一致を検出する。旧試験は変更前に outOfScope の期待で実際に失敗した。R の拡大列は今の本体で脱糖の内部エラーとなっており、失敗を残している。修正後の成功はまだ存在しない。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存の R の型検査の表は脱糖を呼ばず、R の交換の二入力は明示拡大を含まない。実行の At の既存表にも R→Top の同じ入力がない。既存の交換の一つの表へ行を追加し、準備は共通の loop と named::Export を使った。最小入力はテストの別層への複製ではなく、CLI での停止原因の再現用である。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。公開 API・フラグ・引数・信頼条件を追加せず、本物の pipeline・交換器・Lean の実行ファイルを使用した。

深い入れ子・長いリスト・gc-stress 向けの大きな入力は追加していない。今回の交換の完全名は失敗まで1.33秒であり、新規の10秒を超える試験はない。ただし停止後の式内9行の所要は未測定であり、完成した表の所要として扱わない。

### 共通の指示9の grep

```sh
git diff dd78d08b6e3d9f5fe261f5647a606a835cabc33a -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は空、該当0行、grep の終了値は1である。本体のソースと formal の差分は合わせて0バイトであり、試験のモジュールの外の追加行の理由付けはない。

### 局所の検査

各記録の実コマンド、終了値、所要、生出力のバイト数と SHA-256、出力の行は [evidence/continued2/](evidence/continued2/) に保存した。大きな生ログは `<repo>/target/r30.33/continued2/` に保持し、文書の根拠を work の一時ファイルに依存させていない。

| 実コマンド | 終了値 | 所要 | 出力の行 |
|---|---:|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | 15.771秒 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 15.67s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 12.987秒 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 12.76s`` |
| `cargo fmt --all -- --check` | 0 | 3.813秒 | 出力なし |
| `cargo test -p benitoite --test desugar_export -- --exact export_preserves_range_parameter_context --nocapture` | 0 | 0.344秒 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.13s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 58 filtered out; finished in 0.15s`` |
| `env BENITOITE_DESUGAR_DIFF_DIR=target/r30.33/continued2/expanded cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_entry_comparison --nocapture` | 101 | 3.282秒 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.99s``<br>``test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 58 filtered out; finished in 1.33s`` |
| `cargo test -p benitoite --test desugar_export` | 101 | 39.022秒 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: FAILED. 57 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 38.88s`` |
| `cargo test -p benitoite --test scoped_calls` | 0 | 17.412秒 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.11s``<br>``test result: ok. 68 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 16.16s`` |
| `cargo test -p benitoite --lib` | 101 | 113.884秒 | ``Finished `test` profile [unoptimized + debuginfo] target(s) in 0.31s``<br>``test result: FAILED. 2074 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 112.24s`` |

`export_preserves_range_parameter_context` は変更前の旧名の試験が終了101で失敗したことを確認してから変更し、修正後の完全名で `test result: ok. 1 passed` を得た。今回の追加許可による契約の変更であり、本体の誤りに合わせた期待の緩和ではない。新しい `range-header` の実入口での受理も別に上記の接頭辞比較で確認した。区間専用材料の対象外を外して通常の交換の成功へ混ぜる処置はしていない。

交換の完全名 `scope_tables::at_entry::exports_at_entry_comparison` と desugar_export 全件の失敗1件は **sandbox の既知の失敗ではない**。追加した `range-widen` が保存した脱糖の内部エラーを検出している。完全名の `test result: ok. 1 passed` は追加後には得ておらず、未達である。式内9行を含む全19行の表の成功は主張しない。

lib の失敗6件は **sandbox の既知の失敗** であり、次の完全名である。出力は `PermissionDenied` / `Operation not permitted`。それ以外の lib の失敗は0件である。lib 全件・統合2対象は最後の局所検査として各一度実行した。既存の ignored の件数は変えていない。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

初回の追加 fixture では String の連結を誤って `++` と書き、構文エラー E0201 で失敗した。`+` に直して再実行し、その後の意図した脱糖の内部エラーを再現した。初回の失敗は `at-expanded.json` に残した。直後の比較台本は書き出し未完了のため `rust-observed.json` がなく終了1となり、これも `expanded-comparison.json` に残した。準備失敗を Lean の拒否や一致として扱っていない。fmt は初回から差なし、終了0であった。

### 計画からのずれと申し送り

- D4d の再検証は成功した。既存7行と追加2行には新しい P1 の差は見つからなかった。
- R→Top の型検査と脱糖の許容の不一致が、次の接続を妨げている。`src/ir/desugar/exprs.rs` と具体化の経路の修正の担当・編集許可範囲を取りまとめで決める必要がある。効果原子向けの被覆の規則を全体的に広げず、署名の個数・種類・番号の検査を保つ。
- 今回の表は失敗行を残した途中の状態である。後続の式内9入力は未検証。拒否の対照、節・境界、未知・予算、実行時上限、旧六規則、AtDelta.core_agrees の対応、全比較は未実施である。
- 全比較は未起動で、所要は未見積のままである。短い試行の実績は Lean 増分ビルド92秒、接頭辞9行の実入口比較3.003秒。全体の40分以内をこの局所試行だけから推定していない。20分を超えた単一コマンドはない。
- `check.sh --level work`、コミットと取り込みは依頼どおり取りまとめの担当であり、実行していない。レビューと単位の受け入れは未実施である。

| 残る作業 | 見込み | 担当・前提 |
|---|---|---|
| R→Top の具体化の不一致の修正、最小入力と交換の完全名の再検査 | 不明 | 取りまとめが編集範囲と担当を決める |
| 未検証の式内9行の確認、残りの入力群・拒否の対照・核の対応の接続 | 不明 | 上記の脱糖修正後 |
| 接続後の局所検査と最終の全比較 | 全比較は不明。局所検査は今回約3分 | 空き容量と短い試行を再確認する |
| 記録の照合、レビュー、取り込み前の再検査と受け入れ | 不明 | 取りまとめ |


## 続き3（2026-11-18、R→Top の具体化の修正後）

今回の基準 B_WORK は `6c4320cee09e421c39fa91d5c7de1421c8f1465a`、ブランチは `m014/r30.33` である。開始時に未コミットの差分はなかった。前の三回の記録はそのまま残した。git の書き込み、ネットワーク、`formal/` の変更は行っていない。作業末の work は依頼どおり取りまとめへ委ねた。

**未完了。R→Top の処理系の不具合は修正したが、節の範囲束縛を現在の交換形式が保持できないため、接続の実装を停止した。** 既存19入力の処理系と Lean の実入口の受理は一致した。新しく足した20行目の節の入力は、型検査・脱糖を通るが、交換器の「版の外」の関門で止まる。これを比較の成功には数えていない。

### 本番の修正と退行試験

| ファイル（`crates/benitoite/` からの相対） | 変更と理由 |
|---|---|
| `src/types/signature.rs` | `admits_indices` の開いた列の `Covers` を値の被覆に揃え、`scope_value_covers` を型検査から移した。Top は全ての適格な範囲の具体化を覆い、異なる範囲変数は覆わない。固定どうしは既存の `RangeIndex::covers` を介して `RangeExpr::covers` を使う |
| `src/typeck/scope/accept.rs` | 移した値の被覆を import する。効果原子の被覆は変更しない |
| `src/typeck/scoped_calls.rs` | 個数・種類の検査を複製した `scope_value_ranges_admitted` を削除し、共通の `RangeSignature::admits_indices` を直接呼ぶ |
| `tests/scoped_calls/at.rs` | `at_open_range_widening_matches_reference`。同じ R への拡大／Top への拡大と、R の内側／外側の4行を Direct・Request・参照インタプリタで実行する。既存の `golden/differential.rs` の外部 IO の準備だけを共有する |
| `tests/desugar_export/at_entry.rs` | record の自動 getter は交換形式の `accessor` として実入口が検査するため、全定義の形の確認に `accessor` を加えた。`outOfScope` は引き続き拒否する。At を含む sample は `inScope` のままである |
| `tests/desugar_export/at-entry/cases.json`・`clause-variable.bnt` | 第5.2節「節と境界」の受理形を追加した。現在は交換器で失敗する行として残す |
| 本ディレクトリの `compare.py` | 上記と同じく `accessor` を許し、実入口の検査は全件実行する |
| 本ディレクトリの `check.py`・`evidence/continued3/`・本節 | 今回の出力を前回の `continued2/` と別に保存する |

脱糖 `ir/desugar/exprs.rs` と IR 検査 `ir/check.rs` の具体化は元から同じ署名の判定を使うため、その2ファイルの変更は不要であった。署名の欄・引数・戻り値、組込みの表、効果原子用の `RangeIndex::covers` は変えていない。

退行試験の行は次のとおりである。各行の Lean の根拠は試験のコメントにも記した。試験本体は0.75秒で、長い試験へ移す必要はない。深い入力と GC の状態の変更は追加していない。

| 拡大先 | 対象 | Direct・Request・参照インタプリタの期待 | Lean の根拠 |
|---|---|---|---|
| 同じ R | `a` | `/project/data/a` | `OpenScopeAccept.covers`・`AtScopeState.widen_models`・`checkAt.ok` |
| 同じ R | `/other/a` | `static-index` | `checkAt.staticIndex` |
| Top | `a` | `/project/data/a` | `OpenScopeAccept.covers`・`AtScopeState.widen_models`・`checkAt.ok` |
| Top | `/other/a` | `static-index` | `checkAt.staticIndex` |

修正前の完全名の実行は終了101で、`builtin reference range instantiation failed` による失敗であった。修正後は `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 0.75s` であった。最初に参照評価用の `FixedIo` を統合試験から import し、`cfg(test)` の境界による E0432 を得たため、既存の共有の外部 IO の準備へ直した。このコンパイルの誤りを不具合の再現とは数えていない。

### 交換形式の不足の再現と停止の根拠

[節の入力](../../../../../crates/benitoite/tests/desugar_export/at-entry/clause-variable.bnt)は、範囲パラメータを持つ操作 `fetch` の節で、新しい At の結果を `expectChecked` の witness によって同じ範囲へ制約し、その Ok の成功値を射影する。外側の事実の捕捉ではない。完全名 `scope_tables::at_entry::exports_at_entry_comparison` の中で、`pipeline::check_text` の誤り0と `pipeline::desugar_checked` の成功を確かめた後、`named::Export::push` が停止した。

```text
named definitions outside scope: … sample (fn:46) …
"outOfScope": {"elements": ["range variable outside the exchange version"]}
```

処理系の判定は `src/typeck/scoped_calls.rs::resolve_at`・`accept_program` と `src/typeck/scope/accept.rs::ScopeAnalysis::accept_call`、書き出しの拒否は `tests/desugar_export/exchange.rs::Surface::range_index`（節の剛な範囲変数は関数の署名の範囲文脈に属さない）と `named_program_parts` の関門である。

Lean の核と有限 checker の節の規則の不足とは区別する。現在の交換の `Syntax.SurfaceClause` は範囲の束縛数を持たず、`decodeSurfaceClause` は `nranges` を明示的に断る。`Convert.fromClause` も範囲束縛数0以外に `a handler clause that binds range parameters is not exchanged yet` を返す。07-04「01-12 との対応」の冒頭も、非空の操作の範囲列・節の束縛数について、Rust の交換器までの対応を結論していない。

[読者の再現入力](evidence/continued3/clause-schema/named-programs-corpus.json)は、受理済み based 入力の表層の本体に `nranges: 1` の節を含む handle を挿入した独立の読者用の入力である。節のソースから正規に書き出した入力ではない。`surfaceCheck` は以下で終了2になった。この結果を、型付きソースに対する Lean の必須規則の拒否や、受理の不一致として数えない。

```text
surfaceCheck: Benitoite.Exchange.Input.definitions: Benitoite.Exchange.Definition.scope: Benitoite.Exchange.SurfaceDef.body: unsupported surface clause field: nranges
```

ソースの受理を保ったままこの入力を交換するには、交換形式・読者に節の範囲束縛と操作の非空の範囲列を保つ接続が必要である。依頼の `formal/` の編集禁止と「Lean の側の直しが要るなら止めて報告する」に従い、そこで実装を止めた。Top への置換、節の削除、入力の対象外扱いによる成功化はしていない。

### 既存19入力の実入口の比較

[比較の全19行](evidence/continued3/comparison-19.json)。処理系の型検査・脱糖・書き出しに続き、各行の `surfaceCheck` を同じ corpus・builtins・stdlib に対して実行した。各入力の `excluded` は空で、通常定義は `inScope`、record の自動 getter は `accessor` として実際に検査されている。静的添字の起点・secrets・rvar を保持している。三入力・範囲変数二入力の再確認もこの表に含む。全体は4.163秒であった。

| 行 | 処理系 | Lean の実入口 | 所要 |
|---|---|---|---|
| `absolute` | 受理 | 終了0、`ok: true` | 0.179秒 |
| `based` | 受理 | 終了0、`ok: true` | 0.118秒 |
| `secrets` | 受理 | 終了0、`ok: true` | 0.173秒 |
| `based-projection` | 受理 | 終了0、`ok: true` | 0.169秒 |
| `with-at-value` | 受理 | 終了0、`ok: true` | 0.439秒 |
| `range-variable` | 受理 | 終了0、`ok: true` | 0.186秒 |
| `range-minimal` | 受理 | 終了0、`ok: true` | 0.119秒 |
| `range-header` | 受理 | 終了0、`ok: true` | 0.072秒 |
| `based-widen` | 受理 | 終了0、`ok: true` | 0.403秒 |
| `range-widen` | 受理 | 終了0、`ok: true` | 0.37秒 |
| `expression-constructor` | 受理 | 終了0、`ok: true` | 0.175秒 |
| `expression-list` | 受理 | 終了0、`ok: true` | 0.21秒 |
| `expression-interpolation` | 受理 | 終了0、`ok: true` | 0.176秒 |
| `expression-binary` | 受理 | 終了0、`ok: true` | 0.222秒 |
| `expression-pipe` | 受理 | 終了0、`ok: true` | 0.17秒 |
| `expression-try` | 受理 | 終了0、`ok: true` | 0.177秒 |
| `expression-record` | 受理 | 終了0、`ok: true` | 0.197秒 |
| `expression-match` | 受理 | 終了0、`ok: true` | 0.166秒 |
| `expression-lambda` | 受理 | 終了0、`ok: true` | 0.392秒 |

`with-at-value` は .32 の入力の形を保つ。19行の成功は節の行を足す前に得たものであり、節を追加した最終の20行の完全名は失敗した。19行を含む個々のソースと本番の判定は、その後変更していない。

record 行では初めに自動 getter を `inScope` のみの assertion が断った。getter の `accessor` は交換形式の検査対象なので、上記のように入口の検査を保って直した。最初に完全名のモジュールの前置きを省略した実行は0件で終了0になったため、成功の証拠には使わず、完全名で実行し直した。これらの途中の失敗・0件と再実行の記録は `evidence/continued3/` に残した。

### test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 開いた範囲の明示拡大で、check が受けた入力を脱糖・IR 検査・VM が内部エラーにせず実行し、同じ保持対象と StaticIndex の結果を参照評価と共有する契約を守る。交換の節の行は、第5.2節の受理形を欠落・対象外にせず実入口へ渡す契約を守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 署名の具体化だけが効果原子の被覆を使って R→Top を断ると、今回確かめたとおり脱糖で失敗する。節の剛な範囲変数が失われる場合は、交換の行が現在のように失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の範囲変数の型検査は脱糖と実行を行わず、既存の VM の拡大は固定の起点付きの添字であった。実行境界に4行の表を一つ置き、外部 IO の準備は既存の比較器を共有した。交換の表は型検査済みソースから Lean の実入口へ渡す別の境界を持ち、既存19行に節の行を一つ加えた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 不要である。pipeline・Direct／Request・参照インタプリタ・既存の交換器を使う。共通の値の被覆関数は本番の署名と型検査が使用し、試験専用の公開 API は足していない。

既存の試験の削除・ignore 化は0件である。本番のコードは10行追加・43行削除、Rust の試験は58行追加・1行削除、比較入力は新規23行と cases の4行を追加した。`accessor` の許容は本番の規則の拡大ではなく、交換形式の独立した検査対象を assertion に正しく含める修正である。

### 完了条件と未実施の範囲

| 完了条件 | 今回の結果 |
|---|---|
| 第5.2節の各入力群で処理系と Lean の実入口の受理が一致 | 未完了。絶対形・based・secrets・R、based の拡大列、R→R／Top、式内の9形の受理は上の19行で一致。節の受理形の交換で停止した |
| `with-at-value.bnt` の形を両側で受理 | 済み。上の `with-at-value` 行、`surfaceCheck` 終了0・`ok: true` |
| R→Top の最小入力と退行試験 | 済み。下のコマンドと出力を参照。Direct／Request／参照評価は完全名の1件の中で確認 |
| 拒否の対照、起点の違う拡大・逆向きの拡大 | 今回は未実施。既存の拒否試験は最後の lib／scoped_calls の結果と区別する。新しい実入口の負例の接続は未実施 |
| 未知・予算境界・全体超過後の内側、成功値番号不一致・別名 | 実入口への比較は未実施 |
| 動的な同じ pattern／対象の R=A・R=B、新 δ と専用 At の実行結果の対応 | 今回の VM／参照評価では内外を確認したが、Lean の新 δ／専用 At との比較器の接続は未実施 |
| `AtDelta.core_agrees` に基づく比較器の対応 | 未実施。未接続のまま成功とは数えない |
| 旧六規則の維持 | 既存試験は最後の局所検査で確認するが、第5.2節の実入口の新しい比較としては未実施 |
| `scripts/check-formal.sh` の全体 | 未起動。節の接続が済んでおらず、最終の関係状態に達していない。終了値・入口別の結果・全体の生出力は存在しない |
| 処理系が Lean の実入口より多く受理する形 | 接続済み19行に新しい受理の不一致は0件。節は交換できず準備段階で止まるため、P1 の規則上の反例とは認定していない。全入力群についての不存在は未確認 |

短い試行は19入力の実入口比較4.163秒、最初の build 24.743秒であった。空き容量は最初32 GiB、build 後31 GiBであり、25 GB の下限を満たした。全比較の所要は未見積である。既存の `check_named.py::full_report` には `surfaceCheckAll` が数時間かかる場合の説明もあり、今回の19行の所要だけで全体が40分以内とは推定しない。20分を超えた単一のコマンドはない。

### 実行コマンドと出力

以下では `U=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.33` とする。実行は `rtk proxy python3 "$U/check.py" <記録名> <コマンド>` で包んだ。個々の終了値・秒数・生出力のバイト数・SHA-256・出力の行を [今回の証拠](evidence/continued3/) に保存した。

| コマンド | 終了 | 所要 | 出力の行・結果 |
|---|---|---|---|
| `cargo test -p benitoite --test scoped_calls -- --exact at_open_range_widening_matches_reference` | 101 | 2.289秒 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.89s``<br>``test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 68 filtered out; finished in 0.46s``。[記録](evidence/continued3/regression-before.json) |
| `cargo test -p benitoite --test scoped_calls -- --exact at_open_range_widening_matches_reference` | 0 | 9.665秒 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 7.99s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 0.75s``。[記録](evidence/continued3/regression-after.json) |
| `env BENITOITE_DESUGAR_DIFF_DIR=target/r30.33/continued3/exchange cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_entry_comparison --nocapture` | 0 | 4.073秒 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.91s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 58 filtered out; finished in 2.18s``。[記録](evidence/continued3/at-19-exact-fixed.json) |
| `python3 -B $U/compare.py target/r30.33/continued3/exchange/at-entry target/r30.33/continued3/comparison` | 0 | 4.163秒 | ``stdout の19 JSON 行は comparison-19.json の各行と一致（各行の exit: 0、result: {ok: true}、matches: true）``。[記録](evidence/continued3/compare-19.json) |
| `env BENITOITE_DESUGAR_DIFF_DIR=target/r30.33/continued3/clause cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_entry_comparison --nocapture` | 101 | 2.354秒 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 58 filtered out; finished in 2.22s``。[記録](evidence/continued3/clause-exact.json) |
| `formal/.lake/build/bin/surfaceCheck $U/evidence/continued3/clause-schema/named-programs-corpus.json $U/evidence/continued3/clause-schema/named-programs-builtins.json $U/evidence/continued3/clause-schema/named-programs-stdlib.json golden based target/r30.33/continued3/clause-reader.json` | 2 | 0.244秒 | ``unsupported surface clause field: nranges``。[記録](evidence/continued3/clause-reader.json) |
| `target/debug/benitoite run $U/range-widen-top-minimal.bnt` | 0 | 1.212秒 | ``出力なし。main の終了0（sample の脱糖も通過）``。[記録](evidence/continued3/top-run.json) |
| `cargo build -p benitoite --all-targets` | 0 | 24.743秒 | ``    Finished `dev` profile [unoptimized + debuginfo] target(s) in 24.63s``。[記録](evidence/continued3/build.json) |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 8.373秒 | ``    Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.24s``。[記録](evidence/continued3/clippy.json) |
| `cargo fmt --all -- --check` | 0 | 5.506秒 | ``出力なし（差なし）``。[記録](evidence/continued3/fmt.json) |
| `cargo test -p benitoite --test desugar_export` | 101 | 16.302秒 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.15s``<br>``test result: FAILED. 57 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out; finished in 15.16s``。[記録](evidence/continued3/desugar-final.json) |
| `cargo test -p benitoite --test scoped_calls` | 0 | 6.689秒 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s``<br>``test result: ok. 69 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.67s``。[記録](evidence/continued3/scoped-final.json) |
| `cargo test -p benitoite --lib` | 101 | 108.224秒 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: FAILED. 2074 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 106.96s``。[記録](evidence/continued3/lib-final.json) |

lib の6件は **sandbox の既知の失敗** であり、全て `Operation not permitted` / `PermissionDenied` であった。それ以外の lib の失敗は0件。完全名は以下である。最後の統合2対象・lib 全件はそれぞれ一度実行した。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

### 共通の指示9の grep と最後の確認

次の指定の grep は該当0行、grep の終了1（マッチなし）であった。試験のモジュール外の追加行も0行であり、個別の理由が必要な追加はない。[記録](evidence/continued3/source-grep.json)。

```sh
git diff 6c4320cee09e421c39fa91d5c7de1421c8f1465a -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

`git diff --check` は成功した。前のセッションの記録は改変せず、「続き3」を末尾へ追加した。今回の記録の相対リンク・個人の絶対パス・Python の構文・既知の HTTP の失敗件数を最後に照合した。

### 計画からのずれと申し送り

- 設計者が許可した値の被覆の共通化は完了した。最小入力の `run` と、同じ R／Top の Direct・Request・参照評価の退行試験は成功した。
- 次に必要なのは、節の剛な範囲変数・節の範囲束縛数・操作の非空の範囲列を現在の交換形式に接続する Lean 側の作業である。交換器だけで節の変数を関数の `rvar` へ読み替えると束縛を取り違えるため、採っていない。交換の欄／版の変更の要否と担当を取りまとめで決める必要がある。
- 受理の新しい規則を狭める必要があると確認したものではない。`formal/` の読者の不足で停止しており、Top への丸めや受理済みソースの拒否で埋めていない。
- 最後の `desugar_export` は節の行で失敗した。試験を削除・ignore 化して全体を緑にする処置はしていない。再開後は、この完全名の1件を最初に確認する。
- 第5.2節の残りの拒否の対照・未知／予算・実行時上限の Lean 比較・旧六規則・`AtDelta.core_agrees` の比較器の対応・全比較は未実施である。
- 単位全体の work、レビュー、取り込み、受け入れは取りまとめの担当であり、今回の成功として扱わない。

| 残る作業 | 見込み | 前提 |
|---|---|---|
| 節の範囲束縛・非空の操作の範囲列の交換の接続 | 不明 | Lean 側の編集範囲・担当・形式の判断 |
| 節の受理と拒否の対照、残りの第5.2節の比較入力、核との対応 | 不明 | 上記の接続後 |
| 局所検査と最終状態の全比較 | 局所の3対象は今回約131秒。全比較は不明 | 空き25 GB以上、短い試行による見積もり、40分超の見込みなら開始前に停止 |
| 記録の再照合、独立レビュー、取り込み前の検査と受け入れ | 不明 | 取りまとめ |


## 続き4（2026-11-18、corpus 17 の接続と第5.2節の全入力群の照合）

開始版 B_WORK は `e7b74fc7223df36f649b674c13caef1ffaef6021`、ブランチは `m014/r30.33` である。前の四回の記録を残し、本節だけを末尾へ追加した。依存・ツールチェーン・本番の受理規則・Lean のソースは変更していない。依頼の補足「続き4」に従い、最初の差で止めず、全入力群の37行を実入口へ渡した。

**R30.33 の完了条件は未達である。** 32行で受理又は拒否が一致した。Lean の受理が広い独立対照が1行、準備で停止するものが1行、Rust の限度付きの再解析と最終の受理を接続できていない予算の行が3行ある。比較できた行の P1 の差は0件である。予算の比較不能と Request 系の準備の失敗が残るため、補足「続き4」の停止条件に従い、`AtDelta.core_agrees` に基づく脱糖の比較器の仕上げと `scripts/check-formal.sh` 全体は行っていない。

文書との照合では、開始版の `r30/units.md` に R30.33 の節が見つからなかった（`rg -n 'R30.33' …/r30/units.md` は該当0行）。この単位の範囲は依頼に写された節と、より優先する続きの補足を用いた。private/AGENTS.md はこの作業木に存在しない。

### 変更したファイルと交換の接続

[変更ファイルの一覧](evidence/continued4/changed-files.json)には、変更済みと新規の両方を記録した。以下は役割ごとの内訳である。

| ファイル（`crates/benitoite/tests/` からの相対位置） | 変更と理由 |
|---|---|
| `desugar_export/exchange.rs` | 節の `nranges` とその文脈を表層・期待核の両方へ保持。節の変数を内側に置き、外側と祖先の節の番号を束縛数だけ移す。通常関数・操作・メソッドの範囲実引数を保持し、操作・クラスのメソッドの宣言の rangeParams を実際の種類列へ合わせる |
| `desugar_export/named_calls.rs` | 直接の名前の呼び出しは、名前の鍵より先に呼び出し式の鍵から範囲実引数を読む。間接 callee の内部へ外側の呼び出しの鍵を渡さない |
| `desugar_export/builtins.rs` | 組込みの使用を辿るときに節の種類列を前置し、番号と種類を照合する。閉じた候補だけを candidates へ書き、開いた原子は本体と節の文脈から Lean が準備する。範囲の実引数や効果の原子を Top に変えない |
| `desugar_export/at_entry.rs`・`desugar_export/at-entry/` | 20受理入力を保ち、拒否ソース・受理対照・予算境界・旧六規則の Request 系を追加。最終37行の Rust の診断を保存。拒否コードも検査し、型不一致を由来の拒否として数えない |
| `desugar_export.rs`・`desugar_export/named.rs`・`desugar_export/scope_tables.rs`・`desugar_export/range_budget.rs`・`desugar_export/lib.rs` | corpus の書き出しと独立入力の版の固定期待を16から17へ更新。sidecar は8を保持 |
| `desugar_export/check_named.py`・`desugar_export/check_batch3.py` | 読み戻す corpus の版を17へ合わせる |
| `desugar_export/interval.rs`・`desugar_export/interval/{manifest.rs,source.rs,prepare-range.py}` | 区間交換が持つ surfaceVersion を17へ更新。既存の区間の範囲変数の対象外の境界・件数は維持 |

この単位の `prepare.py` は比較ソースの作成、`mutations.py` は拒否の独立した対照の作成、`compare.py` は実入口の実行と分類、`check.py` はコマンドの終了値・所要・生出力のハッシュの保存を行う。`runtime.lean` は動的な同じ pattern と対象を A/B で閉じた δ の応答を検査する。追加の本番の差し込み口はない。

旧版の固定入力を再生成した理由は、Lean D4e が corpus 16 を拒否し、corpus 17 では空の範囲列と nranges=0 も必須にしたためである。本番のソースの範囲は各所で書き、署名や節が持つ実際の列をシリアライザの空列で補っていない。空の固定生成断片の fnRef は従来の補充を使う。raw JSON の固定期待に不要な差を増やさない。formal/ の入力は既に取りまとめが更新してあり、こちらで変更していない。

途中の一括検査では、空の fnRef.ranges の raw 材料の差、候補専用の小さな入力に ops がないこと、区間の既存の対象外の境界の変化を検出した。空列の補充の位置と、区間の材料の型を読む経路を直し、固定期待の意味や対象外件数を変更せず全件を通した。記録は desugar-intermediate2.json（54成功・4失敗）と desugar-intermediate3.json（58成功・失敗0）に分けた。別名と捕捉の最初のソースは E0401 で先に止まったため、固定の型注釈を付けて E0519 の拒否へ届く形に直した。拒否の行を消していない。

### 第5.2節の各入力群と全37行

[比較の全行](evidence/continued4/comparison-37.json)・[Rust の診断と予算の観測](evidence/continued4/rust-observed.json)・[入力の大きさとハッシュ](evidence/continued4/source-artifacts.json)を保存した。ソースは `crates/benitoite/tests/desugar_export/at-entry/`、各行の Lean の根拠は cases.json の lean 欄にある。excluded は全行で空、通常定義は inScope、record の取得関数は accessor として実入口が検査する。起点・secrets・rvar を保持し、新 At の受理を常に Top の入力へ置き換えていない。

拒否されたソースは型検査済みのプログラムを返さない。そのため `*-counterpart.bnt` の受理ソースを書き出し、`mutations.py` が契約又は由来の使用位置を戻した**独立の交換対照**を作る。これを拒否ソースの正規の脱糖結果とは呼ばず、脱糖一致の証拠にも使わない。別名の成功値・節引数の参照の変更は型を保ち、最終の Lean の拒否は unknownSource へ届いている。

| 第5.2節の入力群 | 今回の対応 |
|---|---|
| 絶対形・based・secrets・R | absolute・based・secrets・range-variable。保持した添字で両側受理。range-minimal・range-header も再確認 |
| based の拡大列 | based-widen で exact→同じ起点の tree→Top と各射影を保持。different-base と reverse-widen は両側拒否 |
| R の拡大列 | range-widen で R→R／Top を両側受理。range-other・range-fixed は異なる S／固定の非 Top への拡大を両側拒否 |
| 式内の使用 | expression-constructor/list/record/interpolation/binary/pipe/try/match/lambda の9形を両側受理 |
| 節と境界 | clause-variable は節の新しい At の R を witness で制約し両側受理。clause-argument・captured は両側 unknownSource |
| 未知と予算 | unknown・success-mismatch・alias は両側拒否。予算の3行は下記の接続不足を明示し、一致と数えない |
| 実行時上限 | runtime.lean の A/B の δ と、既存の完全名 at_static_index_follows_caller_instantiation の Direct／Request を実行。同じ `/**` の pattern と `/a/x`、A=`/a/**`・B=`/b/**` に対し Ok／StaticIndex。核とδの脱糖比較器は未接続 |
| 旧六規則 | legacy-dynamic・legacy-expression は両側受理、legacy-widen は旧拡大の後の非 Top の射影を両側拒否。legacy-relative の独立対照は Lean 側が広い。Request の三規則を通る legacy-request は標準表の準備で停止 |

| 行 | Rust | Lean 実入口 | 分類・理由 |
|---|---|---|---|
| `absolute` | 受理 | 受理（終了0） | match  |
| `based` | 受理 | 受理（終了0） | match  |
| `secrets` | 受理 | 受理（終了0） | match  |
| `based-projection` | 受理 | 受理（終了0） | match  |
| `with-at-value` | 受理 | 受理（終了0） | match  |
| `range-variable` | 受理 | 受理（終了0） | match  |
| `range-minimal` | 受理 | 受理（終了0） | match  |
| `range-header` | 受理 | 受理（終了0） | match  |
| `based-widen` | 受理 | 受理（終了0） | match  |
| `range-widen` | 受理 | 受理（終了0） | match  |
| `expression-constructor` | 受理 | 受理（終了0） | match  |
| `expression-list` | 受理 | 受理（終了0） | match  |
| `expression-interpolation` | 受理 | 受理（終了0） | match  |
| `expression-binary` | 受理 | 受理（終了0） | match  |
| `expression-pipe` | 受理 | 受理（終了0） | match  |
| `expression-try` | 受理 | 受理（終了0） | match  |
| `expression-record` | 受理 | 受理（終了0） | match  |
| `expression-match` | 受理 | 受理（終了0） | match  |
| `expression-lambda` | 受理 | 受理（終了0） | match  |
| `clause-variable` | 受理 | 受理（終了0） | match  |
| `different-base` | 拒否 | 拒否（終了1） | match call signature is invalid |
| `reverse-widen` | 拒否 | 拒否（終了1） | match call signature is invalid |
| `alias` | 拒否 | 拒否（終了1） | match unknownSource |
| `success-mismatch` | 拒否 | 拒否（終了1） | match unknownSource |
| `unknown` | 拒否 | 拒否（終了1） | match unknownSource |
| `captured` | 拒否 | 拒否（終了1） | match unknownSource |
| `clause-argument` | 拒否 | 拒否（終了1） | match unknownSource |
| `range-other` | 拒否 | 拒否（終了1） | match call signature is invalid |
| `range-fixed` | 拒否 | 拒否（終了1） | match call signature is invalid |
| `legacy-dynamic` | 受理 | 受理（終了0） | match  |
| `legacy-relative` | 拒否 | 受理（終了0） | Lean-more  |
| `legacy-widen` | 拒否 | 拒否（終了1） | match unknownSource |
| `legacy-expression` | 受理 | 受理（終了0） | match  |
| `budget-at-limit` | 比較不能（既定のソースは受理） | 受理（終了0） | budget-unconnected  |
| `budget-past-limit` | 比較不能（既定のソースは受理） | 拒否（終了1） | budget-unconnected unknownSource |
| `budget-whole-inner` | 比較不能（既定のソースは受理） | 拒否（終了1） | budget-unconnected unknownSource |
| `legacy-request` | 受理 | 準備失敗（終了2） | preparation  |

### 比較不能と差の根拠、停止の理由

**予算3行は、Rust の限度付きの再解析と最終の受理が未接続である。** `ScopeBodyInput::analyze_with_limits` は公開だが、At の選択添字は型検査の resolve_at が `ScopeAnalysis::select_index` へ登録する。再解析で作った別の ScopeAnalysis には登録されない。select_index は typeck 内部だけの関数である。公開の `required_ranges` をそのまま呼ぶと、At 自身は `Err(MissingInput(NodeId(11)))`、上限内の射影は `Ok([[PendingIndex(NodeId(11))]])` となった。これらを成功や Top に読み替えていない。試験専用の公開 API は足さない。

| 行 | 指定した上限（operations） | Rust の局所解析 | Lean の実入口 |
|---|---|---|---|
| budget-at-limit | body=6・whole=100 | 6操作、停止なし。射影の選択添字は PendingIndex | 受理 |
| budget-past-limit | body=5・whole=100 | Ok の2操作を足せず、body の超過。射影は Exceeded | unknownSource で拒否 |
| budget-whole-inner | body=100・whole=4 | outer の4操作の後、whole の超過。内側の射影も Exceeded | 内側の番号18の射影を unknownSource で拒否 |

Lean の上限は compare.py が最終の入力の scopeAcceptance.limits へ設定してから実入口へ渡す。named の write が attach_metadata で既定値を付け直すため、Rust の生の書き出しに設定した値だけで実入口の限度付きの比較を成功としない。最終の実入口の入力は comparison-artifacts.json のハッシュで区別した。初回の既定上限の実行は compare-expanded.json、指定上限を入れたものは compare-final.json と compare-reviewed.json であり、初回を予算境界の証拠に使わない。

この3行は、既定の pipeline::check_text の受理と別の予算の Lean の拒否を比べた P1 の反例ではない。Rust の比較欄を null、分類を budget-unconnected とし、既定のソースの受理は sourceAccepted に分けている。再開には、最終の選択添字を保持する限度付きの Rust の受理を、試験専用の差し込み口なしで観測する方法が要る。外側と内側の費用・停止の観測だけを受理一致へ格上げしない。

**Request 系の行は標準の署名の照合で停止する。** legacy-request.bnt は、checkRequestIn → Ok → widenRequestIn と元の成功値の requestInValue を使い、Rust の型検査・脱糖・書き出しは成功する。Lean の実入口は次の行で終了2になり、受理の判定へ届かない。[生の短い出力](evidence/continued4/legacy-request-surface.log)。

```text
surfaceCheck: builtin signature disagrees with the standard table: [Http.sendIn]
```

根拠の入口は `Exchange.CheckInput.prepareParts` の signatureGaps の検査、標準行は `Release.Refinement.ScopeSignatures.sendIn` である。Http.sendIn を入力から除く、標準表の照合を外す、名前を変えて差を隠す処置はしていない。元のソースは Http.sendIn を直接呼ばず、標準の宣言の到達閉包を照合する段で差が出ている。処理系の受理規則を狭めて対処する問題とは認定していない。

**Lean 側の受理が広い独立対照は legacy-relative の1行である。** ソースの Scope.checkPathIn の pattern が relative/** であり、Rust は E0459（invalid constant scope pattern）で拒否する。動的 pattern の Top の受理ソースから literal を戻した独立対照を、Lean は受理した。この入力を At の非 Top の受理行の達成には数えない。核や処理系の規則を変えず、差を記録して続けた。

比較できた32一致行と1差の行には、Rust が受理して Lean の実入口が拒否する P1 の差はない。予算・Request は比較不能であり、全入力群についての P1 の確認を完了したとは結論しない。補足「続き4」の「P1 の差又は比較不能が残るなら、全比較は実行せずに一覧を書いて止める」に該当するため、ここで接続の実装を止めた。

### 完了条件の判定

| 完了条件 | 判定 |
|---|---|
| 第5.2節の各入力群で受理が一致する比較の行がある | 未達。上表の32行は一致。予算3行・Request1行は比較不能、旧相対形の独立対照1行は Lean 側が広い |
| with-at-value.bnt の形を両側で受理 | 済み。Rust の完全名の1件に含み、37行の with-at-value は surfaceCheck 終了0・ok=true |
| AtDelta.core_agrees に基づく比較器の対応 | 未実施。runtime.lean の二つのδの guard と既存VM試験の成功を、この比較器の完了とは数えない |
| scripts/check-formal.sh 全体の終了0 | 未実施。補足「続き4」の条件により未起動。全体の終了値・各入口の成否・生出力は存在しない |
| 処理系が越える形と処置 | 比較可能な行の P1 の差は0件。比較不能を解消するまでは単位全体として未確認。本番の規則の変更は0 |

最初に空き31 GiBを確認し、build 後も30 GiBで25 GBの下限を満たした。短い試行は対象 Lean build `build surfaceCheck desugarDiff`（終了0、Build completed successfully (2093 jobs)、ロック待ち0秒）と20行の比較5.945秒である。37行の最終比較の所要は下の表に記す。全件の surfaceCheckAll の所要をこの有限の試行から40分以内と推定せず、未見積のまま全比較を起動していない。20分を超えた単一のコマンドはない。

### test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** corpus 17 が、処理系の選択した At の添字・節の束縛・範囲実引数を失わず実入口へ渡し、受理又は拒否と診断の分類を比較できる契約を守る。比較不能は成功の件数に入れない。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 節の変数を関数の番号へ写す、非空の call.ranges を空列にする、起点を Top にする、別名を成功値と認定する、拒否を型の誤りで代用する、といった変更で失敗する。今回の修正前の節の書き出しの停止と、途中の型不一致による拒否を実際に検出した。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 型検査とVMの既存の表は、Lean の交換の読者と標準の署名の照合へ届かない。既存の at-entry の表へ行を加え、named::Export と実 pipeline を共有した。実行時の観測は既存の完全名を引用し、新しいVM試験は重ねていない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 追加していない。予算の行を成功化するために select_index を公開せず、接続不足として記録した。新しい交換のJSONの欄は Lean D4e が要求した本物の境界を使う。

試験の削除・ignore化は0件である。深い入れ子・長いリストは追加しておらず、gc-stress の大きさの切替が必要な入力もない。at-entry の37行のRustの試験本体は約5秒で、単独で10秒を超えない。src の変更は0行である。試験と交換器は783行追加・87行削除であり、新規ソースを含む。[行数の内訳](evidence/continued4/diff-stats.json)・[ファイルの一覧](evidence/continued4/changed-files.json)に記録した。

### 実行したコマンドと出力

`U=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.33` とする。全て `<repo>` から実行した。局所コマンドは `rtk proxy python3 "$U/check.py" <記録名> <コマンド>` で包み、記録名ごとのJSONへ終了値・秒数・生出力のバイト数・SHA-256・出力の行を保存した。J は指定のロック付きlakeを codex-r33 で呼ぶ略記であり、一つのファイルには env lean -M 12288 を使う。

| コマンド | 終了 | 秒 | 出力の行 |
|---|---:|---:|---|
| `env BENITOITE_DESUGAR_DIFF_DIR=target/r30.33/continued4/review cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_entry_comparison --nocapture`（[at-exact-reviewed](evidence/continued4/at-exact-reviewed.json)） | 0 | 5.844 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.11s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 58 filtered out; finished in 4.68s`` |
| `cargo test -p benitoite --test desugar_export -- --exact scope_tables::records_range_variables_outside_signatures_and_rejects_invalid_signature_indices`（[signature-exact](evidence/continued4/signature-exact.json)） | 0 | 0.211 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 58 filtered out; finished in 0.05s`` |
| `cargo test -p benitoite --test desugar_export -- --exact export_preserves_range_parameter_context`（[range-header-exact](evidence/continued4/range-header-exact.json)） | 0 | 0.266 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 58 filtered out; finished in 0.14s`` |
| `python3 -B $U/compare.py target/r30.33/continued4/review/at-entry target/r30.33/continued4/comparison-reviewed`（[compare-reviewed](evidence/continued4/compare-reviewed.json)） | 1 | 8.581 | 詳細は記録JSONと比較の全行 |
| `J env lean -M 12288 ../$U/runtime.lean`（[runtime-lean-final](evidence/continued4/runtime-lean-final.json)） | 0 | 0.766 | ``[lake-locked] wait=0s run=1s rc=0`` |
| `cargo test -p benitoite --test scoped_calls -- --exact at_static_index_follows_caller_instantiation`（[runtime-vm](evidence/continued4/runtime-vm.json)） | 0 | 1.802 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.59s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 0.25s`` |
| `cargo build -p benitoite --all-targets`（[build-reviewed](evidence/continued4/build-reviewed.json)） | 0 | 5.997 | ``    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.91s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings`（[clippy-reviewed](evidence/continued4/clippy-reviewed.json)） | 0 | 4.881 | ``    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.73s`` |
| `cargo fmt --all -- --check`（[fmt-reviewed](evidence/continued4/fmt-reviewed.json)） | 0 | 3.738 | 出力なし |
| `cargo test -p benitoite --test desugar_export`（[desugar-reviewed](evidence/continued4/desugar-reviewed.json)） | 0 | 14.654 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 58 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 14.51s`` |
| `cargo test -p benitoite --test scoped_calls`（[scoped-final](evidence/continued4/scoped-final.json)） | 0 | 5.476 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 69 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.34s`` |
| `cargo test -p benitoite --lib`（[lib-final](evidence/continued4/lib-final.json)） | 101 | 101.725 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: FAILED. 2074 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 100.38s`` |

lib は2074件成功・33件既存ignore、HTTP の6件だけが **sandbox の既知の失敗** であった。理由は全て Operation not permitted / PermissionDenied で、それ以外の失敗は0件である。[完全名の記録](evidence/continued4/lib-known-failures.json)。最終の統合2対象とlib全件は各一度実行した。その後、named_call の文脈を直接の名前だけに限定する交換器の見直しを行ったため、古くなった build・clippy・fmt と desugar_export だけを再検査した。lib と scoped_calls が使う src はその前後とも同じであり、その結果を引用している。work、独立レビュー、取り込み、受け入れは取りまとめ担当であり、今回の成功として扱わない。

### 共通の指示9の grep と申し送り

指定の grep は該当0行、終了1（マッチなし）である。B_WORK からの src 差分自体が0バイトであり、試験モジュールの外の理由が必要な追加行も0行である。[記録](evidence/continued4/source-grep.json)。

```sh
git diff e7b74fc7223df36f649b674c13caef1ffaef6021 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

比較の生の各入力・報告・ログは大きさとSHA-256を[comparison-artifacts.json](evidence/continued4/comparison-artifacts.json)に残した。局所のログは各コマンドの記録JSONへ同じ情報を残した。前の記録の引用先を手元の一時ディレクトリへ変えていない。

| 残る手順 | 見込み | 依存・担当 |
|---|---|---|
| 限度付きの再解析に最終の At の選択添字を接続し、予算3行の受理を比較 | 不明 | 型検査と検査境界の担当・許可範囲を取りまとめで判断。試験専用APIで埋めない |
| legacy-request の Http.sendIn の標準署名の準備の差を解消 | 不明 | 原因を宣言と標準表で照合。署名を変える場合は設計者判断が必要 |
| 全入力群の再照合と AtDelta.core_agrees の比較器の対応 | 不明 | 比較不能の解消後。今回のruntime.leanの成功とは別に必要 |
| 最終の関係状態の check-formal.sh 全体 | 不明 | 比較不能・P1の差がないこと、空き25 GB以上、40分超の見込みなら起動前停止 |
| 局所検査・独立レビュー・取り込み・受け入れ | 局所の既定3対象は約2分、他は不明 | 関係する修正後の古くなった検査を実行し、取りまとめで確認 |

最後の照合では、続き4の相対リンク22件、Pythonの構文4ファイル、比較37行と分類の件数、最終の検査記録、編集範囲、個人の絶対パスがないことを確認した。`git diff --check` は成功した。lib の一度目の起動を包むパスに番号の区切りの誤記があり、Python がファイルなしで終了2となったため、正しいパスで起動し直した。誤記の起動では cargo は未起動であり、lib の実行回数に含めていない。


## 続き5（2026-11-18、Http.sendIn の署名の各欄の照合）

基準 B_WORK と開始時の HEAD は `3fb0dd81ef0ceece2872f2108647bd6972f074d4`、ブランチは `m014/r30.33` である。前の五回の記録は残した。`units.md` から分かれた `units-de.md` の R30.33 と今回の依頼の当該節に実質的な食い違いはない。改造全体の勧告照合を引き継ぎ、依存とツールチェーンを変更していない。git の書き込み操作とネットワークの使用は行っていない。

### 結果と停止条件

**未完了。Http.sendIn の戻り値の成功型が、処理系ではレコード、Lean の標準署名では不透明型であるため停止した。** 補足「続き5」の「処理系の宣言と Lean の標準表の意味が違うなら、直さずに、食い違う欄と両方の根拠を書いて止める」に該当する。交換器の誤記と認定して data を opaque へ写し替える処置はしていない。

今回は Request の署名の原因を先に特定した。この停止条件を確認したため、既定上限付近の大きな予算入力の生成、AtDelta.core_agrees に基づく比較器の変更、check-formal.sh 全体は未実施である。予算入力を作った、又は既定の予算で一致したとは扱わない。残る比較不能があるため、全比較の起動条件も満たしていない。

### Http.sendIn の一欄ずつの照合

[send-signature.lean](send-signature.lean) は、今回書き出した legacy-request の corpus と builtin sidecar を読み、実入口と同じ `CanonicalNames.ofInputs` と `CanonicalNames.json` で名前を変換し、`primSignature` と `ScopeSignatures.sendIn` の十欄を照合する。型・効果は `BuiltinAgreement.shapeCheck` と同じ `CheckArguments.tysEq`・`CheckCompare.rawTyEq`・`rawEffEq` を使う。比較は標準の原子の支持で足りる sendIn の欄に限る。Result の外形と二引数も実際に分解し、想定外なら誤りで止める。署名と入力を変更せず、prepareParts の失敗を受理へ読み替えない。

| 欄 | 処理系の書き出し（名前変換後） | Lean の ScopeSignatures.sendIn | 照合 |
|---|---|---|---|
| tparams | `[]` | `[]` | true |
| neffs | `0` | `0` | true |
| names | `["request"]` | `["request"]` | true |
| params | `[opaque "Http.RequestIn" (rvar 0)]` | 同左 | true |
| ret | `data "Result" [data "data:536" [], opaque "NetworkError" Top]` | `data "Result" [opaque "Http.Response" Top, opaque "NetworkError" Top]` | **false** |
| eff | `Http.Connect (rvar 0)` の単一原子 | 同左 | true |
| kind | `io` | `io` | true |
| opEff | `some "Http.Connect"` | 同左 | true |
| rkinds | `[endpoint]` | 同左 | true |
| shape | `single endpoint 0` | 同左 | true |

実行は終了0、8.490秒、`[lake-locked] wait=0s run=9s rc=0` である。ここでの終了0は照合結果の表示に成功した意味であり、署名一致の意味ではない。[全十欄と変換後の署名](evidence/continued5/signature-fields.json)は `ret=false`・`successTypeMatches=false`・`errorTypeMatches=true` を含む。[実行の記録](evidence/continued5/signature-probe.json)に生出力929バイトとSHA-256を残した。型引数の制約の命題は実入口の ShapeEq と同じく比較対象ではない。原子の有限表の実比較を使い、不一致を単なる名前の表示から推定していない。

処理系の根拠は `crates/benitoite/src/prelude/stdlib/Network/Http.bnt` の Connect 内の `sendIn`（31行）と、`public record Response`（44行）である。Response は `status: Integer`・`headers: List[Pair[String, String]]`・`body: Bytes` の三欄を持つ。交換器の `Surface.ty`（`tests/desugar_export/exchange.rs`）は `TyCon::Adt` を data として書き、今回の sidecar でも `data:536` は `typeName="Response"`・`isRecord=true`・上記三欄の宣言を持つ。[元の署名と成功型の宣言](evidence/continued5/signature-source.json)に保存した。したがって、処理系の宣言と交換器の出力はこの点で一致する。

Lean の根拠は `formal/Benitoite/Release/Refinement/ScopeSignatures.lean` の `sendIn`（36〜38行）であり、成功型を `.opaque "Http.Response" (.fixed .top)` とする。`Exchange.CanonicalNames` の名前の変換は型の構成子 data を opaque に変えない。`data:536` を仮に同じ表示名へ写しても、この構成子の違いは残る。失敗型の NetworkError と、endpoint の範囲の種類・範囲番号・効果・対象位置は全て一致している。差を隠すには宣言又は標準の型の意味を変えることになるため、この担当では変更しない。

実入口の再現は、同じソースを `pipeline::check_text` → 脱糖 → `named::Export` で書き出し、`surfaceCheck corpus builtins stdlib golden legacy-request report` へ渡す。Rust は受理・書き出し成功、Lean は終了2で次の一行となった。[短い生出力](evidence/continued5/legacy-request-surface.log)。これは受理の不一致の P1 と数えず、準備の失敗として分類する。

```text
surfaceCheck: builtin signature disagrees with the standard table: [Http.sendIn]
```

### 第5.2節の比較と完了条件

既存の全37行を、今回の最終状態から書き出し直して再比較した。[全行の一覧](evidence/continued5/comparison-37.json)に各行のRustとLeanの判定・診断・所要・入力のハッシュを残した。所要8.361秒、終了1であり、**一致32行、Lean側が広い1行、予算未接続3行、署名の準備失敗1行**である。比較できた33行にP1の差は0件である。旧い小さい上限を指定した予算3行は `accepted=null` のまま保ち、既定の型検査の成功との比較へ格上げしていない。

| 入力群・完了条件 | 今回の結果 |
|---|---|
| 絶対形・based・secrets・R | absolute・based・secrets・range-variable を含め、全て両側受理を再確認 |
| based の拡大列 | based-widen は両側受理。different-base・reverse-widen は両側拒否 |
| R の拡大列 | range-widen は両側受理。range-other・range-fixed は両側拒否 |
| 式内の使用 | expression-* の9行は両側受理 |
| 節と境界 | clause-variable は両側受理、clause-argument・captured は両側拒否 |
| 未知と予算 | unknown・success-mismatch・alias は両側拒否。既定上限での予算3行は未実施 |
| 実行時上限・AtDelta.core_agrees の比較器 | 今回は未実施。前回のruntimeとVMの成功を比較器の接続済みへ読み替えない |
| 旧六規則 | legacy-dynamic・legacy-expression は両側受理、legacy-widen は両側拒否。legacy-relative はLeanが広い。legacy-request は上記の準備失敗 |
| with-at-value.bnt の形 | 両側受理を再確認。Rustの完全名1件の表に含み、with-at-value の surfaceCheck は終了0・ok=true |
| 第5.2節の全入力群の一致 | 未達。予算とRequestが比較不能 |
| scripts/check-formal.sh 全体 | 未実施。終了値・各入口の成否・所要は存在しない。局所の比較を全体の成功としない |
| 処理系が越える形と処置 | 比較可能な33行のP1は0件。全入力群については未確認。処理系の受理規則とformalの変更は0 |

旧非絶対形の独立対照 legacy-relative は、Rust がE0459、Leanが受理する前回と同じ差である。補足「続き5」の指示どおり記録して続け、今回の停止理由にはしない。全37行の拒否の対照を残し、excluded・outOfScope・Topへの丸めを新しく導入していない。

### test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 新規のRustテストは追加していない。調査用のLean台本は、実入口が照合する標準の署名のどの欄が違うかを観測する。既存のAtの表を通常の書き出しの境界から再実行した。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 既存の表は範囲番号・起点・由来の脱落を検出する。今回の台本は既存の失敗の原因を示す調査用であり、署名一致の退行テストと称していない。実際にretの不一致を表示し、失敗を成功へ変えていない。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の実入口の比較は署名差を既に検出していた。今回はその同じ入力を読み、実入口の名前の変換と型の比較をそのまま使って、原因の欄だけを調べた。恒久的なテストを別の層へ重複追加していない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。select_index の公開、本番のフラグ・引数・信頼条件の追加は行っていない。予算の未接続を埋めるAPIも作っていない。

試験の削除・ignore化・期待の変更は0件である。Rustの本番コードとテストの増減はともに0行である。新たな深い入力・長いリストのテストを追加しておらず、gc-stressの縮小や長い試験への分類が必要な新規テストもない。

### 変えたファイルと検査の入口

- `r30/r30.33/check.py`: 既存の検査の包みへ `R30_CHECK_PHASE=continued5` の保存先の選択を追加した。既定のcontinued4を保ち、過去の記録を上書きしない。検査のコマンドの失敗と20分の打ち切りの扱いを変えていない。
- `r30/r30.33/send-signature.lean`（新規）: 上記の署名の十欄とResultの二位置を実際に照合する調査の台本。formalの外に置き、本体の定義・署名は変更しない。
- `r30/r30.33/evidence/continued5/`（新規）: 検査の終了値・所要・出力の行、生出力の大きさとSHA-256、比較37行、署名の各欄と元のResponseの宣言を保存した。
- `r30/r30.33/results.md`: 本節を追記した。

以下は `<repo>` から実行した。`U=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.33`、`C=env R30_CHECK_PHASE=continued5 python3 "$U/check.py"` とする。J は依頼の指定どおりのLAKE_LOCK_DIRとlake-locked.shをcodex-r33で呼ぶ略記である。全てのコマンドをCで包み、各記録へ終了値・秒数・出力の行・大きさ・SHA-256を保存した。先頭のrtk proxyは省略した。

| コマンド（Cの後の記録名と引数） | 終了 | 秒 | 出力の行 |
|---|---:|---:|---|
| `at-exact env BENITOITE_DESUGAR_DIFF_DIR=target/r30.33/continued5/export cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_entry_comparison --nocapture`（[記録](evidence/continued5/at-exact.json)） | 0 | 11.482 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 5.89s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 58 filtered out; finished in 4.62s`` |
| `signature-probe (cd formal && J env lean -M 12288 ../$U/send-signature.lean)`（[記録](evidence/continued5/signature-probe.json)） | 0 | 8.490 | ``[lake-locked] wait=0s run=9s rc=0`` |
| `compare python3 -B $U/compare.py target/r30.33/continued5/export/at-entry target/r30.33/continued5/comparison`（[記録](evidence/continued5/compare.json)） | 1 | 8.361 | 比較37行。上記の分類で終了1 |
| `build cargo build -p benitoite --all-targets`（[記録](evidence/continued5/build.json)） | 0 | 13.406 | ``    Finished `dev` profile [unoptimized + debuginfo] target(s) in 13.30s`` |
| `clippy cargo clippy -p benitoite --all-targets -- -D warnings`（[記録](evidence/continued5/clippy.json)） | 0 | 7.411 | ``    Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.29s`` |
| `fmt cargo fmt --all -- --check`（[記録](evidence/continued5/fmt.json)） | 0 | 3.710 | 出力なし |
| `desugar-final cargo test -p benitoite --test desugar_export`（[記録](evidence/continued5/desugar-final.json)） | 0 | 14.755 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.12s``<br>``test result: ok. 58 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 14.58s`` |
| `scoped-final cargo test -p benitoite --test scoped_calls`（[記録](evidence/continued5/scoped-final.json)） | 0 | 6.366 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 69 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.35s`` |
| `lib-final cargo test -p benitoite --lib`（[記録](evidence/continued5/lib-final.json)） | 101 | 102.569 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s``<br>``test result: FAILED. 2074 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 101.21s`` |
| `source-grep git diff 3fb0dd81ef0ceece2872f2108647bd6972f074d4 -- crates/benitoite/src \| grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'`（[記録](evidence/continued5/source-grep.json)） | 1 | 0.050 | 出力なし（該当0行） |

libは **sandboxの既知の失敗** 6件だけである。[完全名の一覧](evidence/continued5/lib-known-failures.json)を保存した。最終の統合2対象とlib全件は各一度実行した。build・clippy・fmtは全て終了0で、fmtの書き換えは不要であった。一つのコマンドが20分を超えたものはない。workは取りまとめの担当なので実行していない。

### 共通の指示9のgrep、計画からのずれと申し送り

上表のsource-grepは該当0行、終了1である。基準からの `crates/benitoite/src` の差分そのものが0バイトであり、試験モジュールの外で理由の必要な追加行も0行である。Rustのテストとformalの差分も0バイトである。生の出力と交換の入力は [artifacts.json](evidence/continued5/artifacts.json) に大きさとSHA-256を記録し、大きな生の入力は改造へ複製していない。

短い署名照合は8.490秒、既存37行の再比較は8.361秒だった。この計測を全比較の見込みと同一視していない。今回の調査にはLeanのビルドの変更はなく、単一ファイルを指定のロック付き `env lean -M 12288` で実行した。開始時と局所ビルド後の空きはいずれも30 GiBであり、25 GBを下回っていない。

計画からのずれは、予算入力の生成より先にRequestの署名差の原因を確定し、補足「続き5」の明示された停止条件に達したことである。P1の差を処理系の修正で隠す処置、表の行の除外、署名の変更は行っていない。今後の処置では、処理系が公開するResponseのレコードの意味を保ってLean側を接続できるか、取りまとめが設計者へ諮る必要がある。

| 残る手順 | 見込み | 条件・担当 |
|---|---|---|
| sendInの成功型のdata/opaqueの差の処置 | 不明 | 取りまとめ・設計者の判断。今回の担当は署名を変更しない |
| 既定予算の直前・超過後・全体超過後の内側の入力を台本で生成し比較 | 不明 | 停止の解除後。小さい試行から所要を測り、200 KB超はtargetへ置き、大きさとSHA-256を記録。試験用APIを足さない |
| 第5.2節の全入力群を再比較し、AtDelta.core_agreesの対応を比較器へ接続 | 不明 | P1の差・比較不能を残さない。legacy-relativeのLean側が広い差は記録して続ける |
| check-formal.sh全体（全関係定義・六入口・独立交換・区間・VM） | 不明 | 上記の解消後、空き25 GB以上、短い試行で見積もる。40分を超えそうなら起動前停止 |
| 変更後の局所検査と取りまとめのwork、独立レビュー、取り込み・受け入れ | 局所は今回実績で約2分30秒、他は不明 | 今回の局所は済み。後続の変更で古くなった検査を選び直す。取りまとめが最終確認 |


## 続き6（D4f の署名と既定予算の比較、2026-11-18）

### 開始版と今回の範囲

今回の B_WORK は `48c85113ac935c80c71e24cbd9f9d2355229fbfc`（D4f 取り込み済み）である。開始時の `git diff --stat` は出力なしであった。依頼の「続き6」を優先し、前の六回の記録を残した。依存とツールチェーンの変更はなく、改造全体の勧告の照合を引き継ぐ。ネットワークによる取得、git の書き込み操作、formal の変更は行っていない。

依頼の写しと枝の文書の差として、この枝の `r30/units.md` には R30.33 の節がない。`rg -n 'R30.33|L1 との接続' r30/units.md r30/detail.md` は該当なしであった。今回の依頼が単位の範囲と優先補足を直接指定しているため、その範囲で続けた。units.md 自体は編集していない。共通の指示、Lean L1 の設計第5節、D4・D4b〜D4f の申し送り、独立レビュー、07-03・07-04、At の固定署名、with-at-value の入力を読んだ。

開始時の `df -h /` は空き30 GiB、途中は29〜30 GiBであった。25 GBを下回る状態でビルドを始めていない。lake は全て依頼指定のロック付き入口（担当 `codex-r33`）を通し、単一ファイルは `env lean -M 12288` で実行した。surfaceCheck はそのビルド済みの実行ファイルを呼ぶ。work は取りまとめの担当なので実行していない。

### 変えたファイル

- `crates/benitoite/tests/desugar_export/at_entry.rs`: 既存の交換の試験に、生成したソースと cases.json の置き場を `BENITOITE_AT_ENTRY_SOURCES` で指定できるようにした。既定は元の37行である。通常の pipeline による受理・拒否と診断の検査、拒否の受理対照、脱糖、対象外を拒む検査は維持した。既存の公開の `ScopeBodyInput::analyze_with_limits(DEFAULT_SCOPE_LIMITS)` で、書き出したプログラムの既定予算・停止・保持数も記録する。本番のAPIを追加・公開していない。
- `r30/r30.33/generate-budget.py`（新規）: 既定の本体・全体の操作数の上限に達する At の実ソース3行と、拒否2行の受理対照を target へ生成する。ソースの大きさと SHA-256 も出す。
- `r30/r30.33/mutations.py`: 拒否の受理対照から元の表層へ戻す際、最後の At の動的パターンを元のリテラルへ戻す。対象が必ず一つであることを検査する。既存の非 Top の復元と組み合わせ、比較の実入力に元の範囲を保持する。
- `r30/r30.33/compare.py`: 一行ずつ計測する `--case` と、surfaceCheck の600秒の打ち切りを追加した。時間切れは判定不明・終了124で保存する。既定予算の行は limits が処理系と同じ四値であることを検査する。報告欠落や終了0/1以外を拒否の一致として扱わず、比較不能に分ける。空の行集合も成功と数えない。
- `r30/r30.33/check.py`: `continued6` の保存先を追加した。単一コマンドの20分の打ち切りは維持した。
- `r30/r30.33/evidence/continued6/` と本節: 実行記録、短い報告、生成物の大きさと SHA-256 を保存した。200 KBを超えるソースと交換の入力は target に置く。

本番のソースは追加0行・削除0行、Rust の試験は18行追加・1行削除である。試験の削除、ignore の追加、拒否の行の削減、署名の変更はない。`tests/scoped_calls/at.rs` と `scripts/check-formal.sh` は変更していない。

### D4f の再照合

D4f で更新された surfaceCheck を指定の入口で build し、既存37行を再び書き出して比較した。[比較の記録](evidence/continued6/comparison-initial.json)では、一致33行、Lean の受理が広い1行、旧い小予算だけの比較で本番との接続がない3行であった。準備の失敗は0件であり、前回の `legacy-request` の準備の失敗は解消した。予算の3行を成功と数えず、以下の既定予算の生成入力で置き換える。

`legacy-request` は Rust が受理し、Lean の実入口も終了0・`ok=true` となった。署名の[十欄の再照合](evidence/continued6/signature-fields.json)は tparams・neffs・names・params・ret・eff・kind・opEff・rkinds・shape が全てtrue、Result の成功型と失敗型もtrueであった。Response の元の record の書き出しを保ち、opaque への変換や標準表の変更を行っていない。Http の検査・拡大・射影を使うこの行を含め、既存37行の全てを今の実入口で比べ直した。

### 既定予算の入力と短い試行

[生成の台本](generate-budget.py)は、`python3 "$U/generate-budget.py" target/r30.33/continued6/final-budget-sources` で再現できる。U は本節末の検査の入口で定義する。`--probe 64`・`--probe 512` で短い試行を先に行った。64個の At は Rust の既定解析で262操作、512個は2,054操作となり、両方とも実入口が受理した。Lean の実入口はそれぞれ約3.3秒・26.3秒であった。この比率から全体上限の行は10分超の可能性があると見積もり、各行を別のコマンドに分け、各実入口を600秒で打ち切るようにした。

一つの At は、起点と対象の二つの局所の読み取り、呼び出しと事実の保存で4操作を消費する。Ok は2操作である（`AtScopeLower.actionCost`・`Run.step`）。32個ずつの match の腕へ分け、腕の終了では事実だけを戻して費用を累積する（`AtScopeLower.lowerArms`・`AtScopeLower.rejoin`）。一つの本体に数千の let を深く並べず、保持数の上限を先に踏まないようにした。受理の実入力は `{root}/a` の非 Top のままである。

| 生成した行 | 独立した狙い | Rust の通常入口の結果 |
|---|---|---|
| budget-at-limit | 4,094個の At と最後の検査・Ok で16,382操作。本体上限16,384の直前 | 受理。既定解析も16,382操作、停止なし |
| budget-past-limit | 4,095個の At と最後の検査・Ok で上限を超える | 拒否、`E0519 (budgetExceeded)`。診断は `body operations limit`、対象は `.sample` の先行順20614 |
| budget-whole-inner | 通常の引数として渡す四つのラムダに各16,384操作を並べる。全体65,536の後、外側の At で超過させ、新しいラムダの At と射影へ進む | 拒否、`E0519 (budgetExceeded)`。診断は `whole operations limit`、対象は `.sample` の先行順82481。受理対照の解析も全体65,536で停止し、新しい本体へ超過を引き継ぐ |

[生成したソースの大きさとSHA-256](evidence/continued6/generated-sources.json)、[生成したcases](evidence/continued6/generated-cases.json)、[Rustの診断と解析の記録](evidence/continued6/budget-rust.json)、[交換の入力の大きさとSHA-256](evidence/continued6/budget-exchange-artifacts.json)を残した。拒否の二行は通常入口が program を返さないため、動的パターンと Top の結果注釈を持つ受理対照を交換し、表層のパターンと範囲の添字だけを元の非 Top に戻して実入口へ渡す。これは従来の拒否の独立対照と同じ方法である。受理対照の解析メトリクスは原入力のメトリクスと区別する。特に本体超過の対照は動的パターンの読み取りが一操作増えるため、16,380操作を承認した後に停止する。元のソースの拒否理由は、元の通常入口の診断を直接検査している。

台本の準備中の失敗も検査記録へ残した。別名の wildcard だけの試行は At の予算を使わず6操作のままであったため採用しなかった。型注釈なしの予算超過は範囲推論が Top に戻る型不一致 `E0401` に届いたため、元のソースの At に非 Top の結果型を明示し、狙った `E0519 (budgetExceeded)` に届かせた。固定パターンのまま Top と注釈した受理対照も `E0401` となるため、対照のパターンだけを動的にした。list 内のラムダの腕は式内用の走査が束縛を作らず予算を使わなかったため、全体上限の入力は通常の引数のラムダへ直した。これらの失敗した試行を受理比較の成功には数えていない。

### test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 本番の既定予算の直前の受理、超過後の拒否、全体超過後の本体での忘却、および同じ非 Top の表層を Lean の実入口がどう判定するかを、既存の交換の境界で確認する。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 上限の値の食い違い、超過時に由来を残す変更、全体超過を本体の入口で回復させる変更、範囲を交換時に Top へ落とす変更、入口の失敗や報告欠落を一致として数える変更である。今回の生成は新しい比較入力であり、本番の不具合を直した退行テストと称していない。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 前の小予算の三行は解析の再実行だけで、通常の型検査の最終の受理に接続していなかった。既存の表の試験を再利用し、生成した三行のソース・独立対照を同じ交換器へ渡した。別の層の Rust のテストを重複追加していない。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。select_index の公開も本番のフラグ・引数の追加もない。追加した環境変数は既存のテストの入力ディレクトリの選択だけであり、本番のAPIには入らない。通常の pipeline と既存の交換器をそのまま使う。

生成した大きな入力での完全名の試験は84.15秒を要したため、通常の短いテストとは別の、明示指定する長い比較の計測として扱う。既存の試験の既定入力37行は15.47秒以内の統合対象全体に収まり、既存の ignore と大きさを変更していない。この入力は AST と型検査・交換だけを通り、VM の長い実行やヒープの回収を追加していない。gc-stress の実行用の大きさやスレッドのスタックを変えて通したものではない。gc-stress の追加実行は依頼の局所検査に含まれないため未実施である。

### 最終の比較一覧と停止の判定

**R30.33 の完了条件は未達である。** [静的受理の比較37行](evidence/continued6/comparison-final.json)は、一致35行、記録済みの Lean が広い1行、実入口の時間切れによる比較不能1行となった。比較できた36行で P1 の差は0件である。比較不能を拒否の一致へ変換していない。実行時の新δと専用の核の対応はこの37行とは別に未接続であり、R30全体のP1や全入力群の照合完了は主張しない。

`budget-whole-inner` の surfaceCheck は600.011秒で打ち切られた。比較コマンドはJSONの準備・保存を含め602.198秒、終了124であった。実入口の報告ファイルは生成されず、`leanAccepted=null`・`result=null` として保存した。処理系の通常入口が拒否したことは確認済みだが、Lean の拒否は確認できていない。補足「続き5」の「Lean の実入口が一つの入力に10分を超えそうなら、その行を測って止め」に従い、追加のLean実行と全比較は行わず、一覧を保存して停止した。失敗した局所の入口は surfaceCheck、入力は budget-whole-inner、原因は600秒の時間制限である。形式化の定義の誤りやP1の反例と認定したものではない。

上限の直前は surfaceCheck が終了0・`ok=true`（256.601秒）、本体超過後は終了1・`ok=false`（288.873秒）、拒否の理由は `unknownSource`、同じ先行順20614であった。後者の比較コマンド自体は、Rust の拒否との一致を確認して終了0となった。本体の直前の交換入力は、全体入力の生成を直す前後でcorpus・builtins・stdlib・coverageの全バイトが同一であることを[確認](evidence/continued6/generator-review.json)し、同じ行の実行結果を再利用した。

| 入力 | Rust | Lean 実入口 | 分類 |
|---|---|---|---|
| absolute | 受理 | 受理 | 一致 |
| based | 受理 | 受理 | 一致 |
| secrets | 受理 | 受理 | 一致 |
| based-projection | 受理 | 受理 | 一致 |
| with-at-value | 受理 | 受理 | 一致 |
| range-variable | 受理 | 受理 | 一致 |
| range-minimal | 受理 | 受理 | 一致 |
| range-header | 受理 | 受理 | 一致 |
| based-widen | 受理 | 受理 | 一致 |
| range-widen | 受理 | 受理 | 一致 |
| expression-constructor | 受理 | 受理 | 一致 |
| expression-list | 受理 | 受理 | 一致 |
| expression-interpolation | 受理 | 受理 | 一致 |
| expression-binary | 受理 | 受理 | 一致 |
| expression-pipe | 受理 | 受理 | 一致 |
| expression-try | 受理 | 受理 | 一致 |
| expression-record | 受理 | 受理 | 一致 |
| expression-match | 受理 | 受理 | 一致 |
| expression-lambda | 受理 | 受理 | 一致 |
| clause-variable | 受理 | 受理 | 一致 |
| different-base | 拒否 | 拒否 | 一致 |
| reverse-widen | 拒否 | 拒否 | 一致 |
| alias | 拒否 | 拒否 | 一致 |
| success-mismatch | 拒否 | 拒否 | 一致 |
| unknown | 拒否 | 拒否 | 一致 |
| captured | 拒否 | 拒否 | 一致 |
| clause-argument | 拒否 | 拒否 | 一致 |
| range-other | 拒否 | 拒否 | 一致 |
| range-fixed | 拒否 | 拒否 | 一致 |
| legacy-dynamic | 受理 | 受理 | 一致 |
| legacy-relative | 拒否 | 受理 | Lean が広い（既知） |
| legacy-widen | 拒否 | 拒否 | 一致 |
| legacy-expression | 受理 | 受理 | 一致 |
| legacy-request | 受理 | 受理 | 一致 |
| budget-at-limit | 受理 | 受理 | 一致 |
| budget-past-limit | 拒否 | 拒否 | 一致 |
| budget-whole-inner | 拒否 | 判定不明（600秒） | 比較不能 |

| 設計第5.2節の入力群／完了条件 | 今回の結果 |
|---|---|
| 絶対形・based・secrets・R、based と R の拡大列 | 正例・逆拡大・起点違い・異なる変数・固定非Topの負例が実入口と一致。対象外とTopへの置換で数えていない |
| 式内の使用 | constructor・list・record・補間・演算・パイプ・try・match・lambda の行が一致 |
| 節と境界 | 節の範囲変数の受理、節引数と捕捉の拒否が一致 |
| 未知と予算 | 未知・別名・成功値不一致の拒否と、既定予算の直前／本体超過後が一致。全体超過後の内側の本体は時間切れで比較不能 |
| 旧六規則とHttp | 旧動的・旧拡大の拒否・式内・Requestが一致。legacy-relativeだけは既知のLeanが広い差として残る |
| with-at-value.bnt | Rust・実入口とも受理。比較行は対象外でなく、起点付きの非Topの射影を持つ |
| 実行時上限R=A/B、新δと専用Atの同じ結果 | scoped_callsの既存実行試験は成功。今回runtime.leanは未実施で、AtDelta.core_agreesに基づく比較器対応は未実装。既存試験の成功をこの対応の完了とは数えない |
| scripts/check-formal.sh全体 | 未実施。比較不能が残ったため起動条件を満たさない。終了値・全入口の集計・全比較の生出力は存在しない |
| 処理系がLeanを越える形と処置 | 比較できた静的36行では0件。受理規則を狭める変更や署名の変更は行っていない。未接続の範囲は残る |

全比較の六入口（desugarDiff・builtinCheck・coverageDiff・coverageProgramDiff・surfaceCheck・surfaceCheckAll）の全関係定義の検査、および独立交換・intervalDiff・VMの全比較は全て未実施である。局所のsurfaceCheckの成功を全比較の成功として引用しない。全比較の所要は依然不明で、40分を超えそうなコマンドを起動した事実もない。

### 実行したコマンドと出力

全て `<repo>` から実行した。`U=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.33`、`C=env R30_CHECK_PHASE=continued6 python3 "$U/check.py"` とする。下表は `C` の後のラベルとコマンドであり、コマンドの引数の全て、終了値、所要、生の出力の大きさとSHA-256はリンク先に保存している。長いUと、指定されたロック付きlake入口のパスは、表だけ略記する。`BENITOITE_AT_ENTRY_SOURCES` の相対パスは、Cargoが試験の作業ディレクトリをcrateに置くことに合わせている。

| ラベルとコマンド | 終了 | 秒 | 出力の行 |
|---|---:|---:|---|
| [surface-build](evidence/continued6/surface-build.json) `env 'LAKE_LOCK_DIR=<locks>' '<lake-locked>' codex-r33 build surfaceCheck` | 0 | 0.553 | ``Build completed successfully (2090 jobs).``<br>``[lake-locked] wait=0s run=0s rc=0`` |
| [at-initial](evidence/continued6/at-initial.json) `env BENITOITE_DESUGAR_DIFF_DIR=target/r30.33/continued6/export cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_entry_comparison --nocapture` | 0 | 12.954 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 7.33s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 58 filtered out; finished in 4.62s`` |
| [signature-probe](evidence/continued6/signature-probe.json) `env 'LAKE_LOCK_DIR=<locks>' '<lake-locked>' codex-r33 env lean -M 12288 ../$U/send-signature.lean` | 0 | 7.716 | ``[lake-locked] wait=0s run=8s rc=0`` |
| [compare-initial](evidence/continued6/compare-initial.json) `python3 -B $U/compare.py target/r30.33/continued6/export/at-entry target/r30.33/continued6/comparison-initial` | 1 | 10.162 | 出力なし、又は詳細は記録を参照 |
| [budget-probe](evidence/continued6/budget-probe.json) `env BENITOITE_AT_ENTRY_SOURCES=../../target/r30.33/continued6/probe-sources BENITOITE_DESUGAR_DIFF_DIR=target/r30.33/continued6/probe-export cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_entry_comparison --nocapture` | 0 | 2.715 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.27s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 58 filtered out; finished in 0.44s`` |
| [probe-compare](evidence/continued6/probe-compare.json) `python3 -B $U/compare.py target/r30.33/continued6/probe-export/at-entry target/r30.33/continued6/probe-comparison` | 0 | 2.517 | 出力なし、又は詳細は記録を参照 |
| [budget-at-probe](evidence/continued6/budget-at-probe.json) `env BENITOITE_AT_ENTRY_SOURCES=../../target/r30.33/continued6/probe-at-sources BENITOITE_DESUGAR_DIFF_DIR=target/r30.33/continued6/probe-at-export cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_entry_comparison --nocapture` | 0 | 0.6 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 58 filtered out; finished in 0.49s`` |
| [probe-at-compare](evidence/continued6/probe-at-compare.json) `python3 -B $U/compare.py target/r30.33/continued6/probe-at-export/at-entry target/r30.33/continued6/probe-at-comparison` | 0 | 3.337 | 出力なし、又は詳細は記録を参照 |
| [budget-512-export](evidence/continued6/budget-512-export.json) `env BENITOITE_AT_ENTRY_SOURCES=../../target/r30.33/continued6/probe512-sources BENITOITE_DESUGAR_DIFF_DIR=target/r30.33/continued6/probe512-export cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_entry_comparison --nocapture` | 0 | 1.742 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 58 filtered out; finished in 1.59s`` |
| [probe512-compare](evidence/continued6/probe512-compare.json) `python3 -B $U/compare.py target/r30.33/continued6/probe512-export/at-entry target/r30.33/continued6/probe512-comparison` | 0 | 26.434 | 出力なし、又は詳細は記録を参照 |
| [budget-default-export](evidence/continued6/budget-default-export.json) `env BENITOITE_AT_ENTRY_SOURCES=../../target/r30.33/continued6/budget-sources BENITOITE_DESUGAR_DIFF_DIR=target/r30.33/continued6/budget-export cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_entry_comparison --nocapture` | 101 | 12.112 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 58 filtered out; finished in 11.96s`` |
| [budget-default-export2](evidence/continued6/budget-default-export2.json) `env BENITOITE_AT_ENTRY_SOURCES=../../target/r30.33/continued6/budget-sources BENITOITE_DESUGAR_DIFF_DIR=target/r30.33/continued6/budget-export cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_entry_comparison --nocapture` | 101 | 14.652 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 58 filtered out; finished in 14.55s`` |
| [budget-default-export3](evidence/continued6/budget-default-export3.json) `env BENITOITE_AT_ENTRY_SOURCES=../../target/r30.33/continued6/budget-sources BENITOITE_DESUGAR_DIFF_DIR=target/r30.33/continued6/budget-export cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_entry_comparison --nocapture` | 101 | 31.209 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 58 filtered out; finished in 31.08s`` |
| [budget-default-export4](evidence/continued6/budget-default-export4.json) `env BENITOITE_AT_ENTRY_SOURCES=../../target/r30.33/continued6/budget-sources BENITOITE_DESUGAR_DIFF_DIR=target/r30.33/continued6/budget-export cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_entry_comparison --nocapture` | 0 | 79.484 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 58 filtered out; finished in 79.31s`` |
| [budget-final-export](evidence/continued6/budget-final-export.json) `env BENITOITE_AT_ENTRY_SOURCES=../../target/r30.33/continued6/final-budget-sources BENITOITE_DESUGAR_DIFF_DIR=target/r30.33/continued6/final-budget-export cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_entry_comparison --nocapture` | 0 | 84.284 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 58 filtered out; finished in 84.15s`` |
| [budget-before-compare](evidence/continued6/budget-before-compare.json) `python3 -B $U/compare.py target/r30.33/continued6/budget-export/at-entry target/r30.33/continued6/budget-before --case budget-at-limit` | 1 | 0.042 | 出力なし、又は詳細は記録を参照 |
| [budget-before-compare2](evidence/continued6/budget-before-compare2.json) `python3 -B $U/compare.py target/r30.33/continued6/budget-export/at-entry target/r30.33/continued6/budget-before --case budget-at-limit` | 0 | 256.815 | 出力なし、又は詳細は記録を参照 |
| [budget-after-compare](evidence/continued6/budget-after-compare.json) `python3 -B $U/compare.py target/r30.33/continued6/final-budget-export/at-entry target/r30.33/continued6/budget-after --case budget-past-limit` | 0 | 289.266 | 出力なし、又は詳細は記録を参照 |
| [budget-whole-compare](evidence/continued6/budget-whole-compare.json) `python3 -B $U/compare.py target/r30.33/continued6/final-budget-export/at-entry target/r30.33/continued6/budget-whole --case budget-whole-inner` | 124 | 602.198 | 出力なし、又は詳細は記録を参照 |
| [fmt-first](evidence/continued6/fmt-first.json) `cargo fmt --all -- --check` | 1 | 3.9 | 出力なし、又は詳細は記録を参照 |
| [build](evidence/continued6/build.json) `cargo build -p benitoite --all-targets` | 0 | 14.96 | ``    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.87s`` |
| [clippy](evidence/continued6/clippy.json) `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 7.622 | ``    Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.49s`` |
| [fmt](evidence/continued6/fmt.json) `cargo fmt --all -- --check` | 0 | 3.868 | 出力なし、又は詳細は記録を参照 |
| [desugar-final](evidence/continued6/desugar-final.json) `cargo test -p benitoite --test desugar_export` | 0 | 16.636 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.15s``<br>``test result: ok. 58 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 15.47s`` |
| [scoped-final](evidence/continued6/scoped-final.json) `cargo test -p benitoite --test scoped_calls` | 0 | 6.4 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 69 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.40s`` |
| [lib-final](evidence/continued6/lib-final.json) `cargo test -p benitoite --lib` | 0 | 97.489 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 2080 passed; 0 failed; 33 ignored; 0 measured; 0 filtered out; finished in 96.16s`` |
| [source-grep](evidence/continued6/source-grep.json) `/bin/bash -c 'git diff 48c85113ac935c80c71e24cbd9f9d2355229fbfc -- crates/benitoite/src \| grep -E '"'"'^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'"'"''` | 1 | 0.023 | 出力なし、又は詳細は記録を参照 |

途中の失敗は、前述の入力の準備と最初のfmt差分である。`budget-before-compare` の最初の実行は、書き出しの完了前でrust-observed.jsonがまだ無く、FileNotFoundErrorで終了1となった。完了後に同じ行を正規に実行し、`budget-before-compare2` で一致を確認した。以後の入力の読み取りは前段の完了後に行った。これらの失敗を成功の証拠に含めていない。fmt差分は `cargo fmt --all` で修正し、最終のfmt検査は終了0である。

完了条件の完全名 `scope_tables::at_entry::exports_at_entry_comparison` は、元の表と生成した表をそれぞれ指定し、`--exact` で `test result: ok. 1 passed` を確認した。生成した表の行はbudget-at-limit・budget-past-limit・budget-whole-innerの3行で、受理1・拒否2である。書き出しの成功はLeanの実入口の時間切れを解消したことを意味しない。

最終の局所検査は、desugar_exportが58件成功・1件既存のignore、scoped_callsが69件成功、libが2,080件成功・33件既存のignore、失敗0件であった。依頼でsandboxの既知の失敗とされた6件も、今回は全件成功した。[HTTPモジュールの全17件と該当6件の行](evidence/continued6/lib-http.json)を保存した。今回「sandboxの既知の失敗」として数える失敗は0件である。二つの統合対象とlib全件は作業末に各一度実行した。build・clippy・fmtも最終状態で全て終了0である。

### 共通の指示9のgrep、保存物と申し送り

次のgrepは終了1、出力なし、該当0行であった（[記録](evidence/continued6/source-grep.json)）。B_WORKからのcrates/benitoite/srcの差分そのものが0バイトであり、試験のモジュールの外で理由を書く追加行も0行である。

```sh
git diff 48c85113ac935c80c71e24cbd9f9d2355229fbfc -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

計画からのずれは、全体の既定予算の行が10分で終わらず、依頼の停止条件に達したことである。静的受理の一覧は全37行を残し、最後の行を比較不能として示した。AtDelta.core_agreesの比較器とcheck-formal.sh全体は未実施のままである。処理系の判定を変える、Atの行を外す、上限を変える、時間切れを拒否へ読み替える処置は行っていない。

生成の台本の最後の見直しでは、説明用のlean欄とコメントを実在する `AtScopeLower.Run.step`・`AtScopeLower.rejoin` 等の名前へ訂正した。[再生成の照合](evidence/continued6/generator-review.json)で5ソースの全バイトと、lean欄以外のcasesの全値が同じことを確認した。保存した生の観測は当時の説明欄も保持している。時間計測や判定、交換入力の欄は編集していない。

[生の出力・入力の大きさとSHA-256の一覧](evidence/continued6/artifacts.json)を残した。大きな入力そのものは改造へコピーしていない。特に全体予算の元のソースは1,429,636バイト、SHA-256は `4ea8a129640336447a25a351a5dab4f5698e2a84bf7bacab11f6f3e994bda055` である。実入口に渡したcorpusと対になる二表の大きさとSHA-256も同一覧に含む。実入口のstdout・stderrは空であったが、報告未生成と時間切れは明示している。一つのコマンドが20分を超えたものはない。

| 残る手順 | 見込み | 再開条件・担当 |
|---|---|---|
| 全体65,536操作の入力を実入口で判定する方法・所要の処置 | 不明。今回600秒で未完了 | 取りまとめへ申し送る。処理系の既定上限とP1の条件を保つ。今回の担当はLeanを変更しない |
| 同じ全37行と設計第5.2節の実行時上限を含む残りの照合 | 静的の既存34行は約10秒、予算2行は約9分、全体の行と未接続分は不明 | 比較不能を解消した後。既知のlegacy-relativeはLeanが広い差として保持 |
| AtDelta.core_agreesに基づく比較器対応 | 不明 | P1の差と比較不能が残らないことを先に確認する |
| check-formal.sh全体（六入口・独立交換・区間・VM） | 不明 | 接続後の最終状態で一度。空き25 GB以上、先に短い照合から見積もり、40分超の見込みなら開始前停止 |
| 追加変更後の局所検査、取りまとめのwork、独立レビュー、取り込み・受け入れ | 局所は今回約2分半、他は不明 | 今回の局所は済み。追加変更で古くなった検査を選び直す。最終確認は取りまとめ |


## 続き7（2026-11-18、At の対応を比較器へ接続）

### 対象と結論

当該の単位の節は `units.md` から分かれた `units-de.md` にある。開始時は依頼の写しと実質的な食い違いはなかった。最終点検で、取りまとめによる文書だけの更新 `6fcd0a1aa16a4c7e165c45709f412a3b2d52879e` を確認した。現行の `units-de.md` は全比較を R30.33 の目的と完了条件から外し、`plan.md` とともに R50 末の F-CONN へ割り当てている（設計者の決定2026-11-18）。依頼の写しとの差として報告し、文書を正とする。こちらから git の書き込みや当該二文書の編集をしたものではない。処理系・Lean・交換の関連ソースはこの更新で変わっていない。

基準 B_WORK と開始時の HEAD は `a87c2750f41549e164088214c8c022fb202402a7`、ブランチは `m014/r30.33` である。前の七回の記録は残した。`units.md` から分かれた `units-de.md` の R30.33 と依頼文に実質的な食い違いはない。今回は依頼文の「続き7」を優先し、At の対応の接続と短い試行を行った。依存・ツールチェーン・本番のソース・`formal/` を変更せず、改造全体の勧告照合を引き継いだ。git の書き込み操作、ネットワークの使用、Lean の全体ビルド、`scripts/check-formal.sh` 全体の実行は行っていない。取りまとめが使用する `compare_long_tmp.py` も変更していない。

**続き7で依頼された比較器の対応は接続済みである。R30.33 全体の完了は主張しない。** 既存の37入力・31か所の At と、動的な同じ入力を A/B で具体化する実ソースの1入力・1か所の At が対応した。`with-at-value` は処理系・Lean の実入口の双方で受理された。全体予算の長時間の行の確認は取りまとめの担当として残る。全比較は現行の単位の完了条件の外であり、R50 末の F-CONN の担当である。

### 変更したファイルと比較の方法

| ファイル（根は `<repo>`） | 変更と理由 |
|---|---|
| `crates/benitoite/tests/desugar_export/at_entry.rs` | 既存の交換に `at-core.json` を加え、At の三入力・範囲添字・種類・公開名・Result の形を専用核の表示として保持する。A/B の実ソースを交換する `exports_at_runtime_correspondence` を追加した。ソースは既存の VM・参照インタプリタと共通の `at_instantiation.rs` の caller 行を読み、複製しない |
| `crates/benitoite/tests/desugar_export/check_at.py`（新規） | Lean の実脱糖 `desugarDiff` と専用核の表示を照合する比較器。固定添字・範囲変数を保つ。正例2行・拒否22行の自己検査を同じ比較の入口に置く |
| `crates/benitoite/tests/desugar_export/check_named.py` | `check-formal.sh` が最後に呼ぶ既存の読者へ、既存の at-entry と A/B の at-runtime の比較を接続する。既存の全件・六入口の件数検査を保つ |
| `r30/r30.33/core-runtime.lean`（新規） | `AtDelta.core_agrees` を実際に適用して、比較器が作る `PublicNames.checkPathInAt` の専用核との対応を型検査する。A/B の δ と専用核の閉じた計算の結果、保持対象・スナップショット・診断九欄を比較する |
| `r30/r30.33/probe-entries.py`（新規） | 全比較が使う五入口を短い同じ At 入力で測る台本。非0終了又は報告の欠落を成功にしない |
| `r30/r30.33/check.py` | 続き7の記録先と、比較器の出力の行の保存を追加する |
| `r30/r30.33/results.md`・`evidence/continued7/` | 本節と、コマンドの終了値・所要・生出力の大きさと SHA-256、比較表、交換出力の目録を追加する |

現行の Rust IR の交換は、At を公開名の `app (prim Scope.checkPathInAt)` として書く。`Exchange.Comp` の形式を追加せず、corpus 17 の実際の書き出しを保ち、別の表示で専用核との対応を示した。Rust の側の表示は、corpus と同じ JSON の正規化（固定範囲を `fixed` で包む処理を含む）の後で作る。Python の側も、定義全体が一致した場合は同じ corpus の書き出しから専用核の表示を作り、Rust 側の写しと照合する。独立の根拠は Lean の `desugarDiff` の定義全体の一致と、その形に適用する `AtDelta.core_agrees` である。

Lean の報告が定義全体の JSON の一致を確認したときに限り、独立の expected は元の core と同じ値であると扱う。不一致があれば報告の `expectedDefinition` を必ず使う。準備の失敗、報告の欠落、定義の件数の欠落、`excluded`、`outOfScope`、裸の At の頭、不正な三入力・添字の列は対応済みにしない。At 以外の周囲の構文もそのまま比較する。元の範囲を Top へ変える規則も、範囲変数を閉じる規則も置いていない。

`expression-record` の取得関数 `Rendered.text` に限り、既存の全比較が記録する結果型の篩の差が1定義ある。同じ `known_program_difference` を再利用して、定義全体で結果型以外に差がないことを確かめる。At を持つ定義をこの既知の差に入れることは禁止し、At の31か所とは別の欄 `knownAccessorDifferences` に残した。新しい既知の差や除外を追加したものではない。

`core-runtime.lean` の閉じた計算は、専用核の三入力を読み、`prepareClosed_eq` が `AtPrepare` と等しいことを示す準備と、`Step.E_AtPrepareError`・`E_AtOk`・`E_AtError` の枝で使う `checkAt` を評価する。Result の注釈は δ の `opaque` と専用核の `scoped` だけを区別して検査する。構成子・範囲添字・保持対象・スナップショット・診断の九欄を省略しない。`none` や想定外の形の同士を一致として数えず、誤りにする。専用核の意味との対応には、新しい信頼条件を足さず、ファイル冒頭で既存の `AtDelta.core_agrees` を適用した。

### test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** 表層の At が、同じ三入力・添字・Result の形を持つ専用核と対応すること、動的な同じ pattern と対象でも A/B の具体化により Ok/StaticIndex が分かれることを守る。比較器の拒否は、引数・添字・種類・公開名・結果型・周囲の木の変更を独立に検出する。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 書き出しで R を Top 又は別の番号へ変える、三引数を入れ替える、Path の種類又は公開名を Request の形にする、Result の誤り型を変える、周囲の構文の差を捨てる、比較の件数の欠落を成功として扱う変更である。これらの22行の拒否は、正例と同じ比較の入口で確認した。今回は本番の不具合の修正ではなく、未接続だった交換の契約の接続である。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 既存の VM と参照インタプリタは実行を確認するが、専用核への交換と Lean の実脱糖の比較を通らない。新しい実ソースの試験は交換境界に置き、既存の実行用の caller 行をそのまま共有した。既存の37行に同じ表示の書き出しを加え、新しい入力表を重ねていない。書き出しの準備は `write_correspondence_export` にまとめた。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。本番の API・公開範囲・引数・フラグは変更していない。通常の pipeline・既存の交換器・Lean の本物の入口を使う。比較の表示と台本は試験の側に限る。

新しい Rust の交換試験は単独0.41秒、既存の37入力の単独試験は4.78秒であった。新たな深い入れ子・長いリスト・大きな実行の試験は追加せず、10秒を超える新規試験や新しい ignore はない。既存の59件と1件の ignore を保ち、試験の削除・期待の緩和はない。gc-stress の追加実行は今回の局所検査に含まれず未実施である。本番のコードの行数の増減は0である。 今回の Rust の試験は115行追加・1行削除、既存の Python の最終読者は5行追加、新しい Python の比較器は184行である。試験の削除や本番の差し込み口の追加はない。

### 各条件の結果

| 条件／入力群 | 結果と根拠 |
|---|---|
| AtDelta.core_agrees に基づく比較器の対応 | 済み。既存37入力・31か所と、動的 A/B の1入力・1か所が対応。全比較の既存の最終読者からも呼ぶ形へ接続した。局所の実行は下表を参照 |
| 絶対形・based・secrets・R、based と R の拡大列、式内の使用、節と境界、未知・旧六規則 | 今回の交換と脱糖の対応の表は37行を全て通った。各行の At の個数は下表、全ての引数と添字は [比較報告](evidence/continued7/at-correspondence.json) に記録する。受理の比較36行の35一致・既知の Lean が広い1行という前回の結果を、今回の脱糖比較で上書きしない |
| 実行時上限 R=A/B | 済み。同じ動的 pattern `/**`・対象 `/a/x`・固定の起点で、A=`/a/**` は Ok、B=`/b/**` は StaticIndex。専用核と δ の全 payload が一致する。VM の Direct/Request と参照インタプリタは既存の同じ caller ソースで `ok|static-index` を返す |
| with-at-value | 処理系は受理。今の交換から `surfaceCheck` を再実行し、終了0・`ok=true`。起点付きの非Topを保つ。この行には At が1か所あり、対応の比較も通る |
| 処理系が Lean を越える形と処置 | 今回の局所照合では新しい P1 の差を検出していない。受理規則を変更していない。前回の比較できた静的36行の P1 差0件の範囲を広い保証へ読み替えない |
| 既定予算の全体超過後の内側の本体 `budget-whole-inner` | 今回は未実施。取りまとめの別の長時間実行の結果を待つ。既存37行にある短い予算入力の脱糖比較を、生成した大きな既定予算入力の実入口の受理比較として数えない |
| scripts/check-formal.sh 全体、六入口・独立交換・interval・VM の全比較 | 未実施。続き7で実行しないとの指示があり、現行の文書では R50 の F-CONN に割り当てられ、この単位の完了条件の外である。全体の終了値・全入口の集計・全比較の生出力は存在しない。局所の比較の成功を全比較の終了0として引用しない |

| 比較の行 | At のか所 | 結果 |
|---|---:|---|
| absolute | 1 | 対応（一致） |
| based | 1 | 対応（一致） |
| secrets | 1 | 対応（一致） |
| based-projection | 1 | 対応（一致） |
| with-at-value | 1 | 対応（一致） |
| range-variable | 1 | 対応（一致） |
| range-minimal | 1 | 対応（一致） |
| range-header | 0 | 対応（一致） |
| based-widen | 1 | 対応（一致） |
| range-widen | 1 | 対応（一致） |
| expression-constructor | 1 | 対応（一致） |
| expression-list | 1 | 対応（一致） |
| expression-interpolation | 1 | 対応（一致） |
| expression-binary | 1 | 対応（一致） |
| expression-pipe | 1 | 対応（一致） |
| expression-try | 1 | 対応（一致） |
| expression-record | 1 | 対応（一致） |
| expression-match | 1 | 対応（一致） |
| expression-lambda | 1 | 対応（一致） |
| clause-variable | 1 | 対応（一致） |
| different-base | 1 | 対応（一致） |
| reverse-widen | 1 | 対応（一致） |
| alias | 1 | 対応（一致） |
| success-mismatch | 1 | 対応（一致） |
| unknown | 0 | 対応（一致） |
| captured | 1 | 対応（一致） |
| clause-argument | 1 | 対応（一致） |
| range-other | 1 | 対応（一致） |
| range-fixed | 1 | 対応（一致） |
| legacy-dynamic | 0 | 対応（一致） |
| legacy-relative | 0 | 対応（一致） |
| legacy-widen | 0 | 対応（一致） |
| legacy-expression | 0 | 対応（一致） |
| budget-at-limit（小予算） | 1 | 対応（一致） |
| budget-past-limit（小予算） | 1 | 対応（一致） |
| budget-whole-inner（小予算） | 2 | 対応（一致） |
| legacy-request | 0 | 対応（一致） |
| runtime-ab | 1 | 対応（一致）。実行は A=Ok、B=StaticIndex |

比較器の自己検査の正例は、起点付きの固定添字と開いた `rvar 1` の2行である。各正例に、添字を Top に変える、bases・pattern・input をそれぞれ変える、kind・name・Result の errorType を変える、周囲の body を変える、型引数を足す、効果引数を足す、範囲引数を欠落させる11行の拒否を対にした。計2正例・22拒否である。各行は `PublicNames.checkPathInAt` と `AtDelta.core_agrees` に基づく。実ソースの受理の負例は前回からの入力表のまま残す。

### 実行したコマンドと出力

全て `<repo>` から実行した。`U=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/r30/r30.33`、`E=crates/benitoite/tests/desugar_export` とする。記録の入口は `env R30_CHECK_PHASE=continued7 python3 "$U/check.py" <ラベル> <コマンド>` である。各リンク先に全引数・終了値・所要・生出力のバイト数と SHA-256 を保存した。`<lake-locked>` と `<locks>` は依頼で指定された入口とロック置き場を表す。Lean は全てその入口の `codex-r33 env lean -M 12288` で実行し、既定の build を走らせていない。

| ラベルとコマンド | 終了 | 秒 | 出力の行 |
|---|---:|---:|---|
| [at-export-final-exact](evidence/continued7/at-export-final-exact.json) `env BENITOITE_DESUGAR_DIFF_DIR=target/r30.33/continued7/exact-export cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_entry_comparison --nocapture` | 0 | 4.878 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 59 filtered out; finished in 4.73s`` |
| [runtime-export-final-exact](evidence/continued7/runtime-export-final-exact.json) `env BENITOITE_DESUGAR_DIFF_DIR=target/r30.33/continued7/exact-export cargo test -p benitoite --test desugar_export -- --exact scope_tables::at_entry::exports_at_runtime_correspondence --nocapture` | 0 | 0.495 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 59 filtered out; finished in 0.37s`` |
| [at-correspondence-final](evidence/continued7/at-correspondence-final.json) `python3 -B $E/check_at.py target/r30.33/continued7/final-export/at-entry --self-test` | 0 | 1.848 | ``At correspondence selftest: 2 accepted, 22 rejected``<br>``At correspondence: 37 inputs, 31 At occurrences matched`` |
| [runtime-correspondence-final](evidence/continued7/runtime-correspondence-final.json) `python3 -B $E/check_at.py target/r30.33/continued7/final-export/at-runtime --self-test` | 0 | 0.084 | ``At correspondence selftest: 2 accepted, 22 rejected``<br>``At correspondence: 1 inputs, 1 At occurrences matched`` |
| [runtime4](evidence/continued7/runtime4.json) `指定の `<lake-locked> codex-r33 env lean -M 12288 ../$U/core-runtime.lean`（formal を cwd とする包み）` | 0 | 0.842 | ``AtDelta.core_agrees: A=Ok (index/snapshot/target), B=StaticIndex (all nine fields); delta/core agree``<br>``[lake-locked] wait=0s run=1s rc=0`` |
| [vm-ab-exact](evidence/continued7/vm-ab-exact.json) `cargo test -p benitoite --test scoped_calls -- --exact at_static_index_follows_caller_instantiation --nocapture` | 0 | 0.368 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 0.23s`` |
| [ref-ab](evidence/continued7/ref-ab.json) `cargo test -p benitoite --lib -- --exact refinterp::tests::at_static_index_matches_vm --nocapture` | 0 | 7.208 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 5.22s``<br>``test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2112 filtered out; finished in 0.77s`` |
| [with-at-value](evidence/continued7/with-at-value.json) `python3 -B $U/compare.py target/r30.33/continued7/export/at-entry target/r30.33/continued7/with-at-value --case with-at-value` | 0 | 0.483 | ``{"name":"with-at-value","classification":"match","accepted":true,"leanAccepted":true,"exit":0,"result":{"ok":true}}（主要欄）`` |
| [probes](evidence/continued7/probes.json) `python3 -B $U/probe-entries.py target/r30.33/continued7/export/at-entry/absolute target/r30.33/continued7/probes` | 0 | 4.48 | ``desugarDiff / builtinCheck / coverageProgramDiff / surfaceCheck / surfaceCheckAll は全て終了0`` |
| [build-final](evidence/continued7/build-final.json) `cargo build -p benitoite --all-targets` | 0 | 1.009 | ``    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.92s`` |
| [clippy2](evidence/continued7/clippy2.json) `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 0.616 | ``    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.50s`` |
| [fmt-final](evidence/continued7/fmt-final.json) `cargo fmt --all -- --check` | 0 | 8.077 | 出力なし |
| [desugar-final](evidence/continued7/desugar-final.json) `env BENITOITE_DESUGAR_DIFF_DIR=target/r30.33/continued7/final-export cargo test -p benitoite --test desugar_export` | 0 | 16.397 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 59 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 15.32s`` |
| [scoped-final](evidence/continued7/scoped-final.json) `cargo test -p benitoite --test scoped_calls` | 0 | 5.694 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: ok. 69 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.57s`` |
| [lib-final](evidence/continued7/lib-final.json) `cargo test -p benitoite --lib` | 101 | 100.001 | ``    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s``<br>``test result: FAILED. 2074 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 99.88s`` |

途中の失敗も記録した。`at-export` は `Export.write` が自己を消費するため後から参照できない Rust の E0382、`at-correspondence` は報告欄名 `outside` の取り違え、`at-correspondence2` は手元の Python 3.9 が `zip(strict=True)` を持たないこと、`at-correspondence3` は corpus の固定範囲の正規化の適用順の誤りで失敗した。件数を先に検査してから通常の zip を使い、corpus と同じ正規化済みの表示へ揃えて解消した。`runtime`・`runtime2` は Lean の修飾名と予約語の誤りであり、`runtime4` が終了0となった。`clippy` は serde_json::Value のワイルドカードを指摘し、対象の四種類を列挙して `clippy2` を通した。`fmt-first` の差は `cargo fmt --all` で直した。

`vm-ab` は誤って `at::` を付けた完全名で実行し、`test result: ok. 0 passed` だった。これは完了に数えない。`--list` で完全名を確認し、`vm-ab-exact` が `test result: ok. 1 passed` となった。失敗した初期の台本の出力を、処理系と Lean の不一致や成功済みの比較と呼んでいない。

lib 全件の結果は **sandbox の既知の失敗** である。`2074 passed; 6 failed; 33 ignored` の6件は全て `runtime::io::http::tests` であり、失敗の出力は `Operation not permitted (os error 1)` 又は `PermissionDenied` であった。他の失敗はない。対象は次の完全名である。

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

### 短い試行と全比較の見込み

ビルド前の `df -h /` は最初30 GiB、最後29 GiBの空きを示し、25 GBを上回った。単一のコマンドが20分を超えたものはない。長時間の `surfaceCheck` と並行する全体の Lean build は行っていない。

五入口に同じ現在の絶対パスの1入力・1定義を渡した。下表は最終の試行であり、[入口ごとの終了値・報告・生出力の大きさと SHA-256](evidence/continued7/probes-report.json) を保存した。最初の試行の所要は各0.027〜1.532秒、最終の試行は各0.043〜0.210秒である。キャッシュと同じ機械の並行実行で変動するため、関係定義の件数への単純な比例を全比較の見込みに使わない。

| 入口 | 終了 | 秒 | 報告の内容 |
|---|---:|---:|---|
| desugarDiff | 0 | 0.044 | プログラム・定義が各1一致、不一致0 |
| builtinCheck | 0 | 0.055 | errors=[]、summaryMismatchCount=0 |
| coverageProgramDiff | 0 | 0.043 | matched=1、mismatched=0、outOfScope=0、fuelExhausted=0 |
| surfaceCheck | 0 | 0.21 | ok=true、非TopのAtの受理 |
| surfaceCheckAll | 0 | 0.194 | matched=1、mismatched=0、preparationFailure=0、outOfScope=0 |

独立の `coverageDiff` と `intervalDiff` の短い試行は今回は未実施である。既存37入力の専用核の対応の全件は1.848秒、A/B の交換の対応は0.084秒であった。この追加の比較は短いが、全関係定義・全ての独立交換と実VMの全比較の所要は**不明**である。既存の最終読者にも全件の surfaceCheckAll は数時間かかる旨の記録があり、全比較を40分以内と見積もれる証拠は得ていない。取りまとめの全体予算の行と、全比較の別の長い段の実測が要る。

### 規約の grep と申し送り

次を B_WORK から実行した。

```sh
git diff a87c2750f41549e164088214c8c022fb202402a7 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

該当行は0、grep の終了値は1である。[記録](evidence/continued7/source-grep-final.json)の `sourceDiffBytes=0` のとおり、本番の src 自体に差分はない。試験の外の行の理由を補う対象はない。`git diff --check` も終了0であり、`formal/` と `compare_long_tmp.py` の差分は0である。

最終の交換出力232ファイル、計5,254,623バイトについて、[ファイルごとの大きさと SHA-256](evidence/continued7/exchange-artifacts.json)を残した。大きな交換の生出力は改造へ複製していない。再生成する入力の正は既存の at-entry と共有の at_instantiation.rs であり、再生成・比較のコマンドは本節と各記録にある。新しい大きな予算入力を作ったとは扱わない。

続き7は全比較を実行しないとの明示の指示に従った。実装の署名・受理の規則・交換の形式の版を変える判断はしていない。比較器の局所の成功は接続済みの根拠となるが、`check_named.py` の全体を通した結果は、R50 末の F-CONN の全比較に残る。

| 取りまとめへ残す手順 | 見込み | 受け入れの条件 |
|---|---:|---|
| 別の長時間実行の budget-whole-inner の結果の記録 | 不明 | Rust の拒否と Lean 実入口の結果を照合。今回の短い予算行で代えない |
| P1 の差・比較不能の残りを確認し、R30.33 をレビュー・受け入れする | 不明 | 全体予算の比較の記録が揃うこと |
| R50 末の F-CONN の scripts/check-formal.sh 全体 | 不明 | 終了値・各入口の成否・失敗名・所要・生出力の大きさとSHA-256を記録する。今回の局所の五入口を全比較として引用しない |

## 取りまとめの締め（2026-11-18）

取りまとめ（Claude）が八回のセッションの記録と差分を読んだ。この単位は、Lean の作業 L1 の処理系の側の接続（設計の第6節の D5 の処理系の分）を閉じる。

- 比較の結果: 静的な 37 行のうち 35 行が一致し、Lean だけが受理する既知の 1 行（`legacy-relative`。P1 に反しない）があった。比べた 36 行に、処理系が Lean の実入口より多く受理する形（P1 の差）は無かった。本体の予算の上限の直前と超過後の行も一致した。`AtDelta.core_agrees` に基づく比較器の対応は、31 か所の At と動的な A/B の 1 か所で成功した。この比較は `desugarDiff` の定義の一致と At の形を検査し、専用核の表示は同じ書き出しから Rust と Python が作る二つの写しを比べるものである。Lean が作る専用核との独立の全入力比較とは数えない。
- 比較の途中で見つけた Lean の交換の層の不足（起点付き・secrets の範囲、範囲変数、節の範囲の束縛と範囲の欄、`Http.Response`）は、Lean の段 D4c〜D4f で直し、この枝に合わせた。処理系の不具合（範囲変数の At の値の Top への拡大が実行時に処理系の不具合）は続き3で直した。
- `budget-whole-inner`（全体の予算の上限を超えた後の内側の本体）は、Lean の実入口が 600 秒で判定を返さず、比較不能のまま残る。処理系はこの行を `E0519`・`whole operations limit` で断る。生成の台本は [generate-budget.py](generate-budget.py) であり、小予算の同名の行と区別する。設計者の決定（2026-11-18）で、取りまとめが断りなく起動した 2 時間の実行を止め、R50 の F-CONN の入力に含める申し送りとした（`plan.md`）。
- `scripts/check-formal.sh` の全体は、設計者の決定（2026-11-18）でこの単位では行わず、R50 の末の F-CONN に任せる。

## 取りまとめの work

開発機で `scripts/check.sh --level work --base 4c39966d3aecc40d3bef191eea07858eff0893a5`（R30.32 の処置・設計書の反映、Lean L1 の D1〜D4f の取り込み、この単位の全ての変更を含む。自動の選択: fmt・lint_default・lib_default・統合テストの全て・source_rules・skill_generated・spec_tally・python_syntax・migrate_selftests・formal_build）を走らせ、外側 570 秒、終了 0 だった。lib は 2,080 件成功（sandbox で落ちた HTTP の6件を含む）。同じ機械でほかの重い作業が走っていなかったので、`random_programs::random_differential` も 60 秒の予算の内で成功した。
