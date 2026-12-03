# R60.09 の結果

基準 B_WORK は `e73bf34d05060dc8e42308af118ecc1945db3006`（`m014/r60-int` の先頭。群 A を全て取り込み済み）、作業ブランチは `m014/r60.09` である。単位の定義は [units.md](../units.md) の R60.09 の行、文の案は [signatures.md](../signatures.md) 第1.3節、符号の割り当ては [detail.md](../detail.md) の J-R60-7（W0405 は TODO-309）に従った。ビルドと試験は m1macmini の作業木 `~/src/benitoite-m014/r609` で行い、手元（m4macmini）では走らせていない。変更は `git bundle` で送った。

## 1. 変えたこと

### 1.1 確定した英語の文

| 鍵 | 確定した文 | 付ける条件 |
|---|---|---|
| 主文 | `this host pattern matches only IPv4-mapped IPv6 addresses` | 案のとおり |
| 主な位置のラベル | `matches only ::ffff:0:0/96` | 案のとおり。区間の表記は 01-07・03-06・03-09 の `::ffff:0:0/96` に揃う |
| 注記 `rejected` | `a target with an IPv4-mapped IPv6 address is rejected as an invalid target, so no target can match this pattern` | 常に付ける。案の末尾の「no request can use」を「no target can match」に替えた（第5節の 4） |
| help `ipv4` | ``to allow an IPv4 address, write it in IPv4 form, such as `192.0.2.1` `` | 常に付ける。置き換え（自動修正）は付けない |
| 補助の位置 `constant` | `constant declared here` | 動的な条件の pattern が定数を経たとき（E0459〜E0462 と同じ文と同じ選び方） |
| 注記 `origins_omitted` | `{omitted} other constant declarations omitted` | 同上で、示す定数の宣言が 8 件を超えたとき |
| 説明 | ``The exact address or CIDR lies wholly inside `::ffff:0:0/96`. The pattern is accepted and remains an IPv6 range, but `Scope.checkHost`, `Scope.checkEndpoint`, `Http.checkRequestIn`, and HTTP requests reject an IPv4-mapped IPv6 address as a target, so no target can match the pattern. Patterns that also contain other addresses, such as `::/0`, are not reported.`` | 生成 Skill の `diagnostics.md` に載る |

`--deny-warnings` のときは、既存の扱い（02-10「警告の扱い」）のとおり重大度が誤りになり、注記 `treated as an error because of `--deny-warnings`` が加わる。符号は W0405 のままである。

符号の衝突: W0405 は開始版の `diag/codes.rs` に無く（W04 は W0401〜W0404）、`RETIRED` にも無い。J-R60-7 の確認（`v0.0.13` の表に無い）と合わせ、衝突はない。`diag::render::acceptance_tests::diagnostic_table_preserves_ids_keys_and_literal_braces`（lib 全件に含む）が表の一意性と型板の括弧を確かめた。

### 1.2 変えた関数（`git diff --numstat e73bf34d0`）

| ファイル | 行（+/−） | 内容 |
|---|---:|---|
| `crates/benitoite/src/diag/codes.rs` | +6 −0 | W0405 の行だけ |
| `crates/benitoite/src/typeck/scope/warnings.rs`（追加） | +98 −0 | W0405 の塊: `mapped_only`（署名のとおり）、`mapped_host_only`、`mapped_host_elements`、`mapped_host_warning`、`push_mapped_host_warning`、非公開の `mapped_block`。先頭の `//!` は範囲の警告の全体を述べ、W0406 の塊を後から足せる形にした |
| `crates/benitoite/src/typeck/scope/warnings_mapped_tests.rs`（追加） | +263 −0 | lib の試験 6 件（第3節） |
| `crates/benitoite/src/typeck/scope/mod.rs` | +1 −0 | `pub(crate) mod warnings;` |
| `crates/benitoite/src/typeck/mod.rs` | +2 −0 | `pub(crate) use scope::warnings as scope_warnings;`（名前解決から使う。第5節の 1） |
| `crates/benitoite/src/resolve/scope.rs` | +18 −3 | `effect_arguments`・`type_scope`（二つの枝）の正規化の成功の後に `mapped_host_warnings` を呼ぶ。非公開の `Resolver::mapped_host_warnings` を新設 |
| `crates/benitoite/src/typeck/checked_args.rs` | +33 −0 | `check_scope` の Host・Endpoint・Request で `mapped_host_pattern` を呼ぶ。非公開の `mapped_host_pattern` を新設 |
| `crates/benitoite/tests/cli_process.rs` | +62 −0 | `mapped_host_warning_is_reported_once_and_denied_only_on_request`（第2節） |
| `crates/benitoite/skill/references/diagnostics.md` | +12 −0（生成物） | `cargo run -p benitoite --example gen_skill` で作り直した。W0405 の節だけが増えた（`bundle.rs` は変わらない） |
| golden | 7 件追加 | 第6節 |

