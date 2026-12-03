"""R50.20u の方式 3 の試作: 絞った前提で作った応答の証明書を、元の前提に対する証明書に直す（持ち上げ）。

使い方: python3 -I lift_answers.py <queries.json> <絞った応答> <出力> <深さ>
証明書の先頭の consume の連なりを、元の前提の連言の形（右に入れ子の and）に合わせて組み直し、
捨てた前提を discardTodo で飛ばす。線形式の係数は、元の前提の鍵の表の位置へ移す。
足した節と書いた係数の数だけ、操作列に work を足す（Lean は操作列の計上と上限だけを確かめる）。
扱える形は、前提が eq・le・lt の原子で、証明書の節が consume・derive・closeLinear・closeAtom の
ものに限る。扱えない応答は、元の前提で解き直すべきものとして数え、そのまま残す（試作）。
"""
import json, sys

queries_path, answers_path, out_path, depth = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])

def vars_of(value, out):
    if isinstance(value, dict):
        inner = value.get("var")
        if isinstance(inner, dict) and isinstance(inner.get("index"), int):
            out.add(inner["index"])
        for v in value.values():
            vars_of(v, out)
    elif isinstance(value, list):
        for v in value:
            vars_of(v, out)

def subset(premises, goal):
    vs = []
    for p in premises:
        s = set(); vars_of(p, s); vs.append(s)
    reached = set(); vars_of(goal, reached)
    keep = [False] * len(premises)
    for _ in range(depth):
        nxt = set(reached)
        for i, v in enumerate(vs):
            if not keep[i] and (not v or v & reached):
                keep[i] = True; nxt |= v
        reached = nxt
    return [i for i, k in enumerate(keep) if k]

def term_keys(t):
    tag, body = next(iter(t.items())) if isinstance(t, dict) else (t, None)
    if tag == "integer":
        return []
    if tag == "add":
        return term_keys(body["left"]) + term_keys(body["right"])
    if tag in ("neg", "scale"):
        return term_keys(body["argument"])
    return [t]

def pred_keys(p):
    tag, body = next(iter(p.items()))
    if tag in ("eq", "le", "lt"):
        return term_keys(body["left"]) + term_keys(body["right"])
    raise ValueError(f"unsupported premise {tag}")

def size(p):
    tag = next(iter(p))
    return {"eq": 3, "le": 1, "lt": 1}[tag]

def first_index(table):
    index = {}
    for position, key in enumerate(table):
        index.setdefault(json.dumps(key, sort_keys=True), position)
    return index

NODES = {"consume", "derive", "closeLinear", "closeAtom", "discardTodo", "combine", "index"}

def walk_kinds(node, kinds):
    if isinstance(node, dict):
        if len(node) == 1:
            kinds.add(next(iter(node)))
        for v in node.values():
            walk_kinds(v, kinds)
    elif isinstance(node, list):
        for v in node:
            walk_kinds(v, kinds)

queries = json.load(open(queries_path))["queryRows"]
answers = json.load(open(answers_path))
key = lambda x: (tuple(x["path"]), x["index"], json.dumps(x["candidate"], sort_keys=True))
rows = {key(q): q for q in queries}
lifted = skipped = 0
work_node = {"work": {"op": "node", "phase": "writeCertificate"}}
work_element = {"work": {"op": "element", "phase": "writeCertificate"}}
for response in answers["responses"]:
    if response["status"] != "proved":
        continue
    row = rows[key(response)]
    full, goal = row["premises"], row["goal"]
    keep = subset(full, goal)
    if len(keep) == len(full):
        continue
    cert = response["certificate"]
    kinds = set(); walk_kinds(cert["refute"]["proof"], kinds)
    try:
        sizes_ok = all(next(iter(p)) in ("eq", "le", "lt") for p in full)
        if not sizes_ok or "refute" not in cert or len(cert) != 1:
            raise ValueError("shape")
        # 絞った証明書の先頭の連なりを、前提ごとの区切りに分ける。
        chain, node = [], cert["refute"]["proof"]
        def take():
            global node
        sub = [full[i] for i in keep]
        expected_lead = 1 + (len(sub) - 1) + sum(size(p) for p in sub) + 1
        nodes = []
        node = cert["refute"]["proof"]
        for _ in range(expected_lead):
            if next(iter(node)) != "consume":
                raise ValueError("lead")
            node = node["consume"]["next"]
        tail = node  # 目標の否定を読んだ後の節
        # 鍵の表の位置の対応
        t_sub = [k for p in sub for k in pred_keys(p)] + pred_keys(goal)
        t_full = [k for p in full for k in pred_keys(p)] + pred_keys(goal)
        f_index = first_index(t_full)
        mapping = {}
        seen = set()
        for position, k in enumerate(t_sub):
            j = json.dumps(k, sort_keys=True)
            if j not in seen:
                seen.add(j); mapping[position] = f_index[j]
        elements = 0
        def remap(node):
            global elements
            if isinstance(node, dict):
                if set(node) == {"coefficients", "bound"}:
                    coefficients = [0] * len(t_full)
                    for position, c in enumerate(node["coefficients"]):
                        if c != 0:
                            coefficients[mapping[position]] += c
                    elements += len(t_full)
                    return {"coefficients": coefficients, "bound": node["bound"]}
                return {k: remap(v) for k, v in node.items()}
            if isinstance(node, list):
                return [remap(v) for v in node]
            return node
        kinds = set(); walk_kinds(tail, kinds)
        if not kinds <= NODES:
            raise ValueError(f"nodes {sorted(kinds - NODES)}")
        tail = remap(tail)
        # 元の前提の連言の形で連なりを組む（内側から）。
        added = 0
        built = {"consume": {"next": tail}}  # 目標の否定
        kept = set(keep)
        for i in range(len(full) - 1, -1, -1):
            if i in kept:
                for _ in range(size(full[i])):
                    built = {"consume": {"next": built}}
            else:
                built = {"discardTodo": {"next": built}}
                added += 1
            if i < len(full) - 1:
                built = {"consume": {"next": built}}
        built = {"consume": {"next": built}}  # 先頭の and（前提と目標の否定）
        # 足した and の consume の数
        added += (len(full) - 1) - (len(sub) - 1)
        response["certificate"] = {"refute": {"proof": built}}
        extra = [work_node] * added + [work_element] * elements
        response["actions"] = response["actions"] + extra
        response["usedOperations"] = response["usedOperations"] + len(extra)
        lifted += 1
    except (ValueError, KeyError) as error:
        skipped += 1
        print("skip", key(response)[:2], error, file=sys.stderr)
with open(out_path, "w") as f:
    json.dump(answers, f, separators=(",", ":"), ensure_ascii=False)
print(f"lifted {lifted} skipped {skipped}")
