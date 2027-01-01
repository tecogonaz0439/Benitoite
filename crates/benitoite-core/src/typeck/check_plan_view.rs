//! 型検査が保存した宣言型を、篩の検査の計画へ渡す
//! （設計書 02-05「Output」）。

use super::TypeckOutput;
use crate::base::BindingId;
use crate::types::{AdtDef, CtorDef, Ty, check_plan::DeclaredTypes};

impl DeclaredTypes for TypeckOutput {
    fn adt(&self, binding: BindingId) -> Option<&AdtDef> {
        self.adts.get(binding)
    }

    fn ctor_fields<'s>(&'s self, adt: &'s AdtDef, ctor: &'s CtorDef) -> &'s [Ty] {
        // data の欄の頂上の篩は別の表に残る。record ではそれを全体の述語へ
        // 移しているため、裸の record の構成子へ戻してはならない
        // （Lean の RecordDecl.conDecl と fieldBase）。
        if adt.record.is_none()
            && let Some(fields) = self.record_field_types.get(ctor.binding)
        {
            return &fields.types;
        }
        &ctor.fields
    }
}

#[cfg(test)]
mod tests {
    // 試験の失敗は panic で表す（AGENTS.md「実装の規約」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]
    use super::*;
    use crate::resolve::ResolveOutput;
    use crate::types::builtin::{BuiltinTypeId as B, RangeIndex};
    use crate::types::check_plan::{
        self, CheckId, CheckNode, EnvBinding, EnvLocal, EnvSource, RefineCheckPlan,
    };
    use crate::types::refine::{BinderName, Measure, Pred, Sort, Term, TermVar};
    use crate::types::{TyCon, TypeArg};

    fn checked(source: &str) -> (ResolveOutput, TypeckOutput) {
        let (load, resolved, mut out, diagnostics) =
            super::super::test_support::check_files(&[("main.bnt", source)], false);
        assert!(diagnostics.is_empty(), "{diagnostics:#?}");
        // 標準ライブラリの本体も篩を持つ型引数を残すので、目標型は利用者の本体の
        // 呼び出しの型引数だけから読む（設計書 02-05「Generating refinement obligations」）。
        let mut user = std::collections::BTreeSet::new();
        for (module, ast) in load.modules.iter().zip(&load.asts) {
            if matches!(
                module.kind,
                crate::modules::ModuleKind::Prelude | crate::modules::ModuleKind::Stdlib
            ) {
                continue;
            }
            for decl in &ast.decls {
                if let crate::syntax::ast::Item::Fn(f) = &decl.item
                    && let Some(body) = &f.body
                {
                    super::super::consts::visit_block(body, &mut |e| {
                        user.insert(e.id());
                    });
                }
            }
        }
        let standard: Vec<_> = out
            .type_args
            .iter()
            .map(|(node, _)| node)
            .filter(|node| !user.contains(node))
            .collect();
        for node in standard {
            out.type_args.remove(node);
        }
        (resolved, out)
    }
    fn node(p: &RefineCheckPlan, id: CheckId) -> &CheckNode {
        &p.nodes[usize::try_from(id.0).unwrap()]
    }
    fn build(
        ty: &Ty,
        out: &TypeckOutput,
        outer: bool,
        env: &EnvBinding<'_>,
    ) -> Option<RefineCheckPlan> {
        check_plan::build(ty, out, outer, "expected".into(), env).unwrap()
    }
    fn nominal(out: &TypeckOutput, name: &str, args: Vec<Ty>) -> Ty {
        let binding = out
            .adts
            .adts
            .iter()
            .find(|(_, d)| d.name == name)
            .unwrap()
            .0;
        Ty::Con(TyCon::Adt(binding), args, RangeIndex::TOP)
    }
    fn layer_count(p: &RefineCheckPlan) -> usize {
        p.nodes
            .iter()
            .filter(|n| matches!(n, CheckNode::Refined { .. }))
            .count()
    }
    fn length_bound(var: TermVar) -> Ty {
        Ty::refined(
            Ty::Con(TyCon::Builtin(B::INTEGER), vec![], RangeIndex::TOP),
            BinderName("x".into()),
            Pred::Lt(
                Term::Var(TermVar::Bound(0)),
                Term::Measure(Measure::ListLength, Box::new(Term::Var(var))),
            ),
        )
    }
    fn assert_list_data(p: &RefineCheckPlan, shape: CheckId, binding: BindingId) {
        let CheckNode::List(element) = node(p, shape) else {
            panic!("list")
        };
        let CheckNode::Data { decl, .. } = node(p, *element) else {
            panic!("data")
        };
        assert_eq!(p.decls[usize::try_from(decl.0).unwrap()].adt, binding);
    }
    fn goal(out: &TypeckOutput) -> &Ty {
        let goals: Vec<_> = out
            .type_args
            .iter()
            .flat_map(|(_, args)| &args.tys)
            .filter_map(|arg| match arg {
                TypeArg::Ty(ty @ Ty::Refined(_)) => Some(ty),
                TypeArg::Ty(_) | TypeArg::Head(_) => None,
            })
            .collect();
        assert_eq!(goals.len(), 1, "{goals:#?}");
        goals[0]
    }
    fn local(resolved: &ResolveOutput, out: &TypeckOutput, name: &str, hidden: u16) -> EnvLocal {
        let (binding, ty) = out
            .expr_types
            .iter()
            .find_map(|(node, ty)| {
                let id = *resolved.refs.get(node)?;
                (resolved.bindings.get(id)?.name == name).then_some((id, ty.clone()))
            })
            .unwrap_or_else(|| panic!("local {name}"));
        EnvLocal {
            binding,
            ty,
            hidden,
        }
    }

