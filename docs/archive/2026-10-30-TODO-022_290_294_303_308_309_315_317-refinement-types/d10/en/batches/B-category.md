# D10 区分 B の実施記録

開始版は `m014/d10-en` の `c673e6e0fc48c30dbbacbf4e659f7518dbcae1c4`。英語版・日本語版の設計書は編集していない。`.lean` はコメントも変更せず、`lake` は実行していない。作業ディレクトリの Git への書き込みは行っていない。

## 一括置換

[置換の道具](../tools/migrate_heading_references.py)は、[見出し対応表](../headings.tsv)の 944 行の置換先を英語版の章と水準で照合してから、章番号と旧見出しを鍵に置換する。複数の見出しを続けて引く箇所も個々に照合する。元と同じか、すでに英語版の見出しを引いている参照は変更しない。置換は該当範囲に限り、改行・BOM・不正な UTF-8 を含むテスト入力の他のバイトは保つ。自己検査では章の区別、複数の見出し、未対応の報告と保持、変更後の再実行、バイト列の保持を確かめた。

| 区分 | 自動置換 | 変更したファイル |
|---|---:|---:|
| コメント等にある見出し | 3,595 | 696 |
| 仕様印とゴールデンに表示される同じ印 | 1,021 | 767 |
| 合計 | 4,616 | 1,391（重複を除く） |

内訳は[置換表](heading-replacements.tsv)に記した。行番号は置換前の開始版 `c673e6e0f` のものである。fuzz では 6 ファイルの 7 見出しを置換した。開始版を proposal 第 2.2 節の正規表現で追跡ファイルに限って数えると、コメント等は 1,156 ファイル・4,587 参照・4,782 見出し、仕様印の字面は 779 ファイル・1,081 行だった。この数は既に英語のもの、試験が作る文字列、その文字列を解説する例、および `.lean` を含むため、置換表の件数とは一致しない。自動置換以外に、`06-01 の「…」` の複数行の引用 4 件、`06-04 の「結果の報告」`、01-02 の例を指す試験メッセージ、既に英語だった字句の引用の書式を個別に揃えた。

一括置換には `--apply --skip-lean --report-dir <tmp>` を指定した。`--apply` を省くとファイルを変更せずに置換表を作る。初回の移行後に再照合したときの「置換候補・未対応 0 件」は、`.lean` を除き、初回の道具が拾えた書式に限った数である。ゴールデンの位置を計算する道具も同じ開始版を指定した再実行で更新候補 0 件だった。

### 鍵に当たらなかった参照

[未対応の一覧](heading-unmatched.tsv)は 16 件で、15 件を現行の参照先へ直し、1 件は不要な旧実装プランの参照を除いた。置換先は対応表の英語列から取得した。

| 検出した旧参照 | 件数 | 処置と根拠 |
|---|---:|---|
| 10-19「第三者のライセンスの表示」 | 1 | 05-01 の `License notices`。配布物の第三者ライセンスの記述を指す |
| 07-04「PathBases の発行」 | 3 | 発行の動作を指す 2 件は `Correspondence of path bases and runtime checks with the language implementation`、形式化の前提を指す 1 件は `Trust conditions of the formalization with refinements` |
| 02-08「別名の展開」 | 1 | 01-06 の `Type aliases (first release)`。範囲引数付き別名が指す型を定める |
| 02-03「式」 | 1 | `Context restrictions`。構文の文脈による制限を定める |
| 01-07「エフェクトの包含」 | 2 | 01-06 の `Effect subsumption`。関数型のエフェクトを比べる規則を定める |
| 01-12「data の変性」 | 1 | 02-05 の `Variance inference for data and records`。変性の推定と再検査を定める |
| 02-05「typeck::scoped_calls」 | 1 | `Inputs for mandatory Scope checking`。射影・拡大を含む規則の入力と範囲の選択を定める |
| 01-04「Float32」 | 1 | `Float`。Float32 を含む型とビット情報の扱いを定める |
| 06-09「設定ファイル」 | 1 | ``Handling of `test` and `fmt``` のうち `fmt` が設定ファイルを検査せず整形する規則を指す |
| 00-02「依存するクレート」 | 1 | fuzz の README から旧実装プランの参照を除いた。直前の 00-03 の現行のライセンス節へのリンクは保った |
| 01-02「属性」「組と let のパターン」「パターンの拡張」 | 3 | それぞれ `Attributes (first release)`、``Tuples and `bind`/`shadow` patterns (first release)``、`Pattern extensions (first release)` |

