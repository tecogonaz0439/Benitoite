# DET-L24 のC3観測

固定本文SHA-256: `8bc116cee6eb266c51addb2f305caaf75845c8d45be6db07a21bd3dbd9ae0da7`。節の読解: `reviewed`。

不可能な腕でもmissingをE0301一件で拒否し、E0601/E0602を加えない。

| O / DET・ケース | C・入力指紋（実入力） | cwd・環境・引数 | stdout / stderr・終了 | 診断と位置 | 型・効果・上限 | 照合結果・差と処置 |
|---|---|---|---|---|---|---|
| `DET-L24/unreachable-name` | C3 / main.bnt: `d61a6db0b5e242535c32ea88b194eba71240dbbf3be5afc2fe0c44b039e70b28` | {"cwd": "&lt;root:DET-L24/unreachable-name&gt;", "environment": {"HOME": "&lt;root:DET-L24/unreachable-name&gt;/home", "LC_ALL": "C", "TZ": "UTC"}, "argv": &#91;"check", "--report=json", "main.bnt"&#93;} | 終了 `2` / captured<br>stdout `3534b1b22110e91ffea3b791841f361476be99045f55d2cfb738eb170b7ed5ca` [圧縮view](../blobs/3534b1b22110e91ffea3b791841f361476be99045f55d2cfb738eb170b7ed5ca.bin.gz)<br>stderr `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` [圧縮view](../blobs/e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855.bin.gz) | [原位置・生出力・JSON pointer](../observations.normalized.jsonl.gz) | type: not-required — 失敗で主関数・テストが確定しなければその型と効果は対象外である。<br>effect: not-required — 失敗で主関数・テストが確定しなければその型と効果は対象外である。<br>limits: checked — 報告のlimits/proofSteps.limitを固定値と出どころに従い照合。検査前nullと確定後の既定100000、関数上書きを分け、未指定の回数を期待へ足さない。観測: None | `accepted` / 固定票と実入力・原stdout/stderrを直接照合した。終了2、診断E0301。 argv生バイト、cwdに対する診断パス、UTF-8の主/補助位置、型注釈・宣言効果・上限の観測範囲を分けた。 節本文の判断: 不可能な腕でもmissingをE0301一件で拒否し、E0601/E0602を加えない。 |

各行の五分類すべて、引用経路、実入力、失敗・pending assertionは [821行の完全記録](../rows821.jsonl.gz) に置く。候補一覧と出力の読解も同記録に含む。
