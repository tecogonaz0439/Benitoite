# V10.04 英語版と日本語訳・生成物

開始版は `m014/v10` の `20301c4ac409a038532d827a99d16b1302d145be` である。[V10.04 の割り当て](../units.md#v1004-英語版と日本語訳生成物)に従い、英語設計書 13 章とその日本語訳、日英の利用者向けリファレンス・導入、同梱 Skill の手書き文書とその日本語訳、AGENTS.md の保証要約を更新した。候補 CLI の 6 項目はすべて実装と一致した。候補を実行して得た観測ではなく、実装を読んで確かめた結果である。

## 設計書の変更と訳元

表の節名は英語版の見出しである。変更は日本語版の対応する節に入れ、下表の 40 桁を `git hash-object` で求めて訳元に記した。見出しは改名・追加・削除していない。

| 章・節 | 変更と根拠 | 訳元 blob SHA-1 |
|---|---|---|
| 00-01「Scope of guarantees」 | パスの対象が静的な上限に属するかどうかは、実行ごとに固定した起点と秘密の範囲の一覧（σ）で解釈する。01-07、07-01 と [`runtime/run.rs` の `run_input_at`](../../../../../crates/benitoite/src/runtime/run.rs) を照合。AGENTS.md の保証要約も同じ範囲に揃えた | `37595656b7df1e78fdaf41674fdcfc496dde9bd6` |
| 00-04「Types and effects」「Syntax and names」 | `entry root directory`（パスの起点）と `root directory`（モジュール読込の根）の定義を、単体とプロジェクトで区別した。前者は `run_input_at`、後者は [`pipeline.rs::entry_spec`](../../../../../crates/benitoite/src/pipeline.rs) と [`select_test_entries`](../../../../../crates/benitoite/src/cli/tools/test_runner/mod.rs) が根拠である。GC の根の項と用語は変えていない。新語の追加はない | `bd89a5c30d4ebec16562c647a616d6272fbc9116` |
| 01-03「Modules and imports (first release)」「Starting module (first release)」 | モジュール読込の根は単体では指定したファイルの親、プロジェクトでは選んだディレクトリである。`entry_spec` と `select_test_entries` を照合 | `9980e86b3711545e89c9b77542648aa188fb3bc0` |
| 01-07「Closed scope arguments」 | `{root}` の参照先を訂正。単体ではリンク解決後のスクリプトの親、プロジェクトではリンク解決後の選択ディレクトリである。後者は入口のファイルがリンクでもリンク先の親に変わらない。`run_input_at` と 02-09「Fixing path bases and preparing execution」が根拠である | `20eb14694afb1c13e43a8d0d71f7c8000dee2000` |
| 02-03「Type parsing」 | DET-R14。候補の解釈に入った場合、`[secretPath]` を内側の角括弧を含む一要素として保持する。[型引数から候補へ分ける `parse_arguments`](../../../../../crates/benitoite/src/syntax/parser/types.rs) と [対応する括弧を読み、要素の span を保存する `scope::parse`](../../../../../crates/benitoite/src/syntax/parser/scope.rs) を確認 | `d563e8454f0aa7321a235509a2bae0087c8e019f` |
| 02-04「Resolving scope arguments」 | DET-R14。標準の `File.Read` の範囲引数として内側のリスト式を拒否する。[`effect_arguments` → `normalize` → `closed_range`](../../../../../crates/benitoite/src/resolve/scope.rs) が、不正な一要素の span で E0520 を作る | `b72cb4fd32a7575a9f3085a3d2f35570d6bac1c0` |
| 02-05「Constraint generation」「Constraint solving」「Diagnostic codes for refinement checking」 | O124 の符号付きリテラル、DET-L23 の `try` と辞書、O167 の 03・05 の E0469 の主位置。実装の分岐と位置の根拠は次節 | `9641a616a92924acd3bb9c7209d038d7dd171eea` |
| 02-10「Internal representation of diagnostics」「Diagnostic codes」 | DET-R14 の内・外の角括弧の区別と、O124、DET-L13、DET-L23、DET-R12 の主位置。実装の分岐と位置の根拠は次節 | `dfe200da1adf4b96555812c731dc524fd29c5b9a` |
| 03-10「Type correspondence」 | DET-R12。戻り値を外部境界に対応付けられないときは、範囲引数を含む戻り値の型注釈全体を指す。実装の分岐と位置の根拠は次節 | `15f9c8951b396a1c20d78c75c5b6c07170a62dac` |
| 06-01「Specifying directories (first release)」 | モジュール読込の根を訂正し、Skill のハーネスが設定や依存を使うときはプロジェクトを渡すと明記。根拠は `entry_spec` と [`load.rs` の `project_entry` に応じた設定の読込](../../../../../crates/benitoite/src/modules/load.rs) | `efd2aa9aa0daebcf054c497899b1914be6917958` |
| 06-06「Background」 | 利用者が作る Skill のスクリプトも単体に限定されない。上の CLI の入口規則に揃えた | `82f05e2dae7402c27a7df2a2d5c895833468a98d` |
| 07-01「What each mechanism guarantees」 | パスの上限の表に σ による解釈を明記。既存の At、R0302、ハーネスと OS の分担の規定を保った | `70c21e8af81abe383f0803ecaeb956be5e68c802` |
| 07-03「Recording and citing results」 | [設計者の決定](../../README.md)と [units の文案](../units.md#07-03-に加える文案)どおり、`Final-state merging` の決定の直後に追記。受け入れ前の新規実行条件、`--final`、既存の見出しは不変である。移動の確認は元の全比較に足さず、移動のコミットに別記する | `931bd3916a29dae68c8399dbb03846acda9deafa` |

### 候補 CLI の根拠

[V10.02 の設計書への申し送り](../v10.02/design-gaps.md)の 6 項目を採用した。主位置の実候補での観測は V10.08 で行う。

| 固定票 | 診断の根拠 |
|---|---|
| [O124](../cli-expectations.md#o124) | [`exprs.rs::parse_unary`](../../../../../crates/benitoite/src/syntax/parser/exprs.rs) と [`generate.rs::{unary,literal}`](../../../../../crates/benitoite/src/typeck/generate.rs)。直接のリテラルには負号を含む式の span を使い、括弧があれば被演算子の内部の正のリテラルを検査する。接尾辞なしと `s64` は E0408、`s8`・`s16`・`s32` は E0447 |
| [O167 の 03・05](../cli-expectations.md#o167) | [`refine_lower.rs::{lower_comparison,lower_predicate_call,unsupported}`](../../../../../crates/benitoite/src/typeck/refine_lower.rs)。比較の被演算子を観測できない場合はその被演算子を示し、構成子の判定関数で受け手の型が違う場合は呼び出し全体を示す。どちらも E0469 |
| [DET-L13](../cli-expectations.md#det-l13) | [`calls.rs`](../../../../../crates/benitoite/src/typeck/calls.rs) の引数の式から作った `CallArg` の位置を使用する。[`solve.rs`](../../../../../crates/benitoite/src/typeck/solve.rs) の `flow_inner` の引数個数比較と `render_failure` の `primary(r.span)` を確認 |
| [DET-L23](../cli-expectations.md#det-l23) | [`effects/mod.rs::try_expr`](../../../../../crates/benitoite/src/typeck/effects/mod.rs) は式全体を対象型の制約に記録し、[`effects/special.rs`](../../../../../crates/benitoite/src/typeck/effects/special.rs) は `or die` の位置を `Show` の制約へ渡す。未確定の型に対する E0407 は [`context.rs`](../../../../../crates/benitoite/src/typeck/context.rs) と [`traits/solve.rs`](../../../../../crates/benitoite/src/typeck/traits/solve.rs) がそれぞれの位置に報告する |
| [DET-R12](../cli-expectations.md#det-r12) | [`external/check.rs`](../../../../../crates/benitoite/src/external/check.rs) は戻り値の型の対応付けで失敗すると `f.ret.span()` で `unsupported` を呼ぶ。型全体を指す E1010 であり、展開全体の予算を使い切った後の宣言単位の E1010 とは区別した |
| [DET-R14](../cli-expectations.md#det-r14) | 上表の 02-03・02-04 のとおり。外側の群ではなく `ScopeArgs::element_span()` の `[secretPath]` を指す。構文上候補として読めることは、閉じた範囲として使えることを意味しない |

## 利用者向け文書と Skill

- 日英のリファレンス §2・§21 に単体とプロジェクトの違いを揃えた。設定・依存を使う入口、設定に置ける `limits`、依存の設定で許すキーは `entry_spec`、`select_test_entries`、[`modules/package.rs`](../../../../../crates/benitoite/src/modules/package.rs)、[`modules/settings.rs`](../../../../../crates/benitoite/src/modules/settings.rs) を根拠とした。§21 の英語例 2 件は `// spec:` の見出しの英訳だけを直し、ソースと期待出力は変えていない。
- 日英のリファレンスの「Declared target bounds」「Scoped effects」「Scope」「Scoped values and IO」を同期した。起点付き範囲・`{secrets}` と互換用の `bounds: … all`、個別の `contracts` 版 1、`ScopeError.At` と従来の六つ、`Process.pathBases` と `Scope.checkPathInAt` の違いを記した。根拠は [`cli/check_report.rs`](../../../../../crates/benitoite/src/cli/check_report.rs)、標準ライブラリの [Scope](../../../../../crates/benitoite/src/prelude/stdlib/Scope.bnt) と [Process](../../../../../crates/benitoite/src/prelude/stdlib/IO/Process.bnt)、01-06・01-07・03-06 である。上限の開示は隔離、実行時権限制御、情報フロー制御のいずれも追加しない。
- 日英の導入に、ソースをビルドして同じ実行ファイルの Skill を入れ直す 0.0.14 の更新案内を置き、.03 で確認した移行へリンクした。ソースのみの版の末尾注記を 0.0.14 まで揃えた。[V10.03 の記録](../v10.03/results.md)に従い、過去の版の例、対照、移行手順は残した。
- 手書きの Skill の `SKILL.md`、`references/common-mistakes.md`・`idioms.md`・`inspection.md`・`language-comparison.md` とその日本語訳で、軽-4 の `blob/v0.0.13/` を `blob/v0.0.14/` に更新した。旧 v0.0.12 への固定参照は、既存欄・報告の受理条件と局所区間解析に限定して残した。ハーネスは検査と実行で同じ入口を指定し、個別の `contracts` が読めるときは起点付きの宣言上限をそこから説明する。`--preflight=json` は承認を待たず、`--version=json` の `formats` に載らない。根拠は [`cli/preflight.rs`](../../../../../crates/benitoite/src/cli/preflight.rs) と [`cli/mod.rs`](../../../../../crates/benitoite/src/cli/mod.rs) である。D10 で英語に入った `@proofSteps`・`limits` の報告段落は日本語訳にも補った。日本語訳を同梱に加えていない。

## 照合して変更しなかった範囲

- 01-02 のファイルヘッダ、`@proofSteps` の位置・引数、文法の生成元は関係する構文解析と D10 の反映記録に一致する。DET-R14 は構文解析で候補を保持する場合であり、正しい範囲を定める EBNF には加えない。
- 01-12 のコア計算・表層検査の写し、07-04 の交換・受理の記述、`formal/README.md` の版に訂正は要らなかった。[D10 の反映](../../d10/en/batches/k10.md)、[段末レビューの処置](../../reviews/RV-K10.09-handling.md)と現行の書き手・読者を照合した。Rust の `tests/desugar_export/{exchange_version,named,interval}.rs` と `tests/coverage_export.rs`、Lean の `Exchange/{Refined,Version}.lean` と `Interval/Exchange.lean` は corpus 21、builtins・stdlib table 10、coverage 8、coverage-program 9、区間 corpus/report 3（内包 Surface 18、traversal 1）で一致する。版 20 は内容より先に拒否する。製品の E0908 と交換の版拒否は別である。
- 定数の初期値と使用先、通常の関数本体と実装メソッドは、それぞれ選んだ実効上限を用いる。未指定は `null` で継承の対象とし、選択済みの値を上書きしない。Rust の `pipeline.rs::resolve_limits`・`typeck/context.rs::Body::for_definition`、Lean の `Exchange/{CheckInput,ConstantProofSteps,ProofQueries,BodyProofStepsExamples}.lean` と `Release/Refinement/Surface/{CheckInfer,CheckOpenInfer,CheckValueBinding}.lean` を照合した。照会ごとの `productionLimit` と比較用上限は別であり、残りの型の証明が必要な場合はその値を代入して照会を数える。右辺から得る関係と同形で残りの型も一致する場合だけの反射性、利用者が書いた同形の篩を Lean が上限 1・照会なしで受理し Rust が E0475 で止まる例、その P1 上の向きは 07-04 に記載済みである。形式化の定義・例・台本は変更していない。
- 06-09 の互換表と 0.0.14 の部分は [V10.03 の版表](../v10.03/versions.md) と `BREAKING_CHANGES` に一致する。U05 の残りは `cli/mod.rs`・`cli/check_report.rs`・`cli/tools/test_runner/check_report.rs`・`proof/steps.rs`、`examples/derive_inventory/mod.rs` と `tools/derive/derive.py` を照合した。製品は 0.0.14、既存の九形式の版は維持、`runPreflight` と `contracts` は各 1、`proof-steps-v1`、derive の inventory と意味ハッシュは各 5 である。版をまとめて置換しなかった。
- 未実装の保証、`formats.runPreflight`、全比較の新規実績は記載しない。D10 の既訳全体および docs/todo の TODO-376 の一覧は変更しない。TODO-376 の一覧に V10.10 で加える章は **00-01、00-04、01-03、01-07、02-03、02-04、02-05、02-10、03-10、06-01、06-06、07-01、07-03**。要約は「σ と入口の根、ハーネスのプロジェクト入口、候補 CLI の主位置 6 項目、全比較後の保管の規定を同期」である。

## 生成と固定票の引き渡し

生成物の内容の更新は見込まない。01-02 の文法、標準ライブラリのソース、診断の表は変えていない。[`generate.rs`](../../../../../crates/benitoite/src/cli/tools/skill/generate.rs) が生成する `references/grammar.md`、`references/diagnostics.md`、`references/stdlib/` と同梱一覧 `bundle.rs` は差分なしを期待する。手書きのファイルの本文は再ビルドした実行ファイルに同梱される。この環境では生成器を走らせず、生成物を手で書き換えていない。

[O120](../cli-expectations.md#o120) の三章の作業木の値と、同じ固定票で参照しているリファレンスの更新後の値を示す。生成・ビルド後の候補で `skill list`・`skill show` の本文、UTF-8 のバイト数と SHA-256 を再照合して固定する。値は読み取ったファイルのものであり、実候補の観測値ではない。期待台帳・`sha256.tsv` は変更していない。

| 対象 | バイト数 | SHA-256 |
|---|---:|---|
| Skill `references/grammar.md` | 15662 | `b7668c3212f609e77122b53b04d24c9ab3c59b0f0b51498a24782f6700e2cc90` |
| Skill `references/diagnostics.md` | 140137 | `9a55392fc3d4498ffd15b5abee2a4e19aafb650723d9920f4500e4f4571ac67b` |
| Skill `references/inspection.md`（TSV 455 行目） | 26467 | `c237f90809937db4e1c4402467e98d38844475e61bbfba625bd9add600d620d4` |
| 日本語 reference `benitoite.md`（TSV 716 行目） | 280938 | `c0d9b54cae061041fb87baabbcc9e370658130809d715b1dfd1c632fa720ede8` |
| 英語 reference `benitoite.md`（TSV 717 行目） | 247391 | `bf66362cee7fe49eca392c72457c35c954e712001b1feb9257a1627ca2678627` |

## 検査

手元では Python で英日 13 組の対応リンク、見出しの数・水準・順、変更前との見出しの一致、訳元 SHA-1、変更行のリンク先、コードブロックを照合した。版を固定した新しい外部リンクのアンカーは現行の英語文書で確かめた。`check_headings.py --include-lean` は 6,024 件、無効 0 件。`spec_coverage.py` の自己検査と集計は終了 0、完了条件の未記入は 0 件である。`git diff --check` に指摘はない。Rust・Lean のビルドとテスト、候補 CLI、生成器、全比較は起動していない。

[work .04](../checks.md#四水準の割り当て)として、取りまとめが別機で以下を行う。まず自動選択の `--dry-run` を確認し、選択不足は同じ 1 回の作業末に名指しする。所要は別機のビルド状態によるため不明である。

```sh
scripts/check.sh --level work --base 20301c4ac409a038532d827a99d16b1302d145be --dry-run
scripts/check.sh --level work --base 20301c4ac409a038532d827a99d16b1302d145be --only heading_refs,spec_tally,spec_examples,reference_examples,skill_docs,skill_generated --dry-run
scripts/check.sh --level work --base 20301c4ac409a038532d827a99d16b1302d145be --only heading_refs,spec_tally,spec_examples,reference_examples,skill_docs,skill_generated
```

- `heading_refs` は Lean を含む見出し参照、`spec_tally` は仕様印と完了条件の集計である。仕様の `text` 例は変えていないが、仕様章の差分から自動選択される `spec_examples` は一度だけ含める。
- `reference_examples` は英語のリファレンス例の実行である。§21 の依存例と設定例は [共有実行器](../../../../../crates/benitoite/tests/doc_examples/mod.rs) がプロジェクトとして渡す。日本語の設計書・reference・Skill の例はこれらの実行器の読者ではない。日本語のコード例の本文・期待は変更していない。導入のコマンド例も実行器の外であり、既存のブロックは変えていない。実候補での単体拒否・プロジェクト受理は V10.08 の O100・O155 で照合する。
- `skill_docs` と `skill_generated` で同梱文書と生成物を照合する。後者が `cargo run -p benitoite --example gen_skill` 相当を行うため、別枠の生成実行は重ねない。生成物と同梱一覧に差分が出れば、候補を固定する前に原因と差分を確認する。共有実行器も Skill・標準ライブラリの実行可能な例も変えていないため、`--test skill_examples --test stdlib_doc_examples` の追加は不要である。

## 追記 レビューの処置

[RV-V10.04 の処置](../../reviews/RV-V10.04-handling.md)で中 1 件・軽 9 件を採用した。07-03 の保管の規定は文面を保ったまま再利用の説明の後へ移し、units の位置指定も揃えた。02-10 の主位置の一覧は診断の内部表現に置き、整数リテラルの式で E0447 とする幅に `u16`・`u32`・`u64` を含め、`u8` の E0446 を区別した。σ の定義への参照、英日 reference の用語・リンクと表の順、手書き Skill のアポストロフィ、日本語設計書の用語・許容の表現を直した。TODO-376 に渡す 13 章の一覧は変わらない。

| 更新した訳元 | blob SHA-1 |
|---|---|
| 00-01 | `6351444ce77dc0ab29d43b9ab0195dd39c87cbf3` |
| 02-10 | `af4af84c21583c014f86c168ef87b394aa02a532` |
| 07-01 | `7096bd3d09c7327782e364e767ccd741e745f331` |
| 07-03 | `e9d2f7b647614ed925e1bd326f7bfc27269abf4d` |

D1 は [DET-L13](../cli-expectations.md#det-l13) にパイプと部分適用の補助観測を追加した。D2 は [DET-L23](../cli-expectations.md#det-l23) の対象型未確定と `or die` の既存二例に観測欄を追加した。いずれも V10.08 で先頭エラーの符号と主位置を採る。D1 の観測を固定判定に加えず、D2 の固定期待は実測で上書きしない。

[sha256.tsv](../cli-inputs/sha256.tsv) に D1 の入力 2 件と変更した参照文書 13 件の指紋を反映した。上の「生成と固定票の引き渡し」の表はレビュー前の値である。現在の O120 向け `references/inspection.md` は 26,465 バイト、SHA-256 は `d6cd40b4b1ce8ab0b4f51364e6de08ecc0f7a63567db94732ed2eb2f43c768d6` である。`SKILL.md` は実候補の版置換後の本文で照合する。文法・診断・標準ライブラリの生成元は変更していない。

静的照合では、保管の文案と移動以外の 07-03 の本文、英日 7 組の訳元と見出し、変更したリンク、DET-L13・DET-L23 の既存の期待、DET-L23 の入力の位置 2 件、指紋 718 件が一致した。Lean を含む見出し参照は 6,024 件、無効 0 件であり、`git diff --check` に指摘はない。ビルド、テスト、候補 CLI、生成器は実行していない。

## 追記 作業末の検査（取りまとめ）

| 検査 | 版 | コマンド | 終了 | 外側の時間 |
|---|---|---|---:|---:|
| 作業末 | `f1b41c05c59e9f6700c7e27ec95d78c021aff81a` | `scripts/check.sh --level work --base 20301c4ac409a038532d827a99d16b1302d145be`（自動の選択、先に `--dry-run`） | 0 | 748 秒 |
| レビューの処置の後の作業末 | `3bf31444916bc7fb3b973c34206fcc971be65a61` | `scripts/check.sh --level work --base b670e8e3205cdb38c062a139675d6a226eee27bd`（同上） | 0 | 750 秒 |

同梱 Skill を変えたので、自動の選択は計画の名指し（見出し・仕様の印・仕様と reference の例・Skill の文書と生成物）より広く、fmt・clippy・lib 全件・統合テストの全ターゲット・規約を含んだ。`skill_generated` は生成の差なしで通った。記録は [logs/](logs/)。

その後、取りまとめが候補 CLI の O120 の Skill 三章の期待を、`3bf31444916bc7fb3b973c34206fcc971be65a61` のコミット済みファイルのバイト数と SHA-256 で固定した。これで固定票の未固定は 0 である。
