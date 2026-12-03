# units.md・units-x.md・units-lean.md の「###」の単位の見出しと「依存」の欄から、
# 判断（J-R40-n）の回答を待たずに今起動できる単位を機械的に求める（RV-R40-plan-claude の処置の確認の C4）。
# 規則:
# - 見出しか依存の欄に J-R40-n を含む単位、本文に「J-R40-n の回答」を含む単位は、判断を待つ。
#   ただし judgments.md の「設計者の回答」の表に行のある判断は回答済みとして待たない（J-R40-22 の追加で直した）。
#   ただし「J-R40-n の回答（未回答なら推す案…）」は待たない。
# - 依存の欄は、括弧の外の最初の「。」までを読む（後ろの文は取り込みの時期などの説明）。
# - 依存の欄の「群 B〜D」のような群の依存は、起動を妨げるものとして数える。
# - 依存の欄の単位 ID のうち、直後に「（取り込みの条件」と書いたものは起動を妨げない。済みの単位も妨げない。
# - それ以外の依存の単位が全て「今起動できる」なら、その単位も今起動できる（推移の閉包）。
# - 「〜」の範囲（R40.35a〜.35c など）は、定義の順で両端の間の ID に展開する。
# 表の行で定義した単位（群 F、R40-L.03b〜.06 の x1・x2）は、見出しの節が J-R40-2 の案 A の条件なので対象に含めない。
import re, os, sys
d = sys.argv[1]
DONE = {"R40.03", "R40.06a", "R40.29", "R40-L.13a"}
# 設計者の回答（judgments.md の「設計者の回答」の表）の後に行わないと決まった単位
# （J-R40-12 は案 B で R40-L.09 を行わない。J-R40-9 の #16 は案 B で R40-L.10 を行わない）。
EXCLUDED = {"R40-L.09", "R40-L.10"}
# 回答済みの判断は待ちに数えない（回答の表に行のある J-R40-n）。
jtext = open(os.path.join(d, "judgments.md"), encoding="utf-8").read()
jhead = jtext.index("## 設計者の回答")
jend = jtext.index("\n## ", jhead + 1)
ANSWERED = set(re.findall(r"^\| J-R40-(\d+) \|", jtext[jhead:jend], re.M))
order, sections = [], {}
for f in ["units.md", "units-x.md", "units-v.md", "units-lean.md"]:
    s = open(os.path.join(d, f), encoding="utf-8").read()
    for m in re.finditer(r"^### (R40(?:-L)?\.[0-9]+[a-z0-9]*)([^\n]*)\n(.*?)(?=^### |^## |\Z)", s, re.M | re.S):
        uid = m.group(1)
        order.append(uid)
        sections[uid] = (m.group(2), m.group(3))
idpat = re.compile(r"(R40(?:-L)?)\.([0-9]+[a-z0-9]*)((?:(?:[・、]|〜)\.[0-9]+[a-z0-9]*)*)")


def expand(text):
    """依存の欄から (ID, 取り込みの条件か) の組を取り出す。"""
    out = []
    for m in idpat.finditer(text):
        pre = m.group(1)
        ids = [pre + "." + m.group(2)]
        for sep, x in re.findall(r"([・、]|〜)\.([0-9]+[a-z0-9]*)", m.group(3)):
            nxt = pre + "." + x
            if sep == "〜" and ids[-1] in order and nxt in order:
                a, b = order.index(ids[-1]), order.index(nxt)
                ids.extend(u for u in order[a + 1:b + 1] if u.startswith(pre + "."))
            else:
                ids.append(nxt)
        import_only = text[m.end():m.end() + 8].startswith("（取り込みの条件")
        out.extend((i, import_only) for i in ids)
    return out


waits, deps = {}, {}
for uid, (head, body) in sections.items():
    dep = re.search(r"- \*\*依存\*\*: ([^\n]*)", body)
    dep_text = dep.group(1) if dep else ""
    depth, cut = 0, len(dep_text)
    for k, ch in enumerate(dep_text):
        if ch == "（":
            depth += 1
        elif ch == "）":
            depth -= 1
        elif ch == "。" and depth == 0:
            cut = k
            break
    dep_text = dep_text[:cut]
    js = set(re.findall(r"J-R40-(\d+)", head + " " + dep_text))
    js |= set(re.findall(r"J-R40-(\d+) の回答(?!（未回答なら)", body))
    waits[uid] = sorted(js - ANSWERED, key=int)
    deps[uid] = [(i, imp) for i, imp in expand(dep_text) if i != uid]
    deps[uid] += [("群 " + g, False) for g in re.findall(r"群 ([A-Z](?:〜[A-Z])?)", dep_text)]
startable = set()
changed = True
while changed:
    changed = False
    for uid in order:
        if uid in startable or uid in DONE or uid in EXCLUDED or waits[uid]:
            continue
        if all(imp or i in DONE or i in startable for i, imp in deps[uid]):
            startable.add(uid)
            changed = True
print("| 単位 | 今起動できるか | 待つ判断（自身） | 妨げる依存（取り込みの条件と済みを除く） |")
print("|---|---|---|---|")
for uid in order:
    if uid in DONE or uid in EXCLUDED:
        continue
    blocking = list(dict.fromkeys(i for i, imp in deps[uid] if not imp and i not in DONE and i not in startable))
    print(f"| {uid} | {'起動できる' if uid in startable else '待つ'} | {'・'.join('J-R40-' + j for j in waits[uid]) or '—'} | {'・'.join(blocking) or '—'} |")
print()
print("今起動できる単位:", "・".join(u for u in order if u in startable))
print("回答済みとして数えた判断:", "・".join("J-R40-" + j for j in sorted(ANSWERED, key=int)))
print("回答で行わない単位:", "・".join(sorted(EXCLUDED)))
