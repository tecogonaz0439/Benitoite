# R10a.07 の結果

2026-11-10。型検査の出力 `TypeckOutput` に篩の義務・証明の手数・生成判定関数・record の篩の 4 欄と、その欄が持つ型を足した。範囲変数を置いてよい場所の不変条件は、J-R10a-5 の案 A（開いた範囲を型と IR で持ち、実行の段へは呼出し元の具体化で閉じて渡す）に合わせて三つの文書コメントを改めた。コードの振る舞いは変えず、テストは足していない。

## 1. 基準と変えたファイル

- B_WORK: `187efe30dd8906c80eb4d5f82eaeb3609fd4fee2`
- ブランチ: `m014/r10a.07`
- 変えたファイル: 5（ソース 4、この記録 1）。ソースのうち `typeck/mod.rs` だけが型と欄の追加であり、`types/` の 3 ファイルは文書コメントだけを変えた。

| ファイル | 内容 |
|---|---|
| `crates/benitoite/src/typeck/mod.rs` | `RefineOutcome`・`OutCtxEntry`・`ProofSteps`・`TesterInfo` を足し、`TypeckOutput` に 4 欄を足した。`Reason`・`NodeId`・`Span`・`refine` の import を足した |
| `crates/benitoite/src/types/builtin.rs` | `RangeIndex` の文書コメントと `vars_in` の注記（文書コメントだけ） |
| `crates/benitoite/src/types/mod.rs` | `Ty` の文書コメントと `Ty::indices_valid` の注記（文書コメントだけ） |
| `crates/benitoite/src/types/signature.rs` | 冒頭のモジュールの文書コメント（文書コメントだけ） |
| この記録 | `r10a/r10a.07/results.md`（新規） |

signatures.md の署名（名前・欄・導出・引数）は変えていない。`typeck/mod.rs` の 4 型は signatures.md 第4節・第5節・第8節の欄のままである。`ProofSteps` と `TesterInfo` の導出は signatures.md に指定が無いので、どちらも `Clone, Copy, PartialEq, Eq, Debug` とした（`Span` が `Ord` を持たないため `Ord` は付けない）。

## 2. 足した型と欄

`crates/benitoite/src/typeck/mod.rs` の `TypeckOutput` の直前に 4 型を置いた。

```rust
#[derive(Clone, PartialEq, Debug)]
pub struct RefineOutcome {
    pub def: BindingId,
    pub from: Ty,
    pub to: Ty,
    pub reason: Reason,
    pub ctx: Vec<OutCtxEntry>,
}
#[derive(Clone, PartialEq, Debug)]
pub enum OutCtxEntry {
    Binding { binding: BindingId, ty: Ty },
    Arg { call: NodeId, index: u32, ty: Ty },
    Fact(refine::Pred),
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ProofSteps { pub value: u64, pub span: Span }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TesterInfo { pub data: BindingId, pub constructor: BindingId }
```

`RefineOutcome` の文書コメントには、`TypeckOutput` の「表に書く型は型変数を含まない」という不変条件を保つため、推論の中の義務（`infer::RefineObligation`）の型を確定してから写すことを書いた。`OutCtxEntry` の各欄にも `///` のコメントを置き、`Fact` はこの段が作らず篩の判定を受け持つ段が作ることを書いた。

`TypeckOutput` に足した欄は次の 4 つである。

```rust
pub refine_obligations: Vec<RefineOutcome>,
pub proof_steps: BindingMap<ProofSteps>,
pub testers: BindingMap<TesterInfo>,
pub record_refinements: BindingMap<refine::Pred>,
```

### 2.1 `TypeckOutput` を作る箇所

`TypeckOutput` の構造体の式（欄を並べる形）は定義の 1 箇所だけで、値を作る箇所はすべて `TypeckOutput::default()` である。`#[derive(Default)]` が新しい 4 欄も空の値（`Vec::new`・`BindingMap::new` と同じ既定）で初期化するので、呼び出し側は直していない。

