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
				try {
					// upload file to server

					var data = new FormData()
					data.append('file', file)
					
					fetch('/api/upload-file', {
					  method: 'POST',
					  body: data
					})

					this.uploadedStatementList.push(file.name);
				} catch (error) {
					console.error(error);
				} finally {
				}
			}
			else{
				console.log("Error, could not find a file to upload");
			}
		},
		triggerAnalysis: function (event){

			try {
				// collate list to proto format



				// attach proto object to http req and send 
				fetch('/api/trigger-analysis', {
					method: 'POST',
					body: data
				})

				this.uploadedStatementList.push(file.name);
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
