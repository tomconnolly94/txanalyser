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
window.addEventListener("beforeunload", function (e) {
	for (let chartIndex = 0; chartIndex < pieCharts.length; chartIndex++)
		pieCharts[chartIndex].destroy();
	pieCharts = [];
});


new Vue({
	el: '#pie-chart-panel',
	data() {
		return {
			categorisedTransactions: [],
			pieChartPanelVisible: false,
			allItemsHidden: false
		}
	},
	methods: {
		rebuildPieChart: function () {
			let labels = this.categorisedTransactions
				.filter((transaction) => transaction.TotalValue > 0)
				.map((transaction) => transaction.Category);
			let data = this.categorisedTransactions
				.filter((transaction) => transaction.TotalValue > 0)
				.map((transaction) => transaction.TotalValue);

			let colours = Utils.getColourList(labels.length);
			const vueComponent = this;
			let dataValue = {
				labels: labels,
				datasets: [{
					backgroundColor: colours,
					data: data
				}]
			};

			const config = {
				type: 'pie',
				data: dataValue,
				options: {
					title: {
						display: true,
						text: 'Analysis breakdown'
					},
					onClick: function (event, elements) {
						const clickedElement = elements[0];
						if (!clickedElement)
							return;
						const datasetIndex = clickedElement.index;
						const label = dataValue.labels[datasetIndex];

						// Show an alert with information about the clicked segment
						console.log(`Clicked on: ${label}`);
						let payload = {
							category: label
						};
						console.log(`On 'loadTransactionCategoryEvent' emitted`);
						Vue.prototype.$bus.$emit(loadTransactionCategoryEvent, payload);
					},
					plugins: {
						legend: {
							onClick: (evt, legendItem, legend) => {

								if (legendItem.text == "All") {

									for (let i = 0; i < legend.chart.data.datasets[0].data.length; i++) {

										if (vueComponent.allItemsHidden) {
											if (!legend.chart.getDataVisibility(i)) {
												legend.chart.toggleDataVisibility(i);
												legend.legendItems[i].hidden = false;
											}
										}
										else {
											if (legend.chart.getDataVisibility(i)) {
												legend.chart.toggleDataVisibility(i);
												legend.legendItems[i].hidden = true;
											}
										}
									}
									vueComponent.allItemsHidden = !vueComponent.allItemsHidden;
									legend.chart.update();
								}
								else {
									const datasets = legend.legendItems.map((dataset, index) => {
										return dataset.text;
									})
									const i = datasets.indexOf(legendItem.text);

									legend.chart.toggleDataVisibility(i);
									legendItem.hidden = !legendItem.hidden;
									let allLegendItemsHidden = legend.legendItems.slice(0, legend.legendItems.length - 1).map(legendItem => { return legendItem.hidden; }).every(legendItemHidden => legendItemHidden === true);
									vueComponent.allItemsHidden = allLegendItemsHidden;

									legend.chart.update();
								}
							},
							labels: {
								font: {
									size: 16,
									weight: "bolder"
								},
								generateLabels: (chart) => {
									let dataLabels = []
									for (let i = 0; i < chart.data.datasets[0].data.length; i++) {
										const legendItemVisible = chart.legend.legendItems ? chart.legend.legendItems[i].hidden : false;
										dataLabels.push({
											text: chart.data.labels[i],
											fillStyle: chart.data.datasets[0].backgroundColor[i],
											strokeStyle: "white",
											hidden: legendItemVisible,
											fontColor: "#fff",
										});
									}
									dataLabels.push({
										text: "All",
										fillStyle: "black",
										strokeStyle: "white",
										hidden: vueComponent.allItemsHidden,
										fontColor: "#fff"
									});
									return dataLabels;
								}
							}
						}
					}
				}
			}


			const pieChartPanel = document.getElementById('pie-chart-canvas');


			for (let chartIndex = 0; chartIndex < pieCharts.length; chartIndex++)
				pieCharts[chartIndex].destroy();

			pieCharts = [];
			pieCharts.push(new Chart(pieChartPanel, config));
		},
		// chartToggleAllDatasetsVisibility() {
		// 	pieCharts[0].data.datasets.forEach(element => {
		// 		element.hidden = !element.hidden;
		// 	});
		// }
	},
	mounted() {
		const vueComponent = this;
		Vue.prototype.$bus.$on(loadNewAnalysisEvent, (payload) => {

			this.pieChartPanelVisible = true;
			//vueComponent.analysisDataFileName = payload.analysisDataFileName;
			vueComponent.categorisedTransactions = payload.CategorisedTransactions;
			vueComponent.rebuildPieChart();
		});
	}
});
