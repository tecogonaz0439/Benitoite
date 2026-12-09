//! 消去前の目標型から明示的な篩の検査を作る（設計書 02-06「Desugaring」）。

use super::*;
use crate::types::check_plan::{self, EnvBinding, EnvLocal, EnvSource};
use crate::types::refine::TermVar;

impl State<'_> {
    pub(super) fn is_refinement_check(&self, node: NodeId) -> bool {
        self.refinement_check_binding
            .is_some_and(|binding| self.resolved.refs.get(node).copied() == Some(binding))
    }

    #[inline(never)]
    pub(super) fn refinement_check(
        &mut self,
        n: &ast::NameExpr,
    ) -> Result<(CoreVal, Vec<CoreVal>), InternalError> {
        let args = self
            .types
            .type_args
            .get(n.id)
            .ok_or_else(|| error("refinement check has no type arguments"))?;
        let [TypeArg::Ty(_), TypeArg::Ty(target)] = args.tys.as_slice() else {
            return Err(error("refinement check has invalid type arguments"));
        };
        // Lean の checkAdmits（p = truth）と accepts の層が空の行。
        // 観測も環境も不要なため、通常の Ok の構成子を返す関数へ移す。
        if !matches!(target, Ty::Refined(_)) {
            return self.refinement_check_identity(n);
        }
        let locals = self
            .locals
            .iter()
            .enumerate()
            .map(|(index, (binding, var))| {
                Ok(EnvLocal {
                    binding: *binding,
                    hidden: u16::try_from(index)
                        .map_err(|_| error("too many refinement environment values"))?,
                    ty: var.ty.clone(),
                })
            })
            .collect::<Result<Vec<_>, InternalError>>()?;
        let type_params = self
            .scheme
            .type_params
            .iter()
            .map(|p| p.name.clone())
            .collect::<Vec<_>>();
        // 期待型は診断と同じ書式で表示する（設計書 03-06「Refinement」）。範囲変数は
        // 関数の宣言の名前で示す。節の範囲の変数の名前は型検査の本体の外に残らないので、
        // その変数は名前を引けない範囲変数の表示になる。
        let range_params = self
            .range_owner
            .map(|owner| self.resolved.range_param_names(owner))
            .unwrap_or_default();
        let names = crate::types::TyNames {
            bindings: &self.resolved.bindings,
            adts: &self.types.adts,
            effects: &self.types.effects,
            type_params: &type_params,
            effect_params: &self.scheme.effect_params,
            range_params: &range_params,
            clause_ranges: &[],
        };
        // 目標型は呼び出しの外の Γ で形成済みである。兄弟の引数の
        // スロットを捕捉せず、値を代入した型と外の局所だけから計画を作る。
        let mut plan = check_plan::build(
            target,
            self.types,
            true,
            target.show(&names),
            &EnvBinding::Locals(&locals),
        )
        .map_err(|failure| error(format!("refinement check plan: {failure:?}")))?
        .ok_or_else(|| error("refinement check target has no outer refinement"))?;
        let mut hidden = Vec::with_capacity(plan.env.len());
        for slot in &mut plan.env {
            let var = match slot.var {
                TermVar::Local(binding) => self.locals.get(&binding),
                TermVar::ArgSlot { .. } | TermVar::Bound(_) => {
                    return Err(error("refinement check environment is not local"));
                }
            }
            .ok_or_else(|| error("missing refinement check environment value"))?;
            // 計画が観測する変数だけを捕える。隠れた引数の番号はこの並びを指す。
            slot.source = EnvSource::Hidden(
                u16::try_from(hidden.len())
                    .map_err(|_| error("too many refinement environment values"))?,
            );
            hidden.push(variable(var, n.span));
        }
        let Ty::Fn(mut signature) = self.ty(n.id)? else {
            return Err(error("refinement check is not a function"));
        };
        if signature.params.len() != 1 || !signature.effects.is_empty() {
            return Err(error("refinement check signature mismatch"));
        }
        for (index, local) in hidden.iter().enumerate() {
            signature.params.push(local.ty.clone());
            signature.param_names.push(format!("%env{index}"));
        }
        let callee = value(
            ValKind::RefineCheck {
                plan: std::sync::Arc::new(plan),
            },
            Ty::Fn(signature),
            n.span,
        );
        Ok((callee, hidden))
    }

    #[inline(never)]
    fn refinement_check_identity(
        &mut self,
        n: &ast::NameExpr,
    ) -> Result<(CoreVal, Vec<CoreVal>), InternalError> {
        let Ty::Fn(signature) = self.ty(n.id)? else {
            return Err(error("refinement check is not a function"));
        };
        let [input] = signature.params.as_slice() else {
            return Err(error("refinement check signature mismatch"));
        };
        let (adt, tag) = self.std_ctor("Benitoite.Result.Ok")?;
        let Ty::Con(TyCon::Adt(result), tys, _) = &signature.ret else {
            return Err(error("refinement check result is not a data type"));
        };
        if *result != adt || tys.len() != 2 || !signature.effects.is_empty() {
            return Err(error("refinement check result signature mismatch"));
        }
        let param = self.var(Some("value".into()), input.clone())?;
        let body = returned(value(
            ValKind::Ctor {
                adt,
                tag,
                tys: tys.clone(),
                args: vec![variable(&param, n.span)],
            },
            signature.ret.clone(),
            n.span,
        ));
        let callee = value(
            ValKind::Lambda(Box::new(Lambda {
                id: self.body_id()?,
                params: vec![param],
                param_names: signature.param_names.clone(),
                body,
                span: n.span,
            })),
            Ty::Fn(signature),
            n.span,
        );
        Ok((callee, Vec::new()))
    }

    #[inline(never)]
    pub(super) fn refinement_check_lambda(
        &mut self,
        n: &ast::NameExpr,
    ) -> Result<Comp, InternalError> {
        let (callee, hidden) = self.refinement_check(n)?;
        let Ty::Fn(signature) = self.ty(n.id)? else {
            return Err(error("refinement check value is not a function"));
        };
        let param = self.var(
            Some("value".into()),
            signature
                .params
                .first()
                .cloned()
                .ok_or_else(|| error("refinement check has no parameter"))?,
        )?;
        let mut args = vec![variable(&param, n.span)];
        args.extend(hidden);
        let body = app(callee, vec![], args, n.span)?;
        let id = self.body_id()?;
        Ok(returned(value(
            ValKind::Lambda(Box::new(Lambda {
                id,
                params: vec![param],
                param_names: signature.param_names.clone(),
                body,
                span: n.span,
            })),
            Ty::Fn(signature),
            n.span,
        )))
    }
}
