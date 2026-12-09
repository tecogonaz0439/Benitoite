//! 表層の書き出しで、型検査の束縛を証明書の交換形式へ写す。
use super::{Image, MappingError, RefinementScope, Surface, error, integer, sort};
use benitoite_core::proof::certificate::CertificateTree;
use benitoite_core::proof::steps::Action;
use benitoite_core::types::refine::{ConName, Pred, Sort, Term};
use serde_json::{Map, Value, json};

#[path = "certificate_json.rs"]
mod wire;

struct SurfaceSyntax<'a, 'p, 's> {
    surface: &'a mut Surface<'p>,
    scope: &'a RefinementScope<'s>,
}

impl wire::Syntax for SurfaceSyntax<'_, '_, '_> {
    fn predicate(&mut self, predicate: &Pred, under_hole: bool) -> Result<Value, String> {
        let depth = if under_hole {
            self.scope
                .depth
                .checked_add(1)
                .ok_or_else(|| String::from("logic substitution scope overflow"))?
        } else {
            self.scope.depth
        };
        let scope = RefinementScope {
            env: self.scope.env,
            depth,
        };
        self.surface
            .predicate(predicate, &scope)
            .and_then(kept)
            .map_err(|e| e.0)
    }

    fn term(&mut self, term: &Term) -> Result<Value, String> {
        self.surface
            .term(term, self.scope)
            .and_then(kept)
            .map_err(|e| e.0)
    }

    fn constructor(&self, constructor: &ConName) -> Result<String, String> {
        self.surface.constructor(constructor).map_err(|e| e.0)
    }

    fn sort(&self, value: &Sort) -> Value {
        sort(value)
    }

    fn integer(&self, value: i128) -> Value {
        integer(value)
    }
}

impl Surface<'_> {
    pub(crate) fn logic_certificate(
        &mut self,
        scope: &RefinementScope<'_>,
        path: &[u32],
        index: u32,
        tree: &CertificateTree,
        actions: &[Action],
    ) -> Result<Value, MappingError> {
        let syntax = &mut SurfaceSyntax {
            surface: self,
            scope,
        };
        let certificate = wire::certificate_tree(syntax, tree).map_err(MappingError)?;
        Ok(Value::Object(Map::from_iter([
            ("path".to_owned(), json!(path)),
            ("index".to_owned(), json!(index)),
            ("certificate".to_owned(), certificate),
            (
                "actions".to_owned(),
                Value::Array(actions.iter().map(wire::action).collect()),
            ),
        ])))
    }
}

