"""B6の検査済みソース・控え・監査の件数・記録の整合を読み取りで照合する。"""
import argparse
import ast
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import re
import subprocess

HERE = Path(__file__).resolve().parent
REPO = next(p for p in HERE.parents if (p / 'formal/lakefile.toml').exists())
p = argparse.ArgumentParser(description=__doc__)
p.add_argument('--base', required=True)
p.add_argument('--checkpoints', required=True, type=Path)
p.add_argument('--report', required=True, type=Path)
a = p.parse_args()
def read(name): return json.loads((HERE / name).read_text())
def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def git(*args): return subprocess.check_output(['git', *args], cwd=REPO, text=True)
def links(source):
    source=re.sub(r'```[\s\S]*?```','',source)
    source=re.sub(r'`[^`\n]*`','',source)
    return re.findall(r'\]\(([^)]+)\)',source)
assert git('rev-parse', 'HEAD').strip() == a.base
signatures = read('B6-signatures.json')
assert signatures['base'] == a.base and signatures['target'] == 'WORKTREE'
assert signatures['mainTheorems'] == 10 and not signatures['holes'] and not signatures['newAxioms']
assert not signatures['changedStatements']
assert not signatures['addedStatements']
assert not signatures['definitions']['changed'] and not signatures['definitions']['added'] and not signatures['definitions']['removed']
for f, digest in signatures['protectedFiles'].items(): assert sha(REPO / f) == digest, f
fingerprints = read('B6-b-source-fingerprints.json')['files']
assert len(fingerprints) == 45 and sum(x['new_file'] for x in fingerprints) == 9
for f in fingerprints:
    path = REPO / f['path']
    assert path.stat().st_size == f['size'] and sha(path) == f['sha256'], f
for row in read('B6-checkpoints.json'):
    path = a.checkpoints / row['name']
    assert path.stat().st_size == row['size'] and sha(path) == row['sha256'], row
assert 'import Benitoite.Release.Refinement.Surface.OperatorInferenceExamples' in (REPO/'formal/Benitoite.lean').read_text()
axioms = read('B6-axiom-dependencies.json')
assert axioms['expected'] == axioms['actual'] == 1148
assert {x for xs in axioms['dependencies'].values() for x in xs} <= set(axioms['allowed'])
accepted, completed = read('B6-acceptance.json'), read('B6-completed-acceptance.json')
assert (accepted['total'], accepted['accepted'], accepted['lost_acceptance']) == (8, 7, 0)
assert (completed['total'], completed['lostAcceptance'], completed['changedTypes']) == (7, 0, 1)
fresh = accepted['binary_freshness']
assert (REPO/'formal/.lake/build/bin/surfaceCheck').stat().st_mtime_ns == fresh['binary_mtime_ns']
sources = [p for p in (REPO/'formal').rglob('*.lean') if '.lake' not in p.parts]
sources += [REPO/'formal'/n for n in ['lakefile.toml','lake-manifest.json','lean-toolchain']]
assert max(p.stat().st_mtime_ns for p in sources) == fresh['latest_source_mtime_ns'] <= fresh['binary_mtime_ns']
for c in read('B6-command-evidence.json')['commands']:
    path = a.checkpoints / c['log']
    assert path.stat().st_size == c['size'] and sha(path) == c['sha256'], c['log']
    if 'wall_seconds' in c:
        assert c['wall_seconds'] < 2400, c['log']
        assert not c['timeout'], c['log']
