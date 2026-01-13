use serde::Deserialize;
use std::fs;

#[derive(Deserialize, Debug)]
struct Config {
  app_name: String,
  version: String,
  debug_mode: Option<bool>,
  max_connections: Option<u32>,
}

fn main() {
  let contents = fs::read_to_string("config.json")
    .expect("Failed to read config file");
  
  let config: Config = serde_json::from_str(&contents)
    .expect("Failed to parse JSON");
  
  println!("App: {}", config.app_name);
  println!("Version: {}", config.version);
  
  match config.debug_mode {
    Some(debug) => println!("Debug: {}", debug),
    None => println!("Debug: not specified"),
  }
  
  let connections = config.max_connections.unwrap_or(50);
  println!("Max Connections: {}", connections);
}
