//! 必須判定から型・脱糖・実行へ渡す契約（設計書 01-06、02-05、02-06）。
//! 関門: 注釈だけの所属獲得、暗黙の拡大、予算後の呼び出しの見落としを捕まえる。
//! 局所解析の既存検査では、本番の受理入口と型制約の接続を検査しない。
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use benitoite_core::pipeline::{self, CheckOptions};

#[path = "scoped_calls/closure.rs"]
mod closure;
#[path = "scoped_calls/file_io.rs"]
mod file_io;
#[path = "scoped_calls/handler_selection.rs"]
mod handler_selection;
#[path = "scoped_calls/http_io.rs"]
mod http_io;
#[path = "scoped_calls/resolution.rs"]
mod resolution;

fn check(source: &str) -> pipeline::CheckResult {
    pipeline::check_text(
        "scope-call.bnt",
        source.as_bytes(),
        CheckOptions {
            require_main: false,
            deny_warnings: false,
        },
    )
}

fn path_source(body: &str) -> String {
    format!("import Benitoite.Unofficial.Scope\n{body}")
}

/// 機械向けの理由は主文ではなく data から読む。
fn scope_reason(diagnostic: &benitoite_core::diag::Diagnostic) -> Option<&'static str> {
    match diagnostic.data.as_deref() {
        Some(benitoite_core::diag::data::DiagData::Scope(data)) => Some(data.reason.name()),
        Some(benitoite_core::diag::data::DiagData::MissingArms(_)) | None => None,
    }
}

/// E0519 の data の定義名。人向けの注記でなくここから読む。
fn scope_definition(diagnostic: &benitoite_core::diag::Diagnostic) -> Option<&str> {
    match diagnostic.data.as_deref() {
        Some(benitoite_core::diag::data::DiagData::Scope(data)) => data
            .definition
            .as_ref()
            .map(benitoite_core::diag::data::ScopeDefinition::name),
        Some(benitoite_core::diag::data::DiagData::MissingArms(_)) | None => None,
    }
}

#[test]
fn accepted_calls_keep_non_top_ranges_and_widen_uses_the_return_annotation() {
    for body in [
        r#"function sample(path: String) -> Result[Scope.PathIn["/data/**"], Scope.ScopeError]
 return Scope.checkPathIn(pattern: "/data/**", path: path)
end function"#,
        r#"function sample(path: String) -> Result[Scope.PathIn["/data/**"], Scope.ScopeError]
 bind result <- Scope.checkPathIn(pattern: "/data/a", path: path)
 return match result with
 case Result.Ok(value) ->
  bind wide: Scope.PathIn["/data/**"] <- Scope.widenPathIn(path: value)
  Result.Ok(wide)
 case Result.Error(error) -> Result.Error(error)
 end match
end function"#,
        r#"function sample(path: String) -> String
 bind result <- Scope.checkPathIn(pattern: "/data/**", path: path)
 return match result with
 case Result.Ok(value) ->
  bind text <- Scope.pathInValue(path: value)
  text
 case Result.Error(_) -> "error"
 end match
end function"#,
    ] {
        let source = path_source(body);
        let result = check(&source);
        assert!(
            !result.diagnostics.iter().any(|d| d.is_error()),
            "{source}\n{:?}",
            result.diagnostics
        );
        let program = result.program.unwrap();
        assert!(program.types.call_ranges.iter().any(|(_, ranges)| {
            ranges
                .iter()
                .any(|range| range.suffix() == "[\"/data/**\"]")
        }));
        let core = pipeline::desugar_checked(&program).unwrap();
        assert!(benitoite_core::ir::check::check_program(&core).is_empty());
    }
}

