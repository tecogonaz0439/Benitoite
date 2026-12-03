# R20.05 証明書と NNF のデータ

2026-11-13。基準 B_WORK は `3d74a5a17425f63552d1b6d91babf2d7f5a10aec`、ブランチは `m014/r20.05`。`<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしておらず、読むだけの `git log`・`git diff`・`git status` だけを使った。コミットと取り込みは取りまとめが行う。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/proof/certificate.rs`（新規 1230 行） | 第4節の型（`RefIx`・`CertIx`・`EqIx`・`Linear`・`LinearStep`・`EqualityMode`・`EqNode`・`BuiltinLemma`・`PreparedLeaf`・`RefutationNode`・`CertificateNode`・`CertificateTree`）と、第7節の `Malformation`・`CheckFailure`。`CertificateTree` の `new`・`push_refutation`・`push_certificate`・`push_equality`・`set_root`・`root`・`refutation`・`certificate`・`equality`・`from_parts`・`node_count` と、非公開の木の規則の検査。完了条件の 3 件のテスト |
| `crates/benitoite/src/proof/nnf.rs`（新規 187 行） | 第10.2節の型（`NnfIx`・`NnfNode`・`NnfArena`）と `new`・`push`・`get`・`len`・`truncate`、および `len` の対の `is_empty`。局所の検査のための 1 件のテスト |
| `crates/benitoite/src/proof/mod.rs`（2 行を追加） | `pub mod certificate;` と `pub mod nnf;` を足した |

触ったファイルはこの 3 ファイルだけである。署名の既存の欄・構成子・関数の引数と戻り値は変えていない。追加した公開の項目は `NnfArena::is_empty` 一つで、これは `clippy::len_without_is_empty` の対になる O(1) の読み出しである（「計画からのずれと申し送り」の 2）。`CertificateNode` に置いた `#[allow(clippy::large_enum_variant)]` は処置その1で消し、`Substitute` の三つの欄を `Box` にした（同 1、末尾の「処置その1（2026-11-13）」）。

## 実装の概要

- 型は signatures.md 第4節・第7節・第10.2節の欄・構成子・派生のとおりに置いた。`Term`・`Pred`・`Sort`・`ConName` は `crate::types::refine` から読み、`proof` から `typeck` へは依存していない。
- `CertificateTree` は署名のとおり四つの欄（三つの配列と根）だけを持つ。節ごとの参照の印は、`from_parts` と `set_root` の検査の中で局所の `Vec<bool>` として持つ（署名の欄を増やさないため）。
- 木の規則は次のとおりに検査する。(1) 同じ配列の子は親の番号より小さい（`ForwardChild`）。(2) 配列をまたぐ参照は相手の配列の範囲内（`CrossReferenceOutOfRange`）。(3) 節ごとの印で、一つの節を二度参照したら `SharedChild`。(4) 根の番号が証明書の配列の範囲外なら `MissingRoot`。(5) 根以外の全ての節が一度だけ参照されていれば、参照が全て子から親へ向かうので根から届く（届かなければ `UnreachableNode`）。
- `push_*` は足す節の範囲で決まる規則（自分の参照・後ろの参照・一つの節の中の二度の参照・配列をまたぐ範囲）を検査し、`create(Cleanup::StackEntry)` で節の生成と後始末を予約する。根を決めた後の追加は `UnreachableNode` で断る。
- `from_parts` と `set_root` は `validate` を共有し、反証・証明書・等号の順に全節を `Phase::Input` の `Operation::Node` と参照ごとの `Operation::Edge` で数えながら、上の規則の全てを検査する。`set_root` が全てを検査し直すので、`push_*` の後に根を決めた木と `from_parts` が受けた木の受理・拒否は同じ規則で決まる。`from_parts` は失敗したら木を返さない。
- `NnfArena::push` は一節点を `Operation::Node`、`truncate` は戻す節ごとに `Operation::Element` を、その操作の直前に数える。節の後始末の予約は呼ぶ側の取り消しの記録が持つ（signatures.md 第10.2節の `truncate` の説明）。

## 完了条件の結果

各完全名の実行では `running 1 test` と `test ... ok` も出力された。次の表は `test result` の行を写したものである。

