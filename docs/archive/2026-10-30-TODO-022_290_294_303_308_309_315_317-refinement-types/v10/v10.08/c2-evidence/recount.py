#!/usr/bin/env python3
"""O112のGit原本を読み取り専用で再集計する。Rust・製品・外部コードは起動しない。"""
import argparse
import hashlib
import io
import json
import posixpath
import re
import subprocess
import tarfile
from pathlib import Path, PurePosixPath

CRATE = 'crates/benitoite/'
TESTDATA = CRATE + 'testdata'
TESTS = ['golden.rs', 'golden/differential.rs', 'package_command.rs', 'cli_process.rs',
         'test_command.rs', 'fmt_command.rs', 'declarations.rs', 'spec_examples.rs',
         'desugar_export/named.rs', 'desugar_export/interval.rs', 'doc_examples/mod.rs', 'reference_examples.rs',
         'skill_examples.rs', 'desugar_export.rs', 'coverage_export.rs']
SOURCES = ['src/pipeline.rs', 'src/modules/mod.rs', 'src/modules/load.rs', 'src/modules/package.rs',
           'src/cli/tools/doc_examples/mod.rs', 'src/cli/tools/doc_examples/input.rs',
           'src/cli/tools/formatter/mod.rs', 'src/cli/tools/args.rs']
DOCUMENTS = ['docs/reference/benitoite.md', 'docs/design/01-spec/01-04-types-basic.md',
             CRATE + 'skill/SKILL.md', CRATE + 'skill/references/idioms.md',
             CRATE + 'skill/references/common-mistakes.md', CRATE + 'skill/references/language-comparison.md']
DEPENDENCY = re.compile(r'(?m)^\s*dependency\s+([^\s]+)\s*\n(.*?)^\s*end dependency\b', re.S | re.M)


def fingerprint(content):
    return dict(bytes=len(content), sha256=hashlib.sha256(content).hexdigest(),
                git_blob_sha1=hashlib.sha1(b'blob ' + str(len(content)).encode() + b'\0' + content).hexdigest())


def snapshot(repo, commit):
    full = subprocess.check_output(['git', '--no-optional-locks', '-C', str(repo), 'rev-parse', commit + '^{commit}'], text=True).strip()
    tree = subprocess.check_output(['git', '--no-optional-locks', '-C', str(repo), 'rev-parse', full + '^{tree}'], text=True).strip()
    wanted = [TESTDATA, *[CRATE + 'tests/' + p for p in TESTS],
              *[CRATE + p for p in SOURCES], *DOCUMENTS]
    archive = subprocess.check_output(['git', '--no-optional-locks', '-C', str(repo), 'archive', full, '--', *wanted])
    with tarfile.open(fileobj=io.BytesIO(archive)) as stream:
        files = {member.name: stream.extractfile(member).read() for member in stream if member.isfile()}
    return full, tree, files


def document_examples(files):
    result = []
    for name in DOCUMENTS:
        text = files[name].decode()
        blocks, opened = [], None
        for line_no, line in enumerate(text.splitlines(), 1):
            fence = line.lstrip()
            if opened is not None:
                if fence == '```':
                    blocks.append(opened)
                    opened = None
                else:
                    opened['body'] += line + '\n'
            elif fence.startswith('```') and not fence.startswith('````'):
                opened = dict(info=fence[3:].strip(), line=line_no, body='')
        assert opened is None, 'unclosed source fence: ' + name
        fixtures, examples = [], []
        for block in blocks:
            if block['info'] == 'files':
                first, _, body = block['body'].partition('\n')
                assert first.startswith('name: ')
                fixtures.append(dict(path=first[6:], content=body, **fingerprint(body.encode())))
            elif block['info'] in ('benitoite', 'benitoite check', 'benitoite error', 'benitoite test'):
                source = block['body']
                root_setting = any(item['path'] == 'package.bnt' for item in fixtures)
                deps = dependencies(source, '.', '<entry>')
                examples.append(dict(line=block['line'], kind=block['info'], source=source,
                                     files=fixtures, root_package_file=root_setting,
                                     lexical_dependency_header=bool(deps), dependency_edges=deps,
                                     project_selection_candidate=root_setting or bool(deps),
                                     runtime_observed=False))
                fixtures = []
        assert not fixtures, 'files left without example: ' + name
        result.append(dict(document=name, **fingerprint(files[name]), example_count=len(examples),
                           project_selection_candidates=[x for x in examples if x['project_selection_candidate']],
                           selection_limit='dependencyの抽出は字句上の候補。現C1のRust実装はASTのHeaderItemを使うため、候補本文を別途読んで確認する。'))
    return result


def dependencies(text, root, declared_in):
    result = []
    for match in DEPENDENCY.finditer(text):
        path = re.search(r'(?m)^\s*path\s+"([^"\n]*)"', match[2])
        if path:
            result.append(dict(alias=match[1], literal_path=path[1],
                               dependency_root=posixpath.normpath(root + '/' + path[1]),
                               declared_in=declared_in))
    return result


