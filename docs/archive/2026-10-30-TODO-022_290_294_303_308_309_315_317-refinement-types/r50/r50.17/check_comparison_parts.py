"""通常・view の網羅性とプログラムの三入口を旧入口と分割で比べる。"""

import hashlib
from pathlib import Path
import subprocess
import sys

root = Path.cwd()
sys.path.insert(0, str(root / 'scripts/check'))
import formal_plan as p

coverage, k4, work = (Path(arg).resolve() for arg in sys.argv[1:])
bundle = work / 'bundle'
bundle.mkdir(parents=True)
bin_dir = root / 'formal/.lake/build/bin'
for stem, names, boundary in (('named-all', ['golden/integer','random/0'],1),
                              ('future', ['future/all-known/false','future/random/0'],1)):
    doc=p._read(coverage/(stem+'-corpus.json'))
    case={row['name']:row for row in doc['cases']}
    p._write(bundle/(stem+'-corpus.json'),dict(doc,cases=[case[n] for n in names],boundaryCases=boundary,randomCases=1))
for src, dst in [('corpus','corpus'),('builtins','builtins'),('stdlib','stdlib'),('coverage-program','coverage')]:
    (bundle/f'named-programs-{dst}.json').write_bytes((k4/f'{src}.json').read_bytes())

def out(args,cwd=root):
    return subprocess.check_output(args,text=True,cwd=cwd).strip()
lean=out(['lean','--version'],root/'formal')
tool_file = root/'formal/lean-toolchain'
tools=[dict(name='lean-toolchain',version=tool_file.read_text().strip(),sha256=p.digest(tool_file)),
       dict(name='lean',version=lean,sha256=p.digest(bin_dir/'coverageDiff'))]
tools.extend(dict(name=name,version=lean,sha256=p.digest(bin_dir/name)) for name in
             dict.fromkeys([*p._COMPARISON_TOOLS.values(), 'surfaceCheck', 'surfaceCheckAll']))
tools.append(dict(name='answer_proof_queries', version=out(['rustc', '--version']),
                  sha256=p.digest(p._solver_path())))
config=dict(exchangeVersions=p._DOCUMENT_VERSIONS,cargoFeatures=['formal-exchange'],leanArgs=['-M','12288'],
            seed=0,proofSteps=dict(value=100000,source='Rust default'),proofExchange=dict(maxRounds=2,proofMultiplier=10,source='C15'),timeoutSeconds=p._TIMEOUTS)
units=[]
for stage, keys in [('coverage',[('coverage','golden/integer'),('coverage','random/0')]),
                    ('coverage-views',[('coverage','future/all-known/false'),('coverage','future/random/0')]),
                    *((stage,[('golden','range')]) for stage in ('desugar','builtins','coverage-program'))]:
    for i, (g, inp) in enumerate(keys):
        key=dict(group=g,input=inp)
        units.append(dict(id=f'{stage}-{i:04}',stage=stage,first=i,last=i+1,keys=[key],
                          rowKeys=[dict(key,kind='program',name=None)],expected=[],dependsOn=[]))
key = dict(group='golden', input='range')
surface = dict(id='surface-all-0000', stage='surface-all', first=0, last=1, keys=[key],
               rowKeys=[dict(key, kind='program', name=None),
                        *(dict(key, kind='definition', name=f'fn:{index}') for index in range(43,50))],
               expected=[], dependsOn=[])
units.append(surface)
plan=dict(version=1,profile='local',base='83c1d864a5258451e63ce126e6e9685b9ef6cce8',head=out(['git','rev-parse','HEAD']),
          config=config,source=dict(changedPaths=out(['git','diff','--name-only','HEAD']).splitlines(),
            diffSha256=hashlib.sha256(subprocess.check_output(['git','diff','--binary','HEAD'])).hexdigest(),untracked=[]),
          tools=tools,artifacts=[],units=units)
plan_path=work/'plan.json'
p._write(plan_path,plan)

def run(*args):
    subprocess.run(['bash','scripts/check-formal.sh',*args],check=True, timeout=120)
prepared=work/'prepared'
attempts=work/'attempts'
merged=work/'merged'
run('prepare','--plan',plan_path,'--output',prepared)
plan_path=prepared/'execution-plan.json'
for unit in units:
    target=attempts/unit['id']
    run('run','--plan',plan_path,'--part',unit['id'],'--input',prepared/'bundle','--output',target)
    result=p._read(target/'part.json')
    assert all(row['comparison']=='matched' for row in result['rows'])
    expected_exits = [0,0,0,0] if unit is surface else [0]
    assert [x['exit']['code'] for x in result['commandExits']]==expected_exits
    if unit is surface:
        report = p._read(target/'surface-report.json')
        [row] = report['inputs']
        assert row['batch']['reused'] == 48 and row['batch']['additionalQueries'] == 0
        assert len(result['proofRuns']) == 8
run('merge','--plan',plan_path,'--input',prepared/'bundle','--results',attempts,'--output',merged)
run('verify','--plan',plan_path,'--output',merged)
assert p._read(merged/'results.json')['counts']['matched']==15
for stage, count in [('coverage',2),('coverage-views',2),('desugar',7),('builtins',1),('coverage-program',1)]:
    tool = p._COMPARISON_TOOLS[stage]
    sources=p._comparison_sources(stage,bundle,{x.name for x in bundle.iterdir()},config)
    args=[]
    for i,(doc,_,_) in enumerate(sources):
        source=work/f'old-{stage}-{i}.json'
        p._write(source,doc)
        args.append(source)
    report=work/f'old-{stage}-report.json'
    subprocess.run([bin_dir/tool,*args,report],check=True,timeout=60)
    raw=p._read(report)
    details=[p._read(attempts/u['id']/'input-0000/report.json') for u in units if u['stage']==stage]
    def matched(report):
        if stage=='builtins': return report['checkedInputs']
        if stage=='desugar': return report['golden']['definitions']['matched']
        return report['matched']
    assert matched(raw)==sum(map(matched,details))==count
print('native parts: 5 stages, 7 keys and exits; fixed old totals agree')
print('surface proof part: 8 rows; 48 answers reused; 4 child exits; all artifacts verified')
