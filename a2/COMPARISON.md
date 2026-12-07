# Before and after
Each example run with `--validate`. **Before** is the class compiler (commit `71f366c`), **after** is ours. Regenerate with `./a2/run_examples.sh --save`.

## `01_two_type_errors`

```text
// Two independent type errors in one function.
// Before: only the first is reported. After: both, each with a "declared here" label.
main() : int {
    x : int = true
    y : bool = 5
    return 1
}
```

**Before**

```text
Error: Typechecking failed: Type Error at 4:15.  Initializer has wrong type. Found bool
[exit code 1]
```

**After**

```text
error: Initializer has wrong type. Found bool
 --> 01_two_type_errors.eta:4:15
  |
4 |     x : int = true
  |               ^^^^ expected `int`
  |     ------- declared as `int` here
error: Initializer has wrong type. Found int
 --> 01_two_type_errors.eta:5:16
  |
5 |     y : bool = 5
  |                ^ expected `bool`
  |     -------- declared as `bool` here
Error: Crashed with 2 errors
[exit code 1]
```

## `02_errors_in_two_functions`

```text
// A syntax error in one function and a type error in another.
// Before: the parser stops at the first error, so f is never checked.
main() : int {
    x : int = 3 +
    return x
}

f() : bool {
    return 1
}
```

**Before**

```text
Error: Parsing failed at 5:5. Unexpected Token Return! Message: Primary Expression not possible!

[exit code 1]
```

**After**

```text
error: Expected an expression
 --> 02_errors_in_two_functions.eta:5:5
  |
5 |     return x
  |     ^^^^^^ found Return
error: One Return type does not match with the return statement. Found [Int]. Expected [Bool]
 --> 02_errors_in_two_functions.eta:9:5
  |
9 |     return 1
  |     ^^^^^^ 
Error: Crashed with 2 errors
[exit code 1]
```

## `03_stray_character`

```text
// A stray character between two functions.
// Before: the parser stops at `@` without an error, exits 0 and ignores g.
main() : int {
    return 1
}
@
g() : int {
    return true
}
```

**Before**

```text
[exit code 0]
```

**After**

```text
error: Invalid Token
 --> 03_stray_character.eta:6:1
  |
6 | @
  | ^ Not part of any token
error: One Return type does not match with the return statement. Found [Bool]. Expected [Int]
 --> 03_stray_character.eta:8:5
  |
8 |     return true
  |     ^^^^^^ 
Error: Crashed with 2 errors
[exit code 1]
```

## `04_unclosed_paren_at_eof`

```text
// The file ends in the middle of an expression.
// Before: the compiler panics ("Consume called on EOF").
main() : int {
    return (1 +
```

**Before**

```text
thread 'main' (39229) panicked at rwetac/src/parser.rs:118:21:
Consume called on EOF
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
[exit code 101]
```

**After**

```text
error: Expected an expression
 --> 04_unclosed_paren_at_eof.eta:4:16
  |
4 |     return (1 +
  |                ^ found Eof
Error: Crashed with 1 errors
[exit code 1]
```

## `05_number_too_big`

```text
// A number too big for an int.
// Before: the lexer panics while reading it.
main() : int {
    x : int = 99999999999999999999
    y : int = x + true
    return x
}
```

**Before**

```text
thread 'main' (39237) panicked at rwetac/src/token.rs:47:56:
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: PosOverflow }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
[exit code 101]
```

**After**

```text
error: Invalid Token
 --> 05_number_too_big.eta:4:15
  |
4 |     x : int = 99999999999999999999
  |               ^^^^^^^^^^^^^^^^^^^^ Not part of any token
error: Binary Operation with invalid Type! e1 : int e2 : bool
 --> 05_number_too_big.eta:5:15
  |
5 |     y : int = x + true
  |               ^ 
Error: Crashed with 2 errors
[exit code 1]
```

## `06_call_a_variable`

```text
// Calling something that is not a function.
// Before: the typechecker panics.
main() : int {
    x : int = 2
    y : int = x(2)
    return y
}
```

**Before**

```text
thread 'main' (39245) panicked at rwetac/src/typecheck.rs:903:18:
Function has non-function Type!
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
[exit code 101]
```

**After**

