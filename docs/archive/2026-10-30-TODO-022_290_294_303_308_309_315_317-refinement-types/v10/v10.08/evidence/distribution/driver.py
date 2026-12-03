#!/usr/bin/env python3
"""候補の通常CLIとソース導入CLIの版・埋込みSkillを一度ずつ観測する。Python 3.9対応。"""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys
import time

VERSION = '0.0.14'
CANDIDATE = '5beeec48237a76ea28af6f566c295c8745fdfbb5'
BUNDLE = 'crates/benitoite/src/cli/tools/skill/bundle.rs'


def digest(data):
    return hashlib.sha256(data).hexdigest()


def stamp():
    return datetime.datetime.now(datetime.timezone.utc).isoformat()


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def write_json(path, value):
    with path.open('x', encoding='utf-8') as stream:
        json.dump(value, stream, ensure_ascii=False, indent=2)
        stream.write('\n')


def valid_name(value):
    return isinstance(value, str) and bool(value) and '\\' not in value and ':' not in value and all(x not in ('', '.', '..') for x in value.split('/'))


def parse_object(data):
    # json.loads rejects trailing non-whitespace and multiple JSON objects.
    require(data.endswith(b'\n') and not data.endswith(b'\n\n'), 'JSONの末尾はLF一つを要する')
    def pairs(items):
        result = {}
        for key, value in items:
            require(key not in result, 'JSONの鍵が重複: '+key)
            result[key] = value
        return result
    def constant(value):
        raise ValueError('JSONの非有限定数: '+value)
    obj = json.loads(data.decode('utf-8'), object_pairs_hook=pairs, parse_constant=constant)
    require(isinstance(obj, dict), 'JSONの頂上がobjectでない')
    return obj


def metadata(name, data):
    return {'name': name, 'byteLength': len(data), 'contentHash': {'algorithm': 'sha256', 'value': digest(data)}}


def validate_metadata(actual, name, data):
    require(isinstance(actual, dict), name+': metadataがobjectでない')
    expected = metadata(name, data)
    for key, value in expected.items():
        require(actual.get(key) == value, name+': '+key+'が静的期待と異なる')


def validate_version(value, candidate, target=None):
    require(type(value.get('schemaVersion')) is int and value['schemaVersion'] == 1 and value.get('kind') == 'version', '版JSONの形式が異なる')
    require(value.get('name') == 'benitoite' and value.get('version') == VERSION, '製品名または版が異なる')
    build = value.get('build')
    require(isinstance(build, dict), 'buildがobjectでない')
    require(build.get('commit') == candidate, 'build.commitが候補と異なる、または不明')
    require(build.get('dirty') is None or build.get('dirty') is False, 'build.dirtyがtrueまたは不正')
    require(isinstance(build.get('target'), str) and bool(build['target']), 'targetが未取得')
    if target:
        require(build['target'] == target, 'targetが指定値と異なる')
    provenance = build.get('provenance')
    require(isinstance(provenance, dict), 'provenanceが未取得')
    require(provenance.get('commit') in ('git', 'environment'), 'commitの由来が不正')
    require(provenance.get('dirty') in ('environment', 'notCollected'), 'dirtyの由来が不正')
    require(isinstance(value.get('unicodeVersion'), str), 'Unicode版が未取得')
    formats = value.get('formats', {})
    for name in ('version', 'skillList', 'skillDocument'):
        require(formats.get(name) == [1], name+'の形式の版が異なる')
    return {'name': value['name'], 'version': value['version'], 'build': build}


def validate_list(value, documents, producer):
    require(type(value.get('schemaVersion')) is int and value['schemaVersion'] == 1 and value.get('kind') == 'skillList', 'Skill一覧JSONの形式が異なる')
    require(value.get('producer') == producer, 'Skill一覧のproducerが同じ実行ファイルの版JSONと異なる')
    rows = value.get('documents')
    require(isinstance(rows, list), 'documentsが配列でない')
    names = sorted(documents)
    require([row.get('name') for row in rows if isinstance(row, dict)] == names and len(rows) == len(names), '文書名の集合・辞書順・重複が静的期待と異なる')
    for row, name in zip(rows, names):
        validate_metadata(row, name, documents[name])


