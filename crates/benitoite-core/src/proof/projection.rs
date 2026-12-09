//! 整数比較の位置にある構成値の欄を簡約する（Lean の IntegerProjection）。

use super::query::{LogicQuery, VarSorts};
use super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use super::term::{clone_term, rebuild_pred, term_sort};
use crate::types::refine::{FieldRef, Pred, Sort, Term};

pub(super) fn constructed_slot<'a>(
    reference: &FieldRef,
    receiver: &'a Term,
) -> Option<(usize, &'a Term)> {
    let Term::DataValue {
        constructor,
        fields,
    } = receiver
    else {
        return None;
    };
    if reference.result != Sort::Integer || constructor.binding() != Some(reference.constructor) {
        return None;
    }
    let position = usize::try_from(reference.position).ok()?;
    Some((fields.len(), fields.get(position)?.as_ref()?))
}

pub(super) fn predicates(
    query: &LogicQuery,
    phase: Phase,
    meter: &mut StepMeter<'_, impl ActionSink>,
) -> Result<(Vec<Pred>, Pred), ProofStop> {
    let mut premises = Vec::new();
    for premise in &query.premises {
        let premise = rebuild_pred(premise, None, Some(&query.sorts), phase, meter)?;
        meter.work(phase, Operation::Element)?;
        premises.push(premise);
    }
    let goal = rebuild_pred(&query.goal, None, Some(&query.sorts), phase, meter)?;
    Ok((premises, goal))
}

/// 算術の子と、照合を通った射影の欄だけを辿る。
pub(super) fn integer_term(
    term: &Term,
    sorts: &VarSorts,
    phase: Phase,
    meter: &mut StepMeter<'_, impl ActionSink>,
) -> Result<Term, ProofStop> {
    enum Task<'a> {
        Visit(&'a Term),
        Add,
        Neg,
        Scale(i128),
    }

    let mut pending = vec![Task::Visit(term)];
    let mut values = Vec::new();
    while let Some(task) = pending.pop() {
        meter.work(phase, Operation::Node)?;
        match task {
            Task::Visit(Term::Add(left, right)) => {
                pending.extend([Task::Add, Task::Visit(right), Task::Visit(left)]);
            }
            Task::Visit(Term::Neg(argument)) => {
                pending.extend([Task::Neg, Task::Visit(argument)]);
            }
            Task::Visit(Term::Scale(factor, argument)) => {
                pending.extend([Task::Scale(*factor), Task::Visit(argument)]);
            }
            Task::Visit(term @ Term::Field(reference, receiver)) => {
                meter.work(phase, Operation::Node)?;
                meter.work(phase, Operation::CompareWord)?;
                meter.work(phase, Operation::CompareWord)?;
                meter.work(phase, Operation::Element)?;
                if let Some((count, selected)) = constructed_slot(reference, receiver)
                    && sorts.approves_integer_projection(reference, count)
                    && term_sort(selected, sorts, phase, meter)? == Ok(Sort::Integer)
                {
                    pending.push(Task::Visit(selected));
                } else {
                    values.push(clone_term(term, phase, meter)?);
                }
            }
            Task::Visit(term) => values.push(clone_term(term, phase, meter)?),
            Task::Add => {
                let right = values.pop().ok_or(ProofStop::Malformed)?;
                let left = values.pop().ok_or(ProofStop::Malformed)?;
                meter.work(phase, Operation::Element)?;
                values.push(Term::Add(Box::new(left), Box::new(right)));
            }
            Task::Neg => {
                let argument = values.pop().ok_or(ProofStop::Malformed)?;
                meter.work(phase, Operation::Element)?;
                values.push(Term::Neg(Box::new(argument)));
            }
            Task::Scale(factor) => {
                let argument = values.pop().ok_or(ProofStop::Malformed)?;
                meter.work(phase, Operation::Element)?;
                values.push(Term::Scale(factor, Box::new(argument)));
            }
        }
    }
    let value = values.pop().ok_or(ProofStop::Malformed)?;
    if values.is_empty() {
        Ok(value)
    } else {
        Err(ProofStop::Malformed)
    }
}
