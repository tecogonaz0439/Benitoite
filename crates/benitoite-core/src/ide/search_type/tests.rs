//! 型で探す操作の試験: 問い合わせの構文と誤りの列、並べ替えの列、照合と順位。
// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]

use super::{
    MatchKind, NameError, QueryTypeKind, Scope, parse_query, permutations, resolve_query, search,
};
use crate::ide::snapshot::Snapshot;
use crate::ide::symbols::symbol_name;
use crate::modules::EntryForm;
use crate::pipeline::{
    CheckOptions, CheckRequest, check_reachable_with_details, memory_entry_with_form,
};

fn error(query: &str) -> (u32, String) {
    let error = parse_query(query).unwrap_err();
    (error.column, error.detail)
}

#[test]
fn queries_read_names_variables_holes_and_effects() {
    let query = parse_query(
        "function[T](xs: List[T], function(Integer) -> _) -> Option[T] uses Console.Write",
    )
    .unwrap();
    assert_eq!(query.variables, ["T"]);
    assert_eq!(query.params.len(), 2);
    assert_eq!(query.params[0].name.as_deref(), Some("xs"));
    assert_eq!(query.params[0].ty.text, "List[T]");
    assert_eq!(query.params[1].name, None);
    let QueryTypeKind::Function { ret, .. } = &query.params[1].ty.kind else {
        panic!("{query:?}");
    };
    assert_eq!(ret.kind, QueryTypeKind::Hole);
    assert_eq!(query.ret.text, "Option[T]");
    let uses = query.uses.unwrap();
    assert_eq!(uses[0].path, ["Console", "Write"]);
}

#[test]
fn queries_skip_predicates_and_range_arguments() {
    let query =
        parse_query("function(refinement(v: Integer) where 0 <= v and v < 10, Scope.PathIn[\"/data/**\"]) -> Unit")
            .unwrap();
    assert_eq!(query.params[0].ty.text, "Integer");
    let QueryTypeKind::Named { path, args } = &query.params[1].ty.kind else {
        panic!("{query:?}");
    };
    assert_eq!(path, &["Scope", "PathIn"]);
    assert!(args.is_empty());
}

#[test]
fn query_errors_name_the_column_in_the_query() {
    assert_eq!(
        error("List[Integer]"),
        (1, "expected `function`, found `List`".to_owned())
    );
    assert_eq!(
        error("function(Integer -> Integer"),
        (18, "expected `,` or `)`, found `->`".to_owned())
    );
    assert_eq!(
        error("function(Integer)"),
        (18, "expected `->`, found the end of the query".to_owned())
    );
    assert_eq!(
        error("function() -> Integer extra"),
        (
            23,
            "expected the end of the query, found `extra`".to_owned()
        )
    );
    assert_eq!(
        error("function(Integer) -> ;"),
        (22, "unexpected character `;`".to_owned())
    );
    assert_eq!(
        error("function[T, T](T) -> T"),
        (13, "the type variable `T` is declared twice".to_owned())
    );
    assert_eq!(
        error("function[T](T[Integer]) -> T"),
        (
            13,
            "the type variable `T` takes no type arguments".to_owned()
        )
    );
    assert_eq!(error("function[effect E]() -> Unit").0, 10);
    assert_eq!(
        error("function(Integer{v | v > 0}) -> Unit"),
        (
            17,
            "refinement types are written `refinement(name: Type) where condition`, not with braces"
                .to_owned()
        )
    );

    assert_eq!(error("function(Vector(3)) -> Unit").0, 16);
    // 列はコードポイントで数える
    assert_eq!(error("function(é) -> Unit").0, 10);
    let deep = format!(
        "function({}Integer{}) -> Unit",
        "List[".repeat(70),
        "]".repeat(70)
    );
    assert!(error(&deep).1.contains("levels deep"));
}

#[test]
fn permutations_start_with_the_written_order_and_cover_every_order() {
    assert_eq!(permutations(0), [Vec::<usize>::new()]);
    let three = permutations(3);
    assert_eq!(three[0], [0, 1, 2]);
    let mut sorted = three.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), 6);
    assert_eq!(permutations(5).len(), 120);
}

