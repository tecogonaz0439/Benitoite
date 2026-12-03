"""R50-L.06at: 小さな入力で Lean の入口の起動から終了までを測る。

usage: measure.py <worktree-root> <out-dir> <reps> <label>=<bin-dir> [<label>=<bin-dir> ...]
       measure.py --sample attach|suspended <worktree-root> <out-dir> <bin-dir> <tool> <case> <seconds>
       measure.py --verify <worktree-root> <scratch-dir> <measured-out-dir> [<measured-out-dir> ...]
版を交互に（一巡ごとに順を逆にして）走らせる。各回の報告の存在・必須欄・終了状態・件数を、試験の台本の
手書きの期待（`test_width_exchange.py` の入力の件数と `test_range_rejections.py` の EXPECTATIONS）で
確かめ、一つでも欠ければ、また版や回で判定の要約が食い違えば、終了 1 で終わる。
`--verify` は、保存した測定の出力先（`rows.json` と `reports/`）を読み直し、全ての版・回の報告を同じ期待で
確かめる。入力は `<scratch-dir>` に作り直し、測定の時の入力とバイト単位で一致することも確かめる。
標本の `attach` は子を普通に起こして 0.05 秒後に sample を付け（直す前の版の採取の手順）、`suspended` は
停止した状態で起こして sample が付いてから再開する（直した後の版の採取の手順）。
"""
import ctypes
import json
import os
import signal
import runpy
import statistics
import subprocess
import sys
import time
from pathlib import Path


def spawn_suspended(argv):
    """macOS の POSIX_SPAWN_START_SUSPENDED で、実行を始めない状態の子を作る。"""
    libc = ctypes.CDLL(None, use_errno=True)
    attr = ctypes.c_void_p()
    if libc.posix_spawnattr_init(ctypes.byref(attr)) != 0:
        raise OSError('posix_spawnattr_init')
    if libc.posix_spawnattr_setflags(ctypes.byref(attr), ctypes.c_short(0x0080)) != 0:
        raise OSError('posix_spawnattr_setflags')
    pid = ctypes.c_int()
    cargv = (ctypes.c_char_p * (len(argv) + 1))(*[a.encode() for a in argv], None)
    env = [f'{k}={v}'.encode() for k, v in os.environ.items()]
    cenv = (ctypes.c_char_p * (len(env) + 1))(*env, None)
    devnull = os.open(os.devnull, os.O_WRONLY)
    fa = ctypes.c_void_p()
    libc.posix_spawn_file_actions_init(ctypes.byref(fa))
    libc.posix_spawn_file_actions_adddup2(ctypes.byref(fa), devnull, 1)
    libc.posix_spawn_file_actions_adddup2(ctypes.byref(fa), devnull, 2)
    rc = libc.posix_spawn(ctypes.byref(pid), argv[0].encode(), ctypes.byref(fa), ctypes.byref(attr), cargv, cenv)
    os.close(devnull)
    if rc != 0:
        raise OSError(rc, 'posix_spawn')
    return pid.value


def definition_keys(corpus):
    """入力の定義名 `<表示名> (fn:N)` から鍵 `fn:N` を取り出す。"""
    keys = []
    for d in corpus['inputs'][0]['definitions']:
        name = d['name']
        if not (name.endswith(')') and ' (' in name):
            raise SystemExit(f'unexpected definition name: {name}')
        keys.append(name[name.rindex(' (')+2:-1])
    return keys


