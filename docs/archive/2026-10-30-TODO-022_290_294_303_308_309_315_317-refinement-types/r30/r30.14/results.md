# R30.14 の実装結果

2026-11-17。**未完了。固定署名と clippy の規約の衝突、および At 成功値から射影・拡大への型検査の接続不足で停止した。** 取り込み可能とはしない。

## 基準と作業範囲

- B_WORK: `f2f42b664c9f4cf932f659e31fe3575a31796a1c`。開始時の HEAD と一致し、開始時の差分は空だった。
- git の書き込み操作は行っていない。ネットワーク、依存の取得、`scripts/check.sh --level work` は実行していない。work は依頼どおり取りまとめが行う。
- 依頼文の写しと `detail.md` 第5.0節、`units.md` の冒頭・R30.14、`signatures.md` 第7.1・7.2節の間に、この単位に関わる食い違いは見つからなかった。`private/AGENTS.md` は存在しなかった。
- 場所は `<repo>` を基準とする。以下のソースのパスは `<repo>/crates/benitoite/` からの相対パスである。

| 変えたファイル | 理由と内容 |
|---|---|
| `src/builtins/funcs/scope/at.rs` | 仮の組込み本体を置き換えた。`AtPrepare` の解析・形成の検査、`checkAt` の解決・所属の順序、九欄の保存、絶対パスの一欄への格納を実装した。本番の項目の `#[cfg(test)]` を外し、順序の表の試験を加えた。 |
| `src/builtins/funcs/scope/bases.rs` | `read_path_bases`・専用の `option_payload`・`CtorTag` の import の `#[cfg(test)]` を外した。六欄を検査して固定した環境を読み戻す本体は変更していない。 |
| `src/types/scope/text/tests.rs` | 実装前にホストの解析を Lean と照合する51行の表を追加した。解析器の本体は変更していない。 |
| `tests/scoped_calls/at.rs`（新規） | 八つの完了条件を本番の型検査・脱糖・コンパイル・検証器・実行で確かめる試験を置いた。実行できた行は Direct・Request の両モードを通す。 |
| `tests/scoped_calls.rs` | 新しい試験を `include!` で読み、依頼の完全名を保った。 |
| 本ファイル（新規） | 実行結果と停止理由を記録した。 |

`scope.rs` の宣言表は変えていない。R30.13 が既に `builtins/funcs/mod.rs` の表の末尾へ `scope::at::DECLS` を登録しているため、重ねて登録しない。固定署名・公開の組込みの署名・受理の規則は変更していない。読者の追随の許可で追加変更した本番ファイルはない。

## 停止理由と申し送り

### 固定署名と clippy

`src/builtins/funcs/scope/at.rs` の `check_at` は固定署名どおり `Result<Target, AtDetail>` を返す。局所の検査で次を再現した。

```text
error: the `Err`-variant returned from this function is very large
91 | ) -> Result<Target, AtDetail> {
   |      ^^^^^^^^^^^^^^^^^^^^^^^^ the `Err`-variant is at least 368 bytes
```

`cargo clippy -p benitoite --all-targets -- -D warnings` は `clippy::result_large_err` 一件で失敗する。`AtDetail` の欄と戻り値は固定されており、`Box<AtDetail>` などへの変更は署名の変更になる。AGENTS.md の「`#[allow]` を書いてよい箇所」にも、この lint の許可はない。署名の変更か明示の lint の例外かを取りまとめが決める必要がある。独断でどちらも加えていない。

### At の成功値から射影・拡大への接続

`at_resolves_pattern_from_root_and_target_from_cwd` などで、次の形が実行の前に拒否される。

```benitoite
import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.Process
function main() -> Result[Unit, String] uses Process.Environment
 bind bases <- Process.pathBases()
 bind checked <- Scope.checkPathInAt(bases: bases, pattern: "data/**", path: "a")
 return match checked with
 case Result.Ok(value) -> Result.Error(Scope.pathInValue(path: value))
 case Result.Error(_) -> Result.Error("At failed")
 end match
end function
```

```text
E0401: expected `Scope.PathIn`, found `Scope.PathIn["{root}/data/**"]`
```

読み取りで確認した箇所は次のとおりである。

- `src/typeck/scope/local.rs` の `ScopeDeclaration::CheckPathAt` の腕は、旧検査の由来の規則に At を加えず `None` を返す。
- `src/typeck/scoped_calls.rs` の `requires_top` は、由来が `Unknown` または `Exceeded` の射影・拡大に Top を要求する。`resolve_selected` の同名の欄の処理がその型制約を加える。
- 同ファイルの `absolute_index` / `candidate` は、起点付き・secrets が旧経路へ来ると明示の内部エラーにする。拡大の試験では E0401 と `non-absolute range reached absolute scope analysis` の三件を併せて再現した。

七つの統合試験はこの接続で失敗する。拒否された試験の実行時の結果を確認済みとはしない。単なる読み取り表現の追随に加え、At の成功値に対して旧来の「未知の由来は Top」の規則をどう適用するかの判断が必要である。取りまとめの「型検査の受理の規則を、単位の節が名指しした形の外で変える必要が出たら、止めて報告する」に従い、型検査の変更へ進まず再現を残した。既存の絶対形・未知の由来の受理を広げる変更は加えていない。

R30.14 の完了条件を満たすには、この接続をこの単位で扱う範囲と、Lean の受理との対応を取りまとめが確定する必要がある。失敗する試験は削除・ignore・期待の変更で回避していない。

### その他の申し送り

