import argparse
import json
from pathlib import Path
import re
import subprocess
import sys

p=argparse.ArgumentParser()
p.add_argument('directory',type=Path)
p.add_argument('executables',nargs=2,type=Path)
a=p.parse_args()
arguments=[str(a.directory/f'named-programs-{r}.json') for r in ('corpus','builtins','stdlib')]
source,=json.loads(Path(arguments[0]).read_text())['inputs']
group,name=source['group'],source['name']
for definition in source['definitions']:
    key,=re.findall(r'\((fn:[0-9]+)\)$',definition['name'])
    results=[]
    for side,exe in zip(('before','after'),a.executables):
        report=a.directory/f'{side}-{key}.json'
        try:
            result=subprocess.run([str(exe),*arguments,group,name,str(report),key],
                                  capture_output=True,text=True,timeout=160)
        except subprocess.TimeoutExpired:
            results.append(['timeLimit'])
            continue
        if report.is_file():
            doc=json.loads(report.read_text())
            assert (doc['group'],doc['input'],doc['definition'])==(group,name,key)
            assert (result.returncode==0)==(doc['result']=={'ok':True})
            results.append([result.returncode,doc['result']])
        else:
            assert result.returncode==2,result.stderr
            results.append([result.returncode,result.stderr.strip()])
    print(json.dumps([name,definition['name'],results],ensure_ascii=False),flush=True)
    if results[0][0]==0 and results[1][0] not in (0,'timeLimit'):
        print('受理の減少',name,definition['name'],flush=True)
        sys.exit(1)
