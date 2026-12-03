# R40.28 設計書への反映

2026-11-20。担当は Claude Opus 5.5（サブエージェント）。作業木は `<repo>`（枝 `m014/r40.all`）、基準 B_WORK と開始時の HEAD は `bda155e9ae35b102ef229ac0160fbd77a66669c0` である。git の書き込み操作（commit・checkout・stash など）は行っていない。群 C・X の処置のリファレンスの直しを当てるために `git apply`（作業木だけに当て、索引は変えない）を一度使った。本番のコード・標準のソース・試験は変えていない。

## 1. 変えたファイル

| ファイル | 内容 | 触るファイルの内外 |
|---|---|---|
| `docs/design/03-interop/03-06-stdlib.md` | Range（Checked* の欄の篩、九射影の精密な署名と引数名 `checked`、篩付きの型への正規化、篩の中の射影、`getFrom`、検査関数の本体の `Refinement.check`）、NonEmptyList（篩付きの List の別名、署名、等値・鍵・Show・変性）、Float・Float32（分類の関数と結果の篩）、String（`charactersIn`、精密な `byteLength`・`characterCount`・`fromCharacters`）、List（表の精密な署名、`List.head`・`tail` の表の型、`List.at`、リストのリテラル、型の決まらない空のリストの E0407）、Map と Set（精密な署名、`Map.map` の非公開の `replaceValues`）、Bytes（精密な署名）、Scope（`pathMatches`・`hostMatches`）、Propertyの候補の合成（`refineShrinker`）、標準ライブラリのソースの書き方（今の `List.map` の例、篩を忘れる注釈）、外部生成の宣言情報・管理と照合（版5、篩型の行、意味のハッシュ） | 内 |
| `docs/design/03-interop/03-08-text-and-data.md` | Json.Codec の篩付きの target の後処理（Raw→`Refinement.check` の順、失敗の経路と欄、拒否）、Property 生成器の有限基底（版5、長さの下限） | 内 |
| `docs/design/06-tooling/06-04-test-runner.md` | `Property.integer` の篩付きの型、`listOfLength`・`stringOfLength`・`refineShrinker`、自動生成の篩付きの欄 | 内 |
| `docs/design/07-quality/07-04-formal-semantics.md` | derive の内外の表の行の版（4→5）、篩型の行、篩付きの欄の JSON 変換と Property 生成の行を追加 | 内 |
| `docs/reference/benitoite.md` | 「Checked lengths, indices, and nonempty lists」の節（2504 行の opaque と E0340、`getFrom`、2539 行の NonEmptyList の説明）。加えて、群 C・X の処置（`6ba262229` の `docs/reference/benitoite.md` の 7 行）を同じ字面で当てた（第5節） | 内 |
| `docs/design/02-impl/02-05-typechecker.md` | 宣言の検査（`List.head`・`tail` の精密な表の照合、Checked* の正規化）、値の項と束縛の関係（リストのリテラル）、呼び出しの同時代入（値の引数で依存列を具体化）、制約の解決（標準ライブラリのソースの本体の解き方）、篩の層の決定（不変・負の位置の型引数、パイプの穴、`Fail` の型引数）、呼び出しの結果型の閉じ方（判定の関数の結果の篩）、篩を含む型の合流（if・match の枝の期待型、引数の位置）、分岐と照合の事実（`and` の条件、E0407） | 取りまとめの補足で指定 |
| `docs/design/02-impl/02-01-pipeline.md` | record-base のスタックの測り直し（15,089,664 バイト、余裕約 10%） | 取りまとめの補足で指定 |
| `docs/design/02-impl/02-06-ir-and-lowering.md` | 通常の呼び出しの脱糖（直接の頭の値の引数を束縛しない。R40.41） | 外。理由: 89 行の「引数の式をソース順に `let` へ移し」が R40.41 の後の実装と食い違うため、設計書の規約（実装している内容だけを書く）に合わせる追随として直した。受理・公開の API・試験の期待は変えない |
| `docs/ja/reference/benitoite.md` | Range の表の引数名（2323〜2325 行）、Checked の表の見出しの引数名の注記、Range の例の三か所の名前付きの呼び出しを英語の版に合わせた | 取りまとめの補足で指定 |
| `r40/signatures.md` | 91〜102 行の Range の射影の引数名を `checked` に、103 行の `getFrom` を実際の宣言（`checked`・`ys`）に、105 行の説明の `(value)`、115・117 行の `NonEmptyList.map` を R40.16 の後の署名に | 取りまとめの補足で指定（103・105 行は handling の一覧の外。実際の宣言との食い違いのため直した） |
| `CHANGELOG.md` | Unreleased に「Refined standard signatures and checks」の通常の一覧を足した（第6節） | 外。理由: 取りまとめの補足の「揃っているかの確かめ」で、群 C の行と NonEmptyList の別名化の行が無かったため。文書だけで、受理・API・試験の期待は変えない |
| `r40/r40.28/results.md` | 本書（新規） | 内 |

