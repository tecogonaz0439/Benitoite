# R50.08 の結果

基準 B_WORK は `b2b097689210d100ab019706c4d681645b3f9671`、作業ブランチは `m014/r50.08` である。

## 変更ファイル

| ファイル | 変更 |
|---|---|
| [builtins.rs](../../../../../crates/benitoite/tests/desugar_export/builtins.rs) | 元の検査済みプログラムの型 ID で変性と制約を取得し、交換先の型 ID で宣言を書く。構成子のタグと欄名を検査し、未登録の組込み参照を名前付きで拒否する |
| [exchange.rs](../../../../../crates/benitoite/tests/desugar_export/exchange.rs) | 変性・制約・公開境界を補完する処理を除き、必須欄の欠けを拒否する。参照する関数宣言の重複と欠落を名前付きで報告する |
| [named.rs](../../../../../crates/benitoite/tests/desugar_export/named.rs) | 既存の標準署名の試験に、変性の三種、必須欄の欠け、HTTP 応答の欄と丸め方式の構成子を加えた |
| [scope-tables-expected.json](../../../../../crates/benitoite/tests/desugar_export/scope-tables-expected.json) | 独立した手書きの data 5 行に変性・制約・公開境界を明記した |
| 本記録 | 局所検査と L.06c/f への採取値を記録した |

## 完了条件

| 項目 | 実行と結果 |
|---|---|
| C7、L70 #19 の変性・制約・公開境界 | `cargo test -p benitoite --test desugar_export named::export_refined_stdlib_header_and_builtin -- --exact` が 1 件成功した。局所採取の `compare.py` が `Actual-register / exchange metadata matched 67` と出力した。標準 67 件の変性は型検査結果と一致した。制約は宣言 AST から読み、標準 67 件の全行で空であった。公開境界は構成子の欄で表すため、別に採取する項目は全行で 0 件であった |
| L70 #10・#21・#25 の欄・拡張可能性・要約 | 同じ `compare.py` が構成子のタグ順と欄名、`extensible` を全 67 件で実登録と照合した。data と同じ 67 件の等値・鍵の要約を出力した。Map と Set の鍵順は `target/debug/benitoite run "$R50_AUDIT/key-order.bnt"` で 4 行とも `true` であった。旧 Lean 表の `Option` の構成子順との差は下記に記録した |
| L70 #22 の `Http.Response` | 標準署名の試験が 1 件成功した。交換の `Benitoite.Network.Http.sendIn` の成功型は `data:725`（`Benitoite.Network.Http.Response`）を指し、レコードの構成子は 1 件、欄は `status,headers,body` の順であった。`ScopeSignatures.sendIn` も成功型に `Http.Response` の data を使う。過去の 20 入力の再判定は未実施である |
| L70 #26・#27 の公開 data と構成子 | `compare.py` が `Scope actual / Lean matched 19 declarations, 45 constructors` と `Scope record fields matched 6` を出力した。19 行の相対順、構成子の順・引数の個数、6 レコードの欄名が一致した。`Refinement.CheckError` は 1 構成子・1 欄 `expected`、`RoundingMode` は引数なしの 5 構成子で、いずれも宣言内の順と登録タグが一致した |
| L70 #23・#27 の登録と C19 の境界 | `registry` が組込み 542 件の名前と ID の往復、登録区分と署名元を照合した。`compare.py` で旧 Lean の仮定・対象外の 150 名のうち未対応は 0 名であった。合成側の鍵と実登録の差は下記に記録した。`EffectDef.issuers` に `Environment → Benitoite.IO.Process.pathBases` が 1 件あった。旧 sidecar の正式な効果と操作の表は 14 行・66 操作であった。発行・操作の所属と差し引きの交換は R50.08b の担当である |
| 宣言表と標準本体の件数 | `registry` が標準ソースの関数本体 273 件、コアの取得関数 108 件、実装 84 件とそのメソッド 87 件を数えた。標準の `skipped_bodies` は 0 件であった。組込みの登録 542 件と、代表入力の sidecar が出した組込み 70 件、標準関数宣言 0 件、標準実装宣言 0 件はこの本体数と独立である。別入力の標準署名の試験では `List.map` の参照先の標準関数宣言を 1 件確認した |

### 採取値

