# Assignment 2: Better diagnostics

**Group: 005** _<Gaspare Francesco Luigi Fanara, Giorge Ribic, Federico Daprà>_

## Solution

Every phase now adds `Diagnostic`s to a list instead of returning its first error. `compile()` collects the lists, sorts them by position, prints them all, and fails if any exist.

| File | Change |
|---|---|
| `diagnostics.rs` (new) | `Diagnostic`: severity, message, primary `Label` (span + text), secondary labels, optional suggestion. `render` prints rustc-style output: `-->` location, numbered source line, `^^^` under the primary span, `---` under secondary ones, `= help:`. Colour only when stderr is a terminal. |
| `source_map.rs` | `get_code_line` returns the text of a line for `render`. |
| `token.rs`, `lexer.rs` | Invalid characters and too-large numbers become `Token::Error` instead of ending the token stream or panicking. The end-of-file `;` points at the end of the code instead of `0..0`. |
| `parser.rs` | **Error recovery.** `consume()` returns `Eof` instead of panicking at the end. `peek()`/`consume()` report and skip `Token::Error`. `expect`, `expect_id`, `parse_prim_type` and `parse_primary` peek before consuming, so a wrong token is left for the recovery code. A failed statement is reported, skipped up to its synchronisation point (`;` or `}` at the same brace depth, or a statement keyword) and replaced by `StatementKind::Error`. `parse_program` does the same for declarations and always moves forward. A missing value becomes `ExpressionKind::Error`. A second error at the same token is dropped. |
| `ast.rs`, `types.rs` | `ExpressionKind::Error`, `StatementKind::Error`, `Type::Error`, `StatementType::Error`. |
| `typecheck.rs` | A failed statement is recorded and the block continues. `Type::Error` matches any type (in `eq_mod_unknown`, the binary/unary/subscript/field/array checks, guards, returns, initializers), so one mistake is reported once. `MismatchedTypes` can carry the declaration's span, shown as "declared as `int` here". Two panics (calling a variable, using a function as a value) became normal errors. |
| `resolver.rs`, `wtac_gen/*` | Skip / `unreachable!` for the new error nodes (code generation never runs after an error). |
| `compile.rs` | Collects, sorts and prints the diagnostics; skips the typechecker if name resolution failed. |
| `tests/*` | Updated for the new return types; snapshots now store the first diagnostic. All 74 tests pass. |

## Examples (`a2/examples/`)

`./a2/run_examples.sh --before` builds the class compiler (`71f366c`) and runs both versions on the 10 programs; `COMPARISON.md` has the saved outputs. Before: 4 programs report only the first error, 5 **panic**, and one (`03`, a stray `@`) prints **nothing and exits 0**, ignoring the rest of the file. After: none crash, all report every independent mistake (1 to 4 per file) with source lines and carets, `01`/`08` show "declared here" labels, `07` shows a `help:` suggestion, and `08` shows that a broken value causes no follow-up errors.

## Lessons learned

- **Recovery that doesn't move forward hangs.** A stray `@` made `parse_program` fail on the same token forever. Every recovery path must consume a token or leave the loop.
- **Consuming before checking swallows code.** When `parse_primary` and `expect` took the token they complained about, a `}` disappeared and the next function was parsed as part of `main`, losing its errors. Peeking first fixed it.
- **The values returned after an error matter.** Returning `Void` for a failed statement meant "always returns" and caused a false "unreachable" error, which also hid a real one. Every comparison on `StatementType`/`Type` had to be reviewed when we added `Error`; Rust only checks `match`es.
- **Continuing exposes hidden crashes.** Stopping at the first error hid two typechecker panics that only appear when checking goes on.
- **Count code paths, not symptoms.** `Type::Error` caused 21 follow-up errors, but they came from about 13 checks, and most went through shared functions like `eq_mod_unknown` and `typecheck_binary`.
- **Errors need details where they are found.** The old `TypeError` held one span and a string, so "declared here" needed a new field. Converting old errors to diagnostics was a useful first step, but the best messages are built at the check itself.