変更しなかった `.lean` 内には、英語版に未移行の参照が 800 件ある。[別表](heading-lean-deferred.tsv)に、対応表で置換先が分かる 759 件と、現行の参照先を判断する必要がある 41 件を記した。

[RV-D10-B](../../../reviews/RV-D10-B.md) の処置では、初回の道具が拾えなかった参照を 54 ファイルで 114 件直した。レビューが挙げた 64 件と、検査範囲を広げて見つけた 50 件である。見出し自体が途中で改行されていたものは 53 件で、残り 61 件は見出しが一行に収まるものだった。いずれも対応表で英語版の見出しを決め、`typeck/tests/refinement.rs:4133` の参照は章番号も 01-07 から 01-06 に直した。[追補の置換表](heading-review-replacements.tsv)の行番号は、レビュー処置の開始版 `bf8e1ef8c` のものである。

## 直書き・生成物と検査への組み込み

| 対象 | 変更・確認 |
|---|---|
| `generate.rs` | 文法を引く定数とエラー文を 01-02 の `Full first-release grammar` に揃えた。単体試験の見出しと EBNF 注記を英語にした |
| `skill_docs.rs` | 同じ文法見出しを使い、規則の数と注記の除去を既存の試験で確認した |
| `spec_examples.rs` | 01-02 の `Example` を引く。既存の `EXPECTED_FAILURES` 7 件のうち、英語版の例でコメントが変わった 3 行を一致させた |
| `parser/effects.rs`、`parser/mod.rs` | 01-02 のエフェクト節、プログラムと宣言、ブロックと文、モジュールと import、例、および 01-01 の改行による区切りを、対応表から引いた |
| `parser/traits.rs`、`bytecode/codegen/tests.rs` | 01-10 のブロック、01 部と 08-04 の例の選び方は変更しない。既存の試験で英語版を読めることを確認した |
| `spec_coverage.py` | 英語の節名、対象外の 7 見出しと初回リリース版の表を使う。自己検査では最小実行版の表の除外と、初回リリース版の表の行の欠落も確かめる |
| `acceptance/INDEX.md` | [完了条件の対応表](../completion-conditions.tsv)の 4 行を適用した。テスト名と最小実行版の表は変更していない |
| `interval-budget/regenerate-reference.py` | 保存した三表のヘッダと生成器の参照を変更した。開始版の本体を使って生成器の出力を照合し、本体がバイト単位で同一であることを確認した。Lean の再評価は行っていない |
| `scripts/check/test_policy.py` | 仕様印と完了条件の検査入力を英語に揃えた。実在する複数の参照を受理し、コードブロック内にしか現れない見出しと存在しない仕様印を拒否することを検査する |
| `scripts/check.sh` | 既存の分類に対し、`work` と `change` の `heading_refs` を加えた。参照を書く側・英語の設計書のどちらを変えても選ばれる。旧指定・`stage`・`release` の検査集合は変えていない |
| 同梱 Skill | `cargo run -p benitoite --example gen_skill` を実行した。`skill/` 内の文法・診断・標準ライブラリ文書には差分がなく、埋め込み一覧の先頭コメントだけが変わった |
| ゴールデンの位置 | コメントのバイト長の変化による位置だけを[更新の道具](../tools/relocate_golden_offsets.py)で計算した。JSON のスナップショット 444 ファイルを更新した。単独 CR の表示例 1 件は、同じ変更による列と下線の位置も揃えた。診断文・診断コード・終了状態の期待値は変えていない |

現行の完了条件表には末尾の ADR 注記がないため、レビュー処置で注記を無視する比較を取り消した。自己検査の一時ディレクトリは引き続き Python の既定の場所を使う。作業時に指定した `TMPDIR` に従わせ、一時入力を道具のディレクトリに作らないためである。

