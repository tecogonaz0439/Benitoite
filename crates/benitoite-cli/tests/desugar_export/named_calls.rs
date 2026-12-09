//! 名前と位置を保持する呼び出しの交換（設計書 07-04「Tools and locations」）。
use super::*;
use benitoite_core::typeck::CallPlan;

/// ソース順の引数を保ち、対応表を交換形式の必須欄へ写す。
/// 穴付きの args は expr/hole、通常の args は式そのものである。
pub fn call_fields(
    callee: Value,
    labels: Vec<Option<String>>,
    mut args: Vec<Value>,
    plan: &CallPlan,
    names: &[String],
    partial: Option<(Value, Value)>,
) -> Result<Value, String> {
    let arity = usize::try_from(plan.arity).required("call arity")?;
    require_eq!(names.len(), arity);
    require_eq!(names.iter().collect::<BTreeSet<_>>().len(), names.len());
    require_eq!(labels.len(), args.len());
    require_eq!(plan.source_to_param.len(), args.len());
    let mut occupied = BTreeSet::new();
    if plan.inserted_first {
        require!(plan.arity > 0, "inserted argument in zero-arity call");
        occupied.insert(0);
    }
    for position in &plan.source_to_param {
        require!(*position < plan.arity, "argument outside call arity");
        require!(occupied.insert(*position), "duplicate argument position");
    }
    require_eq!(occupied.len(), arity);
    if let Some((ret, eff)) = partial {
        require!(
            !plan.inserted_first,
            "partial calls do not insert an argument"
        );
        require_eq!(
            args.iter().filter(|a| a.get("hole").is_some()).count(),
            plan.hole_names.len()
        );
        let mut holes = Vec::new();
        for (arg, index) in args.iter().zip(&plan.source_to_param) {
            if arg.get("hole").is_some() {
                let position = usize::try_from(*index).required("hole position")?;
                holes.push(names.get(position).required("hole parameter name")?.clone());
            }
        }
        require_eq!(holes, plan.hole_names);
        for ((arg, label), position) in args.iter_mut().zip(labels).zip(&plan.source_to_param) {
            let field = if arg.get("hole").is_some() {
                "hole"
            } else {
                "expr"
            };
            let argument = arg.get_mut(field).required("partial call argument")?;
            set_json_field(argument, "label", json!(label))?;
            set_json_field(argument, "position", json!(position))?;
        }
        Ok(tagged(
            "partialCall",
            json!({"callee":callee,"names":names,"args":args,"ret":ret,"eff":eff}),
        ))
    } else {
        require!(
            plan.hole_names.is_empty(),
            "unexpected holes in complete call"
        );
        Ok(tagged(
            "call",
            json!({"callee":callee,"labels":labels,"positions":plan.source_to_param,"args":args}),
        ))
    }
}

fn placeholder(arg: &a::Arg) -> Option<&a::PlaceholderArg> {
    match arg {
        a::Arg::Placeholder(p) => Some(p),
        a::Arg::Named(a) => match &a.value {
            a::ArgValue::Placeholder(p) => Some(p),
            a::ArgValue::Expr(_) => None,
        },
        a::Arg::Expr(_) => None,
    }
}

