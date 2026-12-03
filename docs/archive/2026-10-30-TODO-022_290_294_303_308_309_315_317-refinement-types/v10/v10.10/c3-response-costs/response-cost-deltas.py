#!/usr/bin/env python3
"""凍結済み二合成のsurface応答を原指紋へ結び、既読分を除いた作業量差を読む。"""
import argparse
from collections import Counter, defaultdict
import gzip
import hashlib
import json
from pathlib import Path, PurePosixPath

EXPECTED_RESULTS = {'old':'b3717d5461c77766e8c133e7da43280e82a390bf11015b97136e8d3a11510359',
                    'c3':'5e0fd6cbac983e270d10eeb50fda21c79332dd521f36e6cb56dc6d918a7e7099'}
EXPECTED_PLANS = {'old':'4e2f63f651b70a0cb1d30bd3e02a0061b710990debf7a808033b281eaef336fe',
                  'c3':'ed3674a6c83cc282667a44a6746a51e4badfb997f78c2cf190b17360ae3bb17f'}
KNOWN_INPUTS = {'testdata/packages/json-pure-depth-array','testdata/packages/json-pure-depth-object',
                'testdata/packages/json-pure-same','testdata/packages/json-wasm-same'}
ORIGINAL = {'mode':'program','target':None,'variant':'original'}
CONTEXT_FIELDS = ('premises','goal','sorts','productionLimit','comparisonLimit')


def require(ok, explanation):
    if not ok:
        raise ValueError(explanation)


def canonical(value):
    return json.dumps(value,sort_keys=True,separators=(',',':'),ensure_ascii=False,allow_nan=False)


def sha(raw):return hashlib.sha256(raw).hexdigest()
def pin(raw):return dict(bytes=len(raw),sha256=sha(raw))
def value_pin(value):return pin(canonical(value).encode())


def parse(raw):
    def unique(pairs):
        result={}
        for key,value in pairs:
            require(key not in result,'duplicate JSON key: '+key)
            result[key]=value
        return result
    def constant(value):raise ValueError('non-JSON constant: '+value)
    return json.loads(raw,object_pairs_hook=unique,parse_constant=constant)


def inside(root, relative):
    name=PurePosixPath(relative)
    require(not name.is_absolute() and '..' not in name.parts,'artifact must be relative: '+relative)
    path=root.joinpath(*name.parts)
    require(path.resolve().is_relative_to(root),'artifact escapes the supplied root: '+relative)
    return path


def query_identity(row):
    # formal_plan._query_identity と同じ正準化。boolを整数位置として扱わない。
    require(isinstance(row['path'],list) and all(type(x) is int for x in row['path']),'invalid query path')
    require(type(row['index']) is int,'invalid query index')
    return tuple(row['path']),row['index'],canonical(row['candidate'])


def query_context(row):
    # formal_plan._query_context の五欄。配列の順序も値の一部である。
    return canonical({field:row[field] for field in CONTEXT_FIELDS})


def collect(root,side):
    raw=inside(root,'results.json').read_bytes()
    require(sha(raw)==EXPECTED_RESULTS[side],side+' results fingerprint differs')
    result=parse(raw)
    require(result['planSha256']==EXPECTED_PLANS[side],side+' results identify another plan')
    raw_plan=inside(root,'execution-plan.json').read_bytes()
    require(sha(raw_plan)==EXPECTED_PLANS[side],side+' plan fingerprint differs')
    plan=parse(raw_plan)
    documents,parts={},[]
    for selection in result['parts']:
        path=inside(root,selection['resultPath'])
        # idは原partのものを使う。先に表層以外の巨大partを読む必要はない。
        selected_id=selection.get('id') or selection.get('part')
        if selected_id is not None and isinstance(selected_id,str) and not selected_id.startswith('surface-all-'):
            continue
        body=path.read_bytes()
        require(sha(body)==selection['sha256'],side+' selected part fingerprint differs: '+selection['resultPath'])
        part=parse(body)
        if not part['id'].startswith('surface-all-'):
            continue
        require(selected_id is None or selected_id==part['id'],side+' selected part id differs')
        require(part['planSha256']==EXPECTED_PLANS[side],side+' part plan differs')
        part_ref=dict(id=part['id'],machine=selection['machine'],path=selection['resultPath'],**pin(body))
        parts.append(part_ref)
        artifacts={r['path']:r for r in part['artifacts']}
        require(len(artifacts)==len(part['artifacts']),side+' duplicate part artifact')
        for run in part.get('proofRuns',[]):
            require(set(run['key'])=={'group','input'},'unexpected proof input key')
            for round_ in run['rounds']:
                if round_.get('responses') is None:
                    continue
                require(type(round_['round']) is int and round_['round']>0,'answered round must be positive')
                require(round_.get('queries') is not None,'answered round has no query document')
                refs={}
                for role in ('queries','responses'):
                    ref=round_[role]
                    require(set(ref)=={'path','bytes','sha256'} and artifacts.get(ref['path'])==ref,
                            side+' proof reference differs from part artifacts: '+ref['path'])
                    refs[role]=ref
                key=canonical(dict(input=run['key'],entry=run['entry'],round=round_['round']))
                require(key not in documents,side+' duplicate input/entry/round: '+key)
                documents[key]=dict(key=run['key'],entry=run['entry'],round=round_['round'],
                    part=part_ref,references=refs,
                    version={role:plan['config']['exchangeVersions'][role] for role in ('proofQueries','proofResponses')})
    return documents,parts,pin(raw_plan)