## 検査結果

| 検査 | 結果 |
|---|---|
| 仕様カバレッジ集計と自己検査（`spec_tally`） | 合格。申し送りの仕様印 934 件と完了条件表 1 件は 0 件。初回リリース版の索引の未記入も 0 件 |
| 英語版に対する見出し存在検査（`heading_refs`） | `.lean` を除いた 4,999 件中不一致 0 件。`--include-lean` では 5,804 件中、未変更の `.lean` の 800 件だけが不一致 |
| 仕様の例、同梱 Skill の生成文書（`spec_examples`、`skill_docs`） | 7 件、8 件が合格 |
| パーサ、コード生成、Skill 生成器の単体試験 | それぞれ 110 件、27 件、5 件が合格。lib 全体では 2,192 件が合格し、34 件が無効、HTTP の 6 件がソケット操作の `Operation not permitted` で失敗 |
| ゴールデンテスト | 940 件を実行。位置のスナップショットを更新後、ネットワークの 10 件だけがソケット操作の `Operation not permitted` で失敗。比較試験は 296 件が一致 |
| Rust の整形と lint | `cargo fmt --all --check`、通常構成の clippy、`heap-verify,alloc-stats` 付きの clippy が合格 |
| 検査方針の自己検査（`policy_selftest`） | 見出し検査の入出力・シェル構文・work と change の自動分類を確認する 4 件が合格。全体 41 件では 2 件が一時 Git の削除時に失敗したが、該当する 5 件の再試行は合格。残る `formal_plan.py --self-test` は `timeout exit lost` で終了 2。同ファイルの開始版も、この環境では `ps` を実行できず終了 2。コメントと docstring を除いた Python の構文木は開始版と一致 |
| work の自動分類の試行 | 開始版の完全 ID を指定した `--dry-run` は終了 3。従来から未分類の `scripts/check-heap.sh` と `scripts/release/licenses.sh` を報告した。両スクリプトの変更はコメントのみ。分類を変えず、`spec_tally,heading_refs` の名指し実行で合格を確認した |

## 取りまとめでの確認

ソケットを開け、子プロセスを `ps` で監視できる環境で、リポジトリの根から次を実行する。`<tmp>` はその環境の一時ディレクトリを表す。

```sh
export TMPDIR="<tmp>"
export CARGO_TARGET_DIR="$TMPDIR/target"
export CARGO_INCREMENTAL=0
cargo test -p benitoite --lib --test golden --no-fail-fast
python3 -B scripts/check/test_policy.py
```

自動分類を再確認するコマンドは次のとおり。自動分類の停止を受けて work の検査をまとめて実行する場合は、従来の分類を維持したまま検査の集合を名指しする。

```sh
BASE=c673e6e0fc48c30dbbacbf4e659f7518dbcae1c4
scripts/check.sh --level work --base "$BASE" --dry-run
scripts/check.sh --level work --base "$BASE" \
  --only spec_tally,heading_refs
```

| 残る作業 | 見込み |
|---|---|
| 別環境で lib・ゴールデン全件と検査方針を再検査 | キャッシュがあれば各 1〜3 分程度。環境の準備時間は不明 |
| `.lean` の置換 759 件・参照先の判断 41 件を含めるか確認 | 不明 |
| 取りまとめの差分レビューと設計者の受け入れ | 不明 |

### 取り込みのときの手順

D10 を取り込む変更で、英語版 07-03 の「Check units and selection」に `heading_refs` を加える。検査の単位の表に実行コマンド `python3 -B scripts/check/check_headings.py` と照合範囲を記し、`work`・`change` で名指しできる単位の列挙と、自動選択の説明を `scripts/check.sh` に揃える。日本語版と訳元の blob SHA-1 も同期し、検査を記す `docs/workflow/` の文書との整合を確認する。レビュー処置の作業では設計書の本文を変更していない。

## 別機で見つかった診断位置の追補

