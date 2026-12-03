from collections import Counter
import ast
from contextlib import redirect_stdout
import io
from pathlib import Path
import json
import re
import runpy
import subprocess
from unittest.mock import patch

d, = Path.cwd().glob('docs/*refinement-types')
draft = d/'r50'
files = sorted(draft.glob('*.md')) + [
    d/'reviews/RV-R50-plan-handling.md', draft/'replan-c/results.md',
    d/'reviews/RV-R50-replanC-handling.md',
]
def doc_key(path):
    return 'replan-c/results.md' if path.parent.name == 'replan-c' else path.name
texts = {doc_key(p): p.read_text() for p in files}
assert set(texts) == {'detail.md','units.md','signatures.md','checks.md','obligations.md','results.md',
                      'certificate-keys.md','comparison-readers.md','RV-R50-plan-handling.md',
                      'replan-c/results.md','RV-R50-replanC-handling.md'}
findings = ['重-1'] + [f'中-{n}' for n in range(1, 8)] + [f'軽-{n}' for n in range(1, 9)]
review = (d/'reviews/RV-R50-replanC.md').read_text()
assert re.findall(r'^### ((?:重|中|軽)-\d+) ', review, re.M) == findings
assert re.findall(r'^\| ((?:重|中|軽)-\d+) \|', texts['RV-R50-replanC-handling.md'], re.M) == findings
plan_rows = [line.split('|')[1:-1] for line in (d/'plan.md').read_text().splitlines() if re.match(r'^\| O\d{3} \|',line)]
plan = {r[0].strip() for r in plan_rows if 'R50' in r[3]}
got_obligation = re.findall(r'^\| (O\d{3}) \|', texts['obligations.md'], re.M)
assert len(plan_rows) == 170 and len(plan) == len(got_obligation) == len(set(got_obligation)) == 40
assert plan == set(got_obligation)
assert tuple(sum('R50' in r[i] for r in plan_rows) for i in range(6)) == (0,0,0,40,26,1)
lean_src = (d/'l70/stage-results.md').read_text().split('36行である',1)[1].split('## 旧の性質')[0]
sent = {int(m[1]) for m in re.finditer(r'^\| (\d+) \| ([^|]+) \|',lean_src,re.M) if 'R50' in m[2]}
assert len(sent) == 18
obligations = texts['obligations.md']
lean_rows = re.findall(r'^\| (\d+) \| (.*?) \| (.*?) \|$', obligations, re.M)
assert len(lean_rows) == 19 and {int(n) for n, _, _ in lean_rows} == sent|{36}

r40_source = (d/'r40/obligations.md').read_text().split('## R40 で R50 へ送った義務', 1)[1]
r40_sent = re.findall(r'^\| (.*?) \| .*? \| R50 \| .+ \|$', r40_source, re.M)
r40_rows = re.findall(r'^\| R40 義務「(.+)」 \| (.+) \|$', obligations, re.M)
assert len(r40_sent) == len(r40_rows) == len(set(r40_sent)) == 4
assert set(r40_sent) == {name for name, _ in r40_rows}

troot = Path('crates/benitoite/tests/desugar_export')
routing = json.loads((troot/'routing-manifest.json').read_text())
manifest = json.loads((troot/'exchange-manifest.json').read_text())
assert manifest['version'] == 1 and manifest['namedVersions']=={'corpus':16,'table':8,'coverage':8}
assert len(routing) == len(manifest['programs']) == 1792 and {r['version'] for r in routing} == {16}
assert Counter(r['group'] for r in routing) == {'golden':792,'random':1000}
excluded = (r['excluded'] for r in routing if r['excluded'])
def category(x):
    if x == 'external function':
        return 'external'
    if 'NoMainFile' in x:
        return 'entry'
    assert re.match(r'Some\(E\d+\)',x),x
    return 'diagnostic'
groups = Counter()
reasons = Counter()
for record in excluded:
    cats = set(map(category,record))
    assert len(cats)==1
    groups.update(cats)
    reasons.update(map(category,record))
