#!/usr/bin/env python3
"""全137節の読解を統合し、機微なパスと重複した生報告を含まない台帳を作る。"""
import argparse
import collections
import hashlib
import json
from pathlib import Path
import posixpath
import re
import subprocess

C = '5beeec48237a76ea28af6f566c295c8745fdfbb5'
D = 'docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types'
sha = lambda b: hashlib.sha256(b).hexdigest()
load = lambda p: json.loads(p.read_text())


def literal_disposition(row, observation, frozen):
    """固定した本文を読み直す。frozen assertions自体は変更しない。"""
    id = row['id']
    negatives = {'O124/' + width + '-negative-outside' for width in ['s8', 's16', 's32', 's64']}
    if id in negatives or id == 'DET-L13/different-arity':
        assert '拒否' in frozen['expectation']
        assert observation['exit_code'] == 2
        assert all(item['assertion']['op'] == 'exit' for item in row['differences'])
        return 'derived_exit_error', '本文の拒否を照合。説明中の受理例を拾った機械的な終了0は採用しない'
    if id.startswith('O164/') and ('--root' in id or '--project-root' in id):
        option = next(arg for arg in observation['argv'] if arg.startswith('--root=') or arg.startswith('--project-root='))
        expected = 'error: unknown option `' + option + '`\nrun `benitoite --help` for usage\n'
        assert observation['exit_code'] == 2 and observation['stdout'] == '' and observation['stderr'] == expected
        return 'derived_quote_error', '入れ子のbacktickで切れた機械期待と、本文のstderr全バイトを区別'
    if id == 'DET-L24/unreachable-name':
        report = json.loads(observation['stdout'])
        assert [d['code'] for d in report['diagnostics']] == ['E0301']
        assert 'E0601/E0602 は加えない' in frozen['expectation']
        return 'derived_negation_error', 'E0601/E0602の不存在が本文の期待。存在要求への変換は採用しない'
    if row['differences']:
        return 'fixed_expectation_mismatch', '固定票本文への差。期待も実出力も変更せず、処置待ち'
    return 'reviewed_match', '確認した固定期待と追加条件に一致。候補全体の受け入れとは別'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--evidence', type=Path, required=True)
    parser.add_argument('--support', type=Path, required=True, help='capture-readback/とcompare-repair/がある読解支援ディレクトリ')
    parser.add_argument('--repo', type=Path, required=True)
    parser.add_argument('--reread', type=Path, help='正式な保存済み再照合と追加診断の回収ディレクトリ')
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    cap = args.evidence / 'capture'
    expected = load(args.evidence / 'expected.json')
    frozen_rows = {r['id']: r for r in expected['rows']}
    kinds = {r['id']: r['kind'] for r in load(cap / 'rows.json')}
    observations = {o['id']: o for o in map(json.loads, (cap / 'observations.jsonl').read_text().splitlines())}
    manifest = load(cap / 'manifest.json')
    reviewed = load(args.out / 'rows.json')
    conditions = load(args.out / 'extra-checks.json')
    remaining = load(args.out / 'remaining-checks.json')
    assert len(reviewed) == 821 and len(observations) == 568
    assert all(c['ok'] for c in conditions + remaining)
    assert expected['candidate'] == C
    replacements = [(manifest['repository'], '<repo>'), (str(Path(manifest['binary']).parent.parent), '<capture>')]
    for path in [manifest['repository'], str(args.repo)]:
        parts = Path(path).parts
        if len(parts) >= 3 and parts[1] in ['home', 'Users']:
            replacements.append((str(Path(*parts[:3])), '<home>'))
    def clean(value):
        if isinstance(value, dict):
            return {key: clean(item) for key, item in value.items()}
        if isinstance(value, list):
            return [clean(item) for item in value]
        if isinstance(value, str):
            for original, replacement in sorted(replacements, key=lambda pair: -len(pair[0])):
                value = value.replace(original, replacement)
        return value
    def write(name, value):
        (args.out / name).write_text(json.dumps(clean(value), ensure_ascii=False, indent=2) + '\n')
    original_dependencies = []
    def fingerprint(path, label):
        data = path.read_bytes()
        original_dependencies.append({'role': label, 'bytes': len(data), 'sha256': sha(data)})
        return data
    for path, label in [(args.evidence / 'expected.json', 'frozen_expected'),
                        (cap / 'manifest.json', 'capture_manifest'),
                        (cap / 'rows.json', 'captured_input_rows'),
                        (cap / 'observations.jsonl', 'all_observations'),
                        (args.support / 'capture-readback/summary.json', 'independent_capture_summary'),
                        (args.support / 'capture-readback/confirmed-differences.json', 'independent_capture_differences'),
                        (args.support / 'capture-readback/compare-review.json', 'independent_comparator_review'),
                        (args.support / 'compare-repair/origin.json', 'comparator_repair_origin'),
                        (args.support / 'compare-repair/triage.json', 'comparator_failure_triage'),
                        (args.support / 'compare-repair/selftest-result.json', 'comparator_selftest')]:
        fingerprint(path, label)
    comparison_origin = load(args.support / 'compare-repair/origin.json')
    assert comparison_origin['expected_sha256'] == sha((args.evidence / 'expected.json').read_bytes())
    assert comparison_origin['observations_sha256'] == sha((cap / 'observations.jsonl').read_bytes())
    for filename, key in [('original_compare.py', 'repaired_sha256'), ('original_compare.patch', 'patch_sha256')]:
        assert sha((args.support / 'compare-repair' / filename).read_bytes()) == comparison_origin[key]
    followup = None
    if args.reread:
        reread = load(args.reread / 'report.json')
        assert reread['expected_sha256'] == comparison_origin['expected_sha256']
        assert reread['observations_sha256'] == comparison_origin['observations_sha256']
        assert reread['candidate'] == C and reread['accepted'] is False
        assert len(reread['rows']) == 821 and reread['counts']['failed'] == 26
        followup = {'candidate': C, 'counts': reread['counts'], 'accepted': False,
                    'same_expected_and_observations': True, 'role': '保存済み原本の正式再照合。候補CLIを再実行した件数ではない'}
        for filename in ['report.json', 'report.validation.json', 'status', 'before-and-after.sha256']:
            fingerprint(args.reread / filename, 'formal_reread_' + filename)
        if (args.reread / 'results.json').exists():
            probes = load(args.reread / 'results.json')
            fingerprint(args.reread / 'results.json', 'additional_diagnosis_results')
            assert probes['binary_sha256'] == manifest['binary_sha256']
            followup['additional_diagnosis'] = {
                'role': '元の568件と別の追加診断。固定票の期待に採用しない',
                'source_inputs': probes['inputs'],
                'at_detail_conditions': {name: {'fixture_sha256': probes['probes'][name]['fixture_sha256'],
                                                'exit': probes['probes'][name]['exit'],
                                                'stdout_sha256': probes['probes'][name]['stdout_sha256'],
                                                'value': probes['probes'][name]['value']}
                                         for name in ['original-pattern', 'original-target', 'failure', 'pattern-base', 'resolved-patterns', 'resolved-target']},
                'interpretation': 'failureとpattern-baseの等号の条件だけが偽。ヒープ/即値の由来の調査は別記。元の期待は未変更'}

    extra_by_id = collections.defaultdict(list)
    for condition in conditions + remaining:
        extra_by_id[condition['id']].append(condition['condition'])
    basic_by_id = {r['id']: r for r in reviewed}
    all_rows = []
    direct_differences = []
    for item in reviewed:
        id = item['id']
        item['kind'] = kinds[id]
        item['extra_conditions_checked'] = extra_by_id[id]
        item['fixed_text_read'] = True
        if item['kind'] == 'execute':
            status, reason = literal_disposition(item, observations[id], frozen_rows[id])
            item['literal_disposition'] = status
            item['literal_reason'] = reason
            if status == 'fixed_expectation_mismatch':
                direct_differences.append(id)
        all_rows.append(item)
    assert set(direct_differences) == {'O097/detail', 'O101/unobserved-settings', 'DET-L14/refinement-syntax-s8-range-parameter-accepted'}
    references = []
    for item in all_rows:
        if item['kind'] != 'alias':
            continue
        canonical = item['reference_chain'][-1]
        assert canonical in frozen_rows
        if canonical in direct_differences:
            disposition = '参照先の実差が未処置'
        elif kinds[canonical] == 'additional_assertion':
            disposition = '既存の報告への追加照合済み。新しい実行ではない'
        else:
            assert canonical in observations
            disposition = '読解した実行を明示参照。独立した実行件数へは加えない'
        item['reference_disposition'] = disposition
        references.append({'id': item['id'], 'line': item['line'], 'row_sha256': item['row_sha256'],
                           'chain': item['reference_chain'], 'canonical': canonical,
                           'observation': item.get('observation'), 'disposition': disposition})
    assert len(references) == 234
    non_cli = []
    owners = {
        'O084': '.09のTODO-250例外・主定理・交換', 'O086': '.09の通常/名前付き/独立交換と外部除外の実件数',
        'O089': '能動時間/待ちの実績台帳', 'O090': 'returnと共有範囲の所要表、実観測O091',
        'O102': '.04の用語/見出し19文書131箇所以上', 'O105': '.04と所要表の英語/訳/inspection/生成/互換の配分',
        'O111': 'Q09c/Q10(A)/Q21の採択記録', 'O112': '.02の棚卸し52/9/2/1',
        'O156': '07-01の静的な保証範囲', 'O157': '.09で候補から取り直した比較対象と外部除外件数',
        'DET-L28': 'O081とTODO-263。対象モジュールを外せる構成がなく未確認'}
    for item in all_rows:
        if item['kind'] in ['execute', 'alias']:
            continue
        id = item['id']
        if item['kind'] == 'additional_assertion':
            disposition = '既存の四つの実行前報告から追加条件を照合済み'
        elif item['kind'] == 'section_reference':
            disposition = '参照先の全行と節本文を引く。参照だけを成功件数にしない'
        elif id.startswith('DET-L28/'):
            disposition = '未確認。除外の構成がない。未実行を成功にしない'
        elif item['section'] == 'O156':
            disposition = '保証範囲の文書上の区分を確認。隔離/情報フローの実装の保証へ広げない'
        else:
            disposition = 'CLIの外の根拠へ帰属。CLIからは完了を判断しない'
        targets = sorted(set(re.findall(r'\[(O[0-9]+|DET-[LR][0-9]+)\]', item['expectation'])))
        value = {'id': id, 'line': item['line'], 'kind': item['kind'], 'row_sha256': item['row_sha256'],
                 'expectation': item['expectation'], 'owner': owners.get(item['section']),
                 'referenced_sections': targets, 'disposition': disposition}
        non_cli.append(value)
        item['non_execution_disposition'] = disposition
    assert len(non_cli) == 19

    section_index = []
    failed_sections = {id.split('/')[0] for id in direct_differences}
    for section in expected['sections']:
        owned = [r for r in all_rows if r['section'] == section['id']]
        aliases = [r for r in references if r['id'].split('/')[0] == section['id']]
        other = [r for r in non_cli if r['id'].split('/')[0] == section['id']]
        inherited = [r['id'] for r in aliases if r['canonical'] in direct_differences]
        section_refs = [r for r in other if r['kind'] == 'section_reference']
        inherited_sections = sorted({target for r in section_refs for target in r['referenced_sections'] if target in failed_sections})
        direct = [r['id'] for r in owned if r.get('literal_disposition') == 'fixed_expectation_mismatch']
        section_index.append({'section': section['id'], 'line': section['line'],
            'source_section_sha256': sha(section['text'].encode()), 'section_prose_read': True,
            'row_ids': [r['id'] for r in owned], 'kinds': dict(collections.Counter(r['kind'] for r in owned)),
            'direct_differences': direct, 'inherited_row_differences': inherited,
            'inherited_section_differences': inherited_sections,
            'non_execution_rows': [r['id'] for r in other],
            'disposition': '実差/引用先の差が未処置' if direct or inherited or inherited_sections else '読解済み。非CLIの帰属と候補全体の受け入れは別',
            'acceptance': False})
    assert len(section_index) == 137

    cache = {}
    def source(path):
        if path not in cache:
            cache[path] = subprocess.run(['git', '--no-optional-locks', '-C', str(args.repo), 'show', C + ':' + path], check=True, capture_output=True).stdout
        return cache[path]
    history = load(args.support / 'reading-plan/historical-references.json')
    for item in history:
        path = posixpath.normpath(D + '/v10/' + item['link'].split('#')[0])
        data = source(path)
        item.update(candidate_path=path, bytes=len(data), sha256=sha(data),
                    disposition='由来の説明。局所段の結果は候補Cの実観測ではない')
    ledger_paths = list(expected['input_hashes'])
    specs = [C + ':' + (D + '/v10/' + path if path.startswith('cli-inputs/') else path) for path in ledger_paths]
    batch = subprocess.run(['git', '--no-optional-locks', '-C', str(args.repo), 'cat-file', '--batch'],
                           input=('\n'.join(specs) + '\n').encode(), check=True, capture_output=True).stdout
    offset, ledger_verification = 0, []
    for path in ledger_paths:
        end = batch.index(b'\n', offset)
        header = batch[offset:end].split()
        assert len(header) == 3 and header[1] == b'blob', path
        length = int(header[2])
        data = batch[end + 1:end + 1 + length]
        offset = end + 2 + length
        digest = sha(data)
        ledger_verification.append({'path': path, 'bytes': length, 'expected_sha256': expected['input_hashes'][path],
                                    'candidate_sha256': digest, 'ok': digest == expected['input_hashes'][path]})
    assert offset == len(batch)
    assert len(ledger_verification) == 718 and all(row['ok'] for row in ledger_verification)
    annotations = []
    for row in all_rows:
        if row['kind'] != 'execute':
            continue
        declarations = []
        o = observations[row['id']]
        for name, metadata in o['before_files'].items():
            if metadata['kind'] != 'file' or not name.endswith('.bnt'):
                continue
            text = (cap / metadata['content_file']).read_text()
            lines = [{'line': index, 'text': text_line} for index, text_line in enumerate(text.splitlines(), 1)
                     if re.search(r'\b(function|type|data|record|bind)\b', text_line) and
                     (':' in text_line or '->' in text_line or 'range ' in text_line)]
            declarations.append({'file': name, 'sha256': metadata['sha256'], 'bytes': metadata['bytes'],
                                 'declarations_and_consuming_annotations': lines})
        annotations.append({'id': row['id'], 'sources': declarations,
                            'meaning': '配置原本に書いた注釈と型検査の採否。内部の推論型の表示ではない'})
    excerpts = []
    for id in direct_differences:
        o = observations[id]
        docs = []
        for stream in ['stdout', 'stderr']:
            for line in o[stream].splitlines():
                try:
                    q = json.loads(line)
                except ValueError:
                    continue
                if not isinstance(q, dict):
                    continue
                docs += q.get('diagnostics', [])
                for target in q.get('targets', []):
                    for example in target.get('docExamples', []):
                        docs += example.get('observedDiagnostics', [])
        payload = {'id': id, 'line': frozen_rows[id]['line'], 'expectation': frozen_rows[id]['expectation'],
                   'argv': o['argv'], 'exit_code': o['exit_code'],
                   'stdout': {'bytes': o['stdout_bytes'], 'sha256': o['stdout_sha256']},
                   'stderr': {'bytes': o['stderr_bytes'], 'sha256': o['stderr_sha256']},
                   'diagnostics': docs, 'input_fingerprints': o['input_files']}
        if id == 'O097/detail':
            payload['excerpt_after_preflight'] = '\n'.join(o['stderr'].splitlines()[1:]) + '\n'
            payload['cause_status'] = 'AtDetailの複数条件のどれが偽かは未観測'
        elif id == 'O101/unobserved-settings':
            payload['cause_status'] = '実装はblock.name.span。固定票のdependency鍵の位置の根拠は不足'
        else:
            payload['cause_status'] = '原本はfmt-checkの構文入力でimportがない。check用fixture/期待の不足が疑われる。未処置'
            mode_path = 'crates/benitoite/testdata/syntax/refinement-syntax-s8-range-parameter-accepted.mode'
            payload['original_fixture_mode'] = source(mode_path).decode().strip()
        excerpts.append(payload)
    triage = load(args.support / 'compare-repair/triage.json')
    derived = [{'id': row['id'], 'classification': row['classification'], 'reason': row['reason'],
                'fixed_text': frozen_rows[row['id']]['expectation'],
                'observed_exit': observations[row['id']]['exit_code'],
                'observation_sha256': {'stdout': observations[row['id']]['stdout_sha256'], 'stderr': observations[row['id']]['stderr_sha256']}}
               for row in triage['rows'] if row['classification'] == 'automatic_derivation_error']
    assert len(derived) == 23
    capture_summary = load(args.support / 'capture-readback/summary.json')
    write('rows.json', all_rows)
    write('references.json', references)
    write('non-cli.json', non_cli)
    write('sections.json', section_index)
    write('historical-references.json', history)
    write('differences.json', excerpts)
    write('derivation-errors.json', derived)
    write('ledger-verification.json', ledger_verification)
    write('annotations.json', annotations)
    write('extra-checks.json', conditions)
    write('remaining-checks.json', remaining)
    write('extra-summary.json', {'checks': len(conditions), 'passed': len(conditions), 'failed': [],
        'comparison_imported': False, 'candidate_executed': False,
        'uncompleted': ['三つの実差の原因/処置', '非CLIの別記録と独立レビュー/設計者の受け入れへの接続']})
    files = [D + '/v10/cli-expectations.md', D + '/README.md', D + '/decisions.md',
             'crates/benitoite/Cargo.toml', 'crates/benitoite/tests/cli_process/limit_reports.rs',
             'crates/benitoite/src/modules/load.rs', 'crates/benitoite/tests/test_command.rs',
             'docs/design/00-overview/00-01-goals.md', 'docs/design/07-quality/07-01-security-model.md',
             'docs/design/02-impl/02-05-typechecker.md', 'docs/design/06-tooling/06-01-cli.md']
    write('candidate-sources.json', [{'path': path, 'bytes': len(source(path)), 'sha256': sha(source(path))} for path in files])
    write('inputs.json', {'candidate': C, 'candidate_tree': manifest['candidate_tree'],
        'binary_sha256': manifest['binary_sha256'], 'fixed_document_sha256': expected['document_sha256'],
        'raw_input_fingerprints': original_dependencies,
        'source_capture_file_count': 4523, 'source_capture_bytes': 28216983,
        'policy': '大きい生報告とスナップショットは重複して同梱しない。原SHAと必要な診断抜粋を保つ。再読には原採取を別に渡す',
        'comparator_support': comparison_origin,
        'capture_summary': {key: value for key, value in capture_summary.items() if isinstance(value, (str, int, bool, type(None)))}})
    if followup:
        write('followup-summary.json', followup)
    statuses = collections.Counter(r.get('literal_disposition') for r in all_rows if r['kind'] == 'execute')
    write('summary.json', {'schemaVersion': 1, 'candidate': C, 'candidate_tree': manifest['candidate_tree'],
        'fixed_document_sha256': expected['document_sha256'], 'frozen_expected_sha256': sha((args.evidence / 'expected.json').read_bytes()),
        'observations_sha256': sha((cap / 'observations.jsonl').read_bytes()),
        'sections': 137, 'rows': 821, 'kinds': dict(collections.Counter(r['kind'] for r in all_rows)),
        'executed_rows': 568, 'reviewed_observation_match_rows': 565,
        'fixed_expectation_mismatch_rows': direct_differences,
        'derived_machine_expectation_error_rows': len(derived), 'literal_dispositions': dict(statuses),
        'basic_assertions': sum(len(r['checks']) for r in all_rows),
        'additional_conditions': len(conditions) + len(remaining),
        'alias_rows': 234, 'aliases_to_mismatches': [r['id'] for r in references if r['canonical'] in direct_differences],
        'non_execution_rows': 19, 'readback_complete': True, 'accepted': False,
        'limits': ['内部の型引数選択は直接観測しない', '二実体のバイナリ本体は回収外', '非CLIは別根拠へ帰属', '三差は未処置', '集約後の候補ではproducerの再照合を要する'],
        'comparison_imported_or_executed': False, 'product_executed': False,
        'expectations_or_observations_modified': False})
    print(json.dumps({'rows': 821, 'sections': 137, 'observed': 568,
                      'literal_difference_rows': direct_differences, 'additional_conditions': len(conditions) + len(remaining),
                      'aliases_to_mismatches': [r['id'] for r in references if r['canonical'] in direct_differences]}, ensure_ascii=False))


if __name__ == '__main__':
    main()
