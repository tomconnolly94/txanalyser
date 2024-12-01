using Microsoft.AspNetCore.Mvc;

class Person {
    public String FirstName;
    public String Surname;
}

class ProtoTest {
    [HttpGet]
    public IActionResult Get()
    {
      var person = new Person
      {
        FirstName = "Sam",
        Surname = "Smith"
      };
      var data = person.ToByteArray();
      return File(data, "application/octet-stream");
    }
    
    [HttpPut]
    public async Task<IActionResult> Put()
    {
      var stream = Request.BodyReader.AsStream();
      var person = Person.Parser.ParseFrom(stream);
      if (!Request.Headers.ContainsKey("PersonKey")) throw new Exception("No key");
      person.PersonKey = Request.Headers["PersonKey"];
      var data = person.ToByteArray();
      return File(data, "application/octet-stream");
    } 
}