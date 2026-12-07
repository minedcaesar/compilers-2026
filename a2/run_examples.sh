#!/usr/bin/env bash
# Runs the A2 example programs through the compiler and shows the errors.
#
#   ./a2/run_examples.sh            run our compiler ("after") on every example
#   ./a2/run_examples.sh --before   also build the class compiler (a2/class_compiler/,
#                                   or commit 71f366c in the git repo) and run it too
#   ./a2/run_examples.sh --save     like --before, and write the outputs to a2/outputs/
#
# Colour is only used when the output is a terminal, so saved files are plain text.
set -u
cd "$(dirname "$0")/.."
ROOT=$(pwd)
BEFORE_COMMIT=71f366c
BEFORE_DIR="$ROOT/target/a2-before"

cargo build -q -p rwetac || exit 1
AFTER="$ROOT/target/debug/rwetac"

want_before=0; save=0
case "${1:-}" in
    --before) want_before=1 ;;
    --save)   want_before=1; save=1 ;;
esac

if [ $want_before = 1 ]; then
    CLASS_SRC="$ROOT/a2/class_compiler"
    if [ -d "$CLASS_SRC" ]; then
        # The handed-in zip ships the class compiler's source here
        BEFORE_DIR="$CLASS_SRC"
    fi
    if [ ! -x "$BEFORE_DIR/target/debug/rwetac" ]; then
        if [ ! -d "$CLASS_SRC" ]; then
            # In the git repo: take the class compiler from its commit
            if ! git cat-file -e "$BEFORE_COMMIT" 2>/dev/null; then
                echo "Can't find the class compiler: no a2/class_compiler/ and no git commit $BEFORE_COMMIT."
                echo "See the saved outputs in a2/outputs/before/ or a2/COMPARISON.md."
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

run() {  # run <compiler> <file>: prints the output and the exit code
    (cd a2/examples && RUST_BACKTRACE=0 timeout 10 "$1" --validate "$2" 2>&1)
    echo "[exit code $?]"
}

[ $save = 1 ] && mkdir -p a2/outputs/before a2/outputs/after

for f in a2/examples/*.eta; do
    name=$(basename "$f" .eta)
    file=$(basename "$f")
    if [ $save = 1 ]; then
        run "$BEFORE" "$file" > "a2/outputs/before/$name.txt"
        run "$AFTER"  "$file" > "a2/outputs/after/$name.txt"
        echo "saved $name"
        continue
    fi
    echo "==================== $file"
    if [ $want_before = 1 ]; then
        echo "---------- before (class compiler)"
        run "$BEFORE" "$file"
        echo "---------- after (our compiler)"
    fi
    run "$AFTER" "$file"
done
