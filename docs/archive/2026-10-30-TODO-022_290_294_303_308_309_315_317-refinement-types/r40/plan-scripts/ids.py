# units.md・units-x.md・units-lean.md で定義した単位 ID（見出しと群 F・群 L の表の行）と、各文書が参照する ID を突き合わせる。
# 対象の表記（R40.nn… と R40-L.nn…、「・.nn」で続く省略形）についての ID の存在照合だけであり、
# 依存の向き・取り込みの順・証拠のパスの正しさは確かめない（RV-R40-plan-3 の所見6）。
import re, sys, os
d = sys.argv[1]
units = "\n".join(open(os.path.join(d, f), encoding="utf-8").read() for f in ["units.md", "units-x.md", "units-v.md", "units-lean.md"])
defined = set()
for m in re.finditer(r"^### (R40(?:-L)?\.[0-9]+[a-z0-9]*)", units, re.M):
    defined.add(m.group(1))
for m in re.finditer(r"^\| (R40(?:-L)?\.[0-9]+[a-z0-9]*)(?:・\.([0-9]+[a-z0-9]*))? \|", units, re.M):
    defined.add(m.group(1))
    if m.group(2):
        pre = m.group(1).rsplit(".", 1)[0]
        defined.add(pre + "." + m.group(2))
# 「R40-L.03b〜.06」の節の表の行（x1・x2）
for m in re.finditer(r"^\| (R40-L\.[0-9]+[a-z]*)1・\.([0-9]+[a-z]*)2", units, re.M):
    defined.add(m.group(1) + "1"); defined.add(m.group(1) + "2")
defined |= {"R40.29"}
ref = re.compile(r"(R40(?:-L)?)\.([0-9]+[a-z0-9]*)((?:[・、](?:\.[0-9]+[a-z0-9]*))*)")
missing = {}
for f in ["units.md", "units-x.md", "units-v.md", "units-lean.md", "detail.md", "judgments.md", "checks.md", "obligations.md", "signatures.md", "inventory.md"]:
    text = open(os.path.join(d, f), encoding="utf-8").read()
    for line_no, line in enumerate(text.split("\n"), 1):
        for m in ref.finditer(line):
            ids = [m.group(1) + "." + m.group(2)]
            for extra in re.findall(r"\.([0-9]+[a-z0-9]*)", m.group(3)):
                ids.append(m.group(1) + "." + extra)
            for i in ids:
                if i not in defined:
                    missing.setdefault(i, []).append(f"{f}:{line_no}")
print("定義した ID の数:", len(defined))
print("定義に無い参照:", len(missing))
for k in sorted(missing):
    print(k, len(missing[k]), " ".join(missing[k][:6]))
