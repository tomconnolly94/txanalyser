{
  "options": {
    "syntax": "proto3"
  },
  "nested": {
    "example": {
      "nested": {
        "User": {
          "fields": {
            "id": {
              "type": "int32",
              "id": 1
            },
            "name": {
              "type": "string",
              "id": 2
            },
            "email": {
              "type": "string",
              "id": 3
            }
          }
        }
      }
    }
  }
}
// import protobuf from 'protobufjs';
// import hR1Proto from './proto/hR1'; // Path to your generated JS file

// const root = protobuf.Root.fromJSON(hR1Proto); // Assuming the generated JS is a JSON file
// const hR1Request = root.lookupType('example.hR1Request');
// const hR1Response = root.lookupType('example.hR1Response');


// export default {
//     data() {
//       return {
//         hR1Id: 1,
//         hR1: null,
//       };
//     },
//     methods: {
//       async fetchhR1() {
//         const requestPayload = hR1Request.create({ hR1_id: this.hR1Id });
//         const encodedRequest = hR1Request.encode(requestPayload).finish();
  
//         const response = await fetch('/hw', {
//           method: 'POST',
//           headers: {
//             'Content-Type': 'application/octet-stream',
//           },
//           body: encodedRequest,
//         });
  
//         const responseArrayBuffer = await response.arrayBuffer();
//         const decodedResponse = hR1Response.decode(new Uint8Array(responseArrayBuffer));
//         this.hR1 = decodedResponse.hR1;
//       },
//     },
//     mounted() {
//       this.fetchhR1();
//     },
//   };

// const hR1 = new communication.HelloRequest();
// hR1.setId(1);
// hR1.setName("John Doe");
// hR1.setEmail("john.doe@communication.com");

// // Serialize the hR1 object
// const binaryData = hR1.serializeBinary();

// // Now you can send binaryData as part of an HTTP request, for example
// console.log("Serialized hR1 Data:", binaryData);

// // Deserialize binary data back to a hR1 object
// const deserializedhR1 = communication.hR1.deserializeBinary(binaryData);
// console.log("Deserialized hR1:", deserializedhR1.toObject());



//   const requestPayload = hR1Request.create({ hR1_id: this.hR1Id });
//   const encodedRequest = hR1Request.encode(requestPayload).finish();

//   const response = fetch('/hw', {
//     method: 'POST',
//     headers: {
//       'Content-Type': 'application/octet-stream',
//     },
//     body: encodedRequest,
//   });

//   const responseArrayBuffer = response.arrayBuffer();
//   const decodedResponse = hR1Response.decode(new Uint8Array(responseArrayBuffer));
//   let hR1Decoded = decodedResponse.hR1;
//   console.log(hR1Decoded);