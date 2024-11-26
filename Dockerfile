# Take a base image from the public Docker Hub repositories
FROM mcr.microsoft.com/dotnet/sdk:7.0-alpine AS build-env
# Navigate to the “/app” folder (create if not exists)

ARG PROJDIR=/proj-dir
ARG WEBAPPDIR=$PROJDIR/webapp
ARG TXANALYSERDIR=$PROJDIR/statement-analyser

# Set the working directory to $PROJDIR
WORKDIR $PROJDIR

# Copy server files and project files
COPY webapp $WEBAPPDIR
COPY statement-analyser $TXANALYSERDIR

# change working directory to "server"
WORKDIR "/proj-dir/webapp/server/"

# install dotnet dependencies and build the project
RUN dotnet restore && dotnet publish -c Release -o out

# run the dll
ENTRYPOINT ["dotnet", "bin/Release/net7.0/server.dll"]