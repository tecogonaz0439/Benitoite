#!/usr/bin/env python3
"""受領済み旧6/C3の5原本と採用pilot1原本から、2実装の限定的な意味対応を読む。"""
import hashlib,json
from pathlib import Path
R=Path(__file__).resolve().parent.parent
HERE=Path(__file__).resolve().parent
OLD=R/'c3-formal-intake/observed/old-implementation-01'
NEW=R/'c3-formal-intake/observed/implementation-c3-01'
def sha(b):return hashlib.sha256(b).hexdigest()
def load(p):return json.loads(p.read_bytes())
def diff(a,b,p=''):
 if type(a)!=type(b):yield{'pointer':p,'old':a,'c3':b}
 elif isinstance(a,dict):
  for k in sorted(set(a)|set(b)):
   pp=p+'/'+k.replace('~','~0').replace('/','~1')
   if k not in a or k not in b:yield{'pointer':pp,'old_present':k in a,'c3_present':k in b,'old':a.get(k),'c3':b.get(k)}
   else:yield from diff(a[k],b[k],pp)
 elif isinstance(a,list):
  if len(a)!=len(b):yield{'pointer':p,'old_length':len(a),'c3_length':len(b)}
  for i,(x,y)in enumerate(zip(a,b)):yield from diff(x,y,p+'/'+str(i))
 elif a!=b:yield{'pointer':p,'old':a,'c3':b}
def verified(root,ref):
 b=(root/'objects'/ref['sha256']).read_bytes();assert len(b)==ref['bytes']and sha(b)==ref['sha256'];return json.loads(b)
