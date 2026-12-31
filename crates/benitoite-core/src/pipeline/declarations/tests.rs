// テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
#![allow(clippy::unwrap_used, clippy::panic)]

use super::collect_declarations;
use crate::pipeline::memory_entry;
use crate::syntax::ast::Item;
use crate::types::builtin::{BuiltinTypeId, RangeIndex};
use crate::types::{Ty, TyCon};

// 本体に未解決の名前を残す。宣言の収集が本体まで走査すると診断が出る。
#[test]
fn constant_and_method_signatures_do_not_require_resolved_bodies() {
    let source = b"const base: Integer = missingValue
trait Ops[T]
 function first(x: T) -> T
 function second(y: T) -> Boolean
end trait
implement Ops[Integer]
 function first(x: Integer) -> Integer
  return missingFirst
 end function
 function second(y: Integer) -> Boolean
  return missingSecond
 end function
end implement\n";
    let (entry, fs) = memory_entry(&[("main.bnt", source)]);
    let result = collect_declarations(&entry, &fs);
    assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    let inventory = result.inventory.unwrap();
    let entry = inventory.asts.first().unwrap();
    let [constant, _, implementation] = entry.decls.as_slice() else {
        panic!("expected a constant, a trait and its implementation");
    };
    let Item::Impl(implementation) = &implementation.item else {
        panic!("missing implementation");
    };
    let builtin = |id| Ty::Con(TyCon::Builtin(id), vec![], RangeIndex::TOP);
    let integer = builtin(BuiltinTypeId::INTEGER);
    let boolean = builtin(BuiltinTypeId::BOOLEAN);
    let binding = *inventory.resolved.decls.get(constant.item.id()).unwrap();
    let types = &inventory.types;
    let base = types.decl_types.get(binding).unwrap();
    assert!(base.params.is_empty());
    assert_eq!(base.ret, integer);
    let methods = &types.impls.get(implementation.id).unwrap().methods;
    assert_eq!(methods.len(), 2);
    for (method, expected) in methods.iter().zip([&integer, &boolean]) {
        let signature = types.decl_types.get(*method).unwrap();
        assert_eq!(signature.params, std::slice::from_ref(&integer));
        assert_eq!(&signature.ret, expected);
    }
}
