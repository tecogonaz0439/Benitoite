#!/usr/bin/env python3
"""15件の差へ、候補前のレビューと固定票の個別行を対応させる。"""
import json
import re
from pathlib import Path
import subprocess
from collect import HERE, REPO, C, DOC, git, sha, save

CHANGE = DOC.rsplit('/v10/', 1)[0]
REV = CHANGE+'/reviews/'

NARRATIVES = {
 1: ('合流の範囲の解決を、位置を集める・同値類を決める・同じ型を結ぶ三段へ改め、閉路・枝順・種類の混在・作業上限を扱った。',
     '固定票が直接根拠に使う DET-L13/different-arity の flow_inner と render_failure、DET-L23 の未確定型の報告の規則を変更した差ではない。固定入力や E0402/E0407 の具体的な期待を変更する根拠にはしない。',
     'referent_update', [('RV-V10.07-join-c.md', 129, 153)]),
 2: ('R10b.20 の narrow の拒否期待を E0401 から E0519 へ改めた。共有する範囲を注釈が /data/a に決めるため /data/b の検査を覆わない。別の差は標準の rest の注記だけ。',
     '固定票がこのファイルから引用する decimal add has no relation、function_positions_follow_f3、try_expected_types_follow_o068、impossible_arm_is_still_checked は変更されていない。narrow はこのCLI固定票にコピーされていない。固定CLIの符号をE0519へ置換しない。',
     'referent_update', [('RV-V10.07-join-c.md',129,153), ('RV-V10.07-perf-index-lean.md',93,97)]),
 3: ('E0481 の診断注記の照会使用数が二箇所とも6202から6203へ変わった。使用数が増えたのは listValueLength の形を見る一歩。',
     'O161/refinement-e0481-coefficient-representation と同-details（558・559行）。DET-L17の同名引用も対象。診断全文を参照するため2件とも明示的な再固定が必要。拒否、終了2、E0481二件、主位置[373,374)/[555,556)、representation=2、stepsExceeded=0、入口100000/defaultと関数50000/functionは維持する。',
     'diagnostic_expectation_refreeze', [('RV-V10.07-listlen.md',38,38),('RV-V10.07-listlen.md',48,56),('RV-V10.07-listlen-handling.md',5,9)]),
 4: ('E0474の known facts 注記一箇所から List.length([0, 1]) = 2 を削除した。長さの事実を問い合わせの前提へ注入せず、必要なときに検査される補題の葉で与える変更による。',
     'O114/refinement-o069-standard-signature（1025行）。診断全文を参照するため明示的な再固定が必要。終了2、E0474一件、主位置[148,149)、message、primary/secondary、反例その他のnotes、helpsは維持する。',
     'diagnostic_expectation_refreeze', [('RV-V10.07-listlen.md',30,39)]),
 5: ('o131_list_length にsortのない要素のリストを扱う二行を追加。別の List map/filter 本体の試験を、rest/accからget/n/i/accによる添字走査へ変更し、その負例を入れ替えた。',
     'O124〜O144、O167、DET-L21、DET-L25が引用する。o131の既存行は維持され、追加二行は固定CLI入力にない。変更した list_map_filter_bodies_check_as_user_definitions は固定票の引用名・入力にない。固定票の既存入力を新しい試験の列へ入れ替えず、そのまま実行する。',
     'referent_update', [('RV-V10.07-perf-index-lean.md',93,99),('RV-V10.07-perf-index-lean-handling.md',40,51),('RV-V10.07-readable.md',30,45),('RV-V10.07-readable-handling.md',3,11)]),
 6: ('注釈のない検査済みの値とTopの合流、順序の入替え、異なる閉じた範囲、Atの対照の試験を追加した。',
     '固定票のO166が引用するlegacy_api_never_returns_atとlegacy_relative_dynamic_input_is_invalid_targetは変更されていない。固定票のlegacyの実行値、符号・位置を変更しない。',
     'referent_update', [('RV-V10.07-join-c.md',135,153)]),
 7: ('List.map/filterの内部本体の四引数を五引数へ変更し、添字・長さ・累積の不変条件と、応答仮定を八から十二へ揃えた。残りはkinded/visibility boundaryの語の訂正。',
     'O124〜O144・O166・O167・DET-L01〜31・DET-R15の根拠参照。内部の本体の形式化に関する変更であり、公開map/filterの型と結果長の契約は維持される。固定票の型・符号・位置を変更する根拠にはしない。',
     'referent_update', [('RV-V10.07-perf-index-lean.md',70,81),('RV-V10.07-perf-index-lean-handling.md',3,11),('RV-D10-gemini-merge.md',18,24)]),
 8: ('ASTの説明のdoc commentsをdocumentation commentsへ揃えた一箇所。',
     'DET-L14/DET-R14の属性の配置と診断の根拠。属性の保持、位置、引数の規則に変更はない。固定CLIの期待は変更不要。',
     'referent_update', [('RV-D10-gemini-merge.md',59,80)]),
 9: ('外部宣言の参照見出しをVerificationからMatchingへ、コアの参照見出しをModulesへ訂正した。',
     'O107とDET-R14の参照。解決器の表の内容や可視性の規則を変えず、参照先の名前を合わせた。固定CLIの期待は変更不要。',
     'referent_update', [('RV-D10-gemini-merge.md',18,39)]),
 10: ('sortを持たない参照可能な値の扱い、リスト長の事実の注入廃止、listValueLengthの直接の葉と探索での適用条件を追記。残りは用語と参照、blockの残りの文脈の説明を訂正した。',
      'O124〜O161とDET-L20/23の参照。E0474/E0475/E0481の符号・主位置の表、既定100000、関数/引数/依存の上限選択は変わらない。診断全文への具体的影響は本台帳3・4に限定して別に再固定する。',
      'referent_update', [('RV-V10.07-listlen.md',30,39),('RV-V10.07-listlen.md',48,56),('RV-V10.07-listlen-handling.md',5,9),('RV-V10.07-readable-handling.md',3,11),('RV-D10-gemini-merge.md',59,80)]),
 11: ('projectをproject entryへ、preflightをpreflight reportへ揃え、起点を固定することを英語版へ補った。',
      'O085/O092/O093/O094/O097。root/cwd/HOME/登録の一度の解決、未束縛の扱い、R0302と報告の前後関係に変更はない。固定CLIの期待は変更不要。',
      'referent_update', [('RV-D10-gemini-merge.md',59,80),('RV-D10-gemini-merge.md',145,156)]),
 12: ('List.tailの内部head offset上限を31から1023へ、map/filterの内部本体を添字走査へ変更し、計算量の説明をO(n log n)に訂正した。',
      'O092/O093/O094/O097/O110のScope、O138のList.at、DET-L20の名称解決の参照。これらの当該規則と公開map/filter署名は不変。固定票の出力・契約・効果・位置を変更しない。',
      'referent_update', [('RV-V10.07-perf-tail.md',53,68),('RV-V10.07-perf-index-lean.md',93,99),('RV-V10.07-perf-index-lean-handling.md',40,51)]),
 13: ('project entry、single-file entry、settings file、exit statusへ語を揃えた。',
      'O082〜O164のCLI形式・上限・入口の参照。JSONの鍵・数値・版、入口選択、非実行報告、上限の出どころ、終了2の規則は不変。固定CLIの期待は変更不要。',
      'referent_update', [('RV-D10-gemini-merge.md',59,80)]),
 14: ('settings file、refinement type、exit statusへ語を揃えた。',
      'O095/O100/O106/O109/O120/O155/O162/O164。設定の鍵・優先順、0.0.14の移行案内、packageの編集・hash・終了状態の規則は不変。固定CLIの期待は変更不要。',
      'referent_update', [('RV-D10-gemini-merge.md',59,80)]),
 15: ('preflightをpreflight reportsへ揃えた一箇所。',
      'O156のσ・隔離・権限・情報フローの保証範囲。保証の追加や削除はない。固定CLIの期待は変更不要。',
      'referent_update', [('RV-D10-gemini-merge.md',59,80)])
}


