#!/bin/sh

# export environment variables to a file so that the app can use them later
# printenv > /proj-dir/.env

# create classification_config.json if it does not exist
if [ ! -f /config/classification_config.json ]; then
    cp ./statement-analyser/config-templates/classification_config.json /config/classification_config.json
fi

cd webapp/server

dotnet bin/Release/net9.0/server.dll
