use std::error::Error;
use std::fs::File;
use std::path::Path;
use std::env;

fn readCSV<P: AsRef<Path>>(filename: P) -> Result<(), Box<dyn Error>> {
    let file = File::open(filename)?;
    let mut rdr = csv::Reader::from_reader(file);

    for result in rdr.records() {
        let record = result?;
        println!("{:?}", record);
    }

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("statement-analyser started.");

    let mut args: Vec<String> = env::args().collect();

    for arg in args.iter_mut() {

        println!("Reading {arg}.");
        readCSV(arg);
        // println!("Done reading {arg}.");
    }

    println!("statement-analyser finished.");

    Ok(())
}