#[test]
fn unannotated_checks_use_top_when_projection_or_join_requires_it() {
    // 通常の入口で、由来の忘却と型変数の共有による既定値の衝突を検査する。
    // 既存の拒否表と組にし、注釈のない利用を狭い既定値で拒否する退行を捕まえる。
    for (name, body) in [
        (
            "alias",
            r#"bind alias <- value
  Scope.pathInValue(path: alias)"#,
        ),
        (
            "rewrap",
            r#"bind wrapped <- Result.Ok(value)
  match wrapped with
  case Result.Ok(unwrapped) -> Scope.pathInValue(path: unwrapped)
  case Result.Error(_) -> "error"
  end match"#,
        ),
        (
            "capture",
            r#"bind project <- lambda() -> String
   return Scope.pathInValue(path: value)
  end lambda
  project()"#,
        ),
        ("pipe", "value |> Scope.pathInValue()"),
    ] {
        let source = path_source(&format!(
            r#"function sample(path: String) -> String
 bind checked <- Scope.checkPathIn(pattern: "/data/**", path: path)
 return match checked with
 case Result.Ok(value) ->
  {body}
 case Result.Error(_) -> "error"
 end match
end function"#
        ));
        assert_top_calls(name, &source);
    }
    let source = path_source(
        r#"function sample(flag: Boolean, path: String) -> Unit
 bind checked <- if flag then
  Scope.checkPathIn(pattern: "/data/a", path: path)
 else
  Scope.checkPathIn(pattern: "/data/b", path: path)
 end if
 bind _ <- checked
 ()
end function"#,
    );
    assert_top_calls("join", &source);
    // 同じ検査の成功値を合流させてから射影する形。合流の結果が受ける Top の要求が
    // 検査の範囲の変数へ届かず、検査が既定値の狭い範囲に決まって E0519 になる退行を
    // 捕まえる（合流の変数を後戻りまで保留する解き方で起きた）。
    for (name, body) in [
        (
            "join-if",
            r#"bind j <- if flag then value else value end if
  Scope.pathInValue(path: j)"#,
        ),
        (
            "join-if-argument",
            "Scope.pathInValue(path: if flag then value else value end if)",
        ),
        (
            "join-match",
            r#"bind j <- match flag with
   case true -> value
   case false -> value
   end match
  Scope.pathInValue(path: j)"#,
        ),
        (
            "join-alias",
            r#"bind a <- value
  bind j <- if flag then a else a end if
  Scope.pathInValue(path: j)"#,
        ),
        (
            "join-nested",
            r#"bind j <- if flag then (if flag then value else value end if) else value end if
  Scope.pathInValue(path: j)"#,
        ),
    ] {
        let source = path_source(&format!(
            r#"function sample(flag: Boolean, path: String) -> String
 bind checked <- Scope.checkPathIn(pattern: "/data/**", path: path)
 return match checked with
 case Result.Ok(value) ->
  {body}
 case Result.Error(_) -> "error"
 end match
end function"#
        ));
        assert_top_calls(name, &source);
    }
    // 合流の相手が Top の値なら検査も Top になる形と、検査の結果そのもの（`Result`）を
    // 合流させてから照合して射影する形。検査の範囲の変数が合流の決定より先に既定値の
    // 狭い範囲に決まり、合流が E0401 になる退行を捕まえる。
    for (name, body) in [
        (
            "join-top-value",
            r#"function sample(flag: Boolean, path: String, top: Scope.PathIn) -> String
 bind checked <- Scope.checkPathIn(pattern: "/data/**", path: path)
 return match checked with
 case Result.Ok(value) ->
  bind j <- if flag then top else value end if
  Scope.pathInValue(path: j)
 case Result.Error(_) -> "error"
 end match
end function"#,
        ),
        (
            "join-result",
            r#"function sample(flag: Boolean, path: String) -> String
 bind checked <- Scope.checkPathIn(pattern: "/data/**", path: path)
 bind joined <- if flag then checked else checked end if
 return match joined with
 case Result.Ok(value) -> Scope.pathInValue(path: value)
 case Result.Error(_) -> "error"
 end match
end function"#,
        ),
        (
            "join-result-top",
            r#"function sample(flag: Boolean, path: String, top: Scope.PathIn) -> String
 bind checked <- Scope.checkPathIn(pattern: "/data/**", path: path)
 bind joined <- if flag then checked else Result.Ok(top) end if
 return match joined with
 case Result.Ok(value) -> Scope.pathInValue(path: value)
 case Result.Error(_) -> "error"
 end match
end function"#,
        ),
    ] {
        assert_top_calls(name, &path_source(body));
    }
    // 射影のない合流では、検査は合流の相手の範囲になる。相手が検査の条件を覆う狭い範囲
    // （`/data/**` と `/data/a`）なら受理し、Top の値なら Top を選ぶ。
    for (name, partner, pattern, expected) in [
        (
            "join-top-unprojected",
            "top: Scope.PathIn",
            "/data/**",
            None,
        ),
        (
            "join-covering-narrow",
            r#"top: Scope.PathIn["/data/**"]"#,
            "/data/a",
            Some(r#"["/data/**"]"#),
        ),
    ] {
        let source = path_source(&format!(
            r#"function sample(flag: Boolean, path: String, {partner}) -> Unit
 bind checked <- Scope.checkPathIn(pattern: "{pattern}", path: path)
 match checked with
 case Result.Ok(value) ->
  bind _ <- if flag then top else value end if
  ()
 case Result.Error(_) -> ()
 end match
end function"#
        ));
        assert_call_ranges(name, &source, 1, expected);
    }
}

/// 誤りが無く、範囲を持つ呼び出しが `count` 個で、その範囲がすべて `expected`
/// （`None` は Top、`Some` は表示の接尾辞）であることを確かめる。
fn assert_call_ranges(name: &str, source: &str, count: usize, expected: Option<&str>) {
    let result = check(source);
    assert!(
        !result.diagnostics.iter().any(|d| d.is_error()),
        "{name}: {source}\n{:?}",
        result.diagnostics
    );
    let program = result.program.unwrap();
    let scoped: Vec<_> = program
        .types
        .call_ranges
        .iter()
        .filter(|(_, ranges)| !ranges.is_empty())
        .collect();
    assert_eq!(scoped.len(), count, "{name}: {scoped:?}");
    assert!(
        scoped
            .iter()
            .all(|(_, ranges)| ranges.iter().all(|range| match expected {
                None => *range == benitoite_core::types::builtin::RangeIndex::TOP,
                Some(suffix) => range.suffix() == suffix,
            })),
        "{name}: {scoped:?}"
    );
}

/// 誤りがちょうど一件で、その番号が `code` であることを確かめる。`reason` があれば
/// E0519 の理由も確かめる。
fn assert_single_error(name: &str, source: &str, code: &str, reason: Option<&str>) {
    let result = check(source);
    let errors: Vec<_> = result.diagnostics.iter().filter(|d| d.is_error()).collect();
    assert_eq!(errors.len(), 1, "{name}: {source}\n{errors:?}");
    assert_eq!(
        errors[0].code.unwrap().info().id,
        code,
        "{name}: {source}\n{errors:?}"
    );
    if let Some(reason) = reason {
        assert!(
            scope_reason(errors[0]) == Some(reason),
            "{name}: {errors:?}"
        );
    }
}

/// 入れ子の合流を外側の合流の先頭か後の枝に置いた本体。`partner` は外側のもう一方の
/// 枝、`tail` は束縛 `j` の後の式。
fn nested_join_source(
    partner_param: &str,
    pattern: &str,
    use_match: bool,
    partner_first: bool,
    tail: &str,
) -> String {
    let inner = if use_match {
        "(match other with\n   case true -> value\n   case false -> value\n   end match)"
    } else {
        "(if other then value else value end if)"
    };
    let (left, right) = if partner_first {
        ("partner", inner)
    } else {
        (inner, "partner")
    };
    let join = if use_match {
        format!("match flag with\n   case true -> {left}\n   case false -> {right}\n   end match")
    } else {
        format!("if flag then {left} else {right} end if")
    };
    path_source(&format!(
        r#"function sample(flag: Boolean, other: Boolean, path: String, partner: {partner_param}) -> String
 bind checked <- Scope.checkPathIn(pattern: "{pattern}", path: path)
 return match checked with
 case Result.Ok(value) ->
  bind j <- {join}
  {tail}
 case Result.Error(_) -> "error"
 end match
end function"#
    ))
}

/// 二つの検査の成功値 `p`・`q` を使う本体。`j` を `p` どうしの合流にし、別の合流で
/// `p` と `q` を合流させる。`share_first` はその二つの束縛の順、`tail` は後の文。
/// `wrapped` なら、共有を作る合流の `p` を、同じ値を返す合流
/// `(if other then p else p end if)` で包む。
fn shared_join_source(
    second_pattern: &str,
    share_first: bool,
    wrapped: bool,
    tail: &str,
) -> String {
    let own = "bind j <- if flag then p else p end if";
    let share = if wrapped {
        "bind _ <- if flag then (if other then p else p end if) else q end if"
    } else {
        "bind _ <- if flag then p else q end if"
    };
    let (first, second) = if share_first {
        (share, own)
    } else {
        (own, share)
    };
    path_source(&format!(
        r#"function sample(flag: Boolean, other: Boolean, path: String) -> Unit
 bind first <- Scope.checkPathIn(pattern: "/data/a", path: path)
 bind second <- Scope.checkPathIn(pattern: "{second_pattern}", path: path)
 match first with
 case Result.Ok(p) ->
  match second with
  case Result.Ok(q) ->
   {first}
   {second}
   {tail}
   ()
  case Result.Error(_) -> ()
  end match
 case Result.Error(_) -> ()
 end match
end function"#
    ))
}

/// 固定の型の値 `q`・`fixed` と検査の値を、三つの腕に `order` の順で置いた `match` の本体。
/// `at` なら二つ目の検査を、パターンがリテラルでない `Scope.checkPathInAt` にする。
fn three_arm_source(order: [usize; 3], at: bool) -> String {
    let arms = ["fixed", "first", "second"];
    let body: Vec<String> = order
        .iter()
        .enumerate()
        .filter_map(|(index, arm)| {
            arms.get(*arm)
                .map(|value| format!(" case {index} -> {value}"))
        })
        .collect();
    let second = if at {
        "Scope.checkPathInAt(bases: bases, pattern: dynamic, path: path)"
    } else {
        r#"Scope.checkPathIn(pattern: "/data/b", path: path)"#
    };
    path_source(&format!(
        r#"function sample(flag: Integer, bases: Scope.PathBases, dynamic: String, path: String, fixed: Result[Scope.PathIn["/data/**"], Scope.ScopeError]) -> Unit
 bind first <- Scope.checkPathIn(pattern: "/data/a", path: path)
 bind second <- {second}
 bind _ <- match flag with
{body}
 case _ -> fixed
 end match
 ()
end function"#,
        body = body.join("\n")
    ))
}

// 関門: 合流の出どころの比べと、同じ型の合流を早く結ぶことが、枝の順・合流の並び・
// 同じ値を返す合流の挟み方に依らないこと。入れ子の合流を後の枝に置いたときだけ相手と
// 比べない退行、三つ以上の腕で先頭の固定型としか比べない退行、先に結んだ合流が後で
// 分かる共有で変わる退行を、全ての順で同じ結果になることで捕まえる。
#[test]
fn join_order_does_not_change_scope_selection() {
    for order in [true, false] {
        for use_match in [false, true] {
            let source = nested_join_source(
                "Scope.PathIn",
                "/data/**",
                use_match,
                order,
                "Scope.pathInValue(path: j)",
            );
            assert_top_calls(&format!("nested-top {order} {use_match}"), &source);
        }
        let source = nested_join_source(
            r#"Scope.PathIn["/data/**"]"#,
            "/data/a",
            false,
            order,
            r#""ok""#,
        );
        assert_call_ranges(
            &format!("nested-covering {order}"),
            &source,
            1,
            Some(r#"["/data/**"]"#),
        );
        let source = nested_join_source(
            r#"Scope.PathIn["/data/**"]"#,
            "/other/**",
            false,
            order,
            r#""ok""#,
        );
        assert_single_error(
            &format!("nested-uncovered {order}"),
            &source,
            "E0519",
            Some("notCovered"),
        );
        for wrapped in [false, true] {
            let name = format!("{order} {wrapped}");
            // 二つの検査の共有。束縛の注釈・Top の注釈・射影が、既定値の一致によらず
            // 両方の検査へ届く。
            for second in ["/data/a", "/data/b"] {
                let source = shared_join_source(
                    second,
                    order,
                    wrapped,
                    r#"bind kept: Scope.PathIn["/data/**"] <- j"#,
                );
                assert_call_ranges(
                    &format!("shared-annotated {second} {name}"),
                    &source,
                    2,
                    Some(r#"["/data/**"]"#),
                );
                let source =
                    shared_join_source(second, order, wrapped, "bind kept: Scope.PathIn <- j");
                assert_call_ranges(&format!("shared-top {second} {name}"), &source, 2, None);
            }
            let source = shared_join_source(
                "/data/a",
                order,
                wrapped,
                "bind _ <- Scope.pathInValue(path: j)",
            );
            assert_call_ranges(&format!("shared-projected {name}"), &source, 3, None);
            // 片方の検査（`/data/b`）を覆わない注釈は、必須の受理で断る。
            let source = shared_join_source(
                "/data/b",
                order,
                wrapped,
                r#"bind kept: Scope.PathIn["/data/a"] <- j"#,
            );
            assert_single_error(
                &format!("shared-uncovered {name}"),
                &source,
                "E0519",
                Some("notCovered"),
            );
        }
    }
    // 三つの腕のどの順でも、検査の範囲は固定の型の範囲 `/data/**` に揃う。
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        for at in [false, true] {
            assert_call_ranges(
                &format!("three-arm {order:?} {at}"),
                &three_arm_source(order, at),
                2,
                Some(r#"["/data/**"]"#),
            );
        }
    }
    for order in [true, false] {
        // 同じ検査の値が、二つの合流で違う閉じた範囲（Top と `/data/**`）と出会う。範囲は
        // 一つに決まらないので早めに結ばず、どちらの順でも合流の一方が型の誤りになる。
        let (first, second) = if order { ("top", "q") } else { ("q", "top") };
        let source = path_source(&format!(
            r#"function sample(flag: Boolean, path: String, top: Scope.PathIn, q: Scope.PathIn["/data/**"]) -> Unit
 bind checked <- Scope.checkPathIn(pattern: "/data/**", path: path)
 match checked with
 case Result.Ok(value) ->
  bind a <- if flag then {first} else value end if
  bind b <- if flag then {second} else value end if
  ()
 case Result.Error(_) -> ()
 end match
end function"#
        ));
        assert_single_error(&format!("two-closed {order}"), &source, "E0401", None);
        // パターンがリテラルの `At` は、その範囲を合流の相手の閉じた範囲で書き換えない。
        // パターンが引数の `At` は、合流の相手の範囲になる。
        let join = if order {
            "if flag then q else v end if"
        } else {
            "if flag then v else q end if"
        };
        for (pattern, expected) in [(r#""/data/a""#, false), ("dynamic", true)] {
            let source = path_source(&format!(
                r#"function sample(flag: Boolean, bases: Scope.PathBases, dynamic: String, path: String, q: Scope.PathIn["/data/**"]) -> Unit
 bind b <- Scope.checkPathInAt(bases: bases, pattern: {pattern}, path: path)
 match b with
 case Result.Ok(v) ->
  bind j <- {join}
  ()
 case Result.Error(_) -> ()
 end match
end function"#
            ));
            let name = format!("at {pattern} {order}");
            if expected {
                assert_call_ranges(&name, &source, 1, Some(r#"["/data/**"]"#));
            } else {
                assert_single_error(&name, &source, "E0401", None);
            }
        }
    }
}

fn assert_top_calls(name: &str, source: &str) {
    let result = check(source);
    assert!(
        !result.diagnostics.iter().any(|d| d.is_error()),
        "{name}: {source}\n{:?}",
        result.diagnostics
    );
    let program = result.program.unwrap();
    let scoped: Vec<_> = program
        .types
        .call_ranges
        .iter()
        .filter(|(_, ranges)| !ranges.is_empty())
        .collect();
    assert_eq!(scoped.len(), 2, "{name}: {scoped:?}");
    assert!(
        scoped.iter().all(|(_, ranges)| ranges
            .iter()
            .all(|range| *range == benitoite_core::types::builtin::RangeIndex::TOP)),
        "{name}: {scoped:?}"
    );
    let core = pipeline::desugar_checked(&program).unwrap();
    assert!(benitoite_core::ir::check::check_program(&core).is_empty());
}

#[test]
fn scope_acceptance_rejects_unknown_uncovered_pipe_and_implicit_widening() {
    for (body, reason) in [
        (
            r#"function sample(top: Scope.PathIn) -> Unit
 bind w: Scope.PathIn["/data/**"] <- Scope.widenPathIn(path: top)
 ()
end function"#,
            "unknownSource",
        ),
        (
            r#"function sample(path: String) -> Unit
 bind first <- Scope.checkPathIn(pattern: "/data/**", path: path)
 match first with
 case Result.Ok(p) ->
  bind q <- p
  bind w: Scope.PathIn["/**"] <- Scope.widenPathIn(path: q)
  ()
 case Result.Error(_) -> ()
 end match
end function"#,
            "unknownSource",
        ),
        (
            r#"function sample(pattern: String, path: String) -> Result[Scope.PathIn["/data/**"], Scope.ScopeError]
 return Scope.checkPathIn(pattern: pattern, path: path)
end function"#,
            "unknownSource",
        ),
        (
            r#"function sample(path: String) -> Result[Scope.PathIn["/data/a"], Scope.ScopeError]
 return Scope.checkPathIn(pattern: "/data/**", path: path)
end function"#,
            "notCovered",
        ),
        (
            r#"function sample(value: Scope.PathIn["/data/**"]) -> String
 return Scope.pathInValue(path: value)
end function"#,
            "unknownSource",
        ),
        (
            r#"function sample(path: String) -> Result[Scope.PathIn["/data/**"], Scope.ScopeError]
 return "/data/**" |> Scope.checkPathIn(path: path)
end function"#,
            "unknownSource",
        ),
        (
            r#"function sample(path: String) -> Result[Scope.PathIn["/data/**"], Scope.ScopeError]
 bind result <- Scope.checkPathIn(pattern: "/data/**", path: path)
 return match result with
 case Result.Ok(value) ->
  bind narrow: Scope.PathIn["/data/a"] <- Scope.widenPathIn(path: value)
  Result.Ok(value)
 case Result.Error(error) -> Result.Error(error)
 end match
end function"#,
            "notCovered",
        ),
        // 合流の結果の Top の要求を、狭い範囲を注釈した出どころへ流さない。
        // 注釈のない検査の値と、狭い範囲の引数との合流（両方の順と match）。
        (
            r#"function sample(flag: Boolean, path: String, q: Scope.PathIn["/data/**"]) -> String
 bind checked <- Scope.checkPathIn(pattern: "/data/**", path: path)
 return match checked with
 case Result.Ok(value) ->
  bind j <- if flag then q else value end if
  Scope.pathInValue(path: j)
 case Result.Error(_) -> "error"
 end match
end function"#,
            "unknownSource",
        ),
        (
            r#"function sample(flag: Boolean, path: String, q: Scope.PathIn["/data/**"]) -> String
 bind checked <- Scope.checkPathIn(pattern: "/data/**", path: path)
 return match checked with
 case Result.Ok(value) ->
  bind j <- if flag then value else q end if
  Scope.pathInValue(path: j)
 case Result.Error(_) -> "error"
 end match
end function"#,
            "unknownSource",
        ),
        (
            r#"function sample(flag: Boolean, path: String, q: Scope.PathIn["/data/**"]) -> String
 bind checked <- Scope.checkPathIn(pattern: "/data/**", path: path)
 return match checked with
 case Result.Ok(value) ->
  bind j <- match flag with
   case true -> value
   case false -> q
   end match
  Scope.pathInValue(path: j)
 case Result.Error(_) -> "error"
 end match
end function"#,
            "unknownSource",
        ),
        // 範囲を注釈した検査の成功値と、狭い範囲を注釈した束縛の値の合流。
        (
            r#"function sample(flag: Boolean, path: String) -> String
 bind checked: Result[Scope.PathIn["/data/**"], Scope.ScopeError] <- Scope.checkPathIn(pattern: "/data/**", path: path)
 return match checked with
 case Result.Ok(value) ->
  bind j <- if flag then value else value end if
  Scope.pathInValue(path: j)
 case Result.Error(_) -> "error"
 end match
end function"#,
            "unknownSource",
        ),
        (
            r#"function sample(flag: Boolean, path: String) -> String
 bind checked: Result[Scope.PathIn["/data/**"], Scope.ScopeError] <- Scope.checkPathIn(pattern: "/data/**", path: path)
 return match checked with
 case Result.Ok(value) -> Scope.pathInValue(path: if flag then value else value end if)
 case Result.Error(_) -> "error"
 end match
end function"#,
            "unknownSource",
        ),
        (
            r#"function sample(flag: Boolean, path: String) -> String
 bind checked <- Scope.checkPathIn(pattern: "/data/**", path: path)
 return match checked with
 case Result.Ok(value) ->
  bind k: Scope.PathIn["/data/**"] <- value
  bind j <- if flag then k else k end if
  Scope.pathInValue(path: j)
 case Result.Error(_) -> "error"
 end match
end function"#,
            "unknownSource",
        ),
        // 検査の値を狭い範囲の引数と合流させると、検査はその範囲になる。その範囲が
        // 検査の条件を覆わなければ断り、覆っても射影の Top の要求とは食い違う。
        (
            r#"function sample(flag: Boolean, path: String, q: Scope.PathIn["/data/**"]) -> String
 bind checked <- Scope.checkPathIn(pattern: "/other/**", path: path)
 return match checked with
 case Result.Ok(value) ->
  bind j <- if flag then q else value end if
  "ok"
 case Result.Error(_) -> "error"
 end match
end function"#,
            "notCovered",
        ),
        (
            r#"function sample(flag: Boolean, path: String, q: Scope.PathIn["/data/**"]) -> String
 bind checked <- Scope.checkPathIn(pattern: "/data/a", path: path)
 return match checked with
 case Result.Ok(value) ->
  bind j <- if flag then q else value end if
  Scope.pathInValue(path: j)
 case Result.Error(_) -> "error"
 end match
end function"#,
            "unknownSource",
        ),
    ] {
        let source = path_source(body);
        let result = check(&source);
        let errors: Vec<_> = result.diagnostics.iter().filter(|d| d.is_error()).collect();
        assert_eq!(errors.len(), 1, "{source}\n{errors:?}");
        assert_eq!(
            errors[0].code.unwrap().info().id,
            "E0519",
            "{source}\n{errors:?}"
        );
        assert!(scope_reason(errors[0]) == Some(reason), "{errors:?}");
        assert_eq!(scope_definition(errors[0]), Some("sample"), "{errors:?}");
        assert!(
            errors[0]
                .notes
                .iter()
                .any(|note| note == "this call is in `sample`"),
            "{errors:?}"
        );
    }
}

// 関門: 注釈のない検査の値と Top の値の合流は、検査を Top にするだけで、狭い範囲の
// 契約（注釈した束縛・引数・戻り型、範囲を注釈した検査）へ Top を流さない。合流の
// 範囲の変数を相手の閉じた範囲とつなぐ解き方が、範囲を広げて受理する退行を捕まえる。
#[test]
fn joins_with_top_values_do_not_reach_narrow_contracts() {
    for body in [
        r#"function sample(flag: Boolean, path: String, top: Scope.PathIn) -> Unit
 bind checked <- Scope.checkPathIn(pattern: "/data/**", path: path)
 match checked with
 case Result.Ok(value) ->
  bind j: Scope.PathIn["/data/**"] <- if flag then top else value end if
  ()
 case Result.Error(_) -> ()
 end match
end function"#,
        r#"function sample(flag: Boolean, path: String, top: Scope.PathIn) -> Unit
 bind checked <- Scope.checkPathIn(pattern: "/data/**", path: path)
 match checked with
 case Result.Ok(value) ->
  bind j: Scope.PathIn["/data/**"] <- match flag with
   case true -> value
   case false -> top
   end match
  ()
 case Result.Error(_) -> ()
 end match
end function"#,
        r#"function need(p: Scope.PathIn["/data/**"]) -> String
 return "ok"
end function
function sample(flag: Boolean, path: String, top: Scope.PathIn) -> String
 bind checked <- Scope.checkPathIn(pattern: "/data/**", path: path)
 return match checked with
 case Result.Ok(value) -> need(p: if flag then top else value end if)
 case Result.Error(_) -> "error"
 end match
end function"#,
        r#"function sample(flag: Boolean, path: String, top: Scope.PathIn) -> Result[Scope.PathIn["/data/**"], Scope.ScopeError]
 bind checked <- Scope.checkPathIn(pattern: "/data/**", path: path)
 return match checked with
 case Result.Ok(value) -> Result.Ok(if flag then top else value end if)
 case Result.Error(error) -> Result.Error(error)
 end match
end function"#,
        r#"function sample(flag: Boolean, path: String, top: Scope.PathIn) -> String
 bind checked: Result[Scope.PathIn["/data/**"], Scope.ScopeError] <- Scope.checkPathIn(pattern: "/data/**", path: path)
 return match checked with
 case Result.Ok(value) ->
  bind j <- if flag then top else value end if
  Scope.pathInValue(path: j)
 case Result.Error(_) -> "error"
 end match
end function"#,
    ] {
        let source = path_source(body);
        let result = check(&source);
        let errors: Vec<_> = result.diagnostics.iter().filter(|d| d.is_error()).collect();
        assert_eq!(errors.len(), 1, "{source}\n{errors:?}");
        assert_eq!(
            errors[0].code.unwrap().info().id,
            "E0401",
            "{source}\n{errors:?}"
        );
    }
}

// 関門: 通常の入口で停止情報から選ぶ注記と修正案を守る。
// 局所の受理テストでは番号付けの停止を診断へ渡す接続を検査できない。
#[test]
fn numbering_and_local_budget_diagnostics_explain_different_losses() {
    let mut expanded = String::from("const c0: Integer = 0\n");
    for index in 1..=20 {
        expanded.push_str(&format!(
            "const c{index}: Integer = c{} + c{}\n",
            index - 1,
            index - 1
        ));
    }
    expanded.push_str("function sample(path: String) -> Result[Scope.PathIn[\"/data/**\"], Scope.ScopeError]\n bind _ <- c20\n return Scope.checkPathIn(pattern: \"/data/**\", path: path)\nend function\n");
    let mut retained = String::from(
        "function sample(path: String) -> Unit\n bind first <- Scope.checkPathIn(pattern: \"/data/**\", path: path)\n",
    );
    for index in 0..511 {
        retained.push_str(&format!(
            " bind kept{index} <- Scope.checkPathIn(pattern: \"/data/**\", path: path)\n"
        ));
    }
    retained.push_str(" match first with\n case Result.Ok(p) ->\n bind wide: Scope.PathIn[\"/data/**\"] <- Scope.widenPathIn(path: p)\n ()\n case Result.Error(_) -> ()\n end match\n ()\nend function\n");
    for (body, numbering) in [(expanded, true), (retained, false)] {
        let result = check(&path_source(&body));
        let errors: Vec<_> = result.diagnostics.iter().filter(|d| d.is_error()).collect();
        assert_eq!(errors.len(), 1, "{errors:?}");
        let diagnostic = errors[0];
        assert_eq!(diagnostic.code.unwrap().info().id, "E0519");
        assert!(
            scope_reason(diagnostic) == Some("budgetExceeded"),
            "{diagnostic:?}"
        );
        assert_eq!(
            diagnostic
                .notes
                .iter()
                .any(|n| n.contains("all Scope rules in this definition require Top")),
            numbering,
            "{diagnostic:?}"
        );
        assert_eq!(
            diagnostic
                .notes
                .iter()
                .any(|n| n
                    .contains("provenance was forgotten while literal patterns remain readable")),
            !numbering,
            "{diagnostic:?}"
        );
        if numbering {
            assert!(
                diagnostic
                    .helps
                    .iter()
                    .any(|h| h.message.contains("split this definition")),
                "{diagnostic:?}"
            );
        } else {
            assert!(
                diagnostic
                    .notes
                    .iter()
                    .any(|n| n.contains("body items limit")),
                "{diagnostic:?}"
            );
        }
    }
}

#[test]
fn reversed_request_literals_are_rejected_before_scope_acceptance() {
    for (ret, narrow) in [
        ("Http.RequestIn[\"api.example.com\", 443]", true),
        ("Http.RequestIn", false),
    ] {
        for direct in [true, false] {
            let (setup, minimum, maximum) = if direct {
                ("", "443", "80")
            } else {
                (
                    " bind minimum <- 443\n bind maximum <- 80\n",
                    "minimum",
                    "maximum",
                )
            };
            let source = format!(
                r#"import Benitoite.Unofficial.Network.Http
function sample(request: Http.ClientRequest) -> Result[{ret}, Http.RequestCheckError]
{setup} return Http.checkRequestIn(hostPattern: "api.example.com", minimumPort: {minimum}, maximumPort: {maximum}, request: request)
end function"#
            );
            let result = check(&source);
            let errors: Vec<_> = result.diagnostics.iter().filter(|d| d.is_error()).collect();
            // ポートの既知不良は本体の後で先に報告する。先行する誤りがあるため
            // 必須の受理の診断へ進まず、狭い注釈とTopのどちらでも同じ追加拒否になる。
            // 局所解析で逆転を未知にする契約は scope::local_tests の表が検査する。
            // bindで名前を付けた引数は追加検査の対象外で、従来の必須受理へ進む。
            let expected = if direct {
                vec!["E0461"]
            } else if narrow {
                vec!["E0519"]
            } else {
                vec![]
            };
            assert_eq!(
                errors
                    .iter()
                    .map(|d| d.code.unwrap().info().id)
                    .collect::<Vec<_>>(),
                expected,
                "{errors:?}"
            );
            if !direct && narrow {
                assert!(
                    scope_reason(errors[0]) == Some("unknownSource"),
                    "{errors:?}"
                );
            }
            assert_eq!(result.program.is_some(), expected.is_empty());
        }
    }
}

#[test]
fn numbering_budget_applies_to_a_rule_after_the_expanding_constant() {
    let mut source = String::from("import Benitoite.Unofficial.Scope\nconst c0: Integer = 0\n");
    for i in 1..=40 {
        source.push_str(&format!("const c{i}: Integer = c{} + c{}\n", i - 1, i - 1));
    }
    source.push_str(
        r#"function sample(path: String) -> Result[Scope.PathIn["/data/**"], Scope.ScopeError]
 bind _ <- c40
 return Scope.checkPathIn(pattern: "/data/**", path: path)
end function"#,
    );
    let result = check(&source);
    let errors: Vec<_> = result.diagnostics.iter().filter(|d| d.is_error()).collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].code.unwrap().info().id, "E0519");
    assert!(
        scope_reason(errors[0]) == Some("budgetExceeded"),
        "{errors:?}"
    );
    // 番号付けを止めた定義では番号を補わず、定義名だけを残す。
    let Some(benitoite_core::diag::data::DiagData::Scope(data)) = errors[0].data.as_deref() else {
        panic!("{errors:?}");
    };
    assert_eq!(data.surface_preorder, None, "{errors:?}");
    assert_eq!(scope_definition(errors[0]), Some("sample"), "{errors:?}");
}

#[test]
fn function_values_holes_and_unannotated_widen_do_not_invent_ranges() {
    for (body, code) in [
        (
            r#"function sample(path: String) -> Result[Scope.PathIn["/data/**"], Scope.ScopeError]
 bind check <- Scope.checkPathIn
 return check(pattern: "/data/**", path: path)
end function"#,
            "E0401",
        ),
        (
            r#"function sample(path: String) -> Result[Scope.PathIn["/data/**"], Scope.ScopeError]
 bind check <- Scope.checkPathIn(pattern: "/data/**", path: _)
 return check(path: path)
end function"#,
            "E0401",
        ),
        (
            r#"function sample() -> Unit
 bind result <- Scope.checkPathIn(pattern: "/data/**", path: "/data/a")
 match result with
 case Result.Ok(value) ->
  bind _ <- Scope.widenPathIn(path: value)
  ()
 case Result.Error(_) -> ()
 end match
end function"#,
            "E0407",
        ),
    ] {
        let source = path_source(body);
        let result = check(&source);
        let errors: Vec<_> = result.diagnostics.iter().filter(|d| d.is_error()).collect();
        assert!(!errors.is_empty(), "{source}");
        assert!(
            errors
                .iter()
                .all(|error| error.code.unwrap().info().id == code),
            "{source}\n{errors:?}"
        );
    }
}

#[test]
fn acceptance_checks_definitions_before_implementation_methods() {
    let source = path_source(
        r#"trait Project[T]
 function project(value: T) -> String
end trait
implement Project[Scope.PathIn["/data/**"]]
 function project(value: Scope.PathIn["/data/**"]) -> String
  return Scope.pathInValue(path: value)
 end function
end implement
function ordinary(value: Scope.PathIn["/data/**"]) -> String
 return Scope.pathInValue(path: value)
end function"#,
    );
    let result = check(&source);
    let errors: Vec<_> = result.diagnostics.iter().filter(|d| d.is_error()).collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].code.unwrap().info().id, "E0519");
    assert_eq!(scope_definition(errors[0]), Some("ordinary"), "{errors:?}");
    let method_only = source[..source.find("function ordinary").unwrap()].to_string();
    let result = check(&method_only);
    let errors: Vec<_> = result.diagnostics.iter().filter(|d| d.is_error()).collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].code.unwrap().info().id, "E0519");
    assert_eq!(scope_definition(errors[0]), Some("project"), "{errors:?}");
    assert!(
        errors[0]
            .notes
            .iter()
            .any(|note| note == "this call is in the method `project` of an implement block"),
        "{errors:?}"
    );
}

