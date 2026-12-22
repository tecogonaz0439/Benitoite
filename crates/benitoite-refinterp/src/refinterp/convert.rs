//! 組み込みの関数を呼ぶときの値の変換（設計書 02-08「Reference interpreter」）。
//! BuiltinBridge は評価の実行ごとに一つ持つ。呼び出しごとに区間を開き、引数と結果を区間の中で
//! 変換し終えた後、回収の予算に従って回収する。中身を見せない値は Bridge の根の表で
//! 保持し、独自の値には表の位置だけを持たせる。次の区間では表から読み直し、終了時に根を手放す。
//! リソースも独自の番号で表す。セル・Lazy・継続は独自のストアで扱い、Force・Update は
//! 評価器が raw を呼ばず評価する。関数を引数に取るタスクの起動は変換の前に Unsupported にする。

use std::collections::HashMap;
use std::rc::Rc;

use super::resources::{self, Resources, Shared};
use super::value::{Value, Values};
use benitoite_core::builtin_catalog::BuiltinId;
use benitoite_std::builtins::table::builtin_implementation;
use benitoite_vm::runtime::Stop;
use benitoite_vm::runtime::heap::{
    CheckedLen, CtorTag, FieldsKind, Heap, HeapConfig, NoGcCtx, ObjId, ObjKind, OpaqueData,
    RootIdx, RootStack, Trace, Tracer, Value as HeapValue, ValueCtx,
};
use benitoite_vm::runtime::list;
use benitoite_vm::vm::builtin_call::call_builtin_scoped;
use benitoite_vm::vm::builtin_iface::{
    BuiltinDecl, CallCtx, Capability, IoServices, IoWait, Reply, StateServices, WaitRequest,
};
use std::cell::RefCell;

/// 継続の評価に戻す、区間に依存しない組み込みの関数の結果。
#[derive(Debug)]
pub(super) enum BuiltinOutcome {
    Done(Value),
    Stopped(Stop),
    Exited(u8),
    Unsupported(String),
}

/// 組み込みの関数との境目でだけ使う、実行ごとの一時ヒープ。
pub(super) struct BuiltinBridge {
    externals: Option<benitoite_wasmhost::external::ExternalRuntime>,
    external_table: benitoite_core::bytecode::program::ExternalTable,
    heap: Heap,
    roots: RootStack,
    generation: u64,
    pub(super) resources: Shared,
    #[cfg(test)]
    pub(super) overrides: std::collections::HashMap<BuiltinId, &'static BuiltinDecl>,
}

// 関数と位置は評価器の値のまま保持する。ヒープには呼び出しの世代と、その呼び出しの表の
// 番号だけを置くので、ヒープの値や Slot を辿る必要はない。世代を照合して、中身を見せない
// 値の中に残った別の呼び出しの値を拒む（設計書 02-08「Reference interpreter」）。
#[derive(Debug)]
struct RefValue {
    generation: u64,
    index: u32,
}
impl OpaqueData for RefValue {}
impl Trace for RefValue {
    fn trace(&self, _tracer: &mut Tracer<'_>) {}
}

impl BuiltinBridge {
    /// 実行ごとに作る。VM やほかの実行のヒープは借りない。
    pub(super) fn new() -> Self {
        Self {
            externals: None,
            external_table: Default::default(),
            heap: Heap::new(HeapConfig::default()),
            roots: RootStack::new(),
            generation: 0,
            resources: Rc::new(RefCell::new(Resources::default())),
            #[cfg(test)]
            overrides: std::collections::HashMap::new(),
        }
    }

    /// 番号から表を引いて呼ぶ。状態の口は評価器から受け取る。
    #[cfg(test)]
    pub(super) fn call(
        &mut self,
        id: BuiltinId,
        args: &[Value],
        io: &mut dyn IoServices,
        state: Option<&mut dyn StateServices>,
    ) -> BuiltinOutcome {
        let Some(decl) = self.declaration(id) else {
            return BuiltinOutcome::Stopped(Stop::Internal("unknown builtin number".into()));
        };
        self.call_decl(decl, args, io, state)
    }

    /// コア IR が保持した範囲の列を実行本体へ渡す（設計書 02-08「Reference interpreter」）。
    pub(super) fn call_scoped(
        &mut self,
        id: BuiltinId,
        ranges: &[benitoite_core::types::scope::expr::RangeExpr],
        args: &[Value],
        io: &mut dyn IoServices,
        state: Option<&mut dyn StateServices>,
    ) -> BuiltinOutcome {
        let Some(decl) = self.declaration(id) else {
            return BuiltinOutcome::Stopped(Stop::Internal("unknown builtin number".into()));
        };
        self.call_decl_scoped(decl, ranges, args, io, state)
    }

    pub(super) fn external(
        &mut self,
        spec: &std::sync::Arc<benitoite_core::external_decl::ExternalSpec>,
        args: &[Value],
    ) -> Result<Value, Stop> {
        use benitoite_core::bytecode::program::ExternalRef;
        let index = match self
            .external_table
            .functions
            .iter()
            .position(|r| r.spec.id == spec.id)
        {
            Some(i) => i,
            None => {
                let component = match self
                    .external_table
                    .components
                    .iter()
                    .position(|s| std::sync::Arc::ptr_eq(s, &spec.component))
                {
                    Some(i) => i,
                    None => {
                        let i = self.external_table.components.len();
                        self.external_table
                            .components
                            .push(std::sync::Arc::clone(&spec.component));
                        i
                    }
                };
                let i = self.external_table.functions.len();
                self.external_table.functions.push(ExternalRef {
                    spec: std::sync::Arc::clone(spec),
                    component: u32::try_from(component).map_err(|_| invalid_conversion())?,
                    arity: u16::try_from(spec.params.len()).map_err(|_| invalid_conversion())?,
                });
                i
            }
        };
        if self.externals.is_none() {
            self.externals = Some(benitoite_wasmhost::external::ExternalRuntime::new(None)?);
        }
        let runtime = self.externals.as_mut().ok_or_else(invalid_conversion)?;
        let table = &self.external_table;
        let roots = &mut self.roots;
        let result = self.heap.epoch(|ctx| {
            let mut references = Vec::new();
            let mut session = ToHeapSession::default();
            let args = args
                .iter()
                .map(|v| {
                    session.convert(
                        ctx,
                        v,
                        "external argument",
                        roots,
                        &mut references,
                        self.generation,
                    )
                })
                .collect::<Result<Vec<_>, _>>()?;
            let value = benitoite_wasmhost::external::call(
                runtime,
                table,
                u32::try_from(index).map_err(|_| invalid_conversion())?,
                ctx,
                &args,
            )
            .map_err(|e| match e {
                benitoite_vm::vm::external_host::ExternalFailure::Stop(stop) => stop,
                benitoite_vm::vm::external_host::ExternalFailure::Interrupted => {
                    Stop::Internal("reference external call interrupted without a source".into())
                }
            })?;
            // 状態を持つ外部の結果の handle も、組込みの不透明値と同じ根で保持する。
            // 次の呼び出しでは値を作り直さず同じ handle を借りる（設計書 03-10「Execution」）。
            FromHeapSession::default().convert(ctx, value, &mut |ctx, value| {
                if ctx.kind(value) != Some(ObjKind::Opaque) {
                    return Err(invalid_conversion());
                }
                Ok(Value::Opaque(roots.push(ctx, value).0))
            })
        });
        if self.heap.collect_requested() {
            self.heap.collect(&self.roots);
        }
        if let Some(fault) = self.heap.take_fault() {
            return Err(Stop::Internal(fault.detail));
        }
        result
    }

    pub(super) fn declaration(&self, id: BuiltinId) -> Option<&'static BuiltinDecl> {
        #[cfg(test)]
        if let Some(decl) = self.overrides.get(&id) {
            return Some(*decl);
        }
        builtin_implementation(id)
    }

    #[cfg(test)]
    fn call_decl(
        &mut self,
        decl: &BuiltinDecl,
        args: &[Value],
        io: &mut dyn IoServices,
        state: Option<&mut dyn StateServices>,
    ) -> BuiltinOutcome {
        self.call_decl_scoped(decl, &[], args, io, state)
    }

