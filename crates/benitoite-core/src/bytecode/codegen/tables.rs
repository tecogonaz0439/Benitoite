//! 共有の表と定数の記述（設計書 02-07「Constant table」「Dictionaries and method calls」）。

use super::*;

#[derive(PartialEq, Eq, Hash)]
pub(super) struct BuiltinKey {
    pub(super) id: BuiltinId,
    pub(super) ranges: Vec<Option<crate::types::scope::expr::RangeExpr>>,
    pub(super) plan: Option<*const crate::types::check_plan::RefineCheckPlan>,
}

#[derive(PartialEq, Eq, Hash)]
pub(super) enum ConstKey {
    Int(i64),
    Float(u64),
    Int8(i8),
    Int16(i16),
    Int32(i32),
    UInt16(u16),
    UInt32(u32),
    UInt64(u64),
    Float32(u32),
    Str(String),
    Char(char),
    Bool(bool),
    Unit,
    Byte(u8),
    Decimal(i128, u8),
    Ctor(CtorIdx, Vec<ConstIdx>),
    List(Vec<ConstIdx>),
    Map(Vec<(ConstIdx, ConstIdx)>),
    Set(Vec<ConstIdx>),
    Func(ProtoIdx),
    Dict(ImplIdx),
}

impl ConstKey {
    fn of(desc: &ConstDesc) -> Self {
        match desc {
            ConstDesc::Int(x) => Self::Int(*x),
            ConstDesc::Float(x) => Self::Float(x.to_bits()),
            ConstDesc::Int8(x) => Self::Int8(*x),
            ConstDesc::Int16(x) => Self::Int16(*x),
            ConstDesc::Int32(x) => Self::Int32(*x),
            ConstDesc::UInt16(x) => Self::UInt16(*x),
            ConstDesc::UInt32(x) => Self::UInt32(*x),
            ConstDesc::UInt64(x) => Self::UInt64(*x),
            ConstDesc::Float32(x) => Self::Float32(x.to_bits()),
            ConstDesc::Str(x) => Self::Str(x.clone()),
            ConstDesc::Char(x) => Self::Char(*x),
            ConstDesc::Bool(x) => Self::Bool(*x),
            ConstDesc::Unit => Self::Unit,
            ConstDesc::Byte(x) => Self::Byte(*x),
            ConstDesc::Decimal { mantissa, scale } => Self::Decimal(*mantissa, *scale),
            ConstDesc::Ctor { ctor, args } => Self::Ctor(*ctor, args.clone()),
            ConstDesc::List(x) => Self::List(x.clone()),
            ConstDesc::Map(x) => Self::Map(x.clone()),
            ConstDesc::Set(x) => Self::Set(x.clone()),
            ConstDesc::Func(x) => Self::Func(*x),
            ConstDesc::Dict(x) => Self::Dict(*x),
        }
    }
}

pub(super) fn scalar(c: &Const) -> ConstDesc {
    match c {
        Const::Int(x) => ConstDesc::Int(*x),
        Const::Float(x) => ConstDesc::Float(*x),
        Const::Int8(x) => ConstDesc::Int8(*x),
        Const::Int16(x) => ConstDesc::Int16(*x),
        Const::Int32(x) => ConstDesc::Int32(*x),
        Const::UInt16(x) => ConstDesc::UInt16(*x),
        Const::UInt32(x) => ConstDesc::UInt32(*x),
        Const::UInt64(x) => ConstDesc::UInt64(*x),
        Const::Float32(x) => ConstDesc::Float32(*x),
        Const::Str(x) => ConstDesc::Str(x.as_ref().to_owned()),
        Const::Char(x) => ConstDesc::Char(*x),
        Const::Bool(x) => ConstDesc::Bool(*x),
        Const::Unit => ConstDesc::Unit,
        Const::Byte(x) => ConstDesc::Byte(*x),
        Const::Decimal(x) => ConstDesc::Decimal {
            mantissa: x.mantissa(),
            scale: x.scale(),
        },
    }
}

// プログラム全体の表は 65536 項目以上を拒む（設計書 02-07「Implementation limits」）。
fn table_limit(size: usize) -> bool {
    size >= 65536
}