const MAIN: &str = "type Prices = List[Integer]

function total(prices: Prices, rate: Integer) -> Integer
  return rate
end function

function firstOf[T](xs: List[T]) -> Option[T]
  return List.head(xs: xs)
end function

function label(count: Integer, name: String) -> String
  return name
end function

function main() -> Unit
  return ()
end function
";

fn workspace() -> Vec<Snapshot> {
    let (spec, fs) = memory_entry_with_form(&[("main.bnt", MAIN.as_bytes())], EntryForm::Project);
    let request = CheckRequest {
        ide: true,
        ..CheckRequest::without_overrides(CheckOptions {
            require_main: false,
            deny_warnings: false,
        })
    };
    let result = check_reachable_with_details(&spec, &fs, request).0;
    vec![Snapshot::new(Some("main.bnt".to_owned()), result)]
}

fn answers(snapshots: &[Snapshot], query: &str, scope: Scope) -> Vec<(String, MatchKind, bool)> {
    let resolved = resolve_query(snapshots, &parse_query(query).unwrap()).unwrap();
    search(snapshots, &resolved, scope, false)
        .found
        .into_iter()
        .map(|found| {
            let name = symbol_name(snapshots, &found.candidate).unwrap().qualified;
            (name, found.kind, found.reordered)
        })
        .collect()
}

#[test]
fn search_expands_aliases_and_reorders_parameters() {
    let snapshots = workspace();
    assert_eq!(
        answers(
            &snapshots,
            "function(List[Integer], Integer) -> Integer",
            Scope::Workspace
        ),
        [("total".to_owned(), MatchKind::Exact, false)]
    );
    assert_eq!(
        answers(
            &snapshots,
            "function(Integer, Prices) -> Integer",
            Scope::Workspace
        ),
        [("total".to_owned(), MatchKind::Exact, true)]
    );
    assert_eq!(
        answers(
            &snapshots,
            "function(String, Integer) -> String",
            Scope::Workspace
        ),
        [("label".to_owned(), MatchKind::Exact, true)]
    );
}

#[test]
fn search_instantiates_candidate_variables_but_not_query_variables() {
    let snapshots = workspace();
    assert_eq!(
        answers(
            &snapshots,
            "function(List[String]) -> Option[String]",
            Scope::Workspace
        ),
        [("firstOf".to_owned(), MatchKind::Instantiated, false)]
    );
    assert_eq!(
        answers(
            &snapshots,
            "function[A](List[A]) -> Option[A]",
            Scope::Workspace
        ),
        [("firstOf".to_owned(), MatchKind::Exact, false)]
    );
    // 問い合わせの型の変数に候補の具体の型を当てない
    assert!(answers(&snapshots, "function[A](A, Integer) -> A", Scope::Workspace).is_empty());
    // 穴はどの型にも合う
    assert_eq!(
        answers(&snapshots, "function(_, String) -> _", Scope::Workspace),
        [("label".to_owned(), MatchKind::Exact, false)]
    );
}

#[test]
fn search_scope_all_includes_the_standard_library() {
    let snapshots = workspace();
    let all = answers(&snapshots, "function[T](List[T]) -> Option[T]", Scope::All);
    assert!(
        all.iter()
            .any(|(name, kind, _)| name == "Benitoite.List.head" && *kind == MatchKind::Exact),
        "{all:?}"
    );
    // ワークスペースの宣言が先に並ぶとは限らないが、どちらも exact である
    assert!(all.iter().any(|(name, _, _)| name == "firstOf"), "{all:?}");
}

#[test]
fn unknown_type_names_are_not_found() {
    let snapshots = workspace();
    let error = resolve_query(
        &snapshots,
        &parse_query("function(Pricez) -> Integer").unwrap(),
    )
    .err()
    .unwrap();
    assert_eq!(
        error,
        NameError::NotFound {
            written: "Pricez".to_owned(),
            column: 10,
            effect: false
        }
    );
}

