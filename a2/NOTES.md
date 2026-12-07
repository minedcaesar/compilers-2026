# A2 working notes

Raw material for the "lessons learned" part of the report, not the report itself.
Pick the points that matter, put them in your own words, and check they're still true of the final code.

- **Seen:** it happened, or we checked it by running the compiler.
- **Expected:** it comes from reading the code. Don't put it in the report until you've seen it.

## 1 Dec 2026: from one error to a list

**Status (3 Dec):** see the 3 Dec section below. The typechecker reports both real type errors in one run, and `render` prints the source line (the `^`s aren't finished). Errors are still converted from `TypeError`, so the found type is taken from the old message. The tests don't build yet because they still expect `TypeError`. The resolver hasn't been started.

### Possible lessons

- **Finding errors and printing them are separate jobs.** *(Seen: in the original code)*
  Each pass returned its first error with `?`. `compile()` turned it into a string, and Rust printed it when `main` returned `Err`. Only one error could ever be shown. In the new design, passes create diagnostics, `render` turns them into text, and `compile()` prints them.

- **Once errors are printed, the compiler has to be told to stop.** *(Design decision)*
  Returning `Err` used to do both. With a printing loop, `compile()` must still return an error afterwards, or it will carry on to code generation.

- **Good messages need details from where the error was found.** *(Seen: while writing the conversion function)*
  `TypeError::MismatchedTypes` stores the expected type, but not the found one, which only appears in some of the messages. A conversion function can't reliably add "expected `int`, found `bool`" or "declared here" later. It's a useful temporary step, but the checks need to create full diagnostics themselves.

- **A headline and a label do different things.** *(Design decision)*
  The headline names the problem ("mismatched types"). The label explains what's wrong at that exact place ("expected `int`, found `bool`").

- **What you return after an error can cause false errors.** *(Seen: before and after)*
  The first draft returned `StatementType::Void` when a statement failed. `Void` also means "this always returns", so the next check reported a false "unreachable" error. That check then stopped checking the block, so **the real error on `y` was never reported**. The total was still 2, so counting errors wasn't enough to spot the bug: we had to read the messages.

  Input:

  ```text
  main() : int {
      x : int = true
      y : bool = 5
      return 1
  }
  ```

  Output with `Void`:

  ```text
  error: Initializer has wrong type. Found bool
  error: This statement always returns, so the statements after it are unreachable
  Error: could not compile: 2 error(s)
  ```

  Using `continue` instead skips that check, and both real errors are reported: `x` (expected `int`, found `bool`) and `y` (expected `bool`, found `int`), then `could not compile: 2 error(s)`.
  - To do: once `render` works, save the full output here as the "after" example.

- **Continuing after an error can expose hidden crashes.** *(Expected: not tested yet)*
  `symtab.get()` panics if a name is missing. Some declarations, such as global records, return an error before they're added to the symbol table. Stopping at the first error hid this. Using one of those names later could now crash the compiler.
  - To test: declare a global record, then use it in a function.

- **Changing an error type affects a lot of code.** *(Seen: in the build errors)*
  Changing the list from `TypeError` to `Diagnostic` broke every place that added to it or returned it. Converting errors as they're added to the list lets the other functions keep using `TypeError` for now.

### Problems in the original compiler

We ran these on `71f366c` (probably the class compiler; check this) and on our last A1 commit, `26f5c44`. **Both gave the same results**, so A1 didn't cause them. They could also be used as "before" examples.

| Input | Result |
|---|---|
| Stray `@` between two functions | **Exits with 0 and ignores the rest of the file**, including a type error in the second function |
| `return (1 +` or a lone `record` at the end of the file | Panics: "Consume called on EOF" (**fixed 3 Dec**, see below) |
| `99999999999999999999` | Panics when reading the number |
| Calling an `int` variable: `x(2)` | Panics in the typechecker |
| Using a field when the record type doesn't exist: `x : Foo`, then `x.a` | Panics in the symbol table |

Possible lesson: **"no errors" doesn't always mean the whole file was checked.** The stray `@` was worse than a crash, because the compiler appeared to succeed.

## 3 Dec 2026: parser recovery and lexer errors

**Status:** `consume()` returns `Eof` instead of panicking. `parse_block` catches statement errors, skips to the end of the statement and adds a `StatementKind::Error`. `parse_program` returns the program together with its errors, so the resolver and typechecker run even after syntax errors. The lexer turns invalid characters into `Token::Error`, and `consume()` reports and skips them; `peek()` is being changed to do the same.

### Possible lessons

- **A crash can become a normal error with one small change.** *(Seen: before and after)*
  `consume()` panicked at the end of the file. The backtrace showed the panic came from `parse_primary`, which calls `consume()` first and then checks what it got. Its last `match` case already returns an error for anything that can't start a value. Making `consume()` return `Token::Eof` was enough: `return (1 +` at the end of a file now gives "Primary Expression not possible! … Found Eof" at 2:16, just after the `+`.
  - Reading the backtrace from the bottom up matched the input token by token: `return`, `(`, `1`, `+`, then the missing value.

- **Consuming a token before checking it can swallow the next function.** *(Seen)*
  With a missing value just before a `}`, `parse_primary` **consumed the `}`** while reporting the error. The block's end was gone, so the next function, `f`, was parsed as statements inside `main`. Its type error was never checked, and two extra syntax errors appeared ("Expected Semicolon" at `f() :`, "Expected RBrace" at the end of the file).

  ```text
  main() : int {
      x : int = (1 +
  }

  f() : int {
      return true
  }
  ```

  The fix is to peek before consuming in `parse_primary`, `expect()`, `expect_id()` and `parse_prim_type()`.

- **An `Error` statement in the middle of a block caused a false "unreachable" error.** *(Seen)*
  After a syntax error in the middle of `main`, the typechecker reported "This statement always returns, so the statements after it are unreachable". The block check treats anything that isn't `Unit` as "always returns", including the new `StatementType::Error`. This is the same kind of bug as the `Void` one on 1 Dec, which shows that **every check on `StatementType` has to be reviewed when a new value is added**. Rust only points out `match`es, not `==` or `!=` comparisons.

- **A recovery loop that doesn't move forward hangs the compiler.** *(Seen: before and after)*
  With a stray `@` between two functions, the compiler **never finishes**. In the original compiler, this file exited with 0. `parse_program` adds the error and `continue`s without skipping anything. If `parse_declaration` fails without consuming a token, it fails on the same token again forever. Every recovery path must consume at least one token or leave the loop.
  - Skipping to the end of a statement wasn't enough: at the top level, a stray `}` made the skip stop without consuming anything, so it looped on the `}`. Adding trace prints to the loop showed "after skip: next=RBrace" repeating at the same position. The fix was to compare `peek_span().start` before and after the skip, and consume one token if it hadn't moved.
  - Afterwards, `main:int {` (missing `()`) followed by `é` and `return 1;` gave 5 errors and no hang. Only two were real mistakes (the missing `()` and the `é`). The others followed from `main : int` being read as a global, plus a stray `;` reported at 1:1 because the lexer gives its end-of-file `;` the span `0..0`.

- **Printing errors isn't the same as failing.** *(Seen)*
  Type errors were printed directly with `render` instead of being added to the shared list. Only the shared list is counted, so with only type errors **the compiler printed them and exited with 0**. Without `--validate`, it would have carried on to code generation. The same file also showed a wrong count: 2 errors printed, "Crashed with 1 errors".

- **One missing `}` at the end of a file gives two errors at the same spot.** *(Seen, may be acceptable)*
  `return (1 +` at the end of the file reports the missing value and "Expected RBrace", both at 2:16. The second is technically right, since the function is never closed, but a user might see it as a repeat.

### Later on 3 Dec: invalid characters and missing values

- **Two parts of the compiler can report the same mistake.** *(Seen: before and after)*
  For `x : int = è`, skipping the bad character reported "Invalid Token", then the parser saw `x : int = ;` and reported a missing value as well. Neither knew about the other. A flag on the parser ("an invalid token was skipped just before the next token") fixed it: `peek()` sets it when it skips a `Token::Error`, `consume()` clears it, and `parse_primary` only reports a missing value when it isn't set. Now `x : int = è` gives one error, and a missing value later in the same file is still reported.
  - The flag had to be set in `peek()`, not `consume()`: `parse_primary` peeks before deciding, and anything `consume()` skipped comes before the token it returns, so it no longer matters.

- **Returning an `Error` node without reporting anything hides mistakes.** *(Seen)*
  The first version of `parse_primary` returned `ExpressionKind::Error` silently. `x : int = + 3` then had no syntax error at all, only a type error about `Error`. Once `Type::Error` matches every type, it would have had no errors and reached code generation.

- **The stray `@` no longer hides the rest of the file.** *(Seen: before and after)*
  Before: exit 0, and `g`'s type error was never checked. Now: "Invalid Token" at the `@`, the type error in `g` and exit 1. There's still an extra "Not a valid Declaration … Found Semicolon", because the lexer adds a `;` after the invalid character and stray `;`s at the top level are reported.

- **`expect()` consuming the wrong token is now the main cause of extra errors.** *(Seen)*
  `x : int =` with the value missing at the end of the line: `parse_primary` correctly leaves `return` alone, but `expect(Semicolon)` then consumes it. The `return 1` is lost, and a false missing-return error appears. `(1 +` before a `}` still swallows the next function the same way, through `expect(RParen)`.

### 4 Dec: secondary labels

- **Secondary labels needed a field in the old error type.** *(Seen)*
  `render` now prints secondary labels with `-` under the primary's `^` line, and a `= help:` line for suggestions. The first label created is "declared as `int` here" for `x : int = true`, pointing at `x : int`. `typecheck_scalar_decl` already had both spans, but `TypeError` could only hold one, so `MismatchedTypes` got an optional `decl_span` that `to_diagnostics` turns into a secondary label. Every other place that creates `MismatchedTypes` sets it to `None`.
  - Not done: "declared here" for assignments like `x = true`, which needs declaration spans in the symbol table. Nothing creates a suggestion yet, and a secondary label on a different line from the primary hasn't been seen in real output.

### 7 Dec: finishing (done by Claude on request)

- **`Type::Error` fix, 13 edits for 21 cases.** *(Seen)* `eq_mod_unknown` accepts `Error` (covers assignment and call arguments), `typecheck_binary`, unary, subscript, `.` and array literals return `Error` early, and the guards, `return`, globals and array dims/initializers accept it. All 23 placement tests give exactly the one real error.
- **Continuing exposed another panic.** *(Seen)* `a = f` (function used as a value) panicked in `unfold_tuple_types`; before, the parser error on the next line hid it. Now it is a normal type mismatch.
- **"Errors reported while parsing this" is a better test than "is the node `Error`".** *(Seen)* `x : int = 3 +` gives `Binary(3, Error)`, not `Error`, so the declaration still demanded a `;`, failed, and was thrown away, so `x` became "undefined". Comparing `self.errors.len()` before and after parsing the initializer fixes both.
- **One error per position.** *(Seen)* A missing `)` at the end of the file gave "Expected an expression", "Expected RParen" and "Expected RBrace" at the same spot. The parser now drops an error at the same position as the previous one (`report()`).
- **A broken last statement isn't "doesn't return".** *(Seen)* `return (1 + 2` with the `)` missing also gave "Function block does not have void as its type!". The function check now accepts `StatementType::Error`.
- Diagnostics are sorted by position, the full path is shown, the end-of-file `;` and `Eof` point just after the code, `parse_primary` says "Expected an expression" with a `help:` for type names and missing values, tests pass (74).

### Still to do

- [x] Get the typechecker to build
- [x] Report both real type errors in one run, with no false ones
- [x] Run the `Void` test
- [x] Run the same test with `continue`
- [x] Show errors with `render`, with `^`s and colour
- [x] Use the full path in errors (they show `eof` instead of `eof.eta`)
- [x] Add type errors to the shared list, so a file with only type errors still stops the compiler
- [x] Skip ahead in `parse_program` before `continue`, so it can't hang
- [x] Give the lexer's end-of-file `;` the span `input_length..input_length` instead of `0..0`
- [x] Skip stray `;`s at the top level instead of reporting them
- [x] Peek before consuming in `parse_primary`
- [x] Peek before consuming in `expect()`, `expect_id()` and `parse_prim_type()`
- [x] Make `Type::Error` match every type, so `Error + 3` doesn't cause a type error
- [x] Make `StatementType::Error` not count as "always returns" in `typecheck_block`
- [x] Get the tests building again
- [ ] Run the global record test and update its label
- [ ] Confirm with the group that `71f366c` is the right "before" version
