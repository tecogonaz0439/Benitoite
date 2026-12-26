//! 保存した九欄を型付きの公開値へ写す（設計書 03-06「Scope」）。

use benitoite_core::builtin_catalog::table::tags;
use benitoite_core::types::scope::expr::{PathBase, PathEnv, RangeExpr, TargetInput};
use benitoite_core::types::scope::text::{parse_pattern_text, parse_target_text};
use benitoite_core::types::scope::{
    HostPattern, HostTarget, IpAddress, Kind, NameKind, PathKind, Range, Target,
};
use benitoite_vm::runtime::Stop;
use benitoite_vm::runtime::heap::Value;
use benitoite_vm::runtime::heap::{CheckedLen, CtorTag, FieldsKind, ValueCtx};
use benitoite_vm::vm::builtin_iface::{BuiltinDecl, builtin};

builtin! {
    /// σ を渡した PathBases で解決して検査する（設計書 03-06「Scope」）。
    name = "Scope.checkPathInAt",
    pure fn check_path_in_at(ctx, bases: Value<'e>, pattern: Value<'e>, path: Value<'e>) -> Value<'e> {
        let env = super::bases::read_path_bases(&ctx, bases)?;
        let [bound] = ctx.ranges() else {
            return Err(Stop::Internal(text::RANGE.into()));
        };
        let checked = check_at(
            &env,
            AtOriginal::Text(super::string(&ctx, pattern)?.to_owned()),
            &super::string(&ctx, path)?,
            bound,
        );
        let (tag, value) = match checked {
            Ok(Target::Path(path)) => {
                let absolute = format!("/{}", path.parts().join("/"));
                let path = ctx.alloc_str(&absolute, FUNCTION)?;
                let value = ctx.alloc_fields(FieldsKind::Ctor, tags::RECORD, &[path])?;
                (tags::RESULT_OK, value)
            }
            Ok(Target::Host(_) | Target::Endpoint(_)) => {
                return Err(Stop::Internal(text::TARGET.into()));
            }
            Err(detail) => (tags::RESULT_ERROR, alloc_at_error(&mut ctx, &detail)?),
        };
        ctx.alloc_fields(FieldsKind::Ctor, tag, &[value])
    }
}

pub const DECLS: &[BuiltinDecl] = &[check_path_in_at::DECL];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AtFailure {
    Unbound(PathBase),
    SecretsUnbound,
    InvalidPattern,
    InvalidTarget,
    DynamicCondition,
    StaticIndex,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AtOriginal {
    Text(String),
    Pattern(RangeExpr),
}

/// Lean の Detail と同じ順に、解析前・解析後・解決後を保存する。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AtDetail {
    pub failure: AtFailure,
    pub original_pattern: AtOriginal,
    pub original_target: AtOriginal,
    pub parsed_pattern: Option<RangeExpr>,
    pub parsed_target: Option<TargetInput>,
    pub resolved_patterns: Option<Vec<Range>>,
    pub resolved_target: Option<Target>,
    pub pattern_base: Option<PathBase>,
    pub target_base: Option<PathBase>,
}

const FUNCTION: &str = "Scope.checkPathInAt";

mod text {
    pub(super) const RANGE: &str = "Scope At requires one fixed static range";
    pub(super) const TARGET: &str = "Scope path At returned a non-path target";
    pub(super) const TREE: &str = "Scope At public tree was malformed";
}

/// AtPrepare の解析と形成の検査を終えてから checkAt の解決順で判定する。
/// Path・PathPattern 等の非公開の欄と検査付きの構築関数が WF と正規形を保つ。
pub(crate) fn check_at(
    env: &PathEnv,
    pattern: AtOriginal,
    target: &str,
    bound: &RangeExpr,
) -> Result<Target, Box<AtDetail>> {
    // AtPrepare と同じく、元の Text は保存し、解析後だけを Pattern の表現へそろえる。
    let prepared = match &pattern {
        AtOriginal::Text(text) => parse_pattern_text(Kind::Path, text).map(AtOriginal::Pattern),
        parsed @ AtOriginal::Pattern(_) => Some(parsed.clone()),
    };
    let parsed_pattern = match prepared {
        Some(AtOriginal::Pattern(parsed)) if parsed.fits_kind(Kind::Path) => parsed,
        _ => {
            return Err(save_error(
                None,
                pattern,
                target,
                None,
                None,
                AtFailure::InvalidPattern,
            ));
        }
    };
    let Some(parsed_target) = parse_target_text(Kind::Path, target) else {
        return Err(save_error(
            None,
            pattern,
            target,
            Some(parsed_pattern),
            None,
            AtFailure::InvalidTarget,
        ));
    };
    // AtPrepare.finishPreparation は、静的上限の形成を起点の解決より先に確かめる。
    let checked = if !bound.fits_kind(Kind::Path) {
        Err(AtFailure::InvalidPattern)
    } else {
        check_resolved(env, &parsed_pattern, &parsed_target, bound)
    };
    checked.map_err(|failure| {
        save_error(
            Some(env),
            pattern,
            target,
            Some(parsed_pattern),
            Some(parsed_target),
            failure,
        )
    })
}

#[inline(never)]
fn check_resolved(
    env: &PathEnv,
    pattern: &RangeExpr,
    input: &TargetInput,
    bound: &RangeExpr,
) -> Result<Target, AtFailure> {
    let patterns = pattern.resolve(env).ok_or_else(|| missing_range(pattern))?;
    let target = input
        .resolve(env)
        .ok_or_else(|| AtFailure::Unbound(input.base().unwrap_or(PathBase::Cwd)))?;
    let bounds = bound.resolve(env).ok_or_else(|| missing_range(bound))?;
    if target.kind() != Kind::Path {
        return Err(AtFailure::InvalidTarget);
    }
    if !pattern.fits_kind(Kind::Path) || !bound.fits_kind(Kind::Path) {
        return Err(AtFailure::InvalidPattern);
    }
    if !patterns.iter().any(|range| range.matches(&target)) {
        return Err(AtFailure::DynamicCondition);
    }
    if !bounds.iter().any(|range| range.matches(&target)) {
        return Err(AtFailure::StaticIndex);
    }
    Ok(target)
}

fn missing_range(pattern: &RangeExpr) -> AtFailure {
    match pattern {
        RangeExpr::Based(base, _) => AtFailure::Unbound(*base),
        RangeExpr::Secrets => AtFailure::SecretsUnbound,
        RangeExpr::Absolute(_) => AtFailure::InvalidPattern,
    }
}

#[cold]
#[inline(never)]
fn save_error(
    env: Option<&PathEnv>,
    original_pattern: AtOriginal,
    target: &str,
    parsed_pattern: Option<RangeExpr>,
    parsed_target: Option<TargetInput>,
    failure: AtFailure,
) -> Box<AtDetail> {
    // AtError.save と同じく、失敗した段までに読んだ入力と snapshot だけから九欄を作る。
    let resolved_patterns = parsed_pattern.as_ref().and_then(|pattern| match pattern {
        RangeExpr::Absolute(range) => Some(vec![range.clone()]),
        RangeExpr::Based(..) | RangeExpr::Secrets => env.and_then(|env| pattern.resolve(env)),
    });
    let resolved_target = parsed_target.as_ref().and_then(|target| match target {
        TargetInput::Absolute(target) => Some(target.clone()),
        TargetInput::RelativePath(_) | TargetInput::HomePath(_) => {
            env.and_then(|env| target.resolve(env))
        }
    });
    Box::new(AtDetail {
        failure,
        original_pattern,
        original_target: AtOriginal::Text(target.to_owned()),
        pattern_base: parsed_pattern.as_ref().and_then(RangeExpr::base),
        target_base: parsed_target.as_ref().and_then(TargetInput::base),
        parsed_pattern,
        parsed_target,
        resolved_patterns,
        resolved_target,
    })
}

/// ヒープの確保前に全葉と全リストを検査するための、所有する中間の木。
/// 深さは公開型の入れ子で一定であり、長いリストは Vec で保持する。
enum Tree {
    Text(String),
    Bytes(Vec<u8>),
    Int(i64),
    List(Vec<Tree>),
    Con(u32, Vec<Tree>),
}

fn con(tag: u32, fields: Vec<Tree>) -> Tree {
    Tree::Con(tag, fields)
}
fn atom(tag: u32) -> Tree {
    con(tag, vec![])
}
fn optional<T>(value: Option<T>, f: impl FnOnce(T) -> Tree) -> Tree {
    match value {
        None => atom(tags::OPTION_NONE),
        Some(value) => con(tags::OPTION_SOME, vec![f(value)]),
    }
}
fn words(parts: &[String]) -> Tree {
    Tree::List(parts.iter().cloned().map(Tree::Text).collect())
}
fn base(base: PathBase) -> Tree {
    atom(match base {
        PathBase::Root => tags::SCOPE_PATH_BASE_ROOT,
        PathBase::Cwd => tags::SCOPE_PATH_BASE_CWD,
        PathBase::Home => tags::SCOPE_PATH_BASE_HOME,
        PathBase::Work => tags::SCOPE_PATH_BASE_WORK,
        PathBase::Tmp => tags::SCOPE_PATH_BASE_TMP,
    })
}
fn path(pattern: &benitoite_core::types::scope::PathPattern) -> Tree {
    con(
        match pattern.kind() {
            PathKind::Exact => tags::SCOPE_PATH_PATTERN_EXACT,
            PathKind::Tree => tags::SCOPE_PATH_PATTERN_TREE,
        },
        vec![words(pattern.stem().parts())],
    )
}
fn address_parts(address: IpAddress) -> Vec<Tree> {
    let (family, bytes) = match address {
        IpAddress::V4(bits) => (tags::SCOPE_IPFAMILY_V4, bits.to_be_bytes().to_vec()),
        IpAddress::V6(bits) => (tags::SCOPE_IPFAMILY_V6, bits.to_be_bytes().to_vec()),
    };
    vec![atom(family), Tree::Bytes(bytes)]
}
fn address(address: IpAddress) -> Tree {
    con(tags::SCOPE_IPADDRESS, address_parts(address))
}
fn host_target(host: &HostTarget) -> Tree {
    match host {
        HostTarget::Name(name) => con(tags::SCOPE_HOST_TARGET_NAME, vec![words(name.labels())]),
        HostTarget::Ip(ip) => con(tags::SCOPE_HOST_TARGET_IP, vec![address(*ip)]),
    }
}
fn host_pattern(host: &HostPattern) -> Tree {
    match host {
        HostPattern::Name(pattern) => {
            let tag = match pattern.kind() {
                NameKind::Exact => tags::SCOPE_NAME_PATTERN_EXACT,
                NameKind::One => tags::SCOPE_NAME_PATTERN_ONE,
                NameKind::Many => tags::SCOPE_NAME_PATTERN_MANY,
            };
            con(
                tags::SCOPE_HOST_PATTERN_NAME,
                vec![con(tag, vec![words(pattern.stem().labels())])],
            )
        }
        HostPattern::Ip(pattern) => {
            let ip = match pattern.prefix_len() {
                None => con(
                    tags::SCOPE_IPPATTERN_EXACT,
                    vec![address(pattern.address())],
                ),
                Some(prefix) => {
                    let mut fields = address_parts(pattern.address());
                    fields.push(Tree::Int(i64::from(prefix)));
                    con(
                        tags::SCOPE_IPPATTERN_CIDR,
                        vec![con(tags::SCOPE_CIDR, fields)],
                    )
                }
            };
            con(tags::SCOPE_HOST_PATTERN_IP, vec![ip])
        }
    }
}
fn range(range: &Range) -> Tree {
    match range {
        Range::Top => atom(tags::SCOPE_RANGE_ATOM_TOP),
        Range::Path(pattern) => con(tags::SCOPE_RANGE_ATOM_PATH, vec![path(pattern)]),
        Range::Host(pattern) => con(tags::SCOPE_RANGE_ATOM_HOST, vec![host_pattern(pattern)]),
        Range::Endpoint(pattern) => con(
            tags::SCOPE_RANGE_ATOM_ENDPOINT,
            vec![con(
                tags::SCOPE_ENDPOINT_PATTERN,
                vec![
                    host_pattern(&pattern.host),
                    con(
                        tags::SCOPE_PORT_RANGE,
                        vec![
                            Tree::Int(i64::from(pattern.ports.lo().value())),
                            Tree::Int(i64::from(pattern.ports.hi().value())),
                        ],
                    ),
                ],
            )],
        ),
    }
}
fn target(target: &Target) -> Tree {
    match target {
        Target::Path(path) => con(tags::SCOPE_TARGET_PATH, vec![words(path.parts())]),
        Target::Host(host) => con(tags::SCOPE_TARGET_HOST, vec![host_target(host)]),
        Target::Endpoint(endpoint) => con(
            tags::SCOPE_TARGET_ENDPOINT,
            vec![con(
                tags::SCOPE_ENDPOINT,
                vec![
                    host_target(&endpoint.host),
                    Tree::Int(i64::from(endpoint.port.value())),
                ],
            )],
        ),
    }
}
fn expression(expr: &RangeExpr) -> Tree {
    match expr {
        RangeExpr::Absolute(r) => con(tags::SCOPE_RANGE_EXPRESSION_ABSOLUTE, vec![range(r)]),
        RangeExpr::Based(b, p) => con(tags::SCOPE_RANGE_EXPRESSION_BASED, vec![base(*b), path(p)]),
        RangeExpr::Secrets => atom(tags::SCOPE_RANGE_EXPRESSION_SECRETS),
    }
}
fn target_input(input: &TargetInput) -> Tree {
    match input {
        TargetInput::Absolute(t) => con(tags::SCOPE_TARGET_INPUT_ABSOLUTE, vec![target(t)]),
        TargetInput::RelativePath(w) => con(tags::SCOPE_TARGET_INPUT_RELATIVE_PATH, vec![words(w)]),
        TargetInput::HomePath(w) => con(tags::SCOPE_TARGET_INPUT_HOME_PATH, vec![words(w)]),
    }
}
fn original(input: &AtOriginal) -> Tree {
    match input {
        AtOriginal::Text(text) => con(tags::SCOPE_AT_INPUT_TEXT, vec![Tree::Text(text.clone())]),
        AtOriginal::Pattern(expr) => con(tags::SCOPE_AT_INPUT_PATTERN, vec![expression(expr)]),
    }
}
fn failure(failure: AtFailure) -> Tree {
    match failure {
        AtFailure::Unbound(b) => con(tags::SCOPE_AT_FAILURE_UNBOUND, vec![base(b)]),
        AtFailure::SecretsUnbound => atom(tags::SCOPE_AT_FAILURE_SECRETS_UNBOUND),
        AtFailure::InvalidPattern => atom(tags::SCOPE_AT_FAILURE_INVALID_PATTERN),
        AtFailure::InvalidTarget => atom(tags::SCOPE_AT_FAILURE_INVALID_TARGET),
        AtFailure::DynamicCondition => atom(tags::SCOPE_AT_FAILURE_DYNAMIC_CONDITION),
        AtFailure::StaticIndex => atom(tags::SCOPE_AT_FAILURE_STATIC_INDEX),
    }
}

/// Lean の Detail.publicTree / ScopePublic.detailTree? の九欄を同じ順で写す。
pub(crate) fn alloc_at_error<'e>(
    ctx: &mut ValueCtx<'e>,
    detail: &AtDetail,
) -> Result<Value<'e>, Stop> {
    let tree = con(
        tags::SCOPE_ERROR_AT,
        vec![con(
            tags::SCOPE_AT_DETAIL,
            vec![
                failure(detail.failure),
                original(&detail.original_pattern),
                original(&detail.original_target),
                optional(detail.parsed_pattern.as_ref(), expression),
                optional(detail.parsed_target.as_ref(), target_input),
                optional(detail.resolved_patterns.as_ref(), |rs| {
                    Tree::List(rs.iter().map(range).collect())
                }),
                optional(detail.resolved_target.as_ref(), target),
                optional(detail.pattern_base, base),
                optional(detail.target_base, base),
            ],
        )],
    );
    validate_size(&tree)?;
    allocate(ctx, &tree)
}

