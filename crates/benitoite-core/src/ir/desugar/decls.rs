//! モジュールの定義を宣言の順にまとめる（設計書 01-12「Modules」、02-06「Core IR」）。
use super::*;
use crate::modules::{ModuleInfo, ModuleKind};
use crate::typeck::TesterInfo;
use crate::types::{TyHead, TyNames};

/// 01-12「First-release extensions」のモジュール・型の別名・ドキュメントコメントの行。
/// 別名は型検査済みの型に現れず、コメントは実行の意味を持たない。
pub(super) fn program(
    modules: &ModuleTable,
    asts: &[Module],
    resolved: &ResolveOutput,
    types: &TypeckOutput,
) -> Result<CoreProgram, InternalError> {
    let mut out = Program {
        defs: vec![],
        impls: vec![],
        consts: vec![],
        ops: vec![],
        issuer_effects: vec![],
        adts: erase_adts(&types.adts),
        traits: types.traits.clone(),
        schemes: {
            let mut schemes = crate::base::BindingMap::new();
            for (binding, scheme) in types.decl_types.iter() {
                schemes.insert(binding, erase_scheme(scheme.clone()));
            }
            schemes
        },
        range_signatures: types.range_signatures.clone(),
        main: types.main.map(|m| m.binding),
        main_returns_result: types.main.is_some_and(|m| m.returns_result),
        body_count: 0,
    };
    for module in modules.iter() {
        let ast = asts
            .get(usize::try_from(module.id.0).map_err(|_| error("module index overflow"))?)
            .ok_or_else(|| error(format!("missing AST for {:?}", module.id)))?;
        for decl in &ast.decls {
            match &decl.item {
                // 届く範囲だけを型検査したときの、検査していない標準の本体は作らない。
                ast::Item::Fn(f) if types.skipped_bodies.contains(&f.id) => {}
                ast::Item::Impl(i) if types.skipped_bodies.contains(&i.id) => {}
                ast::Item::Fn(f) if f.body.is_some() => {
                    out.defs.push(definition(
                        module,
                        f,
                        DefKind::Fn,
                        None,
                        resolved,
                        types,
                        &mut out.body_count,
                    )?);
                }
                ast::Item::Fn(f) => {
                    let binding = resolved
                        .decls
                        .get(f.id)
                        .copied()
                        .ok_or_else(|| error("missing external declaration binding"))?;
                    if resolved.externals.get(binding).is_some() {
                        out.defs.push(definition(
                            module,
                            f,
                            DefKind::Fn,
                            None,
                            resolved,
                            types,
                            &mut out.body_count,
                        )?);
                    }
                }
                ast::Item::Data(_)
                | ast::Item::ExternalType(_)
                | ast::Item::Alias(_)
                | ast::Item::Trait(_)
                | ast::Item::Effect(_) => {}
                ast::Item::Record(r) => getters(module, r, resolved, types, &mut out)?,
                ast::Item::Const(c) => {
                    out.consts
                        .push(const_def(c, resolved, types, &mut out.body_count)?)
                }
                ast::Item::Impl(i) => out.impls.push(implementation(
                    module,
                    i,
                    resolved,
                    types,
                    &mut out.body_count,
                )?),
                ast::Item::Error(e) => return Err(error(format!("error item {:?}", e.id))),
            }
        }
    }
    // 参照の表の全件を判定の関数ごとに走査しないよう、参照された判定の関数を一度だけ集める。
    let referenced_testers: std::collections::BTreeSet<BindingId> = resolved
        .refs
        .iter()
        .filter_map(|(_, binding)| types.testers.get(*binding).map(|_| *binding))
        .collect();
    for (tester, info) in types.testers.iter() {
        // 判定の関数は、名前が参照されたときだけ IR の定義にする。宣言だけの
        // data に定義を増やすと、脱糖の出力を使う利用者に見えない関数が増える。
        if !referenced_testers.contains(&tester) {
            continue;
        }
        if let Some(scheme) = types.decl_types.get(tester).cloned() {
            out.schemes.insert(tester, erase_scheme(scheme));
        }
        out.defs.push(tester_definition(
            modules,
            resolved,
            types,
            tester,
            info,
            &mut out.body_count,
        )?);
    }
    for (_, effect) in types.effects.iter() {
        if !effect.issuers.is_empty() {
            out.issuer_effects.push(effect.name.clone());
        }
        for id in &effect.ops {
            let b = resolved
                .bindings
                .get(*id)
                .ok_or_else(|| error(format!("missing operation binding {id:?}")))?;
            let s = types
                .decl_types
                .get(*id)
                .ok_or_else(|| error(format!("missing operation scheme {id:?}")))?;
            let module = modules
                .get(b.module)
                .ok_or_else(|| error("missing operation module"))?;
            let prefix = match module.kind {
                ModuleKind::Entry
                | ModuleKind::User
                | ModuleKind::Package
                | ModuleKind::Config
                | ModuleKind::PackageConfig => effect.display_name.as_str(),
                ModuleKind::Prelude | ModuleKind::Stdlib => module
                    .name
                    .0
                    .last()
                    .ok_or_else(|| error("empty operation module path"))?,
            };
            out.ops.push(OpDef {
                failure: Some(*id) == resolved.stdlib("Benitoite.Failure.raise"),
                param_names: s.param_names.clone(),
                binding: *id,
                effect: effect.name.clone(),
                name: format!("{prefix}.{}", b.name),
                arity: number(s.class_constraints.len().saturating_add(s.params.len()))?,
                builtin: resolved.builtin_ops.get(*id).copied(),
            });
        }
    }
    Ok(out)
}

