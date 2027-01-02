//! 篩の述語の中で、標準の組の要素の取り出しを構成子の欄の参照へ写す
//! （設計書 01-06「Refinement types」）。
//!
//! `Pair.first(p)` などは、篩の述語の中だけで、`Pair(A, B)` の構成子の欄の参照（`Term::Field`）に
//! なる。表は固定であり、綴りでなく解決した標準の束縛で照合するので、利用者の同名の関数は対象に
//! ならない。一般の純粋な関数の評価へは広げない（`Range` の公開の射影と同じ限り方）。本体の呼出しの
//! 結果には欄の事実を付けないので、本体で関係が要るときは `match` のパターンで分ける。

use super::context::Body;
use crate::base::{BindingId, Span};
use crate::diag::{DiagCode, Help};
use crate::resolve::{BindingKind, ResolveOutput};
use crate::syntax::ast::DataDecl;
use crate::types::refine::FieldRef;
use crate::types::{AdtTable, CtorDef, Ty, TypeArg};
use std::collections::BTreeSet;

/// 篩の中で構成子の欄の参照へ写す、標準の組の要素の取り出し。
pub(crate) struct DataProjection {
    /// 取り出しの関数の完全名。
    pub function: &'static str,
    /// 欄を持つ構成子の完全名。
    pub constructor: &'static str,
    /// 構成子の引数の並びでの欄の位置。
    pub position: u32,
    /// 取り出しの関数の宣言の引数名。
    pub parameter: &'static str,
    /// 本体で分けるときに示す `match` の腕の形。
    pub pattern: &'static str,
}

const PAIR_PATTERN: &str = "case Pair(a, b) -> ...";
const TRIPLE_PATTERN: &str = "case Triple(a, b, c) -> ...";

/// 取り出しと欄の対応。標準の `Pair.bnt`・`Triple.bnt` の本体が取り出す位置と同じである。
pub(crate) const DATA_PROJECTIONS: &[DataProjection] = &[
    DataProjection {
        function: "Benitoite.Pair.first",
        constructor: "Benitoite.Pair.Pair",
        position: 0,
        parameter: "p",
        pattern: PAIR_PATTERN,
    },
    DataProjection {
        function: "Benitoite.Pair.second",
        constructor: "Benitoite.Pair.Pair",
        position: 1,
        parameter: "p",
        pattern: PAIR_PATTERN,
    },
    DataProjection {
        function: "Benitoite.Triple.first",
        constructor: "Benitoite.Triple.Triple",
        position: 0,
        parameter: "t",
        pattern: TRIPLE_PATTERN,
    },
    DataProjection {
        function: "Benitoite.Triple.second",
        constructor: "Benitoite.Triple.Triple",
        position: 1,
        parameter: "t",
        pattern: TRIPLE_PATTERN,
    },
    DataProjection {
        function: "Benitoite.Triple.third",
        constructor: "Benitoite.Triple.Triple",
        position: 2,
        parameter: "t",
        pattern: TRIPLE_PATTERN,
    },
];

/// 束縛 `binding` が表の取り出しの関数なら、その行。
pub(super) fn data_projection(
    resolved: &ResolveOutput,
    binding: BindingId,
) -> Option<&'static DataProjection> {
    DATA_PROJECTIONS
        .iter()
        .find(|projection| resolved.stdlib(projection.function) == Some(binding))
}

/// 表の行の構成子の束縛。標準の宣言に構成子が無ければ `None`（呼び出し側が内部診断にする）。
pub(super) fn projection_constructor(
    resolved: &ResolveOutput,
    projection: &DataProjection,
) -> Option<BindingId> {
    let constructor = resolved.stdlib(projection.constructor)?;
    matches!(
        resolved.bindings.get(constructor)?.kind,
        BindingKind::Ctor { .. }
    )
    .then_some(constructor)
}

