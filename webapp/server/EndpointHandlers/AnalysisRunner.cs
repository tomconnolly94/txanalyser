
using System;
using System.Diagnostics;
using System.Linq;
using System.Text;
using Communication;
using Google.Protobuf;
using Google.Protobuf.WellKnownTypes;

namespace server.EndpointHandlers
{
    public class AnalysisRunner
    {

        private readonly ILogger _logger;
        private readonly string statementAnalyserWorkingDirectory;

        public AnalysisRunner(ILogger logger, IConfigurationRoot configuration)
        {
            _logger = logger;
            statementAnalyserWorkingDirectory = configuration.GetValue<string>("StatementAnalyserDirectory") ?? "";
        }

        public IResult TriggerAnalysisRun(HttpContext httpContext)
        {
            _logger.LogInformation("TriggerAnalysisRun called.");
            HttpRequest request = httpContext.Request;
            var queryString = request.QueryString;

            // get list of byte values as strings
            List<string> queryList = [.. queryString.ToString()[1..].Split(",")];
            // parse list of bytes from list of strings 
            byte[] newSequence = [.. queryList.Select(val => (byte) int.Parse(val))];
            // parse AnalysisRequest from byte array
            AnalysisRequest analysisRequest = AnalysisRequest.Parser.ParseFrom(newSequence);
            // add file paths to files
            IEnumerable<string> requestFilesWithPath = analysisRequest.InputFiles.Select(file => $"inputFiles/{file}");
            string argString = string.Join(" ", requestFilesWithPath);
            string statementAnalyserPath = "target/release/statement-analyser";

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
