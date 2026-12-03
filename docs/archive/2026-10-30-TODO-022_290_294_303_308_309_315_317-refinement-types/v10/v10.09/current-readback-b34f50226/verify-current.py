#!/usr/bin/env python3
"""正規化公開物の内容を、原参照索引と事前固定した期待へ結び直す。"""
import argparse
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
    tools = public / 'tools'
    sys.path.insert(0, str(tools))
    sys.path.insert(0, str(public))
    spec = importlib.util.spec_from_file_location('public_reader', tools / 'inspect.py')
    r = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(r)
    contract, baseline = r.baseline()
    plan, allocations, roster = [r.decode(baseline[x]) for x in ('execution-plan.json', 'allocations.json', 'exchange-manifest.json')]
    index = r.read(public / 'source-index.json')
    from artifact_access import Objects
    objects = Objects(public, index)
    by_path = {x['path']: x for x in index['files']}
    class Content:
        def __init__(self, path, metadata):
            self.path, self.metadata = path, metadata
        def read_bytes(self):
            return objects.get(self.metadata['path'])
        def read_text(self):
            return self.read_bytes().decode()
    class View:
        def __init__(self):
            self.files, self.origins, self.requests = {}, {}, {}
            self.refs_checked = 0
        def doc(self, name):
            return r.decode(self.files[name].read_bytes())
        def reference(self, name, ref, owner=None, reason=None):
            if name not in self.files:
                return False
            r.require(self.origins[name] == {k: ref[k] for k in ('bytes', 'sha256')}, 'original reference differs')
            self.refs_checked += 1
            return True
    view = View()
    phases = {}
    for ref in index['phase_indexes']:
        packed = (public / ref['path']).read_bytes()
        r.require(dict(bytes=len(packed), sha256=r.sha(packed)) == ref['compressed'], 'phase gzip differs')
        raw = gzip.decompress(packed)
        r.require(dict(bytes=len(raw), sha256=r.sha(raw)) == ref['uncompressed'], 'phase index differs')
        phase = r.decode(raw)
        phases[phase['phase']] = phase
        for source in phase['references']:
            name = source['source_relative']
            if name.startswith('intake/'):
                continue
            metadata = by_path[source['public']]
            r.require(metadata['original'] == {k: source[k] for k in ('bytes', 'sha256')}, 'source/public mapping differs')
            r.require(name not in view.origins or view.origins[name] == metadata['original'], 'source changed across phases')
            view.origins[name] = metadata['original']
            view.files[name] = Content(public / source['public'], metadata)
    results = []
    if 'close' in phases:
        results.append(dict(phase='close', result=r.close_check(view, contract, plan, allocations)))
    if 'current-details' in phases:
        from surface_content import inspect as surface
        results.append(dict(phase='surface-current-content', result=surface(view, contract, plan, roster)))
    if 'local-controls' in phases:
        results.append(dict(phase='local-controls', result=r.local_check(view, contract, plan)))
    if 'current-extra' in phases:
        from independent_content import inspect as independent
        results.append(dict(phase='independent-current-content', result=independent(view, contract, plan, roster)))
    if 'report' in phases:
        results.append(dict(phase='report', result=r.report_check(view, contract, None)))
    if 's10-capture' in phases:
        from s10_content import capture, whole_budget
        results.append(dict(phase='s10-capture', result=capture(view, contract, plan)))
        if 'whole-budget' in phases:
            results.append(dict(phase='whole-budget-content', result=whole_budget(view, contract, plan)))
    if 's10-audit' in phases:
        results.append(dict(phase='s10-audit', result=r.s10_check(view, contract, plan, None)))
        from s10_content import audit
        results.append(dict(phase='s10-current-content', result=audit(view, contract, plan, roster, r.decode(baseline['catalog.json']))))
    out = dict(candidate=contract['candidate'], tree=contract['tree'], plan_sha256=contract['plan_sha256'],
               phases=results, original_reference_checks=view.refs_checked, normalized_content_rechecked=True,
               original_raw_bytes_restored=False, original_hashes_preserved_in_reference_index=True,
               current_core_readback_complete={'close', 'current-details', 'current-extra', 'local-controls', 'report', 's10-capture', 's10-audit', 'whole-budget'} <= set(phases),
               formal_acceptance=False, remote_execution=False, product_execution=False)
    a.out.write_text(json.dumps(out, ensure_ascii=False, indent=2) + '\n')
    objects.close()
    print(json.dumps({k: v for k, v in out.items() if k != 'phases'}, ensure_ascii=False))


if __name__ == '__main__':
    main()
