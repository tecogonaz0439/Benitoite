# RV-R30.A R30 の群 A（R30.01〜.10a）の独立レビュー

2026-11-17。Claude（独立レビュー担当）。対象は `46f3ff1ea104039c1a1cb777f94b91e864ab0f91..a5782b3c592581badd9164c29c4feb0de37a7745`（ブランチ `m014/r30.10a`）。ソース・計画（`r30/` の detail.md・units.md・units-de.md・signatures.md）・各単位の results.md・Lean の定義を読んだ。git の書き込み、Lean のビルド、cargo の実行はしていない（試験は取りまとめの work の結果を前提にした）。サブエージェントは使っていない。

以下、改造のディレクトリを「改造」、`crates/benitoite/src/` を `src/`、`formal/Benitoite/Release/Refinement/` を `L/` と書く。

## 結論

**条件付き可**。重の所見は無い。Lean より多く受理する形、違う判定を返す形、違う対象へ入出力する形は、読んだ範囲では見つからなかった。開いた範囲の受け渡し（R30.06〜.08）と、計画の構築と評価（R30.10・.10a）に、第5.0節の「黙って弱める形」は見つからなかった。

可とする条件は次の四つである。

1. 所見1: `#[cfg(test)]` で置いた本番の項目を、どの単位が通常のビルドへ戻すかを units.md と units-de.md に書く。戻す単位の「触るファイル」に、`#[cfg(test)]` を外すファイルを加える。
2. 所見2: `uses File.Read[R], File.Read[S]` を E0419 で断る点は Lean より狭い。この点を「処理系が形式化より狭く受理する点」の表（第3.3節と D10）と docs/todo に記録し、広げるかを設計者に独立した問いとして諮る。
3. 群 A の完了条件の残り（所見9）: `r30/results.md` に群 A の節を作り、第5.2節の判定を書く（判定の案は下の表）。群 A の取り込みの後の性能 short も走らせる。
4. 所見3: ホストのパターンの解析で、処理系とLean の一致を確かめていない（信頼境界）。R30.14 で At の動的なパターンがこの解析に依存する前に、照合の行を足すか、信頼条件として記録する。

## 所見の一覧

| # | 重さ | 場所 | 要旨 | 確度 |
|---|---|---|---|---|
| 1 | 中 | `src/types/mod.rs`・`src/typeck/mod.rs`・`src/runtime/mod.rs` の `#[cfg(test)] mod`、`src/builtins/funcs/scope/at.rs`・`scope/bases.rs` の項目ごとの `#[cfg(test)]` | `#[cfg(test)]` を外す単位が計画に無い。後の単位の「触るファイル」にも入っていない | 読めば確定 |
| 2 | 中 | `src/typeck/effects/declarations.rs` の `check_uses`（E0419） | 範囲変数だけが違う同じ効果の二つの原子を断る。Lean の表層と核はこの宣言を受理する | Lean 側は読めば確定。処理系の拒否は R30.06 の実行の記録による |
| 3 | 軽 | `src/types/scope/text.rs` の `parse_pattern_text`（Host の腕） | 既存の `HostPattern::parse` と `parseHostPatternText` の一致を、読んだ分岐では確かめた。全数の照合は無い | 読んだ分岐は確定。全体は実行（Lean の評価との差分の照合）が要る |
| 4 | 軽 | `src/vm/dispatch.rs` の `resolve_call_ranges` | 範囲付きの組込みを呼ぶたびに `Vec` を確保し、閉じた範囲の式を複製する。以前は借用だった | 読めば確定。性能への影響は short で測る |
| 5 | 軽 | `src/runtime/refine_check.rs` | 値の節点ごとに `BTreeSet` を確保し（`Scopes::resolve`）、層と値の組ごとに環境を複製する（`env.to_vec()`）。`Scopes` の arena は値の data の数だけ伸びる | 読めば確定。性能は R30.26 の試験で測る |
| 6 | 軽 | 試験の `PathEnv::new(...)` の写し（約30箇所） | 同じ準備を写している。test-audit の「共有の準備」に当たる | 読めば確定 |
| 7 | 軽 | `src/bytecode/verify.rs`（`hidden > 0` のとき）、`src/bytecode/codegen/emit.rs` の `builtin_value`（内在化の腕） | 検証器が閉じた側の `admits` を省く。内在化した組込みの値は範囲を読まない | 読めば確定。今の表では到達しない |
| 8 | 情報 | stack_probe | 取りまとめの問い (b) の答え | 読めば確定（数値の刻み）。原因の特定には逆アセンブルが要る |
| 9 | 情報 | 群 A の完了条件 | `open range reached` は0。results.md の群 A の節と性能 short はまだ無い | 実行で確認済み（grep） |
| 10 | 情報 | `src/bytecode/codegen/tables.rs` の `builtin`、`src/ir/desugar.rs` の `builtin` | Top で範囲を埋める箇所が残る。どちらも R30 以前からあり、ソースの範囲の位置からは届かない | 読めば確定 |
| 11 | 情報 | Lean との一致 | 指定の各点の照合の結果 | 下の節 |

