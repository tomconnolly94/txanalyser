using System;
using System.IO;
using System.Threading.Tasks;
using Microsoft.Extensions.FileProviders;
using Microsoft.Extensions.Primitives;

WebApplicationBuilder builder = WebApplication.CreateBuilder(new WebApplicationOptions
{
    ContentRootPath = Directory.GetCurrentDirectory(),
    WebRootPath = "../client/html"
});

// Add services to the container.

builder.Services.AddControllers();
// Learn more about configuring Swagger/OpenAPI at https://aka.ms/aspnetcore/swashbuckle
builder.Services.AddEndpointsApiExplorer();
builder.Services.AddSwaggerGen();

var app = builder.Build();

// Configure the HTTP request pipeline.
if (app.Environment.IsDevelopment())
{
    app.UseSwagger();
    app.UseSwaggerUI();
}
//Specify the MyCustomPage1.html as the default page
//First Create an Instance of DefaultFilesOptions
// DefaultFilesOptions defaultFilesOptions = new DefaultFilesOptions();
// //Clear any DefaultFileNames if already there
// defaultFilesOptions.DefaultFileNames.Clear();
// //Add the default HTML Page to the DefaultFilesOptions Instance
// defaultFilesOptions.DefaultFileNames.Add("html/index.html");
// //Pass the DefaultFilesOptions Instance to the UseDefaultFiles Middleware Component
// app.UseDefaultFiles(defaultFilesOptions);
app.UseDefaultFiles();

app.UseStaticFiles(new StaticFileOptions());
// app.UseStaticFiles(new StaticFileOptions()
// {
//     FileProvider = new PhysicalFileProvider(
//         Path.Combine(Directory.GetCurrentDirectory(), @"../client/html")),
//     RequestPath = new PathString("")
// });

// app.MapGet("/", () => $"EnvironmentName: {app.Environment.EnvironmentName} \n" +
//             $"ApplicationName: {app.Environment.ApplicationName} \n" +
//             $"WebRootPath: {app.Environment.WebRootPath} \n" +
//             $"ContentRootPath: {app.Environment.ContentRootPath}");

app.UseHttpsRedirection();

app.UseAuthorization();

app.MapControllers();

app.Run();
