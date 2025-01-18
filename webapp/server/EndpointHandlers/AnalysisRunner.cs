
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

        public AnalysisRunner(ILogger<AnalysisRunner> logger)
        {
            _logger = logger;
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

            foreach(var reqFile in analysisRequest.InputFiles)
            {
                _logger.LogInformation($"reqFile={reqFile}");
            }


            _logger.LogInformation($"../../statement-analyser/rust/statement-analyser/target/debug/statement-analyser {string.Join(" ", analysisRequest.InputFiles)}");

            var proc = new Process 
            {
                StartInfo = new ProcessStartInfo
                {
                    FileName = "../../statement-analyser/rust/statement-analyser/target/debug/statement-analyser",
                    Arguments = string.Join(" ", analysisRequest.InputFiles),
                    UseShellExecute = false,
                    RedirectStandardOutput = true,
                    CreateNoWindow = true
                }
            };
            proc.Start();
            while (!proc.StandardOutput.EndOfStream)
            {
                string line = proc.StandardOutput.ReadLine();
                // do something with line

                _logger.LogInformation($"line={line}");
            }

            
            return Results.Ok();
        }
    }

}
