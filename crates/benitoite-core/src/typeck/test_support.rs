//! 後続の段のテストが使う実際の読み込み・名前解決・型検査（設計書 02-01「Checking and execution paths」）。
// テストの準備の失敗は panic で表す（AGENTS.md「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
use super::{TypeckOutput, typecheck};
use crate::base::IdGen;
use crate::diag::Diagnostic;
use crate::modules::{LoadOutput, memfs};
use crate::resolve::{ResolveOutput, resolve};

/// メモリ上のソースを単体の入口から本物の標準ライブラリとともに検査する。
#[doc(hidden)]
pub fn check_files(
    files: &[(&str, &str)],
    require_main: bool,
) -> (LoadOutput, ResolveOutput, TypeckOutput, Vec<Diagnostic>) {
    check_loaded_files(memfs::load_files(files), require_main)
}

/// 依存を使う試験のために、仮の根を指定したプロジェクトとして読み込んで検査する。
#[cfg(test)]
pub(crate) fn check_files_in_project(
    files: &[(&str, &str)],
    require_main: bool,
) -> (LoadOutput, ResolveOutput, TypeckOutput, Vec<Diagnostic>) {
    check_loaded_files(memfs::load_project_files(files), require_main)
}

// 誤りのある前段の出力は後段へ渡さない（設計書 02-01「Stage progression when errors are found」）。
fn check_loaded_files(
    (load, mut ids): (LoadOutput, IdGen),
    require_main: bool,
) -> (LoadOutput, ResolveOutput, TypeckOutput, Vec<Diagnostic>) {
    let mut diagnostics = load.diagnostics.clone();
    if diagnostics.iter().any(Diagnostic::is_error) {
        return (
            load,
            ResolveOutput::default(),
            TypeckOutput::default(),
            diagnostics,
        );
    }
    let resolved = resolve(&load.modules, &load.asts, &load.sources, &mut ids);
    diagnostics.extend(resolved.diagnostics.clone());
    let out = if diagnostics.iter().any(Diagnostic::is_error) {
        TypeckOutput::default()
    } else {
        let (out, diags) = typecheck(
            &load.modules,
            &load.asts,
            &load.sources,
            &resolved,
            require_main,
        );
        diagnostics.extend(diags);
        out
    };
    (load, resolved, out, diagnostics)
}

/// 篩の義務と、その判定・葉・選択の外の会計のうち、利用者のモジュールの本体のものだけを
/// 残し、義務の番号を残した順に詰め直す。標準ライブラリの本体も利用者の本体と同じく義務を
/// 判定するので、入力の利用者の本体の義務だけを調べる試験は、これを通して読む。検査報告の
/// `proofSteps` が標準の本体の葉を数えないのと同じ分け方である（設計書 02-05「Generating
/// refinement obligations」、06-01「Non-executing inspection report for main」）。
#[cfg(test)]
pub(crate) fn retain_user_refinements(
    modules: &crate::modules::ModuleTable,
    resolved: &ResolveOutput,
    out: &mut TypeckOutput,
) {
    use crate::modules::ModuleKind;
    let user = |def: crate::base::BindingId| {
        resolved
            .bindings
            .get(def)
            .and_then(|info| modules.get(info.module))
            .is_some_and(|module| !matches!(module.kind, ModuleKind::Prelude | ModuleKind::Stdlib))
    };
    let mut kept = 0u32;
    let renumber: Vec<Option<u32>> = out
        .refine_obligations
        .iter()
        .map(|outcome| {
            user(outcome.def).then(|| {
                let index = kept;
                kept = kept.saturating_add(1);
                index
            })
        })
        .collect();
    let new_index = |obligation: u32| {
        usize::try_from(obligation)
            .ok()
            .and_then(|index| renumber.get(index).copied().flatten())
    };
    let mut keep = renumber.iter().map(Option::is_some);
    out.refine_obligations
        .retain(|_| keep.next().unwrap_or(false));
    out.refine_results
        .retain_mut(|result| match new_index(result.obligation) {
            Some(index) => {
                result.obligation = index;
                true
            }
            None => false,
        });
    out.refine_leaves
        .retain_mut(|leaf| match new_index(leaf.obligation) {
            Some(index) => {
                leaf.obligation = index;
                true
            }
            None => false,
        });
    out.condition_work
        .retain_mut(|work| match work.candidate_binding {
            Some(binding) => user(binding),
            None => match new_index(work.obligation) {
                Some(index) => {
                    work.obligation = index;
                    true
                }
                None => false,
            },
        });
}

/// `check_files` の出力から、利用者のモジュールの本体の篩の義務だけを残す（`retain_user_refinements`）。
#[cfg(test)]
pub(crate) fn check_user_files(
    files: &[(&str, &str)],
    require_main: bool,
) -> (LoadOutput, ResolveOutput, TypeckOutput, Vec<Diagnostic>) {
    let (load, resolved, mut out, diagnostics) = check_files(files, require_main);
    retain_user_refinements(&load.modules, &resolved, &mut out);
    (load, resolved, out, diagnostics)
}

