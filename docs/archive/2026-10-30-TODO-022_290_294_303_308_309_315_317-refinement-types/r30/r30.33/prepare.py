"""第5.2節のソースと拒否の独立した対照を用意する。期待は Lean の規則から固定する。"""
import json
from pathlib import Path
ROOT = Path('crates/benitoite/tests/desugar_export/at-entry')
cases = json.loads((ROOT / 'cases.json').read_text())[:20]

def add(name, source, lean, counterpart=None, mutation=None):
    (ROOT / (name + '.bnt')).write_text(source)
    row = dict(name=name, lean=lean, accepted=counterpart is None)
    if counterpart is not None:
        (ROOT / (name + '-counterpart.bnt')).write_text(counterpart)
        row.update(counterpart=name + '-counterpart.bnt', mutation=mutation, code='E0459' if name == 'legacy-relative' else 'E0519')
    cases.append(row)

base = (ROOT / 'based-projection.bnt').read_text()
# Lean: AtScopeState.transfer.widen / OpenScopeAccept.covers。
for name, src, dst in [('different-base', '{root}/a', '{cwd}/**'), ('reverse-widen', '{root}/**', '{root}/a')]:
    s = base.replace('{root}/a', src).replace('Scope.pathInValue(path: value)', 'bind wide: Scope.PathIn["'+dst+'"] <- Scope.widenPathIn(path: value)\n Scope.pathInValue(path: wide)')
    counterpart = s.replace('Scope.PathIn["'+dst+'"]', 'Scope.PathIn')
    target = {'based': {'base': 'cwd' if name == 'different-base' else 'root', 'pattern': {'tree': []} if name == 'different-base' else {'exact': ['a']}}}
    add(name, s, 'OpenScopeAccept.covers / AtScopeAccept.acceptAt', counterpart, {'replaceTop': target})
# Lean: AtScopeState.source? / ScopeState.lookup、別名を由来としない。
s = base.replace('Scope.pathInValue(path: value)', 'bind alias: Scope.PathIn["{root}/a"] <- value\n Scope.pathInValue(path: alias)')
# 同じ型のまま、accepted の元の成功値の参照を別名へ移す独立対照。
add('alias', s, 'AtScopeState.transfer.unknown / AtScopeAccept.source?', base, {'alias': True})
# Lean: AtScopeAccept.source?、保存した Result と成功値番号の一致。
s = base.replace('input: String)', 'input: String, other: Result[Scope.PathIn["{root}/a"], Scope.ScopeError])').replace('match checked with', 'match other with')
cp = s.replace('Scope.PathIn["{root}/a"]', 'Scope.PathIn')
add('success-mismatch', s, 'AtScopeState.checked? / AtScopeAccept.source_local', cp, {'replaceTop': {'based': {'base': 'root', 'pattern': {'exact': ['a']}}}})
s = '''import Benitoite.Unofficial.Scope
function sample(other: Scope.PathIn["{root}/a"]) -> String
 return Scope.pathInValue(path: other)
end function
'''
add('unknown', s, 'ScopeAccept.factFree / Required.unknown', s.replace('Scope.PathIn["{root}/a"]', 'Scope.PathIn'), {'replaceTop': {'based': {'base': 'root', 'pattern': {'exact': ['a']}}}})
# Lean: Plan.enter は捕捉した事実を忘れる。
s = base.replace('Scope.pathInValue(path: value)', 'invoke(action: lambda() -> String\n bind captured: Scope.PathIn["{root}/a"] <- value\n return Scope.pathInValue(path: captured)\n end lambda)') + '''function invoke(action: function() -> String) -> String
 return action()
end function
'''
cp = s.replace('pattern: "{root}/a"', 'pattern: pattern').replace('input: String)', 'input: String, pattern: String)').replace('Scope.PathIn["{root}/a"]', 'Scope.PathIn')
add('captured', s, 'AtScopeLower.Plan.enter / AtScopeAccept.source?', cp, {'replaceTop': {'based': {'base': 'root', 'pattern': {'exact': ['a']}}}})
clause = (ROOT / 'clause-variable.bnt').read_text()
add('clause-argument', clause.replace('Scope.pathInValue(path: value)', 'Scope.pathInValue(path: witness)'), 'AtScopeLower.Plan.enter / AtScopeAccept.source?', clause, {'clauseArgument': True})
# Lean: RangeIx.Covers、別の範囲変数と固定の非 Top への拡大を断る。
r = (ROOT / 'range-variable.bnt').read_text().replace('[range R: path]', '[range R: path, range S: path]')
for name, dest, ix in [('range-other','S',{'rvar':1}),('range-fixed','"/data/**"',{'fixed':{'path':{'tree':['data']}}})]:
    action = 'bind wide: Scope.PathIn['+dest+'] <- Scope.widenPathIn(path: value)\n Scope.pathInValue(path: wide)'
    s = r.replace('Scope.pathInValue(path: value)', action)
    cp = s.replace('Scope.PathIn['+dest+']', 'Scope.PathIn')
    add(name, s, 'OpenScopeAccept.covers / AtScopeAccept.acceptAt', cp, {'replaceTopIx': ix})
