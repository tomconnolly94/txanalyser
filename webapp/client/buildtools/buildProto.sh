#npx pbjs -t static-module -w commonjs -o ../js/communication.js ../../proto/communication.proto
#npx pbjs --target json -w commonjs --out ../js/user.js ../../proto/user.proto
npx pbjs -t json ../js/user.js > ../build/json/bundle.json