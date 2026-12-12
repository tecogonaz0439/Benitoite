//! 束縛の関係が表層の交換に含まれるかを調べる（設計書 02-05「Value terms and binding relations」、07-04「Correspondence with 01-12」）。
#[path = "../tests/desugar_export/exchange.rs"]
mod exchange;
#[path = "../tests/desugar_export/program.rs"]
mod program;

use benitoite_cli::cli::filesystem::RealFs;
use benitoite_core::base::{BindingId, FileId, IdGen, NodeId, SourceTable, Span};
use benitoite_core::diag::{Diagnostic, ReportKind};
use benitoite_core::modules::{DirEntryName, EntryForm, EntrySpec, ModuleFs};
use benitoite_core::pipeline::{self, CheckOptions, CheckedProgram};
use benitoite_core::resolve::{BindingKind, LocalKind};
use benitoite_core::syntax::ast::Item;
use benitoite_core::typeck::{
    OutCtxEntry, RefineOutcome, infer::ReasonKind, refine_check::RefineVerdict,
};
use benitoite_core::types::Ty;
use benitoite_core::types::refine::{Term, TermVar};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

mod text {
    pub(super) const USAGE: &str = "usage: binding_relation_inventory < JSONL";
}

type Result<T> = std::result::Result<T, String>;

fn field<'a>(row: &'a Value, key: &str) -> Result<&'a Value> {
    exchange::json_field(row, key)
}

fn string<'a>(row: &'a Value, key: &str) -> Result<&'a str> {
    field(row, key)?
        .as_str()
        .ok_or_else(|| format!("{key}: expected string"))
}

fn id(row: &Value, key: &str) -> Result<u32> {
    field(row, key)?
        .as_u64()
        .and_then(|value| u32::try_from(value).ok())
        .ok_or_else(|| format!("{key}: expected u32"))
}

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn error(error: impl std::fmt::Debug) -> String {
    format!("{error:?}")
}

fn main() {
    if std::env::args_os().nth(1).is_some() {
        eprintln!("{}", text::USAGE);
        std::process::exit(2);
    }
    // 共通 writer は型検査・脱糖と同じ深い式を読む。段のスタックと同じ大きさで読む。
    let result = std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(pipeline::STAGE_STACK_BYTES)
            .spawn_scoped(scope, run)
            .map_err(error)?
            .join()
            .map_err(|_| "binding inventory stage panicked".to_owned())?
    });
    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let mut output = io::BufWriter::new(io::stdout().lock());
    let stdlib = exchange::complete_stdlib()?;
    for source in io::stdin().lock().lines() {
        let request: Value = serde_json::from_str(&source.map_err(error)?).map_err(error)?;
        let key = string(&request, "key")?;
        if std::env::var_os("BINDING_INVENTORY_TRACE").is_some() {
            eprintln!("binding-inventory {}", json!({"event":"input","key":key}));
        }
        let row = scan(key, &request, &stdlib);
        let record = match row {
            Ok(row) => row,
            Err(reason) => json!({"key":key,"status":"unconfirmed","reason":reason}),
        };
        serde_json::to_writer(&mut output, &record).map_err(error)?;
        writeln!(output).map_err(error)?;
    }
    output.flush().map_err(error)
}

// check_text と同じ仮の根と一ファイルで、拒否が型検査に届く前かを調べる。
// 通常の検査は元の入口のままにし、会計の版名を到達の印には使わない。
struct MemoryFile<'a> {
    path: &'a Path,
    bytes: &'a [u8],
}

impl ModuleFs for MemoryFile<'_> {
    fn read_file(&self, path: &Path) -> io::Result<Vec<u8>> {
        if self.path == path {
            Ok(self.bytes.to_vec())
        } else {
            Err(io::ErrorKind::NotFound.into())
        }
    }

    fn list_dir(&self, dir: &Path) -> io::Result<Vec<DirEntryName>> {
        let mut entries = Vec::new();
        if let Ok(relative) = self.path.strip_prefix(dir) {
            let mut components = relative.components();
            if let Some(name) = components.next().and_then(|part| part.as_os_str().to_str()) {
                entries.push(DirEntryName {
                    name: name.to_owned(),
                    is_dir: components.next().is_some(),
                });
            }
        }
        Ok(entries)
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        Ok(path.to_path_buf())
    }
}