追補の開始版は `202d5f9acf3dfa50416bd2fdb52f44ec896f4364`。別機の `tests_related` では、`desugar_export` の整形ヘッダと閉じていない文字列の検査が、区分 B の置換前のバイト位置を期待していた。同じ試験で後に検査する依存の根の重複にもずれがあった。

区分 B で変えた `testdata/` の `.bnt` 752 ファイルを開始前後で比較し、735 ファイルでコメント行のバイト長が変わっていた。各入力のパスと末尾名を `git grep` で逆引きし、Rust の試験、形式検証の Python の試験、JSON の台帳を照合した。書き出しの入力一覧と振り分け表は入力名や診断の符号だけを持ち、位置の修正は不要だった。整形の期待値、WASM 用の Rust ソース、区間解析の TSV のヘッダにも変更があったが、追加の位置の期待はなかった。R 段の文書に保存した当時の台帳と計測結果は変更していない。

下表の入力名は `crates/benitoite/testdata/` からの相対パスである。表の範囲は半開のバイト範囲で、両端の移動量を符号付きで示す。対象のバイト列は置換前後で一致し、診断対象の行と列は変わらない。

| 位置を固定するファイル | 入力 | 旧 → 新 | 両端の移動量 | 範囲の前のコメントの増減 |
|---|---|---|---:|---:|
| `crates/benitoite/tests/desugar_export.rs`、`scripts/check/fixtures/formal-fragment-rejections.json` | `fmt/header.bnt` | [58, 65) → [39, 46) | −19 | −19 |
| `crates/benitoite/tests/desugar_export.rs`、`formal/tests/test_named_exchange.py`、`scripts/check/formal_plan.py` | `lexical/unterminated_string.bnt` | [73, 84) → [67, 78) | −6 | −6 |
| `scripts/check/formal_plan.py` の誤位置の拒否対照 | `lexical/unterminated_string.bnt` | [74, 84) → [68, 78) | −6 | −6 |
| `crates/benitoite/tests/desugar_export.rs` | `packages/dependency-root-overlap/main.bnt` | [76, 79) → [66, 69) | −10 | −10 |
| `formal-fragment-rejections.json` | `fmt/blank_lines.bnt` | [33, 53) → [35, 55) | +2 | +2 |
| 同上 | `fmt/comments.bnt` | [62, 82) → [54, 74) | −8 | −8 |
| 同上 | `fmt/example.bnt` | [34, 54) → [40, 60) | +6 | +6 |
| 同上 | `fmt/indent.bnt` | [65, 85) → [70, 90) | +5 | +5 |
| 同上 | `fmt/line_ends.bnt` | [69, 89) → [81, 101) | +12 | +12 |
| 同上 | `fmt/multiline_string.bnt` | [124, 144) → [104, 124) | −20 | −20 |
| 同上 | `fmt/spaces.bnt` | [86, 106) → [81, 101) | −5 | −5 |
| 同上 | `fmt/try-actions.bnt` | [177, 178) → [162, 163) | −15 | −15 |
| 同上 | `syntax/refinement-syntax-s3-predicate-accepted.bnt` | [98, 105) → [99, 106) | +1 | +1 |
| 同上 | `syntax/refinement-syntax-s4-deciders-accepted.bnt` | [97, 113) → [98, 114) | +1 | +1 |
| 同上 | `syntax/refinement-syntax-s8-range-parameter-accepted.bnt` | [62, 67) → [63, 68) | +1 | +1 |
| 同上 | `syntax/refinement-syntax-s9-range-uses-accepted.bnt` | [60, 65) → [61, 66) | +1 | +1 |

`cargo test -p benitoite --test desugar_export` は 108 件合格・4 件 ignored（約 54 秒）。台帳の更新 13 行のうち、整形ヘッダはこの試験で、ほかの 12 行は実際の CLI の先頭エラーの符号・ファイル・範囲との照合で確認した。表層検査の判定を読む自己検査（`_test_surface_verdicts`）と、形式検証の台帳を既存の作成器で照合する検査（手書き 26 行・全 442 件・根拠のない項目 0 件）も通った。`test_named_exchange.py` の該当試験は形式検証の実行ファイルが手元になく、実行していない。

### K10 の取り込み時に台帳の位置を揃える

