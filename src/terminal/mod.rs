use clap::{Parser, Subcommand};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;

#[derive(Parser, Debug)]
#[command(name = "project_manager")]
#[command(about = "A simple project manager", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    Init,
    Run { cmd: Vec<String> },
    Config { key: Option<String>, value: Option<String> },
}

#[derive(Debug, Deserialize)]
pub struct Conf {
    pub bool_cmd: Vec<String>,
    pub opt_cmd: Vec<String>,
    pub key_val_cmd: HashMap<String, String>,
}

pub fn load_config(path: &str) -> std::io::Result<Conf> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let config = serde_json::from_reader(reader)?;
    Ok(config)
}

pub fn cli() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Init => {
            println!("Project initialized.");
        }
        Commands::Run { cmd } => {
            if let Err(e) = crate::process::main(cmd) {
                eprintln!("Error: {}", e);
            }
        }
        Commands::Config { key, value } => {
            match (key, value) {
                (Some(k), Some(v)) => println!("Set {}={}", k, v),
                (Some(k), None) => println!("Get {}", k),
                _ => println!("Usage: config <key> [value]"),
            }
        }
    }
}
