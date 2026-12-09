//! 同梱の Agent Skill の参照の文書の生成（設計書 06-06「Bundled Agent Skill layout」）。
//! 生成の道具（`examples/gen_skill.rs`）と、生成物が古くないことのテスト（`tests/skill_docs.rs`）が呼ぶ。
//!
//! 生成物は、構文の章・標準ライブラリのソース・組み込みの型名の表・診断の表から決まる。
//! 実行の日時や環境を読まない（設計書 06-06「Bundled Agent Skill layout」）。

use benitoite_core::base::{FileId, IdGen, SourceKind, Span};
use benitoite_core::diag::codes::ALL;
use benitoite_core::diag::{ReportKind, Severity};
use benitoite_core::modules::StdlibModuleSource;
use benitoite_core::prelude::STDLIB;
use benitoite_core::syntax::ast::{Item, TopDecl};
use benitoite_core::syntax::lexer::lex;
use benitoite_core::syntax::newline::resolve_newlines;
use benitoite_core::syntax::parser::parse;
use benitoite_core::types::builtin::NUMBER_TYPE_NAMES;

/// 生成する文書一つ。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct GeneratedFile {
    /// Skill の中のパス（`references/grammar.md` など）
    pub path: String,
    pub text: String,
}

/// 生成物の見出しと固定の文（06-06 により生成物の本文は英語）。
mod text {
    pub const FAILURE_CONTRACT: &str = "The standard effect `Failure.Fail[E]` takes one error type. `Failure.raise` aborts to the nearest failure clause; `resume` is forbidden in that clause. A handle may contain either one failure clause or ordinary operation clauses. Catching removes only the body failure; a clause may raise a different error type. A row beside an explicit Failure.Fail in any part of a declared signature excludes failures (for example `Rest excludes Failure.Fail`). This condition is retained through higher-order values and modules, and is never inferred from a function body. Other effects take no type arguments. Handle every failure before main or a test returns. The error type requires neither Show nor equality.";
    pub const GRAMMAR_HEADING: &str = "Full first-release grammar";
    pub const GRAMMAR_TITLE: &str = "# Benitoite grammar";
    pub const GRAMMAR_INTRO: &str = "The base grammar of Benitoite in EBNF. \
`{ ... }` means zero or more repetitions, `[ ... ]` means optional, and `|` separates alternatives. \
`NL` is a line break that separates items. `CommaList(X)` is a comma-separated list of `X` that may be \
empty and may end with a comma; `LineList(X)` is a list of `X` separated by line breaks.\n\n\
In a function declaration, a same-line `(` immediately after the result type name or its type arguments starts value arguments, so start a body beginning with `(` on the next line.\n\n\
Identifiers exclude the 36 keywords listed in [Keywords as names](common-mistakes.md#keywords-as-names), except that `record` is also accepted where a lowercase name is required (including parameters, labels, bindings, and value references). \
`die` cannot be a name, including in labels, fields, import aliases, and names after a dot. \
It is accepted only as a failure action of `try`, not as a standalone expression. \
`fn`, `pub`, `impl`, `mut`, `async`, `await`, `spawn`, and `select` remain ordinary identifiers. \
`as`, file-header words, built-in constraint names, and attribute names are read specially only \
in their own contexts. `extensible` is an ordinary identifier. The argument-free `@extensible` attribute \
applies to data and record declarations. Outside their defining package, patterns must cover future \
shapes with an unguarded variable or `_`. The argument-free `@opaque` attribute applies to public or \
package-public data and record declarations. It exposes the type and ordinary values while restricting \
constructors, record updates, representation patterns, and field accessors to the declaring module. \
Other modules of the same package are outside this boundary; use public construction and inspection functions.\n\n\
A physical line break immediately after `return` always ends the statement, even inside parentheses \
or before an operator on the next line. Comments and blank lines do not change this rule. \
For an ordinary `return`, start the required value on the same physical line (otherwise E0201). Once the value \
has started, ordinary multiline continuation is allowed after operators, inside parentheses or \
call arguments, and after `then`. A short lambda must still fit on one physical line.\n\n\
`try e or return` explicitly returns a failure to the caller, with the same types and evaluation \
as bare `try e`. Bare try is permanently fixed to returning failure; it never infers an exit. \
Prefer explicit return in reusable functions, libraries, and callbacks, and die in entry points \
that should end the run. Neither returning form requires Show. The return action takes no value. \
`TryOperand` includes the whole expression, including \
pipes, but stops before `or return` or `or die` at the same depth. A nested `try` takes its own action first; \
parentheses, arguments, lambdas, and blocks have their own expression boundaries. Other `or` \
expressions stay Boolean operators. Line breaks before and after `or` continue the expression; \
a line break immediately after the action's `return` ends it, even inside parentheses. Put \
a comma or closing delimiter on that same line. Parenthesize an explicit try before continuing \
it with an operator, call, or type application: `(try r or return) + 1`. The formatter preserves \
bare and explicit forms.\n\n\
`try e or die` and `try e or die(message)` keep the enclosing return type unrestricted and add \
`Process.Exit`. Import `Benitoite.Unofficial.IO.Process` to write `uses Process.Exit`; the internal \
dependency does not import that name. Result errors require `Trait.Show`; Option does not. The optional \
message must be a pure String. Success evaluates neither message nor Show. Failure evaluates the \
message, then Show (or a fixed cause for None), then `Process.exit(1)`. Start the message's opening \
parenthesis on the same physical line as `die`. Outside parentheses, a line break after `die` or its \
message ends the statement. Direct `return`, `try`, and outer `resume` are forbidden in the message; \
a lambda written there has its own return boundary. A short lambda must include the entire message \
on its physical line. The default exit cancels remaining tasks, releases resources, transfers \
output, then reports the source location, optional message, and cause once, with status 1. \
No Console.Write is required for this host report. Release and flush failures follow as supplements \
without changing status 1. A Process.Exit handler receives the ordinary exit code; the handled \
call's report is discarded and never attached to a later exit. A test using die fails and the runner \
continues with the next test. Purity does not guarantee termination of message or Show, and \
static checking does not guarantee intended results or success of external operations.\n\n\
A short lambda contains exactly one statement, and the entire lambda (including its header and \
any nested syntax) must fit on one physical line. Its expression uses the ordinary precedence; \
outer commas, closing delimiters, branch/block boundaries, and the end of the line or file end it. \
Use `return` to return a value. For a multiline body, start the body on the line after the header \
and close it with `end lambda`. A body starting on the header's last line takes an explicit \
`end lambda` only immediately after its statement on that same physical line. It never takes a terminator \
on a later line; blank lines do not affect which lambda a terminator closes. \
When either lambda in a directly nested pair omits its terminator, parenthesize the inner lambda. \
Call arguments and binding statements provide independent boundaries. \
Prefer the short form for a one-statement body; explicit terminators are valid and the formatter \
preserves the chosen form. Before adding another statement, start the body after the header and add \
`end lambda`.\n\n\
For selecting a value or action, prefer `match`. Use `if` without `else` for conditional work or \
an early return. `else`, `else if`, and `shadow` are valid but are discouraged; these recommendations \
add no warnings. Prefer a fresh `bind` name for each new value. Preserve condition evaluation count \
and order, evaluate only the selected branch, and keep the target of `return`; nest boolean matches \
for effectful conditions instead of moving them into guards. For a final catch-all branch, prefer \
an ordinary binding name such as `other` or `otherCode` that does not collide with outer local names \
or visible constants, and put no unreachable branch after it. `case _ ->` is valid. This advice \
does not apply to `_` inside constructors, discarded bindings, or partial applications.\n\n\
Function types require a name for every parameter. Ordinary functions with two or more parameters \
require named arguments; single-parameter functions accept either positional or named arguments. \
Parameter names must match even for a single positional higher-order argument. \
Ordinary calls accept named values such as `f(b: readB(), a: readA())`. Labels name parameters; \
they do not refer to local variables. The callee is evaluated first, then argument expressions \
in source order; only the saved values are placed in declaration order. Unknown, repeated, missing, \
or mixed named/positional arguments are errors. Function-type parameter names and lambda parameter \
names must match the contract; names are never inferred from the order of call labels. Direct data \
constructors use positional fields, while record construction uses named fields. \
Calls through an unannotated parameter wait for a known contract from constraints in the same \
function body. If the names and order remain unknown, E0455 requires a function-type annotation \
with parameter names, even for an unused lambda or a single positional argument. Contracts are \
not generalized or supplied later by callers of an already checked function. \
Named holes preserve the original parameter names in source order: `f(b: _, a: _)` creates a \
`function(b: B, a: A) -> R`. The callee and fixed arguments run inside that generated function, \
when it is called; `return` and `try` target it, and `resume` cannot cross its boundary. A pipe \
first evaluates its left side once, then its right callee and explicit arguments. Without direct \
holes it supplies parameter 0: `xs |> List.map(f: action)`. Explicitly supplying that parameter \
is a duplicate; remaining parameters require labels. With direct holes, or a parenthesized right \
side, the pipe instead calls the resulting function with one argument. It never fills an arbitrary \
free position or automatically partially applies a function. Constructor values use `arg1`, `arg2`, \
etc.; record constructor values use field names. Direct constructor holes keep their original \
position names.";
    pub const DIAG_TITLE: &str = "# Benitoite diagnostic codes";
    pub const DIAG_INTRO: &str = "Each diagnostic code with its message template and explanation. \
Words in braces such as `{name}` are filled in when the diagnostic is reported.\n\n\
For argument-label errors, compare the available parameter names in declaration order, but keep \
argument expressions in source order when adding labels. For E0454, match callback names at every \
position or use an explicit lambda wrapper. For E0455, add a function-type annotation with names; \
the order of call labels does not define a contract. See [Common mistakes](common-mistakes.md) \
and [Idioms](idioms.md#calls-callback-contracts-holes-and-pipes) for examples.";
    pub const INDEX_TITLE: &str = "# Benitoite standard library";
    pub const INDEX_INTRO: &str = "The modules of the standard library. Each module has its own file \
in this directory. Unofficial modules may change; their import name changes when they become standard.\n\n\
IOError, NetworkError, Json.ParseError, and Csv.ParseError implement Trait.Show by returning their \
message string unchanged, without added quotes or locations. The first two implementations live \
in Trait; the ParseError implementations live in Json and Csv. Json.Codec.ConversionError is an \
extensible conversion failure; its Show displays the relative path and expected/found kinds, \
without automatically including the input payload or reason. Codec conversions are pure Results. \
A Result error used with `or die` \
requires Show; `or return` and bare try do not. Option's die cause is fixed and needs no Show. \
Explicit Trait.Show.show calls require `import Benitoite.Trait`; die connects its standard \
references internally without adding names to the user's scope.\n\n\
Parameter names in these declarations are part of the function contract. Label every argument of an \
ordinary call with two or more parameters, including calls through function values. Callback names \
and their order must match the nested function type, even for one parameter. For example, List.map \
expects `value`, List.fold expects `acc, value`, and Result.mapError expects `error`. An existing \
function with different names needs an explicit lambda wrapper. See \
[Idioms](../idioms.md#calls-callback-contracts-holes-and-pipes) for examples.";
    pub const INDEX_HEADER: &str = "| Module | Status | Import | Description |\n|---|---|---|---|";
    pub const STATUS_PRELUDE: &str = "standard (prelude)";
    pub const STATUS_STANDARD: &str = "standard";
    pub const STATUS_UNOFFICIAL: &str = "unofficial";
    pub const IMPORT_NONE: &str = "not needed";
    pub const LINE_PRELUDE: &str =
        "Status: standard, in the prelude. It can be used without `import`.";
    pub const LINE_STANDARD: &str = "Status: standard. Import it with `import Benitoite.{name}`.";
    pub const LINE_UNOFFICIAL: &str = "Status: unofficial. Import it with \
`import Benitoite.Unofficial.{name}`. When the module becomes standard, the import name changes to \
`import Benitoite.{name}`.";
    pub const LINE_QUALIFY: &str =
        "Refer to its declarations as `{last}.<name>`, for example `{last}.{example}`.";
    pub const TYPE_DESCRIPTION: &str = "The `{name}` numeric type.";
    pub const LINE_TYPE_NAME: &str =
        "Type: `{name}`. Canonical name: `{canonical}`. Displayed as `{display}`.";
    pub const LINE_TYPE_ALIASES: &str = "Accepted aliases for this type: {aliases}.";
    pub const TYPE_HEADING: &str = "## Type";
    pub const LINE_TYPE_IDENTITY: &str =
        "These names denote the same type; they do not require a conversion.";
    pub const LINE_TYPE_DISTINCT: &str =
        "This is a distinct numeric type. There are no implicit conversions between numeric types.";
    pub const KIND_CHECK: &str = "check";
    pub const KIND_LIMIT: &str = "limit";
    pub const KIND_RUNTIME: &str = "runtime";
    pub const KIND_RESOURCE: &str = "resource";
    pub const KIND_RELEASE: &str = "release";
    pub const KIND_DIE: &str = "die";
    pub const KIND_ARGS: &str = "args";
    pub const KIND_INTERNAL: &str = "internal";
    pub const SEVERITY_ERROR: &str = "error";
    pub const SEVERITY_WARNING: &str = "warning";
    pub const DIAG_KIND: &str = "- Kind:";
    pub const DIAG_MESSAGE: &str = "- Message:";
    pub const DIAG_LABEL: &str = "- Label:";
    pub const CODE_FENCE: &str = "```benitoite";
    pub const BUNDLE_HEADER: &str =
        "//! 同梱の Agent Skill の埋め込みの一覧（設計書 06-06「Bundled Agent Skill layout」）。
//! 生成の道具（`cargo run -p benitoite-cli --example gen_skill`）が書いたファイルであり、手で直さない。

use super::SkillFile;

/// Skill のすべてのファイル。`path` は Skill の中のパスである。
";
    pub const NO_GRAMMAR_HEADING: &str =
        "the syntax chapter has no heading `Full first-release grammar`";
    pub const NO_GRAMMAR_BLOCK: &str =
        "the grammar section of the syntax chapter has no code block";
    pub const PARSE_FAILED: &str = "cannot parse the standard library source";
}

