//////////////////////////////////////////////////////////////////////
//
// filename: analysisListPanel.js
// author: Tom Connolly
// description: Contains analysisListPanel controller functionality for 
//                       the index.html
//
//////////////////////////////////////////////////////////////////////

// const vars
var charts = [];

// vanilla javascript to destroy charts on page close/reload
// window.addEventListener("beforeunload", function(e){
// 	for(let chartIndex = 0; chartIndex < charts.length; chartIndex++)
// 		charts[chartIndex].destroy();
// 	charts = [];
// });


new Vue({
	el: '#pieChartPanel',
	data() {
		return {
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
		rebuildPieChart: function(labels, data)
		{
			if(labels.length != data.length)
			{
				console.log("rebuildPieChart() failed, labels.length != data.length");
				return;
			}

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
	
			const pieChartPanel = document.getElementById('pieChartCanvas');
	
			charts = [];
			charts.push(new Chart(pieChartPanel, config));
		},
	},
	beforeMount() {
		let root = protobuf.Root.fromJSON(AnalysisData);
        let AnalysisDataType = root.lookupType("communication.AnalysisData");
		let vueComponent = this;

        // Send the Protobuf data in a POST request
        fetch('http://localhost:5000/api/analysis-data', {
            method: 'Get',
            headers: {
                "Accept": "application/x-protobuf",
            },
        })
		.then(response => response.arrayBuffer())  // Get the response as an array buffer
		.then(responseData => {

			// Deserialize the Protobuf response
			let responseAsUintArr = new Uint8Array(responseData);

			let errMsg = AnalysisDataType.verify(responseAsUintArr);
			if (errMsg)
				throw Error(errMsg);

			let analysisData = AnalysisDataType.decode(responseAsUintArr);

			vueComponent.rebuildPieChart(analysisData.Categories, analysisData.Values)
		})
		.catch(error => {
			console.error('Error sending Protobuf data:', error);
		});
	}
});