| 箇所 | 数 | 直し方 |
|---|---:|---|
| `crates/benitoite/src/typeck/decls.rs:141` の `out: TypeckOutput::default()` | 1 | 直さない（導出した `Default` が空の値を入れる） |
| `crates/benitoite/src/typeck/test_support.rs` の `TypeckOutput::default()`（25・33・205・212 行） | 4 | 直さない（同上） |
| 構造体の式で欄をすべて並べる箇所 | 0 | — |

合計 5 箇所であり、いずれも `Default` を通る。欄を埋める処理は後の単位に残した。

## 3. 改めた三つのコメント

### 3.1 `crates/benitoite/src/types/builtin.rs`

`RangeIndex` の文書コメントの前:

```text
/// 型の添字。範囲の変数は標準署名の内部だけで使う（02-05「型とエフェクトの表現」）。
```

後:

```text
/// 型の添字。範囲変数を置いてよいのは、標準署名と、範囲パラメータを宣言した利用者の関数・
/// 型の別名の内側だけである（設計書 02-05「型とエフェクトの表現」）。呼び出しの具体化の後に
/// 残ってよいのは呼出し元が宣言した範囲パラメータの変数だけで、実行の段へは呼出し元の具体化で
/// 閉じた範囲だけを渡す。
```

`vars_in` の注記の前:

```text
/// 署名内の変数の番号が、宣言した範囲の個数より小さいかを調べる。
/// 確定したプログラムには個数 0 を用いる。
```

後:

```text
/// 範囲変数の番号が、その宣言が置いた範囲の個数より小さいかを調べる。
/// 範囲変数を置いてよいのは、標準署名と、範囲パラメータを宣言した利用者の関数・型の別名の
/// 内側だけである（設計書 02-05「型とエフェクトの表現」）。呼び出しの具体化の後に残ってよいのは
/// 呼出し元が宣言した範囲パラメータの変数だけなので、実行の段へ渡す型では個数 0 を用いて
/// 範囲が閉じていることを検査する。
```

### 3.2 `crates/benitoite/src/types/mod.rs`

`Ty` の文書コメントの前:

```text
/// 型と標準署名の内部表現。確定したプログラムの添字に範囲変数は置かない。
```

後:

```text
/// 型と標準署名の内部表現。範囲変数を置いてよいのは、標準署名と、範囲パラメータを宣言した
/// 利用者の関数・型の別名の内側だけである（設計書 02-05「型とエフェクトの表現」）。呼び出しの
/// 具体化の後に残ってよいのは呼出し元が宣言した範囲パラメータの変数だけで、実行の段へは
/// 呼出し元の具体化で閉じた範囲だけを渡す。
```

`Ty::indices_valid` の注記の前:

```text
/// 範囲変数を許すのは標準署名の宣言した個数の内側だけである。
```

後:

```text
/// 範囲変数を許すのは、標準署名と、範囲パラメータを宣言した利用者の関数・型の別名が
/// 宣言した個数の内側だけである（設計書 02-05「型とエフェクトの表現」）。呼び出しの具体化の
/// 後に残ってよいのは、呼出し元が宣言した範囲パラメータの変数だけである。
```

`Ty::indices_valid` の本体は変えていない。

### 3.3 `crates/benitoite/src/types/signature.rs`

冒頭の前:

```text
//! 標準署名の範囲の個数・種類・対象の位置と具体化の許容
//! （設計書 02-05「型とエフェクトの表現」）。利用者の型／行パラメータとは別に扱う。
```

後:

```text
//! 標準署名の範囲の個数・種類・対象の位置と具体化の許容
//! （設計書 02-05「型とエフェクトの表現」）。利用者の型／行パラメータとは別に扱うが、
//! 範囲パラメータだけは例外であり、利用者の関数・型の別名が宣言したものも標準署名の範囲と
//! 同じ表に載せる（同じ具体化の経路を使うため）。範囲変数を置いてよいのは、標準署名と、
//! 範囲パラメータを宣言した利用者の関数・型の別名の内側だけである。呼び出しの具体化の後に
//! 残ってよいのは呼出し元が宣言した範囲パラメータの変数だけで、実行の段へは呼出し元の
//! 具体化で閉じた範囲だけを渡す。
```