fn rejecting_stage(entry: &EntrySpec, fs: &dyn ModuleFs) -> Option<&'static str> {
    let mut ids = IdGen::new();
    let loaded =
        benitoite_core::modules::load_program(entry, benitoite_core::prelude::STDLIB, fs, &mut ids);
    if loaded.diagnostics.iter().any(Diagnostic::is_error) {
        return Some("load");
    }
    let resolved =
        benitoite_core::resolve::resolve(&loaded.modules, &loaded.asts, &loaded.sources, &mut ids);
    if resolved.diagnostics.iter().any(Diagnostic::is_error) {
        return Some("resolve");
    }
    None
}

fn rejection_before_typecheck(
    form: &str,
    entry: &EntrySpec,
    key: &str,
    bytes: &[u8],
) -> Option<&'static str> {
    if form != "memory-file" {
        return rejecting_stage(entry, &RealFs);
    }
    let root = PathBuf::from("/root");
    let entry = EntrySpec {
        path: root.join(key),
        display_name: key.to_owned(),
        root,
        requested: PathBuf::from(key),
        form: EntryForm::SingleFile,
    };
    rejecting_stage(
        &entry,
        &MemoryFile {
            path: &entry.path,
            bytes,
        },
    )
}

fn scan(key: &str, request: &Value, stdlib: &CheckedProgram) -> Result<Value> {
    let path = Path::new(string(request, "path")?);
    let form = string(request, "form")?;
    let group = match request.get("group") {
        None => "inventory",
        Some(group) => group.as_str().ok_or("group: expected string")?,
    };
    let require_main = field(request, "requireMain")?
        .as_bool()
        .ok_or("requireMain: expected boolean")?;
    let verify_writer = match request.get("verifyWriter") {
        None => false,
        Some(value) => value.as_bool().ok_or("verifyWriter: expected boolean")?,
    };
    let exchange_dir = match request.get("exchangeDir") {
        None => None,
        Some(value) => Some(Path::new(
            value.as_str().ok_or("exchangeDir: expected path")?,
        )),
    };
    let mut entry = match benitoite_cli::cli::filesystem::entry_spec(path) {
        Ok(entry) => entry,
        Err(reason) => {
            return Ok(
                json!({"key":key,"group":group,"status":"typecheck-not-reached","reason":error(reason)}),
            );
        }
    };
    match form {
        "file" if entry.form == EntryForm::SingleFile => {}
        "memory-file" if entry.form == EntryForm::SingleFile => {}
        "project" if entry.form == EntryForm::Project => {}
        // 整形のゴールデンの writer と同じ設定読込みを行う。
        "file-as-project" if entry.form == EntryForm::SingleFile => entry.form = EntryForm::Project,
        _ => return Err(format!("entry form differs: {form}: {:?}", entry.form)),
    }
    let bytes = std::fs::read(&entry.path).map_err(error)?;
    let hash = sha(&bytes);
    let options = CheckOptions {
        require_main,
        deny_warnings: false,
    };
    let checked = if form == "memory-file" {
        // 生成入力の writer と同じ表示名とバイト列から照合する。
        pipeline::check_text_with_externals(
            key,
            &bytes,
            options,
            &benitoite_wasmhost::external::WasmChecker,
        )
    } else {
        pipeline::check_with_externals(
            &entry,
            &RealFs,
            options,
            &benitoite_wasmhost::external::WasmChecker,
        )
    };
    let sources = &checked.sources;
    let source_hashes: Vec<_> = sources.iter().map(|(file, source)| {
        json!({"id":file.0,"source":source.name(),"sha256":sha(source.text()),"kind":error(source.kind())})
    }).collect();
    let Some(p) = checked.program else {
        if checked
            .diagnostics
            .iter()
            .any(|d| d.kind == ReportKind::Internal)
        {
            return Err(format!(
                "checking input failed internally: {:?}",
                checked.diagnostics
            ));
        }
        let diagnostics: Vec<_> = checked
            .diagnostics
            .iter()
            .filter(|d| d.is_error())
            .map(error)
            .collect();
        if diagnostics.is_empty() {
            return Err("missing program and error diagnostic".into());
        }
        let (status, reason) = match rejection_before_typecheck(form, &entry, key, &bytes) {
            Some(reason) => ("typecheck-not-reached", reason),
            None => (
                "rust-rejected",
                "typecheck or subsequent declaration checks",
            ),
        };
        return Ok(
            json!({"key":key,"group":group,"sha256":hash,"status":status,"reason":reason,"diagnostics":diagnostics,
            "sources":source_hashes}),
        );
    };
    let core = pipeline::desugar_checked(&p).map_err(error)?;
    let mut inventory = exchange::BindingInventory::default();
    let occurrences = obligations(&p, &mut inventory.expected)?;
    let (input, coverage) =
        match program::typed_input_with_coverage(group, key, &p, &core, Some(&mut inventory)) {
            Ok(parts) => parts,
            Err(reason) => {
                return Ok(
                    json!({"key":key,"sha256":hash,"status":"unconfirmed","sources":source_hashes,
            "reason":reason,"obligations":occurrences}),
                );
            }
        };
    if verify_writer
        && program::typed_input(group, key, &p, &core)? != (input.clone(), coverage.clone())
    {
        return Err("binding inventory changed normal writer output".into());
    }
    let (parts, coverage) = program::catalog_parts(&p, &core, stdlib, input, coverage)?;
    let identity = exchange::catalog::identity()?;
    let annotations = program::annotations(std::slice::from_ref(&parts.corpus))?;
    let surfaces = collect_surfaces(&parts.corpus)?;
    let [corpus, builtins, stdlib] = program::headers(&identity, &annotations);
    let documents = [
        (
            "corpus.json",
            exchange::Document::Corpus,
            corpus,
            parts.corpus,
        ),
        (
            "builtins.json",
            exchange::Document::Table,
            builtins,
            parts.builtins,
        ),
        (
            "stdlib.json",
            exchange::Document::Stdlib,
            stdlib,
            parts.stdlib,
        ),
    ]
    .into_iter()
    .map(|(name, kind, mut header, input)| {
        let _previous = header
            .as_object_mut()
            .ok_or("writer header")?
            .insert("inputs".into(), json!([input]));
        let bytes = exchange::to_vec(kind, &header).map_err(error)?;
        Ok((name, bytes))
    })
    .collect::<Result<Vec<_>>>()?;
    let bodies = bodies(&p, sources, &inventory.bodies)?;
    let fingerprints: Vec<_> = documents.iter().map(|(_, bytes)| sha(bytes)).collect();
    if let Some(dir) = exchange_dir {
        std::fs::create_dir(dir).map_err(error)?;
        for (name, bytes) in documents {
            std::fs::write(dir.join(name), bytes).map_err(error)?;
        }
        // 網羅性の読者に渡す文書は、表層の三文書の指紋には含めない。
        let bytes = serde_json::to_vec(&json!({"version":9,"inputs":[coverage]})).map_err(error)?;
        std::fs::write(dir.join("coverage.json"), bytes).map_err(error)?;
    }
    let origins = inventory
        .expressions
        .into_iter()
        .map(|(owner, expressions)| (owner.0, expressions))
        .collect::<BTreeMap<_, _>>();
    Ok(
        json!({"key":key,"group":group,"sha256":hash,"status":"checked","sources":source_hashes,
        "exchangeSha256":fingerprints,"obligations":occurrences,"bodies":bodies,
        "expressions":origins,"surfaces":surfaces}),
    )
}

