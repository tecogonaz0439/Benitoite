# R30.20 の実装結果（停止）

2026-11-18。基準 B_WORK と作業開始時の HEAD はともに `8774fb10e3648460c55bd81fe96095be1858d89f`。ブランチは依頼指定の `m014/r30.20`。git の書き込み操作は行っていない。コマンドは `<repo>` を作業ディレクトリとして実行した。`rtk proxy` は出力を加工しない経由指定である。

## 停止の理由

**未完了である。** `vm_handlers::at_value_through_handler_clause_is_same` の L1・L2・L4 に相当する入力が、いずれも型検査で `E0519 unknownSource` となり、VM へ到達しなかった。共通の停止条件 (4)「利用者の書ける形を広げる・狭める新しい規則が要る」に従い、他の試験の追加と本番の修正を止めた。値の不一致や GC 後の破損を再現したものではない。

At で作る成功値の添字は `Scope.PathIn["{root}/data/a"]`、呼び出す操作は `File.readTextIn`、保護本体の効果は `File.Read["{root}/data/a"]` である。節引数 `captured` を射影すると、型の添字から所属を認定せず、局所の由来が無いとして拒否する。L2 の同じ起点内の明示的な `Scope.widenPathIn` も同じ理由で拒否する。起点付きの添字を Top や絶対形に変えて期待を通す処置は行っていない。

既存の `file_io::file_handler_clause_projection_and_widen_require_local_facts_for_non_top` は、絶対形の狭い節引数について同じ拒否を期待し、基準の本番コードのままで成功した。従って、今回の試験追加が生んだ本番の退行ではない。`units.md` の R30.21 は L1〜L5 の期待を更新する単位だが、受理すべき入力を処理系が断れば停止する指示であり、R30.20 に依存する。R30.20 の前に狭い節引数の射影・拡大の受理を実装する単位を置くか、担当と計画の見直しが必要である。

依頼の写しと、文書の第5.0節・R30.20 の節に実質的な食い違いは無かった。問題は、文書の完了条件と基準版の受理規則の食い違いである。`private/AGENTS.md` はこの worktree に存在しなかった。

## 変更したファイル

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/tests/vm_handlers.rs` | 指定の完全名の試験を追加した。L1〜L5 の表を同じ入口から型検査し、受理した L1・L2・L4 は脱糖・IR 検査・コード生成・バイトコード検証・Direct/Request の実行へ進める。`HeapConfig.stress = true` とし、節と再開後の確保を挟んで `/project/data/a` を観測する。現在は型検査の拒否により実行部分へ到達しない。152 行追加、削除なし。 |
| `r30/r30.20/results.md` | 停止理由、再現コマンド、実施済みと未実施を記録した。 |

本番コードは 0 行変更。固定署名、受理規則、ヒープの内部、VM の呼び出し規約は変更していない。許可されたファイル以外の変更、後の単位まで `#[cfg(test)]` にする本番項目、誤りの構成子の追加は無い。

## 完了条件の確認

| ターゲットと完全名 | 既定 | heap-verify | gc-stress |
|---|---|---|---|
| `vm_handlers` / `at_value_through_handler_clause_is_same` | **失敗**。L1・L2・L4 が E0519。実行へ未到達。 | 未実施（停止） | 未実施（停止） |
| `vm_lazy` / `path_bases_in_lazy_is_same_env` | 未実装・未実施（停止） | 未実施 | 未実施 |
| `vm_reference_cells` / `path_in_in_reference_is_same_path` | 未実装・未実施（停止） | 未実施 | 未実施 |
| `scoped_calls` / `range_value_survives_gc_in_closure` | 未実装・未実施（停止） | 未実施 | 未実施 |

表の行は次のとおりである。Lean の定義を列挙した表ではなく、runtime-cases の L1〜L5 を保持値の実行入口へ接続した表である。

