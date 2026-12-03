import argparse
import ast
import re
import subprocess
from pathlib import Path
from collections import Counter
from urllib.parse import unquote

repo = Path.cwd()
d = Path(__file__).resolve().parents[2].relative_to(repo)
p = d / 'k10'
handling = d / 'reviews/RV-K10-plan-handling.md'
docs = sorted(p.glob('*.md')) + [handling]
base = '081aec16fa1853d08e8ec08ac7ea86f7a19c33ac'
review_head = 'ca0d3bd0123f4f719bb53d0604efd036ab8fedf0'
parser = argparse.ArgumentParser()
parser.add_argument('--check-scope', action='store_true',
                    help='処置の開始版と比較して今回の変更範囲も照合する')
args = parser.parse_args()
failures=[]
links=0
anchors=0
def slug(heading):
    return re.sub(r'[^\w -]', '', heading.lower()).replace(' ', '-')
for f in docs:
    s=f.read_text()
    for dest in re.findall(r'!?\[[^\]\n]+\]\(([^)\n ]+)\)',s):
        if re.match(r'\w+://',dest):
            continue
        path,_,anchor=unquote(dest).partition('#')
        if path.startswith(('/','~')) or '/docs/todo/' in path or re.search(r'(?:^|/)(work|private)/',path):
            failures.append((f.name,'invalid path',dest))
        links+=1
        q=(f.parent/path) if path else f
        if not q.exists():
            failures.append((f.name,'missing path',dest))
        elif anchor and q.is_file() and q.suffix=='.md':
            anchors+=1
            headings=re.findall(r'^#{1,6} (.*)$',q.read_text(),flags=re.M)
            if anchor not in {slug(h) for h in headings}:
                failures.append((f.name,'missing anchor',dest))
    if re.search(r'/Users/|/private/|\]\([^)]*docs/todo/|\b(private|work)/',s):
        failures.append((f.name,'disallowed dependency'))
    if any(l.rstrip()!=l for l in s.splitlines()):
        failures.append((f.name,'trailing whitespace'))
    if len(f.read_bytes()) >= 100_000:
        failures.append((f.name,'length'))
units=(p/'units.md').read_text()
slots=re.findall(r'^### (K10(?:-[LP])?\.\d+)　.*（(\d+)〜(\d+) 分）',units,re.M)
assert len(slots) == len({x[0] for x in slots}) == 13
assert sum(x[0].startswith('K10-L.') for x in slots) == 3
assert sum(x[0].startswith('K10-P.') for x in slots) == 1
totals = [sum(int(x[i]) for x in slots) for i in (1, 2)]
assert totals == [455, 735]
groups = [[slot for slot in slots if slot[0].startswith('K10-P.')],
          [slot for slot in slots if slot[0].startswith('K10-L.')]]
groups += [[slot for slot in slots if slot[0] in {f'K10.{i:02}' for i in nums}]
           for nums in (range(1, 5), range(5, 8), range(8, 10))]
visible = re.findall(r'^\| (?:K10-L 前の調査|[A-D] |計 \|).*?\| (\d+)〜(\d+) 分', units, re.M)
assert [tuple(map(int, t)) for t in visible] == [
    tuple(sum(int(slot[i]) for slot in group) for i in (1, 2)) for group in groups + [slots]
]
assert '13 単位' in units
assert len(re.findall(r'^\| [A-D] ', units, re.M)) == 4
assert 'K10-P.01 は群 A〜D の外に置く' in units
extra = (60, 120)
conditional = tuple(base_minutes + extra_minutes
                    for base_minutes, extra_minutes in zip(totals, extra))
assert conditional == (515, 855)
detail = (p / 'detail.md').read_text()
results = (p / 'results.md').read_text()
for doc in (detail, results, handling.read_text()):
    assert '455〜735 分' in doc
for doc in (detail, results, units):
    assert f'{extra[0]}〜{extra[1]} 分' in doc
for doc in (detail, results):
    assert f'{conditional[0]}〜{conditional[1]} 分' in doc
for doc in (detail, results, (p / 'checks.md').read_text()):
    assert '2 時間40分〜3 時間40分' in doc
obl=(p/'obligations.md').read_text()
deliver=Counter(line.split(' | ')[3] for line in obl.splitlines() if re.match(r'^\| H\d+ ',line))
assert deliver==Counter({'直す':1,'照合':27,'引用':3,'渡す':5})
assert len(re.findall(r'^\| O\d+ ',obl,re.M))==5
source = subprocess.check_output(['git', 'grep', '-n', 'K10', base, '--', str(d)],
                                 text=True).splitlines()
mentions = [line.split('\t') for line in (p / 'k10-mentions.tsv').read_text().splitlines()[1:]]
expected = [line.removeprefix(f'{base}:{d}/').split(':', 2)[:2] for line in source]
assert [row[:2] for row in mentions] == expected
assert len(mentions) == 549
assert len({row[0] for row in mentions}) == 152
assert Counter(row[2] for row in mentions) == {
    '申し送り・同じ事項の関連記録': 199,
    '証明書の鍵': 180,
    '比較・作業の分担の参照': 139,
    '段名の別用途・過去の記録': 31,
}
assert sum(1 for line in (p/'changed-files.tsv').open())-1==214
sig=(p/'signatures.md').read_text()
assert set(re.findall(r'^\d+\. \*\*(S\d+)\*\*',sig,re.M))=={f'S{i:02d}' for i in range(1,12)}
assert re.findall(r'^\| J-K10-(\d+) ', detail, re.M) == [str(i) for i in range(1, 11)]
assert '申し送り 36 件、段固有の義務 5 行' in results
initial, appendix = handling.read_text().split('\n## 処置の確認の軽 3 件\n', 1)
findings_pattern = r'^\| ((?:中|軽|情報)-\d+) '
findings = re.findall(findings_pattern, initial, re.M)
confirmation = re.findall(findings_pattern, appendix, re.M)
assert confirmation == ['軽-1', '軽-2', '軽-3']
assert findings == [
    f'{severity}-{i}' for severity, count in (('中', 4), ('軽', 6), ('情報', 2))
    for i in range(1, count + 1)
]
assert len(re.findall(r'^\| \d\d ', (p/'citation.md').read_text(),re.M))==14
assert len(re.findall(r'^\| `', (p/'changes.md').read_text(),re.M)) == 82
for f in sorted((p / 'tools').glob('*.py')):
    ast.parse(f.read_text(), filename=str(f))
if args.check_scope:
    assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip() == review_head
    changed = subprocess.check_output(['git', 'diff', '--name-only', review_head],
                                      text=True).splitlines()
    untracked = subprocess.check_output(['git', 'ls-files', '--others', '--exclude-standard'],
                                        text=True).splitlines()
    outside = [f for f in changed + untracked if not Path(f).is_relative_to(p)
               and Path(f) != handling]
    assert not outside, outside
    previous = subprocess.check_output(['git', 'show', f'{review_head}:{handling}'], text=True)
    assert handling.read_text().startswith(previous + '\n## 処置の確認の軽 3 件\n')
    print(f'scope: {len(changed)} tracked, {len(untracked)} untracked, outside={len(outside)}')
for row in failures: print(*row)
print(f'documents={len(docs)} links={links} anchors={anchors} units={len(slots)} mentions={len(mentions)} handoffs={sum(deliver.values())} obligations=5 questions=10 findings={len(findings)} confirmation={len(confirmation)} problems={len(failures)}')
raise SystemExit(bool(failures))
