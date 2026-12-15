#!/usr/bin/env bash
# Compiles and runs the A3 example programs with the optimizer on (--opt).
#
#   ./a3/run_examples.sh            our compiler ("after") on every example
#   ./a3/run_examples.sh --before   also build the class compiler (commit 71f366c,
#                                   or a3/class_compiler/) and run it too
#   ./a3/run_examples.sh --save     like --before, and write the outputs to a3/outputs/
#
# For each program it prints the optimized WTAC of the user's functions, the
# number of arithmetic instructions in it (unary and binary operations), the
# total WTAC instruction count, and the result of running it, which is checked
# against the program's `// EXPECT:` line.
set -u
cd "$(dirname "$0")/.."
ROOT=$(pwd)
BEFORE_COMMIT=71f366c
BEFORE_DIR="$ROOT/target/a3-before"
WORK="$ROOT/target/a3-work"

cargo build -q -p rwetac -p runtime || exit 1
AFTER="$ROOT/target/debug/rwetac"
RUNTIME="$ROOT/target/debug/runtime"

want_before=0; save=0
case "${1:-}" in
    --before) want_before=1 ;;
    --save)   want_before=1; save=1 ;;
esac

if [ $want_before = 1 ]; then
    CLASS_SRC="$ROOT/a3/class_compiler"
    if [ -d "$CLASS_SRC" ]; then
        # The handed-in zip ships the class compiler's source here
        BEFORE_DIR="$CLASS_SRC"
    fi
    if [ ! -x "$BEFORE_DIR/target/debug/rwetac" ]; then
        if [ ! -d "$CLASS_SRC" ]; then
            # In the git repo: take the class compiler from its commit
            if ! git cat-file -e "$BEFORE_COMMIT" 2>/dev/null; then
                echo "Can't find the class compiler: no a3/class_compiler/ and no git commit $BEFORE_COMMIT."
                echo "See the saved outputs in a3/outputs/before/ or a3/COMPARISON.md."
                exit 1
            fi
            rm -rf "$BEFORE_DIR" && mkdir -p "$BEFORE_DIR"
            git archive "$BEFORE_COMMIT" | tar -x -C "$BEFORE_DIR"
        fi
        echo "Building the class compiler in $BEFORE_DIR ..."
        (cd "$BEFORE_DIR" && cargo build -q -p rwetac) || exit 1
    fi
    BEFORE="$BEFORE_DIR/target/debug/rwetac"
fi

# Arithmetic instructions: `x : t = a op b` and `x : t = op a`. Copies, loads,
# stores, calls and branches are not counted.
count_arith() {
    grep -cE ': i(32|64) = (\S+ (\+|-|\*|/|%|<|<=|>|>=|==|!=|&|\|) \S+|(!|-)\s*\S+)$' "$1"
}

run() {  # run <compiler> <label> <file>: optimized WTAC, counts and result
    local name dir wtac
    name=$(basename "$3" .eta)
    dir="$WORK/$2/$name"
    rm -rf "$dir" && mkdir -p "$dir"
    cp "$3" "$dir/"
    (cd "$dir" && RUST_BACKTRACE=0 timeout 20 "$1" --opt --dump --count "$name.eta" > count.txt 2>&1) \
        || { echo "compile failed:"; cat "$dir/count.txt"; return; }
    wtac="$dir/${name}_debug/${name}_opt.debug.wtac"
    # The user's functions only: `length` is built in and the same for both.
    awk '/^length\(/{skip=1} !skip{print} skip&&/^}/{skip=0}' "$wtac" > "$dir/user.wtac"
    cat "$dir/user.wtac"
    echo
    echo "arithmetic instructions: $(count_arith "$dir/user.wtac")"
    echo "wtac instructions after optimization (incl. length): $(awk '/after/{a=1} a&&/TOTAL/{print $2}' "$dir/count.txt")"
    local result expect
    result=$("$RUNTIME" "$dir/$name.wat" 2>&1 | sed -n 's/^Result : \[I64(\(-\?[0-9]*\))\]$/\1/p')
    expect=$(sed -n '1s#^// EXPECT: ##p' "$3")
    if [ "$result" = "$expect" ]; then
        echo "result: $result (expected $expect, ok)"
    else
        echo "result: ${result:-none} (expected $expect, WRONG)"
    fi
}

[ $save = 1 ] && mkdir -p a3/outputs/before a3/outputs/after

for f in a3/examples/*.eta; do
    name=$(basename "$f" .eta)
    if [ $save = 1 ]; then
        run "$BEFORE" before "$f" > "a3/outputs/before/$name.txt"
        run "$AFTER"  after  "$f" > "a3/outputs/after/$name.txt"
        echo "saved $name"
        continue
    fi
    echo "==================== $name.eta"
    if [ $want_before = 1 ]; then
        echo "---------- before (class compiler)"
        run "$BEFORE" before "$f"
        echo "---------- after (our compiler)"
    fi
    run "$AFTER" after "$f"
done
