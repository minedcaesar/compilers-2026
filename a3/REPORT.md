# Assignment 3: Available expressions and CSE

**Group: 005** _<Gaspare Francesco Luigi Fanara, Giorge Ribic, Federico Daprà>_

## Solution

Available expressions is a forward must analysis on the existing generic solver. CSE is a new pass, `cse`, that uses its results. It runs in the default `--opt` pipeline, before copy propagation and dead code elimination, which clean up the copies it leaves behind.

| File | Change |
|---|---|
| `opt/expressions.rs` (new) | **The analysis.** A fact is a set of `Expression`s: a `Unary`/`Binary` instruction without its destination, keeping the result type. Expressions with a memory operand are not tracked, because a store kills nothing. Meet is intersection. Transfer: a call kills every expression that uses a global; then the instruction's expression is added; then every expression that uses the defined variable is removed, so `x = x + 1` does not make `x + 1` available. The entry starts empty and every other block starts with all expressions of the function, so loops keep what their back edge does not kill. Commutative operators (`+ * && \|\| == !=`) store their operands in a fixed order, so `a + b` and `b + a` are one fact. |
| `opt/cse.rs` (new) | **The transformation, in three phases.** (1) An instruction is redundant if its expression is in the facts just before it. (2) Each redundant expression gets one fresh temporary `tmp.cse.N`. (3) Every redundant instruction becomes `x = tmp`; every other computation of that expression becomes `tmp = a op b; x = tmp`. The temp is written only by computations of its expression, so it holds the right value on every path. This replaces the textbook backward search for the reaching computations with a simpler rule, at the cost of copies that copy propagation and DCE remove. |
| `opt/cfg.rs` | `Cfg::new_locals`: locals that passes create. CSE's temps are recorded here. |
| `opt/optimizer.rs` | The `Cse` arm of `run_pass`; `optimize_function` declares `new_locals` in the function. |
| `setting.rs`, `opt/mod.rs` | `Pass::Cse` (`--passes cse`), `--facts available`, module registration. |
| `wtac/wtac_ast.rs` | `Hash`/`Eq` on the operators (expressions in a `HashSet`); `Ord` on `Value`/`WType` (operand order). |

## Examples (`a3/examples/`)

`./a3/run_examples.sh --save` builds the class compiler (`71f366c`), compiles each program with `--opt` with both compilers, runs it and checks the `// EXPECT:` result. `COMPARISON.md` has the full output. Arithmetic instructions in the optimized code, before → after: `01` straight line with `b * a`: 8 → 6. `02` if/else join: 11 → 8 (`a * b` in both branches is available after the join). `03` kills (reassignment in one branch, `x = x + 1`): 11 → 11, as it must be. `04` loop: 8 → 7, i.e. one multiplication less **per iteration**. `05` calls and globals: 12 → 10; `g * k` is recomputed after the call, `a * k` is reused across it. All results are unchanged. The compiler's 74 tests and the 65 runtime tests (which run every program with and without optimization) pass with CSE in the pipeline.

## Lessons learned

- **The other passes change what CSE sees.** Our first `05` meant to show a kill at a call, but copy propagation turned `g * k` into `a * k` first, and store-to-load forwarding turned `arr[0]` into `a`. Constant propagation folds any example with constant inputs. A test for one pass has to be written against the whole pipeline: we used parameters and a global set in another function.
- **CSE alone makes code longer.** Each rewrite adds a copy. It only pays off together with copy propagation and DCE, and in `03` DCE had already removed the same work.
- **Static counts hide the loop gain.** `04` saves one instruction in the code but ten multiplications at run time.
- **Code that never made new variables assumed it never would.** `Cfg::new` ignored the function's locals, and the optimizer returned the original list, so CSE's temps were undeclared and the `.wat` invalid. Temp names also need a counter that survives fixpoint rounds, and a fixed numbering order: a `HashSet` iterates in a different order on every run.
- **Instruction ids carry meaning.** An id is `block * 1000 + index`, and the dominator analysis reads the block back out of it. Inserting an instruction means renumbering the block.
