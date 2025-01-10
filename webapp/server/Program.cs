using Microsoft.Extensions.FileProviders;
using Microsoft.Extensions.Logging;
using server;

var loggerFactory = LoggerFactory.Create(
    builder => builder
        // add console as logging target
        .AddConsole()
        // add debug output as logging target
        .AddDebug()
        // set minimum level to log
        .SetMinimumLevel(LogLevel.Debug));
var logger = loggerFactory.CreateLogger<Program>();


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
new RouteMapper(ref app);


app.Run("http://*:5000");
