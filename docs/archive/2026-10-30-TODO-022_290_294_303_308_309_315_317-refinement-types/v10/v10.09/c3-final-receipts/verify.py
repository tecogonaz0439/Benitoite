"""旧版との二つの比較結果と、実行中に確定した原記録の指紋および終了値を照合する。"""
from collections import Counter
import gzip
import hashlib
import json
from pathlib import Path


def require(condition, subject):
    if not condition:
        raise ValueError(subject)


def pin(data):
    return {'bytes': len(data), 'sha256': hashlib.sha256(data).hexdigest()}


def load(folder, name):
    return json.loads((folder / name).read_bytes())


def main():
    folder = Path(__file__).resolve().parent
    manifest = load(folder, 'manifest.json')
    records = manifest['files']
    require(len(records) == len({r['path'] for r in records}), '目録のファイルの重複')
    require({p.name for p in folder.iterdir() if p.is_file()} == {'manifest.json', *(r['path'] for r in records)}, '目録の対象')
    for record in records:
        name = record['path']
        require(Path(name).name == name and pin((folder/name).read_bytes()) == {k: record[k] for k in ('bytes','sha256')}, name)
    native = load(folder, 'originals.json')
    phases = load(folder, 'coordinator-final-phases.json')
    shape = load(folder, 'official-comparison-shape.json')
    original = gzip.decompress((folder/'compare-results.json.gz').read_bytes())
    require(pin(original) == native['comparisonOriginal'], '結果比較の元バイト')
    result = json.loads(original)
    del original
    require(set(result) == {'version','attemptP1Violations','buildsOnly','differences','excludedReferences',
                            'files','parts','raw','rows','timingOnly'}, '結果比較の全欄')
    require((result['parts'], result['rows'], result['files']) == tuple(shape['counts'][k] for k in ('parts','rows','files')), '母数')
    require(Counter(r['kind'] for r in result['differences']) ==
            {k.removeprefix('differences:'):v for k,v in shape['counts'].items() if k.startswith('differences:')}, '件数・行・部分')
    require(len(result['differences']) == shape['officialReport']['checkedDifferences'] and
            len(result['raw']) == shape['officialReport']['checkedRaw'] and
            result['timingOnly'] == shape['officialReport']['timingOnly'] and
            result['buildsOnly'] == shape['buildsOnly'], '両版の原資料と独立照合')
    proof = load(folder, 'proof-compare.json')
    require(proof['left'].startswith('<home>/') and proof['right'].startswith('<home>/'), '両版の合成場所')
    require(set(proof) == {'version','left','right','failures','totals','proved','proofUsage','entryChanges',
                           'preparation','stops','rows'}, '証明報告の全欄')
    require(proof['failures'] == [{'condition':'proofUsage','count':2}, {'condition':'rows','count':2}], '正式な不合格条件')
    require(len(proof['proofUsage']['onlyLeft']) == len(proof['rows']['regressions']) == 2 and
            not proof['proved']['lost'] and not proof['proved']['missingWithCompleteExchange'] and
            not proof['rows']['p1Violations'], '証明報告の原件数')
    require(phases['candidate'] == manifest['candidate'] and phases['planSha256'] == manifest['planSha256'], '実候補と計画')
    require(len(phases['phases']) == 6 and sum(len(p['stages']) for p in phases['phases']) == 21, '中央の各段')
    for stage, expected in zip(phases['phases'][-1]['stages'], (0,1,1)):
        require(stage['childExit'] == stage['exit'] == expected, stage['name'])
    outputs = {r['path']:{k:r[k] for k in ('bytes','sha256')} for r in phases['finalRead']['outputs']}
    require(outputs['compare-results.json'] == native['comparisonOriginal'] and
            outputs['proof-compare.json'] == native['proofOriginal'], '最終再読と原本')
    require(len(phases['finalRead']['checks']) == 4 and all(c['exit'] == 0 for c in phases['finalRead']['checks']), '封印')
    print(json.dumps({'nativeComparisonDifferences': len(result['differences']), 'nativeRawDifferences':len(result['raw']),
                      'nativeProofFailures':proof['failures'], 'childExits':[0,1,1], 'sealedTrees':4}, ensure_ascii=False))


if __name__ == '__main__':
    main()