[台帳の位置を直す道具](../tools/relocate_fixture_offsets.py)は、指定した二つの版からコメントによる移動量を求め、元の位置が指したバイト列が新しい位置にもあるときだけ範囲を書き換える。出力は比較用の別ファイルであり、元の台帳と承認の欄は変えない。

```sh
D=docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/d10/en
BASE=c673e6e0fc48c30dbbacbf4e659f7518dbcae1c4
D10=202d5f9acf3dfa50416bd2fdb52f44ec896f4364
K10=3e0f9bace287fb2bd1d6c489203b8e77e6b87478
for name in formal-fragment-rejections formal-surface-expectations; do
  python3 -B "$D/tools/relocate_fixture_offsets.py" "$BASE" \
    --inputs-at "$D10" --fixture-at "$K10" \
    --output "<tmp>/$name.json" "scripts/check/fixtures/$name.json" || break
done
```

1. 取り込んだソースを D10 版と照合する。K10 で同じ入力に別の変更があれば、候補をそのまま適用せず、先頭診断と対象のバイト列を確認する。上の K10 版では対象の入力 752 ファイルは D10 の開始前と一致した。
2. 候補と取り込んだ台帳を照合し、確認した位置の差分だけを入れる。この版の K10 では `formal-fragment-rejections.json` に 16 件、`formal-surface-expectations.json` に 379 件の位置差がある。後者の 379 件は、D10 で更新したゴールデンの先頭診断 363 件と、前者の更新後の 16 件に一致した。
3. 統合後の `scripts/check/formal_plan.py` の `_draft_surface_expectations` を実行し、`unexplained` が空であることと、診断の符号・対象・位置が台帳と一致することを確かめる。同じ `key` にある `evidence` をパス単位で突き合わせ、内容が変わった根拠ファイルの `bytes` と `sha256` を新しい値に更新する。承認の欄や別の根拠を上書きしない。上の版の比較では、D10 のゴールデンと手書き台帳の更新に伴う根拠参照の差は延べ 422 件だった。

既存の作成器の結果を `<tmp>` に保存するには、リポジトリの根で次を実行する。出力をリポジトリの中に限定する既存の CLI ではなく、同じ作成関数を直接呼ぶ。

```sh
python3 -B - "<tmp>/expected-diff.draft.json" <<'PY'
import json
from pathlib import Path
import runpy
import sys

plan = Path("scripts/check/formal_plan.py").resolve()
sys.path.insert(0, str(plan.parent))
draft = runpy.run_path(str(plan))["_draft_surface_expectations"]()
assert not draft["unexplained"], draft["unexplained"]
Path(sys.argv[1]).write_text(json.dumps(draft, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
PY
```

| 残る作業 | 見込み |
|---|---|
| 別機で作業末の検査を再実行し、未実行だった単位を確認する。既存の形式検証の実行ファイルで `python3 -B formal/tests/test_named_exchange.py ExchangeTests.test_whole_corpus_readers_keep_rust_rejections` も実行する | `desugar_export` は約 1 分。それ以外は不明 |
| K10 取り込み時に台帳と根拠の差分を確認し、取りまとめのレビューと設計者の受け入れを行う | 不明 |

## 共有 Sandbox の片付けの追補

開始版は `3ac280a30eefaaaeb12989b8ea4c3f7ff764a2c3`。修正前は、参照 0 件の試験が `empty-fixture/` に二つの `README.md` を残していた。その直後に差分範囲の試験を実行すると期待の 5 件に 2 件が混ざって失敗し、差分範囲の試験だけを走らせると通った。

見出し検査の二つの試験で、入力の作成から `try` に入れ、`finally` でその試験が作ったファイルとディレクトリを片付けるようにした。試験の期待値と検査の選択は変更していない。区分 B が追加・変更した分類試験も含め、同じ Sandbox で個別の試験の前後を比較し、Git が差分として数える追加・変更が残らないことを確認した。既存の分類試験が残す空ディレクトリは従来どおりで、差分には含まれない。

