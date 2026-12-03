"""停止した最初の JSON 照会について、従来の反証で展開する枝を数える。"""

import argparse
import json
from pathlib import Path


def tagged(value, tag):
    return isinstance(value, dict) and len(value) == 1 and tag in value


def conjuncts(value):
    if value == "truth":
        return []
    if tagged(value, "and"):
        pair = value["and"]
        return conjuncts(pair["left"]) + conjuncts(pair["right"])
    return [value]


def open_term(term):
    while tagged(term, "field"):
        term = term["field"]["receiver"]
    return tagged(term, "var")


def constructor_atom(value):
    return tagged(value, "constructorIs") and open_term(value["constructorIs"]["value"])


def choice(value):
    if not tagged(value, "or"):
        return None
    sides = value["or"]
    if not all(tagged(sides[side], "and") for side in ("left", "right")):
        return None
    left = [sides["left"]["and"][side] for side in ("left", "right")]
    right = [sides["right"]["and"][side] for side in ("left", "right")]
    if not all(constructor_atom(atom) for atom in left):
        return None
    if right != [{"not": {"argument": atom}} for atom in left]:
        return None
    return [json.dumps(atom, sort_keys=True) for atom in left]


def read(path):
    return json.loads(path.read_bytes())


def study(path):
    questions = read(path / "queries/queries.json")["queryRows"]
    answers = read(path / "answers.json")["responses"]
    assert len(questions) == len(answers)
    for question, answer in zip(questions, answers):
        assert all(question[field] == answer[field] for field in ("path", "index", "candidate"))
        if question["priority"] == 0 and answer["reason"] == "comparisonStepsExhausted":
            break
    else:
        raise ValueError("no step exhaustion in the first candidate")

    facts = [atom for premise in question["premises"] for atom in conjuncts(premise)]
    choices = [choice(p) for p in facts]
    # 最初の真偽の事実と最後の構成子の判定の間に、独立した構成子の選択が並ぶ。
    [flag, *_, last] = facts
    assert tagged(flag, "compare") and flag["compare"]["sort"] == "boolean"
    assert flag["compare"]["operation"] == "eq" and open_term(flag["compare"]["left"])
    assert flag["compare"]["right"] == {"boolean": {"value": True}}
    assert constructor_atom(last)
    assert choices[0] is None and choices[-1] is None and all(choices[1:-1])
    choices = choices[1:-1]
    atoms = [atom for pair in choices for atom in pair]
    assert len(set(atoms)) == len(atoms) and json.dumps(last, sort_keys=True) not in atoms
    targets = [choice(goal) for goal in conjuncts(question["goal"])]
    assert targets and all(t in choices for t in targets)
    assert len({tuple(target) for target in targets}) == len(targets)
    branches = 2 ** len(choices)
    # 一つの目標の否定は (!p | !q) & (p | q) になる。p・q がともに正の枝で
    # 6 訪問、ともに負の枝で 14 訪問を要する。前提の分解と目標の間の選言は数えない。
    lower = len(targets) * (branches // 2) * (6 + 14)
    assert lower > question["comparisonLimit"] == answer["usedOperations"]
    print(path.name, question["path"], question["index"],
          f"choices={len(choices)} goals={len(targets)} branches={branches}",
          f"visits>={lower} limit={question['comparisonLimit']}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("inputs", nargs="+", type=Path)
    for folder in parser.parse_args().inputs:
        study(folder)
