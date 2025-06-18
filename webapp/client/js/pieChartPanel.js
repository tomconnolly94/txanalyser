//////////////////////////////////////////////////////////////////////
//
// filename: pieChartPanel.js
// author: Tom Connolly
// description: Contains pieChartPanel controller functionality for 
//                       the index.html
//
//////////////////////////////////////////////////////////////////////

// const vars
var pieCharts = [];

//vanilla javascript to destroy pieCharts on page close/reload
window.addEventListener("beforeunload", function(e){
	for(let chartIndex = 0; chartIndex < pieCharts.length; chartIndex++)
		pieCharts[chartIndex].destroy();
	pieCharts = [];
});


new Vue({
	el: '#pie-chart-panel',
	data() {
		return {
			categorisedTransactions: [],
			pieChartPanelVisible: false
		}
	},
	methods: {
		rebuildPieChart: function()
		{
			let labels = this.categorisedTransactions
				.filter((transaction) => transaction.TotalValue > 0)
				.map((transaction) => transaction.Category);
			let data = this.categorisedTransactions
				.filter((transaction) => transaction.TotalValue > 0)
				.map((transaction) => transaction.TotalValue);

			console.log("rebuildPieChart: ");
			console.log(this.categorisedTransactions);
			console.log(data);

			let colours = Utils.getColourList(labels.length);

			const config = {
				type : 'pie',
				data : {
					labels : labels,
					datasets : [ {
						backgroundColor : colours,
						data : data
					} ]
				},
				options : {
					title : {
						display : true,
						text : 'Analysis breakdown'
					},
					plugins: {
						legend: {
							labels: {
								// This more specific font property overrides the global property
								font: {
									size: 16,
									weight: "bolder"
								}
							}
						}
					}
				}
			}
	
			const pieChartPanel = document.getElementById('pie-chart-canvas');
	

			for(let chartIndex = 0; chartIndex < pieCharts.length; chartIndex++)
				pieCharts[chartIndex].destroy();

			pieCharts = [];
			pieCharts.push(new Chart(pieChartPanel, config));
		},
	},
	mounted() {
		let vueComponent = this;
		Vue.prototype.$bus.$on(loadNewAnalysisEvent, (payload) => {

			this.pieChartPanelVisible = true;
			console.log(`On 'loadNewAnalysisEvent' received in pieChartPanel payload=`, payload);
			//vueComponent.analysisDataFileName = payload.analysisDataFileName;
			vueComponent.categorisedTransactions = payload.CategorisedTransactions;
			vueComponent.rebuildPieChart();
		});
	}
});
