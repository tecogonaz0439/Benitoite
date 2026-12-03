//! 通常の検査と元の宣言から目録を作る。交換の文書は開かない。

use crate::generator;
use benitoite::base::{SourceKind, Span};
use benitoite::modules::{EntryForm, ModuleKind, RealFs};
use benitoite::pipeline::{self, CheckOptions, CheckResult};
use benitoite::proof::query::{DEFAULT_PROOF_STEPS, LimitSource, StepLimit};
use benitoite::syntax::ast::{Attribute, FnDecl, HeaderItem, Item};
use benitoite::types::builtin::RangeIndex;
use benitoite::types::{Ty, TyCon, TyHead, TyNames, TypeArg};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

fn sha(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn source_name(file: &str) -> &str {
    file.strip_prefix("crates/benitoite/").unwrap_or(file)
}

fn position(result: &CheckResult, span: Span) -> Value {
    let file = result.sources.get(span.file).expect("位置のソースがない");
    json!({"source":source_name(file.name()),"start":span.start.0,"end":span.end.0})
}

fn spelling(result: &CheckResult, span: Span) -> &str {
    let file = result.sources.get(span.file).expect("字面のソースがない");
    std::str::from_utf8(&file.text()[span.start.0 as usize..span.end.0 as usize])
        .expect("字面が UTF-8 でない")
}

fn limit(value: u64, source: &str) -> Value {
    assert!(value > 0);
    json!({"value":value,"source":source})
}

fn reported(steps: StepLimit) -> Value {
    match steps.source {
        LimitSource::Default => limit(steps.value, "default"),
        LimitSource::EntryPackage => limit(steps.value, "entryPackage"),
        LimitSource::DependencyPackage => limit(steps.value, "dependencyPackage"),
        LimitSource::Function(_) => limit(steps.value, "function"),
        LimitSource::CommandLine => limit(steps.value, "commandLine"),
    }
}

struct Declaration<'a> {
    owner: &'a str,
    module: &'a [String],
    name: String,
    syntax: &'a FnDecl,
    attrs: &'a [Attribute],
    implementation: Option<Value>,
}

fn body(
    result: &CheckResult,
    d: Declaration<'_>,
    inherited: &Value,
    attr_positions: &mut BTreeSet<(u32, u32, u32)>,
) -> Value {
    let name_span = d.syntax.name.span;
    assert_eq!(spelling(result, name_span), d.syntax.name.text);
    let attrs: Vec<_> = d
        .attrs
        .iter()
        .filter(|a| a.name.text == "proofSteps")
        .collect();
    let mut explicit = None;
    let mut expected = inherited.clone();
    if let [attr] = attrs.as_slice() {
        let digits = &attr.integer.as_ref().expect("属性に値がない").digits;
        explicit = Some(
            digits
                .replace('_', "")
                .parse::<u64>()
                .expect("属性の上限が不正"),
        );
        expected = limit(explicit.unwrap(), "function");
        assert!(attr_positions.insert((name_span.file.0, name_span.start.0, name_span.end.0)));
        let matches: Vec<_> = result
            .proof_steps
            .functions
            .iter()
            .filter(|row| row.location == name_span)
            .collect();
        let [row] = matches.as_slice() else {
            panic!("属性の宣言位置と通常検査の報告が対応しない")
        };
        assert_eq!(reported(row.limit), expected);
        assert_eq!(row.symbol, d.syntax.name.text);
    } else {
        assert!(attrs.is_empty(), "属性が重複している");
    }
    json!({"definition":d.name,"owner":d.owner,"module":d.module,
           "symbol":d.syntax.name.text,"declaration":position(result,name_span),
           "implementation":d.implementation,"expected":expected,"attribute":explicit})
}