### 1.3 判定と Lean の対応

判定は文字列の接頭辞でなく、解析済みの `IpPattern` の数値で行う。

| Rust | Lean（`formal/Benitoite/Release/Refinement/MappedHostPatterns.lean`） | 対応のさせ方 |
|---|---|---|
| `mapped_block()`（`IpPattern::cidr(V6(0xffff << 32), 96)`） | `mappedBlock` | 同じ値 |
| `mapped_only(&HostPattern)` | `HostPattern.MappedOnly`（IP の腕は `IPPattern.MappedOnly` = `WF ∧ Canonical ∧ mappedBlock.Covers p`、名前の腕は `False`） | `WF`・`Canonical` は `IpPattern` の構築子（`exact`・`cidr`。欄は非公開）が保つので、残る `Covers` を `IpPattern::covers`（族の一致と閉区間の包含）で判定する |
| `mapped_host_only(&RangeExpr)` | `RangeExpr.MappedHostOnly`（`hostPattern?` が host と endpoint の host の条件を返す） | endpoint のポートの整形式は `PortRange::new` が保つ。Top・パス・起点付き・secrets は成り立たない |

## 2. 出す位置と golden・試験の対応

元指定の位置は、範囲の角括弧では host の文字列の要素、動的な条件では pattern の引数である。

| 位置 | 出す場所 | 通常（終了 0） | 昇格（`--deny-warnings`、終了 2） | lib の試験 |
|---|---|---|---|---|
| effect の範囲引数（`uses Http.Connect["::ffff:192.0.2.1", 443]`。範囲パラメータを含む群の閉じた要素、ファイルの `uses`、関数型の `uses` を含む） | `resolve/scope.rs` の `effect_arguments` | `warnings/w0405-effect` | `warnings/w0405-effect-denied` | `warnings_point_at_each_original_specification`・`one_warning_for_each_original_element` |
| 値型の範囲（`Http.RequestIn["::ffff:192.0.2.0/120", 443]`。型の別名の本体を含む） | `resolve/scope.rs` の `type_scope` | `warnings/w0405-type` | `warnings/w0405-type-denied` | 同上 |
| 動的な条件の定数（`Scope.checkHost`・`Scope.checkEndpoint`・`Http.checkRequestIn` の pattern。リテラルと定数） | `typeck/checked_args.rs` の `check_scope` | `warnings/w0405-dynamic`（定数を経た形。補助の位置 `constant declared here`） | `warnings/w0405-dynamic-denied` | `warnings_point_at_each_original_specification`・`constant_patterns_show_their_declarations` |

各 golden は `.diag.json`（JSON の診断）と `.text.stderr`（文章の形）を持つ。

