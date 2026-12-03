#!/usr/bin/env python3
"""現在側の公開コピーの全指紋と、現在の記録の限界を確認する。"""
import gzip
import hashlib
import json
from pathlib import Path
import re
from artifact_access import Objects

ROOT = Path(__file__).resolve().parent


def require(ok, message):
    if not ok:
        raise ValueError(message)


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def main():
    index = json.loads((ROOT / 'source-index.json').read_bytes())
    expected = json.loads((ROOT / 'expectations.json').read_bytes())
    require(index['candidate'] == expected['candidate'] == 'b34f502269fa717c98150c05cc792f2a10e42012', 'candidate')
    require(index['formal_acceptance'] is False, 'premature acceptance')
    seen = set()
    public = {}
    objects = Objects(ROOT, index)
    for item in index['files']:
        name = item['path']
        require(name not in seen and not Path(name).is_absolute() and '..' not in Path(name).parts, 'public path')
        seen.add(name)
        raw = objects.get(name)
        require(not re.search(rb'/(?:Users|home)/|bocaboca|work/m014/', raw), 'private path or identifier')
        # 全原内容を検査するが、大きな全 proof 文書を同時に保持しない。
        if name == 'evidence/worker-history/independent-readback.json.gz':
            public[name] = json.loads(raw)
    observed = public['evidence/worker-history/independent-readback.json.gz']
    require(observed['worker_nonbuild_with_adopted_pilots'] == 138 and observed['nonbuild_with_named'] == 139,
            'worker/pilot/named denominators')
    require(observed['observation_poll_count'] == 289 and observed['observation_files'] == 867, 'observations')
    require(observed['formal_acceptance'] is False and observed['merged_results_received'] is False, 'scope of current draft')
    require(observed['retries'] == observed['worker_failures'] == 0, 'worker failures/retries')
    require(expected['comparison_parts'] == 139 and expected['machine_build_parts'] == 18
            and expected['selected_parts'] == 157 and expected['retry_policy'] == 'none', 'fixed plan')
    for machine in observed['machines']:
        require(machine['leanArgs'] == ['-M', '12288'], 'Lean arguments')
        if machine['machine'] != 'mpgz690edgew':
            require(machine['scope_actual_fields'] == 'absent in memory; null in status', 'invented mini scope')
    by_path = {x['path']: x for x in index['files']}
    phases = []
    for item in index.get('phase_indexes', []):
        p = ROOT / item['path']
        packed = p.read_bytes()
        require(dict(bytes=len(packed), sha256=sha(packed)) == item['compressed'], 'phase index gzip')
        raw = gzip.decompress(packed)
        require(dict(bytes=len(raw), sha256=sha(raw)) == item['uncompressed'], 'phase index normalized')
        doc = json.loads(raw)
        require(doc['candidate'] == expected['candidate'] and doc['plan_sha256'] == expected['plan_sha256'], 'phase index identity')
        for ref in doc['references']:
            target = by_path[ref['public']]
            require(target['original'] == {k: ref[k] for k in ('bytes', 'sha256')}, 'original reference/public object differs')
        require(doc['whole_formal_acceptance'] is False, 'phase acceptance boundary')
        phases.append(doc['phase'])
    readings = json.loads((ROOT / 'reading/index.json').read_bytes())
    for ref in readings['files']:
        packed = (ROOT / ref['path']).read_bytes()
        require(dict(bytes=len(packed), sha256=sha(packed)) == ref['compressed'], 'reading gzip')
        raw = gzip.decompress(packed)
        require(dict(bytes=len(raw), sha256=sha(raw)) == ref['normalized'], 'reading normalized')
        require(not re.search(rb'/(?:Users|home)/|bocaboca|work/m014/', raw), 'reading private path')
    summary = json.loads((ROOT / 'summary.json').read_bytes())
    require(summary['current_core_readback_complete'] is True and summary['formal_acceptance'] is False,
            'current/whole acceptance boundaries')
    require(summary['selected_original_parts'] == 157 and summary['comparison_parts'] == 139
            and summary['machine_build_parts'] == 18 and summary['reruns'] == 0, 'summary denominators')
    require(summary['all_manifest_payloads_copied'] is False
            and summary['all_manifest_payloads_independently_rehashed'] is False, 'manifest acquisition limit')
    require(len(index['containers']) == 6 and max(x['bytes'] for x in index['containers']) <= 80 * 1024**2,
            'archive sizes')
    print(json.dumps(dict(public_artifacts=len(index['files']), phases=phases, observations_rehashed_by_independent_reader=867,
                          worker_comparisons=138, named_final=1, formal_merge_result_received='close' in phases,
                          independent_reading_records=len(readings['files']), archives=len(index['containers']),
                          current_core_readback_complete=True, formal_acceptance=False), ensure_ascii=False))
    objects.close()


if __name__ == '__main__':
    main()
