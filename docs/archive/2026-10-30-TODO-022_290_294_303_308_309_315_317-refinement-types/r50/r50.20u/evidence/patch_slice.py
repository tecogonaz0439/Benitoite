"""R50.20u の方式 3 の試作: 応答器が照会の前提を目標の変数から深さ R50U_SLICE まで辿って絞って解く（コミットしない）。
証明書は絞った前提に対するもので、lift_answers.py が元の前提に対する証明書に直す。"""
import sys
p = sys.argv[1] + "/crates/benitoite/tests/desugar_export/proof_queries.rs"
s = open(p).read()
old = """        let premises = array(field(row, "premises")?)?
            .iter()
            .map(|value| syntax.read_pred(value))"""
new = """        let premises = r50u_slice(array(field(row, "premises")?)?, field(row, "goal")?)
            .into_iter()
            .map(|value| syntax.read_pred(value))"""
assert s.count(old) == 1
s = s.replace(old, new)
old = "const CATALOG: &[u8] ="
new = '''fn r50u_vars(value: &Value, out: &mut BTreeSet<u64>) {
    match value {
        Value::Object(map) => {
            if let Some(Value::Object(inner)) = map.get("var") {
                if let Some(Value::Number(n)) = inner.get("index") {
                    if let Some(k) = n.as_u64() {
                        out.insert(k);
                    }
                }
            }
            for v in map.values() {
                r50u_vars(v, out);
            }
        }
        Value::Array(items) => {
            for v in items {
                r50u_vars(v, out);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

fn r50u_slice<'a>(premises: &'a [Value], goal: &Value) -> Vec<&'a Value> {
    let Some(depth) = std::env::var("R50U_SLICE").ok().and_then(|d| d.parse::<usize>().ok()) else {
        return premises.iter().collect();
    };
    let vars: Vec<BTreeSet<u64>> = premises
        .iter()
        .map(|p| {
            let mut out = BTreeSet::new();
            r50u_vars(p, &mut out);
            out
        })
        .collect();
    let mut reached = BTreeSet::new();
    r50u_vars(goal, &mut reached);
    let mut keep = vec![false; premises.len()];
    for _ in 0..depth {
        let mut next = reached.clone();
        for (i, v) in vars.iter().enumerate() {
            if let Some(slot) = keep.get_mut(i) {
                if !*slot && (v.is_empty() || !v.is_disjoint(&reached)) {
                    *slot = true;
                    next.extend(v.iter().copied());
                }
            }
        }
        reached = next;
    }
    premises.iter().zip(keep).filter(|(_, k)| *k).map(|(p, _)| p).collect()
}

const CATALOG: &[u8] ='''
assert s.count(old) == 1
s = s.replace(old, new)
open(p, "w").write(s)
