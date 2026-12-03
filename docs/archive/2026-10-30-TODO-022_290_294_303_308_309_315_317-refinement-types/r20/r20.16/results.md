# R20.16 登録済みの論理補題の候補（B01〜B07）と B01・B02 の検査

2026-11-13。基準のコミット B_WORK は `8de11fafc3f881d852bfc339c2a6b4a4e0afc145`、ブランチは `m014/r20.16`。`<repo>` はこの作業ディレクトリを指す。git の状態を変える操作（commit・checkout・branch・stash・reset など）はしておらず、読むだけの `git log`・`git diff`・`git status` を使った。コミットと取り込みは取りまとめが行う。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/proof/mod.rs` | 一行 `pub mod builtin;` を足した |
| `crates/benitoite/src/proof/builtin/schema.rs`（新規） | Lean の `BuiltinSchema.candidates` のうち B03〜B07 の候補（`measureNonnegative`・`booleanApart`・`compareComplement`・`charactersSubset`・`constructorApart`）を、引数の複製と節の生成を数えながら Lean と同じ順と形で作る `candidates` を置いた |
| `crates/benitoite/src/proof/builtin/mod.rs`（新規） | Lean の `PreparedLeaf.checkRaw` を写す `check_raw` を置いた。`closed`・`lengthNonnegative` の腕と、参照を空に限って候補との構造一致で照合する一般の腕を持つ。完了条件の 3 件と、計上の停止を見る 1 件のテストを同じファイルの `#[cfg(test)] mod tests` に置いた |

触ったファイルはこの 3 ファイルだけである。署名の型の欄・構成子・関数の引数と戻り値は変えていない。公開の追加は `pub mod builtin;`・`builtin::schema::candidates`・`builtin::check_raw` だけで、いずれも signatures.md 第14.1節・第14.4節の署名どおりである。非公開の補助（`FactReader`、候補を作る補助の関数）を足した。テストのための差し込み口は足していない。

## 実装の概要

- **候補（`schema::candidates`）**: Lean の `BuiltinSchema.candidates` の B03〜B07 の腕をそのまま写した。B03 は `measures` の 7 種の `0 ≤ measure(m, t)`、B04 は `[false, true]` の順の 2 候補、B05 は `scalarSorts`（character・decimal・float64・float32・boolean・string・unit）の等号・非等号の補元 14 と、順序を持つ character・decimal の 8 の計 22、B06 は `lo' ≤ lo` かつ `hi ≤ hi'` のときの 1、B07 は `Term::String(c)`・`Term::String(d)` の字面が異なるときの 1 である。B07 の構成子の名前は `ConName::from_text` で作った。
- **計上**: 候補に引数の項が現れるたびに `proof::term::clone_term` で複製し、項と述語の節を一つ作るごとに `Operation::Element` を、その仕事の直前に数える。B07 の字面の比較は byte ごとに `ReadByte`・`CompareByte` を、`ConName::from_text` の字面の写しは `ReadByte` を数える（`proof::closed` の `copy_constructor` と同じ）。上限が尽きたら節を作らずに `Err(ProofStop::StepsExhausted)` を返す。
- **葉の検査（`check_raw`）**: `closed` は `closed_true` だけで判定し、引数と参照を読まない。`lengthNonnegative` は `closed_true` に加えて `Le(Integer(0), Measure(ListLength, _))` の形を要求する（J-R20-11 の特別扱い）。他の補題は参照が空のときだけ候補を作り、`pred_eq` の構造一致を候補の順に試す。候補が空の補題の葉は受理されない。
- B08〜B12・`fieldAtom`・`measured` の候補は、単位の手順のとおり空の列を返す（Lean の `candidates` の `_ => []` に当たる扱い。単位の節が .17〜.19 で足すと定めている）。`sameObservation` の参照付きの腕もこの単位では一般の腕（参照は空に限る）で扱い、参照がある葉は受理しない。受理を広げる側ではなく狭める側である。
- `unwrap`・`expect`・添字・`as` の数値変換・`todo!()`・`unsafe` は本番のコードで使っていない。テストのモジュールの中だけで `unwrap`・`.clone()`・添字を使っている。
- **段**: 署名に段の指定が無いので、`candidates` と `check_raw` は `Phase::Search` で数える。閉じた評価（`proof::closed`）も段の引数を持たず `Phase::Search` で数えており、それに合わせた。証明書の検査から `check_raw` を呼ぶときも、この関数の仕事は `Search` として記録される。

## 完了条件の結果

各完全名の実行では `running 1 test` と `test <名前> ... ok` も出力された。次の表は `test result` の行を写したものである。外側の時間は計測していない（いずれも直前のビルドの後の実行で、0.00 秒台である）。

