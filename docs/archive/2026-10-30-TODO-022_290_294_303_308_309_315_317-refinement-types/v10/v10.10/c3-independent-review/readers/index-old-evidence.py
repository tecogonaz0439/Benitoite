#!/usr/bin/env python3
"""既読の旧155 partを入力・四欄行・proof入口と原参照へ一意に索引化する。"""
from pathlib import Path
from collections import Counter
import gzip,hashlib,json,datetime
HERE=Path(__file__).resolve().parent
R=HERE.parent
OLD='e8e88b8d6462f0cf34307f69dd199d6bb4b3d150'
ROOT=R/'c2-formal-reading/old-source-metadata'
RESULT='b3717d5461c77766e8c133e7da43280e82a390bf11015b97136e8d3a11510359'
def canon(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'))
def rawread(p):
 b=p.read_bytes();return json.loads(b),hashlib.sha256(b).hexdigest()
def main():
 result,digest=rawread(ROOT/'results.json');assert digest==RESULT
 rowkeys=set();entrykeys=set();inputs=set();meta=[];counts=Counter();statuses=Counter();reasons=Counter();roundrefs={'queries':{},'issued':{},'responses':{},'final':{}};assessment_totals=Counter();paired_entry_count=0
 rowfile=HERE/'old-row-index.jsonl.gz';entryfile=HERE/'old-proof-entry-index.jsonl.gz'
 with rowfile.open('xb') as rowsink,entryfile.open('xb') as entrysink:
  with gzip.GzipFile(filename='',mode='wb',fileobj=rowsink,mtime=0) as rowout,gzip.GzipFile(filename='',mode='wb',fileobj=entrysink,mtime=0) as entryout:
   for chosen in result['parts']:
    part,sha=rawread(ROOT/chosen['resultPath']);assert sha==chosen['sha256'];meta.append({'machine':chosen['machine'],'part':part['id'],'path':chosen['resultPath'],'sha256':sha,'stage':part['stage']})
    if part['stage']!='surface-all':continue
    inventory={x['path']:x for x in part['artifacts']};assert len(inventory)==len(part['artifacts']);inputs.update(canon(x) for x in part['keys'])
    for i,row in enumerate(part['rows']):
     assert set(row['key'])=={'group','input','kind','name'};key=canon(row['key']);assert key not in rowkeys;rowkeys.add(key);counts[row['comparison']]+=1
     item={'key':row['key'],'machine':chosen['machine'],'part':part['id'],'metadata':chosen['resultPath'],'part_sha256':sha,'pointer':'/rows/'+str(i),'row_canonical_sha256':hashlib.sha256(canon(row).encode()).hexdigest(),'rust':row['rust'],'lean':row['lean'],'batch':row['batch'],'comparison':row['comparison'],'reason':row['reason'],'proof':row['proof'],'witnesses':[inventory[p] for p in row['witnesses']]}
     rowout.write((canon(item)+'\n').encode())
    for i,run in enumerate(part['proofRuns']):
     officialkey={'input':[run['key']['group'],run['key']['input']],'entry':run['entry']};key=canon(officialkey);assert key not in entrykeys;entrykeys.add(key);statuses[run['assessment']['status']]+=1;reasons[str(run['assessment']['reason'])]+=1
     paired=[x for x in run['rounds'] if x['queries'] is not None and x['responses'] is not None];paired_entry_count+=bool(paired)
     for field in ['needed','proved','used','unused','undetermined','rejectedCertificates','aboveProductionLimit','comparisonLimitExceeded']:
      assessment_totals[field]+=run['assessment'][field]
     for phase in run['rounds']:
      for field in ['queries','issued','responses']:
       ref=phase[field]
       if ref is not None:
        assert inventory[ref['path']]==ref
        roundrefs[field][(chosen['machine'],part['id'],ref['path'])]=ref
     if run['final'] is not None:
      assert inventory[run['final']['path']]==run['final'];roundrefs['final'][(chosen['machine'],part['id'],run['final']['path'])]=run['final']
     item={'entry_key':officialkey,'machine':chosen['machine'],'part':part['id'],'metadata':chosen['resultPath'],'part_sha256':sha,'pointer':'/proofRuns/'+str(i),'assessment':run['assessment'],'rounds':run['rounds'],'final':run['final'],'paired_query_response_rounds':[x['round'] for x in paired],'proof_compare_answer_expansion':'raw-queries-and-responses-required' if paired else 'no-answer-rows-read-by-proof-compare-loop','query_identity_context_expanded':False,'final_exchange_stage_read':False,'meaning_or_attribution_accepted':False}
     entryout.write((canon(item)+'\n').encode())
 assert len(meta)==155 and len(rowkeys)==53694 and len(entrykeys)==53252 and len(inputs)==1832
 refs={field:[{'machine':key[0],'part':key[1],**ref} for key,ref in sorted(rows.items())] for field,rows in roundrefs.items()}
 with (HERE/'old-proof-original-references.json.gz').open('xb') as sink:
  with gzip.GzipFile(filename='',fileobj=sink,mode='wb',mtime=0) as stream:stream.write((canon({'old_head':OLD,'results_sha256':RESULT,'files':refs})+'\n').encode())
 output={'scope':'旧実metadataの全件索引。raw報告/照会/応答の意味は未読。C3実結果ではない。','old_head':OLD,'results_sha256':RESULT,'parts':meta,'surface_input_count':len(inputs),'four_field_rows':len(rowkeys),'proof_entries':len(entrykeys),'row_comparisons':dict(counts),'proof_assessment_statuses':dict(statuses),'proof_assessment_reasons':dict(reasons),'assessment_totals':dict(assessment_totals),'entries_with_paired_query_response_rounds':paired_entry_count,'entries_without_paired_rounds':len(entrykeys)-paired_entry_count,'references':{field:{'unique_part_paths':len(rows),'bytes':sum(v['bytes'] for v in rows.values()),'unique_content_hashes':len({(v['bytes'],v['sha256']) for v in rows.values()})} for field,rows in roundrefs.items()},'query_identity_definition':'(tuple(path), index, canonical(candidate))','context_sha256_definition':'SHA256(canonical({premises,goal,sorts,productionLimit,comparisonLimit}))','actual_C3_result_received':False,'attribution_complete':False,'accepted':False,'product_or_remote_execution':False,'observed_at':datetime.datetime.now().astimezone().isoformat()}
 with (HERE/'old-evidence-index-summary.json').open('x') as f:json.dump(output,f,ensure_ascii=False,indent=2);f.write('\n')
 print(json.dumps({k:v for k,v in output.items() if k!='parts'},ensure_ascii=False))
if __name__=='__main__':main()
