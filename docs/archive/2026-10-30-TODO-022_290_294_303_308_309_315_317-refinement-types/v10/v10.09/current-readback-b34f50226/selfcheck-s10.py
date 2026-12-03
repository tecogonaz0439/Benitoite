#!/usr/bin/env python3
"""公開済みの実期待・実交換を入力に、S10読者の限定した負例を確かめる。"""
import argparse
import copy
import gzip
import importlib.util
import json
from pathlib import Path
import sys


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--public', type=Path, required=True)
    p.add_argument('--out', type=Path, required=True)
    a = p.parse_args()
    if a.out.exists():
        raise ValueError('output already exists')
    public = a.public.absolute()
    sys.path.insert(0, str(public))
    sys.path.insert(0, str(public / 'tools'))
    from artifact_access import Objects
    from s10_content import body_join, query_paths, check_query
    index = json.loads((public / 'source-index.json').read_bytes())
    objects = Objects(public, index)
    mapped = {}
    for ref in index['phase_indexes']:
        doc = json.loads(gzip.decompress((public / ref['path']).read_bytes()))
        mapped.update({x['source_relative']: x['public'] for x in doc['references'] if x['source_relative'].startswith('run/')})
    rows = [json.loads(x) for x in objects.get(mapped['run/s10-expected/expected.jsonl']).splitlines()]
    spec = next(x for x in rows if (x['group'], x['input']) == ('golden', 'testdata/acceptance/adt_list_sum.bnt'))
    base = 'run/merged/surface-all-0000/input-0000/exchange/'
    corpus = json.loads(objects.get(mapped[base + 'corpus.json']))['inputs'][0]
    sidecar = json.loads(objects.get(mapped[base + 'stdlib.json']))['inputs'][0]
    catalog = json.loads(gzip.decompress((public / 'tools/baseline/catalog.json.gz').read_bytes()))
    matched, outside = body_join(spec['bodies'], corpus)
    assert len(matched) == 2 and not outside
    negative = []
    def reject(name, mutate):
        expected, observed = copy.deepcopy(spec['bodies']), copy.deepcopy(corpus)
        mutate(expected, observed)
        try:
            body_join(expected, observed)
        except (ValueError, KeyError, TypeError):
            negative.append(name)
        else:
            raise ValueError('negative accepted: ' + name)
    reject('duplicate independent declaration', lambda e, o: e.append(copy.deepcopy(e[0])))
    reject('missing observed declaration', lambda e, o: o['definitions'].pop())
    reject('wrong original owner', lambda e, o: e[0].update(owner='package:Unknown'))
    reject('wrong inherited value', lambda e, o: e[0]['expected'].update(value=1))
    reject('wrong function attribute', lambda e, o: e[0].update(attribute=1))
    paths, sizes = query_paths(corpus, sidecar, catalog, matched)
    query = dict(path=[0, 0, 1, 0], productionLimit=100000, comparisonLimit=1000000)
    assert check_query(query, paths, sizes) == 'user'
    for name, changes in [('wrong query multiplier', dict(comparisonLimit=999999)), ('invalid query path', dict(path=[0, -1, 1, 0]))]:
        changed = dict(query, **changes)
        try:
            check_query(changed, paths, sizes)
        except (ValueError, KeyError, TypeError):
            negative.append(name)
        else:
            raise ValueError('negative accepted: ' + name)
    objects.close()
    result = dict(candidate='b34f502269fa717c98150c05cc792f2a10e42012', actual_body_declarations=2,
                  synthetic_query_positive=1, negative_controls_rejected=len(negative), negative_controls=negative,
                  product_execution=False, formal_acceptance=False)
    a.out.write_text(json.dumps(result, ensure_ascii=False, indent=2) + '\n')
    print(json.dumps(result, ensure_ascii=False))


if __name__ == '__main__':
    main()
