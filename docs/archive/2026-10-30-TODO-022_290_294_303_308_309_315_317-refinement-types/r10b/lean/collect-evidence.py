"""生ログの大きさ・ハッシュ・終了行と、控えのハッシュを保存する。"""
import argparse
import hashlib
import json
from pathlib import Path
import re

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--checkpoint-dir', required=True)
parser.add_argument('--output', required=True)
args = parser.parse_args()
root = Path(args.checkpoint_dir)
records = []
for path in sorted(root.glob('A1-*.log')):
    data = path.read_bytes()
    text = data.decode(errors='replace')
    lines = text.splitlines()
    measurements = [json.loads(line[len('A1_MEASUREMENT '):]) for line in lines
                    if line.startswith('A1_MEASUREMENT ')]
    records.append({'name': path.name, 'bytes': len(data),
                    'sha256': hashlib.sha256(data).hexdigest(),
                    'error_lines': sum(bool(re.search(r'\berror:', line)) for line in lines),
                    'warning_lines': sum(bool(re.search(r'\bwarning:', line)) for line in lines),
                    'hole_warning_lines': [line for line in lines if 'warning:' in line and 'sorry' in line],
                    'completion_lines': [line for line in lines if line.startswith('Build completed successfully')
                                         or line.startswith('error: build failed')],
                    'measurement': measurements[-1] if measurements else None})
patches = []
for path in sorted(root.glob('A1-[0-9][0-9].patch')):
    data = path.read_bytes()
    patches.append({'name': path.name, 'bytes': len(data), 'sha256': hashlib.sha256(data).hexdigest()})
output = {'base': '7917665f8dfb15ecde8c17570a1058f1636bacdb',
          'logs': records, 'patches': patches}
Path(args.output).write_text(json.dumps(output, ensure_ascii=False, indent=2) + '\n')
print(f'ログ: {len(records)}、控え: {len(patches)}')
