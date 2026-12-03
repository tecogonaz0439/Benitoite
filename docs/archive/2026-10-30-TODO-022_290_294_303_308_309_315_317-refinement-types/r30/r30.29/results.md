# R30.29 依存の境界と組込み構成の結果

## 基準と変更範囲

- B_WORK と確認時の HEAD: `16b5f2b8c08b2cccd798d2fbb8ef4bb141ea96c9`。
- R30 の開始: `46f3ff1ea104039c1a1cb777f94b91e864ab0f91`。
- 作業場所: `<repo>`。ブランチは依頼の `m014/r30.29`。git の書き込み操作は行っていない。
- 変更したファイル: 本ファイル（新規）だけ。処理系のソースとテストの増減はいずれも0行である。
- 読んだ指示: AGENTS.md の実装の規約とテストの運用、detail.md 第5.0節、units.md の冒頭と群 D・E への参照、units-de.md の R30.29、signatures.md 第4.2節。R30.29 が名指しする Lean の定義・試験の完全名・途中の検査・変更対象のソースファイルはない。
- `private/AGENTS.md` は存在しなかった。

依頼の写しは R30.29 を units.md の節としているが、現在の units.md は群 D・E を units-de.md に分けている。units-de.md の R30.29 の目的・完了条件・依存・見込みは写しと一致している。取りまとめの補足に従い、work は実行せず、指定された局所の検査と lib 全件を実行する。

## 完了条件

### 中核から実行時・外部への依存

実行したコマンド:

```sh
grep -rnE 'crate::(runtime|external|builtins|cli|vm|bytecode|refinterp)' crates/benitoite/src/types crates/benitoite/src/proof
```

標準出力・標準エラーともに0行、終了コード1（該当なし）。完了条件は済みである。現在の types・proof 全体を検索しているので、R30 の追加行も含む。

### R30 の追加行の数値変換

R30 の開始から現在の HEAD まで、次のコマンドを実行した。

```sh
git diff 46f3ff1ea104039c1a1cb777f94b91e864ab0f91 HEAD -- crates/benitoite/src | grep -E '^\+.*\bas (usize|u64|i64)\b'
```

出力は0行、終了コード1（該当なし）。理由を付ける対象の行はない。完了条件は済みである。`try_from` への修正もない。

補助の確認として、同じ diff を Python の正規表現でも照合した。出力の全行は次のとおりである。

```text
^\+.*\bas (usize|u64|i64)\b: 0 行
^\+.*\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b: 0 行
```

### 範囲の表の番号と32ビット幅

次のコマンドで型の定義と登録・参照の処理を確認した。

```sh
rg -n -A 7 -B 2 'fn count' crates/benitoite/src/bytecode/codegen
sed -n '1638,1698p' crates/benitoite/src/bytecode/codegen/emit.rs
sed -n '1038,1084p' crates/benitoite/src/vm/dispatch.rs
sed -n '345,364p' crates/benitoite/src/bytecode/program.rs
```

該当する定義と処理の行:

```rust
// src/bytecode/codegen/state.rs:14–15
pub(super) fn count(n: usize) -> CgResult<u32> {
    u32::try_from(n).map_err(|_| internal("table size exceeds 32 bits"))

// src/bytecode/codegen/emit.rs:1653–1660
let index = if let Some(i) = self.out.ranges.iter().position(|r| r == closed) {
    count(i)?
} else {
    let i = count(self.out.ranges.len())?;
    self.out.ranges.push(closed.clone());
    i
};
let k = self.constant(ConstDesc::Int(i64::from(index)))?;

// src/vm/dispatch.rs:1065–1074
let index = u32::try_from(*index)
    .map_err(|_| missing("range value index is out of bounds"))?;
program
    .ranges
    .get(
        usize::try_from(index)
            .map_err(|_| missing("range value index overflow"))?,
    )
    .cloned()
    .ok_or_else(|| missing("range value index is out of bounds"))?

// src/bytecode/program.rs:357–358（CompiledProgram の欄）
/// 隠れた整数の範囲の値が指す、閉じた範囲の式の表。
pub ranges: Vec<crate::types::scope::expr::RangeExpr>,
```

登録時の `index` は、戻り値の型が `u32` である `count` の結果なので `u32` である。新規登録と既存の要素の再利用の両方でこの検査を通る。VM で読む `index` も `u32::try_from` の結果なので `u32` である。符号付きの負数と u32 の上限を超える値は内部の誤りとなる。

