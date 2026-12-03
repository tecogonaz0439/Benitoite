"""証明書の索引と事前に照合した注記を検査する。リポジトリの根で実行する。"""

from collections import Counter, defaultdict
from contextlib import redirect_stdout
import csv
from hashlib import sha256
import io
from pathlib import Path
import re
import runpy

HERE = Path(__file__).resolve().parent
R50 = HERE.parent
SURFACE = Path("formal/Benitoite/Release/Refinement/Surface")
CLASSES = {
    "生成・読取", "子への移動", "形成・独立検査", "内部証明の診断", "補題・重複照合",
}
HEADER = [
    "ファイル", "行:列", "定義・補題", "規則", "構成子・分岐", "呼出し・計算",
    "区分", "位置", "index", "Γ", "Φ・前提列", "Rust の来歴",
]
ROLE_PATHS = {
    "resultPath": 19, "coercionPath": 20, "firstArgumentsPath": 22, "secondArgumentsPath": 23,
    "elementValuePath": 0, "elementTypePath": 2,
}
# q/certs などの先行引数の数と、その後の Γ, Φ, path, index の並び。
CALLS = {"inferLe": (2, "GPpi"), "leFuel": (2, "GPpi"), "functionFuel": (2, "GPpi"),
         "telescopeFuel": (2, "GPpi"), "argumentsFuel": (2, "GPpi"),
         "logicProof": (1, "Ppi"), "certs.logic": (0, "pi"), "recordProof": (1, "Pp"),
         "coerceExpr": (2, "GPp"), "coerceBlock": (2, "GPp"), "joinType": (2, "GPp"),
         "valTelInfo": (5, "GPp"), "valTysInfo": (5, "GPp"), "inferValsTys": (5, "GPp"),
         "inferValsTel": (5, "GPp"), "inferArg": (5, "GPp"), "inferElems": (5, "GPp")}
DECL = re.compile(r"\s*(?:(?:private|protected|partial|noncomputable) )*"
                  r"(def|theorem|abbrev) (\w+)")
WORD = r"[\w.?'’]+"
NOTATION = re.compile(r'^local notation "(\w+!)"')
NOTATION_RULES = {
    "resultPath!": "K03", "coercionPath!": "K03", "firstArgumentsPath!": "K10",
    "secondArgumentsPath!": "K10", "elementValuePath!": "K09", "elementTypePath!": "K09",
    "recordProof!": "K13", "reverseJoinCertificate!": "K16", "branchCandidateIndex!": "K15",
}
MARKER = "次の抽出条件で、"


def read_rows(name):
    with (HERE / name).open(encoding="utf-8", newline="") as source:
        reader = csv.reader(source, delimiter="\t")
        if next(reader) != HEADER:
            raise ValueError(f"{name}: 欄名が一致しない")
        rows = list(reader)
    for row in rows:
        if len(row) != len(HEADER) or not all(cell.strip() for cell in row) or row[6] not in CLASSES:
            raise ValueError(f"{name}: 注記が不完全 {row!r}")
    return rows


def notation_locations(raw):
    result = {}
    form = None
    for i, line in enumerate(raw.splitlines(), 1):
        if match := NOTATION.match(line):
            form = match[1]
        elif not line.startswith(" "):
            form = None
        if form is not None:
            result[i] = form
    return result


def extract():
    output = io.StringIO()
    with redirect_stdout(output):
        scanner = runpy.run_path(str(R50 / "r50-key-index.py"))
    recorded = (R50 / "certificate-keys.md").read_text(encoding="utf-8")
    if MARKER + recorded.split(MARKER, 1)[1] != output.getvalue().lstrip("\n"):
        raise ValueError("保存済みの抽出表と再抽出が一致しない")
    extracted = {}
    sources = {}
    for file, sites in scanner["rows"].items():
        raw = (SURFACE / (file + ".lean")).read_text(encoding="utf-8")
        sources[file] = scanner["mask_non_code"](raw)
        notation = notation_locations(raw)
        for line, col, decl, rule, _ in sites:
            if line in notation:
                name = notation[line]
                extracted[file, f"{line}:{col}"] = ("notation:" + name, NOTATION_RULES[name])
            else:
                extracted[file, f"{line}:{col}"] = (decl, rule if rule == "T" else f"K{rule}")
    counts = {file: len(sites) for file, sites in scanner["rows"].items()}
    if not counts or not extracted or sum(counts.values()) != len(extracted):
        raise ValueError("ソースの抽出が空又は重複")
    return extracted, sources, counts, re.compile(scanner["pattern"])


