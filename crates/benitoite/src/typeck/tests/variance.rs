//! data と record の変性の材料・推論・検証を Lean と照らす
//! （設計書 01-12「Well-formedness of definitions and programs with refinements」）。
//!
//! 材料は欄・辞書制約・`@opaque` を集め、推論は出現の極性の格子と固定で求め、
//! 検証は `S/CheckVariance.lean` の `metadata` と `constructor` の条件を写す。
//! 標準ライブラリの宣言も同じ表に入ることを、標準の data と `@opaque` の型の行で確かめる。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use super::refine_query::builtin;
use crate::base::{BindingId, BindingMap};
use crate::modules::LoadOutput;
use crate::resolve::ResolveOutput;
use crate::syntax::ast::{ClassRef, ConstraintRef, Item};
use crate::typeck::decls::Decls;
use crate::typeck::variance::{
    DataVarianceDecl, collect_variance_decls, infer_data_variances, verify_data_variances,
};
use crate::types::Ty;
use crate::types::builtin::BuiltinTypeId as B;
use crate::types::variance::Variance;

/// 利用者の data と record。`Constrained` の辞書制約は、下の補助が解析の後で AST に足す。
const SOURCE: &str = "import Benitoite.Unofficial.Range

data Plain
  One(Integer, String)
  Two(Boolean)
end data

data Constrained[T]
  Constrained(T)
end data

@opaque
public record Hidden[T]
  value: T
end record

data NoParams
  NoParams(Integer)
end data

function main() -> Unit
  ()
end function
";

/// 型パラメータの辞書制約を宣言の AST に足す。
///
/// この処理系の構文解析は、data・record の型パラメータの制約を E0425 で報告して AST から
/// 落とす（`syntax::parser::types` の試験）。変性の材料の集め方は、制約を持つ宣言が
/// 将来 AST に載ったときに要求を落とさないことを確かめる必要があるので、解析の後で
/// 制約を直接足す。名前の解決はやり直さないため、この制約は型の検査には使われない。
fn add_class_constraint(load: &mut LoadOutput, data_name: &str) {
    for ast in &mut load.asts {
        for top in &mut ast.decls {
            let Item::Data(data) = &mut top.item else {
                continue;
            };
            if data.name.text != data_name {
                continue;
            }
            let Some(param) = data.type_params.first_mut() else {
                continue;
            };
            param.constraints.push(ConstraintRef::Class(ClassRef {
                id: param.id,
                span: param.span,
                path: vec![crate::syntax::ast::Name {
                    text: "Eq".to_string(),
                    span: param.name.span,
                }],
            }));
            return;
        }
    }
    panic!("data `{data_name}` not found");
}

/// 型の表の名前から束縛を引く。
fn binding_of(out: &super::TypeckOutput, name: &str) -> BindingId {
    out.adts
        .adts
        .iter()
        .find_map(|(binding, adt)| (adt.name == name).then_some(binding))
        .unwrap_or_else(|| panic!("data `{name}` not found"))
}

/// 一行分の期待。Lean の `DataVarianceDecl` の欄と、処理系が加えた `opaque` を並べる。
struct Row {
    name: &'static str,
    binding: BindingId,
    arity: usize,
    fields: Vec<Ty>,
    requirements: Vec<Ty>,
    opaque: bool,
}

