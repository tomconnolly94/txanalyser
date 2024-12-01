using server;

WebApplicationBuilder builder = WebApplication.CreateBuilder(new WebApplicationOptions
{
    ContentRootPath = Directory.GetCurrentDirectory(),
    WebRootPath = "../client/html"
});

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
app.UseHttpsRedirection();
app.UseAuthorization();
new RouteMapper(ref app);


app.Run("http://*:5000");
