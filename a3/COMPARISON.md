# Before and after
Each example compiled with `--opt` and run. **Before** is the class compiler (commit `71f366c`), **after** is ours: the same pipeline plus `cse`. Shown is the optimized WTAC of the program's own functions (the built-in `length` is left out). *Arithmetic instructions* counts unary and binary operations; copies, loads, stores, calls and branches are not counted. Regenerate the outputs with `./a3/run_examples.sh --save`.

| Example | Arithmetic before | Arithmetic after | WTAC total before | WTAC total after | Result (both) |
|---|---|---|---|---|---|
| `01_straight_line` | 8 | 6 | 24 | 22 | 90 (expected 90) |
| `02_if_join` | 11 | 8 | 34 | 31 | 22 (expected 22) |
| `03_kills` | 11 | 11 | 35 | 35 | 20 (expected 20) |
| `04_loop` | 8 | 7 | 32 | 31 | 265 (expected 265) |
| `05_calls_globals` | 12 | 10 | 42 | 42 | 33 (expected 33) |

## `01_straight_line`

```text
// EXPECT: 90
// Inside one block: a * b is computed three times, once written as b * a.
// The parameters are unknown inside f, so constant propagation cannot fold them.
f(a : int, b : int) : int {
    x : int = a * b + 1
    y : int = b * a + 2
    z : int = a * b - 3
    return x + y + z
}

main() : int {
    return f(5, 6)
}
```

**Before**

```text
f(a.0 : i64, b.1 : i64) -> i64 {
        block func_exit: {
                tmp.2 : i64 = a.0 * b.1
                tmp.3 : i64 = tmp.2 + 1:i64
                tmp.4 : i64 = b.1 * a.0
                tmp.5 : i64 = tmp.4 + 2:i64
                tmp.6 : i64 = a.0 * b.1
                tmp.7 : i64 = tmp.6 - 3:i64
                tmp.8 : i64 = tmp.3 + tmp.5
                tmp.9 : i64 = tmp.8 + tmp.7
                br func_exit
        }
        __stack_pointer : i32 = __stack_pointer
        return tmp.9
}
main() -> i64 {
        block func_exit: {
                tmp.10 : i32 = __stack_pointer
                __stack_pointer : i32 = __stack_pointer
                tmp.12 : i64 = f(5:i64, 6:i64)
                br func_exit
        }
        __stack_pointer : i32 = tmp.10
        return tmp.12
}

arithmetic instructions: 8
wtac instructions after optimization (incl. length): 24
result: 90 (expected 90, ok)
```

**After**

```text
f(a.0 : i64, b.1 : i64) -> i64 {
        block func_exit: {
                tmp.cse.0 : i64 = a.0 * b.1
                tmp.3 : i64 = tmp.cse.0 + 1:i64
                tmp.5 : i64 = tmp.cse.0 + 2:i64
                tmp.7 : i64 = tmp.cse.0 - 3:i64
                tmp.8 : i64 = tmp.3 + tmp.5
                tmp.9 : i64 = tmp.8 + tmp.7
                br func_exit
        }
        __stack_pointer : i32 = __stack_pointer
        return tmp.9
}
main() -> i64 {
        block func_exit: {
                tmp.10 : i32 = __stack_pointer
                __stack_pointer : i32 = __stack_pointer
                tmp.12 : i64 = f(5:i64, 6:i64)
                br func_exit
        }
        __stack_pointer : i32 = tmp.10
        return tmp.12
}

arithmetic instructions: 6
wtac instructions after optimization (incl. length): 22
result: 90 (expected 90, ok)
```

## `02_if_join`

```text
// EXPECT: 22
// Across blocks: a + b is computed before the if, so it is available in both
// branches and after the join. a * b is computed in *both* branches, so it is
// available after the join too (the intersection keeps it).
f(a : int, b : int, c : int) : int {
    s : int = a + b
    r : int = 0
    if (c > 0) {
        r = a * b + (a + b)
    } else {
        r = a * b - (a + b)
    }
    return r + (a + b) + a * b
}

main() : int {
    return f(2, 3, 1)
}
```