- 起点の未束縛を cwd や `/` で代用せず、`Unbound(Home/Work)`、secrets は `SecretsUnbound` とする。空の secrets は動的条件の失敗として区別する。
- 静的添字の検査は実装し、単体の表で `StaticIndex` を確かめた。型検査に遮られた統合の同名項目は未達である。
- `AtError.save` の解析前・解析後・解決後と元の全文を区別した。長い元入力の保存も検査する。
- 追加の誤りの構成子はない。範囲列の個数が一つでない場合と、path の検査から非 path が返った不整合は、明示の `Stop::Internal` とする。
- 本番の `#[cfg(test)]` を外したため、後の単位で解除する項目は残していない。`AtOriginal::Pattern` の dead_code は、文字列の解析結果を既存の `Pattern` 表現へそろえて判定することで解決した。構成子を限定する許可を途中で尋ねたが、その許可は不要になった。`#[allow(dead_code)]` は追加していない。
- 再帰の型検査・型変換の関数は変更していない。実行時の公開の木の走査・確保は既存の明示の `Vec` を使う。
- 新しい試験は深い入れ子や長いリストを追加していない。長い文字列は10,000文字であり、単体試験は短時間で終了した。既存の公開の木の長い一覧は、既存の gc-stress の大きさの切替を保った。

## test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   ホストの表は `parseHostPatternText` と同じ受理・正規化を、At の単体の表は `AtPrepare`・`checkAt` の最初の失敗と保存する九欄を守る。統合の八件は、固定した PathBases・型の添字・本番の範囲の受け渡し・格納した絶対パス・射影・拡大の接続を守る。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   `*.` と `**.` の取り違え、全数字ラベルを DNS 名へ戻す変更、非正規 IP/CIDR の補正、解析・解決の順の逆転、未束縛の home を cwd で埋める変更、空一覧と未指定の混同、静的添字の省略、保存値の切詰め、相対パスをそのまま格納する変更、同じ起点の拡大の失敗である。今回の七件は、At の値を射影・拡大へ渡せない既存の接続不足を実際に捕まえた。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存のホストの文字列の表は受理一行と拒否一行で、今回指定された境界を覆わない。既存の `public_tree_follows_lean_detail_public_tree` は保存済みの構造の公開値への写しを検査し、判定順や保存前の入力の選択を検査しない。組込みの単体の表は型・脱糖・実行への接続を通らないため、統合の試験には独立の役割がある。統合の準備と実行は `at_support` にまとめた。受理・拒否の境界は表にまとめ、既存の試験は削除していない。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。固定署名の `check_at`、既存の `HostPattern::parse`、公開の pipeline と `RunEnv` / `RunInput` を使う。PathBases の固定値は本番の入力の欄から渡し、組込みの内部への試験専用の注入は加えていない。

消した試験はない。既存の試験と期待は保持した。10秒を超える新規の試験はなく、長い試験への分類は不要である。

## 実行した検査と完了条件

以下は最終のソースに対して実行したコマンドと、その出力の行である。成功した各完全名には `test result: ok. 1 passed` が出た。失敗を未実施や成功へ読み替えていない。

### host

```sh
cargo test -p benitoite --lib -- --exact types::scope::text::tests::host_pattern_text_follows_lean
```

```text
test types::scope::text::tests::host_pattern_text_follows_lean ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2066 filtered out; finished in 0.00s
```

終了状態: `0`。コマンドの経過時間: 15.54秒。

### order

```sh
cargo test -p benitoite --lib -- --exact builtins::funcs::scope::at::tests::check_at_follows_lean_order
```

```text
test builtins::funcs::scope::at::tests::check_at_follows_lean_order ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2066 filtered out; finished in 0.00s
```

終了状態: `0`。コマンドの経過時間: 0.13秒。

### at_resolves_pattern_from_root_and_target_from_cwd

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_resolves_pattern_from_root_and_target_from_cwd
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.10s
```

終了状態: `101`。コマンドの経過時間: 6.67秒。E0401 により型検査で失敗し、実行には未到達である。

### at_home_target_uses_fixed_home

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_home_target_uses_fixed_home
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.07s
```

終了状態: `101`。コマンドの経過時間: 0.18秒。E0401 により型検査で失敗し、実行には未到達である。

### at_projection_returns_resolved_absolute_path

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_projection_returns_resolved_absolute_path
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.07s
```

終了状態: `101`。コマンドの経過時間: 0.18秒。E0401 により型検査で失敗し、実行には未到達である。

### at_unbound_work_is_error

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_unbound_work_is_error
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.07s
```

終了状態: `101`。コマンドの経過時間: 0.19秒。E0401 により型検査で失敗し、実行には未到達である。

### at_unbound_home_is_error

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_unbound_home_is_error
```

```text
test at_unbound_home_is_error ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.22s
```

終了状態: `0`。コマンドの経過時間: 0.35秒。

### at_secrets_unbound_and_bound

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_secrets_unbound_and_bound
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.07s
```

終了状態: `101`。コマンドの経過時間: 0.18秒。E0401 により型検査で失敗し、実行には未到達である。

### at_static_index_failure

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_static_index_failure
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.07s
```

終了状態: `101`。コマンドの経過時間: 0.18秒。E0401 により型検査で失敗し、実行には未到達である。

### at_value_widens_within_same_base_and_to_top

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_value_widens_within_same_base_and_to_top
```

```text
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.07s
```

終了状態: `101`。コマンドの経過時間: 0.18秒。E0401 により型検査で失敗し、実行には未到達である。同時に `non-absolute range reached absolute scope analysis` の内部診断三件が出た。

### build

```sh
cargo build -p benitoite --all-targets
```

```text
Finished `dev` profile [unoptimized + debuginfo] target(s) in 26.17s
```

終了状態: `0`。コマンドの経過時間: 26.26秒。

### clippy

```sh
cargo clippy -p benitoite --all-targets -- -D warnings
```

