use serde::Deserialize;
use std::fs;

#[derive(Deserialize, Debug)]
struct Database {
  host: String,
  port: u16,
  name: String,
}

#[derive(Deserialize, Debug)]
struct Config {
  app_name: String,
  version: String,
  #[serde(default)]
  debug_mode: bool,
  #[serde(default = "default_connections")]
  max_connections: u32,
  database: Option<Database>,
}

fn default_connections() -> u32 {
  100
}

fn main() {
  let contents = fs::read_to_string("config.json")
    .expect("Failed to read config file");
  
  let config: Config = serde_json::from_str(&contents)
    .expect("Failed to parse JSON");
  
  println!("=== App Settings ===");
  println!("Name: {}", config.app_name);
  println!("Version: {}", config.version);
  println!("Debug Mode: {}", config.debug_mode);
  println!("Max Connections: {}", config.max_connections);
  
  if let Some(db) = config.database {
    println!("\n=== Database ===");
    println!("Host: {}", db.host);
    println!("Port: {}", db.port);
    println!("Name: {}", db.name);
  }
}