const PRICE: &str = "public type Prices = List[Integer]

public function total(prices: Prices, rate: Integer) -> Integer
  return rate
end function
";

fn module_workspace() -> Vec<Snapshot> {
    let check = |files: &[(&str, &str)]| {
        let bytes: Vec<(&str, &[u8])> = files
            .iter()
            .map(|(path, text)| (*path, text.as_bytes()))
            .collect();
        let (spec, fs) = memory_entry_with_form(&bytes, EntryForm::Project);
        let request = CheckRequest {
            ide: true,
            ..CheckRequest::without_overrides(CheckOptions {
                require_main: false,
                deny_warnings: false,
            })
        };
        check_reachable_with_details(&spec, &fs, request).0
    };
    vec![
        Snapshot::new(
            None,
            check(&[
                ("\0workspace", "import Lib.Price as M1\n"),
                ("Lib/Price.bnt", PRICE),
            ]),
        ),
        Snapshot::new(
            Some("main.bnt".to_owned()),
            check(&[
                (
                    "main.bnt",
                    "import Lib.Price\n\nfunction main() -> Unit\n  return ()\nend function\n",
                ),
                ("Lib/Price.bnt", PRICE),
            ]),
        ),
    ]
}

#[test]
fn search_expands_aliases_declared_in_modules() {
    let snapshots = module_workspace();
    let resolved = resolve_query(
        &snapshots,
        &parse_query("function(Prices, Integer) -> Integer").unwrap(),
    )
    .unwrap();
    let found: Vec<String> = search(&snapshots, &resolved, Scope::Workspace, false)
        .found
        .iter()
        .map(|found| symbol_name(&snapshots, &found.candidate).unwrap().qualified)
        .collect();
    assert_eq!(found, ["Lib.Price.total"], "{resolved:?}");
}

#[test]
fn queries_skip_integer_ranges_and_reject_lowercase_variables() {
    let query =
        parse_query("function(Integer) -> Unit uses Http.Connect[\"api.example.com\", 443..443]")
            .unwrap();
    let uses = query.uses.unwrap();
    assert_eq!(uses.len(), 1);
    assert!(uses[0].args.is_empty());
    assert_eq!(
        error("function[t](t) -> t"),
        (
            10,
            "a type variable starts with an uppercase letter, so `t` cannot be one".to_owned()
        )
    );
}

fn single(text: &str) -> Vec<Snapshot> {
    let (spec, fs) = memory_entry_with_form(&[("main.bnt", text.as_bytes())], EntryForm::Project);
    let request = CheckRequest {
        ide: true,
        ..CheckRequest::without_overrides(CheckOptions {
            require_main: false,
            deny_warnings: false,
        })
    };
    let result = check_reachable_with_details(&spec, &fs, request).0;
    vec![Snapshot::new(Some("main.bnt".to_owned()), result)]
}

fn substitution(snapshots: &[Snapshot], query: &str) -> Vec<Vec<(String, String)>> {
    let resolved = resolve_query(snapshots, &parse_query(query).unwrap()).unwrap();
    search(snapshots, &resolved, Scope::Workspace, false)
        .found
        .into_iter()
        .map(|found| {
            found
                .substitution
                .into_iter()
                .map(|entry| (entry.variable, entry.ty))
                .collect()
        })
        .collect()
}

#[test]
fn holes_bound_to_a_variable_are_filled_by_later_types() {
    let snapshots = single(
        "function both[T](a: T, b: T) -> T
  return a
end function
",
    );
    // 一つの型の変数に当てた `List[_]` は `List[Integer]` で埋まり、`List[String]` とは合わない（順によらない）
    assert!(
        substitution(
            &snapshots,
            "function(List[_], List[Integer]) -> List[String]"
        )
        .is_empty()
    );
    assert!(
        substitution(
            &snapshots,
            "function(List[Integer], List[_]) -> List[String]"
        )
        .is_empty()
    );
    assert_eq!(
        substitution(
            &snapshots,
            "function(List[_], List[Integer]) -> List[Integer]"
        ),
        [vec![("T".to_owned(), "List[Integer]".to_owned())]]
    );
    // 穴に合った候補の型の変数は、当てた型で示す
    assert_eq!(
        substitution(&snapshots, "function(_, Integer) -> Integer"),
        [vec![
            ("T".to_owned(), "Integer".to_owned()),
            ("_".to_owned(), "Integer".to_owned())
        ]]
    );
}