```text
error: the `Err`-variant returned from this function is very large
91 | ) -> Result<Target, AtDetail> {
   |      ^^^^^^^^^^^^^^^^^^^^^^^^ the `Err`-variant is at least 368 bytes
error: could not compile `benitoite` (lib) due to 1 previous error
error: could not compile `benitoite` (lib test) due to 1 previous error
```

終了状態: `101`。コマンドの経過時間: 10.93秒。

### fmt

```sh
cargo fmt --all -- --check
```

終了状態: `0`。コマンドの経過時間: 3.9秒。標準出力・標準エラー出力は空だった。

### heap

```sh
cargo test -p benitoite --features heap-verify --lib builtins::funcs::scope
```

```text
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 2071 filtered out; finished in 0.11s
```

終了状態: `0`。コマンドの経過時間: 34.23秒。

### gc

```sh
cargo test -p benitoite --features gc-stress --test scoped_calls
```

```text
test result: FAILED. 41 passed; 7 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.80s
```

終了状態: `101`。コマンドの経過時間: 32.47秒。失敗七件は通常構成と同じであり、sandbox の既知の失敗ではない。実際の試験部分は3.80秒だった。

### scope-final

```sh
cargo test -p benitoite --lib builtins::funcs::scope
```

```text
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 2064 filtered out; finished in 0.10s
```

終了状態: `0`。コマンドの経過時間: 0.23秒。

### scoped-final

```sh
cargo test -p benitoite --test scoped_calls
```

```text
test result: FAILED. 41 passed; 7 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.76s
```

終了状態: `101`。コマンドの経過時間: 3.88秒。

### lib-final

```sh
cargo test -p benitoite --lib
```

```text
test result: FAILED. 2028 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 106.41s
```

終了状態: `101`。コマンドの経過時間: 106.54秒。失敗六件は下記の sandbox の既知の失敗だけである。

### lib 全件と sandbox の既知の失敗

途中でも `cargo test -p benitoite --lib` を実行し、次の結果だった。

```text
test result: FAILED. 2028 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 106.75s
```

失敗は `runtime::io::http::tests` の次の六件であり、ソケット操作を禁止する sandbox の既知の失敗である。At の統合試験七件とは別に扱う。

```text
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
```

通常実行される `pipeline::tests::stages_fit_the_measured_stack_*` の五件は成功し、既存の長い五件は ignored のままである。新しく ignore を付けた試験はない。

```text
test pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences ... ignored, long: wide expressions require repeated type and liveness traversal
test pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks ... ignored, long: nested Lazy types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_records ... ignored, long: nested record types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_through_nested_lists ... ignored, long: nested list types and pattern coverage are expensive
test pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns ... ignored, long: nested pattern coverage is expensive
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
```

「lib の全件の失敗0」は sandbox の既知の六件があるため達成していない。sandbox の外での再実行は取りまとめに委ねる。最終の全件実行の集計は上の `lib-final` に記した。

### 表の行の一覧

ホストの表は次の51行である。期待は Lean の `AtInput.lean` の `parseHostPatternText`、`TargetText.lean` の `parseHost` と正規形、`Scope/Domain.lean` の WF と normalize から写した。Lean の再ビルドや、Lean からの新たな表の書き出しは実行していない。定義に長さの上限がない名前も、切り詰めず照合した。

