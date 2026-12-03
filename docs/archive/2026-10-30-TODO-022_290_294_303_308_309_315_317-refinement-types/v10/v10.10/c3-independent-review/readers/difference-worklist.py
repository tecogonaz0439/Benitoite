#!/usr/bin/env python3
"""二つの原報告を全項目の未読台帳へ展開する。照合や受理の判定は行わない。"""
import argparse,hashlib,json
from pathlib import Path
C3='b34f502269fa717c98150c05cc792f2a10e42012'
COMPARE_FIELDS={'version','parts','rows','files','timingOnly','differences','raw','buildsOnly','attemptP1Violations','excludedReferences'}
PROOF_FIELDS={'version','left','right','failures','totals','proved','proofUsage','entryChanges','preparation','stops','rows'}
def unique(pairs):
 d={}
 for k,v in pairs:
  if k in d:raise ValueError('duplicate JSON key: '+k)
  d[k]=v
 return d
def read(path):
 b=path.read_bytes();return json.loads(b,object_pairs_hook=unique),{'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()}
def escape(x):return str(x).replace('~','~0').replace('/','~1')
def route(report,pointer,value):
 first=pointer.split('/')[1].replace('~1','/').replace('~0','~') if pointer else ''
 if first not in (COMPARE_FIELDS if report=='compare-results' else PROOF_FIELDS):return {'kind':'未知の原欄・未判定','required':'候補の原比較器の生成規則へ戻り、既存欄へ推測で統合しない。'}
 if report=='compare-results':
  if pointer.startswith('/differences/'):
   return {'kind':'result/part/count/row原差','required':'左右results→選択resultPath→各part原SHA。rowは四欄キーで全体の同じ入力にも戻り、分割移動と行の意味を区別。'}
  if pointer.startswith('/raw/'):
   return {'kind':'原artifact差','required':'左右part.artifactsの同じpathと、そのpathが指す入力ordinalを解決。入力が違えば同一入力の別partへ戻り、対応するrawを別に読む。'}
  return {'kind':'比較母数/除外/実行履歴の全欄','required':'parts/rows/files/timingOnly/excludedReferences/buildsOnly/attemptP1Violationsを元集合と比較規則へ戻す。'}
 if pointer.startswith('/proved/gained') or pointer.startswith('/rows/onlyRight'):
  return {'kind':'件数だけの欄','required':'具体キーは本欄にない。全metadataの行集合、全該当roundのqueries/responsesとidentity/contextから母数を独立再構成する。'}
 if pointer.startswith(('/proved/','/proofUsage/','/entryChanges/','/stops/','/preparation/','/rows/')):
  return {'kind':'入口/照会/行の全差・全例外','required':'四欄行キーまたはinput+entryで左右partを特定。発行時issued/queries/responses/finalとcontext、採用候補・任意義務・証明書付き打切りを読む。'}
 return {'kind':'証明比較の母数/集計/失敗条件','required':'表層限定の規則と全入口/応答へ戻す。totalsやfailuresを受入結論としない。'}
def build(report_name,document,source):
 records=[]
 def walk(value,pointer=''):
  if isinstance(value,dict):
   if not value:records.append((pointer,'empty-object',value))
   for k,v in value.items():walk(v,pointer+'/'+escape(k))
  elif isinstance(value,list):
   if not value:records.append((pointer,'empty-array',[]))
   else:
    # 各配列要素を全文保持し、一行の中の欄を切り落とさない。
    for i,row in enumerate(value):records.append((pointer+'/'+str(i),'array-member',row))
  else:records.append((pointer,'scalar',value))
 walk(document)
 return [{'id':report_name+':'+pointer,'report':report_name,'report_sha256':source['sha256'],'json_pointer':pointer,'record_kind':kind,'raw_value':value,'routing':route(report_name,pointer,value),'review_status':'pending','left_original_refs':[],'right_original_refs':[],'basis_refs':[],'reviewer':None,'attribution':None,'accepted':False} for pointer,kind,value in records]
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--compare-results',type=Path,required=True);p.add_argument('--proof-compare',type=Path,required=True);p.add_argument('--output',type=Path,required=True);p.add_argument('--fixture',action='store_true');a=p.parse_args();assert not a.output.exists()
 comparison,cf=read(a.compare_results);proof,pf=read(a.proof_compare)
 assert isinstance(comparison['differences'],list) and isinstance(comparison['raw'],list)
 required=PROOF_FIELDS
 assert required<=set(proof)
 records=build('compare-results',comparison,cf)+build('proof-compare',proof,pf);assert len(records)==len({x['id'] for x in records})
 assert sum(x['json_pointer'].startswith('/differences/') for x in records if x['report']=='compare-results')==len(comparison['differences'])
 assert sum(x['json_pointer'].startswith('/raw/') for x in records if x['report']=='compare-results')==len(comparison['raw'])
 result={'scope':'fixture-not-C3-evidence' if a.fixture else 'unbound-draft-worklist; source intake/左右/実物は別に検証が必要','intended_candidate':C3,'sources':{'compare-results':cf,'proof-compare':pf},'actual_intake_binding_verified':False,'unmapped_report_fields':{'compare-results':sorted(set(comparison)-COMPARE_FIELDS),'proof-compare':sorted(set(proof)-PROOF_FIELDS)},'differences':len(comparison['differences']),'raw_differences':len(comparison['raw']),'records':records,'all_reviewed':False,'attribution_complete':False,'accepted':False,'product_or_remote_execution':False}
 with a.output.open('x') as f:json.dump(result,f,ensure_ascii=False,indent=2);f.write('\n')
 print(json.dumps({'records':len(records),'differences':result['differences'],'raw_differences':result['raw_differences'],'all_reviewed':False,'accepted':False}))
if __name__=='__main__':main()
