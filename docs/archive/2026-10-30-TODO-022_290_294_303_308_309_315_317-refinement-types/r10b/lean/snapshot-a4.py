"""追跡済みの差と新規Leanファイルを同じ差分へ控える。gitを書き換えない。"""
from pathlib import Path
import subprocess
import argparse

HERE = Path(__file__).resolve().parent
REPO = next(p for p in HERE.parents if (p / 'formal/lakefile.toml').is_file())
BASE = '46c0795896c46e2cfd0bd59db26f806a125b7935'
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--base', default=BASE)
parser.add_argument('output', type=Path)
args = parser.parse_args()
BASE = args.base
output = args.output
with output.open('wb') as f:
    subprocess.run(['git', 'diff', BASE, '--', 'formal'], cwd=REPO, stdout=f, check=True)
    new = subprocess.check_output(['git', 'ls-files', '--others', '--exclude-standard', '--', 'formal'], cwd=REPO, text=True).splitlines()
    for path in new:
        r = subprocess.run(['git', 'diff', '--no-index', '--', '/dev/null', path], cwd=REPO, stdout=f)
        assert r.returncode == 1, path
print(f'{output.name}: {output.stat().st_size} bytes; new files={len(new)}')
