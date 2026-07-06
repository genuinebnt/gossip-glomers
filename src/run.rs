use serde_json::Deserializer;
use std::io::{self, BufReader};

use crate::process_message;

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let stdin = io::stdin();
    let reader = BufReader::new(stdin.lock());
    let stream = Deserializer::from_reader(reader).into_iter::<serde_json::Value>();

    for value_stream in stream {
        match value_stream {
            Ok(message) => {
                let response = process_message(message).unwrap();
                println!("{}", response);
            }
            Err(error) => eprintln!("Invalid JSON format received: {}", error),
        }
    }

    Ok(())
}
