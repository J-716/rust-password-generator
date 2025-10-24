mod cli;
mod generator;

use clap::Parser;
use cli::{CliArgs, run_interactive_mode};
use generator::{generate_password};

fn main() {
    let args = CliArgs::parse();

    let config = if std::env::args().len() == 1 {
        // No arguments provided, run interactive mode
        match run_interactive_mode() {
            Ok(config) => config,
            Err(e) => {
                eprintln!("Error in interactive mode: {}", e);
                std::process::exit(1);
            }
        }
    } else {
        // Arguments provided, use CLI mode
        args.to_password_config()
    };

    // Validate configuration
    if let Err(e) = config.validate() {
        eprintln!("Configuration error: {}", e);
        std::process::exit(1);
    }

    // Generate passwords
    println!("🔐 Generated passwords:\n");

    for i in 1..=args.count {
        match generate_password(&config) {
            Ok(password) => {
                if args.count > 1 {
                    println!("{}. {}", i, password);
                } else {
                    println!("{}", password);
                }
            }
            Err(e) => {
                eprintln!("Error generating password: {}", e);
                std::process::exit(1);
            }
        }
    }

    println!("\n✨ Password generation complete!");
}