// 関門: 旧来の範囲変数なしの操作も、全節がそろう名前の狭原子だけを消す。
// 節自身の同名・別対象の IO は外側へ残る。既存の VM テストは Top の操作だけである。
#[test]
fn handlers_remove_complete_names_and_keep_clause_io_at_its_own_scope() {
    let remaining_clauses = r#"
 case File.openReader(path) -> 0
 case File.readLine(reader) -> 0
 case File.readBytes(path) -> 0
 case File.readTextIn(path) -> 0
 case File.readBytesIn(path) -> 0
 case File.readLines(path) -> 0
 case File.exists(path) -> 0
 case File.info(path) -> 0
 case File.listDirectory(path) -> 0
 case File.walk(path) -> 0
 case File.canonicalize(path) -> 0
 case File.readChunk(reader, maximumBytes) -> 0"#;
    for (name, remaining, clause, upper, expected) in [
        ("complete", remaining_clauses, "0", "", None),
        ("partial", "", "0", "", Some("E0501")),
        (
            "clause IO remains",
            remaining_clauses,
            "outside()",
            r#"uses File.Read["/logs/**"]"#,
            None,
        ),
        (
            "clause IO needs its own bound",
            remaining_clauses,
            "outside()",
            "",
            Some("E0501"),
        ),
    ] {
        let source = format!(
            r#"import Benitoite.Unofficial.IO.File
function protected() -> Integer uses File.Read["/data/a"]
 return 1
end function
function outside() -> Integer uses File.Read["/logs/**"]
 return 2
end function
function sample() -> Integer {upper}
 return handle
  protected()
 with
 case File.readText(path) -> {clause}
 {remaining}
 end handle
end function"#
        );
        assert_handler_contract(name, &source, expected);
    }

    // 後のハンドラの節が run の関数引数を決める場合も、最終の狭原子を消す。
    // 通常入口から脱糖・IR 検査まで結び、仮の範囲変数付き署名だけで代用しない。
    for (name, tail) in [
        ("direct late atom", "return run(protected)"),
        (
            "late atom from later clause",
            "return handle tick() with\n case tick() -> resume(run(protected))\n end handle",
        ),
    ] {
        let source = format!(
            r#"import Benitoite.Unofficial.IO.File
effect Tick
 function tick() -> Integer
end effect
function protected() -> Integer uses File.Read["/data/a"]
 return 1
end function
function sample() -> Integer
 bind run <- lambda(f)
  return handle
   f()
  with
  case File.readText(path) -> 0
  {remaining_clauses}
  end handle
 end lambda
 {tail}
end function"#
        );
        assert_handler_contract(name, &source, None);
    }
}