| # | 完了条件の完全名 | 実行したコマンド | 出力の行 | 終了 |
|---|---|---|---|---:|
| 1 | `proof::builtin::tests::candidates_b01_to_b07_match_lean_registry` | `cargo test -p benitoite --lib -- --exact proof::builtin::tests::candidates_b01_to_b07_match_lean_registry` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 0.00s` | 0 |
| 2 | `proof::builtin::tests::closed_and_length_leaves_ignore_unused_arguments_like_lean` | `cargo test -p benitoite --lib -- --exact proof::builtin::tests::closed_and_length_leaves_ignore_unused_arguments_like_lean` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 0.00s` | 0 |
| 3 | `proof::builtin::tests::altered_leaves_are_rejected` | `cargo test -p benitoite --lib -- --exact proof::builtin::tests::altered_leaves_are_rejected` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 0.00s` | 0 |

### 完了条件の表の行の一覧

- `candidates_b01_to_b07_match_lean_registry`: Lean の `R/BuiltinLogicExamples.lean` の `samples`・`registry` の B01〜B07 の 7 行。行は B01 `closed`（registry 1）・B02 `lengthNonnegative`（1）・B03 `measureNonnegative`（7）・B04 `booleanApart`（2）・B05 `compareComplement`（22）・B06 `charactersSubset`（1）・B07 `constructorApart`（1）。行ごとに Lean の宣言 `samples` の葉と `registry` が作る候補の並び（数と位置ごとの形）を比べ、候補を一つずつ `check_raw` に通して受理されること、`falsity` に差し替えた葉が拒否されることを確かめる。比べる入口は `proof::builtin::check_raw`（Lean の `PreparedLeaf.checkRaw`）。証明書全体の `Certificate.check` はこの段に無いため通さない（raw の葉だけを比べる）。
- `closed_and_length_leaves_ignore_unused_arguments_like_lean`: `closed` の行は `truth`・`0 ≤ 1`（未使用の引数 4 個と参照 3 個を付ける）、`lengthNonnegative` の行は `0 ≤ len([])`（同じく未使用の引数と参照を付ける）と、拒否の行 `0 ≤ x`（`closed` と `lengthNonnegative`）・`0 ≤ 1`（`lengthNonnegative`）・`0 ≤ bytesLen("ab")`・`0 ≤ len(x)`・`len(x) ≤ 0` である。参照を読む入口は呼ばれたらテストを失敗させる。
- `altered_leaves_are_rejected`: Lean の `alteredLeaves` の 6 行をそのまま写した。1 行目 `charactersSubset`（端点の包含が逆）、2 行目 `constructorApart`（名前が同じ）、3 行目 `scalarOrder`（推移の結論の取り違え）、4 行目 `scalarOrder`（string の順序の推移）、5 行目 `sameObservation`（参照が二つ）、6 行目 `sameObservation`（参照先が連言）。

## 完了条件の外に足したテスト

| 完全名 | 内容 | 実行したコマンド | 出力の行 | 終了 |
|---|---|---|---|---:|
| `proof::builtin::tests::candidates_stop_at_the_limit_before_building` | `compareComplement` の 22 候補を十分な上限で作り、使用数 `used` を測る。上限 `used - 1` では `StepsExhausted` で止まり、上限 `used` では成功する。節を作る直前に数えていること（仕事を終えてから数を引かないこと）を守る | `cargo test -p benitoite --lib -- --exact proof::builtin::tests::candidates_stop_at_the_limit_before_building` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1625 filtered out; finished in 0.00s` | 0 |

完了条件の 3 件には計上の停止を見る項目が無い。共通の指示の 3 の「上限を見ずに処理を終えてから引く」を書かないことを、候補の生成でも確かめるために足した。表の行は無い（一つの契約である）。

## test-audit（作成時の関門の四つの問い）

問いは SKILL.md の文のまま写す。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

### `candidates_b01_to_b07_match_lean_registry`

1. Lean の `samples`・`registry` の B01〜B07 の 7 行について、候補の数・並び・形が Lean と同じであること、各候補の葉が受理され、`falsity` の葉が拒否されることを守る。B01・B02 は候補が空で、元の葉が `check_raw` を通ること。
2. 候補の順を入れ替える（B03 の measure の順、B05 の sort の順、B05 の lt/ge と le/gt の向き）、補元の `implies` の左右を逆にする、`charactersSubset` の端点の向きを逆にする、`constructorApart` の名前を `from_text` で作らず束縛の番号にする、形だけで受理する、集合として比較する（位置を無視する）、参照を付けても受理する、といった退行で失敗する。
3. `proof::builtin` は新しく、既存のテストは登録済みの補題の候補も `check_raw` も通さない。`proof::closed` のテストは `pred_eq` による候補の照合を行わない。持ち主の境界は `proof::builtin::schema::candidates` と `proof::builtin::check_raw` である。
4. 要しない。公開の `candidates`・`check_raw` と既にある `with_meter` だけを使う。

