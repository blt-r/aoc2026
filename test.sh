#!/bin/sh
set -euo pipefail

red=$(echo -ne "\033[31m")
grn=$(echo -ne "\033[32m")
yel=$(echo -ne "\033[33m")
rst=$(echo -ne "\033[0m")

echo + cargo build --release
cargo build --release

for answer in answers/* ; do
    puzzle=$(basename $answer)
    program="./target/release/$puzzle"
    expected=$(cat $answer)
    received=$($program)
    if [ "$expected" != "$received" ]; then
        echo "$puzzle: expected $yel$expected$rst but got $red$received$rst"
    else
        echo "$puzzle: ${grn}test passed${rst}"
    fi
done
