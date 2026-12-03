#!/usr/bin/env python3
"""残る範囲の上限・型・一覧・固定予算を保存された実観測から読む。"""
import argparse
import json
from pathlib import Path
import re

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--evidence', type=Path, required=True)
parser.add_argument('--out', type=Path, required=True)
args = parser.parse_args()
cap = args.evidence / 'capture'
frozen = json.loads((args.evidence / 'expected.json').read_text())
rows = {r['id']: r for r in frozen['rows']}
obs = {o['id']: o for o in map(json.loads, (cap / 'observations.jsonl').read_text().splitlines())}
checks = []


def check(id, condition, ok, actual=None, expected=None):
    checks.append({'id': id, 'condition': condition, 'ok': bool(ok), 'actual': actual, 'expected': expected})


def objects(o):
    values = []
    for stream in ['stdout', 'stderr']:
        for line in o[stream].splitlines():
            try:
                v = json.loads(line)
            except ValueError:
                continue
            if isinstance(v, dict):
                values.append(v)
    return values


def report(id):
    return next(v for v in objects(obs[id]) if v.get('kind') in ['checkReport', 'testCheckReport', 'runPreflight'])


def proof(id):
    q = report(id)
    return q.get('proofSteps') or q['targets'][0]['proofSteps']


def limit(value, source):
    return {'value': value, 'source': source}


def functions(p):
    return {f['symbol']: f for f in p['functions']}


# 型検査前の引数拒否は、checkErrorや本体の型検査に読み替えない。
for command in ['check', 'test']:
    for value in ['0', 'no', '18446744073709551616']:
        id = 'O145/' + command + '-' + value
        q = report(id)
        check(id, 'usageError/非実行/型と上限未確定', q['status'] == 'usageError' and q['complete'] is False and q['executed'] is False and q.get('limits') is None and q.get('proofSteps') is None)

for annotated in [False, True]:
    for case, value, source in [('default', 100000, 'default'), ('entryPackage', 17000, 'entryPackage'), ('commandLine', 50000, 'commandLine')]:
        id = 'O146/' + ('annotated' if annotated else 'plain') + '-' + case
        p = proof(id)
        check(id, '入口の優先順', p['limit'] == limit(value, source), p['limit'], limit(value, source))
        fs = functions(p)
        check(id, 'shiftだけ関数属性を報告/無属性は空', (set(fs) == {'shift'} and fs['shift']['limit'] == limit(200000, 'function')) if annotated else fs == {})
        if annotated:
            source_text = rows[id]['source_files']['main.bnt']['text'].encode()
            location = fs['shift']['location']
            check(id, '関数属性の位置は宣言のshift', source_text[location['start']['offset']:location['end']['offset']] == b'shift')

for id, entry_value, other_value, other_source in [('O147/entry-and-dependencies', 17000, 100000, 'default'), ('O151/with-cli', 50000, 50000, 'commandLine'), ('O151/without-cli', 40000, 100000, 'default')]:
    p = proof(id)
    entry_source = 'commandLine' if id.endswith('/with-cli') else 'entryPackage'
    check(id, '入口のproofSteps.limit', p['limit'] == limit(entry_value, entry_source), p['limit'], limit(entry_value, entry_source))
    packages = {package['alias']: package for package in p['packages']}
    check(id, 'Dep/Otherの二対象だけ', set(packages) == {'Dep', 'Other'})
    check(id, '依存設定とCLI/defaultを別々に選ぶ', packages['Dep']['limit'] == limit(60000, 'dependencyPackage') and packages['Other']['limit'] == limit(other_value, other_source))
    if id.startswith('O147/'):
        check(id, 'fixedは関数属性9000', functions(p)['fixed']['limit'] == limit(9000, 'function'))

for case, marked, unmarked, source in [('function', 70000, 50000, 'commandLine'), ('cli', 50000, 50000, 'commandLine'), ('entry', 40000, 40000, 'entryPackage'), ('default', 100000, 100000, 'default')]:
    id = 'O150/' + case
    p = proof(id)
    details = {d['symbol']: d for d in p['work']['conditionDetails']}
    check(id, 'shift/unmarkedを別々に観測', set(details) == {'shift', 'unmarked'})
    for name, value, origin in [('shift', marked, 'function' if case == 'function' else source), ('unmarked', unmarked, source)]:
        attempts = details[name]['attempts']
        check(id, name + 'の実効上限/出どころ', bool(attempts) and all(a['limit'] == limit(value, origin) for a in attempts), [a['limit'] for a in attempts], limit(value, origin))

expected_conditions = {
    'plain': (1, 0, 0, 0, 0), 'annotated': (1, 0, 0, 0, 0),
    'steps': (0, 0, 0, 2, 0), 'representation': (0, 0, 0, 0, 2),
    'refinement-e0474-known-facts-limit': (2, 1, 0, 0, 0),
    'refinement-e0474-unproved-goal': (0, 0, 1, 0, 0)}
for case, expected in expected_conditions.items():
    id = 'O152/' + case
    p = proof(id)
    names = ['proved', 'refuted', 'unproved', 'stepsExceeded', 'representation']
    check(id, '葉の各結果と合計', tuple(p['conditions'][name] for name in names) == expected and p['conditions']['total'] == sum(expected), p['conditions'], dict(zip(names, expected)))
    check(id, 'counting/既定入口/依存なし', p['counting'] == 'proof-steps-v1' and p['limit'] == limit(100000, 'default') and p['packages'] == [])
    work = p['work']
    check(id, '原本の計数の不等式', work['queries'] >= p['conditions']['total'] and work['maxPerCondition'] >= p['maxUsed'] and p['maxUsed'] <= p['totalUsed'] <= work['totalUsed'])
    check(id, '通常時はconditionDetails欄なし', 'conditionDetails' not in work)
    if case in ['plain', 'annotated']:
        check(id, 'proved時に正の使用数で既定上限内', 0 < p['maxUsed'] <= 100000)
    elif case == 'steps':
        check(id, 'stepsはmaxUsed100000/limited1000', p['maxUsed'] == 100000 and functions(p)['limited']['limit'] == limit(1000, 'function'))
    elif case == 'representation':
        check(id, 'representationは上限未満/limited50000', 0 < p['maxUsed'] < 100000 and functions(p)['limited']['limit'] == limit(50000, 'function'))