```text
error: Function call with a non function token
 --> 06_call_a_variable.eta:5:15
  |
5 |     y : int = x(2)
  |               ^^^^ 
Error: Crashed with 1 errors
[exit code 1]
```

## `07_type_used_as_value`

```text
// A type name written where a value is expected.
// After: the error comes with a suggestion.
main() : int {
    flag : bool = bool
    n : int = 3 *
    return n
}
```

**Before**

```text
Error: Parsing failed at 4:19. Unexpected Token TBool! Message: Primary Expression not possible!

[exit code 1]
```

**After**

```text
error: Expected an expression
 --> 07_type_used_as_value.eta:4:19
  |
4 |     flag : bool = bool
  |                   ^^^^ found TBool
  = help: this is a type, not a value; write a value such as `0` or `true`
error: Expected an expression
 --> 07_type_used_as_value.eta:6:5
  |
6 |     return n
  |     ^^^^^^ found Return
Error: Crashed with 2 errors
[exit code 1]
```

## `08_no_cascade`

```text
// One invalid character inside an expression.
// The broken value gets the Error type, so the code that uses it
// (+, ==, if, the call) does not produce follow-up errors.
// Only the real mistake on the last line is reported as well.
inc(n : int) : int {
    return n + 1
}

main() : int {
    x : int = (è) + 3
    if x == (è) {
        x = inc((è))
    }
    b : bool = x
    return x
}
```

**Before**

```text
thread 'main' (39261) panicked at rwetac/src/parser.rs:118:21:
Consume called on EOF
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
[exit code 101]
```

**After**

```text
error: Invalid Token
  --> 08_no_cascade.eta:10:16
   |
10 |     x : int = (è) + 3
   |                ^^ Not part of any token
error: Invalid Token
  --> 08_no_cascade.eta:11:14
   |
11 |     if x == (è) {
   |              ^^ Not part of any token
error: Invalid Token
  --> 08_no_cascade.eta:12:18
   |
12 |         x = inc((è))
   |                  ^^ Not part of any token
error: Initializer has wrong type. Found int
  --> 08_no_cascade.eta:14:16
   |
14 |     b : bool = x
   |                ^ expected `bool`
   |     -------- declared as `bool` here
Error: Crashed with 4 errors
[exit code 1]
```

## `09_function_used_as_value`

```text
// Forgetting the parentheses of a call.
// Before: the typechecker panics ("Cant unfold Function Type").
f(x : int) : int {
    return x
}

main() : int {
    a : int = 0
    a = f
    return a
}
```

**Before**

```text
thread 'main' (39269) panicked at rwetac/src/typecheck.rs:354:41:
Internal Error: Cant unfold Function Type
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
[exit code 101]
```

**After**

```text
error: Types of LHS and RHS are mismatched. LHS: [Int] RHS: [FunType { param_types: [Int], ret_type: [Int] }]
 --> 09_function_used_as_value.eta:9:5
  |
9 |     a = f
  |     ^^^^^ 
Error: Crashed with 1 errors
[exit code 1]
```

## `10_many_kinds`

```text
// Several different mistakes in one file, reported in source order:
// a wrong guard, a missing value, a wrong return type and a missing `)`.
main() : int {
    i : int = 0
    while i {
        i = i + 1
    }
    j : int =
    return i
}

g() : bool {
    return 1 + 2
}

h() : int {
    return (1 + 2
}
```

**Before**

```text
Error: Parsing failed at 9:5. Unexpected Token Return! Message: Primary Expression not possible!

[exit code 1]
```

**After**

```text
error: Guard of While has to have Type bool. Found int
 --> 10_many_kinds.eta:5:11
  |
5 |     while i {
  |           ^ expected `bool`
error: Expected an expression
 --> 10_many_kinds.eta:9:5
  |
9 |     return i
  |     ^^^^^^ found Return
error: One Return type does not match with the return statement. Found [Int]. Expected [Bool]
  --> 10_many_kinds.eta:13:5
   |
13 |     return 1 + 2
   |     ^^^^^^ 
error: Expected RParen. Note the line break here was turned into a statement separator, so this `;` is not in the source. If this line was meant to continue the previous one, end the previous line with the operator or comma
  --> 10_many_kinds.eta:17:18
   |
17 |     return (1 + 2
   |                  ^ found Semicolon
Error: Crashed with 4 errors
[exit code 1]
```