#[test]
fn collects_fields_requirements_and_opaque() {
    let (mut load, resolved, _) =
        crate::resolve::test_support::resolve_files(&[("main.bnt", SOURCE)]);
    add_class_constraint(&mut load, "Constrained");
    let (out, diagnostics) =
        crate::typeck::collect_declarations(&load.modules, &load.asts, &load.sources, &resolved);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let mut decls = Decls::new(&load.modules, &load.asts, &load.sources, &resolved);
    decls.out = out;
    let collected = collect_variance_decls(&decls);

    // 型の表の項目は全て宣言から作られるので、材料の数は表の数と一致する。
    assert_eq!(
        collected.iter().count(),
        decls.out.adts.adts.iter().count(),
        "全ての data・record を集める"
    );

    let option = resolved
        .stdlib("Benitoite.Option.Option")
        .unwrap_or_else(|| panic!("Benitoite.Option.Option"));
    let checked = resolved
        .stdlib("Benitoite.Range.CheckedInteger")
        .unwrap_or_else(|| panic!("Benitoite.Range.CheckedInteger"));

    let integer = builtin(B::INTEGER);
    let rows = vec![
        // 欄だけの data。型パラメータは無い。
        Row {
            name: "Plain",
            binding: binding_of(&decls.out, "Plain"),
            arity: 0,
            fields: vec![integer.clone(), builtin(B::STRING), builtin(B::BOOLEAN)],
            requirements: Vec::new(),
            opaque: false,
        },
        // 辞書制約を持つ data。制約を持つ型パラメータだけが要求になる。
        Row {
            name: "Constrained",
            binding: binding_of(&decls.out, "Constrained"),
            arity: 1,
            fields: vec![Ty::Param(0)],
            requirements: vec![Ty::Param(0)],
            opaque: false,
        },
        // `@opaque` の record。欄は集めるが、推論は全ての型引数を不変に固定する。
        Row {
            name: "Hidden",
            binding: binding_of(&decls.out, "Hidden"),
            arity: 1,
            fields: vec![Ty::Param(0)],
            requirements: Vec::new(),
            opaque: true,
        },
        // 型パラメータの無い data。
        Row {
            name: "NoParams",
            binding: binding_of(&decls.out, "NoParams"),
            arity: 0,
            fields: vec![integer.clone()],
            requirements: Vec::new(),
            opaque: false,
        },
        // 標準ライブラリの data。全ての構成子の欄を集める。
        Row {
            name: "Option",
            binding: option,
            arity: 1,
            fields: vec![Ty::Param(0)],
            requirements: Vec::new(),
            opaque: false,
        },
        // 標準ライブラリの `@opaque` の record。
        Row {
            name: "CheckedInteger",
            binding: checked,
            arity: 0,
            fields: vec![integer.clone(), integer.clone(), integer.clone()],
            requirements: Vec::new(),
            opaque: true,
        },
    ];

    for row in rows {
        let decl = collected
            .get(row.binding)
            .unwrap_or_else(|| panic!("`{}` is not collected", row.name));
        assert_eq!(decl.arity, row.arity, "{}: arity", row.name);
        assert_eq!(decl.fields, row.fields, "{}: fields", row.name);
        assert_eq!(
            decl.requirements, row.requirements,
            "{}: requirements",
            row.name
        );
        assert_eq!(decl.opaque, row.opaque, "{}: opaque", row.name);
        // 公開境界は、欄が公開の境界であり、集めるものが無いので常に空である。
        assert!(
            decl.public_boundary.is_empty(),
            "{}: public boundary",
            row.name
        );
    }
}

/// 変性の材料と推論の入力を、標準ライブラリを含む実際の型検査の出力から作る。
fn infer_variance(
    load: &LoadOutput,
    resolved: &ResolveOutput,
    out: super::TypeckOutput,
) -> (BindingMap<DataVarianceDecl>, BindingMap<Vec<Variance>>) {
    let mut decls = Decls::new(&load.modules, &load.asts, &load.sources, resolved);
    decls.out = out;
    let material = collect_variance_decls(&decls);
    let variances = infer_data_variances(&material);
    (material, variances)
}

/// ソースを読み込み、宣言の検査まで通す。誤りのある入力は試験の準備の失敗にする。
fn declarations(source: &str) -> (LoadOutput, ResolveOutput, super::TypeckOutput) {
    let (load, resolved, _) = crate::resolve::test_support::resolve_files(&[("main.bnt", source)]);
    let (out, diagnostics) =
        crate::typeck::collect_declarations(&load.modules, &load.asts, &load.sources, &resolved);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    (load, resolved, out)
}

/// 出現の位置を変えた data と、相互再帰・閉路・Map の鍵と値を並べる。
/// `Shrinker` は標準ライブラリの record を使い、Lean の `Test.Property.Shrinker` と同じ欄にする。
const VARIANCES: &str = "import Benitoite.Unofficial.NonEmptyList
import Benitoite.Unofficial.Range
import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.Test.Property

data Covariant[T]
  Covariant(T)
end data

data Contravariant[T]
  Contravariant(function(value: T) -> Unit)
end data

data BothSides[T]
  BothSides(function(value: T) -> T)
end data

data ReferenceHolder[T]
  ReferenceHolder(Reference[T])
end data

data MutualA[T]
  MutualAEnd
  MutualANext(MutualB[T])
end data

data MutualB[T]
  MutualBEnd(T)
  MutualBNext(MutualA[T])
end data

data Phantom[T]
  Phantom(Integer)
end data

data CycleA[T]
  CycleA(CycleB[T])
end data

data CycleB[T]
  CycleB(CycleA[T])
end data

