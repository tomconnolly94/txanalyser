
using System.Linq;
using System.Text;
using Communication;
using Google.Protobuf;
using Newtonsoft.Json.Linq;

namespace server.EndpointHandlers
{
    public class AnalysisDataUpdater
    {

        private readonly ILogger _logger;
        private readonly string _analysisOutputDirectory;

        public AnalysisDataUpdater(ILogger logger, IConfigurationRoot configuration)
        {
            _logger = logger;
            _analysisOutputDirectory = configuration.GetValue<string>("ANALYSIS_OUTPUT_DIR") ?? "";
        }

        private AnalysisDataUpdateRequest GetAnalysisDataUpdateRequestFromHttpRequest(HttpRequest request)
        {
            var reqBodyStream = request.Body;
            _logger.LogInformation($"obj={reqBodyStream}");
            var memoryStream = new MemoryStream();
            reqBodyStream.CopyToAsync(memoryStream);
            memoryStream.Seek(0, SeekOrigin.Begin); // reset stream
            return AnalysisDataUpdateRequest.Parser.ParseFrom(memoryStream);
        }


        public IResult UpdateAnalysisDataAsync(HttpContext httpContext, string analysisFilename)
        {
            _logger.LogInformation("AnalysisDataUpdater::UpdateAnalysisData called.");
            // access request data
            AnalysisDataUpdateRequest analysisDataUpdateRequest = GetAnalysisDataUpdateRequestFromHttpRequest(httpContext.Request);
            _logger.LogInformation($"AnalysisData update request received for filename={analysisFilename} analysisDataUpdateRequest={analysisDataUpdateRequest}");

            // load analysis in
            string filepath = $"{_analysisOutputDirectory}/{analysisFilename}";
            if (!File.Exists(filepath))
                Results.BadRequest();

            JObject rawData;

            try
            {
                rawData = Helpers.ReadJsonFromFileAsync(filepath);
            }
            catch (Exception exception)
            {
                _logger.LogError($"exception={exception}");
                return Results.BadRequest();
            }
            // store objects that need to be moved
            if (rawData != null && !rawData.ContainsKey(analysisDataUpdateRequest.FromCategory))
                return Results.BadRequest();

            JArray allFromCategoryItems = (JArray)rawData![analysisDataUpdateRequest.FromCategory]!;
            JArray allToCategoryItems = (JArray)rawData![analysisDataUpdateRequest.ToCategory]!;
            List<JToken> objsForMoving = [];

            foreach (var item in allFromCategoryItems)
            {
                _logger.LogInformation($"item={item}");
                if (analysisDataUpdateRequest.TransactionDescriptions.Contains((string)item["description"]!))
                {
                    objsForMoving.Add(item);
                    _logger.LogInformation($"selected_item={item}");
                }
            }
            _logger.LogInformation($"Length objsForMoving={objsForMoving.Count}");

            // add objForMoving to new category
            foreach (var item in objsForMoving)
            {
                // add to new category
                allToCategoryItems.Add(item);

                item.Remove();
            }

            allToCategoryItems = new JArray(allToCategoryItems.OrderBy(obj =>
            {
                string[] dateSplit = ((string)obj["date"]!).Split("/");

                return $"{dateSplit[2]}/{dateSplit[1]}/{dateSplit[0]}";
            }).Reverse());

            // update rawData
            rawData[analysisDataUpdateRequest.FromCategory] = allFromCategoryItems;
            rawData[analysisDataUpdateRequest.ToCategory] = allToCategoryItems;

            try
            {
                // write to file
                File.WriteAllText(filepath, rawData.ToString());
            }
            catch (Exception exception)
            {
                _logger.LogError($"exception={exception}");
                return Results.InternalServerError();
            }

            _logger.LogInformation($"Request successful.");
            return Results.Ok();
        }
    }
}
