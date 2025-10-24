use rand::{thread_rng, Rng};

const UPPERCASE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const LOWERCASE: &str = "abcdefghijklmnopqrstuvwxyz";
const NUMBERS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*-_=+";
const AMBIGUOUS_CHARS: &str = "0Ool1I";

#[derive(Debug, Clone)]
pub struct PasswordConfig {
    pub length: usize,
    pub use_uppercase: bool,
    pub use_lowercase: bool,
    pub use_numbers: bool,
    pub use_symbols: bool,
    pub exclude_ambiguous: bool,
}

impl Default for PasswordConfig {
    fn default() -> Self {
        Self {
            length: thread_rng().gen_range(16..=20),
            use_uppercase: true,
            use_lowercase: true,
            use_numbers: true,
            use_symbols: true,
            exclude_ambiguous: false,
        }
    }
}

impl PasswordConfig {
    pub fn validate(&self) -> Result<(), String> {
        if !self.use_uppercase && !self.use_lowercase && !self.use_numbers && !self.use_symbols {
            return Err("At least one character type must be selected".to_string());
        }
        Ok(())
    }

    pub fn get_character_pool(&self) -> String {
        let mut pool = String::new();

        if self.use_uppercase {
            pool.push_str(UPPERCASE);
        }
        if self.use_lowercase {
            pool.push_str(LOWERCASE);
        }
        if self.use_numbers {
            pool.push_str(NUMBERS);
        }
        if self.use_symbols {
            pool.push_str(SYMBOLS);
        }

        if self.exclude_ambiguous {
            pool = pool.chars()
                .filter(|c| !AMBIGUOUS_CHARS.contains(*c))
                .collect();
        }

        pool
    }
}

pub fn generate_password(config: &PasswordConfig) -> Result<String, String> {
    config.validate()?;

    let mut rng = thread_rng();
    let mut password = Vec::new();

    // Ensure at least one character from each selected type
    if config.use_uppercase {
        let chars: Vec<char> = if config.exclude_ambiguous {
            UPPERCASE.chars().filter(|c| !AMBIGUOUS_CHARS.contains(*c)).collect()
        } else {
            UPPERCASE.chars().collect()
        };
        password.push(chars[rng.gen_range(0..chars.len())]);
    }

    if config.use_lowercase {
        let chars: Vec<char> = if config.exclude_ambiguous {
            LOWERCASE.chars().filter(|c| !AMBIGUOUS_CHARS.contains(*c)).collect()
        } else {
            LOWERCASE.chars().collect()
        };
        password.push(chars[rng.gen_range(0..chars.len())]);
    }

    if config.use_numbers {
        let chars: Vec<char> = if config.exclude_ambiguous {
            NUMBERS.chars().filter(|c| !AMBIGUOUS_CHARS.contains(*c)).collect()
        } else {
            NUMBERS.chars().collect()
        };
        password.push(chars[rng.gen_range(0..chars.len())]);
    }

    if config.use_symbols {
        password.push(SYMBOLS.chars().nth(rng.gen_range(0..SYMBOLS.len())).unwrap());
    }

    // Fill remaining length with random characters from the pool
    let pool = config.get_character_pool();
    let pool_chars: Vec<char> = pool.chars().collect();

    while password.len() < config.length {
        password.push(pool_chars[rng.gen_range(0..pool_chars.len())]);
    }

    // Shuffle the password using Fisher-Yates algorithm
    for i in (1..password.len()).rev() {
        let j = rng.gen_range(0..=i);
        password.swap(i, j);
    }

    Ok(password.into_iter().collect())
}