def read_document(root,description):
    doc={}
    for role,ref in description['references'].items():
        relative=(PurePosixPath(description['part']['path']).parent/ref['path']).as_posix()
        raw=inside(root,relative).read_bytes()
        require(pin(raw)=={k:ref[k] for k in ('bytes','sha256')},'original '+role+' bytes/SHA differ: '+relative)
        doc[role]=parse(raw)
    query,response=doc['queries'],doc['responses']
    require(query['version']==description['version']['proofQueries'] and type(query['version']) is int,'query version differs')
    require(response['version']==description['version']['proofResponses'] and type(response['version']) is int,'response version differs')
    require(query['basis']==response['basis'] and query['round']==response['round']==description['round'],'basis/round differs')
    require(query['basis']['key']==dict(description['key'],kind='program',name=None) and query['basis']['entry']==description['entry'],
            'basis does not identify the referenced input/entry')
    require(response['queriesSha256']==description['references']['queries']['sha256'],'response refers to another query document')
    queries={}
    for i,row in enumerate(query['queryRows']):
        identity=query_identity(row)
        require(identity not in queries,'duplicate query identity')
        queries[identity]=(i,row)
    answers={};seen=set()
    for i,row in enumerate(response['responses']):
        identity=query_identity(row)
        require(identity not in seen and identity in queries,'duplicate or foreign response identity')
        seen.add(identity)
        qi,q=queries[identity]
        require(isinstance(row['actions'],list),'actions must be an array')
        require(row['usedOperations'] is None or type(row['usedOperations']) is int and row['usedOperations']>=0,'invalid usedOperations')
        key=(identity,query_context(q))
        require(key not in answers,'duplicate identity/context')
        answers[key]=dict(query=q,response=row,query_index=qi,response_index=i)
    require(seen==set(queries),'query/response identity sets differ')
    return answers,query['basis']


def action_counts(actions):
    kinds=Counter();phases=Counter();ops=Counter();phase_ops=Counter();actual=Counter()
    for action in actions:
        actual[canonical(action)]+=1
        kinds[canonical(sorted(action) if isinstance(action,dict) else [type(action).__name__])]+=1
        pending=[('',action)]
        while pending:
            location,value=pending.pop()
            if isinstance(value,dict):
                if 'phase' in value:phases[canonical(dict(at=location,phase=value['phase']))]+=1
                if 'op' in value:ops[canonical(dict(at=location,op=value['op']))]+=1
                if 'phase' in value or 'op' in value:
                    phase_ops[canonical(dict(at=location,phase=value.get('phase'),op=value.get('op')))]+=1
                pending.extend((location+'/'+k,v) for k,v in value.items() if isinstance(v,(dict,list)))
            elif isinstance(value,list):
                pending.extend((location+'/*',v) for v in value if isinstance(v,(dict,list)))
    return dict(kinds=kinds,phases=phases,ops=ops,phase_ops=phase_ops,actual=actual)


def counter_delta(old,new,actual=False):
    rows=[]
    for key in sorted(set(old)|set(new)):
        if old[key]==new[key]:continue
        value=dict(old=old[key],c3=new[key],delta=new[key]-old[key])
        if actual:
            encoded=key.encode();value['canonical_content']=pin(encoded)
            if len(encoded)<=1024:value['action']=parse(key)
        else:value['value']=parse(key)
        rows.append(value)
    return rows


def evidence(description,basis,answer):
    return dict(part=description['part'],input=description['key'],entry=description['entry'],round=description['round'],
        basis=basis,queries=description['references']['queries'],responses=description['references']['responses'],
        query_index=answer['query_index'],response_index=answer['response_index'],
        query_row_canonical=value_pin(answer['query']),response_row_canonical=value_pin(answer['response']))


def side_fields(answer):
    if answer is None:return None
    r=answer['response']
    return dict(status=r['status'],reason=r['reason'],certificate=value_pin(r['certificate']),
                actions=len(r['actions']),actions_canonical=value_pin(r['actions']),usedOperations=r['usedOperations'])


