# K10.02 共通の書き出し

基準 B_WORK は `3756acd4928b56c837fbdc48f1c929271a8fb203`、ブランチは `m014/k10.02`。着手時の作業木に追跡差分と未追跡ファイルはなかった。K10.02b の再開時には、このファイルに停止時の記録だけがあった。git の書き込み操作は行っていない。

## 変更と S03・S04 の対応

| ファイル | 変更と対応 |
|---|---|
| `src/typeck/{mod,decls}.rs` | 型検査が本体へ設定表を渡したかを非公開の `used_proof_limit_table: bool` に保存する。S03 の追記で認められた `pub fn used_proof_limit_table(&self) -> bool` から読める。S01 の値と出どころは変えない。 |
| `tests/desugar_export/exchange.rs` | S03 の `selected_surface_limit` は `CoreDef.binding` で属性と選択済みの値を引く。通常の関数と実装メソッドの束縛を区別する。S04 の表層本文の `effectiveProofSteps` と `header.proofSteps` だけを書き、期待コアと宣言だけの Header を変えない。 |
| `tests/desugar_export/{program,catalog}.rs` | `typed_input` とカタログ付きの書き出し `catalog::export` は設定表付きの出力だけを受け取る。CLI の `exchange_material` と全比較の書き出しの両方が通る。 `program::headers` は corpus を 20 とし、table と stdlib は 10 を保つ。 |
| `tests/desugar_export/named.rs` | 別の名前付きの書き出しも `program::CORPUS_VERSION` を使う。独立の手書き本体には継承を表す明示の `null` を置く。 |
| `tests/desugar_export.rs` | 本体ごとの値、設定表なしの拒否、版と固定表を照合する。既存の手書きの `named-types` は明示の `null` を書き、Lean の比較用の最小入力と照合する既存の試験は、Rust 側の数値も確かめる。 |
| `k10/{signatures,limits}.md` | S03 に取りまとめの判断と追加の欄・公開範囲・意味・読者を追記した。入口の目録から書き出しで実際に渡す型検査出力を参照した。 |

既存の Rust の署名、CLI の引数、言語の採否・診断・主位置と終了コード、通常報告の JSON は変えていない。実装メソッドの属性は、`units.md` の「メソッドの Header は null」という記述に対して、依頼と S03/S04 の後の指定を適用した。属性のあるメソッドの表層 Header だけに値を写し、属性のないメソッドは従来どおり `null` とする。

## 設定表を使ったことの確認

停止時は `TypeckOutput` が設定表を渡したかを保持せず、同じ型検査結果を見ただけでは区別できなかった。2026-11-28 に取りまとめが読み取り口を承認したため、S01 の値を変えずに再開した。

実ファイルのプロジェクトで、設定を保ったまま唯一の利用者本体の属性を切り替えて確かめた。 `package.bnt` は `limits / proof-steps "17000" / end limits` の三行であり、`main.bnt` は空の本体を持つ `function main() -> Unit` である。通常経路はディレクトリから `entry_spec` を作って `pipeline::check` を呼んだ。低水準経路は同じ `EntrySpec` と `RealFs` で `load_program`、`resolve`、`typecheck` を直接呼び、公開の欄から `CheckedProgram` を組み立てた。両経路とも `require_main: true` である。

| `main` の属性 | 通常経路の保存値 | 低水準経路の保存値 |
|---|---|---|
| なし | 17,000、`EntryPackage` | 100,000、`Default` |
| `@proofSteps(9000)` | 9,000、`Function`。リテラル位置は `FileId(0)` のバイト範囲 [12, 16) | 左と同じ値・出どころ・位置 |

各行で両経路とも誤りはなく、モジュール表、AST、`main` の束縛、属性表の当該項目、脱糖済みコアの Debug 表示が一致した。葉の問い合わせは両経路とも 0 件だった。設定ファイルの存在や数値だけから判定すると、属性付きの行では低水準経路を通すか、通常経路も拒否することになる。設定が適用されたかを報告や AST から計算し直しても、この二つの結果の由来は区別できない。

`program::typed_input` と `catalog::export` は、設定ファイルの有無に関係なく、実 corpus の材料に設定表を渡したことを要求する。局所の変換 `definitions` も、設定モジュールを読み込んだ入力で設定表がなければ拒否する。設定なしの既存の局所対照は版付きの実 corpus にはならない。明示属性は実効値を選ぶ証拠であり、設定表を渡したことの証拠ではない。