#[test]
fn nested_function_parameters_match_in_any_order() {
    let snapshots = single(
        "function apply[A, B](x: A, y: B, f: function(left: A, right: B) -> A) -> A
  return f(left: x, right: y)
end function
",
    );
    assert_eq!(
        answers(
            &snapshots,
            "function(Integer, String, function(Integer, String) -> Integer) -> Integer",
            Scope::Workspace
        ),
        [("apply".to_owned(), MatchKind::Instantiated, false)]
    );
    // 入れ子の関数の型の引数だけを入れ替えても、`reordered` になる
    assert_eq!(
        answers(
            &snapshots,
            "function(Integer, String, function(String, Integer) -> Integer) -> Integer",
            Scope::Workspace
        ),
        [("apply".to_owned(), MatchKind::Instantiated, true)]
    );
}

#[test]
fn alias_and_effect_type_arguments_are_counted() {
    let snapshots = single(
        "type Prices = List[Integer]

function total(prices: Prices) -> Integer
  return 0
end function
",
    );
    let error = resolve_query(
        &snapshots,
        &parse_query("function(Prices[String]) -> Integer").unwrap(),
    )
    .unwrap_err();
    assert_eq!(
        error,
        NameError::Arguments {
            written: "Prices".to_owned(),
            column: 10,
            expected: 0,
            found: 1
        }
    );
}

fn searched(snapshots: &[Snapshot], query: &str) -> super::Searched {
    let resolved = resolve_query(snapshots, &parse_query(query).unwrap()).unwrap();
    search(snapshots, &resolved, Scope::Workspace, false)
}

#[test]
fn range_arguments_are_strings_integers_or_integer_ranges() {
    let query = parse_query(
        "function(Scope.PathIn[\"/data/**\"]) -> Unit uses Http.Connect[\"a\", 443, \"b\", 80..81]",
    )
    .unwrap();
    assert!(query.uses.unwrap()[0].args.is_empty());
    let (column, detail) = error("function(Scope.PathIn[\"a\" 443]) -> Unit");
    assert_eq!(column, 27);
    assert!(detail.starts_with("expected `,` or `]`"), "{detail}");
    assert_eq!(
        error("function(Scope.PathIn[443..]) -> Unit"),
        (28, "expected an integer, found `]`".to_owned())
    );
}

