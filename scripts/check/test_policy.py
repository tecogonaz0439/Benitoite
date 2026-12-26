#!/usr/bin/env python3
"""check.sh の入口と長い対象の実行器を、一時Gitリポジトリで検査する。"""

from contextlib import contextmanager
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = Path(__file__).with_name('fixtures') / 'legacy-commands.json'
BUILTIN_CATALOG = 'crates/benitoite-core/src/builtin_catalog/generated.rs'
CURRENT_CATALOG = '// current builtin catalog\n'
LEGACY_NAMES = ('rust default_lib long release_stack licenses heap spec_examples '
                'reference_examples skill spec_coverage skill_eval python').split()

MOVED_PATHS = ('formal/tests/sample.lean', 'scripts/check-formal.sh',
               'scripts/check-formal-worker.sh', 'scripts/check/formal_proof_compare.py',
               'scripts/check/fixtures/formal-shared-fixture.json',
               'crates/benitoite/tests/desugar_export/check_named.py',
               'crates/benitoite/tests/desugar_export/batch3/manifest.json')
EXCHANGE_COMMANDS = [
    ['cargo', 'clippy', '--workspace', '--features', 'formal-exchange', '--all-targets', '--', '-D', 'warnings'],
    ['cargo', 'test', '-p', 'benitoite-cli', '--features', 'formal-exchange', '--example', 'answer_proof_queries'],
    ['cargo', 'test', '-p', 'benitoite-cli', '--features', 'formal-exchange', '--test', 'cli_process', 'formal_check::'],
    ['cargo', 'test', '-p', 'benitoite-cli', '--features', 'formal-exchange', '--test', 'desugar_export'],
    ['cargo', 'test', '-p', 'benitoite-cli', '--features', 'formal-exchange', '--test', 'interval_inventory'],
]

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
if name != 'cargo':
    sys.exit(0)
if args == ['run', '-q', '-p', 'benitoite-std', '--example', 'gen_builtin_catalog']:
    Path('crates/benitoite-core/src/builtin_catalog/generated.rs').write_text('// current builtin catalog\n')
    sys.exit(0)
if args[0] == 'tree':
    deps_path = os.environ.get('POLICY_CRATE_DEPS')
    if deps_path:
        deps = json.loads(Path(deps_path).read_text())
        if 'benitoite-core' in args:
            key = 'core'
        elif 'benitoite-bench' in args:
            key = 'bench'
        else:
            key = 'cli'
        print(deps.get(key, ''), end='')
        sys.exit(deps.get(f'{key}_exit', 0))
    if 'benitoite-core' in args:
        print('benitoite-core v0.0.15\nserde_json v1.0.151\nregex v1.13.1')
    elif 'benitoite-bench' in args:
        print('benitoite-bench v0.0.15\n[dev-dependencies]\n└── benitoite-cli v0.0.15')
    else:
        print('benitoite-cli v0.0.15\n├── benitoite-core v0.0.15\n└── benitoite-vm v0.0.15')
    sys.exit(0)
