import argparse
from collections import Counter
from itertools import zip_longest
import json
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path.cwd()
sys.path[:0] = [str(ROOT/'scripts/check'), str(ROOT/'formal/tests')]
from interval_artifacts import input_rows
from p1_scope import outside_names, references, CATALOG

def key(row):
    return row['group'], row['name']

def shards(source, output):
    outside = outside_names(json.loads(CATALOG.read_text()))
    files = [source/f'named-programs-{role}.json' for role in ('corpus','builtins','stdlib')]
    headers = []
    for file in files:
        with file.open() as stream:
            prefix = stream.read(4096).split('"inputs":[', 1)[0]
            stream.seek(0, 2)
            stream.seek(max(0, stream.tell()-8192))
            suffix = stream.read().rsplit(']', 1)[1]
        # 末尾の文書識別子は inputs から独立している。
        headers.append(json.loads(prefix+'"inputs":[]'+suffix))
    groups = []
    inventory = []
    regular = []
    def flush():
        if regular:
            groups.append(regular[:])
            regular.clear()
    for rows in zip_longest(*(input_rows(path) for path in files)):
        item, builtins, standard = rows
        assert key(item) == key(builtins) == key(standard)
        names = sorted(outside & references(builtins, standard))
        reason = 'rust-excluded' if item['excluded'] else 'outside' if item['group']=='random' and names else None
        inventory.append([*key(item), reason, names])
        if reason:
            continue
        if names or len(item['definitions']) > 60 or '/packages/json-pure-' in item['name'] or item['group'] == 'random':
            flush()
            groups.append([rows])
        else:
            regular.append(rows)
            if len(regular) == 16:
                flush()
    flush()
    output.mkdir(parents=True, exist_ok=False)
    (output/'inventory.json').write_text(json.dumps(inventory))
    for number, rows in enumerate(groups):
        directory = output/f'{number:03}'
        directory.mkdir()
        for index, header in enumerate(headers):
            role = files[index].name
            doc = dict(header, inputs=[row[index] for row in rows])
            if index == 0:
                doc['annotations'] = dict(header['annotations'], tailMatch=[0,0])
            (directory/role).write_text(json.dumps(doc, ensure_ascii=False, separators=(',',':')))
        (directory/'keys.json').write_text(json.dumps([key(row[0]) for row in rows]))
    print(len(inventory), Counter((g,r) for g,n,r,ns in inventory),len(groups),flush=True)

def compare(directory, baseline, current):
    arguments = [str(directory/f'named-programs-{role}.json') for role in ('corpus','builtins','stdlib')]
    keys = json.loads((directory/'keys.json').read_text())
    results=[]
    for label, exe in [('before',baseline),('after',current)]:
        report=directory/f'{label}.json'
        report.unlink(missing_ok=True)
        run=subprocess.run([str(exe),*arguments,str(report)],capture_output=True,text=True,timeout=570)
        (directory/f'{label}.log').write_text(run.stdout+run.stderr)
        assert run.returncode in (0,1,2) and report.is_file(), (directory,run.returncode,run.stderr)
        detail=json.loads(report.read_text())
        if 'outcomes' not in detail:
            assert len(keys)==1 and run.returncode==2 and detail['counts']=={'preparationFailure':1},(keys,detail)
            results.append(dict(outcomes={},prepared=False,reason=detail['preparationErrors']))
            continue
        rejected={(x['group'],x['input']):x['reason'] for x in detail['preparationErrors']}
        rows={}
        for x in detail['outcomes']:
            k=(x['group'],x['input'],x['kind'],x['definition'])
            assert k not in rows,k
            rows[k]=x['category'] if (x.get('error') or {}).get('kind') != 'unknown' else 'unknown'
        assert ({k[:2] for k in rows}|set(rejected))==set(map(tuple,keys)), (directory,keys,rejected,rows.keys())
        results.append(dict(outcomes=rows,prepared=True,reason=rejected))
    first,second=results
    changed=[]
    for k in sorted(first['outcomes'].keys() | second['outcomes'].keys()):
        a,b=(d['outcomes'].get(k,'absent') for d in results)
        if a!=b: changed.append([*k,a,b])
    accepted = {'matched', 'q11'}
    regressions=[x for x in changed if x[-2] in accepted and x[-1] not in accepted]
    if regressions:
        print('受理の減少', json.dumps(regressions,ensure_ascii=False),flush=True)
    print(json.dumps(dict(shard=directory.name, keys=keys, changes=changed,
         reasons=[list(r['reason'].items()) if r['prepared'] else r['reason'] for r in results],
         counts=[dict(Counter(r['outcomes'].values())) for r in results]), ensure_ascii=False),flush=True)
    return bool(regressions)

if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('mode',choices=('shards','compare'))
    parser.add_argument('paths',nargs='+',type=Path)
    args=parser.parse_args()
    sys.exit(shards(*args.paths) if args.mode=='shards' else compare(*args.paths))
