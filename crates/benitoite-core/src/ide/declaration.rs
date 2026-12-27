//! 宣言の取り出し。`ide doc` と、同梱の Skill の標準ライブラリの文書の生成（設計書 06-06「Bundled Agent
//! Skill layout」）が共有し、二つの表示を食い違わせない。
//!
//! 宣言の頭の切り出し、ソースに通常の宣言の無い標準ライブラリの名前（数値型・構築器・`Failure.raise`）の
//! 表示、説明の最初の文の切り出しを持つ。文書の段落の組み立て（見出しや手書きの文）は呼ぶ側に残す。

use crate::base::{BindingId, BindingMap, BytePos, Span};
use crate::resolve::builders::BuilderClass;
use crate::syntax::ast::{Item, Module, TopDecl};
use crate::typeck::TypeckOutput;
use crate::types::builtin::{BuiltinTypeNames, FAILURE, NUMBER_TYPE_NAMES, effect_name};
use crate::types::{AdtTable, EffectName, TyNames};

/// 宣言の頭をソースのとおりに切り出す。始めは `public` の字句（書かなければ宣言の最初の字句）とし、
/// 型の使用条件を示す `@extensible`・`@opaque` だけをその前に残し、`@builtin` などの実装用の属性と
/// ドキュメントコメントは含めない。
/// 関数は戻りの型（`uses` があればその終わり）までとし、本体を除く。定数は型までとし、右辺を除く。
/// 型・エフェクト・型クラスは、構成子・操作・メソッドの宣言を含む宣言の全体とする（設計書 06-06
/// 「Bundled Agent Skill layout」）。実装と回復した誤りの宣言は `None`。
pub fn declaration_head(source: &str, decl: &TopDecl) -> Option<String> {
    let (start, end) = match &decl.item {
        Item::Fn(f) => (
            f.span.start,
            match &f.uses {
                Some(uses) => uses.span.end,
                None => f.ret.span().end,
            },
        ),
        Item::Const(c) => (c.span.start, c.ty.span().end),
        Item::Data(d) => (d.span.start, d.span.end),
        Item::Alias(a) => (a.span.start, a.span.end),
        Item::ExternalType(d) => (d.span.start, d.span.end),
        Item::Record(r) => (r.span.start, r.span.end),
        Item::Trait(t) => (t.span.start, t.span.end),
        Item::Effect(e) => (e.span.start, e.span.end),
        Item::Impl(_) | Item::Error(_) => return None,
    };
    let start = decl
        .public
        .map(|public: Span| public.start)
        .unwrap_or(start);
    let start = usize::try_from(start.0).ok()?;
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

/// 標準ライブラリのモジュールのソースの `//!` の説明（[`super::query::doc_text`] で整えたもの）。どの
/// プログラムも読まなかったモジュールの一覧に使う。説明が無いか、読めなければ `None`。
pub fn module_doc(source: &str) -> Option<String> {
    use crate::base::{FileId, IdGen, SourceKind};
    let bytes = source.as_bytes();
    let file = FileId(0);
    let lexed = crate::syntax::lexer::lex(file, bytes);
    let parsed = crate::syntax::parser::parse(
        file,
        SourceKind::Prelude,
        bytes,
        crate::syntax::newline::resolve_newlines(lexed.tokens),
        lexed.comments,
        lexed.pending,
        &mut IdGen::new(),
    );
    parsed
        .module
        .doc
        .as_ref()
        .map(|doc| super::query::doc_text(&doc.text))
}

/// 宣言の名前。実装と回復した誤りの宣言は `None`。
pub fn declaration_name(item: &Item) -> Option<&str> {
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

/// 説明の最初の文。改行と続く空白を一つの空白にし、逆引用符の外にある最初の「. 」までとする。
/// 見つからなければ全体。表に入れるための逃がしはしない（呼ぶ側の書式の仕事）。
pub fn first_sentence(doc: &str) -> String {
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
    match cut {
        Some(pos) => flat.get(..=pos).unwrap_or(&flat).to_string(),
        None => flat,
    }
}

/// 標準ライブラリのモジュールのパス（`Benitoite.` を除いたもの）が数値型の名前（正の名前か別名）なら、
/// その名前の表。ソースに型の宣言が無く、名前解決と同じ表から説明する。
pub fn number_type_names(path: &[&str]) -> Option<&'static BuiltinTypeNames> {
    NUMBER_TYPE_NAMES.iter().find(|names| {
        path == [names.canonical] || names.aliases.iter().any(|alias| path == [*alias])
    })
}

/// 数値型の名前の段落（同梱の Skill の文書の「Type」の節の本文）。`name` はモジュールの名前（`Benitoite.` を
/// 除いたもの）。正の名前と表示の名前の段落、別名があれば別名の段落、数値型どうしを変換しない段落の順。
pub fn number_type_paragraphs(name: &str, names: &BuiltinTypeNames) -> Vec<String> {
    let mut paragraphs = vec![
        NUMBER_TYPE_NAME
            .replace("{name}", name)
            .replace("{canonical}", names.canonical)
            .replace("{display}", names.display),
    ];
    if !names.aliases.is_empty() {
        let aliases = names
            .aliases
            .iter()
            .map(|alias| format!("`{alias}`"))
            .collect::<Vec<_>>()
            .join(", ");
        paragraphs.push(format!(
            "{} {NUMBER_TYPE_IDENTITY}",
            NUMBER_TYPE_ALIASES.replace("{aliases}", &aliases)
        ));
    }
    paragraphs.push(NUMBER_TYPE_DISTINCT.to_owned());
    paragraphs
}

const NUMBER_TYPE_NAME: &str =
    "Type: `{name}`. Canonical name: `{canonical}`. Displayed as `{display}`.";
const NUMBER_TYPE_ALIASES: &str = "Accepted aliases for this type: {aliases}.";
const NUMBER_TYPE_IDENTITY: &str =
    "These names denote the same type; they do not require a conversion.";
const NUMBER_TYPE_DISTINCT: &str =
    "This is a distinct numeric type. There are no implicit conversions between numeric types.";

/// 構築器のモジュール（`StringBuilder`・`ListBuilder`・`BytesBuilder`）の操作のシグネチャ。ソースに宣言が無く、
/// 名前解決の構築器の表から作る。ほかのモジュールは空。
pub fn builder_signatures(path: &[&str]) -> Vec<String> {
    let [name] = path else {
        return Vec::new();
    };
    let Some(class) = BuilderClass::named(name) else {
        return Vec::new();
    };
    class
        .operations()
        .iter()
        .map(|contract| {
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
            // 専用の操作はエフェクトを足さないので、`uses` を書かない（設計書 01-07）
            format!(
                "{name}.{}({parameters}) -> {}",
                contract.name, contract.result
            )
        })
        .collect()
}

/// 構築器の操作の名前（`builder_signatures` と同じ順）。
pub fn builder_operations(path: &[&str]) -> Vec<&'static str> {
    let [name] = path else {
        return Vec::new();
    };
    BuilderClass::named(name)
        .map(|class| {
            class
                .operations()
                .iter()
                .map(|contract| contract.name)
                .collect()
        })
        .unwrap_or_default()
}

