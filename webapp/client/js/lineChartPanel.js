//////////////////////////////////////////////////////////////////////
//
// filename: lineChartPanel.js
// author: Tom Connolly
// description: Contains lineChartPanel controller functionality for 
//                       the index.html
//
//////////////////////////////////////////////////////////////////////

// const vars
var lineCharts = [];

//vanilla javascript to destroy lineCharts on page close/reload
window.addEventListener("beforeunload", function(e){
	for(let chartIndex = 0; chartIndex < lineCharts.length; chartIndex++)
		lineCharts[chartIndex].destroy();
	lineCharts = [];
});


new Vue({
	el: '#line-chart-panel',
	data() {
		return {
			categorisedTransactions: []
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
		rebuildLineChart: function()
		{
			// let labels = this.categorisedTransactions.map((transaction) => transaction.Category);
			
			const labels = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul"];
			// let data = this.categorisedTransactions.map((transaction) => transaction.TotalValue);

			let colours = this.getColours(labels.length);
			const config = {
				type : 'line',
				data : {
					labels: labels,
					datasets: [{
						label: 'My First Dataset',
						data: [65, 59, 80, 81, 56, 55, 40],
						fill: false,
						borderColor: 'rgb(75, 192, 192)',
						tension: 0.1,
						backgroundColor : colours
					}]
				},
				options : {
					title : {
						display : true,
						text : 'Expenses categoies over time'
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
			};
	
			const lineChartPanel = document.getElementById('line-chart-canvas');
	
			for(let chartIndex = 0; chartIndex < lineCharts.length; chartIndex++)
				lineCharts[chartIndex].destroy();

			lineCharts = [];
			lineCharts.push(new Chart(lineChartPanel, config));
		},
	},
	mounted() {
		let vueComponent = this;
		// Vue.prototype.$bus.$on(loadNewAnalysisEvent, (payload) => {

		// 	console.log(`On 'loadNewAnalysisEvent' received in lineChartPanel payload=`, payload);
		// 	vueComponent.analysisDataFileName = payload.analysisDataFileName;
		// 	vueComponent.categorisedTransactions = payload.CategorisedTransactions;
		// 	vueComponent.rebuildlineChart();
		// });

		this.rebuildLineChart();
	}
});
