//! 定数の初期値を検査する照会と、宣言元の上限との対応（設計書 07-04「Exchange format versions」）。

use super::{array, exact, field, name_field, positive};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Constants<'a>(BTreeMap<&'a str, (Option<u64>, &'a Value)>);

impl<'a> Constants<'a> {
    pub(super) fn read(input: &'a Value) -> Result<Self, String> {
        let mut entries = BTreeMap::new();
        for row in array(field(input, "constants")?)? {
            exact(
                row,
                &["package", "name", "ty", "body", "effectiveProofSteps"],
            )?;
            name_field(row, "package")?;
            let name = name_field(row, "name")?;
            let raw = field(row, "effectiveProofSteps")?;
            let steps = if raw.is_null() {
                None
            } else {
                Some(positive(raw, "effectiveProofSteps")?)
            };
            if entries.insert(name, (steps, field(row, "body")?)).is_some() {
                return Err(format!("duplicate constant {name}"));
            }
        }
        Ok(Self(entries))
    }

    pub(super) fn collect(
        &self,
        surface: &Value,
        root: Vec<u32>,
        output: &mut Occurrences,
    ) -> Result<(), String> {
        if self.0.is_empty() {
            return Ok(());
        }
        Walk {
            table: &self.0,
            path: root,
            active: BTreeSet::new(),
            output,
        }
        .walk(Node::Block(field(surface, "body")?))
    }
}

pub(super) type Occurrences = BTreeMap<Vec<u32>, Option<u64>>;

// 定数の参照を使用側の型へ変換する義務には、宣言元ではなく使用側の上限を使う。
// 子 0 以下だけ上限を切り替え、入れ子の null はその時点の上限を引き継ぐ。
// 篩付き and の右辺を再推論する番号は本体の先頭部分には適用しない。
pub(super) fn limit_at(occurrences: &Occurrences, path: &[u32], root: usize) -> Option<u64> {
    let mut resolved = None;
    for (index, &child) in path.iter().enumerate().skip(root) {
        if child != 0 {
            continue;
        }
        let prefix = path.get(..index)?;
        let steps = occurrences.get(prefix).or_else(|| {
            if !prefix.get(root..)?.contains(&26) {
                return None;
            }
            let mut normalized = prefix.to_vec();
            for step in normalized.get_mut(root..)? {
                if *step == 26 {
                    *step = 1;
                }
            }
            occurrences.get(&normalized)
        });
        if let Some(Some(steps)) = steps {
            resolved = Some(*steps);
        }
    }
    resolved
}

#[derive(Clone, Copy)]
enum Node<'a> {
    Block(&'a Value),
    Expr(&'a Value),
    List(&'a [Value], ListKind),
}

#[derive(Clone, Copy)]
enum ListKind {
    All,
    Evaluated,
    Holes,
    Arms,
    Clauses,
}

struct Walk<'a, 'out> {
    table: &'out BTreeMap<&'a str, (Option<u64>, &'a Value)>,
    path: Vec<u32>,
    active: BTreeSet<&'a str>,
    output: &'out mut Occurrences,
}

fn tagged(value: &Value) -> (&str, &Value) {
    match value.as_object().and_then(|fields| fields.iter().next()) {
        Some((tag, payload)) => (tag, payload),
        None => (value.as_str().unwrap_or(""), value),
    }
}

fn direct(value: &Value) -> bool {
    matches!(
        tagged(value).0,
        "funName" | "funDicts" | "methName" | "primName" | "externalName" | "opName" | "opDicts"
    )
}

fn unparen(mut value: &Value) -> &Value {
    while let Some(inner) = value.get("paren").and_then(|row| row.get("inner")) {
        value = inner;
    }
    value
}

// 局所の名前・リテラル・直接の負のリテラル・`()`・引数の無い構成子（Lean の `value`）。
fn value_argument(value: &Value) -> bool {
    matches!(
        tagged(unparen(value)).0,
        "local"
            | "literal"
            | "constantString"
            | "negFloat"
            | "negDecimal"
            | "negInteger8"
            | "negInteger16"
            | "negInteger32"
            | "negFloat32"
            | "unit"
            | "nullCon"
    )
}

// 値の式（Lean の `termValue`、脱糖の `term_value`）。全ての引数が欄の位置の値である
// 構成子の呼出しと record の構成も値とする。
fn term_value(value: &Value) -> bool {
    match tagged(unparen(value)) {
        ("conCall" | "record", row) => row
            .get("args")
            .and_then(Value::as_array)
            .is_some_and(|args| args.iter().all(field_value)),
        _ => value_argument(value),
    }
}

// 欄の位置の値（Lean の `fieldValue`、脱糖の `field_value`）。全ての要素が値の式である
// リストも欄の位置の値とする。
fn field_value(value: &Value) -> bool {
    match unparen(value).get("list").and_then(|row| row.get("elems")) {
        Some(items) => items
            .as_array()
            .is_some_and(|items| items.iter().all(term_value)),
        None => term_value(value),
    }
}

// 直接呼出しで束縛して渡す実引数（Lean の `argumentValue` の否定、脱糖の
// `argument_list_value` と `value_expression` の否定）。全ての要素が値の式であるリストは
// 値として除き、頂上の構成子の呼出しと record の構成は束縛する。
fn evaluated_argument(value: &Value) -> bool {
    if let Some(list) = unparen(value).get("list").and_then(|row| row.get("elems")) {
        return !list
            .as_array()
            .is_some_and(|items| items.iter().all(term_value));
    }
    !value_argument(value)
}

impl Walk<'_, '_> {
    fn child(&mut self, index: u32, node: Node<'_>) -> Result<(), String> {
        self.path.push(index);
        let result = self.walk(node);
        self.path.pop();
        result
    }

    // 直接呼出しでは値を除いた列を使うため、JSON の引数の位置をそのまま使えない。
    // ConstantProofSteps.lean と同じ子の番号で定数の出現を数える。
    fn walk(&mut self, node: Node<'_>) -> Result<(), String> {
        use ListKind::{All, Arms, Clauses, Evaluated, Holes};
        use Node::{Block, Expr, List};

        let (tag, row) = match node {
            Block(value) => {
                let (tag, row) = tagged(value);
                if tag == "builderBind" {
                    return self.child(0, Block(field(row, "rest")?));
                }
                if tag != "empty" {
                    self.child(0, Expr(field(row, "expr")?))?;
                    if let Some(rest) = row.get("rest") {
                        self.child(1, Block(rest))?;
                    }
                }
                return Ok(());
            }
            List(items, kind) => {
                let start = self.path.len();
                let result = (|| {
                    for item in items {
                        let next = match kind {
                            Evaluated if !evaluated_argument(item) => continue,
                            All | Evaluated => {
                                self.child(0, Expr(item))?;
                                1
                            }
                            Holes => {
                                if let Some(expr) = item.get("expr") {
                                    self.child(0, Expr(field(expr, "inner")?))?;
                                    1
                                } else {
                                    // 穴の唯一の子は残りの列。
                                    0
                                }
                            }
                            Arms => {
                                let arm = field(item, "mk")?;
                                let guard = field(arm, "guard")?;
                                let body = field(arm, "body")?;
                                if guard.is_null() {
                                    self.child(0, Block(body))?;
                                    1
                                } else {
                                    self.child(0, Expr(guard))?;
                                    self.child(1, Block(body))?;
                                    2
                                }
                            }
                            Clauses => {
                                self.child(0, Block(field(item, "body")?))?;
                                1
                            }
                        };
                        self.path.push(next);
                    }
                    Ok(())
                })();
                self.path.truncate(start);
                return result;
            }
            Expr(value) => tagged(value),
        };
        let expr = |name| field(row, name).map(Expr);
        let block = |name| field(row, name).map(Block);
        let list = |name, kind| Ok::<_, String>(List(array(field(row, name)?)?, kind));
        match tag {
            "constName" => {
                let name = name_field(row, "name")?;
                let Some((&key, &(steps, body))) = self.table.get_key_value(name) else {
                    return Err(format!("unknown constant {name}"));
                };
                if !self.active.insert(key) {
                    return Err(format!("cyclic constant {name}"));
                }
                self.output.insert(self.path.clone(), steps);
                self.child(0, Expr(body))?;
                self.active.remove(key);
            }
            "paren" | "neg" | "not" | "resume" | "returnE" | "tryResult" | "tryOption"
            | "tryResultReturn" | "tryOptionReturn" | "tryResultDie" | "tryOptionDie" => {
                self.child(0, expr("inner")?)?;
                if let Some(message) = row.get("message").filter(|v| !v.is_null()) {
                    self.child(1, Expr(message))?;
                }
            }
            "block" | "lazyE" | "lam" => self.child(0, block("body")?)?,
            "builderOp" | "conCall" | "record" => self.child(0, list("args", All)?)?,
            "list" => self.child(0, list("elems", All)?)?,
            "interpolation" => self.child(0, list("es", All)?)?,
            "recordUpdate" => {
                self.child(0, expr("base")?)?;
                self.child(1, list("args", All)?)?;
            }
            "call" => {
                let callee = field(row, "callee")?;
                if direct(callee) {
                    self.child(0, list("args", Evaluated)?)?;
                } else {
                    self.child(0, Expr(callee))?;
                    self.child(1, list("args", All)?)?;
                }
            }
            "pipe" => {
                self.child(0, expr("lhs")?)?;
                let rhs = field(row, "rhs")?;
                match tagged(rhs) {
                    ("conCall", call) => self.child(1, List(array(field(call, "args")?)?, All))?,
                    ("call", call) => {
                        let callee = field(call, "callee")?;
                        let args = List(array(field(call, "args")?)?, All);
                        if direct(callee) {
                            self.child(1, args)?;
                        } else {
                            self.child(1, Expr(callee))?;
                            self.child(2, args)?;
                        }
                    }
                    _ => self.child(1, Expr(rhs))?,
                }
            }
            "partialCall" => {
                let callee = field(row, "callee")?;
                let args = array(field(row, "args")?)?;
                let positional = |arg: &Value, position| {
                    arg.get("expr").is_some_and(|expr| {
                        expr.get("label").is_some_and(Value::is_null)
                            && expr.get("position").and_then(Value::as_u64) == Some(position)
                    })
                };
                match args {
                    [first, rest @ ..]
                        if callee.get("primName").is_some()
                            && array(field(row, "names")?)?.is_empty()
                            && positional(first, 0)
                            && (rest.is_empty()
                                || matches!(rest, [source] if positional(source, 1))) =>
                    {
                        if let [source] = rest {
                            self.child(0, Expr(field(field(source, "expr")?, "inner")?))?;
                        }
                    }
                    _ if direct(callee) => self.child(0, List(args, Holes))?,
                    _ => {
                        self.child(0, Expr(callee))?;
                        self.child(1, List(args, Holes))?;
                    }
                }
            }
            "partialCon" => self.child(0, list("args", Holes)?)?,
            "binary" | "and" | "or" => {
                self.child(0, expr("lhs")?)?;
                self.child(1, expr("rhs")?)?;
            }
            "listSpread" => {
                self.child(0, list("before", All)?)?;
                self.child(1, expr("spread")?)?;
                self.child(2, list("after", All)?)?;
            }
            "ite" | "elseIf" | "ifOnly" => {
                self.child(0, expr("cond")?)?;
                self.child(1, block("yes")?)?;
                match tag {
                    "ite" => self.child(2, block("no")?)?,
                    "elseIf" => self.child(2, expr("no")?)?,
                    _ => {}
                }
            }
            "withE" => {
                self.child(0, expr("bound")?)?;
                self.child(1, block("body")?)?;
            }
            "matchE" => {
                self.child(0, expr("scrutinee")?)?;
                self.child(1, list("arms", Arms)?)?;
            }
            "handleE" => {
                self.child(0, block("body")?)?;
                self.child(1, list("clauses", Clauses)?)?;
            }
            "handleFail" => {
                self.child(0, block("body")?)?;
                self.child(1, block("clause")?)?;
            }
            "constantString" => {}
            _ => {}
        }
        Ok(())
    }
}
