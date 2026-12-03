from pathlib import Path
import re, subprocess, json, hashlib, sys
repo=Path(__file__).resolve().parents[4]
record=Path(__file__).resolve().parent
base='02aab22dc'
root=Path('formal/Benitoite/Release/Refinement')
def old(p): return subprocess.check_output(['git','show',f'{base}:{p}'],cwd=repo,text=True)
def read(p): return (repo/p).read_text()
def declarations(src):
    ans={}
    pat=r'^\s*(?:@\[[^\]]*\]\s*)?((?:(?:private|protected|noncomputable|partial)\s+)*(?:theorem|def|abbrev|inductive|structure))\s+([\w.\u0080-\uffff]+)'
    for m in re.finditer(pat,src,re.M):
        pos=m.end();depth=0;quoted=False
        while pos<len(src):
            c=src[pos]
            if c=='"':quoted=not quoted
            if not quoted:
                if c in '({[':depth+=1
                elif c in ')}]':depth-=1
                if depth==0 and (src.startswith(':=',pos) or re.match(r'where\b',src[pos:]) or re.match(r'\n\s*\|',src[pos:])):break
            pos+=1
        ans[m[2]]=src[m.start():pos].strip()
    return ans

protected=['Typing','ProgramTyping','ProgramWellFormed','ProgramExtension','HandlerContracts','Admissible','TypeSubstContracts',
 'BuiltinResponse','ConstraintAssumptions','External','ExternalResponse','SubstitutionContracts','StateTyping','MainStatements',
 'MainEffects','HandlerGeneral','ClosureStateLeaves','MainProgress','MainStepSound','FiniteStepPreservation',
 'Surface/Rules','Surface/OpenSurface','Surface/Program','Surface/CheckFormation','Surface/CheckOpenFormation',
 'Surface/CheckOpenAdmissible','Surface/CheckGuide','Surface/CheckFinite','Surface/CheckInferCertificates','Surface/CheckInput',
 'Surface/CheckBuiltinSource','Surface/CheckSupport','Surface/CheckOpenInput']
for n in protected:
 p=root/(n+'.lean');assert read(p)==old(p),p
print(f'核の規則・開始・状態・保存・信頼条件・表層規則・Guide・共有形成等: {len(protected)}ファイル同一')
# 旧閉判断用の相互再帰を二重に定義せず移す。操作の非空パターン以外の振る舞いを保持。
p=root/'Surface/Check.lean'
expected=old(p).replace('checkClausesAt','checkClausesAt_no_ranges').replace('e@(.opName _ _ [])','e@(.opName _ _ _)').replace('e@(.opDicts _ _ ds names ps [])','e@(.opDicts _ _ ds names ps _)')
assert read(root/'Surface/CheckNoRangeClauses.lean')==expected,'旧相互再帰の移動'
print('CheckNoRangeClausesへの移動: 旧ソースと操作パターン2箇所・節の互換名だけの差')
for file,names in [('CheckProgramSound',['checkPreparedProgram_sound','checkProgram_sound']),
 ('CheckArguments',['head_sound','head_result_support']),('CheckOpenArguments',['head_sound','head_result_support']),
 ('CheckExprHeadSound',['op_step','opDicts_step']),('CheckOpenExprHeadSound',['op_step','opDicts_step'])]:
 p=root/'Surface'/(file+'.lean')
 for name in names:assert declarations(old(p))[name]==declarations(read(p))[name],(p,name)
print('主な二言明と操作の両頭の健全性・支持の署名: 同一')
changed=subprocess.check_output(['git','diff','--name-only',base,'--','formal'],cwd=repo,text=True).splitlines()
new=subprocess.check_output(['git','ls-files','--others','--exclude-standard','formal'],cwd=repo,text=True).splitlines()
files=sorted(set(changed+new));same=added=0;modified=[];removed=[];out=['# 段14の定義と補題の旧・新\n\n基準 `02aab22dc`。省略せずLeanの署名を収録する。CheckNoRangeClausesは旧Checkからの移動として比較する。\n']
for f in files:
 if not f.endswith('.lean'):continue
 p=Path(f)
 before=declarations(old(root/'Surface/Check.lean').replace('checkClausesAt','checkClausesAt_no_ranges')) if p.name=='CheckNoRangeClauses.lean' else ({} if f in new else declarations(old(p)))
 after=declarations(read(p)) if (repo/p).exists() else {}
 if p==root/'Surface/Check.lean':before={'checkClausesAt':declarations(old(p))['checkClausesAt']}
 for name in before.keys()-after.keys():
  removed.append([f,name]);out.append(f'\n## {f}: {name}（廃止又は互換名へ移動）\n\n旧:\n\n```lean\n{before[name]}\n```\n\n新: 対応と理由はs14-definitions.mdに記す。\n')
 for name,sig in after.items():
  th=bool(re.search(r'\btheorem\b',sig.split('\n')[0]))
  if name in before and sig==before[name]:same+=th
  else:
   if name in before and th:modified.append([f,name])
   if name not in before and th:added+=1
   out.append(f'\n## {f}: {name}\n\n旧:\n\n```lean\n{before.get(name,"-- 同名宣言なし。互換名への移動は定義差の表を参照") }\n```\n\n新:\n\n```lean\n{sig}\n```\n')
