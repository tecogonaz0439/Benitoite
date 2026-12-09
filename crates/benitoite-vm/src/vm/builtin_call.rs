//! 組み込みの実行本体の表と呼び出しの補助（設計書 02-08「Calling built-in functions」）。

use super::builtin_iface::BuiltinDecl;
#[cfg(any(test, feature = "test-hooks"))]
use super::builtin_iface::{Lend, Lent, WorkerWait};
use benitoite_core::builtin_catalog::BuiltinId;

use super::builtin_iface::{CallCtx, Capability, IoServices, Reply, StateServices};
use crate::runtime::Stop;
use crate::runtime::heap::{NoGcCtx, Value};
use crate::vm::InstrRef;

/// VM と参照インタプリタが、同じ文脈で組み込みの関数の包みを呼ぶ。
/// `heap` は呼び出しの区間、`site` は呼んだ命令、`args` は引数の値の並びである。
/// IO と State の口は、その権限の関数を呼ぶときに必須である。
/// 完了・待つ・起動・終了の応答の処理は、呼び出し側が行う（設計書 02-08「Calling built-in functions」）。
#[cfg(any(test, feature = "test-hooks"))]
#[doc(hidden)]
pub fn call_builtin<'e>(
    decl: &BuiltinDecl,
    heap: &mut NoGcCtx<'e>,
    io: Option<&mut dyn IoServices>,
    state: Option<&mut dyn StateServices>,
    site: Option<InstrRef>,
    args: &[Value<'e>],
) -> Result<Reply<'e>, Stop> {
    call_builtin_scoped(decl, &[], heap, io, state, site, args)
}

/// 受理済みの範囲の列を変更せず実行本体へ渡す（設計書 02-08「Calling built-in functions」）。
pub fn call_builtin_scoped<'e>(
    decl: &BuiltinDecl,
    ranges: &[benitoite_core::types::scope::expr::RangeExpr],
    heap: &mut NoGcCtx<'e>,
    io: Option<&mut dyn IoServices>,
    state: Option<&mut dyn StateServices>,
    site: Option<InstrRef>,
    args: &[Value<'e>],
) -> Result<Reply<'e>, Stop> {
    match decl.capability {
        Capability::Io if io.is_none() => {
            return Err(Stop::Internal(
                "io builtin called without io services".into(),
            ));
        }
        Capability::State if state.is_none() => {
            return Err(Stop::Internal(
                "state builtin called without state services".into(),
            ));
        }
        Capability::Pure | Capability::Io | Capability::State => {}
    }
    // 口の参照とトレイトオブジェクトの寿命を、局所の CallCtx を借りる間に縮める。
    let io = io.map(|services| services as &mut dyn IoServices);
    let state = state.map(|services| services as &mut dyn StateServices);
    let ranges = super::builtin_iface::RangeRefs::of(ranges)?;
    let mut call = CallCtx::new(heap, io, state, site).with_ranges(ranges.as_slice());
    (decl.raw)(&mut call, args)
}

/// テストが待つ仕事をその場で実行して結果の値を作る。
/// `args` は待った関数の引数、`site` は呼んだ命令であり、完了の処理にも渡す。
/// リソースと標準入力の貸し出しは IO 実行器が扱うため、ここでは拒む
/// （設計書 02-09「Task waiting and cancellation」）。
#[cfg(any(test, feature = "test-hooks"))]
#[doc(hidden)]
pub fn complete_worker<'e>(
    wait: WorkerWait,
    heap: &mut NoGcCtx<'e>,
    io: &mut dyn IoServices,
    site: Option<InstrRef>,
    args: &[Value<'e>],
) -> Result<Value<'e>, Stop> {
    if wait.lend() != Lend::Nothing {
        return Err(Stop::Internal(
            "synchronous test worker cannot borrow resources or stdin".into(),
        ));
    }
    let done = wait.run(Lent::Nothing);
    let mut call = CallCtx::new(heap, Some(io), None, site);
    done.complete(&mut call.io_ctx()?, args)
}

/// 番号順に並ぶ組み込み実行本体の表（設計書 02-08「Calling built-in functions」）。
pub type BuiltinTable = &'static [&'static [BuiltinDecl]];

/// 番号から、渡された表の登録項目を引く。表にない番号なら `None`（VM は `Stop::Internal` にする）。
pub fn builtin_at(table: BuiltinTable, id: BuiltinId) -> Option<&'static BuiltinDecl> {
    let mut index = usize::from(id.0);
    for part in table {
        if index < part.len() {
            return part.get(index);
        }
        index = index.checked_sub(part.len())?;
    }
    None
}
