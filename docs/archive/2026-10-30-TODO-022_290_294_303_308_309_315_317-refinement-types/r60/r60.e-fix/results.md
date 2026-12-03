# R60.E-fix の結果

2026-11-27。基準 B_WORK は `65a0760e8fff7447cd8404f1ee34d9ca8ebd7589` である。[群 E の処置表](../../reviews/RV-R60.E-handling.md)で受け持った 13 件を処置した。処理系の受理・拒否、診断の符号・件数・一次位置・文言、試験の関数名、台本の引数は変えていない。

## 所見ごとの処置

| 所見 | 処置 | 変更したファイル |
|---|---|---|
| 中-1 | `E0519/atomicCoverOnly/required` は Rust の必須判定にも Lean の受理段にも現れないため、Lean の理由を null、分類を `noLeanCounterpart` とした。`SHARED_SCOPE` は `notCovered`・`unknownSource`・`budgetExceeded` の三理由とし、効果の被覆の三理由は変えていない。 | `r60.21/rejection-reasons.json`、`r60.21/verify_rejections.py`、`r60.21/results.md` |
| 中-2 | 関数値の範囲の具体化を説明する 7 か所で、01-06「範囲付きの不透明標準型」と、拒否を説明する箇所では 02-10「診断の内部の表現」の `undeterminedRange` を引いた。Lean の `E_Fun` は規則名として節と分けた。 | `src/typeck/{scoped_calls.rs,scoped_calls_tests.rs,tests/refinement.rs}` |
| 中-3 | 出典・理由が空でないこと、名前の集合の差と重複が試験の対象であることを記した。表の理由の内容は人手で照合したものであり、試験は内容の妥当性まで判定しない。 | `src/prelude/tests.rs` |
| 軽-1 | 具体化に関する決定の根拠は中-2 の参照で示した。未使用のビルドと再試行の記録は 07-03「結果の保存と引用」を、NaN と符号の異なるゼロの比較は 01-12「標準契約と数値の正常応答」を引いた。設計書が選定を定めない評価ハーネスには、選定と除外の主体・日付・理由を記した。 | 中-2 のファイル、`scripts/check/formal_plan.py`、`src/proof/closed.rs`、`tools/skill-eval/{README.md,harnesses.json}`、`r60.19/results.md` |
| 軽-2 | レコードの欄の内側から先行欄を読む形と、篩付きの型を実装の対象とする形を断る根拠として、処理系が受理した比較対象を Lean の実入口でも受理するという P1 を 3 か所に戻した。P1 の照合を記す 07-04「篩を含む形式化の範囲」を引いた。 | `src/typeck/decls.rs`、`src/typeck/tests/refine_check.rs` |
| 軽-3 | 07-04 の用語に合わせ、「A1 の限界」と「A1 の信頼の範囲」を戻した。 | `formal/README.md`、`tests/desugar_export/interval/README.md` |
| 軽-4 | 存在しない節への参照 13 か所を、診断の理由・注記なら 02-10「診断の内部の表現」、機械向けの欄なら同章「JSON の形式」に直した。保留した E0401 に戻る箇所では、その規則がある 02-05「Scope の必須判定の入力」も引いた。 | `src/diag/{data.rs,scope_json.rs}`、`src/typeck/{scoped_calls.rs,scoped_calls_tests.rs,solve.rs,text.rs}`、`tests/refinement_domains.rs` |
| 軽-5 | Lean の `acceptRange` が返す三理由と、Lean の篩付きの受理が返さない `atomicCoverOnly`・`undeterminedRange` を区別した。効果上限の拒否では採否の一致を照合し、理由の一致には数えないと記した。 | `docs/design/07-quality/07-04-formal-semantics.md` |
| 軽-6 | `Trait.bnt` のコメントの後の宣言のバイト位置と、比較入力の `source`・`about`・`status` を K10 の確認事項に足した。 | `r60.19/results.md`、`r60.21/results.md` |
| 軽-7 | 試験内の型を `TryResultExpected` とした。宣言 1 か所と使用 34 か所を改名し、既存の試験関数とターゲット名 `l21_json` は維持した。 | `src/typeck/tests/refine_check.rs`、`r60.19/results.md` |
| 軽-8 | 範囲引数の群を作る条件を「角括弧に一つ以上あり、すべて範囲パラメータで、値パラメータがない」に限定した。値パラメータを持つ別名ではこの規則でまとめないと明記した。 | `docs/design/01-spec/01-06-type-system.md`、`docs/design/02-impl/02-04-resolver.md` |
| 軽-10 | Scope の段落の句点の後にあった余分な空白を除いた。 | `docs/design/03-interop/03-06-stdlib.md` |
| 軽-11 | 対応表を自己検査と同じ `r60.21/` に移した。台本は固定の深さでなくクレートの manifest を持つ祖先からリポジトリを求める。採取済み CLI の資料は結び付け表からの相対パスにした。 | `r60.21/{rejection-reasons.json,verify_rejections.py,c16-start.jsonl,c16-end.jsonl,results.md}`、`r60/results.md`。クレートの試験の場所にあった `rejection-reasons.json` は移動元 |

表の `src/` と `tests/` は `crates/benitoite/` から、他の単位の記録はこの段のディレクトリからのパスである。

