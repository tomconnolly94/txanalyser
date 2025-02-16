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
			selectedTransactionCategory: "Other"
		}
	},
	mounted() {
		let vueComponent = this;
		Vue.prototype.$bus.$on(loadNewAnalysisEvent, (payload) => {
			console.log(`On 'loadNewAnalysisEvent' triggered payload=${payload}`);
			vueComponent.allTransactionList = payload;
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
		}
	}
});