def prepare(root, out):
    tests = root/'formal/tests'
    width = runpy.run_path(str(tests/'test_width_exchange.py'))
    corpus, builtins, stdlib = width['inputs']()
    wdir = out/'inputs/width-valid'
    wdir.mkdir(parents=True, exist_ok=True)
    wp = {}
    for field, value, file in [('corpus', corpus, 'corpus.json'), ('builtins', builtins, 'builtins.json'),
                               ('stdlib', stdlib, 'stdlib-decls.json')]:
        p = wdir/file
        p.write_text(json.dumps(value)+'\n')
        wp[field] = p
    cases = {'width-valid': (wp, ('golden', 'width-exchange'), None)}
    # 期待は入力と試験の台本の手書きの期待から作り、入口の出力から作らない。
    meta = {'width-valid': {'kind': 'width', 'definitions': len(corpus['inputs'][0]['definitions']),
                            'keys': definition_keys(corpus), 'primitives': len(builtins['inputs'][0]['primitives'])}}
    rr = runpy.run_path(str(tests/'test_range_rejections.py'))
    indep = out/'inputs/range-independent'
    if indep.exists():
        for f in indep.iterdir():
            f.unlink()
    paths = rr['write_inputs'](indep)
    for name in ('effect-not-covered', 'effect-not-covered-accepted'):
        cur = rr['one_input'](paths, name, out/'inputs/range')
        cases[name] = (cur, ('golden', name), 'fn:901')
        table = json.loads(cur['builtins'].read_text())
        meta[name] = {'kind': 'range', 'expected': rr['EXPECTATIONS'][name],
                      'keys': definition_keys(json.loads(cur['corpus'].read_text())),
                      'rejectedKey': rr['KEY']['definition'],
                      'primitives': len(table['inputs'][0]['primitives'])}
    return cases, meta


TYPING_REASON = 'declared effect range does not cover the inferred range'


def expectations(tool, meta, exit_code, report):
    """一回の実行の報告と終了状態を期待と照らし、食い違いの一覧を返す（空なら合格）。"""
    problems = []

    def need(ok, message):
        if not ok:
            problems.append(message)
    if report is None:
        return [f'no report (exit {exit_code})']
    if meta['kind'] == 'width':
        count, rejected = meta['definitions'], False
    else:
        expected = meta['expected']
        if expected['comparison'] not in ('typing', 'accepted'):
            return [f'unsupported comparison {expected["comparison"]}']
        count, rejected = expected['definitions'], expected['comparison'] == 'typing'
    if tool == 'builtinCheck':
        need(exit_code == 0, f'exit {exit_code} != 0')
        need(report.get('errors') == [], f'errors {report.get("errors")}')
        need(report.get('checkedInputs') == 1, f'checkedInputs {report.get("checkedInputs")}')
        converted = [i.get('converted') for i in report.get('inputs', [])]
        need(converted == [meta['primitives']], f'converted {converted} != [{meta["primitives"]}]')
        need(report.get('summaryMismatchCount') == 0, f'summaryMismatchCount {report.get("summaryMismatchCount")}')
        need(isinstance(report.get('summaryComparisons'), int), f'summaryComparisons {report.get("summaryComparisons")}')
        need(len(report.get('inputs') or []) == 1, 'inputs')
        for key in ('missingPrims', 'missingConstructors', 'nonconvergedInputs'):
            need(report.get(key) == [], f'{key} {report.get(key)}')
        need(report.get('nonconvergedCount') == 0, f'nonconvergedCount {report.get("nonconvergedCount")}')
    elif tool == 'desugarDiff':
        need(exit_code == 0, f'exit {exit_code} != 0')
        definitions = (report.get('golden') or {}).get('definitions')
        need(definitions == {'matched': count, 'mismatched': 0, 'outside': 0, 'excluded': 0},
             f'golden definitions {definitions}')
        if meta['kind'] == 'range':
            need(report.get('nonTopRanges') == meta['expected']['nonTopRanges'],
                 f'nonTopRanges {report.get("nonTopRanges")}')
    elif tool == 'surfaceCheckAll':
        need(exit_code == int(rejected), f'exit {exit_code} != {int(rejected)}')
        counts = report.get('counts') or {}
        need(counts.get('matched') == count-int(rejected) and counts.get('mismatched') == int(rejected),
             f'counts {counts}')
        need(all(counts.get(k) == 0 for k in ('q11', 'outOfScope', 'lazyRestriction', 'preparationFailure')),
             f'counts {counts}')
        need(report.get('excludedInputs') == 0, f'excludedInputs {report.get("excludedInputs")}')
        if meta['kind'] == 'width':
            need(report.get('fullyCheckedInputs') == 1, f'fullyCheckedInputs {report.get("fullyCheckedInputs")}')
        if meta['kind'] == 'range':
            need(report.get('nonTopRanges') == meta['expected']['nonTopRanges'],
                 f'nonTopRanges {report.get("nonTopRanges")}')
        outcomes = report.get('outcomes')
        need(isinstance(outcomes, list), 'missing outcomes')
        outcomes = outcomes if isinstance(outcomes, list) else []
        # 個別の結果は入力の定義ごとに一件ずつあり、拒否を期待する定義だけが mismatched である。
        keys = [o.get('definition') for o in outcomes]
        need(sorted(keys) == sorted(meta['keys']) and len(set(keys)) == len(keys),
             f'outcome definitions {keys} != {meta["keys"]}')
        expected_rejected = [meta['rejectedKey']] if rejected else []
        need(sorted(o.get('definition') for o in outcomes if o.get('category') == 'mismatched') == expected_rejected,
             f'mismatched definitions != {expected_rejected}')
        need(all(o.get('category') in ('matched', 'mismatched') for o in outcomes), 'outcome categories')
        if rejected:
            mismatched = [o for o in outcomes if o.get('category') == 'mismatched']
            need(len(mismatched) == 1 and (mismatched[0].get('error') or {}).get('reason') == TYPING_REASON
                 and (mismatched[0].get('error') or {}).get('path') == [0, 1, 1], f'mismatched {mismatched}')
    elif tool == 'surfaceCheck':
        need(exit_code == int(rejected), f'exit {exit_code} != {int(rejected)}')
        result = report.get('result')
        if rejected:
            need(result == {'ok': False, 'error': {'reason': TYPING_REASON, 'path': [0, 1, 1]}}, f'result {result}')
        else:
            need(result == {'ok': True}, f'result {result}')
        need(report.get('definitions') == count, f'definitions {report.get("definitions")} != {count}')
        need(isinstance(report.get('preparationNanos'), int), 'missing preparationNanos')
        need(isinstance(report.get('checkNanos'), list) and len(report['checkNanos']) == 1, 'missing checkNanos')
    return problems


