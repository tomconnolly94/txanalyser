#!/bin/sh

SCRIPTDIR=$(dirname "$0")

cd $SCRIPTDIR/..
git pull

# stop the containers
docker stop tx-analyser

# remove the previous container
docker rm tx-analyser

# rebuild and restart containers in daemon mode, relies on volume "etfbot-db-volume" existing
# docker build --no-cache -t etfbot .
docker build -t tx-analyser .

# exit if docker build fails
if [ $? -ne 0 ] ; then
    exit 1
fi

# docker run --mount source=txanalyser-analyses-volume,target=../outputFiles --mount source=txanalyser-logs-volume,target=/var/log/txanalyser/ -p 8082:8082 --name tx-analyser -d tx-analyser:latest
docker run --mount source=txanalyser-logs-volume,target=/var/log/txanalyser/ -p 8082:8082 --name tx-analyser -d tx-analyser:latest

# exit if docker run fails
if [ $? -ne 0 ] ; then
    exit 2
fi

cd -
