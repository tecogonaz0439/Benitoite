"""ScopeError と At の詳細が読む公開の宣言を、Lean の表と処理系の三か所で照らす。

Lean の `ScopePublic.declarations`・`scopeErrorDecl`（`formal/Benitoite/Release/Refinement/ScopePublic.lean`）
を正とし、標準のソース（`Scope.bnt`）の宣言、組込みの構成子のタグの表（`builtins/table.rs`）、
標準の Show（`Trait.bnt`）の腕を読む。読むだけで、どのファイルも変えない。

使い方: python3 check_public.py <リポジトリの根>
終了状態は、宣言と構成子のタグが全て一致なら 0、食い違いがあれば 1。Show の腕を持たない
構成子（Show が示さない欄だけが読む型）は `notShown` に並べ、食い違いに数えない。
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(sys.argv[1])
LEAN = ROOT / "formal/Benitoite/Release/Refinement/ScopePublic.lean"
SCOPE = ROOT / "crates/benitoite/src/prelude/stdlib/Scope.bnt"
TABLE = ROOT / "crates/benitoite/src/builtins/table.rs"
TRAIT = ROOT / "crates/benitoite/src/prelude/stdlib/Trait.bnt"


def lean_type(text):
    """Lean の PublicTy の式を、標準のソースの型の字面に写す。"""
    text = text.strip()
    if text == "words":
        return "List[String]"
    simple = {".string": "String", ".integer": "Integer", ".bytes": "Bytes"}
    if text in simple:
        return simple[text]
    m = re.fullmatch(r"\.data \"Scope\.([A-Za-z]+)\"", text)
    if m:
        return m.group(1)
    m = re.fullmatch(r"\.(list|option) \((.*)\)", text) or re.fullmatch(r"\.(list|option) (\S+)", text)
    if m:
        return ("List" if m.group(1) == "list" else "Option") + "[" + lean_type(m.group(2)) + "]"
    raise ValueError("unknown Lean type: " + text)


def split_top(text, sep=","):
    """括弧の外の区切りで分ける。"""
    out, depth, cur = [], 0, ""
    for ch in text:
        if ch in "([⟨":
            depth += 1
        elif ch in ")]⟩":
            depth -= 1
        if ch == sep and depth == 0:
            out.append(cur)
            cur = ""
        else:
            cur += ch
    if cur.strip():
        out.append(cur)
    return [p.strip() for p in out]


def lean_declarations():
    src = LEAN.read_text(encoding="utf-8")
    decls = {}
    for m in re.finditer(r"def (\w+Decl) : PublicData := ⟨\"([\w.]+)\",(.*?)⟩\n", src, re.S):
        name, body = m.group(2), m.group(3).strip()
        assert body.startswith("[") and body.endswith("]"), name
        ctors = []
        for entry in split_top(body[1:-1]):
            em = re.fullmatch(r"\(\"([\w.]+)\",\s*\[(.*)\]\)", entry, re.S)
            assert em, entry
            args = [lean_type(a) for a in split_top(em.group(2))] if em.group(2).strip() else []
            ctors.append((em.group(1), args))
        decls[name] = ctors
    listed = re.search(r"def declarations : List PublicData :=\s*\[(.*?)\]", src, re.S).group(1)
    order = [d.strip() for d in listed.split(",")]
    return decls, order


def source_declarations():
    src = SCOPE.read_text(encoding="utf-8")
    decls = {}
    for m in re.finditer(r"^public (data|record) (\w+)\n(.*?)^end (?:data|record)$", src, re.S | re.M):
        kind, name, body = m.groups()
        full = "Scope." + name
        lines = [l.strip() for l in body.splitlines() if l.strip()]
        if kind == "record":
            args = [l.split(":", 1)[1].strip() for l in lines]
            decls[full] = [(full, args)]
        else:
            ctors = []
            for l in lines:
                cm = re.fullmatch(r"(\w+)(?:\((.*)\))?", l)
                assert cm, l
                args = [a.strip() for a in split_top(cm.group(2))] if cm.group(2) else []
                ctors.append((full + "." + cm.group(1), args))
            decls[full] = ctors
    return decls


def table_constructors():
    src = TABLE.read_text(encoding="utf-8")
    return set(re.findall(r"\(\s*\"(Scope\.[\w.]+)\",\s*tags::SCOPE_", src, re.S))


def show_arms():
    src = TRAIT.read_text(encoding="utf-8")
    return set(re.findall(r"case (Scope\.[\w.]+)", src))


def main():
    lean, order = lean_declarations()
    names = [d for d in order] + ["scopeErrorDecl"]
    lean_by_name = {}
    src_lean = LEAN.read_text(encoding="utf-8")
    for var in names:
        m = re.search(r"def " + var + r" : PublicData := ⟨\"([\w.]+)\"", src_lean)
        lean_by_name[m.group(1)] = lean[m.group(1)]
    source = source_declarations()
    table = table_constructors()
    arms = show_arms()
    rows, problems, not_shown = [], [], []
    for data, ctors in lean_by_name.items():
        got = source.get(data)
        if got is None:
            problems.append(data + ": not declared in Scope.bnt")
            continue
        if [c for c, _ in got] != [c for c, _ in ctors]:
            problems.append(data + ": constructor order differs: %s vs %s" % ([c for c, _ in got], [c for c, _ in ctors]))
        for (c, args), (c2, args2) in zip(ctors, got):
            if args != args2:
                problems.append("%s: field types differ: Lean %s, Scope.bnt %s" % (c, args, args2))
        for c, _ in ctors:
            # record の唯一の構成子は data と同名で、Show は欄を読む（腕を持たない）。
            record = c == data
            in_table = c in table
            in_show = record or c in arms
            if not in_table:
                problems.append(c + ": no constructor tag in builtins/table.rs")
            if not in_show:
                # Show は九欄の一部だけを示すので、示さない欄だけが読む構成子は腕を持たない。
                not_shown.append(c)
            rows.append({"data": data, "constructor": c, "fields": dict(ctors)[c],
                         "tag": in_table, "show": "record" if record else in_show})
    count = sum(len(c) for c in lean_by_name.values())
    print(json.dumps({"declarations": len(lean_by_name), "constructors": count,
                      "problems": problems, "notShown": not_shown, "rows": rows}, ensure_ascii=False, indent=1))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
