# K10.11 実装メソッドの上限選択と報告

2026-11-28。開始時の `m014/k10.11` の HEAD は `ea4f3ce61b9602063832aadad1620d013e52f5e5` であり、K10.10 を取り込んだ `m014/k10-int` の先頭と一致した。依頼に記載された `a94fa21d50d0a9122db3add6d8450e68fa1fa709` はその祖先である。[検査の割り当て](../checks.md#局所作業末群末)の直前の取り込みを基準とし、ブランチとコミットは変更していない。

実装メソッドの `@proofSteps` を、その本体の型検査と報告に接続した。S13 の公開署名、固定の前処理予算、公開 JSON の欄と版は変えていない。

## S13 との対応

| ファイルまたは観測 | 変更と確認 |
|---|---|
| [`typeck/decls.rs`](../../../../../crates/benitoite/src/typeck/decls.rs) | `Item::Impl` は実装全体の束縛を引く前に分け、`method.decl.id` の `BindingId` で本体検査前に登録する。トップレベルの関数と同じ処理で `ProofSteps { value, span }` に整数の値とリテラル全体の位置を入れる。 |
| 上限選択と保存 | `resolve_limits`、`Body::for_definition`、`function_limit` と K10.01 の選択済み上限の保存をそのまま使う。入口は属性、CLI、入口設定、既定の順で、依存は属性、依存自身の設定、CLI、既定の順である。入口設定を依存に渡さない。 |
| 検査報告と実行前の確認 | `summarize_with_aliases` は属性表を束縛ごとに列挙するため、集計や描画を変えずに報告へ行が加わる。実装名を付けず、同名行は元ソースの宣言名の位置で区別する。依存行の `package` と `alias`、既存の出どころ 5 種類、版 1 の形と文書例の版 2 の省略は維持した。 |
| [`typeck/context.rs`](../../../../../crates/benitoite/src/typeck/context.rs)、[`typeck/text.rs`](../../../../../crates/benitoite/src/typeck/text.rs)、[`diag/codes.rs`](../../../../../crates/benitoite/src/diag/codes.rs) | 型検査が E0475 を出すとき、実装メソッドを属性で上限を変更できる本体に含める。明示指定を使った場合の副位置は整数リテラルである。定数などには新しい `no_attribute` の注記を出し、修正案を付けない。E0475 と E0802 の解説を更新した。E0481 の文言と分岐は変更していない。 |
| [生成した診断参照](../../../../../crates/benitoite/skill/references/diagnostics.md) | 診断表から再生成した。文法と手書きの参照は D10 の担当である。 |

### 実 CLI の対照

二つの依存は同じパッケージ名 `Kit` を持つ。入口のファイルには `Measure[Unit]` と `Measure[String]` を置き、両方の実装メソッド名を `measure` とした。表は実際の葉の `limit` と出どころを示す。

| 条件 | 入口の Unit / String | 依存 Fixed の Unit / String | 依存 Free の Unit / String |
|---|---|---|---|
| CLI と入口設定、String の属性あり | 9,000 属性 / 12,000 属性 | 10,000 属性 / 23,000 依存設定 | ともに 31,000 CLI |
| 同じ設定で String の属性だけを除去 | 9,000 属性 / 31,000 CLI | 同上 | 同上 |
| 入口設定あり、CLI なし | 9,000 属性 / 17,000 入口設定 | 同上 | ともに 100,000 既定 |
| 入口設定なし、CLI なし | 9,000 属性 / 100,000 既定 | 同上 | ともに 100,000 既定 |

`check --report=json` の既存の問い合わせ明細を使い、各本体の戻り式と、属性を持たない呼び出し側の引数で上限を照合した。`proofSteps.functions[]` は `location.file` と開始・終了のバイト位置で照合し、String の属性を除いたときはその行だけがなくなることを確かめた。`test --check --report=json` の対象と `run --preflight=json` では通常の `proofSteps` 全体を、`run --preflight=text` では同じ `functions` の行を照合した。入口どうしの照合でも `functions` は位置を鍵とし、出力順を条件にしない。

## 診断と証拠の差

| 入力 | 終了・符号・位置 | 注記・修正案 |
|---|---|---|
| `refinement-e0475-steps-exhausted-method` | 終了 2、E0475、8 行 12〜13 列、バイト 702〜703。不変。 | `no_attribute` を除き、`raise_limit` を追加した。 |
| `refinement-e0475-steps-exhausted-constant`（新規、`--proof-steps=1`） | 終了 2、E0475、2 行 38〜39 列、バイト 134〜135。 | `` this declaration cannot set its own limit with `@proofSteps` `` の注記があり、`raise_limit` と副位置がない。 |
| 実 CLI の明示指定 `@proofSteps(1u64)` | 終了 2、E0475、主位置は戻り式 `x + 1`、副位置は `1u64`。 | `raise_limit` がある。 |
| 既存の `refinement-e0481-coefficient-representation` | 終了 2、属性あり・なしで E0481。位置と期待は不変。 | 両方とも上限変更の修正案と属性の副位置がない。 |

旧メソッド入力は冒頭のコメント 2 行だけを書き換え、各行の UTF-8 バイト数（改行を含め 115、94 バイト）と以降の全バイトを保った。次の表のファイルは `crates/benitoite/testdata/types/` にある。J-R60-11 様式で証拠の大きさと SHA-256 を示す。旧版は開始時のコミットから、変更後は作業木から読み、表の値と照合した。

| ファイル | 旧バイト数 / SHA-256 | 新バイト数 / SHA-256 |
|---|---|---|
| `refinement-e0475-steps-exhausted-method.bnt` | 775 / `add4c3d36c50fc24985b157e81bac15c1e30a261634a0d115df8d12ff85a2e0f` | 775 / `7db47283cea813cded0e9c773f08404b097d75fff18bec6e022052215c838469` |
| `refinement-e0475-steps-exhausted-method.diag.json` | 827 / `16f37b6e3acc11fbbcfa953c2a9df61b7e2603392156fd1f667b7861d9c323e4` | 783 / `7a06bb52398af5b83481f3deae4f7b85d340442be5bdeafd74a9a67489deaf37` |
| `refinement-e0475-steps-exhausted-method.exit` | 2 / `53c234e5e8472b6ac51c1ae1cab3fe06fad053beb8ebfd8977b010655bfdd3c3` | 2 / `53c234e5e8472b6ac51c1ae1cab3fe06fad053beb8ebfd8977b010655bfdd3c3` |
| `refinement-e0475-steps-exhausted-method.mode` | 6 / `b78232388282c6420137ababfeb08b77a605007fe7650cfce4e36bb6afa013fb` | 6 / `b78232388282c6420137ababfeb08b77a605007fe7650cfce4e36bb6afa013fb` |
| `refinement-e0475-steps-exhausted-constant.bnt` | なし | 179 / `49eccec50f77ee50839f7452fdf8eaad88ba98ec236886b4e4a2e07bb4145e25` |
| `refinement-e0475-steps-exhausted-constant.diag.json` | なし | 780 / `ee18c50007f980b2e79ff674c8e8fe59fe6e87cbb36ebe609229ce2d93b779cc` |
| `refinement-e0475-steps-exhausted-constant.exit` | なし | 2 / `53c234e5e8472b6ac51c1ae1cab3fe06fad053beb8ebfd8977b010655bfdd3c3` |
| `refinement-e0475-steps-exhausted-constant.mode` | なし | 6 / `b78232388282c6420137ababfeb08b77a605007fe7650cfce4e36bb6afa013fb` |
| `refinement-e0475-steps-exhausted-constant.options` | なし | 16 / `aec04cdd0c38a1c9ea10321116a23f4409cb2a3c488b7fd044392395e0f41b71` |

旧メソッド入力は R60.23 の追加一覧にあるが、承認済みの期待にはその鍵がない。新しい定数入力は局所の診断対照である。承認済みの期待と旧記録は変えていない。比較への採否は取りまとめが K10.05 で記録する。新規登録または判定欄の変更は J-K10-4、承認済みの行で証拠だけが変わる場合は J-R60-11 の扱いである。[採否の基準](../checks.md#実装メソッドの比較入力)

## テストの作成時の関門

| テスト | 守る観測と捕まえる退行 | 既存テストで届かない理由 |
|---|---|---|
| [`cli_process/limit_reports.rs`](../../../../../crates/benitoite/tests/cli_process/limit_reports.rs) の `implementation_method_limits_reach_queries_and_cli_reports` | 葉が使った値と出どころ、同名行と依存の位置・所属、各 CLI 入口の表示を照合する。属性の無視、別の本体への適用、入口と依存の優先順の取り違え、同名行の統合、表示だけの変更を捕まえる。 | 従来の報告試験はトップレベルの関数を扱い、実装メソッドを経由した報告と実際の葉の一致を検査しない。 |
| 同ファイルの `implementation_method_limit_exhaustion_points_to_the_integer` | 明示した上限 1 で E0475 となり、主位置はその本体の戻り式、副位置は接尾辞を含む整数リテラルであることを確かめる。低い属性を無視して受理する退行と、宣言名や属性全体を副位置にする退行を捕まえる。 | 上限を継承するメソッドのゴールデンには副位置がない。 |
| [`pipeline.rs`](../../../../../crates/benitoite/src/pipeline.rs) の既存の `selected_body_proof_steps_follow_core_bindings_without_queries` | 問い合わせのない同名メソッドの片方に属性を加えた。コアの束縛で選択済みの値と整数の位置を読み、属性の保存漏れと相手の本体への混入を捕まえる。 | 葉の明細では問い合わせのない本体の保存値を読めない。従来の保存の対照では実装メソッドが上限を継承していた。 |
| ゴールデン 2 件 | 属性なしの実装メソッドでは `raise_limit` を出し、属性を書けない定数では `no_attribute` を出す。診断の符号・位置・終了も検査する。どちらか一方の文言や案内を全宣言に流用する退行を捕まえる。 | 旧メソッド入力は従来、属性を書けない宣言の分岐の唯一のゴールデンであった。書き換えるとその観測を失う。 |

試験用の公開口、フラグ、型検査の代用は追加していない。CLI は既存の `BENITOITE_DEV_PROOF_ATTEMPTS` の明細を使い、保存値の試験は K10.01 の既存の読取りを使う。削除したテストはない。E0481 は既存のゴールデンが本文の診断と案内の不在を固定するため、新しい入力を重ねなかった。本番 Rust は 55 行追加・39 行削除、試験 Rust は 323 行追加・2 行削除である。ゴールデンと生成文書はこの集計に含めない。

## 省略と不変条件

| 箇所 | 省略の理由と失敗の扱い |
|---|---|
| `register_proof_steps` の `find` と `else { return; }` | 対象は明示した `proofSteps` だけである。属性がなければ登録せず、本体は所属先の上限を継承する。未知・禁止・重複・不正引数の属性は構文解析で拒否し、型検査の成功経路に届かない。 |
| 同関数の `and_then` と `parse().ok()` | 明示属性があるのに整数または束縛が取得できなければ内部診断にする。読み取れない指定を既定値に置き換えない。整数の幅の接尾辞は値に含めず、元のリテラル位置に含める。 |
| `Item::Impl` の `continue` | 全メソッドの属性を処理した後、実装全体に存在しないトップレベルの束縛を探す処理だけを省く。実装の署名と本体は従来の検査経路を通る。 |
| `attribute_allowed` の `is_some_and` | E0475 の案内の選択にだけ使う。関数と実装メソッドを対象とし、定数では注記を出す。判定の符号・位置・上限はこの真偽値で置き換えない。上限を選ぶ前の所有者の欠落は `Body::for_definition` が内部エラーにする。 |
| 変更しない集計と描画 | 標準ソースの行を利用者向けの報告から省く既存の分岐を維持した。利用者の行は束縛ごとに一件であり、位置、所属、別名の欠落は既存の内部エラーになる。同名という理由では省かない。 |

差分に `unwrap_or`、`=> true`、`filter_map` の追加はない。本番で増えた `continue` は上表の一か所である。CLI 試験の位置による絞り込みは、件数と全行数も検査するため、行の欠落と重複を見逃さない。

## 検査

Cargo は `CARGO_TARGET_DIR=<tmp>/target`、`CARGO_INCREMENTAL=0`、`CARGO_NET_OFFLINE=true`、`TMPDIR=<tmp>/k10.11` で実行した。時間はコマンドの外側で測った。最大常駐量は未取得（計画上の非採取）。

| コマンドと条件 | 終了・出力の要約 | 外側の時間 |
|---|---|---:|
| `git rev-parse HEAD`、`git rev-parse m014/k10-int`、依頼記載のコミットからの祖先判定 | 0。両方の HEAD が一致し、依頼記載のコミットはその祖先。 | 未計測 |
| `cargo test -p benitoite --test cli_process implementation_method_`（実装前の入力調整） | 101。実装メソッドの呼び出しを型クラス名で修飾しなかったため E0301。修飾した再試行では、名前付き引数が必要な呼び出しに位置引数を使ったため E0449 と E0407。テスト入力を修正した。明示上限を無視する対照は両方で意図どおり失敗。 | 24.00 秒、2.61 秒 |
| 同コマンド（実装前、入力修正後） | 101。2 件とも意図どおり失敗。上限 1 の指定を無視して受理し、9,000 のはずの葉は CLI の 31,000 を使った。 | 2.58 秒 |
| `BENITOITE_GOLDEN_FILTER=refinement-e0475-steps-exhausted cargo test -p benitoite --test golden`（実装前） | 101。メソッドには旧注記が残って修正案がなく、定数は注記の本文が旧文言であることだけで不一致。 | 1.92 秒 |
| `cargo fmt --all`（接続直後と最終差分） | 0。差分を整形した。 | 4.01 秒、4.13 秒 |
| `cargo test -p benitoite --test cli_process implementation_method_`（接続直後） | 0。2 件成功。その後、依存の集計行と同じ設定で属性だけを外す対照を加え、統合ターゲット全件で再確認した。 | 24.36 秒 |
| `cargo test -p benitoite --lib selected_body_proof_steps_follow_core_bindings_without_queries`（宣言処理だけを開始時に戻した対照） | 101。属性付きの依存メソッドで 9,100 と整数の位置を期待したが、100,000 と既定の出どころが保存された。対照の終了直後に宣言処理を戻した。 | 40.14 秒 |
| `cargo run -p benitoite --example gen_skill` | 0。生成物の差分は診断参照の E0475・E0802 のみ。 | 21.77 秒 |
| `cargo test -p benitoite --lib typeck::` | 0。632 件成功、既存の 2 件は無視。 | 84.38 秒 |
| `cargo test -p benitoite --lib pipeline::` | 0。24 件成功、既存の 6 件は無視。問い合わせなしの保存値の対照を含む。 | 3.61 秒 |
| `cargo test -p benitoite --lib cli::` | 0。100 件成功。 | 2.58 秒 |
| `cargo test -p benitoite --test golden` | 101。全 941 入力を実行し、不一致は下記のネットワーク 10 入力のみ。参照インタプリタとの差分比較 296 件と check のコア IR 比較 83 件は一致。 | 89.43 秒 |
| `cargo test -p benitoite --test cli_process` | 0。77 件成功。 | 25.05 秒 |
| `cargo test -p benitoite --test test_command` | 0。57 件成功。 | 4.97 秒 |
| `BENITOITE_GOLDEN_FILTER=refinement-e0475 cargo test -p benitoite --test golden` | 0。対象 3 入力が Direct と Request の両方で一致。 | 0.34 秒 |
| `BENITOITE_GOLDEN_FILTER=refinement-e0481 cargo test -p benitoite --test golden` | 0。対象 1 入力が両方式で一致。 | 0.29 秒 |
| `cargo fmt --all`（報告間の行照合も位置で行う形に変更後） | 0。 | 8.64 秒 |
| `cargo test -p benitoite --test cli_process implementation_method_`（同変更後） | 0。2 件成功。 | 2.40 秒 |
| `cargo build -p benitoite --all-targets` | 0。全ターゲットをビルドした。 | 25.20 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。警告なし。 | 19.60 秒 |
| `cargo fmt --all -- --check` | 0。整形差分なし。 | 4.45 秒 |
| `python3 -B <tmp>/k10.10/readers.py` | 0。K10.10 と K10.11 を揃えた処理系で derive の管理領域の拒否と、try 移行の位置・適用を再確認。 | 4.37 秒 |
| `git diff --check` | 0。空白の指摘なし。 | 0.30 秒 |

derive は、手書き属性を入れる前に `check` が成功し、追加後の `preview` と `check` はともに `derive.modified_region` で終了 1 となった。ソースと生成記録は変わらなかった。try の移行は属性なし・ありの両方で型検査済みの同じ処置 `or return` を提案した。operand 末尾の元バイト位置は 241 から 262 になり、適用では承認した 10 バイトの挿入以外を変えなかった。

### サンドボックスの通信制約による失敗

ゴールデンの不一致はすべて `testdata/network/` の次の入力で、Direct と Request の両方が `Operation not permitted (os error 1)` になった。

- `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`
- `status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`
- `todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt`

既定 lib 全件は取りまとめの担当であり、この作業では実行していない。そのうち通信制約に該当する既知の試験は `runtime::io::http::tests::` の次の 6 件である。[K10.01 の確認](../k10.01/results.md#検査)

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

## 計画との差と申し送り

基準の差は冒頭に記した。S13 の署名と作業範囲に差はない。K10.02 はメソッドでも、書き出し対象の `CoreDef.binding` で K10.01 の選択済み上限を読み、属性のリテラル位置は報告の宣言名の位置と区別する。K10.05 は上の診断差を採否表に記録する。文法と利用者向けの説明は D10 へ渡す。独立レビュー、全比較、受け入れはこの局所検査の成功に含めない。

| 残る確認 | 担当と時期 | 所要の見込み |
|---|---|---|
| 共通の作業末検査 | 取りまとめが K10.10 と K10.11 を揃えた状態で `mpgz690edgew` にて一度実行する。既定 lib 全件、関係する統合試験、ネットワークを含むゴールデン、clippy、fmt、規約・生成物・仕様集計が対象。 | 旧 R70 の相当する検査で約 13〜15 分。 |
| 性能の short 測定 | 取りまとめが計画の取り込み状態で実行する。 | 採取 15 分以内の割り当て。ビルドは別。 |
| レビューと受け入れ | 取りまとめが両単位の差分、診断の証拠、検査結果を渡し、設計者が判定する。 | 不明。 |
