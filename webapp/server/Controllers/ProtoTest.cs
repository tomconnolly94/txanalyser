// using Grpc.Core;
// using Communication;

// public class GreeterService : Greeter.GreeterBase
// {
//     public override Task<HelloResponse> SayHello(HelloRequest request, ServerCallContext context)
//     {
//         return Task.FromResult(new HelloResponse
//         {
//             Message = $"Hello, {request.Name}!"
//         });
//     }
// }