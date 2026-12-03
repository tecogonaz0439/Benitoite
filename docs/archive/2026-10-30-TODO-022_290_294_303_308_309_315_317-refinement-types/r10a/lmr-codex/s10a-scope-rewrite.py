from pathlib import Path
import re,subprocess
p=Path('formal/Benitoite/Release/Refinement/Surface/OpenSurfaceScoped.lean')
s=subprocess.check_output(['git','show','6ffb5751d:'+str(p)],text=True)
start=s.index('set_option maxHeartbeats 400000 in\nmutual');end=s.index('\nend',start)+4
a=s[start:end]
pats=['.E_Literal _','.E_NegInt','.E_NegFloat','.E_NegDecimal _','.E_NegInteger8 _','.E_NegInteger16 _','.E_NegInteger32 _','.E_NegFloat32','.E_Unit']
a=a.replace('    | .E_Literal _ | .E_NegInt | .E_NegFloat | .E_NegDecimal _ | .E_NegInteger8 _ | .E_NegInteger16 _\n    | .E_NegInteger32 _ | .E_NegFloat32 | .E_Unit => trivial','\n'.join('    | '+pat+' => trivial' for pat in pats))
blocks={}
for m in re.finditer(r'  theorem (Has\w+Q)\.scoped',a):
 nex=re.search(r'\n  theorem |\nend',a[m.end():]);stop=m.end()+nex.start() if nex else len(a)
 blocks[m[1]]=a[m.start():stop]
sc=Path('formal/Benitoite/Release/Refinement/Surface/OpenSurface.lean').read_text();beg=sc.index('mutual\n  inductive HasTypeQ');mut=sc[beg:sc.index('\nend',beg)];mut=re.sub(r'/\-.*?\-/','',mut,flags=re.S)
ctors=[]
for m in re.finditer(r'^    \| (\w+) \{([^}]+)\} :\s*(.*?)(?=^    \||^  inductive|\Z)',mut,re.M|re.S):
 owner=re.findall(r'inductive (Has\w+Q)',mut[:m.start()])[-1]
 typ=m[3];depth=0;prev=0;parts=[]
 for i,c in enumerate(typ):
  if c in '([{':depth+=1
  elif c in ')]}':depth-=1
  elif c=='→' and depth==0:parts.append(typ[prev:i].strip());prev=i+1
 parts.append(typ[prev:].strip());ctors.append((owner,m[1],m[2].split(),parts[:-1]))
branches={}
for n,b in blocks.items():
 for m in re.finditer(r'^    \| \.(\w+)(.*?) =>(.*?)(?=^    \||\Z)',b,re.M|re.S):branches[(n,m[1])]=(m[2].strip(),m[3])
main=blocks['HasTypeQ'].split(' := by')[0]+' := by\n    exact HasTypeQ.rec\n      (motive_1 := fun ks op Q Δ C Γ Φ R p e a ε _ => ∀ {nr ne : Nat}, e.Scoped C.length ne Γ.length (nr := nr) → (desugarExpr op p e).SourceScoped nr C.length ne Γ.length)\n'
props=[('Δ C Γ Φ R es as ε','es.Scoped C.length ne Γ.length (nr := nr) → ∀ m ∈ desugarExprs op es, m.SourceScoped nr C.length ne Γ.length'),('Δ C Γ Φ R es a ε','True'),('Δ C Γ Φ R args as ε','args.Scoped C.length ne Γ.length (nr := nr) → ∀ m ∈ fixedComps op args, m.SourceScoped nr C.length ne Γ.length'),('Δ C Γ Φ R p arms a b ε','arms.Scoped C.length ne Γ.length (nr := nr) → scopedArms nr C.length ne Γ.length (desugarArms op p arms)'),('Δ C Γ Φ R εb cs t ε','cs.Scoped C.length ne Γ.length (nr := nr) → scopedClauses nr C.length ne Γ.length (desugarClauses op cs)'),('Δ C Γ Φ R p body a ε','body.Scoped C.length ne Γ.length (nr := nr) → (desugarBlock op p body).SourceScoped nr C.length ne Γ.length')]
for i,(args,prop) in enumerate(props,2):
 motive=prop if prop=='True' else '∀ {nr ne : Nat}, '+prop
 main+=f'      (motive_{i} := fun ks op Q {args} _ => {motive})\n'

for owner,name,implicit,prems in ctors:
 if owner=='HasEachQ':
  main+='      (fun {'+' '.join(implicit)+'} '+' '.join('_' for _ in range(len(prems)+sum(bool(re.match(r'Has(?:Type|Types|Each|Fixed|Arms|Clauses|Block)Q\b',x)) for x in prems)))+' => True.intro)\n';continue
 pat,body=branches[(owner,name)];pat=re.sub(r'\([^()]*?:=[^()]*?\)','',pat).split()
 assert len(pat)==len(prems),(owner,name,len(pat),len(prems),pat)
 ih=[];lookup={}
 for j,prem in enumerate(prems):
  if re.match(r'Has(?:Type|Types|Each|Fixed|Arms|Clauses|Block)Q\b',prem):
   if pat[j]=='_':pat[j]='hchild'+str(j)
   nm='ih_'+pat[j];ih.append(nm);lookup[pat[j]]=nm
 def replace(m):
  assert m[2] in lookup,(owner,name,m[2],lookup)
  return lookup[m[2]]+m[1]
 body=re.sub(r'Has\w+Q\.scoped((?: \([^()]*?:=[^()]*?\))*) (\w+)',replace,body)
 implicit=['op' if x=='opPrim' else 'builderOp' if x=='op' else x for x in implicit]
 main+='      (fun {'+' '.join(implicit)+'} '+' '.join(pat+ih)+' => by\n        intro nr ne hs\n'
 lines=body.strip('\n').splitlines()
 if lines:lines[0]='      '+lines[0].lstrip()
 main+='\n'.join('  '+line for line in lines)+')\n'
main+='      h hs\n'
block_sig=blocks['HasBlockQ'].split(' := by')[0].lstrip()
block_wrap=block_sig+' := by\n  simpa only [desugarExpr] using (HasTypeQ.scoped (nr := nr) (.E_Block h) hs)\n'
rest=[]
for n in ['HasTypesQ','HasFixedQ','HasArmsQ','HasClausesQ']:
 b=blocks[n];rest.append('\n'.join(line[2:] if line.startswith('  ') else line for line in b.splitlines()))
new='set_option maxHeartbeats 400000 in\n'+main.lstrip()+'\n'+block_wrap+'\n'+'\n\n'.join(rest)+'\n'
p.write_text(s[:start]+new+s[end:])
print('rewritten',len(ctors),'cases')
