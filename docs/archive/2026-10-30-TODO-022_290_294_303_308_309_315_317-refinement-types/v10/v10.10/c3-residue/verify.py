#!/usr/bin/env python3
"""匿名残置公開票を再読する。製品・Git・SSHを起動しない。"""
from collections import Counter
import gzip
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import sys

fp=lambda b:dict(bytes=len(b),sha256=hashlib.sha256(b).hexdigest())


def main():
    root=Path(sys.argv[1] if len(sys.argv)>1 else Path(__file__).resolve().parent)
    manifest=json.loads((root/'manifest.json').read_bytes())
    assert {r['path'] for r in manifest['files']}=={p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file() and p.name!='manifest.json'}
    for r in manifest['files']:
        assert not (root/r['path']).is_symlink()
        assert fp((root/r['path']).read_bytes())=={k:r[k] for k in ['bytes','sha256']}
    def read(name):return json.loads((root/name).read_bytes())
    inventory=read('residue.json');summary=read('summary.json')
    spec=importlib.util.spec_from_file_location('inventory_reader',root/'verify_inventory.py');mod=importlib.util.module_from_spec(spec);spec.loader.exec_module(mod)
    previous=sys.argv;sys.argv=['verify_inventory.py',str(root/'residue.json')]
    try:mod.main()
    finally:sys.argv=previous
    assert sum(h['entry_count'] for h in inventory['hosts'])==summary['direct_entries']==917
    assert sum(len(h['worktrees']) for h in inventory['hosts'])==summary['git_registered_records']==60
    assert sum(h['baseline_entry_count'] for h in inventory['hosts'])==902
    assert sum(len(h['changes']['added']) for h in inventory['hosts'])==15
    assert sum(len(h['changes']['no_longer_listed']) for h in inventory['hosts'])==0
    assert sum(h['changes']['git_added'] for h in inventory['hosts'])==9
    assert sum(h['changes']['git_no_longer_registered'] for h in inventory['hosts'])==0
    assert sum(len(h['changes']['metadata_changed']) for h in inventory['hosts'])==3
    assert sum(h['top_level_regular_file_bytes'] for h in inventory['hosts'])==summary['top_level_regular_file_bytes']==1194872539
    kinds=Counter(e['kind'] for h in inventory['hosts'] for e in h['entries']);assert kinds=={'file':735,'directory':182}
    assert summary['recursive_total_bytes'] is None and summary['current_operation_deletions']==0
    assert summary['deletion_authorized'] is summary['designer_acceptance'] is False
    cache=read('cache-retention.json');p=cache['historical_content_inventory'];packed=(root/p['path']).read_bytes()
    assert fp(packed)==p['compressed'];raw=gzip.decompress(packed);assert fp(raw)==p['normalized']
    records=json.loads(raw)['rows'];assert len({r['id'] for r in records})==len(records)==1227
    assert sum(r['bytes'] for r in records)==81366598786
    assert all(re.fullmatch('[0-9a-f]{64}',r['sha256']) for r in records)
    assert sum(r['source_nlink']>1 for r in records)==6 and sum(r['source_nlink']-1 for r in records)==10
    assert cache['historical_transfer']['removed_files']==1227 and cache['historical_transfer']['historical_reports_not_rewritten'] is True
    assert cache['final_observation']['central_removed_directory_absent'] is True
    assert cache['final_observation']['intel_retained_files']==1227 and cache['final_observation']['surviving_external_hardlink_references']==10
    assert cache['final_observation']['file_content_rehashed'] is False and cache['current_operation_deletions']==0
    formal=read('formal-completion.json')
    assert formal['candidate']==summary['candidate']==inventory['candidate']=='b34f502269fa717c98150c05cc792f2a10e42012'
    assert len(formal['sealed_rechecks'])==4 and all(r['exit']==0 for r in formal['sealed_rechecks'])
    assert len(formal['wrappers'])==6 and all(r['exit']==0 and r['end']<summary['observed_start_UTC'] for r in formal['wrappers'])
    assert {r['id']:r['exit'] for r in formal['old_stages']}=={'old-fingerprints':0,'compare-results':1,'proof-compare':1}
    assert len(formal['old_original_files'])==26 and sum(r['original']['bytes'] for r in formal['old_original_files'])==123289859
    sources=read('original-fingerprints.json')['sources'];assert len({r['id'] for r in sources})==len(sources)
    for f in root.iterdir():
        if f.suffix in ['.json','.md']:
            assert not any(s in f.read_text() for s in ['/Users/','/home/','/Volumes/','work/m014/','tecogonaz','destination_directory_inode'])
    print(json.dumps(dict(public_residue_verified=True,direct_entries=917,git_records=60,historical_cache_files=1227,final_content_rehashed=False,
        sealed_rechecks=4,old_comparison_exits=[1,1],old_wrapper_exit=0,current_operation_deletions=0,deletion_authorized=False,product_or_ssh_executions=0)))


if __name__=='__main__':main()