    #[test]
    fn data_field_refinement_reaches_plan_from_source() {
        let (_, out) = checked(
            "data Box\n Box(refinement(v: Integer) where 0 < v)\nend data\nfunction f(box: Box) -> Unit\n ()\nend function",
        );
        let ty = nominal(&out, "Box", vec![]);
        let Ty::Con(TyCon::Adt(binding), ..) = ty else {
            panic!("adt")
        };
        let adt = out.adts.get(binding).unwrap();
        assert!(!matches!(adt.ctors[0].fields[0], Ty::Refined(_)));
        // Lean: E_ConCall / externalCheckFields。受理: 構成子の宣言の表から欄の述語を戻す。
        let p = build(&ty, &out, false, &EnvBinding::Locals(&[])).unwrap();
        assert_eq!(layer_count(&p), 1);
        let field = p.decls[0].ctors[0].fields[0];
        let CheckNode::Refined { layer, .. } = node(&p, field) else {
            panic!("field layer")
        };
        assert_eq!(
            layer.pred,
            Pred::Lt(Term::Integer(0), Term::Var(TermVar::Bound(0)))
        );
        // Lean: RefinementCheck.accepts。拒否: 欄だけの篩では外側だけの計画を作らない。
        assert!(build(&ty, &out, true, &EnvBinding::Locals(&[])).is_none());
    }