/// 欄の参照が指す構成子の欄の宣言の型（型パラメータは `Ty::Param` のまま）。record では、
/// 構成子の束縛は record の束縛と同じである。
pub(super) fn field_declared_type<'t>(adts: &'t AdtTable, reference: &FieldRef) -> Option<&'t Ty> {
    adts.get(reference.owner)?
        .ctors
        .iter()
        .find(|ctor| ctor.binding == reference.constructor)?
        .fields
        .get(usize::try_from(reference.position).ok()?)
}

/// 欄の宣言の型に、受け手の名目型の型引数を代入する。受け手が同じ data でなければ代入しない。
pub(super) fn substitute_receiver(
    field: &Ty,
    owner: BindingId,
    receiver: Option<(BindingId, Vec<Ty>)>,
) -> Ty {
    let args = receiver
        .filter(|(data, _)| *data == owner)
        .map(|(_, args)| args)
        .unwrap_or_default();
    field.subst(&args.into_iter().map(TypeArg::Ty).collect::<Vec<_>>(), &[])
}

/// 構成子 `constructor`（record ではその record）の `position` 番目の欄の参照を、受け手の
/// 型引数を代入した sort で作る。data の構成子では、`owner` は構成子の所属する data である。
/// 構成子でない束縛、無い位置、sort を持たない欄の型（関数など）は `None`。
pub(super) fn constructor_field(
    adts: &AdtTable,
    resolved: &ResolveOutput,
    constructor: BindingId,
    position: u32,
    receiver: Option<(BindingId, Vec<Ty>)>,
) -> Option<FieldRef> {
    let kind = &resolved.bindings.get(constructor)?.kind;
    let data = if let BindingKind::Ctor { data, .. } = kind {
        *data
    } else if matches!(kind, BindingKind::Record) {
        constructor
    } else {
        return None;
    };
    let reference = FieldRef {
        owner: data,
        constructor,
        position,
        result: crate::types::refine::Sort::Data,
    };
    let field = field_declared_type(adts, &reference)?;
    let result = super::decls::sort_of_ty(&substitute_receiver(field, data, receiver))?;
    Some(FieldRef {
        result,
        ..reference
    })
}

impl super::decls::Decls<'_> {
    /// 別名の篩が data の構成子の欄を読めるよう、構成子ごとの欄の型の手掛かりを作る。本物の
    /// 欄の型は `check_data` が上書きする（record の手掛かりと同じ扱い）。
    pub(super) fn projection_data_ctors(&mut self, data: &DataDecl) -> Vec<CtorDef> {
        let mut ctors = Vec::new();
        for (tag, variant) in data.variants.iter().enumerate() {
            let Some(binding) = self.binding(variant.id) else {
                continue;
            };
            let mut seen = BTreeSet::new();
            let fields = variant
                .fields
                .iter()
                .map(|field| {
                    self.projection_hint(field, &mut seen)
                        .unwrap_or(Ty::Param(u32::MAX))
                })
                .collect();
            ctors.push(CtorDef {
                name: variant.name.text.clone(),
                binding,
                tag: u32::try_from(tag).unwrap_or(u32::MAX),
                fields,
            });
        }
        ctors
    }
}