```rust
        // parseHostPatternText / parseHost / NameWordWF: exact と大小文字。
        ("EXAMPLE.com", name(Exact, &["example", "com"])),
        // parseHostPatternText: many の接頭辞を one より先に読む。
        ("**.EXAMPLE.com", name(Many, &["example", "com"])),
        // parseHostPatternText: one。
        ("*.EXAMPLE.com", name(One, &["example", "com"])),
        // parseHostPatternText / parseHost: 短い全数字ラベルは名前。
        ("123", name(Exact, &["123"])),
        // parseHostPatternText / parseHost / FourDigitLabels: 三ラベル。
        ("1.2.3", name(Exact, &["1", "2", "3"])),
        // parseHostPatternText / parseHost / FourDigitLabels: 五ラベル。
        ("1.2.3.4.5", name(Exact, &["1", "2", "3", "4", "5"])),
        // parseHostPatternText / parseHost: one の全数字の幹。
        ("*.1.2.3", name(One, &["1", "2", "3"])),
        // parseHostPatternText / parseHost: many の全数字の幹。
        ("**.123", name(Many, &["123"])),
        // parseHostPatternText / parseHost / parseIPv4: 四ラベルは IP。
        ("192.0.2.1", v4(0xc0000201, None)),
        // parseHostPatternText: one の幹に IP は使えない。
        ("*.192.0.2.1", None),
        // parseHostPatternText: many の幹に IP は使えない。
        ("**.192.0.2.1", None),
        // parseHostPatternText / parseHost / FourDigitLabels: 不正 IP を名前へ戻さない。
        ("999.999.999.999", None),
        // parseHostPatternText / parseHost / parseIPv4: 前置の 0。
        ("192.000.2.1", None),
        // parseHostPatternText / parseHost / NameWordWF: 空ラベル。
        ("bad..pattern", None),
        // parseHostPatternText / parseHost / NameWordWF: 末尾の空ラベル。
        ("example.com.", None),
        // parseHostPatternText / parseHost / NameWordWF: 空文字。
        ("", None),
        // parseHostPatternText / parseHost / NameWordWF: 空の many の幹。
        ("**.", None),
        // parseHostPatternText / parseHost / NameWordWF: 空の one の幹。
        ("*.", None),
        // parseHostPatternText / parseHost / NameWordWF: 接頭辞を重ねない。
        ("**.*.example.com", None),
        // parseHostPatternText / parseHost / NameLabelWF: ラベルの先頭の -。
        ("-example.com", None),
        // parseHostPatternText / parseHost / NameLabelWF: ラベルの末尾の -。
        ("example-.com", None),
        // parseHostPatternText / parseHost: 非 ASCII。
        ("例.example", None),
        // parseHostPatternText / parseHost / NameWordWF: DNS の長さ制限は定義にない。
        (long_label.as_str(), name(Exact, &[long_label.as_str()])),
        // parseHostPatternText / parseHost / NameWordWF: 全体の長さも切り詰めない。
        (
            long_name.as_str(),
            name(Exact, &long_name.split('.').collect::<Vec<_>>()),
        ),
        // parseHostPatternText / parseHost / canonicalV6: 圧縮した正規形。
        ("2001:db8::1", v6(0x20010db8000000000000000000000001, None)),
        // parseHostPatternText / parseHost / canonicalV6: 大文字は補正しない。
        ("2001:DB8::1", None),
        // parseHostPatternText / parseHost / canonicalV6: 非圧縮形は補正しない。
        ("0:0:0:0:0:0:0:1", None),
        // parseHostPatternText / parseHost / canonicalV6: 同長のゼロ列は最初を圧縮。
        ("1::2:0:0:3:4", v6(0x00010000000000020000000000030004, None)),
        // parseHostPatternText / parseHost / canonicalV6: 後の同長列を圧縮した形。
        ("1:0:0:2::3:4", None),
        // parseHostPatternText / parseHost / canonicalV6: mapped の正規形。
        ("::ffff:192.0.2.1", v6(0xffffc0000201, None)),
        // parseHostPatternText / parseHost / canonicalV6: mapped の16進形は拒否。
        ("::ffff:c000:201", None),
        // parseHostPatternText / parseHost / canonicalV6: 非 mapped は16進形。
        ("::c000:201", v6(0xc0000201, None)),
        // parseHostPatternText / parseHost / canonicalV6: 非 mapped の混合表記。
        ("::192.0.2.1", None),
        // parseHostPatternText / HostPattern.WF: CIDR のホスト部が 0。
        ("192.0.2.0/24", v4(0xc0000200, Some(24))),
        // parseHostPatternText / HostPattern.WF: ホスト部を切り下げない。
        ("192.0.2.1/24", None),
        // parseHostPatternText: CIDR の前置の 0。
        ("192.0.2.0/024", None),
        // parseHostPatternText: CIDR の長さは四桁未満。
        ("192.0.2.0/0024", None),
        // parseHostPatternText: 空の prefix。
        ("192.0.2.0/", None),
        // parseHostPatternText: 符号を付けない。
        ("192.0.2.0/+24", None),
        // parseHostPatternText: 区切りは一つ。
        ("192.0.2.0/24/24", None),
        // parseHostPatternText: 名前の CIDR はない。
        ("example.com/24", None),
        // parseHostPatternText / CIDR.WF: IPv4 の上限。
        ("192.0.2.1/33", None),
        // parseHostPatternText / HostPattern.normalize: 最大長を exact にする。
        ("192.0.2.1/32", v4(0xc0000201, None)),
        // parseHostPatternText / CIDR.WF: IPv4 の下限。
        ("0.0.0.0/0", v4(0, Some(0))),
        // parseHostPatternText / CIDR.WF: 長さ 0 でもホスト部を検査。
        ("192.0.2.0/0", None),
        // parseHostPatternText / CIDR.WF: IPv6 のネットワーク。
        (
            "2001:db8::/32",
            v6(0x20010db8000000000000000000000000, Some(32)),
        ),
        // parseHostPatternText / CIDR.WF: IPv6 のホスト部。
        ("2001:db8::1/32", None),
        // parseHostPatternText / HostPattern.normalize: IPv6 の最大長。
        (
            "2001:db8::1/128",
            v6(0x20010db8000000000000000000000001, None),
        ),
        // parseHostPatternText / CIDR.WF: IPv6 の上限。
        ("::/129", None),
        // parseHostPatternText / CIDR.WF: IPv6 の下限。
        ("::/0", v6(0, Some(0))),
        // parseHostPatternText: IPv6 の prefix の前置の 0。
        ("::/00", None),
```

`check_at_follows_lean_order` の表は次の18行であり、全行を通過した。

- `pattern_before_target`
- `target_before_resolution`
- `bound_formation_before_resolution`
- `parsed_pattern_kind`
- `pattern_before_target_base`
- `home_pattern`
- `target_before_bound_base`
- `bound_before_dynamic`
- `secrets_missing`
- `bound_secrets_missing`
- `secrets_empty`
- `dynamic_before_static`
- `static_index`
- `root_and_cwd`
- `fixed_home`
- `secrets_bound`
- `secrets_outside`
- `parsed_based`

表に加え、解析失敗時の九欄、対象の解析失敗時に残る絶対形の pattern、work の未束縛時に保存する解決可能な対象、長い全文を伴う静的添字の失敗の四つを、九欄全体の期待と比較した。

統合の表の行と到達の状況は次のとおりである。

| 試験 | 用意した行 | 最終の実行で到達した範囲 |
|---|---|---|
| root / cwd | `data/**` と `a` → `/project/data/a` | 型検査の E0401 で停止 |
| 固定した home | `{home}/**` と `~/x` → `/fixed-home/x` | 型検査の E0401 で停止 |
| 絶対パスの射影 | `a`、`./a`、`/project/data/a` → 同じ絶対パス | 最初の `a` の型検査で停止。後二行は未実施 |
| 未束縛の work | `{work}/**` と `a` → `Unbound(Work)` | 型検査の E0401 で停止 |
| 未束縛の home | 動的な `/**` と `~/x`、動的な `{home}/x` と `/project/data/x` → ともに `Unbound(Home)` | 二行とも Direct・Request で実行し成功 |
| secrets | 未指定、明示の空一覧、二番目の原子に所属、一覧の外 | 最初の未指定の行の型検査で停止。後三行は未実施 |
| 静的添字 | 動的な `/**` と上限の外、同じ上限の内、pattern の不正、対象の不正 | 最初の上限の外の行の型検査で停止。後三行は未実施 |
| 拡大 | At の `{root}/data/a` を同起点の tree、Top へ拡大し三射影を比較 | E0401 と明示の内部診断三件で停止 |