fn validate_size(tree: &Tree) -> Result<(), Stop> {
    let mut pending = vec![tree];
    while let Some(tree) = pending.pop() {
        match tree {
            Tree::Text(text) => {
                CheckedLen::bytes(super::super::count(text.len())?, FUNCTION)?;
            }
            Tree::Bytes(bytes) => {
                CheckedLen::bytes(super::super::count(bytes.len())?, FUNCTION)?;
            }
            Tree::List(items) => {
                CheckedLen::elements(super::super::count(items.len())?, FUNCTION)?;
                pending.extend(items);
            }
            Tree::Con(_, fields) => {
                pending.extend(fields);
            }
            Tree::Int(_) => {}
        }
    }
    Ok(())
}

fn allocate<'e>(ctx: &mut ValueCtx<'e>, tree: &Tree) -> Result<Value<'e>, Stop> {
    enum Work<'a> {
        Visit(&'a Tree),
        Finish(&'a Tree, usize),
    }
    let mut pending = vec![Work::Visit(tree)];
    let mut values = Vec::new();
    while let Some(work) = pending.pop() {
        let value = match work {
            Work::Visit(Tree::Text(s)) => ctx.alloc_str(s, FUNCTION)?,
            Work::Visit(Tree::Bytes(bs)) => ctx.alloc_bytes(bs, FUNCTION)?,
            Work::Visit(Tree::Int(n)) => Value::Int(*n),
            Work::Visit(node @ (Tree::List(items) | Tree::Con(_, items))) => {
                pending.push(Work::Finish(node, values.len()));
                pending.extend(items.iter().rev().map(Work::Visit));
                continue;
            }
            Work::Finish(node, start) => {
                let fields = values.get(start..).ok_or_else(invalid)?;
                let value = match node {
                    Tree::List(_) => {
                        benitoite_vm::runtime::list::from_values(ctx, fields, FUNCTION)?
                    }
                    // 引数なしの構成子はソースからの生成と同じ即値にする。空の Ctor 対象で作ると、
                    // ソースの値との等号が偽になる（設計書 02-08「Value representation」、01-06「Equality types」）。
                    Tree::Con(tag, _) if fields.is_empty() => Value::Tag(CtorTag(*tag)),
                    Tree::Con(tag, _) => ctx.alloc_fields(FieldsKind::Ctor, *tag, fields)?,
                    Tree::Text(_) | Tree::Bytes(_) | Tree::Int(_) => return Err(invalid()),
                };
                values.truncate(start);
                value
            }
        };
        values.push(value);
    }
    if values.len() != 1 {
        return Err(invalid());
    }
    values.pop().ok_or_else(invalid)
}

