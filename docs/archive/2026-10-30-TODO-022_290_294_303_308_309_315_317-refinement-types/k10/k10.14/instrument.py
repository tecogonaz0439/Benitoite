#!/usr/bin/env python3
"""採取用に展開した Rust の写しだけに、採用前後の対応を記録する処理を加える。"""

import argparse
from pathlib import Path


def once(text, old, new):
    if text.count(old) != 1:
        raise ValueError(f"expected one occurrence: {old}")
    return text.replace(old, new)


def context(text):
    old = "let Some((_, related)) = self.relation_type(&a, &term, limit) else {"
    text = once(text, old, old.replace("(_, related)", "(relation, related)"))
    old = "            // 閉じた型を記録した義務は"
    text = once(text, old, """            if std::env::var_os("BINDING_INVENTORY_TRACE").is_some() {
                let span = obligation.reason.span;
                eprintln!("binding-inventory {}", serde_json::json!({
                    "event":"slot", "call":call.0,"index":index,
                    "span":[span.file.0,span.start.0,span.end.0],
                    "term":format!("{term:?}"),"predicate":format!("{relation:?}"),
                    "type":format!("{:?}",self.solver.finalize(&related,self.decls.resolved)),
                    "base":format!("{a:?}"),"kind":format!("{:?}",obligation.reason.kind),
                }));
            }
""" + old)
    old = "            if Self::contains_relation(&a, &relation) {\n                continue;\n            }\n"
    binding_log = """            if std::env::var_os("BINDING_INVENTORY_TRACE").is_some() {
                let span = record.span;
                eprintln!("binding-inventory {}", serde_json::json!({
                    "event":"binding", "binding":binding.0,
                    "span":[span.file.0,span.start.0,span.end.0],
                    "term":format!("{term:?}"),"predicate":format!("{relation:?}"),
                    "type":format!("{related:?}"),"base":format!("{a:?}"),
                }));
            }
"""
    if "self.completed_value_relation(&a, &term, limit)" not in text:
        binding_log = binding_log.replace('format!("{related:?}")',
            'format!("{:?}",self.solver.finalize(&related,self.decls.resolved))')
    text = once(text, old, old + binding_log)
    text = once(text, '            let mut check_attempt = |outcome: &RefineOutcome, attempt| {\n',
        '''            let audit = std::env::var_os("BINDING_INVENTORY_TRACE").is_some();
            let mut check_attempt = |outcome: &RefineOutcome, attempt| {
                if audit {
                    let number = start.checked_add(outcomes.len());
                    eprintln!("binding-inventory {}", serde_json::json!({
                        "event":"attempt", "number":number,"owner":outcome.def.0,
                        "attempt":format!("{attempt:?}"),"from":format!("{:?}",outcome.from),
                        "context":outcome.ctx.iter().map(|entry| match entry {
                            OutCtxEntry::Binding{binding,ty} =>
                                serde_json::json!({"binding":binding.0,"type":format!("{ty:?}")}),
                            OutCtxEntry::Arg{call,index,ty} =>
                                serde_json::json!({"call":call.0,"index":index,"type":format!("{ty:?}")}),
                            OutCtxEntry::Fact(pred) =>
                                serde_json::json!({"fact":format!("{pred:?}")}),
                        }).collect::<Vec<_>>(),
                    }));
                }
''')
    text = once(text, "            let work = match recorder.finish(index) {",
        '''            if audit {
                eprintln!("binding-inventory {}", serde_json::json!({
                    "event":"result","number":index,"owner":def.0,
                    "accepted":matches!(verdict,RefineVerdict::Accepted{..}),"leaves":records.len(),
                }));
            }
            let work = match recorder.finish(index) {''')
    return text