signatures.md 第4.2節どおり、番号を運ぶ定数と `Value::Int` の保存形式は `i64` である。u32 の番号を `i64::from` で保存するので全値が収まり、表を参照するときは `usize::try_from` と `get` で変換と範囲を検査する。これらは32ビットの usize でも切り捨てを生じない。表そのものは指定どおり `Vec<RangeExpr>` であり、別の番号の構造体はない。番号の型・上限・失敗時の処理の確認は済みである。32ビット対象のビルド・実行は未実施であり、この結果は上記の型と変換の監査である。

## 共通の指示9の grep

実行したコマンド:

```sh
git diff 16b5f2b8c08b2cccd798d2fbb8ef4bb141ea96c9 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

出力は0行、終了コード1（該当なし）。本単位ではソースを変えておらず、試験のモジュールの内外ともに理由を付ける行はない。

## test-audit の作成時の関門

テストの追加・変更・削除はない。SKILL.md の四つの問いと今回の答えを記す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

   今回の確認対象は、中核の依存の境界、範囲の表の番号の上限、整数変換での切り捨てがないことである。指定の grep と型・変換の監査で確かめる。新しいテストは作らない。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

   types・proof に指定の実行時・外部の参照を足すと依存の grep に現れる。R30 の差分に対象の数値変換を足すと差分の grep に現れる。これらの確認結果を本ファイルに記録する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

   ビルドや動作のテストだけでは依存の方向や変換の根拠は判定できないため、本単位の指定した監査で確かめる。ソースの字面を探すだけの恒久的なテストは足さない。表の形の試験の追加行もない。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

   要しない。本番のコードとテストの差し込み口は変えていない。

## 局所の検査

Cargo のコマンドは `rtk proxy` 経由で実行し、生の出力を確認した。rtk の hook が未設定という通知は検査の診断ではないため、下の Cargo の出力の抜粋から除いている。

| コマンド | 結果 | 出力の行 |
|---|---|---|
| `cargo build -p benitoite --all-targets` | 済み、終了コード0 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 23s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 済み、終了コード0 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 20.01s`` |
| `cargo fmt --all -- --check` | 済み、終了コード0 | Cargo の出力なし。書式の修正は不要だった。 |

追加の確認として `git diff --check` は出力0行、終了コード0であった。

最後に `cargo test -p benitoite --lib` を一度実行した。終了コードは101であり、全件成功とは扱わない。件数を示す出力は次のとおりである。

```text
running 2111 tests
test result: FAILED. 2072 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 96.89s
error: test failed, to rerun pass `-p benitoite --lib`
```

失敗は次の6件だけであり、すべて依頼にある **sandbox の既知の失敗** である。各失敗で確認した誤りの出力も併記する。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
called `Result::unwrap()` on an `Err` value: Failure { kind: 7, reason: "Operation not permitted (os error 1)" }
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

既知の6件以外の失敗は0件である。33件は既存の無視された試験であり、本単位で ignore を足していない。lib 全件では `bytecode::codegen::tests::corpus_prototype_entries_use_only_parameters` の60秒超過の通知も出たが、最終出力は次のとおり成功した。

```text
test bytecode::codegen::tests::corpus_prototype_entries_use_only_parameters ... ok
```

どのコマンドも20分を超えていない。新しい試験はないため、新規の10秒超の試験に関する判断は対象外である。

## 計画からのずれと申し送り

units.md から units-de.md への配置の変更以外に、単位の完了条件の変更はない。ソースと署名は変えていないため、受理の範囲や版の外として止める処理の追加・変更もない。

取りまとめの補足に従い、`scripts/check.sh --level work` は取りまとめが実行する。HTTP の6件は sandbox の外での確認を取りまとめへ申し送る。32ビット対象での実ビルドや他の Cargo 構成の検査は、この単位の指定された局所の検査に含めていない。

## 取りまとめの確かめと work

取りまとめ（Claude）が監査の記録を読んだ。work は別機で走らせた: `scripts/check.sh --level work --base 16b5f2b8c08b2cccd798d2fbb8ef4bb141ea96c9`。変わったのは文書一つで、自動の選択は「nothing to check: only documents changed」、終了 0 だった。32 ビットの対象の実際のビルドは R30 の範囲の外である（組込み向けの構成は docs/todo の TODO-263〜265）。
