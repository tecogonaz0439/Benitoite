# K10.10 実装メソッドの構文と整形

2026-11-28。実作業の基準は `m014/k10.10` の開始時の HEAD `a364298be8b602cb043ab9b91d7774f20068272b` である。依頼に記載された SHA `a94fa21d50d0a9122db3add6d8450e68fa1fa709` はその祖先であり、開始時の HEAD は群 A のレビュー対応と K10.01 を取り込んだ `m014/k10-int` の先頭と一致した。[検査の割り当て](../checks.md#局所作業末群末)の「直前の作業を取り込んだ完全 ID」に従い、開始時の HEAD を基準にした。ブランチとコミットは変更していない。

## 変更と署名

| ファイル | 変更 |
|---|---|
| [`syntax/ast.rs`](../../../../../crates/benitoite/src/syntax/ast.rs) | S12 の形に従い、`ImplFn` の `doc` と `decl` の間に `pub attrs: Vec<Attribute>` を追加した。`id`、`decl.id`、`TraitDecl`、`MethodSig` の役割と公開の形は維持した。 |
| [`syntax/parser/items.rs`](../../../../../crates/benitoite/src/syntax/parser/items.rs)、[`traits.rs`](../../../../../crates/benitoite/src/syntax/parser/traits.rs)、[`text.rs`](../../../../../crates/benitoite/src/syntax/parser/text.rs) | トップレベルとメソッドで属性を読む処理を共有した。実装メソッドだけに `@proofSteps` を許す。名前・重複・引数に診断がある属性には位置の診断を重ねず、E0802 の主位置は属性全体とする。実装メソッドは属性にかかわらず本体が必須である。宣言側には属性の欄を設けず、`implement` 全体と `effect` の操作の規則も維持した。 |
| [`formatter/roles/walk.rs`](../../../../../crates/benitoite/src/cli/tools/formatter/roles/walk.rs)、[`formatter/tests.rs`](../../../../../crates/benitoite/src/cli/tools/formatter/tests.rs) | 実装メソッドの属性を関数と同じ段に置く。括弧内には既存の属性の整形を使い、属性と関数の間の空の行を除く。文書コメントの位置と整数の字面を保つ。 |

[S12・S13](../signatures.md#実装メソッドの属性)のうち、この単位で実装したのは S12 の構文と整形である。属性を型検査の束縛に登録する処理、上限の選択、報告、診断の解説と生成 Skill は K10.11 に残した。属性、整数リテラル、関数宣言の各位置は構文木で別々に読める。

## テスト作成時の関門

| テスト | 守る観測と捕まえる退行 | 既存のテストで届かない理由 |
|---|---|---|
| `implementation_method_proof_steps_keep_the_attribute_and_doc` | 同じ行・次の行・空行を挟む形を構文解析し、属性が一つ残ること、属性全体と整数の位置、下線を含む数字の字面、文書コメントの結び付き、本体を照合する。属性を読んで捨てる、属性の位置を関数宣言に混ぜる、文書コメントの結び付きを失う退行を捕まえる。 | トップレベルの属性と、属性なしの実装メソッドの対照では、実装メソッドの属性が構文木に残るかは分からない。 |
| `method_attribute_diagnostics` | 両メソッド位置で既知の禁止属性、未知名、標準と利用者の入力での `@builtin` の符号・主位置を照合する。E0802 では対象を示す文言も照合する。既知の禁止位置を構文の誤りと取り違える、E0801/E0807 に E0802 を重ねる退行を捕まえる。 | トップレベルの表ではメソッドの位置の判定を通らず、相互の取り違えを捕まえられない。 |
| `method_proof_steps_errors_preserve_value_and_body_rules` | 両メソッド位置で不正値の E0201 とその主位置、二つ目の E0803、最初の副位置と二つ目を除く修正案を照合する。宣言側の最初の属性の E0802 は残す。閉じ括弧の誤りを二重に報告する、値や重複を無視する、実装の本体を省略できるようにする、宣言に本体を許す、`implement` 全体や `effect` の操作へ許可を広げる退行を捕まえる。 | 既存の正整数と重複の対照はトップレベルだけを通る。禁止位置と引数・重複の診断が競合する場合や、メソッドの本体の規則との組合せは確かめていない。 |
| `implementation_method_proof_steps_follow_the_method_indent` | 意図的に字下げを崩した複数行の属性を整形し、文書コメント、属性、括弧内、メソッドの期待バイト列と再整形後の同じバイト列を照合する。属性を並びの要素に数えない、引数を一段深くしない、見出しの途中に空の行を残す退行を捕まえる。 | トップレベルの属性や属性なしの実装の整形では、実装内の属性の役割を通らない。 |

テストは本番の構文解析と整形の入口を使う。差し替え用の引数、フラグ、テスト専用の公開口は追加していない。既存テストとゴールデンは変更・削除していない。本番の Rust は 95 行追加・22 行削除、テストの Rust は 224 行追加である。

## 省略と不変条件

| 分岐・データ | 診断または不変条件 |
|---|---|
| `parse_method_attributes` の空の配列、`parse_attributes_at` の外国語の属性の分岐 | `@` がなければメソッドの属性はない。外国語形式の専用回復は従来どおりトップレベルだけに残し、メソッドの署名の読取りには持ち込まない。 |
| `parse_attributes_at` の名前・重複・引数の診断と位置の分岐 | E0801、E0807、E0803、E0201 などを先に出す。閉じ括弧がなければ E0201 の主位置が属性の外に出る場合もあるため、`missing_close` で位置の診断を除く。診断時にも属性は解析中の配列に残し、重複時は最初の位置を保つ。どちらの値も診断付きの入力から型検査へ進まない。 |
| `push_method` の `drop` | 型クラスのメソッドの宣言には属性の欄がない。構文上読めた属性は位置の診断を出し、名前・重複・引数にすでに誤りがあればその診断を残す。診断のない宣言から属性が消える経路はない。 |
| `push_impl_fn` の `BodyRule::Required` | トップレベルの本体省略の規則を適用しない。属性付きでも本体のない入力は拒否する。有効な属性とその位置は `ImplFn.attrs` に保持する。 |
| 整形の `first` の有無 | 字句を見つけられた行にだけ空行の規則を設定する。この判定は字下げと空行だけを変え、属性の字句を書き出す処理を省略しない。 |

変更差分に `unwrap_or`、`=> true`、`continue`、`filter_map` の追加はない。`check_decl_header` のトップレベルの既存の分岐は維持した。

## 局所検査

Cargo は `CARGO_NET_OFFLINE=true`、生成先は `<tmp>/target` とした。時間は各コマンドの外側の時間である。最大常駐量は計画上の非採取である。

| コマンドと条件 | 終了と出力の要約 | 外側の時間 |
|---|---|---:|
| `git rev-parse HEAD` | 0。冒頭の実作業の基準と一致。 | 未計測 |
| `cargo test -p benitoite --lib -- implementation_method_proof_steps method_attribute_diagnostics method_proof_steps_errors_preserve_value_and_body_rules`（製品変更前） | 101。4 件失敗。正例と整形は先頭の `@` の E0201、禁止属性は E0802 の代わりに E0201、重複は E0803 の代わりに E0201 2 件で失敗。 | 47.64 秒 |
| 同じ 4 件（構文と整形の初回接続） | 101。3 件成功。欠けた本体の試験が E0808 だけを期待していたが、属性のない開始版にも同じ後続の回復診断があった。本体省略の対照を、`end implement` までに本体がない場合の既存 E0214 に替えた。回復処理は変更していない。 | 42.70 秒 |
| `cargo test -p benitoite --lib -- implementation_method_proof_steps method_proof_steps_errors_preserve_value_and_body_rules`（構文接続済み、整形の役割だけを外した対照） | 101。構文の正例は成功。整形は `(` の前の空白、引数行の字下げ、属性後の空行で失敗。閉じ括弧のない宣言側の対照は E0201 に E0802 が重なって失敗した。整形の役割を戻し、閉じ括弧を欠く場合も位置の診断を重ねないようにした。 | 16.78 秒 |
| `cargo test -p benitoite --lib syntax::` | 0。146 件成功。 | 39.16 秒 |
| `cargo test -p benitoite --lib cli::tools::formatter` | 0。34 件成功。 | 0.72 秒 |
| `cargo build -p benitoite --all-targets` | 0。CLI と移行用の examples を含む全ターゲットのビルド成功。 | 59.44 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。全ターゲットで警告なし。 | 21.94 秒 |
| `cargo fmt --all -- --check` | 0。整形差分なし。 | 4.84 秒 |
| `BENITOITE_GOLDEN_FILTER=proof-steps cargo test -p benitoite --test golden` | 0。既存の構文 4 入力と整形 1 入力を選択。実行器の試験 2 件とも成功。 | 1.20 秒 |
| `python3 -B <tmp>/k10.10/cli_checks.py` | 0。実 CLI の正例 1 件、負例 6 件を照合。下表に終了と主位置を示す。 | 1.20 秒 |
| `python3 -B <tmp>/k10.10/readers.py` | 0。derive の変更拒否と、try の移行による元バイト位置・適用範囲を確認。下表にコマンドと結果を示す。 | 4.12 秒 |
| `git diff --check` | 0。空白の指摘なし。 | 未計測 |

実 CLI の対照は `benitoite check --diagnostics=json <入力>` を使った。正例は `main` を置かなかった初回の入力が E0414 で終了 2 となった。入力を直した再試行では手元の Python が `zip(strict=True)` を受け付けなかった。台本は照合前に診断件数が同じことを検査しているため、その引数を除き、以下の 7 件を再確認した。負例では表示されたバイト位置から元の字面を取り出した。重複の副位置は最初の属性全体、修正案は二つ目の属性全体の削除であった。

| 入力 | 終了 | 診断と主位置の字面 |
|---|---:|---|
| 実装メソッドに `@proofSteps(9_000u64)` | 0 | 診断なし |
| 実装メソッドに `@test` | 2 | E0802、`@test`（90–95 バイト） |
| 実装メソッドに `@proofSteps(1)` と `@proofSteps(2)` | 2 | E0803、`@proofSteps(2)`（107–121 バイト） |
| 型クラスのメソッドの宣言に `@proofSteps(1)` | 2 | E0802、`@proofSteps(1)`（29–43 バイト） |
| `implement` 全体に `@proofSteps(1)` | 2 | E0802、`@proofSteps(1)`（64–78 バイト） |
| 実装メソッドに `@proofSteps(0)` | 2 | E0201、`0`（102–103 バイト） |
| `effect` の操作の先頭に `@` | 2 | E0201、`@`（24–25 バイト） |

今回の選択範囲にはネットワークを使う入力がない。sandbox の通信制約による既知の失敗は今回の成功件数に含めていない。既定 lib の該当試験は次の 6 件である。[前単位の記録](../k10.01/results.md#検査)

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

ゴールデンの該当入力は `testdata/network/` の `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt` である。[過去の検査記録](../../r70/r70.13/results.md#検査)

## 生成・移行の読者

二つの対照を `<tmp>` の複製だけに適用した。derive は [Show の対照](../../../../../tools/derive/test_derive.py)の `test_trait_selections_with_file_effects_are_accepted` から `People.bnt` と `show: true` の設定を使った。try は [実装メソッドの対照](../../../../../tools/try-actions-migrate/test_migrate.py)の `test_file_effects_do_not_enter_implementation_or_callback_contracts` の入力を使い、先頭に UTF-8 のコメントを置いた。両方とも属性付きの対照に `  @proofSteps(9_000)` の行を一つ挿入した。

| 実行 | 終了と結果 |
|---|---|
| `derive preview --root <複製> --config <設定> --out <確認先>`、次いで `derive apply --manifest <manifest> --manifest-sha256 <確認したハッシュ>` と `derive check` | いずれも 0。Show の管理領域を 1 ファイルへ生成し、記録と領域が一致した。derive は `derive.main` を使い、実 inventory と CLI の参照先を `<tmp>/target/debug` に設定した。 |
| `benitoite check People.bnt`（手書き属性の追加前と追加後） | ともに 0。属性を追加したのは `person` の管理領域内の `show` メソッドである。 |
| `derive preview` と `derive check`（手書き属性の追加後） | ともに 1。`People.bnt [44,82): target People.Person: derive.modified_region: handwritten change in generated region person`。各呼出しの前後でソースと `derive.generated.json` のバイト列が一致し、失敗した preview の出力も作らなかった。 |
| `python3 -B tools/try-actions-migrate/migrate.py --root <複製> --helper <tmp>/target/debug/examples/try_actions_inventory inventory --out <確認先> contracts.bnt`（属性なしとあり） | ともに 0。`change` が各 2 件。実装メソッドの候補は型検査済みで、ファイルの `uses Log` を実装の効果に加えずに `or return` を提案した。元ソース上の operand の末尾は属性なしで 241 バイト、ありで 262 バイトであり、属性行の 21 バイトだけ移動した。 |
| 同じ移行器の `diff --manifest <確認した manifest> --out <差分>` と `apply --manifest <同じ manifest> --reviewed-sha256 <確認したハッシュ>` | ともに 0。実装メソッドの候補だけを承認した。差分は `return Result.Ok(try r)` を `return Result.Ok(try r or return)` に変更した。適用は 1 ファイル、確認した位置に 10 バイトを挿入しただけで、属性行と残りの全バイトを保った。これにより source-migrate の元ソースへの位置対応と適用も確認した。 |

ここで使った処理系には K10.11 の属性登録・上限選択はまだない。上の結果は K10.10 の状態で実際の読者を通した結果であり、両単位を揃えた状態での確認を代替しない。

## 計画との差と申し送り

開始時の SHA の差は冒頭に記した。変更する公開の欄と担当範囲に差はない。属性を解釈しない構文だけの状態を単独で取り込まない。

K10.11 では `ImplFn.attrs` を `method.decl.id` が宣言した束縛に対応させる。明示値の位置には整数リテラルの `span` を使い、報告で同名メソッドを区別する位置には宣言名の `span` を使う。

| 残る確認 | 担当と時期 | 所要の見込み |
|---|---|---|
| 生成・移行の読者の再照合 | K10.11 接続後、取りまとめが両単位を揃えた処理系で上の対照を再実行する。 | 未計測。K10.10 の局所対照は 4.12 秒、ビルド別。 |
| 共通の作業末検査 | 取りまとめが `mpgz690edgew` で、既定 lib 全件、関係する統合テストとゴールデン、clippy、fmt、規約・生成物・仕様集計を一度実行する。 | 旧 R70 の相当する検査で約 13〜15 分。 |
| レビューと取り込み | 取りまとめが両単位の結果と差分をレビューに渡し、設計者が受け入れを判定する。 | 不明。 |