    fn call_decl_scoped(
        &mut self,
        decl: &BuiltinDecl,
        ranges: &[benitoite_core::types::scope::expr::RangeExpr],
        args: &[Value],
        io: &mut dyn IoServices,
        state: Option<&mut dyn StateServices>,
    ) -> BuiltinOutcome {
        let Some(generation) = self.generation.checked_add(1) else {
            return BuiltinOutcome::Stopped(invalid_conversion());
        };
        self.generation = generation;
        let resources = Rc::clone(&self.resources);
        let mut io = resources::Io {
            base: io,
            resources: Rc::clone(&resources),
        };
        // 中身を見せない値の根は実行の終わりまで減らない。このため Value::Opaque の番号は
        // 実行の間同じ根を指し、区間ごとに番号で読み直せる。使い終えた値も保持し続けることは
        // 残る弱さである（設計書 02-08「Reference interpreter」）。
        let roots = &mut self.roots;
        let result = self.heap.epoch(|ctx| {
            let mut references = Vec::new();
            let mut session = ToHeapSession::default();
            let args = args
                .iter()
                .map(|v| session.convert(ctx, v, decl.name, roots, &mut references, generation))
                .collect::<Result<Vec<_>, _>>()?;
            let reply = call_builtin_scoped(
                decl,
                ranges,
                ctx,
                if decl.capability == Capability::Io {
                    Some(&mut io)
                } else {
                    None
                },
                state,
                None,
                &args,
            )?;
            let value = match reply {
                Reply::Done(value) => value,
                Reply::Wait(WaitRequest::Io(IoWait::Worker(wait))) => {
                    // 貸すリソースを独自の表から借り、完了の処理では登録の口を同じ表に戻す。
                    let done = resources
                        .try_borrow_mut()
                        .map_err(|_| resources::fault())?
                        .worker(wait)?;
                    done.complete(
                        &mut CallCtx::new(ctx, Some(&mut io), None, None)
                            .with_ranges(
                                benitoite_vm::vm::builtin_iface::RangeRefs::of(ranges)?.as_slice(),
                            )
                            .io_ctx()?,
                        &args,
                    )?
                }
                Reply::Wait(WaitRequest::Io(
                    IoWait::Sleep { .. } | IoWait::Readiness { .. } | IoWait::Output { .. },
                ))
                | Reply::Wait(WaitRequest::State(_)) => {
                    return Err(Stop::Internal("unsupported reference builtin wait".into()));
                }
                Reply::SpawnTasks(_) => return Ok(BuiltinOutcome::Unsupported(decl.name.into())),
                Reply::Exit(status) => return Ok(BuiltinOutcome::Exited(status.0)),
            };
            FromHeapSession::default()
                .convert(ctx, value, &mut |ctx, v| {
                    if let Some(reference) = ctx.opaque::<RefValue>(v) {
                        if reference.generation != generation {
                            return Err(invalid_conversion());
                        }
                        references
                            .get(
                                usize::try_from(reference.index)
                                    .map_err(|_| invalid_conversion())?,
                            )
                            .cloned()
                            .ok_or_else(invalid_conversion)
                    } else {
                        Ok(Value::Opaque(roots.push(ctx, v).0))
                    }
                })
                .map(BuiltinOutcome::Done)
        });
        // ヒープの検証は回収のときに走るので、原因を探すときは gc-stress の構成で走らせる。
        if self.heap.collect_requested() {
            self.heap.collect(&self.roots);
        }
        if let Some(fault) = self.heap.take_fault() {
            return BuiltinOutcome::Stopped(Stop::Internal(fault.detail));
        }
        if let Ok(mut table) = resources.try_borrow_mut()
            && let Some(fault) = table.take_fault()
        {
            return BuiltinOutcome::Stopped(fault);
        }
        result.unwrap_or_else(BuiltinOutcome::Stopped)
    }
}
impl Drop for BuiltinBridge {
    fn drop(&mut self) {
        self.heap.epoch(|ctx| self.roots.truncate(ctx, 0));
        self.heap.collect(&self.roots);
    }
}

// 番地は識別にだけ使い、元の Rc を表と同じ区間だけ保持する。
// 種類とタグを含め、同じ並びを異なる値として使った場合の混同を防ぐ
// （設計書 02-08「Reference interpreter」）。
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum RefKey {
    Str(usize, usize),
    Bytes(usize, usize),
    Ctor(usize, u32),
    List(usize),
    Map(usize),
    Set(usize),
}
impl RefKey {
    fn of(value: &Value) -> Option<Self> {
        match value {
            Value::Str(s) => Some(Self::Str(Rc::as_ptr(s).cast::<u8>() as usize, s.len())),
            Value::Bytes(s) => Some(Self::Bytes(Rc::as_ptr(s).cast::<u8>() as usize, s.len())),
            Value::Ctor { tag, args } => Some(Self::Ctor(Rc::as_ptr(args) as usize, *tag)),
            Value::List(v) => Some(Self::List(Rc::as_ptr(v) as usize)),
            Value::Map(v) => Some(Self::Map(Rc::as_ptr(v) as usize)),
            Value::Set(v) => Some(Self::Set(Rc::as_ptr(v) as usize)),
            Value::Decimal(_)
            | Value::Location(_)
            | Value::Resource(_)
            | Value::Opaque(_)
            | Value::Dict { .. }
            | Value::Int(_)
            | Value::Float(_)
            | Value::Byte(_)
            | Value::Bool(_)
            | Value::Char(_)
            | Value::Unit
            | Value::Func(_)
            | Value::IoError { .. }
            | Value::Int8(_)
            | Value::Int16(_)
            | Value::Int32(_)
            | Value::UInt16(_)
            | Value::UInt32(_)
            | Value::UInt64(_)
            | Value::Float32(_) => None,
        }
    }
}

#[derive(Default)]
struct ToHeapSession<'e> {
    // None は子を変換している途中を表し、再入を循環として拒む。
    objects: HashMap<RefKey, Option<HeapValue<'e>>>,
    retained: Vec<Value>,
}

enum ToHeap<'a> {
    Remember(RefKey),
    Visit(&'a Value),
    Ctor { tag: u32, len: usize },
    List { len: usize },
    Map { len: usize },
    Set { len: usize },
}

// 子を先に変換し、明示した作業列で親を組み立てる（AGENTS.md「実装の規約」の「再帰の深さ」）。
impl<'e> ToHeapSession<'e> {
    fn convert(
        &mut self,
        ctx: &mut NoGcCtx<'e>,
        value: &Value,
        function: &'static str,
        roots: &RootStack,
        references: &mut Vec<Value>,
        generation: u64,
    ) -> Result<HeapValue<'e>, Stop> {
        let mut pending = vec![ToHeap::Visit(value)];
        let mut ready = Vec::new();
        while let Some(step) = pending.pop() {
            match step {
                ToHeap::Remember(key) => {
                    let value = *ready.last().ok_or_else(invalid_conversion)?;
                    self.objects.insert(key, Some(value));
                }
                ToHeap::Visit(value) => {
                    if let Some(key) = RefKey::of(value) {
                        if let Some(cached) = self.objects.get(&key) {
                            ready.push(cached.ok_or_else(invalid_conversion)?);
                            continue;
                        }
                        self.retained.push(value.clone());
                        self.objects.insert(key, None);
                        pending.push(ToHeap::Remember(key));
                    }
                    match value {
                        Value::Decimal(d) => ready.push(ctx.alloc_decimal(*d)),
                        Value::Resource(id) => ready.push(HeapValue::Resource(*id)),
                        Value::Opaque(n) => {
                            ready.push(roots.get(ctx, RootIdx(*n)).ok_or_else(invalid_conversion)?)
                        }
                        Value::Map(items) if items.items.is_empty() => {
                            ready.push(HeapValue::EmptyMap)
                        }
                        Value::Map(items) => {
                            pending.push(ToHeap::Map {
                                len: items.items.len(),
                            });
                            pending.extend(items.items.iter().rev().map(ToHeap::Visit));
                        }
                        Value::Set(items) if items.items.is_empty() => {
                            ready.push(HeapValue::EmptySet)
                        }
                        Value::Set(items) => {
                            pending.push(ToHeap::Set {
                                len: items.items.len(),
                            });
                            pending.extend(items.items.iter().rev().map(ToHeap::Visit));
                        }
                        Value::Func(_) | Value::Location(_) => {
                            let index = u32::try_from(references.len())
                                .map_err(|_| invalid_conversion())?;
                            references.push(value.clone());
                            ready.push(ctx.alloc_opaque(RefValue { generation, index }));
                        }
                        Value::Dict { .. } => return Err(invalid_conversion()),
                        Value::Int(n) => ready.push(HeapValue::Int(*n)),
                        Value::Int8(n) => ready.push(HeapValue::Int8(*n)),
                        Value::Int16(n) => ready.push(HeapValue::Int16(*n)),
                        Value::Int32(n) => ready.push(HeapValue::Int32(*n)),
                        Value::UInt16(n) => ready.push(HeapValue::UInt16(*n)),
                        Value::UInt32(n) => ready.push(HeapValue::UInt32(*n)),
                        Value::UInt64(n) => ready.push(HeapValue::UInt64(*n)),
                        Value::Float32(n) => ready.push(HeapValue::Float32(*n)),
                        Value::Float(x) => ready.push(HeapValue::Float(*x)),
                        Value::Byte(b) => ready.push(HeapValue::Byte(*b)),
                        Value::Bool(b) => ready.push(HeapValue::Bool(*b)),
                        Value::Char(c) => ready.push(HeapValue::Char(*c)),
                        Value::Unit => ready.push(HeapValue::Unit),
                        Value::Str(s) => ready.push(ctx.alloc_str(s, function)?),
                        Value::Bytes(b) => ready.push(ctx.alloc_bytes(b, function)?),
                        Value::Ctor { tag, args } => {
                            if args.items.is_empty() {
                                ready.push(HeapValue::Tag(CtorTag(*tag)));
                            } else {
                                u32::try_from(args.items.len())
                                    .map_err(|_| invalid_conversion())?;
                                pending.push(ToHeap::Ctor {
                                    tag: *tag,
                                    len: args.items.len(),
                                });
                                pending.extend(args.items.iter().rev().map(ToHeap::Visit));
                            }
                        }
                        Value::List(items) => {
                            let len = items.items.len();
                            CheckedLen::elements(
                                u64::try_from(len).map_err(|_| invalid_conversion())?,
                                function,
                            )?;
                            pending.push(ToHeap::List { len });
                            pending.extend(items.items.iter().rev().map(ToHeap::Visit));
                        }
                        Value::IoError { kind, reason } => {
                            let reason = ctx.alloc_str(reason, function)?;
                            ready.push(ctx.alloc_fields(FieldsKind::IoError, *kind, &[reason])?);
                        }
                    }
                }
                ToHeap::Map { len } | ToHeap::Set { len } => {
                    let start = ready
                        .len()
                        .checked_sub(len)
                        .ok_or_else(invalid_conversion)?;
                    let items = ready.get(start..).ok_or_else(invalid_conversion)?;
                    let value = match step {
                        ToHeap::Map { .. } => {
                            if len % 2 != 0 {
                                return Err(invalid_conversion());
                            }
                            let pairs = items
                                .as_chunks::<2>()
                                .0
                                .iter()
                                .map(|[k, v]| (*k, *v))
                                .collect::<Vec<_>>();
                            benitoite_vm::runtime::map::map_from_sorted(ctx, &pairs, function)?
                        }
                        ToHeap::Set { .. } => {
                            benitoite_vm::runtime::map::set_from_sorted(ctx, items, function)?
                        }
                        ToHeap::Remember(_)
                        | ToHeap::Visit(_)
                        | ToHeap::Ctor { .. }
                        | ToHeap::List { .. } => {
                            return Err(invalid_conversion());
                        }
                    };
                    ready.truncate(start);
                    ready.push(value);
                }
                ToHeap::Ctor { tag, len } => {
                    let start = ready
                        .len()
                        .checked_sub(len)
                        .ok_or_else(invalid_conversion)?;
                    let fields = ready.get(start..).ok_or_else(invalid_conversion)?;
                    let value = ctx.alloc_fields(FieldsKind::Ctor, tag, fields)?;
                    ready.truncate(start);
                    ready.push(value);
                }
                ToHeap::List { len } => {
                    let start = ready
                        .len()
                        .checked_sub(len)
                        .ok_or_else(invalid_conversion)?;
                    let items = ready.get(start..).ok_or_else(invalid_conversion)?;
                    let value = list::from_values(ctx, items, function)?;
                    ready.truncate(start);
                    ready.push(value);
                }
            }
        }
        if ready.len() != 1 {
            return Err(invalid_conversion());
        }
        ready.pop().ok_or_else(invalid_conversion)
    }
}

