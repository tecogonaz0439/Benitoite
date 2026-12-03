# RV-V10.07-readable の処置

対象は [RV-V10.07-readable](RV-V10.07-readable.md)。処置の開始版は `c3c284abf`、処置のコミットは `e95e2f265`。Lean の核の規則・公理・主な定理、期待台帳、全比較の入力は変えていない。

| 指摘 | 処置 | 確認 |
|---|---|---|
| 中-1 | 修正案のとおり直した。`CertificateScan.Query` に、スロットごとに `Ctx.Readable` を満たすかの列 `readable` を加え、照会の収集（`proofDraft`）が `Γ` から作る（既定値は `sorts.map Option.isSome`）。`ProofQueries.keptSlots` が、残すスロットと送る sort を決める。sort の無いスロットは、参照しなければ省き、参照できて `slotOnlyPred` を満たすときだけ `null` で残し、参照できないスロットを参照する照会は `unreadable value slot i` で断る。`queryJson` と `ProofAnswerData.replay` はこの同じ関数を使う。投機の再走査の照合も `readable` を比べる | `tests/CertificateScan.lean` に、同じ述語で参照できない位置（`readable` が偽）を送らず、`replay` も断る負例を加えた。Rust の受け手には、`sorts` に載らないスロットを列の値の中から参照する照会を断る確認（`proof_queries.rs`）と、文脈に無い局所を同じスロットに置くと `IllSorted(UnboundVar)` になる確認（`typeck/tests/refine_query.rs`）を加えた |
| 中-2 | 直さない（取りまとめの指示）。記録と統合試験の注記に、`nonEmptyHead` と `dependentResult` の二例は Rust の型検査の退行テストであり、Lean の実入口での受理の一致を示すものではないと書いた | [記録](../v10/v10.07/readable-fix.md)、`crates/benitoite/tests/refinement_domains.rs` の注記 |
| 軽-1 | 現状の範囲を採り、説明を合わせた。除くのは値のスロットに入る前に現れ、簡約の後も残る欄の射影の受け手の中の参照であり、承認されなかった射影を従来どおり交換の対象外にする制限であって `Pred.Sorted` の要件ではないと、07-04 の英日両版・Lean のコメント・記録に書いた。入れ子の射影まで除く変更はしない。入れ子の射影の受け手の中の参照は `Pred.Sorted` を満たし、応答器の射影の簡約は選んだ欄の sort を調べるので、除く理由がないためである | 07-04 の 535 行付近（日本語版は 537 行付近） |
| 軽-2 | 02-05 の追記を「値の文脈（value context）にある値のうち、型が sort を持たないもの」に改め、「問い合わせ（proof query）」「処理系の不具合（internal error）」を用語集に合わせた。英語版も例を型パラメータの型の値と明記した。記録の steps の記述を「従来の検査を通る同じ問い合わせでは計上の順序と数は変わらない」に限定し、従来 `IllSorted` で止まった問い合わせは探索へ進みうることを書いた | 訳の元の blob SHA-1 を更新 |

## 検査

mpgz690edgew の新しい作業木 `<home>/src/benitoite-m014/v10readable2` で、`e95e2f265` を取り出して行った（`formal/.lake` は v10bug から写した）。

| 検査 | 結果 |
|---|---|
| Lean の既定のビルド `(cd formal && lake build)` | 終了 0、2759 件、`sorry` なし（210 秒） |
| `lake env lean -M 12288 tests/CertificateScan.lean` | 終了 0（2561 宣言の公理の監査、参照できないスロットの負例を含む） |
| `cargo test -p benitoite --features formal-exchange --example answer_proof_queries` | 終了 0（20 件） |
| `cargo clippy -p benitoite --features formal-exchange --all-targets -- -D warnings` | 終了 0 |
| `cargo test -p benitoite --features formal-exchange --test cli_process formal_check::` | 終了 0（4 件） |
| `python3 -B formal/tests/test_certificate_scan.py` | 終了 0 |
| `python3 -B formal/tests/test_proof_recheck.py formal/.lake/build/bin/surfaceCheck` | 終了 0 |
| `scripts/check.sh --level work --base 3a7acf609707011d5998b698578ecb66fbe8d038 --test refinement_domains --test desugar_export --test golden --test spec_examples`（dry-run の後） | 終了 0、569 秒（lib 2213 件、名指しの統合試験、fmt、clippy、Skill の生成物、仕様の集計、見出しの参照、Lean の既定のビルド） |

`check-formal.sh` は走らせていない。
