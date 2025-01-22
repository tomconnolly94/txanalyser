
using server.EndpointHandlers;

namespace server;

public class RouteMapper
{
    public RouteMapper(ref WebApplication webApplication, IConfigurationRoot configuration)
    {
        webApplication.MapGet(AddApiPrefix("analysis-listing"), delegate (HttpContext context)
        {
            return new AnalysisLister(GetLogger<AnalysisLister>(), configuration).GetAllAnalysisItemNames();
        });
        webApplication.MapGet(AddApiPrefix("analysis-data/{filename}"), delegate (HttpContext context, string filename)
        {
            return new AnalysisDataGrabber(GetLogger<AnalysisDataGrabber>(), configuration).GetAnalysisData(filename);
        });
        webApplication.MapPost(AddApiPrefix("upload-file"), delegate (HttpContext context)
        {
            return new StatementUploadHandler(GetLogger<StatementUploadHandler>(), configuration).HandleFileUpload(context);
        });
        webApplication.MapGet(AddApiPrefix("trigger-analysis"), delegate (HttpContext context)
        {
            return new AnalysisRunner(GetLogger<AnalysisRunner>(), configuration).TriggerAnalysisRun(context);
        });
        webApplication.MapGet(AddApiPrefix("statement-analysis-log-files"), delegate (HttpContext context)
        {
            return new StatementAnalyserLogRetriever(GetLogger<StatementAnalyserLogRetriever>(), configuration).ListLogFiles();
        });
        // webApplication.MapGet("{**pageRoute:nonfile}", delegate (HttpContext context)
        // {
        //     GetLogger<RouteMapper>().LogInformation("Catch all handler triggered.");
        //     return Results.BadRequest();
        // });
    }

    private static string AddApiPrefix(string apiSuffix)
    {
        return $"/api/{apiSuffix}";
    }

    private static Logger<T> GetLogger<T>()
    {
        var loggerFactory = LoggerFactory.Create(
        builder => builder
            // add console as logging target
            .AddConsole()
            // add debug output as logging target
            .AddDebug()
            // set minimum level to log
            .SetMinimumLevel(LogLevel.Debug));
        return (Logger<T>)loggerFactory.CreateLogger<T>();
    }
}
