#!/usr/bin/env python3
"""匿名公開票の全行と集計を再読する。製品・SSH・Gitを起動しない。"""
import argparse
from collections import Counter
import json
from pathlib import Path
import re


def require(ok, message):
    if not ok:
        raise ValueError(message)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('public_json', type=Path)
    a = p.parse_args()
    raw = a.public_json.read_text()
    x = json.loads(raw)
    require(x['candidate'] == 'b34f502269fa717c98150c05cc792f2a10e42012', '実候補C3')
    require(x['tree'] == '498a7086df56c14e50801f92925781d4a398b79f', 'C3の木')
    require(x['approval_originals'] == 18, '18原票は承認票の母数')
    require(x['deletion_authorized'] is False and x['final_acceptance'] is False, '設計者の判断を代行しない')
    require(x['recursive_total_bytes'] is None, '再帰容量の未観測を維持')
    require(x['product_or_ssh_executions'] == 0, '読解は製品と機械を起動しない')
    require(len(x['hosts']) == 3 and {h['machine'] for h in x['hosts']} == {'central', 'intel', 'm1'}, '三機')
    for h in x['hosts']:
        ids = {e['id'] for e in h['entries']}
        require(len(ids) == h['entry_count'] == len(h['entries']), '直下全行と重複の不在')
        require(dict(Counter(e['kind'] for e in h['entries'])) == h['entry_kinds'], '種別の集計')
        require(dict(Counter(e['category'] for e in h['entries'])) == h['category_counts'], '分類の集計')
        require(sum(e.get('file_bytes', 0) for e in h['entries']) == h['top_level_regular_file_bytes'], '通常ファイルだけの合計')
        require(h['recursive_total_bytes'] is None and h['deletion_authorized'] is False, '容量・削除許可の区別')
        require(len({w['id'] for w in h['worktrees']}) == len(h['worktrees']), 'Git登録全行')
        for e in h['entries']:
            require(e['deletion_authorized'] is False and e['nested_content_observed'] is False, '直下観測だけの範囲')
        for w in h['worktrees']:
            require(w['worktree_cleanliness_observed'] is False and w['deletion_authorized'] is False, 'Git登録と状態の区別')
            require(w['direct_entry_id'] is None or w['direct_entry_id'] in ids, '直下IDへの参照')
            require(w['HEAD'] is None or re.fullmatch('[0-9a-f]{40}', w['HEAD']), 'Git候補の原識別')
    require(sum(h['entry_count'] for h in x['hosts']) == x['total_direct_entries'], '全機直下の合計')
    require(sum(len(h['worktrees']) for h in x['hosts']) == x['total_git_registered_records'], '全機Git登録の合計')
    require(not any(s in raw for s in ['/Users/', '/home/', '/Volumes/', 'work/m014/', 'mpgz690edgew', 'intelmacmini', 'm1macmini']), '個人・機械の生パスを公開しない')
    forbidden = {'uid', 'gid', 'inode', 'device', 'hostname', 'base', 'original_name', 'original_snapshot_private_path', 'branch', 'raw'}

    def walk(v):
        if isinstance(v, dict):
            require(not (set(v) & forbidden), '私的な識別値の欄を公開しない')
            for child in v.values():
                walk(child)
        elif isinstance(v, list):
            for child in v:
                walk(child)
    walk(x)
    print(json.dumps(dict(public_residue_readback=True, direct_entries=x['total_direct_entries'], git_registered_records=x['total_git_registered_records'], deletion_authorized=False, product_or_ssh_executions=0)))


if __name__ == '__main__':
    main()
