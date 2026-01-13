use serde::Deserialize;
use std::fs;

#[derive(Deserialize, Debug)]
struct Config {
  app_name: String,
  version: String,
  debug_mode: bool,
  max_connections: u32,
}

fn main() {
  let contents = fs::read_to_string("config.json")
    .expect("Failed to read config file");
  
  let config: Config = serde_json::from_str(&contents)
    .expect("Failed to parse JSON");
  
  println!("App: {}", config.app_name);
  println!("Version: {}", config.version);
  println!("Debug: {}", config.debug_mode);
  println!("Max Connections: {}", config.max_connections);
}
