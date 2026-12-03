#!/usr/bin/env python3
"""RV-K10.07 の追加対照。リポジトリの根から実行する。"""

import argparse
from copy import deepcopy
import hashlib
import json
from pathlib import Path
import shlex
import shutil
import subprocess
import sys
from tempfile import mkdtemp
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
TESTS = ROOT / 'formal/tests'
CHECK = ROOT / 'scripts/check'
BIN = ROOT / 'formal/.lake/build/bin'
sys.path[:0] = [str(CHECK), str(TESTS)]
import formal_interval
import formal_plan
import interval_shift_vm
import p1_scope


def require(condition, actual):
    if not condition:
        raise ValueError(actual)


def read(file):
    return json.loads(file.read_bytes())


def write(file, value):
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text(json.dumps(value, ensure_ascii=False) + '\n', encoding='utf-8')


def run(log, argv, code=0, *, cwd=ROOT, contains=None):
    result = subprocess.run(argv, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                            text=True, encoding='utf-8', check=False)
    log.write_text(result.stdout, encoding='utf-8')
    require(result.returncode == code, f'{log.name}: exit {result.returncode}, expected {code}\n{result.stdout}')
    require(contains is None or contains in result.stdout, f'{log.name}: missing {contains!r}\n{result.stdout}')
    return result.stdout


def profile_control(profile, out):
    """実報告がなくても準備できる、件数読者の境界の対照。"""
    roots = {'interval': out, 'desugar': out / 'desugar'}
    comparison = out / 'comparison'
    manifest = read(profile)
    require(len(manifest['profiles']) == 10, 'profile の対照には正例の 10 行が必要')
    target = comparison / 'profile-manifest.json'
    write(target, manifest)
    # 正例では profile の読取りを終え、次の実ソース資料を探す。
    sources = comparison / 'real-source-summary.json'
    try:
        formal_interval.counts(roots)
    except FileNotFoundError as exc:
        require(Path(exc.filename) == sources, str(exc))
    else:
        raise ValueError('counts が次段の資料を要求しなかった')
    removed = manifest['profiles'].pop()
    write(target, manifest)
    try:
        formal_interval.counts(roots)
    except AssertionError as exc:
        require(str(exc) == 'missing profile/mode', str(exc))
    else:
        raise ValueError('counts が profile/mode の欠落を受理した')
    print(f'counts: {removed["profile"]}/{removed["mode"]} を除くと missing profile/mode', flush=True)


def shifts_input(vm, out):
    shutil.copytree(vm, out, ignore=shutil.ignore_patterns('shifts'))
    require((vm / 'shifts/original/interval-material.json').is_file(), '元の shifts の材料がない')


def shifts_reader(vm, out):
    shifts_input(vm, out)
    missing = out / 'shifts/original/interval-material.json'
    try:
        # 材料の読取りより前に Lean や CLI を呼ばない。
        interval_shift_vm.exercise(None, out / 'shifts', ROOT)
    except FileNotFoundError as exc:
        require(Path(exc.filename) == missing, str(exc))
    else:
        raise ValueError('シフト読者が shifts の欠落を受理した')
    print('シフト読者: shifts/original/interval-material.json の欠落を拒否', flush=True)


def external_control(writer, out):
    name = 'testdata/concurrency/c12-all-results.bnt'
    key = ('golden', name)
    manifest = read(ROOT / 'crates/benitoite/tests/desugar_export/exchange-manifest.json')
    [fixed] = [row for row in manifest['programs'] if p1_scope.input_key(row) == key]
    expected = p1_scope.expected_inputs([fixed])
    require(expected == {key: ['Task.all']}, expected)
    # 文書の版・標準表は writer のものを保持し、照合対象を同じ一行にそろえる。
    docs = []
    for role in ('corpus', 'builtins', 'stdlib'):
        index = p1_scope.input_document(writer / f'named-programs-{role}.json', binary_json=False)
        require(index.duplicate is None, f'{role}: 入力鍵が重複している')
        docs.append(dict(index.header, inputs=[index.row(key)]))
    out.mkdir()
    report = p1_scope.ScopeReport(out / 'accepted.json')
    report.add_exports(*docs, expected)
    report.write()
    require(read(report.output)['counts'] == {'outside': 1}, '元の入力が P1 の対象外として報告されない')
    bad = deepcopy(docs)
    [b], [s] = bad[1]['inputs'], bad[2]['inputs']
    for row, field, reference in (
        (b, 'primitives', dict(kind='primitive', name='Task.all', owner=None)),
        (s, 'standardRefs', dict(kind='primitive', keys=['Task.all', 'Task.all'])),
    ):
        require(row[field].count(reference) == 1, f'{field}: Task.all の参照が一件でない')
        row[field].remove(reference)
    for role, doc in zip(('corpus', 'builtins', 'stdlib'), bad):
        write(out / f'{role}-without-task-all.json', doc)
    reason = f"{key}: P1 outside names: expected ['Task.all'], got []"
    try:
        p1_scope.ScopeReport(out / 'rejected.json').add_exports(*bad, expected)
    except ValueError as exc:
        require(str(exc) == reason, str(exc))
    else:
        raise ValueError('P1 の読者が外部名の欠落を受理した')
    print(reason, flush=True)


