//! 検査済みの表から報告用の契約を所有して取り出す（設計書 02-01「Checking and execution paths」、
//! 06-01「Non-executing inspection report for main」）。

use std::collections::BTreeSet;

use serde_json::{Value, json};

use benitoite_core::base::{BindingId, Span};
use benitoite_core::ir::InternalError;
use benitoite_core::modules::ModuleKind;
use benitoite_core::pipeline::CheckedProgram;
use benitoite_core::syntax::ast::{EffectRef, Item, ScopeArgKind};
use benitoite_core::types::builtin::{BUILTIN_EFFECTS, BuiltinEffectId};
use benitoite_core::types::scope::Range;
use benitoite_core::types::scope::expr::RangeExpr;
use benitoite_core::types::{EffectName, EffectOrigin};

/// 検査した関数の宣言名・位置・原子的エフェクトの上限。
/// 名前による照合と範囲を含む報告を分け、型表の原子を被覆で間引かない。
pub(super) struct FunctionContract {
    pub binding: BindingId,
    pub name: String,
    pub location: Span,
    pub effects: Vec<BuiltinEffectId>,
    pub bounds: EffectSummary,
    pub file_origins: Vec<(BuiltinEffectId, Span)>,
}

/// 入口の宣言上限の一原子（設計書 06-01「Non-executing inspection report for main」）。
/// 本体の範囲付きの値の流れは持たない。入口の契約に現れない値を写さないためである。
pub(super) struct ContractAtom {
    pub name: String,
    /// ソースに書いた範囲引数。範囲引数の無い原子と `IO.All` の展開は None。
    pub written: Option<Vec<WrittenElement>>,
    pub scope: RangeExpr,
    /// 同じ原子を加えた全ての宣言。関数の `uses` を先に、ファイル単位の宣言を後に置く。
    pub origins: Vec<AtomOrigin>,
}

/// 範囲引数の元の位置。文字列だけは引用符の内側を報告に使う。
pub(super) struct WrittenElement {
    pub span: Span,
    pub quoted: bool,
}

/// 原子を加えた宣言の種類と位置。
pub(super) struct AtomOrigin {
    pub kind: OriginKind,
    pub location: Span,
}

/// 出どころの三種。`IO.All` の展開は、書いた場所によらず `IoAll` とし、位置は `IO.All` を書いた位置とする。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum OriginKind {
    Uses,
    File,
    IoAll,
}

/// 宣言上限の名前集合と構造上異なる原子。推論した本体の効果ではない。
/// 起点付きと secrets の原子も書いた形のまま保持し、表示の段で保守的な形へ写す。
#[derive(Clone, Default)]
pub(super) struct EffectSummary(BTreeSet<(String, RangeExpr)>);

impl EffectSummary {
    /// 同じ名前の冗長な範囲も保持して、検査済みの宣言上限を集約する。
    pub fn extend(&mut self, other: &Self) {
        self.0.extend(other.0.iter().cloned());
    }

    /// 旧形式の読者が全対象の上限として読む、重複のない正規名。
    pub fn names(&self) -> BTreeSet<&str> {
        self.0.iter().map(|(name, _)| name.as_str()).collect()
    }

    /// 完了した検査からだけ作る任意の bounds。未知の対象は all で表す。
    /// 起点付きと secrets の原子は check の時点で絶対の範囲に定まらないので、宣言より広い
    /// all で示す。写した後に同じになった原子は一つにまとめる（設計書 06-01「Non-executing inspection report for main」）。
    pub fn value(&self) -> Result<Value, InternalError> {
        let reported = self
            .0
            .iter()
            .map(|(name, scope)| (name.as_str(), reported_scope(scope)))
            .collect::<BTreeSet<_>>();
        let bounds = reported
            .iter()
            .map(|(name, scope)| Ok(json!({"name": name, "scope": contract_scope_value(&RangeExpr::Absolute(scope.clone()))?})))
            .collect::<Result<Vec<_>, InternalError>>()?;
        Ok(json!({"basis": "declaredUpperBound", "expanded": self.names(), "bounds": bounds}))
    }
}