/// 生成できる参照の文書をすべて作る。`syntax_chapter` は設計書の構文の章（01-02）の Markdown の全文である。
/// 章から文法の節のコードブロックを見つけられないとき、標準ライブラリのソースを構文解析できないときは、理由を返す。
pub fn generate_references(syntax_chapter: &str) -> Result<Vec<GeneratedFile>, String> {
    let mut files = vec![
        GeneratedFile {
            path: "references/grammar.md".to_string(),
            text: grammar(syntax_chapter)?,
        },
        GeneratedFile {
            path: "references/diagnostics.md".to_string(),
            text: diagnostics(),
        },
    ];
    let mut index = format!(
        "{}\n\n{}\n\n{}\n",
        text::INDEX_TITLE,
        text::INDEX_INTRO,
        text::INDEX_HEADER
    );
    for module in STDLIB {
        let name = module.path.join(".");
        let (doc, body) = module_reference(module, &name)?;
        let (status, import) = if module.unofficial {
            (
                text::STATUS_UNOFFICIAL,
                format!("`import Benitoite.Unofficial.{name}`"),
            )
        } else if module.prelude {
            (text::STATUS_PRELUDE, text::IMPORT_NONE.to_string())
        } else {
            (text::STATUS_STANDARD, format!("`import Benitoite.{name}`"))
        };
        index.push_str(&format!(
            "| [{name}]({name}.md) | {status} | {import} | {} |\n",
            first_sentence(&doc)
        ));
        files.push(GeneratedFile {
            path: format!("references/stdlib/{name}.md"),
            text: body,
        });
    }
    files.push(GeneratedFile {
        path: "references/stdlib/index.md".to_string(),
        text: index,
    });
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(files)
}