#[test]
fn nested_function_types_are_matched_by_backtracking() {
    let snapshots = single(
        "import Benitoite.Unofficial.Failure

function pair[A, B](f: function(x: A, y: B) -> Unit, g: function(u: A) -> B) -> Unit
  return ()
end function

function run[A, B](f: function(x: A, y: B) -> Unit) -> Unit uses Failure.Fail[A]
  return ()
end function

function maybe[A, B](f: Option[function(x: A, y: B) -> Unit], x: A, y: B) -> Unit
  return ()
end function

function curried[A, B](f: function(x: A) -> B) -> function(y: B, x: A) -> Unit
  return lambda(y: B, x: A) -> Unit
    ()
  end lambda
end function
",
    );
    // 型の変数を共有する二つの関数の型: 一つ目の引数の順は、二つ目の関数の型と合うものを選ぶ
    assert_eq!(
        answers(
            &snapshots,
            "function(function(Integer, String) -> Unit, function(String) -> Integer) -> Unit",
            Scope::Workspace
        ),
        [("pair".to_owned(), MatchKind::Instantiated, true)]
    );
    assert_eq!(
        substitution(
            &snapshots,
            "function(function(Integer, String) -> Unit, function(String) -> Integer) -> Unit"
        ),
        [vec![
            ("A".to_owned(), "String".to_owned()),
            ("B".to_owned(), "Integer".to_owned())
        ]]
    );
    // 関数の型と `Fail` が型の変数を共有する
    assert_eq!(
        answers(
            &snapshots,
            "function(function(Integer, String) -> Unit) -> Unit uses Failure.Fail[String]",
            Scope::Workspace
        ),
        [("run".to_owned(), MatchKind::Instantiated, true)]
    );
    // `Option` の中の関数の型
    assert_eq!(
        answers(
            &snapshots,
            "function(Option[function(String, Integer) -> Unit], Integer, String) -> Unit",
            Scope::Workspace
        ),
        [("maybe".to_owned(), MatchKind::Instantiated, true)]
    );
    // 結果の型の関数の型
    assert_eq!(
        answers(
            &snapshots,
            "function(function(Integer) -> String) -> function(Integer, String) -> Unit",
            Scope::Workspace
        ),
        [("curried".to_owned(), MatchKind::Instantiated, true)]
    );
    assert!(
        !searched(
            &snapshots,
            "function(function(Integer) -> String) -> function(Integer, String) -> Unit"
        )
        .limited
    );
}

#[test]
fn failures_are_paired_in_every_way_and_the_best_is_chosen() {
    let snapshots = single(
        "import Benitoite.Unofficial.Failure

function failer[E](n: Integer) -> Integer uses Failure.Fail[E]
  return n
end function
",
    );
    // 書く順によらず、一対一の付け替えで合う `Fail[A]` を選ぶ
    for query in [
        "function[A](Integer) -> Integer uses Failure.Fail[Integer], Failure.Fail[A]",
        "function[A](Integer) -> Integer uses Failure.Fail[A], Failure.Fail[Integer]",
    ] {
        assert_eq!(
            answers(&snapshots, query, Scope::Workspace),
            [("failer".to_owned(), MatchKind::Exact, false)],
            "{query}"
        );
        assert_eq!(substitution(&snapshots, query), [vec![]], "{query}");
    }
    // 同じ順位の合い方は、書く順によらず一つに決まる
    let forward = substitution(
        &snapshots,
        "function(Integer) -> Integer uses Failure.Fail[Integer], Failure.Fail[String]",
    );
    let backward = substitution(
        &snapshots,
        "function(Integer) -> Integer uses Failure.Fail[String], Failure.Fail[Integer]",
    );
    assert_eq!(forward, backward);
    assert_eq!(forward, [vec![("E".to_owned(), "Integer".to_owned())]]);
    // 同じ失敗の型を二度書いても同じ答え
    assert_eq!(
        substitution(
            &snapshots,
            "function(Integer) -> Integer uses Failure.Fail[String], Failure.Fail[String]"
        ),
        [vec![("E".to_owned(), "String".to_owned())]]
    );
}

#[test]
fn nested_function_types_beyond_the_limit_keep_the_written_order() {
    let snapshots = single(
        "function five(f: function(a: Integer, b: String, c: Boolean, d: List[Integer], e: Option[Integer]) -> Unit) -> Unit
  return ()
end function

function four(f: function(a: Integer, b: String, c: Boolean, d: List[Integer]) -> Unit) -> Unit
  return ()
end function
",
    );
    let written = "function(function(Integer, String, Boolean, List[Integer], Option[Integer]) -> Unit) -> Unit";
    assert_eq!(
        answers(&snapshots, written, Scope::Workspace),
        [("five".to_owned(), MatchKind::Exact, false)]
    );
    // 5 個の引数は書いた順だけで合わせるので、入れ替えると合わない。上限のために試さなかったことを示す
    let swapped = "function(function(String, Integer, Boolean, List[Integer], Option[Integer]) -> Unit) -> Unit";
    let result = searched(&snapshots, swapped);
    assert!(result.found.is_empty());
    assert!(result.limited);
    // 4 個までは全ての順を試す
    let result = searched(
        &snapshots,
        "function(function(List[Integer], Boolean, String, Integer) -> Unit) -> Unit",
    );
    assert_eq!(result.found.len(), 1);
    assert!(result.found[0].reordered);
    assert!(!result.limited);
}

