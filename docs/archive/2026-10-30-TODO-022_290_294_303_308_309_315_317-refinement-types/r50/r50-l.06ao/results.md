# R50-L.06ao の再開結果

ブランチは `m014/r50-l.06ao`、基準 B_WORK は `1d2876daeed73a4d0b19918bd5c441f5a7870095` である。基準の件名は `R50-L.06ac: replace the main statements with the configuration statements and compose the normative text` であり、再開時の作業木に変更はなかった。ブランチの reflog には、この基準から作成した記録一件があった。本記録を新規に加えた。

## 資源記録と比較器の接続

基準に `ResourceTraceCheck`、`checkResourceTrace_sound`、`resource-trace-v1` の書き手と読者はない。基準の `formal/`・`crates/`・`scripts/` を三つの名前で `git grep` した結果は0行、終了1だった。再設計は正規鍵、呼出し種別、連番、発行順で正規化した ID、資源表の前後差分、値または停止、公開事象と対象、実際の解放開始の有無を要求している。Rust と Lean が共有する値と停止の表現、資源表の差分の形式と開始表の扱い、比較器の入口と報告の形式は記載されていない。C13〜C18 にも資源記録の接続は定められていない。前任の実装を引き継げる基準や、記録の具体的な形式を決めた資料があれば、その所在が必要である。[再設計](../r50-l.06/redesign.md#rust-の比較と証明の波及)・[R50 の完全署名と交換の形式](../signatures.md#4-全比較の台本と後段への形)

健全性の言明には、どの状態付き応答表への所属を結論とするかを定める必要がある。`Builtins.StatefulResponseContract` の `resource_valid`・`io_valid`・`release_valid` は、渡された応答表に所属する応答について、資源の関係・資源表の保存などを示す。各 `*_exists` は、整形式の始点などを仮定して少なくとも一つの応答を与える。例えば発行済みの解放済み Reader への明示 close では、`ResourceFunction.Response` は表を保つ `Result.Ok(())` と停止の双方を許す。契約の `resource_exists` はそのどちらかを応答表に持てば満たせるので、記録された特定の応答が任意の応答表に所属するとは導けない。標準の `completeResponses` も、四資源の応答には渡された表を参照する。核の `ConfigStep` を作る際に必要なのは、その段が読む応答表への所属である。記録から検査する具体的な応答表を固定するか、対象の表に記録で検査できる応答をすべて含むという条件を置くかを、署名で確定する必要がある。[応答の契約](../../../../../formal/Benitoite/Release/Refinement/BuiltinResponse.lean#L309)・[完成表の応答](../../../../../formal/Benitoite/Release/Refinement/StandardModelComposedRows.lean#L366)・[構成の実行規則](../../../../../formal/Benitoite/Release/Refinement/Semantics.lean)

比較器の負例には停止理由の対照が要る。たとえば `ResourceIO.Response` の `respond` の停止枝は、表を保つことと `Outcome.err` であることを要求する。Rust の二重応答と解放後の使用は異なる種類の停止なので、資源の関係への所属に加え、独立に定めた停止理由との一致を検査する必要がある。[資源 IO の応答](../../../../../formal/Benitoite/Release/Refinement/BuiltinResponse.lean#L189)・[Rust の応答](../../../../../crates/benitoite/src/runtime/io/http.rs#L717)

署名と共有形式の確定が必要なため、依頼の停止条件に従い接続の実装を保留した。編集の範囲の追加はない。試験の追加・変更は0件である。

## 再利用できる既存の検査

| 対象 | 既存の根拠と比較器に残る条件 |
|---|---|
| File Reader | 既存の Rust 試験は、閉じた Reader の明示 close の再呼出しと、その後の読取りの停止を検査する。記録では初回と再呼出しの解放開始の有無を区別し、明示 close の事象はそれぞれ一件とする。明示 close 後の `with` の自動解放は無事象で、表を保つ |
| File Writer | `failed_writer_keeps_error_for_later_writes_and_close` は先行書込みの失敗を後続の書込みと close で返すことを、`with_flushes_writer_on_return_and_division_by_zero_in_both_io_modes` は正常復帰・停止の双方で解放時にバッファが書き出されることを確かめる。記録では先行失敗の保持と解放の成否、解放前後の開閉状態を照合する |
| HTTP | `exchange_respond_twice_and_releasing_checks_precede_socket_access` は `ResponseSentTwice` と Exchange の `ReleasedResourceUsed` を区別する。 `close_failures_and_exchange_implicit_release_follow_vm_scopes` は明示 close で受け取った失敗を自動解放で再報告しないこと、Exchange の自動解放の失敗を捨てることを確かめる。記録では要求と応答済みの状態を引き継ぎ、停止理由を照合する |
| 公開の観測 | `ConfigStep.close_call_event` と `ConfigStep.release_event_source` が明示 close の一件を扱う。 `Builtins.AutomaticRelease.of_closed` は資源の種別の正規名との一致を前提に、既解放の自動解放で表を保持し無事象になることを示す。従前の抽象資源 `File.Handle` をこの場合に含めない。解放事象には対象の観測がない |

[File の試験](../../../../../crates/benitoite/src/builtins/funcs/file/tests.rs)・[Writer の試験](../../../../../crates/benitoite/src/builtins/funcs/file/resource_tests.rs)・[HTTP の応答試験](../../../../../crates/benitoite/src/runtime/io/http/tests.rs#L1171)・[HTTP の解放試験](../../../../../crates/benitoite/src/builtins/funcs/http_server/tests.rs#L284)・[Lean の観測](../r50-l.06z/results.md#局所例と-a-l-の再現)・[公開事象の規範](../../../../design/01-spec/01-12-core-calculus.md#解放の枠と実行時エラーの継続with)

## 完了条件と局所検査

Rust の既存試験は共有の `CARGO_TARGET_DIR` を指定して実行した。以下の `R50_CARGO_TARGET_DIR` と `R50_LOCK_DIR`、`R50_LOCKED_LAKE` には依頼で指定されたパスを入れる。

```sh
cargo_r50() {
  CARGO_TARGET_DIR="$R50_CARGO_TARGET_DIR" /usr/bin/timeout 1190s rtk cargo "$@"
}
lake_r50() {
  LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 "$@"
}
```

| 対象 | コマンドと結果 |
|---|---|
| File の開閉・先行失敗と flush | `cargo_r50 test --offline -p benitoite --lib builtins::funcs::file::` は終了0、`31 passed, 2139 filtered out` |
| HTTP の要求取得と明示・自動解放 | `cargo_r50 test --offline -p benitoite --lib builtins::funcs::http_server::tests` は終了0、`7 passed, 2163 filtered out` |
| HTTP の二重応答と解放後の停止 | `cargo_r50 test --offline -p benitoite --lib runtime::io::http::tests::exchange_respond_twice_and_releasing_checks_precede_socket_access -- --exact` は終了0、`1 passed, 2169 filtered out` |
| 既定の Lean ビルド | `lake_r50 build` を起動した。メモリ上限 `-M 12288` は `lakefile.toml` が指定する。共有ロックの待機が約20分に達したため、この起動だけを割り込んで停止した。終了130、Lean の出力0行。停止直前もロックは別の作業木が使用しており、この作業木の `formal/.lake` は生成されていなかった。ビルドの成否と `sorry` の照合は未確認 |
| 公開の観測の Lean の既存例と公理監査 | 未実施。L.06z の局所例を抽出したが、既定ビルドのロック待ちで停止した。`lake_r50 env lean -M 12288 <tmp>/R50L06zChecks.lean` は起動していない |
| `resource-trace-v1` の正負例、`checkResourceTrace_sound` の公理と同じ応答からの核の一段 | 未実施。書き手・読者・定理の定義がない |
| 作業末の work、sandbox 外の試験、群 E の F-LOCAL、群 F の F-CONN、独立レビュー | 未実施。取りまとめと後続の単位に割り当てられている。Rust のファイルを変えていないため、clippy と統合試験の全件は未実施 |

`git diff --check 1d2876daeed73a4d0b19918bd5c441f5a7870095` は終了0、出力なし。Rust の追加行を調べる下記のコマンドは終了1、該当0行である。

```sh
git diff 1d2876daeed73a4d0b19918bd5c441f5a7870095 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## 申し送り

前任の差分が入った基準、または資源記録の共有形式と健全性定理が対象とする応答表の指定が必要である。群 C の局所検査には、連番・ID・前後差分の不一致、明示 close と自動解放の取り違え、HTTP の停止理由の入れ替えを拒否する対照が必要である。この局所の少数束と比較報告は、同じ版で群 E の F-LOCAL と群 F の F-CONN へ渡す。[検査の割り当て](../checks.md#2-f-local群-e全比較より前)

## 続き

再開の基準は `7da9d4fd9c9cc1286d0c46f2e63ce852ea35a491` である。資源記録の形式を確定し、Rust の書き出し、Lean の読取りと検査、群 C の局所で正負を照合する台本を追加した。

| ファイル | 変更 |
|---|---|
| [Rust の書き出し](../../../../../crates/benitoite/src/runtime/io/resource_trace_test.rs)、[試験構成での登録](../../../../../crates/benitoite/src/runtime/io/mod.rs) | 実行ごとに発行順の ID を割り当てる。試験が渡した値・停止、前後の状態、解放開始から比較用の JSON を書き出す |
| [File の試験](../../../../../crates/benitoite/src/builtins/funcs/file/resource_tests.rs) | Reader の発行、明示 close 二回、`with` の枠の除去を採る。Writer の先行失敗の継承、flush の成功と失敗を採る |
| [HTTP の試験](../../../../../crates/benitoite/src/runtime/io/http/tests.rs) | 登録の失敗を返す最初の応答、二重応答、自動解放、解放後の使用を一つの記録に採る |
| [Lean の検査](../../../../../formal/Benitoite/Exchange/ResourceTraceCheck.lean)、[既定の集約モジュール](../../../../../formal/Benitoite.lean) | `ResourceTraceCheck` を既定ビルドに組み込む。検査した資源応答を結ぶ `checkResourceTrace_sound` と、同じ応答を `ConfigStep` に渡す定理を加える |
| [Lean の読者](../../../../../formal/tests/resource_trace.lean)、[局所比較](../../../../../formal/tests/test_resource_trace.py)、[少数束](../../../../../formal/tests/resource_trace_v1/) | 書き出した三例を読み、記録を一箇所ずつ破損させた例を、形式の誤りまたは該当行の不一致として拒否する |

編集範囲に [区間の交換](../../../../../formal/Benitoite/Interval/Exchange.lean) と [JSON の読取り](../../../../../formal/Benitoite/Interval/UniqueJson.lean) を加えた。資源の読者が重複欄を拒否する既存の読取りを使えるように、`Benitoite.Interval.Exchange.UniqueJson` の定義を同じ完全名で移した。移した本体の一致と、既存の読者では import だけを足したことを基準からの切出しで確かめた。

書き手は試験構成でだけコンパイルする。Reader の明示 close は組込み本体を呼び、枠の除去は VM の `unwind_release` を通す。Writer は実物のファイルを使う。書込み失敗後の close と、先行失敗のない Writer の flush 失敗を別の資源で採る。HTTP では、登録失敗を外部からの応答として用意し、応答済み・解放済みの判定は処理系自身に行わせる。公開事象は、記録した実呼出しの種別・結果と実際の解放開始から構成する。Runner はネットワークの待ちや VM 全体の実行を模倣しない。

### 形式の確定

JSON 一文書は一つの試験の記録である。次の表は項目の論理順である。JSON オブジェクトの項目順には依存しない。必須欄の欠落、余分な欄と重複欄を拒否する。

| 場所・欄 | 形と意味 |
|---|---|
| 文書 `version` | 固定文字列 `resource-trace-v1` |
| 文書 `case` | 空でない試験名 |
| 文書 `initial` | 開始前に発行済みの行の配列。0 からの配列位置が正規 ID |
| 文書 `rows` | 呼出しの順に並ぶ空でない配列 |
| 行 `seq` | 0 からの連番 |
| 行 `key` | `ResourceOperation.lookup` が読む正規鍵。自動解放には `with.release` を使い、資源の種別も照合する |
| 行 `kind` | `io`、`close`、`automatic` のいずれか |
| 行 `id` | 発行順で正規化した資源 ID。初期表を含め、次の新規発行には未使用の次の番号を要求する |
| 行 `argument` | File.openReader の相対名、File.write の文字列、Http.respond の本文。Http.respond の試験では状態符号200と空のヘッダを使う。明示・自動解放では空文字列 |
| 行 `before`、`after` | その ID の前後の行。未発行は `null`。ほかの ID は前の表からそのまま引き継ぐ |
| 状態 `kind`、`closed` | `reader`、`writer`、`exchange` の区別と開閉の真偽値 |
| 状態 `failure`、`path` | Writer の先行失敗の理由、試験の作業ディレクトリからの相対名。先行失敗がないときと Writer 以外の `failure` は `null`。Writer 以外の `path` は `null` |
| 状態 `request`、`responded` | Exchange の保持する要求 `{method,path}` と応答済みの真偽値。試験の要求は空の query・headers・body を持つ。Exchange 以外は `null` と `false` |
| 行 `result` | `{tag,detail}`。`ok` は `null`、`issued` は発行した ID、`ioError`・`networkError` は理由の文字列、`stop` は `responseSentTwice` または `releasedExchangeUsed` |
| 行 `event` | `io`、`release`、`none`。IO の鍵・引数・結果、解放の資源と成否は同じ行から得る。明示 close は既解放でも一件。自動解放は実際に開始した場合に一件 |
| 行 `targets` | File の観測対象は作業ディレクトリからの相対名一件。HTTP と解放は空列 |
| 行 `releaseStarted` | この呼出しで実際に解放を開始したかを表す真偽値 |

たとえば Reader の初回 close では `event=release`、`releaseStarted=true`、二度目では `event=release`、`releaseStarted=false`、直後の自動解放では `event=none`、`releaseStarted=false` となる。閉じた Writer と Exchange の行には、閉じる前に観測した先行失敗または要求と応答済み状態を保持する。Lean の資源表は解放済みの行も記録するためである。

検査の範囲は少数束に合わせる。対応する File の呼出しは `File.openReader`、`File.write`、`File.closeReader`、`File.closeWriter`。Writer の書込みと close は、開いている Writer に適用する。HTTP は `Http.respond`、自動解放は Reader と Exchange を扱う。Listener、並行操作、従前の抽象資源の呼出しはこの読者で拒否する。IO の理由の文字列を核の値に写す際は、`IOError` と `NetworkError` を資源に対応する不透明値で表す。先行書込みの失敗と後続の書込み・close の理由の文字列は、記録上で直接照合する。

`checkResourceTrace_sound` の応答表は、`StatefulResponseContract` が資源の欄に要求する `ResourceIO.Response`、`ResourceFunction.Response`、`Builtins.AutomaticRelease` を使って定めた。この表の下で、整形式の始点と検査成功から、各行の応答が所属し終点を共有する列を得る。任意の抽象応答表の所属を導くには、該当する応答をその表が含むことが別に要る。明示 close、自動解放、HTTP の停止は、この応答から `ConfigStep` を得る定理を置いた。停止の後の行を含む列では、別に起動した呼出しに同じ資源表を渡す。

### 群 E/F への受け渡し

版と三例の置き場は [resource_trace_v1](../../../../../formal/tests/resource_trace_v1/) とする。F-LOCAL と F-CONN では、この三例と Lean の読者の報告を関係状態の成果物に含める。候補から採り直す場合は、`BENITOITE_RESOURCE_TRACE_DIR` に空の一時ディレクトリを指定して下記の局所試験を実行し、同じ三つのファイル名を同じ読者に渡す。Reader・Writer・HTTP の順で4件・7件・4件、計15件を要求する。負例の期待は台本に固定した。書き出し先は Cargo の共有の生成物置き場と分ける。

### 試験の作成時の関門

| 試験 | 観察可能な境界 | 検出する退行 | 既存の試験が捕まえない理由 | 試験専用の差し込み口 |
|---|---|---|---|---|
| `resource_trace_file_reader` | 発行した Reader の同一性、二度の明示 close、実際の解放開始、枠を除いた後の状態 | 発行値の ID を取り違える、既解放の自動解放を一件と数える | 従前の File と VM の試験は結果と解放の動作を確かめるが、比較用の一件ずつの記録を作らない | 本番への差し込み口は不要。存在する組込み本体と VM の解放入口を使う |
| `resource_trace_file_writer` | 先行書込みの理由の保持、flush の成功・失敗、前後状態と呼出しの所属 | 後続の失敗理由や解放開始を取り違える、別の Writer の前後状態を混ぜる | 従前の試験はファイルと呼出しの結果を検査する。応答の前後を正規 ID でそろえた記録はない | 本番への差し込み口は不要。既存の試験の呼出しと実物のファイルを使う |
| `exchange_respond_twice_and_releasing_checks_precede_socket_access` | 応答失敗、二重応答、自動解放、解放後の使用を含む同じ Exchange の列 | 二つの停止を取り違える、応答済み・要求を取り落とす、閉じた状態が後続の始点にならない | 従前はテストの初期状態を応答済みに設定し、二種類の停止を個別に確かめていた | 本番への差し込み口は不要。既存の登録失敗の欄と実際の解放入口を使う |
| `test_resource_trace.py` | Rust の書き出しを読む Lean の入口 | 必須欄・件数・連番・前後差分・理由・観測の不一致を受理する | 既存の比較器は資源記録を読まない | 本番への差し込み口は不要。実際の読者へ正例と一箇所ずつ変更した記録を渡す |

### 続きの局所検査

Rust は `R50_CARGO_TARGET_DIR` に依頼の共有先を入れ、`R50_TRACE_TMP` に空の一時ディレクトリを指定した。下記の二コマンドを実行した。

```sh
CARGO_TARGET_DIR="$R50_CARGO_TARGET_DIR" BENITOITE_RESOURCE_TRACE_DIR="$R50_TRACE_TMP" \
  /usr/bin/timeout 1190s rtk proxy cargo test --offline -p benitoite --lib -- \
  builtins::funcs::file:: builtins::funcs::http_server::tests \
  exchange_respond_twice_and_releasing_checks_precede_socket_access
CARGO_TARGET_DIR="$R50_CARGO_TARGET_DIR" /usr/bin/timeout 1190s rtk proxy \
  cargo clippy --offline -p benitoite --all-targets -- -D warnings
```

| 検査 | 結果 |
|---|---|
| File と HTTP の呼出し・解放、および記録の書き出し | 終了0。 `41 passed; 0 failed; 0 ignored; 0 measured; 2131 filtered out`。三例の計15行を書き出した |
| clippy | 終了0。 `Finished dev profile`。全ターゲットを検査した |
| Rust の統合試験 | 変更した統合試験は0件 |
| 既定の Lean ビルド | 最後の `lake_r50 build` は終了0。 `Build completed successfully (2630 jobs).`。集約モジュールと既定の実行ファイル7件を確認し、`sorry` の警告と `sorryAx` はともに0件 |
| 比較器と JSON 読者の局所ビルド | `lake_r50 build Benitoite.Exchange.ResourceTraceCheck Benitoite.Interval.UniqueJson` は終了0。 `Built Benitoite.Exchange.ResourceTraceCheck (808ms)`、`Build completed successfully (165 jobs).` |
| 正負例 | 終了0。 `3 traces, 15 rows accepted; 23 mutations rejected`。内訳は形式の拒否3件、該当行の不一致または空の記録の拒否20件 |
| 公理監査 | 終了0。下記の9件。 `sorryAx` と許可外の公理は各0件 |
| 作業末の work、群 E の F-LOCAL、群 F の F-CONN、独立レビュー | 未実施。取りまとめと後続の単位に割り当てられている |

少数束の三例は、次のファイルを `formal/tests/resource_trace_v1/` に保存した。採取した一時ファイルとのバイト単位の一致を確認した。

| ファイル | 行 | バイト | SHA-256 |
|---|---:|---:|---|
| `file-reader.json` | 4 | 1445 | `5f6f4c75bc13651542c84a246c249ff1e148f891484c2c0d108c3b3d4195810d` |
| `file-writer.json` | 7 | 23279 | `89af7554b867753550e5149f92fac95f81cec1ff29aac100d0b28f54155eb659` |
| `http-exchange.json` | 4 | 1933 | `d5bdc4a868e411fd43c0e3b66344343a6496b35b47b982482f780768d7cc60e6` |

比較の台本は `--report` を指定すると、各記録のファイル名、SHA-256、実際の判定と理由、受理した行数を保存する。絶対パスは報告に含めない。正例だけを再確認するときは、Lean の読者に三例のパスを直接渡す。局所の正負例は次のコマンドで一緒に検査する。

```sh
python3 -B formal/tests/test_resource_trace.py \
  --traces formal/tests/resource_trace_v1 --report "$R50_TRACE_REPORT" -- \
  env LAKE_LOCK_DIR="$R50_LOCK_DIR" "$R50_LOCKED_LAKE" codex-r50 \
  env lean -M 12288 --run tests/resource_trace.lean
```

Rust の追加行を、依頼の式 `^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)` で照合した。基準からの `git diff -- crates/benitoite/src` に31行、新規の試験用モジュールを `git diff --no-index /dev/null` で照合した差分に2行があった。すべて試験の入力準備、結果の取り出し、書き出しに属する。

<details>
<summary>Rust の追加行の照合結果</summary>

```diff
+    std::fs::write(dir.0.join("trace.txt"), "line\n").unwrap();
+        let path = ctx.alloc_str("trace.txt", "test").unwrap();
+        .unwrap();
+        let id = payload(ctx, opened, tags::RESULT_OK).as_resource().unwrap();
+                    .unwrap(),
+            .unwrap() else {
+        .unwrap();
+            &mut resources.entries.get_mut(&id).unwrap().content
+        let writer = handle.as_any_mut().downcast_mut::<FileWriter>().unwrap();
+    std::fs::write(dir.0.join("readonly"), "original").unwrap();
+        let path = ctx.alloc_str("output", "test").unwrap();
+        .unwrap();
+        let good = payload(ctx, opened, tags::RESULT_OK).as_resource().unwrap();
+            let data = ctx.alloc_str(text, "test").unwrap();
+            .unwrap();
+                    json!(ctx.str(ctx.field(error, 0).unwrap()).unwrap()),
+        assert_eq!(std::fs::read(dir.0.join("output")).unwrap(), b"");
+                    json!(ctx.str(ctx.field(error, 0).unwrap()).unwrap()),
+            *after.get_mut("failure").unwrap() = before.get("failure").unwrap().clone();
+    assert_eq!(std::fs::read(dir.0.join("readonly")).unwrap(), b"original");
+    assert_eq!(std::fs::read(dir.0.join("output")).unwrap(), b"buffered");
+            (&request, closed_phase.unwrap())
+                .unwrap()
+                .unwrap()
+                .unwrap();
+    let response = || response_bytes(200, &[], body.as_bytes(), ResponseFraming::Other).unwrap();
+    let Some(Err(failure)) = respond(&mut run.resources, id, owner, response()).unwrap() else {
+        .unwrap()
+            unwind_release(ctx, &mut run, owner, id, at, UnwindCause::Return, &mut log).unwrap(),
+        let (resource, _, handle) = run.resources.take_release_job().unwrap();
+            unwind_release(ctx, &mut run, owner, id, at, UnwindCause::Return, &mut log).unwrap(),
+        let id = self.ids.iter().position(|&id| id == call.id).unwrap();
+            std::fs::write(directory.join(format!("{name}.json")), trace.to_string()).unwrap();
```

</details>

### 局所ビルドと比較の再試行

初回の既定ビルドは共有ロックを約37分待った。比較器の証明で型の誤り5件が出た。比較器の失敗後も既存のモジュールのビルドは進んだが、比較器を再検査するため、実行14分弱でこの起動を中断した（終了130、最後の完了行は `[2081/2628] Built Benitoite.Exchange.CanonicalNames:c.o`）。終了した起動の PID の不在を確かめ、その起動のロックだけを取り除いた。

最初の局所ビルドは共有ロックの待ち3650秒、実行1秒、終了1であった。二つ残った型の誤りは、ともに `checkResourceTrace_sound` が `Except.map` の結果を場合分けする箇所で出た。写像を簡約するときに、場合分けで得た等式も使うように直した。再実行は共有ロックの待ち10秒、実行1秒、終了0だった。

正負例と公理監査は `lake_r50 env /bin/bash <tmp>/local.sh <tmp>` を使い、同じロック内で実行した。台本の実体は次のとおりである。

```sh
set -euo pipefail
scratch=$1
python3 -B tests/test_resource_trace.py --traces tests/resource_trace_v1 \
  --report "$scratch/resource-trace-report.json" -- lean -M 12288 --run tests/resource_trace.lean
lean -M 12288 "$scratch/Axioms.lean"
```

最初の実行では Python 3.9.6 が `zip` の `strict` を受け付けなかった（待ち125秒、実行1秒、終了1）。比較の前に全報告の件数が一致することを検査しているので、その指定を取り除いた。再実行は待ち0秒、実行1秒未満、終了0だった。
報告は 6514 バイト、SHA-256 は `e5527d5d57ce519599c6ffb5acaa53ee091b646b7581609147927b366b29a315` である。

### A-L の出力

```text
'Benitoite.Release.Refinement.ResourceTraceCheck.responses' depends on axioms: [propext]
'Benitoite.Release.Refinement.ResourceTraceCheck.RowResponse' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceTraceCheck.Chain' does not depend on any axioms
'Benitoite.Release.Refinement.ResourceTraceCheck.checkResourceTrace' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ResourceTraceCheck.checkResourceTrace_sound' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ResourceTraceCheck.RowResponse.closeConfigStep' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ResourceTraceCheck.RowResponse.automaticConfigStep' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ResourceTraceCheck.RowResponse.ioStopConfigStep' depends on axioms: [propext,
 Classical.choice,
 Quot.sound]
'Benitoite.Release.Refinement.ResourceTraceCheck.decodeInput' depends on axioms: [propext, Classical.choice, Quot.sound]
```

### 増分の既定ビルド

局所比較の後の `lake_r50 build` は実行時間が約20分に達したため、終了130で中断した。最後の完了行は `[2625/2630] Built Benitoite.Release.Refinement.Surface.PredicateMainExamples (30s)` で、中断までの Lean のエラーは0件だった。終了した起動の PID の不在を確かめ、その起動のロックだけを取り除いた。

最後の `lake_r50 build` は増分で終了0。出力は `[2629/2630] Built Benitoite (2.6s)`、`Build completed successfully (2630 jobs).`、`[lake-locked] wait=0s run=354s rc=0` であった。既定の実行ファイル7件は `builtinCheck`、`coverageDiff`、`coverageProgramDiff`、`desugarDiff`、`intervalDiff`、`surfaceCheck`、`surfaceCheckAll` である。最後の既定ビルド・局所ビルド・局所比較のログと `formal/.lake/build` の `*.trace` を `declaration uses .sorry.|sorryAx` で照合し、両コマンドとも終了1、該当0行であった。ビルドログの大きさは 384186 バイト、SHA-256 は `1501dbf092fd67ca9762012ebc78e56d18e23f792fdce4b3285190184bbf1a5d` である。

`rustfmt --check` と基準からの `git diff --check` はともに終了0であった。
