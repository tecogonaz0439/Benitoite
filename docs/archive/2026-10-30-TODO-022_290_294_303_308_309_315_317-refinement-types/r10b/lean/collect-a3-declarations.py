"""段A3の新規の定義・補題の言明と監査の対象を採取する。"""
from pathlib import Path
import re
HERE=Path(__file__).resolve().parent
REPO=next(p for p in HERE.parents if (p/'formal/lakefile.toml').is_file())
ROOT=REPO/'formal/Benitoite/Release/Refinement'
FILES=['ValueSlotSyntax','ValueSlotSound','ValueSlotStable','Surface/CheckOuterValues','Surface/CheckOuterValuesFree','Surface/CheckOuterValuesSound','Surface/OuterValueExamples','Surface/OuterValueCases']
def header(text,start):
    depth=0
    for i in range(start,len(text)-1):
        c=text[i]
        if c in '({[':depth+=1
        elif c in ')}]':depth-=1
        if text[i:i+2]==':=' and depth==0:return text[start:i].strip()
    raise ValueError('no declaration body')
records=['# 段A3の追加した定義・補題の言明','','開始版`f6708d194482150cb9ce4ead6659d793a9f5e106`にない名前を記す。旧は「なし」、新は以下の言明である。privateの補助は公開の読者の公理依存に含める。既存の変更はresults.mdの旧・新の表に記す。','']
p=HERE/'A3-axioms.lean';source=p.read_text();seen=set(re.findall(r'^#print axioms (\S+)',source,re.M))
for f in FILES:
    t=(ROOT/(f+'.lean')).read_text();records+=['## '+f+'.lean','']
    ns='Benitoite.Release.Refinement.'+('ValueSlot' if f.startswith('ValueSlot') else 'Surface.'+('CheckOuterValues' if f.startswith('Surface/CheckOuterValues') else f.split('/')[-1]))
    for m in re.finditer(r'^(?:  )?(?P<private>private )?(?:def|theorem|instance) (?P<name>[^\s({:]+)',t,re.M):
        records+=['```lean',header(t,m.start()),'```','']
        if m['private']:continue
        prefix=ns
        if f=='Surface/CheckOuterValuesSound' and m.start()>t.index('namespace Benitoite.Release.Refinement.ValueSlot'):prefix='Benitoite.Release.Refinement.ValueSlot'
        name=prefix+'.'+m['name']
        if name not in seen:source+='\n#print axioms '+name;seen.add(name)
records+=['## 既存ファイルに追加した内部補助','','旧はなし。公開の読者の公理依存で監査する。','']
for file,defs in [('PreparedLeafSyntax.lean',['slotPredicateDecidableEq']),('Surface/CheckInfer.lean',['closeCallResult']),('Surface/CheckOpenInfer.lean',['closeCallResult'])]:
    text=(ROOT/file).read_text()
    for name in defs:
        m=re.search(r'^private def '+name+r'(?=[ (])',text,re.M)
        records+=['### '+file+':'+name,'','```lean',header(text,m.start()),'```','']
name='Benitoite.Release.Refinement.instDecidableEqBuiltinLemma'
if name not in seen:source+='\n#print axioms '+name;seen.add(name)
p.write_text(source.rstrip()+'\n');(HERE/'A3-declarations.md').write_text('\n'.join(records))
print('公理監査の命令:',len(seen))