print(f'署名同一{same}、新規又は互換名の定理{added}、同名補助の署名差{len(modified)}、廃止又は互換名へ移動{len(removed)}')
print('同名補助の署名差:',json.dumps(modified,ensure_ascii=False))
# 帰納型の新規追加や主な結論の弱化を避け、変更した補助の範囲を固定。
expected=json.loads((record/'s14-expected-signature-changes.json').read_text())
assert sorted(modified)==sorted(expected),modified
for f,n in removed:
 assert Path(f).name in {'RangeCheckBoundary.lean','CheckCollectionSound.lean','CheckSound.lean','CheckSoundBase.lean'},(f,n)
assert not (repo/root/'Surface/RangeCheckBoundary.lean').exists()
assert 'range-binding clauses are not checked yet' not in read(root/'Surface/CheckOpenInfer.lean')
graph={str(p.relative_to(repo/'formal'))[:-5].replace('/','.'):re.findall(r'^import (\S+)',p.read_text(),re.M) for p in (repo/'formal').rglob('*.lean') if '.lake' not in p.parts}
seen=set();visiting=set()
def visit(m):
 assert m not in visiting,'循環: '+m
 if m in seen:return
 visiting.add(m)
 for x in graph.get(m,[]):visit(x)
 visiting.remove(m);seen.add(m)
for m in ['Benitoite','DesugarDiff.Main','BuiltinCheck.Main','CoverageDiff.Main','CoverageProgramDiff.Main','SurfaceCheck.Main','SurfaceCheck.All','IntervalDiff.Main']:visit(m)
initial=json.loads((record/'s14-imports.json').read_text())
for m in set(initial['direct'])|set(initial['downstream']):
 assert m in seen or m.endswith('.RangeCheckBoundary'),m
for f in new:assert f.removesuffix('.lean').removeprefix('formal/').replace('/','.') in seen,f
print(f'開始時の直接{len(initial["direct"])}・下流{len(initial["downstream"])}、新規モジュールは廃止1件を除き全て既定8入口内、import非循環')
for f in ['docs/design/01-spec/01-12-core-calculus.md','docs/design/07-quality/07-04-formal-semantics.md']:
 p=Path(f);assert re.findall(r'```text\n(.*?)```',read(p),re.S)==re.findall(r'```text\n(.*?)```',old(p),re.S),p
 for token in ['CheckClauseRanges','CheckRangeShift','checkClausesAt_no_ranges','有限','consRanges','checkProgram_sound']:
  assert token in read(p),(p,token)
 for text in ['両checkerは非空の列・正の束縛数を拒否する','現行の閉開の表層の型付けとcheckerは空列・束縛数0だけを受ける']:
  assert text not in read(p),(p,text)
print('写し: 範囲入力・有限支持・両節入口・旧閉判断の系、古い暫定拒否の撤去、text例の不変性を照合')
if '--write' in sys.argv:
 (record/'s14-statements.md').write_text(''.join(out))
 (record/'s14-changed-files.md').write_text('# 段14の形式化の変更ファイル\n\n'+''.join(f'- `{p}`'+('（削除）' if not (repo/p).exists() else '（新規）' if p in new else '')+'\n' for p in files))
 (record/'s14-final-manifest.json').write_text(json.dumps({p:({'bytes':(repo/p).stat().st_size,'sha256':hashlib.sha256((repo/p).read_bytes()).hexdigest()} if (repo/p).exists() else {'deleted':True}) for p in files},indent=2)+'\n')
print('判定: OK')