### `closed_and_length_leaves_ignore_unused_arguments_like_lean`

1. `closed`・`lengthNonnegative` の腕が未使用の引数と参照を許し、閉じていない述語・長さの形でない述語・measure の違う述語を受理しないことを守る。参照を読む入口を呼ばないことも守る。
2. 参照を空に限る一般の腕へ `closed`・`lengthNonnegative` を落とす、`lengthNonnegative` の形の検査を落とす、`closed_true` を通さずに形だけで受理する、measure の種類を見ない、引数や参照を読み始める、といった退行で失敗する。
3. `proof::closed` の `closed_true` のテストは閉じた評価だけを見て、`check_raw` の特別扱いを通さない。`proof::builtin` の他のテストは引数と参照を空にした葉だけを使う。持ち主の境界は `proof::builtin::check_raw`。
4. 要しない。公開の `check_raw` と既にある `with_meter` だけを使う。事実を引く入口は署名に元からある引数であり、テストのための追加ではない。

### `altered_leaves_are_rejected`

1. Lean の `alteredLeaves` の 6 行の葉を `check_raw` が拒否することを守る。
2. 端点の包含の向きを見ない、同じ名前の `constructorApart` に候補を作る、scalarOrder の表に string の順序や誤った結論の行を足す、参照の数を無視する、参照先が連言でも受理する、といった退行で失敗する。3・4 行目は B09 の候補が、5・6 行目は `sameObservation` の参照の腕が入った後も、Lean の規則で偽になる。
3. `candidates_b01_to_b07_match_lean_registry` は正しい葉の受理だけを見て、近い改竄の拒否を見ない。`closed_and_length_leaves_ignore_unused_arguments_like_lean` は閉じた葉・長さの葉だけを見る。持ち主の境界は `proof::builtin::check_raw`。
4. 要しない。公開の `check_raw` と既にある `with_meter` だけを使う。

### `candidates_stop_at_the_limit_before_building`

1. 候補の生成が、節を作る直前に `Operation::Element` を数え、上限が尽きたら候補を返さずに `StepsExhausted` で止まることを守る。使用数 `used` で成功し、`used - 1` で止まること。
2. 候補を作り終えてから節の数を足す、上限を見ずに複製する、上限の判定を使用数の加算の後に行う、といった退行で失敗する。
3. 完了条件の 3 件は受理・拒否の結果だけを見て、計上器の停止を見ない。`proof::term` と `proof::closed` の計上のテストは、この関数を通さない。持ち主の境界は `proof::builtin::schema::candidates`。
4. 要しない。公開の `candidates` と既にある `with_meter` だけを使う。

## 局所の検査

| 検査 | 実行したコマンド | 出力・終了 |
|---|---|---|
| 途中の検査 | `cargo test -p benitoite --lib proof::builtin` | `running 4 tests`、`test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1622 filtered out; finished in 0.00s`、終了 0 |
| ビルド | `cargo build -p benitoite --all-targets` | `Finished dev profile [unoptimized + debuginfo] target(s) in 18.34s`、終了 0 |
| clippy | `cargo clippy -p benitoite --all-targets -- -D warnings` | 一度 `type_complexity`（`check_raw` の事実を引く入口の型）と `useless_vec`（テストの行の並び）で失敗した。非公開の型の別名 `FactReader` と配列に直した後の実行は出力なし、`Finished dev profile [unoptimized + debuginfo] target(s) in 13.76s`、終了 0 |
| 整形 | `cargo fmt --all -- --check` | 一度 `builtin/mod.rs` に差が出たので `cargo fmt --all` で直し、確かめ直して出力なし、終了 0 |

20 分を超えたコマンドは無い。この単位の完了条件に「長いテスト」の指定は無い。

## 共通の指示の 9 の grep

`git diff 8de11fafc3f881d852bfc339c2a6b4a4e0afc145 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))'` の出力は 0 行である。`git diff` は追跡されていない新しいファイルを含まないため、同じ正規表現を新しい 2 ファイルにも当てた（`grep -nE '(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|\.clone\(\))' crates/benitoite/src/proof/builtin/schema.rs crates/benitoite/src/proof/builtin/mod.rs`）。出力は `builtin/schema.rs` の 4 行と `builtin/mod.rs` の 35 行で、`mod.rs` の 35 行はすべてテストのモジュールの中である。

