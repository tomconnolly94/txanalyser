// using Communication;
using Grpc.Core;
using server.Controllers;

namespace server;

public class RouteMapper
{
    public RouteMapper(ref WebApplication webApplication)
    {
        // define controller mappings
        //webApplication.MapGet("/hw", () => new WeatherForecastController().Get());


        var loggerFactory = LoggerFactory.Create(
        builder => builder
            // add console as logging target
            .AddConsole()
            // add debug output as logging target
            .AddDebug()
            // set minimum level to log
            .SetMinimumLevel(LogLevel.Debug));
        var logger = loggerFactory.CreateLogger<WeatherForecastController>();


        webApplication.MapPost("/hw", () => new WeatherForecastController(logger).Get());
        //.WithMetadata(new Microsoft.AspNetCore.Http.Metadata.ProducesAttribute("application/x-protobuf"));
    }
}