// 関門: 利用者の操作の固定範囲は、保護本体や節から選んだ添字で置換しない。
#[test]
fn user_operation_clauses_keep_their_declared_fixed_scope() {
    for (name, body, target, expected) in [
        ("called", "save(value)", "/data/**", None),
        ("unused", "()", "/data/**", None),
        ("called mismatch", "save(value)", "/other/**", Some("E0401")),
        ("unused mismatch", "()", "/other/**", Some("E0401")),
    ] {
        let source = path_source(&format!(
            r#"effect Save
 function save(value: Scope.PathIn["/data/**"]) -> Unit
end effect
function accept(value: Scope.PathIn["{target}"]) -> Unit
 ()
end function
function sample(value: Scope.PathIn["/data/**"]) -> Unit
 handle
  {body}
 with
 case save(captured) -> accept(captured)
 end handle
end function"#
        ));
        assert_handler_contract(name, &source, expected);
    }
}

// 関門: handle の節を待つための制約解決で Scope の既定値を早期に確定しない。
#[test]
fn an_unrelated_handler_does_not_finalize_a_prior_scope_check_before_its_later_use() {
    for (name, body) in [
        (
            "use after handler",
            r#"bind _ <- handle
  1
 with
 case tick() -> resume(1)
 end handle
 return match checked with
 case Result.Ok(value) -> accept(value)
 case Result.Error(_) -> 0
 end match"#,
        ),
        (
            "use in unused clause",
            r#"return handle
  1
 with
 case tick() ->
  match checked with
  case Result.Ok(value) -> accept(value)
  case Result.Error(_) -> 0
  end match
 end handle"#,
        ),
        (
            "use in called clause",
            r#"return handle
  tick()
 with
 case tick() ->
  match checked with
  case Result.Ok(value) -> accept(value)
  case Result.Error(_) -> 0
  end match
 end handle"#,
        ),
    ] {
        let source = path_source(&format!(
            r#"effect Tick
 function tick() -> Integer
end effect
function accept(value: Scope.PathIn) -> Integer
 return 7
end function
function sample(path: String) -> Integer
 bind checked <- Scope.checkPathIn(pattern: "/data/**", path: path)
 {body}
end function"#
        ));
        let result = check(&source);
        assert!(
            !result.diagnostics.iter().any(|d| d.is_error()),
            "{name}: {source}\n{:?}",
            result.diagnostics
        );
        let program = result.program.unwrap();
        let selected: Vec<_> = program
            .types
            .call_ranges
            .iter()
            .filter(|(_, ranges)| !ranges.is_empty())
            .collect();
        assert_eq!(selected.len(), 1, "{name}: {selected:?}");
        assert_eq!(
            selected[0].1.as_slice(),
            &[benitoite_core::types::builtin::RangeIndex::TOP],
            "{name}"
        );
        let core = pipeline::desugar_checked(&program).unwrap();
        assert!(
            benitoite_core::ir::check::check_program(&core).is_empty(),
            "{name}"
        );
    }
}

