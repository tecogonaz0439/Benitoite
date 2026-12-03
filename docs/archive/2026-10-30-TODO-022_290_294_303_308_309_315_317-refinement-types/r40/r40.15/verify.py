import subprocess, time, pathlib, json, hashlib, sys
root = pathlib.Path.cwd()
record_path = pathlib.Path('/tmp/r40-verification.json')
records = json.loads(record_path.read_text()) if record_path.exists() else []
phase = sys.argv[1]
if phase == 'validate':
    import shlex
    latest = {row['label']: row for row in records}
    checked = 0
    for row in latest.values():
        if not row['label'].startswith('exact-'):
            continue
        args = shlex.split(row['command'])
        target = args[args.index('--test') + 1] if '--test' in args else 'lib'
        name = args[-1]
        listing = pathlib.Path('/tmp/r40-verify-list-' + target + '.log').read_text().splitlines()
        occurrences = listing.count(name + ': test')
        if occurrences != 1 or row['returncode'] != 0 or not any('test result: ok. 1 passed' in line for line in row['summary']):
            raise SystemExit('完全名の確認の失敗: ' + name)
        row['list_occurrences'] = occurrences
        checked += 1
    record_path.write_text(json.dumps(records, ensure_ascii=False, indent=2) + '\n')
    print('完全名の存在確認と成功確認: ' + str(checked) + ' 件（各一覧に1回、各1 passed）')
    raise SystemExit(0)
commands = []
if phase == 'exact':
    for target in ['lib', 'refinement_domains', 'desugar_export', 'stdlib_doc_examples', 'golden']:
        commands.append(('list-'+target, ['cargo','test','-p','benitoite', *(['--lib'] if target == 'lib' else ['--test',target]), '--','--list']))
    names = ['list_at_calls_follow_lean_entry','range_get_from_calls_follow_lean_entry','list_literal_lengths_follow_lean_entry','list_literal_arguments_follow_lean_entry','parenthesized_values_follow_lean_entry','range_get_from_projection_rows_follow_lean_entry','safe_list_access_returns_the_selected_element','o131_list_length','list_map_filter_bodies_check_as_user_definitions','range_checked_annotations_follow_lean_entry']
    for name in names:
        commands.append(('exact-'+name, ['cargo','test','-p','benitoite','--test','refinement_domains','--','--exact',name]))
    for name in ['typeck::effects::tests::all_standard_library_sources_are_checked_without_diagnostics','ir::desugar::tests::all_stdlib_sources_and_module_definition_order_and_names','resolve::tests::all_stdlib_sources_resolve','pipeline::tests::cli_entry_checks_reachable_standard_bodies_only','ir::desugar::tests::direct_calls_keep_value_arguments_and_bind_the_others_in_source_order','prelude::tests::composed_names_cover_standard_registrations','resolve::tests::rename_targets_resolve_in_the_current_standard_library','resolve::tests::stdlib_source_and_table_contracts']:
        commands.append(('exact-'+name.replace('::','-'), ['cargo','test','-p','benitoite','--lib','--','--exact',name]))
    for name in ['batch3::export_batch3_range','batch3::export_batch4_checked_lists','export_interval_identity','export_interval_manifest']:
        commands.append(('exact-'+name.replace('::','-'), ['cargo','test','-p','benitoite','--test','desugar_export','--','--exact',name]))
elif phase == 'all':
    for target in ['refinement_domains','desugar_export','stdlib_doc_examples','golden']:
        commands.append(('all-'+target, ['cargo','test','-p','benitoite','--test',target]))
    commands.extend([
        ('build', ['cargo','build','-p','benitoite','--all-targets']),
        ('clippy', ['cargo','clippy','-p','benitoite','--all-targets','--','-D','warnings']),
        ('fmt', ['cargo','fmt','--all','--','--check']),
    ])
elif phase == 'lib':
    commands.append(('all-lib',['cargo','test','-p','benitoite','--lib']))
else:
    raise SystemExit(2)
failed_status = 0
for label, command in commands:
    print('開始:', ' '.join(command), flush=True)
    path=pathlib.Path('/tmp/r40-verify-'+label+'.log')
    start=time.monotonic()
    with path.open('wb') as stream:
        try:
            completed=subprocess.run(['rtk','proxy',*command],stdout=stream,stderr=subprocess.STDOUT,timeout=1200)
            rc=completed.returncode
        except subprocess.TimeoutExpired:
            rc=124
    data=path.read_bytes(); output=data.decode(errors='replace')
    summary=[line for line in output.splitlines() if line.startswith('test result:') or ' tests, 0 benchmarks' in line or ' test, 0 benchmarks' in line or 'Finished `' in line]
    row=dict(label=label,command=' '.join(command),returncode=rc,seconds=round(time.monotonic()-start,2),summary=summary,size=len(data),sha256=hashlib.sha256(data).hexdigest())
    records.append(row); record_path.write_text(json.dumps(records,ensure_ascii=False,indent=2)+'\n')
    print('終了:',label,'rc='+str(rc),'秒='+str(row['seconds']),*summary,sep='\n',flush=True)
    if rc:
        failed_status = rc
    if rc==124 or (rc and label!='all-golden'):
        print(output[-7000:],flush=True)
        raise SystemExit(rc)

raise SystemExit(failed_status)
