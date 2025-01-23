using Microsoft.AspNetCore.StaticFiles;
using Microsoft.Extensions.FileProviders;
using server;

/* ##### env/config gathering start ##### */

string ENVIRONMENT = Environment.GetEnvironmentVariable("ENVIRONMENT") ?? "";
string appsettingsJsonFile = ENVIRONMENT == "Production" ? "appsettings.Production.json" : "appsettings.json";

var configuration = new ConfigurationBuilder()
    .SetBasePath(Directory.GetCurrentDirectory())
    .AddJsonFile(appsettingsJsonFile, optional: false, reloadOnChange: true)
    .AddEnvironmentVariables()
    .Build();

/* ##### env/config gathering end ##### */


/* ##### Generic App builder config start ##### */

WebApplicationOptions webApplicationOptions = new()
{
    ContentRootPath = Directory.GetCurrentDirectory(),
    WebRootPath = "../client/html"
};
WebApplicationBuilder builder = WebApplication.CreateBuilder(webApplicationOptions);

// Add services to the container 
// TODO: test if we need these three
builder.Services.AddControllers();
builder.Services.AddEndpointsApiExplorer();
builder.Services.AddSwaggerGen();

/* ##### Generic App builder config end ##### */


/* ##### Logging config start ##### */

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

/* ##### Logging config start ##### */

var app = builder.Build();

// Configure the HTTP request pipeline.
if (app.Environment.IsDevelopment())
{
    app.UseSwagger();
    app.UseSwaggerUI();
}

/* ##### static file serving start ##### */

app.UseDefaultFiles();
app.UseStaticFiles(new StaticFileOptions());
app.UseStaticFiles(new StaticFileOptionsFactory(logger).GetStaticFileOptions("/js", Path.Combine(webApplicationOptions.ContentRootPath, "../client/build/js")));
app.UseStaticFiles(new StaticFileOptionsFactory(logger).GetStaticFileOptions("/css", Path.Combine(webApplicationOptions.ContentRootPath, "../client/build/css")));
app.UseStaticFiles(new StaticFileOptionsFactory(logger).GetStaticFileOptions("/images", Path.Combine(webApplicationOptions.ContentRootPath, "../client/images")));
app.UseStaticFiles(new StaticFileOptionsFactory(logger).GetStaticFileOptions("/logs", Path.Combine(webApplicationOptions.ContentRootPath, "../../statement-analyser/rust/logs")));

/* ##### static file serving end ##### */


/* ##### middleware start ##### */

// Custom middleware to log http requests
app.Use(async (context, next) =>
{
    logger.LogInformation($"Request made to {context.Request.Path}");
    // Continue processing the request
    await next();
});
/* ##### middleware start ##### */

// TODO: test if we need these three 
app.UseRouting();
app.UseHttpsRedirection();
app.UseAuthorization();

// api registration
new RouteMapper(ref app, configuration, logger); // map my routes

// fallback function to log unrecognised requests
app.MapFallback(async context =>
{
    logger.LogInformation($"Fallback triggered!");
    context.Response.StatusCode = 404; // Not Found
    await context.Response.WriteAsync("This endpoint was not found.");
});

// run the app
app.Run("http://*:8082");


/* ##### Helper classes start */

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

/* ##### Helper classes end */