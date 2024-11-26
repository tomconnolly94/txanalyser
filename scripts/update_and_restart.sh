#!/bin/bash


SCRIPTDIR=$(dirname "$0")

cd $SCRIPTDIR/..

docker build -t tx-server .
docker run -it -p 5000:5000 tx-server

cd -