    #[test]
    fn record_top_field_refinement_follows_lean_condecl() {
        let (_, out) = checked(
            "record Span\n start: refinement(v: Integer) where 0 < v\n stop: refinement(v: Integer) where start <= v\n items: List[refinement(v: Integer) where 0 < v]\nend record\ntype ValidSpan = refinement(s: Span) where Span.start(s) <= Span.stop(s)\nrecord Flat\n value: refinement(v: Integer) where 0 < v\nend record\nfunction f(raw: Span, valid: ValidSpan) -> Unit\n ()\nend function",
        );
        let scheme = out
            .decl_types
            .iter()
            .map(|(_, s)| s)
            .find(|s| s.param_names == ["raw", "valid"])
            .unwrap();
        let Ty::Con(TyCon::Adt(span), ..) = &scheme.params[0] else {
            panic!("span")
        };
        assert!(out.record_refinements.get(*span).is_some());
        let env = EnvBinding::Locals(&[]);
        // Lean: RecordDecl.conDecl / fieldBase。拒否: 欄の頂上の篩と全体の篩を裸の record へ戻さない。
        let p = build(&scheme.params[0], &out, false, &env).unwrap();
        assert_eq!(layer_count(&p), 1);
        let fields = &p.decls[0].ctors[0].fields;
        assert_eq!(node(&p, fields[0]), &CheckNode::Scalar(Sort::Integer));
        assert_eq!(node(&p, fields[1]), &CheckNode::Scalar(Sort::Integer));
        // Lean: fieldBase は内側を消さない / externalCheck.list。受理: List の要素の篩。
        let CheckNode::List(element) = node(&p, fields[2]) else {
            panic!("list")
        };
        assert!(matches!(node(&p, *element), CheckNode::Refined { .. }));
        // Lean: externalCheck.refined。受理: 別名の外側の層と欄の内側の層。
        let p = build(&scheme.params[1], &out, false, &env).unwrap();
        assert_eq!(layer_count(&p), 2);
        assert!(matches!(node(&p, p.root), CheckNode::Refined { .. }));
        // Lean: RefinementCheck.accepts。外側だけでは欄の内側の層を検査しない。
        let p = build(&scheme.params[1], &out, true, &env).unwrap();
        assert_eq!(layer_count(&p), 1);
        assert_eq!(p.decls.len(), 1);
        // Lean: RecordDecl.conDecl。拒否: 頂上の篩しかない裸の record は検査不要。
        assert!(build(&nominal(&out, "Flat", vec![]), &out, false, &env).is_none());
    }

    #[test]
    fn environment_shapes_follow_variable_types() {
        let (resolved, out) = checked(
            "data Shape\n Point(Integer)\nend data\ndata Box\n Box(Integer)\nend data\nfunction f(xs: List[Shape]) -> Unit\n bind _ <- List.length(xs)\n ()\nend function\nfunction g(xs: List[Box]) -> Unit\n ()\nend function",
        );
        let xs = local(&resolved, &out, "xs", 0);
        let locals = [xs];
        // Lean: Val.toTerm?.list / Val.toTerm?.con。受理: 局所の宣言型に従う data の観測。
        let p = build(
            &length_bound(TermVar::Local(locals[0].binding)),
            &out,
            true,
            &EnvBinding::Locals(&locals),
        )
        .unwrap();
        let Ty::Con(TyCon::Adt(shape), ..) = nominal(&out, "Shape", vec![]) else {
            panic!("shape")
        };
        assert_list_data(&p, p.env[0].shape, shape);
        assert_eq!(p.env[0].source, EnvSource::Hidden(0));
        // Lean: Val.toTerm?.con / Pred.open。受理: 外部引数の宣言型に従う別の data の観測。
        let box_type = nominal(&out, "Box", vec![]);
        let Ty::Con(TyCon::Adt(box_binding), ..) = box_type else {
            panic!("box")
        };
        let params = [Ty::Con(
            TyCon::Builtin(B::LIST),
            vec![box_type],
            RangeIndex::TOP,
        )];
        let p = build(
            &length_bound(TermVar::Bound(1)),
            &out,
            false,
            &EnvBinding::ExternalParams(&params),
        )
        .unwrap();
        assert_list_data(&p, p.env[0].shape, box_binding);
        assert_eq!(p.env[0].source, EnvSource::ExternalArgument(0));
        // Lean: Γ.Readable。拒否: 形だけがあっても対応する変数が無ければ失敗する。
        assert!(matches!(
            check_plan::build(
                &length_bound(TermVar::Local(locals[0].binding)),
                &out,
                true,
                String::new(),
                &EnvBinding::Locals(&[])
            ),
            Err(check_plan::PlanError::UnboundVariable(_))
        ));
    }

