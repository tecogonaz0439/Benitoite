use benitoite_cli::cli::tools::formatter::{print, roles};
use benitoite_core::base::FileId;
use benitoite_core::syntax::lexer::lex;
use benitoite_core::syntax::parser::test_support::{
    prepare_named_arguments_module, prepare_named_function_type_module,
};

#[test]
fn prepared_named_arguments_format_labels_comments_and_nested_values() {
    let source = "function main() -> Unit\n target(\n item : [\n 1,\n 2\n ], // keep\n hole : _\n )\nend function\n";
    let module = prepare_named_arguments_module(source);
    let lexed = lex(FileId(0), source.as_bytes());
    let roles = roles::build_roles(&module, &lexed.tokens, source.as_bytes());
    let formatted = print::print(&print::PrintInput {
        text: source.as_bytes(),
        tokens: &lexed.tokens,
        comments: &lexed.comments,
        roles: &roles,
    });
    assert_eq!(
        String::from_utf8(formatted).unwrap(),
        "function main() -> Unit\n  target(\n    item: [\n      1,\n      2\n    ], // keep\n    hole: _\n  )\nend function\n"
    );
}

#[test]
fn prepared_named_function_type_formats_from_each_label() {
    let source = "type F = function(\n cb : function(\n item : Integer\n ) -> Integer,\n value : String\n) -> Unit\n";
    let module = prepare_named_function_type_module(source);
    let lexed = lex(FileId(0), source.as_bytes());
    let roles = roles::build_roles(&module, &lexed.tokens, source.as_bytes());
    let bytes = print::print(&print::PrintInput {
        text: source.as_bytes(),
        tokens: &lexed.tokens,
        comments: &lexed.comments,
        roles: &roles,
    });
    assert_eq!(
        String::from_utf8(bytes).unwrap(),
        "type F = function(\n  cb: function(\n    item: Integer\n  ) -> Integer,\n  value: String\n) -> Unit\n"
    );
}
