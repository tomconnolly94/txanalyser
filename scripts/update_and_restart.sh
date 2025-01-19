#!/bin/bash


SCRIPTDIR=$(dirname "$0")

cd $SCRIPTDIR/..

git pull

docker build -t tx-server .
docker run -it -p 8082:8082 tx-server

cd -