data ThroughA[T]
  ThroughA(ThroughB[T])
end data

data ThroughB[T]
  ThroughB(function(value: ThroughA[T]) -> ThroughA[T])
end data

data Mapping[K, V]
  Mapping(Map[K, V])
end data

function main() -> Unit
  ()
end function
";

#[test]
fn infers_lean_variances() {
    let (load, resolved, out) = declarations(VARIANCES);
    let shrinker = resolved
        .stdlib("Benitoite.Test.Property.Shrinker")
        .unwrap_or_else(|| panic!("Benitoite.Test.Property.Shrinker"));
    let rows = vec![
        // `ty` の `.tvar i`: 正の位置だけに出る欄（`parameterAccepts`）。
        ("Covariant", vec![Variance::Covariant]),
        // `ty` の `.fn _ ps r e`: 引数は `p.flip` で辿る。
        ("Contravariant", vec![Variance::Contravariant]),
        // `L/StandardVariance.lean` の `Test.Property.Shrinker`: 引数と結果の両方。
        ("BothSides", vec![Variance::Invariant]),
        // `ty` の `.reference a`: 型引数を `.both` で辿る（設計書 02-05「Structural decomposition of refinement obligations」）。
        ("ReferenceHolder", vec![Variance::Invariant]),
        // `L/StandardVariance.lean` の `A`・`B`: 相互再帰。
        ("MutualA", vec![Variance::Covariant]),
        ("MutualB", vec![Variance::Covariant]),
        // `unusedParameters`: 欄に現れない引数は不変（`Phantom`）。
        ("Phantom", vec![Variance::Invariant]),
        // 規則5 の閉路だけの出現と `unusedParameters`: 不変。
        ("CycleA", vec![Variance::Invariant]),
        ("CycleB", vec![Variance::Invariant]),
        // 規則5 と `ty` の `.fn`: 閉路の相手を通した引数と結果の両方。
        ("ThroughA", vec![Variance::Invariant]),
        ("ThroughB", vec![Variance::Invariant]),
        // `ty` の `.map k a`: 鍵は `.both`、値は `p`。
        ("Mapping", vec![Variance::Invariant, Variance::Covariant]),
        // `metadata` と `constructor`: 標準の `Shrinker`（引数と結果の両方）。
        ("Shrinker", vec![Variance::Invariant]),
    ];
    let bindings: Vec<BindingId> = rows
        .iter()
        .map(|(name, _)| binding_of(&out, name))
        .collect();
    // 最後の行の `Shrinker` は、上の `resolved.stdlib` と同じ束縛である。
    assert_eq!(
        bindings.last().copied(),
        Some(shrinker),
        "標準の `Shrinker` の束縛"
    );

    let (material, inferred) = infer_variance(&load, &resolved, out);
    for ((name, expected), binding) in rows.iter().zip(&bindings) {
        assert_eq!(
            inferred.get(*binding).map(Vec::as_slice),
            Some(expected.as_slice()),
            "{name}: inferred variances"
        );
    }

    // 拒否の行: 反変の位置に共変を主張した列は、Lean の `constructor` の条件で拒否する。
    let mut rejected = BindingMap::default();
    for (binding, variances) in inferred.iter() {
        rejected.insert(binding, variances.clone());
    }
    let contravariant = bindings
        .get(1)
        .copied()
        .unwrap_or_else(|| panic!("Contravariant"));
    rejected.insert(contravariant, vec![Variance::Covariant]);
    assert_eq!(
        verify_data_variances(&material, &rejected),
        Err(contravariant),
        "反変の位置の共変は拒否する"
    );
}

#[test]
fn requirements_force_invariance() {
    let source =
        "data Required[T]\n  Required(T)\nend data\nfunction main() -> Unit\n  ()\nend function";
    let (mut load, resolved, _) =
        crate::resolve::test_support::resolve_files(&[("main.bnt", source)]);
    add_class_constraint(&mut load, "Required");
    let (out, diagnostics) =
        crate::typeck::collect_declarations(&load.modules, &load.asts, &load.sources, &resolved);
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    let required = binding_of(&out, "Required");
    let (material, inferred) = infer_variance(&load, &resolved, out);
    // 欄だけなら共変の型引数が、辞書制約 `T: Eq` で不変になる。
    assert_eq!(
        inferred.get(required).map(Vec::as_slice),
        Some([Variance::Invariant].as_slice())
    );
    assert_eq!(verify_data_variances(&material, &inferred), Ok(()));

    // Lean の例 `check … (program true .covariant [.tvar 0]) = false` に当たる。
    let mut perturbed = BindingMap::default();
    for (binding, variances) in inferred.iter() {
        perturbed.insert(binding, variances.clone());
    }
    perturbed.insert(required, vec![Variance::Covariant]);
    assert_eq!(verify_data_variances(&material, &perturbed), Err(required));
}

