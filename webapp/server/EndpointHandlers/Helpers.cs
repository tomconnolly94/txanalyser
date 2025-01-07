
namespace server.EndpointHandlers{
    
    public static class Helpers {
        public static async Task<byte[]> UseStreamDotReadMethod(HttpRequest req)
        {
            Stream stream = req.Body;
            byte[] bytes;
            List<byte> totalStream = new();
            byte[] buffer = new byte[32];
            int read;
            while ((read = await stream.ReadAsync(buffer, 0, buffer.Length)) > 0)
            {
                totalStream.AddRange(buffer.Take(read));
            }
            bytes = totalStream.ToArray();
            return bytes;
        }
    }
}