- JSON の一件: `cli_process::mapped_host_warning_is_reported_once_and_denied_only_on_request` が、`check --report=json` の単一の報告（通常は `status: ok`・`complete: true`・終了 0、昇格は `status: checkError`・`complete: false`・終了 2、`schemaVersion` は 1 のまま、`diagnostics` は W0405 の一件で欄 `data` を持たない）と、`--diagnostics=json` の JSON Lines（一行）を確かめる（D70）。
- 依存の中の抑制: `packages/mapped-host-dependency`。依存 `Hostkit` の `Hosts.bnt` に三種の元指定を全て置き、入口に effect の元指定を一つ置いた。示されるのは入口の一件だけである。抑制は既存の `pipeline::append_stage`（主な位置が依存のパッケージ・設定・標準のソースにある警告を除く）による。標準ライブラリには射影形だけの pattern が無いので、標準の抑制は既存の `pipeline` の試験（`warnings_are_kept_until_the_last_reached_stage_and_prelude_warnings_are_removed`）の仕組みに依る。
- 同じ元指定に一度: `one_warning_for_each_original_element` が、別名を三つの引数と結果で使い、関数型の `uses` と関数の `uses` に同じ三つの原子の群を書き、関数を二度渡して呼んでも、射影形のリテラル 13 個に対して W0405 がちょうど 13 件（同じ位置に二件なし）であることを確かめる。重複は `push_mapped_host_warning` が主な位置の一致で除く。

## 3. Lean の例と lib の試験の対応

| Lean の例 | lib の試験（`typeck::scope::warnings::mapped_tests::`） |
|---|---|
| 成り立つ: `::ffff:192.0.2.1`・同じ意味の `/128`・`::ffff:192.0.2.0/120`（と `::ffff:0.0.0.0/96` 自身） | `lean_text_examples_match_the_mapped_only_judgement`（`parse_pattern_text(Kind::Host, _)` で読み、`mapped_only` と `mapped_host_only` の両方が真） |
| 成り立たない: `::/0`・`::fffe:0:0/95`・`192.0.2.1`・`::c000:201`、解析が拒否する `::ffff:0.0.0.0/95`、ホスト名 | 同上（偽、または解析が `None`）。接頭辞の判定を捕まえるため `::ffff:0:0:0/96`（文字列は `::ffff:` で始まるが射影形の区間の外）が偽であることも足した |
| 数値の例: 射影形の完全一致・`/96`・`/97` は成り立ち、`::fffe:0:0/95` は成り立たない | `lean_numeric_examples_and_constructor_invariants` |
| 三条件の独立性: host bits の残る `/97`（整形式でない）、`/128` の CIDR（正規形でない）、`::/0`（覆われない）、逆転したポートの endpoint | 同上。Rust は前の二つを作れないので、`IpPattern::cidr` が `/97` を拒否し `/128` を完全一致へそろえること、`::/0` が偽、`PortRange::new(5, 3)` が拒否されること、全ポートの `/96` の endpoint が真であることを確かめる |
| 判定は受理を変えない（`scopePattern_typed`・`not_refuted`） | 第2節の位置の試験は、警告の付く全ての入力で誤りが 0 件であることを先に確かめる |

## 4. 検査

### 4.1 局所の試験

| コマンド（m1macmini の作業木） | 終了 | 外側の時間 | 結果 |
|---|---:|---:|---|
| `cargo test -p benitoite --lib typeck::scope::warnings`（1 回目） | 101 | 約 1 分（ビルドを含む） | 5 件失敗。試験の入力の誤り（関数型の構文、正規形でない `::ffff:0:0/95`、範囲パラメータの別名の E0410、定数の補助の位置の期待）を直した |
| 同（3 回目） | 0 | 約 1 分 | 6 件成功 |
| `BENITOITE_BLESS=1 cargo test -p benitoite --test golden` | 0 | 2 分 16 秒（03:58:17〜04:00:33） | 2 件成功（作り直しの内容は第6節） |
| `cargo run -q -p benitoite --example gen_skill` | 0 | 約 1 分 | `skill/references/diagnostics.md` だけが変わった |
| `cargo test -p benitoite --test cli_process mapped_host`・`--test checked_args`・`--test desugar_export export_known_scope_failures` | 0 | 約 3 分 | 1・11・1 件成功（既存の射影形の入力が誤りの一覧を変えないこと） |