**Before**

```text
f(a.0 : i64, b.1 : i64, c.2 : i64) -> i64 {
        block func_exit: {
                block if_end.12: {
                        block if_else.12: {
                                tmp.3 : i32 = c.2 > 0:i64
                                br_if tmp.3 if_else.12
                                tmp.8 : i64 = a.0 * b.1
                                tmp.9 : i64 = a.0 + b.1
                                tmp.10 : i64 = tmp.8 - tmp.9
                                r.4 : i64 = tmp.10
                                br if_end.12
                        }
                        tmp.4 : i64 = a.0 * b.1
                        tmp.5 : i64 = a.0 + b.1
                        tmp.6 : i64 = tmp.4 + tmp.5
                        r.4 : i64 = tmp.6
                        br if_end.12
                }
                tmp.13 : i64 = a.0 + b.1
                tmp.14 : i64 = r.4 + tmp.13
                tmp.15 : i64 = a.0 * b.1
                tmp.16 : i64 = tmp.14 + tmp.15
                br func_exit
        }
        __stack_pointer : i32 = __stack_pointer
        return tmp.16
}
main() -> i64 {
        block func_exit: {
                tmp.17 : i32 = __stack_pointer
                __stack_pointer : i32 = __stack_pointer
                tmp.19 : i64 = f(2:i64, 3:i64, 1:i64)
                br func_exit
        }
        __stack_pointer : i32 = tmp.17
        return tmp.19
}

arithmetic instructions: 11
wtac instructions after optimization (incl. length): 34
result: 22 (expected 22, ok)
```

**After**

```text
f(a.0 : i64, b.1 : i64, c.2 : i64) -> i64 {
        block func_exit: {
                tmp.cse.0 : i64 = a.0 + b.1
                block if_end.12: {
                        block if_else.12: {
                                tmp.3 : i32 = c.2 > 0:i64
                                br_if tmp.3 if_else.12
                                tmp.cse.1 : i64 = a.0 * b.1
                                tmp.10 : i64 = tmp.cse.1 - tmp.cse.0
                                r.4 : i64 = tmp.10
                                br if_end.12
                        }
                        tmp.cse.1 : i64 = a.0 * b.1
                        tmp.6 : i64 = tmp.cse.1 + tmp.cse.0
                        r.4 : i64 = tmp.6
                        br if_end.12
                }
                tmp.14 : i64 = r.4 + tmp.cse.0
                tmp.16 : i64 = tmp.14 + tmp.cse.1
                br func_exit
        }
        __stack_pointer : i32 = __stack_pointer
        return tmp.16
}
main() -> i64 {
        block func_exit: {
                tmp.17 : i32 = __stack_pointer
                __stack_pointer : i32 = __stack_pointer
                tmp.19 : i64 = f(2:i64, 3:i64, 1:i64)
                br func_exit
        }
        __stack_pointer : i32 = tmp.17
        return tmp.19
}

arithmetic instructions: 8
wtac instructions after optimization (incl. length): 31
result: 22 (expected 22, ok)
```

## `03_kills`

```text
// EXPECT: 20
// What must NOT be eliminated, and one case that still is.
// - a is reassigned in the else branch, so a + b is not available after the
//   join (one path kills it) and must be computed again.
// - x = x + 1 computes x + 1 and then changes x, so x + 1 is not available
//   afterwards.
// - t holds a * b, then t is overwritten. The operands did not change, so the
//   second a * b is still redundant: the temporary keeps the value, not t.
//   The class compiler gets the same count here another way: the first
//   a * b is dead (t is overwritten), so dead code elimination removes it.
// Expected: no fewer instructions than before, and the same result.
f(a : int, b : int, c : int) : int {
    s : int = a + b
    if (c > 0) {
        s = s + 1
    } else {
        a = a + 10
    }
    u : int = a + b
    x : int = c
    x = x + 1
    v : int = x + 1
    t : int = a * b
    t = 0
    w : int = a * b
    return s + u + v + t + w
}

main() : int {
    return f(2, 3, 1)
}
```