| 行 | 入力 | 期待 | 実際 |
|---|---|---|---|
| L1 | `bind text <- Scope.pathInValue(path: captured)` の後で `resume(Result.Ok(text))` | 受理し、同じ絶対パスを返す | E0519 unknownSource |
| L2 | `Scope.widenPathIn` で `{root}/data/a` から `{root}/data/**` へ拡大した後で射影 | 受理し、同じ絶対パスを返す | E0519 unknownSource |
| L3 | Top の節引数を `{root}/data/a` に狭める | E0519 で拒否 | 期待どおりの診断一件。実行しない。 |
| L4 | `resume(Result.Ok(Scope.pathInValue(path: captured)))` | 受理し、同じ絶対パスを返す | E0519 unknownSource |
| L5 | `resume(Result.Ok(123))` | E0401 で拒否 | 期待どおりの診断一件。実行しない。 |

実行コマンド（終了 101、コンパイル 0.57 秒、試験 0.37 秒）:

```sh
rtk proxy cargo test -p benitoite --test vm_handlers -- --exact at_value_through_handler_clause_is_same
```

出力の該当行:

```text
running 1 test
test at_value_through_handler_clause_is_same ... FAILED
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 8 filtered out; finished in 0.37s
error: test failed, to rerun pass `-p benitoite --test vm_handlers`
```

各失敗の出力中の診断と notes の抜粋（実際の出力では各 Diagnostic の一行に含まれる）:

```text
L1: bind projection
code: Some(E0519)
reason: unknownSource
requiredUpperBound: ["{root}/data/a"]
knownUpperBound: Top (all targets)
source: no local provenance for the same successful checked value at this call

L2: widen within the same base
code: Some(E0519)
reason: unknownSource
requiredUpperBound: source ["{root}/data/a"]; destination ["{root}/data/**"]
knownUpperBound: Top (all targets)
source: no local provenance for the same successful checked value at this call

L4: expression projection
code: Some(E0519)
reason: unknownSource
requiredUpperBound: ["{root}/data/a"]
knownUpperBound: Top (all targets)
source: no local provenance for the same successful checked value at this call
```

初回の実行では、追加した Rust の試験で `checked` の宣言より前に診断を参照したため、E0425 でコンパイルに失敗した。宣言後へ移し、上記の再実行でコンパイル成功と本来の阻害要因を確認した。この初回の失敗は処理系の判定の根拠にしていない。

## 局所の検査

既存の拒否規則の確認（終了 0、コンパイル 0.52 秒、試験 0.56 秒）:

```sh
rtk proxy cargo test -p benitoite --test scoped_calls -- --exact file_io::file_handler_clause_projection_and_widen_require_local_facts_for_non_top
```

```text
running 1 test
test file_io::file_handler_clause_projection_and_widen_require_local_facts_for_non_top ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 59 filtered out; finished in 0.56s
```

ローカルのビルドと静的検査は、停止時点の試験差分がコンパイルできることを確認するために実行した。