`export_named_declarations_smoke` の `named-declarations-builtins.json` は 78,264 バイト、SHA-256 は `ea8c4a29721438892c89e88108c46e5f9d1f274a4f284ef0b92bcd925bc9c443` である。入力にある 48 型は解決済みの ID、補足 19 型は `supplementalData` の ID と完全修飾名から対応させた。同名の `ParseError` と `Value` はこの対応で区別した。補足の操作署名は 13 件であった。

標準型のうち 11 行に型引数があった。下表の同じ行に並ぶ型は、同じ変性列を持つ。残る 56 行の変性列は空である。

| 完全修飾名 | 変性（宣言順） |
|---|---|
| `Benitoite.Option.Option`、`Benitoite.Test.Property.CheckFailure`、`Benitoite.Test.Property.Counterexample`、`Benitoite.Test.Property.Gen`、`Benitoite.Test.Property.ShrinkStep` | 共変 |
| `Benitoite.Pair.Pair`、`Benitoite.Result.Result` | 共変、共変 |
| `Benitoite.Triple.Triple` | 共変、共変、共変 |
| `Benitoite.Range.CheckedIndex`、`Benitoite.Range.CheckedLength`、`Benitoite.Test.Property.Shrinker` | 不変 |

`extensible=true` は `Benitoite.Csv.ParseError`、`Benitoite.IOErrorKind.IOErrorKind`、`Benitoite.Json.Codec.ConversionError`、`Benitoite.Json.ParseError`、`Benitoite.NetworkErrorKind.NetworkErrorKind` の 5 件であった。構成子と欄の全行は [局所採取の再現](#局所採取の再現) の交換の書き出しで得られる。

`RoundingMode` のタグは 0 から順に `HalfToEven`、`HalfAwayFromZero`、`TowardZero`、`TowardNegativeInfinity`、`TowardPositiveInfinity` であった。`Http.Response` の引数型は `Integer`、`List[Pair[String, String]]`、`Bytes` であった。[丸め方式の標準宣言](../../../../../crates/benitoite/src/prelude/stdlib/RoundingMode.bnt)・[Lean の標準宣言](../../../../../formal/Benitoite/Release/Refinement/StandardModelDeclarations.lean)・[HTTP の標準宣言](../../../../../formal/Benitoite/Release/Refinement/ScopeDeclarations.lean)

組込み 542 件の登録区分は、宣言関数 348、操作 66、演算子 107、書式 14、等値・非等値 2、文字列補間 1、リストのパターン 4 であった。能力の登録は `Pure` 459、`Io` 67、`State` 16 であった。非組込みの標準関数本体 273 件の内訳は公開 192・非公開 81 であった。実装の親辞書は 14 件、型クラスは 13 件、別名は 1 件であった。これらの件数は対象内の本体の選択や全件の型検査の成功数には用いない。

| 旧 Lean 表の区分 | 名前の対応 |
|---|---|
| 仮定側の δ 80 | 既存の正規名の写像で 80/80 件 |
| 仮定側の IO 応答 47 | 47/47 件。処理系では全て操作として登録 |
| 資源状態 16 | 16/16 件。処理系では操作 11、通常の宣言関数 5 |
| 形式化の外 7 | 7/7 件。処理系では全て宣言関数として登録 |
| 合成側 459 | 既存の名前の写像で 390 件が直接対応。精密な演算子鍵 66 件は `.refined` を外した基の組込み登録を確認した。`%Map.replaceValues` は処理系の `Map.replaceValues` に対応する。`print`・`exit` は旧 Lean の鍵であり、処理系の同名登録は 0 件 |

既存の名前の写像で上の区分に入らない実登録は `Map.replaceValues`（137）と `List.getFront`（133）の 2 件であった。後者は非公開宣言から呼び、パターン用の `%List.getFront`（130）と本体を共有する。二つの登録を区別したまま L.06c/h へ渡す。Map・Set の δ の対象は、二つのモジュールの登録 21 件（`Map.replaceValues` 1 件を含む）であった。[仮定側の一覧](../../../../../formal/Benitoite/Release/Refinement/StandardModelNameLists.lean)・[正規名](../../../../../formal/Benitoite/Exchange/CanonicalNames.lean)・[List の実登録](../../../../../crates/benitoite/src/builtins/funcs/list.rs)

## 局所検査

Cargo は `CARGO_NET_OFFLINE=true` で実行した。外側の時間は `time -p` の `real` である。常駐量は採取対象外であり未取得である。

| コマンド | 終了と出力 | 外側の時間 |
|---|---|---:|
| `cargo test -p benitoite --test desugar_export named::export_refined_stdlib_header_and_builtin -- --exact` | 終了 0、`1 passed; 0 failed; 0 ignored` | 2.95 秒 |
| `cargo test -p benitoite --test desugar_export export_named_declarations_smoke -- --exact` | 終了 0、`1 passed; 0 failed; 0 ignored` | 0.90 秒 |
| `cargo test -p benitoite --test desugar_export export_scope_tables_smoke -- --exact` | 終了 0、`1 passed; 0 failed; 0 ignored` | 0.15 秒 |
| `cargo test -p benitoite --lib exchange_tests` | 終了 0、`9 passed; 0 failed; 0 ignored` | 23.30 秒 |
| `cargo build -p benitoite --all-targets` | 終了 0、`Finished dev profile [unoptimized + debuginfo] target(s) in 11.46s` | 11.51 秒 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 初回は終了 101、`wildcard match will also match any future added variants`。AST の分岐を列挙した後は終了 0、`Finished dev profile [unoptimized + debuginfo] target(s) in 5.35s` | 初回 9.45 秒、再検査 5.44 秒 |
| `cargo fmt --all -- --check` | 終了 0、差分の出力なし。Clippy の修正箇所は `rustfmt --edition 2024 crates/benitoite/tests/desugar_export/builtins.rs` で整形した | 3.81 秒 |
| `cargo test -p benitoite --lib` | 終了 101、`2125 passed; 6 failed; 33 ignored`（全 2,164 件）。失敗 6 件は `runtime::io::http::tests` の sandbox の既知の失敗 | 112.61 秒 |

HTTP の 6 件はいずれもソケット操作が `Operation not permitted`（OS error 1）を返した。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

## 試験の作成時の関門

試験関数の追加・削除は 0 件である。既存の試験と共有 fixture の変更について、関門の四つの問いに答える。

| 対象 | 守る契約 | 検出する退行 | 既存の試験で届かなかった理由 | 試験専用の差し込み口 |
|---|---|---|---|---|
| `named::export_refined_stdlib_header_and_builtin` | 交換の入口が、型検査済みの変性、必須のメタデータ、レコードの欄と構成子順を保持する | 共変・反変を不変に置く、必須欄の欠けを既定値で受ける、補足標準型の欄や構成子を落とす | 既存の期待は関数と組込みの署名を対象とし、data 表のメタデータを読まなかった | 不要。型検査・脱糖・表の書き出しを実際につなぐ |
| `export_scope_tables_smoke` の手書き fixture | 独立入力の data 行に変性・要求・公開境界を明記できる | 書き手が必須欄のある手書きの行を拒否する | 基準では不足した欄を直列化時に補っていた | 不要。既存の比較用の書き出しを通す |

変更前に標準署名の試験へ変性の期待を加えて走らせると、終了 101、`assertion left == right failed: Option`、`left: Null`、`right: Array [String("covariant")]` で失敗した。実装とは独立に `Option` の構成子が型引数を共変に使うことから期待を置いた。試行中の `Shrinker` の期待は、引数に加え結果の `ShrinkStep[T]` にも `T` が現れるので不変へ訂正した。

## 差分の検査

`git diff --check b2b097689210d100ab019706c4d681645b3f9671` は終了 0、出力なしであった。次の指定の検査は終了 1、該当 0 行であった。実装本体の `crates/benitoite/src` に差分は無い。

```sh
git diff b2b097689210d100ab019706c4d681645b3f9671 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

## 計画との差と申し送り

L.06c/f へ、標準 67 行のメタデータと、旧 Lean 表との差を渡す。Rust の `Option` は `Some=0, None=1`、旧 `DataTable.keyNames` の元の表は `None, Some` の順である。実行時の Map と Set でも `Some, None` の順になった。旧 Lean 表には名目型の `Benitoite.NonEmptyList.NonEmptyList` が残る。処理系では展開済みの別名である。また、`Refinement.CheckError` は旧表で Scope の公開 19 行より前、代表入力の書き出しでは補足型としてその後にある。各型内の構成子順と全表の構成子列の差を区別し、新版では処理系の採取値を両側に使う。

L70 #18 の完成表への接続、#22 の過去の入力の再比較、#23 の新版での未知鍵の準備拒否、#24 の内部述語の実入口、#25 の要約の再計算と形成は後続単位の割り当てである。今回の Rust 署名と交換欄の形は既決のものを使った。corpus 19／table 10 の切り替えは R50.08c、標準本体の採取と検査は L.06d 以後である。

作業末の work（`desugar_export,declarations,property_library,scope_annotations,scoped_calls` の全対象と静的検査）、sandbox 外、別機、全比較、独立レビューは未実施である。基準にあった未追跡の `pending-notes.md` には作業を加えていない。

## 局所採取の再現

以下のコマンドは `<repo>` で実行する。`R50_AUDIT` は一時ディレクトリ、`R50_RLIB` は既定構成のテストビルドが作った `target/debug/deps/libbenitoite-*.rlib` を指す。今回のライブラリは `libbenitoite-b21e50c2c25f16f2.rlib` であった。試行で使った台本を下に置く。

```sh
R50_EXPORT=$(mktemp -d "$PWD/target/r50-08-export.XXXXXX")
BENITOITE_DESUGAR_DIFF_DIR="$R50_EXPORT" \
  cargo test -p benitoite --test desugar_export export_named_declarations_smoke -- --exact
rustc --edition 2024 -L dependency=target/debug/deps --extern "benitoite=$R50_RLIB" \
  "$R50_AUDIT/Registry.rs" -o "$R50_AUDIT/registry"
"$R50_AUDIT/registry" > "$R50_AUDIT/rust.tsv"
"$R50_AUDIT/registry" crates/benitoite/tests/desugar_export/named-declarations.bnt \
  > "$R50_AUDIT/smoke.tsv"
(cd formal && lake env lean -M 12288 "$R50_AUDIT/Registry.lean") > "$R50_AUDIT/lean.log"
python3 "$R50_AUDIT/compare.py" "$R50_EXPORT/named-declarations-builtins.json" "$R50_AUDIT"
target/debug/benitoite run "$R50_AUDIT/key-order.bnt"
```

全コマンドの採取時の終了は 0 であった。Clippy の修正後にこの手順を再実行し、出力の SHA-256、標準 67 行、Scope 19 宣言・45 構成子・6 レコード、鍵順の対照 4 件が同じ結果になることを確かめた。Rust の出力の集計行は次のとおりである。

```text
issuer  Environment  Benitoite.IO.Process.pathBases
members methods=87 supers=14 consts=0 classes=13 aliases=1
counts  modules=64 registry=542 ast=[192, 81, 349, 84] core=[273, 108, 0] impls=84 skipped=0
```

<details>
<summary>Registry.rs</summary>

```rust
use benitoite::builtins::{self, BuiltinId, table};
use benitoite::ir::core_ir::{DefKind, DefOrigin};
use benitoite::modules::ModuleKind;
use benitoite::pipeline::{self, CheckOptions};
use benitoite::resolve::BindingKind;
use benitoite::syntax::ast::Item;

fn main() {
    let mut source = String::new();
    for module in benitoite::prelude::STDLIB.iter().filter(|module| !module.prelude) {
        source.push_str(&format!(
            "import Benitoite.{}{}\n",
            if module.unofficial { "Unofficial." } else { "" }, module.path.join(".")
        ));
    }
    let mut name = "builtin-declarations.bnt";
    if let Some(file) = std::env::args().nth(1) {
        source = std::fs::read_to_string(file).unwrap();
        name = "named-declarations.bnt";
    }
    let checked = pipeline::check_text(
        name, source.as_bytes(),
        CheckOptions { require_main: false, deny_warnings: false }
    );
    assert_eq!(checked.error_count(), 0);
    let p = checked.program.unwrap();
    assert!(p.types.skipped_bodies.is_empty());
    let core = pipeline::desugar_checked(&p).unwrap();
    let mut builtin_count = 0;
    if std::env::args().nth(1).is_none() {
    for index in 0..=u16::MAX {
        let id = BuiltinId(index);
        let Some(decl) = builtins::builtin_decl(id) else { break };
        assert_eq!(builtins::lookup_builtin(decl.name), Some(id));
        let kind = table::builtin_kind(id).unwrap();
        let binding = p.resolved.bindings.iter().find(|(binding, b)| {
            matches!(b.kind, BindingKind::BuiltinFn(bid) if bid == id)
                || p.resolved.builtin_ops.get(*binding) == Some(&id)
        }).map(|(id, _)| id);
        let has_scheme = match binding {
            Some(binding) => {
                let s = p.types.decl_types.get(binding).unwrap();
                let ranges = table::builtin_range_signature(id).unwrap();
                assert!(ranges.signature_valid(s, kind == table::EntryKind::EffectOp), "{}", decl.name);
                true
            }
            None => table::builtin_scheme(id).is_some(),
        };
        assert!(has_scheme, "{}", decl.name);
        println!("prim\t{}\t{}\t{:?}\t{:?}", index, decl.name, kind, decl.capability);
        builtin_count += 1;
    }
    }
    assert_eq!(p.types.adts.adts.iter().count(), p.types.data_variances.iter().count());
    for (id, adt) in p.types.adts.adts.iter() {
        let module = p.modules.get(adt.module).unwrap();
        let variance = p.types.data_variances.get(id).unwrap();
        assert_eq!(variance.len(), adt.type_params.len());
        let constructors = adt.ctors.iter().map(|ctor| {
            let decl = p.resolved.bindings.get(ctor.binding).unwrap();
            match decl.kind {
                BindingKind::Ctor { data, tag } => assert_eq!((id, ctor.tag), (data, tag)),
                BindingKind::Record => assert_eq!((id, ctor.tag), (ctor.binding, 0)),
                _ => panic!("unexpected constructor binding: {decl:?}"),
            }
            format!("{}:{}", ctor.tag, ctor.name)
        }).collect::<Vec<_>>().join(",");
        let fields = adt.record.as_ref().map(|fields| fields.iter().map(|f| f.name.as_str()).collect::<Vec<_>>().join(","));
        println!("data\t{}\t{}.{}\t{:?}\t{}\t{}\t{}",
            id.0, module.name.dotted(), adt.name, variance, adt.extensible, constructors,
            fields.as_deref().unwrap_or("-"));
    }
    for (_, effect) in p.types.effects.iter() {
        for issuer in &effect.issuers {
            let binding = p.resolved.bindings.get(*issuer).unwrap();
            let BindingKind::BuiltinFn(id) = binding.kind else { panic!("issuer binding: {binding:?}") };
            println!("issuer\t{}\t{}", effect.display_name, builtins::builtin_decl(id).unwrap().name);
        }
    }
    let mut ast_counts = [0; 4];
    let mut body_counts = [0; 3];
    for module in p.modules.iter().filter(|m| matches!(m.kind, ModuleKind::Prelude | ModuleKind::Stdlib)) {
        for top in &p.asts[usize::try_from(module.id.0).unwrap()].decls {
            match &top.item {
                Item::Fn(fun) if fun.body.is_some() && top.public.is_some() => ast_counts[0] += 1,
                Item::Fn(fun) if fun.body.is_some() => ast_counts[1] += 1,
                Item::Fn(_) => ast_counts[2] += 1,
                Item::Impl(_) => ast_counts[3] += 1,
                _ => {}
            }
        }
    }
    for def in &core.defs {
        if def.origin == DefOrigin::User {
            assert!(std::env::args().nth(1).is_some());
        }
        match def.kind {
            DefKind::Fn => body_counts[0] += 1,
            DefKind::FieldGetter { .. } => body_counts[1] += 1,
            DefKind::Method { .. } => body_counts[2] += 1,
        }
    }
    let methods = core.impls.iter().map(|i| i.methods.len()).sum::<usize>();
    let supers = core.impls.iter().map(|i| i.supers.len()).sum::<usize>();
    println!("members\tmethods={methods}\tsupers={supers}\tconsts={}\tclasses={}\taliases={}",
        core.consts.len(), p.types.traits.iter().count(), p.types.alias_declarations.iter().count());
    println!("counts\tmodules={}\tregistry={}\tast={:?}\tcore={:?}\timpls={}\tskipped={}",
        benitoite::prelude::STDLIB.len(), builtin_count, ast_counts, body_counts, core.impls.len(), p.types.skipped_bodies.len());
}
```

</details>

<details>
<summary>Registry.lean</summary>

```lean
import Benitoite.Exchange.CanonicalNames
import Benitoite.Release.Refinement.StandardModelSignatures
import Benitoite.Release.Refinement.StandardModelNameLists

open Lean Benitoite.Exchange Benitoite.Release.Refinement

#eval IO.println (toJson (StandardModel.Primitive.all.map (·.name))).compress
#eval IO.println (toJson StandardModel.deltaNames).compress
#eval IO.println (toJson StandardModel.ioNames).compress
#eval IO.println (toJson StandardModel.stateNames).compress
#eval IO.println (toJson StandardModel.outsideNames).compress
#eval IO.println (toJson (CanonicalNames.primitiveTargets.map
  (fun n => (n, CanonicalNames.primitiveName n)))).compress
