#!/bin/bash

SCRIPT_DIR=$(basename "$0")

# move to script dir
cd $SCRIPT_DIR

# build proto js files
./buildProto.sh

# build and pack frontend files 
npx gulp build

cd -