## 所見の詳細

### 所見1（中）: `#[cfg(test)]` を外す単位が計画に無い

- 場所: `src/types/mod.rs` の `#[cfg(test)] pub mod check_plan;`、`src/typeck/mod.rs` の `#[cfg(test)] mod check_plan_view;`、`src/runtime/mod.rs` の `#[cfg(test)] pub mod refine_check;`、`src/builtins/funcs/scope/at.rs`（全ての項目に一つずつ `#[cfg(test)]` が付く）、`src/builtins/funcs/scope/bases.rs` の `read_path_bases`・`option_payload`。
- 内容: 各単位は、未使用の項目が dead_code の警告になるのを避けるため、`#[cfg(test)]` を付けた（results.md に理由がある）。しかし units.md・units-de.md のどこにも、外す単位と外すことが書かれていない。使う側の単位の「触るファイル」も、外すファイルを含まない。
  - R30.14 は `read_path_bases` で σ を読む（units.md の R30.14 の手順 (1)）が、「触るファイル」に `scope/bases.rs` が無い。`at.rs` はあるが、項目ごとの属性を外す作業は書かれていない。
  - R30.23 は `check_plan::build(.., self.types（DeclaredTypes）, ..)` を脱糖から呼ぶが、「触るファイル」に `src/types/mod.rs`・`src/typeck/mod.rs` が無い。
  - R30.24・.26 は `refine_check` を呼ぶはずだが、R30.24 の「触るファイル」に `src/runtime/mod.rs` が無い（R30.26 にはある）。
- 影響: 共通の指示2により、担当は「触るファイル」の外を直す必要が出た時点で止まる。止まらずに進むと、使う側も `#[cfg(test)]` の下に置き、通常のビルドでは接続されないまま試験だけが通る形になりうる（第5.0節の「片方の経路だけで設定する」に近い形）。使う側のコードが通常のビルドで呼ぶならコンパイルの誤りで気付くので、外し忘れたまま公開に届く危険は低い。危険は、止まることと、試験だけの経路で済ませることである。
- 修正案: (1) units.md の R30.14 の「触るファイル」に `src/builtins/funcs/scope/bases.rs` を加え、手順に「`read_path_bases`・`option_payload` と `at.rs` の全ての項目の `#[cfg(test)]` を外す」を加える。(2) R30.23 に `src/types/mod.rs`・`src/typeck/mod.rs` を加え、`check_plan`・`check_plan_view` の `#[cfg(test)]` を外す。(3) R30.24 に `src/runtime/mod.rs` を加え、`refine_check` の `#[cfg(test)]` を外す。(4) 各単位の完了条件に、`git grep -n -B1 'mod check_plan\|mod check_plan_view\|mod refine_check' -- crates/benitoite/src` と `git grep -c 'cfg(test)' -- crates/benitoite/src/builtins/funcs/scope/at.rs crates/benitoite/src/builtins/funcs/scope/bases.rs` の期待（試験のモジュールの一つだけ）を加える。(5) R30.31 の段の検査に同じ grep を置く。`at.rs` は、項目ごとの属性より、本番の項目を `mod` にまとめて一度だけ属性を付ける形のほうが外しやすい（直すなら R30.14 で一度に外す）。
- 確度: 読めば確定する。

### 所見2（中）: 範囲変数だけが違う同じ効果の二つの原子を E0419 で断る（Lean より狭い）

