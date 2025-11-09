#!/bin/sh

script_dir=$(dirname "$0")
project_dir=$script_dir/../
cd ..

DATE=$(date)

# build project and then run with log level, backtrace enabled and with test files as args
RUST_BACKTRACE=full cargo bench > "scripts/benchmarking-results/$DATE-bench-output.log"

cd -