def refine_check(text):
    old = "    let mut value_records = Vec::new();"
    text = once(text, old, '''    let audit = std::env::var_os("BINDING_INVENTORY_TRACE").is_some();
    if audit {
        eprintln!("binding-inventory {}", serde_json::json!({"event":"route","name":"value"}));
    }
''' + old)
    old = "    let mut type_records = Vec::new();"
    text = once(text, old, '''    if audit {
        eprintln!("binding-inventory {}", serde_json::json!({"event":"route","name":"type"}));
    }
''' + old)
    old = "    match chosen_route(value_verdict.as_ref(), &type_verdict) {"
    text = once(text, old, '''    let route = chosen_route(value_verdict.as_ref(), &type_verdict);
    if audit {
        eprintln!("binding-inventory {}", serde_json::json!({"event":"selected",
            "name":match route {Route::Value => "value", Route::Type => "type"},
            "accepted":matches!(type_verdict,RefineVerdict::Accepted{..}),
        }));
    }
    match route {''')
    old = "        return (verdict, value_records);"
    text = once(text, old, '''        if audit {
            eprintln!("binding-inventory {}", serde_json::json!({"event":"selected",
                "name":"value","accepted":true}));
        }
''' + old)
    old = "        match decide_leaf(query, adts, limit) {"
    text = once(text, old, '''        if std::env::var_os("BINDING_INVENTORY_TRACE").is_some() {
            eprintln!("binding-inventory {}", serde_json::json!({"event":"leaf","siteFrom":format!("{:?}",site.from),
                "premises":query.premises.iter().map(|p|format!("{p:?}")).collect::<Vec<_>>(),
                "goal":format!("{:?}",query.goal)}));
        }
''' + old)
    old = "        Ok(Some(query)) => match decide_leaf(query, adts, limit) {"
    text = once(text, old, '''        Ok(Some(query)) => {
            if std::env::var_os("BINDING_INVENTORY_TRACE").is_some() {
                eprintln!("binding-inventory {}", serde_json::json!({"event":"leaf","siteFrom":null,
                    "premises":query.premises.iter().map(|p|format!("{p:?}")).collect::<Vec<_>>(),
                    "goal":format!("{:?}",query.goal)}));
            }
            match decide_leaf(query, adts, limit) {''')
    old = "        // 値の項と行き先の頂上の篩が揃っている"
    # value_route の match だけを対象にする。
    start = text.index("fn value_route(")
    end = text.index(old, start)
    if not text[:end].endswith("        },\n"):
        raise ValueError("value_route: absent match end")
    return text[:end - len("        },\n")] + "            }\n        }\n" + text[end:]


def labelled(stem, text):
    # ゴールデンの複数の検査は並行する。採取は本体の区間とスレッドで分ける。
    if stem == "context":
        start = "        self.finish_slot_values(FIELD_RELATION_BUILD_LIMIT);"
        text = once(text, start, """        if std::env::var_os("BINDING_INVENTORY_TRACE").is_some() {
            let location = self.decls.resolved.bindings.get(def).and_then(|b| {
                let s = b.span?;
                let source = self.decls.sources.get(s.file)?;
                Some(serde_json::json!({"name":b.name, "source":source.name(),
                    "start":s.start.0, "end":s.end.0}))
            });
            eprintln!("binding-inventory {}", serde_json::json!({
                "event":"body-start","owner":def.0,"location":location,"limit":format!("{limit:?}"),
                "entry":self.decls.sources.iter().next().map(|(_, source)|source.name()),
            }));
        }
""" + start)
        end = "        self.decls.out.condition_work.extend(condition_work);"
        text = once(text, end, end + """
        if std::env::var_os("BINDING_INVENTORY_TRACE").is_some() {
            eprintln!("binding-inventory {}", serde_json::json!({"event":"body-end","owner":def.0}));
        }""")
        text = once(text, '"event":"result","number":index,"owner":def.0,',
            '''"event":"result","number":index,"owner":def.0,
                    "span":[outcome.reason.span.file.0,outcome.reason.span.start.0,outcome.reason.span.end.0],''')
    return text.replace('eprintln!("binding-inventory {}",',
        'eprintln!("binding-inventory-thread {:?} {}", std::thread::current().id(),')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("copy", type=Path)
    parser.add_argument("--label-bodies", action="store_true")
    args = parser.parse_args()
    if (args.copy / ".git").exists() or not args.copy.is_dir():
        raise ValueError("use an extracted archive, not a git worktree")
    root = args.copy / "crates/benitoite/src/typeck"
    changed = []
    for stem, change in (("context", context), ("refine_check", refine_check)):
        path = root / (stem + ".rs")
        text = change(path.read_text(encoding="utf-8"))
        if args.label_bodies:
            text = labelled(stem, text)
        changed.append((path, text))
    for path, new in changed:
        path.write_text(new, encoding="utf-8")


if __name__ == "__main__":
    main()
