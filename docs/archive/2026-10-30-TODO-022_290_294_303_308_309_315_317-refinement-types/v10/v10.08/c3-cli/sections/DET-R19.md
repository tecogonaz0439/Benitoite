# DET-R19 のC3観測

固定本文SHA-256: `92ea9b5b1daab05f0b310d772b4f18ff55b702409f7d6d7dff0d455f950a2095`。節の読解: `reviewed`。

空secretsと別の登録値を混ぜた使用法エラーを確認。

| O / DET・ケース | C・入力指紋（実入力） | cwd・環境・引数 | stdout / stderr・終了 | 診断と位置 | 型・効果・上限 | 照合結果・差と処置 |
|---|---|---|---|---|---|---|
| `DET-R19/O092/mixed` | C3 / main.bnt: `3f6499562d279c75c4388ae9744403661370addc1be5f0dd67f0188404f906d8`<br>data/a: `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` | {"cwd": "&lt;root:O092/mixed&gt;", "environment": {"HOME": "&lt;root:O092/mixed&gt;/home", "LC_ALL": "C", "TZ": "UTC"}, "argv": &#91;"run", "--preflight=json", "--secrets=", "--secrets=&lt;root&gt;/data/**", "main.bnt"&#93;} | 終了 `2` / captured<br>stdout `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` [圧縮view](../blobs/e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855.bin.gz)<br>stderr `b8c241d61f7e2f0c24b2ab0c751d7d91bf83b362cfdaae174c96216cd39e811e` [圧縮view](../blobs/b8c241d61f7e2f0c24b2ab0c751d7d91bf83b362cfdaae174c96216cd39e811e.bin.gz) | [原位置・生出力・JSON pointer](../observations.normalized.jsonl.gz) / 引用先 `O092/mixed` | type: not-required — 失敗で主関数・テストが確定しなければその型と効果は対象外である。<br>effect: not-required — 失敗で主関数・テストが確定しなければその型と効果は対象外である。<br>limits: not-required — &#91;O092&#93;(#o092) の `mixed`。実行を重ねない。 | `accepted` / 明示参照 DET-R19/O092/mixed → O092/mixed を原観測 O092/mixed へ結び付けた。終了2、エラーなし。 argv生バイト、cwdに対する診断パス、UTF-8の主/補助位置、型注釈・宣言効果・上限の観測範囲を分けた。 節本文の判断: 空secretsと別の登録値を混ぜた使用法エラーを確認。 |

各行の五分類すべて、引用経路、実入力、失敗・pending assertionは [821行の完全記録](../rows821.jsonl.gz) に置く。候補一覧と出力の読解も同記録に含む。
