//! 測定と回帰テストで同じ上限の入力を使う（設計書 02-03「Nesting depth」）。lib の単体テスト
//! （`pipeline` の `mod tests`）も `#[path]` でこのファイルを読む。

/// 測る形の名前と、構文解析器が数える深さ `k * n + c` の `k` と `c`。
pub const SHAPES: &[(&str, usize, usize)] = &[
    // 最深部は k * n + c。関数(1)、ブロック(2)、式文(3)を基準にする。
    // 束縛の値と最後の式は n + 3。文の並びを深さとして数える。
    ("statements", 1, 3),
    // 要素と引数の並び、bind と二項演算の子で n + 5。
    ("list", 1, 5),
    ("arguments", 1, 5),
    // フィールドの値に加え、二項演算の子で n + 6。
    ("fields", 1, 6),
    // then のブロックと文で二段増える。bind の値から 2n + 4。
    ("if", 2, 4),
    // 各 else if は一段、最後の else のブロックと文まで n + 6。
    ("else-if", 1, 6),
    // 比較と整数の照合で区間解析の環境の絞り込みも通す。
    ("if-comparison", 2, 4),
    ("else-if-comparison", 1, 6),
    // 分岐・ブロック・文で三段、最後の false の本体まで 3n + 5。
    ("match-body", 3, 5),
    // 対象で一段、最後の false の本体まで n + 7。
    ("match-subject", 1, 7),
    ("match-integer-body", 3, 5),
    ("match-integer-subject", 1, 7),
    // 呼び出しの引数ごとに一段増える。
    ("call", 1, 4),
    // Mk(x, _) は三節、最後の _ と match の式文で 3n + 5。
    ("guards", 3, 5),
    // 構成子 n 節と葉の _ 一節を match の式文に加える。
    ("constructor-pattern", 1, 4),
    // リスト n 節・葉の _・次の分岐の _ を match の式文に加える。
    ("list-pattern", 1, 5),
    // 括弧と右辺で二段、左の連鎖とパイプは演算子ごとに一段。
    ("binary-right", 2, 4),
    ("binary-left", 1, 4),
    ("pipe", 1, 4),
    // フィールドの値では二段、更新元では一段ずつ増える。更新元の葉は R(f: 0)。
    ("record", 2, 4),
    ("record-base", 1, 6),
    // ラムダのブロック・bind・その値で三段ずつ増える。
    ("lambda", 3, 4),
    // ブロックと文で二段、最後の openReader の try・パイプ・呼び出しを含めて 2n + 8。
    ("with", 2, 8),
    // lazy と handle のブロックと文は二段。handle の最後の節には resume(()) がある。
    ("lazy", 2, 4),
    ("handle", 2, 6),
    // try と Result.Ok の引数で二段、葉の Result.Ok(()) を含めて 2n + 6。
    ("try", 2, 6),
    // 単項・括弧・リストの子は一段、関数の bind の値から n + 4。
    ("unary", 1, 4),
    ("parentheses", 1, 4),
    ("nested-list", 1, 4),
    // 引数の型は深さ 3。List の引数と関数の戻り値は一段ずつ増える。
    ("list-type", 1, 3),
    ("function-type", 1, 3),
    // 関数の戻り値を n 段辿った先の篩から、外側の引数を参照する。
    ("refined-call-result", 1, 5),
    ("refined-partial", 1, 5),
    // ラムダの引数の型は外側の引数より三段深い。
    ("refined-lambda", 1, 8),
    ("refined-join", 1, 5),
    // 篩の型式は基を括弧で包むたびに一段、篩の段と述語で一段増える。型の入れ子は
    // 一巡ごとに二段（内側の型と篩の型）増えるので 2n + 2。以前の式 n + 3 は
    // 検査の段の数え方と合わず、max で E0208 になった。
    ("refined-type", 2, 2),
    // 述語の `and` の連なりは一段ずつ深さを数えるが、解析はループで下りる。
    // 外側の括弧の三段と、篩の述語の一段を足して n + 7。
    ("refinement-predicate", 1, 7),
    // 要素型の篩の比較まで通す。Listの各段と内側の篩・述語で n + 5。
    ("refinement-decomposition", 1, 5),
    // 名前付きの列は一段ずつ増える。値は局所で二項演算の子を含まないので n + 3。
    ("named-refinement-arguments", 1, 3),
    // dataの相互参照の長さそのもの。構文の深さは一定で、変性の伝播を測る。
    ("mutual-data-variance", 1, 0),
    // 証明の判定の形。深さは述語の節の数（証明書の形は前提の数）そのもので、
    // 構文解析の入れ子は使わない。`source` はこれらの形を作らない。
    ("proof-conjunction", 1, 0),
    ("proof-disjunction", 1, 0),
    ("proof-negation", 1, 0),
    ("proof-certificate", 1, 0),
];

