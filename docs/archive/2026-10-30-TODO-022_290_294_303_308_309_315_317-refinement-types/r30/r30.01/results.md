# R30.01 実装結果

2026-11-17。作業場所は `<repo>`。基準のコミットは `8f6126ee066c6b376dca5b9da1521d018a281350` であり、開始時の `git log -1 --format='%H %s'` の出力は次のとおりであった。

```text
8f6126ee066c6b376dca5b9da1521d018a281350 R10b: name the remote machine generically in the moved effort rows
```

## 変更したファイルと実装の範囲

| ファイル（リポジトリの根から） | 変更 |
|---|---|
| `crates/benitoite/src/types/scope.rs` | `pub mod expr;`、`Path::from_parts`・`join`、`PathPattern::at_base` を追加 |
| `crates/benitoite/src/types/scope/expr.rs`（新規） | 固定署名の4型と、種類・起点・被覆・解決・表示・環境の構築・所属の判定を追加 |
| `crates/benitoite/src/types/scope/expr/tests.rs`（新規） | 完了条件6件と、環境ありの所属・種類と起点・表示の3件を追加 |
| 本書（新規） | コマンド、出力、試験の表の行、監査と申し送りを記録 |

既存の読者は変更していない。`RangeExpr::covers` は Lean の `RangeExpr.Covers` の順で判定し、起点を解決せずに名前で比較する。`resolve` は未束縛を `None` として返し、secrets の未指定と明示の空一覧を区別する。`PathEnv::new` は5起点の語と secrets の各パターンを検査する。`SnapshotMem` の環境の整形式性は、非公開の欄とこの構築時の検査で保つ。

## 完了条件の確認

以下は、すべて `<repo>` で `rtk proxy` を前に付け、出力を加工せずに実行した。各コマンドの終了コードは0である。「済み」は、完全名の試験を一件ずつ実行して確認した項目を表す。

### 被覆の表: 済み

```sh
cargo test -p benitoite --lib -- --exact types::scope::expr::tests::covers_follows_lean_range_expr_covers
```

```text
test types::scope::expr::tests::covers_follows_lean_range_expr_covers ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1993 filtered out; finished in 0.00s
```

表は20行である。各行のソースコメントに Lean の定理名または定義の腕を記した。

| 行の名前 | 比較する形 | 期待値 |
|---|---|---|
| `top_based` | Top → 起点付き | true |
| `top_secrets` | Top → secrets | true |
| `top_absolute` | Top → 絶対形 | true |
| `absolute_tree_exact` | 絶対形の木 → その内側の exact | true |
| `absolute_exact_tree` | 絶対形の exact → 木 | false |
| `absolute_path_host` | 絶対形のパス → ホスト | false |
| `same_base_tree_exact` | root の木 → root の内側の exact | true |
| `same_base_exact_tree` | root の exact → root の木 | false |
| `root_cwd_tree` | root の木 → cwd の同じ幹の木 | false |
| `root_cwd_exact` | root の木 → cwd の内側の exact | false |
| `home_root` | home の木 → root の同じ幹の木 | false |
| `root_home` | root の木 → home の同じ幹の木 | false |
| `secrets_secrets` | secrets → secrets | true |
| `secrets_based` | secrets → 起点付き | false |
| `based_secrets` | 起点付き → secrets | false |
| `absolute_based` | 絶対形 → 起点付き | false |
| `based_absolute` | 起点付き → 絶対形 | false |
| `based_top` | 起点付き → Top | false |
| `secrets_top` | secrets → Top | false |
| `absolute_top` | 絶対形の木 → Top | false |

### 起点をまたがない被覆: 済み

```sh
cargo test -p benitoite --lib -- --exact types::scope::expr::tests::covers_never_crosses_bases
```

```text
test types::scope::expr::tests::covers_never_crosses_bases ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1993 filtered out; finished in 0.00s
```

