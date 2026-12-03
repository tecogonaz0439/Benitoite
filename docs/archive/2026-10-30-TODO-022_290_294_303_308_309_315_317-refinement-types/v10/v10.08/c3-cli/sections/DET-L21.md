# DET-L21 のC3観測

固定本文SHA-256: `ca1e3fa3bbbf65696c42e03b7e05075d244ad0f1d634dea970f4ffd3497cc1a3`。節の読解: `reviewed`。

Range両端とInvalidBounds/OutOfRangeの五行をstdout全バイトで照合。

| O / DET・ケース | C・入力指紋（実入力） | cwd・環境・引数 | stdout / stderr・終了 | 診断と位置 | 型・効果・上限 | 照合結果・差と処置 |
|---|---|---|---|---|---|---|
| `DET-L21/range_integer_boundaries_and_error_show_are_preserved` | C3 / main.bnt: `e8292203d23602c2fb3bff7bcdd0819ba715f9e6d84733494ff4eae41a2ac6de` | {"cwd": "&lt;root:DET-L21/range_integer_boundaries_and_error_show_are_preserved&gt;", "environment": {"HOME": "&lt;root:DET-L21/range_integer_boundaries_and_error_show_are_preserved&gt;/home", "LC_ALL": "C", "TZ": "UTC"}, "argv": &#91;"run", "--preflight=json", "main.bnt"&#93;} | 終了 `0` / captured<br>stdout `2b9cb4622c8f451487e321d89b09abd3d395d01da742b0db1e03f61ab567247e` [圧縮view](../blobs/2b9cb4622c8f451487e321d89b09abd3d395d01da742b0db1e03f61ab567247e.bin.gz)<br>stderr `d6bbffec9d55f03baf513ca6a6fb93b119f5f9bf5eac2f68d473d9419be5afb2` [圧縮view](../blobs/7267cb6a3c5b724068b0b2cb7f98503ee167a7717eda0c4f1ce5be510532f368.bin.gz) | [原位置・生出力・JSON pointer](../observations.normalized.jsonl.gz) | type: checked — 引数・束縛・結果と消費側の型注釈を読み、当該ソースの受理を確認。推論型の表示は求めない。入口宣言: function main() -&gt; Result&#91;Unit, String&#93; uses Console.Write<br>effect: checked — ソースの入口宣言と、要求した報告のexpanded/declaredEffectsを照合。報告なしから内部の契約を推定しない。指定: &#91;'Console.Write'&#93;<br>limits: checked — 報告のlimits/proofSteps.limitを固定値と出どころに従い照合。検査前nullと確定後の既定100000、関数上書きを分け、未指定の回数を期待へ足さない。観測: {'source': 'default', 'value': 100000} | `accepted` / 固定票と実入力・原stdout/stderrを直接照合した。終了0、エラーなし。 argv生バイト、cwdに対する診断パス、UTF-8の主/補助位置、型注釈・宣言効果・上限の観測範囲を分けた。 節本文の判断: Range両端とInvalidBounds/OutOfRangeの五行をstdout全バイトで照合。 |

各行の五分類すべて、引用経路、実入力、失敗・pending assertionは [821行の完全記録](../rows821.jsonl.gz) に置く。候補一覧と出力の読解も同記録に含む。
