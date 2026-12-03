#!/usr/bin/env python3
"""固定した期待によるAST境界対照。子・製品・SSH・Gitを起動しない。"""
import argparse
import ast
import hashlib
import json
from pathlib import Path
import types
from unittest.mock import patch


def load_node(text, name, space):
    node = next(n for n in ast.parse(text).body if isinstance(n, (ast.FunctionDef, ast.ClassDef)) and n.name == name)
    exec(compile(ast.Module(body=[node], type_ignores=[]), '<reviewed AST>', 'exec'), space)
    return space[name]


def main():
    p = argparse.ArgumentParser()
    p.add_argument('--source', type=Path, required=True)
    p.add_argument('--out', type=Path, required=True)
    args = p.parse_args()
    if args.out.exists():
        raise SystemExit('existing output refused')
    raw = args.source.read_bytes()
    text = raw.decode()
    results = []
    # 期待は実装前red-greenのR01/R02/R03/R04/R05/R06/R07/R21/R27に基づく。
    def check(label, event, expected, raw_status=0, method='watch', terminal_reaped=False, timeout=False, ready_events=None):
        events = list(ready_events or [False, False, True, True])
        calls = []
        resource = types.SimpleNamespace()
        class Waiter:
            def __init__(self, pid):
                self.pid, self.result = pid, None
            def open(self):
                calls.append('open')
            def ready(self, wait):
                value = events.pop(0) if events else True
                if value and terminal_reaped:
                    self.result = (self.pid, raw_status, types.SimpleNamespace(ru_maxrss=11))
                return value
            def reap(self):
                calls.append('reap')
                return self.pid, raw_status, types.SimpleNamespace(ru_maxrss=11)
            def close(self):
                calls.append('close')
        def sample(pid):
            if isinstance(event, BaseException):
                raise event
            return event
        def status_to_code(status):
            return -status if status in (9, 15) else status >> 8
        space = dict(_ChildWaiter=Waiter, _WATCH_SECONDS=.25, _RESOURCE_USE=resource,
                     _kill_tree=lambda pid:calls.append(('kill', pid)),
                     _process_tree=sample, _scope_peak=lambda *a:None,
                     _scope_result=lambda *a:'oom-kill',
                     os=types.SimpleNamespace(waitstatus_to_exitcode=status_to_code),
                     sys=types.SimpleNamespace(platform='darwin' if terminal_reaped else 'linux'))
        function = load_node(text, '_wait_child', space)
        clock = iter([0, 4] if timeout else [0, 0])
        with patch('subprocess.Popen', return_value=types.SimpleNamespace(pid=4242, returncode=None)), \
             patch('time.monotonic', side_effect=lambda:next(clock, 0)):
            value = function(['fixture'], None, {}, None, 3, 100, method)
        observed = dict(exit=list(value[0]), reason=value[2], osExit=resource.child_exit,
                        kill_calls=sum(isinstance(c, tuple) and c[0]=='kill' for c in calls),
                        reaps=calls.count('reap'), closes=calls.count('close'))
        matched = all(observed[key] == value for key, value in expected.items())
        results.append(dict(id=label, expected=expected, observed=observed, matched=matched))
    check('root-terminal-normal-ps-missing', {}, dict(exit=[0,None,False], reason=None, kill_calls=0, reaps=1, closes=1))
    check('raw-seven', {}, dict(exit=[7,None,False], osExit=dict(code=7,signal=None)), raw_status=7<<8)
    check('raw-signal', {}, dict(exit=[None,15,False], osExit=dict(code=None,signal=15)), raw_status=15)
    check('reaped-root-no-signal', {}, dict(exit=[0,None,False], kill_calls=0), terminal_reaped=True)
    for label,error in [('ps-denied-terminal',OSError('permission denied')),
                        ('ps-malformed-terminal',UnicodeError('bad process output'))]:
        check(label,error,dict(exit=[2,None,False], reason=f'process-tree RSS watch failed: {error}'))
    check('timeout', {}, dict(exit=[None,None,True], osExit=dict(code=None,signal=9), kill_calls=1), raw_status=9, timeout=True)
    check('live-root-missing', {}, dict(exit=[None,9,False], reason='process-tree RSS watch failed: child is missing from the ps process list',kill_calls=1), raw_status=9,ready_events=[False,False,False])
    check('live-root-ps-denied', OSError('denied'), dict(exit=[None,9,False],reason='process-tree RSS watch failed: denied',kill_calls=1),raw_status=9,ready_events=[False,False,False])
    check('rss-limit', {4242:101}, dict(exit=[None,9,False],reason='stopped at the memory limit of 100 bytes (process-tree RSS watch); peak unavailable',kill_calls=1),raw_status=9)
    # 列挙・killの既存機能を走らせず、fallbackがあるかだけ境界APIの不在で確かめる。
    for platform in ('linux','freebsd13'):
        space=dict(sys=types.SimpleNamespace(platform=platform), os=types.SimpleNamespace())
        cls=load_node(text,'_ChildWaiter',space)
        try:
            cls(4242).open()
            observed='supported fallback'
        except OSError as error:
            observed=str(error)
        results.append(dict(id=platform+'-no-notifier', expected='supported fallback', observed=observed,
                            matched=observed=='supported fallback'))
    doc=dict(source_bytes=len(raw),source_sha256=hashlib.sha256(raw).hexdigest(),cases=results,
             count=len(results),matched=sum(r['matched'] for r in results),
             child_or_product_or_SSH_or_Git_execution=False,scope='AST + fake process/kernel; not OS validation')
    args.out.write_text(json.dumps(doc,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps(dict(count=doc['count'],matched=doc['matched'],failed=[r['id'] for r in results if not r['matched']])))


if __name__=='__main__':
    main()
