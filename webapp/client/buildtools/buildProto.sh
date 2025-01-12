#!/bin/bash
npx pbjs -t json ../../proto/AnalysisNameList.proto > ../json/AnalysisNameList.json
npx pbjs -t json ../../proto/AnalysisData.proto > ../json/AnalysisData.json