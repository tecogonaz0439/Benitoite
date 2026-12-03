"""B4の検査済みソース・控え・監査の件数・記録の整合を読み取りで照合する。"""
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
assert git('rev-parse', 'HEAD').strip() == a.base
signatures = read('B4-signatures.json')
assert signatures['base'] == a.base and signatures['target'] == 'WORKTREE'
assert signatures['mainTheorems'] == 10 and not signatures['holes'] and not signatures['newAxioms']
assert len(signatures['changedStatements']) == 3
assert len(signatures['addedStatements']) == 11
assert len(signatures['definitions']['changed']) == 8 and not signatures['definitions']['removed']
for f, digest in signatures['protectedFiles'].items(): assert sha(REPO / f) == digest, f
fingerprints = read('B4-source-fingerprints.json')['files']
assert len(fingerprints) == 7
for f in fingerprints:
    path = REPO / f['path']
    assert path.stat().st_size == f['size'] and sha(path) == f['sha256'], f
for row in read('B4-checkpoints.json'):
    path = a.checkpoints / row['name']
    assert path.stat().st_size == row['size'] and sha(path) == row['sha256'], row
assert 'import Benitoite.Release.Refinement.Surface.OperatorInferenceExamples' in (REPO/'formal/Benitoite.lean').read_text()
axioms = read('B4-axiom-dependencies.json')
assert axioms['expected'] == axioms['actual'] == 1130
assert {x for xs in axioms['dependencies'].values() for x in xs} <= set(axioms['allowed'])
accepted, completed = read('B4-acceptance.json'), read('B4-completed-acceptance.json')
assert (accepted['total'], accepted['accepted'], accepted['lost_acceptance']) == (8, 7, 0)
assert (completed['total'], completed['lostAcceptance'], completed['changedTypes']) == (7, 0, 1)
fresh = accepted['binary_freshness']
assert (REPO/'formal/.lake/build/bin/surfaceCheck').stat().st_mtime_ns == fresh['binary_mtime_ns']
sources = [p for p in (REPO/'formal').rglob('*.lean') if '.lake' not in p.parts]
sources += [REPO/'formal'/n for n in ['lakefile.toml','lake-manifest.json','lean-toolchain']]
assert max(p.stat().st_mtime_ns for p in sources) == fresh['latest_source_mtime_ns'] <= fresh['binary_mtime_ns']
for c in read('B4-command-evidence.json')['commands']:
    path = a.checkpoints / c['log']
    assert path.stat().st_size == c['size'] and sha(path) == c['sha256'], c['log']
    assert not c['timeout'] and c['wall_seconds'] < 2400, c['log']
for f in HERE.glob('B4*.py'): ast.parse(f.read_text())
for f in [HERE/'audit-b4-signatures.py', HERE/'audit-b4-structure.py', HERE/'audit_definitions.py']: ast.parse(f.read_text())
paths = [REPO/x for x in git('diff','--name-only',a.base).splitlines() + git('ls-files','--others','--exclude-standard').splitlines()]
allowed_docs = {'docs/design/01-spec/01-12-core-calculus.md','docs/design/07-quality/07-04-formal-semantics.md'}
for f in paths:
    rel = str(f.relative_to(REPO))
    assert rel.startswith('formal/') or f.is_relative_to(HERE) or rel in allowed_docs, rel
    if f.is_relative_to(HERE) and f.name.startswith('B4'):
        assert f.stat().st_size <= 200000, f
        assert ('/' + 'Users' + '/') not in f.read_text(), f
        if f.suffix == '.md':
            for link in re.findall(r'\]\(([^)]+)\)', f.read_text()):
                if not link.startswith(('http:','https:','#')):
                    assert (f.parent/link.split('#')[0]).exists(), (f,link)
for link in re.findall(r'\]\(([^)]+)\)', (HERE/'results.md').read_text().split('\n## 段 B4\n')[1]):
    assert (HERE/link.split('#')[0]).exists(),link
subprocess.run(['git','diff','--check'], cwd=REPO, check=True)
for file in git('ls-files','--others','--exclude-standard').splitlines():
    result=subprocess.run(['git','diff','--no-index','--check','--','/dev/null',file], cwd=REPO, capture_output=True,text=True)
    assert not result.stdout and not result.stderr,(file,result.stdout,result.stderr)
now=datetime.now(timezone.utc)
report={'base':a.base,'target':'WORKTREE','validation_time_utc':now.isoformat(),
 'elapsed_seconds':int((now-datetime(2026,11,14,20,21,52,tzinfo=timezone.utc)).total_seconds()),
 'unchanged_statements':signatures['unchangedStatements'],'changed_example_statements':3,
 'private_statements':signatures['privateStatements'],'changed_bodies':8,'added_items':36,
 'axiom_targets':1130,'formal_files':7,'accepted':7,'lost_acceptance':0,
 'completed_accepted':7,'completed_lost_acceptance':0,'binary_freshness':'OK',
 'protected_files_and_source_hashes':'OK','checkpoints_and_command_logs':'OK','imports_and_scope':'OK',
 'python_syntax':'OK','record_size_and_paths':'OK','links':'OK','whitespace_including_untracked':'OK'}
a.report.write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
print(json.dumps(report,ensure_ascii=False,indent=2))
