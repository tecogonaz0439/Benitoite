"""B2の規則の差、旧規則の系、計算・署名・text例の保持を照合する。"""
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


for file in ['Rules.lean', 'OpenSurface.lean']:
    before = operators(read(base, ROOT + 'Surface/' + file))
    after = operators(read(target, ROOT + 'Surface/' + file))
    expected = before.replace('o t b s ts lhs rhs', 'o t l u b s ts lhs rhs')
    expected = expected.replace('p t b s ts e0 r e ε', 'p t l b s ts e0 r e a ε')
    expected = expected.replace('.other lhs t ε', '.other lhs l ε').replace('.other rhs t ε', '.other rhs u ε')
    expected = expected.replace('[t, t]', '[l, u]').replace('.other e0 t ε', '.other e0 l ε')
    expected = expected.replace('[t]', '[l]').replace('r (t.shiftV 1 0)', 'r (a.shiftV 1 0)')
    expected = expected.replace('(.neg t e0) t ε', '(.neg t e0) a ε')
    annotation = 'Ty.AnnotationR D.core ks C Γ' if file.startswith('Open') else 'Ty.Annotation D.core C Γ'
    expected = expected.replace(annotation + ' t →', annotation + ' t → ' + annotation + ' a →')
    assert after == expected, file
    # The legacy corollaries must have exactly the former constructor's propositions.
    current = read(target, ROOT + 'Surface/' + file)
    old = re.sub(r'    /--[\s\S]*? -/\n', '', before)
    for rule, name in [('E_Binary', 'binary_legacy'), ('E_Neg', 'neg_legacy')]:
        old_statement = old.split('    | ' + rule + ' ', 1)[1].split('    | E_Neg ', 1)[0]
        old_statement = old_statement.split(' :', 1)[1].strip()
        new_statement = current.split('theorem HasTypeQ.' + name, 1)[1].split(' :', 1)[1].split(' := by', 1)[0].strip()
        assert old_statement == new_statement, (file, rule)
print('閉じた/開いた規則: l/u/aの分離と負号のaのAnnotationだけ。旧規則の系四件: 旧前提・結論と同一')

unchanged = ['Surface/Syntax', 'Surface/Desugar', 'Surface/Check', 'Surface/CheckOpen',
             'Surface/CheckNoRangeClauses', 'Surface/CheckGuide', 'Surface/CheckInfer', 'Surface/CheckOpenInfer',
             'Surface/CheckInferCertificates', 'Typing', 'MainTheorems', 'MainStatements', 'BuiltinResponse',
             'StandardModelSignatures', 'StandardOperatorPrecision', 'StandardOperatorPrecisionResponse',
             'StandardOperatorPrecisionModel', 'StandardOperatorPrecisionRanges']
hashes = {}
for name in unchanged:
    file = ROOT + name + '.lean'
    old, new = read(base, file), read(target, file)
    assert old == new, file
    hashes[file] = hashlib.sha256(new.encode()).hexdigest()
print('AST・脱糖・両checkerと推論の計算・核の型付け・主な言明・旧/精密署名と実δ: ファイル全体一致')
doc = 'docs/design/01-spec/01-12-core-calculus.md'
blocks = lambda s: re.findall(r'```text\n[\s\S]*?```', s)
assert blocks(read(base, doc)) == blocks(read(target, doc))
print('01-12の既存text例: 全24ブロック同一')
args.report.write_text(json.dumps({'base': base, 'target': target, 'generalizedRules': 4,
    'legacyCorollaries': 4, 'unchangedFiles': hashes, 'textExamples': len(blocks(read(target, doc)))},
    ensure_ascii=False, indent=2) + '\n')
