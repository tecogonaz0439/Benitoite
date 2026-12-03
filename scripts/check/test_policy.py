#!/usr/bin/env python3
"""check.sh の入口と長い対象の実行器を、一時Gitリポジトリで検査する。"""

import ast
from contextlib import contextmanager
from copy import deepcopy
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import runpy
import shlex
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
ADOPTION_SCRIPT = 'docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10.05/verify_adoption.py'
ARCHIVED_ADOPTION_SCRIPT = 'docs/archive/' + ADOPTION_SCRIPT.removeprefix('docs/')
S10_SCRIPT = ADOPTION_SCRIPT.rsplit('/', 2)[0] + '/k10.06/acceptance.py'
ARCHIVED_S10_SCRIPT = 'docs/archive/' + S10_SCRIPT.removeprefix('docs/')
FIXTURE = Path(__file__).with_name('fixtures') / 'legacy-commands.json'
LEGACY_NAMES = ('rust default_lib long release_stack licenses heap spec_examples '
                'reference_examples skill spec_coverage skill_eval python formal').split()

# 代用は外部プロセスだけに置く。分類・引数・順序は写したcheck.shと実行器が決める。
EXTERNAL = r'''#!/usr/bin/env python3
import json
import os
from pathlib import Path
import sys
name = Path(sys.argv[0]).name
args = sys.argv[1:]
entry = [name, *args]
with open(os.environ['POLICY_LOG'], 'a') as stream:
    stream.write(json.dumps(entry) + '\n')
if os.environ.get('POLICY_FAIL') == str(len(Path(os.environ['POLICY_LOG']).read_text().splitlines())):
    sys.exit(17)
if name == 'lake':
    print(os.environ.get('POLICY_LAKE_OUTPUT', ''), end='')
if name != 'cargo':
    sys.exit(0)
if args[:2] == ['deny', '--version']:
    if os.environ.get('POLICY_ADVISORIES_MISSING'):
        print('error: no such command: deny', file=sys.stderr)
        sys.exit(101)
    print('cargo-deny 0.20.2')
    sys.exit(0)
if args[0] == 'deny' and args[-2:] == ['check', 'advisories']:
    key = 'fuzz' if 'fuzz/Cargo.toml' in args else 'workspace'
    case = json.loads(Path(os.environ['POLICY_ADVISORIES']).read_text())[key] if os.environ.get('POLICY_ADVISORIES') else {}
    print(case.get('stdout', ''), end='')
    print(case.get('stderr', '{"type":"summary","fields":{"advisories":{"errors":0,"warnings":0,"notes":0,"helps":0}}}\n'), end='', file=sys.stderr)
    sys.exit(case.get('exit', 0))
scenario_path = os.environ.get('POLICY_CARGO')
if not scenario_path:
    sys.exit(0)
scenario = json.loads(Path(scenario_path).read_text())
if args[0] != 'test':
    sys.exit(0)
key = 'long' if '--ignored' in args else 'stack'
mode = scenario.get('execution', 'ok')
if mode == 'exit':
    print('test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s')
    sys.exit(19)
for summary in scenario[key]:
    print(summary, flush=True)
print('cargo progress', file=sys.stderr, flush=True)
'''


def execute(arguments, cwd, env=None):
    return subprocess.run(arguments, cwd=cwd, env=env, text=True, capture_output=True)


def ignored_fixture():
    """Cargoが返す複数ターゲットの要約。選択の引数は本物の入口から観察する。"""
    def summary(count):
        return f'test result: ok. {count} passed; 0 failed; 0 ignored; 0 measured; 9 filtered out; finished in 0.01s'
    return {'long': [summary(1), summary(0), summary(1)], 'stack': [summary(10)]}


class Sandbox:
    """本物のGit・Python・道具を使う、既存リポジトリから独立した準備。"""

    def __init__(self):
        self.temp = tempfile.TemporaryDirectory(prefix='benitoite-policy-')
        self.root = Path(self.temp.name)
        self.bin = self.root / '.external'
        self.bin.mkdir()
        self.log = self.bin / 'calls.jsonl'
        self.env = dict(os.environ, PATH=str(self.bin) + os.pathsep + os.environ['PATH'],
                        POLICY_LOG=str(self.log), PYTHONDONTWRITEBYTECODE='1',
                        GIT_CONFIG_NOSYSTEM='1', GIT_CONFIG_GLOBAL=os.devnull)
        for name in ('POLICY_FAIL', 'POLICY_CARGO', 'POLICY_LAKE_OUTPUT', 'POLICY_ADVISORIES', 'POLICY_ADVISORIES_MISSING', 'BENITOITE_ADVISORY_DB_PATH'):
            self.env.pop(name, None)
        for name in ('cargo', 'lake'):
            self.put('.external/' + name, EXTERNAL, executable=True)
        for path in ('scripts/check.sh', 'scripts/check-heap.sh', 'scripts/check-formal.sh',
                     'scripts/check-formal-worker.sh',
                     'deny.toml', 'scripts/release/about.toml'):
            self.copy(path)
        self.put('scripts/check-heap.sh', EXTERNAL, executable=True)
        for path in ROOT.glob('scripts/check/**/*.py'):
            self.copy(str(path.relative_to(ROOT)))
        # 構文検査と自己検査には、本物のPythonの道具を写す。
        for path in ROOT.glob('tools/**/*.py'):
            if '__pycache__' not in path.parts:
                self.copy(str(path.relative_to(ROOT)))
        # 改造の実資料ではなく、構文検査の経路を確かめるための入力を作る。
        self.put(ADOPTION_SCRIPT, 'name = "adoption syntax fixture"\n')
        for path in ROOT.glob('docs/design/[0-9][0-9]-*/[0-9][0-9]-[0-9][0-9]-*.md'):
            self.copy(str(path.relative_to(ROOT)))
        self.copy('docs/design/README.md')
        self.put('docs/ja/design/README.md', '# 設計書\n')
        (self.root / 'crates/benitoite/src').mkdir(parents=True)
        (self.root / 'formal').mkdir()
        # 集計器には独立した小さい入力を与える。道具の実装は写したものを使う。
        self.put('crates/benitoite/testdata/runner/sample.bnt', '// spec: 01-02 EBNF notation\n')
        self.put('docs/design/00-overview/00-03-roadmap.md',
                 '### First release\n#### Completion conditions\n| Condition | Expected behavior |\n|---|---|\n'
                 + ''.join(f'| fixture {i} | ok |\n' for i in range(4)))
        self.put('crates/benitoite/testdata/acceptance/INDEX.md',
                 '## First release completion conditions\n| Condition | Test |\n|---|---|\n'
                 + ''.join(f'| fixture {i} | `runner/sample.bnt` |\n' for i in range(4)))
        self.put('.gitignore', '.external/\n__pycache__/\ntarget/\n')
        for name in ('Cargo.lock', 'fuzz/Cargo.lock'):
            self.put(name, '# fixture input\n')
        self.git('init', '-q')
        self.git('add', '.')
        self.git('-c', 'user.name=Policy Test', '-c', 'user.email=policy@example.invalid',
                 '-c', 'commit.gpgsign=false', 'commit', '-qm', 'fixture base')
        self.base = self.git('rev-parse', 'HEAD').stdout.strip()

    def close(self):
        self.temp.cleanup()

    def put(self, name, content, executable=False):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding='utf-8')
        if executable:
            path.chmod(0o755)

    def copy(self, name):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ROOT / name, path)

    def git(self, *arguments):
        result = execute(['git', *arguments], self.root, self.env)
        if result.returncode:
            raise AssertionError(result.stderr)
        return result

    def calls(self):
        return [json.loads(line) for line in self.log.read_text().splitlines()] if self.log.exists() else []

    @contextmanager
    def ignored(self):
        self.put('.external/scenario.json', json.dumps(ignored_fixture()))
        self.env['POLICY_CARGO'] = str(self.bin / 'scenario.json')
        try:
            yield self.base
        finally:
            self.env.pop('POLICY_CARGO')

    def check(self, *arguments, trace=False):
        self.log.unlink(missing_ok=True)
        return execute(['bash', *(['-x'] if trace else []), 'scripts/check.sh', *arguments],
                       self.root, self.env)

    def observe(self, arguments):
        result = self.check(*arguments, trace=True)
        # 時間や一時パスを含む道具の本文は保存せず、入口で決めた計画・コマンド・終了を採る。
        python_commands = [shlex.split(line[2:]) for line in result.stderr.splitlines()
                           if re.match(r'^\+ python3 (?:-B )?tools/[^ ]+\.py(?: |$)', line)]
        checks = [line[3:] for line in result.stdout.splitlines()
                  if line.startswith('== ') and not line.startswith(('== plan:', '== stop:'))]
        plan = result.stdout.split('\n== ', 1)[0]
        plan = plan.replace(self.base, '<BASE>')
        return dict(exit=result.returncode, plan=plan,
                    stops=[line.replace(self.base, '<BASE>') for line in result.stdout.splitlines()
                           if line.startswith('== stop:')], checks=checks,
                    python_commands=python_commands, calls=self.calls())


def legacy_cases():
    for name in LEGACY_NAMES:
        yield 'only-' + name, ['--only', name], None
        yield 'only-' + name + '-dry', ['--only', name, '--dry-run'], None
    yield 'full', ['--full'], None
    yield 'full-dry', ['--full', '--dry-run'], None


def automatic_cases():
    for scenario, change in [('documents', 'notes.md'), ('rust', 'crates/benitoite/src/new.rs'),
                             ('heap', 'crates/benitoite/src/runtime/heap/new.rs'),
                             ('unclassified', 'unknown.input'), ('missing-base', None)]:
        for dry in (False, True):
            yield 'auto-' + scenario + ('-dry' if dry else ''), (['--dry-run'] if dry else []), change


class PolicyTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.box = Sandbox()

    @classmethod
    def tearDownClass(cls):
        cls.box.close()

    def test_formal_entries_and_failure_propagation(self):
        import formal_plan

        # 部分入口の下で外部の道具を代え、実行・失敗・未到達の報告を読む。
        with tempfile.TemporaryDirectory(prefix='benitoite-formal-parts-') as temporary:
            root = Path(temporary).resolve()
            (root / 'scripts/check').mkdir(parents=True)
            shutil.copy2(ROOT / 'scripts/check-formal.sh', root / 'scripts/check-formal.sh')
            for helper in ('formal_axioms.awk', 'formal_plan.py', 'formal_interval.py', 'interval_artifacts.py'):
                shutil.copy2(ROOT / 'scripts/check' / helper, root / 'scripts/check' / helper)
            tests = root / 'formal/tests'
            tests.mkdir(parents=True)
            (root / 'formal/lean-toolchain').write_text('fixture\n')
            external = root / 'external'
            external.mkdir()
            log = root / 'commands.jsonl'
            head = 'a' * 40
            env = dict(os.environ, PATH=str(external) + os.pathsep + os.environ['PATH'],
                       POLICY_LOG=str(log), POLICY_GIT_HEAD=head,
                       POLICY_LEAN_TOOLS=' '.join(formal_plan._LEAN_EXECUTABLES))
            env.pop('BENITOITE_FORMAL_PLAN', None)

            tool_source = '''
import json, os, sys
from pathlib import Path
name, *args = sys.argv
name = Path(name).name
if name == 'git':
    if args[0] == 'rev-parse':
        print(os.environ['POLICY_GIT_HEAD'])
    sys.exit(0)
if name == 'lean':
    print('Lean (version 4.34.1, local-target, commit 123abc, Release)')
    sys.exit(0)
if name == 'rustc':
    print('fixture Rust')
    sys.exit(0)
with Path(os.environ['POLICY_LOG']).open('a') as stream:
    stream.write(json.dumps([name, *args]) + '\\n')
if name == 'lake' and args == ['build']:
    if os.environ.get('POLICY_FAIL') == 'build':
        sys.exit(7)
    if os.environ.get('POLICY_STOP'):
        Path(os.environ['POLICY_STOP']).write_text('')
    # 既定のターゲットは七つの実行ファイルを作る（formal/lakefile.toml）。
    for tool in os.environ['POLICY_LEAN_TOOLS'].split():
        built = Path('.lake/build/bin') / tool
        built.parent.mkdir(parents=True, exist_ok=True)
        built.write_text(os.environ.get('POLICY_LEAN_BIN', 'fixture') + tool)
    print('Build completed successfully (8 jobs).')
elif name == 'lake' and args[-1] == 'tests/refinement_type_audit.lean':
    assert os.environ['BENITOITE_TYPE_AUDIT_AXIOMS_ONLY'] == '1'
    print(os.environ['POLICY_AXIOM_REPORT'])
elif name == 'lake' and args[-1] in ('tests/CertificateScan.lean', 'tests/RecordProjection.lean'):
    print(os.environ.get('POLICY_LOCAL_AXIOM_REPORT', "'fixture' does not depend on any axioms"))
elif name == 'cargo':
    if os.environ.get('POLICY_FAIL') in ('build', 'cargo'):
        sys.exit(17)
    print('test result: ok. 2 passed; 0 failed;')
else:
    raise AssertionError((name, args))
'''
            for name in ('git', 'lean', 'lake', 'cargo', 'rustc'):
                path = external / name
                path.write_text('#!' + sys.executable + '\n' + tool_source)
                path.chmod(0o755)
            toolchain = root / 'formal/lean-toolchain'
            def ref(path, name=None):
                return dict(path=path.name if name is None else name, bytes=path.stat().st_size,
                            sha256=hashlib.sha256(path.read_bytes()).hexdigest())
            src = root / 'bundle'
            src.mkdir()
            fixture = src / 'fixture.json'
            fixture.write_text('{}\n')
            stages = ('lean-build', 'refinement-axioms', 'check-axioms', 'proof-rust-test',
                      'certificate-scan-axioms', 'record-projection-axioms')
            def unit(stage, deps):
                return dict(id=f'{stage}-0000', stage=stage, first=0, last=1,
                            keys=[dict(group='stage', input=stage)], rowKeys=[], expected=[], dependsOn=list(deps))
            plan = dict(version=1, profile='local', base=head, head=head, artifacts=[ref(fixture)],
                        source=dict(changedPaths=[], diffSha256=hashlib.sha256(b'').hexdigest(), untracked=[]),
                        config=dict(cargoFeatures=['formal-exchange'], leanArgs=['-M', '12288'], seed=0,
                                    exchangeVersions={'corpus': 21, 'table': 10, 'coverage': 8,
                                                      'coverage-program': 9, 'proofQueries': 1, 'proofResponses': 1},
                                    proofSteps=dict(value=100000, source='fixture'),
                                    proofExchange=dict(maxRounds=2, proofMultiplier=10, source='fixture'),
                                    timeoutSeconds=formal_plan._TIMEOUTS,
                                    memoryLimits=formal_plan._MEMORY_LIMITS),
                        tools=[dict(name='lean-toolchain', version='fixture', sha256=ref(toolchain)['sha256']),
                               *(dict(name=name, version='Lean (version 4.34.1, local-target, commit 123abc, Release)',
                                      sha256=ref(external/'lean')['sha256'])
                                 for name in ('lean', 'lake', 'awk', 'cargo', *formal_plan._LEAN_EXECUTABLES))],
                        units=[unit(stage, ('refinement-axioms-0000',) if stage == 'check-axioms' else
                                    ('lean-build-0000',) if stage in ('refinement-axioms', 'certificate-scan-axioms',
                                                                      'record-projection-axioms') else ())
                               for stage in stages])
            path = root / 'draft.json'
            path.write_text(json.dumps(plan))
            shell = ['bash', 'scripts/check-formal.sh']
            missing = execute(shell, root, env)
            self.assertEqual(missing.returncode, 2)
            self.assertIn('full execution plan is missing', missing.stderr)
            self.assertFalse(log.exists())
            prepared = root / 'prepared'
            result = execute([*shell, 'prepare', '--plan', str(path), '--output', str(prepared)], root, env)
            self.assertEqual(result.returncode, 0, result.stderr)
            frozen, bundle = prepared / 'execution-plan.json', prepared / 'bundle'
            def run(stage, attempts, environment):
                identifier = f'{stage}-0000'
                dest = attempts / identifier
                result = execute([*shell, 'run', '--plan', str(frozen), '--input', str(bundle), '--part', identifier,
                                  '--output', str(dest)], root, environment)
                self.assertTrue((dest / 'part.json').is_file(), result.stdout + result.stderr)
                return result, json.loads((dest / 'part.json').read_text())

            positive = root / 'passed'
            scan = 'Benitoite axiom scan: 12 constants; axioms: [Classical.choice, Quot.sound, propext]'
            named = "'fixture' depends on axioms: [propext,\n Classical.choice, Quot.sound]"
            env['POLICY_AXIOM_REPORT'] = f'{scan}\n{named}'
            for stage in stages:
                result, part = run(stage, positive, env)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(len(part['commandExits']), 1)
                # Lake・Cargo・awk には上限を付けない。Linux では専用の scope がないので値を補わず、
                # macOS では wait4 の値を残す（設計書 07-03「Recording and citing results」）。
                self.assertIsNone(part['environment']['memoryLimitBytes'])
                peak = part['environment']['peakRssBytes']
                if sys.platform.startswith('linux'):
                    self.assertIsNone(peak)
                else:
                    self.assertIsInstance(peak, int)
                    self.assertGreater(peak, 0)
            merged = root / 'merged'
            result = execute([*shell, 'merge', '--plan', str(frozen), '--input', str(bundle), '--results',
                              str(positive), '--output', str(merged)], root, env)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual({p.name for p in (merged/'manifests').iterdir()},
                             {'coverage.json', 'desugar.json', 'interval.json'})
            verify = [*shell, 'verify', '--plan', str(frozen), '--output', str(merged)]
            self.assertEqual(execute(verify, root, env).returncode, 0)
            # 相対の出力先でも再読は断らない（引数のパスを入口で絶対パスにする）。
            relative = execute([*shell, 'verify', '--plan', 'prepared/execution-plan.json', '--output', 'merged'],
                               root, env)
            self.assertEqual(relative.returncode, 0, relative.stderr)
            lean_build = json.loads((positive / 'lean-build-0000/part.json').read_text())
            self.assertTrue(set(formal_plan._LEAN_EXECUTABLES) <= {row['name'] for row in lean_build['toolArtifacts']})
            (merged / 'manifests/coverage.json').write_text('{}')
            self.assertEqual(execute(verify, root, env).returncode, 2)

            # 複数機の計画（版 2）。部分を走らせる機械を実行のときに選び、ビルドは機械ごとに置く。
            dist_stages = ('lean-build', 'refinement-axioms', 'check-axioms', 'certificate-scan-axioms',
                           'proof-rust-test')
            distributed = dict(plan, version=2, distributed=True,
                               units=[unit(stage, ('refinement-axioms-0000',) if stage == 'check-axioms' else ())
                                      for stage in dist_stages],
                               tools=[*plan['tools'], dict(name='rustc', version='fixture Rust',
                                                           sha256=ref(external/'rustc')['sha256'])])
            dist_plan = root/'distributed.json'
            dist_plan.write_text(json.dumps(distributed))
            pack = root/'pack'
            result = execute([*shell, 'pack-worker', '--plan', str(dist_plan), '--input', str(bundle),
                              '--stage', 'refinement-axioms', '--part', 'check-axioms-0000', '--output', str(pack)],
                             root, env)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(list((pack/'bundle').iterdir()), [])

            def run_worker(machine, output, *parts, environment=env, jobs='2'):
                return execute([*shell, 'run-worker', '--plan', str(pack/'execution-plan.json'),
                                '--input', str(pack/'bundle'), '--machine', machine, '--jobs', jobs,
                                '--output', str(output), *(arg for part in parts for arg in ('--part', part))],
                               root, environment)

            def refused(result, message):
                self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
                self.assertIn(message, result.stderr)

            # 止めの印: 走っている部分の終わりを待ち、起動しなかった部分を記して終了 1 で終わる。
            alpha = root/'out-alpha'
            stopped = run_worker('alpha', alpha, 'refinement-axioms-0000', 'check-axioms-0000', jobs='1',
                                 environment=dict(env, POLICY_STOP=str(alpha/'stop')))
            self.assertEqual(stopped.returncode, 1, stopped.stderr)
            exits = json.loads((alpha/'worker-alpha-exits.json').read_text())
            self.assertEqual({key for key, row in exits.items() if row.get('notStarted')},
                             {'refinement-axioms-0000', 'check-axioms-0000'})
            self.assertEqual(exits['lean-build-0000']['code'], 0)
            self.assertTrue((alpha/'machines/alpha/lean-build-0000/part.json').is_file())
            refused(run_worker('alpha', alpha, 'refinement-axioms-0000'), 'remove the stop marker')
            (alpha/'stop').unlink()
            # 同じ出力先を二つの run-worker が同時に使わないよう、錠を排他で作る。錠は終わると消える。
            self.assertFalse((alpha/formal_plan._WORKER_LOCK).exists())
            (alpha/formal_plan._WORKER_LOCK).write_text('{"pid": 1, "host": "fixture"}\n')
            refused(run_worker('alpha', alpha, 'refinement-axioms-0000'), 'another run-worker uses this output')
            (alpha/formal_plan._WORKER_LOCK).unlink()
            # 同じ機械の二度目の起動は済んだビルドを読み直して使い、Lean のビルドを繰り返さない。
            log.unlink()
            result = run_worker('alpha', alpha, 'refinement-axioms-0000', 'check-axioms-0000')
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertNotIn(['lake', 'build'], [json.loads(line) for line in log.read_text().splitlines()])
            self.assertFalse((alpha/formal_plan._WORKER_LOCK).exists())
            exits = json.loads((alpha/'worker-alpha-exits.json').read_text())
            self.assertTrue(exits['lean-build-0000'].get('existing'))
            self.assertEqual(exits['check-axioms-0000']['code'], 0)
            beta = root/'out-beta'
            result = run_worker('beta', beta, 'certificate-scan-axioms-0000')
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertTrue((beta/'machines/beta/lean-build-0000/part.json').is_file())
            # 済んだビルドの再確認: 別の機械の名前・別の node・失敗したビルドは使わずに断る。
            zeta = root/'out-zeta'
            (zeta/'machines/zeta').mkdir(parents=True)
            shutil.copytree(alpha/'machines/alpha/lean-build-0000', zeta/'machines/zeta/lean-build-0000')
            refused(run_worker('zeta', zeta, 'proof-rust-test-0000'), 'existing build belongs to another machine')
            moved_build = zeta/'machines/zeta/lean-build-0000/part.json'
            build_part = json.loads(moved_build.read_text())
            build_part['environment'].update(worker='zeta', node='other-host')
            moved_build.write_text(json.dumps(build_part))
            refused(run_worker('zeta', zeta, 'proof-rust-test-0000'), 'existing build belongs to another machine or node')
            eps = root/'out-eps'
            self.assertEqual(run_worker('eps', eps, 'proof-rust-test-0000',
                                        environment=dict(env, POLICY_FAIL='build')).returncode, 1)
            refused(run_worker('eps', eps, 'certificate-scan-axioms-0000'), 'existing build did not pass')
            failed_build = root/'failed-eps'/'lean-build-0000'
            failed_build.parent.mkdir()
            shutil.move(eps/'machines/eps/lean-build-0000', failed_build)
            # gamma で失敗した部分を出力先の外へ移し、delta で走らせ直す。
            gamma = root/'out-gamma'
            failed = run_worker('gamma', gamma, 'proof-rust-test-0000', environment=dict(env, POLICY_FAIL='cargo'))
            self.assertEqual(failed.returncode, 1, failed.stderr)
            store = root/'store'
            collect = [*shell, 'collect', '--plan', str(dist_plan), '--output']
            refused(execute([*collect, str(root/'store-refused'), '--source', str(gamma)], root, env), 'failed part')
            moved = root/'failed-gamma'/'proof-rust-test-0000'
            moved.parent.mkdir()
            shutil.move(gamma/'proof-rust-test-0000', moved)
            delta = root/'out-delta'
            result = run_worker('delta', delta, 'proof-rust-test-0000')
            self.assertEqual(result.returncode, 0, result.stderr)

            def rewrite(path, change):
                part = json.loads(path.read_text())
                change(part)
                path.write_text(json.dumps(part))

            def relink(part_dir, dependency, dependency_root):
                """依存の部分を書き換えた後、dependencies.json と部分の資料の一覧を合わせる。"""
                record = part_dir/'dependencies.json'
                rows = json.loads(record.read_text())
                for row in rows:
                    if row['id'] == dependency:
                        row['artifact'] = formal_plan._reference(dependency_root, dependency_root/dependency/'part.json')
                record.write_text(json.dumps(rows))
                rewrite(part_dir/'part.json', lambda part: part.update(artifacts=[
                    formal_plan._reference(part_dir, record) if row['path'] == 'dependencies.json' else row
                    for row in part['artifacts']]))

            # delta を OS と CPU の違う機械と見立てる。OS・CPU は記録だけで照合しない。
            remote_os = 'Linux' if platform.system() == 'Darwin' else 'Darwin'
            foreign = dict(platform=remote_os, architecture='fixture-arch',
                           leanVersion='Lean (version 4.34.1, other-target, commit 123abc, Release)')
            rewrite(delta/'machines/delta/lean-build-0000/part.json',
                    lambda part: part['environment'].update(foreign))
            relink(delta/'proof-rust-test-0000', 'lean-build-0000', delta/'machines/delta')
            rewrite(delta/'proof-rust-test-0000/part.json', lambda part: (
                part['environment'].update(foreign), part['toolArtifacts'][0].update(sha256='b' * 64)))
            # 同じ名前の部分の中身が違えば、重ねずに断る。
            twin = root/'out-beta-twin'
            shutil.copytree(beta, twin)
            changed_log = twin/'certificate-scan-axioms-0000'/'command-0000.log'
            changed_log.write_text(changed_log.read_text() + 'changed\n')
            refused(execute([*collect, str(root/'store-refused'), '--source', str(beta), '--source', str(twin)],
                            root, env), 'two sources hold different contents')
            # 走っている（または錠の残った）出力先は集めない。
            (beta/formal_plan._WORKER_LOCK).write_text('{}\n')
            refused(execute([*collect, str(root/'store-refused'), '--source', str(beta)], root, env),
                    'run-worker is still running')
            (beta/formal_plan._WORKER_LOCK).unlink()
            # 置き場の中で run-worker が走っている間（錠がある間）も重ねない。
            locked_store = root/'store-locked'
            locked_store.mkdir()
            (locked_store/formal_plan._WORKER_LOCK).write_text('{}\n')
            refused(execute([*collect, str(locked_store), '--source', str(beta)], root, env),
                    'run-worker is still running')
            self.assertEqual(sorted(path.name for path in locked_store.iterdir()), [formal_plan._WORKER_LOCK])
            sources = ['--source', str(alpha), '--source', str(beta), '--source', str(delta)]
            attempt = ['--attempt', f'proof-rust-test-0000={moved}', '--cause', 'cargo exited 17',
                       '--fix', 'ran again on delta']
            # 照合を通らない試行・鍵の形・採る部分の欠け・別の機械のビルドの試行は、置き場を変えずに断る。
            tampered_attempt = root/'failed-tampered'/'proof-rust-test-0000'
            shutil.copytree(moved, tampered_attempt)
            attempt_log = sorted(tampered_attempt.glob('*.log'))[0]
            attempt_log.write_text(attempt_log.read_text() + 'tampered\n')
            for arguments, message in (
                ([*sources, '--attempt', f'proof-rust-test-0000={tampered_attempt}', '--cause', 'c', '--fix', 'f'],
                 'artifact size or SHA-256 differs'),
                ([*sources, '--attempt', f'delta/proof-rust-test-0000={moved}', '--cause', 'c', '--fix', 'f'],
                 'a build attempt is MACHINE/ID'),
                ([*sources, '--attempt', f'lean-build-0000={failed_build}', '--cause', 'c', '--fix', 'f'],
                 'a build attempt is MACHINE/ID'),
                (['--source', str(alpha), *attempt], 'adopted passed part is missing'),
                ([*sources, '--attempt', f'alpha/lean-build-0000={failed_build}', '--cause', 'lake exited 7',
                  '--fix', 'f'], 'the failed build attempt belongs to another machine'),
                ([*sources, *attempt, '--attempt', 'proof-rust-test-0000'], 'each --attempt needs one --cause'),
            ):
                with self.subTest(collect=message):
                    unchanged = root/'store-unchanged'
                    refused(execute([*collect, str(unchanged), *arguments], root, env), message)
                    self.assertFalse(unchanged.exists())
            result = execute([*collect, str(store), *sources, *attempt], root, env)
            self.assertEqual(result.returncode, 0, result.stderr)
            # 同じ出力先を重ね直しても、中身が同じなら一つにまとめる。二つ目の連鎖は作らない。
            result = execute([*collect, str(store), '--source', str(alpha)], root, env)
            self.assertEqual(result.returncode, 0, result.stderr)
            listing = sorted(path.relative_to(store).as_posix() for path in store.rglob('*'))
            refused(execute([*collect, str(store), '--source', str(twin)], root, env),
                    'the store holds different contents')
            refused(execute([*collect, str(store), *attempt], root, env), 'already records an attempt chain')
            self.assertEqual(sorted(path.relative_to(store).as_posix() for path in store.rglob('*')), listing)
            merge = [*shell, 'merge', '--plan', str(dist_plan), '--input', str(bundle), '--results']
            good = root/'mixed-os'
            result = execute([*merge, str(store), '--output', str(good)], root, env)
            self.assertEqual(result.returncode, 0, result.stderr)
            result = execute([*shell, 'verify', '--plan', 'distributed.json', '--output', 'mixed-os'], root, env)
            self.assertEqual(result.returncode, 0, result.stderr)
            merged = {(row.get('machine'), row['id']): row for row in json.loads((good/'results.json').read_text())['parts']}
            self.assertIn(('alpha', 'lean-build-0000'), merged)
            self.assertIn(('beta', 'lean-build-0000'), merged)
            chain = merged['delta', 'proof-rust-test-0000']['attempts']
            self.assertEqual([row['outcome'] for row in chain], ['failed', 'passed'])
            self.assertEqual(chain[0]['cause'], 'cargo exited 17')

            def tampered(change):
                bad = root/'bad-store'
                for directory in (bad, root/'bad-merged'):
                    if directory.exists():
                        shutil.rmtree(directory)
                shutil.copytree(store, bad)
                change(bad)
                return execute([*merge, str(bad), '--output', str(root/'bad-merged')], root, env)

            def part_change(relative, change):
                return lambda bad: rewrite(bad/relative/'part.json', change)

            def environment_change(relative, field, value):
                def change(part):
                    if value is None:
                        del part['environment'][field]
                    else:
                        part['environment'][field] = value
                return part_change(relative, change)

            def other_machine_dependency(bad):
                # 依存の記録を、同じ ID の別の機械（beta）のビルドに向ける。
                relink(bad/'refinement-axioms-0000', 'lean-build-0000', bad/'machines/beta')

            for change, expected_error in (
                (environment_change('refinement-axioms-0000', 'worker', 'gamma'),
                 'build lean-build-0000 is missing on machine gamma'),
                (environment_change('certificate-scan-axioms-0000', 'node', 'elsewhere'),
                 'machine beta ran on another node'),
                (environment_change('certificate-scan-axioms-0000', 'worker', 'Beta'), 'invalid machine name'),
                (environment_change('certificate-scan-axioms-0000', 'head', 'c' * 40), 'part HEAD differs'),
                (environment_change('certificate-scan-axioms-0000', 'leanVersion',
                                    'Lean (version 4.34.1, other-target, commit ff00ff, Release)'),
                 'Lean version differs'),
                (environment_change('certificate-scan-axioms-0000', 'rustcVersion', 'fixture Rust with another commit'),
                 'Rust version differs'),
                (environment_change('certificate-scan-axioms-0000', 'node', None), 'environment: invalid fields'),
                (part_change('refinement-axioms-0000', lambda part: part['toolArtifacts'][0].update(sha256='e' * 64)),
                 'lake executable SHA-256 changed on machine alpha'),
                (part_change('refinement-axioms-0000', lambda part: part['toolArtifacts'][0].pop('sha256')),
                 'tool: invalid fields'),
                (environment_change('proof-rust-test-0000', 'platform', 'Other'),
                 'adopted part differs from collect.json'),
                (other_machine_dependency, 'dependency attempt differs'),
                (lambda bad: shutil.move(bad/'check-axioms-0000', bad/'misplaced'), 'misplaced part result'),
                (lambda bad: (shutil.rmtree(bad/'check-axioms-0000'),
                              shutil.copytree(bad/'refinement-axioms-0000', bad/'check-axioms-0000')),
                 'part ID differs from its directory'),
                (lambda bad: shutil.copytree(bad/'failed', bad/'failed-copy') and
                 shutil.move(bad/'failed-copy', bad/'failed'/'extra'), 'failed attempts not in collect.json'),
            ):
                with self.subTest(error=expected_error):
                    refused(tampered(change), expected_error)

            failed = root / 'failed'
            for stage, code in (('lean-build', 7), ('refinement-axioms', None),
                                ('check-axioms', None), ('proof-rust-test', 17)):
                result, part = run(stage, failed, dict(env, POLICY_FAIL='build'))
                self.assertEqual(result.returncode, 1, result.stderr)
                self.assertEqual([row['exit']['code'] for row in part['commandExits']],
                                 [] if code is None else [code])
            for number, (report, message) in enumerate((
                ("'fixture' depends on axioms: [propext,\n Lean.ofReduceBool]", 'unexpected axiom Lean.ofReduceBool'),
                ("'fixture' depends on axioms: [sorryAx]", 'unexpected axiom sorryAx'),
                ("warning: declaration uses 'sorry'", 'declaration uses sorry'),
                ("'fixture' depends on axioms: [propext,", 'unterminated axiom list'),
                ('', 'no axiom reports'),
                (named, 'missing Benitoite axiom scan summary'),
                (f'{scan.replace("12 constants", "0 constants")}\n{named}', 'malformed Benitoite axiom scan summary'),
                (f'{scan.replace("propext", "Lean.ofReduceBool")}\n{named}', 'unexpected axiom Lean.ofReduceBool'),
            )):
                with self.subTest(audit=report):
                    rejected = root / f'audit-{number}'
                    case = dict(env, POLICY_AXIOM_REPORT=report)
                    for stage in stages[:2]:
                        self.assertEqual(run(stage, rejected, case)[0].returncode, 0)
                    result, part = run('check-axioms', rejected, case)
                    self.assertEqual(result.returncode, 1, result.stderr)
                    self.assertIn(message, (rejected / 'check-axioms-0000/command-0000.log').read_text())
                    self.assertEqual(len(part['commandExits']), 1)
            for stage in ('certificate-scan-axioms', 'record-projection-axioms'):
                with self.subTest(stage=stage):
                    rejected = root / 'local-audit'
                    if not rejected.exists():
                        self.assertEqual(run('lean-build', rejected, env)[0].returncode, 0)
                    result, part = run(stage, rejected, dict(
                        env, POLICY_LOCAL_AXIOM_REPORT="'fixture' depends on axioms: [Lean.ofReduceBool]"))
                    self.assertEqual(result.returncode, 1, result.stderr)
                    self.assertEqual(part['commandExits'][0]['exit']['code'], 0)
                    self.assertIn('unexpected axiom Lean.ofReduceBool',
                                  (rejected / f'{stage}-0000/stage-failure.json').read_text())

            (tests / 'interval_source_compare.py').write_text('def check_stopped_independent(a, b): assert a == b\n')
            (tests / 'test_interval_exchange.py').write_text(
                'import os\nfrom interval_source_compare import check_stopped_independent\n'
                'for _ in range(int(os.environ["POLICY_INTERVAL_CALLS"])):\n'
                '    check_stopped_independent("fixture", "fixture")\n')
            for count in (0, 1, 2):
                result = execute([*shell, '_interval', '--'], root, dict(env, POLICY_INTERVAL_CALLS=str(count)))
                self.assertEqual(result.returncode, 0 if count == 1 else 1, result.stderr)
                if count == 1:
                    self.assertIn('check_stopped_independent: 1', result.stdout)
                else:
                    self.assertIn(f'expected one stopped independent comparison, observed {count}', result.stderr)

    def test_formal_stage_reuse(self):
        import formal_plan

        # 段の再利用: 鍵の一致した段は前回の部分を写し、合成と再読で引用を照合する。
        with tempfile.TemporaryDirectory(prefix='benitoite-formal-reuse-') as temporary:
            root = Path(temporary).resolve()
            (root / 'scripts/check').mkdir(parents=True)
            shutil.copy2(ROOT / 'scripts/check-formal.sh', root / 'scripts/check-formal.sh')
            for helper in ('formal_axioms.awk', 'formal_plan.py', 'formal_interval.py', 'interval_artifacts.py'):
                shutil.copy2(ROOT / 'scripts/check' / helper, root / 'scripts/check' / helper)
            (root / 'formal').mkdir()
            (root / 'formal/lean-toolchain').write_text('fixture\n')
            external = root / 'external'
            external.mkdir()
            log = root / 'commands.jsonl'
            tool_source = '''
import json, os, sys
from pathlib import Path
name, *args = sys.argv
name = Path(name).name
if name == 'git':
    if args[0] == 'rev-parse':
        print(os.environ['POLICY_GIT_HEAD'])
    elif args[0] == 'show':
        sys.stdout.write(Path(args[1].split(':', 1)[1]).read_text())
    elif args[0] == 'ls-tree':
        sys.stdout.write(os.environ.get('POLICY_TREE_' + args[-1], os.environ['POLICY_TREE']) + '\\0')
    sys.exit(0)
if name == 'lean':
    print('Lean (version 4.34.1, local-target, commit 123abc, Release)')
    sys.exit(0)
if name == 'rustc':
    print('fixture Rust')
    sys.exit(0)
with Path(os.environ['POLICY_LOG']).open('a') as stream:
    stream.write(json.dumps([name, *args]) + '\\n')
if name == 'lake' and args == ['build']:
    for tool in os.environ['POLICY_LEAN_TOOLS'].split():
        built = Path('.lake/build/bin') / tool
        built.parent.mkdir(parents=True, exist_ok=True)
        built.write_text(os.environ.get('POLICY_LEAN_BIN', 'fixture') + tool)
    print('Build completed successfully (8 jobs).')
elif name == 'lake' and args[0] == 'build':
    built = Path('.lake/build/bin') / args[1]
    built.parent.mkdir(parents=True, exist_ok=True)
    built.write_text(os.environ.get('POLICY_LEAN_BIN', 'fixture') + args[1])
    print('Build completed successfully (2 jobs).')
elif name == 'lake' and args[-1] == 'tests/refinement_type_audit.lean':
    print(os.environ['POLICY_AXIOM_REPORT'])
elif name == 'cargo':
    print('test result: ok. 2 passed; 0 failed;')
else:
    raise AssertionError((name, args))
'''
            for name in ('git', 'lean', 'lake', 'cargo', 'rustc'):
                path = external / name
                path.write_text('#!' + sys.executable + '\n' + tool_source)
                path.chmod(0o755)

            def ref(path):
                return dict(path=path.name, bytes=path.stat().st_size,
                            sha256=hashlib.sha256(path.read_bytes()).hexdigest())

            source = root / 'bundle'
            source.mkdir()
            (source / 'fixture.json').write_text('{}\n')
            lean_tools = formal_plan._REUSE_LEAN_TOOLS
            stages = ('lean-build', *(f'build-{tool}' for tool in lean_tools), 'refinement-axioms', 'check-axioms',
                      'proof-rust-test')
            # 複数機の計画ではビルド以外の部分がビルドを dependsOn に書かない（段の道具から求める）。
            deps = {'check-axioms': ['refinement-axioms-0000'],
                    **{f'build-{tool}': ['lean-build-0000'] for tool in lean_tools}}
            units = [dict(id=f'{stage}-0000', stage=stage, first=0, last=1, keys=[dict(group='stage', input=stage)],
                          rowKeys=[], expected=[], dependsOn=deps.get(stage, [])) for stage in stages]
            version = 'Lean (version 4.34.1, local-target, commit 123abc, Release)'
            plan = dict(version=2, distributed=True, profile='local', base='a' * 40, head='a' * 40,
                        artifacts=[ref(source / 'fixture.json')],
                        source=dict(changedPaths=[], diffSha256=hashlib.sha256(b'').hexdigest(), untracked=[]),
                        config=dict(cargoFeatures=['formal-exchange'], leanArgs=['-M', '12288'], seed=0,
                                    exchangeVersions={'corpus': 21, 'table': 10, 'coverage': 8,
                                                      'coverage-program': 9, 'proofQueries': 1, 'proofResponses': 1},
                                    proofSteps=dict(value=100000, source='fixture'),
                                    proofExchange=dict(maxRounds=2, proofMultiplier=10, source='fixture'),
                                    timeoutSeconds=formal_plan._TIMEOUTS,
                                    memoryLimits=formal_plan._MEMORY_LIMITS),
                        tools=[dict(name='lean-toolchain', version='fixture', sha256='b' * 64),
                               dict(name='rustc', version='fixture Rust', sha256='c' * 64),
                               *(dict(name=name, version=version, sha256='c' * 64)
                                 for name in ('lean', 'lake', 'awk', 'cargo', *lean_tools))],
                        units=units)
            every = [arg for unit in units for arg in ('--part', unit['id'])]
            shell = ['bash', 'scripts/check-formal.sh']
            tree = '100644 blob ' + '1' * 40 + '\tformal/Fixture.lean'
            scan = 'Benitoite axiom scan: 12 constants; axioms: [propext]'
            base = dict(os.environ, PATH=str(external) + os.pathsep + os.environ['PATH'], POLICY_LOG=str(log),
                        POLICY_TREE=tree, POLICY_AXIOM_REPORT=f"{scan}\n'fixture' depends on axioms: [propext]",
                        POLICY_LEAN_TOOLS=' '.join(lean_tools))
            base.pop('BENITOITE_FORMAL_PLAN', None)
            base.pop('BENITOITE_FORMAL_LAKE_WRAPPER', None)

            def prepared(name, head):
                draft = root / f'{name}.json'
                draft.write_text(json.dumps(dict(plan, head=head)))
                output = root / f'{name}-prepared'
                result = execute([*shell, 'prepare', '--plan', str(draft), '--output', str(output)], root,
                                 dict(base, POLICY_GIT_HEAD=head))
                self.assertEqual(result.returncode, 0, result.stderr)
                return output / 'execution-plan.json', output / 'bundle', dict(base, POLICY_GIT_HEAD=head)

            def run_worker(frozen, bundle, env, output, *extra, parts=every):
                return execute([*shell, 'run-worker', '--plan', str(frozen), '--input', str(bundle), '--machine',
                                'local', '--jobs', '1', '--output', str(output), *parts, *extra], root, env)

            previous, previous_bundle, previous_env = prepared('previous', 'a' * 40)
            results = root / 'previous-results'
            result = run_worker(previous, previous_bundle, previous_env, results)
            self.assertEqual(result.returncode, 0, result.stderr)
            failed = root / 'failed-results'
            bad = dict(previous_env, POLICY_AXIOM_REPORT=f"{scan}\n'fixture' depends on axioms: [sorryAx]")
            self.assertEqual(run_worker(previous, previous_bundle, bad, failed).returncode, 1)
            current, bundle, env = prepared('current', 'b' * 40)

            def reuse_plan(output, results_root, environment):
                result = execute([*shell, 'reuse-plan', '--plan', str(current), '--input', str(bundle),
                                  '--previous-plan', str(previous), '--previous-results', str(results_root),
                                  '--output', str(output)], root, environment)
                self.assertEqual(result.returncode, 0, result.stderr)
                return json.loads((output / 'reuse.json').read_text())

            reuse = root / 'reuse'
            document = reuse_plan(reuse, results, env)
            self.assertEqual([row['unit'] for row in document['units']], ['refinement-axioms-0000', 'check-axioms-0000'])
            self.assertEqual({row['unit'] for row in document['rerun']['units']}, set())
            changed = reuse_plan(root / 'reuse-tree', results,
                                 {**env, 'POLICY_TREE_' + 'b' * 40: tree.replace('1' * 40, '2' * 40)})
            self.assertEqual(changed['units'], [])
            self.assertEqual({row['reason'] for row in changed['rerun']['units']}, {'key differs: repository'})
            closure = reuse_plan(root / 'reuse-failed', failed, env)
            self.assertEqual(closure['units'], [])
            reasons = {row['unit']: row['reason'] for row in closure['rerun']['units']}
            self.assertIn('previous part failed', reasons['check-axioms-0000'])
            self.assertEqual(reasons['refinement-axioms-0000'], 'a dependency or dependent is rerun')

            # 担当の割り当て（workers）を持つ旧形式の前回の計画からは写さない。
            old_form = root / 'previous-with-workers.json'
            old_form.write_text(json.dumps(dict(json.loads(previous.read_text()), version=1, workers={})))
            refused = execute([*shell, 'reuse-plan', '--plan', str(current), '--input', str(bundle),
                               '--previous-plan', str(old_form), '--previous-results', str(results),
                               '--output', str(root / 'reuse-old-form')], root, env)
            self.assertEqual(refused.returncode, 2, refused.stderr)
            self.assertIn('version 1 worker assignment', refused.stderr)

            def rewrite(path, change):
                part = json.loads(path.read_text())
                change(part)
                path.write_text(json.dumps(part))

            def previous_copy(name, change):
                target = root / name
                shutil.copytree(results, target)
                change(target)
                return target

            def reuse_refused(results_root, message, previous_plan=previous):
                result = execute([*shell, 'reuse-plan', '--plan', str(current), '--input', str(bundle),
                                  '--previous-plan', str(previous_plan), '--previous-results', str(results_root),
                                  '--output', str(root / 'reuse-refused')], root, env)
                self.assertEqual(result.returncode, 2, result.stderr)
                self.assertIn(message, result.stderr)
                self.assertFalse((root / 'reuse-refused').exists())

            # 前回のビルドの置き場所と機械の名前、単機と複数機の計画の種類の違いを断る。
            reuse_refused(previous_copy('previous-misplaced', lambda target: shutil.move(
                target / 'machines/local/build-surfaceCheck-0000', target / 'build-surfaceCheck-0000')),
                'previous builds must be at')
            reuse_refused(previous_copy('previous-renamed', lambda target: shutil.move(
                target / 'machines/local', target / 'machines/other')),
                'previous build ran on another machine than its directory')
            single = root / 'previous-single.json'
            single.write_text(json.dumps({key: value for key, value in dict(
                json.loads(previous.read_text()), version=1).items() if key != 'distributed'}))
            reuse_refused(results, 'differ in kind', single)

            def other_machine(target):
                # 別の機械 other に、実行ファイルの SHA-256 の違う前回のビルドを置く。
                for build in sorted((target / 'machines/local').iterdir()):
                    copied = target / 'machines/other' / build.name
                    shutil.copytree(build, copied)
                    rewrite(copied / 'part.json', lambda part: (part['environment'].update(worker='other'), [
                        row.update(sha256='0' * 64) for row in part['toolArtifacts'] if row['name'] in lean_tools]))

            # Lean の七つは、写す段の前回の部分と同じ機械の名前のビルドから選ぶ。
            two = reuse_plan(root / 'reuse-two-machines', previous_copy('previous-two-machines', other_machine), env)
            self.assertEqual([row['components'] for row in two['units']],
                             [row['components'] for row in document['units']])

            def stale_record(target):
                # 前回の部分の依存の記録が、置き場のビルドの部分と違う SHA-256 を指す。
                part_dir = target / 'refinement-axioms-0000'
                record = part_dir / 'dependencies.json'
                rows = json.loads(record.read_text())
                for row in rows:
                    if row['id'] == 'lean-build-0000':
                        row['artifact']['sha256'] = '0' * 64
                record.write_text(json.dumps(rows))
                rewrite(part_dir / 'part.json', lambda part: part.update(artifacts=[
                    formal_plan._reference(part_dir, record) if row['path'] == 'dependencies.json' else row
                    for row in part['artifacts']]))

            stale = reuse_plan(root / 'reuse-stale-record', previous_copy('previous-stale-record', stale_record), env)
            self.assertEqual(stale['units'], [])
            self.assertEqual({row['unit']: row['reason'] for row in stale['rerun']['units']}['refinement-axioms-0000'],
                             'previous builds differ from the dependency record: lean-build-0000')

            pack = root / 'pack'
            result = execute([*shell, 'pack-worker', '--plan', str(current), '--input', str(bundle), *every,
                              '--output', str(pack), '--reuse', str(reuse), '--previous-results', str(results)],
                             root, env)
            self.assertEqual(result.returncode, 0, result.stderr)
            log.unlink()
            attempts = root / 'current-results'
            result = run_worker(pack / 'execution-plan.json', pack / 'bundle', env, attempts, '--reuse', str(pack / 'reuse'))
            self.assertEqual(result.returncode, 0, result.stderr)
            calls = [json.loads(line) for line in log.read_text().splitlines()]
            self.assertEqual({call[0] for call in calls}, {'lake', 'cargo'})
            self.assertNotIn('tests/refinement_type_audit.lean', [call[-1] for call in calls])
            self.assertTrue((attempts / 'check-axioms-0000' / formal_plan._ADOPTION).is_file())
            merged = root / 'merged'
            result = execute([*shell, 'merge', '--plan', str(current), '--input', str(bundle), '--results', str(attempts),
                              '--output', str(merged), '--reuse', str(reuse)], root, env)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(json.loads((merged / 'results.json').read_text())['reuse']['parts'],
                             ['refinement-axioms-0000', 'check-axioms-0000'])
            verify = [*shell, 'verify', '--plan', str(current), '--output', str(merged)]
            self.assertEqual(execute(verify, root, env).returncode, 0)

            def cited_refused(change, message):
                bad, out = root / 'current-tampered', root / 'merged-tampered'
                for directory in (bad, out):
                    if directory.exists():
                        shutil.rmtree(directory)
                shutil.copytree(attempts, bad)
                change(bad)
                result = execute([*shell, 'merge', '--plan', str(current), '--input', str(bundle), '--results',
                                  str(bad), '--output', str(out), '--reuse', str(reuse)], root, env)
                self.assertEqual(result.returncode, 2, result.stderr)
                self.assertIn(message, result.stderr)

            # 写した段は、鍵に入れた実行ファイルのビルドが写した機械にあり、SHA-256 が一致しなければならない。
            cited_refused(lambda bad: shutil.rmtree(bad / 'machines/local/build-surfaceCheck-0000'),
                          'build build-surfaceCheck-0000 is missing on machine local')
            cited_refused(lambda bad: rewrite(bad / 'machines/local/build-surfaceCheck-0000/part.json', lambda part: [
                row.update(sha256='e' * 64) for row in part['toolArtifacts'] if row['name'] == 'surfaceCheck']),
                'surfaceCheck executable SHA-256 changed on machine local')
            # 今のビルドの Lean の実行ファイルが前回と違えば、その組を写さずに走らせる。
            rebuilt = root / 'current-results-rebuilt'
            result = run_worker(pack / 'execution-plan.json', pack / 'bundle', dict(env, POLICY_LEAN_BIN='changed'),
                                rebuilt, '--reuse', str(pack / 'reuse'))
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertFalse((rebuilt / 'refinement-axioms-0000' / formal_plan._ADOPTION).exists())
            fallbacks = json.loads((rebuilt / 'worker-local-reuse-fallbacks.json').read_text())
            self.assertIn('tool executables differ', fallbacks[0]['reason'])
            # 済んだビルドの実行ファイルが記録と違えば、そのビルドを使わずに断る。
            result = run_worker(pack / 'execution-plan.json', pack / 'bundle', env, attempts,
                                parts=['--part', 'build-surfaceCheck-0000'])
            self.assertEqual(result.returncode, 2, result.stderr)
            self.assertIn('changed since its build part', result.stderr)
            # 最終の関係状態の合成と再読は、写した段を含む結果を断る。
            result = execute([*shell, 'merge', '--plan', str(current), '--input', str(bundle), '--results',
                              str(attempts), '--output', str(root / 'final'), '--reuse', str(reuse), '--final'],
                             root, env)
            self.assertEqual(result.returncode, 2, result.stderr)
            self.assertIn('without --reuse', result.stderr)
            result = execute([*verify, '--final'], root, env)
            self.assertEqual(result.returncode, 2, result.stderr)
            self.assertIn('final relation state contains reused', result.stderr)
            for path, error in ((merged / 'check-axioms-0000/command-0000.log', 'artifact size or SHA-256 differs'),
                                (merged / 'reuse/previous-plan.json', 'previous plan SHA-256 differs'),
                                (merged / 'refinement-axioms-0000' / formal_plan._ADOPTION, 'reuse adoption')):
                with self.subTest(tampered=path.name):
                    saved = path.read_bytes()
                    path.write_bytes(saved.replace(b'0', b'1', 1) if path.suffix == '.json' else saved + b'\n')
                    result = execute(verify, root, env)
                    self.assertEqual(result.returncode, 2, result.stderr)
                    self.assertIn(error, result.stderr)
                    path.write_bytes(saved)
            self.assertEqual(execute(verify, root, env).returncode, 0)

    def test_formal_interval_inventory_relative(self):
        import formal_interval

        # 区間の資料の一覧は、相対の出力先でも絶対の出力先と同じになり、外へ出るリンクは断る。
        with tempfile.TemporaryDirectory(prefix='benitoite-interval-inventory-') as temporary:
            root = Path(temporary).resolve()
            for name in ('interval', 'desugar', 'coverage'):
                (root / 'out' / name).mkdir(parents=True)
                (root / 'out' / name / 'report.json').write_text('{}\n')
            relative = {name: Path('out') / name for name in ('interval', 'desugar', 'coverage')}
            saved = Path.cwd()
            os.chdir(root)
            try:
                rows = formal_interval.inventory(relative)
                self.assertEqual(rows, formal_interval.inventory({name: root / path for name, path in relative.items()}))
                (root / 'outside.json').write_text('{}\n')
                (root / 'out/desugar/link.json').symlink_to(root / 'outside.json')
                # formal_interval の require は AssertionError で断る。
                with self.assertRaises(AssertionError) as caught:
                    formal_interval.inventory(relative)
                self.assertIn('artifact link leaves output directory', str(caught.exception))
            finally:
                os.chdir(saved)

    def test_formal_plan_self_test(self):
        # 表層の入力の再利用・合成の照合・比較の道具の自己検査を、work の方針の自己検査から走らせる。
        result = execute([sys.executable, '-B', 'scripts/check/formal_plan.py', '--self-test'], ROOT)
        self.assertEqual(result.returncode, 0, result.stdout[-2000:] + result.stderr[-2000:])
        self.assertIn('reuse verification:', result.stdout)
        self.assertIn('reuse driver:', result.stdout)

    def test_formal_interval_self_test(self):
        result = execute([sys.executable, '-B', 'scripts/check/formal_interval.py', '--self-test'], ROOT)
        self.assertEqual(result.returncode, 0, result.stdout[-2000:] + result.stderr[-2000:])
        self.assertIn('7 output files byte-identical', result.stdout)

    def test_formal_named_final(self):
        result = execute([sys.executable, '-B', 'formal/tests/test_named_final.py'], ROOT)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_formal_proof_compare_self_test(self):
        # 二つの全比較の合成の証明の交換を突き合わせる台本の、合格と不合格の場面を確かめる。
        result = execute([sys.executable, '-B', 'scripts/check/formal_proof_compare.py', '--self-test'], ROOT)
        self.assertEqual(result.returncode, 0, result.stdout[-2000:] + result.stderr[-2000:])
        self.assertIn('equal stores passed', result.stdout)
        self.assertIn('a proved row became unproved -> provedLost', result.stdout)

    def test_formal_reuse_ignored_files_are_unread(self):
        import formal_plan

        # 再利用の鍵の追跡ファイルの SHA-256 は .rs・.md・docs/・Cargo の設定を除く。
        # 再利用できる段が起動する台本と、同じ置き場の Python がそれらを読まないことを確かめる。
        reads = re.compile(r"\.rs\b|\.md\b|docs/|Cargo\.(?:toml|lock)|['\"]cargo['\"]")
        scripts = set()
        for stage, spec in formal_plan._gate_commands().items():
            if not formal_plan._reusable_stage(stage):
                continue
            for argument in spec.argv:
                # 段の引数は段の作業の場所（Lean の段は formal）から解決する。
                path = ROOT / spec.cwd / argument
                if path.suffix in ('.py', '.lean', '.awk') and path.is_file() and path.name != 'formal_plan.py':
                    scripts.add(path)
        self.assertTrue(any(path.suffix == '.lean' for path in scripts), 'no Lean script of a reusable stage')
        scripts.update(path for script in list(scripts) if script.suffix == '.py'
                       for path in script.parent.glob('*.py'))
        scripts.update((ROOT / 'formal/tests').glob('*.py'))
        scripts.update((ROOT / 'formal/tests').glob('*.lean'))
        scripts.add(ROOT / 'scripts/check/at_mutations.py')
        self.assertGreater(len(scripts), 10)
        found = []
        for path in sorted(scripts):
            text = path.read_text(encoding='utf-8')
            if path.suffix == '.lean':
                # Lean のコメント（入れ子の /- -/ と行の --）を除き、IO.FS で読むパスの文字列も調べる。
                while re.search(r'/-(?:(?!/-|-/).)*-/', text, re.DOTALL):
                    text = re.sub(r'/-(?:(?!/-|-/).)*-/', lambda match: '\n' * match.group().count('\n'), text,
                                  flags=re.DOTALL)
            comment = '--' if path.suffix == '.lean' else '#'
            for number, line in enumerate(text.splitlines(), 1):
                if reads.search(line.split(comment, 1)[0]):
                    found.append(f'{path.relative_to(ROOT)}:{number}: {line.strip()}')
        self.assertEqual(found, [], 'update formal_plan._reuse_ignored before a reusable stage reads these files')

    def test_formal_remaining_batch3_main_order(self):
        # 四群の直接検査とは別に、最終入口からの呼び忘れと順序の退行を検出する。
        source = ROOT / 'crates/benitoite/tests/desugar_export/check_named.py'
        tree = ast.parse(source.read_text(encoding='utf-8'))
        main = next(node for node in tree.body
                    if isinstance(node, ast.FunctionDef) and node.name == 'main')
        calls = sorted((node for node in ast.walk(main) if isinstance(node, ast.Call)
                        and isinstance(node.func, ast.Name)), key=lambda node: node.lineno)
        remaining = [call for call in calls if call.func.id == 'check_remaining_batch3']
        routing = [call for call in calls if call.func.id == 'check_routing']
        self.assertEqual(len(remaining), 1, 'main must call check_remaining_batch3 once')
        self.assertEqual(len(routing), 1, 'main must call check_routing once')
        self.assertEqual([ast.dump(arg) for arg in remaining[0].args],
                         [ast.dump(ast.Name(id='directory', ctx=ast.Load()))])
        self.assertFalse(remaining[0].keywords)
        self.assertLess(calls.index(remaining[0]), calls.index(routing[0]),
                        'check_remaining_batch3 must precede check_routing')

    def test_formal_remaining_batch3_profiles_and_failure_propagation(self):
        # 実際の最終読者とbatch3読者をつなぎ、外部の比較実行ファイルだけを代える。
        # 表層・コアの意味は全比較の責任であり、ここでは四群の欠落と失敗の隠蔽を拒む。
        with tempfile.TemporaryDirectory(prefix='benitoite-final-batch3-policy-') as temporary:
            root = Path(temporary).resolve()
            for name in ('crates/benitoite/tests/desugar_export/check_named.py',
                         'crates/benitoite/tests/desugar_export/check_batch3.py',
                         'crates/benitoite/tests/desugar_export/batch3/manifest.json',
                         'formal/tests/test_batch3_exchange.py', 'formal/tests/test_named_exchange.py',
                         # 準備の拒否を読む分類の表。
                         'formal/tests/test_range_sources.py', 'formal/tests/p1_scope.py',
                         'formal/Benitoite/Exchange/standard/catalog.json',
                         *(f'formal/Benitoite/Exchange/StandardBodyBundles/{name}.lean'
                           for name in ('CoreLinks', 'CatalogKeys', 'Inventory'))):
                target = root / name
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(ROOT / name, target)
            catalog_bytes = (root / 'formal/Benitoite/Exchange/standard/catalog.json').read_bytes()
            catalog = json.loads(catalog_bytes)
            standard_table = dict(profile=catalog['profile'], revision=catalog['revision'],
                                  digest=hashlib.sha256(catalog_bytes).hexdigest())
            output = root / 'target/desugar-diff/policy'
            versions = {'corpus': 21, 'builtins': 10, 'stdlib': 10,
                        'coverage': 8, 'coverage-program': 9}
            # 期待する四群と件数は読者の列挙から算出しない。
            profiles = {
                'k3': {'scope': 5}, 'k4': {'range': 7},
                'm1': {'binary-minimal': 4, 'result': 13, 'user-result': 14},
                't3': {'higher-order': 3, 'super-paths': 3, 'failure': 3},
            }
            probe = 'preparation-policy'
            probe_inputs = {'rejected-probe': 1, 'accepted-probe': 1}
            for profile, names in {**profiles, probe: probe_inputs}.items():
                directory = output / 'batch3' / profile
                directory.mkdir(parents=True)
                inputs = []
                for name, count in names.items():
                    definitions = [{'scope': {'inScope': {'surface': {
                        'implementation': 'shared' if profile == 'm1' and name == 'result' and index < 6 else None
                    }}}} for index in range(count)]
                    inputs.append(dict(group='golden', name=name, excluded=[], definitions=definitions,
                                       impls=[], constants=[]))
                keys = [dict(group='golden', name=name) for name in names]
                program = [dict(item, matches=[], bindings=[]) for item in keys]
                coverage_count = {'k3': 0, 'k4': 1, 'm1': 7, 't3': 1, probe: 1}[profile]
                program[0]['matches'] = [{} for _ in range(coverage_count)]
                for name, data in {
                    'corpus': dict(inputs=inputs, standardTable=standard_table),
                    'builtins': dict(inputs=[dict(key, primitives=[]) for key in keys],
                                     standardTable=standard_table),
                    'stdlib': dict(inputs=[dict(key, functions=[], impls=[], standardRefs=(
                        [dict(kind='accessor', keys=['fn:123', 'Benitoite.Range.CheckedInteger.minimum'])]
                        if profile == 'k4' else [])) for key in keys], standardTable=standard_table),
                    'coverage': dict(cases=[{}]),
                    'coverage-program': dict(inputs=program),
                }.items():
                    (directory / (name + '.json')).write_text(json.dumps(dict(data, version=versions[name])))
            bin_dir = root / 'formal/.lake/build/bin'
            bin_dir.mkdir(parents=True)
            observer = '''
import json, os, sys
from pathlib import Path
tool = Path(sys.argv[0]).name
source = Path(sys.argv[1])
profile = source.parent.name
if source.name == 'accessor-collision.json':
    sys.stderr.write('surfaceCheck: input declaration overlaps standard key: fn:123\\n')
    sys.exit(2)
with open(os.environ['POLICY_LOG'], 'a') as log:
    log.write(json.dumps([profile, tool, *sys.argv[1:]]) + '\\n')
if os.environ.get('POLICY_FAIL_PROFILE') == profile:
    sys.exit(17)
gap = 'data declaration disagrees with the standard table: [Scope.ScopeError]'
reject = profile == 'preparation-policy' and os.environ.get('POLICY_PREPARATION_REJECTION') == '1'
if reject and tool == 'surfaceCheck' and sys.argv[-2] == 'rejected-probe':
    print('surfaceCheck: ' + gap, file=sys.stderr)
    sys.exit(2)
data = json.loads(source.read_text())
if tool == 'desugarDiff':
    count = sum(len(i['definitions']) for i in data['inputs'])
    report = dict(mismatches=[], golden=dict(definitions=dict(matched=count, mismatched=0, outside=0, excluded=0)))
elif tool == 'builtinCheck':
    report = dict(errors=[], summaryMismatchCount=0, checkedInputs=len(data['inputs']))
elif tool == 'surfaceCheckAll':
    count = sum(sum(d['scope']['inScope']['surface']['implementation'] is None for d in i['definitions'])
                + len({d['scope']['inScope']['surface']['implementation'] for d in i['definitions']
                       if d['scope']['inScope']['surface']['implementation'] is not None}) for i in data['inputs'])
    errors = [dict(reason=gap, group='golden', input='rejected-probe')] if reject else []
    report = dict(counts=dict(matched=count-len(errors), mismatched=0, outOfScope=0, tailMatchNormalized=0,
                              lazyRestriction=0, preparationFailure=len(errors)),
                  preparationErrors=errors, outcomes=[], standardBodies=dict(checked=0, tailNotCompared=0),
                  tailMatchAgrees=True, tailMatches=0, replacements=0)
elif tool == 'surfaceCheck':
    report = dict(group='golden', input=sys.argv[-2], result=dict(ok=True))
else:
    count = len(data['cases']) if tool == 'coverageDiff' else sum(len(i['matches']) + len(i['bindings']) for i in data['inputs'])
    report = dict(matched=count, mismatched=0, outOfScope=0, fuelExhausted=0)
Path(sys.argv[-1]).write_text(json.dumps(report))
if reject and tool == 'surfaceCheckAll':
    sys.exit(2)
sys.exit(1 if tool == 'coverageProgramDiff' and count == 0 else 0)
'''
            tools = ('coverageDiff', 'coverageProgramDiff', 'desugarDiff', 'builtinCheck',
                     'surfaceCheck', 'surfaceCheckAll')
            for tool in tools:
                target = bin_dir / tool
                target.write_text('#!' + sys.executable + '\n' + observer)
                target.chmod(0o755)
            log = root / 'calls.jsonl'
            env = dict(os.environ, POLICY_LOG=str(log))
            env.pop('POLICY_FAIL_PROFILE', None)
            command = [sys.executable, '-B', '-c',
                       "import runpy,sys; from pathlib import Path; "
                       "runpy.run_path(sys.argv[1])['check_remaining_batch3'](Path(sys.argv[2]))",
                       str(root / 'crates/benitoite/tests/desugar_export/check_named.py'), str(output)]
            result = execute(command, root, env)
            self.assertEqual(result.returncode, 0, result.stderr)
            calls = [json.loads(line) for line in log.read_text().splitlines()]
            for profile, names in profiles.items():
                selected = [call for call in calls if call[0] == profile]
                self.assertEqual([call[1] for call in selected],
                                 [*tools[:4], *(['surfaceCheck'] * len(names)), 'surfaceCheckAll'])
                for call in selected:
                    self.assertEqual(Path(call[2]).parent, output / 'batch3' / profile)
                    if call[1] in ('desugarDiff', 'builtinCheck'):
                        directory = output / 'batch3' / profile
                        self.assertEqual(call[2:-1], [str(directory / f'{name}.json')
                                                      for name in ('corpus', 'builtins', 'stdlib')])
            for profile in profiles:
                with self.subTest(failure=profile):
                    log.unlink()
                    result = execute(command, root, dict(env, POLICY_FAIL_PROFILE=profile))
                    self.assertNotEqual(result.returncode, 0, result.stderr)
                    self.assertIn('got 17', result.stderr)
                    actual = [json.loads(line) for line in log.read_text().splitlines()]
                    first = next(index for index, call in enumerate(calls) if call[0] == profile)
                    # 一時の報告先は毎回変わるため、入力とツールの呼び出し列を照合する。
                    self.assertEqual([call[:-1] for call in actual], [call[:-1] for call in calls[:first + 1]])

            manifest_path = root / 'crates/benitoite/tests/desugar_export/batch3/manifest.json'
            manifest = json.loads(manifest_path.read_text())
            for recorded, observed in ((True, True), (True, False), (False, True)):
                with self.subTest(recorded=recorded, observed=observed):
                    expected = dict(inputs=probe_inputs, definitions=2, surfaceChecks=2,
                                    coverageCases=1, programCoverageCases=1)
                    if recorded:
                        expected['preparationRejected'] = {'rejected-probe': ['Scope.ScopeError.At']}
                    manifest['profiles'][probe] = expected
                    manifest_path.write_text(json.dumps(manifest))
                    report = root / 'preparation-report.json'
                    report.unlink(missing_ok=True)
                    log.unlink()
                    result = execute(
                        [sys.executable, '-B', 'crates/benitoite/tests/desugar_export/check_batch3.py',
                         '--rust-dir', str(output / 'batch3' / probe), '--report', str(report)],
                        root, dict(env, POLICY_PREPARATION_REJECTION=str(int(observed))))
                    actual = [json.loads(line)[1] for line in log.read_text().splitlines()]
                    self.assertEqual(actual, [*tools[:4], 'surfaceCheck', 'surfaceCheck', 'surfaceCheckAll'])
                    if recorded == observed:
                        self.assertEqual(result.returncode, 0, result.stderr)
                        comparison = json.loads(report.read_text())
                        self.assertEqual(comparison['preparation_rejected'], ['rejected-probe'])
                        full, = comparison['results']['surfaceCheckAll']
                        self.assertEqual(full['counts']['matched'], 1)
                        self.assertEqual(full['classified']['causes'], ['Scope.ScopeError.At'])
                    else:
                        self.assertEqual(result.returncode, 1, result.stderr)
                        self.assertIn('single-input rejections differ from the manifest', result.stderr)
                        self.assertFalse(report.exists())

    def test_formal_output_directory_isolation(self):
        # 本物の準備入口へ、.. とリンクを含む出力先を渡す。内容の字面は検査しない。
        with tempfile.TemporaryDirectory(prefix='benitoite-formal-paths-') as temporary:
            root = Path(temporary).resolve()
            helper = root / 'scripts/check/formal_interval.py'
            helper.parent.mkdir(parents=True)
            shutil.copy2(ROOT / 'scripts/check/formal_interval.py', helper)
            shutil.copy2(ROOT / 'scripts/check/interval_artifacts.py', helper.with_name('interval_artifacts.py'))
            interval = root / 'target/interval-diff/run'
            desugar = root / 'target/desugar-diff/run'
            coverage = root / 'target/coverage-diff/run'
            def prepare(path, other=desugar):
                return execute([sys.executable, '-B', str(helper), 'prepare', '--interval-dir', str(path),
                                '--desugar-dir', str(other), '--coverage-dir', str(coverage)], root)
            for path, other in [(interval, interval), (interval, interval/'nested'),
                                (interval, interval.parent), (root/'elsewhere', desugar),
                                (interval/'../../desugar-diff/run', desugar)]:
                with self.subTest(path=path, other=other):
                    self.assertNotEqual(prepare(path, other).returncode, 0)
                    self.assertFalse(interval.exists())
            self.assertEqual(prepare(interval).returncode, 0)
            (root/'target/interval-diff/link').symlink_to(desugar, target_is_directory=True)
            self.assertNotEqual(prepare(root/'target/interval-diff/link').returncode, 0)
            (interval/'old-report.json').write_text('{}')
            self.assertNotEqual(prepare(interval).returncode, 0)

    def test_formal_input_manifest_rejects_changed_and_missing_files(self):
        # 実ファイルの同定を境界にする。比較器は起動せず、入力を実際に壊して検査する。
        helper = runpy.run_path(str(ROOT/'scripts/check/formal_interval.py'))
        with tempfile.TemporaryDirectory(prefix='benitoite-formal-inputs-') as temporary:
            root = Path(temporary).resolve()
            roots = {name: root/name for name in ('interval', 'desugar', 'coverage')}
            for directory in roots.values():
                directory.mkdir()
            source = roots['desugar']/'corpus.json'
            source.write_text('{"inputs":[1]}')
            report = roots['interval']/'report.json'
            report.write_text('{"matched":true}')
            artifacts = helper['inventory'](roots)
            helper['write'](roots['interval']/'input-manifest.json',
                            dict(kind='formal-interval-inputs', version=1, artifacts=artifacts))
            helper['verify_inputs'](roots)
            for path in (source, report):
                original = path.read_bytes()
                path.write_bytes(original + b' ')
                with self.assertRaisesRegex(AssertionError, 'hash differs'):
                    helper['verify_inputs'](roots)
                path.unlink()
                with self.assertRaisesRegex(AssertionError, 'missing'):
                    helper['verify_inputs'](roots)
                path.write_bytes(original)
            helper['verify_inputs'](roots)

    def test_formal_collect_preserves_shared_inputs_without_copying(self):
        helper = runpy.run_path(str(ROOT/'scripts/check/formal_interval.py'))
        with tempfile.TemporaryDirectory(prefix='benitoite-formal-shared-') as temporary:
            root = Path(temporary).resolve()
            roots = {name: root/name for name in ('interval', 'desugar', 'coverage')}
            for directory in roots.values():
                directory.mkdir()
            for stem in ('named-programs', 'independent-program'):
                directory = roots['desugar']/(stem+'-interval')
                directory.mkdir()
                row = dict(group='golden', name=stem, payload='x'*32768)
                helper['write'](roots['desugar']/(stem+'-corpus.json'), dict(inputs=[row]))
                for filename in helper['SOURCE_FILES']:
                    helper['write'](directory/filename, dict(kind=filename, inputs=[row]))
            helper['collect'](roots)
            for filename in helper['SOURCE_FILES']:
                shared = roots['interval']/'programs'/filename
                self.assertEqual(helper['read'](shared)['inputs'],
                                 [dict(group='golden', name=stem, payload='x'*32768)
                                  for stem in ('named-programs', 'independent-program')])
                self.assertEqual(list(helper['input_rows'](shared)), helper['read'](shared)['inputs'])
                self.assertLess(shared.stat().st_size, 1024)
            # 最終照合の要約とfuelの記録は配列であり、索引と取り違えない。
            summary = roots['interval']/'real-source-summary.json'
            helper['write'](summary, [dict(comparedBodies='1')])
            self.assertEqual(helper['read'](summary), [dict(comparedBodies='1')])
            helper['verify_inputs'](roots)
            source = roots['desugar']/'named-programs-interval/interval-material.json'
            source.write_text(source.read_text().replace('x', 'y'))
            with self.assertRaisesRegex(AssertionError, 'hash differs'):
                helper['verify_inputs'](roots)

    def test_formal_source_evidence_and_negative_requirements(self):
        # 外部成果物の関門。Bottom だけ・警告だけ・独立入力だけの根拠を区別する。
        helper = runpy.run_path(str(ROOT/'scripts/check/formal_interval.py'))
        sources, evidence = [], []
        for name in helper['SOURCE_DIRS']:
            returns = dict.fromkeys(helper['RETURN_COUNTS'], 0)
            sources.append(dict(nonBottomInformativeBodies=0, userWarnings=1,
                negativeCases=sorted(helper['NEGATIVE_ALL']-helper['NEGATIVE_ABSENT'][name]),
                independentCandidates=0, phaseStops=[], excluded=[],
                bodyReturns=returns.copy(), independentReturns=returns.copy()))
            evidence.append(dict(nonBottomInformativeBodies=0, userWarnings=1, nonTopIndependentInputs=0,
                bodyReturns=returns.copy(), independentReturns=returns.copy()))
        sources[0]['nonBottomInformativeBodies'] = evidence[0]['nonBottomInformativeBodies'] = 1
        for row in (sources[0], evidence[0]):
            row['bodyReturns']['unsupported'] = 1
        check = helper['require_source_evidence']
        with self.assertRaisesRegex(AssertionError, 'no non-Top return range'):
            check(sources, evidence)
        for row in (sources[0], evidence[0]):
            row['independentReturns']['nonTop'] = 1
        check(sources, evidence)
        sources[0]['nonBottomInformativeBodies'] = evidence[0]['nonBottomInformativeBodies'] = 0
        with self.assertRaisesRegex(AssertionError, 'across source collections'):
            check(sources, evidence)
        sources[0]['nonBottomInformativeBodies'] = evidence[0]['nonBottomInformativeBodies'] = 1
        sources[1]['userWarnings'] = evidence[1]['userWarnings'] = 0
        with self.assertRaisesRegex(AssertionError, 'identity: no non-Bottom'):
            check(sources, evidence)
        evidence[1]['nonTopIndependentInputs'] = 1
        check(sources, evidence)
        for index, source in enumerate(sources):
            for case in list(source['negativeCases']):
                with self.subTest(directory=helper['SOURCE_DIRS'][index], case=case):
                    source['negativeCases'].remove(case)
                    with self.assertRaisesRegex(AssertionError, 'required negative cases missing'):
                        check(sources, evidence)
                    source['negativeCases'].append(case)

    def test_legacy_contract(self):
        fixture = json.loads(FIXTURE.read_text())
        for name, arguments, change in legacy_cases():
            with self.subTest(name=name):
                if change:
                    self.box.put(change, '// fixture\n')
                base = 'missing-policy-base' if name.startswith('auto-missing-base') else self.box.base
                try:
                    actual = self.box.observe(['--base', base, *arguments])
                    self.assertEqual(actual, fixture['cases'][name])
                finally:
                    if change:
                        (self.box.root / change).unlink()

    def test_python_syntax_excludes_historical_tools(self):
        # 保管資料は実行対象に含めず、現役の構文エラーは引き続き拒否する。
        historical = 'docs/2026-10-19-test/historical-tools/named-arguments-migrate/tools/named-arguments-migrate/broken.py'
        live = 'tools/source-migrate/broken.py'
        self.box.put(historical, 'def broken(\n')
        try:
            result = self.box.check('--level', 'work', '--only', 'python_syntax')
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.box.put(live, 'def broken(\n')
            result = self.box.check('--level', 'work', '--only', 'python_syntax')
            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn(live, result.stderr)
        finally:
            (self.box.root / historical).unlink()
            (self.box.root / live).unlink(missing_ok=True)

    def test_adoption_syntax_after_archive_move(self):
        active = self.box.root / ADOPTION_SCRIPT
        saved = active.read_text(encoding='utf-8')
        active.unlink()
        try:
            result = self.box.check('--level', 'work', '--only', 'python_syntax')
            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn('missing Python source', result.stderr)
            self.box.put(ARCHIVED_ADOPTION_SCRIPT, saved)
            result = self.box.check('--level', 'work', '--only', 'python_syntax')
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            for s10 in (S10_SCRIPT, ARCHIVED_S10_SCRIPT):
                try:
                    self.box.put(s10, 'def broken(\n')
                    result = self.box.check('--level', 'work', '--only', 'python_syntax')
                    self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                    self.assertIn(s10, result.stderr)
                finally:
                    (self.box.root / s10).unlink(missing_ok=True)
            self.box.put(ARCHIVED_ADOPTION_SCRIPT, 'def broken(\n')
            result = self.box.check('--level', 'work', '--only', 'python_syntax')
            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn(ARCHIVED_ADOPTION_SCRIPT, result.stderr)
        finally:
            (self.box.root / ARCHIVED_ADOPTION_SCRIPT).unlink(missing_ok=True)
            self.box.put(ADOPTION_SCRIPT, saved)

    def test_policy_selection_and_shell_syntax(self):
        for name in ('check.sh', 'check-heap.sh', 'check-formal.sh', 'check-formal-worker.sh'):
            result = execute(['bash', '-n', str(ROOT / 'scripts' / name)], ROOT)
            self.assertEqual(result.returncode, 0, result.stderr)
        for changed in ('scripts/check.sh', 'scripts/check/run_ignored.py',
                        'scripts/check/formal_proof_compare.py',
                        'scripts/check/fixtures/new-fixture.json', 'scripts/check-heap.sh',
                        'scripts/check-formal.sh', 'scripts/check-formal-worker.sh'):
            with self.subTest(changed=changed):
                path = self.box.root / changed
                before = path.read_bytes() if path.exists() else None
                self.box.put(changed, (before.decode() if before else '') + '\n# change\n')
                try:
                    result = self.box.check('--level', 'work', '--base', self.box.base, '--dry-run')
                    self.assertEqual(result.returncode, 3 if changed == 'scripts/check-heap.sh' else 0,
                                     result.stdout + result.stderr)
                    if changed in ('scripts/check.sh', 'scripts/check/run_ignored.py',
                                   'scripts/check/formal_proof_compare.py',
                                   'scripts/check/fixtures/new-fixture.json'):
                        self.assertIn('[policy_selftest]', result.stdout)
                        self.assertNotIn('== stop:', result.stdout)
                    elif changed == 'scripts/check-heap.sh':
                        self.assertIn('== stop:', result.stdout)
                    else:
                        selected = re.findall(r'^   \[([a-z_]+)\]', result.stdout, re.MULTILINE)
                        self.assertEqual(selected, ['heading_refs', 'formal_build'], result.stdout)
                        self.assertNotIn('== stop:', result.stdout)
                    self.assertEqual(self.box.calls(), [])
                finally:
                    if before is None:
                        path.unlink()
                    else:
                        path.write_bytes(before)
        result = self.box.check('--base', 'missing-base', '--only', 'policy_selftest', '--dry-run')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('[policy_selftest]', result.stdout)
        self.assertEqual(self.box.calls(), [])

    def test_heading_ref_check_reads_design_and_rejects_bad_targets(self):
        chapter_id = '09-99'
        chapter = 'docs/design/09-fixture/09-99-fixture.md'
        translated = 'docs/ja/design/09-fixture/09-99-fixture.md'
        source = 'crates/benitoite/src/example.rs'
        lean = 'formal/Example.lean'
        frozen = 'tools/syntax-measure/variants/V00/example.md'
        plain = '// 設計書 09-99 の\n// '
        old_heading = '旧節'
        directories = [self.box.root / Path(name).parent for name in (chapter, translated, frozen)]
        directories.append(directories[-1].parent)
        created = [directory for directory in directories if not directory.exists()]
        try:
            self.box.put(chapter, '### Existing section\n#### Related section\n'
                         '```text\n### Fenced section\n```\n')
            self.box.put(translated, f'### {old_heading}\n')
            self.box.put(frozen, f'「{old_heading}」\n')
            self.box.put(lean, f'-- 設計書 {chapter_id}「Existing section」\n')
            self.box.put(source, plain + '「Existing\n// section」。説明は同「Related section」。\n'
                         f'// 規則の名前の例は `{old_heading}`。\n'
                         '// spec: 01-02 EBNF notation\n')
            arguments = ['--level', 'work', '--only', 'heading_refs']
            result = self.box.check(*arguments)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.box.put(lean, f'-- 設計書 {chapter_id}「Missing Lean section」\n')
            self.box.put(source, plain + '「Fenced section」。説明は同「Missing section」。\n'
                         f'// 単独の参照は「{old_heading}」。\n'
                         '// spec: 01-02 Missing marker target\n')
            result = self.box.check(*arguments)
            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn(f'{source}:2: comment heading not found: 09-99 Fenced section', result.stderr)
            self.assertIn(f'{source}:2: comment heading not found: 09-99 Missing section', result.stderr)
            self.assertIn(f'{source}:3: obsolete heading without a chapter: {old_heading}', result.stderr)
            self.assertIn(f'{source}:4: marker heading not found: 01-02 Missing marker target', result.stderr)
            self.assertIn(f'{lean}:1: comment heading not found: 09-99 Missing Lean section', result.stderr)
            self.assertEqual(self.box.calls(), [])
        finally:
            for name in (chapter, translated, source, lean, frozen):
                (self.box.root / name).unlink(missing_ok=True)
            for directory in created:
                if directory.exists():
                    directory.rmdir()

    def test_heading_ref_check_rejects_empty_source_inventory(self):
        root = self.box.root / 'empty-fixture'
        try:
            for design in ('docs/design', 'docs/ja/design'):
                self.box.put(f'empty-fixture/{design}/README.md', '# Fixture\n')
            result = execute([sys.executable, '-B', 'scripts/check/check_headings.py', '--root', str(root)],
                             self.box.root, self.box.env)
            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn('no design heading references found', result.stderr)
        finally:
            if root.exists():
                shutil.rmtree(root)

    def test_stop_guidance_preserves_units_base_and_targets(self):
        changes = ('unknown.input', 'crates/benitoite/src/change.rs', 'Cargo.toml',
                   'tools/source-migrate/change.py')
        for path in changes:
            self.box.put(path, '// changed\n')
        try:
            for level in ('work', 'change'):
                args = ['--test', 'golden'] if level == 'work' else []
                result = self.box.check('--level', level, '--base', self.box.base, *args, '--dry-run')
                self.assertEqual(result.returncode, 3, result.stdout + result.stderr)
                self.assertIn('     scripts/check.sh --level ', result.stdout)
                suggested = next(line.strip() for line in result.stdout.splitlines()
                                 if line.startswith('     scripts/check.sh --level '))
                command = shlex.split(suggested)[1:]
                self.assertEqual(command[:4], ['--level', level, '--base', self.box.base])
                selected = set(re.findall(r'^   \[([a-z_]+)\]', result.stdout, re.MULTILINE))
                self.assertEqual(set(command[command.index('--only') + 1].split(',')), selected)
                self.assertTrue({'licenses', 'python_syntax', 'migrate_selftests'} <= selected)
                self.assertIn('legacy set (not the change/release set)', result.stdout)
                self.assertIn(f'Available checks for {level}:', result.stdout)
                self.assertEqual(self.box.calls(), [])
                resumed = self.box.check(*command, '--dry-run')
                self.assertEqual(resumed.returncode, 0, resumed.stdout + resumed.stderr)
                self.assertEqual(set(re.findall(r'^   \[([a-z_]+)\]', resumed.stdout, re.MULTILINE)), selected)
                self.assertEqual(self.box.calls(), [])
        finally:
            for path in changes:
                (self.box.root / path).unlink()

    def test_empty_work_reports_no_changed_files(self):
        result = self.box.check('--level', 'work', '--base', self.box.base, '--dry-run')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('nothing to check: no changed files', result.stdout)
        self.assertEqual(self.box.calls(), [])

    def test_external_failures_stop_execution(self):
        # 最初・途中・最後の失敗を、本物の入口と外部プロセスの記録で観察する。
        success = self.box.observe(['--only', 'rust,release_stack,formal,heap'])
        self.assertEqual(success['exit'], 0, success)
        for index in (1, 3, len(success['calls'])):
            with self.subTest(index=index):
                self.box.env['POLICY_FAIL'] = str(index)
                try:
                    result = self.box.check('--only', 'rust,release_stack,formal,heap')
                    self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                    self.assertNotIn('all checks passed', result.stdout)
                    self.assertEqual(self.box.calls(), success['calls'][:index])
                finally:
                    self.box.env.pop('POLICY_FAIL')

    def test_default_switches_to_work_and_stops_with_three(self):
        expected = [
            ['cargo', 'fmt', '--all', '--check'],
            ['cargo', 'clippy', '-p', 'benitoite', '--lib', '--tests',
             '--examples', '--no-default-features', '--features', 'gc-mark-sweep'],
            ['cargo', 'test', '-p', 'benitoite', '--lib'],
            ['cargo', 'test', '-p', 'benitoite', '--test', '*'],
            ['cargo', 'run', '-q', '-p', 'benitoite', '--example', 'gen_skill'],
        ]
        heap_lint = ['cargo', 'clippy', '--workspace', '--all-targets', '--no-default-features',
                     '--features', 'gc-mark-sweep,heap-verify,alloc-stats']
        fixture = json.loads(FIXTURE.read_text())
        for name, arguments, change in automatic_cases():
            with self.subTest(name=name):
                if change:
                    self.box.put(change, '// fixture\n')
                missing = name.startswith('auto-missing-base')
                stopped = missing or name.startswith('auto-unclassified')
                base = 'missing-policy-base' if missing else self.box.base
                try:
                    actual = self.box.observe(['--base', base, *arguments])
                    self.assertEqual(actual['exit'], 3 if stopped else 0, actual)
                    self.assertIn('level work', actual['plan'])
                    calls = []
                    if not arguments and not stopped:
                        if name == 'auto-rust':
                            calls = expected
                        elif name == 'auto-heap':
                            calls = [*expected[:2], heap_lint, *expected[2:4], ['cargo', 'test', '--workspace', '--doc'], *expected[4:], ['check-heap.sh']]
                    self.assertEqual(actual['calls'], calls)
                    self.assertEqual(bool(actual['stops']), stopped)
                    if name.startswith(('auto-rust', 'auto-heap')):
                        self.assertIn('[lib_default]', actual['plan'])
                        self.assertIn('[tests_related]', actual['plan'])
                        self.assertNotIn('[long', actual['plan'])
                        if not arguments:
                            self.assertEqual(actual['python_commands'], [
                                ['python3', 'tools/spec-coverage/spec_coverage.py', '--self-test'],
                                ['python3', 'tools/spec-coverage/spec_coverage.py'],
                            ])
                    if name.startswith('auto-documents'):
                        self.assertEqual(actual['calls'], fixture['cases'][name]['calls'])
                    if stopped:
                        result = self.box.check('--base', base, *arguments, '--test', 'golden')
                        self.assertEqual(result.returncode, 3, result.stdout + result.stderr)
                        self.assertEqual(self.box.calls(), [])
                finally:
                    if change:
                        (self.box.root / change).unlink()

    def test_argument_errors_are_two_without_execution(self):
        invalid = [
            ['--level'], ['--only'], ['--base'], ['--test'],
            ['--level', ''], ['--only', ''], ['--base', ''], ['--test', ''],
            ['--level', 'unknown'],
            ['--level', 'change', '--test', 'golden'],
            ['--level', 'release', '--test', 'golden'],
            ['--level', 'change', '--only', 'lib_default'],
            ['--level', 'change', '--only', 'rust'],
            ['--level', 'change', '--only', 'heap_local'],
            ['--level', 'release', '--only', 'test_default_all'],
            ['--level', 'release', '--full'],
            ['--full', '--only', 'rust'], ['--full', '--none'],
            ['--only', 'rust', '--none'], ['--level', 'work', '--full'],
            ['--level', 'work', '--none'], ['--none', '--test', 'a'],
            ['--full', '--test', 'a'], ['--only', 'rust', '--test', 'a'],
            ['--only', ',rust'], ['--only', 'rust,'], ['--only', 'rust,,heap'],
            ['--level', 'work', '--only', 'fmt lint_default'],
            ['--level', 'stage'], ['--level', 'stage', '--only', 'lib_default'],
            ['--level', 'work', '--only', 'rust'],
            ['--level', 'work', '--only', 'test_default_all'],
            ['--level', 'work', '--only', 'tests_related'],
            ['--level', 'stage', '--only', 'tests_related'],
            ['--level', 'work', '--only', 'heap_local'],
            ['--level', 'stage', '--only', 'stress_local'],
            ['--level', 'work', '--only', 'fmt', '--test', 'a'],
            ['--level', 'stage', '--only', 'policy_selftest', '--test', 'a'],
            ['--level', 'work', '--only', 'tests_related', '--test', 'a', '--test', 'a'],
            ['--test', 'unused', '--base', self.box.base],
        ]
        for option, value in [('--full', None), ('--none', None), ('--dry-run', None),
                              ('--only', 'rust'), ('--base', self.box.base), ('--level', 'work')]:
            pair = [option] if value is None else [option, value]
            invalid.append(pair + pair)
        for arguments in invalid:
            for dry in ([], ['--dry-run']) if '--dry-run' not in arguments else ([],):
                with self.subTest(arguments=arguments, dry=dry):
                    result = self.box.check(*arguments, *dry)
                    self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
                    self.assertNotIn('== stop:', result.stdout)
                    self.assertTrue(result.stderr.startswith(('error: ', 'unknown check name: ')), result.stderr)
                    self.assertEqual(self.box.calls(), [])

    def test_named_targets_partial_selection_and_containment(self):
        arguments = ['--level', 'work', '--base', 'missing-base', '--only',
                     'lib_default,tests_related,spec_examples,reference_examples,skill_docs,fmt,fmt',
                     '--test', 'spec_examples', '--test', 'skill_docs']
        self.box.put('unknown.input', 'unclassified\n')
        try:
            plan = self.box.check(*arguments, '--dry-run')
            self.assertEqual(plan.returncode, 0, plan.stderr)
            self.assertIn('partial selection', plan.stdout)
            self.assertIn('changed files not classified', plan.stdout)
            self.assertIn('omitted: spec_examples skill_docs', plan.stdout)
            self.assertEqual(self.box.calls(), [])
            result = self.box.check(*arguments)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(self.box.calls(), [
                ['cargo', 'fmt', '--all', '--check'],
                ['cargo', 'test', '-p', 'benitoite', '--lib'],
                ['cargo', 'test', '-p', 'benitoite', '--test', 'spec_examples', '--test', 'skill_docs'],
                ['cargo', 'test', '-q', '-p', 'benitoite', '--test', 'reference_examples'],
            ])
            for level in ('work', 'stage'):
                args = ['--level', level, '--only', 'tests_related,heap_local,stress_local',
                        '--test', 'not_a_real_target', '--test', 'name with spaces;$(false)']
                result = self.box.check(*args, '--dry-run')
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(self.box.calls(), [])
                result = self.box.check(*args)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(self.box.calls(), [
                    ['cargo', 'test', '-p', 'benitoite', *config, '--test', 'not_a_real_target',
                     '--test', 'name with spaces;$(false)']
                    for config in ([], ['--no-default-features', '--features', 'gc-mark-sweep,heap-verify'],
                                   ['--no-default-features', '--features', 'gc-mark-sweep,heap-verify,gc-stress'])
                ])
            self.box.env['POLICY_FAIL'] = '1'
            try:
                result = self.box.check('--level', 'stage', '--only', 'tests_related',
                                        '--test', 'missing_target')
                self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                self.assertNotIn('selected checks passed', result.stdout)
                self.assertEqual(len(self.box.calls()), 1)
            finally:
                self.box.env.pop('POLICY_FAIL')
        finally:
            (self.box.root / 'unknown.input').unlink()

    def test_work_diff_range_includes_staged_untracked_deleted_and_renamed(self):
        # 改名の旧パスを分類しない実装なら、spec_tally と spec_examples が消える。
        path = 'docs/design/01-spec/01-02-syntax.md'
        renamed = 'docs/moved-syntax.md'
        self.box.git('mv', path, renamed)
        self.box.put('crates/benitoite/src/staged.rs', '// staged\n')
        self.box.git('add', 'crates/benitoite/src/staged.rs')
        self.box.put('docs/reference/benitoite.md', 'untracked input\n')
        self.box.git('rm', 'deny.toml')
        try:
            for level in ('work', 'change'):
                args = ['--test', 'golden'] if level == 'work' else []
                result = self.box.check('--level', level, '--base', self.box.base, *args, '--dry-run')
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertIn('(5 changed file(s))', result.stdout)
                units = ('fmt', 'lint_default', 'lib_default', 'tests_related', 'source_rules',
                         'skill_generated', 'spec_tally', 'heading_refs', 'spec_examples', 'reference_examples',
                         'skill_docs', 'licenses') if level == 'work' else (
                             'fmt', 'lint_default', 'lint_heap', 'test_default_all', 'test_heap_all',
                             'test_stress', 'doc_default', 'source_rules', 'skill_generated',
                             'spec_tally', 'heading_refs', 'licenses', 'long_only')
                for unit in units:
                    self.assertIn('[' + unit + ']', result.stdout)
                if level == 'work':
                    self.assertIn('because of ' + path, result.stdout)
                else:
                    # 改名の旧パスの分類で選ばれた文書例は、全件検査へ包含される。
                    self.assertIn('omitted: spec_examples reference_examples skill_docs (included by test_default_all', result.stdout)
                self.assertEqual(self.box.calls(), [])
        finally:
            self.box.git('reset', '--hard', self.box.base)
            for extra in ('crates/benitoite/src/staged.rs', 'docs/reference/benitoite.md'):
                (self.box.root / extra).unlink(missing_ok=True)

        self.box.put('crates/benitoite/src/committed.rs', '// committed\n')
        self.box.git('add', 'crates/benitoite/src/committed.rs')
        self.box.git('-c', 'user.name=Policy Test', '-c', 'user.email=policy@example.invalid',
                     '-c', 'commit.gpgsign=false', 'commit', '-qm', 'second fixture base')
        newer = self.box.git('rev-parse', 'HEAD').stdout.strip()
        try:
            for base, count in ((self.box.base, 1), (newer, 0)):
                for level, check in (('work', 'lib_default'), ('change', 'test_default_all')):
                    result = self.box.check('--level', level, '--base', base, '--dry-run')
                    self.assertEqual(result.returncode, 0, result.stderr)
                    self.assertIn(f'({count} changed file(s))', result.stdout)
                    self.assertEqual('[' + check + ']' in result.stdout, bool(count))
                    self.assertEqual(self.box.calls(), [])
        finally:
            self.box.git('reset', '--hard', self.box.base)

    def test_work_failures_at_first_middle_and_last_command(self):
        args = ['--level', 'work', '--only', 'fmt,lib_default,tests_related,skill_generated,heap_local,formal_build,heap_checks',
                '--test', 'golden']
        success = self.box.check(*args)
        self.assertEqual(success.returncode, 0, success.stderr)
        calls = self.box.calls()
        self.assertEqual(len(calls), 7)
        for index in (1, 4, len(calls)):
            self.box.env['POLICY_FAIL'] = str(index)
            try:
                result = self.box.check(*args)
                self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                self.assertNotIn('selected checks passed', result.stdout)
                self.assertEqual(self.box.calls(), calls[:index])
            finally:
                self.box.env.pop('POLICY_FAIL')

    def test_work_mapping_and_all_integration_containment(self):
        rust = {'fmt', 'lint_default', 'lib_default', 'tests_related', 'source_rules',
                'skill_generated', 'spec_tally'}
        cases = [
            ('docs/design/00-overview/00-03-roadmap.md', {'spec_tally'}),
            ('crates/benitoite/src/sample.rs', rust),
            ('crates/benitoite/examples/sample.rs', rust),
            ('fuzz/src/sample.rs', rust),
            *[(name, rust | {'licenses', 'advisories'}) for name in
              ('Cargo.toml', 'Cargo.lock', 'crates/benitoite/Cargo.toml', 'deny.toml')],
            *[(name, rust | {'advisories'}) for name in ('fuzz/Cargo.toml', 'fuzz/Cargo.lock')],
            ('formal/sample.lean', {'formal_build'}),
            ('crates/benitoite/tests/desugar_export/check_named.py', rust | {'policy_selftest'}),
            ('formal/tests/p1_scope.py', {'formal_build', 'policy_selftest'}),
            ('formal/tests/test_named_final.py', {'formal_build', 'policy_selftest'}),
            ('formal/reviews/sample.md', set()),
            ('scripts/release/about.hbs', {'licenses'}),
            ('tools/skill-eval/sample.py', {'python_syntax', 'migrate_selftests', 'skill_eval_selftest'}),
            ('tools/source-migrate/sample.py', {'python_syntax', 'migrate_selftests'}),
            (ADOPTION_SCRIPT, {'python_syntax', 'policy_selftest'}),
            (ARCHIVED_ADOPTION_SCRIPT, {'python_syntax', 'policy_selftest'}),
            (S10_SCRIPT, {'python_syntax', 'policy_selftest'}),
            (ARCHIVED_S10_SCRIPT, {'python_syntax', 'policy_selftest'}),
            (S10_SCRIPT.replace('acceptance.py', 'old_probe.rs'), {'policy_selftest'}),
            (ARCHIVED_S10_SCRIPT.replace('acceptance.py', 'old_probe.rs'), {'policy_selftest'}),
            ('docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10.05/adoption.jsonl', set()),
            ('docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10.05/evidence-only.json', set()),
            ('docs/2026-10-19-test/historical-tools/named-arguments-migrate/tools/named-arguments-migrate/old.py', set()),
            ('docs/2026-10-19-test/historical-tools/named-arguments-migrate/crates/benitoite/examples/named_arguments_inventory.rs', set()),
            ('tools/spec-coverage/sample.py', {'python_syntax', 'migrate_selftests', 'spec_tally'}),
            ('docs/design/01-spec/01-02-syntax.md', {'spec_examples', 'spec_tally', 'skill_generated', 'skill_docs'}),
            ('docs/design/02-impl/02-08-vm.md', set()),
            ('docs/reference/benitoite.md', {'reference_examples'}),
        ]
        heading_inputs = {
            'docs/design/00-overview/00-03-roadmap.md',
            'docs/design/01-spec/01-02-syntax.md', 'docs/design/02-impl/02-08-vm.md',
            'crates/benitoite/src/sample.rs', 'crates/benitoite/examples/sample.rs',
            'crates/benitoite/Cargo.toml', 'crates/benitoite/tests/desugar_export/check_named.py',
            'fuzz/src/sample.rs', 'fuzz/Cargo.toml', 'fuzz/Cargo.lock',
            'formal/sample.lean', 'formal/tests/p1_scope.py', 'formal/tests/test_named_final.py',
            'scripts/release/about.hbs', 'tools/skill-eval/sample.py',
            'tools/source-migrate/sample.py', 'tools/spec-coverage/sample.py',
        }
        for path, units in cases:
            file = self.box.root / path
            before = file.read_bytes() if file.exists() else None
            self.box.put(path, (before.decode() if before else '') + '\n# changed\n')
            try:
                result = self.box.check('--level', 'work', '--base', self.box.base, '--dry-run')
                self.assertEqual(result.returncode, 0, result.stderr)
                selected = set(re.findall(r'^   \[([a-z_]+)\]', result.stdout, re.MULTILINE))
                extra = {'heading_refs'} if path in heading_inputs else set()
                self.assertEqual(selected, units | extra, result.stdout)
                self.assertEqual(self.box.calls(), [])
            finally:
                if before is None:
                    file.unlink()
                else:
                    file.write_bytes(before)

        self.box.put('crates/benitoite/src/change.rs', '// rust\n')
        self.box.put('docs/reference/benitoite.md', 'changed\n')
        syntax = self.box.root / 'docs/design/01-spec/01-02-syntax.md'
        before = syntax.read_bytes()
        syntax.write_bytes(before + b'\nchanged\n')
        try:
            result = self.box.check('--base', self.box.base)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn('omitted: spec_examples reference_examples skill_docs', result.stdout)
            self.assertEqual([c for c in self.box.calls() if c[1] == 'test'], [
                ['cargo', 'test', '-p', 'benitoite', '--lib'],
                ['cargo', 'test', '-p', 'benitoite', '--test', '*'],
            ])
            self.assertIn('selected checks passed', result.stdout)
        finally:
            syntax.write_bytes(before)
            (self.box.root / 'crates/benitoite/src/change.rs').unlink()
            (self.box.root / 'docs/reference/benitoite.md').unlink()


    def test_change_mapping_conditional_checks_and_stops(self):
        rust = {'fmt', 'lint_default', 'lint_heap', 'test_default_all', 'test_heap_all',
                'test_stress', 'doc_default', 'source_rules', 'skill_generated', 'spec_tally', 'long_only'}
        cases = [
            ('notes.md', set()),
            ('crates/benitoite/src/change.rs', rust),
            ('crates/benitoite/src/vm/change.rs', rust),
            ('crates/benitoite/src/runtime/heap/change.rs', rust | {'heap_checks'}),
            ('Cargo.toml', rust | {'licenses'}),
            ('Cargo.lock', rust | {'licenses'}),
            ('deny.toml', rust | {'licenses'}),
            ('crates/benitoite/Cargo.toml', rust | {'licenses'}),
            ('fuzz/src/change.rs', rust),
            ('fuzz/Cargo.toml', rust),
            ('fuzz/Cargo.lock', rust),
            ('formal/change.lean', {'formal_build'}),
            ('formal/reviews/change.md', set()),
            ('scripts/check-formal.sh', {'formal_build'}),
            ('scripts/check.sh', {'policy_selftest'}),
            ('scripts/check/test_policy.py', {'policy_selftest'}),
            ('scripts/release/about.hbs', {'licenses'}),
            ('scripts/release/about.toml', {'licenses'}),
            ('tools/skill-eval/change.py', {'python_syntax', 'migrate_selftests', 'skill_eval_selftest'}),
            ('tools/source-migrate/change.py', {'python_syntax', 'migrate_selftests'}),
            (ADOPTION_SCRIPT, {'python_syntax', 'policy_selftest'}),
            (ARCHIVED_ADOPTION_SCRIPT, {'python_syntax', 'policy_selftest'}),
            (S10_SCRIPT, {'python_syntax', 'policy_selftest'}),
            (ARCHIVED_S10_SCRIPT, {'python_syntax', 'policy_selftest'}),
            (S10_SCRIPT.replace('acceptance.py', 'old_probe.rs'), {'policy_selftest'}),
            (ARCHIVED_S10_SCRIPT.replace('acceptance.py', 'old_probe.rs'), {'policy_selftest'}),
            ('docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10.05/adoption.jsonl', set()),
            ('docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types/k10/k10.05/evidence-only.json', set()),
            ('docs/2026-10-19-test/historical-tools/named-arguments-migrate/tools/named-arguments-migrate/old.py', set()),
            ('docs/2026-10-19-test/historical-tools/named-arguments-migrate/crates/benitoite/examples/named_arguments_inventory.rs', set()),
            ('tools/spec-coverage/change.py', {'python_syntax', 'migrate_selftests', 'spec_tally'}),
            ('docs/design/01-spec/01-02-syntax.md', {'spec_examples', 'spec_tally', 'skill_generated', 'skill_docs'}),
            ('docs/design/01-spec/change.md', {'spec_examples', 'spec_tally'}),
            ('docs/design/00-overview/00-03-roadmap.md', {'spec_tally'}),
            ('docs/reference/benitoite.md', {'reference_examples'}),
            ('scripts/check-heap.sh', set()),
            ('unknown.input', set()),
        ]
        heading_inputs = {
            'crates/benitoite/src/change.rs', 'crates/benitoite/src/vm/change.rs',
            'crates/benitoite/src/runtime/heap/change.rs', 'fuzz/Cargo.toml', 'fuzz/Cargo.lock',
            'crates/benitoite/Cargo.toml', 'fuzz/src/change.rs', 'formal/change.lean',
            'scripts/check-formal.sh', 'scripts/check.sh', 'scripts/check/test_policy.py',
            'scripts/release/about.hbs', 'scripts/release/about.toml',
            'tools/skill-eval/change.py', 'tools/source-migrate/change.py', 'tools/spec-coverage/change.py',
            'docs/design/01-spec/01-02-syntax.md', 'docs/design/01-spec/change.md',
            'docs/design/00-overview/00-03-roadmap.md', 'scripts/check-heap.sh',
        }
        for path, units in cases:
            with self.subTest(path=path):
                file = self.box.root / path
                before = file.read_bytes() if file.exists() else None
                self.box.put(path, (before.decode() if before else '') + '\n# changed\n')
                try:
                    stopped = path in ('scripts/check-heap.sh', 'unknown.input')
                    result = self.box.check('--level', 'change', '--base', self.box.base, '--dry-run')
                    self.assertEqual(result.returncode, 3 if stopped else 0, result.stdout + result.stderr)
                    selected = set(re.findall(r'^   \[([a-z_]+)\]', result.stdout, re.MULTILINE))
                    extra = {'heading_refs'} if path in heading_inputs else set()
                    self.assertEqual(selected, units | {'advisories'} | extra, result.stdout)
                    self.assertEqual('== stop:' in result.stdout, stopped)
                    self.assertEqual(self.box.calls(), [])
                    if stopped:
                        result = self.box.check('--level', 'change', '--base', self.box.base)
                        self.assertEqual(result.returncode, 3, result.stdout + result.stderr)
                        self.assertIn(path, result.stdout)
                        self.assertEqual(self.box.calls(), [])
                finally:
                    if before is None:
                        file.unlink()
                    else:
                        file.write_bytes(before)
        for dry in ([], ['--dry-run']):
            result = self.box.check('--level', 'change', '--base', 'missing-base', *dry)
            self.assertEqual(result.returncode, 3, result.stdout + result.stderr)
            self.assertIn('== stop: base missing-base is not a commit', result.stdout)
            self.assertEqual(self.box.calls(), [])

    def test_change_execution_configurations_and_containment(self):
        self.box.put('crates/benitoite/src/change.rs', '// rust\n')
        self.box.put('docs/reference/benitoite.md', 'changed\n')
        syntax = self.box.root / 'docs/design/01-spec/01-02-syntax.md'
        before = syntax.read_bytes()
        syntax.write_bytes(before + b'\nchanged\n')
        try:
            with self.box.ignored() as base:
                args = ['--level', 'change', '--base', base]
                plan = self.box.check(*args, '--dry-run')
                self.assertEqual(plan.returncode, 0, plan.stderr)
                self.assertEqual(self.box.calls(), [])
                self.assertIn('omitted: spec_examples reference_examples skill_docs (included by test_default_all', plan.stdout)
                self.assertNotIn('[lib_default]', plan.stdout)
                self.assertNotIn('[tests_related]', plan.stdout)
                self.assertIn('estimate: long:', plan.stdout)
                result = self.box.check(*args)
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                ordinary = [c for c in self.box.calls() if '--ignored' not in c]
                self.assertEqual(ordinary, [
                    ['cargo', 'fmt', '--all', '--check'],
                    ['cargo', 'clippy', '-p', 'benitoite', '--lib', '--tests', '--examples', '--no-default-features', '--features', 'gc-mark-sweep'],
                    ['cargo', 'clippy', '--workspace', '--all-targets', '--no-default-features', '--features', 'gc-mark-sweep,heap-verify,alloc-stats'],
                    ['cargo', 'test', '--workspace', '--all-targets'],
                    ['cargo', 'test', '--workspace', '--all-targets', '--no-default-features', '--features', 'gc-mark-sweep,heap-verify'],
                    ['cargo', 'test', '--workspace', '--lib', '--tests', '--no-default-features', '--features', 'gc-mark-sweep,heap-verify,gc-stress'],
                    ['cargo', 'test', '--workspace', '--doc'],
                    ['cargo', 'run', '-q', '-p', 'benitoite', '--example', 'gen_skill'],
                    ['cargo', 'deny', '--version'],
                    *[['cargo', 'deny', '--format', 'json', '--log-level', 'debug',
                       '--manifest-path', manifest, '--config', 'deny.toml', '--locked', 'check', 'advisories']
                      for manifest in ('Cargo.toml', 'fuzz/Cargo.toml')],
                ])
                executions = [c for c in self.box.calls() if '--ignored' in c]
                self.assertEqual([c[c.index('--') + 1:] for c in executions],
                                 [['--ignored', '--skip', 'export_coverage', '--skip', 'export_desugar_corpus',
                                   '--skip', 'export_standard_bodies',
                                   '--skip', 'export_annotation_rejection_sources']] * 2)
                self.assertEqual([c[c.index('--features') + 1] for c in executions],
                                 ['gc-mark-sweep,heap-verify', 'gc-mark-sweep,heap-verify,gc-stress'])
                self.assertEqual(result.stdout.count('completed 2 long tests'), 2)
                self.assertIn('selected checks passed', result.stdout)
        finally:
            syntax.write_bytes(before)
            (self.box.root / 'crates/benitoite/src/change.rs').unlink()
            (self.box.root / 'docs/reference/benitoite.md').unlink()

    def test_change_partial_selection_preserves_configurations_and_failures(self):
        args = ['--level', 'change', '--base', 'missing-base', '--only',
                'test_default_all,test_heap_all,test_stress,doc_default,lint_heap,heap_checks,formal_build,licenses,spec_examples,reference_examples,skill_docs']
        self.box.put('unknown.input', 'unclassified\n')
        try:
            plan = self.box.check(*args, '--dry-run')
            self.assertEqual(plan.returncode, 0, plan.stderr)
            self.assertIn('partial selection', plan.stdout)
            self.assertNotIn('== stop:', plan.stdout)
            self.assertNotIn('[long_only]', plan.stdout)
            self.assertEqual(self.box.calls(), [])
            result = self.box.check(*args)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            calls = self.box.calls()
            self.assertEqual(calls, [
                ['cargo', 'clippy', '--workspace', '--all-targets', '--no-default-features', '--features', 'gc-mark-sweep,heap-verify,alloc-stats'],
                ['cargo', 'test', '--workspace', '--all-targets'],
                ['cargo', 'test', '--workspace', '--all-targets', '--no-default-features', '--features', 'gc-mark-sweep,heap-verify'],
                ['cargo', 'test', '--workspace', '--lib', '--tests', '--no-default-features', '--features', 'gc-mark-sweep,heap-verify,gc-stress'],
                ['cargo', 'test', '--workspace', '--doc'],
                ['cargo', 'deny', '--version'], ['cargo', 'deny', 'check', 'licenses'],
                ['check-heap.sh'], ['lake', 'build'],
            ])
            for index in (1, 4, len(calls)):
                self.box.env['POLICY_FAIL'] = str(index)
                try:
                    result = self.box.check(*args)
                    self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                    self.assertEqual(self.box.calls(), calls[:index])
                    self.assertNotIn('selected checks passed', result.stdout)
                finally:
                    self.box.env.pop('POLICY_FAIL')
            self.box.env['POLICY_LAKE_OUTPUT'] = "warning: declaration uses 'sorry'\n"
            try:
                result = self.box.check('--level', 'change', '--only', 'formal_build')
                self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                self.assertIn('formal/ has sorry', result.stderr)
                self.assertNotIn('selected checks passed', result.stdout)
            finally:
                self.box.env.pop('POLICY_LAKE_OUTPUT')
            # heap/stressだけでは既定構成の文書例を包含しない。
            args = ['--level', 'change', '--only',
                    'test_heap_all,test_stress,spec_examples,reference_examples,skill_docs']
            plan = self.box.check(*args, '--dry-run')
            self.assertEqual(plan.returncode, 0, plan.stderr)
            self.assertNotIn('omitted:', plan.stdout)
            self.assertEqual(self.box.calls(), [])
            result = self.box.check(*args)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertEqual(self.box.calls(), [
                calls[2], calls[3],
                *[['cargo', 'test', '-q', '-p', 'benitoite', '--test', name]
                  for name in ('spec_examples', 'reference_examples', 'skill_docs')],
            ])
        finally:
            (self.box.root / 'unknown.input').unlink()

    def test_release_and_long_runner_connections(self):
        with self.box.ignored():
            # 未知のファイルと存在しない基準もreleaseでは分類しない。
            self.box.put('unknown.input', 'unclassified\n')
            try:
                for level, only, call_count in [
                    ('work', 'release_stack', 1),
                    ('change', 'release_stack', 1),
                    ('change', 'long_only', 2),
                    ('release', '', 1),
                    ('release', 'release_stack', 1),
                ]:
                    with self.subTest(level=level, only=only):
                        args = ['--level', level, '--base', 'missing-base', *(['--only', only] if only else [])]
                        plan = self.box.check(*args, '--dry-run')
                        self.assertEqual(plan.returncode, 0, plan.stderr)
                        self.assertEqual(self.box.calls(), [])
                        self.assertIn('scripts/check/run_ignored.py', plan.stdout)
                        self.assertNotIn('== stop:', plan.stdout)
                        self.assertEqual(re.findall(r'^   \[([a-z_]+)\]', plan.stdout, re.MULTILINE), [only] if only else ['release_stack', 'advisories'])
                        result = self.box.check(*args)
                        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                        calls = self.box.calls()
                        executions = [c for c in calls if c[1] == 'test']
                        self.assertEqual(len(executions), call_count)
                        if only != 'long_only':
                            self.assertTrue(all('--release' in c and '--lib' in c for c in executions))
                        if level == 'release':
                            self.assertIn('manual verification required:', plan.stdout)
                            self.assertIn('Release acceptance remains pending', result.stdout)
                            self.assertNotIn('all checks passed', result.stdout)
                        for index in (1, len(calls)):
                            self.box.env['POLICY_FAIL'] = str(index)
                            try:
                                failed = self.box.check(*args)
                                self.assertEqual(failed.returncode, 1, failed.stdout + failed.stderr)
                                self.assertEqual(self.box.calls(), calls[:index])
                                self.assertNotIn('selected checks passed', failed.stdout)
                            finally:
                                self.box.env.pop('POLICY_FAIL')
            finally:
                (self.box.root / 'unknown.input').unlink()