fn check_input(
    group: &str,
    name: &str,
    entry: Value,
    result: CheckResult,
    mut sources: Vec<Value>,
) -> Value {
    use ModuleKind::*;
    let error = result.diagnostics.iter().find(|d| d.is_error());
    assert!(
        result
            .diagnostics
            .iter()
            .all(|d| d.kind != benitoite::diag::ReportKind::Internal),
        "{group}/{name}: 内部診断"
    );
    let mut bodies = Vec::new();
    let mut configs = BTreeMap::new();
    let mut dependencies = Vec::new();
    for (_, src) in result
        .sources
        .iter()
        .filter(|(_, src)| src.kind() == SourceKind::User)
    {
        sources.push(
            json!({"path":source_name(src.name()), "bytes":src.text().len(),
                            "sha256":sha(src.text())}),
        );
    }
    if let Some(p) = &result.program {
        let default = || limit(DEFAULT_PROOF_STEPS, "default");
        let mut root = default();
        let mut package_limits = BTreeMap::new();
        for m in p.modules.iter() {
            let ast = &p.asts[m.id.0 as usize];
            let src = result
                .sources
                .get(ast.file)
                .expect("モジュールのソースがない");
            for item in &ast.header {
                if matches!(m.kind, Entry | Config)
                    && let HeaderItem::Dependency(d) = item
                {
                    let path = d
                        .fields
                        .iter()
                        .find(|f| f.name.text == "path")
                        .expect("依存の根");
                    dependencies.push(json!({"alias":d.name.text, "path":path.value.value,
                                             "source":source_name(src.name())}));
                }
            }
            if !matches!(m.kind, Config | PackageConfig) {
                continue;
            }
            let values: Vec<_> = ast
                .header
                .iter()
                .filter_map(|i| match i {
                    HeaderItem::Limits(l) => Some(l.fields.iter()),
                    _ => None,
                })
                .flatten()
                .filter(|f| f.name.text == "proof-steps")
                .collect();
            let source = if m.kind == Config {
                "entryPackage"
            } else {
                "dependencyPackage"
            };
            let effective = match values.as_slice() {
                [] => default(),
                [field] => limit(field.value.value.parse().expect("設定の上限が不正"), source),
                _ => panic!("設定の上限が重複"),
            };
            let owner = if m.kind == Config {
                root = effective.clone();
                "root".to_owned()
            } else {
                let alias = m.name.0.first().expect("依存別名がない");
                let package = ast
                    .header
                    .iter()
                    .find_map(|i| match i {
                        HeaderItem::Package(block) => Some(&block.name.text),
                        _ => None,
                    })
                    .expect("依存の名がない");
                assert!(
                    package_limits
                        .insert(alias.clone(), (package, effective.clone()))
                        .is_none()
                );
                format!("package:{alias}")
            };
            assert!(
                configs
                    .insert(
                        owner,
                        json!({"path":source_name(src.name()),"limit":effective})
                    )
                    .is_none()
            );
        }
        assert_eq!(
            reported(result.proof_steps.limit),
            root,
            "{name}: 入口の設定値が通常報告と異なる"
        );
        let sorted = |mut items: Vec<String>| {
            items.sort();
            items
        };
        assert_eq!(
            sorted(
                package_limits
                    .values()
                    .map(|(n, l)| json!([n, l]).to_string())
                    .collect()
            ),
            sorted(
                result
                    .proof_steps
                    .packages
                    .iter()
                    .map(|r| json!([r.package, reported(r.limit)]).to_string())
                    .collect()
            ),
            "{name}: 依存の設定値が通常報告と異なる"
        );
        let mut attr_positions = BTreeSet::new();
        for m in p.modules.iter() {
            let (owner, inherited) = match m.kind {
                Entry | User => ("root".to_owned(), &root),
                Package => {
                    let alias = m.name.0.first().expect("本体の所属が不明");
                    (
                        format!("package:{alias}"),
                        &package_limits
                            .get(alias)
                            .unwrap_or_else(|| panic!("{name}: {alias} の設定がない"))
                            .1,
                    )
                }
                Config | PackageConfig | Prelude | Stdlib => continue,
            };
            let ast = &p.asts[m.id.0 as usize];
            let module = m.name.0.as_slice();
            for top in &ast.decls {
                match &top.item {
                    Item::Fn(f) if f.body.is_some() => {
                        let definition = if m.kind == Entry {
                            f.name.text.clone()
                        } else {
                            format!("{}.{}", m.name.dotted(), f.name.text)
                        };
                        bodies.push(body(
                            &result,
                            Declaration {
                                owner: &owner,
                                module,
                                name: definition,
                                syntax: f,
                                attrs: &top.attrs,
                                implementation: None,
                            },
                            inherited,
                            &mut attr_positions,
                        ));
                    }
                    Item::Impl(i) => {
                        // ソース上の実装を先に特定する。型の別名と型構成子は通常検査の型表示で正規化する。
                        let info = p.types.impls.get(i.id).expect("実装の型がない");
                        let class = p.types.traits.get(info.class).expect("型クラスがない");
                        let class_binding = p
                            .resolved
                            .bindings
                            .get(info.class)
                            .expect("型クラスの宣言がない");
                        let parameter_names: Vec<_> =
                            info.type_params.iter().map(|p| p.name.clone()).collect();
                        let names = TyNames {
                            bindings: &p.resolved.bindings,
                            adts: &p.types.adts,
                            effects: &p.types.effects,
                            type_params: &parameter_names,
                            effect_params: &[],
                            range_params: &[],
                            clause_ranges: &[],
                        };
                        let target = match &info.target {
                            TypeArg::Ty(t) => t.erase_refinements().show(&names),
                            TypeArg::Head(TyHead::Param(index)) => {
                                parameter_names[*index as usize].clone()
                            }
                            TypeArg::Head(TyHead::Con(TyCon::Adt(id))) => p
                                .types
                                .adts
                                .get(*id)
                                .expect("実装先の型構成子がない")
                                .name
                                .clone(),
                            TypeArg::Head(TyHead::Con(con)) => {
                                Ty::Con(*con, vec![], RangeIndex::TOP).show(&names)
                            }
                        };
                        let class_module = p
                            .modules
                            .get(class_binding.module)
                            .expect("型クラスの所属がない");
                        let class_methods: Vec<_> = class
                            .methods
                            .iter()
                            .map(|method| {
                                &p.resolved
                                    .bindings
                                    .get(*method)
                                    .expect("メソッドの宣言がない")
                                    .name
                            })
                            .collect();
                        let implementation = json!({"sourceClass":spelling(&result,i.class.span),
                            "class":class.name,"classModule":class_module.name.0,
                            "classMethods":class_methods,
                            "classDeclaration":class_binding.span.map(|s|position(&result,s)),
                            "target":target,"sourceTarget":spelling(&result,i.target.span()),
                            "declaration":position(&result,i.span)});
                        for f in &i.fns {
                            if f.decl.body.is_none() {
                                continue;
                            }
                            let definition =
                                format!("{}[{target}].{}", class.name, f.decl.name.text);
                            bodies.push(body(
                                &result,
                                Declaration {
                                    owner: &owner,
                                    module,
                                    name: definition,
                                    syntax: &f.decl,
                                    attrs: &f.attrs,
                                    implementation: Some(implementation.clone()),
                                },
                                inherited,
                                &mut attr_positions,
                            ));
                        }
                    }
                    _ => {}
                }
            }
        }
        assert_eq!(
            attr_positions.len(),
            result.proof_steps.functions.len(),
            "{name}: 通常報告に未結合の属性がある"
        );
    }
    sources.sort_by_key(Value::to_string);
    sources.dedup();
    json!({"group":group,"input":name,"entry":entry,"sources":sources,
           "configs":configs,"dependencies":dependencies,"bodies":bodies,
           "rust":{"status":if result.program.is_some() {"accepted"} else {"rejected"},
                   "proofSteps":result.program.as_ref().map(|_| json!({
                       "limit":reported(result.proof_steps.limit),
                       "packages":result.proof_steps.packages.iter()
                           .map(|r|json!({"package":r.package,"limit":reported(r.limit)})).collect::<Vec<_>>(),
                       "functions":result.proof_steps.functions.iter()
                           .map(|r|json!({"symbol":r.symbol,"declaration":position(&result,r.location),
                                          "package":r.package,"limit":reported(r.limit)})).collect::<Vec<_>>(),
                   })),
                   "errors":result.diagnostics.iter().filter(|d|d.is_error())
                       .map(|d|format!("{:?}",d.code)).collect::<Vec<_>>(),
                   "code":error.and_then(|d|d.code.map(|code|code.info().id)),
                   "location":error.and_then(|d|d.primary.as_ref()).map(|l|position(&result,l.span))}})
}