plain, annotated = proof('O152/plain'), proof('O152/annotated')
check('O152/annotated', '属性の有無でconditions/maxUsed/measures一致', all(plain[k] == annotated[k] for k in ['conditions', 'maxUsed', 'measures']))

for kind, key, other in [('e0481-coefficient-representation', 'representation', 'stepsExceeded'), ('e0475-steps-exhausted', 'stepsExceeded', 'representation')]:
    for details in [False, True]:
        id = 'O161/refinement-' + kind + ('-details' if details else '')
        p = proof(id)
        check(id, '表現外と探索上限を別分類', p['conditions'][key] == 2 and p['conditions'][other] == 0)
        if details:
            data = p['work']['conditionDetails']
            check(id, 'limited/inheritedの指定outcome', all(any(row['symbol'] == symbol and any(a['outcome'] == key for a in row['attempts']) for row in data) for symbol in ['limited', 'inherited']))
            check(id, '詳細の環境指定', obs[id]['environment'].get('BENITOITE_DEV_PROOF_ATTEMPTS') == '1')
        else:
            check(id, '通常は詳細欄自体なし', 'conditionDetails' not in p['work'])

for value in ['1', '400000']:
    id = 'O158/scope-' + value
    ds = report(id)['diagnostics']
    scope_data = ds[0]['data']['scope']
    check(id, '固定の範囲解析予算はproof-stepsで変わらない', scope_data['reason'] == 'budgetExceeded' and scope_data['known'] == [{'kind': 'all'}] and bool(scope_data['budget']))
    for size, exceeded in [('1', 0), ('200', 1)]:
        id = 'O158/interval-' + size + '-' + value
        data = report(id)['intervalAnalysis']
        check(id, '区間解析の固定予算', data['bodyBudgetExceeded'] == exceeded and (not exceeded or data['coverage'] == 'some'))
id = 'O158/noise'
check(id, '無関係な入力でもproved1/正の使用数', proof(id)['conditions']['proved'] == 1 and 0 < proof(id)['maxUsed'] <= 100000)

# 同一バイトの対照は、proof-steps以外を動かさず同じ診断・採否である。
for case in ['scope', 'scope-literal', 'constant', 'constant-fits', 'coverage', 'uncovered', 'nodes', 'nodes-fit', 'depth', 'depth-fit']:
    left, right = obs['O158/' + case + '-1'], obs['O158/' + case + '-400000']
    lq, rq = report(left['id']), report(right['id'])
    check(left['id'], '対照点400000と採否/全診断が同じ', left['exit_code'] == right['exit_code'] and lq['diagnostics'] == rq['diagnostics'])

for id in ['O162/file-ignores-config', 'O162/directory-with-dependency']:
    q = report(id)
    paths = [source['displayPath'] for source in q['sources']]
    check(id, 'Localを実際に読んだ', any(path.endswith('/Local.bnt') for path in paths))
    if id.endswith('file-ignores-config'):
        check(id, '隣接packageは未読', not any(path.endswith('/package.bnt') and '/deps/' not in path for path in paths))
    else:
        check(id, '依存Dep.Helperを実際に読んだ', any(path.endswith('/Helper.bnt') for path in paths))
for id in ['O164/ancestor-future', 'O164/ancestor-invalid']:
    q = report(id)
    check(id, '祖先の設定はsourcesへ含めない', not any(source['displayPath'] in ['package.bnt', '../package.bnt', './package.bnt'] for source in q['sources']))

for id in ['O145/asserts', 'O142/asserts']:
    text = obs[id]['stdout']
    check(id, '通常testの成功1件/追加失敗なし', text.count(' ... ok\n') == 1 and '1 passed; 0 failed' in text and obs[id]['stderr'] == '')
for id in ['DET-L23/annotate_for_unresolved_target', 'DET-L23/annotate_for_die']:
    ds = report(id)['diagnostics']
    check(id, '未確定の型へ注釈の案内', ds[0]['code'] == 'E0407' and any('add a type annotation' in h['message'] for h in ds[0]['helps']))
id = 'DET-L24/unreachable-name'
check(id, '名前検査を省かず網羅性診断を加えない', [d['code'] for d in report(id)['diagnostics']] == ['E0301'])

# 型引数選択の内部状態は報告に含まれない。受理をその直接観測にしない。
internal_limits = [{'id': 'O070/data-contravariant-inference',
                    'observed': '受理・エラーなし、固定した反変Sinkと注釈の入力',
                    'not_directly_observed': 'mkSink呼出しの内部Tの選択そのもの',
                    'basis': '02-05の行き先に従う型引数の規則と入力の注釈に対応付ける。CLIへ推論型の追加表示は要求しない'}]
summary = {'checks': len(checks), 'passed': sum(c['ok'] for c in checks), 'failed': [c for c in checks if not c['ok']],
           'internal_observation_limits': internal_limits, 'product_executed': False}
(args.out / 'remaining-checks.json').write_text(json.dumps(checks, ensure_ascii=False, indent=2) + '\n')
(args.out / 'remaining-summary.json').write_text(json.dumps(summary, ensure_ascii=False, indent=2) + '\n')
print(json.dumps(summary, ensure_ascii=False, indent=2))
