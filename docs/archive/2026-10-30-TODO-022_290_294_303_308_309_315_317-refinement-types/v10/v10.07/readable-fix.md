# V10.07 sort を持たない要素の列の値を篩の問い合わせで扱う

設計者の決定（2026-12-01、「今直す」）に従い、型パラメータなど sort を持たない値を要素とする列のリテラルを篩付きの引数へ直接渡すと処理系の不具合（終了状態 3）で止まる不具合を直した。Lean の核の規則・公理・主な定理は変えていない。Lean で変えたのは照会の交換の書き出しと再検査（`Benitoite.Exchange`）である。

- ブランチ: `m014/v10-readable`（起点 `3a7acf609707011d5998b698578ecb66fbe8d038`）
- 実装のコミット: `b777e6b64`（本体・Lean の交換・テスト・02-05 と 07-04 の両版）

## 不具合と原因

次のプログラムの `check` は、`refine obligation query failed: IllSorted(UnboundVar(Local(...)))` の処理系の不具合で止まっていた。本来は篩を示せない通常の診断（E0474）である。長さ 1 を求める正しいプログラム、`NonEmptyList.head([seed])`、関数・`Reference`・`Lazy` の要素、依存する結果の篩を `same(xs: [seed])` で開いた事実を後の義務で使う形も同じく止まっていた。

```
function needEmpty[U](acc: List[U]{a | List.length(a) = 0}) -> Unit
  return ()
end function
function probe[U](seed: U) -> Unit
  return needEmpty(acc: [seed])
end function
```

R40.15（`706810b4b`）から起きる。R40.15 は、値だけの列のリテラルを呼び出しの引数の値として扱い（Lean の `Expr.argValueOf?`）、要素の変数を残した列の値の項 `ListValue([Some(Local(seed))])` を作るようにした。親の `0aaa0153a` では同じ入力が E0474 である（長さ 1 を求める正しいプログラムも、長さの事実が無いため E0474 だった）。

問い合わせの sort の表（`proof::query::VarSorts`）は sort を持つ変数しか持てず、文脈を開く `typeck::refine_query` は `sort_of_ty` が `None` の束縛（型パラメータ・関数・`Reference`・`Lazy` など）を表に入れなかった。sort の検査の参照の確認（`types::refine` と `proof::term` の `check_references`）は、列の値の位置の中の変数にも sort の引き当てを求めたので、`UnboundVar` で断っていた。Lean の `Pred.Sorted` は、列・対応・集合・データの値の位置の中の変数に sort を求めず、`Term.References`（`Ctx.Readable`、継続でない値であること）だけを求める（`formal/Benitoite/Release/Refinement/Context.lean`、実行できる側は `Surface/CheckFormation.lean` の `declaredTerm`）。Rust の検査が Lean より狭かった。

## 直し

- `SortCtx` に `readable` を加え、既定は sort の有無で答える。`VarSorts` は sort を持たない参照できる変数の集合を持ち、`insert_readable` で入れる。
- 二つの `check_references` は、変数に sort でなく `readable` を問う。計上付きの側は変数一つに一節点を数えるままであり、従来の検査を通る問い合わせの steps の数は変わらない。
- `typeck::refine_query` の `leaf_query`・`site_query_with`・`value_query_with` は、sort を持たない文脈の値（自己・束縛・局所・引数）を参照できる値として入れる（`insert_value`）。sort を求める位置からの参照は従来どおり `UnboundVar` で断る。
- 応答器の読み取り（`tests/desugar_export/proof_queries.rs` の `solve`。`answer_proof_queries` と `formal-check` が共有する）は、照会の `sorts` の `null` を参照できるだけのスロットとして読む。

## Lean の変更