#[cold]
#[inline(never)]
fn invalid() -> Stop {
    Stop::Internal(text::TREE.into())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]
    use super::*;
    use benitoite_core::types::scope::{Path, PathPattern};
    use benitoite_vm::runtime::heap::{CtorTag, Heap, HeapConfig, ObjKind};
    use serde_json::{Value as Json, json};

    // 公開の値を独立の平易な木へ読み、欄の落下・タグと順序の取り違えを検出する。
    // 実行時の値はリストの長さによらず明示の積み重ねで読む。
    fn observe<'e>(ctx: &ValueCtx<'e>, root: Value<'e>) -> Json {
        enum Work<'e> {
            Visit(Value<'e>),
            Finish(Option<u32>, usize),
        }
        let mut work = vec![Work::Visit(root)];
        let mut out: Vec<Json> = Vec::new();
        while let Some(step) = work.pop() {
            match step {
                Work::Finish(tag, start) => {
                    let fields: Vec<_> = out.drain(start..).collect();
                    out.push(match tag {
                        Some(tag) => json!({"tag": tag, "fields": fields}),
                        None => json!({"list": fields}),
                    });
                }
                Work::Visit(value) => {
                    if let Some(text) = ctx.str(value) {
                        out.push(json!(text));
                    } else if let Some(bytes) = ctx.bytes(value) {
                        out.push(json!({"bytes": bytes}));
                    } else if let Value::Int(n) = value {
                        out.push(json!(n));
                    } else if let Value::Tag(CtorTag(tag)) = value {
                        out.push(json!({"tag": tag, "fields": []}));
                    } else {
                        let (tag, fields) =
                            if ctx.kind(value) == Some(ObjKind::Fields(FieldsKind::Ctor)) {
                                let (_, tag) = ctx.fields_header(value).unwrap();
                                (
                                    Some(tag),
                                    (0..ctx.fields_len(value).unwrap())
                                        .map(|i| ctx.field(value, i).unwrap())
                                        .collect(),
                                )
                            } else {
                                (
                                    None,
                                    benitoite_vm::runtime::list::to_vec(ctx, value).unwrap(),
                                )
                            };
                        work.push(Work::Finish(tag, out.len()));
                        work.extend(fields.into_iter().rev().map(Work::Visit));
                    }
                }
            }
        }
        assert_eq!(out.len(), 1);
        out.pop().unwrap()
    }

    fn c(tag: u32, fields: Vec<Json>) -> Json {
        json!({"tag": tag, "fields": fields})
    }
    fn some(value: Json) -> Json {
        c(0, vec![value])
    }
    fn none() -> Json {
        c(1, vec![])
    }
    fn list(items: Vec<Json>) -> Json {
        json!({"list": items})
    }
    fn detail() -> AtDetail {
        AtDetail {
            failure: AtFailure::InvalidPattern,
            original_pattern: AtOriginal::Text("bad\"\n".into()),
            original_target: AtOriginal::Text("~/x".into()),
            parsed_pattern: None,
            parsed_target: None,
            resolved_patterns: None,
            resolved_target: None,
            pattern_base: None,
            target_base: None,
        }
    }

    #[test]
    fn check_at_follows_lean_order() {
        use PathBase::{Home, Root, Work};
        let env = |home, secrets| {
            PathEnv::new(
                Path::parse("/project").unwrap(),
                Path::parse("/project/data").unwrap(),
                home,
                None,
                None,
                secrets,
            )
            .unwrap()
        };
        let missing = env(None, None);
        let fixed = env(
            Some(Path::parse("/fixed-home").unwrap()),
            Some(vec![PathPattern::parse("/project/data/**").unwrap()]),
        );
        let empty = env(None, Some(vec![]));
        let absolute = |text| RangeExpr::Absolute(Range::Path(PathPattern::parse(text).unwrap()));
        let based = |base, text| RangeExpr::Based(base, PathPattern::parse(text).unwrap());
        let raw = |s: &str| AtOriginal::Text(s.into());
        let host = RangeExpr::Absolute(Range::Host(HostPattern::parse("example.com").unwrap()));
        for (name, env, pattern, target, bound, expected) in [
            // AtPrepare.pattern_invalid: pattern の解析は対象より先。
            (
                "pattern_before_target",
                &missing,
                raw("a//b"),
                "a/../b",
                RangeExpr::TOP,
                Err(AtFailure::InvalidPattern),
            ),
            // AtPrepare.prepareCore: 対象の解析は pattern の解決より先。
            (
                "target_before_resolution",
                &missing,
                raw("{work}/x"),
                "a/../b",
                RangeExpr::TOP,
                Err(AtFailure::InvalidTarget),
            ),
            // AtPrepare.finishPreparation: 上限の形成は起点の解決より先。
            (
                "bound_formation_before_resolution",
                &missing,
                raw("{work}/x"),
                "~/x",
                host.clone(),
                Err(AtFailure::InvalidPattern),
            ),
            // parseAtPattern: 解析済みの値も path の種類を検査する。
            (
                "parsed_pattern_kind",
                &missing,
                AtOriginal::Pattern(host),
                "/x",
                RangeExpr::TOP,
                Err(AtFailure::InvalidPattern),
            ),
            // checkAt / missingRange: pattern の起点は対象の起点より先。
            (
                "pattern_before_target_base",
                &missing,
                raw("{work}/x"),
                "~/x",
                RangeExpr::TOP,
                Err(AtFailure::Unbound(Work)),
            ),
            // checkAt_based_unbound: home の pattern を cwd で代用しない。
            (
                "home_pattern",
                &missing,
                raw("{home}/x"),
                "/x",
                RangeExpr::TOP,
                Err(AtFailure::Unbound(Home)),
            ),
            // checkAt / TargetInput.base?: 対象の home は上限の work より先。
            (
                "target_before_bound_base",
                &missing,
                raw("/**"),
                "~/x",
                based(Work, "/**"),
                Err(AtFailure::Unbound(Home)),
            ),
            // checkAt / missingRange: 上限の解決は動的条件より先。
            (
                "bound_before_dynamic",
                &missing,
                raw("/other"),
                "/x",
                based(Work, "/**"),
                Err(AtFailure::Unbound(Work)),
            ),
            // checkAt / missingRange: 未指定の一覧は空一覧ではない。
            (
                "secrets_missing",
                &missing,
                raw("{secrets}"),
                "/x",
                RangeExpr::TOP,
                Err(AtFailure::SecretsUnbound),
            ),
            // checkAt: 上限側の secrets の未束縛も保持する。
            (
                "bound_secrets_missing",
                &missing,
                raw("/**"),
                "/x",
                RangeExpr::Secrets,
                Err(AtFailure::SecretsUnbound),
            ),
            // checkAt: 明示の空一覧は動的条件を満たさない。
            (
                "secrets_empty",
                &empty,
                raw("{secrets}"),
                "/x",
                RangeExpr::TOP,
                Err(AtFailure::DynamicCondition),
            ),
            // checkAt: 動的条件は静的添字より先。
            (
                "dynamic_before_static",
                &missing,
                raw("/other"),
                "/x",
                absolute("/also-other"),
                Err(AtFailure::DynamicCondition),
            ),
            // checkAt: 動的条件を満たしても静的添字を検査する。
            (
                "static_index",
                &missing,
                raw("/**"),
                "/x",
                absolute("/other"),
                Err(AtFailure::StaticIndex),
            ),
            // checkAt / ScopeLegacyContracts: pattern は root、対象は cwd。
            (
                "root_and_cwd",
                &fixed,
                raw("data/**"),
                "a",
                based(Root, "/data/**"),
                Ok("/project/data/a"),
            ),
            // checkAt / TargetInput.resolve: 固定した home を使う。
            (
                "fixed_home",
                &fixed,
                raw("{home}/**"),
                "~/x",
                based(Home, "/**"),
                Ok("/fixed-home/x"),
            ),
            // checkAt: 束縛した一覧の原子に所属する。
            (
                "secrets_bound",
                &fixed,
                raw("{secrets}"),
                "a",
                RangeExpr::Secrets,
                Ok("/project/data/a"),
            ),
            // checkAt: 同じ一覧でも対象が外なら拒否する。
            (
                "secrets_outside",
                &fixed,
                raw("{secrets}"),
                "/other",
                RangeExpr::TOP,
                Err(AtFailure::DynamicCondition),
            ),
            // parseAtPattern / checkAt: 解析済みの起点付きの条件も保持する。
            (
                "parsed_based",
                &fixed,
                AtOriginal::Pattern(based(Root, "/data/**")),
                "a",
                RangeExpr::TOP,
                Ok("/project/data/a"),
            ),
        ] {
            let observed = check_at(env, pattern.clone(), target, &bound);
            match expected {
                Ok(path) => assert_eq!(
                    observed,
                    Ok(Target::Path(Path::parse(path).unwrap())),
                    "{name}"
                ),
                Err(failure) => {
                    let detail = observed.unwrap_err();
                    assert_eq!(detail.failure, failure, "{name}");
                    assert_eq!(detail.original_pattern, pattern, "{name}");
                    assert_eq!(detail.original_target, raw(target), "{name}");
                }
            }
        }
        // AtError.save: 解析に失敗したときは snapshot を読む前の九欄を保存する。
        assert_eq!(
            check_at(&fixed, raw("bad//pattern"), "~/x", &RangeExpr::TOP),
            Err(Box::new(AtDetail {
                failure: AtFailure::InvalidPattern,
                original_pattern: raw("bad//pattern"),
                original_target: raw("~/x"),
                parsed_pattern: None,
                parsed_target: None,
                resolved_patterns: None,
                resolved_target: None,
                pattern_base: None,
                target_base: None,
            }))
        );
        // AtError.save / resolveSnapshot: 対象の解析失敗時も絶対形の pattern は保存する。
        assert_eq!(
            check_at(&fixed, raw("/data/**"), "bad//target", &RangeExpr::TOP),
            Err(Box::new(AtDetail {
                failure: AtFailure::InvalidTarget,
                original_pattern: raw("/data/**"),
                original_target: raw("bad//target"),
                parsed_pattern: Some(absolute("/data/**")),
                parsed_target: None,
                resolved_patterns: Some(vec![Range::Path(PathPattern::parse("/data/**").unwrap())]),
                resolved_target: None,
                pattern_base: None,
                target_base: None,
            }))
        );
        // AtError.fromCheck / checkAt_based_unbound: 両方の解析と、解決可能な対象を保存する。
        assert_eq!(
            check_at(&missing, raw("{work}/x"), "a", &RangeExpr::TOP),
            Err(Box::new(AtDetail {
                failure: AtFailure::Unbound(Work),
                original_pattern: raw("{work}/x"),
                original_target: raw("a"),
                parsed_pattern: Some(based(Work, "/x")),
                parsed_target: Some(TargetInput::RelativePath(vec!["a".into()])),
                resolved_patterns: None,
                resolved_target: Some(Target::Path(Path::parse("/project/data/a").unwrap())),
                pattern_base: Some(Work),
                target_base: Some(PathBase::Cwd),
            }))
        );
        // AtError.fromCheck: staticIndex でも元の全文と解決後を切り詰めない。
        let long = "x".repeat(10000);
        let pattern = format!("{{root}}/{long}/**");
        let target = format!("/project/{long}/a");
        let expected_pattern = based(Root, &format!("/{long}/**"));
        assert_eq!(
            check_at(&fixed, raw(&pattern), &target, &absolute("/other")),
            Err(Box::new(AtDetail {
                failure: AtFailure::StaticIndex,
                original_pattern: raw(&pattern),
                original_target: raw(&target),
                parsed_pattern: Some(expected_pattern),
                parsed_target: Some(TargetInput::Absolute(Target::Path(
                    Path::parse(&target).unwrap()
                ))),
                resolved_patterns: Some(vec![Range::Path(
                    PathPattern::parse(&format!("/project/{long}/**")).unwrap()
                )]),
                resolved_target: Some(Target::Path(Path::parse(&target).unwrap())),
                pattern_base: Some(Root),
                target_base: None,
            }))
        );
    }

    #[test]
    fn public_tree_follows_lean_detail_public_tree() {
        let mut heap = Heap::new(HeapConfig::default());
        heap.epoch(|ctx| {
            let ctx: &mut ValueCtx<'_> = ctx;
            let tree = PathPattern::parse("/a/**").unwrap();
            let exact = PathPattern::parse("/b").unwrap();
            let expr = RangeExpr::Based(PathBase::Work, tree.clone());
            let public_tree = c(1, vec![list(vec![json!("a")])]);
            let public_expr = c(1, vec![c(3, vec![]), public_tree.clone()]);
            // ScopePublic.atFailureTree?: At が返す六腕。outsideScope の腕は内部型に持たない。
            for (failure, expected) in [
                // ScopePublic.atFailureTree?.unbound / pathBaseTree の五腕。
                (AtFailure::Unbound(PathBase::Root), c(0, vec![c(0, vec![])])),
                (AtFailure::Unbound(PathBase::Cwd), c(0, vec![c(1, vec![])])),
                (AtFailure::Unbound(PathBase::Home), c(0, vec![c(2, vec![])])),
                (AtFailure::Unbound(PathBase::Work), c(0, vec![c(3, vec![])])),
                (AtFailure::Unbound(PathBase::Tmp), c(0, vec![c(4, vec![])])),
                (AtFailure::SecretsUnbound, c(1, vec![])),
                (AtFailure::InvalidPattern, c(2, vec![])),
                (AtFailure::InvalidTarget, c(3, vec![])),
                (AtFailure::DynamicCondition, c(4, vec![])),
                (AtFailure::StaticIndex, c(5, vec![])),
            ] {
                // Detail.publicTree / detailTree? / inputText / optionTree.none: 九欄の順と不在を保つ。
                let d = AtDetail {
                    failure,
                    ..detail()
                };
                assert_eq!(
                    {
                        let held = alloc_at_error(ctx, &d).unwrap();
                        observe(ctx, held)
                    },
                    c(
                        6,
                        vec![c(
                            0,
                            vec![
                                expected,
                                c(0, vec![json!("bad\"\n")]),
                                c(0, vec![json!("~/x")]),
                                none(),
                                none(),
                                none(),
                                none(),
                                none(),
                                none(),
                            ]
                        )]
                    )
                );
            }
            // Detail.publicTree / inputPattern / rangeExpressionTree.based / targetInputTree.homePath /
            // rangeAtomTree.path / targetTree.path / optionTree.some: 複数原子と両起点。
            let d = AtDetail {
                failure: AtFailure::StaticIndex,
                original_pattern: AtOriginal::Pattern(expr.clone()),
                original_target: AtOriginal::Pattern(RangeExpr::TOP),
                parsed_pattern: Some(expr),
                parsed_target: Some(TargetInput::HomePath(vec!["x".into()])),
                resolved_patterns: Some(vec![Range::Path(tree), Range::Path(exact)]),
                resolved_target: Some(Target::Path(Path::parse("/home/x").unwrap())),
                pattern_base: Some(PathBase::Work),
                target_base: Some(PathBase::Home),
            };
            assert_eq!(
                {
                    let held = alloc_at_error(ctx, &d).unwrap();
                    observe(ctx, held)
                },
                c(
                    6,
                    vec![c(
                        0,
                        vec![
                            c(5, vec![]),
                            c(1, vec![public_expr.clone()]),
                            c(1, vec![c(0, vec![c(0, vec![])])]),
                            some(public_expr),
                            some(c(2, vec![list(vec![json!("x")])])),
                            some(list(vec![
                                c(1, vec![public_tree]),
                                c(1, vec![c(0, vec![list(vec![json!("b")])])])
                            ])),
                            some(c(0, vec![list(vec![json!("home"), json!("x")])])),
                            some(c(3, vec![])),
                            some(c(2, vec![])),
                        ]
                    )]
                )
            );
            // Detail.publicTree / rangeExpressionTree.secrets / optionTree.some: 空の解決済み一覧は None と異なる。
            let d = AtDetail {
                original_pattern: AtOriginal::Pattern(RangeExpr::Secrets),
                parsed_pattern: Some(RangeExpr::Secrets),
                resolved_patterns: Some(vec![]),
                ..detail()
            };
            let observed = {
                let held = alloc_at_error(ctx, &d).unwrap();
                observe(ctx, held)
            };
            assert_eq!(observed["fields"][0]["fields"][1], c(1, vec![c(2, vec![])]));
            assert_eq!(observed["fields"][0]["fields"][5], some(list(vec![])));
            assert_ne!(observed["fields"][0]["fields"][5], none());
            // ScopePublic.rangeAtomTree.top: Top は具体的な空原子列へ変えない。
            // ScopePublic.rangeExpressionTree.absolute: 元の Pattern と解析後の欄を同じ構造で写す。
            let range_rows = [
                (Range::Top, c(0, vec![])),
                // ScopePublic.hostPatternTree.name / namePatternTree.exact
                (
                    Range::Host(HostPattern::parse("example.com").unwrap()),
                    c(
                        2,
                        vec![c(
                            0,
                            vec![c(0, vec![list(vec![json!("example"), json!("com")])])],
                        )],
                    ),
                ),
                // ScopePublic.namePatternTree.one
                (
                    Range::Host(HostPattern::parse("*.example.com").unwrap()),
                    c(
                        2,
                        vec![c(
                            0,
                            vec![c(1, vec![list(vec![json!("example"), json!("com")])])],
                        )],
                    ),
                ),
                // ScopePublic.namePatternTree.many
                (
                    Range::Host(HostPattern::parse("**.example.com").unwrap()),
                    c(
                        2,
                        vec![c(
                            0,
                            vec![c(2, vec![list(vec![json!("example"), json!("com")])])],
                        )],
                    ),
                ),
                // ScopePublic.ipPatternTree.cidr / cidrTree / familyTree.v4 / networkBytes
                (
                    Range::Host(HostPattern::parse("10.0.0.0/8").unwrap()),
                    c(
                        2,
                        vec![c(
                            1,
                            vec![c(
                                1,
                                vec![c(
                                    0,
                                    vec![c(0, vec![]), json!({"bytes": [10,0,0,0]}), json!(8)],
                                )],
                            )],
                        )],
                    ),
                ),
                // ScopePublic.ipPatternTree.exact / ipAddressTree / familyTree.v6 / networkBytes
                (
                    Range::Host(HostPattern::parse("2001:db8::1").unwrap()),
                    c(
                        2,
                        vec![c(
                            1,
                            vec![c(
                                0,
                                vec![c(
                                    0,
                                    vec![
                                        c(1, vec![]),
                                        json!({"bytes": [32,1,13,184,0,0,0,0,0,0,0,0,0,0,0,1]}),
                                    ],
                                )],
                            )],
                        )],
                    ),
                ),
                // ScopePublic.endpointPatternTree / portRangeTree: 上下端の順を保つ。
                (
                    Range::Endpoint(benitoite_core::types::scope::EndpointPattern {
                        host: HostPattern::parse("example.com").unwrap(),
                        ports: benitoite_core::types::scope::PortRange::new(
                            benitoite_core::types::scope::Port::new(80),
                            benitoite_core::types::scope::Port::new(443),
                        )
                        .unwrap(),
                    }),
                    c(
                        3,
                        vec![c(
                            0,
                            vec![
                                c(
                                    0,
                                    vec![c(0, vec![list(vec![json!("example"), json!("com")])])],
                                ),
                                c(0, vec![json!(80), json!(443)]),
                            ],
                        )],
                    ),
                ),
            ];
            for (r, expected) in range_rows {
                let d = AtDetail {
                    parsed_pattern: Some(RangeExpr::Absolute(r.clone())),
                    resolved_patterns: Some(vec![r]),
                    ..detail()
                };
                let observed = {
                    let held = alloc_at_error(ctx, &d).unwrap();
                    observe(ctx, held)
                };
                assert_eq!(
                    observed["fields"][0]["fields"][3],
                    some(c(0, vec![expected.clone()]))
                );
                assert_eq!(
                    observed["fields"][0]["fields"][5],
                    some(list(vec![expected]))
                );
            }
            let target_rows = [
                // ScopePublic.targetTree.host / hostTargetTree.name
                (
                    Target::Host(HostTarget::parse("example.com").unwrap()),
                    c(
                        1,
                        vec![c(0, vec![list(vec![json!("example"), json!("com")])])],
                    ),
                ),
                // ScopePublic.targetTree.host / hostTargetTree.ip / familyTree.v4
                (
                    Target::Host(HostTarget::parse("192.0.2.1").unwrap()),
                    c(
                        1,
                        vec![c(
                            1,
                            vec![c(0, vec![c(0, vec![]), json!({"bytes": [192,0,2,1]})])],
                        )],
                    ),
                ),
                // ScopePublic.targetTree.endpoint / endpointTree
                (
                    Target::Endpoint(benitoite_core::types::scope::Endpoint {
                        host: HostTarget::parse("example.com").unwrap(),
                        port: benitoite_core::types::scope::Port::new(65535),
                    }),
                    c(
                        2,
                        vec![c(
                            0,
                            vec![
                                c(0, vec![list(vec![json!("example"), json!("com")])]),
                                json!(65535),
                            ],
                        )],
                    ),
                ),
            ];
            for (t, expected) in target_rows {
                // ScopePublic.targetInputTree.absolute / optionTree.some
                let d = AtDetail {
                    parsed_target: Some(TargetInput::Absolute(t.clone())),
                    resolved_target: Some(t),
                    ..detail()
                };
                let observed = {
                    let held = alloc_at_error(ctx, &d).unwrap();
                    observe(ctx, held)
                };
                assert_eq!(
                    observed["fields"][0]["fields"][4],
                    some(c(0, vec![expected.clone()]))
                );
                assert_eq!(observed["fields"][0]["fields"][6], some(expected));
            }
            // ScopePublic.targetInputTree.relativePath / pathBaseTree.cwd
            let d = AtDetail {
                parsed_target: Some(TargetInput::RelativePath(vec!["local".into()])),
                target_base: Some(PathBase::Cwd),
                ..detail()
            };
            let observed = {
                let held = alloc_at_error(ctx, &d).unwrap();
                observe(ctx, held)
            };
            assert_eq!(
                observed["fields"][0]["fields"][4],
                some(c(1, vec![list(vec![json!("local")])]))
            );
            assert_eq!(observed["fields"][0]["fields"][8], some(c(1, vec![])));
            // Detail.publicTree / inputText: 表示の上限は保存値へ適用しない。
            let original = "秘密\"\n".repeat(2000);
            let d = AtDetail {
                original_pattern: AtOriginal::Text(original.clone()),
                ..detail()
            };
            let observed = {
                let held = alloc_at_error(ctx, &d).unwrap();
                observe(ctx, held)
            };
            assert_eq!(
                observed["fields"][0]["fields"][1],
                c(0, vec![json!(original)])
            );
            // Detail.publicTree / rangeExpressionTree.secrets / rangeAtomTree.path: 一覧も切り詰めない。
            let count = if cfg!(feature = "gc-stress") {
                20
            } else {
                2000
            };
            let d = AtDetail {
                parsed_pattern: Some(RangeExpr::Secrets),
                resolved_patterns: Some(vec![
                    Range::Path(PathPattern::parse("/secret/**").unwrap());
                    count
                ]),
                ..detail()
            };
            let observed = {
                let held = alloc_at_error(ctx, &d).unwrap();
                observe(ctx, held)
            };
            let atoms = observed["fields"][0]["fields"][5]["fields"][0]["list"]
                .as_array()
                .unwrap();
            assert_eq!(atoms.len(), count);
            assert!(
                atoms
                    .iter()
                    .all(|a| *a == c(1, vec![c(1, vec![list(vec![json!("secret")])])]))
            );
        });
    }
}