fn assert_handler_contract(name: &str, source: &str, expected: Option<&str>) {
    let result = check(source);
    let errors: Vec<_> = result.diagnostics.iter().filter(|d| d.is_error()).collect();
    let actual: Vec<_> = errors
        .iter()
        .map(|error| error.code.unwrap().info().id)
        .collect();
    assert_eq!(
        actual,
        expected.into_iter().collect::<Vec<_>>(),
        "{name}: {source}\n{errors:?}"
    );
    if expected.is_none() {
        let core = pipeline::desugar_checked(&result.program.unwrap()).unwrap();
        assert!(
            benitoite_core::ir::check::check_program(&core).is_empty(),
            "{name}"
        );
    }
}

// 関門: 検査から実際の IO までの接続を、本物のファイルと両方の IO 方式で守る。
#[path = "scoped_calls/range_runtime.rs"]
mod range_runtime;
use range_runtime::run_range_parameter_file_case;

#[test]
fn range_parameter_io_runs_with_caller_instantiation() {
    run_range_parameter_file_case("direct", "", "bind result <- readUnder(path: path)");
}

#[test]
fn range_parameter_function_value_runs() {
    run_range_parameter_file_case(
        "value",
        r#"
function apply[range R: path](path: Scope.PathIn[R]) -> Result[String, IOError] uses File.Read[R]
 bind invoke <- lambda(reader: function(path: Scope.PathIn[R]) -> Result[String, IOError] uses File.Read[R]) -> Result[String, IOError] uses File.Read[R]
  return reader(path: path)
 end lambda
 return invoke(reader: readUnder)
end function
"#,
        "bind result <- apply(path: path)",
    );
}

