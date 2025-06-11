
using System.Text.Json;
using Communication;
using Google.Protobuf;
using Newtonsoft.Json.Linq;
using Newtonsoft.Json;
using Newtonsoft.Json.Schema;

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

        private static JToken ExtractJToken(JObject rawData, string key)
        {
            return rawData[key] ?? new JObject();
        }

        private static string ExtractStringFromJToken(JToken rawData, string key)
        {
            JToken jToken = rawData[key]?? new JObject();
            return jToken.ToString() ?? "";
        }
        private static double ExtractDoubleFromJToken(JToken rawData, string key)
        {
            JToken jToken = rawData[key]?? new JObject();
            return (double)jToken;
        }

        public IResult GetAnalysisData(string filename)
        {
            _logger.LogInformation("GetAnalysisData called.");
            string filepath = $"{_analysisOutputDirectory}/{filename}";
            JObject? rawData = Helpers.ReadJsonFromFileAsync(filepath);

            if(rawData == null)
            {
                return Results.Empty;
            }

            AnalysisData analysisData = new();

            IList<string> rawDataKeys = [.. rawData.Properties().Select(p => p.Name)];

            foreach (var key in rawDataKeys)
            {
                if( key == "totals") continue;
                
                JArray transactionList = (JArray)ExtractJToken(rawData, key);
                AnalysisDataTransactionList analysisDataTransactionList = new();

                analysisDataTransactionList.Category = (string)key;
                JObject totalsObj = (JObject)ExtractJToken(rawData, "totals");
                if (!totalsObj.ContainsKey(key))
                {
                    _logger.LogInformation($"Internal Server Error: Cannot find {key} in the totals object, aborting request.");
                    return Results.InternalServerError();
                }


                foreach (var transaction in transactionList)
                {
                    AnalysisDataTransaction analysisDataTransaction = new()
                    {
                        Date = ExtractStringFromJToken(transaction, "date"),
                        Description = ExtractStringFromJToken(transaction,"description"),
                        Value = ExtractDoubleFromJToken(transaction, "value")
                    };
                    analysisDataTransactionList.Transactions.Add(analysisDataTransaction);
                    analysisDataTransactionList.TotalValue += float.Parse(analysisDataTransaction.Value.ToString());
                }
                analysisData.CategorisedTransactions.Add(analysisDataTransactionList);
            }
            

            return Results.File(analysisData.ToByteArray(), "application/x-protobuf");
        }
    }

}