行は `{Root, Cwd, Home, Work, Tmp}` の全25順序対である。幹は全て `data`、種類は木とする。同じ起点の5対だけ true、異なる起点の20対は全て false（O165・DET-R08）。

### 被覆の反射性と推移性: 済み

```sh
cargo test -p benitoite --lib -- --exact types::scope::expr::tests::covers_is_reflexive_and_transitive
```

```text
test types::scope::expr::tests::covers_is_reflexive_and_transitive ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1993 filtered out; finished in 0.00s
```

入力は28式である。Top・secrets・ホストの木と exact の4式と、パスの `/**`・`/data/**`・`/data/a`・`/other` を絶対形および5起点にした24式からなる。`Covers.refl` と `covers_top_iff` を各式で、`Covers.trans` を全21,952三つ組で確かめた。

### 解決: 済み

```sh
cargo test -p benitoite --lib -- --exact types::scope::expr::tests::resolve_follows_lean
```

```text
test types::scope::expr::tests::resolve_follows_lean ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1993 filtered out; finished in 0.00s
```

範囲の表は14行である。各行に Lean の `RangeExpr.resolve`・`PathEnv.lookup`・`PathPattern.atBase` の対応する腕を記した。

| 行の名前 | 入力と期待値 |
|---|---|
| `absolute` | 絶対形 `/data/a` はそのまま単一原子 |
| `top` | Top は Top 一原子 |
| `root_tree` | root `/sandbox` と `data/**` → `/sandbox/data/**` |
| `cwd_exact` | cwd `/sandbox/project` と `data/a` → `/sandbox/project/data/a` |
| `home` | home `/users/reader` と `notes/**` → `/users/reader/notes/**` |
| `work` | work `/work` と `out` → `/work/out` |
| `tmp` | tmp `/tmp` と `cache/**` → `/tmp/cache/**` |
| `empty_stem_exact` | cwd と空の exact → cwd の exact |
| `empty_stem_tree` | cwd と空の木 → cwd の木 |
| `work_unbound` | 未束縛の work → None |
| `tmp_unbound` | 未束縛の tmp → None |
| `secrets_unbound` | 未指定の secrets → None |
| `secrets_empty` | 明示の空一覧 → Some(空一覧) |
| `secrets_bound` | `/private/**` と `/key` → 同じ順の絶対形2原子 |

対象の表は6行である。絶対パス、cwd からの空列、cwd からの `data/a`、home からの空列、home からの `notes`、絶対ホストを確認した。Lean の `TargetInput.resolve` は全ての腕で `some` を返すため、固定署名どおり Rust では対象を直接返す。この関数に拒否の腕はない。

### 環境なしの所属: 済み

```sh
cargo test -p benitoite --lib -- --exact types::scope::expr::tests::snapshot_member_without_env_accepts_only_absolute
```

```text
test types::scope::expr::tests::snapshot_member_without_env_accepts_only_absolute ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1993 filtered out; finished in 0.00s
```

表は7行である。`absolute_path`・`absolute_host`・`top` は true、`outside`・`top_wrong_kind`・`based`・`secrets` は false。各行に Lean の `SnapshotMem.none` の腕を記した。

### 不正な環境の拒否: 済み

```sh
cargo test -p benitoite --lib -- --exact types::scope::expr::tests::path_env_rejects_invalid_words
```

```text
test types::scope::expr::tests::path_env_rejects_invalid_words ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1993 filtered out; finished in 0.00s
```

受理の行は、空列の根、`日本語` と `*` の要素列、基準に `*` を含む整形式の環境である。拒否する要素は空・`.`・`..`・`a/b`・逆斜線を含む語・NUL を含む語の6種類である。`from_parts` の6行、5起点それぞれに不正な語を置く30行で `InvalidScope::Path` を確認した。secrets では、この6種類と `a*b` を exact・tree の両方に置く14行で `InvalidScope::PathPattern` を確認した。不正なパターンは一覧の2番目に置き、先頭だけの検査では通らないようにした。対応する定義は `PathEnv.Valid`・`PathWordWF`・`PathPartWF`・`PathPattern.WF` である。

