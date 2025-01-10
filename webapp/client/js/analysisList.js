
window.onload = function() {
    document.getElementById("sendProtobuf").addEventListener("click", function () {

        // let jsonDescriptor = {
        //     "options": {
        //         "syntax": "proto3"
        //     },
        //     "nested": {
        //         "communication": {
        //             "nested": {
        //                 "AnalysisNameList": {
        //                     "fields": {
        //                         "analysisName": {
        //                             "rule": "repeated",
        //                             "type": "string",
        //                             "id": 1
        //                         }
        //                     }
        //                 }
        //             }
        //         }
        //     }
        // }


        var root = protobuf.Root.fromJSON(AnalysisNameList);

        var AnalysisNameList = root.lookupType("communication.AnalysisNameList");

        // var payload = {
        //     id: 1,
        //     name: "John Doe",
        //     email: "john.doe@example.com"
        // };

        // // Verify the payload if necessary (i.e. when possibly incomplete or invalid)
        // var errMsg = User.verify(payload);
        // if (errMsg)
        //     throw Error(errMsg);

        // // Create a new message
        // var message = User.create(payload); // or use .fromObject if conversion is necessary
        // console.log(`message: ${message}`);

        // // Encode a message to an Uint8Array (browser) or Buffer (node)
        // var buffer = User.encode(message).finish();
        // // ... do something with buffer
        // console.log(`buffer: ${buffer}`);

        // Send the Protobuf data in a POST request
        fetch('http://localhost:5000/api/analysis-listing', {
            method: 'Get',
            headers: {
                // 'Content-Type': 'application/x-protobuf',  // Indicate Protobuf content
                "Accept": "application/x-protobuf",
            },
            // body: buffer  // Send the binary Protobuf data
        })
            .then(response => response.arrayBuffer())  // Get the response as an array buffer
            .then(responseData => {

                // Deserialize the Protobuf response if needed
                console.log('responseData:', responseData);
                let uintArr = new Uint8Array(responseData);
                console.log('new Uint8Array(responseData):', uintArr);

                var errMsg = AnalysisNameList.verify(uintArr);
                if (errMsg)
                    throw Error(errMsg);

                const responseUser = AnalysisNameList.decode(uintArr);
                console.log('responseAnalysisNameList:', responseUser);
            })
            .catch(error => {
                console.error('Error sending Protobuf data:', error);
            });
    });
}
