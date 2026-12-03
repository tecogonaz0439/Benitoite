#!/usr/bin/env python3
"""C1 fresh prepを読み、正式結果とは別の出力へ既存17段を実行する。採用部分は作らない。"""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time

CHANGE = 'docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def scope_sample(path, command):
    """24G scope内部の実効値を読む。測定用の環境変数は子へ追加しない。"""
    membership = next(line[3:] for line in Path('/proc/self/cgroup').read_text().splitlines() if line.startswith('0::'))
    cgroup = Path('/sys/fs/cgroup') / membership.lstrip('/')
    limits = dict(cgroup=membership, memory_max_bytes=int((cgroup / 'memory.max').read_text()),
                  swap_max_bytes=int((cgroup / 'memory.swap.max').read_text()))
    assert limits['memory_max_bytes'] == 24 * 1024**3 and limits['swap_max_bytes'] == 0
    start = time.monotonic()
    code = subprocess.run(command).returncode
    limits.update(exit=code, wall_seconds=time.monotonic() - start,
                  peak_bytes=int((cgroup / 'memory.peak').read_text()), command=command)
    Path(path).write_text(json.dumps(limits, ensure_ascii=False, indent=2) + '\n')
    return code


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ('repo', 'run', 'head', 'tree'):
        parser.add_argument('--' + key, required=True)
    args = parser.parse_args()
    repo = Path(args.repo).resolve()
    root = repo / 'target' / args.run
    out = repo / 'target' / (args.run + '-preflight17')
    out.mkdir(exist_ok=False)
    scripts = repo / CHANGE / 'v10/f-final'
    plan = root / 'prep/execution-plan.json'
    bundle = root / 'prep/bundle'
    prepared = json.loads(plan.read_text())
    assert prepared['head'] == args.head and prepared['profile'] == 'full'
    env = dict(os.environ, GIT_OPTIONAL_LOCKS='0', CARGO_INCREMENTAL='0',
        CARGO_TARGET_DIR=str(repo / 'target'), V10_CARGO_TARGET=str(repo / 'target'),
        V10_HEAD=args.head, V10_RUN=out.name, V10_HOST=subprocess.check_output(['hostname', '-s'], text=True).strip())
    env['PATH'] = str(Path.home() / '.elan/bin') + ':' + str(Path.home() / '.cargo/bin') + ':' + env['PATH']
    for key in ('RUSTUP_TOOLCHAIN', 'ELAN_TOOLCHAIN', 'PYTHONOPTIMIZE', 'BENITOITE_BUILD_COMMIT', 'BENITOITE_BUILD_DIRTY',
                'BENITOITE_FORMAL_MEMORY_SCOPE', 'BENITOITE_FORMAL_LAKE_WRAPPER', 'BENITOITE_FORMAL_PLAN'):
        env.pop(key, None)
    identity = subprocess.check_output(['git', '--no-optional-locks', 'rev-parse', 'HEAD', 'HEAD^{tree}'], cwd=repo, env=env, text=True).splitlines()
    assert identity == [args.head, args.tree]
    assert not subprocess.check_output(['git', '--no-optional-locks', 'status', '--porcelain=v1', '--untracked-files=all'], cwd=repo, env=env)
    plan_sha = sha(plan)
    for directory, manifest in ((root / 'prep', root / 'prep.tree.json'), (scripts, root / 'scripts.tree.json')):
        subprocess.check_call([sys.executable, '-B', str(scripts / 'observe.py'), 'check', str(directory), str(manifest)], cwd=repo, env=env)
    temporary = out / 'tmp'
    python = sys.executable
    stages = []
    summary = dict(version=1, candidate_commit=args.head, candidate_tree=args.tree,
        formal_plan_sha256=plan_sha, formal_plan=str(plan), output=str(out),
        start=datetime.now(timezone.utc).isoformat(), adopted_formal_parts=[],
        official_pilot_executed=False, state='running', stages=stages)

    def save():
        (out / 'preflight17-summary.json').write_text(json.dumps(summary, ensure_ascii=False, indent=2) + '\n')

    def stage(label, command, scoped=True):
        status_dir = out / 'observed' / label
        argv = [python, '-B', str(scripts / 'observe.py'), 'stage']
        child = list(map(str, command))
        if scoped:
            # Cのops/preflight.sh scoped()と同じ24G/swap0。既存observe --scopeは64Gなので使わない。
            child = ['nohup', 'setsid', '--wait', 'systemd-run', '--user', '--scope', '-p', 'MemoryMax=24G',
                '-p', 'MemorySwapMax=0', '--', python, '-B', str(Path(__file__).resolve()),
                '_scope_sample', str(status_dir / 'scope24.json'), '--', *child]
        argv += [str(status_dir), '--', *child]
        code = subprocess.run(argv, cwd=repo, env=env).returncode
        receipt = json.loads((status_dir / 'status.json').read_text())
        item = dict(id=label, status=str(status_dir / 'status.json'), status_sha256=sha(status_dir / 'status.json'),
                    receipt=receipt, product_argv=list(map(str, command)), tmpdir=env.get('TMPDIR'),
                    cargo_build_jobs=env.get('CARGO_BUILD_JOBS'), requested_scope_gib=24 if scoped else None)
        if scoped:
            measured = json.loads((status_dir / 'scope24.json').read_text())
            assert measured['memory_max_bytes'] == 24 * 1024**3 and measured['swap_max_bytes'] == 0
            item.update(scope24=measured, scope24_sha256=sha(status_dir / 'scope24.json'))
        elif label == 's10-capture':
            nested = out / 'logs/mpgz690edgew/s10-capture/status.json'
            measured = json.loads(nested.read_text())
            assert measured['state'] == 'finished' and measured['exit'] == 0
            assert measured['scopeMemoryMaxBytes'] == 64 * 1024**3 and measured['scopeSwapMaxBytes'] == 0
            item.update(scope64=measured, scope64_sha256=sha(nested))
        stages.append(item)
        save()
        if code or receipt.get('exit') != 0:
            raise RuntimeError(label + ' failed。正式pilot/本番へ進まない。')
        return status_dir

    save()
    try:
        stage('interval', [python, '-B', '-c',
            'from pathlib import Path; import sys; sys.path.insert(0,sys.argv[1]); import readback; '
            'b=Path(sys.argv[2]); [i]=sorted(b.rglob("manifest-interval")); '
            'r=readback.interval_positive(b,i,sys.argv[3]); print("\\n".join(r["report"])); print(r["exclusionExpectation"])',
            scripts, bundle, args.head])
        # run.sh側に64 GiBのscopeがある。外側にもう一つ重ねない。
        stage('s10-capture', ['bash', scripts / 'run.sh', 'mpgz690edgew', 's10-capture'], scoped=False)
        above = scripts / 'preflight-5beeec482/ffd-above.py'
        parts = subprocess.check_output([python, '-B', str(above), str(scripts), 'parts', str(plan)], cwd=repo, env=env, text=True).split()
        assert parts and len(parts) == len(set(parts))
        (out / 'above-parts.json').write_text(json.dumps(parts) + '\n')
        part_args = [argument for identifier in parts for argument in ('--part', identifier)]
        stage('above-run', ['bash', 'scripts/check-formal.sh', 'run-worker', '--plan', plan, '--input', bundle,
            '--machine', 'mpgz690edgew', '--jobs', '2', '--output', out / 'above-probe', *part_args])
        counted = stage('above-count', [python, '-B', above, scripts, 'count', plan, out / 'above-probe'])
        assert '見込みとの一致 True' in (counted / 'stage.log').read_text()
        destination = temporary / 'desugar'
        destination.mkdir(parents=True)
        env['TMPDIR'] = str(temporary)
        stage('width-independent', [python, '-B', 'scripts/check/formal_plan.py', '_width', destination / 'width-independent'])
        for name in ('named', 'extensible', 'try'):
            stage(name + '-independent', [python, '-I', 'formal/tests/test_' + name + '_exchange.py'])
        for name in ('batch2', 'batch3', 'batch4'):
            stage(name + '-independent', [python, '-B', 'formal/tests/test_' + name + '_exchange.py'])
        stage('range-independent', [python, '-I', 'formal/tests/test_range_exchange.py', '--output', destination / 'range-exchange-comparison'])
        lean = repo / 'formal/.lake/build/bin'
        answerer = repo / 'target/formal-exchange/debug/examples/answer_proof_queries'
        stage('certificate-scan', [python, '-B', 'formal/tests/test_certificate_scan.py'])
        stage('proof-recheck', [python, '-B', 'formal/tests/test_proof_recheck.py', lean / 'surfaceCheck'])
        stage('record-projection', [python, '-B', 'formal/tests/test_record_projection.py', lean / 'surfaceCheck', answerer])
        env.pop('TMPDIR', None)
        cargo_env = ['env', 'CARGO_TARGET_DIR=' + str(repo / 'target/formal-exchange')]
        stage('proof-rust-clippy', [*cargo_env, 'cargo', 'clippy', '-p', 'benitoite', '--features', 'formal-exchange', '--all-targets', '--', '-D', 'warnings'])
        stage('proof-rust-test', [*cargo_env, 'cargo', 'test', '-p', 'benitoite', '--features', 'formal-exchange', '--example', 'answer_proof_queries'])
        assert len(stages) == 17
        assert sha(plan) == plan_sha
        for directory, manifest in ((root / 'prep', root / 'prep.tree.json'), (scripts, root / 'scripts.tree.json')):
            subprocess.check_call([python, '-B', str(scripts / 'observe.py'), 'check', str(directory), str(manifest)], cwd=repo, env=env)
        assert not subprocess.check_output(['git', '--no-optional-locks', 'status', '--porcelain=v1', '--untracked-files=all'], cwd=repo, env=env)
        summary.update(state='finished', exit=0, end=datetime.now(timezone.utc).isoformat())
        save()
    except BaseException as error:
        summary.update(state='finished', exit=1, error=str(error), end=datetime.now(timezone.utc).isoformat())
        save()
        raise


if __name__ == '__main__':
    if len(sys.argv) >= 5 and sys.argv[1] == '_scope_sample':
        assert sys.argv[3] == '--'
        raise SystemExit(scope_sample(sys.argv[2], sys.argv[4:]))
    main()