## 固定署名の残りの契約の確認

次の3件も完全名で一件ずつ実行し、終了コード0を確認した。

```sh
cargo test -p benitoite --lib -- --exact types::scope::expr::tests::snapshot_member_with_env_follows_lean
cargo test -p benitoite --lib -- --exact types::scope::expr::tests::expression_kinds_and_bases_follow_lean
cargo test -p benitoite --lib -- --exact types::scope::expr::tests::suffix_keeps_bases_and_quotes_language_literals
```

各コマンドの出力は次のとおりである。

```text
test types::scope::expr::tests::snapshot_member_with_env_follows_lean ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1993 filtered out; finished in 0.00s
test types::scope::expr::tests::expression_kinds_and_bases_follow_lean ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1993 filtered out; finished in 0.00s
test types::scope::expr::tests::suffix_keeps_bases_and_quotes_language_literals ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1993 filtered out; finished in 0.00s
```

環境ありの所属の表は11行である。`based_member`・`secrets_tree`・`secrets_exact`・`absolute` は true、`unresolved_stem`・`wrong_kind`・`unbound`・`secrets_unbound`・`secrets_empty`・`secrets_outside`・`top_wrong_kind` は false。各行は `SnapshotMem.some` と `RangeExpr.Mem` に対応する。

種類と起点の表は、絶対パス・Top・絶対ホスト・root の条件・secrets の5式に対して3種類全てを確認する。Top は全種類、パスと root と secrets は Path だけ、ホストは Host だけを受ける。対象の起点は絶対 endpoint が None、相対形が Cwd、home 形が Home の3行である。

表示の表は9行である。Top の空接尾辞、絶対形の既存書式、root・cwd・home・work・tmp の明示、secrets、補間開始・引用符・改行のエスケープを確認する。root の表示が絶対形の表示と異なることも確認した。

## test-audit の作成時の関門

以下の問いは `.claude/skills/test-audit/SKILL.md` の文のままである。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   新しい公開 API が返す被覆の真偽、解決の成功・未束縛と内容、環境の構築の成功・拒否、環境の有無ごとの所属、種類・起点・表示を守る。被覆と解決を独立に確認し、異なる起点を静的に同一視しないことを守る。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   起点の比較を落とす、Top の腕を絶対形どうしに限る、exact と tree を取り違える、未束縛を空一覧にする、cwd と home を取り違える、対象の種類の検査を落とす、secrets の先頭だけを見る、環境の一つの欄を検査し忘れる、`/` を含む要素を受ける、root の表示を省く、文字列の引用処理を通さない、といった退行で失敗する。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存の `scope/tests.rs` は絶対形の原子を扱い、今回の起点・環境・未指定の secrets に届かない。新しい API 自身を境界に、完了条件ごとの表を置いた。他の層には試験を追加していない。原子の内部の所属と被覆は既存の本物の API を使い、起点付きの準備と環境の準備を共有した。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。公開 API は固定署名だけである。不正な語の試験では子の試験モジュールから非公開の欄を組み立て、公開の `PathEnv::new` の拒否を確認する。本番に試験用の入口やフラグを追加していない。

既存の試験の削除・無視・期待の変更はない。新規の試験は9件で、深い入れ子や長いリストを使わない。追加試験を含む範囲モジュール24件は0.01秒、完全名の各試験は0.00秒であり、10秒を超える長い試験の扱いは不要と判断した。gc-stress で大きさを下げる試験はない。

本番コードは239行増（`scope.rs` 28行、`expr.rs` 211行）、試験コードは599行増である。削除した行はない。既存の試験を削除する候補の探索は、この単位の範囲に含めていない。

## 途中と局所の検査

途中の検査は次のとおりである。

```sh
cargo test -p benitoite --lib types::scope
```