- `CertificateScan.Query` に、スロットごとに `Ctx.Readable` を満たすかの列 `readable` を加えた。照会の収集（`proofDraft`）が `Γ` から作る。`sorts` の `none` は、sort を持たない通常の値・継続・型のない位置を区別しないためである（レビュー RV-V10.07-readable の中-1）。
- `ProofQueries.keptSlots`: 照会に残すスロットと送る sort を決める。sort の無いスロットは、参照しなければ従来どおり省き、参照できて（`readable`）集まりの値のスロットの中だけで参照する（`slotOnlyPred`）なら `null` の sort で残す。参照できないスロットを参照する照会は `unreadable value slot i`、sort を求める位置からの参照は従来どおり `missing sort for value slot i` で断る。`queryJson` と `ProofAnswerData.replay` はこの同じ判定を使う。
- `slotOnlyPred` は、値のスロットに入る前に現れ、簡約の後も残る欄の射影の受け手の中の参照を除く。これは承認されなかった射影を従来どおり交換の対象外にする制限であり、`Pred.Sorted` の要件ではない。スロットの中に入れ子で現れる射影は辿らない（レビューの軽-1。記述を合わせ、入れ子まで除く変更はしなかった）。
- 投機の再走査の照合（`CertificateScan`）は、`sorts` に加えて `readable` も比べる。
- `omittedSortSlots` を `private` から外した。
- `tests/CertificateScan.lean`: 列の値の中だけで参照する参照できるスロットが `null` の sort で送られて再検査を通ること、整数の位置から参照すると `missing sort` で断ること、参照できないスロットは送らず再検査も `unreadable value slot` で断ることの試験を加えた。

## テスト

作成時の関門（スキル `test-audit`）: 守る契約は「sort を持たない値を要素とする列の値で開いた篩の義務を、処理系の不具合でなく通常の判定にする」である。持ち主の境界は型検査の公開の入口であり、列の長さの表の形の試験 `tests/refinement_domains.rs` の `o131_list_length` に二行を足した（E0474 の一行と、受理の一行に型パラメータ・`NonEmptyList.head`・関数・`Reference`・`Lazy`・依存する結果の経路をまとめた）。この表は処理系の不具合が出たら失敗する。直す前の処理系（`3a7acf609`）で同じ入力が終了状態 3 になることを CLI で確かめた。

依頼はゴールデンテストだったが、`testdata` の入力は全比較の書き出しの対象であり、足すと `exchange-manifest.json`・`routing-manifest.json` の固定値と、拒否の入力では期待台帳（`scripts/check/fixtures/formal-surface-expectations.json`）の承認付きの行が要る。台帳の行の追加は設計者の承認を要するので、ゴールデンにせず統合試験の表に置いた。全比較の入力は変わらない。ゴールデンに移す場合に要るものは「残る課題」に書いた。

交換の側は、`proof_queries.rs` の `collection_literal_length_exchange` に `null` の sort の行（証明できる）と、二つの拒否の確認を加えた。`null` のスロットを長さの引数の位置から参照する照会と、`sorts` に載らない（参照できない）スロットを列の値の中から参照する照会である。型検査の側は、単体テスト `function_typed_local_in_snapshot_slot_is_readable` に、文脈に無い局所を同じスロットに置くと従来どおり `IllSorted(UnboundVar)` で断る場合を加えた。Lean の側は上記の `CertificateScan.lean` の試験である。

端から端までの確認として、`formal-exchange` の機能の CLI の `formal-check`（Rust の検査・書き出し、Lean の `surfaceCheck`、Rust の応答器、Lean の再検査）を、型パラメータ・関数・`Reference`・`Lazy` の要素の `needOne(acc: [x])` の四関数のプログラムに走らせた。Rust と Lean はともに受理し、一回目の往復の 24 件の照会はすべて `null` の sort のスロットを持ち、すべて証明された。p1 の形は Rust が E0474 で断り、Lean は走らない。調査の入力（23 件）を直した処理系の `check` に通し、処理系の不具合は 0 件だった（長さ 1 を求める形・`NonEmptyList.head([seed])`・依存する結果の形は受理、p1 は E0474、別の型の誤りがある本体では従来は捨てていた義務も E0474 を出す）。

`formal-check` では、要素の sort に関わらず、`NonEmptyList.head([seed])` と、依存する結果の篩を `same(xs: [seed])` で開いた事実を後の義務で使う形を、Rust が受理し Lean が拒否した。`seed: Integer` でも同じである。整数の要素は sort を持ち、この直しが変えた参照できるだけの値を通らないので、直しより前からの違いと判断した（直す前の版の `formal-check` では確かめていない）。Lean の照会は前提に列の値の長さの事実を含まず、Rust の応答器は `0 < List.length([x])` などを証明できない（`UnsupportedKey`）。Rust の型検査は `with_list_value_lengths` で長さの事実を前提へ加えるので受理する。この二つの形をゴールデンとして全比較の入力に入れると、P1 の不一致になる。統合試験の受理の行のうち `nonEmptyHead` と `dependentResult` は Rust の型検査の退行テストであり、Lean の実入口での受理の一致を示すものではない（試験の注記にも書いた）。この違いは別の担当が範囲と原因を調べている。

