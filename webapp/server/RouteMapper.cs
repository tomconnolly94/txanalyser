
using server.EndpointHandlers;

namespace server;

public class RouteMapper
{
    public RouteMapper(ref WebApplication webApplication)
    {
        webApplication.MapGet(AddApiPrefix("analysis-listing"), delegate (HttpContext context)
        {
            return new AnalysisLister(GetLogger<AnalysisLister>()).GetAllAnalysisItemNames();
        });
        webApplication.MapGet(AddApiPrefix("analysis-data/{filename}"), delegate (HttpContext context, string filename)
        {
            return new AnalysisDataGrabber(GetLogger<AnalysisDataGrabber>()).GetAnalysisData(filename);
        });
        webApplication.MapPost(AddApiPrefix("upload-file"), delegate (HttpContext context)
        {
            return new StatementUploadHandler(GetLogger<StatementUploadHandler>()).HandleFileUpload(context);
        });
        webApplication.MapGet(AddApiPrefix("trigger-analysis"), delegate (HttpContext context)
        {
            return new AnalysisRunner(GetLogger<AnalysisRunner>()).TriggerAnalysisRun(context);
        });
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
