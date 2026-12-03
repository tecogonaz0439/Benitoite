"""束縛に続く必須の葉を、単独入口の証明交換で照合する。"""

import sys

from replay import DOCS, REPO, execute, read, require, write

sys.path.insert(0, str(REPO / "scripts/check"))
import formal_plan as plan

# formal_check/cycle.rs と ProofRecheck.lean の単独入口に合わせる。
MAX_ROUNDS = 2
MULTIPLIER = 10
DEFAULT_STEPS = 100000
FLAGS = ["--proof-multiplier", str(MULTIPLIER), "--proof-steps", str(DEFAULT_STEPS)]
CONFIG = {"exchangeVersions": plan._DOCUMENT_VERSIONS}
NO_PROGRESS = "no progress: no new or changed pending query"


def basis_for(files, item):
    hashes = {f"{role}Sha256": plan.digest(file)
              for role, file in zip(("corpus", "builtins", "stdlib"), files)}
    return dict(key=dict(group=item["group"], input=item["name"], kind="program", name=None),
                entry=plan._ORIGINAL, proofSteps=dict(value=DEFAULT_STEPS, source="--proof-steps"),
                proofMultiplier=MULTIPLIER, **hashes)


def index_rounds(directory, basis):
    indexes = plan._index(directory / "index.json")
    actual, rounds = indexes.pop(plan._canonical(plan._ORIGINAL))
    require(not indexes and actual == basis, f"{directory}: 索引の入口または指紋が異なる")
    return rounds


def reported_answers(result, answered, body_path):
    verified = {}
    for row in result["responses"]:
        key = (row["round"], plan._query_identity(row))
        require(key in answered and key not in verified, "再検査に余分または重複した応答がある")
        q, answer, _ = answered[key]
        want = {"used", "unused", "undetermined"} if answer["status"] == "proved" else {answer["status"]}
        require(row["query"] == q and row["usedOperations"] == answer["usedOperations"]
                and row["status"] in want, "発行時と再検査の照会・操作数・状態が異なる")
        verified[key] = row["status"]
    require(verified.keys() == answered.keys(), "再検査の応答が欠落した")

    leaves = []
    for key, (query, answer, required) in answered.items():
        path = query["path"]
        goal = query["goal"]
        if required and path[:4] == [*body_path, 1] and set(goal) == {"lt"}:
            lt = goal["lt"]
            right = lt["right"]
            if lt["left"] == {"integer": {"value": 0}} and set(right) == {"var"}:
                one = {"integer": {"value": 1}}
                eq = [{"eq": {"left": right, "right": one}}, {"eq": {"left": one, "right": right}}]
                has_relation = any(predicate in query["premises"] for predicate in eq)
                leaves.append(dict(round=key[0], query=query, equality=has_relation,
                                   responseStatus=answer["status"], responseReason=answer["reason"],
                                   usedOperations=answer["usedOperations"], recheckStatus=verified[key]))
    return leaves


def acceptance(raw, exchange, leaves, rc, rounds, body_path, related):
    require(rounds > 0 and exchange["round"] == rounds and exchange["nextRound"] is None
            and leaves, "後続の必須の葉または再検査の終端を採取できない")
    require(all(type(row["usedOperations"]) is int
                and 0 <= row["usedOperations"] <= row["query"]["comparisonLimit"] for row in leaves),
            "後続の葉の操作数が未出力か比較上限外")
    if related:
        require(rc == 0 and exchange["stage"] == "rechecked" and exchange["reason"] is None
                and raw["result"] == {"ok": True}, f"関係付きの交換が受理されなかった: {raw['result']}")
        require(any(row["equality"] and row["responseStatus"] == "proved" and row["recheckStatus"] == "used"
                    for row in leaves), "y = 1 を前提に証明し、再検査で採用した葉がない")
    else:
        require(rc == 1 and exchange["stage"] == "failed" and exchange["reason"] == NO_PROGRESS
                and plan._strict_result_status(raw["result"]) == "rejected"
                and raw["result"]["error"]["path"] == body_path,
                f"基の型の交換が既知の位置と理由で終端拒否にならない: {raw['result']}")
        require(all(not row["equality"] and row["responseStatus"] == "unproved"
                    and row["responseReason"] == "counterexample" for row in leaves),
                "基の型で y = 1 を持たない未証明の葉と一致しない")


