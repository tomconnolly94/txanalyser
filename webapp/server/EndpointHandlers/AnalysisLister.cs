
using System;
using Communication;
using Google.Protobuf;

namespace server.EndpointHandlers
{
    public class AnalysisLister
    {

        private readonly ILogger<AnalysisLister> _logger;
        private readonly string statementAnalyserPath;

        public AnalysisLister(ILogger<AnalysisLister> logger, IConfigurationRoot configuration)
        {
            _logger = logger;
            statementAnalyserPath = configuration.GetValue<string>("StatementAnalyserDirectory") ?? "";
        }

        public IResult GetAllAnalysisItemNames()
        {
            _logger.LogInformation("GetAllAnalysisItemNames called.");

            string[] allfiles = Directory.GetFiles($"{statementAnalyserPath}/outputFiles", "*.*", SearchOption.AllDirectories);
            
            AnalysisNameList analysisNameList = new();

            foreach (var file in allfiles){
                analysisNameList.AnalysisName.Add(Path.GetFileName(file));
            }

            return Results.File(analysisNameList.ToByteArray(), "application/x-protobuf");
        }
    }

}