fn discover(dir: &Path, inputs: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("golden の探索") {
        let entry = entry.expect("golden の項目");
        let path = entry.path();
        if entry.file_type().expect("項目の種類").is_dir() {
            let name = entry.file_name();
            let name = name.to_str().expect("ディレクトリの名");
            if name.ends_with(".files") || name.ends_with(".formatted") {
                continue;
            }
            if PathBuf::from(format!("{}.mode", path.display())).is_file() {
                inputs.push(path);
            } else {
                discover(&path, inputs);
            }
        } else if path.extension().is_some_and(|ext| ext == "bnt") {
            inputs.push(path);
        }
    }
}

fn golden(path: &Path) -> Value {
    let name = path.to_str().expect("golden の名");
    let path = Path::new("crates/benitoite").join(path);
    let sidecar = if path.is_dir() {
        PathBuf::from(format!("{}.mode", path.display()))
    } else {
        path.with_extension("mode")
    };
    let raw = fs::read(&sidecar).expect("golden の mode がない");
    let require_main = std::str::from_utf8(&raw)
        .expect("mode が UTF-8 でない")
        .trim()
        != "test";
    let mut sources = vec![
        json!({"path":source_name(sidecar.to_str().unwrap()),"sha256":sha(&raw),"bytes":raw.len()}),
    ];
    if path.is_file() {
        let bytes = fs::read(&path).expect("元ソースがない");
        sources.push(json!({"path":name,"sha256":sha(&bytes),"bytes":bytes.len()}));
    }
    let options = CheckOptions {
        require_main,
        deny_warnings: false,
    };
    let Ok(mut entry) = pipeline::entry_spec(&path) else {
        return json!({"group":"golden","input":name,"entry":{"requested":name,"root":name,"form":"project",
                    "requireMain":require_main},"sources":sources,"configs":{},"dependencies":[],"bodies":[],
                    "rust":{"status":"preparationFailed","reason":"NoMainFile"}});
    };
    // この一件は比較計画で指定された、ファイル名を保ったプロジェクト入口である。
    if name == "testdata/fmt/header.bnt" {
        entry.form = EntryForm::Project;
    }
    let input = json!({"requested":name,"root":source_name(entry.root.to_str().unwrap()),
        "form":if entry.form == EntryForm::Project {"project"} else {"singleFile"},
        "requireMain":require_main});
    check_input(
        "golden",
        name,
        input,
        pipeline::check(&entry, &RealFs, options),
        sources,
    )
}