## 検査

すべて mpgz690edgew で、作業木 `<home>/src/benitoite-m014/v10bug` を実装のコミットに切り替えて行った。`formal/.lake` は v10ff の作業木から写した。

| 検査 | コマンド | 終了 | 時間 |
|---|---|---|---|
| Lean の既定のビルド | `(cd formal && lake build)`（`-M 12288` は lakefile） | 0（2759 件、`sorry` なし） | 1904 秒（写した `.lake` から 2000 余りの部品を組み直した） |
| 照会の交換の Lean の試験 | `(cd formal && lake env lean -M 12288 tests/CertificateScan.lean)` | 0 | 3 秒 |
| 応答器の試験 | `cargo test -p benitoite --features formal-exchange --example answer_proof_queries` | 0（20 件） | 3 秒 |
| `formal-exchange` の clippy | `cargo clippy -p benitoite --features formal-exchange --all-targets -- -D warnings` | 0 | 45 秒 |
| `formal-check` の試験 | `cargo test -p benitoite --features formal-exchange --test cli_process formal_check::` | 0（4 件） | 8 秒 |
| 証明書の走査 | `python3 -B formal/tests/test_certificate_scan.py` | 0 | 13 秒 |
| 再検査 | `python3 -B formal/tests/test_proof_recheck.py formal/.lake/build/bin/surfaceCheck` | 0 | 38 秒 |
| 欄の射影 | `python3 -B formal/tests/test_record_projection.py formal/.lake/build/bin/surfaceCheck target/debug/examples/answer_proof_queries` | 0 | 5 秒 |
| 作業末 | `scripts/check.sh --level work --base 3a7acf609707011d5998b698578ecb66fbe8d038 --test refinement_domains --test desugar_export --test golden --test spec_examples`（dry-run の後） | 0 | 416 秒 |

再検査の試験は、最初は応答器を `target/formal-exchange/` に組み立てていなかったので失敗した（`answer_proof_queries` の終了 1）。全比較の台本と同じ場所へ組み立てて通した。作業末の一回目は、旧い保守的な拒否を固定していた単体テスト `function_typed_local_in_snapshot_slot_is_ill_sorted`（「受理を広げる変更をしたら、この期待を見直す」と注記していた）が失敗した。期待を「証明される」に改め、名前を `..._is_readable` に変えてコミットに含め、作業末をやり直した。表の作業末より前の行（Lean の試験から欄の射影まで）は、この単体テストを直す前の同じ本体・Lean の版で走らせた。単体テストの変更は `#[cfg(test)]` の中だけである。作業末は fmt・clippy・lib 全件（2213 件）・名指しの四つの統合試験・ソースの規則・Skill の生成物・仕様の集計・見出しの参照・Lean の既定のビルドを選んだ。

steps の数: 従来の検査を通る同じ問い合わせでは、計上付きの `check_references` が変数一つに一節点を数えるままで、計上の順序と数は変わらない。従来は最初の参照で `IllSorted` を返した問い合わせは、直した後は残りの節点を辿って探索へ進みうるので、問い合わせ全体の処理量までは同じでない。lib 全件（steps の数を固定する単体テストを含む）と、Lean が受理した証明書と手数を保存した `list-length-premise.json` を照合する応答器の試験が通った。

## 残る課題

- 全比較（`check-formal.sh`）は走らせていない。全比較の書き出しの入力（`testdata`）は変えていない。Lean の交換は `sorts` の要素に `null` を新しく出しうるが、既存の入力に sort の無い値を列の値の中で参照する照会は無かった（直す前は Rust が処理系の不具合で止めていた）ので、既存の書き出しと期待台帳は変わらない見込みである（推測）。
- ゴールデンに移すなら、E0474 の入力に期待台帳の `excluded`・`rustDiagnostic` の行（`code` E0474、`location` は `[seed]` の範囲、証拠は `.diag.json` と `.mode`）と設計者の承認が要り、受理の入力に `exchange-manifest.json` の `programs` と `routing-manifest.json` の行（全件の書き出しで定義の数・範囲・網羅の数を求める）が要る。受理の入力に `NonEmptyList.head([seed])` と依存する結果の形を含めると、上記の前からの違いにより Lean が拒否し P1 の不一致になる。
- 前からの違い（Rust が受理し Lean が拒否する、列のリテラルの長さの事実を要る形）は、docs/todo の項目にするかを取りまとめが判断する。
