"""開始版の実際の検査器・推論器を別の名前空間で型検査し、同じ入力の拒否を再現する。"""
from pathlib import Path
import hashlib, os, subprocess
repo=Path(__file__).resolve().parents[4]
base='f0beba10c'
root='formal/Benitoite/Release/Refinement/Surface/'
imports=['import Benitoite.Release.Refinement.Surface.CheckOperationRangeExamples']
bodies=[]
for name in ['CheckOpen','CheckOpenInfer']:
 source=subprocess.check_output(['git','show',base+':'+root+name+'.lean'],cwd=repo,text=True)
 imports.extend(line for line in source.splitlines() if line.startswith('import '))
 source='\n'.join(line for line in source.splitlines() if not line.startswith('import '))+'\n'
 full='Benitoite.Release.Refinement.Surface.'+name
 source=source.replace('namespace '+full+'\n','namespace '+full+'.Before\n')
 source=source.replace('end '+full+'\n','end '+full+'.Before\n')
 bodies.append(source)
proof=r'''
namespace Benitoite.Release.Refinement.Surface.BeforeClauseTop
noncomputable section
open Check CheckAdmissible CheckOperationRangeExamples.ClauseTopCoverage

def bodyResult (q : Check.Input) (rows : List Bool) (C : TypeCtx) (Γ : Ctx) (Φ : List Pred)
    (path : List Nat) (body : Block) (a : Ty) (e : Eff) : Check.Result Unit :=
  match (CheckOpenInfer.Before.inferBlockExpected q ⟨q.logicCertificates⟩ rows [] C Γ Φ (some a) .tail path body a e).toCheck with
  | .error err => .error err
  | .ok result =>
    let g := CheckFinite.guide q.formation.atoms result.guide
    if CheckOpen.Before.checkBlockAt q rows [] C Γ Φ (some a) .tail path body a e g then .ok ()
    else .error (Check.proofFailure path q.proofSteps g)

def bodyTel (q : Check.Input) (rows : List Bool) (C : TypeCtx)
    (Γ : Ctx) (Φ : List Pred) (path : List Nat) : Tel → Block → Check.Result Unit
  | .done a e, body => bodyResult q rows C Γ Φ path body a e
  | .param _ a rest, body => bodyTel q rows C (Γ.extend a) (Φ.map Pred.lift) path rest body

def checkBody (d : Def) : Check.Result Unit :=
  bodyTel (CheckOpenDeclarations.definitionInput input d) (telQ d.neffs d.toFunDecl.tel)
    d.tparams [] [] [1] d.toFunDecl.tel d.body

theorem before_closed_top_rejected :
    (checkBody (caller [] (.fixed .top) (readEffect (.fixed .top)) (clause (.rvar 0) 1))).toBool = false := by
  cbv

theorem before_open_top_rejected :
    (checkBody (caller [.path] (.rvar 0) (readEffect (.fixed .top)) (clause (.rvar 0) 1))).toBool = false := by
  cbv

-- 変更後の実際の入口が、同じ二入力を受理することも同じ検査で照合する。
example :
    CheckDeclarations.checkDef input [] (caller [] (.fixed .top) (readEffect (.fixed .top)) (clause (.rvar 0) 1)) = .ok () ∧
    CheckDeclarations.checkDef input [] (caller [.path] (.rvar 0) (readEffect (.fixed .top)) (clause (.rvar 0) 1)) = .ok () := top_checked
end
end Benitoite.Release.Refinement.Surface.BeforeClauseTop
'''
source='\n'.join(dict.fromkeys(imports))+'\n'+'\n'.join(bodies)+proof
print('基準: '+base+'。開始版の検査・推論本体を名前空間だけ変更し、同じ入力へ適用する',flush=True)
print('監査入力 bytes='+str(len(source.encode()))+' SHA-256='+hashlib.sha256(source.encode()).hexdigest(),flush=True)
path=Path(os.environ['LMR_CHECKPOINTS'])/'s18-before-input.lean'
path.write_text(source)
result=subprocess.run(['lake','env','lean','-M','12288',str(path)],cwd=repo/'formal')
print('開始版の拒否と修正後の受理の型検査: '+str(result.returncode),flush=True)
raise SystemExit(result.returncode)
