use serde_json::Deserializer;
use std::io::{self, BufReader};

use crate::process_message;

pub fn run() -> anyhow::Result<()> {
    let stdin = io::stdin();
    let reader = BufReader::new(stdin.lock());
    let stream = Deserializer::from_reader(reader).into_iter::<serde_json::Value>();

    for value_stream in stream {
        let message = value_stream?;
        let response = process_message(message).unwrap();
        println!("{}", response);
    }

    Ok(())
}
