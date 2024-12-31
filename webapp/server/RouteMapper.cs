using Communication;
using Grpc.Core;
using server.Controllers;

namespace server;

public class RouteMapper
{
    public RouteMapper(ref WebApplication webApplication)
    {
        // define controller mappings
        webApplication.MapGet("/hw", () => new WeatherForecastController().Get());
    }
}
