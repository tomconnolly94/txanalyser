
using Communication;
using Google.Protobuf;

namespace server.EndpointHandlers
{
    public class AnalysisDataGrabber
    {

        private readonly ILogger<AnalysisDataGrabber> _logger;

        public AnalysisDataGrabber(ILogger<AnalysisDataGrabber> logger)
        {
            _logger = logger;
        }

        public IResult GetAnalysisData(string filename)
        {            
            AnalysisData analysisData = new();

            analysisData.Categories.Add("fakeCategory1");
            analysisData.Categories.Add("fakeCategory2");
            analysisData.Categories.Add("fakeCategory3");
            analysisData.Categories.Add("fakeCategory3");
            analysisData.Categories.Add("fakeCategory3");
            analysisData.Categories.Add("fakeCategory3");
            analysisData.Categories.Add("fakeCategory3");
            analysisData.Categories.Add("fakeCategory3");
            analysisData.Categories.Add("fakeCategory3");

            analysisData.Values.Add(5);
            analysisData.Values.Add(10);
            analysisData.Values.Add(15);
            analysisData.Values.Add(15);
            analysisData.Values.Add(15);
            analysisData.Values.Add(15);
            analysisData.Values.Add(15);
            analysisData.Values.Add(15);
            analysisData.Values.Add(15);

            return Results.File(analysisData.ToByteArray(), "application/x-protobuf");
        }
    }

}
