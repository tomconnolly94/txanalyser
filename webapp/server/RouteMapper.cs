// using Communication;
using Grpc.Core;
using Microsoft.AspNetCore.Mvc;
using server.Controllers;

namespace server;

public class RouteMapper
{
    public RouteMapper(ref WebApplication webApplication)
    {
        webApplication.MapPost("/hw", delegate (HttpContext context)
        {
            return new WeatherForecastController(GetLogger<WeatherForecastController>()).Get(context);
        });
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