impl Gen<'_> {
    fn check_table(&mut self, code: DiagCode, size: usize, identity: String, name: &str) {
        if table_limit(size) && self.limit_keys.insert((code, identity)) {
            self.diags.push(
                DiagBuilder::new(code)
                    .arg("name", name)
                    .note("limit")
                    .build(),
            );
        }
    }
    pub(super) fn constant(&mut self, desc: ConstDesc) -> CgResult<ConstIdx> {
        let key = ConstKey::of(&desc);
        if let Some(index) = self.const_index.get(&key) {
            return Ok(*index);
        }
        let index = ConstIdx(count(self.out.consts.len())?);
        self.out.consts.push(desc);
        self.const_index.insert(key, index);
        Ok(index)
    }
    pub(super) fn ctor(&mut self, adt: BindingId, tag: u32) -> CgResult<CtorIdx> {
        if let Some(index) = self.ctor_index.get(&(adt, tag)) {
            return Ok(*index);
        }
        let data = self
            .input
            .adts
            .get(adt)
            .ok_or_else(|| internal("unknown constructor type"))?;
        let ctor = data
            .ctors
            .iter()
            .find(|c| c.tag == tag)
            .ok_or_else(|| internal("unknown constructor tag"))?;
        let index = CtorIdx(count(self.out.ctors.len())?);
        self.out.ctors.push(CtorInfo {
            type_name: data.name.clone(),
            ctor_name: ctor.name.clone(),
            tag,
            arity: r16(count(ctor.fields.len())?),
        });
        self.ctor_index.insert((adt, tag), index);
        self.check_table(DiagCode::L0105, self.out.ctors.len(), String::new(), "");
        Ok(index)
    }
    pub(super) fn trait_(&mut self, class: BindingId) -> CgResult<TraitIdx> {
        if let Some(index) = self.trait_index.get(&class) {
            return Ok(*index);
        }
        let cl = self
            .input
            .traits
            .get(class)
            .ok_or_else(|| internal("unknown trait"))?;
        let name = cl.name.clone();
        let index = TraitIdx(count(self.out.traits.len())?);
        self.trait_index.insert(class, index);
        self.out.traits.push(TraitInfo {
            name: name.clone(),
            methods: Vec::new(),
            supers: Vec::new(),
        });
        let mut methods = Vec::new();
        let names = self
            .input
            .impls
            .iter()
            .find(|imp| imp.class == class)
            .map(|imp| &imp.methods);
        for (i, method) in cl.methods.iter().enumerate() {
            let scheme = self
                .input
                .schemes
                .get(*method)
                .ok_or_else(|| internal("missing method scheme"))?;
            // 先頭の辞書はメソッドを選ぶ V であり、引数の辞書 Ū に数えない（01-12「Type classes」）。
            let own = scheme
                .class_constraints
                .len()
                .checked_sub(1)
                .ok_or_else(|| internal("method has no owner constraint"))?;
            let arity = count(own.saturating_add(scheme.params.len()))?
                .checked_add(self.range_count(*method)?)
                .ok_or_else(|| internal("method arity overflow"))?;
            let method_name = names
                .and_then(|defs| defs.get(i))
                .map_or("", |def| def.name.rsplit('.').next().unwrap_or(""));
            methods.push(MethodInfo {
                name: method_name.to_string(),
                arity: r16(arity),
            });
        }
        let mut supers = Vec::new();
        for cl in &cl.supers {
            supers.push(self.trait_(*cl)?);
        }
        self.check_table(DiagCode::L0109, methods.len(), format!("{class:?}"), &name);
        self.check_table(DiagCode::L0110, supers.len(), format!("{class:?}"), &name);
        let slot = usize::try_from(index.0)
            .ok()
            .and_then(|i| self.out.traits.get_mut(i))
            .ok_or_else(|| internal("invalid trait slot"))?;
        slot.methods = methods;
        slot.supers = supers;
        Ok(index)
    }
    pub(super) fn implementation(&mut self, decl: NodeId) -> CgResult<ImplIdx> {
        if let Some(index) = self.impl_index.get(&decl) {
            return Ok(*index);
        }
        let imp = self
            .input
            .impls
            .iter()
            .find(|imp| imp.impl_decl == decl)
            .ok_or_else(|| internal("unknown implementation"))?;
        let class = self.trait_(imp.class)?;
        let index = ImplIdx(count(self.out.impls.len())?);
        let methods = self
            .method_protos
            .get(&decl)
            .cloned()
            .ok_or_else(|| internal("missing method prototypes"))?;
        self.impl_index.insert(decl, index);
        self.out.impls.push(ImplInfo {
            name: imp.name.clone(),
            trait_: class,
            dict_arity: r16(count(imp.dict_params.len())?),
            range_arity: r16(count(imp.ranges.len())?),
            methods,
            supers: Vec::new(),
        });
        self.check_table(DiagCode::L0107, self.out.impls.len(), String::new(), "");
        let name = self
            .input
            .traits
            .get(imp.class)
            .ok_or_else(|| internal("unknown trait"))?
            .name
            .clone();
        self.check_table(
            DiagCode::L0111,
            imp.dict_params.len(),
            format!("{decl:?}"),
            &name,
        );
        let mut supers = Vec::new();
        for dict in &imp.supers {
            supers.push(self.recipe(dict)?);
        }
        let slot = usize::try_from(index.0)
            .ok()
            .and_then(|i| self.out.impls.get_mut(i))
            .ok_or_else(|| internal("invalid implementation slot"))?;
        slot.supers = supers;
        Ok(index)
    }
    fn recipe(&mut self, dict: &DictVal) -> CgResult<DictRecipe> {
        match &dict.kind {
            DictKind::Impl {
                impl_decl,
                args,
                ranges,
                ..
            } => {
                let imp = self.implementation(*impl_decl)?;
                let args = args
                    .iter()
                    .map(|d| self.recipe(d))
                    .collect::<CgResult<_>>()?;
                // 上位の型クラスの辞書の式は実装の宣言だけから決まるので、範囲は閉じている
                // （範囲パラメータを持つ実装は上位の型クラスを持つ型クラスを実装できない。
                // 設計書 01-06「Type classes (first release)」）。
                let ranges = ranges
                    .iter()
                    .map(|range| {
                        range
                            .range()
                            .ok_or_else(|| internal("open range in a supertrait recipe"))
                            .and_then(|closed| self.closed_range(closed))
                    })
                    .collect::<CgResult<_>>()?;
                Ok(DictRecipe::Impl { imp, args, ranges })
            }
            DictKind::ImplParam(i) => Ok(DictRecipe::Param(r16(*i))),
            DictKind::Super { of, index } => Ok(DictRecipe::Super {
                of: Box::new(self.recipe(of)?),
                index: r16(*index),
            }),
            DictKind::Param(_) => Err(internal(
                "function dictionary parameter in a supertrait recipe",
            )),
        }
    }
    pub(super) fn operation(&mut self, binding: BindingId) -> CgResult<OpIdx> {
        if let Some(index) = self.op_index.get(&binding) {
            return Ok(*index);
        }
        let op = self
            .input
            .ops
            .iter()
            .find(|op| op.binding == binding)
            .ok_or_else(|| internal("unknown operation"))?;
        // 実行時の操作は宣言の束縛で識別する。範囲はIRの静的検査まで保持し、
        // 実行時の操作名の一部にはしない（設計書 02-06「Core IR」）。
        let effect = match &op.effect {
            EffectName::User(_, _) => op
                .name
                .rsplit_once('.')
                .map_or("", |(head, _)| head)
                .to_string(),
            EffectName::Builtin(id, _) => {
                let def = id.def().ok_or_else(|| internal("unknown builtin effect"))?;
                def.module.last().map_or_else(
                    || def.name.to_string(),
                    |module| format!("{module}.{}", def.name),
                )
            }
        };
        let index = OpIdx(count(self.out.ops.len())?);
        // 組込みの操作の節は範囲パラメータを束縛せず、保護本体から選んだ範囲を使う（設計書 01-06「Typing effect declarations and handlers (first release)」）。
        let ranges = if op.builtin.is_some() {
            0
        } else {
            self.range_count(binding)?
        };
        self.op_index.insert(binding, index);
        self.out.ops.push(OpInfo {
            name: op.name.clone(),
            effect,
            arity: r16(op
                .arity
                .checked_add(ranges)
                .ok_or_else(|| internal("operation arity overflow"))?),
            builtin: None,
        });
        self.check_table(DiagCode::L0108, self.out.ops.len(), String::new(), "");
        if let Some(id) = op.builtin {
            let builtin = self.builtin(id, Some(binding))?;
            let slot = usize::try_from(index.0)
                .ok()
                .and_then(|i| self.out.ops.get_mut(i))
                .ok_or_else(|| internal("invalid operation slot"))?;
            slot.builtin = Some(builtin);
        }
        Ok(index)
    }
    pub(super) fn external(
        &mut self,
        spec: &Arc<crate::external_decl::ExternalSpec>,
    ) -> CgResult<u32> {
        if let Some(index) = self.external_index.get(&spec.id) {
            return Ok(*index);
        }
        let component = match self
            .out
            .externals
            .components
            .iter()
            .position(|s| Arc::ptr_eq(s, &spec.component))
        {
            Some(i) => count(i)?,
            None => {
                let i = count(self.out.externals.components.len())?;
                self.out
                    .externals
                    .components
                    .push(Arc::clone(&spec.component));
                i
            }
        };
        let index = count(self.out.externals.functions.len())?;
        self.external_index.insert(spec.id, index);
        self.out.externals.functions.push(ExternalRef {
            spec: Arc::clone(spec),
            component,
            arity: u16::try_from(spec.params.len())
                .map_err(|_| internal("external arity overflow"))?,
        });
        self.check_table(
            DiagCode::L0113,
            self.out.externals.functions.len(),
            String::new(),
            "",
        );
        Ok(index)
    }
    pub(super) fn builtin(
        &mut self,
        id: BuiltinId,
        op: Option<BindingId>,
    ) -> CgResult<BuiltinRefIdx> {
        let signature = crate::builtin_catalog::table::builtin_range_signature(id)
            .ok_or_else(|| internal("unknown builtin range signature"))?;
        let ranges = vec![
            RangeArg::Closed(crate::types::scope::expr::RangeExpr::TOP);
            signature.kinds.len()
        ];
        self.scoped_builtin(id, op, &ranges)
    }
    pub(super) fn scoped_builtin(
        &mut self,
        id: BuiltinId,
        op: Option<BindingId>,
        ranges: &[RangeArg],
    ) -> CgResult<BuiltinRefIdx> {
        let key = BuiltinKey {
            id,
            ranges: super::emit::range_key(ranges),
            plan: None,
        };
        if let Some(index) = self.builtin_index.get(&key) {
            return Ok(*index);
        }
        let decl =
            crate::builtin_catalog::builtin_decl(id).ok_or_else(|| internal("unknown builtin"))?;
        let index = BuiltinRefIdx(count(self.out.builtins.len())?);
        self.builtin_index.insert(key, index);
        self.out.builtins.push(BuiltinRef {
            refine: None,
            id,
            ranges: ranges.to_vec(),
            hidden: u16::try_from(
                ranges
                    .iter()
                    .filter(|r| matches!(r, RangeArg::Hidden(_)))
                    .count(),
            )
            .map_err(|_| internal("too many hidden range values"))?,
            arity: decl.arity,
            capability: decl.capability,
            op: None,
        });
        self.check_table(DiagCode::L0106, self.out.builtins.len(), String::new(), "");
        let op = if decl.capability == Capability::Io
            && !crate::builtin_catalog::table::IO_BUILTINS_WITHOUT_OPERATION.contains(&decl.name)
        {
            Some(
                op.or_else(|| {
                    self.input
                        .ops
                        .iter()
                        .find(|op| op.builtin == Some(id))
                        .map(|op| op.binding)
                })
                .ok_or_else(|| internal("builtin operation has no binding"))?,
            )
        } else {
            None
        };
        if let Some(binding) = op {
            let op_index = self.operation(binding)?;
            let slot = usize::try_from(index.0)
                .ok()
                .and_then(|i| self.out.builtins.get_mut(i))
                .ok_or_else(|| internal("invalid builtin slot"))?;
            slot.op = Some(op_index);
        }
        Ok(index)
    }
    /// 計画の同一性を鍵へ含め、異なる期待型・環境の検査を共有しない。
    #[inline(never)]
    pub(super) fn refinement_builtin(
        &mut self,
        plan: &Arc<crate::types::check_plan::RefineCheckPlan>,
    ) -> CgResult<BuiltinRefIdx> {
        use crate::types::check_plan::EnvSource;
        let id = crate::builtin_catalog::lookup_builtin("Refinement.check")
            .ok_or_else(|| internal("missing refinement check builtin"))?;
        let key = BuiltinKey {
            id,
            ranges: Vec::new(),
            plan: Some(Arc::as_ptr(plan)),
        };
        if let Some(index) = self.builtin_index.get(&key) {
            return Ok(*index);
        }
        if !plan.outer_only {
            return Err(internal("refinement check requires an outer-only plan"));
        }
        for (i, slot) in plan.env.iter().enumerate() {
            if slot.source
                != EnvSource::Hidden(
                    u16::try_from(i)
                        .map_err(|_| internal("too many refinement environment values"))?,
                )
            {
                return Err(internal("invalid refinement environment source"));
            }
        }
        let decl = crate::builtin_catalog::builtin_decl(id)
            .ok_or_else(|| internal("missing refinement check declaration"))?;
        let index = BuiltinRefIdx(count(self.out.builtins.len())?);
        self.out.builtins.push(BuiltinRef {
            id,
            ranges: Vec::new(),
            hidden: u16::try_from(plan.env.len())
                .map_err(|_| internal("too many refinement environment values"))?,
            refine: Some(Arc::clone(plan)),
            arity: decl.arity,
            capability: decl.capability,
            op: None,
        });
        self.builtin_index.insert(key, index);
        self.check_table(DiagCode::L0106, self.out.builtins.len(), String::new(), "");
        Ok(index)
    }
    pub(super) fn const_ref(&mut self, binding: BindingId) -> CgResult<ConstIdx> {
        if let Some(index) = self.const_refs.get(&binding) {
            return Ok(*index);
        }
        let value = &self
            .input
            .consts
            .iter()
            .find(|c| c.binding == binding)
            .ok_or_else(|| internal("unknown constant"))?
            .value;
        let index = self.const_value(value)?;
        self.const_refs.insert(binding, index);
        Ok(index)
    }
    fn const_value(&mut self, value: &ConstValue) -> CgResult<ConstIdx> {
        let desc = match value {
            ConstValue::Integer8(x) => ConstDesc::Int8(*x),
            ConstValue::Integer16(x) => ConstDesc::Int16(*x),
            ConstValue::Integer32(x) => ConstDesc::Int32(*x),
            ConstValue::UnsignedInteger16(x) => ConstDesc::UInt16(*x),
            ConstValue::UnsignedInteger32(x) => ConstDesc::UInt32(*x),
            ConstValue::UnsignedInteger64(x) => ConstDesc::UInt64(*x),
            ConstValue::Float32(x) => ConstDesc::Float32(*x),
            ConstValue::Integer(x) => ConstDesc::Int(*x),
            ConstValue::Float(x) => ConstDesc::Float(*x),
            ConstValue::String(x) => ConstDesc::Str(x.clone()),
            ConstValue::Character(x) => ConstDesc::Char(*x),
            ConstValue::Boolean(x) => ConstDesc::Bool(*x),
            ConstValue::Unit => ConstDesc::Unit,
            ConstValue::Byte(x) => ConstDesc::Byte(*x),
            ConstValue::Decimal(x) => ConstDesc::Decimal {
                mantissa: x.mantissa(),
                scale: x.scale(),
            },
            ConstValue::Ctor { adt, tag, args } => {
                let ctor = self.ctor(*adt, *tag)?;
                let args = args
                    .iter()
                    .map(|v| self.const_value(v))
                    .collect::<CgResult<_>>()?;
                ConstDesc::Ctor { ctor, args }
            }
            ConstValue::List(xs) => ConstDesc::List(
                xs.iter()
                    .map(|v| self.const_value(v))
                    .collect::<CgResult<_>>()?,
            ),
            ConstValue::Set(xs) => ConstDesc::Set(
                xs.iter()
                    .map(|v| self.const_value(v))
                    .collect::<CgResult<_>>()?,
            ),
            ConstValue::Map(xs) => ConstDesc::Map(
                xs.iter()
                    .map(|(k, v)| Ok((self.const_value(k)?, self.const_value(v)?)))
                    .collect::<CgResult<_>>()?,
            ),
        };
        self.constant(desc)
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
    use super::*;
    use crate::base::SourceTable;
    use crate::ir::core_ir::{Const, ValKind};
    use crate::ir::desugar::test_support::desugar_files;
    use crate::ir::lower_ir::{LCompKind, LowVal, LowerProgram};
    use crate::types::builtin::BuiltinTypeId;
    use crate::types::{Ty, TyCon};
    use std::sync::Arc;

    // 関門: 巨大なソースでは前段のスタックを検査してしまうため、下位 IR で限界を確かめる。
    fn over_limit_program(items: usize, two: bool) -> (LowerProgram, Arc<SourceTable>) {
        let source = if two {
            "function first() -> List[Integer]\n return []\nend function\nfunction second() -> List[Integer]\n return []\nend function\n"
        } else {
            "function first() -> List[Integer]\n return []\nend function\n"
        };
        let (load, _, _, core) = desugar_files(&[("main.bnt", source)], false);
        let mut lower = crate::ir::decision::lower_program(&core).unwrap();
        for def in &mut lower.defs {
            if !["first", "second"].contains(&def.name.as_str()) {
                continue;
            }
            let value = LowVal {
                kind: ValKind::List(
                    (0..items)
                        .map(|i| LowVal {
                            kind: ValKind::Const(Const::Int(i64::try_from(i).unwrap())),
                            ty: Ty::Con(
                                TyCon::Builtin(BuiltinTypeId::INTEGER),
                                vec![],
                                crate::types::builtin::RangeIndex::TOP,
                            ),
                            origin: def.span,
                        })
                        .collect(),
                ),
                ty: def.ret.clone(),
                origin: def.span,
            };
            def.body.kind = LCompKind::Return(value);
        }
        (lower, Arc::new(load.sources))
    }

    // 関門: 巨大な表の構築に費やさず、符号化の境界を確かめる。
    #[test]
    fn global_limits_have_no_span_and_are_reported_once_per_table() {
        let (lower, sources) = over_limit_program(0, false);
        let mut g = Gen::new(&lower, sources);
        for code in [
            DiagCode::L0105,
            DiagCode::L0106,
            DiagCode::L0113,
            DiagCode::L0107,
            DiagCode::L0108,
            DiagCode::L0109,
            DiagCode::L0110,
            DiagCode::L0111,
        ] {
            for size in [65535, 65536, 65537] {
                g.check_table(code, size, "table".into(), "Trait");
            }
        }
        assert_eq!(g.diags.len(), 8);
        assert!(g.diags.iter().all(|d| d.primary.is_none()));
        assert!(!table_limit(65535));
        assert!(table_limit(65536));
    }

    // 関門: 発行だけを操作無しで登録し、未登録の IO の操作探索は失敗のままにする。
    #[test]
    fn io_builtin_without_operation_is_listed() {
        let source = "import Benitoite.Unofficial.IO.Process\nimport Benitoite.Unofficial.Scope\nfunction f() -> Scope.PathBases uses Process.Environment\n return Process.pathBases()\nend function\n";
        let (load, _, _, core) = desugar_files(&[("main.bnt", source)], false);
        let sources = Arc::new(load.sources);
        let lower = crate::ir::decision::lower_program(&core).unwrap();
        let program = super::super::codegen(&lower, Arc::clone(&sources)).unwrap();
        let id = crate::builtin_catalog::lookup_builtin("Benitoite.IO.Process.pathBases").unwrap();
        assert!(
            program
                .builtins
                .iter()
                .any(|reference| reference.id == id && reference.op.is_none())
        );
        crate::bytecode::verify::verify(&program).unwrap();

        let other = crate::builtin_catalog::lookup_builtin("Benitoite.IO.Process.workingDirectory")
            .unwrap();
        let mut lower = crate::ir::decision::lower_program(&core).unwrap();
        // 明示の引数も入力の表も束縛を持たない場合に、内部の誤りを保つ。
        lower
            .ops
            .retain(|operation| operation.builtin != Some(other));
        let mut generator = Gen::new(&lower, sources);
        let error = generator.scoped_builtin(other, None, &[]).unwrap_err();
        let CodegenError::Internal(error) = *error else {
            panic!("expected internal error")
        };
        assert_eq!(error.message, "builtin operation has no binding");
    }
}