assert groups == {'diagnostic':386,'external':30,'entry':3}
assert reasons == {'diagnostic':522,'external':30,'entry':3}
# 計画開始版の v17/v8 と R50-L.04a 後の読取条件をそれぞれ検査する。
start = '00791ee7dba488cbbb4e62226db243ab7a36b94a'
refined = 'formal/Benitoite/Exchange/Refined.lean'
version = 'formal/Benitoite/Exchange/Version.lean'
def git_text(revision, path):
    return subprocess.check_output(['git', 'show', f'{revision}:{path}'], text=True)
assert re.search(r'def corpusVersion : Nat := 17', git_text(start, refined))
assert re.search(r'let expected : Nat := if kind == "corpus" then 17 else 8', git_text(start, version))
# R50-L.06 の計画を入れた基準では Lean が18/9、Rust の書き手が17であった。
# この履歴と、確定した新版の契約を別々に検査する。
redesign_base = '67f9cbfff4e04a2f8aa21bbf4ca1cf8deae7cc5f'
assert re.search(r'def corpusVersion : Nat := 18', git_text(redesign_base, refined))
assert re.search(r'def sidecarVersion : Nat := 9', git_text(redesign_base, refined))
assert 'Refined.readVersion kind j' in git_text(redesign_base, version)
assert '"version":17' in git_text(redesign_base, str(troot/'named.rs'))
assert 'corpus=19, table=10, coverage=8' in texts['signatures.md']
assert len(re.findall(r'^\| \d+ \|',texts['detail.md'].split('### 3.1')[1].split('### 3.2')[0],re.M))==12
reader_rows = re.findall(r'^\| (\d+)(?:–(\d+))? \|',texts['detail.md'].split('### 3.2')[1].split('### 3.3')[0],re.M)
assert [i for a,b in reader_rows for i in range(int(a),int(b or a)+1)]==list(range(1,24))

unit_rows = re.findall(r'^\| (R50(?:-L)?\.\d{2}[a-z]*) \((\d+)–(\d+)分\)',texts['units.md'],re.M)
units = {uid:(int(a),int(b)) for uid,a,b in unit_rows}
assert len(unit_rows) == len(units)
# 設計で割り当てた42枠。Rust/台本は独立照合・本体採取・書き手・旧fixture・資源記録。
r06 = {'R50-L.06'+s for s in ['c','d','m','al','ao']}
all06 = ['R50-L.06'+s for s in 'abcdefghijklmnopqrstuvwxyz'] + ['R50-L.06a'+s for s in 'abcdefghijklmnop']
l06 = set(all06) - r06
assert set(uid for uid in units if uid.startswith('R50-L.06')) == set(all06)
assert all(30 <= units[uid][0] <= units[uid][1] <= 90 for uid in all06)
redesign = (draft/'r50-l.06/redesign.md').read_text()
redesign_rows = re.findall(r"^\| (R50-L\.06[a-z]+) \| (Lean|Rust・台本) \| .* \| (\d+)〜(\d+)分 \|$", redesign, re.M)
assert [uid for uid,_,_,_ in redesign_rows] == all06
for uid, owner, a, b in redesign_rows:
    assert (owner == 'Rust・台本') == (uid in r06)
    assert units[uid] == (int(a),int(b))
# 案 A の比較で数えた169ファイルを、基準の検索と主担当の表で独立に照合する。
affected = subprocess.check_output([
    'git', 'grep', '-l', '-E', r'ioResponse|releaseResponse|B\.delta|Step P B|Steps P B|StateTy P B',
    redesign_base, '--', 'formal/Benitoite/*.lean',
], text=True).splitlines()
expected_paths = {path.split(':formal/Benitoite/', 1)[1] for path in affected}
groups06 = re.findall(r'^## (R50-L\.06[a-z]+)\n\n((?:- `[^`]+`\n)+)',
                      (draft/'r50-l.06/resource-impact.md').read_text(), re.M)
paths06 = [path for _, body in groups06 for path in re.findall(r'^- `([^`]+)`', body, re.M)]
assert len(expected_paths) == len(paths06) == len(set(paths06)) == 169
assert set(paths06) == expected_paths and all(uid in l06 for uid, _ in groups06)
assert sum(uid.startswith('R50.') for uid in units) == 31
assert sum(uid.startswith('R50-L.') for uid in units) == 16 + 42
def totals(ids):
    out=[units[uid] for uid in ids]
    return tuple(map(sum,zip(*out)))
