"""追加した交換欄以外に独立入力の期待を変えていないことを検査する。"""
from pathlib import Path
import ast
import copy
import hashlib
import json
import subprocess
BASE = 'ff7c44cd172facd5d39ff30763145581d6d0fe4e'
counts = {}
def restore(value):
    if isinstance(value, list):
        for child in value: restore(child)
    elif isinstance(value, dict):
        for tag in ('opName','opDicts','methName','op','meth'):
            child = value.get(tag)
            if isinstance(child,dict) and 'name' in child and 'tys' in child:
                assert child.pop('ranges') == [], tag
                counts[tag] = counts.get(tag,0)+1
        if {'op','arity','ntys','body','dictCount','failureType'} <= value.keys():
            assert value.pop('nranges') == 0
            counts['nranges'] = counts.get('nranges',0)+1
        for child in value.values(): restore(child)
corpora = sorted(Path('formal/tests').glob('*-exchange/corpus.json'))
for path in corpora:
    value = json.loads(path.read_text())
    assert value['version'] == 17
    value['version'] = 16
    restore(value)
    old = json.loads(subprocess.check_output(['git','show',BASE+':'+str(path)]))
    assert old == value, str(path)
manifests = sorted(Path('formal/tests').glob('*-exchange/manifest.json'))
for path in manifests:
    value = json.loads(path.read_text())
    for name, expected in value.get('files',{}).items():
        assert hashlib.sha256((path.parent/name).read_bytes()).hexdigest() == expected, (str(path),name)
python = list(Path('formal/tests').rglob('*.py'))
for path in python: ast.parse(path.read_text(),filename=str(path))
result = {'base':BASE,'corpora':len(corpora),'restored_inputs_equal_to_base':True,
    'added_empty_or_zero_fields':counts,'manifests':len(manifests),'python_parsed':len(python)}
Path(__file__).with_suffix('.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
print(json.dumps(result,ensure_ascii=False))