## 書き出しと独立照合の入口

| 入口または呼び出し元 | 設定表と実際に渡す型検査の出力 | 通常報告と独立の期待値 |
|---|---|---|
| `formal_check::execute` → `exchange_material` → `program::{typed_input,catalog_parts,headers}` | 元の指定から `entry_spec`、`check_reachable_with_details`、`check_stages_counted`。`typecheck_with` の出力を含む成功時の `CheckedProgram`。比較 CLI に証明上限の指定はない | 同じ実パスと入口形で `check --report=json` を採る。照合対象は交換に載る本体であり、報告の属性行の集合ではない |
| `export_desugar_corpus` → `check_golden_for_export` → `program::{typed_input,catalog_parts}` | `entry_spec`、`pipeline::check`、`typecheck_with`。型検査で拒否された行には成功時の `CheckedProgram` がない。 `fmt/header.bnt` は補助検査の `form` だけを `Project` にする | 通常の実パスで同じ条件を再現できる行では、対応する `check` 又は `test --check` の報告を採る。整形の補助入口や同じ条件の報告がない行は元資料を使う。 `fmt/header.bnt` の E0908 と後続 E0910 は本体なしの拒否行 |
| `named::{convert_v19_source,Export::push_allowing}` のソース由来の定義、効果の直接の `catalog::export`、`catalog::standard_opaque_application_keeps_type_arguments_in_corpus` | `check_path` 又は仮想ソースの `check_text` 等からの `CheckedProgram` が `named_program_parts*` を経る。効果の直接呼出しも型検査済みの `p` を渡す。 `export_extensible_package` は依存の起点となるディレクトリを指定する | 元指定に対して通常報告を採れる場合は採る。 `extensible-package` など `main` のない入力、仮想の単体名・根、合成した入力では元のソース・依存・設定・入口形から求める。 `main` を追加しない |
| `named::export_named_static_calls_smoke` など手書きの形、受理行から作る `ranged-rejected`・`ranged-method-rejected` | 前者は表のために検査した `p` があっても、独立に組み立てた本体はその `p.types` の本体ではない。後二者は正例の交換を変えた対照で、変更後を検査した `CheckedProgram` はない | 実入力の上限の根拠にしない。手書き材料に許す明示の `null` と、実入力を生成する経路の欠落は別に扱う。同じ `catalog::export` を使うこと自体は、本体の由来の証明にならない |
| `complete_stdlib` と `standard_body_program_parts` | 仮想のファイル集合による設定表付きの検査。通常の writer には宣言表、別の採取用入口には標準本体が渡る | 標準の値は固定カタログの値・倍率 1 と照合する。通常の Rust の検査で選んだ既定値を固定値に読み替えない |
| `at_entry::source_scope_inputs`、区間の `export_interval_identity`・`manifest::Export::push`・`vm::export_vm`、`pipeline::interval_inventory::observe` | At の直接検査は設定表なしで Scope 入力だけを取る。区間の低水準再検査も設定表なしであり、別の `pipeline` 検査の `CheckedProgram` を `definitions_recorded(..., true)` が使う。 `interval_inventory::observe` の観測は `Some(&limits)` | 独立の区間・Scope 入力であり、低水準の観測結果を corpus の実効値に使わない |
| `desugar_export/lib.rs` の `die` の局所対照 | 既存の試験用の構文入口と、設定表を渡さない型検査から作った `CheckedProgram`。共有変換を呼ぶが、実 corpus の出力ではない | 比較に使う利用者本体の台帳に入れない |

通常報告の `proofSteps.limit` と `packages[]` からは入口と依存の継承値を得られる。 `functions[]` は明示属性のある本体だけであり、宣言名の位置と依存の別名で照合する。`testCheckReport` では対象ごとの同じ欄を読む。本体の全件と所有先は元ソース・入力の入口形・依存設定から別に確定する。通常報告が取れない入力の期待値は、同じ元資料に上限の優先順を適用して得る。 `proofSteps:null` や元資料で所有先を確定できない行は既定値の証拠にしない。

## 作成時の関門と省略の確認