#[test]
fn names_of_callback_parameters_rank_the_candidates() {
    let snapshots = single(
        "function foldOther[A](f: function(left: A, right: A) -> A, x: A) -> A
  return f(left: x, right: x)
end function

function foldNamed[A](f: function(acc: A, value: A) -> A, x: A) -> A
  return f(acc: x, value: x)
end function
",
    );
    let result = searched(
        &snapshots,
        "function(function(acc: Integer, value: Integer) -> Integer, Integer) -> Integer",
    );
    let ranked: Vec<(String, u32)> = result
        .found
        .iter()
        .map(|found| {
            (
                symbol_name(&snapshots, &found.candidate).unwrap().qualified,
                found.names,
            )
        })
        .collect();
    assert_eq!(
        ranked,
        [("foldNamed".to_owned(), 2), ("foldOther".to_owned(), 0)]
    );
}

#[test]
fn higher_kinded_variables_take_the_head_of_an_expanded_alias() {
    let snapshots = single(
        "type Prices = List[Integer]

function size[F[_], A](xs: F[A]) -> Integer
  return 0
end function
",
    );
    assert_eq!(
        substitution(&snapshots, "function(Prices) -> Integer"),
        [vec![
            ("F".to_owned(), "List".to_owned()),
            ("A".to_owned(), "Integer".to_owned())
        ]]
    );
}

// 候補 `name` を、書いた順のほかに試せる数を `budget` にして照合する。合い方の種類と `reordered`、上限に
// 触れたかを返す。
fn best_with_budget(
    snapshots: &[Snapshot],
    query: &str,
    name: &str,
    budget: u32,
) -> (Option<(MatchKind, bool)>, bool) {
    let resolved = resolve_query(snapshots, &parse_query(query).unwrap()).unwrap();
    let (_, bindings, types) = super::tables(&snapshots[0]).unwrap();
    let (id, _) = bindings
        .bindings
        .iter()
        .find(|(id, binding)| binding.name == name && types.decl_types.get(*id).is_some())
        .unwrap();
    let scheme = types.decl_types.get(id).unwrap();
    let mut keys = super::Keys {
        snapshots,
        cache: std::collections::BTreeMap::new(),
    };
    let orders: Vec<Vec<Vec<usize>>> = (0..=super::MAX_PERMUTED).map(permutations).collect();
    let mut matcher = super::Matcher {
        keys: &mut keys,
        snapshot: 0,
        orders: &orders,
        trials: budget,
        budget,
        limited: false,
    };
    let best = matcher.best(scheme, &resolved, false);
    (
        best.map(|(state, reordered)| (super::kind_of(&state), reordered)),
        matcher.limited,
    )
}

#[test]
fn the_check_of_the_result_type_does_not_decide_at_the_limit() {
    // 結果の型の前の検査は、型の変数を決めずに合わせるので、`g` の引数の 6 通りの順の全てが通り、`k` で試す数が
    // 増える。本体は引数 `t` で型の変数を先に決めるので、`g` の順は一つに絞られる
    let snapshots = single(
        "data Box[A, B, C]
  Box(A, B, C)
end data

function f[A, B, C](t: Box[A, B, C]) -> function(g: function(x: A, y: B, z: C) -> Unit, k: function(u: C, v: String) -> Unit) -> Unit
  return lambda(g: function(x: A, y: B, z: C) -> Unit, k: function(u: C, v: String) -> Unit) -> Unit
    ()
  end lambda
end function
",
    );
    let query = "function(Box[Integer, String, Boolean]) -> function(function(Integer, Boolean, String) -> Unit, function(String, Boolean) -> Unit) -> Unit";
    // 前の検査は 8 回で尽きて合わないが、本体は 7 回で合う。本体は上限に触れない
    assert_eq!(
        best_with_budget(&snapshots, query, "f", 8),
        (Some((MatchKind::Instantiated, true)), false)
    );
    // 前の検査は 9 回目で合い、その後に上限に触れる。本体は上限に触れないので、印を持ち越さない
    assert_eq!(
        best_with_budget(&snapshots, query, "f", 9),
        (Some((MatchKind::Instantiated, true)), false)
    );
    // 本体でも尽きれば、上限に触れた印が立つ
    assert_eq!(
        best_with_budget(&snapshots, query, "f", 6),
        (Some((MatchKind::Instantiated, true)), true)
    );
}

