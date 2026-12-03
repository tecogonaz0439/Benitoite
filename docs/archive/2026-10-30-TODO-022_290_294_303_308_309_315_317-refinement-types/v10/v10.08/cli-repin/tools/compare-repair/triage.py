#!/usr/bin/env python3
"""26候補の本文との照合結果と、実差三行の生証拠の指紋を保存する。期待を変更しない。"""
import hashlib
import json
from pathlib import Path
import os

HERE = Path(__file__).resolve().parent
SOURCE = Path(os.environ['CLI_OBSERVATIONS'])


def main():
    automatic = json.loads((HERE / 'local-auto.json').read_text())
    frozen = json.loads((SOURCE / 'expected.json').read_text())
    rows = {r['id']: r for r in frozen['rows']}
    observations = {o['id']: o for o in map(json.loads, (SOURCE / 'capture/observations.jsonl').read_text().splitlines())}
    genuine = {
        'O097/detail': '終了0・dynamic-condition改行の期待に対し、終了1・stdout空・preflight後にunexpected details改行。固定入力内の複数のAtDetail条件のいずれかが偽になった。どの条件かはこの出力だけでは不明。',
        'O101/unobserved-settings': '票はdependencyの主位置[27,37)/[144,154)を要求するが、二例のobservedDiagnosticsはWordsの[38,43)/[155,160)。件数・符号・失敗状態が同じでも、位置の契約と不一致。',
        'DET-L14/refinement-syntax-s8-range-parameter-accepted': '固定票の終了0に対し終了2。原入力にScope/Fileのimportが無く、E0332を三件、Rが範囲パラメータであるとのE0304を一件返した。入力・期待を変える判断は行わない。',
    }

    def false_reason(identifier):
        if identifier.startswith('O124/') or identifier == 'DET-L13/different-arity':
            return '固定票は拒否。抽出器が説明内の「受理例」またはリンクの「受理の変化」を先に拾ってexit0を凍結した。生出力の符号と位置は票本文どおり。'
        if identifier.startswith('O145/'):
            return '票はstatus usageErrorを明記。比較器は「使用法」の文字が無いことから終了2をcheckErrorと決め打ちした。実測はusageError/complete falseで本文どおり。'
        if identifier in ('O147/entry-and-dependencies', 'O151/without-cli'):
            return '票とpackage.bntは入口17000/40000・entryPackage。source_factsは入口main.bntの指定をsingleFileと見てpackage設定を読み落としdefault100000を凍結した。実測の入口値は票本文どおり。'
        if identifier == 'O088/resource-check':
            return '票と宣言はConsole.WriteとState。source_factsの効果名の正規表現がStateを落とした。実測は二効果で本文どおり。'
        if identifier == 'O092/mixed':
            return '票は型検査前の使用法エラーを要求し、実測も指定文言で終了2・stdout空。比較器が--preflight=jsonだけから報告ありと推測した。'
        if identifier.startswith('O106/'):
            return '票はmain.bntを主位置、package.bntを補助位置として要求。抽出器は補助の範囲もpositionへ入れ、check_rowは全部を主位置として探した。実測の主補助は票本文どおり。'
        if identifier == 'O115/file-check':
            return '票はFile.Write/Http.Connectを明記し実測も一致。source_factsは明示usesの無いmainを純粋と扱い、呼出先からの推論を考慮せずexpanded=[]を凍結した。'
        if identifier.startswith('O164/'):
            return '票のstderrには入れ子のバッククォートがあり、抽出器が最初の内側バッククォートまでのerror: unknown optionだけを凍結した。生stderr全バイトは票に明記されたエラーとusage行に一致。'
        if identifier == 'DET-L24/unreachable-name':
            return '票が「E0601/E0602は加えない」と明記する符号を抽出器が存在期待にした。実測は要求されたE0301だけ、位置[99,106)も一致。'
        raise AssertionError(identifier)

    classified = []
    for result in automatic['failures']:
        identifier = result['id']
        row, obs = rows[identifier], observations[identifier]
        evidence = {}
        for stream in ('stdout', 'stderr'):
            path = SOURCE / 'capture' / obs[stream + '_file']
            raw = path.read_bytes()
            evidence[stream] = dict(file='../../cli-observed/capture/' + obs[stream + '_file'],
                                    bytes=len(raw), sha256=hashlib.sha256(raw).hexdigest())
        inputs = []
        for placement, source in row.get('source_files', {}).items():
            before = obs.get('before_files', {}).get(placement)
            recorded = next((x for x in obs.get('input_files', []) if x.get('destination') == placement), {})
            entry = dict(placement=placement, expected_source_sha256=source['sha256'],
                         source_sha256=recorded.get('source_sha256'), before=before)
            if before and before.get('content_file'):
                raw = (SOURCE / 'capture' / before['content_file']).read_bytes()
                entry['saved_before_sha256'] = hashlib.sha256(raw).hexdigest()
                entry['saved_before_bytes'] = len(raw)
                entry['saved_content_matches_capture'] = entry['saved_before_sha256'] == before['sha256'] and len(raw) == before['bytes']
                if identifier in genuine:
                    assert entry['saved_content_matches_capture']
                    assert source['sha256'] == recorded['source_sha256'] == entry['saved_before_sha256']
            inputs.append(entry)
        classified.append(dict(id=identifier, line=row['line'],
            classification='fixed_expectation_mismatch' if identifier in genuine else 'automatic_derivation_error',
            reason=genuine[identifier] if identifier in genuine else false_reason(identifier),
            expectation=row['expectation'], frozen_assertions=row['assertions'], automatic_failures=result['failures'],
            exit_code=obs['exit_code'], streams=evidence, inputs=inputs))
    assert len(classified) == 26 and sum(r['classification'] == 'fixed_expectation_mismatch' for r in classified) == 3
    report = dict(accepted=False, formal_remote_comparison_performed=False,
                  automatic_failure_candidates=26, fixed_expectation_mismatch_rows=3, automatic_derivation_error_rows=23,
                  first_fixed_expectation_mismatch='O097/detail',
                  note='固定票本文と生バイトの机上照合で分類。期待抽出の誤り23行も自動比較結果から削除せず、受入にはしない。全137節と追加表の最終読解は別に必要。', rows=classified)
    (HERE / 'triage.json').write_text(json.dumps(report, ensure_ascii=False, indent=2) + '\n')
    print(json.dumps({k: v for k, v in report.items() if k not in ('rows', 'note')}))


if __name__ == '__main__':
    main()
