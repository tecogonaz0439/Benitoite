//! `benitoite ide`: エージェント向けのコードの探索と操作の CLI の口。
//!
//! 引数の解釈、ワークスペースのファイルの集め方、テキストと JSON の描画を受け持つ。
//! 問い合わせの本体は `benitoite_core::ide` にあり、ここはその結果を描くアダプタである。
//! `ide` は利用者のコードを実行せず、VM を起動しない。

use std::ffi::OsString;

use benitoite_core::ide::Status;

use crate::cli::CliEnv;

pub mod args;
pub mod definition;
pub mod diagnostics;
pub mod doc;
pub mod effects;
pub mod help;
pub mod hover;
pub mod obligations;
pub mod outline;
pub mod query;
pub mod references;
pub mod rename;
pub mod report;
pub mod search_type;
pub mod workspace;

/// 報告の文言（設計書 02-10「Message language」）。
pub mod text {
    /// 処理系の不具合の報告の段の名前
    pub const STAGE_IDE: &str = "ide";
    pub const MISSING_OPERATION: &str = "missing `ide` operation";
    pub const UNKNOWN_OPERATION: &str = "unknown `ide` operation `{name}`";
    pub const MISSING_ARGUMENT: &str = "missing argument for `ide {operation}`";
    pub const MISSING_OPTION_VALUE: &str = "`{name}` takes a value; write `{name}=<value>`";
    /// 使い方の誤りの JSON の `kind`（操作が分からないとき）
    pub const USAGE_KIND: &str = "ideUsage";
    pub const FILE_NOT_IN_WORKSPACE: &str = "file `{path}` is not in the workspace";
    pub const WORKSPACE_FILES_HELP: &str = "the workspace is the `.bnt` files under `{root}`, collected as `benitoite test` collects a directory";
    pub const POSITION_OUTSIDE_FILE: &str = "line {line}, column {column} is outside `{path}`";
    pub const LINE_OUTSIDE_FILE: &str = "line {line} is outside `{path}`";
    pub const RELOCATED_FROM_WORKSPACE_ENTRY: &str =
        "reported when `ide` read every module of the workspace";
    pub const HASH_MISMATCH_NOTE_ONE: &str =
        "`ide` did not read the module files of the workspace ({count} file)";
    pub const HASH_MISMATCH_NOTE_MANY: &str =
        "`ide` did not read the module files of the workspace ({count} files)";
    pub const DEPENDENCY_ALIAS_FAILED: &str =
        "dependency `{alias}` could not be loaded, so this file was not read";
    pub const STDLIB_PREFIXED_FILE: &str = "module names starting with `Benitoite` refer to the standard library, so this file cannot be imported";
    /// テキストの形式の誤りと警告の見出し。`{severity}` は `error` か `warning`
    pub const MESSAGE_HEADING: &str = "{severity}({kind}): {message}\n";
    pub const MESSAGE_LOCATION: &str = "  --> {position}\n";
    pub const MESSAGE_NOTE_AT: &str = "  = note: {label} at {position}\n";
    pub const MESSAGE_NOTE: &str = "  = note: {label}\n";
    pub const MESSAGE_HELP: &str = "  = help: {help}\n";
    /// `diagnostics` のテキストの形式の、一覧の範囲の行
    pub const DIAGNOSTICS_PAGE: &str =
        "showing {shown} of {total} diagnostics; write `--offset={next}` for the rest\n";
    /// `diagnostics` のテキストの形式の、最後の段まで検査しなかったプログラムがあるときの行。
    /// 検査したプログラムが一つだけのとき
    pub const DIAGNOSTICS_INCOMPLETE_ONE: &str = "note: 1 program stopped before the last stage (earliest: `{stage}`), so diagnostics of later stages are missing\n";
    /// 検査したプログラムが二つ以上のとき
    pub const DIAGNOSTICS_INCOMPLETE_MANY: &str = "note: {count} of {programs} programs stopped before the last stage (earliest: `{stage}`), so diagnostics of later stages are missing\n";
    /// `diagnostics` のテキストの形式の、最後の件数の行
    pub const DIAGNOSTICS_SUMMARY: &str = "diagnostics: {errors}, {warnings}\n";
    pub const ERRORS_ONE: &str = "{count} error";
    pub const ERRORS_MANY: &str = "{count} errors";
    pub const WARNINGS_ONE: &str = "{count} warning";
    pub const WARNINGS_MANY: &str = "{count} warnings";
    pub const NOT_FOUND: &str = "cannot find `{target}` in the workspace";
    pub const SIMILAR_NAME_AT: &str = "a similar name exists: `{name}` at {position}";
    pub const SIMILAR_NAME: &str = "a similar name exists: `{name}`";
    pub const AMBIGUOUS: &str = "`{target}` names more than one declaration";
    pub const NO_NAME_AT_POSITION: &str = "there is no name at `{target}`";
    pub const NOT_RESOLVED: &str =
        "cannot tell what `{target}` names, because the check stopped before name resolution";
    pub const UNRESOLVED_HELP: &str =
        "`benitoite ide diagnostics` shows the errors that stopped the check";
    pub const NO_DECLARATION_AT_POSITION: &str =
        "the name at `{target}` does not name a declaration";
    /// 位置に名前が無いときに添える、その行の名前
    pub const NAME_ON_LINE: &str = "name `{name}` on this line";
    /// `references` のテキストの形式の見出し。`{declared}` は [`DECLARED_AT`] か空
    pub const REFERENCES_ONE: &str = "{count} reference to {kind} `{name}`{declared}\n";
    pub const REFERENCES_MANY: &str = "{count} references to {kind} `{name}`{declared}\n";
    pub const DECLARED_AT: &str = " (declared at {position})";
    pub const REFERENCE_LINE: &str = "{position}  in {enclosing}  ({role})\n";
    /// `--include-declaration` の、囲む宣言の無い宣言の所（トップレベルの宣言）
    pub const DECLARATION_LINE: &str = "{position}  ({role})\n";
    pub const REFERENCES_GROUP: &str = "{enclosing}: {count}\n";
    /// `--include-declaration` と `--group-by=declaration` の、トップレベルの宣言の所のまとまり
    pub const REFERENCES_GROUP_DECLARATION: &str = "declaration at {position}: {count}\n";
    /// 同じ名前の囲む宣言が二つ以上のファイルにあるときの、ファイルを添えた行
    pub const REFERENCES_GROUP_IN_FILE: &str = "{enclosing} ({file}): {count}\n";
    /// 名前解決の誤りで止まったプログラムがあるときの `references` のテキストの形式の行
    pub const REFERENCES_NAME_ERRORS_ONE: &str =
        "note: 1 name resolution error in the workspace, so the references may be incomplete\n";
    pub const REFERENCES_NAME_ERRORS_MANY: &str = "note: {count} name resolution errors in the workspace, so the references may be incomplete\n";
    /// 囲む宣言の無い所（モジュールの頭）
    pub const MODULE_HEADER: &str = "module header";
    /// `--include-declaration` の宣言の所の使い方の種類
    pub const DECLARATION_ROLE: &str = "declaration";
    /// `definition` のテキストの形式の見出し
    pub const DEFINITION_HEADING: &str = "{kind} {name}  {position}\n";
    /// ソースに宣言の無い名前の位置の代わり
    pub const NO_SOURCE: &str = "(no source)";
    /// `doc` のテキストの形式のモジュールの見出し
    pub const DOC_MODULE: &str = "module {name}  ({file})\n";
    /// `doc` のテキストの形式の宣言の見出し
    pub const DOC_HEADING: &str = "{kind} {name}  ({visibility}, {position})\n";
    /// `doc` のテキストの形式の宣言したエフェクト
    pub const DOC_EFFECTS: &str = "uses: {effects}\n";
    /// `doc --brief` の宣言の一行と、それに続ける説明の最初の一文
    pub const DOC_BRIEF_LINE: &str = "{name}: {signature}";
    pub const DOC_BRIEF_DOC: &str = "  // {doc}";
    /// `doc` のグロブに合う宣言が無いとき
    pub const DOC_NO_MATCH: &str = "no declaration in the workspace matches `{query}`";
    /// `doc` のテキストの形式の宣言の見出しの、`@opaque` を付けた型の印（公開の水準に続ける）
    pub const DOC_OPAQUE: &str = ", @opaque";
    /// `doc` のテキストの形式の、範囲の外の結果があるときの行
    pub const DOC_PAGE: &str =
        "showing {shown} of {total} results; write `--offset={next}` for the rest\n";
    /// `outline` のテキストの形式のファイルの見出し
    pub const OUTLINE_MODULE_FILE: &str = "{file} (module {module})\n";
    pub const OUTLINE_ENTRY_FILE: &str = "{file}\n";
    /// `outline --references` の宣言ごとの参照の数
    pub const OUTLINE_REFERENCES_ONE: &str = "  [{count} reference]";
    pub const OUTLINE_REFERENCES_MANY: &str = "  [{count} references]";
    /// `outline` の引数がモジュールとディレクトリの両方に当たったとき
    pub const MODULE_AND_DIRECTORY: &str =
        "`{name}` names both a module and a directory; showing the module";
    pub const MODULE_AND_DIRECTORY_HELP: &str = "write `{directory}` to show the directory";
    /// `hover` のテキストの形式の宣言の見出し（`doc` の見出しと同じ形）
    pub const HOVER_HEADING: &str = "{kind} {name}  ({visibility}, {position})\n";
    /// `hover` のテキストの形式の局所の束縛の一行。`{binding}` は束縛の種類（`parameter`・`bind` など）
    pub const HOVER_LOCAL: &str = "local {name}: {type}  ({binding}, {position})\n";
    /// `hover` のテキストの形式の名前でない式の見出し。`{syntax}` は JSON の `expression.syntax`
    pub const HOVER_EXPRESSION: &str = "{syntax} expression  {position}\n";
    pub const HOVER_TYPE: &str = "type: {type}";
    pub const HOVER_TYPE_ARGUMENTS: &str = "type arguments: {arguments}";
    pub const HOVER_EFFECTS: &str = "effects: {effects}";
    pub const HOVER_NO_EFFECTS: &str = "none";
    pub const HOVER_PREDICATE: &str = "predicate: {predicate}";
    /// 型が誤りを含むか決まらなかった式と型引数
    pub const HOVER_UNKNOWN: &str = "unknown";
    /// `effects` の対象を省いたのに、根の `main.bnt` に関数 `main` が無いとき
    pub const EFFECTS_NO_MAIN: &str = "cannot find the function `main` in `main.bnt` at the workspace root; write the function to inspect";
    /// `effects` の対象が関数でもラムダでもないとき
    pub const EFFECTS_NOT_FUNCTION: &str = "`{target}` does not name a function or a lambda";
    /// 対象を読んだプログラムが型検査まで進まなかったとき
    pub const EFFECTS_UNCHECKED: &str =
        "cannot tell the effects of `{target}`, because the check stopped before type checking";
    /// `effects` のテキストの形式の見出し
    pub const EFFECTS_HEADING: &str = "{kind} {name}  {position}\n";
    pub const EFFECTS_LAMBDA_HEADING: &str = "lambda  {position}\n";
    /// 宣言したエフェクトの上限
    pub const EFFECTS_DECLARED: &str = "  declared: {effects}\n";
    pub const EFFECTS_NONE: &str = "none";
    /// 範囲を書いた上限
    pub const EFFECTS_BOUNDS: &str = "  bounds: {bounds}\n";
    /// ファイルの `uses` から入ったエフェクト
    pub const EFFECTS_FILE_USES: &str = "  from the file's uses: {effect}  {position}\n";
    /// 型の誤りなどで本体の検査が型の表を埋めずに終わり、本体の出どころを決められなかったとき
    pub const EFFECTS_UNFINISHED: &str =
        "\n  the origins are unknown, because the body has a type error\n";
    /// 本体を検査しない関数（標準ライブラリの関数、本体の無い関数）
    pub const EFFECTS_NO_CHECKED_BODY: &str =
        "\n  the origins are unknown, because the check does not read a body of this function\n";
    /// 本体からエフェクトが入らないとき
    pub const EFFECTS_NO_ORIGINS: &str = "\n  no effect comes from the body\n";
    /// `--effect` で絞ったエフェクトが本体から入らないとき
    pub const EFFECTS_NO_ORIGINS_OF: &str = "\n  no origin of `{effect}` comes from the body\n";
    /// エフェクト一つの見出し（外へ出るもの、全て捕まえたもの）
    pub const EFFECTS_ENTRY: &str = "  {effect}\n";
    pub const EFFECTS_ENTRY_HANDLED: &str = "  {effect}  (handled, does not escape)\n";
    /// 出どころの節の行
    pub const EFFECTS_NODE: &str = "{position}  {label}  ({kind})";
    pub const EFFECTS_HANDLED_BY: &str = "  handled by the handle at {position}";
    pub const EFFECTS_SYNTAX_WITH: &str = "with";
    pub const EFFECTS_SYNTAX_DIE: &str = "or die";
    /// 呼ぶ束縛の決まらない呼び出し（関数の値の式の呼び出しなど）
    pub const EFFECTS_NO_CALLEE: &str = "(call)";
    pub const EFFECTS_KIND_OPERATION: &str = "operation";
    pub const EFFECTS_KIND_OPERATION_OF: &str = "operation of {effect}";
    pub const EFFECTS_KIND_CALL: &str = "call";
    pub const EFFECTS_KIND_INSTANTIATION: &str = "effect variable instantiated by this argument";
    pub const EFFECTS_KIND_TRAIT: &str = "trait method";
    /// 型クラスのメソッドの節の、辞書の出どころの行
    pub const EFFECTS_IMPLEMENTATION_FUNCTION: &str =
        "implementation: {implementation}  function {function}  {position}";
    pub const EFFECTS_IMPLEMENTATION: &str = "implementation: {implementation}";
    pub const EFFECTS_CONSTRAINT: &str =
        "constraint: {position}  (the implementation depends on the caller)";
    pub const EFFECTS_KIND_SYNTAX: &str = "syntax";
    pub const EFFECTS_KIND_RECURSIVE: &str = "recursive";
    /// `obligations` の名前の形の対象が関数でないとき
    pub const OBLIGATIONS_NOT_FUNCTION: &str = "`{target}` does not name a function";
    /// 答えに使うプログラムが型検査まで進まなかったとき
    pub const OBLIGATIONS_UNCHECKED: &str = "cannot tell the refinement obligations of `{target}`, because the check stopped before type checking";
    /// 関数の本体の検査が型の表を埋めずに終わり、義務を判定しなかったとき
    pub const OBLIGATIONS_UNFINISHED: &str =
        "the refinement obligations are unknown, because the body has a type error\n";
    /// 検査が本体を読まない関数（外部の関数、標準ライブラリの関数）のとき
    pub const OBLIGATIONS_NO_CHECKED_BODY: &str = "the refinement obligations are unknown, because the check does not read a body of this function\n";
    /// ファイルと位置の対象の、本体の検査が型の表を埋めずに終わった定義（定義ごとの一行）
    pub const OBLIGATIONS_UNFINISHED_OF: &str =
        "the refinement obligations of `{name}` are unknown, because the body has a type error\n";
    /// ファイルと位置の対象の、検査が本体を読まない定義（定義ごとの一行）
    pub const OBLIGATIONS_NO_CHECKED_BODY_OF: &str = "the refinement obligations of `{name}` are unknown, because the check does not read a body of this function\n";
    /// 対象に義務が無いとき（`--failed` では、証明できなかった義務が無いとき）
    pub const OBLIGATIONS_NONE: &str = "no refinement obligation\n";
    pub const OBLIGATIONS_NONE_FAILED: &str = "no refinement obligation that is not proved\n";
    /// `obligations` のテキストの形式の、一覧の範囲の行
    pub const OBLIGATIONS_PAGE: &str =
        "showing {shown} of {total} obligations; write `--offset={next}` for the rest\n";
    /// 義務一つの見出しと、求める条件・事実・反例・入口ごとの判定の行
    pub const OBLIGATIONS_HEADING: &str = "{position}  {verdict}  {site}\n";
    pub const OBLIGATIONS_REQUIRES: &str = "  requires: {requires}\n";
    pub const OBLIGATIONS_KNOWN: &str = "  known:    {known}\n";
    pub const OBLIGATIONS_COUNTEREXAMPLE: &str = "  counterexample: {assignments}\n";
    pub const OBLIGATIONS_VARIANTS: &str = "  verdicts by entry: {variants}\n";
    /// 名前で示せない値（引数のスロット、名前の無い値）を読む求める条件
    pub const OBLIGATIONS_HIDDEN: &str = "(a condition on call arguments or unnamed values)";
    /// 描けなかった事実の数（E0474 の既知の事実の注記と同じ句）
    pub const OBLIGATIONS_HIDDEN_FACTS: &str =
        "{count} that refer to call arguments or unnamed values";
    /// 入口ごとの判定の、モジュールのファイルを全て読む仮の入口の名前
    pub const OBLIGATIONS_WORKSPACE_ENTRY: &str = "(workspace modules)";
    /// `rename` の拒む理由ごとの文
    pub const RENAME_OUTSIDE_WORKSPACE: &str = "`{name}` is declared outside the workspace (in the standard library, a dependency, or the built-in declarations), so it cannot be renamed";
    pub const RENAME_IMPORT_WITHOUT_ALIAS: &str = "`{name}` is the last segment of the module path in the `import`, so renaming it would move the file";
    pub const RENAME_IMPORT_WITHOUT_ALIAS_HELP: &str =
        "write `import {module} as {name}` with `as`, then rename the alias `{name}` to `{new}`";
    pub const RENAME_TESTER: &str =
        "`{name}` is a tester made from a constructor name, so it cannot be renamed by itself";
    pub const RENAME_TESTER_HELP: &str =
        "rename the constructor; its tester and the uses of the tester are renamed with it";
    pub const RENAME_TESTER_RELATED: &str = "the constructor";
    pub const RENAME_CONTRACT: &str =
        "`{name}` cannot be renamed because it is part of a function contract";
    pub const RENAME_LAMBDA_HELP: &str =
        "the contract name cannot be changed; add `bind {new} <- {name}` at the start of the body";
    pub const RENAME_FUNCTION_CONTRACT_HELP: &str =
        "the parameter names of a function type are the names that callers and lambdas use";
    pub const RENAME_FUNCTION_VALUE_RELATED: &str = "the function is used as a value";
    pub const RENAME_KEEP_HELP: &str =
        "keep the parameter name; add `bind {new} <- {name}` at the start of the body";
    pub const RENAME_HOLE_RELATED: &str = "the parameter is a hole of this partial application";
    pub const RENAME_HOLE_HELP: &str = "the hole names the parameter of the function that the partial application makes; write the call without the hole first";
    pub const RENAME_TRAIT_PARAMETER: &str = "`{name}` cannot be renamed because the implementations of a trait method follow the parameter names that the trait declares";
    pub const RENAME_IMPL_FUNCTION: &str = "`{name}` is a function of an implementation, whose name must be the name of the trait method";
    pub const RENAME_IMPL_FUNCTION_HELP: &str = "rename the trait method `{method}`; the functions of all its implementations are renamed with it";
    pub const RENAME_IMPL_FUNCTION_HELP_PLAIN: &str =
        "rename the trait method; the functions of all its implementations are renamed with it";
    pub const RENAME_KEEP_IN_IMPLEMENTATIONS_HELP: &str = "keep the parameter name; add `bind {new} <- {name}` at the start of the body of each implementation";
    pub const RENAME_IMPL_FUNCTION_RELATED: &str = "the trait method";
    pub const RENAME_OPERATION_PARAMETER: &str = "`{name}` cannot be renamed because the `handle` clauses follow the parameter names of the operation";
    pub const RENAME_CONSTRUCTOR_VALUE: &str = "`{name}` cannot be renamed because the record constructor is used as a value, where the field names are the parameter names of a function type";
    pub const RENAME_CONSTRUCTOR_VALUE_RELATED: &str = "the record constructor is used as a value";
    pub const RENAME_EXTERNAL_TYPE: &str = "`{name}` cannot be renamed because its type reaches an external function, whose field and constructor names are matched with the component";
    pub const RENAME_EXTERNAL_TYPE_RELATED: &str = "the external function";
    pub const RENAME_ENTRY_MAIN: &str = "`main` of an entry file starts the program, and `ide` does not check a renamed or a new `main`";
    /// 新しい名前の誤り
    pub const RENAME_NOT_IDENTIFIER: &str = "`{new}` is not a name; a name is ASCII letters, digits and `_`, and does not begin with a digit";
    pub const RENAME_KEYWORD: &str = "`{new}` is a keyword";
    pub const RENAME_RECORD_FIELD: &str =
        "`record` cannot name a record field, because `(record: ...)` reads as a list of fields";
    pub const RENAME_WRONG_CASE_UPPER: &str =
        "`{new}` cannot name this {kind}; its name begins with an uppercase letter";
    pub const RENAME_WRONG_CASE_LOWER: &str =
        "`{new}` cannot name this {kind}; its name begins with a lowercase letter or `_`";
    pub const RENAME_SAME_NAME: &str = "`{new}` is the current name";
    /// 書き換えた後の検査の誤りと、増えた警告
    pub const RENAME_POST_CHECK_FAILED: &str =
        "renaming `{name}` to `{new}` makes the workspace fail the check";
    pub const RENAME_WARNINGS_INCREASED: &str =
        "renaming `{name}` to `{new}` adds warnings to the check";
    pub const RENAME_POST_CHECK_HELP: &str =
        "the diagnostics show the rewritten sources; choose another name or change the code first";
    /// 参照の先が変わる
    pub const RENAME_REFERENCES_CHANGED: &str =
        "renaming `{name}` to `{new}` changes what other names refer to";
    pub const RENAME_CHANGED_RELATED: &str =
        "refers to {before} before the rename and to {after} after it";
    pub const RENAME_NOTHING: &str = "nothing";
    pub const RENAME_CHANGED_HELP: &str = "choose a name that no other declaration in scope uses";
    /// 書き込む前の検査に誤りがあるとき
    pub const RENAME_PRE_CHECK_ERRORS: &str = "the workspace has errors, so the rename is not checked after rewriting and cannot be applied";
    pub const RENAME_PRE_CHECK_HELP: &str =
        "`benitoite ide diagnostics` shows the errors; fix them and run `ide rename` again";
    /// テキストの形式の要約の行
    pub const RENAME_SUMMARY: &str =
        "= {edits} in {files}; {pre}check after rename: {post}; references preserved: {refs}\n";
    pub const RENAME_SUMMARY_PRE_ERROR: &str = "check before rename: error; ";
    pub const RENAME_READ_CHANGED: &str =
        "`{path}` changed while the workspace was being checked; run `ide rename` again";
    pub const RENAME_UNKNOWN_DECLARATION: &str = "a declaration that the check does not name";
    pub const RENAME_DECLARED_AT: &str = "{name} declared at {position}";
    pub const RENAME_EDITS_ONE: &str = "1 edit";
    pub const RENAME_EDITS_MANY: &str = "{count} edits";
    pub const RENAME_FILES_ONE: &str = "1 file";
    pub const RENAME_FILES_MANY: &str = "{count} files";
    pub const RENAME_MENTIONS_ONE: &str =
        "= 1 mention in comments and strings left unchanged: {positions}\n";
    pub const RENAME_MENTIONS_MANY: &str =
        "= {count} mentions in comments and strings left unchanged: {positions}\n";
    pub const RENAME_NOT_APPLIED: &str = "= not applied (preview id: {id})\n";
    pub const RENAME_NOT_APPLIED_RUN_AGAIN: &str =
        "= not applied (run again with --apply --expect={id})\n";
    pub const RENAME_APPLIED: &str = "= applied (preview id: {id})\n";
    pub const RENAME_EXPECT_MISMATCH: &str =
        "the edits differ from the preview `{expect}` (now `{id}`), so the rename is not applied";
    pub const RENAME_RUN_AGAIN_HELP: &str = "run `ide rename` without `--apply`, check the edits, and pass the new preview id to `--expect`";
    pub const RENAME_WORKSPACE_CHANGED: &str =
        "the workspace changed after it was checked, so the rename is not applied";
    pub const RENAME_FILE_ADDED: &str = "file added: `{file}`";
    pub const RENAME_FILE_REMOVED: &str = "file removed: `{file}`";
    pub const RENAME_FILE_CHANGED: &str =
        "file changed: `{file}` (SHA-256 {before} when checked, {after} now)";
    pub const RENAME_FILE_UNREADABLE: &str = "cannot read `{file}` again: {reason}";
    pub const RENAME_WRITE_FAILED: &str = "cannot write `{file}`";
    pub const RENAME_OUTSIDE_ROOT: &str =
        "refusing to replace a file through a symbolic link that points outside the workspace";
    pub const RENAME_TEMP_LEFT: &str = "temporary file left: `{path}`";
    pub const RENAME_NOT_RESTORED: &str =
        "could not restore the original contents of `{file}`: {reason}";
    pub const RENAME_RESTORED_HELP: &str =
        "the files replaced before the failure were restored to their original contents";
    pub const RENAME_PUBLIC_DECLARATION: &str =
        "renamed the `public` declaration `{name}`; users outside the workspace are not checked";
    pub const RENAME_PUBLIC_PARAMETER: &str = "renamed a parameter of the `public` {kind} `{function}`; users outside the workspace are not checked";
}