自己検査は R60 の両版に固定した期待・診断資料を使い、K10 ではそれらを最終の C16 と照合する。常設の検査として別の改造から使う入口ではないため、対応表・台本・資料を改造の記録に残した。`scripts/check/` に台本を足さず、`check.sh` の分類と `test_policy.py` の対照も変更していない。

## 局所の検査

リポジトリの根で実行した。`<単位>` は `r60.21/` のリポジトリ相対パスを指す。Cargo は `CARGO_NET_OFFLINE=true` で実行し、長くなる可能性のあるコマンドには 20 分の上限を付けた。上限に達したコマンドはない。

| コマンド | 終了 | 外側の時間 | 出力・確認 |
|---|---:|---:|---|
| `python3 -B <単位>/verify_rejections.py --write` | 0 | 5.79 秒 | 開始版・R60 末の両表を再生成した。採取済み CLI の参照パスだけが各表 30 行で変わった |
| `python3 -B <単位>/verify_rejections.py` | 0 | 9.35 秒 | 両版とも `承認済みの期待 443 行、符号 208 種、拒否の結び付け 419 行`、`未結合 0 行`。旧台帳 20 行、新しい golden 92 件のうち既定 CLI の拒否 76 件 |
| `python3 -B` で一時領域の `docs/archive/` 直下へ改造を写し、同じ自己検査を実行 | 0・1 | 計 15.54 秒 | 正例は `保管先の配置: 終了 0、結び付けの表の書き直しなし`。写しで旧分類に戻した対照は `E0519/atomicCoverOnly/required: 対応の無い理由を一致にした` で拒否 |
| `cargo build -p benitoite --all-targets` | 0 | 18.73 秒 | ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.66s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | 7.72 秒 | 警告なし。ビルドの終了表示は 7.61 秒 |
| `cargo fmt --all -- --check` | 0 | 4.05 秒 | 整形の差なし |
| `cargo test -p benitoite --lib -- <下記のフィルタ>` | 0 | 4.25 秒 | `9 passed; 0 failed; 0 ignored`。改名した型を使う試験を含む |
| `cargo test -p benitoite --test refinement_domains record_field_projection_typecheck` | 0 | 2.65 秒 | `1 passed; 0 failed; 0 ignored`。E0519 の予算の注記を確認 |
| `cargo test -p benitoite --test spec_examples --test skill_docs --test reference_examples` | 0 | 6.07 秒 | 仕様・付録の例 7 件、Skill 文書と同梱物 8 件、英語リファレンスの例 1 件が成功 |
| `python3 -B` で相対リンク・差分を照合、`git grep -n -F` で見出しを照合 | 0 | 1.33 秒 | 設計書 48 ファイルの相対リンク 2,326 件に切れなし。追加行で引いた章・見出し 11 組が実在し、対象の旧参照は 13 → 0 件 |
| `git diff --check` | 0 | 1 秒未満 | 空白の指摘なし |

再実行した自己検査の対応表の出力は次のとおりである。行数は理由の分類の件数であり、実測で両側の理由が一致した入力の件数ではない。

```text
対応表: 246 行、228 符号、{'noLeanCounterpart': 242, 'same': 3, 'rustNarrower': 1}、欠落 0
```

lib のフィルタは次のとおりである。

```sh
cargo test -p benitoite --lib -- \
  try_expected_types_follow_o068 implement_target_refinement_follows_j_r10b_7 \
  composed_names_cover_standard_registrations observations_match_lean_examples \
  range_function_value_is_instantiated_at_use range_function_value_without_range_is_rejected \
  top_required_conflicts_are_reported_as_scope_rejections \
  deferred_scope_rejections_fall_back_without_hiding_user_errors \
  clause_argument_projection_is_reported_as_unknown_source
```

基準との差分では、Rust の 12 ファイルがコメントと試験内の型名を除いて一致した。テストの追加・削除や本番への差し込み口の追加はない。`formal_plan.py` はコメントと `_collect` の文書文字列を除いた構文木が一致し、ハーネスの JSON は `_comment` 以外が一致した。自己検査の引数定義も一致した。C16 への結び付けは両版の 419 行で判定・符号・一次位置・資料のハッシュが一致した。承認済みの期待と元の診断のファイルは書き換えていない。

## 計画との差と K10 への申し送り

指定の局所検査に未実行はない。作業末の work（差分に応じた Rust の lib・関連統合テストと静的検査）は取りまとめが別機で行う。作業中にネットワークは使わず、Git の書き込み操作は行わなかった。今回の自己検査は実際の C16 出力や、Lean と処理系の全比較の検査ではない。

| 担当 | 残る確認 | 見込み時間 |
|---|---|---|
| 取りまとめ | 上記の作業末の検査と差分の受け入れ。群 E の short は処置表どおり段末と兼ねる | 不明 |
| K10 | [対応表](../r60.21/rejection-reasons.json)と[自己検査](../r60.21/verify_rejections.py)を最終の C16 に用いる。旧形式に限り `--c16 <部分JSONまたは行JSONL…> --legacy-null` を指定する。実測の採否と理由の分類数を分けて記録する | 不明 |
| K10 | [影響段の一覧](../r60.21/results.md#k10-へ渡す-f-close-の影響段)にある標準ソースのバイト位置と比較入力の説明欄 3 つが、書き出しや段の指紋に入るかを確認し、再利用可否を決める | 不明 |