def cycle(lean, solver, folder, body_path, steps, *, related):
    folder = folder.resolve()
    log = folder / "proof"
    log.mkdir()
    files = [folder / n for n in DOCS]
    documents, _ = plan._exchange_inputs(files, CONFIG)
    item, = documents[0]["inputs"]
    limits = plan._corpus_body_limits(item)
    require(item["logicCertificates"] == [], "先行確認の corpus に比較用証明書が混入した")
    basis = basis_for(files, item)
    rounds, seen, answered, issued = [], set(), {}, []
    for completed in range(MAX_ROUNDS + 1):
        report, pending, certs = (log / n for n in (f"report-{completed}.json", f"queries-{completed}",
                                                    f"certificates-{completed}"))
        cmd = [lean, *files, item["group"], item["name"], report]
        if completed:
            answers = log / f"answer-index-{completed}.json"
            write(answers, dict(version=1, runs=[dict(basis=basis, rounds=rounds)]))
            cmd += ["--read-answers", answers]
        cmd += ["--write-queries", pending]
        if completed:
            cmd += ["--write-certificates", certs]
        rc, stop = execute([*cmd, *FLAGS], log / f"surface-{completed}", log / f"surface-{completed}.stdout")
        require(stop == "exited" and rc in (0, 1), f"{report}: 準備拒否または打切り ({rc}, {stop})")
        raw = read(report)
        exchange = raw["proofExchange"]
        require((raw["group"], raw["input"], raw["definition"]) == (item["group"], item["name"], None)
                and raw["effectiveDefaultProofSteps"] == DEFAULT_STEPS
                and all(raw[name] is True for name in ("constructorsOk", "recordsOk", "implNamesOk"))
                and exchange["basis"] == basis and exchange["round"] == max(1, completed),
                f"{report}: 比較の対象・上限・ラウンドが異なる")
        requests = index_rounds(pending, basis)
        leaves = []
        if completed:
            snapshot, = index_rounds(certs, basis)
            require(snapshot["round"] == completed, "証明書索引の回が異なる")
            certificate = certs / plan._artifact(certs, snapshot["certificates"])
            entries = read(certificate)["logicCertificates"]
            require(isinstance(entries, list), "証明書の表の形が異なる")
            leaves = reported_answers(exchange, answered, body_path)
            write(log / "leaf-observations.json", leaves)
            require(exchange["rejectedCertificates"] == [] and exchange["comparisonLimitExceeded"] == []
                    and plan._strict_result_status(raw["result"]) != "unknown",
                    f"{report}: 証明書拒否または打切り: {exchange['reason']}")
            require(exchange["nextRound"] == (requests[0]["round"] if requests else None),
                    "照会索引と次回の番号が異なる")
        if not requests:
            acceptance(raw, exchange, leaves, rc, completed, body_path, related)
            return dict(rounds=completed, result=raw["result"], stage=exchange["stage"],
                        reason=exchange["reason"], leaves=leaves)

        request, = requests
        round_ = completed + 1
        require(rc == 0 and exchange["stage"] == "collected" and exchange["reason"] is None
                and request["round"] == round_ and completed < MAX_ROUNDS,
                f"{report}: 交換が継続できないか応答回数の上限に達した")
        query = pending / plan._artifact(pending, request["queries"])
        qdoc = plan._exchange_version(query, "proofQueries", CONFIG)
        require(qdoc["basis"] == basis and qdoc["round"] == round_, "照会の根拠または回が異なる")
        qs = plan._unique(qdoc["queryRows"], plan._query_identity, "照会")
        states = {(key, plan._query_context(q)) for key, q in qs.items()}
        require(states - seen, "照会が空か、進展がない")
        seen.update(states)
        plan._check_query_limits(qs.values(), MULTIPLIER, limits, DEFAULT_STEPS)
        for q in qs.values():
            if q["path"][:3] == body_path:
                require((q["productionLimit"], q["comparisonLimit"]) == (steps, steps * MULTIPLIER),
                        "probe の上限が独立に指定した値と異なる")
        response = log / f"answers-{round_}.json"
        require(execute([solver, *files, query, response], log / f"answer-{round_}",
                        log / f"answer-{round_}.stdout") == (0, "exited"), f"{response}: 応答器の失敗")
        plan._validate_response(response, CONFIG, query, basis, round_, verify_stops=True)
        for row in read(response)["responses"]:
            ident = plan._query_identity(row)
            q = qs[ident]
            observations = [o for o in exchange["observations"] if o.get("query") == q]
            require(observations, "発行した照会に対応する観測がない")
            required = any(obs["obligation"] == "required" for obs in observations)
            answered[(round_, ident)] = (q, row, required)
            issued.append(dict(round=round_, query=q, required=required, status=row["status"],
                               reason=row["reason"], usedOperations=row["usedOperations"]))
        write(log / "issued-responses.json", issued)
        require(all(r["status"] != "stopped" for r in issued), f"{response}: 応答器が停止")
        rounds.append(dict(round=round_, queries=plan._reference(log, query), responses=plan._reference(log, response)))
    raise ValueError("証明の往復が終端に達しない")