### 途中の実行と最終の実行の区別

実装前のホストの完全名は最初にも実行し、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2065 filtered out; finished in 0.00s` だった。不一致による停止条件には当たらないことを確認してから、本体を実装した。

途中の `cargo test -p benitoite --lib builtins::funcs::scope` は二件成功、追加直後の順序の完全名も一件成功だった。その後の最終の実行では三件となっている。

統合試験の初回は `AtOriginal::Pattern` の dead_code でビルドが止まった。調査時に限り `cargo --config 'build.warnings="warn"' test -p benitoite --test scoped_calls at_` を一度実行した。この実行は受け入れの証拠には使っていない。試験のスクリプトの欄参照（`detail.failure`）と文字列の連結（`++`）の誤記を修正した後、通常の警告設定へ戻して各完全名と全体を再実行した。最終の検査は上のコマンドどおりであり、警告設定の変更は残していない。

## 共通の指示9の grep

```sh
git diff f2f42b664c9f4cf932f659e31fe3575a31796a1c -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

```diff
+                Path::parse("/project").unwrap(),
+                Path::parse("/project/data").unwrap(),
+            .unwrap()
+            Some(Path::parse("/fixed-home").unwrap()),
+            Some(vec![PathPattern::parse("/project/data/**").unwrap()]),
+        let absolute = |text| RangeExpr::Absolute(Range::Path(PathPattern::parse(text).unwrap()));
+        let based = |base, text| RangeExpr::Based(base, PathPattern::parse(text).unwrap());
+        let host = RangeExpr::Absolute(Range::Host(HostPattern::parse("example.com").unwrap()));
+                    Ok(Target::Path(Path::parse(path).unwrap())),
+                resolved_patterns: Some(vec![Range::Path(PathPattern::parse("/data/**").unwrap())]),
+                resolved_target: Some(Target::Path(Path::parse("/project/data/a").unwrap())),
+                    Path::parse(&target).unwrap()
+                    PathPattern::parse(&format!("/project/{long}/**")).unwrap()
+                resolved_target: Some(Target::Path(Path::parse(&target).unwrap())),
```

一致は14行である。全行が `src/builtins/funcs/scope/at.rs` の `#[cfg(test)] mod tests` の中であり、本番のコードの一致は0行だった。新しい `expect` と列挙された `as` の数値変換はない。

## 行数と計画からのずれ

- 本番の Rust: +153 / -41 行。
- 試験の Rust: +582 / -0 行。

未達は上記の固定署名と clippy の衝突、At の成功値から射影・拡大への接続の七件、および sandbox の外での lib の六件である。失敗を消す変更や、新しい受理の規則、固定署名の変更は加えずに停止した。計画の完了条件を満たした扱いにはしていない。

一つのコマンドが20分を超えた実行はなかった。予定の上端の二倍にも達していない。取りまとめのレビュー・受け入れ、work の実行は未実施であり、担当の完了報告で代用しない。

## 続き（2026-11-18）

**実装と担当環境での指定の検査を完了した。** 失敗していた七件の統合試験は出力の期待を変えずに通り、通常構成と gc-stress の scoped_calls は48件全て成功した。lib 全件の失敗は sandbox の既知の HTTP 六件だけである。sandbox 外での六件の確認と work は取りまとめに委ねる。以下はこの続きの結果であり、前のセッションの記録を保持した。

### 続きの基準と変更

- B_WORK: `19e9051dd7d790914fecdf2ced409913a19059de`。開始時の HEAD はこのコミットであった。開始時の `git status --short` と `git diff <B_WORK> --stat` の出力は空だった。前のセッションの本体・試験・results.md は開始時のファイルに存在したので、それを引き継いだ。「差分が残っている」という依頼文とは、この点で異なった。
- `private/AGENTS.md` は存在しなかった。`units.md` の当該節と `signatures.md` 第7.1・7.2節を読み直し、署名の戻り値が `Result<Target, Box<AtDetail>>` に更新されていることを確認した。依頼文の続きの判断と一致した。
- git の書き込み操作、ネットワーク、依存の取得、`scripts/check.sh --level work` は実行していない。work と sandbox 外の HTTP の六件は取りまとめに委ねる。
- 以下のパスは `<repo>/crates/benitoite/` からの相対パスである。