/// bounds の分類は絶対の範囲だけを持つ。起点付きと secrets を Top に広げると、bounds だけを
/// 読む受け手も宣言を覆う上限を得る（設計書 06-01「Non-executing inspection report for main」）。
fn reported_scope(scope: &RangeExpr) -> Range {
    match scope {
        RangeExpr::Absolute(range) => range.clone(),
        RangeExpr::Based(..) | RangeExpr::Secrets => Range::Top,
    }
}

/// 契約で使えない host だけの範囲を、利用できる契約と区別する
/// （設計書 06-01「Non-executing inspection report for main」）。
pub(super) fn contract_scope_value(scope: &RangeExpr) -> Result<Value, InternalError> {
    if matches!(scope, RangeExpr::Absolute(Range::Host(_))) {
        return Err(internal("host-only scope in effect contract"));
    }
    Ok(benitoite_core::diag::scope_json::range_value(scope))
}

/// AST と型表を破棄した後も報告に使う所有データ。
pub(super) struct ProgramInspection {
    pub tests: Vec<FunctionContract>,
    pub process_shell_reference: ShellReference,
}

/// 検査対象全体にある標準 shell の参照。
pub(super) enum ShellReference {
    Present,
    Absent,
    Unknown,
}

fn internal(message: &str) -> InternalError {
    InternalError {
        stage: "check",
        message: message.into(),
    }
}

/// 検査済みの原子的エフェクトを名前空間の接頭辞なしの正規名へ写す。
pub(super) fn effect_name(id: BuiltinEffectId) -> Result<String, InternalError> {
    benitoite_core::types::builtin::effect_name(id)
        .filter(|_| id != BuiltinEffectId::IO_ALL)
        .ok_or_else(|| internal("unknown or unexpanded builtin effect in checked contract"))
}

/// 宣言した上限を取り出す。未確定な型表を純粋な契約に補わない。
pub(super) fn function_contract(
    checked: &CheckedProgram,
    binding: BindingId,
    name: &str,
    location: Span,
) -> Result<FunctionContract, InternalError> {
    let scheme = checked
        .types
        .decl_types
        .get(binding)
        .ok_or_else(|| internal("function scheme missing from checked program"))?;
    if !scheme.effects.failures.is_empty() {
        return Err(internal("unhandled failure in checked entry contract"));
    }
    if !scheme.no_fail.is_empty() || !scheme.effects.vars.is_empty() {
        return Err(internal("effect variables in checked entry contract"));
    }
    let mut bounds = EffectSummary::default();
    let mut effects = scheme
        .effects
        .names
        .iter()
        .map(|effect| {
            if !effect.indices_valid(0) {
                return Err(internal(
                    "uninstantiated or invalid scope in checked entry contract",
                ));
            }
            let EffectName::Builtin(id, ix) = effect else {
                return Err(internal("user effect in checked entry contract"));
            };
            let name = effect_name(*id)?;
            // 起点付きと secrets は検査済みの閉じた範囲であり、入口のルートディレクトリなどの
            // 解決は実行の固定に任せる。照合は名前だけを読むので、ここで絶対形を要求しない
            // （設計書 06-01「Non-executing inspection report for main」）。
            let range = ix
                .range()
                .ok_or_else(|| internal("uninstantiated scope in checked entry contract"))?;
            bounds.0.insert((name.clone(), range.clone()));
            Ok((name, *id))
        })
        .collect::<Result<Vec<_>, InternalError>>()?;
    effects.sort_by(|a, b| a.0.cmp(&b.0));
    effects.dedup_by_key(|effect| effect.1);
    Ok(FunctionContract {
        binding,
        name: name.into(),
        location,
        effects: effects.into_iter().map(|(_, id)| id).collect(),
        bounds,
        file_origins: checked
            .types
            .effective_effects
            .get(binding)
            .into_iter()
            .flat_map(|effective| &effective.origins)
            .filter(|origin| origin.file)
            .flat_map(|origin| {
                origin
                    .effects
                    .names
                    .iter()
                    .filter_map(|effect| match effect {
                        EffectName::Builtin(id, _) if effect.indices_valid(0) => {
                            Some(Ok((*id, origin.span)))
                        }
                        EffectName::Builtin(..) => Some(Err(internal(
                            "uninstantiated or invalid scope in checked file contract",
                        ))),
                        EffectName::User(_, ix)
                            if ix == &benitoite_core::types::builtin::RangeIndex::TOP =>
                        {
                            None
                        }
                        EffectName::User(..) => {
                            Some(Err(internal("scoped effect in checked file contract")))
                        }
                    })
            })
            .collect::<Result<Vec<_>, InternalError>>()?,
    })
}