/// 最初のコードブロックから注釈を除いた文法を作る（設計書 01-02「Full first-release grammar」）。
fn grammar(chapter: &str) -> Result<String, String> {
    let mut lines = chapter.lines();
    let heading_found = lines.any(|line| {
        line.starts_with('#') && line.trim_start_matches('#').trim() == text::GRAMMAR_HEADING
    });
    if !heading_found {
        return Err(text::NO_GRAMMAR_HEADING.to_string());
    }
    // 節の終わり（次の見出し）までに最初のコードブロックを探す。
    let mut in_block = false;
    let mut found = false;
    let mut rules = String::new();
    for line in lines {
        if in_block {
            if line.trim_start().starts_with("```") {
                found = true;
                break;
            }
            let stripped = strip_comments(line);
            if stripped.trim().is_empty() && !line.trim().is_empty() {
                continue;
            }
            rules.push_str(stripped.trim_end());
            rules.push('\n');
        } else if line.trim_start().starts_with("```") {
            in_block = true;
        } else if line.starts_with('#') {
            break;
        }
    }
    if !found {
        return Err(text::NO_GRAMMAR_BLOCK.to_string());
    }
    let rules = rules.trim_matches('\n');
    Ok(format!(
        "{}\n\n{}\n\n```text\n{rules}\n```\n",
        text::GRAMMAR_TITLE,
        text::GRAMMAR_INTRO
    ))
}