| 続きで変えたファイル | 理由と内容 |
|---|---|
| `src/builtins/funcs/scope/at.rs` | 固定署名へ追随して `check_at` と誤りを作る補助の戻り値を箱に入れた。保存した九欄と判定順を変えず、既存の比較の期待値も同じ九欄を箱に包んだ。 |
| `src/typeck/scope/local.rs` | At と、At に由来する値だけの明示拡大に、選択した静的添字の節点を保持した。旧 API の拡大、別名、引数、射影の戻り値の由来は変えていない。絶対形の既存の条件を `RangeExpr::Absolute` に包んだ。 |
| `src/typeck/scope/accept.rs` | 既知の範囲と被覆を `RangeExpr` で扱う。At の添字の未確定は `PendingIndex` として区別し、選択後に読み戻す。未確定のまま受理へ来たら `InputStopped(MissingInput)` とし、Top として受理しない。 |
| `src/typeck/scoped_calls.rs` | At が型制約で選んだ添字と、その拡大先の添字を由来に接続した。未知の射影・拡大に対する Top の要求は、At の選択後に読み直す。候補・列・型の具体化・最終の被覆を範囲の式で扱い、起点付き・secrets を絶対形や Top に変換しない。範囲変数が固定の候補を読む経路へ来たら明示の内部診断にする。 |
| `src/typeck/text.rs` | 範囲の式の表示へ追随し、起点を診断に残す。固定の候補を読む経路の内部診断の名前と文言を更新した。 |
| `src/typeck/scoped_calls_tests.rs` | 局所の At 成功値について、射影・拡大の受理四行と、起点違い・絶対形の宛先・未知の射影・未知の拡大の拒否四行を一つの表に加えた。 |
| `src/typeck/scope/accept_tests.rs` | 既存の期待する範囲を `RangeExpr::Absolute` に包み、Top の表記を容器に合わせた。受理・拒否の期待は保持した。 |
| `src/typeck/scope/local_tests.rs` | 同じ絶対形の期待を容器に包み、追加した由来の分類を網羅した。既存の入力と期待の内容は保持した。 |
| `src/typeck/scope/measure.rs` | 既存の測定の拒否候補を同じ絶対形の範囲の式に包んだ。測定は実行していない。 |
| `tests/desugar_export/range_budget.rs` | 必須範囲の読者を新しい容器へ追随させた。絶対形だけを入力する既存の表で、非絶対形や未確定の添字が来たら明示に失敗させる。既存の JSON の期待は変えていない。 |
| `tests/desugar_export/range_sources.rs` | 既存の交換用の読者を `fixed_expr` と、読み取りの失敗を検出する形へ追随させた。出力の期待は変えていない。 |
| `tests/scoped_calls/at.rs` | 既存の七件を、局所解析で由来を認定できる文の右辺で射影する入力へ直した。静的添字の上限は、補助関数の戻り値の注釈から At の結果の束縛の注釈へ移した。八件の名前、出力の期待、受理・拒否の行、両実行モードは保持した。 |
| `r30/r30.14/results.md`（本ファイル） | 前の記録を保持して、この節を追記した。 |

読者の追随の許可と、続きの判断2に従い、上記の型検査と試験の読者を変更した。`bases.rs` の本番の読者、`at.rs` の本番の項目の `#[cfg(test)]` の解除は、前のセッションの状態を保持した。今回、新たに後の単位まで `#[cfg(test)]` を付けて置いた項目はない。`#[allow(dead_code)]`・`#[allow(clippy::result_large_err)]`、新しい `unsafe`・大域の可変状態・`todo!()` はない。固定署名の誤りの構成子の追加はない。

### 試験の入力の修正と受理の範囲

既存の七件が失敗する経路を切り分け、型検査の受理を追加する代わりに、単位の目的の実行時の検査へ到達するように試験の入力を修正した。途中で、解析が辿る位置や関数の結果の由来を追加しなければ進めないと考えて停止を報告したが、units.md 冒頭の「完了条件の入力は、その単位の時点で狙った検査へ届く形にする」に照らし、その判断を修正した。

- 共通の準備は `return Result.Error(match checked with ... Scope.pathInValue(...) ... end match)` という形だった。`scope/lower.rs` の `Lower::expression` と Lean の `Surface/ScopeLower.lean` の `analyzeExpr` は、構築子やリストの内側へ文の記録を作らない。射影を `bind projected <- Scope.pathInValue(path: value)` の右辺へ移し、先に match の表示する結果を束縛してから `Result.Error(rendered)` を返す形にした。期待する出力は変えていない。
- `at_value_widens_within_same_base_and_to_top` は、リストの内側に置いた三つの射影を三つの bind の右辺へ移した。元・同じ起点へ拡大した値・Top へ拡大した値を別々に射影し、従来と同じ三つの絶対パスを `|` でつなぐ出力を確認する。
- `at_static_index_failure` は、動的な二つの入力を局所に束縛し、`bind checked: Result[Scope.PathIn["{root}/allowed/**"], Scope.ScopeError] <- Scope.checkPathInAt(...)` の注釈から上限を選ぶ形にした。前の補助関数の戻り値の注釈と同じ上限であり、pattern は局所の文字列として未知のまま AtCallAdmissible.text を通る。static-index・成功・invalid-pattern・invalid-target の四行と期待値を全て保持した。

利用者の関数の結果や、狭い型の引数だけから由来を作る規則は追加していない。旧 API の拡大の結果の由来、別名、構築子・リストの内側の記録の扱いも変えていない。受理の追加は、依頼の続きの判断2・3が指定した局所の At 成功値の射影と拡大に限定した。At が型制約で選んだ静的添字を用い、同じ起点の範囲の式の被覆と Top への拡大を認め、別の起点・絶対形の宛先・由来不明の値を追加の拒否の行で断る。

開始版の型検査とその読者に新しい八行の表を組み合わせ、最初の受理行が E0401 で失敗することを確認した。この比較では `git show <B_WORK>:<path>` で型検査とその試験の開始版を読み、保存した作業ファイルを一時的に置き換えた。`check_at` の誤りの箱はそのままである。試行の終了後に保存したファイルを全て復元し、最終の検査を実行し直した。git の書き込み操作は用いていない。