/// 報告だけが読む原子の字面と出どころを、検査済みの宣言から取り出す。入口の許可の照合に
/// この情報は要らない（設計書 06-01「Non-executing inspection report for main」）。
pub(super) fn contract_atoms(
    checked: &CheckedProgram,
    contract: &FunctionContract,
) -> Result<Vec<ContractAtom>, InternalError> {
    let origins = checked
        .types
        .effective_effects
        .get(contract.binding)
        .map_or(&[][..], |effective| effective.origins.as_slice());
    let references = declared_references(checked, contract.binding);
    contract
        .bounds
        .0
        .iter()
        .map(|(name, scope)| {
            let id = contract
                .effects
                .iter()
                .find(|id| {
                    benitoite_core::types::builtin::effect_name(**id).as_deref()
                        == Some(name.as_str())
                })
                .ok_or_else(|| {
                    internal("declared atom without effect name in checked entry contract")
                })?;
            contract_atom(
                checked,
                origins,
                &references,
                name.clone(),
                scope.clone(),
                *id,
            )
        })
        .collect()
}

// 一原子の出どころを、型検査が残した元宣言の一覧から集める。型表の原子は元宣言の和なので、
// 出どころの無い原子は検査済みの表の不整合である。
fn contract_atom(
    checked: &CheckedProgram,
    origins: &[EffectOrigin],
    references: &[&EffectRef],
    name: String,
    scope: RangeExpr,
    id: BuiltinEffectId,
) -> Result<ContractAtom, InternalError> {
    let mut written = None;
    let mut found = Vec::new();
    for origin in origins {
        let adds = origin.effects.names.iter().any(|effect| {
            matches!(effect, EffectName::Builtin(other, ix) if *other == id && ix.range() == Some(&scope))
        });
        if !adds {
            continue;
        }
        let kind = if io_all_expansion(origin) {
            OriginKind::IoAll
        } else if origin.file {
            OriginKind::File
        } else {
            OriginKind::Uses
        };
        if kind != OriginKind::IoAll && written.is_none() {
            written = written_scope(checked, references, origin.span, &scope)?;
        }
        found.push(AtomOrigin {
            kind,
            location: origin.span,
        });
    }
    if found.is_empty() {
        return Err(internal(
            "declared atom without origin in checked entry contract",
        ));
    }
    Ok(ContractAtom {
        name,
        written,
        scope,
        origins: found,
    })
}

// 一つの効果の参照は原子を一つだけ加え、複数の原子を加えるのは IO.All の展開だけである
// （設計書 02-05「Declaration checks」）。名前の綴りは import の書き方で変わるので、展開の結果で判定する。
fn io_all_expansion(origin: &EffectOrigin) -> bool {
    origin.effects.names.len() > 1
        && origin.effects.names.iter().all(|effect| {
            matches!(effect, EffectName::Builtin(id, _)
                if BUILTIN_EFFECTS.get(usize::from(id.0)).is_some_and(|def| def.in_io_all))
        })
}

// 入口の関数の uses と、その関数を置いたファイルの単位の uses の効果の参照。
fn declared_references(checked: &CheckedProgram, binding: BindingId) -> Vec<&EffectRef> {
    checked
        .asts
        .iter()
        .filter_map(|module| {
            module.decls.iter().find_map(|top| {
                let Item::Fn(function) = &top.item else {
                    return None;
                };
                (checked.resolved.decls.get(function.id) == Some(&binding))
                    .then_some((module, function))
            })
        })
        .flat_map(|(module, function)| {
            module
                .file_uses
                .iter()
                .chain(&function.uses)
                .flat_map(|uses| &uses.effects)
        })
        .collect()
}