def alias_inputs(directory, out):
    stem = 'alias-range-atom-order'
    c, b, s = (directory / f'{stem}-{role}.json' for role in ('corpus', 'builtins', 'stdlib'))
    changed = read(c)
    [row] = changed['inputs']

    def effect(name):
        [definition] = [d for d in row['definitions'] if d['name'].partition(' (')[0] == name]
        return definition['name'], definition['scope']['inScope']['core']['header']['params'][0]['fn']['eff']

    definition, absolute = effect('absolute')
    _, based = effect('based')

    def read_atom(effects):
        [atom] = [a for a in effects if a['name']['value'] == 'IO.File.Read']
        return atom

    old, new = read_atom(absolute), read_atom(based)
    require(old['name']['ix'] == {'fixed': {'path': {'tree': ['data']}}}, old)
    require(new['name']['ix'] == {'fixed': {'based': {'base': 'root', 'pattern': {'tree': ['data']}}}}, new)
    old['name']['ix'] = deepcopy(new['name']['ix'])
    write(out / 'other-atom.json', changed)
    duplicate = read(b)
    [entry] = duplicate['inputs']
    duplicate['inputs'].append(entry)
    write(out / 'duplicate-builtin.json', duplicate)
    return c, b, s, row['name'], definition


def alias_control(directory, out):
    c, b, s, name, definition = alias_inputs(directory, out)
    pos, neg = out / 'desugar-good.json', out / 'desugar-bad.json'
    run(out / 'desugar-good.log', [BIN / 'desugarDiff', c, b, s, pos])
    require(read(pos)['mismatches'] == [], read(pos))
    run(out / 'desugar-bad.log', [BIN / 'desugarDiff', out / 'other-atom.json', b, s, neg], 1)
    [diff] = read(neg)['mismatches']
    require((diff['input'], diff['definition']) == (name, definition)
            and diff['path'].startswith('definition.header.params[0].fn.eff'), diff)
    print(f'desugarDiff: 0 / 1、{diff["definition"]} の {diff["path"]}', flush=True)
    good, bad = out / 'builtin-good.json', out / 'builtin-bad.json'
    run(out / 'builtin-good.log', [BIN / 'builtinCheck', c, b, s, good])
    report = read(good)
    require(report['checkedInputs'] == 1 and report['errors'] == [], report)
    run(out / 'builtin-bad.log', [BIN / 'builtinCheck', c, out / 'duplicate-builtin.json', s, bad], 2,
        contains='duplicate builtins input identity')
    require(not bad.exists(), '重複の診断を比較報告として発行した')
    print('builtinCheck: 0 / 2、duplicate builtins input identity', flush=True)


def fixed_parts(prior, surface, out):
    part = prior / 'range-part/attempts/range-sources-0000'
    require(read(part / 'part.json')['exit']['code'] == 0, 'range-sources の部分が不成功')
    summary = read(part / 'data/desugar/range-source-comparison/summary.json')
    rejection = summary['rejectionReport']
    require((summary['status'], summary['rejections'], rejection['status'], rejection['preparationRejected'])
            == ('passed', 8, 'passed', 0), 'range-sources の既定拒否が 8 件でないか、比較が不成功')
    print('range-sources: 部分終了 0、元ソースの拒否 8（比較入力の準備拒否 0）', flush=True)
    budget = prior / 'budget-part/attempts/budget-whole-inner-0000/part.json'
    b = read(budget)
    s = read(surface)
    [row] = b['rows']
    require((s['stage'], s['exit']['code'], b['stage'], b['exit']['code'],
             b['commandExits'][0]['exit']['code'], row['comparison'], row['reason']) ==
            ('surface-all', 0, 'budget-whole-inner', 0, 1, 'expectedRejection', 'budgetExceeded'),
            'C16 の部分の種類・終了・予算の判定が異なる')
    require(sum(row['rust']['status'] == 'rejected' for row in s['rows']) == 499,
            'C16 の表層部分の拒否が 499 行でない')
    for side in ('rust', 'lean'):
        require((row[side]['status'], row[side]['code'], row[side]['location'])
                == ('rejected', 'E0519', None), row)
    message = 'C16 実測: 拒否 500 行、未結合 0 行'
    run(out / 'c16.log', [sys.executable, '-B', HERE.parent / 'k10.05/verify_adoption.py',
                         out / 'c16', '--registered', '--c16', surface, budget], contains=message)
    print(message, flush=True)