def validate_show(value, name, data, producer):
    require(type(value.get('schemaVersion')) is int and value['schemaVersion'] == 1 and value.get('kind') == 'skillDocument', name+': Skill本文JSONの形式が異なる')
    require(value.get('producer') == producer, name+': producerが同じ実行ファイルの版JSONと異なる')
    validate_metadata(value, name, data)
    require(isinstance(value.get('text'), str) and value['text'].encode('utf-8') == data, name+': textのUTF-8バイト列が静的期待と異なる')


def validate_install(project, documents):
    skill = project/'.agents/skills/benitoite'
    require(skill.is_dir() and not skill.is_symlink(), 'codexのSkillディレクトリがない、またはsymlink')
    found = {}
    for p in project.rglob('*'):
        require(not p.is_symlink(), '一時projectにsymlinkがある: '+str(p))
        if p.is_file():
            require(skill in p.parents, 'Skill外の余分なファイル: '+str(p))
            found[p.relative_to(skill).as_posix()] = p.read_bytes()
    require(set(found) == set(documents), '導入したファイル集合が静的期待と異なる')
    for name in documents:
        require(found[name] == documents[name], name+': 導入した本文が埋込み本文と異なる')
    return [metadata(name, found[name]) for name in sorted(found)]


class Recorder:
    def __init__(self, out, repo):
        self.out = out
        self.repo = repo
        self.commands = []
        self.checks = []

    def redacted(self, text):
        for source, replacement in sorted([(str(self.out), '<out>'), (str(self.repo), '<repo>'), (str(Path.home()), '<home>')], key=lambda x: -len(x[0])):
            text = text.replace(source, replacement)
        return text

    def call(self, label, argv, cwd, timeout, env=None):
        number = len(self.commands)+1
        folder = self.out/'commands'/('%04d'%number)
        folder.mkdir(parents=True)
        started = stamp()
        start = time.monotonic()
        status = None
        timed_out = False
        error = None
        stdout = b''
        stderr = b''
        try:
            result = subprocess.run([str(x) for x in argv], cwd=str(cwd), env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=timeout, check=False)
            status, stdout, stderr = result.returncode, result.stdout, result.stderr
        except subprocess.TimeoutExpired as exc:
            timed_out = True
            stdout, stderr = exc.stdout or b'', exc.stderr or b''
        except OSError as exc:
            error = str(exc)
        # Raw byte streams are the evidence for all content hashes; do not normalize documents.
        for name, data in [('stdout', stdout), ('stderr', stderr)]:
            (folder/(name+'.raw')).write_bytes(data)
            normalized = self.redacted(data.decode('utf-8', errors='replace'))
            (folder/(name+'.redacted.txt')).write_text(normalized, encoding='utf-8')
        entry = {'id': number, 'label': label, 'argv': [str(x) for x in argv], 'cwd': str(cwd),
                 'started': started, 'finished': stamp(), 'elapsed_seconds': time.monotonic()-start,
                 'returncode': status, 'timed_out': timed_out, 'error': error,
                 'stdout': {'path': str((folder/'stdout.raw').relative_to(self.out)), 'bytes': len(stdout), 'sha256': digest(stdout)},
                 'stderr': {'path': str((folder/'stderr.raw').relative_to(self.out)), 'bytes': len(stderr), 'sha256': digest(stderr)}}
        write_json(folder/'command.json', entry)
        self.commands.append(entry)
        return entry, stdout, stderr

    def check(self, label, function, *args):
        try:
            value = function(*args)
            self.checks.append({'label': label, 'ok': True})
            return value
        except (ValueError, KeyError, TypeError, UnicodeError, OSError) as exc:
            self.checks.append({'label': label, 'ok': False, 'reason': str(exc)})
            return None

    def cli(self, binary, label, args, cwd, timeout):
        entry, stdout, stderr = self.call(label, [binary]+args, cwd, timeout)
        require(entry['returncode'] == 0 and not entry['timed_out'], label+': 正常終了しない（command '+str(entry['id'])+'）')
        require(stderr == b'', label+': stderrが空でない（command '+str(entry['id'])+'）')
        return stdout


