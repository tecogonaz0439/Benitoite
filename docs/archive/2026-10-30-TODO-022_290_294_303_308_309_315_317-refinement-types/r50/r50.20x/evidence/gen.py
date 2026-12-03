"""R50.20x: 計測用の driver の Lean ファイルを作る。引数: <formal の根> <prof_tail.lean> <出力>"""
import re, sys
root, tail, out = sys.argv[1:4]
def body(path, old, new):
    t = open(f'{root}/{path}', encoding='utf-8').read()
    t = '\n'.join(l for l in t.split('\n') if not l.startswith('import '))
    t = t.replace(f'namespace {old}', f'namespace {new}').replace(f'end {old}', f'end {new}')
    return re.sub(r'(?m)^(\s*)private ', r'\1', t)
main = open(f'{root}/SurfaceCheck/Main.lean', encoding='utf-8').read()
imports = '\n'.join(l for l in main.split('\n') if l.startswith('import '))
mainb = '\n'.join(l for l in main.split('\n') if not l.startswith('import '))
old = """    let rechecked ← IO.ofExcept (ProofRecheck.run q prepared.accept prepared.materials.program basis rounds)
    ProofRecheck.writeTable certificates basis rechecked"""
new = """    let rechecked ← R50xProf.runIO q prepared.accept prepared.materials.program basis rounds
    if let some f ← IO.getEnv "R50X_PROF_OUT" then R50xProf.dump f
    R50xRecheck.writeTable certificates basis rechecked"""
assert old in mainb
mainb = mainb.replace(old, new)
parts = [imports,
         body('Benitoite/Exchange/ProofAnswerData.lean', 'Benitoite.Exchange.ProofAnswerData', 'Benitoite.Exchange.R50xData'),
         body('Benitoite/Exchange/ProofRecheck.lean', 'Benitoite.Exchange.ProofRecheck', 'Benitoite.Exchange.R50xRecheck'),
         open(tail, encoding='utf-8').read(), mainb]
open(out, 'w', encoding='utf-8').write('\n'.join(parts))
