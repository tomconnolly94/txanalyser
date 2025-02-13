#!/bin/sh

script_dir=$(dirname "$0")
project_dir=$script_dir/../
cd ..

# build project and then run with log level, backtrace enabled and with test files as args
# RUST_BACKTRACE=1 cargo run testFiles/amex-test-statement.csv testFiles/starling-test-statement.csv
RUST_BACKTRACE=full cargo run testFiles/amex-test-statement-one-month.csv testFiles/starling-test-statement-one-month.csv

cd -