**Before**

```text
f(a.0 : i64, b.1 : i64, c.2 : i64) -> i64 {
        block func_exit: {
                tmp.2 : i64 = a.0 + b.1
                s.3 : i64 = tmp.2
                block if_end.8: {
                        block if_else.8: {
                                tmp.3 : i32 = c.2 > 0:i64
                                br_if tmp.3 if_else.8
                                tmp.6 : i64 = a.0 + 10:i64
                                a.0 : i64 = tmp.6
                                br if_end.8
                        }
                        tmp.4 : i64 = tmp.2 + 1:i64
                        s.3 : i64 = tmp.4
                        br if_end.8
                }
                tmp.9 : i64 = a.0 + b.1
                tmp.10 : i64 = c.2 + 1:i64
                tmp.12 : i64 = tmp.10 + 1:i64
                tmp.15 : i64 = a.0 * b.1
                tmp.16 : i64 = s.3 + tmp.9
                tmp.17 : i64 = tmp.16 + tmp.12
                tmp.19 : i64 = tmp.17 + tmp.15
                br func_exit
        }
        __stack_pointer : i32 = __stack_pointer
        return tmp.19
}
main() -> i64 {
        block func_exit: {
                tmp.20 : i32 = __stack_pointer
                __stack_pointer : i32 = __stack_pointer
                tmp.22 : i64 = f(2:i64, 3:i64, 1:i64)
                br func_exit
        }
        __stack_pointer : i32 = tmp.20
        return tmp.22
}

arithmetic instructions: 11
wtac instructions after optimization (incl. length): 35
result: 20 (expected 20, ok)
```

**After**

```text
f(a.0 : i64, b.1 : i64, c.2 : i64) -> i64 {
        block func_exit: {
                tmp.2 : i64 = a.0 + b.1
                s.3 : i64 = tmp.2
                block if_end.8: {
                        block if_else.8: {
                                tmp.3 : i32 = c.2 > 0:i64
                                br_if tmp.3 if_else.8
                                tmp.6 : i64 = a.0 + 10:i64
                                a.0 : i64 = tmp.6
                                br if_end.8
                        }
                        tmp.4 : i64 = tmp.2 + 1:i64
                        s.3 : i64 = tmp.4
                        br if_end.8
                }
                tmp.9 : i64 = a.0 + b.1
                tmp.10 : i64 = c.2 + 1:i64
                tmp.12 : i64 = tmp.10 + 1:i64
                tmp.cse.0 : i64 = a.0 * b.1
                tmp.16 : i64 = s.3 + tmp.9
                tmp.17 : i64 = tmp.16 + tmp.12
                tmp.19 : i64 = tmp.17 + tmp.cse.0
                br func_exit
        }
        __stack_pointer : i32 = __stack_pointer
        return tmp.19
}
main() -> i64 {
        block func_exit: {
                tmp.20 : i32 = __stack_pointer
                __stack_pointer : i32 = __stack_pointer
                tmp.22 : i64 = f(2:i64, 3:i64, 1:i64)
                br func_exit
        }
        __stack_pointer : i32 = tmp.20
        return tmp.22
}

arithmetic instructions: 11
wtac instructions after optimization (incl. length): 35
result: 20 (expected 20, ok)
```

## `04_loop`

```text
// EXPECT: 265
// a * b is computed before the loop and again inside it. Neither a nor b
// changes in the loop, so the in-loop computation is redundant on both edges
// into the loop header (entry and back edge) and is removed: one
// multiplication less per iteration.
// i + 1 is not: i changes every iteration.
f(a : int, b : int, n : int) : int {
    base : int = a * b
    s : int = 0
    i : int = 0
    while (i < n) {
        s = s + a * b + i
        i = i + 1
    }
    return s + base
}

main() : int {
    return f(4, 5, 10)
}
```

