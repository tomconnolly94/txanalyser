//////////////////////////////////////////////////////////////////////
//
// filename: analysisListPanel.js
// author: Tom Connolly
// description: Contains analysisListPanel controller functionality for 
//                       the index.html
//
//////////////////////////////////////////////////////////////////////


new Vue({
	el: '#analysisListPanel',
	data() {
		return {
			analysisListItems: [],
			currentAnalysisId: "",
			visibleAnalysisListItems: [],
			invisibleAnalysisListItems: [],
		}
	},
	methods: {
		loadCurrentAnalysis: function (){

			let root = protobuf.Root.fromJSON(AnalysisData);
			let AnalysisDataType = root.lookupType("communication.AnalysisData");

			// Send the Protobuf data in a POST request
			fetch(`/api/analysis-data/${this.currentAnalysisId}`, {
				method: 'Get',
				headers: {
					// 'Content-Type': 'application/x-protobuf',  // Indicate Protobuf content
					"Accept": "application/x-protobuf",
				},
				// body: buffer  // Send the binary Protobuf data
			})
			.then(response => response.arrayBuffer())  // Get the response as an array buffer
			.then(responseData => {

				// Deserialize the Protobuf response
				let responseAsUintArr = new Uint8Array(responseData);

				let errMsg = AnalysisDataType.verify(responseAsUintArr);
				if (errMsg)
					throw Error(errMsg);

				let analysisData = AnalysisDataType.decode(responseAsUintArr);

				console.log("analysisData");
				console.log(analysisData);

				let payload = {
					"CategorisedTransactions": analysisData.CategorisedTransactions,
					"analysisDataFileName": this.currentAnalysisId
				}

				console.log(payload);
				Vue.prototype.$bus.$emit(loadNewAnalysisEvent, payload);
			})
			.catch(error => {
				console.error('Error sending Protobuf data:', error);
			});


		},
		loadNewAnalysisToPieChart: function (analysisId){
			this.currentAnalysisId = analysisId;
			this.loadCurrentAnalysis();

		},
		reloadAnalysisList: function (){
			let root = protobuf.Root.fromJSON(AnalysisNameList);
			let AnalysisNameListType = root.lookupType("communication.AnalysisNameList");
			let vueComponent = this;

			// Send the Protobuf data in a POST request
			fetch('/api/analysis-listing', {
				method: 'Get',
				headers: {
					"Accept": "application/x-protobuf",
				},
			})
			.then(response => response.arrayBuffer())  // Get the response as an array buffer
			.then(responseData => {

				// Deserialize the Protobuf response
				let responseAsUintArr = new Uint8Array(responseData);

				let errMsg = AnalysisNameListType.verify(responseAsUintArr);
				if (errMsg)
					throw Error(errMsg);

				vueComponent.analysisListItems = AnalysisNameListType.decode(responseAsUintArr).analysisName;

				//sort list items
				vueComponent.analysisListItems.sort(Utils.sortAnalysesFileNames);
				vueComponent.analysisListItems.reverse();

				vueComponent.visibleAnalysisListItems = vueComponent.analysisListItems.slice(0, 3);
				vueComponent.invisibleAnalysisListItems = vueComponent.analysisListItems.slice(3, vueComponent.analysisListItems.length);

			})
			.catch(error => {
				console.error('Error sending Protobuf data:', error);
			});
		}
	},
	beforeMount() {
		this.reloadAnalysisList();
	},
	mounted(){
		let vueComponent = this;
		Vue.prototype.$bus.$on(reloadAnalysisListEvent, (payload) => {
			vueComponent.reloadAnalysisList();
		});
		Vue.prototype.$bus.$on(reloadAnalysisEvent, () => {
			vueComponent.loadCurrentAnalysis();
		});
	}
});