def evidence(name, first, last):
    path = REV+name
    commit = git('log', '-1', '--format=%H', C, '--', path).decode().strip()
    data = git('show', commit+':'+path)
    assert git('rev-parse', commit+':'+path) == git('rev-parse', C+':'+path)
    subprocess.run(['git','-C',str(REPO),'merge-base','--is-ancestor',commit,C],check=True)
    save(HERE/'reviews'/name, data)
    lines = data.decode().splitlines()
    return dict(path=path, commit=commit, blob=git('rev-parse',commit+':'+path).decode().strip(),
                sha256=sha(data), first_line=first, last_line=min(last,len(lines)),
                excerpt='\n'.join(lines[first-1:last]), candidate_ancestor=True)


def rust_function(text, name):
    match = re.search(r'^(\s*)(?:pub(?:\([^\n]*?\))?\s+)?fn '+re.escape(name)+r'\b',text,re.M)
    if not match:
        return None
    indent = match[1].replace('\n','')
    rest = text[match.end():]
    boundary = re.search(r'^'+re.escape(indent)+r'(?:#\[test\]|(?:pub(?:\([^\n]*?\))?\s+)?fn\s+)',rest,re.M)
    chunk = text[match.start():match.end()+(boundary.start() if boundary else len(rest))]
    # 次の関数の属性・説明を含めないよう、最後の閉じ波括弧までに限る。
    end = chunk.rfind('\n'+indent+'}')
    return chunk[:end+len(indent)+2].strip() if end >= 0 else chunk.strip()


