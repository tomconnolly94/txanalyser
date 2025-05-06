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
			analysisDataFileName: "",
			selectedCategoryTransactionsTotal: 0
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
			this.selectedCategoryTransactionsTotal = 0;
			// console.log(element.Category);
			this.allTransactionList.every(element => {
				console.log(element.Category);
				if(element.Category == this.selectedTransactionCategory)
				{
					this.selectedCategoryTransactionList = element.Transactions;
					// total transaction values into this.selectedCategoryTransactionsTotal
					this.selectedCategoryTransactionList.every(element => {
						this.selectedCategoryTransactionsTotal += element.Value;
						return true;
					});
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
			.then(responseData => {
				console.log('responseData:', responseData);
				console.log('Triggered event: ', reloadAnalysisEvent);
				Vue.prototype.$bus.$emit(reloadAnalysisEvent);
			})
			.catch(error => {
				console.error('Error sending Protobuf data:', error);
			})
			.finally(() => {
				this.selectedTransactionList = [];
			});
		}
	}
});