| コマンド | 結果と出力 |
|---|---|
| `rtk proxy cargo build -p benitoite --all-targets` | 終了 0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.30s`` |
| `rtk proxy cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.66s`` |
| `rtk proxy cargo fmt --all -- --check` | 初回は追加行の整形差分で終了 1。`rtk proxy cargo fmt --all` の後、再確認で終了 0、出力なし。 |
| `git diff --check` | 終了 0、出力なし。 |

lib 全件（`pipeline::tests::stages_fit_the_measured_stack_*` を含む）、四つの統合ターゲット全件の三構成、および detail.md 第6節の heap-verify の `vm::` は未実施である。停止条件の再現後に、未達の機能を必要とする残りの試験を追加・実行していない。lib の `runtime::io::http::tests` の既知の六件も未実施であり、今回の失敗に含めない。今回の E0519 は sandbox の既知の失敗ではない。

20 分を超えたコマンドは無い。大きな入力の試験は追加しておらず、追加した試験は型検査まで 0.37 秒だった。実行部分と gc-stress の一件の所要時間は未測定であり、10 秒を超えるかの判断も未実施である。`check.sh --level work` は取りまとめの担当として未実施。`check-heap.sh` と doc_default は計画第6節で対象外であり、物理 GC・確保・根・障壁・epoch の不変条件は変更していない。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   At が保持する絶対パスが、`File.readTextIn` の節引数と再開した継続を通っても同じであり、同じ起点内の拡大でも変わらない契約を守る。Top から狭い添字を作れないことと、resume の結果型も同じ表で守る。現状は受理条件の不足を検出して停止しており、保持値の実行上の契約は未確認である。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   節へ渡す PathIn の取り違え、安全点での根の取り落とし、継続の復元時の戻り値の取り違え、拡大時の保持パスの再解決で失敗する。節引数の受理を未実装のまま実行試験ができたことにする誤りも、現在の E0519 により検出する。不具合の修正に伴う退行テストではなく、計画の受け入れ試験の追加である。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存の節の実行試験は一般の値と範囲引数を確かめる。File の節引数の局所由来の試験は狭い添字の射影・拡大を拒否する期待であり、At の成功値を狭い添字のまま節で射影し、GC を挟んで再開する実行には到達しない。追加試験はコード生成と VM の接続に固有の危険を、本物の処理系の各段を接続して確かめる境界に置いた。五行の準備と実行は一つの表で共有した。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。既存の `pipeline::check_text`・脱糖・コンパイル・`run::run_program` と既存のヒープ設定だけを使う。処理系内部のテストダブル、新しい本番の公開項目やフラグは加えていない。

既存のテストは削除・変更していない。本番の簡素化は対象外。L1・L2・L4 の期待を拒否へ変えたり、ignore を付けたりはしていない。追加した試験は現在失敗するので、成功した単位として取り込める状態ではない。

## 共通の指示 9 の grep

```sh
git diff 8774fb10e3648460c55bd81fe96095be1858d89f -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は 0 行、grep は終了 1（該当なし）。本番コードの差分自体が無い。試験のモジュールの外の行への理由付けは対象外である。

## 計画からのずれと申し送り

完了条件の最初の試験が受理規則で阻まれたため、残る三試験、RequestIn・PathBases の保持、三構成の全件、lib 全件は未完了である。再現を担う失敗した試験だけを残した。実行試験を通すために受理を広げる変更は、試験だけの R30.20 と署名を変えない読者の追随の許可の範囲に含まれない。

取りまとめでは、まず狭い節引数の射影・拡大を受理する規則を担当する単位と前提を確定する必要がある。その取り込み後に、この試験の L1・L2・L4 が型検査を通ることを確認し、残る保持経路の試験追加と三構成の検査を再開する。現在の失敗だけからヒープの実装を変更する根拠は無い。


## 続き（2026-11-18、取りまとめの判断に基づく再開）

前節までの停止記録は当時の結果として残す。以下は、設計者の依頼にある「続き（取りまとめの判断、2026-11-18 05:50）」を適用した結果である。今回の基準 B_WORK と開始時・検査時の HEAD は `236f2682797966e5b58b53e8cada670a6d214e88`、ブランチは `m014/r30.20`。開始時の作業ツリーは清浄だった。git の書き込み操作と本番コードの変更は行っていない。コマンドの作業ディレクトリは `<repo>` であり、`rtk proxy` は出力を加工しない経由指定である。`private/AGENTS.md` は存在しなかった。

### 続きの受理条件

前回の L1・L2・L4 の受理の期待が誤りであり、Lean の実入口も非 Top の節引数の射影・拡大を拒否する、という取りまとめの判断に従った。`OpenScopeAccept.contextsExpr` は `.handleE` の内部の型を推測せず、`ScopeLower.analyzeClauses` が使う `ScopeState.Run.enter` は空の局所状態から始める。`ScopeRules.argIndex` と `ScopeAccept.Required.ofIndex` が未知の由来を返すと、`ScopeAccept.acceptRange` は非 Top の契約を `unknownSource` で断る。受理の規則と固定署名は変更していない。