/// 本体で取り出しの関数を呼んだ位置（呼出しの式の範囲）と、その取り出し。
pub(super) type ProjectionCall = (Span, &'static DataProjection);

impl Body<'_, '_> {
    /// 本体で呼んだ取り出しの関数と、その呼出しの式の範囲。
    pub(super) fn projection_calls(&self) -> Vec<ProjectionCall> {
        let resolved = self.decls.resolved;
        self.call_plans
            .iter()
            .filter_map(|(node, plan)| {
                let projection = plan
                    .direct_callee
                    .and_then(|callee| data_projection(resolved, callee))?;
                Some((*self.expr_spans.get(&node)?, projection))
            })
            .collect()
    }

    /// 満たせなかった値が本体の取り出しの呼出しの結果に由来する E0474 に、`match` のパターンで
    /// 分ける案内を足す。本体の呼出しの結果は篩の欄の事実を持たないからである（設計書 01-06
    /// 「Refinement types」）。由来は近似で見る。義務の式の範囲の中に取り出しの呼出しがあるか、
    /// その範囲の中の局所の名前の束縛が取り出しの呼出しを直接束ねたもの（`bind a <- Pair.first(p)`）
    /// であるときに付ける。同じ形の `match` を示すものは、完全名の昇順で最初の一つだけを残す。
    pub(super) fn attach_projection_guidance(&mut self, calls: &[ProjectionCall]) {
        if calls.is_empty() {
            return;
        }
        for index in 0..self.diagnostics.len() {
            let Some(diagnostic) = self.diagnostics.get(index) else {
                continue;
            };
            if diagnostic.code != Some(DiagCode::E0474) || !diagnostic.is_error() {
                continue;
            }
            let Some(site) = diagnostic.primary.as_ref().map(|label| label.span) else {
                continue;
            };
            let helps = projection_helps(self.sources_of(site, calls));
            let Some(diagnostic) = self.diagnostics.get_mut(index) else {
                continue;
            };
            for message in helps {
                if !diagnostic.helps.iter().any(|help| help.message == message) {
                    diagnostic.helps.push(Help {
                        message,
                        edits: Vec::new(),
                    });
                }
            }
        }
    }

    // 義務の式の範囲 `site` の値の由来になった取り出し。
    fn sources_of(&self, site: Span, calls: &[ProjectionCall]) -> Vec<&'static DataProjection> {
        let binders: Vec<Span> = self
            .expr_spans
            .iter()
            .filter(|(_, span)| within(**span, site))
            .filter_map(|(node, _)| {
                let binding = self.decls.reference(*node)?;
                self.locals.get(binding)?;
                self.decls.resolved.bindings.get(binding)?.span
            })
            .collect();
        calls
            .iter()
            .filter(|(call, _)| {
                within(*call, site) || binders.iter().any(|binder| self.binds_call(*binder, *call))
            })
            .map(|(_, projection)| *projection)
            .collect()
    }

    // 束縛の名前 `binder` の後に、同じ行で `<-` か `=` だけを置いて呼出し `call` が続くか
    // （`bind a <- Pair.first(p)`・`bind a: Integer <- Pair.first(p)`・`with a = Pair.first(p)`）。
    fn binds_call(&self, binder: Span, call: Span) -> bool {
        if binder.file != call.file || binder.end > call.start {
            return false;
        }
        let Some(source) = self.decls.sources.get(call.file) else {
            return false;
        };
        let between = usize::try_from(binder.end.0)
            .ok()
            .zip(usize::try_from(call.start.0).ok())
            .and_then(|(from, to)| source.text().get(from..to));
        let Some(between) = between else {
            return false;
        };
        let text = String::from_utf8_lossy(between);
        let text = text.trim_end();
        !text.contains('\n') && (text.ends_with("<-") || text.trim() == "=")
    }
}

fn within(inner: Span, outer: Span) -> bool {
    inner.file == outer.file && outer.start <= inner.start && inner.end <= outer.end
}

// 取り出しの案内の文。同じ形の `match` を示すものは、完全名の昇順で最初の一つだけを残す。
fn projection_helps(mut called: Vec<&'static DataProjection>) -> Vec<String> {
    called.sort_by_key(|projection| projection.function);
    called.dedup_by_key(|projection| projection.pattern);
    called
        .iter()
        .map(|projection| {
            let function = projection
                .function
                .strip_prefix("Benitoite.")
                .unwrap_or(projection.function);
            crate::diag::extra_text(
                DiagCode::E0474,
                "projection_match",
                &[
                    ("function", function.to_owned()),
                    ("pattern", projection.pattern.to_owned()),
                ],
            )
        })
        .collect()
}