def fmt_pair(p):
    return f'{p[0]:,}〜{p[1]:,}'
spec = [('01 02 03','01 09 02'),('04 05 06','03 04 04a'),('07 09a 08 08b 08c 10 09 09b 11 09c','05 06 07a 07b 07'),
        ('12 13 14 15a 15','08a 08b 08 10'),('16a 16 16b 16c 17 18a 18','11'),('21 19 20','12')]
approved = [((125, 170), (160, 260)), ((125, 170), (145, 225)),
            ((415, 615), (210, 390)), ((215, 295), (240, 440)),
            ((290, 400), (40, 55)), ((70, 105), (30, 45))]
# 初稿の案 B と、レビュー処置で追加した作業の幅を分ける。
replan_increments = [((0, 0), (0, 0)), ((0, 0), (0, 0)), ((75, 145), (130, 220)),
                     ((10, 15), (10, 15)), ((65, 125), (15, 30)), ((10, 15), (10, 15))]
review_increments = [((0, 0), (0, 0)), ((0, 0), (0, 0)), ((125, 215), (110, 190)),
                     ((0, 0), (0, 0)), ((35, 60), (60, 105)), ((135, 225), (10, 15))]
def add(a, b):
    return tuple(x + y for x, y in zip(a, b))
assigned=[]
for g, (r, l), (old_r, old_l), (inc_r, inc_l), (rev_r, rev_l) in zip(
        'ABCDEF', spec, approved, replan_increments, review_increments):
    rs,ls = [['R50'+pre+'.'+uid for uid in ids.split()] for pre,ids in [('',r),('-L',l)]]
    expected_r, expected_l = add(add(old_r, inc_r), rev_r), add(add(old_l, inc_l), rev_l)
    if g == 'C':
        rs += sorted(r06)
        ls.remove('R50-L.06')
        ls += sorted(l06)
        # 旧75〜150分を除き、表に割り当てた5 Rust 枠と37 Lean 枠を加算する。
        expected_r = add(expected_r, (285,435))
        expected_l = add(add(expected_l, (-75,-150)), (1980,3210))
    assigned+=rs+ls
    a,b=totals(rs),totals(ls)
    assert f'| {g} | {fmt_pair(a)} | {fmt_pair(b)} | {fmt_pair(tuple(x+y for x,y in zip(a,b)))} |' in texts['units.md']
    assert (a,b)==(expected_r,expected_l), g
    assert f'| {g} | {fmt_pair(old_r)} | {fmt_pair(old_l)} |' in texts['RV-R50-plan-handling.md'].split('## 二回目')[1]
assert len(assigned)==len(set(assigned))==len(units) and set(assigned)==set(units)
assert totals(r06)==(285,435) and totals(l06)==(1980,3210)
# 組み直しの基準2865〜4560から旧枠を除き、新枠2265〜3645を加える。
assert totals(units)==add(add((2865,4560),(-75,-150)),(2265,3645))
assert totals(['R50.10','R50.11']) == (100,145)
assert texts['units.md'].index('| R50-L.01 (') < texts['units.md'].index('| R50-L.09 (') < texts['units.md'].index('| R50-L.02 (')
source_order = re.findall(r'^\| (R50(?:-L)?\.\d{2}[a-z]*) \(',texts['units.md'],re.M)
assert source_order.index('R50.07') < source_order.index('R50.09a') < source_order.index('R50.08')
assert source_order.index('R50.08c') < source_order.index('R50.10') < source_order.index('R50.09')
assert [uid for uid in source_order if uid in set(all06)] == all06
assert source_order.index('R50-L.06ap') < source_order.index('R50-L.07a')
# 版の切替が旧読者の撤去を待つ循環を防ぐ。受け入れは撤去後。
for unit, dependencies in {
    'R50.08': ['L.06b'], 'R50.08c': ['L.06h/m'],
    'R50-L.06al': ['R50.08c'], 'R50-L.06am': ['al'],
    'R50-L.06ap': ['an', 'ao', 'am'], 'R50-L.07a': ['L.06ap'],
}.items():
    line = next(line for line in texts['units.md'].splitlines() if line.startswith(f'| {unit} ('))
    assert all(dep in line.split('|')[-2] for dep in dependencies), unit
