"""保存した全型のDAGを比較し、Httpの変更と主な言明の不変を監査する。"""
import argparse
import hashlib
import json
from pathlib import Path
import re

p = argparse.ArgumentParser()
for name in ('before', 'after', 'before_log', 'after_log'):
    p.add_argument(name, type=Path)
a = p.parse_args()
def index(path):
    result = {}
    decoder = json.JSONDecoder()
    for line in path.open():
        name, _ = decoder.raw_decode(line.split('"name":', 1)[1])
        result[name] = hashlib.sha256(line.encode()).hexdigest()
    return result
before, after = index(a.before), index(a.after)
changed = sorted(n for n in before.keys() & after.keys() if before[n] != after[n])
missing, added = sorted(before.keys()-after.keys()), sorted(after.keys()-before.keys())
def select(path, names):
    result = {}
    decoder = json.JSONDecoder()
    for line in path.open():
        name, _ = decoder.raw_decode(line.split('"name":', 1)[1])
        if name in names:
            result[name] = json.loads(line)
    return result
names = set(changed) | set(missing) | set(added)
old, new = select(a.before, names), select(a.after, names)
(a.after.parent / 'D4f-type-differences.json').write_text(json.dumps(
    {n: {'before': old.get(n), 'after': new.get(n)} for n in sorted(names)}, ensure_ascii=False)+'\n')
def norm(value):
    root, nodes = value
    cache = {}
    def go(i):
        if i in cache:
            return cache[i]
        tag, body = nodes[i]
        if tag == 'app':
            x = [tag, go(body[0]), go(body[1])]
        elif tag in ('lam', 'forall'):
            _, (t, (b, bi)) = body
            x = [tag, go(t), go(b), bi]
        elif tag == 'let':
            _, (t, (v, (b, nd))) = body
            x = [tag, go(t), go(v), go(b), nd]
        elif tag == 'proj':
            n, (j, b) = body
            x = [tag, n, j, go(b)]
        else:
            x = [tag, body]
        cache[i] = hashlib.sha256(json.dumps(x).encode()).hexdigest()
        return cache[i]
    return go(root)
binder, substantive = [], []
for name in changed:
    fields = [k for k in old[name] if k != 'name']
    if all(norm(old[name][k]) == norm(new[name][k]) for k in fields):
        binder.append(name)
    else:
        substantive.append(name)
def axioms(path):
    source = path.read_text()
    result = dict(re.findall(r"'([^']+)' depends on axioms: \[(.*?)\]", source, re.S))
    for name in re.findall(r"'([^']+)' does not depend on any axioms", source):
        result[name] = ''
    assert 'project axioms: []' in source
    return result
old_axioms, new_axioms = axioms(a.before_log), axioms(a.after_log)
assert old_axioms == new_axioms
for name, used in new_axioms.items():
    assert set(re.findall(r'[A-Za-z_.]+', used)) <= {'propext', 'Classical.choice', 'Quot.sound'}, name
protected = [n for n in before if n.endswith('Statement') or 'Assumptions.mk' in n
             or n.endswith('TargetAgreement') or 'TargetAgreement.mk' in n]
assert not (set(protected) & (set(changed) | set(missing)))
prefix = 'Benitoite.Release.Refinement.'
private = '_private.Benitoite.Release.Refinement.'
manual = [prefix+n for n in ('ModelHttp.io_typed', 'ModelHttp.send_response',
    'ScopedIOResponse.io_typed', 'ScopedIOResponse.response', 'ScopedIOResponse.sendIn')]
helpers = [private+'ScopedIOResponse.0.'+prefix+'ScopedIOResponse.'+n
           for n in ('payload_safe', 'reply_safe')]
equations = [prefix+n for n in ('ScopeDeclarations.base.eq_1', 'ScopeDeclarations.http.eq_1',
    'ScopeSignatures.sendIn.eq_1', 'ScopedIOResponse.ResultKind.type.eq_4')]
equations.append(private+'ModelHttpApplications.0.'+prefix+'ModelHttpApplications.result.eq_1')
simp = prefix+'ScopeDeclarations.program_wellFormed._simp_1_'
renumbered = [(simp+'10', simp+'11'), (simp+'11', simp+'12')]
for src, dst in renumbered:
    assert norm(old[src]['type']) == norm(new[dst]['type']), (src, dst)
assert set(substantive) == set(manual+helpers+equations+[simp+'11'])
assert missing == [simp+'10']
expected_binder = [prefix+'ModelHttp.io_exists', prefix+'ScopedIOResponse.io_exists']
expected_binder += [private+'ScopedIOResponse.0.'+prefix+'ScopedIOResponse.ResultKind.type.match_1.eq_'+str(i)
                    for i in range(1,5)]
assert set(binder) == set(expected_binder)
new_lemmas = [prefix+'ScopedIOResponse.HttpResponse.'+n for n in
              ('adequate', 'annotation', 'ground', 'rangesScoped', 'typed')]
new_lemmas += [prefix+'ScopedIOResponse.'+n for n in ('exists_response', 'hasResponse_of_http')]
new_lemmas += [private+'ScopedIOResponse.0.'+prefix+'ScopedIOResponse.HttpResponse.'+n
              for n in ('header_typed', 'headers_typed')]
new_generated = [prefix+'ScopeDeclarations.response.eq_1', prefix+'ScopedIOResponse.HttpResponse.header.eq_1',
    prefix+'ScopedIOResponse.ResultKind.Declarations.eq_1']
new_generated += [prefix+'ScopedIOResponse.hasResponse_of_http._simp_1_'+str(i) for i in (1,2)]
assert set(added) == set(new_lemmas+new_generated+[simp+'12'])
classification = {'http_response_statements': manual, 'private_response_helpers': helpers,
                  'definition_equations': equations, 'renumbered_identical_proofs': renumbered,
                  'new_response_lemmas': new_lemmas, 'new_generated_equations': new_generated}
result = {'before_count': len(before), 'after_count': len(after),
          'raw_identical': len(before)-len(changed)-len(missing), 'binder_names_only': binder,
          'substantive_changes': substantive, 'removed': missing, 'added': added,
          'protected_statement_and_trust_declarations': len(protected),
          'classification': classification, 'unclassified': [], 'main_axiom_comparisons': len(old_axioms), 'main_axiom_changes': [], 'project_axioms': []}
Path(__file__).with_suffix('.json').write_text(json.dumps(result, ensure_ascii=False, indent=2)+'\n')
print(json.dumps({k:v for k,v in result.items() if k not in ('binder_names_only', 'classification')}, ensure_ascii=False))
