# R40.13 実装の結果

現在の6形の判断は末尾の「R40-L.13f の後」を参照する。それより前の節は各単位を実施した当時の記録である。

2026-11-20。B_WORK と検査時の HEAD は `59346f1b9251ff3af547dbfb186241e81d539a38`。作業木は `<repo>`、ブランチは `m014/r40.13` である。git の書き込み操作は行っていない。

指定した実装と完了条件の試験を終えた。Lean が証明書の鍵の共有で断る直接の return を処理系が受理する5件を第4節に記録した。この差を含めて P1 が成立したとは報告しない。依頼の補足に従い、この所見では作業を止めず、規則・証明書の仕組みは変更していない。

## 1. 変更したファイルと範囲

| ファイル | 変更と理由 |
|---|---|
| `crates/benitoite/src/typeck/refine_lower.rs` | 署名どおりの PublicProjection と PUBLIC_PROJECTIONS の9行を追加。標準の関数の束縛から標準の record の欄を引き、既存の FieldRef と Term::Field へ写す。List.length の引数の欄の連鎖でも同じ表を使う |
| `crates/benitoite/src/typeck/tests/refinement.rs` | public_projections_follow_lean_rows を追加。型検査の出力の引数の篩を、Lean の独立した欄番号・sort・観測の項と比較する |
| `crates/benitoite/tests/refinement_domains.rs` | 公開射影の形B・形E、引数の篩の逆変、表外の get、R40.12 から移した5行の受理・拒否を3試験に追加 |
| `r40/r40.13/results.md` | この記録 |

Rust の差分は指定された3ファイルだけである。標準の宣言・本体・公開API・既存試験の期待は変更していない。標準のソースを変えていないため、gen_skill、標準の4試験の個別実行、desugar_export 全件はこの単位の追加の完了条件に該当しない。標準の4試験自体は最後の lib 全件に含まれる。

再帰の呼び出しの局所を増やさないよう、欄を作る処理を inline(never) の lower_field_call へ分け、lower_call 自体にも inline(never) を付けた。表から束縛を引く処理も inline(never) の補助にした。measure の欄の連鎖は既存の Vec で走査し、組み立てるときに受け手の所有型を検査する。篩の比較と sort の既存の規則を維持し、List の2名の直接の比較を許していない。

標準の関数の BindingId と一致したときだけ表を使う。同じ綴りの利用者の関数は対象にならない。表外の呼び出しは既存の診断へ進み、対象の標準の record・欄が欠けていれば内部診断を返す。失敗を True や Top へ写す処理はない。元の lower_call の二つ目の Field 判定は一つ目と同条件の到達しない分岐だったので、欄の組み立てを補助へ分ける際に一つにまとめた。実際に通る欄の欠けの診断・受け手の検査は維持した。

## 2. Lean の根拠と入力の一致

R40.12 の結果は [../r40.12/results.md](../r40.12/results.md) の第9節、特に9.3・9.4・9.10を読んだ。移管された requireLength の3行と integerClaimDef の2行を実施した。

R40-L.08a・.08b は、依頼の読み取り用の作業木から `git show 9816b89d4:<path>` で読んだ。対象コミットは `9816b89d4c3db33ab291ab97db2c1181a9a2d3f6`。対象は次の4文書である。

- `formal/Benitoite/Release/Refinement/Surface/RangeProjectionEntryExamples.lean`
- `formal/Benitoite/Release/Refinement/Surface/Predicates.lean` の rangeProjectionFields・projectionTermOf
- 改造の `r40/r40-l.08a/reading.md`
- 改造の `r40/r40-l.08b/classification.md`

分類は「名前から項への対応の形式化」であり、R40-L.08c は不要である。rangeProjectionFields の9行と Rust の表の集合・順序を一致させた。rows_refs・rows_measures・rows_names・rows_composed・projectionTermOf_rows と agreement が、欄の写しと契約上の観測の根拠である。List の2名は欄の List 自体を写し、契約が持つ長さの一致を測度の下でだけ使う。