## 4. 途中の検査

すべてリポジトリの根（`<repo>`）で実行した。

| コマンド | 終了状態 | 主な出力 |
|---|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 50.15s`` |
| `cargo test -p benitoite --lib typeck::` | 0 | `test result: ok. 227 passed; 0 failed; 1 ignored; 0 measured; 1199 filtered out; finished in 39.20s` |
| `grep -n '標準署名の内部だけ' crates/benitoite/src/types/builtin.rs` | 1 | 0 行（一致なし） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 警告なし（``Finished `dev` profile ... in 6.70s``） |
| `cargo fmt --all -- --check` | 0 | 差分なし（整形はしていない） |
| `git diff 187efe30dd8906c80eb4d5f82eaeb3609fd4fee2 -- crates/benitoite \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` | 1 | 0 行（一致なし） |

`typeck::` の件数は R10a.06 の取り込み後と同じ 227 件成功・0 件失敗・1 件 ignored であり、振る舞いを変えていないことと合う。テストは足していない。

## 5. 計画からのずれと申し送り

### 5.1 ずれ

1. **`ProofSteps`・`TesterInfo` の導出は signatures.md に指定が無い。** どちらも `Clone, Copy, PartialEq, Eq, Debug` とした。`Span` が `Ord` を持たないので `ProofSteps` には `Ord` を付けず、`TesterInfo` は `BindingId` が `Ord` を持つが、対になる `ProofSteps` と揃えて `Ord` を付けない。署名の名前・欄は変えていない。
2. **`typeck/mod.rs` の import を 4 つ足した。** `NodeId`・`Span`（`crate::base`）、`Reason`（`crate::typeck::infer`）、`refine`（`crate::types`）である。型の定義に必要な分だけで、既存の import は消していない。

### 5.2 申し送り

- 範囲変数の不変条件を述べるコメントのうち、依頼で名指しされた三つ以外に、次の 3 箇所が同じ前提のままで残っている。この単位では触っていない。
  - `crates/benitoite/src/types/mod.rs` の `EffectName::indices_valid` の注記「署名の内部だけに範囲変数を許し」。
  - `crates/benitoite/src/types/builtin.rs` の `RangeIndex::var` の注記「標準署名の中の範囲変数」と、`RangeIndex::instantiate` の注記「呼び出し側は具体化後の `vars_in(0)` を検査する」。後者は、開いた範囲を型と IR で持つ案 A では、実行の段へ渡す時点の条件に読み替える必要がある（signatures.md 第4節）。
  - `crates/benitoite/src/types/signature.rs` の `RangeSignature` の注記「認定した標準署名だけが持つ範囲の情報」と、`crates/benitoite/src/typeck/mod.rs` の `range_signatures` の欄の注記「認定した標準宣言の範囲」。利用者の範囲パラメータを同じ表へ載せる単位で直す。
- 後の単位へ: `TypeckOutput` の 4 欄は空のままである。`refine_obligations` は推論の中の `Constraint::Refine` を確定してから写す単位（signatures.md 第5節の「出力への写し」）が、`proof_steps`・`testers`・`record_refinements` はそれぞれの宣言・record の単位が埋める。値の文脈の `Fact` を作る単位も別である。

## 作業末の検査（取りまとめ）

| 項目 | 値 |
|---|---|
| コマンド | `scripts/check.sh --level work --base 187efe30dd8906c80eb4d5f82eaeb3609fd4fee2 --test golden`（dry-run で選択を確かめた後、macOS の `/usr/bin/time -l` を付けて一度） |
| 選んだ単位 | fmt・lint_default・lib_default・tests_related（golden）・source_rules・skill_generated・spec_tally |
| 終了状態 | 0（selected checks passed）。lib 1,405 件成功・22 件 ignored、golden 2 件成功 |
| 外側の時間・最大常駐量 | 165.30 秒・2,529,214,464 バイト |
| ヒープの検査 | 対象外。`typeck/mod.rs` と `types/` の文書コメントだけを変え、07-03「四水準の責任と例外」の例外の行に当たらない |