def args_for(tool, case, report):
    paths, (group, name), selected = case
    args = [str(paths[k]) for k in ('corpus', 'builtins', 'stdlib')]
    if tool == 'surfaceCheck':
        args += [group, name, str(report)]
        if selected:
            args.append(selected)
    else:
        args.append(str(report))
    return args


def summary(tool, report):
    if report is None:
        return None
    if tool == 'surfaceCheck':
        return {'result': report.get('result'), 'definitions': report.get('definitions')}
    if tool == 'surfaceCheckAll':
        return {'counts': report.get('counts'), 'outcomes': [
            {k: o.get(k) for k in ('category', 'error', 'cover') if k in o} for o in report.get('outcomes', [])],
            'preparationErrors': report.get('preparationErrors')}
    if tool == 'builtinCheck':
        return {'errors': report.get('errors'), 'converted': [i.get('converted') for i in report.get('inputs', [])],
                'summaryComparisons': report.get('summaryComparisons'),
                'summaryMismatchCount': report.get('summaryMismatchCount')}
    if tool == 'desugarDiff':
        return {'golden': report.get('golden'), 'nonTopRanges': report.get('nonTopRanges')}
    return None


def nanos(report):
    if not isinstance(report, dict):
        return {}
    return {k: v for k, v in report.items() if k.endswith('Nanos')}


TOOLS = ('builtinCheck', 'surfaceCheck', 'surfaceCheckAll', 'desugarDiff')