- 場所: `src/typeck/effects/declarations.rs` の `check_uses`（R30.06 の results.md の表。`uses File.Read[R], File.Read[S]` が `error[E0419]`）。
- Lean の扱い: `L/Types.lean` の `EffR.mk (atoms : Atom → Bool) (fails : List Ty)` のとおり、効果は原子の集合である。`L/ScopeSyntax.lean` の `Atom.name (effect : EffName) (index : RangeIx)` で、`.name File.Read (.rvar 0)` と `.name File.Read (.rvar 1)` は別の原子である。表層の宣言も `eff : Eff` を直接持つ（`S/Basic.lean`）ので、「同じ名前の重複」という概念が無い。`Eff.WF` は範囲変数の番号が範囲パラメータの数より小さいことだけを求める。被覆は原子ごとの `Atom.Covers`（`L/Atoms.lean`）であり、`readTextIn[R]` の原子は自分自身に覆われる。したがって Lean の表層と核は、二つの範囲パラメータ R・S を持つ関数の `uses File.Read[R], File.Read[S]` を受理する。
- 内容: 処理系は、`resolved.scopes` の閉じた範囲だけを重複の鍵に含め、範囲変数を鍵に含めないので、R と S を同じとみなして断る。P1（Lean より多く受理しない）には反しないが、Lean と食い違う。R30 で範囲パラメータを持つ関数が実行できるようになったので、「二つの範囲から読む」（例: `merge[range R: path, range S: path](a: PathIn[R], b: PathIn[S]) uses File.Read[R], File.Read[S]`）という実用の形を書けない。R30.06 の観測試験も、この制限を避けるため `File.Read[R], File.Write[S]` にしている。
- 修正案: (1) detail.md 第3.3節の「Lean より狭い・広い点」の表と、D10 で書く 07-04「処理系が形式化より狭く受理する点」に行を加える。(2) docs/todo に項目を立てる。(3) 広げる案（`check_uses` の重複の鍵に `RangeIndex` の変数の番号を含める）は、書ける形を広げる決定なので、設計者への独立した問いにする（メモリの「制限する決定は独立した問いに」）。広げる場合は、`uses File.Read[R], File.Read[R]` の本当の重複は今のとおり E0419 で断る行と、R・S の受理の行を同じ表の試験に置く。被覆の分割（一つの呼び出しが R の原子だけを要する）は既存の `Atom.Covers` のままでよいはずだが、R30.12 の被覆の変更と同時に行う場合は、R30.12 の表の試験に行を加える。
- 確度: Lean 側は読めば確定する。処理系の拒否は R30.06 の実行の記録による。広げた後の受理が Lean の型付けと一致するかは、実装時に試験で確かめる必要がある。

### 所見3（軽）: ホストのパターンの解析は、処理系と Lean の一致を全数では確かめていない

- 場所: `src/types/scope/text.rs` の `parse_pattern_text` の `Kind::Host` の腕（`HostPattern::parse`）。
- 照合の結果: `L/AtInput.lean` の `parseHostPatternText`（`RequestDelta.parseHostPattern` と同じ定義。`L/AtPatternText.lean` の `RequestDelta.parseHostPattern_eq`）と、`src/types/scope.rs` の `HostPattern::parse`・`NamePattern::parse`・`ip_text::parse_pattern`・`IpPattern::cidr` を分岐ごとに比べた。
  - `**.`・`*.` の接頭辞、名前の小文字化、四つの全数字ラベルの拒否（`NameWordWF` の `FourDigitLabels` と `four_digit_labels`）、IPv6 の正規形の要求（`canonicalV6 gs = s` と `format_address(address) != text`）は一致する。
  - CIDR の prefix の文字列の長さ4以上と、長さ2以上の前置の0の拒否は一致する。ホスト部が0でない CIDR の拒否（Lean の `CIDR.WF` の `network % blockSize = 0` と Rust の `HostBits`）は一致する。最大長の CIDR を完全一致へそろえる正規化（Lean の `IPPattern.normalize` と Rust の `prefix_len: (prefix_len < width).then_some(..)`）も一致する。
  - `*.1.2.3.4`、`**.::1`、`*.example.com/24` のような混ざった入力も、両方で拒否になる。
- 残る点: Lean の `prefixText.toNat?` が数字以外（版によっては `_` の区切り）を受けるかは、Lean の版を確かめていない。受けるなら処理系のほうが狭い（受理は広がらない）。07-04 の「交換の `scopeAcceptance`」の段落は「形式化した解析と処理系の解析器の一致は照合していない」と書いている。旧 API では、既知の範囲の受理は `agreed` で守られ、一致は信頼条件ではなかった。しかし R30.14 からは At の動的なパターンの判定（`checkAt` の結果）がこの解析に直接依存し、P1 の「実行時の検査は Lean の定義と同じ判定を返す」の対象になる。
- 修正案: R30.14 の完了条件に、`L/MappedHostPatterns.lean` と `L/AtPatternText.lean` の例（`::ffff:0.0.0.0/96`、`::ffff:192.0.2.1/128`、`::/0`、`bad..pattern`、`**.EXAMPLE.com` など）を行にした表の試験を加える。全数の一致を示さないなら、07-04 の R30 の範囲の更新（R30.30）で「At のホストのパターンの解析は処理系の解析器を信頼する」と信頼境界を明記する。R50 の F-CONN で Lean の評価結果と差分を照合できるなら、その入力に加える。
- 確度: 読んだ分岐は読めば確定する。全体の一致は、Lean の評価との差分の照合（実行）が要る。

### 所見4（軽）: 範囲付きの組込みの呼び出しごとに範囲の列を確保して複製する

