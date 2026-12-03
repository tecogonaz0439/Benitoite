# RV-R40.B の所見の処置（R40.B-fix 群 B）

2026-11-20。作業木は `Benitoite-r40`、枝は `m014/r40.b2`、基準 B_WORK は `66fdae636b2649fcfe57deedd422aa3517b6c05a` である。本単位は中-5 と軽-1・2・3・5 を扱った。中-1・2・3・4・6 と軽-4 は、依頼に記された別単位の処置を変更していない。git の書き込み操作と別の作業木の操作は行っていない。

## 所見ごとの処置

行番号は本単位の終了時のファイルに対する番号である。

| 所見 | 変えたファイル・行 | 処置と根拠 |
|---|---|---|
| 中-5: 名前の差176名の汎用の理由 | [prelude/tests.rs](../../../../../crates/benitoite/src/prelude/tests.rs) 780行以下、[R40.16/results.md](../r40.16/results.md) 468行以下・1070行以下 | 17群176名を一名ずつの行へ分け、名前の対応3名、header を信頼する公開の .bnt の関数98名、非公開の補助75名に分類した。各行に理由と処理系のファイル（.bnt は宣言の行番号も）を記し、名前の対応には Primitive の p 番号、補助には呼出元と公開の入口を記した。98名には `Body.name` の本体がなく、利用時に `CheckInput.lean` が header を `trustedFuns` に置く。宣言自身に篩がないことと、型引数から来る篩の検査は残ることを区別した。未分類は0名。R40.15 の3名は公開名の写し・非公開の登録として理由を訂正し、結果の表の記載漏れも補った。R40.18・.19 の3名はこの基準には未登録、R40.37 の `String.fromCharacters` は p309 と名前が一致するため追加の差なしと記した。比較する名前の集合と一致条件は変更していない |
| 軽-1: 古い Lean の判断 | [refinement_domains.rs](../../../../../crates/benitoite/tests/refinement_domains.rs) 1040・1050・3655・3817・3983・4002・4276行、[R40.12/results.md](../r40.12/results.md) 634行、[R40.13/results.md](../r40.13/results.md) 295行、[R40.08/results.md](../r40.08/results.md) 282行、[R40.16/results.md](../r40.16/results.md) 1093行 | R40-L.13e・.13f・.11e・.16・.18g の現在の例の定義名・判断へコメントを更新した。形 E の3名を外す `continue` と選択用の列を除き、等号の受理3行と strict の拒否3行を表へ戻した。RangeProjectionEntryExamples の形 D の2形・形 E の3形と、CheckedRangeEntryExamples の f2 の計6形を両 results.md に表で記録した。現在は全6形が証明書付きで受理、なしで拒否。証明書の書き出しは R50。NonEmptyList.map の長さの2行は SafeGetEntryExamples の確認済みの判断へ更新した。名前が異なる List.length の callback の行は名前の検査であると明記し、名前を合わせた依存する関数型への受け渡しを受理する `DependentValueMergeEntryExamples.lengthApply` と区別した |
| 軽-2: 局所を挟む map の同じ入力 | [refinement_domains.rs](../../../../../crates/benitoite/tests/refinement_domains.rs) 3719行、[R40.08/results.md](../r40.08/results.md) 286行 | `bind ys <- List.map(...)` の後で `return ys` とする同じ入力の #guard は見つからず、「Lean に同じ入力なし」と記した。`lengthMapLocalCertJson` はさらに `List.length` を呼んで整数を返す別入力である。同じ入力の実入口による P1 の確認は残る |
| 軽-3: hint_awaiting_destination の二点 | [R40.08/results.md](../r40.08/results.md) 296・304行 | `solve.rs` の core_equal（1488行）・hint（1839行）・plain_destination（4834行）、`solve/provenance.rs` の value_origin（687行）・value_shape（715行）・record_provenance（780行）、`solve/layers.rs::finish`（681行）を読んだ。失敗時に途中の束縛と部分の由来が残る点を明記し、由来の shape と値側の記録を区別した。`calls.rs::collect_user_ranges`（3777行）は引数の関数型の中も候補に含め、未解決の候補を待たせ、user_instantiated_function（3754行）の具体化を hint より前に行う。範囲の添字を hint が Top へ単一化する経路はなく、必要と確定した修正は認めなかった。エラー回復時の全診断の不変性を証明したとの主張はしていない。本番のコードは変えていない |
| 軽-5: Map・Set の本体の字面と利用者の検査 | [refinement_domains.rs](../../../../../crates/benitoite/tests/refinement_domains.rs) 4138行、[R40.10/results.md](../r40.10/results.md) 279行 | b109〜b111 の `StandardCollectionRefinedBodies.higherBody` と標準の .bnt の本体を表で対比した。処理系は fromList の結果を基の型で注釈して中間の上限を忘れる。Lean は上限を保持して推移を検査する。標準の本体はもともと義務を作らない。List の前例に倣う表の試験を一つ加え、Map.filter・Set.map・Set.filter の3本を利用者の定義として検査した。注釈なしの受理3行と、基の型の注釈を付ける E0474 の拒否3行を確認した。呼び出しと評価順は同じである |