/// 一行から `(* … *)` の注釈を除く。注釈は入れ子にならない前提とする。
fn strip_comments(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(start) = rest.find("(*") {
        out.push_str(rest.get(..start).unwrap_or(""));
        let after = rest.get(start..).unwrap_or("");
        rest = match after.find("*)") {
            Some(end) => after.get(end..).and_then(|s| s.get(2..)).unwrap_or(""),
            None => "",
        };
    }
    out.push_str(rest);
    out
}

/// 診断コードの説明（`codes::ALL` の順）。
fn diagnostics() -> String {
    let mut out = format!("{}\n\n{}\n", text::DIAG_TITLE, text::DIAG_INTRO);
    for code in ALL {
        let info = code.info();
        let kind = match info.kind {
            ReportKind::Check => text::KIND_CHECK,
            ReportKind::Limit => text::KIND_LIMIT,
            ReportKind::Runtime => text::KIND_RUNTIME,
            ReportKind::Resource => text::KIND_RESOURCE,
            ReportKind::Release => text::KIND_RELEASE,
            ReportKind::Die => text::KIND_DIE,
            ReportKind::Args => text::KIND_ARGS,
            ReportKind::Internal => text::KIND_INTERNAL,
        };
        let severity = match info.severity {
            Severity::Error => text::SEVERITY_ERROR,
            Severity::Warning => text::SEVERITY_WARNING,
        };
        out.push_str(&format!(
            "\n## {}\n\n{} {kind} ({severity})\n{} {}\n",
            info.id,
            text::DIAG_KIND,
            text::DIAG_MESSAGE,
            info.message
        ));
        if !info.label.is_empty() {
            out.push_str(&format!("{} {}\n", text::DIAG_LABEL, info.label));
        }
        for (key, template) in info.extras {
            out.push_str(&format!("- `{key}`: {template}\n"));
        }
        if !info.explanation.is_empty() {
            out.push_str(&format!("\n{}\n", info.explanation));
        }
    }
    out
}

