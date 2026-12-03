"""固定済みのunitと実partの行契約を手元で照合する。製品やI/Oを呼ばない。"""
from collections import Counter
import json

def key(value):
    return json.dumps(value,sort_keys=True,allow_nan=False)

def validate(unit,part):
    for field in ['id','stage','first','last','keys','rowKeys','expected']:
        assert key(part[field])==key(unit[field]),field
    actual={key(q['key']):q for q in part['rows']}
    assert len(actual)==len(part['rows']) and set(actual)=={key(q) for q in unit['rowKeys']}
    expected={key(q['key']):q for q in unit['expected']}
    observed=set()
    classifications=Counter()
    names={'accepted','rejected','matched','mismatched','knownNarrower','expectedRejection','notComparable','excluded','notReached','preparationFailed'}
    assert set(part['counts'])==names
    counts=dict.fromkeys(names,0)
    for k,row in actual.items():
        comparison=row['comparison']
        assert comparison in names-{'accepted','rejected','preparationFailed'}
        assert comparison not in ['mismatched','notReached']
        classifications[comparison]+=1;counts[comparison]+=1
        rust,lean=(row[side]['status'] for side in ['rust','lean'])
        assert not (row['key']['kind']=='program' and (rust,lean)==('accepted','rejected'))
        if rust==lean and rust in ['accepted','rejected']:counts[rust]+=1
        if 'preparationFailed' in [rust,lean]:counts['preparationFailed']+=1
        assert 'preparationFailed' not in [rust,lean]
        if comparison=='matched':
            assert row['reason'] is None and rust==lean and rust in ['accepted','rejected']
            for field in ['code','location']:assert key(row['rust'][field])==key(row['lean'][field])
            if row['batch'] is not None:
                assert row['batch']['category'] not in ['unconverted','outOfScope','lazyRestriction']
                assert row['batch']['check']['status']==lean
        else:
            assert k in expected
            fixed=expected[k];observed.add(k)
            for field in ['comparison','batch','reason']:assert key(row[field])==key(fixed[field]),field
            for side in ['rust','lean']:
                assert key({f:row[side][f] for f in fixed[side]})==key(fixed[side])
            if comparison=='knownNarrower':assert (rust,lean)==('rejected','accepted')
            if comparison=='excluded':assert (rust,lean)==('rejected','notRun')
            if comparison=='expectedRejection':assert 'rejected' in [rust,lean]
        if row.get('proof') is not None:
            assert row['proof']['status']=='complete' and row['proof']['reason'] is None and row['proof']['p1Candidate'] is False
    assert observed==set(expected) and key(counts)==key(part['counts'])
    return {'classifications':dict(classifications),'counts':counts,'planned_differences':len(expected)}
