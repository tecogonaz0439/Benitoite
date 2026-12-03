#!/usr/bin/env python3
"""再固定案の共通検証。候補のCLI出力を参照しない関数と診断の全構造比較。"""
import hashlib
import json
from pathlib import Path
import re
import subprocess

ORIGIN_SHA256='6adc5d3ddcacb7f93c022e4d2ebc7dbc0c1170ca13f4d008271ef1f2b9b713ab'
REPLACEMENTS_SHA256='25360748353884dca06def5aca223336fcbed0575f620b012069760e6f52d5db'
OLD_LEDGER_SHA256='51e961df44d639d4147dc90827941076dbc09145a2fee2099079f8c9deb3550b'
NEW_LEDGER_SHA256='a259f0296a24c3a9f75ddf7e398a2ad019c7c4079d104375faa555f7feb98e82'
DIAGNOSTICS_SHA256='4324466436ed0b6e882aedb9da8200d7d113d734bad48b0bf21bd412b51f5f96'
CANDIDATE='5beeec48237a76ea28af6f566c295c8745fdfbb5'
CANDIDATE_TREE='bad2d429426c76af67f4235f1d95b2afaded61d4'


class InvalidEvidence(ValueError):
    pass


def require(condition, message):
    if not condition:
        raise InvalidEvidence(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def parse_ledger(data):
    require(data.endswith(b'\n') and b'\r' not in data, '台帳の改行形式が異なる')
    lines=data.decode('utf-8').splitlines()
    require(bool(lines) and lines[0]=='sha256\tbytes\tpath','台帳の見出しが異なる')
    rows=[]
    for index,line in enumerate(lines[1:],2):
        fields=line.split('\t')
        require(len(fields)==3,'台帳の列数が異なる: '+str(index))
        sha,size,path=fields
        require(re.fullmatch('[a-f0-9]{64}',sha) is not None and re.fullmatch('0|[1-9][0-9]*',size) is not None,
                '台帳の指紋またはbytesが不正: '+str(index))
        require(bool(path) and not Path(path).is_absolute() and '..' not in Path(path).parts,
                '台帳のパスが不正: '+str(index))
        rows.append(dict(line=index,sha256=sha,bytes=int(size),path=path))
    require(len(rows)==718,'台帳の行数が718ではない')
    require(len({r['path'] for r in rows})==718,'台帳のパスの重複')
    return rows


def verify_ledger_pair(original,effective,replacements):
    """I/Oを持たない共有関数。15組の表以外の差を一切認めない。"""
    require(digest(original)==OLD_LEDGER_SHA256,'元台帳のSHA-256が異なる')
    require(digest(effective)==NEW_LEDGER_SHA256,'新台帳のSHA-256が異なる')
    canonical=(json.dumps(replacements,ensure_ascii=False,separators=(',',':'))+'\n').encode()
    require(digest(canonical)==REPLACEMENTS_SHA256,'正規の15置換組に差がある')
    before,after=parse_ledger(original),parse_ledger(effective)
    require(len(replacements)==15,'正規の置換組が15ではない')
    require(len({r['path'] for r in replacements})==15 and len({r['line'] for r in replacements})==15,
            '正規の置換組の行番号またはパスが重複')
    by_line={r['line']:r for r in replacements}
    differences=[]
    for old,new in zip(before,after):
        require((old['line'],old['path'])==(new['line'],new['path']),'台帳の行番号・並び・パスが異なる')
        change=by_line.get(old['line'])
        if change:
            require(change['path']==old['path'],'置換組のパスが行と異なる')
            for side,row in (('old',old),('new',new)):
                require((change[side]['sha256'],change[side]['bytes'])==(row['sha256'],row['bytes']),
                        '置換組の'+side+'の指紋またはbytesが異なる: '+old['path'])
            require(old!=new,'置換を指定した行に差がない')
            differences.append(old['line'])
        else:
            require(old==new,'703件の変更禁止行に差がある: '+old['path'])
    require(differences==[r['line'] for r in replacements],'正規の置換行順または件数が異なる')
    return dict(rows=718,changed=15,unchanged=703,changed_lines=differences,
                original_sha256=digest(original),effective_sha256=digest(effective))


def load_package(ledger):
    """台帳と併置されたoriginと事前に固定した表を検証する。"""
    ledger=Path(ledger).resolve(strict=True)
    directory=ledger.parent
    origin_data=(directory/'origin.json').read_bytes()
    require(digest(origin_data)==ORIGIN_SHA256,'origin.jsonの固定SHA-256が異なる')
    origin=json.loads(origin_data)
    table_data=(directory/'replacements.json').read_bytes()
    require(digest(table_data)==REPLACEMENTS_SHA256,'正規の置換表の固定SHA-256が異なる')
    table=json.loads(table_data)
    require(origin['replacements']==table,'originと正規の置換組が異なる')
    original=(directory/'original-sha256.tsv').read_bytes()
    effective=ledger.read_bytes()
    result=verify_ledger_pair(original,effective,table)
    diagnostics_data=(directory/'diagnostic-expectations.json').read_bytes()
    require(digest(diagnostics_data)==DIAGNOSTICS_SHA256,'診断事前期待の固定SHA-256が異なる')
    diagnostics=json.loads(diagnostics_data)
    require(diagnostics['candidate']==CANDIDATE and diagnostics['refrozen_rows']==3 and diagnostics['diagnostic_occurrences']==5,
            '診断事前期待の候補または件数が異なる')
    require([c['id'] for c in diagnostics['cases']]==origin['expectation_repin_rows'],'再固定行が正規の三行と異なる')
    require(sum(len(c['expected_diagnostics']) for c in diagnostics['cases'])==5,'診断出現が五件ではない')
    require(origin['original_ledger']['sha256']==digest(original) and origin['effective_ledger']['sha256']==digest(effective),
            'originの新旧指紋が異なる')
    require(origin['candidate']==CANDIDATE and origin['candidate_tree']==CANDIDATE_TREE,'候補HEAD/木が正規の値と異なる')
    return origin,table,diagnostics,result


def git(repo,*argv):
    return subprocess.check_output(['git','--no-optional-locks','-C',str(repo),*argv],stderr=subprocess.PIPE)


def verified_path(repo,document,name):
    base=document.parent if name.startswith('cli-inputs/') else repo
    path=(base/name).resolve(strict=True)
    require(path.is_relative_to(repo),'根拠ファイルが候補の作業木外を指す: '+name)
    require(path.is_file(),'根拠が通常ファイルではない: '+name)
    return path


def verify_candidate_inputs(repo,document,ledger):
    """HEAD/木、元台帳・固定票、15組の旧新blob、718実ファイルを必須とする。"""
    repo=Path(repo).resolve(strict=True)
    document=Path(document).resolve(strict=True)
    origin,table,diagnostics,pair_result=load_package(ledger)
    head=git(repo,'rev-parse','HEAD').decode().strip()
    tree=git(repo,'rev-parse','HEAD^{tree}').decode().strip()
    require(head==CANDIDATE and tree==CANDIDATE_TREE,'候補の実HEAD/木が固定候補Cと異なる')
    for flags in ([],['--cached']):
        require(subprocess.run(['git','--no-optional-locks','-C',str(repo),'diff',*flags,'--quiet','HEAD','--'],
                               stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL).returncode==0,
                '候補の追跡済み作業木またはindexにHEADとの差がある')
    require(document==repo/origin['source_document']['path'],'固定票の配置が異なる')
    for kind in ('source_document','original_ledger'):
        record=origin[kind]
        path=repo/record['path']
        require(path.is_file(),'固定票または元台帳がない: '+record['path'])
        data=path.read_bytes()
        require((digest(data),len(data))==(record['sha256'],record['bytes']),kind+'の実バイトが異なる')
        blob=git(repo,'rev-parse',CANDIDATE+':'+record['path']).decode().strip()
        require(blob==record['blob'] and git(repo,'cat-file','blob',blob)==data,kind+'の候補blobが異なる')
    histories=[]
    for row in table:
        for side in ('old','new'):
            info=row[side]
            blob=git(repo,'rev-parse',info['commit']+':'+row['path']).decode().strip()
            data=git(repo,'cat-file','blob',blob)
            require(blob==info['blob'] and (digest(data),len(data))==(info['sha256'],info['bytes']),
                    '履歴の旧新blob・指紋・bytesが異なる: '+row['path']+'/'+side)
        require(git(repo,'rev-parse',CANDIDATE+':'+row['path']).decode().strip()==row['new']['blob'],
                '候補Cのblobが正規の置換後blobではない: '+row['path'])
        for commit in [row['old']['commit'],row['new']['commit'],*row['review_commits']]:
            require(subprocess.run(['git','--no-optional-locks','-C',str(repo),'merge-base','--is-ancestor',commit,CANDIDATE],
                                   stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL).returncode==0,
                    '根拠のコミットが候補Cの祖先ではない: '+commit)
        histories.append(dict(line=row['line'],path=row['path'],old_blob=row['old']['blob'],new_blob=row['new']['blob']))
    actual=[]
    for row in parse_ledger(Path(ledger).read_bytes()):
        data=verified_path(repo,document,row['path']).read_bytes()
        require((digest(data),len(data))==(row['sha256'],row['bytes']),'718件の実入力の指紋またはbytesが異なる: '+row['path'])
        actual.append(dict(path=row['path'],bytes=len(data),sha256=digest(data)))
    for case in diagnostics['cases']:
        data=(repo/case['input_source']).read_bytes()
        require((digest(data),len(data))==(case['input_sha256'],case['input_bytes']),'診断ケースの入力が固定原本と異なる')
    return dict(version=1,origin_sha256=ORIGIN_SHA256,ledger_sha256=NEW_LEDGER_SHA256,
        candidate=head,candidate_tree=tree,document_sha256=origin['source_document']['sha256'],
        ledger_pair=pair_result,old_new_blobs=histories,input_verification=actual,
        inputs_verified=True,proposal_status=origin['status'],designer_decision_recorded=False,
        tracked_worktree_clean=True,candidate_execution_performed=False),origin,diagnostics


def decode_json_unique(data):
    def unique(pairs):
        result={}
        for key,value in pairs:
            require(key not in result,'JSONに同じ鍵が重複: '+key)
            result[key]=value
        return result
    return json.loads(data,object_pairs_hook=unique)


def normalize_diagnostic_paths(value,root,case):
    """file欄だけを配置名へ正規化する。本文・label等にあるroot文字列は変更しない。"""
    if isinstance(value,list):
        return [normalize_diagnostic_paths(v,root,case) for v in value]
    if not isinstance(value,dict):
        return value
    out={}
    for key,child in value.items():
        if key=='file':
            allowed={case['placement']}
            if root:
                allowed.add(str(Path(root)/case['placement']))
            require(child in allowed,'診断のfileが固定した配置名・root付き配置名と異なる: '+str(child))
            out[key]=case['placement']
        else:
            out[key]=normalize_diagnostic_paths(child,root,case)
    return out


def compare_diagnostic_structure(observed,root,case):
    """順序と重複を保った全構造の比較。二件×二行＋一件を独立に照合する。"""
    require(isinstance(observed,list),'診断欄が配列ではない')
    normalized=normalize_diagnostic_paths(observed,root,case)
    require(normalized==case['expected_diagnostics'],'診断の全構造が事前期待と異なる: '+case['id'])
    return dict(id=case['id'],diagnostic_count=len(observed),full_structure_equal=True,
                normalization='file欄のroot付き配置名だけ',placement=case['placement'])
