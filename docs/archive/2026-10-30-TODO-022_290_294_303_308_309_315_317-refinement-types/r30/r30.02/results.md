# R30.02 パターンと対象の文字列の解析の結果

2026-11-17。担当は Codex。基準 B_WORK と作業開始時の HEAD はともに `61a612f3c1962dadebbe8bda000d6f5fd3415d2c`、ブランチは `m014/r30.02` である。git の書き込み操作は行っていない。以下のコマンドは `<repo>` を作業ディレクトリとして実行した。Cargo の実行には、出力を加工しない `rtk proxy` を付けた。

## 変更したファイルと実装

| ファイル（リポジトリからの相対パス） | 変更 |
|---|---|
| `crates/benitoite/src/types/scope.rs` | `pub mod text;` と説明を追加（3行） |
| `crates/benitoite/src/types/scope/text.rs` | 新規。固定署名の `parse_pattern_text`・`parse_target_text` と非公開の補助（178行、試験モジュール宣言を含む） |
| `crates/benitoite/src/types/scope/text/tests.rs` | 新規。指定の5試験、計97行の表（321行） |
| 本書 `r30/r30.02/results.md` | 新規。実行結果と申し送り |

パターンは Lean の `parsePathPatternText` の順に、secrets、絶対形、既知の起点、未知の起点、`.`、`./`、裸の相対形を読む。絶対形と起点の残部には既存の `PathPattern::parse` を使う。対象のパスは `parseTargetInput` の特例と前置きの順を保ち、要素を `Path::from_parts` で検査する。パターンの裸の相対形は root、対象の裸の相対形は cwd として保持する。

ホストは既存の `HostPattern::parse`・`HostTarget::parse` を使う。対象の endpoint は Lean の `urlAuthority`・`parseAuthority`・`urlPort`・`parseUrlTarget` に従い、文字の範囲、percent escape、scheme、userinfo、ホスト、ポート、IPv4 の射影形を検査する。角括弧内の IPv6 は既存の HTTP の入口と同じ Rust 標準の数値解析を使い、直接入力のホストと区別する。追加の依存はない。

既存の読者と旧 API の入口は変更していない。解析失敗は None を返す。新しい入口はまだ既存の処理系へ接続しないため、この単位で版の外の形を止める処理の追加はない。

## 完了条件の実行結果

次の5件は、それぞれ完全名を指定して一件ずつ実行した。全て終了0であり、済みである。

```text
cargo test -p benitoite --lib -- --exact types::scope::text::tests::pattern_text_follows_lean_parse_path_pattern_text
test types::scope::text::tests::pattern_text_follows_lean_parse_path_pattern_text ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1998 filtered out; finished in 0.00s

cargo test -p benitoite --lib -- --exact types::scope::text::tests::target_text_follows_lean_parse_target_input
test types::scope::text::tests::target_text_follows_lean_parse_target_input ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1998 filtered out; finished in 0.00s

cargo test -p benitoite --lib -- --exact types::scope::text::tests::absolute_pattern_text_agrees_with_legacy_parse
test types::scope::text::tests::absolute_pattern_text_agrees_with_legacy_parse ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1998 filtered out; finished in 0.00s

cargo test -p benitoite --lib -- --exact types::scope::text::tests::endpoint_has_no_text_form
test types::scope::text::tests::endpoint_has_no_text_form ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1998 filtered out; finished in 0.00s

cargo test -p benitoite --lib -- --exact types::scope::text::tests::secrets_suffix_is_rejected
test types::scope::text::tests::secrets_suffix_is_rejected ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1998 filtered out; finished in 0.00s
```

### 表の行の一覧

表中の `based(base, kind, parts)` は `RangeExpr::Based`、`path(kind, parts)` は絶対形の `Range::Path` を表す。対象の `relative` と `home` はそれぞれ `RelativePath` と `HomePath` である。NUL はソースと同じく `\0` と記す。各行に対応する Lean の定義名と、パスのパターンの各行の DET-R 番号は試験のコメントにも書いた。

`pattern_text_follows_lean_parse_path_pattern_text`（パス35行、ホスト2行）:

| 種類 | 入力 | 期待結果 |
|---|---|---|
| Path | `{work}/out/**` | based(work, tree, [out]) |
| Path | `./data/a` | based(root, exact, [data, a]) |
| Path | `data/**` | based(root, tree, [data]) |
| Path | `.` | based(root, exact, []) |
| Path | `{cwd}/data/**` | based(cwd, tree, [data]) |
| Path | `~/notes` | based(home, exact, [notes]) |
| Path | `{secrets}` | Secrets |
| Path | `/data/**` | path(tree, [data]) |
| Path | `{root}` | based(root, exact, []) |
| Path | `{cwd}` | based(cwd, exact, []) |
| Path | `{home}/notes` | based(home, exact, [notes]) |
| Path | `{tmp}/cache` | based(tmp, exact, [cache]) |
| Path | `~` | based(home, exact, []) |
| Path | `./**` | based(root, tree, []) |
| Path | `資料/a` | based(root, exact, [資料, a]) |
| Path | `~user/x` | None |
| Path | `{root}/` | None |
| Path | `a/../b` | None |
| Path | `{base}/a` | None |
| Path | `..` | None |
| Path | `a/./b` | None |
| Path | `a//b` | None |
| Path | `a/` | None |
| Path | 空文字列 | None |
| Path | `./` | None |
| Path | `~/` | None |
| Path | `{work}//out` | None |
| Path | `{root}data` | None |
| Path | `a/**/b` | None |
| Path | `a/*` | None |
| Path | `~user` | None |
| Path | `{name}` | None |
| Path | `{name}/a` | None |
| Path | `a/\0b` | None |
| Path | `a\b` | None |
| Host | `**.EXAMPLE.com` | absolute(host(name(many, [example, com]))) |
| Host | `bad..pattern` | None |