if args[:2] == ['deny', '--version']:
    if os.environ.get('POLICY_ADVISORIES_MISSING'):
        print('error: no such command: deny', file=sys.stderr)
        sys.exit(101)
    print('cargo-deny 0.22.3')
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
                        GIT_CONFIG_NOSYSTEM='1', GIT_CONFIG_GLOBAL=os.devnull,
                        # commit 後の自動保守と一時ディレクトリの削除を競合させない。
                        GIT_CONFIG_COUNT='2', GIT_CONFIG_KEY_0='maintenance.auto',
                        GIT_CONFIG_VALUE_0='false', GIT_CONFIG_KEY_1='gc.auto',
                        GIT_CONFIG_VALUE_1='0')
        self.env.pop('GIT_CONFIG_PARAMETERS', None)
        for name in ('POLICY_FAIL', 'POLICY_CARGO', 'POLICY_ADVISORIES', 'POLICY_ADVISORIES_MISSING', 'POLICY_CRATE_DEPS', 'BENITOITE_ADVISORY_DB_PATH'):
            self.env.pop(name, None)
        self.put('.external/cargo', EXTERNAL, executable=True)
        for path in ('scripts/check.sh', 'scripts/check-heap.sh', 'deny.toml', 'scripts/release/about.toml'):
            self.copy(path)
        self.put('scripts/check-heap.sh', EXTERNAL, executable=True)
        for path in ROOT.glob('scripts/check/**/*.py'):
            self.copy(str(path.relative_to(ROOT)))
        # 構文検査と自己検査には、本物のPythonの道具を写す。
        for path in ROOT.glob('tools/**/*.py'):
            if '__pycache__' not in path.parts:
                self.copy(str(path.relative_to(ROOT)))
        for path in ROOT.glob('docs/design/[0-9][0-9]-*/[0-9][0-9]-[0-9][0-9]-*.md'):
            self.copy(str(path.relative_to(ROOT)))
        self.copy('docs/design/README.md')
        self.put('docs/ja/design/README.md', '# 設計書\n')
        for crate in ('benitoite-core', 'benitoite-std', 'benitoite-wasmhost', 'benitoite-cli', 'benitoite-server', 'benitoite-refinterp', 'benitoite-bench'):
            self.put(f'crates/{crate}/src/lib.rs', '#![forbid(unsafe_code)]\n')
        self.put('crates/benitoite-cli/src/main.rs', '#![forbid(unsafe_code)]\n')
        self.put('crates/benitoite-vm/src/lib.rs', '// vm crate root\n')
        self.put(BUILTIN_CATALOG, CURRENT_CATALOG)
        self.put('crates/benitoite-cli/Cargo.toml', '[features]\nformal-exchange = []\n[dependencies]\n')
        self.put('crates/benitoite-core/Cargo.toml', '[features]\n[dependencies]\n')
        for path in MOVED_PATHS:
            self.put(path, '# fixture from before the split\n')
        # 集計器には独立した小さい入力を与える。道具の実装は写したものを使う。
        self.put('crates/benitoite-cli/testdata/runner/sample.bnt', '// spec: 01-02 EBNF notation\n')
        self.put('docs/design/00-overview/00-03-roadmap.md',
                 '### First release\n#### Completion conditions\n| Condition | Expected behavior |\n|---|---|\n'
                 + ''.join(f'| fixture {i} | ok |\n' for i in range(4)))
        self.put('crates/benitoite-cli/testdata/acceptance/INDEX.md',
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
    for scenario, change in [('documents', 'notes.md'), ('rust', 'crates/benitoite-core/src/new.rs'),
                             ('heap', 'crates/benitoite-vm/src/runtime/heap/new.rs'),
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

    def test_policy_selection_and_shell_syntax(self):
        for name in ('check.sh', 'check-heap.sh', 'fuzz-seed.sh', 'release/licenses.sh'):
            result = execute(['bash', '-n', str(ROOT / 'scripts' / name)], ROOT)
            self.assertEqual(result.returncode, 0, result.stderr)
        script_cases = [
            ('scripts/check.sh', {'policy_selftest'}, False),
            ('scripts/check/run_ignored.py', {'policy_selftest'}, False),
            ('scripts/check/check_headings.py', {'policy_selftest'}, False),
            ('scripts/check/fixtures/new-fixture.json', {'policy_selftest'}, False),
            ('scripts/check-heap.sh', {'policy_selftest', 'heap_checks'}, False),
            ('scripts/fuzz-seed.sh', {'policy_selftest', 'fmt', 'lint_default'}, False),
            ('scripts/release/licenses.sh', {'policy_selftest', 'licenses'}, False),
            ('scripts/fuzz-short.sh', set(), True),
        ]
        for changed, expected_units, stopped in script_cases:
            with self.subTest(changed=changed):
                path = self.box.root / changed
                before = path.read_bytes() if path.exists() else None
                self.box.put(changed, (before.decode() if before else '') + '\n# change\n')
                try:
                    result = self.box.check('--level', 'work', '--base', self.box.base, '--dry-run')
                    self.assertEqual(result.returncode, 3 if stopped else 0,
                                     result.stdout + result.stderr)
                    self.assertEqual('== stop:' in result.stdout, stopped)
                    selected = set(re.findall(r'^   \[([a-z_]+)\]', result.stdout, re.MULTILINE))
                    for unit in expected_units:
                        self.assertIn(unit, selected, result.stdout)
                    self.assertEqual(self.box.calls(), [])
                finally:
                    if before is None:
                        path.unlink()
                    else:
                        path.write_bytes(before)
        # 非 ASCII パス（é.txt）は NUL 区切りで読まれ rust として分類される。
        non_ascii = 'crates/benitoite-cli/testdata/io/é.txt'
        self.box.put(non_ascii, 'fixture\n')
        try:
            result = self.box.check('--level', 'work', '--base', self.box.base, '--dry-run')
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertNotIn('== stop:', result.stdout)
            self.assertIn('[lint_default]', result.stdout)
            self.assertIn('[lib_default]', result.stdout)
            self.assertEqual(self.box.calls(), [])
        finally:
            (self.box.root / non_ascii).unlink()
        result = self.box.check('--base', 'missing-base', '--only', 'policy_selftest', '--dry-run')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('[policy_selftest]', result.stdout)
        self.assertEqual(self.box.calls(), [])

    def test_moved_paths_stop_only_when_present(self):
        for changed in MOVED_PATHS:
            with self.subTest(changed=changed):
                path = self.box.root / changed
                before = path.read_bytes()
                args = ('--level', 'work', '--base', self.box.base, '--dry-run')
                try:
                    path.unlink()
                    deleted = self.box.check(*args)
                    self.assertEqual(deleted.returncode, 0, deleted.stdout + deleted.stderr)
                    self.assertNotIn('== stop:', deleted.stdout)
                    self.assertNotRegex(deleted.stdout, r'(?m)^   \[')

                    path.write_bytes(before + b'# changed\\n')
                    present = self.box.check(*args)
                    self.assertEqual(present.returncode, 3, present.stdout + present.stderr)
                    self.assertIn('== stop: files outside every kind: ' + changed, present.stdout)
                    self.assertNotRegex(present.stdout, r'(?m)^   \[')
                    self.assertEqual(self.box.calls(), [])
                finally:
                    path.write_bytes(before)

    def test_formal_shared_manifest_matches_files(self):
        shared = ROOT / 'crates/benitoite-cli/formal-shared'
        manifest = shared / 'manifest.json'
        rows = json.loads(manifest.read_text(encoding='utf-8'))['files']
        actual = {path.relative_to(ROOT).as_posix() for path in shared.rglob('*')
                  if path.is_file() and path not in (manifest, shared / 'README.md')}
        self.assertSetEqual({row['processor'] for row in rows}, actual)

    def test_features_in_cargo_manifest_select_formal_exchange(self):
        path = self.box.root / 'crates/benitoite-cli/Cargo.toml'
        before = path.read_text()
        try:
            for content, selected in ((before + 'serde = "1"\\n', False),
                                      (before.replace('formal-exchange = []',
                                                      'formal-exchange = ["dep:serde"]'), True),
                                      (None, True)):
                with self.subTest(selected=selected, removed=content is None):
                    if content is None:
                        path.unlink()
                    else:
                        path.write_text(content)
                    result = self.box.check('--level', 'work', '--base', self.box.base, '--dry-run')
                    self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                    self.assertEqual(result.stderr, '')
                    self.assertEqual('[formal_exchange]' in result.stdout, selected)
                    self.assertIn('[advisories]', result.stdout)
                    self.assertEqual(self.box.calls(), [])
        finally:
            path.write_text(before)

    def test_heading_ref_check_reads_design_and_rejects_bad_targets(self):
        chapter_id = '09-99'
        chapter = 'docs/design/09-fixture/09-99-fixture.md'
        translated = 'docs/ja/design/09-fixture/09-99-fixture.md'
        source = 'crates/benitoite-core/src/example.rs'
        lean = 'crates/benitoite-cli/formal-shared/Example.lean'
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

    def test_heading_ref_check_reads_all_paths_in_separate_source_tree(self):
        with tempfile.TemporaryDirectory(prefix='heading-source-tree-') as temporary:
            source = Path(temporary)
            result = execute(['git', 'init', '-q'], source, self.box.env)
            self.assertEqual(result.returncode, 0, result.stderr)
            heading = 'Implementation conventions and static checks'
            (source / 'Example.lean').write_text('-- 設計書 07-03' + f'「{heading}」\n')
            result = execute(['git', 'add', 'Example.lean'], source, self.box.env)
            self.assertEqual(result.returncode, 0, result.stderr)
            # 処理系の pathspec 外・凍結コピー用の相対位置でも、別の木では両方を読む。
            path = source / 'tools/syntax-measure/variants/V00/frozen.lean'
            path.parent.mkdir(parents=True)
            path.write_text('-- 設計書 07-03' + '「Missing heading」\n')
            # Git の除外設定によらず、別の木にも生成物のディレクトリとバイナリの拡張子を適用する。
            for excluded in (source / 'target/generated.lean', source / 'binary.olean'):
                excluded.parent.mkdir(parents=True, exist_ok=True)
                excluded.write_text('-- 設計書 07-03' + '「Excluded heading」\n')
            args = [sys.executable, '-B', 'scripts/check/check_headings.py', '--root',
                    str(self.box.root), '--sources', str(source), '--include-lean']
            result = execute(args, self.box.root, self.box.env)
            self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
            self.assertIn('2 checked, 1 invalid', result.stdout)
            self.assertIn(f'{path.relative_to(source)}:1:', result.stderr)
            self.assertNotIn('Excluded heading', result.stderr)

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
        changes = ('unknown.input', 'crates/benitoite-core/src/change.rs', 'Cargo.toml',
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
        success = self.box.observe(['--only', 'rust,release_stack,heap'])
        self.assertEqual(success['exit'], 0, success)
        for index in (1, 3, len(success['calls'])):
            with self.subTest(index=index):
                self.box.env['POLICY_FAIL'] = str(index)
                try:
                    result = self.box.check('--only', 'rust,release_stack,heap')
                    self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                    self.assertNotIn('all checks passed', result.stdout)
                    self.assertEqual(self.box.calls(), success['calls'][:index])
                finally:
                    self.box.env.pop('POLICY_FAIL')

    def test_default_switches_to_work_and_stops_with_three(self):
        expected = [
            ['cargo', 'fmt', '--all', '--check'],
            ['cargo', 'clippy', '--workspace', '--lib', '--bins',
             '--no-default-features', '--features', 'gc-mark-sweep,heap-safe'],
            ['cargo', 'clippy', '--workspace', '--lib', '--tests',
             '--examples', '--no-default-features', '--features', 'gc-mark-sweep,heap-safe'],
            ['cargo', 'test', '--workspace', '--lib'],
            ['cargo', 'test', '--workspace', '--test', '*'],
            ['cargo', 'run', '-q', '-p', 'benitoite-cli', '--example', 'gen_skill'],
            ['cargo', 'run', '-q', '-p', 'benitoite-std', '--example', 'gen_builtin_catalog'],
        ]
        heap_lint = ['cargo', 'clippy', '--workspace', '--all-targets', '--no-default-features',
                     '--features', 'gc-mark-sweep,heap-safe,heap-verify,alloc-stats']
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
                            calls = [*expected[:3], heap_lint, *expected[3:5], ['cargo', 'test', '--workspace', '--doc'], *expected[5:], ['check-heap.sh']]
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
            ['--only', 'formal'], ['--level', 'work', '--only', 'formal_build'],
            ['--only', 'formal_exchange'], ['--level', 'stage', '--only', 'formal_exchange'],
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
                ['cargo', 'test', '--workspace', '--lib'],
                ['cargo', 'test', '--workspace', '--test', 'spec_examples', '--test', 'skill_docs'],
                ['cargo', 'test', '-q', '-p', 'benitoite-cli', '--test', 'reference_examples'],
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
                    ['cargo', 'test', '--workspace', *config, '--test', 'not_a_real_target',
                     '--test', 'name with spaces;$(false)']
                    for config in ([], ['--no-default-features', '--features', 'gc-mark-sweep,heap-safe,heap-verify'],
                                   ['--no-default-features', '--features', 'gc-mark-sweep,heap-safe,heap-verify,gc-stress'])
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
        self.box.put('crates/benitoite-core/src/staged.rs', '// staged\n')
        self.box.git('add', 'crates/benitoite-core/src/staged.rs')
        self.box.put('docs/reference/benitoite.md', 'untracked input\n')
        self.box.git('rm', 'deny.toml')
        try:
            for level in ('work', 'change'):
                args = ['--test', 'golden'] if level == 'work' else []
                result = self.box.check('--level', level, '--base', self.box.base, *args, '--dry-run')
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertIn('(5 changed file(s))', result.stdout)
                units = ('fmt', 'lint_default', 'lib_default', 'tests_related', 'source_rules',
                         'skill_generated', 'builtin_catalog_generated', 'spec_tally', 'heading_refs', 'spec_examples', 'reference_examples',
                         'skill_docs', 'licenses') if level == 'work' else (
                             'fmt', 'lint_default', 'lint_heap', 'test_default_all', 'test_heap_all',
                             'test_stress', 'doc_default', 'source_rules', 'skill_generated', 'builtin_catalog_generated',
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
            for extra in ('crates/benitoite-core/src/staged.rs', 'docs/reference/benitoite.md'):
                (self.box.root / extra).unlink(missing_ok=True)

        self.box.put('crates/benitoite-core/src/committed.rs', '// committed\n')
        self.box.git('add', 'crates/benitoite-core/src/committed.rs')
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
        args = ['--level', 'work', '--only', 'fmt,lib_default,tests_related,skill_generated,heap_local,formal_exchange,heap_checks',
                '--test', 'golden']
        success = self.box.check(*args)
        self.assertEqual(success.returncode, 0, success.stderr)
        calls = self.box.calls()
        self.assertEqual(calls[-len(EXCHANGE_COMMANDS):], EXCHANGE_COMMANDS)
        for index in (1, 4, len(calls)):
            self.box.env['POLICY_FAIL'] = str(index)
            try:
                result = self.box.check(*args)
                self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                self.assertNotIn('selected checks passed', result.stdout)
                self.assertEqual(self.box.calls(), calls[:index])
            finally:
                self.box.env.pop('POLICY_FAIL')

    def test_builtin_catalog_generation_compares_contents(self):
        args = ('--level', 'work', '--only', 'builtin_catalog_generated')
        # Git の変更状態が変わらなくても、再生成でファイルが変わったら失敗する。
        try:
            self.box.put(BUILTIN_CATALOG, '// staged builtin catalog\n')
            self.box.git('add', BUILTIN_CATALOG)
            for untracked in (False, True):
                with self.subTest(untracked=untracked):
                    if untracked:
                        self.box.git('rm', '--cached', '-f', BUILTIN_CATALOG)
                    self.box.put(BUILTIN_CATALOG, '// stale builtin catalog\n')
                    failure = self.box.check(*args)
                    self.assertEqual(failure.returncode, 1, failure.stdout + failure.stderr)
                    self.assertIn('generated builtin catalog is stale', failure.stderr)
                    self.assertEqual((self.box.root / BUILTIN_CATALOG).read_text(), CURRENT_CATALOG)

                    success = self.box.check(*args)
                    self.assertEqual(success.returncode, 0, success.stdout + success.stderr)
        finally:
            self.box.git('restore', '--source=HEAD', '--staged', '--worktree', BUILTIN_CATALOG)

    def test_work_mapping_and_all_integration_containment(self):
        rust = {'fmt', 'lint_default', 'lib_default', 'tests_related', 'source_rules',
                'skill_generated', 'builtin_catalog_generated', 'spec_tally'}
        cases = [
            ('docs/design/00-overview/00-03-roadmap.md', {'spec_tally'}),
            ('crates/benitoite-core/src/sample.rs', rust),
            ('crates/benitoite-cli/examples/sample.rs', rust),
            ('fuzz/src/sample.rs', rust),
            *[(name, rust | {'licenses', 'advisories', 'crate_deps'}) for name in
              ('Cargo.toml', 'Cargo.lock', 'crates/benitoite-cli/Cargo.toml', 'crates/benitoite-core/Cargo.toml')],
            ('deny.toml', rust | {'licenses', 'advisories'}),
            *[(name, rust | {'advisories'}) for name in ('fuzz/Cargo.toml', 'fuzz/Cargo.lock')],
            *[(path, rust | {'formal_exchange'}) for path in (
                'crates/benitoite-cli/src/cli/formal_check/cycle.rs',
                'crates/benitoite-cli/examples/answer_proof_queries.rs',
                'crates/benitoite-cli/examples/binding_relation_inventory.rs',
                'crates/benitoite-cli/tests/coverage_export.rs',
                'crates/benitoite-cli/tests/desugar_export/lib.rs',
                'crates/benitoite-cli/tests/interval_inventory.rs',
                'crates/benitoite-cli/tests/cli_process/formal_check.rs',
                'crates/benitoite-cli/tests/fixtures/formal-check/settings-entry/deps/dep/Limits.bnt',
                'crates/benitoite-cli/formal-shared/manifest.json',
                'crates/benitoite-core/src/typeck/interval/observation.rs',
                'crates/benitoite-core/src/typeck/decls.rs',
                'crates/benitoite-core/src/typeck/mod.rs',
            )],
            ('scripts/release/about.hbs', {'licenses'}),
            ('tools/skill-eval/sample.py', {'python_syntax', 'migrate_selftests', 'skill_eval_selftest'}),
            ('tools/source-migrate/sample.py', {'python_syntax', 'migrate_selftests'}),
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
            'crates/benitoite-core/src/sample.rs', 'crates/benitoite-cli/examples/sample.rs',
            'crates/benitoite-cli/Cargo.toml', 'crates/benitoite-core/Cargo.toml',
            'fuzz/src/sample.rs', 'fuzz/Cargo.toml', 'fuzz/Cargo.lock',
            *[path for path, units in cases if 'formal_exchange' in units],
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

        self.box.put('crates/benitoite-core/src/change.rs', '// rust\n')
        self.box.put('docs/reference/benitoite.md', 'changed\n')
        syntax = self.box.root / 'docs/design/01-spec/01-02-syntax.md'
        before = syntax.read_bytes()
        syntax.write_bytes(before + b'\nchanged\n')
        try:
            result = self.box.check('--base', self.box.base)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertIn('omitted: spec_examples reference_examples skill_docs', result.stdout)
            self.assertEqual([c for c in self.box.calls() if c[1] == 'test'], [
                ['cargo', 'test', '--workspace', '--lib'],
                ['cargo', 'test', '--workspace', '--test', '*'],
            ])
            self.assertIn('selected checks passed', result.stdout)
        finally:
            syntax.write_bytes(before)
            (self.box.root / 'crates/benitoite-core/src/change.rs').unlink()
            (self.box.root / 'docs/reference/benitoite.md').unlink()

    def test_unsafe_code_forbid_and_allow_rules(self):
        args = ('--level', 'work', '--only', 'source_rules')
        ok = self.box.check(*args)
        self.assertEqual(ok.returncode, 0, ok.stdout + ok.stderr)

        # 許可された場所への allow は通る。
        allowed_files = (
            'crates/benitoite-vm/src/runtime/heap/core.rs',
            'crates/benitoite-vm/src/runtime/heap/core/alloc.rs',
            'crates/benitoite-cli/tests/call_allocations.rs',
        )
        for path in allowed_files:
            self.box.put(path, '#![allow(unsafe_code)]\n')
        try:
            ok = self.box.check(*args)
            self.assertEqual(ok.returncode, 0, ok.stdout + ok.stderr)
        finally:
            for path in allowed_files:
                (self.box.root / path).unlink()

        # unsafe を書かないヒープの層は、根の mod.rs と子の forbid だけを認める。
        safe = 'crates/benitoite-vm/src/runtime/heap/safe'
        safe_files = {
            f'{safe}/mod.rs': '//! layer\n#![forbid(unsafe_code)]\n',
            f'{safe}/arena.rs': '#![forbid(unsafe_code)]\n',
        }
        for path, content in safe_files.items():
            self.box.put(path, content)
        try:
            ok = self.box.check(*args)
            self.assertEqual(ok.returncode, 0, ok.stdout + ok.stderr)

            # 根の禁止が欠けると失敗する。子の forbid は根の代わりにならない。行コメントとブロックコメントの
            # 中の行は禁止にならない（行がちょうど属性でも、ブロックコメントの中なら数えない）。
            root = self.box.root / f'{safe}/mod.rs'
            for content in (
                '//! layer\n',
                '//! layer\n// #![forbid(unsafe_code)]\n',
                '//! layer\n/*\n#![forbid(unsafe_code)]\n*/\n',
                '//! layer\n/* outer /* inner */\n#![forbid(unsafe_code)]\n*/\n',
            ):
                with self.subTest(safe_root=content):
                    root.write_text(content)
                    failed = self.box.check(*args)
                    self.assertEqual(failed.returncode, 1, failed.stdout + failed.stderr)
                    self.assertIn('missing #![forbid(unsafe_code)] in the heap safe layer root', failed.stderr)
            # ブロックコメントの後の行の禁止は数える。
            root.write_text('/* note */\n#![forbid(unsafe_code)]\n')
            ok = self.box.check(*args)
            self.assertEqual(ok.returncode, 0, ok.stdout + ok.stderr)
            # 根の禁止より前に認めるのは、空行とコメントだけである。文字列の中の行や、文字列の `//` の後に始まる
            # ブロックコメントの中の行は、行がちょうど属性でも禁止にならない。
            for content in (
                'const EXAMPLE: &str = r#"\n#![forbid(unsafe_code)]\n"#;\n',
                'const EXAMPLE: &str = "//"; /*\n#![forbid(unsafe_code)]\n*/\n',
            ):
                with self.subTest(safe_root=content):
                    root.write_text(content)
                    failed = self.box.check(*args)
                    self.assertEqual(failed.returncode, 1, failed.stdout + failed.stderr)
                    self.assertIn('missing #![forbid(unsafe_code)] in the heap safe layer root', failed.stderr)
            # 行コメントの中の `/*` はブロックコメントを始めない。複数行にまたがる入れ子を閉じた後の禁止は数える。
            for content in (
                '// /*\n#![forbid(unsafe_code)]\n',
                '/* outer\n/* inner\n*/ still outer\n*/\n#![forbid(unsafe_code)]\n',
            ):
                with self.subTest(safe_root=content):
                    root.write_text(content)
                    ok = self.box.check(*args)
                    self.assertEqual(ok.returncode, 0, ok.stdout + ok.stderr)
            # 層はあるが根の mod.rs が無いときも失敗する。
            root.unlink()
            failed = self.box.check(*args)
            self.assertEqual(failed.returncode, 1, failed.stdout + failed.stderr)
            self.assertIn('missing #![forbid(unsafe_code)] in the heap safe layer root', failed.stderr)
            root.write_text(safe_files[f'{safe}/mod.rs'])

            # VM のヒープのモジュールがある木では、層が要る。層があれば通る。
            heap_mod = 'crates/benitoite-vm/src/runtime/heap/mod.rs'
            self.box.put(heap_mod, '//! heap\n')
            try:
                ok = self.box.check(*args)
                self.assertEqual(ok.returncode, 0, ok.stdout + ok.stderr)
                moved = self.box.root / f'{safe}.moved'
                (self.box.root / safe).rename(moved)
                try:
                    failed = self.box.check(*args)
                    self.assertEqual(failed.returncode, 1, failed.stdout + failed.stderr)
                    self.assertIn('missing the heap safe layer: ' + safe, failed.stderr)
                finally:
                    moved.rename(self.box.root / safe)
            finally:
                (self.box.root / heap_mod).unlink()

            # 層の下で禁止を緩める属性や、forbid の行のほかの語は失敗する（深い階層も同じ）。
            for bad_path, content in (
                (f'{safe}/arena.rs', '#![allow(unsafe_code)]\n'),
                (f'{safe}/arena.rs', '#![forbid(unsafe_code)]\n#[allow(unsafe_code)]\nfn f() {}\n'),
                (f'{safe}/mod.rs', '#![forbid(unsafe_code)]\n#![expect(unsafe_code)]\n'),
                (f'{safe}/nested/deep.rs', '#[allow(unsafe_code)]\n'),
            ):
                with self.subTest(safe_bad=bad_path, content=content.strip()):
                    path = self.box.root / bad_path
                    before = path.read_text() if path.exists() else None
                    self.box.put(bad_path, content)
                    try:
                        failed = self.box.check(*args)
                        self.assertEqual(failed.returncode, 1, failed.stdout + failed.stderr)
                        self.assertIn('in the heap safe layer: ' + bad_path, failed.stderr)
                    finally:
                        if before is None:
                            path.unlink()
                        else:
                            path.write_text(before)
        finally:
            for path in safe_files:
                (self.box.root / path).unlink()
            nested = self.box.root / f'{safe}/nested'
            if nested.exists():
                nested.rmdir()
            (self.box.root / safe).rmdir()

        # vm 以外のクレートの根から #![forbid(unsafe_code)] が欠けると失敗する。
        for root_file in ('crates/benitoite-core/src/lib.rs', 'crates/benitoite-cli/src/main.rs', 'crates/benitoite-bench/src/lib.rs'):
            with self.subTest(missing_forbid=root_file):
                path = self.box.root / root_file
                before = path.read_text()
                path.write_text('// no forbid\n')
                try:
                    failed = self.box.check(*args)
                    self.assertEqual(failed.returncode, 1, failed.stdout + failed.stderr)
                    self.assertIn('missing #![forbid(unsafe_code)]', failed.stderr)
                finally:
                    path.write_text(before)

        # 根のファイルの 2 行目に unsafe_code を書く場合も失敗する。
        core_lib = self.box.root / 'crates/benitoite-core/src/lib.rs'
        before = core_lib.read_text()
        core_lib.write_text('#![forbid(unsafe_code)]\n// unsafe_code comment\n')
        try:
            failed = self.box.check(*args)
            self.assertEqual(failed.returncode, 1, failed.stdout + failed.stderr)
            self.assertIn('unsafe_code outside the allowed files', failed.stderr)
        finally:
            core_lib.write_text(before)

        # 根以外の forbid・allow や vm の根の forbid・allow、core 配下の深い allow は失敗する。
        for bad_path, content in (
            ('crates/benitoite-core/src/extra.rs', '#![forbid(unsafe_code)]\n'),
            ('crates/benitoite-core/src/extra.rs', '#[allow(unsafe_code)]\n'),
            ('crates/benitoite-vm/src/lib.rs', '#![forbid(unsafe_code)]\n'),
            ('crates/benitoite-vm/src/lib.rs', '#![allow(unsafe_code)]\n'),
            ('crates/benitoite-vm/src/runtime/heap/core/nested/bad.rs', '#![allow(unsafe_code)]\n'),
        ):
            with self.subTest(bad_path=bad_path, content=content.strip()):
                path = self.box.root / bad_path
                before = path.read_text() if path.exists() else None
                self.box.put(bad_path, content)
                try:
                    failed = self.box.check(*args)
                    self.assertEqual(failed.returncode, 1, failed.stdout + failed.stderr)
                    self.assertIn('unsafe_code outside the allowed files', failed.stderr)
                finally:
                    if before is None:
                        path.unlink()
                    else:
                        path.write_text(before)

    def test_crate_deps_selection_and_validation(self):
        # 許可される名前（部分一致しない miow・my-rustls・rustix_mock など）は通る。
        self.box.put('.external/deps.json', json.dumps({
            'core': 'benitoite-core v0.0.15\nserde_json v1.0.151\nmiow v0.6.0\nmy-rustls v0.1.0\nrustix_mock v0.1.0\n',
            'cli': 'benitoite-cli v0.0.15\n└── benitoite-vm v0.0.15\n    └── feature "gc-mark-sweep"\n',
            'bench': 'benitoite-bench v0.0.15\n[dev-dependencies]\n└── benitoite-cli v0.0.15\n',
        }))
        self.box.env['POLICY_CRATE_DEPS'] = str(self.box.bin / 'deps.json')
        try:
            for level in ('work', 'change'):
                result = self.box.check('--level', level, '--only', 'crate_deps')
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                self.assertEqual(self.box.calls(), [
                    ['cargo', 'tree', '--offline', '--locked', '-e', 'normal', '-p', 'benitoite-core',
                     '--target', 'all', '--prefix', 'none', '--format', '{p}'],
                    ['cargo', 'tree', '--offline', '--locked', '-e', 'normal,features', '-p', 'benitoite-cli'],
                    ['cargo', 'tree', '--offline', '--locked', '-e', 'normal,dev,features', '-p', 'benitoite-bench'],
                ])
            # 禁じた完全一致・前方一致のパッケージは失敗する。
            for forbidden in ('wasmtime', 'mio', 'signal-hook', 'ureq', 'rustls', 'rustix',
                              'wasmtime-environ', 'signal-hook-mio', 'ureq-proto', 'rustls-pki-types', 'rustix-extra'):
                with self.subTest(forbidden=forbidden):
                    self.box.put('.external/deps.json', json.dumps({
                        'core': f'benitoite-core v0.0.15\n{forbidden} v1.0.0\n',
                        'cli': 'benitoite-cli v0.0.15\n',
                        'bench': 'benitoite-bench v0.0.15\n',
                    }))
                    failed = self.box.check('--level', 'work', '--only', 'crate_deps')
                    self.assertEqual(failed.returncode, 1, failed.stdout + failed.stderr)
                    self.assertIn(forbidden, failed.stderr)
            # CLI の通常ビルドに test-hooks が現れたら失敗する。
            self.box.put('.external/deps.json', json.dumps({
                'core': 'benitoite-core v0.0.15\n',
                'cli': 'benitoite-cli v0.0.15\n└── benitoite-vm feature "test-hooks"\n',
                'bench': 'benitoite-bench v0.0.15\n',
            }))
            failed = self.box.check('--level', 'work', '--only', 'crate_deps')
            self.assertEqual(failed.returncode, 1, failed.stdout + failed.stderr)
            self.assertIn('test-hooks', failed.stderr)
            # benitoite-bench の全依存に test-hooks が現れたら失敗する。
            self.box.put('.external/deps.json', json.dumps({
                'core': 'benitoite-core v0.0.15\n',
                'cli': 'benitoite-cli v0.0.15\n',
                'bench': 'benitoite-bench v0.0.15\n[dev-dependencies]\n└── benitoite-vm feature "test-hooks"\n',
            }))
            failed = self.box.check('--level', 'work', '--only', 'crate_deps')
            self.assertEqual(failed.returncode, 1, failed.stdout + failed.stderr)
            self.assertIn('test-hooks', failed.stderr)
        finally:
            self.box.env.pop('POLICY_CRATE_DEPS', None)

    def test_change_mapping_conditional_checks_and_stops(self):
        rust = {'fmt', 'lint_default', 'lint_heap', 'test_default_all', 'test_heap_all',
                'test_stress', 'doc_default', 'source_rules', 'skill_generated', 'builtin_catalog_generated', 'spec_tally', 'long_only'}
        cases = [
            ('notes.md', set()),
            ('crates/benitoite-core/src/change.rs', rust),
            ('crates/benitoite-vm/src/vm/change.rs', rust),
            ('crates/benitoite-vm/src/runtime/heap/change.rs', rust | {'heap_checks'}),
            ('Cargo.toml', rust | {'licenses', 'crate_deps'}),
            ('Cargo.lock', rust | {'licenses', 'crate_deps'}),
            ('deny.toml', rust | {'licenses'}),
            ('crates/benitoite-cli/Cargo.toml', rust | {'licenses', 'crate_deps'}),
            ('crates/benitoite-bench/Cargo.toml', rust | {'licenses', 'crate_deps'}),
            ('crates/benitoite-bench/examples/bench_run.rs', rust),
            ('crates/benitoite-cli/testdata/io/é.txt', rust),
            ('fuzz/src/change.rs', rust),
            ('fuzz/Cargo.toml', rust),
            ('fuzz/Cargo.lock', rust),
            ('scripts/check.sh', {'policy_selftest'}),
            ('scripts/check/test_policy.py', {'policy_selftest'}),
            ('scripts/check-heap.sh', {'heap_checks', 'policy_selftest'}),
            ('scripts/fuzz-seed.sh', rust | {'policy_selftest'}),
            ('scripts/release/licenses.sh', {'licenses', 'policy_selftest'}),
            ('scripts/release/about.hbs', {'licenses'}),
            ('scripts/release/about.toml', {'licenses'}),
            ('tools/skill-eval/change.py', {'python_syntax', 'migrate_selftests', 'skill_eval_selftest'}),
            ('tools/source-migrate/change.py', {'python_syntax', 'migrate_selftests'}),
            ('docs/2026-10-19-test/historical-tools/named-arguments-migrate/tools/named-arguments-migrate/old.py', set()),
            ('docs/2026-10-19-test/historical-tools/named-arguments-migrate/crates/benitoite/examples/named_arguments_inventory.rs', set()),
            ('tools/spec-coverage/change.py', {'python_syntax', 'migrate_selftests', 'spec_tally'}),
            ('docs/design/01-spec/01-02-syntax.md', {'spec_examples', 'spec_tally', 'skill_generated', 'skill_docs'}),
            ('docs/design/01-spec/change.md', {'spec_examples', 'spec_tally'}),
            ('docs/design/00-overview/00-03-roadmap.md', {'spec_tally'}),
            ('docs/reference/benitoite.md', {'reference_examples'}),
            ('unknown.input', set()),
        ]
        heading_inputs = {
            'crates/benitoite-core/src/change.rs', 'crates/benitoite-vm/src/vm/change.rs',
            'crates/benitoite-vm/src/runtime/heap/change.rs', 'fuzz/Cargo.toml', 'fuzz/Cargo.lock',
            'crates/benitoite-cli/Cargo.toml', 'crates/benitoite-bench/Cargo.toml',
            'crates/benitoite-bench/examples/bench_run.rs', 'crates/benitoite-cli/testdata/io/é.txt',
            'fuzz/src/change.rs',
            'scripts/check.sh', 'scripts/check/test_policy.py',
            'scripts/check-heap.sh', 'scripts/fuzz-seed.sh', 'scripts/release/licenses.sh',
            'scripts/release/about.hbs', 'scripts/release/about.toml',
            'tools/skill-eval/change.py', 'tools/source-migrate/change.py', 'tools/spec-coverage/change.py',
            'docs/design/01-spec/01-02-syntax.md', 'docs/design/01-spec/change.md',
            'docs/design/00-overview/00-03-roadmap.md',
        }
        for path, units in cases:
            with self.subTest(path=path):
                file = self.box.root / path
                before = file.read_bytes() if file.exists() else None
                self.box.put(path, (before.decode() if before else '') + '\n# changed\n')
                try:
                    stopped = path == 'unknown.input'
                    result = self.box.check('--level', 'change', '--base', self.box.base, '--dry-run')
                    self.assertEqual(result.returncode, 3 if stopped else 0, result.stdout + result.stderr)
                    selected = set(re.findall(r'^   \[([a-z_]+)\]', result.stdout, re.MULTILINE))
                    extra = {'heading_refs'} if path in heading_inputs else set()
                    self.assertEqual(selected, units | {'formal_exchange', 'advisories'} | extra, result.stdout)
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
        self.box.put('crates/benitoite-core/src/change.rs', '// rust\n')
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
                    ['cargo', 'clippy', '--workspace', '--lib', '--bins', '--no-default-features', '--features', 'gc-mark-sweep,heap-safe'],
                    ['cargo', 'clippy', '--workspace', '--lib', '--tests', '--examples', '--no-default-features', '--features', 'gc-mark-sweep,heap-safe'],
                    ['cargo', 'clippy', '--workspace', '--all-targets', '--no-default-features', '--features', 'gc-mark-sweep,heap-safe,heap-verify,alloc-stats'],
                    ['cargo', 'test', '--workspace', '--all-targets'],
                    ['cargo', 'test', '--workspace', '--all-targets', '--no-default-features', '--features', 'gc-mark-sweep,heap-safe,heap-verify'],
                    ['cargo', 'test', '--workspace', '--lib', '--tests', '--no-default-features', '--features', 'gc-mark-sweep,heap-safe,heap-verify,gc-stress'],
                    ['cargo', 'test', '--workspace', '--doc'],
                    ['cargo', 'run', '-q', '-p', 'benitoite-cli', '--example', 'gen_skill'],
                    ['cargo', 'run', '-q', '-p', 'benitoite-std', '--example', 'gen_builtin_catalog'],
                    *EXCHANGE_COMMANDS,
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
                                 ['gc-mark-sweep,heap-safe,heap-verify', 'gc-mark-sweep,heap-safe,heap-verify,gc-stress'])
                self.assertEqual(result.stdout.count('completed 2 long tests'), 2)
                self.assertIn('selected checks passed', result.stdout)
        finally:
            syntax.write_bytes(before)
            (self.box.root / 'crates/benitoite-core/src/change.rs').unlink()
            (self.box.root / 'docs/reference/benitoite.md').unlink()

    def test_change_partial_selection_preserves_configurations_and_failures(self):
        args = ['--level', 'change', '--base', 'missing-base', '--only',
                'test_default_all,test_heap_all,test_stress,doc_default,lint_heap,heap_checks,formal_exchange,licenses,spec_examples,reference_examples,skill_docs']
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
                ['cargo', 'clippy', '--workspace', '--all-targets', '--no-default-features', '--features', 'gc-mark-sweep,heap-safe,heap-verify,alloc-stats'],
                ['cargo', 'test', '--workspace', '--all-targets'],
                ['cargo', 'test', '--workspace', '--all-targets', '--no-default-features', '--features', 'gc-mark-sweep,heap-safe,heap-verify'],
                ['cargo', 'test', '--workspace', '--lib', '--tests', '--no-default-features', '--features', 'gc-mark-sweep,heap-safe,heap-verify,gc-stress'],
                ['cargo', 'test', '--workspace', '--doc'],
                ['cargo', 'deny', '--version'], ['cargo', 'deny', 'check', 'licenses'],
                ['check-heap.sh'], *EXCHANGE_COMMANDS,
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
                *[['cargo', 'test', '-q', '-p', 'benitoite-cli', '--test', name]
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
                        self.assertEqual(re.findall(r'^   \[([a-z_]+)\]', plan.stdout, re.MULTILINE), [only] if only else ['formal_exchange', 'release_stack', 'advisories'])
                        result = self.box.check(*args)
                        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                        calls = self.box.calls()
                        executions = [c for c in calls if '--release' in c or '--ignored' in c]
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
        for level, expected in [('work', []), ('change', ['formal_exchange', 'advisories']),
                                ('release', ['formal_exchange', 'release_stack', 'advisories'])]:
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
            notes=['Announcement: https://example.invalid/advisory',
                   'Solution: Upgrade to >=1.2.4 (try `cargo update -p fixture`)']))
            + record('summary', dict(advisories=dict(errors=1, warnings=0, notes=0, helps=0))))
        unavailable = dict(exit=1, stderr=record('log', dict(level='ERROR', message='failed to fetch advisory database: network unavailable')))
        config = dict(exit=1, stderr=record('log', dict(level='ERROR', message="failed to parse config from 'deny.toml'")))
        locked = dict(exit=1, stderr=record('log', dict(level='ERROR', message=
            '`cargo metadata` exited with an error: error: cannot update the lock file fuzz/Cargo.lock because --locked was passed to prevent this')))
        locked_legacy = dict(exit=1, stderr=record('log', dict(level='ERROR', message=
            'the lock file needs to be updated but --locked was passed to prevent this')))
        index = dict(stderr=record('diagnostic', dict(code='index-failure', severity='warning'))
                     + record('summary', dict(advisories=dict(errors=0, warnings=1, notes=0, helps=0))))
        # 0.22.3 は ignore があるときだけ、これらの診断を出す。
        ignore_diagnostics = [
            ('advisory-ignore-expired', 'note', 'ignored advisory expired'),
            ('advisory-ignore-disallowed-dependent', 'warning', "direct dependent 'fixture' was not explicitly allowed"),
            ('advisory-ignore-allowed-dependent-missing', 'warning', 'direct dependency not found'),
            ('advisory-withdrawn', 'warning', 'this advisory was withdrawn on 2026-12-03'),
            ('patched', 'warning', 'ignored advisory can be fixed by updating'),
        ]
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
            (dict(stderr=record('diagnostic', dict(severity='warning', code='future-code'))
                  + record('summary', dict(advisories=dict(errors=0, warnings=1, notes=0, helps=0)))),
             clear, ['unverified', 'clear'], 0),
            (dict(stderr=record('log', dict(level='ERROR', message=[]))),
             clear, ['unverified', 'clear'], 0),
            (dict(exit=0, stderr=finding['stderr']), clear, ['unverified', 'clear'], 0),
            (index, clear, ['unverified', 'clear'], 0),
            *((dict(stderr=record('diagnostic', dict(severity=severity, code=code, message=message))
                    + record('summary', dict(advisories=dict(
                        errors=0, warnings=int(severity == 'warning'), notes=int(severity == 'note'), helps=0)))),
               clear, ['error', 'clear'], 1) for code, severity, message in ignore_diagnostics),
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
            url = 'https://github.com/RustSec/advisory-db'
            fetched = '2026-12-04T04:24:01.158064Z'
            def record(message, level='DEBUG', timestamp='2026-12-04T04:24:00.405557Z'):
                return json.dumps(dict(type='log', fields=dict(
                    level=level, message=message, timestamp=timestamp))) + '\n'
            stdout = record('paths: ' + ' '.join(path + '/source' for path in paths))
            summary = json.dumps(dict(type='summary', fields=dict(advisories=dict(
                errors=0, warnings=0, notes=0, helps=0)))) + '\n'
            def stderr(action):
                return (record(f"Fetching advisory database with git cli from '{url}'")
                        + record(f'{action} {url}')
                        + record(f'advisory database {url} fetched in 752ms', 'INFO', fetched)
                        + record('loading advisory database from ' + str(self.box.root))
                        + summary)
            self.box.put('.external/advisories.json', json.dumps({
                name: dict(stdout=stdout, stderr=stderr(action))
                for name, action in (('workspace', 'fetched'), ('fuzz', 'cloned'))
            }))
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
                self.assertEqual(target['databases'], [dict(
                    url=url, fetched=fetched, path='<repo>', commit=self.box.base)])
            commands = self.box.calls()
            effective = str(evidence.resolve() / 'deny.effective.toml')
            for command in commands[1:]:
                self.assertEqual(command[command.index('--config') + 1], effective)

    def test_database_metadata_without_unique_match_does_not_change_check_result(self):
        url = 'https://github.com/RustSec/advisory-db'
        other = 'https://example.invalid/advisory-db'
        fetched = '2026-12-04T04:24:01.158064Z'
        def log(message, level='DEBUG'):
            return json.dumps(dict(type='log', fields=dict(
                level=level, message=message, timestamp=fetched))) + '\n'
        summary = json.dumps(dict(type='summary', fields=dict(advisories=dict(
            errors=0, warnings=0, notes=0, helps=0)))) + '\n'
        loading = log('loading advisory database from ' + str(self.box.root))
        result, report = self.run_cases(
            dict(stderr=(log(f"Fetching advisory database with git cli from '{url}'")
                         + log(f"Fetching advisory database with git cli from '{other}'")
                         + log(f'fetched {url}')
                         + log(f'advisory database {url} fetched in 752ms', 'INFO')
                         + loading + summary)),
            dict(stderr=loading + summary),
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertEqual([target['state'] for target in report['targets']], ['clear', 'clear'])
        load = dict(url=None, fetched=None, path='<repo>', commit=self.box.base)
        self.assertCountEqual(report['targets'][0]['databases'], [
            dict(url=url, fetched=fetched, path=None, commit=None),
            dict(url=other, fetched=None, path=None, commit=None),
            load,
        ])
        self.assertEqual(report['targets'][1]['databases'], [load])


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
                    'gc-mark-sweep,heap-safe,heap-verify' + (',gc-stress' if configuration == 'stress' else ''),
                    '--lib', '--tests', '--', '--ignored', '--skip', 'export_coverage',
                    '--skip', 'export_desugar_corpus', '--skip', 'export_standard_bodies',
                    '--skip', 'export_annotation_rejection_sources',
                ]])
                self.assertIn('completed 2 long tests', result.stdout)
                self.assertIn('cargo progress', result.stderr)
        result = self.run_runner('--kind', 'release-stack', '--configuration', 'release')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.box.calls(), [[
            'cargo', 'test', '--release', '-p', 'benitoite-core', '--lib', '--',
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
