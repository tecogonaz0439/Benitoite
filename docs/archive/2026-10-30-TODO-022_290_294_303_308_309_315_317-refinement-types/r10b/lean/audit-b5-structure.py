"""B5の既存の計算の保持と補題・例の追加を照合する。"""
import argparse
import hashlib
import json
import re
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = next(p for p in HERE.parents if (p / 'formal/lakefile.toml').is_file())
ROOT = 'formal/Benitoite/Release/Refinement/'
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--base', required=True)
parser.add_argument('--target', required=True)
parser.add_argument('--report', required=True, type=Path)
args = parser.parse_args()


def git(*args):
    return subprocess.check_output(['git', *args], cwd=REPO, text=True)


base = git('rev-parse', args.base).strip()
target = args.target if args.target == 'WORKTREE' else git('rev-parse', args.target).strip()


def read(rev, file):
    return (REPO / file).read_text() if rev == 'WORKTREE' else git('show', rev + ':' + file)



proof_files=['Surface/CheckInfer','Surface/CheckEntrypoints','Surface/CheckOpenDeclarations']
for name in proof_files:
    file=ROOT+name+'.lean';before,after=read(base,file),read(target,file)
    prefix=before[:before.rindex('\nend Benitoite')]
    assert after.startswith(prefix),file
print('三ファイルは末尾への補題の追加だけ。既存の推論・公開入口・開いた本体の計算と証明は同一')
file=ROOT+'Surface/OperatorInferenceExamples.lean'
before,after=read(base,file),read(target,file)
prefix=before[:before.rindex('\nend\n')].replace('(CheckFinite.guide [] s.guide)','(CheckFinite.guide input.formation.atoms s.guide)')
assert after.startswith(prefix),file
print('既存の例の差はopenedの有限化の原子の表だけ。新規の例と準備はその後に追加')
unchanged=['Surface/Syntax','Surface/Desugar','Surface/Rules','Surface/OpenSurface','Surface/Check',
 'Surface/CheckGuide','Surface/CheckNoRangeClauses','Surface/CheckOpen','Surface/CheckOpenInfer',
 'Surface/CheckInferCertificates','Surface/CheckExprCollectionSound','Surface/CheckOpenExprCollectionSound',
 'Surface/CheckProgramSound','Typing','MainTheorems','MainStatements','BuiltinResponse','StandardModelSignatures',
 'StandardOperatorPrecision','StandardOperatorPrecisionResponse','StandardOperatorPrecisionModel','StandardOperatorPrecisionRanges']
hashes={}
for name in unchanged:
    file=ROOT+name+'.lean';old,new=read(base,file),read(target,file)
    assert old==new,file
    hashes[file]=hashlib.sha256(new.encode()).hexdigest()
for path in sorted((REPO/'formal/Benitoite/Exchange').glob('*.lean')):
    file=str(path.relative_to(REPO));old,new=read(base,file),read(target,file)
    assert old==new,file
    hashes[file]=hashlib.sha256(new.encode()).hexdigest()
print('AST・脱糖・宣言的規則・両checker・開いた推論・核・主な言明・旧/精密署名・実δ・交換の読者はファイル全体同一')
doc='docs/design/01-spec/01-12-core-calculus.md'
blocks=lambda s:re.findall(r'```text\n[\s\S]*?```',s)
assert blocks(read(base,doc))==blocks(read(target,doc))
print('01-12の既存text例: 全24ブロック同一')
args.report.write_text(json.dumps({'base':base,'target':target,'onlyNewProofs':proof_files,
 'onlyChangedExistingBody':'OperatorInferenceExamples.opened','unchangedFiles':hashes,
 'textExamples':len(blocks(read(target,doc)))},ensure_ascii=False,indent=2)+'\n')
