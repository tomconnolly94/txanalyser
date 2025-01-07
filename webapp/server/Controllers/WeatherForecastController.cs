
// // using Communication;
// using Example;
// using Google.Protobuf;
// using Grpc.Core;
// using Microsoft.AspNetCore.Mvc;

// namespace server.Controllers;

// public class WeatherForecastController
// {
//     private static readonly string[] Summaries = new[]
//     {
//         "Freezing", "Bracing", "Chilly", "Cool", "Mild", "Warm", "Balmy", "Hot", "Sweltering", "Scorching"
//     };

//     private readonly ILogger<WeatherForecastController> _logger;

//     public WeatherForecastController(ILogger<WeatherForecastController> logger)
//     {
//         _logger = logger;
//     }

//     public async Task<byte[]> UseStreamDotReadMethod(HttpRequest req)
//     {
//         Stream stream = req.Body;
//         byte[] bytes;
//         List<byte> totalStream = new();
//         byte[] buffer = new byte[32];
//         int read;
//         while ((read = await stream.ReadAsync(buffer, 0, buffer.Length)) > 0)
//         {
//             totalStream.AddRange(buffer.Take(read));
//         }
//         bytes = totalStream.ToArray();
//         return bytes;
//     }

//     public IResult Get(HttpContext httpContext)
//     {
//         User reqUser = User.Parser.ParseFrom(UseStreamDotReadMethod(httpContext.Request).Result);

//         _logger.LogInformation($"reqUser ID: {reqUser.Id}, Name: {reqUser.Name}, Email: {reqUser.Email}");

//         User user = new()
//         {
//             Id = 2,
//             Name = "John Doe hoe",
//             Email = "john.doe@example.com"
//         };

//         var data = user.ToByteArray();

//         return Results.File(data, "application/x-protobuf");
//     }
// }