/// 未接続の名前付き引数の AST を用意する。型検査と脱糖は公開の入口を使う。
#[cfg(test)]
pub(crate) fn name_call_arguments(
    load: &mut LoadOutput,
    function: &str,
    labels: &[Option<&str>],
) -> crate::base::NodeId {
    use crate::syntax::ast::{Arg, ArgValue, Expr, Item, Name, NamedArg, Stmt};
    let f = load
        .asts
        .iter_mut()
        .flat_map(|m| &mut m.decls)
        .find_map(|d| {
            if let Item::Fn(f) = &mut d.item {
                (f.name.text == function).then_some(f)
            } else {
                None
            }
        })
        .expect("function");
    let Stmt::Expr(expr) = f
        .body
        .as_mut()
        .expect("body")
        .stmts
        .last_mut()
        .expect("statement")
    else {
        panic!("expression")
    };
    let expr = if let Expr::Return(r) = expr {
        &mut r.value
    } else {
        expr
    };
    let Expr::Call(call) = expr else {
        panic!("call")
    };
    assert_eq!(call.args.len(), labels.len());
    for (arg, label) in call.args.iter_mut().zip(labels) {
        if let Some(label) = label {
            let old = std::mem::replace(
                arg,
                Arg::Expr(Expr::Unit(crate::syntax::ast::UnitExpr {
                    id: call.id,
                    span: call.span,
                })),
            );
            let value = match old {
                Arg::Expr(e) => ArgValue::Expr(e),
                Arg::Placeholder(p) => ArgValue::Placeholder(p),
                Arg::Named(_) => panic!("already named"),
            };
            let span = match &value {
                ArgValue::Expr(e) => e.span(),
                ArgValue::Placeholder(p) => p.span,
            };
            *arg = Arg::Named(Box::new(NamedArg {
                name: Name {
                    text: (*label).into(),
                    span,
                },
                value,
            }));
        }
    }
    call.id
}

/// 通常の読み込みで標準モジュールを揃え、同じソース表と番号生成器に登録した
/// 対象の AST を差し替える。解析には本番の公開入口を使う。fixture の import は内部依存の自動追加の検査ではない。
pub(crate) fn check_die_source(
    source: &str,
) -> (LoadOutput, ResolveOutput, TypeckOutput, Vec<Diagnostic>) {
    use crate::base::{FileId, Source, SourceKind, SourceTable};
    use crate::syntax::{lexer, newline, parser::parse};
    let mut fixture =
        String::from("import Benitoite.Trait\nimport Benitoite.Unofficial.IO.Process\n");
    for line in source
        .lines()
        .filter(|line| line.trim_start().starts_with("import "))
    {
        if line.trim() != "import Benitoite.Trait"
            && line.trim() != "import Benitoite.Unofficial.IO.Process"
        {
            fixture.push_str(line);
            fixture.push('\n');
        }
    }
    let (mut load, mut ids) = crate::modules::memfs::load_files(&[("fixture.bnt", &fixture)]);
    assert!(
        !load.diagnostics.iter().any(Diagnostic::is_error),
        "{:?}",
        load.diagnostics
    );
    let mut sources = SourceTable::new();
    for (file, original) in load.sources.iter() {
        let replacement = if file == FileId(0) {
            Source::new(
                "die.bnt".into(),
                SourceKind::User,
                source.as_bytes().to_vec(),
            )
        } else {
            Source::new(
                original.name().into(),
                original.kind(),
                original.text().to_vec(),
            )
        };
        assert_eq!(sources.add(replacement), file);
    }
    load.sources = sources;
    let file = FileId(0);
    let lexed = lexer::lex(file, source.as_bytes());
    let parsed = parse(
        file,
        SourceKind::User,
        source.as_bytes(),
        newline::resolve_newlines(lexed.tokens),
        lexed.comments,
        lexed.pending,
        &mut ids,
    );
    let mut diagnostics = lexed.diagnostics;
    diagnostics.extend(parsed.diagnostics);
    let imports = parsed
        .module
        .imports
        .iter()
        .map(|import| {
            let path: Vec<_> = import
                .path
                .iter()
                .map(|n| n.text.clone())
                .filter(|n| n != "Unofficial")
                .collect();
            let target = load.modules.iter().find(|m| m.name.0 == path).map(|m| m.id);
            assert!(target.is_some(), "fixture must load {path:?}");
            crate::modules::ImportLink {
                decl: import.id,
                target,
            }
        })
        .collect();
    let entry = load
        .modules
        .modules
        .iter_mut()
        .find(|m| m.kind == crate::modules::ModuleKind::Entry)
        .unwrap();
    entry.imports = imports;
    load.asts[0] = parsed.module;
    load.comments[0] = parsed.comments;
    if diagnostics.iter().any(Diagnostic::is_error) {
        return (
            load,
            ResolveOutput::default(),
            TypeckOutput::default(),
            diagnostics,
        );
    }
    let resolved = crate::resolve::resolve(&load.modules, &load.asts, &load.sources, &mut ids);
    diagnostics.extend(resolved.diagnostics.clone());
    let out = if diagnostics.iter().any(Diagnostic::is_error) {
        TypeckOutput::default()
    } else {
        let (out, diags) = typecheck(&load.modules, &load.asts, &load.sources, &resolved, false);
        diagnostics.extend(diags);
        out
    };
    (load, resolved, out, diagnostics)
}

/// 指定したファイルの関数本体だけを対象にする。標準の本体の型は検査したまま除く。
#[cfg(test)]
pub(crate) fn function_expression_nodes(
    load: &LoadOutput,
    file: crate::base::FileId,
) -> std::collections::HashSet<crate::base::NodeId> {
    let mut nodes = std::collections::HashSet::new();
    for module in load.asts.iter().filter(|module| module.file == file) {
        for declaration in &module.decls {
            if let crate::syntax::ast::Item::Fn(function) = &declaration.item
                && let Some(body) = &function.body
            {
                super::consts::visit_block(body, &mut |expression| {
                    nodes.insert(expression.id());
                });
            }
        }
    }
    nodes
}
