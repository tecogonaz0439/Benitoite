# Bytecode and code generation

## Purpose and scope

Instruction set, stack-based vs register-based design, constant table, and closure conversion.

This chapter specifies the first-release ([Roadmap](../00-overview/00-03-roadmap.md)) scope. Instruction semantics (how the VM executes them) is specified in [Virtual machine](02-08-vm.md).

## Background

Code generation takes the intermediate representation (lower IR) produced after lowering `match` in the core-calculus-shaped intermediate representation into decision trees ([Intermediate representations and desugaring](02-06-ir-and-lowering.md)). Lower IR merges definitions of all modules constituting the program into a single collection ("Modules" in [Core calculus and desugaring](../01-spec/01-12-core-calculus.md)) and includes the computations of the first-release extensions ("First-release extensions" in [Core calculus and desugaring](../01-spec/01-12-core-calculus.md)). The emitted compiled program is immutable after generation.

## Specification

[Decision] Call argument names are matched during type checking and desugaring, passing values already placed in declaration order to code generation. Values whose contract correspondence was verified by type checking and desugaring are lowered to existing positional `Call` and `TailCall` instructions. When placing values into consecutive registers, the placement rule that never overwrites uncopied values is preserved. No runtime name-lookup tables are created.

### Register-based instructions

[Decision] Bytecode is register-based. Each function call has its own array of registers, and instructions encode register indices as operands. Rationale: Because the intermediate representation sequences computations step by step with `let`, `let`-bound variables and function parameters map directly to registers, requiring fewer instructions for the same computation than a stack-based design.

[Provisional] Instructions are fixed-width 64-bit words consisting of an opcode (8 bits) and three operands `A`, `B`, and `C` (16 bits each). Some instructions combine `B` and `C` into a single 32-bit operand (`Bx`, or signed `sBx`). Register indices and indices into a function prototype's constant-index list fit in 16 bits.

Below, `R[i]` denotes register `i`, `K[i]` denotes the constant table entry referenced by the `i`-th entry of the prototype's constant-index list, and `P[i]` denotes the `i`-th function prototype.

### Compiled program

[Decision] The external function table holds function references and a list of components, and `B` of `EXT` indexes into the function references. Duplicate declaration IDs are deduplicated into one entry, and identical loaded components are deduplicated into one entry. Each function reference carries the exported interface name (none if directly on the world), function name, arity, conversion table, and a path flag selecting typed vs dynamic values, without embedding Wasmtime runtime types. Conversion tables for records and sum types carry WIT field/case names and order, constructor tags, payload presence, and whether matched against `variant` or `enum`. Disassembly displays the qualified function name, component display path, export name (`name#function` when inside an interface), and arity.

[Provisional] A compiled program consists of the following:

