# K10 段末の直し（Rust と比較の台本）

開始版は `72789558521f73e4c952163a430b75dff7b438fe`（`m014/k10-int`）。[段末の調査の TODO-380 案 A](../../reviews/RV-K10-stage-small-limits-options.md) に従う。初回は `formal/` の Python 台本にも版の追随が要ると分かり中断した。設計者の追記に従い台本だけを追随させた。Lean の定義・証明・固定 JSON、TODO-381 の Rust 側、`testdata/` は変更していない。

## 定数の検査と照会の上限

型検査は `Body::for_definition` が定数の宣言元で選んだ `StepLimit` を `TypeckOutput` の定数の表に記録する。関数・実装メソッドの上限の表、上限の優先順、Rust の受理規則は従来どおりである。書き出しは記録済みの値を `constants[].effectiveProofSteps` に書く。版のない標準本体の採取資料と、別形式の独立区間交換には欄を加えない。

応答器と比較台本は、定数が出現する位置と各照会の位置を元の corpus から照合する。定数の初期値の子 0 以下では宣言元の上限を使い、参照結果を使用側の型へ変換する義務には使用側の上限を使う。入れ子は最も内側の明示値を使い、独立入力の明示の `null` はその時点の値を引き継ぐ。照会の `productionLimit` は倍率前、`comparisonLimit` は倍率を一度だけ掛けて飽和させた値である。標準の固定本体と旧来の標準実装の上限は変更していない。

## 版の追随

Rust の書き出しと応答器、`formal_plan.py` と方針の自己検査、名前付き・At・Range の読み手、`formal/tests/` の証明書走査・名前付き・区間・幅付き数・try の台本を版 21 にそろえた。表 10、網羅性 8・9、照会・応答 1 は据え置いた。版 20 は Rust と Python の拒否対照に残した。幅付き数の台本は数と期待コアを従来の固定資料から読み、書き出す文書の版だけを台本で指定する。K10 の旧実行記録に属する版 20 の台本・資料は、その実行版の記録として保存した。

## J-R60-11 の案 A による再固定

起草器 `formal_plan.py::_draft_surface_expectations` を版欄の変更前後に同じ入口で実行した。独立の起草 523 行・未説明 0 件で、証拠以外の全欄が一致した。現行台帳 524 行のうち 59 行の証拠を再固定した。`routing-manifest.json` は 1,938 行の版欄だけ、`exchange-manifest.json` は `namedVersions.corpus` だけを変更した。証拠のバイト数はどちらも不変である。

| 資料 | バイト数 | 再固定した参照数 |
|---|---:|---:|
| `routing-manifest.json` | 433,059 | 35 |
| `exchange-manifest.json` | 590,761 | 24 |

鍵と順序、除外、判定、承認、証拠の参照先の変化はすべて 0 件である。全証拠のバイト数と SHA-256 を現物に照合し、作り直した独立期待と承認済みの台帳の照合 `_require_independent_surface_expectations` も通った。[再固定した 59 行と旧新の指紋](evidence-only.json)

## 検査

修正前の書き出しに期待値 100,000 の照合を一時的に加え、欄が欠けて `Null` を返す理由で失敗することを確認した。修正後の統合試験は、単一ファイル、入口だけに設定した依存プロジェクト、入口と依存が別設定の入れ子、CLI 指定と実装メソッドを通す。宣言元の上限を下げた負例は初期値 `20`、使用側の上限だけが足りない負例はメソッド内の `nested` で E0475 になる。出力を型検査の記録と照合するだけでなく、選んだ値・出どころと診断の位置を独立した期待値で検査する。

作業末の入口は `scripts/check.sh --level work --base 72789558521f73e4c952163a430b75dff7b438fe --test desugar_export --test cli_process --only fmt,lint_default,lib_default,tests_related,source_rules,skill_generated,spec_tally` とした。自動選択の `formal_build` はこの機で `lake` を起動しないため、`policy_selftest` の一括実行は `ps` による監視と一時 Git リポジトリへの書き込みを含むため除いた。対象の版と上限を調べる Python の自己検査は個別に行った。Git の書き込み操作は行っていない。

初回は `lib_default` で終了 1。関数・実装メソッド専用の表に定数も入れたため、既存の試験が 1 件失敗した。定数の表を分け、既存の試験は変更しなかった。ほかの 6 件はソケット作成が `Operation not permitted` となった HTTP の試験だった。失敗で後続の項目へ進まなかったため、修正後は `lib_default` 以外を同じ `work` の入口で実行し、ライブラリはその HTTP 6 件だけを `--skip` で外して再実行した。

| 最終の検査 | 結果 |
|---|---|
| ライブラリの再実行 | 2,204 件成功、失敗 0、既存の無視 34、HTTP 6 件除外。既存の本体上限表の試験も成功 |
| 作業末の残り | `desugar_export` 117 件成功・既存の無視 4、`cli_process` 78 件成功。clippy・fmt、静的な実装規約、生成済み Skill、仕様集計も終了 0 |
| `formal-exchange` | 応答器 19 件、CLI の形式比較 4 件、同構成の clippy（警告をエラーとする）と CLI のビルドはいずれも成功 |
| Python とシェル | 変更した Python 16 本とシェル 3 本の構文、版 21・照会ごとの上限・合成・読み戻しの自己検査、`test_named_final.py` 8 件が成功 |
| 反例 2 件の Rust 実入口と版 21 の採取 | 両例とも `benitoite check` は終了 0。実 CLI が比較の子へ渡す三文書を、採取だけする子で受けた。定数 2 件の値は各 100,000、使用側の関数は 1 で、Python の読者も通った。Lean の受理は未確認 |