| # | 完了条件の完全名 | 実行したコマンド | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---|---:|---:|
| 1 | `proof::certificate::tests::tree_rules_reject_malformed_arrays` | `cargo test -p benitoite --lib -- --exact proof::certificate::tests::tree_rules_reject_malformed_arrays` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 0.00s` | 0 | 0.16 秒 |
| 2 | `proof::certificate::tests::constructor_counts_match_lean` | `cargo test -p benitoite --lib -- --exact proof::certificate::tests::constructor_counts_match_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 0.00s` | 0 | 0.15 秒 |
| 3 | `proof::certificate::tests::long_chain_drops_without_recursion`（長いテスト） | `cargo test -p benitoite --lib -- --ignored --exact proof::certificate::tests::long_chain_drops_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 0.56s` | 0 | 0.73 秒（`user 0.53`、`sys 0.10`） |
| 4 | 同上（gc-stress。1,000,000 ではなく 10,000 節） | `cargo test -p benitoite --lib --features gc-stress -- --ignored --exact proof::certificate::tests::long_chain_drops_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 0.01s` | 0 | 12.88 秒（`Compiling` 11.60 秒を含む） |

長いテストの印は `#[ignore = "long: 1,000,000 節の Consume の鎖の組み立てと破棄"]` である。このテストは上限 `u64::MAX` で、1,000,000 節（gc-stress では 10,000 節）の `Use(0)` を先頭とする `Consume` の鎖を組み立て、`set_root` を通し、`root()`・`node_count()`・使用数が節の数以上であることを確かめてから木を破棄する。`set_root` が成功しているので、入口で止まった実行を成功としていない。

### 表の形のテストの行

`tree_rules_reject_malformed_arrays` の行は次の 15 行である。期待の構成子は checker-cases.md 第1節の行に合わせ、行 1〜12 と同じ番号をコメントに書いた。`certificate_forward`・`equality_forward`・`valid_tree` は、完了条件の「三つの配列それぞれの自分の参照・後ろの参照」と受理の対照を揃えるために足した（第1節の行 2 と同じ規則、及び三つの配列をまたぐ正しい木）。

| 行 | 配列（`refutations` / `certificates` / `equalities`）と根 | 期待 | 出どころ |
|---:|---|---|---|
| `refutation_self` | `[Consume(R0)]` / `[Use(0)]` / `[]`、根 C0 | `ForwardChild` | 第1節 行1 |
| `refutation_forward` | `[Cases(R1, R0)]` / `[Use(0)]` / `[]`、根 C0 | `ForwardChild` | 第1節 行2 |
| `certificate_self` | `[]` / `[Consume(C0)]` / `[]`、根 C0 | `ForwardChild` | 第1節 行3 |
| `certificate_forward` | `[]` / `[Use(0), Cases(C0, C2)]` / `[]`、根 C1 | `ForwardChild` | 第1節 行2 と同じ規則 |
| `equality_self` | `[]` / `[Use(0)]` / `[Symm(E0)]`、根 C0 | `ForwardChild` | 第1節 行4 |
| `equality_forward` | `[]` / `[Use(0)]` / `[Refl, Add(E0, E2)]`、根 C0 | `ForwardChild` | 第1節 行2 と同じ規則 |
| `certificate_shared_child` | `[]` / `[Use(0), Cases(C0, C0)]` / `[]`、根 C1 | `SharedChild` | 第1節 行5 |
| `equality_shared_child` | `[]` / `[Use(0)]` / `[Refl, Trans{x, E0, E0}]`、根 C0 | `SharedChild` | 第1節 行6 |
| `refutation_shared_child` | `[CloseLinear(0), Cases(R0, R0)]` / `[Refute(R1)]` / `[]`、根 C0 | `SharedChild` | 第1節 行7 |
| `certificate_unreachable` | `[]` / `[Use(0), Use(0)]` / `[]`、根 C1 | `UnreachableNode` | 第1節 行8 |
| `refutation_cross_out_of_range` | `[]` / `[Refute(R3)]` / `[]`、根 C0 | `CrossReferenceOutOfRange` | 第1節 行9 |
| `equality_cross_out_of_range` | `[]` / `[Use(0), Substitute{eq:E5, proof:C0}]` / `[]`、根 C1 | `CrossReferenceOutOfRange` | 第1節 行10 |
| `equality_shared_across_certificates` | `[]` / `[Use(0), Use(0), Substitute{E0, C0}, Substitute{E0, C1}, Cases(C2, C3)]` / `[Refl]`、根 C4 | `SharedChild` | 第1節 行11 |
| `root_out_of_range` | `[]` / `[Use(0)]` / `[]`、根 C5 | `MissingRoot` | 第1節 行12 |
| `valid_tree` | `[CloseLinear(0)]` / `[Use(0), Substitute{E0, C0}, Refute(R0), Cases(C1, C2)]` / `[Refl]`、根 C3 | 受理 | 受理の対照 |