#[derive(Default)]
struct FromHeapSession {
    objects: HashMap<(ObjId, ObjKind), Option<Value>>,
}

enum FromHeap<'e> {
    Remember((ObjId, ObjKind)),
    Visit(HeapValue<'e>),
    Ctor { tag: u32, len: usize },
    List { len: usize },
    Map { len: usize },
    Set { len: usize },
}

// 区間が閉じる前に、ヒープを指さない値へ戻す。リストは公開 API で読む（設計書 02-08「Reference interpreter」）。
impl FromHeapSession {
    // `opaque` は確保することがあるので、文脈を可変で借りて渡す。
    fn convert<'e, C: std::ops::Deref<Target = ValueCtx<'e>>>(
        &mut self,
        ctx: &mut C,
        value: HeapValue<'e>,
        opaque: &mut impl FnMut(&mut C, HeapValue<'e>) -> Result<Value, Stop>,
    ) -> Result<Value, Stop> {
        let mut pending = vec![FromHeap::Visit(value)];
        let mut ready: Vec<Value> = Vec::new();
        while let Some(step) = pending.pop() {
            match step {
                FromHeap::Remember(key) => {
                    let value = ready.last().ok_or_else(invalid_conversion)?.clone();
                    self.objects.insert(key, Some(value));
                }
                FromHeap::Visit(value) => {
                    if let HeapValue::Obj(_) = value {
                        let key = (
                            ctx.object_id(value).ok_or_else(invalid_conversion)?,
                            ctx.kind(value).ok_or_else(invalid_conversion)?,
                        );
                        if let Some(cached) = self.objects.get(&key) {
                            ready.push(cached.clone().ok_or_else(invalid_conversion)?);
                            continue;
                        }
                        self.objects.insert(key, None);
                        pending.push(FromHeap::Remember(key));
                    }
                    match value {
                        HeapValue::Int(n) => ready.push(Value::Int(n)),
                        HeapValue::Int8(n) => ready.push(Value::Int8(n)),
                        HeapValue::Int16(n) => ready.push(Value::Int16(n)),
                        HeapValue::Int32(n) => ready.push(Value::Int32(n)),
                        HeapValue::UInt16(n) => ready.push(Value::UInt16(n)),
                        HeapValue::UInt32(n) => ready.push(Value::UInt32(n)),
                        HeapValue::UInt64(n) => ready.push(Value::UInt64(n)),
                        HeapValue::Float32(n) => ready.push(Value::Float32(n)),
                        HeapValue::Float(x) => ready.push(Value::Float(x)),
                        HeapValue::Byte(b) => ready.push(Value::Byte(b)),
                        HeapValue::Bool(b) => ready.push(Value::Bool(b)),
                        HeapValue::Char(c) => ready.push(Value::Char(c)),
                        HeapValue::Unit => ready.push(Value::Unit),
                        HeapValue::Tag(tag) => ready.push(Value::ctor(tag.0, Vec::new())),
                        HeapValue::EmptyList => ready.push(Value::list(Vec::new())),
                        HeapValue::Resource(id) => ready.push(Value::Resource(id)),
                        HeapValue::EmptyMap => {
                            ready.push(Value::Map(Rc::new(Values { items: vec![] })))
                        }
                        HeapValue::EmptySet => {
                            ready.push(Value::Set(Rc::new(Values { items: vec![] })))
                        }
                        HeapValue::Obj(_) => {
                            match ctx.kind(value).ok_or_else(invalid_conversion)? {
                                ObjKind::Str => ready.push(Value::Str(Rc::from(
                                    ctx.str(value).ok_or_else(invalid_conversion)?,
                                ))),
                                ObjKind::Bytes => ready.push(Value::Bytes(Rc::from(
                                    ctx.bytes(value).ok_or_else(invalid_conversion)?,
                                ))),
                                ObjKind::Fields(FieldsKind::Ctor) => {
                                    let (_, tag) =
                                        ctx.fields_header(value).ok_or_else(invalid_conversion)?;
                                    let len =
                                        ctx.fields_len(value).ok_or_else(invalid_conversion)?;
                                    pending.push(FromHeap::Ctor {
                                        tag,
                                        len: usize::try_from(len)
                                            .map_err(|_| invalid_conversion())?,
                                    });
                                    for i in (0..len).rev() {
                                        pending.push(FromHeap::Visit(
                                            ctx.field(value, i).ok_or_else(invalid_conversion)?,
                                        ));
                                    }
                                }
                                ObjKind::Fields(_) if list::is_list(ctx, value) => {
                                    let items = list::to_vec(ctx, value)?;
                                    pending.push(FromHeap::List { len: items.len() });
                                    pending.extend(items.into_iter().rev().map(FromHeap::Visit));
                                }
                                ObjKind::Fields(FieldsKind::IoError) => {
                                    let (_, kind) =
                                        ctx.fields_header(value).ok_or_else(invalid_conversion)?;
                                    if ctx.fields_len(value) != Some(1) {
                                        return Err(invalid_conversion());
                                    }
                                    let reason =
                                        ctx.field(value, 0).ok_or_else(invalid_conversion)?;
                                    ready.push(Value::IoError {
                                        kind,
                                        reason: Rc::from(
                                            ctx.str(reason).ok_or_else(invalid_conversion)?,
                                        ),
                                    });
                                }
                                ObjKind::Decimal => ready.push(Value::Decimal(
                                    ctx.decimal(value).ok_or_else(invalid_conversion)?,
                                )),
                                ObjKind::Fields(FieldsKind::MapNode) => {
                                    let pairs = benitoite_vm::runtime::map::map_to_vec(ctx, value)?;
                                    let len = pairs
                                        .len()
                                        .checked_mul(2)
                                        .ok_or_else(invalid_conversion)?;
                                    pending.push(FromHeap::Map { len });
                                    for (k, v) in pairs.into_iter().rev() {
                                        pending.push(FromHeap::Visit(v));
                                        pending.push(FromHeap::Visit(k));
                                    }
                                }
                                ObjKind::Fields(FieldsKind::SetNode) => {
                                    let items = benitoite_vm::runtime::map::set_to_vec(ctx, value)?;
                                    pending.push(FromHeap::Set { len: items.len() });
                                    pending.extend(items.into_iter().rev().map(FromHeap::Visit));
                                }
                                ObjKind::Opaque
                                | ObjKind::Host
                                | ObjKind::Fields(FieldsKind::NetworkError) => {
                                    ready.push(opaque(ctx, value)?)
                                }
                                ObjKind::Cell
                                | ObjKind::Fields(
                                    FieldsKind::Func | FieldsKind::Dict | FieldsKind::ListNode,
                                ) => {
                                    return Err(invalid_conversion());
                                }
                            }
                        }
                    }
                }
                FromHeap::Map { len } | FromHeap::Set { len } => {
                    let start = ready
                        .len()
                        .checked_sub(len)
                        .ok_or_else(invalid_conversion)?;
                    let items = Rc::new(Values {
                        items: ready.split_off(start),
                    });
                    ready.push(match step {
                        FromHeap::Map { .. } => Value::Map(items),
                        FromHeap::Set { .. } => Value::Set(items),
                        FromHeap::Remember(_)
                        | FromHeap::Visit(_)
                        | FromHeap::Ctor { .. }
                        | FromHeap::List { .. } => {
                            return Err(invalid_conversion());
                        }
                    });
                }
                FromHeap::Ctor { tag, len } => {
                    let start = ready
                        .len()
                        .checked_sub(len)
                        .ok_or_else(invalid_conversion)?;
                    let items = ready.split_off(start);
                    ready.push(Value::ctor(tag, items));
                }
                FromHeap::List { len } => {
                    let start = ready
                        .len()
                        .checked_sub(len)
                        .ok_or_else(invalid_conversion)?;
                    let items = ready.split_off(start);
                    ready.push(Value::list(items));
                }
            }
        }
        if ready.len() != 1 {
            return Err(invalid_conversion());
        }
        ready.pop().ok_or_else(invalid_conversion)
    }
}

fn invalid_conversion() -> Stop {
    Stop::Internal("unsupported or malformed reference builtin value".into())
}

/// IR が保存した計画だけを読み、独自の値のまま検査する。
#[inline(never)]
pub(super) fn refine_check(
    plan: &benitoite_core::types::check_plan::RefineCheckPlan,
    args: &[Value],
) -> Result<Value, Stop> {
    refinement::check(plan, args)
}

// 参照側の観測はヒープの変換を経由しない。閉じた評価と計画の具体化だけを共有する
// （設計書 02-08「Reference interpreter」、01-12「Closed predicate evaluation and capture」）。
mod refinement {
    use super::Value;
    use benitoite_core::builtin_catalog::table::tags;
    use benitoite_core::types::check_plan::{CheckNode, KeyView, RefineCheckPlan};
    use benitoite_core::types::refine::{ConName, Sort, Term};
    use benitoite_core::types::scope::{Endpoint, HostTarget, Kind, Path, Port, Target};
    use benitoite_std::builtins::funcs::refinement::{check_result, validate_plan};
    use benitoite_vm::runtime::Stop;
    use benitoite_vm::runtime::refine_check::{Cursor, Scopes, evaluate_layer, keys_view};
    use std::rc::Rc;