def summarize(repo, commit):
    full, tree, files = snapshot(repo, commit)
    directories = set()
    for name in files:
        directories.update(str(p) for p in PurePosixPath(name).parents if str(p) != '.')
    children = {}
    for path in set(files) | directories:
        children.setdefault(posixpath.dirname(path), []).append(path)
    cases, pending = [], [TESTDATA]
    while pending:
        directory = pending.pop()
        for path in sorted(children.get(directory, [])):
            if path in directories:
                if path.endswith('.files'):
                    continue
                if path + '.mode' in files:
                    cases.append(path)
                else:
                    pending.append(path)
            elif path.endswith('.bnt'):
                cases.append(path)
    cases = sorted(cases)
    configs = {name: dict(path=name, **fingerprint(body), content=body.decode(), runner='golden::golden_suite',
                          owning_cases=[], dependency_cases=[], runtime_observed=False)
               for name, body in files.items() if name.startswith(TESTDATA + '/') and name.endswith('/package.bnt')}
    case_records = []
    for case in cases:
        is_project = case in directories
        stem = case if is_project else case[:-4]
        mode = files.get(stem + '.mode', b'').decode().strip()
        options = files.get(stem + '.options', b'').decode().splitlines()
        root = case if is_project else posixpath.dirname(case)
        entry = root + '/main.bnt' if is_project else case
        config = root + '/package.bnt'
        semantic = mode in ('run', 'check', 'test')
        record = dict(path=case, form='project' if is_project else 'single-file', mode=mode,
                      options=options, entry=entry, configured_root=root,
                      root_config=config if is_project and semantic and config in files else None,
                      expected_exit=files.get(stem + '.exit', b'').decode().strip(),
                      expected_diagnostics=files.get(stem + '.diag.json', b'').decode(),
                      dependency_edges=[], runtime_observed=False)
        for name, item in configs.items():
            if is_project and name.startswith(root + '/'):
                item['owning_cases'].append(dict(case=case, role='root' if name == config else 'contained',
                                                mode=mode, case_runs_semantic_command=semantic))
        if semantic and is_project:
            queue = [(entry, root), (config, root)]
            visited = set()
            while queue:
                source, source_root = queue.pop(0)
                if source in visited or source not in files:
                    continue
                visited.add(source)
                edges = dependencies(files[source].decode(), source_root, source)
                for edge in edges:
                    edge['settings_path'] = edge['dependency_root'] + '/package.bnt'
                    edge['settings_exists'] = edge['settings_path'] in files
                    record['dependency_edges'].append(edge)
                    if edge['settings_path'] in configs:
                        configs[edge['settings_path']]['dependency_cases'].append(dict(case=case, **edge))
                    queue.append((edge['settings_path'], edge['dependency_root']))
        if record['root_config'] or record['dependency_edges'] or any(x['case'] == case for y in configs.values() for x in y['owning_cases']):
            case_records.append(record)
    for item in configs.values():
        item['static_association_found'] = bool(item['owning_cases'] or item['dependency_cases'])
        item['association_limit'] = '本文のdependency/pathとgoldenの列挙規則から静的に候補を結ぶ。診断による早期停止や設定の実読取は観測していない。'
        item['language_lines'] = re.findall(r'(?m)^\s*language\s+.*$', item['content'])
        item['limits_blocks'] = re.findall(r'(?ms)^\s*limits\s*\n.*?^\s*end limits\b', item['content'])
        root_config = any(x['role'] == 'root' and x['case_runs_semantic_command'] for x in item['owning_cases'])
        item['static_roles'] = (['root_config'] if root_config else []) + (['dependency_path_target'] if item['dependency_cases'] else [])
        if not item['static_roles']:
            item['static_roles'] = ['contained_only_no_direct_dependency_path']
    sources = []
    for path in [*[CRATE + 'tests/' + name for name in TESTS], *[CRATE + name for name in SOURCES]]:
        if path in files:
            sources.append(dict(path=path, **fingerprint(files[path])))
    return dict(commit=full, tree=tree, package_file_count=len(configs),
                package_files=[configs[k] for k in sorted(configs)],
                golden_discovered_cases=len(cases), associated_golden_cases=case_records,
                source_files=sources, documents=document_examples(files), runtime_observed_package_files=0)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo', type=Path, required=True)
    parser.add_argument('--baseline', required=True)
    parser.add_argument('--candidate', required=True)
    parser.add_argument('--out', type=Path, required=True)
    args = parser.parse_args()
    before, after = (summarize(args.repo, ref) for ref in [args.baseline, args.candidate])
    a = {x['path']: x for x in before['package_files']}
    b = {x['path']: x for x in after['package_files']}
    delta = dict(added=sorted(b.keys() - a.keys()), removed=sorted(a.keys() - b.keys()),
                 same_bytes=sorted(k for k in a.keys() & b.keys() if a[k]['sha256'] == b[k]['sha256']),
                 changed_bytes=sorted(k for k in a.keys() & b.keys() if a[k]['sha256'] != b[k]['sha256']))
    result = dict(schema_version=1, method='Git archiveの生バイト。静的な入口/パスの対応であり、製品実行の観測ではない。',
                  baseline=before, candidate=after, delta=delta)
    # 上書きせず、新しい候補は新しい出力名へ記録する。
    with args.out.open('x') as stream:
        json.dump(result, stream, ensure_ascii=False, indent=2)
        stream.write('\n')


if __name__ == '__main__':
    main()
