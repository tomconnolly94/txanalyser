
using System.Text.Json;
using Communication;
using Google.Protobuf;
using Grpc.Core;

namespace server.EndpointHandlers
{
    public class AnalysisDataGrabber
    {

        private readonly ILogger<AnalysisDataGrabber> _logger;
        private readonly string statementAnalyserPath;

        public AnalysisDataGrabber(ILogger<AnalysisDataGrabber> logger, IConfigurationRoot configuration)
        {
            _logger = logger;
            statementAnalyserPath = configuration.GetValue<string>("StatementAnalyserDirectory") ?? "";
        }

        private Dictionary<string,float>? ReadJsonFromFileAsync(string filePath)
        {
            string json = File.ReadAllTextAsync(filePath).Result;
            try
            {
                return JsonSerializer.Deserialize<Dictionary<string, float>>(json);
            }
            catch(Exception ex)
            {
                _logger.LogError($"error={ex}");
                return null;
            }
        }

        public IResult GetAnalysisData(string filename)
        {
            _logger.LogInformation("GetAnalysisData called.");
            string filepath = $"{statementAnalyserPath}/outputFiles/{filename}";
            Dictionary<string,float>? rawData = ReadJsonFromFileAsync(filepath);

            if(rawData == null)
            {
                return Results.Empty;
            }

            AnalysisData analysisData = new();

            foreach (string key in rawData.Keys)
            {
                analysisData.Categories.Add(key);
            }

            foreach (float value in rawData.Values)
            {
                analysisData.Values.Add(value);
            }

            return Results.File(analysisData.ToByteArray(), "application/x-protobuf");
        }
    }

}