#eval IO.println (toJson (StandardModel.declarations.map
  (fun d => (d.name, d.constructors.map (fun (n, ts) => (n, ts.length)))))).compress
#eval IO.println (toJson (ScopePublic.declarations.map
  (fun d => (d.name, d.constructors.map (fun (n, ts) => (n, ts.length)))))).compress
#eval IO.println (toJson ScopePublic.recordFields).compress
```

</details>

<details>
<summary>compare.py</summary>

```python
from pathlib import Path
from collections import Counter
import hashlib
import json
import re
import sys

temp = Path(sys.argv[2])
lean = [json.loads(line) for line in (temp/'lean.log').read_text().splitlines()]
rust = [line.split('\t') for line in (temp/'rust.tsv').read_text().splitlines()]
model, delta, io, state, outside, _, data, scope, record_fields = lean
alias_text = Path('formal/Benitoite/Exchange/CanonicalNames.lean').read_text().split('private def primitiveAliases')[-1].split('/--')[0]
aliases = dict(re.findall(r'\("([^"]+)","([^"]+)"\)', alias_text))
prims = {aliases.get(row[2], row[2]): row for row in rust if row[0]=='prim'}
assert len(prims) == 542
print('Rust entries', Counter(row[3].split(' ')[0] for row in prims.values()))
print('Rust capabilities', Counter(row[4] for row in prims.values()))
print('Rust data rows', len([r for r in rust if r[0]=='data']))
sets = [set(array) for array in (model, delta, io, state, outside)]
assert all(len(a) == len(s) for a,s in zip((model, delta, io, state, outside), sets))
for label, names in zip(('composed', 'delta', 'io', 'state', 'outside'), sets):
    matched = names & prims.keys()
    print(label, len(matched), '/', len(names))
    print('  absent:', ', '.join(sorted(names - matched)))
    print('  matched classification:', Counter(prims[n][3].split(' ')[0] for n in matched))