fn collect_surfaces(corpus: &Value) -> Result<BTreeMap<u32, Value>> {
    let mut bodies = BTreeMap::new();
    for row in exchange::json_array(corpus, "definitions")? {
        let scope = field(row, "scope")?;
        if let Some(in_scope) = scope.get("inScope") {
            let name = string(row, "name")?;
            // 実装の上位クラス辞書は writer の合成物で、元の束縛文を持たない。
            if let Some((_, suffix)) = name.rsplit_once(" supers (impl:")
                && suffix
                    .strip_suffix(')')
                    .is_some_and(|n| n.parse::<u32>().is_ok())
            {
                continue;
            }
            let (_, suffix) = name
                .rsplit_once(" (fn:")
                .ok_or_else(|| format!("missing function key: {name}"))?;
            let id: u32 = suffix
                .strip_suffix(')')
                .ok_or("invalid function key")?
                .parse()
                .map_err(error)?;
            let surface = field(in_scope, "surface")?;
            if bodies.insert(id, field(surface, "body")?.clone()).is_some() {
                return Err(format!("duplicate surface body {name}"));
            }
        }
    }
    // 定数は definitions とは別の表にあり、同じ BindingId で初期化式の位置を結ぶ。
    for entry in exchange::json_array(corpus, "constants")? {
        let name = string(entry, "name")?;
        let id: u32 = name
            .strip_prefix("const:")
            .ok_or_else(|| format!("invalid constant key: {name}"))?
            .parse()
            .map_err(error)?;
        if bodies.insert(id, field(entry, "body")?.clone()).is_some() {
            return Err(format!("duplicate surface constant {name}"));
        }
    }
    Ok(bodies)
}

