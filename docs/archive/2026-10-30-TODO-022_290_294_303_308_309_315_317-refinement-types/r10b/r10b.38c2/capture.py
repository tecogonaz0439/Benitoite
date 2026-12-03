#!/usr/bin/env python3
"""比較の片側の CLI 出力を集める。改造を archive へ移しても同じ場所を読む。"""
import concurrent.futures
import json
import pathlib
import subprocess
import sys
import time


def main():
    repo = pathlib.Path.cwd().resolve()
    root = pathlib.Path(__file__).resolve().parent.parent
    paths = sorted(set(
        [p for p in root.rglob('*.bnt') if any(
            part == 'probes' or part.startswith('rv-') and part.endswith('-probes')
            for part in p.relative_to(root).parts)]
        + list((repo / 'crates/benitoite/testdata').rglob('*.bnt'))
        + list((repo / 'target/bench/compare/inputs').rglob('*.bnt'))
    ))
    started = time.monotonic()
    deadline = started + 1100
    binary = str(pathlib.Path(sys.argv[1]).resolve())

    def capture(path):
        remaining = deadline - time.monotonic()
        result = {'exit': 'timeout', 'stdout': '', 'stderr': ''}
        if remaining > 0:
            try:
                run = subprocess.run(
                    [binary, 'check', '--diagnostics=json', str(path)],
                    capture_output=True, timeout=min(90, remaining))
                result = {
                    'exit': run.returncode,
                    'stdout': run.stdout.decode(errors='replace').replace(str(repo), '<repo>'),
                    'stderr': run.stderr.decode(errors='replace').replace(str(repo), '<repo>'),
                }
            except subprocess.TimeoutExpired:
                pass
        return str(path.relative_to(repo)), result

    with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
        rows = dict(pool.map(capture, paths))
    pathlib.Path(sys.argv[2]).write_text(json.dumps(rows, ensure_ascii=False, indent=2))
    timed_out = sum(row['exit'] == 'timeout' for row in rows.values())
    print(json.dumps({'total': len(rows), 'timeout': timed_out,
                      'elapsed': time.monotonic() - started}))
    return 1 if timed_out else 0


if __name__ == '__main__':
    raise SystemExit(main())
