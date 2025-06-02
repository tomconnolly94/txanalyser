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
		getColours: function(numberOfColours)
		{
			const CHART_COLORS = [
				'rgb(255, 99, 132)',
				'rgb(255, 159, 64)',
				'rgb(255, 205, 86)',
				'rgb(75, 192, 192)',
				'rgb(54, 162, 235)',
				'rgb(153, 102, 255)',
				'rgb(201, 203, 207)'
			];

			let firstColour = CHART_COLORS[0];
			let coloursForReturn = [firstColour];
			let previousColourIndex;

			for (var i = 0; i < numberOfColours; i++)
			{	
				let colourIndex;
				while(true)
				{
					colourIndex = Math.floor((Math.random() * CHART_COLORS.length));
					if(colourIndex != previousColourIndex && colourIndex != 0)
						break;
				}
				coloursForReturn.push(CHART_COLORS[colourIndex]);
				previousColourIndex = colourIndex
			}
			return coloursForReturn;
		},
		rebuildPieChart: function()
		{
			let labels = this.categorisedTransactions.map((transaction) => transaction.Category);
			let data = this.categorisedTransactions.map((transaction) => transaction.TotalValue);

			let colours = this.getColours(labels.length);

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