受理の対照の行では、`root()` が根と一致し、`node_count()` が 6（反証 1・証明書 4・等号 1）であることも確かめる。全ての行で、終了後の `usage.reserved` が 0 であることも確かめる。

### 構成子の数のテスト

`constructor_counts_match_lean` は、`CertificateNode` 7・`RefutationNode` 9・`LinearStep` 2・`EqNode` 9・`BuiltinLemma` 14・`NnfNode` 6 を、型ごとの `match` で全ての構成子を列挙した番号の関数と、構成子ごとに一つずつの標本の配列で確かめる。構成子を足すと `match` の腕を足す必要があり、標本を足せば標本の数が期待と食い違ってテストが落ちる。比べる Lean の宣言は `LinearStep`・`EqProof`・`BuiltinLemma`・`Refutation`・`Certificate`・`NNF` である（`R/LinearCombination.lean`・`R/EqProofSyntax.lean`・`R/PreparedLeafSyntax.lean`・`R/RefutationSyntax.lean`・`R/CertificateData.lean`・`R/CertificateSyntax.lean`）。

## test-audit の作成時の関門

問いは `SKILL.md` の文のまま写す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。
2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。
3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。
4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

| テスト | 問1 | 問2 | 問3 | 問4 |
|---|---|---|---|---|
| `tree_rules_reject_malformed_arrays` | `CertificateTree::from_parts` が、証明書・反証・等号の三つの配列の木の規則（自分の参照・後ろの参照・二度の参照・届かない節・配列をまたぐ範囲外・根の範囲外）を全て拒否し、正しい木だけを受理する契約 | 子の番号の比較を `<=` にする、後ろの参照を通す、節ごとの印を付けない（二度の参照を許す）、配列をまたぐ範囲を見ない、根の範囲を見ない、到達の検査を外す、正しい木を拒否する | この単位の前に `proof` の証明書の型も `CertificateTree` も無く、木の規則を確かめるテストは存在しない。`proof::steps` と `proof::coefficient` のテストは計上器と係数だけを見る | なし。テストは公開の `from_parts` と `root`・`node_count` だけを使う。入力の節はテストの中で組み立てる |
| `constructor_counts_match_lean` | Lean の 6 つの型の構成子の数と、Rust の型の構成子の数が一致する契約（Lean との一対一の対応） | 構成子を足す・消す、`match` の腕を別の構成子に写す、標本を足す、構成子の番号を重複させる | 構成子の数を Lean と比べるテストは無い。`proof` の他のテストは個々の構成子の振る舞いだけを見る | なし。公開の型と構成子を組み立てるだけである |
| `long_chain_drops_without_recursion` | 証明書の節が平らな配列にあり、長い `Consume` の鎖の破棄がスタックの深さに比例しないこと、及び上限 `u64::MAX` の下で全ての節を通し、使用数が節の数以上になること | 節を `Box` の入れ子で持ち、破棄が再帰する、`push_certificate` が途中で止まる、`set_root` が長い鎖を拒否する、使用数が節の数より少ない | 長い証明書を組み立てるテストは無い。`proof::steps` の長いテストは計上器だけを見る | なし。既存の `gc-stress` の機能で大きさを下げるだけで、新しい差し込み口は足していない |
| `proof::nnf::tests::push_truncate_counts_nodes_and_elements` | `NnfArena` の `push`・`get`・`len`・`truncate` が番号と節を保ち、節の生成を `Operation::Node`、戻す節を `Operation::Element` として数える契約 | `truncate` が長さを戻さない・戻しすぎる、`push` が番号を進めない、計上の操作か段を変える、`get` が範囲外を返す | `NnfArena` はこの単位で新しく、既存のテストは無い。`proof::certificate` のテストは NNF の配列を読まない | なし。公開の `NnfArena` と `with_meter`・`ActionLog` を使う。`is_empty` はテストのためではなく `len` の対として足した（「計画からのずれと申し送り」の 2） |

4 件はそれぞれ独立した契約を一つ持つ。表の形のテストは行を足す形にし、似たテストを分けて足していない。本番のコードが必要としない差し込み口は足していない（`is_empty` は Clippy の対になる読み出しで、テストは使っていない）。

## 共通の指示 9 の grep