def arguments(code, limit):
    """照会の位置・文脈の引数に使う、括弧で区切られた Lean の項を読む。"""
    brackets = {"(": ")", "[": "]", "{": "}"}
    terms = []
    end = 0
    while len(terms) < limit:
        start = end = end + len(code[end:]) - len(code[end:].lstrip())
        if start == len(code):
            break
        if code[start] in brackets:
            stack = [brackets[code[start]]]
            end = start + 1
            while stack and end < len(code):
                char = code[end]
                end += 1
                if char == stack[-1]:
                    stack.pop()
                elif char in brackets:
                    stack.append(brackets[char])
            if stack:
                raise ValueError("照会の引数の括弧が閉じていない")
        elif match := re.match(WORD, code[start:]):
            end += match.end()
        else:
            break
        terms.append(code[start:end])
    return terms


def path_notation(term):
    if term == "path":
        return "p"
    if match := re.fullmatch(r"\((?:Check\.)?child path (\d+)\)|\(path \+\+ \[(\d+)\]\)", term):
        return f"p/{next(n for n in match.groups() if n is not None)}"
    if match := re.fullmatch(r"\((\w+)(!)? (?:path|root)\)", term):
        if match[1] in ROLE_PATHS:
            return f"p/{ROLE_PATHS[match[1]]}"
        if match[1] == "argumentObligation":
            return "p/3"
    return None


def check_call_fields(row, code, column, token):
    file, coord, decl, _, _, callee, category, position, index, gamma, facts, _ = row
    site = f"{file}:{coord}"

    # 定義自身の名前と、実行しない言明を、実際の問い合わせから区別する。
    if category == "補題・重複照合" or decl.startswith("notation:") or (
        DECL.match(code) and decl.endswith(":" + token)
    ):
        return
    if token in CALLS and callee == token:
        skip, shape = CALLS[token]
        terms = arguments(code[column + len(token):], skip + len(shape))
        if len(terms) != skip + len(shape):
            raise ValueError(f"{site}: {token} の文脈・鍵の引数を読めない")
        actual = dict(zip(shape, terms[skip:]))
        path = path_notation(actual["p"])
        if path is not None and position != path:
            raise ValueError(f"{site}: 位置が不一致 {position!r} / {path!r}")
        if "i" in actual:
            actual_index = actual["i"]
            annotated_index = index.split("（", 1)[0]
            if actual_index.isdigit() and annotated_index != actual_index:
                raise ValueError(f"{site}: index が不一致 {index!r} / {actual_index!r}")
            if actual_index == "index" and annotated_index not in ("index", "index を保持"):
                raise ValueError(f"{site}: index が不一致 {index!r} / {actual_index!r}")
        # 短い Γ / Φ の注記は引数名に一致しなければならない。
        # 束縛や持ち上げの説明も含む注記は、定義の本文と一緒に下で照合する。
        for field, note in (("G", gamma), ("P", facts)):
            if field in actual:
                named = re.match(r"([\w']+) \[", note)
                if named or note in ("Γ", "Φ"):
                    expected_context = named[1] if named else note
                    if actual[field] != expected_context:
                        raise ValueError(f"{site}: 文脈が不一致 {note!r} / {actual[field]!r}")


def c2_text():
    signatures = (R50 / "signatures.md").read_text(encoding="utf-8")
    return signatures.split("### C2 ", 1)[1].split("\n### ", 1)[0]


def rust_origin_contract():
    """C2 が宣言する来歴の構成子の欄と、経路の名前を読む。"""
    c2 = c2_text()
    site = re.search(r"pub enum RefineProofSite \{\n(.*?)^\}", c2, re.MULTILINE | re.DOTALL)
    route = re.search(r"pub enum RefineProofRoute \{\n(.*?)^\}", c2, re.MULTILINE | re.DOTALL)
    if not site or not route:
        raise ValueError("C2 の来歴又は経路の宣言が不存在")
    fields = {
        name: re.findall(r"(\w+):", body)
        for name, body in re.findall(r"^    (\w+) \{ (.*?) \},$", site[1], re.MULTILINE)
    }
    routes = re.findall(r"^    (\w+),", route[1], re.MULTILINE)
    if not fields or not routes:
        raise ValueError("C2 の来歴又は経路の宣言が空")
    return fields, routes


