//////////////////////////////////////////////////////////////////////
//
// filename: transactionListPanel.js
// author: Tom Connolly
// description: Contains transactionListPanel controller functionality for 
//                       the index.html
//
//////////////////////////////////////////////////////////////////////


new Vue({
	el: '#transactionListPanel',
	data() {
		return {
			allTransactionList: [],
			allCategories: [],
			selectedCategoryTransactionList: [],
			selectedTransactionList: [],
			selectedTransactionCategory: "Other",
			destinationTransactionCategory: "Other",
			analysisDataFileName: ""
		}
	},
	mounted() {
		let vueComponent = this;
		Vue.prototype.$bus.$on(loadNewAnalysisEvent, (payload) => {
			console.log(`On 'loadNewAnalysisEvent' triggered payload=`, payload);
			vueComponent.allTransactionList = payload.CategorisedTransactions;
			vueComponent.analysisDataFileName = payload.analysisDataFileName;
			vueComponent.selectNewTransactionCategory();
			vueComponent.allCategories = this.allTransactionList.map(element => element.Category);
		});
	},
	methods: {
		selectNewTransactionCategory: function (){

			// console.log(element.Category);
			this.allTransactionList.every(element => {
				console.log(element.Category);
				if(element.Category == this.selectedTransactionCategory)
				{
					this.selectedCategoryTransactionList = element.Transactions;
					return false;
				}
				return true;
			});
		},
		sendUpdateAnalysisRequest: function (){


			var root = protobuf.Root.fromJSON(AnalysisDataUpdateRequest);

			var AnalysisDataUpdateRequestType = root.lookupType("communication.AnalysisDataUpdateRequest");
	
			console.log(this.selectedTransactionList)

			var payload = {
				FromCategory: this.selectedTransactionCategory,
				ToCategory: this.destinationTransactionCategory,
				TransactionDescriptions: this.selectedTransactionList
			};
	
			// Verify the payload if necessary (i.e. when possibly incomplete or invalid)
			var errMsg = AnalysisDataUpdateRequestType.verify(payload);
			if (errMsg)
			    throw Error(errMsg);
	
			// Create a new message
			var message = AnalysisDataUpdateRequestType.create(payload); // or use .fromObject if conversion is necessary
			console.log(`message: ${message}`);
	
			// Encode a message to an Uint8Array (browser) or Buffer (node)
			var buffer = AnalysisDataUpdateRequestType.encode(message).finish();
			// ... do something with buffer
			console.log(`buffer: ${buffer}`);

			// Send the Protobuf data in a POST request
			fetch(`/api/analysis-data/${this.analysisDataFileName}`, {
				method: 'PUT',
				headers: {
					// 'Content-Type': 'application/x-protobuf',  // Indicate Protobuf content
					"Accept": "application/x-protobuf",
				},
				body: buffer  // Send the binary Protobuf data
			})
			// .then(response => response.arrayBuffer())  // Get the response as an array buffer
			.then(responseData => {

				// Deserialize the Protobuf response if needed
				console.log('responseData:', responseData);
				// let uintArr = new Uint8Array(responseData);
				// console.log('new Uint8Array(responseData):', uintArr);

				// var errMsg = AnalysisNameList.verify(uintArr);
				// if (errMsg)
				// 	throw Error(errMsg);

				// const responseUser = AnalysisNameList.decode(uintArr);
				// console.log('responseAnalysisNameList:', responseUser);
			})
			.catch(error => {
				console.error('Error sending Protobuf data:', error);
			});
		}
	}
});