impl Surface<'_> {
    pub(super) fn named_call(
        &mut self,
        v: &a::CallExpr,
        env: &[SurfaceSlot],
        ctor: Option<(String, NodeId, BindingId)>,
    ) -> Result<Value, String> {
        let plan = self
            .p
            .types
            .call_plans
            .get(v.id)
            .required("named call plan")?
            .clone();
        let holes = v.args.iter().any(|a| placeholder(a).is_some());
        let saved_ret = self.return_ty.clone();
        let saved_declared_result = if holes {
            self.declared_result.take()
        } else {
            None
        };
        // 穴から作るラムダは外側のラムダの引数の数を使わない。
        let saved_inferred = if holes {
            self.refinement_context.inferred_result_parameters.take()
        } else {
            None
        };
        let partial_fn = if holes {
            let Ty::Fn(f) = self
                .p
                .types
                .expr_types
                .get(v.id)
                .required("exchange named_call")?
                .base()
            else {
                return Err("partial call has no function type".to_owned());
            };
            require_eq!(f.param_names.len(), f.params.len());
            require_eq!(f.param_names, plan.hole_names);
            self.return_ty = Some(f.ret.clone());
            Some(f)
        } else {
            None
        };
        // 頭・穴・構成子の型引数・穴のある結果の型は、引数の呼び出しの依存列（ArgSlot）を
        // 持ちうる。引数の式を先に書き出して呼び出しの閉じ方を登録し、その後に型を出す
        // （設計書 07-04「Correspondence with 01-12」）。
        let mut labels = vec![];
        let mut written = Vec::new();
        for argument in &v.args {
            let expression = match argument {
                a::Arg::Named(argument) => {
                    labels.push(Some(argument.name.text.clone()));
                    match &argument.value {
                        a::ArgValue::Expr(expression) => Some(expression),
                        a::ArgValue::Placeholder(_) => None,
                    }
                }
                a::Arg::Expr(expression) => {
                    labels.push(None);
                    Some(expression)
                }
                a::Arg::Placeholder(_) => {
                    labels.push(None);
                    None
                }
            };
            if let Some(expression) = expression {
                let inner = self.expr(expression, env)?;
                let value = if holes {
                    tagged("expr", json!({"inner":inner}))
                } else {
                    inner
                };
                written.push(Some(value));
            } else {
                written.push(None);
            }
        }
        let mut args = Vec::new();
        for (arg, value) in v.args.iter().zip(written) {
            args.push(match (placeholder(arg), value) {
                (Some(p), None) => tagged("hole", json!({"ty":self.node_ty(p.id)?})),
                (None, Some(inner)) => inner,
                _ => return Err("partial argument differs from call plan".to_owned()),
            });
        }
        let partial = if let Some(f) = partial_fn {
            let effects = self
                .p
                .types
                .lambda_effects
                .get(v.id)
                .required("partial call effects")?;
            Some((self.ty(&f.ret)?, self.eff(effects)?))
        } else {
            None
        };
        let (callee, ctor) = if let Some((name, head, binding)) = ctor {
            self.node_ty(v.callee.id())?;
            let (tys, _) = self.targs(head, binding)?;
            (json!("unit"), Some((name, tys)))
        } else if matches!(v.callee.as_ref(), a::Expr::Name(_)) {
            // 呼び出しの鍵を使うのは直接の名前だけ。間接 callee の内部へ外側の具体化を渡さない。
            let saved_call = self.range_call.replace(v.id);
            let callee = self.expr(&v.callee, env)?;
            self.range_call = saved_call;
            (callee, None)
        } else {
            (self.expr(&v.callee, env)?, None)
        };
        self.return_ty = saved_ret;
        if holes {
            self.declared_result = saved_declared_result;
            self.refinement_context.inferred_result_parameters = saved_inferred;
        }
        let Ty::Fn(f) = self
            .p
            .types
            .expr_types
            .get(v.callee.id())
            .required("exchange named_call")?
            .base()
        else {
            return Err("callee has no function type".to_owned());
        };
        require_eq!(f.param_names.len(), f.params.len());
        let call = call_fields(callee, labels, args, &plan, &f.param_names, partial)?;
        Ok(if let Some((name, tys)) = ctor {
            require!(
                v.args.iter().all(|a| !matches!(a, a::Arg::Named(_))),
                "named constructor argument"
            );
            require_eq!(
                plan.source_to_param,
                (u32::from(plan.inserted_first)..plan.arity).collect::<Vec<_>>()
            );
            let field = if holes { "partialCall" } else { "call" };
            tagged(
                if holes { "partialCon" } else { "conCall" },
                json!({"name":name,"tys":tys,"args":json_field(json_field(&call, field)?, "args")?}),
            )
        } else {
            call
        })
    }
}