/// 失敗のモジュールの `raise` のシグネチャ。ソースに宣言が無く、型検査の組み込みの表から作る。
/// ほかのモジュールは `None`。
pub fn failure_signature(path: &[&str]) -> Option<String> {
    if path != [FAILURE.module] {
        return None;
    }
    let scheme = FAILURE.scheme();
    let type_params = scheme
        .type_params
        .iter()
        .map(|p| p.name.clone())
        .collect::<Vec<_>>();
    let shown = scheme.fn_ty().show(&TyNames {
        bindings: &BindingMap::default(),
        adts: &AdtTable::default(),
        effects: &BindingMap::default(),
        type_params: &type_params,
        effect_params: &[],
        range_params: &[],
        clause_ranges: &[],
    });
    Some(format!(
        "{}.{}[T, E]: {}",
        FAILURE.module, FAILURE.operation, shown
    ))
}

/// 名前の範囲が `span` の宣言の頭（記号の `signature`）。トップレベルの宣言は [`declaration_head`]、構成子と
/// 欄はその宣言の字面、メソッド・操作・実装の中の関数は戻りの型（`uses` があればその終わり）までとする。
/// 宣言の構文を持たない束縛（局所の束縛・引数・型パラメータ・モジュール）は `None`。
pub fn signature_at(asts: &[Module], source: &str, span: Span) -> Option<String> {
    let cut = |start: BytePos, end: BytePos| -> Option<String> {
        let start = usize::try_from(start.0).ok()?;
        let end = usize::try_from(end.0).ok()?;
        Some(source.get(start..end)?.trim_end().to_owned())
    };
    let inside =
        |whole: Span| whole.file == span.file && whole.start <= span.start && span.end <= whole.end;
    let top = asts
        .iter()
        .filter(|module| module.file == span.file)
        .flat_map(|module| &module.decls)
        .find(|top| inside(top.span))?;
    let member = match &top.item {
        Item::Data(decl) => decl
            .variants
            .iter()
            .find(|variant| variant.name.span == span)
            .and_then(|variant| cut(variant.span.start, variant.span.end)),
        Item::Record(decl) => decl
            .fields
            .iter()
            .find(|field| field.name.span == span)
            .and_then(|field| cut(field.span.start, field.span.end)),
        Item::Trait(decl) => decl
            .methods
            .iter()
            .find(|method| method.name.span == span)
            .and_then(|method| {
                let end = method
                    .uses
                    .as_ref()
                    .map_or(method.ret.span().end, |uses| uses.span.end);
                cut(method.span.start, end)
            }),
        Item::Effect(decl) => decl
            .ops
            .iter()
            .find(|op| op.name.span == span)
            .and_then(|op| cut(op.span.start, op.ret.span().end)),
        Item::Impl(decl) => decl
            .fns
            .iter()
            .find(|function| function.decl.name.span == span)
            .and_then(|function| {
                let end = function
                    .decl
                    .uses
                    .as_ref()
                    .map_or(function.decl.ret.span().end, |uses| uses.span.end);
                cut(function.decl.span.start, end)
            }),
        Item::Fn(_) | Item::Const(_) | Item::Alias(_) | Item::ExternalType(_) | Item::Error(_) => {
            None
        }
    };
    if member.is_some() {
        return member;
    }
    let name = match &top.item {
        Item::Fn(decl) => decl.name.span,
        Item::Const(decl) => decl.name.span,
        Item::Data(decl) => decl.name.span,
        Item::Alias(decl) => decl.name.span,
        Item::ExternalType(decl) => decl.name.span,
        Item::Record(decl) => decl.name.span,
        Item::Trait(decl) => decl.name.span,
        Item::Effect(decl) => decl.name.span,
        Item::Impl(_) | Item::Error(_) => return None,
    };
    (name == span)
        .then(|| declaration_head(source, top))
        .flatten()
}