def check_rust_origin(site, origin, fields, routes):
    for name, notes in re.findall(r"([A-Z][A-Za-z0-9]*)\{([^{}]+)\}", origin):
        actual = [note.split("=", 1)[0].strip() for note in notes.split(",")]
        if name not in fields or actual != fields[name]:
            raise ValueError(f"{site}: Rust の来歴の欄が C2 と一致しない {name}{actual!r}")
    for route in re.findall(r"route=(\w+)", origin):
        if route not in routes:
            raise ValueError(f"{site}: Rust の経路が C2 と一致しない {route!r}")


def check_rows(occurrences, delegations, extracted, sources, pattern):
    fields, routes = rust_origin_contract()
    sites = Counter(tuple(row[:2]) for row in occurrences)
    missing = extracted.keys() - sites.keys()
    extra = sites.keys() - extracted.keys()
    if missing or extra or any(n != 1 for n in sites.values()):
        raise ValueError(f"出現の不一致 欠落 {sorted(missing)!r} / 過剰 {sorted(extra)!r} / 重複 {sum(n-1 for n in sites.values())}")
    seen = set()
    declarations = {}
    notation_calls = {}
    names = "|".join(re.escape(name) for name in NOTATION_RULES)
    lines = {file: code.splitlines() for file, code in sources.items()}
    for file, code in lines.items():
        raw = (SURFACE / (file + ".lean")).read_text(encoding="utf-8")
        notation = notation_locations(raw)
        decl = "—"
        for number, line in enumerate(code, 1):
            if match := DECL.match(line):
                decl = ":".join(match.groups())
            declarations[file, number] = "notation:" + notation[number] if number in notation else decl
            if number not in notation and not decl.startswith("theorem:"):
                for call in re.finditer(rf"\b({names})(?![\w!])", line):
                    notation_calls[file, f"{number}:{call.start() + 1}"] = call[1]
    for row in occurrences + delegations:
        file, coord, decl, rule, _, callee, category, position, *_ = row
        site = f"{file}:{coord}"
        lineno, col = map(int, coord.split(":"))
        if file not in lines or (file, coord) in seen or not 1 <= lineno <= len(lines[file]):
            raise ValueError(f"{site}: 不存在又は重複")
        seen.add((file, coord))
        code = lines[file][lineno - 1]
        if not 1 <= col <= len(code):
            raise ValueError(f"{site}: 列が不存在")
        column = col - 1
        if decl != declarations[file, lineno]:
            raise ValueError(f"{site}: 定義・補題が一致しない")
        if (file, coord) in extracted:
            if (decl, rule) != extracted[file, coord]:
                raise ValueError(f"{site}: 規則が一致しない")
            match = pattern.match(code, column)
            token = match[0]
            if not (token.startswith("child ") or token.endswith("++")):
                if callee != token:
                    raise ValueError(f"{site}: 呼出しが不一致 {callee!r} / {token!r}")
            elif (child := re.fullmatch(r"child (?:\w+ )?(\d+)", token)) and category == "子への移動":
                if not position.endswith(f"/{child[1]}"):
                    raise ValueError(f"{site}: 子の位置が不一致 {position!r} / {child[1]}")
                parent = re.search(r"(\w+)(?: [^()]*)? \((?:Check\.)?$", code[:column])
                if parent and parent[1] in CALLS and callee != parent[1]:
                    raise ValueError(f"{site}: 子を渡す呼出しが不一致 {callee!r} / {parent[1]!r}")
        else:
            token = callee
            if not re.match(re.escape(token) + r"(?![\w'])", code[column:]):
                raise ValueError(f"{site}: 補足する呼出しが不存在 {token!r}")
        if token.endswith("!") and token[:-1] in ROLE_PATHS:
            depth = ROLE_PATHS[token[:-1]]
            direct_or_indirect = f"直接はp、間接はp/{depth}"
            if position not in (f"p/{depth}", direct_or_indirect):
                raise ValueError(f"{site}: 位置の記法が不一致 {position!r} / p/{depth}")
        if (file, coord) in notation_calls and callee != notation_calls[file, coord]:
            raise ValueError(f"{site}: 位置の記法の呼出しが不一致")
        check_call_fields(row, code, column, token)
        check_rust_origin(site, row[11], fields, routes)
    if missing := notation_calls.keys() - seen:
        raise ValueError(f"位置の記法の呼出しが不足 {sorted(missing)!r}")


def digest(text):
    return sha256(text.encode("utf-8")).hexdigest()