fn origin(module: &ModuleInfo, public: bool) -> DefOrigin {
    match module.kind {
        ModuleKind::Entry
        | ModuleKind::User
        | ModuleKind::Package
        | ModuleKind::Config
        | ModuleKind::PackageConfig => DefOrigin::User,
        ModuleKind::Prelude | ModuleKind::Stdlib => {
            if public {
                DefOrigin::StdlibPublic
            } else {
                DefOrigin::StdlibHelper
            }
        }
    }
}
fn name(module: &ModuleInfo, public: bool, name: &str) -> Result<String, InternalError> {
    Ok(match module.kind {
        ModuleKind::Entry => name.into(),
        ModuleKind::User | ModuleKind::Package | ModuleKind::Config | ModuleKind::PackageConfig => {
            format!("{}.{name}", module.name.dotted())
        }
        ModuleKind::Prelude | ModuleKind::Stdlib => {
            if public {
                format!(
                    "{}.{name}",
                    module
                        .name
                        .0
                        .last()
                        .ok_or_else(|| error("empty module path"))?
                )
            } else {
                name.into()
            }
        }
    })
}
fn dictionaries(state: &mut State<'_>) -> Result<(), InternalError> {
    for constraint in state
        .scheme
        .class_constraints
        .clone()
        .into_iter()
        .skip(state.impl_constraints)
    {
        let var = VarId(fresh(&mut state.vars)?);
        state.dict_params.push(DictParam { var, constraint });
    }
    Ok(())
}

/// 01-12「Top-level functions」。宣言の型から値の引数と辞書の引数を作る。
fn definition(
    module: &ModuleInfo,
    f: &ast::FnDecl,
    kind: DefKind,
    implementation: Option<(&str, usize)>,
    resolved: &ResolveOutput,
    types: &TypeckOutput,
    bodies: &mut u32,
) -> Result<CoreDef, InternalError> {
    let binding = resolved
        .decls
        .get(f.id)
        .copied()
        .ok_or_else(|| error(format!("missing decls for {:?}", f.id)))?;
    let scheme = erase_scheme(
        types
            .decl_types
            .get(binding)
            .cloned()
            .ok_or_else(|| error(format!("missing decl_types for {binding:?}")))?,
    );
    let mut state = State::new(resolved, types, bodies, scheme.clone());
    state.range_kinds = types
        .range_signatures
        .get(binding)
        .map(|signature| signature.kinds.clone())
        .unwrap_or_default();
    state.range_owner = Some(f.id);
    state.return_ty = Some(scheme.ret.clone());
    state.impl_constraints = implementation.map_or(0, |(_, count)| count);
    dictionaries(&mut state)?;
    let mut params = vec![];
    if f.params.len() != scheme.params.len() {
        return Err(error("function parameter count mismatch"));
    }
    for (p, ty) in f.params.iter().zip(&scheme.params) {
        params.push(state.local(p.id, Some(p.name.text.clone()), ty.clone())?);
    }
    let body = if let Some(body) = &f.body {
        state.block(body, Position::Tail)?
    } else {
        let spec = resolved
            .externals
            .get(binding)
            .and_then(|decl| decl.spec.as_ref())
            .ok_or_else(|| error("missing checked external function"))?;
        Comp {
            kind: CompKind::App {
                exit_report: None,
                func: value(
                    ValKind::External {
                        def: binding,
                        spec: std::sync::Arc::clone(spec),
                    },
                    scheme.fn_ty(),
                    f.span,
                ),
                dicts: vec![],
                args: params.iter().map(|p| variable(p, f.span)).collect(),
            },
            ty: scheme.ret.clone(),
            eff: scheme.effects.clone(),
            origin: f.span,
        }
    };
    let public = state.binding(binding)?.public;
    Ok(Def {
        param_names: scheme.param_names.clone(),
        binding,
        name: match implementation {
            Some((prefix, _)) => format!("{prefix}.{}", f.name.text),
            None => name(module, public, &f.name.text)?,
        },
        origin: origin(module, public || implementation.is_some()),
        kind,
        type_params: scheme.type_params.iter().map(|p| p.name.clone()).collect(),
        effect_params: scheme.effect_params,
        dict_params: state.dict_params,
        params,
        ret: scheme.ret,
        eff: scheme.effects,
        body,
        span: f.span,
        var_count: state.vars,
    })
}

