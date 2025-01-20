#!/bin/sh

SCRIPTDIR=$(dirname "$0")

cd $SCRIPTDIR/..
git pull

# stop the containers
docker stop tx-analyser

# remove the previous container
docker rm tx-analyser

docker build -t tx-analyser .
docker run -it -p 8082:8082 --name tx-analyser tx-analyser

cd -