`target_text_follows_lean_parse_target_input`（パス21行、ホスト2行、endpoint16行）:

| 種類 | 入力 | 期待結果 |
|---|---|---|
| Path | `/` | absolute(path([])) |
| Path | `.` | relative([]) |
| Path | `~` | home([]) |
| Path | `./a` | relative([a]) |
| Path | `~/a` | home([a]) |
| Path | `a/b` | relative([a, b]) |
| Path | `/a/b` | absolute(path([a, b])) |
| Path | `a/*` | relative([a, *]) |
| Path | `{name}/a` | relative([{name}, a]) |
| Path | `資料/a` | relative([資料, a]) |
| Path | `~user/a` | None |
| Path | `a/../b` | None |
| Path | `a//b` | None |
| Path | `a/` | None |
| Path | `a/./b` | None |
| Path | 空文字列 | None |
| Path | `./` | None |
| Path | `~/` | None |
| Path | `//` | None |
| Path | `a/\0b` | None |
| Path | `a\b` | None |
| Host | `EXAMPLE.com` | absolute(host(name([example, com]))) |
| Host | `example.com.` | None |
| Endpoint | `https://example.com/` | absolute(endpoint(name([example, com]), 443)) |
| Endpoint | `HTTP://EXAMPLE.com:/a%20b?x#y` | absolute(endpoint(name([example, com]), 80)) |
| Endpoint | `https://example.com:65535` | absolute(endpoint(name([example, com]), 65535)) |
| Endpoint | `https://127.0.0.1/` | absolute(endpoint(v4(2130706433), 443)) |
| Endpoint | `http://[0:0:0:0:0:0:0:1]:0/` | absolute(endpoint(v6(1), 0)) |
| Endpoint | `ftp://example.com/` | None |
| Endpoint | `https://example.com/資料` | None |
| Endpoint | `https://example.com/%xy` | None |
| Endpoint | `https://user@example.com/` | None |
| Endpoint | `https://example.com./` | None |
| Endpoint | `http://127.1/` | None |
| Endpoint | `https://example.com:65536/` | None |
| Endpoint | `https://example.com:+1/` | None |
| Endpoint | `https://example.com:80:90/` | None |
| Endpoint | `https://[::1]]/` | None |
| Endpoint | `https://[::ffff:127.0.0.1]/` | None |

`absolute_pattern_text_agrees_with_legacy_parse`（14行）では各行で新旧の結果が等しいことを確かめた。対応する定理は Lean の `ScopeDelta.parsePattern_eq` である。

| 入力 | 新旧共通の結果 |
|---|---|
| `/` | path(exact, []) |
| `/**` | path(tree, []) |
| `/data/a` | path(exact, [data, a]) |
| `/data/**` | path(tree, [data]) |
| `/資料/a` | path(exact, [資料, a]) |
| `/a/../b` | None |
| `/a/./b` | None |
| `/a//b` | None |
| `/a/` | None |
| `//**` | None |
| `/a/**/b` | None |
| `/a/*` | None |
| `/a/\0b` | None |
| `/a\b` | None |

残りの2試験は以下のとおりである。

| 試験 | 入力 | 期待結果 |
|---|---|---|
| endpoint_has_no_text_form | `example.com:443` | None |
| endpoint_has_no_text_form | `https://example.com/` | None |
| endpoint_has_no_text_form | `**.example.com` | None |
| endpoint_has_no_text_form | 空文字列 | None |
| secrets_suffix_is_rejected | `{secrets}/x` | None（DET-R10） |
| secrets_suffix_is_rejected | `{secrets}/**` | None（DET-R10） |
| secrets_suffix_is_rejected | `{secrets}/` | None（DET-R10） |

## 局所の検査

| コマンド | 終了状態と出力の行 | 時間 |
|---|---|---|
| `cargo test -p benitoite --lib types::scope` | 0。`test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 1970 filtered out; finished in 0.01s` | Cargo の初回コンパイル17.30秒、試験0.01秒 |
| `cargo build -p benitoite --all-targets` | 0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 23.74s`` | Cargo 表示23.74秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0。``Finished `dev` profile [unoptimized + debuginfo] target(s) in 8.97s`` | Cargo 表示8.97秒 |
| `cargo fmt --all` | 0。追加したファイルを整形 | 外側時間は未計測 |
| `cargo fmt --all -- --check` | 0。Cargo からの出力なし | 外側時間は未計測 |

