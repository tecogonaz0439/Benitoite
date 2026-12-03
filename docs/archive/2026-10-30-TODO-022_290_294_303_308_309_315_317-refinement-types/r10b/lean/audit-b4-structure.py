"""B4の推論の演算子の腕と旧候補、規則・検査・署名・text例の保持を照合する。"""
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


import textwrap

def arm(source, start, stop):
    a=source.index(start)
    return source[a:source.index(stop,a)]

def top_definition(source,name,private=False):
    marker=('private ' if private else '')+'def '+name+' ('
    a=source.index(marker)
    boundary=re.search(r'^((?:private )?(?:def|theorem) |end )',source[a+len(marker):],re.M)
    return source[a:] if boundary is None else source[a:a+len(marker)+boundary.start()]

parts=[]
for name in ['CheckInfer','CheckOpenInfer']:
    file=ROOT+'Surface/'+name+'.lean'
    before,after=read(base,file),read(target,file)
    old_binary=arm(before,'      | .binary op t lhs rhs => do','      | .neg t e => do')
    old_neg=arm(before,'      | .neg t e => do','      | .not e => do')
    new_binary=arm(after,'      | .binary op t lhs rhs =>','      | .neg t e =>')
    new_neg=arm(after,'      | .neg t e =>','      | .not e => do')
    for old,new in [(old_binary,new_binary),(old_neg,new_neg)]:
        guard='          if certs.bindingMode == .ordinary || !certs.operatorRelations then do\n'
        assert guard in new
        legacy=new.split(guard,1)[1].split('          else do\n',1)[0]
        assert textwrap.dedent(old.split('=> do\n',1)[1]).strip() == textwrap.dedent(legacy).strip(),file
    boundary='private def inferExprCandidates (' if name=='CheckInfer' else 'private def inferBlockExpectedCandidates ('
    oldboundary='def inferExpr (' if name=='CheckInfer' else 'def inferBlockExpected ('
    prefix=before[:before.index(oldboundary)].replace(old_binary,new_binary,1).replace(old_neg,new_neg,1)
    assert prefix == after[:after.index(boundary)],file
    names=['inferExpr','inferBlock','inferBlockExpected'] if name=='CheckInfer' else ['inferBlockExpected']
    for d in names:
        expected=top_definition(before,d).replace('def '+d+' (','private def '+d+'Candidates (',1)
        assert expected.split('\n/--')[0].strip() == top_definition(after,d+'Candidates',True).split('\n/--')[0].strip(),(file,d)
    parts.append((new_binary,new_neg))
assert parts[0]==parts[1]
print('両推論器の差は演算子二腕と公開入口の候補だけ。旧腕・aの全候補の計算を保持し、新しい二腕のソースは両側同一')
unchanged=['Surface/Syntax','Surface/Desugar','Surface/Rules','Surface/OpenSurface','Surface/Check',
 'Surface/CheckGuide','Surface/CheckNoRangeClauses','Surface/CheckOpen',
 'Surface/CheckExprCollectionSound','Surface/CheckOpenExprCollectionSound',
 'Typing','MainTheorems','MainStatements','BuiltinResponse','StandardModelSignatures',
 'StandardOperatorPrecision','StandardOperatorPrecisionResponse','StandardOperatorPrecisionModel','StandardOperatorPrecisionRanges']
hashes={}
for name in unchanged:
    file=ROOT+name+'.lean';old,new=read(base,file),read(target,file)
    assert old==new,file
    hashes[file]=hashlib.sha256(new.encode()).hexdigest()
print('AST・脱糖・宣言的規則・両checkerと健全性・核・主な言明・旧/精密署名・実δはファイル全体一致')
doc='docs/design/01-spec/01-12-core-calculus.md'
blocks=lambda s:re.findall(r'```text\n[\s\S]*?```',s)
assert blocks(read(base,doc))==blocks(read(target,doc))
print('01-12の既存text例: 全24ブロック同一')
args.report.write_text(json.dumps({'base':base,'target':target,'identicalOperatorArms':True,
 'legacyOperatorArmsUnchanged':4,'candidateComputationsUnchanged':4,'unchangedFiles':hashes,
 'textExamples':len(blocks(read(target,doc)))},ensure_ascii=False,indent=2)+'\n')