**Before**

```text
f(a.0 : i64, b.1 : i64, n.2 : i64) -> i64 {
        block func_exit: {
                tmp.2 : i64 = a.0 * b.1
                s.4 : i64 = 0:i64
                i.5 : i64 = 0:i64
                block while_end.10: {
                        loop while_loop.10: {
                                tmp.3 : i32 = i.5 < n.2
                                tmp.11 : i32 = ! tmp.3
                                br_if tmp.11 while_end.10
                                tmp.4 : i64 = a.0 * b.1
                                tmp.5 : i64 = s.4 + tmp.4
                                tmp.6 : i64 = tmp.5 + i.5
                                s.4 : i64 = tmp.6
                                tmp.8 : i64 = i.5 + 1:i64
                                i.5 : i64 = tmp.8
                                br while_loop.10
                        }
                }
                tmp.12 : i64 = s.4 + tmp.2
                br func_exit
        }
        __stack_pointer : i32 = __stack_pointer
        return tmp.12
}
main() -> i64 {
        block func_exit: {
                tmp.13 : i32 = __stack_pointer
                __stack_pointer : i32 = __stack_pointer
                tmp.15 : i64 = f(4:i64, 5:i64, 10:i64)
                br func_exit
        }
        __stack_pointer : i32 = tmp.13
        return tmp.15
}

arithmetic instructions: 8
wtac instructions after optimization (incl. length): 32
result: 265 (expected 265, ok)
```

**After**

```text
f(a.0 : i64, b.1 : i64, n.2 : i64) -> i64 {
        block func_exit: {
                tmp.cse.0 : i64 = a.0 * b.1
                s.4 : i64 = 0:i64
                i.5 : i64 = 0:i64
                block while_end.10: {
                        loop while_loop.10: {
                                tmp.3 : i32 = i.5 < n.2
                                tmp.11 : i32 = ! tmp.3
                                br_if tmp.11 while_end.10
                                tmp.5 : i64 = s.4 + tmp.cse.0
                                tmp.6 : i64 = tmp.5 + i.5
                                s.4 : i64 = tmp.6
                                tmp.8 : i64 = i.5 + 1:i64
                                i.5 : i64 = tmp.8
                                br while_loop.10
                        }
                }
                tmp.12 : i64 = s.4 + tmp.cse.0
                br func_exit
        }
        __stack_pointer : i32 = __stack_pointer
        return tmp.12
}
main() -> i64 {
        block func_exit: {
                tmp.13 : i32 = __stack_pointer
                __stack_pointer : i32 = __stack_pointer
                tmp.15 : i64 = f(4:i64, 5:i64, 10:i64)
                br func_exit
        }
        __stack_pointer : i32 = tmp.13
        return tmp.15
}

arithmetic instructions: 7
wtac instructions after optimization (incl. length): 31
result: 265 (expected 265, ok)
```

## `05_calls_globals`

```text
// EXPECT: 33
// A call may write any global. g * k uses the global g, so it is killed at the
// call to bump() and must be computed again afterwards. a * k uses only locals
// and survives the call. g is set inside set_g, so nothing in f knows its value
// and copy propagation cannot replace it.
g : int = 0

set_g(v : int) : int {
    g = v
    return 0
}

bump() : int {
    g = g + 1
    return 0
}

f(a : int, k : int) : int {
    r0 : int = set_g(a)
    p : int = g * k
    q : int = a * k
    p1 : int = g * k
    r : int = bump()
    p2 : int = g * k
    q2 : int = a * k
    return p + q + p1 + r0 + r + p2 + q2
}

main() : int {
    return f(2, 3)
}
```

