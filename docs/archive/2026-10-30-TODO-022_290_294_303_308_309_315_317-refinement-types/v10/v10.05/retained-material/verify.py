"""公開した匿名投影の全行・件数・指紋を、製品起動なしで再検証する。"""
from pathlib import Path
import gzip, hashlib, json, re


def require(value, message):
    if not value: raise ValueError(message)


def fp(raw): return dict(bytes=len(raw), sha256=hashlib.sha256(raw).hexdigest())


def validate(summary, observations, index):
    require(summary['phase05_complete_utc']=='2026-12-03T01:55:03Z', 'phase05 time')
    require(summary['before']==dict(direct_entries=917,registered_records=60), 'before totals')
    require(summary['after']==dict(direct_entries=923,registered_records=61), 'after totals')
    require(len(observations['nodes'])==3 and {n['node'] for n in observations['nodes']}=={'node-a','node-b','node-c'}, 'three nodes')
    require(len(summary['nodes'])==3 and len(summary['explained_additions'])==6, 'six additions')
    before_entries=after_entries=before_registry=after_registry=0
    additions=[];registrations=[]
    for node in observations['nodes']:
        require(set(node)=={'node','before','after'}, 'projection node fields')
        for phase in ['before','after']:
            require(set(node[phase])=={'started','finished','entries','registry'}, 'projection phase fields')
            require(all(set(x)=={'id','kind','mode'} for x in node[phase]['entries']), 'projection entry fields')
        s=next(x for x in summary['nodes'] if x['node']==node['node'])
        require(node['after']['started']>summary['phase05_complete_utc'][:-1], 'observation follows phase05')
        left={x['id']:x for x in node['before']['entries']};right={x['id']:x for x in node['after']['entries']}
        lg={x['path_id']:x for x in node['before']['registry']};rg={x['path_id']:x for x in node['after']['registry']}
        require(len(left)==len(node['before']['entries']) and len(right)==len(node['after']['entries']), 'unique entry IDs')
        require(len(lg)==len(node['before']['registry']) and len(rg)==len(node['after']['registry']), 'unique registry IDs')
        require(set(left)<=set(right) and set(lg)<=set(rg), 'old items retained')
        require(all(lg[k]==rg[k] for k in lg), 'existing Git records unchanged')
        require(s['before_direct']==len(left) and s['after_direct']==len(right), 'node direct count')
        require(s['before_registered']==len(lg) and s['after_registered']==len(rg), 'node registry count')
        require(s['added']==sorted(right.keys()-left.keys()) and not s['absent'], 'node additions')
        additions += [(node['node'],k) for k in right.keys()-left.keys()]
        registrations += [(node['node'],rg[k]) for k in rg.keys()-lg.keys()]
        for phase,entries,registry in [('before',left,lg),('after',right,rg)]:
            require({x['root'] for x in registry.values()}=={'primary','historical'}, 'same two Git roots')
            require(all(x['direct_entry_id'] is None or x['direct_entry_id'] in entries for x in registry.values()), 'registry direct association')
        before_entries+=len(left);after_entries+=len(right);before_registry+=len(lg);after_registry+=len(rg)
    require((before_entries,after_entries,before_registry,after_registry)==(917,923,60,61),'all public rows counted')
    require(set(additions)=={(x['node'],x['id']) for x in summary['explained_additions']}, 'all additions attributed')
    require(all(x['basis'] and x['reason'] and x['descendant_contents_rechecked'] is False for x in summary['explained_additions']), 'attribution scope')
    require(len(registrations)==1 and registrations[0][0]=='node-a', 'one archive checkout')
    archive=summary['registered_addition']
    require(registrations[0][1]['HEAD']==archive['observed_registered_HEAD']==archive['accepted_commit']=='e74c93ea80f0b6d4e6aeb0cc15acdff76958c6d8', 'registered HEAD')
    require(archive['checked_moved_tree']=='71876acf5ac84a359a2c957e0297f2155edf2113', 'checked tree kept separate')
    require(summary['additional_context']['old_syntax_checks']==dict(c3_checks=19,b0_checks=2,total=21,timed_out=0), '21 earlier observations')
    require(summary['unexplained_additions']==0, 'unexplained delta')
    require(summary['scope']['recursive_scan'] is False and summary['scope']['remote_mutations'] is False and summary['scope']['product_or_check_execution'] is False, 'bounded read only scope')
    require(len(index['observations'])==6 and len({x['id'] for x in index['observations']})==6, 'original observation references')


def main():
    root=Path(__file__).resolve().parent
    manifest=json.loads((root/'manifest.json').read_bytes())
    require(len({x['path'] for x in manifest['files']})==len(manifest['files']), 'manifest uniqueness')
    for item in manifest['files']:
        path=root/item['path']
        require(path.is_file() and not path.is_symlink() and path.resolve().is_relative_to(root), 'ordinary public artifact')
        require(fp(path.read_bytes())=={k:item[k] for k in ['bytes','sha256']}, 'public SHA')
        if path.suffix!='.gz':
            text=path.read_text()
            require(not re.search(r'/(?:Users|home|Volumes)/[^\s/]+/',text), 'personal absolute path')
    index=json.loads((root/'source-index.json').read_bytes())
    packed=(root/'observations.json.gz').read_bytes();raw=gzip.decompress(packed)
    require(fp(packed)==index['projection']['compressed'] and fp(raw)==index['projection']['uncompressed'], 'projection fingerprint')
    require(not re.search(rb'/(?:Users|home|Volumes)/[^\s/]+/',raw), 'personal path in projection')
    observations=json.loads(raw);summary=json.loads((root/'retained.json').read_bytes())
    validate(summary,observations,index)
    require((root/'phase05-status.txt').read_text().endswith('end 2026-12-03T01:55:03Z 0\n'), 'phase05 completion')
    print(json.dumps(dict(ok=True,original_observation_references=6,before_direct=917,after_direct=923,before_registered=60,after_registered=61,attributed_additions=6,registered_additions=1,remote_or_product_executions=0),ensure_ascii=False))


if __name__=='__main__':main()
