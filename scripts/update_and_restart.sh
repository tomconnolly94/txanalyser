#!/bin/sh

SCRIPTDIR=$(dirname "$0")

cd $SCRIPTDIR/..
git pull

# stop the containers
docker stop tx-analyser

# remove the previous container
docker rm tx-analyser

# docker volume mount directories
ANALYSIS_OUTPUT_DIR=/outputFiles
ANALYSIS_CONFIG_DIR=/config

# rebuild docker image
# docker build --no-cache -t tx-analyser .
docker build --build-arg ANALYSIS_CONFIG_DIR=$ANALYSIS_CONFIG_DIR --build-arg ANALYSIS_OUTPUT_DIR=$ANALYSIS_OUTPUT_DIR -t tx-analyser .

# exit if docker build fails
if [ $? -ne 0 ] ; then
    exit 1
fi

docker run --mount source=txanalyser-config-volume,target=$ANALYSIS_CONFIG_DIR --mount source=txanalyser-analyses-volume,target=$ANALYSIS_OUTPUT_DIR --mount source=txanalyser-logs-volume,target=/var/log/txanalyser/ -p 8082:8082 --restart unless-stopped --name tx-analyser -d tx-analyser:latest
# docker run --mount source=txanalyser-logs-volume,target=/var/log/txanalyser/ -p 8082:8082 --name tx-analyser -d tx-analyser:latest

# exit if docker run fails
if [ $? -ne 0 ] ; then
    exit 2
fi

cd -