/// モジュール一つのリファレンス。モジュールの説明と、リファレンスの本文を返す。
fn module_reference(module: &StdlibModuleSource, name: &str) -> Result<(String, String), String> {
    let source = module.text.as_bytes();
    let file = FileId(0);
    let lexed = lex(file, source);
    let parsed = parse(
        file,
        SourceKind::Prelude,
        source,
        resolve_newlines(lexed.tokens),
        lexed.comments,
        lexed.pending,
        &mut IdGen::new(),
    );
    if !lexed.diagnostics.is_empty() || !parsed.diagnostics.is_empty() {
        return Err(format!("{}: {name}", text::PARSE_FAILED));
    }
    let number_names = NUMBER_TYPE_NAMES.iter().find(|names| {
        module.path == [names.canonical]
            || names.aliases.iter().any(|alias| module.path == [*alias])
    });
    let doc = parsed
        .module
        .doc
        .as_ref()
        .map(|d| doc_text(&d.text))
        .unwrap_or_else(|| {
            if number_names.is_some() {
                text::TYPE_DESCRIPTION.replace("{name}", name)
            } else {
                String::new()
            }
        });
    let status = if module.unofficial {
        text::LINE_UNOFFICIAL
    } else if module.prelude {
        text::LINE_PRELUDE
    } else {
        text::LINE_STANDARD
    };
    let mut out = format!("# Benitoite.{name}\n\n{}\n", status.replace("{name}", name));
    // prelude の関数も修飾して使い、非公式のモジュールも名前の最後の要素で修飾する（01-03）。
    let example = parsed
        .module
        .decls
        .iter()
        .filter(|d| d.public.is_some() && d.package.is_none())
        .find_map(|d| decl_name(&d.item));
    if let Some(example) = example {
        let last = module.path.last().copied().unwrap_or(name);
        out.push_str(&format!(
            "\n{}\n",
            text::LINE_QUALIFY
                .replace("{last}", last)
                .replace("{example}", example)
        ));
    }
    if !doc.is_empty() {
        out.push_str(&format!("\n{doc}\n"));
    }
    // ソースに宣言のない組み込みの型も、名前解決と同じ表から同一性を説明する。
    if let Some(names) = number_names {
        out.push_str(&format!(
            "\n{}\n\n{}\n",
            text::TYPE_HEADING,
            text::LINE_TYPE_NAME
                .replace("{name}", name)
                .replace("{canonical}", names.canonical)
                .replace("{display}", names.display)
        ));
        if !names.aliases.is_empty() {
            let aliases = names
                .aliases
                .iter()
                .map(|alias| format!("`{alias}`"))
                .collect::<Vec<_>>()
                .join(", ");
            out.push_str(&format!(
                "\n{} {}\n",
                text::LINE_TYPE_ALIASES.replace("{aliases}", &aliases),
                text::LINE_TYPE_IDENTITY
            ));
        }
        out.push_str(&format!("\n{}\n", text::LINE_TYPE_DISTINCT));
    }
    if let [name] = module.path
        && let Some(class) = benitoite_core::resolve::builders::BuilderClass::named(name)
    {
        for contract in class.operations() {
            let parameters = contract
                .labels
                .iter()
                .map(|label| match *label {
                    "builder" => format!(
                        "builder: {}{}",
                        class.module(),
                        if *name == "ListBuilder" { "[T]" } else { "" }
                    ),
                    "value" => format!(
                        "value: {}",
                        if *name == "ListBuilder" { "T" } else { "Byte" }
                    ),
                    "values" => "values: List[T]".to_owned(),
                    "bytes" => "bytes: Bytes".to_owned(),
                    "text" => "text: String".to_owned(),
                    "texts" => "texts: List[String]".to_owned(),
                    other => (*other).to_owned(),
                })
                .collect::<Vec<_>>()
                .join(", ");
            out.push_str(&format!(
                "\n```text\n{name}.{}({parameters}) -> {} uses State\n```\n",
                contract.name, contract.result
            ));
        }
    }
    if module.path == [benitoite_core::types::builtin::FAILURE.module] {
        let decl = benitoite_core::types::builtin::FAILURE;
        let s = decl.scheme();
        let type_params = s
            .type_params
            .iter()
            .map(|p| p.name.clone())
            .collect::<Vec<_>>();
        let shown = s.fn_ty().show(&benitoite_core::types::TyNames {
            bindings: &benitoite_core::base::BindingMap::default(),
            adts: &benitoite_core::types::AdtTable::default(),
            effects: &benitoite_core::base::BindingMap::default(),
            type_params: &type_params,
            effect_params: &[],
            range_params: &[],
            clause_ranges: &[],
        });
        out.push_str(&format!(
            "\n```text\n{}.{}[T, E]: {}\n```\n\n{}\n",
            decl.module,
            decl.operation,
            shown,
            text::FAILURE_CONTRACT
        ));
    }
    for decl in &parsed.module.decls {
        if decl.package.is_some() {
            continue;
        }
        let Some(public) = decl.public else {
            continue;
        };
        let Some(head) = decl_head(module.text, public, decl) else {
            return Err(format!("{}: {name}", text::PARSE_FAILED));
        };
        out.push_str(&format!("\n{}\n{head}\n```\n", text::CODE_FENCE));
        if let Some(doc) = &decl.doc {
            out.push_str(&format!("\n{}\n", doc_text(&doc.text)));
        }
    }
    Ok((doc, out))
}