核の型付けだけを根拠にしていない。例の standardKey は PublicNames.safeEntries の composed を選び、standardDecl は StandardModel.program の defs から宣言を読む。input はその宣言を D.funs に足し、builtinSource を standard (StandardModel.program []) とする。entry は certifiedInput と source を実際の CheckAccept.checkProgramAccepted へ渡し、accepted・rejected はこの entry の結果を読む。下の期待はこの経路の #guard の字面から定めた。Lean のビルド・長い形式化の比較は実行していない。

### 2.1 9行の表と形B・形E

以下の `c` は関数の最初の引数である。各 owner の末尾の型引数を除いた名が FieldRef の owner・constructor になる。篩の中の `c` は Bound(1)、篩の束縛 `r` は Bound(0) である。

| 公開名 | c の型 | 欄・位置・sort | Lean の行 | 形B false / true | 形E false / true |
|---|---|---|---|---|---|
| Range.minimum | Range.CheckedInteger | minimum・0・integer | minimumRow | 受理 / E0474 | 受理 / E0474 |
| Range.maximum | Range.CheckedInteger | maximum・1・integer | maximumRow | 受理 / E0474 | 受理 / E0474 |
| Range.value | Range.CheckedInteger | value・2・integer | valueRow | 受理 / E0474 | 受理 / E0474 |
| Range.lengthMinimum | Range.CheckedLength[Integer] | minimum・0・integer | lengthMinimumRow | 受理 / E0474 | 受理 / E0474 |
| Range.lengthMaximum | Range.CheckedLength[Integer] | maximum・1・integer | lengthMaximumRow | 受理 / E0474 | 受理 / E0474 |
| Range.checkedLength | Range.CheckedLength[Integer] | length・2・integer | checkedLengthRow | 受理 / E0474 | 完了条件の表には置かず、第4節で false を探った |
| Range.lengthValues | Range.CheckedLength[Integer] | values・3・list | lengthValuesRow | 受理 / E0474 | 完了条件の表には置かず、第4節で false を探った |
| Range.indexValue | Range.CheckedIndex[Integer] | index・1・integer | indexValueRow | 受理 / E0474 | 完了条件の表には置かず、第4節で false を探った |
| Range.indexValues | Range.CheckedIndex[Integer] | values・0・list | indexValuesRow | 受理 / E0474 | 受理 / E0474 |

`range_public_projection_annotations_follow_lean_entry` は上の表を持つ。9名×形Bの受理・拒否の18入力と、6名×形Eの受理・拒否の12入力の計30入力である。行ごとに Lean の定義名をコメントにした。入力の雛形は以下であり、NAME・T を表の行で置換する。これは reading.md の「R40.13 の行へ写す字面」および rowBoundDef・rowEqDef と同じである。

```benitoite
// 整数の形B（rowBoundDef row false）。true は <= を < にする。
import Benitoite.Unofficial.Range
function v(c: Range.T) -> Integer{r | Range.NAME(c) <= r}
  bind m <- Range.NAME(c)
  return m
end function
// List の形B。true は = を < にする。
function v(c: Range.T) -> List[Integer]{r | List.length(r) = List.length(Range.NAME(c))}
  bind m <- Range.NAME(c)
  return m
end function
// 整数の形E（rowEqDef row false）。true は = を < にする。
function v(c: Range.T) -> Integer{r | r = Range.NAME(c)}
  return Range.NAME(c)
end function
// List の形E。true は = を < にする。
function v(c: Range.T) -> List[Integer]{r | List.length(r) = List.length(Range.NAME(c))}
  return Range.NAME(c)
end function
```

処理系と Lean の表層構文の違い（import、型名の正規化、推論後の bind の型、引数の名前の標準の表記）を除き、結果の篩・引数・本体を同じにした。呼び出しは reading.md と同じ位置引数で書いており、標準の value / Lean の checked のラベルの差を本単位で変更していない。

