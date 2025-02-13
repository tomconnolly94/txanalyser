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
			transactionList: []
		}
	},
	mounted() {
		let vueComponent = this;
		Vue.prototype.$bus.$on(loadNewAnalysisEvent, (payload) => {
			payload.every(element => {
				if(element.Category == "Other")
				{
					vueComponent.transactionList = element.Transactions;
					return false;
				}
				return true;
			});

			console.log("payload", payload);
			console.log("vueComponent.transactionList", vueComponent.transactionList);
		});
	},
	methods: {}
});