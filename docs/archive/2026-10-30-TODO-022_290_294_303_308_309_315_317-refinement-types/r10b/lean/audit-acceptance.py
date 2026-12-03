"""保存済み交換試料を全プログラムの受理入口で再実行し、入力と証明書を固定する。"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import time

BASE = '7917665f8dfb15ecde8c17570a1058f1636bacdb'
HERE = Path(__file__).resolve().parent
REPO = next(p for p in HERE.parents if (p / 'formal/lakefile.toml').is_file())
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--output', required=True)
parser.add_argument('--raw-dir', required=True)
parser.add_argument('--baseline')
parser.add_argument('--base', default=BASE, help='基準のLean受理言明の一覧を取るコミット')
parser.add_argument('--target', default='WORKTREE', help='実行する作業木、又は同じソースを持つコミット')
args = parser.parse_args()
BASE = subprocess.check_output(['git','rev-parse',args.base],cwd=REPO,text=True).strip()
if args.target != 'WORKTREE':
    target = subprocess.check_output(['git','rev-parse',args.target],cwd=REPO,text=True).strip()
    assert not subprocess.check_output(['git','diff',target,'--','formal'],cwd=REPO), 'target differs from compiled worktree'
    assert not subprocess.check_output(['git','ls-files','--others','--exclude-standard','--','formal'],cwd=REPO), 'untracked formal source'
else:
    target = 'WORKTREE'

def binary_freshness(binary, source_root):
    sources = [p for p in source_root.rglob('*.lean') if '.lake' not in p.parts]
    sources += [source_root / name for name in ['lakefile.toml', 'lake-manifest.json', 'lean-toolchain']
                if (source_root / name).exists()]
    latest = max(sources, key=lambda p: p.stat().st_mtime_ns)
    binary_time = binary.stat().st_mtime_ns
    if binary_time < latest.stat().st_mtime_ns:
        raise RuntimeError('surfaceCheck is older than source: ' + str(latest.relative_to(source_root)))
    return {'source_count': len(sources), 'latest_source': str(latest.relative_to(source_root)),
            'latest_source_mtime_ns': latest.stat().st_mtime_ns, 'binary_mtime_ns': binary_time}


freshness = binary_freshness(REPO / 'formal/.lake/build/bin/surfaceCheck', REPO / 'formal')
print('binary freshness: ' + json.dumps(freshness), flush=True)

raw = Path(args.raw_dir)
raw.mkdir(parents=True, exist_ok=True)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def canonical(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(',', ':')).encode()


rows = []
for corpus in sorted((REPO / 'formal/tests').rglob('corpus.json')):
    parent = corpus.parent
    files = [corpus, parent / 'builtins.json', parent / 'stdlib.json']
    # 欠けたsidecarも記録し、黙って試料を除外しない。
    hashes = {str(p.relative_to(REPO)): sha(p.read_bytes()) if p.exists() else None for p in files}
    inputs = json.loads(corpus.read_text()).get('inputs', [])
    for index, item in enumerate(inputs):
        report = raw / f'{parent.name}-{index}.json'
        log = raw / f'{parent.name}-{index}.log'
        command = [str(REPO / 'formal/.lake/build/bin/surfaceCheck'), *map(str, files),
                   item['group'], item['name'], str(report)]
        start = time.monotonic()
        with log.open('w') as output:
            process = subprocess.Popen(command, cwd=REPO, stdout=output, stderr=subprocess.STDOUT,
                                       start_new_session=True)
            try:
                code = process.wait(timeout=2400)
            except subprocess.TimeoutExpired:
                os.killpg(process.pid, signal.SIGTERM)
                try:
                    process.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    os.killpg(process.pid, signal.SIGKILL)
                    process.wait()
                raise RuntimeError(f'40分上限: {parent.name}/{index}')
        result = json.loads(report.read_text()) if report.exists() else None
        rows.append({'corpus': str(corpus.relative_to(REPO)), 'index': index,
                     'group': item['group'], 'name': item['name'], 'files': hashes,
                     'input_sha256': sha(canonical(item)),
                     'exit': code, 'accepted': code == 0 and result is not None and result['result']['ok'],
                     'result': result['result'] if result else None,
                     'diagnostic': None if result else log.read_text().strip(),
                     'wall_seconds': round(time.monotonic() - start, 3)})
        print(json.dumps({k: rows[-1][k] for k in ['corpus', 'index', 'exit', 'accepted', 'wall_seconds']}, ensure_ascii=False), flush=True)

# Leanの受理言明は引数を持つものもある。ソース全体のハッシュと入口を含む宣言を固定し、
# 同じ既定buildのカーネル検査で維持する。出現を有限個の成功入力と数えない。
lean = []
for path in sorted((REPO / 'formal').rglob('*.lean')):
    if '.lake' in path.parts:
        continue
    try:
        content = subprocess.check_output(['git', 'show', f'{BASE}:{path.relative_to(REPO)}'], cwd=REPO, stderr=subprocess.DEVNULL)
    except subprocess.CalledProcessError:
        content = b''
    if b'checkProgramAccepted' in content:
        lean.append({'path': str(path.relative_to(REPO)), 'sha256': sha(content),
                     'occurrences': content.count(b'checkProgramAccepted')})
output = {'base': BASE, 'target': target, 'binary_freshness': freshness, 'entrypoint': 'CheckAccept.checkProgramAccepted (whole program)',
          'corpora': rows, 'baseline_lean_source_inventory': lean,
          'accepted': sum(r['accepted'] for r in rows), 'total': len(rows)}
if args.baseline:
    previous = json.loads(Path(args.baseline).read_text())
    assert len(previous['corpora']) == len(rows)
    for before, after in zip(previous['corpora'], rows):
        for key in ['corpus', 'index', 'group', 'name', 'files', 'input_sha256']:
            assert before[key] == after[key], (key, before['corpus'])
        assert not before['accepted'] or after['accepted'], after
    output['lost_acceptance'] = 0
Path(args.output).write_text(json.dumps(output, ensure_ascii=False, indent=2) + '\n')
print(json.dumps({'total': output['total'], 'accepted': output['accepted'],
                  'lost_acceptance': output.get('lost_acceptance')}, ensure_ascii=False))