refined = [n for n in model if n.endswith('.refined')]
assert all(n.removesuffix('.refined') in prims for n in refined)
print('Model refined operator keys with underlying Rust entry:', len(refined))
print('Rust outside named Lean groups:', len(prims.keys() - set.union(*sets)))
print('  ', ', '.join(sorted(prims.keys() - set.union(*sets))))
data = dict(data)
scope = dict(scope)
raw = Path(sys.argv[1]).read_bytes()
table = json.loads(raw)['inputs'][0]
entries = table['dataDecls']
by_id = {d['name']: d for d in entries}
assert len(by_id) == len(entries)
std = {r[2]:r for r in rust if r[0]=='data'}
local = {f'data:{r[1]}':r[2] for r in (l.split('\t') for l in (temp/'smoke.tsv').read_text().splitlines()) if r[0]=='data'}
supplemental = dict(table['supplementalData'])
assert not (local.keys() & supplemental.keys())
qualified_by_id = local | supplemental
assert by_id.keys() == qualified_by_id.keys()
assert set(qualified_by_id.values()) == std.keys()
assert len(qualified_by_id) == len(std)
by_qualified = {qualified_by_id[k]:row for k,row in by_id.items()}
print('Export sizes', {k:len(table[k]) for k in ['prims','dataDecls','summaries','effects','supplementalData','supplementalPrims']})
print('Export SHA256', hashlib.sha256(raw).hexdigest(), 'bytes', len(raw))
for qualified, (_, ident, _, variants, extensible, ctors, fs) in std.items():
    row = by_qualified[qualified]
    assert row['variances'] == [v.strip().lower() for v in variants[1:-1].split(',') if v.strip()], qualified
    assert row['requirements'] == row['publicBoundary'] == [], qualified
    assert row['extensible'] == (extensible=='true'), qualified
    assert ctors.split(',') == [f"{n}:{ctor['constructorName']}" for n,ctor in enumerate(row['ctors'])], qualified
    assert [c['fields'] for c in row['ctors']] == ([fs.split(',')] if fs!='-' else [None]*len(row['ctors'])), qualified