/// ソースに宣言の無い標準ライブラリの関数（構築器の操作と `Failure.raise`）のシグネチャ。`module` は
/// 記号のモジュールの名前（`Benitoite.StringBuilder`・`Benitoite.Unofficial.Failure`）。
pub fn builtin_signature(module: &str, name: &str) -> Option<String> {
    let rest = module.strip_prefix("Benitoite.")?;
    let rest = rest.strip_prefix("Unofficial.").unwrap_or(rest);
    let path: Vec<&str> = rest.split('.').collect();
    if name == FAILURE.operation
        && let Some(signature) = failure_signature(&path)
    {
        return Some(signature);
    }
    builder_operations(&path)
        .into_iter()
        .zip(builder_signatures(&path))
        .find(|(operation, _)| *operation == name)
        .map(|(_, signature)| signature)
}

/// 関数・メソッド・実装の中の関数・組み込みの関数の宣言したエフェクトの正規の名前（記号の `effects`）。
/// 並びは型の表のとおりとし、範囲の違う同じエフェクトは一つにする。型付きの失敗は `Failure.Fail[<型>]`、
/// 行の変数はその名前で示す。純粋な関数は空。型検査の表の無いプログラムと、宣言の型の無い束縛は `None`。
/// `qualified` は利用者のエフェクトの束縛の修飾名を返す。型付きの失敗の型の中の範囲変数は、宣言の
/// 範囲パラメータの名前で示す。
pub fn declared_effects(
    types: &TypeckOutput,
    resolved: &crate::resolve::ResolveOutput,
    id: BindingId,
    qualified: impl Fn(BindingId) -> Option<String>,
) -> Option<Vec<String>> {
    let scheme = types.decl_types.get(id)?;
    let type_params = scheme
        .type_params
        .iter()
        .map(|p| p.name.clone())
        .collect::<Vec<_>>();
    let range_params = match resolved.bindings.get(id).map(|binding| binding.decl) {
        Some(crate::resolve::DeclSite::Node(node)) => resolved.range_param_names(node),
        Some(crate::resolve::DeclSite::Table) | None => Vec::new(),
    };
    let names = TyNames {
        bindings: &resolved.bindings,
        adts: &types.adts,
        effects: &types.effects,
        type_params: &type_params,
        effect_params: &scheme.effect_params,
        range_params: &range_params,
        clause_ranges: &[],
    };
    Some(effect_set_names(&scheme.effects, &names, qualified))
}

/// エフェクトの集合の正規の名前の並び。利用者のエフェクトは `qualified` が返す修飾名（返さなければ表示の名前）、
/// 組み込みのエフェクトは組み込みの表の名前、型付きの失敗は `Failure.Fail[<型>]`、行の変数は `names` の
/// エフェクト変数の名前で示す。範囲の違う同じエフェクトは一つにする。
pub fn effect_set_names(
    set: &crate::types::EffectSet,
    names: &TyNames<'_>,
    qualified: impl Fn(BindingId) -> Option<String>,
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |text: String| {
        if !out.contains(&text) {
            out.push(text);
        }
    };
    for name in &set.names {
        let text = match name {
            EffectName::Builtin(effect, _) => effect_name(*effect),
            EffectName::User(effect, _) => qualified(*effect).or_else(|| {
                names
                    .effects
                    .get(*effect)
                    .map(|def| def.display_name.clone())
            }),
        };
        push(text.unwrap_or_else(|| "_".to_owned()));
    }
    for ty in &set.failures {
        push(format!("Failure.Fail[{}]", ty.show(names)));
    }
    for var in &set.vars {
        push(
            names
                .effect_params
                .get(usize::try_from(var.0).unwrap_or(usize::MAX))
                .cloned()
                .unwrap_or_else(|| "_".to_owned()),
        );
    }
    out
}