def force_audit_fuel(out):
    body = (ROOT / 'formal/CoverageDiff/Main.lean').read_text(encoding='utf-8')
    ordinary = 'let irFuel := Coverage.domainReport m.program m.constructors view (Coverage.initialDomain t) [p]'
    forced = 'let irFuel := Coverage.usefulFuelWithView m.program m.constructors view 0 [t] [[p]] [.wild]'
    require(body.count(ordinary) == 1, 'coverageDiff の燃料監査の呼出しが変わった')
    source = out / 'CoverageFuelProbe.lean'
    source.write_text(body.replace(ordinary, forced), encoding='utf-8')
    tool = out / 'coverageDiff'
    command = shlex.join(['lake', 'env', 'lean', '-M', '12288', '--run', str(source)])
    tool.write_text(f'#!/bin/sh\ncd {shlex.quote(str(ROOT / "formal"))} || exit 2\nexec {command} "$@"\n',
                    encoding='utf-8')
    tool.chmod(0o700)
    return tool


def coverage_part(inputs, out, expected, forced_tool=None):
    p = formal_plan
    stage = 'coverage-total'
    identifier = stage + '-0000'
    bundle = out / 'bundle'
    write(bundle / 'coverage-source/named-all-corpus.json', inputs)

    def git(*args):
        return subprocess.check_output(['git', *args], cwd=ROOT)

    lean = subprocess.check_output(['lean', '--version'], cwd=ROOT / 'formal', text=True).strip()
    config = dict(cargoFeatures=[], leanArgs=['-M', '12288'], exchangeVersions=p._DOCUMENT_VERSIONS,
                  seed=0, proofSteps=dict(value=100000, source='製品の既定'), timeoutSeconds=p._TIMEOUTS,
                  memoryLimits=p._MEMORY_LIMITS,
                  proofExchange=dict(maxRounds=2, proofMultiplier=10, source='比較の既定'))
    state = dict(changedPaths=[path.decode() for path in git('diff', '--name-only', '-z', 'HEAD').split(b'\0') if path],
                 diffSha256=hashlib.sha256(git('diff', '--binary', 'HEAD')).hexdigest(), untracked=[])
    actual_tool, actual_argv = p._tool_file, p._stage_argv

    def tool_file(name):
        return forced_tool if forced_tool is not None and name == 'coverageDiff' else actual_tool(name)

    def stage_argv(spec, data):
        argv = actual_argv(spec, data)
        if forced_tool is not None and spec.stage == stage:
            argv[0] = str(forced_tool)
        return argv

    toolchain = ROOT / 'formal/lean-toolchain'
    tools = [dict(name=name, version=lean if name == 'lean' else tool_file(name).name,
                  sha256=p.digest(tool_file(name))) for name in sorted(p._unit_tools(stage) | {'lean'})]
    tools.append(dict(name='lean-toolchain', version=toolchain.read_text().strip(), sha256=p.digest(toolchain)))
    unit = dict(id=identifier, stage=stage, first=0, last=1, dependsOn=[], keys=[p._gate_key(stage)],
                rowKeys=[], expected=[])
    plan = dict(version=1, profile='local', base='3e0f9bace287fb2bd1d6c489203b8e77e6b87478',
                head=git('rev-parse', 'HEAD').decode().strip(), source=state, config=config, tools=tools,
                artifacts=[p._reference(bundle, file) for file in bundle.rglob('*.json')], units=[unit])
    draft = out / 'draft.json'
    write(draft, plan)
    prepared, attempts, merged = (out / name for name in ('prepared', 'attempts', 'merged'))
    p._prepare_cli(draft, prepared)
    plan_path, bundle = prepared / 'execution-plan.json', prepared / 'bundle'
    part = attempts / identifier
    attempts.mkdir()
    # 差し替えるのは局所計画の子の実体だけ。部分・合成の判定は既存の実行器を通す。
    with patch.object(p, '_tool_file', tool_file), patch.object(p, '_stage_argv', stage_argv):
        require(p._run_plan(plan_path, bundle, identifier, part) == expected, 'coverage の run 終了が異なる')
    result = read(part / 'part.json')
    [command] = result['commandExits']
    require(command['exit']['code'] == result['exit']['code'] == expected, 'coverage の子または部分の終了が異なる')
    require(result['rows'] == [] and result['counts']['notComparable'] == 0, 'coverage の失敗を比較不能にした')
    report = read(part / 'data/coverage/report.json')
    require((report['cases'], report['matched'], report['mismatched'], report['fuelExhausted'])
            == (1, 1, 0, expected), 'coverage の燃料以外に差がある')
    require(report['fuel']['irrefutable'] == expected, '燃料切れが指定した監査で発生していない')
    require(len(report['fuelExamples']) == expected, 'coverage の燃料切れの明細が異なる')
    shell = ['bash', 'scripts/check-formal.sh']
    run(out / 'merge.log', [*shell, 'merge', '--plan', plan_path, '--input', bundle, '--results',
                           attempts, '--output', merged], expected,
        contains='unexpected command exit 1' if expected else None)
    if expected:
        require(not (merged / 'results.json').exists(), '燃料切れの部分を合成した')
        require(read(part / 'stage-failure.json')['reason'] == 'unexpected command exit 1',
                '燃料切れの段の失敗理由が異なる')
    else:
        run(out / 'verify.log', [*shell, 'verify', '--plan', plan_path, '--output', merged, '--final'])
    print(f'coverage-total: 子・部分・合成={expected}、fuelExhausted={expected}', flush=True)


