#!/usr/bin/env python3
"""公開コピーと原指紋の対応、全28原part、予定差と件数をオフラインで検証する。"""
import argparse,copy,gzip,hashlib,json,re
from pathlib import Path
from mini_rows import validate
from normalize import normalize
HERE=Path(__file__).resolve().parent
HEAD='b34f502269fa717c98150c05cc792f2a10e42012'
PLAN='ed3674a6c83cc282667a44a6746a51e4badfb997f78c2cf190b17360ae3bb17f'
def read(path):return json.loads(path.read_bytes())
def sha(raw):return hashlib.sha256(raw).hexdigest()
def encoded(value):return (json.dumps(value,ensure_ascii=False,sort_keys=True,indent=2,allow_nan=False)+'\n').encode()

def semantic(summary,entries,docs):
    assert summary['candidate']==HEAD and summary['plan_sha256']==PLAN and summary['global_acceptance'] is False and summary['retryPolicy']=='none'
    projection=docs['common','planned-units'];units={q['id']:q for q in projection['units']}
    assert projection['candidate']==HEAD and projection['plan_sha256']==PLAN and len(units)==24
    all_comparisons=set();part_total=0;comparison_total=0;build_total=0
    for node,expect_pilot in [('m1macmini','surface-all-0000'),('intelmacmini','surface-all-0001')]:
        info=summary['nodes'][node]
        assert (info['comparison_parts'],info['main_parts'],info['adopted_pilot_parts'],info['machine_build_parts'],info['all_original_parts'])==(10,9,1,4,14)
        assert info['unapproved_differences']==0 and info['retries']=={} and info['originals_source_and_central_equal'] is True
        worker=docs[node,'worker'];status=docs[node,'main-status'];memory=docs[node,'main-memory'];seal=docs[node,'seal']
        assert worker['candidate_commit']==HEAD and worker['state']==status['state']==seal['state']=='finished' and worker['exit']==status['exit']==seal['exit']==memory['code']==0
        assert worker['approval_record_sha256']==summary['worker_approval_sha256']
        assert status['peakRssBytes']==memory['peakRssBytes']==info['main_status']['peakRssBytes']
        assert status['rawRssUnit']==('bytes' if node=='m1macmini' else 'KiB')
        for k in ['scopeMemoryMaxBytes','scopeSwapMaxBytes','scopePeakBytes']:assert status[k] is None and k not in memory
        tree=docs[node,'primary/sealed-tree.json'];inventory=docs[node,'primary/handoff.json'];tree_by={q['path']:q for q in tree};inv_by={q['path']:q for q in inventory['files']}
        assert len(tree)==info['sealed_files'] and sum(q['bytes'] for q in tree)==info['sealed_bytes']
        assert len(inv_by)==info['handoff_files'] and sum(q['bytes'] for q in inv_by.values())==info['handoff_bytes']
        assert docs[node,'primary/retries.json']=={} and docs[node,'received']['archive_sha256']==info['archive']['sha256']
        found=[];builds=[];counts={}
        for (n,label),entry in entries.items():
            if n!=node or entry['role']!='part':continue
            part=docs[n,label];part_total+=1
            assert part['planSha256']==PLAN and part['environment']['head']==HEAD and part['environment']['worker']==node
            assert part['exit']=={'code':0,'signal':None,'timedOut':False}
            relative=label.removeprefix('primary/');reference=tree_by[relative]
            assert (reference['bytes'],reference['sha256'])==(entry['raw']['bytes'],entry['raw']['sha256'])
            reference=inv_by['results-'+node+'/'+relative]
            assert (reference['bytes'],reference['sha256'])==(entry['raw']['bytes'],entry['raw']['sha256'])
            if relative.startswith('machines/'):
                builds.append(part['id']);build_total+=1
                assert Path(relative).parent.name==part['id']
                for field in ['id','stage','first','last','keys','rowKeys','expected']:assert json.dumps(part[field],sort_keys=True)==json.dumps(units[part['id']][field],sort_keys=True)
            else:
                found.append(part['id']);comparison_total+=1;assert part['id'] not in all_comparisons;all_comparisons.add(part['id'])
                result=validate(units[part['id']],part)
                for k,v in result['classifications'].items():counts[k]=counts.get(k,0)+v
        assert len(found)==10 and set(builds)=={'build-surfaceCheck-0000','build-surfaceCheckAll-0000','lean-build-0000','proof-rust-build-0000'} and expect_pilot in found and counts==info['comparison_counts']
        pilot=entries[node,'primary/'+expect_pilot+'/part.json']
        assert info['adopted_pilot_identity']['sha256']==pilot['raw']['sha256'] and info['adopted_pilot_identity']['whole_bytes_equal'] is True
    assert (part_total,comparison_total,build_total)==(28,20,8)
    assert summary['total_comparison_parts']==20 and summary['total_original_parts_including_builds']==28 and summary['adopted_pilot_parts']==2

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--raw-root',type=Path);p.add_argument('--self-test',action='store_true');a=p.parse_args()
    package=read(HERE/'package-manifest.json')
    assert package['file_count']==len(package['files']) and len({x['path'] for x in package['files']})==len(package['files'])
    for item in package['files']:
        relative=Path(item['path']);assert not relative.is_absolute() and '..' not in relative.parts
        path=HERE/relative;assert path.is_file() and not path.is_symlink();raw=path.read_bytes()
        assert len(raw)==item['bytes'] and sha(raw)==item['sha256']
    assert package['total_bytes']==sum(x['bytes'] for x in package['files'])
    summary=read(HERE/'summary.json');source=read(HERE/'source-index.json');entries={};docs={};raw_checked=0
    for item in source['entries']:
        identifier=(item['node'],item['label']);assert identifier not in entries;entries[identifier]=item
        relative=Path(item['public']['path']);assert not relative.is_absolute() and '..' not in relative.parts
        stored=(HERE/relative).read_bytes();assert len(stored)==item['public']['bytes'] and sha(stored)==item['public']['sha256']
        raw=gzip.decompress(stored);assert len(raw)==item['normalized']['bytes'] and sha(raw)==item['normalized']['sha256'];docs[identifier]=json.loads(raw)
        assert not re.search(rb'/(?:Users|home)/[A-Za-z0-9_.-]+|bocaboca-|work/m014/',raw)
        if a.raw_root and item['label'].startswith('primary/'):
            original=(a.raw_root/item['node']/'central-primary'/item['label'].removeprefix('primary/')).read_bytes()
            assert len(original)==item['raw']['bytes'] and sha(original)==item['raw']['sha256']
            assert encoded(normalize(json.loads(original)))==raw;raw_checked+=1
    semantic(summary,entries,docs)
    negatives=0
    if a.self_test:
        changes=[('invented scope',lambda s,e,d:d['intelmacmini','main-status'].update(scopeMemoryMaxBytes=64*1024**3)),('unplanned row',lambda s,e,d:d['m1macmini','primary/surface-all-0000/part.json']['rows'][0].update(comparison='mismatched')),('forged raw hash',lambda s,e,d:e['m1macmini','primary/surface-all-0000/part.json']['raw'].update(sha256='0'*64)),('pilot double count',lambda s,e,d:s.update(total_comparison_parts=22)),('premature global acceptance',lambda s,e,d:s.update(global_acceptance=True))]
        for name,change in changes:
            s,e,d=copy.deepcopy((summary,entries,docs));change(s,e,d)
            try:semantic(s,e,d)
            except AssertionError:negatives+=1
            else:raise AssertionError('negative accepted: '+name)
    print(json.dumps({'public_artifacts':len(entries),'comparison_parts':20,'machine_build_parts':8,'original_parts':28,'adopted_pilot_parts':2,'original_primary_files_rehashed':raw_checked,'negative_controls_rejected':negatives,'global_acceptance':False},ensure_ascii=False))
if __name__=='__main__':main()