/// スキームの引数・結果・失敗の型から篩を消す。脱糖が IR に書く型は
/// 静的な篩を持たない。
pub(super) fn erase_scheme(mut scheme: Scheme) -> Scheme {
    scheme.params = scheme.params.iter().map(Ty::erase_refinements).collect();
    scheme.ret = scheme.ret.erase_refinements();
    scheme.effects = crate::types::EffectSet {
        failures: scheme
            .effects
            .failures
            .iter()
            .map(Ty::erase_refinements)
            .collect(),
        names: scheme.effects.names.clone(),
        vars: scheme.effects.vars.clone(),
    };
    scheme
}

/// ADT の表の欄の型からも篩を消す。表は式や定義と同じ型を指すため、
/// 片方だけ消すと独立した検査器の比較が食い違う。
fn erase_adts(adts: &crate::types::AdtTable) -> crate::types::AdtTable {
    let mut out = crate::types::AdtTable::default();
    for (binding, adt) in adts.adts.iter() {
        let mut adt = adt.clone();
        for ctor in &mut adt.ctors {
            ctor.fields = ctor.fields.iter().map(Ty::erase_refinements).collect();
        }
        out.adts.insert(binding, adt);
    }
    out
}

/// 構成子ごとの生成判定関数の行。ソースを持たないので、引数の構成子を
/// 全ての構成子の腕で照合する本体をここで作る。
fn tester_definition(
    modules: &ModuleTable,
    resolved: &ResolveOutput,
    types: &TypeckOutput,
    tester: BindingId,
    info: &TesterInfo,
    bodies: &mut u32,
) -> Result<CoreDef, InternalError> {
    let scheme = erase_scheme(
        types
            .decl_types
            .get(tester)
            .cloned()
            .ok_or_else(|| error(format!("missing tester scheme for {tester:?}")))?,
    );
    let adt = types
        .adts
        .get(info.data)
        .ok_or_else(|| error("missing tester ADT"))?
        .clone();
    let module = resolved
        .bindings
        .get(tester)
        .and_then(|binding| modules.get(binding.module))
        .ok_or_else(|| error("missing tester module"))?;
    let tester_name = resolved
        .bindings
        .get(tester)
        .map(|binding| binding.name.clone())
        .ok_or_else(|| error("missing tester binding"))?;
    let public = resolved
        .bindings
        .get(tester)
        .is_some_and(|binding| binding.public);
    let span = resolved
        .bindings
        .get(tester)
        .and_then(|binding| binding.span)
        .or_else(|| {
            resolved
                .bindings
                .get(info.constructor)
                .and_then(|binding| binding.span)
        })
        .or_else(|| {
            resolved
                .bindings
                .get(info.data)
                .and_then(|binding| binding.span)
        })
        .ok_or_else(|| error("missing tester span"))?;
    let mut state = State::new(resolved, types, bodies, scheme.clone());
    let argument = state.var(
        scheme.param_names.first().cloned(),
        scheme
            .params
            .first()
            .cloned()
            .ok_or_else(|| error("tester has no parameter"))?,
    )?;
    let mut rows = Vec::new();
    let mut arms = Vec::new();
    for (index, ctor) in adt.ctors.iter().enumerate() {
        let pattern = CorePat::Ctor {
            adt: info.data,
            tag: ctor.tag,
            args: vec![CorePat::Wild; ctor.fields.len()],
        };
        rows.push(MatchRow {
            pattern,
            arm: number(index)?,
        });
        arms.push(MatchArm {
            vars: Vec::new(),
            guard: None,
            body: returned(value(
                ValKind::Const(Const::Bool(ctor.binding == info.constructor)),
                scheme.ret.clone(),
                span,
            )),
        });
    }
    let body = Comp {
        kind: CompKind::Match {
            scrutinee: variable(&argument, span),
            rows,
            arms,
        },
        ty: scheme.ret.clone(),
        eff: EffectSet::empty(),
        origin: span,
    };
    Ok(Def {
        param_names: scheme.param_names.clone(),
        binding: tester,
        name: format!("{}.{}", adt.name, tester_name),
        origin: origin(module, public),
        kind: DefKind::Fn,
        type_params: scheme.type_params.iter().map(|p| p.name.clone()).collect(),
        effect_params: scheme.effect_params,
        dict_params: vec![],
        params: vec![argument],
        ret: scheme.ret,
        eff: scheme.effects,
        body,
        span,
        var_count: state.vars,
    })
}