assert [uid for uid in source_order if uid.startswith('R50.09')] == [
    'R50.09a', 'R50.09', 'R50.09b', 'R50.09c']
assert source_order.index('R50.18') < source_order.index('R50.21') < source_order.index('R50.20')
assert [uid for uid in source_order if uid.startswith('R50-L.07')] == [
    'R50-L.07a', 'R50-L.07b', 'R50-L.07']

plan_assignments = re.findall(r'^\| (O\d{3}) \| (.*?) \| (.*?) \| .*? \|$', obligations, re.M)
assert [uid for uid, _, _ in plan_assignments] == got_obligation
for uid, assigned_units, completion in [*plan_assignments, *lean_rows]:
    assert completion.strip(), uid
    ids = re.findall(r'(?<!\w)(L)?\.(\d{2}[a-z]*)', assigned_units)
    assert ids and all('R50' + ('-L.' if lean else '.') + n in units for lean, n in ids), uid
    for lean, number, suffix in re.findall(r'(L)?\.(\d{2})[a-z]/([a-z])\b', assigned_units):
        assert 'R50' + ('-L.' if lean else '.') + number + suffix in units, uid
for name, assignment in r40_rows:
    unit_text, condition = assignment.split('。', 1)
    ids = re.findall(r'(?<!\w)(L)?\.(\d{2}[a-z]*)', unit_text)
    assert ids and all('R50' + ('-L.' if lean else '.') + n in units for lean, n in ids), name
    assert condition.strip(), name
unit03 = next(line for line in texts['units.md'].splitlines() if line.startswith('| R50.03 ('))
assert 'L.09' in unit03 and '再照合' in unit03
assert re.findall(r'^### C(\d+) ',texts['signatures.md'],re.M)==list(map(str,range(1,20)))
for doc in ('detail.md','RV-R50-plan-handling.md'):
    source = texts[doc].split('## 二回目')[1] if doc.startswith('RV-') else texts[doc]
    assert re.findall(r'^\| J50-(\d+) ',source,re.M)==list(map(str,range(1,18)))
assert re.findall(r'^\| ((?:重|中|軽)-\d+) ',texts['RV-R50-plan-handling.md'].split('## 二回目')[0],re.M)==['重-1']+[f'中-{i}' for i in range(1,8)]+[f'軽-{i}' for i in range(1,10)]
handling = texts['RV-R50-plan-handling.md'].split('## 二回目')[1]
assert re.findall(r'^\| (中-5 の残り|新-[中軽][0-9]+) ', handling,re.M) == (
    ['中-5 の残り']+[f'新-中{i}' for i in range(1,3)]+[f'新-軽{i}' for i in range(1,9)])
assert units['R50.16'] == (30,40)
assert totals(['R50.01','R50.17','R50.18a','R50.18']) == (265,395)
assert totals(uid for uid in units if uid.startswith('R50.') or uid in r06) == (1980,2990)
assert totals(uid for uid in units if uid.startswith('R50-L.') and uid not in r06) == (3075,5065)
def subtract(a,b):
    return tuple(x-y for x,y in zip(a,b))
outside = subtract(totals(units),(100,145))
# 外部 100〜145 分と了承済みの K10 配分 180〜240 分を控除する。
assert outside == (4955,7910)
unassigned = subtract(outside,(180,240))
assert unassigned == (4775,7670)
assert subtract((240,600),(180,240)) == (60,360)
assert not re.search(r'R50-L\.08c|L\.04a/\.08b/\.08c',texts['obligations.md']+handling)
unit_block = texts['units.md'].split('### O124〜O144 の完了条件')[1].split('## 4.')[0]
fixture = Path('crates/benitoite/tests/refinement_domains.rs').read_text()
fixture_rows = re.findall(r'^\| \.(?:16|16b|16c) O(\d+) \| `(\w+)` / `([^`]+)` \| `([^`]+)` / `(E\d+)`',unit_block,re.M)
assert [int(n) for n,*_ in fixture_rows] == list(range(124,145))
for n,fn,good,bad,code in fixture_rows:
    body=re.search(r'^fn '+fn+r'\(\) \{(.*?)(?=^fn |\Z)',fixture,re.M|re.S)[1]
    for case,expect in [(good,'Accept'),(bad,'Reject(C::'+code+')')]:
        assert re.search(r'"'+re.escape(case)+r'",\s*(?:r[#]*".*?"[#]*,\s*)Expect::'+re.escape(expect),body,re.S)