public_projections_follow_lean_rows は9名を後続の引数 q の篩に置き、公開の TypeckOutput.decl_types の params[1] を比較する。これにより表の字面だけでなく、実際の注釈が各 FieldRef と List.length の観測へ写ったことを確認した。本体は Unit であり、未証明の値を結果の篩へ渡していない。

### 2.2 逆変の位置と表外の名前

| Rust の行 | Lean の入力・#guard | 期待・結果 |
|---|---|---|
| f の後続引数 x に Integer{v \| Range.minimum(c) <= v}、g が Range.value(c) を渡す | lowerDef / lowerValueDef、accepted | 受理 |
| g の自由な y: Integer を x に渡す | lowerDef / lowerFreeDef、rejected | E0474 |
| g の別の d: CheckedInteger の Range.value(d) を x に渡す | lowerDef / lowerOtherDef、rejected | E0474 |
| 結果の篩 r = Range.get(c) | projectionTermOf rangeDecls "Range.get" (.var 0) = none | E0469 |
| 結果の篩の無い get | elementDef true、accepted | 受理 |

これらは range_public_projection_parameters_follow_lean_entry の5入力である。checks.md 第10節に R40.13 専用の行は無いが、依頼の逆変の探りをこの3入力で確認した。期待型から自由な値や別の検査済み値へ事実を入れていない。

### 2.3 R40.12 から移した5行

根拠はこの作業木の `formal/Benitoite/Release/Refinement/Surface/CheckedRangeEntryExamples.lean` の同名の定義と #guard（359〜374行）である。requireLength の篩を `List.length(ys) = Range.checkedLength(c)` と書き、Lean の lengthField 2 を公開の観測から作る。

| Rust の行 | Lean の定義・#guard | 期待・結果 |
|---|---|---|
| checkLength(xs) の Ok(c) の腕で requireLength(c: c, xs: Range.lengthValues(c)) | requireLength / lengthDef、accepted | 受理 |
| 同じ射影を bind ys で受けてから渡す | requireLength / lengthBoundDef、accepted | 受理 |
| 別の checkLength(ys) の成功 d の lengthValues(d) を c に対する長さの要求へ渡す | requireLength / lengthOtherCheckedDef、!accepted | E0474 |
| checkInteger(0,9,v) の Ok(c) に CheckedInteger{q \| Range.minimum(q) <= Range.value(q)} の注釈を付ける | integerClaimDef false、accepted | 受理 |
| 同じ注釈を Range.value(q) < Range.minimum(q) にする | integerClaimDef true、!accepted | E0474 |

range_checked_annotations_follow_lean_entry の5入力である。成功・失敗の match の腕と局所の bind は同じで、関数名・局所名だけを読みやすい綴りにした。線形の推論だけを理由に未照合とした新しい受理入力は無い。

## 3. 完了条件と実行した検査

実行時は rtk proxy を前置して生の出力を得た。作業末の work は依頼どおり取りまとめが行うので、この担当は実行していない。コマンドが20分を超えたものは無い。

### 3.1 完全名の存在確認

| コマンド | 出力の行 |
|---|---|
| `cargo test -p benitoite --lib -- --list` | `2149 tests, 0 benchmarks` |
| `cargo test -p benitoite --test refinement_domains -- --list` | `57 tests, 0 benchmarks` |

次の各行が一覧に一度ずつあることを、成功の実行とは別に確認した。

```text
typeck::tests::refinement::public_projections_follow_lean_rows: test
range_public_projection_annotations_follow_lean_entry: test
range_public_projection_parameters_follow_lean_entry: test
range_checked_annotations_follow_lean_entry: test
```

### 3.2 完全名による成功と途中の検査