fn kept(image: Image) -> Result<Value, MappingError> {
    match image {
        Image::Kept(value) => Ok(value),
        Image::Dropped => Err(error("unmappable logic certificate term or predicate")),
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{Document, to_vec};
    use super::*;
    use benitoite_core::proof::certificate::{
        BuiltinLemma, CertIx, CertificateNode, EqIx, EqNode, EqualityMode, Linear, LinearStep,
        PreparedLeaf, RefIx, RefutationNode,
    };
    use benitoite_core::proof::kernel::check_certificate;
    use benitoite_core::proof::steps::{ActionLog, NoRecord, with_meter};
    use benitoite_core::proof::steps::{Cleanup, Operation, Phase};
    use benitoite_core::resolve::BindingKind;
    use benitoite_core::types::refine::{Pred, Term, TermVar};

    fn tree(
        refutations: Vec<RefutationNode>,
        certificates: Vec<CertificateNode>,
        equalities: Vec<EqNode>,
        root: CertIx,
    ) -> CertificateTree {
        with_meter(100_000, NoRecord, |meter| {
            CertificateTree::from_parts(refutations, certificates, equalities, root, meter)
        })
        .0
        .unwrap()
        .unwrap()
    }

    #[test]
    fn export_logic_certificate_encodings() {
        let program = super::super::checked();
        let mut surface = Surface::new(&program, None, Vec::new());
        let scope = RefinementScope { env: &[], depth: 0 };

        let leaf = tree(
            vec![],
            vec![CertificateNode::Leaf(Box::new(PreparedLeaf {
                predicate: Pred::True,
                lemma: BuiltinLemma::Closed,
                arguments: vec![],
                references: vec![],
            }))],
            vec![],
            CertIx(0),
        );
        let ((), usage, log) = with_meter(3, ActionLog::default(), |meter| {
            let ticket = meter.create(Cleanup::Body).unwrap();
            meter
                .work(Phase::CheckCertificate, Operation::CompareWord)
                .unwrap();
            meter.destroy(ticket).unwrap();
        });
        assert_eq!(usage.used, 3);

        let big = i128::MAX;
        let x = || Term::Var(TermVar::Bound(0));
        let premise = Pred::Le(Term::Scale(big, Box::new(x())), Term::Integer(1 - big));
        let goal = Pred::Le(x(), Term::Integer(-1));
        let linear = |coefficients, bound| Linear {
            coefficients,
            bound,
        };
        let line = tree(
            vec![
                RefutationNode::CloseLinear(4),
                RefutationNode::Derive(
                    LinearStep::Combine {
                        terms: vec![(3, 1), (1, 1)],
                        expected: linear(vec![0, 0], -1),
                    },
                    RefIx(0),
                ),
                RefutationNode::Derive(
                    LinearStep::Round {
                        source: 2,
                        divisor: big,
                        expected: linear(vec![1, 0], -1),
                    },
                    RefIx(1),
                ),
                RefutationNode::Derive(
                    LinearStep::Combine {
                        terms: vec![(0, 1)],
                        expected: linear(vec![big, 0], 1 - big),
                    },
                    RefIx(2),
                ),
                RefutationNode::Consume(RefIx(3)),
                RefutationNode::Consume(RefIx(4)),
                RefutationNode::Consume(RefIx(5)),
            ],
            vec![CertificateNode::Refute(RefIx(6))],
            vec![],
            CertIx(0),
        );

        // 右枝だけに連言があるため、左右を交換した証明書では consume が失敗する。
        let branch_premise = Pred::Or(
            Box::new(Pred::True),
            Box::new(Pred::And(Box::new(Pred::True), Box::new(Pred::True))),
        );
        let branches = tree(
            vec![],
            vec![
                CertificateNode::Use(0),
                CertificateNode::Use(0),
                CertificateNode::Substitute {
                    predicate: Box::new(Pred::True),
                    left: Box::new(Term::Integer(1)),
                    right: Box::new(Term::Integer(1)),
                    eq: EqIx(2),
                    proof: CertIx(1),
                    mode: EqualityMode::Structural,
                },
                CertificateNode::Consume(CertIx(2)),
                CertificateNode::Cases(CertIx(0), CertIx(3)),
            ],
            vec![
                EqNode::Refl,
                EqNode::Refl,
                EqNode::Trans {
                    middle: Term::Integer(1),
                    left: EqIx(0),
                    right: EqIx(1),
                },
            ],
            CertIx(4),
        );

        // 期待は Lean のタグと、固定した前提から手で求めた係数・事実番号で記述する。
        let rows = [
            (
                "closed",
                leaf,
                &[][..],
                Pred::True,
                log.actions.as_slice(),
                r#"{"actions":[{"create":{"cleanup":"body"}},{"work":{"op":"compareWord","phase":"checkCertificate"}},{"destroy":{"ticket":[0,"body"]}}],"certificate":{"leaf":{"value":{"arguments":[],"lemma":"closed","predicate":"truth","references":[]}}},"index":2,"path":[4,1]}"#,
            ),
            (
                "linear",
                line,
                &[premise][..],
                goal,
                &[],
                concat!(
                    r#"{"actions":[],"certificate":{"refute":{"proof":{"consume":{"next":{"consume":{"next":{"consume":{"next":"#,
                    r#"{"derive":{"next":{"derive":{"next":{"derive":{"next":{"closeLinear":{"index":4}},"step":{"combine":{"expected":{"bound":-1,"coefficients":[0,0]},"terms":[[3,1],[1,1]]}}}},"#,
                    r#""step":{"round":{"divisor":170141183460469231731687303715884105727,"expected":{"bound":-1,"coefficients":[1,0]},"source":2}}}},"#,
                    r#""step":{"combine":{"expected":{"bound":-170141183460469231731687303715884105726,"coefficients":[170141183460469231731687303715884105727,0]},"terms":[[0,1]]}}}}"#,
                    r#"}}}}}}}},"index":2,"path":[4,1]}"#,
                ),
            ),
            (
                "branch-equality",
                branches,
                &[branch_premise][..],
                Pred::True,
                &[],
                concat!(
                    r#"{"actions":[],"certificate":{"cases":{"left":{"use":{"index":0}},"right":{"consume":{"next":{"substitute":"#,
                    r#"{"eq":{"trans":{"left":"refl","middle":{"integer":{"value":1}},"right":"refl"}},"left":{"integer":{"value":1}},"mode":"structural","predicate":"truth","proof":{"use":{"index":0}},"right":{"integer":{"value":1}}}"#,
                    r#"}}}}},"index":2,"path":[4,1]}"#,
                ),
            ),
        ];
        for (name, tree, premises, goal, actions, expected) in &rows {
            let checked = with_meter(100_000, NoRecord, |meter| {
                check_certificate(premises, goal, tree, meter)
            })
            .0;
            assert_eq!(checked, Ok(()), "{name}");
            let entry = surface
                .logic_certificate(&scope, &[4, 1], 2, tree, actions)
                .unwrap();
            let bytes = to_vec(Document::Corpus, &entry).unwrap();
            let encoded = std::str::from_utf8(&bytes).unwrap();
            assert_eq!(encoded, *expected, "{name}");
            println!("{name}\t{encoded}");
        }

        assert_eq!(
            surface.logic_certificate(&scope, &[], 0, &CertificateTree::new(), &[]),
            Err(error("missing logic certificate root")),
        );
        let (outside, _) = program
            .resolved
            .bindings
            .iter()
            .find(|(_, binding)| matches!(binding.kind, BindingKind::Local(_)))
            .expect("fixture local");
        let unmappable = tree(
            vec![],
            vec![CertificateNode::Leaf(Box::new(PreparedLeaf {
                predicate: Pred::Le(Term::Integer(0), Term::Var(TermVar::Local(outside))),
                lemma: BuiltinLemma::Closed,
                arguments: vec![],
                references: vec![],
            }))],
            vec![],
            CertIx(0),
        );
        assert_eq!(
            surface.logic_certificate(&scope, &[], 0, &unmappable, &[]),
            Err(error("unmappable logic certificate term or predicate")),
        );
    }
}