    pub(super) fn check(plan: &RefineCheckPlan, args: &[Value]) -> Result<Value, Stop> {
        let (value, values) = args.split_first().ok_or_else(invalid)?;
        validate_plan(plan, values.len())?;
        let mut scopes = Scopes::default();
        let env = plan
            .env
            .iter()
            .zip(values)
            .map(|(slot, value)| {
                let term = convert(
                    value,
                    plan,
                    Cursor {
                        id: slot.shape,
                        scope: None,
                    },
                    &mut scopes,
                )?
                .ok_or_else(invalid)?;
                Ok((slot.var.clone(), term))
            })
            .collect::<Result<Vec<_>, Stop>>()?;
        let mut cursor = Cursor {
            id: plan.root,
            scope: None,
        };
        let mut layers = Vec::new();
        loop {
            let (resolved, node) = scopes.resolve(plan, cursor, false)?;
            let CheckNode::Refined { inner, layer } = node else {
                break;
            };
            if layers.len() >= plan.nodes.len() {
                return Err(invalid());
            }
            cursor = resolved.child(*inner);
            layers.push((cursor, layer));
        }
        let mut accepted = true;
        let mut assignment = env.clone();
        for (inner, layer) in layers.into_iter().rev() {
            let term = if layer.sort.is_some() {
                convert(value, plan, inner, &mut scopes)?
            } else {
                None
            };
            if !evaluate_layer(layer, &mut assignment, term)? {
                accepted = false;
                break;
            }
        }
        check_result(
            &mut (),
            value.clone(),
            &plan.expected,
            accepted,
            |_, s| Ok(Value::Str(Rc::from(s))),
            |_, tag, value| Ok(Value::ctor(tag, vec![value])),
        )
    }

    enum Composite {
        List,
        Map,
        Set,
        Data(ConName),
    }
    enum Work<'a> {
        Visit(&'a Value, Cursor),
        Count(usize),
        Finish(Composite, usize),
    }
    fn convert(
        value: &Value,
        plan: &RefineCheckPlan,
        cursor: Cursor,
        scopes: &mut Scopes,
    ) -> Result<Option<Term>, Stop> {
        let mut pending = vec![Work::Visit(value, cursor)];
        let mut ready = Vec::new();
        while let Some(work) = pending.pop() {
            match work {
                Work::Count(n) => ready.push(Some(Term::Integer(
                    i128::try_from(n).map_err(|_| invalid())?,
                ))),
                Work::Finish(kind, count) => {
                    let start = ready.len().checked_sub(count).ok_or_else(invalid)?;
                    let fields = ready.split_off(start);
                    let term = match kind {
                        Composite::List => Term::ListValue(fields),
                        Composite::Set => Term::SetValue(fields),
                        Composite::Data(constructor) => Term::DataValue {
                            constructor,
                            fields,
                        },
                        Composite::Map => {
                            let mut keys = Vec::new();
                            let mut values = Vec::new();
                            let mut fields = fields.into_iter();
                            while let Some(key) = fields.next() {
                                keys.push(key);
                                values.push(fields.next().ok_or_else(invalid)?);
                            }
                            Term::MapValue { keys, values }
                        }
                    };
                    ready.push(Some(term));
                }
                Work::Visit(value, cursor) => {
                    let (cursor, node) = scopes.resolve(plan, cursor, true)?;
                    match node {
                        CheckNode::Opaque | CheckNode::Unobserved => ready.push(None),
                        CheckNode::Scalar(sort) => ready.push(Some(scalar(value, sort)?)),
                        CheckNode::Target(kind) => {
                            ready.push(Some(Term::TargetValue(target(value, *kind)?)))
                        }
                        CheckNode::List(element) => {
                            let Value::List(values) = value else {
                                return Err(invalid());
                            };
                            pending.push(Work::Finish(Composite::List, values.items.len()));
                            pending.extend(
                                values
                                    .items
                                    .iter()
                                    .rev()
                                    .map(|v| Work::Visit(v, cursor.child(*element))),
                            );
                        }
                        CheckNode::Set { element, keys } => {
                            let Value::Set(values) = value else {
                                return Err(invalid());
                            };
                            let counted = keys_view(plan, cursor.child(*element), *keys, scopes)?
                                == KeyView::Counted;
                            pending.push(Work::Finish(Composite::Set, values.items.len()));
                            pending.extend(values.items.iter().enumerate().rev().map(|(i, v)| {
                                if counted {
                                    Work::Count(i)
                                } else {
                                    Work::Visit(v, cursor.child(*element))
                                }
                            }));
                        }
                        CheckNode::Map {
                            key,
                            value: item,
                            keys,
                        } => {
                            let Value::Map(values) = value else {
                                return Err(invalid());
                            };
                            let (pairs, remainder) = values.items.as_chunks::<2>();
                            if !remainder.is_empty() {
                                return Err(invalid());
                            }
                            let counted = keys_view(plan, cursor.child(*key), *keys, scopes)?
                                == KeyView::Counted;
                            pending.push(Work::Finish(Composite::Map, values.items.len()));
                            for (i, [key_value, item_value]) in pairs.iter().enumerate().rev() {
                                pending.push(Work::Visit(item_value, cursor.child(*item)));
                                pending.push(if counted {
                                    Work::Count(i)
                                } else {
                                    Work::Visit(key_value, cursor.child(*key))
                                });
                            }
                        }
                        CheckNode::Data { decl, args } => {
                            let declaration = plan
                                .decls
                                .get(usize::try_from(decl.0).map_err(|_| invalid())?)
                                .ok_or_else(invalid)?;
                            let Value::Ctor { tag, args: values } = value else {
                                return Err(invalid());
                            };
                            let ctor = declaration
                                .ctors
                                .iter()
                                .find(|ctor| ctor.tag == *tag)
                                .ok_or_else(invalid)?;
                            if values.items.len() != ctor.fields.len() {
                                return Err(invalid());
                            }
                            let scope = Some(scopes.enter(args, cursor));
                            pending.push(Work::Finish(
                                Composite::Data(ctor.name.clone()),
                                values.items.len(),
                            ));
                            pending.extend(
                                values
                                    .items
                                    .iter()
                                    .zip(&ctor.fields)
                                    .rev()
                                    .map(|(v, id)| Work::Visit(v, Cursor { id: *id, scope })),
                            );
                        }
                        CheckNode::Refined { .. } | CheckNode::Param(_) => return Err(invalid()),
                    }
                }
            }
        }
        if ready.len() != 1 {
            return Err(invalid());
        }
        ready.pop().ok_or_else(invalid)
    }

