#!/usr/bin/env python3
"""実機パスのゲートは代行せず、保存済み全568行の自動比較と再固定診断比較を読む。"""
import hashlib
import importlib.util
import json
from pathlib import Path
import os
import sys
import traceback

HERE = Path(__file__).resolve().parent
SOURCE = Path(os.environ['CLI_OBSERVATIONS'])


def main():
    spec = importlib.util.spec_from_file_location('repaired_compare', HERE / 'original_compare.py')
    base = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(base)
    sys.path.insert(0, str(HERE.parent / 'repin'))
    import validation
    frozen = json.loads((SOURCE / 'expected.json').read_text())
    capture = SOURCE / 'capture'
    observations = [json.loads(line) for line in (capture / 'observations.jsonl').read_text().splitlines()]
    by_id = {obs['id']: obs for obs in observations}
    assert len(by_id) == len(observations) == 568
    version = json.loads(base.stream_bytes(by_id['O120/version'], 'stdout', capture))
    producer = {key: version[key] for key in ('name', 'version', 'build')}
    results = []
    for row in frozen['rows']:
        if row['kind'] != 'execute':
            continue
        obs = by_id.get(row['id'])
        item = dict(id=row['id'], line=row['line'], expectation=row['expectation'], argv=row['argv'])
        if obs is None:
            item['error'] = 'missing'
        else:
            try:
                item.update(base.check_row(row, obs, capture, frozen['candidate'], producer))
                if 'repinned_diagnostic_case' in row:
                    name = '再固定した診断の全構造・配置パス限定正規化'
                    item['checked'].append(name)
                    try:
                        report = validation.decode_json_unique(base.stream_bytes(obs, 'stdout', capture))
                        validation.require(isinstance(report, dict) and report.get('kind') == 'checkReport', '再固定の診断がcheckReportにない')
                        item['repinned_diagnostics'] = validation.compare_diagnostic_structure(report.get('diagnostics'), obs.get('root', ''), row['repinned_diagnostic_case'])
                    except (ValueError, TypeError, KeyError) as error:
                        item['failures'].append(dict(check=name, actual=str(error)))
            except Exception as error:
                item['error'] = repr(error)
                item['traceback'] = traceback.format_exc()
        results.append(item)
    report = dict(scope='ローカルのcheck_rowと再固定三行の全構造比較。実機絶対パスの入力ゲートと全821行・137節の読解受入は代行しない。',
                  accepted=False, formal_remote_comparison_performed=False,
                  expected_sha256=hashlib.sha256((SOURCE / 'expected.json').read_bytes()).hexdigest(),
                  observations_sha256=hashlib.sha256((capture / 'observations.jsonl').read_bytes()).hexdigest(),
                  rows=results, failures=[r for r in results if r.get('failures') or r.get('error')])
    (HERE / 'local-auto.json').write_text(json.dumps(report, ensure_ascii=False, indent=2) + '\n')
    print(json.dumps(dict(rows=len(results), failure_candidates=len(report['failures']), exceptions=sum('error' in r for r in results),
                          repinned_diagnostic_rows=sum('repinned_diagnostics' in r for r in results), accepted=False)))


if __name__ == '__main__':
    main()