受理行では At の成功値を呼び出し側で明示的に `Scope.PathIn` へ拡大し、操作の位置0と `uses File.Read` も Top にした。節でも明示的に Top へ拡大してから保持パスを射影する。狭い節引数から Top への拡大だけでは、拡大の入力側の契約が非 Top なので拒否される。このため、既存の `http_io::http_handler_clause_sees_same_request` と同じく、節へ入る前の明示的な拡大が必要である。非 Top の三つの形は拒否の行として残した。

### 続きで変更したファイル

| ファイル | 変更と理由 | B_WORK からの行数 |
|---|---|---:|
| `crates/benitoite/tests/vm_handlers.rs` | 前回の下書きを、Top で具体化する三つの実行行と非 Top の拒否行へ直した。節の確保と resume の後の確保を挟み、節引数と継続が保持する PathIn の絶対パスを観測する。各行に Lean の根拠を記した。 | +60 / -11 |
| `crates/benitoite/tests/vm_lazy.rs` | `path_bases_in_lazy_is_same_env` を追加した。Lazy の Before の捕捉と Done のキャッシュを GC の後で読み、root・cwd・home・work・tmp と、二つの secrets パターンへの所属と範囲外の拒否を確認する。 | +34 / -0 |
| `crates/benitoite/tests/vm_reference_cells.rs` | `path_in_in_reference_is_same_path` を追加した。非 Top の PathIn を Reference.new・get・set・update に通し、GC の後に本物のファイルを読む。二つのファイルに各自のパスを書き、a → b → a の保持対象を確認する。 | +60 / -0 |
| `crates/benitoite/tests/scoped_calls/at.rs` | `range_value_survives_gc_in_closure` と共通の準備のモジュール宣言を追加した。二つの異なる範囲の値と PathBases を閉包に捕捉し、GC の後で逆順に呼び出す。動的な At が R の内側で成功し、外側で StaticIndex を返すことを確かめる。 | +41 / -0 |
| `crates/benitoite/tests/scoped_calls/retained_support.rs`（新規） | 三試験の検査・脱糖・IR 検査・コード生成・バイトコード検証・Direct/Request 実行を共有する。`HeapConfig.stress = true` と回収件数の確認を共通化し、`cfg!(feature = "gc-stress")` で確保の反復回数を 8 から 2 へ下げる。 | +101 / -0 |
| `r30/r30.20/results.md` | 前回の停止記録の後に、続きの結果を追記した。 | 本節 |

本番コードは 0 行変更、試験は合計 +296 / -11 行である。既存の試験の削除と ignore の追加は無い。`#[cfg(test)]` で後の単位まで置く本番項目、`#[allow(dead_code)]`、誤りの構成子の追加、読者の追随による本番変更は無い。

Reference.get の結果に直接 `Scope.pathInValue` を使う形は、既存の規則では局所由来が無く E0519 となった。範囲パラメータ R の射影用関数も E0519 になったため、射影の受理規則は変えず、添字を保ったまま既存の範囲付き IO へ渡す形にした。入力は一時ファイルの絶対形として最初から作り、起点付きの範囲を絶対形へ置換したものではない。Reference の保存・set・update の前後で同じ狭い添字を保ち、暗黙にも明示的にも Top へ拡大していない。

### 続きの試験の行

ハンドラの一つの試験には次の八行がある。受理の各行は Direct と Request の両方で `/project/data/a` を返し、回収件数が正であることを確認する。拒否行は診断コードの列を一件と照合し、E0519 では `unknownSource` も確認する。