def source_records(occurrences, delegations, sources):
    by_file = defaultdict(list)
    for row in occurrences + delegations:
        by_file[row[0]].append("\t".join(row))
    # 来歴の契約を、将来の Rust の観測結果と混同しない。
    c2 = c2_text()
    for file, code in sources.items():
        yield file, digest(code + c2), digest("\n".join(by_file[file]))


def check_annotations(occurrences, delegations, sources, expected):
    actual = {file: (code, rows) for file, code, rows in source_records(occurrences, delegations, sources)}
    if actual.keys() != expected.keys():
        raise ValueError("注記の照合対象のファイルが一致しない")
    for file, (code, rows) in actual.items():
        if code != expected[file][0]:
            raise ValueError(f"{file}: 照合対象の Lean 又は C2 の本文が変わった")
        if rows != expected[file][1]:
            raise ValueError(f"{file}: 照合した注記と一致しない")


def self_test(occurrences, delegations, extracted, sources, pattern, expected):
    def rejected(label, rows, check, message):
        try:
            check(rows)
        except ValueError as error:
            if message not in str(error):
                raise ValueError(f"自己検査「{label}」は別の理由で失敗した") from error
            print(f"自己検査「{label}」を拒否: {error}")
        else:
            raise ValueError(f"自己検査「{label}」を受理した")

    def structure(rows):
        check_rows(rows, delegations, extracted, sources, pattern)

    def annotations(rows):
        check_annotations(rows, delegations, sources, expected)

    # exprAs の結果の比較を、次に現れる式の伸張の注記で置き換える。
    index = next(i for i, row in enumerate(occurrences)
                 if row[0] == "CheckInfer" and row[2] == "def:inferExprFuel" and row[5] == "inferLe"
                 and row[4].startswith(".binary ")
                 and "exprAs" in sources[row[0]].splitlines()[int(row[1].split(":")[0]) - 1])
    original = occurrences[index]
    following = next(row for row in occurrences[index + 1:]
                     if row[0] == original[0] and row[1].split(":")[0] == original[1].split(":")[0]
                     and row[5] == "coerceExpr")
    shifted = original[:5] + following[5:]
    rejected("exprAs の注記のずれ", occurrences[:index] + [shifted] + occurrences[index + 1:],
             structure, "呼出しが不一致")
    nonexistent = original.copy()
    nonexistent[1] = f"{original[1].split(':')[0]}:99999"
    nonexistent[7] = "p"
    rejected("存在しない inferLe (p, 0)", occurrences + [nonexistent], structure, "過剰")

    for column, value, message in ((7, "p", "位置が不一致"), (8, "99", "index が不一致"),
                                   (9, "Γ", "文脈が不一致"), (10, "Φ", "文脈が不一致"),
                                   (11, "Argument{call,wrong}", "Rust の来歴の欄が C2 と一致しない")):
        edited = original.copy()
        edited[column] = value
        rejected(HEADER[column], occurrences[:index] + [edited] + occurrences[index + 1:],
                 structure, message)

    for column, value in ((4, "別の分岐"), (6, "形成・独立検査"), (9, "説明を変更"),
                          (10, "説明を変更"), (11, "別の来歴")):
        edited = original.copy()
        edited[column] = value
        rejected(HEADER[column], occurrences[:index] + [edited] + occurrences[index + 1:],
                 annotations, "照合した注記と一致しない")


def main():
    extracted, sources, counts, pattern = extract()
    occurrences = read_rows("key-occurrences.tsv")
    delegations = read_rows("key-delegations.tsv")
    check_rows(occurrences, delegations, extracted, sources, pattern)
    records = re.findall(r"^\| (\w+) \| ([0-9a-f]{64}) \| ([0-9a-f]{64}) \|$",
                         (HERE / "key-notes.md").read_text(encoding="utf-8"), re.MULTILINE)
    expected = {file: (source, notes) for file, source, notes in records}
    if len(expected) != len(records):
        raise ValueError("注記の照合記録が重複")
    check_annotations(occurrences, delegations, sources, expected)
    for file, count in counts.items():
        print(f"{file}.lean: {count}")
    print(f"現行 {len(counts)} ファイル・{len(extracted)} 出現、欠落0、過剰0、重複0")
    print(f"補足の呼出し・位置計算 {len(delegations)} 出現、全12欄一致")
    self_test(occurrences, delegations, extracted, sources, pattern, expected)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, IndexError) as error:
        raise SystemExit(str(error)) from error
