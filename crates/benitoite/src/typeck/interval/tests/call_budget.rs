//! 直接の呼び出しの頭を判定する予算を確かめる。

use super::*;
use budget::{Cap, Limits};

// 関門: 型検査済みの本体入口で、出現表の一参照と操作上限の境界を確かめる。
// 既存の独立表は範囲引数付きの組み込みの頭を含まない（設計書 01-12「Budgeted local scans in interval analysis」）。
#[test]
fn direct_call_budget_respects_primitive_range_arguments() {
    let source = r#"
import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.Process
import Benitoite.Unofficial.IO.File
function direct(bases: Scope.PathBases, path: String) -> Unit
  bind v <- Scope.checkPathInAt(bases: bases, pattern: "{root}/data/**", path: path)
  return ()
end function
function parenthesized(bases: Scope.PathBases, path: String) -> Unit
  bind v <- (Scope.checkPathInAt)(bases: bases, pattern: "{root}/data/**", path: path)
  return ()
end function
function unindexed() -> Unit uses Process.Environment
  bind v <- Process.pathBases()
  return ()
end function
function callee(bases: Scope.PathBases, pattern: String, path: String) -> Unit
  return ()
end function
function ordinary(bases: Scope.PathBases, path: String) -> Unit
  bind v <- callee(bases: bases, pattern: "{root}/data/**", path: path)
  return ()
end function
function operation(path: Scope.PathIn["/data/a"]) -> Result[String, IOError] uses File.Read["/data/**"]
  return File.readTextIn(path: path)
end function
"#;
    identity::tests::fixture_owned(source, |inputs, tables| {
        let run = |name, cap| {
            let input = inputs
                .iter()
                .find(|input| input.definition.name == name)
                .expect("テストで定義した本体");
            let mut budget = Budget {
                limits: Limits {
                    body: Cap {
                        operations: cap,
                        ..Limits::default().body
                    },
                    ..Limits::default()
                },
                ..Budget::default()
            };
            let result = analyze_body(input, tables, &BTreeMap::new(), &mut budget, 4096);
            (result.coverage, budget.body.operations)
        };
        let observed = [
            run(".direct", 1000),
            run(".parenthesized", 1000),
            run(".unindexed", 1000),
            run(".ordinary", 1000),
            run(".operation", 1000),
            run(".direct", 57),
        ];
        assert_eq!(
            observed,
            [57, 59, 18, 71, 26, 57].map(|operations| (Coverage::Prepared, operations))
        );
    });
}
