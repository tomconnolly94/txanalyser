
using System.Text.Json;
using Communication;
using Google.Protobuf;
using Grpc.Core;

namespace server.EndpointHandlers
{
    public class StatementAnalyserLogRetriever
    {

        private readonly ILogger<StatementAnalyserLogRetriever> _logger;
        private readonly string _statementAnalyserLogDirectory;

        public StatementAnalyserLogRetriever(ILogger<StatementAnalyserLogRetriever> logger, IConfigurationRoot configuration)
        {
            _logger = logger;
            _statementAnalyserLogDirectory = configuration.GetValue<string>("STATEMENT_ANALYSER_LOG_DIR") ?? "";
        }

        public IResult ListLogFiles()
        {
            _logger.LogInformation("ListLogFiles called.");

            string[] allfiles = Directory.GetFiles($"{_statementAnalyserLogDirectory}", "*.*", SearchOption.TopDirectoryOnly);
            
            StatementAnalyserLogFileListMessage statementAnalyserLogFileListMessage = new();

            foreach (var file in allfiles){
                statementAnalyserLogFileListMessage.LogFileList.Add(Path.GetFileName(file));
            }

            return Results.File(statementAnalyserLogFileListMessage.ToByteArray(), "application/x-protobuf");
        }
    }

}
