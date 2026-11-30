# Assignment 1: `for` and `do`/`while` by desugaring

**Group:** _<names / student IDs>_

## Solution

The parser rewrites both loops into constructs Eta already has (`while`, blocks, declarations, assignments). The AST has no new nodes, and name resolution, type checking, WTAC generation, the optimiser and codegen are unchanged.

| File | Change |
|---|---|
| `rwetac/src/token.rs` | New keyword tokens `Do` and `For`. |
| `rwetac/src/parser.rs` | `parse_statement` calls the new `parse_for` and `parse_do_while`. `parse_assignment_no_semi` parses the `for` step, which is followed by `{` instead of `;`. `always_returns` checks whether a statement returns on every path. |

```
for init; guard; step body   =>   { init; while guard { body; step } }
do { body } while e          =>   { #go: bool = true; while #go { body; #go = e } }
```

**`for`.** The outer block keeps the loop variable local. The body stays in its own nested block, so the step cannot see variables declared there. `init` can declare a variable or assign to an existing one.

**`do`/`while`.** The `#go` flag makes the body run before the guard is first checked. User identifiers cannot contain `#`, so the name cannot clash with user code. With nested loops, the inner `#go` shadows the outer one only inside the inner loop's block. `#go = e` is in the same block as the body's statements, so the guard can use variables declared in the body.

**Bodies that always return.** Eta rejects any statement that follows one that always returns. Adding `step` or `#go = e` after such a body would therefore make a valid program fail to type check. `always_returns` accepts a `return`, a block whose last statement always returns, or an `if`/`else` where both branches do. In these cases we leave out the added statement, which could never run. If only some paths return, we keep it. Like Eta's own `while`, a loop does not count as always returning, so a function that returns a value still needs a `return` after it.

## Examples (`a1/examples/`)

`a1/run_examples.sh` compiles and runs each program with and without `--opt`, and compares the result with its `// EXPECT:` line. All six pass, and so does the existing test suite.

| Program | Shows | Result |
|---|---|---|
| `01_for_sum` | basic `for` | 5050 |
| `02_do_while_digits` | body runs at least once | 51 |
| `03_for_bubble_sort` | nested `for` loops over an array | 12345 |
| `04_do_while_gcd` | guard uses a variable declared in the body | 6 |
| `05_nested_mixed` | `for` calling a function that uses `do/while`; nested `do/while` | 4 |
| `06_scoping_return` | reusing `i`, assignment as `init`, zero-iteration `for`, `while (false)`, `for` and `do/while` bodies that always return | 2781 |

## Lessons learned

- **Desugaring reuses the rest of the compiler.** Both loops work with every later phase, including the optimiser, without changing any of them.
- **Generated code must respect scope.** At first, the body and step shared one block. If the body declared its own `i`, the step updated that one instead of the loop variable, and the loop never ended. Giving the body its own block fixed this.
- **Generated code must also pass the type checker.** Our first version failed with "This statement always returns, so the statements after it are unreachable", pointing to code the user had not written. `always_returns` fixed this, but it repeats part of the type checker's logic, so the two must be kept in sync.
- **Dropping code also drops its checks.** When the body always returns, the `for` step or `do/while` guard is parsed but never name-resolved or type-checked. For example, an undefined variable there is accepted. Catching this would require checking the loop before desugaring it.
- **Semicolon insertion affects the grammar.** The lexer adds a `;` when a newline follows `}`, so `do/while` accepts an optional `;` before `while`. One-line bodies such as `{ s = s + 1 }` are rejected, as they already were for `while`. The step can be an assignment, but not a procedure call, because `parse_procedure` still expects a `;`.
- **Parser errors must be propagated.** Without `?` on `expect(Token::Semicolon)`, a missing `;` in a `for` header caused a misleading error later. It now reports `Expected Semicolon`.
