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
			analysisListItems: []
		}
	},
	methods: {
	},
	beforeMount() {
		let root = protobuf.Root.fromJSON(AnalysisNameList);
        let AnalysisNameListType = root.lookupType("communication.AnalysisNameList");
		let vueComponent = this;

        // Send the Protobuf data in a POST request
        fetch('http://localhost:5000/api/analysis-listing', {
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
		})
		.catch(error => {
			console.error('Error sending Protobuf data:', error);
		});
	}
});
