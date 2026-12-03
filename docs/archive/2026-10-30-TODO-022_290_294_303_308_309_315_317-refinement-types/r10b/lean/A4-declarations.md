# 段A4の追加した定義・言明

旧は全て「なし」であり、新は以下の言明である。定義元はSurface/ValueBindingAcceptanceExamples.lean、名前空間はBenitoite.Release.Refinement.Surface.ValueBindingAcceptanceExamplesである。推論・宣言的判断・検査器の本体は変更していない。

```lean
private def int : Ty
```

```lean
private def one : Expr
```

```lean
private def two : Expr
```

```lean
private def three : Expr
```

```lean
private def builtins : Builtins
```

```lean
private def decl : FunDecl
```

```lean
private def call (x : Expr) : Expr
```

```lean
private def numeric : ExchangeCertificate
```

```lean
private def input : Check.Input
```

```lean
private def closed (e : Expr) : Bool
```

```lean
private def opened (e : Expr) : Bool
```

```lean
theorem dependent_named :
    closed (call one) = true ∧ opened (call one) = true ∧
    (match Check.checkExpr input [] [] [] none .other [] (call three) with
     | .error error => error.kind = .rejected | .ok _ => False) ∧
    opened (call three) = false ∧
    closed (call (.literal (.boolean true))) = false
```

```lean
private def materials (x : Expr) : CheckTables.Materials
```

```lean
private def accept : CheckAccept.AcceptInput
```

```lean
private def programAccepted (x : Expr) : Bool
```

```lean
theorem dependent_program : programAccepted one = true ∧ programAccepted three = false
```