#[test]
fn opaque_invariance_propagates() {
    let source = "@opaque
public record O[T]
  value: T
end record

public record W[T]
  value: O[T]
end record

public record V[T]
  value: W[T]
end record

function main() -> Unit
  ()
end function
";
    let (load, resolved, out) = declarations(source);
    let bindings: Vec<BindingId> = ["O", "W", "V"]
        .iter()
        .map(|name| binding_of(&out, name))
        .collect();
    let (material, inferred) = infer_variance(&load, &resolved, out);
    for (name, binding) in ["O", "W", "V"].iter().zip(&bindings) {
        assert_eq!(
            inferred.get(*binding).map(Vec::as_slice),
            Some([Variance::Invariant].as_slice()),
            "{name}: `@opaque` の不変が包む型へ伝わる"
        );
    }
    assert_eq!(verify_data_variances(&material, &inferred), Ok(()));
}

#[test]
fn inferred_variances_verify() {
    let source = format!(
        "{VARIANCES}\ndata ThroughList[T]\n ThroughList(List[T])\nend data\ndata ThroughNonempty[T]\n ThroughNonempty(NonEmptyList.NonEmptyList[T])\nend data\n"
    );
    let (load, resolved, out) = declarations(&source);
    // PublicNames.nonempty_public_tels の別名展開と CheckVariance.ty の list/refined。
    // 別名を欄で使った型も List と同じく共変になる。
    for name in ["ThroughList", "ThroughNonempty"] {
        assert_eq!(
            out.data_variances
                .get(binding_of(&out, name))
                .map(Vec::as_slice),
            Some([Variance::Covariant].as_slice()),
            "{name}: 別名を通した型引数の共変"
        );
    }
    // 本番の型検査の経路が置いた列と、材料から推論し直した列が一致する。
    let production = out
        .data_variances
        .iter()
        .map(|(binding, variances)| (binding, variances.clone()))
        .collect::<Vec<_>>();
    // 標準ライブラリの `@opaque` の型引数も不変に固定される（設計書 01-12「Well-formedness of definitions and programs with refinements」）。
    let opaque = ["CheckedLength", "CheckedIndex"]
        .iter()
        .filter_map(|name| {
            out.adts
                .adts
                .iter()
                .find(|(_, adt)| adt.name == *name)
                .map(|(binding, _)| (*name, binding))
        })
        .collect::<Vec<_>>();
    assert_eq!(opaque.len(), 2, "標準の `@opaque` の型の束縛");
    let (material, inferred) = infer_variance(&load, &resolved, out);
    assert_eq!(
        material.iter().count(),
        production.len(),
        "全ての data・record に列がある"
    );
    for (binding, variances) in production {
        assert_eq!(
            inferred.get(binding).map(Vec::as_slice),
            Some(variances.as_slice()),
            "本番の経路と推論の一致"
        );
    }
    for (name, binding) in opaque {
        assert!(
            inferred.get(binding).is_some_and(|variances| variances
                .iter()
                .all(|variance| *variance == Variance::Invariant)),
            "{name}: `@opaque` の型引数は不変"
        );
    }
    assert_eq!(verify_data_variances(&material, &inferred), Ok(()));
}

#[test]
fn d14_standard_data_are_covariant() {
    let (_load, _resolved, out, diagnostics) = crate::typeck::test_support::check_files(
        &[("main.bnt", "function main() -> Unit\n  ()\nend function")],
        true,
    );
    assert!(
        diagnostics.iter().all(|diagnostic| !diagnostic.is_error()),
        "{diagnostics:#?}"
    );
    // `Benitoite.Pair.Pair` は型と構成子の両方の名前なので、束縛は型の表から名前で引く。
    // この入力は標準ライブラリだけを読み、利用者の同名の宣言は無い。
    for (name, arity) in [("Option", 1_usize), ("Result", 2), ("Pair", 2)] {
        let binding = binding_of(&out, name);
        assert_eq!(
            out.data_variances.get(binding).map(Vec::as_slice),
            Some(vec![Variance::Covariant; arity].as_slice()),
            "{name}: 共変な型引数"
        );
    }
}
