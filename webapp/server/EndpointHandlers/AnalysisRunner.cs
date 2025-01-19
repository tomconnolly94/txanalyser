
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

        private readonly ILogger<AnalysisRunner> _logger;
        private readonly string statementAnalyserPath;

        public AnalysisRunner(ILogger<AnalysisRunner> logger)
        {
            _logger = logger;
            statementAnalyserPath = "../../statement-analyser/rust/statement-analyser";
        }

        public IResult TriggerAnalysisRun(HttpContext httpContext)
        {
            HttpRequest request = httpContext.Request;
            var queryString = request.QueryString;
            _logger.LogInformation("TriggerAnalysisRun hit!");

            // get list of byte values as strings
            List<string> queryList = [.. queryString.ToString()[1..].Split(",")];
            // parse list of bytes from list of strings 
            byte[] newSequence = [.. queryList.Select(val => (byte) int.Parse(val))];
            // parse AnalysisRequest from byte array
            AnalysisRequest analysisRequest = AnalysisRequest.Parser.ParseFrom(newSequence);
            // add file paths to files
            IEnumerable<string> requestFilesWithPath = analysisRequest.InputFiles.Select(file => $"inputFiles/{file}");
            string argString = string.Join(" ", requestFilesWithPath);

            _logger.LogInformation($"{statementAnalyserPath}/target/debug/statement-analyser {argString}");

            var proc = new Process 
            {
                StartInfo = new ProcessStartInfo
                {
                    WorkingDirectory = $"{statementAnalyserPath}",
                    FileName = "target/debug/statement-analyser",
                    Arguments = argString,
                    UseShellExecute = true,
                    RedirectStandardOutput = false,
                    CreateNoWindow = true
                }
            };
            proc.Start();

            
            return Results.Ok();
        }
    }

}
