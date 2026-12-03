import subprocess
from pathlib import Path
from collections import Counter
import argparse

BASE = "081aec16fa1853d08e8ec08ac7ea86f7a19c33ac"
d = Path(__file__).resolve().parents[2].relative_to(Path.cwd())
parser = argparse.ArgumentParser()
parser.add_argument("--output-dir", type=Path, default=d / "k10")
args = parser.parse_args()

# ファイル全体の分類より、本文で特定した申し送りを優先する。
specific = {
    ("reviews/RV-R60.A-handling.md", "11"): "H27",
    ("r60/r60.03/results.md", "138"): "H19",
    ("r60/r60.05/results.md", "180"): "H19",
    ("r60/r60.06/results.md", "102"): "H19",
    ("r60/r60.09/results.md", "134"): "H19,H22",
    ("r60/r60.11a/results.md", "104"): "H19,H23",
    ("r60/r60.11a/results.md", "135"): "H19,H23",
    ("r60/r60.12/results.md", "173"): "H19,H20",
    ("r70/r70.14/results.md", "124"): "H02,H06",
    ("r70/r70.c-fix/results.md", "20"): "H02",
    ("r70/r70.c-fix/results.md", "32"): "H03",
    ("reviews/RV-R60.D.md", "44"): "H25",
    ("reviews/RV-R60.D.md", "123"): "H25",
    ("reviews/RV-R70.C-handling.md", "13"): "H11",
}

known={
 'r50/certificate-keys.md':'H32', 'r50/r50-l.01/key-occurrences.tsv':'H32',
 'r50/r50-l.01/key-delegations.tsv':'H32', 'r50/r50-l.01/key-notes.md':'H32',
 'r50/r50.09a/results.md':'H32','r50/r50-l.09/results.md':'H32','r50/r50-l.01/results.md':'H32',
 'r50/r50.19/results.md':'H17,H30','r50/r50.20/fconn6-results.md':'H31,H33',
 'r50/r50.20/fconn5-evaluation.md':'H31,H33','r50/r50.20v/results.md':'H31,H33',
 'r50/obligations.md':'H30,H31,H33,H34,H35','r60/results.md':'H24,H25,H26,H28,H29,H31',
 'r60/r60.02/results.md':'H27','r60/r60.04/results.md':'H21','r60/r60.08/results.md':'H19,H21',
 'r60/r60.18/results.md':'H25','r60/r60.19/results.md':'H24','r60/r60.20/results.md':'H24',
 'r60/r60.21/results.md':'H19,H20,H21,H22,H23,H24,H25,H27,H28,H30',
 'r60/r60.23/results.md':'H19,H28','r60/r60.a-fix/results.md':'H27',
 'r60/r60.d-fix/results.md':'H25','r60/r60.e-fix/results.md':'H19,H24,H28,H30',
 'r60/r60.f2/results.md':'H19,H28,H29','r60/checks.md':'H19,H20,H21,H22,H23,H24,H25,H28',
 'r60/detail.md':'H19,H23,H25,H28,H36','r60/obligations.md':'H19,H28,H36',
 'r70/checks.md':'H01-H16','r70/detail.md':'H05,H08,H11,H16,H36',
 'r70/r70.11/results.md':'H08,H09,H10,H14,H16','r70/r70.17/results.md':'H10,H11',
 'r70/r70.25/results.md':'H06,H18','r70/r70.26/results.md':'H01-H18,H28,H30',
 'r70/r70.e-fix2/results.md':'H04,H05,H06,H07','r70/r70.e-fix2/formal-check-interval-final-replay.md':'H05,H07',
 'r70/obligations.md':'H17,H30,H36','r70/results.md':'H01,H02,H04,H07,H18,H36',
 'reviews/RV-R70-stage-chatgpt.md':'H01,H04,H05,H07,H11',
 'reviews/RV-R70-stage-chatgpt-request.md':'H01,H04,H05,H07,H11',
 'reviews/RV-R70-stage-chatgpt-handling.md':'H01,H05,H07,H18',
 'reviews/RV-R70-stage-confirm.md':'H01,H07,H18',
 'reviews/RV-R70.C-handling.md':'H02,H03,H10,H11','reviews/RV-R70.C.md':'H02,H03,H10,H11',
 'reviews/RV-R70.E-handling.md':'H04,H06,H13','reviews/RV-R70.E.md':'H04,H06,H13',
 'reviews/RV-R70.B-handling.md':'H08,H14','reviews/RV-R70.B.md':'H08,H14',
 'reviews/RV-R60.F1.md':'H26,H29','reviews/RV-R60.F2.md':'H19,H28,H29',
 'reviews/RV-R60.E.md':'H19-H28,H30','reviews/RV-R60.E-handling.md':'H19-H28,H30',
 'r10a/lmr-codex/s15-handoff.md':'H35','l60/stage-results.md':'H34','l40/stage-results.md':'H35',
 'l70/h3/obligations.md':'H34,H36','l60/detail.md':'H34,H36'
}
source=subprocess.check_output(['git','grep','-n','K10',BASE,'--',str(d)],text=True).splitlines()
out=['ファイル\t行\t扱い\t対応']
tally=Counter()
for raw in source:
    _,full,n,w=raw.split(':',3)
    f=full.removeprefix(str(d)+'/')
    topic=specific.get((f,n),known.get(f,''))
    if (f.startswith(('r30/', 'u02/', 'study/','l00a.16a/')) or f=='r50/r50-e.fix/results.md'
        or (f.startswith('r50/') and 'K10.2b担当' in w)):
        kind='段名の別用途・過去の記録'
        topic=topic or '—'
    elif topic=='H32':
        kind='証明書の鍵'
    elif topic:
        kind='申し送り・同じ事項の関連記録'
    else:
        kind='比較・作業の分担の参照'
        topic='H36'
    tally[kind]+=1
    out.append(f'{f}\t{n}\t{kind}\t{topic}')
(args.output_dir/'k10-mentions.tsv').write_text('\n'.join(out)+'\n')
print(len(source),len({s.split(':',3)[1] for s in source}),dict(tally))
