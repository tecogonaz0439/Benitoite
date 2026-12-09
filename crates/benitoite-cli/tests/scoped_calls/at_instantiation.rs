//! 通常のソースを VM と参照インタプリタへ共通に渡す（設計書 07-03「Differential testing」）。

fn source(extra: &str, body: &str) -> String {
    format!(
        r#"import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.Process
function checkUnder[range R: path](witness: Scope.PathIn[R], bases: Scope.PathBases, dynamic: String, path: String) -> Result[Scope.PathIn[R], Scope.ScopeError]
 return Scope.checkPathInAt(bases: bases, pattern: dynamic, path: path)
end function
function status[range R: path](checked: Result[Scope.PathIn[R], Scope.ScopeError]) -> String
 return match checked with
 case Result.Ok(_) -> "ok"
 case Result.Error(error) -> match error with
  case Scope.ScopeError.At(detail) -> match Scope.AtDetail.failure(detail) with
   case Scope.AtFailure.StaticIndex -> "static-index"
   case _ -> "unexpected-at-failure"
  end match
  case _ -> "unexpected-legacy-error"
 end match
 end match
end function
function observe[range R: path](witness: Scope.PathIn[R], bases: Scope.PathBases, dynamic: String, path: String) -> String
 bind checked: Result[Scope.PathIn[R], Scope.ScopeError] <- checkUnder(witness: witness, bases: bases, dynamic: dynamic, path: path)
 return status(checked: checked)
end function
{extra}
function main() -> Result[Unit, String] uses Process.Environment
 bind bases <- Process.pathBases()
 bind a <- try Scope.checkPathIn(pattern: "/a/**", path: "/a/x") |> Result.mapError(r: _, f: lambda(error) return "witness-a-failed" end lambda)
 bind b <- try Scope.checkPathIn(pattern: "/b/**", path: "/b/x") |> Result.mapError(r: _, f: lambda(error) return "witness-b-failed" end lambda)
 {body}
end function
"#
    )
}

// 各行は checkAt の成功と staticIndex の拒否を含む。同じ入力と独立の期待を三経路で使う。
pub fn cases() -> [(&'static str, String, &'static str); 6] {
    [
        // AtCallAdmissibleR.instR / checkAt: observe 内の同じ呼び出しを A、B の順に具体化する。
        (
            "caller",
            source(
                "",
                r#"bind first <- observe(witness: a, bases: bases, dynamic: "/**", path: "/a/x")
 bind second <- observe(witness: b, bases: bases, dynamic: "/**", path: "/a/x")
 return Result.Error(first + "|" + second)"#,
            ),
            "ok|static-index",
        ),
        // AtCallAdmissibleR.instR / RangeIx.inst / checkAt: 二つの位置を交換しても各添字を保つ。
        (
            "parameters",
            source(
                r#"function pair[range R: path, range S: path](left: Scope.PathIn[R], right: Scope.PathIn[S], bases: Scope.PathBases, dynamic: String, path: String) -> String
 bind first: Result[Scope.PathIn[R], Scope.ScopeError] <- checkUnder(witness: left, bases: bases, dynamic: dynamic, path: path)
 bind second: Result[Scope.PathIn[S], Scope.ScopeError] <- checkUnder(witness: right, bases: bases, dynamic: dynamic, path: path)
 return status(checked: first) + "|" + status(checked: second)
end function"#,
                r#"bind first <- pair(left: a, right: b, bases: bases, dynamic: "/**", path: "/a/x")
 bind second <- pair(left: b, right: a, bases: bases, dynamic: "/**", path: "/a/x")
 return Result.Error(first + ";" + second)"#,
            ),
            "ok|static-index;static-index|ok",
        ),
        // AtCallAdmissibleR.instR / checkAt: 捕捉した範囲を作成時と逆順に読む。
        (
            "closures",
            source(
                r#"function capture[range R: path](witness: Scope.PathIn[R], bases: Scope.PathBases, dynamic: String, path: String) -> (function() -> String)
 return lambda() -> String
  bind checked: Result[Scope.PathIn[R], Scope.ScopeError] <- checkUnder(witness: witness, bases: bases, dynamic: dynamic, path: path)
  return status(checked: checked)
 end lambda
end function"#,
                r#"bind first <- capture(witness: a, bases: bases, dynamic: "/**", path: "/a/x")
 bind second <- capture(witness: b, bases: bases, dynamic: "/**", path: "/a/x")
 bind reversedB <- second()
 bind reversedA <- first()
 return Result.Error(reversedB + "|" + reversedA)"#,
            ),
            "static-index|ok",
        ),
        // AtCallAdmissibleR.instR / checkAt: 節の具体化を resume の前後で読み、復帰の順も観測する。
        (
            "resume",
            source(
                r#"effect Probe
 function probe[range R: path](witness: Scope.PathIn[R]) -> String
end effect"#,
                r#"bind result <- handle
  bind first <- probe(witness: a)
  bind second <- probe(witness: b)
  "before:" + first + "|before:" + second
 with
 case probe(selected) ->
  bind before <- observe(witness: selected, bases: bases, dynamic: "/**", path: "/a/x")
  bind rest <- resume(before)
  bind after <- observe(witness: selected, bases: bases, dynamic: "/**", path: "/a/x")
  rest + "|after:" + after
 end handle
 return Result.Error(result)"#,
            ),
            "before:ok|before:static-index|after:static-index|after:ok",
        ),
        // AtCallAdmissibleR.instR / checkAt: メソッドの範囲の隠れた引数を通常の関数へ渡す。
        (
            "method",
            source(
                r#"trait Probe[T]
 function probe[range R: path](target: T, witness: Scope.PathIn[R], bases: Scope.PathBases, dynamic: String, path: String) -> String
end trait
implement Probe[Integer]
 function probe[range R: path](target: Integer, witness: Scope.PathIn[R], bases: Scope.PathBases, dynamic: String, path: String) -> String
  bind checked: Result[Scope.PathIn[R], Scope.ScopeError] <- checkUnder(witness: witness, bases: bases, dynamic: dynamic, path: path)
  return status(checked: checked)
 end function
end implement"#,
                r#"bind first <- Probe.probe(target: 1, witness: a, bases: bases, dynamic: "/**", path: "/a/x")
 bind second <- Probe.probe(target: 1, witness: b, bases: bases, dynamic: "/**", path: "/a/x")
 return Result.Error(first + "|" + second)"#,
            ),
            "ok|static-index",
        ),
        // CheckArguments.head (.funName) / Tel.instR / AtCallAdmissibleR.instR: witness を使わず結果の注釈で選ぶ。
        (
            "expected-result",
            source("", r#"bind first: Result[Scope.PathIn["/a/**"], Scope.ScopeError] <- checkUnder(bases: bases, dynamic: "/**", path: "/a/x")
 bind second: Result[Scope.PathIn["/b/**"], Scope.ScopeError] <- checkUnder(bases: bases, dynamic: "/**", path: "/a/x")
 return Result.Error(status(checked: first) + "|" + status(checked: second))"#)
                .replace("function checkUnder[range R: path](witness: Scope.PathIn[R], ", "function checkUnder[range R: path](")
                .replace("checkUnder(witness: witness, ", "checkUnder("),
            "ok|static-index",
        ),
    ]
}