- 場所: `src/vm/dispatch.rs` の `resolve_call_ranges`（`invoke_pure`）、`src/vm/dispatch/tasks.rs`（状態の組込み）、`src/vm/dispatch/tasks/io.rs` の `call_ranges`（`call_values` も確保する）。
- 内容: R30.06 より前は `with_ranges(&reference.ranges)` で借用していた。今は呼び出しのたびに `Vec<RangeExpr>` を作り、閉じた範囲の式（パスの要素の `Vec<String>` を持つ）を複製する。範囲を持たない組込みでは `Vec::with_capacity(0)` なので確保は起きない。`Scope.pathInValue`・`checkPathIn`・`widenPathIn` を繰り返しの中で呼ぶ場合に、呼び出しごとに確保が入る。`call_allocations` の試験は普通の呼び出しだけを見るので、この経路を捕まえない。
- 修正案: 群 A の後の性能 short で、範囲付きの組込みを回すベンチマークがあれば比べる。退行が見えたら、`hidden == 0` のときに借用で渡す（`Cow<[RangeExpr]>` など）か、`BuiltinRef` に閉じた列を前もって持たせる（署名の変更になるので止めて諮る）。振る舞いは変わらない。
- 確度: 確保の有無は読めば確定する。性能への影響は測る必要がある。

### 所見5（軽）: 篩の検査の評価が値の節点ごとに確保する

- 場所: `src/runtime/refine_check.rs` の `Scopes::resolve`（呼び出しごとに `BTreeSet`）、`accepts` の層の評価（`env.to_vec()` を層と値の組ごとに）、`Scopes::enter`（data の値ごとに arena を伸ばし、縮めない）。
- 内容: 振る舞いは Lean と一致し、再帰も使っていない。ただし、外部の結果（R30.26）で長いリストや多数の record を検査すると、要素ごとに確保が入る。`deep_list_does_not_grow_the_stack` は時間を見ていない。
- 修正案: R30.26 の試験で、10万要素の `List[Integer{x | x < n}]` の外部の結果の検査の時間を results.md に書く。遅ければ、`resolve` の循環の検出を `Param` の連鎖の長さの上限（計画の節点の数）に替える、環境の代入を一度だけ作って self の項だけを差し替える、などで確保を減らす。
- 確度: 読めば確定する。性能は測る必要がある。

### 所見6（軽）: 試験の準備の写し

- 場所: `src/vm/dispatch.rs`・`numeric.rs`・`collections.rs`・`src/refinterp/convert.rs`・`tests/*.rs` など約30箇所の `PathEnv::new(Path::parse("/scripts")…)`。
- 内容: R30.04 の追随で同じ7行を写した。test-audit の作成時の関門の三つ目（重複した準備の処理は同じ変更の中でまとめる）に当たる。
- 修正案: lib の試験用の補助（例: `crate::runtime::io::services::test_path_env()`。`#[cfg(test)]`）と、統合試験の共有のモジュールの補助に寄せる。R30.31 の前の小さな片付けでよい。
- 確度: 読めば確定する。

### 所見7（軽）: 検証器とコード生成の防御の抜け

- `src/bytecode/verify.rs`: `hidden > 0` のとき、閉じた側の範囲は `fits_kind` だけを確かめ、`signature.admits` を呼ばない。今の組込みで範囲を二つ持つのは `widenPathIn`・`widenRequestIn` だけで、本体が被覆と絶対形を実行時に確かめる。検証器は本番の経路から呼ばれない（AGENTS.md）ので、影響は試験の検出力だけである。修正案: 隠れた位置を Top とみなして `admits` を呼ぶか、隠れた位置を除いた部分の条件を書く。
- `src/bytecode/codegen/emit.rs` の `builtin_value`: 内在化した組込み（`info.intrinsic`）の腕は `ranges` を読まない。範囲の値を捕えた閉包でも、範囲は使われない。今の表では、内在化した組込み（演算子・等号・`INTRINSIC_FUNCTIONS`）に範囲の位置を持つものは無い（`builtin_range_positions` の表）。修正案: 内在化の腕で `ranges.is_empty()` を確かめ、違えば `internal(..)` にする。
- 確度: 読めば確定する。今の表では到達しない。

### 所見8（情報）: stack_probe の増加（取りまとめの問い (b)）