**Before**

```text
global g: i64 = 0:i64
set_g(v.0 : i64) -> i64 {
        block func_exit: {
                g : i64 = v.0
                br func_exit
        }
        __stack_pointer : i32 = __stack_pointer
        return 0:i64
}
bump() -> i64 {
        block func_exit: {
                tmp.5 : i64 = g + 1:i64
                g : i64 = tmp.5
                br func_exit
        }
        __stack_pointer : i32 = __stack_pointer
        return 0:i64
}
f(a.1 : i64, k.2 : i64) -> i64 {
        block func_exit: {
                tmp.7 : i32 = __stack_pointer
                __stack_pointer : i32 = __stack_pointer
                tmp.9 : i64 = set_g(a.1)
                tmp.10 : i64 = g * k.2
                tmp.11 : i64 = a.1 * k.2
                tmp.12 : i64 = g * k.2
                tmp.13 : i64 = bump()
                tmp.14 : i64 = g * k.2
                tmp.15 : i64 = a.1 * k.2
                tmp.16 : i64 = tmp.10 + tmp.11
                tmp.17 : i64 = tmp.16 + tmp.12
                tmp.18 : i64 = tmp.17 + tmp.9
                tmp.19 : i64 = tmp.18 + tmp.13
                tmp.20 : i64 = tmp.19 + tmp.14
                tmp.21 : i64 = tmp.20 + tmp.15
                br func_exit
        }
        __stack_pointer : i32 = tmp.7
        return tmp.21
}
main() -> i64 {
        block func_exit: {
                tmp.22 : i32 = __stack_pointer
                __stack_pointer : i32 = __stack_pointer
                tmp.24 : i64 = f(2:i64, 3:i64)
                br func_exit
        }
        __stack_pointer : i32 = tmp.22
        return tmp.24
}

arithmetic instructions: 12
wtac instructions after optimization (incl. length): 42
result: 33 (expected 33, ok)
```

**After**

```text
global g: i64 = 0:i64
set_g(v.0 : i64) -> i64 {
        block func_exit: {
                g : i64 = v.0
                br func_exit
        }
        __stack_pointer : i32 = __stack_pointer
        return 0:i64
}
bump() -> i64 {
        block func_exit: {
                tmp.5 : i64 = g + 1:i64
                g : i64 = tmp.5
                br func_exit
        }
        __stack_pointer : i32 = __stack_pointer
        return 0:i64
}
f(a.1 : i64, k.2 : i64) -> i64 {
        block func_exit: {
                tmp.7 : i32 = __stack_pointer
                __stack_pointer : i32 = __stack_pointer
                tmp.9 : i64 = set_g(a.1)
                tmp.cse.1 : i64 = g * k.2
                tmp.10 : i64 = tmp.cse.1
                tmp.cse.0 : i64 = a.1 * k.2
                tmp.12 : i64 = tmp.cse.1
                tmp.13 : i64 = bump()
                tmp.cse.1 : i64 = g * k.2
                tmp.16 : i64 = tmp.10 + tmp.cse.0
                tmp.17 : i64 = tmp.16 + tmp.12
                tmp.18 : i64 = tmp.17 + tmp.9
                tmp.19 : i64 = tmp.18 + tmp.13
                tmp.20 : i64 = tmp.19 + tmp.cse.1
                tmp.21 : i64 = tmp.20 + tmp.cse.0
                br func_exit
        }
        __stack_pointer : i32 = tmp.7
        return tmp.21
}
main() -> i64 {
        block func_exit: {
                tmp.22 : i32 = __stack_pointer
                __stack_pointer : i32 = __stack_pointer
                tmp.24 : i64 = f(2:i64, 3:i64)
                br func_exit
        }
        __stack_pointer : i32 = tmp.22
        return tmp.24
}

arithmetic instructions: 10
wtac instructions after optimization (incl. length): 42
result: 33 (expected 33, ok)
```