| Component | Contents |
|---|---|
| Function prototype table | Created per origin in "Prototype names and origin kinds" below; each prototype holds its instruction sequence, constant-index list (used by `LOADK`; indices into the constant table), branch tables (used by `SWITCH`), handler-descriptor index list (used by `HANDLE`; indices into the handler descriptor table), register count, parameter count, capture table (below), whether it is a function boundary ("Function boundaries" below), source location table, method-call type-class table ("Dictionaries and method calls" below), name, and origin kind |
| Top-level function table | Mapping from top-level functions in user modules and standard library source to prototypes; functions are keyed by binding ID—unique across the whole check—rather than by name; because binding IDs carry module IDs, identically named functions in different modules remain distinct ([Name resolution and module loading](02-04-resolver.md)) |
| Constant table | Sequence of constant descriptions ("Constant table" below); held once per program, with each prototype holding a list of indices into the descriptions it uses |
| Handler descriptor table | Sequence of handler descriptors (below); held once per program, with each prototype holding a list of indices into the descriptors it uses |
| Constructor table | Type name (unqualified type declaration name), constructor name, tag, and arity; records are listed as single-constructor types |
| Type class table | Per type class: list of methods (each with its name—the final segment of the implementation method name, such as `show`—and arity including the method's own constraint dictionary parameters) and list of superclasses |
| Implementation table | Per type class implementation: implemented type class, count of implementation type-parameter constraint dictionaries, per-method prototype index, and per-superclass dictionary construction ("Dictionaries and method calls" below) |
| Operation table | Per effect operation: effect-qualified operation name (`Log.write`), effect name (`Log`, or `Console.Write` for built-in effects), arity, and corresponding built-in function if it is a built-in effect operation; built-in effect operations are listed here because handlers can handle them |
| Built-in function references | Built-in table entries for used built-in functions; the built-in table maps `@builtin` names to implementations ([Name resolution and module loading](02-04-resolver.md)) |
| `main` | Prototype index of `main` in the starting module and its return type (`Unit` or `Result[Unit, String]`) |
| Source table | Sources referenced by spans in location tables ([Source management and spans](02-02-source-and-spans.md)), covering all user modules and all loaded standard library source |

The source location table records, per instruction, the origin span of the intermediate representation node that produced it. The VM looks up both the location of an instruction causing a runtime error and the call sites along each frame of the call trace from this table ([Evaluation semantics](../01-spec/01-08-evaluation.md)). Instructions with no origin span (instructions of prototypes for built-in functions and operations used as values) record "no location" in the location table.

One branch table is created per `SWITCH` and placed in the prototype's branch table list. Each branch table holds relative jump offsets per constructor tag (distance from the instruction following `SWITCH`) and the fallback jump target for unlisted tags (the `_` branch).

One handler descriptor is created per `HANDLE`, placed in the handler descriptor table, and its index added to the prototype's handler-descriptor index list. Each handler descriptor records, per clause, the handled operation index (into the operation table) and whether the clause is a tail-resumptive clause. Code generation records verbatim the tail-resumptive flag determined syntactically per clause by the type checker ("Handler clauses" table in [Type checker](02-05-typechecker.md)) and copied onto lower IR `handle` by desugaring ("Passing lower IR to code generation" in [Intermediate representations and desugaring](02-06-ir-and-lowering.md)) ("Tasks and handlers" in [Concurrency](../01-spec/01-11-concurrency.md)).

[Provisional] Constructor tags are assigned from 0 in the order written in the type declaration ([Intermediate representations and desugaring](02-06-ir-and-lowering.md)). Tags of algebraic data types constructed or inspected by built-in functions (`Option`, `Result`, `Pair`, `Triple`, `IOErrorKind`, `NetworkErrorKind`, `RoundingMode`, `ByteOrder`, `Json.Value`, etc.) are likewise determined by declaration order in standard library source. Built-in function implementations hold these tags as constants, and language implementation tests verify agreement with standard library source declaration order ([Compiler testing strategy](../07-quality/07-03-compiler-testing.md)). For example, `Option.Some` is 0, `Option.None` is 1, `Result.Ok` is 0, and `Result.Error` is 1, matching the declaration order in [Algebraic data types and pattern matching](../01-spec/01-05-data-types.md).

#### Dedicated builder instructions

[Decision] Prototypes carry `builder_slots` dedicated roots separate from ordinary registers and place `BuilderSite { local, kind, args }` entries in `builder_sites`. Kinds are `String`, `List`, and `Bytes`, leaving `List` element types to core checking. Only `UserHandleBody` can carry `builder_inputs` of `BuilderInput { source, target, kind }`, where `source` is the parent's dedicated slot and `target` is the body's dedicated slot. Prototypes with dedicated inputs record the originating parent's index in `builder_parent`, and the verifier also checks agreement with the prototype creating the `Closure`; these are never added to ordinary `CaptureSource`. When a `handle` body has inputs, it is recorded as `UserHandleBody` even inside standard library source.

[Decision] `BuilderNew=91`, `BuilderAppend=92`, `BuilderAppendAll=93`, `BuilderCopy=94`, and `BuilderLength=95` are appended to the instruction set in `ABx` format, where `Bx` indexes `builder_sites` and `A` is the ordinary result register. `New` leaves `A` unused at 0, and `append` and `appendAll` write `Unit` to `A`. Site arguments hold only ordinary register indices excluding the receiver. Dedicated slot count and site-index encoding limits are checked before allocation. The verifier checks ranges, counts, kinds, definition/dominance, parent-child matching and target uniqueness of `handle` inputs, and prohibition of ordinary calls and value escaping from the body.

#### Internal exit reporting

[Decision] Each prototype holds an `exit_reports` table of the same length as its instruction sequence. Ordinary instructions hold `None`, while report-bearing standard-exit `IO` instructions hold `ExitReportSite { cause_reg, message_reg, span }`, where `span` is the origin span of the original `App`. The public operation takes only the single exit-status argument, leaving the instruction encoding unchanged.

[Decision] Code generation includes variables used solely by report values in free-variable, capture, and reuse analysis, loading captured report values into registers of the calling prototype. Liveness analysis includes the cause and optional description registers among `IO`'s reads; following existing rules for blocking instructions, they are never dropped as dead before `IO` or moved as last uses. Rationale: To keep report values not listed among public arguments alive until the call.

The verifier checks table length, correspondence to standard-exit `IO`, register bounds, and agreement with liveness information. `String` types and constant exit status `1` are verified by the IR checker and code generation; the bytecode verifier does not guarantee runtime value types. Disassembly prints the instruction index, report registers, and origin span.

Report-bearing instructions are wired into both direct-call and request-and-response modes of the VM, taking ownership of the report when proceeding to default exit and storing it on the `RequestId` request in request-and-response mode ("IO instructions" in [Virtual machine](02-08-vm.md)). Report-bearing instructions are generated from `die` accepted by the production parser.

#### Prototype names and origin kinds

[Provisional] Each prototype carries a name displayed in call traces ([Diagnostics engine](02-10-diagnostics.md)) and one of the following origin kinds:

| Origin kind | Name | Display in trace |
|---|---|---|
| User top-level function | Function name (`main`, `ratio`, etc.) for functions in the starting module; module-qualified name (`Report.format`, etc.) for other modules | Shown |
| User lambda | `<lambda>` and the lambda's source location | Shown |
| User implementation method | Name formed from type class name, implemented type, and method name (`Show[Person].show`, etc.) | Shown |
| User `handle` body and clause | `<handle>` or `<case operation-name>` (`<case Log.write>`, etc.) and source location | Shown |
| User `lazy` body | `<lazy>` and source location | Shown |
| Standard library public function and implementation method | Module-qualified name (`List.map`, etc.); methods use the same format as user implementation methods | Shown |
| Standard library helper function (non-`public` functions, and lambdas, `handle` bodies/clauses, and `lazy` bodies inside standard library source) | Function name | Hidden |
| Built-in function or operation used as a value | Qualified name (`Integer.floorDivide`, `Console.writeLine`, etc.) | Shown |

Each prototype also records a definition span: for lambdas, `handle` bodies and clauses, and `lazy` bodies the span written with the name in traces, and for top-level functions and implementation methods (user and standard library) the span of the definition, which traces do not show and run profiles use for the `source` and `line` of a frame ("Run profile" in [CLI](../06-tooling/06-01-cli.md#run-profile)). Prototypes for built-in functions and operations used as values have no definition span.

Built-in references `BuiltinRef` carry finalized range sequences. Code generation shares built-in references and function-value prototypes by `(built-in ID, range sequence)` pair. The verifier checks sequence count, kinds, and `widen` covering conditions. Empty sequences are restricted to signatures with zero range variables, never padding missing entries with `Top`.

### Instructions

[Provisional] First-release instructions are as follows:

| Category | Instruction | Behavior |
|---|---|---|
| Move | `MOVE A B` | `R[A] ← R[B]` |
| | `LOADK A Bx` | `R[A] ← K[Bx]`, constructing the value from description `K[Bx]` ("Constant table" below) |
| | `GETCAP A B` | `R[A] ←` the `B`-th captured value of the currently running function value |
| | `GETDICT A B` | `R[A] ←` the `B`-th field carried by the dictionary from which the running method was dispatched: an implementation-constraint dictionary when `B` is less than the implementation's constraint dictionary count, and otherwise a range value for the implementation's range parameters ("Dictionaries and method calls" below) |
| Functions | `CLOSURE A Bx` | Construct a function value from prototype `P[Bx]` and values collected per its capture table, storing into `R[A]` |
| | `CALL A B C` | Call function `R[B]` with arguments `R[B+1]`…`R[B+C]`, storing the result in `R[A]` |
| | `TAILCALL B C` | Tail-call function `R[B]` with arguments `R[B+1]`…`R[B+C]` |
| | `RETURN A` | Return `R[A]` to the caller, first releasing any resources opened by the running function |
| | `ESCAPE A` | Exit to the innermost function boundary with result `R[A]` ("Function boundaries" below) |
| Type classes | `DICT A B C` | Construct a dictionary for implementation `B` from implementation-constraint dictionaries followed by range values for its range parameters, starting at `R[C]` (both counts from the implementation table), storing into `R[A]` |
| | `SUPER A B C` | Extract the `C`-th superclass dictionary of dictionary `R[B]` into `R[A]` |
| | `METHOD A B C` | Call method `C` of dictionary `R[B]` with arguments starting at `R[B+1]` (count from the type class table), storing the result in `R[A]` |
| | `TAILMETHOD B C` | Tail-call method `C` of dictionary `R[B]` with arguments starting at `R[B+1]` |
| External functions | `EXT A B C` (opcode 15) | Call external function table entry `B` with arguments starting at `R[C]` (count from external function table), storing the result in `R[A]` |
| Built-ins | `PRIM A B C` | Call built-in function `B` with arguments starting at `R[C]` (count from built-in table), storing the result in `R[A]`; used for built-in functions that are not built-in effect operations (including those carrying `State` in their type) |
| | `IO A B C` | Call built-in function `B` performing a built-in effect operation (externally acting operation) with arguments starting at `R[C]`, storing the response in `R[A]`; if a handler handles the operation, treated like `PERFORM` ("IO instructions" in [Virtual machine](02-08-vm.md)) |
| Explicit laziness | `LAZY A Bx` | Construct an unevaluated `Lazy` value from prototype `P[Bx]` (zero-argument `lazy` body) and values collected per its capture table, storing into `R[A]` |
| | `FORCE A B` | Evaluate `Lazy` value `R[B]` and store the result in `R[A]` (`Lazy.force`) |
| Mutable cells | `UPDATE A B C` | Replace the value of cell `R[B]` with the result of applying function `R[C]`, storing `()` in `R[A]` (`Reference.update`); verifies the cell's version number on write and retries from read if changed ("Mutable cells" in [Virtual machine](02-08-vm.md)) |
| Resources | `USE A` | Push a release frame for resource `R[A]` (E-Use in [Core calculus and desugaring](../01-spec/01-12-core-calculus.md)) |
| | `RELEASE` | Pop the most recently pushed release frame of the running function and release that resource (E-Release); release bypasses all handlers |
| Handlers | `HANDLE A B C` | Push a `handle` frame from body function `R[B]`, clause functions starting at `R[B+1]` (count from handler descriptor), and the handler descriptor indexed by the `C`-th entry of the prototype's handler-descriptor index list, then call the body, storing the `handle` expression's value in `R[A]` |
| | `PERFORM A B C` | Call user-declared effect operation `B` with arguments starting at `R[C]` (count from operation table), storing the result in `R[A]` |
| | `RESUME A B C` | Resume continuation `R[B]` with value `R[C]`, storing the `handle` expression's value in `R[A]` |
| Arithmetic | `ADDI`, `SUBI`, `MULI`, `DIVI`, `MODI` | `Integer` arithmetic: `R[A] ← R[B] ⊕ R[C]` |
| | `NEGI A B` | `Integer` negation: `R[A] ← -R[B]` |
| | `ADDF`, `SUBF`, `MULF`, `DIVF` | `Float` arithmetic: `R[A] ← R[B] ⊕ R[C]` |
| | `NEGF A B` | `Float` negation |
| | `ADDD`, `SUBD`, `MULD`, `DIVD` | `Decimal` arithmetic: `R[A] ← R[B] ⊕ R[C]` |
| | `NEGD A B` | `Decimal` negation |
| | `CONCAT A B C` | `String` `+`: `R[A] ← R[B] + R[C]`; halts with resource exhaustion if the result exceeds the single-operation size limit ("Single-operation value size limits" in [Runtime](02-09-runtime.md)) |
| Comparison | `EQI`, `LTI`, `LEI` | `Integer` `=`, `<`, `<=`: `R[A] ← R[B] ⊕ R[C]` |
| | `EQF`, `LTF`, `LEF` | `Float` `=`, `<`, `<=` (IEEE 754 comparison) |
| | `EQD`, `LTD`, `LED` | `Decimal` `=`, `<`, `<=` (numeric order and equality; scale is not compared) |
| | `EQS`, `LTS`, `LES` | `String` `=`, `<`, `<=` |
| | `EQC`, `LTC`, `LEC` | `Character` `=`, `<`, `<=` |
| | `EQBT`, `LTBT`, `LEBT` | `Byte` `=`, `<`, `<=` |
| | `EQB` | `Boolean` `=` |
| | `EQV A B C` | Structural `=` for non-basic equality types ("Translating operators" below) |
| | `NOT A B` | `Boolean` negation: `R[A] ← not R[B]` |
| Data | `CON A B C` | Construct a value applying constructor `B` to arguments starting at `R[C]`, storing into `R[A]` |
| | `CONR A B C` | Store the same value as `CON A B C` into `R[A]`; under reference counting, reuses the prior object in `R[A]` in place when no other reference points to it; in the first release, behaves identically to `CON` ("In-place reuse" below) |
| | `LIST A B C` | Construct a list with elements `R[B]`…`R[B+C-1]` into `R[A]` |
| | `FIELD A B C` | Extract the `C`-th argument of constructor value `R[B]` into `R[A]` |
| Branching | `JMP sBx` | Jump to relative offset `sBx` |
| | `JMPF A sBx` | Jump to relative offset `sBx` if `R[A]` is `false` |
| | `SWITCH A Bx` | Jump according to prototype branch table `Bx` on the constructor tag of `R[A]` |

Per-opcode numbering and binary encoding of branch tables and handler descriptors are chosen by the language implementation and are not fixed by this chapter.

Conditions under which instructions such as `DIVI`, `MODI`, and `DIVD` can raise runtime errors follow [Basic types semantics](../01-spec/01-04-types-basic.md). There are no arithmetic instructions for `Byte`, because arithmetic operators cannot be applied to `Byte` ("Byte (first release)" in [Basic types semantics](../01-spec/01-04-types-basic.md)). `div` and `mod` instructions exist only for `Integer`, because `div` and `mod` cannot be used on `Decimal`.

### Code generation

[Provisional] Code generation produces one prototype for each lower IR definition and each computation lowered as a separate function body (lambdas, `handle` bodies and clauses, and `lazy` bodies), recursively compiling computations parameterized by a destination register `r` and a tail-position flag. Below, "if in tail position, follow with `RETURN r`" means nothing is emitted when not in tail position.

| Lower IR | Instructions |
|---|---|
| `return V` | Move `V` into `r`; if in tail position, follow with `RETURN r` |
| `let x ⇐ M in N` | Allocate a register for `x`, compile `M` targeting that register (non-tail), then compile `N` with `r` and the same tail-position flag |
| `⊕_T(V, W)`, `neg_T(V)`, `eq[T](V, W)`, `ne[T](V, W)` (operator built-in functions) | Instructions in "Translating operators" below; if in tail position, follow with `RETURN r` |
| `Lazy.force(V)` | `FORCE r v`; if in tail position, follow with `RETURN r` |
| `Reference.update(V, W)` | `UPDATE r v w`; if in tail position, follow with `RETURN r` |
| `V(W̄)` (`V` is a built-in function performing a built-in effect operation) | `IO`; if in tail position, follow with `RETURN r` |
| `V(W̄)` (`V` is any other built-in function) | `PRIM`; if in tail position, follow with `RETURN r` |
| Synthetic body calling an external function | `EXT`; if in tail position, follow with `RETURN r` |
| `op[T̄](W̄)` (user-declared effect operation) | `PERFORM`; if in tail position, follow with `RETURN r` |
| `V(W̄)` (other) | Place function and arguments in consecutive registers; emit `TAILCALL` if in tail position, else `CALL` targeting `r` |
| `V.m[S̄; Ē](W̄)` (method call) | Place dictionary and arguments in consecutive registers; emit `TAILMETHOD` if in tail position, else `METHOD` targeting `r` |
| `if V then M else N` | "Laying out branches and joins" below |
| Constructor `case` | `SWITCH` plus `FIELD` extracting arguments per branch; each branch body compiles with `r` and the same tail-position flag; branch layout matches `if`, emitting a `JMP` to the end of `case` after each branch when not in tail position |
| Constant `case` | For each constant, compare using the `=` instruction from the table below and `JMPF` to the next comparison, placing the `_` branch last (`Unit` constant matches without comparing); branch bodies and trailing `JMP`s match constructor `case` |
| Range and list pattern splits, guards | Ranges compare lower and upper bounds with `<=` from the table below and branch with `JMPF`; list length splits (`case length`) compile to `PRIM` calling an internal length built-in function of the language implementation, `Integer` comparisons, and `JMPF`, and element/slice extraction (`get`, `getback`, `slice`) compiles to `PRIM` calling internal built-in functions of the language implementation; guards compile the guard computation followed by `JMPF` on `false` to the tree built from remaining rows; built-in functions and lower IR forms are defined in [Intermediate representations and desugaring](02-06-ir-and-lowering.md) |
| `join k(x̄) = M in N` | "Laying out branches and joins" below |
| `jump k(V̄)` | Move `V̄` into `k`'s parameter registers and `JMP` to label `k` |
| `lazy M` | Compile `M` into a zero-argument prototype and emit `LAZY` targeting `r`; if in tail position, follow with `RETURN r` |
| `escape V` | Move `V` into `r`; emit `RETURN r` if the running prototype is a function boundary, else `ESCAPE r` |
| `use V in M` | `USE v`, then compile `M` targeting `r` as non-tail, then `RELEASE`; if in tail position, follow with `RETURN r` |
| `handle M with H` | Compile `M` into a zero-argument prototype and each clause `op(x̄) k ⇒ N` of `H` into a prototype taking `x̄` and `k`, construct their function values via `CLOSURE` into consecutive registers, and emit `HANDLE`; if in tail position, follow with `RETURN r` |
| `resume κ V` | `RESUME r k v` (`k` is the register of the variable binding `κ`); if in tail position, follow with `RETURN r` |

Nested right-hand sides of `let` ([Intermediate representations and desugaring](02-06-ir-and-lowering.md)) are compiled by applying the rules in this table recursively without change.

All instruction operands are registers. Whenever a value used as an operand is not already in a register (constants, captured values, top-level functions, dictionaries, etc.), it is moved into a temporary register via "Transferring values" below before use.

Because records, `Pair`, and `Triple` lower to single-constructor algebraic data types, construction emits `CON` and field extraction emits `FIELD` ("Records" in [Core calculus and desugaring](../01-spec/01-12-core-calculus.md)). There are no instructions for constructing map, set, or `Bytes` values; they are constructed by built-in functions or from constant table descriptions.

#### Function boundaries

[Provisional] Each prototype records whether it is a function boundary (`mark` in [Core calculus and desugaring](../01-spec/01-12-core-calculus.md)). Top-level functions, implementation methods, lambdas, and prototypes of built-in functions and operations used as values are function boundaries; prototypes of `handle` bodies and clauses and `lazy` bodies are not, because they are not surface functions and mid-body `return` or failing-return `try` (bare or `or return`; `escape` in core) inside them exits the enclosing function. `escape` never appears inside `lazy` bodies ("Function boundaries and `escape`: mid-body `return` and `try`" in [Core calculus and desugaring](../01-spec/01-12-core-calculus.md)).

The VM treats call frames of function-boundary prototypes as `mark` ("Frame kinds" in [Virtual machine](02-08-vm.md)). `ESCAPE` is emitted only for `escape` inside non-function-boundary prototypes.

#### Translating operators

[Provisional] The table below gives the dedicated arithmetic and ordering instructions for legacy types and the equality instructions, targeting operator built-in functions (`⊕_T`, `neg_T`, `eq[T]`, `ne[T]`; [Intermediate representations and desugaring](02-06-ir-and-lowering.md)). `=` and `<>` appear in lower IR as built-in functions `eq[T]` and `ne[T]` with type argument `T`, selecting instructions from `T`. In the table, `x` and `y` are operand registers and `r` is the destination register.

| Operator | `Integer` | `Float` | `Decimal` | `String` | `Character` | `Byte` | `Boolean` | `Unit` | Other equality types |
|---|---|---|---|---|---|---|---|---|---|
| `+` | `ADDI r x y` | `ADDF r x y` | `ADDD r x y` | `CONCAT r x y` | — | — | — | — | — |
| `-` | `SUBI r x y` | `SUBF r x y` | `SUBD r x y` | — | — | — | — | — | — |
| `*` | `MULI r x y` | `MULF r x y` | `MULD r x y` | — | — | — | — | — | — |
| `/` | — | `DIVF r x y` | `DIVD r x y` | — | — | — | — | — | — |
| `div` | `DIVI r x y` | — | — | — | — | — | — | — | — |
| `mod` | `MODI r x y` | — | — | — | — | — | — | — | — |
| Unary `-` (`neg_T`) | `NEGI r x` | `NEGF r x` | `NEGD r x` | — | — | — | — | — | — |
| `=` | `EQI r x y` | `EQF r x y` | `EQD r x y` | `EQS r x y` | `EQC r x y` | `EQBT r x y` | `EQB r x y` | `LOADK` constant `true` | `EQV r x y` |
| `<>` | `EQI` then `NOT r r` | `EQF` then `NOT r r` | `EQD` then `NOT r r` | `EQS` then `NOT r r` | `EQC` then `NOT r r` | `EQBT` then `NOT r r` | `EQB` then `NOT r r` | `LOADK` constant `false` | `EQV` then `NOT r r` |
| `<` | `LTI r x y` | `LTF r x y` | `LTD r x y` | `LTS r x y` | `LTC r x y` | `LTBT r x y` | — | — | — |
| `<=` | `LEI r x y` | `LEF r x y` | `LED r x y` | `LES r x y` | `LEC r x y` | `LEBT r x y` | — | — | — |
| `>` | `LTI r y x` | `LTF r y x` | `LTD r y x` | `LTS r y x` | `LTC r y x` | `LTBT r y x` | — | — | — |
| `>=` | `LEI r y x` | `LEF r y x` | `LED r y x` | `LES r y x` | `LEC r y x` | `LEBT r y x` | — | — | — |

- Pairs marked `—` never occur in programs that passed type checking ([Basic types semantics](../01-spec/01-04-types-basic.md)); encountering one is an internal error.
- `>` and `>=` are expressed by swapping operands of `<` and `<=`. `NOT` is used only for `<>`, because expressing `a >= b` as `not (a < b)` would give the wrong result for `Float` NaN (every comparison with NaN is `false`; [Basic types semantics](../01-spec/01-04-types-basic.md)), whereas `<>` is defined as the negation of `=`, so `NOT` is valid even for NaN ([Type system](../01-spec/01-06-type-system.md)).
- "Other equality types" comprises the seven new numeric types, algebraic data types (including records, `Pair`, `Triple`, and prelude types such as `IOErrorKind`), lists, maps, sets, and `Bytes`. `EQV` compares value kinds and structure per `=` in "Equality types" in [Type system](../01-spec/01-06-type-system.md). Basic-type values and basic-type components within structures are compared using that type's `=`; thus `Float` and `Float32` use IEEE 754 comparison and `Decimal` components compare numerically (`Option.Some(1.0m) = Option.Some(1.00m)` is `true`). Maps are equal when they have the same entry count and entries ordered by key order have equal keys and `=`-equal values; sets are equal when they have the same element count and elements ordered by key order are equal. Because operand types are equality types, `EQV` never receives function values or built-in opaque types without equality (`IOError`, `NetworkError`, `Reference`, `Lazy`, `Task`, resources, `Regex.Pattern`, etc.), nor do dictionaries or continuations appear inside equality-type values.
- Built-in constraints `equality` and `key` carry no dictionaries. `eq[T]` on a type parameter `T` lowers to `EQV` without substituting a concrete type; `EQV` inspects runtime value kinds and compares basic-type values using that type's `=`.

[Decision] No per-width dedicated instructions are added for arithmetic or ordering comparisons on the new `Integer8`, `Integer16`, `Integer32`, `UnsignedInteger16`, `UnsignedInteger32`, `UnsignedInteger64`, and `Float32` types. `builtin_intrinsic` returns no dedicated-instruction tag for those operator entries, so code generation emits ordinary `PRIM`. `=` lowers to `EQV` and `<>` to `EQV` followed by `NOT`. Interpolation conversions are likewise ordinary built-in calls. Because `Integer64`, `Float64`, and `UnsignedInteger8` share IDs with the legacy types, they use the `Integer`, `Float`, and `Byte` instructions above. Rationale: To keep implementations of new widths in built-in functions while preserving legacy dedicated instructions and execution paths.

#### Laying out branches and joins

[Provisional] `if V then M else N` is laid out as follows, compiling both `M` and `N` with `r` and the same tail-position flag as `if`:

```text
    JMPF v →Lelse        ; v is the register for V
    (instructions of M)
    JMP →Lend            ; omitted in tail position
Lelse:
    (instructions of N)
Lend:
```

In tail position, `M`'s instructions end with one of `RETURN`, `ESCAPE`, `TAILCALL`, `TAILMETHOD`, or a `jump`'s `JMP`, so the `JMP` after `M` is omitted.

[Provisional] `join k(x̄) = M in N` is laid out as follows, allocating registers for `x̄` and compiling both `N` and `M` with `r` and the same tail-position flag as `join`:

```text
    (instructions of N)  ; jump k(V̄) in N moves V̄ to the registers of x̄ and JMPs to →Lk
    JMP →Lend            ; omitted in tail position
Lk:
    (instructions of M)
Lend:
```

Paths through `N` that do not execute `jump k` place `N`'s result into `r` and reach the end of `N`, jumping over `M` via `JMP`. Because `M` sits at the end, no `JMP` is needed after `M`. In tail position, every path through `N` and `M` ends in one of the instructions from the previous paragraph, so `JMP →Lend` and `Lend` are unused.

#### Transferring values

[Provisional] Values are lowered as follows:

| Value | Lowering |
|---|---|
| Variable | Its register, or captured value (`GETCAP`) |
| Constant, nullary constructor value | Place in constant table and emit `LOADK` |
| Top-level constant name | Convert the constant value computed by type checking ([Type checker](02-05-typechecker.md)) to a description in the constant table and emit `LOADK` |
| Top-level function | Place a constant referencing that function's prototype in the constant table and emit `LOADK` |
| Built-in function or operation used as a value without calling | Create one prototype per built-in function or operation that simply calls it and returns (shared across repeated value uses), place a constant referencing that prototype in the constant table, and emit `LOADK`; the call inside uses the instruction from the table above (`PRIM`, `IO`, `PERFORM`, `FORCE`, `UPDATE`, etc.), and instructions in this prototype carry no origin span |
| Function `λ(x̄). M` | Create a prototype and emit `CLOSURE` |
| Constructor application | `CON`, or `CONR` when conditions in "In-place reuse" below hold |
| List | `LIST` |
| Dictionary `I[T̄; R̄](V̄)` | Place in constant table and emit `LOADK` if implementation `I` has neither constraint dictionaries nor range parameters; otherwise emit `DICT` |
| Superclass dictionary `V↑S` | `SUPER`; stacked `↑` emit stacked `SUPER` |
| Implementation constraint dictionary parameter `d` | `GETDICT` |

Types are used solely to choose operator instructions and are not retained in bytecode instructions.

#### In-place reuse

[Decision] Under reference counting, in-place reuse of objects with reference count 1 is performed solely by `CONR`; no other instructions or built-in functions perform reuse. Rationale: Reuse sites appear explicitly as instructions in code generation output and can be verified by reading generated code.

The first-release language implementation uses mark-sweep memory management only ("Memory management" in [Runtime](02-09-runtime.md)) and does not perform in-place reuse. Code generation emits `CONR` under the conditions below, and the VM executes `CONR` identically to `CON` ("Execution procedure" in [Virtual machine](02-08-vm.md)).

[Decision] Code generation emits `CONR` instead of `CON` at a constructor-application site when all of the following hold:

- A value scrutinized by a constructor `case` (a constructor application) is not used on any path after that site within that branch.
- The constructed constructor has the same arity as that branch's constructor, and that arity is at least 1.
- The scrutinized value's register is distinct from all argument registers of the constructed value.

Operand `A` of `CONR` is the register holding the scrutinized value; if the result needs to sit in another register, a `MOVE` follows `CONR`. A single scrutinized value is used as `A` of `CONR` at most once per path. Because `CONR` reads the prior value of `R[A]` as its last use, liveness information marks this read as a last use.

[Decision] Reuse can be disabled via per-run heap configuration; when disabled, `CONR` behaves identically to `CON`. Code generation emits the same instructions regardless of configuration.

#### Constant table

[Decision] The constant table stores value descriptions rather than live runtime values, and `LOADK` constructs live values from descriptions into registers. Because the constant table is part of the compiled program shared across threads, it holds no per-run heap values ([Pipeline](02-01-pipeline.md)).

[Provisional] The constant table is a single program-wide sequence of descriptions. Each prototype holds a list of constant-table indices used by its `LOADK` instructions, and `Bx` of `LOADK` indexes into that list. Identical descriptions (same top-level constant, constraint-free implementation dictionary, etc.) appear once in the constant table and are referenced by the same index from every prototype.

[Provisional] A description is one of:

- Values of `Integer`, `Float`, `Decimal`, `Byte`, `Character`, `Boolean`, `Unit`, and the seven new numeric types
- Contents of a `String`
- Constructor (type and tag) and sequence of argument descriptions (empty for nullary constructors)
- List of element descriptions
- Map of entry descriptions ordered by key order; set of element descriptions ordered by key order
- Function prototype index of a function capturing nothing
- Implementation index with no constraint dictionaries (a dictionary)

[Decision] Numeric descriptions `ConstDesc` carry the same width distinctions as core IR constants. The seven new variants are `Int8`, `Int16`, `Int32`, `UInt16`, `UInt32`, `UInt64`, and `Float32`, and `LOADK` produces the corresponding VM immediate values. Distinct canonical names vs aliases do not multiply description variants. When deduplicating descriptions in the constant table, raw bit patterns of `Float` and `Float32` are included in the key so `+0.0` and `-0.0` stay distinct. Rationale: To separate language equality from constant-representation identity and preserve rounded values.

Descriptions of constructors, lists, maps, and sets are produced from top-level constant values. Because type checking has already evaluated constant values and verified that constant expressions trigger no runtime error conditions and pass no duplicate keys to `Map.fromList` or `Set.fromList` ("Constant types (first release)" in [Type system](../01-spec/01-06-type-system.md)), constructing values from descriptions never fails. Code generation stores map and set descriptions already sorted in key order, and `LOADK` builds trees from them without re-sorting.

[Provisional] Values constructed from heap-allocating descriptions (`String`, `Decimal`, constructors, lists, maps, sets, functions, dictionaries) are cached in a per-run state table keyed by constant-table index, and subsequent `LOADK`s of the same index share the cached value regardless of which prototype executes them. Because language values are immutable, sharing produces no observable difference; the decision to create constraint-free implementation dictionaries once is realized by this same table.

### Register allocation

[Provisional] Prototype parameters occupy registers starting from 0. `let`-bound variables and call temporaries are allocated the lowest-numbered unused register and freed upon leaving variable scope. Because lower IR is tree-structured, allocation proceeds in stack order; a prototype's register count is the maximum number of registers live simultaneously.

### Function values and captures

[Provisional] Lambdas, `handle` bodies and clauses, and `lazy` bodies copy the values of free variables when creating the function value (or `Lazy` value for `lazy` bodies) (flat closure). Because language values are immutable, copied values never diverge from originals; capturing a mutable cell copies the reference to the cell rather than its contents. A prototype's capture table records, for each captured value, whether to read it from a register of the creating function or from a captured value of the creating function.

[Decision] Free-variable analysis traverses each definition body once, indexing node ranges and ordinary-value use and binding positions. Auxiliary prototypes of lambdas, `lazy`, and `handle` share this index. Capture lists follow first-appearance order within each body, propagating required captures from inner bodies outward. Dictionary variables, implementation parameters, `join` parameters, and internal exit reports are included in the analysis. Sibling branch bindings are distinguished by range.

Remaining reads across `Let` and arguments are queried via suffix ranges of use positions. Variables bound within a range are excluded from free variables, and unions with subsequent ranges are represented by borrowing the caller's range without re-traversing subtrees or cloning full free-variable sets per `Let` or branch. Reuse conditions follow "In-place reuse" above. Rationale: To bound analysis cost on long `Let` chains and branches while deciding captures and subsequent reads from one index.

Top-level functions, implementation methods, and standard library source functions capture nothing. Top-level function values are created via `LOADK` from the constant table's prototype index ("Transferring values" above). Functions with type class constraints receive per-constraint dictionaries as parameters preceding value parameters ("Type classes" in [Core calculus and desugaring](../01-spec/01-12-core-calculus.md)).

### Dictionaries and method calls

[Decision] Type class constraints are implemented by passing implementation dictionaries as arguments. A runtime dictionary is a pair of an implementation index and a sequence of fields: the dictionaries for that implementation's type-parameter constraints, followed by the range values for its range parameters (`R̄` of `I[T̄; R̄](V̄)`; range values are described in "Runtime scope arguments" in [VM](02-08-vm.md)). The implementation table records both counts. Dictionaries of implementations with neither type-parameter constraints nor range parameters are created once as constants.

[Provisional] Each prototype records, per `METHOD` and `TAILMETHOD` instruction, the type class (index into the type class table) of the called method, because in a function taking a dictionary parameter the dictionary register alone does not determine the type class or argument count (method arity in the type class table). Liveness information and the verifier use this record to determine which registers the instruction reads.

[Provisional] `METHOD` looks up the implementation table by the dictionary's implementation index and calls method `C`'s prototype. The called method's body reads implementation-constraint dictionaries (`d̄` in the core calculus) from the dispatch dictionary via `GETDICT`; thus methods capture no free variables and take no extra parameter for those dictionaries. A method of an implementation with range parameters likewise loads the implementation's range values from the dispatch dictionary with `GETDICT` at its start, and binds them to the implementation's range variables; its prototype's range-parameter count covers only the method's own range parameters, so the method takes the same hidden arguments as the type class declaration's method.

[Provisional] Per-superclass dictionary construction in the implementation table is represented as a dictionary expression of the form below, lowered by the same rules as desugaring from `Uj` of core calculus implementation definitions ("Type classes" in [Core calculus and desugaring](../01-spec/01-12-core-calculus.md)):

```text
dict_expr ::= impl I (dict_expr, …; r, …) (dictionary of implementation I; empty arguments if I has no constraint dictionaries,
                                          and r are indices of closed ranges in the range table for I's range parameters)
            | constraint_dict i        (the i-th constraint dictionary of this implementation)
            | dict_expr ↑ j            (the j-th superclass dictionary)
```

`SUPER` evaluates the `C`-th superclass dictionary expression of the dictionary's implementation using that dictionary's sequence of constraint dictionaries. Dictionary expression depth is fixed by the program's type class and implementation declarations and does not depend on runtime values. Ranges in a dictionary expression are closed: the type class of an implementation with range parameters cannot have superclasses, so a superclass dictionary expression never refers to an implementation's own range variables.

### Tail calls

[Decision] Calls in tail position—regardless of function kind—never grow the memory retaining the computation to continue after returning.

[Provisional] Code generation compiles tail-position function applications in lower IR to `TAILCALL` and method calls to `TAILMETHOD`, and places `RETURN` after tail-position built-in function and operation calls. These instructions and the frames pushed by the VM correspond to transitions in "Reinterpreting the tail-call guarantee" in [Core calculus and desugaring](../01-spec/01-12-core-calculus.md) as follows, none of which extends continuations across repeated tail calls:

- `PRIM`, operator instructions, and unhandled `IO` return results without pushing frames (E-Prim, E-IO).
- `FORCE` pushes an `update` frame on unevaluated `Lazy` values (E-Force); `UPDATE` pushes a cell-update frame only while calling the function; `PERFORM` and handled `IO` capture the continuation and invoke the clause (E-Op). Every such frame is popped when its call finishes, so repeated tail calls never accumulate frames.
- Calls inside `with` blocks are not tail calls ("Tail calls" in [Evaluation semantics](../01-spec/01-08-evaluation.md)). Code generation compiles `M` of `use V in M` as non-tail and never emits `TAILCALL` or `TAILMETHOD` while a release frame remains.
- Because `handle` bodies and clauses and `lazy` bodies are placed in separate prototypes, tail-position calls inside them compile to `TAILCALL`, replacing only the prototype's own call frame without popping the `handle`, `drop`, or `update` frame. Because frame count stays constant at one, it remains within the constant-factor continuation-length guarantee ("Reinterpreting the tail-call guarantee" in [Core calculus and desugaring](../01-spec/01-12-core-calculus.md)), and the replaced call frame becomes a function boundary ("Execution procedure" in [Virtual machine](02-08-vm.md)).

### Implementation limits

[Provisional] Whenever an index encoded in a 16-bit instruction operand overflows, an implementation limit diagnostic is emitted and execution does not start. Limits fall into two categories:

| Category | Counts that must fit in 16 bits |
|---|---|
| Per-prototype limits | Register count, constant-index list length, branch table count, and handler-descriptor index list length of a single prototype |
| Whole-program limits | Entry counts of constructor table, built-in function references, external function references, implementation table, and operation table (encoded in `B` of `CON`, `PRIM`, `IO`, `EXT`, `DICT`, and `PERFORM` respectively); method count and superclass count per type class, and the count of constraint dictionaries and range values per implementation (encoded in `C` of `METHOD`, `TAILMETHOD`, and `SUPER` and `B` of `GETDICT` respectively) |

Per-prototype caps are 65,535 registers and 65,536 entries each for constant-index lists, branch tables, and handler-descriptor index lists. Whole-program caps are 65,535 entries each for table entries and per-type-class/per-implementation counts.

Diagnostic codes are assigned per limit from the implementation limit category (`L01nn`; "Diagnostic codes" in [Diagnostics engine](02-10-diagnostics.md)). Per-prototype limit diagnostics are emitted once per offending definition (deduplicating repeated occurrences of the same diagnostic across lambdas and other nested prototypes of that definition) pointing to the function's declaration span. Whole-program limit diagnostics are emitted once per table for table-count limits, once per type class for method/superclass count limits, and once per implementation for constraint-dictionary count limits, all without source locations. On hitting either kind of limit, generation of other prototypes continues so all hit limits are reported before stopping.

[Decision] Decision sharing and row-by-row matching are subject to implementation limit `L0112`. Sharing attempt caps of 600,000/match and 2,400,000/definition trigger fallback to row-by-row matching. Final output limits are 262,144 nodes and 1,048,576 edges per match, 1,048,576 nodes and 4,194,304 edges per definition, and 64 MiB requested work-table capacity per match ("Lowering to decision trees" in [Intermediate representations and desugaring](02-06-ir-and-lowering.md)). The diagnostic points to the overflowing `match` span, distinguishing nodes, edges, definition totals, and work table in notes, halting lowering on the first overflow and returning one `L0112`.

[Decision] Generated instructions are capped at 4,194,304 per definition, checked before appending each instruction prior to encoding. Lambdas, `lazy`, handlers, and auxiliary built-in bodies produced from the same definition share the counter. Overflow produces `L0112` pointing to the current span. Legacy register-count and encoding limits remain intact. Rationale: To prevent unbounded instruction generation from large lower IR even when decision sharing bounds tree growth.

These diagnostics appear on `run` and `test` ("Test execution" in [Script execution and embedding](02-11-embedding.md)), which perform code generation; `check` skips decision-tree lowering and code generation and therefore does not emit them (including `L0112`) ([Pipeline](02-01-pipeline.md)). Because indices into the constant table, handler descriptor table, and prototype table are 32-bit, those table sizes are not subject to 16-bit limits (prototype indices in `CLOSURE` and `LAZY` use 32-bit `Bx`).