#[test]
fn nested_range_parameter_call_passes_through() {
    run_range_parameter_file_case(
        "nested",
        r#"
function nested[range R: path](path: Scope.PathIn[R]) -> Result[String, IOError] uses File.Read[R]
 return readUnder(path: path)
end function
"#,
        "bind result <- nested(path: path)",
    );
}

#[test]
fn method_range_parameter_runs() {
    run_range_parameter_file_case(
        "method",
        r#"
trait Store[T]
 function load[range R: path](target: T, path: Scope.PathIn[R]) -> Result[String, IOError] uses File.Read[R]
end trait
implement Store[Integer]
 function load[range R: path](target: Integer, path: Scope.PathIn[R]) -> Result[String, IOError] uses File.Read[R]
  return File.readTextIn(path: path)
 end function
end implement
"#,
        "bind result <- Store.load(target: 1, path: path)",
    );
}

#[test]
fn lambda_captures_range_value() {
    run_range_parameter_file_case(
        "lambda",
        r#"
function reader[range R: path](path: Scope.PathIn[R]) -> (function() -> Result[String, IOError] uses File.Read[R])
 return lambda() -> Result[String, IOError] uses File.Read[R]
  return File.readTextIn(path: path)
 end lambda
end function
"#,
        "bind read <- reader(path: path)\n bind result <- read()",
    );
}

