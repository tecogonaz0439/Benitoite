"""保存済みの Rust 観測から、旧版の採取候補を列挙する。"""

import argparse
from hashlib import sha256
from collections import Counter
import json
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent
CHANGE = HERE.parents[1]
ROOT = next(p for p in HERE.parents if (p / "scripts/check.sh").is_file())
CRATE = ROOT / "crates/benitoite"
ROUTING = CRATE / "tests/desugar_export/routing-manifest.json"


def records(path):
    with path.open(encoding="utf-8") as stream:
        return [json.loads(line) for line in stream]


def args_of(pred):
    depth = 0
    for index, char in enumerate(pred):
        if char in "({[":
            depth += 1
        elif char in ")}]":
            depth -= 1
        elif char == "," and depth == 0:
            return pred[:index], pred[index+1:].lstrip()
    return None


def shape(pred, negative=False):
    """否定標準形に線形の二枝を持つ選言があるか。項の線形化はここでは確定しない。"""
    if pred.startswith("Not(") and pred.endswith(")"):
        return shape(pred[4:-1], not negative)
    if pred.startswith(("And(", "Or(")) and pred.endswith(")"):
        tag, children = pred.split("(", 1)
        children = args_of(children[:-1])
        if children is None:
            return "unknown", False, True
        left, right = (shape(child, negative) for child in children)
        disjunction = (tag == "Or") != negative
        linear_or = left[1] or right[1] or (disjunction and left[0] == right[0] == "linear")
        return "or" if disjunction else "and", linear_or, left[2] or right[2]
    if pred.startswith("Eq("):
        return ("or", True, False) if negative else ("and", False, False)
    if pred.startswith(("Lt(", "Le(")):
        return "linear", False, False
    if pred in {"True", "False"} or pred.startswith(("Compare {", "FloatClass {",
            "DecimalRepresented(", "CharactersIn {", "Member {", "ConstructorIs {")):
        return "literal", False, False
    return "unknown", False, True


def premise_candidates(path):
    key, findings = None, {None: set()}
    with path.open(encoding="utf-8") as stream:
        for line in stream:
            if line.startswith("binding-inventory "):
                row = json.loads(line.removeprefix("binding-inventory "))
                if row["event"] == "input":
                    key = row["key"]
                    if key in findings:
                        raise ValueError(f"{path.name}: 重複した入力 {key}")
                    findings[key] = set()
                elif row["event"] == "leaf":
                    for pred in row["premises"]:
                        _, candidate, unknown = shape(pred)
                        if candidate:
                            findings[key].add("candidate")
                        if unknown:
                            findings[key].add("unknown")
    return findings


def previous(directory):
    results, generated = {}, {}
    sources = [("a-golden.v4", "golden"), ("a-golden-extras", "golden"),
               *[(f"a-generated-{seed}.v4", "random") for seed in range(0, 1000, 125)]]
    for stem, group in sources:
        scanned = records(directory / (stem + ".raw"))
        checked = premise_candidates(directory / (stem + ".trace"))
        if {row["key"] for row in scanned} != checked.keys() - {None}:
            raise ValueError(f"{stem}: 入力一覧と各問い合わせの元入力が一致しない")
        nonempty = checked[None]
        target = generated if group == "random" else results
        for row in scanned:
            name = row["key"]
            if name in target:
                raise ValueError(f"{stem}: 歴史資料に重複する鍵 {name}")
            target[name] = row, nonempty | checked[name]
    return results, generated


def kind_n1(row):
    if row["status"] != "checked":
        return None
    for body in row["bodies"]:
        raw = body["proofLimit"]
        if raw is not None:
            limit = re.fullmatch(r"StepLimit \{ value: ([0-9]+), source: (.+) \}", raw)
            if limit is None:
                raise ValueError(f"読めない上限: {raw}")
            if limit[2].startswith("Function(") or int(limit[1]) != 100000:
                return "実検査の本体に明示属性または非既定の継承値がある"
    return ""


def possible_n1(path, observed):
    """元入力の候補から設定や属性を確定できないときは除外しない。"""
    files = sorted(path.rglob("*.bnt")) if path.is_dir() else [path]
    if not files or not all(f.is_file() for f in files):
        return None
    complete = True
    if observed is not None:
        for source in observed["sources"]:
            relative = source["source"].split("/crates/benitoite/", 1)
            if source["kind"] in {"User", "Package"} and not source["source"].startswith("<benitoite>"):
                if len(relative) != 2:
                    complete = False
                else:
                    actual = CRATE / relative[1]
                    if not actual.is_file() or sha256(actual.read_bytes()).hexdigest() != source["sha256"]:
                        complete = False
                    else:
                        files.append(actual)
    sources = [f.read_text(encoding="utf-8") for f in files]
    if any(re.search(r"@\s*proofSteps\b|\bproof-steps\s+\"", s) for s in sources):
        return "元のソースまたは設定に上限指定がある"
    if path.is_dir():
        settings = path / "package.bnt"
        if settings.exists() and re.search(r"(?m)^\s*dependency\s+", settings.read_text(encoding="utf-8")):
            return None
    if not complete or (observed is None and any(re.search(r"(?m)^\s*import\s+(?!Benitoite\.)", s) for s in sources)):
        return None
    return ""


