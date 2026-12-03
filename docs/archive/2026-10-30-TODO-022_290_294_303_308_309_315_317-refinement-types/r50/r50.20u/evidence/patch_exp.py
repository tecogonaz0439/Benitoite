"""R50.20u の一時の計測の差分を写しに当てる（コミットしない）。"""
import sys
root = sys.argv[1]
p = root + "/crates/benitoite/tests/desugar_export/proof_queries.rs"
s = open(p).read()

def rep(old, new, count=1):
    global s
    assert s.count(old) == count, (old[:60], s.count(old))
    s = s.replace(old, new)

rep("const CATALOG: &[u8] =",
"""// R50.20u の一時の計測: 証明した応答の操作列を型のまま渡す置き場と、前提の絞り込み。
thread_local! {
    static R50U_LAST: std::cell::RefCell<Option<Vec<benitoite::proof::steps::Action>>> =
        const { std::cell::RefCell::new(None) };
}

fn r50u_vars(value: &Value, out: &mut BTreeSet<u64>) {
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
        _ => {}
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
            if !keep[i] && (v.is_empty() || !v.is_disjoint(&reached)) {
                keep[i] = true;
                next.extend(v.iter().copied());
            }
        }
        reached = next;
    }
    premises.iter().zip(keep).filter(|(_, k)| *k).map(|(p, _)| p).collect()
}

/// R50.20u の一時の計測: 応答を型つきの操作列から一つずつ書き出す。`R50U_DEDUP` があれば
/// 同じ内容の照会を一度だけ解く。
#[allow(dead_code)]
pub(super) fn answer_bytes(
    corpus: &[u8],
    builtins: &[u8],
    stdlib: &[u8],
    queries: &[u8],
    out: &mut dyn std::io::Write,
) -> Result<(), String> {
    let document = parse("queries", queries)?;
    exact(&document, &["version", "basis", "round", "queryRows"])?;
    version(&document, "queries", 1)?;
    let round = positive(field(&document, "round")?, "round")?;
    let basis = field(&document, "basis")?;
    let bundle = Bundle::read(basis, corpus, builtins, stdlib)?;
    let rows = array(field(&document, "queryRows")?)?;
    let dedup = std::env::var_os("R50U_DEDUP").is_some();
    let mut cache: HashMap<String, (Value, Option<Vec<benitoite::proof::steps::Action>>)> =
        HashMap::new();
    let mut keys = BTreeSet::new();
    let w = |out: &mut dyn std::io::Write, b: &[u8]| out.write_all(b).map_err(|e| e.to_string());
    let j = |v: &Value| serde_json::to_vec(v).map_err(|e| e.to_string());
    w(out, b"{\\"basis\\":")?;
    w(out, &j(basis)?)?;
    w(out, b",\\"queriesSha256\\":")?;
    w(out, &j(&Value::String(digest(queries)?))?)?;
    w(out, b",\\"responses\\":[")?;
    for (i, row) in rows.iter().enumerate() {
        let key = Key::read(row)?;
        let content = dedup.then(|| {
            ["premises", "goal", "sorts", "productionLimit", "comparisonLimit"]
                .iter()
                .map(|f| row.get(*f).map(Value::to_string).unwrap_or_default())
                .collect::<Vec<_>>()
                .join("|")
        });
        let cached = content.as_ref().and_then(|c| cache.get(c)).cloned();
        let (mut response, actions) = match cached {
            Some(hit) => {
                keys.insert(key.clone());
                hit
            }
            None => {
                let response = bundle.row(row, &key, &mut keys)?;
                let actions = R50U_LAST.with(|c| c.borrow_mut().take());
                if let Some(c) = content {
                    cache.insert(c, (response.clone(), actions.clone()));
                }
                (response, actions)
            }
        };
        if let Some(fields) = response.as_object_mut() {
            fields.insert("path".to_owned(), json!(key.path));
            fields.insert("index".to_owned(), json!(key.index));
            fields.insert("candidate".to_owned(), field(row, "candidate")?.clone());
        }
        if i > 0 {
            w(out, b",")?;
        }
        match actions {
            Some(actions) => {
                w(out, b"{\\"actions\\":[")?;
                for (k, action) in actions.iter().enumerate() {
                    if k > 0 {
                        w(out, b",")?;
                    }
                    w(out, &j(&certificate_json::action(action))?)?;
                }
                w(out, b"],")?;
                let body = j(&response)?;
                w(out, body.get(1..).unwrap_or_default())?;
            }
            None => w(out, &j(&response)?)?,
        }
    }
    w(out, format!("],\\"round\\":{round},\\"version\\":1}}").as_bytes())?;
    Ok(())
}

const CATALOG: &[u8] =""")

rep("""        let premises = array(field(row, "premises")?)?
            .iter()
            .map(|value| syntax.read_pred(value))""",
"""        let premises = r50u_slice(array(field(row, "premises")?)?, field(row, "goal")?)
            .into_iter()
            .map(|value| syntax.read_pred(value))""")

rep("""fn proved(certificate: Value, log: &ActionLog, used: u64) -> Value {
    let actions = log.actions.iter().map(certificate_json::action).collect();
    Value::Object(Map::from_iter([
        ("status".to_owned(), json!("proved")),
        ("reason".to_owned(), Value::Null),
        ("usedOperations".to_owned(), json!(used)),
        ("certificate".to_owned(), certificate),
        ("actions".to_owned(), Value::Array(actions)),
    ]))""",
"""fn proved(certificate: Value, log: &ActionLog, used: u64) -> Value {
    if std::env::var_os("R50U_TYPED").is_some() {
        R50U_LAST.with(|c| *c.borrow_mut() = Some(log.actions.clone()));
        return Value::Object(Map::from_iter([
            ("status".to_owned(), json!("proved")),
            ("reason".to_owned(), Value::Null),
            ("usedOperations".to_owned(), json!(used)),
            ("certificate".to_owned(), certificate),
        ]));
    }
    let actions = log.actions.iter().map(certificate_json::action).collect();
    Value::Object(Map::from_iter([
        ("status".to_owned(), json!("proved")),
        ("reason".to_owned(), Value::Null),
        ("usedOperations".to_owned(), json!(used)),
        ("certificate".to_owned(), certificate),
        ("actions".to_owned(), Value::Array(actions)),
    ]))""")
open(p, "w").write(s)

e = root + "/crates/benitoite/examples/answer_proof_queries.rs"
t = open(e).read()
old = """    let response = proof_queries::answer("""
new = """    if std::env::var_os("R50U_TYPED").is_some() {
        let file = fs::File::create(responses)
            .map_err(|error| format!("{}: {error}", Path::new(responses).display()))?;
        let mut out = std::io::BufWriter::new(file);
        proof_queries::answer_bytes(&read(corpus)?, &read(builtins)?, &read(stdlib)?, &read(queries)?, &mut out)?;
        return std::io::Write::flush(&mut out).map_err(|error| error.to_string());
    }
    let response = proof_queries::answer("""
assert t.count(old) == 1
open(e, "w").write(t.replace(old, new))