// 旧入口の実行時 Error は旧六構成子に留まり、新しい At を返さない（設計書 03-06「Scope」）。
// タグ表の照合だけでは、標準のラッパーと組込み本体の振り分けには届かない。
#[test]
fn legacy_api_never_returns_at() {
    use benitoite_core::types::scope::{Path, expr::PathEnv};
    use benitoite_vm::runtime::heap::HeapConfig;
    use benitoite_vm::runtime::io::services::RunInput;
    use benitoite_vm::runtime::run::{
        self, EndKind, NoInterrupt, OutputTarget, RunEnv, StdinSource,
    };
    use benitoite_vm::vm::{ExecMode, VmConfig};
    let source = r#"import Benitoite.Unofficial.Scope
function legacy(error: Scope.ScopeError) -> Integer
 return match error with
  case Scope.ScopeError.InvalidPattern(_, _) -> 1
  case Scope.ScopeError.InvalidTarget(_, _) -> 2
  case Scope.ScopeError.InvalidPortRange(_, _) -> 3
  case Scope.ScopeError.InvalidPort(_) -> 4
  case Scope.ScopeError.OutsideScope(_, _) -> 5
  case Scope.ScopeError.PortOutsideScope(_, _, _) -> 6
  case Scope.ScopeError.At(_) -> 99
 end match
end function
function inspect(pattern: String, path: String, expected: Integer) -> Boolean
 bind plain <- match Scope.checkPath(pattern: pattern, path: path) with
  case Result.Ok(_) -> 0
  case Result.Error(error) -> legacy(error)
 end match
 bind checked <- match Scope.checkPathIn(pattern: pattern, path: path) with
  case Result.Ok(_) -> 0
  case Result.Error(error) -> legacy(error)
 end match
 return plain = expected and checked = expected
end function
function main() -> Result[Unit, String]
 if not inspect(pattern: "/bad//path", path: "/x", expected: 1) then return Result.Error("pattern") end if
 if not inspect(pattern: "/data/**", path: "relative", expected: 2) then return Result.Error("target") end if
 if not inspect(pattern: "/data/**", path: "/other", expected: 5) then return Result.Error("membership") end if
 if not inspect(pattern: "/data/**", path: "/data/x", expected: 0) then return Result.Error("success") end if
 return Result.Ok(())
end function"#;
    let checked = pipeline::check_text(
        "legacy-at.bnt",
        source.as_bytes(),
        CheckOptions {
            require_main: true,
            deny_warnings: false,
        },
    );
    assert_eq!(checked.error_count(), 0, "{:?}", checked.diagnostics);
    let program = checked.program.unwrap();
    let core = pipeline::desugar_checked(&program).unwrap();
    let compiled = pipeline::compile(&core, checked.sources, &program.types.narrowed).unwrap();
    benitoite_core::bytecode::verify::verify(&compiled).unwrap();
    for mode in [ExecMode::Direct, ExecMode::Request] {
        let end = run::run_program(
            &compiled,
            RunEnv {
                builtins: benitoite_std::builtins::funcs::PARTS,
                externals: None,
                input: RunInput {
                    path_env: PathEnv::new(
                        Path::parse("/").unwrap(),
                        Path::parse("/").unwrap(),
                        None,
                        None,
                        None,
                        None,
                    )
                    .unwrap(),
                    arguments: vec![],
                    working_directory: "/".into(),
                    script_directory: "/".into(),
                },
                stdin: StdinSource::Empty,
                stdout: OutputTarget::Capture(Default::default()),
                stderr: OutputTarget::Capture(Default::default()),
                interrupt: Box::new(NoInterrupt),
                parts: None,
                http_proxy: None,
                mode,
                vm: VmConfig::default(),
                heap: HeapConfig::default(),
                dev_panic_after_first_write: false,
                profiler: None,
            },
        );
        assert_eq!(end.end, EndKind::Returned, "{mode:?}: {end:?}");
        assert!(end.main_error.is_none(), "{mode:?}: {end:?}");
        assert!(end.reports.is_empty(), "{mode:?}: {end:?}");
    }
}

