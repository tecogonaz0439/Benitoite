# 長さの不等式の交換試験

`list-length-premise.json` は、`tests/desugar_export/entry-acceptance/contravariant-paren-head-counterpart.bnt` を `benitoite formal-check` に通したときの、最初の照会と、Lean の再検査が採用した応答から、試験に必要な欄を写したものである。照会は、前の版の固定値（0245 の照会）と同じである。応答の証明書は、証明器の探索が加えた `listValueLength` の葉を含む。経緯と取り直しの手順は篩付きの型の改造の `v10/v10.07/listlen-fix.md` にある。

| 元のファイル（formal-check の作業場所） | 元の SHA-256 | 写した欄 |
|---|---|---|
| `queries-0/queries.json` | `9bf489917aa27aaec1a111b6a3598c554b6cbc57ef5626805c8ca00d24530e85` | `queryRows[0]` |
| `answers-1.json` | `ef7c69ccfed48d557121589127f017d7d61768a77a57b39828986062cacbf41d` | `responses[0]` の `certificate`・`candidate`・`index`・`path` |