指定されたコマンドは次である。**0 行**で、終了は 1 だった。ただし、この単位の新しい 2 ファイルはまだ追跡されていないので `git diff` の出力に現れない。そこで、同じ正規表現を新しい 2 ファイルへ直接当てた結果も写す。

```text
$ git diff 3d74a5a17425f63552d1b6d91babf2d7f5a10aec -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'
$ echo $?
1
```

```text
$ grep -nE '\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\)' crates/benitoite/src/proof/certificate.rs crates/benitoite/src/proof/nnf.rs
crates/benitoite/src/proof/certificate.rs:928:            .unwrap();
crates/benitoite/src/proof/certificate.rs:1049:            u32::try_from(values.len()).unwrap(),
crates/benitoite/src/proof/certificate.rs:1090:                        expected: linear.clone(),
crates/benitoite/src/proof/certificate.rs:1117:                    expected: linear.clone(),
crates/benitoite/src/proof/certificate.rs:1122:                    expected: linear.clone(),
```

5 行は全て `certificate.rs` の `#[cfg(test)] mod tests`（692 行目から）の中である。`nnf.rs` には一致が無い。テストのモジュールの外の行は無いので、理由を書く行も無い。`.expect(` と `as` の数値変換は、テストのモジュールの中にも外にも無い。5 行の内訳は次のとおりである。

| 行 | 行の内容 | 理由 |
|---:|---|---|
| 928 | `.unwrap();` | 表の行の節の数を `u64` へ変換する準備（テストの入力は小さいので収まる） |
| 1049 | `u32::try_from(values.len()).unwrap(),` | 表の標本の数を `u32` へ変換する（テストの標本は 14 個以下） |
| 1090 | `expected: linear.clone(),` | `RefutationNode::Derive` の標本に空の線形式を写す（テストの準備） |
| 1117 | `expected: linear.clone(),` | `LinearStep::Combine` の標本の準備 |
| 1122 | `expected: linear.clone(),` | `LinearStep::Round` の標本の準備 |

## 局所の検査

| 実行 | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---:|---:|
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 54.70s` | 0 | 54.7 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 16.69s` | 0 | 16.7 秒 |
| `cargo fmt --all -- --check` | （出力なし） | 0 | — |

`cargo fmt --all -- --check` は、途中で `cargo fmt --all` を一度実行して整形した後に実行した。初回の `cargo clippy` は `large_enum_variant`・`collapsible_if`・`len_without_is_empty` で止まり、次のように直した。

- `collapsible_if`: 一つの節の中の同じ子の比較を let 鎖にまとめた。
- `len_without_is_empty`: `NnfArena::is_empty` を `len` の対として足した（「計画からのずれと申し送り」の 2）。
- `large_enum_variant`: `CertificateNode` の `Substitute` が他の構成子より 200 バイトを超えて大きい。欄を `Box` にすると署名の構成子の形が変わるので、この列挙型だけに `#[allow(clippy::large_enum_variant)]` を置いた（同 1）。

## 途中の検査

