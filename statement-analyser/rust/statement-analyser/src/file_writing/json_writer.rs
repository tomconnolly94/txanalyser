use std::{collections::HashMap, error::Error, fs::File, io::Write};

const JSON_DIRECTORY: &str = "./outputFiles";
// const JSON_DIRECTORY: &str = "/home/tom/projects/txanalyser/statement-analyser/rust/statement-analyser/scripts";

pub fn write_hashmap_to_json_file(filename: &str, hashmap: HashMap<String, f32>) -> Result<(), Box<dyn Error>> {

    let json = serde_json::to_string(&hashmap).unwrap();
    let file_with_path = format!("{json_directory}/{filename}.json", json_directory=JSON_DIRECTORY, filename=filename);
    // let file_with_path = format!("{filename}", filename=filename);

    log::info!("{}", json);
    log::info!(" Writing json to {filename}", filename=file_with_path);
    let mut file = File::create(file_with_path).expect("couldnt create file");

    // let mut file = match File::create(file_with_path) {
    //     Ok(new_file) => new_file,
    //     Err(error) => {
    //         log::error!("Error when creating file error={error}", error=error);
    //         File::
    //     },
    // };

    file.write_all(json.as_bytes()).expect("couldnt write to file");
    Ok(())
}