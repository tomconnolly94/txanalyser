
using System.Text.Json;
using Communication;
using Google.Protobuf;
using Newtonsoft.Json.Linq;
using Newtonsoft.Json;

namespace server.EndpointHandlers
{
    public class AnalysisDataGrabber
    {

        private readonly ILogger _logger;
        private readonly string _analysisOutputDirectory;

        public AnalysisDataGrabber(ILogger logger, IConfigurationRoot configuration)
        {
            _logger = logger;
            _analysisOutputDirectory = configuration.GetValue<string>("ANALYSIS_OUTPUT_DIR") ?? "";
        }

        private JObject? ReadJsonFromFileAsync(string filePath)
        {
            string json = File.ReadAllTextAsync(filePath).Result;
            try
            {
                // return JsonSerializer.Deserialize<Dictionary<string, float>>(json);
                object dec = JsonConvert.DeserializeObject(json);
                return JObject.Parse(dec.ToString());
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
            string filepath = $"{_analysisOutputDirectory}/{filename}";
            JObject? rawData = ReadJsonFromFileAsync(filepath);

            if(rawData == null)
            {
                return Results.Empty;
            }

            AnalysisData analysisData = new();

            IList<string> rawDataKeys = rawData.Properties().Select(p => p.Name).ToList();

            foreach (var key in rawDataKeys)
            {
                if( key == "totals") continue;
                JArray transactionList = (JArray)rawData[key];
                AnalysisDataTransactionList analysisDataTransactionList = new();

                analysisDataTransactionList.Category = (string)key;
                JObject totalsObj = (JObject)rawData["totals"];
                analysisDataTransactionList.TotalValue = float.Parse(totalsObj[key].ToString());

                foreach (var transaction in transactionList)
                {
                    AnalysisDataTransaction analysisDataTransaction = new();
                    analysisDataTransaction.Date = (string)transaction["date"];
                    analysisDataTransaction.Description = (string)transaction["description"];
                    analysisDataTransaction.Value = (double)transaction["value"];
                    analysisDataTransactionList.Transactions.Add(analysisDataTransaction);
                }
                analysisData.CategorisedTransactions.Add(analysisDataTransactionList);
            }
            

            return Results.File(analysisData.ToByteArray(), "application/x-protobuf");
        }
    }

}