| 実行 | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---:|---:|
| `cargo test -p benitoite --lib proof::certificate` | `test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 1579 filtered out; finished in 0.00s` | 0 | 0.18 秒 |
| `cargo test -p benitoite --lib proof::nnf` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 0.00s` | 0 | 0.18 秒 |

lib のテストの件数は、取り込みの前の `cargo test -p benitoite --lib -- --list` が `1578 tests, 0 benchmarks`、変更の後が `1582 tests, 0 benchmarks` である（4 件増。完了条件の 3 件と `proof::nnf` の 1 件）。

## 計画からのずれと申し送り

1. **`CertificateNode` の `#[allow(clippy::large_enum_variant)]`（処置その1で消した）。** `Substitute` が `Pred`・`Term`・`Term` を欄に直接持ち、列挙型が 304 バイト（`Use` は 4 バイト）になるため、`cargo clippy -- -D warnings` が止まっていた。欄を `Box` にすると署名の欄の型が変わるので、当初は列挙型に一つだけ lint の許可を置き、理由をコメントに書いた。AGENTS.md の「`#[allow]` を書いてよい箇所」の表の外なので、処置その1で取りまとめが署名（signatures.md 第4節）を `predicate: Box<Pred>, left: Box<Term>, right: Box<Term>` に改め、許可の属性と理由のコメントを消した。`cargo clippy -p benitoite --all-targets -- -D warnings` は許可なしで通る（末尾の「処置その1（2026-11-13）」）。コードの受理・拒否の振る舞いは変わらない。
2. **`NnfArena::is_empty` の追加（公開の範囲の拡大）。** `pub fn len(&self) -> u32` だけでは `clippy::len_without_is_empty` が止まる。単位の節は「`NnfArena` の `new`・`push`・`get`・`len`・`truncate` だけ」と書くので、五つに加えて `is_empty` を足した。O(1) の読み出しで計上器を受け取らず、テストも使っていない。`len` に lint の許可を置く案もあったが、AGENTS.md の許可の表の外なので、対になる読み出しを足す方を選んだ。受け入れない場合は、`len` の許可か、単位の節の五つの一覧の更新が要る。
3. **`push_*` と `from_parts` の検査の分け方。** 署名の `CertificateTree` は四つの欄（三つの配列と根）だけなので、`push_*` のたびに節ごとの印を残さない。`push_*` は、足す節だけで決まる規則（自分の参照・後ろの参照・一つの節の中の二度の参照・配列をまたぐ範囲・根を決めた後の追加）をその場で断り、別の節からの二度目の参照と根からの到達は `set_root` が `from_parts` と同じ `validate` で断る。したがって、根を決めた木の受理・拒否は `from_parts` と同じ規則で決まるが、二度目の参照の拒否は `push_*` の時点ではなく `set_root` の時点になる。1,000,000 節の鎖を O(節の数) で組み立てるための分け方である。`push_*` の時点で全てを断る形にするなら、署名に節ごとの印の欄を足す判断が要る。
4. **計上の割り当て（後の単位への申し送り）。** `push_refutation`・`push_certificate`・`push_equality` は、節の生成を `create(Cleanup::StackEntry)` で予約し（結果として残るので `with_meter` の終わりの一括の破棄で数える）、参照を一つにつき `Phase::Input` の `Operation::Edge` で数える。`from_parts` と `set_root` は、節を一つにつき `Phase::Input` の `Operation::Node`、参照を一つにつき `Operation::Edge`、到達の確認を一つにつき `Operation::Node` で数える。`NnfArena::push` は `Operation::Node`、`truncate` は戻す節ごとに `Operation::Element` を渡された段で数える。後の単位（.09・.13・.20〜.24）の期待の使用数はこの割り当てを前提にする。
5. **表のテストの行を 2 行と受理の対照 1 行だけ足した。** checker-cases.md 第1節の行 1〜12 に加えて、証明書と等号の「後ろの参照」（第1節の行 2 と同じ規則）と、三つの配列をまたぐ正しい木の受理の対照を足した。完了条件の「三つの配列それぞれの自分の参照・後ろの参照」と、拒否だけの表が全てを拒否する実装でも通らないようにするためである。既存の行の期待は変えていない。
6. **長いテストの時間とメモリ。** 欄を `Box` にする前の 1,000,000 節の `CertificateNode` の配列は約 304 MB になる（`std::mem::size_of::<CertificateNode>()` は 304 バイト）。処置その1の後は 40 バイトになり、配列の見積もりは約 40 MB である。テストの実行は 0.56 秒（外側 0.73 秒）だったが、処置の後は 0.35 秒（外側 0.45 秒）である（末尾の「処置その1」）。gc-stress の 10,000 節は 0.01 秒である。長いテストは `--ignored` でのみ走る。
7. **未実施。** 作業末の `scripts/check.sh --level work`（取りまとめが行う）、反例の台本 87 件（`r10a/r10a-stage-fix/sweep/run.sh`、取りまとめの担当）、`check-heap.sh`、全件の特殊構成は実行していない。変更は証明書と NNF のデータの追加だけで、ヒープの確保・回収・ポインタの生存の不変条件は変えていない。
8. **`git diff` の grep の限界。** 共通の指示 9 のコマンドは、追跡されていない新しい 2 ファイルを見ない（0 行、終了 1）。新しいファイルへの直接の grep の結果を上の節に写した。取り込みの前後で同じコマンドを再実行するときは、`git add -N` などで新しいファイルを diff に含めるか、ファイルへ直接 grep してほしい。

## 処置その1（2026-11-13）

`CertificateNode` の `#[allow(clippy::large_enum_variant)]` が AGENTS.md「`#[allow]` を書いてよい箇所」の表の外にあるため、取りまとめが署名（signatures.md 第4節）の `Substitute` を `predicate: Box<Pred>, left: Box<Term>, right: Box<Term>` に改め、この許可を消した。処置は次のとおりである。