p1_block = texts['units.md'].split('### R50.15 の P1 固定入力')[1].split('### O118')[0]
p1_keys = re.findall(r'^\| `([^|]+?)` \|',p1_block,re.M)
assert len(p1_keys)==len(set(p1_keys))==13

index_text = texts['certificate-keys.md']
assert re.findall(r'^\| K(\d+) \|', index_text,re.M)==[f'{i:02d}' for i in range(1,28)]
# 群 B で推論のソースが動いたため、診断用の索引は群 A で照合した版から再生成する。
index_revision = 'db5e1e8509ccc00a08ae42bfaf8c1ddc11a5b88f'
surface = Path('formal/Benitoite/Release/Refinement/Surface')
read_text = Path.read_text
def read_index_source(path, *args, **kwargs):
    if path.parent == surface and path.suffix == '.lean':
        return git_text(index_revision, path.as_posix())
    return read_text(path, *args, **kwargs)
capture = io.StringIO()
with redirect_stdout(capture), patch.object(Path, 'read_text', read_index_source):
    generator = runpy.run_path(str(draft/'r50-key-index.py'))
generated = capture.getvalue()
mask = generator['mask_non_code']
slash = chr(92)
sample = '"child path 1" /- child path 2 /- nested -/ -/' + chr(10) + f"n' 'x' '{slash}'' child path 3"
masked = mask(sample)
assert masked.splitlines()[0].strip() == ''
assert masked.splitlines()[1].split() == ["n'", 'child', 'path', '3']
assert len(masked)==len(sample) and masked.index('child')==sample.rindex('child')
assert index_text.endswith(generated)
sources = re.findall(r'^\| `(\w+)\.lean` \| (\d+) \|',generated,re.M)
listed = dict()
for sec in generated.split('\n### ')[1:]:
    name = sec.splitlines()[0]
    coords=re.findall(r'^\| (\d+:\d+) \| `[^`]*` \| (?:T|\d{2}) \|',sec,re.M)
    assert len(coords)==len(set(coords))
    listed[name]=len(coords)
assert all(listed.get(name,0)==int(count) for (name,count) in sources)
# R50-L.09 の 1,150 件から、R50-L.09a の局所記法と補題で 36 件ずつ減り、証明書の補助で 8 件増えた。
assert sum(listed.values()) == 1086 and re.search(r'^\| 合計 \| 1086 \|',generated,re.M)
assert listed['CheckOpenArguments']==23 and listed['CheckArguments']==23
family_counts = Counter(re.findall(r'^\| \d+:\d+ \| `[^`]*` \| (T|\d{2}) \|',generated,re.M))
# T は両推論の補題で各 11 件、証明書の補題で差し引き 10 件増えた。
assert family_counts['T']==106 and family_counts['06']==3 and set(family_counts)=={f'{i:02d}' for i in range(1,28)}|{'T'}
assert generated.count('### ') == 15

expressions = (r'\bfilter(?:Map|_map)?\b', r'\bcontinue\b', r'\bgetD\b',
               r'\bunwrap_or(?:_else)?\b', r'\b_\s*=>')
inventory = texts['comparison-readers.md']
scan = re.findall(r'^\| `([^|]+?)` \| ([0-9]+) \| ([0-9]+) \| ([0-9]+) \| ([0-9]+) \| ([0-9]+) \| ([0-9]+) \|', inventory,re.M)
assert len(scan) == len({row[0] for row in scan}) == 20
def scan_counts(file):
    code = git_text('99fb3ec19', file.as_posix())
    def defaults():
        if file.suffix != '.py':
            return 0
        return len({x.lineno for x in ast.walk(ast.parse(code)) if isinstance(x, ast.Call)
                    and isinstance(x.func,ast.Attribute) and x.func.attr=='get'
                    and (len(x.args)>1 or any(k.arg=='default' for k in x.keywords))})
    lines = [sum(bool(re.search(pattern,line)) for line in code.splitlines()) for pattern in expressions]
    lines.insert(3,defaults())
    return lines
