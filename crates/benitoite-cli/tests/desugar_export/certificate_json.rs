//! 論理の証明書と操作列を RefinedJson.lean の交換形式に写す。
use benitoite_core::proof::certificate::{
    BuiltinLemma, CertIx, CertificateNode, CertificateTree, EqIx, EqNode, EqualityMode, Linear,
    LinearStep, PreparedLeaf, RefIx, RefutationNode,
};
use benitoite_core::proof::regex::{RegexStateTree, RegexTree};
use benitoite_core::proof::steps::{Action, Cleanup, Operation, Phase};
use benitoite_core::types::refine::{ConName, ErasedTy, FieldRef, Pred, Sort, Term};
use serde_json::{Map, Value, json};
use std::collections::HashSet;
fn push_regex_tree(tree: &RegexTree, out: &mut Vec<Value>) {
    match tree {
        RegexTree::Empty => out.push(json!(0)),
        RegexTree::Epsilon => out.push(json!(1)),
        RegexTree::CharClass(ranges) => {
            if let [(lo, hi)] = ranges.as_slice() {
                out.push(json!(2));
                out.push(json!(lo));
                out.push(json!(hi));
            } else {
                out.push(json!(3));
                out.push(json!(ranges.len()));
                for (lo, hi) in ranges {
                    out.push(json!(lo));
                    out.push(json!(hi));
                }
            }
        }
        RegexTree::Concat(parts) => {
            for part in parts {
                push_regex_tree(part, out);
            }
            out.push(json!(4));
            out.push(json!(parts.len()));
        }
        RegexTree::Alt(parts) => {
            for part in parts {
                push_regex_tree(part, out);
            }
            out.push(json!(5));
            out.push(json!(parts.len()));
        }
        RegexTree::Repeat { body, lo, hi } => {
            push_regex_tree(body, out);
            out.push(json!(9));
            out.push(json!(lo));
            // 上限は解析器が 1,000 以下に限るので、1 を足しても溢れない。
            out.push(json!(hi.map_or(0, |n| n.saturating_add(1))));
        }
    }
}

fn regex_tree_value(tree: &RegexTree) -> Value {
    let mut out = Vec::new();
    push_regex_tree(tree, &mut out);
    Value::Array(out)
}

fn regex_state_value(state: &RegexStateTree) -> Value {
    let pos: Vec<Value> = state.pos.iter().map(regex_tree_value).collect();
    let neg: Vec<Value> = state.neg.iter().map(regex_tree_value).collect();
    json!({"pos":pos,"neg":neg})
}

fn sort_value(sort: &Sort) -> Value {
    match sort {
        Sort::Integer => json!("integer"),
        Sort::Character => json!("character"),
        Sort::Float64 => json!("float64"),
        Sort::Float32 => json!("float32"),
        Sort::Decimal => json!("decimal"),
        Sort::Boolean => json!("boolean"),
        Sort::Unit => json!("unit"),
        Sort::String => json!("string"),
        Sort::List => json!("list"),
        Sort::Bytes => json!("bytes"),
        Sort::Map => json!("map"),
        Sort::Set => json!("set"),
        Sort::Data => json!("data"),
        Sort::Target(kind) => {
            let kind = match kind {
                benitoite_core::types::scope::Kind::Path => "path",
                benitoite_core::types::scope::Kind::Host => "host",
                benitoite_core::types::scope::Kind::Endpoint => "endpoint",
            };
            json!({"target":{"kind":kind}})
        }
    }
}

