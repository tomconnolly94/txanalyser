# Take a base image from the public Docker Hub repositories
FROM mcr.microsoft.com/dotnet/sdk:9.0-alpine AS build-env
# Navigate to the “/app” folder (create if not exists)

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

# change working directory to "statement-analyser" and build program
WORKDIR $TXANALYSER_DIR
RUN apk add build-base
RUN curl https://sh.rustup.rs -sSf | /bin/sh -s -- -y
RUN $HOME/.cargo/bin/cargo build

# # change working directory to "client" and build frontend files
# WORKDIR $WEBAPP_CLIENT_DIR
# RUN buildtools/build.sh

# change working directory to "server", install dotnet dependencies and build the server
# WORKDIR $WEBAPP_SERVER_DIR
# RUN dotnet restore && dotnet publish -c Release -o out
RUN ls /var/log

# # run the dll
# ENTRYPOINT ["dotnet", "bin/Release/net7.0/server.dll"]
ENTRYPOINT ["tail", "-f", "/proj-dir/webapp/server/server.csproj"]