for path,*numbers in scan:
    assert scan_counts(Path(path))==list(map(int,numbers)),path
assert any(all(int(n)==0 for n in row[1:]) for row in scan)
at_cases=json.loads((troot/'at-entry/cases.json').read_text())
if isinstance(at_cases,dict):
    at_cases=at_cases['cases']
assert len(at_cases)==37 and sum('accepted' not in case for case in at_cases)==20

audit = texts['units.md'].split('### O118 の監査')[1].split('### O124〜O144')[0]
expression = audit.split('```regex\n',1)[1].split('\n```',1)[0]
positive_rows = [line for line in audit.splitlines() if line.startswith('| ') and '抽出しない対照' not in line]
positives = [token for line in positive_rows for token in re.findall(r'`([^`]+)`',line)]
negative_row = next(line for line in audit.splitlines() if line.startswith('| 抽出しない対照'))
negatives = re.findall(r'`([^`]+)`',negative_row)
found = subprocess.run(['grep','-nE',expression],input='\n'.join(positives+negatives)+'\n',
                       text=True,capture_output=True,check=True)
assert [int(line.split(':')[0]) for line in found.stdout.splitlines()]==list(range(1,len(positives)+1))
assert 'source:"R30.33"' not in texts['signatures.md']
domain_names = [re.sub(r'^o\d{3}_','',row[1]).replace('_','-') for row in fixture_rows]
assert len(set(domain_names))==len(fixture_rows)
assert not any(re.search(expression, f'{domain}-accept') for domain in domain_names)
assert not re.search(expression, 'entry-acceptance')
for name in ('check_named.py','exchange-manifest.json'):
    assert re.search(r'"obligation": "R10b', (troot/name).read_text())

anchor_count=0
link_count=0
for file in files:
    s = texts[doc_key(file)]
    # 鍵表の上限に R50-L.09 で増えた 8,715 B を加え、開始版と同じ余裕を残す。
    size_limit = 108715 if file.name == 'certificate-keys.md' else 100000
    assert s.endswith('\n') and len(s.encode())<size_limit, file.name
    assert not re.search(r'/Users/|/private/|docs/todo/|\bwork/|\bprivate/', s), file.name
    # 群 A・B の実績には実行機の識別名がある。計画と改訂案には機名を書かない。
    if file != draft/'results.md':
        assert not re.search(r'別機[A-C]', s), file.name
    columns=0
    for line in s.splitlines():
        assert line==line.rstrip(),(file.name,line)
        if line.startswith('|'):
            newcolumns=len(re.findall(r'(?<!\\)\|',line))
            assert columns in (0,newcolumns),(file.name,columns,newcolumns,line)
            columns=newcolumns
        else:
            columns=0
    for link in re.findall(r'\]\((?!https?://)([^)]+)\)',s):
        path,_,anchor=link.partition('#')
        target=(file.parent/path if path else file)
        assert target.is_file(),(file.name,link)
        link_count+=1
        if anchor:
            slugs={re.sub(r'[^\w\- ]','',x.lower()).replace(' ','-') for x in
                   re.findall(r'^#{1,6} (.*?)\s*$',target.read_text(),re.M)}
            assert anchor in slugs,(file.name,link)
            anchor_count+=1

print(f'Markdown {len(files)}, links={link_count}, anchors={anchor_count}, O=40, L70={len(lean_rows)}, R40={len(r40_rows)}, P1={len(p1_keys)}, '
      f'O124-O144={len(fixture_rows)} pairs, C=19, J50=17, K=27, Lean source occurrences={sum(listed.values())}, '
      f'T={family_counts["T"]}, K06={family_counts["06"]}')
print('routing', dict(groups), dict(reasons), 'Rust/Lean units',len(units),totals(units))

print('O118 ERE',len(positives),len(negatives),'comparison readers',len(scan),'non-external unassigned minutes',unassigned)