fn random(seed: u64) -> Value {
    let source = generator::generate_formal(seed).source.into_bytes();
    let name = format!("random-{seed}.bnt");
    let input = json!({"requested":name,"root":".","form":"singleFile","requireMain":true,"virtual":true,"seed":seed});
    let check = pipeline::check_text(
        &name,
        &source,
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    check_input(
        "random",
        &name,
        input,
        check,
        vec![json!({"path":name,"sha256":sha(&source),"bytes":source.len()})],
    )
}

fn source_scope_inputs(name: &str, source: &[u8]) -> benitoite::typeck::ScopeInputs {
    use benitoite::modules::{DirEntryName, EntryForm, EntrySpec, ModuleFs};

    struct Input<'a> {
        path: &'a Path,
        bytes: &'a [u8],
    }
    impl ModuleFs for Input<'_> {
        fn read_file(&self, path: &Path) -> std::io::Result<Vec<u8>> {
            if path == self.path {
                Ok(self.bytes.to_vec())
            } else {
                Err(std::io::ErrorKind::NotFound.into())
            }
        }
        fn canonicalize(&self, path: &Path) -> std::io::Result<PathBuf> {
            Ok(path.to_path_buf())
        }
        fn list_dir(&self, _dir: &Path) -> std::io::Result<Vec<DirEntryName>> {
            Ok(Vec::new())
        }
    }

    // 予算も受理の検査と同じ名前の単体を読む。仮の main.bnt を元の指定にしない
    // （設計書 02-02「Sources and file IDs」、07-04「Tools and locations」）。
    let requested = PathBuf::from(name);
    let root = std::env::current_dir().expect("仮想入力の起点");
    let entry = EntrySpec {
        path: root.join(&requested),
        display_name: name.to_owned(),
        root,
        requested,
        form: EntryForm::SingleFile,
    };
    let mut ids = benitoite::base::IdGen::new();
    let loaded = benitoite::modules::load_program(
        &entry,
        benitoite::prelude::STDLIB,
        &Input {
            path: &entry.path,
            bytes: source,
        },
        &mut ids,
    );
    assert!(
        !loaded.diagnostics.iter().any(|d| d.is_error()),
        "{name}: {:?}",
        loaded.diagnostics
    );
    let resolved =
        benitoite::resolve::resolve(&loaded.modules, &loaded.asts, &loaded.sources, &mut ids);
    assert!(
        !resolved.diagnostics.iter().any(|d| d.is_error()),
        "{name}: {:?}",
        resolved.diagnostics
    );
    let (types, _) = benitoite::typeck::typecheck(
        &loaded.modules,
        &loaded.asts,
        &loaded.sources,
        &resolved,
        false,
    );
    types.scope_inputs
}