### 続きの test-audit の四つの問い

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   通常ソースの型検査の入口で、局所の At 成功値の射影と同じ起点・Top への拡大を受理し、異なる起点・絶対形への置換・由来不明の値を拒否する契約を守る。既存の期待を包み直した試験は、同じ絶対形の受理・拒否・診断・交換の内容を守る。既存の八件の統合試験は、固定した起点、未束縛、secrets、静的添字の検査、保存した絶対パスと射影・拡大を本番の実行までつないで守る。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   At の成功値を未知と誤認する、添字の選択前に Top を強制する、起点を落として他の起点へ拡大する、At を受けるために狭い型の引数全般を既知の由来と見なす、といった変更で失敗する。静的添字の検査を省けば、動的な pattern は満たすが上限から外れる行の期待 static-index に合わなくなる。基準版の型検査と新しい表を組み合わせた試行では、最初の literal projection の受理行が E0401 で失敗した。変更後は八行全てを通った。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   既存の統合試験は、型・脱糖・両実行モードと実行時の結果を確かめるが、由来不明の引数や異なる起点への拡大を拒否する診断を確かめない。追加の拒否を `scoped_calls_tests.rs` の一つの表へまとめ、同じ型検査の入口と既存の `at_call_indices` を使った。統合試験は、局所解析が認定する文の右辺で射影する入力へ直し、本来の実行時の検査まで到達させた。準備は `at_support::checked` にまとめた。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。既存のソースの型検査の入口を用い、診断の有無と E0519 の理由を観測する。`select_index` は本番の型制約の解決から呼ぶ接続であり、試験専用の注入ではない。

消した試験はない。七件の統合試験、既存の拒否の行と ignore の設定を保持した。追加の表は八行（受理四行・拒否四行）で、各行に Lean の定義名を記した。深い入れ子・長いリストは追加していない。追加の一件は一秒未満であり、長い試験への分類は不要である。

| 追加の表の行 | 期待 | 対応する Lean の定義 |
|---|---|---|
| literal projection | 受理 | AtCallAdmissible.mk、RangeExpr.Covers.refl |
| dynamic projection | 受理 | AtCallAdmissible.text、RangeExpr.Covers.refl |
| same base widening | 受理 | RangeExpr.Covers の based の腕 |
| top widening | 受理 | RangeExpr.top_covers |
| different base | E0519、notCovered | RangeExpr.Covers の起点の一致 |
| absolute destination | E0519、notCovered | RangeExpr.Covers の絶対形と起点付きの区別 |
| unknown projection | E0519、unknownSource | projectRule、Required.unknown |
| unknown widening | E0519、unknownSource | projectRule、Required.unknown |

### 続きの検査コマンドと出力

以下は最終のソースに対する実行結果である。終了状態と時間はコマンド全体のものである。`--exact` の各完全名に成功1件が出た。ホストの51行と At の順序の表の行は前の記録と同じである。新しい八行は上の表に列挙した。

#### host

```sh
cargo test -p benitoite --lib -- --exact types::scope::text::tests::host_pattern_text_follows_lean
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.12s
test types::scope::text::tests::host_pattern_text_follows_lean ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2067 filtered out; finished in 0.00s
```

終了状態: `0`。経過時間: 0.19秒。

#### order

```sh
cargo test -p benitoite --lib -- --exact builtins::funcs::scope::at::tests::check_at_follows_lean_order
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test builtins::funcs::scope::at::tests::check_at_follows_lean_order ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2067 filtered out; finished in 0.00s
```

終了状態: `0`。経過時間: 0.13秒。

#### provenance

```sh
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::at_projection_and_widening_preserve_provenance_and_base
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test typeck::scoped_calls_tests::at_projection_and_widening_preserve_provenance_and_base ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2067 filtered out; finished in 0.65s
```

終了状態: `0`。経過時間: 0.78秒。

#### at_resolves_pattern_from_root_and_target_from_cwd

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_resolves_pattern_from_root_and_target_from_cwd
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test at_resolves_pattern_from_root_and_target_from_cwd ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.11s
```

終了状態: `0`。経過時間: 0.24秒。

#### at_home_target_uses_fixed_home

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_home_target_uses_fixed_home
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test at_home_target_uses_fixed_home ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.11s
```

終了状態: `0`。経過時間: 0.24秒。

#### at_projection_returns_resolved_absolute_path

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_projection_returns_resolved_absolute_path
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test at_projection_returns_resolved_absolute_path ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.33s
```

終了状態: `0`。経過時間: 0.45秒。

#### at_unbound_work_is_error

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_unbound_work_is_error
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test at_unbound_work_is_error ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.11s
```

終了状態: `0`。経過時間: 0.24秒。

#### at_unbound_home_is_error

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_unbound_home_is_error
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test at_unbound_home_is_error ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.21s
```

終了状態: `0`。経過時間: 0.34秒。

#### at_secrets_unbound_and_bound

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_secrets_unbound_and_bound
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test at_secrets_unbound_and_bound ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.47s
```

終了状態: `0`。経過時間: 0.61秒。

#### at_static_index_failure

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_static_index_failure
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.09s
test at_static_index_failure ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.57s
```

終了状態: `0`。経過時間: 0.71秒。

#### at_value_widens_within_same_base_and_to_top

```sh
cargo test -p benitoite --test scoped_calls -- --exact at_value_widens_within_same_base_and_to_top
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.08s
test at_value_widens_within_same_base_and_to_top ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.13s
```

終了状態: `0`。経過時間: 0.28秒。

#### build

```sh
cargo build -p benitoite --all-targets
```

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
```

終了状態: `0`。経過時間: 0.18秒。

#### clippy

