use std::{collections::HashMap, error::Error, fs::File, io::Write};

const JSON_DIRECTORY: &str = "./outputFiles";

pub fn write_hashmap_to_json_file(filename: &str, hashmap: HashMap<String, f32>) -> Result<(), Box<dyn Error>> {

    let json = serde_json::to_string(&hashmap).unwrap();
    let file_with_path = format!("{json_directory}/{filename}.json", json_directory=JSON_DIRECTORY, filename=filename);

    log::info!("output={}", json);
    log::info!("Writing json to {filename}", filename=&file_with_path);

    // create and write json file
    let mut file = File::create(&file_with_path).expect("Couldnt create json file");
    file.write_all(json.as_bytes()).expect("Couldnt write to json file");
    Ok(())
}