    #[test]
    fn function_type_parameter_is_unobserved() {
        // 実在する多相の呼び出しの型引数から、消去前の目標型を読む。
        // 実行の組み込みへ接続する前でも、型検査の出力の境界で観測の計画を検査できる。
        let (resolved, out) = checked(
            "data Box[T]\n Box(T)\nend data\nfunction f[T](xs: List[T], n: Integer, b: Box[T]) -> Unit\n bind _ <- List.length(xs)\n bind _ <- Box.isBox(b)\n bind _: Option[refinement(x: Integer) where x < List.length(xs) and Box.isBox(b)] <- List.head(xs: [])\n ()\nend function",
        );
        let locals = [
            local(&resolved, &out, "xs", 0),
            local(&resolved, &out, "b", 1),
        ];
        let p = build(goal(&out), &out, true, &EnvBinding::Locals(&locals)).unwrap();
        // Lean: Ty.sort?.tvar / Observation.measure.listLength。受理: List(Unobserved) の長さ。
        let xs = p
            .env
            .iter()
            .find(|e| e.source == EnvSource::Hidden(0))
            .unwrap();
        let CheckNode::List(element) = node(&p, xs.shape) else {
            panic!("list")
        };
        assert_eq!(node(&p, *element), &CheckNode::Unobserved);
        // Lean: FieldRef.Declared / Val.toTermSlots。受理: data の具体化は Unobserved を保持。
        let b = p
            .env
            .iter()
            .find(|e| e.source == EnvSource::Hidden(1))
            .unwrap();
        let CheckNode::Data { decl, args } = node(&p, b.shape) else {
            panic!("data")
        };
        assert_eq!(args.len(), 1);
        assert_eq!(node(&p, args[0]), &CheckNode::Unobserved);
        assert_eq!(
            node(
                &p,
                p.decls[usize::try_from(decl.0).unwrap()].ctors[0].fields[0]
            ),
            &CheckNode::Param(0)
        );
        // Lean: FieldRef.Declared の HasSort。拒否: 表層では型パラメータの欄を整数として観測できない。
        let (_, _, _, diagnostics) = super::super::test_support::check_files(
            &[(
                "main.bnt",
                "record Box[T]\n value: T\nend record\nfunction f[T](b: Box[T], q: refinement(x: Integer) where x < Box.value(b)) -> Unit\n ()\nend function",
            )],
            false,
        );
        assert_eq!(diagnostics.len(), 1, "{diagnostics:#?}");
        assert_eq!(diagnostics[0].code, Some(crate::diag::DiagCode::E0469));
    }

    #[test]
    fn rigid_and_applied_types_are_unobserved() {
        let rows = [
            // Lean: Ty.sort?.tvar。操作の節では剛な型変数である。
            (
                "rigid",
                "effect Source\n function take[A](xs: List[A]) -> Unit\nend effect\nfunction f() -> Unit\n handle take(xs: [1]) with\n case take(xs) ->\n  bind _ <- List.length(xs)\n  bind _: Option[refinement(x: Integer) where x < List.length(xs)] <- List.head(xs: [])\n  resume(())\n end handle\nend function",
            ),
            // Lean: Ty.sort?.tapp。高カインドの型変数の適用である。
            (
                "applied",
                "function f[F[_]](xs: List[F[Integer]]) -> Unit\n bind _ <- List.length(xs)\n bind _: Option[refinement(x: Integer) where x < List.length(xs)] <- List.head(xs: [])\n ()\nend function",
            ),
        ];
        for (label, source) in rows {
            let (resolved, out) = checked(source);
            let locals = [local(&resolved, &out, "xs", 0)];
            let Ty::Con(_, args, _) = &locals[0].ty else {
                panic!("list type")
            };
            if label == "rigid" {
                assert!(matches!(args[0], Ty::Rigid { .. }));
            } else {
                assert!(matches!(args[0], Ty::App(..)));
            }
            let p = build(goal(&out), &out, true, &EnvBinding::Locals(&locals)).unwrap();
            let CheckNode::List(element) = node(&p, p.env[0].shape) else {
                panic!("list")
            };
            assert_eq!(node(&p, *element), &CheckNode::Unobserved, "{label}");
            // Lean: Γ.Readable。拒否: 同じ目標型でも環境を省けない。
            assert!(matches!(
                check_plan::build(
                    goal(&out),
                    &out,
                    true,
                    String::new(),
                    &EnvBinding::Locals(&[])
                ),
                Err(check_plan::PlanError::UnboundVariable(_))
            ));
        }
    }
}
