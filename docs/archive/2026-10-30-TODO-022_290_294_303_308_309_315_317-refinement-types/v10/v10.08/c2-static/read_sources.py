"""指定した候補の Git オブジェクトから、配布文書と同梱物の静的な読解の入力を再現する。"""
import argparse
import hashlib
import json
from pathlib import Path
import posixpath
import re
import subprocess


C = '5beeec48237a76ea28af6f566c295c8745fdfbb5'
C2 = '402196448c447c2a952fa4c4cf8ba919f45cec18'
LEGACY = 'v0.0.13'
DOC = 'docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types'
BUNDLE = 'crates/benitoite/src/cli/tools/skill/bundle.rs'


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main(repo):
    def git(*args):
        return subprocess.check_output(['git', '--no-optional-locks', '-C', str(repo), *args])

    def lookup(ref, path):
        return git('rev-parse', ref + ':' + path).decode().strip()

    def pin(ref, path):
        oid = lookup(ref, path)
        data = git('cat-file', 'blob', oid)
        return {'blob': oid, 'bytes': len(data), 'sha256': sha(data)}

    def content(ref, path):
        return git('cat-file', 'blob', ref + ':' + path)

    fixed = json.loads(content(C2, DOC + '/v10/v10.08/static/static-evidence.json'))
    inputs = {}
    for path, old in fixed['input_fingerprints'].items():
        if old != pin(C, path):
            raise ValueError('候補 C の静的原記録と異なる ' + path)
        now = pin(C2, path)
        inputs[path] = {'C': old, 'C2': now, 'identical': old == now}
    other = {path: pin(C2, path) for path in ['README.md', 'docs/design/06-tooling/06-09-packages.md',
             'docs/ja/design/06-tooling/06-09-packages.md', 'crates/benitoite/src/modules/package.rs',
             'crates/benitoite/src/modules/text.rs', 'crates/benitoite/src/cli/mod.rs']}

    ref_dir = 'crates/benitoite/skill/'
    listed = {p[len(ref_dir):] for p in git('ls-tree', '-r', '--name-only', C2, '--', ref_dir).decode().splitlines()}
    documents = []
    entries = re.findall(r'path: "([^"]+)",\s*text: include_str!\("([^"]+)"\)', content(C2, BUNDLE).decode())
    for name, include in entries:
        path = posixpath.normpath(posixpath.join(posixpath.dirname(BUNDLE), include))
        raw = content(C2, path)
        rendered = raw.replace(b'{{benitoite-version}}', b'0.0.14')
        documents.append({'name': name, 'source': path, 'source_bytes': len(raw), 'source_sha256': sha(raw),
                          'rendered_bytes': len(rendered), 'rendered_sha256': sha(rendered)})
    names = {doc['name'] for doc in documents}
    old_docs = json.loads(content(C2, DOC + '/v10/v10.08/static/skill-inventory.json'))['documents']
    uninstall = {}
    for path, heading in [('docs/reference/install.md', '## Uninstall'), ('docs/ja/reference/install.md', '## アンインストール')]:
        history = {}
        for ref in [LEGACY, C2]:
            data = content(ref, path).decode()
            section = re.search('^' + re.escape(heading) + r'\n.*?(?=^## |\Z)', data, re.M | re.S)
            if not section:
                raise ValueError('削除手順の見出し ' + path)
            command = re.search(r'^```sh\n(.*?)^```', section[0], re.M | re.S)
            if not command:
                raise ValueError('削除手順のコマンド ' + path)
            history[ref] = {'revision': git('rev-parse', ref + '^{commit}').decode().strip(),
                            'sectionSha256': sha(section[0].encode()), 'commandSha256': sha(command[1].encode()),
                            'sourceInstall': 'cargo install --locked --path crates/benitoite' in data,
                            'cargoBin': '~/.cargo/bin' in data, 'uninstallLocalBin': 'rm ~/.local/bin/benitoite' in section[0]}
        uninstall[path] = history
    return {'candidate': C2, 'tree': git('rev-parse', C2 + '^{tree}').decode().strip(), 'priorStaticCandidate': C,
            'inputs': inputs, 'additionalInputs': other, 'documents': documents, 'documentsIdenticalToPriorStaticInventory': documents == old_docs,
            'bundleNames': len(names), 'skillSourceFiles': len(listed), 'missingInBundle': sorted(listed - names),
            'extraInBundle': sorted(names - listed), 'uninstall': uninstall}


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('repository', type=Path)
    p.add_argument('output', type=Path)
    args = p.parse_args()
    result = main(args.repository)
    with args.output.open('x') as stream:
        json.dump(result, stream, indent=2, ensure_ascii=False)
        stream.write('\n')
