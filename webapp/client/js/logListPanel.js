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
		reloadLogFileNameList() {
			("reloading... logFileNameList");
			const vueComponent = this;

			let root = protobuf.Root.fromJSON(StatementAnalyserLogFileListMessage);
			let StatementAnalyserLogFileListMessageType = root.lookupType("communication.StatementAnalyserLogFileListMessage");

			fetch(`/api/statement-analysis-log-files`, {
				method: 'GET',
				headers: {
					"Accept": "application/x-protobuf",
				}
			})
				.then(response => response.arrayBuffer())  // Get the response as an array buffer
				.then(function (responseData) {

					// Deserialize the Protobuf response
					let responseAsUintArr = new Uint8Array(responseData);

					let errMsg = StatementAnalyserLogFileListMessageType.verify(responseAsUintArr);
					if (errMsg)
						throw Error(errMsg);

					let logFileList = StatementAnalyserLogFileListMessageType.decode(responseAsUintArr).logFileList;


					for (const logFileName of logFileList) {
						vueComponent.logFileNameList.push(logFileName);
					}
					console.debug("successfully reloaded logFileNameList");
				})
				.catch(function (error) {
					console.error(`Failed to retrieve excludeList error: ${error}`);
				});
		}
	}
});