
let Utils = {
    getColourList: function(numberOfColours)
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
    sortAnalysesFileNames: function(a, b){
        let pattern = /.*(\d{2})-(\d{2})-(\d{4})_(\d{2})-(\d{2})-(\d{4})\.json/ig;
        const matchesA = [...a.matchAll(pattern)][0];
        const matchesB = [...b.matchAll(pattern)][0];
        const aRep = matchesA[6] + matchesA[5] + matchesA[4];
        const bRep = matchesB[6] + matchesB[5] + matchesB[4];
        return parseInt(aRep) - parseInt(bRep)
    }
}