def coverage_control(out):
    fixed = read(TESTS / 'named-exchange/coverage.json')
    [case] = [row for row in fixed['cases'] if row['name'] == 'integer']
    inputs = dict(fixed, cases=[case], boundaryCases=1, randomCases=0)
    coverage_part(inputs, out / 'coverage-ok', 0)
    coverage_part(inputs, out / 'coverage-no-fuel', 1, force_audit_fuel(out))


def missing_shifts(prior, cli, out):
    vm = out / 'vm-without-shifts'
    shifts_input(prior / 'interval/vm', vm)
    run(out / 'interval-without-shifts.log', [sys.executable, '-B', CHECK / 'formal_plan.py', '_interval', '--',
        '--output', out / 'interval-without-shifts', '--source-dir', prior / 'interval/identity',
        '--rust-dir', prior / 'interval/identity', '--rust-dir', prior / 'interval/manifest/manifest-interval',
        '--rust-dir', prior / 'interval/range/interval', '--vm-dir', vm, '--cli', cli], 1,
        contains='shifts/original/interval-material.json')
    print('_interval: 終了 1、shifts/original/interval-material.json がない', flush=True)


def interval_boundaries(out):
    run(out / 'interval-guard.log', ['lake', 'env', 'lean', '-M', '12288',
        'Benitoite/Interval/ExchangeExamples.lean'], cwd=ROOT / 'formal')
    run(out / 'range-version.log', [sys.executable, '-B', '-m', 'unittest',
        'test_range_exchange.IntervalSurfaceVersionTests.test_surface_version_boundaries'],
        cwd=TESTS, contains='Ran 1 test')
    print('定数の範囲宣言の #guard と rvar の実入口の診断照合が成功', flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reproduction', type=Path, required=True, help='版 3 の元の再現の出力先 O')
    parser.add_argument('--surface-part', type=Path, required=True, help='K10.05 の表層の実 part.json')
    parser.add_argument('--cli', type=Path, required=True, help='版 3 の再現で使った比較用 CLI')
    args = parser.parse_args()
    require(Path.cwd() == ROOT, '作業木の根で実行する')
    prior, surface, cli = (path.resolve() for path in (args.reproduction, args.surface_part, args.cli))
    target = ROOT / 'target'
    target.mkdir(exist_ok=True)
    out = Path(mkdtemp(prefix='k1007-review.', dir=target))
    print(out.relative_to(ROOT), flush=True)

    checks = (
        (profile_control, (prior / 'interval-comparison/profile-manifest.json', out / 'profile')),
        (alias_control, (prior / 'alias', out)),
        (fixed_parts, (prior, surface, out)),
        (coverage_control, (out,)),
        (missing_shifts, (prior, cli, out)),
        (interval_boundaries, (out,)),
    )
    failures = 0
    for check, arguments in checks:
        try:
            check(*arguments)
        except (AssertionError, KeyError, OSError, TypeError, ValueError, subprocess.SubprocessError) as exc:
            print(f'{check.__name__}: {exc}', file=sys.stderr)
            failures += 1
    return int(failures != 0)


if __name__ == '__main__':
    try:
        raise SystemExit(main())
    except (OSError, ValueError) as exc:
        print(exc, file=sys.stderr)
        raise SystemExit(1)
