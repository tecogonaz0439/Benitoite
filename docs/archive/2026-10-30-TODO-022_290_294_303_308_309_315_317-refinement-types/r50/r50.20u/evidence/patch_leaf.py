"""R50.20u の方式 3 の試作: 葉の算術を、否定した目標から鍵で辿れる事実に絞って先に試す（コミットしない）。

環境変数 R50U_LEAF_SLICE=d があるとき、深さ 1..d の順に絞った事実で close_branch を試し、
閉じなければ全ての事実で今と同じに試す。事実の位置と鍵の表は元のままなので、証明書は
元の前提に対するものになる（持ち上げが要らない）。絞る仕事は計上器に数える。
"""
import sys
p = sys.argv[1] + "/crates/benitoite/src/proof/search/mod.rs"
s = open(p).read()
old = """                last_model =
                    match close_branch(keys.table(), &last_facts, next_fact, tree, meter, measures)
                    {"""
new = """                let mut sliced = None;
                for depth in 1..=r50u_leaf_slice() {
                    let subset = r50u_restrict(&last_facts, depth, meter)?;
                    if subset.len() == last_facts.len() {
                        break;
                    }
                    match close_branch(keys.table(), &subset, next_fact, tree, meter, measures) {
                        ArithOutcome::Closed(index) => {
                            sliced = Some(index);
                            break;
                        }
                        ArithOutcome::Stopped(stop) => return Err(stop),
                        ArithOutcome::Model(_) => {}
                    }
                }
                if let Some(index) = sliced {
                    closed = Some(index);
                    continue;
                }
                last_model =
                    match close_branch(keys.table(), &last_facts, next_fact, tree, meter, measures)
                    {"""
assert s.count(old) == 1
s = s.replace(old, new)
old = "fn linear_facts<'id, S: ActionSink>("
new = """fn r50u_leaf_slice() -> usize {
    std::env::var("R50U_LEAF_SLICE").ok().and_then(|v| v.parse().ok()).unwrap_or(0)
}

/// 最後の事実（否定した目標を含む枝の末尾）から、係数が 0 でない鍵を共有する事実を深さ
/// `depth` まで辿って選ぶ。定数だけの事実は常に残す。
fn r50u_restrict<'id, S: ActionSink>(
    facts: &[(u32, Linear)],
    depth: usize,
    meter: &mut StepMeter<'id, S>,
) -> Result<Vec<(u32, Linear)>, ProofStop> {
    let mut key_sets = Vec::with_capacity(facts.len());
    for (_, linear) in facts {
        let mut keys = Vec::new();
        for (key, coefficient) in linear.coefficients.iter().enumerate() {
            meter.work(PHASE, Operation::Element)?;
            if *coefficient != 0 {
                keys.push(key);
            }
        }
        key_sets.push(keys);
    }
    let mut reached: std::collections::BTreeSet<usize> =
        key_sets.last().cloned().unwrap_or_default().into_iter().collect();
    let mut keep = vec![false; facts.len()];
    if let Some(last) = keep.last_mut() {
        *last = true;
    }
    for _ in 0..depth {
        let mut next = reached.clone();
        for (index, keys) in key_sets.iter().enumerate() {
            meter.work(PHASE, Operation::Node)?;
            let hit = keys.is_empty() || keys.iter().any(|key| reached.contains(key));
            if let (false, true, Some(slot)) = (keep.get(index).copied().unwrap_or(true), hit, keep.get_mut(index)) {
                *slot = true;
                next.extend(keys.iter().copied());
            }
        }
        reached = next;
    }
    Ok(facts
        .iter()
        .zip(keep)
        .filter(|(_, keep)| *keep)
        .map(|(fact, _)| fact.clone())
        .collect())
}

fn linear_facts<'id, S: ActionSink>("""
assert s.count(old) == 1
s = s.replace(old, new)
open(p, "w").write(s)
