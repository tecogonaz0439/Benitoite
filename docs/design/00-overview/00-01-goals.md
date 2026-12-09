# Goals and design principles

## Purpose and scope

This chapter specifies the direction, scope of guarantees, goal priorities, target users, language-wide design principles, and criteria for resolving conflicts between goals.

## Background

The name of the language is `Benitoite`. The CLI command name is `benitoite`, and the script file extension is `.bnt`. In this chapter, "user" refers to a person who uses Benitoite scripts, and "designer" refers to the person who designs and implements Benitoite.

## Specification

### Direction

> Laziness, Impatience, and Hubris — Again

The motto above summarizes the direction in one line. The English names of the three virtues follow *Programming Perl* by Larry Wall et al. Perl's `perlglossary` documentation, based on the glossary of the 4th edition of that book, defines laziness, impatience, and hubris as the three virtues of a programmer.

[Provisional] Benitoite aims to let users remain "lazy, impatient, and hubristic" (Larry Wall's three virtues of a programmer) and automate tasks by having an LLM write and modify scripts without learning the details of the language. The user decides the task to perform and the operations permitted to the script. The language implementation checks whether the script conforms to the type and effect rules. The LLM handles writing and modifying code and explaining diagnostics.

In this language's design, "remaining lazy, impatient, and hubristic" means reducing the burdens of learning, investigation, and re-verification placed on users. The correspondence between the three virtues, the user burdens to reduce, and the design goals is as follows:

| Motto | User burden to reduce | Design goal |
|---|---|---|
| Laziness | Learning the language and writing boilerplate code | An LLM can write and modify code from task instructions, and the language implementation can check it |
| Impatience | Trial and error and investigating causes of failures | Statically detectable errors are reported before execution, and runtime failures include information needed to judge causes and remedies |
| Hubris | Re-reading the entire codebase after every modification | Violations of existing contracts and changes to contracts themselves can be confirmed, providing evidence to assess the impact of edits |

Whether this direction can ultimately be reached is not known in advance.

### Scope of guarantees

[Provisional] Static checking verifies that a script conforms to the type and effect rules specified by the language specification. Passing static checks alone does not guarantee that the result matches the user's intent, that external communication or file operations succeed, or that execution terminates. For example, changing an aggregation condition from "greater than or equal to" to "greater than" can leave types and effects unchanged.

[Provisional] Static tracking of effects and runtime control over permitted operations (permissions) are distinguished as separate mechanisms. Even under the same "file read" effect, the target file read can remain undetermined until runtime. Users are shown separately the scope of operations verifiable before execution and what remains undetermined until runtime.

[Provisional] Scoped effects express static upper bounds on operation targets. For path bounds, target membership is interpreted under the fixed per-run path bases and secret ranges (σ, the `PathEnv` specified in [Runtime](../02-impl/02-09-runtime.md#fixing-path-bases-and-preparing-execution)). They do not guarantee underlying entities, secondary communication, or content flow, and information-flow control is not implemented. Rationale: To keep the guarantees of type and effect checking distinct from entity isolation and information-flow restrictions. Details are specified in [Security model](../07-quality/07-01-security-model.md#what-each-mechanism-guarantees).

[Decision] Runtime permission control and enforcement via an OS sandbox are provided after the first release together with running the language implementation as a server (server mode). Rationale: Granting permissions is inseparable from the server-mode design that holds configuration on the server side; introducing permission control earlier would require designing permission grants twice. Earlier releases guarantee only static checking, and scripts can perform any operation allowed by the OS privileges of the user who starts the language implementation. Restricting what a script can touch is delegated to the caller (the sandbox of the harness running Agent Skills, a container, or OS permissions). Releases without runtime permission control may be provided to users once their declared scope of guarantees is stated in the roadmap.

The scope of guarantees declared for the first release is specified in [Roadmap](00-03-roadmap.md).

### Goals and priorities

[Provisional] Benitoite has two goals:

| Goal | Role |
|---|---|
| Inherit the spirit of Perl and provide a scripting language users can use while remaining "lazy, impatient, and hubristic" | Stated goal |
| Enable the designer to study functional programming (type systems, effects, persistent data structures, and so on) and language implementations (parsers, virtual machines, runtimes, and so on) | Substantive goal |

"Stated" and "substantive" are labels; both are pursued as real goals.

[Decision] The designer does not implement the language implementation by hand; LLMs implement it. Study toward the substantive goal is carried out through writing the design documents, reading LLM-written implementations, and asking LLMs why particular implementation choices were made when needed.

The stated goal directly restates the direction as a goal. Executability from Agent Skills is positioned as a means to realize this goal: in Agent Skills, an LLM writes and runs scripts so users need not learn the language, fulfilling the division of roles assigned to LLMs in the direction. Details of execution from Agent Skills are specified in [Agent Skills support](../06-tooling/06-06-agent-skills.md).

### Target users and touchpoints

[Provisional] Target users are not limited to programmers. Users have an LLM write scripts and interact with Benitoite at two touchpoints:

1. **Primary touchpoint**: Without reading code, inspect what the script can do before execution (effects and permissions) and inspect the results and failure reasons after execution. Permission inspection is provided together with runtime permission control in server mode (see "Scope of guarantees" above).
2. **Secondary touchpoint**: Occasionally edit small surface parts of code directly, such as output string formatting.

Code is written primarily by LLMs. The primary reader of outputs from the language implementation depends on purpose: diagnostics for code errors target LLMs as primary readers and humans as secondary readers, whereas permission explanations and execution results are used by users for judgment and target humans as primary readers.

### Design principles

[Provisional] Every chapter of the language follows these principles. When principles conflict, the lower-numbered principle takes precedence.

1. **Report statically detectable errors before execution**: Do not defer errors detectable by type checking or effect checking until runtime.
2. **Re-check contracts after edits and prevent overlooked contract or permission changes**: After code is edited, re-check conformance to type and effect contracts. When a contract itself changes, distinguish that from conformance to an existing contract, because if an LLM edits implementation and contract together, passing checks against the new contract does not mean the old contract was preserved. Aim also to make changes to required runtime permissions verifiable separately from effect changes.
3. **Make permitted operations and results understandable to users and make directly edited regions hard to break**: Present permission explanations and results in a form readable by non-programmers. Give regions users can edit directly, such as string interpolation, a surface form close to the final output and detect mistakes before execution.
4. **Prioritize clarity of checking and diagnostics over brevity**: Because authors are primarily LLMs, prioritize checkability by the language implementation and clear diagnostics over minimizing character count.
5. **Do not add redundant syntax with the same role without necessity**: Multiple ways to write the same construct cause LLM output to drift and make diff inspection harder. Duplication may be permitted when it serves a higher-priority principle (especially Principle 3).
6. **Make easy things easy and hard things possible**: Text processing, running commands, and short scripts can be written concisely.

As a policy implementing Principle 2, shared mutable state is restricted. Limiting shared mutable state makes it easier to trace the reach of an edit from types and effects, although it does not guarantee that impacts cannot reach distant code.

### Syntax selection criteria

[Provisional] Surface syntax is evaluated and chosen on two criteria; the designer's personal preference is not a criterion:

1. Success rate of LLM generation and modification, measured through not only parsing and type checking but also achieving the expected task result.
2. Readability for humans.

Properties expected to favor Criterion 1 are:

- Visual similarity to existing languages well represented in training data
- Few places where meaning changes implicitly with context
- Lexically closed block boundaries that make edit ranges easy to identify

Based on this expectation, the skeleton of the surface syntax (including dot notation) was shaped close to functional languages well represented in training data (such as Rust, Scala 3, and Gleam), except that blocks are not delimited by braces and instead open with a keyword and close with `end` followed by that construct's keyword (`end function`, `end if`, and so on; see "Blocks and statements" in [Syntax](../01-spec/01-02-syntax.md)). This expectation is a hypothesis and has not yet been confirmed by measurement (TODO-017 in docs/todo).

### Resolution criteria when goals conflict

[Provisional] When the stated goal and the substantive goal conflict (for example, using an existing library is faster, whereas building in-house teaches more), they are balanced along the following boundary. Here "in-house" means designing and implementing within this project without using existing OSS; implementation is performed by LLMs.

- The language core (type system, effects, collections) is built in-house.
- Major parts of the language implementation (lexer, parser, intermediate representations, bytecode, VM) are targets of the substantive learning goal and are built in-house.
- Other infrastructure (such as GC and plugin execution environments) uses existing OSS.

[Provisional] If building the core in-house takes time and conflicts with the delivery schedule for user-facing features, adjust feature scope and schedule. Do not weaken declared guarantees of delivered features for the sake of learning goals.
