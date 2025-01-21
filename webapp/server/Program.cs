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
        // add console as logging target
        .AddConsole()
        // add debug output as logging target
        .AddDebug()
        // set minimum level to log
        .SetMinimumLevel(LogLevel.Debug));
var logger = loggerFactory.CreateLogger<Program>();

logger.LogInformation($"ENVIRONMENT={ENVIRONMENT}");
logger.LogInformation($"appsettingsJsonFile={appsettingsJsonFile}");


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
app.UseHttpsRedirection();
app.UseAuthorization();
new RouteMapper(ref app, configuration);


app.Run("http://*:8082");
