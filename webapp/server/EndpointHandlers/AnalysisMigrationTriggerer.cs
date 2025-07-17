using System.Diagnostics;

namespace server.EndpointHandlers
{
    public class AnalysisMigrationTriggerer
    {

        private readonly ILogger _logger;
        private readonly string statementAnalyserWorkingDirectory;
        private readonly string _analysisOutputDirectory;
        private readonly string _environment;

        public AnalysisMigrationTriggerer(ILogger logger, IConfigurationRoot configuration)
        {
            _logger = logger;
            statementAnalyserWorkingDirectory = configuration.GetValue<string>("StatementAnalyserDirectory") ?? "";
            _analysisOutputDirectory = configuration.GetValue<string>("ANALYSIS_OUTPUT_DIR") ?? "";
            _environment = Environment.GetEnvironmentVariable("ENVIRONMENT") ?? "Development";
        }

        public IResult TriggerMigration(string filename)
        {
            _logger.LogInformation("GetAnalysisData called.");
            string relativeAnalysisDirectory = "./outputFiles";
            string filepath = $"{relativeAnalysisDirectory}/{filename}";

            string target = _environment == "Production" ? "release" : "debug";
            string statementAnalyserPath = $"target/{target}/analysis_migrator";
            string argString = $"{filepath} {relativeAnalysisDirectory}";

            _logger.LogInformation($"Running: '{statementAnalyserWorkingDirectory}/{statementAnalyserPath} {argString}'");

            var proc = new Process
            {
                StartInfo = new ProcessStartInfo
                {
                    WorkingDirectory = statementAnalyserWorkingDirectory,
                    FileName = statementAnalyserPath,
                    Arguments = argString,
                    UseShellExecute = true,
                    RedirectStandardOutput = false,
                    CreateNoWindow = true
                }
            };
            proc.Start();

            _logger.LogInformation($"Request successful.");

            return Results.Ok();
        }
    }

}