`docs/design/00-overview/00-04-glossary.md` は変えていない。新しい術語は足さず、書き始めた「未固定の型引数」「一致の篩」「安全な入口」は、用語集に無い造語なので本文から除いて言い換えた。`docs/design/README.md` の目次は、章と見出しを足していないので変えていない。

## 2. 完了条件

### 2.1 文書の検査の選択（dry-run）

```text
$ scripts/check.sh --level work --base bda155e9ae35b102ef229ac0160fbd77a66669c0 --dry-run
== plan: level work against bda155e9ae35b102ef229ac0160fbd77a66669c0 (12 changed file(s))
   [reference_examples] because of docs/reference/benitoite.md (estimate: target dependent)
      command: cargo test -q -p benitoite --test reference_examples
   later: stage checks named connections; change covers full regression; release checks the candidate
```

自動の選択は `reference_examples` だけだった。`01-spec/` と `08-04` を変えていないので `spec_examples` は、Skill の生成元を変えていないので `skill_docs` は選ばれない。12 件は変えた 11 ファイルと、作業木の根の未追跡の `pending-notes.md`（取りまとめが置いたもの。触っていない）である。work 本体は取りまとめが実行する。

### 2.2 三つの文書の試験（直接の実行）

選ばれなかった二つも、念のため直接走らせた。

| コマンド | 出力の行 |
|---|---|
| `cargo test -q -p benitoite --test reference_examples` | `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.41s` |
| `cargo test -q -p benitoite --test spec_examples` | `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.91s` |
| `cargo test -q -p benitoite --test skill_docs` | `test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s` |

完全名の存在（`--list`）: `reference_examples` は `code_examples_in_the_language_reference_behave_as_written`、`spec_examples` は `spec_and_appendix_examples_are_readable` ほか7件、`skill_docs` は `generated_documents_are_up_to_date` ほか8件。成功の確認: `cargo test -q -p benitoite --test reference_examples -- --exact code_examples_in_the_language_reference_behave_as_written` は `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.41s`。

### 2.3 見出しの改名

見出しは改名・削除していない（既存の見出しの下に段落を足しただけ）。`git grep` による参照の直しは要らない。足した相対リンクの先の見出し（02-05 の「宣言の検査」「呼び出しの同時代入」「呼び出しの結果型の閉じ方」「制約の解決」「値の項と束縛の関係」、03-06 の「List」「Range」「Float」「標準ライブラリのソースの書き方」、01-12 の「呼び出し」「演算子」）が在ることを `grep -n '^#'` で確かめた。リンクの自動の検査器は `scripts/check.sh` に無い。

## 3. 局所の検査