| 完了条件 | コマンド | 出力の行 |
|---|---|---|
| 9名の欄・観測の項 | `cargo test -p benitoite --lib -- --exact typeck::tests::refinement::public_projections_follow_lean_rows` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2148 filtered out; finished in 0.16s` |
| 形B・形Eの30入力 | `cargo test -p benitoite --test refinement_domains -- --exact range_public_projection_annotations_follow_lean_entry` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 56 filtered out; finished in 4.19s` |
| 逆変・表外の5入力 | `cargo test -p benitoite --test refinement_domains -- --exact range_public_projection_parameters_follow_lean_entry` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 56 filtered out; finished in 0.68s` |
| R40.12から移した5入力 | `cargo test -p benitoite --test refinement_domains -- --exact range_checked_annotations_follow_lean_entry` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 56 filtered out; finished in 0.69s` |
| 途中の篩の型検査群 | `cargo test -p benitoite --lib -- typeck::tests::refinement` | `test result: ok. 137 passed; 0 failed; 0 ignored; 0 measured; 2012 filtered out; finished in 8.38s` |

変更前の本番コードに新しい統合試験だけを置いて最初に実行したとき、minimum/B strict=false が E0469（a function call）で失敗した。実装後に同じ試験が成功した。最初の lib 試験のビルドでは、新しい期待を作る試験で sort を移動した後に読む E0382 が出た。試験側で sort を clone して修正し、期待・本番コードは変えず再実行した。上の篩の型検査群は修正後の成功である。

### 3.3 局所の検査

| コマンド | 終了 | 出力の行 |
|---|---:|---|
| `cargo build -p benitoite --all-targets` | 0 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 19.14s` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | `Finished `dev` profile [unoptimized + debuginfo] target(s) in 7.86s` |
| `cargo fmt --all -- --check` | 0 | `出力なし（rtk の hook 通知を除く）` |

fmt の前に cargo fmt --all で整形した。最終の fmt の確認は終了0である。

### 3.4 局所の検査の最後の lib 全件

`cargo test -p benitoite --lib` を最後に一度実行した。終了101。出力の行:

```text
test result: FAILED. 2110 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 110.48s
```

**sandbox の既知の失敗**は次の6件であり、ほかの失敗は無い。ソケットの操作が `PermissionDenied` / `Operation not permitted` になった。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

無視された33件は既存の ignore であり、本単位で ignore を追加していない。標準の4試験はこの全件で全て成功した。出力の行:

```text
test ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names ... ok
test pipeline::tests::cli_entry_checks_reachable_standard_bodies_only ... ok
test resolve::tests::all_stdlib_sources_resolve ... ok
test typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics ... ok
```

lib 全件の生の記録は一時出力のままとし、根拠になる件数・失敗名・出力行を本文に写した。生の記録のバイト数は 197111、SHA-256 は `9785bba43b991fdc68e3658dbc202db25f3214d99cecc8beaf18c9b137ad3d8b` である。


## 4. Lean が断る直接の return の探り

依頼の補足「処理系が Lean の断る形を受理するなら results.md に列挙して報告する（止めない）」に従い、形Dの2入力と形Eの3入力を試した。**5入力とも処理系の check が終了0になった。Lean の同じ入力は拒否である。** 形Eで拒否する3入力を完了条件の受理の表へ混ぜていない。期待を反転した試験も追加していない。

コマンドは各入力を一時の `.bnt` に保存して `target/debug/benitoite check <一時の入力>`。標準出力・標準エラー出力は空（rtk の hook 通知を除く）、終了0だった。CLI の入口のため、各入力の末尾に `function main() -> Unit` の本体 `()` を加えた。

| 入力 | Lean の #guard | Rust の結果 |
|---|---|---|
| D-minimum | rejectedAt [("v", rowDirectDef minimumRow)] [0,0,1] | 終了0 |
| D-indexValue | rejectedAt [("v", rowDirectDef indexValueRow)] [0,0,1] | 終了0 |
| E-checkedLength | rejectedAt [("v", rowEqDef checkedLengthRow false)] [0,0,1] | 終了0 |
| E-indexValue | rejectedAt [("v", rowEqDef indexValueRow false)] [0,0,1] | 終了0 |
| E-lengthValues | rejectedAt [("v", rowEqDef lengthValuesRow false)] [0,0,1] | 終了0 |

実際の5入力は次のとおりである（main は上記の共通部分）。

`D-minimum`:

```benitoite
import Benitoite.Unofficial.Range
function v(c: Range.CheckedInteger) -> Integer{r | Range.minimum(c) <= r}
  return Range.minimum(c)
