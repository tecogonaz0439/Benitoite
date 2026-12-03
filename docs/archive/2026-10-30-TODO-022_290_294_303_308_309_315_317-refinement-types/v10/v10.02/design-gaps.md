# V10.04 で設計書に追記する候補 CLI の規則

設計者の決定 `b28b26ad45482ab55baff3a9e6b329d59ff8dc8b` に基づき、現行の処理系を読んで固定した期待を示す。各項目の主位置は .08 で観測する。V10.02 では設計書を変えない。

| 固定票 | 利用者に見える規則 | 追記先 |
|---|---|---|
| [O124](../cli-expectations.md#o124) の符号付き整数の域外 | 負号を直接付けたリテラルが値域外なら、主位置は負号から接尾辞の末尾までとする。括弧を介した単項マイナスでは、域外の正のリテラルだけを指す。接尾辞 `s64` の範囲外は接尾辞なしの `Integer` と同じ E0408 で、`s8`・`s16`・`s32` は E0447 である。 | 02-05「Constraint generation」と 02-10「Diagnostic codes」 |
| [O167](../cli-expectations.md#o167) の 03・05 | 篩の比較で観測できない値が被演算子に現れると、E0469 はその被演算子を指す。構成子の判定関数に対応する data 型の値が渡っていない場合は、E0469 は判定の呼び出し全体を指す。 | 02-05「Diagnostic codes for refinement checking」 |
| [DET-L13](../cli-expectations.md#det-l13) | 引数として渡す関数の引数個数が要求される関数型と異なる場合、E0402 の主位置は関数値を渡した式である。 | 02-10「Diagnostic codes」 |
| [DET-L23](../cli-expectations.md#det-l23) | `try` の対象の型を決められない場合、E0407 の主位置は `try` 式全体である。対象が Result と分かっていても `or die` が必要とする誤り型の `Show` の辞書を型未確定で選べない場合は、同じ符号で処置 `or die` を指す。 | 02-05 の `try` の検査と 02-10「Diagnostic codes」 |
| [DET-R12](../cli-expectations.md#det-r12) | 外部関数の返り値型を外部境界に対応付けられない場合、E1010 の主位置は返り値の型注釈全体である。型に範囲引数があればその角括弧も含める。 | 03-10「Type correspondence」と 02-10「Diagnostic codes」 |
| [DET-R14](../cli-expectations.md#det-r14) | 下記の構文解析と範囲引数の検査の区別を記す。 | 02-03「Type parsing」、02-04「Resolving scope arguments」、02-10「Internal representation of diagnostics」 |

## DET-R14

02-03 の範囲引数の要素の一覧には、対応する角括弧の組がない。現行の構文解析は `uses File.Read[[secretPath]]` の内側の `[secretPath]` を候補の一要素として保持する。値から作る一覧が閉じたパス範囲として使えるわけではない。範囲引数の検査で E0520 を報告し、主位置は内側の角括弧を含む一要素である。外側の角括弧は含めない。V10.04 では、02-03 に候補として保持する範囲を追記し、02-04 と 02-10 でその拒否と主位置を説明する。
