use std::io::{self, BufReader};

use gossip_glomers::{Message, process_message, run};
use serde::Deserialize;
use serde_json::Deserializer;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    run()?;
    Ok(())
}
