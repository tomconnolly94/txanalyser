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
window.addEventListener("beforeunload", function (e) {
	for (let chartIndex = 0; chartIndex < lineCharts.length; chartIndex++)
		lineCharts[chartIndex].destroy();
	lineCharts = [];
});


new Vue({
	el: '#line-chart-panel',
	data() {
		return {
			analysisListItems: [],
			allAnalysisData: []
		}
	},
	methods: {
		rebuildLineChart: function (data) {
			const vueComponent = this;
			const labels = this.analysisListItems;
			const categories = Object.keys(data);
			let colours = Utils.getColourList(categories.length);
			let datasets = [];

			for (let categoryIndex = 0; categoryIndex < categories.length; categoryIndex++) {
				let category = categories[categoryIndex];
				let dataPointList = data[category];


				datasets.push({
					label: category,
					data: dataPointList,
					fill: false,
					borderColor: colours[categoryIndex],
					tension: 0.1,
					backgroundColor: colours[categoryIndex]
				})
			}

			const config = {
				type: 'line',
				data: {
					labels: labels,
					datasets: datasets
				},
				options: {
					title: {
						display: true,
						text: 'Expenses categoies over time'
					},
					plugins: {
						legend: {
							onClick: (evt, legendItem, legend) => {

								if (legendItem.text == "All") {

									for (let i = 0; i < legend.chart.data.datasets.length; i++) {

										if (vueComponent.allItemsHidden) {
											if (!legend.chart.isDatasetVisible(i)) {
												legend.chart.setDatasetVisibility(i, true);
												legend.legendItems[i].hidden = false;
											}
										}
										else {
											if (legend.chart.isDatasetVisible(i)) {
												legend.chart.setDatasetVisibility(i, false);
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
									legend.chart.setDatasetVisibility(i, !legend.chart.isDatasetVisible(i));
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
									for (let i = 0; i < chart.data.datasets.length; i++) {
										const legendItemVisible = chart.legend.legendItems ? chart.legend.legendItems[i].hidden : false;
										dataLabels.push({
											text: chart.data.datasets[i].label,
											fillStyle: chart.data.datasets[i].backgroundColor,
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
			};

			const lineChartPanel = document.getElementById('line-chart-canvas');

			for (let chartIndex = 0; chartIndex < lineCharts.length; chartIndex++)
				lineCharts[chartIndex].destroy();

			lineCharts = [];
			lineCharts.push(new Chart(lineChartPanel, config));
		},
		getAnalysisListItems: function (successCallback, failureCallback) {
			let root = protobuf.Root.fromJSON(AnalysisNameList);
			let AnalysisNameListType = root.lookupType("communication.AnalysisNameList");
			const vueComponent = this;

			// Send the Protobuf data in a POST request
			fetch('/api/analysis-listing', {
				method: 'Get',
				headers: {
					"Accept": "application/x-protobuf",
				},
			})
				.then(response => response.arrayBuffer())  // Get the response as an array buffer
				.then(responseData => {

					// Deserialize the Protobuf response
					let responseAsUintArr = new Uint8Array(responseData);

					let errMsg = AnalysisNameListType.verify(responseAsUintArr);
					if (errMsg)
						throw Error(errMsg);

					vueComponent.analysisListItems = AnalysisNameListType.decode(responseAsUintArr).analysisName

					//sort list items
					vueComponent.analysisListItems.sort(Utils.sortAnalysesFileNames);
					successCallback(vueComponent.analysisListItems);
				})
				.catch(error => {
					console.error('Error sending Protobuf data:', error);
					failureCallback();
				});
		},
		populateAnalysesData: function () {
			const vueComponent = this;
			this.getAnalysisListItems(function (analysesNames) {
				let requests = [];
				let root = protobuf.Root.fromJSON(AnalysisData);
				let AnalysisDataType = root.lookupType("communication.AnalysisData");

				for (let analysesName of analysesNames) {
					requests.push(new Promise(function (resolve, reject) {

						// Send the Protobuf data in a POST request
						fetch(`/api/analysis-data/${analysesName}`, {
							method: 'Get',
							headers: {
								// 'Content-Type': 'application/x-protobuf',  // Indicate Protobuf content
								"Accept": "application/x-protobuf",
							},
							// body: buffer  // Send the binary Protobuf data
						})
							.then(response => response.arrayBuffer())  // Get the response as an array buffer
							.then(responseData => {

								// Deserialize the Protobuf response
								let responseAsUintArr = new Uint8Array(responseData);

								let errMsg = AnalysisDataType.verify(responseAsUintArr);
								if (errMsg)
									throw Error(errMsg);

								let analysisData = AnalysisDataType.decode(responseAsUintArr);

								let analysesData = {
									"CategorisedTransactions": analysisData.CategorisedTransactions,
									"analysisDataFileName": analysesName
								}

								resolve(analysesData);
							})
							.catch(error => {
								console.error('Error sending Protobuf data:', error);
								reject();
							});
					}));
				}

				Promise.all(requests).then((results) => {
					vueComponent.rebuildLineChart(vueComponent.formatAnalysesData(results));
				}).catch((error) => {
					console.error(error);
				});
			});
		},
		formatAnalysesData: function (analysisData) {
			let categoryLists = {};
			let analysisNames = [];

			// collect a master list of categories
			let allCategories = [];
			for (let analysisIndex = 0; analysisIndex < analysisData.length; analysisIndex++) {

				let analysis = analysisData[analysisIndex];
				let categorisedTransactions = analysis.CategorisedTransactions;
				for (let categoryDataIndex = 0; categoryDataIndex < categorisedTransactions.length; categoryDataIndex++) {

					let categoryData = categorisedTransactions[categoryDataIndex];
					if (allCategories.includes(categoryData.Category)) continue;
					allCategories.push(categoryData.Category);
				}
			}

			// prepopulate categoryLists
			allCategories.forEach(function (category) {
				categoryLists[category] = [];
			});

			// now loop the analyses again and collect the transaction totals
			for (let analysisIndex = 0; analysisIndex < analysisData.length; analysisIndex++) {
				let analysis = analysisData[analysisIndex];
				analysisNames.push(analysis.analysisDataFileName);

				for (let searchCategoryIndex = 0; searchCategoryIndex < allCategories.length; searchCategoryIndex++) {
					let searchCategory = allCategories[searchCategoryIndex];
					let categorisedTransactions = analysis.CategorisedTransactions;
					let searchCategoryFound = false;

					for (let categoryDataIndex = 0; categoryDataIndex < categorisedTransactions.length; categoryDataIndex++) {

						let categoryData = categorisedTransactions[categoryDataIndex];

						if (searchCategory == categoryData.Category) {
							categoryLists[categoryData.Category].push(categoryData.TotalValue);
							searchCategoryFound = true;
							break;
						}
					}
					if (!searchCategoryFound) {
						// didnt find searchCategory in this analysis, add placeholder
						categoryLists[searchCategory].push(0);
					}
				}
			}

			// remove any categories where all the values are 0
			for (let [category, totals] of Object.entries(categoryLists)) {
				if (totals.every((val, i, arr) => val == 0)) {
					delete categoryLists[category];
				}
			}

			return categoryLists;
		}
	},
	mounted() {
		this.populateAnalysesData();
	}
});