足した試験は test-audit の作成時の関門に従った。lib の試験の持ち主の境界は判定（`warnings.rs`）と三つの出す場所で、名前解決・型検査の本物の入口（`typeck::test_support::check_files`）を通す。文章の形と昇格の注記は golden、単一の報告の欄と JSON Lines は実 CLI の試験に置き、同じ事柄を二か所で重ねていない。

### 4.2 作業末の work

先に同じ指定で `--dry-run` を付け、選択を確かめた（fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally。`stop` なし）。

```sh
bash scripts/check.sh --level work --base e73bf34d05060dc8e42308af118ecc1945db3006 \
  --test golden --test cli_process --test package_command --test scope_annotations
```

| 回 | HEAD | 終了 | 外側の時間 | 結果 |
|---|---|---:|---:|---|
| 1 | `2cbdb2c2a`（途中のコミット） | 0 | 6 分 3 秒（04:02:07〜04:08:10） | fmt・clippy（lint_default）成功、lib 2,162 件成功（ignored 34）、`cli_process` 47・`golden` 2・`package_command` 16・`scope_annotations` 20 件成功、source_rules・skill_generated（生成 Skill の差なし）・spec_tally 成功 |

この後の変更は本記録だけである。途中のコミットは本記録と合わせて一つのコミットにまとめた。まとめたコミットの木は、本記録を除いて `2cbdb2c2a` の木と同じである。

## 5. 推す案で進めた点と計画からのずれ

1. **effect と値型の W0405 を名前解決の段で出した。** 範囲の角括弧の host の文字列を解析して正規化するのは名前解決（`resolve/scope.rs` の `normalize`）で、ここは全ての角括弧を一度ずつ訪ね、元の要素の位置を持つ。型検査は閉じた範囲をノードの表（`resolved.scopes`）から読むだけで、要素の位置も、範囲パラメータを含む群の閉じた要素も持たない。判定と組み立ては署名どおり `typeck/scope/warnings.rs` に置き、`typeck/mod.rs` が `scope_warnings` の名で crate の中へ再公開した（名前解決から型検査のモジュールを呼ぶ依存が一つ増える）。
2. **範囲の角括弧の主な位置は host の文字列の要素とした。** endpoint のポートを含めない。群の略記では原子ごとの host の要素が別の元指定なので、要素ごとに一件になる。
3. **動的な条件では、呼び出しの pattern の引数を主な位置にし、定数を経たときは定数の宣言を補助の位置に示した。** E0459〜E0462 と同じ `origin_labels` を使う。同じ定数を二つの呼び出しに渡せば、呼び出しごとに一件になる（呼び出しの引数を元指定とした）。
4. **注記の末尾を「no target can match this pattern」とした。** 案の「no request can use this pattern」は、`Scope.checkHost`・`Scope.checkEndpoint` では要求を扱わないので当てはまらない。
5. **動的な条件の W0405 は、同じ呼び出しの E0460・E0462 などと独立に出す。** pattern が解析でき、射影形だけを表すなら出す。pattern が未知・解析できない（E0459）ときは出さない（D69 の「未知へ広げず」）。
6. **範囲パラメータを一つ持つ別名への endpoint の閉じた範囲（`type Endpoint[range E: endpoint] = Http.RequestIn[E]` の `Endpoint["::ffff:192.0.2.1", 80]`）は試験に入れていない。** 開始版はこの形を型検査で E0410（型引数の数）として拒否する（J-R60-5 の R60.18 の対象）。`type_scope` の別名の枝にも W0405 を出す呼び出しを置いたので、R60.18 の後はその枝で出る見込みである（未確認）。
7. **重複の除去は、診断の一覧の中の同じ主な位置の W0405 を探す線形の走査にした。** W0405 は少数であり、名前解決の `Resolver` と型検査の `Decls` に欄を足さずに済む。

## 6. 書き直した・足した `.diag.json`

`BENITOITE_BLESS=1` の作り直しの差分を全件読んだ。既存の `.diag.json` 544 件は、作り直しの前後で SHA-256 が全て同じだった（書き直し 0 件。符号・件数・位置・文言の変化 0 件）。足した 7 件は新しい入力である。既存の golden・統合テストの符号の列に変化はなく、受理の変化は 0 件である。

