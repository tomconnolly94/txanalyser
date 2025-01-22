
// requires an endpoint at /logFileNames to list each log file

// requires the server to make log files available at /logs/<logFilename> 

//////////////////////////////////////////////////////////////////////
//
// filename: logListPanel.js
// author: Tom Connolly
// description: Contains logListPanel controller functionality for 
//                       the index.html
//
//////////////////////////////////////////////////////////////////////


new Vue({
	el: '#logListPanel',
	data() {
		return {
			logFileNameList: []
		}
	},
	mounted() {
		Vue.prototype.$bus.$on('reloadLogFileNameList', (payload) => {
			this.reloadLogFileNameList();
		});
	},
	beforeMount() {
		this.reloadLogFileNameList();
	},
	methods: {
		reloadLogFileNameList(){
			console.log("reloading... logFileNameList");
			let vueComponent = this;

			let root = protobuf.Root.fromJSON(StatementAnalyserLogFileListMessage);
			let StatementAnalyserLogFileListMessageType = root.lookupType("communication.StatementAnalyserLogFileListMessage");

			fetch(`/api/statement-analysis-log-files`, {
                method: 'GET',
				headers: {
					"Accept": "application/x-protobuf",
				}
            })
			.then(response => response.arrayBuffer())  // Get the response as an array buffer
			.then(function(responseData){

				// Deserialize the Protobuf response
				let responseAsUintArr = new Uint8Array(responseData);

				let errMsg = StatementAnalyserLogFileListMessageType.verify(responseAsUintArr);
				if (errMsg)
					throw Error(errMsg);

				let logFileList = StatementAnalyserLogFileListMessageType.decode(responseAsUintArr).logFileList;

				console.log(`logFileList:`, logFileList);

				for(const logFileName of logFileList)
				{
					vueComponent.logFileNameList.push(logFileName);
				}
				console.log("successfully reloaded logFileNameList");
            })
			.catch(function(error){
				console.log(`Failed to retrieve excludeList error: ${error}`);
            });
		}
	}
});