end function
```

`D-indexValue`:

```benitoite
import Benitoite.Unofficial.Range
function v(c: Range.CheckedIndex[Integer]) -> Integer{r | Range.indexValue(c) <= r}
  return Range.indexValue(c)
end function
```

`E-checkedLength`:

```benitoite
import Benitoite.Unofficial.Range
function v(c: Range.CheckedLength[Integer]) -> Integer{r | r = Range.checkedLength(c)}
  return Range.checkedLength(c)
end function
```

`E-indexValue`:

```benitoite
import Benitoite.Unofficial.Range
function v(c: Range.CheckedIndex[Integer]) -> Integer{r | r = Range.indexValue(c)}
  return Range.indexValue(c)
end function
```

`E-lengthValues`:

```benitoite
import Benitoite.Unofficial.Range
function v(c: Range.CheckedLength[Integer]) -> List[Integer]{r | List.length(r) = List.length(Range.lengthValues(c))}
  return Range.lengthValues(c)
end function
```

Lean は、呼び出しの結果の部分型の義務と引数の篩の義務が同じ位置に現れ、証明書の鍵を共有するため断る。形Bの9行の受理は別に確認した。この5件の P1 の扱いは取りまとめへ申し送る。Rust の推論・Lean の証明書の鍵・交換は本単位で変更していない。

## 5. test-audit の作成時の関門

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。**

   公開の型検査の出力が Lean の9個の FieldRef と観測に一致すること、およびその篩を利用者が実際に注釈へ書いたときの受理・拒否を守る。後続引数の篩で自由な値と別の検査済み値を拒否し、Range.get を表へ混ぜないことも守る。移管された5行は成功値にある事実と別の成功値に無い事実を区別する。

2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。**

   公開の射影を一般の関数呼び出しとして拒否する、欄の owner・位置・sort を間違える、List.length の下で公開射影を写し忘れる、表を増減する、期待型の事実を自由な値へ入れる、異なる検査済み値の端点や長さを同一視する、get を一般の一引数関数として写す退行を捕まえる。変更前は形Bの最初の行が意図どおり E0469 で失敗した。

3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。**

   R40.12 の既存試験は宣言の署名と通常の式としての射影を確認し、利用者の篩の中の公開呼び出しを扱わない。型検査の公開出力の1試験で、独立した Lean の表への写しを比較する。統合の3試験は実際の注釈と呼び出しを pipeline に通し、名前解決・引数の文脈・制約の接続の危険を確かめる。非公開の補助を直接試していない。準備と診断の確認は既存の run_rows を使い、9行の形B・形Eは同じ表から入力を作る。

4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。**

   要しない。指定された PublicProjection の署名以外の公開API・注入フラグ・ラッパーを追加せず、実際の標準の宣言を読み、TypeckOutput と pipeline の診断で確認する。

追加の試験に深い入れ子・長いリストは無い。完全名で最も長い新規試験は形B・形Eの表で4.19秒であり、10秒を超えないため長い試験にしていない。試験の削除・ignore の追加・既存の期待の変更は無い。本番の Rust は追加122・削除19、Rust の試験は追加252・削除0である。

## 6. 共通の指示10の grep と差分の確認

実行したコマンド:

```sh
git diff 59346f1b9251ff3af547dbfb186241e81d539a38 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力の全2行:

```diff
+            .unwrap();
+            out.decl_types.get(binding).unwrap().params[1],
```

2行とも public_projections_follow_lean_rows の試験モジュールの中で、必須の標準の record と型検査の出力が無ければ試験を失敗させる。事実・義務を落として本番の受理を広げる処理ではない。試験モジュールの外の該当行は0である。

