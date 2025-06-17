#!/bin/sh

script_dir=$(dirname "$0")
project_dir=$script_dir/../
cd ..

START=$(date +%s.%N)
# command uses special copies of test files to ensure they remain consistent
COMMAND="cargo run --release scripts/benchmarking/testfiles/amex-test-statement-one-month.csv scripts/benchmarking/testfiles/starling-test-statement-one-month.csv"

# build project and then run with log level, backtrace enabled and with test files as args
RUST_BACKTRACE=full $COMMAND

END=$(date +%s.%N)
DIFF=$(echo "$END - $START" | bc -l )
echo "BENCHMARK - Command: '$COMMAND' took $DIFF seconds"

DATE=$(date)

# save result
echo "'$DATE','$DIFF','$COMMAND'" >> "scripts/benchmarking/benchmark-results.csv"

cd -
