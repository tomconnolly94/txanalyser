# base image
FROM mcr.microsoft.com/dotnet/sdk:9.0-alpine

# set env vars
ENV ASPNETCORE_ENVIRONMENT="Production"

ARG PROJDIR=/proj-dir
ARG WEBAPP_DIR=$PROJDIR/webapp
ARG WEBAPP_CLIENT_DIR=$PROJDIR/webapp/client
ARG WEBAPP_SERVER_DIR=$PROJDIR/webapp/server
ARG TXANALYSER_DIR=$PROJDIR/statement-analyser

# Set the working directory to $PROJDIR
WORKDIR $PROJDIR

# Copy server files and project files
COPY webapp $WEBAPP_DIR
COPY statement-analyser/rust/statement-analyser $TXANALYSER_DIR

# install bash, npm,   (protoc compatibility package) and build-base (rust build tools)
RUN apk update && apk add npm curl grpc-plugins gcc rust cargo

# Set environment variables for the built/installed protoc and grpc_csharp_plugin binaries
ENV PROTOBUF_PROTOC=/usr/bin/protoc
ENV GRPC_PROTOC_PLUGIN=/usr/bin/grpc_csharp_plugin

# change working directory to "statement-analyser" and build program
WORKDIR $TXANALYSER_DIR
RUN cargo build

# build frontend files
WORKDIR $WEBAPP_CLIENT_DIR
RUN npm install && cd buildtools && ./build.sh

# make directories that the dotnet server depends on
RUN mkdir -p $TXANALYSER_DIR/outputFiles
RUN mkdir -p $TXANALYSER_DIR/inputFiles

# change working directory to "server", install dotnet dependencies and build the server
WORKDIR $WEBAPP_SERVER_DIR
RUN dotnet restore && dotnet publish -c Release -o out

# run the dll
ENTRYPOINT ["dotnet", "bin/Release/net9.0/server.dll"]