統合試験の形Eのループには、Lean が断る3名を形Eの受理表へ入れないための continue が一つある。形Bは9名全てを実行し、その3名の形Eは第4節で別に探った。これは検査器の事実・義務を捨てる処理ではなく、固定した試験対象の形を選ぶ処理である。find_map は表に対応する標準の欄の束縛を一つ引くだけで、欠ければ内部診断にする。述語や義務を省いて受理していない。

`git diff --check` は終了0だった。

## 7. 計画からのずれと申し送り

- units.md の写しと実ファイルの R40.13 の節・共通指示に食い違いは無かった。取りまとめの補足に従い、形Dの例を完了条件の受理表として使わず、形Bの9行と形Eの6行を使った。
- detail.md 第2節の表には「Lean も断る」という旧記述、同第7節には写しが未確定という記述が残る。units.md・依頼の補足・R40-L.08a/.08b の結果を正とした。担当範囲外の計画文書は変更していない。
- R40.12 から移管された5行は全て成功した。公開射影の署名を変える必要や、単位の外の受理の規則を変える必要は無かった。許可された Rust の3ファイルの外に追随の変更は無い。
- 形Dの2件と形Eの3件は、Lean が拒否して処理系が受理した。証明書の鍵の共有に関する P1 の差として取りまとめへ渡す。P1 が満たされた状態の取り込みかどうかは、この所見を含めて判断する必要がある。
- work の一括実行は未実施（取りまとめが担当）。Lean のビルド、check-formal.sh、gc-stress、golden は未実施。依頼の局所検査と lib 全件を実施した。sandbox の HTTP の既知の失敗は外で再確認する。golden の network/10入力を今回実行済みとは報告しない。
- private/AGENTS.md はこの作業木には存在しなかった。commit・checkout・branch・stash・reset・push 等の git の書き込み操作は行っていない。

## R40-L.13f の後

2026-11-20、RV-R40.B 軽-1 の処置として、この作業木の `formal/Benitoite/Release/Refinement/Surface/` の例を照合した。上記の古い記録にある「証明書の鍵を共有するために拒否する」という6形の状態は、R40-L.13f の取り込み後には次表へ変わった。呼び出しの結果の義務と実引数の義務が別の鍵を持つため、証明書付きで受理する。

| 形 | 現在の Lean の定義（Surface/ 以下） | 証明書なし | 核が検査した証明書付き |
|---|---|---|---|
| D: minimum | `RangeProjectionEntryExamples.rowDirectDef minimumRow` | 拒否 | 受理 |
| D: indexValue | `RangeProjectionEntryExamples.rowDirectDef indexValueRow` | 拒否 | 受理 |
| E: checkedLength | `RangeProjectionEntryExamples.rowEqDef checkedLengthRow false` | 拒否 | 受理 |
| E: indexValue | `RangeProjectionEntryExamples.rowEqDef indexValueRow false` | 拒否 | 受理 |
| E: lengthValues | `RangeProjectionEntryExamples.rowEqDef lengthValuesRow false` | 拒否 | 受理 |
| f2 | `CheckedRangeEntryExamples.integerLocalDirectDef` | 拒否 | 受理 |

処理系がこの6形を受理する判断と、証明書付きの Lean の判断は一致する。`refinement_domains::range_public_projection_annotations_follow_lean_entry` で外していた形 E の3名を表へ戻し、等号の受理と、それぞれの strict の拒否を検査する。形 D の2形と f2 は従来の探索で処理系の受理を確認した記録であり、この単位ではその3入力の試験を追加していない。

証明書なしの交換データを Lean が受理するとの主張はしていない。処理系の交換の書き出しは証明書を載せず、証明書の書き出しは plan.md・obligations.md の決定どおり R50 の範囲である。結果の記録と試験のコメントを更新し、受理・拒否の規則は変更していない。今回の試験の実行結果は [群の所見の処置](../r40-b-review/handling.md) に記す。
