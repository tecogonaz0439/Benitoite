//! 固定した基準を既存の構成子の値で保持する（設計書 07-04「Correspondence of path bases and runtime checks with the language implementation」）。

use benitoite_core::builtin_catalog::table::tags;
use benitoite_core::types::scope::expr::{PathBase, PathEnv};
use benitoite_core::types::scope::{Path, PathKind, PathPattern};
use benitoite_vm::runtime::Stop;
use benitoite_vm::runtime::heap::CtorTag;
use benitoite_vm::runtime::heap::{CheckedLen, FieldsKind, Value, ValueCtx};

const FUNCTION: &str = "Benitoite.IO.Process.pathBases";

fn path_text(path: &Path) -> String {
    format!("/{}", path.parts().join("/"))
}

fn pattern_text(pattern: &PathPattern) -> String {
    let mut text = path_text(pattern.stem());
    if pattern.kind() == PathKind::Tree {
        if !pattern.stem().parts().is_empty() {
            text.push('/');
        }
        text.push_str("**");
    }
    text
}

/// 六欄の不透明値を作る。安全点を越えずに合成し、全ての大きさを確保前に検査する。
pub(crate) fn alloc_path_bases<'e>(
    ctx: &mut ValueCtx<'e>,
    env: &PathEnv,
) -> Result<Value<'e>, Stop> {
    let paths = [
        PathBase::Root,
        PathBase::Cwd,
        PathBase::Home,
        PathBase::Work,
        PathBase::Tmp,
    ]
    .map(|base| env.lookup(base).map(path_text));
    let secrets = env
        .secrets()
        .map(|patterns| patterns.iter().map(pattern_text).collect::<Vec<_>>());
    for text in paths.iter().flatten().chain(secrets.iter().flatten()) {
        CheckedLen::bytes(super::super::count(text.len())?, FUNCTION)?;
    }
    if let Some(secrets) = &secrets {
        CheckedLen::elements(super::super::count(secrets.len())?, FUNCTION)?;
    }
    let [root, cwd, home, work, tmp] = paths;
    let root = ctx.alloc_str(root.as_deref().ok_or_else(invalid)?, FUNCTION)?;
    let cwd = ctx.alloc_str(cwd.as_deref().ok_or_else(invalid)?, FUNCTION)?;
    let mut optional = |text: Option<String>| -> Result<Value<'e>, Stop> {
        let value = text
            .map(|text| ctx.alloc_str(&text, FUNCTION))
            .transpose()?;
        super::super::option(ctx, value)
    };
    let home = optional(home)?;
    let work = optional(work)?;
    let tmp = optional(tmp)?;
    let secrets = secrets
        .map(|texts| {
            let items = texts
                .iter()
                .map(|text| ctx.alloc_str(text, FUNCTION))
                .collect::<Result<Vec<_>, _>>()?;
            benitoite_vm::runtime::list::from_values(ctx, &items, FUNCTION)
        })
        .transpose()?;
    let secrets = super::super::option(ctx, secrets)?;
    ctx.alloc_fields(
        FieldsKind::Ctor,
        tags::RECORD,
        &[root, cwd, home, work, tmp, secrets],
    )
}

/// 型や欄の不一致を成功や未束縛に変えず、固定した環境を読み戻す。
pub(crate) fn read_path_bases<'e>(ctx: &ValueCtx<'e>, value: Value<'e>) -> Result<PathEnv, Stop> {
    if ctx.fields_header(value) != Some((FieldsKind::Ctor, tags::RECORD))
        || ctx.fields_len(value) != Some(6)
    {
        return Err(invalid());
    }
    let field = |index| ctx.field(value, index).ok_or_else(invalid);
    let path = |value| Path::parse(ctx.str(value).ok_or_else(invalid)?).map_err(|_| invalid());
    let root = path(field(0)?)?;
    let cwd = path(field(1)?)?;
    let home = option_payload(ctx, field(2)?)?.map(path).transpose()?;
    let work = option_payload(ctx, field(3)?)?.map(path).transpose()?;
    let tmp = option_payload(ctx, field(4)?)?.map(path).transpose()?;
    // リストの走査は既存の明示の積み重ねを使い、値の深さで Rust の枠を増やさない。
    let secrets = option_payload(ctx, field(5)?)?
        .map(|list| {
            benitoite_vm::runtime::list::to_vec(ctx, list)?
                .into_iter()
                .map(|value| {
                    PathPattern::parse(ctx.str(value).ok_or_else(invalid)?).map_err(|_| invalid())
                })
                .collect::<Result<Vec<_>, Stop>>()
        })
        .transpose()?;
    PathEnv::new(root, cwd, home, work, tmp, secrets).map_err(|_| invalid())
}

fn option_payload<'e>(ctx: &ValueCtx<'e>, value: Value<'e>) -> Result<Option<Value<'e>>, Stop> {
    if matches!(value, Value::Tag(CtorTag(tags::OPTION_NONE))) {
        return Ok(None);
    }
    if ctx.fields_header(value) != Some((FieldsKind::Ctor, tags::OPTION_SOME))
        || ctx.fields_len(value) != Some(1)
    {
        return Err(invalid());
    }
    Ok(Some(ctx.field(value, 0).ok_or_else(invalid)?))
}

#[cold]
#[inline(never)]
fn invalid() -> Stop {
    Stop::Internal("Scope expected well-formed PathBases".into())
}