fn erased_ty(ty: &ErasedTy) -> Value {
    match ty {
        ErasedTy::Sort(s) => json!({"sort":{"s":sort_value(s)}}),
        ErasedTy::Data { name, arguments } => {
            json!({"data":{"d":name.as_ref(),"args":arguments.iter().map(erased_ty).collect::<Vec<_>>()}})
        }
        ErasedTy::List(a) => json!({"list":{"a":erased_ty(a)}}),
        ErasedTy::Map(k, v) => json!({"map":{"k":erased_ty(k),"v":erased_ty(v)}}),
        ErasedTy::Set(a) => json!({"set":{"a":erased_ty(a)}}),
        ErasedTy::TVar(index) => json!({"tvar":{"index":index}}),
        ErasedTy::Other => json!("other"),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Node {
    Certificate(CertIx),
    Refutation(RefIx),
    Equality(EqIx),
}

impl Node {
    fn is_forward_child_of(self, parent: Self) -> bool {
        match (self, parent) {
            (Self::Certificate(child), Self::Certificate(parent)) => child >= parent,
            (Self::Refutation(child), Self::Refutation(parent)) => child >= parent,
            (Self::Equality(child), Self::Equality(parent)) => child >= parent,
            _ => false, // 配列をまたぐ参照は参照先の読み出しで確かめる。
        }
    }
}

type Fields = Vec<(&'static str, Value)>;
type Children = Vec<(&'static str, Node)>;

struct NodeImage {
    tag: &'static str,
    fields: Fields,
    children: Children,
}

impl NodeImage {
    fn new(tag: &'static str, fields: Fields, children: Children) -> Self {
        Self {
            tag,
            fields,
            children,
        }
    }

    fn finish(self, done: &mut Vec<Value>) -> Result<Value, String> {
        let mut fields: Map<String, Value> = self
            .fields
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect();
        for (name, _) in self.children.into_iter().rev() {
            let child = done
                .pop()
                .ok_or_else(|| String::from("missing logic certificate child"))?;
            fields.insert(name.to_owned(), child);
        }
        if fields.is_empty() {
            Ok(Value::String(self.tag.to_owned()))
        } else {
            Ok(Value::Object(Map::from_iter([(
                self.tag.to_owned(),
                Value::Object(fields),
            )])))
        }
    }
}

pub(super) trait Syntax: Sized {
    fn predicate(&mut self, predicate: &Pred, under_hole: bool) -> Result<Value, String>;
    fn term(&mut self, term: &Term) -> Result<Value, String>;
    /// 欄の参照の JSON。欄の項の `ref` 欄を取り出す既定の実装で、二つの実装が
    /// 欄の項を書く形に合わせる。
    fn field_ref(&mut self, reference: &FieldRef) -> Result<Value, String> {
        let field = self.term(&Term::Field(reference.clone(), Box::new(Term::Unit)))?;
        Ok(field
            .get("field")
            .and_then(|body| body.get("ref"))
            .cloned()
            .unwrap_or(Value::Null))
    }
    fn constructor(&self, constructor: &ConName) -> Result<String, String>;
    fn sort(&self, sort: &Sort) -> Value;
    fn integer(&self, value: i128) -> Value;
}

pub(super) fn certificate_tree(
    syntax: &mut impl Syntax,
    tree: &CertificateTree,
) -> Result<Value, String> {
    Encoder { syntax }.tree(tree)
}

struct Encoder<'a, S> {
    syntax: &'a mut S,
}

impl<S: Syntax> Encoder<'_, S> {
    fn tree(&mut self, tree: &CertificateTree) -> Result<Value, String> {
        // 根から辿り、子を組み上げてから親へ移す。配列の番号は JSON に含めない。
        enum Work {
            Visit(Node),
            Build(NodeImage),
        }
        let root = tree
            .root()
            .ok_or_else(|| String::from("missing logic certificate root"))?;
        let mut pending = vec![Work::Visit(Node::Certificate(root))];
        let mut done = Vec::new();
        let mut visited = HashSet::new();
        while let Some(work) = pending.pop() {
            match work {
                Work::Visit(node) => {
                    if !visited.insert(node) {
                        return Err(String::from("shared logic certificate node"));
                    }
                    let image = match node {
                        Node::Certificate(ix) => self.certificate_node(
                            tree.certificate(ix)
                                .ok_or_else(|| String::from("missing logic certificate node"))?,
                        )?,
                        Node::Refutation(ix) => self.refutation_node(
                            tree.refutation(ix)
                                .ok_or_else(|| String::from("missing logic refutation node"))?,
                        )?,
                        Node::Equality(ix) => self.equality_node(
                            tree.equality(ix)
                                .ok_or_else(|| String::from("missing logic equality node"))?,
                        )?,
                    };
                    if image
                        .children
                        .iter()
                        .any(|&(_, child)| child.is_forward_child_of(node))
                    {
                        return Err(String::from("forward logic certificate child"));
                    }
                    let start = pending.len();
                    pending.extend(
                        image
                            .children
                            .iter()
                            .rev()
                            .map(|&(_, child)| Work::Visit(child)),
                    );
                    pending.insert(start, Work::Build(image));
                }
                Work::Build(image) => {
                    let value = image.finish(&mut done)?;
                    done.push(value);
                }
            }
        }
        if u64::try_from(visited.len()).ok() != Some(tree.node_count()) {
            return Err(String::from("unreachable logic certificate node"));
        }
        match done.pop() {
            Some(root) if done.is_empty() => Ok(root),
            _ => Err(String::from("invalid logic certificate traversal")),
        }
    }

    fn certificate_node(&mut self, node: &CertificateNode) -> Result<NodeImage, String> {
        use Node::Certificate;
        let next = |next| vec![("next", Certificate(next))];
        let (tag, fields, children) = match node {
            CertificateNode::Use(index) => ("use", vec![("index", json!(index))], vec![]),
            CertificateNode::Leaf(leaf) => {
                ("leaf", vec![("value", self.prepared_leaf(leaf)?)], vec![])
            }
            CertificateNode::Substitute {
                predicate,
                left,
                right,
                eq,
                proof,
                mode,
            } => {
                // 述語の番号 0 は置換の穴であり、外の局所値はその分だけ外側にある。
                (
                    "substitute",
                    vec![
                        ("predicate", self.syntax.predicate(predicate, true)?),
                        ("left", self.syntax.term(left)?),
                        ("right", self.syntax.term(right)?),
                        (
                            "mode",
                            json!(match mode {
                                EqualityMode::Structural => "structural",
                                EqualityMode::Integer => "integer",
                            }),
                        ),
                    ],
                    vec![("eq", Node::Equality(*eq)), ("proof", Certificate(*proof))],
                )
            }
            CertificateNode::Consume(ix) => ("consume", vec![], next(*ix)),
            CertificateNode::Cases(left, right) => (
                "cases",
                vec![],
                vec![("left", Certificate(*left)), ("right", Certificate(*right))],
            ),
            CertificateNode::Discard(ix) => ("discard", vec![], next(*ix)),
            CertificateNode::Refute(ix) => {
                ("refute", vec![], vec![("proof", Node::Refutation(*ix))])
            }
        };
        Ok(NodeImage::new(tag, fields, children))
    }

    fn refutation_node(&mut self, node: &RefutationNode) -> Result<NodeImage, String> {
        use Node::Refutation;
        let next = |next| vec![("next", Refutation(next))];
        let branches = |left, right| vec![("left", Refutation(left)), ("right", Refutation(right))];
        let (tag, fields, children) = match node {
            RefutationNode::Consume(ix) => ("consume", vec![], next(*ix)),
            RefutationNode::Cases(left, right) => ("cases", vec![], branches(*left, *right)),
            RefutationNode::Derive(step, ix) => (
                "derive",
                vec![("step", linear_step(self.syntax, step))],
                next(*ix),
            ),
            RefutationNode::CloseLinear(index) => {
                ("closeLinear", vec![("index", json!(index))], vec![])
            }
            RefutationNode::CloseAtom { positive, negative } => (
                "closeAtom",
                vec![("positive", json!(positive)), ("negative", json!(negative))],
                vec![],
            ),
            RefutationNode::Split {
                key,
                cut,
                left,
                right,
            } => (
                "split",
                vec![("key", json!(key)), ("cut", self.syntax.integer(*cut))],
                branches(*left, *right),
            ),
            RefutationNode::DiscardTodo(ix) => ("discardTodo", vec![], next(*ix)),
            RefutationNode::DiscardFact(index, ix) => {
                ("discardFact", vec![("index", json!(index))], next(*ix))
            }
            RefutationNode::Builtin(leaf, ix) => (
                "builtin",
                vec![("leaf", self.prepared_leaf(leaf)?)],
                next(*ix),
            ),
        };
        Ok(NodeImage::new(tag, fields, children))
    }

    fn equality_node(&mut self, node: &EqNode) -> Result<NodeImage, String> {
        use Node::Equality;
        let proof = |ix| vec![("proof", Equality(ix))];
        let branches = |left, right| vec![("left", Equality(left)), ("right", Equality(right))];
        let (tag, fields, children) = match node {
            EqNode::Refl => ("refl", vec![], vec![]),
            EqNode::Symm(ix) => ("symm", vec![], proof(*ix)),
            EqNode::Trans {
                middle,
                left,
                right,
            } => (
                "trans",
                vec![("middle", self.syntax.term(middle)?)],
                branches(*left, *right),
            ),
            EqNode::Add(left, right) => ("add", vec![], branches(*left, *right)),
            EqNode::Neg(ix) => ("neg", vec![], proof(*ix)),
            EqNode::Scale(coefficient, ix) => (
                "scale",
                vec![("coefficient", self.syntax.integer(*coefficient))],
                proof(*ix),
            ),
            EqNode::Hyp(index) => ("hyp", vec![("index", json!(index))], vec![]),
            EqNode::Field(ix) => ("field", vec![], proof(*ix)),
            EqNode::Measure(ix) => ("measure", vec![], proof(*ix)),
        };
        Ok(NodeImage::new(tag, fields, children))
    }

    fn prepared_leaf(&mut self, leaf: &PreparedLeaf) -> Result<Value, String> {
        let lemma = match &leaf.lemma {
            BuiltinLemma::Closed => json!("closed"),
            BuiltinLemma::LengthNonnegative => json!("lengthNonnegative"),
            BuiltinLemma::MeasureNonnegative => json!("measureNonnegative"),
            BuiltinLemma::BooleanApart => json!("booleanApart"),
            BuiltinLemma::CompareComplement => json!("compareComplement"),
            BuiltinLemma::CharactersSubset => json!("charactersSubset"),
            BuiltinLemma::ConstructorApart => json!("constructorApart"),
            BuiltinLemma::SameObservation => json!("sameObservation"),
            BuiltinLemma::ScalarOrder => json!("scalarOrder"),
            BuiltinLemma::CharacterCodeRange => json!("characterCodeRange"),
            BuiltinLemma::CharacterCompare => json!("characterCompare"),
            BuiltinLemma::FloatCompareClass => json!("floatCompareClass"),
            BuiltinLemma::FieldAtom {
                sort: field_sort,
                constructors,
            } => {
                let constructors = constructors
                    .iter()
                    .map(|constructor| self.syntax.constructor(constructor))
                    .collect::<Result<Vec<_>, _>>()?;
                json!({"fieldAtom":{"sort":self.syntax.sort(field_sort),"constructors":constructors}})
            }
            BuiltinLemma::Measured => json!("measured"),
            BuiltinLemma::ListValueLength => json!("listValueLength"),
            BuiltinLemma::DataEqRefl => json!("dataEqRefl"),
            BuiltinLemma::DataEqChain => json!("dataEqChain"),
            BuiltinLemma::DataEqClosed => json!("dataEqClosed"),
            BuiltinLemma::DataEqFieldCongr {
                reference,
                constructors,
            } => {
                let constructors = constructors
                    .iter()
                    .map(|constructor| self.syntax.constructor(constructor))
                    .collect::<Result<Vec<_>, _>>()?;
                json!({"dataEqFieldCongr":{"ref":self.syntax.field_ref(reference)?,"constructors":constructors}})
            }
            BuiltinLemma::DataEqConstructedField {
                reference,
                constructors,
            } => {
                let constructors = constructors
                    .iter()
                    .map(|constructor| self.syntax.constructor(constructor))
                    .collect::<Result<Vec<_>, _>>()?;
                json!({"dataEqConstructedField":{"ref":self.syntax.field_ref(reference)?,"constructors":constructors}})
            }
            BuiltinLemma::DivMod => json!("divMod"),
            BuiltinLemma::ListSliceLength => json!("listSliceLength"),
            BuiltinLemma::ListAtSlice {
                sort: element_sort,
                constructors,
                result_data,
            } => {
                let constructors = constructors
                    .iter()
                    .map(|constructor| self.syntax.constructor(constructor))
                    .collect::<Result<Vec<_>, _>>()?;
                let result_data = match result_data {
                    Some((name, arguments)) => json!([
                        name.as_ref(),
                        arguments.iter().map(erased_ty).collect::<Vec<_>>()
                    ]),
                    None => Value::Null,
                };
                json!({"listAtSlice":{"sort":self.syntax.sort(element_sort),"constructors":constructors,"resultData":result_data}})
            }
            BuiltinLemma::ListSliceWhole => json!("listSliceWhole"),
            BuiltinLemma::RegexUnsat { pos, neg, witness } => json!({
                "regexUnsat": {
                    "pos": pos,
                    "neg": neg,
                    "witness": witness.iter().map(regex_state_value).collect::<Vec<_>>(),
                }
            }),
            BuiltinLemma::RegexLength { pattern } => {
                json!({"regexLength":{"pattern":pattern}})
            }
            BuiltinLemma::RegexChars { pattern, lo, hi } => json!({
                "regexChars": {
                    "pattern": pattern,
                    "lo": u32::from(*lo),
                    "hi": u32::from(*hi),
                }
            }),
            BuiltinLemma::CharactersBytes { lo, hi } => json!({
                "charactersBytes": {
                    "lo": u32::from(*lo),
                    "hi": u32::from(*hi),
                }
            }),
            BuiltinLemma::RegexPatternOfMatch => json!("regexPatternOfMatch"),
        };
        let predicate = self.syntax.predicate(&leaf.predicate, false)?;
        let arguments = leaf
            .arguments
            .iter()
            .map(|term| self.syntax.term(term))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(json!({
            "predicate":predicate, "lemma":lemma,
            "arguments":arguments, "references":leaf.references,
        }))
    }
}

fn linear(syntax: &impl Syntax, linear: &Linear) -> Value {
    let coefficients: Vec<_> = linear
        .coefficients
        .iter()
        .copied()
        .map(|value| syntax.integer(value))
        .collect();
    json!({"coefficients":coefficients,"bound":syntax.integer(linear.bound)})
}

fn linear_step(syntax: &impl Syntax, step: &LinearStep) -> Value {
    match step {
        LinearStep::Combine { terms, expected } => {
            let terms: Vec<_> = terms
                .iter()
                .map(|(index, multiplier)| [json!(index), syntax.integer(*multiplier)])
                .collect();
            json!({"combine":{"terms":terms,"expected":linear(syntax, expected)}})
        }
        LinearStep::Round {
            source,
            divisor,
            expected,
        } => {
            json!({"round":{"source":source,"divisor":syntax.integer(*divisor),"expected":linear(syntax, expected)}})
        }
    }
}

pub(super) fn action(action: &Action) -> Value {
    match *action {
        Action::Work { phase, op } => {
            json!({"work":{"phase":phase_name(phase),"op":operation_name(op)}})
        }
        Action::Create(cleanup) => json!({"create":{"cleanup":cleanup_name(cleanup)}}),
        Action::Destroy { id, cleanup } => json!({"destroy":{"ticket":[id,cleanup_name(cleanup)]}}),
    }
}

fn phase_name(phase: Phase) -> &'static str {
    match phase {
        Phase::Input => "input",
        Phase::Normalize => "normalize",
        Phase::Search => "search",
        Phase::Realize => "realize",
        Phase::WriteCertificate => "writeCertificate",
        Phase::CheckCertificate => "checkCertificate",
        Phase::Cleanup => "cleanup",
    }
}

fn operation_name(operation: Operation) -> &'static str {
    match operation {
        Operation::ReadByte => "readByte",
        Operation::CompareByte => "compareByte",
        Operation::Node => "node",
        Operation::Edge => "edge",
        Operation::Element => "element",
        Operation::Add => "add",
        Operation::Sub => "sub",
        Operation::Mul => "mul",
        Operation::Divide => "divide",
        Operation::Negate => "negate",
        Operation::CompareWord => "compareWord",
    }
}

fn cleanup_name(cleanup: Cleanup) -> &'static str {
    match cleanup {
        Cleanup::Handle => "handle",
        Cleanup::Body => "body",
        Cleanup::RollbackEntry => "rollbackEntry",
        Cleanup::StackEntry => "stackEntry",
    }
}
