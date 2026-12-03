#!/usr/bin/env python3
"""台帳の構成と判定の正負対照。候補CLIや比較器を実行しない。"""
import argparse
import ast
import collections
import copy
import importlib.util
import json
from pathlib import Path
import re

C = '5beeec48237a76ea28af6f566c295c8745fdfbb5'
DIFFERENCES = {'O097/detail', 'O101/unobserved-settings', 'DET-L14/refinement-syntax-s8-range-parameter-accepted'}
KINDS = {'execute': 568, 'alias': 234, 'evidence': 7, 'section_reference': 7, 'out_of_scope': 4, 'additional_assertion': 1}


def validate(rows, summary, sections, references, non_cli, conditions):
    assert summary['candidate'] == C and summary['accepted'] is False and summary['readback_complete'] is True
    assert len(rows) == len({row['id'] for row in rows}) == 821
    assert dict(collections.Counter(row['kind'] for row in rows)) == KINDS
    assert all(re.fullmatch('[0-9a-f]{64}', row['row_sha256']) for row in rows)
    assert {row['id'] for row in rows if row.get('literal_disposition') == 'fixed_expectation_mismatch'} == DIFFERENCES
    assert set(summary['fixed_expectation_mismatch_rows']) == DIFFERENCES
    assert len(sections) == len({s['section'] for s in sections}) == 137
    all_ids = [id for section in sections for id in section['row_ids']]
    assert len(all_ids) == len(set(all_ids)) == 821 and set(all_ids) == {row['id'] for row in rows}
    assert all(section['acceptance'] is False for section in sections)
    row_map = {row['id']: row for row in rows}
    assert len(references) == 234
    for reference in references:
        assert row_map[reference['id']]['kind'] == 'alias'
        assert reference['chain'][0] == reference['id'] and reference['chain'][-1] == reference['canonical']
        assert len(reference['chain']) == len(set(reference['chain']))
        assert all(id in row_map for id in reference['chain'])
        assert row_map[reference['canonical']]['kind'] in ['execute', 'additional_assertion']
    expected_aliases = {'O107/O101/unobserved-settings', 'O111/O101/unobserved-settings', 'DET-R22/O097/detail'}
    assert {r['id'] for r in references if r['canonical'] in DIFFERENCES} == expected_aliases
    assert len(non_cli) == 19 and {row['id'] for row in non_cli} == {r['id'] for r in rows if r['kind'] not in ['execute', 'alias']}
    assert all(condition['ok'] for condition in conditions)
    assert len(conditions) == summary['additional_conditions'] == 7180


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--data', type=Path, required=True)
    parser.add_argument('--out', type=Path, required=True, help='自己検査結果の新規JSON')
    args = parser.parse_args()
    assert not args.out.exists()
    load = lambda name: json.loads((args.data / name).read_text())
    values = [load(name) for name in ['rows.json', 'summary.json', 'sections.json', 'references.json', 'non-cli.json']]
    conditions = load('extra-checks.json') + load('remaining-checks.json')
    validate(*values, conditions)
    negative_results = []
    def negative(label, mutate):
        data = copy.deepcopy(values)
        checks = copy.deepcopy(conditions)
        mutate(data, checks)
        try:
            validate(*data, checks)
        except (AssertionError, KeyError):
            negative_results.append({'label': label, 'rejected': True})
        else:
            raise AssertionError('誤った台帳を受け入れた: ' + label)
    negative('表行の欠落', lambda d, c: d[0].pop())
    negative('表行IDの重複', lambda d, c: d[0][1].update(id=d[0][0]['id']))
    negative('候補の変更', lambda d, c: d[1].update(candidate='0' * 40))
    negative('未処置なのにaccepted=true', lambda d, c: d[1].update(accepted=True))
    negative('既知の実差を成功へ変更', lambda d, c: next(r for r in d[0] if r['id'] == 'O097/detail').update(literal_disposition='reviewed_match'))
    negative('参照先を存在しない行へ変更', lambda d, c: d[3][0].update(canonical='missing/row'))
    negative('参照の循環', lambda d, c: d[3][0]['chain'].append(d[3][0]['chain'][0]))
    negative('非CLI行の欠落', lambda d, c: d[4].pop())
    negative('追加条件の不一致を成功に数える', lambda d, c: c[0].update(ok=False))
    negative('行指紋の形式破損', lambda d, c: d[0][0].update(row_sha256='broken'))

    spec = importlib.util.spec_from_file_location('reader_finalize', Path(__file__).with_name('finalize.py'))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    literal = module.literal_disposition
    positive = []
    for id, row, observation, frozen, expected in [
        ('clean', {'id': 'O124/01', 'differences': []}, {}, {}, 'reviewed_match'),
        ('real-difference', {'id': 'O097/detail', 'differences': [{'assertion': {'op': 'exit'}}]}, {}, {}, 'fixed_expectation_mismatch'),
        ('derived-negative', {'id': 'O124/s8-negative-outside', 'differences': [{'assertion': {'op': 'exit'}}]}, {'exit_code': 2}, {'expectation': '拒否。同じ幅の受理例と比較。'}, 'derived_exit_error'),
        ('derived-negation', {'id': 'DET-L24/unreachable-name', 'differences': []}, {'stdout': '{"diagnostics":[{"code":"E0301"}]}'}, {'expectation': 'E0601/E0602 は加えない'}, 'derived_negation_error'),
        ('nested-quotes', {'id': 'O164/run--root', 'differences': []}, {'argv': ['run', '--root=.'], 'exit_code': 2, 'stdout': '', 'stderr': 'error: unknown option `--root=.`\nrun `benitoite --help` for usage\n'}, {}, 'derived_quote_error')]:
        assert literal(row, observation, frozen)[0] == expected
        positive.append(id)
    for label, row, observation, frozen in [
        ('拒否対照が終了0', {'id': 'O124/s8-negative-outside', 'differences': [{'assertion': {'op': 'exit'}}]}, {'exit_code': 0}, {'expectation': '拒否。同じ幅の受理例と比較。'}),
        ('禁止した網羅性診断を追加', {'id': 'DET-L24/unreachable-name', 'differences': []}, {'stdout': '{"diagnostics":[{"code":"E0301"},{"code":"E0601"}]}'}, {'expectation': 'E0601/E0602 は加えない'}),
        ('unknown-optionの本文を変更', {'id': 'O164/run--root', 'differences': []}, {'argv': ['run', '--root=.'], 'exit_code': 2, 'stdout': '', 'stderr': 'other\n'}, {})]:
        try:
            literal(row, observation, frozen)
        except AssertionError:
            negative_results.append({'label': label, 'rejected': True})
        else:
            raise AssertionError(label)
    for path in Path(__file__).parent.glob('*.py'):
        ast.parse(path.read_text(), feature_version=(3, 9))
    result = {'schemaVersion': 1, 'full_ledger_validation': True, 'positive_controls': positive,
              'negative_controls': negative_results, 'negative_rejections': len(negative_results),
              'python_3_9_syntax': True, 'product_or_comparator_executed': False}
    args.out.write_text(json.dumps(result, ensure_ascii=False, indent=2) + '\n')
    print(json.dumps({'full_ledger_validation': True, 'positive_controls': len(positive), 'negative_rejections': len(negative_results)}, ensure_ascii=False))


if __name__ == '__main__':
    main()
