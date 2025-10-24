use clap::Parser;
use dialoguer::{Confirm, Input, MultiSelect};
use crate::generator::PasswordConfig;

#[derive(Parser, Debug)]
#[command(name = "rust-password-generator")]
#[command(about = "A configurable password generator")]
#[command(version)]
pub struct CliArgs {
    /// Password length (default: random 16-20)
    #[arg(short, long)]
    pub length: Option<usize>,

    /// Number of passwords to generate
    #[arg(short, long, default_value_t = 1)]
    pub count: usize,

    /// Include uppercase letters
    #[arg(long)]
    pub uppercase: bool,

    /// Include lowercase letters
    #[arg(long)]
    pub lowercase: bool,

    /// Include numbers
    #[arg(long)]
    pub numbers: bool,

    /// Include symbols
    #[arg(long)]
    pub symbols: bool,

    /// Exclude ambiguous characters (0, O, o, l, 1, I)
    #[arg(long)]
    pub exclude_ambiguous: bool,

    /// Exclude uppercase letters
    #[arg(long)]
    pub no_uppercase: bool,

    /// Exclude lowercase letters
    #[arg(long)]
    pub no_lowercase: bool,

    /// Exclude numbers
    #[arg(long)]
    pub no_numbers: bool,

    /// Exclude symbols
    #[arg(long)]
    pub no_symbols: bool,
}

impl CliArgs {
    pub fn to_password_config(&self) -> PasswordConfig {
        PasswordConfig {
            length: self.length.unwrap_or_else(|| {
                use rand::{thread_rng, Rng};
                thread_rng().gen_range(16..=20)
            }),
            use_uppercase: self.uppercase || (!self.no_uppercase && !self.uppercase && !self.lowercase && !self.numbers && !self.symbols),
            use_lowercase: self.lowercase || (!self.no_lowercase && !self.uppercase && !self.lowercase && !self.numbers && !self.symbols),
            use_numbers: self.numbers || (!self.no_numbers && !self.uppercase && !self.lowercase && !self.numbers && !self.symbols),
            use_symbols: self.symbols || (!self.no_symbols && !self.uppercase && !self.lowercase && !self.numbers && !self.symbols),
            exclude_ambiguous: self.exclude_ambiguous,
        }
    }
}

pub fn run_interactive_mode() -> Result<PasswordConfig, Box<dyn std::error::Error>> {
    println!("🔐 Rust Password Generator - Interactive Mode\n");

    // Get password length
    let length: usize = Input::new()
        .with_prompt("Password length")
        .default(16)
        .interact()?;

    // Get character types
    let character_types = MultiSelect::new()
        .with_prompt("Select character types to include")
        .items(&[
            "Uppercase letters (A-Z)",
            "Lowercase letters (a-z)",
            "Numbers (0-9)",
            "Symbols (!@#$%^&*-_=+)",
        ])
        .interact()?;

    if character_types.is_empty() {
        return Err("At least one character type must be selected".into());
    }

    let use_uppercase = character_types.contains(&0);
    let use_lowercase = character_types.contains(&1);
    let use_numbers = character_types.contains(&2);
    let use_symbols = character_types.contains(&3);

    // Ask about ambiguous characters
    let exclude_ambiguous = Confirm::new()
        .with_prompt("Exclude ambiguous characters (0, O, o, l, 1, I)?")
        .default(false)
        .interact()?;

    Ok(PasswordConfig {
        length,
        use_uppercase,
        use_lowercase,
        use_numbers,
        use_symbols,
        exclude_ambiguous,
    })
}