テストのモジュールの外の行と理由:

```text
crates/benitoite/src/proof/builtin/schema.rs:299:    Ok(Term::Measure(measure.clone(), Box::new(argument)))
crates/benitoite/src/proof/builtin/schema.rs:314:        sort: sort.clone(),
crates/benitoite/src/proof/builtin/schema.rs:315:        op: op.clone(),
crates/benitoite/src/proof/builtin/schema.rs:343:        constructor: constructor.clone(),
```

- 299 行目の `Measure`、314 行目の `Sort`、315 行目の `Comparison` は固定幅の値で、複製は O(1) である（signatures.md 第1.3節の可変長の型の一覧に無い）。
- 343 行目の `ConName` は宣言された名前なら束縛の番号の複製、字面なら `Arc<str>` の複製で O(1) である。字面の byte の写しは `copy_name` が `ReadByte` で数えており、この複製は数えない。

## 計画からのずれと申し送り

- **完了条件の外のテスト**: `candidates_stop_at_the_limit_before_building` を足した（上の「完了条件の外に足したテスト」）。完了条件の 3 件は結果だけを見るため、共通の指示の 3 の「上限を見ずに処理を終えてから引く」を書かない契約を別に置いた。
- **`FactReader` の別名**: `check_raw` の事実を引く入口の型が clippy の `type_complexity` に当たったので、非公開の型の別名 `FactReader` を置いた。公開の署名の型（引数と戻り値）は signatures.md 第14.4節のままである。`#[allow]` は使っていない。
- **段**: signatures.md は `candidates`・`check_raw` に段の引数を与えていないので、両方を `Phase::Search` で数える。`proof::closed` の公開の関数も同じ理由で `Phase::Search` を使っている。証明書の検査から `check_raw` を呼ぶと、その仕事の段の印は `Search` になる。取りまとめが段の印を `CheckCertificate` に分ける必要を認めるなら、署名に段を足す変更になるので、この単位では変えていない。
- **B08〜B12・`fieldAtom`・`measured` の空の候補**: 単位の手順のとおりである。`sameObservation` の参照付きの腕もこの単位では一般の腕で扱い、参照がある葉を拒否する。これは Lean より狭い側で、受理を広げない。.17 が B08〜B12 の候補を、.18 が `fieldAtom`・`measured` の候補を、.19 が `sameObservation` の参照付きの腕を足すと、この単位で拒否している葉のうち Lean が受理するものだけが受理に変わる。
- **`alteredLeaves` の行**: 完了条件は「該当行」と書くが、Lean の 6 行をそのまま写した。3・4 行目（scalarOrder）は B09 の候補が、5・6 行目（sameObservation）は参照の腕が入った後も Lean の規則で偽になるので、テストは後続の単位でも成り立つ。1・2 行目はこの単位の B06・B07 の候補を直接見る。
- **事実を引く入口**: `check_raw` の `fact` はこの単位では呼ばない（`_fact` と名付けた）。唯一の利用者は `sameObservation` の参照付きの腕（.19）であり、署名の引数は変えていない。
- 文書と写しの食い違いは見つからなかった。`units.md` の節・signatures.md 第14.1節・第14.4節・Lean の `BuiltinSchema.candidates`・`PreparedLeaf.checkRaw`・`BuiltinLogicExamples.lean` の `samples`・`registry`・`alteredLeaves` は、この実装の範囲で一致している。

## 取りまとめの点検と検査（2026-11-13）

- 実装の担当: DeepSeek V4.1 Flash（新しいセッション）。外側の時間 539 秒。
- 点検: `check_raw` は Lean の `PreparedLeaf.checkRaw`（`BuiltinLogic.lean` 237 行目）と同じ腕で、`closed` は `closed_true` だけ、`lengthNonnegative` は `closed_true` と `0 ≤ listLength(_)` の形、その他は参照が空のときだけ候補との構造一致（`pred_eq`）を候補の順に試す。候補が空の補題（B08〜B12・`fieldAtom`・`measured`）と、参照付きの `sameObservation` はまだ受理しない（Lean より狭い側。.17〜.19 で足す）。
- 完了条件の 3 件を取りまとめが実行し直し、各 `test result: ok. 1 passed`。
- work: `scripts/check.sh --level work --base 8de11fafc3f881d852bfc339c2a6b4a4e0afc145 --only fmt,lint_default,lib_default,source_rules,skill_generated,spec_tally`。`selected checks passed`、外側の時間 107.56 秒。lib は `1597 passed; 0 failed; 29 ignored`。