def load_inventory(path, repo, candidate):
    value = json.loads(path.read_text(encoding='utf-8'))
    require(value.get('candidate') == candidate and value.get('count') == 74, 'inventoryの候補または母数が異なる')
    require(value.get('missing_from_bundle') == [] and value.get('japanese_in_bundle') == [], 'inventoryの一覧漏れまたは日本語同梱')
    rows = value.get('documents', [])
    require(len(rows) == 74, 'inventoryは74行でない')
    documents = {}
    source_meta = []
    for row in rows:
        name, source = row['name'], row['source']
        require(valid_name(name) and name not in documents and valid_name(source), '不正または重複したinventory名')
        source_path = repo.joinpath(*PurePosixPath(source).parts)
        require(not source_path.is_symlink(), 'inventoryの入力がsymlink')
        data = source_path.read_bytes()
        require(len(data) == row['source_bytes'] and digest(data) == row['source_sha256'], source+': 元の指紋が異なる')
        rendered = data.replace(b'{{benitoite-version}}', VERSION.encode()) if name == 'SKILL.md' else data
        require(len(rendered) == row['rendered_bytes'] and digest(rendered) == row['rendered_sha256'], name+': 置換後の指紋が異なる')
        rendered.decode('utf-8')
        documents[name] = rendered
        source_meta.append({'path': source, 'bytes': len(data), 'sha256': digest(data)})
    bundle = (repo/BUNDLE).read_text(encoding='utf-8')
    bundle_names = re.findall(r'path: "([^"]+)"', bundle)
    require(len(bundle_names) == 74 and set(bundle_names) == set(documents), 'bundle.rsとinventoryの論理名が異なる')
    require({'LICENSE-MIT','LICENSE-APACHE','SKILL.md'} <= set(documents), '許諾文またはSkillが欠落')
    return documents, source_meta