## 別機の検査

`crates/benitoite/tests/fixtures/constant-proof-steps/` の二つの入力は、[段末レビュー B](../../reviews/RV-K10-stage-claude-B.md) の単一ファイルと依存プロジェクトである。依存プロジェクトは入口の設定だけが 1 で、依存の定数は既定値を使用する。いずれも母集団の発見の対象ではない。版 21 を読む `surfaceCheck` と `surfaceCheckAll` をビルドした別機の取り出しで実行する。

| 手順 | 検査内容 | 見込み |
|---|---|---|
| 二つの反例の実入口 | `check` と `formal-check` で両側の受理を確認する | Lean の実行器がビルド済みで 5〜15 分の見込み。[段末調査](../../reviews/RV-K10-stage-small-limits-options.md#所要の根拠と検査の待ち時間) |
| 局所の書き出しと比較 | 既存の生成入力 32 件を版 21 で書き出し、表層の元の入口と一括入口を照合する | 未測定 |
| 未実施の検査と受け入れ | HTTP 6 件、方針の自己検査の一括実行、別機での比較を再固定の結果と照合する | 検査は未測定。受け入れの所要は不明 |

```sh
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
cargo build --locked -p benitoite --features formal-exchange --bin benitoite
CARGO_TARGET_DIR="$CARGO_TARGET_DIR/formal-exchange" \
  cargo build --locked -p benitoite --features formal-exchange --example answer_proof_queries
F=crates/benitoite/tests/fixtures/constant-proof-steps
for entry in "$F/single.bnt" "$F/dependency"; do
  "$CARGO_TARGET_DIR/debug/benitoite" check "$entry"
  "$CARGO_TARGET_DIR/debug/benitoite" formal-check "$entry" \
    --lean-bin "$PWD/formal/.lake/build/bin/surfaceCheck"
done

mkdir -p target
O="$(mktemp -d "$PWD/target/k10c-compare.XXXXXX")"
BENITOITE_DESUGAR_DIFF_DIR="$O/writer" \
  cargo test --locked -p benitoite --test desugar_export export_desugar_corpus_p1_sample \
    -- --exact --ignored --nocapture
python3 -B scripts/check/formal_plan.py _surface "$O/writer" "$O/compare" named-programs-
```

## 段末レビューの指摘 1 の修正

開始版は `f7e623debc97b3e785ad3b9ca51041912e1fed56`（`m014/k10-int`）。[段末レビュー](../../reviews/RV-K10-fix-rust.md) の指摘 1 に従い、Rust の応答器と Python の比較台本で、部分適用の引数列の残りを穴の後では子 0、固定引数の後では子 1 と数えるようにした。

ほかの子の番号は、Lean の `ConstantProofSteps.lean` と `CheckInfer.lean` を照合した。パイプの左辺は子 0 で、右辺の引数列は構成子・直接呼び出しなら子 1、間接呼び出しなら子 2 である。record 更新は元の値が子 0、更新する引数列が子 1 である。match の腕では、ガードなしの本体と残りが子 0・1、ガードありのガード・本体・残りが子 0・1・2 である。通常の引数列、ハンドラの節と block の文の列、リストの展開、補間、try のメッセージも照合し、追加の番号のずれは見つからなかった。

回帰試験は、穴と固定引数を経た定数について、使用側での照会には本体の上限、初期値の照会には宣言元の上限を要求する。Rust では応答器が `proved` を返すこと、Python では比較台本が照会の上限を受理することを、関数と構成子の両方で確かめる。初期値に本体の上限を与える負例も含む。修正前は両方の試験が、初期値の照会の `productionLimit` が期待値と違うため失敗した。[部分適用の入力](../../../../../crates/benitoite/tests/fixtures/constant-proof-steps/partial-application.bnt) は `tests/fixtures/` に置いた。発見対象の `testdata/` と manifest は変更していない。

情報 7 は、幅付き数の試験が corpus の版を比較台本の版表から取るようにした。修正前後で、試験が生成する corpus、組み込み表、標準宣言表の三文書が一致することを確認した。許可範囲外の固定 JSON と try の fixture 名は変更していない。

| 検査 | 結果 |
|---|---|
| `cargo test --locked -p benitoite --features formal-exchange --example answer_proof_queries` | 20 件成功。部分適用の回帰を含む |
| Python の `_test_generated_limit_exchange` と変更した Python 2 本の構文 | 成功 |
| 新しい fixture の `benitoite check` | 終了 0 |
| `scripts/check.sh --level work --base f7e623debc97b3e785ad3b9ca51041912e1fed56 --only fmt,lint_default,tests_related,source_rules,python_syntax --test desugar_export` | 終了 0。整形、clippy、書き出しの統合試験 117 件（既存の無視 4 件）、ソースの規約、Python 構文の検査が成功 |

Cargo はオフラインで、指定された一時ディレクトリの `target` を使った。統合試験の交換文書は、試験の既定どおりリポジトリの非追跡 `target/` に出力された。Lean の定義と証明、Git の履歴・索引は変更していない。Lean 実行器で新しい fixture を比較する検査と全比較は実行していない。