```text
test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 1970 filtered out; finished in 0.01s
```

局所の検査では次の順に build・clippy・fmt を実行した。いずれも終了コードは0である。

```sh
cargo build -p benitoite --all-targets
```

```text
Finished `dev` profile [unoptimized + debuginfo] target(s) in 53.65s
```

```sh
cargo clippy -p benitoite --all-targets -- -D warnings
```

```text
Finished `dev` profile [unoptimized + debuginfo] target(s) in 20.40s
```

```sh
cargo fmt --all -- --check
```

fmt は診断の出力なし、終了コード0であった。実装後に `cargo fmt --all` を一度実行してから検査した。

局所の検査の最後に、lib 全件を一度実行した。終了コードは101であった。

```sh
cargo test -p benitoite --lib
```

```text
running 1994 tests
test result: FAILED. 1955 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 90.58s
```

失敗は次の6件だけであり、全て **sandbox の既知の失敗** である。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

先頭の4件は次の同じ誤りを出力した。

```text
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
```

最後の2件は次の同じ誤りを出力した。

```text
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

これらは既存の HTTP の試験がソケットを作る箇所での失敗である。既知の6件以外の失敗はなく、追加した9件も全て成功した。既存の33件の無視指定は変更していない。この単位で実行したコマンドに20分を超えたものはない。

差分の空白の検査（`git diff --check`）は出力なし、終了コード0であった。未追跡の新規ファイル3つも、末尾の空白と最終改行を別途確認した。

## 共通指示9の差分の検査

```sh
git diff 8f6126ee066c6b376dca5b9da1521d018a281350 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力の該当行は0行、grep の終了コードは1であった。本番・試験ともに該当する追加行はない。git の未追跡の新規ファイルは通常の `git diff` に含まれないため、次も実行した。

```sh
rg -n '\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|unsafe|todo!\(' crates/benitoite/src/types/scope/expr.rs crates/benitoite/src/types/scope/expr/tests.rs
```

こちらも該当行は0行、終了コードは1であった。

## 計画からのずれと申し送り

- units.md の R30.01 にある基準は `46f3ff1ea` であり、今回の依頼の基準と異なる。取りまとめからの補足を優先し、本書と差分の検査には `8f6126ee066c6b376dca5b9da1521d018a281350` を使った。計画の文書は変更していない。
- 固定署名および指定された Lean の判定を変える必要はなかった。`TargetInput::resolve` の戻り値は固定署名のままであり、Lean の全腕が `some` となる内容を直接返す。
- 固定署名の残りの契約を確かめる3件を、完了条件6件に加えた。いずれも同じ公開 API の境界であり、新しい利用者向けの規則を加えるものではない。
- 既存の読者・利用者の書ける形・受理の規則は変更していない。後の単位の未実装形が既存の経路へ流れる接続も追加していないので、新しい「版の外」の停止処理は不要であった。
- `scripts/check.sh --level work`、取り込み前の再検査、R10b の `r10b/sweep/` の `final` は未実施であり、取りまとめの担当である。commit・checkout・branch・stash・reset などの git の書き込み操作は行っていない。
- `private/AGENTS.md` はこの worktree に存在しなかった。ネットワークは使っていない。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読み、`RangeExpr::covers`・`resolve` と `PathEnv::lookup` の場合分けが Lean の `RangeExpr.Covers`（`Atoms.lean`）・`RangeExpr.resolve`・`PathEnv.lookup`（`PathResolution.lean`）と一致することを確かめた。sandbox の外で detail.md 第7.2節の固定集合の work（`scripts/check.sh --level work --base 8f6126ee066c6b376dca5b9da1521d018a281350 --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally --test scoped_calls --test scope_annotations --test runtime_builtins --test refinement_domains --test golden --test declarations --test desugar_export --test coverage_export --test random_programs`）を走らせ、終了 0、外側 302 秒だった。自動の選択（dry-run）にあって固定集合に無い検査の単位は無かった。