// 群の略記は原子ごとに同じ位置の参照へ分かれるので、位置と解決した範囲の両方で引く
// （設計書 06-01「Non-executing inspection report for main」）。
fn written_scope(
    checked: &CheckedProgram,
    references: &[&EffectRef],
    span: Span,
    scope: &RangeExpr,
) -> Result<Option<Vec<WrittenElement>>, InternalError> {
    let reference = references.iter().find(|reference| {
        reference.span == span && checked.resolved.scopes.get(reference.id) == Some(scope)
    });
    let range = match reference {
        Some(reference) => reference.scope.as_deref(),
        None if scope == &RangeExpr::TOP => None,
        None => return Err(internal("written scope missing from declared contract")),
    };
    range
        .map(|range| {
            range
                .selected()
                .iter()
                .map(|element| {
                    let quoted = match &element.kind {
                        ScopeArgKind::String(_) => true,
                        ScopeArgKind::Port(..) | ScopeArgKind::Name { .. } => false,
                        ScopeArgKind::Invalid => {
                            return Err(internal("invalid scope element in checked contract"));
                        }
                    };
                    Ok(WrittenElement {
                        span: element.span,
                        quoted,
                    })
                })
                .collect()
        })
        .transpose()
}

/// main の宣言と型表を照合する。実行前の上限の照合では shell の参照を調べない。
pub(super) fn main_contract(checked: &CheckedProgram) -> Result<FunctionContract, InternalError> {
    let main = checked
        .types
        .main
        .as_ref()
        .ok_or_else(|| internal("main missing from checked program"))?;
    let function = checked
        .asts
        .iter()
        .flat_map(|module| &module.decls)
        .find_map(|top| {
            let Item::Fn(function) = &top.item else {
                return None;
            };
            (checked.resolved.decls.get(function.id) == Some(&main.binding)).then_some(function)
        })
        .ok_or_else(|| internal("main declaration missing from checked program"))?;
    if function.name.text != "main" {
        return Err(internal("main binding does not name main"));
    }
    function_contract(
        checked,
        main.binding,
        &function.name.text,
        function.name.span,
    )
}

/// 通常の実行器が選んだテストと同じ束縛の宣言上限を取り出す。
pub(super) fn inspect_tests(
    checked: &CheckedProgram,
    tests: &[super::tools::test_runner::TestFn],
) -> Result<ProgramInspection, InternalError> {
    let tests = tests
        .iter()
        .map(|test| function_contract(checked, test.binding, &test.function, test.location))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ProgramInspection {
        tests,
        process_shell_reference: shell_reference(checked)?,
    })
}

pub(super) fn shell_reference(checked: &CheckedProgram) -> Result<ShellReference, InternalError> {
    // 索引の欠落とモジュールの未読を区別する。判定のために標準ソースを追加で読まない。
    let process_loaded = checked.modules.modules.iter().any(|module| {
        matches!(module.kind, ModuleKind::Prelude | ModuleKind::Stdlib)
            && module
                .name
                .0
                .iter()
                .map(String::as_str)
                .eq(["Benitoite", "IO", "Process"])
    });
    let reference = if process_loaded {
        let shell = checked
            .resolved
            .stdlib("Benitoite.IO.Process.shell")
            .ok_or_else(|| internal("shell binding missing from loaded IO.Process"))?;
        if checked
            .resolved
            .refs
            .iter()
            // 操作名にも同じ束縛が入るため、式の型を持つ参照に限る。
            // ハンドラの節の名前だけを式の参照に数えない（設計書 06-01「Non-executing inspection report for main」）。
            .any(|(node, binding)| {
                *binding == shell && checked.types.expr_types.get(node).is_some()
            })
        {
            ShellReference::Present
        } else {
            ShellReference::Absent
        }
    } else {
        ShellReference::Absent
    };
    Ok(reference)
}
