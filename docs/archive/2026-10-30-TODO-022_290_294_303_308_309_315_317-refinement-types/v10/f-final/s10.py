#!/usr/bin/env python3
"""候補 C の独立した宣言目録と、F-FINAL の観測を照合する。"""

import argparse
from collections import Counter, defaultdict
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

HEAD = os.environ.get("V10_HEAD", "")
MACHINES = {"mpgz690edgew", "m1macmini", "intelmacmini"}
KINDS = ("missing", "duplicate", "unknownOwner", "valueMismatch")
U64_MAX = 2**64 - 1


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read(path):
    return json.loads(path.read_bytes())


def sha(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def ref(root, path):
    return {"path": path.relative_to(root).as_posix(), "bytes": path.stat().st_size, "sha256": sha(path)}


def git(repo, *args):
    return subprocess.check_output(["git", "-C", str(repo), *args],
                                   env=dict(os.environ, GIT_OPTIONAL_LOCKS="0"), text=True).strip()


def state(repo):
    require(re.fullmatch(r"[0-9a-f]{40}", HEAD) and git(repo, "rev-parse", "HEAD") == HEAD, "実行 HEAD が異なる")
    require(not git(repo, "status", "--porcelain", "--untracked-files=all"),
            "採取と照合には実行 HEAD の清浄な作業木を使う")


def build_inventory(repo, dest):
    env = {k: v for k, v in os.environ.items() if not k.startswith("BENITOITE_")}
    env["CARGO_INCREMENTAL"] = "0"
    run = subprocess.run(
        ["cargo", "build", "--offline", "--locked", "-p", "benitoite", "--lib", "--features",
         "formal-exchange", "--message-format=json"],
        cwd=repo, env=env, text=True, stdout=subprocess.PIPE, check=True,
    )
    libs = {}
    for line in run.stdout.splitlines():
        row = json.loads(line)
        if row["reason"] != "compiler-artifact":
            continue
        name = row["target"]["name"]
        if name in {"benitoite", "serde_json", "sha2"}:
            for path in map(Path, row["filenames"]):
                if path.suffix == ".rlib":
                    libs[name] = path
    require(set(libs) == {"benitoite", "serde_json", "sha2"}, "採取器のライブラリがそろわない")
    generator = repo / "crates/benitoite/tests/random_programs/generator.rs"
    inventory = Path(__file__).resolve().with_name("inventory.rs")
    wrapper = dest / "inventory-main.rs"
    wrapper.write_text(
        "#[allow(dead_code)]\n#[path = " + json.dumps(str(generator), ensure_ascii=False) + "]\nmod generator;\n"
        "#[path = " + json.dumps(str(inventory), ensure_ascii=False) + "]\nmod inventory;\n"
        "fn main() { inventory::main(); }\n", encoding="utf-8",
    )
    binary = dest / "inventory"
    dep_dirs = sorted({str(path.parent) for path in libs.values()} |
                      {str(libs["benitoite"].parent / "deps")})
    subprocess.run(["rustc", "--edition=2024", "--crate-name", "s10_inventory",
                    "-o", str(binary), str(wrapper),
                    *[arg for name, path in sorted(libs.items()) for arg in ("--extern", f"{name}={path}")],
                    *[arg for path in dep_dirs for arg in ("-L", f"dependency={path}")]],
                   cwd=repo, env=env, check=True)
    return binary, env


def capture(repo, output, cases):
    state(repo)
    output.mkdir()
    binary, env = build_inventory(repo, output)
    rows = output / "expected.jsonl"
    with rows.open("xb") as stream:
        subprocess.run([str(binary), *cases], cwd=repo, env=env, stdout=stream, check=True)
    budget = None
    if not cases:
        source = output / "budget-source"
        subprocess.run([sys.executable, "-B", str(repo / "scripts/check/generate-budget.py"), str(source)],
                       cwd=repo, env=env, stdout=subprocess.DEVNULL, check=True)
        path = output / "budget.json"
        with path.open("xb") as stream:
            subprocess.run([str(binary), f"budget:{source}"], cwd=repo, env=env, stdout=stream, check=True)
        budget = ref(output, path)
    state(repo)
    stamp = {"head": HEAD, "inventory": ref(output, rows), "pilot": bool(cases), "budget": budget,
             "tools": {name: sha(Path(__file__).with_name(name)) for name in ("s10.py", "inventory.rs")}}
    (output / "capture.json").write_text(json.dumps(stamp) + "\n", encoding="utf-8")


def unique(rows, key, label):
    result = {}
    for row in rows:
        index = key(row)
        require(index not in result, f"{label}の重複 {index}")
        result[index] = row
    return result


def pair(row):
    return row["group"], row["input"]


def corpus_pair(row):
    return row["group"], row["name"]


def identity(body):
    return body["owner"], body["definition"]


def split_name(row):
    display, sep, raw = row["name"].rpartition(" (")
    require(sep and re.fullmatch(r"(?:fn|impl):[0-9]+\)", raw),
            f"交換の本体名の形が異なる {row['name']}")
    return display, raw[:-1]


def observed(corpus):
    """束縛番号は観測内での重複検査と照会の位置の対応にだけ使う。"""
    for row in corpus["definitions"]:
        scope = row["scope"]
        require(set(scope) in ({"inScope"}, {"accessor"}, {"outOfScope"}), "交換の scope が異なる")
        if "accessor" in scope:
            continue
        name, wire = split_name(row)
        if "outOfScope" in scope:
            if wire.startswith("fn:"):
                yield {"definition": name, "wire": wire, "outside": scope["outOfScope"]["elements"]}
            continue
        body = scope["inScope"]["surface"]
        impl, method = body["implementation"], body["method"]
        if impl is not None and method is None:
            require(wire == impl and body["effectiveProofSteps"] is None and body["header"]["proofSteps"] is None,
                    f"上位辞書単位が本体の上限を持つか鍵が異なる {name}")
            continue
        yield {"definition": name, "wire": wire, "owner": body["package"], "impl": impl,
               "method": method, "value": body.get("effectiveProofSteps"),
               "attribute": body["header"]["proofSteps"]}


def positive(value):
    return type(value) is int and 1 <= value <= U64_MAX


def join_bodies(expected, corpus, flag):
    """属性・継承値を照合し、交換内の束縛名から独立の宣言への対応を返す。"""
    index, seen, matched, outside, details, unowned = {}, set(), {}, [], [], []
    by_name = defaultdict(list)
    supers = {}
    implementations = unique(corpus["impls"], lambda row: row["name"], "実装")
    signatures = unique(corpus["classes"], lambda row: row["name"], "型クラス")
    classes = {}
    for row in corpus["definitions"]:
        match = re.fullmatch(r"(.*) supers \((impl:[0-9]+)\)", row["name"])
        if match:
            label, key = match.groups()
            if key in supers:
                flag("duplicate", {"superclassUnit": row["name"]})
            supers[key] = (label, row["scope"].get("inScope", {}).get("surface", {}).get("package"))
    for want in expected:
        key = identity(want)
        if key in index:
            flag("duplicate", {"expected": [index[key], want]})
            continue
        index[key] = want
        by_name[want["definition"]].append(key)
    unused = set(index)
    for row in observed(corpus):
        wire = row["wire"]
        if wire in seen:
            flag("duplicate", {"observed": row})
            continue
        seen.add(wire)
        if "outside" in row:
            outside.append(row)
            continue
        key = identity(row)
        if key not in index:
            unowned.append(row)
            continue
        if key not in unused:
            flag("duplicate", {"observed": row, "expected": index[key]})
            continue
        unused.remove(key)
        want = index[key]
        method = want["implementation"] is not None
        if not wire.startswith("fn:") or (row["impl"] is not None, row["method"] is not None) != (method, method):
            flag("unknownOwner", {"observed": row, "expected": want})
            continue
        if method:
            decl = want["implementation"]
            label = f"{decl['class']}[{decl['target']}]"
            parent = supers.get(row["impl"])
            impl = implementations.get(row["impl"])
            if parent not in ((label, want["owner"]), (label, None)) or impl is None:
                flag("unknownOwner", {"observed": row, "expected": want, "superclassUnit": parent})
                continue
            cls = (tuple(decl["classModule"]), decl["classDeclaration"])
            seen_class = classes.setdefault(impl["cls"], cls)
            if seen_class != cls or row["definition"] != f"{label}.{want['symbol']}":
                flag("unknownOwner", {"observed": row, "expected": want, "class": seen_class})
                continue
            if impl["cls"] in signatures:
                methods = [m["name"] for m in signatures[impl["cls"]]["methods"]]
                index_in_class = decl["classMethods"].index(want["symbol"])
                if index_in_class >= len(methods) or methods[index_in_class] != row["method"]:
                    flag("unknownOwner", {"observed": row, "expected": want, "classMethods": methods})
                    continue
        if (not positive(row["value"]) or row["value"] != want["expected"]["value"]
                or row["attribute"] != want["attribute"]
                or (row["attribute"] is not None and not positive(row["attribute"]))):
            flag("valueMismatch", {"observed": row, "expected": want})
        matched[wire] = want
        details.append({"observed": row, "expected": want})
    for row in unowned:
        candidates = [k for k in by_name[row["definition"]] if k in unused]
        flag("unknownOwner", {"observed": row, "candidates": candidates})
        # 所有先だけが違う行を欠落にも数えない。一意な場合に限る。
        if len(candidates) == 1:
            unused.remove(candidates[0])
    for row in outside:
        # この形には所有先も値もない。元宣言を一つに特定できた場合だけ
        # 「交換に名はあるが上限の欄がない」として区別する。
        candidates = [k for k in by_name[row["definition"]] if k in unused]
        if len(candidates) != 1:
            flag("unknownOwner", {"outOfScope": row, "candidates": candidates})
        else:
            key, = candidates
            unused.remove(key)
            details.append({"outOfScope": row, "expectedDeclaration": index[key]["declaration"],
                            "owner": index[key]["owner"]})
    for key in sorted(unused):
        flag("missing", {"expected": index[key]})
    return matched, details


def load_fixed_context(item, sidecar, catalog):
    """照会の添字が使う型クラス・メソッドの並びを交換側だけで復元する。"""
    classes = {}
    order = {}

    def add(row):
        name = row["name"]
        require(name not in classes, f"型クラスの重複 {name}")
        methods = [m["name"] for m in row["methods"]]
        require(len(set(methods)) == len(methods), f"メソッドの重複 {name}")
        classes[name] = methods
        for m in methods:
            order.setdefault(m, len(order))

    for row in item["classes"]:
        add(row)
    aliases, class_aliases = {}, {}
    for row in sidecar["standardRefs"]:
        left, right = row["keys"]
        if row["kind"] == "class":
            class_aliases[left] = right
        elif row["kind"] == "method":
            aliases[left] = right
    for row in catalog["classes"]:
        if row["name"] in class_aliases.values():
            add(row)
    catalog_impls = unique(catalog["implementations"], lambda r: r["key"], "標準実装")
    for row in sidecar["impls"]:
        binding = row["bodyKeys"]
        fixed = catalog_impls[binding["implementation"]]
        require(binding["cls"] == fixed["cls"] and len(binding["methods"]) == len(fixed["methods"]),
                "標準実装の型クラスの情報が異なる")
        for (source, written), (name, target) in zip(binding["methods"], fixed["methods"]):
            require(written == target and aliases.get(source, name) == name, "標準メソッドの別名が異なる")
            aliases[source] = name
    return classes, order, aliases, class_aliases


def query_paths(item, sidecar, catalog, matched, flag):
    classes, order, aliases, class_aliases = load_fixed_context(item, sidecar, catalog)
    impls = unique(enumerate(item["impls"]), lambda p: p[1]["name"], "実装")
    paths = {}
    function_index = 0
    for body in observed(item):
        if "outside" in body:
            continue
        if body["impl"] is None:
            path = (0, function_index)
            function_index += 1
        else:
            impl = body["impl"]
            if impl not in impls:
                flag("unknownOwner", {"methodWithoutImplementation": body})
                continue
            i, row = impls[impl]
            cls = class_aliases.get(row["cls"], row["cls"])
            method = aliases.get(body["method"], body["method"])
            if method not in classes.get(cls, ()):
                flag("unknownOwner", {"methodOutsideClass": body, "class": cls})
                continue
            want = matched.get(body["wire"])
            if want is not None:
                index = want["implementation"]["classMethods"].index(want["symbol"])
                if classes[cls].index(method) != index:
                    flag("unknownOwner", {"methodOutsideSignature": body, "expected": want})
                    continue
            path = (1, i, 1, order[method])
        if path in paths:
            flag("duplicate", {"bodyPath": path, "observed": body})
            continue
        paths[path] = matched.get(body["wire"])
    return paths, (function_index, len(impls))


def check_query(row, paths, sizes, multiplier, flag):
    p = row["path"]
    require(isinstance(p, list) and len(p) >= 4 and all(type(x) is int and 0 <= x < 2**32 for x in p)
            and p[0] in (0, 1) and p[2] == 1 and (p[0] == 0 or len(p) >= 5),
            f"照会の本体位置が不正 {p}")
    if p[1] >= sizes[p[0]]:
        # 標準固定・旧来の標準の位置は F-FINAL の応答器と既存の比較が照合する。
        return "standard"
    key = tuple(p[:2 if p[0] == 0 else 4])
    want = paths.get(key)
    if want is None:
        flag("unknownOwner", {"query": row})
        return "unresolved"
    expected = want["expected"]["value"]
    if (not positive(row["productionLimit"]) or not positive(row["comparisonLimit"])
            or row["productionLimit"] != expected or row["comparisonLimit"] != min(expected * multiplier, U64_MAX)):
        flag("valueMismatch", {"query": row, "expected": want})
    return "user"


def verify_artifact(root, item):
    require(root.is_dir(), f"資料の置き場がない {root}")
    path = root / item["path"]
    require(path.is_file() and path.resolve().is_relative_to(root.resolve()) and ref(root, path) == item,
            f"資料の指紋が異なる {item['path']}")
    return path


def check_rust(rust, item, flag):
    excluded = item["excluded"]
    if rust["status"] == "accepted":
        if excluded:
            flag("valueMismatch", {"rust": rust, "excluded": excluded})
    elif rust["status"] == "preparationFailed":
        if len(excluded) != 1 or not excluded[0].startswith("entry: NoMainFile "):
            flag("valueMismatch", {"rust": rust, "excluded": excluded})
    else:
        diagnostic = item.get("rustDiagnostic", {})
        at = diagnostic.get("location")
        if (rust["errors"] != excluded or diagnostic.get("code") != rust["code"]
                or (None if at is None else {k: at[k] for k in ("source", "start", "end")}) != rust["location"]):
            flag("valueMismatch", {"rust": rust, "excluded": excluded, "rustDiagnostic": diagnostic})


def proof_runs(f, folder, runs, item, sidecar, catalog, matched, config, get, flag):
    paths, sizes = query_paths(item, sidecar, catalog, matched, flag)
    multiplier = config["proofExchange"]["proofMultiplier"]
    limits, finals, totals = [], {}, Counter()
    reports = {}
    hashes = {f"{role}Sha256": sha(folder / f"exchange/{role}.json")
              for role in ("corpus", "builtins", "stdlib")}
    for run in runs:
        key, entry = run["key"], run["entry"]
        tag = f._canonical(entry)
        require(tag not in finals, f"同じ証明交換の終端が複数ある {key} {entry}")

        def get_report(artifact):
            identity = artifact["path"], artifact["sha256"], artifact["bytes"], entry != f._ORIGINAL
            if identity not in reports:
                report = read(get(artifact))
                reports[identity] = report, f._proof_reports(report, key, entry != f._ORIGINAL)
            return reports[identity]

        report, exchanges = get_report(run["final"])
        exchange = exchanges[tag]
        basis = exchange["basis"]
        require(basis["key"] == dict(key, kind="program", name=None) and basis["entry"] == entry
                and basis["proofMultiplier"] == multiplier and all(basis[k] == h for k, h in hashes.items()),
                f"証明交換が別の入力または倍率に対応する {key} {entry}")
        contexts = {}

        def query(row):
            identity = f._query_identity(row), f._query_context(row)
            if identity not in contexts:
                contexts[identity] = check_query(row, paths, sizes, multiplier, flag)
                totals[contexts[identity]] += 1
            return identity

        for round_ in run["rounds"]:
            qref = round_["queries"]
            if qref is not None:
                document = read(get(qref))
                require(document["basis"] == basis, f"照会が別の入力を指す {key}")
                for row in document["queryRows"]:
                    ident = query(row)
                    limits.append(dict(entry=entry, round=round_["round"], path=row["path"], index=row["index"],
                                       candidate=row["candidate"], productionLimit=row["productionLimit"],
                                       comparisonLimit=row["comparisonLimit"], body=contexts[ident],
                                       priority=next((row[field] for field in ("priority", "rank") if field in row), None),
                                       aboveProductionLimit=None, usedOperations=None, responseStatus=None))
            # 終端が照会を借用した場合にも、ラウンド 0 の応答に付いた上限を調べる。
            recheck = get_report(round_["recheck"])[1][tag]
            require(recheck["basis"] == basis, f"再検査が別の入力を指す {key}")
            for field in ("responses", "aboveProductionLimit", "comparisonLimitExceeded",
                          "notProved", "unanswered", "rejectedCertificates"):
                for response in recheck.get(field, []):
                    if not isinstance(response, dict) or "query" not in response:
                        continue
                    row = response["query"]
                    ident = query(row)
                    used = response.get("usedOperations")
                    over = None if used is None else used > row["productionLimit"]
                    limits.append(dict(entry=entry, round=response.get("round", round_["round"]), path=row["path"],
                                       index=row["index"], candidate=row["candidate"], body=contexts[ident],
                                       priority=response.get("priority", row.get("priority")),
                                       productionLimit=row["productionLimit"], comparisonLimit=row["comparisonLimit"],
                                       aboveProductionLimit=over, usedOperations=used, responseStatus=response.get("status")))
        assessment = run["assessment"]
        # 件数は既存の評価の単位（用途・候補・入力条件）と照合する。
        counted_above = {(f._query_identity(r["query"]), f._query_context(r["query"]))
                         for r in [*exchange.get("aboveProductionLimit", []), *exchange.get("responses", [])]
                         if r.get("usedOperations") is not None and r["usedOperations"] > r["query"]["productionLimit"]}
        require(len(counted_above) == assessment["aboveProductionLimit"],
                f"製品上限超過の終端の件数が異なる {key} {entry}")
        finals[tag] = dict(report=report, artifact=run["final"], assessment=assessment)
    return limits, finals, totals


def verify_plan(f, repo, run_root, workers, summary_dir):
    def surface_id(identifier):
        return identifier.startswith(("surface-all-", "budget-whole-inner-"))

    prep_path = run_root / "prep/execution-plan.json"
    plan = f._read(prep_path)
    plan_sha = sha(prep_path)
    require(plan["head"] == HEAD and plan["profile"] == "full" and f._distributed(plan),
            "prepare の実行 HEAD または計画の構成が異なる")
    require(f._read(summary_dir / "summary.json")["planSha256"] == plan_sha,
            "集計が別の計画を指す")
    config = plan["config"]
    require(config["exchangeVersions"]["corpus"] == 21 and config["seed"] == 0
            and config["productionProofMultiplier"] == 1
            and config["proofExchange"]["proofMultiplier"] == 10, "版・種・倍率がこの全比較と異なる")
    units, tools = f._plan(plan, None)
    surface = {identifier: unit for identifier, unit in units.items()
               if unit["stage"] in {"surface-all", "budget-whole-inner"}}
    budget, = [key for key, val in surface.items() if val["stage"] == "budget-whole-inner"]
    # 準備後に作り、起動判断に固定した配分を読む。
    with (run_root / "parts.tsv").open(encoding="utf-8", newline="") as stream:
        assignments = unique(csv.DictReader(stream, delimiter="\t"), lambda row: row["id"], "機械の割り当て")
    assigned = {key for key in assignments if surface_id(key)}
    require(surface.keys() == assigned, "表層と解析上限の計画が固定の割り当てと異なる")
    # 採用した part.json の指紋は、元の置き場から集計した時点の記録と照合する。
    stages = unique((row for row in f._read(summary_dir / "stages.json") if surface_id(row["id"])),
                    lambda row: row["id"], "集計の表層と解析上限の部分")
    require(surface.keys() == stages.keys(), "集計の表層と解析上限の部分が計画と異なる")
    require(workers.keys() == MACHINES and len(set(workers.values())) == len(MACHINES)
            and all(root.is_dir() and root.is_relative_to(run_root) for root in workers.values()),
            "三機の異なる出力ディレクトリを実行の置き場の下に指定する")
    locations = defaultdict(list)
    for node, root in workers.items():
        for folder in root.iterdir():
            if not surface_id(folder.name):
                continue
            path = folder / "part.json"
            if path.exists() or path.is_symlink():
                require(folder.name in surface, f"計画にない表層または解析上限の部分 {folder.name}")
                locations[folder.name].append((node, path))
    parts, placed = {}, {}
    for identifier, unit in surface.items():
        seen = locations[identifier]
        require(len(seen) == 1, f"三機の部分の欠落または重複 {identifier}（{len(seen)} 件）")
        node, path = seen[0]
        require(path.is_file() and not path.is_symlink() and not path.parent.is_symlink(),
                f"部分が元の出力ディレクトリにない {identifier}")
        require(assignments[identifier]["machine"] == node, f"部分が割り当てと異なる機械にある {identifier}")
        adoption = path.with_name("reuse-adoption.json")
        require(not (adoption.exists() or adoption.is_symlink()), f"旧結果を再利用した部分 {identifier}")
        part = f._read(path)
        f._version(part, "part")
        require(part["planSha256"] == plan_sha and all(part[field] == unit[field] for field in f._UNIT_FIELDS),
                f"部分が別の計画・段・入力を指す {identifier}")
        machine, _ = f._part_environment(part, unit, plan, tools)
        require(machine == node, f"部分に記録した機械が異なる {identifier}")
        f._exit(part["exit"])
        stage = stages[identifier]
        require(stage["planSha256"] == plan_sha and stage["machine"] == node and stage["sha256"] == sha(path),
                f"部分の計画・機械・指紋が集計と異なる {identifier}")
        if identifier != budget:
            for key in unit["keys"]:
                pair_ = f._input_key(key)
                require(pair_ not in placed, f"計画の表層部分で入力が重複 {pair_}")
                placed[pair_] = identifier
        parts[identifier] = (path.parent, part)
    registered = repo / "crates/benitoite/tests/desugar_export"
    routing = unique(read(registered / "routing-manifest.json"), corpus_pair, "固定の入口・範囲の記録")
    p1 = read(registered / "exchange-manifest.json")
    programs = unique(p1["programs"], corpus_pair, "外部参照の固定記録")
    require(routing.keys() == placed.keys() == programs.keys(), "固定の範囲の記録と計画の入力集合が異なる")
    outside = {key: row.get("p1Outside", p1["p1OutsideByGroup"].get(key[0], []))
               for key, row in programs.items()}
    whole = parts.pop(budget)
    return plan, plan_sha, parts, placed, routing, outside, whole


def verify_above(f, summary_dir, above):
    previous = unique(f._read(summary_dir / "above-production.json"),
                      lambda row: f._input_key(row["key"]), "集計の製品上限超過")
    require(above == {key: sum(p["count"] for p in row["proofs"]) for key, row in previous.items()},
            "S10 と集計で製品上限超過の入力鍵・照会数が異なる")


def exchange_definition(item, original):
    """元の定義名を、受理対照と比較の交換が共有する束縛キーへ結ぶ。"""
    require(isinstance(original, str) and original, "Rust の元定義名がない")
    matches = []
    for row in item["definitions"]:
        parts = re.fullmatch(r"(.+) \((fn:(?:0|[1-9][0-9]*))\)", row["name"])
        if parts is not None and parts[1].removeprefix(".") == original.removeprefix("."):
            require("inScope" in row["scope"], "解析上限の元定義が交換で対象外")
            matches.append(parts[2])
    require(len(matches) == 1, "解析上限の元定義を交換の単一の定義に結べない")
    return matches[0]


def check_whole_budget(f, run_root, capture_meta, inventory, materials, whole, flag, counts):
    """Rust の拒否入力と、交換用の受理対照を混同しない。"""
    root, part = whole
    bundle = run_root / "prep/bundle"
    spec = read(verify_artifact(inventory, capture_meta["budget"]))
    key = pair(spec)
    [planned] = part["keys"]
    require(f._input_key(planned) == key == ("golden", "budget-whole-inner"), "解析上限の入力鍵が違う")
    require(spec["original"]["rust"]["code"] == "E0519" and spec["rust"]["status"] == "accepted",
            "解析上限の元入力と受理対照の結果が違う")
    for source, expected_name in ((spec["original"]["sources"], "budget-whole-inner"),
                                  (spec["sources"], "budget-whole-inner-counterpart.bnt")):
        [artifact] = source
        require(artifact["path"] == expected_name, "解析上限の元資料の名が違う")
        name = expected_name if expected_name.endswith(".bnt") else expected_name + ".bnt"
        path = f"whole-budget/source/{name}"
        require(verify_artifact(bundle, dict(artifact, path=path))
                == verify_artifact(bundle, materials[path]), "解析上限の再生成と束の内容が異なる")
    name = "whole-budget/at-entry/budget-whole-inner/named-programs-corpus.json"
    corpus = verify_artifact(bundle, materials[name])
    files = unique(part["artifacts"], lambda r: r["path"], "解析上限の部分の資料")

    def get(name):
        return verify_artifact(root, files[name])

    documents, definition_keys = {}, []
    position = spec["originalPosition"]
    for label, path in (("bundle", corpus), ("part", get("corpus.json"))):
        document = read(path)
        [item] = document["inputs"]
        require(document["version"] == 21 and corpus_pair(item) == key and not item["excluded"],
                "解析上限の交換は受理対照からの corpus 21 でなければならない")
        definition_keys.append(exchange_definition(item, position["definition"]))
        matched, details = join_bodies(spec["bodies"], item, lambda k, d: flag(k, dict(d, copy=label)))
        documents[label] = dict(artifact=ref(run_root, path), bodies=details)
        counts[f"wholeBudgetBodies:{label}"] = len(matched)
    [verdict] = part["rows"]
    require(f._row_key(verdict["key"]) == (*key, "program", None) and verdict["rust"]["code"] == "E0519",
            "解析上限の元入力の拒否と worker が対応しない")
    terminal_path = get("surface.json")
    report = read(terminal_path)
    [command] = part["commandExits"]
    require((report["group"], report["input"], report["definition"]) == (*key, None)
            and f._input_key(command["key"]) == key, "解析上限の起動または終端が別入力を指す")
    f._exit(command["exit"], expected=1)
    cover = report["result"]["cover"]
    observed = verdict["rust"]["detail"]
    f._whole_budget_diagnostic(observed)
    require(verdict["comparison"] == "expectedRejection" and report["result"]["ok"] is False
            and cover["reason"] == "budgetExceeded", "E0519 の解析上限の理由が異なる")
    location = spec["original"]["rust"]["location"]
    require(location["source"] == key[1] and type(location["start"]) is int and type(location["end"]) is int
            and 0 <= location["start"] < location["end"] and type(position["surfacePreorder"]) is int,
            "Rust の E0519 の主位置が不正")
    actual_source = verify_artifact(bundle, materials["whole-budget/source/budget-whole-inner.bnt"])
    source = actual_source.read_bytes()
    require(location["end"] <= len(source), "Rust の E0519 の主位置が元ソースの外")
    # 開始・終了が UTF-8 の途中なら decode が失敗する。
    source[:location["start"]].decode()
    source[location["start"]:location["end"]].decode()
    require(definition_keys[0] == definition_keys[1], "解析上限の交換同士で定義の鍵が異なる")
    expected_key = dict(definition=definition_keys[0], surfacePreorder=position["surfacePreorder"])
    require(cover["key"] == expected_key, "E0519 の主位置に対応する定義または先行順番号が異なる")
    require(f._scope_runs_match(report, observed, expected_key["definition"]), "E0519 の scopeRuns が異なる")
    documents["position"] = dict(rust=location, rustDefinition=position["definition"], lean=cover["key"])
    terminal = ref(run_root, terminal_path)
    return dict(key=dict(planned, kind="program", name=None), condition="wholeBudget",
                afterHead=HEAD, beforeHead=None, before=None, rust=spec["original"]["rust"],
                entry=spec["original"]["entry"], counterpart=spec,
                part=part["id"], copies=documents, lean=dict(status=verdict["lean"]["status"],
                    reason=verdict["reason"], terminalArtifact=terminal, terminalExit=command["exit"],
                    productionResultOk=None, limits=[]))


def population(repo, expected):
    """独立した目録の群別の件数を、承認済みの交換の固定目録の群別の数と照合する。

    件数は版ごとに変わる（V10.07 で golden に List の長さの 13 件を加えた）ので決め打ちしない。
    鍵の集合の一致は、計画の入力集合との照合（verify_plan）が確かめる。
    """
    registered = read(repo / "crates/benitoite/tests/desugar_export/exchange-manifest.json")["programs"]
    observed, wanted = Counter(g for g, _ in expected), Counter(row["group"] for row in registered)
    require(observed == wanted, f"独立した入力目録の件数が固定目録と異なる {dict(observed)} != {dict(wanted)}")
    return dict(observed)


def audit(f, repo, run_root, workers, summary_dir, inventory, output):
    from interval_artifacts import input_rows

    state(repo)
    expected_path = inventory / "expected.jsonl"
    capture_meta = read(inventory / "capture.json")
    require(capture_meta["head"] == HEAD and not capture_meta["pilot"]
            and verify_artifact(inventory, capture_meta["inventory"]) == expected_path
            and capture_meta["tools"] == {name: sha(Path(__file__).with_name(name))
                                          for name in ("s10.py", "inventory.rs")},
            "同じ版・全件・同じ採取器の目録ではない")
    with expected_path.open(encoding="utf-8") as stream:
        expected = unique((json.loads(line) for line in stream), pair, "独立した入力")
    population(repo, expected)
    plan, plan_sha, parts, placed, routing, outside, whole = verify_plan(f, repo, run_root, workers, summary_dir)
    require(expected.keys() == placed.keys(), "独立した入力と計画の入力集合が異なる")
    bundle = run_root / "prep/bundle"
    materials = unique(plan["artifacts"], lambda item: item["path"], "束の資料")
    corpus_ref = materials["named-programs-corpus.json"]
    corpus = verify_artifact(bundle, corpus_ref)
    for key, spec in expected.items():
        if key[0] == "random":
            source, = spec["sources"]
            require(source == materials[key[1]], f"生成器で再現した入力が束と異なる {key}")
            verify_artifact(bundle, source)
    catalog = read(repo / "formal/Benitoite/Exchange/standard/catalog.json")
    output.mkdir()
    errors, counts, by_input, combined = [], Counter(), {}, set()

    def flag(kind, info):
        errors.append(dict(key=dict(group=current[0], input=current[1]), evidence=label, kind=kind, **info))

    bundle_keys = set()
    bundle_fingerprints = {}
    for item in input_rows(corpus):
        current = corpus_pair(item)
        label = "bundle"
        if current in bundle_keys:
            flag("duplicate", {"detail": "束で入力が重複"})
            continue
        bundle_keys.add(current)
        if current not in expected:
            flag("unknownOwner", {"detail": "束に予定外の入力"})
            continue
        spec = expected[current]
        check_rust(spec["rust"], item, flag)
        scopes = Counter(next(iter(r["scope"])) for r in item["definitions"])
        # outOfScope の扱いは既存の固定ルートに限る。変更で値の欠落を隠さない。
        if scopes != routing[current]["scopes"]:
            flag("valueMismatch", {"expectedScopes": routing[current]["scopes"], "observedScopes": scopes})
        matched, bodies = join_bodies(spec["bodies"], item, flag)
        counts["sourceDeclarations"] += len(spec["bodies"])
        counts["bundleBodies"] += len(matched)
        counts["withoutBudgetInCorpus"] += sum("outOfScope" in b for b in bodies)
        counts[spec["rust"]["status"]] += 1
        # 本体に加え、交換内の鍵・宣言表の順・Rust の診断も同じ写しであることを調べる。
        bundle_fingerprints[current] = hashlib.sha256(f._canonical(item).encode()).hexdigest()
        by_input[current] = dict(key=dict(group=current[0], input=current[1], kind="program", name=None),
                                 condition="F-FINAL", entry=spec["entry"], rust=spec["rust"],
                                 rustExcluded=item["excluded"],
                                 fixtureSha256=hashlib.sha256(f._canonical(spec["sources"]).encode()).hexdigest(),
                                 afterHead=HEAD, beforeHead=None, before=None, bundleBodies=bodies, part=None)
    for current in sorted(expected.keys() - bundle_keys):
        label = "bundle"
        flag("missing", {"detail": "束に入力がない"})
    for identifier, (root, part) in parts.items():
        files = unique(part["artifacts"], lambda r: r["path"], "部分の資料")

        def get(artifact):
            require(files.get(artifact["path"]) == artifact, "参照が部分の目録にない")
            return verify_artifact(root, artifact)

        def at(path):
            return get(files[path])

        report_path = at("surface-report.json")
        report = read(report_path)
        require("reuseSha256" not in report and not report.get("reused"), f"旧入力を再利用した表層部分 {identifier}")
        report_ref = ref(run_root, report_path)
        require(report["proofRuns"] == part["proofRuns"] and report["commandExits"] == part["commandExits"],
                f"worker の表層報告と部分台帳の起動・証明交換が異なる {identifier}")
        children = unique((c for c in report["commandExits"] if f._production_child(part, plan["config"], c)),
                          lambda child: f._input_key(child["key"]), "倍率 1 の起動")
        runs = defaultdict(list)
        for run in report["proofRuns"]:
            runs[f._input_key(run["key"])].append(run)
        require(set(runs) <= {f._input_key(k) for k in part["keys"]}, "予定外の証明交換がある")
        label = identifier
        require([r["key"] for r in report["inputs"]] == part["keys"], f"表層部分の入力の位置が違う {identifier}")
        for pos, outcome in enumerate(report["inputs"]):
            current = f._input_key(outcome["key"])
            require(current not in combined and placed[current] == identifier, f"入力が複数部分にある {current}")
            combined.add(current)
            slot = f"input-{pos:04d}"
            require(read(at(f"{slot}/scope.json")) == outcome, f"表層部分の範囲が異なる {current}")
            if current not in by_input:
                continue
            row = by_input[current]
            row.update(part=identifier, scope=outcome, surfaceReport=report_ref)
            require(outcome["rustExcluded"] == row["rustExcluded"] and outcome["outsideNames"] == outside[current],
                    f"worker の Rust 除外または外部参照が別の入力を指す {current}")
            has_exchange = not outcome["rustExcluded"] and not outcome["outsideNames"]
            if not has_exchange:
                require(current not in children and current not in runs
                        and f"{slot}/exchange/corpus.json" not in files and f"{slot}/production.json" not in files,
                        f"未割り当ての終端または書き出し {current}")
                require(outcome["original"] is None and outcome["batch"] is None, f"未実行だが終端がある {current}")
                row["lean"] = {"status": "notRun" if outcome["rustExcluded"] else "outOfScope",
                               "reason": outcome["rustExcluded"] or outcome["outsideNames"],
                               "resultOk": None, "proofStatus": "notRun", "terminalArtifact": None,
                               "productionResultOk": None, "production": None, "limits": []}
                counts[row["lean"]["status"]] += 1
                continue
            config = plan["config"]
            exchange_files = [at(f"{slot}/exchange/{role}.json") for role in ("corpus", "builtins", "stdlib")]
            docs = [read(path) for path in exchange_files]
            require(docs[0]["version"] == 21, "表層部分の corpus の版が違う")
            items = []
            for doc in docs:
                [item] = doc["inputs"]
                require(corpus_pair(item) == current, f"表層部分の交換が別の入力を指す {current}")
                items.append(item)
            item, _, sidecar = items
            if hashlib.sha256(f._canonical(item).encode()).hexdigest() != bundle_fingerprints[current]:
                flag("valueMismatch", {"detail": "部分の corpus が束の入力と異なる"})
            matched, bodies = join_bodies(expected[current]["bodies"], item, flag)
            limits, finals, totals = proof_runs(f, root / slot, runs.pop(current, []), item, sidecar, catalog,
                                               matched, config, get, flag)
            require(f._canonical(f._ORIGINAL) in finals, f"Lean の実入口の終端がない {current}")
            terminal = finals[f._canonical(f._ORIGINAL)]
            strict = terminal["report"]
            require((strict["group"], strict["input"], strict["definition"]) == (*current, None)
                    and outcome["original"]["result"] == strict["result"], f"Lean の終端が別の入力を指す {current}")
            production = at(f"{slot}/production.json")
            require(current in children, f"倍率 1 の起動がない {current}")
            child = children.pop(current)
            production_ok = f._production_result(root, root / slot, outcome["key"], exchange_files, config, child)
            proof_ok = all(end["assessment"]["status"] == "complete" and
                           end["assessment"]["rejectedCertificates"] == 0 for end in finals.values())
            above_count = sum(end["assessment"]["aboveProductionLimit"] for end in finals.values())
            row.update(surfaceBodies=bodies, exchange=ref(run_root, exchange_files[0]), lean=dict(
                status=f._strict_result_status(strict["result"]), resultOk=strict["result"]["ok"],
                proofStatus="complete" if proof_ok else "incomplete", reason=outcome["original"]["reason"],
                terminalArtifact=ref(run_root, root / terminal["artifact"]["path"]),
                production=ref(run_root, production), productionResultOk=production_ok,
                productionStatus=f._strict_result_status(read(production)["result"]), productionExit=child["exit"],
                aboveProductionQueries=above_count, limits=limits))
            counts["surfaceBodies"] += len(matched)
            counts["productionTerminals"] += 1
            counts["aboveProductionInputs"] += bool(above_count)
            counts["aboveProductionQueries"] += above_count
            for mode, n in totals.items():
                counts[f"queries:{mode}"] += n
            if not proof_ok or row["lean"]["status"] != "accepted":
                counts["unresolvedLean"] += 1
        require(not children and not runs, f"未結合の倍率 1 の起動・証明交換 {identifier}")
    require(combined == placed.keys(), "全表層部分の入力集合が違う")
    above = {key: rec["lean"]["aboveProductionQueries"] for key, rec in by_input.items()
             if rec.get("lean", {}).get("aboveProductionQueries", 0)}
    verify_above(f, summary_dir, above)
    current = ("golden", "budget-whole-inner")
    label = whole[1]["id"]
    by_input[current] = check_whole_budget(f, run_root, capture_meta, inventory, materials, whole, flag, counts)
    with (output / "p1-acceptance.jsonl").open("x", encoding="utf-8") as stream:
        for _, row in sorted(by_input.items()):
            rust = row["rust"]
            # 通常検査のライブラリ入口を使うので、入力ごとの CLI の終了はない。
            row["after"] = dict(rust, exit=None)
            row["classification"] = ("currentOnly" if row["lean"]["status"] == "accepted"
                                     or rust["status"] == "rejected" else "notComparable")
            row["reason"] = row["lean"].get("reason") or "同一条件の旧版の採取はない"
            stream.write(f._canonical(row) + "\n")
    summary = dict(scope="検証済みの合成と元の表層・解析上限の部分を照合",
                   head=HEAD, planSha256=plan_sha, inputCounts=dict(Counter(g for g, _ in expected)),
                   wholeBudgetInputs=1,
                   corpus=corpus_ref, inventory=capture_meta["inventory"], counts=dict(counts),
                   violations={k: sum(e["kind"] == k for e in errors) for k in KINDS},
                   aboveProductionKeys=[dict(group=g, input=i, queries=above[(g, i)]) for g, i in sorted(above)],
                   differences=errors)
    (output / "s10-summary.json").write_text(json.dumps(summary, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"S10（合成との照合）{len(by_input)} 入力、束の本体 {counts['bundleBodies']}、部分の本体 {counts['surfaceBodies']}、"
          f"上限の照合の差 {summary['violations']}、Lean 未完 {counts['unresolvedLean']}")
    return bool(errors or counts["unresolvedLean"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    cmd = parser.add_subparsers(dest="action", required=True)
    cap = cmd.add_parser("capture")
    cap.add_argument("repo", type=Path)
    cap.add_argument("output", type=Path)
    cap.add_argument("--case", action="append", default=[])
    run = cmd.add_parser("audit")
    for name in ("repo", "run_root", "inventory", "output"):
        run.add_argument(name, type=Path)
    run.add_argument("--summary", type=Path, required=True, metavar="DIR")
    run.add_argument("--worker", action="append", required=True, metavar="MACHINE=DIR")
    args = parser.parse_args()
    repo = args.repo.resolve(strict=True)
    if args.action == "capture":
        capture(repo, args.output.resolve(), args.case)
        return 0
    names = dict(arg.split("=", 1) for arg in args.worker)
    require(len(args.worker) == len(names) and names.keys() == MACHINES,
            "三機の元の出力を一つずつ指定する")
    workers = {node: Path(path).resolve(strict=True) for node, path in names.items()}
    sys.path.insert(0, str(repo / "scripts/check"))
    import formal_plan
    return int(audit(formal_plan, repo, args.run_root.resolve(strict=True), workers,
                     args.summary.resolve(strict=True), args.inventory.resolve(strict=True), args.output.resolve()))


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, KeyError, AssertionError, subprocess.CalledProcessError) as error:
        sys.exit(f"S10 照合未完: {error}")
