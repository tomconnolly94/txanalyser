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
			uploadedStatementList: [],
			loaderScreenVisible: false
		}
	},
	methods: {
		uploadNewStatement: function (event) {

			let file = event.target.files[0];
			const vueComponent = this;

			// TODO: check here for duplicate file, dont upload same file twice in same analysis

			if (file) {
				var data = new FormData()
				data.append('file', file)

				fetch('/api/upload-file', {
					method: 'POST',
					body: data
				}).then(responseData => {
					vueComponent.uploadedStatementList.push(file.name);
					event.target.value = "";
				}).catch(error => {
					console.error(error);
				});
			}
			else {
				("Error, could not find a file to upload");
			}
		},
		deactivateLoaderScreen: function () {
			document.getElementById("loader").classList.add("hidden");
			document.getElementById("page-root-div").classList.remove("blurred");
		},
		activateLoaderScreen: function () {
			document.getElementById("loader").classList.remove("hidden");
			document.getElementById("page-root-div").classList.add("blurred");
		},
		triggerAnalysis: function (event) {

			try {
				// collate list to proto format
				let root = protobuf.Root.fromJSON(AnalysisRequest);
				let AnalysisRequestType = root.lookupType("communication.AnalysisRequest");
				const vueComponent = this;

				this.activateLoaderScreen();
				// Encode a message to an Uint8Array (browser) or Buffer (node)
				var analysisRequest = AnalysisRequestType.create({ InputFiles: vueComponent.uploadedStatementList }); // or use .fromObject if conversion is necessary

				var encodedAnalysisRequest = AnalysisRequestType.encode(analysisRequest).finish();

				// attach proto object to http req and send 
				fetch(`/api/trigger-analysis?${encodedAnalysisRequest}`, {
					method: 'GET'
				}).then(function (response) {
					vueComponent.clearUploadStatementList();

					setTimeout(function () {
						Vue.prototype.$bus.$emit(reloadAnalysisListEvent);
						vueComponent.deactivateLoaderScreen();
					}, 1000)

				}).catch(function (error) {
					console.error(error);
					vueComponent.deactivateLoaderScreen();
					window.alert(error);
				});
			} catch (error) {
				console.error(error);
			} finally {
			}
		},
		clearUploadStatementList: function () {
			this.uploadedStatementList = [];
		}
	}
});