| コマンド | 結果 | 外側の時間 |
|---|---|---:|
| `cargo build -p benitoite --all-targets` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 1m 08s` | 68秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 23.74s`（警告なし） | 24秒 |
| `cargo fmt --all -- --check` | 終了0（差なし） | 数秒 |
| `cargo test -p benitoite --lib` | `test result: ok. 2125 passed; 0 failed; 33 ignored; 0 measured; 0 filtered out; finished in 118.71s` | 120秒 |
| `git diff --check` | 終了0 | — |

lib の全件は 2125 件成功・失敗0件である。この環境ではソケットが使えたので、sandbox の既知の失敗（`runtime::io::http::tests` の6件）は出なかった。

## 4. test-audit の作成時の関門

試験を足していない。変えた試験の入力は、`reference_examples` が読むリファレンスの例の二行（`Range.checkedLength(checked: checked)`・`Range.get(checked: checked)`。群 C・X の処置と同じ字面）だけである。

1. **そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。** リファレンスの例が書いたとおりに検査・実行されることと、Range の射影の引数名 `checked` が名前付きの呼び出しで受理されることを守る。
2. **どんな現実的な退行（regression）があれば、そのテストは失敗するのか。** 射影の引数名が `value` へ戻る、または Range の宣言と例の名前が再び食い違う変更で失敗する。
3. **既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。** 新しい試験は足さず、既存の `reference_examples` の例の行を直しただけである。利用者向けの文書の例が実際に動くことの持ち主の境界はこの試験である。
4. **本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。** 要しない。

## 5. 共通の指示 10 の grep と P1

```text
$ git diff bda155e9ae35b102ef229ac0160fbd77a66669c0 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)' | wc -l
       0
```

本番のコードを変えていないので該当は0行である。処理系の受理は変えていないので、P1 の新しい受理の行は無い。設計書に書いた受理・拒否の例は、作業木の既存の試験の行（`tests/refinement_domains.rs` の `range_checked_annotations_follow_lean_entry`・`from_characters_conversion_follows_lean_rows`・`list_literal_lengths_follow_lean_entry`・`list_literal_arguments_follow_lean_entry`・`list_at_calls_follow_lean_entry` など。各行に Lean の `#guard` の定義名のコメントがある）と標準のソース・型検査器のコードを読んで確かめた。

群 C・X の処置の `docs/reference/benitoite.md` の直しは、この枝（`m014/r40.all`）に含まれていなかった（`6ba262229` は `m014/r40.cx`・`m014/r40.31b` にあり、HEAD の祖先でない）。取りまとめの補足の「英語の版が既に直っていることを確かめ」は満たされていなかったので、同じ 7 行を同じ字面で当て、その上で訳を合わせた。後で `m014/r40.cx` を合わせるときは同じ変更として重なる。NonEmptyList の行（2510 行）は `value` のままで正しいので変えていない。この節の私の変更（2504・2537・2539 行）は、群 C・X の処置の行と隣り合わない。

## 6. CHANGELOG の確かめ

Unreleased には、群 C・X の処置の後も「Incompatible changes and migration」の Range の引数名の行だけがあり、群 C の新しい公開の関数（RV-R40.CX 情報-6）と、J-R40-4 の NonEmptyList の別名化（通常の一覧に、表示・変性・構成子と欄の名前の変化を含める）の行が無かった。通常の一覧「Refined standard signatures and checks」に、精密な署名、Checked* と射影、`List.at`・`Range.getFrom`、群 C の判定の関数、NonEmptyList の別名化（Show・Assert の表示・変性・`first`/`rest` の欄名の消失を含む）、Property の新しい関数、型検査の規則（`and`・if/match の枝の期待型・リストのリテラル・値の引数）、型引数の既定、E0407、derive の版を書いた。性能の増減は書いていない。文面は取りまとめと V10 の確認の対象である。

## 7. 計画からのずれと申し送り