## 指定された試験

以下の cargo のコマンドを `rtk proxy` 経由で実行した。lib の全件は実行していない。時間は cargo の試験実行部分の表示であり、ビルド時間を含まない。

| コマンド | 成功 | 失敗 | 無視 | 時間 |
|---|---:|---:|---:|---:|
| `cargo test -p benitoite --test refinement_domains` | 69 | 0 | 0 | 17.88秒 |
| `cargo test -p benitoite --test property_library` | 16 | 0 | 2 | 19.57秒 |
| `cargo test -p benitoite --lib prelude::tests` | 1 | 0 | 0 | 0.08秒 |
| `cargo test -p benitoite --lib typeck::tests::refinement` | 138 | 0 | 0 | 7.83秒 |

計224件が成功した。property_library の2件は、既定で無視される `maximum_shrinks_budget_drives_yield_continuations_without_stack_growth`（100000候補）と `maximum_work_budget_advances_skip_sequences_without_stack_growth`（1000000段）であり、この単位では実行していない。Lean のファイルは読み取りだけで、ビルドと交換による全比較を再実行したとの主張はしていない。

新しい Map・Set の表の単独実行も成功した（1 passed、0 failed、0.41秒）。176名の各理由を最後に推敲した後、prelude::tests を再実行して確認した。`cargo fmt --all -- --check` と `git diff --check B_WORK` も終了0である。

## 変更の境界と受け入れ

処理系の本番の Rust・.bnt・Lean の変更は0行である。Rust の試験は `prelude/tests.rs` が857行追加・224行削除（主に176名の理由の展開）、`refinement_domains.rs` が71行追加・23行削除である。試験の関数を削除しておらず、形 E の6行を復帰し、Map・Set の6行を一つの試験へ追加した。既存の試験の期待を書き換えて成功させる変更はない。

Map・Set の試験の作成時の関門は R40.10 の追記に記した。公開の pipeline を本物の標準ライブラリとつないで検査し、本番の差し込み口や公開範囲の拡大は加えていない。名前の表は独立した Lean の一覧と実登録の差を引き続き照合する。B_WORK との名前の集合の読み取り比較では、追加0名・削除0名、各名の重複なしであった。結果の表も実登録だけの422名を重複なく含む。176名の出典の存在と、変更した結果の記録・処置表の相対リンクも読み取りの検査で確認した。

指定された所見の処置と試験を終えた。局所の map をそのまま返す入力の Lean の例が無い点と、証明書の交換への書き出しが R50 の対象である点を残る範囲として明記し、取りまとめのレビューへ渡す。