for f in HERE.glob('B6*.py'): ast.parse(f.read_text())
for f in [HERE/'audit-b4-signatures.py', HERE/'audit-b4-structure.py', HERE/'audit_definitions.py']: ast.parse(f.read_text())
paths = [REPO/x for x in git('diff','--name-only',a.base).splitlines() + git('ls-files','--others','--exclude-standard').splitlines()]
allowed_docs = {'docs/design/01-spec/01-12-core-calculus.md','docs/design/07-quality/07-04-formal-semantics.md'}
for f in paths:
    rel = str(f.relative_to(REPO))
    assert rel.startswith('formal/') or f.is_relative_to(HERE) or rel in allowed_docs, rel
    if f.is_relative_to(HERE) and f.name.startswith('B6'):
        assert f.stat().st_size <= 200000, f
        assert ('/' + 'Users' + '/') not in f.read_text(), f
        if f.suffix == '.md':
            for link in links(f.read_text()):
                if not link.startswith(('http:','https:','#')):
                    assert (f.parent/link.split('#')[0]).exists(), (f,link)
for link in links((HERE/'results.md').read_text().split('\n## 段 B6\n')[1]):
    assert (HERE/link.split('#')[0]).exists(),link
subprocess.run(['git','diff','--check'], cwd=REPO, check=True)
for file in git('ls-files','--others','--exclude-standard').splitlines():
    result=subprocess.run(['git','diff','--no-index','--check','--','/dev/null',file], cwd=REPO, capture_output=True,text=True)
    assert not result.stdout and not result.stderr,(file,result.stdout,result.stderr)
assert not git('diff','--name-only',a.base,'--','formal').strip()
b=read('B6-b-signatures.json')
assert b['base']=='e3bf81110aedd8634f6fea71429ee57a35012865'
assert b['unchangedStatements']==18206 and len(b['changedStatements'])==2 and len(b['addedStatements'])==188
assert len(b['definitions']['changed'])==18 and len(b['definitions']['added'])==185
raw=a.checkpoints/b['details']['name']
assert raw.stat().st_size==b['details']['size'] and sha(raw)==b['details']['sha256']
for row in read('B6-main-baselines.json')['baselines']:
    assert len(row['same'])==18 and not row['changed_files']
    for f in row['same']: assert sha(REPO/f['file'])==f['sha256']
assert len(read('B6-b-structure.json')['changedConstructors'])==4
full=read('B6-full-comparison.json')
assert (full['exit'],full['failed_test'],full['wall_seconds'],full['full_success'])==(101,'export_desugar_corpus',116.091,False)
assert len(full['not_reached'])==12
assert all(x['mismatched']==0 and x['fuelExhausted']==0 for x in full['coverage'])
archive=a.checkpoints/full['partial_output_archive']['name']
assert archive.stat().st_size==full['partial_output_archive']['size'] and sha(archive)==full['partial_output_archive']['sha256']
assert read('B6-preflight.json')['free_bytes_before_full']>=25000000000
controls=read('B6-exchange-controls.json')['cases']
assert len(controls)==5 and all(c['exit']==c['expected_exit'] for c in controls)
assert [c['exit'] for c in controls]==[0,0,0,0,2]
assert '署名不一致' in (HERE/'B6-exchange-failure.md').read_text() or '署名との不一致' in (HERE/'B6-exchange-failure.md').read_text()
now=datetime.now(timezone.utc)
report={'base':a.base,'target':'WORKTREE','validation_time_utc':now.isoformat(),
 'elapsed_seconds':int((now-datetime(2026,11,14,22,59,29,tzinfo=timezone.utc)).total_seconds()),
 'unchanged_statements':signatures['unchangedStatements'],'changed_example_statements':0,
 'private_statements':signatures['privateStatements'],'changed_bodies':0,'added_items':0,
 'axiom_targets':1148,'formal_files_changed_in_B6':0,'formal_files_changed_in_b':45,'accepted':7,'lost_acceptance':0,
 'completed_accepted':7,'completed_lost_acceptance':0,'binary_freshness':'OK',
 'protected_files_and_source_hashes':'OK','checkpoints_and_command_logs':'OK','imports_and_scope':'OK',
 'python_syntax':'OK','record_size_and_paths':'OK','links':'OK','whitespace_including_untracked':'OK','G8':'NOT SATISFIED: Rust export failed','B6_completion':'incomplete','b_acceptance':'pending'}
a.report.write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
print(json.dumps(report,ensure_ascii=False,indent=2))