```sh
cargo clippy -p benitoite --all-targets -- -D warnings
```

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.30s
```

終了状態: `0`。経過時間: 0.4秒。

#### fmt

```sh
cargo fmt --all -- --check
```

標準出力・標準エラー出力は空だった。

終了状態: `0`。経過時間: 3.69秒。

#### heap

```sh
cargo test -p benitoite --features heap-verify --lib builtins::funcs::scope
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 8.58s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 2072 filtered out; finished in 0.11s
```

終了状態: `0`。経過時間: 9.92秒。

#### gc

```sh
cargo test -p benitoite --features gc-stress --test scoped_calls
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 7.97s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.97s
```

終了状態: `0`。経過時間: 12.9秒。

#### scope-final

```sh
cargo test -p benitoite --lib builtins::funcs::scope
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.08s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 2065 filtered out; finished in 0.05s
```

終了状態: `0`。経過時間: 0.18秒。

#### scoped-final

```sh
cargo test -p benitoite --test scoped_calls
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.01s
```

終了状態: `0`。経過時間: 4.15秒。

#### lib-final

```sh
cargo test -p benitoite --lib
```

```text
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.07s
test result: FAILED. 2029 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 103.88s
```

終了状態: `101`。経過時間: 104.01秒。

六件の失敗は、以下の sandbox の既知の失敗だけである。これを失敗0とは記録しない。

#### sandbox の既知の失敗とスタック

```text
test runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once ... FAILED
test runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit ... FAILED
test runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write ... FAILED
test runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry ... FAILED
test runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes ... FAILED
test runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting ... FAILED
```

全てソケットの操作が `Operation not permitted` で断られた。sandbox の外での実行は未実施であり、取りまとめに委ねる。通常実行されるスタックの五件は全て成功し、従来から長い五件は ignored のままである。

```text
test pipeline::tests::stages_fit_the_measured_stack_for_flat_sequences ... ignored, long: wide expressions require repeated type and liveness traversal
test pipeline::tests::stages_fit_the_measured_stack_through_deep_blocks ... ignored, long: nested Lazy types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_for_statement_sequences ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_records ... ignored, long: nested record types require repeated traversal
test pipeline::tests::stages_fit_the_measured_stack_through_guard_fallbacks ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_nested_lists ... ignored, long: nested list types and pattern coverage are expensive
test pipeline::tests::stages_fit_the_measured_stack_through_nested_patterns ... ignored, long: nested pattern coverage is expensive
test pipeline::tests::stages_fit_the_measured_stack_through_deep_operators ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_recursive_types ... ok
test pipeline::tests::stages_fit_the_measured_stack_through_deep_branches ... ok
```

#### 開始版での退行の確認

```sh
cargo test -p benitoite --lib -- --exact typeck::scoped_calls_tests::at_projection_and_widening_preserve_provenance_and_base
```

```text
literal projection: [
            E0401,
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2067 filtered out; finished in 0.12s
```

終了状態: `101`。経過時間: 27.1秒。型検査の変更前に At の局所の成功値が射影できないことを検出した。保存したファイルの復元後の成功は上の provenance に記した。

### 続きのソース差分の grep

```sh
git diff 19e9051dd7d790914fecdf2ced409913a19059de -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は次の4行である。

```diff
+    RangeExpr::Absolute(Range::Path(PathPattern::parse(pattern).unwrap()))
+    assert_eq!(analysis.selected_ranges(unknown).unwrap(), [RangeExpr::TOP]);
+            assert_eq!(result.selected_ranges(call).unwrap(), [RangeExpr::TOP]);
+        PathPattern::parse("/data/**").unwrap(),
```

最初の3行は `scope/accept_tests.rs`、最後の1行は試験のモジュールから読む `scope/measure.rs` である。全て試験のモジュール内であり、同じ絶対形の期待を範囲の式の容器に包んだ行である。試験のモジュールの外の追加はない。`.expect(` と対象の `as` の数値変換の追加は0行である。

### 続きの集計と申し送り

- B_WORK との差分（本ファイルを除く）は、本番のコードが追加215行・削除123行（差引き+92行）、試験が追加178行・削除40行（差引き+138行）である。`at.rs` は試験のモジュールの前後で分け、`scope/measure.rs` は試験に数えた。
- 計画からの調整は、上記の統合試験の入力の配置と上限の注釈の位置、および許可された型検査・読者の追随である。名前・出力の期待・受理と拒否の行を保持し、処理系の内部を試験の代わりにしていない。新たに残した未実装の本番の仮の本体はない。
- 七件の期待を変えずに通常構成・gc-stress の両方で成功した。各統合試験は Direct と Request の両方を通す。未知の由来を一般に受ける規則、異なる起点の同一視、未束縛の起点の代用は追加していない。
- この担当の sandbox では lib 全件の失敗0は達成できず、既知の HTTP 六件が残る。sandbox 外での六件と、取りまとめが行う work・受け入れは未実施である。それ以外の指定された完了条件・局所の検査は上の出力のとおり成功した。
- 一つのコマンドが20分を超えた実行はない。測定・形式化の再ビルド・依存の更新・コミット・取り込みは行っていない。

## 取りまとめの確かめと work

取りまとめ（Claude）が差分を読んだ。At の成功値は由来の分かる検査済みの値として静的な添字を持ち、射影と拡大は範囲の式の被覆（起点の違う範囲は覆わない）で判定する。由来の分からない値の射影・拡大は今までどおり Top だけを受ける。コミット `19e9051dd`（署名の直し）は、取りまとめの手順の誤りで、この単位の一回目のセッションの途中の差分も含めて記録した。既存の統合試験の入力は、射影を `bind` の右辺へ、上限の注釈を At の結果の束縛へ移した。由来の解析が追える形に合わせたもので、式の中で直接射影する形を追えない点が Lean より狭いかは、群 B のレビューで確かめる。sandbox の外で、統合テストの全てを含む自動の選択の work（`scripts/check.sh --level work --base f2f42b664c9f4cf932f659e31fe3575a31796a1c`）を走らせ、終了 0、外側 617 秒だった。
