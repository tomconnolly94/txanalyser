
using System;
using Communication;
using Google.Protobuf;

namespace server.EndpointHandlers
{
    public class AnalysisLister
    {

        private readonly ILogger _logger;
        private readonly string _analysisOutputDirectory;

        public AnalysisLister(ILogger logger, IConfigurationRoot configuration)
        {
            _logger = logger;
            _analysisOutputDirectory = configuration.GetValue<string>("ANALYSIS_OUTPUT_DIR") ?? "";
        }

        public IResult GetAllAnalysisItemNames()
        {
            _logger.LogInformation("GetAllAnalysisItemNames called.");

            string[] allfiles = Directory.GetFiles($"{_analysisOutputDirectory}", "*.*", SearchOption.TopDirectoryOnly);

            AnalysisNameList analysisNameList = new();
            _logger.LogInformation($"{allfiles.Length} analysis files found.");
            _logger.LogInformation($"_analysisOutputDirectory={_analysisOutputDirectory}.");

            foreach (var file in allfiles)
            {
                analysisNameList.AnalysisName.Add(Path.GetFileName(file));
            }

            return Results.File(analysisNameList.ToByteArray(), "application/x-protobuf");
        }
    }

}
