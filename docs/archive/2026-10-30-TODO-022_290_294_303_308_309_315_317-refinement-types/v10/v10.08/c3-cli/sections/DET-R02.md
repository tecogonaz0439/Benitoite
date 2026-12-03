# DET-R02 のC3観測

固定本文SHA-256: `3097a40de3bee3a4e29b0f642f35f13b0335c0cc2051c758f7f55f54de47d704`。節の読解: `reviewed`。

親成分を含むpatternをinvalid-patternとする。

| O / DET・ケース | C・入力指紋（実入力） | cwd・環境・引数 | stdout / stderr・終了 | 診断と位置 | 型・効果・上限 | 照合結果・差と処置 |
|---|---|---|---|---|---|---|
| `DET-R02/O093/parent-pattern` | C3 / main.bnt: `adb82453e0801246adb506222c86d59ef351e13a08210df7b62693172de4f431` | {"cwd": "&lt;root:O093/parent-pattern&gt;", "environment": {"HOME": "&lt;root:O093/parent-pattern&gt;/home", "LC_ALL": "C", "TZ": "UTC"}, "argv": &#91;"run", "--preflight=json", "main.bnt"&#93;} | 終了 `0` / captured<br>stdout `d2f668f2bfae3fcf0f03c062b1810ae03fb8d3db8c3ac39f345e80e3f41fc797` [圧縮view](../blobs/d2f668f2bfae3fcf0f03c062b1810ae03fb8d3db8c3ac39f345e80e3f41fc797.bin.gz)<br>stderr `c5985896c81b85af7269aa24264739f6f3cfd2f7cd787aa1c15d2f81411e2fb0` [圧縮view](../blobs/b7b6c7572143f85d0455c7c4f3300076cf44091bbdccbb1901f377eabb5e8202.bin.gz) | [原位置・生出力・JSON pointer](../observations.normalized.jsonl.gz) / 引用先 `O093/parent-pattern` | type: checked — 引数・束縛・結果と消費側の型注釈を読み、当該ソースの受理を確認。推論型の表示は求めない。入口宣言: function main() -&gt; Result&#91;Unit, String&#93; uses Process.Environment, Console.Write<br>effect: checked — ソースの入口宣言と、要求した報告のexpanded/declaredEffectsを照合。報告なしから内部の契約を推定しない。指定: &#91;'Console.Write', 'Process.Environment'&#93;<br>limits: checked — 報告のlimits/proofSteps.limitを固定値と出どころに従い照合。検査前nullと確定後の既定100000、関数上書きを分け、未指定の回数を期待へ足さない。観測: {'source': 'default', 'value': 100000} | `accepted` / 明示参照 DET-R02/O093/parent-pattern → O093/parent-pattern を原観測 O093/parent-pattern へ結び付けた。終了0、エラーなし。 argv生バイト、cwdに対する診断パス、UTF-8の主/補助位置、型注釈・宣言効果・上限の観測範囲を分けた。 節本文の判断: 親成分を含むpatternをinvalid-patternとする。 |

各行の五分類すべて、引用経路、実入力、失敗・pending assertionは [821行の完全記録](../rows821.jsonl.gz) に置く。候補一覧と出力の読解も同記録に含む。
