"""配布検査の公開用コピーをまとめ、全メンバーの名前・バイト数・SHA-256 を索引と照合する。"""
import argparse
from collections import Counter
import gzip
import hashlib
import io
import json
from pathlib import Path, PurePosixPath
import shutil
import tarfile


DIRECT = (
    'evidence/release/summary.redacted.json',
    'evidence/release/distribution/summary.redacted.json',
    'evidence/release/ordinary-build.redacted.json',
)
TOP = ('distribution-check.json', 'cli-raw-check.json', 'redaction.json', 'handoff-pins.json')


def require(expression, message):
    if not expression:
        raise ValueError(message)


def pin(data):
    return {'bytes': len(data), 'sha256': hashlib.sha256(data).hexdigest()}


def index(data):
    source = json.loads(data)
    require(source['candidate'] == 'b34f502269fa717c98150c05cc792f2a10e42012'
            and source['tree'] == '498a7086df56c14e50801f92925781d4a398b79f', '候補の完全 ID')
    files = {}
    counts = Counter()
    for row in source['files']:
        counts[row['disposition']] += 1
        name = row['published_path']
        if name is None:
            require(row['disposition'] == 'fingerprint-only' and row['published'] is None, '指紋だけの資料')
            continue
        path = PurePosixPath(name)
        require(path.as_posix() == name and path.parts[0] == 'evidence' and '..' not in path.parts
                and not path.is_absolute() and name not in files, '索引のパス ' + name)
        require(row['redacted'] is (row['original'] != row['published']), '公開変換後の指紋 ' + name)
        files[name] = row['published']
    require(len(files) == 6347 and counts['fingerprint-only'] == 4, '採取原本と公開用の保存件数')
    return files, counts


def compress(name, data):
    with name.open('xb') as raw, gzip.GzipFile(filename='', fileobj=raw, mode='wb', mtime=0) as archive:
        archive.write(data)


def pack(source, destination):
    raw = (source / 'evidence-index.json').read_bytes()
    files, counts = index(raw)
    require({p.relative_to(source).as_posix() for p in (source / 'evidence').rglob('*') if p.is_file()} == set(files), '原公開用コピーの全ファイル集合')
    destination.mkdir(parents=True)
    compress(destination / 'evidence-index.json.gz', raw)
    output = destination / 'evidence.tar.gz'
    with output.open('xb') as stream, gzip.GzipFile(filename='', fileobj=stream, mode='wb', mtime=0) as gz, tarfile.open(fileobj=gz, mode='w|') as tar:
        for name in sorted(files):
            data = (source / name).read_bytes()
            require(pin(data) == files[name], name)
            info = tarfile.TarInfo(name)
            info.size = len(data)
            info.mode = 0o644
            tar.addfile(info, io.BytesIO(data))
    for name in (*TOP, *DIRECT):
        target = destination / name
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source / name, target)
    article = (source / 'results.md').read_text().replace('(evidence-index.json)', '(evidence-index.json.gz)')
    article += ('\n[公開用コピーの圧縮ファイル](evidence.tar.gz)には、索引の published_path を名前として 6,347 ファイルを格納した。'
                '4 件は原本のバイト数と SHA-256 を索引に記した。'
                '[配布親コマンドの記録](evidence/release/summary.redacted.json)・[導入した二実体の検査](evidence/release/distribution/summary.redacted.json)・'
                '[通常実体の採用記録](evidence/release/ordinary-build.redacted.json)は個別にも読める。'
                '全メンバーと個別の写しを[再読用の台本](verify_archive.py)で照合した。'
                'このディレクトリで `python3 -B verify_archive.py verify .` を実行すると、[圧縮ファイルと索引の指紋](archive-info.json)から同じ検査を行える。\n')
    (destination / 'results.md').write_text(article)
    shutil.copyfile(Path(__file__), destination / 'verify_archive.py')
    info = {'candidate':json.loads(raw)['candidate'],'indexUncompressed':pin(raw),'indexCompressed':pin((destination/'evidence-index.json.gz').read_bytes()),
            'archive':pin(output.read_bytes()),'members':len(files),'dispositions':dict(counts),'directCopies':list(DIRECT)}
    (destination / 'archive-info.json').write_text(json.dumps(info,ensure_ascii=False,indent=2)+'\n')
    verify(destination)


def verify(directory):
    info = json.loads((directory / 'archive-info.json').read_bytes())
    compressed = (directory / 'evidence-index.json.gz').read_bytes()
    raw = gzip.decompress(compressed)
    require(pin(compressed) == info['indexCompressed'] and pin(raw) == info['indexUncompressed'], '圧縮前後の索引')
    files, counts = index(raw)
    require(dict(counts) == info['dispositions'] and list(DIRECT) == info['directCopies'], '資料の内訳')
    archive = directory / 'evidence.tar.gz'
    require(pin(archive.read_bytes()) == info['archive'], '圧縮ファイル')
    seen = set()
    with tarfile.open(archive, 'r|gz') as tar:
        for item in tar:
            require(item.isfile() and item.name in files and item.name not in seen, '通常ファイルと名前')
            with tar.extractfile(item) as stream:
                require(pin(stream.read()) == files[item.name], item.name)
            seen.add(item.name)
    require(set(files) == seen and len(seen) == info['members'], '全ファイルの集合')
    for name in DIRECT:
        require(pin((directory / name).read_bytes()) == files[name], name)
    print(f'{len(seen)} ファイル、指紋だけの資料 {counts["fingerprint-only"]} 件、個別の写し {len(DIRECT)} 件が一致した。')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='action', required=True)
    make = commands.add_parser('pack')
    make.add_argument('source', type=Path)
    make.add_argument('destination', type=Path)
    check = commands.add_parser('verify')
    check.add_argument('directory', type=Path)
    args = parser.parse_args()
    if args.action == 'pack':
        pack(args.source, args.destination)
    else:
        verify(args.directory)