    fn scalar(value: &Value, sort: &Sort) -> Result<Term, Stop> {
        Ok(match (sort, value) {
            (Sort::Integer, Value::Int(n)) => Term::Integer(i128::from(*n)),
            (Sort::Integer, Value::Int8(n)) => Term::Integer(i128::from(*n)),
            (Sort::Integer, Value::Int16(n)) => Term::Integer(i128::from(*n)),
            (Sort::Integer, Value::Int32(n)) => Term::Integer(i128::from(*n)),
            (Sort::Integer, Value::Byte(n)) => Term::Integer(i128::from(*n)),
            (Sort::Integer, Value::UInt16(n)) => Term::Integer(i128::from(*n)),
            (Sort::Integer, Value::UInt32(n)) => Term::Integer(i128::from(*n)),
            (Sort::Integer, Value::UInt64(n)) => Term::Integer(i128::from(*n)),
            (Sort::Character, Value::Char(c)) => Term::Character(*c),
            (Sort::Float64, Value::Float(n)) => Term::Float64(n.to_bits()),
            (Sort::Float32, Value::Float32(n)) => Term::Float32(n.to_bits()),
            (Sort::Boolean, Value::Bool(b)) => Term::Boolean(*b),
            (Sort::Unit, Value::Unit) => Term::Unit,
            (Sort::Decimal, Value::Decimal(d)) => Term::Decimal {
                coefficient: d.mantissa(),
                scale: u32::from(d.scale()),
            },
            (Sort::String, Value::Str(s)) => Term::String(s.to_string().into()),
            (Sort::Bytes, Value::Bytes(b)) => Term::BytesValue(b.to_vec().into()),
            _ => return Err(invalid()),
        })
    }

    fn record(value: &Value, count: usize) -> Result<&[Value], Stop> {
        let Value::Ctor {
            tag: tags::RECORD,
            args,
        } = value
        else {
            return Err(invalid());
        };
        if args.items.len() != count {
            return Err(invalid());
        }
        Ok(&args.items)
    }
    fn target(value: &Value, kind: Kind) -> Result<Target, Stop> {
        match kind {
            Kind::Path => {
                let [Value::Str(path)] = record(value, 1)? else {
                    return Err(invalid());
                };
                Ok(Target::Path(Path::parse(path).map_err(|_| invalid())?))
            }
            Kind::Endpoint => {
                let [request, Value::Str(host), Value::Int(port)] = record(value, 3)? else {
                    return Err(invalid());
                };
                record(request, 5)?;
                Ok(Target::Endpoint(Endpoint {
                    host: HostTarget::parse(host).map_err(|_| invalid())?,
                    port: Port::from_int(*port).ok_or_else(invalid)?,
                }))
            }
            Kind::Host => Err(invalid()),
        }
    }
    #[cold]
    #[inline(never)]
    fn invalid() -> Stop {
        Stop::Internal("refinement plan and reference value disagree".into())
    }
}

#[cfg(test)]
mod tests {
    // テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]
    use std::ffi::OsString;
    use std::path::{Path, PathBuf};

    use super::super::value::{Closure, FunctionCode, values_equal};
    use super::*;
    use benitoite_core::base::limits::MAX_STRING_BYTES;
    use benitoite_core::builtin_catalog::table::tags;
    use benitoite_std::builtins::funcs::samples;
    use benitoite_vm::runtime::heap::{HostData, NoGcCtx, OpaqueData, ResourceId, Trace, Tracer};
    use benitoite_vm::runtime::{ResourceError, ResourceKind, RuntimeError, SizeUnit, Stream};
    use benitoite_vm::vm::InstrRef;
    use benitoite_vm::vm::builtin_call::complete_worker;
    use benitoite_vm::vm::builtin_iface::{
        CallCtx, IoReply, OsResource, Spawn, SpawnMode, StateReply, StateWait, TaskPoll, builtin,
    };

