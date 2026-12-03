"""D4e の独立した表層入力を、交換の実入口 surfaceCheck で検査する。

R30.33 の Rust の書き出しではない。D4d の保存した表を準備に再利用し、
節・操作・メソッドの表層の小さい契約だけを手で与える。core.body はこの
台本が脱糖の期待値を主張しないことを明示する unsupported である。
"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import subprocess
import time


HERE = Path(__file__).resolve().parent
REPO = next(p for p in HERE.parents if (p / 'Cargo.toml').exists())
SOURCE = HERE / 'd4d-inputs/range-variable'
BASE_CORPUS = json.loads((SOURCE / 'named-programs-corpus.json').read_text())
BASE_INPUT = BASE_CORPUS['inputs'][0]
BASE_SURFACE = BASE_INPUT['definitions'][0]['scope']['inScope']['surface']
UNIT = {'base': {'name': 'Unit'}}
STRING = {'base': {'name': 'String'}}
TOP = {'fixed': 'top'}
R0 = {'rvar': 0}
R1 = {'rvar': 1}


def tag(constructor, **fields):
    return {constructor: fields}


def path(ix):
    return tag('opaque', name='32:[]', ix=copy.deepcopy(ix))


def result(ix):
    return tag('data', name='data:206', args=[path(ix), tag('data', name='data:611', args=[])])


def atom(name, ix):
    return tag('name', value=name, ix=copy.deepcopy(ix))


def header(names, params, ret, ranges=(), eff=()):
    return dict(tparams=[], tparamKinds=[], neffs=0, effParams=[], names=names,
                params=params, ret=ret, eff=list(eff), rangeParams=list(ranges), proofSteps=None)


def definition(number, name, h, body, implementation=None, method=None):
    surface = dict(package='root', coverageView=BASE_SURFACE['coverageView'], header=h,
                   body=body, dictParams=[], implementation=implementation, method=method, supers=[])
    core = dict(header=copy.deepcopy(h), body=tag('unsupported', name='D4e independent surface input; no Rust expected core'),
                lambdaEffects=[], supers=[])
    return dict(name=f'{name} (fn:{number})', annotations={}, scope=dict(inScope=dict(surface=surface, core=core)))


def local(index):
    return tag('local', index=index)


def string(value):
    return tag('literal', value=tag('string', value=value))


def last(expr):
    return tag('last', expr=expr)


def bind(ty, expr, rest):
    return tag('bind', shadow=False, ty=ty, expr=expr, rest=rest)


def discard(expr, rest):
    return tag('discard', expr=expr, rest=rest)


def call(callee, names, args):
    return tag('call', callee=callee, labels=names, positions=list(range(len(args))), args=args)


def prim(name, ranges):
    return tag('primName', name=name, tys=[], effs=[], ranges=copy.deepcopy(ranges))


def clause(op, arity, body, nranges):
    return dict(op=tag('user', name=op), arity=arity, ntys=0, body=body, dictCount=0,
                failureType=None, nranges=nranges)


def operation(name='fetch', ranges=('path',), params=None):
    return dict(name=name, eff='Source', effectKind='ordinary', dictParams=[],
                header=header(['witness'] if params is None else [], [path(R0)] if params is None else params,
                              STRING, ranges))


def base_input():
    value = copy.deepcopy(BASE_INPUT)
    value['definitions'] = []
    value['ops'] = [operation()]
    value['effects'] = [dict(name='Source', ops=['fetch'])]
    return value


def clause_case(op_dicts=False):
    """clause-variable.bnt の同じ束縛・呼出し・照合・射影・resume。"""
    value = base_input()
    expected = definition(8001, 'expectChecked',
        header(['witness', 'checked'], [path(R0), result(R0)], UNIT, ['path']), last('unit'))
    checked = call(prim('Scope.checkPathInAt', [R0]), ['bases', 'pattern', 'path'],
                   [local(4), local(3), local(2)])
    constrain = call(tag('funName', name='fn:8001', tys=[], effs=[], ranges=[R0]),
                     ['witness', 'checked'], [local(2), local(0)])
    arms = [tag('mk', alts=[dict(pat=tag('con', name='Ok', args=['var']), slots=[0])], guard=None,
                body=last(call(prim('Scope.pathInValue', [R0]), ['path'], [local(0)]))),
            tag('mk', alts=[dict(pat=tag('con', name='con:206:1', args=['wild']), slots=[])], guard=None,
                body=last(string('error')))]
    rendered = tag('matchE', ret=STRING, scrutinee=local(0), arms=arms)
    body = bind(result(R0), checked, discard(constrain,
                bind(STRING, rendered, last(tag('resume', index=2, inner=local(0))))))
    if op_dicts:
        value['classes'].append(dict(name='Witness', argumentKind='value', supers=[], methods=[]))
        value['impls'].append(dict(name='unitWitness', tparams=[], dictParams=[], cls='Witness', target=UNIT))
        operation_header = value['ops'][0]['header']
        operation_header.update(tparams=[[False, False]], tparamKinds=['value'],
            names=['%dict1', 'witness'], params=[tag('dict', cls='Witness', arg=tag('tvar', index=0)), path(R0)])
        value['ops'][0]['dictParams'] = [['Witness', 0]]
        checked['call']['args'] = [local(5), local(4), local(3)]
        evidence = tag('impl', name='unitWitness', tys=[], args=[])
        head = tag('opDicts', name='fetch', tys=[UNIT], dicts=[evidence], names=['witness'],
                   params=[path(TOP)], eff=[atom('Source', TOP)], ranges=[TOP])
    else:
        head = tag('opName', name='fetch', tys=[], ranges=[TOP])
    handle = tag('handleE', body=last(call(head, ['witness'], [local(3)])),
                 clauses=[clause('fetch', 1, body, 1)])
    if op_dicts:
        handle['handleE']['clauses'][0].update(ntys=1, dictCount=1)
    sample = definition(8000, 'sample',
        header(['first', 'bases', 'pattern', 'path'], [path(TOP), 'pathBases', STRING, STRING], STRING), last(handle))
    value['definitions'] = [sample, expected]
    return value


def method_case():
    value = base_input()
    value['ops'] = []
    value['effects'] = []
    mh = header(['path'], [path(R0)], path(R0), ['path'])
    value['classes'].append(dict(name='Paths', argumentKind='value', supers=[], methods=[dict(name='id', header=mh)]))
    value['impls'].append(dict(name='pathsImpl', tparams=[], dictParams=[], cls='Paths', target=UNIT))
    implementation = definition(8010, 'id', copy.deepcopy(mh), last(local(0)), 'pathsImpl', 'id')
    head = tag('methName', dict=tag('local', index=1), name='id', tys=[], effs=[], dicts=[],
               names=['path'], params=[path(R0)], eff=[], ranges=[R0])
    caller = definition(8011, 'methodCaller',
        header(['dictionary', 'path'], [tag('dict', cls='Paths', arg=UNIT), path(R0)], path(R0), ['path']),
        last(call(head, ['path'], [local(0)])))
    value['definitions'] = [implementation, caller]
    return value


def frame_case():
    """外側Rの型・効果を非空節へ移す。移した効果原子は入力に直接は現れない。"""
    value = base_input()
    # 固定Topへの操作の具体化が使う原子の像。節下へのrvar1/2の像は入力には足さない。
    value['candidates'].append(atom('File.Read', TOP))
    head = tag('opName', name='fetch', tys=[], ranges=[TOP])
    handle = tag('handleE', body=discard(call(head, ['witness'], [local(0)]), last(local(1))),
                 clauses=[clause('fetch', 1, last(local(3)), 1)])
    value['definitions'] = [definition(8020, 'outerRange',
        header(['outer', 'first'], [path(R0), path(TOP)], path(R0), ['path'], [atom('File.Read', R0)]), last(handle))]
    return value


def nested_frame_case():
    value = frame_case()
    inner = tag('handleE',
        body=discard(call(tag('opName', name='fetch', tys=[], ranges=[R0]), ['witness'], [local(1)]), last(local(3))),
        clauses=[clause('fetch', 1, last(local(5)), 1)])
    first_clause(value)['body'] = last(inner)
    return value


def lambda_case():
    """表層と独立の核の骨格で、同じ一つの非空節内のラムダを指定する。

    core はラムダの訪問順と範囲の束縛深さの読者の検査用である。
    source全体の脱糖結果との一致はこの表で主張しない。
    """
    value = clause_case()
    value['candidates'].append(atom('File.Read', TOP))
    effect = [atom('File.Read', R0)]
    surface_lambda = tag('lam', names=[], params=[], ret=STRING, eff=effect, body=last(string('lambda')))
    first_clause(value)['body'] = discard(surface_lambda, first_clause(value)['body'])
    core = value['definitions'][0]['scope']['inScope']['core']
    literal = tag('ret', value=tag('const', value=tag('string', value='lambda')))
    core_lambda = tag('ret', value=tag('lam', names=[], params=[], body=literal))
    core['body'] = tag('handle', body=literal, clauses=[clause('fetch', 1, core_lambda, 1)])
    core['lambdaEffects'] = [effect]
    return value


def sample(value):
    return value['definitions'][0]['scope']['inScope']['surface']


def handle(value):
    return sample(value)['body']['last']['expr']['handleE']


def first_clause(value):
    return handle(value)['clauses'][0]


def at_head(value):
    return first_clause(value)['body']['bind']['expr']['call']['callee']['primName']


def method_head(value):
    return value['definitions'][1]['scope']['inScope']['surface']['body']['last']['expr']['call']['callee']['methName']


def cases():
    rows = []

    def add(name, value, exit=0, reason=None, stderr=None):
        if reason == 'type or certificate check failed':
            location = [0, 0, 1]
        elif name in ('wrong-method-range-count', 'wrong-method-range-kind'):
            location = [0, 0, 1, 0]
        elif reason:
            location = [0, 0, 1, 0, 0, 0]
        else:
            location = None
        rows.append(dict(name=name, input=value, exit=exit, reason=reason, stderr=stderr, path=location))

    add('clause-variable', clause_case())
    add('operation-dictionaries', clause_case(True))
    add('method-ranges', method_case())
    add('outer-range-effect-shift', frame_case())
    add('nested-range-effect-shift', nested_frame_case())
    add('clause-lambda-effect', lambda_case())
    x = lambda_case(); x['definitions'][0]['scope']['inScope']['core']['lambdaEffects'] = []; add('missing-lambda-effect', x, 2, stderr='lambda effect count mismatch')
    x = lambda_case(); x['definitions'][0]['scope']['inScope']['core']['lambdaEffects'].append([]); add('extra-lambda-effect', x, 2, stderr='lambda effect count mismatch')
    x = lambda_case(); x['definitions'][0]['scope']['inScope']['core']['lambdaEffects'][0] = [atom('File.Read', R1)]; add('lambda-effect-index-outside', x, 2, stderr='range variable outside declaration')
    x = lambda_case(); c = x['definitions'][0]['scope']['inScope']['core']['body']['handle']['clauses']; lam = c[0]['body']; c[0]['body'] = tag('ret', value=tag('const', value='unit')); c.append(clause('fetch', 1, lam, 0)); add('lambda-effect-no-sibling-binding', x, 2, stderr='range variable outside declaration')
    x = clause_case(); first_clause(x).pop('nranges'); add('missing-nranges', x, 2, stderr='Natural number expected')
    x = clause_case(); first_clause(x)['nranges'] = 0; first_clause(x)['body'] = last(string('closed')); add('too-few-clause-ranges', x, 2, stderr='clause signature mismatch')
    x = clause_case(); first_clause(x)['nranges'] = 2; add('too-many-clause-ranges', x, 2, stderr='clause signature mismatch')
    x = clause_case(); at_head(x)['ranges'] = [R1]; add('clause-index-outside', x, 2, stderr='range variable outside declaration')
    x = clause_case(); handle(x)['body']['last']['expr']['call']['callee']['opName'].pop('ranges'); add('missing-operation-ranges', x, 2, stderr="expected JSON array, got 'null'")
    x = clause_case(); handle(x)['body']['last']['expr']['call']['callee']['opName']['ranges'] = []; add('too-few-operation-ranges', x, 1, reason='call signature is invalid')
    x = clause_case(); handle(x)['body']['last']['expr']['call']['callee']['opName']['ranges'] = [TOP, TOP]; add('too-many-operation-ranges', x, 1, reason='call signature is invalid')
    x = clause_case(); sample(x)['header']['rangeParams'] = ['host']; handle(x)['body']['last']['expr']['call']['callee']['opName']['ranges'] = [R0]; add('wrong-operation-range-kind', x, 1, reason='call signature is invalid')
    x = clause_case(); x['ops'][0]['header']['rangeParams'] = []; add('missing-operation-declaration-ranges', x, 2, stderr='range variable outside declaration')
    x = clause_case(True); handle(x)['body']['last']['expr']['call']['callee']['opDicts'].pop('ranges'); add('missing-operation-dictionaries-ranges', x, 2, stderr='missing opDicts field: ranges')
    x = clause_case(True); handle(x)['body']['last']['expr']['call']['callee']['opDicts']['ranges'] = []; add('wrong-operation-dictionaries-count', x, 1, reason='call signature is invalid')
    x = method_case(); method_head(x).pop('ranges'); add('missing-method-ranges', x, 2, stderr="expected JSON array, got 'null'")
    x = method_case(); method_head(x)['ranges'] = []; add('wrong-method-range-count', x, 1, reason='call signature is invalid')
    x = method_case(); method_head(x)['ranges'] = [R1]; add('method-index-outside', x, 2, stderr='range variable outside declaration')
    x = method_case(); h = x['definitions'][1]['scope']['inScope']['surface']['header']; h.update(rangeParams=['host'], params=[tag('dict', cls='Paths', arg=UNIT), path(TOP)], ret=path(TOP)); method_head(x)['params'] = [path(TOP)]; add('wrong-method-range-kind', x, 1, reason='call signature is invalid')
    x = method_case(); x['classes'][-1]['methods'][0]['header']['rangeParams'] = []; add('missing-class-method-ranges', x, 2, stderr='range variable outside declaration')
    x = method_case(); sample(x)['header']['rangeParams'] = []; add('missing-implementation-method-ranges', x, 2, stderr='range variable outside declaration')
    x = method_case(); sample(x)['header']['rangeParams'] = ['host']; add('wrong-implementation-method-range-kind', x, 2, stderr='implementation method range parameters mismatch')
    x = method_case(); sample(x)['header']['rangeParams'] = ['path', 'path']; add('wrong-implementation-method-range-count', x, 2, stderr='implementation method range parameters mismatch')
    x = frame_case(); first_clause(x)['body'] = last(local(1)); add('clause-range-cannot-escape', x, 1, reason='type or certificate check failed')
    x = clause_case(); x['ops'].append(operation('ping', (), [])); x['effects'][0]['ops'].append('ping'); handle(x)['clauses'].append(clause('ping', 0, last(tag('resume', index=0, inner=string('ok'))), 0)); add('sibling-scope-closed', x)
    y = copy.deepcopy(x); handle(y)['clauses'][1]['body'] = discard(call(prim('Scope.checkPathInAt', [R0]), ['bases', 'pattern', 'path'], [local(3), local(2), local(1)]), last(tag('resume', index=0, inner=string('ok')))); add('clause-range-does-not-leak-to-sibling', y, 2, stderr='range variable outside declaration')
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    parser.add_argument('--binary', type=Path, default=REPO / 'formal/.lake/build/bin/surfaceCheck')
    parser.add_argument('--before', action='store_true', help='旧corpus16へ版だけを戻し、正の入力が旧読者で拒否される証拠を保存する')
    parser.add_argument('--only', action='append', default=[])
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    rows = []
    for case in cases():
        name = case['name']
        if args.only and name not in args.only:
            continue
        if args.before and case['exit'] != 0:
            continue
        corpus = dict(version=16 if args.before else 17, operators=BASE_CORPUS['operators'], inputs=[case['input']])
        corpus_file = args.output / f'{name}-corpus.json'
        corpus_file.write_text(json.dumps(corpus, ensure_ascii=False, separators=(',', ':')) + '\n')
        report = args.output / f'{name}-surface.json'
        report.unlink(missing_ok=True)
        files = [corpus_file, SOURCE / 'named-programs-builtins.json', SOURCE / 'named-programs-stdlib.json']
        start = time.monotonic()
        result = subprocess.run([str(args.binary), *map(str, files), case['input']['group'], case['input']['name'], str(report)],
                                capture_output=True, text=True, timeout=60)
        (args.output / f'{name}-surface.log').write_text(result.stdout + result.stderr)
        output = json.loads(report.read_text()) if report.exists() else None
        actual = output['result'] if output else None
        if args.before:
            tag_name = 'methName' if name == 'method-ranges' else 'opDicts' if name == 'operation-dictionaries' else 'opName'
            expected = f'unsupported {tag_name} field: ranges'
            matches = result.returncode == 2 and expected in result.stderr
        elif case['exit'] == 0:
            matches = result.returncode == 0 and actual == {'ok': True}
        elif case['exit'] == 2:
            matches = result.returncode == 2 and output is None and case['stderr'] in result.stderr
        else:
            matches = result.returncode == 1 and actual == dict(ok=False, error=dict(path=case['path'], reason=case['reason']))
        row = dict(name=name, before=args.before, expectedExit=2 if args.before else case['exit'],
                   expectedReason=case['reason'], expectedPath=case['path'], expectedStderr=expected if args.before else case['stderr'], exit=result.returncode,
                   result=actual, stderr=result.stderr.strip(), matches=matches,
                   seconds=round(time.monotonic() - start, 3),
                   inputs=[dict(file=f.name, bytes=f.stat().st_size, sha256=hashlib.sha256(f.read_bytes()).hexdigest()) for f in files])
        rows.append(row)
        print(json.dumps(row, ensure_ascii=False), flush=True)
    if not rows:
        raise SystemExit('no cases selected')
    (args.output / 'comparison.json').write_text(json.dumps(rows, ensure_ascii=False, indent=2) + '\n')
    return 0 if all(row['matches'] for row in rows) else 1


if __name__ == '__main__':
    raise SystemExit(main())