include!("scoped_calls/at.rs");

// 旧入口は実行環境の起点を暗黙に読まない。動的な相対形と home 形は、
// 起点を束縛しても旧 InvalidTarget と元の入力を返す（ScopeLegacyContracts）。
#[test]
fn legacy_relative_dynamic_input_is_invalid_target() {
    let extra = r#"function inspect(path: String, invalid: Boolean) -> Boolean
 bind plain <- match Scope.checkPath(pattern: "/project/data/**", path: path) with
 case Result.Ok(_) -> not invalid
 case Result.Error(Scope.ScopeError.InvalidTarget(input, _)) -> invalid and input = path
 case Result.Error(_) -> false
 end match
 bind scoped <- match Scope.checkPathIn(pattern: "/project/data/**", path: path) with
 case Result.Ok(value) ->
  bind original <- Scope.pathInValue(path: value)
  not invalid and original = path
 case Result.Error(Scope.ScopeError.InvalidTarget(input, _)) -> invalid and input = path
 case Result.Error(_) -> false
 end match
 return plain and scoped
end function"#;
    let rows = [
        // Lean: ScopeLegacyContracts.absolute_input。
        ("/project/data/a", false),
        // Lean: ScopeLegacyContracts.relative_rejected (.relativePath)。
        ("a", true),
        // Lean: ScopeLegacyContracts.relative_rejected (.relativePath)。
        ("./a", true),
        // Lean: ScopeLegacyContracts.relative_rejected (.relativePath)。
        (".", true),
        // Lean: ScopeLegacyContracts.relative_rejected (.homePath)。
        ("~/a", true),
        // Lean: ScopeLegacyContracts.relative_rejected (.homePath)。
        ("~", true),
    ];
    for (path, invalid) in rows {
        at_support::run(
            extra,
            &format!(
                r#"if not inspect(path: "{path}", invalid: {invalid}) then return Result.Error("unexpected-result") end if
 return Result.Error("verified")"#,
            ),
            at_support::env(Some("/project/data"), Some(&["/project/data/**"])),
            "verified",
        );
    }
}
