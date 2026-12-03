"""#print axioms の全結果と許可した公理名を照合する。"""
from pathlib import Path
import argparse
import re
import sys

base = Path(__file__).parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--log', default='axioms.log', help='このディレクトリ内の段ごとの出力')
args = parser.parse_args()
source = (base / 'axioms.lean').read_text()
output = (base / args.log).read_text()
expected = re.findall(r'^#print axioms (\S+)', source, re.M)
results = re.findall(
    r"^'([^\n]+)' (?:depends on axioms:\s*\[([^\]]*)\]|does not depend on any axioms)",
    output, re.M,
)
actual = [name for name, _ in results]
allowed = {'propext', 'Classical.choice', 'Quot.sound'}
found = {axiom.strip() for _, axioms in results for axiom in axioms.split(',') if axiom.strip()}
print(f'印刷命令: {len(expected)}、結果: {len(actual)}')
print('依存公理: ' + ', '.join(sorted(found)))
if actual != expected:
    print('印刷結果の欠落・重複・順序不一致', file=sys.stderr)
    sys.exit(1)
if found - allowed:
    print('許可外の公理: ' + ', '.join(sorted(found - allowed)), file=sys.stderr)
    sys.exit(1)
print('判定: OK（全結果あり、依存は許可した3公理の範囲）')