| 試験 | 観測する契約と捕まえる退行 | 既存試験で届かない理由 |
|---|---|---|
| `exported_selected_proof_steps_by_body` | 入口の継承 17,000、依存の継承 23,000、同名の関数とメソッド、明示 9,000 と 9,100 を所属と名前で照合する。表層の値、宣言とコアの Header、上位辞書の単位 2 件とアクセサ 1 件、三文書の版を別々に確かめる。本体を省く、出どころを混ぜる、明示値をコアへ移す、既定値で補う退行を捕まえる。 | 型検査とコア束縛の既存試験は JSON の欄や、利用者本体と上位辞書の単位の区別まで検査しない。 |
| `exported_selected_proof_steps_by_body_rejects_config_free_typecheck` | 設定を読み込んだプロジェクトを低水準入口で検査した出力を、明示属性により 9,000 が保存されていても拒否する。 `typed_input` と設定付きの定義の変換で同じ理由を確認する。 | 低水準入口の既存試験は型検査の値と出どころを確認するが、設定表なしの出力で書き出しを試みない。 |
| 既存の独立入力と最小 Lean 入力への照合 | 手で組み立てた独立入力には継承を明記する。一方、型検査済みで設定・属性のない `clamp` の書き出しは、従来の照合に加えて既定の 100,000 を要求する。 | 独立入力と Rust が型検査した入力は同じ欄があっても意味が異なる。比較の対象だった型・本体・証明書は省いていない。 |

変更前の writer では新規 2 件とも失敗した。正例は `effectiveProofSteps` の欠落、負例は低水準の出力が書き出せたことによる失敗だった。試験は実ソース、通常のパイプライン、既存の低水準入口と共有の書き出しを使う。テスト専用の公開 API・フラグ・差し込み口はない。承認された読取りは CLI と統合テストの両方が使う本番の書き出しに必要である。

- 利用者の `inScope` の関数と実装メソッドで、束縛・上限が欠けた場合、上限が 0 の場合、明示属性と値または出どころが一致しない場合は `Err` を返す。 `definition` のエラーは `?` で伝え、部分的な交換を返さない。実装のコア・型クラス宣言・実装宣言のメソッド件数を `zip` の前に照合し、短い列に合わせて本体を落とさない。
- 生成アクセサは `scope.accessor`、生成判定関数は `testers`、外部宣言は既存の整合検査を通した `externals` に残る。 `outOfScope` は理由とともに残る。それぞれは利用者の表層本体ではない。上位辞書の単位には版 20 の必須欄を `null` として置く。標準の採取資料には欄を追加せず、既存の固定カタログの由来・固定値・倍率 1 を保つ。
- `effective` の `None` は、`DefOrigin` が利用者でないことを先に確定した標準の採取だけに用いる。利用者本体の `selected_body_proof_steps` の `None` には用いない。独立の手書き入力の `null` は作成する箇所に明記し、汎用の JSON 書き出しが値を補う規則は追加していない。
- 変更行に値やエラーを捨てる `unwrap_or`、`=> true`、`continue`、`filter_map` はない。試験の `unwrap_or_else` は未知の所属・名前を panic で失敗させる。既存のスコープ分類、脱糖および診断の分岐は保った。

## 版の切替と申し送り

| 変更した版の指定 | 変更 |
|---|---|
| `tests/desugar_export/program.rs::CORPUS_VERSION` | corpus 20 の定数。旧 19 の直書きを `program::headers` と `named::write_v19` の二箇所で置換 |
| `tests/desugar_export.rs::exports_external_declarations_and_calls` | corpus 20 の独立した期待。table、stdlib、網羅性、独立区間、steps の版に差はない |