/// 形 `shape` を入れ子の上限 `max_depth` の内側に収める繰り返しの数 `n` を返す。
pub fn limit(shape: &str, max_depth: u32) -> Result<usize, String> {
    let (_, k, c) = SHAPES
        .iter()
        .find(|(name, _, _)| *name == shape)
        .ok_or_else(|| format!("unknown shape: {shape}"))?;
    let max = usize::try_from(max_depth).map_err(|e| e.to_string())?;
    Ok(max
        .saturating_sub(*c)
        .checked_div(*k)
        .ok_or("zero depth factor")?)
}

fn nest(prefix: &str, leaf: &str, suffix: &str, n: usize) -> String {
    format!("{}{leaf}{}", prefix.repeat(n), suffix.repeat(n))
}

/// 形 `shape` を `n` 回繰り返したソースを作る。
pub fn source(shape: &str, n: usize) -> Result<String, String> {
    let mut declarations = String::new();
    let expr = match shape {
        "statements" => {
            return Ok(format!(
                "function main() -> Unit\n{}()\nend function\n",
                "bind _ <- 1\n".repeat(n)
            ));
        }
        "list" => format!("[{}]", vec!["1 + 1"; n].join(",")),
        "arguments" => {
            let params = (0..n)
                .map(|i| format!("x{i}: Integer"))
                .collect::<Vec<_>>()
                .join(",");
            declarations = format!("function f({params}) -> Unit\n ()\nend function\n");
            let args = (0..n)
                .map(|i| format!("x{i}: 1 + 1"))
                .collect::<Vec<_>>()
                .join(",");
            format!("f({args})")
        }
        "refined-call-result" | "refined-partial" | "refined-lambda" | "refined-join" => {
            let ty = nest(
                "function() -> ",
                "refinement(r: Integer) where r = x",
                "",
                n,
            );
            if shape == "refined-join" {
                // 両腕の末端に同じ篩を置き、合流後の型にもその層を要求する。
                return Ok(format!(
                    "function choose(x: Integer, flag: Boolean, a: {ty}, b: {ty}) -> {ty}\n bind selected <- if flag then a else b end if\n return selected\nend function\n"
                ));
            }
            let body = match shape {
                "refined-lambda" => {
                    format!(" bind k <- lambda(y: {ty})\n return y\n end lambda\n return k(cb)")
                }
                _ => {
                    declarations = format!(
                        "function keep(x: Integer, cb: {ty}) -> {ty}\n return cb\nend function\n"
                    );
                    if shape == "refined-partial" {
                        // cb が参照する x も穴にして、依存する署名を部分適用後に残す。
                        " bind k <- keep(x: _, cb: _)\n return k(x: x, cb: cb)".into()
                    } else {
                        " return keep(x: x, cb: cb)".into()
                    }
                }
            };
            return Ok(format!(
                "{declarations}function useIt(x: Integer, cb: {ty}) -> {ty}\n{body}\nend function\n"
            ));
        }
        "refinement-decomposition" => {
            let from = nest("List[", "refinement(v: Integer) where 0 < v", "]", n);
            let to = nest("List[", "refinement(v: Integer) where 0 <= v", "]", n);
            return Ok(format!(
                "function f(x: {from}) -> {to}\n return x\nend function\n"
            ));
        }
        "named-refinement-arguments" => {
            let params = (0..n)
                .map(|i| format!("x{i}: refinement(v: Integer) where 0 < v"))
                .collect::<Vec<_>>()
                .join(",");
            let args = (0..n)
                .map(|i| format!("x{i}: x"))
                .collect::<Vec<_>>()
                .join(",");
            return Ok(format!(
                "function need({params}) -> Unit\n ()\nend function\nfunction f(x: refinement(v: Integer) where 0 < v) -> Unit\n need({args})\nend function\n"
            ));
        }
        "mutual-data-variance" => {
            let count = n.max(1);
            for i in 0..count {
                let next = i
                    .saturating_add(1)
                    .checked_rem(count)
                    .ok_or("zero data count")?;
                // 葉は先頭だけに置き、共変の情報を相互参照の全周へ伝える。
                let leaf = if i == 0 { " Leaf(T)\n" } else { "" };
                declarations.push_str(&format!(
                    "data D{i}[T]\n Next(D{next}[T])\n{leaf}end data\n"
                ));
            }
            return Ok(format!(
                "{declarations}function f(x: D0[refinement(v: Integer) where 0 < v]) -> D0[refinement(v: Integer) where 0 <= v]\n return x\nend function\n"
            ));
        }
        "fields" => {
            let fields = (0..n)
                .map(|i| format!(" f{i}: Integer\n"))
                .collect::<String>();
            declarations = format!("record R\n{fields}end record\n");
            format!(
                "R({})",
                (0..n)
                    .map(|i| format!("f{i}: 1 + 1"))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        }
        "if" => nest("if true then ", "()", " else () end if", n),
        "else-if" => format!(
            "if true then (){} else () end if",
            " else if false then ()".repeat(n)
        ),
        "match-body" => nest(
            "match true with\ncase true -> ",
            "()",
            "\ncase false -> ()\nend match",
            n,
        ),
        "match-subject" => nest(
            "match ",
            "true",
            " with\ncase true -> true\ncase false -> false\nend match",
            n,
        ),
        "if-comparison" => nest("if x = 0 then ", "()", " else () end if", n),
        "else-if-comparison" => format!(
            "if x = 0 then (){} else () end if",
            " else if x = 1 then ()".repeat(n)
        ),
        "match-integer-body" => nest(
            "match x with\ncase 0 -> ",
            "()",
            "\ncase _ -> ()\nend match",
            n,
        ),
        "match-integer-subject" => nest(
            "match ",
            "x",
            " with\ncase 0 -> 0\ncase _ -> 1\nend match",
            n,
        ),
        "call" => {
            declarations = "function id(x: Integer) -> Integer\n return x\nend function\n".into();
            nest("id(", "x", ")", n)
        }
        "guards" => {
            declarations = "data L\n Mk(Integer, Integer)\nend data\n".into();
            format!(
                "match L.Mk(0, 0) with\n{}case _ -> ()\nend match",
                "case L.Mk(x, _) if x > 0 -> ()\n".repeat(n)
            )
        }
        "constructor-pattern" => {
            let pat = nest("L.Mk(", "_", ")", n);
            return Ok(format!(
                "data L\n Mk(L)\nend data\nfunction f(x: L) -> Unit\nmatch x with\ncase {pat} -> ()\nend match\nend function\n"
            ));
        }
        "list-pattern" => {
            let ty = nest("List[", "Integer", "]", n);
            let pat = nest("[", "_", "]", n);
            return Ok(format!(
                "function f(x: {ty}) -> Unit\nmatch x with\ncase {pat} -> ()\ncase _ -> ()\nend match\nend function\n"
            ));
        }
        "binary-right" => nest("(1 + ", "1", ")", n),
        "binary-left" => format!("{}1", "1 + ".repeat(n)),
        "pipe" => {
            declarations = "function f(x: Integer) -> Integer\n return x\nend function\n".into();
            format!("1{}", " |> f".repeat(n))
        }
        "record" => {
            declarations = "record R[A]\n f: A\nend record\n".into();
            nest("R(f: ", "0", ")", n)
        }
        "record-base" => {
            declarations = "record R\n f: Integer\nend record\n".into();
            nest("R(..", "R(f: 0)", ", f: 0)", n)
        }
        "lambda" => nest("lambda()\n bind _ <- ", "()", "\nend lambda", n),
        "with" => {
            declarations = "import Benitoite.Unofficial.IO.File\nfunction ioMessage(error: IOError) -> String\n return IOError.message(error)\nend function\n".into();
            format!("{}(){}", (0..n).map(|i| format!("with r{i} = try File.openReader(\"input\") |> Result.mapError(r: _, f: ioMessage) do ")).collect::<String>(), " end with".repeat(n))
        }
        "lazy" => nest("lazy ", "()", " end lazy", n),
        "handle" => {
            declarations = "effect E\n function op() -> Unit\nend effect\n".into();
            nest(
                "handle ",
                "()",
                " with\ncase op() -> resume(())\nend handle",
                n,
            )
        }
        "try" => nest("try Result.Ok(", "Result.Ok(())", ")", n),
        "unary" => nest("not ", "true", "", n),
        "parentheses" => nest("(", "()", ")", n),
        "nested-list" => nest("[", "0", "]", n),
        "list-type" | "function-type" | "refined-type" | "refinement-predicate" => {
            let ty = match shape {
                "list-type" => nest("List[", "Integer", "]", n),
                "function-type" => nest("function() -> ", "Integer", "", n),
                "refined-type" => {
                    // 篩の基に篩を重ねる。一巡ごとに型の子が一段深くなる。
                    nest("refinement(x: ", "Integer", ") where true", n)
                }
                "refinement-predicate" => {
                    // 外側の括弧を三段置き、その中の `and` の連なりを長くする。
                    // `and` をループで下りていれば、深さが増えても解析の再帰は増えない。
                    let conjunction = format!("{}true", "true and ".repeat(n));
                    format!("refinement(x: Integer) where ((({conjunction})))")
                }
                _ => return Err(format!("unknown shape: {shape}")),
            };
            // 新しい形の束縛名は引数名と重ねない（R1 の拒否に測定を巻き込まない）。
            let parameter = if matches!(shape, "refined-type" | "refinement-predicate") {
                "v"
            } else {
                "x"
            };
            return Ok(format!(
                "function f({parameter}: {ty}) -> Unit\n ()\nend function\n"
            ));
        }
        _ => return Err(format!("unknown shape: {shape}")),
    };
    if shape == "with" {
        Ok(format!(
            "{declarations}function f() -> Result[Unit, String] uses File.Read, State\n bind _ <- {expr}\n return Result.Ok(())\nend function\n"
        ))
    } else if shape == "try" {
        Ok(format!(
            "{declarations}function f() -> Result[Unit, String]\n bind _ <- {expr}\n return Result.Ok(())\nend function\n"
        ))
    } else if matches!(
        shape,
        "if-comparison"
            | "else-if-comparison"
            | "match-integer-body"
            | "match-integer-subject"
            | "call"
    ) {
        Ok(format!(
            "{declarations}function f(x: Integer) -> Unit\n bind _ <- {expr}\nend function\n"
        ))
    } else {
        Ok(format!(
            "{declarations}function main() -> Unit\n bind _ <- {expr}\nend function\n"
        ))
    }
}