class FormalProofReadbackTests(unittest.TestCase):
    def test_named_non_top_is_checked_against_fixed_input(self):
        # 両方の読者が変異後の件数を返しても、固定した入力の件数・位置との差を先に検出する。
        reader = runpy.run_path(str(ROOT / "crates/benitoite/tests/desugar_export/check_named.py"))
        path_range = {"fixed": {"path": {"tree": ["data"]}}}
        bind = {"ty": {"data": {"args": [{"opaqueApp": {"ix": path_range}}]}}}
        definition = {"name": "project (fn:45)", "scope": {"inScope": {"surface": {"body": {"bind": bind}}}}}
        ranges = [path_range] * 16 + [{"fixed": "top"}]
        corpus = {"inputs": [{"definitions": [definition, {"name": "other (fn:46)", "ranges": ranges}],
                              "candidates": [{"ix": path_range}]}]}

        def check():
            return reader["check_named_ranges"](reader["without_candidates"](corpus), "named-declarations")

        self.assertEqual(check(), 17)
        ranges[0] = {"fixed": "top"}
        with self.assertRaisesRegex(AssertionError, "non-Top occurrences 16, expected 17"):
            check()
        ranges[0] = path_range
        bind["ty"]["data"]["args"][0]["opaqueApp"]["ix"] = {"fixed": "top"}
        with self.assertRaisesRegex(AssertionError, r"project: bind\.ty range differs"):
            check()
        ranges[-1] = path_range  # 別の出現で件数を埋め合わせても、位置の違いは残る。
        with self.assertRaisesRegex(AssertionError, r"project: bind\.ty range differs \(non-Top occurrences 17,"):
            check()

    def test_comparison_stop_disposition(self):
        sys.path.insert(0, str(ROOT / "scripts/check"))
        try:
            import formal_plan as plan
        finally:
            sys.path.pop(0)

        key = dict(group="fixture", input="proof-stop")
        config = dict(exchangeVersions=plan._DOCUMENT_VERSIONS, proofSteps=dict(value=7),
                      proofExchange=dict(maxRounds=2, proofMultiplier=10))
        basis = dict(key=dict(key, kind="program", name=None), entry=plan._ORIGINAL,
                     proofSteps=dict(value=7, source="--proof-steps"), proofMultiplier=10)
        occurrence = dict(path=[0, 0, 1, 0], index=0, candidate=dict(bindingMode="full", closeValues=False,
                                                           operatorRelations=True))
        query_row = dict(occurrence, premises=[], goal="g", sorts=[], productionLimit=7, comparisonLimit=70)
        for case, obligation, status, used, failure in (
            ("optional at limit", "branchFact", "stopped", 70, None),
            ("optional one before limit", "branchFact", "stopped", 69, None),
            ("optional two before limit", "branchFact", "stopped", 68, "exhausted comparison limit"),
            ("required", "required", "stopped", 70, "exhausted comparison limit"),
            ("mixed obligations", "required", "stopped", 70, "exhausted comparison limit"),
            ("proof over limit", "branchFact", "proved", 71, "exhausted comparison limit"),
            ("stop past limit", "branchFact", "stopped", 71, "exhausted comparison limit"),
            ("stop without count", "branchFact", "stopped", None, "exhausted comparison limit"),
            ("invalid certificate", "branchFact", "proved", 1, "rejected certificate"),
            ("certificate in stop", "branchFact", "stopped", 70, "invalid unsuccessful proof response"),
            ("unresolved", "required", "unproved", 1, "unfinished proof exchange"),
        ):
            with self.subTest(case=case), tempfile.TemporaryDirectory() as temp:
                root = Path(temp)
                query = root / "queries.json"
                plan._write(query, dict(version=1, basis=basis, round=1, queryRows=[query_row]))
                stop = "comparisonStepsExhausted"
                answer = dict(occurrence, status=status, usedOperations=used,
                              reason=None if status == "proved" else
                              stop if status == "stopped" else "counterexample",
                              certificate={} if status == "proved" or case == "certificate in stop" else None,
                              actions=[])
                response = root / "answers.json"
                plan._write(response, dict(version=1, basis=basis, round=1,
                                          queriesSha256=plan.digest(query), responses=[answer]))
                disposition = dict(occurrence, query=query_row, round=1, status=status,
                                   reason=stop, usedOperations=used)
                bad_proof = dict(disposition, status="rejectedCertificate", reason="invalid certificate")
                rejected = [bad_proof] if case == "invalid certificate" else []
                exceeded = [] if rejected or case == "unresolved" else [disposition]
                observation = dict(query=query_row, obligation=obligation, status="required")
                observations = [observation]
                if case == "mixed obligations":
                    observations.append(dict(observation, obligation="branchFact"))
                exchange = dict(basis=basis, round=1, stage="rechecked", reason=None, nextRound=None,
                                observations=[], responses=rejected or [disposition],
                                rejectedCertificates=rejected, aboveProductionLimit=[],
                                comparisonLimitExceeded=exceeded)
                if case == "unresolved":
                    exchange.update(stage="failed", reason="no progress", observations=observations)
                certs = root / "certificates.json"
                plan._write(certs, dict(logicCertificates=[]))
                final = root / "report-1.json"
                plan._write(final, dict(group=key["group"], input=key["input"], definition=None,
                                        proofExchange=exchange, result={"ok": True}))
                initial = root / "report-0.json"
                plan._write(initial, dict(group=key["group"], input=key["input"], definition=None,
                                          proofExchange=dict(basis=basis, stage="collected", reason=None,
                                                             observations=observations)))

                def ref(path):
                    return plan._reference(root, path)

                assessment = dict(status="complete", needed=1, proved=int(status == "proved"), used=0,
                                  unused=0, undetermined=0, unresolved=0, rejectedCertificates=len(rejected),
                                  candidateKeyVariants=0, aboveProductionLimit=int(used is not None and used > 7),
                                  comparisonLimitExceeded=len(exceeded), reason=None, p1Candidate=False)
                run = dict(key=key, entry=plan._ORIGINAL, final=ref(final), assessment=assessment,
                           rounds=[dict(round=1, issued=ref(initial), queries=ref(query), responses=ref(response),
                                        certificates=ref(certs), recheck=ref(final))])
                if failure is None:
                    plan._verify_proof_run(root, run, exchange, config, {}, {}, ([7], 0, {}, {}))
                    self.assertEqual(run["assessment"]["comparisonLimitExceeded"], 1)
                else:
                    with self.assertRaisesRegex(ValueError, failure):
                        plan._verify_proof_run(root, run, exchange, config, {}, {}, ([7], 0, {}, {}))


