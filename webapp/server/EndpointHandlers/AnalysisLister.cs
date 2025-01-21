
using System;
using Communication;
using Google.Protobuf;

namespace server.EndpointHandlers
{
    public class AnalysisLister
    {

        private readonly ILogger<AnalysisLister> _logger;
        private readonly string _analysisOutputDirectory;

        public AnalysisLister(ILogger<AnalysisLister> logger, IConfigurationRoot configuration)
        {
            _logger = logger;
            _analysisOutputDirectory = configuration.GetValue<string>("ANALYSIS_OUTPUT_DIR") ?? "";
            _logger.LogInformation("AnalysisLister ctor.");
            _logger.LogInformation($"_analysisOutputDirectory: {_analysisOutputDirectory}");
        }

        public IResult GetAllAnalysisItemNames()
        {
            _logger.LogInformation("GetAllAnalysisItemNames called.");

            string[] allfiles = Directory.GetFiles($"{_analysisOutputDirectory}", "*.*", SearchOption.AllDirectories);
            
            AnalysisNameList analysisNameList = new();

            foreach (var file in allfiles){
                analysisNameList.AnalysisName.Add(Path.GetFileName(file));
            }

            return Results.File(analysisNameList.ToByteArray(), "application/x-protobuf");
        }
    }

}