def main(argv):
    if argv[0] == '--sample':
        mode = argv[1]
        root, out, bindir, tool, case_name, seconds = Path(argv[2]), Path(argv[3]), Path(argv[4]), argv[5], argv[6], argv[7]
        if mode not in ('attach', 'suspended'):
            raise SystemExit(f'unknown sample mode: {mode}')
        out.mkdir(parents=True, exist_ok=True)
        cases, meta = prepare(root, out)
        report = out/f'sample-{tool}-{case_name}-report.json'
        report.unlink(missing_ok=True)
        text = out/f'sample-{tool}-{case_name}.txt'
        text.unlink(missing_ok=True)
        argv = [str(bindir/tool), *args_for(tool, cases[case_name], report)]
        if mode == 'attach':
            # 子を普通に起こし、0.05 秒後に sample を付ける。sample は時間が尽きるか子が終わるまで待つ。
            proc = subprocess.Popen(argv, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            time.sleep(0.05)
            sampled = subprocess.run(['sample', str(proc.pid), seconds, '1', '-mayDie', '-file', str(text)],
                                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode
            rc = proc.wait()
        else:
            # 起動の直後から標本を取るため、停止した状態で起こし、sample が付いてから再開する。
            pid = spawn_suspended(argv)
            sampler = subprocess.Popen(['sample', str(pid), seconds, '1', '-mayDie', '-file', str(text)],
                                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            time.sleep(1.0)
            os.kill(pid, signal.SIGCONT)
            _, status = os.waitpid(pid, 0)
            rc = os.waitstatus_to_exitcode(status)
            sampled = sampler.wait()
        lines = text.read_text(errors='replace').splitlines() if text.exists() else []
        data = json.loads(report.read_text()) if report.exists() else None
        problems = expectations(tool, meta[case_name], rc, data)
        if sampled != 0:
            problems.append(f'sample exit {sampled}')
        if not any(l.startswith('Call graph:') for l in lines):
            problems.append('no call graph in the sample')
        if not any('lp_benitoite' in l for l in lines):
            problems.append('no frames of the checker in the sample')
        start = next((i for i, l in enumerate(lines) if l.startswith('Sort by top of stack')), None)
        print(json.dumps({'tool': tool, 'case': case_name, 'mode': mode, 'exit': rc, 'sampleExit': sampled,
                          'problems': problems}))
        if start is not None:
            print('\n'.join(lines[start:start+20]))
        raise SystemExit(1 if problems else 0)
    if argv[0] == '--verify':
        root, scratch = Path(argv[1]), Path(argv[2])
        if scratch.exists():
            raise SystemExit(f'scratch directory already exists: {scratch}')
        if len(argv) < 4:
            raise SystemExit('need at least one measured output directory')
        cases, meta = prepare(root, scratch)
        failures, checked = [], []
        for measured in map(Path, argv[3:]):
            name = '/'.join(measured.parts[-2:])
            rows = json.loads((measured/'rows.json').read_text())
            # 測定の時の入力が、今の台本で作る入力とバイト単位で一致するか
            for case_name, (paths, _, _) in cases.items():
                for f in paths.values():
                    old = measured/f.relative_to(scratch)
                    if not old.exists() or old.read_bytes() != f.read_bytes():
                        failures.append(f'{name}: input differs: {f.relative_to(scratch)}')
            versions = sorted({r['version'] for r in rows})
            reps = sorted({r['rep'] for r in rows})
            if not versions or not reps:
                failures.append(f'{name}: no rows')
            for version in versions:
                for rep in reps:
                    for case_name in cases:
                        for tool in TOOLS:
                            matching = [r for r in rows if r['version'] == version and r['rep'] == rep
                                        and r['case'] == case_name and r['tool'] == tool]
                            label = f'{name}/{version}/{case_name}/{tool}/{rep}'
                            if len(matching) != 1:
                                failures.append(f'{label}: {len(matching)} rows')
                                continue
                            exit_code = matching[0]['exit']
                            report = measured/'reports'/version/f'{case_name}-{tool}-{rep}.json'
                            data = json.loads(report.read_text()) if report.exists() else None
                            problems = (['timeout'] if exit_code is None else
                                        expectations(tool, meta[case_name], exit_code, data))
                            if problems:
                                failures.append(f'{label}: {problems}')
                            checked.append({'dir': name, 'version': version, 'case': case_name, 'tool': tool,
                                            'exit': exit_code, 'summary': summary(tool, data)})
            print(json.dumps({'dir': name, 'versions': versions, 'reps': len(reps),
                              'runs': sum(1 for c in checked if c['dir'] == name)}))
        # 全ての出力先・版・回をまたいで判定の要約と終了状態が一つに定まるか
        for case_name in cases:
            for tool in TOOLS:
                group = [c for c in checked if c['case'] == case_name and c['tool'] == tool]
                sums = {json.dumps(c['summary'], sort_keys=True) for c in group}
                exits = {c['exit'] for c in group}
                print(json.dumps({'case': case_name, 'tool': tool, 'runs': len(group),
                                  'versions': sorted({f"{c['dir']}:{c['version']}" for c in group}),
                                  'sameSummaryAndExit': len(sums) == 1 and len(exits) == 1}))
                if len(sums) != 1 or len(exits) != 1:
                    failures.append(f'{case_name}/{tool}: summaries or exits differ')
        print(json.dumps({'checkedRuns': len(checked), 'failures': failures}, ensure_ascii=False))
        raise SystemExit(1 if failures else 0)
    root, out, reps = Path(argv[0]), Path(argv[1]), int(argv[2])
    versions = [tuple(a.split('=', 1)) for a in argv[3:]]
    if reps < 1 or not versions:
        raise SystemExit('need at least one repetition and one version')
    if len({label for label, _ in versions}) != len(versions):
        raise SystemExit('duplicate version labels')
    out.mkdir(parents=True, exist_ok=True)
    cases, meta = prepare(root, out)
    print(json.dumps({'expectations': meta}, ensure_ascii=False), flush=True)
    rows = []
    for rep in range(reps):
        order = versions if rep % 2 == 0 else list(reversed(versions))
        for label, bindir in order:
            for case_name, case in cases.items():
                for tool in TOOLS:
                    report = out/'reports'/label/f'{case_name}-{tool}-{rep}.json'
                    report.parent.mkdir(parents=True, exist_ok=True)
                    report.unlink(missing_ok=True)
                    t0 = time.monotonic()
                    try:
                        p = subprocess.run([str(Path(bindir)/tool), *args_for(tool, case, report)],
                                           capture_output=True, text=True, timeout=300)
                        exit_code, stderr = p.returncode, p.stderr
                    except subprocess.TimeoutExpired:
                        exit_code, stderr = None, 'timeout'
                    wall = time.monotonic()-t0
                    data = json.loads(report.read_text()) if report.exists() else None
                    problems = (['timeout'] if exit_code is None else
                                expectations(tool, meta[case_name], exit_code, data))
                    row = {'version': label, 'rep': rep, 'case': case_name, 'tool': tool, 'exit': exit_code,
                           'wall': round(wall, 3), **nanos(data), 'summary': summary(tool, data),
                           'problems': problems, 'stderr': stderr[-300:]}
                    rows.append(row)
                    print(json.dumps({k: row[k] for k in row if k not in ('summary', 'stderr')}), flush=True)
    (out/'rows.json').write_text(json.dumps(rows, indent=1)+'\n')
    failures = [f'{r["version"]}/{r["case"]}/{r["tool"]}/{r["rep"]}: {r["problems"]}' for r in rows if r['problems']]
    print('== median wall (s)。walls は回の順（第 1 回が先頭）')
    for label, _ in versions:
        for case_name in cases:
            for tool in TOOLS:
                rs = sorted((r for r in rows if r['version'] == label and r['case'] == case_name and r['tool'] == tool),
                            key=lambda r: r['rep'])
                if len(rs) != reps:
                    failures.append(f'{label}/{case_name}/{tool}: {len(rs)} runs != {reps}')
                    continue
                walls = [r['wall'] for r in rs]
                prep = [r['preparationNanos'] / 1e9 for r in rs if 'preparationNanos' in r]
                checks = [statistics.median(r['checkNanos']) / 1e9 for r in rs if isinstance(r.get('checkNanos'), list)]
                print(json.dumps({'version': label, 'case': case_name, 'tool': tool, 'n': len(rs),
                                  'walls': walls, 'median': statistics.median(walls),
                                  'exits': [r['exit'] for r in rs],
                                  'prepMedian': statistics.median(prep) if prep else None,
                                  'checkMedian': statistics.median(checks) if checks else None}))
    # 版と回をまたいで判定の要約が一つに定まるか
    for case_name in cases:
        for tool in TOOLS:
            sums = {json.dumps(r['summary'], sort_keys=True) for r in rows
                    if r['case'] == case_name and r['tool'] == tool}
            exits = {r['exit'] for r in rows if r['case'] == case_name and r['tool'] == tool}
            same = len(sums) == 1 and len(exits) == 1
            print(json.dumps({'case': case_name, 'tool': tool, 'runs': sum(1 for r in rows if r['case'] == case_name
                              and r['tool'] == tool), 'sameSummaryAndExit': same, 'exit': sorted(exits, key=str)}))
            if not same:
                failures.append(f'{case_name}/{tool}: summaries or exits differ between runs or versions')
    print(json.dumps({'checkedRuns': len(rows), 'failures': failures}, ensure_ascii=False))
    raise SystemExit(1 if failures else 0)

if __name__ == '__main__':
    main(sys.argv[1:])
