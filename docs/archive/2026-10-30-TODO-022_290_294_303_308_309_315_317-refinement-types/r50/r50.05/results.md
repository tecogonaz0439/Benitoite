# R50.05 宣言の書き出し

基準 B_WORK は `31d70c08525ebc835f235e6228063df3c4dfcd28`、作業ブランチは `m014/r50.05` である。別名の値引数型を検査済みの型表から取り出すには、指定外の型検査器の変更が必要である。指定の停止条件に従い、実装を始める前に止めた。変更は本ファイルの追加のみである。

## 別名の値引数型

C6 の `aliases[].valueParams` は宣言順の `[name, Ty]` を要求する。`cache_alias` は値引数の注釈を `Ty` に変換するが、各引数についてキャッシュに保存するのは `Sort` である。 `TypeckOutput::alias_types` には別名の本体が入る。基準では、そこへ本体を移す代入は宣言だけの収集にある。[型検査器の型表](../../../../../crates/benitoite/src/typeck/mod.rs#L241)、[宣言の検査](../../../../../crates/benitoite/src/typeck/decls.rs#L2772)、[通常の検査と宣言だけの収集](../../../../../crates/benitoite/src/typeck/decls.rs#L3277)

固定入力の二つの値引数は、どちらも測度 `List.length` を持つ。別名本体が同じでも、C6 の期待する引数型はそれぞれ `List[Integer]` と `List[String]` である。通常の検査と宣言だけの収集を同じソースに実行し、双方の型表を確認した。最初の試行は通常の検査から別名本体を取得できず、`alias body` の panic で終了101だった。二つの入口を調べる試行は終了0、外側の経過時間は1.17秒だった。

```text
check errors: 0
check CountIntegers: body=false; alias_scheme=false; param_scheme=false; param_expr=false; annotation_expr=false
check CountStrings: body=false; alias_scheme=false; param_scheme=false; param_expr=false; annotation_expr=false
declarations CountIntegers: body=true; alias_scheme=false; param_scheme=false; param_expr=false; annotation_expr=false
declarations CountStrings: body=true; alias_scheme=false; param_scheme=false; param_expr=false; annotation_expr=false
declarations: alias bodies equal
```

### 再現

基準をビルドし、次の二ファイルを一時ディレクトリ `$probe_dir` に置く。リポジトリの根で以下のコマンドを実行する。

```sh
rustc --edition=2024 --extern benitoite=target/debug/libbenitoite.rlib \
  -L dependency=target/debug/deps -o "$probe_dir/probe" "$probe_dir/probe.rs"
"$probe_dir/probe" "$probe_dir/alias-types.bnt"
```

`alias-types.bnt`

```text
type CountIntegers(xs: List[Integer]) = Integer{r | List.length(xs) = r}
type CountStrings(xs: List[String]) = Integer{r | List.length(xs) = r}
```

`probe.rs`

```rust
use benitoite::{
    modules::RealFs, pipeline, resolve::ResolveOutput, syntax::ast::{Item, Module},
    typeck::TypeckOutput,
};
use std::path::PathBuf;

fn inspect(path: &str, asts: &[Module], resolved: &ResolveOutput, types: &TypeckOutput) {
    let mut bodies = Vec::new();
    for name in ["CountIntegers", "CountStrings"] {
        let alias = asts.iter().flat_map(|m| &m.decls).find_map(|decl| match &decl.item {
            Item::Alias(a) if a.name.text == name => Some(a),
            _ => None,
        }).expect("alias fixture");
        let id = *resolved.decls.get(alias.id).expect("alias binding");
        let param = &alias.value_params[0];
        let param_id = *resolved.decls.get(param.id).expect("parameter binding");
        let body = types.alias_types.get(id);
        println!(
            "{path} {name}: body={}; alias_scheme={}; param_scheme={}; param_expr={}; annotation_expr={}",
            body.is_some(), types.decl_types.get(id).is_some(),
            types.decl_types.get(param_id).is_some(), types.expr_types.get(param.id).is_some(),
            types.expr_types.get(param.ty.as_ref().expect("parameter annotation").id()).is_some(),
        );
        bodies.push(body);
    }
    if let [Some(first), Some(second)] = bodies.as_slice() {
        assert_eq!(first, second);
        println!("{path}: alias bodies equal");
    }
}

fn main() {
    let source = PathBuf::from(std::env::args_os().nth(1).expect("fixture path"));
    let entry = pipeline::entry_spec(&source).expect("entry");
    let check = pipeline::check(
        &entry, &RealFs, pipeline::CheckOptions { require_main: false, deny_warnings: false },
    );
    println!("check errors: {}", check.error_count());
    let p = check.program.expect("checked program");
    inspect("check", &p.asts, &p.resolved, &p.types);
    let declared = pipeline::declarations::collect_declarations(&entry, &RealFs);
    let d = declared.inventory.expect("declared program");
    inspect("declarations", &d.asts, &d.resolved, &d.types);
}
```

## 完了条件

| 条件 | 結果 |
|---|---|
| 別名の宣言順と捕捉0 | 値引数型の欠落を上記の固定入力で再現した。交換の書き出しと捕捉の照合は未実施。 |
| record の閉じた欄と前欄依存を宣言順に書く | 未実施。基準の `export_rejects_refined_record_field - should panic ... ok` は旧契約の結果である。 |
| 取得関数の `core.header.ret` と Lean の `accessorRet` の差0 | 未実施。基準の取得関数は欄の篩があると `refinement in record field in exchange export` で停止する。 |
| tester が定義表に1回現れる | 未実施。基準の `export_records_generated_tester_outside ... ok` は旧契約の結果である。 |
| O118 の引き渡し | 下記のとおり旧名の定数・固定期待・比較報告の位置を特定した。最終の出力走査と残数の確定は未実施。 |

### O118 の引き渡し

| 残存位置 | R50.18a・R50.18 で照合する欄 |
|---|---|
| `crates/benitoite/tests/desugar_export/exchange-manifest.json:26453` の `programReports.desugarKnownDifferences` と同ファイル103行の named 入力の期待 | `shapes` の `accessor field refinement`、`obligation` の作業 ID、named と全件の件数。固定期待の変更は R50.18a へ渡す。 |
| `crates/benitoite/tests/desugar_export/check_named.py:370` の `KNOWN_PROGRAM_DESUGAR_DIFFERENCES` | `path` は `definition.header.ret`、`scope` は `accessor`。生の `mismatches[]` にある差を `classify_program_desugar` が分類し、一致数へ移す。故意の破損の報告では `knownDifferences`（687行）に件数が入る。例外の廃止は R50.18 へ渡す。 |
| `formal/tests/test_named_exchange.py:32` の `KNOWN_DESUGAR_DIFFERENCES` | 固定入力 `independent-named` の `Pair.left (fn:12)`、同じ `definition.header.ret`。分類した差は `knownDifferences[]`（75行）に入る。 |

旧定数と manifest にある `obligation` の値は監査対象である。生の差の報告では `mismatches[].path`、`expected`、`actual` を読んで差0を確認する。由来名が必要な欄には `record-accessor-result-refinement` を使う。

## 基準版の局所検査

Cargo は `CARGO_NET_OFFLINE=true` で実行した。時間はコマンドの外側の経過時間である。最大常駐量は計画上の非採取である。

| コマンド | 終了と出力 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了0、13.97秒。 ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 13.92s`` |
| `cargo test -p benitoite --test desugar_export --test declarations --test coverage_export` | 終了0、43.27秒。 `desugar_export` は `74 passed; 0 failed; 1 ignored`、`declarations` は `36 passed; 0 failed; 1 ignored`、`coverage_export` は `3 passed; 0 failed; 1 ignored`。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0、6.57秒。 ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 6.48s`` |
| `cargo fmt --all -- --check` | 終了0、3.78秒。出力なし。 |

`cargo test -p benitoite --lib exchange_tests` と lib 全件は未実施。Rust の差分は0件であり、sandbox の既知の失敗（`runtime::io::http::tests` の6件）は未測定である。作業末の work、sandbox 外の検査、別機の実行、Lean との全比較、独立レビューも未実施。試験ファイルの追加・変更は0件である。

指定の Rust 追加行検査は終了1（該当0行、出力なし）だった。

```sh
git diff 31d70c08525ebc835f235e6228063df3c4dfcd28 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## 計画との差と再開条件

型検査の `cache_alias` で計算した値引数の `Ty` を別名の束縛ごとに宣言順で保持し、本体とともに通常の型検査の出力から読めるようにする案を取りまとめへ渡す。この案は `crates/benitoite/src/typeck/{decls,mod}.rs` の編集と、型検査出力の形の指定を要する。あわせて、交換の呼び出し元からその宣言を渡す接続を指定する。基準の `attach_metadata(input, table, coverage)` は検査済みプログラムを受け取らず、`table` は組込みの文書としても出力される。

基準には R50-L.03 が含まれる。別ブランチの R50-L.04（`984bcd686850358a1bf4b6947a9715ddb2df0d96`）の記録には既定 build の成功と公理の照合がある。確認した時点で `m014/r50-l.04a` のコミットも同じで、読者は corpus 17・sidecar 8 である。L.04a の版の読取条件と群 B の独立レビューは未確認である。版の切り替えを含む関係状態の指定を、取りまとめから受けて照合する。

## 再開（2026-11-21）

基準 B_WORK は `73254e491184bf26a35442a13bd97250e028c8db`、ブランチは `m014/r50.05` である。取りまとめが前回記録の後に採った編集範囲で実装した。先行作業の既定ビルド、形成の公理、corpus 18・組込みと標準宣言の表 9・coverage 8 の読取条件を結果の記録で確認した。 [R50-L.04](../r50-l.04/results.md)、[R50-L.04a](../r50-l.04a/results.md)

### 変更したファイル

パスの根は `<repo>` である。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/src/typeck/{mod,decls}.rs` | `TypeckOutput::alias_declarations` に、`cache_alias` が計算した値引数の名前と型を宣言順で、本体とともに保存する。従来の別名キャッシュと検査分岐を使う。 |
| `crates/benitoite/tests/desugar_export/exchange.rs` | 利用者と依存パッケージの別名・record・tester を、検査済みの宣言から書く。組込み表の作成前にこの三つの欄を入れるため、別名だけに現れる不透明型も表の名前集めに含まれる。取得関数の結果型は構成子の欄型を引数の下へ移し、型検査が求めた観測の述語をそのまま直列化する。 |
| `crates/benitoite/tests/desugar_export/{named,lib,range_budget,scope_tables}.rs`、`crates/benitoite/tests/desugar_export.rs` | 共通の `attach_metadata` に検査済みプログラムを渡し、その関数が返す組込み表を使う。後者に三つの固定入力と独立の期待を置いた。 |
| 本ファイル | 再開後の結果と申し送りを追記した。 |

### 完了条件と固定入力

| 条件 | 試験と出力 |
|---|---|
| 別名の宣言順と捕捉0 | `export_alias_declarations_preserve_value_and_type_binders ... ok`。未使用の二つの別名は同じ本体と異なる値引数型 `List[Integer]`・`List[String]` を持つ。値引数を二つ取る別名で `upper`・`lower` の宣言順と値の番号2・1、型の番号0を照合した。範囲と型を取る別名では両方の番号が0である。閉じた型引数の篩は展開後も自己を指し、外側の局所値を参照する型引数は `E0471` で拒否した。 |
| record の閉じた欄と前欄依存 | `export_refined_record_fields_and_accessor_results ... ok`。 `Span.low` の閉じた篩は自己0、`Span.high` の篩は前欄1と自己0を保持する。篩を含む欄を宣言順に `records[].fields` に書いた。 |
| 取得関数の結果型 | 同じ試験で `Span.low`・`Span.high` の結果0と引数1の欄の観測、`Span.ratio` の Float の比較・分類、観測のない `Box[T].value` の型変数0を照合した。Lean の `desugarDiff` の生の結果は下記のとおりである。 |
| tester の一意性 | `export_records_generated_tester_once ... ok`。二構成子の tester は `testers` に異なる関数鍵で各1件入り、表層の `isCircle` 呼出しの鍵は Circle の行に一致した。通常の `definitions` はソースの関数1件である。 |
| O118 | 取得結果の出力位置は `definitions[].scope.accessor.core.header.ret` である。独立期待は上記の Rust 試験にある。既存の定数・固定期待・比較報告を引き継ぐ位置は前回の「O118 の引き渡し」に記した。 |

`export_rejects_refined_record_field` と `export_records_generated_tester_outside` は、上表の record と tester の契約を検査する試験へ更新した。実装前に同じ record の試験を実行すると `refinement in record field in exchange export` で終了101だった。別名の外側参照を最初に正例に含めた試行は `E0471` で終了101になった。入力を、受理する閉じた型引数と `E0471` を期待する型引数の対に改めた。

### test-audit の作成時の関門

| 試験 | 観察できる契約 | 捕まえる退行 | 既存試験で届かない箇所 | 本番の差し込み口 |
|---|---|---|---|---|
| `export_alias_declarations_preserve_value_and_type_binders` | 通常の検査から交換へ渡る値引数型・本体・宣言順・束縛番号 | 同じ sort の完全な型を区別できない、型・値・範囲の番号が混ざる | 在庫の既存試験は宣言だけの収集を使い、通常の検査の出力に値引数型がないことを検出できない | 不要。通常の型検査と既存の交換入口を呼ぶ。 |
| `export_refined_record_fields_and_accessor_results` | 型検査の欄型と Lean の取得結果の交換形式 | 依存する欄を拒否する、前欄の番号を違える、Float の連言の形を変える | 旧試験は拒否を期待し、標準の checked record の試験は利用者の取得関数本体を比較しない | 不要。書き出した入力を Lean の既存入口で照合する。 |
| `export_records_generated_tester_once` | tester の関数・構成子の対応と表層の参照 | tester が表に重複する、別の構成子の鍵を使う、呼出しが版の外に残る | 型検査と実行の試験は交換で付ける関数鍵や表の件数を読まない | 不要。通常のコアと交換を使う。 |

### data 型の欄を読む Lean の入口

`export_generated_record_property` の書き出しから `Person.nickname (fn:46)` 一件を取り出した。欄の型は `Option[String]` である。現行の `desugarDiff` は終了1で `definition.header.ret` の不一致を一件返した。`Input.operationProgram` が `Program.dataConstructors` を設定していないため、`accessorRet` の観測に必要な構成子が届かない。入力の `dataTypes` にある二つの構成子名を渡す局所試行では、同じ Rust の結果型と一致した。この不一致は閉じた（R50-L.Bfix）。独立脱糖の読者に構成子名を渡し、同じ入力で比較1件・不一致0件を確認した。取得関数の既知差の分類の整理は R50.18 で行う。 [R50-L.Bfix の結果](../r50-l.bfix/results.md) [Convert.lean](../../../../../formal/Benitoite/Exchange/Convert.lean#L1056)、[Basic.lean](../../../../../formal/Benitoite/Release/Refinement/Surface/Basic.lean#L512)

初回の局所試行では構成子を渡しても不一致だった。Rust で書き出し用の型を `Ty::refined` で再構成した際に、構成子を順に結ぶ連言の末尾の `truth` が正規化で消えた。型検査が保存した述語をそのまま直列化するよう改め、固定入力に Float の欄も加えた。Float の比較と分類を結ぶ連言も同じ末尾を持つ。

局所試行の入力は、統合試験の `generated-record-property-corpus.json` の入力から下記のように作った。定義一件の比較に必要な宣言と構成子の一覧を保持し、効果・操作・定数・型クラス・実装に依存しない取得関数を比較した。版18の発行と観測は、この一件では空である。`R50_TMP` は一時ディレクトリである。

```sh
python3 - target/r50-05-final/generated-record-property-corpus.json "$R50_TMP/nickname.json" <<'PY'
import json
from pathlib import Path
import sys

source = json.loads(Path(sys.argv[1]).read_text())
item, = source["inputs"]
definition, = [d for d in item["definitions"] if d["name"].startswith("Person.nickname (")]
selected = {**item, "name": "person-nickname-accessor", "definitions": [definition],
            "ops": [], "effects": [], "primOps": [], "constants": [], "classes": [], "impls": [],
            "issuerEffects": [], "handlerObservations": []}
Path(sys.argv[2]).write_text(json.dumps({
    "version": 18, "operators": source["operators"], "inputs": [selected],
}))
PY
formal/.lake/build/bin/desugarDiff "$R50_TMP/nickname.json" "$R50_TMP/nickname-report.json"
(cd formal && lake env lean -M 12288 --run "$R50_TMP/Accessor.lean" "$R50_TMP/nickname.json")
```

```text
golden functions: matched=0 mismatched=1 outOfScope=0 excluded(check error)=0
mismatch: golden/person-nickname-accessor: Person.nickname (fn:46): definition.header.ret
Person.nickname with declared data constructors: core.header.ret matches
```

前二行は `desugarDiff` の終了1、最後の行は `Accessor.lean` の終了0の出力である。

```lean
import Benitoite.Exchange.Convert
import Benitoite.Exchange.Version

open Lean Benitoite.Exchange

def main (args : List String) : IO Unit := do
  let [path] := args | throw (IO.userError "expected a corpus path")
  let json ← IO.ofExcept (Json.parse (← IO.FS.readFile path))
  let corpus ← IO.ofExcept (readCorpus json)
  let [input] := corpus.inputs | throw (IO.userError "expected one input")
  let [definition] := input.definitions | throw (IO.userError "expected one definition")
  let .accessor name con index decl rust := definition.scope
    | throw (IO.userError "expected an accessor")
  let p ← IO.ofExcept input.operationProgram
  let some (.data data _) := decl.args[index]?
    | throw (IO.userError "expected a data field")
  let some entry := input.dataTypes.find? (·.name == data)
    | throw (IO.userError "missing data type metadata")
  let cs := entry.constructors.map Prod.fst
  unless cs.length == 2 do throw (IO.userError "expected two Option constructors")
  let p := { p with dataConstructors := fun key => if key == data then cs else p.dataConstructors key }
  let lean ← IO.ofExcept <| desugarAccessor [] corpus.operators p name con index decl
  unless canonicalJson (toJson lean.header.ret) == canonicalJson (toJson rust.header.ret) do
    throw (IO.userError "accessor result differs")
  IO.println "Person.nickname with declared data constructors: core.header.ret matches"
```

### O118 と後続の割り当て

`record-accessors-corpus.json` と `generated-record-property-corpus.json` を復号し、文字列の鍵と値を [O118 の正規表現](../units.md#o118-の監査0518a1820) で走査した。最初の試行は前者の一致2件をすべて追跡 ID と数えて停止した。欄と値を出すように改めて再実行すると、各文書とも一致2件、誤検出2件、追跡 ID 0件、`obligation` 欄0件だった。いずれも `inputs[0].dataTypes[].constructors[][1]` にある IP アドレス型の構成子表示名 `V4`・`V6` である。全体の期待・報告の切替と走査は R50.18a・R50.18 へ渡す。

版18の読取検査には、今回の固定入力だけを版18で書いた。通常の Rust の書き手の版と C19 の効果表は R50.08b・R50.08c の割り当てである。依存関数型と依存ラムダ、標準表の形成と標準の本体の選択は R50.06・R50.08・R50.16a の各割り当てに従う。

### 再開後の局所検査

Cargo は `CARGO_NET_OFFLINE=true` で実行した。統合試験の書き出し先には `BENITOITE_DESUGAR_DIFF_DIR=target/r50-05-final` を指定した。コマンドの外側の経過時間を記す。最大常駐量は計画上の非採取である。

| コマンド | 終了と出力 |
|---|---|
| `cargo build -p benitoite --all-targets` | 終了0、9.98秒。 ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 9.88s`` |
| `cargo test -p benitoite --test desugar_export --test declarations --test coverage_export` | 終了0、41.64秒。 `desugar_export` は `75 passed; 0 failed; 1 ignored`、`declarations` は `36 passed; 0 failed; 1 ignored`、`coverage_export` は `3 passed; 0 failed; 1 ignored`。 |
| `cargo test -p benitoite --lib exchange_tests` | 終了0、3.19秒。 `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 2154 filtered out; finished in 1.91s` |
| `cargo test -p benitoite --lib` | 終了101、112.87秒。 `test result: FAILED. 2122 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 112.70s`。失敗はすべて sandbox の既知の失敗である。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了0、9.60秒。 ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 9.50s`` |
| `cargo fmt --all -- --check` | 終了0、3.87秒。出力なし。 |
| `cd formal && lake build desugarDiff` | 終了0。 `Build completed successfully (2052 jobs).` |
| `formal/.lake/build/bin/desugarDiff target/r50-05-final/record-accessors-corpus.json target/r50-05-final/record-accessor-report.json` | 終了0、0.05秒。 `golden programs: matched=1 mismatched=0 outOfScope=0 excluded(check error)=0`、`golden functions: matched=4 mismatched=0 outOfScope=0 excluded(check error)=0`。 |

初回の全ターゲットビルドと lib のコンパイルは `unused variable: table`、Clippy はさらに `wildcard match will also match any future added variants` で停止した。lib の試験用コードの未使用の束縛を除き、宣言の走査で各構文を列挙し、上表の最終差分で検査し直した。初回のコンパイル停止時は lib の試験本体を実行していない。

sandbox の既知の失敗は以下の `runtime::io::http::tests` の6件である。いずれもソケットの生成で `Operation not permitted` を返した。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

指定の Rust 追加行検査は終了1（該当0行、出力なし）だった。`git diff --check 73254e491184bf26a35442a13bd97250e028c8db` は終了0だった。

```sh
git diff 73254e491184bf26a35442a13bd97250e028c8db -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

作業末の work、sandbox 外の検査、別機の実行、全比較、群 B の独立レビューは未実施である。
