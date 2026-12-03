#!/usr/bin/env python3
"""固定済み行を保ち、報告型と通常値の正負対照だけを保存済みバイトから検査する。"""
import copy
import hashlib
import importlib.util
import json
from pathlib import Path
import os

HERE = Path(__file__).resolve().parent
SOURCE = Path(os.environ['CLI_OBSERVATIONS'])


def module(path, name):
    spec = importlib.util.spec_from_file_location(name, path)
    loaded = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(loaded)
    return loaded


def main():
    repaired = module(HERE / 'original_compare.py', 'repaired')
    original = module(HERE.parent / 'repin/original_compare.py', 'original')
    frozen = json.loads((SOURCE / 'expected.json').read_text())
    rows = {r['id']: r for r in frozen['rows']}
    observations = {o['id']: o for o in map(json.loads, (SOURCE / 'capture/observations.jsonl').read_text().splitlines())}
    base = SOURCE / 'capture'
    version = json.loads(repaired.stream_bytes(observations['O120/version'], 'stdout', base))
    producer = {k: version[k] for k in ('name', 'version', 'build')}
    results = []

    def check(name, identifier, stdout=None, stderr=None, should_fail=False, required_check=None, forbidden_prefix=None):
        row = rows[identifier]
        obs = copy.deepcopy(observations[identifier])
        if stdout is not None:
            obs.pop('stdout_file', None)
            obs['stdout'] = stdout
        if stderr is not None:
            obs.pop('stderr_file', None)
            obs['stderr'] = stderr
        result = repaired.check_row(row, obs, base, frozen['candidate'], producer)
        failures = [f['check'] for f in result['failures']]
        assert bool(failures) == should_fail, (name, failures)
        if required_check:
            assert required_check in failures, (name, failures)
        if forbidden_prefix:
            assert not any(s.startswith(forbidden_prefix) for s in result['checked']), (name, result['checked'])
        try:
            before = original.check_row(row, obs, base, frozen['candidate'], producer)
            old = dict(failures=[f['check'] for f in before['failures']])
        except Exception as error:
            old = dict(exception=type(error).__name__, message=str(error))
        results.append(dict(name=name, fixed_row=identifier, row_sha256=row['row_sha256'],
                            modified_observation_streams=[k for k, v in [('stdout', stdout), ('stderr', stderr)] if v is not None],
                            expected_failure=should_fail, failures=failures, original=old))

    check('通常runの正しい整数42', 'O091/refinement-ok', forbidden_prefix='入口 proofSteps')
    check('正規check報告', 'O070/data-contravariant-inference')
    check('正規test報告', 'O145/test-default')
    check('正規doc test報告', 'O107/project-doc')
    check('正規run preflight', 'O135/codec-valid')
    for scalar in ['1', '[]']:
        check('preflightのスカラーは報告にしない ' + scalar, 'O135/codec-valid', stderr=scalar + '\n',
              should_fail=True, required_check='実行前報告の有無')
    for command, identifier in [('check', 'O070/data-contravariant-inference'), ('test', 'O145/test-default')]:
        for scalar in ['42', '0', 'false', 'null', '"text"', '[]']:
            check(command + '報告型の負例 ' + scalar, identifier, scalar + '\n',
                  should_fail=True, required_check='報告は JSON object')
    for value in ['[1,2]\n', '{"producer":{},"diagnostics":[{"code":"E0000","severity":"error"}],"targets":[1]}\n']:
        check('通常runのJSON値は報告にしない ' + value.strip(), 'O091/refinement-ok', value,
              should_fail=True, required_check='stdout 全バイト', forbidden_prefix='producer')
    test_report = json.loads(repaired.stream_bytes(observations['O145/test-default'], 'stdout', base))
    test_report['targets'] = [1]
    check('test targetsのスカラーは拒否', 'O145/test-default', json.dumps(test_report) + '\n',
          should_fail=True, required_check='test 報告の targets は object の配列')
    doc_report = json.loads(repaired.stream_bytes(observations['O107/project-doc'], 'stdout', base))
    doc_report['targets'] = [1]
    check('doc targetsのスカラーは拒否', 'O107/project-doc', json.dumps(doc_report) + '\n',
          should_fail=True, required_check='doc Target に上限欄がない')
    report = json.loads(repaired.stream_bytes(observations['O070/data-contravariant-inference'], 'stdout', base))
    report['proofSteps']['limit']['value'] += 1
    check('check上限の改変を引き続き拒否', 'O070/data-contravariant-inference', json.dumps(report) + '\n',
          should_fail=True, required_check='入口 proofSteps.limit の入力設定と引数からの独立比較')
    report = json.loads(repaired.stream_bytes(observations['O070/data-contravariant-inference'], 'stdout', base))
    report['kind'] = 'testCheckReport'
    check('報告kindの改変を引き続き拒否', 'O070/data-contravariant-inference', json.dumps(report) + '\n',
          should_fail=True, required_check='報告の種別')
    output = dict(status='passed', cases=results, candidate_executed=False, expectation_modified=False,
                  expected_sha256=hashlib.sha256((SOURCE / 'expected.json').read_bytes()).hexdigest(),
                  original_sha256=hashlib.sha256((HERE.parent / 'repin/original_compare.py').read_bytes()).hexdigest(),
                  repaired_sha256=hashlib.sha256((HERE / 'original_compare.py').read_bytes()).hexdigest())
    (HERE / 'selftest-result.json').write_text(json.dumps(output, ensure_ascii=False, indent=2) + '\n')
    print(json.dumps(dict(status='passed', cases=len(results), candidate_executed=False)))


if __name__ == '__main__':
    main()
