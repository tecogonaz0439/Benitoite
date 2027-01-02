//! 検査済みの元本文からdocを抽出し、独立した入口の準備を行う
//! （設計書 06-04「Doc examples」）。

use super::*;
use crate::cli::inspection::main_contract;
use crate::cli::tools::doc_examples::{self, VirtualInput};
use benitoite_core::base::{IdGen, Source, SourceKind};
use benitoite_core::modules::settings::ConfigSnapshot;
use benitoite_core::syntax::{lexer, newline, parser};

pub(super) fn prepare_examples(
    stack: &pipeline::stage::StageStack<'_>,
    entry: &EntrySpec,
    (ordinary, config_snapshot): (&mut CheckResult, Option<&ConfigSnapshot>),
    check: &TestCheck,
    prepare_mode: PrepareMode<'_>,
    mut run_input: Option<&mut EntryInput<'_>>,
    clock: Option<&dyn pipeline::check_profile::CheckClock>,
) -> Result<Batch, InternalError> {
    let Some(file) = ordinary.entry else {
        return Ok(Batch::default());
    };
    let Some(config_snapshot) = config_snapshot else {
        // 読み直して別の結果を出さず、元の入口が報告した設定の診断を返す
        // （設計書 06-04「Doc examples」）。
        return if ordinary.diagnostics.iter().any(Diagnostic::is_error) {
            Ok(Batch::default())
        } else {
            Err(internal("doc config snapshot missing"))
        };
    };
    let source = ordinary
        .sources
        .get(file)
        .ok_or_else(|| internal("entry source missing"))?;
    // 検査した本文だけから抽出する。型検査の失敗でもdocの形式不良を報告できる。
    let lexed = lexer::lex(file, source.text());
    let module = parser::parse(
        file,
        SourceKind::User,
        source.text(),
        newline::resolve_newlines(lexed.tokens),
        lexed.comments,
        lexed.pending,
        &mut IdGen::default(),
    )
    .module;
    let extraction = match doc_examples::extract(&module) {
        Ok(extraction) => extraction,
        Err(errors) => {
            ordinary.diagnostics.extend(errors);
            return Ok(Batch::default());
        }
    };
    let mut header = Vec::new();
    for item in &module.header {
        let span = match item {
            benitoite_core::syntax::ast::HeaderItem::Language(declaration) => declaration.span,
            benitoite_core::syntax::ast::HeaderItem::Dependency(block) => block.span,
            // 設定専用の項目は元のスクリプトの診断に残し、仮の入口へ重ねて写さない
            // （設計書 06-04「Doc examples」）。
            benitoite_core::syntax::ast::HeaderItem::Package(_)
            | benitoite_core::syntax::ast::HeaderItem::Limits(_) => continue,
        };
        let start = usize::try_from(span.start.0).map_err(|error| internal(error.to_string()))?;
        let end = usize::try_from(span.end.0).map_err(|error| internal(error.to_string()))?;
        header.extend_from_slice(
            source
                .text()
                .get(start..end)
                .ok_or_else(|| internal("header source range missing"))?,
        );
        header.push(b'\n');
    }
    let mut batch = Batch {
        examples: Vec::new(),
        ignored: extraction.ignored_blocks,
        complete: true,
        declaration_compilations: 0,
        stages: Vec::new(),
    };
    for (index, example) in extraction.examples.into_iter().enumerate() {
        let line = source.line_col(example.span.start).line;
        let id = format!(
            "{}:{line}:doc:{}",
            entry.display_name,
            index.saturating_add(1)
        );
        let mut virtual_source = header.clone();
        virtual_source.extend_from_slice(example.source.as_bytes());
        let execution_module = module.decls.iter().any(|decl| {
            matches!(&decl.item,
            Item::Fn(function) if function.name.text == "main")
        });
        let input = VirtualInput::new(
            entry,
            source.text(),
            &virtual_source,
            id.clone(),
            execution_module,
        )
        .with_configs(config_snapshot);
        let require_main = matches!(example.expectation, Expectation::Run { .. });
        let location_map = example.source_map.with_prefix(header.len());
        // 元と例で選択の規則が分かれないよう、検証済みの CLI 指定を共用する。
        // 設定は元の写しを使うので、例の検査で採取し直さない（設計書 06-04「Doc examples」）。
        let mut request = check.request(false);
        request.options.require_main = require_main;
        request.clock = clock;
        let (mut checked, details) = pipeline::stage::check_with_details(
            stack,
            &input.entry,
            &input,
            request,
            Some(pipeline::source_location::DocOrigin {
                source,
                map: &location_map,
                configs: config_snapshot,
            }),
            benitoite_core::typeck::StdlibBodies::Reachable,
        );
        batch.declaration_compilations = batch
            .declaration_compilations
            .saturating_add(details.declaration_compilations);
        // 例の準備の段の時間も、入口の段の時間に足す（設計書 02-11「Test execution」）。
        crate::cli::profile::add_stages(
            &mut batch.stages,
            &crate::cli::profile::check_stages(details.check_profile.as_ref()),
        );
        // 元コメントもソース表に保持し、仮想入力はハッシュと位置の両方で識別可能にする。
        let original = checked.sources.iter().find_map(|(file, candidate)| {
            (candidate.name() == source.name() && candidate.text() == source.text()).then_some(file)
        });
        let original = match original {
            Some(file) => file,
            None => Arc::get_mut(&mut checked.sources)
                .ok_or_else(|| internal("doc sources shared before preparation"))?
                .add(Source::new(
                    source.name().to_string(),
                    source.kind(),
                    source.text().to_vec(),
                )),
        };
        let source_map = example
            .source_map
            .with_prefix(header.len())
            .with_original_file(original);
        let virtual_file = checked.entry;
        if let Some(virtual_file) = virtual_file {
            for diagnostic in &mut checked.diagnostics {
                source_map.map_diagnostic(virtual_file, diagnostic);
            }
        }
        let has_internal = checked
            .diagnostics
            .iter()
            .any(|d| d.kind == benitoite_core::diag::ReportKind::Internal)
            || prelude_error(&checked).is_some();
        let rejected = checked.diagnostics.iter().any(Diagnostic::is_error);
        let preparation_failed = checked
            .diagnostics
            .iter()
            .any(|d| d.code == Some(DiagCode::E0933));
        let rendered = checked
            .diagnostics
            .iter()
            .map(|diagnostic| {
                render::render_one_text(diagnostic, &checked.sources, TextOptions { color: false })
            })
            .collect::<String>();
        // IO・制限・内部エラーや警告だけによる拒否を、期待した静的なEコードの成功にしない。
        let static_error = checked
            .diagnostics
            .iter()
            .any(|d| d.is_error() && d.code.is_some_and(|code| code.info().id.starts_with('E')));
        let is_error = matches!(example.expectation, Expectation::Error { .. });
        let expectation_matched = is_error
            && static_error
            && example.expectation.matches_diagnostics(&rendered)
            && !has_internal
            && !preparation_failed;
        let accepted = !has_internal && !preparation_failed && (is_error || !rejected);
        let mut tests = Value::Null;
        let mut effects = None;
        let mut compiled = None;
        if let Some(program) = &checked.program {
            let selected = if require_main {
                let contract = main_contract(program)?;
                let scheme = program
                    .types
                    .decl_types
                    .get(contract.binding)
                    .ok_or_else(|| internal("doc main scheme missing"))?;
                let kind = if scheme.ret
                    == Ty::Con(
                        TyCon::Builtin(BuiltinTy::UNIT),
                        vec![],
                        benitoite_core::types::builtin::RangeIndex::TOP,
                    ) {
                    MainKind::Unit
                } else {
                    MainKind::Result
                };
                vec![TestFn {
                    function: contract.name,
                    description: None,
                    location: contract.location,
                    binding: contract.binding,
                    kind,
                }]
            } else if matches!(example.expectation, Expectation::Test) {
                collect_tests(
                    program,
                    checked.entry.ok_or_else(|| internal("doc entry missing"))?,
                )?
            } else {
                Vec::new()
            };
            let mut reported = selected.clone();
            if let Some(file) = virtual_file {
                for test in &mut reported {
                    test.location = source_map.map_span(file, test.location);
                }
            }
            let inspection = crate::cli::inspection::inspect_tests(program, &reported)?;
            let (value, _, expanded) = check_report::inspect_value(
                TestInspection {
                    program: inspection,
                    tests: reported,
                    contracts: None,
                },
                &checked,
            )?;
            tests = if require_main { json!([]) } else { value };
            effects = Some(expanded);
            if let PrepareMode::Execute { allowed, preflight } = prepare_mode
                && executable(&example.expectation)
                && !is_error
            {
                let mut compile_stages = Vec::new();
                let compiled_example = compile_selected(
                    program,
                    selected,
                    &checked,
                    run_input.as_deref_mut(),
                    super::super::CompileChecks {
                        stack,
                        allowed,
                        preflight: preflight.map(|_| &details.proof_step_aliases),
                        clock,
                    },
                    |span| {
                        let file = virtual_file.ok_or_else(|| internal("doc entry missing"))?;
                        source_map.map_span_checked(file, span).ok_or_else(|| {
                            internal("preflight location missing from doc source map")
                        })
                    },
                    &mut compile_stages,
                );
                // 準備が失敗しても、走った段の時間を残す。
                crate::cli::profile::add_stages(&mut batch.stages, &compile_stages);
                match compiled_example {
                    Ok(value) => {
                        compiled = Some(value);
                    }
                    Err(PrepareError::Limit(mut errors)) => {
                        if let Some(file) = virtual_file {
                            for diagnostic in &mut errors {
                                source_map.map_diagnostic(file, diagnostic);
                            }
                        }
                        checked.diagnostics.extend(errors);
                    }
                    Err(PrepareError::Internal { stage, message }) => {
                        return Err(InternalError { stage, message });
                    }
                }
            }
        } else if expectation_matched {
            tests = json!([]);
            effects = Some(EffectSummary::default());
        }
        // 検査したASTは段のスレッド内で破棄し、実行用の成果物だけを渡す。
        checked.program = None;
        let mut mapped_example = example;
        mapped_example.span.file = original;
        mapped_example.source_map = source_map;
        let accepted = accepted
            && (prepare_mode == PrepareMode::Inspect
                || !executable(&mapped_example.expectation)
                || compiled.is_some());
        batch.examples.push(Example {
            id,
            example: mapped_example,
            checked,
            tests,
            effects,
            accepted,
            expectation_matched,
            compiled,
        });
    }
    Ok(batch)
}