/// 宣言の頭をソースのとおりに切り出す。型の使用条件を示す `@extensible`・`@opaque` だけを `public` の前に残し、
/// `@builtin` などの実装用の属性は含めない。
/// 関数は戻りの型（`uses` があればその終わり）までとし、本体を除く。定数は型までとし、右辺を除く。
/// 型・エフェクト・型クラスは、構成子・操作・メソッドの宣言を含む宣言の全体とする（設計書 06-06「Bundled Agent Skill layout」）。
fn decl_head(source: &str, public: Span, decl: &TopDecl) -> Option<String> {
    let end = match &decl.item {
        Item::Fn(f) => match &f.uses {
            Some(uses) => uses.span.end,
            None => f.ret.span().end,
        },
        Item::Const(c) => c.ty.span().end,
        Item::Data(d) => d.span.end,
        Item::Alias(a) => a.span.end,
        Item::ExternalType(d) => d.span.end,
        Item::Record(r) => r.span.end,
        Item::Trait(t) => t.span.end,
        Item::Effect(e) => e.span.end,
        Item::Impl(_) | Item::Error(_) => return None,
    };
    let start = usize::try_from(public.start.0).ok()?;
    let end = usize::try_from(end.0).ok()?;
    let head = source.get(start..end)?.trim_end();
    let Some(attr) = decl
        .attrs
        .iter()
        .find(|attr| matches!(attr.name.text.as_str(), "extensible" | "opaque"))
    else {
        return Some(head.to_string());
    };
    let attr_start = usize::try_from(attr.span.start.0).ok()?;
    let attr_end = usize::try_from(attr.span.end.0).ok()?;
    Some(format!("{}\n{head}", source.get(attr_start..attr_end)?))
}