# Lean: ScopeLower の旧六規則。Top の旧動的形、非絶対形の拒否、旧拡大の由来、factFree。
legacy = base.replace('bases: Scope.PathBases, input: String', 'input: String, pattern: String').replace('Scope.checkPathInAt(bases: bases, pattern: "{root}/a", path: input)', 'Scope.checkPathIn(pattern: pattern, path: input)')
add('legacy-dynamic', legacy, 'ScopeLower.bindAction / ScopeAccept.factFree')
s = legacy.replace('pattern: pattern', 'pattern: "relative/**"')
add('legacy-relative', s, 'ScopeAccept.required / Range.parse', legacy, {'legacyRelative': True})
s = (ROOT / 'based-widen.bnt').read_text().replace('Scope.checkPathInAt(bases: bases, pattern: "{root}/a", path: input)', 'Scope.checkPathIn(pattern: "/data/a", path: input)').replace('{root}/**','/data/**')
add('legacy-widen', s, 'ScopeLower.bindAction / ScopeState.widen', s.replace('Scope.PathIn["/data/**"]','Scope.PathIn'), {'replaceTop': {'path': {'tree': ['data']}}})
s = legacy.replace('Scope.pathInValue(path: value)', '"${Scope.pathInValue(path: value)}"')
add('legacy-expression', s, 'ScopeLower.analyzeExpr / ScopeAccept.factFree')
(ROOT / 'cases.json').write_text(json.dumps(cases, ensure_ascii=False, indent=2)+'\n')
# Lean: AtScopeRun.actionCost/check は4、Ok は2。射影直前の6と超過後の5を比べる。
for name, body, whole, src, expected in [
    ('budget-at-limit',6,100,base,True),
    ('budget-past-limit',5,100,base,False),
    ('budget-whole-inner',100,4,(ROOT/'expression-lambda.bnt').read_text().replace(' return invoke(', ' bind outer <- Scope.checkPathInAt(bases: bases, pattern: "{root}/a", path: input)\n return invoke('),False),
]:
    add(name,src,'AtScopeLower.actionCost / Run.enter / Run.admit')
    cases[-1].update(limits={'body':{'operations':body,'items':100},'whole':{'operations':whole,'items':100}}, limitedExpected=expected)
(ROOT / 'cases.json').write_text(json.dumps(cases, ensure_ascii=False, indent=2)+'\n')

# Lean: ScopeLower の Request 系三規則。元の成功値の由来と旧拡大を保つ。
request = (ROOT.parent / 'range-sources/request-retained.bnt').read_text()
add('legacy-request', request, 'ScopeLower.checkRequest / requestValue / widenRequest')
(ROOT / 'cases.json').write_text(json.dumps(cases, ensure_ascii=False, indent=2)+'\n')