fn obligations(p: &CheckedProgram, expected: &mut BTreeMap<BindingId, Ty>) -> Result<Vec<Value>> {
    let types = &p.types;
    if types.refine_obligations.len() != types.refine_results.len() {
        return Err("refine_results and refine_obligations have different lengths".into());
    }
    let mut leaves: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for leaf in &types.refine_leaves {
        let key = usize::try_from(leaf.obligation).map_err(error)?;
        if types.refine_obligations.get(key).is_none() {
            return Err(format!("orphan refine leaf: {leaf:?}"));
        }
        leaves.entry(leaf.obligation).or_default().push(leaf);
    }
    types
        .refine_obligations
        .iter()
        .zip(&types.refine_results)
        .enumerate()
        .map(|(index, (obligation, result))| {
            if u32::try_from(index).map_err(error)? != result.obligation {
                return Err(format!("unexpected result number: {:?}", result.obligation));
            }
            let list = leaves.remove(&result.obligation);
            let contexts = context(p, obligation, expected)?;
            let accepted = matches!(result.verdict, RefineVerdict::Accepted { .. });
            // 葉を作らない単純な流れは、左辺の型があっても文脈の記録を省く。
            // 枝・戻り値・束縛注釈の局所の値はスロットへ付け直さないので、
            // その義務の出どころを独立に型へ変換できる（設計書 02-05「Value terms and binding relations」）。
            if accepted
                && list.is_none()
                && contexts.is_empty()
                && matches!(
                    obligation.reason.kind,
                    ReasonKind::IfBranches
                        | ReasonKind::MatchArms
                        | ReasonKind::Return
                        | ReasonKind::BindAnnotation
                )
                && let Some(Term::Var(TermVar::Local(binding))) = &obligation.value
                && obligation.from.has_refinement()
            {
                let local = p
                    .resolved
                    .bindings
                    .get(*binding)
                    .ok_or("missing source binding")?;
                if matches!(local.kind, BindingKind::Local(LocalKind::BindVar)) {
                    record_expected(expected, *binding, &obligation.from)?;
                }
            }
            Ok(json!({
                "number":result.obligation,"owner":obligation.def.0,
                "span":span( obligation.reason.span),
                "kind":error(&obligation.reason.kind),
                "from":error(&obligation.from),"to":error(&obligation.to),
                "value":obligation.value.as_ref().map(error),
                "recordedContext":contexts,"accepted":accepted,
                "leaves":list.as_ref().map(|items|items.iter().map(error).collect::<Vec<_>>())
            }))
        })
        .collect()
}

fn record_expected(
    expected: &mut BTreeMap<BindingId, Ty>,
    binding: BindingId,
    ty: &Ty,
) -> Result<()> {
    match expected.entry(binding) {
        std::collections::btree_map::Entry::Vacant(entry) => {
            let _stored = entry.insert(ty.clone());
        }
        std::collections::btree_map::Entry::Occupied(entry) if entry.get() != ty => {
            return Err(format!(
                "different recorded types for {binding:?}: {:?} and {ty:?}",
                entry.get()
            ));
        }
        std::collections::btree_map::Entry::Occupied(_) => {}
    }
    Ok(())
}