def classify(directory):
    golden, generated = previous(directory)
    manifest = json.loads(ROUTING.read_bytes())
    final_reject = {row["key"] for row in records(directory / "a-final-reject-golden.raw")
                    if row["status"] == "typecheck-not-reached"}
    rows = []
    for route in manifest:
        group, name = route["group"], route["name"]
        if group == "random":
            proof, or_ = generated[name]
            n1 = kind_n1(proof)
            efix = "candidate" if "candidate" in or_ else "unknown" if or_ else "excluded"
            rows.append(dict(group=group, input=name,
                             n1="unknown" if n1 is None else "candidate" if n1 else "excluded",
                             efix2=efix, condition="既定・元の入口",
                             reason="生成入力と標準の保存済みの実問い合わせを照合"))
        elif group == "golden":
            if name in final_reject and route["excluded"]:
                rows.append(dict(group=group, input=name, n1="excluded", efix2="excluded",
                                 condition="既定・元の入口", reason="同じ入口で型検査に未到達"))
            else:
                known = golden.get(name)
                state, premises = (None, set()) if known is None else known
                path = CRATE / name
                entry = path / "main.bnt" if path.is_dir() else path
                if state is not None and entry.is_file() and sha256(entry.read_bytes()).hexdigest() != state.get("sha256"):
                    state, premises = None, set()
                n1 = possible_n1(path, state)
                if state is not None and state["status"] == "checked":
                    # 宣言が見えても到達を証明できない場合は条件付きで残す。
                    observed_n1 = kind_n1(state)
                    if observed_n1:
                        n1 = observed_n1
                efix = ("candidate" if "candidate" in premises else "unknown" if
                        premises or state is None or state["status"] not in {"checked", "rust-rejected"} else "excluded")
                reasons = ["正規化で線形の二枝を作りうる前提"] if efix == "candidate" else []
                if n1:
                    reasons.append(n1)
                if efix == "unknown":
                    reasons.append("現行の同じ入口で問い合わせの全範囲を照合していない")
                if n1 is None:
                    reasons.append("依存や入口の設定を確定していない")
                rows.append(dict(group=group, input=name,
                                 n1="unknown" if n1 is None else "candidate" if n1 else "excluded",
                                 efix2=efix, condition="既定・元の入口", reason="。".join(reasons) or "候補となる上限指定・前提選言なし"))
        else:
            raise ValueError(f"表層母集団に未知の群: {group}")
    return rows


def named(directory):
    """名前付き等は表層の登録鍵に畳まず、元の仮入力の各鍵を数える。"""
    raw = records(directory / "a-more-exact.v2.raw")
    requests = records(directory / "a-more-exact.jsonl")
    trace = premise_candidates(directory / "a-more-exact.v2.trace")
    if len(raw) != len(requests) or [r["key"] for r in raw] != [r["key"] for r in requests]:
        raise ValueError("名前付き等の採取と入力の順が違う")
    rows = []
    for observed, request in zip(raw, requests):
        key = request["key"]
        n1 = kind_n1(observed)
        efix = trace[None] | trace[key]
        rows.append(dict(group=request["group"], input=key, condition="既定・元の仮入力",
                         n1="unknown" if n1 is None else "candidate" if n1 else "excluded",
                         efix2="candidate" if "candidate" in efix else "unknown" if efix else "excluded",
                         reason=n1 or ("名前付きの元の仮入力。拒否後の本体別上限は未確認"
                                       if n1 is None else "名前付きの元の仮入力と標準の実問い合わせを確認")))
    # K10.05 以後の名前付きの承認で、先の走査の名を変更せずに追加されたもの。
    known = {row["input"] for row in rows if row["group"] == "entry-acceptance"}
    cases = json.loads((CRATE / "tests/desugar_export/entry-acceptance/cases.json").read_bytes())
    for case in cases:
        key = case["key"]
        if key["group"] != "entry-acceptance":
            raise ValueError("名前付き入力に未知の群")
        if key["input"] not in known:
            rows.append(dict(group=key["group"], input=key["input"], condition="既定・元の仮入力",
                             n1="unknown", efix2="unknown", reason="登録後の同じ入口の走査が未確認"))
    return rows


def boundary():
    rows = []
    for name, conditions, series in (
            ("bounded", (20621, 20622), "efix2"), ("disequality-10", (25000, 50000, 100000, 200000, 400000), "efix2"),
            ("disequality-10-attribute", (50000, 200000), "n1")):
        for limit in conditions:
            reuse = name == "disequality-10" and limit == 100000
            rows.append(dict(group="r70.24-local", input=name, condition=str(limit),
                             n1="candidate" if series == "n1" else "excluded",
                             efix2="candidate" if name.startswith("disequality-10") else "unknown",
                             reason="既定・元の単体入口" if reuse else
                                    "属性を持つ局所の対照" if series == "n1" else "元の本体と設定付きの入口",
                             reuse="R70.E-fix2 の最終再採取" if reuse else None))
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("observations", type=Path, help="K10.14 の保存済み原本のディレクトリ")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    rows = [*classify(args.observations), *named(args.observations), *boundary()]
    keys = {(row["group"], row["input"], row["condition"]) for row in rows}
    if len(keys) != len(rows):
        raise ValueError("候補の入力鍵と条件が重複する")
    with args.output.open("x", encoding="utf-8") as stream:
        for row in rows:
            stream.write(json.dumps(row, ensure_ascii=False) + "\n")
    for category in ("n1", "efix2"):
        print(category, dict(Counter((row["group"], row[category]) for row in rows)))
    print("候補の和集合", sum(row["n1"] != "excluded" or row["efix2"] != "excluded" for row in rows))


if __name__ == "__main__":
    main()
