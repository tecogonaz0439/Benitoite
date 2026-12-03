"""R50.20x: compare_recheck.py の台本を作る。束縛の連なりの置き場と、F-CONN 6 の再検査の入力（方式 3 の応答）を並べる。

使い方: python3 -I make_plan.py <r50x-lean の置き場> <fconn6 の merged> <r50u-impl の fconn6-recheck> <その tsv>
"""
import json
import sys
from pathlib import Path

place, merged, recheck, tsv = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]), sys.argv[4]
for n in (8, 16, 32, 64, 72, 96):
    dirs = sorted((place / str(n)).glob("inv-*"))
    print(json.dumps(dict(name=f"refined-bind-{n}", place=str(dirs[-1]), base=n <= 32)))
lines = [l.split("\t") for l in open(tsv) if l.startswith("surface-all")]
for i, cols in enumerate(lines):
    source = merged / cols[0]
    name = cols[1].replace("/", "_")
    print(json.dumps(dict(name=f"fconn6-{i:03}-{name}", merged=str(source), part=str(source.parent / "part.json"),
                          responses=str(recheck / f"i{i:03}" / "program" / "response-0-0.json"), base=True)))
for i, cols in enumerate(lines[5:10]):
    source = merged / cols[0]
    print(json.dumps(dict(name=f"decline-{cols[1]}", merged=str(source), part=str(source.parent / "part.json"),
                          decline=True, base=True)))
