#!/usr/bin/env python3
"""公開控えの指紋、限定差分、入力不変、相対リンクを読取だけで検査する。"""
import argparse
import ast
import csv
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import re
import subprocess
import sys

C='5beeec48237a76ea28af6f566c295c8745fdfbb5'
D=Path('docs/2026-10-30-TODO-022_290_294_303_308_309_315_317-refinement-types')
V=D/'v10'
HERE=Path(__file__).resolve().parent

def sha(data):return hashlib.sha256(data).hexdigest()
def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--candidate-repo',type=Path,required=True)
    p.add_argument('--overlay',type=Path,required=True)
    p.add_argument('--supplemental-root',type=Path,action='append',default=[])
    p.add_argument('--output',type=Path,required=True)
    a=p.parse_args();overlay=a.overlay.resolve();issues=[];pending=[]
    def require(ok,label):
        if not ok:issues.append(label)
    def git(*args):return subprocess.check_output(['git','--no-optional-locks','-C',str(a.candidate_repo),*args])
    def candidate(path):return git('show',C+':'+str(path))
    old=candidate(V/'cli-expectations.md');new=(overlay/V/'cli-expectations.md').read_bytes()
    require(old==(HERE/'original/cli-expectations.md.txt').read_bytes(),'元票の全バイト保存')
    old_lines=old.decode().splitlines();new_lines=new.decode().splitlines()
    changed=[i+1 for i,(x,y) in enumerate(zip(old_lines,new_lines)) if x!=y]
    require(changed==[558,559,1025],'変更した元票の行が承認三行だけ')
    require(new_lines[:len(old_lines)]!=old_lines and new.decode().endswith('既知の実差に合わせた期待変更はこの追記に含めない。\n'),'公開追記の境界')
    before=candidate(V/'cli-inputs/sha256.tsv');after=(overlay/V/'cli-inputs/sha256.tsv').read_bytes()
    require(before==(HERE/'original/sha256.tsv').read_bytes(),'旧台帳の全バイト保存')
    sys.path.insert(0,str(HERE/'tools/repin'))
    import validation
    _,replacements,diagnostics,pair=validation.load_package(HERE/'tools/repin/sha256.tsv')
    require(after==(HERE/'tools/repin/sha256.tsv').read_bytes(),'公開台帳と実使用別台帳の同一性')
    validation.verify_ledger_pair(before,after,replacements)
    parsed=list(csv.DictReader(io.StringIO(after.decode()),delimiter='\t'))
    for r in parsed:
        path=V/r['path'] if r['path'].startswith('cli-inputs/') else Path(r['path'])
        data=candidate(path);require((sha(data),len(data))==(r['sha256'],int(r['bytes'])),'候補718根拠:'+r['path'])
    inputs=json.loads((HERE/'evidence/prestart/execution-input-verification.json').read_bytes())
    require(len(inputs)==513,'実行原本数513')
    for r in inputs:
        path=V/r['path'] if r['path'].startswith('cli-inputs/') else Path(r['path'])
        data=candidate(path);require((sha(data),len(data))==(r['sha256'],r['bytes']),'実行原本不変:'+r['path'])
    spec=importlib.util.spec_from_file_location('published_original_compare',HERE/'tools/repin/original_compare.py')
    module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
    oldrows,_=module.read_rows(HERE/'original/cli-expectations.md.txt');newrows,_=module.read_rows(overlay/V/'cli-expectations.md')
    require(len(oldrows)==len(newrows)==821,'表821行')
    changed_ids=[]
    for x,y in zip(oldrows,newrows):
        require(all(x[k]==y[k] for k in ['id','line','kind','alias_of','input','environment','argv','argv_text']),'入力・設定・argv・引用不変:'+x['id'])
        if x['expectation']!=y['expectation']:changed_ids.append(x['id'])
    require(changed_ids==[x['id'] for x in diagnostics['cases']],'期待が変わった行は承認三行だけ')
    metadata=json.loads((HERE/'source-files.json').read_bytes())
    for r in metadata:
        data=(HERE/r['file']).read_bytes();require((sha(data),len(data))==(r['published_sha256'],r['published_bytes']),'公開控えの指紋:'+r['file'])
    ast_count=0
    for file in HERE.rglob('*.py'):ast.parse(file.read_bytes());ast_count+=1
    forbidden=[rb'(?<![A-Za-z0-9_./-])/(?:Users|home)/[A-Za-z0-9_-]+/',rb'work/m\d{3}/',rb'/private/tmp/benitoite-cli-repin-plan-[A-Za-z0-9]+']
    for file in overlay.rglob('*'):
        if file.is_file():
            data=file.read_bytes()
            for pattern in forbidden:require(re.search(pattern,data) is None,'機微パス:'+str(file.relative_to(overlay)))
    links=0
    for file in overlay.rglob('*.md'):
        for target in re.findall(r'\]\(([^)]+)\)',file.read_text()):
            if target.startswith(('http:','https:','#')):continue
            path=(file.parent/target.split('#')[0]).resolve();links+=1
            try:relative=path.relative_to(overlay)
            except ValueError:issues.append('overlay外リンク:'+target);continue
            if path.exists() or any((extra/relative).exists() for extra in a.supplemental_root):continue
            exists=subprocess.run(['git','--no-optional-locks','-C',str(a.candidate_repo),'cat-file','-e',C+':'+str(relative)],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL).returncode==0
            if exists:continue
            if relative==V/'cli-results.md':pending.append(str(relative))
            else:issues.append('リンク未解決:'+str(relative))
    report=dict(candidate=C,original_document_sha256=sha(old),published_document_sha256=sha(new),old_ledger_sha256=sha(before),effective_ledger_sha256=sha(after),modified_original_document_lines=changed,changed_execution_expectations=changed_ids,ledger_pair=pair,candidate_documents_verified=718,execution_inputs_verified=513,table_rows=821,script_syntax_files=ast_count,public_copy_fingerprints_verified=len(metadata),relative_links_checked=links,issues=issues,pending_dependency_files=sorted(set(pending)),git_writes_performed=False,candidate_executed=False)
    a.output.write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps(dict(issues=issues,pending=sorted(set(pending)),scripts=ast_count,links=links),ensure_ascii=False))
    return 1 if issues else 0
if __name__=='__main__':raise SystemExit(main())
