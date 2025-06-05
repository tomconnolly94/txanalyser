//////////////////////////////////////////////////////////////////////
//
// filename: uploadStatementsPanel.js
// author: Tom Connolly
// description: Contains uploadStatementsPanel controller functionality for 
//                       the index.html
//
//////////////////////////////////////////////////////////////////////


new Vue({
	el: '#uploadStatementsPanel',
	data() {
		return {
			uploadedStatementList: []
		}
	},
	methods: {
		uploadNewStatement: function (event){

			let file = event.target.files[0];

			// TODO: check here for duplicate file, dont upload same file twice in same analysis

			if (file) {
				var data = new FormData()
				data.append('file', file)
				
				fetch('/api/upload-file', {
					method: 'POST',
					body: data
				}).then(responseData => {
					this.uploadedStatementList.push(file.name);
					event.target.value = "";
					console.info(responseData);
				}).catch(error => {
					console.error(error);
				});
			}
			else{
				console.log("Error, could not find a file to upload");
			}
		},
		triggerAnalysis: function (event){

			try {
				// collate list to proto format
				let root = protobuf.Root.fromJSON(AnalysisRequest);
				let AnalysisRequestType = root.lookupType("communication.AnalysisRequest");
				let vueComponent = this;

				// Encode a message to an Uint8Array (browser) or Buffer (node)
        		var analysisRequest = AnalysisRequestType.create({ InputFiles: this.uploadedStatementList }); // or use .fromObject if conversion is necessary
				var encodedAnalysisRequest = AnalysisRequestType.encode(analysisRequest).finish();
				// ... do something with buffer
				console.log(`encodedAnalysisRequest: ${encodedAnalysisRequest}`);

				// attach proto object to http req and send 
				fetch(`/api/trigger-analysis?${encodedAnalysisRequest}`, {
					method: 'GET'
				}).then(function(response){
					console.log(response);
					vueComponent.clearUploadStatementList();

					Vue.prototype.$bus.$emit(reloadAnalysisListEvent);
				}).catch(function(error){
					console.log(error);
				});
			} catch (error) {
				console.error(error);
			} finally {
			}
		},
		clearUploadStatementList: function(){
			this.uploadedStatementList = [];
		}
	}
});