print('Actual-register / exchange metadata matched', len(std))
for key, ctor_rows in scope.items():
    actual = by_qualified['Benitoite.'+key]
    assert [(c['constructorName'], len(c['args'])) for c in actual['ctors']] == [(n.split('.')[-1], a) for n,a in ctor_rows], key
assert [r['typeName'] for r in table['dataDecls'] if qualified_by_id[r['name']].removeprefix('Benitoite.') in scope] == [n.split('.')[-1] for n in scope]
for key, fields in record_fields:
    row = by_qualified['Benitoite.'+key]
    assert row['isRecord'] and row['ctors'][0]['fields'] == fields, key
print('Scope record fields matched', len(record_fields))
print('Scope actual / Lean matched', len(scope), 'declarations,', sum(len(c) for c in scope.values()), 'constructors')
for key, ctor_rows in data.items():
    short = key.split('.')[-1]
    candidates = [(n, row) for n, row in by_qualified.items() if n.split('.')[-1] == short]
    if len(candidates) != 1:
        print('old model data with no unique matching leaf:', key, [n for n, _ in candidates])
    else:
        actual = [(c['constructorName'],len(c['args'])) for c in candidates[0][1]['ctors']]
        expected = [(n.split('.')[-1],a) for n,a in ctor_rows]
        if actual != expected:
            print('old model data difference:', key, 'Rust', actual, 'Lean', expected)
