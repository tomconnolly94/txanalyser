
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
            string[] allfiles = Directory.GetFiles("../../statement-analyser/output", "*.*", SearchOption.AllDirectories);
            
            AnalysisNameList analysisNameList = new();

            foreach (var file in allfiles){
                analysisNameList.AnalysisName.Add(file);
            }

            return Results.File(analysisNameList.ToByteArray(), "application/x-protobuf");
        }
    }

}
