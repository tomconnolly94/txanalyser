
using Communication;
using Newtonsoft.Json.Linq;
using System.Collections.Generic;


namespace server.EndpointHandlers
{
    public class ClassificationConfigUpdater
    {

        private readonly ILogger _logger;
        private readonly string _analysisOutputDirectory;

        private readonly string _classificationConfigFileName = "classification_config.json";

        public ClassificationConfigUpdater(ILogger logger, IConfigurationRoot configuration)
        {
            _logger = logger;
            _analysisOutputDirectory = configuration.GetValue<string>("CLASSIFICATION_CONFIG_DIR") ?? "";
        }

        private ClassificationConfigUpdateRequest GetClassificationConfigUpdateRequestFromHttpRequest(HttpRequest request)
        {
            var reqBodyStream = request.Body;
            var memoryStream = new MemoryStream();
            reqBodyStream.CopyToAsync(memoryStream);
            memoryStream.Seek(0, SeekOrigin.Begin); // reset stream
            return ClassificationConfigUpdateRequest.Parser.ParseFrom(memoryStream);
        }

        public IResult UpdateClassificationConfigAsync(HttpContext httpContext)
        {
            _logger.LogInformation("ClassificationConfigUpdater::UpdateClassificationConfigAsync called.");
            // access request data
            ClassificationConfigUpdateRequest classificationConfigUpdateRequest = GetClassificationConfigUpdateRequestFromHttpRequest(httpContext.Request);
            _logger.LogInformation($"ClassificationConfig update request received for classificationConfigUpdateRequest={classificationConfigUpdateRequest}");

            // load classification_config in
            string filepath = $"{_analysisOutputDirectory}/{_classificationConfigFileName}";
            if(!File.Exists(filepath))
                Results.BadRequest();

            JObject rawData;

            try {
                rawData = Helpers.ReadJsonFromFileAsync(filepath);
            }
            catch(Exception exception)
            {
                _logger.LogError($"exception={exception}");
                return Results.BadRequest();
            }
            
            if (rawData != null && !rawData.ContainsKey(classificationConfigUpdateRequest.Category))
                return Results.BadRequest();

            // load the relevant array
            JArray selectedCategoryItems = (JArray)rawData![classificationConfigUpdateRequest.Category]!;

            // exit early if this rule already exists in the config
            if (selectedCategoryItems.Any(t => t.Value<string>() == classificationConfigUpdateRequest.ConfigRuleContent))
            {
                string errorString = $"{classificationConfigUpdateRequest.Category} already contains the rule {classificationConfigUpdateRequest.ConfigRuleContent}, doing nothing.";
                _logger.LogError(errorString);
                return Results.BadRequest(errorString);
            }
            // add new item
            selectedCategoryItems.Add(classificationConfigUpdateRequest.ConfigRuleContent);

            // update rawData
            rawData[classificationConfigUpdateRequest.Category] = selectedCategoryItems;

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
