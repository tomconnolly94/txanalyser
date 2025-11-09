#!/bin/sh
mkdir -p ../json
npx pbjs -t json ../../proto/AnalysisNameList.proto > ../json/AnalysisNameList.json
npx pbjs -t json ../../proto/AnalysisData.proto > ../json/AnalysisData.json
npx pbjs -t json ../../proto/AnalysisRequest.proto > ../json/AnalysisRequest.json
npx pbjs -t json ../../proto/StatementAnalyserLogFileListMessage.proto > ../json/StatementAnalyserLogFileListMessage.json
npx pbjs -t json ../../proto/AnalysisDataUpdateRequest.proto > ../json/AnalysisDataUpdateRequest.json
npx pbjs -t json ../../proto/ClassificationConfigUpdateRequest.proto > ../json/ClassificationConfigUpdateRequest.json