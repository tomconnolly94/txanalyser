
// using Communication;
using Example;
using Google.Protobuf;
using Grpc.Core;
using Microsoft.AspNetCore.Mvc;

namespace server.Controllers;

public class WeatherForecastController
{
    private static readonly string[] Summaries = new[]
    {
        "Freezing", "Bracing", "Chilly", "Cool", "Mild", "Warm", "Balmy", "Hot", "Sweltering", "Scorching"
    };

    private readonly ILogger<WeatherForecastController> _logger;

    public WeatherForecastController(ILogger<WeatherForecastController> logger)
    {
        _logger = logger;
    }
#pragma warning disable CS8618 // Non-nullable field must contain a non-null value when exiting constructor. Consider adding the 'required' modifier or declaring as nullable.
    public WeatherForecastController()
#pragma warning restore CS8618 // Non-nullable field must contain a non-null value when exiting constructor. Consider adding the 'required' modifier or declaring as nullable.
    {
    }

    public Google.Protobuf.ByteString GetOld()
    {
        // return Task.FromResult(new HelloResponse
        // {
        //     Message = $"Hello, {request.Name}!"
        // });
        _logger.LogError("GET registed");
        User user = new()
        {
            Id = 2,
            Name = "name1",
            Email = "email1"
        };

        Google.Protobuf.ByteString bs = user.ToByteString();

        return bs;
    }

    public IResult Get()
    {
        User user = new()
        {
            Id = 1,
            Name = "John Doe hoe",
            Email = "john.doe@example.com"
        };

        // // Serialize the User to a byte array
        // using var ms = new MemoryStream();
        // user.WriteTo(ms);
        // byte[] bytes = ms.ToArray();


        var data = user.ToByteArray();

        return Results.File(data, "application/x-protobuf");

        // // Deserialize the byte array back into an Employee object
        // User user2 = User.Parser.ParseFrom(bytes);

        // // Display the deserialized data
        // _logger.LogInformation($"user2 ID: {user2.Id}, Name: {user2.Name}, Email: {user2.Email}");
        // _logger.LogInformation($"bytes: {bytes}");
        // return bytes;
    }
}