### 変えた箇所

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/proof/certificate.rs` | `CertificateNode::Substitute` の `predicate`・`left`・`right` を `Box<Pred>`・`Box<Term>`・`Box<Term>` にした。欄の名前・順・他の欄は変えていない。列挙型の `#[allow(clippy::large_enum_variant)]` と、その理由の doc コメント 2 行を消した。 |
| 同ファイル（`#[cfg(test)] mod tests`） | `substitute` の補助の三つの欄を `Box::new(...)` で包んだ。テストの期待・行・大きさは変えていない。 |

許可の属性は足していない。`grep -n 'allow(' crates/benitoite/src/proof/certificate.rs` は `690:    #![allow(` の 1 行だけで、`#[cfg(test)] mod tests`（686 行目から）の中である。処置の後の `certificate.rs` は 1230 行で、lib のテストの件数は 1582 のままである。

### 実行したコマンドと結果

各完全名の実行では `running 1 test` と `test ... ok` も出力された。次の表は `test result` の行を写したものである。

| # | 実行したコマンド | 出力の行 | 終了 | 外側の時間 |
|---|---|---|---:|---:|
| 1 | `cargo test -p benitoite --lib -- --exact proof::certificate::tests::tree_rules_reject_malformed_arrays` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 0.00s` | 0 | 0.17 秒 |
| 2 | `cargo test -p benitoite --lib -- --exact proof::certificate::tests::constructor_counts_match_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 0.00s` | 0 | 0.09 秒 |
| 3 | `cargo test -p benitoite --lib -- --ignored --exact proof::certificate::tests::long_chain_drops_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 0.35s` | 0 | 0.45 秒（`user 0.38`、`sys 0.04`） |
| 4 | `cargo test -p benitoite --lib --features gc-stress -- --ignored --exact proof::certificate::tests::long_chain_drops_without_recursion` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 0.01s` | 0 | 16.89 秒（`Compiling` を含む。`user 32.27`、`sys 1.56`） |
| 5 | `cargo test -p benitoite --lib proof::nnf` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1581 filtered out; finished in 0.00s` | 0 | 0.10 秒 |
| 6 | `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 19.22s` | 0 | 19.29 秒 |
| 7 | `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 7.74s` | 0 | 7.85 秒 |
| 8 | `cargo fmt --all -- --check` | （出力なし） | 0 | 3.24 秒 |

`cargo clippy` は許可の属性を置かずに通り、`large_enum_variant` は出なかった。`cargo fmt` は差が無かったので `cargo fmt --all` を実行していない。長いテストの内側の時間は、欄を `Box` にしたことで 0.56 秒から 0.35 秒に縮んだ（`CertificateNode` が小さくなり、1,000,000 節の配列の確保と破棄が軽くなったため）。gc-stress の構成は 10,000 節のままで、時間は前回と同じ 0.01 秒である。

処置の前後で `std::mem::size_of::<CertificateNode>()` を一時の統合テストで測り、304 バイトから 40 バイトになった。測った後に一時のファイルは消した。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（DeepSeek Harness、新しいセッション）。本体 1,108 秒、処置その1 161 秒（別の新しいセッション）。
- 点検: 配列をまたぐ参照は証明書の節から反証・等号の節への向きだけで、反証と等号の節は同じ配列の前の節だけを指す。`validate` は根以外の各節がちょうど一度だけ参照され、根が参照されないことを要求するので、親を辿る列は番号と配列の順で必ず根に着き、共有・循環・届かない節は断られる。`from_parts` と `set_root` は同じ `validate` を通り、全節と全参照を `Phase::Input` で数える。
- 処置その1: 本体は `CertificateNode` に `#[allow(clippy::large_enum_variant)]`（AGENTS.md の許可の表の外）を置いていた。取りまとめが signatures.md 第4節の `Substitute` の `predicate`・`left`・`right` を `Box` に改め（欄の数と順は Lean と同じ）、担当が許可を消して追随した。`NnfArena::is_empty` は `len` の対として署名に足した。`grep -n 'allow(' src/proof/*.rs` はテストのモジュールの許可だけである。
- 完了条件の 3 件（長いテストは `--ignored` と gc-stress の二つ）と `proof::nnf` を取りまとめが実行し直し、各 `test result: ok. 1 passed` を得た。
- work: `scripts/check.sh --level work --base 3d74a5a17425f63552d1b6d91babf2d7f5a10aec --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 111.43 秒。lib は `1557 passed; 0 failed; 25 ignored`。`tests_related` は第7.1節の理由で外した。
