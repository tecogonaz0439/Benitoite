import re, sys, collections
# 呼び出しの木の各行から、関数ごとの包含の標本数（同じ関数が入れ子で現れるときは最大の祖先の値）を求める
path = sys.argv[1]; top = int(sys.argv[2]) if len(sys.argv) > 2 else 40
lines = open(path, errors='replace').read().splitlines()
start = next(i for i,l in enumerate(lines) if l.startswith('Call graph:'))
end = next(i for i,l in enumerate(lines) if l.startswith('Total number in stack'))
pat = re.compile(r'^(\s*[+!:| ]*)(\d+)\s+(.+?)\s+\(in ')
stack = []  # (depth, name)
incl = collections.Counter()
thread_total = 0
for l in lines[start+1:end]:
    m = pat.match(l)
    if not m:
        continue
    depth = len(m.group(1)); n = int(m.group(2)); name = m.group(3)
    while stack and stack[-1][0] >= depth:
        stack.pop()
    if not any(s[1] == name for s in stack):
        incl[name] += n
    stack.append((depth, name))
for name, n in incl.most_common(400):
    if 'lp_benitoite' in name or 'l_List' in name or 'Pairwise' in name:
        print(n, name)