- 取りまとめの途中の補足（2026-11-20、効果の型引数）に従い、02-05「篩の層の決定」に「全ての `raise` の失敗の型引数（効果の行の `Fail` の型引数）を、推論で得た頂上の篩を採らず基の型にする」と書き、「宣言とつながる所だけ」とは書いていない。ただし、R40.31 の続き1の直し（`mark_default_arguments` の、宣言の効果か既にある `Fail` の型が篩を固定しているときは既定化しない分岐）が今の実装にあるので、「宣言の効果か既にある `Fail` の型が篩を持ち、等しさの制約がその型を型引数に固定するときは、その型を使う」という一文を添えた（`r40.31/results.md` の続き1の (f) の行の受理と同じ）。この一文が補足の意図と違えば、取りまとめが直す。handle で受けた失敗の値の篩の扱いは書いていない。
- 07-04 の「処理系が形式化より狭く受理する点」の節は今の 07-04 に無く、plan.md で D10 が受け持つ。D10 の決定がまだ無いので、R40 の分は足していない。
- 01-12 と 07-04 は Lean の単位の記述を重ねて書いていない。読みで見つけた、Lean の側で確かめてほしい点: 01-12 の 2734 行（`NonEmptyList.NonEmptyList α` が head と tail を保存する独立の小モデル）、5208・5212 行と 07-04 の 1739・1743 行（`StandardOrdinaryCoreBodies` の「NonEmptyList の自動 getter」を含む十二本・NonEmptyList の五本）。NonEmptyList が篩付きの List の別名になった後も Lean の該当の定義が同じかは確かめていない（Lean の `StandardModelCoreBodies.lean` には `NonEmptyList` の出現が3件残る）。
- `docs/reference/benitoite.md` の derive の段落（2455 行付近の「version 4」「3.1.0-syntax-batch5」）と、新しい公開の関数（`List.at`・`Range.getFrom`・群 C の判定・Property の新しい関数）の記述が英語のリファレンスに無い。触るファイルの範囲（包みの節）の外なので、D10 へ回す。
- `docs/ja/reference/benitoite.md` は Range の引数名だけを合わせた。NonEmptyList の別名化の訳はリリースのときの訳し直しに残す（AGENTS.md の `docs/ja/` の行）。
- AGENTS.md「再帰の深さ」の例外の「約 13.3 MiB を要する」は、02-01 に書いた 2026-11-20 の測定（約 14.4 MiB）より古い。AGENTS.md は触っていない。
- 02-05 に書いた標準ライブラリのソースの本体の解き方（篩の義務を作らず、等しい制約で正規化した述語の一致を要求する）は、R40 より前からの実装（`generate.rs` の `add_refine_obligation_value` の `is_user_module`、`solve.rs` の `skip_provenance` の腕）を、R40 で標準のソースのコメントが引く節（「制約の解決」）に書いたものである。
- ルートのディスクの空きは 23 GiB（`df -h /`）であり、30 GB を下回っている。片付けはしていない。
- 所要は外側の時間で約 1 時間 40 分（見込み 75〜105 分の内）。cargo の検査は合わせて約 4 分。

## 8. NonEmptyList の記述の直し（照合の後）

2026-11-20。7. の申し送りの三点（01-12 の 2734・5208・5212 行、07-04 の NonEmptyList の二つの段落）について、Lean の側の照合（読むだけの単位）が「古い（一部）」と判定した段落を、その直す案の文に沿って直した。作業木は `m014/r40.e`（HEAD `844b55649cf612679066732d7dd3f78b60e63dac`）、行番号はこの HEAD の行である。照合では、Lean の定理の中身（本数・結論・構成の規則）は設計書と一致し、Lean の側を直す必要は無かった。直したのは、別名化の前の名目の record を「元の通常公開署名と実本体」「公開射影」と呼ぶ点と、公開名が精密な本体へ写ることの欠けである。01-12 の 2734 行（小モデルの定義と六つの定理）は一致と判定されたので変えていない。