def main():
 oq=load(OLD/'request.json');nq=load(HERE/'implementation-c3-01.request.json');receipt=load(NEW/'receipt.json')
 assert receipt['requestSha256']==sha((HERE/'implementation-c3-01.request.json').read_bytes())
 assert receipt['objects']==receipt['references']==len(nq['files'])==5 and receipt['uniqueBytes']==sum(x['bytes']for x in nq['files'])==49221
 assert {p.name for p in(NEW/'objects').iterdir()}=={x['sha256']for x in nq['files']}
 for ref in nq['files']:verified(NEW,ref)
 bindings=load(HERE/'merge-implementation-pre-readback.json');cases=[]
 for oldpart,newpart,oldid,newid,method in [('surface-all-0005','surface-all-0002','impl:8091','impl:8094','Show[Positive].show (fn:686)'),('surface-all-0025','surface-all-0016','impl:4901','impl:4904','Read[Integer].read (fn:542)')]:
  oldrefs=[x for x in oq['files']if x['part']==oldpart];newrefs=[x for x in nq['files']if x['part']==newpart]
  def find(refs,suffix):return next(x for x in refs if x['path'].endswith(suffix))
  oc=verified(OLD,find(oldrefs,'corpus.json'));nc=verified(NEW,find(newrefs,'corpus.json'));oi,ni=oc['inputs'][0],nc['inputs'][0]
  os=verified(OLD,find(oldrefs,'scope.json'));ns=verified(NEW,find(newrefs,'scope.json'))
  ob=verified(OLD,find(oldrefs,'batch/report-0.json'))
  if newpart=='surface-all-0002':
   nr=next(x for x in bindings['already_available_raw']if x['part']==newpart);p=R/nr['local_source'];b=p.read_bytes();assert len(b)==nr['bytes']and sha(b)==nr['sha256'];nb=json.loads(b);nbref={k:nr[k]for k in('machine','part','path','bytes','sha256')}
  else:nr=find(newrefs,'batch/report-0.json');nb=verified(NEW,nr);nbref=nr
  assert oi['group']==ni['group']and oi['name']==ni['name']and len(oi['impls'])==len(ni['impls'])==1
  a,b=oi['impls'][0],ni['impls'][0];assert a['name']==oldid and b['name']==newid
  assert {k:v for k,v in a.items()if k!='name'}=={k:v for k,v in b.items()if k!='name'}
  assert a['dictParams']==a['tparams']==[]
  om=next((i,x)for i,x in enumerate(oi['definitions'])if x['name']==method);nm=next((i,x)for i,x in enumerate(ni['definitions'])if x['name']==method)
  od=next((i,x)for i,x in enumerate(oi['definitions'])if x['name'].endswith('supers ('+oldid+')'));nd=next((i,x)for i,x in enumerate(ni['definitions'])if x['name'].endswith('supers ('+newid+')'))
  mc0,mc1=om[1]['scope']['inScope'],nm[1]['scope']['inScope'];sc0,sc1=od[1]['scope']['inScope'],nd[1]['scope']['inScope']
  assert mc0['core']==mc1['core']and sc0['core']==sc1['core']
  for f in('header','body','dictParams','supers','package','method'):assert mc0['surface'][f]==mc1['surface'][f]and sc0['surface'][f]==sc1['surface'][f]
  assert sc1['surface']['body']=='empty'and sc1['core']['supers']==sc1['surface']['supers']==[]
  assert sc1['core']['header']['params']==sc1['core']['header']['eff']==[]and sc1['core']['header']['ret']=={'base':{'name':'Unit'}}and sc1['core']['body']=={'ret':{'value':{'const':{'value':'unit'}}}}
  assert sc1['surface']['method']is None and mc1['surface']['implementation']==sc1['surface']['implementation']==newid
  assert oi['classes']==ni['classes']and oi['records']==ni['records']and oi['dataTypes']==ni['dataTypes']and oi['scopeAcceptance']==ni['scopeAcceptance']
  assert {k:v for k,v in os.items()if k!='batch'}=={k:v for k,v in ns.items()if k!='batch'}
  assert {k:v for k,v in os['batch'].items()if k!='report'}=={k:v for k,v in ns['batch'].items()if k!='report'}
  assert ns['outsideNames']==ns['rustExcluded']==[]and ns['rustDiagnostic']is None and ns['original']['result']=={'ok':True}and ns['batch']['reused']==ns['batch']['additionalQueries']==0
  oo=next((i,x)for i,x in enumerate(ob['outcomes'])if x['definition']==oldid);no=next((i,x)for i,x in enumerate(nb['outcomes'])if x['definition']==newid)
  dd=list(diff(oo[1],no[1]));assert {x['pointer']for x in dd}=={'/definition','/proofExchange/basis/entry/target','/proofExchange/basis/builtinsSha256','/proofExchange/basis/corpusSha256','/proofExchange/basis/stdlibSha256'}
  assert oo[1]['proofExchange']['basis']['corpusSha256']==find(oldrefs,'corpus.json')['sha256']and no[1]['proofExchange']['basis']['corpusSha256']==find(newrefs,'corpus.json')['sha256']
  e=no[1]['proofExchange'];assert no[1]['category']=='matched'and no[1]['check']['status']=='accepted'and e['stage']=='collected'and e['reason']is None and e['round']==0
  for f in('responses','observations','rejectedCertificates','comparisonLimitExceeded','aboveProductionLimit'):assert e[f]==[]
  cases.append({'input':ni['name'],'old_implementation':a,'c3_implementation':b,'source_refs':{'old':oldrefs,'c3':newrefs,'c3_batch':nbref},'method':{'old_pointer':'/inputs/0/definitions/'+str(om[0]),'c3_pointer':'/inputs/0/definitions/'+str(nm[0]),'old':om[1],'c3':nm[1],'core_exactly_equal':True,'surface_body_header_dictParams_supers_package_method_equal':True},'supers':{'old_pointer':'/inputs/0/definitions/'+str(od[0]),'c3_pointer':'/inputs/0/definitions/'+str(nd[0]),'old':od[1],'c3':nd[1],'core_exactly_equal':True,'empty_body_and_supers_confirmed':True},'same_context_fields':{'classes':ni['classes'],'records':ni['records'],'dataTypes':ni['dataTypes'],'scopeAcceptance':ni['scopeAcceptance']},'scope':{'old':os,'c3':ns,'difference_only_batch_report_reference':True},'batch':{'old_pointer':'/outcomes/'+str(oo[0]),'c3_pointer':'/outcomes/'+str(no[0]),'old':oo[1],'c3':no[1],'all_differences':dd,'non_identity_and_origin_fields_exactly_equal':True},'whole_corpus_differences':list(diff(oc,nc)),'whole_corpus_byte_identical':False,'targeted_row_correspondence':'same class/target, exact same method core and empty supers core, same scope and judgment; explicit implementation ID renamed','whole_corpus_other_changes_accepted':False,'close_result_binding_pending':True,'formal_or_designer_acceptance':False})
 out={'candidate':'b34f502269fa717c98150c05cc792f2a10e42012','tree':'498a7086df56c14e50801f92925781d4a398b79f','merge_results_sha256':nq['resultsSha256']['c3'],'request_sha256':receipt['requestSha256'],'received_5_files_rehashed':True,'old_6_files_rehashed':True,'pilot_batch_rehashed':True,'cases':cases,'scope':'二つの旧-only四欄行と二つのC3行の限定した意味対応。原comparatorの鍵や原本を変更していない。全corpus同一や全差の許容を示さない。','limitations':['C3 corpusはv21、旧はv19。effectiveProofSteps追加、coverageViewのID、standardTable.digestの差を全列挙して保持する。','合成結果の元バイトと選択関係はclose束を受領後に再確認する。','builtins/stdlib全体や全旧新差の受入はこの2行の照合範囲に含めない。'],'all_formal_differences_attributed':False,'designer_acceptance':False}
 p=HERE/'implementation-correspondence-readback.json'
 with p.open('x')as f:json.dump(out,f,ensure_ascii=False,indent=2);f.write('\n')
 print(json.dumps({'output':p.name,'bytes':p.stat().st_size,'sha256':sha(p.read_bytes()),'cases':len(cases),'corpus_diff_counts':[len(x['whole_corpus_differences'])for x in cases]},ensure_ascii=False))
if __name__=='__main__':main()