/// 01-12「Records」のフィールドを取り出す関数の行。
fn getters(
    module: &ModuleInfo,
    record: &ast::RecordDecl,
    resolved: &ResolveOutput,
    types: &TypeckOutput,
    out: &mut CoreProgram,
) -> Result<(), InternalError> {
    let adt = resolved
        .decls
        .get(record.id)
        .copied()
        .ok_or_else(|| error(format!("missing record decls for {:?}", record.id)))?;
    for (i, field) in record.fields.iter().enumerate() {
        let binding = resolved
            .decls
            .get(field.id)
            .copied()
            .ok_or_else(|| error(format!("missing field decls for {:?}", field.id)))?;
        let scheme = erase_scheme(
            types
                .decl_types
                .get(binding)
                .cloned()
                .ok_or_else(|| error(format!("missing field scheme for {binding:?}")))?,
        );
        let mut state = State::new(resolved, types, &mut out.body_count, scheme.clone());
        let r = state.var(
            None,
            scheme
                .params
                .first()
                .cloned()
                .ok_or_else(|| error("getter has no parameter"))?,
        )?;
        let z = state.var(None, scheme.ret.clone())?;
        let pattern = CorePat::Ctor {
            adt,
            tag: 0,
            args: record
                .fields
                .iter()
                .enumerate()
                .map(|(j, _)| {
                    if i == j {
                        CorePat::Var(z.id)
                    } else {
                        CorePat::Wild
                    }
                })
                .collect(),
        };
        let body = Comp {
            kind: CompKind::Match {
                scrutinee: variable(&r, field.span),
                rows: vec![MatchRow { pattern, arm: 0 }],
                arms: vec![MatchArm {
                    vars: vec![z.clone()],
                    guard: None,
                    body: returned(variable(&z, field.span)),
                }],
            },
            ty: scheme.ret.clone(),
            eff: EffectSet::empty(),
            origin: field.span,
        };
        let public = state.binding(binding)?.public;
        out.defs.push(Def {
            param_names: scheme.param_names.clone(),
            binding,
            name: name(
                module,
                public,
                &format!("{}.{}", record.name.text, field.name.text),
            )?,
            origin: origin(module, public),
            kind: DefKind::FieldGetter {
                record: adt,
                index: number(i)?,
            },
            type_params: scheme.type_params.iter().map(|p| p.name.clone()).collect(),
            effect_params: scheme.effect_params,
            dict_params: vec![],
            params: vec![r],
            ret: scheme.ret,
            eff: scheme.effects,
            body,
            span: field.span,
            var_count: state.vars,
        });
    }
    Ok(())
}