上の時間は外側の経過時間ではなく Cargo の表示値である。完全名の5試験の本体は各0.00秒であった。深い入れ子・長いリストを追加しておらず、10秒を超える新しい試験もない。gc-stress の追加検査は本単位の指定に含まれないため未実施である。

### 最後に実行した lib 全件

局所の検査の最後に、`cargo test -p benitoite --lib` を一度実行した。終了101。`/usr/bin/time -p` で測った外側の経過時間は90.81秒であり、一つのコマンドの20分の上限には達していない。

```text
test result: FAILED. 1960 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 90.61s
error: test failed, to rerun pass `-p benitoite --lib`
real 90.81
```

以下の6件は **sandbox の既知の失敗** である。全件で `Operation not permitted`（`os error 1` または `PermissionDenied`）を確認した。この6件以外の失敗はなかった。既存の ignored の33件は変更していない。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   5件は順に、パターン文字列から起点・幹・種類への解析と不正形の拒否、対象文字列から起点・対象への解析と不正形の拒否、絶対形の旧 API との互換性、endpoint のパターンに文字列表記がないこと、secrets が残部を許さないことを守る。入口は固定署名の公開関数であり、Lean の定義を独立した期待値として使う。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   root と cwd の混同、既知の起点の取り違え、未知の起点を相対形として受ける変更、末尾 `/` や `..` の補正、ワイルドカードの拡張、NUL・逆斜線の受理、絶対形の読み方の分岐、endpoint をホストとして読む変更、secrets を起点として扱う変更で失敗する。対象のホスト・URL の行は種類の振り分け、既定ポート、数値風の名前・userinfo・射影形の拒否の欠落も検出する。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存の scope の試験は絶対形の解析・所属・被覆、expr の試験は構築済みの式の解決を確かめる。どちらも新しい文字列の入口を呼ばないため、起点の字句や振り分けの誤りは捕まえない。新しい入口に指定された5件だけを置き、同じ種類の入力は表にまとめた。期待する要素列とパターンを作る補助を共有した。旧 API との比較は固定署名で要求された独立した互換性の契約であり、Lean の具体例の期待値を対象の解析で生成する試験とは分けた。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。公開 API は signatures.md 第2節の2関数のみである。補助は非公開で、試験用のフラグや引数はない。試験は両方の公開 API を呼ぶ。

試験の削除・弱化はなく、既存の試験を削除候補にはしていない。本番のコードの削減はない。ソースは本体側181行、試験側321行の追加であり、削除は0行である。新しい公開 API の実装であり、既存不具合の修正に対する退行試験の追加ではない。

## 共通の指示9の grep

```sh
git diff 61a612f3c1962dadebbe8bda000d6f5fd3415d2c -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は0行、grep の終了状態は1（該当なし）であった。git の書き込み操作をしていないため、新規のファイルは未追跡であり、この diff には含まれない。そのため次も実行した。

```sh
rg -n '\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|unsafe|todo!' crates/benitoite/src/types/scope/text.rs crates/benitoite/src/types/scope/text/tests.rs
```

こちらも出力0行、終了1（該当なし）である。試験の外で理由を要する行はない。`git diff --check` も終了0、出力なしであった。

## 計画からのずれと申し送り

依頼の写しと detail.md 第5.0節・units.md の冒頭と R30.02・signatures.md 第2節の間に、本単位に影響する食い違いは見つからなかった。固定署名・既存の受理規則は変更していない。Lean の指定された定義と異なる判定を要する箇所も見つからなかった。

対象の固定署名は全ての Kind を受けるため、パスだけでなくホストと URL の endpoint の分岐も置き、その行を指定された5試験の表に含めた。これは `parseTargetInput` の定義の範囲であり、新しい利用者向けの規則を追加するものではない。

取りまとめからの補足に従い、`scripts/check.sh --level work` は未実施である。取りまとめ側で実行する。commit・取り込みも取りまとめ側の担当である。

lib 全件の HTTP の6件は、取りまとめ側の sandbox の外での検査へ申し送る。完了条件5件と担当側の build・clippy・fmt は全て成功しており、既知の失敗以外の未解決の問題はない。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読み、`parse_path_pattern_text`・`parse_based_rest` の場合分けと起点の前置きの順が Lean の `parsePathPatternText`・`parseBasedRest`・`pathBasePrefixes`（`AtInput.lean`）と一致することを確かめた。ホストの pattern は既存の `HostPattern::parse` を使っており、Lean の `parseHostPatternText` との一致は表の行（`**.EXAMPLE.com`・`bad..pattern`・`EXAMPLE.com`・`example.com.` など）で見ている。群 A のレビューで、この一致の根拠を見てもらう。sandbox の外で detail.md 第7.2節の固定集合の work（基準 `61a612f3c1962dadebbe8bda000d6f5fd3415d2c`）を走らせた。結果は下の行のとおり。

- work: 終了 0、外側 289 秒。自動の選択にあって固定集合に無い検査の単位は無かった。
