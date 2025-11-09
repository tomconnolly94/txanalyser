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
			selectedCategoryTransactionsTotal: 0,
			newConfigRuleValue: "",
			newConfigRuleAdditionResponseMessage: "",
			newConfigRuleCategory: "Other",
		}
	},
	mounted() {
		const vueComponent = this;
		Vue.prototype.$bus.$on(loadNewAnalysisEvent, (payload) => {
			console.log(`On 'loadNewAnalysisEvent' triggered payload=`, payload);
			vueComponent.allTransactionList = payload.CategorisedTransactions;
			vueComponent.analysisDataFileName = payload.analysisDataFileName;
			vueComponent.selectNewTransactionCategory();
			vueComponent.allCategories = this.allTransactionList.map(element => element.Category);
		});


		Vue.prototype.$bus.$on(loadTransactionCategoryEvent, (payload) => {
			console.log(`On 'loadTransactionCategoryEvent' triggered payload=`, payload);
			if (!payload.category) return;
			vueComponent.selectedTransactionCategory = payload.category;
			vueComponent.selectNewTransactionCategory();
		});
	},
	methods: {
		selectNewTransactionCategory: function () {
			this.selectedCategoryTransactionsTotal = 0;
			this.allTransactionList.every(element => {
				if (element.Category == this.selectedTransactionCategory) {
					this.selectedCategoryTransactionList = element.Transactions;
					// total transaction values into this.selectedCategoryTransactionsTotal
					this.selectedCategoryTransactionList.every(element => {
						this.selectedCategoryTransactionsTotal = parseFloat((this.selectedCategoryTransactionsTotal + element.Value).toFixed(2));
						element.Value = element.Value.toFixed(2);
						return true;
					});
					return false;
				}
				return true;
			});
			this.selectedCategoryTransactionsTotal = this.selectedCategoryTransactionsTotal.toFixed(2);
		},
		sendUpdateAnalysisRequest: function () {
			let root = protobuf.Root.fromJSON(AnalysisDataUpdateRequest);

			let ClassificationConfigUpdateRequestType = root.lookupType("communication.AnalysisDataUpdateRequest");

			(this.selectedTransactionList)

			let payload = {
				FromCategory: this.selectedTransactionCategory,
				ToCategory: this.destinationTransactionCategory,
				TransactionDescriptions: this.selectedTransactionList
			};

			// Verify the payload if necessary (i.e. when possibly incomplete or invalid)
			let errMsg = ClassificationConfigUpdateRequestType.verify(payload);
			if (errMsg)
				throw Error(errMsg);

			// Create a new message
			let message = ClassificationConfigUpdateRequestType.create(payload); // or use .fromObject if conversion is necessary

			// Encode a message to an Uint8Array (browser) or Buffer (node)
			let buffer = ClassificationConfigUpdateRequestType.encode(message).finish();
			// ... do something with buffer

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
					Vue.prototype.$bus.$emit(reloadAnalysisEvent);
				})
				.catch(error => {
					console.error('Error sending Protobuf data:', error);
				})
				.finally(() => {
					this.selectedTransactionList = [];
				});
		},
		onCheckBoxSelected: function (event) {
			this.newConfigRuleValue = event.originalTarget.value;
			this.newConfigRuleAdditionResponseMessage = "";
		},
		addNewConfigRule: function () {
			const vueComponent = this;
			let root = protobuf.Root.fromJSON(ClassificationConfigUpdateRequest);
			let ClassificationConfigUpdateRequestType = root.lookupType("communication.ClassificationConfigUpdateRequest");

			let payload = {
				Category: this.newConfigRuleCategory,
				ConfigRuleContent: this.newConfigRuleValue
			};

			// Verify the payload if necessary (i.e. when possibly incomplete or invalid)
			let errMsg = ClassificationConfigUpdateRequestType.verify(payload);
			if (errMsg)
				throw Error(errMsg);

			// Create a new message
			let message = ClassificationConfigUpdateRequestType.create(payload); // or use .fromObject if conversion is necessary

			// Encode a message to an Uint8Array (browser) or Buffer (node)
			let data = ClassificationConfigUpdateRequestType.encode(message).finish();


			// Send the Protobuf data in a POST request
			fetch('/api/config-rule', {
				method: 'Post',
				headers: {
					"Accept": "application/x-protobuf",
				},
				body: data
			})
				.then(responseData => {
					if (responseData.ok)
						vueComponent.newConfigRuleAdditionResponseMessage = `New config rule: '${vueComponent.newConfigRuleValue}' added to the '${vueComponent.newConfigRuleCategory}' category`;
					else
						vueComponent.newConfigRuleAdditionResponseMessage = "Bad request, new config rule was not added. Check that the rule is not already in the config";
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