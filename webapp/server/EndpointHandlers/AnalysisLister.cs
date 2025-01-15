
using System;
using Communication;
using Google.Protobuf;

namespace server.EndpointHandlers
{
    public class AnalysisLister
    {

        private readonly ILogger<AnalysisLister> _logger;

        public AnalysisLister(ILogger<AnalysisLister> logger)
        {
            _logger = logger;
        }

        public IResult GetAllAnalysisItemNames()
        {
            string[] allfiles = Directory.GetFiles("../../statement-analyser/rust/statement-analyser/outputFiles", "*.*", SearchOption.AllDirectories);
            
            AnalysisNameList analysisNameList = new();

            foreach (var file in allfiles){
                analysisNameList.AnalysisName.Add(Path.GetFileName(file));
            }

            return Results.File(analysisNameList.ToByteArray(), "application/x-protobuf");
        }
    }

}
