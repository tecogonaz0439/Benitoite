//! `benitoite ide --help` と `benitoite ide <operation> --help` の使い方の文。
//!
//! `benitoite --help` と同じく、`Usage:` の行の並びと、`Options:` の表を書く（02-10「Message language」に従い
//! 英語で書く）。

use super::args::{OPERATIONS, Operation};

/// 操作ごとの使い方の行（`benitoite ide` に続ける部分）。
fn usage_line(operation: Operation) -> &'static str {
    match operation {
        Operation::Outline => "outline [<path>|<module>|<dir>]... [--references]",
        Operation::Definition => "definition <target> [--context=<n>] [--full]",
        Operation::References => {
            "references <target> [--include-declaration] [--group-by=declaration]"
        }
        Operation::Hover => "hover <target>",
        Operation::Doc => "doc [<query>...] [--brief]",
        Operation::Diagnostics => "diagnostics [<path>...]",
        Operation::Effects => "effects [<target>] [--effect=<name>] [--depth=<n>]",
        Operation::Obligations => "obligations <target> [--failed]",
        Operation::SearchType => "search-type '<query>' [--scope=workspace|all] [--pure]",
        Operation::Rename => "rename <target> <new-name> [--apply] [--expect=<preview-id>]",
    }
}

/// 操作ごとのオプションの説明の行。
fn option_lines(operation: Operation) -> &'static str {
    match operation {
        Operation::Outline => {
            "  --references              add the number of references to each declaration\n"
        }
        Operation::Definition => {
            "  --context=<n>             add <n> lines before and after the declaration
  --full                    show every line of the declaration
"
        }
        Operation::References => {
            "  --include-declaration     include the declaration itself
  --group-by=declaration    count the uses by the declaration that contains them
"
        }
        Operation::Doc => "  --brief                   show one declaration per line\n",
        Operation::Effects => {
            "  --effect=<name>           keep one effect
  --depth=<n>               follow calls of workspace functions up to <n> levels
"
        }
        Operation::Obligations => "  --failed                  keep the obligations that were not proved\n",
        Operation::SearchType => {
            "  --scope=workspace|all     search the workspace only, or also dependencies and the standard library (default: all)
  --pure                    keep functions without effects
"
        }
        Operation::Rename => {
            "  --apply                   write the edits when every check passes
  --expect=<preview-id>     refuse the edits unless they are the ones previewed with this id
"
        }
        Operation::Hover | Operation::Diagnostics => "",
    }
}

const COMMON_OPTIONS: &str =
    "  --root=<dir>              workspace root (default: the working directory)
  --format=text|json        output format (default: text)
";

const PAGE_OPTIONS: &str = "  --limit=<n>               results to show (default: 100)
  --offset=<n>              results to skip (default: 0)
";

const TARGET_NOTE: &str = "<target> is a position (path:line:column or path:line) or a name (Lib.Price.total, List.map).\n";

const QUERY_NOTE: &str = "<query> is a function type such as 'function[T](List[T]) -> Option[T]'; parameter names may be left out, `_` matches any type, and `uses` narrows the results by effects.\n";

const NOTES: &str = "\
The workspace is the `.bnt` files under the root, collected as `benitoite test` collects a directory.
`ide` does not run the program; only `rename --apply` writes files.
";

// 使い方の行に `<target>` を書く操作か。
fn takes_target(operation: Operation) -> bool {
    match operation {
        Operation::Definition
        | Operation::References
        | Operation::Hover
        | Operation::Effects
        | Operation::Obligations
        | Operation::Rename => true,
        Operation::Outline | Operation::Doc | Operation::Diagnostics | Operation::SearchType => {
            false
        }
    }
}

/// 使い方の文。`operation` が分かればその操作の使い方、分からなければ全ての操作の一覧。
pub fn usage(operation: Option<Operation>) -> String {
    let mut out = String::from("Usage:\n");
    match operation {
        Some(operation) => {
            out.push_str("  benitoite ide ");
            out.push_str(usage_line(operation));
            out.push_str("\n\n");
            if takes_target(operation) {
                out.push_str(TARGET_NOTE);
            }
            if operation == Operation::SearchType {
                out.push_str(QUERY_NOTE);
            }
            out.push_str(NOTES);
            out.push_str("\nOptions:\n");
            out.push_str(COMMON_OPTIONS);
            if operation.lists() {
                out.push_str(PAGE_OPTIONS);
            }
            out.push_str(option_lines(operation));
        }
        None => {
            for operation in OPERATIONS {
                out.push_str("  benitoite ide ");
                out.push_str(usage_line(operation));
                out.push('\n');
            }
            out.push('\n');
            out.push_str(TARGET_NOTE);
            out.push_str(QUERY_NOTE);
            out.push_str(NOTES);
            out.push_str(
                "`benitoite ide <operation> --help` shows the options of one operation.\n",
            );
            out.push_str("\nOptions:\n");
            out.push_str(COMMON_OPTIONS);
            out.push_str("  --limit=<n>               (references, doc, diagnostics, obligations, search-type) results to show (default: 100)\n");
            out.push_str("  --offset=<n>              (references, doc, diagnostics, obligations, search-type) results to skip (default: 0)\n");
        }
    }
    out
}