/// `benitoite ide` の後の引数を解釈して実行し、終了状態を返す。
pub fn run_ide_cli(args: Vec<OsString>, env: CliEnv) -> u8 {
    // `--help` は、ほかの引数によらず使い方を標準出力に書く（`benitoite --help` と同じ形）。操作の名前が
    // 分かれば、その操作の使い方を書く
    if args.iter().any(|arg| arg == "--help") {
        let operation = args
            .iter()
            .filter_map(|arg| arg.to_str())
            .find(|arg| !arg.starts_with('-'))
            .and_then(args::Operation::from_name);
        return crate::cli::write_plain(&env.stdout, &help::usage(operation));
    }
    let parsed = match args::parse(args) {
        Ok(parsed) => parsed,
        Err(error) => return usage_error(&env, &error),
    };
    match parsed.operation {
        args::Operation::Diagnostics => diagnostics::run(&parsed, &env),
        args::Operation::Definition => definition::run(&parsed, &env),
        args::Operation::References => references::run(&parsed, &env),
        args::Operation::Outline => outline::run(&parsed, &env),
        args::Operation::Doc => doc::run(&parsed, &env),
        args::Operation::Hover => hover::run(&parsed, &env),
        args::Operation::Effects => effects::run(&parsed, &env),
        args::Operation::Obligations => obligations::run(&parsed, &env),
        args::Operation::Rename => rename::run(&parsed, &env),
        args::Operation::SearchType => search_type::run(&parsed, &env),
    }
}

pub(super) fn usage_error(env: &CliEnv, error: &args::UsageError) -> u8 {
    match error.format {
        args::Format::Json if !error.bad_format => {
            let kind = error
                .operation
                .map_or(text::USAGE_KIND, args::Operation::format_name);
            report::write_json(
                env,
                &report::usage_report(kind, &error.detail),
                Status::UsageError,
            )
        }
        args::Format::Json | args::Format::Text => crate::cli::usage_error(env, &error.detail),
    }
}

#[cfg(test)]
mod tests;
