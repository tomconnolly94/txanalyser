#!/bin/sh

script_dir=$(dirname "$0")
project_dir=$script_dir/../
cd ..

# build project and then run with log level, backtrace enabled and with test files as args
RUST_BACKTRACE=full cargo run --release testFiles/amex-test-statement-one-month.csv testFiles/starling-test-statement-one-month.csv

cd -