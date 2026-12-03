#!/usr/bin/env python3
"""既存比較器の控え。--ledger 明示時だけ、固定された再固定案を厳密に使う。"""
import argparse
import json
from pathlib import Path
import sys

import original_compare as base
import validation as v


def materialize_rows(repo,document,diagnostics):
    rows,sections=base.read_rows(document)
    cases={c['id']:c for c in diagnostics['cases']}
    encountered=[]
    for row in rows:
        row['assertions']=base.assertions(row,repo,document)
        base.source_facts(row,repo,document)
        if row['id'] in cases:
            case=cases[row['id']]
            v.require(row['line']==case['line'] and row['argv']==case['argv'],'再固定する行番号・argvが固定票と異なる')
            v.require('`'+case['placement']+'` ← `' in row['input'],'再固定する診断ケースの配置先が固定票と異なる')
            # 通常のゴールデン比較に加えて、file以外を正規化しない全構造比較を必須にする。
            row['repinned_diagnostic_case']=case
            encountered.append(row['id'])
    v.require(set(encountered)==set(cases) and len(encountered)==3,'再固定する三行が重複・欠落している')
    v.require(len(rows)==821 and len({r['id'] for r in rows})==821,'固定票の821行が重複・欠落している')
    return rows,sections


def repin_marker(origin):
    return dict(origin_sha256=v.ORIGIN_SHA256,effective_ledger_sha256=v.NEW_LEDGER_SHA256,
                diagnostic_expectations_sha256=v.DIAGNOSTICS_SHA256,
                expectation_repin_rows=origin['expectation_repin_rows'],diagnostic_occurrences=5,
                status=origin['status'],designer_decision_recorded=False,candidate_execution_performed=False)


def freeze(args):
    if args.ledger is None:
        return base.freeze(args)
    repo,doc=args.repo.resolve(),args.document.resolve()
    verification,origin,diagnostics=v.verify_candidate_inputs(repo,doc,args.ledger)
    rows,sections=materialize_rows(repo,doc,diagnostics)
    ledger=v.parse_ledger(args.ledger.read_bytes())
    data=dict(version=1,candidate=base.CANDIDATE,document=str(doc),
        document_sha256=base.digest(doc.read_bytes()),repo=str(repo),
        input_hashes={r['path']:r['sha256'] for r in ledger},input_failures=[],ready=True,
        input_verification=[dict(path=r['path'],expected_sha256=r['sha256'],expected_bytes=r['bytes'],
            actual_sha256=r['sha256'],actual_bytes=r['bytes'],okay=True) for r in ledger],
        rows=rows,sections=sections,common_text=doc.read_text().split('## 型と契約')[0],repin=repin_marker(origin))
    base.save(args.output,data)
    base.save(args.verification or args.output.with_suffix('.validation.json'),verification)
    print(json.dumps(dict(rows=len(rows),input_files=718,input_failures=[],ready=True,
        status=origin['status'],expectation_repin_rows=origin['expectation_repin_rows'],diagnostic_occurrences=5,
        output_sha256=base.digest(args.output.read_bytes()),designer_decision_recorded=False,
        candidate_execution_performed=False),ensure_ascii=False))
    return 0


def compare(args):
    frozen=json.loads(args.expected.read_text())
    if args.ledger is None:
        v.require('repin' not in frozen,'再固定した期待には--ledgerの明示と再照合が必要である')
        return base.compare(args)
    v.require('repin' in frozen,'--ledgerには同じ再固定案でfreezeした期待が必要である')
    repo,doc=Path(frozen['repo']),Path(frozen['document'])
    verification,origin,diagnostics=v.verify_candidate_inputs(repo,doc,args.ledger)
    v.require(frozen['repin']==repin_marker(origin),'凍結済みの再固定情報が正規の値と異なる')
    rows,sections=materialize_rows(repo,doc,diagnostics)
    v.require(frozen['rows']==rows and frozen['sections']==sections,'凍結済みの全行・期待・配置・argv・型契約根拠が固定票と異なる')
    v.require(frozen['common_text']==doc.read_text().split('## 型と契約')[0],'凍結済みの共通期待が固定票と異なる')
    v.require(frozen['document_sha256']==origin['source_document']['sha256'] and frozen['candidate']==v.CANDIDATE,
              '凍結済みの固定票または候補が異なる')
    ledger=v.parse_ledger(args.ledger.read_bytes())
    v.require(frozen['input_hashes']=={r['path']:r['sha256'] for r in ledger},'凍結済みの718件の指紋が正規の台帳と異なる')
    expected_verification=[dict(path=r['path'],expected_sha256=r['sha256'],expected_bytes=r['bytes'],
        actual_sha256=r['sha256'],actual_bytes=r['bytes'],okay=True) for r in ledger]
    v.require(frozen.get('input_verification')==expected_verification and frozen.get('input_failures')==[] and frozen.get('ready') is True,
              '凍結済みの718件のbytes/sha照合記録が正規の値と異なる')
    original_check=base.check_row
    def checked_row(row,obs,output_root,candidate,producer):
        result=original_check(row,obs,output_root,candidate,producer)
        if 'repinned_diagnostic_case' in row:
            name='再固定した診断の全構造・配置パス限定正規化'
            result['checked'].append(name)
            try:
                raw=base.stream_bytes(obs,'stdout',output_root)
                report=v.decode_json_unique(raw)
                v.require(isinstance(report,dict) and report.get('kind')=='checkReport','再固定の診断がcheckReportにない')
                exact=v.compare_diagnostic_structure(report.get('diagnostics'),obs.get('root',''),row['repinned_diagnostic_case'])
                result['repinned_diagnostics']=exact
            except (ValueError,TypeError,KeyError) as error:
                result['failures'].append(dict(check=name,actual=str(error)))
        return result
    base.check_row=checked_row
    try:
        status=base.compare(args)
    finally:
        base.check_row=original_check
    report=json.loads(args.output.read_text())
    report['repin']=repin_marker(origin)
    base.save(args.output,report)
    base.save(args.verification or args.output.with_suffix('.validation.json'),verification)
    return status


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    sub=parser.add_subparsers(dest='command',required=True)
    freeze_parser=sub.add_parser('freeze')
    freeze_parser.add_argument('--repo',type=Path,required=True)
    freeze_parser.add_argument('--document',type=Path,required=True)
    freeze_parser.add_argument('--output',type=Path,required=True)
    compare_parser=sub.add_parser('compare')
    compare_parser.add_argument('--expected',type=Path,required=True)
    compare_parser.add_argument('--observations',type=Path,required=True)
    compare_parser.add_argument('--reviews',type=Path)
    compare_parser.add_argument('--capture-rows',type=Path)
    compare_parser.add_argument('--output',type=Path,required=True)
    for p in (freeze_parser,compare_parser):
        p.add_argument('--ledger',type=Path)
        p.add_argument('--verification',type=Path)
    args=parser.parse_args()
    try:
        return freeze(args) if args.command=='freeze' else compare(args)
    except v.InvalidEvidence as error:
        print('再固定の前提照合に失敗: '+str(error),file=sys.stderr)
        return 2


if __name__=='__main__':
    raise SystemExit(main())
