"""実交換入口で、旧署名と精密名の偽の名乗りを対照する。"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import subprocess
import time

HERE = Path(__file__).resolve().parent
REPO = next(p for p in HERE.parents if (p / 'formal/lakefile.toml').is_file())
p = argparse.ArgumentParser(description=__doc__)
p.add_argument('--raw-dir', required=True, type=Path)
p.add_argument('--report', required=True, type=Path)
a = p.parse_args()
a.raw_dir.mkdir(parents=True, exist_ok=True)
fixture = REPO / 'formal/tests/named-exchange'
original = {n: json.loads((fixture / (n + '.json')).read_text()) for n in ['corpus','builtins','stdlib']}
base_hashes = {n: hashlib.sha256((fixture / (n + '.json')).read_bytes()).hexdigest() for n in original}
integer = {'base': {'name': 'Integer'}}
def addition(alias):
    data = copy.deepcopy(original)
    name = '%Integer.add.refined' if alias else '%Integer.add'
    data['corpus']['operators'].append({'op':'add','operand':integer,'name':name})
    row = {'name':name,'tparams':[],'neffs':0,'names':['left','right'],
        'params':[integer,integer],'ret':integer,'eff':[],'kind':'pure','opEff':None,
        'classConstraints':[],'unconvertibleTypes':[],'effParams':[],'tparamKinds':[],
        'rkinds':[],'shape':'untargeted'}
    data['builtins']['inputs'][0]['prims'].append(row)
    definition = data['corpus']['inputs'][0]['definitions'][12]['scope']['inScope']
    for side in ['surface','core']:
        definition[side]['header']['ret'] = integer
    returned = definition['surface']['body']['last']['expr']['returnE']
    returned['ret'] = integer
    returned['inner']['binary']['op'] = 'add'
    primitive = definition['core']['body']['letIn']['body']['letIn']['body']['app']['callee']['prim']
    primitive['name'], primitive['tys'] = name, []
    return data
def ordinary_operator(negate):
    data=addition(False)
    name='%Integer.negate' if negate else '%Integer.subtract'
    row=data['builtins']['inputs'][0]['prims'][-1]
    row['name']=name
    if negate:
        row['names'],row['params']=['value'],[integer]
    data['corpus']['operators'][-1]={'op':'neg' if negate else 'sub','operand':integer,'name':name}
    definition=data['corpus']['inputs'][0]['definitions'][12]['scope']['inScope']
    for side in ['surface','core']:
        definition[side]['header']['names']=['x']
        definition[side]['header']['params']=[integer]
    inner=definition['surface']['body']['last']['expr']['returnE']['inner']
    if negate:
        inner={'neg':{'operand':integer,'inner':{'local':{'index':0}}}}
        application={'app':{'callee':{'prim':{'name':name,'tys':[],'effs':[],'ranges':[]}},
                             'args':[{'var':{'index':0}}]}}
        body={'letIn':{'bound':{'ret':{'value':{'var':{'index':0}}}},'body':application}}
    else:
        inner['binary']['op']='sub'
        inner['binary']['lhs']={'local':{'index':0}}
        body=definition['core']['body']
        body['letIn']['bound']={'ret':{'value':{'var':{'index':0}}}}
        body['letIn']['body']['letIn']['body']['app']['callee']['prim']['name']=name
    definition['surface']['body']['last']['expr']['returnE']['inner']=inner
    definition['core']['body']=body
    return data
results = []
for case, data, expected in [('old-fixture', original, 0), ('old-addition', addition(False), 0),
                             ('old-subtraction-local', ordinary_operator(False), 0),
                             ('old-general-negation-local', ordinary_operator(True), 0),
                             ('refined-name-old-signature', addition(True), 2)]:
    directory = a.raw_dir / case
    directory.mkdir(parents=True, exist_ok=True)
    paths = []
    for name, value in data.items():
        path = directory / (name + '.json')
        path.write_text(json.dumps(value, ensure_ascii=False) + '\n')
        paths.append(path)
    report = directory / 'surface.json'
    start = time.monotonic()
    command = [str(REPO / 'formal/.lake/build/bin/surfaceCheck'), *map(str,paths),
               'golden','independent-named',str(report)]
    outcome = subprocess.run(command, capture_output=True, text=True, timeout=120)
    (directory/'stdout.log').write_text(outcome.stdout)
    (directory/'stderr.log').write_text(outcome.stderr)
    expected_reason = 'builtin signature disagrees with the standard table: [%Integer.add.refined]'
    assert outcome.returncode == expected, (case,outcome.returncode,outcome.stderr)
    if expected:
        assert expected_reason in outcome.stderr, outcome.stderr
        assert not report.exists(), 'preparation failure should precede typing report'
    else:
        assert json.loads(report.read_text())['result'] == {'ok':True}
    results.append({'name':case,'exit':outcome.returncode,'expected_exit':expected,
        'wall_seconds':round(time.monotonic()-start,3),
        'reason':expected_reason if expected else 'checkProgramAccepted success',
        'inputs':[{'file':x.name,'size':x.stat().st_size,'sha256':hashlib.sha256(x.read_bytes()).hexdigest()} for x in paths]})
    print(json.dumps(results[-1],ensure_ascii=False))
a.report.write_text(json.dumps({'fixture':'formal/tests/named-exchange','source_hashes':base_hashes,
    'cases':results,'expected_rejection':'referenced composed name is compared with the precise standard signature before typing'},ensure_ascii=False,indent=2)+'\n')
