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

			// Send the Protobuf data in a POST request
			fetch(`/api/migrate-analysis/${this.selectedAnalysis}`, {
				method: 'Get',
				headers: {
					"Accept": "application/x-protobuf",
				},
			}).then(responseData => {
				console.info('Migration successfully triggered:', responseData);
			}).catch(error => {
				console.error('Error sending Protobuf data:', error);
			});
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