| 段落 | 直した点 | 根拠の Lean の定義名 |
|---|---|---|
| 01-12 2736（「検査済みの値の独立した小モデル」の List の小モデルと実装の照合） | 不透明型の公開境界を `CheckedLength`・`CheckedIndex` に限り、実装の `NonEmptyList[T]` が篩付きの List の別名 `List[T]{xs \| 0 < List.length(xs)}` であることと、小モデルの head・tail の組がその値の先頭と残りへの分解に当たることを足した | `Checked/NonEmptyList.lean` の `NonEmptyList`・`toList`、`CoverageRefinement.nonemptyType`。別名の字面は `crates/benitoite/src/prelude/stdlib/NonEmptyList.bnt` の型の宣言 |
| 01-12 5208（`StandardOrdinaryCoreBodies`） | 十二本と十二本を、Checked 系の十本と十本、名目の record `Benitoite.NonEmptyList.NonEmptyList`（欄 first・rest）の getter 二本と名前の射影二本に分け、名目の四本が今の公開の `head`・`tail` の本体でないこと、射影は合成表に入らず getter は内部の鍵だけで残ることを書いた | `StandardOrdinaryCoreBodies` の宣言表、`PublicNames.record_rows_not_public`、`StandardModelDeclarations` の b127・b128 の鍵 |
| 01-12 5212（`StandardOrdinaryCoreProgram`） | 「元の通常公開署名と実本体」を List・Map/Set・Range に限り、NonEmptyList の五本を名目の record の署名と本体とした。公開名の fromList・toList・head・tail が精密な本体へ、map が `%NonEmptyList.map.refined` へ写ることと、通常側の map と getter 二本が内部の鍵だけで残ることを足した。「NonEmptyListのfirst/restのnominal表現を保つ」は前の文へ移した | `StandardOrdinaryCoreProgram.all_lookup_typed`・`declarations_typed`、`PublicNames.nonempty_public_keys`・`nonempty_public_tels`・`record_rows_not_public`、`StandardSafeBodies.publicFromListRow` ほか、`StandardModelDeclarations` の b033・b105 の鍵 |
| 07-04 409（`PublicNames`） | NonEmptyList の公開名が精密な本体へ写ること、型の名前 `NonEmptyList[T]` を篩付きの List へ展開して読むこと、名目の record を読む本体が公開名から引かれないことの一文を足した（照合の表の範囲外の気付き。下の三段落が引く定理名の前方参照を回収する） | `PublicNames.publicKey`・`nonempty_public_keys`・`record_rows_not_public`、`CoverageRefinement.nonemptyType` |
| 07-04 1124（List の三モデルの照合） | 01-12 2736 と同じ直し | 01-12 2736 と同じ |
| 07-04 1740（`StandardOrdinaryCoreBodies`） | 「公開射影」を「射影」とし、名目の NonEmptyList が別名化の前の型であること、その getter と射影が今の公開の `NonEmptyList.head`・`tail` の本体でなく公開名から引かれないことを足した | `StandardOrdinaryCoreBodies` の宣言表、`PublicNames.record_rows_not_public` |
| 07-04 1744（`StandardOrdinaryCoreProgram`） | 「元の通常契約」「元署名・実本体」を、List・Map/Set・Range の二十二本と NonEmptyList の五本（名目の record の版）に分けて書き、今の公開名の五本が精密な本体へ写ることを足した | `StandardOrdinaryCoreProgram.all_lookup_typed`・`declarations_typed`、`PublicNames.nonempty_public_keys`・`record_rows_not_public` |

- 名目の record と通常側の三本（b033・b127・b128）を合成表から消すかは取りまとめの判断に残っている。消した場合は、01-12 5208・5212 と 07-04 1744 の「内部の鍵だけで残る」「公開名から引かれない」の文を直す。
- 見出しは改名していない。01-12 の ` ```text ` のブロックは変えていない。
- 検査: `cargo test -p benitoite --test spec_examples` は終了0（7件成功。既存のビルドの生成物を使い、ビルドは約6秒、試験は約4秒）。ルートのディスクの空きは 51 GiB（`df -h /`）。
