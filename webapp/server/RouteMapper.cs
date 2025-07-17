using server.EndpointHandlers;

namespace server;

public class RouteMapper
{
    public RouteMapper(ref WebApplication webApplication, IConfigurationRoot configuration, ILogger logger)
    {
        webApplication.MapGet(AddApiPrefix("analysis-listing"), delegate (HttpContext context)
        {
            return new AnalysisLister(logger, configuration).GetAllAnalysisItemNames();
        });
        webApplication.MapGet(AddApiPrefix("analysis-data/{filename}"), delegate (HttpContext context, string filename)
        {
            return new AnalysisDataGrabber(logger, configuration).GetAnalysisData(filename);
        });
        webApplication.MapPut(AddApiPrefix("analysis-data/{filename}"), delegate (HttpContext context, string filename)
        {
            return new AnalysisDataUpdater(logger, configuration).UpdateAnalysisDataAsync(context, filename);
        });
        webApplication.MapPost(AddApiPrefix("upload-file"), delegate (HttpContext context)
        {
            return new StatementUploadHandler(logger, configuration).HandleFileUpload(context);
        });
        webApplication.MapGet(AddApiPrefix("trigger-analysis"), delegate (HttpContext context)
        {
            return new AnalysisRunner(logger, configuration).TriggerAnalysisRun(context);
        });
        webApplication.MapGet(AddApiPrefix("statement-analysis-log-files"), delegate (HttpContext context)
        {
            return new StatementAnalyserLogRetriever(logger, configuration).ListLogFiles();
        });
        webApplication.MapPost(AddApiPrefix("config-rule"), delegate (HttpContext context)
        {
            return new ClassificationConfigUpdater(logger, configuration).UpdateClassificationConfigAsync(context);
        });
        webApplication.MapGet(AddApiPrefix("migrate-analysis/{filename}"), delegate (HttpContext context, string filename)
        {
            return new AnalysisMigrationTriggerer(logger, configuration).TriggerMigration(filename);
        });
    }

    private static string AddApiPrefix(string apiSuffix)
    {
        return $"/api/{apiSuffix}";
    }
}