/// 宣言の名前（修飾の例に使う）。
fn decl_name(item: &Item) -> Option<&str> {
    let name = match item {
        Item::Fn(f) => &f.name,
        Item::Const(c) => &c.name,
        Item::Data(d) => &d.name,
        Item::Alias(a) => &a.name,
        Item::ExternalType(d) => &d.name,
        Item::Record(r) => &r.name,
        Item::Trait(t) => &t.name,
        Item::Effect(e) => &e.name,
        Item::Impl(_) | Item::Error(_) => return None,
    };
    Some(&name.text)
}

/// 接頭辞直後の一空白だけを除き、例や期待出力の字下げを保つ（設計書 02-02「Position mapping for doc comments」）。
fn doc_text(text: &str) -> String {
    text.lines()
        .map(|line| line.strip_prefix(' ').unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

/// 説明の最初の文。改行を空白にし、逆引用符の外にある最初の「. 」までとする。表の区切りの `|` は逃がす。
fn first_sentence(doc: &str) -> String {
    let flat = doc.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut in_code = false;
    let mut cut = None;
    let mut chars = flat.char_indices().peekable();
    while let Some((pos, c)) = chars.next() {
        if c == '`' {
            in_code = !in_code;
        } else if c == '.' && !in_code && chars.peek().is_some_and(|&(_, n)| n == ' ') {
            cut = Some(pos);
            break;
        }
    }
    let sentence = match cut {
        Some(pos) => flat.get(..=pos).unwrap_or(&flat).to_string(),
        None => flat.clone(),
    };
    sentence.replace('|', "\\|")
}

/// 埋め込みの一覧 `bundle.rs` の Rust のソースを作る。`paths` は Skill の中のパスの並び（手で書く文書と生成物と
/// ライセンス文）で、この順に `FILES` に並べる。書く前に rustfmt の書き方に揃えた文字列を返す。
pub fn bundle_source(paths: &[String]) -> String {
    let mut out = String::from(text::BUNDLE_HEADER);
    if paths.is_empty() {
        out.push_str("pub const FILES: &[SkillFile] = &[];\n");
        return out;
    }
    out.push_str("pub const FILES: &[SkillFile] = &[\n");
    for path in paths {
        // ライセンス文はリポジトリの根に、ほかは処理系のクレートの `skill/` に置く（設計書 06-06「Bundled Agent Skill layout」）。
        let source = if path.starts_with("LICENSE") {
            format!("../../../../../../{path}")
        } else {
            format!("../../../../skill/{path}")
        };
        out.push_str(&format!(
            "    SkillFile {{\n        path: \"{path}\",\n        text: include_str!(\"{source}\"),\n    }},\n"
        ));
    }
    out.push_str("];\n");
    out
}

#[cfg(test)]
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn first_sentence_ignores_periods_inside_backticks() {
        assert_eq!(
            first_sentence("Values made with `lazy ... end lazy`. The type is shared."),
            "Values made with `lazy ... end lazy`."
        );
        assert_eq!(first_sentence("One. Two."), "One.");
        assert_eq!(first_sentence("a | b"), "a \\| b");
    }

    #[test]
    fn doc_lines_lose_leading_spaces() {
        assert_eq!(doc_text(" One\n two"), "One\ntwo");
        assert_eq!(
            doc_text(
                " ```benitoite check\n   const text: String = \"猫\"\n \n ```\n ```output\n   猫\n \n ```"
            ),
            "```benitoite check\n  const text: String = \"猫\"\n\n```\n```output\n  猫\n\n```"
        );
    }

    #[test]
    fn grammar_without_heading_is_an_error() {
        assert!(generate_references("# 構文\n\n```text\nA = B .\n```\n").is_err());
    }

    #[test]
    fn grammar_heading_without_block_is_an_error() {
        let chapter =
            "### Full first-release grammar\n\ntext\n\n### Next\n\n```text\nA = B .\n```\n";
        assert!(generate_references(chapter).is_err());
    }

    #[test]
    fn comments_and_lines_left_empty_are_removed() {
        let chapter = "### Full first-release grammar\n\n```text\n(* EBNF note *)\nA = B . (* inline note *)\n\nC = D .\n```\n";
        let files = generate_references(chapter).unwrap();
        let grammar = files
            .iter()
            .find(|f| f.path == "references/grammar.md")
            .unwrap();
        assert!(grammar.text.contains("```text\nA = B .\n\nC = D .\n```"));
    }
}
