#!/usr/bin/env python3
"""偽kernelで通知backendとwait4単独所有/FD解放を確かめる。実子なし。"""
import argparse
import ast
import errno
import hashlib
import json
from pathlib import Path
import types
from unittest.mock import patch


def main():
    p=argparse.ArgumentParser();p.add_argument('--source',type=Path,required=True);p.add_argument('--out',type=Path,required=True)
    args=p.parse_args()
    if args.out.exists():raise SystemExit('existing output refused')
    raw=args.source.read_bytes();tree=ast.parse(raw)
    node=next(n for n in tree.body if isinstance(n,ast.ClassDef) and n.name=='_ChildWaiter')
    cases=[]
    def run(label,platform,mode):
        calls=[];waits=[];closed=[];sleeps=[];ticks=[0.0];terminal=[False]
        class Kernel:
            WNOHANG=1
            def wait4(self,pid,flags):
                waits.append(flags)
                terminal[0]=True
                return pid,0,types.SimpleNamespace(ru_maxrss=11)
            def close(self,fd):closed.append(fd)
        kernel=Kernel()
        if mode!='no-api':
            def pidfd(pid):
                if mode=='pidfd-denied':raise PermissionError(errno.EPERM,'denied')
                return 90000
            kernel.pidfd_open=pidfd
        space=dict(os=kernel,sys=types.SimpleNamespace(platform=platform))
        exec(compile(ast.Module(body=[node],type_ignores=[]),'<waiter AST>','exec'),space)
        class Poll:
            def register(self,fd,flags):calls.append(('register',fd,flags))
            def poll(self,millis):
                calls.append(('poll',millis))
                return [(90000,32 if mode=='invalid-fd' else 1)]
        class Queue:
            def control(self,changes,count,timeout):
                calls.append(('control',len(changes),count))
                if changes and mode=='queue-denied':raise PermissionError(errno.EPERM,'denied')
                if changes and mode=='queue-esrch':raise ProcessLookupError(errno.ESRCH,'gone')
                return []
            def close(self):closed.append('queue')
        def event(*a,**k):return object()
        def sleep(value):sleeps.append(value);ticks[0]+=value
        def early_poll(self):
            # mac登録の境界だけを作り、実子は使わない。
            if mode in ('queue-denied','queue-esrch') and not calls:
                calls.append(('pre-poll',))
                return False
            return original_poll(self)
        cls=space['_ChildWaiter'];original_poll=cls._poll
        if platform=='darwin':cls._poll=early_poll
        with patch('select.poll',Poll),patch('select.kqueue',Queue,create=True), \
             patch('select.kevent',event,create=True),patch('select.KQ_FILTER_PROC',1,create=True), \
             patch('select.KQ_EV_ADD',2,create=True),patch('select.KQ_EV_ONESHOT',4,create=True), \
             patch('select.KQ_NOTE_EXIT',8,create=True),patch('select.KQ_EV_ERROR',16,create=True), \
             patch('time.monotonic',side_effect=lambda:ticks[0]),patch('time.sleep',side_effect=sleep):
            waiter=cls(4242);waiter.open();ready=waiter.ready(.25);result=waiter.reap();waiter.close();waiter.close()
        observed=dict(ready=ready,result_pid=result[0],wait4_calls=len(waits),wait4_flags=waits,
                      fd_closed=closed,calls=calls,sleep_seconds=sleeps)
        expected=dict(ready=True,result_pid=4242,wait4_calls=1)
        matched=all(observed[k]==v for k,v in expected.items())
        if mode in ('native','invalid-fd') and platform=='linux':matched=matched and closed==[90000]
        if platform=='darwin':matched=matched and closed==['queue']
        cases.append(dict(id=label,expected=expected,observed=observed,matched=matched))
    run('linux-large-pidfd-poll-close-once','linux','native')
    run('linux-pidfd-missing-fallback','linux','no-api')
    run('linux-pidfd-permission-fallback','linux','pidfd-denied')
    run('linux-invalid-pidfd-close-and-fallback','linux','invalid-fd')
    run('other-posix-fallback','freebsd13','no-api')
    run('mac-exited-before-kqueue-register','darwin','native')
    run('mac-kqueue-registration-denied-fallback','darwin','queue-denied')
    run('mac-kqueue-registration-esrch-single-owner','darwin','queue-esrch')
    doc=dict(source_sha256=hashlib.sha256(raw).hexdigest(),count=len(cases),matched=sum(c['matched'] for c in cases),cases=cases,
             product_or_child_or_SSH_or_Git_execution=False,scope='AST and fake kernel/select; actual OS/latency not measured')
    args.out.write_text(json.dumps(doc,ensure_ascii=False,indent=2)+'\n');print(json.dumps(dict(count=doc['count'],matched=doc['matched'])))


if __name__=='__main__':main()