for formal, qualified in [('Http.Response','Benitoite.Network.Http.Response'),('RoundingMode','Benitoite.RoundingMode.RoundingMode'),('Refinement.CheckError','Benitoite.Refinement.CheckError')]:
    row = by_qualified[qualified]
    expected = [(n.split('.')[-1],a) for n,a in data[formal]]
    actual = [(c['constructorName'],len(c['args'])) for c in row['ctors']]
    assert expected == actual
    print('representative', formal, row['name'], [(c['constructorName'],len(c['args']),c['fields']) for c in row['ctors']])
for qualified, row in sorted(by_qualified.items()):
    if row['variances'] or row['extensible']:
        print('handoff', qualified, row['variances'], row['extensible'])

implemented = {'Map.replaceValues': '%Map.replaceValues'}
for raw, formal in implemented.items():
    assert raw in prims and formal in model
print('Map/Set registered delta bodies', sum(n.startswith('Map.') or n.startswith('Set.') for n in prims))
check_error = 'Benitoite.Refinement.CheckError'
first_scope = 'Benitoite.Scope.AtDetail'
print('CheckError global positions (0-based)', list(qualified_by_id.values()).index(check_error), list(data).index('Refinement.CheckError'))
print('Legacy keyNames Option indexes:', [(i,n) for i,n in enumerate(n for cs in data.values() for n,_ in cs) if n.startswith('Option.')])
print('Rust order first scopes v CheckError (table):', [i for i,r in enumerate(entries) if qualified_by_id[r['name']] in (check_error,first_scope)])
```

</details>

<details>
<summary>key-order.bnt</summary>

```text
import Benitoite.Unofficial.IO.Console
function main() -> Unit uses Console.Write
  bind optionKeys: List[Option[Integer]] <- [Option.None, Option.Some(1)]
  bind roundingKeys <- [RoundingMode.TowardPositiveInfinity, RoundingMode.HalfToEven]
  Console.writeLine("${Set.toList(Set.fromList(optionKeys)) = [Option.Some(1), Option.None]}")
  Console.writeLine("${Map.keys(Map.fromList([Pair(Option.None, 0), Pair(Option.Some(1), 1)])) = [Option.Some(1), Option.None]}")
  Console.writeLine("${Set.toList(Set.fromList(roundingKeys)) = [RoundingMode.HalfToEven, RoundingMode.TowardPositiveInfinity]}")
  Console.writeLine("${Map.keys(Map.fromList([Pair(RoundingMode.TowardPositiveInfinity, 0), Pair(RoundingMode.HalfToEven, 1)])) = [RoundingMode.HalfToEven, RoundingMode.TowardPositiveInfinity]}")
end function
```

</details>