| 行 | 入力・観測 | 期待 |
|---|---|---|
| L1 | 呼び出し側で Top へ明示拡大し、節で Top へ拡大して bind の右辺で射影、resume | 同じ絶対パス |
| L2 | 同じ値を節で二度 Top へ明示拡大し、射影、resume | 同じ絶対パス |
| L3 | Top の節引数から `{root}/data/a` へ狭める | E0519 unknownSource |
| L4 | Top へ明示拡大し、resume の引数の式内で射影 | 同じ絶対パス |
| L5 | `resume(Result.Ok(123))` | E0401 |
| L1 非 Top | 狭い節引数を bind の右辺で射影 | E0519 unknownSource |
| L2 非 Top | 狭い節引数を `{root}/data/**` へ拡大 | E0519 unknownSource |
| L4 非 Top | 狭い節引数を resume の引数内で射影 | E0519 unknownSource |

残る三試験の観測は次のとおりである。全て Direct と Request で実行し、回収件数が正であることを確認する。

| 試験 | 観測する成功と拒否 |
|---|---|
| `path_bases_in_lazy_is_same_env` | 遅延した PathBases とキャッシュ済みの同じ PathBases の双方から、`/project/root-file`・`/project/data/a`・`/fixed-home/b`・`/fixed-work/c`・`/fixed-tmp/d`・secrets の二つの所属対象を得る。secrets の外の `/outside/f` は Error。二度の結果を具体的な期待値と照合する。 |
| `path_in_in_reference_is_same_path` | 狭い PathIn のセルから、GC を挟んだ new/get・set/get・update/get で、a・b・a のファイルに保存したパスそのものを得る。ファイルとプロセス以外の処理系内部は置き換えない。 |
| `range_value_survives_gc_in_closure` | logs の閉包を先に呼び、data の閉包を後に呼ぶと、それぞれ `/project/logs/b`・`/project/data/a`。対象を入れ替えた二行はどちらも `Scope.AtFailure.StaticIndex`。範囲が Top になる誤りや二つの範囲の混同では、この四つの期待が同時には成立しない。 |

RequestIn の節と再開の保持は、変更していない既存の `http_io::http_handler_clause_sees_same_request` が担う。RequestIn の Top の射影・明示拡大、全 ClientRequest 欄の保存、非 Top への拡大の E0519 を既に同じ試験で確かめており、今回の三構成の `scoped_calls` 全件に含めた。重複する試験は足していない。


### 続きの test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   PathIn の保持対象、PathBases の六欄、閉包に捕捉した範囲の値が、節・resume・Lazy の捕捉とキャッシュ・Reference の保存と更新・GC を通っても同じである契約を守る。観測するのは解決済みのパス、実ファイルの内容、At の成功と StaticIndex、診断と終了状態である。ハンドラには非 Top の射影・拡大の unknownSource と、resume の結果型の拒否も置く。RequestIn は既存の同じ境界の試験を三構成で実行する。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   節へ渡す引数や継続の区画の根の取り落とし、Lazy の Before から Done への更新での保持対象の消失、Reference.set/update の保存先の取り違え、閉包での隠れた範囲の値の捕捉漏れ・二つの範囲の混同、PathBases の欄の欠落で失敗する。範囲を Top へ落とす変更は、閉包の二つの StaticIndex が成功に変わることで検出する。secrets を一つのパターンに切り詰める変更や Top にする変更も、二つの所属と範囲外の拒否で検出する。不具合の修正に伴う退行テストではなく、計画の保持経路の受け入れ試験である。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存の Lazy と Reference の実行試験は一般の値と builder が対象であり、PathBases を後で At で読む形や非 Top の PathIn の保持対象までは届かない。既存の閉包の範囲試験はコード生成と範囲の列の受け渡しを観測するが、捕捉した PathBases と実際の At の StaticIndex を GC の後で同時に観測するものではない。新しい三試験の準備は `retained_support.rs` で共有した。節と継続は前回の一つの表に実行行と拒否行をまとめた。RequestIn は同じ境界で既存の試験が守るため追加しない。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。既存の pipeline、IR 検査、コンパイル、バイトコード検証、run_program とヒープの設定を用いる。処理系の段をテストダブルにせず、Reference の保持対象には実ファイルを使う。共通の準備は試験のモジュールにだけ置き、本番の公開範囲と署名は変えていない。