`python3 -B scripts/check/test_policy.py` の全 42 件を実行し、別機で落ちた `test_work_diff_range_includes_staged_untracked_deleted_and_renamed` が通ることを確認した。手元では 39 件が通り、残る 3 件は別機の報告では通っている。内訳は `IgnoredTests` の `test_release_stack_requires_exactly_ten` と `test_selection_and_batch_execution` の一時 Git を片付けるときの `Directory not empty`、および `test_formal_plan_self_test` の `timeout exit lost` である。いずれも今回の修正前にも手元で発生しており、これらの試験は変更していない。

## 別機の作業末の検査の結果（取りまとめ）

別機 mpgz690edgew で、基準 `c673e6e0fc48c30dbbacbf4e659f7518dbcae1c4` に対して、設計者が名指しした 16 単位（`--only doc_default,fmt,formal_build,heading_refs,heap_checks,lib_default,lint_default,lint_heap,migrate_selftests,policy_selftest,python_syntax,skill_eval_selftest,skill_generated,source_rules,spec_tally,tests_related`、`tests_related` は統合試験の 45 ターゲットを `--test` で全て指定）を走らせた。`check.sh` は最初の失敗で止まるので、止まった後の単位は分けて走らせた。

| 回 | 版 | 単位 | 終了 | 外側の時間 | 内容 |
|---|---|---|---:|---:|---|
| 1 | `6d8233023` | fmt から migrate_selftests まで（12 単位） | 1 | 996 秒 | migrate_selftests の前の 11 単位は成功（試験の結果 46 行、成功 2,965・失敗 0・無視 48）。migrate_selftests は 13 件失敗・1 件誤り |
| 2 | `6d8233023` | migrate_selftests | 0 | 106 秒 | 6 件・10 件とも成功 |
| 3 | `6d8233023` | skill_eval_selftest から（4 単位） | 1 | 82 秒 | skill_eval_selftest は成功。policy_selftest は 42 件のうち 1 件失敗 |
| 4 | `6d8233023` | formal_build | 0 | 2,613 秒 | 最大常駐 8.96 GB |
| 5 | `51283329a` | policy_selftest | 0 | 119 秒 | 42 件成功（共有 Sandbox の片付けの直しの後） |
| 6 | `51283329a` | heap_checks | 0 | 816 秒 | 設計者の決定で別機に Miri（nightly 1.102.0、2026-11-25）を入れた後。Miri（mark-sweep）59 件、Miri の対象ごと 52 件、ヒープの乱択 51 件が成功。最大常駐 6.62 GB |

- 1 回目の migrate_selftests と、3 回目より前の skill_eval_selftest の失敗は、実行の環境による。台本が cargo の出力先を作業木の外に変えていたが、`tools/try-actions-migrate/test_migrate.py` と `migrate.py` は例のバイナリを、`tools/skill-eval/skill_eval.py` は `benitoite` を、`<リポジトリ>/target/debug/` に固定して探す。出力先を既定に戻して走らせ直し、通った。D10 はこれらの道具を変えていない。
- 3 回目の policy_selftest の失敗は、区分 B で足した試験の片付けの漏れによる（前節）。直した版で 5 回目に通った。5 回目の版と 1〜4 回目の版の差は `scripts/check/test_policy.py`・本書・所要の記録だけであり、ほかの単位の入力は変わらない。
- 前節の残りの作業に挙げた `python3 -B formal/tests/test_named_exchange.py ExchangeTests.test_whole_corpus_readers_keep_rust_rejections` は、4 回目の後の作業木（`51283329a`）で 1 件成功した（7 秒）。
- heap_checks は、初めは別機に Miri がなく止まった（`rustup component add --toolchain nightly miri` を求める）。設計者の決定（2026-11-29）で mpgz690edgew に Miri を入れ、6 回目で通った。これで名指しした 16 単位が全て通った。

## 06-06 の日本語版の同期

TODO-376 をリリースの条件にしないため、設計者の決定（2026-11-29）に従い、区分 A で英語版 06-06 に足した段落の訳を本版の日本語版 06-06 に加えた。

> 設計書は、これらの文書とは別に管理する。英語版（`docs/design/`）を正とし、日本語版（`docs/ja/design/`）はその訳である。