def main():
    rows = json.loads((HERE/'drift.json').read_text())
    ledger_path = DOC.replace('cli-expectations.md','cli-inputs/sha256.tsv')
    ledger_commits = git('log','--format=%H',C,'--',ledger_path).decode().splitlines()
    ledgers = {v:git('show',v+':'+ledger_path).decode().splitlines() for v in ledger_commits}
    for row in rows:
        index = row['index']
        summary, impact, decision, refs = NARRATIVES[index]
        row.update(change_summary=summary, cli_expectation_impact=impact, proposed_handling=decision,
                   independent_cli_observation_used=False,
                   independent_review_evidence=[evidence(*ref) for ref in refs],
                   required_action=('候補前のレビューで確認済みの具体差に限り診断期待を明示的に再固定し、その指紋を更新する。今回の差分照合を取りまとめが独立に確認するまで採取を始めない。' if decision.startswith('diagnostic')
                                    else '固定CLIの期待値は維持する。候補前の変更・レビューと当該根拠の対応を確認したうえで、根拠の版または指紋の更新を明記する。新しいCLI観測で正当化しない。'))
        names = {1:['flow_inner','render_failure'],
                 2:['function_positions_follow_f3','try_expected_types_follow_o068','impossible_arm_is_still_checked'],
                 6:['legacy_api_never_returns_at','legacy_relative_dynamic_input_is_invalid_target']}.get(index,[])
        row['unchanged_rust_anchors'] = []
        for name in names:
            old = rust_function((HERE/f'{index:02d}'/'fixed').read_text(),name)
            new = rust_function((HERE/f'{index:02d}'/'candidate').read_text(),name)
            row['unchanged_rust_anchors'].append(dict(name=name, found=old is not None and new is not None,
                equal=old == new if old is not None else None, old_sha256=sha(old.encode()) if old else None,
                candidate_sha256=sha(new.encode()) if new else None))
        for n, commit in enumerate(ledger_commits):
            matching = next((line for line in ledgers[commit] if line.endswith('\t'+row['path'])), None)
            if not matching or not matching.startswith(row['expected_sha256']+'\t'):
                continue
            older = ledger_commits[n+1] if n+1 < len(ledger_commits) else None
            old_match = next((line for line in ledgers[older] if line.endswith('\t'+row['path'])), None) if older else None
            if old_match != matching:
                row['cli_ledger_entry_fixed_commit'] = commit
                row['cli_ledger_entry_line'] = matching
                break
        if index in (3,4):
            old = [json.loads(x) for x in (HERE/f'{index:02d}'/'fixed').read_text().splitlines() if x]
            new = [json.loads(x) for x in (HERE/f'{index:02d}'/'candidate').read_text().splitlines() if x]
            row['diagnostic_invariants'] = dict(count_equal=len(old)==len(new),
                codes_equal=[d['code'] for d in old]==[d['code'] for d in new],
                severity_equal=[d['severity'] for d in old]==[d['severity'] for d in new],
                messages_equal=[d['message'] for d in old]==[d['message'] for d in new],
                primary_equal=[d['primary'] for d in old]==[d['primary'] for d in new],
                secondary_equal=[d['secondary'] for d in old]==[d['secondary'] for d in new],
                helps_equal=[d['helps'] for d in old]==[d['helps'] for d in new])
        if index in (10,11):
            path = CHANGE+'/d10/en/batches/G07.md'
            commit = git('log','-1','--format=%H',C,'--',path).decode().strip()
            data = git('show',commit+':'+path)
            save(HERE/'reviews/G07.md',data)
            row['post_review_handling_evidence'] = dict(path=path,commit=commit,blob=git('rev-parse',commit+':'+path).decode().strip(),sha256=sha(data),
                status='既存の独立レビューの軽1・軽2に従った処置記録。G07自体に別の独立レビューがあるとは確認していない。')
    save(HERE/'drift.json',(json.dumps(rows,ensure_ascii=False,indent=2)+'\n').encode())
    save(HERE/'drift.jsonl', ''.join(json.dumps(r,ensure_ascii=False)+'\n' for r in rows).encode())
    report = ['# V10.08 固定根拠の15件の差', '',
      'CLI の入力と根拠の台帳 718 件のうち、15 件のSHA-256が候補 C と異なる。候補のCLIは起動せず、Gitに保存された当時のファイル、候補Cのファイル、候補前に保存された独立レビューを比較した。15件それぞれで台帳の期待SHA-256に一致する履歴上のblobを特定した。全ての差分を01〜15のchange.diffへ保存し、元と候補のバイト列もfixed/candidateに保存した。', '',
      '固定CLIの期待に具体的な変更が必要なのは診断の2件である。残り13件は根拠のファイル全体が変わったものであり、今回の差から固定CLIの具体的な受理・拒否、符号、位置、契約や出力を変更しない。13件に本番の実装変更や形式化の変更がないという意味ではない。個別の変更と既存レビューを以下に対応させる。', '',
      '2つの診断差について、旧CLI台帳とは別の形式化の期待台帳で新版が照合されていた。レビューが「台帳」と呼ぶものをCLIのsha256.tsvと取り違えない。既存のレビューは新版の診断差の独立した根拠にはなるが、CLI固定票の再固定手続きが既に済んだことにはならない。', '',
      '| # | ファイル | 期待への影響と処置案 |', '|---|---|---|']
    for r in rows:
        report.append(f"| {r['index']:02d} | `{r['path']}` | {'診断期待の明示的な再固定が必要' if r['proposed_handling'].startswith('diagnostic') else '既存期待を維持し、根拠の版・指紋の処置を明記する'} |")
    for r in rows:
        report += ['',f"## {r['index']:02d} `{r['path']}`",'',r['change_summary'],'',r['cli_expectation_impact'],'',
          f"CLI台帳へこの指紋が入ったコミット: `{r.get('cli_ledger_entry_fixed_commit')}`。期待SHAに一致する確認版: `{r['fixed_reference_commit']}`、blob `{r['fixed_blob']}`。候補Cのblob: `{r['candidate_blob']}`。",'',
          f"期待SHA-256 `{r['expected_sha256']}`（{r['fixed_bytes']}バイト）、候補SHA-256 `{r['candidate_sha256']}`（{r['candidate_bytes']}バイト）。[全差分]({r['diff_file']})。",'',
          '固定票の直接参照: '+', '.join(f"{x['section']} L{x['line']}" for x in r['fixed_expectation_references'])+'。','',
          '候補前の根拠:']
        for e in r['independent_review_evidence']:
            report.append(f"- [{Path(e['path']).name}](reviews/{Path(e['path']).name}) L{e['first_line']}〜{e['last_line']}。記録コミット `{e['commit']}`、blob `{e['blob']}`、SHA-256 `{e['sha256']}`。候補Cの祖先であり、候補Cに同じblobが保存されている。")
        report += ['',r['required_action']]
        if r.get('unchanged_rust_anchors'):
            report += ['','固定票が参照する関数の抜粋の比較: `'+json.dumps(r['unchanged_rust_anchors'],ensure_ascii=False)+'`。']
        if r.get('post_review_handling_evidence'):
            e=r['post_review_handling_evidence']
            report += ['',f"レビュー後の語句の処置: [G07.md](reviews/G07.md)、コミット `{e['commit']}`、blob `{e['blob']}`、SHA-256 `{e['sha256']}`。{e['status']}"]
        if 'diagnostic_diff' in r:
            report += ['', 'JSON構造の全差:','', '```json',json.dumps(r['diagnostic_diff'],ensure_ascii=False,indent=2),'```','',
                       '符号・severity・本文・主位置・補助位置・helpsの一致: `'+json.dumps(r['diagnostic_invariants'],ensure_ascii=False)+'`。']
    report += ['', '## 具体的な再固定案', '',
      '1. O161の二行は、既に独立レビューで確認された6202→6203の注記二箇所だけを新版の診断期待に採る。主位置・件数・上限・表のその他の条件は保つ。根拠をコミットffb1d6337の診断blobと、RV-V10.07-listlenの照合記録に固定する。',
      '2. O114のstandard-signatureは、known factsから明示のList.length([0, 1]) = 2を除いた新版の診断期待に採る。匿名の事実の件数、E0474、位置、反例その他の欄は保つ。根拠をコミット049d6c2c5の診断blobと、RV-V10.07-listlenの照合記録に固定する。',
      '3. 残り13件は上記の差分と各既存レビューを確認して根拠の版を記録する。現行の説明を参照するなら候補Cの指紋へ更新する。過去のまま参照するなら当時のcommit/blobを明示して根拠の写しを固定する。候補Cの実ファイルを旧SHAと一致したことにはしない。',
      '4. この処置案と2件の診断全文差を取りまとめが独立に照合し、必要な再固定と台帳更新を正式な記録へ反映する。その後に初めて前提照合をやり直す。CLIの採取・比較を緩めず、候補の出力による期待更新は行わない。','',
      'この調査は正式ツリー・既存の期待・台帳を編集していない。CLIの新たな実行や、ビルド・テストも行っていない。']
    save(HERE/'report.md', ('\n'.join(report)+'\n').encode())
    print(json.dumps([dict(index=r['index'],ledger_fixed=r.get('cli_ledger_entry_fixed_commit'),handling=r['proposed_handling'],
                          reviews=[e['commit'][:9]+':'+Path(e['path']).name for e in r['independent_review_evidence']]) for r in rows],ensure_ascii=False,indent=2))


if __name__ == '__main__':
    main()
