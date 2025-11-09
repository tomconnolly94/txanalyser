#!/bin/sh

SCRIPTDIR=$(dirname "$0")
CONTAINER_NAME=tx-analyser-yinka
IMAGE_NAME=$CONTAINER_NAME-img

cd $SCRIPTDIR/..
git pull

# stop the containers
docker stop $CONTAINER_NAME

# remove the previous container
docker rm $CONTAINER_NAME

ANALYSIS_OUTPUT_DIR=/outputFiles

# rebuild docker image
# docker build --no-cache -t tx-analyser .
docker build --build-arg ANALYSIS_OUTPUT_DIR=$ANALYSIS_OUTPUT_DIR -t $IMAGE_NAME .

# exit if docker build fails
if [ $? -ne 0 ] ; then
    exit 1
fi

docker run --mount source=txanalyser-yinka-analyses-volume,target=$ANALYSIS_OUTPUT_DIR --mount source=txanalyser-yinka-logs-volume,target=/var/log/txanalyser/ -p 8084:8082 --restart always --name $CONTAINER_NAME -d $IMAGE_NAME:latest
# docker run --mount source=txanalyser-logs-volume,target=/var/log/txanalyser/ -p 8082:8082 --name tx-analyser -d tx-analyser:latest

# exit if docker run fails
if [ $? -ne 0 ] ; then
    exit 2
fi

cd -
