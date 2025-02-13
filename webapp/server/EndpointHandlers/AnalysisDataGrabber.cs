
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

        private JObject? ReadJsonFromFileAsync(string filePath)
        {
            string json = File.ReadAllTextAsync(filePath).Result;
            try
            {
                var settings = new JsonSerializerSettings
                    {
                        NullValueHandling = NullValueHandling.Ignore,
                        MissingMemberHandling = MissingMemberHandling.Ignore
                    };

                string jsonAsString = JsonConvert.DeserializeObject(json, settings)?.ToString() ?? "{}";
                return JObject.Parse(jsonAsString);
            }
            catch(Exception ex)
            {
                _logger.LogError($"error={ex}");
                return null;
            }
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
            JObject? rawData = ReadJsonFromFileAsync(filepath);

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
                if(transactionList.Count == 0) return Results.InternalServerError();
                AnalysisDataTransactionList analysisDataTransactionList = new();

                analysisDataTransactionList.Category = (string)key;
                JObject totalsObj = (JObject)ExtractJToken(rawData, "totals");
                if(!totalsObj.ContainsKey(key)) return Results.InternalServerError();

                analysisDataTransactionList.TotalValue = float.Parse(ExtractJToken(totalsObj, key).ToString());

                foreach (var transaction in transactionList)
                {
                    AnalysisDataTransaction analysisDataTransaction = new()
                    {
                        Date = ExtractStringFromJToken(transaction, "date"),
                        Description = ExtractStringFromJToken(transaction,"description"),
                        Value = ExtractDoubleFromJToken(transaction, "value")
                    };
                    analysisDataTransactionList.Transactions.Add(analysisDataTransaction);
                }
                analysisData.CategorisedTransactions.Add(analysisDataTransactionList);
            }
            

            return Results.File(analysisData.ToByteArray(), "application/x-protobuf");
        }
    }

}
