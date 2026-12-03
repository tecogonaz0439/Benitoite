"""Compare the main statements and expanded trust definitions against explicit baselines."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
HERE=Path(__file__).resolve().parent
REPO=next(p for p in HERE.parents if (p/'formal/lakefile.toml').is_file())
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--base',required=True,action='append')
p.add_argument('--target',required=True)
p.add_argument('--report',required=True,type=Path)
a=p.parse_args()
def git(*args):return subprocess.check_output(['git',*args],cwd=REPO,text=True)
target=a.target if a.target=='WORKTREE' else git('rev-parse',a.target).strip()
def read(rev,f):return (REPO/f).read_text() if rev=='WORKTREE' else git('show',rev+':'+f)
FILES=['formal/Benitoite/Release/Assumptions.lean', 'formal/Benitoite/Release/Refinement/MainTheorems.lean', 'formal/Benitoite/Release/Refinement/MainStatements.lean', 'formal/Benitoite/Release/Refinement/ConstraintAssumptions.lean', 'formal/Benitoite/Release/Refinement/SubstitutionContracts.lean', 'formal/Benitoite/Release/Refinement/StandardModelApplication.lean', 'formal/Benitoite/Release/Refinement/Surface/Theorems.lean', 'formal/Benitoite/Release/Refinement/Surface/CheckProgramSound.lean', 'formal/Benitoite/Release/Refinement/Surface/CheckInput.lean', 'formal/Benitoite/Release/Refinement/Surface/CheckFormationBase.lean', 'formal/Benitoite/Release/Refinement/Surface/CheckDeclarationBase.lean', 'formal/Benitoite/Release/Refinement/Surface/CheckTablesBase.lean', 'formal/Benitoite/Release/Refinement/Surface/Check.lean', 'formal/Benitoite/Release/Refinement/Surface/Desugar.lean', 'formal/Benitoite/Release/Refinement/LinearSyntax.lean', 'formal/Benitoite/Release/Refinement/BuiltinResponse.lean', 'formal/Benitoite/Release/Refinement/Typing.lean', 'formal/Benitoite/Release/Refinement/ExternalResponse.lean']
rows=[]
for arg in a.base:
    base=git('rev-parse',arg).strip()
    same=[]
    for f in FILES:
        before,after=read(base,f),read(target,f)
        assert before==after,(base,f)
        same.append({'file':f,'sha256':hashlib.sha256(after.encode()).hexdigest()})
    rows.append({'base':base,'same':same,'changed_files':[]})
    print(base,': protected whole files unchanged',len(same))
a.report.write_text(json.dumps({'target':target,'baselines':rows},indent=2)+'\n')