class AdvisoriesTests(unittest.TestCase):
    def setUp(self):
        self.box = Sandbox()
        self.args = ['--level', 'work', '--only', 'advisories', '--base', self.box.base]

    def tearDown(self):
        self.box.close()

    def run_cases(self, workspace, fuzz):
        self.box.put('.external/advisories.json', json.dumps(dict(workspace=workspace, fuzz=fuzz)))
        self.box.env['POLICY_ADVISORIES'] = str(self.box.bin / 'advisories.json')
        result = self.box.check(*self.args)
        reports = sorted((self.box.root / 'target/check-advisories').glob('*/report.json'),
                         key=lambda path: path.stat().st_mtime_ns)
        return result, json.loads(reports[-1].read_text())

    def test_selection_without_changes_explicit_levels_and_dry_run(self):
        for level in ('work', 'stage', 'change', 'release'):
            with self.subTest(level=level):
                args = ['--level', level, '--only', 'advisories', '--base', 'missing-base']
                plan = self.box.check(*args, '--dry-run')
                self.assertEqual(plan.returncode, 0, plan.stderr)
                self.assertIn('--manifest-path Cargo.toml --config deny.toml --locked check advisories', plan.stdout)
                self.assertIn('--manifest-path fuzz/Cargo.toml --config deny.toml --locked check advisories', plan.stdout)
                self.assertEqual(self.box.calls(), [])
                self.assertFalse((self.box.root / 'target').exists())
        for level, expected in [('work', []), ('change', ['advisories']),
                                ('release', ['release_stack', 'advisories'])]:
            plan = self.box.check('--level', level, '--base', self.box.base, '--dry-run')
            self.assertEqual(plan.returncode, 0, plan.stderr)
            self.assertEqual(re.findall(r'^   \[([a-z_]+)\]', plan.stdout, re.MULTILINE), expected)
            self.assertEqual(self.box.calls(), [])
        # 名指し以外の既存検査の集合は、固定legacy記録でも引き続き検査する。
        self.assertEqual(self.box.check('--only', 'advisories', '--dry-run').returncode, 2)

    def test_target_states_raw_evidence_and_exit_status(self):
        def record(kind, fields):
            return json.dumps(dict(type=kind, fields=fields)) + '\n'
        clear = dict(stderr=record('summary', dict(advisories=dict(errors=0, warnings=0, notes=0, helps=0))))
        finding = dict(exit=1, stderr=record('diagnostic', dict(
            severity='error', code='vulnerability', message='fixture advisory',
            advisory=dict(id='RUSTSEC-2099-0001', package='fixture'),
            graphs=[dict(Krate=dict(name='fixture', version='1.2.3'))],
            notes=['Solution: Upgrade to >=1.2.4', 'Announcement: https://example.invalid/advisory']))
            + record('summary', dict(advisories=dict(errors=1, warnings=0, notes=0, helps=0))))
        unavailable = dict(exit=1, stderr=record('log', dict(level='ERROR', message='failed to fetch advisory database: network unavailable')))
        config = dict(exit=1, stderr=record('log', dict(level='ERROR', message="failed to parse config from 'deny.toml'")))
        locked = dict(exit=1, stderr=record('log', dict(level='ERROR', message=
            '`cargo metadata` exited with an error: error: cannot update the lock file fuzz/Cargo.lock because --locked was passed to prevent this')))
        locked_legacy = dict(exit=1, stderr=record('log', dict(level='ERROR', message=
            'the lock file needs to be updated but --locked was passed to prevent this')))
        index = dict(stderr=record('diagnostic', dict(code='index-failure', severity='warning'))
                     + record('summary', dict(advisories=dict(errors=0, warnings=1, notes=0, helps=0))))
        cases = [
            (clear, clear, ['clear', 'clear'], 0),
            (finding, clear, ['advisories', 'clear'], 0),
            (clear, finding, ['clear', 'advisories'], 0),
            (finding, finding, ['advisories', 'advisories'], 0),
            (unavailable, clear, ['unverified', 'clear'], 0),
            (clear, unavailable, ['clear', 'unverified'], 0),
            (unavailable, unavailable, ['unverified', 'unverified'], 0),
            (finding, unavailable, ['advisories', 'unverified'], 0),
            (dict(exit=1, stderr='unknown output containing RUSTSEC-2099-0001'), clear, ['unverified', 'clear'], 0),
            (dict(stderr=''), clear, ['unverified', 'clear'], 0),
            (dict(stderr=record('diagnostic', dict(severity='warning', code='future-code'))),
             clear, ['unverified', 'clear'], 0),
            (dict(stderr=record('log', dict(level='ERROR', message=[]))),
             clear, ['unverified', 'clear'], 0),
            (dict(exit=0, stderr=finding['stderr']), clear, ['unverified', 'clear'], 0),
            (index, clear, ['unverified', 'clear'], 0),
            (locked, clear, ['error', 'clear'], 1),
            (clear, locked, ['clear', 'error'], 1),
            (locked_legacy, clear, ['error', 'clear'], 1),
            (config, clear, ['error', 'clear'], 1),
            (clear, config, ['clear', 'error'], 1),
            (dict(exit=17, stderr='executor broke'), clear, ['error', 'clear'], 1),
            (dict(exit=1, stderr="thread 'main' panicked at fixture"), clear, ['error', 'clear'], 1),
        ]
        for first, second, states, code in cases:
            with self.subTest(states=states, code=code, first=first):
                result, report = self.run_cases(first, second)
                self.assertEqual(result.returncode, code, result.stdout + result.stderr)
                if first in (locked, locked_legacy) or second in (locked, locked_legacy):
                    self.assertIn('lock needs update (--locked)', result.stdout)
                self.assertEqual(report['exit'], code)
                self.assertEqual([t['state'] for t in report['targets']], states)
                self.assertEqual('=== ALL TARGETS CHECKED: 0 advisories ===' in result.stdout,
                                 states == ['clear', 'clear'])
                self.assertEqual(self.box.calls(), [
                    ['cargo', 'deny', '--version'],
                    *[['cargo', 'deny', '--format', 'json', '--log-level', 'debug',
                       '--manifest-path', manifest, '--config', 'deny.toml', '--locked', 'check', 'advisories']
                      for manifest in ('Cargo.toml', 'fuzz/Cargo.toml')]])
                evidence = sorted((self.box.root / 'target/check-advisories').glob('*/report.json'),
                                  key=lambda p: p.stat().st_mtime_ns)[-1].parent
                for target, case in zip(report['targets'], (first, second)):
                    self.assertEqual(target['lock_sha256'], target['lock_sha256_after'])
                    self.assertEqual((evidence / target['raw']['stderr']).read_text(), case.get('stderr', ''))
                    if target['state'] == 'advisories':
                        self.assertEqual(target['count'], 1)
                        self.assertEqual(target['ids'], ['RUSTSEC-2099-0001'])
                        self.assertIn('fixture 1.2.3', result.stdout)
                        self.assertIn('Upgrade to >=1.2.4', result.stdout)
                        self.assertIn('https://rustsec.org/advisories/RUSTSEC-2099-0001.html', result.stdout)

    def test_missing_tool_and_writable_db_copy(self):
        self.box.env['POLICY_ADVISORIES_MISSING'] = '1'
        result, report = self.run_cases({}, {})
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual([t['state'] for t in report['targets']], ['unverified', 'unverified'])
        self.assertIn('cargo-deny unavailable', result.stdout)
        self.assertNotIn('ALL TARGETS CHECKED', result.stdout)
        self.box.env.pop('POLICY_ADVISORIES_MISSING')
        original = (self.box.root / 'deny.toml').read_bytes()
        result = execute([sys.executable, '-B', 'scripts/check/advisories.py', '--db-path',
                          str(self.box.root / '.external/db')], self.box.root, self.box.env)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual((self.box.root / 'deny.toml').read_bytes(), original)
        reports = sorted((self.box.root / 'target/check-advisories').glob('*/report.json'),
                         key=lambda p: p.stat().st_mtime_ns)
        report = json.loads(reports[-1].read_text())
        copied = (reports[-1].parent / 'deny.effective.toml').read_text()
        self.assertEqual(copied.replace('[advisories]\ndb-path = '
                         + json.dumps(report['db_path_override']), '[advisories]'), original.decode())
        for target in report['targets']:
            self.assertIn(report['effective_config'], target['raw']['command'])

    def test_saved_evidence_redacts_local_paths_after_database_lookup(self):
        with tempfile.TemporaryDirectory(prefix='benitoite-home-') as home, \
                tempfile.TemporaryDirectory(prefix='benitoite-tmp-') as scratch:
            self.box.env.update(HOME=home, TMPDIR=scratch, TMP=scratch, TEMP=scratch)
            paths = [str(self.box.root), home, scratch]
            def record(message):
                return json.dumps(dict(type='log', fields=dict(level='DEBUG', message=message))) + '\n'
            stdout = record('paths: ' + ' '.join(path + '/source' for path in paths))
            stderr = (record('loading advisory database from ' + str(self.box.root))
                      + json.dumps(dict(type='summary', fields=dict(advisories=dict(
                          errors=0, warnings=0, notes=0, helps=0)))) + '\n')
            self.box.put('.external/advisories.json', json.dumps(dict.fromkeys(
                ('workspace', 'fuzz'), dict(stdout=stdout, stderr=stderr))))
            self.box.env['POLICY_ADVISORIES'] = str(self.box.bin / 'advisories.json')
            self.box.env['BENITOITE_ADVISORY_DB_PATH'] = scratch + '/db'
            result = self.box.check(*self.args)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            evidence = next((self.box.root / 'target/check-advisories').iterdir())
            # 表示と実際のコマンドは元のパスを使い、保存された全ファイルだけを検査する。
            self.assertIn(stdout, result.stdout)
            for path in evidence.iterdir():
                saved = path.read_text()
                for original in paths:
                    self.assertNotIn(original, saved, path.name)
            self.assertIn('<repo>/source <home>/source <tmp>/source',
                          (evidence / 'workspace.stdout').read_text())
            self.assertIn('loading advisory database from <repo>',
                          (evidence / 'fuzz.stderr').read_text())
            self.assertIn('db-path = "<tmp>/db"', (evidence / 'deny.effective.toml').read_text())
            report = json.loads((evidence / 'report.json').read_text())
            self.assertTrue(report['path_redaction']['applied'])
            self.assertEqual(report['db_path_override'], '<tmp>/db')
            for target in report['targets']:
                self.assertEqual(target['state'], 'clear')
                self.assertEqual(target['databases'], [dict(path='<repo>', commit=self.box.base)])
            commands = self.box.calls()
            effective = str(evidence.resolve() / 'deny.effective.toml')
            for command in commands[1:]:
                self.assertEqual(command[command.index('--config') + 1], effective)