fn context(
    p: &CheckedProgram,
    obligation: &RefineOutcome,
    expected: &mut BTreeMap<BindingId, Ty>,
) -> Result<Vec<Value>> {
    obligation
        .ctx
        .iter()
        .map(|entry| {
            Ok(match entry {
                OutCtxEntry::Binding { binding, ty } => {
                    let local = p
                        .resolved
                        .bindings
                        .get(*binding)
                        .ok_or("missing context binding")?;
                    if matches!(local.kind, BindingKind::Local(LocalKind::BindVar))
                        && ty.has_refinement()
                    {
                        record_expected(expected, *binding, ty)?;
                    }
                    json!({"binding":binding.0,"type":error(ty)})
                }
                OutCtxEntry::Arg { call, index, ty } => {
                    json!({"call":call.0,"index":index,"type":error(ty)})
                }
                OutCtxEntry::Fact { pred: fact, .. } => json!({"fact":error(fact)}),
            })
        })
        .collect()
}

fn span(s: Span) -> Value {
    json!([s.file.0, s.start.0, s.end.0])
}

fn bodies(
    p: &CheckedProgram,
    sources: &SourceTable,
    paths: &BTreeMap<BindingId, Value>,
) -> Result<Vec<Value>> {
    let mut output = Vec::new();
    for ast in &p.asts {
        for decl in &ast.decls {
            match &decl.item {
                Item::Fn(function) if function.body.is_some() => {
                    output.push(body(p, sources, paths, function.id, None, false)?);
                }
                Item::Impl(implementation) => {
                    for method in &implementation.fns {
                        if method.decl.body.is_some() {
                            output.push(body(
                                p,
                                sources,
                                paths,
                                method.decl.id,
                                Some(implementation.span),
                                false,
                            )?);
                        }
                    }
                }
                Item::Const(decl) => output.push(body(p, sources, paths, decl.id, None, true)?),
                Item::Fn(_)
                | Item::Data(_)
                | Item::Alias(_)
                | Item::ExternalType(_)
                | Item::Record(_)
                | Item::Trait(_)
                | Item::Effect(_)
                | Item::Error(_) => {}
            }
        }
    }
    Ok(output)
}

fn body(
    p: &CheckedProgram,
    sources: &SourceTable,
    paths: &BTreeMap<BindingId, Value>,
    node: NodeId,
    implementation: Option<Span>,
    constant: bool,
) -> Result<Value> {
    let binding = *p
        .resolved
        .decls
        .get(node)
        .ok_or_else(|| format!("missing body declaration {node:?}"))?;
    let local = p
        .resolved
        .bindings
        .get(binding)
        .ok_or("missing body binding")?;
    let module = p.modules.get(local.module).ok_or("missing owner module")?;
    let position = local.span.ok_or("missing owner location")?;
    let source = sources.get(position.file).ok_or("missing owner source")?;
    let selected = p.types.selected_body_proof_steps(binding);
    let written = paths.get(&binding);
    let bindings = match written {
        None => Value::Null,
        Some(rows) => Value::Array(
            rows.as_array()
                .ok_or("invalid binding rows")?
                .iter()
                .map(|row| {
                    let mut row = row.clone();
                    let node = NodeId(id(&row, "node")?);
                    let fields = row.as_object_mut().ok_or("binding row")?;
                    let _old = fields.insert(
                        "ordinary".into(),
                        json!(p.types.expr_types.get(node).map(error)),
                    );
                    let _old = fields.insert(
                        "source".into(),
                        json!(
                            sources
                                .get(FileId(position.file.0))
                                .ok_or("missing source")?
                                .name()
                        ),
                    );
                    Ok(row)
                })
                .collect::<Result<Vec<_>>>()?,
        ),
    };
    let mut result = json!({"owner":binding.0,"name":local.name,"source":source.name(),"span":span(position),
        "module":module.name.0,"moduleKind":error(module.kind),"implementation":implementation.map(span),
        "proofLimit":selected.map(error),"bindings":bindings});
    if constant {
        let _old = result
            .as_object_mut()
            .ok_or("body record")?
            .insert("constant".into(), json!(true));
    }
    Ok(result)
}
