"""JSON の容器の入れ子の最大の深さと、その位置の鍵の道を、再帰なしで測る。"""
import sys, json
def scan(data):
    depth = 0; best = 0; best_at = 0; i = 0; n = len(data); stack = []  # stack: 'a' or ('o', key)
    best_path = None; pending_key = None
    while i < n:
        c = data[i]
        if c == 34:  # "
            j = i + 1
            while True:
                if data[j] == 92: j += 2; continue
                if data[j] == 34: break
                j += 1
            s = data[i+1:j]
            k = j + 1
            while k < n and data[k] in b' \t\r\n': k += 1
            if k < n and data[k] == 58 and stack and stack[-1][0] == 'o':
                stack[-1] = ('o', s.decode('utf-8', 'replace'))
            i = j + 1; continue
        if c in (91, 123):
            stack.append(('a', None) if c == 91 else ('o', None)); depth += 1
            if depth > best:
                best = depth; best_at = i; best_path = [x[1] for x in stack]
        elif c in (93, 125):
            stack.pop(); depth -= 1
        i += 1
    return best, best_at, best_path
def summarize(path):
    # 連続する同じ鍵を数えて縮める
    out = []
    for k in path:
        k = '[]' if k is None else k
        if out and out[-1][0] == k: out[-1][1] += 1
        else: out.append([k, 1])
    return ' '.join(f'{k}x{c}' if c > 1 else k for k, c in out)
def period(path):
    # 末尾から繰り返す鍵の周期を探す
    p = ['[]' if k is None else k for k in path]
    for L in range(1, 40):
        if len(p) > 3 * L and p[-L:] == p[-2*L:-L] == p[-3*L:-2*L]:
            reps = 0; i = len(p)
            while i - L >= 0 and p[i-L:i] == p[-L:]: reps += 1; i -= L
            return '/'.join(p[-L:]), reps, i
    return None
if __name__ == '__main__':
    mode = sys.argv[1]
    for f in sys.argv[2:]:
        d = open(f, 'rb').read()
        b, at, path = scan(d)
        if mode == 'brief':
            print(f'{f}\tbytes={len(d)}\tmaxDepth={b}')
        else:
            print(f'{f}\tbytes={len(d)}\tmaxDepth={b}\tat={at}')
            print('  path:', summarize(path)[:600])
            print('  period:', period(path))
