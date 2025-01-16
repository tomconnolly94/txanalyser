
using System;
using Communication;
using Google.Protobuf;

namespace server.EndpointHandlers
{
    public class StatementUploadHandler
    {

        private readonly ILogger<StatementUploadHandler> _logger;

        public StatementUploadHandler(ILogger<StatementUploadHandler> logger)
        {
            _logger = logger;
        }

        public IResult HandleFileUpload(HttpContext httpContext)
        {
            HttpRequest request = httpContext.Request;
            var file = request.Form.Files[0];
            _logger.LogInformation($"File upload received file={file.FileName}");

            var uploadedFileDirectory = "../../statement-analyser/rust/statement-analyser/inputFiles";
            var uploadedFileName = $"{uploadedFileDirectory}/{file.FileName}";
            _logger.LogInformation($"File saved to {uploadedFileName}");

            using (Stream file1 = File.Create(uploadedFileName))
            {

                var readStream = file.OpenReadStream();
                byte[] buffer = new byte[8 * 1024];
                int len;
                while ( (len = readStream.Read(buffer, 0, buffer.Length)) > 0)
                {
                    file1.Write(buffer, 0, len);
                }
            }

            return Results.Ok();
        }
    }

}
