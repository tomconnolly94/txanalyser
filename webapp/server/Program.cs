using Microsoft.AspNetCore.StaticFiles;
using Microsoft.Extensions.FileProviders;
using server;

string ENVIRONMENT = Environment.GetEnvironmentVariable("ENVIRONMENT") ?? "";
string appsettingsJsonFile = ENVIRONMENT == "Production" ? "appsettings.Production.json" : "appsettings.json";

var configuration = new ConfigurationBuilder()
    .SetBasePath(Directory.GetCurrentDirectory())
    .AddJsonFile(appsettingsJsonFile, optional: false, reloadOnChange: true)
    .AddEnvironmentVariables()
    .Build();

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

var logDateTimeFormat = "yyyy-MM-dd HH:mm:ss ";

// add logging options to builtin logger
builder.Services.AddLogging(logging =>
    logging.AddSimpleConsole(options =>
    {
        options.SingleLine = true;
        options.TimestampFormat = logDateTimeFormat;
    })
);
// create application logger
var loggerFactory = LoggerFactory.Create(
    builder => builder
        // .AddConsole() // add console as logging target
        .AddDebug() // add debug output as logging target
        .SetMinimumLevel(LogLevel.Debug) // set minimum level to log
        .AddSimpleConsole(options =>
        {
            options.IncludeScopes = true;
            options.SingleLine = true;
            options.TimestampFormat = logDateTimeFormat;
        }));

var logger = loggerFactory.CreateLogger<Program>();

logger.LogInformation($"ENVIRONMENT={ENVIRONMENT}");
logger.LogInformation($"appsettingsJsonFile={appsettingsJsonFile}");
string STATEMENT_ANALYSER_LOG_DIR = configuration.GetValue<string>("STATEMENT_ANALYSER_LOG_DIR") ?? "";
logger.LogInformation($"STATEMENT_ANALYSER_LOG_DIR={STATEMENT_ANALYSER_LOG_DIR}");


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

app.UseStaticFiles(new StaticFileOptionsFactory(logger).GetStaticFileOptions("/js", Path.Combine(webApplicationOptions.ContentRootPath, "../client/build/js")));
app.UseStaticFiles(new StaticFileOptionsFactory(logger).GetStaticFileOptions("/css", Path.Combine(webApplicationOptions.ContentRootPath, "../client/build/css")));
app.UseStaticFiles(new StaticFileOptionsFactory(logger).GetStaticFileOptions("/images", Path.Combine(webApplicationOptions.ContentRootPath, "../client/images")));
app.UseStaticFiles(new StaticFileOptionsFactory(logger).GetStaticFileOptions("/logs", Path.Combine(webApplicationOptions.ContentRootPath, "../../statement-analyser/rust/logs")));

// Custom middleware to log http requests
app.Use(async (context, next) =>
{
    logger.LogInformation($"Request made to {context.Request.Path}");
    // Continue processing the request
    await next();
});

app.UseRouting();
app.UseHttpsRedirection();
app.UseAuthorization();
new RouteMapper(ref app, configuration, logger); // map my routes

// fallback function to log unrecognised requests
app.MapFallback(async context =>
{
    logger.LogInformation($"Fallback triggered!");
    context.Response.StatusCode = 404; // Not Found
    await context.Response.WriteAsync("This endpoint was not found.");
});

app.Run("http://*:8082");

class StaticFileOptionsFactory(ILogger logger)
{
    private ILogger _logger = logger;
    internal StaticFileOptions GetStaticFileOptions(string reqPath, string absoluteDirectory)
    {
        return new StaticFileOptions
        {
            FileProvider = new PhysicalFileProvider(absoluteDirectory),
            RequestPath = reqPath,
            OnPrepareResponse = context => {
                _logger.LogInformation($"Serving static file={context.File.PhysicalPath}");
            },
            ServeUnknownFileTypes = true
        };
    }
};