- 数値: R10b.44 の最後の値は `refinement-decomposition` 1,753,088 バイト、`list-type` 1,523,712 バイト。R30.06 の後に `refinement-decomposition` は 1,736,704 に減り、R30.07 の後に 1,785,856 に増えた。`list-type` は R30.10 の記録で 1,540,096（R30.08 か .09 で増えた）。
- 読み取り: 値は全て 16,384 バイトの倍数である（1,785,856 = 109 × 16,384、1,753,088 = 107 × 16,384、1,736,704 = 106 × 16,384、1,540,096 = 94 × 16,384、1,523,712 = 93 × 16,384）。測りの刻みが 16 KiB なので、深さ約1,000では一段あたり約16バイトより小さい差は見えない。`refinement-decomposition` は R10b から刻み二つ（一段あたり約33バイト）、R30.06 の後からは刻み三つ増えた。`list-type` は刻み一つ（一段あたり約16バイト）である。一段ごとに通る再帰の関数のどれかで、枠が16〜48バイト（退避するレジスタが一つから三つ）増えた程度の差である。
- 原因の候補: R30.07 は型検査の段のファイルを変えていない（`emit.rs`・`analysis.rs`・`liveness.rs`・`handlers` の試験）。R30.08・.09 も型検査を変えていない。増えは検査の段に出ている（r30.07/results.md）。したがって、意味の変更ではなく、クレートのコード生成単位の分け方とインライン化の判断が他のファイルの変更で変わった結果とみるのが自然である。R30.06 の `parse_paren` と R10b.44 の `calls::generate` と同じ種類の現象である。候補は、型の入れ子の一段ごとに通る `Decls::ty_with_values`・`refine_lower` の再帰・`solve` の層の関数である。
- 直すべきか: 今は直さなくてよいと考える。最大値は約1.8 MB で、接続試験の 16 MiB と本番の段のスレッドの 64 MiB に比べて余裕が大きい。直すと、R30 の後の単位の変更でインライン化の判断がまた変わり、同じ作業を繰り返すことになる。代わりに次を提案する。
  1. 判断の基準を決める。例: R10b の最後の値から形ごとに刻み三つ（約5%）以内なら記録だけにし、超えたら原因を調べる。
  2. R30.31 の測り直しで基準を超えたら、R30.06 と同じく、該当の段の関数の入口の枠を基準と比べ、誤りのときだけ通る大きな局所を持つ補助に `#[cold]`・`#[inline(never)]` を付ける。
  3. 一段あたり16バイトより細かい差を見たいなら、stack_probe の刻みを細かくするか、深さを上げて測る（測りの道具の変更なので、別の作業にする）。
- 確度: 刻みの読み取りは読めば確定する。原因の関数の特定には逆アセンブルが要る。

### 所見9（情報）: 群 A の完了条件の状態

| 条件（units.md の群 A の完了条件） | 状態 |
|---|---|
| 13単位の完了条件 | 各 results.md に記録がある。取りまとめが sandbox の外で work を通した（依頼の前提）。本レビューは再実行していない |
| `git grep -n 'open range reached' -- crates/benitoite/src` が0 | 0件を確かめた（HEAD `a5782b3c5`） |
| 第5.2節の各行の判定を `r30/results.md` の群 A の節に書く | **未了**。`r30/results.md` に群 A の節が無い。判定の案は下の表 |
| 群 A の取り込みの後の性能 short | **未了**。`tools/bench/results/` に群 A の後の比較が無い |
| 群のレビュー | 本書 |

### 所見10（情報）: Top で範囲を埋める箇所が残る（R30 以前から）

- `src/bytecode/codegen/tables.rs` の `Gen::builtin`: 範囲を全て `RangeExpr::TOP` で埋める。呼び出し元は二つで、リストのパターンの組込み（範囲の位置を持たない）と、組込みの操作の `OpInfo.builtin`（VM は読まず、`disasm.rs` だけが読む）である。
- `src/ir/desugar.rs` の `State::builtin`: 脱糖が内部で作る組込みの参照を Top で埋める。
- どちらも R30 より前からあり、ソースの範囲の位置からは届かない。R30.28 の再棚卸しの表に、この二箇所を「Top で埋めるが範囲の位置を持たない組込みだけが届く」行として加え、範囲の位置を持つ組込みが届いたら `internal(..)` にする確かめ（`builtin_range_signature(id)?.kinds.is_empty()`）を足すことを勧める。

## Lean との一致（見てほしい点2）

### R30.01 被覆と解決

`src/types/scope/expr.rs` を `L/Atoms.lean` の `RangeExpr.Covers`、`L/PathResolution.lean` の `FitsKind`・`PathEnv.Valid`・`lookup`・`PathPattern.atBase`・`RangeExpr.resolve`・`TargetInput.resolve`・`RangeExpr.Mem`・`SnapshotMem` と比べた。

