#!/usr/bin/env python3
"""公開コピーのパスと機械識別の正規化。元SHAは別欄で保持する。"""
import re

def normalize(value,key=None):
    if isinstance(value,dict):return {k:normalize(v,k) for k,v in value.items()}
    if isinstance(value,list):return [normalize(v) for v in value]
    if not isinstance(value,str):return value
    if key=='cgroup' and value:return '<cgroup>'
    value=re.sub(r'/(?:Users|home)/[^/\s"\\]+/src/benitoite-m014/v10-c3-formal','<candidate>',value)
    value=re.sub(r'/(?:Users|home)/[^/\s"\\]+/src/benitoite-m014/v10-c3-ops','<ops>',value)
    value=re.sub(r'/(?:Users|home)/[^/\s"\\]+/src/Benitoite(?:-v10)?','<checkout>',value)
    value=re.sub(r'<checkout>/(?:[^/\s"\n]+/)*release-codex/c3-full-ops','<operator>',value)
    value=re.sub(r'<checkout>/(?:[^/\s"\n]+/)*release-codex/c3-results-live/mini-handoff[^\s"\n]*','<evidence>',value)
    value=value.replace('src/benitoite-m014/v10-c3-formal','<candidate>').replace('src/benitoite-m014/v10-c3-ops','<ops>')
    value=re.sub(r'/(?:Users|home)/[^/\s"\\]+','<home>',value)
    for a,b in [('bocaboca-m1mac','m1macmini'),('bocaboca-intelmacmini','intelmacmini'),('bocaboca-mpgz690edgew','mpgz690edgew')]:value=value.replace(a,b)
    value=value.replace('bocaboca--mpgz690edgew', 'mpgz690edgew')
    return value
