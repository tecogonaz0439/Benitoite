"""段03の依存・移動・追加前提・写しの範囲を検査する。"""
from pathlib import Path
import re,subprocess
repo=Path(__file__).resolve().parents[4]
base='0c55a9d0f'
root=repo/'formal/Benitoite/Release/Refinement'

def old(path):
    return subprocess.check_output(['git','show',base+':'+str(path.relative_to(repo))],cwd=repo,text=True)

def signatures(source):
    result={}
    for m in re.finditer(r'(?m)^ *(?:(?:private|protected) )?theorem (\S+)',source):
        depth=0;pos=m.start()
        while pos<len(source):
            if source.startswith(':=',pos) and depth==0:break
            if source[pos] in '({[':depth+=1
            if source[pos] in ')}]':depth-=1
            pos+=1
        assert pos<len(source),m[1]
        result[m[1]]=source[m.start():pos].strip()
    return result

def norm(s):return re.sub(r'\s+',' ',s).strip()

for source,dest in [('RangeCommute.lean','RangeCommuteBase.lean'),('Surface/OpenRangeRename.lean','RangeValueShift.lean')]:
    before=old(root/source);after=(root/dest).read_text()
    assert before[before.index('namespace '):]==after[after.index('namespace '):],dest
    assert signatures(before)==signatures(after),dest
    print('移動の定義・全証明・署名が同一: '+source+' → '+dest+f' ({len(signatures(before))}定理)')

paths=subprocess.check_output(['git','diff','--name-only',base,'--','formal'],cwd=repo,text=True).splitlines()
changed=[]
for relative in paths:
    path=repo/relative
    if path.suffix!='.lean':continue
    before=signatures(old(path));after=signatures(path.read_text())
    if relative.endswith(('RangeCommute.lean','Surface/OpenRangeRename.lean')):continue
    assert set(before)==set(after),relative
    for name,new in after.items():
        previous=before[name]
        if norm(previous)==norm(new):continue
        stripped=re.sub(r'\s*\(hσranges : ∀ i, \([σν] i\)\.RangesScoped 0\)','',new)
        stripped=re.sub(r"\s*\(hranges : [\w']+\.RangesClosed\)",'',stripped)
        stripped=re.sub(r'\s*\(hranges : v\.RangesScoped 0\)','',stripped)
        assert norm(stripped)==norm(previous),(relative,name)
        changed.append((relative,name,previous,new))
print(f'既存の署名の変更: {len(changed)}件、追加は代入像・捕捉・閉包・値の範囲閉性だけ')

# 型付け・開始・状態・主な言明・旧埋め込みの入力と信頼条件を開始版に照合する。
fixed=['Typing.lean','ProgramTyping.lean','HandlerContracts.lean','ProgramWellFormed.lean',
 'MainStatements.lean','MainTheorems.lean','LegacyStateInputs.lean','LegacyStateTyping.lean',
 'LegacyEmbedding.lean','LegacyMethodEmbedding.lean','ConstraintAssumptions.lean',
 'BuiltinResponse.lean','SubstitutionContracts.lean','LegacyRangeClosure.lean',
 'MainEffects.lean','SurfaceMain.lean','Surface/Property1.lean','Surface/Rules.lean',
 'Surface/OpenSurface.lean','Surface/Theorems.lean','Surface/CheckProgramSound.lean',
 'StandardModelApplication.lean']
for relative in fixed:
    path=root/relative
    assert old(path)==path.read_text(),relative
print(f'開始版とファイル全体が同一: {len(fixed)}件（規則・主な言明・旧入力・信頼条件）')

# 新しい低いモジュールから一般の代入へ戻る経路を拒否する。
formal=repo/'formal'
graph={str(p.relative_to(formal).with_suffix('')).replace('/','.'):
 re.findall(r'^import (\S+)',p.read_text(),re.M) for p in formal.rglob('*.lean') if '.lake' not in p.parts}
for name in ['RangeValueShift','RangeCommuteBase','RangeScopedCode','ValueSubstRanges']:
    seen=set();todo=['Benitoite.Release.Refinement.'+name]
    while todo:
        m=todo.pop()
        if m in seen:continue
        seen.add(m);todo.extend(graph.get(m,[]))
    assert 'Benitoite.Release.Refinement.SubstTyping' not in seen,name
    assert not any('.Surface.' in m for m in seen),name
    print(f'下層のimport閉包: {name}: {len(seen)}、SubstTyping・表層moduleへの依存なし')

seen=set();todo=['Benitoite']
while todo:
    m=todo.pop()
    if m in seen:continue
    seen.add(m);todo.extend(graph.get(m,[]))
assert all('Benitoite.Release.Refinement.'+n in seen for n in ['RangeValueShift','RangeCommuteBase','ValueSubstRanges'])
print('新規3moduleは既定のBenitoiteのimport閉包内')

# 全17公開入口・10相互証明が全像の閉性を別前提として受ける。
ss=signatures((root/'SubstTyping.lean').read_text())
public=[n for n in ss if re.match(r'(HasType\w+Q|HasFailureClause|TelBodyTy)\.subst(?:_under_none)?$',n)]
private=[n for n in ss if n.startswith('subst_') and n in ['subst_value','subst_values','subst_each','subst_comp','subst_arms','subst_clauses','subst_failure','subst_telArgs','subst_telBody','subst_at_call']]
assert len(public)==17 and len(private)==10,(public,private)
assert all('(hσranges :' in ss[n] for n in public+private)
print('公開17入口・私用の相互証明10判断: 全像の範囲閉性の前提あり')

for relative in ['docs/design/01-spec/01-12-core-calculus.md','docs/design/07-quality/07-04-formal-semantics.md']:
    path=repo/relative
    textblocks=lambda s:re.findall(r'(?m)^```text\n(.*?)^```',s,re.S)
    assert textblocks(old(path))==textblocks(path.read_text()),relative
print('写し: text の例のブロックは開始版と同一')
copy=(repo/'docs/design/01-spec/01-12-core-calculus.md').read_text()
for name in ['HasTypeVQ.subst','HasTypeCQ.subst']:
    block=re.search(r'```lean\n(theorem '+re.escape(name)+r' .*?)\n```',copy,re.S)
    assert block and norm(block[1])==norm(ss[name]),name
print('01-12の値・計算の代入の写し: Leanの完全な署名と一致')

print('判定: OK')

# 完全な旧・新の言明を、結果から参照する別紙へ保存する。
out=['# 段03の言明の差\n\n基準: `'+base+'`。省略記法を使わず、変更した既存の全定理の署名を記す。結論は全件で同じである。\n']
for path,name,before,after in changed:
    out += ['\n## '+path.removeprefix('formal/Benitoite/Release/Refinement/')+': '+name+'\n',
      '\n旧:\n\n```lean\n'+before+'\n```\n\n新:\n\n```lean\n'+after+'\n```\n']
out += ['\n## 新規の補題\n\n旧には同名の補題は無い。\n']
for name,sig in signatures((root/'ValueSubstRanges.lean').read_text()).items():
    out+=['\n```lean\n'+sig+'\n```\n']
Path(__file__).with_name('s03-statements.md').write_text(''.join(out))