    fn to_heap<'e>(
        ctx: &mut NoGcCtx<'e>,
        v: &Value,
        function: &'static str,
    ) -> Result<HeapValue<'e>, Stop> {
        ToHeapSession::default().convert(ctx, v, function, &RootStack::new(), &mut Vec::new(), 0)
    }
    fn from_heap<'e>(ctx: &ValueCtx<'e>, v: HeapValue<'e>) -> Result<Value, Stop> {
        let mut ctx = ctx;
        FromHeapSession::default().convert(&mut ctx, v, &mut |_, _| Err(invalid_conversion()))
    }

    builtin! {
        /// 引数全体で同じ実在対象を一度だけ変換する契約を観察する。
        name = "Test.sameObject",
        pure fn same_object(ctx, a: HeapValue<'e>, b: HeapValue<'e>) -> bool {
            Ok(ctx.object_id(a).is_some() && ctx.object_id(a) == ctx.object_id(b))
        }
    }
    builtin! {
        /// 戻り値で同じ実在対象を一度だけ戻す契約を観察する。
        name = "Test.sharedResult",
        pure fn shared_result(ctx, v: HeapValue<'e>) -> HeapValue<'e> {
            ctx.alloc_fields(FieldsKind::Ctor, 17, &[v, v])
        }
    }

    fn shared_inputs() -> Vec<Value> {
        vec![
            Value::Str(Rc::from("shared あ")),
            Value::Bytes(Rc::from([0, 255].as_slice())),
            Value::ctor(4, vec![Value::Int(7)]),
            Value::list(vec![Value::Int(7)]),
            Value::Map(Rc::new(Values {
                items: vec![Value::Int(1), Value::Int(7)],
            })),
            Value::Set(Rc::new(Values {
                items: vec![Value::Int(7)],
            })),
        ]
    }

    // 作成時の関門: 変換境界で引数間の共有と戻り値内の共有を別々に守る。
    // 内容だけの往復では再展開を検出できず、公開の範囲や注入の口は増やさない。
    #[test]
    fn shared_arguments_reuse_heap_objects() {
        let mut bridge = stress_bridge();
        let mut io = TestIo {
            path_env: benitoite_core::types::scope::expr::PathEnv::new(
                benitoite_core::types::scope::Path::parse("/scripts").unwrap(),
                benitoite_core::types::scope::Path::parse("/work").unwrap(),
                Some(benitoite_core::types::scope::Path::parse("/home").unwrap()),
                None,
                None,
                None,
            )
            .unwrap(),
            directory: PathBuf::from("."),
        };
        for value in shared_inputs() {
            for _ in 0..3 {
                assert!(
                    matches!(
                        done(bridge.call_decl(
                            &same_object::DECL,
                            &[value.clone(), value.clone()],
                            &mut io,
                            None
                        )),
                        Value::Bool(true)
                    ),
                    "{value:?}"
                );
                assert!(bridge.heap.object_ids().is_empty());
            }
        }
    }

    #[test]
    fn shared_results_reuse_reference_objects() {
        let mut bridge = stress_bridge();
        let mut io = TestIo {
            path_env: benitoite_core::types::scope::expr::PathEnv::new(
                benitoite_core::types::scope::Path::parse("/scripts").unwrap(),
                benitoite_core::types::scope::Path::parse("/work").unwrap(),
                Some(benitoite_core::types::scope::Path::parse("/home").unwrap()),
                None,
                None,
                None,
            )
            .unwrap(),
            directory: PathBuf::from("."),
        };
        for value in shared_inputs() {
            let Value::Ctor { args, .. } =
                done(bridge.call_decl(&shared_result::DECL, &[value], &mut io, None))
            else {
                panic!("pair")
            };
            let shared = match (&args.items[0], &args.items[1]) {
                (Value::Str(a), Value::Str(b)) => Rc::ptr_eq(a, b),
                (Value::Bytes(a), Value::Bytes(b)) => Rc::ptr_eq(a, b),
                (Value::Ctor { args: a, .. }, Value::Ctor { args: b, .. })
                | (Value::List(a), Value::List(b))
                | (Value::Map(a), Value::Map(b))
                | (Value::Set(a), Value::Set(b)) => Rc::ptr_eq(a, b),
                _ => false,
            };
            assert!(shared, "{:?}", args.items);
            assert!(bridge.heap.object_ids().is_empty());
        }
    }

    // 作成時の関門: 内容の等値を全展開せず、共有した深い子と葉を観察する。
    // 平坦な共有だけでは子の処理中に表を使い損ねる退行を検出できない。
    #[test]
    fn shared_deep_values_keep_children_and_small_observations() {
        let depth = if cfg!(feature = "gc-stress") { 6 } else { 12 };
        let mut value = Value::ctor(0, vec![Value::Int(7)]);
        for _ in 0..depth {
            value = Value::ctor(1, vec![value.clone(), value]);
        }
        let mut bridge = stress_bridge();
        let mut io = TestIo {
            path_env: benitoite_core::types::scope::expr::PathEnv::new(
                benitoite_core::types::scope::Path::parse("/scripts").unwrap(),
                benitoite_core::types::scope::Path::parse("/work").unwrap(),
                Some(benitoite_core::types::scope::Path::parse("/home").unwrap()),
                None,
                None,
                None,
            )
            .unwrap(),
            directory: PathBuf::from("."),
        };
        let mut value = done(bridge.call_decl(&shared_result::DECL, &[value], &mut io, None));
        for level in 0..=depth {
            let Value::Ctor { tag, args } = &value else {
                panic!("constructor")
            };
            assert_eq!(*tag, if level == 0 { 17 } else { 1 });
            let (Value::Ctor { args: a, .. }, Value::Ctor { args: b, .. }) =
                (&args.items[0], &args.items[1])
            else {
                panic!("shared children")
            };
            assert!(Rc::ptr_eq(a, b));
            value = args.items[0].clone();
        }
        let Value::Ctor { tag, args } = value else {
            panic!("leaf")
        };
        assert_eq!(tag, 0);
        assert!(matches!(args.items.as_slice(), [Value::Int(7)]));
        assert!(bridge.heap.object_ids().is_empty());
    }

    #[test]
    fn shared_storage_keeps_value_kinds_and_constructor_tags_distinct() {
        let items = Rc::new(Values {
            items: vec![Value::Int(1), Value::Int(7)],
        });
        let input = Value::list(vec![
            Value::Ctor {
                tag: 42,
                args: Rc::clone(&items),
            },
            Value::Ctor {
                tag: 43,
                args: Rc::clone(&items),
            },
            Value::List(Rc::clone(&items)),
            Value::Map(Rc::clone(&items)),
            Value::Set(items),
        ]);
        let mut bridge = stress_bridge();
        let mut io = TestIo {
            path_env: benitoite_core::types::scope::expr::PathEnv::new(
                benitoite_core::types::scope::Path::parse("/scripts").unwrap(),
                benitoite_core::types::scope::Path::parse("/work").unwrap(),
                Some(benitoite_core::types::scope::Path::parse("/home").unwrap()),
                None,
                None,
                None,
            )
            .unwrap(),
            directory: PathBuf::from("."),
        };
        let Value::Ctor { args, .. } = done(bridge.call_decl(
            &shared_result::DECL,
            std::slice::from_ref(&input),
            &mut io,
            None,
        )) else {
            panic!("pair")
        };
        assert!(values_equal(&args.items[0], &input).unwrap());
        assert!(bridge.heap.object_ids().is_empty());
    }

    builtin! {
        /// 世代付きの参照を不透明な根の内側に保持する。
        name = "Test.wrapReference",
        pure fn wrap_reference(ctx, v: HeapValue<'e>) -> HeapValue<'e> {
            ctx.alloc_fields(FieldsKind::NetworkError, 0, &[v])
        }
    }
    builtin! {
        /// 保存した前の呼び出しの参照を次の区間へ返す。
        name = "Test.unwrapReference",
        pure fn unwrap_reference(ctx, v: HeapValue<'e>) -> HeapValue<'e> {
            ctx.field(v, 0).ok_or_else(invalid_conversion)
        }
    }
    // 作成時の関門: 変換表を呼び出し間で使い回し、古いRefValueを復活させる退行を拒む。
    #[test]
    fn reference_generations_are_rejected_after_an_epoch() {
        let mut bridge = stress_bridge();
        let mut io = TestIo {
            path_env: benitoite_core::types::scope::expr::PathEnv::new(
                benitoite_core::types::scope::Path::parse("/scripts").unwrap(),
                benitoite_core::types::scope::Path::parse("/work").unwrap(),
                Some(benitoite_core::types::scope::Path::parse("/home").unwrap()),
                None,
                None,
                None,
            )
            .unwrap(),
            directory: PathBuf::from("."),
        };
        let wrapped =
            done(bridge.call_decl(&wrap_reference::DECL, &[Value::Location(7)], &mut io, None));
        assert!(matches!(wrapped, Value::Opaque(_)));
        assert!(matches!(
            bridge.call_decl(&unwrap_reference::DECL, &[wrapped], &mut io, None),
            BuiltinOutcome::Stopped(Stop::Internal(_))
        ));
    }

    // 作成時の関門: 変換でタグ・順序・文字・エラーの内容を失わないことと、非再帰を守る。
    // ヒープだけのテストは独自の値との変換を通らない。変換の境目で往復し、
    // 等値規則のテストとは別に、ヒープ側の種類も確かめる。差し込み口は加えない。
    fn round_trip(heap: &mut Heap, input: &Value) -> Value {
        let output = heap.epoch(|ctx| {
            {
                let held = to_heap(ctx, input, "test").unwrap();
                from_heap(ctx, held)
            }
            .unwrap()
        });
        heap.collect(&RootStack::new());
        assert!(heap.take_fault().is_none());
        assert!(heap.object_ids().is_empty());
        output
    }

    #[test]
    fn round_trips_preserve_values_and_heap_kinds() {
        let mut heap = Heap::new(HeapConfig::default());
        for input in [
            Value::Resource(ResourceId(0)),
            Value::Map(Rc::new(Values { items: vec![] })),
            Value::Set(Rc::new(Values { items: vec![] })),
            Value::Int(i64::MIN),
            Value::Int(i64::MAX),
            Value::Float(-0.0),
            Value::Float(f64::INFINITY),
            Value::Byte(255),
            Value::ctor(
                42,
                vec![
                    Value::UInt64(u64::MAX),
                    Value::list(vec![Value::Float32(0.1)]),
                ],
            ),
            Value::Bool(true),
            Value::Char('あ'),
            Value::Unit,
            Value::Str(Rc::from("")),
            Value::Str(Rc::from("éあ\0")),
            Value::Bytes(Rc::from([])),
            Value::Bytes(Rc::from([0, 255].as_slice())),
            Value::list(vec![]),
            Value::list(vec![Value::Unit]),
            Value::list(vec![Value::Int(1), Value::Int(2), Value::Int(3)]),
            Value::ctor(37, vec![]),
            Value::ctor(38, vec![Value::Int(17)]),
            Value::ctor(
                39,
                vec![
                    Value::ctor(40, vec![Value::Char('あ')]),
                    Value::list(vec![Value::ctor(41, vec![])]),
                ],
            ),
        ] {
            let output = round_trip(&mut heap, &input);
            assert!(
                if matches!(input, Value::Resource(_)) {
                    matches!(output, Value::Resource(ResourceId(0)))
                } else {
                    values_equal(&input, &output).unwrap()
                },
                "{input:?}, {output:?}"
            );
        }
        heap.epoch(|ctx| {
            assert!(matches!(
                to_heap(ctx, &Value::ctor(37, vec![]), "test").unwrap(),
                HeapValue::Tag(CtorTag(37))
            ));
            let value = to_heap(ctx, &Value::ctor(38, vec![Value::Int(17)]), "test").unwrap();
            assert_eq!(ctx.fields_header(value), Some((FieldsKind::Ctor, 38)));
            assert_eq!(ctx.field(value, 0).unwrap().as_int(), Some(17));
            assert!(matches!(
                to_heap(ctx, &Value::list(vec![]), "test").unwrap(),
                HeapValue::EmptyList
            ));
            // 片方向ずつ独立した値と照合し、両側で同じ幅を取り違える往復も検出する。
            macro_rules! scalar {
                ($variant:ident, $reader:ident, $values:expr) => {
                    for n in $values {
                        let value = to_heap(ctx, &Value::$variant(n), "test").unwrap();
                        assert_eq!(value.$reader(), Some(n));
                        assert!(matches!(from_heap(ctx, HeapValue::$variant(n)).unwrap(),
                            Value::$variant(actual) if actual == n));
                    }
                };
            }
            scalar!(Int8, as_int8, [i8::MIN, i8::MAX]);
            scalar!(Int16, as_int16, [i16::MIN, i16::MAX]);
            scalar!(Int32, as_int32, [i32::MIN, i32::MAX]);
            scalar!(UInt16, as_uint16, [0, u16::MAX]);
            scalar!(UInt32, as_uint32, [0, u32::MAX]);
            scalar!(UInt64, as_uint64, [0, 1_u64 << 63, u64::MAX]);
            for n in [
                0.1_f32,
                0.0,
                -0.0,
                f32::from_bits(1),
                f32::MAX,
                f32::INFINITY,
                f32::NEG_INFINITY,
                f32::from_bits(0x7fc0_1234),
            ] {
                let value = to_heap(ctx, &Value::Float32(n), "test").unwrap();
                assert_eq!(value.as_float32().unwrap().to_bits(), n.to_bits());
                assert!(matches!(from_heap(ctx, HeapValue::Float32(n)).unwrap(),
                    Value::Float32(actual) if actual.to_bits() == n.to_bits()));
            }
            let nan = to_heap(ctx, &Value::Float(f64::NAN), "test").unwrap();
            assert!(matches!(from_heap(ctx, nan).unwrap(), Value::Float(x) if x.is_nan()));
        });
        // IOError は非等値の型なので、種類と理由の保存を別に確かめる（設計書 01-06「Equality types」）。
        for kind in 0..=8 {
            let input = Value::IoError {
                kind,
                reason: Rc::from("理由\0"),
            };
            let Value::IoError {
                kind: actual,
                reason,
            } = round_trip(&mut heap, &input)
            else {
                panic!("IOError")
            };
            assert_eq!(actual, kind);
            assert_eq!(&*reason, "理由\0");
        }
    }

    #[test]
    #[ignore = "long: 大きさで確かめるテスト。全体の検査（scripts/check.sh --full）で走らせる"]
    fn million_element_lists_and_million_deep_constructors_round_trip_and_drop() {
        let mut heap = Heap::new(HeapConfig::default());
        let list_len = if cfg!(feature = "gc-stress") {
            64
        } else {
            1_000_000
        };
        let depth = if cfg!(feature = "gc-stress") {
            16
        } else {
            1_000_000
        };
        let input = Value::list((0..list_len).map(Value::Int).collect());
        let output = round_trip(&mut heap, &input);
        assert!(values_equal(&input, &output).unwrap());
        drop(input);
        drop(output);
        let mut input = Value::Int(17);
        for _ in 0..depth {
            input = Value::ctor(3, vec![input]);
        }
        let output = round_trip(&mut heap, &input);
        assert!(values_equal(&input, &output).unwrap());
        let shared = input.clone();
        drop(Value::ctor(4, vec![input.clone(), input]));
        assert!(values_equal(&shared, &output).unwrap());
        drop(shared);
        drop(output);
    }

    #[derive(Debug)]
    struct Opaque;
    impl OpaqueData for Opaque {}
    #[derive(Debug)]
    struct Host;
    impl Trace for Host {
        fn trace(&self, _t: &mut Tracer<'_>) {}
    }
    impl HostData for Host {}

    #[test]
    fn unsupported_and_malformed_values_are_internal_errors() {
        let mut bridge = stress_bridge();
        let mut io = TestIo {
            path_env: benitoite_core::types::scope::expr::PathEnv::new(
                benitoite_core::types::scope::Path::parse("/scripts").unwrap(),
                benitoite_core::types::scope::Path::parse("/work").unwrap(),
                Some(benitoite_core::types::scope::Path::parse("/home").unwrap()),
                None,
                None,
                None,
            )
            .unwrap(),
            directory: PathBuf::from("."),
        };
        let func = Value::Func(Rc::new(Closure {
            code: FunctionCode::TopFn(benitoite_core::base::BindingId(0)),
            ranges: Rc::default(),
            captures: vec![],
            impl_dicts: Rc::new(Values { items: vec![] }),
        }));
        assert!(matches!(
            bridge.call_decl(&samples::integer_absolute::DECL, &[func], &mut io, None),
            BuiltinOutcome::Stopped(Stop::Internal(_))
        ));
        assert!(bridge.heap.object_ids().is_empty());
        bridge.heap.epoch(|ctx| {
            for value in [
                ctx.alloc_cell(HeapValue::Unit),
                ctx.alloc_host(Host),
                ctx.alloc_opaque(Opaque),
                ctx.alloc_fields(FieldsKind::Func, 0, &[]).unwrap(),
                ctx.alloc_fields(FieldsKind::Dict, 0, &[]).unwrap(),
                ctx.alloc_fields(FieldsKind::IoError, 0, &[]).unwrap(),
                ctx.alloc_fields(FieldsKind::IoError, 0, &[HeapValue::Int(1)])
                    .unwrap(),
            ] {
                assert!(matches!(from_heap(ctx, value), Err(Stop::Internal(_))));
            }
        });
    }

    struct TestIo {
        path_env: benitoite_core::types::scope::expr::PathEnv,
        directory: PathBuf,
    }
    impl IoServices for TestIo {
        fn write_output(&mut self, _stream: Stream, _text: &str) -> Result<Option<IoWait>, Stop> {
            panic!("unexpected output")
        }
        fn path_env(&self) -> &benitoite_core::types::scope::expr::PathEnv {
            &self.path_env
        }
        fn arguments(&self) -> &[String] {
            &[]
        }
        fn script_directory(&self) -> &Path {
            &self.directory
        }
        fn working_directory(&self) -> &Path {
            &self.directory
        }
        fn environment_variable(&self, _name: &str) -> Option<OsString> {
            None
        }
        fn now_millis(&self) -> i64 {
            0
        }
        fn local_offset_minutes(&self) -> i32 {
            0
        }
        fn monotonic_millis(&self) -> i64 {
            0
        }
        fn random_u64(&mut self) -> u64 {
            panic!("unexpected randomness")
        }
        fn register_resource(
            &mut self,
            _kind: ResourceKind,
            _handle: Box<dyn OsResource>,
            _opened_at: Option<InstrRef>,
        ) -> ResourceId {
            panic!("unexpected resource")
        }
    }

    // 作成時の関門: 呼び出しの境目で、包みへの引数・応答の変換・停止の伝達・回収を守る。
    // ヒープの値だけを使うテストでは変換の退行を捕まえない。本体の直接の結果と仕様の期待値を
    // 両方確かめる。見本は本番の表にないので `call_decl` で呼ぶ。
    fn done(outcome: BuiltinOutcome) -> Value {
        match outcome {
            BuiltinOutcome::Done(value) => value,
            other @ (BuiltinOutcome::Stopped(_)
            | BuiltinOutcome::Exited(_)
            | BuiltinOutcome::Unsupported(_)) => panic!("expected value: {other:?}"),
        }
    }

    // 呼び出しごとの回収を前提に、対象の残りと根の保持を確かめるので、回収を強制する
    // ヒープを使う。既定のヒープは予算に従い、回収を飛ばす。
    fn stress_bridge() -> BuiltinBridge {
        let mut bridge = BuiltinBridge::new();
        bridge.heap = Heap::new(HeapConfig {
            stress: true,
            ..HeapConfig::default()
        });
        bridge
    }

    // 作成時の関門: 呼び出しの境目で、予算に達するまで回収を飛ばし、達したら回収する契約を守る。
    // 常に回収する退行と回収しなくなる退行は、回収を強制する既存のテストや出力の比較では
    // 捕まえない。ヒープの公開の記録で確かめ、本番の差し込み口は加えない。
    #[test]
    fn builtin_calls_collect_only_when_the_budget_is_reached() {
        if cfg!(feature = "gc-stress") {
            return;
        }
        let mut bridge = BuiltinBridge::new();
        bridge.heap = Heap::new(HeapConfig {
            trigger_min_bytes: 8192,
            ..HeapConfig::default()
        });
        let mut io = TestIo {
            path_env: benitoite_core::types::scope::expr::PathEnv::new(
                benitoite_core::types::scope::Path::parse("/scripts").unwrap(),
                benitoite_core::types::scope::Path::parse("/work").unwrap(),
                Some(benitoite_core::types::scope::Path::parse("/home").unwrap()),
                None,
                None,
                None,
            )
            .unwrap(),
            directory: PathBuf::from("."),
        };
        let args = [Value::Str(Rc::from("ab")), Value::Int(128)];
        let expected = Value::Str(Rc::from("ab".repeat(128)));
        let mut collections = 0;
        for call in 0..128 {
            let actual =
                done(bridge.call_decl(&samples::string_repeat::DECL, &args, &mut io, None));
            assert!(values_equal(&actual, &expected).unwrap());
            let after = bridge.heap.stats().collections;
            if call == 0 {
                assert_eq!(after, 0);
                assert!(!bridge.heap.object_ids().is_empty());
            }
            if after > collections {
                assert!(bridge.heap.object_ids().is_empty());
            }
            collections = after;
        }
        assert!(collections > 0);
        assert!(bridge.heap.object_ids().len() < 128);
    }

    #[test]
    fn samples_match_direct_bodies_and_preserve_stops() {
        let mut bridge = stress_bridge();
        let mut io = TestIo {
            path_env: benitoite_core::types::scope::expr::PathEnv::new(
                benitoite_core::types::scope::Path::parse("/scripts").unwrap(),
                benitoite_core::types::scope::Path::parse("/work").unwrap(),
                Some(benitoite_core::types::scope::Path::parse("/home").unwrap()),
                None,
                None,
                None,
            )
            .unwrap(),
            directory: PathBuf::from("."),
        };
        let mut direct_heap = Heap::new(HeapConfig::default());
        for n in [-17, 0, i64::MAX, i64::MIN] {
            let direct = direct_heap.epoch(|ctx| {
                samples::integer_absolute(CallCtx::new(ctx, None, None, None).pure_ctx(), n)
            });
            let actual = bridge.call_decl(
                &samples::integer_absolute::DECL,
                &[Value::Int(n)],
                &mut io,
                None,
            );
            match direct {
                Ok(expected) => assert!(matches!(done(actual), Value::Int(n) if n == expected)),
                Err(stop) => {
                    assert_eq!(stop, Stop::Runtime(RuntimeError::IntegerOverflow));
                    assert!(matches!(actual, BuiltinOutcome::Stopped(actual) if actual == stop));
                }
            }
        }
        for (s, n, expected) in [
            ("あ", 2, "ああ"),
            ("ab", 3, "ababab"),
            ("ab", -1, ""),
            ("", i64::MAX, ""),
        ] {
            let direct = direct_heap.epoch(|ctx| {
                let result =
                    samples::string_repeat(CallCtx::new(ctx, None, None, None).pure_ctx(), s, n)
                        .unwrap();
                ctx.str(result).unwrap().to_owned()
            });
            let actual = done(bridge.call_decl(
                &samples::string_repeat::DECL,
                &[Value::Str(Rc::from(s)), Value::Int(n)],
                &mut io,
                None,
            ));
            assert_eq!(direct, expected);
            assert!(values_equal(&actual, &Value::Str(Rc::from(expected))).unwrap());
        }
        for (s, n, size) in [
            (
                "ab",
                i64::try_from(MAX_STRING_BYTES / 2 + 1).unwrap(),
                MAX_STRING_BYTES + 2,
            ),
            ("abc", i64::MAX, u64::MAX),
        ] {
            let direct = direct_heap.epoch(|ctx| {
                samples::string_repeat(CallCtx::new(ctx, None, None, None).pure_ctx(), s, n)
                    .unwrap_err()
            });
            assert_eq!(
                direct,
                Stop::Resource(ResourceError::ValueTooLarge {
                    function: "Sample.repeat",
                    size,
                    unit: SizeUnit::Bytes,
                    limit: MAX_STRING_BYTES
                })
            );
            assert!(
                matches!(bridge.call_decl(&samples::string_repeat::DECL, &[Value::Str(Rc::from(s)), Value::Int(n)], &mut io, None), BuiltinOutcome::Stopped(stop) if stop == direct)
            );
        }
        // 本番の番号の経路も本物の表につなぎ、別名の呼び出しで代用しない。
        let id = benitoite_core::builtin_catalog::lookup_builtin("Integer.absolute").unwrap();
        assert!(matches!(
            done(bridge.call(id, &[Value::Int(-17)], &mut io, None)),
            Value::Int(17)
        ));
        assert!(matches!(
            bridge.call(BuiltinId(u16::MAX), &[], &mut io, None),
            BuiltinOutcome::Stopped(Stop::Internal(_))
        ));
        assert!(bridge.heap.object_ids().is_empty());
    }

    struct TempDirectory(PathBuf);
    impl TempDirectory {
        fn new() -> Self {
            let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
            std::fs::create_dir_all(&base).unwrap();
            for attempt in 0..1000 {
                let path = base.join(format!("r10-read-{}-{attempt}", std::process::id()));
                match std::fs::create_dir(&path) {
                    Ok(()) => return Self(path),
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                    Err(error) => panic!("cannot create directory: {error}"),
                }
            }
            panic!("no unused directory")
        }
    }
    impl Drop for TempDirectory {
        fn drop(&mut self) {
            // 巻き戻しの途中で二度目の panic を起こさない。
            let _removed = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn read_text_worker_finishes_synchronously_and_preserves_io_errors() {
        let directory = TempDirectory::new();
        std::fs::write(directory.0.join("valid"), "hello あ\n").unwrap();
        std::fs::write(directory.0.join("invalid"), [0xff]).unwrap();
        let mut io = TestIo {
            path_env: benitoite_core::types::scope::expr::PathEnv::new(
                benitoite_core::types::scope::Path::parse("/scripts").unwrap(),
                benitoite_core::types::scope::Path::parse("/work").unwrap(),
                Some(benitoite_core::types::scope::Path::parse("/home").unwrap()),
                None,
                None,
                None,
            )
            .unwrap(),
            directory: directory.0.clone(),
        };
        let mut bridge = stress_bridge();
        let mut direct_heap = Heap::new(HeapConfig::default());
        for (path, error) in [
            ("valid", None),
            ("missing", Some(tags::IO_ERROR_KIND_NOT_FOUND)),
            ("invalid", Some(tags::IO_ERROR_KIND_INVALID_UTF8)),
        ] {
            let direct = direct_heap.epoch(|ctx| {
                let mut call = CallCtx::new(ctx, Some(&mut io), None, None);
                let IoReply::Wait(IoWait::Worker(wait)) =
                    samples::file_read_text(call.io_ctx().unwrap(), path).unwrap()
                else {
                    panic!("worker")
                };
                let result = complete_worker(wait, ctx, &mut io, None, &[]).unwrap();
                from_heap(ctx, result).unwrap()
            });
            let actual = done(bridge.call_decl(
                &samples::file_read_text::DECL,
                &[Value::Str(Rc::from(path))],
                &mut io,
                None,
            ));
            let Value::Ctor { tag, args } = &actual else {
                panic!("Result")
            };
            assert_eq!(args.items.len(), 1);
            if let Some(expected_kind) = error {
                assert_eq!(*tag, tags::RESULT_ERROR);
                let Value::IoError { kind, reason } = &args.items[0] else {
                    panic!("IOError")
                };
                assert_eq!(*kind, expected_kind);
                assert!(!reason.is_empty());
                let Value::Ctor {
                    tag: direct_tag,
                    args: direct_args,
                } = direct
                else {
                    panic!("direct Result")
                };
                let Value::IoError {
                    kind: direct_kind,
                    reason: direct_reason,
                } = &direct_args.items[0]
                else {
                    panic!("direct IOError")
                };
                assert_eq!(*tag, direct_tag);
                assert_eq!(kind, direct_kind);
                assert_eq!(reason, direct_reason);
            } else {
                assert_eq!(*tag, tags::RESULT_OK);
                assert!(
                    values_equal(
                        &actual,
                        &Value::ctor(tags::RESULT_OK, vec![Value::Str(Rc::from("hello あ\n"))])
                    )
                    .unwrap()
                );
                assert!(values_equal(&actual, &direct).unwrap());
            }
            assert!(bridge.heap.object_ids().is_empty());
        }
    }

    builtin! {
        /// 終了の応答を変換の境目で確かめる。
        name = "Test.exit",
        io fn exit(ctx) -> IoReply<'e> {
            let _ = ctx;
            Ok(IoReply::Exit(benitoite_vm::vm::builtin_iface::ExitStatus(37)))
        }
    }
    builtin! {
        /// Worker 以外の待ちを実行しないことを確かめる。
        name = "Test.sleep",
        io fn sleep(ctx) -> IoReply<'e> {
            let _ = ctx;
            Ok(IoReply::Wait(IoWait::Sleep { millis: 1 }))
        }
    }
    builtin! {
        /// タスクの起動を停止の理由と区別することを確かめる。
        name = "Test.spawn",
        state fn spawn(ctx) -> StateReply<'e> {
            let _ = ctx;
            Ok(StateReply::SpawnTasks(Spawn { funcs: vec![], mode: SpawnMode::All }))
        }
    }
    struct TestState;
    impl StateServices for TestState {
        fn task_poll<'e>(
            &mut self,
            _ctx: &NoGcCtx<'e>,
            _task: HeapValue<'e>,
        ) -> Result<TaskPoll<'e>, Stop> {
            panic!("unexpected task poll")
        }
        fn open_task_group(&mut self, _opened_at: Option<InstrRef>) -> ResourceId {
            panic!("unexpected task group")
        }
        fn begin_release(&mut self, _resource: ResourceId) -> Result<Option<StateWait>, Stop> {
            panic!("unexpected release")
        }
    }

    #[test]
    fn exit_spawn_and_other_waits_remain_distinct() {
        let mut bridge = stress_bridge();
        let mut io = TestIo {
            path_env: benitoite_core::types::scope::expr::PathEnv::new(
                benitoite_core::types::scope::Path::parse("/scripts").unwrap(),
                benitoite_core::types::scope::Path::parse("/work").unwrap(),
                Some(benitoite_core::types::scope::Path::parse("/home").unwrap()),
                None,
                None,
                None,
            )
            .unwrap(),
            directory: PathBuf::from("."),
        };
        assert!(matches!(
            bridge.call_decl(&exit::DECL, &[], &mut io, None),
            BuiltinOutcome::Exited(37)
        ));
        assert!(matches!(
            bridge.call_decl(&sleep::DECL, &[], &mut io, None),
            BuiltinOutcome::Stopped(Stop::Internal(_))
        ));
        assert!(
            matches!(bridge.call_decl(&spawn::DECL, &[], &mut io, Some(&mut TestState)), BuiltinOutcome::Unsupported(name) if name == "Test.spawn")
        );
        assert!(bridge.heap.object_ids().is_empty());
    }
    builtin! {
        /// 中身を見せない値は、変換の境目の表でだけ保持する（設計書 02-08「Reference interpreter」）。
        name = "Test.makeOpaque",
        pure fn make_opaque(ctx) -> HeapValue<'e> { Ok(ctx.alloc_opaque(Opaque)) }
    }
    builtin! {
        /// 回収を挟んでも同じ中身を見せない値を本体へ渡す。
        name = "Test.readOpaque",
        pure fn read_opaque(ctx, v: HeapValue<'e>) -> i64 {
            if ctx.opaque::<Opaque>(v).is_none() {return Err(Stop::Internal("missing opaque value".into()));}
            Ok(42)
        }
    }
    // 作成時の関門: opaque の根を保持し、区間を越えて読み直す契約を守る。
    // 既存の往復は中身を見せない値を拒むので根の削除・変換の取り違えを捕まえない。
    #[test]
    fn opaque_values_remain_rooted_across_builtin_calls() {
        let mut bridge = stress_bridge();
        let mut io = TestIo {
            path_env: benitoite_core::types::scope::expr::PathEnv::new(
                benitoite_core::types::scope::Path::parse("/scripts").unwrap(),
                benitoite_core::types::scope::Path::parse("/work").unwrap(),
                Some(benitoite_core::types::scope::Path::parse("/home").unwrap()),
                None,
                None,
                None,
            )
            .unwrap(),
            directory: PathBuf::from("."),
        };
        let value = done(bridge.call_decl(&make_opaque::DECL, &[], &mut io, None));
        for _ in 0..3 {
            assert!(matches!(
                done(bridge.call_decl(
                    &read_opaque::DECL,
                    std::slice::from_ref(&value),
                    &mut io,
                    None
                )),
                Value::Int(42)
            ));
        }
        assert_eq!(bridge.roots.len(), 1);
        bridge.heap.epoch(|ctx| bridge.roots.truncate(ctx, 0));
        bridge.heap.collect(&bridge.roots);
        assert!(bridge.heap.object_ids().is_empty());
    }
}
