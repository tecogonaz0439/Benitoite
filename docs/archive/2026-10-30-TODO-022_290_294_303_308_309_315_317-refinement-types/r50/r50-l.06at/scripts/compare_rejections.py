"""R50-L.06at: 範囲の負例の照合（test_range_rejections.py の三入口）を二つの版の入口で走らせ、要約を比べる。

usage: compare_rejections.py <worktree-root> <exports> <out-dir> <label>=<bin-dir> ...
所要の秒数（`seconds`）だけを除いて要約を比べる。期待は台本の手書きの EXPECTATIONS であり、出力から作らない。
版ごとの出力先は新規でなければならない（既にあれば止める）。どれかの版が `passed` でないか、二版の要約が
食い違えば、終了 1 で終わる。
"""
import importlib.util
import json
import sys
import time
from pathlib import Path


def strip(value):
    if isinstance(value, dict):
        return {k: strip(v) for k, v in value.items() if k != 'seconds'}
    if isinstance(value, list):
        return [strip(v) for v in value]
    return value


def main(argv):
    root, exports, out = Path(argv[0]), Path(argv[1]), Path(argv[2])
    versions = [item.split('=', 1) for item in argv[3:]]
    if len(versions) < 2:
        raise SystemExit('need two versions to compare')
    # 同じラベルの要約は同じ鍵で上書きされ、比較から漏れるので拒む。
    if len({label for label, _ in versions}) != len(versions):
        raise SystemExit('duplicate version labels')
    for label, _ in versions:
        if (out/label).exists():
            raise SystemExit(f'output directory already exists: {out/label}')
    results = {}
    failures = []
    for label, bindir in versions:
        spec = importlib.util.spec_from_file_location(f'rejections_{label}', root/'formal/tests/test_range_rejections.py')
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        module.BIN = Path(bindir)
        start = time.monotonic()
        summary = module.run_rejections(exports, out/label)
        elapsed = time.monotonic()-start
        seconds = [o.get('seconds') for o in summary['outcomes'] if 'seconds' in o]
        print(json.dumps({'label': label, 'status': summary['status'], 'groups': summary['groups'],
                          'definitions': summary['definitions'], 'nonTopRanges': summary['nonTopRanges'],
                          'preparationRejected': summary['preparationRejected'],
                          'comparisons': {c: sum(o['comparison'] == c for o in summary['outcomes'])
                                          for c in ('required', 'typing', 'accepted', 'rust-rejects-lean-accepts')},
                          'elapsed': round(elapsed, 1),
                          'maxEntrySeconds': round(max(max(s.values()) for s in seconds), 3)}, ensure_ascii=False))
        if summary['status'] != 'passed':
            failures.append(f'{label}: status {summary["status"]}')
        results[label] = strip(summary)
    labels = list(results)
    for other in labels[1:]:
        same = results[labels[0]] == results[other]
        print(json.dumps({'same': same, 'pair': [labels[0], other]}))
        if not same:
            failures.append(f'{labels[0]} and {other} differ')
    print(json.dumps({'failures': failures}))
    raise SystemExit(1 if failures else 0)


if __name__ == '__main__':
    main(sys.argv[1:])