#[test]
fn candidates_that_cannot_match_do_not_report_the_limit() {
    // 結果の型の 5 個の引数は書いた順だけを試すので、前の検査は上限に触れて合わない。引数 `x` が合わないので、
    // 本体は結果の型まで進まず、上限に触れない
    let snapshots = single(
        "function bad(x: String) -> function(a: Integer, b: String, c: Boolean, d: List[Integer], e: Option[Integer]) -> Unit
  return lambda(a: Integer, b: String, c: Boolean, d: List[Integer], e: Option[Integer]) -> Unit
    ()
  end lambda
end function
",
    );
    let result = searched(
        &snapshots,
        "function(Integer) -> function(Option[Integer], List[Integer], Boolean, String, Integer) -> Unit",
    );
    assert!(result.found.is_empty());
    assert!(!result.limited);
}

#[test]
fn trying_more_than_the_limit_reports_it() {
    // 穴だけの入れ子の関数の型は、どの順でも合うので、三つで 4,096 回を超える
    let snapshots = single(
        "function many[A](x: A, f: function(a: A, b: A, c: A, d: A) -> Unit, g: function(a: A, b: A, c: A, d: A) -> Unit, h: function(a: A, b: A, c: A, d: A) -> Unit) -> A
  return x
end function
",
    );
    let result = searched(
        &snapshots,
        "function(Integer, function(_, _, _, _) -> Unit, function(_, _, _, _) -> Unit, function(_, _, _, _) -> Unit) -> Integer",
    );
    assert_eq!(result.found.len(), 1);
    assert_eq!(result.found[0].kind, MatchKind::Instantiated);
    assert!(result.limited);
}

#[test]
fn several_failures_of_a_candidate_share_its_variables() {
    let snapshots = single(
        "import Benitoite.Unofficial.Failure

function two[A](n: Integer) -> Integer uses Failure.Fail[A], Failure.Fail[Option[A]]
  return n
end function

function h() -> Unit uses Failure.Fail[Integer]
  return ()
end function
",
    );
    // `Fail[A]` を `Fail[Option[Integer]]` に当てると `Fail[Option[A]]` が合わないので、後戻りして `A = Integer`
    for query in [
        "function(Integer) -> Integer uses Failure.Fail[Option[Integer]], Failure.Fail[Integer]",
        "function(Integer) -> Integer uses Failure.Fail[Integer], Failure.Fail[Option[Integer]]",
    ] {
        assert_eq!(
            answers(&snapshots, query, Scope::Workspace),
            [("two".to_owned(), MatchKind::Instantiated, false)],
            "{query}"
        );
        assert_eq!(
            substitution(&snapshots, query),
            [vec![("A".to_owned(), "Integer".to_owned())]],
            "{query}"
        );
    }
    // 同じ順位では、穴でなく具体の型で合う組み合わせ方を選ぶ（書く順によらない）
    for query in [
        "function() -> Unit uses Failure.Fail[_], Failure.Fail[Integer]",
        "function() -> Unit uses Failure.Fail[Integer], Failure.Fail[_]",
    ] {
        assert_eq!(
            answers(&snapshots, query, Scope::Workspace),
            [("h".to_owned(), MatchKind::Exact, false)],
            "{query}"
        );
        assert_eq!(substitution(&snapshots, query), [vec![]], "{query}");
    }
}