K10.03 は応答器の `proof_queries.rs::Bundle::read` と対照、`scripts/check/formal_plan.py::_DOCUMENT_VERSIONS`・自己検査・`test_policy.py`、`check_named.py`・`check_at.py`・`interval/prepare-range.py` の corpus 読者と、[群 A の版の目録](../k10-l.01/results.md#読み手の入口)に従う固定入力を切り替える。 `routing-manifest.json` 等の版の固定資料も読者との関係を確認する。生成した実 corpus の利用者本体に `null` があれば、生成直後の入力検査と束の照合でも拒否し、手書きの継承と上位辞書の単位は区別する。交換から独立した上限と所有者の全数照合、応答器の倍率、Lean を含めた実 CLI の成功は、この局所検査に含めない。

## 局所の検査

全て `CARGO_TARGET_DIR=<tmp>/target`、`CARGO_INCREMENTAL=0`。正式な最大常駐量は採取対象外のため未取得。

| コマンドまたは対象 | 終了・外側時間 | 結果 |
|---|---|---|
| `cargo test --offline -p benitoite --lib selected_body_proof_steps`（停止の調査） | 0、42.288 秒 | 基準の 3 件が成功。 |
| `cargo build --offline -p benitoite --lib --message-format=json`（停止の調査） | 0、38.782 秒 | 比較試行にリンクする現行ソースの rlib を取得。 |
| `rustc --edition 2024 -L dependency=<tmp>/target/debug/deps --extern benitoite=<rlib> <tmp>/k10.02-probe/probe.rs -o <tmp>/k10.02-probe/probe`、次いで `<tmp>/k10.02-probe/probe <tmp>/k10.02-probe/project` | ともに 0、順に 0.707 秒、0.955 秒 | 設定による継承値の差と、属性がある場合の一致を確認。 |
| `cargo test --offline -p benitoite --test desugar_export exported_selected_proof_steps_by_body`（書き出しの変更前） | 101、27.492 秒 | 2 件とも意図した理由で失敗。 |
| 同じフィルタ（実装直後） | 101、26.732 秒 | 低水準の拒否は成功。正例の試験が出力の修飾名を単純名として扱ったため失敗し、所属と末尾の名前で照合するよう修正。 |
| 同じフィルタ（最終差分） | 0、6.026 秒 | 新規 2 件が成功。 |
| `cargo test --offline -p benitoite --test desugar_export export_alias_range_` | 0、1.887 秒 | 原子順・単一原子・エフェクト集合・型引数の 4 件と、範囲群・レビューの対照 2 件が成功。 |
| `cargo test --offline -p benitoite --test desugar_export` | 0、45.686 秒 | 110 件成功、既存の ignore 4 件。別名のコールバックの拒否、`export_extensible_package`、`export_fmt_header_preserves_rejection` も成功。 |
| `cargo test --offline -p benitoite --lib selected_body_proof_steps` | 0、41.211 秒 | 3 件成功。 |
| `cargo test --offline -p benitoite --lib exchange_tests::` | 0、2.304 秒 | 15 件成功、既存の ignore 1 件。標準の採取、信頼の区分とカタログの対照を含む。 |
| `cargo build --offline -p benitoite --all-targets` | 0、24.826 秒 | 全ターゲットのビルドが成功。 |
| `cargo clippy --offline -p benitoite --all-targets -- -D warnings` | 0、19.184 秒 | 全ターゲットで警告なし。 |
| `cargo fmt --all -- --check` | 0、4.437 秒 | 整形に差なし。 |
| `cargo check --offline -p benitoite --features formal-exchange --bin benitoite` | 0、15.333 秒 | 有効化した CLI 側の共有コードのコンパイルを確認。CLI の起動は含まない。 |
| `python3 <tmp>/k10.02-audit.py <tmp>/k10.02-export-output 42319` | 0、0.230 秒 | 版 20 の 124 文書・180 入力を確認。実効値が正整数の本体 605 件、利用者本体の `null` 0 件、上位辞書の単位の `null` 28 件、手書きの `null` 4 件、アクセサ 44 件。 |

局所の corpus 124 文書を相対パスの昇順で連結すると 6,683,071 bytes、SHA-256 は `b9929619fce40d552b694019788d9c32ef46af737e219dd19d646d41761a12cd`。既存の統合試験が作業木内に指定する出力は検査後に `<tmp>` へ移した。この再読は欄と値の表現の検査であり、所有者や値を元資料から照合する S10 の代わりにはならない。

通信を要する試験は実行した範囲になかった。既定 lib 全件と作業末の work は依頼のとおり取りまとめが別機で行う。独立レビュー、実 CLI と Lean の全比較、受け入れは未実施である。

<details>
<summary>比較試行の入力とコード</summary>

`<tmp>/k10.02-probe/project/package.bnt` の内容は次のとおり。実行時に同じディレクトリに `main.bnt` を書く。

```bnt
limits
  proof-steps "17000"
end limits
```

`<tmp>/k10.02-probe/probe.rs` は次のとおり。rlib は Cargo の出力の `compiler-artifact` から対象名 `benitoite` の `.rlib` を選ぶ。

```rust
use benitoite::{
    base::IdGen,
    ir::core_ir::DefOrigin,
    modules::{RealFs, load_program},
    pipeline::{self, CheckOptions, CheckedProgram},
    prelude::STDLIB,
    resolve::resolve,
    typeck::typecheck,
};
use std::{env, fs, path::PathBuf};

fn main() {
    let dir = PathBuf::from(env::args_os().nth(1).unwrap());
    for (case, attribute) in [("inherited", ""), ("explicit", "@proofSteps(9000)\n")] {
        fs::write(
            dir.join("main.bnt"),
            format!("{attribute}function main() -> Unit\nend function\n"),
        )
        .unwrap();
        let entry = pipeline::entry_spec(&dir).unwrap();
        let with = pipeline::check(
            &entry,
            &RealFs,
            CheckOptions { require_main: true, deny_warnings: false },
        );
        assert_eq!(with.error_count(), 0, "{:?}", with.diagnostics);
        let with = with.program.unwrap();
        let binding = with.types.main.as_ref().unwrap().binding;
        let mut ids = IdGen::new();
        let low = load_program(&entry, STDLIB, &RealFs, &mut ids);
        assert!(low.diagnostics.iter().all(|d| !d.is_error()));
        assert_eq!(low.modules, with.modules);
        assert_eq!(low.asts, with.asts);
        let resolved = resolve(&low.modules, &low.asts, &low.sources, &mut ids);
        assert!(resolved.diagnostics.iter().all(|d| !d.is_error()));
        let (types, diagnostics) = typecheck(&low.modules, &low.asts, &low.sources, &resolved, true);
        assert!(diagnostics.iter().all(|d| !d.is_error()));
        assert_eq!(types.main.as_ref().unwrap().binding, binding);
        let low = CheckedProgram {
            modules: low.modules, asts: low.asts, comments: low.comments, resolved, types,
        };
        let wc = pipeline::desugar_checked(&with).unwrap();
        let lc = pipeline::desugar_checked(&low).unwrap();
        assert_eq!(format!("{wc:?}"), format!("{lc:?}"));
        assert_eq!(wc.defs.iter().filter(|d| d.origin == DefOrigin::User).count(), 1);
        assert_eq!(with.types.proof_steps.get(binding), low.types.proof_steps.get(binding));
        assert!(with.types.refine_leaves.is_empty() && low.types.refine_leaves.is_empty());
        let with_limit = with.types.selected_body_proof_steps(binding).unwrap();
        let low_limit = low.types.selected_body_proof_steps(binding).unwrap();
        assert_eq!(with_limit == low_limit, case == "explicit");
        println!("{case} with={with_limit:?} low={low_limit:?}");
    }
}
```

</details>

<details>
<summary>局所で生成した corpus の再読のコード</summary>

```python
from collections import Counter
from pathlib import Path
import hashlib
import json
import sys

counts = Counter()
handwritten = {"named-types", "named-static-calls"}
root = Path(sys.argv[1])
process = sys.argv[2]
sha = hashlib.sha256()
size = 0
for path in sorted(root.glob(f"*/export-{process}/**/*corpus.json")):
    raw = path.read_bytes()
    doc = json.loads(raw)
    assert doc.get("version") != 19, path
    if doc.get("version") != 20:
        continue
    sha.update(raw)
    size += len(raw)
    counts["documents"] += 1
    for row in doc["inputs"]:
        counts["inputs"] += 1
        for definition in row["definitions"]:
            scope = definition["scope"]
            if "inScope" not in scope:
                assert set(scope) in ({"accessor"}, {"outOfScope"}), (path, definition)
                assert "effectiveProofSteps" not in next(iter(scope.values())), (path, definition)
                counts[next(iter(scope))] += 1
                continue
            in_scope = scope["inScope"]
            surface = in_scope["surface"]
            effective = surface["effectiveProofSteps"]
            attribute = surface["header"]["proofSteps"]
            assert in_scope["core"]["header"]["proofSteps"] is None, (path, definition)
            assert "effectiveProofSteps" not in in_scope["core"], (path, definition)
            if surface["implementation"] is not None and surface["method"] is None:
                assert effective is None and attribute is None, (path, definition)
                counts["supers"] += 1
            elif row["name"] in handwritten:
                assert effective is None and attribute is None, (path, definition)
                counts["handwritten"] += 1
            else:
                assert type(effective) is int and 0 < effective < 2**64, (path, definition)
                assert attribute is None or attribute == effective, (path, definition)
                counts["numeric"] += 1
assert counts["documents"] and counts["numeric"] and counts["handwritten"] and counts["supers"]
print(dict(sorted(counts.items())))
print(f"{size} bytes; SHA-256 {sha.hexdigest()}")
```

</details>