- `covers`: 外側が Top なら真、絶対形どうしは `Range::covers`、起点付きどうしは「同じ起点かつ `PathPattern::covers`」、secrets どうしは真、他は偽。Lean の場合分けと一致する。起点を解決先で比べていない。
- `resolve`: 未束縛の起点と未指定の secrets を None のまま返し、空の列や Top に変えていない。`at_base` は Lean の `base ++ s` と同じく正規化しない。
- `PathEnv::new`: `Path::from_parts` の拒否（空・`.`・`..`・`/`・`\`・NUL）は Lean の `PathPartWF` と一致する。secrets の幹の `*` の拒否は `PathPattern.WF` と一致する。
- `snapshot_member`: `Some(env)` の腕は Lean の `σ.Valid ∧ r.Mem σ k t` のうち `σ.Valid` を省くが、`PathEnv` は欄が非公開で `new` だけが作るので、型で保たれる。`None` の腕は絶対形だけを受ける。
- 違い: Lean の `PathEnv.home` は必須の語、処理系は `Option`（J-R30-9、detail.md 第3.3節に記録済み）。

### R30.02 文字列の解析

- パス: `parse_path_pattern_text`・`parse_based_rest` は、`L/AtInput.lean` の `parsePathPatternText`・`parseBasedRest`・`pathBasePrefixes` の場合分けと前置きの順（`{root}`・`{cwd}`・`{home}`・`~`・`{work}`・`{tmp}`）に一致する。絶対形の部分の `PathPattern::parse` は `parseAbsolutePathPattern`（`ScopeDelta.parsePattern_eq` で旧 API と同じ定義）と一致する（`/**`、`//**` の拒否、末尾の扱い）。
- 対象: `parse_path_target_text` は `L/TargetText.lean` の `parseTargetInput` の順（`/`・`.`・`~`、`~` で始まり `~/` でないものの拒否、接頭辞の落とし方、`PathWordWF`）に一致する。空の文字列・`./`・`//` も両方で拒否になる。
- 端点: `parse_url_target` を `urlAlphabet`・`validPercent`・`urlAuthority`・`parseAuthority`・`urlPort`・`numericHost`・`isIPv4MappedHost` と比べた。scheme の大小文字、authority の切り出し、`@` の拒否、角括弧の一つだけの `]`、`:` の個数、ポートの10進と上限、数値に見える名前の拒否、射影形の拒否は一致する。角括弧の中の IPv6 は Lean の `parseIPv6`（正規形を要求しない）と Rust 標準の `Ipv6Addr` の解析で、読んだ入力の種類（`::`、末尾の IPv4、前置の0、群の数、`:::`）では一致する。
- ホスト: 所見3。

### R30.05b 効果の差し引き

`L/HandlerContracts.lean` の `handled` は、ラベル l について `effOps` の全てを節が扱い、かつ `!issuesSelected P B l` のときだけ差し引く。`issuesSelected` は利用者の効果では偽、組込みの効果では `Builtins.issuesIn`（発行の組込みを持つか）である。処理系は `src/typeck/effects/handle.rs` の `select` で `effect.issuers.is_empty()` を条件に加え、IR の検査器（`src/ir/check.rs` の `handle`）も `issuer_effects` を差し引きの計算から除く。利用者の効果は `issuers` が常に空なので `issuesSelected` の偽と一致する。発行は `EffectDef.ops` に入らず、脱糖も `CoreProgram.ops` へ書かない。一致する。

### R30.10a 値から項への変換と評価

- `value_term`（`convert`・`shape`）は `L/Syntax.lean` の `Val.toTerm?` と次の点で一致する。整数の各幅は `.integer`、Float の二幅はビット列、Decimal は係数と尺度をそのまま（正規化しない）、data は宣言の構成子の名前と全ての欄の slot、list・map・set は slot の列、関数・資源・外部の handle は None、PathIn・RequestIn は対象の項。Lean の `.checkedAt` の snapshot は処理系の項に無いが、絶対形の所属の述語しか作らないので評価は同じ（detail.md 第3.3節）。
- `accepts` は `L/RefinementCheck.lean` の `accepts` と `L/ExternalCheck.lean` の `externalCheck` の篩の部分に一致する。内側を先に検査し、sort の無い層は self を代入せずに環境だけで評価し（`p.closedTrue`）、sort のある層で項にできなければ偽、評価不能は偽、`ProofStop` と形の食い違いは `Stop::Internal` である。処理系の `Ty::refined` は篩を一つに平坦化するが、閉じた評価の連言は各層の評価の論理積と同じ値になるので、Lean の入れ子の `.refined` の検査と一致する。
- `externalCheck` は値の外形（定数の型、bytes の範囲、handle の型番号、構成子の所属）も確かめて偽を返すが、処理系は外部の値を型付きの変換（`from_wasm`）で作るので、外形の食い違いは `Stop::Internal` にしている。これは第5.0節の指示どおりである。外部の結果型に関数型・型変数は現れない（`src/external/types.rs` の `validate` が断る）ので、Lean の `| _ => false` の腕に当たる形は届かない。
- `Observation.keyCode?`・`mapSize`・`setSize` と `KeyView::Counted`: `r30.10a/results.md` の照合の表を、`src/runtime/map/keys.rs` と `src/base/decimal.rs` の `cmp_num` と比べて読んだ。Decimal の尺度の違い（`1.0` と `1.00`）を同じ鍵にする点、Float を鍵にしない点、data の鍵の構成子の名前の点は表のとおりである。`KeyView::Counted` は、処理系の Map・Set の鍵が処理系の等しさで一意であり、その等しさが `keyCode?` の等しさと一致することを前提に、項目の数を大きさとする。表の行（整数・Character・Boolean・Unit・String・Bytes・Decimal・List・data・Map・Set を鍵に含む型）で前提は成り立つ。鍵の型に Opaque を含む場合は Full に戻し、Lean と同じく評価不能にしている。総当たりの照合ではない点は results.md の記述のとおりである。
- 計画の構築（R30.10）: 外部の結果の述語の `Bound(k)`（k ≥ 1）を「最後から k 番目の引数」に写す（`environment`）。処理系の篩の self は基の型の中へ入らない（`Ty::shift_values` の注記）ので、結果型のどの深さの層でも `Bound(1)` は最後の引数を指し、Lean の `Tel` の数え方と一致する。data の欄の型は値の自由変数を持てない（`base_reads_earlier_field`、E0480。Lean の `cd.args.all (wfTy 0 cd.ntys 0)`）ので、欄の層の述語の `Bound(k ≥ 1)` を外部の引数へ取り違える形は作れない。

## 取りまとめの二点（見てほしい点3）

- (a): 所見2。Lean の表層と核は受理する。処理系が Lean より狭い点である。
- (b): 所見8。

## 後の単位への申し送り（見てほしい点4）

| 項目 | 置いた単位 | 使う単位（計画） | 外す単位が計画にあるか | 外し忘れの危険 |
|---|---|---|---|---|
| `read_path_bases`・`option_payload`（`scope/bases.rs`） | R30.05 | R30.14（手順 (1)） | 無い。R30.14 の「触るファイル」に `bases.rs` が無い | 低い（使うとコンパイルの誤り）。止まる危険がある |
| `at.rs` の `AtFailure`・`AtOriginal`・`AtDetail`・`alloc_at_error` ほか | R30.09 | R30.14 | 無い。`at.rs` は「触るファイル」にあるが、外す作業が書かれていない | 低い。項目ごとの属性なので外す行が多い |
| `types::check_plan` | R30.10 | R30.23・.26 | 無い。R30.23 の「触るファイル」に `src/types/mod.rs` が無い | 低い。止まる危険がある |
| `typeck::check_plan_view` | R30.10 | R30.23・.26 | 無い。`src/typeck/mod.rs` が無い | 同上 |
| `runtime::refine_check` | R30.10a | R30.24・.26 | R30.26 は `src/runtime/mod.rs` を触るが外す作業は書かれていない。R30.24 には無い | 同上 |

所見1の修正案のとおり、各単位の「触るファイル」と完了条件に加え、R30.31 の段の検査で grep する。

## 第5.2節の各行の判定の案（見てほしい点5）

| # | 判定の案 | 根拠 |
|---|---|---|
| C1 | 確かめた形 | PathIn の保持値は一欄の RECORD のまま。`refine_check.rs` の `target` も一欄を読む |
| C2 | 確かめた形 | RequestIn は三欄のまま。`target` は三欄と要求の五欄を確かめる |
| C3 | 確かめた形 | `r30.03/readers.md` と R30.03 の完了条件 |
| C4 | 確かめた形 | R30.04 で `RunInput.path_env` と `IoServices::path_env` を実装し、6つの実装を追随した |
| C5 | 確かめた形 | `IO_BUILTINS_WITHOUT_OPERATION` と `tables.rs` の `scoped_builtin` の限定、`bytecode::codegen::tests::io_builtin_without_operation_is_listed` |
| C6 | 確かめた形 | `scope/bases.rs` は構成子の値だけで作り、`runtime/heap` の内部の層を変えていない |
| C7 | 確かめた形 | `Proto.range_params`、`BuiltinRef.hidden`・`RangeArg`、生存情報の `arity + hidden`、検証器、VM の `resolve_call_ranges`、待つ IO の `call_ranges` が枠から読み直す。呼び出しの並び（辞書・範囲の値・通常の引数）は signatures.md 第4.2節の配置どおりで、止める条件 (6) に当たる計画外の変更ではない |
| C8 | 確かめた形 | `OpInfo.arity`・`MethodInfo.arity` に範囲の値を含め、`ClauseDesc`・`MethodInfo` に欄を足していない。VM は節とメソッドの引数の数を `num_params` と照合する |
| C9 | 確かめた形 | R30.09 のタグ、`scope_error_tags_match_declaration_order`、Show の腕、`at_failure_is_exhaustive` |
| C10 | 確かめた形 | `types::check_plan` は `types`・`base` だけを読み、`runtime::refine_check` が `proof::closed` を読む。ただし `#[cfg(test)]` のため通常のビルドでの依存はまだ無い（所見1） |
| C11 | 群 A の対象外（R30.26 で判定） | 外部の試験の部品の確かめは R30.26 の担当 |
| C12 | 群 A の対象外（R30.23 で判定） | 期待型からの推論は R30.23 の担当 |
| C13 | 確かめた形（入力の所在） | 計画の入力の所在は確かめた。接続は R30.23・.26 |
| C14 | 確かめた形（経路） | 接続は R30.26 |
| C15 | 確かめた形 | `types::check_plan::tests::environment_slots_follow_binders`、`runtime::refine_check::tests::environment_changes_the_result`。de Bruijn の写しは本書の「Lean との一致」の R30.10a の節 |
| C16 | 確かめた形 | `recursive_data_plan_is_finite`、`recursive_values_follow_lean`。多相再帰でも宣言の行は ADT の数 |
| C17 | 前半は確かめた形、テストの入口の原型は群 A の対象外（R30.17） | — |
| C18 | 確かめた形 | R30.04a |
| C19 | 確かめた形 | `check_plan_view.rs` の `ctor_fields`、`data_field_refinement_reaches_plan_from_source` |
| C20 | 確かめた形 | `environment_shapes_follow_variable_types` |
| C21 | 確かめた形 | R30.10 の `ObservesUnobserved`・`TypeArgsLe` の読み取り（`r30.10/results.md` の手順 (3c)）、R30.10a の鍵の等しさの表。どちらも定義の読み取りで、総当たりではない |
| C22 | 確かめた形 | R30.05b の `EffectDef.issuers`、`issuer_effects`、`environment_handler_keeps_issuer_effect` |

止めた形の行は無い。C11・C12・C17 の後半は群 A で確かめる対象でないので、`r30/results.md` の群 A の節には「対象外（担当の単位）」と書くことを勧める。

## 黙って弱める形の点検（見てほしい点1）

第5.0節の一覧の各形について、次の箇所を読んだ。

| 形 | 読んだ箇所 | 結果 |
|---|---|---|
| 範囲を Top・空の列・最初の具体化で埋める | `emit.rs` の `range_args`・`range_values`・`hidden_ranges`・`top_function_value`・`builtin_into`・`op_into`、`refinterp/eval.rs` の `close_ranges`・`named_function`・`bind_clause_ranges` | 開いた番号は枠のレジスタか捕捉から読み、無ければ `internal(..)`・`Stop::Internal`。Top で埋める箇所は所見10の既存の二つだけ |
| 検査を外す | `vm/dispatch.rs` の `resolve_call_ranges`（番号の順、上限、整数でない値、範囲の表の外）、`refinterp` の範囲の数と種類の照合 | 検証器の有無によらず実行時に確かめる |
| 失敗を真や Ok にする | `refine_check.rs` の `accepts`（評価不能は偽、項にできない sort 付きの層は偽）、`environment`（欠落は `Stop::Internal`） | 該当なし |
| 外形が想定と違うと正常に抜ける | `refine_check.rs` の `constructor`・`scalar`・`target`、`bases.rs` の `read_path_bases` | 全て `Stop::Internal` |
| 生成の時点の見え方で後段を省く | 生存情報（`liveness.rs` の `Prim`・`Io` の `arity + hidden`、`Perform`・`Method` の arity）、待つ IO の開始と完了の両方の `call_ranges`、参照インタプリタの範囲の環境（Lazy・閉包・節・メソッド） | 両方の経路で同じ範囲を渡す。参照インタプリタの `open_ranges_match_vm` が範囲を観測する出力で比べる |
| 層や義務を捨てて受理する | `check_plan.rs` の `refined`・`con`・`declarations`（`outer_only` の扱い）、`has_refinement`、`check_observations` | 外側だけの検査では Lean の `accepts` と同じく外側の層だけを置く。全入れ子では欄・型引数・鍵・値の層を全て置く |
| 試験を弱める | 試験の差分の削除行（`git diff 46f3ff1ea..HEAD` の `-` の行） | 消えたのは「開いた範囲をコード生成で止める」三つの試験と、旧制約の行の分類の書き換え（`resolve/tests.rs` の発行の行を別の分類へ移し、他の行の旧制約を保つ）。どちらも計画の名指しどおり。交換器の照合はむしろ強くなった（`filter_map` を `expect` へ） |

## 範囲と限界

- 試験・ビルド・Lean の評価は実行していない。work の結果は依頼の前提として扱った。
- `Trait.bnt` の At の Show（J-R30-4、D61）は、secrets の要約の条件（解析後と元の入力の両方を見る）と上限の処理の形だけを読み、文言と上限の値の照合はしていない（R60 の担当）。
- R30.03 の読者の分類（`readers.md`）は、行数の照合を results.md の記録に依った。
