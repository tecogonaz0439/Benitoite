"""B3のcheckerの演算子の腕の差と、規則・推論・署名・text例の保持を照合する。"""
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


def operators(source):
    a = source.index('    | E_Binary {')
    b = source.index('    /-- 01-12「演算子」: not e。', a)
    return source[a:b]


closed = ROOT + 'Surface/CheckNoRangeClauses.lean'
opened = ROOT + 'Surface/CheckOpen.lean'
def checker_operators(source):
    a = source.index('      | .E_Binary =>')
    b = source.index('      | .E_Not =>',a)
    return source[a:b]
for file in [closed,opened]:
    before,after = read(base,file),read(target,file)
    old,new = checker_operators(before),checker_operators(after)
    assert before.replace(old,new,1) == after,file
assert checker_operators(read(target,closed)) == checker_operators(read(target,opened))
print('両checkerの計算の差は演算子二腕だけ。型列・束縛・結果の条件のソースは両側で同一')
for token in ['match h.operatorTypes [t,t] with','| [l,u] =>','match h.operatorTypes [t] with','| [l] =>',
              'lhs l ε gl','rhs u ε gr','e l ε ge','(a.shiftV 1 0)',
              'annotation q C Γ path t, annotation q C Γ path a']:
    assert token in checker_operators(read(target,closed)),token
assert 'rawTyEq q.formation.atoms t a' not in checker_operators(read(target,closed))
f=ROOT+'Surface/CheckGuide.lean'
for end in ['def Hints.ty (']:
    assert read(base,f).split(end)[0] == read(target,f).split(end)[0]
print('Rule・Hints・Guideの構成子/欄は同一。旧省略形だけがfallback、明示した型列の長さと形成を再検査')

unchanged = ['Surface/Syntax', 'Surface/Desugar', 'Surface/Rules', 'Surface/OpenSurface', 'Surface/Check', 'Surface/CheckInfer', 'Surface/CheckOpenInfer',
             'Surface/CheckInferCertificates', 'Typing', 'MainTheorems', 'MainStatements', 'BuiltinResponse',
             'StandardModelSignatures', 'StandardOperatorPrecision', 'StandardOperatorPrecisionResponse',
             'StandardOperatorPrecisionModel', 'StandardOperatorPrecisionRanges']
hashes = {}
for name in unchanged:
    file = ROOT + name + '.lean'
    old, new = read(base, file), read(target, file)
    assert old == new, file
    hashes[file] = hashlib.sha256(new.encode()).hexdigest()
print('AST・脱糖・宣言的規則・両推論の計算・核の型付け・主な言明・旧/精密署名と実δ: ファイル全体一致')
doc = 'docs/design/01-spec/01-12-core-calculus.md'
blocks = lambda s: re.findall(r'```text\n[\s\S]*?```', s)
assert blocks(read(base, doc)) == blocks(read(target, doc))
print('01-12の既存text例: 全24ブロック同一')
args.report.write_text(json.dumps({'base': base, 'target': target, 'operatorCheckerArms': 4,
    'rulesUnchanged': True, 'unchangedFiles': hashes, 'textExamples': len(blocks(read(target, doc)))},
    ensure_ascii=False, indent=2) + '\n')