作り直しの実行は、この単位と無関係な環境に依る出力 6 件（`concurrency/c12-deadlock.stdout`・`c12-group-released.stdout`、`modules/f18_directory.stderr`・`f18_hello.stderr`・`f18_implicit_shebang.stderr`、`patterns/todo195-decision-tree-budget.diag.json`）を消した。これらは採らずに `git checkout` で戻した。

| パス（`crates/benitoite/testdata/`） | 旧 | 新の大きさ | 新の SHA-256 |
|---|---|---:|---|
| `packages/mapped-host-dependency.diag.json` | なし | 560 | `4b91111eb1f3b44fa7d0d7d284f843948655c3de182ea866ede5cb151983992b` |
| `warnings/w0405-dynamic-denied.diag.json` | なし | 771 | `8786b78523f3b5ab8835cac71d94eb2c1266c72e117c6e6c40c9db6f168bbf85` |
| `warnings/w0405-dynamic.diag.json` | なし | 708 | `d75ac37ce7969d89b9eaae79f416b8517450be9505ab9362bff00c44815b3cfa` |
| `warnings/w0405-effect-denied.diag.json` | なし | 601 | `9eb109f04db419b153d6ab7619331c98c394d252bfb6214535998bbd6b212cf8` |
| `warnings/w0405-effect.diag.json` | なし | 545 | `445469fee8b991d4b49af263c7fd5a3d42fedd818322ed1efe646743e41e88a5` |
| `warnings/w0405-type-denied.diag.json` | なし | 599 | `7b9d0f9c36f6002ac6515a69980e2d161da56223ba89b4dde69847a6edf1df61` |
| `warnings/w0405-type.diag.json` | なし | 543 | `2f3a2767b5bc3aa633e3701aa6c2d1cbb2c67466b63ec143e7699f358e27b398` |

## 7. 申し送り

- R60.10（W0406）: `typeck/scope/warnings.rs` は W0405 の塊（見出しのコメント `// ---- W0405: ... ----` から試験の `mod mapped_tests` の前まで）だけを持つ。W0406 の塊と試験の `mod` は別に足せる。`typeck/scope/mod.rs` は `pub(crate) mod warnings;`、`typeck/mod.rs` は `scope_warnings` の再公開の 2 行だけを足した。
- R60.22（設計書）: 02-10「警告の扱い」に W0405 の出す位置・主な位置・一件にする規則・昇格を、01-07「閉じた範囲引数」に警告の存在を書く。用語集に「IPv4 射影の IPv6」の英語の語（IPv4-mapped IPv6 address）を足すかは D10。
- V10: DET-R16 の入力表の呼び名を「TODO-309 の警告 W0405」に正す（detail.md 第2節）。実 CLI の候補は第2節の golden の入力と `cli_process` の試験の入力である。
- K10・R60.21: 足した golden 7 件のうち `--deny-warnings` の 3 件は、比較の corpus で W0405 による除外になる。既定の設定の 4 件は受理される。
- 既存の試験 `checked_args`・`desugar_export`・`scope_annotations`・`l32_http_client`・`runtime_builtins` の射影形の入力は、誤りだけを数えるか、pattern を関数の引数で渡すので、期待を変えていない。

## 8. 作業の外側の時間

約 35 分（03:44〜04:19。読み込み・実装・m1macmini でのビルドと試験・記録を含む）。work の検査は 6 分 3 秒、golden の作り直しは 2 分 16 秒だった。見込み（60〜75 分）の内である。

m1macmini に残したもの: 作業木 `~/src/benitoite-m014/r609`（ブランチ `m014/r60.09`、`target/` を含む）、`repo` の参照 `m014/r60.09-base`、bundle `r609-base.bundle`・`r609-wip.bundle`、記録 `r609-warm.log`・`r609-t1.log`・`r609-bless.log`・`r609-work.log`・`r609-diag-before.sha`・`r609-diag-after.sha`。ほかの作業木は変えていない。
