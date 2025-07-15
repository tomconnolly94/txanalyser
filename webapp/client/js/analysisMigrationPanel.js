//////////////////////////////////////////////////////////////////////
//
// filename: analysisMigrationPanel.js
// author: Tom Connolly
// description: Contains analysisMigrationPanel controller functionality for 
//                       the index.html
//
//////////////////////////////////////////////////////////////////////


new Vue({
	el: '#analysisMigrationPanel',
	data() {
		return {
			selectedAnalysis: ""
		}
	},
	methods: {
		triggerAnalysisMigration: function () {
		}
	},
	beforeMount() {
	},
	mounted() {
		const vueComponent = this;
		Vue.prototype.$bus.$on(loadNewAnalysisEvent, (payload) => {
			vueComponent.selectedAnalysis = payload["analysisDataFileName"];
		});
	}
});