class IgnoredTests(unittest.TestCase):
    def setUp(self):
        self.box = Sandbox()
        self.scenario = ignored_fixture()

    def tearDown(self):
        self.box.close()

    def run_runner(self, *args):
        self.box.put('.external/scenario.json', json.dumps(self.scenario))
        self.box.env['POLICY_CARGO'] = str(self.box.bin / 'scenario.json')
        self.box.log.unlink(missing_ok=True)
        return execute([sys.executable, '-B', 'scripts/check/run_ignored.py', *args],
                       self.box.root, self.box.env)

    def test_selection_and_batch_execution(self):
        for configuration in ('heap', 'stress'):
            with self.subTest(configuration=configuration):
                result = self.run_runner('--kind', 'long', '--configuration', configuration)
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertEqual(self.box.calls(), [[
                    'cargo', 'test', '--workspace', '--no-default-features', '--features',
                    'gc-mark-sweep,heap-verify' + (',gc-stress' if configuration == 'stress' else ''),
                    '--lib', '--tests', '--', '--ignored', '--skip', 'export_coverage',
                    '--skip', 'export_desugar_corpus', '--skip', 'export_standard_bodies',
                    '--skip', 'export_annotation_rejection_sources',
                ]])
                self.assertIn('completed 2 long tests', result.stdout)
                self.assertIn('cargo progress', result.stderr)
        result = self.run_runner('--kind', 'release-stack', '--configuration', 'release')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.box.calls(), [[
            'cargo', 'test', '--release', '-p', 'benitoite', '--lib', '--',
            'pipeline::tests::stages_fit_the_measured_stack_', '--include-ignored',
        ]])
        self.assertIn('completed 10 release-stack tests', result.stdout)

    def test_invalid_execution_configuration(self):
        for kind, configuration in [('long', 'release'), ('release-stack', 'heap'),
                                     ('release-stack', 'stress')]:
            result = self.run_runner('--kind', kind, '--configuration', configuration)
            self.assertEqual(result.returncode, 1, result.stderr)
            self.assertEqual(self.box.calls(), [])

    def test_missing_and_invalid_summaries(self):
        valid = self.scenario['long'][0]
        for summaries in ([], ['truncated output'], [valid.replace('0 failed', '1 failed')],
                          [valid.replace('0 ignored', '1 ignored')],
                          [valid.replace('0 measured', '1 measured')],
                          [valid.replace('1 passed', '0 passed')]):
            with self.subTest(summaries=summaries):
                self.scenario['long'] = summaries
                result = self.run_runner('--kind', 'long', '--configuration', 'heap')
                self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                self.assertIn('FAILED:', result.stderr)
                self.assertEqual(len(self.box.calls()), 1)
                self.assertNotIn('completed ', result.stdout)

    def test_release_stack_requires_exactly_ten(self):
        valid = self.scenario['stack'][0]
        for count in (0, 9, 11):
            with self.subTest(count=count):
                self.scenario['stack'] = [valid.replace('10 passed', f'{count} passed')]
                result = self.run_runner('--kind', 'release-stack', '--configuration', 'release')
                self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                self.assertIn('exactly 10', result.stderr)
                self.assertEqual(len(self.box.calls()), 1)

    def test_execution_failures_even_with_success_summary(self):
        self.scenario['execution'] = 'exit'
        result = self.run_runner('--kind', 'long', '--configuration', 'heap')
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn('external command exited 19', result.stderr)
        self.assertEqual(len(self.box.calls()), 1)
        self.assertNotIn('completed ', result.stdout)
        self.scenario.pop('execution')
        self.box.env['POLICY_FAIL'] = '1'
        result = self.run_runner('--kind', 'long', '--configuration', 'heap')
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn('external command exited 17', result.stderr)


if __name__ == '__main__':
    unittest.main()
