#npx pbjs -t static-module -w commonjs -o ../js/communication.js ../../proto/communication.proto
#npx pbjs --target json -w commonjs --out ../js/user.js ../../proto/user.proto
npx pbjs -t json ../../proto/AnalysisNameList.proto > ../json/AnalysisNameList.json