/// 01-12「Top-level constants」。計算と型検査済みの値を両方残す（設計書 02-06「Core IR」）。
fn const_def(
    c: &ast::ConstDecl,
    resolved: &ResolveOutput,
    types: &TypeckOutput,
    bodies: &mut u32,
) -> Result<ConstDef<Comp>, InternalError> {
    let binding = resolved
        .decls
        .get(c.id)
        .copied()
        .ok_or_else(|| error(format!("missing constant decls for {:?}", c.id)))?;
    let scheme = erase_scheme(
        types
            .decl_types
            .get(binding)
            .cloned()
            .ok_or_else(|| error(format!("missing constant scheme for {binding:?}")))?,
    );
    let mut state = State::new(resolved, types, bodies, scheme.clone());
    let body = state.expr(&c.value, Position::Other)?;
    Ok(ConstDef {
        binding,
        name: c.name.text.clone(),
        ty: scheme.ret,
        body,
        value: types
            .consts
            .get(binding)
            .cloned()
            .ok_or_else(|| error(format!("missing consts for {binding:?}")))?,
        span: c.span,
        var_count: state.vars,
    })
}

/// 01-12「Type classes」の実装の定義（D-Impl）。メソッドは型クラスの宣言の順にする。
fn implementation(
    module: &ModuleInfo,
    decl: &ast::ImplDecl,
    resolved: &ResolveOutput,
    types: &TypeckOutput,
    bodies: &mut u32,
) -> Result<ImplDef<Comp>, InternalError> {
    let info = types
        .impls
        .get(decl.id)
        .ok_or_else(|| error(format!("missing impls for {:?}", decl.id)))?;
    let type_params: Vec<_> = info.type_params.iter().map(|p| p.name.clone()).collect();
    let names = TyNames {
        bindings: &resolved.bindings,
        adts: &types.adts,
        effects: &types.effects,
        type_params: &type_params,
        effect_params: &[],
        range_params: &[],
        clause_ranges: &[],
    };
    let target = match &info.target {
        // IR の実装の対象にも篩を残さない。
        TypeArg::Ty(t) => t.erase_refinements().show(&names),
        TypeArg::Head(TyHead::Param(i)) => type_params
            .get(usize::try_from(*i).map_err(|_| error("type parameter overflow"))?)
            .cloned()
            .ok_or_else(|| error("missing constructor parameter"))?,
        TypeArg::Head(TyHead::Con(TyCon::Adt(a))) => types
            .adts
            .get(*a)
            .ok_or_else(|| error("missing target ADT"))?
            .name
            .clone(),
        TypeArg::Head(TyHead::Con(TyCon::External(id))) => Ty::Con(
            TyCon::External(*id),
            vec![],
            crate::types::builtin::RangeIndex::TOP,
        )
        .show(&names),
        TypeArg::Head(TyHead::Con(TyCon::Builtin(b))) => basic(*b).show(&names),
    };
    let class = types
        .traits
        .get(info.class)
        .ok_or_else(|| error("missing implementation class"))?;
    let name = format!("{}[{target}]", class.name);
    let scheme = Scheme {
        no_fail: vec![],
        param_names: Vec::new(),
        type_params: info.type_params.clone(),
        class_constraints: info.class_constraints.clone(),
        effect_params: vec![],
        params: vec![],
        ret: basic(BuiltinTypeId::UNIT),
        effects: EffectSet::empty(),
        wrote_io_all: false,
    };
    let mut state = State::new(resolved, types, bodies, scheme);
    state.impl_head = true;
    state.impl_constraints = info.class_constraints.len();
    let supers = info
        .supers
        .iter()
        .map(|d| state.dict(d, decl.span))
        .collect::<Result<_, _>>()?;
    let mut methods = vec![];
    for (index, binding) in info.methods.iter().enumerate() {
        let f = decl
            .fns
            .iter()
            .find(|f| resolved.decls.get(f.decl.id) == Some(binding))
            .ok_or_else(|| error(format!("missing implementation method {binding:?}")))?;
        methods.push(definition(
            module,
            &f.decl,
            DefKind::Method {
                impl_decl: decl.id,
                index: number(index)?,
            },
            Some((&name, info.class_constraints.len())),
            resolved,
            types,
            state.bodies,
        )?);
    }
    Ok(ImplDef {
        impl_decl: decl.id,
        class: info.class,
        name,
        origin: origin(module, true),
        type_params,
        target: info.target.clone(),
        dict_params: info.class_constraints.clone(),
        ranges: info.ranges.clone(),
        supers,
        methods,
        span: decl.span,
    })
}