def account(bucket,old,new):
    bucket['answers']+=1
    for side,answer in [('old',old),('c3',new)]:
        if answer is None:continue
        r=answer['response'];bucket[side+'_answers']+=1;bucket[side+'_actions']+=len(r['actions'])
        bucket[side+'_usedOperations']+=r['usedOperations'] or 0
        bucket[side+'_usedOperations_null']+=r['usedOperations'] is None
    for field in ('actions','usedOperations'):
        values=[]
        for answer in (old,new):
            if answer is None:values.append(0)
            elif field=='actions':values.append(len(answer['response']['actions']))
            else:values.append(answer['response']['usedOperations'] or 0)
        delta=values[1]-values[0];bucket[field+'_net']+=delta
        bucket[field+('_positive' if delta>0 else '_negative' if delta<0 else '_zero')+'_answers']+=1
        bucket[field+'_positive_sum' if delta>0 else field+'_negative_sum' if delta<0 else field+'_zero_sum']+=delta


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--old-root',type=Path,required=True);p.add_argument('--c3-root',type=Path,required=True);p.add_argument('--out',type=Path,required=True)
    a=p.parse_args();roots=dict(old=a.old_root.resolve(),c3=a.c3_root.resolve())
    require(not a.out.exists() and not a.out.is_symlink(),'fresh output required')
    require(all(not a.out.resolve().is_relative_to(root) for root in roots.values()),'output must not change either merged original')
    docs,parts,plans={},{},{}
    for side in ('old','c3'):docs[side],parts[side],plans[side]=collect(roots[side],side)
    old_keys,new_keys=set(docs['old']),set(docs['c3']);common=old_keys&new_keys
    known={k for k in common if docs['old'][k]['key']['input'] in KNOWN_INPUTS and docs['old'][k]['entry']==ORIGINAL}
    selected=sorted(common-known)
    a.out.mkdir(parents=True)
    total=Counter();groups=defaultdict(Counter);inputs=defaultdict(Counter);semantic=Counter();changed=Counter()
    histograms={name:Counter() for name in ('kinds','phases','ops','phase_ops')}
    details=[];population_shapes=[];changed_rows=0
    output_path=a.out/'response-deltas.jsonl.gz'
    with output_path.open('xb') as sink,gzip.GzipFile(filename='',mode='wb',fileobj=sink,mtime=0) as output:
        for doc_number,key in enumerate(selected):
            descriptions={side:docs[side][key] for side in ('old','c3')}
            answers,bases={},{}
            for side in ('old','c3'):answers[side],bases[side]=read_document(roots[side],descriptions[side])
            k=descriptions['old'];group=canonical(dict(group=k['key']['group'],entry=k['entry']))
            input_group=canonical(dict(input=k['key'],entry=k['entry']))
            detail=dict(document_id=doc_number,input=k['key'],entry=k['entry'],round=k['round'],
                old_answers=len(answers['old']),c3_answers=len(answers['c3']),common_answers=len(set(answers['old'])&set(answers['c3'])),
                old_only_answers=len(set(answers['old'])-set(answers['c3'])),c3_only_answers=len(set(answers['c3'])-set(answers['old'])),
                old_basis=bases['old'],c3_basis=bases['c3'],old=descriptions['old'],c3=descriptions['c3'])
            details.append(detail)
            if detail['old_only_answers'] or detail['c3_only_answers']:population_shapes.append({q:detail[q] for q in ('document_id','input','entry','round','old_only_answers','c3_only_answers')})
            for identity_context in sorted(set(answers['old'])|set(answers['c3']),key=canonical):
                left=answers['old'].get(identity_context);right=answers['c3'].get(identity_context)
                for bucket in (total,groups[group],inputs[input_group]):account(bucket,left,right)
                if left is not None and right is not None:
                    old,new=left['response'],right['response']
                    fields=sorted(set(old)|set(new))
                    differing=[field for field in fields if field not in old or field not in new or canonical(old[field])!=canonical(new[field])]
                    for field in ('status','reason','certificate'):
                        comparison=field+('_same' if canonical(old[field])==canonical(new[field]) else '_different')
                        semantic[comparison]+=1
                        for bucket in (total,groups[group],inputs[input_group]):bucket[comparison]+=1
                    semantic['paired_answers']+=1
                else:
                    differing=['answer_added' if left is None else 'answer_removed']
                    old=left['response'] if left else None;new=right['response'] if right else None
                    semantic['unpaired_answers']+=1
                    for bucket in (total,groups[group],inputs[input_group]):bucket['unpaired_answers']+=1
                if not differing:continue
                changed_rows+=1
                changed.update(differing)
                for bucket in (total,groups[group],inputs[input_group]):bucket['changed_answers']+=1
                representative=right or left
                query=representative['query']
                record=dict(document_id=doc_number,input=k['key'],entry=k['entry'],round=k['round'],
                    identity={f:query[f] for f in ('path','index','candidate')},
                    context_canonical=value_pin({f:query[f] for f in CONTEXT_FIELDS}),
                    context_fields={f:value_pin(query[f]) for f in CONTEXT_FIELDS},differing_fields=differing,
                    old=side_fields(left),c3=side_fields(right),
                    sources={side:evidence(descriptions[side],bases[side],answer) for side,answer in [('old',left),('c3',right)] if answer is not None})
                oa=old['actions'] if old else [];na=new['actions'] if new else []
                record['delta']=dict(actions=len(na)-len(oa),usedOperations=(new['usedOperations'] or 0 if new else 0)-(old['usedOperations'] or 0 if old else 0))
                record['actual_action_content_equal']=canonical(oa)==canonical(na)
                if not record['actual_action_content_equal']:
                    oc,nc=action_counts(oa),action_counts(na)
                    record['action_counts']={field:counter_delta(oc[field],nc[field]) for field in histograms}
                    record['actual_action_multiset_deltas']=counter_delta(oc['actual'],nc['actual'],True)
                    record['actual_action_multiset_equal']=oc['actual']==nc['actual']
                    for field in histograms:
                        histograms[field].update({key:nc[field][key]-oc[field][key] for key in set(oc[field])|set(nc[field])})
                output.write((canonical(record)+'\n').encode())
    expected=dict(old_documents=1018,c3_documents=1039,common_documents=1018,excluded_known_documents=4,
                  added_c3_documents=21,removed_old_documents=0,remaining_common_documents=1014,
                  actions_net=5150,usedOperations_net=141146)
    actual=dict(old_documents=len(old_keys),c3_documents=len(new_keys),common_documents=len(common),excluded_known_documents=len(known),
                added_c3_documents=len(new_keys-old_keys),removed_old_documents=len(old_keys-new_keys),remaining_common_documents=len(selected),
                actions_net=total['actions_net'],usedOperations_net=total['usedOperations_net'])
    warnings=[dict(field=field,expected=value,actual=actual[field]) for field,value in expected.items() if actual[field]!=value]
    for field in ('status_different','reason_different','certificate_different','unpaired_answers'):
        if semantic[field]:warnings.append(dict(field=field,expected=0,actual=semantic[field]))
    def refs(keys,side):return [docs[side][key] for key in sorted(keys)]
    index=dict(reader_sha256=sha(Path(__file__).read_bytes()),results_sha256=EXPECTED_RESULTS,plan_sha256=EXPECTED_PLANS,
        actual_plan_fingerprints=plans,parts=parts,expected=expected,actual=actual,expected_population_and_costs_match=not warnings,
        warnings=warnings,changed_answers=changed_rows,differences=pin(output_path.read_bytes()),
        totals=dict(total),semantic_fields=dict(semantic),changed_fields=dict(changed),
        grouped=[dict(group=parse(key),counts=dict(value)) for key,value in sorted(groups.items())],
        inputs=[dict(input_entry=parse(key),counts=dict(value)) for key,value in sorted(inputs.items())],
        phase_op_net_deltas={field:[dict(value=parse(key),delta=value) for key,value in sorted(counter.items()) if value] for field,counter in histograms.items()},
        documents=details,excluded_known=dict(old=refs(known,'old'),c3=refs(known,'c3')),
        added_c3_excluded=refs(new_keys-old_keys,'c3'),removed_old_documents=refs(old_keys-new_keys,'old'),
        unmatched_identity_context_documents=population_shapes,
        query_key_definition=dict(identity=['path','index','canonical(candidate)'],context=list(CONTEXT_FIELDS)),
        formal_plan_definition_source=dict(candidate='b34f502269fa717c98150c05cc792f2a10e42012',
            path='scripts/check/formal_plan.py',bytes=536871,sha256='520e6881d15819550f079d87540416372480d10e01926dda9736d296e2e4e7cd'),
        context_values_retained_in_original_queries=True,usedOperations_null_summed_as_zero_with_separate_counts=True,
        action_followup_only_if_actual_content_changed=True,large_action_values_referenced_by_canonical_fingerprint=True,
        integrity='results/plan fixed; part SHA; query and response bytes/SHA equal part artifacts; basis/round/query SHA and every identity/context checked',
        product_execution=False,formal_stage_execution=False,read_only_originals=True,designer_acceptance=False)
    (a.out/'index.json').write_text(json.dumps(index,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps(dict(actual=actual,changed_answers=changed_rows,warnings=warnings,semantic_fields=dict(semantic)),ensure_ascii=False))


if __name__=='__main__':main()