本番の簡素化、既存試験の削除、長い試験の除外は対象外である。追加した四試験は gc-stress でも各一秒未満であり、10 秒を超える長い試験にする必要は無い。確保の反復回数は既定・heap-verify の 8 回から gc-stress の 2 回へ減らすが、成功・拒否と各保持経路は省いていない。

### 続きの初回失敗と修正

初回のハンドラの受理行で、非 Top の節引数を Top へ拡大するだけでは E0519（入力側が unknownSource）になった。取りまとめが指定した「位置0を Top で具体化」に従い、呼び出し側の明示拡大と Top の操作に直した。非 Top の射影・拡大の拒否行は全て残した。Reference の直接射影と R の射影用関数も E0519 だったため、本番を変えず、同じ狭い添字の既存の File.readTextIn で保持対象を観測した。

試験の下書きの `if` の `end if` 漏れ（E0201・E0214）、予約語 `data` の束縛（E0216・E0201）、宣言の後に置いた import（E0219）を直した。共通の準備を二つの入口に分けた際に一方が未使用となって Rust の警告で失敗したため、四引数の一つの入口へまとめた。これらは試験入力と試験の準備の誤りであり、処理系の判定を変更する根拠にはしていない。値の不一致と GC 後の破損は再現していない。

### 続きの共通の指示 9 の grep

```sh
git diff 236f2682797966e5b58b53e8cada670a6d214e88 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は 0 行、grep は終了 1（該当なし）。本番コードの差分自体が無い。試験のモジュールの外の行への理由付けは対象外である。


### 続きの完了条件の実行結果

**四つの完了条件は三構成で全て成功した。** 次の表は各完全名を一件ずつ実行したコマンドと実際の出力の行である。終了状態は全て 0。外側の時間にはコンパイルと Cargo のロック待ちも含むため、試験自身の時間とは異なる。

構成: 既定。

| コマンド | 実際の出力の行 | 外側の時間 |
|---|---|---:|
| `rtk proxy cargo test -p benitoite --test vm_handlers -- --exact at_value_through_handler_clause_is_same` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 8 filtered out; finished in 0.73s` | 2.22秒 |
| `rtk proxy cargo test -p benitoite --test vm_lazy -- --exact path_bases_in_lazy_is_same_env` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.12s` | 0.27秒 |
| `rtk proxy cargo test -p benitoite --test vm_reference_cells -- --exact path_in_in_reference_is_same_path` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.15s` | 1.61秒 |
| `rtk proxy cargo test -p benitoite --test scoped_calls -- --exact range_value_survives_gc_in_closure` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 60 filtered out; finished in 0.13s` | 0.25秒 |

構成: heap-verify。

| コマンド | 実際の出力の行 | 外側の時間 |
|---|---|---:|
| `rtk proxy cargo test -p benitoite --test vm_handlers --no-default-features --features gc-mark-sweep,heap-verify -- --exact at_value_through_handler_clause_is_same` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 8 filtered out; finished in 0.75s` | 26.14秒 |
| `rtk proxy cargo test -p benitoite --test vm_lazy --no-default-features --features gc-mark-sweep,heap-verify -- --exact path_bases_in_lazy_is_same_env` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.16s` | 24.42秒 |
| `rtk proxy cargo test -p benitoite --test vm_reference_cells --no-default-features --features gc-mark-sweep,heap-verify -- --exact path_in_in_reference_is_same_path` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.16s` | 1.63秒 |
| `rtk proxy cargo test -p benitoite --test scoped_calls --no-default-features --features gc-mark-sweep,heap-verify -- --exact range_value_survives_gc_in_closure` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 60 filtered out; finished in 0.18s` | 2.09秒 |

構成: heap-verify + gc-stress。

| コマンド | 実際の出力の行 | 外側の時間 |
|---|---|---:|
| `rtk proxy cargo test -p benitoite --test vm_handlers --no-default-features --features gc-mark-sweep,heap-verify,gc-stress -- --exact at_value_through_handler_clause_is_same` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 8 filtered out; finished in 0.74s` | 45.66秒 |
| `rtk proxy cargo test -p benitoite --test vm_lazy --no-default-features --features gc-mark-sweep,heap-verify,gc-stress -- --exact path_bases_in_lazy_is_same_env` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.16s` | 1.99秒 |
| `rtk proxy cargo test -p benitoite --test vm_reference_cells --no-default-features --features gc-mark-sweep,heap-verify,gc-stress -- --exact path_in_in_reference_is_same_path` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.16s` | 2.23秒 |
| `rtk proxy cargo test -p benitoite --test scoped_calls --no-default-features --features gc-mark-sweep,heap-verify,gc-stress -- --exact range_value_survives_gc_in_closure` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 60 filtered out; finished in 0.17s` | 2.10秒 |

### 続きの局所の検査

ビルド・静的検査の終了状態は全て 0 である。`cargo fmt --all` で追加した行を整形してから、下表の確認を行った。

| コマンド | 実際の出力の行 | 外側の時間 |
|---|---|---:|
| `rtk proxy cargo build -p benitoite --all-targets` | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 13.61s` | 13.69秒 |
| `rtk proxy cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.03s` | 7.14秒 |
| `rtk proxy cargo fmt --all -- --check` | `出力なし（rtk の通知を除く）` | 3.66秒 |

