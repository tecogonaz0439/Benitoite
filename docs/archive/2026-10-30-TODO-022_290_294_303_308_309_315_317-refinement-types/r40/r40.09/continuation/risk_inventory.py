"""字面による危険の候補と既に実行した CLI の結果を結び付ける。"""
import json,re
from collections import Counter
from inventory import OUT,candidates
rows=candidates()
checked=json.loads((OUT/'inventory.json').read_text())
by_source={(r['path'],r['line'],r['sha256']):r for r in checked['rows']}
risks=[]
for row in rows:
    source=row['source'];why=[]
    if 'Reference.new' in source:
        why.append('Reference and changed API in same snippet')
    if re.search(r'(?:Map|Set)\.(?:fromList|set|add)',source) and re.search(r'(?:List\.(?:length|append|map|filter|prepend|reverse)|Range\.(?:value|lengthMinimum|lengthMaximum|checkedLength|lengthValues|indexValue|indexValues)|String\.(?:characterCount|byteLength)|Bytes\.(?:length|fromList|toList))',source):
        why.append('key/element consumer and changed producer')
    if why:
        key=(row['path'],row['line'],row['sha256'])
        risks.append(by_source[key]|{'risks':why})
(OUT/'risk-candidates.json').write_text(json.dumps(risks,ensure_ascii=False,indent=2)+'\n')
print('candidates',len(risks),'categories',dict(Counter(r['category']for r in risks)))
print('CLI results',dict(Counter(r.get('exit','unexecuted')for r in risks)))
