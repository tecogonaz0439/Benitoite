"""現行の全件書き出しから P1 の範囲を読み、旧バッチ入口で件数を採取する。"""

from pathlib import Path
import subprocess
import sys
from time import monotonic

root = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(root/'scripts/check'))
import formal_plan as plan
mode, source, destination = sys.argv[1:]
files = [Path(source)/f'named-programs-{role}.json' for role in ('corpus','builtins','stdlib')]
config = dict(exchangeVersions=plan._DOCUMENT_VERSIONS)
docs, indexes = plan._exchange_inputs(files, config)
scope = plan._scope(docs)
selected = []
excluded = []
for key in indexes[0]:
    names = scope(indexes[1][key], indexes[2][key])
    if names:
        excluded.append((key,names))
    else:
        selected.append(key)
assert len(selected)==808 and len(excluded)==1024
selected_outputs=[]
output=Path(destination).resolve()
assert root in output.parents
output.mkdir()
if mode == 'probe':
    chosen=selected[::10]
else:
    assert mode=='all'
    chosen=selected
annotations={kind:[0,0] for kind in docs[0]['annotations']}
for pair in chosen:
    for definition in indexes[0][pair]['definitions']:
        for kind, counts in definition['annotations'].items():
            assert kind in annotations and len(counts) == 2
            for i,v in enumerate(counts): annotations[kind][i]+=v
for i, (doc,idx) in enumerate(zip(docs,indexes)):
    name = output / files[i].name
    new_doc=dict(doc,inputs=[idx[key] for key in chosen])
    if i==0: new_doc['annotations']=annotations
    plan._write(name,new_doc)
    selected_outputs.append(name)
plan._write(output/'scope.json',dict(inputs=[dict(group=g,name=n) for g,n in chosen],
    outside=[dict(group=g,name=n,names=names) for (g,n),names in excluded]))
started=monotonic()
with (output/'surface.log').open('wb') as log:
    try:
        code=subprocess.run([root/'formal/.lake/build/bin/surfaceCheckAll',*selected_outputs,
            output/'report.json','--proof-steps','100000'],stdout=log,stderr=subprocess.STDOUT,timeout=600).returncode
        timed_out=False
    except subprocess.TimeoutExpired:
        code,timed_out=None,True
actual=dict(inputs=len(chosen),seconds=round(monotonic()-started,3),code=code,timedOut=timed_out,
            rawReport=(output/'report.json').is_file())
plan._write(output/'measurement.json',actual)
print(actual,flush=True)
if actual['rawReport']:
    observed=plan._read(output/'report.json')
    assert [(r['group'],r['input']) for r in observed['inputKeys']]==chosen
    print(observed['counts'],flush=True)

raise SystemExit(1 if timed_out else code)