上の検査の後で lib 全件と、単位の途中の検査に指定された四ターゲット全件を実行した。三構成の四ターゲットは、いずれも 9 + 2 + 3 + 61 = 75 件成功、失敗・除外 0 件である。

| 構成・コマンド | 実際の出力の行 | 外側の時間 |
|---|---|---:|
| 既定: `rtk proxy cargo test -p benitoite --test vm_handlers` | `test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 32.81s` | 32.94秒 |
| 既定: `rtk proxy cargo test -p benitoite --test vm_lazy` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.78s` | 1.01秒 |
| 既定: `rtk proxy cargo test -p benitoite --test vm_reference_cells` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.13s` | 12.35秒 |
| 既定: `rtk proxy cargo test -p benitoite --test scoped_calls` | `test result: ok. 61 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.69s` | 6.89秒 |
| heap-verify: `rtk proxy cargo test -p benitoite --test vm_handlers --no-default-features --features gc-mark-sweep,heap-verify` | `test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 60.33s` | 60.51秒 |
| heap-verify: `rtk proxy cargo test -p benitoite --test vm_lazy --no-default-features --features gc-mark-sweep,heap-verify` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.59s` | 0.71秒 |
| heap-verify: `rtk proxy cargo test -p benitoite --test vm_reference_cells --no-default-features --features gc-mark-sweep,heap-verify` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 43.81s` | 43.93秒 |
| heap-verify: `rtk proxy cargo test -p benitoite --test scoped_calls --no-default-features --features gc-mark-sweep,heap-verify` | `test result: ok. 61 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.78s` | 4.94秒 |
| heap-verify + gc-stress: `rtk proxy cargo test -p benitoite --test vm_handlers --no-default-features --features gc-mark-sweep,heap-verify,gc-stress` | `test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.28s` | 9.40秒 |
| heap-verify + gc-stress: `rtk proxy cargo test -p benitoite --test vm_lazy --no-default-features --features gc-mark-sweep,heap-verify,gc-stress` | `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.59s` | 0.72秒 |
| heap-verify + gc-stress: `rtk proxy cargo test -p benitoite --test vm_reference_cells --no-default-features --features gc-mark-sweep,heap-verify,gc-stress` | `test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.85s` | 1.00秒 |
| heap-verify + gc-stress: `rtk proxy cargo test -p benitoite --test scoped_calls --no-default-features --features gc-mark-sweep,heap-verify,gc-stress` | `test result: ok. 61 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.88s` | 5.01秒 |

