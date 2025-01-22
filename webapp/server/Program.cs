using Microsoft.Extensions.FileProviders;
using server;

string ENVIRONMENT = Environment.GetEnvironmentVariable("ENVIRONMENT") ?? "";
string appsettingsJsonFile = ENVIRONMENT == "Production" ? "appsettings.Production.json" : "appsettings.json";

var configuration = new ConfigurationBuilder()
    .SetBasePath(Directory.GetCurrentDirectory())
    .AddJsonFile(appsettingsJsonFile, optional: false, reloadOnChange: true)
    .AddEnvironmentVariables()
    .Build();

var loggerFactory = LoggerFactory.Create(
    builder => builder
        .AddConsole() // add console as logging target
        .AddDebug() // add debug output as logging target
        .SetMinimumLevel(LogLevel.Debug)); // set minimum level to log
var logger = loggerFactory.CreateLogger<Program>();

logger.LogInformation($"ENVIRONMENT={ENVIRONMENT}");
logger.LogInformation($"appsettingsJsonFile={appsettingsJsonFile}");
string STATEMENT_ANALYSER_LOG_DIR = configuration.GetValue<string>("STATEMENT_ANALYSER_LOG_DIR") ?? "";
logger.LogInformation($"STATEMENT_ANALYSER_LOG_DIR={STATEMENT_ANALYSER_LOG_DIR}");


WebApplicationOptions webApplicationOptions = new()
{
    ContentRootPath = Directory.GetCurrentDirectory(),
    WebRootPath = "../client/html"
};
WebApplicationBuilder builder = WebApplication.CreateBuilder(webApplicationOptions);

// Add services to the container.

builder.Services.AddControllers();
builder.Services.AddEndpointsApiExplorer();
builder.Services.AddSwaggerGen();

var app = builder.Build();

// Configure the HTTP request pipeline.
if (app.Environment.IsDevelopment())
{
    app.UseSwagger();
    app.UseSwaggerUI();
}

// basic config for app
app.UseDefaultFiles();
app.UseStaticFiles(new StaticFileOptions());
app.UseStaticFiles(new StaticFileOptions
{
    FileProvider = new PhysicalFileProvider(
    Path.Combine(webApplicationOptions.ContentRootPath, "../client/build/js")),
    RequestPath = "/js"
});

app.UseStaticFiles(new StaticFileOptions
{
    FileProvider = new PhysicalFileProvider(
    Path.Combine(webApplicationOptions.ContentRootPath, "../client/build/css")),
    RequestPath = "/css"
});

app.UseStaticFiles(new StaticFileOptions
{
    FileProvider = new PhysicalFileProvider(
    Path.Combine(webApplicationOptions.ContentRootPath, "../client/images")),
    RequestPath = "/images"
});


var dir = Path.Combine(webApplicationOptions.ContentRootPath, "../proto");
logger.LogInformation($"/logs maps to={dir}");

app.UseStaticFiles(new StaticFileOptions
{
    FileProvider = new PhysicalFileProvider(
    dir),
    RequestPath = "/logs"
});
app.UseHttpsRedirection();
app.UseAuthorization();
new RouteMapper(ref app, configuration); // map my routes

// app.Use(async (context, next) =>
// {
//     var endpoint = context.GetEndpoint();
//     var requestPath = context.Request.Path.Value ?? "";
//     logger.LogInformation($"requestPath={requestPath}");
//     if (requestPath == "" || !requestPath.StartsWith("/api"))
//     {
//         logger.LogInformation($"fallback triggered");
//         context.Response.StatusCode = 404;
//         return;
//     }
//     logger.LogInformation($"middleware passed");
//     await next(context);
// });
// app.MapFallbackToFile("../client/html/index.html");


app.Run("http://*:8082");