fn budget_position(name: &str, source: &[u8], location: &Value) -> Value {
    use benitoite::typeck::{ScopeOrigin, DEFAULT_NUMBERING_OPERATIONS};
    let start = location["start"].as_u64().expect("E0519 の開始位置がない");
    let end = location["end"].as_u64().expect("E0519 の終了位置がない");
    assert_eq!(location["source"], name);
    let inputs = source_scope_inputs(name, source);
    let mut matches = Vec::new();
    // E0519 の主位置は、範囲付きの標準の呼び出しの頭（呼ぶ名前の式）の範囲である。先行順番号は
    // 呼び出し式に付く（ScopeRejection.preorder は ScopeCall.preorder）。主位置と同じ範囲の式を、
    // 呼び出し式の番号と最初の引数の番号の間にある頭として持つ呼び出しを一つに結ぶ。
    for body in &inputs.bodies {
        let numbered = body.numbered(DEFAULT_NUMBERING_OPERATIONS);
        let spans: std::collections::BTreeMap<u64, (u64, u64, bool)> = numbered
            .occurrences
            .iter()
            .map(|occurrence| {
                (
                    occurrence.preorder,
                    (
                        u64::from(occurrence.span.start.0),
                        u64::from(occurrence.span.end.0),
                        matches!(occurrence.origin, ScopeOrigin::Expression(_)),
                    ),
                )
            })
            .collect();
        for call in &numbered.calls {
            let Some(&(call_start, call_end, true)) = spans.get(&call.preorder) else {
                continue;
            };
            let limit = call.argument_preorders.first().copied().unwrap_or(u64::MAX);
            let heads: Vec<u64> = spans
                .range(call.preorder + 1..limit)
                .filter(|(_, (s, e, expression))| *expression && *s == start && *e == end)
                .map(|(preorder, _)| *preorder)
                .collect();
            if call_start == start && call_end > end && !heads.is_empty() {
                assert_eq!(heads.len(), 1, "{name}: 呼び出しの頭が一つでない");
                matches.push(json!({"definition":body.body_key.definition,
                                    "surfacePreorder":call.preorder,
                                    "headPreorder":heads[0],
                                    "callSpan":{"start":call_start,"end":call_end}}));
            }
        }
    }
    assert_eq!(matches.len(), 1, "元の主位置を頭とする呼び出しが一つ必要: {matches:?}");
    matches.pop().unwrap()
}

fn budget(dir: &Path) -> Value {
    let name = "budget-whole-inner";
    let cases: Value = serde_json::from_slice(&fs::read(dir.join("cases.json")).unwrap()).unwrap();
    let spec = cases
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == name)
        .unwrap();
    let counterpart = spec["counterpart"].as_str().unwrap();
    let entry = |name| json!({"requested":name,"root":".","form":"singleFile","requireMain":false,"virtual":true});
    let check = |file: &str, display: &str| {
        let source = fs::read(dir.join(file)).expect("解析上限の元ソースがない");
        pipeline::check_text(
            display,
            &source,
            CheckOptions {
                require_main: false,
                deny_warnings: false,
            },
        )
    };
    let original = check_input(
        "golden",
        name,
        entry(name),
        check(&format!("{name}.bnt"), name),
        vec![],
    );
    let mut row = check_input(
        "golden",
        name,
        entry(counterpart),
        check(counterpart, counterpart),
        vec![],
    );
    assert_eq!(original["rust"]["status"], "rejected");
    assert_eq!(original["rust"]["code"], "E0519");
    assert_eq!(row["rust"]["status"], "accepted");
    let source = fs::read(dir.join(format!("{name}.bnt"))).unwrap();
    row["originalPosition"] = budget_position(name, &source, &original["rust"]["location"]);
    row["original"] = original;
    row
}

pub fn main() {
    let mut out = BufWriter::new(std::io::stdout().lock());
    let mut emit = |value| writeln!(out, "{value}").expect("目録の出力");
    let cases: Vec<_> = std::env::args().skip(1).collect();
    if !cases.is_empty() {
        for case in cases {
            if let Some(seed) = case.strip_prefix("random:") {
                emit(random(seed.parse().expect("種は正の整数")));
            } else if let Some(dir) = case.strip_prefix("budget:") {
                emit(budget(Path::new(dir)));
            } else {
                emit(golden(Path::new(&case)));
            }
        }
    } else {
        let mut paths = Vec::new();
        discover(Path::new("crates/benitoite/testdata"), &mut paths);
        paths.sort();
        // 母集団の件数は版ごとに変わるので決め打ちせず、承認済みの交換の固定目録の golden の数と照合する。
        // 鍵の集合の一致は s10.py の照合が確かめる。
        let registered: Value = serde_json::from_slice(
            &fs::read("crates/benitoite/tests/desugar_export/exchange-manifest.json")
                .expect("交換の固定目録"),
        )
        .expect("交換の固定目録の JSON");
        let registered_golden = registered["programs"]
            .as_array()
            .expect("固定目録の programs")
            .iter()
            .filter(|row| row["group"] == "golden")
            .count();
        assert_eq!(paths.len(), registered_golden, "golden の母集団が固定目録と異なる");
        for path in paths {
            emit(golden(path.strip_prefix("crates/benitoite").unwrap()));
        }
        for seed in 0..1000 {
            emit(random(seed));
        }
    }
    out.flush().expect("目録の出力");
}