lib 全件と detail.md 第6節の heap-verify の `vm::` は次のとおりである。

| コマンド | 結果と実際の出力の行 | 外側の時間 |
|---|---|---:|
| `rtk proxy cargo test -p benitoite --lib` | sandbox の既知の失敗（終了101）。`test result: FAILED. 2048 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 103.65s` | 104.97秒 |
| `rtk proxy cargo test -p benitoite --lib --no-default-features --features gc-mark-sweep,heap-verify vm::` | 成功（終了0）。`test result: ok. 166 passed; 0 failed; 6 ignored; 0 measured; 1922 filtered out; finished in 13.99s` | 62.43秒 |

lib の失敗は下の六件だけであり、全て `Operation not permitted`（os error 1、ソケット操作）である。依頼に列挙された sandbox の既知の失敗として扱い、保持値の試験の失敗とは分ける。

```text
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
```

lib 全件に含まれる `pipeline::tests::stages_fit_the_measured_stack_*` は、通常対象の五件が成功、既存の長い五件は既定どおり ignored である。今回は本番と再帰の関数を変えておらず、長い五件の直接実行は未実施である。実際の出力:

```text
test pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences ... ignored, long: wide expressions require repeated type and liveness traversal
test pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks ... ignored, long: nested Lazy types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_records ... ignored, long: nested record types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_through_nested_lists ... ignored, long: nested list types and pattern coverage are expensive
test pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns ... ignored, long: nested pattern coverage is expensive
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
```

既存の RequestIn の保持の試験も、四ターゲット全件の実行で三構成とも成功した。各構成の出力に次の行がある。

```text
test http_io::http_handler_clause_sees_same_request ... ok
```

20 分を超えたコマンドは無い。最長のコマンドは lib 全件の 104.97 秒であり、追加した各試験そのものの実行時間は三構成とも一秒未満だった。`git diff --check` は終了0、出力なし。

### 続きの計画からのずれと申し送り

取りまとめが明示した修正に従って、前回の L1・L2・L4 の受理行を Top で具体化し、元の非 Top の形を E0519 の拒否行に残した。これは今回の依頼で了承された計画の訂正である。runtime-cases の当初の受理の期待と今回の期待の相違は、上の「続きの受理条件」に記録した。units.md の四つの完全名と三構成の実行条件は満たした。

Reference の観測は、局所由来を仮定する射影を追加せず、非 Top の保持対象を実ファイルの IO で観測する形にした。試験用の共通の準備の新規ファイルは、許可された `tests/scoped_calls/` の内側である。本番コード、型検査の受理の規則、固定署名、ヒープの不変条件、VM の呼び出し規約は変更していない。

`check.sh --level work` とコミット・取り込みは依頼に従って取りまとめが行う。sandbox の外での lib の Http 六件の成功確認も取りまとめへ引き継ぐ。golden の network/、改造全体の change、公開候補の release、全件の特殊構成は今回の担当範囲では未実施である。`check-heap.sh` と doc_default は detail.md 第6節で対象外であり実行していない。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。本番のコードは変わっていない。節の引数の非 Top の射影・拡大は E0519 の拒否の行として残り、受理の行は Top へ明示に拡大してから観察する形である（Lean の実入口と同じ判定）。sandbox の外で `scripts/check.sh --level work --base 209d9737128a5471f2be1f723c8cd392c433e8d6 --test vm_handlers --test vm_lazy --test vm_reference_cells --test scoped_calls`（lib の全件・四つの統合テスト・clippy・fmt ほか）を走らせ、終了 0、外側 160 秒だった。
