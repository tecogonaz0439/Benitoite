"""実測のバイナリを使わず、打ち切り後の葉の集計を確かめる。"""

import unittest

from collect import MEASURES, proof_metrics, summarize


class ProofMetricsTest(unittest.TestCase):
    def test_counts_obligations_with_a_proved_leaf_after_exhaustion(self):
        cap = {"value": 10, "source": "default"}
        pos = {"file": "fixture.bnt", "start": {"offset": 0}, "end": {"offset": 1}}
        rows = [
            [("stepsExceeded", 10), ("proved", 1), ("unproved", 2)],
            [("proved", 1), ("stepsExceeded", 10)],
            [("stepsExceeded", 10), ("proved", 1), ("proved", 1)],
            [("proved", 10), ("proved", 1)],
        ]
        details = [
            dict(location=pos, alias=None, totalUsed=sum(used for _, used in row),
                 attempts=[dict(limit=cap, used=used, outcome=outcome,
                                certificateNodes=int(outcome == "proved"))
                           for outcome, used in row])
            for row in rows
        ]
        proof, used, max_query = proof_metrics({
            "counting": "proof-steps-v1", "limit": cap, "packages": [], "functions": [],
            "work": {"conditionDetails": details, "queries": 10,
                     "totalUsed": 47, "maxPerCondition": 13},
            "totalUsed": 0,
            "measures": {name: {"total": 0, "maxPerQuery": 0} for name in MEASURES},
        }, "default")
        self.assertEqual(proof["obligationIdsWithProvedLeafAfterExhaustion"], [0, 2])

        def run(verdict, metrics):
            return dict(verdict=verdict, proof=metrics, e0475=[], _used=used, _maxQuery=max_query,
                        process={"peakRss": None, "wallSeconds": 0})

        groups = summarize({
            ("default", "rejected"): run("rejected", proof),
            ("default", "accepted"): run("accepted", {
                **proof, "obligationIdsWithProvedLeafAfterExhaustion": [2],
            }),
        }, {name: {"layer": "boundary"} for name in ("rejected", "accepted")}, ["default"])
        self.assertEqual(groups[0]["obligationsWithProvedLeafAfterExhaustion"], 3)
        self.assertEqual(groups[0]["acceptedRunObligationsWithProvedLeafAfterExhaustion"], 1)


if __name__ == "__main__":
    unittest.main()