def observe(rec, label, binary, documents, candidate, target, timeout):
    before = binary.read_bytes()
    result = {'binary': str(binary), 'bytes': len(before), 'sha256': digest(before)}
    folder = rec.out/label
    folder.mkdir()
    raw_version = rec.cli(binary, label+'/version-json', ['--version=json'], rec.out, timeout)
    version = parse_object(raw_version)
    producer = validate_version(version, candidate, target)
    result['version'] = version
    text = rec.cli(binary, label+'/version-text', ['--version'], rec.out, timeout)
    require(text == ('benitoite '+VERSION+'\nUnicode '+version['unicodeVersion']+'\n').encode(), label+': 版textとJSONが異なる')
    names = sorted(documents)
    text_list = rec.cli(binary, label+'/list-text', ['skill','list'], rec.out, timeout)
    require(text_list == ''.join(n+'\n' for n in names).encode(), label+': 通常のSkill一覧の集合・辞書順・LFが異なる')
    json_list = parse_object(rec.cli(binary, label+'/list-json', ['skill','list','--format=json'], rec.out, timeout))
    validate_list(json_list, documents, producer)
    for number, name in enumerate(names, 1):
        def text_case():
            data = rec.cli(binary, label+'/show-text/'+name, ['skill','show',name], rec.out, timeout)
            require(data == documents[name], name+': 通常のshow本文が異なる（改行も比較）')
        rec.check(label+'/show-text/'+name, text_case)
        def json_case():
            value = parse_object(rec.cli(binary, label+'/show-json/'+name, ['skill','show','--format=json',name], rec.out, timeout))
            validate_show(value, name, documents[name], producer)
        rec.check(label+'/show-json/'+name, json_case)
    project = folder/'empty-project'
    project.mkdir()
    require(not list(project.iterdir()), '導入前projectが空でない')
    install_output = rec.cli(binary, label+'/skill-install', ['skill','install','--project','--agent','codex'], project, timeout)
    destination = project/'.agents/skills/benitoite'
    require(install_output == ('installed '+str(destination)+'\n').encode(), label+': Skill導入先の表示が異なる')
    result['installed_documents'] = validate_install(project, documents)
    result['producer'] = producer
    result['binary_unchanged_after_queries'] = digest(binary.read_bytes()) == result['sha256']
    require(result['binary_unchanged_after_queries'], label+': 実行中にbinaryの指紋が変わった')
    write_json(folder/'observed.json', result)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo', type=Path, required=True)
    parser.add_argument('--binary', type=Path, required=True, help='既に別機で作った通常の最適化CLI')
    parser.add_argument('--inventory', type=Path, required=True)
    parser.add_argument('--out', type=Path, required=True, help='存在しない新規ディレクトリ。repo外を指定')
    parser.add_argument('--candidate', default=CANDIDATE)
    parser.add_argument('--target', help='期待するCargo target。省略時は通常CLIの値をsource installと比較')
    parser.add_argument('--build-record', type=Path, help='通常CLIのビルド記録。feature/profileは版JSONには存在しないため別添')
    parser.add_argument('--cargo', default='cargo')
    parser.add_argument('--install-target-dir', type=Path, help='導入ビルドのCargo出力先。省略時はrepo/target。fresh prefixとbuild cacheは区別する')
    parser.add_argument('--command-timeout', type=int, default=60)
    parser.add_argument('--install-timeout', type=int, default=7200)
    args = parser.parse_args()
    repo, binary, inventory = args.repo.resolve(), args.binary.resolve(), args.inventory.resolve()
    out = args.out.absolute()
    require(re.fullmatch(r'[0-9a-f]{40}', args.candidate) is not None, 'candidateは完全な40桁のIDを要する')
    require(repo.is_dir() and binary.is_file() and os.access(str(binary), os.X_OK) and inventory.is_file(), 'repo/binary/inventoryが不正')
    require(repo != out.resolve() and repo not in out.resolve().parents, 'outは清浄なrepoの外を指定する')
    require(args.command_timeout > 0 and args.install_timeout > 0, 'timeoutは正値を要する')
    # mkdir fails if out already exists, including a dangling symlink; never resume/overwrite.
    out.mkdir(parents=True, exist_ok=False)
    out = out.resolve()
    rec = Recorder(out, repo)
    summary = {'schemaVersion': 1, 'candidate': args.candidate, 'started': stamp(), 'status': 'failed',
               'feature_verification': {'version_json_exposes_cargo_features': False,
                   'ordinary_binary': '別添のビルド記録で確認する。版JSONからは推測しない',
                   'source_install_requested': ['gc-mark-sweep'], 'profile_source_install': 'cargo install既定のrelease'},
               'build_identity_note': '各CLIのSkill producerは自身の版JSONと完全一致を要する。二CLI間のcommit/target/版/形式/文書は比較し、dirty/provenanceの収集法の差は別記する。'}
    try:
        (out/'inventory.json').write_bytes(inventory.read_bytes())
        (out/'driver.py').write_bytes(Path(__file__).read_bytes())
        if args.build_record:
            build_record = args.build_record.read_bytes()
            (out/'ordinary-build-record.raw').write_bytes(build_record)
            summary['ordinary_build_record'] = {'path':'ordinary-build-record.raw','bytes':len(build_record),'sha256':digest(build_record),'feature_and_profile_review':'attached; interpretation belongs to the acceptance record'}
        else:
            summary['ordinary_build_record'] = {'path':None,'feature_and_profile_review':'unverified; no build record attached'}
        for key, command in [('head',['git','-C',str(repo),'rev-parse','HEAD']), ('tree',['git','-C',str(repo),'rev-parse','HEAD^{tree}']), ('status',['git','--no-optional-locks','-C',str(repo),'status','--porcelain=v1','--untracked-files=all'])]:
            entry, stdout, _ = rec.call('repo-before/'+key, command, out, args.command_timeout)
            require(entry['returncode'] == 0, '候補の'+key+'を取得できない')
            summary['repo_'+key] = stdout.decode().strip()
        require(summary['repo_head'] == args.candidate and summary['repo_status'] == '', '候補のHEADが異なる、または清浄でない')
        documents, sources = load_inventory(inventory, repo, args.candidate)
        summary['source_fingerprints'] = sources
        summary['inventory_sha256'] = digest(inventory.read_bytes())
        manifest = (repo/'crates/benitoite/Cargo.toml').read_text()
        require(re.search(r'^version = "0\.0\.14"$', manifest, re.M) is not None, 'Cargo製品版が異なる')
        require(re.search(r'^default = \["gc-mark-sweep"\]$', manifest, re.M) is not None, 'Cargo既定featureが静的期待と異なる')
        summary['manifest_sha256'] = digest(manifest.encode())
        summary['lock_sha256_before'] = digest((repo/'Cargo.lock').read_bytes())
        summary['ordinary'] = rec.check('ordinary-complete', observe, rec, 'ordinary', binary, documents, args.candidate, args.target, args.command_timeout)
        prefix = out/'source-prefix'
        require(not prefix.exists(), 'source導入先が既にある')
        env = dict(os.environ)
        # Verify stock source-build collection instead of inheriting an unrelated stamped commit.
        removed = [key for key in ('BENITOITE_BUILD_COMMIT','BENITOITE_BUILD_DIRTY') if key in env]
        for key in ('BENITOITE_BUILD_COMMIT','BENITOITE_BUILD_DIRTY'):
            env.pop(key, None)
        target_dir = (args.install_target_dir or repo/'target').resolve()
        env['CARGO_TARGET_DIR'] = str(target_dir)
        summary['cargo_environment_changes'] = {'removed': removed, 'set': {'CARGO_TARGET_DIR': str(target_dir)}}
        entry, _, _ = rec.call('cargo-version', [args.cargo,'--version','--verbose'], repo, args.command_timeout, env)
        require(entry['returncode'] == 0, 'cargoの実版を取得できない')
        install, _, _ = rec.call('cargo-install', [args.cargo,'install','--locked','--path','crates/benitoite','--root',prefix], repo, args.install_timeout, env)
        summary['cargo_install_command_id'] = install['id']
        require(install['returncode'] == 0 and not install['timed_out'], 'cargo installが成功しない')
        installed_binary = prefix/'bin/benitoite'
        expected_target = args.target or ((summary.get('ordinary') or {}).get('version') or {}).get('build',{}).get('target')
        summary['source_install'] = rec.check('source-install-complete', observe, rec, 'source-install', installed_binary, documents, args.candidate, expected_target, args.command_timeout)
        left, right = summary.get('ordinary'), summary.get('source_install')
        if left and right:
            def pair_check():
                for key in ('name','version','unicodeVersion','displayWidthUnicodeVersion','formats','loaderEnvironment'):
                    require(left['version'].get(key) == right['version'].get(key), '二つのCLIの'+key+'が異なる')
                require(left['producer']['build']['commit'] == right['producer']['build']['commit'], '二つのcommitが異なる')
                require(left['producer']['build']['target'] == right['producer']['build']['target'], '二つのtargetが異なる')
                require(left['installed_documents'] == right['installed_documents'], '双方が導入したSkill本文が異なる')
            rec.check('two-binaries-contract', pair_check)
            summary['producer_build_difference'] = {key: {'ordinary':left['producer']['build'].get(key), 'source_install':right['producer']['build'].get(key)} for key in ('dirty','provenance') if left['producer']['build'].get(key) != right['producer']['build'].get(key)}
            summary['binary_sha256_equal'] = left['sha256'] == right['sha256']
            summary['binary_hash_note'] = '別のbuild経路なのでbinaryの同一SHAは要求しない。双方のSHAは個別に保存する。'
        summary['lock_sha256_after'] = digest((repo/'Cargo.lock').read_bytes())
        require(summary['lock_sha256_before'] == summary['lock_sha256_after'], '導入でlockが変わった')
        entry, stdout, _ = rec.call('repo-after/status', ['git','--no-optional-locks','-C',str(repo),'status','--porcelain=v1','--untracked-files=all'], out, args.command_timeout)
        require(entry['returncode'] == 0 and stdout == b'', '実行後のrepoが清浄でない')
        summary['status'] = 'passed' if left and right and all(row['ok'] for row in rec.checks) else 'failed'
    except (ValueError, KeyError, TypeError, UnicodeError, OSError, json.JSONDecodeError) as exc:
        summary['fatal'] = str(exc)
    finally:
        summary['finished'] = stamp()
        summary['acceptance_scope_note'] = 'statusはこの台本の実測照合の結果。通常CLIのCargo feature/profileは外部のビルド記録との照合を要し、版JSONの返値だけで確認済みにしない。'
        summary['checks'] = rec.checks
        summary['commands'] = rec.commands
        write_json(out/'summary.json', summary)
        normalized = json.loads(rec.redacted(json.dumps(summary, ensure_ascii=False)))
        normalized['path_redaction'] = {'applied':True, 'placeholders':['<repo>','<out>','<home>'], 'raw_files':'command streams are unchanged; raw byte hashes describe originals'}
        write_json(out/'summary.redacted.json', normalized)
        print('配布確認: '+summary['status']+'; '+str(out/'summary.json'), flush=True)
    return 0 if summary['status'] == 'passed' else 1


if __name__ == '__main__':
    sys.exit(main())
