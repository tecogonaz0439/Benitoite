#!/usr/bin/env python3
"""固定候補の静的照合と既存 release 勧告記録の再読。ビルドはしない。"""
from pathlib import Path
import datetime
import hashlib
import json
import re
import subprocess
import sys

ROOT = Path(sys.argv[1]).resolve()
OUT = Path(__file__).resolve().parent
C = '5beeec48237a76ea28af6f566c295c8745fdfbb5'
D = 'docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types'
RAW = Path(sys.argv[2]).resolve()

def git(*args):
    return subprocess.check_output(['git', '-C', str(ROOT), *args])

def blob(path):
    return git('show', C + ':' + path)

def sha(data):
    return hashlib.sha256(data).hexdigest()

def redact(text):
    return text.replace(str(ROOT), '<repo>').replace(str(Path.home()), '<home>').replace('/private/tmp/', '<tmp>/')

def write(name, data):
    (OUT/name).write_text(json.dumps(data, ensure_ascii=False, indent=2) + '\n')

started = datetime.datetime.now(datetime.timezone.utc).isoformat()
paths = git('ls-tree', '-r', '--name-only', C).decode().splitlines()
inputs = ['Cargo.toml', 'crates/benitoite/Cargo.toml', 'Cargo.lock', 'fuzz/Cargo.toml', 'fuzz/Cargo.lock', 'deny.toml', 'rust-toolchain.toml', 'formal/lean-toolchain', 'CHANGELOG.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'docs/reference/install.md', 'docs/reference/benitoite.md', 'docs/ja/reference/install.md', 'docs/ja/reference/benitoite.md', 'docs/design/05-platform/05-01-distribution.md', 'crates/benitoite/src/cli/tools/skill/bundle.rs', 'crates/benitoite/src/external/mod.rs', 'crates/benitoite/src/external/typed.rs']
fingerprints = {p: {'bytes': len(blob(p)), 'sha256': sha(blob(p)), 'blob': git('rev-parse', C+':'+p).decode().strip()} for p in inputs}
release = json.loads((RAW/'report.json').read_text())
change = json.loads(blob(D+'/advisories/v10/change/report.json'))
check = []
for t in release['targets']:
    old = next(x for x in change['targets'] if x['name'] == t['name'])
    text = (RAW/t['raw']['stderr']).read_text()
    records = [json.loads(line) for line in text.splitlines() if line.strip()]
    ids = sorted(set(re.findall(r'RUSTSEC-\d{4}-\d{4}', text)))
    check.append({'name': t['name'], 'state': t['state'], 'count': t['count'], 'ids': t['ids'], 'raw_json_records': len(records), 'raw_ids': ids,
                  'raw_ids_equal_report': ids == t['ids'], 'count_equal_ids': t['count'] == len(t['ids']),
                  'lock_equal_candidate': t['lock_sha256'] == fingerprints[t['lock']]['sha256'],
                  'lock_unchanged_during_run': t['lock_sha256'] == t['lock_sha256_after'],
                  'ids_added_since_change': sorted(set(t['ids'])-set(old['ids'])),
                  'ids_removed_since_change': sorted(set(old['ids'])-set(t['ids'])),
                  'raw_exit': t['raw']['exit'], 'databases': t['databases']})
out_raw = OUT/'advisories-release'
out_raw.mkdir(exist_ok=True)
copied = []
for p in sorted(RAW.iterdir()) + [RAW.parent/'advisories.log']:
    if p.is_file():
        data = redact(p.read_text()).encode()
        name = 'check-local.log' if p.name == 'advisories.log' else p.name
        (out_raw/name).write_bytes(data)
        copied.append({'name': name, 'bytes': len(data), 'sha256': sha(data), 'changed_by_redaction': data != p.read_bytes()})
bundle_path = 'crates/benitoite/src/cli/tools/skill/bundle.rs'
bundle = blob(bundle_path).decode()
entries = re.findall(r'path: "([^"]+)",\s*text: include_str!\("([^"]+)"\)', bundle)
skill_paths = sorted(p.removeprefix('crates/benitoite/skill/') for p in paths if p.startswith('crates/benitoite/skill/'))
inventory = []
for logical, include in entries:
    # include_str paths are relative to bundle.rs; normalize without the working tree.
    import posixpath
    p = posixpath.normpath(posixpath.join(posixpath.dirname(bundle_path), include))
    b = blob(p)
    rendered = b.replace(b'{{benitoite-version}}', b'0.0.14')
    inventory.append({'name': logical, 'source': p, 'source_bytes': len(b), 'source_sha256': sha(b), 'rendered_bytes': len(rendered), 'rendered_sha256': sha(rendered)})
write('skill-inventory.json', {'candidate': C, 'bundle': bundle_path, 'count': len(inventory), 'documents': inventory,
    'missing_from_bundle': sorted(set(skill_paths)-{a[0] for a in entries}),
    'extra_in_bundle': sorted({a[0] for a in entries}-set(skill_paths)),
    'japanese_in_bundle': [x for x in inventory if '/ja/' in x['source']]})
translations = []
for p in paths:
    if not p.startswith('docs/ja/design/') or not p.endswith('.md'):
        continue
    en = p.replace('docs/ja/design/', 'docs/design/', 1)
    if en not in paths:
        continue
    text = blob(p).decode()
    hashes = re.findall(r'\b[0-9a-f]{40}\b', text[:1800])
    actual = git('rev-parse', C+':'+en).decode().strip()
    heading = lambda s: [len(x.group(1)) for x in re.finditer(r'^(#{1,6}) ', s, re.M)]
    translations.append({'ja': p, 'en': en, 'expected_blob': actual, 'recorded_hashes': hashes,
                         'hash_matches': actual in hashes, 'heading_levels_match': heading(text) == heading(blob(en).decode())})
write('translation-check.json', {'candidate': C, 'chapters': translations})
locks = {}
for p in ['Cargo.lock','fuzz/Cargo.lock']:
    packages = [{k: re.search(r'^'+k+r' = "([^"]+)"', b, re.M).group(1) for k in ('name','version')} for b in blob(p).decode().split('[[package]]')[1:]]
    locks[p] = [x for x in packages if x['name'] in {'benitoite','rustix','wasmtime','wasmtime-wasi','wasmtime-wasi-http'}]
write('static-evidence.json', {'started': started, 'finished': datetime.datetime.now(datetime.timezone.utc).isoformat(),
    'candidate': C, 'tree': git('rev-parse', C+'^{tree}').decode().strip(),
    'observed_head': git('rev-parse', 'HEAD').decode().strip(),
    'observed_status': redact(git('status','--short').decode()),
    'commands': ['git show <candidate>:<path>', 'git ls-tree -r --name-only <candidate>', 'git rev-parse <candidate>:<path>', 'git status --short'],
    'input_fingerprints': fingerprints, 'locks': locks, 'advisories_validation': check,
    'config_matches_candidate': release['config_sha256'] == fingerprints['deny.toml']['sha256'],
    'config_copy_matches_candidate': sha((RAW/'deny.original.toml').read_bytes()) == fingerprints['deny.toml']['sha256'],
    'copied_evidence': copied,
    'notes': ['検査対象は指定候補のGit blobで固定した。作業木HEADは並行作業で進んでいる。', 'ビルド・テスト・SSH・Gitへの書き込みは実行していない。', '入力ハッシュは置換前の実際のバイト列の値である。', '勧告の実行記録自身に対象コミット欄がないので、候補との結び付けはlock/設定/manifestの静的照合と取りまとめの実行記録による。']})
print(json.dumps({'advisories': check, 'bundle_count': len(inventory), 'translation_chapters': len(translations), 'translation_issues': [x for x in translations if not x['hash_matches'] or not x['heading_levels_match']]},ensure_ascii=False,indent=2))
