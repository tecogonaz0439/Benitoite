"""二つの応答の文書の行ごとの状態を比べる。証明した行が減っていないかと、状態ごとの数を出す。

使い方: python3 -I compare_status.py <前の応答> <後の応答>
"""
import collections, json, sys

def rows(path):
    doc = json.load(open(path))
    return {(tuple(r["path"]), r["index"], json.dumps(r["candidate"], sort_keys=True)):
            (r["status"], r["usedOperations"], len(r["actions"])) for r in doc["responses"]}

before, after = rows(sys.argv[1]), rows(sys.argv[2])
assert before.keys() == after.keys(), "different query keys"
lost = [k for k in before if before[k][0] == "proved" and after[k][0] != "proved"]
gained = [k for k in before if before[k][0] != "proved" and after[k][0] == "proved"]
count = lambda rs: dict(collections.Counter(v[0] for v in rs.values()))
actions = lambda rs: sum(v[2] for v in rs.values())
used = lambda rs: sum(v[1] or 0 for v in rs.values())
print(f"before {count(before)} actions {actions(before)} used {used(before)}")
print(f"after  {count(after)} actions {actions(after)} used {used(after)}")
print(f"proved lost {len(lost)} gained {len(gained)}")
