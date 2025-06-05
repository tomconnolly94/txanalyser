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
			analysisListItems: [],
			allAnalysisData: []
		}
	},
	methods: {
		rebuildLineChart: function(data)
		{
			const labels = this.analysisListItems;
			const categories = Object.keys(data);
			let colours = Utils.getColourList(categories.length);
			let datasets = [];

			for(let categoryIndex = 0; categoryIndex < categories.length; categoryIndex++)
			{
				let category = categories[categoryIndex];
				let dataPointList = data[category];


				datasets.push({
					label: category,
					data: dataPointList,
					fill: false,
					borderColor: colours[categoryIndex],
					tension: 0.1,
					backgroundColor : colours[categoryIndex]
				})
			}

			const config = {
				type : 'line',
				data : {
					labels: labels,
					datasets: datasets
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

			console.log("labels");
			console.log(labels);
	
			const lineChartPanel = document.getElementById('line-chart-canvas');
	
			for(let chartIndex = 0; chartIndex < lineCharts.length; chartIndex++)
				lineCharts[chartIndex].destroy();

			lineCharts = [];
			lineCharts.push(new Chart(lineChartPanel, config));
		},
		getAnalysisListItems: function(successCallback, failureCallback)
		{
			let root = protobuf.Root.fromJSON(AnalysisNameList);
			let AnalysisNameListType = root.lookupType("communication.AnalysisNameList");
			let vueComponent = this;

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
				vueComponent.analysisListItems.sort((a, b) => {
					let pattern = /.*(\d{2})-(\d{2})-(\d{4})_(\d{2})-(\d{2})-(\d{4})\.json/ig;
					const matchesA = [...a.matchAll(pattern)][0];
					const matchesB = [...b.matchAll(pattern)][0];
					const aRep = matchesA[6] + matchesA[5] + matchesA[4];
					const bRep = matchesB[6] + matchesB[5] + matchesB[4];
					return parseInt(aRep) - parseInt(bRep)
				});
				
				console.log(vueComponent.analysisListItems);

				successCallback(vueComponent.analysisListItems);
			})
			.catch(error => {
				console.error('Error sending Protobuf data:', error);
				failureCallback();
			});
		},
		populateAnalysesData: function()
		{
			let vueComponent = this;
			this.getAnalysisListItems(function(analysesNames){
				let requests = [];
				let root = protobuf.Root.fromJSON(AnalysisData);
				let AnalysisDataType = root.lookupType("communication.AnalysisData");

				for(let analysesName of analysesNames)
				{
					requests.push(new Promise(function(resolve, reject) {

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

							console.log(analysesData);
							resolve(analysesData);
						})
						.catch(error => {
							console.error('Error sending Protobuf data:', error);
							reject();
						});						
					}));
				}

				Promise.all(requests).then((results) => {
					console.log("Promise resolution success.");
					console.log(results);
					vueComponent.rebuildLineChart(vueComponent.formatAnalysesData(results));
				}).catch((error) => {
					console.log("Promise resolution failure.");
					console.log(error);
				});
			});
		},
		formatAnalysesData: function(analysisData){
			let categoryLists = {};
			let analysisNames = []

			for(let analysisIndex = 0; analysisIndex < analysisData.length; analysisIndex++)
			{
				let analysis = analysisData[analysisIndex];
				analysisNames.push(analysis.analysisDataFileName);
				let categorisedTransactions = analysis.CategorisedTransactions;

				for(let categoryDataIndex = 0; categoryDataIndex < categorisedTransactions.length; categoryDataIndex++)
				{
					let categoryData = categorisedTransactions[categoryDataIndex];
					if (!(categoryData.Category in categoryLists))
						categoryLists[categoryData.Category] = []

					categoryLists[categoryData.Category].push(categoryData.TotalValue);
				}
			}


			// pad categoryLists to make sure they all have the same number of values
			let categories = Object.keys(categoryLists);
			for(let categoryIndex = 0; categoryIndex < categories.length; categoryIndex++)
			{
				let categoryName = categories[categoryIndex];
				if(categoryLists[categoryName].length >= analysisData.length)
					continue;

				let padLength = analysisData.length - categoryLists[categoryName].length;
				let padArray = new Array(padLength).fill(0);

				categoryLists[categoryName].push.apply(categoryLists[categoryName], padArray);
			}

			console.log(analysisNames);
			console.log(categoryLists);
			return categoryLists;
		}
	},
	mounted() {
		this.populateAnalysesData();
	}
});
